//! The fields of milestone M14.
//!
//! | Type | Field | Element | Base of the vectors of [`crate::eq`] |
//! |---|---|---|---|
//! | [`M61`] | integers modulo p = 2^61 - 1, the field of the check (`SPEC-0002`, section 3) | one `u64` | [`M61`] itself |
//! | [`Kb4`] | KoalaBear, modulus q = 2^31 - 2^24 + 1, extended by x^4 = 3 | four `u32` | [`Kb`] |
//! | [`Gl2`] | Goldilocks, modulus g = 2^64 - 2^32 + 1, extended by x^2 = 7 | two `u64` | [`Gl`] |
//!
//! The extensions are fields because 3 is not a square modulo q (q = 1 mod 4) and 7 is not a square
//! modulo g; `python3 -I model/m14_verifier.py` checks both by Euler's criterion. KoalaBear's
//! extension is the one SP1 itself uses (`p3-koala-bear` 0.4.3-succinct, `src/extension.rs`, line 40,
//! read in cargo's registry).
//!
//! Every value is kept canonical: an integer below the modulus, for each coefficient of an extension.
//! Products are reduced with plain integer arithmetic: the shape of 2^61 - 1 for [`M61`], a
//! remainder of a 64-bit product for KoalaBear, and the shape of g for Goldilocks. Where several
//! products are added before one reduction (the multiplication of [`Kb4`], the inner products) the
//! bound that keeps the sum from overflowing is written next to it and tested.

use crate::SplitMix64;

/// Arithmetic of a finite field as the guest runs it.
pub trait Field: Copy + PartialEq + Eq + core::fmt::Debug {
    const ZERO: Self;
    const ONE: Self;
    fn add(self, rhs: Self) -> Self;
    fn sub(self, rhs: Self) -> Self;
    fn mul(self, rhs: Self) -> Self;
    /// `self / 2`.
    fn half(self) -> Self;
    /// `self / 3`.
    fn third(self) -> Self;
    /// The integer `n`.
    fn small(n: u32) -> Self;
    /// `2 * self`.
    #[inline(always)]
    fn double(self) -> Self {
        self.add(self)
    }
    /// `3 * self`.
    #[inline(always)]
    fn triple(self) -> Self {
        self.add(self).add(self)
    }
}

/// A field in which the measured protocols draw their challenges: how its elements are read from
/// input, written into a transcript and drawn from one, and the inner product of a vector of its
/// base field against a vector of its own elements.
pub trait Ext: Field {
    /// The machine word of an input buffer of elements of this field.
    type Word: Copy + Default + core::fmt::Debug + PartialEq;
    /// Words per element in an input buffer.
    const WORDS: usize;
    /// The machine word of an element of the base field, in an input buffer.
    type BaseWord: Copy + Default + core::fmt::Debug + PartialEq;
    /// Elements of KoalaBear, each below 2^30, that stand for one element in a Poseidon2 transcript.
    const LIMBS: usize;
    /// Bytes of one element in a SHA-256 transcript, little-endian.
    const BYTES: usize;
    /// Name in the output of the host.
    const NAME: &'static str;

    /// An element from its words in an input buffer. Panics if a value is not canonical: a verifier
    /// that reads field elements from a proof must check that.
    fn from_words(w: &[Self::Word]) -> Self;
    fn to_words(self, out: &mut [Self::Word]);
    fn limbs(self, out: &mut [u32]);
    fn to_bytes(self, out: &mut [u8]);
    /// A challenge from the first elements of a Poseidon2 state (each below q).
    fn from_p2(w: &[u32]) -> Self;
    /// A challenge from a SHA-256 digest.
    fn from_sha(h: &[u8; 32]) -> Self;
    /// `sum_i v[i] * e[i]`, `v` in the base field, canonical (it panics otherwise), `e` in this field.
    fn inner_product(v: &[Self::BaseWord], e: &[Self]) -> Self;
    /// The same sum, one reduced product at a time: the reference for the tests.
    fn inner_product_slow(v: &[Self::BaseWord], e: &[Self]) -> Self;
    /// A uniformly drawn element, for test inputs.
    fn random(rng: &mut SplitMix64) -> Self;
    /// A uniformly drawn element of the base field, for test inputs.
    fn random_base(rng: &mut SplitMix64) -> Self::BaseWord;
}

