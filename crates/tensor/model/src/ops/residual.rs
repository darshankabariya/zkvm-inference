//! The residual (`SPEC-0003`, section 4.5): a product's output requantised by its multipliers, biased, shifted
//! by its input's quantisation, and added to the residual stream, clamped to the residual's bound.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `r1`, `r2` | `(j, t)` | `Resid` |
//!
//! Tables: range, small.
use tensor_full::block::{self as fb, qrow, resid, ROW};

use super::{of, own, Cx, Stream};
use crate::circuit::*;
use crate::gpt2::bd;
use crate::kinds::Kind;

pub fn cols(cx: &mut Cx, d: &mut [usize], dd: usize) {
    d[dd] = cx.dom(bd::NAMES[dd], cx.el, &[Side::of(0, cx.s.d)], resid::COLS);
}

/// Block `l`'s residual `dd`: product `p`'s output times `m` plus `bias`, shifted by the rows `dr` of its
/// input's quantisation, added to the stream `x`.
#[allow(clippy::too_many_arguments)]
pub fn domain(cx: &mut Cx, l: usize, dd: usize, p: usize, m: usize, bias: usize, dr: usize, x: Stream) {
    let (dl, el) = (cx.dl, cx.el);
    let row_d = span(dl, el);
    let mut i = own(cx.c(l, dd), el);
    i.extend([Src::Y(p), Src::W(m, span(0, dl)), Src::W(bias, span(0, dl))]);
    i.extend(of(cx.c(l, dr), qrow::GN, ROW, &row_d));
    i.extend([Src::C(x.0, span(0, el)), Src::C(x.1, span(0, el))]);
    let inside = cx.in_d.clone();
    cx.add(bd::NAMES[dd], el, 6, Kind::B(fb::Kind::Resid), i, inside);
}

/// The stream after block `l`'s residual `dd`.
pub fn stream(cx: &Cx, l: usize, dd: usize) -> Stream {
    (cx.c(l, dd)[resid::E0], cx.c(l, dd)[resid::E1])
}
