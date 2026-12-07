//! Goldilocks, modulus g = 2^64 - 2^32 + 1 ([`Gl`]), and its extension of degree 2 by x^2 = 7
//! ([`Gl2`]): the field of build B (docs/07-stage4-build-b.md, section 1).
//!
//! The arithmetic is that of milestone M14 (`spike/m14/verify/src/field.rs`), whose cost in SP1's
//! guest M14 measured: the reduction of a 128-bit product by 2^64 = 2^32 - 1 and 2^96 = -1 modulo g,
//! and the product in the extension as four products and four reductions. Every value is kept
//! canonical, below g. 7 is not a square modulo g, so the extension is a field
//! (`python3 -I model/m14_verifier.py` checks it by Euler's criterion; a test here does too).
//!
//! Added for M15: negation, powers and inverses, signed integers, the roots of unity of the
//! Reed-Solomon code, and the product of an element of the extension by one of Goldilocks.

/// Goldilocks' modulus, 2^64 - 2^32 + 1.
pub const G: u64 = 0xFFFF_FFFF_0000_0001;
/// 2^64 modulo g.
const EPS: u64 = 0xFFFF_FFFF;
/// 1/3 modulo g.
const INV3_GL: u64 = 0xAAAA_AAAA_0000_0001;
/// 1/2 modulo g.
pub const INV2_GL: u64 = 0x7FFF_FFFF_8000_0001;
/// The extension is by x^2 = W.
pub const GL_W: u64 = 7;
/// 2^128 modulo g: (2^32 - 1)^2 = 2^64 - 2^33 + 1 = -2^32 modulo g (tested).
pub const GL_2_128: u64 = G - (1 << 32);
/// The largest power of two dividing g - 1 is 2^32.
pub const TWO_ADICITY: u32 = 32;
/// A generator of the multiplicative group of Goldilocks; its powers by (g - 1) / 2^32 have order 2^32
/// (tested).
pub const GENERATOR: u64 = 7;

macro_rules! count {
    ($kind:ident, $n:expr) => {
        #[cfg(feature = "count")]
        crate::count::add(crate::count::Kind::$kind, $n);
    };
}
pub(crate) use count;

/// An element of Goldilocks, below g. Laid out as its word (`repr(transparent)`), so that the words of a
/// proof the reader has checked are viewed as elements without a copy (`verifier::gl_slice`).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash, PartialOrd, Ord)]
#[repr(transparent)]
pub struct Gl(pub u64);

#[inline(always)]
pub fn gl_add(a: u64, b: u64) -> u64 {
    let (s, carry) = a.overflowing_add(b);
    if carry {
        // a + b - 2^64 + (2^64 mod g), below g because a + b < 2g.
        s + EPS
    } else if s >= G {
        s - G
    } else {
        s
    }
}

#[inline(always)]
pub fn gl_sub(a: u64, b: u64) -> u64 {
    if a >= b {
        a - b
    } else {
        // a - b + 2^64 - (2^64 mod g); the first term is at least 2^32.
        a.wrapping_sub(b) - EPS
    }
}

/// A 128-bit integer modulo g, from 2^64 = 2^32 - 1 and 2^96 = -1 modulo g.
#[inline(always)]
pub fn reduce_gl(x: u128) -> u64 {
    let lo = x as u64;
    let hi = (x >> 64) as u64;
    let hi_hi = hi >> 32;
    let hi_lo = hi & EPS;
    let (mut t0, borrow) = lo.overflowing_sub(hi_hi);
    if borrow {
        // t0 is then at least 2^64 - 2^32 + 1, so this does not wrap.
        t0 -= EPS;
    }
    let t1 = hi_lo * EPS; // below 2^64
    let (mut t2, carry) = t0.overflowing_add(t1);
    if carry {
        // t2 is then below t1 <= 2^64 - 2^33 + 1, so this does not wrap.
        t2 += EPS;
    }
    if t2 >= G {
        t2 - G
    } else {
        t2
    }
}

#[inline(always)]
pub fn gl_mul(a: u64, b: u64) -> u64 {
    reduce_gl(a as u128 * b as u128)
}

#[inline(always)]
fn gl_half(a: u64) -> u64 {
    if a & 1 == 0 {
        a >> 1
    } else {
        (a >> 1) + (G >> 1) + 1
    }
}

impl Gl {
    pub const ZERO: Gl = Gl(0);
    pub const ONE: Gl = Gl(1);

