//! The witness of a whole request of the rotated decoders' template (milestone M29, `tensor_model::rotary`) with
//! Gemma 3's integers, and `R`'s values, from crates/gemma3's weights file and forward pass (`SPEC-0004`).
//!
//! As [`crate::witness`] for GPT-2: the forward pass of crates/gemma3 first, its products' rows in parallel
//! ([`crate::witness::Rows`]); then every committed column, the embedding, each block and the head in parts that
//! each start from crates/gemma3's residual stream before them, every operation by its module of [`crate::ops`] in
//! the order of the template; the residual stream after every half of every block, and the logits, compared with
//! crates/gemma3's; then the uses of the tables' rows and the exceptions ([`crate::witness::finish`]).
//!
//! **Llama 3 (milestone M30).** The same witness, of the template's form for Llama 3's integers (`SPEC-0005`), from
//! crates/llama3's weights file and forward pass: the modules read either file through one view of its arrays
//! ([`RW`]), and Llama 3's block takes its queries and keys from [`crate::ops::linear::r_qk`] and its residual's
//! additions from [`crate::ops::residual::r_add`].
use intgemma3_model::weights::{Norm as GNorm, Weights as GWeights};
use intgemma3_model::Model as GModel;
use intgpt2_model::Logits;
use intllama3_model::weights::{Norm as LNorm, Weights as LWeights};
use intllama3_model::Model as LModel;
use tensor_model::circuit::{Circuit, Col, SegSpec};
use tensor_model::desc::Desc;
use tensor_model::gpt2::Dims;
use tensor_model::kinds::Kind;
use tensor_model::pubs::Publics;
use tensor_model::rotary::{model, rd, rp, weights_circuit, Model as RModel, Sizes, WAt, NONE};
use tensor_verify::field::Gl;

use crate::ops::attention::r_attention;
use crate::ops::embedding::r_embedding;
use crate::ops::gated::gated;
use crate::ops::head::r_head_part;
use crate::ops::linear::{linear, r_outputs1, r_qk, r_values, y_seg};
use crate::ops::residual::{post, r_add};
use crate::ops::rmsnorm::{norm, qk};
use crate::ops::rotation::rotate;
use crate::prover::Tables;
use crate::store::Locator;
use crate::witness::{finish, request_shape, run_parts, segs_of, stores, Counter, CpuCounter, Done, Finished, Laps, Outs, Prepared, RData, Rows, Stages, Statement, Values, Wr};

/// Whether the weights file `bytes` holds Gemma 3's integers (`SPEC-0004`): its magic.
pub fn is_gemma3(bytes: &[u8]) -> bool {
    bytes.starts_with(intgemma3_model::weights::MAGIC)
}

/// Whether the weights file `bytes` holds Llama 3's integers (`SPEC-0005`, milestone M30): its magic.
pub fn is_llama3(bytes: &[u8]) -> bool {
    bytes.starts_with(intllama3_model::MAGIC)
}

/// A norm of a weights file of the rotated decoders, as the witness reads it: its gains and its epsilon.
#[derive(Clone, Copy)]
pub struct NormW<'a> {
    pub g: &'a [i32],
    pub eps: i64,
}

/// A block of a weights file of the rotated decoders, as the witness reads it (milestone M30): Gemma 3's
/// (`SPEC-0004`), or Llama 3's (`SPEC-0005`), which has no norms on the queries and keys or after a half block
/// (`None`) and whose blocks all look at every position before theirs (`local` false).
pub struct LayerW<'a> {
    pub local: bool,
    pub n1: NormW<'a>,
    pub attn_k: u32,
    pub attn_m: &'a [i32],
    pub qn: Option<NormW<'a>>,
    pub q_shift: &'a [u32],
    pub kn: Option<NormW<'a>>,
    pub k_shift: &'a [u32],
    pub score_m: &'a [i32],
    pub score_k: &'a [u32],
    pub proj_k: u32,
    pub proj_m: &'a [i32],
    /// The norm after the attention: Gemma 3's `N2`.
    pub post_attn: Option<NormW<'a>>,
    /// The norm before the MLP: Gemma 3's `N3`, Llama 3's `N2`.
    pub pre_mlp: NormW<'a>,
    pub fc_k: u32,
    pub fc_m: &'a [i32],
    pub mproj_k: u32,
    pub mproj_m: &'a [i32],
    /// The norm after the MLP: Gemma 3's `N4`.
    pub post_mlp: Option<NormW<'a>>,
    pub attn_w: &'a [u8],
    pub proj_w: &'a [u8],
    pub fc_w: &'a [u8],
    pub mproj_w: &'a [u8],
}

