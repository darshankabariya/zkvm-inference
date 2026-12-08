//! The proof of a statement written as tensor-full's `Circuit`, step by step in the order of tensor-full's
//! verifier (`verify::verify_circuit`), each step writing what the verifier reads and taking into the
//! transcript what the verifier takes, at the same moment.
//!
//! Before any of it, [`collect`] runs every domain's relations at every index of the witness: each must be
//! zero, and each lookup that is used must name a row of its table; it counts the uses of each row and
//! gathers the exceptions. A failure there is a witness that does not hold together: a bug of the witness,
//! not a refusal.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use rayon::prelude::*;
use tensor_full::circuit::*;
use tensor_full::small;
use tensor_full::terms::{compress, delta_powers, powers, Look, Mode, Relations, Shape, Terms, MAX_COMPS};
use tensor_full::verify::tag_of;
use tensor_prove::poly::{mle, PAR};
use tensor_prove::prover::{batch, commit, open, Committed, Ctx, Writer};
use tensor_verify::field::{Gl, Gl2};
use tensor_verify::layout::{Layout, RANGE_LOG};
use tensor_verify::sponge::{Digest, Perm16, Sponge};
use tensor_verify::tables::range_row;

use crate::gkr::gkr;
use crate::product::prove_product;
use crate::zero::{zero_check, Input};

/// The committed values: each segment of the request, and each product's output over its domain's indices
/// (never committed).
#[derive(Clone, Default)]
pub struct Data {
    pub segs: Vec<Vec<Gl>>,
    pub y: Vec<Vec<Gl>>,
}

/// Each segment of `R`.
#[derive(Clone, Default)]
pub struct WData {
    pub segs: Vec<Vec<Gl>>,
}

/// A committed vector laid out: each segment at its offset, zero elsewhere.
pub fn vector<S: Copy + PartialEq + Ord + core::fmt::Debug + Into<usize>>(lay: &Layout<S>, segs: &[Vec<Gl>]) -> Vec<Gl> {
    let mut v = vec![Gl::ZERO; 1usize << lay.n];
    for &(s, log, off) in &lay.segs {
        let src = &segs[s.into()];
        assert_eq!(src.len(), 1usize << log, "segment {s:?} has its length");
        v[off..off + src.len()].copy_from_slice(src);
    }
    v
}

/// The values of a domain's input, over the input's variables.
pub enum Vals<'a> {
    Borrowed(&'a [Gl]),
    Owned(Vec<Gl>),
}

impl Vals<'_> {
    pub fn slice(&self) -> &[Gl] {
        match self {
            Vals::Borrowed(s) => s,
            Vals::Owned(v) => v,
        }
    }
}

/// Every input of a domain, over its variables.
pub struct DomInputs<'a> {
    pub list: Vec<(Vars, Vals<'a>)>,
}

/// The sum of a segment over its low `k` variables.
pub fn sum_low(v: &[Gl], k: u32) -> Vec<Gl> {
    v.chunks_exact(1 << k).map(|c| c.iter().fold(Gl::ZERO, |a, &x| a.add(x))).collect()
}

pub fn dom_inputs<'a, K>(circ: &Circuit<K>, d: usize, data: &'a Data, wd: &'a WData) -> DomInputs<'a> {
    let list = circ.domains[d]
        .inputs
        .iter()
        .map(|s| match *s {
            Src::C(g, v) => (v, Vals::Borrowed(&data.segs[g][..])),
            Src::W(g, v) => (v, Vals::Borrowed(&wd.segs[g][..])),
            Src::Y(p) => (vars(0, circ.domains[d].n), Vals::Borrowed(&data.y[p][..])),
            Src::Sum(g, k, v) => (v, Vals::Owned(sum_low(&data.segs[g], k))),
            Src::P(p, v) => (v, Vals::Owned((0..1usize << v.len()).map(|x| Gl(p.value(v.len(), x))).collect())),
        })
        .collect();
    DomInputs { list }
}

impl DomInputs<'_> {
    /// The inputs' values at index `x` of the domain.
    #[inline(always)]
    pub fn at(&self, x: usize, out: &mut [Gl2]) {
        for (o, (v, vals)) in out.iter_mut().zip(&self.list) {
            let s = vals.slice();
            *o = Gl2::from_base(s[(x >> v.lo) & ((1usize << v.len()) - 1)]);
        }
    }
}

