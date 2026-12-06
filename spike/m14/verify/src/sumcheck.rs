//! The check of one round of a sumcheck (Lund, Fortnow, Karloff and Nisan, 1992; in the form of
//! Thaler, "Time-optimal interactive proofs for circuit evaluation", 2013,
//! https://arxiv.org/abs/1304.3812).
//!
//! In a round the prover sends a polynomial `g` of degree `d` in one variable as its values
//! `g(0), ..., g(d)`. The verifier
//! 1. checks `g(0) + g(1) = claim`,
//! 2. writes the values into the transcript and draws the challenge `r` from it,
//! 3. takes `g(r)` as the claim of the next round.
//!
//! `g(r)` is computed from the values by Newton's forward differences:
//! `g(r) = g(0) + r D1 + r (r - 1) / 2 D2 + r (r - 1) (r - 2) / 6 D3`, with `D1 = g(1) - g(0)`,
//! `D2 = g(2) - 2 g(1) + g(0)` and `D3 = g(3) - 3 g(2) + 3 g(1) - g(0)`. Degree 2 takes three
//! multiplications and a halving, degree 3 five and a halving and a division by 3.
//!
//! A protocol that sends `d` values and lets the verifier compute the last from the claim sends one
//! element fewer; this one sends all `d + 1` and checks the sum, as the textbook does.

use crate::field::{Ext, Field};
use crate::transcript::Transcript;

/// `g(r)` from `g(0), ..., g(d)`, `d` = 2 or 3.
#[inline(always)]
pub fn interpolate<F: Field>(e: &[F], r: F) -> F {
    let d1 = e[1].sub(e[0]);
    let d2 = e[2].sub(e[1].double()).add(e[0]);
    let t2 = r.mul(r.sub(F::ONE)).half();
    let mut g = e[0].add(d1.mul(r)).add(d2.mul(t2));
    if e.len() == 4 {
        let d3 = e[3].sub(e[2].triple()).add(e[1].triple()).sub(e[0]);
        let t3 = t2.mul(r.sub(F::small(2))).third();
        g = g.add(d3.mul(t3));
    }
    g
}

/// One round: checks the sum, draws the challenge, returns the next claim. Panics if the sum is
/// not the claim: in the guest a failed check is a panic, as in the check of the repository (D-010).
#[inline(always)]
pub fn round<F: Ext, T: Transcript<F>>(claim: F, evals: &[F], t: &mut T) -> F {
    assert!(
        evals[0].add(evals[1]) == claim,
        "sumcheck round: g(0) + g(1) is not the claim"
    );
    let r = t.absorb_squeeze(evals);
    interpolate(evals, r)
}

/// Rounds one after the other, each read from `words`: `d + 1` elements a round, [`Ext::WORDS`]
/// words an element. Returns the claim after the last round.
pub fn rounds<F: Ext, T: Transcript<F>>(
    mut claim: F,
    words: &[F::Word],
    degree: usize,
    t: &mut T,
) -> F {
    assert!(degree == 2 || degree == 3, "degree 2 or 3");
    let per_round = (degree + 1) * F::WORDS;
    assert!(words.len() % per_round == 0, "a round is cut short");
    let mut evals = [F::ZERO; 4];
    for chunk in words.chunks_exact(per_round) {
        for (j, e) in evals[..=degree].iter_mut().enumerate() {
            *e = F::from_words(&chunk[j * F::WORDS..(j + 1) * F::WORDS]);
        }
        claim = round(claim, &evals[..=degree], t);
    }
    claim
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Gl2, Kb4, M61};
    use crate::SplitMix64;

    fn horner<F: Field>(c: &[F], x: F) -> F {
        c.iter().rev().fold(F::ZERO, |acc, v| acc.mul(x).add(*v))
    }

    fn against_the_polynomial<F: Ext>(seed: u64) {
        let mut rng = SplitMix64(seed);
        for d in [2usize, 3] {
            for _ in 0..500 {
                let c: std::vec::Vec<F> = (0..=d).map(|_| F::random(&mut rng)).collect();
                let e: std::vec::Vec<F> = (0..=d).map(|k| horner(&c, F::small(k as u32))).collect();
                let r = F::random(&mut rng);
                assert_eq!(interpolate(&e, r), horner(&c, r), "{} degree {d}", F::NAME);
            }
        }
    }
    extern crate std;

    #[test]
    fn interpolation_is_evaluation() {
        against_the_polynomial::<M61>(1);
        against_the_polynomial::<Kb4>(2);
        against_the_polynomial::<Gl2>(3);
    }
}
