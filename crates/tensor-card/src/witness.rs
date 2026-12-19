//! GPT-2's witness made by a table's functions, a part at a time (milestone M36): [`Blocks::embedding`] takes the
//! tokens, [`Blocks::block`] a block's input, the residual stream before it, and [`Blocks::head`] the stream after the
//! last block. Each gives its part's cells, the segments of the statement with the values crates/tensor/model-prove's
//! writer gives them, and its products' outputs, all in the table's memory, and the residual stream for the next. One
//! part needs nothing of another but that stream, so a proof that holds one block at a time can call them as it goes.
//!
//! The order of a block's operations is that of `tensor_model_prove::witness`'s `block`, each operation a function of
//! the table (`include/card/witness.cuh`). What the CPU's witness asserts is an error here. tests/witness.rs holds
//! every segment and every output to the CPU's. No security claim.
use core::ffi::c_void;

use intgpt2_model::consts as spec;
use intgpt2_model::Model as IntModel;
use tensor_full::block::{head, ln, mix, mlp, prod};
use tensor_model::circuit::Circuit;
use tensor_model::gpt2::{bd, Model};
use tensor_model::kinds::Kind;

use tensor_model_prove::widths::{misfit, Classes};
use tensor_verify::field::Gl;

use crate::engine::{boxes_of, Buf, Col};
use crate::{CRun, CWBox, CWCol, CWit, CWriter, Table, WitFn};

/// The columns that a part writes, each box of them a vector of words of 8 bytes, zero at first, in the table's memory.
pub(crate) struct Sheet {
    t: &'static Table,
    boxes: Buf,
    cols: Buf,
    segs: Buf,
    bad: Buf,
    /// Each segment, its vector and its entries.
    own: Vec<(usize, Buf, usize)>,
}

impl Sheet {
    /// The sheet of the columns of `groups`, and the first column of each group in it.
    pub(crate) fn new(t: &'static Table, circ: &Circuit<Kind>, groups: &[&[usize]]) -> (Sheet, Vec<u32>) {
        let (mut shapes, mut cols, mut own, mut firsts): (Vec<CWBox>, Vec<CWCol>, Vec<(usize, Buf, usize)>, Vec<u32>) = Default::default();
        let mut known: Vec<(Vec<CWBox>, u32)> = Vec::new();
        for group in groups {
            firsts.push(cols.len() as u32);
            for &c in *group {
                let col = &circ.ccols[c];
                let shape: Vec<CWBox> = boxes_of(col)
                    .expect("a box whose runs the table's functions hold")
                    .iter()
                    .map(|b| {
                        assert!(b.n_runs as usize <= 4, "a box of at most 4 runs");
                        let mut runs = [CRun::default(); 4];
                        runs.copy_from_slice(&b.runs[..4]);
                        CWBox { mask: b.mask, val: b.val, n_runs: b.n_runs, pad: 0, runs }
                    })
                    .collect();
                let first = match known.iter().find(|k| k.0 == shape) {
                    Some(k) => k.1,
                    None => {
                        let at = shapes.len() as u32;
                        shapes.extend(&shape);
                        known.push((shape.clone(), at));
                        at
                    }
                };
                cols.push(CWCol { boxes: first, n_boxes: shape.len() as u32, seg: own.len() as u32, pad: 0 });
                for b in &col.boxes {
                    let len = 1usize << circ.segs[b.seg].log;
                    let mut v = Buf::new(t, len);
                    // SAFETY: the vector holds `len` words.
                    unsafe { (t.zero)(v.wm(), len as u64) };
                    own.push((b.seg, v, len));
                }
            }
        }
        let at: Vec<u64> = own.iter().map(|o| o.1.w() as u64).collect();
        (Sheet { t, boxes: Buf::of_slice(t, &shapes), cols: Buf::of_slice(t, &cols), segs: Buf::of(t, &at), bad: Buf::of(t, &[0]), own }, firsts)
    }

