//! The witness of one block of the integer GPT-2 and the block's part of `R` (milestone M17), from
//! crates/model's weights file and primitives (`SPEC-0003`, sections 4.3 to 4.8).
//!
//! [`prepare`] computes the block on its input with the same integer operations as crates/model's
//! forward pass, and writes every committed column of tensor-full's `block::block` as it goes: each
//! rounding's five cells, each clamp's flag and cells, each row's shifts and their rows of the small
//! table, the marks of Quantise, the reciprocals with their remainders. It then runs every relation at
//! every index ([`crate::prover::collect`]), which also counts the uses of each table's rows and finds the
//! exceptions, and lays out the table of exceptions.
//!
//! The witness holds only where its integers are crates/model's: the tests compare the block's outputs
//! and every product's input with the forward pass's.
use intgpt2_model::consts as spec;
use intgpt2_model::prim::{self, bitlen, isqrt, rshr};
use intgpt2_model::weights::Config;
use intgpt2_model::{Direct, Logits, Model, Observer, Stage};
use rayon::prelude::*;
use tensor_full::block::{self as b, dom, head, ln, lnrow, mix, mlp, prod, qkv, qrow, resid, scores, srow, x, Block, Dims};
use tensor_full::circuit::{Seg, Table};
use tensor_full::small::{shift_row, split};
use tensor_verify::field::Gl;
use tensor_verify::layout::ceil_log2;

use crate::prover::{collect, distinct, exception_table, Counts, Data, Tables, WData};

/// A block's sizes from a weights file's configuration: a head's size and the length of `GELU` must be
/// powers of two.
pub fn dims_of(cfg: &Config, log_t: u32, log_e: u32) -> Dims {
    let dh = cfg.d_head();
    assert!(dh.is_power_of_two(), "a head's size is a power of two");
    assert!(cfg.n_gelu.is_power_of_two(), "GELU's length is a power of two");
    let dims = Dims {
        d: cfg.n_embd,
        heads: cfg.n_head,
        dh_log: dh.trailing_zeros(),
        f: cfg.d_mlp,
        n_exp: cfg.n_exp,
        gelu_log: cfg.n_gelu.trailing_zeros(),
        log_t,
        log_e,
    };
    dims.check();
    dims
}

/// Block `l`'s part of `R`: its segments in the order of `block::block`, each padded with zeros.
pub fn weights(blk: &Block, model: &Model, l: usize) -> WData {
    let (circ, dims, w) = (&blk.circuit, blk.dims, &blk.w);
    let layer = &model.w.layers[l];
    let (d, f) = (dims.d, dims.f);
    let (dl, fl) = (dims.d_log(), dims.f_log());
    let mut segs: Vec<Vec<Gl>> = circ.wsegs.iter().map(|s| vec![Gl::ZERO; 1usize << s.log]).collect();
    // A matrix of `rows` outputs and `n` inputs, from row `row0` of the file's: entry (out, in) at index
    // out 2^in_log + in.
    let mat = |dst: &mut Vec<Gl>, src: &[u8], rows: usize, n: usize, row0: usize, in_log: u32| {
        for o in 0..rows {
            for i in 0..n {
                dst[(o << in_log) + i] = Gl::from_i64(src[(row0 + o) * n + i] as i8 as i64);
            }
        }
    };
    mat(&mut segs[w.wq], layer.attn_w, d, d, 0, dl);
    mat(&mut segs[w.wk], layer.attn_w, d, d, d, dl);
    mat(&mut segs[w.wv], layer.attn_w, d, d, 2 * d, dl);
    mat(&mut segs[w.wp], layer.proj_w, d, d, 0, dl);
    mat(&mut segs[w.wf], layer.fc_w, f, d, 0, dl);
    mat(&mut segs[w.wm], layer.mproj_w, d, f, 0, fl);
    let vector = |dst: &mut Vec<Gl>, src: &[i32]| {
        for (k, &v) in src.iter().enumerate() {
            dst[k] = Gl::from_i64(v as i64);
        }
    };
    vector(&mut segs[w.mq], &layer.attn_m[..d]);
    vector(&mut segs[w.mk], &layer.attn_m[d..2 * d]);
    vector(&mut segs[w.mv], &layer.attn_m[2 * d..]);
    vector(&mut segs[w.bq], &layer.attn_b[..d]);
    vector(&mut segs[w.bk], &layer.attn_b[d..2 * d]);
    vector(&mut segs[w.bv], &layer.attn_b[2 * d..]);
    vector(&mut segs[w.mp], &layer.proj_m);
    vector(&mut segs[w.bp], &layer.proj_b);
    vector(&mut segs[w.mm], &layer.mproj_m);
    vector(&mut segs[w.bm], &layer.mproj_b);
    vector(&mut segs[w.ln1_g], &layer.ln1_g);
    vector(&mut segs[w.ln1_b], &layer.ln1_b);
    vector(&mut segs[w.ln2_g], &layer.ln2_g);
    vector(&mut segs[w.ln2_b], &layer.ln2_b);
    vector(&mut segs[w.mf], &layer.fc_m);
    vector(&mut segs[w.bf], &layer.fc_b);
    vector(&mut segs[w.score_m], &layer.score_m);
    let score_k: Vec<i32> = layer.score_k.iter().map(|&k| k as i32).collect();
    vector(&mut segs[w.score_k], &score_k);
    segs[w.attn_k][0] = Gl(layer.attn_k as u64);
    segs[w.proj_k][0] = Gl(layer.proj_k as u64);
    segs[w.fc_k][0] = Gl(layer.fc_k as u64);
    segs[w.mproj_k][0] = Gl(layer.mproj_k as u64);
    segs[w.eps][0] = Gl(model.w.cfg.ln_eps as u64);
    vector(&mut segs[w.gelu], &model.w.gelu);
    vector(&mut segs[w.exp], &model.w.exp);
    WData { segs }
}