// -------------------------------------------------------------------------------------------------
// 2^61 - 1
// -------------------------------------------------------------------------------------------------

/// The modulus 2^61 - 1.
pub const P61: u64 = (1 << 61) - 1;
/// 1/3 modulo 2^61 - 1.
const INV3_61: u64 = 0x1555_5555_5555_5555;

/// An element of the field 2^61 - 1, below the modulus.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct M61(pub u64);

#[inline(always)]
fn add61(a: u64, b: u64) -> u64 {
    // a, b <= p: the sum is below 2^62.
    let s = a + b;
    if s >= P61 {
        s - P61
    } else {
        s
    }
}

/// Any 128-bit integer modulo 2^61 - 1: 2^61 = 1, so it is the sum of its three 61-bit digits.
#[inline(always)]
pub fn reduce61(x: u128) -> u64 {
    let lo = (x as u64) & P61;
    let mid = ((x >> 61) as u64) & P61;
    let hi = (x >> 122) as u64;
    let s = lo + mid + hi; // below 2^63
    add61(s & P61, s >> 61)
}

impl Field for M61 {
    const ZERO: Self = M61(0);
    const ONE: Self = M61(1);

    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        M61(add61(self.0, rhs.0))
    }

    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        M61(if self.0 >= rhs.0 {
            self.0 - rhs.0
        } else {
            self.0 + P61 - rhs.0
        })
    }

    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        // Below 2^122: the low 61 bits plus the rest, which is below 2^61.
        let x = (self.0 as u128) * (rhs.0 as u128);
        M61(add61((x as u64) & P61, (x >> 61) as u64))
    }

    #[inline(always)]
    fn half(self) -> Self {
        M61(if self.0 & 1 == 0 {
            self.0 >> 1
        } else {
            (self.0 + P61) >> 1
        })
    }

    #[inline(always)]
    fn third(self) -> Self {
        self.mul(M61(INV3_61))
    }

    #[inline(always)]
    fn small(n: u32) -> Self {
        M61(n as u64)
    }
}

/// Products of two canonical values of 2^61 - 1 added before one reduction: each is below 2^122,
/// so 32 of them are below 2^127 and fit a `u128` (the block of `spike/m0`, `mac_ff_lazy`).
pub const M61_BLOCK: usize = 32;

impl Ext for M61 {
    type Word = u64;
    const WORDS: usize = 1;
    type BaseWord = u64;
    const LIMBS: usize = 3;
    const BYTES: usize = 8;
    const NAME: &'static str = "m61";

    #[inline(always)]
    fn from_words(w: &[u64]) -> Self {
        assert!(w[0] < P61, "not an element of the field 2^61 - 1");
        M61(w[0])
    }

    fn to_words(self, out: &mut [u64]) {
        out[0] = self.0;
    }

    #[inline(always)]
    fn limbs(self, out: &mut [u32]) {
        out[0] = (self.0 & 0x3FFF_FFFF) as u32;
        out[1] = ((self.0 >> 30) & 0x3FFF_FFFF) as u32;
        out[2] = (self.0 >> 60) as u32;
    }

    #[inline(always)]
    fn to_bytes(self, out: &mut [u8]) {
        out[..8].copy_from_slice(&self.0.to_le_bytes());
    }

    #[inline(always)]
    fn from_p2(w: &[u32]) -> Self {
        // Two elements below q < 2^31 make 62 bits; keep the low 61, and p itself counts as 0.
        let v = (((w[0] as u64) << 31) | w[1] as u64) & P61;
        M61(if v == P61 { 0 } else { v })
    }