/// A weights file of the rotated decoders, as the witness reads it: Gemma 3's or, since milestone M30, Llama 3's.
pub struct RW<'a> {
    pub exp: &'a [i32],
    /// The activation's table: Gemma 3's `GELU`, Llama 3's `SILU`.
    pub act: &'a [i32],
    /// The rotation's tables of the blocks whose `LOCAL` is 0 and 1: Llama 3's one pair in both.
    pub rot_cos: [&'a [i32]; 2],
    pub rot_sin: [&'a [i32]; 2],
    pub layers: Vec<LayerW<'a>>,
    pub nf: NormW<'a>,
    pub head_k: u32,
    pub head_m: &'a [i32],
    pub emb_k: u32,
    pub emb_m: &'a [i32],
    pub emb_c: &'a [i32],
    pub emb_b: &'a [i32],
    pub head_w: &'a [u8],
    /// The embedding's matrix: `HEAD_W`, or Llama 3's `EMB_W` where the file does not tie the two.
    pub emb_w: &'a [u8],
}

fn gn(x: &GNorm) -> NormW<'_> {
    NormW { g: &x.g, eps: x.eps }
}

fn ln(x: &LNorm) -> NormW<'_> {
    NormW { g: &x.g, eps: x.eps }
}

impl<'a> RW<'a> {
    /// The arrays of Gemma 3's weights file (`SPEC-0004`).
    pub fn gemma3(w: &'a GWeights<'_>) -> RW<'a> {
        let layers = w
            .layers
            .iter()
            .map(|l| LayerW {
                local: l.local,
                n1: gn(&l.n1),
                attn_k: l.attn_k,
                attn_m: &l.attn_m,
                qn: Some(gn(&l.qn)),
                q_shift: &l.q_shift,
                kn: Some(gn(&l.kn)),
                k_shift: &l.k_shift,
                score_m: &l.score_m,
                score_k: &l.score_k,
                proj_k: l.proj_k,
                proj_m: &l.proj_m,
                post_attn: Some(gn(&l.n2)),
                pre_mlp: gn(&l.n3),
                fc_k: l.fc_k,
                fc_m: &l.fc_m,
                mproj_k: l.mproj_k,
                mproj_m: &l.mproj_m,
                post_mlp: Some(gn(&l.n4)),
                attn_w: l.attn_w,
                proj_w: l.proj_w,
                fc_w: l.fc_w,
                mproj_w: l.mproj_w,
            })
            .collect();
        RW {
            exp: &w.exp,
            act: &w.gelu,
            rot_cos: [&w.rot_cos[0], &w.rot_cos[1]],
            rot_sin: [&w.rot_sin[0], &w.rot_sin[1]],
            layers,
            nf: gn(&w.nf),
            head_k: w.head_k,
            head_m: &w.head_m,
            emb_k: w.emb_k,
            emb_m: &w.emb_m,
            emb_c: &w.emb_c,
            emb_b: &w.emb_b,
            head_w: w.head_w,
            emb_w: w.head_w,
        }
    }

    /// The arrays of Llama 3's weights file (`SPEC-0005`, milestone M30).
    pub fn llama3(w: &'a LWeights<'_>) -> RW<'a> {
        let layers = w
            .layers
            .iter()
            .map(|l| LayerW {
                local: false,
                n1: ln(&l.n1),
                attn_k: l.attn_k,
                attn_m: &l.attn_m,
                qn: None,
                q_shift: &l.q_shift,
                kn: None,
                k_shift: &l.k_shift,
                score_m: &l.score_m,
                score_k: &l.score_k,
                proj_k: l.proj_k,
                proj_m: &l.proj_m,
                post_attn: None,
                pre_mlp: ln(&l.n2),
                fc_k: l.fc_k,
                fc_m: &l.fc_m,
                mproj_k: l.mproj_k,
                mproj_m: &l.mproj_m,
                post_mlp: None,
                attn_w: l.attn_w,
                proj_w: l.proj_w,
                fc_w: l.fc_w,
                mproj_w: l.mproj_w,
            })
            .collect();
        RW {
            exp: &w.exp,
            act: &w.silu,
            rot_cos: [&w.rot_cos, &w.rot_cos],
            rot_sin: [&w.rot_sin, &w.rot_sin],
            layers,
            nf: ln(&w.nf),
            head_k: w.head_k,
            head_m: &w.head_m,
            emb_k: w.emb_k,
            emb_m: &w.emb_m,
            emb_c: &w.emb_c,
            emb_b: &w.emb_b,
            head_w: w.head_w,
            emb_w: w.emb_w,
        }
    }
}

