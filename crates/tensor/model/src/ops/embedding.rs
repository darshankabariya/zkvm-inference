//! The embedding (`SPEC-0003`, section 4.2), with learned positions: `rshr(HEAD_W[k][j] EMB_M[k] EMB_C[j],
//! EMB_K) + WPE[t][j]` for the token `k` at `t`, clamped to the residual's bound. The token's row of the head's
//! matrix (the embedding is tied) and its multiplier are products with the token's indicator, which the verifier
//! computes.
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `emb row` | one | `Head`: the row of `EMB_K`'s shift |
//! | `embed` | `(j, t)` | `Embed` ([`crate::kinds::emb`]) |
//!
//! Tables: range, small. Products: `HEAD_W[k][j]` and `EMB_M[k]`, each with the token's indicator.
use alloc::vec::Vec;
use tensor_full::block::{head, ROW};

use super::{cat, cat_s, of, opd, own, Cx, Stream};
use crate::circuit::*;
use crate::kinds::{emb, Kind};
use crate::rotary::Rx;

pub fn cols(cx: &mut Cx) {
    let rows: [Side; 0] = [];
    cx.at.emb_row = cx.dom("emb row", 0, &rows, head::COLS);
    cx.at.embed = cx.dom("embed", cx.el, &[Side::of(0, cx.s.d)], emb::COLS);
}

pub fn domains(cx: &mut Cx) {
    let scalar: Vec<At> = Vec::new();
    let w = &cx.w;
    let mut i = own(&cx.cols[cx.at.emb_row], 0);
    i.push(Src::W(w.emb_k, scalar.clone()));
    cx.add("emb row", 0, 2, Kind::B(tensor_full::block::Kind::Head), i, Vec::new());
    let w = &cx.w;
    let mut i = own(&cx.cols[cx.at.embed], cx.el);
    i.extend([Src::Y(cx.at.y1), Src::Y(cx.at.y2), Src::W(w.emb_c, span(0, cx.dl))]);
    i.extend(of(&cx.cols[cx.at.emb_row], head::G, ROW, &scalar));
    // The learned positions: WPE at the request's positions.
    i.push(Src::W(w.wpe, cat(span(0, cx.el), bits(0, cx.s.ctx_log() - cx.lt))));
    let inside = cx.in_d.clone();
    cx.add("embed", cx.el, 5, Kind::Embed, i, inside);
}

/// The residual stream after the embedding.
pub fn stream(cx: &Cx) -> Stream {
    (cx.cols[cx.at.embed][emb::E0], cx.cols[cx.at.embed][emb::E1])
}

pub fn products(cx: &mut Cx) {
    let (dl, el, vl) = (cx.dl, cx.el, cx.vl);
    let one_hot_in = Opd::Pub { p: Pub::OneHot { list: List::Input, v_log: vl }, slots: cat_s(&[slots_s(0, vl), slots_o(dl, el)]) };
    cx.products.push(Product {
        dom: cx.at.embed,
        k: vl,
        batch: Vec::new(),
        a: opd(&[(Ref::W(cx.w.head_w), 1)], 0, cat_s(&[slots_o(0, dl), slots_s(0, vl)])),
        b: one_hot_in.clone(),
    });
    cx.products.push(Product { dom: cx.at.embed, k: vl, batch: Vec::new(), a: opd(&[(Ref::W(cx.w.emb_m), 1)], 0, slots_s(0, vl)), b: one_hot_in });
}

// The decoders with rotated queries and keys (milestone M29, `crate::rotary`): no learned positions; the bias
// `EMB_B[j]` in their place (`SPEC-0004`, section 4.2: the scale by the square root of the width is in `EMB_M` and
// `EMB_C`, the converter's), and the residual's bound 2^26 - 1 (`GEmbed`).

pub fn r_cols(cx: &mut Rx) {
    let rows: [Side; 0] = [];
    cx.at.emb_row = cx.dom("emb row", 0, &rows, head::COLS);
    cx.at.embed = cx.dom("embed", cx.el, &[Side::of(0, cx.s.d)], emb::COLS);
}

pub fn r_domains(cx: &mut Rx) {
    let scalar: Vec<At> = Vec::new();
    let mut i = own(&cx.cols[cx.at.emb_row], 0);
    i.push(Src::W(cx.w.emb_k, scalar.clone()));
    cx.add("emb row", 0, 2, Kind::B(tensor_full::block::Kind::Head), i, Vec::new());
    let mut i = own(&cx.cols[cx.at.embed], cx.el);
    i.extend([Src::Y(cx.at.y1), Src::Y(cx.at.y2), Src::W(cx.w.emb_c, span(0, cx.dl))]);
    i.extend(of(&cx.cols[cx.at.emb_row], head::G, ROW, &scalar));
    i.push(Src::W(cx.w.emb_b, span(0, cx.dl)));
    let inside = cx.below(0, cx.s.d);
    cx.add("embed", cx.el, 5, Kind::GEmbed { res: cx.s.res_max() }, i, inside);
}

/// The residual stream after the embedding.
pub fn r_stream(cx: &Rx) -> Stream {
    (cx.cols[cx.at.embed][emb::E0], cx.cols[cx.at.embed][emb::E1])
}

/// The embedding's two products: the token's row of `HEAD_W` (Llama 3's `EMB_W` where it is not tied, milestone
/// M30) and its `EMB_M`.
pub fn r_products(cx: &mut Rx) {
    let (dl, el, vl) = (cx.dl, cx.el, cx.vl);
    let e = if cx.s.tied() { cx.w.head_w } else { cx.w.emb_w };
    let one_hot_in = Opd::Pub { p: Pub::OneHot { list: List::Input, v_log: vl }, slots: cat_s(&[slots_s(0, vl), slots_o(dl, el)]) };
    cx.products.push(Product {
        dom: cx.at.embed,
        k: vl,
        batch: Vec::new(),
        a: opd(&[(Ref::W(e), 1)], 0, cat_s(&[slots_o(0, dl), slots_s(0, vl)])),
        b: one_hot_in.clone(),
    });
    cx.products.push(Product { dom: cx.at.embed, k: vl, batch: Vec::new(), a: opd(&[(Ref::W(cx.w.emb_m), 1)], 0, slots_s(0, vl)), b: one_hot_in });
}
