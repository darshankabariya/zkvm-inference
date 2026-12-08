//! One block of the integer GPT-2 (`SPEC-0003`, sections 4.3 to 4.8) as build B proves it
//! (docs/07-stage4-build-b.md, sections 3 and 12): milestone M17. Every side is padded to a power of two,
//! with zero weights in the padding; boxes come with the whole model (M18).
//!
//! Indices: a position `t` (the high variables), and within it the entry `j` of a row of `d` (padded to
//! 2^`d_log`, `j = h 2^dh_log + c` for head `h` and entry `c` of the head, which needs a head's size to
//! be a power of two), or the hidden unit `i` of the MLP (padded to 2^`f_log`). The scores of attention
//! are indexed `(j, r, h)`: the position looked at `j` (lowest), the position looking `r`, the head `h`.
//!
//! | Domain | Indices | Cells an index | What it shows |
//! |---|---|---|---|
//! | `x` | `(j, t)` | 4 | the block's input, within the residual's bound, zero in the padding |
//! | `ln1 rows`, `ln2 rows` | `t` | 81 | LayerNorm's mean, variance, scale, square root and reciprocal; the row's shift of Quantise; the shift of the product after it |
//! | `ln1`, `ln2` | `(j, t)` | 20 | LayerNorm's two roundings and Quantise |
//! | `q`, `k`, `v` | `(j, t)` | 7 | product 1's rounding, bias and clamp |
//! | `heads` | `h` | 14 | each head's shift of the scores |
//! | `scores` | `(j, r, h)` | 17 | product 2's rounding, the distance from the row's largest, `EXP`, the weight and its remainder, under the causal mask |
//! | `score rows` | `(r, h)` | 12 | the reciprocal of the sum of `e` (the row's largest is a segment of its own) |
//! | `mix` | `(j, t)` | 9 | Quantise of product 3 |
//! | `mix rows`, `mlp rows` | `t` | 33 | the row's shift of Quantise; the shift of the product after it |
//! | `r1`, `r2` | `(j, t)` | 10 | products 4 and 6: rounding, bias, the addition to the residual and its clamp |
//! | `mlp` | `(i, t)` | 21 | product 5's rounding, bias and clamp, GELU, Quantise |
//! | `exceptions` | `e` | 4 | each exception's four cells |
//!
//! Each domain's columns, and the inputs its relations read after them, are named in the module of its
//! kind below ([`x`], [`lnrow`], [`ln`], [`qkv`], [`head`], [`scores`], [`srow`], [`mix`], [`qrow`],
//! [`resid`], [`mlp`], [`exc`]); the builder ([`block`]), the relations ([`Kind`]) and the prover's witness
//! use those names only.
use alloc::vec;
use alloc::vec::Vec;
use tensor_verify::field::Gl2;
use tensor_verify::layout::{ceil_log2, RANGE_LOG};

use crate::circuit::*;
use crate::small::{self, shift_tuple, KIND_POW4, SMALL_LOG};
use crate::terms::*;

/// The commitment's identifier: its parameters and the layout of `R`, which [`block`] fixes from the sizes
/// the transcript takes after it ([`Dims::params`]).
pub const ID: &[u8] = b"zkvm-inference build-b m17-block v1: Goldilocks, rate 1/2, columns of at most 2^24, \
rows SHA-256, tree and transcript SP1 6.10.0 Poseidon2; R: one block's arrays, GELU and EXP, every side padded, in the order of block::block";

// SPEC-0003's constants (section 3), as crates/model has them; the tests of tensor-full-prove hold them
// to it.
pub const RES_MAX: u64 = (1 << 24) - 1;
pub const V_MAX: u64 = (1 << 14) - 1;
pub const GELU_IN_MAX: u64 = 1 << 24;
pub const LN_GAIN_SHIFT: u32 = 8;
pub const NRM_FRAC: u32 = 14;
pub const P_BITS: u32 = 16;
pub const ACT_BITS_MAX: u32 = 14;
pub const QK_BITS_MAX: u32 = 12;
/// The largest shift of Quantise that this design takes: `SPEC-0003` caps the shift at 30, and no row of a
/// valid file of GPT-2 124M needs more than 29 (docs/07-stage4-build-b.md, section 12), so the cap never
/// acts and the clamp of Quantise acts only at exactly `2^bits` (section 3).
pub const S_MAX: u64 = 29;
/// The largest number of positions: the sum of a row of `e` is then at most 2^40 (`srow`).
pub const MAX_LOG_T: u32 = 10;

/// `SPEC-0003`'s bits of an activation entering a product with `n` inputs (crates/model, `act_bits`).
pub const fn act_bits(n: usize) -> u32 {
    let mut b = ACT_BITS_MAX;
    while b > 1 && (n as i64) * 128 * ((1i64 << b) - 1) > i32::MAX as i64 {
        b -= 1;
    }
    b
}

/// `SPEC-0003`'s bits of a query or key entry for heads of `dh` (crates/model, `qk_bits`).
pub const fn qk_bits(dh: usize) -> u32 {
    let mut b = QK_BITS_MAX;
    while b > 1 && (dh as i64) * ((1i64 << b) - 1) * ((1i64 << b) - 1) > i32::MAX as i64 {
        b -= 1;
    }
    b
}

/// The sizes of a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dims {
    /// `n_embd`, `n_head` (a head of 2^`dh_log`), `d_mlp`, the entries of `EXP`, log2 of those of `GELU`.
    pub d: usize,
    pub heads: usize,
    pub dh_log: u32,
    pub f: usize,
    pub n_exp: usize,
    pub gelu_log: u32,
    /// 2^`log_t` positions, 2^`log_e` exceptions.
    pub log_t: u32,
    pub log_e: u32,
}