/// The tables' contents that the prover needs to count and to lay out their sides.
pub struct Tables {
    pub gelu: Vec<Gl>,
    pub exp: Vec<Gl>,
}

/// The uses of each table's rows, the exceptions in the order found, and what does not hold: the first
/// few relations that are not zero and lookups that name no row, each with its domain and index.
#[derive(Clone, Debug)]
pub struct Counts {
    pub range: Vec<u64>,
    pub gelu: Vec<u64>,
    pub small: Vec<u64>,
    pub exp: Vec<u64>,
    pub exc: Vec<u64>,
    pub problems: Vec<String>,
}

/// The problems a count keeps.
const PROBLEMS: usize = 8;

impl Counts {
    pub fn new(gelu: usize, exp: usize) -> Self {
        Counts {
            range: vec![0; 1 << RANGE_LOG],
            gelu: vec![0; gelu],
            small: vec![0; 1 << small::SMALL_LOG],
            exp: vec![0; exp],
            exc: Vec::new(),
            problems: Vec::new(),
        }
    }
    fn merge(mut self, o: Counts) -> Counts {
        for (a, b) in [(&mut self.range, &o.range), (&mut self.gelu, &o.gelu), (&mut self.small, &o.small), (&mut self.exp, &o.exp)] {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
        }
        self.exc.extend_from_slice(&o.exc);
        for p in o.problems {
            if self.problems.len() < PROBLEMS {
                self.problems.push(p);
            }
        }
        self
    }
    fn problem(&mut self, p: String) {
        if self.problems.len() < PROBLEMS {
            self.problems.push(p);
        }
    }
}

/// Runs domain `d`'s relations at every index: each must be zero, and each used lookup must name a row of its
/// table. Adds the uses to `counts`, and what does not hold to `counts.problems` (a lookup that names no
/// row is not counted).
pub fn collect<K: Relations + Sync>(circ: &Circuit<K>, d: usize, data: &Data, wd: &WData, tables: &Tables, counts: &mut Counts) {
    let dom = &circ.domains[d];
    let inputs = dom_inputs(circ, d, data, wd);
    let rows = small::rows();
    let n_in = dom.inputs.len();
    let gelu_n = counts.gelu.len();
    let exp_n = counts.exp.len();
    let work = |range: core::ops::Range<usize>| -> Counts {
        let mut c = Counts::new(gelu_n, exp_n);
        let mut v = vec![Gl2::ZERO; n_in];
        let mut rels = Vec::new();
        let mut looks: Vec<Look> = Vec::new();
        for x in range {
            inputs.at(x, &mut v);
            rels.clear();
            looks.clear();
            let mut t = Terms::new(Mode::Collect { rels: &mut rels, looks: &mut looks });
            dom.kind.terms(&v, &mut t);
            if let Some(k) = rels.iter().position(|r| !r.is_zero()) {
                c.problem(format!("relation {k} of {} is not zero at index {x}", dom.name));
            }
            for (l, lk) in looks.iter().enumerate() {
                let used = lk.num.neg();
                if used.is_zero() {
                    continue;
                }
                let at = |why: String| format!("lookup {l} of {} at index {x}: {why}", dom.name);
                if used != Gl2::ONE {
                    c.problem(at(format!("numerator {:?}", lk.num)));
                    continue;
                }
                if lk.comps[..lk.len].iter().any(|v| v.0[1] != 0) {
                    c.problem(at("a value outside the base field".into()));
                    continue;
                }
                let comp = |k: usize| lk.comps[k].0[0];
                match lk.table {
                    Table::Range => {
                        let (w, val) = (comp(0), comp(1));
                        if w > 16 || val >> w != 0 {
                            c.problem(at(format!("{val} is not below 2^{w}")));
                            continue;
                        }
                        c.range[range_row(w as u32, val)] += 1;
                    }
                    Table::Gelu | Table::Exp => {
                        let (idx, val) = (comp(0) as usize, lk.comps[1]);
                        let (vals, cnt) = if lk.table == Table::Gelu { (&tables.gelu, &mut c.gelu) } else { (&tables.exp, &mut c.exp) };
                        if idx >= vals.len() || Gl2::from_base(vals[idx]) != val {
                            c.problem(at(format!("({idx}, {}) is not a row of {:?}", val.0[0], lk.table)));
                            continue;
                        }
                        cnt[idx] += 1;
                    }
                    Table::Small => {
                        let row = match comp(0) {
                            small::KIND_SHIFT if comp(1) < small::SHIFTS as u64 => comp(1) as usize,
                            small::KIND_POW4 if comp(1) <= small::H_MAX as u64 => small::SHIFTS as usize + comp(1) as usize,
                            _ => {
                                c.problem(at("not a row of the small table".into()));
                                continue;
                            }
                        };
                        let fits = (0..small::WIDTH).all(|k| Gl2::from_base(Gl(rows[row][k])) == if k < lk.len { lk.comps[k] } else { Gl2::ZERO });
                        if !fits {
                            c.problem(at(format!("not row {row} of the small table")));
                            continue;
                        }
                        c.small[row] += 1;
                    }
                    Table::Exc => {
                        let val = comp(0);
                        if val >> 63 != 0 {
                            c.problem(at(format!("{val} is not below 2^63")));
                            continue;
                        }
                        c.exc.push(val);
                    }
                }
            }
        }
        c
    };
    let size = 1usize << dom.n;
    let chunk = 1usize << 10;
    let found = if size >= PAR {
        (0..size.div_ceil(chunk))
            .into_par_iter()
            .map(|k| work(k * chunk..((k + 1) * chunk).min(size)))
            .reduce_with(Counts::merge)
            .expect("a domain has indices")
    } else {
        work(0..size)
    };
    let taken = core::mem::replace(counts, Counts::new(0, 0));
    *counts = taken.merge(found);
}

