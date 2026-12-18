//! The decoders whose queries and keys are rotated (milestone M29; docs/07-stage4-build-b.md, sections 3 and 15):
//! their template and `R`'s layout. Gemma 3 with `SPEC-0004`'s integers (`intgemma3-v1`): RMSNorm with its gain
//! plus one, the norms on the queries and keys, the rotation with a base for the global layers and one for the
//! local ones, a sliding window in the local layers, grouped keys and values, a head's size apart from the width,
//! no learned positions and no biases, the embedding scaled and biased, a norm after each half block, the gated
//! MLP with GELU. GPT-2's template ([`crate::gpt2`]) is left as it was: its statement is the one before the
//! library, digest for digest.
//!
//! **The request.** As GPT-2's: `P + R = T = 2^log_t`, `R = 2^log_r` ([`crate::gpt2::Dims`]).
//!
//! **A head's entries.** Entry `c` of a head of `d_head` (even) is `c = b half + i`, `half = d_head / 2`: the
//! rotation turns the pair `(c, c + half)` by one angle. Every domain over a head's entries is indexed by `(i, b)`,
//! `i` over `ceil(log2(half))` variables (cut into boxes by `half`'s binary digits), `b` the variable above: a
//! head's size need not be a power of two, and the rotation reads an entry's partner at a fixed bit.
//!
//! | Part | Domains, in order | Products |
//! |---|---|---|
//! | the embedding | `emb row`, `embed` `(j, t)` | `HEAD_W[k][j]`, `EMB_M[k]`, each with the token's indicator |
//! | block `l` | `n1 rows` `(t)`, `n1` `(j, t)`; `q` `(i, b, t, h)`, `q rows` `(t, h)`, `q shifts` `(h)`, `q rot` `(i, t, h, b)`; the same of `k` over the key-value heads `g`; `v` `(i, b, g, t)`; `heads` `(h)`, `scores` `(j, r, h)`, `score rows` `(r, h)`, `mix` `(i, b, h, t)`, `mix rows` `(t)`; `r1` `(j, t)`, `r1 rows` `(t)`; `n3 rows`, `n3`; `mlp` `(i, t)`, `mlp rows` `(t)`; `r2` `(j, t)`, `r2 rows` `(t)` | the queries, keys and values (three, `ATTN_W`'s parts), `ATTN_M`'s query and key parts at their domains' indices (two, of no summed variable: [`crate::ops::linear::view`]), the scores (batched over the heads, a key head shared by `heads / kv_heads`), the weights times the values, `PROJ_W`, `FC_W`'s two halves, `MPROJ_W` |
//! | the head | `head rows` `(t')`, `fln` `(j, t')`, `logits` `(v, t')` | the residual at `t' + P - 1` (with the shift of positions), the head's product, the top logit |
//! | | `exceptions` | |
//!
//! **`R`.** Every array of the weights file (`SPEC-0004`, section 5) in the file's order, each side cut into boxes
//! by its binary digits: the header's 16 words, `EXP`, `GELU`, the rotation's four tables (`ROT_COS[0]`,
//! `ROT_SIN[0]`, `ROT_COS[1]`, `ROT_SIN[1]`, each over `(i, t)`); each block's int32 arrays; the tail's; each
//! block's int8 matrices; `HEAD_W`. `ATTN_M` and `ATTN_W` are three arrays each (the queries', the keys', the
//! values' rows), `FC_M` and `FC_W` two (the halves): the file's rows in order. A matrix is a column over (input,
//! output), the input lowest; a head's rows over `(i, b, h)`. No box passes 2^24, a column of a commitment.
//!
//! **What the description fixes.** The sizes, the window and its layers: `R` holds the header and each block's
//! `LOCAL`, and the rotation's relations hold both to the description ([`crate::kinds::rot`]). The rotation's
//! tables have a row for each position a request may have: `min(context, 2^10)` ([`Sizes::ctx`]); the file must
//! have that many (`SPEC-0004`'s `n_ctx`).
//!
//! **Llama 3 (milestone M30).** The same template proves `SPEC-0005`'s integers (`intllama3-v1`), its form
//! [`Form::Llama3`]: the residual's bound 2^24 - 1, GPT-2's; no norms on the queries and keys, whose domains `q` and
//! `k` are then tensor-full's `Qkv` (product 1's values requantised and clamped to their bound, stored plus it), the
//! rotation's input; one pair of rotation tables for every block and no window; no norm after a half block, the
//! residual's domains tensor-full's `Resid` without a bias; SiLU in the activation's table, by GELU's rule beyond
//! it; and, where the embedding is not tied, its own matrix `EMB_W` after `HEAD_W`. `R` is every array of the file
//! in `SPEC-0005`'s order (section 5.2). The domains `q rows`, `k rows`, `r1 rows` and `r2 rows` are absent
//! ([`NONE`] in [`Places::blocks`]); `n3 rows` and `n3` are the norm before the MLP, the file's `N2`. The header's
//! word 11 is the window in Gemma 3's file and `tied` in Llama 3's: the rotation's relations hold it to the
//! description either way.
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use tensor_full::block::{self as fb, head as head_cols, mix, qkv, qrow, scores, srow};
use tensor_full::small::SMALL_LOG;
use tensor_verify::layout::{ceil_log2, HEIGHT_LOG, RANGE_LOG};

use crate::circuit::*;
use crate::gpt2::{Dims, GRID_LOG, HEADER_LOG};
use crate::kinds::{emb, gated, logits, nel, nrow, post, qk, rot, strow, Kind};
use tensor_full::block::resid;
use crate::ops::{attention, embedding, gated as gated_op, head, linear, own, residual, rmsnorm, rotation, B};

/// The semantics identifier of the claim (`SPEC-0004`).
pub const SEMANTICS: &[u8] = b"intgemma3-v1";
/// The semantics identifier of the claim of Llama 3's integers (`SPEC-0005`, milestone M30).
pub const LLAMA3_SEMANTICS: &[u8] = b"intllama3-v1";
/// The header's word of the window (`SPEC-0004`, section 5.1: byte 44), which is `tied` in `SPEC-0005`'s.
pub const WINDOW_WORD: usize = 11;
/// The place of a domain, a product or an array that a form does not have.
pub const NONE: usize = usize::MAX;

/// The integers of a model of this template: Gemma 3's (`SPEC-0004`, milestone M29) or Llama 3's (`SPEC-0005`,
/// milestone M30), whose embedding reads `HEAD_W` where it is tied and its own matrix `EMB_W` where not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Gemma3,
    Llama3 { tied: bool },
}

/// A model's sizes as the statement depends on them: its description's, which the weights file's header and each
/// block's `LOCAL` must be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    pub n_layer: usize,
    /// `n_embd`; the query heads and the key-value heads; a head's size; `d_mlp`; the vocabulary.
    pub d: usize,
    pub heads: usize,
    pub kv_heads: usize,
    pub dh: usize,
    pub f: usize,
    pub vocab: usize,
    /// The model's context (its description's): the rotation's tables have [`Sizes::ctx`] rows.
    pub context: usize,
    /// The entries of `EXP`; log2 of those of `GELU`.
    pub n_exp: usize,
    pub gelu_log: u32,
    /// The window of the local blocks, and the local blocks: bit `l` for block `l`. Both 0 for Llama 3.
    pub window: usize,
    pub local: u64,
    /// Gemma 3's integers or Llama 3's.
    pub form: Form,
}

