//! The activation by a table (`SPEC-0003`, section 4.7): product 5's output requantised by `FC_M` and biased
//! (`FC_B`), clamped to the table's input, looked up in `GELU` (GPT-2's GELU in its tanh form; inputs beyond the
//! table's half go to zero or to themselves), and quantised for the linear layer after it.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `mlp` | `(i, t)` | `Mlp` |
//!
//! Tables: range, small, `GELU`.
use tensor_full::block::{self as fb, mlp, prod, qrow, ROW};

use super::{of, own, Cx};
use crate::circuit::*;
use crate::gpt2::bd;
use crate::kinds::Kind;

pub fn cols(cx: &mut Cx, d: &mut [usize]) {
    d[bd::MLP] = cx.dom("mlp", cx.ml, &[Side::of(0, cx.s.f)], mlp::COLS);
}

pub fn domain(cx: &mut Cx, l: usize) {
    let (fl, ml) = (cx.fl, cx.ml);
    let wl = cx.w.layers[l];
    let row_f = span(fl, ml);
    let mut i = own(cx.c(l, bd::MLP), ml);
    i.extend([Src::Y(cx.at.bprod[l][prod::FC]), Src::W(wl.fc_m, span(0, fl)), Src::W(wl.fc_b, span(0, fl))]);
    i.extend(of(cx.c(l, bd::LN2R), qrow::GN, ROW, &row_f));
    i.extend(of(cx.c(l, bd::MLPR), qrow::G, ROW, &row_f));
    i.push(Src::P(Pub::Below(cx.s.f as u64), span(0, fl)));
    let kind = Kind::B(fb::Kind::Mlp { bits: cx.bdims.bits_f(), half_gelu: cx.bdims.half_gelu() });
    let inside = cx.in_f.clone();
    cx.add("mlp", ml, 7, kind, i, inside);
}
