//! The relations of the whole model's domains: a block's, as tensor-full's `block::Kind` writes them
//! (milestone M17, unchanged), and the two that only the whole model has, the embedding and the logits with
//! the arg-max (`SPEC-0003`, sections 4.2, 4.9 and 4.10).
//!
//! | Domain | Indices | Cells an index | What it shows |
//! |---|---|---|---|
//! | `embed` | `(j, t)` | 10 | `rshr(HEAD_W[k][j] EMB_M[k] EMB_C[j], EMB_K) + WPE[t][j]`, `k` the token at `t`, and its clamp to the residual's bound |
//! | `logits` | `(v, t')` | 10 | the head's rounding, the clamp of a logit to 32 bits, and that the reply's token at `t'` is the arg-max: the first of the largest |
//!
//! Milestone M29 adds the kinds of the decoders whose queries and keys are rotated ([`crate::rotary`]), with
//! `SPEC-0004`'s integers (integer Gemma 3): the residual's bound 2^26 - 1, RMSNorm, the norms on the queries and
//! keys, the rotation, the norms after each half block, the gated MLP. Milestone M30 gives three of them the
//! constants in which `SPEC-0005`'s integers (integer Llama 3) differ: the embedding's and RMSNorm's residual bound
//! (2^24 - 1, GPT-2's), and the rotation's input offset (Llama's queries and keys are product 1's values clamped as
//! GPT-2's, stored plus their bound: tensor-full's `Qkv`). With Gemma's constants each relation is M29's.
//!
//! | Domain | Indices | Cells an index | Kind | What it shows |
//! |---|---|---|---|---|
//! | `embed` | `(j, t)` | 10 | `GEmbed` | `rshr(E[k][j] EMB_M[k] EMB_C[j], EMB_K) + EMB_B[j]` and its clamp to the residual's bound (`E` is `HEAD_W`, or Llama's `EMB_W` where it is not tied) |
//! | `n1 rows`, `n3 rows`, `head rows` | `(t)` | 77 | `NormRow` | Quantise's row ([`qrow`]), then RMSNorm's: `floor(ss / n) + eps`, its scale, square root and reciprocal ([`rms`]) |
//! | `n1`, `n3`, `fln` | `(j, t)` | 20 | `NormEl` | `x^2`, `m = rshr(x inv, 38 - h)`, `o = rshr(m G, 20)`, Quantise of `o`; `x` the residual's two cells less its bound |
//! | `q`, `k` | `(i, b, t, h)` | 22 | `QkPre` | product 1's rounding, the clamp to 2^26 - 1, the head's RMSNorm of it: `o` |
//! | `q rows`, `k rows`, `r1 rows`, `r2 rows` | `(t, h)`, `(t)` | 44 | `StatRow` | RMSNorm's row alone ([`rms`]) |
//! | `q rot`, `k rot` | `(i, t, h, b)` | 7 | `Rot` | the rotation of the pair `(o[i], o[half + i])` by the angle of `(t, i)`, the head's shift and the clamp; `o` its input less the offset |
//! | `r1`, `r2` | `(j, t)` | 31 | `PostResid` | a product's rounding, the clamp to 2^26 - 1, RMSNorm with its gain, `rshr(., 12)` added to the residual, the clamp |
//! | `mlp` | `(i, t)` | 36 | `Gated` | product 5's two halves: GELU of the first (clamped to 2^24) times the second (clamped to 2^24 - 1), `rshr(., 12)`, Quantise |
//!
//! **The clamp to 32 bits.** `logit = clamp(r, -2^31, 2^31 - 1)` with the flag `f`: `logit = (1 - f^2) r + (f
//! (2^32 - 1) - f^2) / 2`, so 2^31 - 1 at `f = 1` and -2^31 at `f = -1`; the cells `e0 + 2^16 e1 = logit +
//! 2^31`. Where `f` is not zero, `f r - 2^31 + (1 + f) / 2` is an exception, a number from 0 to below 2^63:
//! `r` is at least 2^31 - 1 for `f = 1` and at most -2^31 for `f = -1`, where the clamp gives what `f` gives.
//!
//! **The arg-max.** `top(t')` is `e0 + 2^16 e1` at the reply's token `y(t')` (a product with the tokens'
//! indicator, which the verifier computes), and the cells `d0 + 2^16 d1 = top - (e0 + 2^16 e1) - [v < y(t')]`
//! are a number from 0 to below 2^32 at every `v` of the vocabulary: no logit is above the reply's, and none
//! before it is equal to it.
use tensor_full::block::{self as fb, within, ROW};
use tensor_full::circuit::Table;
use tensor_full::small::{shift_tuple, KIND_POW4};
use tensor_full::terms::*;
use tensor_verify::field::Gl2;

