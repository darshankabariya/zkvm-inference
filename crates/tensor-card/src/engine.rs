//! The whole request's prover's passes made of a table's functions (milestone M20): the commitment, a lookup
//! argument's leaves and tree, a domain's zero-check, the batching and the openings, each writing into the
//! transcript what crates/tensor/model-prove's own pass writes ([`tensor_model_prove::engine::Cpu`]). With the
//! host's table ([`crate::host`]) they run on the host, and the tests hold the proof they make to the CPU prover's,
//! word for word; with the card's ([`crate::card`]) the vectors are in the card's memory and the work is the card's.
//!
//! What stays on the host: the transcript, every value it takes (a round's sums, a challenge, a root), the inputs
//! of a domain laid out from the committed cells (`dense_of`), the tables' sides, the trees of Poseidon2 over the
//! rows' digests and over the folded codewords, the products' sumchecks and the witness. What the card holds: the
//! committed vectors' columns from their commitment to their opening, as 4-byte words where every element of a
//! column is a 32-bit integer; a lookup argument's tree; a domain's inputs during its zero-check. No security
//! claim.
use core::ffi::c_void;
use core::ptr::null;
use std::time::{Duration, Instant};

use tensor_full::terms::{eval, MAX_COMPS};
use tensor_model::circuit::{Leaf, Reads, TABLES};
use tensor_model::kinds::Kind;
use tensor_model::verify::tag_of;
use tensor_model_prove::commit::{by_column, ensure, round, tree_of_states, Columns, Com, SegClaims};
use tensor_model_prove::engine::{ArgIn, Engine, Which};
use tensor_model_prove::prover::{dense_of, indicator, side_rows};
use tensor_model_prove::zero::{Data, Input};
use tensor_prove::merkle::{pair_tree, Tree};
use tensor_prove::prover::Ctx;
use tensor_verify::field::{root_of_unity, Gl, Gl2};
use tensor_verify::sponge::Perm16;
use tensor_verify::sumcheck::interpolate;
use tensor_verify::tables::{eq, eq_bits};
use tensor_verify::verifier::Claim;

use crate::{card_kind, CLIn, CZIn, Table};

/// The most inputs of a domain, and leaves of an index, that `include/card/passes.cuh` holds.
const MAX_IN: usize = 96;
const MAX_LEAVES: usize = 64;

/// A buffer in a table's memory, freed when dropped; its length in words of 8 bytes.
pub struct Buf {
    t: &'static Table,
    p: *mut c_void,
    words: usize,
}

impl Buf {
    pub fn new(t: &'static Table, words: usize) -> Buf {
        // SAFETY: the table's allocator; checked for null.
        let p = unsafe { (t.alloc)(8 * words.max(1) as u64) };
        assert!(!p.is_null(), "the table's memory: {} bytes", 8 * words);
        Buf { t, p, words }
    }

    /// `n` entries of the extension, each `v`.
    pub fn ext(t: &'static Table, n: usize, v: Gl2) -> Buf {
        let mut b = Buf::new(t, 2 * n);
        // SAFETY: the buffer holds 2n words.
        unsafe { (t.fill2)(b.wm(), n as u64, v.0[0], v.0[1]) };
        b
    }

    /// The words `w`.
    pub fn of(t: &'static Table, w: &[u64]) -> Buf {
        let b = Buf::new(t, w.len());
        // SAFETY: the buffer holds w.len() words.
        unsafe { (t.put)(b.p, w.as_ptr() as *const c_void, 8 * w.len() as u64) };
        b
    }

    pub fn w(&self) -> *const u64 {
        self.p as *const u64
    }

    pub fn wm(&mut self) -> *mut u64 {
        self.p as *mut u64
    }

    /// `n` words from word `from`.
    pub fn get(&self, from: usize, n: usize) -> Vec<u64> {
        assert!(from + n <= self.words, "inside the buffer");
        let mut v = vec![0u64; n];
        // SAFETY: the range lies inside the buffer, `v` holds n words.
        unsafe { (self.t.get)(v.as_mut_ptr() as *mut c_void, self.w().add(from) as *const c_void, 8 * n as u64) };
        v
    }

    /// Entry `k` of the extension.
    pub fn at(&self, k: usize) -> Gl2 {
        let w = self.get(2 * k, 2);
        Gl2([w[0], w[1]])
    }

    /// The first `n` entries of the extension.
    pub fn exts(&self, n: usize) -> Vec<Gl2> {
        self.get(0, 2 * n).chunks_exact(2).map(|c| Gl2([c[0], c[1]])).collect()
    }
}

impl Drop for Buf {
    fn drop(&mut self) {
        // SAFETY: allocated by the same table, freed once.
        unsafe { (self.t.free)(self.p) };
    }
}

/// The words of elements of the base field (`Gl` is a `u64` below g, `repr(transparent)`).
fn words(v: &[Gl]) -> &[u64] {
    // SAFETY: `Gl` is `repr(transparent)` over `u64`.
    unsafe { core::slice::from_raw_parts(v.as_ptr() as *const u64, v.len()) }
}

