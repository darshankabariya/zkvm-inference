//! The rotation of the queries and keys (`SPEC-0004`, section 4.6; milestone M29): each pair of a head's entries
//! `(i, half + i)` of the norm's output `o` turned by the angle of the position `t` and of `i`, from the tables
//! `ROT_COS` and `ROT_SIN` of `R` (Gemma 3's: one for the global blocks, base 1,000,000, and one for the local blocks,
//! base 10,000; which a block takes is its `LOCAL`), rounded by the head's shift and clamped.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `q shifts`, `k shifts` | `(h)`, `(g)` | `Head`: each head's `Q_SHIFT` (`K_SHIFT`) and its row |
//! | `q rot`, `k rot` | `(i, t, h, b)`, `(i, t, g, b)` | `Rot` |
//!
//! Llama 3 (milestone M30, `SPEC-0005`, section 4.6): one pair of tables for every block, and the rotation's input
//! the queries' (keys') domain of [`super::linear::r_qk_domain`], whose cell is the value plus its bound: `Rot`'s
//! offset. The block's `LOCAL` is then 0, a public value, and the header's word 11 is `tied`.
//!
//! **Why the half is the top variable.** An input's map takes a domain's variables in their order and fixes bits
//! between them; it cannot turn a bit over. The rotation's domain reads `o` at `(i, 0, t, h)` and at `(i, 1, t, h)`
//! (both halves, the bit fixed) and the tables at `(i, t)`, its variables `i`, `t`, `h` in that order, and `b`, the
//! half it writes, above them, selected by `[b = 0]`. Product 2 sums over `(i, b)` in this order
//! ([`super::attention::r_products`]). Tables: range, small, exceptions.
use alloc::vec::Vec;
use tensor_full::block::{self as fb, head as head_cols, ROW};

use super::{cat, of, own};
use crate::circuit::*;
use crate::gpt2::HEADER_LOG;
use crate::kinds::{qk, rot, Kind};
use tensor_full::block::qkv;
use crate::rotary::{rd, Rx, WINDOW_WORD};

/// The query heads' (or with `keys` the key-value heads') count, variables, and domains `(shifts, rotation, the
/// norm's output)`.
fn heads(cx: &Rx, keys: bool) -> (usize, u32, usize, usize, usize) {
    if keys {
        (cx.s.kv_heads, cx.gl, rd::KS, rd::KROT, rd::K)
    } else {
        (cx.s.heads, cx.hl, rd::QS, rd::QROT, rd::Q)
    }
}

pub fn cols(cx: &mut Rx, d: &mut [usize], keys: bool) {
    let (n_h, hl, ds, dr, _) = heads(cx, keys);
    let (hf, lt) = (cx.hf, cx.lt);
    d[ds] = cx.dom(rd::NAMES[ds], hl, &[Side::of(0, n_h)], head_cols::COLS);
    d[dr] = cx.dom(rd::NAMES[dr], hf + lt + hl + 1, &[Side::of(0, cx.s.half()), Side::of(hf + lt, n_h)], rot::COLS);
}

/// Block `l`'s heads' shifts and the rotation of its queries (or keys).
pub fn domains(cx: &mut Rx, l: usize, keys: bool) {
    let (n_h, hl, ds, dr, de) = heads(cx, keys);
    let wl = cx.w.layers[l];
    let mut i = own(cx.c(l, ds), hl);
    i.push(Src::W(if keys { wl.k_shift } else { wl.q_shift }, span(0, hl)));
    let inside = cx.below(0, n_h);
    cx.add(rd::NAMES[ds], hl, 3, Kind::B(fb::Kind::Head), i, inside);
    let (hf, lt) = (cx.hf, cx.lt);
    let n = hf + lt + hl + 1;
    let llama = cx.s.llama();
    let o = if llama { cx.c(l, de)[qkv::CELL] } else { cx.c(l, de)[qk::O] };
    let at_half = |b: bool| cat(cat(span(0, hf), Vec::from([At::Bit(b)])), span(hf, hf + lt + hl));
    let local = cx.s.is_local(l);
    let table = cat(span(0, hf + lt), bits(0, cx.s.ctx_log() - lt));
    let mut i = own(cx.c(l, dr), n);
    i.extend([Src::C(o, at_half(false)), Src::C(o, at_half(true))]);
    i.extend([Src::W(cx.w.rot_cos[local as usize], table.clone()), Src::W(cx.w.rot_sin[local as usize], table)]);
    i.push(Src::P(Pub::Below(1), span(n - 1, n)));
    i.extend(of(cx.c(l, ds), head_cols::G, ROW, &span(hf + lt, hf + lt + hl)));
    let local_in = if llama { Src::P(Pub::Zero, Vec::new()) } else { Src::W(wl.local, Vec::new()) };
    i.extend([local_in, Src::W(cx.w.header, bits(WINDOW_WORD, HEADER_LOG))]);
    let qk_max = cx.s.qk_max();
    let kind = Kind::Rot { bound: qk_max, local: local as u64, window: cx.s.word11(), offset: if llama { qk_max } else { 0 } };
    let mut inside = cx.below(0, cx.s.half());
    inside.extend(cx.below(hf + lt, n_h));
    cx.add(rd::NAMES[dr], n, 6, kind, i, inside);
}
