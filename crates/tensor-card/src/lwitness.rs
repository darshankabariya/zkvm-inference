//! Llama 3's witness made by a table's functions, a part at a time (milestone M39): the witness of the rotated
//! decoders' template in Llama 3's form (`tensor_model::rotary`, `SPEC-0005`), as [`crate::witness::Blocks`] makes
//! GPT-2's. [`LBlocks::embedding`] takes the tokens, [`LBlocks::block_with`] a block's weights and the residual stream
//! before it, and [`LBlocks::head`] the stream after the last block; each gives its part's cells, the segments with the
//! values crates/tensor/model-prove's writer gives them (its `rotary.rs` and `ops`), and its products' outputs, all in
//! the table's memory, and the residual stream for the next part.
//!
//! The order of a block's operations is that of `tensor_model_prove::rotary`'s `block`, each operation a function of
//! the table (`include/card/lwitness.cuh`, which also takes several of GPT-2's from `include/card/witness.cuh`). The
//! products are int8 products: an operand that is not int8 is cut into pieces of 7 bits, each pair of pieces one
//! product (cuBLAS's int8 product on a card), the pieces' sums added in 64 bits (model/m39_int8.py: every sum within
//! its 32 bits at Llama 3.2 1B's and Llama 3.1 8B's sizes). What the CPU's witness asserts is an error here.
//! tests/witness.rs holds every segment and every output to the CPU's. Gemma 3's form stays the CPU's. No security
//! claim.
use tensor_full::block::{head, mix};
use tensor_model::kinds::{gated, nel, rms};
use tensor_model::rotary::{rd, rp, Model as RModel, NONE};
use tensor_model_prove::rotary::RW;
use tensor_model_prove::widths::Classes;
use tensor_verify::layout::ceil_log2;

use crate::engine::{Buf, Col};
use crate::witness::{i32m, i32s, run, Layer, Maker, Part, Sheet};
use crate::{CWit, CWriter, Table};

/// `x` rounded up to a multiple of 16: the int8 products' sizes (the form the M16 bench measured on both cards).
fn r16(x: usize) -> usize {
    x.div_ceil(16) * 16
}

/// An int8 matrix of `rows` rows of `n` entries in the table's memory, each row padded with zeros to a multiple of 16
/// entries and the rows to a multiple of 16: the operand of the int8 products. Llama 3.2 1B's and Llama 3.1 8B's
/// matrices need no padding, and are the file's bytes as they are.
fn matrix(t: &'static Table, w: &[u8], rows: usize, n: usize) -> Buf {
    assert_eq!(w.len(), rows * n, "a matrix of its sizes");
    if rows % 16 == 0 && n % 16 == 0 {
        return Buf::of_slice(t, w);
    }
    let (rp, np) = (r16(rows), r16(n));
    let mut v = vec![0u8; rp * np];
    for o in 0..rows {
        v[o * np..o * np + n].copy_from_slice(&w[o * n..(o + 1) * n]);
    }
    Buf::of_slice(t, &v)
}

/// `n` words of 4 bytes, zero.
fn zeros(t: &'static Table, n: usize) -> Buf {
    Buf::of_slice(t, &vec![0i32; n])
}

/// A block's weights in the table's memory (milestone M39), kept to make the block again under the setting N.
pub struct LLayer {
    n1: Buf,
    n1_eps: i64,
    attn_w: Buf,
    attn_m: Buf,
    q_shift: Buf,
    k_shift: Buf,
    score_m: Buf,
    score_k: Buf,
    proj_w: Buf,
    proj_m: Buf,
    n2: Buf,
    n2_eps: i64,
    fc_w: Buf,
    gate_m: Buf,
    up_m: Buf,
    mproj_w: Buf,
    mproj_m: Buf,
    /// The shifts of the attention's product, the projection's, the MLP's two.
    ks: [u32; 4],
}

/// The tables a block reads: `EXP`, the activation's (`SILU`), the rotation's rows of the request's positions.
pub struct LTables {
    exp: Buf,
    act: Buf,
    cos: Buf,
    sin: Buf,
    n_exp: usize,
    n_act: usize,
}

