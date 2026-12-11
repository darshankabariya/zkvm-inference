//! The witness of a whole request of the rotated decoders' template (milestone M29, `tensor_model::rotary`) with
//! Gemma 3's integers, and `R`'s values, from crates/gemma3's weights file and forward pass (`SPEC-0004`).
//!
//! As [`crate::witness`] for GPT-2: the forward pass of crates/gemma3 first, its products' rows in parallel
//! ([`crate::witness::Rows`]); then every committed column, the embedding, each block and the head in parts that
//! each start from crates/gemma3's residual stream before them, every operation by its module of [`crate::ops`] in
//! the order of the template; the residual stream after every half of every block, and the logits, compared with
//! crates/gemma3's; then the uses of the tables' rows and the exceptions ([`crate::witness::finish`]).
use intgemma3_model::weights::Weights as GWeights;
use intgemma3_model::Model as GModel;
use intgpt2_model::Logits;
use tensor_model::circuit::{Circuit, Col, SegSpec};
use tensor_model::desc::Desc;
use tensor_model::gpt2::Dims;
use tensor_model::kinds::Kind;
use tensor_model::pubs::Publics;
use tensor_model::rotary::{model, rd, rp, weights_circuit, Model as RModel, Sizes, WAt};
use tensor_verify::field::Gl;

use crate::ops::attention::r_attention;
use crate::ops::embedding::r_embedding;
use crate::ops::gated::gated;
use crate::ops::head::r_head_part;
use crate::ops::linear::{linear, r_outputs1, r_values, y_seg};
use crate::ops::residual::post;
use crate::ops::rmsnorm::{norm, qk};
use crate::ops::rotation::rotate;
use crate::prover::Tables;
use crate::store::Locator;
use crate::witness::{finish, request_shape, run_parts, segs_of, stores, Counter, CpuCounter, Done, Laps, Outs, Prepared, RData, Rows, Stages, Statement, Values, Wr};