/// The residual stream of the forward pass at each stage, for every position of `tokens`.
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

/// crates/model's forward pass on `tokens`, with the residual stream at each stage.
pub fn stages(model: &Model, tokens: &[u32]) -> Stages {
    let mut st = model.start();
    let mut obs = Stages::default();
    model.extend(&mut st, tokens, Logits::None, &mut Direct, &mut obs).expect("the forward pass runs");
    obs
}

impl Stages {
    /// Block `l`'s input.
    pub fn input(&self, l: usize) -> &[i32] {
        if l == 0 {
            &self.emb
        } else {
            &self.mlp[l - 1]
        }
    }
}

/// A block's witness, ready to prove.
pub struct Prepared {
    pub block: Block,
    pub data: Data,
    pub wd: WData,
    /// The block's outputs, as the forward pass gives them: the residual after its attention half and
    /// after its MLP half, every position's `n_embd` values.
    pub r1: Vec<i32>,
    pub r2: Vec<i32>,
    /// What each product took as its activations, row by row, as crates/model's `Products` takes them.
    pub acts: Acts,
    /// The distinct exceptions, and the uses of the tables' rows that are used at least once.
    pub exceptions: usize,
    pub used_rows: [usize; 5],
}

/// The activations of the products, as crates/model hands them to its `Products`: the input of the
/// attention's three products, the attention weights of each head in its packed rows, the input of the
/// projection, of the first and of the second product of the MLP.
#[derive(Default, Clone)]
pub struct Acts {
    pub attn: Vec<i32>,
    pub p: Vec<Vec<i32>>,
    pub proj: Vec<i32>,
    pub fc: Vec<i32>,
    pub mproj: Vec<i32>,
}

/// The committed columns, written by domain and column.
struct Cols<'a> {
    segs: &'a mut [Vec<Gl>],
    cols: &'a [Vec<Seg>],
}

const TWO63: i128 = 1 << 63;

