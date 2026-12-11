//! The linear layer (`SPEC-0003`, sections 4.4 and 4.5): a product of a quantised activation with an int8
//! matrix of `R`, the output requantised by its multipliers (and biased), and the quantisation of an activation
//! before the product: each row's shift from its marks.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `q`, `k`, `v` | `(j, t)` | `Qkv`: product 1's output requantised, biased and clamped to the attention's bound |
//! | `mix rows`, `mlp rows` | `(t)` | `QRow`: the shift of a row of the attention's output and of the MLP's activation |
//!
//! Products, block after block: 1 (queries, keys and values: `ATTN_W` with the part), 4 (`PROJ_W`), 5 (`FC_W`)
//! and 6 (`MPROJ_W`). The outputs of products 4 and 6 are requantised in the residual's domains
//! ([`super::residual`]), that of product 5 in the activation's ([`super::activation`]). Tables: range, small.
use alloc::vec::Vec;
use tensor_full::block::{self as fb, ln, mix, mlp, prod, qkv, qrow, ROW};

use super::{cat, cat_s, of, opd, own, Cx};
use crate::circuit::*;
use crate::gpt2::bd;
use crate::kinds::{gated, nel, Kind};
use crate::rotary::{rd, rp, Rx};

pub fn qkv_cols(cx: &mut Cx, d: &mut [usize]) {
    let jt = [Side::of(0, cx.s.d)];
    for k in [bd::Q, bd::K, bd::V] {
        d[k] = cx.dom(bd::NAMES[k], cx.el, &jt, qkv::COLS);
    }
}

/// The rows of a quantisation, at `dr` of [`bd`].
pub fn rows_cols(cx: &mut Cx, d: &mut [usize], dr: usize) {
    let rows: [Side; 0] = [];
    d[dr] = cx.dom(bd::NAMES[dr], cx.lt, &rows, qrow::COLS);
}

/// Block `l`'s queries, keys and values.
pub fn qkv_domains(cx: &mut Cx, l: usize) {
    let (dl, el) = (cx.dl, cx.el);
    let wl = cx.w.layers[l];
    let row_d = span(dl, el);
    let qkm = cx.bdims.qk_max();
    for (which, (dq, bound)) in [(bd::Q, qkm), (bd::K, qkm), (bd::V, fb::V_MAX)].into_iter().enumerate() {
        let part = cat(span(0, dl), bits(which, 2));
        let mut i = own(cx.c(l, dq), el);
        i.extend([Src::Y(cx.at.bprod[l][prod::Q + which]), Src::W(wl.attn_m, part.clone()), Src::W(wl.attn_b, part)]);
        i.extend(of(cx.c(l, bd::LN1R), qrow::GN, ROW, &row_d));
        let inside = cx.in_d.clone();
        cx.add(bd::NAMES[dq], el, 6, Kind::B(fb::Kind::Qkv { bound }), i, inside);
    }
}

/// Block `l`'s rows `dr` of the quantisation of domain `de`, whose marks are `mark` and `mv` over 2^`k_log`
/// elements a row, `k` the shift of the product after it, `bits` the activation's.
#[allow(clippy::too_many_arguments)]
pub fn rows_domain(cx: &mut Cx, l: usize, dr: usize, de: usize, mark: usize, mv: usize, k_log: u32, k: usize, bits: u32) {
    let scalar: Vec<At> = Vec::new();
    let lt = cx.lt;
    let mut i = own(cx.c(l, dr), lt);
    let sm = |col: usize| Src::C(col, cat(halves(k_log), span(0, lt)));
    let ce = cx.c(l, de);
    i.extend([sm(ce[mark]), sm(ce[mv]), Src::W(k, scalar)]);
    cx.add(bd::NAMES[dr], lt, 3, Kind::B(fb::Kind::QRow { bits }), i, Vec::new());
}

/// The rows of block `l`'s attention output and of its MLP's activation.
pub fn mix_rows(cx: &mut Cx, l: usize) {
    let (dl, bits) = (cx.dl, cx.bdims.bits_d());
    rows_domain(cx, l, bd::MIXR, bd::MIX, mix::MARK, mix::MV, dl, cx.w.layers[l].proj_k, bits);
}