/// Elements of the extension as two words each.
fn flat(v: &[Gl2]) -> Vec<u64> {
    v.iter().flat_map(|x| x.0).collect()
}

fn sums(w: &[u64]) -> Vec<Gl2> {
    w.chunks_exact(2).map(|c| Gl2([c[0], c[1]])).collect()
}

fn add3(a: [Gl2; 3], b: &[Gl2]) -> [Gl2; 3] {
    core::array::from_fn(|x| a[x].add(b[x]))
}

/// A committed column in the table's memory: its words and their size in bytes (4 or 8).
struct Col {
    buf: Buf,
    es: u32,
}

/// A domain's input during its zero-check: its variables, its vector in the base field until its first fold and in
/// the extension after, and its value once every variable is bound.
struct ZIn {
    lo: u32,
    hi: u32,
    base: Option<Buf>,
    ext: Option<Buf>,
    value: Option<Gl2>,
}

impl ZIn {
    fn of(t: &'static Table, i: &Input) -> ZIn {
        let (base, ext, value) = match &i.data {
            Data::Base(v) if i.hi == i.lo => (None, None, Some(Gl2::from_base(v[0]))),
            Data::Ext(v) if i.hi == i.lo => (None, None, Some(v[0])),
            Data::Base(v) => (Some(Buf::of(t, words(v))), None, None),
            Data::Ext(v) => (None, Some(Buf::of(t, &flat(v))), None),
        };
        ZIn { lo: i.lo, hi: i.hi, base, ext, value }
    }

    /// Its mode at round `j` (zero.rs, `mode`).
    fn at(&self, j: u32) -> CZIn {
        let (base, ext) = (self.base.as_ref().map_or(null(), |b| b.w()), self.ext.as_ref().map_or(null(), |b| b.w()));
        if self.hi <= j {
            let v = self.value.expect("an input bound");
            CZIn { mode: 0, shift: 0, mask: 0, v0: v.0[0], v1: v.0[1], base: null(), ext: null() }
        } else if self.lo > j {
            CZIn { mode: 1, shift: self.lo - j - 1, mask: (1u64 << (self.hi - self.lo)) - 1, v0: 0, v1: 0, base, ext }
        } else {
            CZIn { mode: 2, shift: 0, mask: (1u64 << (self.hi - j)) - 1, v0: 0, v1: 0, base, ext }
        }
    }

    /// Binds its variable `j` to `r` (zero.rs, `Input::bind`).
    fn bind(&mut self, t: &'static Table, j: u32, r: Gl2) {
        let len = 1usize << (self.hi - j);
        let mut out = Buf::new(t, len);
        // SAFETY: the vector holds `len` entries, `out` len / 2 of the extension.
        unsafe {
            match (&self.base, &self.ext) {
                (Some(b), _) => (t.fold_base)(b.p, 8, len as u64, r.0.as_ptr(), out.wm()),
                (None, Some(e)) => (t.fold)(e.w(), len as u64, r.0.as_ptr(), out.wm()),
                _ => unreachable!("an input with variables has a vector"),
            }
        }
        if len == 2 {
            self.value = Some(out.at(0));
        }
        self.base = None;
        self.ext = Some(out);
    }
}

/// The passes of [`Engine`] made of a table's functions.
pub struct CardEngine {
    pub t: &'static Table,
    /// The request's columns and `R`'s, from their commitment (or first use) to their opening.
    held: [Vec<Col>; 2],
    /// The time of the work the card's passes leave to the host, by name: for the record.
    pub host: Vec<(&'static str, Duration)>,
}

impl CardEngine {
    pub fn new(t: &'static Table) -> Self {
        let x = Gl2([1, 2]);
        // SAFETY: reads the 16 bytes of a `Gl2`, whose layout this checks: two words, c0 then c1.
        let w: [u64; 2] = unsafe { core::mem::transmute_copy(&x) };
        assert!(w == [1, 2] && core::mem::size_of::<Gl2>() == 16, "Gl2 is two words");
        CardEngine { t, held: [Vec::new(), Vec::new()], host: Vec::new() }
    }

    fn lap(&mut self, name: &'static str, from: Instant) {
        let d = from.elapsed();
        match self.host.iter_mut().find(|(n, _)| *n == name) {
            Some(e) => e.1 += d,
            None => self.host.push((name, d)),
        }
    }

    /// A column in the table's memory: as signed words of 4 bytes when every element is a 32-bit integer.
    fn hold(t: &'static Table, col: &[Gl]) -> Col {
        let wide = Buf::of(t, words(col));
        let narrow = Buf::new(t, col.len().div_ceil(2));
        // SAFETY: `narrow` holds col.len() words of 4 bytes.
        let ok = unsafe { (t.narrow)(narrow.p as *mut u32, wide.w(), col.len() as u64) };
        if ok == 1 {
            Col { buf: narrow, es: 4 }
        } else {
            Col { buf: wide, es: 8 }
        }
    }