impl LTables {
    /// The tables of the weights file read as `rw`, the rotation's for the `tn` positions of a request of `tm`.
    pub fn new(t: &'static Table, tm: &RModel, rw: &RW) -> LTables {
        let n = tm.dims.t() * tm.sizes.half();
        let (cos, sin) = (&rw.rot_cos[0][..n], &rw.rot_sin[0][..n]);
        LTables { exp: Buf::of_slice(t, rw.exp), act: Buf::of_slice(t, rw.act), cos: Buf::of_slice(t, cos), sin: Buf::of_slice(t, sin), n_exp: rw.exp.len(), n_act: rw.act.len() }
    }
}

/// The tables a maker holds: its own, or a maker of blocks again's, lent.
enum Tabs<'a> {
    Own(LTables),
    Lent(&'a LTables),
}

impl core::ops::Deref for Tabs<'_> {
    type Target = LTables;
    fn deref(&self) -> &LTables {
        match self {
            Tabs::Own(t) => t,
            Tabs::Lent(t) => t,
        }
    }
}

/// The parts of the witness of one request of Llama 3's form.
pub struct LBlocks<'a> {
    t: &'static Table,
    tm: &'a RModel,
    /// The weights file's arrays; none in a maker of blocks again ([`LBlocks::again`]), which reads a block's from its
    /// [`LLayer`].
    rw: Option<&'a RW<'a>>,
    tabs: Tabs<'a>,
    /// `HEAD_W` and, where the file does not tie the two, `EMB_W`, as the int8 products take them.
    head_w: Option<Buf>,
    emb_w: Option<Buf>,
    /// The residual's additions have no bias: zeros of a row.
    zeros: Buf,
    /// The classes the parts' cells are held at, by form (milestone M38); by value if none.
    form: Option<&'a Classes>,
}

