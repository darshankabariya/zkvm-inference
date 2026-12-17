//! RMSNorm's witness (`tensor_model::ops::rmsnorm`, milestone M29): a row's `floor(ss / n) + eps`, its scale, square
//! root and reciprocal, each element normalised and scaled by its gain, with Quantise after it or not; and the norms
//! on the queries and keys, a head's entries a row. `SPEC-0004`, section 4.3, as crates/gemma3's `rms_norm`.
use crate::rotary::RW;
use intgpt2_model::prim::{bitlen, isqrt};
use tensor_full::block::lnrow;
use tensor_model::kinds::{g, nel, nrow, qk, rms, strow};
use tensor_model::rotary::{rd, Model as RModel};

use super::linear::{quantise, QCols};
#[allow(unused_imports)]
use crate::witness::*;

/// The two cells' widths of a value + `b` (and of `b` less it) in a clamp to `[-b, b]` (`clamp_wide`).
pub(crate) fn wide(b: i64) -> [u32; 2] {
    [16, bitlen(2 * b as u64) - 16]
}

/// The cells of `clamp_wide`: `o + b` and `b - o`, two cells each from `c`, and the flag at `f`; returns the
/// clamped value.
pub(crate) fn clamp_cells(w: &mut Wr, d: usize, c: usize, f: usize, at: usize, r: i64, b: i64) -> i64 {
    let (o, fl) = clamp(r, b);
    let widths = wide(b);
    w.cells(d, c, at, (o + b) as i128, &widths);
    w.cells(d, c + 2, at, (b - o) as i128, &widths);
    w.set(d, f, at, fl);
    o
}

/// RMSNorm's row of the values `x`, each within `bound` (`SPEC-0004`, 4.3): its cells from `at` ([`rms`]) in domain
/// `dr` at place `t`, the quotient in the cells of [`rms::q2_bits`] of `bound`, as the row's kind holds it. Returns
/// `inv = floor(2^62 / s)` and the normalisation's shift `38 - h`.
pub(crate) fn rms_row(w: &mut Wr, dr: usize, at: usize, t: usize, x: &[i64], bound: u64, eps: i64) -> (i64, u32) {
    let n = x.len() as i64;
    let ss: i64 = x.iter().map(|&v| v * v).sum();
    let q2 = ss / n;
    let ms = q2 + eps;
    let h = (62 - bitlen(ms as u64)) >> 1;
    let vh = (ms as u64) << (2 * h);
    let sr = isqrt(vh);
    let inv = (1u64 << 62) / sr;
    let shift = 62 - g::NRM_FRAC - h;
    w.cells(dr, at + rms::Q2, t, q2 as i128, &rms::q2_w(rms::q2_bits(bound)));
    w.set(dr, at + rms::REM2, t, ss - n * q2);
    w.setu(dr, at + rms::H, t, h as u64);
    w.setu(dr, at + rms::P4, t, 1 << (2 * h));
    w.setu(dr, at + rms::LO, t, 1 << (60 - 2 * h));
    w.setu(dr, at + rms::HI, t, 1 << (62 - 2 * h));
    w.cells(dr, at + rms::B1, t, ms as i128 - (1i128 << (60 - 2 * h)), &lnrow::B_W);
    w.cells(dr, at + rms::B2, t, (1i128 << (62 - 2 * h)) - 1 - ms as i128, &lnrow::B_W);
    w.cells(dr, at + rms::SC, t, sr as i128 - (1 << 30), &lnrow::SC_W);
    let dd = vh as i128 - (sr as i128) * (sr as i128);
    w.cells(dr, at + rms::D1, t, dd, &lnrow::D_W);
    w.cells(dr, at + rms::D2, t, 2 * sr as i128 - dd, &lnrow::D_W);
    w.setu(dr, at + rms::INV, t, inv);
    w.cells(dr, at + rms::IC, t, inv as i128 - 1, &lnrow::D_W);
    let rr = (1i128 << 62) - (inv as i128) * (sr as i128);
    w.cells(dr, at + rms::R3, t, rr, &lnrow::R3_W);
    w.cells(dr, at + rms::R3B, t, sr as i128 - 1 - rr, &lnrow::R3_W);
    w.setu(dr, at + rms::SL, t, shift as u64);
    w.row(dr, at + rms::GL, t, shift);
    (inv as i64, shift)
}

