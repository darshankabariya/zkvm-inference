//! GPT-2's whole request as build B proves it (roadmap item 14, milestone M18; docs/07-stage4-build-b.md,
//! sections 3, 5 and 12): `R` laid out from every array of the weights file, and the request's domains and
//! products from the embedding to the arg-max. The sizes are the weights file's ([`Sizes`]): the guest takes
//! GPT-2 124M's ([`Sizes::GPT2`]); the tests take those of the synthetic models of `tests/fixtures/`.
//!
//! **The request.** A request of `P` prompt tokens and `R` reply tokens, `P + R = T = 2^log_t` and `R =
//! 2^log_r` (this build's limit). The forward pass runs at the `T` positions of the prompt and the reply; the
//! logits at position `t = t' + P - 1` give the reply's token `t'`. The last reply token is an input too, at
//! position `T - 1`, whose logits nothing reads: causal attention keeps it from every other position.
//!
//! | Part | Domains, in order | Products |
//! |---|---|---|
//! | the embedding | `emb row` (the row of `EMB_K`'s shift), `embed` `(j, t)` | `HEAD_W[k][j]` and `EMB_M[k]`, each with the indicator of the token `k` at `t` |
//! | block `l`, `n_layer` of them | tensor-full's 16 domains of a block but its input's (the input is the cells of the residual that the embedding or block `l - 1` wrote and bounded) | tensor-full's 8 |
//! | the head | `head rows` `(t')`, `fln` `(j, t')`, `logits` `(v, t')` | the residual at `t' + P - 1` and its sum over a row (each with the shift of positions), the head's product, the top logit (with the indicator of the reply's token) |
//! | | `exceptions` | |
//!
//! **Boxes.** `n_embd` (768), `d_mlp` (3,072), the heads (12), the vocabulary (50,257), `n_ctx` and `EXP`
//! (22,528) are cut into boxes by their binary digits (circuit::side_boxes); the scores `(j, r, h)` also by the
//! squares of a grid of 4 by 4 under the diagonal (circuit::Side::squares). Everything else has sides that are
//! powers of two.
//!
//! **`R`.** Every array of the weights file, in the file's order, each cut into its boxes: the header's 16 words,
//! `EXP`, `GELU`, `WPE`; each block's int32 arrays; the tail's; each block's int8 matrices; `HEAD_W`. A matrix of
//! `rows` outputs and `n` inputs is a column over (input, output), the input lowest; `ATTN_M`, `ATTN_B` and
//! `ATTN_W` also have the part (query, key, value) as their highest side, of 3. Integers as field elements, the
//! negative ones as `g - |x|`; the header's words as they are.
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;
use tensor_full::block::{self as fb, head as head_cols, ln, lnrow, mix, mlp, prod, qkv, qrow, resid, scores, srow};
use tensor_verify::layout::ceil_log2;

use crate::circuit::*;
use crate::kinds::{emb, logits, Kind};
use crate::ops::{activation, attention, embedding, head, layernorm, linear, residual, Cx, B};

/// The semantics identifier of the claim (`SPEC-0003`).
pub const SEMANTICS: &[u8] = b"intgpt2-v1";
/// The header: 64 bytes, 16 words of 32 bits; `ln_eps` is word 9 (byte 36).
pub const HEADER_LOG: u32 = 4;
pub const EPS_WORD: usize = 9;
/// The grid of the causal squares: 2^GRID_LOG by 2^GRID_LOG (fewer for fewer positions).
pub const GRID_LOG: u32 = 2;

/// The sizes of a weights file that the statement depends on (its header's, `SPEC-0003`, section 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sizes {
    pub n_layer: usize,
    /// `n_embd`, `n_head` heads of 2^`dh_log`, `d_mlp`, the vocabulary, `n_ctx`, the entries of `EXP`, log2
    /// of those of `GELU`.
    pub d: usize,
    pub heads: usize,
    pub dh_log: u32,
    pub f: usize,
    pub vocab: usize,
    pub n_ctx: usize,
    pub n_exp: usize,
    pub gelu_log: u32,
}

impl Sizes {
    /// GPT-2 124M's: the guest's.
    pub const GPT2: Sizes = Sizes { n_layer: 12, d: 768, heads: 12, dh_log: 6, f: 3072, vocab: 50257, n_ctx: 1024, n_exp: 22528, gelu_log: 14 };