    /// The columns of `src` held, if they are not: `R`'s, whose commitment is made once for every request.
    fn held_of(&mut self, which: Which, src: &impl Columns) {
        let k = which as usize;
        if self.held[k].is_empty() {
            let t0 = Instant::now();
            let t = self.t;
            self.held[k] = (0..src.cols()).map(|c| Self::hold(t, &src.col(c))).collect();
            self.lap("columns to the card", t0);
        }
        assert_eq!(self.held[k].len(), src.cols(), "the columns held are the vector's");
    }

    /// Column `c` of `which` folded on its lowest variables with `r` (commit.rs, `folded`), r not empty.
    fn folded(&self, which: Which, c: usize, h: u32, r: &[Gl2]) -> Buf {
        let t = self.t;
        let col = &self.held[which as usize][c];
        let mut len = 1usize << h;
        let mut v = Buf::new(t, len);
        // SAFETY: the column holds 2^h entries; `v` 2^(h-1) of the extension.
        unsafe { (t.fold_base)(col.buf.p, col.es, len as u64, r[0].0.as_ptr(), v.wm()) };
        len /= 2;
        for x in &r[1..] {
            let mut next = Buf::new(t, len);
            // SAFETY: `v` holds `len` entries, `next` len / 2.
            unsafe { (t.fold)(v.w(), len as u64, x.0.as_ptr(), next.wm()) };
            v = next;
            len /= 2;
        }
        v
    }

    /// The weights of the claims on column `c` folded on their lowest `j` variables with `r` (commit.rs,
    /// `weights`): 2^(h - j) entries.
    fn weights(&self, segs: &[SegClaims], c: usize, h: u32, j: u32, r: &[Gl2]) -> Buf {
        let t = self.t;
        let mut w = Buf::ext(t, 1usize << (h - j), Gl2::ZERO);
        for ((off, log), list) in segs {
            let rel = off - (c << h);
            if *log >= j {
                let at = rel >> j;
                for (p, point) in list {
                    let scale = p.mul(eq(&point[..j as usize], r));
                    let rest = flat(&point[j as usize..]);
                    // SAFETY: the claim's 2^(log - j) entries lie inside the column's weights (commit.rs, `batch`).
                    unsafe { (t.add_eq)(w.wm().add(2 * at), rest.as_ptr(), log - j, scale.0.as_ptr()) };
                }
            } else {
                let mut bitf = Gl2::ONE;
                for b in *log..j {
                    let rb = r[b as usize];
                    bitf = bitf.mul(if (rel >> b) & 1 == 1 { rb } else { Gl2::ONE.sub(rb) });
                }
                let sum = list.iter().fold(Gl2::ZERO, |acc, (p, point)| acc.add(p.mul(eq(point, &r[..*log as usize]))));
                let x = sum.mul(bitf);
                // SAFETY: entry rel >> j lies inside the weights.
                unsafe { (t.add_at)(w.wm(), (rel >> j) as u64, x.0.as_ptr()) };
            }
        }
        w
    }

