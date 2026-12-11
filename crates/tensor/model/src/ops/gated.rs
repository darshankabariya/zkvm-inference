//! The gated MLP (`SPEC-0004`, section 4.9; milestone M29): product 5's two halves, the first requantised, clamped
//! to 2^24 and taken through GELU's tanh form (the table `GELU` of `R`, with GPT-2's branches beyond it), the second
//! requantised and clamped to 2^24 - 1; their product `rshr(., 12)`, quantised with the row's shift for product 6.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `mlp` | `(i, t)` | `Gated` |
//!
//! Products: `FC_W`'s two halves (the file's first `d_mlp` rows, then the next), each times `n3`'s output. The rows
//! of Quantise are [`super::linear::r_rows_domain`]'s. Tables: range, small, GELU, exceptions.
use alloc::vec::Vec;
use tensor_full::block::{qrow, ROW};

use super::{cat_s, of, opd, own};
use crate::circuit::*;
use crate::kinds::{gated, nel, Kind};
use crate::rotary::{rd, rp, Rx};

pub fn cols(cx: &mut Rx, d: &mut [usize]) {
    d[rd::MLP] = cx.dom("mlp", cx.ml, &[Side::of(0, cx.s.f)], gated::COLS);
}

pub fn domain(cx: &mut Rx, l: usize) {
    let (fl, ml) = (cx.fl, cx.ml);
    let wl = cx.w.layers[l];
    let p = cx.at.bprod[l];
    let mut i = own(cx.c(l, rd::MLP), ml);
    i.extend([Src::Y(p[rp::GATE]), Src::Y(p[rp::UP]), Src::W(wl.fc_m_g, span(0, fl)), Src::W(wl.fc_m_u, span(0, fl))]);
    i.extend(of(cx.c(l, rd::N3R), qrow::GN, ROW, &span(fl, ml)));
    i.extend(of(cx.c(l, rd::MLPR), qrow::G, ROW, &span(fl, ml)));
    let inside = cx.below(0, cx.s.f);
    cx.add("mlp", ml, 6, Kind::Gated { bits: cx.s.bits_f(), half_gelu: cx.s.half_gelu() }, i, inside);
}

/// Product 5 of block `l`, its two halves.
pub fn products(cx: &mut Rx, l: usize) {
    let (dl, fl, ml) = (cx.dl, cx.fl, cx.ml);
    let amax_d = (1i64 << cx.s.bits_d()) - 1;
    let wl = cx.w.layers[l];
    for w in [wl.fc_w_g, wl.fc_w_u] {
        let p = Product {
            dom: cx.at.blocks[l][rd::MLP],
            k: dl,
            batch: Vec::new(),
            a: opd(&[(Ref::C(cx.c(l, rd::N3)[nel::CELL]), 1)], -amax_d, cat_s(&[slots_s(0, dl), slots_o(fl, ml)])),
            b: opd(&[(Ref::W(w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, fl)])),
        };
        cx.products.push(p);
    }
}