/// Whether the weights file `bytes` holds Gemma 3's integers (`SPEC-0004`): its magic.
pub fn is_gemma3(bytes: &[u8]) -> bool {
    bytes.starts_with(intgemma3_model::weights::MAGIC)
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
        tensor_model::rotary::SEMANTICS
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

/// `R`'s layout and each of its columns' values, read from the weights file `file` (read as `gm`) of the model of
/// sizes `s`: every array of `SPEC-0004` at its places (`tensor_model::rotary::weights`), the header's 16 words as
/// they are.
pub fn r_columns<'a>(file: &'a [u8], gm: &'a GModel, s: &Sizes) -> Result<(Vec<SegSpec>, Vec<Col>, WAt, Vec<Values<'a>>), String> {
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
    let ww = &gm.w;
    vals[w.header] = Some(Box::new(move |i| Gl(header[i] as u64)));
    vals[w.exp] = Some(vector(&ww.exp));
    vals[w.gelu] = Some(vector(&ww.gelu));
    for k in 0..2 {
        let (cs, sn) = (&ww.rot_cos[k], &ww.rot_sin[k]);
        // (i, t): entry t half + i of the file's table.
        vals[w.rot_cos[k]] = Some(Box::new(move |i| int(cs[(i >> hf) * half + (i & im)])));
        vals[w.rot_sin[k]] = Some(Box::new(move |i| int(sn[(i >> hf) * half + (i & im)])));
    }
    for (l, layer) in ww.layers.iter().enumerate() {
        let c = &w.layers[l];
        vals[c.local] = Some(scalar(layer.local as i64));
        vals[c.n1_eps] = Some(scalar(layer.n1.eps));
        vals[c.n1_g] = Some(vector(&layer.n1.g));
        vals[c.attn_k] = Some(scalar(layer.attn_k as i64));
        let am = &layer.attn_m;
        // (i, b, head): the row `(first + head) d_head + c` of ATTN_M.
        for (col, first) in [(c.attn_m_q, 0), (c.attn_m_k, hq), (c.attn_m_v, hq + g)] {
            vals[col] = Some(Box::new(move |i| int(am[(first + (i >> ci)) * dh + c_of(i)])));
        }
        vals[c.qn_eps] = Some(scalar(layer.qn.eps));
        let qg = &layer.qn.g;
        vals[c.qn_g] = Some(Box::new(move |i| int(qg[c_of(i)])));
        vals[c.q_shift] = Some(shifts(&layer.q_shift));
        vals[c.kn_eps] = Some(scalar(layer.kn.eps));
        let kg = &layer.kn.g;
        vals[c.kn_g] = Some(Box::new(move |i| int(kg[c_of(i)])));
        vals[c.k_shift] = Some(shifts(&layer.k_shift));
        vals[c.score_m] = Some(vector(&layer.score_m));
        vals[c.score_k] = Some(shifts(&layer.score_k));
        vals[c.proj_k] = Some(scalar(layer.proj_k as i64));
        vals[c.proj_m] = Some(vector(&layer.proj_m));
        vals[c.n2_eps] = Some(scalar(layer.n2.eps));
        vals[c.n2_g] = Some(vector(&layer.n2.g));
        vals[c.n3_eps] = Some(scalar(layer.n3.eps));
        vals[c.n3_g] = Some(vector(&layer.n3.g));
        vals[c.fc_k] = Some(scalar(layer.fc_k as i64));
        let fcm = &layer.fc_m;
        vals[c.fc_m_g] = Some(Box::new(move |i| int(fcm[i])));
        vals[c.fc_m_u] = Some(Box::new(move |i| int(fcm[f + i])));
        vals[c.mproj_k] = Some(scalar(layer.mproj_k as i64));
        vals[c.mproj_m] = Some(vector(&layer.mproj_m));
        vals[c.n4_eps] = Some(scalar(layer.n4.eps));
        vals[c.n4_g] = Some(vector(&layer.n4.g));
        // (input j, i, b, head): the row `(first + head) d_head + c` of ATTN_W, its entry j.
        let aw = layer.attn_w;
        for (col, first) in [(c.attn_w_q, 0), (c.attn_w_k, hq), (c.attn_w_v, hq + g)] {
            vals[col] = Some(Box::new(move |i| {
                let e = i >> dl;
                i8v(aw[((first + (e >> ci)) * dh + c_of(e)) * d + (i & dm)])
            }));
        }
        // (i, b, head, output j): the row j of PROJ_W, its entry `head d_head + c`.
        let pw = layer.proj_w;
        vals[c.proj_w] = Some(Box::new(move |i| i8v(pw[(i >> al) * d_att + ((i >> ci) & ((1 << (al - ci)) - 1)) * dh + c_of(i)])));
        // (input j, i): the row i of FC_W's first half (the gate's), of its second (the up's).
        let fw = layer.fc_w;
        vals[c.fc_w_g] = Some(Box::new(move |i| i8v(fw[(i >> dl) * d + (i & dm)])));
        vals[c.fc_w_u] = Some(Box::new(move |i| i8v(fw[(f + (i >> dl)) * d + (i & dm)])));
        let mw = layer.mproj_w;
        vals[c.mproj_w] = Some(Box::new(move |i| i8v(mw[(i >> fl) * f + (i & fm)])));
    }
    vals[w.nf_eps] = Some(scalar(ww.nf.eps));
    vals[w.nf_g] = Some(vector(&ww.nf.g));
    vals[w.head_k] = Some(scalar(ww.head_k as i64));
    vals[w.head_m] = Some(vector(&ww.head_m));
    vals[w.emb_k] = Some(scalar(ww.emb_k as i64));
    vals[w.emb_m] = Some(vector(&ww.emb_m));
    vals[w.emb_c] = Some(vector(&ww.emb_c));
    vals[w.emb_b] = Some(vector(&ww.emb_b));
    let hw = ww.head_w;
    vals[w.head_w] = Some(Box::new(move |i| i8v(hw[(i >> dl) * d + (i & dm)])));
    let vals = vals.into_iter().enumerate().map(|(c, v)| v.ok_or_else(|| format!("R's column {} has no values", wcols[c].name))).collect::<Result<Vec<_>, _>>()?;
    Ok((wsegs, wcols, w, vals))
}