    /// An operation on the sheet's columns, every other field zero or null.
    pub(crate) fn op(&mut self) -> CWit {
        // SAFETY: integers and raw pointers, for which zero bytes are zero and null.
        let mut a: CWit = unsafe { core::mem::zeroed() };
        a.w = CWriter {
            boxes: self.boxes.w() as *const CWBox,
            cols: self.cols.w() as *const CWCol,
            segs: self.segs.w() as *const *mut u64,
            bad: self.bad.wm(),
        };
        a
    }

    /// The segments, narrow where every value is a 32-bit integer, or at their classes by form `form` (milestone
    /// M38); an error if an operation found a value that the cells do not hold, or a value is outside its class.
    pub(crate) fn end(self, what: &str, form: Option<&Classes>) -> Result<Vec<(usize, Col)>, String> {
        if self.bad.get(0, 1)[0] != 0 {
            return Err(format!("{what}: a value that its cells do not hold"));
        }
        let t = self.t;
        self.own
            .into_iter()
            .map(|(s, v, len)| match form {
                None => Ok((s, Col::narrowed(t, v, len))),
                Some(c) => Col::packed(t, v, len, c.segs[s]).map(|col| (s, col)).map_err(|(wide, bad)| {
                    let vals: Vec<Gl> = wide.get(0, len).into_iter().map(Gl).collect();
                    let (i, x) = misfit(c.segs[s], &vals).expect("a value outside the class");
                    format!("{what}: {}: the value {x:#x} at {i} is outside the class {:?}, and so are {} more", c.name(s), c.segs[s], bad - 1)
                }),
            })
            .collect()
    }
}

/// What a part of the witness gives: the segments of its cells and its products' outputs, by their index in the
/// statement, in the table's memory.
pub struct Part {
    pub cells: Vec<(usize, Col)>,
    pub ys: Vec<(usize, Col)>,
}

/// A block's weights in the table's memory, and its four shifts (attention's, the projection's, the MLP's two):
/// kept to make the block again where a proof holds fewer blocks than the model has (milestone M38).
pub struct LayerBufs {
    norm: [[Buf; 2]; 2],
    attn_w: [Buf; 3],
    attn_m: [Buf; 3],
    attn_b: [Buf; 3],
    score_m: Buf,
    score_k: Buf,
    /// Products 4, 5 and 6: the matrix, the multipliers, the biases.
    proj: [Buf; 3],
    fc: [Buf; 3],
    mproj: [Buf; 3],
    ks: [u32; 4],
}

/// The parts of the witness of one request of GPT-2.
pub struct Blocks<'a> {
    t: &'static Table,
    tm: &'a Model,
    /// The model's weights; none in a maker of blocks again ([`Blocks::again`]), which reads a block's from its
    /// [`LayerBufs`].
    im: Option<&'a IntModel<'a>>,
    /// LayerNorm's epsilon, of the model's configuration.
    eps: i64,
    exp: Buf,
    gelu: Buf,
    head_w: Buf,
    /// The classes the parts' cells are held at, by form (milestone M38); by value if none.
    form: Option<&'a Classes>,
}

/// Runs an operation.
pub(crate) fn run(f: WitFn, a: &CWit) {
    // SAFETY: each caller gives the vectors that include/card/witness.cuh names for the operation, of the sizes the
    // operation's fields say, in the memory of the table that `f` is of.
    unsafe { f(a) }
}

pub(crate) fn i32s(b: &Buf) -> *const i32 {
    b.w() as *const i32
}

pub(crate) fn i32m(b: &mut Buf) -> *mut i32 {
    b.wm() as *mut i32
}

