//! The proof of a whole request (tensor-model's statement), step by step in the order of tensor-model's
//! verifier (`verify::verify_circuit`), each step writing what the verifier reads and taking into the
//! transcript what the verifier takes, at the same moment.
//!
//! Before any of it, [`collect`] runs every domain's relations at every index inside its boxes: each must be
//! zero, and each lookup that is used must name a row of its table; it counts the uses of each row and
//! gathers the exceptions. A failure there is a witness that does not hold together: a bug of the witness,
//! not a refusal.
//!
//! **Memory.** The request's vector and `R`'s are held throughout, with their trees without the leaves
//! ([`crate::commit`]); a domain's inputs are made from the committed vectors when a step needs them and
//! dropped after it; one lookup argument's tree at a time.
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use rayon::prelude::*;
use tensor_full::small;
use tensor_full::terms::{compress, delta_powers, powers, Look, Mode, Relations, Shape, Terms, MAX_COMPS};
use tensor_model::circuit::*;
use tensor_model::kinds::Kind;
use tensor_model::verify::{input_value, start, tag_of, VERSION};
use tensor_prove::poly::{mle, PAR};
use tensor_prove::prover::{Ctx, Writer};
use tensor_verify::field::{Gl, Gl2};
use tensor_verify::layout::{Layout, QUERIES, RANGE_LOG};
use tensor_verify::sponge::{Digest, Perm16, Sponge};
use tensor_verify::tables::range_row;

use crate::commit::{batch, commit, open, Com};
use crate::gkr::gkr;
use crate::product::{box_values, prove_product};
use crate::store::{input, Reader};
use crate::witness::{Prepared, RData};
use crate::zero::{zero_check, Input};

/// The tables' contents that the prover needs to count and to lay out their sides: `GELU`'s and `EXP`'s
/// entries, as the file has them.
pub struct Tables {
    pub gelu: Vec<Gl>,
    pub exp: Vec<Gl>,
}

/// The uses of each table's rows, the exceptions in the order found, and what does not hold: the first few
/// relations that are not zero and lookups that name no row, each with its domain and index.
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
    /// Counts of tables of 2^`gelu_log` and 2^`exp_log` rows.
    pub fn new(gelu_log: u32, exp_log: u32) -> Self {
        Counts {
            range: vec![0; 1 << RANGE_LOG],
            gelu: vec![0; 1 << gelu_log],
            small: vec![0; 1 << small::SMALL_LOG],
            exp: vec![0; 1 << exp_log],
            exc: Vec::new(),
            problems: Vec::new(),
        }
    }
    fn empty() -> Self {
        Counts { range: Vec::new(), gelu: Vec::new(), small: Vec::new(), exp: Vec::new(), exc: Vec::new(), problems: Vec::new() }
    }
    fn merge(mut self, o: Counts) -> Counts {
        for (a, b) in [(&mut self.range, &o.range), (&mut self.gelu, &o.gelu), (&mut self.small, &o.small), (&mut self.exp, &o.exp)] {
            if a.is_empty() {
                *a = b.clone();
            } else {
                for (x, y) in a.iter_mut().zip(b) {
                    *x += y;
                }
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

/// An input of a domain over its variables `lo..hi`, in the base field.
pub struct DIn<'a> {
    pub lo: u32,
    pub hi: u32,
    pub data: Cow<'a, [Gl]>,
}

/// The variables `lo..hi` of the coordinates a map takes, and for each value of them the index of the map's
/// own variables (the map's bits fixed).
fn pub_places(map: &[At]) -> (u32, u32, Vec<usize>) {
    let vs: Vec<u32> = map.iter().filter_map(|a| if let At::V(k) = *a { Some(k) } else { None }).collect();
    let lo = vs.iter().copied().min().unwrap_or(0);
    let hi = vs.iter().copied().max().map_or(0, |k| k + 1);
    let fixed: usize = map.iter().enumerate().map(|(i, a)| if *a == At::Bit(true) { 1 << i } else { 0 }).sum();
    let idx = (0..1usize << (hi - lo))
        .map(|y| {
            map.iter().enumerate().fold(fixed, |acc, (i, a)| match *a {
                At::V(k) => acc | ((y >> (k - lo)) & 1) << i,
                _ => acc,
            })
        })
        .collect();
    (lo, hi, idx)
}

/// Domain `d`'s inputs over their variables: the committed columns read through their maps (summed over the
/// variables summed over), the products' outputs, the public values.
pub fn dense<'a>(circ: &Circuit<Kind>, d: usize, cr: &Reader, wr: &Reader, y: &'a [Vec<Gl>], pubs: &Publics) -> Vec<DIn<'a>> {
    let dom = &circ.domains[d];
    dom.inputs
        .iter()
        .map(|s| match s {
            Src::C(c, map) => {
                let (lo, hi, v) = input(cr, *c, map);
                DIn { lo, hi, data: Cow::Owned(v) }
            }
            Src::W(c, map) => {
                let (lo, hi, v) = input(wr, *c, map);
                DIn { lo, hi, data: Cow::Owned(v) }
            }
            Src::Y(p) => {
                assert_eq!(y[*p].len(), 1usize << dom.n, "a product's output over its domain");
                DIn { lo: 0, hi: dom.n, data: Cow::Borrowed(&y[*p][..]) }
            }
            Src::P(p, map) => {
                let (lo, hi, idx) = pub_places(map);
                let m = map.len() as u32;
                DIn { lo, hi, data: Cow::Owned(idx.iter().map(|&i| Gl(p.value(m, i, pubs))).collect()) }
            }
        })
        .collect()
}