    pub fn check(&self) {
        assert!(self.n_layer >= 1 && self.vocab >= 1 && self.n_ctx >= 2, "the sizes of a model");
        assert!(self.d_log() <= 16 && self.v_log() <= 24 && self.ctx_log() <= 16, "the sizes of a model");
        self.block(0, 0).check();
    }
    /// Whether the sizes are within what the statement's arithmetic takes, before [`Sizes::check`] asserts the
    /// rest: what the guest checks of a description's sizes. `n_embd` is below 2^13: LayerNorm's row holds its
    /// quotient below 2^51 (tensor-full's `lnrow::Q2_W`), and `n q2 + rem2` in the field is the integer equation
    /// where `n 2^51 <= p`, up to `n` = 8,191 (model/norm_ranges.py).
    pub fn in_range(&self) -> bool {
        let small = |v: usize, bits: u32| v < 1 << bits;
        small(self.n_layer, 16)
            && small(self.d, 13)
            && small(self.heads, 17)
            && self.dh_log <= 16
            && small(self.f, 20)
            && small(self.vocab, 25)
            && small(self.n_ctx, 17)
            && small(self.n_exp, 17)
            && self.gelu_log <= 16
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
    pub fn v_log(&self) -> u32 {
        ceil_log2(self.vocab)
    }
    pub fn ctx_log(&self) -> u32 {
        ceil_log2(self.n_ctx)
    }
    pub fn exp_log(&self) -> u32 {
        ceil_log2(self.n_exp)
    }
    /// The most positions a proof may have: 2^this, within `n_ctx` and within a block's bound.
    pub fn max_log_t(&self) -> u32 {
        (usize::BITS - 1 - self.n_ctx.leading_zeros()).min(fb::MAX_LOG_T)
    }
    /// A block's sizes, for its constants.
    pub fn block(&self, log_t: u32, log_e: u32) -> fb::Dims {
        fb::Dims { d: self.d, heads: self.heads, dh_log: self.dh_log, f: self.f, n_exp: self.n_exp, gelu_log: self.gelu_log, log_t, log_e }
    }
    /// The commitment's identifier (`SPEC-0001`, section 10, `id`): its parameters and the layout of `R`.
    pub fn id(&self) -> Vec<u8> {
        format!(
            "zkvm-inference build-b m18-model v1: Goldilocks, rate 1/2, columns of at most 2^24, rows SHA-256, tree and \
transcript SP1 6.10.0 Poseidon2; R: every array of an intgpt2 v1 weights file with n_layer {}, n_head {}, n_embd {}, \
n_ctx {}, vocab {}, d_mlp {}, n_exp {}, n_gelu {}, each side cut into boxes by its binary digits, in the order of \
tensor_model::gpt2::weights",
            self.n_layer,
            self.heads,
            self.d,
            self.n_ctx,
            self.vocab,
            self.f,
            self.n_exp,
            1u64 << self.gelu_log
        )
        .into_bytes()
    }
}

/// The sizes of a request's proof.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dims {
    /// 2^`log_t` positions, 2^`log_r` of them the reply's; 2^`log_e` exceptions.
    pub log_t: u32,
    pub log_r: u32,
    pub log_e: u32,
}

impl Dims {
    pub fn check(&self, s: &Sizes) {
        assert!(self.log_t >= 1 && self.log_t <= s.max_log_t(), "from 2 positions to the model's most");
        assert!(self.log_r < self.log_t, "a prompt of at least one token");
        assert!(self.log_e <= 20, "at most 2^20 exceptions");
    }
    pub fn t(&self) -> usize {
        1 << self.log_t
    }
    pub fn r(&self) -> usize {
        1 << self.log_r
    }
    pub fn p(&self) -> usize {
        self.t() - self.r()
    }
    /// The sizes the transcript takes after the identifier.
    pub fn params(&self) -> [u64; 3] {
        [self.log_t as u64, self.log_r as u64, self.log_e as u64]
    }
}

/// A block's arrays in `R`.
#[derive(Clone, Copy, Debug, Default)]
pub struct WLayer {
    pub ln1_g: usize,
    pub ln1_b: usize,
    pub attn_k: usize,
    pub attn_m: usize,
    pub attn_b: usize,
    pub score_m: usize,
    pub score_k: usize,
    pub proj_k: usize,
    pub proj_m: usize,
    pub proj_b: usize,
    pub ln2_g: usize,
    pub ln2_b: usize,
    pub fc_k: usize,
    pub fc_m: usize,
    pub fc_b: usize,
    pub mproj_k: usize,
    pub mproj_m: usize,
    pub mproj_b: usize,
    pub attn_w: usize,
    pub proj_w: usize,
    pub fc_w: usize,
    pub mproj_w: usize,
}

