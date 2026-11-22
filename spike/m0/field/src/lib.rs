//! M0 spike: multiply-accumulate (MAC) loops in the prime field p = 2^61 - 1.
//!
//! This crate exists to answer one question in SP1's executor: how many RISC-V cycles one field
//! multiply-accumulate of the design 2 check costs on a 64-bit guest (open question Q2 in
//! `docs/05-open-questions.md`). It is a spike, not the library that milestone M3 built since
//! (`crates/check`), and it makes no security claim.
//!
//! One multiply-accumulate is `acc = acc + x[i] * y[i] (mod p)` for one index `i`. Three operand
//! shapes are measured, each written two ways:
//!
//! | Shape | `x[i]` | `y[i]` |
//! |---|---|---|
//! | `ff`   | field element, a `u64` below p | field element, a `u64` below p |
//! | `i8f`  | `i8` (a weight)                | field element, a `u64` below p |
//! | `i32f` | `i32` (a hinted matmul output) | field element, a `u64` below p |
//!
//! - `*_each`: the textbook loop. Every product is reduced to `[0, p)` and the accumulator is
//!   reduced to `[0, p)` after every addition.
//! - `*_lazy`: products are added unreduced into a 128-bit accumulator and reduced once per block
//!   (`ff`, every 32 products) or once at the end (`i8f`, `i32f`).
//!
//! A seventh loop, `i8f2_lazy`, multiplies each int8 by two field elements in one pass. That is
//! one multiply-accumulate of the check when it runs with two independent challenge vectors.
//!
//! The guest runs these loops; the host checks the guest's results against [`reference`], which
//! computes the same sums with `u128`/`i128` remainders and shares no reduction code with the loops.
#![no_std]

/// The Mersenne prime 2^61 - 1.
pub const P: u64 = (1u64 << 61) - 1;

/// Products per block in [`mac_ff_lazy`]. A product of two values below 2^61 is below 2^122, so
/// 32 of them sum to below 2^127 and fit a `u128`.
pub const FF_BLOCK: usize = 32;

/// `a + b mod p` for `a, b <= p`. Result in `[0, p)`.
#[inline(always)]
pub fn add_mod(a: u64, b: u64) -> u64 {
    let s = a + b;
    if s >= P {
        s - P
    } else {
        s
    }
}

/// `a * b mod p` for `a, b < 2^61`. Result in `[0, p)`.
///
/// Uses 2^61 = 1 (mod p): the 122-bit product is split into its low 61 bits and the rest.
#[inline(always)]
pub fn mul_mod(a: u64, b: u64) -> u64 {
    let x = (a as u128) * (b as u128);
    let lo = (x as u64) & P;
    let hi = (x >> 61) as u64;
    add_mod(lo, hi)
}

/// Any `u128` reduced to `[0, p)`.
#[inline]
pub fn reduce_u128(x: u128) -> u64 {
    // Three 61-bit limbs; the top one has 6 bits. Each limb weighs 1 modulo p.
    let l0 = (x as u64) & P;
    let l1 = ((x >> 61) as u64) & P;
    let l2 = (x >> 122) as u64;
    let s = l0 + l1 + l2; // below 2^62 + 2^6
    let s = (s & P) + (s >> 61); // at most p + 2
    if s >= P {
        s - P
    } else {
        s
    }
}

/// Any `i128` reduced to `[0, p)`.
#[inline]
pub fn reduce_i128(x: i128) -> u64 {
    if x >= 0 {
        reduce_u128(x as u128)
    } else {
        let m = reduce_u128(x.unsigned_abs());
        if m == 0 {
            0
        } else {
            P - m
        }
    }
}

/// A small signed integer as a field element. Requires `|v| < p`.
#[inline(always)]
pub fn embed(v: i64) -> u64 {
    if v >= 0 {
        v as u64
    } else {
        P - v.unsigned_abs()
    }
}

/// Field times field, reduced at every step.
///
/// Per product: one 64x64 -> 128 multiply, a split at bit 61, one conditional subtraction for the
/// product and one for the accumulator. Operands must be below 2^61.
#[inline(never)]
pub fn mac_ff_each(a: &[u64], b: &[u64]) -> u64 {
    let mut acc = 0u64;
    for (x, y) in a.iter().zip(b) {
        acc = add_mod(acc, mul_mod(*x, *y));
    }
    acc
}

