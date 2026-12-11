//! Causal attention, every head its own keys and values (`SPEC-0003`, section 4.6): each head's scores, the
//! product of its queries and keys, shifted by its multiplier; each row's largest score; the weights from the
//! table `EXP` and the inverse of a row's sum; the weights times the values, quantised for the linear layer
//! after it.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `heads` | `(h)` | `Head`: the row of each head's shift |
//! | `scores` | `(j, r, h)`, `j <= r`, in the causal squares | `Scores` |
//! | `score rows` | `(r, h)` | `SRow` |
//! | `mix` | `(j, t)` | `Mix` |
//!
//! A further column, each row's largest score, is committed beside the block's domains. Tables: range, small,
//! `EXP`. Products: 2 (the scores, batched over the heads) and 3 (the weights times the values).
use tensor_full::block::{self as fb, head, prod, qkv, qrow, scores, srow, ROW};

use super::{cat, cat_s, of, opd, own, Cx};
use crate::circuit::*;
use crate::gpt2::bd;
use crate::kinds::{rot, Kind};
use crate::rotary::{rd, rp, Rx};

pub fn cols(cx: &mut Cx, d: &mut [usize]) {
    let (hl, lt) = (cx.hl, cx.lt);
    d[bd::HEADS] = cx.dom("heads", hl, &[cx.heads_side(0)], head::COLS);
    let sq = cx.sq.clone();
    d[bd::SCORES] = cx.dom("scores", cx.sl, &sq, scores::COLS);
    d[bd::SROW] = cx.dom("score rows", cx.rl, &[cx.heads_side(lt)], srow::COLS);
    d[bd::MIX] = cx.dom("mix", cx.el, &[Side::of(0, cx.s.d)], fb::mix::COLS);
}

/// The column of each row's largest score, after the block's domains.
pub fn zmax_col(cx: &mut Cx) {
    let side = cx.heads_side(cx.lt);
    let c = cx.b.ccol("score rows' largest", cx.rl, &[side]);
    cx.zmax.push(c);
}

pub fn domains(cx: &mut Cx, l: usize) {
    let (dl, lt, hl, sl, rl, el) = (cx.dl, cx.lt, cx.hl, cx.sl, cx.rl, cx.el);
    let wl = cx.w.layers[l];
    let mut i = own(cx.c(l, bd::HEADS), hl);
    i.push(Src::W(wl.score_k, span(0, hl)));
    let inside = cx.in_h(0);
    cx.add("heads", hl, 3, Kind::B(fb::Kind::Head), i, inside);
    let hv = span(2 * lt, sl);
    let rh = span(lt, sl);
    let mut i = own(cx.c(l, bd::SCORES), sl);
    i.extend([Src::Y(cx.at.bprod[l][prod::SCORES]), Src::W(wl.score_m, hv.clone())]);
    i.extend(of(cx.c(l, bd::HEADS), head::G, ROW, &hv));
    i.extend([Src::C(cx.zmax[l], rh.clone()), Src::C(cx.c(l, bd::SROW)[srow::INV], rh), Src::P(Pub::Causal, span(0, 2 * lt))]);
    let inside = cx.in_sq.clone();
    cx.add("scores", sl, 5, Kind::B(fb::Kind::Scores { n_exp: cx.s.n_exp as u64 }), i, inside);
    let mut i = own(cx.c(l, bd::SROW), rl);
    let ssum = |col: usize| Src::C(col, cat(halves(lt), span(0, rl)));
    let cs = cx.c(l, bd::SCORES);
    i.extend([ssum(cs[scores::E]), ssum(cs[scores::MARK])]);
    let inside = cx.in_h(lt);
    cx.add("score rows", rl, 4, Kind::B(fb::Kind::SRow), i, inside);
    let mut i = own(cx.c(l, bd::MIX), el);
    i.push(Src::Y(cx.at.bprod[l][prod::MIX]));
    i.extend(of(cx.c(l, bd::MIXR), qrow::G, ROW, &span(dl, el)));
    let inside = cx.in_d.clone();
    cx.add("mix", el, 6, Kind::B(fb::Kind::Mix { bits: cx.bdims.bits_d() }), i, inside);
}