    /// One lookup argument's leaves (prover.rs, `tree_leaves`), in the table's memory.
    fn leaves(&mut self, a: &ArgIn) -> (Buf, Buf) {
        let t = self.t;
        let size = 1usize << a.tree.n;
        let mut tp = Buf::ext(t, size, Gl2::ZERO);
        let mut tq = Buf::ext(t, size, Gl2::ONE);
        let place = |leaf: Leaf| a.tree.segs.iter().find(|s| s.0 == leaf).map(|s| s.2);
        let mut doms: Vec<usize> = Vec::new();
        for &(d, _) in &a.arg.looks {
            if doms.last() != Some(&d) {
                doms.push(d);
            }
        }
        let gamma = a.gamma.0;
        let dpow = flat(a.dpow);
        let mut reads: Reads<Kind> = Reads::new();
        for d in doms {
            let dom = &a.circ.domains[d];
            let sh = &a.shapes[d];
            let offs: Vec<Option<usize>> = (0..sh.tables.len()).map(|l| place(Leaf::Look(d, l))).collect();
            let need = reads.needs(dom, &offs.iter().map(|o| o.is_some()).collect::<Vec<_>>());
            let t0 = Instant::now();
            let inputs = dense_of(a.circ, d, a.cr, a.wr, a.y, a.pubs, &need);
            let ins = indicator(dom, a.pubs);
            self.lap("inputs laid out", t0);
            assert!(inputs.len() <= MAX_IN && offs.len() <= MAX_LEAVES, "a domain the card's passes hold");
            let tags: Vec<u64> = sh.tables.iter().flat_map(|&tb| tag_of(a.eps, tb).0).collect();
            let off: Vec<u64> = offs.iter().map(|o| o.map_or(u64::MAX, |o| o as u64)).collect();
            let t0 = Instant::now();
            let bufs: Vec<Buf> = inputs.iter().map(|i| Buf::of(t, words(&i.data))).collect();
            let cl: Vec<CLIn> = inputs.iter().zip(&bufs).map(|(i, b)| CLIn { lo: i.lo, hi: i.hi, base: b.w() }).collect();
            let ib = ins.as_ref().map(|i| Buf::of(t, words(&i.data)));
            let ci: Option<CLIn> = ins.as_ref().zip(ib.as_ref()).map(|(i, b)| CLIn { lo: i.lo, hi: i.hi, base: b.w() });
            self.lap("inputs to the card", t0);
            drop(inputs);
            let ck = card_kind(&dom.kind);
            // SAFETY: the inputs, the indicator and the tree's vectors live through the call; each lookup's place
            // and its 2^n leaves lie inside the tree (`Circuit::tree_layout`).
            unsafe {
                (t.leaves)(
                    &ck,
                    cl.len() as u32,
                    cl.as_ptr(),
                    ci.as_ref().map_or(null(), |c| c as *const CLIn),
                    1u64 << dom.n,
                    off.len() as u32,
                    off.as_ptr(),
                    tags.as_ptr(),
                    gamma.as_ptr(),
                    dpow.as_ptr(),
                    tp.wm(),
                    tq.wm(),
                )
            };
        }
        if a.arg.sides {
            for tb in TABLES {
                let off = place(Leaf::Side(tb)).expect("a side's segment");
                let t0 = Instant::now();
                let rows = side_rows(a.circ, a.cr, a.wr, tb, a.gamma, a.eps, a.dpow);
                self.lap("the sides", t0);
                let p: Vec<u64> = rows.iter().flat_map(|r| r.0 .0).collect();
                let q: Vec<u64> = rows.iter().flat_map(|r| r.1 .0).collect();
                // SAFETY: the side's rows lie inside the tree.
                unsafe {
                    (t.put)(tp.wm().add(2 * off) as *mut c_void, p.as_ptr() as *const c_void, 8 * p.len() as u64);
                    (t.put)(tq.wm().add(2 * off) as *mut c_void, q.as_ptr() as *const c_void, 8 * q.len() as u64);
                }
            }
        }
        (tp, tq)
    }

