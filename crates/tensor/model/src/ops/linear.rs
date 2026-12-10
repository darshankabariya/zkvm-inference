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
use crate::kinds::Kind;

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