/// The arrays of `R`, each a column of [`Circuit::wcols`].
#[derive(Clone, Debug, Default)]
pub struct WAt {
    pub header: usize,
    pub exp: usize,
    pub gelu: usize,
    pub wpe: usize,
    pub layers: Vec<WLayer>,
    pub lnf_g: usize,
    pub lnf_b: usize,
    pub head_k: usize,
    pub head_m: usize,
    pub emb_k: usize,
    pub emb_m: usize,
    pub emb_c: usize,
    pub head_w: usize,
}

/// A block's domains, in order.
pub mod bd {
    pub const LN1R: usize = 0;
    pub const LN1: usize = 1;
    pub const Q: usize = 2;
    pub const K: usize = 3;
    pub const V: usize = 4;
    pub const HEADS: usize = 5;
    pub const SCORES: usize = 6;
    pub const SROW: usize = 7;
    pub const MIX: usize = 8;
    pub const MIXR: usize = 9;
    pub const R1: usize = 10;
    pub const LN2R: usize = 11;
    pub const LN2: usize = 12;
    pub const MLP: usize = 13;
    pub const MLPR: usize = 14;
    pub const R2: usize = 15;
    pub const COUNT: usize = 16;
    pub const NAMES: [&str; COUNT] = [
        "ln1 rows", "ln1", "q", "k", "v", "heads", "scores", "score rows", "mix", "mix rows", "r1", "ln2 rows", "ln2", "mlp",
        "mlp rows", "r2",
    ];
}

/// Where each domain and product is.
#[derive(Clone, Debug, Default)]
pub struct At2 {
    pub emb_row: usize,
    pub embed: usize,
    /// Each block's domains, in the order of [`bd`].
    pub blocks: Vec<[usize; bd::COUNT]>,
    pub hrows: usize,
    pub fln: usize,
    pub logits: usize,
    pub exc: usize,
    /// The products: the embedding's two, each block's eight (tensor-full's `prod`), the head's four.
    pub y1: usize,
    pub y2: usize,
    pub bprod: Vec<[usize; 8]>,
    pub ysum: usize,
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
    pub at: At2,
    /// Each domain's own columns, in the order of its kind's column module.
    pub cols: Vec<Vec<usize>>,
    /// Each block's column of the rows' largest scores.
    pub zmax: Vec<usize>,
    pub counts: [usize; 5],
}

