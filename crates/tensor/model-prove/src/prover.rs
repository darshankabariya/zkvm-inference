//! The proof of a whole request (tensor-model's statement), step by step in the order of tensor-model's
//! verifier (`verify::verify_circuit`), each step writing what the verifier reads and taking into the
//! transcript what the verifier takes, at the same moment.
//!
//! Before any of it, [`collect`] runs every domain's relations at every index inside its boxes: each must be
//! zero, and each lookup that is used must name a row of its table; it counts the uses of each row and
//! gathers the exceptions. A failure there is a witness that does not hold together: a bug of the witness,
//! not a refusal.
//!
//! **Memory** (milestone M19). The request's cells and the products' outputs are held in a [`Store`], in
//! memory or in files mapped into memory, and read through it; the commitment, the batching and the openings
//! read them a column, or eight, at a time ([`crate::commit`], the trait [`Columns`]), and hold the trees
//! without their leaves and no codeword whole. `R`'s vector is held throughout. A domain's inputs are made
//! from the store when a step needs them, in the base field until their first fold, and dropped after it;
//! one lookup argument's tree at a time.
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use rayon::prelude::*;
use tensor_full::small;
use tensor_full::terms::{compress, delta_powers, Look, Mode, Relations, Shape, Terms, MAX_COMPS};
use tensor_model::circuit::*;
use tensor_model::kinds::Kind;
use tensor_model::draw::challenge;
use tensor_model::verify::{input_value, start, tag_of, VERSION};
use tensor_prove::poly::{mle, PAR};
use tensor_prove::prover::{Ctx, Writer};
use tensor_verify::field::{Gl, Gl2};
use tensor_verify::layout::{Layout, QUERIES, RANGE_LOG};
use tensor_verify::sponge::{Digest, Perm16, Sponge};
use tensor_verify::tables::range_row;

use crate::commit::{commit, Columns, Com, Segments, Whole};
use crate::engine::{ArgIn, Cpu, Engine, Which, ZeroIn};
use crate::product::{box_values, prove_product};
use crate::store::{input, Reader, Store};
use crate::witness::{Prepared, RData, Statement};
use crate::zero::{Data, Input};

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
    let place = |y: usize| {
        map.iter().enumerate().fold(fixed, |acc, (i, a)| match *a {
            At::V(k) => acc | ((y >> (k - lo)) & 1) << i,
            _ => acc,
        })
    };
    let size = 1usize << (hi - lo);
    let idx = if size >= PAR { (0..size).into_par_iter().map(place).collect() } else { (0..size).map(place).collect() };
    (lo, hi, idx)
}

/// Domain `d`'s inputs over their variables: the committed columns read through their maps (summed over the
/// variables summed over), the products' outputs, the public values.
pub fn dense<'a>(circ: &Circuit<Kind>, d: usize, cr: &Reader, wr: &Reader, y: &'a Store, pubs: &Publics) -> Vec<DIn<'a>> {
    dense_of(circ, d, cr, wr, y, pubs, &vec![true; circ.domains[d].inputs.len()])
}

/// [`dense`] of the inputs `need` names; each other input the constant zero (milestone M19: the lookups of a
/// cut domain read a few of its inputs, `tensor_model::circuit::reads`).
pub fn dense_of<'a>(circ: &Circuit<Kind>, d: usize, cr: &Reader, wr: &Reader, y: &'a Store, pubs: &Publics, need: &[bool]) -> Vec<DIn<'a>> {
    let dom = &circ.domains[d];
    assert_eq!(need.len(), dom.inputs.len(), "a need an input");
    dom.inputs
        .iter()
        .zip(need)
        .map(|(s, &nd)| match s {
            _ if !nd => DIn { lo: 0, hi: 0, data: Cow::Owned(vec![Gl::ZERO]) },
            Src::C(c, map) => {
                let (lo, hi, v) = input(cr, *c, map);
                DIn { lo, hi, data: Cow::Owned(v) }
            }
            Src::W(c, map) => {
                let (lo, hi, v) = input(wr, *c, map);
                DIn { lo, hi, data: Cow::Owned(v) }
            }
            Src::Y(p) => {
                assert_eq!(y.seg(*p).len(), 1usize << dom.n, "a product's output over its domain");
                DIn { lo: 0, hi: dom.n, data: Cow::Borrowed(y.seg(*p)) }
            }
            Src::P(p, map) => {
                let (lo, hi, idx) = pub_places(map);
                let m = map.len() as u32;
                let value = |&i: &usize| Gl(p.value(m, i, pubs));
                let data: Vec<Gl> = if idx.len() >= PAR { idx.par_iter().map(value).collect() } else { idx.iter().map(value).collect() };
                DIn { lo, hi, data: Cow::Owned(data) }
            }
        })
        .collect()
}