pub use tensor_full::block::{head, ln, lnrow, mix, mlp, qkv, qrow, resid, scores, srow};

/// Columns of the embedding.
pub mod emb {
    /// The rounding's five cells; the result + its bound and its bound less it, two cells each; the clamp's
    /// flag.
    pub const U: usize = 0;
    pub const E0: usize = 5;
    pub const E1: usize = 6;
    pub const D0: usize = 7;
    pub const D1: usize = 8;
    pub const F: usize = 9;
    pub const COLS: usize = 10;
    /// Inputs: `HEAD_W[k][j]` and `EMB_M[k]` (products with the token's indicator), `EMB_C[j]`, the row of
    /// `EMB_K`'s shift, `WPE[t][j]`.
    pub const Y1: usize = 10;
    pub const Y2: usize = 11;
    pub const C: usize = 12;
    pub const G: usize = 13;
    pub const WPE: usize = 26;
    /// `GEmbed`'s input at that place: `EMB_B[j]`, the bias that takes the place of the learned positions.
    pub const BIAS: usize = 26;
    pub const INPUTS: usize = 27;
}

/// `SPEC-0004`'s constants (section 3), as crates/gemma3 has them; the tests of tensor-model-prove hold them to it.
pub mod g {
    /// The residual's bound, and that of a product's output before a norm.
    pub const RES_MAX: u64 = (1 << 26) - 1;
    pub const RN_MAX: u64 = (1 << 26) - 1;
    /// The second factor of the gated MLP: its bound.
    pub const UP_MAX: u64 = (1 << 24) - 1;
    /// The normalised value's fraction bits: its shift is `62 - 24 - h = 38 - h`.
    pub const NRM_FRAC: u32 = 24;
    pub const GAIN_SHIFT: u32 = 20;
    pub const RES_SHIFT: u32 = 12;
    pub const HID_SHIFT: u32 = 12;
}

/// Columns of RMSNorm's row (milestone M29), from the first of them: the normalised value's shift `38 - h` and its
/// row's 13 values; `floor(ss / n)` in four cells ([`rms::q2_w`]) and the remainder; the scale `h`, `4^h`, `2^(60 - 2h)`, `2^(62 -
/// 2h)`; the bounds of `ms = floor(ss / n) + eps` (four cells each); `s - 2^30` with `s = isqrt(ms 4^h)`, `ms 4^h -
/// s^2` and `2s` less that (two cells each); `inv = floor(2^62 / s)`, `inv - 1`, `2^62 - inv s` and `s - 1` less it
/// (two cells each). The cells of LayerNorm's row ([`lnrow`]) without the mean.
pub mod rms {
    pub const SL: usize = 0;
    pub const GL: usize = 1;
    pub const Q2: usize = 14;
    pub const REM2: usize = 18;
    pub const H: usize = 19;
    pub const P4: usize = 20;
    pub const LO: usize = 21;
    pub const HI: usize = 22;
    pub const B1: usize = 23;
    pub const B2: usize = 27;
    pub const SC: usize = 31;
    pub const D1: usize = 33;
    pub const D2: usize = 35;
    pub const INV: usize = 37;
    pub const IC: usize = 38;
    pub const R3: usize = 40;
    pub const R3B: usize = 42;
    pub const COLS: usize = 44;
    /// The bits of `floor(ss / n)` for a row of values within `bound`: those of `bound^2`, which it never passes. 52
    /// for Gemma 3's residual and for every input within `RN_MAX` (2^26 - 1); 48 for Llama 3's residual (2^24 - 1).
    /// With `q2` held below 2^bits and `rem2` from 0 to `n - 1`, `n q2 + rem2 = ss` in the field is the integer
    /// equation where `n 2^bits <= p`: up to `n` = 4,095 at 52 bits, 65,535 at 48 (model/norm_ranges.py), and each
    /// form's cap on its width ([`crate::rotary::Sizes::in_range`]) is within its own.
    pub const fn q2_bits(bound: u64) -> u32 {
        super::bitlen(bound * bound)
    }
    /// The widths of `floor(ss / n)`'s four cells for a quotient of `bits` bits: three of 16 and the top one of
    /// `bits - 48`, which holds it to 0 at 48 bits (the columns are the same for every form).
    pub const fn q2_w(bits: u32) -> [u32; 4] {
        [16, 16, 16, bits - 48]
    }
}