impl Statement for RModel {
    fn circuit(&self) -> &Circuit<Kind> {
        &self.circuit
    }
    fn dims(&self) -> Dims {
        self.dims
    }
    fn id(&self) -> Vec<u8> {
        self.sizes.id()
    }
    fn semantics(&self) -> &'static [u8] {
        self.sizes.semantics()
    }
    fn cols(&self) -> &[Vec<usize>] {
        &self.cols
    }
    fn exc(&self) -> usize {
        self.at.exc
    }
    fn logits(&self) -> usize {
        self.at.logits
    }
    fn head(&self) -> usize {
        self.at.head
    }
    fn counts(&self) -> [usize; 5] {
        self.counts
    }
    fn vocab(&self) -> usize {
        self.sizes.vocab
    }
    fn n_layer(&self) -> usize {
        self.sizes.n_layer
    }
    fn gelu_log(&self) -> u32 {
        self.sizes.gelu_log
    }
    fn exp_log(&self) -> u32 {
        self.sizes.exp_log()
    }
    fn top(&self) -> usize {
        self.at.top
    }
    fn gelu_col(&self) -> usize {
        self.w.gelu
    }
    fn v_log(&self) -> u32 {
        self.sizes.v_log()
    }
}

/// The sizes of the description `desc`, a model of this template, which must be the weights file's: its header's
/// sizes and window, its rotation's tables' rows ([`Sizes::ctx`]), and each block's `LOCAL`.
pub fn described(desc: &[u8], w: &GWeights) -> Result<Sizes, String> {
    let s = Desc::parse(desc).and_then(|d| d.rotary_sizes())?;
    let c = &w.cfg;
    let file = [c.n_layer, c.n_embd, c.n_head, c.n_kv_head, c.d_head, c.d_mlp, c.vocab, c.n_ctx, c.n_exp, c.n_gelu, c.window];
    let want = [s.n_layer, s.d, s.heads, s.kv_heads, s.dh, s.f, s.vocab, s.ctx(), s.n_exp, 1usize << s.gelu_log, s.window];
    if file != want {
        return Err(format!("the description's sizes {want:?} are not the weights file's {file:?} (n_layer, n_embd, n_head, n_kv_head, d_head, d_mlp, vocab, n_ctx, n_exp, n_gelu, window)"));
    }
    if let Some(l) = (0..s.n_layer).find(|&l| w.layers[l].local != s.is_local(l)) {
        return Err(format!("block {l}'s LOCAL in the weights file is not the description's window"));
    }
    Ok(s)
}

/// The sizes of the description `desc`, a model of Llama 3's integers (milestone M30), which must be the weights
/// file's: its header's sizes, its rotation's tables' rows ([`Sizes::ctx`]) and whether it ties the embedding.
pub fn described_llama(desc: &[u8], w: &LWeights) -> Result<Sizes, String> {
    let s = Desc::parse(desc).and_then(|d| d.llama_sizes())?;
    let c = &w.cfg;
    let file = [c.n_layer, c.n_embd, c.n_head, c.n_kv_head, c.d_head, c.d_mlp, c.vocab, c.n_ctx, c.n_exp, c.n_silu, c.tied as usize];
    let want = [s.n_layer, s.d, s.heads, s.kv_heads, s.dh, s.f, s.vocab, s.ctx(), s.n_exp, 1usize << s.gelu_log, s.tied() as usize];
    if file != want {
        return Err(format!("the description's sizes {want:?} are not the weights file's {file:?} (n_layer, n_embd, n_head, n_kv_head, d_head, d_mlp, vocab, n_ctx, n_exp, n_silu, tied)"));
    }
    Ok(s)
}

