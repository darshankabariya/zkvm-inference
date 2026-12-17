//! The residual's witness (`tensor_model::ops::residual`): a product's output requantised, biased, and added to the
//! residual stream, clamped.
use intgpt2_model::consts as spec;
use tensor_full::block::{self as fb, resid};
use crate::rotary::NormW;
use tensor_model::gpt2::Sizes;
use tensor_model::kinds::{g, post, strow};

use super::rmsnorm::{clamp_cells, rms_el, rms_row};

#[allow(unused_imports)]
use crate::witness::*;

/// A product's output requantised, with its bias, and added to the residual `xs` (`SPEC-0003`, 4.5): the
/// columns of domain `dd`. Returns the new residual.
#[allow(clippy::too_many_arguments)]
pub(crate) fn residual(w: &mut Wr, dd: usize, s: &Sizes, xs: &[i64], y: &[i64], m: &[i32], bias: &[i32], k: u32, shifts: &[u32]) -> Vec<i64> {
    let (d, dl) = (s.d, s.d_log());
    let tn = xs.len() / d;
    let rm = spec::RES_MAX;
    let mut out = vec![0i64; tn * d];
    for t in 0..tn {
        let sn = k - shifts[t];
        for j in 0..d {
            let at = j + (t << dl);
            let delta = w.round(dd, resid::U, at, y[t * d + j] as i128 * m[j] as i128, sn) + bias[j] as i64;
            let (o, fl) = clamp(xs[t * d + j] + delta, rm);
            w.cells(dd, resid::E0, at, (o + rm) as i128, &fb::RES_W);
            w.cells(dd, resid::D0, at, (rm - o) as i128, &fb::RES_W);
            w.set(dd, resid::F, at, fl);
            out[t * d + j] = o;
        }
    }
    out
}

/// The end of a half block of the rotated decoders (milestone M29, `SPEC-0004`, 4.7 steps 8 and 9, 4.9 steps 6 and
/// 7, as crates/gemma3's `add_normed`): each row of a product's output `y` requantised by `m` with the shift `k -
/// shifts[t]` and clamped to `RN_MAX`, normalised with the norm `nm` (its rows' cells in `dr`), and `rshr(., 12)` of
/// it added to the residual `xs`, clamped to `RES_MAX`: the elements' cells in `de`. Returns the new residual.
#[allow(clippy::too_many_arguments)]
pub(crate) fn post(w: &mut Wr, de: usize, dr: usize, d: usize, dl: u32, xs: &[i64], y: &[i64], m: &[i32], k: u32, shifts: &[u32], nm: NormW) -> Vec<i64> {
    let tn = xs.len() / d;
    let (rn, rm) = (g::RN_MAX as i64, g::RES_MAX as i64);
    let mut out = vec![0i64; tn * d];
    let mut u = vec![0i64; d];
    for t in 0..tn {
        let sn = k - shifts[t];
        for (j, uj) in u.iter_mut().enumerate() {
            let at = j + (t << dl);
            let r = w.round(de, post::U, at, y[t * d + j] as i128 * m[j] as i128, sn);
            *uj = clamp_cells(w, de, post::E, post::F, at, r, rn);
            w.set(de, post::DSQ, at, *uj * *uj);
        }
        let (inv, shift) = rms_row(w, dr, strow::RMS, t, &u, g::RN_MAX, nm.eps);
        for (j, &uj) in u.iter().enumerate() {
            let at = j + (t << dl);
            let o = rms_el(w, de, post::U1, post::U2, at, uj, inv, shift, nm.g[j]);
            let add = w.round(de, post::U3, at, o as i128, g::RES_SHIFT);
            out[t * d + j] = clamp_cells(w, de, post::XE0, post::FX, at, xs[t * d + j] + add, rm);
        }
    }
    out
}

/// The end of a half block of Llama 3 (milestone M30, `SPEC-0005`, 4.7 step 8 and 4.9 step 6): each row of a
/// product's output `y` requantised by `m` with the shift `k - shifts[t]`, without a bias, added to the residual `xs`
/// and clamped to `RES_MAX` (tensor-full's `Resid`, as [`residual`]): the cells of domain `dd`. Returns the new
/// residual.
#[allow(clippy::too_many_arguments)]
pub(crate) fn r_add(w: &mut Wr, dd: usize, d: usize, dl: u32, xs: &[i64], y: &[i64], m: &[i32], k: u32, shifts: &[u32]) -> Vec<i64> {
    let tn = xs.len() / d;
    let rm = fb::RES_MAX as i64;
    let mut out = vec![0i64; tn * d];
    for t in 0..tn {
        let sn = k - shifts[t];
        for j in 0..d {
            let at = j + (t << dl);
            let delta = w.round(dd, resid::U, at, y[t * d + j] as i128 * m[j] as i128, sn);
            let (o, fl) = clamp(xs[t * d + j] + delta, rm);
            w.cells(dd, resid::E0, at, (o + rm) as i128, &fb::RES_W);
            w.cells(dd, resid::D0, at, (rm - o) as i128, &fb::RES_W);
            w.set(dd, resid::F, at, fl);
            out[t * d + j] = o;
        }
    }
    out
}