    #[inline(always)]
    pub fn add(self, rhs: Gl) -> Gl {
        count!(BaseAdd, 1);
        Gl(gl_add(self.0, rhs.0))
    }
    #[inline(always)]
    pub fn sub(self, rhs: Gl) -> Gl {
        count!(BaseAdd, 1);
        Gl(gl_sub(self.0, rhs.0))
    }
    #[inline(always)]
    pub fn mul(self, rhs: Gl) -> Gl {
        count!(BaseMul, 1);
        Gl(gl_mul(self.0, rhs.0))
    }
    #[inline(always)]
    pub fn neg(self) -> Gl {
        Gl(if self.0 == 0 { 0 } else { G - self.0 })
    }
    #[inline(always)]
    pub fn half(self) -> Gl {
        Gl(gl_half(self.0))
    }
    #[inline(always)]
    pub fn double(self) -> Gl {
        self.add(self)
    }
    /// The integer `v` modulo g.
    #[inline(always)]
    pub fn from_u64(v: u64) -> Gl {
        Gl(if v >= G { v - G } else { v })
    }
    /// The integer `v` modulo g: a negative `v` is g - |v|.
    #[inline(always)]
    pub fn from_i64(v: i64) -> Gl {
        Gl((v as i128).rem_euclid(G as i128) as u64)
    }
    /// The integer `v` modulo g, for any 128-bit `v`.
    pub fn from_i128(v: i128) -> Gl {
        Gl(v.rem_euclid(G as i128) as u64)
    }
    pub fn pow(self, mut e: u64) -> Gl {
        let mut base = self;
        let mut acc = Gl::ONE;
        while e > 0 {
            if e & 1 == 1 {
                acc = acc.mul(base);
            }
            base = base.mul(base);
            e >>= 1;
        }
        acc
    }
    /// The inverse, by Fermat; zero for zero.
    pub fn inverse(self) -> Gl {
        self.pow(G - 2)
    }
    /// The element as the signed integer of least magnitude: values above (g - 1) / 2 are negative.
    pub fn to_i64(self) -> i64 {
        if self.0 > G / 2 {
            -((G - self.0) as i64)
        } else {
            self.0 as i64
        }
    }
}

/// A primitive 2^`log_n`-th root of unity, `log_n` <= 32: the power of [`GENERATOR`] by
/// (g - 1) / 2^`log_n`.
pub fn root_of_unity(log_n: u32) -> Gl {
    assert!(log_n <= TWO_ADICITY, "a domain of 2^{log_n} points");
    Gl(GENERATOR).pow((G - 1) >> log_n)
}

/// An element of Goldilocks' extension of degree 2: `c[0] + c[1] x`, x^2 = 7.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Gl2(pub [u64; 2]);

impl Gl2 {
    pub const ZERO: Gl2 = Gl2([0; 2]);
    pub const ONE: Gl2 = Gl2([1, 0]);