/// `R`'s layout and each of its columns' values, read from the weights file `file` (read as `rw`) of the model of
/// sizes `s`: every array of `SPEC-0004` (of `SPEC-0005` in Llama 3's form, milestone M30) at its places
/// (`tensor_model::rotary::weights`), the header's 16 words as they are. A column the form does not have is
/// [`NONE`] in the layout and has no values.
pub fn r_columns<'a>(file: &'a [u8], rw: &RW<'a>, s: &Sizes) -> Result<(Vec<SegSpec>, Vec<Col>, WAt, Vec<Values<'a>>), String> {
    if file.len() as u64 != tensor_model::rotary::file_bytes(s) {
        return Err("the file is not of its header's size".into());
    }
    let (wsegs, wcols, w) = weights_circuit(s);
    let mut vals: Vec<Option<Values<'a>>> = (0..wcols.len()).map(|_| None).collect();
    let (dl, fl, hf) = (s.d_log(), s.f_log(), s.hf_log());
    let (d, f, dh, half) = (s.d, s.f, s.dh, s.half());
    let (hq, g) = (s.heads, s.kv_heads);
    let ci = hf + 1;
    let al = ci + s.h_log();
    let (dm, fm, im) = ((1usize << dl) - 1, (1usize << fl) - 1, (1usize << hf) - 1);
    let d_att = hq * dh;
    let header: Vec<u32> = (0..16).map(|k| u32::from_le_bytes([file[4 * k], file[4 * k + 1], file[4 * k + 2], file[4 * k + 3]])).collect();
    let int = |x: i32| Gl::from_i64(x as i64);
    let i8v = |x: u8| Gl::from_i64(x as i8 as i64);
    let vector = |v: &'a [i32]| -> Values<'a> { Box::new(move |i| int(v[i])) };
    let shifts = |v: &'a [u32]| -> Values<'a> { Box::new(move |i| Gl(v[i] as u64)) };
    let scalar = |v: i64| -> Values<'a> { Box::new(move |_| Gl::from_i64(v)) };
    // A head's entry `(i, b)` at the column's index `i + 2^hf b` (+ more above): `c = b half + i`.
    let c_of = move |i: usize| (i & im) + ((i >> hf) & 1) * half;
    let mut put = |col: usize, v: Values<'a>| {
        if col != NONE {
            vals[col] = Some(v);
        }
    };
    put(w.header, Box::new(move |i| Gl(header[i] as u64)));
    put(w.exp, vector(rw.exp));
    put(w.gelu, vector(rw.act));
    for k in 0..2 {
        let (cs, sn) = (rw.rot_cos[k], rw.rot_sin[k]);
        // (i, t): entry t half + i of the file's table.
        put(w.rot_cos[k], Box::new(move |i| int(cs[(i >> hf) * half + (i & im)])));
        put(w.rot_sin[k], Box::new(move |i| int(sn[(i >> hf) * half + (i & im)])));
    }
    for (l, layer) in rw.layers.iter().enumerate() {
        let c = &w.layers[l];
        put(c.local, scalar(layer.local as i64));
        put(c.n1_eps, scalar(layer.n1.eps));
        put(c.n1_g, vector(layer.n1.g));
        put(c.attn_k, scalar(layer.attn_k as i64));
        let am = layer.attn_m;
        // (i, b, head): the row `(first + head) d_head + c` of ATTN_M.
        for (col, first) in [(c.attn_m_q, 0), (c.attn_m_k, hq), (c.attn_m_v, hq + g)] {
            put(col, Box::new(move |i| int(am[(first + (i >> ci)) * dh + c_of(i)])));
        }
        if let Some(qn) = layer.qn {
            put(c.qn_eps, scalar(qn.eps));
            let qg = qn.g;
            put(c.qn_g, Box::new(move |i| int(qg[c_of(i)])));
        }
        put(c.q_shift, shifts(layer.q_shift));
        if let Some(kn) = layer.kn {
            put(c.kn_eps, scalar(kn.eps));
            let kg = kn.g;
            put(c.kn_g, Box::new(move |i| int(kg[c_of(i)])));
        }
        put(c.k_shift, shifts(layer.k_shift));
        put(c.score_m, vector(layer.score_m));
        put(c.score_k, shifts(layer.score_k));
        put(c.proj_k, scalar(layer.proj_k as i64));
        put(c.proj_m, vector(layer.proj_m));
        // The file's N2 is Gemma 3's norm after the attention and Llama 3's before the MLP, Gemma 3's N3 its norm
        // before the MLP.
        if let Some(n2) = layer.post_attn {
            put(c.n2_eps, scalar(n2.eps));
            put(c.n2_g, vector(n2.g));
        }
        let (pre_eps, pre_g) = if s.llama() { (c.n2_eps, c.n2_g) } else { (c.n3_eps, c.n3_g) };
        put(pre_eps, scalar(layer.pre_mlp.eps));
        put(pre_g, vector(layer.pre_mlp.g));
        put(c.fc_k, scalar(layer.fc_k as i64));
        let fcm = layer.fc_m;
        put(c.fc_m_g, Box::new(move |i| int(fcm[i])));
        put(c.fc_m_u, Box::new(move |i| int(fcm[f + i])));
        put(c.mproj_k, scalar(layer.mproj_k as i64));
        put(c.mproj_m, vector(layer.mproj_m));
        if let Some(n4) = layer.post_mlp {
            put(c.n4_eps, scalar(n4.eps));
            put(c.n4_g, vector(n4.g));
        }
        // (input j, i, b, head): the row `(first + head) d_head + c` of ATTN_W, its entry j.
        let aw = layer.attn_w;
        for (col, first) in [(c.attn_w_q, 0), (c.attn_w_k, hq), (c.attn_w_v, hq + g)] {
            put(
                col,
                Box::new(move |i| {
                    let e = i >> dl;
                    i8v(aw[((first + (e >> ci)) * dh + c_of(e)) * d + (i & dm)])
                }),
            );
        }
        // (i, b, head, output j): the row j of PROJ_W, its entry `head d_head + c`.
        let pw = layer.proj_w;
        put(c.proj_w, Box::new(move |i| i8v(pw[(i >> al) * d_att + ((i >> ci) & ((1 << (al - ci)) - 1)) * dh + c_of(i)])));
        // (input j, i): the row i of FC_W's first half (the gate's), of its second (the up's).
        let fw = layer.fc_w;
        put(c.fc_w_g, Box::new(move |i| i8v(fw[(i >> dl) * d + (i & dm)])));
        put(c.fc_w_u, Box::new(move |i| i8v(fw[(f + (i >> dl)) * d + (i & dm)])));
        let mw = layer.mproj_w;
        put(c.mproj_w, Box::new(move |i| i8v(mw[(i >> fl) * f + (i & fm)])));
    }
    put(w.nf_eps, scalar(rw.nf.eps));
    put(w.nf_g, vector(rw.nf.g));
    put(w.head_k, scalar(rw.head_k as i64));
    put(w.head_m, vector(rw.head_m));
    put(w.emb_k, scalar(rw.emb_k as i64));
    put(w.emb_m, vector(rw.emb_m));
    put(w.emb_c, vector(rw.emb_c));
    put(w.emb_b, vector(rw.emb_b));
    let hw = rw.head_w;
    put(w.head_w, Box::new(move |i| i8v(hw[(i >> dl) * d + (i & dm)])));
    // Llama 3's EMB_W where the file does not tie it to HEAD_W ([`NONE`] otherwise).
    let ew = rw.emb_w;
    put(w.emb_w, Box::new(move |i| i8v(ew[(i >> dl) * d + (i & dm)])));
    let vals = vals.into_iter().enumerate().map(|(c, v)| v.ok_or_else(|| format!("R's column {} has no values", wcols[c].name))).collect::<Result<Vec<_>, _>>()?;
    Ok((wsegs, wcols, w, vals))
}