impl Sizes {
    /// Whether the model has Llama 3's integers (milestone M30).
    pub fn llama(&self) -> bool {
        matches!(self.form, Form::Llama3 { .. })
    }
    /// Whether the embedding reads `HEAD_W`: always for Gemma 3.
    pub fn tied(&self) -> bool {
        !matches!(self.form, Form::Llama3 { tied: false })
    }
    /// The semantics identifier of a claim of the model.
    pub fn semantics(&self) -> &'static [u8] {
        if self.llama() {
            LLAMA3_SEMANTICS
        } else {
            SEMANTICS
        }
    }
    /// The residual's bound: 2^26 - 1 for Gemma 3 (`SPEC-0004`), 2^24 - 1 for Llama 3 (`SPEC-0005`, GPT-2's).
    pub fn res_max(&self) -> u64 {
        if self.llama() {
            fb::RES_MAX
        } else {
            crate::kinds::g::RES_MAX
        }
    }
    /// The header's word 11 as the description gives it: Gemma 3's window, Llama 3's `tied`.
    pub fn word11(&self) -> u64 {
        match self.form {
            Form::Gemma3 => self.window as u64,
            Form::Llama3 { tied } => tied as u64,
        }
    }
    /// The rows of the rotation's tables: a row for each position a request may have.
    pub fn ctx(&self) -> usize {
        self.context.min(1 << fb::MAX_LOG_T)
    }
    pub fn half(&self) -> usize {
        self.dh / 2
    }
    pub fn d_log(&self) -> u32 {
        ceil_log2(self.d)
    }
    pub fn f_log(&self) -> u32 {
        ceil_log2(self.f)
    }
    pub fn h_log(&self) -> u32 {
        ceil_log2(self.heads)
    }
    pub fn g_log(&self) -> u32 {
        ceil_log2(self.kv_heads)
    }
    /// A head's half: `i`'s variables.
    pub fn hf_log(&self) -> u32 {
        ceil_log2(self.half())
    }
    pub fn v_log(&self) -> u32 {
        ceil_log2(self.vocab)
    }
    pub fn ctx_log(&self) -> u32 {
        ceil_log2(self.ctx())
    }
    pub fn exp_log(&self) -> u32 {
        ceil_log2(self.n_exp)
    }
    pub fn is_local(&self, l: usize) -> bool {
        self.local >> l & 1 == 1
    }
    /// The width of the attention's output, `n_head d_head`.
    pub fn d_att(&self) -> usize {
        self.heads * self.dh
    }
    pub fn bits_d(&self) -> u32 {
        fb::act_bits(self.d)
    }
    pub fn bits_att(&self) -> u32 {
        fb::act_bits(self.d_att())
    }
    pub fn bits_f(&self) -> u32 {
        fb::act_bits(self.f)
    }
    pub fn qk_max(&self) -> u64 {
        (1 << fb::qk_bits(self.dh)) - 1
    }
    pub fn half_gelu(&self) -> u64 {
        1 << (self.gelu_log - 1)
    }
    /// The most positions a proof may have: 2^this.
    pub fn max_log_t(&self) -> u32 {
        usize::BITS - 1 - self.ctx().leading_zeros()
    }
    /// Whether the sizes are those the statement takes: what the guest checks of a description's sizes, and what
    /// [`Sizes::check`] asserts. crates/gemma3's own bounds (`SPEC-0004`, section 5.1) where they are smaller: a
    /// row's sum of squares of values within 2^26 is then below 2^63, an integer in the field. The context bounds
    /// only the positions a request may have and the rotation's tables, which take `min(context, 2^10)` rows: its
    /// bound is the description's integers' (nine digits). Llama 3's width is bounded by 4,096 (Llama 3.1 8B's): a
    /// row's sum of squares of values within 2^24 is then below 2^60; it has no window. Each form's width keeps the
    /// relation of RMSNorm's quotient the integer one: `n 2^q <= p` for its quotient's bits `q`
    /// ([`crate::kinds::rms::q2_bits`]: 52 for Gemma 3's form, 48 for Llama 3's; model/norm_ranges.py).
    pub fn in_range(&self) -> bool {
        let pow2 = |v: usize| v.is_power_of_two();
        let form = match self.form {
            Form::Gemma3 => (1..=2048).contains(&self.d) && (1..=65536).contains(&self.window),
            Form::Llama3 { .. } => (1..=4096).contains(&self.d) && self.window == 0 && self.local == 0,
        };
        (1..=64).contains(&self.n_layer)
            && form
            && pow2(self.heads)
            && self.heads <= 64
            && pow2(self.kv_heads)
            && self.kv_heads <= self.heads
            && (2..=2048).contains(&self.dh)
            && self.dh % 2 == 0
            && self.heads * self.dh <= 4096
            && (1..=16384).contains(&self.f)
            && (1..=1 << 24).contains(&self.vocab)
            && (2..1 << 30).contains(&self.context)
            && (1..1 << 17).contains(&self.n_exp)
            && (1..=16).contains(&self.gelu_log)
            && (self.n_layer == 64 || self.local >> self.n_layer == 0)
    }
    pub fn check(&self) {
        assert!(self.in_range(), "the sizes of a model");
    }
    /// The commitment's identifier (`SPEC-0001`, section 10, `id`): its parameters and the layout of `R`.
    pub fn id(&self) -> Vec<u8> {
        if let Form::Llama3 { tied } = self.form {
            return format!(
                "zkvm-inference build-b m30-llama3 v1: Goldilocks, rate 1/2, columns of at most 2^24, rows SHA-256, tree \
and transcript SP1 6.10.0 Poseidon2; R: every array of an intllama3 v1 weights file with n_layer {}, n_head {}, \
n_kv_head {}, d_head {}, n_embd {}, n_ctx {}, vocab {}, d_mlp {}, tied {}, n_exp {}, n_silu {}, each side cut into \
boxes by its binary digits, in the order of tensor_model::rotary::weights",
                self.n_layer,
                self.heads,
                self.kv_heads,
                self.dh,
                self.d,
                self.ctx(),
                self.vocab,
                self.f,
                tied as u32,
                self.n_exp,
                1u64 << self.gelu_log
            )
            .into_bytes();
        }
        format!(
            "zkvm-inference build-b m29-rotary v1: Goldilocks, rate 1/2, columns of at most 2^24, rows SHA-256, tree and \
transcript SP1 6.10.0 Poseidon2; R: every array of an intgemma3 v1 weights file with n_layer {}, n_head {}, n_kv_head {}, \
d_head {}, n_embd {}, n_ctx {}, vocab {}, d_mlp {}, window {}, local blocks {:#x}, n_exp {}, n_gelu {}, each side cut into \
boxes by its binary digits, in the order of tensor_model::rotary::weights",
            self.n_layer,
            self.heads,
            self.kv_heads,
            self.dh,
            self.d,
            self.ctx(),
            self.vocab,
            self.f,
            self.window,
            self.local,
            self.n_exp,
            1u64 << self.gelu_log
        )
        .into_bytes()
    }
}