    #[inline(always)]
    fn from_sha(h: &[u8; 32]) -> Self {
        // As the challenges of SPEC-0002, section 6: a little-endian word, its low 61 bits, p as 0.
        let v = u64::from_le_bytes([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]]) & P61;
        M61(if v == P61 { 0 } else { v })
    }

    fn inner_product(v: &[u64], e: &[M61]) -> M61 {
        assert_eq!(v.len(), e.len());
        let mut acc = 0u64;
        for (vb, eb) in v.chunks(M61_BLOCK).zip(e.chunks(M61_BLOCK)) {
            let mut s: u128 = 0;
            for (x, y) in vb.iter().zip(eb) {
                assert!(*x < P61, "not an element of the field 2^61 - 1");
                s += (*x as u128) * (y.0 as u128);
            }
            acc = add61(acc, reduce61(s));
        }
        M61(acc)
    }

    fn inner_product_slow(v: &[u64], e: &[M61]) -> M61 {
        v.iter()
            .zip(e)
            .fold(M61::ZERO, |acc, (x, y)| acc.add(M61(*x).mul(*y)))
    }

    fn random(rng: &mut SplitMix64) -> Self {
        M61(rng.below(P61))
    }

    fn random_base(rng: &mut SplitMix64) -> u64 {
        rng.below(P61)
    }
}

// -------------------------------------------------------------------------------------------------
// KoalaBear and its extension of degree 4
// -------------------------------------------------------------------------------------------------

/// KoalaBear's modulus, 2^31 - 2^24 + 1.
pub const Q: u32 = 2_130_706_433;
const Q64: u64 = Q as u64;
/// 1/3 modulo q.
const INV3_KB: u32 = 710_235_478;
/// The extension is by x^4 = W.
pub const KB_W: u64 = 3;

/// An element of KoalaBear, below q.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Kb(pub u32);

#[inline(always)]
fn kb_add(a: u32, b: u32) -> u32 {
    // 2q < 2^32.
    let s = a + b;
    if s >= Q {
        s - Q
    } else {
        s
    }
}

#[inline(always)]
fn kb_sub(a: u32, b: u32) -> u32 {
    if a >= b {
        a - b
    } else {
        a + Q - b
    }
}

#[inline(always)]
fn kb_mul(a: u32, b: u32) -> u32 {
    ((a as u64 * b as u64) % Q64) as u32
}

#[inline(always)]
fn kb_half(a: u32) -> u32 {
    if a & 1 == 0 {
        a >> 1
    } else {
        (a + Q) >> 1
    }
}

impl Field for Kb {
    const ZERO: Self = Kb(0);
    const ONE: Self = Kb(1);
    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        Kb(kb_add(self.0, rhs.0))
    }
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        Kb(kb_sub(self.0, rhs.0))
    }
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        Kb(kb_mul(self.0, rhs.0))
    }
    #[inline(always)]
    fn half(self) -> Self {
        Kb(kb_half(self.0))
    }
    #[inline(always)]
    fn third(self) -> Self {
        Kb(kb_mul(self.0, INV3_KB))
    }
    #[inline(always)]
    fn small(n: u32) -> Self {
        Kb(n % Q)
    }
}

/// An element of KoalaBear's extension of degree 4: `c[0] + c[1] x + c[2] x^2 + c[3] x^3`, x^4 = 3.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Kb4(pub [u32; 4]);