impl RData {
    /// `R` of the weights file `file` of Gemma 3's integers, read as `gm`, for the model of the description `desc`,
    /// which must be of the file's sizes (milestone M29).
    pub fn gemma3(file: &[u8], gm: &GModel, desc: &[u8]) -> Result<RData, String> {
        let s = described(desc, &gm.w)?;
        let (wsegs, wcols, _, vals) = r_columns(file, &RW::gemma3(&gm.w), &s)?;
        let segs = segs_of(&wsegs, &wcols, &vals);
        Ok(RData::laid_out(wsegs, &wcols, segs, desc))
    }

    /// `R` of the weights file `file` of Llama 3's integers, read as `lm`, for the model of the description `desc`,
    /// which must be of the file's sizes (milestone M30).
    pub fn llama3(file: &[u8], lm: &LModel, desc: &[u8]) -> Result<RData, String> {
        let s = described_llama(desc, &lm.w)?;
        let (wsegs, wcols, _, vals) = r_columns(file, &RW::llama3(&lm.w), &s)?;
        let segs = segs_of(&wsegs, &wcols, &vals);
        Ok(RData::laid_out(wsegs, &wcols, segs, desc))
    }

    /// Gemma 3's `R` read from its weights file `file`, read as `gm`, both kept for the life of the process, when
    /// the proof reads it (milestone M30, [`RData::from_file`]).
    pub fn gemma3_mapped(file: &'static [u8], gm: &'static GModel<'static>, desc: &[u8]) -> Result<RData, String> {
        let s = described(desc, &gm.w)?;
        let (wsegs, wcols, _, vals) = r_columns(file, &RW::gemma3(&gm.w), &s)?;
        Ok(RData::from_file(wsegs, wcols, vals, desc))
    }

    /// Llama 3's `R` read from its weights file `file`, read as `lm`, both kept for the life of the process, when
    /// the proof reads it (milestone M30, [`RData::from_file`]).
    pub fn llama3_mapped(file: &'static [u8], lm: &'static LModel<'static>, desc: &[u8]) -> Result<RData, String> {
        let s = described_llama(desc, &lm.w)?;
        let (wsegs, wcols, _, vals) = r_columns(file, &RW::llama3(&lm.w), &s)?;
        Ok(RData::from_file(wsegs, wcols, vals, desc))
    }
}

/// `GELU`'s and `EXP`'s entries, as the prover's checks take them.
pub fn tables_of(gm: &GModel) -> Tables {
    tables_rw(&RW::gemma3(&gm.w))
}