impl<'a> Blocks<'a> {
    pub fn new(t: &'static Table, tm: &'a Model, im: &'a IntModel<'a>) -> Blocks<'a> {
        let w = &im.w;
        Blocks { t, tm, im: Some(im), eps: w.cfg.ln_eps, exp: Buf::of_slice(t, &w.exp), gelu: Buf::of_slice(t, &w.gelu), head_w: Buf::of_slice(t, w.head_w), form: None }
    }

    /// A maker of blocks again (milestone M38): the statement, LayerNorm's epsilon, the tables of exp and GELU, and
    /// no weights but those of each block's [`LayerBufs`], given to [`Blocks::block_with`]. It makes no embedding and
    /// no head.
    pub fn again(t: &'static Table, tm: &'a Model, eps: i64, exp: &[i32], gelu: &[i32]) -> Blocks<'a> {
        Blocks { t, tm, im: None, eps, exp: Buf::of_slice(t, exp), gelu: Buf::of_slice(t, gelu), head_w: Buf::new(t, 1), form: None }
    }

    fn model(&self) -> &'a IntModel<'a> {
        self.im.expect("the model's weights: a maker of blocks again makes no embedding and no head")
    }

    /// The parts' cells held at their classes `c` by form (milestone M38, `tensor_model_prove::widths`), each value
    /// checked as it is packed: one outside its class is an error that names its segment, kind and column.
    pub fn by_form(mut self, c: &'a Classes) -> Blocks<'a> {
        self.form = Some(c);
        self
    }

    /// How many parts there are: the embedding, the blocks, the head.
    pub fn parts(&self) -> usize {
        self.tm.sizes.n_layer + 2
    }

    /// A vector of `n` words of 4 bytes.
    fn words4(&self, n: usize) -> Buf {
        Buf::new(self.t, n.div_ceil(2))
    }

    /// A product's output made as words of 4 bytes.
    fn y(&self, p: usize, buf: Buf) -> (usize, Col) {
        (p, Col::of_words4(buf))
    }

    /// The embedding of `tokens`: its part and the residual stream after it, rows of `d` padded to 2^d_log.
    pub fn embedding(&self, tokens: &[u32]) -> Result<(Part, Buf), String> {
        let (t, tm, w) = (self.t, self.tm, &self.model().w);
        let (d, dl, tn) = (tm.sizes.d, tm.sizes.d_log(), tokens.len());
        assert!(tn == tm.dims.t() && tokens.iter().all(|&k| (k as usize) < tm.sizes.vocab), "the request's tokens");
        let (mut sheet, first) = Sheet::new(t, &tm.circuit, &[&tm.cols[tm.at.emb_row], &tm.cols[tm.at.embed]]);
        let (toks, ks) = (Buf::of_slice(t, tokens), Buf::of_slice(t, &[w.emb_k]));
        let (emb_m, emb_c, wpe) = (Buf::of_slice(t, &w.emb_m), Buf::of_slice(t, &w.emb_c), Buf::of_slice(t, &w.wpe[..tn * d]));
        run(t.w_shifts, &CWit { row: first[0], tn: 1, ks: ks.w() as *const u32, ..sheet.op() });
        let (mut y1, mut y2, mut x) = (self.words4(tn << dl), self.words4(tn << dl), self.words4(tn << dl));
        run(
            t.w_embed,
            &CWit {
                el: first[1],
                n: d as u32,
                n_log: dl,
                tn: tn as u64,
                k: w.emb_k,
                ks: toks.w() as *const u32,
                mat: self.head_w.w() as *const i8,
                c: i32s(&emb_m),
                m: i32s(&emb_c),
                b: i32s(&wpe),
                yout: i32m(&mut y1),
                yout2: i32m(&mut y2),
                out: i32m(&mut x),
                ..sheet.op()
            },
        );
        let cells = sheet.end("the embedding", self.form)?;
        Ok((Part { cells, ys: vec![self.y(tm.at.y1, y1), self.y(tm.at.y2, y2)] }, x))
    }

    /// Block `l`'s weights, from the model's, in the table's memory.
    pub fn layer(&self, l: usize) -> LayerBufs {
        let t = self.t;
        let (y, d) = (&self.model().w.layers[l], self.tm.sizes.d);
        let v = |v: &[i32]| Buf::of_slice(t, v);
        let m = |v: &[u8]| Buf::of_slice(t, v);
        LayerBufs {
            norm: [[v(&y.ln1_g), v(&y.ln1_b)], [v(&y.ln2_g), v(&y.ln2_b)]],
            attn_w: core::array::from_fn(|k| m(&y.attn_w[k * d * d..(k + 1) * d * d])),
            attn_m: core::array::from_fn(|k| v(&y.attn_m[k * d..(k + 1) * d])),
            attn_b: core::array::from_fn(|k| v(&y.attn_b[k * d..(k + 1) * d])),
            score_m: v(&y.score_m),
            score_k: Buf::of_slice(t, &y.score_k),
            proj: [m(y.proj_w), v(&y.proj_m), v(&y.proj_b)],
            fc: [m(y.fc_w), v(&y.fc_m), v(&y.fc_b)],
            mproj: [m(y.mproj_w), v(&y.mproj_m), v(&y.mproj_b)],
            ks: [y.attn_k, y.proj_k, y.fc_k, y.mproj_k],
        }
    }

    /// LayerNorm with the gain and bias `g`, then Quantise for a product of shift `k`, of `tn` rows of `d` at `x`: the
    /// activations and the rows' shifts.
    #[allow(clippy::too_many_arguments)]
    fn norm(&self, sheet: &mut Sheet, row: u32, el: u32, x: *const i32, tn: usize, g: &[Buf; 2], k: u32) -> (Buf, Buf) {
        let t = self.t;
        let (d, dl) = (self.tm.sizes.d, self.tm.sizes.d_log());
        let (mut vals, mut tmp) = (Buf::new(t, tn << dl), Buf::new(t, 3 * tn));
        let a = CWit {
            row,
            el,
            n: d as u32,
            n_log: dl,
            tn: tn as u64,
            eps: self.eps,
            x,
            m: i32s(&g[0]),
            b: i32s(&g[1]),
            wide: vals.wm() as *mut i64,
            tmp: tmp.wm(),
            ..sheet.op()
        };
        run(t.w_norm, &a);
        let bits = self.tm.sizes.block(0, 0).bits_d();
        self.quantise(sheet, row, el, [ln::UQ, ln::CELL, ln::F, ln::MARK, ln::MV], &vals, d, dl, tn, bits, k)
    }

    /// Quantise of `tn` rows of `n` values, its element columns at `q` of the domain at `el`.
    #[allow(clippy::too_many_arguments)]
    fn quantise(&self, sheet: &mut Sheet, row: u32, el: u32, q: [usize; 5], vals: &Buf, n: usize, nl: u32, tn: usize, bits: u32, k: u32) -> (Buf, Buf) {
        let t = self.t;
        let (mut acts, mut shifts, mut tmp) = (self.words4(tn << nl), self.words4(tn), Buf::new(t, tn));
        let a = CWit {
            row,
            q: q.map(|c| el + c as u32),
            n: n as u32,
            n_log: nl,
            tn: tn as u64,
            bits,
            k,
            vals: vals.w() as *const i64,
            out: i32m(&mut acts),
            sout: shifts.wm() as *mut u32,
            tmp: tmp.wm(),
            ..sheet.op()
        };
        run(t.w_quantise, &a);
        (acts, shifts)
    }

    /// The product of the matrix `mat`, `rows` outputs and `n` inputs, with the `tn` rows of `a`.
    #[allow(clippy::too_many_arguments)]
    fn linear(&self, sheet: &mut Sheet, mat: &Buf, rows: usize, rows_log: u32, n: usize, n_log: u32, a: &Buf, tn: usize) -> Buf {
        let mut y = self.words4(tn << rows_log);
        let op = CWit {
            rows: rows as u32,
            rows_log,
            n: n as u32,
            n_log,
            tn: tn as u64,
            mat: mat.w() as *const i8,
            a: i32s(a),
            yout: i32m(&mut y),
            ..sheet.op()
        };
        run(self.t.w_linear, &op);
        y
    }

    /// The addition of the product `y`, requantised, to the residual stream `x`.
    #[allow(clippy::too_many_arguments)]
    fn residual(&self, sheet: &mut Sheet, el: u32, x: &Buf, y: &Buf, w: &[Buf; 3], k: u32, s: &Buf, tn: usize) -> Buf {
        let (d, dl) = (self.tm.sizes.d, self.tm.sizes.d_log());
        let mut out = self.words4(tn << dl);
        let op = CWit {
            el,
            n: d as u32,
            n_log: dl,
            tn: tn as u64,
            k,
            x: i32s(x),
            y: i32s(y),
            m: i32s(&w[1]),
            b: i32s(&w[2]),
            s: s.w() as *const u32,
            out: i32m(&mut out),
            ..sheet.op()
        };
        run(self.t.w_residual, &op);
        out
    }

    /// Block `l` on the residual stream `x` before it: its part and the stream after it.
    pub fn block(&self, l: usize, x: &Buf) -> Result<(Part, Buf), String> {
        let w = self.layer(l);
        self.block_with(l, &w, x)
    }

    /// Block `l` with its weights `w` ([`Blocks::layer`]), on the residual stream `x` before it: the same part, cell
    /// for cell, each time it is made (milestone M38), and the stream after it.
    pub fn block_with(&self, l: usize, w: &LayerBufs, x: &Buf) -> Result<(Part, Buf), String> {
        let (t, tm) = (self.t, self.tm);
        let (s, pr) = (&tm.sizes, &tm.at.bprod[l]);
        let [attn_k, proj_k, fc_k, mproj_k] = w.ks;
        let (lt, tn) = (tm.dims.log_t, tm.dims.t());
        let dims = s.block(lt, 0);
        let (d, dl, f, fl, heads, hl) = (s.d, s.d_log(), s.f, s.f_log(), s.heads, s.h_log());
        let groups: Vec<&[usize]> = tm.at.blocks[l].iter().map(|&k| &tm.cols[k][..]).chain([&tm.zmax[l..l + 1]]).collect();
        let (mut sheet, first) = Sheet::new(t, &tm.circuit, &groups);
        let at = |k: usize| first[k];
        let mut ys: Vec<(usize, Col)> = Vec::with_capacity(8);
        let rows = CWit { tn: tn as u64, t_log: lt, h_log: hl, dh_log: s.dh_log, heads: heads as u32, n: d as u32, n_log: dl, ..sheet.op() };

        // 1, 2. LayerNorm 1 and Quantise.
        let (a1, s1) = self.norm(&mut sheet, at(bd::LN1R), at(bd::LN1), i32s(x), tn, &w.norm[0], attn_k);

        // 3, 4, 5. Product 1: the queries, keys and values, requantised, biased and clamped.
        let qkv: [Buf; 3] = core::array::from_fn(|k| {
            let yk = self.linear(&mut sheet, &w.attn_w[k], d, dl, d, dl, &a1, tn);
            let mut out = self.words4(tn << dl);
            let op = CWit {
                el: at(bd::Q + k),
                k: attn_k,
                bound: if k == 2 { spec::V_MAX } else { dims.qk_max() as i64 },
                y: i32s(&yk),
                m: i32s(&w.attn_m[k]),
                b: i32s(&w.attn_b[k]),
                s: s1.w() as *const u32,
                out: i32m(&mut out),
                ..rows
            };
            run(t.w_requant, &op);
            ys.push(self.y(pr[prod::Q + k], yk));
            out
        });

        // 6 to 10. The heads' shifts, product 2 (the scores), the attention weights, product 3 and Quantise.
        run(t.w_shifts, &CWit { row: at(bd::HEADS), tn: heads as u64, ks: w.score_k.w() as *const u32, ..sheet.op() });
        let mut sy = self.words4(1usize << (2 * lt + hl));
        run(t.w_scores, &CWit { bound: dims.qk_max() as i64, x: i32s(&qkv[0]), a: i32s(&qkv[1]), yout: i32m(&mut sy), ..rows });
        let (mut pw, mut tmp) = (self.words4(heads * tn * tn), Buf::new(t, 4 * heads * tn));
        let op = CWit {
            el: at(bd::SCORES),
            row: at(bd::SROW),
            zcol: at(bd::COUNT),
            y: i32s(&sy),
            m: i32s(&w.score_m),
            ks: w.score_k.w() as *const u32,
            tab: i32s(&self.exp),
            n_tab: s.n_exp as u32,
            pout: pw.wm() as *mut u32,
            tmp: tmp.wm(),
            ..rows
        };
        run(t.w_weights, &op);
        ys.push(self.y(pr[prod::SCORES], sy));
        let (mut o, mut oy) = (Buf::new(t, tn << dl), self.words4(tn << dl));
        run(t.w_mix, &CWit { pw: pw.w() as *const u32, x: i32s(&qkv[2]), wide: o.wm() as *mut i64, yout: i32m(&mut oy), ..rows });
        drop((pw, qkv));
        ys.push(self.y(pr[prod::MIX], oy));
        let q = [mix::UQ, mix::CELL, mix::F, mix::MARK, mix::MV];
        let (a_mix, s_mix) = self.quantise(&mut sheet, at(bd::MIXR), at(bd::MIX), q, &o, d, dl, tn, dims.bits_d(), proj_k);

        // 11. Product 4 and the first addition to the residual.
        let yp = self.linear(&mut sheet, &w.proj[0], d, dl, d, dl, &a_mix, tn);
        let x1 = self.residual(&mut sheet, at(bd::R1), x, &yp, &w.proj, proj_k, &s_mix, tn);
        ys.push(self.y(pr[prod::PROJ], yp));

        // 12, 13. LayerNorm 2 and Quantise.
        let (a2, s2) = self.norm(&mut sheet, at(bd::LN2R), at(bd::LN2), i32s(&x1), tn, &w.norm[1], fc_k);

        // 14, 15. Product 5, GELU and Quantise.
        let yf = self.linear(&mut sheet, &w.fc[0], f, fl, d, dl, &a2, tn);
        let mut vals = Buf::new(t, tn << fl);
        let op = CWit {
            el: at(bd::MLP),
            n: f as u32,
            n_log: fl,
            k: fc_k,
            y: i32s(&yf),
            m: i32s(&w.fc[1]),
            b: i32s(&w.fc[2]),
            s: s2.w() as *const u32,
            tab: i32s(&self.gelu),
            n_tab: 1 << s.gelu_log,
            wide: vals.wm() as *mut i64,
            ..rows
        };
        run(t.w_gelu, &op);
        ys.push(self.y(pr[prod::FC], yf));
        let q = [mlp::UQ, mlp::CELL, mlp::F, mlp::MARK, mlp::MV];
        let (a3, s3) = self.quantise(&mut sheet, at(bd::MLPR), at(bd::MLP), q, &vals, f, fl, tn, dims.bits_f(), mproj_k);

        // 16. Product 6 and the second addition to the residual.
        let ym = self.linear(&mut sheet, &w.mproj[0], d, dl, f, fl, &a3, tn);
        let x2 = self.residual(&mut sheet, at(bd::R2), &x1, &ym, &w.mproj, mproj_k, &s3, tn);
        ys.push(self.y(pr[prod::MPROJ], ym));
        let cells = sheet.end(&format!("block {l}"), self.form)?;
        Ok((Part { cells, ys }, x2))
    }

    /// The head on the residual stream `x` after the last block, at the positions before each token of `reply`, which
    /// must be the logits' arg-max: its part and the logits, rows of the vocabulary.
    pub fn head(&self, x: &Buf, reply: &[u32]) -> Result<(Part, Vec<i32>), String> {
        let (t, tm, w) = (self.t, self.tm, &self.model().w);
        let s = &tm.sizes;
        let (d, dl, v, vl) = (s.d, s.d_log(), s.vocab, s.v_log());
        let (rn, p) = (tm.dims.r(), tm.dims.p());
        assert_eq!(reply.len(), rn, "the request's reply");
        // Every domain that no other part writes, but the exceptions': the rows, the norm, the logits.
        let groups: [&[usize]; 3] = [&tm.cols[tm.at.hrows], &tm.cols[tm.at.fln], &tm.cols[tm.at.logits]];
        let (mut sheet, first) = Sheet::new(t, &tm.circuit, &groups);
        // SAFETY: rows P - 1 to P - 1 + R of the T = P + R rows of 2^d_log entries.
        let xs = unsafe { i32s(x).add((p - 1) << dl) };
        let (mut ysh, mut ysum) = (self.words4(rn << dl), Buf::new(t, rn));
        run(t.w_shifted, &CWit { n: d as u32, n_log: dl, tn: rn as u64, x: xs, yout: i32m(&mut ysh), words: ysum.wm(), ..sheet.op() });
        let g = [Buf::of_slice(t, &w.lnf_g), Buf::of_slice(t, &w.lnf_b)];
        let (act, shifts) = self.norm(&mut sheet, first[0], first[1], xs, rn, &g, w.head_k);
        let y = self.linear(&mut sheet, &self.head_w, v, vl, d, dl, &act, rn);
        let head_m = Buf::of_slice(t, &w.head_m);
        let (mut lg, mut best, mut top) = (self.words4(rn << vl), self.words4(rn), Buf::new(t, rn << vl));
        let op = CWit {
            el: first[2],
            n: v as u32,
            n_log: vl,
            tn: rn as u64,
            k: w.head_k,
            y: i32s(&y),
            m: i32s(&head_m),
            s: shifts.w() as *const u32,
            out: i32m(&mut lg),
            sout: best.wm() as *mut u32,
            words: top.wm(),
            ..sheet.op()
        };
        run(t.w_logits, &op);
        let want: Vec<u32> = best.get_slice(rn);
        if let Some(k) = (0..rn).find(|&k| want[k] != reply[k]) {
            return Err(format!("reply token {k} is {} where the logits' arg-max is {}", reply[k], want[k]));
        }
        let padded: Vec<i32> = lg.get_slice(rn << vl);
        let logits = padded.chunks_exact(1 << vl).flat_map(|r| &r[..v]).copied().collect();
        let cells = sheet.end("the head", self.form)?;
        let ys = vec![
            (tm.at.ysum, Col::of_words8(ysum)),
            self.y(tm.at.ysh, ysh),
            self.y(tm.at.head, y),
            (tm.at.top, Col::of_words8(top)),
        ];
        Ok((Part { cells, ys }, logits))
    }
}