    /// The tree of the leaves `(p, q)`, 2^n of each (gkr.rs, `gkr`).
    #[allow(clippy::too_many_arguments)]
    fn gkr<P: Perm16>(&mut self, cx: &mut Ctx<P>, name: &str, p: Buf, q: Buf, n: u32, want: &[(u32, usize)], strict: bool) -> (Vec<Gl2>, Vec<(Gl2, Gl2)>) {
        let t = self.t;
        assert!(n >= 1, "a tree of 2^n leaves, n at least 1");
        let half_n = 1usize << (n - 1);
        for &(log, off) in want {
            assert!(log <= n && off >> log << log == off && off + (1 << log) <= 1 << n, "a segment of the tree, aligned");
        }
        let mut layers: Vec<Option<(Buf, Buf)>> = (0..=n).map(|_| None).collect();
        layers[n as usize] = Some((p, q));
        for d in (0..n as usize).rev() {
            let half = 1usize << d;
            let (mut np, mut nq) = (Buf::new(t, 2 * half), Buf::new(t, 2 * half));
            let (lp, lq) = layers[d + 1].as_ref().expect("the layer above");
            // SAFETY: the layer above holds 2 half entries of each, the new one half.
            unsafe { (t.up)(lp.w(), lq.w(), half as u64, np.wm(), nq.wm()) };
            layers[d] = Some((np, nq));
        }
        let (mut pc, mut qc) = {
            let (lp, lq) = layers[0].take().expect("the root");
            (lp.at(0), lq.at(0))
        };
        cx.w.mark(format!("{name}.root"));
        cx.w.gl2(pc);
        cx.w.gl2(qc);
        cx.t.gl2(pc);
        cx.t.gl2(qc);
        let mut out = vec![(Gl2::ZERO, Gl2::ZERO); want.len()];
        // At round m of the last layer, the four vectors `cur` (p's halves, then q's), each of `len` entries.
        let take = |cur: &[*const u64; 4], m: usize, out: &mut Vec<(Gl2, Gl2)>| {
            for (w, &(log, off)) in want.iter().enumerate() {
                if log as usize == m && log < n {
                    let (hp, hq) = if off < half_n { (cur[0], cur[2]) } else { (cur[1], cur[3]) };
                    let at = (off & (half_n - 1)) >> m;
                    let mut v = [0u64; 4];
                    // SAFETY: entry `at` lies inside the folded halves.
                    unsafe {
                        (t.get)(v.as_mut_ptr() as *mut c_void, hp.add(2 * at) as *const c_void, 16);
                        (t.get)(v.as_mut_ptr().add(2) as *mut c_void, hq.add(2 * at) as *const c_void, 16);
                    }
                    out[w] = (Gl2([v[0], v[1]]), Gl2([v[2], v[3]]));
                }
            }
        };
        let mut r: Vec<Gl2> = Vec::new();
        for k in 0..n {
            let lambda = cx.t.challenge();
            let lp = flat(&[Gl2::ONE, lambda]);
            let mut claim = pc.add(lambda.mul(qc));
            let half = 1usize << k;
            let (lpb, lqb) = layers[k as usize + 1].take().expect("the layer");
            // SAFETY: the layer holds 2 half entries of each; its halves start at entry half.
            let mut cur: [*const u64; 4] = unsafe { [lpb.w(), lpb.w().add(2 * half), lqb.w(), lqb.w().add(2 * half)] };
            let mut owned: Vec<Buf> = Vec::new();
            let last = k + 1 == n;
            if last {
                take(&cur, 0, &mut out);
            }
            let rf = flat(&r);
            let mut eqt = Buf::new(t, 2 * half);
            // SAFETY: k coordinates, 2^k entries.
            unsafe { (t.eq_table)(rf.as_ptr(), k, eqt.wm()) };
            let mut rho = Vec::with_capacity(k as usize);
            cx.w.mark(format!("{name}.layer{k}"));
            let mut len = half;
            for _ in 0..k {
                let mut sw = [0u64; 8];
                // SAFETY: each vector holds `len` entries.
                unsafe { (t.gkr_round)(eqt.w(), (len / 2) as u64, cur[0], cur[1], cur[2], cur[3], lp.as_ptr(), sw.as_mut_ptr()) };
                let s = sums(&sw);
                if strict {
                    assert!(s[0].add(s[1]) == claim, "prover: a round of the lookup argument");
                }
                for v in &s {
                    cx.w.gl2(*v);
                }
                cx.t.gl2s(&s);
                let ch = cx.t.challenge();
                claim = interpolate(&s, ch);
                rho.push(ch);
                let mut e2 = Buf::new(t, len);
                // SAFETY: `len` entries in, len / 2 out.
                unsafe { (t.fold)(eqt.w(), len as u64, ch.0.as_ptr(), e2.wm()) };
                eqt = e2;
                let mut next: Vec<Buf> = Vec::with_capacity(4);
                for x in cur {
                    let mut f = Buf::new(t, len);
                    // SAFETY: as above.
                    unsafe { (t.fold)(x, len as u64, ch.0.as_ptr(), f.wm()) };
                    next.push(f);
                }
                cur = [next[0].w(), next[1].w(), next[2].w(), next[3].w()];
                owned = next;
                len /= 2;
                if last {
                    take(&cur, rho.len(), &mut out);
                }
            }
            let mut v = [0u64; 8];
            for (i, x) in cur.iter().enumerate() {
                // SAFETY: each vector holds at least one entry.
                unsafe { (t.get)(v.as_mut_ptr().add(2 * i) as *mut c_void, *x as *const c_void, 16) };
            }
            drop(owned);
            let vals = sums(&v);
            let [p0, p1, q0, q1] = [vals[0], vals[1], vals[2], vals[3]];
            cx.w.mark(format!("{name}.layer{k}.values"));
            for x in [p0, p1, q0, q1] {
                cx.w.gl2(x);
            }
            cx.t.gl2s(&[p0, p1, q0, q1]);
            if strict {
                let mut expected = p0.mul(q1).add(p1.mul(q0)).add(lambda.mul(q0.mul(q1)));
                if k > 0 {
                    expected = expected.mul(eq(&r, &rho));
                }
                assert!(claim == expected, "prover: a layer of the lookup argument");
            }
            let beta = cx.t.challenge();
            pc = p0.add(beta.mul(p1.sub(p0)));
            qc = q0.add(beta.mul(q1.sub(q0)));
            r = rho;
            r.push(beta);
            drop((lpb, lqb));
        }
        for (w, &(log, _)) in want.iter().enumerate() {
            if log == n {
                out[w] = (pc, qc);
            }
        }
        (r, out)
    }
}

impl Engine for CardEngine {
    fn commit<P: Perm16 + Default + Sync>(&mut self, which: Which, src: &impl Columns) -> Com {
        let t = self.t;
        let (n, h, cols) = (src.n(), src.h(), src.cols());
        assert!(cols >= 1 && cols << h <= 1usize << n, "a vector of its columns' sizes");
        let size = 2usize << h;
        let states = Buf::new(t, 4 * size);
        // SAFETY: eight words of 4 bytes a row.
        unsafe { (t.sha_init)(states.p as *mut u32, size as u64) };
        let mut cws: Vec<Buf> = (0..cols.min(8)).map(|_| Buf::new(t, size)).collect();
        let mut held: Vec<Col> = Vec::with_capacity(cols);
        let mut c = 0;
        while c < cols {
            let g = (cols - c).min(8);
            for (k, cw) in cws.iter_mut().enumerate().take(g) {
                let t0 = Instant::now();
                let col = src.col(c + k);
                self.lap("columns made", t0);
                let t0 = Instant::now();
                let hc = Self::hold(t, &col);
                self.lap("columns to the card", t0);
                // SAFETY: the column holds 2^h entries, the codeword 2^(h+1).
                unsafe { (t.encode)(hc.buf.p, hc.es, h, cw.wm()) };
                held.push(hc);
            }
            let ptrs: Vec<*const u64> = cws[..g].iter().map(|b| b.w()).collect();
            // SAFETY: g codewords of 2^(h+1) entries; a state a row.
            unsafe { (t.sha_rows)(states.p as *mut u32, h, ptrs.as_ptr(), g as u32, (c + g == cols) as u32, cols as u64) };
            c += g;
        }
        drop(cws);
        self.held[which as usize] = held;
        let mut st = vec![[0u32; 8]; size];
        // SAFETY: `st` holds the 32 bytes of each of `size` states.
        unsafe { (t.get)(st.as_mut_ptr() as *mut c_void, states.p, 32 * size as u64) };
        drop(states);
        let t0 = Instant::now();
        let tree = tree_of_states::<P>(st);
        self.lap("trees", t0);
        Com { n, h, cols, tree }
    }