impl Field for Kb4 {
    const ZERO: Self = Kb4([0; 4]);
    const ONE: Self = Kb4([1, 0, 0, 0]);

    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        let (a, b) = (self.0, rhs.0);
        Kb4([
            kb_add(a[0], b[0]),
            kb_add(a[1], b[1]),
            kb_add(a[2], b[2]),
            kb_add(a[3], b[3]),
        ])
    }

    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        let (a, b) = (self.0, rhs.0);
        Kb4([
            kb_sub(a[0], b[0]),
            kb_sub(a[1], b[1]),
            kb_sub(a[2], b[2]),
            kb_sub(a[3], b[3]),
        ])
    }

    /// Schoolbook, with products added in 64 bits before a reduction. Each product of two values
    /// below q is below q^2 < 2^62, and 4 q^2 < 2^64 (tested), so a coefficient takes up to four of
    /// them; the terms with x^4 = 3 are reduced once and then multiplied by 3, which keeps every
    /// sum below 3 q^2 + 3 q.
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        let [a0, a1, a2, a3] = self.0.map(|v| v as u64);
        let [b0, b1, b2, b3] = rhs.0.map(|v| v as u64);
        let w0 = ((a1 * b3 + a2 * b2 + a3 * b1) % Q64) * KB_W;
        let w1 = ((a2 * b3 + a3 * b2) % Q64) * KB_W;
        let w2 = ((a3 * b3) % Q64) * KB_W;
        Kb4([
            ((a0 * b0 + w0) % Q64) as u32,
            ((a0 * b1 + a1 * b0 + w1) % Q64) as u32,
            ((a0 * b2 + a1 * b1 + a2 * b0 + w2) % Q64) as u32,
            ((a0 * b3 + a1 * b2 + a2 * b1 + a3 * b0) % Q64) as u32,
        ])
    }

    #[inline(always)]
    fn half(self) -> Self {
        Kb4(self.0.map(kb_half))
    }

    #[inline(always)]
    fn third(self) -> Self {
        Kb4(self.0.map(|v| kb_mul(v, INV3_KB)))
    }

    #[inline(always)]
    fn small(n: u32) -> Self {
        Kb4([n % Q, 0, 0, 0])
    }
}

impl Ext for Kb4 {
    type Word = u32;
    const WORDS: usize = 4;
    type BaseWord = u32;
    const LIMBS: usize = 4;
    const BYTES: usize = 16;
    const NAME: &'static str = "kb4";

    #[inline(always)]
    fn from_words(w: &[u32]) -> Self {
        let c = [w[0], w[1], w[2], w[3]];
        assert!(c.iter().all(|v| *v < Q), "not an element of KoalaBear");
        Kb4(c)
    }

    fn to_words(self, out: &mut [u32]) {
        out[..4].copy_from_slice(&self.0);
    }

    #[inline(always)]
    fn limbs(self, out: &mut [u32]) {
        // Each coefficient is below q, so it is an element of the permutation's field as it is.
        out[..4].copy_from_slice(&self.0);
    }

