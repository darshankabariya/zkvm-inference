//! RMSNorm (`SPEC-0004`, section 4.3; milestone M29): a row's `floor(ss / n) + eps`, its scale, square root and
//! reciprocal, then each element normalised and scaled by the gain (Gemma 3's gain plus one is the file's: the
//! converter adds the one); and the norms on the queries and keys (each head's entries a row), and the rows of the
//! norms after each half block, whose elements are the residual's domains ([`super::residual`]).
//!
//! | Domain | Indices | Kind |
//! |---|---|---|
//! | `n1 rows`, `n3 rows`; `head rows` (the final norm's) | `(t)`; `(t')` | `NormRow`: Quantise's row and RMSNorm's |
//! | `n1`, `n3`; `fln` | `(j, t)`; `(j, t')` | `NormEl`: the square, the normalisation, the gain, Quantise |
//! | `q`, `k` | `(i, b, t, h)`, `(i, b, t, g)` | `QkPre`: product 1's query or key requantised and clamped to 2^26 - 1, and its head's norm `o` |
//! | `q rows`, `k rows` | `(t, h)`, `(t, g)` | `StatRow`: RMSNorm's row over a head's `d_head` entries |
//! | `r1 rows`, `r2 rows` | `(t)` | `StatRow`: the rows of the norms after each half block |
//!
//! Tables: range, small. The final norm reads the residual at the positions before each reply token through the
//! head's product of the shift of positions ([`super::head::r_shift_product`]).
//!
//! Llama 3 (milestone M30, `SPEC-0005`, section 4.3): RMSNorm without the gain's offset one (the gain is the file's
//! either way), its input a residual within 2^24 - 1 (`NormEl`'s `res`, and the bound of a row's quotient,
//! [`rms::q2_bits`]); no norms on the queries and keys or after a half block.
use alloc::vec::Vec;
use tensor_full::block::{qrow, ROW};

use super::{cat, of, own, Stream};
use crate::circuit::*;
use crate::kinds::{g, nel, nrow, qk, rms, strow, Kind};
use crate::rotary::{rd, rp, Rx};

/// The rows' and the elements' domains of a block's norm before a linear layer, at `dr` and `de` of [`rd`].
pub fn r_cols(cx: &mut Rx, d: &mut [usize], dr: usize, de: usize) {
    let rows: [Side; 0] = [];
    d[dr] = cx.dom(rd::NAMES[dr], cx.lt, &rows, nrow::COLS);
    d[de] = cx.dom(rd::NAMES[de], cx.el, &[Side::of(0, cx.s.d)], nel::COLS);
}

/// The final norm's rows and elements, at the positions before each reply token.
pub fn final_cols(cx: &mut Rx) {
    let rows: [Side; 0] = [];
    cx.at.hrows = cx.dom("head rows", cx.lr, &rows, nrow::COLS);
    cx.at.fln = cx.dom("fln", cx.hrl, &[Side::of(0, cx.s.d)], nel::COLS);
}

/// The query heads' (or with `keys` the key-value heads') count, variables, and domains `(elements, rows)`.
fn heads(cx: &Rx, keys: bool) -> (usize, u32, usize, usize) {
    if keys {
        (cx.s.kv_heads, cx.gl, rd::K, rd::KR)
    } else {
        (cx.s.heads, cx.hl, rd::Q, rd::QR)
    }
}

/// The queries' (or the keys') domain before the rotation, and its heads' rows.
pub fn qk_cols(cx: &mut Rx, d: &mut [usize], keys: bool) {
    let (n_h, hl, de, dr) = heads(cx, keys);
    let (ci, lt) = (cx.ci, cx.lt);
    d[de] = cx.dom(rd::NAMES[de], ci + lt + hl, &[Side::of(0, cx.s.half()), Side::of(ci + lt, n_h)], qk::COLS);
    d[dr] = cx.dom(rd::NAMES[dr], lt + hl, &[Side::of(lt, n_h)], strow::COLS);
}

