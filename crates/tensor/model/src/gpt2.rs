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
use tensor_full::block::{self as fb, head, ln, lnrow, mix, mlp, prod, qkv, qrow, resid, scores, srow, ROW};
use tensor_full::small::SMALL_LOG;
use tensor_verify::layout::{ceil_log2, RANGE_LOG};

use crate::circuit::*;
use crate::kinds::{emb, logits, Kind};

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

#[derive(Default)]
struct B {
    segs: Vec<SegSpec>,
    wsegs: Vec<SegSpec>,
    ccols: Vec<Col>,
    wcols: Vec<Col>,
}

impl B {
    fn ccol(&mut self, name: &'static str, n: u32, sides: &[Side]) -> usize {
        let segs = &mut self.segs;
        let boxes = boxes_of(n, sides, |log| {
            segs.push(SegSpec { name, log });
            segs.len() - 1
        });
        self.ccols.push(Col { name, n, boxes });
        self.ccols.len() - 1
    }
    fn wcol(&mut self, name: &'static str, n: u32, sides: &[Side]) -> usize {
        let segs = &mut self.wsegs;
        let boxes = boxes_of(n, sides, |log| {
            segs.push(SegSpec { name, log });
            segs.len() - 1
        });
        self.wcols.push(Col { name, n, boxes });
        self.wcols.len() - 1
    }
    /// `count` columns of one shape. Their boxes are the same but for their segments: they are made once, and
    /// each further column takes a copy with its own segments, in the order `ccol` gives them (milestone M24).
    fn ccols(&mut self, name: &'static str, n: u32, sides: &[Side], count: usize) -> Vec<usize> {
        if count == 0 {
            return Vec::new();
        }
        let first = self.ccol(name, n, sides);
        let mut out = Vec::with_capacity(count);
        out.push(first);
        for _ in 1..count {
            let mut boxes = self.ccols[first].boxes.clone();
            for bx in &mut boxes {
                self.segs.push(SegSpec { name, log: bx.vars.len() as u32 });
                bx.seg = self.segs.len() - 1;
            }
            self.ccols.push(Col { name, n, boxes });
            out.push(self.ccols.len() - 1);
        }
        out
    }
}