impl<'a> LBlocks<'a> {
    /// The maker of a request's parts, from the weights file read as `rw`, of the statement `tm` (Llama 3's form).
    pub fn new(t: &'static Table, tm: &'a RModel, rw: &'a RW<'a>) -> LBlocks<'a> {
        let s = &tm.sizes;
        assert!(s.llama(), "Llama 3's form of the rotated template");
        Self::held(tm).expect("sizes the table's functions hold");
        let tabs = Tabs::Own(LTables::new(t, tm, rw));
        let head_w = matrix(t, rw.head_w, s.vocab, s.d);
        let emb_w = (!s.tied()).then(|| matrix(t, rw.emb_w, s.vocab, s.d));
        LBlocks { t, tm, rw: Some(rw), tabs, head_w: Some(head_w), emb_w, zeros: zeros(t, s.d), form: None }
    }

    /// A maker of blocks again (the setting N): the statement and the tables, and no weights but those of each block's
    /// [`LLayer`], given to [`Maker::block_with`]. It makes no embedding and no head.
    pub fn again(t: &'static Table, tm: &'a RModel, tabs: &'a LTables) -> LBlocks<'a> {
        Self::held(tm).expect("sizes the table's functions hold");
        LBlocks { t, tm, rw: None, tabs: Tabs::Lent(tabs), head_w: None, emb_w: None, zeros: zeros(t, tm.sizes.d), form: None }
    }

    /// Whether the table's functions hold the sizes of `tm`: heads and key heads powers of two (each index of a domain
    /// of heads is a head), as Llama 3.2 1B's and Llama 3.1 8B's are. A model they do not hold is the CPU's.
    pub fn held(tm: &RModel) -> Result<(), String> {
        let s = &tm.sizes;
        if s.heads.is_power_of_two() && s.kv_heads.is_power_of_two() && s.heads % s.kv_heads == 0 {
            Ok(())
        } else {
            Err(format!("the table's witness holds heads and key heads that are powers of two, not {} and {}", s.heads, s.kv_heads))
        }
    }

    /// The parts' cells held at their classes `c` by form (milestone M38).
    pub fn by_form(mut self, c: &'a Classes) -> LBlocks<'a> {
        self.form = Some(c);
        self
    }

    fn rw(&self) -> &'a RW<'a> {
        self.rw.expect("the weights file: a maker of blocks again makes no embedding and no head")
    }

    /// A vector of `n` words of 4 bytes.
    fn words4(&self, n: usize) -> Buf {
        Buf::new(self.t, n.div_ceil(2))
    }

    /// A vector of `n` bytes.
    fn bytes(&self, n: usize) -> Buf {
        Buf::new(self.t, n.div_ceil(8))
    }

    /// Block `l`'s weights, from the file's, in the table's memory.
    pub fn llayer(&self, l: usize) -> LLayer {
        let t = self.t;
        let s = &self.tm.sizes;
        let y = &self.rw().layers[l];
        let (d, f, dh) = (s.d, s.f, s.dh);
        let r1 = (s.heads + 2 * s.kv_heads) * dh;
        let v = |v: &[i32]| Buf::of_slice(t, v);
        let u = |v: &[u32]| Buf::of_slice(t, v);
        LLayer {
            n1: v(y.n1.g),
            n1_eps: y.n1.eps,
            attn_w: matrix(t, y.attn_w, r1, d),
            attn_m: v(y.attn_m),
            q_shift: u(y.q_shift),
            k_shift: u(y.k_shift),
            score_m: v(y.score_m),
            score_k: u(y.score_k),
            proj_w: matrix(t, y.proj_w, d, s.d_att()),
            proj_m: v(y.proj_m),
            n2: v(y.pre_mlp.g),
            n2_eps: y.pre_mlp.eps,
            fc_w: matrix(t, y.fc_w, 2 * f, d),
            gate_m: v(&y.fc_m[..f]),
            up_m: v(&y.fc_m[f..2 * f]),
            mproj_w: matrix(t, y.mproj_w, d, f),
            mproj_m: v(y.mproj_m),
            ks: [y.attn_k, y.proj_k, y.fc_k, y.mproj_k],
        }
    }

    /// RMSNorm with the gains `g` and epsilon `eps`, then Quantise for a product of shift `k`, of `tn` rows of `d` at
    /// `x`: the activations and the rows' shifts (rmsnorm.rs, norm).
    #[allow(clippy::too_many_arguments)]
    fn norm(&self, sheet: &mut Sheet, row: u32, el: u32, x: *const i32, tn: usize, g: &Buf, eps: i64, k: u32) -> (Buf, Buf) {
        let t = self.t;
        let s = &self.tm.sizes;
        let (d, dl) = (s.d, s.d_log());
        let (mut vals, mut tmp) = (Buf::new(t, tn << dl), Buf::new(t, 2 * tn));
        let last = rms::q2_w(rms::q2_bits(s.res_max()))[3];
        let a = CWit { row, el, n: d as u32, n_log: dl, tn: tn as u64, eps, last, x, m: i32s(g), wide: vals.wm() as *mut i64, tmp: tmp.wm(), ..sheet.op() };
        run(t.wl_rms, &a);
        self.quantise(sheet, row, el, [nel::UQ, nel::CELL, nel::F, nel::MARK, nel::MV], &vals, d, dl, tn, s.bits_d(), k)
    }

    /// Quantise of `tn` rows of `n` values, its element columns at `q` of the domain at `el` (linear.rs, quantise).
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

    /// The product of the matrix `mat` ([`matrix`], `rows` outputs of `n` inputs) with the `tn` rows of `a` (at t <<
    /// n_log), by two int8 products: its output at `o + (t << rows_log)`, the outputs from `split` on in a second
    /// vector at `o - split + (t << rows_log)` (the gate's and the up's).
    #[allow(clippy::too_many_arguments)]
    fn linear(&self, sheet: &mut Sheet, mat: &Buf, rows: usize, rows_log: u32, split: usize, n: usize, n_log: u32, a: &Buf, tn: usize) -> (Buf, Option<Buf>) {
        let (mp, np, kp) = (r16(tn), r16(rows), r16(n));
        let (mut pa, mut cs) = (self.bytes(2 * mp * kp), self.words4(2 * mp * np));
        let mut y = self.words4(tn << rows_log);
        let mut y2 = (split < rows).then(|| self.words4(tn << rows_log));
        let op = CWit {
            rows: rows as u32,
            rows_log,
            split: split as u32,
            n: n as u32,
            n_log,
            tn: tn as u64,
            mat: mat.w() as *const i8,
            a: i32s(a),
            m_pad: mp as u64,
            n_pad: np as u64,
            k_pad: kp as u64,
            pa: pa.wm() as *mut i8,
            cs: i32m(&mut cs),
            yout: i32m(&mut y),
            yout2: y2.as_mut().map_or(core::ptr::null_mut(), i32m),
            ..sheet.op()
        };
        run(self.t.wl_linear, &op);
        (y, y2)
    }

    /// The queries (`kind` rd::Q), keys (rd::K) or values (rd::V) of product 1's output `y` (rows at t << r1_log),
    /// requantised with the rows' shifts `s1`: the values head after head, the product's output over the domain's
    /// places, and `ATTN_M` there for the queries and keys (linear.rs, r_outputs1, r_qk and r_values).
    #[allow(clippy::too_many_arguments)]
    fn qkv(&self, sheet: &mut Sheet, el: u32, kind: usize, y: &Buf, r1_log: u32, w: &LLayer, s1: &Buf) -> (Buf, Buf, Option<Buf>) {
        let s = &self.tm.sizes;
        let (lt, tn) = (self.tm.dims.log_t, self.tm.dims.t());
        let (n_h, first, nl, layout, bound) = match kind {
            rd::Q => (s.heads, 0, s.h_log(), 0, s.qk_max() as i64),
            rd::K => (s.kv_heads, s.heads, s.g_log(), 0, s.qk_max() as i64),
            _ => (s.kv_heads, s.heads + s.kv_heads, s.g_log(), 1, tensor_full::block::V_MAX as i64),
        };
        let hf = s.hf_log();
        let places = tn << (hf + 1 + nl);
        let (mut out, mut yout) = (self.words4(n_h * tn * s.dh), self.words4(places));
        let mut m = (layout == 0).then(|| Buf::new(self.t, places));
        let op = CWit {
            el,
            k: w.ks[0],
            bound,
            heads: n_h as u32,
            h_log: nl,
            t_log: lt,
            tn: tn as u64,
            dh: s.dh as u32,
            half: s.half() as u32,
            hf_log: hf,
            first: first as u32,
            layout,
            rows_log: r1_log,
            y: i32s(y),
            m: i32s(&w.attn_m),
            s: s1.w() as *const u32,
            out: i32m(&mut out),
            yout: i32m(&mut yout),
            words: m.as_mut().map_or(core::ptr::null_mut(), |b| b.wm()),
            ..sheet.op()
        };
        run(self.t.wl_qkv, &op);
        (out, yout, m)
    }

    /// The heads' shifts `shifts` at the domain `ds`'s rows and the rotation of `o`, the queries (with `keys`, the keys)
    /// head after head, at the domain `dr` (rotation.rs, rotate): the rotated values in the same order.
    fn rotate(&self, sheet: &mut Sheet, ds: u32, dr: u32, keys: bool, o: &Buf, shifts: &Buf) -> Buf {
        let t = self.t;
        let s = &self.tm.sizes;
        let (lt, tn) = (self.tm.dims.log_t, self.tm.dims.t());
        let (n_h, hl) = if keys { (s.kv_heads, s.g_log()) } else { (s.heads, s.h_log()) };
        run(t.w_shifts, &CWit { row: ds, tn: n_h as u64, ks: shifts.w() as *const u32, ..sheet.op() });
        let mut out = self.words4(n_h * tn * s.dh);
        let op = CWit {
            el: dr,
            bound: s.qk_max() as i64,
            heads: n_h as u32,
            h_log: hl,
            t_log: lt,
            tn: tn as u64,
            dh: s.dh as u32,
            half: s.half() as u32,
            hf_log: s.hf_log(),
            x: i32s(o),
            cos: i32s(&self.tabs.cos),
            sin: i32s(&self.tabs.sin),
            ks: shifts.w() as *const u32,
            out: i32m(&mut out),
            ..sheet.op()
        };
        run(t.wl_rotate, &op);
        out
    }

    /// Block `l` with its weights `w`, on the residual stream `x` before it: the same part, cell for cell, each time it
    /// is made, and the stream after it (rotary.rs, block, in Llama 3's form).
    pub fn lblock_with(&self, l: usize, w: &LLayer, x: &Buf) -> Result<(Part, Buf), String> {
        let (t, tm) = (self.t, self.tm);
        let s = &tm.sizes;
        let (dm, pr) = (&tm.at.blocks[l], &tm.at.bprod[l]);
        let [attn_k, proj_k, fc_k, mproj_k] = w.ks;
        let (lt, tn) = (tm.dims.log_t, tm.dims.t());
        let (d, dl, f, fl) = (s.d, s.d_log(), s.f, s.f_log());
        let (heads, kv, dh, half, hf, hl) = (s.heads, s.kv_heads, s.dh, s.half(), s.hf_log(), s.h_log());
        // Each of the block's domains that Llama 3's form has, in the order of `rd`, then its column of the rows' largest
        // scores.
        let slots: Vec<usize> = (0..rd::COUNT).filter(|&k| dm[k] != NONE).collect();
        let groups: Vec<&[usize]> = slots.iter().map(|&k| &tm.cols[dm[k]][..]).chain([&tm.zmax[l..l + 1]]).collect();
        let (mut sheet, first) = Sheet::new(t, &tm.circuit, &groups);
        let at = |k: usize| first[slots.iter().position(|&x| x == k).expect("a domain of Llama 3's form")];
        let zcol = first[slots.len()];
        let mut ys: Vec<(usize, Col)> = Vec::with_capacity(rp::COUNT);
        let y4 = |p: usize, b: Buf| (pr[p], Col::of_words4(b));

        // 1, 2. RMSNorm 1 and Quantise.
        let (a1, s1) = self.norm(&mut sheet, at(rd::N1R), at(rd::N1), i32s(x), tn, &w.n1, w.n1_eps, attn_k);

        // 3, 4. Product 1: the queries and keys requantised, clamped and rotated; the values.
        let r1 = (heads + 2 * kv) * dh;
        let r1l = ceil_log2(r1);
        let (y1, _) = self.linear(&mut sheet, &w.attn_w, r1, r1l, r1, d, dl, &a1, tn);
        drop(a1);
        let (qo, qy, qm) = self.qkv(&mut sheet, at(rd::Q), rd::Q, &y1, r1l, w, &s1);
        let qr = self.rotate(&mut sheet, at(rd::QS), at(rd::QROT), false, &qo, &w.q_shift);
        let (ko, ky, km) = self.qkv(&mut sheet, at(rd::K), rd::K, &y1, r1l, w, &s1);
        let kr = self.rotate(&mut sheet, at(rd::KS), at(rd::KROT), true, &ko, &w.k_shift);
        let (vv, vy, _) = self.qkv(&mut sheet, at(rd::V), rd::V, &y1, r1l, w, &s1);
        drop((y1, qo, ko));
        ys.push(y4(rp::Q, qy));
        ys.push(y4(rp::K, ky));
        ys.push(y4(rp::V, vy));
        ys.push((pr[rp::MQ], Col::of_words8(qm.expect("the queries' multipliers"))));
        ys.push((pr[rp::MK], Col::of_words8(km.expect("the keys' multipliers"))));

        // 5, 6, 7. The heads' shifts, product 2 (the scores), the weights, product 3 and Quantise.
        run(t.w_shifts, &CWit { row: at(rd::HEADS), tn: heads as u64, ks: w.score_k.w() as *const u32, ..sheet.op() });
        let (mt, kd) = (r16(tn), r16(dh));
        let mut sy = self.words4(1usize << (2 * lt + hl));
        {
            let (mut pa, mut cs) = (self.bytes(2 * (heads + kv) * mt * kd), self.words4(4 * heads * mt * mt));
            let op = CWit {
                heads: heads as u32,
                kv_heads: kv as u32,
                tn: tn as u64,
                t_log: lt,
                dh: dh as u32,
                m_pad: mt as u64,
                n_pad: mt as u64,
                k_pad: kd as u64,
                x: i32s(&qr),
                a: i32s(&kr),
                pa: pa.wm() as *mut i8,
                cs: i32m(&mut cs),
                yout: i32m(&mut sy),
                ..sheet.op()
            };
            run(t.wl_scores, &op);
        }
        drop((qr, kr));
        let rows = CWit { tn: tn as u64, t_log: lt, h_log: hl, heads: heads as u32, ..sheet.op() };
        let (mut pw, mut tmp) = (self.words4(heads * tn * tn), Buf::new(t, 4 * heads * tn));
        let op = CWit {
            el: at(rd::SCORES),
            row: at(rd::SROW),
            zcol,
            y: i32s(&sy),
            m: i32s(&w.score_m),
            ks: w.score_k.w() as *const u32,
            tab: i32s(&self.tabs.exp),
            n_tab: self.tabs.n_exp as u32,
            pout: pw.wm() as *mut u32,
            tmp: tmp.wm(),
            ..rows
        };
        run(t.w_weights, &op);
        drop(tmp);
        ys.push(y4(rp::SCORES, sy));
        let al = hf + 1 + hl;
        let (mut oy, mut ow) = (self.words4(tn << al), Buf::new(t, tn << al));
        {
            let nd = r16(dh);
            let (mut pa, mut cs, mut sums) = (self.bytes(3 * heads * mt * mt + 2 * kv * nd * mt), self.words4(6 * heads * mt * nd), Buf::new(t, heads * tn));
            let op = CWit {
                heads: heads as u32,
                kv_heads: kv as u32,
                tn: tn as u64,
                t_log: lt,
                h_log: hl,
                dh: dh as u32,
                half: half as u32,
                hf_log: hf,
                m_pad: mt as u64,
                n_pad: nd as u64,
                k_pad: mt as u64,
                pw: pw.w() as *const u32,
                x: i32s(&vv),
                pa: pa.wm() as *mut i8,
                cs: i32m(&mut cs),
                tmp: sums.wm(),
                yout: i32m(&mut oy),
                wide: ow.wm() as *mut i64,
                ..sheet.op()
            };
            run(t.wl_mix, &op);
        }
        drop((pw, vv));
        ys.push(y4(rp::MIX, oy));
        let d_att = heads * dh;
        let nal = ceil_log2(d_att);
        let (mut a_mix, mut s_mix, mut tmp) = (self.words4(tn << nal), self.words4(tn), Buf::new(t, tn));
        let el = at(rd::MIX);
        let op = CWit {
            row: at(rd::MIXR),
            q: [mix::UQ, mix::CELL, mix::F, mix::MARK, mix::MV].map(|c| el + c as u32),
            n: d_att as u32,
            n_log: nal,
            rows_log: al,
            tn: tn as u64,
            dh: dh as u32,
            half: half as u32,
            hf_log: hf,
            bits: s.bits_att(),
            k: proj_k,
            vals: ow.w() as *const i64,
            out: i32m(&mut a_mix),
            sout: s_mix.wm() as *mut u32,
            tmp: tmp.wm(),
            ..sheet.op()
        };
        run(t.wl_quant_at, &op);
        drop((ow, tmp));

        // 8. Product 4 and the first addition to the residual.
        let (yp, _) = self.linear(&mut sheet, &w.proj_w, d, dl, d, d_att, nal, &a_mix, tn);
        drop(a_mix);
        let x1 = self.residual(&mut sheet, at(rd::R1), x, &yp, &w.proj_m, proj_k, &s_mix, tn);
        ys.push(y4(rp::PROJ, yp));

        // 4.9, steps 1 to 5. RMSNorm before the MLP and Quantise, product 5, the gated MLP and Quantise.
        let (a3, s3) = self.norm(&mut sheet, at(rd::N3R), at(rd::N3), i32s(&x1), tn, &w.n2, w.n2_eps, fc_k);
        let (yg, yu) = self.linear(&mut sheet, &w.fc_w, 2 * f, fl, f, d, dl, &a3, tn);
        drop(a3);
        let yu = yu.expect("the up's half");
        let mut vals = Buf::new(t, tn << fl);
        let op = CWit {
            el: at(rd::MLP),
            n: f as u32,
            n_log: fl,
            tn: tn as u64,
            k: fc_k,
            y: i32s(&yg),
            x: i32s(&yu),
            m: i32s(&w.gate_m),
            c: i32s(&w.up_m),
            s: s3.w() as *const u32,
            tab: i32s(&self.tabs.act),
            n_tab: self.tabs.n_act as u32,
            wide: vals.wm() as *mut i64,
            ..sheet.op()
        };
        run(t.wl_gated, &op);
        ys.push(y4(rp::GATE, yg));
        ys.push(y4(rp::UP, yu));
        let q = [gated::UQ, gated::CELL, gated::F, gated::MARK, gated::MV];
        let (a_mlp, s_mlp) = self.quantise(&mut sheet, at(rd::MLPR), at(rd::MLP), q, &vals, f, fl, tn, s.bits_f(), mproj_k);
        drop(vals);

        // 6. Product 6 and the second addition to the residual.
        let (ym, _) = self.linear(&mut sheet, &w.mproj_w, d, dl, d, f, fl, &a_mlp, tn);
        drop(a_mlp);
        let x2 = self.residual(&mut sheet, at(rd::R2), &x1, &ym, &w.mproj_m, mproj_k, &s_mlp, tn);
        ys.push(y4(rp::MPROJ, ym));
        let cells = sheet.end(&format!("block {l}"), self.form)?;
        Ok((Part { cells, ys }, x2))
    }

    /// The addition of the product `y`, requantised by `m` with the shift `k - s[t]` and no bias, to the residual
    /// stream `x`, clamped (residual.rs, r_add; GPT-2's operation with zeros for its bias, whose bound is Llama 3's).
    #[allow(clippy::too_many_arguments)]
    fn residual(&self, sheet: &mut Sheet, el: u32, x: &Buf, y: &Buf, m: &Buf, k: u32, s: &Buf, tn: usize) -> Buf {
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
            m: i32s(m),
            b: i32s(&self.zeros),
            s: s.w() as *const u32,
            out: i32m(&mut out),
            ..sheet.op()
        };
        run(self.t.w_residual, &op);
        out
    }

    /// The embedding of `tokens`: its part and the residual stream after it, rows of `d` padded to 2^d_log
    /// (embedding.rs, r_embedding).
    pub fn lembedding(&self, tokens: &[u32]) -> Result<(Part, Buf), String> {
        let (t, tm, rw) = (self.t, self.tm, self.rw());
        let s = &tm.sizes;
        let (d, dl, tn) = (s.d, s.d_log(), tokens.len());
        assert!(tn == tm.dims.t() && tokens.iter().all(|&k| (k as usize) < s.vocab), "the request's tokens");
        let (mut sheet, first) = Sheet::new(t, &tm.circuit, &[&tm.cols[tm.at.emb_row], &tm.cols[tm.at.embed]]);
        let (toks, ks) = (Buf::of_slice(t, tokens), Buf::of_slice(t, &[rw.emb_k]));
        run(t.w_shifts, &CWit { row: first[0], tn: 1, ks: ks.w() as *const u32, ..sheet.op() });
        let (emb_m, emb_c, emb_b) = (Buf::of_slice(t, rw.emb_m), Buf::of_slice(t, rw.emb_c), Buf::of_slice(t, rw.emb_b));
        let mat = self.emb_w.as_ref().or(self.head_w.as_ref()).expect("the embedding's matrix");
        let (mut y1, mut y2, mut x) = (self.words4(tn << dl), self.words4(tn << dl), self.words4(tn << dl));
        let op = CWit {
            el: first[1],
            n: d as u32,
            n_log: dl,
            tn: tn as u64,
            k: rw.emb_k,
            bound: s.res_max() as i64,
            ks: toks.w() as *const u32,
            mat: mat.w() as *const i8,
            ld: r16(d) as u64,
            c: i32s(&emb_m),
            m: i32s(&emb_c),
            b: i32s(&emb_b),
            yout: i32m(&mut y1),
            yout2: i32m(&mut y2),
            out: i32m(&mut x),
            ..sheet.op()
        };
        run(t.wl_embed, &op);
        let cells = sheet.end("the embedding", self.form)?;
        Ok((Part { cells, ys: vec![(tm.at.y1, Col::of_words4(y1)), (tm.at.y2, Col::of_words4(y2))] }, x))
    }

    /// The head on the residual stream `x` after the last block, at the positions before each token of `reply`, which
    /// must be the logits' arg-max: its part and the logits, rows of the vocabulary (head.rs, r_head_part).
    pub fn lhead(&self, x: &Buf, reply: &[u32]) -> Result<(Part, Vec<i32>), String> {
        let (t, tm, rw) = (self.t, self.tm, self.rw());
        let s = &tm.sizes;
        let (d, dl, v, vl) = (s.d, s.d_log(), s.vocab, s.v_log());
        let (rn, p) = (tm.dims.r(), tm.dims.p());
        assert_eq!(reply.len(), rn, "the request's reply");
        let groups: [&[usize]; 3] = [&tm.cols[tm.at.hrows], &tm.cols[tm.at.fln], &tm.cols[tm.at.logits]];
        let (mut sheet, first) = Sheet::new(t, &tm.circuit, &groups);
        // SAFETY: rows P - 1 to P - 1 + R of the T = P + R rows of 2^d_log entries.
        let xs = unsafe { i32s(x).add((p - 1) << dl) };
        // The shift of positions: the residual plus its bound (GPT-2's operation, whose bound is Llama 3's; its rows' sums
        // are no product of this template).
        let (mut ysh, mut sums) = (self.words4(rn << dl), Buf::new(t, rn));
        run(t.w_shifted, &CWit { n: d as u32, n_log: dl, tn: rn as u64, x: xs, yout: i32m(&mut ysh), words: sums.wm(), ..sheet.op() });
        drop(sums);
        let g = Buf::of_slice(t, rw.nf.g);
        let (act, shifts) = self.norm(&mut sheet, first[0], first[1], xs, rn, &g, rw.nf.eps, rw.head_k);
        let head_w = self.head_w.as_ref().expect("HEAD_W");
        let (y, _) = self.linear(&mut sheet, head_w, v, vl, v, d, dl, &act, rn);
        let head_m = Buf::of_slice(t, rw.head_m);
        let (mut lg, mut best, mut top) = (self.words4(rn << vl), self.words4(rn), Buf::new(t, rn << vl));
        let op = CWit {
            el: first[2],
            n: v as u32,
            n_log: vl,
            tn: rn as u64,
            k: rw.head_k,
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
        let ys = vec![(tm.at.ysh, Col::of_words4(ysh)), (tm.at.head, Col::of_words4(y)), (tm.at.top, Col::of_words8(top))];
        Ok((Part { cells, ys }, logits))
    }
}

impl Maker for LBlocks<'_> {
    fn parts(&self) -> usize {
        self.tm.sizes.n_layer + 2
    }
    fn embedding(&self, tokens: &[u32]) -> Result<(Part, Buf), String> {
        self.lembedding(tokens)
    }
    fn layer(&self, l: usize) -> Layer {
        Layer::Llama(self.llayer(l))
    }
    fn block_with(&self, l: usize, w: &Layer, x: &Buf) -> Result<(Part, Buf), String> {
        match w {
            Layer::Llama(w) => self.lblock_with(l, w, x),
            Layer::Gpt2(_) => Err(format!("block {l}: the weights of another template")),
        }
    }
    fn head(&self, x: &Buf, reply: &[u32]) -> Result<(Part, Vec<i32>), String> {
        self.lhead(x, reply)
    }
}

