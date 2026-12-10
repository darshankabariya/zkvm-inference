//! The relations of domain `U` and the leaves of its lookups, as polynomials of the values at one
//! index. The prover sums them over the domain in the zero-check; the verifier evaluates them once, at
//! the zero-check's last point, from the claimed values there. One function serves both.
//!
//! With `u` the 13 columns of [`crate::layout::u`], `p` the values of the row ([`crate::layout::p`]),
//! `M` and `B` the multiplier and bias of the hidden unit and `Y` the product's result (virtual):
//!
//! ```text
//! Z  = sum_j alpha_j u_j                (j = LO, HI, C2, C3, C4)     the cells of Y*M + half + 2^63
//! H  = u_HI + sum_j beta_j u_j          (j = C2, C3, C4)             Z >> (K - s)
//! v  = H - off + B                                                   rshr(Y*M, K - s) + B
//! e  = u_E0 + 2^16 u_E1,  d = u_D0 + 2^16 u_D1,  g = e - 2^24        g + 2^24 and 2^24 - g
//! o  = u_O0 + 2^16 u_O1 - 2^31                                       the output u
//! C1 = Z - Y M - half - 2^63
//! C2 = e + d - 2^25
//! C3 = f^3 - f                          f = u_FLAG
//! C4 = g - (1 - f^2) v - 2^24 f
//! C5 = b^3 - b                          b = u_BRANCH
//! C6 = (b^2 + b)(o - 64 g)
//! C7 = (b^2 - b) o
//! ```
//!
//! Every cell is below 2^16 by a range lookup, so `Z` as the cells give it is the integer below 2^64 that
//! the field's relation C1 names (docs/07-stage4-build-b.md, section 1). The leaves of the 14 lookups,
//! as `(numerator, gamma - tuple)`:
//!
//! | Lookup | Numerator | Tuple |
//! |---|---|---|
//! | the 11 cells | -1 | `w + delta * cell`, `w` = w0, w1 or 16 |
//! | the clamp's exception | `-f^2` | `f v - 2^24` |
//! | GELU | `-(1 - b^2)` | `(g + 8192) + delta * o` |
//! | GELU's exception | `-b^2` | `b g - 8192 - (b^2 - b) / 2` |
use crate::field::{Gl, Gl2, INV2_GL};
use crate::layout::{u, HALF_GELU, U_INSTANCES, U_RANGES};

/// Relations, then the numerator and the denominator of each of the 14 lookups.
pub const RELATIONS: usize = 7;
pub const TERMS: usize = RELATIONS + 2 * U_INSTANCES;
/// Values of the row a relation reads: those of domain `P` but the shift.
pub const ROW_VALUES: usize = 12;

/// The values at one index of domain `U`.
#[derive(Clone, Copy, Debug, Default)]
pub struct UPoint {
    pub u: [Gl2; u::COLUMNS],
    pub y: Gl2,
    pub m: Gl2,
    pub b: Gl2,
    /// alpha (5), beta (3), half, off, w0, w1: columns 1 to 12 of domain `P`.
    pub p: [Gl2; ROW_VALUES],
}

#[inline(always)]
fn c(v: u64) -> Gl2 {
    Gl2::from_base(Gl(v))
}

/// The terms at one index, in the order the zero-check combines them.
#[inline(always)]
pub fn terms(x: &UPoint, gamma: Gl2, delta: Gl2, out: &mut [Gl2; TERMS]) {
    let uu = &x.u;
    let alpha = &x.p[0..5];
    let beta = &x.p[5..8];
    let (half, off, w0, w1) = (x.p[8], x.p[9], x.p[10], x.p[11]);
    let two16 = c(1 << 16);
    let z = alpha[0]
        .mul(uu[u::LO])
        .add(alpha[1].mul(uu[u::HI]))
        .add(alpha[2].mul(uu[u::C2]))
        .add(alpha[3].mul(uu[u::C3]))
        .add(alpha[4].mul(uu[u::C4]));
    let h = uu[u::HI]
        .add(beta[0].mul(uu[u::C2]))
        .add(beta[1].mul(uu[u::C3]))
        .add(beta[2].mul(uu[u::C4]));
    let v = h.sub(off).add(x.b);
    let e = uu[u::E0].add(two16.mul(uu[u::E1]));
    let d = uu[u::D0].add(two16.mul(uu[u::D1]));
    let g = e.sub(c(1 << 24));
    let o = uu[u::O0].add(two16.mul(uu[u::O1])).sub(c(1 << 31));
    let f = uu[u::FLAG];
    let b = uu[u::BRANCH];
    let f2 = f.mul(f);
    let b2 = b.mul(b);

    out[0] = z.sub(x.y.mul(x.m)).sub(half).sub(c(1 << 63));
    out[1] = e.add(d).sub(c(1 << 25));
    out[2] = f2.mul(f).sub(f);
    out[3] = g.sub(Gl2::ONE.sub(f2).mul(v)).sub(f.mul(c(1 << 24)));
    out[4] = b2.mul(b).sub(b);
    out[5] = b2.add(b).mul(o.sub(g.mul(c(64))));
    out[6] = b2.sub(b).mul(o);

    let minus_one = Gl2::ONE.neg();
    for (k, &col) in U_RANGES.iter().enumerate() {
        let w = match col {
            u::LO => w0,
            u::HI => w1,
            _ => c(16),
        };
        out[RELATIONS + 2 * k] = minus_one;
        out[RELATIONS + 2 * k + 1] = gamma.sub(w.add(delta.mul(uu[col])));
    }
    let k = RELATIONS + 2 * U_RANGES.len();
    out[k] = f2.neg();
    out[k + 1] = gamma.sub(f.mul(v).sub(c(1 << 24)));
    out[k + 2] = Gl2::ONE.sub(b2).neg();
    out[k + 3] = gamma.sub(g.add(c(HALF_GELU)).add(delta.mul(o)));
    out[k + 4] = b2.neg();
    let branch_exc = b.mul(g).sub(c(HALF_GELU)).sub(b2.sub(b).mul_base(Gl(INV2_GL)));
    out[k + 5] = gamma.sub(branch_exc);
}

/// `sum_k coefficient_k term_k`.
#[inline(always)]
pub fn combined(x: &UPoint, gamma: Gl2, delta: Gl2, coefficients: &[Gl2; TERMS]) -> Gl2 {
    let mut t = [Gl2::ZERO; TERMS];
    terms(x, gamma, delta, &mut t);
    let mut acc = Gl2::ZERO;
    for k in 0..TERMS {
        acc = acc.add(coefficients[k].mul(t[k]));
    }
    acc
}