/// A dense input as the zero-check takes it: in the base field until its first fold.
pub fn based(i: DIn<'_>) -> Input<'_> {
    Input { lo: i.lo, hi: i.hi, data: Data::Base(i.data) }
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
    let at = |y: usize| Gl(dom.is_inside(y << lo, pubs) as u64);
    let size = 1usize << (hi - lo);
    let data: Vec<Gl> = if size >= PAR { (0..size).into_par_iter().map(at).collect() } else { (0..size).map(at).collect() };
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
pub fn collect(circ: &Circuit<Kind>, d: usize, cr: &Reader, wr: &Reader, y: &Store, pubs: &Publics, tables: &Tables, counts: &mut Counts) {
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
/// number of queries of each opening, whether it checks its own work as it goes (off for the tamper cases,
/// whose witnesses do not hold together on purpose), and log2 of the entries of a folded vector the batching
/// holds (milestone M19: above it, its rounds are taken column by column). None of them but the piece and the
/// queries changes the proof.
#[derive(Clone, Copy, Debug)]
pub struct Params {
    pub piece: u32,
    pub queries: usize,
    pub strict: bool,
    pub hold: u32,
}

/// The batching's default: vectors of 2^26 entries of the extension held, 1 GiB each.
pub const HOLD: u32 = 26;

impl Params {
    pub fn new(piece: u32) -> Self {
        Params { piece, queries: QUERIES, strict: true, hold: HOLD }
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

/// The parts of the phases that the prover makes itself on the host, around an engine's passes, as the times
/// name them (milestone M22): each is inside the phase its name begins with. What is left of a phase is the
/// engine's pass and the transcript.
pub const PARTS: [&str; 5] = [
    "lookup arguments: the sides' values",
    "zero-checks: the inputs laid out by the host",
    "zero-checks: the engine's pass",
    "zero-checks: the boxes' values",
    "zero-checks: the prover's own checks",
];

/// The times of [`PARTS`], each added to as the prover goes.
struct Laps(Vec<(&'static str, Duration)>);

impl Laps {
    fn new() -> Self {
        Laps(PARTS.iter().map(|&n| (n, Duration::ZERO)).collect())
    }
    fn add(&mut self, part: usize, from: Instant) {
        self.0[part].1 += from.elapsed();
    }
}

struct Out(*mut Gl2, *mut Gl2);
// SAFETY: every index writes only its own place of each segment, the segments do not overlap, and the
// vectors outlive the loop; no two threads write the same place.
unsafe impl Sync for Out {}
unsafe impl Send for Out {}

/// One lookup argument's tree: each of its lookups at their places (inside the boxes; 0 / 1 outside), the
/// tables' sides if it holds them, the padding's numerators 0 and denominators 1. A domain cut across
/// arguments has its leaves made in each, and only the lookups an argument holds written in it.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tree_leaves(
    circ: &Circuit<Kind>,
    shapes: &[Shape],
    arg: &Arg,
    tree: &Layout<Leaf>,
    cr: &Reader,
    wr: &Reader,
    y: &Store,
    pubs: &Publics,
    gamma: Gl2,
    eps: Gl2,
    dpow: &[Gl2; MAX_COMPS],
) -> (Vec<Gl2>, Vec<Gl2>) {
    let size = 1usize << tree.n;
    let mut tp = vec![Gl2::ZERO; size];
    let mut tq = vec![Gl2::ONE; size];
    let place = |leaf: Leaf| tree.segs.iter().find(|s| s.0 == leaf).map(|s| s.2);
    let mut doms: Vec<usize> = Vec::new();
    for &(d, _) in &arg.looks {
        if doms.last() != Some(&d) {
            doms.push(d);
        }
    }
    let mut reads: Reads<Kind> = Reads::new();
    for d in doms {
        let dom = &circ.domains[d];
        let sh = &shapes[d];
        let offs: Vec<Option<usize>> = (0..sh.tables.len()).map(|l| place(Leaf::Look(d, l))).collect();
        // The inputs that the lookups this argument holds read; the others are not needed for its leaves.
        let need = reads.needs(dom, &offs.iter().map(|o| o.is_some()).collect::<Vec<_>>());
        let inputs = dense_of(circ, d, cr, wr, y, pubs, &need);
        let ins = indicator(dom, pubs);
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
                    if let Some(o) = offs[l] {
                        // SAFETY: see `Out`.
                        unsafe {
                            *out.0.add(o + x) = num;
                            *out.1.add(o + x) = den.sub(tags[l]);
                        }
                    }
                }
            },
        );
    }
    if arg.sides {
        for t in TABLES {
            let off = place(Leaf::Side(t)).expect("a side's segment");
            for (yy, (p, q)) in side_rows(circ, cr, wr, t, gamma, eps, dpow).into_iter().enumerate() {
                tp[off + yy] = p;
                tq[off + yy] = q;
            }
        }
    }
    (tp, tq)
}

/// A table's side in a lookup argument's tree: each row's count and its denominator less the table's tag. Public
/// for the card's leaves (milestone M20), which put them in the card's tree.
#[allow(clippy::too_many_arguments)]
pub fn side_rows(circ: &Circuit<Kind>, cr: &Reader, wr: &Reader, t: Table, gamma: Gl2, eps: Gl2, dpow: &[Gl2; MAX_COMPS]) -> Vec<(Gl2, Gl2)> {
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
    (0..count.len()).into_par_iter().with_min_len(1024).map(|yy| (Gl2::from_base(count[yy]), den(yy).sub(tg))).collect()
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
    y: &Store,
    csrc: &impl Columns,
    com: &Com,
    rsrc: &impl Columns,
    rcom: &Com,
    params: &Params,
) -> Vec<(&'static str, Duration)> {
    prove_circuit_with(cx, circ, pubs, cr, wr, y, csrc, com, rsrc, rcom, &circ.request_layout(), params, &mut Cpu).0
}

/// [`prove_circuit`] with the passes of an engine (milestone M20): the CPU's ([`Cpu`]) or a card's, and the layout
/// `lay_c` the request's vector `csrc` was laid out by (milestone M37: the statement's,
/// [`Circuit::request_layout`], but in a tamper case). Returns the wall time of each phase, and of each of
/// [`PARTS`] (milestone M22).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn prove_circuit_with<P: Perm16 + Default + Sync, E: Engine>(
    cx: &mut Ctx<P>,
    circ: &Circuit<Kind>,
    pubs: &Publics,
    cr: &Reader,
    wr: &Reader,
    y: &Store,
    csrc: &impl Columns,
    com: &Com,
    rsrc: &impl Columns,
    rcom: &Com,
    lay_c: &Layout<usize>,
    params: &Params,
    eng: &mut E,
) -> (Vec<(&'static str, Duration)>, Vec<(&'static str, Duration)>) {
    let strict = params.strict;
    let mut times = Vec::new();
    let mut laps = Laps::new();
    let mut clock = Instant::now();
    let mut lap = |name: &'static str, times: &mut Vec<(&'static str, Duration)>| {
        times.push((name, clock.elapsed()));
        clock = Instant::now();
    };
    crate::commit::grind(cx, "lookups.work");
    let gamma = challenge(&mut cx.t);
    let delta = challenge(&mut cx.t);
    let eps = challenge(&mut cx.t);
    let dpow = delta_powers(delta);

    // 2. The lookup arguments: each one's tree, then the values at their points.
    let shapes = circ.shapes();
    let args = circ.args(&shapes, params.piece).expect("the piece holds every domain's lookups");
    let owner = arg_of(&args, circ.domains.len());
    let mut points: Vec<Vec<Gl2>> = Vec::with_capacity(args.len());
    let mut looks: Vec<Vec<(Gl2, Gl2)>> = shapes.iter().map(|s| vec![(Gl2::ZERO, Gl2::ZERO); s.tables.len()]).collect();
    let mut leaves_time = Duration::ZERO;
    for (a, arg) in args.iter().enumerate() {
        let tree = circ.tree_layout(arg, &shapes);
        let want: Vec<(u32, usize)> = arg.looks.iter().map(|&(d, l)| tree.find(Leaf::Look(d, l))).collect();
        let release = || {
            csrc.release();
            y.release();
        };
        let ai = ArgIn { circ, shapes: &shapes, arg, tree: &tree, cr, wr, y, pubs, gamma, eps, dpow: &dpow, release: &release };
        let (z, got, took) = eng.argument(cx, &format!("gkr{a}"), &ai, &want, strict);
        leaves_time += took;
        for (&(d, l), &(p, q)) in arg.looks.iter().zip(&got) {
            looks[d][l] = (p, q.add(tag_of(eps, shapes[d].tables[l])));
        }
        points.push(z);
    }
    times.push((PHASES[1], leaves_time));
    let sides_arg = args.iter().position(|a| a.sides).expect("an argument holds the sides");
    let t0 = Instant::now();
    let sides = side_values(circ, cr, wr, &points[sides_arg]);
    laps.add(0, t0);
    cx.w.mark("lookup.values");
    for arg in &args {
        for &(d, l) in &arg.looks {
            let (p, q) = looks[d][l];
            cx.w.gl2(p);
            cx.w.gl2(q);
            cx.t.gl2(p);
            cx.t.gl2(q);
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

    // 3. The zero-checks, one a domain, at its argument's point; and one more sumcheck at the point of each
    // further argument holding lookups of a cut domain, of those lookups alone, with the values of the inputs
    // they read (tensor-model's `reads` and `Claims::domain_cut`).
    let mu = challenge(&mut cx.t);
    let mut claims = Claims::new(circ.products.len());
    let held = held_home(&args, &shapes);
    let more = others(&args, circ.domains.len());
    let mut reads: Reads<Kind> = Reads::new();
    for (d, dom) in circ.domains.iter().enumerate() {
        let sh = &shapes[d];
        let mut sums: Vec<(usize, Vec<bool>, bool)> = vec![(owner[d], held[d].clone(), true)];
        for (a, ls) in &more[d] {
            let mut h = vec![false; sh.tables.len()];
            for &l in ls {
                h[l] = true;
            }
            sums.push((*a, h, false));
        }
        for (a, held, main) in sums {
            let z = &points[a][..dom.n as usize];
            let coeff = coefficients(sh, mu, &held, main);
            let outside = Gl2::ONE.sub(dom.inside_at(z, pubs));
            let mut claim = Gl2::ZERO;
            for (l, &k) in sh.at.iter().enumerate() {
                if held[l] {
                    let (p, q) = looks[d][l];
                    let q = q.sub(outside.mul(Gl2::ONE.add(tag_of(eps, sh.tables[l]))));
                    claim = claim.add(coeff[k].mul(p)).add(coeff[k + 1].mul(q));
                }
            }
            let need = if main { vec![true; dom.inputs.len()] } else { reads.needs(dom, &held) };
            assert!(main || !dom.inputs.iter().zip(&need).any(|(s, &n)| n && matches!(s, Src::Y(_))), "prover: a lookup of {} reads a product's output", dom.name);
            // The engine lays the inputs out (`ZeroIn`): the CPU's from the store, a card's from the cells it holds.
            let zi = ZeroIn { circ, d, cr, wr, y, pubs, need: &need };
            cx.w.mark(if main { format!("zero.{d}") } else { format!("cut.{d}.{a}") });
            let t0 = Instant::now();
            let (rho, vals, w, laid) = eng.zero_check(cx, &zi, z, &coeff, gamma, &dpow, claim, strict);
            laps.0[1].1 += laid;
            laps.0[2].1 += t0.elapsed().saturating_sub(laid);
            if strict {
                assert!(w == dom.inside_at(&rho, pubs), "prover: the indicator of {}'s boxes", dom.name);
            }
            let t0 = Instant::now();
            let given: Vec<Vec<Gl2>> = dom
                .inputs
                .iter()
                .zip(&vals)
                .zip(&need)
                .map(|((s, &v), &nd)| match s {
                    _ if !nd => Vec::new(),
                    Src::C(c, map) => eng.box_values(Which::Request, &circ.ccols[*c], &live(&circ.ccols[*c], map), &coords(map, &rho), cr),
                    Src::W(c, map) => eng.box_values(Which::Weights, &circ.wcols[*c], &live(&circ.wcols[*c], map), &coords(map, &rho), wr),
                    Src::Y(_) => vec![v],
                    Src::P(..) => Vec::new(),
                })
                .collect();
            laps.add(3, t0);
            if strict {
                let t0 = Instant::now();
                for (((s, g), &v), &nd) in dom.inputs.iter().zip(&given).zip(&vals).zip(&need) {
                    if nd {
                        assert!(input_value(circ, s, &rho, g, pubs) == v, "prover: an input of {} is not its boxes' values", dom.name);
                    }
                }
                laps.add(4, t0);
            }
            cx.w.mark(if main { format!("zero.{d}.values") } else { format!("cut.{d}.{a}.values") });
            for g in &given {
                for v in g {
                    cx.w.gl2(*v);
                }
                cx.t.gl2s(g);
            }
            if main {
                claims.domain(circ, d, &rho, &given);
            } else {
                claims.domain_cut(circ, d, &rho, &given, &need);
            }
        }
        // The pages of the values read go back once the domain is done (milestone M19).
        csrc.release();
        y.release();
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
    csrc.release();
    lap(PHASES[4], &mut times);

    // 5. The batching: the tables' claims after the domains' and the products'.
    claims.sides(circ, &points[sides_arg], &sides);
    let lay_r = circ.weights_layout();
    let (cp, rp) = (places(lay_c, circ.segs.len()), places(&lay_r, circ.wsegs.len()));
    let (claims_c, claims_r) = claims.placed(&cp, &rp);
    drop(claims);
    cx.w.mark("batch");
    assert!(csrc.n() == lay_c.n && rsrc.n() == lay_r.n, "the vectors of the layouts");
    let (rho_c, y_c) = eng.batch(cx, Which::Request, csrc, &claims_c, strict, params.hold);
    csrc.release();
    cx.w.mark("batch.weights");
    let (rho_r, y_r) = eng.batch(cx, Which::Weights, rsrc, &claims_r, strict, params.hold);
    drop((claims_c, claims_r));
    lap(PHASES[5], &mut times);

    // 6, 7. The openings.
    eng.open(cx, Which::Request, com, csrc, &rho_c, y_c, params.queries, "request", strict);
    csrc.release();
    lap(PHASES[6], &mut times);
    eng.open(cx, Which::Weights, rcom, rsrc, &rho_r, y_r, params.queries, "weights", strict);
    lap(PHASES[7], &mut times);
    cx.w.mark("end");
    (times, laps.0)
}

/// A proof: its words, the named places in it (for the tamper cases), the request's root, the piece, the wall
/// time of each phase, and of each of [`PARTS`] inside them.
pub struct Proof {
    pub words: Vec<u64>,
    pub marks: Vec<(String, usize)>,
    pub c: Digest,
    pub piece: u32,
    pub log_e: u32,
    pub times: Vec<(&'static str, Duration)>,
    pub parts: Vec<(&'static str, Duration)>,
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

/// `R` committed: what `tensor root` gives; from the weights file where `R` is read from it (milestone M30).
pub fn commit_r<P: Perm16 + Default>(rd: &RData) -> Com {
    if let Some(f) = &rd.file {
        return commit::<P>(f);
    }
    let lay = Layout::new(rd.wsegs.iter().enumerate().map(|(i, s)| (i, s.log)).collect());
    commit::<P>(&Whole { v: &rd.laid.vec, h: lay.h, cols: lay.cols })
}

/// The proof of the prepared request `p` against `R`'s values `rd`, committed in `rcom`, `r` written into the
/// transcript as the claim's `R` (`rcom`'s root, but for a tamper case): the header, the transcript's start,
/// then [`prove_circuit`].
pub fn prove<P: Perm16 + Default + Sync>(p: &Prepared<impl Statement>, rd: &RData, rcom: &Com, r: &Digest, params: &Params) -> Proof {
    prove_with::<P, Cpu>(p, rd, rcom, r, params, &mut Cpu)
}

/// [`prove`] with the passes of an engine (milestone M20): the CPU's ([`Cpu`]) or a card's.
pub fn prove_with<P: Perm16 + Default + Sync, E: Engine>(p: &Prepared<impl Statement>, rd: &RData, rcom: &Com, r: &Digest, params: &Params, eng: &mut E) -> Proof {
    prove_laid::<P, E>(p, rd, rcom, r, params, eng, &p.tm.circuit().request_layout())
}

/// [`prove_with`] with the request's cells laid out by `lay`: the statement's layout
/// ([`Circuit::request_layout`], block by block since milestone M37), but in the tamper case of a column of the
/// wrong part ([`crate::tamper`]).
pub fn prove_laid<P: Perm16 + Default + Sync, E: Engine>(
    p: &Prepared<impl Statement>,
    rd: &RData,
    rcom: &Com,
    r: &Digest,
    params: &Params,
    eng: &mut E,
    lay: &Layout<usize>,
) -> Proof {
    let clock = Instant::now();
    let circ = p.tm.circuit();
    let csrc = Segments::new(&p.cells, lay);
    let com = eng.commit::<P>(Which::Request, &csrc);
    csrc.release();
    let c = com.root();
    let commit_time = clock.elapsed();
    let mut cx = Ctx { t: Sponge::new(P::default()), w: Writer::default() };
    let dims = p.tm.dims();
    let log_e = dims.log_e;
    cx.w.u64(VERSION);
    cx.w.u64(log_e as u64);
    cx.w.mark("header.piece");
    cx.w.u64(params.piece as u64);
    cx.w.mark("header.queries");
    cx.w.u64(params.queries as u64);
    cx.w.digest(&c);
    start(&mut cx.t, &p.tm.id(), &dims, params.piece, &p.prompt, &p.reply, &rd.desc_hash, r, &c);
    let tokens = p.tokens();
    let pubs = Publics { input: &tokens, reply: &p.reply };
    let cr = Reader::store(&p.cells, &p.locs);
    let wr = rd.reader();
    let mut times = vec![(PHASES[0], commit_time)];
    let lay_r = circ.weights_layout();
    // `R`'s opening reads its columns laid out, or made from the weights file (milestone M30).
    let (phases, parts) = match &rd.file {
        None => {
            let rsrc = Whole { v: &rd.laid.vec, h: lay_r.h, cols: lay_r.cols };
            prove_circuit_with(&mut cx, circ, &pubs, &cr, &wr, &p.y, &csrc, &com, &rsrc, rcom, lay, params, eng)
        }
        Some(f) => {
            assert_eq!((f.h(), f.cols()), (lay_r.h, lay_r.cols), "R's layout is the statement's");
            prove_circuit_with(&mut cx, circ, &pubs, &cr, &wr, &p.y, &csrc, &com, f, rcom, lay, params, eng)
        }
    };
    times.extend(phases);
    Proof { words: cx.w.words, marks: cx.w.marks, c, piece: params.piece, log_e, times, parts }
}