/// The int8 products of the witness alone (milestone M39, for tests/gemm.rs): `a` (`m` rows of `k`) cut in `pieces.0`
/// pieces of 7 bits and `b` (`n` rows of `k`) in `pieces.1`, each pair of pieces one int8 product of the table
/// (`include/card/lwitness.cuh`, the cuts, products and sums the operations take), their sum `c[r n + c]` in 64 bits;
/// an error if a value is outside what its pieces hold.
pub fn int8_product(t: &'static Table, a: &[i32], m: usize, b: &[i32], n: usize, k: usize, pieces: (u32, u32)) -> Result<Vec<i64>, String> {
    assert!(a.len() == m * k && b.len() == n * k && (1..=3).contains(&pieces.0) && (1..=3).contains(&pieces.1), "the operands' sizes");
    let (mp, np, kp) = (r16(m), r16(n), r16(k));
    let (pa_n, pb_n) = (pieces.0 as usize, pieces.1 as usize);
    let (x, y) = (Buf::of_slice(t, a), Buf::of_slice(t, b));
    let mut pa = Buf::new(t, (pa_n * mp * kp + pb_n * np * kp).div_ceil(8));
    let mut cs = Buf::new(t, (pa_n * pb_n * mp * np).div_ceil(2));
    let mut out = Buf::new(t, m * n);
    let mut bad = Buf::of(t, &[0]);
    // SAFETY: integers and raw pointers, for which zero bytes are zero and null.
    let mut op: CWit = unsafe { core::mem::zeroed() };
    op.w = CWriter { boxes: core::ptr::null(), cols: core::ptr::null(), segs: core::ptr::null(), bad: bad.wm() };
    let op = CWit {
        tn: m as u64,
        rows: n as u32,
        n: k as u32,
        pieces_a: pieces.0,
        pieces_b: pieces.1,
        m_pad: mp as u64,
        n_pad: np as u64,
        k_pad: kp as u64,
        x: i32s(&x),
        a: i32s(&y),
        pa: pa.wm() as *mut i8,
        cs: i32m(&mut cs),
        wide: out.wm() as *mut i64,
        ..op
    };
    run(t.wl_gemm_test, &op);
    if bad.get(0, 1)[0] != 0 {
        return Err("a value outside what its pieces hold".into());
    }
    Ok(out.get(0, m * n).into_iter().map(|w| w as i64).collect())
}

const _: () = assert!(head::S == 0 && head::G == 1, "a row of shifts begins with the shift and its values");