/// The size in bytes of the weights file of a model of sizes `s` (`SPEC-0004`, section 5; `SPEC-0005`, section 5.2):
/// its header, the int32 arrays, the int8 matrices.
pub fn file_bytes(s: &Sizes) -> u64 {
    let (d, dh, f, h, g, v) = (s.d as u64, s.dh as u64, s.f as u64, s.heads as u64, s.kv_heads as u64, s.vocab as u64);
    let r1 = (h + 2 * g) * dh;
    if s.llama() {
        let (l, ctx) = (s.n_layer as u64, s.ctx() as u64);
        let n32 = s.n_exp as u64 + (1u64 << s.gelu_log) + ctx * dh + l * (r1 + 2 * f + 4 * d + 3 * h + g + 6) + 3 * d + 2 * v + 3;
        let n8 = l * (r1 * d + d * h * dh + 3 * d * f) + (2 - s.tied() as u64) * v * d;
        return 64 + 4 * n32 + n8;
    }
    let block = 1 + (1 + d) + 1 + r1 + (1 + dh) + h + (1 + dh) + g + 2 * h + 1 + d + 2 * (1 + d) + 1 + 2 * f + 1 + d + (1 + d);
    let tail = (1 + d) + 1 + v + 1 + v + 2 * d;
    let int32 = s.n_exp as u64 + (1u64 << s.gelu_log) + 4 * s.ctx() as u64 * (dh / 2) + s.n_layer as u64 * block + tail;
    let int8 = s.n_layer as u64 * (r1 * d + d * h * dh + 2 * f * d + d * f) + v * d;
    64 + 4 * int32 + int8
}

/// A request's sizes, checked against a model's.
pub fn check_dims(dims: &Dims, s: &Sizes) {
    assert!(dims.log_t >= 1 && dims.log_t <= s.max_log_t(), "from 2 positions to the model's most");
    assert!(dims.log_r < dims.log_t, "a prompt of at least one token");
    assert!(dims.log_e <= 20, "at most 2^20 exceptions");
}

/// A block's arrays in `R`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WLayer {
    pub local: usize,
    pub n1_eps: usize,
    pub n1_g: usize,
    pub attn_k: usize,
    pub attn_m_q: usize,
    pub attn_m_k: usize,
    pub attn_m_v: usize,
    pub qn_eps: usize,
    pub qn_g: usize,
    pub q_shift: usize,
    pub kn_eps: usize,
    pub kn_g: usize,
    pub k_shift: usize,
    pub score_m: usize,
    pub score_k: usize,
    pub proj_k: usize,
    pub proj_m: usize,
    pub n2_eps: usize,
    pub n2_g: usize,
    pub n3_eps: usize,
    pub n3_g: usize,
    pub fc_k: usize,
    pub fc_m_g: usize,
    pub fc_m_u: usize,
    pub mproj_k: usize,
    pub mproj_m: usize,
    pub n4_eps: usize,
    pub n4_g: usize,
    pub attn_w_q: usize,
    pub attn_w_k: usize,
    pub attn_w_v: usize,
    pub proj_w: usize,
    pub fc_w_g: usize,
    pub fc_w_u: usize,
    pub mproj_w: usize,
}

/// The arrays of `R`, each a column of [`Circuit::wcols`].
#[derive(Clone, Debug, Default)]
pub struct WAt {
    pub header: usize,
    pub exp: usize,
    pub gelu: usize,
    /// `ROT_COS[c]` and `ROT_SIN[c]`: `c` 1 for the local blocks.
    pub rot_cos: [usize; 2],
    pub rot_sin: [usize; 2],
    pub layers: Vec<WLayer>,
    pub nf_eps: usize,
    pub nf_g: usize,
    pub head_k: usize,
    pub head_m: usize,
    pub emb_k: usize,
    pub emb_m: usize,
    pub emb_c: usize,
    pub emb_b: usize,
    pub head_w: usize,
    /// Llama 3's `EMB_W` where the embedding is not tied; [`NONE`] otherwise.
    pub emb_w: usize,
}

/// A block's domains, in order.
pub mod rd {
    pub const N1R: usize = 0;
    pub const N1: usize = 1;
    pub const Q: usize = 2;
    pub const QR: usize = 3;
    pub const QS: usize = 4;
    pub const QROT: usize = 5;
    pub const K: usize = 6;
    pub const KR: usize = 7;
    pub const KS: usize = 8;
    pub const KROT: usize = 9;
    pub const V: usize = 10;
    pub const HEADS: usize = 11;
    pub const SCORES: usize = 12;
    pub const SROW: usize = 13;
    pub const MIX: usize = 14;
    pub const MIXR: usize = 15;
    pub const R1: usize = 16;
    pub const R1R: usize = 17;
    pub const N3R: usize = 18;
    pub const N3: usize = 19;
    pub const MLP: usize = 20;
    pub const MLPR: usize = 21;
    pub const R2: usize = 22;
    pub const R2R: usize = 23;
    pub const COUNT: usize = 24;
    pub const NAMES: [&str; COUNT] = [
        "n1 rows", "n1", "q", "q rows", "q shifts", "q rot", "k", "k rows", "k shifts", "k rot", "v", "heads", "scores", "score rows",
        "mix", "mix rows", "r1", "r1 rows", "n3 rows", "n3", "mlp", "mlp rows", "r2", "r2 rows",
    ];
}

/// A block's products, in order.
pub mod rp {
    pub const Q: usize = 0;
    pub const K: usize = 1;
    pub const V: usize = 2;
    /// `ATTN_M`'s query and key parts at the indices of `q` and `k`.
    pub const MQ: usize = 3;
    pub const MK: usize = 4;
    pub const SCORES: usize = 5;
    pub const MIX: usize = 6;
    pub const PROJ: usize = 7;
    pub const GATE: usize = 8;
    pub const UP: usize = 9;
    pub const MPROJ: usize = 10;
    pub const COUNT: usize = 11;
}

/// Where each domain and product is.
#[derive(Clone, Debug, Default)]
pub struct Places {
    pub emb_row: usize,
    pub embed: usize,
    /// Each block's domains, in the order of [`rd`].
    pub blocks: Vec<[usize; rd::COUNT]>,
    pub hrows: usize,
    pub fln: usize,
    pub logits: usize,
    pub exc: usize,
    /// The products: the embedding's two, each block's ([`rp`]), the head's three.
    pub y1: usize,
    pub y2: usize,
    pub bprod: Vec<[usize; rp::COUNT]>,
    pub ysh: usize,
    pub head: usize,
    pub top: usize,
}

/// The whole model: its circuit, and where each part of it is.
pub struct Model {
    pub sizes: Sizes,
    pub dims: Dims,
    pub circuit: Circuit<Kind>,
    pub w: WAt,
    pub at: Places,
    /// Each domain's own columns, in the order of its kind's column module.
    pub cols: Vec<Vec<usize>>,
    /// Each block's column of the rows' largest scores.
    pub zmax: Vec<usize>,
    pub counts: [usize; 5],
}