/// `R`'s arrays, in the file's order.
fn weights(b: &mut B, s: &Sizes) -> WAt {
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

fn own(cols: &[usize], n: u32) -> Vec<Src> {
    cols.iter().map(|&c| Src::C(c, span(0, n))).collect()
}

/// Columns `at..at + n` of `cols` over the map `m`.
fn of(cols: &[usize], at: usize, n: usize, m: &[At]) -> Vec<Src> {
    cols[at..at + n].iter().map(|&c| Src::C(c, m.to_vec())).collect()
}

fn cat(a: Vec<At>, b: Vec<At>) -> Vec<At> {
    let mut a = a;
    a.extend(b);
    a
}

fn opd(parts: &[(Ref, i64)], offset: i64, slots: Vec<Slot>) -> Opd {
    Opd::Cols { parts: parts.to_vec(), offset, slots }
}

fn cat_s(parts: &[Vec<Slot>]) -> Vec<Slot> {
    parts.iter().flatten().copied().collect()
}

/// The whole model of sizes `s` at the request's sizes `dims`.
pub fn model(s: Sizes, dims: Dims) -> Model {
    s.check();
    dims.check(&s);
    let (lt, lr, le) = (dims.log_t, dims.log_r, dims.log_e);
    let (dl, fl, hl, vl) = (s.d_log(), s.f_log(), s.h_log(), s.v_log());
    let dhl = s.dh_log;
    let bdims = s.block(lt, le);
    let (bits_d, bits_f) = (bdims.bits_d(), bdims.bits_f());
    let (amax_d, amax_f) = (bdims.amax_d() as i64, bdims.amax_f() as i64);
    let qkm = bdims.qk_max();
    let mut b = B::default();
    let w = weights(&mut b, &s);

    let el = dl + lt; // (j, t)
    let ml = fl + lt; // (i, t)
    let sl = 2 * lt + hl; // (j, r, h)
    let rl = lt + hl; // (r, h)
    let hrl = dl + lr; // (j, t')
    let vrl = vl + lr; // (v, t')
    let g = lt.min(GRID_LOG);
    let jt = [Side::of(0, s.d)];
    let it = [Side::of(0, s.f)];
    let rows: [Side; 0] = [];
    let heads_side = |lo: u32| Side::of(lo, s.heads);
    let j_hi: Vec<u32> = (lt - g..lt).collect();
    let r_hi: Vec<u32> = (2 * lt - g..2 * lt).collect();
    let sq = [Side::squares(&j_hi, &r_hi), heads_side(2 * lt)];
    let in_d = vec![(Pub::Below(s.d as u64), span(0, dl))];
    let in_f = vec![(Pub::Below(s.f as u64), span(0, fl))];
    let in_h = |lo: u32| vec![(Pub::Below(s.heads as u64), span(lo, lo + hl))];
    let mut causal_map = j_hi.iter().map(|&k| At::V(k)).collect::<Vec<_>>();
    causal_map.extend(r_hi.iter().map(|&k| At::V(k)));
    let mut in_sq = vec![(Pub::Below(s.heads as u64), span(2 * lt, sl))];
    if g > 0 {
        in_sq.insert(0, (Pub::Causal, causal_map));
    }

    // Every committed column, domain by domain.
    let mut cols: Vec<Vec<usize>> = Vec::new();
    let mut at = At2::default();
    let mut zmax = Vec::new();
    let new_dom = |cols: &mut Vec<Vec<usize>>, c: Vec<usize>| {
        cols.push(c);
        cols.len() - 1
    };
    at.emb_row = new_dom(&mut cols, b.ccols("emb row", 0, &rows, head::COLS));
    at.embed = new_dom(&mut cols, b.ccols("embed", el, &jt, emb::COLS));
    for _ in 0..s.n_layer {
        let mut d = [0usize; bd::COUNT];
        d[bd::LN1R] = new_dom(&mut cols, b.ccols("ln1 rows", lt, &rows, lnrow::COLS));
        d[bd::LN1] = new_dom(&mut cols, b.ccols("ln1", el, &jt, ln::COLS));
        d[bd::Q] = new_dom(&mut cols, b.ccols("q", el, &jt, qkv::COLS));
        d[bd::K] = new_dom(&mut cols, b.ccols("k", el, &jt, qkv::COLS));
        d[bd::V] = new_dom(&mut cols, b.ccols("v", el, &jt, qkv::COLS));
        d[bd::HEADS] = new_dom(&mut cols, b.ccols("heads", hl, &[heads_side(0)], head::COLS));
        d[bd::SCORES] = new_dom(&mut cols, b.ccols("scores", sl, &sq, scores::COLS));
        d[bd::SROW] = new_dom(&mut cols, b.ccols("score rows", rl, &[heads_side(lt)], srow::COLS));
        d[bd::MIX] = new_dom(&mut cols, b.ccols("mix", el, &jt, mix::COLS));
        d[bd::MIXR] = new_dom(&mut cols, b.ccols("mix rows", lt, &rows, qrow::COLS));
        d[bd::R1] = new_dom(&mut cols, b.ccols("r1", el, &jt, resid::COLS));
        d[bd::LN2R] = new_dom(&mut cols, b.ccols("ln2 rows", lt, &rows, lnrow::COLS));
        d[bd::LN2] = new_dom(&mut cols, b.ccols("ln2", el, &jt, ln::COLS));
        d[bd::MLP] = new_dom(&mut cols, b.ccols("mlp", ml, &it, mlp::COLS));
        d[bd::MLPR] = new_dom(&mut cols, b.ccols("mlp rows", lt, &rows, qrow::COLS));
        d[bd::R2] = new_dom(&mut cols, b.ccols("r2", el, &jt, resid::COLS));
        at.blocks.push(d);
        zmax.push(b.ccol("score rows' largest", rl, &[heads_side(lt)]));
    }
    at.hrows = new_dom(&mut cols, b.ccols("head rows", lr, &rows, lnrow::COLS));
    at.fln = new_dom(&mut cols, b.ccols("fln", hrl, &jt, ln::COLS));
    at.logits = new_dom(&mut cols, b.ccols("logits", vrl, &[Side::of(0, s.vocab)], logits::COLS));
    at.exc = new_dom(&mut cols, b.ccols("exceptions", le, &rows, fb::exc::COLS));
    let counts = [
        b.ccol("count range", RANGE_LOG, &rows),
        b.ccol("count GELU", s.gelu_log, &rows),
        b.ccol("count exceptions", le, &rows),
        b.ccol("count small", SMALL_LOG, &rows),
        b.ccol("count EXP", s.exp_log(), &rows),
    ];

    // The products' places, in order: the embedding's, each block's, the head's.
    let mut np = 0usize;
    let mut next = || {
        np += 1;
        np - 1
    };
    at.y1 = next();
    at.y2 = next();
    for _ in 0..s.n_layer {
        let p: [usize; 8] = core::array::from_fn(|_| next());
        at.bprod.push(p);
    }
    at.ysum = next();
    at.ysh = next();
    at.head = next();
    at.top = next();

    let cl = &cols;
    let scalar: Vec<At> = Vec::new();
    let eps_map = bits(EPS_WORD, HEADER_LOG);
    let mut domains: Vec<Domain<Kind>> = Vec::with_capacity(cols.len());
    let mut add = |name: &'static str, n: u32, degree: u32, kind: Kind, inputs: Vec<Src>, inside: Vec<(Pub, Vec<At>)>| {
        domains.push(Domain { name, n, degree, inputs, kind, inside });
    };

    // The embedding: the row of EMB_K's shift, then the values.
    let mut i = own(&cl[at.emb_row], 0);
    i.push(Src::W(w.emb_k, scalar.clone()));
    add("emb row", 0, 2, Kind::B(fb::Kind::Head), i, Vec::new());
    let mut i = own(&cl[at.embed], el);
    i.extend([Src::Y(at.y1), Src::Y(at.y2), Src::W(w.emb_c, span(0, dl))]);
    i.extend(of(&cl[at.emb_row], head::G, ROW, &scalar));
    i.push(Src::W(w.wpe, cat(span(0, el), bits(0, s.ctx_log() - lt))));
    add("embed", el, 5, Kind::Embed, i, in_d.clone());

    // The blocks.
    let row_d = span(dl, el);
    let row_f = span(fl, ml);
    let mut x_cells = (cl[at.embed][emb::E0], cl[at.embed][emb::E1]);
    let ln_row_kind = Kind::B(fb::Kind::LnRow { n: s.d as u64, pad: s.d as u64, bits: bits_d });
    for (l, d) in at.blocks.iter().enumerate() {
        let wl = &w.layers[l];
        let c = |k: usize| &cl[d[k]];
        let sum_d = |col: usize| Src::C(col, cat(halves(dl), span(0, lt)));
        let ln_row = |dr: usize, de: usize, xc: (usize, usize), k: usize| -> Vec<Src> {
            let mut i = own(c(dr), lt);
            i.extend([sum_d(xc.0), sum_d(xc.1), sum_d(c(de)[ln::DSQ]), sum_d(c(de)[ln::MARK]), sum_d(c(de)[ln::MV])]);
            i.extend([Src::W(w.header, eps_map.clone()), Src::W(k, scalar.clone())]);
            i
        };
        let ln_el = |dr: usize, de: usize, xc: (usize, usize), gain: usize, bias: usize| -> Vec<Src> {
            let mut i = own(c(de), el);
            i.extend([Src::C(xc.0, span(0, el)), Src::C(xc.1, span(0, el))]);
            i.extend([Src::C(c(dr)[lnrow::MEAN], row_d.clone()), Src::C(c(dr)[lnrow::INV], row_d.clone())]);
            i.extend(of(c(dr), lnrow::GL, ROW, &row_d));
            i.extend(of(c(dr), qrow::G, ROW, &row_d));
            i.extend([Src::W(gain, span(0, dl)), Src::W(bias, span(0, dl)), Src::P(Pub::Below(s.d as u64), span(0, dl))]);
            i
        };
        add("ln1 rows", lt, 3, ln_row_kind, ln_row(bd::LN1R, bd::LN1, x_cells, wl.attn_k), Vec::new());
        add("ln1", el, 6, Kind::B(fb::Kind::Ln { bits: bits_d }), ln_el(bd::LN1R, bd::LN1, x_cells, wl.ln1_g, wl.ln1_b), in_d.clone());
        for (which, (dq, bound)) in [(bd::Q, qkm), (bd::K, qkm), (bd::V, fb::V_MAX)].into_iter().enumerate() {
            let part = cat(span(0, dl), bits(which, 2));
            let mut i = own(c(dq), el);
            i.extend([Src::Y(at.bprod[l][prod::Q + which]), Src::W(wl.attn_m, part.clone()), Src::W(wl.attn_b, part)]);
            i.extend(of(c(bd::LN1R), qrow::GN, ROW, &row_d));
            add(bd::NAMES[dq], el, 6, Kind::B(fb::Kind::Qkv { bound }), i, in_d.clone());
        }
        let mut i = own(c(bd::HEADS), hl);
        i.push(Src::W(wl.score_k, span(0, hl)));
        add("heads", hl, 3, Kind::B(fb::Kind::Head), i, in_h(0));
        let hv = span(2 * lt, sl);
        let rh = span(lt, sl);
        let mut i = own(c(bd::SCORES), sl);
        i.extend([Src::Y(at.bprod[l][prod::SCORES]), Src::W(wl.score_m, hv.clone())]);
        i.extend(of(c(bd::HEADS), head::G, ROW, &hv));
        i.extend([Src::C(zmax[l], rh.clone()), Src::C(c(bd::SROW)[srow::INV], rh), Src::P(Pub::Causal, span(0, 2 * lt))]);
        add("scores", sl, 5, Kind::B(fb::Kind::Scores { n_exp: s.n_exp as u64 }), i, in_sq.clone());
        let mut i = own(c(bd::SROW), rl);
        let ssum = |col: usize| Src::C(col, cat(halves(lt), span(0, rl)));
        i.extend([ssum(c(bd::SCORES)[scores::E]), ssum(c(bd::SCORES)[scores::MARK])]);
        add("score rows", rl, 4, Kind::B(fb::Kind::SRow), i, in_h(lt));
        let mut i = own(c(bd::MIX), el);
        i.push(Src::Y(at.bprod[l][prod::MIX]));
        i.extend(of(c(bd::MIXR), qrow::G, ROW, &row_d));
        add("mix", el, 6, Kind::B(fb::Kind::Mix { bits: bits_d }), i, in_d.clone());
        let q_row = |dr: usize, de: usize, mark: usize, mv: usize, k_log: u32, k: usize| -> Vec<Src> {
            let mut i = own(c(dr), lt);
            let sm = |col: usize| Src::C(col, cat(halves(k_log), span(0, lt)));
            i.extend([sm(c(de)[mark]), sm(c(de)[mv]), Src::W(k, scalar.clone())]);
            i
        };
        add("mix rows", lt, 3, Kind::B(fb::Kind::QRow { bits: bits_d }), q_row(bd::MIXR, bd::MIX, mix::MARK, mix::MV, dl, wl.proj_k), Vec::new());
        let resid_in = |dd: usize, p: usize, m: usize, bias: usize, dr: usize, xc: (usize, usize)| -> Vec<Src> {
            let mut i = own(c(dd), el);
            i.extend([Src::Y(p), Src::W(m, span(0, dl)), Src::W(bias, span(0, dl))]);
            i.extend(of(c(dr), qrow::GN, ROW, &row_d));
            i.extend([Src::C(xc.0, span(0, el)), Src::C(xc.1, span(0, el))]);
            i
        };
        add("r1", el, 6, Kind::B(fb::Kind::Resid), resid_in(bd::R1, at.bprod[l][prod::PROJ], wl.proj_m, wl.proj_b, bd::MIXR, x_cells), in_d.clone());
        let r1_cells = (c(bd::R1)[resid::E0], c(bd::R1)[resid::E1]);
        add("ln2 rows", lt, 3, ln_row_kind, ln_row(bd::LN2R, bd::LN2, r1_cells, wl.fc_k), Vec::new());
        add("ln2", el, 6, Kind::B(fb::Kind::Ln { bits: bits_d }), ln_el(bd::LN2R, bd::LN2, r1_cells, wl.ln2_g, wl.ln2_b), in_d.clone());
        let mut i = own(c(bd::MLP), ml);
        i.extend([Src::Y(at.bprod[l][prod::FC]), Src::W(wl.fc_m, span(0, fl)), Src::W(wl.fc_b, span(0, fl))]);
        i.extend(of(c(bd::LN2R), qrow::GN, ROW, &row_f));
        i.extend(of(c(bd::MLPR), qrow::G, ROW, &row_f));
        i.push(Src::P(Pub::Below(s.f as u64), span(0, fl)));
        add("mlp", ml, 7, Kind::B(fb::Kind::Mlp { bits: bits_f, half_gelu: bdims.half_gelu() }), i, in_f.clone());
        add("mlp rows", lt, 3, Kind::B(fb::Kind::QRow { bits: bits_f }), q_row(bd::MLPR, bd::MLP, mlp::MARK, mlp::MV, fl, wl.mproj_k), Vec::new());
        add("r2", el, 6, Kind::B(fb::Kind::Resid), resid_in(bd::R2, at.bprod[l][prod::MPROJ], wl.mproj_m, wl.mproj_b, bd::MLPR, r1_cells), in_d.clone());
        x_cells = (c(bd::R2)[resid::E0], c(bd::R2)[resid::E1]);
    }

    // The head: the final LayerNorm's rows and elements at the positions before each reply token, the logits.
    let row_h = span(dl, hrl);
    let ch = &cl[at.hrows];
    let cf = &cl[at.fln];
    let sum_h = |col: usize| Src::C(col, cat(halves(dl), span(0, lr)));
    let mut i = own(ch, lr);
    i.extend([Src::Y(at.ysum), Src::P(Pub::Zero, Vec::new()), sum_h(cf[ln::DSQ]), sum_h(cf[ln::MARK]), sum_h(cf[ln::MV])]);
    i.extend([Src::W(w.header, eps_map.clone()), Src::W(w.head_k, scalar.clone())]);
    add("head rows", lr, 3, ln_row_kind, i, Vec::new());
    let mut i = own(cf, hrl);
    i.extend([Src::Y(at.ysh), Src::P(Pub::Zero, Vec::new())]);
    i.extend([Src::C(ch[lnrow::MEAN], row_h.clone()), Src::C(ch[lnrow::INV], row_h.clone())]);
    i.extend(of(ch, lnrow::GL, ROW, &row_h));
    i.extend(of(ch, qrow::G, ROW, &row_h));
    i.extend([Src::W(w.lnf_g, span(0, dl)), Src::W(w.lnf_b, span(0, dl)), Src::P(Pub::Below(s.d as u64), span(0, dl))]);
    add("fln", hrl, 6, Kind::B(fb::Kind::Ln { bits: bits_d }), i, in_d.clone());
    let mut i = own(&cl[at.logits], vrl);
    i.extend([Src::Y(at.head), Src::W(w.head_m, span(0, vl))]);
    i.extend(of(ch, qrow::GN, ROW, &span(vl, vrl)));
    i.extend([Src::Y(at.top), Src::P(Pub::Less { list: List::Reply, v_log: vl }, span(0, vrl))]);
    add("logits", vrl, 5, Kind::Logits, i, vec![(Pub::Below(s.vocab as u64), span(0, vl))]);
    add("exceptions", le, 2, Kind::B(fb::Kind::Exc), own(&cl[at.exc], le), Vec::new());

    // The products, in the order of their places.
    let mut products: Vec<Product> = Vec::with_capacity(np);
    let one_hot_in = Opd::Pub { p: Pub::OneHot { list: List::Input, v_log: vl }, slots: cat_s(&[slots_s(0, vl), slots_o(dl, el)]) };
    products.push(Product {
        dom: at.embed,
        k: vl,
        batch: Vec::new(),
        a: opd(&[(Ref::W(w.head_w), 1)], 0, cat_s(&[slots_o(0, dl), slots_s(0, vl)])),
        b: one_hot_in.clone(),
    });
    products.push(Product { dom: at.embed, k: vl, batch: Vec::new(), a: opd(&[(Ref::W(w.emb_m), 1)], 0, slots_s(0, vl)), b: one_hot_in });
    for (l, d) in at.blocks.iter().enumerate() {
        let wl = &w.layers[l];
        let c = |k: usize| &cl[d[k]];
        let act = |de: usize, cell: usize, amax: i64, k: u32, out: Vec<Slot>| opd(&[(Ref::C(c(de)[cell]), 1)], -amax, cat_s(&[slots_s(0, k), out]));
        let row_out = slots_o(dl, el);
        for which in 0..3usize {
            products.push(Product {
                dom: d[bd::Q + which],
                k: dl,
                batch: Vec::new(),
                a: act(bd::LN1, ln::CELL, amax_d, dl, row_out.clone()),
                b: opd(&[(Ref::W(wl.attn_w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, dl), slots_bits(which, 2)])),
            });
        }
        let qk = qkm as i64;
        // A row's index is the place in the head, then the head: `n_embd` is `n_head` heads of 2^dh_log.
        debug_assert_eq!(dl, dhl + hl);
        products.push(Product {
            dom: d[bd::SCORES],
            k: dhl,
            batch: (2 * lt..sl).collect(),
            a: opd(&[(Ref::C(c(bd::Q)[qkv::CELL]), 1)], -qk, cat_s(&[slots_s(0, dhl), slots_b(0, hl), slots_o(lt, 2 * lt)])),
            b: opd(&[(Ref::C(c(bd::K)[qkv::CELL]), 1)], -qk, cat_s(&[slots_s(0, dhl), slots_b(0, hl), slots_o(0, lt)])),
        });
        products.push(Product {
            dom: d[bd::MIX],
            k: lt,
            batch: (dhl..dhl + hl).collect(),
            a: opd(
                &[(Ref::C(c(bd::SCORES)[scores::P0]), 1), (Ref::C(c(bd::SCORES)[scores::P1]), 1 << 16)],
                0,
                cat_s(&[slots_s(0, lt), slots_o(dl, el), slots_b(0, hl)]),
            ),
            b: opd(&[(Ref::C(c(bd::V)[qkv::CELL]), 1)], -(fb::V_MAX as i64), cat_s(&[slots_o(0, dhl), slots_b(0, hl), slots_s(0, lt)])),
        });
        products.push(Product {
            dom: d[bd::R1],
            k: dl,
            batch: Vec::new(),
            a: act(bd::MIX, mix::CELL, amax_d, dl, row_out.clone()),
            b: opd(&[(Ref::W(wl.proj_w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, dl)])),
        });
        products.push(Product {
            dom: d[bd::MLP],
            k: dl,
            batch: Vec::new(),
            a: act(bd::LN2, ln::CELL, amax_d, dl, slots_o(fl, ml)),
            b: opd(&[(Ref::W(wl.fc_w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, fl)])),
        });
        products.push(Product {
            dom: d[bd::R2],
            k: fl,
            batch: Vec::new(),
            a: act(bd::MLP, mlp::CELL, amax_f, fl, row_out),
            b: opd(&[(Ref::W(wl.mproj_w), 1)], 0, cat_s(&[slots_s(0, fl), slots_o(0, dl)])),
        });
    }
    let last = &cl[at.blocks[s.n_layer - 1][bd::R2]];
    let e_parts = [(Ref::C(last[resid::E0]), 1), (Ref::C(last[resid::E1]), 1 << 16)];
    let shift = Pub::Shift { k: dims.p() as u64 - 1, t_log: lt };
    products.push(Product {
        dom: at.hrows,
        k: dl + lt,
        batch: Vec::new(),
        a: opd(&e_parts, 0, slots_s(0, dl + lt)),
        b: Opd::Pub { p: shift, slots: cat_s(&[slots_s(dl, dl + lt), slots_o(0, lr)]) },
    });
    products.push(Product {
        dom: at.fln,
        k: lt,
        batch: Vec::new(),
        a: opd(&e_parts, 0, cat_s(&[slots_o(0, dl), slots_s(0, lt)])),
        b: Opd::Pub { p: shift, slots: cat_s(&[slots_s(0, lt), slots_o(dl, hrl)]) },
    });
    products.push(Product {
        dom: at.logits,
        k: dl,
        batch: Vec::new(),
        a: opd(&[(Ref::C(cf[ln::CELL]), 1)], -amax_d, cat_s(&[slots_s(0, dl), slots_o(vl, vrl)])),
        b: opd(&[(Ref::W(w.head_w), 1)], 0, cat_s(&[slots_s(0, dl), slots_o(0, vl)])),
    });
    let cv = &cl[at.logits];
    products.push(Product {
        dom: at.logits,
        k: vl,
        batch: (vl..vrl).collect(),
        a: opd(&[(Ref::C(cv[logits::E0]), 1), (Ref::C(cv[logits::E1]), 1 << 16)], 0, cat_s(&[slots_s(0, vl), slots_b(0, lr)])),
        b: Opd::Pub { p: Pub::OneHot { list: List::Reply, v_log: vl }, slots: cat_s(&[slots_s(0, vl), slots_b(0, lr)]) },
    });
    assert_eq!(products.len(), np, "every product at its place");

    let ex = &cols[at.exc];
    let sides = Sides { counts, gelu: w.gelu, exp: w.exp, exc: [ex[0], ex[1], ex[2], ex[3]] };
    let circuit = Circuit { segs: b.segs, wsegs: b.wsegs, ccols: b.ccols, wcols: b.wcols, domains, products, sides };
    circuit.check();
    let expect = |d: usize, n: usize| assert_eq!(circuit.domains[d].inputs.len(), n, "the inputs of {}", circuit.domains[d].name);
    expect(at.emb_row, head::INPUTS);
    expect(at.embed, emb::INPUTS);
    for d in &at.blocks {
        for (k, n) in [
            (bd::LN1R, lnrow::INPUTS),
            (bd::LN1, ln::INPUTS),
            (bd::Q, qkv::INPUTS),
            (bd::HEADS, head::INPUTS),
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
}