/// The table of exceptions from the exceptions found: each value once, in increasing order, with its uses;
/// 2^`log_e` rows, the rest zero. Returns the four cells' columns and the counts.
pub fn exception_table(found: &[u64], log_e: u32) -> ([Vec<Gl>; 4], Vec<Gl>) {
    let mut uses: BTreeMap<u64, u64> = BTreeMap::new();
    for &v in found {
        *uses.entry(v).or_default() += 1;
    }
    let size = 1usize << log_e;
    assert!(uses.len() <= size, "{} exceptions do not fit 2^{log_e} rows", uses.len());
    let mut cells: [Vec<Gl>; 4] = core::array::from_fn(|_| vec![Gl::ZERO; size]);
    let mut count = vec![Gl::ZERO; size];
    for (r, (&v, &n)) in uses.iter().enumerate() {
        for (k, col) in cells.iter_mut().enumerate() {
            col[r] = Gl(v >> (16 * k) & 0xFFFF);
        }
        count[r] = Gl(n);
    }
    (cells, count)
}

/// The number of distinct exceptions.
pub fn distinct(found: &[u64]) -> usize {
    let mut v = found.to_vec();
    v.sort_unstable();
    v.dedup();
    v.len()
}

pub struct Params {
    pub queries: usize,
    /// Whether the prover checks its own work as it goes; off for the tamper cases, whose witnesses do
    /// not hold together on purpose.
    pub strict: bool,
}

impl Default for Params {
    fn default() -> Self {
        Params { queries: tensor_verify::layout::QUERIES, strict: true }
    }
}

/// The phases of the prover, as the times name them.
pub const PHASES: [&str; 7] = [
    "lookup argument",
    "zero-checks",
    "products",
    "batching",
    "opening of the request",
    "opening of R",
    "the tree's leaves",
];

struct Out(*mut Gl2, *mut Gl2);
// SAFETY: every index writes only its own place of each segment, the segments do not overlap, and the
// vectors outlive the loop; no two threads write the same place.
unsafe impl Sync for Out {}
unsafe impl Send for Out {}