/// Field times field, lazy reduction.
///
/// Per product: one 64x64 -> 128 multiply and one 128-bit addition. One reduction per
/// [`FF_BLOCK`] products. Operands must be below 2^61.
#[inline(never)]
pub fn mac_ff_lazy(a: &[u64], b: &[u64]) -> u64 {
    let n = a.len().min(b.len());
    let mut ca = a[..n].chunks_exact(FF_BLOCK);
    let mut cb = b[..n].chunks_exact(FF_BLOCK);
    let mut acc = 0u64;
    for (xa, xb) in (&mut ca).zip(&mut cb) {
        let mut s: u128 = 0;
        for i in 0..FF_BLOCK {
            s += (xa[i] as u128) * (xb[i] as u128);
        }
        acc = add_mod(acc, reduce_u128(s));
    }
    let mut s: u128 = 0;
    for (x, y) in ca.remainder().iter().zip(cb.remainder()) {
        s += (*x as u128) * (*y as u128);
    }
    add_mod(acc, reduce_u128(s))
}

/// int8 times field, reduced at every step: the int8 is first mapped into the field.
#[inline(never)]
pub fn mac_i8f_each(w: &[i8], r: &[u64]) -> u64 {
    let mut acc = 0u64;
    for (x, y) in w.iter().zip(r) {
        acc = add_mod(acc, mul_mod(embed(*x as i64), *y));
    }
    acc
}

/// int8 times field, lazy reduction.
///
/// Per product: one signed 64x64 -> 128 multiply and one 128-bit addition into an `i128`. Each
/// product is below 2^68 in magnitude, so 2^59 of them fit; the single reduction is at the end.
/// The field operand must be below 2^63 (it is read as a non-negative `i64`).
#[inline(never)]
pub fn mac_i8f_lazy(w: &[i8], r: &[u64]) -> u64 {
    let mut s: i128 = 0;
    for (x, y) in w.iter().zip(r) {
        s += (*x as i128) * (*y as i64 as i128);
    }
    reduce_i128(s)
}

/// int8 times two field elements in one pass: what one multiply-accumulate of the check costs
/// when the check runs with two independent challenge vectors, as `plan/ARCHITECTURE.md` proposes.
///
/// Per weight: one int8 load, then for each of the two challenges one field load, one signed
/// 64x64 -> 128 multiply and one 128-bit addition into its own `i128`. Reductions are at the end.
/// The field operands must be below 2^63.
#[inline(never)]
pub fn mac_i8f2_lazy(w: &[i8], r1: &[u64], r2: &[u64]) -> (u64, u64) {
    let mut s1: i128 = 0;
    let mut s2: i128 = 0;
    for ((x, y1), y2) in w.iter().zip(r1).zip(r2) {
        let x = *x as i128;
        s1 += x * (*y1 as i64 as i128);
        s2 += x * (*y2 as i64 as i128);
    }
    (reduce_i128(s1), reduce_i128(s2))
}

/// int32 times field, reduced at every step: the int32 is first mapped into the field.
#[inline(never)]
pub fn mac_i32f_each(v: &[i32], r: &[u64]) -> u64 {
    let mut acc = 0u64;
    for (x, y) in v.iter().zip(r) {
        acc = add_mod(acc, mul_mod(embed(*x as i64), *y));
    }
    acc
}

/// int32 times field, lazy reduction.
///
/// Per product: one signed 64x64 -> 128 multiply and one 128-bit addition into an `i128`. Each
/// product is below 2^92 in magnitude, so 2^35 of them fit; the single reduction is at the end.
/// The field operand must be below 2^63 (it is read as a non-negative `i64`).
#[inline(never)]
pub fn mac_i32f_lazy(v: &[i32], r: &[u64]) -> u64 {
    let mut s: i128 = 0;
    for (x, y) in v.iter().zip(r) {
        s += (*x as i128) * (*y as i64 as i128);
    }
    reduce_i128(s)
}

/// The same sums computed the slow, obvious way: every step is a 128-bit remainder.
/// The host uses these as the native values the guest's results must equal.
pub mod reference {
    use super::P;