/// `R`'s arrays, in the file's order.
pub fn weights(b: &mut B, s: &Sizes) -> WAt {
    let (dl, fl, hl, vl, cl) = (s.d_log(), s.f_log(), s.h_log(), s.v_log(), s.ctx_log());
    let side_d = |lo: u32| Side::of(lo, s.d);
    let side_f = |lo: u32| Side::of(lo, s.f);
    let mut w = WAt { header: b.wcol("header", HEADER_LOG, &[]), ..Default::default() };
    w.exp = b.wcol("EXP", s.exp_log(), &[Side::of(0, s.n_exp)]);
    w.gelu = b.wcol("GELU", s.gelu_log, &[]);
    w.wpe = b.wcol("WPE", dl + cl, &[side_d(0), Side::of(dl, s.n_ctx)]);
    let mut layers = vec![WLayer::default(); s.n_layer];
    for l in layers.iter_mut() {
        l.ln1_g = b.wcol("LN1_G", dl, &[side_d(0)]);
        l.ln1_b = b.wcol("LN1_B", dl, &[side_d(0)]);
        l.attn_k = b.wcol("ATTN_K", 0, &[]);
        l.attn_m = b.wcol("ATTN_M", dl + 2, &[side_d(0), Side::of(dl, 3)]);
        l.attn_b = b.wcol("ATTN_B", dl + 2, &[side_d(0), Side::of(dl, 3)]);
        l.score_m = b.wcol("SCORE_M", hl, &[Side::of(0, s.heads)]);
        l.score_k = b.wcol("SCORE_K", hl, &[Side::of(0, s.heads)]);
        l.proj_k = b.wcol("PROJ_K", 0, &[]);
        l.proj_m = b.wcol("PROJ_M", dl, &[side_d(0)]);
        l.proj_b = b.wcol("PROJ_B", dl, &[side_d(0)]);
        l.ln2_g = b.wcol("LN2_G", dl, &[side_d(0)]);
        l.ln2_b = b.wcol("LN2_B", dl, &[side_d(0)]);
        l.fc_k = b.wcol("FC_K", 0, &[]);
        l.fc_m = b.wcol("FC_M", fl, &[side_f(0)]);
        l.fc_b = b.wcol("FC_B", fl, &[side_f(0)]);
        l.mproj_k = b.wcol("MPROJ_K", 0, &[]);
        l.mproj_m = b.wcol("MPROJ_M", dl, &[side_d(0)]);
        l.mproj_b = b.wcol("MPROJ_B", dl, &[side_d(0)]);
    }
    w.lnf_g = b.wcol("LNF_G", dl, &[side_d(0)]);
    w.lnf_b = b.wcol("LNF_B", dl, &[side_d(0)]);
    w.head_k = b.wcol("HEAD_K", 0, &[]);
    w.head_m = b.wcol("HEAD_M", vl, &[Side::of(0, s.vocab)]);
    w.emb_k = b.wcol("EMB_K", 0, &[]);
    w.emb_m = b.wcol("EMB_M", vl, &[Side::of(0, s.vocab)]);
    w.emb_c = b.wcol("EMB_C", dl, &[side_d(0)]);
    for l in layers.iter_mut() {
        l.attn_w = b.wcol("ATTN_W", 2 * dl + 2, &[side_d(0), side_d(dl), Side::of(2 * dl, 3)]);
        l.proj_w = b.wcol("PROJ_W", 2 * dl, &[side_d(0), side_d(dl)]);
        l.fc_w = b.wcol("FC_W", dl + fl, &[side_d(0), side_f(dl)]);
        l.mproj_w = b.wcol("MPROJ_W", fl + dl, &[side_f(0), side_d(fl)]);
    }
    w.head_w = b.wcol("HEAD_W", dl + vl, &[side_d(0), Side::of(dl, s.vocab)]);
    w.layers = layers;
    w
}

