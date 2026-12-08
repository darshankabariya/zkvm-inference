//! A statement as build B proves it, written as data (docs/07-stage4-build-b.md, sections 2, 3 and 12).
//!
//! **Segments.** Everything the prover commits is one vector of field elements, cut into segments, each a
//! power of two long and aligned to its length (longest first, as in the first slice; `Layout`). The
//! weights' commitment, root `R`, is cut the same way. A segment's index runs over its variables, the
//! lowest first: element `x` of a segment of 2^n is at point `(x_0, ..., x_{n-1})`, `x_k` bit `k` of `x`.
//!
//! **Domains.** A domain is a set of 2^n indices at which the same relations and lookups hold: the
//! elements of one operation (the hidden units of an MLP at every position, say) or its rows (the
//! positions, with each row's values). Its relations read inputs ([`Src`]): its own committed columns,
//! segments over some of its variables (a row's values, which every element of the row reads; a weight,
//! which every position reads), the output of a matrix product (never committed), the sum of a committed
//! segment over some of its variables, and values the verifier computes itself. One zero-check a domain
//! shows that every relation is zero at every index, and that its lookups' leaves are what the lookup
//! argument took (section 4; Q36).
//!
//! **Products.** A product's output `Y` is an input of one domain. That domain's zero-check leaves a claim
//! on `Y` at a point, and Thaler's sumcheck turns it into a claim on each operand ([`Product`]).
//!
//! **Tables.** Five, each with its tag on the denominators (Q35): the table of ranges, `GELU` and `EXP`
//! (values in `R`), the table of exceptions (committed), and the small table the verifier evaluates itself
//! (`crate::small`).
use alloc::vec;
use alloc::vec::Vec;
use tensor_verify::field::{Gl, Gl2, INV2_GL};
use tensor_verify::layout::{Layout, RANGE_LOG};
use tensor_verify::verifier::Claim;

use crate::terms::{shape, Relations, Shape};

/// A committed segment of the request, by its place in [`Circuit::segs`].
pub type Seg = usize;
/// A segment of the weights' commitment, by its place in [`Circuit::wsegs`].
pub type WSeg = usize;

/// The coordinates `lo..hi` of a domain's point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vars {
    pub lo: u32,
    pub hi: u32,
}

pub const fn vars(lo: u32, hi: u32) -> Vars {
    Vars { lo, hi }
}

impl Vars {
    pub const fn len(self) -> u32 {
        self.hi - self.lo
    }
    pub const fn is_empty(self) -> bool {
        self.hi == self.lo
    }
    pub fn of(self, point: &[Gl2]) -> &[Gl2] {
        &point[self.lo as usize..self.hi as usize]
    }
}

/// A value at a domain's index that the verifier computes itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pub {
    /// `[j <= r]` for a pair of positions `(j, r)`: the variables split in two halves, `j` the lower.
    Causal,
    /// `[i < n]` for the index `i` of the variables.
    Below(u64),
}

impl Pub {
    /// The value at index `x` of its `m` variables.
    pub fn value(self, m: u32, x: usize) -> u64 {
        match self {
            Pub::Causal => {
                let h = m / 2;
                let (j, r) = (x & ((1 << h) - 1), x >> h);
                (j <= r) as u64
            }
            Pub::Below(n) => ((x as u64) < n) as u64,
        }
    }

    /// Its multilinear extension at `z`, from the lowest bit up: `[a <= b]` over the bits `0..=k` is
    /// `[a_k < b_k] + [a_k = b_k] [a <= b over 0..k]`.
    pub fn at(self, z: &[Gl2]) -> Gl2 {
        let step = |acc: Gl2, a: Gl2, b: Gl2| {
            let ab = a.mul(b);
            let lt = b.sub(ab);
            let same = ab.double().sub(a).sub(b).add(Gl2::ONE);
            lt.add(same.mul(acc))
        };
        match self {
            Pub::Causal => {
                assert!(z.len() % 2 == 0, "a pair of positions");
                let h = z.len() / 2;
                (0..h).fold(Gl2::ONE, |acc, k| step(acc, z[k], z[h + k]))
            }
            Pub::Below(n) => {
                let m = z.len();
                assert!(n >= 1 && (m >= 64 || n <= 1u64 << m), "[i < n] over {m} variables");
                let top = n - 1;
                (0..m).fold(Gl2::ONE, |acc, k| step(acc, z[k], Gl2::small(top >> k & 1)))
            }
        }
    }
}