/// Columns of the rows of RMSNorm with Quantise after it (`NormRow`): Quantise's row's 33 ([`qrow`]), then
/// RMSNorm's ([`rms`], from [`nrow::RMS`]).
pub mod nrow {
    pub const RMS: usize = 33;
    pub const COLS: usize = 33 + super::rms::COLS;
    /// Inputs: the row's sums of the squares, of the marks and of the marked values; the norm's `eps`; `K`.
    pub const SDSQ: usize = COLS;
    pub const SMARK: usize = COLS + 1;
    pub const SMV: usize = COLS + 2;
    pub const EPS: usize = COLS + 3;
    pub const K: usize = COLS + 4;
    pub const INPUTS: usize = COLS + 5;
}

/// Columns of the rows of RMSNorm alone (`StatRow`): RMSNorm's ([`rms`]).
pub mod strow {
    pub const RMS: usize = 0;
    pub const COLS: usize = super::rms::COLS;
    /// Inputs: the row's sum of the squares, and the norm's `eps`.
    pub const SDSQ: usize = COLS;
    pub const EPS: usize = COLS + 1;
    pub const INPUTS: usize = COLS + 2;
}

/// Columns of RMSNorm's elements with Quantise (`NormEl`): the square, the roundings of the normalisation, of the
/// gain and of Quantise (five cells each), the activation + its bound, the clamp's flag, the mark, the marked
/// value.
pub mod nel {
    pub const DSQ: usize = 0;
    pub const U1: usize = 1;
    pub const U2: usize = 6;
    pub const UQ: usize = 11;
    pub const CELL: usize = 16;
    pub const F: usize = 17;
    pub const MARK: usize = 18;
    pub const MV: usize = 19;
    pub const COLS: usize = 20;
    /// Inputs: the residual's two cells, the row's reciprocal, the row's two shifts' values, the gain.
    pub const X0: usize = 20;
    pub const X1: usize = 21;
    pub const INV: usize = 22;
    pub const GL: usize = 23;
    pub const GQ: usize = 36;
    pub const GAIN: usize = 49;
    pub const INPUTS: usize = 50;
}

/// Columns of a query or key before its rotation (`QkPre`): product 1's rounding, its clamp to `RN_MAX` (the value
/// plus its bound and its bound less it, two cells each, and the flag), the square, the roundings of the head's
/// norm and of its gain, and the norm's output `o`.
pub mod qk {
    pub const U: usize = 0;
    pub const E: usize = 5;
    pub const F: usize = 9;
    pub const DSQ: usize = 10;
    pub const U1: usize = 11;
    pub const U2: usize = 16;
    pub const O: usize = 21;
    pub const COLS: usize = 22;
    /// Inputs: the product, the multiplier, the row's shift's values, the head's row's reciprocal and shift's
    /// values, the gain.
    pub const Y: usize = 22;
    pub const M: usize = 23;
    pub const GN: usize = 24;
    pub const INV: usize = 37;
    pub const GL: usize = 38;
    pub const GAIN: usize = 51;
    pub const INPUTS: usize = 52;
}