/// The indicator of domain `d`'s boxes over the variables its factors take, or none when every index is
/// inside.
pub fn indicator(dom: &Domain<Kind>, pubs: &Publics) -> Option<DIn<'static>> {
    if dom.inside.is_empty() {
        return None;
    }
    let vs: Vec<u32> = dom.inside.iter().flat_map(|(_, m)| m.iter().filter_map(|a| if let At::V(k) = *a { Some(k) } else { None })).collect();
    let lo = vs.iter().copied().min().expect("an indicator has variables");
    let hi = vs.iter().copied().max().expect("an indicator has variables") + 1;
    let data: Vec<Gl> = (0..1usize << (hi - lo))
        .map(|y| {
            let x = y << lo;
            Gl(dom.is_inside(x, pubs) as u64)
        })
        .collect();
    Some(DIn { lo, hi, data: Cow::Owned(data) })
}

/// Whether index `x` is inside, from the indicator.
#[inline(always)]
fn inside(ins: &Option<DIn>, x: usize) -> bool {
    match ins {
        None => true,
        Some(i) => i.data[(x >> i.lo) & ((1usize << (i.hi - i.lo)) - 1)] == Gl::ONE,
    }
}

/// The inputs' values at index `x`.
#[inline(always)]
fn values_at(ins: &[DIn], x: usize, out: &mut [Gl2]) {
    for (o, i) in out.iter_mut().zip(ins) {
        *o = Gl2::from_base(i.data[(x >> i.lo) & ((1usize << (i.hi - i.lo)) - 1)]);
    }
}