impl Dims {
    /// GPT-2 124M's block.
    pub const fn gpt2(log_t: u32, log_e: u32) -> Dims {
        Dims { d: 768, heads: 12, dh_log: 6, f: 3072, n_exp: 22528, gelu_log: 14, log_t, log_e }
    }
    pub fn h_log(&self) -> u32 {
        ceil_log2(self.heads)
    }
    pub fn d_log(&self) -> u32 {
        self.h_log() + self.dh_log
    }
    pub fn f_log(&self) -> u32 {
        ceil_log2(self.f)
    }
    pub fn exp_log(&self) -> u32 {
        ceil_log2(self.n_exp)
    }
    pub fn bits_d(&self) -> u32 {
        act_bits(self.d)
    }
    pub fn bits_f(&self) -> u32 {
        act_bits(self.f)
    }
    pub fn qk_max(&self) -> u64 {
        (1 << qk_bits(1 << self.dh_log)) - 1
    }
    pub fn half_gelu(&self) -> u64 {
        1 << (self.gelu_log - 1)
    }
    pub fn amax_d(&self) -> u64 {
        (1 << self.bits_d()) - 1
    }
    pub fn amax_f(&self) -> u64 {
        (1 << self.bits_f()) - 1
    }
    /// The sizes the transcript takes after the identifier.
    pub fn params(&self) -> [u64; 8] {
        [
            self.d as u64,
            self.heads as u64,
            self.dh_log as u64,
            self.f as u64,
            self.n_exp as u64,
            self.gelu_log as u64,
            self.log_t as u64,
            self.log_e as u64,
        ]
    }
    pub fn check(&self) {
        assert!(self.heads >= 1 && self.d == self.heads << self.dh_log, "n_embd is n_head heads of 2^dh_log");
        assert!(self.f >= 1 && self.n_exp >= 1 && self.gelu_log >= 1 && self.gelu_log <= 16, "the sizes of a block");
        assert!(self.log_t <= MAX_LOG_T, "at most 2^{MAX_LOG_T} positions");
        assert!(self.exp_log() <= 16 && self.f_log() + self.log_t <= 30, "the tables and the domains of a block");
    }
}

/// The values of a shift's row ([`small::shift_row`]).
pub const ROW: usize = 13;

/// Columns of the Quantise rows (`mix rows`, `mlp rows`), which a LayerNorm row also begins with.
pub mod qrow {
    /// Quantise's shift `s` and its row's 13 values.
    pub const S: usize = 0;
    pub const G: usize = 1;
    /// `29 - s`, below 2^5.
    pub const LIM: usize = 14;
    /// The sign of the marked value, and the lower bound `sg v - 2^bits half` in three cells.
    pub const SG: usize = 15;
    pub const LB: usize = 16;
    /// The next product's shift `K - s` and its row's 13 values.
    pub const SN: usize = 19;
    pub const GN: usize = 20;
    pub const COLS: usize = 33;
    /// Inputs after the columns: the sums over the row of the marks and of the marked values, and `K`.
    pub const SMARK: usize = 33;
    pub const SMV: usize = 34;
    pub const K: usize = 35;
    pub const INPUTS: usize = 36;
    pub const LB_W: [u32; 3] = [16, 16, 12];
}

/// Columns of the LayerNorm rows: the Quantise row's 33, then LayerNorm's.
pub mod lnrow {
    /// LayerNorm's shift `48 - h` and its row's 13 values.
    pub const SL: usize = 33;
    pub const GL: usize = 34;
    /// The mean, the remainder of its division, and the mean + 2^24 in two cells.
    pub const MEAN: usize = 47;
    pub const REM1: usize = 48;
    pub const MC: usize = 49;
    /// The quotient of the sum of squares by `n`, in four cells, and the remainder.
    pub const Q2: usize = 51;
    pub const REM2: usize = 55;
    /// The scale `h`, `4^h`, and the bounds `2^(60 - 2h)` and `2^(62 - 2h)` of the variance.
    pub const H: usize = 56;
    pub const P4: usize = 57;
    pub const LO: usize = 58;
    pub const HI: usize = 59;
    /// The variance less its lower bound, and its upper bound less 1 less the variance: four cells each.
    pub const B1: usize = 60;
    pub const B2: usize = 64;
    /// The root `s` less 2^30; `var 4^h - s^2`; `2s` less that: two cells each.
    pub const SC: usize = 68;
    pub const D1: usize = 70;
    pub const D2: usize = 72;
    /// The reciprocal `inv`, `inv - 1` in two cells, `2^62 - inv s` and `s - 1` less that in two cells each.
    pub const INV: usize = 74;
    pub const IC: usize = 75;
    pub const R3: usize = 77;
    pub const R3B: usize = 79;
    pub const COLS: usize = 81;
    /// Inputs after the columns: the row's sums of the residual's two cells, of the squared deviations, of
    /// the marks and of the marked values; `ln_eps`; `K`.
    pub const SX0: usize = 81;
    pub const SX1: usize = 82;
    pub const SDSQ: usize = 83;
    pub const SMARK: usize = 84;
    pub const SMV: usize = 85;
    pub const EPS: usize = 86;
    pub const K: usize = 87;
    pub const INPUTS: usize = 88;
    pub const MC_W: [u32; 2] = [16, 9];
    pub const Q2_W: [u32; 4] = [16, 16, 16, 3];
    pub const B_W: [u32; 4] = [16, 16, 16, 14];
    pub const SC_W: [u32; 2] = [16, 14];
    pub const D_W: [u32; 2] = [16, 16];
    pub const R3_W: [u32; 2] = [16, 15];
}

/// Columns of the LayerNorm elements.
pub mod ln {
    /// The squared deviation (zero in the padding).
    pub const DSQ: usize = 0;
    /// The roundings of the normalisation, of the gain and of Quantise: five cells each.
    pub const U1: usize = 1;
    pub const U2: usize = 6;
    pub const UQ: usize = 11;
    /// The activation + its bound, the clamp's flag, the mark and the marked value.
    pub const CELL: usize = 16;
    pub const F: usize = 17;
    pub const MARK: usize = 18;
    pub const MV: usize = 19;
    pub const COLS: usize = 20;
    /// Inputs: the residual's two cells, the row's mean and reciprocal, the row's two shifts' values, the
    /// gain and the bias, and `[j < n_embd]`.
    pub const X0: usize = 20;
    pub const X1: usize = 21;
    pub const MEAN: usize = 22;
    pub const INV: usize = 23;
    pub const GL: usize = 24;
    pub const GQ: usize = 37;
    pub const GAIN: usize = 50;
    pub const BIAS: usize = 51;
    pub const SEL: usize = 52;
    pub const INPUTS: usize = 53;
}