pub fn mlp_rows(cx: &mut Cx, l: usize) {
    let (fl, bits) = (cx.fl, cx.bdims.bits_f());
    rows_domain(cx, l, bd::MLPR, bd::MLP, mlp::MARK, mlp::MV, fl, cx.w.layers[l].mproj_k, bits);
}

/// The quantised activation `cell` of block `l`'s domain `de`, less its bound `amax`, over `k` summed variables
/// and the output's slots.
fn act(cx: &Cx, l: usize, de: usize, cell: usize, amax: i64, k: u32, out: Vec<Slot>) -> Opd {
    opd(&[(Ref::C(cx.c(l, de)[cell]), 1)], -amax, cat_s(&[slots_s(0, k), out]))
}

/// Product 1 of block `l`: the queries, keys and values, each the norm's output times its part of `ATTN_W`.
pub fn qkv_products(cx: &mut Cx, l: usize) {
    let (dl, el) = (cx.dl, cx.el);
    let amax_d = cx.bdims.amax_d() as i64;
    let wl = cx.w.layers[l];
    for which in 0..3usize {
        let p = Product {
            dom: cx.at.blocks[l][bd::Q + which],
            k: dl,
            batch: Vec::new(),
            a: act(cx, l, bd::LN1, ln::CELL, amax_d, dl, slots_o(dl, el)),
            b: opd(&[(Ref::W(wl.attn_w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, dl), slots_bits(which, 2)])),
        };
        cx.products.push(p);
    }
}

/// Products 4, 5 and 6 of block `l`: the attention's output times `PROJ_W` (requantised in `r1`), the second
/// norm's output times `FC_W` (in `mlp`), the activation times `MPROJ_W` (in `r2`).
pub fn proj_product(cx: &mut Cx, l: usize) {
    let (dl, el) = (cx.dl, cx.el);
    let amax_d = cx.bdims.amax_d() as i64;
    let p = Product {
        dom: cx.at.blocks[l][bd::R1],
        k: dl,
        batch: Vec::new(),
        a: act(cx, l, bd::MIX, mix::CELL, amax_d, dl, slots_o(dl, el)),
        b: opd(&[(Ref::W(cx.w.layers[l].proj_w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, dl)])),
    };
    cx.products.push(p);
}

pub fn fc_product(cx: &mut Cx, l: usize) {
    let (dl, fl, ml) = (cx.dl, cx.fl, cx.ml);
    let amax_d = cx.bdims.amax_d() as i64;
    let p = Product {
        dom: cx.at.blocks[l][bd::MLP],
        k: dl,
        batch: Vec::new(),
        a: act(cx, l, bd::LN2, ln::CELL, amax_d, dl, slots_o(fl, ml)),
        b: opd(&[(Ref::W(cx.w.layers[l].fc_w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, fl)])),
    };
    cx.products.push(p);
}

pub fn mproj_product(cx: &mut Cx, l: usize) {
    let (dl, fl, el) = (cx.dl, cx.fl, cx.el);
    let amax_f = cx.bdims.amax_f() as i64;
    let p = Product {
        dom: cx.at.blocks[l][bd::R2],
        k: fl,
        batch: Vec::new(),
        a: act(cx, l, bd::MLP, mlp::CELL, amax_f, fl, slots_o(dl, el)),
        b: opd(&[(Ref::W(cx.w.layers[l].mproj_w), 1)], 0, cat_s(&[slots_s(0, fl), slots_o(0, dl)])),
    };
    cx.products.push(p);
}

// The decoders with rotated queries and keys (milestone M29, `crate::rotary`): no biases; `ATTN_W`, `ATTN_M`, `FC_W`
// and `FC_M` split into their parts in `R`; a head's entries `(i, b)`.

/// Llama 3's queries (with `keys`, its keys) before their rotation (milestone M30, `SPEC-0005`, 4.7, step 3), at
/// `(i, b, t, h)` (`(i, b, t, g)`): product 1's part requantised by `ATTN_M`'s part (a view at the domain's
/// indices, [`r_views`]) with the shift of `n1 rows`, and clamped to the queries' bound: tensor-full's `Qkv`
/// without a bias, the value stored plus its bound, which the rotation takes off ([`super::rotation`]).
pub fn r_qk_cols(cx: &mut Rx, d: &mut [usize], keys: bool) {
    let (n_h, nl, de) = if keys { (cx.s.kv_heads, cx.gl, rd::K) } else { (cx.s.heads, cx.hl, rd::Q) };
    let (ci, lt) = (cx.ci, cx.lt);
    d[de] = cx.dom(rd::NAMES[de], ci + lt + nl, &[Side::of(0, cx.s.half()), Side::of(ci + lt, n_h)], qkv::COLS);
}

