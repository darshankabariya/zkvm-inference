//! The witness of a whole request of the integer GPT-2 (milestone M18), and `R`'s values, from crates/model's
//! weights file and primitives (`SPEC-0003`, sections 4.2 to 4.10).
//!
//! [`prepare`] computes the embedding, every block, the final LayerNorm, the logits of the positions before
//! each reply token and the arg-max with the same integer operations as crates/model's forward pass, and
//! writes every committed column of tensor-model's statement as it goes, only inside its boxes; a block's
//! columns as milestone M17's witness writes them (crates/tensor/full-prove, `gpt2::fill`), the padding left
//! out. It then runs every relation at every index inside the boxes ([`crate::prover::collect`]), which also
//! counts the uses of each table's rows and finds the exceptions, and lays out the table of exceptions.
//!
//! The witness holds only where its integers are crates/model's: [`prepare`] compares the residual stream
//! after every half of every block and the logits with crates/model's forward pass, and the reply with their
//! arg-max, and refuses a request whose reply is not the integer model's. That forward pass computes its
//! products with crates/model's own row functions, the rows in parallel ([`Rows`], milestone M19).
use intgpt2_model::product::{linear_rows, mix_row, scores_row};
use intgpt2_model::weights::{Config, Layer};
use intgpt2_model::{Logits, Model as IntModel, Observer, ProductId, Products, Stage};
use rayon::prelude::*;
use tensor_full::block::prod;
use tensor_full::circuit::Table;
use tensor_full::small::{shift_row, split};
use tensor_model::circuit::{Bx, Circuit, Col, Opd, Ref, SegSpec};
use tensor_model::desc::{digest, Desc};
use tensor_model::gpt2::{bd, model, weights_circuit, Dims, Model, Sizes, WAt};
use tensor_model::kinds::Kind;
use tensor_model::pubs::Publics;
use tensor_verify::field::Gl;
use tensor_verify::layout::{ceil_log2, Layout};

use crate::ops::embedding::embedding;
use crate::ops::head::head_part;
use crate::ops::layernorm::layer_norm;
use crate::ops::linear::{linear, y_seg};
use crate::ops::residual::residual;
use crate::ops::{activation, attention, linear};
use crate::prover::{collect, distinct, exception_table, Counts, Tables};
use crate::store::{zeros, Laid, Locator, Reader, Store};

/// crates/model's products, each row by crates/model's own row function (`linear_rows`, `scores_row`,
/// `mix_row`), the rows in parallel: the integers of its `Direct`, which computes the same rows one after the
/// other (milestone M19: a full request's forward pass took minutes on one thread).
pub struct Rows;

impl Products for Rows {
    fn linear(&mut self, _id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        x.par_chunks_exact(n).zip(y.par_chunks_exact_mut(rows)).for_each(|(xr, yr)| linear_rows(w, rows, n, xr, yr));
    }

    fn scores(&mut self, _id: ProductId, q: &[i32], k: &[i32], d: usize, first: usize, s: &mut [i32]) {
        let mut parts: Vec<(&[i32], &mut [i32])> = Vec::with_capacity(q.len() / d);
        let mut rest = s;
        for (r, qr) in q.chunks_exact(d).enumerate() {
            let (row, after) = rest.split_at_mut(first + r + 1);
            parts.push((qr, row));
            rest = after;
        }
        parts.into_par_iter().for_each(|(qr, row)| scores_row(qr, k, d, row));
    }

    fn mix(&mut self, _id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        let mut parts: Vec<(&[i32], &mut [i32])> = Vec::with_capacity(o.len() / d);
        let mut at = 0;
        for (r, or) in o.chunks_exact_mut(d).enumerate() {
            let len = first + r + 1;
            parts.push((&p[at..at + len], or));
            at += len;
        }
        parts.into_par_iter().for_each(|(pr, or)| mix_row(pr, v, d, or));
    }
}

/// The sizes of a weights file's model: a head's size and `GELU`'s length must be powers of two.
pub fn sizes_of(cfg: &Config) -> Result<Sizes, String> {
    let dh = cfg.d_head();
    if !dh.is_power_of_two() || !cfg.n_gelu.is_power_of_two() || cfg.n_head * dh != cfg.n_embd {
        return Err(format!("{cfg:?}: a head's size and GELU's length must be powers of two"));
    }
    let s = Sizes {
        n_layer: cfg.n_layer,
        d: cfg.n_embd,
        heads: cfg.n_head,
        dh_log: dh.trailing_zeros(),
        f: cfg.d_mlp,
        vocab: cfg.vocab,
        n_ctx: cfg.n_ctx,
        n_exp: cfg.n_exp,
        gelu_log: cfg.n_gelu.trailing_zeros(),
    };
    s.check();
    Ok(s)
}

/// A box's values, `n` entries of its segment from entry `from` on, into `out`: entry `at` is the column's value
/// `f` at the index the box's fixed variables and its own give.
pub fn fill_part(b: &Bx, from: usize, out: &mut [Gl], f: &(dyn Fn(usize) -> Gl + Sync)) {
    let fixed: usize = b.fixed.iter().map(|&(k, bit)| (bit as usize) << k).sum();
    let vars = &b.vars;
    out.par_iter_mut().with_min_len(1 << 12).enumerate().for_each(|(k, dst)| {
        let at = from + k;
        let mut i = fixed;
        for (p, &v) in vars.iter().enumerate() {
            i |= ((at >> p) & 1) << v;
        }
        *dst = f(i);
    });
}

/// [`fill_part`] on the calling thread (milestone M43): the same values, for a caller that makes many parts at once
/// (tensor-card's copy of `R`, a piece of a segment a thread).
pub fn fill_here(b: &Bx, from: usize, out: &mut [Gl], f: &(dyn Fn(usize) -> Gl + Sync)) {
    let fixed: usize = b.fixed.iter().map(|&(k, bit)| (bit as usize) << k).sum();
    let vars = &b.vars;
    for (k, dst) in out.iter_mut().enumerate() {
        let at = from + k;
        let mut i = fixed;
        for (p, &v) in vars.iter().enumerate() {
            i |= ((at >> p) & 1) << v;
        }
        *dst = f(i);
    }
}

/// The values of one of `R`'s columns at its indices.
pub type Values<'a> = Box<dyn Fn(usize) -> Gl + Sync + 'a>;