    #[inline(always)]
    fn to_bytes(self, out: &mut [u8]) {
        for (k, v) in self.0.iter().enumerate() {
            out[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
        }
    }

    #[inline(always)]
    fn from_p2(w: &[u32]) -> Self {
        Kb4([w[0], w[1], w[2], w[3]])
    }

    #[inline(always)]
    fn from_sha(h: &[u8; 32]) -> Self {
        let mut c = [0u32; 4];
        for (k, v) in c.iter_mut().enumerate() {
            let mut b = [0u8; 8];
            b.copy_from_slice(&h[8 * k..8 * k + 8]);
            *v = (u64::from_le_bytes(b) % Q64) as u32;
        }
        Kb4(c)
    }

    /// Four sums of products in 128 bits, one per coefficient, reduced once at the end: a product is
    /// below 2^62, so 2^66 of them fit.
    fn inner_product(v: &[u32], e: &[Kb4]) -> Kb4 {
        assert_eq!(v.len(), e.len());
        let mut s = [0u128; 4];
        for (x, y) in v.iter().zip(e) {
            assert!(*x < Q, "not an element of KoalaBear");
            let x = *x as u64;
            s[0] += (x * y.0[0] as u64) as u128;
            s[1] += (x * y.0[1] as u64) as u128;
            s[2] += (x * y.0[2] as u64) as u128;
            s[3] += (x * y.0[3] as u64) as u128;
        }
        Kb4(s.map(|t| (t % Q as u128) as u32))
    }

    fn inner_product_slow(v: &[u32], e: &[Kb4]) -> Kb4 {
        v.iter().zip(e).fold(Kb4::ZERO, |acc, (x, y)| {
            acc.add(Kb4(y.0.map(|c| kb_mul(c, *x))))
        })
    }

    fn random(rng: &mut SplitMix64) -> Self {
        Kb4([0; 4].map(|_: u32| rng.below(Q64) as u32))
    }

    fn random_base(rng: &mut SplitMix64) -> u32 {
        rng.below(Q64) as u32
    }
}

// -------------------------------------------------------------------------------------------------
// Goldilocks and its extension of degree 2
// -------------------------------------------------------------------------------------------------

/// Goldilocks' modulus, 2^64 - 2^32 + 1.
pub const G: u64 = 0xFFFF_FFFF_0000_0001;
/// 2^64 modulo g.
const EPS: u64 = 0xFFFF_FFFF;
/// 1/3 modulo g.
const INV3_GL: u64 = 0xAAAA_AAAA_0000_0001;
/// 2^128 modulo g, which is g - 2^32.
const GL_2_128: u64 = G - (1 << 32);
/// The extension is by x^2 = W.
pub const GL_W: u64 = 7;

/// An element of Goldilocks, below g.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Gl(pub u64);

#[inline(always)]
fn gl_add(a: u64, b: u64) -> u64 {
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
fn gl_sub(a: u64, b: u64) -> u64 {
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
fn gl_mul(a: u64, b: u64) -> u64 {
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

impl Field for Gl {
    const ZERO: Self = Gl(0);
    const ONE: Self = Gl(1);
    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        Gl(gl_add(self.0, rhs.0))
    }
    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        Gl(gl_sub(self.0, rhs.0))
    }
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        Gl(gl_mul(self.0, rhs.0))
    }
    #[inline(always)]
    fn half(self) -> Self {
        Gl(gl_half(self.0))
    }
    #[inline(always)]
    fn third(self) -> Self {
        Gl(gl_mul(self.0, INV3_GL))
    }
    #[inline(always)]
    fn small(n: u32) -> Self {
        Gl(n as u64)
    }
}

/// An element of Goldilocks' extension of degree 2: `c[0] + c[1] x`, x^2 = 7.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Gl2(pub [u64; 2]);

impl Field for Gl2 {
    const ZERO: Self = Gl2([0; 2]);
    const ONE: Self = Gl2([1, 0]);

    #[inline(always)]
    fn add(self, rhs: Self) -> Self {
        Gl2([gl_add(self.0[0], rhs.0[0]), gl_add(self.0[1], rhs.0[1])])
    }

    #[inline(always)]
    fn sub(self, rhs: Self) -> Self {
        Gl2([gl_sub(self.0[0], rhs.0[0]), gl_sub(self.0[1], rhs.0[1])])
    }

    /// Four products, four reductions. The constant term adds 7 times a reduced product to an
    /// unreduced one: below (g - 1)^2 + 7 * 2^64 < 2^128 (tested).
    #[inline(always)]
    fn mul(self, rhs: Self) -> Self {
        let [a0, a1] = self.0;
        let [b0, b1] = rhs.0;
        let r11 = gl_mul(a1, b1);
        let c0 = reduce_gl(a0 as u128 * b0 as u128 + GL_W as u128 * r11 as u128);
        let c1 = gl_add(gl_mul(a0, b1), gl_mul(a1, b0));
        Gl2([c0, c1])
    }

    #[inline(always)]
    fn half(self) -> Self {
        Gl2(self.0.map(gl_half))
    }

    #[inline(always)]
    fn third(self) -> Self {
        Gl2(self.0.map(|v| gl_mul(v, INV3_GL)))
    }

