//! LayerNorm (`SPEC-0003`, section 4.3) and the quantisation of its output for the linear layer after it: a
//! row's mean and the inverse of its deviation, then each element normalised, scaled by the gain, biased and
//! quantised with the row's shift.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `ln1 rows`, `ln2 rows`; `head rows` (the final norm's) | `(t)`; `(t')` | `LnRow` |
//! | `ln1`, `ln2`; `fln` | `(j, t)`; `(j, t')` | `Ln` |
//!
//! Tables: range, small. The final norm reads the residual at the positions before each reply token through the
//! head's two products of the shift of positions ([`super::head::shift_products`]).
use alloc::vec::Vec;
use tensor_full::block::{self as fb, ln, lnrow, qrow, ROW};

use super::{cat, of, own, Cx, Stream};
use crate::circuit::*;
use crate::kinds::Kind;

/// The rows' and the elements' domains of a block's norm, at `dr` and `de` of [`crate::gpt2::bd`].
pub fn cols(cx: &mut Cx, d: &mut [usize], dr: usize, de: usize) {
    let rows: [Side; 0] = [];
    d[dr] = cx.dom(crate::gpt2::bd::NAMES[dr], cx.lt, &rows, lnrow::COLS);
    d[de] = cx.dom(crate::gpt2::bd::NAMES[de], cx.el, &[Side::of(0, cx.s.d)], ln::COLS);
}

/// The final norm's rows and elements, at the positions before each reply token.
pub fn final_cols(cx: &mut Cx) {
    let rows: [Side; 0] = [];
    cx.at.hrows = cx.dom("head rows", cx.lr, &rows, lnrow::COLS);
    cx.at.fln = cx.dom("fln", cx.hrl, &[Side::of(0, cx.s.d)], ln::COLS);
}

fn row_kind(cx: &Cx) -> Kind {
    Kind::B(fb::Kind::LnRow { n: cx.s.d as u64, pad: cx.s.d as u64, bits: cx.bdims.bits_d() })
}

/// Block `l`'s norm of the stream `x`: rows `dr`, elements `de`, the gain and the bias, `k` the shift of the
/// linear layer after it.
#[allow(clippy::too_many_arguments)]
pub fn block(cx: &mut Cx, l: usize, dr: usize, de: usize, x: Stream, k: usize, gain: usize, bias: usize) {
    let scalar: Vec<At> = Vec::new();
    let (dl, lt, el) = (cx.dl, cx.lt, cx.el);
    let row_d = span(dl, el);
    let sum_d = |col: usize| Src::C(col, cat(halves(dl), span(0, lt)));
    let (cr, ce) = (cx.c(l, dr).to_vec(), cx.c(l, de).to_vec());
    let mut i = own(&cr, lt);
    i.extend([sum_d(x.0), sum_d(x.1), sum_d(ce[ln::DSQ]), sum_d(ce[ln::MARK]), sum_d(ce[ln::MV])]);
    i.extend([Src::W(cx.w.header, cx.eps_map.clone()), Src::W(k, scalar)]);
    let kind = row_kind(cx);
    cx.add(crate::gpt2::bd::NAMES[dr], lt, 3, kind, i, Vec::new());
    let mut i = own(&ce, el);
    i.extend([Src::C(x.0, span(0, el)), Src::C(x.1, span(0, el))]);
    i.extend([Src::C(cr[lnrow::MEAN], row_d.clone()), Src::C(cr[lnrow::INV], row_d.clone())]);
    i.extend(of(&cr, lnrow::GL, ROW, &row_d));
    i.extend(of(&cr, qrow::G, ROW, &row_d));
    i.extend([Src::W(gain, span(0, dl)), Src::W(bias, span(0, dl)), Src::P(Pub::Below(cx.s.d as u64), span(0, dl))]);
    let inside = cx.in_d.clone();
    cx.add(crate::gpt2::bd::NAMES[de], el, 6, Kind::B(fb::Kind::Ln { bits: cx.bdims.bits_d() }), i, inside);
}

/// The final norm, of the residual at the positions before each reply token (the head's products `ysum` and
/// `ysh`), quantised with the head's shift.
pub fn final_norm(cx: &mut Cx) {
    let scalar: Vec<At> = Vec::new();
    let (dl, lr, hrl) = (cx.dl, cx.lr, cx.hrl);
    let row_h = span(dl, hrl);
    let ch = cx.cols[cx.at.hrows].clone();
    let cf = cx.cols[cx.at.fln].clone();
    let sum_h = |col: usize| Src::C(col, cat(halves(dl), span(0, lr)));
    let mut i = own(&ch, lr);
    i.extend([Src::Y(cx.at.ysum), Src::P(Pub::Zero, Vec::new()), sum_h(cf[ln::DSQ]), sum_h(cf[ln::MARK]), sum_h(cf[ln::MV])]);
    i.extend([Src::W(cx.w.header, cx.eps_map.clone()), Src::W(cx.w.head_k, scalar)]);
    let kind = row_kind(cx);
    cx.add("head rows", lr, 3, kind, i, Vec::new());
    let mut i = own(&cf, hrl);
    i.extend([Src::Y(cx.at.ysh), Src::P(Pub::Zero, Vec::new())]);
    i.extend([Src::C(ch[lnrow::MEAN], row_h.clone()), Src::C(ch[lnrow::INV], row_h.clone())]);
    i.extend(of(&ch, lnrow::GL, ROW, &row_h));
    i.extend(of(&ch, qrow::G, ROW, &row_h));
    i.extend([Src::W(cx.w.lnf_g, span(0, dl)), Src::W(cx.w.lnf_b, span(0, dl)), Src::P(Pub::Below(cx.s.d as u64), span(0, dl))]);
    let inside = cx.in_d.clone();
    cx.add("fln", hrl, 6, Kind::B(fb::Kind::Ln { bits: cx.bdims.bits_d() }), i, inside);
}