/// `R`'s layout and each of its columns' values, read from the weights file `file` (read as `m`): every array of
/// `SPEC-0003` at its places (`tensor_model::gpt2::weights`), the header's 16 words as they are. Nothing is
/// written: [`r_segs`] lays the values out in memory, [`crate::rstream`] a column of the commitment at a time.
pub fn r_columns<'a>(file: &'a [u8], m: &'a IntModel) -> Result<(Vec<SegSpec>, Vec<Col>, WAt, Vec<Values<'a>>), String> {
    let s = sizes_of(&m.w.cfg)?;
    if file.len() != m.w.cfg.file_size() {
        return Err("the file is not of its header's size".into());
    }
    let (wsegs, wcols, w) = weights_circuit(&s);
    let mut vals: Vec<Option<Values<'a>>> = (0..wcols.len()).map(|_| None).collect();
    let (dl, fl, d, f) = (s.d_log(), s.f_log(), s.d, s.f);
    let dm = (1usize << dl) - 1;
    let fm = (1usize << fl) - 1;
    let header: Vec<u32> = (0..16).map(|k| u32::from_le_bytes([file[4 * k], file[4 * k + 1], file[4 * k + 2], file[4 * k + 3]])).collect();
    let int = |x: i32| Gl::from_i64(x as i64);
    let i8v = |x: u8| Gl::from_i64(x as i8 as i64);
    let vector = |v: &'a [i32]| -> Values<'a> { Box::new(move |i| int(v[i])) };
    let scalar = |v: u32| -> Values<'a> { Box::new(move |_| Gl(v as u64)) };
    // A matrix of rows of `d` in the file, its column's index (row << dl) + j.
    let rows_d = |v: &'a [i32]| -> Values<'a> { Box::new(move |i| int(v[(i >> dl) * d + (i & dm)])) };
    let ww = &m.w;
    vals[w.header] = Some(Box::new(move |i| Gl(header[i] as u64)));
    vals[w.exp] = Some(vector(&ww.exp));
    vals[w.gelu] = Some(vector(&ww.gelu));
    vals[w.wpe] = Some(rows_d(&ww.wpe));
    for (l, layer) in ww.layers.iter().enumerate() {
        let c = &w.layers[l];
        vals[c.ln1_g] = Some(vector(&layer.ln1_g));
        vals[c.ln1_b] = Some(vector(&layer.ln1_b));
        vals[c.attn_k] = Some(scalar(layer.attn_k));
        vals[c.attn_m] = Some(rows_d(&layer.attn_m));
        vals[c.attn_b] = Some(rows_d(&layer.attn_b));
        vals[c.score_m] = Some(vector(&layer.score_m));
        let sk = &layer.score_k;
        vals[c.score_k] = Some(Box::new(move |i| int(sk[i] as i32)));
        vals[c.proj_k] = Some(scalar(layer.proj_k));
        vals[c.proj_m] = Some(vector(&layer.proj_m));
        vals[c.proj_b] = Some(vector(&layer.proj_b));
        vals[c.ln2_g] = Some(vector(&layer.ln2_g));
        vals[c.ln2_b] = Some(vector(&layer.ln2_b));
        vals[c.fc_k] = Some(scalar(layer.fc_k));
        vals[c.fc_m] = Some(vector(&layer.fc_m));
        vals[c.fc_b] = Some(vector(&layer.fc_b));
        vals[c.mproj_k] = Some(scalar(layer.mproj_k));
        vals[c.mproj_m] = Some(vector(&layer.mproj_m));
        vals[c.mproj_b] = Some(vector(&layer.mproj_b));
        // (input i, output o, part): row part * d + o of the file's matrix.
        let aw = layer.attn_w;
        vals[c.attn_w] = Some(Box::new(move |i| i8v(aw[((i >> (2 * dl)) * d + ((i >> dl) & dm)) * d + (i & dm)])));
        let pw = layer.proj_w;
        vals[c.proj_w] = Some(Box::new(move |i| i8v(pw[(i >> dl) * d + (i & dm)])));
        let fw = layer.fc_w;
        vals[c.fc_w] = Some(Box::new(move |i| i8v(fw[(i >> dl) * d + (i & dm)])));
        let mw = layer.mproj_w;
        vals[c.mproj_w] = Some(Box::new(move |i| i8v(mw[(i >> fl) * f + (i & fm)])));
    }
    vals[w.lnf_g] = Some(vector(&ww.lnf_g));
    vals[w.lnf_b] = Some(vector(&ww.lnf_b));
    vals[w.head_k] = Some(scalar(ww.head_k));
    vals[w.head_m] = Some(vector(&ww.head_m));
    vals[w.emb_k] = Some(scalar(ww.emb_k));
    vals[w.emb_m] = Some(vector(&ww.emb_m));
    vals[w.emb_c] = Some(vector(&ww.emb_c));
    let hw = ww.head_w;
    vals[w.head_w] = Some(Box::new(move |i| i8v(hw[(i >> dl) * d + (i & dm)])));
    let vals = vals.into_iter().enumerate().map(|(c, v)| v.ok_or_else(|| format!("R's column {} has no values", wcols[c].name))).collect::<Result<Vec<_>, _>>()?;
    Ok((wsegs, wcols, w, vals))
}

/// `R`'s segments in memory: every array of the file at its places ([`r_columns`]).
pub fn r_segs(file: &[u8], m: &IntModel) -> Result<(Vec<SegSpec>, Vec<Col>, WAt, Vec<Vec<Gl>>), String> {
    let (wsegs, wcols, w, vals) = r_columns(file, m)?;
    let segs = segs_of(&wsegs, &wcols, &vals);
    Ok((wsegs, wcols, w, segs))
}

/// `R` laid out: its vector and the places of its columns; and the model's description (M28), its SHA-256,
/// which the transcript takes beside `R`.
pub struct RData {
    pub laid: Laid,
    pub locs: Vec<Locator>,
    pub wsegs: Vec<SegSpec>,
    pub desc: Vec<u8>,
    pub desc_hash: [u8; 32],
    /// `R`'s values made from the mapped weights file when the proof reads them, where they are not laid out
    /// (milestone M30): `laid` is then empty.
    pub file: Option<crate::rstream::FileCols<'static>>,
}

impl RData {
    /// `R` of the weights file `file`, read as `m`, for the model of the description `desc` (its bytes), which
    /// must be of the file's sizes.
    pub fn new(file: &[u8], m: &IntModel, desc: &[u8]) -> Result<RData, String> {
        described(desc, &m.w.cfg)?;
        let (wsegs, wcols, _, segs) = r_segs(file, m)?;
        Ok(RData::laid_out(wsegs, &wcols, segs, desc))
    }