/// `R`'s arrays, in the file's order.
pub fn weights(b: &mut B, s: &Sizes) -> WAt {
    if s.llama() {
        return llama_weights(b, s);
    }
    let (dl, fl, hl, gl, vl, cl) = (s.d_log(), s.f_log(), s.h_log(), s.g_log(), s.v_log(), s.ctx_log());
    let hf = s.hf_log();
    let ci = hf + 1;
    let side_d = |lo: u32| Side::of(lo, s.d);
    let side_f = |lo: u32| Side::of(lo, s.f);
    let side_i = |lo: u32| Side::of(lo, s.half());
    let side_h = |lo: u32| Side::of(lo, s.heads);
    let side_g = |lo: u32| Side::of(lo, s.kv_heads);
    let mut w = WAt { header: b.wcol("header", HEADER_LOG, &[]), ..Default::default() };
    w.exp = b.wcol("EXP", s.exp_log(), &[Side::of(0, s.n_exp)]);
    w.gelu = b.wcol("GELU", s.gelu_log, &[]);
    for c in 0..2 {
        w.rot_cos[c] = b.wcol("ROT_COS", hf + cl, &[side_i(0), Side::of(hf, s.ctx())]);
        w.rot_sin[c] = b.wcol("ROT_SIN", hf + cl, &[side_i(0), Side::of(hf, s.ctx())]);
    }
    let mut layers = vec![WLayer::default(); s.n_layer];
    for l in layers.iter_mut() {
        l.local = b.wcol("LOCAL", 0, &[]);
        l.n1_eps = b.wcol("N1_EPS", 0, &[]);
        l.n1_g = b.wcol("N1_G", dl, &[side_d(0)]);
        l.attn_k = b.wcol("ATTN_K", 0, &[]);
        l.attn_m_q = b.wcol("ATTN_M", ci + hl, &[side_i(0), side_h(ci)]);
        l.attn_m_k = b.wcol("ATTN_M", ci + gl, &[side_i(0), side_g(ci)]);
        l.attn_m_v = b.wcol("ATTN_M", ci + gl, &[side_i(0), side_g(ci)]);
        l.qn_eps = b.wcol("QN_EPS", 0, &[]);
        l.qn_g = b.wcol("QN_G", ci, &[side_i(0)]);
        l.q_shift = b.wcol("Q_SHIFT", hl, &[side_h(0)]);
        l.kn_eps = b.wcol("KN_EPS", 0, &[]);
        l.kn_g = b.wcol("KN_G", ci, &[side_i(0)]);
        l.k_shift = b.wcol("K_SHIFT", gl, &[side_g(0)]);
        l.score_m = b.wcol("SCORE_M", hl, &[side_h(0)]);
        l.score_k = b.wcol("SCORE_K", hl, &[side_h(0)]);
        l.proj_k = b.wcol("PROJ_K", 0, &[]);
        l.proj_m = b.wcol("PROJ_M", dl, &[side_d(0)]);
        l.n2_eps = b.wcol("N2_EPS", 0, &[]);
        l.n2_g = b.wcol("N2_G", dl, &[side_d(0)]);
        l.n3_eps = b.wcol("N3_EPS", 0, &[]);
        l.n3_g = b.wcol("N3_G", dl, &[side_d(0)]);
        l.fc_k = b.wcol("FC_K", 0, &[]);
        l.fc_m_g = b.wcol("FC_M", fl, &[side_f(0)]);
        l.fc_m_u = b.wcol("FC_M", fl, &[side_f(0)]);
        l.mproj_k = b.wcol("MPROJ_K", 0, &[]);
        l.mproj_m = b.wcol("MPROJ_M", dl, &[side_d(0)]);
        l.n4_eps = b.wcol("N4_EPS", 0, &[]);
        l.n4_g = b.wcol("N4_G", dl, &[side_d(0)]);
    }
    w.nf_eps = b.wcol("NF_EPS", 0, &[]);
    w.nf_g = b.wcol("NF_G", dl, &[side_d(0)]);
    w.head_k = b.wcol("HEAD_K", 0, &[]);
    w.head_m = b.wcol("HEAD_M", vl, &[Side::of(0, s.vocab)]);
    w.emb_k = b.wcol("EMB_K", 0, &[]);
    w.emb_m = b.wcol("EMB_M", vl, &[Side::of(0, s.vocab)]);
    w.emb_c = b.wcol("EMB_C", dl, &[side_d(0)]);
    w.emb_b = b.wcol("EMB_B", dl, &[side_d(0)]);
    for l in layers.iter_mut() {
        l.attn_w_q = b.wcol("ATTN_W", dl + ci + hl, &[side_d(0), side_i(dl), side_h(dl + ci)]);
        l.attn_w_k = b.wcol("ATTN_W", dl + ci + gl, &[side_d(0), side_i(dl), side_g(dl + ci)]);
        l.attn_w_v = b.wcol("ATTN_W", dl + ci + gl, &[side_d(0), side_i(dl), side_g(dl + ci)]);
        l.proj_w = b.wcol("PROJ_W", ci + hl + dl, &[side_i(0), side_h(ci), side_d(ci + hl)]);
        l.fc_w_g = b.wcol("FC_W", dl + fl, &[side_d(0), side_f(dl)]);
        l.fc_w_u = b.wcol("FC_W", dl + fl, &[side_d(0), side_f(dl)]);
        l.mproj_w = b.wcol("MPROJ_W", fl + dl, &[side_f(0), side_d(fl)]);
    }
    w.head_w = b.wcol("HEAD_W", dl + vl, &[side_d(0), Side::of(dl, s.vocab)]);
    w.emb_w = NONE;
    w.layers = layers;
    w
}

