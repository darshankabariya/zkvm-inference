//! Arithmetic in the prime field of the check, p = 2^61 - 1 (SPEC-0002, section 3).
//!
//! A field element is a `u64` below p. Every check runs twice, with two challenge vectors, so the
//! unit here is a [`Pair`]: one entry of each of the two.
//!
//! Sums are accumulated over the integers in an `i128` and reduced once ("lazy reduction"). That
//! needs a bound for every accumulation, which is why each function says what its operands may
//! be. `python3 -I model/m3_bounds.py` prints the bound of every accumulation of this crate for
//! the largest model a weights file may describe; none reaches 2^127.

use alloc::vec;
use alloc::vec::Vec;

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
///
/// This is the pass over a weight matrix as it was made until milestone M12: column after
/// column, each over all rows. [`pass`] makes the same sums in another order and is what the
/// check uses since then; this function stays as the order the tests compare it with
/// ([`pass_by_columns`]).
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

/// Rows of a weight matrix that one block of [`pass`] covers.
///
/// Why blocks (milestone M12; `research/evidence/sp1-findings.md`, section H16). A zkVM that
/// cuts a run into shards charges a shard for every word of memory it touches the first time.
/// Column after column over all rows, one step of the pass reads one byte of the matrix, `n`
/// bytes after the one before, and one pair of challenges: for a matrix with many rows a column
/// is longer than a shard, and every step meets words new to it. Block after block, the bytes of
/// the eight columns that share a word are read within `8 * PASS_ROWS` steps and the challenges
/// of a block are read again for each of its `n` columns, so a shard meets each word of the
/// matrix about once. 1,024 rows keep those steps far below the length of a shard and make the
/// one addition per block and column, into the sums of [`pass`], small beside them.
pub const PASS_ROWS: usize = 1024;

/// `sum_i w[i][j] * r[i][c]` for both `c`, over the integers and not reduced: column `j` of the
/// rows of one block, `r.len()` rows of `n` bytes. Two rows a step, then the row left over.
///
/// At most [`PASS_ROWS`] terms of at most 2^68 each in magnitude: below 2^78.
#[inline(always)]
fn block_column(w: &[u8], n: usize, j: usize, r: &[Pair]) -> [i128; 2] {
    let (mut s0, mut s1) = (0i128, 0i128);
    for (rows, r) in w.chunks_exact(2 * n).zip(r.chunks_exact(2)) {
        let x0 = rows[j] as i8 as i128;
        let x1 = rows[n + j] as i8 as i128;
        s0 += x0 * r[0][0] as i128;
        s1 += x0 * r[0][1] as i128;
        s0 += x1 * r[1][0] as i128;
        s1 += x1 * r[1][1] as i128;
    }
    if r.len() % 2 == 1 {
        let (last, r) = (r.len() - 1, r[r.len() - 1]);
        let x = w[last * n + j] as i8 as i128;
        s0 += x * r[0] as i128;
        s1 += x * r[1] as i128;
    }
    [s0, s1]
}

/// The pass over a weight matrix (SPEC-0002, section 4.1, step 2): `v[j] = sum_i w[i][j] *
/// r[i][c]` for every column `j` and both `c`, reduced. `w`: an int8 matrix stored row after row
/// as bytes, `r.len()` rows of `n` entries.
///
/// The sums are those of [`pass_by_columns`], term for term; only the order in which the terms
/// are added differs, and with it the order in which the matrix is read: block after block of
/// [`PASS_ROWS`] rows, and inside a block column after column. Each sum is kept over the
/// integers, in an `i128`, from the first block to the last and reduced once, so the result is
/// the same field element whatever the order. Every partial sum is a sum of some of the terms
/// of one column, at most 2^24 of at most 2^68 each: below 2^92, as before.
pub fn pass(w: &[u8], n: usize, r: &[Pair]) -> Vec<Pair> {
    assert_eq!(w.len(), r.len() * n, "matrix and challenges do not fit");
    let mut sums = vec![[0i128; 2]; n];
    if n == 0 {
        return Vec::new();
    }
    for (rows, r) in w.chunks(PASS_ROWS * n).zip(r.chunks(PASS_ROWS)) {
        for (j, sum) in sums.iter_mut().enumerate() {
            let part = block_column(rows, n, j, r);
            sum[0] += part[0];
            sum[1] += part[1];
        }
    }
    sums.into_iter().map(reduce_pair).collect()
}