/// The activation's table's and `EXP`'s entries of a file of the rotated decoders, as the prover's checks take them:
/// Llama 3's `SILU` in the place of Gemma 3's `GELU` (milestone M30).
pub fn tables_rw(rw: &RW) -> Tables {
    Tables { gelu: rw.act.iter().map(|&g| Gl::from_i64(g as i64)).collect(), exp: rw.exp.iter().map(|&g| Gl::from_i64(g as i64)).collect() }
}

/// The part of the witness that writes each segment of the cells: the embedding's domains part 0, block l's and its
/// column of the rows' largest scores part 1 + l, every other domain but the exceptions' the head's (the last).
pub fn owners(tm: &RModel, parts: usize) -> Vec<Option<usize>> {
    let circ = &tm.circuit;
    let mut owner: Vec<Option<usize>> = vec![None; circ.segs.len()];
    let mut own = |c: usize, part: usize| {
        for b in &circ.ccols[c].boxes {
            assert!(owner[b.seg].is_none() || owner[b.seg] == Some(part), "a segment of the cells written by two parts");
            owner[b.seg] = Some(part);
        }
    };
    for (d, cols) in tm.cols.iter().enumerate() {
        if d == tm.at.exc {
            continue;
        }
        let part = if d == tm.at.emb_row || d == tm.at.embed {
            0
        } else if let Some(l) = tm.at.blocks.iter().position(|b| b.contains(&d)) {
            1 + l
        } else {
            parts - 1
        };
        for &c in cols {
            own(c, part);
        }
    }
    for (l, &c) in tm.zmax.iter().enumerate() {
        own(c, 1 + l);
    }
    owner
}

/// Block `l` on its input `xs`, the template on the witness's side: each operation's module ([`crate::ops`]) in the
/// order of the statement's (`tensor_model::rotary::model`). Writes its columns and its products' outputs; returns
/// its two outputs.
fn block(w: &mut Wr, tm: &RModel, rw: &RW, l: usize, xs: &[i64], ys: &mut Outs) -> (Vec<i64>, Vec<i64>) {
    let s = &tm.sizes;
    let layer = &rw.layers[l];
    let dm = &tm.at.blocks[l];
    let pr = &tm.at.bprod[l];
    let lt = tm.dims.log_t;
    let (tn, d, dl, f) = (1usize << lt, s.d, s.d_log(), s.f);
    let r1 = (s.heads + 2 * s.kv_heads) * s.dh;

    // 1, 2. RMSNorm 1 and Quantise.
    let (a1, s1) = norm(w, dm[rd::N1R], dm[rd::N1], d, dl, s.bits_d(), xs, s.res_max(), layer.n1.g, layer.n1.eps, layer.attn_k);

    // 3, 4. Product 1: the queries and keys requantised, clamped (Gemma 3: normalised) and rotated; the values.
    let y = linear(layer.attn_w, r1, d, &a1);
    r_outputs1(tm, rw, l, &y, ys);
    let before = |w: &mut Wr, keys: bool| if s.llama() { r_qk(w, tm, rw, l, keys, &y, &s1) } else { qk(w, tm, rw, l, keys, &y, &s1) };
    let qo = before(w, false);
    let qr = rotate(w, tm, rw, l, false, &qo);
    let ko = before(w, true);
    let kr = rotate(w, tm, rw, l, true, &ko);
    let vv = r_values(w, tm, rw, l, &y, &s1);

    // 5, 6, 7. The heads' shifts, product 2 (the scores), the weights in each row's window, product 3 and Quantise.
    let (a_mix, s_mix) = r_attention(w, tm, rw, l, &qr, &kr, &vv, ys);

    // 8 (Gemma 3: and 9). Product 4, its norm, and the first addition to the residual.
    let y = linear(layer.proj_w, d, s.d_att(), &a_mix);
    ys.push((pr[rp::PROJ], y_seg(&y, d, dl, tn)));
    let x1 = match layer.post_attn {
        Some(nm) => post(w, dm[rd::R1], dm[rd::R1R], d, dl, xs, &y, layer.proj_m, layer.proj_k, &s_mix, nm),
        None => r_add(w, dm[rd::R1], d, dl, xs, &y, layer.proj_m, layer.proj_k, &s_mix),
    };

    // 4.9, steps 1 to 5. The norm before the MLP and Quantise, product 5, the gated MLP and Quantise.
    let (a3, s3) = norm(w, dm[rd::N3R], dm[rd::N3], d, dl, s.bits_d(), &x1, s.res_max(), layer.pre_mlp.g, layer.pre_mlp.eps, layer.fc_k);
    let y = linear(layer.fc_w, 2 * f, d, &a3);
    let (a_mlp, s_mlp) = gated(w, tm, rw, l, &y, &s3, ys);

    // 6 (Gemma 3: and 7). Product 6, its norm, and the second addition to the residual.
    let y = linear(layer.mproj_w, d, f, &a_mlp);
    ys.push((pr[rp::MPROJ], y_seg(&y, d, dl, tn)));
    let x2 = match layer.post_mlp {
        Some(nm) => post(w, dm[rd::R2], dm[rd::R2R], d, dl, &x1, &y, layer.mproj_m, layer.mproj_k, &s_mlp, nm),
        None => r_add(w, dm[rd::R2], d, dl, &x1, &y, layer.mproj_m, layer.mproj_k, &s_mlp),
    };
    (x1, x2)
}