/// The lookup argument's tree: each domain's lookups at their places, the tables' sides, the padding's
/// numerators 0 and denominators 1.
#[allow(clippy::too_many_arguments)]
fn tree_leaves<K: Relations + Sync>(
    circ: &Circuit<K>,
    shapes: &[Shape],
    tree: &Layout<Leaf>,
    data: &Data,
    wd: &WData,
    gamma: Gl2,
    eps: Gl2,
    dpow: &[Gl2; MAX_COMPS],
) -> (Vec<Gl2>, Vec<Gl2>) {
    let size = 1usize << tree.n;
    let mut tp = vec![Gl2::ZERO; size];
    let mut tq = vec![Gl2::ONE; size];
    let place = |leaf: Leaf| tree.segs.iter().find(|s| s.0 == leaf).map(|s| s.2).expect("a leaf's segment");
    for (d, dom) in circ.domains.iter().enumerate() {
        let sh = &shapes[d];
        if sh.tables.is_empty() {
            continue;
        }
        let inputs = dom_inputs(circ, d, data, wd);
        let offs: Vec<usize> = (0..sh.tables.len()).map(|l| place(Leaf::Look(d, l))).collect();
        let tags: Vec<Gl2> = sh.tables.iter().map(|&t| tag_of(eps, t)).collect();
        let out = Out(tp.as_mut_ptr(), tq.as_mut_ptr());
        let (out, offs, tags, inputs) = (&out, &offs, &tags, &inputs);
        let n_in = dom.inputs.len();
        (0..1usize << dom.n).into_par_iter().with_min_len(256).for_each_init(
            || (vec![Gl2::ZERO; n_in], Vec::with_capacity(offs.len())),
            |(v, leaves), x| {
                inputs.at(x, v);
                leaves.clear();
                let mut t = Terms::new(Mode::Leaves { gamma, dpow, out: leaves });
                dom.kind.terms(v, &mut t);
                for (l, &(num, den)) in leaves.iter().enumerate() {
                    // SAFETY: see `Out`.
                    unsafe {
                        *out.0.add(offs[l] + x) = num;
                        *out.1.add(offs[l] + x) = den.sub(tags[l]);
                    }
                }
            },
        );
    }
    // The tables' sides.
    for t in TABLES {
        let off = place(Leaf::Side(t));
        let count = &data.segs[circ.sides.counts[t as usize]];
        let tg = tag_of(eps, t);
        let den = |y: usize| -> Gl2 {
            match t {
                Table::Range => {
                    let (w, v) = if y == 0 { (0, 0) } else { let w = usize::BITS - 1 - y.leading_zeros(); (w as u64, (y - (1 << w)) as u64) };
                    gamma.sub(Gl2::small(w).add(dpow[1].mul(Gl2::small(v))))
                }
                Table::Gelu => gamma.sub(Gl2::small(y as u64).add(dpow[1].mul_base(wd.segs[circ.sides.gelu][y]))),
                Table::Exp => gamma.sub(Gl2::small(y as u64).add(dpow[1].mul_base(wd.segs[circ.sides.exp][y]))),
                Table::Exc => {
                    let cells: [Gl2; 4] = core::array::from_fn(|k| Gl2::from_base(data.segs[circ.sides.exc[k]][y]));
                    gamma.sub(tensor_full::terms::combine(&cells))
                }
                Table::Small => {
                    let r = small::rows()[y];
                    let comps: [Gl2; small::WIDTH] = core::array::from_fn(|k| Gl2::from_base(Gl(r[k])));
                    gamma.sub(compress(&comps, dpow))
                }
            }
        };
        let rows: Vec<(Gl2, Gl2)> = (0..count.len()).into_par_iter().with_min_len(1024).map(|y| (Gl2::from_base(count[y]), den(y).sub(tg))).collect();
        for (y, (p, q)) in rows.into_iter().enumerate() {
            tp[off + y] = p;
            tq[off + y] = q;
        }
    }
    (tp, tq)
}

/// The values the proof gives of the tables' sides at the tree's point `z`.
pub fn side_values<K: Relations>(circ: &Circuit<K>, data: &Data, wd: &WData, z: &[Gl2]) -> SideValues {
    let pre = |log: u32| &z[..log as usize];
    let seg = |g: Seg| mle(&data.segs[g], pre(circ.segs[g].log));
    let wseg = |g: WSeg| mle(&wd.segs[g], pre(circ.wsegs[g].log));
    SideValues {
        counts: core::array::from_fn(|k| seg(circ.sides.counts[k])),
        gelu: wseg(circ.sides.gelu),
        exp: wseg(circ.sides.exp),
        exc: core::array::from_fn(|k| seg(circ.sides.exc[k])),
    }
}