/// One element: `m = rshr(x inv, shift)` and `o = rshr(m gain, 20)`, the two roundings' cells at `u1` and `u2` of
/// domain `de` at place `at`; returns `o`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn rms_el(w: &mut Wr, de: usize, u1: usize, u2: usize, at: usize, x: i64, inv: i64, shift: u32, gain: i32) -> i64 {
    let m = w.round(de, u1, at, x as i128 * inv as i128, shift);
    w.round(de, u2, at, m as i128 * gain as i128, g::GAIN_SHIFT)
}

/// RMSNorm and Quantise of every row of `xs` (rows of `d`, places `j + 2^dl t`, each value within `res`, the form's
/// residual bound): the rows' cells in `dr` (Quantise's, then RMSNorm's from [`nrow::RMS`]), the elements' in `de`.
/// Returns the activations and the rows' shifts, as crates/gemma3's `normalise`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn norm(w: &mut Wr, dr: usize, de: usize, d: usize, dl: u32, bits: u32, xs: &[i64], res: u64, gain: &[i32], eps: i64, k: u32) -> (Vec<i64>, Vec<u32>) {
    let tn = xs.len() / d;
    let q = QCols { uq: nel::UQ, cell: nel::CELL, f: nel::F, mark: nel::MARK, mv: nel::MV };
    let mut acts = Vec::with_capacity(tn * d);
    let mut shifts = Vec::with_capacity(tn);
    let mut vals = vec![0i64; d];
    for t in 0..tn {
        let row = &xs[t * d..(t + 1) * d];
        let (inv, shift) = rms_row(w, dr, nrow::RMS, t, row, res, eps);
        for (j, val) in vals.iter_mut().enumerate() {
            let at = j + (t << dl);
            w.set(de, nel::DSQ, at, row[j] * row[j]);
            *val = rms_el(w, de, nel::U1, nel::U2, at, row[j], inv, shift, gain[j]);
        }
        let (a, s_q) = quantise(w, dr, de, q, t, dl, &vals, bits, k);
        acts.extend(a);
        shifts.push(s_q);
    }
    (acts, shifts)
}

/// Block `l`'s queries (with `keys`, its keys) before their rotation (`SPEC-0004`, 4.7, step 3): product 1's output
/// `y` (rows of `r1`) at the heads' entries, requantised by `ATTN_M` with the rows' shifts `s1`, clamped to
/// `RN_MAX`, and normalised over each head's entries with `QN_G` (`KN_G`). Returns the norm's outputs, head after
/// head, each `T` rows of `d_head`.
pub(crate) fn qk(w: &mut Wr, tm: &RModel, rw: &RW, l: usize, keys: bool, y: &[i64], s1: &[u32]) -> Vec<i64> {
    let s = &tm.sizes;
    let layer = &rw.layers[l];
    let dm = &tm.at.blocks[l];
    let (n_h, first, de, dr, nm) = if keys { (s.kv_heads, s.heads, rd::K, rd::KR, layer.kn) } else { (s.heads, 0, rd::Q, rd::QR, layer.qn) };
    let nm = nm.expect("Gemma 3's norms on the queries and keys");
    let lt = tm.dims.log_t;
    let (tn, dh, half, hf) = (1usize << lt, s.dh, s.half(), s.hf_log());
    let (ci, r1) = (hf + 1, (s.heads + 2 * s.kv_heads) * dh);
    let rn = g::RN_MAX as i64;
    let mut x = vec![0i64; dh];
    let mut out = vec![0i64; n_h * tn * dh];
    for t in 0..tn {
        let sh = layer.attn_k - s1[t];
        for h in 0..n_h {
            let row = (first + h) * dh;
            let place = |c: usize| (c % half) + ((c / half) << hf) + (t << ci) + (h << (ci + lt));
            for (c, xc) in x.iter_mut().enumerate() {
                let at = place(c);
                let r = w.round(dm[de], qk::U, at, y[t * r1 + row + c] as i128 * layer.attn_m[row + c] as i128, sh);
                let xv = clamp_cells(w, dm[de], qk::E, qk::F, at, r, rn);
                w.set(dm[de], qk::DSQ, at, xv * xv);
                *xc = xv;
            }
            let (inv, shift) = rms_row(w, dm[dr], strow::RMS, t + (h << lt), &x, g::RN_MAX, nm.eps);
            for (c, &xc) in x.iter().enumerate() {
                let at = place(c);
                let o = rms_el(w, dm[de], qk::U1, qk::U2, at, xc, inv, shift, nm.g[c]);
                w.set(dm[de], qk::O, at, o);
                out[(h * tn + t) * dh + c] = o;
            }
        }
    }
    out
}