impl Cols<'_> {
    #[inline(always)]
    fn set(&mut self, d: usize, c: usize, at: usize, v: i64) {
        self.segs[self.cols[d][c]][at] = Gl::from_i64(v);
    }
    #[inline(always)]
    fn setu(&mut self, d: usize, c: usize, at: usize, v: u64) {
        self.segs[self.cols[d][c]][at] = Gl(v);
    }
    /// The cells of a number from 0 to below 2^(16 (n - 1) + the last width).
    fn cells(&mut self, d: usize, c: usize, at: usize, v: i128, widths: &[u32]) {
        let n = widths.len();
        let bits = 16 * (n as u32 - 1) + widths[n - 1];
        assert!(v >= 0 && v < 1i128 << bits, "witness: {v} in {bits} bits ({}, column {c}, index {at})", self.name(d));
        for k in 0..n {
            self.setu(d, c + k, at, (v >> (16 * k)) as u64 & 0xFFFF);
        }
    }
    /// A shift's 13 values.
    fn row(&mut self, d: usize, c: usize, at: usize, s: u32) {
        for (k, &r) in shift_row(s).iter().enumerate() {
            self.setu(d, c + k, at, r);
        }
    }
    /// The rounding gadget's five cells for `rshr(expr, s)`; returns `rshr(expr, s)`.
    fn round(&mut self, d: usize, c: usize, at: usize, expr: i128, s: u32) -> i64 {
        let half = if s == 0 { 0 } else { 1i128 << (s - 1) };
        let z = expr + half + TWO63;
        assert!(z >= 0 && z < 1i128 << 64, "witness: a rounding out of range ({}, index {at})", self.name(d));
        for (k, &p) in split(z as u64, s).iter().enumerate() {
            self.setu(d, c + k, at, p);
        }
        let out = ((z >> s) - (TWO63 >> s)) as i64;
        debug_assert_eq!(out, rshr(expr as i64, s));
        out
    }
    fn name(&self, d: usize) -> &'static str {
        const NAMES: [&str; dom::COUNT] = [
            "x", "ln1 rows", "ln1", "q", "k", "v", "heads", "scores", "score rows", "mix", "mix rows", "r1", "ln2 rows", "ln2",
            "mlp", "mlp rows", "r2", "exceptions",
        ];
        NAMES[d]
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

/// Quantise of row `t` (`SPEC-0003`, 4.4): `vals` the row's 2^`width_log` values (zero in the padding),
/// `n` of them real. Writes the elements' cells in domain `del` and the row's in domain `drow`, whose next
/// product's shift is `k`; returns the activations (the real ones) and the shift.
#[allow(clippy::too_many_arguments)]
fn quantise(w: &mut Cols, drow: usize, del: usize, q: QCols, t: usize, width_log: u32, vals: &[i64], n: usize, bits: u32, k: u32) -> (Vec<i64>, u32) {
    let mx = vals[..n].iter().map(|v| v.unsigned_abs()).max().unwrap_or(0);
    let s = bitlen(mx).saturating_sub(bits).min(spec::SHIFT_CAP);
    assert!(s as u64 <= b::S_MAX, "witness: a row of {} needs a shift of {s}, above {}", w.name(drow), b::S_MAX);
    let mark = vals[..n].iter().position(|v| v.unsigned_abs() == mx).expect("a row has a largest value");
    let sign: i64 = if vals[mark] < 0 { -1 } else { 1 };
    let amax = (1i64 << bits) - 1;
    let mut acts = Vec::with_capacity(n);
    for (j, &v) in vals.iter().enumerate() {
        let at = j + (t << width_log);
        let out = w.round(del, q.uq, at, v as i128, s);
        assert!(out.abs() <= 1 << bits, "witness: Quantise beyond its bound in {}", w.name(del));
        let (a, fl) = clamp(out, amax);
        w.set(del, q.cell, at, a + amax);
        w.set(del, q.f, at, fl);
        w.set(del, q.mark, at, (j == mark) as i64);
        w.set(del, q.mv, at, if j == mark { v } else { 0 });
        if j < n {
            acts.push(a);
        }
    }
    w.setu(drow, qrow::S, t, s as u64);
    w.row(drow, qrow::G, t, s);
    w.setu(drow, qrow::LIM, t, b::S_MAX - s as u64);
    w.set(drow, qrow::SG, t, sign);
    w.cells(drow, qrow::LB, t, sign as i128 * vals[mark] as i128 - ((1i128 << bits) * half_of(s)), &qrow::LB_W);
    w.setu(drow, qrow::SN, t, (k - s) as u64);
    w.row(drow, qrow::GN, t, k - s);
    (acts, s)
}