/// Columns of the rotation (`Rot`): its rounding, the value (signed: summed over the head's entries in product 2,
/// where the padding must give nothing), the clamp's flag.
pub mod rot {
    pub const U: usize = 0;
    pub const QV: usize = 5;
    pub const F: usize = 6;
    pub const COLS: usize = 7;
    /// Inputs: `o` at `i` and at `half + i`, `ROT_COS` and `ROT_SIN` at `(t, i)`, `[b = 0]` (the first half), the
    /// head's shift's values, the block's `LOCAL` and the header's window.
    pub const OLO: usize = 7;
    pub const OHI: usize = 8;
    pub const COS: usize = 9;
    pub const SIN: usize = 10;
    pub const LO: usize = 11;
    pub const GS: usize = 12;
    pub const LOCAL: usize = 25;
    pub const WINDOW: usize = 26;
    pub const INPUTS: usize = 27;
}

/// Columns of an addition to the residual after a norm (`PostResid`): the product's rounding, its clamp to
/// `RN_MAX` (four cells and the flag), the square, the roundings of the norm, of its gain and of `rshr(., 12)`, the
/// new residual + its bound and its bound less it (two cells each, the first two the stream's) and its flag.
pub mod post {
    pub const U: usize = 0;
    pub const E: usize = 5;
    pub const F: usize = 9;
    pub const DSQ: usize = 10;
    pub const U1: usize = 11;
    pub const U2: usize = 16;
    pub const U3: usize = 21;
    pub const XE0: usize = 26;
    pub const XE1: usize = 27;
    pub const FX: usize = 30;
    pub const COLS: usize = 31;
    /// Inputs: the product, the multiplier, the shift's values, the row's reciprocal and shift's values, the
    /// gain, the residual's two cells.
    pub const Y: usize = 31;
    pub const M: usize = 32;
    pub const GN: usize = 33;
    pub const INV: usize = 46;
    pub const GL: usize = 47;
    pub const GAIN: usize = 60;
    pub const X0: usize = 61;
    pub const X1: usize = 62;
    pub const INPUTS: usize = 63;
}

/// Columns of the gated MLP (`Gated`): the first half's rounding, its clamp to 2^24 (four cells and the flag),
/// GELU's branch and table value; the second half's rounding and clamp to `UP_MAX`; the rounding of `rshr(GELU
/// up, 12)`; Quantise.
pub mod gated {
    pub const U: usize = 0;
    pub const GC: usize = 5;
    pub const GF: usize = 9;
    pub const BR: usize = 10;
    pub const GV: usize = 11;
    pub const UU: usize = 12;
    pub const UC: usize = 17;
    pub const UF: usize = 21;
    pub const UH: usize = 22;
    pub const UQ: usize = 27;
    pub const CELL: usize = 32;
    pub const F: usize = 33;
    pub const MARK: usize = 34;
    pub const MV: usize = 35;
    pub const COLS: usize = 36;
    /// Inputs: the two halves of product 5, their multipliers, the row's shift's values, the row's Quantise
    /// shift's values.
    pub const YG: usize = 36;
    pub const YU: usize = 37;
    pub const MG: usize = 38;
    pub const MU: usize = 39;
    pub const GN: usize = 40;
    pub const GQ: usize = 53;
    pub const INPUTS: usize = 66;
}

/// Columns of the logits.
pub mod logits {
    /// The rounding's five cells; the logit + 2^31 in two cells; the clamp's flag; the distance from the top
    /// in two cells.
    pub const U: usize = 0;
    pub const E0: usize = 5;
    pub const E1: usize = 6;
    pub const F: usize = 7;
    pub const D0: usize = 8;
    pub const D1: usize = 9;
    pub const COLS: usize = 10;
    /// Inputs: the head's product, `HEAD_M[v]`, the row of the shift `HEAD_K - s` of the position, the top
    /// (a product), and `[v < y(t')]`.
    pub const Y: usize = 10;
    pub const M: usize = 11;
    pub const GN: usize = 12;
    pub const TOP: usize = 25;
    pub const LESS: usize = 26;
    pub const INPUTS: usize = 27;
}