/// The witness of a request of the rotated decoders' template, in memory ([`prepare_in`]).
pub fn prepare(gm: &GModel, rd: &RData, prompt: &[u32], reply: &[u32]) -> Result<Prepared<RModel>, String> {
    prepare_in(gm, rd, prompt, reply, None)
}

/// A request's witness, the cells and the outputs in memory or in two mapped files of `dir`
/// ([`crate::witness::prepare_in`]).
pub fn prepare_in(gm: &GModel, rd: &RData, prompt: &[u32], reply: &[u32], dir: Option<&std::path::Path>) -> Result<Prepared<RModel>, String> {
    prepare_with(gm, rd, prompt, reply, dir, &mut CpuCounter)
}

/// [`prepare_in`] with the count of an engine ([`Counter`]).
pub fn prepare_with(gm: &GModel, rd: &RData, prompt: &[u32], reply: &[u32], dir: Option<&std::path::Path>, counter: &mut impl Counter) -> Result<Prepared<RModel>, String> {
    let s = described(&rd.desc, &gm.w)?;
    let forward = |tokens: &[u32], obs: &mut Stages| {
        let mut st = gm.start();
        gm.extend(&mut st, tokens, Logits::All, &mut Rows, obs).map_err(|e| format!("the forward pass: {e:?}"))
    };
    let model = Forward { name: "crates/gemma3", lap: "the forward pass of crates/gemma3", run: &forward };
    prepare_rw(&RW::gemma3(&gm.w), s, model, rd, prompt, reply, dir, counter)
}

/// The witness of a request of Llama 3's form of the template (milestone M30), in memory ([`prepare_llama_in`]).
pub fn prepare_llama(lm: &LModel, rd: &RData, prompt: &[u32], reply: &[u32]) -> Result<Prepared<RModel>, String> {
    prepare_llama_in(lm, rd, prompt, reply, None)
}

/// A request's witness of Llama 3's form, the cells and the outputs in memory or in two mapped files of `dir`.
pub fn prepare_llama_in(lm: &LModel, rd: &RData, prompt: &[u32], reply: &[u32], dir: Option<&std::path::Path>) -> Result<Prepared<RModel>, String> {
    prepare_llama_with(lm, rd, prompt, reply, dir, &mut CpuCounter)
}

/// [`prepare_llama_in`] with the count of an engine ([`Counter`]).
pub fn prepare_llama_with(lm: &LModel, rd: &RData, prompt: &[u32], reply: &[u32], dir: Option<&std::path::Path>, counter: &mut impl Counter) -> Result<Prepared<RModel>, String> {
    let s = described_llama(&rd.desc, &lm.w)?;
    let forward = |tokens: &[u32], obs: &mut Stages| {
        let mut st = lm.start();
        lm.extend(&mut st, tokens, Logits::All, &mut Rows, obs).map_err(|e| format!("the forward pass: {e:?}"))
    };
    let model = Forward { name: "crates/llama3", lap: "the forward pass of crates/llama3", run: &forward };
    prepare_rw(&RW::llama3(&lm.w), s, model, rd, prompt, reply, dir, counter)
}

/// The integer forward pass a witness is held to: its crate's name, the name of its lap, and the pass itself (all the
/// logits of the tokens, the residual stream after each stage to the observer).
struct Forward<'f> {
    name: &'static str,
    lap: &'static str,
    run: &'f dyn Fn(&[u32], &mut Stages) -> Result<Vec<i32>, String>,
}