/// LayerNorm and Quantise of every row of `xs` (`tn` rows of `d`): the rows' columns in `drow`, the
/// elements' in `del`. Returns the activations (`tn` rows of `d`) and the rows' shifts.
#[allow(clippy::too_many_arguments)]
fn layer_norm(w: &mut Cols, drow: usize, del: usize, dims: &Dims, xs: &[i64], g: &[i32], bias: &[i32], eps: i64, k: u32) -> (Vec<i64>, Vec<u32>) {
    let (d, dl) = (dims.d, dims.d_log());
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
        let s = isqrt(vh);
        let inv = (1u64 << 62) / s;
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
        w.cells(drow, lnrow::SC, t, s as i128 - (1 << 30), &lnrow::SC_W);
        let dd = vh as i128 - (s as i128) * (s as i128);
        w.cells(drow, lnrow::D1, t, dd, &lnrow::D_W);
        w.cells(drow, lnrow::D2, t, 2 * s as i128 - dd, &lnrow::D_W);
        w.setu(drow, lnrow::INV, t, inv);
        w.cells(drow, lnrow::IC, t, inv as i128 - 1, &lnrow::D_W);
        let rr = (1i128 << 62) - (inv as i128) * (s as i128);
        w.cells(drow, lnrow::R3, t, rr, &lnrow::R3_W);
        w.cells(drow, lnrow::R3B, t, s as i128 - 1 - rr, &lnrow::R3_W);
        w.setu(drow, lnrow::SL, t, shift as u64);
        w.row(drow, lnrow::GL, t, shift);
        let mut vals = vec![0i64; 1 << dl];
        for (j, val) in vals.iter_mut().enumerate() {
            let at = j + (t << dl);
            let (xv, gj, bj) = if j < d { (row[j], g[j] as i64, bias[j] as i64) } else { (0, 0, 0) };
            let dx = xv - mean;
            w.set(del, ln::DSQ, at, if j < d { dx * dx } else { 0 });
            let nrm = w.round(del, ln::U1, at, dx as i128 * inv as i128, shift);
            *val = w.round(del, ln::U2, at, nrm as i128 * gj as i128, spec::LN_GAIN_SHIFT) + bj;
        }
        let (a, s_q) = quantise(w, drow, del, q, t, dl, &vals, d, dims.bits_d(), k);
        acts.extend(a);
        shifts.push(s_q);
    }
    (acts, shifts)
}

/// `y[t][o] = sum_i w[o][i] a[t][i]`, `w` int8 of `rows` outputs and `n` inputs, as crates/model's
/// `linear_rows`.
fn linear(w: &[u8], rows: usize, n: usize, a: &[i64]) -> Vec<i64> {
    let tn = a.len() / n;
    let mut y = vec![0i64; tn * rows];
    y.par_chunks_mut(rows).enumerate().for_each(|(t, yr)| {
        let ar = &a[t * n..(t + 1) * n];
        for (o, dst) in yr.iter_mut().enumerate() {
            let wr = &w[o * n..(o + 1) * n];
            *dst = wr.iter().zip(ar).map(|(&wv, &av)| wv as i8 as i64 * av).sum();
        }
    });
    y
}

/// A product's output over its domain's indices: entry `(j, t)` at `j + 2^width_log t`.
fn y_seg(y: &[i64], n: usize, width_log: u32, tn: usize) -> Vec<Gl> {
    let mut out = vec![Gl::ZERO; tn << width_log];
    for t in 0..tn {
        for j in 0..n {
            out[j + (t << width_log)] = Gl::from_i64(y[t * n + j]);
        }
    }
    out
}

/// A product's output requantised, with its bias, and added to the residual `xs` (`SPEC-0003`, 4.5): the
/// columns of domain `dd` (`r1` or `r2`). Returns the new residual.
#[allow(clippy::too_many_arguments)]
fn residual(w: &mut Cols, dd: usize, dims: &Dims, xs: &[i64], y: &[i64], m: &[i32], bias: &[i32], k: u32, shifts: &[u32]) -> Vec<i64> {
    let (d, dl) = (dims.d, dims.d_log());
    let tn = xs.len() / d;
    let rm = spec::RES_MAX;
    let mut out = vec![0i64; tn * d];
    for t in 0..tn {
        let sn = k - shifts[t];
        for j in 0..1usize << dl {
            let at = j + (t << dl);
            let (yv, mj, bj, xv) = if j < d { (y[t * d + j], m[j] as i64, bias[j] as i64, xs[t * d + j]) } else { (0, 0, 0, 0) };
            let delta = w.round(dd, resid::U, at, yv as i128 * mj as i128, sn) + bj;
            let (o, fl) = clamp(xv + delta, rm);
            w.cells(dd, resid::E0, at, (o + rm) as i128, &b::RES_W);
            w.cells(dd, resid::D0, at, (rm - o) as i128, &b::RES_W);
            w.set(dd, resid::F, at, fl);
            if j < d {
                out[t * d + j] = o;
            }
        }
    }
    out
}

