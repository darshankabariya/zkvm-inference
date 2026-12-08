//! The prover of the first slice: the steps of `tensor_verify::verifier`, in its order, each writing
//! what the verifier reads and taking into the transcript what the verifier takes, at the same moment.
//!
//! The prover checks its own work as it goes (each round sums to its claim, each layer and each last
//! round matches): an assertion here that fails is a bug of the prover, not a refusal.
use std::time::{Duration, Instant};

use rayon::prelude::*;
use tensor_verify::field::{root_of_unity, Gl, Gl2};
use tensor_verify::layout::*;
use tensor_verify::relations::{self, UPoint, ROW_VALUES, TERMS};
use tensor_verify::sponge::{Digest, Perm16, Sponge};
use tensor_verify::sumcheck::interpolate;
use tensor_verify::tables::{compress, eq, eq_bits, shift_row};
use tensor_verify::verifier::{fold as fold_pair, start, tag, Claim};

use crate::merkle::{pair_tree, row_tree, Tree};
use crate::ntt::encode;
use crate::poly::*;
use crate::witness::{Weights, Witness};

/// The phases under which the prover's counts are kept, and the names the host prints for them.
pub const PHASES: [&str; 9] = [
    "witness",
    "commitment of the request",
    "commitment of the weights",
    "lookup argument",
    "zero-check",
    "matrix product",
    "batching",
    "opening of the request",
    "opening of R",
];

pub fn phase(_p: usize) {
    #[cfg(feature = "count")]
    tensor_verify::count::set_phase(_p);
}

/// The words of a proof as they are written, with named places in it for the tamper cases.
#[derive(Default, Clone)]
pub struct Writer {
    pub words: Vec<u64>,
    pub marks: Vec<(String, usize)>,
}

impl Writer {
    pub fn u64(&mut self, v: u64) {
        self.words.push(v);
    }
    pub fn gl(&mut self, x: Gl) {
        self.words.push(x.0);
    }
    pub fn gl2(&mut self, x: Gl2) {
        self.words.extend_from_slice(&x.0);
    }
    pub fn digest(&mut self, d: &Digest) {
        for k in 0..4 {
            self.words.push(d[2 * k] as u64 | (d[2 * k + 1] as u64) << 32);
        }
    }
    pub fn mark(&mut self, name: impl Into<String>) {
        self.marks.push((name.into(), self.words.len()));
    }
}

/// The transcript and the proof being written.
pub struct Ctx<P: Perm16> {
    pub t: Sponge<P>,
    pub w: Writer,
}

impl<P: Perm16> Ctx<P> {
    /// A round of a sumcheck: its values written and taken into the transcript; the challenge.
    fn round(&mut self, e: &[Gl2]) -> Gl2 {
        for v in e {
            self.w.gl2(*v);
        }
        self.t.gl2s(e);
        self.t.challenge()
    }
}

/// A committed vector: its columns' codewords and the tree of their rows.
pub struct Committed {
    pub n: u32,
    pub h: u32,
    pub cols: usize,
    pub codewords: Vec<Vec<Gl>>,
    pub tree: Tree,
}

pub fn commit<P: Perm16 + Default>(v: &[Gl], n: u32, h: u32, cols: usize) -> Committed {
    assert!(v.len() == 1 << n && cols << h <= v.len());
    let codewords: Vec<Vec<Gl>> = (0..cols).map(|c| encode(&v[c << h..(c + 1) << h])).collect();
    let tree = row_tree::<P>(&codewords);
    Committed { n, h, cols, codewords, tree }
}

/// The weights committed once: the vector of `R` and its commitment.
pub struct WeightsCommitment {
    pub vector: Vec<Gl>,
    pub com: Committed,
}

impl WeightsCommitment {
    pub fn new<P: Perm16 + Default>(w: &Weights) -> WeightsCommitment {
        let vector = w.vector();
        let l = weights_layout();
        let com = commit::<P>(&vector, l.n, l.h, l.cols);
        WeightsCommitment { vector, com }
    }
    pub fn root(&self) -> Digest {
        self.com.tree.root()
    }
}

pub struct Params {
    /// Queries of each opening: `layout::QUERIES`, but for tamper case 14.
    pub queries: usize,
    /// Whether the prover checks its own work as it goes. Off for the tamper cases, whose proofs are
    /// made from values that do not hold together on purpose.
    pub strict: bool,
    /// `Some((k, mask))` only in the tests of the verifier's two fold checks: in the request's opening the
    /// codeword folded in round `k` is committed and shown with 1 added to each element whose index,
    /// modulo 64, has its bit set in `mask`, and the prover folds on from the true one.
    pub shown: Option<(u32, u64)>,
}

impl Default for Params {
    fn default() -> Self {
        Params { queries: QUERIES, strict: true, shown: None }
    }
}

thread_local! {
    static STRICT: core::cell::Cell<bool> = const { core::cell::Cell::new(true) };
}

/// Turns the prover's checks of its own work on or off on this thread, as `Params::strict` does: for the
/// prover of roadmap item 14 (crates/tensor/full-prove), which calls [`batch`] and [`open`] from its own
/// tamper cases.
pub fn set_strict(on: bool) {
    STRICT.with(|s| s.set(on));
}

/// The prover's check of its own work: a failure is a bug of the prover, unless a tamper case turned
/// the checks off.
fn ensure(ok: bool, what: &str) {
    if !ok && STRICT.with(|s| s.get()) {
        panic!("prover: {what}");
    }
}

