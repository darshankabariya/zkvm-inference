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
use intgpt2_model::consts as spec;
use intgpt2_model::prim::{bitlen, isqrt};
use intgpt2_model::product::{dot, linear_rows, mix_row, scores_row};
use intgpt2_model::weights::{Config, Layer};
use intgpt2_model::{Logits, Model as IntModel, Observer, ProductId, Products, Stage};
use rayon::prelude::*;
use tensor_full::block::{self as fb, head, ln, lnrow, mix, mlp, prod, qkv, qrow, resid, scores, srow};
use tensor_full::circuit::Table;
use tensor_full::small::{shift_row, split};
use tensor_model::circuit::{Circuit, Col, SegSpec};
use tensor_model::gpt2::{bd, model, weights_circuit, Dims, Model, Sizes, WAt};
use tensor_model::kinds::{emb, logits, Kind};
use tensor_model::pubs::Publics;
use tensor_verify::field::Gl;
use tensor_verify::layout::{ceil_log2, Layout};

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

/// A column's boxes written from a function of its places.
fn fill_col(col: &Col, segs: &mut [Vec<Gl>], f: &(dyn Fn(usize) -> Gl + Sync)) {
    for b in &col.boxes {
        let fixed: usize = b.fixed.iter().map(|&(k, bit)| (bit as usize) << k).sum();
        let vars = &b.vars;
        let seg = &mut segs[b.seg];
        seg.par_iter_mut().with_min_len(1 << 12).enumerate().for_each(|(at, dst)| {
            let mut i = fixed;
            for (p, &k) in vars.iter().enumerate() {
                i |= ((at >> p) & 1) << k;
            }
            *dst = f(i);
        });
    }
}

/// `R`'s segments: every array of the file at its places (`tensor_model::gpt2::weights`), the header's 16
/// words as they are.
pub fn r_segs(file: &[u8], m: &IntModel) -> Result<(Vec<SegSpec>, Vec<Col>, WAt, Vec<Vec<Gl>>), String> {
    let s = sizes_of(&m.w.cfg)?;
    if file.len() != m.w.cfg.file_size() {
        return Err("the file is not of its header's size".into());
    }
    let (wsegs, wcols, w) = weights_circuit(&s);
    let mut segs: Vec<Vec<Gl>> = wsegs.iter().map(|g| zeros(1usize << g.log)).collect();
    let (dl, fl, d, f) = (s.d_log(), s.f_log(), s.d, s.f);
    let header: Vec<u32> = (0..16).map(|k| u32::from_le_bytes([file[4 * k], file[4 * k + 1], file[4 * k + 2], file[4 * k + 3]])).collect();
    let ints = |v: &[i32]| -> Vec<Gl> { v.iter().map(|&x| Gl::from_i64(x as i64)).collect() };
    let vec_col = |segs: &mut Vec<Vec<Gl>>, c: usize, v: &[i32]| {
        let g = ints(v);
        fill_col(&wcols[c], segs, &|i| g[i]);
    };
    let scalar = |segs: &mut Vec<Vec<Gl>>, c: usize, v: u32| fill_col(&wcols[c], segs, &|_| Gl(v as u64));
    let ww = &m.w;
    fill_col(&wcols[w.header], &mut segs, &|i| Gl(header[i] as u64));
    vec_col(&mut segs, w.exp, &ww.exp);
    vec_col(&mut segs, w.gelu, &ww.gelu);
    let wpe = ints(&ww.wpe);
    fill_col(&wcols[w.wpe], &mut segs, &|i| wpe[(i >> dl) * d + (i & ((1 << dl) - 1))]);
    for (l, layer) in ww.layers.iter().enumerate() {
        let c = &w.layers[l];
        vec_col(&mut segs, c.ln1_g, &layer.ln1_g);
        vec_col(&mut segs, c.ln1_b, &layer.ln1_b);
        scalar(&mut segs, c.attn_k, layer.attn_k);
        for (col, v) in [(c.attn_m, &layer.attn_m), (c.attn_b, &layer.attn_b)] {
            let g = ints(v);
            fill_col(&wcols[col], &mut segs, &|i| g[(i >> dl) * d + (i & ((1 << dl) - 1))]);
        }
        vec_col(&mut segs, c.score_m, &layer.score_m);
        let sk: Vec<i32> = layer.score_k.iter().map(|&k| k as i32).collect();
        vec_col(&mut segs, c.score_k, &sk);
        scalar(&mut segs, c.proj_k, layer.proj_k);
        vec_col(&mut segs, c.proj_m, &layer.proj_m);
        vec_col(&mut segs, c.proj_b, &layer.proj_b);
        vec_col(&mut segs, c.ln2_g, &layer.ln2_g);
        vec_col(&mut segs, c.ln2_b, &layer.ln2_b);
        scalar(&mut segs, c.fc_k, layer.fc_k);
        vec_col(&mut segs, c.fc_m, &layer.fc_m);
        vec_col(&mut segs, c.fc_b, &layer.fc_b);
        scalar(&mut segs, c.mproj_k, layer.mproj_k);
        vec_col(&mut segs, c.mproj_m, &layer.mproj_m);
        vec_col(&mut segs, c.mproj_b, &layer.mproj_b);
    }
    vec_col(&mut segs, w.lnf_g, &ww.lnf_g);
    vec_col(&mut segs, w.lnf_b, &ww.lnf_b);
    scalar(&mut segs, w.head_k, ww.head_k);
    vec_col(&mut segs, w.head_m, &ww.head_m);
    scalar(&mut segs, w.emb_k, ww.emb_k);
    vec_col(&mut segs, w.emb_m, &ww.emb_m);
    vec_col(&mut segs, w.emb_c, &ww.emb_c);
    let i8v = |x: u8| Gl::from_i64(x as i8 as i64);
    let dm = (1usize << dl) - 1;
    let fm = (1usize << fl) - 1;
    for (l, layer) in ww.layers.iter().enumerate() {
        let c = &w.layers[l];
        let aw = layer.attn_w;
        // (input i, output o, part): row part * d + o of the file's matrix.
        fill_col(&wcols[c.attn_w], &mut segs, &|i| i8v(aw[((i >> (2 * dl)) * d + ((i >> dl) & dm)) * d + (i & dm)]));
        let pw = layer.proj_w;
        fill_col(&wcols[c.proj_w], &mut segs, &|i| i8v(pw[(i >> dl) * d + (i & dm)]));
        let fw = layer.fc_w;
        fill_col(&wcols[c.fc_w], &mut segs, &|i| i8v(fw[(i >> dl) * d + (i & dm)]));
        let mw = layer.mproj_w;
        fill_col(&wcols[c.mproj_w], &mut segs, &|i| i8v(mw[(i >> fl) * f + (i & fm)]));
    }
    let hw = ww.head_w;
    fill_col(&wcols[w.head_w], &mut segs, &|i| i8v(hw[(i >> dl) * d + (i & dm)]));
    Ok((wsegs, wcols, w, segs))
}

