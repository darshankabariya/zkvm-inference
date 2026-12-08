//! The small table, which the verifier evaluates itself: 128 rows of 15 values.
//!
//! | Rows | Kind | Values |
//! |---|---|---|
//! | shifts `s` from 0 to 62 | 0 | `s`, then the 13 values of the rounding gadget for `s` ([`shift_row`]) |
//! | `h` from 0 to 30 | 2 | `h`, `4^h`, `2^(60 - 2h)`, `2^(62 - 2h)`: LayerNorm's scale, with the bounds a variance must be within for `h` to be its scale |
//! | the rest | | a repeat of the last row of kind 2, so that no lookup can name a row of zeros |
//!
//! The rounding gadget for shift `s` (docs/07-stage4-build-b.md, section 3; the first slice's
//! `tables::shift_row`, written for the shift itself, and for a shift of 0): `Z = expr + half + 2^63`, a
//! number below 2^64, is four cells of 16 bits; cell `c = s / 16` is split at bit `rho = s % 16` into a low
//! part of `rho` bits and a high part of `16 - rho`. The five parts' weights in `Z` are `alpha`, and the
//! quotient `Z >> s` is the high part plus the cells above `c` with the weights `beta`. `half` is `2^(s-1)`,
//! 0 for a shift of 0; `off` is `2^(63 - s)`, which the quotient holds of the 2^63 added; `2^s` gives the
//! remainder, `Z - 2^s (Z >> s)`.
use alloc::vec::Vec;
use tensor_verify::field::{Gl, Gl2};
use tensor_verify::tables::eq_bits;

use crate::terms::{c, compress, MAX_COMPS};

pub const SMALL_LOG: u32 = 7;
pub const WIDTH: usize = 15;
pub const SHIFTS: u32 = 63;
pub const KIND_SHIFT: u64 = 0;
pub const KIND_POW4: u64 = 2;
/// The largest scale of LayerNorm: a variance of at least 1 has at most 30.
pub const H_MAX: u32 = 30;

/// The 13 values of the rounding gadget for shift `s`, 0 to 62.
pub fn shift_row(s: u32) -> [u64; 13] {
    assert!(s < SHIFTS, "a shift of {s}");
    let (cell, rho) = ((s >> 4) as usize, s & 15);
    let mut r = [0u64; 13];
    r[0] = 1 << (16 * cell);
    r[1] = 1 << (16 * cell as u32 + rho);
    let mut slot = 2;
    for k in (0..4usize).filter(|&x| x != cell) {
        r[slot] = 1 << (16 * k);
        r[5 + slot - 2] = if k > cell { 1 << (16 * (k - cell) as u32 - rho) } else { 0 };
        slot += 1;
    }
    r[8] = if s == 0 { 0 } else { 1 << (s - 1) };
    r[9] = 1 << (63 - s);
    r[10] = rho as u64;
    r[11] = 16 - rho as u64;
    r[12] = 1 << s;
    r
}

/// The five parts of `z` split at shift `s`: low part, high part, the other three cells in order.
pub fn split(z: u64, s: u32) -> [u64; 5] {
    let (cell, rho) = ((s >> 4) as usize, s & 15);
    let cells: [u64; 4] = core::array::from_fn(|k| z >> (16 * k) & 0xFFFF);
    let mut out = [0u64; 5];
    out[0] = cells[cell] & ((1 << rho) - 1);
    out[1] = cells[cell] >> rho;
    let mut slot = 2;
    for (k, &v) in cells.iter().enumerate() {
        if k != cell {
            out[slot] = v;
            slot += 1;
        }
    }
    out
}

pub fn pow4_row(h: u32) -> [u64; 4] {
    assert!(h <= H_MAX);
    [h as u64, 1 << (2 * h), 1 << (60 - 2 * h), 1 << (62 - 2 * h)]
}

/// The table's rows.
pub fn rows() -> Vec<[u64; WIDTH]> {
    let mut out = Vec::with_capacity(1 << SMALL_LOG);
    for s in 0..SHIFTS {
        let mut r = [0u64; WIDTH];
        r[0] = KIND_SHIFT;
        r[1] = s as u64;
        r[2..].copy_from_slice(&shift_row(s));
        out.push(r);
    }
    for h in 0..=H_MAX {
        let mut r = [0u64; WIDTH];
        r[0] = KIND_POW4;
        r[1..5].copy_from_slice(&pow4_row(h));
        out.push(r);
    }
    let last = *out.last().unwrap();
    while out.len() < 1 << SMALL_LOG {
        out.push(last);
    }
    out
}

/// The tuple of a lookup of a shift's row: kind 0, the shift, its 13 values.
pub fn shift_tuple(s: Gl2, g: &[Gl2]) -> [Gl2; WIDTH] {
    let mut t = [Gl2::ZERO; WIDTH];
    t[0] = c(KIND_SHIFT);
    t[1] = s;
    t[2..].copy_from_slice(&g[..13]);
    t
}

/// The table's rows combined as lookups combine them, at the point `z` (7 coordinates).
pub fn at(z: &[Gl2], dpow: &[Gl2; MAX_COMPS]) -> Gl2 {
    assert_eq!(z.len(), SMALL_LOG as usize);
    let mut acc = Gl2::ZERO;
    for (i, r) in rows().iter().enumerate() {
        let comps: [Gl2; WIDTH] = core::array::from_fn(|k| Gl2::from_base(Gl(r[k])));
        acc = acc.add(eq_bits(i, z).mul(compress(&comps, dpow)));
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shift_row_rebuilds_the_value_and_its_quotient() {
        for s in 0..SHIFTS {
            let r = shift_row(s);
            for z in [0u64, 1, 0x8000_0000_0000_0000, u64::MAX, 0x1234_5678_9ABC_DEF0, 0x8000_0000_0000_7FFF] {
                let p = split(z, s);
                let whole: u128 = (0..5).map(|j| p[j] as u128 * r[j] as u128).sum();
                assert_eq!(whole, z as u128, "s {s}");
                let q: u128 = p[1] as u128 + (0..3).map(|j| p[2 + j] as u128 * r[5 + j] as u128).sum::<u128>();
                assert_eq!(q, (z >> s) as u128, "s {s}");
                assert!(p[0] < 1 << r[10] && p[1] < 1 << r[11]);
                assert_eq!(z as u128 - (r[12] as u128) * q, (z & ((1u64 << s) - 1)) as u128, "s {s}");
            }
        }
        assert_eq!(shift_row(0)[8], 0);
        assert_eq!(rows().len(), 128);
    }
}
