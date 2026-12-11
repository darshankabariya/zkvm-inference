//! The head (`SPEC-0003`, sections 4.9 and 4.10): at the positions before each reply token, the final norm's
//! output times `HEAD_W` (the embedding's matrix: tied), requantised by `HEAD_M`, clamped to 32 bits, and the
//! reply's token the arg-max: the first of the largest logits.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `logits` | `(v, t')` | `Logits` ([`crate::kinds::logits`]) |
//!
//! Tables: range, exceptions. Products: the residual at `t' + P - 1` and its sum over a row (each with the shift
//! of positions, which the verifier computes: the final norm's input), the head's product, the top logit (with
//! the reply's indicator).
use alloc::vec::Vec;
use tensor_full::block::{ln, qrow, resid, ROW};

use super::{cat_s, of, opd, own, Cx};
use crate::circuit::*;
use crate::gpt2::bd;
use crate::kinds::{logits, nel, post, Kind};
use crate::rotary::Rx;

pub fn cols(cx: &mut Cx) {
    cx.at.logits = cx.dom("logits", cx.vrl, &[Side::of(0, cx.s.vocab)], logits::COLS);
}

pub fn domains(cx: &mut Cx) {
    let (vl, vrl) = (cx.vl, cx.vrl);
    let mut i = own(&cx.cols[cx.at.logits], vrl);
    i.extend([Src::Y(cx.at.head), Src::W(cx.w.head_m, span(0, vl))]);
    i.extend(of(&cx.cols[cx.at.hrows], qrow::GN, ROW, &span(vl, vrl)));
    i.extend([Src::Y(cx.at.top), Src::P(Pub::Less { list: List::Reply, v_log: vl }, span(0, vrl))]);
    cx.add("logits", vrl, 5, Kind::Logits, i, Vec::from([(Pub::Below(cx.s.vocab as u64), span(0, vl))]));
}

/// The residual at the positions before each reply token, and its sum over a row: the final norm's input.
pub fn shift_products(cx: &mut Cx) {
    let (dl, lt, lr, hrl) = (cx.dl, cx.lt, cx.lr, cx.hrl);
    let last = cx.c(cx.s.n_layer - 1, bd::R2);
    let e_parts = [(Ref::C(last[resid::E0]), 1), (Ref::C(last[resid::E1]), 1 << 16)];
    let shift = Pub::Shift { k: cx.dims.p() as u64 - 1, t_log: lt };
    cx.products.push(Product {
        dom: cx.at.hrows,
        k: dl + lt,
        batch: Vec::new(),
        a: opd(&e_parts, 0, slots_s(0, dl + lt)),
        b: Opd::Pub { p: shift, slots: cat_s(&[slots_s(dl, dl + lt), slots_o(0, lr)]) },
    });
    cx.products.push(Product {
        dom: cx.at.fln,
        k: lt,
        batch: Vec::new(),
        a: opd(&e_parts, 0, cat_s(&[slots_o(0, dl), slots_s(0, lt)])),
        b: Opd::Pub { p: shift, slots: cat_s(&[slots_s(0, lt), slots_o(dl, hrl)]) },
    });
}

/// The head's product and the top logit.
pub fn products(cx: &mut Cx) {
    let (dl, vl, vrl, lr) = (cx.dl, cx.vl, cx.vrl, cx.lr);
    let amax_d = cx.bdims.amax_d() as i64;
    let cf = &cx.cols[cx.at.fln];
    let p = Product {
        dom: cx.at.logits,
        k: dl,
        batch: Vec::new(),
        a: opd(&[(Ref::C(cf[ln::CELL]), 1)], -amax_d, cat_s(&[slots_s(0, dl), slots_o(vl, vrl)])),
        b: opd(&[(Ref::W(cx.w.head_w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, vl)])),
    };
    cx.products.push(p);
    let cv = &cx.cols[cx.at.logits];
    let p = Product {
        dom: cx.at.logits,
        k: vl,
        batch: (vl..vrl).collect(),
        a: opd(&[(Ref::C(cv[logits::E0]), 1), (Ref::C(cv[logits::E1]), 1 << 16)], 0, cat_s(&[slots_s(0, vl), slots_b(0, lr)])),
        b: Opd::Pub { p: Pub::OneHot { list: List::Reply, v_log: vl }, slots: cat_s(&[slots_s(0, vl), slots_b(0, lr)]) },
    };
    cx.products.push(p);
}

// The decoders with rotated queries and keys (milestone M29, `crate::rotary`): the final norm is RMSNorm, which
// needs no sum of the residual's row: one product of the shift of positions.

pub fn r_cols(cx: &mut Rx) {
    cx.at.logits = cx.dom("logits", cx.vrl, &[Side::of(0, cx.s.vocab)], logits::COLS);
}

pub fn r_domains(cx: &mut Rx) {
    let (vl, vrl) = (cx.vl, cx.vrl);
    let mut i = own(&cx.cols[cx.at.logits], vrl);
    i.extend([Src::Y(cx.at.head), Src::W(cx.w.head_m, span(0, vl))]);
    i.extend(of(&cx.cols[cx.at.hrows], qrow::GN, ROW, &span(vl, vrl)));
    i.extend([Src::Y(cx.at.top), Src::P(Pub::Less { list: List::Reply, v_log: vl }, span(0, vrl))]);
    cx.add("logits", vrl, 5, Kind::Logits, i, Vec::from([(Pub::Below(cx.s.vocab as u64), span(0, vl))]));
}

/// The residual at the positions before each reply token: the final norm's input.
pub fn r_shift_product(cx: &mut Rx) {
    let (dl, lt, hrl) = (cx.dl, cx.lt, cx.hrl);
    let last = cx.c(cx.s.n_layer - 1, crate::rotary::rd::R2);
    let e_parts = [(Ref::C(last[post::XE0]), 1), (Ref::C(last[post::XE1]), 1 << 16)];
    let shift = Pub::Shift { k: cx.dims.p() as u64 - 1, t_log: lt };
    cx.products.push(Product {
        dom: cx.at.fln,
        k: lt,
        batch: Vec::new(),
        a: opd(&e_parts, 0, cat_s(&[slots_o(0, dl), slots_s(0, lt)])),
        b: Opd::Pub { p: shift, slots: cat_s(&[slots_s(0, lt), slots_o(dl, hrl)]) },
    });
}

/// The head's product and the top logit.
pub fn r_products(cx: &mut Rx) {
    let (dl, vl, vrl, lr) = (cx.dl, cx.vl, cx.vrl, cx.lr);
    let amax_d = (1i64 << cx.s.bits_d()) - 1;
    let cf = &cx.cols[cx.at.fln];
    let p = Product {
        dom: cx.at.logits,
        k: dl,
        batch: Vec::new(),
        a: opd(&[(Ref::C(cf[nel::CELL]), 1)], -amax_d, cat_s(&[slots_s(0, dl), slots_o(vl, vrl)])),
        b: opd(&[(Ref::W(cx.w.head_w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, vl)])),
    };
    cx.products.push(p);
    let cv = &cx.cols[cx.at.logits];
    let p = Product {
        dom: cx.at.logits,
        k: vl,
        batch: (vl..vrl).collect(),
        a: opd(&[(Ref::C(cv[logits::E0]), 1), (Ref::C(cv[logits::E1]), 1 << 16)], 0, cat_s(&[slots_s(0, vl), slots_b(0, lr)])),
        b: Opd::Pub { p: Pub::OneHot { list: List::Reply, v_log: vl }, slots: cat_s(&[slots_s(0, vl), slots_b(0, lr)]) },
    };
    cx.products.push(p);
}