pub fn r_qk_domain(cx: &mut Rx, l: usize, keys: bool) {
    let (n_h, nl, de) = if keys { (cx.s.kv_heads, cx.gl, rd::K) } else { (cx.s.heads, cx.hl, rd::Q) };
    let p = cx.at.bprod[l];
    let (py, pm) = if keys { (p[rp::K], p[rp::MK]) } else { (p[rp::Q], p[rp::MQ]) };
    let (ci, lt) = (cx.ci, cx.lt);
    let n = ci + lt + nl;
    let mut i = own(cx.c(l, de), n);
    i.extend([Src::Y(py), Src::Y(pm), Src::P(Pub::Zero, Vec::new())]);
    i.extend(of(cx.c(l, rd::N1R), qrow::GN, ROW, &span(ci, ci + lt)));
    let inside = cx.in_heads(ci + lt, n_h);
    cx.add(rd::NAMES[de], n, 6, Kind::B(fb::Kind::Qkv { bound: cx.s.qk_max() }), i, inside);
}

/// Block `l`'s values: product 1's third part requantised and clamped to `V_MAX`, at `(i, b, g, t)`.
pub fn r_v_cols(cx: &mut Rx, d: &mut [usize]) {
    let (ci, gl, lt) = (cx.ci, cx.gl, cx.lt);
    d[rd::V] = cx.dom("v", ci + gl + lt, &[Side::of(0, cx.s.half()), Side::of(ci, cx.s.kv_heads)], qkv::COLS);
}

pub fn r_v_domain(cx: &mut Rx, l: usize) {
    let (ci, gl, lt) = (cx.ci, cx.gl, cx.lt);
    let n = ci + gl + lt;
    let wl = cx.w.layers[l];
    let mut i = own(cx.c(l, rd::V), n);
    i.extend([Src::Y(cx.at.bprod[l][rp::V]), Src::W(wl.attn_m_v, span(0, ci + gl)), Src::P(Pub::Zero, Vec::new())]);
    i.extend(of(cx.c(l, rd::N1R), qrow::GN, ROW, &span(ci + gl, n)));
    let inside = cx.in_heads(ci, cx.s.kv_heads);
    cx.add("v", n, 6, Kind::B(fb::Kind::Qkv { bound: fb::V_MAX }), i, inside);
}

/// The rows of a quantisation, at `dr` of [`rd`].
pub fn r_rows_cols(cx: &mut Rx, d: &mut [usize], dr: usize) {
    let rows: [Side; 0] = [];
    d[dr] = cx.dom(rd::NAMES[dr], cx.lt, &rows, qrow::COLS);
}

/// Block `l`'s rows `dr` of the quantisation of domain `de`, whose marks are `mark` and `mv` over 2^`k_log`
/// elements a row, `k` the shift of the product after it, `bits` the activation's.
#[allow(clippy::too_many_arguments)]
pub fn r_rows_domain(cx: &mut Rx, l: usize, dr: usize, de: usize, mark: usize, mv: usize, k_log: u32, k: usize, bits: u32) {
    let lt = cx.lt;
    let mut i = own(cx.c(l, dr), lt);
    let sm = |col: usize| Src::C(col, cat(halves(k_log), span(0, lt)));
    let ce = cx.c(l, de);
    i.extend([sm(ce[mark]), sm(ce[mv]), Src::W(k, Vec::new())]);
    cx.add(rd::NAMES[dr], lt, 3, Kind::B(fb::Kind::QRow { bits }), i, Vec::new());
}

fn r_act(cx: &Rx, l: usize, de: usize, cell: usize, amax: i64, k: u32, out: Vec<Slot>) -> Opd {
    opd(&[(Ref::C(cx.c(l, de)[cell]), 1)], -amax, cat_s(&[slots_s(0, k), out]))
}