/// The witness of block `l` of `model` on its input `input` (2^`log_t` positions of `n_embd` values), with
/// the table of exceptions and the counts of uses of every table.
pub fn prepare(model: &Model, l: usize, input: &[i32], log_t: u32) -> Prepared {
    let cfg = &model.w.cfg;
    let dims0 = dims_of(cfg, log_t, 0);
    let blk0 = b::block(dims0);
    let wd = weights(&blk0, model, l);
    let mut data = Data {
        segs: blk0.circuit.segs.iter().map(|s| vec![Gl::ZERO; 1usize << s.log]).collect(),
        y: vec![Vec::new(); blk0.circuit.products.len()],
    };
    let (r1, r2, acts) = fill(&blk0, model, l, input, &mut data);

    // The uses of each table's rows and the exceptions, from every domain but the exceptions'.
    let tables = Tables { gelu: wd.segs[blk0.circuit.sides.gelu].clone(), exp: wd.segs[blk0.circuit.sides.exp].clone() };
    let mut counts = Counts::new(tables.gelu.len(), tables.exp.len());
    for d in 0..dom::EXC {
        collect(&blk0.circuit, d, &data, &wd, &tables, &mut counts);
    }
    assert!(counts.problems.is_empty(), "witness: {:?}", counts.problems);
    let exceptions = distinct(&counts.exc);
    let log_e = ceil_log2(exceptions);
    let blk = b::block(Dims { log_e, ..dims0 });
    let (cells, ccount) = exception_table(&counts.exc, log_e);
    for (k, col) in cells.into_iter().enumerate() {
        data.segs[blk.s.cols[dom::EXC][k]] = col;
    }
    data.segs[blk.s.counts[Table::Exc as usize]] = ccount;
    collect(&blk.circuit, dom::EXC, &data, &wd, &tables, &mut counts);
    assert!(counts.problems.is_empty(), "witness: {:?}", counts.problems);
    let as_gl = |v: &[u64]| v.iter().map(|&c| Gl(c)).collect::<Vec<Gl>>();
    data.segs[blk.s.counts[Table::Range as usize]] = as_gl(&counts.range);
    data.segs[blk.s.counts[Table::Gelu as usize]] = as_gl(&counts.gelu);
    data.segs[blk.s.counts[Table::Small as usize]] = as_gl(&counts.small);
    data.segs[blk.s.counts[Table::Exp as usize]] = as_gl(&counts.exp);
    let used = |v: &[u64]| v.iter().filter(|&&c| c > 0).count();
    let used_rows = [used(&counts.range), used(&counts.gelu), exceptions, used(&counts.small), used(&counts.exp)];
    let r1 = r1.iter().map(|&v| v as i32).collect();
    let r2 = r2.iter().map(|&v| v as i32).collect();
    Prepared { block: blk, data, wd, r1, r2, acts, exceptions, used_rows }
}

/// The counts of uses of the rows of the table of ranges, `GELU`, the small table and `EXP` made again
/// from the committed values, as an honest prover derives them; the table of exceptions and its counts are
/// left as they are. For the tamper cases, which change a committed value and leave the rest as an honest
/// prover would. Returns what does not hold (`Counts::problems`).
pub fn recount(blk: &Block, data: &mut Data, wd: &WData) -> Vec<String> {
    let circ = &blk.circuit;
    let tables = Tables { gelu: wd.segs[circ.sides.gelu].clone(), exp: wd.segs[circ.sides.exp].clone() };
    let mut counts = Counts::new(tables.gelu.len(), tables.exp.len());
    for d in 0..dom::COUNT {
        collect(circ, d, data, wd, &tables, &mut counts);
    }
    let as_gl = |v: &[u64]| v.iter().map(|&c| Gl(c)).collect::<Vec<Gl>>();
    data.segs[blk.s.counts[Table::Range as usize]] = as_gl(&counts.range);
    data.segs[blk.s.counts[Table::Gelu as usize]] = as_gl(&counts.gelu);
    data.segs[blk.s.counts[Table::Small as usize]] = as_gl(&counts.small);
    data.segs[blk.s.counts[Table::Exp as usize]] = as_gl(&counts.exp);
    counts.problems
}