/// `R`'s arrays of a model of Llama 3's integers, in the file's order (`SPEC-0005`, section 5.2): no `LOCAL`, no
/// norms on the queries and keys or after a half block, one pair of rotation tables, `EMB_W` where it is not tied.
/// The arrays it does not have are [`NONE`].
fn llama_weights(b: &mut B, s: &Sizes) -> WAt {
    let (dl, fl, hl, gl, vl, cl) = (s.d_log(), s.f_log(), s.h_log(), s.g_log(), s.v_log(), s.ctx_log());
    let hf = s.hf_log();
    let ci = hf + 1;
    let side_d = |lo: u32| Side::of(lo, s.d);
    let side_f = |lo: u32| Side::of(lo, s.f);
    let side_i = |lo: u32| Side::of(lo, s.half());
    let side_h = |lo: u32| Side::of(lo, s.heads);
    let side_g = |lo: u32| Side::of(lo, s.kv_heads);
    let mut w = WAt { header: b.wcol("header", HEADER_LOG, &[]), ..Default::default() };
    w.exp = b.wcol("EXP", s.exp_log(), &[Side::of(0, s.n_exp)]);
    w.gelu = b.wcol("SILU", s.gelu_log, &[]);
    w.rot_cos = [b.wcol("ROT_COS", hf + cl, &[side_i(0), Side::of(hf, s.ctx())]), NONE];
    w.rot_sin = [b.wcol("ROT_SIN", hf + cl, &[side_i(0), Side::of(hf, s.ctx())]), NONE];
    let none = WLayer {
        local: NONE,
        n1_eps: NONE,
        n1_g: NONE,
        attn_k: NONE,
        attn_m_q: NONE,
        attn_m_k: NONE,
        attn_m_v: NONE,
        qn_eps: NONE,
        qn_g: NONE,
        q_shift: NONE,
        kn_eps: NONE,
        kn_g: NONE,
        k_shift: NONE,
        score_m: NONE,
        score_k: NONE,
        proj_k: NONE,
        proj_m: NONE,
        n2_eps: NONE,
        n2_g: NONE,
        n3_eps: NONE,
        n3_g: NONE,
        fc_k: NONE,
        fc_m_g: NONE,
        fc_m_u: NONE,
        mproj_k: NONE,
        mproj_m: NONE,
        n4_eps: NONE,
        n4_g: NONE,
        attn_w_q: NONE,
        attn_w_k: NONE,
        attn_w_v: NONE,
        proj_w: NONE,
        fc_w_g: NONE,
        fc_w_u: NONE,
        mproj_w: NONE,
    };
    let mut layers = vec![none; s.n_layer];
    for l in layers.iter_mut() {
        l.n1_eps = b.wcol("N1_EPS", 0, &[]);
        l.n1_g = b.wcol("N1_G", dl, &[side_d(0)]);
        l.attn_k = b.wcol("ATTN_K", 0, &[]);
        l.attn_m_q = b.wcol("ATTN_M", ci + hl, &[side_i(0), side_h(ci)]);
        l.attn_m_k = b.wcol("ATTN_M", ci + gl, &[side_i(0), side_g(ci)]);
        l.attn_m_v = b.wcol("ATTN_M", ci + gl, &[side_i(0), side_g(ci)]);
        l.q_shift = b.wcol("Q_SHIFT", hl, &[side_h(0)]);
        l.k_shift = b.wcol("K_SHIFT", gl, &[side_g(0)]);
        l.score_m = b.wcol("SCORE_M", hl, &[side_h(0)]);
        l.score_k = b.wcol("SCORE_K", hl, &[side_h(0)]);
        l.proj_k = b.wcol("PROJ_K", 0, &[]);
        l.proj_m = b.wcol("PROJ_M", dl, &[side_d(0)]);
        l.n2_eps = b.wcol("N2_EPS", 0, &[]);
        l.n2_g = b.wcol("N2_G", dl, &[side_d(0)]);
        l.fc_k = b.wcol("FC_K", 0, &[]);
        l.fc_m_g = b.wcol("FC_M", fl, &[side_f(0)]);
        l.fc_m_u = b.wcol("FC_M", fl, &[side_f(0)]);
        l.mproj_k = b.wcol("MPROJ_K", 0, &[]);
        l.mproj_m = b.wcol("MPROJ_M", dl, &[side_d(0)]);
    }
    w.nf_eps = b.wcol("NF_EPS", 0, &[]);
    w.nf_g = b.wcol("NF_G", dl, &[side_d(0)]);
    w.head_k = b.wcol("HEAD_K", 0, &[]);
    w.head_m = b.wcol("HEAD_M", vl, &[Side::of(0, s.vocab)]);
    w.emb_k = b.wcol("EMB_K", 0, &[]);
    w.emb_m = b.wcol("EMB_M", vl, &[Side::of(0, s.vocab)]);
    w.emb_c = b.wcol("EMB_C", dl, &[side_d(0)]);
    w.emb_b = b.wcol("EMB_B", dl, &[side_d(0)]);
    for l in layers.iter_mut() {
        l.attn_w_q = b.wcol("ATTN_W", dl + ci + hl, &[side_d(0), side_i(dl), side_h(dl + ci)]);
        l.attn_w_k = b.wcol("ATTN_W", dl + ci + gl, &[side_d(0), side_i(dl), side_g(dl + ci)]);
        l.attn_w_v = b.wcol("ATTN_W", dl + ci + gl, &[side_d(0), side_i(dl), side_g(dl + ci)]);
        l.proj_w = b.wcol("PROJ_W", ci + hl + dl, &[side_i(0), side_h(ci), side_d(ci + hl)]);
        l.fc_w_g = b.wcol("FC_W", dl + fl, &[side_d(0), side_f(dl)]);
        l.fc_w_u = b.wcol("FC_W", dl + fl, &[side_d(0), side_f(dl)]);
        l.mproj_w = b.wcol("MPROJ_W", fl + dl, &[side_f(0), side_d(fl)]);
    }
    w.head_w = b.wcol("HEAD_W", dl + vl, &[side_d(0), Side::of(dl, s.vocab)]);
    w.emb_w = if s.tied() { NONE } else { b.wcol("EMB_W", dl + vl, &[side_d(0), Side::of(dl, s.vocab)]) };
    w.layers = layers;
    w
}

/// `R`'s layout alone, from a model's sizes: what `tensor model-root` commits.
pub fn weights_circuit(s: &Sizes) -> (Vec<SegSpec>, Vec<Col>, WAt) {
    s.check();
    let mut b = B { cap: Some(HEIGHT_LOG), ..B::default() };
    let w = weights(&mut b, s);
    (b.wsegs, b.wcols, w)
}

/// The statement as the modules build it for this template: the sizes and their logarithms, the columns, the
/// domains and the products so far (as [`crate::ops::Cx`] for GPT-2's).
pub struct Rx {
    pub s: Sizes,
    pub dims: Dims,
    pub b: B,
    pub w: WAt,
    pub cols: Vec<Vec<usize>>,
    pub at: Places,
    pub zmax: Vec<usize>,
    pub counts: [usize; 5],
    pub domains: Vec<Domain<Kind>>,
    pub products: Vec<Product>,
    pub np: usize,
    pub lt: u32,
    pub lr: u32,
    pub le: u32,
    pub dl: u32,
    pub fl: u32,
    pub hl: u32,
    pub gl: u32,
    pub vl: u32,
    /// `i`'s variables, and a head's entry `(i, b)`'s.
    pub hf: u32,
    pub ci: u32,
    /// `(i, b, h)`: the attention's output.
    pub al: u32,
    /// `(j, t)`, `(i, t)` of the MLP, `(j, r, h)`, `(r, h)`, `(j, t')`, `(v, t')`.
    pub el: u32,
    pub ml: u32,
    pub sl: u32,
    pub rl: u32,
    pub hrl: u32,
    pub vrl: u32,
    /// The causal squares' sides, and the boxes of the scores.
    pub sq: [Side; 2],
    pub in_sq: Vec<(Pub, Vec<At>)>,
}

impl Rx {
    pub fn new(s: Sizes, dims: Dims) -> Rx {
        s.check();
        check_dims(&dims, &s);
        let (lt, lr, le) = (dims.log_t, dims.log_r, dims.log_e);
        let (dl, fl, hl, gl, vl, hf) = (s.d_log(), s.f_log(), s.h_log(), s.g_log(), s.v_log(), s.hf_log());
        // A box is at most a column of a commitment: Gemma 3's vocabulary of 2^18 makes boxes of 2^27 in HEAD_W,
        // and of more than 2^24 in the logits from 128 reply tokens (milestone M29).
        let mut b = B { cap: Some(HEIGHT_LOG), ..B::default() };
        let w = weights(&mut b, &s);
        let g = lt.min(GRID_LOG);
        let j_hi: Vec<u32> = (lt - g..lt).collect();
        let r_hi: Vec<u32> = (2 * lt - g..2 * lt).collect();
        let sl = 2 * lt + hl;
        let sq = [Side::squares(&j_hi, &r_hi), Side::of(2 * lt, s.heads)];
        let mut causal_map = j_hi.iter().map(|&k| At::V(k)).collect::<Vec<_>>();
        causal_map.extend(r_hi.iter().map(|&k| At::V(k)));
        let mut in_sq = vec![(Pub::Below(s.heads as u64), span(2 * lt, sl))];
        if g > 0 {
            in_sq.insert(0, (Pub::Causal, causal_map));
        }
        let ci = hf + 1;
        Rx {
            s,
            dims,
            b,
            w,
            cols: Vec::new(),
            at: Places::default(),
            zmax: Vec::new(),
            counts: [0; 5],
            domains: Vec::new(),
            products: Vec::new(),
            np: 0,
            lt,
            lr,
            le,
            dl,
            fl,
            hl,
            gl,
            vl,
            hf,
            ci,
            al: ci + hl,
            el: dl + lt,
            ml: fl + lt,
            sl,
            rl: lt + hl,
            hrl: dl + lr,
            vrl: vl + lr,
            sq,
            in_sq,
        }
    }