impl RData {
    /// `R` of the weights file `file` of Gemma 3's integers, read as `gm`, for the model of the description `desc`,
    /// which must be of the file's sizes (milestone M29).
    pub fn gemma3(file: &[u8], gm: &GModel, desc: &[u8]) -> Result<RData, String> {
        let s = described(desc, &gm.w)?;
        let (wsegs, wcols, _, vals) = r_columns(file, gm, &s)?;
        let segs = segs_of(&wsegs, &wcols, &vals);
        Ok(RData::laid_out(wsegs, &wcols, segs, desc))
    }
}

/// `GELU`'s and `EXP`'s entries, as the prover's checks take them.
pub fn tables_of(gm: &GModel) -> Tables {
    Tables { gelu: gm.w.gelu.iter().map(|&g| Gl::from_i64(g as i64)).collect(), exp: gm.w.exp.iter().map(|&g| Gl::from_i64(g as i64)).collect() }
}

/// The part of the witness that writes each segment of the cells: the embedding's domains part 0, block l's and its
/// column of the rows' largest scores part 1 + l, every other domain but the exceptions' the head's (the last).
fn owners(tm: &RModel, parts: usize) -> Vec<Option<usize>> {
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
fn block(w: &mut Wr, tm: &RModel, gm: &GModel, l: usize, xs: &[i64], ys: &mut Outs) -> (Vec<i64>, Vec<i64>) {
    let s = &tm.sizes;
    let layer = &gm.w.layers[l];
    let dm = &tm.at.blocks[l];
    let pr = &tm.at.bprod[l];
    let lt = tm.dims.log_t;
    let (tn, d, dl, f) = (1usize << lt, s.d, s.d_log(), s.f);
    let r1 = (s.heads + 2 * s.kv_heads) * s.dh;

    // 1, 2. RMSNorm 1 and Quantise.
    let (a1, s1) = norm(w, dm[rd::N1R], dm[rd::N1], d, dl, s.bits_d(), xs, &layer.n1.g, layer.n1.eps, layer.attn_k);

    // 3, 4. Product 1: the queries and keys requantised, clamped, normalised and rotated; the values.
    let y = linear(layer.attn_w, r1, d, &a1);
    r_outputs1(tm, gm, l, &y, ys);
    let qo = qk(w, tm, gm, l, false, &y, &s1);
    let qr = rotate(w, tm, gm, l, false, &qo);
    let ko = qk(w, tm, gm, l, true, &y, &s1);
    let kr = rotate(w, tm, gm, l, true, &ko);
    let vv = r_values(w, tm, gm, l, &y, &s1);

    // 5, 6, 7. The heads' shifts, product 2 (the scores), the weights in each row's window, product 3 and Quantise.
    let (a_mix, s_mix) = r_attention(w, tm, gm, l, &qr, &kr, &vv, ys);

    // 8, 9. Product 4, its norm and the first addition to the residual.
    let y = linear(layer.proj_w, d, s.d_att(), &a_mix);
    ys.push((pr[rp::PROJ], y_seg(&y, d, dl, tn)));
    let x1 = post(w, dm[rd::R1], dm[rd::R1R], d, dl, xs, &y, &layer.proj_m, layer.proj_k, &s_mix, &layer.n2);

    // 4.9, steps 1 to 5. RMSNorm 3 and Quantise, product 5, the gated MLP and Quantise.
    let (a3, s3) = norm(w, dm[rd::N3R], dm[rd::N3], d, dl, s.bits_d(), &x1, &layer.n3.g, layer.n3.eps, layer.fc_k);
    let y = linear(layer.fc_w, 2 * f, d, &a3);
    let (a_mlp, s_mlp) = gated(w, tm, gm, l, &y, &s3, ys);

    // 6, 7. Product 6, its norm and the second addition to the residual.
    let y = linear(layer.mproj_w, d, f, &a_mlp);
    ys.push((pr[rp::MPROJ], y_seg(&y, d, dl, tn)));
    let x2 = post(w, dm[rd::R2], dm[rd::R2R], d, dl, &x1, &y, &layer.mproj_m, layer.mproj_k, &s_mlp, &layer.n4);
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
    let (pn, rn) = (prompt.len(), reply.len());
    request_shape(pn, rn, s.max_log_t())?;
    let tn = pn + rn;
    let mut tokens = prompt.to_vec();
    tokens.extend_from_slice(reply);
    let mut laps = Laps::new();
    let mut st = gm.start();
    let mut obs = Stages::default();
    let all = gm.extend(&mut st, &tokens, Logits::All, &mut Rows, &mut obs).map_err(|e| format!("the forward pass: {e:?}"))?;
    laps.lap("the forward pass of crates/gemma3");
    let dims0 = Dims { log_t: tn.trailing_zeros(), log_r: rn.trailing_zeros(), log_e: 0 };
    let tm0 = model(s, dims0);
    let circ = &tm0.circuit;
    let (mut cells, mut ys) = stores(circ, dir)?;
    let locs: Vec<Locator> = circ.ccols.iter().map(Locator::new).collect();
    let names: Vec<&'static str> = circ.ccols.iter().map(|c| c.name).collect();
    let parts = s.n_layer + 2;
    let owner = owners(&tm0, parts);
    let as64 = |v: &[i32]| v.iter().map(|&x| x as i64).collect::<Vec<i64>>();
    let ins: Vec<Vec<i64>> = (0..=s.n_layer).map(|l| if l == 0 { as64(&obs.emb) } else { as64(&obs.mlp[l - 1]) }).collect();
    let run = |part: usize, w: &mut Wr| -> (Done, Outs) {
        let mut out = Outs::new();
        let done = if part == 0 {
            Done::Emb(r_embedding(w, &tm0, gm, &tokens, &mut out))
        } else if part <= s.n_layer {
            let (x1, x2) = block(w, &tm0, gm, part - 1, &ins[part - 1], &mut out);
            Done::Block(x1, x2)
        } else {
            Done::Head(r_head_part(w, &tm0, gm, &ins[s.n_layer], reply, &mut out))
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
                    return Err("the embedding is not crates/gemma3's".into());
                }
            }
            Done::Block(x1, x2) => {
                let l = part - 1;
                if as32(&x1) != obs.attn[l] || as32(&x2) != obs.mlp[l] {
                    return Err(format!("block {l}'s outputs are not crates/gemma3's"));
                }
            }
            Done::Head(r) => logits_w = r?,
        }
    }
    let v = s.vocab;
    for t in 0..rn {
        let row = pn - 1 + t;
        if logits_w[t * v..(t + 1) * v] != all[row * v..(row + 1) * v] {
            return Err(format!("the logits of position {row} are not crates/gemma3's"));
        }
    }
    laps.lap("the cells and the products' outputs");
    let pubs = Publics { input: &tokens, reply };
    let tables = tables_of(gm);
    let again = |log_e: u32| model(s, Dims { log_e, ..dims0 });
    let f = finish(&tm0, &again, cells, ys, &locs, rd, &pubs, &tables, counter, &mut laps)?;
    let name = |part: usize| if part == 0 { "the embedding".to_string() } else if part <= s.n_layer { format!("block {}", part - 1) } else { "the head".to_string() };
    let parts = part_times.into_iter().enumerate().map(|(k, d)| (name(k), d)).collect();
    Ok(Prepared {
        tm: f.tm,
        cells: f.cells,
        locs: f.locs,
        y: f.ys,
        prompt: prompt.to_vec(),
        reply: reply.to_vec(),
        logits: logits_w,
        exceptions: f.exceptions,
        used_rows: f.used_rows,
        times: laps.times,
        parts,
    })
}