/// `R`'s layout alone, from a file's sizes: what `tensor root` commits.
pub fn weights_circuit(s: &Sizes) -> (Vec<SegSpec>, Vec<Col>, WAt) {
    s.check();
    let mut b = B::default();
    let w = weights(&mut b, s);
    (b.wsegs, b.wcols, w)
}
/// The whole model of sizes `s` at the request's sizes `dims`: GPT-2's decoder, its operations' modules
/// ([`crate::ops`]) called slot after slot. Each part of the statement is made in four passes, in this order:
/// every committed column, domain by domain; the products' places; each domain's relations and inputs; the
/// products.
pub fn model(s: Sizes, dims: Dims) -> Model {
    let mut cx = Cx::new(s, dims, weights);

    // 1. Every committed column, domain by domain, in the request's parts (`crate::layout`, milestone M37): the
    // embedding's, each block's from its first norm's rows, the head's from the final norm's rows, the tables'.
    cx.b.part();
    embedding::cols(&mut cx);
    for _ in 0..s.n_layer {
        cx.b.part();
        let mut d = [0usize; bd::COUNT];
        layernorm::cols(&mut cx, &mut d, bd::LN1R, bd::LN1);
        linear::qkv_cols(&mut cx, &mut d);
        attention::cols(&mut cx, &mut d);
        linear::rows_cols(&mut cx, &mut d, bd::MIXR);
        residual::cols(&mut cx, &mut d, bd::R1);
        layernorm::cols(&mut cx, &mut d, bd::LN2R, bd::LN2);
        activation::cols(&mut cx, &mut d);
        linear::rows_cols(&mut cx, &mut d, bd::MLPR);
        residual::cols(&mut cx, &mut d, bd::R2);
        cx.at.blocks.push(d);
        attention::zmax_col(&mut cx);
    }
    cx.b.part();
    layernorm::final_cols(&mut cx);
    head::cols(&mut cx);
    cx.b.part();
    cx.tables_cols();

    // 2. The products' places, in order: the embedding's, each block's (tensor-full's `prod`), the head's.
    cx.at.y1 = cx.place();
    cx.at.y2 = cx.place();
    for _ in 0..s.n_layer {
        let p: [usize; 8] = core::array::from_fn(|_| cx.place());
        cx.at.bprod.push(p);
    }
    cx.at.ysum = cx.place();
    cx.at.ysh = cx.place();
    cx.at.head = cx.place();
    cx.at.top = cx.place();

    // 3. Each domain's relations and inputs, in the order of the columns.
    embedding::domains(&mut cx);
    let mut x = embedding::stream(&cx);
    for l in 0..s.n_layer {
        let wl = cx.w.layers[l];
        layernorm::block(&mut cx, l, bd::LN1R, bd::LN1, x, wl.attn_k, wl.ln1_g, wl.ln1_b);
        linear::qkv_domains(&mut cx, l);
        attention::domains(&mut cx, l);
        linear::mix_rows(&mut cx, l);
        let p = cx.at.bprod[l];
        residual::domain(&mut cx, l, bd::R1, p[prod::PROJ], wl.proj_m, wl.proj_b, bd::MIXR, x);
        let r1 = residual::stream(&cx, l, bd::R1);
        layernorm::block(&mut cx, l, bd::LN2R, bd::LN2, r1, wl.fc_k, wl.ln2_g, wl.ln2_b);
        activation::domain(&mut cx, l);
        linear::mlp_rows(&mut cx, l);
        residual::domain(&mut cx, l, bd::R2, p[prod::MPROJ], wl.mproj_m, wl.mproj_b, bd::MLPR, r1);
        x = residual::stream(&cx, l, bd::R2);
    }
    layernorm::final_norm(&mut cx);
    head::domains(&mut cx);
    cx.tables_domain();

    // 4. The products, in the order of their places.
    embedding::products(&mut cx);
    for l in 0..s.n_layer {
        linear::qkv_products(&mut cx, l);
        attention::products(&mut cx, l);
        linear::proj_product(&mut cx, l);
        linear::fc_product(&mut cx, l);
        linear::mproj_product(&mut cx, l);
    }
    head::shift_products(&mut cx);
    head::products(&mut cx);
    assert_eq!(cx.products.len(), cx.np, "every product at its place");

    let Cx { b, w, cols, at, zmax, counts, domains, products, .. } = cx;
    let ex = &cols[at.exc];
    let sides = Sides { counts, gelu: w.gelu, exp: w.exp, exc: [ex[0], ex[1], ex[2], ex[3]] };
    let circuit = Circuit { segs: b.segs, parts: b.parts, wsegs: b.wsegs, ccols: b.ccols, wcols: b.wcols, domains, products, sides };
    circuit.check();
    let expect = |d: usize, n: usize| assert_eq!(circuit.domains[d].inputs.len(), n, "the inputs of {}", circuit.domains[d].name);
    expect(at.emb_row, head_cols::INPUTS);
    expect(at.embed, emb::INPUTS);
    for d in &at.blocks {
        for (k, n) in [
            (bd::LN1R, lnrow::INPUTS),
            (bd::LN1, ln::INPUTS),
            (bd::Q, qkv::INPUTS),
            (bd::HEADS, head_cols::INPUTS),
            (bd::SCORES, scores::INPUTS),
            (bd::SROW, srow::INPUTS),
            (bd::MIX, mix::INPUTS),
            (bd::MIXR, qrow::INPUTS),
            (bd::R1, resid::INPUTS),
            (bd::MLP, mlp::INPUTS),
            (bd::MLPR, qrow::INPUTS),
            (bd::R2, resid::INPUTS),
        ] {
            expect(d[k], n);
        }
    }
    expect(at.hrows, lnrow::INPUTS);
    expect(at.fln, ln::INPUTS);
    expect(at.logits, logits::INPUTS);
    Model { sizes: s, dims, circuit, w, at, cols, zmax, counts }
}


