//! The tables the verifier evaluates itself: the table of ranges and the table of shifts, each at a
//! point, and the index column of `GELU` (its values are opened in `R`). Also the equality polynomial.
//!
//! **The table of ranges** (Sable's tagged table, docs/07-stage4-build-b.md, section 3): 2^17 rows; row
//! `y >= 1` is `(w, v)` with `w = bitlen(y) - 1` and `v = y - 2^w`, so `v` runs over `0 .. 2^w - 1` for each
//! `w` from 0 to 16; row 0 repeats `(0, 0)`. A lookup `(w, x)` shows `x` is below 2^`w`. The tuple enters
//! the argument as `w + delta * v`. Its multilinear extension has a short form: the indicator that the
//! highest set bit of `y` is bit `w` is `y_w * prod_{k > w} (1 - y_k)`, and `v` is `y` without that bit, so
//! `w~(z) = sum_w w z_w S_w` and `v~(z) = sum_w z_w S_w sum_{k < w} 2^k z_k`, with `S_w = prod_{k > w}
//! (1 - z_k)`: a few hundred operations instead of a sum over 2^17 rows.
//!
//! **The table of shifts**: 32 rows, row `s` the values that the shift `K - s` of a row gives the
//! rounding gadget ([`shift_row`]); row 31 repeats row 30, so no lookup can name `s` = 31.
use alloc::vec;
use alloc::vec::Vec;

use crate::field::{Gl, Gl2};
use crate::layout::{p, RANGE_LOG, SHIFT_CAP, SHIFT_LOG};

/// The equality polynomial `prod_i (a_i b_i + (1 - a_i)(1 - b_i))`.
pub fn eq(a: &[Gl2], b: &[Gl2]) -> Gl2 {
    assert_eq!(a.len(), b.len());
    let mut acc = Gl2::ONE;
    for (x, y) in a.iter().zip(b) {
        let xy = x.mul(*y);
        acc = acc.mul(xy.double().sub(*x).sub(*y).add(Gl2::ONE));
    }
    acc
}

/// The equality polynomial at a point of {0, 1}^n given by the bits of `bits`: `prod_i (z_i or 1 - z_i)`.
pub fn eq_bits(bits: usize, z: &[Gl2]) -> Gl2 {
    let mut acc = Gl2::ONE;
    for (i, zi) in z.iter().enumerate() {
        acc = acc.mul(if bits >> i & 1 == 1 { *zi } else { Gl2::ONE.sub(*zi) });
    }
    acc
}

/// `eq_bits(offset >> log, &z[log..])` of each segment `(log, offset)` of a vector of 2^|z| elements: the
/// factor of a segment's place over the high variables of `z`. Each product is taken from the top variable
/// down, and shares with the segment before it the factors of the top bits in which their offsets agree
/// (docs/05-open-questions.md, Q35's weaker half). Segments in the order of their offsets, as a layout lays
/// them out, then cost a few multiplications each, where each cost one a high variable before.
pub fn eq_high(segs: &[(u32, usize)], z: &[Gl2]) -> Vec<Gl2> {
    let n = z.len();
    // acc[i]: the product of the factors of variables i .. n for the last segment's offset, valid for i >= low.
    let mut acc = vec![Gl2::ONE; n + 1];
    let mut low = n;
    let mut last = 0usize;
    let mut out = Vec::with_capacity(segs.len());
    for &(log, off) in segs {
        let m = log as usize;
        assert!(m <= n && off >> m << m == off && off < 1usize << n, "a segment within the vector, aligned");
        let differ = (last ^ off) >> m;
        let agree = if differ == 0 { m } else { m + (usize::BITS - differ.leading_zeros()) as usize };
        let from = agree.max(low);
        for i in (m..from).rev() {
            acc[i] = acc[i + 1].mul(if off >> i & 1 == 1 { z[i] } else { Gl2::ONE.sub(z[i]) });
        }
        out.push(acc[m]);
        low = m;
        last = off;
    }
    out
}

/// `(w~(z), v~(z))` of the table of ranges.
pub fn range_table_at(z: &[Gl2]) -> (Gl2, Gl2) {
    assert_eq!(z.len(), RANGE_LOG as usize);
    let n = z.len();
    let mut suffix = [Gl2::ONE; RANGE_LOG as usize];
    for w in (0..n - 1).rev() {
        suffix[w] = suffix[w + 1].mul(Gl2::ONE.sub(z[w + 1]));
    }
    let (mut wz, mut vz, mut low) = (Gl2::ZERO, Gl2::ZERO, Gl2::ZERO);
    for w in 0..n {
        let ind = z[w].mul(suffix[w]);
        wz = wz.add(ind.mul_base(Gl(w as u64)));
        vz = vz.add(ind.mul(low));
        low = low.add(z[w].mul_base(Gl(1 << w)));
    }
    (wz, vz)
}

/// The row of the table of ranges that holds `(w, v)`, `v < 2^w`.
pub fn range_row(w: u32, v: u64) -> usize {
    (1usize << w) + v as usize
}

/// `sum_k 2^k z_k`: the extension of the index.
pub fn index_at(z: &[Gl2]) -> Gl2 {
    z.iter().enumerate().fold(Gl2::ZERO, |acc, (k, zk)| acc.add(zk.mul_base(Gl(1 << k))))
}