    #[inline(always)]
    fn small(n: u32) -> Self {
        Gl2([n as u64, 0])
    }
}

impl Ext for Gl2 {
    type Word = u64;
    const WORDS: usize = 2;
    type BaseWord = u64;
    const LIMBS: usize = 6;
    const BYTES: usize = 16;
    const NAME: &'static str = "gl2";

    #[inline(always)]
    fn from_words(w: &[u64]) -> Self {
        assert!(w[0] < G && w[1] < G, "not an element of Goldilocks");
        Gl2([w[0], w[1]])
    }

    fn to_words(self, out: &mut [u64]) {
        out[..2].copy_from_slice(&self.0);
    }

    #[inline(always)]
    fn limbs(self, out: &mut [u32]) {
        for (k, v) in self.0.iter().enumerate() {
            out[3 * k] = (v & 0x3FFF_FFFF) as u32;
            out[3 * k + 1] = ((v >> 30) & 0x3FFF_FFFF) as u32;
            out[3 * k + 2] = (v >> 60) as u32;
        }
    }

    #[inline(always)]
    fn to_bytes(self, out: &mut [u8]) {
        out[..8].copy_from_slice(&self.0[0].to_le_bytes());
        out[8..16].copy_from_slice(&self.0[1].to_le_bytes());
    }

    #[inline(always)]
    fn from_p2(w: &[u32]) -> Self {
        // Two elements below q < 2^31 make a value below 2^63 < g.
        Gl2([
            ((w[0] as u64) << 32) | w[1] as u64,
            ((w[2] as u64) << 32) | w[3] as u64,
        ])
    }

    #[inline(always)]
    fn from_sha(h: &[u8; 32]) -> Self {
        let mut c = [0u64; 2];
        for (k, v) in c.iter_mut().enumerate() {
            let mut b = [0u8; 8];
            b.copy_from_slice(&h[8 * k..8 * k + 8]);
            let w = u64::from_le_bytes(b);
            *v = if w >= G { w - G } else { w };
        }
        Gl2(c)
    }

    /// Two sums of 128-bit products, each kept in 192 bits (a `u128` and a count of its carries)
    /// and reduced once at the end, with 2^128 = g - 2^32 modulo g.
    fn inner_product(v: &[u64], e: &[Gl2]) -> Gl2 {
        assert_eq!(v.len(), e.len());
        let mut lo = [0u128; 2];
        let mut hi = [0u64; 2];
        for (x, y) in v.iter().zip(e) {
            assert!(*x < G, "not an element of Goldilocks");
            for k in 0..2 {
                let (s, carry) = lo[k].overflowing_add(*x as u128 * y.0[k] as u128);
                lo[k] = s;
                hi[k] += carry as u64;
            }
        }
        let fold = |k: usize| gl_add(reduce_gl(lo[k]), gl_mul(hi[k] % G, GL_2_128));
        Gl2([fold(0), fold(1)])
    }

    fn inner_product_slow(v: &[u64], e: &[Gl2]) -> Gl2 {
        v.iter().zip(e).fold(Gl2::ZERO, |acc, (x, y)| {
            acc.add(Gl2(y.0.map(|c| gl_mul(c, *x))))
        })
    }

    fn random(rng: &mut SplitMix64) -> Self {
        Gl2([rng.below(G), rng.below(G)])
    }