    fn argument<P: Perm16>(&mut self, cx: &mut Ctx<P>, name: &str, a: &ArgIn, want: &[(u32, usize)], strict: bool)
        -> (Vec<Gl2>, Vec<(Gl2, Gl2)>, Duration) {
        let t0 = Instant::now();
        let (tp, tq) = self.leaves(a);
        let took = t0.elapsed();
        // The CPU's order (crates/tensor/model-prove, `Cpu::argument`): a store held in memory gives nothing back.
        (a.release)();
        let (z, got) = self.gkr(cx, name, tp, tq, a.tree.n, want, strict);
        (z, got, took)
    }

    fn zero_check<'a, P: Perm16>(
        &mut self,
        cx: &mut Ctx<P>,
        kind: &Kind,
        degree: usize,
        z: &[Gl2],
        inputs: Vec<Input<'a>>,
        ins: Option<Input<'a>>,
        coeff: &[Gl2],
        gamma: Gl2,
        dpow: &[Gl2; MAX_COMPS],
        mut claim: Gl2,
        strict: bool,
    ) -> (Vec<Gl2>, Vec<Gl2>, Gl2) {
        let t = self.t;
        let n = z.len() as u32;
        assert!(inputs.len() <= MAX_IN && degree < 16, "a domain the card's passes hold");
        let mut eqz = Buf::new(t, 2usize << n);
        let zf = flat(z);
        // SAFETY: n coordinates, 2^n entries.
        unsafe { (t.eq_table)(zf.as_ptr(), n, eqz.wm()) };
        let t0 = Instant::now();
        let mut devs: Vec<ZIn> = inputs.iter().map(|i| ZIn::of(t, i)).collect();
        let mut dind: Option<ZIn> = ins.as_ref().map(|i| ZIn::of(t, i));
        self.lap("inputs to the card", t0);
        drop((inputs, ins));
        let ck = card_kind(kind);
        let (cf, df) = (flat(coeff), flat(dpow));
        let mut rho = Vec::with_capacity(n as usize);
        let mut len = 1usize << n;
        for j in 0..n {
            let zins: Vec<CZIn> = devs.iter().map(|d| d.at(j)).collect();
            let zind: Option<CZIn> = dind.as_ref().map(|d| d.at(j));
            let mut sw = vec![0u64; 2 * (degree + 1)];
            // SAFETY: the inputs' vectors live through the call; `sw` holds degree + 1 sums.
            unsafe {
                (t.zero_round)(
                    &ck,
                    zins.len() as u32,
                    zins.as_ptr(),
                    zind.as_ref().map_or(null(), |z| z as *const CZIn),
                    eqz.w(),
                    (len / 2) as u64,
                    degree as u32,
                    cf.as_ptr(),
                    coeff.len() as u32,
                    gamma.0.as_ptr(),
                    df.as_ptr(),
                    sw.as_mut_ptr(),
                )
            };
            let s = sums(&sw);
            if strict {
                assert!(s[0].add(s[1]) == claim, "prover: a round of a zero-check");
            }
            for v in &s {
                cx.w.gl2(*v);
            }
            cx.t.gl2s(&s);
            let r = cx.t.challenge();
            claim = interpolate(&s, r);
            rho.push(r);
            let mut e2 = Buf::new(t, len);
            // SAFETY: `len` entries in, len / 2 out.
            unsafe { (t.fold)(eqz.w(), len as u64, r.0.as_ptr(), e2.wm()) };
            eqz = e2;
            len /= 2;
            for d in devs.iter_mut().chain(dind.iter_mut()) {
                if d.lo <= j && j < d.hi {
                    d.bind(t, j, r);
                }
            }
        }
        let vals: Vec<Gl2> = devs.iter().map(|d| d.value.expect("every input bound")).collect();
        let w = dind.as_ref().map_or(Gl2::ONE, |d| d.value.expect("the indicator bound"));
        if strict {
            assert!(claim == eqz.at(0).mul(w).mul(eval(kind, &vals, coeff, gamma, dpow)), "prover: the last round of a zero-check");
        }
        (rho, vals, w)
    }