/// The pass over a weight matrix in the order it had until milestone M12: column after column,
/// each over all rows ([`dot_column`]). The check does not use it; the tests require [`pass`] to
/// give the same values, and `intgpt2-sp1 check` compares the two on the matrices of a model.
pub fn pass_by_columns(w: &[u8], n: usize, r: &[Pair]) -> Vec<Pair> {
    assert_eq!(w.len(), r.len() * n, "matrix and challenges do not fit");
    (0..n).map(|j| dot_column(w, n, j, r)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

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

    /// A small generator, so that the tests need no dependency.
    struct Lcg(u128);

    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self
                .0
                .wrapping_mul(0x2360_ED05_1FC6_5DA4_4385_DF64_9FCC_F645)
                .wrapping_add(1);
            (self.0 >> 64) as u64
        }
    }

    /// The sums of one column, term after term in plain integers: what both orders must give.
    fn column(w: &[u8], n: usize, j: usize, r: &[Pair]) -> Pair {
        let p = P as i128;
        let mut s = [0i128; 2];
        for (i, r) in r.iter().enumerate() {
            let x = w[i * n + j] as i8 as i128;
            s[0] = (s[0] + x * r[0] as i128).rem_euclid(p);
            s[1] = (s[1] + x * r[1] as i128).rem_euclid(p);
        }
        [s[0] as u64, s[1] as u64]
    }

    #[test]
    fn the_pass_in_blocks_gives_the_values_of_the_pass_by_columns() {
        // Rows around the four of one step and around the block; one column and many.
        let rows = [
            0,
            1,
            2,
            3,
            4,
            5,
            7,
            8,
            63,
            PASS_ROWS - 1,
            PASS_ROWS,
            PASS_ROWS + 1,
            PASS_ROWS + 4,
            2 * PASS_ROWS + 3,
            3 * PASS_ROWS,
        ];
        let mut g = Lcg(0x0123_4567_89AB_CDEF_0F1E_2D3C_4B5A_6978);
        for &m in &rows {
            for n in [1usize, 2, 3, 8, 9, 17] {
                let w: Vec<u8> = (0..m * n).map(|_| g.next() as u8).collect();
                let r: Vec<Pair> = (0..m).map(|_| [g.next() % P, g.next() % P]).collect();
                let blocks = pass(&w, n, &r);
                assert_eq!(blocks, pass_by_columns(&w, n, &r), "{m} rows of {n}");
                assert_eq!(blocks.len(), n);
                for (j, v) in blocks.iter().enumerate() {
                    assert_eq!(*v, column(&w, n, j, &r), "{m} rows of {n}, column {j}");
                }
            }
        }
    }

    #[test]
    fn the_pass_in_blocks_at_the_largest_terms() {
        // Every weight -128 or 127 and every challenge p - 1, over more than two blocks. Tests run
        // with overflow checks: an overflow in a sum of `pass` would panic here.
        let (m, n) = (2 * PASS_ROWS + 5, 3);
        let r = vec![[P - 1, P - 1]; m];
        for (byte, x) in [(0x80u8, -128i128), (0x7f, 127)] {
            let w = vec![byte; m * n];
            let want = (x * (P - 1) as i128 * m as i128).rem_euclid(P as i128) as u64;
            assert_eq!(pass(&w, n, &r), vec![[want, want]; n]);
            assert_eq!(pass_by_columns(&w, n, &r), vec![[want, want]; n]);
        }
    }

    #[test]
    #[should_panic(expected = "matrix and challenges do not fit")]
    fn the_pass_refuses_a_matrix_of_another_size() {
        pass(&[0u8; 7], 2, &[[0, 0]; 3]);
    }
}