    /// A domain of `count` columns, each of 2^`n` cells cut by `sides`.
    pub fn dom(&mut self, name: &'static str, n: u32, sides: &[Side], count: usize) -> usize {
        let c = self.b.ccols(name, n, sides, count);
        self.cols.push(c);
        self.cols.len() - 1
    }

    /// The columns of block `l`'s domain `k` (of [`rd`]).
    pub fn c(&self, l: usize, k: usize) -> &[usize] {
        &self.cols[self.at.blocks[l][k]]
    }

    /// A domain's relations and inputs, in the order of its columns.
    pub fn add(&mut self, name: &'static str, n: u32, degree: u32, kind: Kind, inputs: Vec<Src>, inside: Vec<(Pub, Vec<At>)>) {
        self.domains.push(Domain { name, n, degree, inputs, kind, inside });
    }

    /// The next product's place.
    pub fn place(&mut self) -> usize {
        self.np += 1;
        self.np - 1
    }

    /// The boxes of the entries `0..n` of the variables from `lo`: none when `n` is a power of two.
    pub fn below(&self, lo: u32, n: usize) -> Vec<(Pub, Vec<At>)> {
        if n.is_power_of_two() {
            Vec::new()
        } else {
            vec![(Pub::Below(n as u64), span(lo, lo + ceil_log2(n)))]
        }
    }

    /// The boxes of a domain over a head's entries `(i, b)` from variable 0 and the heads `n` from `lo`.
    pub fn in_heads(&self, lo: u32, n: usize) -> Vec<(Pub, Vec<At>)> {
        let mut v = self.below(0, self.s.half());
        v.extend(self.below(lo, n));
        v
    }

    /// The tables' own columns: the exceptions' domain, and each table's count.
    pub fn tables_cols(&mut self) {
        let rows: [Side; 0] = [];
        self.at.exc = self.dom("exceptions", self.le, &rows, fb::exc::COLS);
        self.counts = [
            self.b.ccol("count range", RANGE_LOG, &rows),
            self.b.ccol("count GELU", self.s.gelu_log, &rows),
            self.b.ccol("count exceptions", self.le, &rows),
            self.b.ccol("count small", SMALL_LOG, &rows),
            self.b.ccol("count EXP", self.s.exp_log(), &rows),
        ];
    }

    /// The exceptions' domain: each exception found, below 2^63.
    pub fn tables_domain(&mut self) {
        let i = own(&self.cols[self.at.exc], self.le);
        self.add("exceptions", self.le, 2, Kind::B(fb::Kind::Exc), i, Vec::new());
    }
}

/// The whole model of sizes `s` at the request's sizes `dims`: the template of the decoders with rotated queries
/// and keys, its operations' modules ([`crate::ops`]) called slot after slot, in GPT-2's template's four passes:
/// every committed column, domain by domain; the products' places; each domain's relations and inputs; the
/// products. Llama 3's form (milestone M30) takes the queries and keys before their rotation from [`linear`]
/// instead of [`rmsnorm`], and its residual's domains have no norm.
pub fn model(s: Sizes, dims: Dims) -> Model {
    let mut cx = Rx::new(s, dims);
    let llama = s.llama();

    // 1. Every committed column, domain by domain, in the request's parts (`crate::layout`, milestone M37): the
    // embedding's, each block's from its first norm's rows, the head's from the final norm's rows, the tables'.
    cx.b.part();
    embedding::r_cols(&mut cx);
    for _ in 0..s.n_layer {
        cx.b.part();
        let mut d = [NONE; rd::COUNT];
        rmsnorm::r_cols(&mut cx, &mut d, rd::N1R, rd::N1);
        for keys in [false, true] {
            if llama {
                linear::r_qk_cols(&mut cx, &mut d, keys);
            } else {
                rmsnorm::qk_cols(&mut cx, &mut d, keys);
            }
            rotation::cols(&mut cx, &mut d, keys);
        }
        linear::r_v_cols(&mut cx, &mut d);
        attention::r_cols(&mut cx, &mut d);
        linear::r_rows_cols(&mut cx, &mut d, rd::MIXR);
        residual::r_cols(&mut cx, &mut d, rd::R1, rd::R1R);
        rmsnorm::r_cols(&mut cx, &mut d, rd::N3R, rd::N3);
        gated_op::cols(&mut cx, &mut d);
        linear::r_rows_cols(&mut cx, &mut d, rd::MLPR);
        residual::r_cols(&mut cx, &mut d, rd::R2, rd::R2R);
        cx.at.blocks.push(d);
        attention::r_zmax_col(&mut cx);
    }
    cx.b.part();
    rmsnorm::final_cols(&mut cx);
    head::r_cols(&mut cx);
    cx.b.part();
    cx.tables_cols();

    // 2. The products' places, in order: the embedding's, each block's ([`rp`]), the head's.
    cx.at.y1 = cx.place();
    cx.at.y2 = cx.place();
    for _ in 0..s.n_layer {
        let p: [usize; rp::COUNT] = core::array::from_fn(|_| cx.place());
        cx.at.bprod.push(p);
    }
    cx.at.ysh = cx.place();
    cx.at.head = cx.place();
    cx.at.top = cx.place();

    // 3. Each domain's relations and inputs, in the order of the columns.
    embedding::r_domains(&mut cx);
    let mut x = embedding::r_stream(&cx);
    for l in 0..s.n_layer {
        let wl = cx.w.layers[l];
        rmsnorm::r_block(&mut cx, l, rd::N1R, rd::N1, x, wl.attn_k, wl.n1_g, wl.n1_eps);
        for keys in [false, true] {
            if llama {
                linear::r_qk_domain(&mut cx, l, keys);
            } else {
                rmsnorm::qk_domains(&mut cx, l, keys);
            }
            rotation::domains(&mut cx, l, keys);
        }
        linear::r_v_domain(&mut cx, l);
        attention::r_domains(&mut cx, l);
        let (al, fl) = (cx.al, cx.fl);
        linear::r_rows_domain(&mut cx, l, rd::MIXR, rd::MIX, mix::MARK, mix::MV, al, wl.proj_k, s.bits_att());
        let p = cx.at.bprod[l];
        residual::r_domain(&mut cx, l, rd::R1, rd::R1R, rd::MIXR, p[rp::PROJ], wl.proj_m, wl.n2_g, wl.n2_eps, x);
        let r1 = residual::r_stream(&cx, l, rd::R1);
        // The norm before the MLP: Gemma 3's third, Llama 3's second (its file's `N2`).
        let (g3, e3) = if llama { (wl.n2_g, wl.n2_eps) } else { (wl.n3_g, wl.n3_eps) };
        rmsnorm::r_block(&mut cx, l, rd::N3R, rd::N3, r1, wl.fc_k, g3, e3);
        gated_op::domain(&mut cx, l);
        linear::r_rows_domain(&mut cx, l, rd::MLPR, rd::MLP, gated::MARK, gated::MV, fl, wl.mproj_k, s.bits_f());
        residual::r_domain(&mut cx, l, rd::R2, rd::R2R, rd::MLPR, p[rp::MPROJ], wl.mproj_m, wl.n4_g, wl.n4_eps, r1);
        x = residual::r_stream(&cx, l, rd::R2);
    }
    rmsnorm::final_norm(&mut cx);
    head::r_domains(&mut cx);
    cx.tables_domain();

    // 4. The products, in the order of their places.
    embedding::r_products(&mut cx);
    for l in 0..s.n_layer {
        linear::r_qkv_products(&mut cx, l);
        linear::r_views(&mut cx, l);
        attention::r_products(&mut cx, l);
        linear::r_proj_product(&mut cx, l);
        gated_op::products(&mut cx, l);
        linear::r_mproj_product(&mut cx, l);
    }
    head::r_shift_product(&mut cx);
    head::r_products(&mut cx);
    assert_eq!(cx.products.len(), cx.np, "every product at its place");

    let Rx { b, w, cols, at, zmax, counts, domains, products, .. } = cx;
    assert_eq!(cols.len(), domains.len(), "each domain's columns");
    for (d, c) in cols.iter().enumerate() {
        assert!(c.iter().all(|&k| b.ccols[k].name == domains[d].name), "{}'s columns at its place", domains[d].name);
    }
    let ex = &cols[at.exc];
    let sides = Sides { counts, gelu: w.gelu, exp: w.exp, exc: [ex[0], ex[1], ex[2], ex[3]] };
    let circuit = Circuit { segs: b.segs, parts: b.parts, wsegs: b.wsegs, ccols: b.ccols, wcols: b.wcols, domains, products, sides };
    circuit.check();
    let expect = |d: usize, n: usize| assert_eq!(circuit.domains[d].inputs.len(), n, "the inputs of {}", circuit.domains[d].name);
    expect(at.emb_row, head_cols::INPUTS);
    expect(at.embed, emb::INPUTS);
    // Llama 3's queries and keys are tensor-full's `Qkv`, its residual's domains `Resid`; it has no rows of the norms
    // on the queries and keys or after a half block.
    let (qk_in, res_in, rows_in) = if llama { (qkv::INPUTS, resid::INPUTS, None) } else { (qk::INPUTS, post::INPUTS, Some(strow::INPUTS)) };
    for d in &at.blocks {
        for (k, n) in [
            (rd::N1R, Some(nrow::INPUTS)),
            (rd::N1, Some(nel::INPUTS)),
            (rd::Q, Some(qk_in)),
            (rd::QR, rows_in),
            (rd::QS, Some(head_cols::INPUTS)),
            (rd::QROT, Some(rot::INPUTS)),
            (rd::K, Some(qk_in)),
            (rd::KR, rows_in),
            (rd::KS, Some(head_cols::INPUTS)),
            (rd::KROT, Some(rot::INPUTS)),
            (rd::V, Some(qkv::INPUTS)),
            (rd::HEADS, Some(head_cols::INPUTS)),
            (rd::SCORES, Some(scores::INPUTS)),
            (rd::SROW, Some(srow::INPUTS)),
            (rd::MIX, Some(mix::INPUTS)),
            (rd::MIXR, Some(qrow::INPUTS)),
            (rd::R1, Some(res_in)),
            (rd::R1R, rows_in),
            (rd::N3R, Some(nrow::INPUTS)),
            (rd::N3, Some(nel::INPUTS)),
            (rd::MLP, Some(gated::INPUTS)),
            (rd::MLPR, Some(qrow::INPUTS)),
            (rd::R2, Some(res_in)),
            (rd::R2R, rows_in),
        ] {
            match n {
                Some(n) => expect(d[k], n),
                None => assert_eq!(d[k], NONE, "{} is not Llama 3's", rd::NAMES[k]),
            }
        }
    }
    expect(at.hrows, nrow::INPUTS);
    expect(at.fln, nel::INPUTS);
    expect(at.logits, logits::INPUTS);
    Model { sizes: s, dims, circuit, w, at, cols, zmax, counts }
}