/// Where a value that a domain's relations read comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Src {
    /// A committed segment whose variables are the domain's `vars`, in order.
    C(Seg, Vars),
    /// A segment of the weights' commitment whose variables are the domain's `vars`.
    W(WSeg, Vars),
    /// The output of a product, over all the domain's variables.
    Y(usize),
    /// The sum of a committed segment over its low `k` variables; its other variables are the domain's
    /// `vars`. The verifier takes the segment at `(1/2, ..., 1/2)` on the summed ones: the sum is 2^k
    /// times that.
    Sum(Seg, u32, Vars),
    /// A value the verifier computes.
    P(Pub, Vars),
}

#[derive(Clone, Copy, Debug)]
pub struct SegSpec {
    pub name: &'static str,
    pub log: u32,
}

/// A domain: 2^`n` indices, the inputs its relations read, and which relations ([`Relations`]).
pub struct Domain<K> {
    pub name: &'static str,
    pub n: u32,
    /// The degree of its zero-check's round polynomials: one more than the largest degree of a term in
    /// any one variable (the equality polynomial).
    pub degree: u32,
    pub inputs: Vec<Src>,
    pub kind: K,
}

/// A committed segment or a weights' segment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ref {
    C(Seg),
    W(WSeg),
}

/// A group of an operand's variables, low to high.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// The product's summed variables, all of them, in order.
    Sum,
    /// The output's variables both operands share (the heads of attention), in order.
    Batch,
    /// These variables of the output.
    Out(Vars),
}

/// An operand: `sum_c coefficient_c segment_c + offset` over its variables.
#[derive(Clone, Debug)]
pub struct Operand {
    pub parts: Vec<(Ref, i64)>,
    pub offset: i64,
    pub groups: Vec<Group>,
}

impl Operand {
    /// Its variables' values: the summed ones `s`, the shared ones `b`, the output's point `out`.
    pub fn point(&self, s: &[Gl2], b: &[Gl2], out: &[Gl2]) -> Vec<Gl2> {
        let mut p = Vec::new();
        for g in &self.groups {
            match *g {
                Group::Sum => p.extend_from_slice(s),
                Group::Batch => p.extend_from_slice(b),
                Group::Out(v) => p.extend_from_slice(v.of(out)),
            }
        }
        p
    }

    /// Its value from its parts' values.
    pub fn value(&self, parts: &[Gl2]) -> Gl2 {
        let mut acc = Gl2::from_base(Gl::from_i64(self.offset));
        for (&(_, k), v) in self.parts.iter().zip(parts) {
            acc = acc.add(v.mul_base(Gl::from_i64(k)));
        }
        acc
    }
}

/// `Y(out) = sum_{s, b} eq(out_b, b) A(...) B(...)`: `k` summed variables `s`, and the output's batch
/// variables `b` that both operands share, summed against the output's point on them.
#[derive(Clone, Debug)]
pub struct Product {
    pub dom: usize,
    pub k: u32,
    pub batch: Option<Vars>,
    pub a: Operand,
    pub b: Operand,
}

impl Product {
    pub fn nb(&self) -> u32 {
        self.batch.map_or(0, |b| b.len())
    }
    /// The degree of its sumcheck's round polynomials.
    pub fn degree(&self) -> u32 {
        if self.nb() > 0 {
            3
        } else {
            2
        }
    }
}

/// The tables of the lookup argument. A lookup into table `T` and the rows of `T` have `T` times the tag's
/// challenge taken from their denominators.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Table {
    Range = 0,
    Gelu = 1,
    Exc = 2,
    Small = 3,
    Exp = 4,
}

pub const TABLES: [Table; 5] = [Table::Range, Table::Gelu, Table::Exc, Table::Small, Table::Exp];

/// A segment of the lookup argument's tree: the leaves of one lookup of one domain, or a table's side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Leaf {
    Look(usize, usize),
    Side(Table),
}

/// The sides of the five tables.
#[derive(Clone, Debug)]
pub struct Sides {
    /// The committed counts of uses of each table's rows, in the order of [`TABLES`].
    pub counts: [Seg; 5],
    /// The values of `GELU` and of `EXP`, in `R`.
    pub gelu: WSeg,
    pub exp: WSeg,
    /// The four cells of each exception.
    pub exc: [Seg; 4],
}

/// A statement: its segments, domains, products and tables.
pub struct Circuit<K> {
    pub segs: Vec<SegSpec>,
    pub wsegs: Vec<SegSpec>,
    pub domains: Vec<Domain<K>>,
    pub products: Vec<Product>,
    pub sides: Sides,
}

/// Each segment's (log2 of its length, offset) in a layout, by its place.
pub fn places<S: Copy + PartialEq + Ord + core::fmt::Debug + Into<usize>>(lay: &Layout<S>, n: usize) -> Vec<(u32, usize)> {
    let mut out = vec![(0u32, usize::MAX); n];
    for &(s, log, off) in &lay.segs {
        out[s.into()] = (log, off);
    }
    out
}