/// The values of row `s` of the table of shifts for `K`, as the columns of domain `P` hold them.
pub fn shift_row(s: u32, k: u32) -> [u64; p::COLUMNS] {
    let s = s.min(SHIFT_CAP);
    let sh = k - s;
    assert!((1..=62).contains(&sh), "a shift of {sh}");
    let (c, rho) = ((sh >> 4) as usize, sh & 15);
    let mut row = [0u64; p::COLUMNS];
    row[p::S] = s as u64;
    row[p::ALPHA] = 1 << (16 * c);
    row[p::ALPHA + 1] = 1 << (16 * c as u32 + rho);
    let mut slot = 2;
    for cell in (0..4usize).filter(|&x| x != c) {
        row[p::ALPHA + slot] = 1 << (16 * cell);
        row[p::BETA + slot - 2] = if cell > c { 1 << (16 * (cell - c) as u32 - rho) } else { 0 };
        slot += 1;
    }
    row[p::HALF] = 1 << (sh - 1);
    row[p::OFF] = 1 << (63 - sh);
    row[p::W0] = rho as u64;
    row[p::W1] = 16 - rho as u64;
    row
}

/// A row's values compressed as the lookup argument takes them: `sum_c delta^c value_c`.
pub fn compress(values: &[u64], delta: Gl2) -> Gl2 {
    let mut acc = Gl2::ZERO;
    let mut d = Gl2::ONE;
    for &v in values {
        acc = acc.add(d.mul_base(Gl(v)));
        d = d.mul(delta);
    }
    acc
}

/// The compressed table of shifts at `z` (5 coordinates), for `K`.
pub fn shift_table_at(z: &[Gl2], k: u32, delta: Gl2) -> Gl2 {
    assert_eq!(z.len(), SHIFT_LOG as usize);
    let mut acc = Gl2::ZERO;
    for s in 0..1u32 << SHIFT_LOG {
        let w = eq_bits(s as usize, z);
        acc = acc.add(w.mul(compress(&shift_row(s, k), delta)));
    }
    acc
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use crate::field::G;
    use std::vec::Vec;

    fn point(seed: u64, n: usize) -> Vec<Gl2> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                Gl2([(s >> 2) % G, (s >> 5) % G])
            })
            .collect()
    }

    /// The sum over all rows, weighted by the equality polynomial: the slow form of the extension.
    fn slow(z: &[Gl2], f: impl Fn(usize) -> u64) -> Gl2 {
        (0..1usize << z.len()).fold(Gl2::ZERO, |acc, y| acc.add(eq_bits(y, z).mul_base(Gl(f(y)))))
    }

    #[test]
    fn shared_high_factors_are_each_segments_own() {
        // The slice's two layouts, and segments in an order with repeats and a jump back.
        for (log_t, log_e) in [(4u32, 0u32), (10, 3)] {
            let l = crate::layout::request_layout(log_t, log_e);
            let z = point(3, l.n as usize);
            let segs: Vec<(u32, usize)> = l.segs.iter().map(|&(_, log, off)| (log, off)).collect();
            let want: Vec<Gl2> = segs.iter().map(|&(log, off)| eq_bits(off >> log, &z[log as usize..])).collect();
            assert_eq!(eq_high(&segs, &z), want);
        }
        let z = point(4, 12);
        let segs = [(10u32, 0usize), (10, 1024), (3, 2048), (3, 2048), (0, 2063), (8, 1792), (12, 0), (2, 4092)];
        let want: Vec<Gl2> = segs.iter().map(|&(log, off)| eq_bits(off >> log, &z[log as usize..])).collect();
        assert_eq!(eq_high(&segs, &z), want);
    }

    #[test]
    fn the_range_table_in_short_form() {
        let z = point(1, RANGE_LOG as usize);
        let bitlen = |y: usize| usize::BITS - y.leading_zeros();
        let w = |y: usize| if y == 0 { 0 } else { bitlen(y) as u64 - 1 };
        let v = |y: usize| if y == 0 { 0 } else { (y - (1 << (bitlen(y) - 1))) as u64 };
        assert_eq!(range_table_at(&z), (slow(&z, w), slow(&z, v)));
        assert_eq!(range_row(0, 0), 1);
        assert_eq!(range_row(16, 65535), (1 << 17) - 1);
        let idx = point(2, 14);
        assert_eq!(index_at(&idx), slow(&idx, |y| y as u64));
    }

    #[test]
    fn a_shift_row_rebuilds_the_value_and_its_quotient() {
        // For every shift and a few values: the parts and cells the row describes give back Z and Z >> sh.
        for k in [31u32, 40, 62] {
            for s in 0..=SHIFT_CAP {
                let row = shift_row(s, k);
                let sh = k - s;
                for z in [0u64, 1, 0x8000_0000_0000_0000, 0xFFFF_FFFF_FFFF_FFFF, 0x1234_5678_9ABC_DEF0] {
                    let (c, rho) = ((sh >> 4) as usize, sh & 15);
                    let cells: Vec<u64> = (0..4).map(|i| z >> (16 * i) & 0xFFFF).collect();
                    let lo = cells[c] & ((1 << rho) - 1);
                    let hi = cells[c] >> rho;
                    let others: Vec<u64> = (0..4).filter(|&i| i != c).map(|i| cells[i]).collect();
                    let parts = [lo, hi, others[0], others[1], others[2]];
                    let whole: u128 = (0..5).map(|j| parts[j] as u128 * row[p::ALPHA + j] as u128).sum();
                    assert_eq!(whole, z as u128);
                    let quotient: u128 = hi as u128 + (0..3).map(|j| others[j] as u128 * row[p::BETA + j] as u128).sum::<u128>();
                    assert_eq!(quotient, (z >> sh) as u128);
                    assert!(lo < 1 << row[p::W0] && hi < 1 << row[p::W1]);
                }
                assert_eq!(row[p::HALF], 1 << (sh - 1));
            }
        }
        assert_eq!(shift_row(31, 40), shift_row(30, 40));
    }
}
