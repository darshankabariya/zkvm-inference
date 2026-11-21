//! Arithmetic in the prime field of the check, p = 2^61 - 1 (SPEC-0002, section 3).
//!
//! A field element is a `u64` below p. Every check runs twice, with two challenge vectors, so the
//! unit here is a [`Pair`]: one entry of each of the two.
//!
//! Sums are accumulated over the integers in an `i128` and reduced once ("lazy reduction"). That
//! needs a bound for every accumulation, which is why each function says what its operands may
//! be. `python3 -I model/m3_bounds.py` prints the bound of every accumulation of this crate for
//! the largest model a weights file may describe; none reaches 2^127.

/// The modulus: the Mersenne prime 2^61 - 1.
pub const P: u64 = (1u64 << 61) - 1;

/// One entry of each of the two challenge vectors of a check, or the two values of a sum.
pub type Pair = [u64; 2];

/// Any `i128` reduced to `[0, p)`.
#[inline]
pub fn reduce(x: i128) -> u64 {
    // x = lo + 2^61 * mid + 2^122 * top with 0 <= lo, mid < 2^61 and -32 <= top < 32, and
    // 2^61 = 1 modulo p. Adding p keeps the sum positive: it is below 3 * 2^61.
    let lo = (x as u64) & P;
    let mid = ((x >> 61) as u64) & P;
    let top = (x >> 122) as i64;
    let s = lo + mid + (P as i64 + top) as u64;
    let s = (s & P) + (s >> 61); // at most p + 2
    if s >= P {
        s - P
    } else {
        s
    }
}

/// Both sums reduced.
#[inline]
pub fn reduce_pair(x: [i128; 2]) -> Pair {
    [reduce(x[0]), reduce(x[1])]
}

/// True if the two pairs of integers are equal in the field.
#[inline]
pub fn agree(a: [i128; 2], b: [i128; 2]) -> bool {
    reduce(a[0] - b[0]) == 0 && reduce(a[1] - b[1]) == 0
}

/// `sum_i a[i] * r[i][c]` for both `c`, over the integers.
///
/// Each term is below 2^31 * 2^61 = 2^92 in magnitude, so 2^34 terms fit an `i128`; no slice of
/// this crate is that long. Stops at the shorter slice, like `zip`.
#[inline]
pub fn dot(a: &[i32], r: &[Pair]) -> [i128; 2] {
    let (mut s0, mut s1) = (0i128, 0i128);
    for (&x, r) in a.iter().zip(r) {
        let x = x as i128;
        s0 += x * r[0] as i128;
        s1 += x * r[1] as i128;
    }
    [s0, s1]
}

/// `sum_i w[i][j] * r[i][c]` for both `c`, reduced: column `j` of an int8 matrix stored row after
/// row as bytes, `n` entries per row.
///
/// Each term is at most 2^7 * 2^61 = 2^68 in magnitude, and a matrix has at most 2^24 rows.
#[inline]
pub fn dot_column(w: &[u8], n: usize, j: usize, r: &[Pair]) -> Pair {
    let (mut s0, mut s1) = (0i128, 0i128);
    for (row, r) in w.chunks_exact(n).zip(r) {
        let x = row[j] as i8 as i128;
        s0 += x * r[0] as i128;
        s1 += x * r[1] as i128;
    }
    [reduce(s0), reduce(s1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduce_equals_the_remainder() {
        let p = P as i128;
        let edges = [
            0,
            1,
            -1,
            p - 1,
            p,
            p + 1,
            -p,
            2 * p,
            1i128 << 61,
            1i128 << 122,
            -(1i128 << 122),
            i128::MAX,
            i128::MIN,
            i128::MIN + 1,
        ];
        for x in edges {
            assert_eq!(reduce(x) as i128, x.rem_euclid(p), "x = {x}");
        }
        // A small generator, so that the test needs no dependency: 2^64 values of a 128-bit LCG.
        let mut s: u128 = 0x9E37_79B9_7F4A_7C15_F39C_C060_5CED_C835;
        for _ in 0..200_000 {
            s = s
                .wrapping_mul(0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645)
                .wrapping_add(1);
            let x = s as i128;
            assert_eq!(reduce(x) as i128, x.rem_euclid(p), "x = {x}");
        }
    }

    #[test]
    fn the_largest_sums_do_not_overflow() {
        // Tests run with overflow checks: an overflow in `dot` would panic here.
        let r = [[P - 1, P - 1]; 4096];
        for extreme in [i32::MIN, i32::MAX] {
            let a = [extreme; 4096];
            let want = (extreme as i128 * (P - 1) as i128 * 4096).rem_euclid(P as i128) as u64;
            assert_eq!(reduce_pair(dot(&a, &r)), [want, want]);
        }
        let w = [0x80u8; 4096]; // -128
        let want = (-128i128 * (P - 1) as i128 * 4096).rem_euclid(P as i128) as u64;
        assert_eq!(dot_column(&w, 1, 0, &r), [want, want]);
    }
}