/// Products 2 and 3 of block `l`.
pub fn products(cx: &mut Cx, l: usize) {
    let (dl, lt, hl, sl, el, dhl) = (cx.dl, cx.lt, cx.hl, cx.sl, cx.el, cx.dhl);
    let qk = cx.bdims.qk_max() as i64;
    // A row's index is the place in the head, then the head: `n_embd` is `n_head` heads of 2^dh_log.
    debug_assert_eq!(dl, dhl + hl);
    let p = Product {
        dom: cx.at.blocks[l][bd::SCORES],
        k: dhl,
        batch: (2 * lt..sl).collect(),
        a: opd(&[(Ref::C(cx.c(l, bd::Q)[qkv::CELL]), 1)], -qk, cat_s(&[slots_s(0, dhl), slots_b(0, hl), slots_o(lt, 2 * lt)])),
        b: opd(&[(Ref::C(cx.c(l, bd::K)[qkv::CELL]), 1)], -qk, cat_s(&[slots_s(0, dhl), slots_b(0, hl), slots_o(0, lt)])),
    };
    cx.products.push(p);
    let cs = cx.c(l, bd::SCORES);
    let p = Product {
        dom: cx.at.blocks[l][bd::MIX],
        k: lt,
        batch: (dhl..dhl + hl).collect(),
        a: opd(&[(Ref::C(cs[scores::P0]), 1), (Ref::C(cs[scores::P1]), 1 << 16)], 0, cat_s(&[slots_s(0, lt), slots_o(dl, el), slots_b(0, hl)])),
        b: opd(&[(Ref::C(cx.c(l, bd::V)[qkv::CELL]), 1)], -(fb::V_MAX as i64), cat_s(&[slots_o(0, dhl), slots_b(0, hl), slots_s(0, lt)])),
    };
    cx.products.push(p);
}

// The decoders with rotated queries and keys (milestone M29, `crate::rotary`): a head's entries `(i, b)` rotated
// (`q rot`, `k rot`, [`super::rotation`]); grouped keys and values, a key-value head `g` shared by `heads / kv_heads`
// query heads (`g = h >> (h_log - g_log)`); the sliding window of a local block (`Pub::Window`), and the attention's
// output over `(i, b, h)`, apart from the width.

pub fn r_cols(cx: &mut Rx, d: &mut [usize]) {
    let (hl, lt) = (cx.hl, cx.lt);
    d[rd::HEADS] = cx.dom("heads", hl, &[Side::of(0, cx.s.heads)], head::COLS);
    let sq = cx.sq.clone();
    d[rd::SCORES] = cx.dom("scores", cx.sl, &sq, scores::COLS);
    d[rd::SROW] = cx.dom("score rows", cx.rl, &[Side::of(lt, cx.s.heads)], srow::COLS);
    d[rd::MIX] = cx.dom("mix", cx.al + lt, &[Side::of(0, cx.s.half()), Side::of(cx.ci, cx.s.heads)], fb::mix::COLS);
}

/// The column of each row's largest score, after the block's domains.
pub fn r_zmax_col(cx: &mut Rx) {
    let side = Side::of(cx.lt, cx.s.heads);
    let c = cx.b.ccol("score rows' largest", cx.rl, &[side]);
    cx.zmax.push(c);
}

