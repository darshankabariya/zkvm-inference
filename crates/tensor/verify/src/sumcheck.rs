//! The check of a sumcheck round (Lund, Fortnow, Karloff and Nisan, 1992; in the form of Thaler,
//! "Time-optimal interactive proofs for circuit evaluation", 2013), as milestone M14 measured it
//! (`spike/m14/verify/src/sumcheck.rs`): the prover sends a polynomial `s` of degree `d` in one variable
//! as its values `s(0), ..., s(d)`; the verifier checks `s(0) + s(1) = claim`, writes the values into
//! the transcript, draws the challenge `r` and takes `s(r)` as the next claim.
//!
//! `s(r)` comes from Newton's forward differences. For degrees 2 and 3 the formula is M14's, operation
//! for operation; degree 5 (the zero-check of the slice) continues it.
use crate::field::{Gl, Gl2, G, INV2_GL};
use crate::reader::Reader;
use crate::sponge::{Perm16, Sponge};

const fn const_pow(base: u64, mut e: u64) -> u64 {
    let g = G as u128;
    let mut b = base as u128 % g;
    let mut acc: u128 = 1;
    while e > 0 {
        if e & 1 == 1 {
            acc = acc * b % g;
        }
        b = b * b % g;
        e >>= 1;
    }
    acc as u64
}

/// 1/k modulo g for k = 0..7 (entry 0 unused).
const INV: [u64; 8] = [
    0,
    1,
    INV2_GL,
    const_pow(3, G - 2),
    const_pow(4, G - 2),
    const_pow(5, G - 2),
    const_pow(6, G - 2),
    const_pow(7, G - 2),
];

/// `s(r)` from `s(0), ..., s(d)`, `d` from 2 to 7.
#[inline(always)]
pub fn interpolate(e: &[Gl2], r: Gl2) -> Gl2 {
    let n = e.len();
    if n == 3 || n == 4 {
        let d1 = e[1].sub(e[0]);
        let d2 = e[2].sub(e[1].double()).add(e[0]);
        let t2 = r.mul(r.sub(Gl2::ONE)).half();
        let mut g = e[0].add(d1.mul(r)).add(d2.mul(t2));
        if n == 4 {
            let d3 = e[3].sub(e[2].triple()).add(e[1].triple()).sub(e[0]);
            let t3 = t2.mul(r.sub(Gl2::small(2))).third();
            g = g.add(d3.mul(t3));
        }
        return g;
    }
    assert!((3..=8).contains(&n), "a round polynomial of degree 2 to 7");
    let mut d = [Gl2::ZERO; 8];
    d[..n].copy_from_slice(e);
    for k in 1..n {
        for i in (k..n).rev() {
            d[i] = d[i].sub(d[i - 1]);
        }
    }
    let mut acc = d[0];
    let mut t = Gl2::ONE;
    for k in 1..n {
        t = t.mul(r.sub(Gl2::small(k as u64 - 1))).mul_base(Gl(INV[k]));
        acc = acc.add(d[k].mul(t));
    }
    acc
}

/// One round read from the proof: checks the sum, absorbs the values, draws the challenge. Returns the
/// next claim and the challenge. A failed check is a panic with `what` as its message (D-010).
#[inline(always)]
pub fn round<P: Perm16>(
    claim: Gl2,
    degree: usize,
    rd: &mut Reader,
    t: &mut Sponge<P>,
    what: &'static str,
) -> (Gl2, Gl2) {
    let mut e = [Gl2::ZERO; 8];
    for v in e[..=degree].iter_mut() {
        *v = rd.gl2();
    }
    assert!(e[0].add(e[1]) == claim, "{}", what);
    t.gl2s(&e[..=degree]);
    let r = t.challenge();
    (interpolate(&e[..=degree], r), r)
}

/// `rounds` rounds one after the other; returns the last claim and the challenges, first round first.
pub fn rounds<P: Perm16>(
    mut claim: Gl2,
    degree: usize,
    n: usize,
    rd: &mut Reader,
    t: &mut Sponge<P>,
    what: &'static str,
) -> (Gl2, alloc::vec::Vec<Gl2>) {
    let mut point = alloc::vec::Vec::with_capacity(n);
    for _ in 0..n {
        let (c, r) = round(claim, degree, rd, t, what);
        claim = c;
        point.push(r);
    }
    (claim, point)
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    fn horner(c: &[Gl2], x: Gl2) -> Gl2 {
        c.iter().rev().fold(Gl2::ZERO, |acc, v| acc.mul(x).add(*v))
    }

    #[test]
    fn interpolation_is_evaluation() {
        let mut s = 7u64;
        let mut next = || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            Gl2([(s >> 1) % G, (s >> 3) % G])
        };
        for d in 2..=7usize {
            for _ in 0..200 {
                let c: std::vec::Vec<Gl2> = (0..=d).map(|_| next()).collect();
                let e: std::vec::Vec<Gl2> = (0..=d).map(|k| horner(&c, Gl2::small(k as u64))).collect();
                let r = next();
                assert_eq!(interpolate(&e, r), horner(&c, r), "degree {d}");
            }
        }
        for k in 1..8u64 {
            assert_eq!(Gl(k).mul(Gl(INV[k as usize])), Gl::ONE);
        }
    }
}