impl<K: Relations> Circuit<K> {
    pub fn request_layout(&self) -> Layout<Seg> {
        Layout::new(self.segs.iter().enumerate().map(|(i, s)| (i, s.log)).collect())
    }

    pub fn weights_layout(&self) -> Layout<WSeg> {
        Layout::new(self.wsegs.iter().enumerate().map(|(i, s)| (i, s.log)).collect())
    }

    /// Each domain's relations and lookups.
    pub fn shapes(&self) -> Vec<Shape> {
        self.domains.iter().map(|d| shape(&d.kind, d.inputs.len())).collect()
    }

    /// log2 of the rows of a table.
    pub fn table_log(&self, t: Table) -> u32 {
        self.segs[self.sides.counts[t as usize]].log
    }

    /// The lookup argument's tree: every lookup of every domain, then the five tables' sides.
    pub fn tree_layout(&self, shapes: &[Shape]) -> Layout<Leaf> {
        let mut segs = Vec::new();
        for (d, (dom, sh)) in self.domains.iter().zip(shapes).enumerate() {
            for l in 0..sh.tables.len() {
                segs.push((Leaf::Look(d, l), dom.n));
            }
        }
        for t in TABLES {
            segs.push((Leaf::Side(t), self.table_log(t)));
        }
        Layout::new(segs)
    }

    /// Checks that the description holds together: every input within its domain's variables and of its
    /// segment's size, every operand's groups of its segments' size, every product's output an input of
    /// its domain.
    pub fn check(&self) {
        assert_eq!(self.table_log(Table::Range), RANGE_LOG, "the table of ranges has 2^17 rows");
        for d in &self.domains {
            assert!((2..=7).contains(&d.degree), "{}: a degree from 2 to 7", d.name);
            for s in &d.inputs {
                let (log, v) = match *s {
                    Src::C(g, v) => (self.segs[g].log, v),
                    Src::W(g, v) => (self.wsegs[g].log, v),
                    Src::Sum(g, k, v) => (self.segs[g].log - k, v),
                    Src::Y(_) => (d.n, vars(0, d.n)),
                    Src::P(_, v) => (v.len(), v),
                };
                assert!(v.lo <= v.hi && v.hi <= d.n && v.len() == log, "an input of {} fits its domain", d.name);
            }
        }
        for (p, prod) in self.products.iter().enumerate() {
            let d = &self.domains[prod.dom];
            assert_eq!(d.inputs.iter().filter(|s| **s == Src::Y(p)).count(), 1, "product {p} is an input of {}", d.name);
            if let Some(b) = prod.batch {
                assert!(b.hi <= d.n, "the batch variables of product {p} are its domain's");
            }
            for o in [&prod.a, &prod.b] {
                let mut n = 0;
                for g in &o.groups {
                    n += match *g {
                        Group::Sum => prod.k,
                        Group::Batch => prod.nb(),
                        Group::Out(v) => {
                            assert!(v.hi <= d.n, "an output group of product {p} within its domain");
                            v.len()
                        }
                    };
                }
                for &(r, _) in &o.parts {
                    let log = match r {
                        Ref::C(g) => self.segs[g].log,
                        Ref::W(g) => self.wsegs[g].log,
                    };
                    assert_eq!(log, n, "an operand of product {p} into {} has its segments' size", d.name);
                }
            }
        }
    }
}

/// The values a proof gives of the tables' sides at the lookup argument's point: each table's count of
/// uses, the values of `GELU` and of `EXP`, and the four cells of the exceptions.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SideValues {
    pub counts: [Gl2; 5],
    pub gelu: Gl2,
    pub exp: Gl2,
    pub exc: [Gl2; 4],
}

impl SideValues {
    pub const LEN: usize = 11;
    pub fn to_vec(&self) -> Vec<Gl2> {
        let mut v = self.counts.to_vec();
        v.push(self.gelu);
        v.push(self.exp);
        v.extend_from_slice(&self.exc);
        v
    }
    pub fn from_slice(v: &[Gl2]) -> Self {
        SideValues {
            counts: core::array::from_fn(|k| v[k]),
            gelu: v[5],
            exp: v[6],
            exc: core::array::from_fn(|k| v[7 + k]),
        }
    }
}

/// A claim on one of the two commitments, before its segment is placed.
#[derive(Clone, Debug)]
pub struct Pending {
    pub r: Ref,
    pub point: Vec<Gl2>,
    pub value: Gl2,
}

/// The claims a proof leaves on the two commitments, in the order both sides make them, and the claim on
/// each product's output.
#[derive(Clone, Debug, Default)]
pub struct Claims {
    pub list: Vec<Pending>,
    pub y: Vec<Option<(Vec<Gl2>, Gl2)>>,
}