/// Block `l`'s norm of the stream `x`: rows `dr`, elements `de`, the gain and `eps`, `k` the shift of the linear
/// layer after it.
#[allow(clippy::too_many_arguments)]
pub fn r_block(cx: &mut Rx, l: usize, dr: usize, de: usize, x: Stream, k: usize, gain: usize, eps: usize) {
    let scalar: Vec<At> = Vec::new();
    let (dl, lt, el) = (cx.dl, cx.lt, cx.el);
    let row_d = span(dl, el);
    let sum_d = |col: usize| Src::C(col, cat(halves(dl), span(0, lt)));
    let (cr, ce) = (cx.c(l, dr).to_vec(), cx.c(l, de).to_vec());
    let mut i = own(&cr, lt);
    i.extend([sum_d(ce[nel::DSQ]), sum_d(ce[nel::MARK]), sum_d(ce[nel::MV]), Src::W(eps, scalar.clone()), Src::W(k, scalar)]);
    let kind = Kind::NormRow { n: cx.s.d as u64, bits: cx.s.bits_d(), q2: rms::q2_bits(cx.s.res_max()) };
    cx.add(rd::NAMES[dr], lt, 3, kind, i, Vec::new());
    let mut i = own(&ce, el);
    i.extend([Src::C(x.0, span(0, el)), Src::C(x.1, span(0, el)), Src::C(cr[nrow::RMS + rms::INV], row_d.clone())]);
    i.extend(of(&cr, nrow::RMS + rms::GL, ROW, &row_d));
    i.extend(of(&cr, qrow::G, ROW, &row_d));
    i.push(Src::W(gain, span(0, dl)));
    let inside = cx.below(0, cx.s.d);
    cx.add(rd::NAMES[de], el, 6, Kind::NormEl { bits: cx.s.bits_d(), res: cx.s.res_max() }, i, inside);
}

/// Block `l`'s queries (or keys) before their rotation: product 1's part requantised with `ATTN_M`'s part (a view at
/// the domain's indices, [`super::linear::r_views`]) and the shift of `n1 rows`, clamped, normalised over each
/// head's entries with `QN_G` (`KN_G`); then the heads' rows.
pub fn qk_domains(cx: &mut Rx, l: usize, keys: bool) {
    let (n_h, hl, de, dr) = heads(cx, keys);
    let wl = cx.w.layers[l];
    let (gain, eps) = if keys { (wl.kn_g, wl.kn_eps) } else { (wl.qn_g, wl.qn_eps) };
    let p = cx.at.bprod[l];
    let (py, pm) = if keys { (p[rp::K], p[rp::MK]) } else { (p[rp::Q], p[rp::MQ]) };
    let (ci, lt) = (cx.ci, cx.lt);
    let n = ci + lt + hl;
    let row = span(ci, n);
    let (ce, cr) = (cx.c(l, de).to_vec(), cx.c(l, dr).to_vec());
    let mut i = own(&ce, n);
    i.extend([Src::Y(py), Src::Y(pm)]);
    i.extend(of(cx.c(l, rd::N1R), qrow::GN, ROW, &span(ci, ci + lt)));
    i.push(Src::C(cr[strow::RMS + rms::INV], row.clone()));
    i.extend(of(&cr, strow::RMS + rms::GL, ROW, &row));
    i.push(Src::W(gain, span(0, ci)));
    let inside = cx.in_heads(ci + lt, n_h);
    cx.add(rd::NAMES[de], n, 6, Kind::QkPre, i, inside);
    let mut i = own(&cr, lt + hl);
    i.extend([Src::C(ce[qk::DSQ], cat(halves(ci), span(0, lt + hl))), Src::W(eps, Vec::new())]);
    let inside = cx.below(lt, n_h);
    cx.add(rd::NAMES[dr], lt + hl, 3, Kind::StatRow { n: cx.s.dh as u64, q2: rms::q2_bits(g::RN_MAX) }, i, inside);
}

/// The final norm, of the residual at the positions before each reply token (the head's product `ysh`), quantised
/// with the head's shift.
pub fn final_norm(cx: &mut Rx) {
    let scalar: Vec<At> = Vec::new();
    let (dl, lr, hrl) = (cx.dl, cx.lr, cx.hrl);
    let row_h = span(dl, hrl);
    let ch = cx.cols[cx.at.hrows].clone();
    let cf = cx.cols[cx.at.fln].clone();
    let sum_h = |col: usize| Src::C(col, cat(halves(dl), span(0, lr)));
    let mut i = own(&ch, lr);
    i.extend([sum_h(cf[nel::DSQ]), sum_h(cf[nel::MARK]), sum_h(cf[nel::MV])]);
    i.extend([Src::W(cx.w.nf_eps, scalar.clone()), Src::W(cx.w.head_k, scalar)]);
    let kind = Kind::NormRow { n: cx.s.d as u64, bits: cx.s.bits_d(), q2: rms::q2_bits(cx.s.res_max()) };
    cx.add("head rows", lr, 3, kind, i, Vec::new());
    let mut i = own(&cf, hrl);
    i.extend([Src::Y(cx.at.ysh), Src::P(Pub::Zero, Vec::new()), Src::C(ch[nrow::RMS + rms::INV], row_h.clone())]);
    i.extend(of(&ch, nrow::RMS + rms::GL, ROW, &row_h));
    i.extend(of(&ch, qrow::G, ROW, &row_h));
    i.push(Src::W(cx.w.nf_g, span(0, dl)));
    let inside = cx.below(0, cx.s.d);
    cx.add("fln", hrl, 6, Kind::NormEl { bits: cx.s.bits_d(), res: cx.s.res_max() }, i, inside);
}