    fn batch<P: Perm16>(&mut self, cx: &mut Ctx<P>, which: Which, src: &impl Columns, claims: &[Claim], strict: bool, hold: u32)
        -> (Vec<Gl2>, Gl2) {
        let t = self.t;
        let (n, h, cols) = (src.n(), src.h(), src.cols());
        assert!(n >= 1 && h >= 1 && cols << h <= 1usize << n, "a vector of 2^n, n at least 1");
        self.held_of(which, src);
        let lambda = cx.t.challenge();
        let (mut claim, by_col) = by_column(claims, lambda, h, cols);
        let streamed = n.saturating_sub(hold).clamp(1, h);
        let mut rho: Vec<Gl2> = Vec::with_capacity(n as usize);
        let order = |forward: bool| -> Vec<usize> { if forward { (0..cols).collect() } else { (0..cols).rev().collect() } };
        for j in 0..streamed {
            let mut s = [Gl2::ZERO; 3];
            for c in order(j % 2 == 0) {
                let segs = &by_col[c];
                if segs.is_empty() {
                    continue;
                }
                let w = self.weights(segs, c, h, j, &rho);
                let mut sw = [0u64; 6];
                let pairs = 1u64 << (h - j - 1);
                if j == 0 {
                    let col = &self.held[which as usize][c];
                    // SAFETY: the column and the weights hold 2^h entries.
                    unsafe { (t.product_round_base)(col.buf.p, col.es, w.w(), pairs, sw.as_mut_ptr()) };
                } else {
                    let v = self.folded(which, c, h, &rho);
                    // SAFETY: both hold 2^(h - j) entries.
                    unsafe { (t.product_round)(v.w(), w.w(), pairs, sw.as_mut_ptr()) };
                }
                s = add3(s, &sums(&sw));
            }
            ensure(s[0].add(s[1]) == claim, "a round of the batching", strict);
            let r = round(cx, &s);
            claim = interpolate(&s, r);
            rho.push(r);
        }
        let per = 1usize << (h - streamed);
        let mut len = 1usize << (n - streamed);
        let mut vv = Buf::ext(t, len, Gl2::ZERO);
        let mut wl = Buf::ext(t, len, Gl2::ZERO);
        for c in order(streamed % 2 == 0) {
            let v = self.folded(which, c, h, &rho);
            // SAFETY: column c's `per` entries lie inside vv.
            unsafe { (t.copy)(vv.wm().add(2 * c * per) as *mut c_void, v.p, 16 * per as u64) };
            if !by_col[c].is_empty() {
                let w = self.weights(&by_col[c], c, h, streamed, &rho);
                // SAFETY: as above.
                unsafe { (t.copy)(wl.wm().add(2 * c * per) as *mut c_void, w.p, 16 * per as u64) };
            }
        }
        for _ in streamed..n {
            let mut sw = [0u64; 6];
            // SAFETY: both hold `len` entries.
            unsafe { (t.product_round)(vv.w(), wl.w(), (len / 2) as u64, sw.as_mut_ptr()) };
            let s = sums(&sw);
            ensure(s[0].add(s[1]) == claim, "a round of the batching", strict);
            let r = round(cx, &s);
            claim = interpolate(&s, r);
            rho.push(r);
            let (mut v2, mut w2) = (Buf::new(t, len), Buf::new(t, len));
            // SAFETY: `len` entries in, len / 2 out.
            unsafe {
                (t.fold)(vv.w(), len as u64, r.0.as_ptr(), v2.wm());
                (t.fold)(wl.w(), len as u64, r.0.as_ptr(), w2.wm());
            }
            vv = v2;
            wl = w2;
            len /= 2;
        }
        let y = vv.at(0);
        cx.w.gl2(y);
        cx.t.gl2(y);
        ensure(claim == y.mul(wl.at(0)), "the batching's last round", strict);
        (rho, y)
    }