    /// `sum a[i] * b[i] mod p`, operands taken modulo p first.
    pub fn mac_ff(a: &[u64], b: &[u64]) -> u64 {
        let p = P as u128;
        let mut acc: u128 = 0;
        for (x, y) in a.iter().zip(b) {
            acc = (acc + ((*x as u128 % p) * (*y as u128 % p)) % p) % p;
        }
        acc as u64
    }

    /// `sum w[i] * r[i] mod p` for signed integers `w[i]`.
    pub fn mac_signed<I: Iterator<Item = i64>>(w: I, r: &[u64]) -> u64 {
        let p = P as i128;
        let mut acc: i128 = 0;
        for (x, y) in w.zip(r) {
            acc = (acc + ((x as i128) * (*y as i128 % p)).rem_euclid(p)) % p;
        }
        acc as u64
    }
}

/// SplitMix64, a small public-domain generator (Steele, Lea and Flood, 2014), used only to make
/// deterministic test inputs. It is not a source of challenges.
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `[0, p)`.
    pub fn field(&mut self) -> u64 {
        loop {
            let v = self.next_u64() >> 3;
            if v < P {
                return v;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    const LENS: [usize; 12] = [0, 1, 2, 31, 32, 33, 63, 64, 65, 96, 1000, 4097];

    #[test]
    fn reduce_u128_matches_remainder() {
        let p = P as u128;
        let mut rng = SplitMix64(1);
        let mut cases: Vec<u128> = std::vec![
            0,
            1,
            p - 1,
            p,
            p + 1,
            2 * p,
            u64::MAX as u128,
            u128::MAX,
            1u128 << 61,
            1u128 << 122,
            (1u128 << 127) - 1
        ];
        for _ in 0..100_000 {
            cases.push(((rng.next_u64() as u128) << 64) | rng.next_u64() as u128);
        }
        for x in cases {
            assert_eq!(reduce_u128(x) as u128, x % p, "x = {x}");
        }
    }

    #[test]
    fn reduce_i128_matches_euclidean_remainder() {
        let p = P as i128;
        let mut rng = SplitMix64(2);
        let mut cases: Vec<i128> = std::vec![
            0,
            1,
            -1,
            p,
            -p,
            p - 1,
            -(p - 1),
            i128::MAX,
            i128::MIN,
            i128::MIN + 1
        ];
        for _ in 0..100_000 {
            cases.push((((rng.next_u64() as u128) << 64) | rng.next_u64() as u128) as i128);
        }
        for x in cases {
            assert_eq!(reduce_i128(x) as i128, x.rem_euclid(p), "x = {x}");
        }
    }

    #[test]
    fn mul_and_add_match_remainder() {
        let p = P as u128;
        let edges = [
            0u64,
            1,
            2,
            P - 2,
            P - 1,
            1 << 60,
            (1 << 60) + 1,
            0x1555_5555_5555_5555,
        ];
        let mut rng = SplitMix64(3);
        let mut vals: Vec<u64> = edges.to_vec();
        for _ in 0..2_000 {
            vals.push(rng.field());
        }
        for &a in &vals {
            for &b in vals.iter().take(64) {
                assert_eq!(mul_mod(a, b) as u128, (a as u128 * b as u128) % p);
                assert_eq!(add_mod(a, b) as u128, (a as u128 + b as u128) % p);
            }
        }
        // The largest inputs mul_mod accepts (2^61 - 1 is p itself, congruent to 0).
        assert_eq!(mul_mod(P, P), 0);
        assert_eq!(mul_mod(P, P - 1), 0);
    }

    #[test]
    fn embed_matches_euclidean_remainder() {
        for v in [0i64, 1, -1, 127, -128, i32::MAX as i64, i32::MIN as i64] {
            assert_eq!(embed(v) as i128, (v as i128).rem_euclid(P as i128));
        }
    }

    fn field_vec(rng: &mut SplitMix64, n: usize) -> Vec<u64> {
        (0..n).map(|_| rng.field()).collect()
    }

    #[test]
    fn ff_loops_match_reference() {
        let mut rng = SplitMix64(4);
        for n in LENS {
            let a = field_vec(&mut rng, n);
            let b = field_vec(&mut rng, n);
            let want = reference::mac_ff(&a, &b);
            assert_eq!(mac_ff_each(&a, &b), want, "each, n = {n}");
            assert_eq!(mac_ff_lazy(&a, &b), want, "lazy, n = {n}");
            // Worst case for the lazy accumulator: every operand is p - 1.
            let top = std::vec![P - 1; n];
            let want = reference::mac_ff(&top, &top);
            assert_eq!(mac_ff_each(&top, &top), want, "each, all p - 1, n = {n}");
            assert_eq!(mac_ff_lazy(&top, &top), want, "lazy, all p - 1, n = {n}");
        }
    }

    #[test]
    fn i8f_loops_match_reference() {
        let mut rng = SplitMix64(5);
        for n in LENS {
            let r = field_vec(&mut rng, n);
            let w: Vec<i8> = (0..n).map(|_| rng.next_u64() as i8).collect();
            let want = reference::mac_signed(w.iter().map(|x| *x as i64), &r);
            assert_eq!(mac_i8f_each(&w, &r), want, "each, n = {n}");
            assert_eq!(mac_i8f_lazy(&w, &r), want, "lazy, n = {n}");
            for extreme in [i8::MIN, i8::MAX] {
                let w = std::vec![extreme; n];
                let r = std::vec![P - 1; n];
                let want = reference::mac_signed(w.iter().map(|x| *x as i64), &r);
                assert_eq!(
                    mac_i8f_each(&w, &r),
                    want,
                    "each, extreme {extreme}, n = {n}"
                );
                assert_eq!(
                    mac_i8f_lazy(&w, &r),
                    want,
                    "lazy, extreme {extreme}, n = {n}"
                );
            }
        }
    }

    #[test]
    fn i8f2_loop_matches_two_single_loops() {
        let mut rng = SplitMix64(7);
        for n in LENS {
            let r1 = field_vec(&mut rng, n);
            let r2 = field_vec(&mut rng, n);
            let w: Vec<i8> = (0..n).map(|_| rng.next_u64() as i8).collect();
            let want1 = reference::mac_signed(w.iter().map(|x| *x as i64), &r1);
            let want2 = reference::mac_signed(w.iter().map(|x| *x as i64), &r2);
            assert_eq!(mac_i8f2_lazy(&w, &r1, &r2), (want1, want2), "n = {n}");
            let w = std::vec![i8::MIN; n];
            let top = std::vec![P - 1; n];
            let want = reference::mac_signed(w.iter().map(|x| *x as i64), &top);
            assert_eq!(
                mac_i8f2_lazy(&w, &top, &top),
                (want, want),
                "extreme, n = {n}"
            );
        }
    }

    #[test]
    fn i32f_loops_match_reference() {
        let mut rng = SplitMix64(6);
        for n in LENS {
            let r = field_vec(&mut rng, n);
            let v: Vec<i32> = (0..n).map(|_| rng.next_u64() as i32).collect();
            let want = reference::mac_signed(v.iter().map(|x| *x as i64), &r);
            assert_eq!(mac_i32f_each(&v, &r), want, "each, n = {n}");
            assert_eq!(mac_i32f_lazy(&v, &r), want, "lazy, n = {n}");
            for extreme in [i32::MIN, i32::MAX] {
                let v = std::vec![extreme; n];
                let r = std::vec![P - 1; n];
                let want = reference::mac_signed(v.iter().map(|x| *x as i64), &r);
                assert_eq!(
                    mac_i32f_each(&v, &r),
                    want,
                    "each, extreme {extreme}, n = {n}"
                );
                assert_eq!(
                    mac_i32f_lazy(&v, &r),
                    want,
                    "lazy, extreme {extreme}, n = {n}"
                );
            }
        }
    }

    #[test]
    fn splitmix_is_the_published_generator() {
        // First three outputs for seed 1234567, a widely quoted test vector for SplitMix64.
        let mut rng = SplitMix64(1234567);
        assert_eq!(rng.next_u64(), 6457827717110365317);
        assert_eq!(rng.next_u64(), 3203168211198807973);
        assert_eq!(rng.next_u64(), 9817491932198370423);
    }
}