/// The proof of `circ` from the point where the transcript has taken the claim (`cx`), to the end. `com` and
/// `cvec` are the request's commitment and vector, `wcom` and `wvec` `R`'s.
#[allow(clippy::too_many_arguments)]
pub fn prove_circuit<K: Relations + Sync, P: Perm16 + Default + Sync>(
    cx: &mut Ctx<P>,
    circ: &Circuit<K>,
    data: &Data,
    wd: &WData,
    com: &Committed,
    cvec: &[Gl],
    wcom: &Committed,
    wvec: &[Gl],
    params: &Params,
) -> Vec<(&'static str, Duration)> {
    let mut times = Vec::new();
    let mut clock = Instant::now();
    let mut lap = |name: &'static str, times: &mut Vec<(&'static str, Duration)>| {
        times.push((name, clock.elapsed()));
        clock = Instant::now();
    };
    let gamma = cx.t.challenge();
    let delta = cx.t.challenge();
    let eps = cx.t.challenge();
    let dpow = delta_powers(delta);

    // 2. The lookup argument.
    let shapes = circ.shapes();
    let tree = circ.tree_layout(&shapes);
    let (tp, tq) = tree_leaves(circ, &shapes, &tree, data, wd, gamma, eps, &dpow);
    lap(PHASES[6], &mut times);
    let mut want = Vec::new();
    for (d, sh) in shapes.iter().enumerate() {
        for l in 0..sh.tables.len() {
            let (_, log, off) = *tree.segs.iter().find(|s| s.0 == Leaf::Look(d, l)).expect("a lookup's segment");
            want.push((log, off));
        }
    }
    let (z, got) = gkr(cx, tp, tq, &want, params.strict);
    let mut looks: Vec<Vec<(Gl2, Gl2)>> = Vec::with_capacity(shapes.len());
    let mut at = 0;
    for sh in &shapes {
        let l: Vec<(Gl2, Gl2)> = sh.tables.iter().map(|&t| {
            let (p, q) = got[at];
            at += 1;
            (p, q.add(tag_of(eps, t)))
        }).collect();
        looks.push(l);
    }
    let sides = side_values(circ, data, wd, &z);
    cx.w.mark("lookup.values");
    for l in &looks {
        for &(p, q) in l {
            cx.w.gl2(p);
            cx.w.gl2(q);
        }
    }
    let sv = sides.to_vec();
    for v in &sv {
        cx.w.gl2(*v);
    }
    for l in &looks {
        for &(p, q) in l {
            cx.t.gl2(p);
            cx.t.gl2(q);
        }
    }
    cx.t.gl2s(&sv);
    lap(PHASES[0], &mut times);

    // 3. The zero-checks.
    let mu = cx.t.challenge();
    let mut claims = Claims::new(circ.products.len());
    for (d, dom) in circ.domains.iter().enumerate() {
        let sh = &shapes[d];
        let coeff = powers(mu, sh.terms);
        let mut claim = Gl2::ZERO;
        for (l, &k) in sh.at.iter().enumerate() {
            claim = claim.add(coeff[k].mul(looks[d][l].0)).add(coeff[k + 1].mul(looks[d][l].1));
        }
        let ins = dom_inputs(circ, d, data, wd);
        let inputs: Vec<Input> = ins
            .list
            .iter()
            .map(|(v, vals)| Input { vars: *v, data: vals.slice().par_iter().with_min_len(PAR).map(|&x| Gl2::from_base(x)).collect() })
            .collect();
        drop(ins);
        cx.w.mark(format!("zero.{}", dom.name));
        let (rho, vals) = zero_check(cx, &dom.kind, dom.degree as usize, &z[..dom.n as usize], inputs, &coeff, gamma, &dpow, claim, params.strict);
        cx.w.mark(format!("zero.{}.values", dom.name));
        for (s, &v) in dom.inputs.iter().zip(&vals) {
            if !matches!(s, Src::P(..)) {
                cx.w.gl2(v);
                cx.t.gl2(v);
            }
        }
        claims.domain(circ, d, &rho, &vals);
    }
    lap(PHASES[1], &mut times);

    // 4. The products.
    let fetch = |r: Ref| -> &[Gl] {
        match r {
            Ref::C(g) => &data.segs[g],
            Ref::W(g) => &wd.segs[g],
        }
    };
    for (p, prod) in circ.products.iter().enumerate() {
        let (out, y) = claims.y[p].clone().expect("each product's output is claimed by its domain");
        cx.w.mark(format!("product{p}"));
        let (sb, av, bv) = prove_product(cx, prod, &out, y, &fetch, params.strict);
        if let Some(m) = cx.w.marks.iter_mut().rev().find(|m| m.0 == "product.values") {
            m.0 = format!("product{p}.values");
        }
        claims.product(circ, p, &out, &sb, &av, &bv);
    }
    lap(PHASES[2], &mut times);

    // 5. The batching.
    claims.sides(circ, &z, &sides);
    let (lay_c, lay_r) = (circ.request_layout(), circ.weights_layout());
    let (cp, rp) = (places(&lay_c, circ.segs.len()), places(&lay_r, circ.wsegs.len()));
    let (claims_c, claims_r) = claims.placed(&cp, &rp);
    cx.w.mark("batch");
    let (rho_c, y_c) = batch(cx, cvec, lay_c.n, &claims_c);
    let (rho_r, y_r) = batch(cx, wvec, lay_r.n, &claims_r);
    lap(PHASES[3], &mut times);

    // 6, 7. The openings.
    open(cx, com, cvec, &rho_c, y_c, params.queries, "request", None);
    lap(PHASES[4], &mut times);
    open(cx, wcom, wvec, &rho_r, y_r, params.queries, "weights", None);
    lap(PHASES[5], &mut times);
    cx.w.mark("end");
    times
}