/// Every column but the exceptions' and the counts, and every product's output. Returns the block's
/// two outputs and the products' activations.
fn fill(blk: &Block, model: &Model, l: usize, input: &[i32], data: &mut Data) -> (Vec<i64>, Vec<i64>, Acts) {
    let dims = blk.dims;
    let layer = &model.w.layers[l];
    let eps = model.w.cfg.ln_eps;
    let (lt, dl, fl, hl, dhl) = (dims.log_t, dims.d_log(), dims.f_log(), dims.h_log(), dims.dh_log);
    let (tn, d, f, heads, dh) = (1usize << lt, dims.d, dims.f, dims.heads, 1usize << dhl);
    let (dp, fp, hp) = (1usize << dl, 1usize << fl, 1usize << hl);
    assert_eq!(input.len(), tn * d, "the block's input is 2^log_t rows of n_embd");
    let (bits_d, bits_f) = (dims.bits_d(), dims.bits_f());
    let qkm = dims.qk_max() as i64;
    let rm = spec::RES_MAX;
    let mut ys: Vec<Vec<Gl>> = vec![Vec::new(); blk.circuit.products.len()];
    let mut acts = Acts::default();
    let mut w = Cols { segs: &mut data.segs, cols: &blk.s.cols };

    // 0. The block's input.
    let xs: Vec<i64> = input.iter().map(|&v| v as i64).collect();
    for t in 0..tn {
        for j in 0..dp {
            let at = j + (t << dl);
            let xv = if j < d { xs[t * d + j] } else { 0 };
            w.cells(dom::X, x::E0, at, (xv + rm) as i128, &b::RES_W);
            w.cells(dom::X, x::D0, at, (rm - xv) as i128, &b::RES_W);
        }
    }

    // 1, 2. LayerNorm 1 and Quantise.
    let (a1, s1) = layer_norm(&mut w, dom::LN1R, dom::LN1, &dims, &xs, &layer.ln1_g, &layer.ln1_b, eps, layer.attn_k);
    acts.attn = a1.iter().map(|&v| v as i32).collect();

    // 3, 4, 5. Product 1: the queries, keys and values, requantised, biased and clamped.
    let y = linear(layer.attn_w, 3 * d, d, &a1);
    let mut qkv_vals: Vec<Vec<i64>> = Vec::with_capacity(3);
    for (which, dd) in [dom::Q, dom::K, dom::V].into_iter().enumerate() {
        let bound = if which == 2 { spec::V_MAX } else { qkm };
        let (m, bias) = (&layer.attn_m[which * d..(which + 1) * d], &layer.attn_b[which * d..(which + 1) * d]);
        let mut yv_all = vec![0i64; tn * d];
        let mut vals = vec![0i64; tn << dl];
        for t in 0..tn {
            let sn = layer.attn_k - s1[t];
            for j in 0..dp {
                let at = j + (t << dl);
                let (yv, mj, bj) = if j < d { (y[t * 3 * d + which * d + j], m[j] as i64, bias[j] as i64) } else { (0, 0, 0) };
                if j < d {
                    yv_all[t * d + j] = yv;
                }
                let r = w.round(dd, qkv::U, at, yv as i128 * mj as i128, sn) + bj;
                let (o, fl) = clamp(r, bound);
                w.set(dd, qkv::CELL, at, o + bound);
                w.set(dd, qkv::F, at, fl);
                vals[at] = o;
            }
        }
        ys[prod::Q + which] = y_seg(&yv_all, d, dl, tn);
        qkv_vals.push(vals);
    }
    let (qv, kv, vv) = (&qkv_vals[0], &qkv_vals[1], &qkv_vals[2]);

    // 6. The heads' shifts.
    for h in 0..hp {
        let k = if h < heads { layer.score_k[h] } else { 0 };
        w.setu(dom::HEADS, head::S, h, k as u64);
        w.row(dom::HEADS, head::G, h, k);
    }

    // 7, 8. Product 2, the scores, and the attention weights of each row (`SPEC-0003`, 4.6), under the
    // causal mask: the pairs j > r have no relation, and their columns are zero.
    let sl = 2 * lt + hl;
    let mut sy = vec![Gl::ZERO; 1usize << sl];
    sy.par_chunks_mut(tn).enumerate().for_each(|(rh, out)| {
        let (r, h) = (rh % tn, rh / tn);
        let q = &qv[(r << dl) + h * dh..(r << dl) + (h + 1) * dh];
        for (j, dst) in out.iter_mut().enumerate() {
            let k = &kv[(j << dl) + h * dh..(j << dl) + (h + 1) * dh];
            *dst = Gl::from_i64(q.iter().zip(k).map(|(a, b)| a * b).sum());
        }
    });
    let n_exp = dims.n_exp as i64;
    let exp = &model.w.exp;
    // p[h][(r, j)] for j <= r: the attention weights.
    let mut pw: Vec<Vec<i64>> = vec![vec![0i64; tn * tn]; hp];
    for h in 0..hp {
        let (mh, kh) = if h < heads { (layer.score_m[h] as i64, layer.score_k[h]) } else { (0, 0) };
        let mut packed = Vec::with_capacity(tn * (tn + 1) / 2);
        for r in 0..tn {
            let rh = r + tn * h;
            let mut z = vec![0i64; r + 1];
            for (j, zj) in z.iter_mut().enumerate() {
                let at = j + tn * r + tn * tn * h;
                let s = sy[at].to_i64();
                *zj = w.round(dom::SCORES, scores::U, at, s as i128 * mh as i128, kh);
            }
            let zmax = *z.iter().max().expect("a row has a position");
            w.segs[blk.s.zmax][rh] = Gl::from_i64(zmax);
            let mark = z.iter().position(|&v| v == zmax).expect("the largest is in the row");
            let mut es = vec![0i64; r + 1];
            for (j, e) in es.iter_mut().enumerate() {
                let at = j + tn * r + tn * tn * h;
                let dist = zmax - z[j];
                let o = (dist >= n_exp) as i64;
                w.set(dom::SCORES, scores::O, at, o);
                w.cells(dom::SCORES, scores::DC, at, (dist - o * n_exp) as i128, &scores::DC_W);
                *e = if o == 1 { 0 } else { exp[dist as usize] as i64 };
                w.set(dom::SCORES, scores::E, at, *e);
                w.set(dom::SCORES, scores::MARK, at, (j == mark) as i64);
            }
            let total: i64 = es.iter().sum();
            let inv = (1i64 << 62) / total;
            for (j, &e) in es.iter().enumerate() {
                let at = j + tn * r + tn * tn * h;
                let p = (e as i128 * inv as i128) >> (62 - spec::P_BITS);
                w.setu(dom::SCORES, scores::P0, at, (p & 0xFFFF) as u64);
                w.setu(dom::SCORES, scores::P1, at, (p >> 16) as u64);
                w.cells(dom::SCORES, scores::REM, at, e as i128 * inv as i128 - (p << (62 - spec::P_BITS)), &scores::REM_W);
                pw[h][r * tn + j] = p as i64;
                packed.push(p as i32);
            }
            w.set(dom::SROW, srow::INV, rh, inv);
            w.cells(dom::SROW, srow::IC, rh, inv as i128 - 1, &srow::IC_W);
            let i1 = (inv - 1) >> 16;
            w.cells(dom::SROW, srow::P1, rh, i1 as i128 * total as i128, &srow::P1_W);
            let rr = (1i128 << 62) - inv as i128 * total as i128;
            w.cells(dom::SROW, srow::R4, rh, rr, &srow::R4_W);
            w.cells(dom::SROW, srow::R4B, rh, total as i128 - 1 - rr, &srow::R4_W);
        }
        if h < heads {
            acts.p.push(packed);
        }
    }
    ys[prod::SCORES] = sy;

    // 9, 10. Product 3, the attention's output, and Quantise.
    let mut o = vec![0i64; tn << dl];
    o.par_chunks_mut(1 << dl).enumerate().for_each(|(r, out)| {
        for h in 0..hp {
            for c in 0..dh {
                let mut acc = 0i64;
                for j in 0..=r {
                    acc += pw[h][r * tn + j] * vv[(j << dl) + h * dh + c];
                }
                out[h * dh + c] = acc;
            }
        }
    });
    ys[prod::MIX] = o.iter().map(|&v| Gl::from_i64(v)).collect();
    let qm = QCols { uq: mix::UQ, cell: mix::CELL, f: mix::F, mark: mix::MARK, mv: mix::MV };
    let mut a_mix = Vec::with_capacity(tn * d);
    let mut s_mix = Vec::with_capacity(tn);
    for t in 0..tn {
        let (a, s) = quantise(&mut w, dom::MIXR, dom::MIX, qm, t, dl, &o[t << dl..(t + 1) << dl], d, bits_d, layer.proj_k);
        a_mix.extend(a);
        s_mix.push(s);
    }
    acts.proj = a_mix.iter().map(|&v| v as i32).collect();

    // 11. Product 4 and the first addition to the residual.
    let y = linear(layer.proj_w, d, d, &a_mix);
    ys[prod::PROJ] = y_seg(&y, d, dl, tn);
    let x1 = residual(&mut w, dom::R1, &dims, &xs, &y, &layer.proj_m, &layer.proj_b, layer.proj_k, &s_mix);

    // 12, 13. LayerNorm 2 and Quantise.
    let (a2, s2) = layer_norm(&mut w, dom::LN2R, dom::LN2, &dims, &x1, &layer.ln2_g, &layer.ln2_b, eps, layer.fc_k);
    acts.fc = a2.iter().map(|&v| v as i32).collect();

    // 14, 15. Product 5, GELU and Quantise.
    let y = linear(layer.fc_w, f, d, &a2);
    ys[prod::FC] = y_seg(&y, f, fl, tn);
    let half_gelu = dims.half_gelu() as i64;
    let gelu = &model.w.gelu;
    let qf = QCols { uq: mlp::UQ, cell: mlp::CELL, f: mlp::F, mark: mlp::MARK, mv: mlp::MV };
    let mut a3 = Vec::with_capacity(tn * f);
    let mut s3 = Vec::with_capacity(tn);
    for t in 0..tn {
        let sn = layer.fc_k - s2[t];
        let mut vals = vec![0i64; fp];
        for (i, val) in vals.iter_mut().enumerate() {
            let at = i + (t << fl);
            let (yv, mi, bi) = if i < f { (y[t * f + i], layer.fc_m[i] as i64, layer.fc_b[i] as i64) } else { (0, 0, 0) };
            let r = w.round(dom::MLP, mlp::U, at, yv as i128 * mi as i128, sn) + bi;
            let (g, gf) = clamp(r, spec::GELU_IN_MAX);
            w.cells(dom::MLP, mlp::GC, at, (g + spec::GELU_IN_MAX) as i128, &[16, 10]);
            w.cells(dom::MLP, mlp::GC + 2, at, (spec::GELU_IN_MAX - g) as i128, &[16, 10]);
            w.set(dom::MLP, mlp::GF, at, gf);
            let br = if g < -half_gelu { -1 } else if g >= half_gelu { 1 } else { 0 };
            w.set(dom::MLP, mlp::BR, at, br);
            let gv = if br == 0 { gelu[(g + half_gelu) as usize] as i64 } else { 0 };
            w.set(dom::MLP, mlp::GV, at, gv);
            let hidden = prim::gelu(g, gelu);
            debug_assert_eq!(hidden, if br == 0 { gv } else if br == 1 { 64 * g } else { 0 });
            if i < f {
                *val = hidden;
            }
        }
        let (a, s) = quantise(&mut w, dom::MLPR, dom::MLP, qf, t, fl, &vals, f, bits_f, layer.mproj_k);
        a3.extend(a);
        s3.push(s);
    }
    acts.mproj = a3.iter().map(|&v| v as i32).collect();

    // 16. Product 6 and the second addition to the residual.
    let y = linear(layer.mproj_w, d, f, &a3);
    ys[prod::MPROJ] = y_seg(&y, d, dl, tn);
    let x2 = residual(&mut w, dom::R2, &dims, &x1, &y, &layer.mproj_m, &layer.mproj_b, layer.mproj_k, &s3);

    data.y = ys;
    (x1, x2, acts)
}

/// The proof of a prepared block against `R` committed in `rc`, `r` written into the transcript.
pub fn prove_block<P: tensor_verify::sponge::Perm16 + Default + Sync>(
    p: &Prepared,
    r: &tensor_verify::sponge::Digest,
    rc: &crate::prover::RCom,
    params: &crate::prover::Params,
) -> crate::prover::Proof {
    let dims = p.block.dims;
    crate::prover::prove::<b::Kind, P>(&p.block.circuit, b::ID, &dims.params(), dims.log_t, dims.log_e, &p.data, &p.wd, r, rc, params)
}
