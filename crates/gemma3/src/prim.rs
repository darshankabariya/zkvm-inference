//! The two primitives that SPEC-0004 adds to those of SPEC-0003: RMSNorm (section 4.3) and the
//! rotation (section 4.6).
//!
//! Plain `+`, `-`, `*` are used throughout. The specification bounds every intermediate value
//! below 2^63 (section 9), so nothing here overflows for any valid weights file; a debug build
//! checks that.

use intgpt2_model::prim::{bitlen, isqrt, rshr};

use crate::consts::*;

/// RMSNorm of one row (section 4.3). `x`: at most 2,048 values within `RN_MAX`; the result is in
/// units of 2^-20. Returns the largest magnitude of the result, which
/// `intgpt2_model::prim::quantise_with_max` takes.
pub fn rms_norm(x: &[i32], g: &[i32], eps: i64, out: &mut [i64]) -> u64 {
    assert!(g.len() == x.len() && out.len() == x.len());
    let n = x.len() as i64;
    let mut ss = 0i64;
    for &v in x {
        ss += v as i64 * v as i64;
    }
    let ms = ss / n + eps;
    let h = (62 - bitlen(ms as u64)) >> 1;
    let s = isqrt((ms as u64) << (2 * h));
    let inv = ((1u64 << 62) / s) as i64;
    let shift = NRM_SHIFT - h;
    let mut big = 0u64;
    for ((dst, &xv), &gv) in out.iter_mut().zip(x).zip(g) {
        let m = rshr(xv as i64 * inv, shift);
        let v = rshr(m * gv as i64, GAIN_SHIFT);
        *dst = v;
        big = big.max(v.unsigned_abs());
    }
    big
}

/// The rotation of section 4.6 followed by the shift and the clamp of step 4 of section 4.7:
/// `out[e] = clamp(rshr(Rot(o)[e], shift), -max, max)`. `o`: the output of a norm, `d_head`
/// values; `cos`, `sin`: the `d_head / 2` table entries of the position.
pub fn rotate(o: &[i64], cos: &[i32], sin: &[i32], shift: u32, max: i64, out: &mut [i32]) {
    let half = o.len() / 2;
    assert!(o.len() == 2 * half && cos.len() == half && sin.len() == half && out.len() == o.len());
    let (a, b) = o.split_at(half);
    let (lo, hi) = out.split_at_mut(half);
    for (((((dl, dh), &av), &bv), &c), &s) in lo.iter_mut().zip(hi).zip(a).zip(b).zip(cos).zip(sin) {
        let (c, s) = (c as i64, s as i64);
        *dl = rshr(av * c - bv * s, shift).clamp(-max, max) as i32;
        *dh = rshr(bv * c + av * s, shift).clamp(-max, max) as i32;
    }
}
