//! The table of the equality polynomial and an inner product against it.
//!
//! For challenges `r[0..n]`, entry `i` of the table is `prod_j (r[j] if bit j of i is 1, else
//! 1 - r[j])`. The inner product of a vector `v` of length 2^n with the table is the value at `r`
//! of the multilinear extension of `v`: what a verifier computes itself for a vector it reads, for
//! example the values of an operation that the proof it checks does not cover, or a table of a
//! lookup that has no shorter formula.
//!
//! The table is built in place, one challenge at a time, each entry `x` becoming `x (1 - r[j])` and
//! `x r[j]`: one multiplication and one subtraction an entry, 2^n entries in all.

use alloc::vec::Vec;

use crate::field::{Ext, Field};

/// The table for `r`, of length 2^`r.len()`.
pub fn eq_table<F: Field>(r: &[F]) -> Vec<F> {
    let mut t: Vec<F> = Vec::with_capacity(1 << r.len());
    t.push(F::ONE);
    for &rj in r {
        let len = t.len();
        for i in 0..len {
            let x = t[i];
            let hi = x.mul(rj);
            t[i] = x.sub(hi);
            t.push(hi);
        }
    }
    t
}

/// The value at `r` of the multilinear extension of `v` (base field), `v.len()` = 2^`r.len()`.
pub fn evaluate<F: Ext>(v: &[F::BaseWord], r: &[F]) -> F {
    assert_eq!(v.len(), 1 << r.len(), "the vector's length is not 2^(number of challenges)");
    F::inner_product(v, &eq_table(r))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Gl2, Kb4, M61};
    use crate::SplitMix64;
    extern crate std;

    fn entries<F: Ext>(seed: u64) {
        let mut rng = SplitMix64(seed);
        let r: std::vec::Vec<F> = (0..5).map(|_| F::random(&mut rng)).collect();
        let t = eq_table(&r);
        assert_eq!(t.len(), 32);
        for (i, e) in t.iter().enumerate() {
            let want = r.iter().enumerate().fold(F::ONE, |acc, (j, rj)| {
                acc.mul(if i >> j & 1 == 1 { *rj } else { F::ONE.sub(*rj) })
            });
            assert_eq!(*e, want, "{} entry {i}", F::NAME);
        }
        // The table sums to 1.
        assert_eq!(t.iter().fold(F::ZERO, |a, b| a.add(*b)), F::ONE);
    }

    fn at_a_corner<F: Ext>(seed: u64) {
        // At a point of {0, 1}^n the extension is the entry of the vector there.
        let mut rng = SplitMix64(seed);
        let v: std::vec::Vec<F::BaseWord> = (0..16).map(|_| F::random_base(&mut rng)).collect();
        let r = [F::ONE, F::ZERO, F::ONE, F::ONE];
        let mut e = std::vec![F::ZERO; 16];
        e[0b1101] = F::ONE;
        assert_eq!(evaluate(&v, &r), F::inner_product_slow(&v, &e));
    }

    #[test]
    fn the_table_is_the_product_formula() {
        entries::<M61>(1);
        entries::<Kb4>(2);
        entries::<Gl2>(3);
        at_a_corner::<M61>(4);
        at_a_corner::<Kb4>(5);
        at_a_corner::<Gl2>(6);
    }
}
