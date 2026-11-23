//! The primitives of SPEC-0003: scalar helpers (section 4.1) and the row operations.
//!
//! Plain `+`, `-`, `*` are used throughout. The specification bounds every intermediate value below
//! 2^63, so nothing here overflows for any valid weights file; a debug build checks that.

use crate::consts::*;

/// Rounding right shift: `x` for s = 0, floor((x + 2^(s-1)) / 2^s) for 1 <= s <= 62.
#[inline(always)]
pub fn rshr(x: i64, s: u32) -> i64 {
    if s == 0 {
        x
    } else {
        (x + (1i64 << (s - 1))) >> s
    }
}

/// Number of bits of `v`: 0 for 0, otherwise the position of the highest set bit plus one.
#[inline]
pub fn bitlen(v: u64) -> u32 {
    64 - v.leading_zeros()
}

/// Floor of the square root.
pub fn isqrt(v: u64) -> u64 {
    // Digit by digit, from the highest pair of bits down.
    let mut rem = v;
    let mut root = 0u64;
    let mut bit = 1u64 << 62;
    while bit > rem {
        bit >>= 2;
    }
    while bit != 0 {
        if rem >= root + bit {
            rem -= root + bit;
            root = (root >> 1) + bit;
        } else {
            root >>= 1;
        }
        bit >>= 2;
    }
    root
}

/// LayerNorm of one row (section 4.3). `x`: residual values; the result is in units of 2^-20.
/// Returns the largest magnitude of the result, which [`quantise_with_max`] takes, so that
/// quantising the row needs no pass of its own to find it (milestone M7).
pub fn layer_norm(x: &[i32], g: &[i32], b: &[i32], eps: i64, out: &mut [i64]) -> u64 {
    assert!(g.len() == x.len() && b.len() == x.len() && out.len() == x.len());
    let n = x.len() as i64;
    let mut total = 0i64;
    for &v in x {
        total += v as i64;
    }
    let mean = (total + (n >> 1)).div_euclid(n);
    let mut sq = 0i64;
    for &v in x {
        let d = v as i64 - mean;
        sq += d * d;
    }
    let var = sq / n + eps;
    let h = (62 - bitlen(var as u64)) >> 1;
    let s = isqrt((var as u64) << (2 * h));
    let inv = ((1u64 << 62) / s) as i64;
    let shift = 62 - NRM_FRAC - h;
    let mut big = 0u64;
    for (((dst, &xv), &gv), &bv) in out.iter_mut().zip(x).zip(g).zip(b) {
        let nrm = rshr((xv as i64 - mean) * inv, shift);
        let v = rshr(nrm * gv as i64, LN_GAIN_SHIFT) + bv as i64;
        *dst = v;
        big = big.max(v.unsigned_abs());
    }
    big
}

/// Quantise one row (section 4.4): activations of magnitude at most 2^bits - 1 and the row's shift.
pub fn quantise(o: &[i64], bits: u32, a: &mut [i32]) -> u32 {
    let mut m = 0u64;
    for &v in o {
        m = m.max(v.unsigned_abs());
    }
    quantise_with_max(o, m, bits, a)
}

/// [`quantise`], given `m`, the largest magnitude of the entries of `o`, which the caller found
/// while it made them: one pass over the row fewer (milestone M7). The same integers when `m` is
/// that largest magnitude, and only then.
pub fn quantise_with_max(o: &[i64], m: u64, bits: u32, a: &mut [i32]) -> u32 {
    let amax = (1i64 << bits) - 1;
    let s = bitlen(m).saturating_sub(bits).min(SHIFT_CAP);
    for (dst, &v) in a.iter_mut().zip(o) {
        *dst = rshr(v, s).clamp(-amax, amax) as i32;
    }
    s
}

/// Requantise one product entry (section 4.5): rshr(y * m, shift), 1 <= shift <= 62.
#[inline(always)]
pub fn requant(y: i32, m: i32, shift: u32) -> i64 {
    rshr(y as i64 * m as i64, shift)
}

/// GELU (section 4.7). `g` in units of 2^-10, already clamped; the result in units of 2^-16.
#[inline]
pub fn gelu(g: i64, table: &[i32]) -> i64 {
    let half = (table.len() / 2) as i64;
    if g < -half {
        0
    } else if g >= half {
        g << GELU_ID_SHIFT
    } else {
        table[(g + half) as usize] as i64
    }
}

/// Attention weights of one row from its logits (section 4.6, steps 3 to 6). `z` and `p` have one
/// entry per position the row may look at. The weights sum to at most 2^16.
pub fn attention_weights(z: &[i64], exp: &[i32], p: &mut [i32]) {
    let mut zmax = z[0];
    for &v in z {
        zmax = zmax.max(v);
    }
    weights_below(z, zmax, exp, p);
}

/// Steps 2 to 6 of section 4.6 for one row: the logits `z[j] = rshr(s[j] * m, k)` of its scores
/// `s`, written to the first entries of `z`, then their attention weights, the integers
/// [`requant`] and [`attention_weights`] give one after the other. One pass over the row fewer:
/// the largest logit is found while the logits are made (milestone M7).
pub fn attention_row(s: &[i32], m: i32, k: u32, exp: &[i32], z: &mut [i64], p: &mut [i32]) {
    let z = &mut z[..s.len()];
    let mut zmax = i64::MIN;
    for (dst, &sv) in z.iter_mut().zip(s) {
        let v = requant(sv, m, k);
        *dst = v;
        if v > zmax {
            zmax = v;
        }
    }
    weights_below(z, zmax, exp, p);
}

/// Steps 4 to 6 of section 4.6, given the largest logit `zmax` of the row.
#[inline(always)]
fn weights_below(z: &[i64], zmax: i64, exp: &[i32], p: &mut [i32]) {
    let n_exp = exp.len() as u64;
    let mut total = 0i64;
    for (dst, &v) in p.iter_mut().zip(z) {
        // `v` is at most `zmax`, so the difference is not negative: compared as an unsigned
        // number it is below the length of the table exactly when the table has an entry for it,
        // and the index needs no other check.
        let u = (zmax - v) as u64;
        let e = if u < n_exp { exp[u as usize] } else { 0 };
        *dst = e;
        total += e as i64;
    }
    let inv = (1i64 << 62) / total;
    for dst in p.iter_mut() {
        *dst = ((*dst as i64 * inv) >> (62 - P_BITS)) as i32;
    }
}

/// Arg-max with the tie rule of section 4.10: the smallest index among the largest entries. The
/// largest entry so far is kept beside its index instead of being read again at every step
/// (milestone M7); 0 for an empty row, as before.
pub fn argmax(v: &[i32]) -> usize {
    let Some(&first) = v.first() else {
        return 0;
    };
    let (mut best, mut top) = (0, first);
    for (i, &x) in v.iter().enumerate() {
        if x > top {
            best = i;
            top = x;
        }
    }
    best
}