/// Columns of the queries, keys and values.
pub mod qkv {
    pub const U: usize = 0;
    /// The value + its bound, and the clamp's flag.
    pub const CELL: usize = 5;
    pub const F: usize = 6;
    pub const COLS: usize = 7;
    /// Inputs: the product, the multiplier and the bias, the shift's values.
    pub const Y: usize = 7;
    pub const M: usize = 8;
    pub const B: usize = 9;
    pub const GN: usize = 10;
    pub const INPUTS: usize = 23;
}

/// Columns of the heads: each head's shift of the scores and its row's values.
pub mod head {
    pub const S: usize = 0;
    pub const G: usize = 1;
    pub const COLS: usize = 14;
    /// Input: `score_k` of the head.
    pub const K: usize = 14;
    pub const INPUTS: usize = 15;
}

/// Columns of the scores.
pub mod scores {
    pub const U: usize = 0;
    /// Whether the distance from the row's largest is beyond `EXP`, and the distance less that in four cells.
    pub const O: usize = 5;
    pub const DC: usize = 6;
    /// `EXP` of the distance, the mark of the row's largest, the weight `p0 + 2^16 p1`, and the remainder of
    /// `e inv / 2^46` in three cells.
    pub const E: usize = 10;
    pub const MARK: usize = 11;
    pub const P0: usize = 12;
    pub const P1: usize = 13;
    pub const REM: usize = 14;
    pub const COLS: usize = 17;
    /// Inputs: the product, `score_m` of the head, the head's shift's values, the row's largest and
    /// reciprocal, and `[j <= r]`.
    pub const Y: usize = 17;
    pub const M: usize = 18;
    pub const G: usize = 19;
    pub const ZMAX: usize = 32;
    pub const INV: usize = 33;
    pub const MASK: usize = 34;
    pub const INPUTS: usize = 35;
    pub const DC_W: [u32; 4] = [16, 16, 16, 14];
    pub const REM_W: [u32; 3] = [16, 16, 14];
}

/// Columns of the rows of scores.
pub mod srow {
    /// The reciprocal `inv` of the row's sum of `e`, `inv - 1` in two cells, `(inv >> 16) total` in three, the
    /// remainder `2^62 - inv total` in three, and `total - 1` less it in three.
    pub const INV: usize = 0;
    pub const IC: usize = 1;
    pub const P1: usize = 3;
    pub const R4: usize = 6;
    pub const R4B: usize = 9;
    pub const COLS: usize = 12;
    /// Inputs: the row's sums of `e` and of the marks.
    pub const TOTAL: usize = 12;
    pub const SMARK: usize = 13;
    pub const INPUTS: usize = 14;
    pub const IC_W: [u32; 2] = [16, 16];
    pub const P1_W: [u32; 3] = [16, 16, 15];
    pub const R4_W: [u32; 3] = [16, 16, 16];
}

/// Columns of Quantise of the attention's output.
pub mod mix {
    pub const UQ: usize = 0;
    pub const CELL: usize = 5;
    pub const F: usize = 6;
    pub const MARK: usize = 7;
    pub const MV: usize = 8;
    pub const COLS: usize = 9;
    /// Inputs: the product, the row's shift's values.
    pub const Y: usize = 9;
    pub const GQ: usize = 10;
    pub const INPUTS: usize = 23;
}

/// Columns of the additions to the residual.
pub mod resid {
    pub const U: usize = 0;
    /// The new residual + its bound (two cells, which the next LayerNorm reads), its bound less it (two
    /// cells), and the clamp's flag.
    pub const E0: usize = 5;
    pub const E1: usize = 6;
    pub const D0: usize = 7;
    pub const D1: usize = 8;
    pub const F: usize = 9;
    pub const COLS: usize = 10;
    /// Inputs: the product, the multiplier and the bias, the shift's values, the residual's two cells.
    pub const Y: usize = 10;
    pub const M: usize = 11;
    pub const B: usize = 12;
    pub const GN: usize = 13;
    pub const X0: usize = 26;
    pub const X1: usize = 27;
    pub const INPUTS: usize = 28;
}

/// Columns of the MLP's hidden units.
pub mod mlp {
    pub const U: usize = 0;
    /// GELU's input + 2^24 and 2^24 less it (two cells each), the clamp's flag, GELU's branch and the
    /// table's value.
    pub const GC: usize = 5;
    pub const GF: usize = 9;
    pub const BR: usize = 10;
    pub const GV: usize = 11;
    pub const UQ: usize = 12;
    pub const CELL: usize = 17;
    pub const F: usize = 18;
    pub const MARK: usize = 19;
    pub const MV: usize = 20;
    pub const COLS: usize = 21;
    /// Inputs: the product, the multiplier and the bias, the two shifts' values, `[i < d_mlp]`.
    pub const Y: usize = 21;
    pub const M: usize = 22;
    pub const B: usize = 23;
    pub const GN: usize = 24;
    pub const GQ: usize = 37;
    pub const SEL: usize = 50;
    pub const INPUTS: usize = 51;
}

/// Columns of the block's input.
pub mod x {
    /// The input + its bound and its bound less it, two cells each.
    pub const E0: usize = 0;
    pub const E1: usize = 1;
    pub const D0: usize = 2;
    pub const D1: usize = 3;
    pub const COLS: usize = 4;
    /// Input: `[j < n_embd]`.
    pub const SEL: usize = 4;
    pub const INPUTS: usize = 5;
}

/// Columns of the table of exceptions: an exception's four cells.
pub mod exc {
    pub const E: usize = 0;
    pub const COLS: usize = 4;
    pub const W: [u32; 4] = [16, 16, 16, 15];
}

/// The cells of a value of the residual + its bound.
pub const RES_W: [u32; 2] = [16, 9];

/// Which relations a domain has, with the constants they need.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    X,
    /// `n` entries of a row, summed over `pad` = 2^d_log of them.
    LnRow { n: u64, pad: u64, bits: u32 },
    Ln { bits: u32 },
    Qkv { bound: u64 },
    Head,
    Scores { n_exp: u64 },
    SRow,
    Mix { bits: u32 },
    QRow { bits: u32 },
    Resid,
    Mlp { bits: u32, half_gelu: u64 },
    Exc,
}