    #[inline(always)]
    pub fn from_base(b: Gl) -> Gl2 {
        Gl2([b.0, 0])
    }
    #[inline(always)]
    pub fn small(n: u64) -> Gl2 {
        Gl2([Gl::from_u64(n).0, 0])
    }
    #[inline(always)]
    pub fn add(self, rhs: Gl2) -> Gl2 {
        count!(ExtAdd, 1);
        Gl2([gl_add(self.0[0], rhs.0[0]), gl_add(self.0[1], rhs.0[1])])
    }
    #[inline(always)]
    pub fn sub(self, rhs: Gl2) -> Gl2 {
        count!(ExtAdd, 1);
        Gl2([gl_sub(self.0[0], rhs.0[0]), gl_sub(self.0[1], rhs.0[1])])
    }
    #[inline(always)]
    pub fn neg(self) -> Gl2 {
        Gl2::ZERO.sub(self)
    }
    /// Four products, four reductions. The constant term adds 7 times a reduced product to an
    /// unreduced one: below (g - 1)^2 + 7 * 2^64 < 2^128 (tested).
    #[inline(always)]
    pub fn mul(self, rhs: Gl2) -> Gl2 {
        count!(ExtMul, 1);
        let [a0, a1] = self.0;
        let [b0, b1] = rhs.0;
        let r11 = gl_mul(a1, b1);
        let c0 = reduce_gl(a0 as u128 * b0 as u128 + GL_W as u128 * r11 as u128);
        let c1 = gl_add(gl_mul(a0, b1), gl_mul(a1, b0));
        Gl2([c0, c1])
    }
    /// The product by an element of Goldilocks: two products.
    #[inline(always)]
    pub fn mul_base(self, b: Gl) -> Gl2 {
        count!(ExtBaseMul, 1);
        Gl2([gl_mul(self.0[0], b.0), gl_mul(self.0[1], b.0)])
    }
    #[inline(always)]
    pub fn half(self) -> Gl2 {
        Gl2(self.0.map(gl_half))
    }
    #[inline(always)]
    pub fn third(self) -> Gl2 {
        Gl2(self.0.map(|v| gl_mul(v, INV3_GL)))
    }
    #[inline(always)]
    pub fn double(self) -> Gl2 {
        self.add(self)
    }
    #[inline(always)]
    pub fn triple(self) -> Gl2 {
        self.add(self).add(self)
    }
    #[inline(always)]
    pub fn square(self) -> Gl2 {
        self.mul(self)
    }
    pub fn pow(self, mut e: u64) -> Gl2 {
        let mut base = self;
        let mut acc = Gl2::ONE;
        while e > 0 {
            if e & 1 == 1 {
                acc = acc.mul(base);
            }
            base = base.mul(base);
            e >>= 1;
        }
        acc
    }
    /// The inverse: (a0 - a1 x) / (a0^2 - 7 a1^2); zero for zero.
    pub fn inverse(self) -> Gl2 {
        let [a0, a1] = self.0;
        let norm = Gl(a0).mul(Gl(a0)).sub(Gl(GL_W).mul(Gl(a1)).mul(Gl(a1)));
        let inv = norm.inverse();
        Gl2([gl_mul(a0, inv.0), Gl(a1).neg().mul(inv).0])
    }
    /// The six limbs that stand for this element in the transcript, each below 2^30 (30, 30 and 4
    /// bits of each coefficient), as M14's transcript cut it.
    #[inline(always)]
    pub fn limbs(self, out: &mut [u32]) {
        for (k, v) in self.0.iter().enumerate() {
            gl_limbs(*v, &mut out[3 * k..3 * k + 3]);
        }
    }
    /// A challenge from the first four elements of a Poseidon2 state, each below q < 2^31: two make a
    /// value below 2^63 < g, as M14's transcript drew it. The challenge is not uniform in the field.
    #[inline(always)]
    pub fn from_p2(w: &[u32]) -> Gl2 {
        Gl2([((w[0] as u64) << 32) | w[1] as u64, ((w[2] as u64) << 32) | w[3] as u64])
    }
    pub fn is_zero(self) -> bool {
        self.0 == [0, 0]
    }
}

/// The three limbs of an element of Goldilocks in the transcript: 30, 30 and 4 bits.
#[inline(always)]
pub fn gl_limbs(v: u64, out: &mut [u32]) {
    out[0] = (v & 0x3FFF_FFFF) as u32;
    out[1] = ((v >> 30) & 0x3FFF_FFFF) as u32;
    out[2] = (v >> 60) as u32;
}