    /// `R` from its segments' values, of the model of the description `desc`.
    pub fn laid_out(wsegs: Vec<SegSpec>, wcols: &[Col], segs: Vec<Vec<Gl>>, desc: &[u8]) -> RData {
        let lay = Layout::new(wsegs.iter().enumerate().map(|(i, s)| (i, s.log)).collect());
        let locs = wcols.iter().map(Locator::new).collect();
        RData { laid: Laid::new(&lay, segs), locs, wsegs, desc: desc.to_vec(), desc_hash: digest(desc), file: None }
    }

    /// `R` read from its weights file when the proof reads it, never laid out (milestone M30): the segments, the
    /// arrays and their values of a template's `r_columns` over a file mapped for the life of the process. The
    /// proof is the one of `R` laid out, word for word (the tests of `tensor-model-prove`).
    pub fn from_file(wsegs: Vec<SegSpec>, wcols: Vec<Col>, vals: Vec<Values<'static>>, desc: &[u8]) -> RData {
        let locs = wcols.iter().map(Locator::new).collect();
        let file = crate::rstream::FileCols::of(wsegs.clone(), wcols, vals, None);
        let laid = Laid { vec: Vec::new(), off: Vec::new(), logs: Vec::new() };
        RData { laid, locs, wsegs, desc: desc.to_vec(), desc_hash: digest(desc), file: Some(file) }
    }

    /// GPT-2's `R` from its weights file `file`, read as `m`, both kept for the life of the process
    /// ([`RData::from_file`]).
    pub fn mapped(file: &'static [u8], m: &'static IntModel<'static>, desc: &[u8]) -> Result<RData, String> {
        described(desc, &m.w.cfg)?;
        let (wsegs, wcols, _, vals) = r_columns(file, m)?;
        Ok(RData::from_file(wsegs, wcols, vals, desc))
    }

    /// A reader of `R`'s values: the laid out ones, or those of the weights file (milestone M30).
    pub fn reader(&self) -> Reader<'_> {
        match &self.file {
            None => Reader::laid(&self.laid, &self.locs),
            Some(f) => Reader::file(f, &self.locs),
        }
    }

    /// Whether `R`'s values are read from the weights file, not laid out.
    pub fn from_the_file(&self) -> bool {
        self.file.is_some()
    }

    /// Sets array `c`'s value at index `i` in the prover's values of `R`, not in `R` (a tamper case): laid out, or
    /// over the weights file's. Returns the value before.
    pub fn r_set(&mut self, c: usize, i: usize, v: Gl) -> Gl {
        let (s, k) = self.locs[c].find(i).expect("a place inside the array's boxes");
        match &mut self.file {
            None => std::mem::replace(&mut self.laid.seg_mut(s)[k], v),
            Some(f) => f.set(c, i, s, k, v),
        }
    }
}

/// `R`'s segments in memory from its columns' values (`r_columns` of a template).
pub fn segs_of(wsegs: &[SegSpec], wcols: &[Col], vals: &[Values]) -> Vec<Vec<Gl>> {
    let mut segs: Vec<Vec<Gl>> = wsegs.iter().map(|g| zeros(1usize << g.log)).collect();
    for (c, col) in wcols.iter().enumerate() {
        for b in &col.boxes {
            fill_part(b, 0, &mut segs[b.seg], &vals[c]);
        }
    }
    segs
}

/// The sizes of the description `desc`, a model this build proves, which must be the weights file's.
pub fn described(desc: &[u8], cfg: &Config) -> Result<Sizes, String> {
    let s = Desc::parse(desc).and_then(|d| d.gpt2_sizes())?;
    let f = sizes_of(cfg)?;
    if s != f {
        return Err(format!("the description's sizes {s:?} are not the weights file's {f:?}"));
    }
    Ok(s)
}

/// The residual stream of the forward pass at each stage, for every position.
#[derive(Default)]
pub struct Stages {
    pub emb: Vec<i32>,
    pub attn: Vec<Vec<i32>>,
    pub mlp: Vec<Vec<i32>>,
}

impl Observer for Stages {
    fn stage(&mut self, stage: Stage, rows: &[i32]) {
        match stage {
            Stage::Emb => self.emb = rows.to_vec(),
            Stage::Attn(_) => self.attn.push(rows.to_vec()),
            Stage::Mlp(_) => self.mlp.push(rows.to_vec()),
        }
    }
}

/// What the prover needs of a template's statement (milestone M29): GPT-2's ([`Model`]) or the rotated decoders'
/// (`tensor_model::rotary::Model`, [`crate::rotary`]).
pub trait Statement: Sync {
    fn circuit(&self) -> &Circuit<Kind>;
    fn dims(&self) -> Dims;
    /// The commitment's identifier (`SPEC-0001`, section 10, `id`).
    fn id(&self) -> Vec<u8>;
    /// The semantics identifier a claim of the model gives.
    fn semantics(&self) -> &'static [u8];
    /// Each domain's own columns.
    fn cols(&self) -> &[Vec<usize>];
    /// The domains of the exceptions and of the logits, the head's product.
    fn exc(&self) -> usize;
    fn logits(&self) -> usize;
    fn head(&self) -> usize;
    /// The columns of the tables' counts.
    fn counts(&self) -> [usize; 5];
    fn vocab(&self) -> usize;
    fn n_layer(&self) -> usize;
    fn gelu_log(&self) -> u32;
    fn exp_log(&self) -> u32;
    /// The product of the logits' row's top, `R`'s column of `GELU`, and the bits of the vocabulary.
    fn top(&self) -> usize;
    fn gelu_col(&self) -> usize;
    fn v_log(&self) -> u32;
}