/// Gemma 3 270M's sizes (`descriptions/gemma-3-270m.txt`).
pub const GEMMA3: Sizes = Sizes {
    form: Form::Gemma3,
    n_layer: 18,
    d: 640,
    heads: 4,
    kv_heads: 1,
    dh: 256,
    f: 2048,
    vocab: 262144,
    context: 32768,
    n_exp: 22528,
    gelu_log: 14,
    window: 512,
    local: ((1 << 18) - 1) & !(1 << 5 | 1 << 11 | 1 << 17),
};

/// Llama 3.2 1B's sizes (`descriptions/llama-3.2-1b.txt`, milestone M30): `EXP` of 22,528 entries, `SILU` of 32,768.
pub const LLAMA32_1B: Sizes = Sizes {
    n_layer: 16,
    d: 2048,
    heads: 32,
    kv_heads: 8,
    dh: 64,
    f: 8192,
    vocab: 128256,
    context: 131072,
    n_exp: 22528,
    gelu_log: 15,
    window: 0,
    local: 0,
    form: Form::Llama3 { tied: true },
};

/// Llama 3.1 8B's sizes (`descriptions/llama-3.1-8b.txt`, milestone M31): its embedding untied.
pub const LLAMA31_8B: Sizes = Sizes {
    n_layer: 32,
    d: 4096,
    heads: 32,
    kv_heads: 8,
    dh: 128,
    f: 14336,
    vocab: 128256,
    context: 131072,
    n_exp: 22528,
    gelu_log: 15,
    window: 0,
    local: 0,
    form: Form::Llama3 { tied: false },
};

#[cfg(test)]
mod tests {
    use super::*;

    /// The synthetic models of `tests/fixtures/gemma3-synth-*.bin` (their headers).
    pub const SYNTH_A: Sizes = Sizes { n_layer: 3, d: 16, heads: 2, kv_heads: 1, dh: 8, f: 24, vocab: 64, context: 24, n_exp: 22528, gelu_log: 14, window: 6, local: 0b101, form: Form::Gemma3 };
    pub const SYNTH_B: Sizes = Sizes { n_layer: 3, d: 20, heads: 4, kv_heads: 2, dh: 6, f: 28, vocab: 48, context: 20, n_exp: 22528, gelu_log: 14, window: 4, local: 0b011, form: Form::Gemma3 };
    pub const SYNTH_C: Sizes = Sizes { n_layer: 2, d: 10, heads: 4, kv_heads: 2, dh: 6, f: 14, vocab: 40, context: 16, n_exp: 48, gelu_log: 5, window: 5, local: 0b01, form: Form::Gemma3 };
    /// The synthetic models of `tests/fixtures/llama3-synth-*.bin` (their headers; milestone M30): `b` and `c` untied.
    pub const LSYNTH_A: Sizes = Sizes { n_layer: 3, d: 16, heads: 2, kv_heads: 1, dh: 8, f: 24, vocab: 64, context: 24, n_exp: 22528, gelu_log: 15, window: 0, local: 0, form: Form::Llama3 { tied: true } };
    pub const LSYNTH_B: Sizes = Sizes { n_layer: 3, d: 20, heads: 4, kv_heads: 2, dh: 6, f: 28, vocab: 48, context: 20, n_exp: 22528, gelu_log: 15, window: 0, local: 0, form: Form::Llama3 { tied: false } };
    pub const LSYNTH_C: Sizes = Sizes { n_layer: 2, d: 10, heads: 4, kv_heads: 2, dh: 6, f: 14, vocab: 40, context: 16, n_exp: 48, gelu_log: 5, window: 0, local: 0, form: Form::Llama3 { tied: false } };