    fn random_base(rng: &mut SplitMix64) -> u64 {
        rng.below(G)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;
    use std::vec::Vec;

    fn edge(m: u64, rng: &mut SplitMix64) -> Vec<u64> {
        let mut v = std::vec![0, 1, 2, 3, m - 1, m - 2, m / 2, m / 2 + 1, m / 3];
        v.extend((0..200).map(|_| rng.below(m)));
        v
    }

    #[test]
    fn bounds_of_the_lazy_sums() {
        let q = Q as u128;
        assert!(4 * q * q < 1u128 << 64);
        assert!(3 * q * q + 3 * q < 1u128 << 64);
        let g = G as u128;
        assert!((g - 1) * (g - 1) + 7 * (1u128 << 64) < u128::MAX);
        assert!(32 * ((P61 as u128 - 1) * (P61 as u128 - 1)) < u128::MAX);
        assert_eq!(GL_2_128 as u128, (1u128 << 64) % g * ((1u128 << 64) % g) % g);
    }

    #[test]
    fn m61_against_remainders() {
        let p = P61 as u128;
        let mut rng = SplitMix64(61);
        let xs = edge(P61, &mut rng);
        for &a in &xs {
            for &b in xs.iter().step_by(7) {
                let (fa, fb) = (M61(a), M61(b));
                assert_eq!(fa.add(fb).0 as u128, (a as u128 + b as u128) % p);
                assert_eq!(fa.sub(fb).0 as u128, (a as u128 + p - b as u128) % p);
                assert_eq!(fa.mul(fb).0 as u128, (a as u128 * b as u128) % p);
            }
            assert_eq!(M61(a).half().add(M61(a).half()), M61(a));
            assert_eq!(M61(a).third().triple(), M61(a));
        }
        for x in [0u128, 1, p, p + 1, u128::MAX, 1 << 122, (1 << 122) - 1, 12345 << 100] {
            assert_eq!(reduce61(x) as u128, x % p);
        }
    }

    #[test]
    fn koalabear_against_remainders() {
        let q = Q as u64;
        let mut rng = SplitMix64(31);
        let xs = edge(q, &mut rng);
        for &a in &xs {
            for &b in xs.iter().step_by(7) {
                let (fa, fb) = (Kb(a as u32), Kb(b as u32));
                assert_eq!(fa.add(fb).0 as u64, (a + b) % q);
                assert_eq!(fa.sub(fb).0 as u64, (a + q - b) % q);
                assert_eq!(fa.mul(fb).0 as u64, a * b % q);
            }
            assert_eq!(Kb(a as u32).half().double(), Kb(a as u32));
            assert_eq!(Kb(a as u32).third().triple(), Kb(a as u32));
        }
    }

    #[test]
    fn goldilocks_against_remainders() {
        let g = G as u128;
        let mut rng = SplitMix64(64);
        let xs = edge(G, &mut rng);
        for &a in &xs {
            for &b in xs.iter().step_by(7) {
                let (fa, fb) = (Gl(a), Gl(b));
                assert_eq!(fa.add(fb).0 as u128, (a as u128 + b as u128) % g);
                assert_eq!(fa.sub(fb).0 as u128, (a as u128 + g - b as u128) % g);
                assert_eq!(fa.mul(fb).0 as u128, (a as u128 * b as u128) % g);
            }
            assert_eq!(Gl(a).half().double(), Gl(a));
            assert_eq!(Gl(a).third().triple(), Gl(a));
        }
        for x in [0u128, 1, g, g - 1, g + 1, u128::MAX, 1 << 96, (1 << 96) - 1, 1 << 127] {
            assert_eq!(reduce_gl(x) as u128, x % g);
        }
    }

    /// The product of two polynomials of degree below `n`, reduced by x^n = w, one remainder at a
    /// time: the reference for both extensions.
    fn ext_mul_slow(a: &[u64], b: &[u64], w: u64, m: u64) -> Vec<u64> {
        let n = a.len();
        let m = m as u128;
        let mut c = std::vec![0u128; n];
        for i in 0..n {
            for j in 0..n {
                let mut t = a[i] as u128 * b[j] as u128 % m;
                if i + j >= n {
                    t = t * w as u128 % m;
                }
                c[(i + j) % n] = (c[(i + j) % n] + t) % m;
            }
        }
        c.into_iter().map(|v| v as u64).collect()
    }

    #[test]
    fn extensions_against_the_schoolbook() {
        let mut rng = SplitMix64(4);
        for t in 0..2000 {
            let (a, b) = if t == 0 {
                (Kb4([Q - 1; 4]), Kb4([Q - 1; 4]))
            } else {
                (Kb4::random(&mut rng), Kb4::random(&mut rng))
            };
            let want = ext_mul_slow(&a.0.map(|v| v as u64), &b.0.map(|v| v as u64), KB_W, Q as u64);
            assert_eq!(a.mul(b).0.map(|v| v as u64).to_vec(), want);
            assert_eq!(a.half().double(), a);
            assert_eq!(a.third().triple(), a);
            assert_eq!(a.sub(b).add(b), a);

            let (a, b) = if t == 0 {
                (Gl2([G - 1; 2]), Gl2([G - 1; 2]))
            } else {
                (Gl2::random(&mut rng), Gl2::random(&mut rng))
            };
            let want = ext_mul_slow(&a.0, &b.0, GL_W, G);
            assert_eq!(a.mul(b).0.to_vec(), want);
            assert_eq!(a.half().double(), a);
            assert_eq!(a.third().triple(), a);
            assert_eq!(a.sub(b).add(b), a);
        }
    }

    fn inner_products<F: Ext>(seed: u64) {
        let mut rng = SplitMix64(seed);
        for n in [0usize, 1, 31, 32, 33, 1000] {
            let v: Vec<F::BaseWord> = (0..n).map(|_| F::random_base(&mut rng)).collect();
            let e: Vec<F> = (0..n).map(|_| F::random(&mut rng)).collect();
            assert_eq!(F::inner_product(&v, &e), F::inner_product_slow(&v, &e), "{} {n}", F::NAME);
        }
    }

    #[test]
    fn inner_products_against_one_product_at_a_time() {
        inner_products::<M61>(1);
        inner_products::<Kb4>(2);
        inner_products::<Gl2>(3);
        // Largest values: the lazy sums at their bounds.
        let n = 5000;
        let e = std::vec![Kb4([Q - 1; 4]); n];
        let v = std::vec![Q - 1; n];
        assert_eq!(Kb4::inner_product(&v, &e), Kb4::inner_product_slow(&v, &e));
        let e = std::vec![Gl2([G - 1; 2]); n];
        let v = std::vec![G - 1; n];
        assert_eq!(Gl2::inner_product(&v, &e), Gl2::inner_product_slow(&v, &e));
        let e = std::vec![M61(P61 - 1); n];
        let v = std::vec![P61 - 1; n];
        assert_eq!(M61::inner_product(&v, &e), M61::inner_product_slow(&v, &e));
    }

    #[test]
    fn words_limbs_and_bytes_round_trip() {
        let mut rng = SplitMix64(9);
        for _ in 0..100 {
            let a = Kb4::random(&mut rng);
            let mut w = [0u32; 4];
            a.to_words(&mut w);
            assert_eq!(Kb4::from_words(&w), a);
            let mut l = [0u32; 8];
            a.limbs(&mut l);
            assert!(l[..Kb4::LIMBS].iter().all(|v| *v < Q));

            let b = Gl2::random(&mut rng);
            let mut w = [0u64; 2];
            b.to_words(&mut w);
            assert_eq!(Gl2::from_words(&w), b);
            b.limbs(&mut l);
            assert!(l[..Gl2::LIMBS].iter().all(|v| *v < 1 << 30));
            for k in 0..2 {
                let back = l[3 * k] as u64 | (l[3 * k + 1] as u64) << 30 | (l[3 * k + 2] as u64) << 60;
                assert_eq!(back, b.0[k]);
            }

            let c = M61::random(&mut rng);
            c.limbs(&mut l);
            assert!(l[..M61::LIMBS].iter().all(|v| *v < 1 << 30));
            assert_eq!(l[0] as u64 | (l[1] as u64) << 30 | (l[2] as u64) << 60, c.0);
        }
    }

    #[test]
    #[should_panic(expected = "not an element of KoalaBear")]
    fn a_value_out_of_range_is_refused() {
        Kb4::from_words(&[0, Q, 0, 0]);
    }
}