impl Statement for Model {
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
        tensor_model::gpt2::SEMANTICS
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

/// A request's witness, ready to prove: of GPT-2's template unless `M` says another ([`Statement`]).
pub struct Prepared<M = Model> {
    pub tm: M,
    /// The committed cells, segment by segment (`tm.circuit.segs`), in memory or in a mapped file.
    pub cells: Store,
    pub locs: Vec<Locator>,
    /// Each product's output over its domain's places (never committed), in memory or in a mapped file.
    pub y: Store,
    pub prompt: Vec<u32>,
    pub reply: Vec<u32>,
    /// The logits of the positions before each reply token, `R` rows of `vocab`, as the witness has them.
    pub logits: Vec<i32>,
    /// The distinct exceptions, and the rows of each table used at least once.
    pub exceptions: usize,
    pub used_rows: [usize; 5],
    /// The time of each part of [`prepare_in`] (milestone M20): crates/model's forward pass, the cells and the
    /// products' outputs, the uses of the tables' rows, the table of exceptions. Where an engine made the parts
    /// (milestone M36) there is no forward pass, and the second says so.
    pub times: Vec<(&'static str, std::time::Duration)>,
    /// The time of each part of the cells and the products' outputs (milestone M26): the embedding, each block,
    /// the head. In memory the parts run at once, so each time is that part's from its start to its end beside
    /// the others, and their sum is more than the time of the whole.
    pub parts: Vec<(String, std::time::Duration)>,
}

impl<M> Prepared<M> {
    pub fn tokens(&self) -> Vec<u32> {
        let mut t = self.prompt.clone();
        t.extend_from_slice(&self.reply);
        t
    }
}

const TWO63: i128 = 1 << 63;

/// The columns as the witness writes them: by domain and by column of the domain's kind, at a place of the
/// column; a value outside the column's boxes must be zero, and is not written.
pub struct Wr<'a> {
    /// The segments this writer may write (milestone M20: each part of the witness holds those of the columns it
    /// writes, and the parts run at once); `None` for the others.
    segs: Vec<Option<&'a mut [Gl]>>,
    locs: &'a [Locator],
    cols: &'a [Vec<usize>],
    names: &'a [&'static str],
    /// A column's values not yet written: those of the places `0..` from the first (milestone M26). A part
    /// writes a row's cells to many columns in turn, each at the place after its last; written one by one, every
    /// value goes to another region of memory than the one before it. They are kept here, a column's side by
    /// side, and copied to the column `HELD` at a time. A column's values reach it in the order they were given.
    held: Vec<(usize, Vec<Gl>)>,
}

/// The values of a column that [`Wr`] keeps before it copies them.
const HELD: usize = 256;