/// `R` laid out: its vector and the places of its columns.
pub struct RData {
    pub laid: Laid,
    pub locs: Vec<Locator>,
    pub wsegs: Vec<SegSpec>,
}

impl RData {
    pub fn new(file: &[u8], m: &IntModel) -> Result<RData, String> {
        let (wsegs, wcols, _, segs) = r_segs(file, m)?;
        let lay = Layout::new(wsegs.iter().enumerate().map(|(i, s)| (i, s.log)).collect());
        let locs = wcols.iter().map(Locator::new).collect();
        Ok(RData { laid: Laid::new(&lay, segs), locs, wsegs })
    }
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

/// A request's witness, ready to prove.
pub struct Prepared {
    pub tm: Model,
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
    /// products' outputs, the uses of the tables' rows, the table of exceptions.
    pub times: Vec<(&'static str, std::time::Duration)>,
    /// The time of each part of the cells and the products' outputs (milestone M26): the embedding, each block,
    /// the head. In memory the parts run at once, so each time is that part's from its start to its end beside
    /// the others, and their sum is more than the time of the whole.
    pub parts: Vec<(String, std::time::Duration)>,
}

impl Prepared {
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
    fn put(&mut self, col: usize, at: usize, v: Gl) {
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
fn clamp(r: i64, bound: i64) -> (i64, i64) {
    if r > bound {
        (bound, 1)
    } else if r < -bound {
        (-bound, -1)
    } else {
        (r, 0)
    }
}

fn half_of(s: u32) -> i128 {
    if s == 0 {
        0
    } else {
        1i128 << (s - 1)
    }
}

/// The columns of Quantise in a domain of elements.
#[derive(Clone, Copy)]
struct QCols {
    uq: usize,
    cell: usize,
    f: usize,
    mark: usize,
    mv: usize,
}

/// Quantise of row `t` (`SPEC-0003`, 4.4): `vals` the row's `n` values. Writes the elements' cells in domain
/// `del` (row `t` at places `j + 2^width_log t`) and the row's in domain `drow`, whose next product's shift is
/// `k`; returns the activations and the shift.
#[allow(clippy::too_many_arguments)]
fn quantise(w: &mut Wr, drow: usize, del: usize, q: QCols, t: usize, width_log: u32, vals: &[i64], bits: u32, k: u32) -> (Vec<i64>, u32) {
    let n = vals.len();
    let mx = vals.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
    let s = bitlen(mx).saturating_sub(bits).min(spec::SHIFT_CAP);
    assert!(s as u64 <= fb::S_MAX, "witness: a row needs a shift of {s}, above {}", fb::S_MAX);
    let mark = vals.iter().position(|v| v.unsigned_abs() == mx).expect("a row has a largest value");
    let sign: i64 = if vals[mark] < 0 { -1 } else { 1 };
    let amax = (1i64 << bits) - 1;
    let mut acts = Vec::with_capacity(n);
    for (j, &v) in vals.iter().enumerate() {
        let at = j + (t << width_log);
        let out = w.round(del, q.uq, at, v as i128, s);
        assert!(out.abs() <= 1 << bits, "witness: Quantise beyond its bound");
        let (a, fl) = clamp(out, amax);
        w.set(del, q.cell, at, a + amax);
        w.set(del, q.f, at, fl);
        w.set(del, q.mark, at, (j == mark) as i64);
        w.set(del, q.mv, at, if j == mark { v } else { 0 });
        acts.push(a);
    }
    w.setu(drow, qrow::S, t, s as u64);
    w.row(drow, qrow::G, t, s);
    w.setu(drow, qrow::LIM, t, fb::S_MAX - s as u64);
    w.set(drow, qrow::SG, t, sign);
    w.cells(drow, qrow::LB, t, sign as i128 * vals[mark] as i128 - ((1i128 << bits) * half_of(s)), &qrow::LB_W);
    w.setu(drow, qrow::SN, t, (k - s) as u64);
    w.row(drow, qrow::GN, t, k - s);
    (acts, s)
}

/// LayerNorm and Quantise of every row of `xs` (rows of `d`): the rows' columns in `drow`, the elements' in
/// `del`. Returns the activations and the rows' shifts.
#[allow(clippy::too_many_arguments)]
fn layer_norm(w: &mut Wr, drow: usize, del: usize, s: &Sizes, bits: u32, xs: &[i64], g: &[i32], bias: &[i32], eps: i64, k: u32) -> (Vec<i64>, Vec<u32>) {
    let (d, dl) = (s.d, s.d_log());
    let tn = xs.len() / d;
    let n = d as i64;
    let mut acts = Vec::with_capacity(tn * d);
    let mut shifts = Vec::with_capacity(tn);
    let q = QCols { uq: ln::UQ, cell: ln::CELL, f: ln::F, mark: ln::MARK, mv: ln::MV };
    for t in 0..tn {
        let row = &xs[t * d..(t + 1) * d];
        let total: i64 = row.iter().sum();
        let mean = (total + (n >> 1)).div_euclid(n);
        let rem1 = total + (n >> 1) - n * mean;
        let sq: i64 = row.iter().map(|&v| (v - mean) * (v - mean)).sum();
        let q2 = sq / n;
        let var = q2 + eps;
        let h = (62 - bitlen(var as u64)) >> 1;
        let vh = (var as u64) << (2 * h);
        let sr = isqrt(vh);
        let inv = (1u64 << 62) / sr;
        let shift = 62 - spec::NRM_FRAC - h;
        w.set(drow, lnrow::MEAN, t, mean);
        w.set(drow, lnrow::REM1, t, rem1);
        w.cells(drow, lnrow::MC, t, mean as i128 + (1 << 24), &lnrow::MC_W);
        w.cells(drow, lnrow::Q2, t, q2 as i128, &lnrow::Q2_W);
        w.set(drow, lnrow::REM2, t, sq - n * q2);
        w.setu(drow, lnrow::H, t, h as u64);
        w.setu(drow, lnrow::P4, t, 1 << (2 * h));
        w.setu(drow, lnrow::LO, t, 1 << (60 - 2 * h));
        w.setu(drow, lnrow::HI, t, 1 << (62 - 2 * h));
        w.cells(drow, lnrow::B1, t, var as i128 - (1i128 << (60 - 2 * h)), &lnrow::B_W);
        w.cells(drow, lnrow::B2, t, (1i128 << (62 - 2 * h)) - 1 - var as i128, &lnrow::B_W);
        w.cells(drow, lnrow::SC, t, sr as i128 - (1 << 30), &lnrow::SC_W);
        let dd = vh as i128 - (sr as i128) * (sr as i128);
        w.cells(drow, lnrow::D1, t, dd, &lnrow::D_W);
        w.cells(drow, lnrow::D2, t, 2 * sr as i128 - dd, &lnrow::D_W);
        w.setu(drow, lnrow::INV, t, inv);
        w.cells(drow, lnrow::IC, t, inv as i128 - 1, &lnrow::D_W);
        let rr = (1i128 << 62) - (inv as i128) * (sr as i128);
        w.cells(drow, lnrow::R3, t, rr, &lnrow::R3_W);
        w.cells(drow, lnrow::R3B, t, sr as i128 - 1 - rr, &lnrow::R3_W);
        w.setu(drow, lnrow::SL, t, shift as u64);
        w.row(drow, lnrow::GL, t, shift);
        let mut vals = vec![0i64; d];
        for (j, val) in vals.iter_mut().enumerate() {
            let at = j + (t << dl);
            let dx = row[j] - mean;
            w.set(del, ln::DSQ, at, dx * dx);
            let nrm = w.round(del, ln::U1, at, dx as i128 * inv as i128, shift);
            *val = w.round(del, ln::U2, at, nrm as i128 * g[j] as i128, spec::LN_GAIN_SHIFT) + bias[j] as i64;
        }
        let (a, s_q) = quantise(w, drow, del, q, t, dl, &vals, bits, k);
        acts.extend(a);
        shifts.push(s_q);
    }
    (acts, shifts)
}

/// The sizes of a row's entries summed, below which crates/model's 32-bit rows give the row's sums as they are: a
/// weight is at most 128 in size, so no sum of such a row, whole or partial, reaches 2^31.
const ROW_32: u64 = 1 << 24;

/// `y[t][o] = sum_i w[o][i] a[t][i]`, `w` int8 of `rows` outputs and `n` inputs, as crates/model's
/// `linear_rows`, and by it where 32 bits hold the row's sums ([`ROW_32`], milestone M26: the compiler makes
/// vector instructions of its loop and not of the 64-bit one); the 64-bit sums otherwise. The same integers
/// either way.
fn linear(w: &[u8], rows: usize, n: usize, a: &[i64]) -> Vec<i64> {
    let tn = a.len() / n;
    let mut y = vec![0i64; tn * rows];
    y.par_chunks_mut(rows).enumerate().for_each_init(
        || (vec![0i32; n], vec![0i32; rows]),
        |(a32, y32), (t, yr)| {
            let ar = &a[t * n..(t + 1) * n];
            if ar.iter().map(|v| v.unsigned_abs()).sum::<u64>() < ROW_32 {
                for (dst, &v) in a32.iter_mut().zip(ar) {
                    *dst = v as i32;
                }
                linear_rows(w, rows, n, a32, y32);
                for (dst, &v) in yr.iter_mut().zip(y32.iter()) {
                    *dst = v as i64;
                }
            } else {
                linear_wide(w, n, ar, yr);
            }
        },
    );
    y
}

/// A row of [`linear`] in 64 bits.
fn linear_wide(w: &[u8], n: usize, ar: &[i64], yr: &mut [i64]) {
    for (o, dst) in yr.iter_mut().enumerate() {
        let wr = &w[o * n..(o + 1) * n];
        *dst = wr.iter().zip(ar).map(|(&wv, &av)| wv as i8 as i64 * av).sum();
    }
}

/// A product's output over its domain's places: entry `(j, t)` at `j + 2^width_log t`, zero beyond `n`.
fn y_seg(y: &[i64], n: usize, width_log: u32, tn: usize) -> Vec<Gl> {
    let mut out = zeros(tn << width_log);
    for t in 0..tn {
        for j in 0..n {
            out[j + (t << width_log)] = Gl::from_i64(y[t * n + j]);
        }
    }
    out
}

/// A product's output requantised, with its bias, and added to the residual `xs` (`SPEC-0003`, 4.5): the
/// columns of domain `dd`. Returns the new residual.
#[allow(clippy::too_many_arguments)]
fn residual(w: &mut Wr, dd: usize, s: &Sizes, xs: &[i64], y: &[i64], m: &[i32], bias: &[i32], k: u32, shifts: &[u32]) -> Vec<i64> {
    let (d, dl) = (s.d, s.d_log());
    let tn = xs.len() / d;
    let rm = spec::RES_MAX;
    let mut out = vec![0i64; tn * d];
    for t in 0..tn {
        let sn = k - shifts[t];
        for j in 0..d {
            let at = j + (t << dl);
            let delta = w.round(dd, resid::U, at, y[t * d + j] as i128 * m[j] as i128, sn) + bias[j] as i64;
            let (o, fl) = clamp(xs[t * d + j] + delta, rm);
            w.cells(dd, resid::E0, at, (o + rm) as i128, &fb::RES_W);
            w.cells(dd, resid::D0, at, (rm - o) as i128, &fb::RES_W);
            w.set(dd, resid::F, at, fl);
            out[t * d + j] = o;
        }
    }
    out
}

/// The products' outputs a part of the witness makes: each product's index and its output.
type Outs = Vec<(usize, Vec<Gl>)>;

/// The embedding (`SPEC-0003`, 4.2): its columns, its two products' outputs, the residual stream after it.
fn embedding(w: &mut Wr, tm: &Model, im: &IntModel, tokens: &[u32], ys: &mut Outs) -> Vec<i64> {
    let s = &tm.sizes;
    let (d, dl) = (s.d, s.d_log());
    let ww = &im.w;
    let rm = spec::RES_MAX;
    let (er, de) = (tm.at.emb_row, tm.at.embed);
    w.setu(er, head::S, 0, ww.emb_k as u64);
    w.row(er, head::G, 0, ww.emb_k);
    let tn = tokens.len();
    let mut x = vec![0i64; tn * d];
    let mut y1 = zeros(tn << dl);
    let mut y2 = zeros(tn << dl);
    for (t, &tok) in tokens.iter().enumerate() {
        let tok = tok as usize;
        for j in 0..1usize << dl {
            y2[j + (t << dl)] = Gl::from_i64(ww.emb_m[tok] as i64);
        }
        for j in 0..d {
            let at = j + (t << dl);
            let hv = ww.head_w[tok * d + j] as i8 as i128;
            y1[at] = Gl::from_i64(hv as i64);
            let e = w.round(de, emb::U, at, hv * ww.emb_m[tok] as i128 * ww.emb_c[j] as i128, ww.emb_k);
            let (o, fl) = clamp(e + ww.wpe[t * d + j] as i64, rm);
            w.cells(de, emb::E0, at, (o + rm) as i128, &fb::RES_W);
            w.cells(de, emb::D0, at, (rm - o) as i128, &fb::RES_W);
            w.set(de, emb::F, at, fl);
            x[t * d + j] = o;
        }
    }
    ys.push((tm.at.y1, y1));
    ys.push((tm.at.y2, y2));
    x
}

/// Block `l` on its input `xs`: its columns and its products' outputs. Returns its two outputs.
fn block(w: &mut Wr, tm: &Model, im: &IntModel, l: usize, xs: &[i64], ys: &mut Outs) -> (Vec<i64>, Vec<i64>) {
    let s = &tm.sizes;
    let layer: &Layer = &im.w.layers[l];
    let dm = &tm.at.blocks[l];
    let pr = &tm.at.bprod[l];
    let eps = im.w.cfg.ln_eps;
    let lt = tm.dims.log_t;
    let bdims = s.block(lt, 0);
    let (dl, fl, dhl) = (s.d_log(), s.f_log(), s.dh_log);
    let (tn, d, f, heads, dh) = (1usize << lt, s.d, s.f, s.heads, 1usize << dhl);
    let (bits_d, bits_f) = (bdims.bits_d(), bdims.bits_f());
    let qkm = bdims.qk_max() as i64;

    // 1, 2. LayerNorm 1 and Quantise.
    let (a1, s1) = layer_norm(w, dm[bd::LN1R], dm[bd::LN1], s, bits_d, xs, &layer.ln1_g, &layer.ln1_b, eps, layer.attn_k);

    // 3, 4, 5. Product 1: the queries, keys and values, requantised, biased and clamped.
    let y = linear(layer.attn_w, 3 * d, d, &a1);
    let mut qkv_vals: Vec<Vec<i64>> = Vec::with_capacity(3);
    for which in 0..3 {
        let dd = dm[bd::Q + which];
        let bound = if which == 2 { spec::V_MAX } else { qkm };
        let (m, bias) = (&layer.attn_m[which * d..(which + 1) * d], &layer.attn_b[which * d..(which + 1) * d]);
        let mut yv_all = vec![0i64; tn * d];
        let mut vals = vec![0i64; tn << dl];
        for t in 0..tn {
            let sn = layer.attn_k - s1[t];
            for j in 0..d {
                let at = j + (t << dl);
                let yv = y[t * 3 * d + which * d + j];
                yv_all[t * d + j] = yv;
                let r = w.round(dd, qkv::U, at, yv as i128 * m[j] as i128, sn) + bias[j] as i64;
                let (o, fl) = clamp(r, bound);
                w.set(dd, qkv::CELL, at, o + bound);
                w.set(dd, qkv::F, at, fl);
                vals[at] = o;
            }
        }
        ys.push((pr[prod::Q + which], y_seg(&yv_all, d, dl, tn)));
        qkv_vals.push(vals);
    }
    let (qv, kv, vv) = (&qkv_vals[0], &qkv_vals[1], &qkv_vals[2]);

    // 6. The heads' shifts.
    for h in 0..heads {
        w.setu(dm[bd::HEADS], head::S, h, layer.score_k[h] as u64);
        w.row(dm[bd::HEADS], head::G, h, layer.score_k[h]);
    }

    // 7, 8. Product 2, the scores, and the attention weights of each row (`SPEC-0003`, 4.6). The product's
    // output at a head beyond the last is that of the columns' zeros less their offset: 2^dh_log qk_max^2.
    let sl = 2 * lt + s.h_log();
    let pad = Gl::from_i64((dh as i64) * qkm * qkm);
    let mut sy = zeros(1usize << sl);
    // crates/model's 32-bit `dot` where 32 bits hold every sum of a head's `dh` products (milestone M26), the 64-bit
    // sums otherwise: the same integers.
    let largest = |v: &[i64]| v.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0) as u128;
    let narrow = largest(qv) * largest(kv) * (dh as u128) < 1 << 31;
    let as32 = |v: &[i64]| if narrow { v.iter().map(|&x| x as i32).collect::<Vec<i32>>() } else { Vec::new() };
    let (q32, k32) = (as32(qv), as32(kv));
    sy.par_chunks_mut(tn).enumerate().for_each(|(rh, out)| {
        let (r, h) = (rh % tn, rh / tn);
        if h >= heads {
            out.fill(pad);
            return;
        }
        let of = |v: usize| (v << dl) + h * dh..(v << dl) + (h + 1) * dh;
        if narrow {
            let q = &q32[of(r)];
            for (j, dst) in out.iter_mut().enumerate() {
                *dst = Gl::from_i64(dot(q, &k32[of(j)]) as i64);
            }
        } else {
            let q = &qv[of(r)];
            for (j, dst) in out.iter_mut().enumerate() {
                *dst = Gl::from_i64(q.iter().zip(&kv[of(j)]).map(|(a, b)| a * b).sum());
            }
        }
    });
    let n_exp = s.n_exp as i64;
    let exp = &im.w.exp;
    let (dsc, dsr, zcol) = (dm[bd::SCORES], dm[bd::SROW], tm.zmax[l]);
    let mut pw: Vec<Vec<i64>> = vec![vec![0i64; tn * tn]; heads];
    for h in 0..heads {
        let (mh, kh) = (layer.score_m[h] as i64, layer.score_k[h]);
        for r in 0..tn {
            let rh = r + tn * h;
            let mut z = vec![0i64; r + 1];
            for (j, zj) in z.iter_mut().enumerate() {
                let at = j + tn * r + tn * tn * h;
                let sv = sy[at].to_i64();
                *zj = w.round(dsc, scores::U, at, sv as i128 * mh as i128, kh);
            }
            let zmax = *z.iter().max().expect("a row has a position");
            w.put(zcol, rh, Gl::from_i64(zmax));
            let mark = z.iter().position(|&v| v == zmax).expect("the largest is in the row");
            let mut es = vec![0i64; r + 1];
            for (j, e) in es.iter_mut().enumerate() {
                let at = j + tn * r + tn * tn * h;
                let dist = zmax - z[j];
                let o = (dist >= n_exp) as i64;
                w.set(dsc, scores::O, at, o);
                w.cells(dsc, scores::DC, at, (dist - o * n_exp) as i128, &scores::DC_W);
                *e = if o == 1 { 0 } else { exp[dist as usize] as i64 };
                w.set(dsc, scores::E, at, *e);
                w.set(dsc, scores::MARK, at, (j == mark) as i64);
            }
            let total: i64 = es.iter().sum();
            let inv = (1i64 << 62) / total;
            for (j, &e) in es.iter().enumerate() {
                let at = j + tn * r + tn * tn * h;
                let p = (e as i128 * inv as i128) >> (62 - spec::P_BITS);
                w.setu(dsc, scores::P0, at, (p & 0xFFFF) as u64);
                w.setu(dsc, scores::P1, at, (p >> 16) as u64);
                w.cells(dsc, scores::REM, at, e as i128 * inv as i128 - (p << (62 - spec::P_BITS)), &scores::REM_W);
                pw[h][r * tn + j] = p as i64;
            }
            w.set(dsr, srow::INV, rh, inv);
            w.cells(dsr, srow::IC, rh, inv as i128 - 1, &srow::IC_W);
            let i1 = (inv - 1) >> 16;
            w.cells(dsr, srow::P1, rh, i1 as i128 * total as i128, &srow::P1_W);
            let rr = (1i128 << 62) - inv as i128 * total as i128;
            w.cells(dsr, srow::R4, rh, rr, &srow::R4_W);
            w.cells(dsr, srow::R4B, rh, total as i128 - 1 - rr, &srow::R4_W);
        }
    }
    ys.push((pr[prod::SCORES], sy));

    // 9, 10. Product 3, the attention's output, and Quantise.
    let mut o = vec![0i64; tn << dl];
    // Position after position, each position's values side by side, as crates/model's `mix_row` goes (milestone
    // M26: the same sums as going value after value over the positions, which reads the values far apart).
    o.par_chunks_mut(1 << dl).enumerate().for_each(|(r, out)| {
        for h in 0..heads {
            let acc = &mut out[h * dh..(h + 1) * dh];
            for j in 0..=r {
                let p = pw[h][r * tn + j];
                if p != 0 {
                    let v = &vv[(j << dl) + h * dh..(j << dl) + (h + 1) * dh];
                    for (dst, &x) in acc.iter_mut().zip(v) {
                        *dst += p * x;
                    }
                }
            }
        }
    });
    ys.push((pr[prod::MIX], o.iter().map(|&v| Gl::from_i64(v)).collect()));
    let qm = QCols { uq: mix::UQ, cell: mix::CELL, f: mix::F, mark: mix::MARK, mv: mix::MV };
    let mut a_mix = Vec::with_capacity(tn * d);
    let mut s_mix = Vec::with_capacity(tn);
    for t in 0..tn {
        let (a, sq) = quantise(w, dm[bd::MIXR], dm[bd::MIX], qm, t, dl, &o[t << dl..(t << dl) + d], bits_d, layer.proj_k);
        a_mix.extend(a);
        s_mix.push(sq);
    }

    // 11. Product 4 and the first addition to the residual.
    let y = linear(layer.proj_w, d, d, &a_mix);
    ys.push((pr[prod::PROJ], y_seg(&y, d, dl, tn)));
    let x1 = residual(w, dm[bd::R1], s, xs, &y, &layer.proj_m, &layer.proj_b, layer.proj_k, &s_mix);

    // 12, 13. LayerNorm 2 and Quantise.
    let (a2, s2) = layer_norm(w, dm[bd::LN2R], dm[bd::LN2], s, bits_d, &x1, &layer.ln2_g, &layer.ln2_b, eps, layer.fc_k);

    // 14, 15. Product 5, GELU and Quantise.
    let y = linear(layer.fc_w, f, d, &a2);
    ys.push((pr[prod::FC], y_seg(&y, f, fl, tn)));
    let half_gelu = bdims.half_gelu() as i64;
    let gelu = &im.w.gelu;
    let dmlp = dm[bd::MLP];
    let qf = QCols { uq: mlp::UQ, cell: mlp::CELL, f: mlp::F, mark: mlp::MARK, mv: mlp::MV };
    let mut a3 = Vec::with_capacity(tn * f);
    let mut s3 = Vec::with_capacity(tn);
    for t in 0..tn {
        let sn = layer.fc_k - s2[t];
        let mut vals = vec![0i64; f];
        for (i, val) in vals.iter_mut().enumerate() {
            let at = i + (t << fl);
            let r = w.round(dmlp, mlp::U, at, y[t * f + i] as i128 * layer.fc_m[i] as i128, sn) + layer.fc_b[i] as i64;
            let (g, gf) = clamp(r, spec::GELU_IN_MAX);
            w.cells(dmlp, mlp::GC, at, (g + spec::GELU_IN_MAX) as i128, &[16, 10]);
            w.cells(dmlp, mlp::GC + 2, at, (spec::GELU_IN_MAX - g) as i128, &[16, 10]);
            w.set(dmlp, mlp::GF, at, gf);
            let br = if g < -half_gelu {
                -1
            } else if g >= half_gelu {
                1
            } else {
                0
            };
            w.set(dmlp, mlp::BR, at, br);
            let gv = if br == 0 { gelu[(g + half_gelu) as usize] as i64 } else { 0 };
            w.set(dmlp, mlp::GV, at, gv);
            *val = intgpt2_model::prim::gelu(g, gelu);
        }
        let (a, sq) = quantise(w, dm[bd::MLPR], dmlp, qf, t, fl, &vals, bits_f, layer.mproj_k);
        a3.extend(a);
        s3.push(sq);
    }

    // 16. Product 6 and the second addition to the residual.
    let y = linear(layer.mproj_w, d, f, &a3);
    ys.push((pr[prod::MPROJ], y_seg(&y, d, dl, tn)));
    let x2 = residual(w, dm[bd::R2], s, &x1, &y, &layer.mproj_m, &layer.mproj_b, layer.mproj_k, &s3);
    (x1, x2)
}

/// The head (`SPEC-0003`, 4.9 and 4.10) at the positions before each reply token: the final LayerNorm, the
/// logits, their clamp to 32 bits, and the arg-max. Returns the logits, `R` rows of `vocab`.
fn head_part(w: &mut Wr, tm: &Model, im: &IntModel, x: &[i64], reply: &[u32], ys: &mut Outs) -> Result<Vec<i32>, String> {
    let s = &tm.sizes;
    let ww = &im.w;
    let (d, dl, v, vl) = (s.d, s.d_log(), s.vocab, s.v_log());
    let (rn, p) = (tm.dims.r(), tm.dims.p());
    let bits_d = s.block(tm.dims.log_t, 0).bits_d();
    let rm = spec::RES_MAX;
    let xs: Vec<i64> = x[(p - 1) * d..(p - 1 + rn) * d].to_vec();
    // The products of the shift of positions: the residual at t' + P - 1 and its sum over the row, each cell
    // pair as the number e0 + 2^16 e1 = x + RES_MAX.
    let mut ysum = zeros(rn);
    let mut ysh = zeros(rn << dl);
    for t in 0..rn {
        let mut acc = 0i64;
        for j in 0..d {
            let e = xs[t * d + j] + rm;
            ysh[j + (t << dl)] = Gl::from_i64(e);
            acc += e;
        }
        ysum[t] = Gl::from_i64(acc);
    }
    ys.push((tm.at.ysum, ysum));
    ys.push((tm.at.ysh, ysh));
    let (act, shifts) = layer_norm(w, tm.at.hrows, tm.at.fln, s, bits_d, &xs, &ww.lnf_g, &ww.lnf_b, ww.cfg.ln_eps, ww.head_k);
    let y = linear(ww.head_w, v, d, &act);
    ys.push((tm.at.head, y_seg(&y, v, vl, rn)));
    let dl_ = tm.at.logits;
    let two31 = 1i64 << 31;
    let mut out = vec![0i32; rn * v];
    let mut tops = vec![0i64; rn];
    for t in 0..rn {
        let sh = ww.head_k - shifts[t];
        for k in 0..v {
            let at = k + (t << vl);
            let r = w.round(dl_, logits::U, at, y[t * v + k] as i128 * ww.head_m[k] as i128, sh);
            let (lg, fl) = if r > i32::MAX as i64 {
                (i32::MAX as i64, 1)
            } else if r < i32::MIN as i64 {
                (i32::MIN as i64, -1)
            } else {
                (r, 0)
            };
            w.cells(dl_, logits::E0, at, (lg + two31) as i128, &[16, 16]);
            w.set(dl_, logits::F, at, fl);
            out[t * v + k] = lg as i32;
        }
        let want = intgpt2_model::prim::argmax(&out[t * v..(t + 1) * v]);
        if want != reply[t] as usize {
            return Err(format!("reply token {t} is {} where the integer model's arg-max is {want}", reply[t]));
        }
        let top = out[t * v + want] as i64 + two31;
        tops[t] = top;
        for k in 0..v {
            let at = k + (t << vl);
            let e = out[t * v + k] as i64 + two31;
            w.cells(dl_, logits::D0, at, (top - e - (k < want) as i64) as i128, &[16, 16]);
        }
    }
    let mut ytop = zeros(rn << vl);
    for t in 0..rn {
        for k in 0..1usize << vl {
            ytop[k + (t << vl)] = Gl::from_i64(tops[t]);
        }
    }
    ys.push((tm.at.top, ytop));
    Ok(out)
}

/// What a part of the witness gives: the residual stream after the embedding, after a block's attention and
/// after the block, or the head's logits.
enum Done {
    Emb(Vec<i64>),
    Block(Vec<i64>, Vec<i64>),
    Head(Result<Vec<i32>, String>),
}

/// The part of the witness that writes each segment of the cells (`prepare_in`): the embedding's domains part 0,
/// block l's domains and its column of the rows' largest scores part 1 + l, every other domain but the
/// exceptions' the head's (the last part). The exceptions' columns and the counts are written after the parts.
/// A segment holds one column's box (`tensor_model::gpt2`), so no segment is written by two parts.
fn owners(tm: &Model, parts: usize) -> Vec<Option<usize>> {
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
    /// The cells, every segment written but the exceptions' and the counts'.
    fn cells(&mut self, _cells: &Store) {}
    /// Domain `d`'s uses, added to `counts` (prover.rs, `collect`).
    #[allow(clippy::too_many_arguments)]
    fn count(&mut self, circ: &Circuit<Kind>, d: usize, cr: &Reader, wr: &Reader, y: &Store, pubs: &Publics, tables: &Tables, counts: &mut Counts) {
        collect(circ, d, cr, wr, y, pubs, tables, counts);
    }
    /// The segments `segs` of the cells were written again, some with another length.
    fn rewritten(&mut self, _cells: &Store, _segs: &[usize]) {}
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

/// [`prepare_in`] with the count of an engine ([`Counter`]).
pub fn prepare_with(im: &IntModel, rd: &RData, prompt: &[u32], reply: &[u32], dir: Option<&std::path::Path>, counter: &mut impl Counter) -> Result<Prepared, String> {
    let s = sizes_of(&im.w.cfg)?;
    let (pn, rn) = (prompt.len(), reply.len());
    let tn = pn + rn;
    if pn == 0 || !tn.is_power_of_two() || !rn.is_power_of_two() || tn > 1 << s.max_log_t() {
        return Err(format!("a prompt of {pn} and a reply of {rn} tokens: this build proves P + R and R powers of two, P at least 1, P + R at most {}", 1usize << s.max_log_t()));
    }
    let mut tokens = prompt.to_vec();
    tokens.extend_from_slice(reply);
    let mut times = Vec::new();
    let mut clock = std::time::Instant::now();
    let mut lap = |name: &'static str, times: &mut Vec<(&'static str, std::time::Duration)>| {
        times.push((name, clock.elapsed()));
        clock = std::time::Instant::now();
    };
    let mut st = im.start();
    let mut obs = Stages::default();
    let all = im.extend(&mut st, &tokens, Logits::All, &mut Rows, &mut obs).map_err(|e| format!("the forward pass: {e:?}"))?;
    lap("the forward pass of crates/model", &mut times);
    let dims0 = Dims { log_t: tn.trailing_zeros(), log_r: rn.trailing_zeros(), log_e: 0 };
    let tm0 = model(s, dims0);
    let circ = &tm0.circuit;
    let lens: Vec<usize> = circ.segs.iter().map(|g| 1usize << g.log).collect();
    let ylens: Vec<usize> = circ.products.iter().map(|p| 1usize << circ.domains[p.dom].n).collect();
    let (mut cells, mut ys) = match dir {
        Some(dir) => {
            let at = |name: &str| dir.join(format!("{name}-{}", std::process::id()));
            let cells = Store::mapped(&at("cells"), &lens).map_err(|e| format!("the cells' file in {}: {e}", dir.display()))?;
            let ys = Store::mapped(&at("outputs"), &ylens).map_err(|e| format!("the outputs' file in {}: {e}", dir.display()))?;
            (cells, ys)
        }
        None => (Store::memory(&lens), Store::memory(&ylens)),
    };
    let locs: Vec<Locator> = circ.ccols.iter().map(Locator::new).collect();
    let names: Vec<&'static str> = circ.ccols.iter().map(|c| c.name).collect();
    // The witness's parts: the embedding (0), block l (1 + l), the head (the last). Each starts from crates/model's
    // residual stream before it and writes the columns of its own domains; its outputs are compared with
    // crates/model's after, so the input of a part is the output of the part before it once that output is found
    // equal to crates/model's. In memory the parts run at once (milestone M20); with the mapped store one at a
    // time, each part's products' outputs put as soon as it ends, the memory of M19's run.
    let parts = s.n_layer + 2;
    let owner = owners(&tm0, parts);
    let as64 = |v: &[i32]| v.iter().map(|&x| x as i64).collect::<Vec<i64>>();
    let ins: Vec<Vec<i64>> = (0..=s.n_layer).map(|l| if l == 0 { as64(&obs.emb) } else { as64(&obs.mlp[l - 1]) }).collect();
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
        let run = |part: usize, segs: Vec<Option<&mut [Gl]>>| -> (Done, Outs) {
            let began = std::time::Instant::now();
            let mut w = Wr::new(segs, &locs, &tm0.cols, &names);
            let mut out = Outs::new();
            let done = if part == 0 {
                Done::Emb(embedding(&mut w, &tm0, im, &tokens, &mut out))
            } else if part <= s.n_layer {
                let (x1, x2) = block(&mut w, &tm0, im, part - 1, &ins[part - 1], &mut out);
                Done::Block(x1, x2)
            } else {
                Done::Head(head_part(&mut w, &tm0, im, &ins[s.n_layer], reply, &mut out))
            };
            w.end();
            part_times.lock().expect("the parts' times")[part] = began.elapsed();
            (done, out)
        };
        if dir.is_none() {
            let all: Vec<(Done, Outs)> = held.into_par_iter().enumerate().map(|(p, segs)| run(p, segs)).collect();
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
                    let (d, out) = run(p, segs);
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
    lap("the cells and the products' outputs", &mut times);

    // The uses of each table's rows and the exceptions, from every domain but the exceptions'.
    let pubs = Publics { input: &tokens, reply };
    let tables = Tables { gelu: im.w.gelu.iter().map(|&g| Gl::from_i64(g as i64)).collect(), exp: im.w.exp.iter().map(|&g| Gl::from_i64(g as i64)).collect() };
    let wr = Reader::laid(&rd.laid, &rd.locs);
    let mut counts = Counts::new(s.gelu_log, s.exp_log());
    assert!(!ys.is_mapped() || ys.held() == 0, "each product's output has its domain's length");
    counter.cells(&cells);
    {
        let cr = Reader::store(&cells, &locs);
        for d in 0..circ.domains.len() {
            if d != tm0.at.exc {
                counter.count(circ, d, &cr, &wr, &ys, &pubs, &tables, &mut counts);
                // The pages of the values read go back once the domain is done (milestone M19).
                cells.release();
                ys.release();
            }
        }
    }
    cells.release();
    ys.release();
    if !counts.problems.is_empty() {
        return Err(format!("the witness does not hold: {:?}", counts.problems));
    }
    lap("the uses of the tables' rows", &mut times);
    let exceptions = distinct(&counts.exc);
    let log_e = ceil_log2(exceptions);
    let tm = model(s, Dims { log_e, ..dims0 });
    // The same columns and segments: only those of the exceptions and their count change their length (they
    // are then held in memory, a few thousand values).
    assert_eq!(tm.circuit.segs.len(), cells.len());
    let mut again: Vec<usize> = Vec::new();
    for (k, spec) in tm.circuit.segs.iter().enumerate() {
        if cells.seg(k).len() != 1usize << spec.log {
            cells.put(k, zeros(1usize << spec.log));
            again.push(k);
        }
    }
    let locs: Vec<Locator> = tm.circuit.ccols.iter().map(Locator::new).collect();
    let (exc_cols, ccount) = exception_table(&counts.exc, log_e);
    let seg_of = |c: usize| tm.circuit.ccols[c].boxes[0].seg;
    for (k, col) in exc_cols.into_iter().enumerate() {
        cells.put(seg_of(tm.cols[tm.at.exc][k]), col);
        again.push(seg_of(tm.cols[tm.at.exc][k]));
    }
    cells.put(seg_of(tm.counts[Table::Exc as usize]), ccount);
    again.extend(tm.counts.iter().map(|&c| seg_of(c)));
    {
        let cr = Reader::store(&cells, &locs);
        let mut c2 = Counts::new(s.gelu_log, s.exp_log());
        collect(&tm.circuit, tm.at.exc, &cr, &wr, &ys, &pubs, &tables, &mut c2);
        if !c2.problems.is_empty() {
            return Err(format!("the table of exceptions does not hold: {:?}", c2.problems));
        }
        counts.range.iter_mut().zip(&c2.range).for_each(|(a, b)| *a += b);
    }
    let as_gl = |v: &[u64]| v.iter().map(|&c| Gl(c)).collect::<Vec<Gl>>();
    cells.put(seg_of(tm.counts[Table::Range as usize]), as_gl(&counts.range));
    cells.put(seg_of(tm.counts[Table::Gelu as usize]), as_gl(&counts.gelu));
    cells.put(seg_of(tm.counts[Table::Small as usize]), as_gl(&counts.small));
    cells.put(seg_of(tm.counts[Table::Exp as usize]), as_gl(&counts.exp));
    let used = |v: &[u64]| v.iter().filter(|&&c| c > 0).count();
    let used_rows = [used(&counts.range), used(&counts.gelu), exceptions, used(&counts.small), used(&counts.exp)];
    again.sort_unstable();
    again.dedup();
    counter.rewritten(&cells, &again);
    cells.release();
    lap("the table of exceptions", &mut times);
    let name = |part: usize| if part == 0 { "the embedding".to_string() } else if part <= s.n_layer { format!("block {}", part - 1) } else { "the head".to_string() };
    let parts = part_times.into_inner().expect("the parts' times").into_iter().enumerate().map(|(k, d)| (name(k), d)).collect();
    Ok(Prepared { tm, cells, locs, y: ys, prompt: prompt.to_vec(), reply: reply.to_vec(), logits: logits_w, exceptions, used_rows, times, parts })
}

/// The counts of uses of the rows of the table of ranges, `GELU`, the small table and `EXP` made again from
/// the committed values, as an honest prover derives them; the table of exceptions and its counts are left
/// as they are. For the tamper cases, which change a committed value and leave the rest as an honest prover
/// would. Returns what does not hold (`Counts::problems`).
pub fn recount(p: &mut Prepared, rd: &RData, tables: &Tables) -> Vec<String> {
    let tm = &p.tm;
    let circ = &tm.circuit;
    let tokens = p.tokens();
    let pubs = Publics { input: &tokens, reply: &p.reply };
    let wr = Reader::laid(&rd.laid, &rd.locs);
    let mut counts = Counts::new(tm.sizes.gelu_log, tm.sizes.exp_log());
    {
        let cr = Reader::store(&p.cells, &p.locs);
        for d in 0..circ.domains.len() {
            collect(circ, d, &cr, &wr, &p.y, &pubs, tables, &mut counts);
        }
    }
    let seg_of = |c: usize| circ.ccols[c].boxes[0].seg;
    for (t, v) in [(Table::Range, &counts.range), (Table::Gelu, &counts.gelu), (Table::Small, &counts.small), (Table::Exp, &counts.exp)] {
        let dst = p.cells.seg_mut(seg_of(tm.counts[t as usize]));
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