#[inline(always)]
fn row13(v: &[Gl2], at: usize) -> Row {
    core::array::from_fn(|k| v[at + k])
}

/// A shift's row, looked up in the small table.
#[inline(always)]
fn shift(t: &mut Terms, s: Gl2, g: &Row) {
    t.look(Table::Small, Gl2::ONE.neg(), &shift_tuple(s, g));
}

/// The row of a fixed shift.
pub fn fixed_row(s: u32) -> Row {
    let r = small::shift_row(s);
    core::array::from_fn(|k| c(r[k]))
}

/// A cell from 0 to `m`: looked up from both sides.
#[inline(always)]
pub fn within(t: &mut Terms, cell: Gl2, m: u64) {
    let w = bitlen(m).max(1);
    t.range_c(w, cell);
    t.range_c(w, c(m).sub(cell));
}

/// The Quantise row's relations: (s, its values) a row of shifts; `s <= 29`; one marked element, whose
/// value `v` has `sg v >= 2^bits half` with the sign `sg`; the next shift `K - s` and its values a row.
#[inline(always)]
fn quantise_row(t: &mut Terms, v: &[Gl2], bits: u32, smark: Gl2, smv: Gl2, k: Gl2) {
    let s = v[qrow::S];
    let g = row13(v, qrow::G);
    shift(t, s, &g);
    t.rel(v[qrow::LIM].add(s).sub(c(S_MAX)));
    t.range_c(5, v[qrow::LIM]);
    t.rel(smark.sub(Gl2::ONE));
    let sg = v[qrow::SG];
    t.rel(sg.mul(sg).sub(Gl2::ONE));
    let lb = &v[qrow::LB..qrow::LB + 3];
    nonneg(t, sg.mul(smv).sub(c(1 << bits).mul(g[row::HALF])), lb, &qrow::LB_W);
    let sn = v[qrow::SN];
    t.rel(sn.sub(k).add(s));
    shift(t, sn, &row13(v, qrow::GN));
}

