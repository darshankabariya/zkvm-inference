//! The residual (`SPEC-0003`, section 4.5): a product's output requantised by its multipliers, biased, shifted
//! by its input's quantisation, and added to the residual stream, clamped to the residual's bound.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `r1`, `r2` | `(j, t)` | `Resid` |
//!
//! Tables: range, small.
use alloc::vec::Vec;
use tensor_full::block::{self as fb, qrow, resid, ROW};

use super::{cat, of, own, Cx, Stream};
use crate::circuit::*;
use crate::gpt2::bd;
use crate::kinds::{g, post, rms, strow, Kind};
use crate::rotary::{rd, Rx};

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

// The decoders with rotated queries and keys (milestone M29, `crate::rotary`): the norm after each half block
// (`SPEC-0004`, sections 4.7 and 4.9, steps 8 and 9 and 6 and 7): a product's output requantised (no bias) and
// clamped to 2^26 - 1, normalised over its row with its gain, `rshr(., 12)` added to the residual and clamped to
// 2^26 - 1 (`PostResid`); the norm's rows (`StatRow`, [`super::rmsnorm`]). Llama 3's (milestone M30, `SPEC-0005`,
// 4.7 step 8 and 4.9 step 6) has no norm there: GPT-2's `Resid` without a bias, the residual's bound 2^24 - 1, and
// no rows.

pub fn r_cols(cx: &mut Rx, d: &mut [usize], de: usize, dr: usize) {
    if cx.s.llama() {
        d[de] = cx.dom(rd::NAMES[de], cx.el, &[Side::of(0, cx.s.d)], resid::COLS);
        return;
    }
    let rows: [Side; 0] = [];
    d[de] = cx.dom(rd::NAMES[de], cx.el, &[Side::of(0, cx.s.d)], post::COLS);
    d[dr] = cx.dom(rd::NAMES[dr], cx.lt, &rows, strow::COLS);
}

/// Block `l`'s addition `de` of product `py` (its multiplier `m`, its shift the rows `dq`'s) to the stream `x`, after
/// the norm of the rows `dr` (its gain and `eps`).
#[allow(clippy::too_many_arguments)]
pub fn r_domain(cx: &mut Rx, l: usize, de: usize, dr: usize, dq: usize, py: usize, m: usize, gain: usize, eps: usize, x: Stream) {
    let (dl, lt, el) = (cx.dl, cx.lt, cx.el);
    let row_d = span(dl, el);
    if cx.s.llama() {
        let mut i = own(cx.c(l, de), el);
        i.extend([Src::Y(py), Src::W(m, span(0, dl)), Src::P(Pub::Zero, Vec::new())]);
        i.extend(of(cx.c(l, dq), qrow::GN, ROW, &row_d));
        i.extend([Src::C(x.0, span(0, el)), Src::C(x.1, span(0, el))]);
        let inside = cx.below(0, cx.s.d);
        cx.add(rd::NAMES[de], el, 6, Kind::B(fb::Kind::Resid), i, inside);
        return;
    }
    let (ce, cr) = (cx.c(l, de).to_vec(), cx.c(l, dr).to_vec());
    let mut i = own(&ce, el);
    i.extend([Src::Y(py), Src::W(m, span(0, dl))]);
    i.extend(of(cx.c(l, dq), qrow::GN, ROW, &row_d));
    i.push(Src::C(cr[strow::RMS + rms::INV], row_d.clone()));
    i.extend(of(&cr, strow::RMS + rms::GL, ROW, &row_d));
    i.extend([Src::W(gain, span(0, dl)), Src::C(x.0, span(0, el)), Src::C(x.1, span(0, el))]);
    let inside = cx.below(0, cx.s.d);
    cx.add(rd::NAMES[de], el, 6, Kind::PostResid, i, inside);
    let mut i = own(&cr, lt);
    i.extend([Src::C(ce[post::DSQ], cat(halves(dl), span(0, lt))), Src::W(eps, Vec::new())]);
    cx.add(rd::NAMES[dr], lt, 3, Kind::StatRow { n: cx.s.d as u64, q2: rms::q2_bits(g::RN_MAX) }, i, Vec::new());
}

/// The residual stream after block `l`'s addition `de`: its value plus the residual's bound, in two cells.
pub fn r_stream(cx: &Rx, l: usize, de: usize) -> Stream {
    let c = cx.c(l, de);
    if cx.s.llama() {
        (c[resid::E0], c[resid::E1])
    } else {
        (c[post::XE0], c[post::XE1])
    }
}