pub fn r_domains(cx: &mut Rx, l: usize) {
    let (lt, hl, sl, rl, al) = (cx.lt, cx.hl, cx.sl, cx.rl, cx.al);
    let wl = cx.w.layers[l];
    let mut i = own(cx.c(l, rd::HEADS), hl);
    i.push(Src::W(wl.score_k, span(0, hl)));
    let inside = cx.below(0, cx.s.heads);
    cx.add("heads", hl, 3, Kind::B(fb::Kind::Head), i, inside);
    let hv = span(2 * lt, sl);
    let rh = span(lt, sl);
    let mut i = own(cx.c(l, rd::SCORES), sl);
    i.extend([Src::Y(cx.at.bprod[l][rp::SCORES]), Src::W(wl.score_m, hv.clone())]);
    i.extend(of(cx.c(l, rd::HEADS), head::G, ROW, &hv));
    // A local block's position `r` looks at the positions from `r - window + 1` (`SPEC-0004`, 4.7, step 5): the
    // window's mask where it leaves a position out, the causal mask where it leaves none.
    let mask = if cx.s.is_local(l) && cx.s.window < 1 << lt { Pub::Window(cx.s.window as u64) } else { Pub::Causal };
    i.extend([Src::C(cx.zmax[l], rh.clone()), Src::C(cx.c(l, rd::SROW)[srow::INV], rh), Src::P(mask, span(0, 2 * lt))]);
    let inside = cx.in_sq.clone();
    cx.add("scores", sl, 5, Kind::B(fb::Kind::Scores { n_exp: cx.s.n_exp as u64 }), i, inside);
    let mut i = own(cx.c(l, rd::SROW), rl);
    let ssum = |col: usize| Src::C(col, cat(halves(lt), span(0, rl)));
    let cs = cx.c(l, rd::SCORES);
    i.extend([ssum(cs[scores::E]), ssum(cs[scores::MARK])]);
    let inside = cx.below(lt, cx.s.heads);
    cx.add("score rows", rl, 4, Kind::B(fb::Kind::SRow), i, inside);
    let n = al + lt;
    let mut i = own(cx.c(l, rd::MIX), n);
    i.push(Src::Y(cx.at.bprod[l][rp::MIX]));
    i.extend(of(cx.c(l, rd::MIXR), qrow::G, ROW, &span(al, n)));
    let inside = cx.in_heads(cx.ci, cx.s.heads);
    cx.add("mix", n, 6, Kind::B(fb::Kind::Mix { bits: cx.s.bits_att() }), i, inside);
}

/// Products 2 and 3 of block `l`: the scores, summed over a head's entries `(i, b)` of the rotated query and key
/// (their values, which the padding of `i` leaves zero), the key's head the query's top `g_log` bits; the weights
/// times the values.
pub fn r_products(cx: &mut Rx, l: usize) {
    let (lt, hl, gl, sl, hf, ci, al) = (cx.lt, cx.hl, cx.gl, cx.sl, cx.hf, cx.ci, cx.al);
    let p = Product {
        dom: cx.at.blocks[l][rd::SCORES],
        k: ci,
        batch: (2 * lt..sl).collect(),
        a: opd(&[(Ref::C(cx.c(l, rd::QROT)[rot::QV]), 1)], 0, cat_s(&[slots_s(0, hf), slots_o(lt, 2 * lt), slots_b(0, hl), slots_s(hf, ci)])),
        b: opd(&[(Ref::C(cx.c(l, rd::KROT)[rot::QV]), 1)], 0, cat_s(&[slots_s(0, hf), slots_o(0, lt), slots_b(hl - gl, hl), slots_s(hf, ci)])),
    };
    cx.products.push(p);
    let cs = cx.c(l, rd::SCORES);
    let p = Product {
        dom: cx.at.blocks[l][rd::MIX],
        k: lt,
        batch: (ci..al).collect(),
        a: opd(&[(Ref::C(cs[scores::P0]), 1), (Ref::C(cs[scores::P1]), 1 << 16)], 0, cat_s(&[slots_s(0, lt), slots_o(al, al + lt), slots_b(0, hl)])),
        b: opd(&[(Ref::C(cx.c(l, rd::V)[qkv::CELL]), 1)], -(fb::V_MAX as i64), cat_s(&[slots_o(0, ci), slots_b(hl - gl, hl), slots_s(0, lt)])),
    };
    cx.products.push(p);
}