/// A request's witness of the template from the arrays `rw` of a file of sizes `s`, held to the forward pass `fw`. An
/// engine that makes the parts itself (milestone M39, [`Counter::rparts`]) makes them first; the forward pass and this
/// crate's parts run only where it makes none or gives its own back.
#[allow(clippy::too_many_arguments)]
fn prepare_rw(rw: &RW, s: Sizes, fw: Forward, rd: &RData, prompt: &[u32], reply: &[u32], dir: Option<&std::path::Path>, counter: &mut impl Counter) -> Result<Prepared<RModel>, String> {
    let (pn, rn) = (prompt.len(), reply.len());
    request_shape(pn, rn, s.max_log_t())?;
    let tn = pn + rn;
    let mut tokens = prompt.to_vec();
    tokens.extend_from_slice(reply);
    let dims0 = Dims { log_t: tn.trailing_zeros(), log_r: rn.trailing_zeros(), log_e: 0 };
    let tm0 = model(s, dims0);
    let circ = &tm0.circuit;
    let locs: Vec<Locator> = circ.ccols.iter().map(Locator::new).collect();
    let pubs = Publics { input: &tokens, reply };
    let tables = tables_rw(rw);
    let again = |log_e: u32| model(s, Dims { log_e, ..dims0 });
    let name = |part: usize| if part == 0 { "the embedding".to_string() } else if part <= s.n_layer { format!("block {}", part - 1) } else { "the head".to_string() };
    let ready = |f: Finished<RModel>, logits: Vec<i32>, part_times: Vec<std::time::Duration>, laps: Laps| Prepared {
        tm: f.tm,
        cells: f.cells,
        locs: f.locs,
        y: f.ys,
        prompt: prompt.to_vec(),
        reply: reply.to_vec(),
        logits,
        exceptions: f.exceptions,
        used_rows: f.used_rows,
        times: laps.times,
        parts: part_times.into_iter().enumerate().map(|(k, d)| (name(k), d)).collect(),
    };
    // An engine's parts (milestone M39), held to the statement by its count of every domain, which runs every relation;
    // not compared with the integer model's forward pass, which is not run.
    let mut laps = Laps::new();
    if let Some(made) = counter.rparts(rw, &tm0, &tokens, reply, rd, &tables) {
        let ended = made.and_then(|m| {
            laps.lap("the cells and the products' outputs, by the engine");
            let f = finish(&tm0, &again, m.cells, m.ys, &locs, rd, &pubs, &tables, counter, &mut laps)?;
            Ok((f, m.logits, m.times))
        });
        match ended {
            Ok((f, logits, times)) => return Ok(ready(f, logits, times, laps)),
            Err(why) => counter.refused(why),
        }
    }
    let mut laps = Laps::new();
    let mut obs = Stages::default();
    let all = (fw.run)(&tokens, &mut obs)?;
    laps.lap(fw.lap);
    let (mut cells, mut ys) = stores(circ, dir)?;
    let names: Vec<&'static str> = circ.ccols.iter().map(|c| c.name).collect();
    let parts = s.n_layer + 2;
    let owner = owners(&tm0, parts);
    let as64 = |v: &[i32]| v.iter().map(|&x| x as i64).collect::<Vec<i64>>();
    let ins: Vec<Vec<i64>> = (0..=s.n_layer).map(|l| if l == 0 { as64(&obs.emb) } else { as64(&obs.mlp[l - 1]) }).collect();
    let run = |part: usize, w: &mut Wr| -> (Done, Outs) {
        let mut out = Outs::new();
        let done = if part == 0 {
            Done::Emb(r_embedding(w, &tm0, rw, &tokens, &mut out))
        } else if part <= s.n_layer {
            let (x1, x2) = block(w, &tm0, rw, part - 1, &ins[part - 1], &mut out);
            Done::Block(x1, x2)
        } else {
            Done::Head(r_head_part(w, &tm0, rw, &ins[s.n_layer], reply, &mut out))
        };
        (done, out)
    };
    let (done, part_times) = run_parts(&mut cells, &mut ys, &owner, parts, &locs, &tm0.cols, &names, dir.is_some(), &run);
    let as32 = |v: &[i64]| v.iter().map(|&x| x as i32).collect::<Vec<i32>>();
    let mut logits_w = Vec::new();
    for (part, d) in done.into_iter().enumerate() {
        match d {
            Done::Emb(x0) => {
                if as32(&x0) != obs.emb {
                    return Err(format!("the embedding is not {}'s", fw.name));
                }
            }
            Done::Block(x1, x2) => {
                let l = part - 1;
                if as32(&x1) != obs.attn[l] || as32(&x2) != obs.mlp[l] {
                    return Err(format!("block {l}'s outputs are not {}'s", fw.name));
                }
            }
            Done::Head(r) => logits_w = r?,
        }
    }
    let v = s.vocab;
    for t in 0..rn {
        let row = pn - 1 + t;
        if logits_w[t * v..(t + 1) * v] != all[row * v..(row + 1) * v] {
            return Err(format!("the logits of position {row} are not {}'s", fw.name));
        }
    }
    laps.lap("the cells and the products' outputs");
    let f = finish(&tm0, &again, cells, ys, &locs, rd, &pubs, &tables, counter, &mut laps)?;
    Ok(ready(f, logits_w, part_times, laps))
}