impl Relations for Kind {
    fn terms(&self, v: &[Gl2], t: &mut Terms) {
        match *self {
            Kind::X => {
                use x::*;
                let e = v[E0].add(c(1 << 16).mul(v[E1]));
                let d = v[D0].add(c(1 << 16).mul(v[D1]));
                t.rel(e.add(d).sub(c(2 * RES_MAX)));
                t.rel(Gl2::ONE.sub(v[SEL]).mul(e.sub(c(RES_MAX))));
                ranged(t, &v[E0..E1 + 1], &RES_W);
                ranged(t, &v[D0..D1 + 1], &RES_W);
            }
            Kind::LnRow { n, pad, bits } => {
                use lnrow::*;
                quantise_row(t, v, bits, v[SMARK], v[SMV], v[K]);
                // The mean: n mean + rem1 = sum + n/2, rem1 from 0 to n - 1, the mean within 2^24.
                let sum = v[SX0].add(c(1 << 16).mul(v[SX1])).sub(c(pad * RES_MAX));
                let mean = v[MEAN];
                t.rel(c(n).mul(mean).add(v[REM1]).sub(sum).sub(c(n / 2)));
                within(t, v[REM1], n - 1);
                nonneg(t, mean.add(c(1 << 24)), &v[MC..MC + 2], &MC_W);
                // The variance: the sum of squares = n q2 + rem2; var = q2 + eps.
                let q2 = combine(&v[Q2..Q2 + 4]);
                ranged(t, &v[Q2..Q2 + 4], &Q2_W);
                t.rel(v[SDSQ].sub(c(n).mul(q2)).sub(v[REM2]));
                within(t, v[REM2], n - 1);
                let var = q2.add(v[EPS]);
                // The scale: (h, 4^h, 2^(60 - 2h), 2^(62 - 2h)) is a row of the small table and the variance
                // is within those bounds, so that var 4^h is from 2^60 to below 2^62.
                let (h, p4, lo, hi) = (v[H], v[P4], v[LO], v[HI]);
                t.look(Table::Small, Gl2::ONE.neg(), &[c(KIND_POW4), h, p4, lo, hi]);
                nonneg(t, var.sub(lo), &v[B1..B1 + 4], &B_W);
                nonneg(t, hi.sub(Gl2::ONE).sub(var), &v[B2..B2 + 4], &B_W);
                let vh = var.mul(p4);
                // s = isqrt(var 4^h): s from 2^30, and var 4^h - s^2 from 0 to 2s.
                let s = c(1 << 30).add(combine(&v[SC..SC + 2]));
                ranged(t, &v[SC..SC + 2], &SC_W);
                let dd = vh.sub(s.mul(s));
                nonneg(t, dd, &v[D1..D1 + 2], &D_W);
                nonneg(t, s.double().sub(dd), &v[D2..D2 + 2], &D_W);
                // inv = floor(2^62 / s): 2^62 - inv s from 0 to s - 1.
                let inv = v[INV];
                nonneg(t, inv.sub(Gl2::ONE), &v[IC..IC + 2], &D_W);
                let rr = c(1 << 62).sub(inv.mul(s));
                nonneg(t, rr, &v[R3..R3 + 2], &R3_W);
                nonneg(t, s.sub(Gl2::ONE).sub(rr), &v[R3B..R3B + 2], &R3_W);
                // The shift of the normalised value: 62 - 14 - h.
                t.rel(v[SL].add(h).sub(c((62 - NRM_FRAC) as u64)));
                shift(t, v[SL], &row13(v, GL));
            }
            Kind::Ln { bits } => {
                use ln::*;
                let xv = v[X0].add(c(1 << 16).mul(v[X1])).sub(c(RES_MAX));
                let dx = xv.sub(v[MEAN]);
                t.rel(v[DSQ].sub(v[SEL].mul(dx).mul(dx)));
                let nrm = round(t, &v[U1..U1 + 5], &row13(v, GL), dx.mul(v[INV])).out;
                let vv = round(t, &v[U2..U2 + 5], &fixed_row(LN_GAIN_SHIFT), nrm.mul(v[GAIN])).out.add(v[BIAS]);
                quantise(t, vv, &v[UQ..UQ + 5], &row13(v, GQ), v[CELL], v[F], v[MARK], v[MV], bits);
            }
            Kind::Qkv { bound } => {
                use qkv::*;
                let r = round(t, &v[U..U + 5], &row13(v, GN), v[Y].mul(v[M])).out.add(v[B]);
                clamp_small(t, r, v[CELL], v[F], bound);
            }
            Kind::Head => {
                use head::*;
                t.rel(v[S].sub(v[K]));
                shift(t, v[S], &row13(v, G));
            }
            Kind::Scores { n_exp } => {
                use scores::*;
                let mask = v[MASK];
                let (e, mark, p0, p1) = (v[E], v[MARK], v[P0], v[P1]);
                t.scaled(mask, |t| {
                    let z = round(t, &v[U..U + 5], &row13(v, G), v[Y].mul(v[M])).out;
                    let dist = v[ZMAX].sub(z);
                    let o = v[O];
                    t.rel(o.mul(o).sub(o));
                    nonneg(t, dist.sub(o.mul(c(n_exp))), &v[DC..DC + 4], &DC_W);
                    t.look(Table::Exp, o.sub(Gl2::ONE), &[dist, e]);
                    t.rel(o.mul(e));
                    t.rel(mark.mul(mark).sub(mark));
                    t.rel(mark.mul(dist));
                    let p = p0.add(c(1 << 16).mul(p1));
                    t.rel(e.mul(v[INV]).sub(c(1 << (62 - P_BITS)).mul(p)).sub(combine(&v[REM..REM + 3])));
                    ranged(t, &v[REM..REM + 3], &REM_W);
                    t.range_c(16, p0);
                    t.rel(p1.mul(p1).sub(p1));
                    t.rel(p1.mul(p0));
                });
                let off = Gl2::ONE.sub(mask);
                for z in [e, mark, p0, p1] {
                    t.rel(off.mul(z));
                }
            }
            Kind::SRow => {
                use srow::*;
                let total = v[TOTAL];
                t.rel(v[SMARK].sub(Gl2::ONE));
                // inv = floor(2^62 / total), inv - 1 below 2^32. inv total = i0 total + 2^16 P1, P1 = i1 total
                // below 2^47 with i1 = (inv - 1) >> 16: each part below g, so the sum is the integer.
                let inv = v[INV];
                nonneg(t, inv.sub(Gl2::ONE), &v[IC..IC + 2], &IC_W);
                let i1 = v[IC + 1];
                let i0 = inv.sub(c(1 << 16).mul(i1));
                let p1 = combine(&v[P1..P1 + 3]);
                ranged(t, &v[P1..P1 + 3], &P1_W);
                t.rel(p1.sub(i1.mul(total)));
                let rr = c(1 << 62).sub(i0.mul(total)).sub(c(1 << 16).mul(p1));
                nonneg(t, rr, &v[R4..R4 + 3], &R4_W);
                nonneg(t, total.sub(Gl2::ONE).sub(rr), &v[R4B..R4B + 3], &R4_W);
            }
            Kind::Mix { bits } => {
                use mix::*;
                quantise(t, v[Y], &v[UQ..UQ + 5], &row13(v, GQ), v[CELL], v[F], v[MARK], v[MV], bits);
            }
            Kind::QRow { bits } => {
                quantise_row(t, v, bits, v[qrow::SMARK], v[qrow::SMV], v[qrow::K]);
            }
            Kind::Resid => {
                use resid::*;
                let delta = round(t, &v[U..U + 5], &row13(v, GN), v[Y].mul(v[M])).out.add(v[B]);
                let xv = v[X0].add(c(1 << 16).mul(v[X1])).sub(c(RES_MAX));
                clamp_wide(t, xv.add(delta), &v[E0..E0 + 4], v[F], RES_MAX);
            }
            Kind::Mlp { bits, half_gelu } => {
                use mlp::*;
                let r = round(t, &v[U..U + 5], &row13(v, GN), v[Y].mul(v[M])).out.add(v[B]);
                let g = clamp_wide(t, r, &v[GC..GC + 4], v[GF], GELU_IN_MAX);
                // GELU (SPEC-0003, 4.7): the branch -1, 0 or 1; on 0 the table, on 1 the identity 64 g, on -1 zero.
                let br = v[BR];
                flag(t, br);
                let b2 = br.mul(br);
                t.look(Table::Gelu, b2.sub(Gl2::ONE), &[g.add(c(half_gelu)), v[GV]]);
                t.exception(b2, br.mul(g).sub(c(half_gelu)).sub(b2.sub(br).mul(half())));
                let hidden = Gl2::ONE.sub(b2).mul(v[GV]).add(b2.add(br).mul(c(32)).mul(g));
                quantise(t, v[SEL].mul(hidden), &v[UQ..UQ + 5], &row13(v, GQ), v[CELL], v[F], v[MARK], v[MV], bits);
            }
            Kind::Exc => ranged(t, &v[exc::E..exc::E + 4], &exc::W),
        }
    }
}

/// The domains of a block, in order.
pub mod dom {
    pub const X: usize = 0;
    pub const LN1R: usize = 1;
    pub const LN1: usize = 2;
    pub const Q: usize = 3;
    pub const K: usize = 4;
    pub const V: usize = 5;
    pub const HEADS: usize = 6;
    pub const SCORES: usize = 7;
    pub const SROW: usize = 8;
    pub const MIX: usize = 9;
    pub const MIXR: usize = 10;
    pub const R1: usize = 11;
    pub const LN2R: usize = 12;
    pub const LN2: usize = 13;
    pub const MLP: usize = 14;
    pub const MLPR: usize = 15;
    pub const R2: usize = 16;
    pub const EXC: usize = 17;
    pub const COUNT: usize = 18;
}

/// The products of a block, in order.
pub mod prod {
    pub const Q: usize = 0;
    pub const K: usize = 1;
    pub const V: usize = 2;
    pub const SCORES: usize = 3;
    pub const MIX: usize = 4;
    pub const PROJ: usize = 5;
    pub const FC: usize = 6;
    pub const MPROJ: usize = 7;
}