#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    /// The synthetic models of `tests/fixtures/`, whose heads are powers of two: their sizes and their files'.
    pub const SYNTH_A: Sizes = Sizes { n_layer: 2, d: 16, heads: 2, dh_log: 3, f: 64, vocab: 64, n_ctx: 24, n_exp: 22528, gelu_log: 14 };
    pub const SYNTH_B: Sizes = Sizes { n_layer: 3, d: 24, heads: 3, dh_log: 3, f: 40, vocab: 48, n_ctx: 20, n_exp: 22528, gelu_log: 14 };

    /// The bytes of a file of these sizes (`SPEC-0003`, section 3): the header, the int32 arrays, the int8 ones.
    fn file_bytes(s: &Sizes) -> u64 {
        let (d, f, v, h, c) = (s.d as u64, s.f as u64, s.vocab as u64, s.heads as u64, s.n_ctx as u64);
        let ints = s.n_exp as u64 + (1u64 << s.gelu_log) + c * d + s.n_layer as u64 * (2 * d + 1 + 6 * d + 2 * h + 1 + 2 * d + 2 * d + 1 + 2 * f + 1 + 2 * d) + 2 * d + 1 + v + 1 + v + d;
        let int8 = s.n_layer as u64 * (3 * d * d + d * d + f * d + d * f) + v * d;
        64 + 4 * ints + int8
    }

    #[test]
    fn r_holds_every_value_of_the_file_once() {
        assert_eq!(file_bytes(&Sizes::GPT2), 128_057_104);
        for (s, bytes) in [(Sizes::GPT2, 128_057_104u64), (SYNTH_A, 168_008), (SYNTH_B, 177_248)] {
            let (wsegs, _, _) = weights_circuit(&s);
            let used: u64 = wsegs.iter().map(|g| 1u64 << g.log).sum();
            // 16 words of header, then each value of the file once.
            let int8 = s.n_layer as u64 * (4 * s.d * s.d + 2 * s.f * s.d) as u64 + (s.vocab * s.d) as u64;
            assert_eq!(16 + (bytes - 64 - int8) / 4 + int8, used, "{s:?}");
            assert_eq!(file_bytes(&s), bytes);
        }
        let m = model(Sizes::GPT2, Dims { log_t: 5, log_r: 4, log_e: 4 });
        assert_eq!(m.circuit.weights_layout().n, 27);
    }

    /// Each lookup once, in the order of the domains, no argument over its piece, each domain's zero-check in
    /// the argument of its first lookup, the sides in one argument; and the domains cut.
    fn laid(m: &Model, piece: u32) -> Vec<&'static str> {
        let shapes = m.circuit.shapes();
        let args = m.circuit.args(&shapes, piece).expect("the piece holds every lookup");
        let all: Vec<(usize, usize)> = args.iter().flat_map(|a| a.looks.iter().copied()).collect();
        let want: Vec<(usize, usize)> = shapes.iter().enumerate().flat_map(|(d, s)| (0..s.tables.len()).map(move |l| (d, l))).collect();
        assert_eq!(all, want);
        for arg in &args {
            let leaves: u64 = arg.looks.iter().map(|&(d, _)| 1u64 << m.circuit.domains[d].n).sum::<u64>() + if arg.sides { m.circuit.sides_size() } else { 0 };
            // The sides alone may be more than a piece below them; nothing else may.
            let alone = arg.sides && arg.looks.is_empty() && m.circuit.sides_size() > 1u64 << piece;
            assert!(leaves <= 1u64 << piece || alone, "an argument within its piece");
        }
        let home = arg_of(&args, shapes.len());
        let covered: usize = args.iter().map(|a| a.domains.len()).sum();
        assert_eq!(covered, m.circuit.domains.len());
        for (a, arg) in args.iter().enumerate() {
            for &(d, l) in &arg.looks {
                if l == 0 {
                    assert_eq!(home[d], a, "{}: its zero-check where its first lookup is", m.circuit.domains[d].name);
                }
            }
        }
        assert_eq!(args.iter().filter(|a| a.sides).count(), 1);
        let held = held_home(&args, &shapes);
        let more = others(&args, shapes.len());
        let mut cut = Vec::new();
        for d in 0..shapes.len() {
            let mut n = held[d].iter().filter(|&&h| h).count();
            for (a, ls) in &more[d] {
                assert!(*a > home[d] && ls.iter().all(|&l| args[*a].looks.contains(&(d, l))));
                n += ls.len();
            }
            assert_eq!(n, shapes[d].tables.len(), "each lookup of a domain in one of its arguments");
            if !more[d].is_empty() {
                cut.push(m.circuit.domains[d].name);
            }
        }
        cut
    }

    #[test]
    fn the_whole_model_holds_together() {
        // At 16 + 16 tokens a piece of 2^26 holds two arguments, no domain cut.
        for (s, lt, lr) in [(Sizes::GPT2, 5, 4), (Sizes::GPT2, 1, 0), (Sizes::GPT2, 2, 1), (Sizes::GPT2, 3, 1), (SYNTH_A, 3, 2), (SYNTH_B, 4, 2), (SYNTH_B, 1, 0)] {
            let m = model(s, Dims { log_t: lt, log_r: lr, log_e: 3 });
            assert!(laid(&m, 26).is_empty());
        }
        // At 16 + 16 a piece of 2^22 cuts the logits, 2^20 indices of 10 lookups; none below 2^20 holds one.
        let m = model(Sizes::GPT2, Dims { log_t: 5, log_r: 4, log_e: 3 });
        assert_eq!(laid(&m, 22), ["logits"]);
        assert!(m.circuit.args(&m.circuit.shapes(), 19).is_none());
        // At 512 + 512 the logits have 2^25 indices: more than 2^28 leaves, cut at every piece; none below
        // 2^25 holds one of their lookups (milestone M19).
        let m = model(Sizes::GPT2, Dims { log_t: 10, log_r: 9, log_e: 3 });
        assert!(m.circuit.args(&m.circuit.shapes(), 24).is_none());
        assert_eq!(laid(&m, PIECE_MAX), ["logits"]);
        assert!(laid(&m, 26).contains(&"scores"));
        // Below the tables' sides, 2^18 leaves and a few more, the sides have an argument of their own; the
        // synthetic models' smallest piece is there, and cuts their domains (the tests of
        // crates/tensor/model-prove prove them at it).
        for (s, lt, lr) in [(SYNTH_A, 3, 2), (SYNTH_B, 4, 3), (SYNTH_B, 1, 0)] {
            let m = model(s, Dims { log_t: lt, log_r: lr, log_e: 3 });
            let shapes = m.circuit.shapes();
            let small = (0..=PIECE_MAX).find(|&k| m.circuit.args(&shapes, k).is_some()).expect("a piece holds the model");
            assert!(m.circuit.sides_size() > 1u64 << small && m.circuit.sides_size() < 1u64 << 19);
            let cut = laid(&m, small);
            assert!(!cut.is_empty(), "{lt}: {cut:?}");
            assert!(m.circuit.args(&shapes, small - 1).is_none());
        }
    }

    #[test]
    fn no_lookup_reads_a_products_output() {
        // One more sumcheck of a cut domain takes its lookups alone and gives no product's output
        // (`Claims::domain_cut`), which holds if no lookup's numerator or denominator changes with a product's
        // output: each domain's lookups at pseudo-random inputs, then with its products' outputs changed.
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
        for (s, lt, lr) in [(Sizes::GPT2, 5, 4), (SYNTH_A, 3, 2), (SYNTH_B, 4, 2)] {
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
    #[should_panic(expected = "the indicator's factors over disjoint variables")]
    fn an_indicator_whose_factors_share_a_variable_is_refused() {
        let mut m = model(SYNTH_B, Dims { log_t: 4, log_r: 2, log_e: 3 });
        let d = m.circuit.domains.iter().position(|d| !d.inside.is_empty()).expect("a domain with boxes");
        let again = m.circuit.domains[d].inside[0].clone();
        m.circuit.domains[d].inside.push(again);
        m.circuit.check();
    }

    #[test]
    fn gpt2s_identifier() {
        let id = Sizes::GPT2.id();
        let text = core::str::from_utf8(&id).unwrap();
        assert!(text.contains("n_layer 12, n_head 12, n_embd 768, n_ctx 1024, vocab 50257, d_mlp 3072, n_exp 22528, n_gelu 16384"));
    }
    /// The statement written out in full and hashed: every segment, column, domain, product and side, and the
    /// model's places. A change to the order or the contents of any of them changes the digest.
    pub fn statement_digest(m: &Model) -> [u8; 32] {
        use sha2::{Digest as _, Sha256};
        let c = &m.circuit;
        let mut h = Sha256::new();
        let mut put = |s: std::string::String| h.update(s.as_bytes());
        put(format!("{:?}|{:?}|{:?}|{:?}|", c.segs, c.wsegs, c.ccols, c.wcols));
        for d in &c.domains {
            put(format!("{}|{}|{}|{:?}|{:?}|{:?}|", d.name, d.n, d.degree, d.inputs, d.kind, d.inside));
        }
        put(format!("{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{:?}", c.products, c.sides, m.sizes, m.dims, m.w, m.at, m.cols, m.zmax));
        put(format!("{:?}", m.counts));
        h.finalize().into()
    }

    /// The request laid out block by block (milestone M37, `crate::layout`): the parts are those the names of
    /// their first segments give, every segment once, aligned, in one column, each part from a column boundary.
    /// GPT-2 124M's request takes 222 columns of 2^24 at 512 + 512 tokens, 2^32 cells as before (211 columns laid
    /// as one vector, `Layout::new`), and 15 at 16 + 16 (4 before), 2^28 cells (2^26). The rest of the statement
    /// is the one before, digest for digest ([`the_statement_is_the_one_before_the_library`]); the layout itself is
    /// fixed here, offset for offset.
    #[test]
    fn the_request_is_laid_block_by_block() {
        use crate::layout::holds;
        use sha2::{Digest as _, Sha256};
        use tensor_verify::layout::Layout;
        // Each part's columns at 512 + 512 and at 16 + 16: the embedding's, the 12 blocks', the head's, the tables'.
        let gpt2 = |k: usize, head: usize| -> Vec<usize> { [alloc::vec![1], alloc::vec![k; 12], alloc::vec![head, 1]].concat() };
        for (s, lt, lr, le, want, digest) in [
            (Sizes::GPT2, 10, 9, 3, Some(((222, 32), (211, 32), gpt2(17, 16))), "a95e519fbb3079302ec572d2fe07e5f58764cbb4576e3f355a12ff5e4f294b97"),
            (Sizes::GPT2, 5, 4, 3, Some(((15, 28), (4, 26), gpt2(1, 1))), "499fa5d0be121674139fdb02328438ce74faf89927da684e31f41f38e4b44e15"),
            (Sizes::GPT2, 1, 0, 0, None, "e15c1b6d0d61cf2d4da0eec7d116d7c1f2964f3d6b5abc9e4da68c9157c8efa8"),
            (SYNTH_A, 3, 2, 3, None, "ec024ea21e6a3c8b7ebc2e718ad891c6e8ef14e6f087805e6f89a6a76c4866aa"),
            (SYNTH_B, 4, 2, 3, None, "c1de7dee30de2339afc61b54b1657f120f298e22e8e1e66a8792630c7400f6ca"),
            (SYNTH_B, 1, 0, 4, None, "e12d11f9733faf14f544db8bf34694cdfd1973553af2cd9b707341ec076457e7"),
        ] {
            let m = model(s, Dims { log_t: lt, log_r: lr, log_e: le });
            let c = &m.circuit;
            let per = holds(&c.segs, &c.parts, s.n_layer);
            let lay = c.request_layout();
            assert_eq!(lay.used, c.segs.iter().map(|g| 1usize << g.log).sum::<usize>());
            let before = Layout::new(c.segs.iter().enumerate().map(|(i, g)| (i, g.log)).collect());
            assert_eq!(lay.h, before.h, "the columns' height as before");
            if let Some((now, then, parts)) = want {
                assert_eq!(((lay.cols, lay.n), (before.cols, before.n)), (now, then), "{s:?} {lt}");
                assert_eq!(per, parts, "each part's columns");
            }
            let mut h = Sha256::new();
            h.update(format!("{:?}|{}|{}|{}", lay.segs, lay.n, lay.h, lay.cols).as_bytes());
            let hex: std::string::String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(hex, digest, "the layout of {s:?} {lt} {lr} {le}, offset for offset");
        }
    }

    /// The statement through the operation library (M28) is the one `origin/main` built before it (at
    /// commit a7ec9be), word for word: the digests were taken there.
    #[test]
    fn the_statement_is_the_one_before_the_library() {
        for (s, lt, lr, le, want) in [
            (Sizes::GPT2, 5, 4, 3, "b40da6b10900f272280c671650baaa9e6b6c90a38baf45c3842006e2f74e172f"),
            (Sizes::GPT2, 10, 9, 3, "774088dfcad27134ce88cb3b6959e7b777b0bf774f76b9d083e74c58bf686957"),
            (Sizes::GPT2, 1, 0, 0, "f67df5125a50a5714346bc359aabaa38dd158d6aefa07e2f4616eb9adda47ba0"),
            (SYNTH_A, 3, 2, 3, "2d06639f020ebe5873fdc0a69f1a604c31c37bd0276cfb8997aebd4eb3d663ad"),
            (SYNTH_B, 4, 2, 3, "8cfba85492b5006b0bc554813e85704c8765742aa805cc54612650a14eac3a8e"),
            (SYNTH_B, 1, 0, 4, "39daec31303a95613be811a38a361c09b1ea94527fd7e187afb89ae5b43bba0e"),
        ] {
            let m = model(s, Dims { log_t: lt, log_r: lr, log_e: le });
            let hex: std::string::String = statement_digest(&m).iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(hex, want, "{s:?} {lt} {lr} {le}");
        }
    }
}