/// Which relations a domain of the whole model has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A block's, or a row's of shifts (`Head`), or the exceptions'.
    B(fb::Kind),
    Embed,
    Logits,
    /// The decoders with rotated queries and keys (milestone M29, `SPEC-0004`'s integers): the embedding with its
    /// bias (and the residual's bound `res`), RMSNorm's rows (with Quantise's, of `n` entries; or alone), its
    /// elements with Quantise (of a residual of bound `res`), a query or key before its rotation, the rotation (its
    /// clamp's bound, the block's `LOCAL`, the header's word that the description fixes, and the offset of its
    /// input), an addition to the residual after a norm, the gated MLP. Gemma 3's `res` is 2^26 - 1 and its offset
    /// 0; Llama 3's (milestone M30, `SPEC-0005`) 2^24 - 1 and the queries' and keys' bound. A row of RMSNorm holds its
    /// quotient `floor(ss / n)` to `q2` bits ([`rms::q2_bits`] of its values' bound, so that it follows the form).
    GEmbed { res: u64 },
    NormRow { n: u64, bits: u32, q2: u32 },
    StatRow { n: u64, q2: u32 },
    NormEl { bits: u32, res: u64 },
    QkPre,
    Rot { bound: u64, local: u64, window: u64, offset: u64 },
    PostResid,
    Gated { bits: u32, half_gelu: u64 },
}

#[inline(always)]
fn row13(v: &[Gl2], at: usize) -> Row {
    core::array::from_fn(|k| v[at + k])
}

const TWO31: u64 = 1 << 31;

/// A shift's row, looked up in the small table.
#[inline(always)]
fn shift(t: &mut Terms, s: Gl2, g: &Row) {
    t.look(Table::Small, Gl2::ONE.neg(), &shift_tuple(s, g));
}

/// Quantise's row (tensor-full's `quantise_row`, which this crate cannot reach): `(s, its values)` a row of shifts,
/// `s <= 29`, one marked element whose value `v` has `sg v >= 2^bits half`, the next shift `K - s` and its values.
#[inline(always)]
fn quantise_row(t: &mut Terms, v: &[Gl2], bits: u32, smark: Gl2, smv: Gl2, k: Gl2) {
    let s = v[qrow::S];
    let g = row13(v, qrow::G);
    shift(t, s, &g);
    t.rel(v[qrow::LIM].add(s).sub(c(fb::S_MAX)));
    t.range_c(5, v[qrow::LIM]);
    t.rel(smark.sub(Gl2::ONE));
    let sg = v[qrow::SG];
    t.rel(sg.mul(sg).sub(Gl2::ONE));
    nonneg(t, sg.mul(smv).sub(c(1 << bits).mul(g[row::HALF])), &v[qrow::LB..qrow::LB + 3], &qrow::LB_W);
    let sn = v[qrow::SN];
    t.rel(sn.sub(k).add(s));
    shift(t, sn, &row13(v, qrow::GN));
}

/// RMSNorm's row (`SPEC-0004`, section 4.3), its cells from `at` ([`rms`]): `n q2 + rem2 = ss`, `q2` below 2^`bits`
/// ([`rms::q2_w`]), `rem2` from 0 to `n - 1`; `ms = q2 + eps` with `ms 4^h` from 2^60 to below 2^62 (`(h, 4^h, 2^(60 - 2h), 2^(62 - 2h))` a row of the
/// small table); `s = isqrt(ms 4^h)`; `inv = floor(2^62 / s)`; the shift `38 - h` and its row.
#[inline(always)]
fn rms_row(t: &mut Terms, v: &[Gl2], at: usize, n: u64, bits: u32, sdsq: Gl2, eps: Gl2) {
    use rms::*;
    let q2 = combine(&v[at + Q2..at + Q2 + 4]);
    ranged(t, &v[at + Q2..at + Q2 + 4], &q2_w(bits));
    t.rel(sdsq.sub(c(n).mul(q2)).sub(v[at + REM2]));
    within(t, v[at + REM2], n - 1);
    let var = q2.add(eps);
    let (h, p4, lo, hi) = (v[at + H], v[at + P4], v[at + LO], v[at + HI]);
    t.look(Table::Small, Gl2::ONE.neg(), &[c(KIND_POW4), h, p4, lo, hi]);
    nonneg(t, var.sub(lo), &v[at + B1..at + B1 + 4], &lnrow::B_W);
    nonneg(t, hi.sub(Gl2::ONE).sub(var), &v[at + B2..at + B2 + 4], &lnrow::B_W);
    let vh = var.mul(p4);
    let s = c(1 << 30).add(combine(&v[at + SC..at + SC + 2]));
    ranged(t, &v[at + SC..at + SC + 2], &lnrow::SC_W);
    let dd = vh.sub(s.mul(s));
    nonneg(t, dd, &v[at + D1..at + D1 + 2], &lnrow::D_W);
    nonneg(t, s.double().sub(dd), &v[at + D2..at + D2 + 2], &lnrow::D_W);
    let inv = v[at + INV];
    nonneg(t, inv.sub(Gl2::ONE), &v[at + IC..at + IC + 2], &lnrow::D_W);
    let rr = c(1 << 62).sub(inv.mul(s));
    nonneg(t, rr, &v[at + R3..at + R3 + 2], &lnrow::R3_W);
    nonneg(t, s.sub(Gl2::ONE).sub(rr), &v[at + R3B..at + R3B + 2], &lnrow::R3_W);
    t.rel(v[at + SL].add(h).sub(c((62 - g::NRM_FRAC) as u64)));
    shift(t, v[at + SL], &row13(v, at + GL));
}