pub fn half() -> Gl2 {
    Gl2::from_base(Gl(INV2_GL))
}

impl Claims {
    pub fn new(products: usize) -> Self {
        Claims { list: Vec::new(), y: vec![None; products] }
    }

    fn push(&mut self, r: Ref, point: Vec<Gl2>, value: Gl2) {
        self.list.push(Pending { r, point, value });
    }

    /// The claims of domain `d`'s zero-check: its inputs' values `vals` at its point `rho`.
    pub fn domain<K>(&mut self, circ: &Circuit<K>, d: usize, rho: &[Gl2], vals: &[Gl2]) {
        for (s, &v) in circ.domains[d].inputs.iter().zip(vals) {
            match *s {
                Src::C(g, x) => self.push(Ref::C(g), x.of(rho).to_vec(), v),
                Src::W(g, x) => self.push(Ref::W(g), x.of(rho).to_vec(), v),
                Src::Y(p) => {
                    assert!(self.y[p].is_none(), "one claim on a product's output");
                    self.y[p] = Some((rho.to_vec(), v));
                }
                Src::Sum(g, k, x) => {
                    let mut point = vec![half(); k as usize];
                    point.extend_from_slice(x.of(rho));
                    self.push(Ref::C(g), point, v.mul(half().pow(k as u64)));
                }
                Src::P(..) => {}
            }
        }
    }

    /// The claims of product `p`'s sumcheck: its parts' values at the point `sb` (summed variables, then
    /// shared ones), its output's point `out`.
    pub fn product<K>(&mut self, circ: &Circuit<K>, p: usize, out: &[Gl2], sb: &[Gl2], av: &[Gl2], bv: &[Gl2]) {
        let prod = &circ.products[p];
        let (s, b) = sb.split_at(prod.k as usize);
        for (o, vals) in [(&prod.a, av), (&prod.b, bv)] {
            let point = o.point(s, b, out);
            for (&(r, _), &v) in o.parts.iter().zip(vals) {
                self.push(r, point.clone(), v);
            }
        }
    }

    /// The claims of the tables' sides at the lookup argument's point `z`.
    pub fn sides<K: Relations>(&mut self, circ: &Circuit<K>, z: &[Gl2], v: &SideValues) {
        for (k, t) in TABLES.iter().enumerate() {
            let log = circ.table_log(*t) as usize;
            self.push(Ref::C(circ.sides.counts[k]), z[..log].to_vec(), v.counts[k]);
        }
        let lg = circ.wsegs[circ.sides.gelu].log as usize;
        self.push(Ref::W(circ.sides.gelu), z[..lg].to_vec(), v.gelu);
        let le = circ.wsegs[circ.sides.exp].log as usize;
        self.push(Ref::W(circ.sides.exp), z[..le].to_vec(), v.exp);
        let lx = circ.segs[circ.sides.exc[0]].log as usize;
        for k in 0..4 {
            self.push(Ref::C(circ.sides.exc[k]), z[..lx].to_vec(), v.exc[k]);
        }
    }

    /// The claims on each commitment, placed: (the request's, `R`'s).
    pub fn placed(&self, c_places: &[(u32, usize)], r_places: &[(u32, usize)]) -> (Vec<Claim>, Vec<Claim>) {
        let (mut c, mut r) = (Vec::new(), Vec::new());
        for x in &self.list {
            let (dst, (log, offset)) = match x.r {
                Ref::C(g) => (&mut c, c_places[g]),
                Ref::W(g) => (&mut r, r_places[g]),
            };
            assert_eq!(x.point.len(), log as usize, "a claim's point has its segment's variables");
            dst.push(Claim { log, offset, point: x.point.clone(), value: x.value });
        }
        (c, r)
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    fn point(seed: u64, n: usize) -> Vec<Gl2> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                Gl2([(s >> 1) % tensor_verify::field::G, (s >> 7) % tensor_verify::field::G])
            })
            .collect()
    }

    #[test]
    fn a_public_value_is_its_own_extension() {
        for (p, m) in [(Pub::Causal, 6u32), (Pub::Causal, 0), (Pub::Below(5), 3), (Pub::Below(8), 3), (Pub::Below(1), 4), (Pub::Below(768), 10)] {
            let z = point(m as u64 + 3, m as usize);
            let direct = (0..1usize << m).fold(Gl2::ZERO, |acc, x| {
                acc.add(tensor_verify::tables::eq_bits(x, &z).mul_base(Gl(p.value(m, x))))
            });
            assert_eq!(p.at(&z), direct, "{p:?} over {m}");
        }
    }
}