/// A block's weights in the table's memory, of GPT-2's template or of Llama 3's form (milestone M39), kept to make the
/// block again under the setting N.
pub enum Layer {
    Gpt2(LayerBufs),
    Llama(crate::lwitness::LLayer),
}

/// The maker of a template's parts (milestone M39): GPT-2's ([`Blocks`]) or Llama 3's form's
/// ([`crate::lwitness::LBlocks`]). The engine makes a request's parts with either, one after another
/// (`CardEngine`'s `make_with`), and a block again with the same maker's `block_with`.
pub trait Maker {
    /// How many parts there are: the embedding, the blocks, the head.
    fn parts(&self) -> usize;
    /// The embedding of `tokens`: its part and the residual stream after it.
    fn embedding(&self, tokens: &[u32]) -> Result<(Part, Buf), String>;
    /// Block `l`'s weights in the table's memory.
    fn layer(&self, l: usize) -> Layer;
    /// Block `l` with its weights `w`, on the residual stream `x` before it: its part, the same cell for cell each time
    /// it is made, and the stream after it.
    fn block_with(&self, l: usize, w: &Layer, x: &Buf) -> Result<(Part, Buf), String>;
    /// The head on the stream `x` after the last block, at the positions before each token of `reply`: its part and
    /// the logits.
    fn head(&self, x: &Buf, reply: &[u32]) -> Result<(Part, Vec<i32>), String>;
}

impl Maker for Blocks<'_> {
    fn parts(&self) -> usize {
        Blocks::parts(self)
    }
    fn embedding(&self, tokens: &[u32]) -> Result<(Part, Buf), String> {
        Blocks::embedding(self, tokens)
    }
    fn layer(&self, l: usize) -> Layer {
        Layer::Gpt2(Blocks::layer(self, l))
    }
    fn block_with(&self, l: usize, w: &Layer, x: &Buf) -> Result<(Part, Buf), String> {
        match w {
            Layer::Gpt2(w) => Blocks::block_with(self, l, w, x),
            Layer::Llama(_) => Err(format!("block {l}: the weights of another template")),
        }
    }
    fn head(&self, x: &Buf, reply: &[u32]) -> Result<(Part, Vec<i32>), String> {
        Blocks::head(self, x, reply)
    }
}

const _: () = assert!(head::S == 0 && head::G == 1, "a row of shifts begins with the shift and its values");
const _: () = assert!(core::mem::size_of::<*const c_void>() == 8, "addresses of 8 bytes");