/// `m = rshr(x inv, 38 - h)` and `o = rshr(m G, 20)` (`SPEC-0004`, section 4.3): the rounding of the normalisation
/// at `u1`, of the gain at `u2`; returns `o`.
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn rms_el(t: &mut Terms, v: &[Gl2], x: Gl2, u1: usize, u2: usize, gl: usize, inv: Gl2, gain: Gl2) -> Gl2 {
    let m = round(t, &v[u1..u1 + 5], &row13(v, gl), x.mul(inv)).out;
    round(t, &v[u2..u2 + 5], &fixed_row(g::GAIN_SHIFT), m.mul(gain)).out
}

impl Relations for Kind {
    fn terms(&self, v: &[Gl2], t: &mut Terms) {
        match *self {
            Kind::B(k) => k.terms(v, t),
            Kind::Embed => {
                use emb::*;
                let e = round(t, &v[U..U + 5], &row13(v, G), v[Y1].mul(v[Y2]).mul(v[C])).out;
                clamp_wide(t, e.add(v[WPE]), &v[E0..E0 + 4], v[F], fb::RES_MAX);
            }
            Kind::Logits => {
                use logits::*;
                let r = round(t, &v[U..U + 5], &row13(v, GN), v[Y].mul(v[M])).out;
                let f = v[F];
                flag(t, f);
                let f2 = f.mul(f);
                let e = v[E0].add(c(1 << 16).mul(v[E1]));
                let clamped = Gl2::ONE.sub(f2).mul(r).add(f.mul(c((1u64 << 32) - 1)).sub(f2).mul(half()));
                t.rel(e.sub(c(TWO31)).sub(clamped));
                t.range_c(16, v[E0]);
                t.range_c(16, v[E1]);
                t.exception(f2, f.mul(r).sub(c(TWO31)).add(Gl2::ONE.add(f).mul(half())));
                let d = v[D0].add(c(1 << 16).mul(v[D1]));
                t.rel(d.sub(v[TOP]).add(e).add(v[LESS]));
                t.range_c(16, v[D0]);
                t.range_c(16, v[D1]);
            }
            Kind::GEmbed { res } => {
                use emb::*;
                let e = round(t, &v[U..U + 5], &row13(v, G), v[Y1].mul(v[Y2]).mul(v[C])).out;
                clamp_wide(t, e.add(v[BIAS]), &v[E0..E0 + 4], v[F], res);
            }
            Kind::NormRow { n, bits, q2 } => {
                use nrow::*;
                quantise_row(t, v, bits, v[SMARK], v[SMV], v[K]);
                rms_row(t, v, RMS, n, q2, v[SDSQ], v[EPS]);
            }
            Kind::StatRow { n, q2 } => {
                use strow::*;
                rms_row(t, v, RMS, n, q2, v[SDSQ], v[EPS]);
            }
            Kind::NormEl { bits, res } => {
                use nel::*;
                let x = v[X0].add(c(1 << 16).mul(v[X1])).sub(c(res));
                t.rel(v[DSQ].sub(x.mul(x)));
                let o = rms_el(t, v, x, U1, U2, GL, v[INV], v[GAIN]);
                quantise(t, o, &v[UQ..UQ + 5], &row13(v, GQ), v[CELL], v[F], v[MARK], v[MV], bits);
            }
            Kind::QkPre => {
                use qk::*;
                let r = round(t, &v[U..U + 5], &row13(v, GN), v[Y].mul(v[M])).out;
                let x = clamp_wide(t, r, &v[E..E + 4], v[F], g::RN_MAX);
                t.rel(v[DSQ].sub(x.mul(x)));
                let o = rms_el(t, v, x, U1, U2, GL, v[INV], v[GAIN]);
                t.rel(v[O].sub(o));
            }
            Kind::Rot { bound, local, window, offset } => {
                use rot::*;
                // The first half `o[i] C - o[half + i] S`, the second `o[half + i] C + o[i] S` (`SPEC-0004`, 4.6;
                // `SPEC-0005`, 4.6), `o` the input less its offset.
                let (a, b, cs, sn, lo) = (v[OLO].sub(c(offset)), v[OHI].sub(c(offset)), v[COS], v[SIN], v[LO]);
                let first = a.mul(cs).sub(b.mul(sn));
                let second = b.mul(cs).add(a.mul(sn));
                let r = round(t, &v[U..U + 5], &row13(v, GS), lo.mul(first).add(Gl2::ONE.sub(lo).mul(second))).out;
                clamp_small(t, r, v[QV].add(c(bound)), v[F], bound);
                t.rel(v[LOCAL].sub(c(local)));
                t.rel(v[WINDOW].sub(c(window)));
            }
            Kind::PostResid => {
                use post::*;
                let r = round(t, &v[U..U + 5], &row13(v, GN), v[Y].mul(v[M])).out;
                let u = clamp_wide(t, r, &v[E..E + 4], v[F], g::RN_MAX);
                t.rel(v[DSQ].sub(u.mul(u)));
                let o = rms_el(t, v, u, U1, U2, GL, v[INV], v[GAIN]);
                let y = round(t, &v[U3..U3 + 5], &fixed_row(g::RES_SHIFT), o).out;
                let xv = v[X0].add(c(1 << 16).mul(v[X1])).sub(c(g::RES_MAX));
                clamp_wide(t, xv.add(y), &v[XE0..XE0 + 4], v[FX], g::RES_MAX);
            }
            Kind::Gated { bits, half_gelu } => {
                use gated::*;
                let rg = round(t, &v[U..U + 5], &row13(v, GN), v[YG].mul(v[MG])).out;
                let gv = clamp_wide(t, rg, &v[GC..GC + 4], v[GF], fb::GELU_IN_MAX);
                // GELU as tensor-full's `Mlp` has it: the branch -1, 0 or 1; on 0 the table, on 1 64 g, on -1 zero.
                let br = v[BR];
                flag(t, br);
                let b2 = br.mul(br);
                t.look(Table::Gelu, b2.sub(Gl2::ONE), &[gv.add(c(half_gelu)), v[GV]]);
                t.exception(b2, br.mul(gv).sub(c(half_gelu)).sub(b2.sub(br).mul(half())));
                let gelu = Gl2::ONE.sub(b2).mul(v[GV]).add(b2.add(br).mul(c(32)).mul(gv));
                let ru = round(t, &v[UU..UU + 5], &row13(v, GN), v[YU].mul(v[MU])).out;
                let up = clamp_wide(t, ru, &v[UC..UC + 4], v[UF], g::UP_MAX);
                let hid = round(t, &v[UH..UH + 5], &fixed_row(g::HID_SHIFT), gelu.mul(up)).out;
                quantise(t, hid, &v[UQ..UQ + 5], &row13(v, GQ), v[CELL], v[F], v[MARK], v[MV], bits);
            }
        }
    }
}

/// One half in the field.
#[inline(always)]
fn half() -> Gl2 {
    crate::circuit::half()
}

/// The table each lookup of a kind goes to, as a check that the kinds are what the docs say.
pub fn tables(k: Kind, inputs: usize) -> alloc::vec::Vec<Table> {
    shape(&k, inputs).tables
}

/// The values of a shift's row for a fixed shift, as the small table has them.
pub fn fixed_row(s: u32) -> Row {
    fb::fixed_row(s)
}

/// The number of a shift row's values.
pub const SHIFT_ROW: usize = ROW;
