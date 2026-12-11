//! The residual's witness (`tensor_model::ops::residual`): a product's output requantised, biased, and added to the
//! residual stream, clamped.
use intgpt2_model::consts as spec;
use tensor_full::block::{self as fb, resid};
use tensor_model::gpt2::Sizes;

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