/// Product 1 of block `l`: the queries `(i, b, t, h)`, keys `(i, b, t, g)` and values `(i, b, g, t)`, each the norm's
/// output times its part of `ATTN_W`.
pub fn r_qkv_products(cx: &mut Rx, l: usize) {
    let (dl, ci, lt, hl, gl) = (cx.dl, cx.ci, cx.lt, cx.hl, cx.gl);
    let amax_d = (1i64 << cx.s.bits_d()) - 1;
    let wl = cx.w.layers[l];
    let dm = cx.at.blocks[l];
    let parts = [
        (rd::Q, wl.attn_w_q, slots_o(ci, ci + lt), cat_s(&[slots_o(0, ci), slots_o(ci + lt, ci + lt + hl)])),
        (rd::K, wl.attn_w_k, slots_o(ci, ci + lt), cat_s(&[slots_o(0, ci), slots_o(ci + lt, ci + lt + gl)])),
        (rd::V, wl.attn_w_v, slots_o(ci + gl, ci + gl + lt), slots_o(0, ci + gl)),
    ];
    for (dom, w, t, rows) in parts {
        let p = Product {
            dom: dm[dom],
            k: dl,
            batch: Vec::new(),
            a: r_act(cx, l, rd::N1, nel::CELL, amax_d, dl, t),
            b: opd(&[(Ref::W(w), 1)], 0, cat_s(&[slots_s(0, dl), rows])),
        };
        cx.products.push(p);
    }
}

/// A column of `R` at the indices of domain `dom`, the column's variables at the slots `slots` of the domain's: a
/// product of no summed variable whose second operand is 1. For a column whose variables a domain takes with a
/// gap between them, which an input's map cannot read (milestone M29).
pub fn view(dom: usize, col: usize, slots: Vec<Slot>) -> Product {
    Product { dom, k: 0, batch: Vec::new(), a: opd(&[(Ref::W(col), 1)], 0, slots), b: Opd::Pub { p: Pub::Below(1), slots: Vec::new() } }
}

/// `ATTN_M`'s query and key parts at the indices of `q` `(i, b, t, h)` and `k` `(i, b, t, g)`: the positions lie
/// between a head's entries and the heads.
pub fn r_views(cx: &mut Rx, l: usize) {
    let (ci, lt, hl, gl) = (cx.ci, cx.lt, cx.hl, cx.gl);
    let wl = cx.w.layers[l];
    let dm = cx.at.blocks[l];
    for (dom, col, nl) in [(rd::Q, wl.attn_m_q, hl), (rd::K, wl.attn_m_k, gl)] {
        cx.products.push(view(dm[dom], col, cat_s(&[slots_o(0, ci), slots_o(ci + lt, ci + lt + nl)])));
    }
}

/// Product 4 of block `l`: the attention's output `(i, b, h)` times `PROJ_W` (requantised in `r1`).
pub fn r_proj_product(cx: &mut Rx, l: usize) {
    let (dl, el, al) = (cx.dl, cx.el, cx.al);
    let amax = (1i64 << cx.s.bits_att()) - 1;
    let p = Product {
        dom: cx.at.blocks[l][rd::R1],
        k: al,
        batch: Vec::new(),
        a: r_act(cx, l, rd::MIX, mix::CELL, amax, al, slots_o(dl, el)),
        b: opd(&[(Ref::W(cx.w.layers[l].proj_w), 1)], 0, cat_s(&[slots_s(0, al), slots_o(0, dl)])),
    };
    cx.products.push(p);
}

/// Product 6 of block `l`: the MLP's activation times `MPROJ_W` (requantised in `r2`).
pub fn r_mproj_product(cx: &mut Rx, l: usize) {
    let (dl, fl, el) = (cx.dl, cx.fl, cx.el);
    let amax_f = (1i64 << cx.s.bits_f()) - 1;
    let p = Product {
        dom: cx.at.blocks[l][rd::R2],
        k: fl,
        batch: Vec::new(),
        a: r_act(cx, l, rd::MLP, gated::CELL, amax_f, fl, slots_o(dl, el)),
        b: opd(&[(Ref::W(cx.w.layers[l].mproj_w), 1)], 0, cat_s(&[slots_s(0, fl), slots_o(0, dl)])),
    };
    cx.products.push(p);
}