/// The weights' segments of a block.
#[derive(Clone, Copy, Debug, Default)]
pub struct WAt {
    pub wq: WSeg,
    pub wk: WSeg,
    pub wv: WSeg,
    pub wp: WSeg,
    pub wf: WSeg,
    pub wm: WSeg,
    pub mq: WSeg,
    pub mk: WSeg,
    pub mv: WSeg,
    pub bq: WSeg,
    pub bk: WSeg,
    pub bv: WSeg,
    pub mp: WSeg,
    pub bp: WSeg,
    pub mm: WSeg,
    pub bm: WSeg,
    pub ln1_g: WSeg,
    pub ln1_b: WSeg,
    pub ln2_g: WSeg,
    pub ln2_b: WSeg,
    pub mf: WSeg,
    pub bf: WSeg,
    pub score_m: WSeg,
    pub score_k: WSeg,
    pub attn_k: WSeg,
    pub proj_k: WSeg,
    pub fc_k: WSeg,
    pub mproj_k: WSeg,
    pub eps: WSeg,
    pub gelu: WSeg,
    pub exp: WSeg,
}

/// The committed segments of a block: each domain's columns, the rows' largest scores and the five counts.
#[derive(Clone, Debug, Default)]
pub struct SAt {
    /// Each domain's columns, in the order of [`dom`].
    pub cols: Vec<Vec<Seg>>,
    pub zmax: Seg,
    pub counts: [Seg; 5],
}

/// A block: its circuit and where each part of it is.
pub struct Block {
    pub dims: Dims,
    pub circuit: Circuit<Kind>,
    pub w: WAt,
    pub s: SAt,
}

struct B {
    segs: Vec<SegSpec>,
    wsegs: Vec<SegSpec>,
}

impl B {
    fn seg(&mut self, name: &'static str, log: u32) -> Seg {
        self.segs.push(SegSpec { name, log });
        self.segs.len() - 1
    }
    fn wseg(&mut self, name: &'static str, log: u32) -> WSeg {
        self.wsegs.push(SegSpec { name, log });
        self.wsegs.len() - 1
    }
    fn cols(&mut self, name: &'static str, log: u32, n: usize) -> Vec<Seg> {
        (0..n).map(|_| self.seg(name, log)).collect()
    }
}

/// The columns `at..at + n` of a domain over `v`.
fn of(cols: &[Seg], at: usize, n: usize, v: Vars) -> Vec<Src> {
    cols[at..at + n].iter().map(|&s| Src::C(s, v)).collect()
}

fn op(parts: &[(Ref, i64)], offset: i64, groups: &[Group]) -> Operand {
    Operand { parts: parts.to_vec(), offset, groups: groups.to_vec() }
}