impl<'a> Wr<'a> {
    pub fn new(segs: Vec<Option<&'a mut [Gl]>>, locs: &'a [Locator], cols: &'a [Vec<usize>], names: &'a [&'static str]) -> Wr<'a> {
        Wr { segs, locs, cols, names, held: (0..locs.len()).map(|_| (0, Vec::new())).collect() }
    }

    #[inline(always)]
    pub(crate) fn put(&mut self, col: usize, at: usize, v: Gl) {
        let (first, vals) = &mut self.held[col];
        if at != *first + vals.len() || vals.len() == HELD {
            self.copy(col);
            let (first, vals) = &mut self.held[col];
            if vals.capacity() == 0 {
                vals.reserve_exact(HELD);
            }
            *first = at;
            vals.push(v);
        } else {
            vals.push(v);
        }
    }

    /// Copies the values kept of a column to its segments: each run of places that lie side by side in a box at
    /// once; a value outside the column's boxes must be zero, and is not written.
    #[inline(never)]
    fn copy(&mut self, col: usize) {
        let (mut at, vals) = (self.held[col].0, std::mem::take(&mut self.held[col].1));
        let mut rest = &vals[..];
        while !rest.is_empty() {
            match self.locs[col].span(at) {
                Some((s, k, side)) => {
                    let n = side.min(rest.len());
                    match &mut self.segs[s] {
                        Some(seg) => seg[k..k + n].copy_from_slice(&rest[..n]),
                        None => panic!("witness: a column of {} written by a part that does not hold it", self.names[col]),
                    }
                    at += n;
                    rest = &rest[n..];
                }
                None => {
                    assert!(rest[0] == Gl::ZERO, "witness: a value outside the boxes of a column of {}", self.names[col]);
                    at += 1;
                    rest = &rest[1..];
                }
            }
        }
        let mut vals = vals;
        vals.clear();
        self.held[col].1 = vals;
    }

    /// Copies every value still kept: a part calls it once, after its last cell.
    pub fn end(mut self) {
        for col in 0..self.held.len() {
            if !self.held[col].1.is_empty() {
                self.copy(col);
            }
        }
    }
    #[inline(always)]
    pub fn set(&mut self, d: usize, c: usize, at: usize, v: i64) {
        self.put(self.cols[d][c], at, Gl::from_i64(v));
    }
    #[inline(always)]
    pub fn setu(&mut self, d: usize, c: usize, at: usize, v: u64) {
        self.put(self.cols[d][c], at, Gl(v));
    }
    /// The cells of a number from 0 to below 2^(16 (n - 1) + the last width).
    pub fn cells(&mut self, d: usize, c: usize, at: usize, v: i128, widths: &[u32]) {
        let n = widths.len();
        let bits = 16 * (n as u32 - 1) + widths[n - 1];
        assert!(v >= 0 && v < 1i128 << bits, "witness: {v} in {bits} bits (column {c} of {}, place {at})", self.names[self.cols[d][c]]);
        for k in 0..n {
            self.setu(d, c + k, at, (v >> (16 * k)) as u64 & 0xFFFF);
        }
    }
    /// A shift's 13 values.
    pub fn row(&mut self, d: usize, c: usize, at: usize, s: u32) {
        for (k, &r) in shift_row(s).iter().enumerate() {
            self.setu(d, c + k, at, r);
        }
    }
    /// The rounding gadget's five cells for `rshr(expr, s)`; returns `rshr(expr, s)`.
    pub fn round(&mut self, d: usize, c: usize, at: usize, expr: i128, s: u32) -> i64 {
        let half = if s == 0 { 0 } else { 1i128 << (s - 1) };
        let z = expr + half + TWO63;
        assert!(z >= 0 && z < 1i128 << 64, "witness: a rounding out of range ({}, place {at})", self.names[self.cols[d][c]]);
        for (k, &p) in split(z as u64, s).iter().enumerate() {
            self.setu(d, c + k, at, p);
        }
        ((z >> s) - (TWO63 >> s)) as i64
    }
}

/// `clamp(r, -b, b)` and its flag.
pub(crate) fn clamp(r: i64, bound: i64) -> (i64, i64) {
    if r > bound {
        (bound, 1)
    } else if r < -bound {
        (-bound, -1)
    } else {
        (r, 0)
    }
}

pub(crate) fn half_of(s: u32) -> i128 {
    if s == 0 {
        0
    } else {
        1i128 << (s - 1)
    }
}

/// The products' outputs a part of the witness makes: each product's index and its output.
pub(crate) type Outs = Vec<(usize, Vec<Gl>)>;

/// Block `l` on its input `xs`, the decoder's template on the witness's side: each operation's module ([`crate::ops`])
/// in the order of the statement's. Writes its columns and its products' outputs; returns its two outputs.
fn block(w: &mut Wr, tm: &Model, im: &IntModel, l: usize, xs: &[i64], ys: &mut Outs) -> (Vec<i64>, Vec<i64>) {
    let s = &tm.sizes;
    let layer: &Layer = &im.w.layers[l];
    let dm = &tm.at.blocks[l];
    let pr = &tm.at.bprod[l];
    let eps = im.w.cfg.ln_eps;
    let lt = tm.dims.log_t;
    let bdims = s.block(lt, 0);
    let (dl, fl) = (s.d_log(), s.f_log());
    let (tn, d, f) = (1usize << lt, s.d, s.f);
    let bits_d = bdims.bits_d();

    // 1, 2. LayerNorm 1 and Quantise.
    let (a1, s1) = layer_norm(w, dm[bd::LN1R], dm[bd::LN1], s, bits_d, xs, &layer.ln1_g, &layer.ln1_b, eps, layer.attn_k);

    // 3, 4, 5. Product 1: the queries, keys and values, requantised, biased and clamped.
    let qkv_vals = linear::qkv(w, tm, im, l, &a1, &s1, ys);
    let (qv, kv, vv) = (&qkv_vals[0], &qkv_vals[1], &qkv_vals[2]);

    // 6 to 10. The heads' shifts, product 2 (the scores), the attention weights, product 3 and Quantise.
    let (a_mix, s_mix) = attention::attention(w, tm, im, l, qv, kv, vv, ys);

    // 11. Product 4 and the first addition to the residual.
    let y = linear(layer.proj_w, d, d, &a_mix);
    ys.push((pr[prod::PROJ], y_seg(&y, d, dl, tn)));
    let x1 = residual(w, dm[bd::R1], s, xs, &y, &layer.proj_m, &layer.proj_b, layer.proj_k, &s_mix);

    // 12, 13. LayerNorm 2 and Quantise.
    let (a2, s2) = layer_norm(w, dm[bd::LN2R], dm[bd::LN2], s, bits_d, &x1, &layer.ln2_g, &layer.ln2_b, eps, layer.fc_k);

    // 14, 15. Product 5, GELU and Quantise.
    let y = linear(layer.fc_w, f, d, &a2);
    ys.push((pr[prod::FC], y_seg(&y, f, fl, tn)));
    let (a3, s3) = activation::activation(w, tm, im, l, &y, &s2);

    // 16. Product 6 and the second addition to the residual.
    let y = linear(layer.mproj_w, d, f, &a3);
    ys.push((pr[prod::MPROJ], y_seg(&y, d, dl, tn)));
    let x2 = residual(w, dm[bd::R2], s, &x1, &y, &layer.mproj_m, &layer.mproj_b, layer.mproj_k, &s3);
    (x1, x2)
}

/// What a part of the witness gives: the residual stream after the embedding, after a block's attention and
/// after the block, or the head's logits.
pub(crate) enum Done {
    Emb(Vec<i64>),
    Block(Vec<i64>, Vec<i64>),
    Head(Result<Vec<i32>, String>),
}

/// The part of the witness that writes each segment of the cells (`prepare_in`): the embedding's domains part 0,
/// block l's domains and its column of the rows' largest scores part 1 + l, every other domain but the
/// exceptions' the head's (the last part). The exceptions' columns and the counts are written after the parts.
/// A segment holds one column's box (`tensor_model::gpt2`), so no segment is written by two parts.
pub fn owners(tm: &Model, parts: usize) -> Vec<Option<usize>> {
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

/// The part of the witness an engine can take (milestone M22): the uses of the tables' rows by each domain, which
/// read every committed cell through the domains' maps. [`CpuCounter`] is this crate's own count ([`collect`]). An
/// engine that holds the cells is given them once they are written, and again those written after the count (the
/// exceptions' columns and the tables' counts).
pub trait Counter {
    /// The statement whose witness this is, before its cells (milestone M38): an engine that holds each value at its
    /// class by form ([`crate::widths`]) takes the classes from it.
    fn statement<M: Statement>(&mut self, _tm: &M) {}
    /// The cells, every segment written but the exceptions' and the counts'.
    fn cells(&mut self, _cells: &Store) {}
    /// Domain `d`'s uses, added to `counts` (prover.rs, `collect`).
    #[allow(clippy::too_many_arguments)]
    fn count(&mut self, circ: &Circuit<Kind>, d: usize, cr: &Reader, wr: &Reader, y: &Store, pubs: &Publics, tables: &Tables, counts: &mut Counts) {
        collect(circ, d, cr, wr, y, pubs, tables, counts);
    }
    /// After the last domain's [`Counter::count`] (milestone M38): an engine that kept the uses it counted in its own
    /// memory, from domain to domain, adds them to `counts` here, in one copy.
    fn counted(&mut self, _counts: &mut Counts) {}
    /// The segments `segs` of the cells were written again, some with another length.
    fn rewritten(&mut self, _cells: &Store, _segs: &[usize]) {}
    /// The parts of GPT-2's witness made by an engine (milestone M36): every cell but the exceptions' and the counts',
    /// and the products' outputs, for `tokens` and the `reply` they end in; `None` where the engine makes none, and this
    /// crate does. An engine keeps the segments and gives a store of those the host reads ([`Store::absent`]). `rd`
    /// and `tables` are for an engine that counts a part's uses as it makes it (milestone M38), which then counts no
    /// domain of that part again at [`Counter::count`].
    #[allow(clippy::too_many_arguments)]
    fn parts(&mut self, _im: &IntModel, _tm: &Model, _tokens: &[u32], _reply: &[u32], _rd: &RData, _tables: &Tables) -> Option<Result<Made, String>> {
        None
    }
    /// The same for the rotated decoders' template (milestone M39): the parts of the witness of the weights file read
    /// as `rw`, of the statement `tm`, made by an engine; `None` where the engine makes none (Gemma 3's form, for one),
    /// and this crate does.
    #[allow(clippy::too_many_arguments)]
    fn rparts(&mut self, _rw: &crate::rotary::RW, _tm: &tensor_model::rotary::Model, _tokens: &[u32], _reply: &[u32], _rd: &RData, _tables: &Tables) -> Option<Result<Made, String>> {
        None
    }
    /// What the engine made by [`Counter::parts`] or [`Counter::rparts`] does not hold, for the reason given: it lets
    /// it go, and this crate makes the witness from the start, which says what is wrong with the request if anything is.
    fn refused(&mut self, _why: String) {}
}

/// What an engine's [`Counter::parts`] gives.
pub struct Made {
    /// The segments of the cells and the products' outputs: those the host reads, the others absent.
    pub cells: Store,
    pub ys: Store,
    /// The logits of the positions before each reply token, `R` rows of `vocab`.
    pub logits: Vec<i32>,
    /// The time of the embedding, of each block and of the head.
    pub times: Vec<std::time::Duration>,
}

/// The segments of the cells that the host reads of a proof whose other passes are an engine's (milestone M36): the
/// products' operands ([`crate::product`]) unless the engine binds them itself (`operands` false, milestone M38), the
/// tables' counts and exceptions, and every segment of fewer than `small` entries.
pub fn host_segments(circ: &Circuit<Kind>, small: usize, operands: bool) -> Vec<bool> {
    let mut here: Vec<bool> = circ.segs.iter().map(|s| 1usize << s.log < small).collect();
    let operands = circ.products.iter().filter(|_| operands).flat_map(|p| [&p.a, &p.b]).flat_map(|o| match o {
        Opd::Cols { parts, .. } => parts.iter().filter_map(|&(r, _)| if let Ref::C(c) = r { Some(c) } else { None }).collect::<Vec<usize>>(),
        Opd::Pub { .. } => Vec::new(),
    });
    for c in operands.chain(circ.sides.counts).chain(circ.sides.exc) {
        for b in &circ.ccols[c].boxes {
            here[b.seg] = true;
        }
    }
    here
}

/// This crate's own count.
pub struct CpuCounter;

impl Counter for CpuCounter {}

/// The witness of a request: `prompt` and `reply`, `P + R` and `R` powers of two, the reply the integer
/// model's; `rd` is `R`'s values, which the witness's own check reads. Compares every stage with
/// crates/model's forward pass.
pub fn prepare(im: &IntModel, rd: &RData, prompt: &[u32], reply: &[u32]) -> Result<Prepared, String> {
    prepare_in(im, rd, prompt, reply, None)
}

/// A request's witness: crates/model's forward pass, every committed cell and each product's output, then the
/// counts of the tables' rows and the exceptions. The cells and the outputs go to two files of `dir`, mapped
/// into memory, if it is given (milestone M19: a full request's cells are 28 GB, its outputs 3.2 GB; the files
/// are removed once mapped), and are held in memory otherwise.
pub fn prepare_in(im: &IntModel, rd: &RData, prompt: &[u32], reply: &[u32], dir: Option<&std::path::Path>) -> Result<Prepared, String> {
    prepare_with(im, rd, prompt, reply, dir, &mut CpuCounter)
}

/// The request's sizes, or why this build does not prove it: `P + R` and `R` powers of two, `P` at least 1, `P + R`
/// at most the model's most positions.
pub(crate) fn request_shape(pn: usize, rn: usize, max_log_t: u32) -> Result<(), String> {
    let tn = pn + rn;
    if pn == 0 || !tn.is_power_of_two() || !rn.is_power_of_two() || tn > 1 << max_log_t {
        return Err(format!("a prompt of {pn} and a reply of {rn} tokens: this build proves P + R and R powers of two, P at least 1, P + R at most {}", 1usize << max_log_t));
    }
    Ok(())
}

/// The times of a witness's parts.
pub(crate) struct Laps {
    clock: std::time::Instant,
    pub(crate) times: Vec<(&'static str, std::time::Duration)>,
}

impl Laps {
    pub(crate) fn new() -> Laps {
        Laps { clock: std::time::Instant::now(), times: Vec::new() }
    }
    pub(crate) fn lap(&mut self, name: &'static str) {
        self.times.push((name, self.clock.elapsed()));
        self.clock = std::time::Instant::now();
    }
}

/// The stores of a request's cells and products' outputs: in memory, or in two files of `dir` mapped into memory.
pub(crate) fn stores(circ: &Circuit<Kind>, dir: Option<&std::path::Path>) -> Result<(Store, Store), String> {
    let lens: Vec<usize> = circ.segs.iter().map(|g| 1usize << g.log).collect();
    let ylens: Vec<usize> = circ.products.iter().map(|p| 1usize << circ.domains[p.dom].n).collect();
    Ok(match dir {
        Some(dir) => {
            let at = |name: &str| dir.join(format!("{name}-{}", std::process::id()));
            let cells = Store::mapped(&at("cells"), &lens).map_err(|e| format!("the cells' file in {}: {e}", dir.display()))?;
            let ys = Store::mapped(&at("outputs"), &ylens).map_err(|e| format!("the outputs' file in {}: {e}", dir.display()))?;
            (cells, ys)
        }
        None => (Store::memory(&lens), Store::memory(&ylens)),
    })
}

/// The witness's parts, each writing the segments `owner` gives it: in memory at once (milestone M20); with a
/// mapped store one at a time, each part's products' outputs put as soon as it ends, the memory of M19's run.
/// Returns what each part gives and its time.
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_parts(
    cells: &mut Store,
    ys: &mut Store,
    owner: &[Option<usize>],
    parts: usize,
    locs: &[Locator],
    cols: &[Vec<usize>],
    names: &[&'static str],
    mapped: bool,
    run: &(dyn Fn(usize, &mut Wr) -> (Done, Outs) + Sync),
) -> (Vec<Done>, Vec<std::time::Duration>) {
    // A mapped store's files are written back, and their pages given back, after each part (`Flush`, milestone
    // M19).
    let cells_flush = cells.flusher();
    let part_times = std::sync::Mutex::new(vec![std::time::Duration::ZERO; parts]);
    let done: Vec<Done> = {
        let mut held: Vec<Vec<Option<&mut [Gl]>>> = (0..parts).map(|_| (0..owner.len()).map(|_| None).collect()).collect();
        for (k, seg) in cells.all_mut().into_iter().enumerate() {
            if let Some(p) = owner[k] {
                held[p][k] = Some(seg);
            }
        }
        let one = |part: usize, segs: Vec<Option<&mut [Gl]>>| -> (Done, Outs) {
            let began = std::time::Instant::now();
            let mut w = Wr::new(segs, locs, cols, names);
            let (done, out) = run(part, &mut w);
            w.end();
            part_times.lock().expect("the parts' times")[part] = began.elapsed();
            (done, out)
        };
        if !mapped {
            let all: Vec<(Done, Outs)> = held.into_par_iter().enumerate().map(|(p, segs)| one(p, segs)).collect();
            all.into_iter()
                .map(|(d, out)| {
                    for (q, v) in out {
                        ys.put(q, v);
                    }
                    d
                })
                .collect()
        } else {
            held.into_iter()
                .enumerate()
                .map(|(p, segs)| {
                    let (d, out) = one(p, segs);
                    for (q, v) in out {
                        ys.put(q, v);
                    }
                    cells_flush.run();
                    ys.release();
                    d
                })
                .collect()
        }
    };
    (done, part_times.into_inner().expect("the parts' times"))
}

/// What [`finish`] gives: the statement with its exceptions' rows, the cells and the outputs, the columns' places,
/// the distinct exceptions and the rows of each table used.
pub(crate) struct Finished<M> {
    pub(crate) tm: M,
    pub(crate) cells: Store,
    pub(crate) ys: Store,
    pub(crate) locs: Vec<Locator>,
    pub(crate) exceptions: usize,
    pub(crate) used_rows: [usize; 5],
}

/// The end of a witness of any template, once every part's cells and outputs are written: the uses of each
/// table's rows and the exceptions from every domain but the exceptions', the statement again with the
/// exceptions' rows (`again`, of `log2` of them), the table of exceptions and the tables' counts.
#[allow(clippy::too_many_arguments)]
pub(crate) fn finish<M: Statement>(
    tm0: &M,
    again: &dyn Fn(u32) -> M,
    mut cells: Store,
    ys: Store,
    locs: &[Locator],
    rd: &RData,
    pubs: &Publics,
    tables: &Tables,
    counter: &mut impl Counter,
    laps: &mut Laps,
) -> Result<Finished<M>, String> {
    let circ = tm0.circuit();
    let wr = rd.reader();
    let mut counts = Counts::new(tm0.gelu_log(), tm0.exp_log());
    assert!(!ys.is_mapped() || ys.held() == 0, "each product's output has its domain's length");
    counter.statement(tm0);
    counter.cells(&cells);
    {
        let cr = Reader::store(&cells, locs);
        for d in 0..circ.domains.len() {
            if d != tm0.exc() {
                counter.count(circ, d, &cr, &wr, &ys, pubs, tables, &mut counts);
                // The pages of the values read go back once the domain is done (milestone M19).
                cells.release();
                ys.release();
            }
        }
    }
    counter.counted(&mut counts);
    cells.release();
    ys.release();
    if !counts.problems.is_empty() {
        return Err(format!("the witness does not hold: {:?}", counts.problems));
    }
    laps.lap("the uses of the tables' rows");
    let exceptions = distinct(&counts.exc);
    let log_e = ceil_log2(exceptions);
    let tm = again(log_e);
    // The same columns and segments: only those of the exceptions and their count change their length (they
    // are then held in memory, a few thousand values).
    assert_eq!(tm.circuit().segs.len(), cells.len());
    let mut rewrite: Vec<usize> = Vec::new();
    for (k, spec) in tm.circuit().segs.iter().enumerate() {
        if cells.seg_len(k) != 1usize << spec.log {
            cells.put(k, zeros(1usize << spec.log));
            rewrite.push(k);
        }
    }
    let locs: Vec<Locator> = tm.circuit().ccols.iter().map(Locator::new).collect();
    let (exc_cols, ccount) = exception_table(&counts.exc, log_e);
    let seg_of = |c: usize| tm.circuit().ccols[c].boxes[0].seg;
    let exc_own = &tm.cols()[tm.exc()];
    for (k, col) in exc_cols.into_iter().enumerate() {
        cells.put(seg_of(exc_own[k]), col);
        rewrite.push(seg_of(exc_own[k]));
    }
    let tcounts = tm.counts();
    cells.put(seg_of(tcounts[Table::Exc as usize]), ccount);
    rewrite.extend(tcounts.iter().map(|&c| seg_of(c)));
    {
        let cr = Reader::store(&cells, &locs);
        let mut c2 = Counts::new(tm.gelu_log(), tm.exp_log());
        collect(tm.circuit(), tm.exc(), &cr, &wr, &ys, pubs, tables, &mut c2);
        if !c2.problems.is_empty() {
            return Err(format!("the table of exceptions does not hold: {:?}", c2.problems));
        }
        counts.range.iter_mut().zip(&c2.range).for_each(|(a, b)| *a += b);
    }
    let as_gl = |v: &[u64]| v.iter().map(|&c| Gl(c)).collect::<Vec<Gl>>();
    cells.put(seg_of(tcounts[Table::Range as usize]), as_gl(&counts.range));
    cells.put(seg_of(tcounts[Table::Gelu as usize]), as_gl(&counts.gelu));
    cells.put(seg_of(tcounts[Table::Small as usize]), as_gl(&counts.small));
    cells.put(seg_of(tcounts[Table::Exp as usize]), as_gl(&counts.exp));
    let used = |v: &[u64]| v.iter().filter(|&&c| c > 0).count();
    let used_rows = [used(&counts.range), used(&counts.gelu), exceptions, used(&counts.small), used(&counts.exp)];
    rewrite.sort_unstable();
    rewrite.dedup();
    counter.rewritten(&cells, &rewrite);
    cells.release();
    laps.lap("the table of exceptions");
    Ok(Finished { tm, cells, ys, locs, exceptions, used_rows })
}

/// [`prepare_in`] with the count of an engine ([`Counter`]).
pub fn prepare_with(im: &IntModel, rd: &RData, prompt: &[u32], reply: &[u32], dir: Option<&std::path::Path>, counter: &mut impl Counter) -> Result<Prepared, String> {
    let s = sizes_of(&im.w.cfg)?;
    let (pn, rn) = (prompt.len(), reply.len());
    request_shape(pn, rn, s.max_log_t())?;
    let tn = pn + rn;
    let mut tokens = prompt.to_vec();
    tokens.extend_from_slice(reply);
    let dims0 = Dims { log_t: tn.trailing_zeros(), log_r: rn.trailing_zeros(), log_e: 0 };
    let tm0 = model(s, dims0);
    let circ = &tm0.circuit;
    let locs: Vec<Locator> = circ.ccols.iter().map(Locator::new).collect();
    let name = |part: usize| if part == 0 { "the embedding".to_string() } else if part <= s.n_layer { format!("block {}", part - 1) } else { "the head".to_string() };
    // The uses of each table's rows and the exceptions, from every domain but the exceptions', once the parts are there.
    let pubs = Publics { input: &tokens, reply };
    let tables = tables_of(im);
    let again = |log_e: u32| model(s, Dims { log_e, ..dims0 });
    let ready = |f: Finished<Model>, logits: Vec<i32>, part_times: Vec<std::time::Duration>, laps: Laps| Prepared {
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
    // An engine's parts (milestone M36), held to the statement by its count of every domain, which runs every relation;
    // not compared with crates/model's forward pass, which is not run.
    let mut laps = Laps::new();
    if let Some(made) = counter.parts(im, &tm0, &tokens, reply, rd, &tables) {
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
    let mut st = im.start();
    let mut obs = Stages::default();
    let all = im.extend(&mut st, &tokens, Logits::All, &mut Rows, &mut obs).map_err(|e| format!("the forward pass: {e:?}"))?;
    laps.lap("the forward pass of crates/model");
    let (mut cells, mut ys) = stores(circ, dir)?;
    let names: Vec<&'static str> = circ.ccols.iter().map(|c| c.name).collect();
    // The witness's parts: the embedding (0), block l (1 + l), the head (the last). Each starts from crates/model's
    // residual stream before it and writes the columns of its own domains; its outputs are compared with
    // crates/model's after, so the input of a part is the output of the part before it once that output is found
    // equal to crates/model's.
    let parts = s.n_layer + 2;
    let owner = owners(&tm0, parts);
    let as64 = |v: &[i32]| v.iter().map(|&x| x as i64).collect::<Vec<i64>>();
    let ins: Vec<Vec<i64>> = (0..=s.n_layer).map(|l| if l == 0 { as64(&obs.emb) } else { as64(&obs.mlp[l - 1]) }).collect();
    let run = |part: usize, w: &mut Wr| -> (Done, Outs) {
        let mut out = Outs::new();
        let done = if part == 0 {
            Done::Emb(embedding(w, &tm0, im, &tokens, &mut out))
        } else if part <= s.n_layer {
            let (x1, x2) = block(w, &tm0, im, part - 1, &ins[part - 1], &mut out);
            Done::Block(x1, x2)
        } else {
            Done::Head(head_part(w, &tm0, im, &ins[s.n_layer], reply, &mut out))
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
                    return Err("the embedding is not crates/model's".into());
                }
            }
            Done::Block(x1, x2) => {
                let l = part - 1;
                if as32(&x1) != obs.attn[l] || as32(&x2) != obs.mlp[l] {
                    return Err(format!("block {l}'s outputs are not crates/model's"));
                }
            }
            Done::Head(r) => logits_w = r?,
        }
    }
    let v = s.vocab;
    for t in 0..rn {
        let row = pn - 1 + t;
        if logits_w[t * v..(t + 1) * v] != all[row * v..(row + 1) * v] {
            return Err(format!("the logits of position {row} are not crates/model's"));
        }
    }
    laps.lap("the cells and the products' outputs");

    let f = finish(&tm0, &again, cells, ys, &locs, rd, &pubs, &tables, counter, &mut laps)?;
    Ok(ready(f, logits_w, part_times, laps))
}

/// The counts of uses of the rows of the table of ranges, `GELU`, the small table and `EXP` made again from
/// the committed values, as an honest prover derives them; the table of exceptions and its counts are left
/// as they are. For the tamper cases, which change a committed value and leave the rest as an honest prover
/// would. Returns what does not hold (`Counts::problems`).
pub fn recount<M: Statement>(p: &mut Prepared<M>, rd: &RData, tables: &Tables) -> Vec<String> {
    let tm = &p.tm;
    let circ = tm.circuit();
    let tokens = p.tokens();
    let pubs = Publics { input: &tokens, reply: &p.reply };
    let wr = rd.reader();
    let mut counts = Counts::new(tm.gelu_log(), tm.exp_log());
    {
        let cr = Reader::store(&p.cells, &p.locs);
        for d in 0..circ.domains.len() {
            collect(circ, d, &cr, &wr, &p.y, &pubs, tables, &mut counts);
        }
    }
    let seg_of = |c: usize| circ.ccols[c].boxes[0].seg;
    let tcounts = tm.counts();
    for (t, v) in [(Table::Range, &counts.range), (Table::Gelu, &counts.gelu), (Table::Small, &counts.small), (Table::Exp, &counts.exp)] {
        let dst = p.cells.seg_mut(seg_of(tcounts[t as usize]));
        for (d, &c) in dst.iter_mut().zip(v.iter()) {
            *d = Gl(c);
        }
    }
    counts.problems
}

/// `GELU`'s and `EXP`'s entries, as the prover's checks take them.
pub fn tables_of(im: &IntModel) -> Tables {
    Tables { gelu: im.w.gelu.iter().map(|&g| Gl::from_i64(g as i64)).collect(), exp: im.w.exp.iter().map(|&g| Gl::from_i64(g as i64)).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use intgpt2_model::{Direct, Kind};

    /// Values from -2^(bits - 1) to below 2^(bits - 1), from a fixed sequence.
    fn values(len: usize, bits: u32, seed: u64) -> Vec<i32> {
        let mut x = seed;
        (0..len)
            .map(|_| {
                x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                ((x >> 33) as i64 % (1i64 << bits) - (1i64 << (bits - 1))) as i32
            })
            .collect()
    }

    /// `Rows` gives `Direct`'s integers for each kind of product, rows of several lengths and a first position
    /// above zero.
    #[test]
    fn rows_are_direct() {
        let id = ProductId { kind: Kind::Attn, layer: 0, head: 0, first_row: 0 };
        for (rows, n, new) in [(1, 1, 1), (7, 5, 3), (48, 64, 17)] {
            let w: Vec<u8> = values(rows * n, 8, 1).iter().map(|&v| v as i8 as u8).collect();
            let x = values(new * n, 16, 2);
            let (mut a, mut b) = (vec![0; new * rows], vec![0; new * rows]);
            Direct.linear(id, &w, rows, n, &x, &mut a);
            Rows.linear(id, &w, rows, n, &x, &mut b);
            assert_eq!(a, b, "linear at {rows} x {n}, {new} rows");
        }
        for (d, first, new) in [(1, 0, 1), (16, 0, 9), (16, 5, 12)] {
            let q = values(new * d, 10, 3);
            let k = values((first + new) * d, 10, 4);
            let len = intgpt2_model::product::packed_len(first, new);
            let (mut a, mut b) = (vec![0; len], vec![0; len]);
            Direct.scores(id, &q, &k, d, first, &mut a);
            Rows.scores(id, &q, &k, d, first, &mut b);
            assert_eq!(a, b, "scores at d {d}, first {first}, {new} rows");
            let p = values(len, 12, 5);
            let v = values((first + new) * d, 12, 6);
            let (mut a, mut b) = (vec![0; new * d], vec![0; new * d]);
            Direct.mix(id, &p, &v, d, first, &mut a);
            Rows.mix(id, &p, &v, d, first, &mut b);
            assert_eq!(a, b, "mix at d {d}, first {first}, {new} rows");
        }
    }
}