    fn open<P: Perm16 + Default + Sync>(
        &mut self,
        cx: &mut Ctx<P>,
        which: Which,
        com: &Com,
        src: &impl Columns,
        point: &[Gl2],
        value: Gl2,
        queries: usize,
        name: &str,
        strict: bool,
    ) {
        let t = self.t;
        self.held_of(which, src);
        let (h, cols) = (com.h, com.cols);
        let nsz = 1usize << h;
        let (low, high) = point.split_at(h as usize);
        let coeff: Vec<Gl2> = (0..cols).map(|c| eq_bits(c, high)).collect();
        let mut g = Buf::ext(t, nsz, Gl2::ZERO);
        for (c, k) in coeff.iter().enumerate() {
            let col = &self.held[which as usize][c];
            // SAFETY: the column and g hold 2^h entries.
            unsafe { (t.axpy_base)(g.wm(), col.buf.p, col.es, nsz as u64, k.0.as_ptr()) };
        }
        let mut layer = Buf::new(t, 4 * nsz);
        // SAFETY: g holds 2^h entries, the codeword 2^(h+1).
        unsafe { (t.encode2)(g.w(), h, layer.wm()) };
        let mut eqt = Buf::new(t, 2 * nsz);
        let lf = flat(low);
        // SAFETY: h coordinates, 2^h entries.
        unsafe { (t.eq_table)(lf.as_ptr(), h, eqt.wm()) };
        let mut claim = value;
        let mut rs = Vec::with_capacity(h as usize);
        // The folded codewords after each fold but the last, on the host for the queries; the CPU prover's
        // `layers[k]` is `layers[k - 1]` here.
        let mut layers: Vec<Vec<Gl2>> = Vec::with_capacity(h as usize);
        let mut trees: Vec<Tree> = Vec::with_capacity(h as usize);
        let mut wk = root_of_unity(h + 1).inverse();
        let mut len = nsz;
        let mut llen = 2 * nsz;
        for k in 0..h {
            let mut sw = [0u64; 6];
            // SAFETY: both hold `len` entries.
            unsafe { (t.product_round)(g.w(), eqt.w(), (len / 2) as u64, sw.as_mut_ptr()) };
            let s = sums(&sw);
            ensure(s[0].add(s[1]) == claim, "a round of an opening", strict);
            let r = round(cx, &s);
            claim = interpolate(&s, r);
            rs.push(r);
            let (mut g2, mut e2) = (Buf::new(t, len), Buf::new(t, len));
            // SAFETY: `len` entries in, len / 2 out.
            unsafe {
                (t.fold)(g.w(), len as u64, r.0.as_ptr(), g2.wm());
                (t.fold)(eqt.w(), len as u64, r.0.as_ptr(), e2.wm());
            }
            g = g2;
            eqt = e2;
            len /= 2;
            let half = llen / 2;
            let mut next = Buf::new(t, 2 * half);
            let wkw = [wk.0];
            // SAFETY: the codeword holds 2 half entries, `next` half.
            unsafe { (t.fold_layer)(layer.w(), half as u64, r.0.as_ptr(), wkw.as_ptr(), next.wm()) };
            wk = wk.mul(wk);
            if k + 1 < h {
                let host = next.exts(half);
                let t0 = Instant::now();
                let tree = pair_tree::<P>(&host);
                self.lap("trees", t0);
                let root = tree.root();
                cx.w.digest(&root);
                cx.t.words(&root);
                trees.push(tree);
                layers.push(host);
            }
            layer = next;
            llen = half;
        }
        let constant = layer.at(0);
        ensure(llen == 2 && layer.at(1) == constant && g.at(0) == constant, "the folded constant", strict);
        cx.w.gl2(constant);
        cx.t.gl2(constant);
        ensure(claim == constant.mul(eq(low, &rs)), "the opening's last round", strict);
        drop((g, eqt, layer));
        let indices = cx.t.indices(queries, h);
        let idx: Vec<u64> = indices.iter().flat_map(|&j| [j as u64, j as u64 + nsz as u64]).collect();
        let mut rows: Vec<Vec<[Gl; 2]>> = vec![vec![[Gl::ZERO; 2]; cols]; indices.len()];
        let mut cw = Buf::new(t, 2 * nsz);
        for c in (0..cols).rev() {
            let col = &self.held[which as usize][c];
            let mut got = vec![0u64; idx.len()];
            // SAFETY: the column holds 2^h entries, the codeword 2^(h+1); the indices lie inside it.
            unsafe {
                (t.encode)(col.buf.p, col.es, h, cw.wm());
                (t.gather)(cw.w(), idx.as_ptr(), idx.len() as u32, got.as_mut_ptr());
            }
            for (q, row) in rows.iter_mut().enumerate() {
                row[c] = [Gl(got[2 * q]), Gl(got[2 * q + 1])];
            }
        }
        drop(cw);
        self.held[which as usize] = Vec::new();
        for (qi, &j) in indices.iter().enumerate() {
            let j = j as usize;
            if qi == 0 {
                cx.w.mark(format!("open.{name}.query0.row"));
            }
            for c in 0..cols {
                cx.w.gl(rows[qi][c][0]);
            }
            for c in 0..cols {
                cx.w.gl(rows[qi][c][1]);
            }
            if qi == 0 {
                cx.w.mark(format!("open.{name}.query0.path"));
            }
            for d in com.tree.path(1, j) {
                cx.w.digest(&d);
            }
            let mut pos = j;
            for k in 1..h as usize {
                let lk = &layers[k - 1];
                let half = lk.len() / 2;
                let jk = if pos >= half { pos - half } else { pos };
                cx.w.gl2(lk[jk]);
                cx.w.gl2(lk[jk + half]);
                for d in trees[k - 1].path(0, jk) {
                    cx.w.digest(&d);
                }
                pos = jk;
            }
        }
    }
}