/// The block at the sizes `dims`.
pub fn block(dims: Dims) -> Block {
    dims.check();
    let (lt, dl, fl, hl, dhl) = (dims.log_t, dims.d_log(), dims.f_log(), dims.h_log(), dims.dh_log);
    let (bits_d, bits_f) = (dims.bits_d(), dims.bits_f());
    let mut b = B { segs: Vec::new(), wsegs: Vec::new() };
    let mut w = WAt::default();

    // The weights, in the order the identifier names: the matrices (input lowest), the vectors, the scalars,
    // the tables.
    w.wq = b.wseg("attn_w q", 2 * dl);
    w.wk = b.wseg("attn_w k", 2 * dl);
    w.wv = b.wseg("attn_w v", 2 * dl);
    w.wp = b.wseg("proj_w", 2 * dl);
    w.wf = b.wseg("fc_w", dl + fl);
    w.wm = b.wseg("mproj_w", fl + dl);
    w.mq = b.wseg("attn_m q", dl);
    w.mk = b.wseg("attn_m k", dl);
    w.mv = b.wseg("attn_m v", dl);
    w.bq = b.wseg("attn_b q", dl);
    w.bk = b.wseg("attn_b k", dl);
    w.bv = b.wseg("attn_b v", dl);
    w.mp = b.wseg("proj_m", dl);
    w.bp = b.wseg("proj_b", dl);
    w.mm = b.wseg("mproj_m", dl);
    w.bm = b.wseg("mproj_b", dl);
    w.ln1_g = b.wseg("ln1_g", dl);
    w.ln1_b = b.wseg("ln1_b", dl);
    w.ln2_g = b.wseg("ln2_g", dl);
    w.ln2_b = b.wseg("ln2_b", dl);
    w.mf = b.wseg("fc_m", fl);
    w.bf = b.wseg("fc_b", fl);
    w.score_m = b.wseg("score_m", hl);
    w.score_k = b.wseg("score_k", hl);
    w.attn_k = b.wseg("attn_k", 0);
    w.proj_k = b.wseg("proj_k", 0);
    w.fc_k = b.wseg("fc_k", 0);
    w.mproj_k = b.wseg("mproj_k", 0);
    w.eps = b.wseg("ln_eps", 0);
    w.gelu = b.wseg("GELU", dims.gelu_log);
    w.exp = b.wseg("EXP", dims.exp_log());

    let el = dl + lt; // (j, t)
    let ml = fl + lt; // (i, t)
    let sl = 2 * lt + hl; // (j, r, h)
    let row = vars(dl, el);
    let mrow = vars(fl, ml);
    let jv = vars(0, dl);
    let iv = vars(0, fl);
    let hv = vars(2 * lt, sl);
    let rh = vars(lt, sl);
    let scalar = vars(0, 0);
    let all = |n: u32| vars(0, n);

    // Every committed column, in the order of the domains.
    let mut cols: Vec<Vec<Seg>> = vec![Vec::new(); dom::COUNT];
    cols[dom::X] = b.cols("x", el, x::COLS);
    cols[dom::LN1R] = b.cols("ln1 rows", lt, lnrow::COLS);
    cols[dom::LN1] = b.cols("ln1", el, ln::COLS);
    cols[dom::Q] = b.cols("q", el, qkv::COLS);
    cols[dom::K] = b.cols("k", el, qkv::COLS);
    cols[dom::V] = b.cols("v", el, qkv::COLS);
    cols[dom::HEADS] = b.cols("heads", hl, head::COLS);
    cols[dom::SCORES] = b.cols("scores", sl, scores::COLS);
    cols[dom::SROW] = b.cols("score rows", lt + hl, srow::COLS);
    cols[dom::MIX] = b.cols("mix", el, mix::COLS);
    cols[dom::MIXR] = b.cols("mix rows", lt, qrow::COLS);
    cols[dom::R1] = b.cols("r1", el, resid::COLS);
    cols[dom::LN2R] = b.cols("ln2 rows", lt, lnrow::COLS);
    cols[dom::LN2] = b.cols("ln2", el, ln::COLS);
    cols[dom::MLP] = b.cols("mlp", ml, mlp::COLS);
    cols[dom::MLPR] = b.cols("mlp rows", lt, qrow::COLS);
    cols[dom::R2] = b.cols("r2", el, resid::COLS);
    cols[dom::EXC] = b.cols("exceptions", dims.log_e, exc::COLS);
    let zmax = b.seg("score rows' largest", lt + hl);
    let counts = [
        b.seg("count range", RANGE_LOG),
        b.seg("count GELU", dims.gelu_log),
        b.seg("count exceptions", dims.log_e),
        b.seg("count small", SMALL_LOG),
        b.seg("count EXP", dims.exp_log()),
    ];
    let cl = &cols;
    let own = |d: usize, n: u32| -> Vec<Src> { cl[d].iter().map(|&s| Src::C(s, vars(0, n))).collect() };
    let mut domains: Vec<Domain<Kind>> = Vec::with_capacity(dom::COUNT);
    let mut add = |name: &'static str, n: u32, degree: u32, kind: Kind, inputs: Vec<Src>| {
        domains.push(Domain { name, n, degree, inputs, kind });
    };
    let sel_d = Src::P(Pub::Below(dims.d as u64), jv);
    let ln_row_kind = Kind::LnRow { n: dims.d as u64, pad: 1 << dl, bits: bits_d };

    // 0. The block's input.
    let mut i = own(dom::X, el);
    i.push(sel_d);
    add("x", el, 3, Kind::X, i);
    // 1, 2. LayerNorm 1 and Quantise.
    let ln_row = |d_row: usize, d_el: usize, xc: (Seg, Seg), eps: WSeg, k: WSeg| -> Vec<Src> {
        let mut i = own(d_row, lt);
        let sum = |s: Seg| Src::Sum(s, dl, all(lt));
        i.extend([sum(xc.0), sum(xc.1), sum(cl[d_el][ln::DSQ]), sum(cl[d_el][ln::MARK]), sum(cl[d_el][ln::MV])]);
        i.extend([Src::W(eps, scalar), Src::W(k, scalar)]);
        i
    };
    let ln_el = |d_row: usize, d_el: usize, xc: (Seg, Seg), g: WSeg, bias: WSeg| -> Vec<Src> {
        let mut i = own(d_el, el);
        i.extend([Src::C(xc.0, all(el)), Src::C(xc.1, all(el))]);
        i.extend([Src::C(cl[d_row][lnrow::MEAN], row), Src::C(cl[d_row][lnrow::INV], row)]);
        i.extend(of(&cl[d_row], lnrow::GL, ROW, row));
        i.extend(of(&cl[d_row], qrow::G, ROW, row));
        i.extend([Src::W(g, jv), Src::W(bias, jv), sel_d]);
        i
    };
    let x_cells = (cl[dom::X][x::E0], cl[dom::X][x::E1]);
    add("ln1 rows", lt, 3, ln_row_kind, ln_row(dom::LN1R, dom::LN1, x_cells, w.eps, w.attn_k));
    add("ln1", el, 5, Kind::Ln { bits: bits_d }, ln_el(dom::LN1R, dom::LN1, x_cells, w.ln1_g, w.ln1_b));
    // 3, 4, 5. Queries, keys and values: product 1.
    let qkv_in = |d: usize, p: usize, m: WSeg, bias: WSeg| -> Vec<Src> {
        let mut i = own(d, el);
        i.extend([Src::Y(p), Src::W(m, jv), Src::W(bias, jv)]);
        i.extend(of(&cl[dom::LN1R], qrow::GN, ROW, row));
        i
    };
    add("q", el, 5, Kind::Qkv { bound: dims.qk_max() }, qkv_in(dom::Q, prod::Q, w.mq, w.bq));
    add("k", el, 5, Kind::Qkv { bound: dims.qk_max() }, qkv_in(dom::K, prod::K, w.mk, w.bk));
    add("v", el, 5, Kind::Qkv { bound: V_MAX }, qkv_in(dom::V, prod::V, w.mv, w.bv));
    // 6. The heads' shifts.
    let mut i = own(dom::HEADS, hl);
    i.push(Src::W(w.score_k, all(hl)));
    add("heads", hl, 2, Kind::Head, i);
    // 7. The scores: product 2.
    let mut i = own(dom::SCORES, sl);
    i.extend([Src::Y(prod::SCORES), Src::W(w.score_m, hv)]);
    i.extend(of(&cl[dom::HEADS], head::G, ROW, hv));
    i.extend([Src::C(zmax, rh), Src::C(cl[dom::SROW][srow::INV], rh), Src::P(Pub::Causal, vars(0, 2 * lt))]);
    add("scores", sl, 4, Kind::Scores { n_exp: dims.n_exp as u64 }, i);
    // 8. The rows of scores.
    let mut i = own(dom::SROW, lt + hl);
    let ssum = |s: Seg| Src::Sum(s, lt, all(lt + hl));
    i.extend([ssum(cl[dom::SCORES][scores::E]), ssum(cl[dom::SCORES][scores::MARK])]);
    add("score rows", lt + hl, 3, Kind::SRow, i);
    // 9, 10. Quantise of the attention's output, product 3, and its rows.
    let mut i = own(dom::MIX, el);
    i.push(Src::Y(prod::MIX));
    i.extend(of(&cl[dom::MIXR], qrow::G, ROW, row));
    add("mix", el, 5, Kind::Mix { bits: bits_d }, i);
    let q_row = |d_row: usize, d_el: usize, mark: usize, mv: usize, k_log: u32, k: WSeg| -> Vec<Src> {
        let mut i = own(d_row, lt);
        i.extend([Src::Sum(cl[d_el][mark], k_log, all(lt)), Src::Sum(cl[d_el][mv], k_log, all(lt)), Src::W(k, scalar)]);
        i
    };
    add("mix rows", lt, 3, Kind::QRow { bits: bits_d }, q_row(dom::MIXR, dom::MIX, mix::MARK, mix::MV, dl, w.proj_k));
    // 11. Product 4 and the first addition to the residual.
    let resid_in = |d: usize, p: usize, m: WSeg, bias: WSeg, d_row: usize, xc: (Seg, Seg)| -> Vec<Src> {
        let mut i = own(d, el);
        i.extend([Src::Y(p), Src::W(m, jv), Src::W(bias, jv)]);
        i.extend(of(&cl[d_row], qrow::GN, ROW, row));
        i.extend([Src::C(xc.0, all(el)), Src::C(xc.1, all(el))]);
        i
    };
    add("r1", el, 5, Kind::Resid, resid_in(dom::R1, prod::PROJ, w.mp, w.bp, dom::MIXR, x_cells));
    // 12, 13. LayerNorm 2 and Quantise.
    let r1_cells = (cl[dom::R1][resid::E0], cl[dom::R1][resid::E1]);
    add("ln2 rows", lt, 3, ln_row_kind, ln_row(dom::LN2R, dom::LN2, r1_cells, w.eps, w.fc_k));
    add("ln2", el, 5, Kind::Ln { bits: bits_d }, ln_el(dom::LN2R, dom::LN2, r1_cells, w.ln2_g, w.ln2_b));
    // 14, 15. The MLP's hidden units: product 5, GELU, Quantise; and its rows.
    let mut i = own(dom::MLP, ml);
    i.extend([Src::Y(prod::FC), Src::W(w.mf, iv), Src::W(w.bf, iv)]);
    i.extend(of(&cl[dom::LN2R], qrow::GN, ROW, mrow));
    i.extend(of(&cl[dom::MLPR], qrow::G, ROW, mrow));
    i.push(Src::P(Pub::Below(dims.f as u64), iv));
    add("mlp", ml, 6, Kind::Mlp { bits: bits_f, half_gelu: dims.half_gelu() }, i);
    add("mlp rows", lt, 3, Kind::QRow { bits: bits_f }, q_row(dom::MLPR, dom::MLP, mlp::MARK, mlp::MV, fl, w.mproj_k));
    // 16. Product 6 and the second addition to the residual.
    add("r2", el, 5, Kind::Resid, resid_in(dom::R2, prod::MPROJ, w.mm, w.bm, dom::MLPR, r1_cells));
    // 17. The exceptions.
    add("exceptions", dims.log_e, 2, Kind::Exc, own(dom::EXC, dims.log_e));

    // The products, in the order of [`prod`].
    let act = |d: usize, cell: usize, amax: u64, out: Vars| {
        op(&[(Ref::C(cl[d][cell]), 1)], -(amax as i64), &[Group::Sum, Group::Out(out)])
    };
    let wmat = |m: WSeg, out: Vars| op(&[(Ref::W(m), 1)], 0, &[Group::Sum, Group::Out(out)]);
    let lin = |d: usize, k: u32, a: Operand, b: Operand| Product { dom: d, k, batch: None, a, b };
    let amax_d = dims.amax_d();
    let qkm = dims.qk_max() as i64;
    let products = vec![
        lin(dom::Q, dl, act(dom::LN1, ln::CELL, amax_d, row), wmat(w.wq, jv)),
        lin(dom::K, dl, act(dom::LN1, ln::CELL, amax_d, row), wmat(w.wk, jv)),
        lin(dom::V, dl, act(dom::LN1, ln::CELL, amax_d, row), wmat(w.wv, jv)),
        Product {
            dom: dom::SCORES,
            k: dhl,
            batch: if hl > 0 { Some(hv) } else { None },
            a: op(&[(Ref::C(cl[dom::Q][qkv::CELL]), 1)], -qkm, &[Group::Sum, Group::Batch, Group::Out(vars(lt, 2 * lt))]),
            b: op(&[(Ref::C(cl[dom::K][qkv::CELL]), 1)], -qkm, &[Group::Sum, Group::Batch, Group::Out(vars(0, lt))]),
        },
        Product {
            dom: dom::MIX,
            k: lt,
            batch: if hl > 0 { Some(vars(dhl, dl)) } else { None },
            a: op(
                &[(Ref::C(cl[dom::SCORES][scores::P0]), 1), (Ref::C(cl[dom::SCORES][scores::P1]), 1 << 16)],
                0,
                &[Group::Sum, Group::Out(row), Group::Batch],
            ),
            b: op(&[(Ref::C(cl[dom::V][qkv::CELL]), 1)], -(V_MAX as i64), &[Group::Out(vars(0, dhl)), Group::Batch, Group::Sum]),
        },
        lin(dom::R1, dl, act(dom::MIX, mix::CELL, amax_d, row), wmat(w.wp, jv)),
        lin(dom::MLP, dl, act(dom::LN2, ln::CELL, amax_d, mrow), wmat(w.wf, iv)),
        lin(dom::R2, fl, act(dom::MLP, mlp::CELL, dims.amax_f(), row), wmat(w.wm, jv)),
    ];

    let exc_cols = &cols[dom::EXC];
    let sides = Sides { counts, gelu: w.gelu, exp: w.exp, exc: [exc_cols[0], exc_cols[1], exc_cols[2], exc_cols[3]] };
    let circuit = Circuit { segs: b.segs, wsegs: b.wsegs, domains, products, sides };
    circuit.check();
    for (d, n) in [
        (dom::X, x::INPUTS),
        (dom::LN1R, lnrow::INPUTS),
        (dom::LN1, ln::INPUTS),
        (dom::Q, qkv::INPUTS),
        (dom::HEADS, head::INPUTS),
        (dom::SCORES, scores::INPUTS),
        (dom::SROW, srow::INPUTS),
        (dom::MIX, mix::INPUTS),
        (dom::MIXR, qrow::INPUTS),
        (dom::R1, resid::INPUTS),
        (dom::MLP, mlp::INPUTS),
        (dom::EXC, exc::COLS),
    ] {
        assert_eq!(circuit.domains[d].inputs.len(), n, "the inputs of {}", circuit.domains[d].name);
    }
    Block { dims, circuit, w, s: SAt { cols, zmax, counts } }
}