/// A proof: its words, the named places in it (for the tamper cases), the request's root, its sizes, and
/// the wall time of each phase.
pub struct Proof {
    pub words: Vec<u64>,
    pub marks: Vec<(String, usize)>,
    pub c: Digest,
    pub log_t: u32,
    pub log_e: u32,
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

/// `R` committed: its vector and its commitment.
pub struct RCom {
    pub vector: Vec<Gl>,
    pub com: Committed,
}

impl RCom {
    pub fn new<K: Relations, P: Perm16 + Default>(circ: &Circuit<K>, wd: &WData) -> RCom {
        let lay = circ.weights_layout();
        let vector = vector(&lay, &wd.segs);
        let com = commit::<P>(&vector, lay.n, lay.h, lay.cols);
        RCom { vector, com }
    }
    pub fn root(&self) -> Digest {
        self.com.tree.root()
    }
}

/// The proof of `circ` on the witness `data` and the weights `wd`, committed in `rc`, under the identifier
/// `id` and the sizes `params` (`tensor_full::verify::start`): the header, then [`prove_circuit`]. `r` is
/// the root written into the transcript (`rc`'s, but for a tamper case).
#[allow(clippy::too_many_arguments)]
pub fn prove<K: Relations + Sync, P: Perm16 + Default + Sync>(
    circ: &Circuit<K>,
    id: &[u8],
    sizes: &[u64],
    log_t: u32,
    log_e: u32,
    data: &Data,
    wd: &WData,
    r: &Digest,
    rc: &RCom,
    params: &Params,
) -> Proof {
    tensor_prove::prover::set_strict(params.strict);
    let clock = Instant::now();
    let lay = circ.request_layout();
    let cvec = vector(&lay, &data.segs);
    let com = commit::<P>(&cvec, lay.n, lay.h, lay.cols);
    let c = com.tree.root();
    let commit_time = clock.elapsed();
    let mut cx = Ctx { t: Sponge::new(P::default()), w: Writer::default() };
    cx.w.u64(tensor_full::verify::VERSION);
    cx.w.u64(log_t as u64);
    cx.w.u64(log_e as u64);
    cx.w.mark("header.queries");
    cx.w.u64(params.queries as u64);
    cx.w.digest(&c);
    tensor_full::verify::start(&mut cx.t, id, sizes, r, &c);
    let mut times = vec![("commitment of the request", commit_time)];
    times.extend(prove_circuit(&mut cx, circ, data, wd, &com, &cvec, &rc.com, &rc.vector, params));
    tensor_prove::prover::set_strict(true);
    Proof { words: cx.w.words, marks: cx.w.marks, c, log_t, log_e, times }
}