pub struct Proof {
    pub words: Vec<u64>,
    pub marks: Vec<(String, usize)>,
    pub c: Digest,
    pub log_t: u32,
    pub log_e: u32,
    /// Wall time of each phase, in the order of [`PHASES`] (the weights' commitment is made before).
    pub times: Vec<(&'static str, Duration)>,
}

impl Proof {
    pub fn bytes(&self) -> Vec<u8> {
        self.words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }
    /// The offset in words of a named place.
    pub fn at(&self, name: &str) -> usize {
        self.marks.iter().find(|m| m.0 == name).unwrap_or_else(|| panic!("no mark {name}")).1
    }
}

/// The lookup argument's tree (`layout::lookup_layout`): each segment's leaves in its place, with its
/// table's tag taken from its denominators (`verifier::tag`), and the padding's numerators 0 and
/// denominators 1. Returns the numerators and the denominators, 2^n of each.
fn tree(wit: &Witness, lay: &Layout<Inst>, gamma: Gl2, delta: Gl2, eps: Gl2) -> (Vec<Gl2>, Vec<Gl2>) {
    let size = 1usize << lay.n;
    let mut tp = vec![Gl2::ZERO; size];
    let mut tq = vec![Gl2::ONE; size];
    let tag_of = |inst: Inst| match inst.table() {
        Table::Range => None,
        table => Some(tag(eps, table)),
    };
    let t = wit.t();
    let n_u = t << F_LOG;
    // Domain U: the relations' own expressions, written in place (each element to its own index).
    {
        let insts = instances();
        let offs: Vec<usize> = insts[..U_INSTANCES].iter().map(|&i| lay.find(i).1).collect();
        let tags: Vec<Option<Gl2>> = insts[..U_INSTANCES].iter().map(|&i| tag_of(i)).collect();
        struct Out(*mut Gl2, *mut Gl2);
        // SAFETY: every element writes only its own index of each segment, the segments do not overlap, and
        // the vectors outlive the loop; no two threads write the same place.
        unsafe impl Sync for Out {}
        unsafe impl Send for Out {}
        let out = Out(tp.as_mut_ptr(), tq.as_mut_ptr());
        let (out, offs, tags) = (&out, &offs, &tags);
        (0..n_u).into_par_iter().with_min_len(PAR).for_each(|x| {
            let mut terms = [Gl2::ZERO; TERMS];
            relations::terms(&wit.upoint(x), gamma, delta, &mut terms);
            for g in 0..U_INSTANCES {
                let q = terms[relations::RELATIONS + 2 * g + 1];
                unsafe {
                    *out.0.add(offs[g] + x) = terms[relations::RELATIONS + 2 * g];
                    *out.1.add(offs[g] + x) = match tags[g] {
                        Some(tg) => q.sub(tg),
                        None => q,
                    };
                }
            }
        });
    }
    let minus_one = Gl2::ONE.neg();
    let small = |v: u64| Gl2::from_base(Gl(v));
    let tuple = |w: Gl2, v: Gl2| gamma.sub(w.add(delta.mul(v)));
    // Each other segment: its numerators and its denominators, before the tag.
    let mut put = |inst: Inst, num: Vec<Gl2>, den: Vec<Gl2>| {
        let (log, off) = lay.find(inst);
        assert!(num.len() == 1 << log && den.len() == 1 << log, "segment {inst:?}");
        tp[off..off + num.len()].copy_from_slice(&num);
        let dst = &mut tq[off..off + den.len()];
        match tag_of(inst) {
            Some(tg) => dst.par_iter_mut().zip(den.par_iter()).with_min_len(PAR).for_each(|(d, v)| *d = v.sub(tg)),
            None => dst.copy_from_slice(&den),
        }
    };
    // Domain A: a + 16383 and 32766 - (a + 16383), width 15.
    for k in 0..2 {
        let q: Vec<Gl2> = wit
            .acol
            .par_iter()
            .map(|c| {
                let c = Gl2::from_base(*c);
                tuple(small(15), if k == 0 { c } else { small(2 * ACT_MAX as u64).sub(c) })
            })
            .collect();
        put(Inst::ARange(k), vec![minus_one; q.len()], q);
    }
    // Domain P: each row's values, compressed.
    let q: Vec<Gl2> = (0..t)
        .map(|tt| {
            let row: [u64; p::COLUMNS] = core::array::from_fn(|c| wit.pcols[c][tt].0);
            gamma.sub(compress(&row, delta))
        })
        .collect();
    put(Inst::PShift, vec![minus_one; t], q);
    // Domain E: the four cells' ranges.
    let esz = 1usize << wit.log_e;
    for c in 0..e::CELLS {
        let q: Vec<Gl2> = wit.ecols[c].iter().map(|v| tuple(small(E_WIDTHS[c]), Gl2::from_base(*v))).collect();
        put(Inst::ERange(c), vec![minus_one; esz], q);
    }
    // The tables.
    let ex: Vec<Gl2> = (0..esz)
        .map(|r| {
            let v = wit.ecols[0][r]
                .add(wit.ecols[1][r].mul(Gl(1 << 16)))
                .add(wit.ecols[2][r].mul(Gl(1 << 32)))
                .add(wit.ecols[3][r].mul(Gl(1 << 48)));
            gamma.sub(Gl2::from_base(v))
        })
        .collect();
    put(Inst::ExcTable, wit.ecols[e::COUNT].iter().map(|v| Gl2::from_base(*v)).collect(), ex);
    let rq: Vec<Gl2> = (0..1usize << RANGE_LOG)
        .into_par_iter()
        .map(|y| {
            let (w, v) = if y == 0 { (0, 0) } else { let w = usize::BITS - 1 - y.leading_zeros(); (w as u64, (y - (1 << w)) as u64) };
            tuple(small(w), small(v))
        })
        .collect();
    put(Inst::RangeTable, wit.count_range.iter().map(|v| Gl2::from_base(*v)).collect(), rq);
    let gq: Vec<Gl2> = (0..1usize << N_GELU_LOG)
        .map(|k| tuple(small(k as u64), Gl2::from_base(Gl::from_i64(wit.gelu[k] as i64))))
        .collect();
    put(Inst::GeluTable, wit.count_gelu.iter().map(|v| Gl2::from_base(*v)).collect(), gq);
    let sq: Vec<Gl2> = (0..1u32 << SHIFT_LOG).map(|s| gamma.sub(compress(&shift_row(s, wit.k), delta))).collect();
    put(Inst::ShiftTable, wit.count_shift.iter().map(|v| Gl2::from_base(*v)).collect(), sq);
    (tp, tq)
}

/// One layer of a fraction tree from the layer below it: node `y` from `y` and `y + half`.
/// The layer above a layer of the lookup argument: entry `y` from entries `y` and `y + half`. Public for
/// the tests of crates/tensor-gpu, which hold the card's code to it.
pub fn up(p: &[Gl2], q: &[Gl2]) -> (Vec<Gl2>, Vec<Gl2>) {
    let half = p.len() / 2;
    let f = |y: usize| (p[y].mul(q[y + half]).add(p[y + half].mul(q[y])), q[y].mul(q[y + half]));
    if half >= PAR {
        (0..half).into_par_iter().map(f).unzip()
    } else {
        (0..half).map(f).unzip()
    }
}

/// A round of a layer of the lookup argument: at x = 0 to 3, the sum over the pairs of the table `eqt` of
/// `eq(x) sum_a (lp[2a] (P0 Q1 + P1 Q0)(x) + lp[2a+1] (Q0 Q1)(x))` over the instances `arr`. Public for the
/// tests of crates/tensor-gpu.
pub fn gkr_round(eqt: &[Gl2], arr: &[[Vec<Gl2>; 4]], lp: &[Gl2]) -> [Gl2; 4] {
    let pairs = eqt.len() / 2;
    let f = |m: usize| -> [Gl2; 4] {
        let e = line::<4>(eqt[2 * m], eqt[2 * m + 1]);
        let mut inner = [Gl2::ZERO; 4];
        for (a, [p0, p1, q0, q1]) in arr.iter().enumerate() {
            let (p0, p1) = (line::<4>(p0[2 * m], p0[2 * m + 1]), line::<4>(p1[2 * m], p1[2 * m + 1]));
            let (q0, q1) = (line::<4>(q0[2 * m], q0[2 * m + 1]), line::<4>(q1[2 * m], q1[2 * m + 1]));
            for x in 0..4 {
                let num = p0[x].mul(q1[x]).add(p1[x].mul(q0[x]));
                inner[x] = inner[x].add(lp[2 * a].mul(num)).add(lp[2 * a + 1].mul(q0[x].mul(q1[x])));
            }
        }
        core::array::from_fn(|x| e[x].mul(inner[x]))
    };
    // The parallel sums here and below join their parts with no zero to start from, so that the count of
    // additions (feature `count`) does not depend on how the threads split the work.
    let add4 = |a: [Gl2; 4], b: [Gl2; 4]| -> [Gl2; 4] { core::array::from_fn(|x| a[x].add(b[x])) };
    if pairs * arr.len() >= PAR / 4 {
        (0..pairs).into_par_iter().with_min_len(64).map(f).reduce_with(add4).unwrap_or([Gl2::ZERO; 4])
    } else {
        (0..pairs).map(f).fold([Gl2::ZERO; 4], add4)
    }
}

/// A round `j` of the zero-check over domain U: at x = 0 to 5, the sum over the pairs of
/// `eq(x) combined(x)`. Before round `F_LOG` the vectors `m` and `b` are over the hidden units and `pp`
/// over the positions; after it `m` and `b` are one value each. Public for the tests of crates/tensor-gpu.
#[allow(clippy::too_many_arguments)]
pub fn zero_round(
    j: usize,
    uu: &[Vec<Gl2>],
    y: &[Gl2],
    eqz: &[Gl2],
    m: &[Gl2],
    b: &[Gl2],
    pp: &[Vec<Gl2>],
    gamma: Gl2,
    delta: Gl2,
    coeff: &[Gl2; TERMS],
) -> [Gl2; 6] {
    let fl = F_LOG as usize;
    let pairs = eqz.len() / 2;
    let f = |mm: usize| -> [Gl2; 6] {
        let (i0, i1) = (2 * mm, 2 * mm + 1);
        let e = line::<6>(eqz[i0], eqz[i1]);
        let us: [[Gl2; 6]; u::COLUMNS] = core::array::from_fn(|c| line::<6>(uu[c][i0], uu[c][i1]));
        let ys = line::<6>(y[i0], y[i1]);
        let (ms, bs, ps): ([Gl2; 6], [Gl2; 6], [[Gl2; 6]; ROW_VALUES]) = if j < fl {
            let ib = fl - j;
            let mi = i0 & ((1 << ib) - 1);
            let pi = i0 >> ib;
            (
                line::<6>(m[mi], m[mi + 1]),
                line::<6>(b[mi], b[mi + 1]),
                core::array::from_fn(|c| [pp[c][pi]; 6]),
            )
        } else {
            ([m[0]; 6], [b[0]; 6], core::array::from_fn(|c| line::<6>(pp[c][i0], pp[c][i1])))
        };
        core::array::from_fn(|x| {
            let pt = UPoint {
                u: core::array::from_fn(|c| us[c][x]),
                y: ys[x],
                m: ms[x],
                b: bs[x],
                p: core::array::from_fn(|c| ps[c][x]),
            };
            e[x].mul(relations::combined(&pt, gamma, delta, coeff))
        })
    };
    let add6 = |a: [Gl2; 6], b: [Gl2; 6]| -> [Gl2; 6] { core::array::from_fn(|x| a[x].add(b[x])) };
    if pairs >= PAR / 8 {
        (0..pairs).into_par_iter().with_min_len(64).map(f).reduce_with(add6).unwrap_or([Gl2::ZERO; 6])
    } else {
        (0..pairs).map(f).fold([Gl2::ZERO; 6], add6)
    }
}

/// The lookup argument's tree, proved layer by layer from its root. Returns the numerator and the
/// denominator of the leaves at their point, the point, and every block of 2^`probe` leaves at the point's
/// low `probe` variables (read off the last layer after its `probe`-th round), which give domain U's
/// segments.
fn gkr<P: Perm16>(cx: &mut Ctx<P>, p: Vec<Gl2>, q: Vec<Gl2>, probe: u32) -> (Gl2, Gl2, Vec<Gl2>, Vec<(Gl2, Gl2)>) {
    let n = p.len().trailing_zeros();
    assert!(p.len() == 1 << n && q.len() == p.len() && 0 < probe && probe < n, "a tree of 2^n leaves");
    // layers[d]: the layer at depth d; the leaves at depth n.
    let mut layers: Vec<(Vec<Gl2>, Vec<Gl2>)> = vec![(Vec::new(), Vec::new()); n as usize + 1];
    layers[n as usize] = (p, q);
    for d in (0..n as usize).rev() {
        layers[d] = up(&layers[d + 1].0, &layers[d + 1].1);
    }
    let (mut pc, mut qc) = (layers[0].0[0], layers[0].1[0]);
    cx.w.gl2(pc);
    cx.w.gl2(qc);
    cx.t.gl2(pc);
    cx.t.gl2(qc);
    let mut r: Vec<Gl2> = Vec::new();
    let mut blocks = Vec::new();
    for k in 0..n {
        let lambda = cx.t.challenge();
        // One instance: the rounds of crates/tensor-gpu's bench, which timed this form (M16).
        let lp = [Gl2::ONE, lambda];
        let mut claim = pc.add(lambda.mul(qc));
        let half = 1usize << k;
        let (lp_, lq_) = core::mem::take(&mut layers[k as usize + 1]);
        let mut arr = vec![[lp_[..half].to_vec(), lp_[half..].to_vec(), lq_[..half].to_vec(), lq_[half..].to_vec()]];
        drop((lp_, lq_));
        let mut eqt = eq_table(&r);
        let mut rho = Vec::with_capacity(k as usize);
        for _ in 0..k {
            let s = gkr_round(&eqt, &arr, &lp);
            ensure(s[0].add(s[1]) == claim, "a round of the lookup argument");
            let ch = cx.round(&s);
            claim = interpolate(&s, ch);
            rho.push(ch);
            eqt = fold(&eqt, ch);
            for v in arr[0].iter_mut() {
                *v = fold(v, ch);
            }
            if k + 1 == n && rho.len() == probe as usize {
                // Block b of the leaves is entry b of the first half's folded vectors, or of the second's.
                let [p0, p1, q0, q1] = &arr[0];
                blocks = p0.iter().chain(p1).copied().zip(q0.iter().chain(q1).copied()).collect();
            }
        }
        let [p0, p1, q0, q1] = [arr[0][0][0], arr[0][1][0], arr[0][2][0], arr[0][3][0]];
        cx.w.mark(format!("gkr.layer{k}.values"));
        for x in [p0, p1, q0, q1] {
            cx.w.gl2(x);
        }
        cx.t.gl2s(&[p0, p1, q0, q1]);
        let mut expected = p0.mul(q1).add(p1.mul(q0)).add(lambda.mul(q0.mul(q1)));
        if k > 0 {
            expected = expected.mul(eq(&r, &rho));
        }
        ensure(claim == expected, "a layer of the lookup argument");
        let beta = cx.t.challenge();
        pc = p0.add(beta.mul(p1.sub(p0)));
        qc = q0.add(beta.mul(q1.sub(q0)));
        r = rho;
        r.push(beta);
    }
    (pc, qc, r, blocks)
}

/// The zero-check over domain U at `z`, its claim the combination of U's leaf claims. Returns its
/// point and the values there.
#[allow(clippy::too_many_arguments)]
fn zero_check<P: Perm16>(
    cx: &mut Ctx<P>,
    wit: &Witness,
    z: &[Gl2],
    gamma: Gl2,
    delta: Gl2,
    coeff: &[Gl2; TERMS],
    mut claim: Gl2,
) -> (Vec<Gl2>, UPoint) {
    let to2 = |v: &[Gl]| -> Vec<Gl2> { v.par_iter().with_min_len(PAR).map(|x| Gl2::from_base(*x)).collect() };
    let mut uu: Vec<Vec<Gl2>> = wit.ucols.iter().map(|c| to2(c)).collect();
    let mut y = to2(&wit.y);
    let mut eqz = eq_table(z);
    let mut m = to2(&wit.m);
    let mut b = to2(&wit.b);
    let mut pp: Vec<Vec<Gl2>> = (1..p::COLUMNS).map(|c| to2(&wit.pcols[c])).collect();
    let n = z.len();
    let fl = F_LOG as usize;
    let mut rho = Vec::with_capacity(n);
    for j in 0..n {
        let s = zero_round(j, &uu, &y, &eqz, &m, &b, &pp, gamma, delta, coeff);
        ensure(s[0].add(s[1]) == claim, "a round of the zero-check");
        cx.w.mark(format!("zero.round{j}"));
        let r = cx.round(&s);
        claim = interpolate(&s, r);
        rho.push(r);
        uu = uu.iter().map(|c| fold(c, r)).collect();
        y = fold(&y, r);
        eqz = fold(&eqz, r);
        if j < fl {
            m = fold(&m, r);
            b = fold(&b, r);
        } else {
            pp = pp.iter().map(|c| fold(c, r)).collect();
        }
    }
    let x = UPoint {
        u: core::array::from_fn(|c| uu[c][0]),
        y: y[0],
        m: m[0],
        b: b[0],
        p: core::array::from_fn(|c| pp[c][0]),
    };
    for v in x.u.iter().chain([&x.y, &x.m, &x.b]).chain(x.p.iter()) {
        cx.w.gl2(*v);
    }
    cx.t.gl2s(&x.u);
    cx.t.gl2(x.y);
    cx.t.gl2(x.m);
    cx.t.gl2(x.b);
    cx.t.gl2s(&x.p);
    ensure(claim == eqz[0].mul(relations::combined(&x, gamma, delta, coeff)), "the zero-check's last round");
    (rho, x)
}

/// The matrix product's sumcheck: `Y(rho_t, rho_i) = sum_j a(rho_t, j) W(rho_i, j)`.
fn product<P: Perm16>(
    cx: &mut Ctx<P>,
    wit: &Witness,
    w: &Weights,
    rho_i: &[Gl2],
    rho_t: &[Gl2],
    mut claim: Gl2,
) -> (Vec<Gl2>, Gl2, Gl2) {
    let dsz = 1usize << D_LOG;
    let et = eq_table(rho_t);
    let ei = eq_table(rho_i);
    let mut av: Vec<Gl2> = (0..dsz)
        .into_par_iter()
        .map(|j| (0..wit.t()).fold(Gl2::ZERO, |acc, tt| acc.add(et[tt].mul_base(wit.a[tt * dsz + j]))))
        .collect();
    let mut wv: Vec<Gl2> = (0..dsz)
        .into_par_iter()
        .map(|j| {
            if j >= D {
                return Gl2::ZERO;
            }
            (0..F).fold(Gl2::ZERO, |acc, i| acc.add(ei[i].mul_base(Gl::from_i64(w.fc_w[i * D + j] as i64))))
        })
        .collect();
    let mut rho = Vec::with_capacity(D_LOG as usize);
    for _ in 0..D_LOG {
        let mut s = [Gl2::ZERO; 3];
        for mm in 0..av.len() / 2 {
            let a = line::<3>(av[2 * mm], av[2 * mm + 1]);
            let b = line::<3>(wv[2 * mm], wv[2 * mm + 1]);
            for x in 0..3 {
                s[x] = s[x].add(a[x].mul(b[x]));
            }
        }
        ensure(s[0].add(s[1]) == claim, "a round of the matrix product");
        let r = cx.round(&s);
        claim = interpolate(&s, r);
        rho.push(r);
        av = fold(&av, r);
        wv = fold(&wv, r);
    }
    let (a_star, w_star) = (av[0], wv[0]);
    cx.w.gl2(a_star);
    cx.w.gl2(w_star);
    cx.t.gl2(a_star);
    cx.t.gl2(w_star);
    ensure(claim == a_star.mul(w_star), "the matrix product's last round");
    (rho, a_star, w_star)
}

/// The claims on one commitment reduced to one point. Public for the prover of roadmap item 14
/// (crates/tensor/full-prove), which batches its claims as this one does.
pub fn batch<P: Perm16>(cx: &mut Ctx<P>, v: &[Gl], n: u32, claims: &[Claim]) -> (Vec<Gl2>, Gl2) {
    let lambda = cx.t.challenge();
    let mut wl = vec![Gl2::ZERO; 1 << n];
    let mut claim = Gl2::ZERO;
    let mut pw = Gl2::ONE;
    let mut cached: Option<(Vec<Gl2>, Vec<Gl2>)> = None;
    for c in claims {
        claim = claim.add(pw.mul(c.value));
        let fresh = match &cached {
            Some((pt, _)) => *pt != c.point,
            None => true,
        };
        if fresh {
            cached = Some((c.point.clone(), eq_table(&c.point)));
        }
        let et = &cached.as_ref().expect("set above").1;
        let dst = &mut wl[c.offset..c.offset + (1 << c.log)];
        dst.par_iter_mut().zip(et.par_iter()).with_min_len(PAR).for_each(|(d, e)| *d = d.add(pw.mul(*e)));
        pw = pw.mul(lambda);
    }
    drop(cached);
    let mut rho = Vec::with_capacity(n as usize);
    let add3 = |a: [Gl2; 3], b: [Gl2; 3]| -> [Gl2; 3] { core::array::from_fn(|x| a[x].add(b[x])) };
    // The first round on the base field's vector.
    let s = (0..v.len() / 2)
        .into_par_iter()
        .with_min_len(PAR)
        .map(|mm| {
            let a = line::<3>(Gl2::from_base(v[2 * mm]), Gl2::from_base(v[2 * mm + 1]));
            let b = line::<3>(wl[2 * mm], wl[2 * mm + 1]);
            core::array::from_fn(|x| a[x].mul(b[x]))
        })
        .reduce_with(add3)
        .unwrap_or([Gl2::ZERO; 3]);
    ensure(s[0].add(s[1]) == claim, "a round of the batching");
    let r = cx.round(&s);
    claim = interpolate(&s, r);
    rho.push(r);
    let mut vv = fold_base(v, r);
    wl = fold(&wl, r);
    for _ in 1..n {
        let s = (0..vv.len() / 2)
            .into_par_iter()
            .with_min_len(PAR)
            .map(|mm| {
                let a = line::<3>(vv[2 * mm], vv[2 * mm + 1]);
                let b = line::<3>(wl[2 * mm], wl[2 * mm + 1]);
                core::array::from_fn(|x| a[x].mul(b[x]))
            })
            .reduce_with(add3)
            .unwrap_or([Gl2::ZERO; 3]);
        ensure(s[0].add(s[1]) == claim, "a round of the batching");
        let r = cx.round(&s);
        claim = interpolate(&s, r);
        rho.push(r);
        vv = fold(&vv, r);
        wl = fold(&wl, r);
    }
    let y = vv[0];
    cx.w.gl2(y);
    cx.t.gl2(y);
    ensure(claim == y.mul(wl[0]), "the batching's last round");
    (rho, y)
}

/// One opening of the BaseFold kind of the committed vector `v` at `point`, value `value`. Public for the
/// prover of roadmap item 14.
#[allow(clippy::too_many_arguments)]
pub fn open<P: Perm16 + Default>(
    cx: &mut Ctx<P>,
    com: &Committed,
    v: &[Gl],
    point: &[Gl2],
    value: Gl2,
    queries: usize,
    name: &str,
    shown: Option<(u32, u64)>,
) {
    let (h, cols) = (com.h, com.cols);
    let nsz = 1usize << h;
    let (low, high) = point.split_at(h as usize);
    let coeff: Vec<Gl2> = (0..cols).map(|c| eq_bits(c, high)).collect();
    let mut g: Vec<Gl2> = (0..nsz)
        .into_par_iter()
        .with_min_len(PAR)
        .map(|x| (0..cols).fold(Gl2::ZERO, |acc, c| acc.add(coeff[c].mul_base(v[(c << h) + x]))))
        .collect();
    let mut layer: Vec<Gl2> = (0..2 * nsz)
        .into_par_iter()
        .with_min_len(PAR)
        .map(|j| (0..cols).fold(Gl2::ZERO, |acc, c| acc.add(coeff[c].mul_base(com.codewords[c][j]))))
        .collect();
    let mut eqt = eq_table(low);
    let mut claim = value;
    let mut rs = Vec::with_capacity(h as usize);
    let mut layers: Vec<Vec<Gl2>> = Vec::with_capacity(h as usize);
    let mut trees: Vec<Tree> = Vec::with_capacity(h as usize);
    let mut changed: Vec<Option<Vec<Gl2>>> = Vec::with_capacity(h as usize);
    let w_inv = root_of_unity(h + 1).inverse();
    let mut wk = w_inv;
    let add3 = |a: [Gl2; 3], b: [Gl2; 3]| -> [Gl2; 3] { core::array::from_fn(|x| a[x].add(b[x])) };
    for k in 0..h {
        let s = (0..g.len() / 2)
            .into_par_iter()
            .with_min_len(PAR)
            .map(|mm| {
                let a = line::<3>(g[2 * mm], g[2 * mm + 1]);
                let b = line::<3>(eqt[2 * mm], eqt[2 * mm + 1]);
                core::array::from_fn(|x| a[x].mul(b[x]))
            })
            .reduce_with(add3)
            .unwrap_or([Gl2::ZERO; 3]);
        ensure(s[0].add(s[1]) == claim, "a round of an opening");
        let r = cx.round(&s);
        claim = interpolate(&s, r);
        rs.push(r);
        g = fold(&g, r);
        eqt = fold(&eqt, r);
        // The codeword folded: position j of the next layer from j and j + half, at y = w_k^-j.
        let half = layer.len() / 2;
        const CH: usize = 1 << 12;
        let mut next = vec![Gl2::ZERO; half];
        let prev = &layer;
        next.par_chunks_mut(CH).enumerate().for_each(|(c, out)| {
            let mut y = wk.pow((c * CH) as u64);
            for (i, o) in out.iter_mut().enumerate() {
                let j = c * CH + i;
                *o = fold_pair(prev[j], prev[j + half], r, y);
                y = y.mul(wk);
            }
        });
        wk = wk.mul(wk);
        if k + 1 < h {
            // `Params::shown`: another codeword than the fold is committed and shown.
            let other: Option<Vec<Gl2>> = shown.filter(|s| s.0 == k).map(|(_, mask)| {
                let moved = |(i, v): (usize, &Gl2)| if mask >> (i % 64) & 1 == 1 { v.add(Gl2::ONE) } else { *v };
                next.iter().enumerate().map(moved).collect()
            });
            let tree = pair_tree::<P>(other.as_ref().unwrap_or(&next));
            let root = tree.root();
            cx.w.digest(&root);
            cx.t.words(&root);
            trees.push(tree);
            changed.push(other);
        }
        layers.push(core::mem::replace(&mut layer, next));
    }
    // `layer` is the last fold: two equal values, the constant.
    let constant = layer[0];
    ensure(layer.len() == 2 && layer[1] == constant && g[0] == constant, "the folded constant");
    cx.w.gl2(constant);
    cx.t.gl2(constant);
    ensure(claim == constant.mul(eq(low, &rs)), "the opening's last round");
    let indices = cx.t.indices(queries, h);
    for (qi, &j) in indices.iter().enumerate() {
        let j = j as usize;
        if qi == 0 {
            cx.w.mark(format!("open.{name}.query0.row"));
        }
        for c in 0..cols {
            cx.w.gl(com.codewords[c][j]);
        }
        for c in 0..cols {
            cx.w.gl(com.codewords[c][j + nsz]);
        }
        if qi == 0 {
            cx.w.mark(format!("open.{name}.query0.path"));
        }
        for d in com.tree.path(1, j) {
            cx.w.digest(&d);
        }
        let mut pos = j;
        for k in 1..h as usize {
            let lk = changed[k - 1].as_ref().unwrap_or(&layers[k]);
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

/// A proof of the slice's statement.
///
/// `r` is the root written into the transcript and `wc` the commitment that R's opening opens; `w` the
/// weights the witness and the claims on R use. `committed` is what the request's commitment holds and
/// `wit` the witness the protocol uses. In an honest proof `r` is `wc`'s root, `w` the weights of `wc`
/// and `committed` is `wit`; the tamper cases 1, 2 and 3 make them differ.
pub fn prove<P: Perm16 + Default + Sync>(
    r: &Digest,
    wc: &WeightsCommitment,
    w: &Weights,
    committed: &Witness,
    wit: &Witness,
    params: &Params,
) -> Proof {
    let mut times = Vec::new();
    let mut clock = Instant::now();
    let mut lap = |name: &'static str, times: &mut Vec<(&'static str, Duration)>| {
        times.push((name, clock.elapsed()));
        clock = Instant::now();
    };
    assert!(committed.log_t == wit.log_t && committed.log_e == wit.log_e, "one layout");
    STRICT.with(|s| s.set(params.strict));
    let (log_t, log_e, k) = (wit.log_t, wit.log_e, wit.k);
    let lay = request_layout(log_t, log_e);
    phase(1);
    let vc = committed.vector();
    let com = commit::<P>(&vc, lay.n, lay.h, lay.cols);
    let c_root = com.tree.root();
    lap(PHASES[1], &mut times);

    let mut cx = Ctx { t: Sponge::new(P::default()), w: Writer::default() };
    // 1. The claim.
    cx.w.u64(VERSION);
    cx.w.u64(log_t as u64);
    cx.w.u64(log_e as u64);
    cx.w.mark("header.queries");
    cx.w.u64(params.queries as u64);
    cx.w.u64(k as u64);
    cx.w.digest(&c_root);
    start(&mut cx.t, log_t, log_e, k, r, &c_root);
    let gamma = cx.t.challenge();
    let delta = cx.t.challenge();
    let eps = cx.t.challenge();

    // 2. The lookup argument: one tree over every lookup and every table.
    phase(3);
    let ll = lookup_layout(log_t, log_e);
    let (tp, tq) = tree(wit, &ll, gamma, delta, eps);
    let m_u = log_t + F_LOG;
    let (_, _, z, blocks) = gkr(&mut cx, tp, tq, m_u);
    let pre = |m: u32| z[..m as usize].to_vec();
    let (z_u, z_a, z_p, z_e) = (pre(m_u), pre(log_t + D_LOG), pre(log_t), pre(log_e));
    let (z_r, z_g, z_s) = (pre(RANGE_LOG), pre(N_GELU_LOG), pre(SHIFT_LOG));
    // Domain U's segments at z_u, without their tags: the claims the zero-check takes over.
    let (pc, qc): (Vec<Gl2>, Vec<Gl2>) = instances()[..U_INSTANCES]
        .iter()
        .map(|&inst| {
            let (p, q) = blocks[ll.find(inst).1 >> m_u];
            match inst.table() {
                Table::Range => (p, q),
                table => (p, q.add(tag(eps, table))),
            }
        })
        .unzip();
    cx.w.mark("lookup.u.values");
    for g in 0..U_INSTANCES {
        cx.w.gl2(pc[g]);
        cx.w.gl2(qc[g]);
    }
    let a_z = mle(&wit.acol, &z_a);
    let p_z: Vec<Gl2> = wit.pcols.iter().map(|c| mle(c, &z_p)).collect();
    let e_z: Vec<Gl2> = wit.ecols.iter().map(|c| mle(c, &z_e)).collect();
    let gelu_vals: Vec<Gl> = w.gelu.iter().map(|&x| Gl::from_i64(x as i64)).collect();
    let (count_range, count_gelu, gelu_z, count_shift) =
        (mle(&wit.count_range, &z_r), mle(&wit.count_gelu, &z_g), mle(&gelu_vals, &z_g), mle(&wit.count_shift, &z_s));
    let tail = [count_range, count_gelu, gelu_z, count_shift];
    cx.w.mark("linear.values");
    for v in [a_z].iter().chain(&p_z).chain(&e_z).chain(&tail) {
        cx.w.gl2(*v);
    }
    for g in 0..U_INSTANCES {
        cx.t.gl2(pc[g]);
        cx.t.gl2(qc[g]);
    }
    cx.t.gl2(a_z);
    cx.t.gl2s(&p_z);
    cx.t.gl2s(&e_z);
    cx.t.gl2s(&tail);
    lap(PHASES[3], &mut times);

    // 3. The zero-check.
    phase(4);
    let mu = cx.t.challenge();
    let mut coeff = [Gl2::ZERO; TERMS];
    let mut pw = Gl2::ONE;
    for c in coeff.iter_mut() {
        *c = pw;
        pw = pw.mul(mu);
    }
    let mut claim = Gl2::ZERO;
    for g in 0..U_INSTANCES {
        claim = claim.add(coeff[relations::RELATIONS + 2 * g].mul(pc[g])).add(coeff[relations::RELATIONS + 2 * g + 1].mul(qc[g]));
    }
    let (rho_u, x) = zero_check(&mut cx, wit, &z_u, gamma, delta, &coeff, claim);
    let rho_i = rho_u[..F_LOG as usize].to_vec();
    let rho_t = rho_u[F_LOG as usize..].to_vec();
    lap(PHASES[4], &mut times);

    // 4. The matrix product.
    phase(5);
    let (rho_j, a_star, w_star) = product(&mut cx, wit, w, &rho_i, &rho_t, x.y);
    lap(PHASES[5], &mut times);

    // 5. The batching: the claims in the verifier's order.
    phase(6);
    let seg = |s: Seg, point: Vec<Gl2>, value: Gl2| {
        let (log, offset) = lay.find(s);
        Claim { log, offset, point, value }
    };
    let small = |v: u64| Gl2::from_base(Gl(v));
    let mut claims_c: Vec<Claim> = Vec::new();
    for c in 0..u::COLUMNS {
        claims_c.push(seg(Seg::U(c), rho_u.clone(), x.u[c]));
    }
    for c in 1..p::COLUMNS {
        claims_c.push(seg(Seg::P(c), rho_t.clone(), x.p[c - 1]));
    }
    for c in 0..p::COLUMNS {
        claims_c.push(seg(Seg::P(c), z_p.clone(), p_z[c]));
    }
    claims_c.push(seg(Seg::A, z_a.clone(), a_z));
    let mut a_point = rho_j.clone();
    a_point.extend_from_slice(&rho_t);
    claims_c.push(seg(Seg::A, a_point, a_star.add(small(ACT_MAX as u64))));
    for c in 0..e::COLUMNS {
        claims_c.push(seg(Seg::E(c), z_e.clone(), e_z[c]));
    }
    claims_c.push(seg(Seg::CountRange, z_r.clone(), count_range));
    claims_c.push(seg(Seg::CountGelu, z_g.clone(), count_gelu));
    claims_c.push(seg(Seg::CountShift, z_s.clone(), count_shift));
    let wl = weights_layout();
    let wseg = |s: WSeg, point: Vec<Gl2>, value: Gl2| {
        let (log, offset) = wl.find(s);
        Claim { log, offset, point, value }
    };
    let mut w_point = rho_j.clone();
    w_point.extend_from_slice(&rho_i);
    let claims_r = vec![
        wseg(WSeg::W, w_point, w_star),
        wseg(WSeg::M, rho_i.clone(), x.m),
        wseg(WSeg::B, rho_i.clone(), x.b),
        wseg(WSeg::Gelu, z_g.clone(), gelu_z),
        wseg(WSeg::K, Vec::new(), small(k as u64)),
    ];
    let vw = wit.vector();
    let (rho_c, y_c) = batch(&mut cx, &vw, lay.n, &claims_c);
    drop(vw);
    let wv = w.vector();
    let (rho_r, y_r) = batch(&mut cx, &wv, wl.n, &claims_r);
    drop(wv);
    lap(PHASES[6], &mut times);

    // 6, 7. The openings.
    phase(7);
    open(&mut cx, &com, &vc, &rho_c, y_c, params.queries, "request", params.shown);
    lap(PHASES[7], &mut times);
    phase(8);
    open(&mut cx, &wc.com, &wc.vector, &rho_r, y_r, params.queries, "weights", None);
    lap(PHASES[8], &mut times);
    phase(0);
    cx.w.mark("end");
    Proof { words: cx.w.words, marks: cx.w.marks, c: c_root, log_t, log_e, times }
}