/// The sum of the products `c * v` of elements of the extension by elements of Goldilocks, as one
/// reduction a component: each component's 128-bit products are summed in 192 bits, a `u128` and a count
/// of its carries, and reduced once at the end with 2^128 = [`GL_2_128`] modulo g; a component that did
/// not carry, as a sum of one term never does, skips that correction. This is the form of
/// milestone M14's inner product (`spike/m14/verify/src/field.rs`), used for a row's combination in an
/// opening (`docs/05-open-questions.md`, Q34). It counts as `ExtBaseMul` and `ExtAdd` a term, as the
/// form with a reduction a product does, so that the counts do not depend on the form.
#[inline(always)]
pub fn inner_base<I: IntoIterator<Item = (Gl2, Gl)>>(terms: I) -> Gl2 {
    let mut lo = [0u128; 2];
    let mut hi = [0u64; 2];
    #[cfg(feature = "count")]
    let mut n = 0u64;
    for (c, v) in terms {
        for k in 0..2 {
            let (sum, carry) = lo[k].overflowing_add(c.0[k] as u128 * v.0 as u128);
            lo[k] = sum;
            hi[k] += carry as u64;
        }
        #[cfg(feature = "count")]
        {
            n += 1;
        }
    }
    count!(ExtBaseMul, n);
    count!(ExtAdd, n);
    // `gl_mul` reduces any 128-bit product, so the count of carries needs no reduction of its own.
    let reduce = |k: usize| {
        if hi[k] == 0 {
            reduce_gl(lo[k])
        } else {
            gl_add(reduce_gl(lo[k]), gl_mul(hi[k], GL_2_128))
        }
    };
    Gl2([reduce(0), reduce(1)])
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec::Vec;

    /// SplitMix64 (Steele, Lea and Flood, 2014), for test inputs only.
    fn mix(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn random(state: &mut u64) -> u64 {
        loop {
            let v = mix(state);
            if v < G {
                return v;
            }
        }
    }

    #[test]
    fn base_arithmetic_against_remainders() {
        let mut s = 1;
        let mut edge: Vec<u64> = std::vec![0, 1, 2, G - 1, G - 2, EPS, 1 << 32, (1 << 63) - 1, 1 << 63];
        for _ in 0..2000 {
            edge.push(random(&mut s));
        }
        for &a in &edge {
            for &b in edge.iter().take(60) {
                let (x, y) = (a as u128, b as u128);
                let g = G as u128;
                assert_eq!(gl_add(a, b) as u128, (x + y) % g);
                assert_eq!(gl_sub(a, b) as u128, (x + g - y) % g);
                assert_eq!(gl_mul(a, b) as u128, (x * y) % g);
            }
            assert_eq!(Gl(a).half().double(), Gl(a));
        }
        assert_eq!(gl_mul(2, INV2_GL), 1);
        assert_eq!(gl_mul(3, INV3_GL), 1);
    }

    #[test]
    fn signed_integers() {
        assert_eq!(Gl::from_i64(-1), Gl(G - 1));
        assert_eq!(Gl::from_i64(i64::MIN).add(Gl(1 << 63)), Gl::ZERO);
        assert_eq!(Gl::from_i64(-5).to_i64(), -5);
        assert_eq!(Gl::from_i64(1 << 40).to_i64(), 1 << 40);
        assert_eq!(Gl::from_i128(-(G as i128) - 3), Gl(G - 3));
    }

    #[test]
    fn inverses() {
        let mut s = 2;
        for _ in 0..200 {
            let a = Gl(random(&mut s));
            if a != Gl::ZERO {
                assert_eq!(a.mul(a.inverse()), Gl::ONE);
            }
            let b = Gl2([random(&mut s), random(&mut s)]);
            if !b.is_zero() {
                assert_eq!(b.mul(b.inverse()), Gl2::ONE);
            }
        }
    }

    #[test]
    fn seven_is_not_a_square_and_the_roots_have_their_order() {
        // Euler's criterion: 7^((g - 1) / 2) = -1.
        assert_eq!(Gl(GL_W).pow((G - 1) / 2), Gl(G - 1));
        let w = root_of_unity(32);
        assert_eq!(w.pow(1 << 31), Gl(G - 1));
        assert_eq!(w.pow(1 << 32), Gl::ONE);
        for log_n in [1u32, 5, 21, 25] {
            let r = root_of_unity(log_n);
            assert_eq!(r.pow(1 << (log_n - 1)), Gl(G - 1));
        }
    }

    #[test]
    fn extension_product_is_the_schoolbook_one() {
        let mut s = 3;
        let mut pairs = std::vec![(Gl2([G - 1; 2]), Gl2([G - 1; 2]))];
        for _ in 0..2000 {
            pairs.push((Gl2([random(&mut s), random(&mut s)]), Gl2([random(&mut s), random(&mut s)])));
        }
        let g = G as u128;
        for (a, b) in pairs {
            let c0 = ((a.0[0] as u128 * b.0[0] as u128) % g + 7 * ((a.0[1] as u128 * b.0[1] as u128) % g)) % g;
            let c1 = ((a.0[0] as u128 * b.0[1] as u128) % g + (a.0[1] as u128 * b.0[0] as u128) % g) % g;
            assert_eq!(a.mul(b), Gl2([c0 as u64, c1 as u64]));
            assert_eq!(a.mul_base(Gl(b.0[0])), a.mul(Gl2([b.0[0], 0])));
        }
    }

    #[test]
    fn two_to_the_128_modulo_g() {
        let two_64 = ((1u128 << 64) % G as u128) as u64;
        assert_eq!(gl_mul(two_64, two_64), GL_2_128);
    }

    /// The wide sum equals the sum of products each reduced, on random terms and on terms of g - 1, whose
    /// products carry out of 128 bits at almost every term; lengths up to 70,000 terms.
    #[test]
    fn inner_base_is_the_sum_of_reduced_products() {
        let mut s = 5;
        for n in [0usize, 1, 2, 3, 4, 17, 256, 1000, 70_000] {
            for worst in [false, true] {
                let terms: Vec<(Gl2, Gl)> = (0..n)
                    .map(|_| {
                        if worst {
                            (Gl2([G - 1; 2]), Gl(G - 1))
                        } else {
                            (Gl2([random(&mut s), random(&mut s)]), Gl(random(&mut s)))
                        }
                    })
                    .collect();
                let slow = terms.iter().fold(Gl2::ZERO, |acc, (c, v)| acc.add(c.mul_base(*v)));
                assert_eq!(inner_base(terms.iter().copied()), slow, "n = {n}, worst = {worst}");
            }
        }
    }
}