    #[test]
    fn the_models_hold_together() {
        for (s, lt, lr) in [
            (SYNTH_A, 4, 3),
            (SYNTH_A, 2, 1),
            (SYNTH_B, 4, 3),
            (SYNTH_B, 1, 0),
            (SYNTH_C, 3, 1),
            (GEMMA3, 5, 4),
            (LSYNTH_A, 4, 3),
            (LSYNTH_B, 1, 0),
            (LSYNTH_C, 3, 1),
            (LLAMA32_1B, 5, 4),
            (LLAMA31_8B, 5, 4),
        ] {
            let m = model(s, Dims { log_t: lt, log_r: lr, log_e: 2 });
            assert_eq!(m.at.blocks.len(), s.n_layer);
            assert_eq!(m.circuit.products.len(), 2 + rp::COUNT * s.n_layer + 3);
        }
    }

    /// The request laid out block by block (milestone M37, `crate::layout`), as GPT-2's template's test: at 512 +
    /// 512 tokens Gemma 3 270M's request takes 353 columns of 2^24, Llama 3.2 1B's 860 and Llama 3.1 8B's 2,446
    /// (335, 847 and 2,440 laid as one vector), 2^33, 2^34 and 2^36 cells as before.
    #[test]
    fn the_request_is_laid_block_by_block() {
        use crate::layout::holds;
        use tensor_verify::layout::Layout;
        // Each part's columns: the embedding's, the blocks', the head's, the tables'.
        let parts = |emb: usize, k: usize, n: usize, head: usize| -> Vec<usize> { [vec![emb], vec![k; n], vec![head, 1]].concat() };
        for (s, lt, lr, le, want) in [
            (GEMMA3, 10, 9, 3, Some(((353, 33), (335, 33), parts(1, 15, 18, 81)))),
            (GEMMA3, 5, 4, 3, Some(((23, 29), (10, 28), parts(1, 1, 18, 3)))),
            (LLAMA32_1B, 10, 9, 3, Some(((860, 34), (847, 34), parts(2, 51, 16, 41)))),
            (LLAMA32_1B, 5, 4, 3, Some(((20, 29), (17, 29), parts(1, 1, 16, 2)))),
            (LLAMA31_8B, 10, 9, 3, Some(((2446, 36), (2440, 36), parts(3, 75, 32, 42)))),
            (LLAMA31_8B, 5, 4, 3, Some(((68, 31), (56, 30), parts(1, 2, 32, 2)))),
            (SYNTH_A, 4, 3, 2, None),
            (SYNTH_B, 1, 0, 2, None),
            (SYNTH_C, 3, 1, 2, None),
            (LSYNTH_A, 4, 3, 2, None),
            (LSYNTH_B, 4, 2, 3, None),
            (LSYNTH_C, 3, 1, 2, None),
        ] {
            let m = model(s, Dims { log_t: lt, log_r: lr, log_e: le });
            let c = &m.circuit;
            let per = holds(&c.segs, &c.parts, s.n_layer);
            let lay = c.request_layout();
            let before = Layout::new(c.segs.iter().enumerate().map(|(i, g)| (i, g.log)).collect());
            assert_eq!(lay.h, before.h, "the columns' height as before");
            if let Some((now, then, parts)) = want {
                assert_eq!(((lay.cols, lay.n), (before.cols, before.n)), (now, then), "{s:?} {lt}");
                assert_eq!(per, parts, "each part's columns");
            }
        }
    }

    #[test]
    fn r_holds_every_value_of_the_file_once() {
        // The files' sizes as `wc -c` gives them: Gemma 3 270M's from `scripts/m10-setup.sh`, Llama 3.2 1B's from
        // `scripts/m30-setup.sh`, the synthetic models' of `tests/fixtures/`; Llama 3.1 8B's as `SPEC-0005`, section
        // 5.2, derives it.
        for (s, bytes) in [
            (GEMMA3, 273_120_524u64),
            (SYNTH_A, 167_268),
            (SYNTH_B, 170_760),
            (SYNTH_C, 5_668),
            (LLAMA32_1B, 1_239_057_356),
            (LLAMA31_8B, 8_038_383_436),
            (LSYNTH_A, 231_400),
            (LSYNTH_B, 236_092),
            (LSYNTH_C, 5_388),
        ] {
            assert_eq!(file_bytes(&s), bytes, "{s:?}");
            let (wsegs, _, _) = weights_circuit(&s);
            let used: u64 = wsegs.iter().map(|g| 1u64 << g.log).sum();
            let (d, dh, f, h, g, v) = (s.d as u64, s.dh as u64, s.f as u64, s.heads as u64, s.kv_heads as u64, s.vocab as u64);
            let int8 = s.n_layer as u64 * ((h + 2 * g) * dh * d + d * h * dh + 2 * f * d + d * f) + (2 - s.tied() as u64) * v * d;
            // 16 words of header, then each value of the file once.
            assert_eq!(16 + (bytes - 64 - int8) / 4 + int8, used, "{s:?}");
        }
    }

    #[test]
    fn no_lookup_reads_a_products_output() {
        // As GPT-2's template's test (`crate::gpt2`): each domain's lookups at pseudo-random inputs, then with its
        // products' outputs changed.
        use tensor_full::terms::{delta_powers, Mode, Relations, Terms};
        use tensor_verify::field::Gl2;
        let (gamma, dpow) = (Gl2::small(7), delta_powers(Gl2::small(11)));
        let mut x = 0x9e37_79b9_7f4a_7c15u64;
        let mut next = move || {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            Gl2::small(x >> 32)
        };
        let mut checked = 0;
        for (s, lt, lr) in [(GEMMA3, 5, 4), (SYNTH_A, 3, 2), (SYNTH_B, 4, 2), (LLAMA32_1B, 5, 4), (LSYNTH_B, 4, 2)] {
            let m = model(s, Dims { log_t: lt, log_r: lr, log_e: 3 });
            for dom in &m.circuit.domains {
                let ys: Vec<usize> = dom.inputs.iter().enumerate().filter(|(_, s)| matches!(s, Src::Y(_))).map(|(i, _)| i).collect();
                if ys.is_empty() {
                    continue;
                }
                let leaves = |v: &[Gl2]| {
                    let mut out = Vec::new();
                    let mut t = Terms::new(Mode::Leaves { gamma, dpow: &dpow, out: &mut out });
                    dom.kind.terms(v, &mut t);
                    out
                };
                for _ in 0..8 {
                    let mut v: Vec<Gl2> = (0..dom.inputs.len()).map(|_| next()).collect();
                    let before = leaves(&v);
                    for &i in &ys {
                        v[i] = next();
                    }
                    assert_eq!(before, leaves(&v), "{}: a lookup reads a product's output", dom.name);
                }
                checked += 1;
            }
        }
        assert!(checked > 0);
    }

    #[test]
    fn gemma3s_local_blocks_are_its_descriptions() {
        let local: Vec<usize> = (0..18).filter(|&l| GEMMA3.is_local(l)).collect();
        assert_eq!(local, [0, 1, 2, 3, 4, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16]);
    }
}
