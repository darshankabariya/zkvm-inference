//! The relations of the whole model's domains: a block's, as tensor-full's `block::Kind` writes them
//! (milestone M17, unchanged), and the two that only the whole model has, the embedding and the logits with
//! the arg-max (`SPEC-0003`, sections 4.2, 4.9 and 4.10).
//!
//! | Domain | Indices | Cells an index | What it shows |
//! |---|---|---|---|
//! | `embed` | `(j, t)` | 10 | `rshr(HEAD_W[k][j] EMB_M[k] EMB_C[j], EMB_K) + WPE[t][j]`, `k` the token at `t`, and its clamp to the residual's bound |
//! | `logits` | `(v, t')` | 10 | the head's rounding, the clamp of a logit to 32 bits, and that the reply's token at `t'` is the arg-max: the first of the largest |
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
use tensor_full::block::{self as fb, ROW};
use tensor_full::circuit::Table;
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
    pub const INPUTS: usize = 27;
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
}

#[inline(always)]
fn row13(v: &[Gl2], at: usize) -> Row {
    core::array::from_fn(|k| v[at + k])
}

const TWO31: u64 = 1 << 31;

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