/// Runs domain `d`'s relations at every index inside its boxes: each must be zero, and each used lookup must
/// name a row of its table. Adds the uses to `counts`, and what does not hold to `counts.problems` (a lookup
/// that names no row is not counted).
#[allow(clippy::too_many_arguments)]
pub fn collect(circ: &Circuit<Kind>, d: usize, cr: &Reader, wr: &Reader, y: &[Vec<Gl>], pubs: &Publics, tables: &Tables, counts: &mut Counts) {
    let dom = &circ.domains[d];
    let inputs = dense(circ, d, cr, wr, y, pubs);
    let ins = indicator(dom, pubs);
    let rows = small::rows();
    let n_in = dom.inputs.len();
    let (gelu_log, exp_log) = (counts.gelu.len().trailing_zeros(), counts.exp.len().trailing_zeros());
    let work = |range: core::ops::Range<usize>| -> Counts {
        let mut c = Counts::new(gelu_log, exp_log);
        let mut v = vec![Gl2::ZERO; n_in];
        let mut rels = Vec::new();
        let mut looks: Vec<Look> = Vec::new();
        for x in range {
            if !inside(&ins, x) {
                continue;
            }
            values_at(&inputs, x, &mut v);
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
    let taken = core::mem::replace(counts, Counts::empty());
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

/// The prover's choices: the piece of its lookup arguments (docs/07-stage4-build-b.md, section 12), the
/// number of queries of each opening, and whether it checks its own work as it goes (off for the tamper
/// cases, whose witnesses do not hold together on purpose).
#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub piece: u32,
    pub queries: usize,
    pub strict: bool,
}

impl Params {
    pub fn new(piece: u32) -> Self {
        Params { piece, queries: QUERIES, strict: true }
    }
}

/// The phases of the prover, as the times name them.
pub const PHASES: [&str; 8] = [
    "commitment of the request",
    "the trees' leaves",
    "lookup arguments",
    "zero-checks",
    "products",
    "batching",
    "opening of the request",
    "opening of R",
];

struct Out(*mut Gl2, *mut Gl2);
// SAFETY: every index writes only its own place of each segment, the segments do not overlap, and the
// vectors outlive the loop; no two threads write the same place.
unsafe impl Sync for Out {}
unsafe impl Send for Out {}

/// One lookup argument's tree: each of its domains' lookups at their places (inside the boxes; 0 / 1
/// outside), the tables' sides if it holds them, the padding's numerators 0 and denominators 1.
#[allow(clippy::too_many_arguments)]
fn tree_leaves(
    circ: &Circuit<Kind>,
    shapes: &[Shape],
    arg: &Arg,
    tree: &Layout<Leaf>,
    cr: &Reader,
    wr: &Reader,
    y: &[Vec<Gl>],
    pubs: &Publics,
    gamma: Gl2,
    eps: Gl2,
    dpow: &[Gl2; MAX_COMPS],
) -> (Vec<Gl2>, Vec<Gl2>) {
    let size = 1usize << tree.n;
    let mut tp = vec![Gl2::ZERO; size];
    let mut tq = vec![Gl2::ONE; size];
    let place = |leaf: Leaf| tree.segs.iter().find(|s| s.0 == leaf).map(|s| s.2).expect("a leaf's segment");
    for &d in &arg.domains {
        let dom = &circ.domains[d];
        let sh = &shapes[d];
        let inputs = dense(circ, d, cr, wr, y, pubs);
        let ins = indicator(dom, pubs);
        let offs: Vec<usize> = (0..sh.tables.len()).map(|l| place(Leaf::Look(d, l))).collect();
        let tags: Vec<Gl2> = sh.tables.iter().map(|&t| tag_of(eps, t)).collect();
        let out = Out(tp.as_mut_ptr(), tq.as_mut_ptr());
        let (out, offs, tags, inputs, ins) = (&out, &offs, &tags, &inputs, &ins);
        let n_in = dom.inputs.len();
        (0..1usize << dom.n).into_par_iter().with_min_len(256).for_each_init(
            || (vec![Gl2::ZERO; n_in], Vec::with_capacity(offs.len())),
            |(v, leaves), x| {
                if !inside(ins, x) {
                    return;
                }
                values_at(inputs, x, v);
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
    if arg.sides {
        for t in TABLES {
            let off = place(Leaf::Side(t));
            let count = cr.seg(circ.ccols[circ.sides.counts[t as usize]].boxes[0].seg);
            let tg = tag_of(eps, t);
            let den = |yy: usize| -> Gl2 {
                match t {
                    Table::Range => {
                        let (w, v) = if yy == 0 {
                            (0, 0)
                        } else {
                            let w = usize::BITS - 1 - yy.leading_zeros();
                            (w as u64, (yy - (1 << w)) as u64)
                        };
                        gamma.sub(Gl2::small(w).add(dpow[1].mul(Gl2::small(v))))
                    }
                    Table::Gelu => gamma.sub(Gl2::small(yy as u64).add(dpow[1].mul_base(wr.get(circ.sides.gelu, yy)))),
                    Table::Exp => gamma.sub(Gl2::small(yy as u64).add(dpow[1].mul_base(wr.get(circ.sides.exp, yy)))),
                    Table::Exc => {
                        let cells: [Gl2; 4] = core::array::from_fn(|k| Gl2::from_base(cr.get(circ.sides.exc[k], yy)));
                        gamma.sub(tensor_full::terms::combine(&cells))
                    }
                    Table::Small => {
                        let r = small::rows()[yy];
                        let comps: [Gl2; small::WIDTH] = core::array::from_fn(|k| Gl2::from_base(Gl(r[k])));
                        gamma.sub(compress(&comps, dpow))
                    }
                }
            };
            let rows: Vec<(Gl2, Gl2)> = (0..count.len()).into_par_iter().with_min_len(1024).map(|yy| (Gl2::from_base(count[yy]), den(yy).sub(tg))).collect();
            for (yy, (p, q)) in rows.into_iter().enumerate() {
                tp[off + yy] = p;
                tq[off + yy] = q;
            }
        }
    }
    (tp, tq)
}

/// The values the proof gives of the tables' sides at the sides' argument's point `z`.
pub fn side_values(circ: &Circuit<Kind>, cr: &Reader, wr: &Reader, z: &[Gl2]) -> SideValues {
    let one = |c: usize| {
        let col = &circ.ccols[c];
        mle(cr.seg(col.boxes[0].seg), &z[..col.n as usize])
    };
    let all = |c: usize| {
        let col = &circ.wcols[c];
        let boxes: Vec<usize> = (0..col.boxes.len()).collect();
        box_values(col, &boxes, &z[..col.n as usize], wr)
    };
    SideValues {
        counts: core::array::from_fn(|k| one(circ.sides.counts[k])),
        gelu: all(circ.sides.gelu),
        exp: all(circ.sides.exp),
        exc: core::array::from_fn(|k| one(circ.sides.exc[k])),
    }
}

/// The proof of `circ` from the point where the transcript has taken the claim (`cx`), to the end. `cvec` and
/// `com` are the request's vector and commitment, `rd` and `rcom` `R`'s. Returns the wall time of each phase.
#[allow(clippy::too_many_arguments)]
pub fn prove_circuit<P: Perm16 + Default + Sync>(
    cx: &mut Ctx<P>,
    circ: &Circuit<Kind>,
    pubs: &Publics,
    cr: &Reader,
    wr: &Reader,
    y: &[Vec<Gl>],
    cvec: &[Gl],
    com: &Com,
    rvec: &[Gl],
    rcom: &Com,
    params: &Params,
) -> Vec<(&'static str, Duration)> {
    let strict = params.strict;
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

    // 2. The lookup arguments: each one's tree, then the values at their points.
    let shapes = circ.shapes();
    let args = circ.args(&shapes, params.piece).expect("the piece holds every domain's lookups");
    let owner = arg_of(&args, circ.domains.len());
    let mut points: Vec<Vec<Gl2>> = Vec::with_capacity(args.len());
    let mut looks: Vec<Vec<(Gl2, Gl2)>> = vec![Vec::new(); circ.domains.len()];
    let mut leaves_time = Duration::ZERO;
    for (a, arg) in args.iter().enumerate() {
        let tree = circ.tree_layout(arg, &shapes);
        let t0 = Instant::now();
        let (tp, tq) = tree_leaves(circ, &shapes, arg, &tree, cr, wr, y, pubs, gamma, eps, &dpow);
        leaves_time += t0.elapsed();
        let mut want = Vec::new();
        for &d in &arg.domains {
            for l in 0..shapes[d].tables.len() {
                want.push(tree.find(Leaf::Look(d, l)));
            }
        }
        let (z, got) = gkr(cx, &format!("gkr{a}"), tp, tq, &want, strict);
        let mut at = 0;
        for &d in &arg.domains {
            looks[d] = shapes[d]
                .tables
                .iter()
                .map(|&t| {
                    let (p, q) = got[at];
                    at += 1;
                    (p, q.add(tag_of(eps, t)))
                })
                .collect();
        }
        points.push(z);
    }
    times.push((PHASES[1], leaves_time));
    let sides_arg = args.iter().position(|a| a.sides).expect("an argument holds the sides");
    let sides = side_values(circ, cr, wr, &points[sides_arg]);
    cx.w.mark("lookup.values");
    for arg in &args {
        for &d in &arg.domains {
            for &(p, q) in &looks[d] {
                cx.w.gl2(p);
                cx.w.gl2(q);
                cx.t.gl2(p);
                cx.t.gl2(q);
            }
        }
        if arg.sides {
            cx.w.mark("lookup.sides");
            let sv = sides.to_vec();
            for v in &sv {
                cx.w.gl2(*v);
            }
            cx.t.gl2s(&sv);
        }
    }
    lap(PHASES[2], &mut times);
    times.last_mut().expect("a phase").1 -= leaves_time;

    // 3. The zero-checks, one a domain, at its argument's point.
    let mu = cx.t.challenge();
    let mut claims = Claims::new(circ.products.len());
    for (d, dom) in circ.domains.iter().enumerate() {
        let sh = &shapes[d];
        let z = &points[owner[d]][..dom.n as usize];
        let coeff = powers(mu, sh.terms);
        let outside = Gl2::ONE.sub(dom.inside_at(z, pubs));
        let mut claim = Gl2::ZERO;
        for (l, &k) in sh.at.iter().enumerate() {
            let (p, q) = looks[d][l];
            let q = q.sub(outside.mul(Gl2::ONE.add(tag_of(eps, sh.tables[l]))));
            claim = claim.add(coeff[k].mul(p)).add(coeff[k + 1].mul(q));
        }
        let ext = |i: &DIn| Input { lo: i.lo, hi: i.hi, data: i.data.par_iter().with_min_len(PAR).map(|&x| Gl2::from_base(x)).collect() };
        let inputs: Vec<Input> = dense(circ, d, cr, wr, y, pubs).iter().map(ext).collect();
        let ins = indicator(dom, pubs).as_ref().map(ext);
        cx.w.mark(format!("zero.{d}"));
        let (rho, vals, w) = zero_check(cx, &dom.kind, dom.degree as usize, z, inputs, ins, &coeff, gamma, &dpow, claim, strict);
        if strict {
            assert!(w == dom.inside_at(&rho, pubs), "prover: the indicator of {}'s boxes", dom.name);
        }
        let given: Vec<Vec<Gl2>> = dom
            .inputs
            .iter()
            .zip(&vals)
            .map(|(s, &v)| match s {
                Src::C(c, map) => box_values(&circ.ccols[*c], &live(&circ.ccols[*c], map), &coords(map, &rho), cr),
                Src::W(c, map) => box_values(&circ.wcols[*c], &live(&circ.wcols[*c], map), &coords(map, &rho), wr),
                Src::Y(_) => vec![v],
                Src::P(..) => Vec::new(),
            })
            .collect();
        if strict {
            for ((s, g), &v) in dom.inputs.iter().zip(&given).zip(&vals) {
                assert!(input_value(circ, s, &rho, g, pubs) == v, "prover: an input of {} is not its boxes' values", dom.name);
            }
        }
        cx.w.mark(format!("zero.{d}.values"));
        for g in &given {
            for v in g {
                cx.w.gl2(*v);
            }
            cx.t.gl2s(g);
        }
        claims.domain(circ, d, &rho, &given);
    }
    lap(PHASES[3], &mut times);

    // 4. The products.
    for (p, prod) in circ.products.iter().enumerate() {
        let (out, yv) = claims.y[p].clone().expect("each product's output is claimed by its domain");
        cx.w.mark(format!("product{p}"));
        let (sb, av, bv) = prove_product(cx, circ, prod, &out, yv, cr, wr, pubs, strict);
        if let Some(m) = cx.w.marks.iter_mut().rev().find(|m| m.0 == "product.values") {
            m.0 = format!("product{p}.values");
        }
        let (s, b) = sb.split_at(prod.k as usize);
        claims.product(circ, p, s, b, &out, &av, &bv);
    }
    lap(PHASES[4], &mut times);

    // 5. The batching: the tables' claims after the domains' and the products'.
    claims.sides(circ, &points[sides_arg], &sides);
    let (lay_c, lay_r) = (circ.request_layout(), circ.weights_layout());
    let (cp, rp) = (places(&lay_c, circ.segs.len()), places(&lay_r, circ.wsegs.len()));
    let (claims_c, claims_r) = claims.placed(&cp, &rp);
    drop(claims);
    cx.w.mark("batch");
    let (rho_c, y_c) = batch(cx, cvec, lay_c.n, &claims_c, strict);
    cx.w.mark("batch.weights");
    let (rho_r, y_r) = batch(cx, rvec, lay_r.n, &claims_r, strict);
    drop((claims_c, claims_r));
    lap(PHASES[5], &mut times);

    // 6, 7. The openings.
    open(cx, com, cvec, &rho_c, y_c, params.queries, "request", strict);
    lap(PHASES[6], &mut times);
    open(cx, rcom, rvec, &rho_r, y_r, params.queries, "weights", strict);
    lap(PHASES[7], &mut times);
    cx.w.mark("end");
    times
}

/// A proof: its words, the named places in it (for the tamper cases), the request's root, the piece, and the
/// wall time of each phase.
pub struct Proof {
    pub words: Vec<u64>,
    pub marks: Vec<(String, usize)>,
    pub c: Digest,
    pub piece: u32,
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

/// `R` committed: what `tensor root` gives.
pub fn commit_r<P: Perm16 + Default>(rd: &RData) -> Com {
    let lay = Layout::new(rd.wsegs.iter().enumerate().map(|(i, s)| (i, s.log)).collect());
    commit::<P>(&rd.laid.vec, &lay)
}

/// The proof of the prepared request `p` against `R`'s values `rd`, committed in `rcom`, `r` written into the
/// transcript as the claim's `R` (`rcom`'s root, but for a tamper case): the header, the transcript's start,
/// then [`prove_circuit`].
pub fn prove<P: Perm16 + Default + Sync>(p: &Prepared, rd: &RData, rcom: &Com, r: &Digest, params: &Params) -> Proof {
    let clock = Instant::now();
    let circ = &p.tm.circuit;
    let lay = circ.request_layout();
    let com = commit::<P>(&p.laid.vec, &lay);
    let c = com.root();
    let commit_time = clock.elapsed();
    let mut cx = Ctx { t: Sponge::new(P::default()), w: Writer::default() };
    let log_e = p.tm.dims.log_e;
    cx.w.u64(VERSION);
    cx.w.u64(log_e as u64);
    cx.w.mark("header.piece");
    cx.w.u64(params.piece as u64);
    cx.w.mark("header.queries");
    cx.w.u64(params.queries as u64);
    cx.w.digest(&c);
    start(&mut cx.t, &p.tm.sizes.id(), &p.tm.dims, params.piece, &p.prompt, &p.reply, r, &c);
    let tokens = p.tokens();
    let pubs = Publics { input: &tokens, reply: &p.reply };
    let cr = Reader::laid(&p.laid, &p.locs);
    let wr = Reader::laid(&rd.laid, &rd.locs);
    let mut times = vec![(PHASES[0], commit_time)];
    times.extend(prove_circuit(&mut cx, circ, &pubs, &cr, &wr, &p.y, &p.laid.vec, &com, &rd.laid.vec, rcom, params));
    Proof { words: cx.w.words, marks: cx.w.marks, c, piece: params.piece, log_e, times }
}
