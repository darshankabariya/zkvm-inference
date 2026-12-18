//! A statement of build B with boxes, written as data (docs/07-stage4-build-b.md, sections 2, 3 and 12): what
//! tensor-full's `circuit` describes for one block, with the sides that are not powers of two cut into boxes
//! (section 3, "Packing"; Q32) and with several lookup arguments laid out from the proof's piece (section 12,
//! "The piece of an argument").
//!
//! **Columns and boxes.** A column holds the values of one quantity over 2^n places, its variables lowest
//! first, and is zero outside its boxes. A box is a segment of a commitment ([`Bx`]): some of the column's
//! variables are the segment's, in order, and each of the others is fixed to a bit. A side of 768 entries is
//! two boxes (512 + 256), the vocabulary of 50,257 six ([`side_boxes`]). Only the boxes are committed. A
//! column's value at a point is the sum over its boxes of the box's selector (the product, over its fixed
//! variables, of the coordinate or one less it) times the box's value at its own variables, so a proof gives
//! one value a box and the verifier adds them up.
//!
//! **Domains.** A domain is 2^n indices at which the same relations and lookups hold. Where its sides are cut
//! into boxes, its relations need to hold only inside them: its zero-check multiplies every term by the
//! indicator that an index is inside ([`Domain::inside`], a product of values the verifier computes), so that
//! the places outside, where every column is zero, need no relation. Each lookup of a domain is a segment of
//! 2^n leaves of its argument's tree, over all the domain's indices: an index outside the boxes has the leaf
//! 0 / 1, which adds nothing to the sum of the fractions, and the verifier takes that leaf's part out of the
//! values the proof gives before it starts the domain's zero-check.
//!
//! **Inputs.** A domain's relations read columns at a map of its variables ([`At`]: a coordinate of the
//! domain's point, a fixed bit, or a variable summed over), the output of a product (never committed), and
//! values the verifier computes itself ([`Pub`]). The proof gives the value of each box that the map's fixed
//! bits leave possible ([`live`]).
//!
//! **Products.** `Y(out) = sum_{s, b} eq(out at batch, b) A(...) B(...)`: each variable of an operand takes a
//! summed coordinate `s`, a shared one `b`, a coordinate of the output's point, or a fixed bit ([`Slot`]). An
//! operand is a sum of columns and a constant, or a value the verifier computes (the tokens' indicators, the
//! shift of positions).
//!
//! **Lookup arguments.** The domains, in order, are laid into arguments of at most 2^`piece` leaves, a domain
//! whole in one ([`Circuit::args`]); the tables' sides go into the last. Each argument is one tree of
//! fractions checked by GKR with its own point (Q35's form, one tree an argument), and the fractions of all
//! the arguments must sum to zero.
use alloc::vec;
use alloc::vec::Vec;
pub use tensor_full::circuit::{Table, TABLES};
use tensor_full::terms::{delta_powers, powers, shape, Mode, Relations, Shape, Terms};
use tensor_verify::field::{Gl, Gl2, INV2_GL};
use tensor_verify::layout::{Layout, RANGE_LOG};
use tensor_verify::verifier::Claim;

pub use crate::pubs::{List, Pub, Publics};

pub fn half() -> Gl2 {
    Gl2::from_base(Gl(INV2_GL))
}

/// Where a variable of a column or of a public value takes its coordinate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// Coordinate `k` of the domain's point.
    V(u32),
    /// A fixed bit.
    Bit(bool),
    /// Summed over: the input is the sum over this variable's two values.
    Half,
}

/// The coordinates `lo..hi` of the domain's point, in order.
pub fn span(lo: u32, hi: u32) -> Vec<At> {
    (lo..hi).map(At::V).collect()
}

/// `n` variables summed over.
pub fn halves(n: u32) -> Vec<At> {
    vec![At::Half; n as usize]
}

/// `n` variables fixed to the bits of `v`, the lowest first.
pub fn bits(v: usize, n: u32) -> Vec<At> {
    (0..n).map(|k| At::Bit(v >> k & 1 == 1)).collect()
}

/// The coordinates a map takes from the point `x`: one half for a variable summed over.
pub fn coords(map: &[At], x: &[Gl2]) -> Vec<Gl2> {
    map.iter()
        .map(|a| match *a {
            At::V(k) => x[k as usize],
            At::Bit(b) => Gl2::small(b as u64),
            At::Half => half(),
        })
        .collect()
}

/// 2^(the variables summed over): an input summed over `h` variables is 2^h times its value at one half.
pub fn sum_factor(map: &[At]) -> Gl2 {
    let n = map.iter().filter(|a| **a == At::Half).count();
    Gl2::small(1u64 << n)
}

#[derive(Clone, Copy, Debug)]
pub struct SegSpec {
    pub name: &'static str,
    pub log: u32,
}

/// A box of a column: its segment, the column's variables that are the segment's (lowest first), and the
/// column's other variables, each fixed to a bit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bx {
    pub seg: usize,
    pub vars: Vec<u32>,
    pub fixed: Vec<(u32, bool)>,
}

/// A column of 2^`n` places, zero outside its boxes.
#[derive(Clone, Debug)]
pub struct Col {
    pub name: &'static str,
    pub n: u32,
    pub boxes: Vec<Bx>,
}

/// `prod_k (x_k or 1 - x_k)` over the fixed variables `(k, bit)`.
pub fn selector(fixed: &[(u32, bool)], x: &[Gl2]) -> Gl2 {
    fixed.iter().fold(Gl2::ONE, |acc, &(k, b)| {
        let xk = x[k as usize];
        acc.mul(if b { xk } else { Gl2::ONE.sub(xk) })
    })
}

impl Col {
    /// Box `b`'s point: `x` at its variables.
    pub fn box_point(&self, b: usize, x: &[Gl2]) -> Vec<Gl2> {
        self.boxes[b].vars.iter().map(|&k| x[k as usize]).collect()
    }

    /// The box and the place in its segment of the column's place `i`, if `i` is in a box.
    pub fn locate(&self, i: usize) -> Option<(usize, usize)> {
        for (b, bx) in self.boxes.iter().enumerate() {
            if bx.fixed.iter().all(|&(k, bit)| (i >> k & 1 == 1) == bit) {
                let mut at = 0usize;
                for (p, &k) in bx.vars.iter().enumerate() {
                    at |= (i >> k & 1) << p;
                }
                return Some((b, at));
            }
        }
        None
    }

    /// The column's place of entry `at` of box `b`'s segment.
    pub fn place(&self, b: usize, at: usize) -> usize {
        let bx = &self.boxes[b];
        let mut i = 0usize;
        for (p, &k) in bx.vars.iter().enumerate() {
            i |= (at >> p & 1) << k;
        }
        for &(k, bit) in &bx.fixed {
            i |= (bit as usize) << k;
        }
        i
    }
}

/// The boxes of `col` whose fixed variables the bits that a map fixes (one entry a variable of the column)
/// leave possible: the boxes the proof gives a value of.
pub fn live_by(col: &Col, fixed_by_map: &[Option<bool>]) -> Vec<usize> {
    (0..col.boxes.len())
        .filter(|&b| col.boxes[b].fixed.iter().all(|&(k, bit)| fixed_by_map[k as usize].map_or(true, |m| m == bit)))
        .collect()
}

/// [`live_by`] for a map of a domain's variables.
pub fn live(col: &Col, map: &[At]) -> Vec<usize> {
    let f: Vec<Option<bool>> = map.iter().map(|a| if let At::Bit(b) = *a { Some(b) } else { None }).collect();
    live_by(col, &f)
}

/// The value of `col` at `x` from the values `vals` of its boxes `boxes`.
pub fn col_value(col: &Col, boxes: &[usize], x: &[Gl2], vals: &[Gl2]) -> Gl2 {
    assert_eq!(boxes.len(), vals.len(), "a value a live box");
    let mut acc = Gl2::ZERO;
    for (&b, &v) in boxes.iter().zip(vals) {
        acc = acc.add(selector(&col.boxes[b].fixed, x).mul(v));
    }
    acc
}

/// Where a domain's inputs come from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Src {
    /// A committed column, its variables mapped.
    C(usize, Vec<At>),
    /// A column of the weights.
    W(usize, Vec<At>),
    /// The output of a product, over all the domain's variables.
    Y(usize),
    /// A value the verifier computes, its variables mapped.
    P(Pub, Vec<At>),
}

/// A domain: 2^`n` indices, the indicator of its boxes (a product of values the verifier computes; empty
/// when every index is inside), the inputs its relations read, and which relations.
pub struct Domain<K> {
    pub name: &'static str,
    pub n: u32,
    /// The degree of its zero-check's round polynomials: one more than the largest degree, in any one
    /// variable, of a term times the indicator of the boxes.
    pub degree: u32,
    pub inputs: Vec<Src>,
    pub kind: K,
    pub inside: Vec<(Pub, Vec<At>)>,
}

impl<K> Domain<K> {
    /// The indicator of its boxes at `x`.
    pub fn inside_at(&self, x: &[Gl2], p: &Publics) -> Gl2 {
        self.inside.iter().fold(Gl2::ONE, |acc, (q, map)| acc.mul(q.at(&coords(map, x), p)))
    }

    /// Whether index `x` is inside its boxes.
    pub fn is_inside(&self, x: usize, p: &Publics) -> bool {
        self.inside.iter().all(|(q, map)| {
            let mut i = 0usize;
            for (k, a) in map.iter().enumerate() {
                let bit = match *a {
                    At::V(v) => x >> v & 1 == 1,
                    At::Bit(b) => b,
                    At::Half => panic!("an indicator is not summed"),
                };
                i |= (bit as usize) << k;
            }
            q.value(map.len() as u32, i, p) == 1
        })
    }
}

/// A committed column or a column of the weights.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ref {
    C(usize),
    W(usize),
}

/// Where a variable of an operand takes its coordinate: a summed variable, a shared one, the output's point,
/// a fixed bit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    S(u32),
    B(u32),
    O(u32),
    Bit(bool),
}

pub fn slots_s(lo: u32, hi: u32) -> Vec<Slot> {
    (lo..hi).map(Slot::S).collect()
}
pub fn slots_b(lo: u32, hi: u32) -> Vec<Slot> {
    (lo..hi).map(Slot::B).collect()
}
pub fn slots_o(lo: u32, hi: u32) -> Vec<Slot> {
    (lo..hi).map(Slot::O).collect()
}
pub fn slots_bits(v: usize, n: u32) -> Vec<Slot> {
    (0..n).map(|k| Slot::Bit(v >> k & 1 == 1)).collect()
}

/// An operand: `sum_c coefficient_c column_c + offset`, or a value the verifier computes; its variables'
/// slots.
#[derive(Clone, Debug)]
pub enum Opd {
    Cols { parts: Vec<(Ref, i64)>, offset: i64, slots: Vec<Slot> },
    Pub { p: Pub, slots: Vec<Slot> },
}

impl Opd {
    pub fn slots(&self) -> &[Slot] {
        match self {
            Opd::Cols { slots, .. } | Opd::Pub { slots, .. } => slots,
        }
    }

    /// Its variables' coordinates: the summed ones `s`, the shared ones `b`, the output's point `out`.
    pub fn point(&self, s: &[Gl2], b: &[Gl2], out: &[Gl2]) -> Vec<Gl2> {
        self.slots()
            .iter()
            .map(|sl| match *sl {
                Slot::S(k) => s[k as usize],
                Slot::B(k) => b[k as usize],
                Slot::O(k) => out[k as usize],
                Slot::Bit(x) => Gl2::small(x as u64),
            })
            .collect()
    }

    /// The bit each of its variables is fixed to, if any.
    pub fn fixed(&self) -> Vec<Option<bool>> {
        self.slots().iter().map(|s| if let Slot::Bit(b) = *s { Some(b) } else { None }).collect()
    }
}

/// `Y(out) = sum_{s, b} eq(out at batch, b) A(...) B(...)`: `k` summed variables, and the output's variables
/// `batch` that both operands share.
#[derive(Clone, Debug)]
pub struct Product {
    pub dom: usize,
    pub k: u32,
    pub batch: Vec<u32>,
    pub a: Opd,
    pub b: Opd,
}

impl Product {
    pub fn nb(&self) -> u32 {
        self.batch.len() as u32
    }
    /// The degree of its sumcheck's round polynomials.
    pub fn degree(&self) -> u32 {
        if self.batch.is_empty() {
            2
        } else {
            3
        }
    }
}

/// A segment of an argument's tree: the leaves of one lookup of one domain, or a table's side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Leaf {
    Look(usize, usize),
    Side(Table),
}

/// The tables' sides: the committed counts of uses of each table's rows, in the order of [`TABLES`]; the
/// columns of `GELU` and of `EXP` in `R`; the four cells of each exception.
#[derive(Clone, Debug)]
pub struct Sides {
    pub counts: [usize; 5],
    pub gelu: usize,
    pub exp: usize,
    pub exc: [usize; 4],
}

/// A lookup argument: the domains whose zero-check runs at its point, the lookups it holds, each `(domain,
/// lookup)` in order, and whether it holds the tables' sides. A domain's lookups are all in its own argument
/// unless they are more than a piece holds; then they are cut across arguments of their own (milestone M19),
/// and the domain has one more sumcheck at the point of each argument after its own ([`others`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Arg {
    pub domains: Vec<usize>,
    pub looks: Vec<(usize, usize)>,
    pub sides: bool,
}

/// The largest piece a proof may name (docs/07-stage4-build-b.md, section 3).
pub const PIECE_MAX: u32 = 28;

/// A statement.
pub struct Circuit<K> {
    pub segs: Vec<SegSpec>,
    /// The first segment of each part of the request's commitment, in the order made ([`crate::layout`], milestone
    /// M37): the embedding's, each block's, the head's, the exceptions' and the counts'.
    pub parts: Vec<usize>,
    pub wsegs: Vec<SegSpec>,
    pub ccols: Vec<Col>,
    pub wcols: Vec<Col>,
    pub domains: Vec<Domain<K>>,
    pub products: Vec<Product>,
    pub sides: Sides,
}

/// The coefficients of a domain's terms in one of its sumchecks, the powers of `mu`: in its zero-check
/// (`relations`), its relations' and those of the lookups its own argument holds; in one more sumcheck of a
/// cut domain, only those of the lookups that argument holds (`held`). The others are zero.
pub fn coefficients(sh: &Shape, mu: Gl2, held: &[bool], relations: bool) -> Vec<Gl2> {
    let mut c = powers(mu, sh.terms);
    let mut look = vec![false; sh.terms];
    for (l, &k) in sh.at.iter().enumerate() {
        look[k] = true;
        look[k + 1] = true;
        if !held[l] {
            c[k] = Gl2::ZERO;
            c[k + 1] = Gl2::ZERO;
        }
    }
    if !relations {
        for (k, x) in c.iter_mut().enumerate() {
            if !look[k] {
                *x = Gl2::ZERO;
            }
        }
    }
    c
}

/// Which inputs each lookup of a domain of kind `kind` reads (milestone M19): `out[l][i]` is whether lookup
/// `l`'s numerator or denominator changes when input `i` alone changes, at fixed values that are not challenges
/// (a sequence of xorshift's, both coordinates of the extension). One more sumcheck of a cut domain gives the
/// values of the inputs its lookups read and of no other ([`needs`]): another input's value changes nothing
/// it checks. A lookup that read an input whose change left its leaf the same at these values would make the
/// honest proofs of cut domains fail, not pass; the tests of crates/tensor/model-prove prove such domains.
pub fn reads<K: Relations>(kind: &K, inputs: usize) -> Vec<Vec<bool>> {
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut word = move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        Gl::from_u64(x).0
    };
    let mut next = move || Gl2([word(), word()]);
    let gamma = next();
    let dpow = delta_powers(next());
    let v: Vec<Gl2> = (0..inputs).map(|_| next()).collect();
    let leaves = |v: &[Gl2]| {
        let mut out = Vec::new();
        let mut t = Terms::new(Mode::Leaves { gamma, dpow: &dpow, out: &mut out });
        kind.terms(v, &mut t);
        out
    };
    let base = leaves(&v);
    let mut out = vec![vec![false; inputs]; base.len()];
    for i in 0..inputs {
        let mut w = v.clone();
        w[i] = w[i].add(next());
        for (l, leaf) in leaves(&w).iter().enumerate() {
            if *leaf != base[l] {
                out[l][i] = true;
            }
        }
    }
    out
}

/// The inputs that the lookups `held` read, of [`reads`].
pub fn needs(reads: &[Vec<bool>], held: &[bool], inputs: usize) -> Vec<bool> {
    let mut out = vec![false; inputs];
    for (r, _) in reads.iter().zip(held).filter(|(_, &h)| h) {
        for (o, &x) in out.iter_mut().zip(r) {
            *o |= x;
        }
    }
    out
}

/// [`reads`] of each kind met, found once a kind.
pub struct Reads<K> {
    seen: Vec<(K, usize, Vec<Vec<bool>>)>,
}

impl<K: Relations + Copy + PartialEq> Reads<K> {
    pub fn new() -> Self {
        Reads { seen: Vec::new() }
    }

    /// The inputs of domain `dom` that its lookups `held` read.
    pub fn needs(&mut self, dom: &Domain<K>, held: &[bool]) -> Vec<bool> {
        let n = dom.inputs.len();
        let at = match self.seen.iter().position(|s| s.0 == dom.kind && s.1 == n) {
            Some(at) => at,
            None => {
                self.seen.push((dom.kind, n, reads(&dom.kind, n)));
                self.seen.len() - 1
            }
        };
        needs(&self.seen[at].2, held, n)
    }
}

impl<K: Relations + Copy + PartialEq> Default for Reads<K> {
    fn default() -> Self {
        Self::new()
    }
}

/// Each segment's (log2 of its length, offset) in a layout, by its place.
pub fn places(lay: &Layout<usize>, n: usize) -> Vec<(u32, usize)> {
    let mut out = vec![(0u32, usize::MAX); n];
    for &(s, log, off) in &lay.segs {
        out[s] = (log, off);
    }
    out
}

/// The argument each domain is in: the one at whose point its zero-check runs.
pub fn arg_of(args: &[Arg], n_domains: usize) -> Vec<usize> {
    let mut out = vec![usize::MAX; n_domains];
    for (a, arg) in args.iter().enumerate() {
        for &d in &arg.domains {
            out[d] = a;
        }
    }
    out
}

/// For each domain, the arguments after its own that hold lookups of it, each with the lookups it holds:
/// empty unless the domain was cut.
pub fn others(args: &[Arg], n_domains: usize) -> Vec<Vec<(usize, Vec<usize>)>> {
    let home = arg_of(args, n_domains);
    let mut out: Vec<Vec<(usize, Vec<usize>)>> = vec![Vec::new(); n_domains];
    for (a, arg) in args.iter().enumerate() {
        for &(d, l) in &arg.looks {
            if a == home[d] {
                continue;
            }
            match out[d].last_mut() {
                Some((b, ls)) if *b == a => ls.push(l),
                _ => out[d].push((a, vec![l])),
            }
        }
    }
    out
}

/// Of each lookup of each domain, whether its own argument holds it.
pub fn held_home(args: &[Arg], shapes: &[Shape]) -> Vec<Vec<bool>> {
    let home = arg_of(args, shapes.len());
    let mut out: Vec<Vec<bool>> = shapes.iter().map(|s| vec![false; s.tables.len()]).collect();
    for (a, arg) in args.iter().enumerate() {
        for &(d, l) in &arg.looks {
            if a == home[d] {
                out[d][l] = true;
            }
        }
    }
    out
}

impl<K: Relations> Circuit<K> {
    /// The request's layout, block by block ([`crate::layout::request`], milestone M37).
    pub fn request_layout(&self) -> Layout<usize> {
        crate::layout::request(&self.segs, &self.parts)
    }

    pub fn weights_layout(&self) -> Layout<usize> {
        Layout::new(self.wsegs.iter().enumerate().map(|(i, s)| (i, s.log)).collect())
    }

    /// Each domain's relations and lookups.
    pub fn shapes(&self) -> Vec<Shape> {
        self.domains.iter().map(|d| shape(&d.kind, d.inputs.len())).collect()
    }

    /// log2 of the rows of a table.
    pub fn table_log(&self, t: Table) -> u32 {
        self.ccols[self.sides.counts[t as usize]].n
    }

    /// The leaves of the tables' sides.
    pub fn sides_size(&self) -> u64 {
        TABLES.iter().map(|&t| 1u64 << self.table_log(t)).sum()
    }

    /// The leaves of every lookup of domain `d`.
    pub fn leaves_of(&self, shapes: &[Shape], d: usize) -> u64 {
        (shapes[d].tables.len() as u64) << self.domains[d].n
    }

    /// The lookup arguments for a piece of 2^`piece` leaves: the domains in order, each whole in one argument,
    /// a new argument begun where the next domain's leaves would take the current one over the piece; a domain
    /// whose leaves are more than the piece begins an argument and its lookups fill it and the next ones, one
    /// lookup at a time (milestone M19); the tables' sides in the last argument, or in one of their own where
    /// they do not fit. The sides are the same whatever the model and the request ([`Circuit::sides_size`]),
    /// so the piece does not bound them: an argument of the sides alone may be more than a piece below them
    /// (milestone M19; until then such a piece was refused). `None` if one lookup's leaves are more than the
    /// piece, or the piece is above 2^28.
    pub fn args(&self, shapes: &[Shape], piece: u32) -> Option<Vec<Arg>> {
        if piece > PIECE_MAX {
            return None;
        }
        let cap = 1u64 << piece;
        let mut out: Vec<Arg> = vec![Arg::default()];
        let mut used = 0u64;
        for d in 0..self.domains.len() {
            let one = 1u64 << self.domains[d].n;
            let lookups = shapes[d].tables.len();
            if lookups > 0 && one > cap {
                return None;
            }
            let size = self.leaves_of(shapes, d);
            if used > 0 && used + size > cap {
                out.push(Arg::default());
                used = 0;
            }
            out.last_mut().expect("an argument").domains.push(d);
            for l in 0..lookups {
                if used + one > cap {
                    out.push(Arg::default());
                    used = 0;
                }
                used += one;
                out.last_mut().expect("an argument").looks.push((d, l));
            }
        }
        let sides = self.sides_size();
        if used > 0 && used + sides > cap {
            out.push(Arg::default());
        }
        out.last_mut().expect("an argument").sides = true;
        Some(out)
    }

    /// An argument's tree: each of its lookups, then the tables' sides if it holds them; at least two leaves.
    pub fn tree_layout(&self, arg: &Arg, _shapes: &[Shape]) -> Layout<Leaf> {
        let mut segs = Vec::new();
        for &(d, l) in &arg.looks {
            segs.push((Leaf::Look(d, l), self.domains[d].n));
        }
        if arg.sides {
            for t in TABLES {
                segs.push((Leaf::Side(t), self.table_log(t)));
            }
        }
        let mut lay = Layout::new(segs);
        if lay.n == 0 {
            lay.n = 1;
        }
        lay
    }

    pub fn col(&self, r: Ref) -> &Col {
        match r {
            Ref::C(c) => &self.ccols[c],
            Ref::W(c) => &self.wcols[c],
        }
    }

    /// The boxes an input's values are given of.
    pub fn input_boxes(&self, s: &Src) -> Vec<usize> {
        match s {
            Src::C(c, m) => live(&self.ccols[*c], m),
            Src::W(c, m) => live(&self.wcols[*c], m),
            Src::Y(_) | Src::P(..) => Vec::new(),
        }
    }

    /// The boxes of each part of an operand that the proof gives values of.
    pub fn opd_boxes(&self, o: &Opd) -> Vec<Vec<usize>> {
        match o {
            Opd::Cols { parts, .. } => parts.iter().map(|&(r, _)| live_by(self.col(r), &o.fixed())).collect(),
            Opd::Pub { .. } => Vec::new(),
        }
    }

    /// The numbers of boxes of `GELU` and of `EXP`, whose values the proof gives with the tables' sides.
    pub fn side_len(&self) -> (usize, usize) {
        (self.wcols[self.sides.gelu].boxes.len(), self.wcols[self.sides.exp].boxes.len())
    }

    /// Checks that the description holds together: each box within its column and of its segment's size;
    /// each input of its column's size, within its domain, over neighbouring variables of its domain in
    /// increasing order; each product's output an input of its domain once; each operand's slots of its
    /// columns' size; every domain with a lookup.
    pub fn check(&self) {
        for (cols, segs) in [(&self.ccols, &self.segs), (&self.wcols, &self.wsegs)] {
            for c in cols.iter() {
                assert!(!c.boxes.is_empty(), "{} has a box", c.name);
                for bx in &c.boxes {
                    assert_eq!(segs[bx.seg].log as usize, bx.vars.len(), "a box of {} has its segment's size", c.name);
                    let mut seen = vec![false; c.n as usize];
                    for &k in bx.vars.iter().chain(bx.fixed.iter().map(|(k, _)| k)) {
                        assert!(k < c.n && !seen[k as usize], "a variable of {} once in each box", c.name);
                        seen[k as usize] = true;
                    }
                    assert!(seen.iter().all(|&s| s), "every variable of {} in each box", c.name);
                    assert!(bx.vars.windows(2).all(|w| w[0] < w[1]), "a box's variables in order");
                }
            }
        }
        assert_eq!(self.table_log(Table::Range), RANGE_LOG, "the table of ranges has 2^17 rows");
        let shapes = self.shapes();
        for (d, dom) in self.domains.iter().enumerate() {
            assert!((2..=7).contains(&dom.degree), "{}: a degree from 2 to 7", dom.name);
            assert!(!shapes[d].tables.is_empty(), "{}: a lookup", dom.name);
            // The indicator's factors over disjoint variables, each once: their product is then the multilinear
            // extension of the indicator, which the verifier evaluates as that product (`Domain::inside_at`).
            let mut seen = vec![false; dom.n as usize];
            for (_, map) in &dom.inside {
                for a in map {
                    let k = match *a {
                        At::V(k) if k < dom.n => k,
                        _ => panic!("{}: an indicator over its variables", dom.name),
                    };
                    assert!(!seen[k as usize], "{}: the indicator's factors over disjoint variables", dom.name);
                    seen[k as usize] = true;
                }
            }
            for s in &dom.inputs {
                let (n, map) = match s {
                    Src::C(c, m) => (self.ccols[*c].n, m),
                    Src::W(c, m) => (self.wcols[*c].n, m),
                    Src::Y(p) => {
                        assert_eq!(self.products[*p].dom, d, "product {p} is an input of its domain");
                        continue;
                    }
                    Src::P(_, m) => (m.len() as u32, m),
                };
                assert_eq!(map.len(), n as usize, "an input of {} maps each of its variables", dom.name);
                let vs: Vec<u32> = map.iter().filter_map(|a| if let At::V(k) = *a { Some(k) } else { None }).collect();
                assert!(vs.iter().all(|&k| k < dom.n), "an input of {} within its variables", dom.name);
                assert!(vs.windows(2).all(|w| w[1] == w[0] + 1), "an input of {} over neighbouring variables, in order", dom.name);
                if matches!(s, Src::P(..)) {
                    assert!(!map.contains(&At::Half), "a public input of {} is not summed", dom.name);
                }
            }
        }
        for (p, prod) in self.products.iter().enumerate() {
            let d = &self.domains[prod.dom];
            assert_eq!(d.inputs.iter().filter(|s| **s == Src::Y(p)).count(), 1, "product {p} is an input of {}", d.name);
            for &v in &prod.batch {
                assert!(v < d.n, "the batch variables of product {p} are its domain's");
            }
            for o in [&prod.a, &prod.b] {
                for sl in o.slots() {
                    match *sl {
                        Slot::S(k) => assert!(k < prod.k, "a summed slot of product {p}"),
                        Slot::B(k) => assert!(k < prod.nb(), "a shared slot of product {p}"),
                        Slot::O(k) => assert!(k < d.n, "an output slot of product {p}"),
                        Slot::Bit(_) => {}
                    }
                }
                if let Opd::Cols { parts, .. } = o {
                    for &(r, _) in parts {
                        assert_eq!(self.col(r).n as usize, o.slots().len(), "an operand of product {p} has its columns' size");
                    }
                }
            }
        }
    }
}

/// The values a proof gives of the tables' sides at their argument's point.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SideValues {
    pub counts: [Gl2; 5],
    pub gelu: Vec<Gl2>,
    pub exp: Vec<Gl2>,
    pub exc: [Gl2; 4],
}

impl SideValues {
    pub fn to_vec(&self) -> Vec<Gl2> {
        let mut v = self.counts.to_vec();
        v.extend_from_slice(&self.gelu);
        v.extend_from_slice(&self.exp);
        v.extend_from_slice(&self.exc);
        v
    }
    pub fn from_slice(v: &[Gl2], gelu: usize, exp: usize) -> Self {
        assert_eq!(v.len(), 5 + gelu + exp + 4);
        SideValues {
            counts: core::array::from_fn(|k| v[k]),
            gelu: v[5..5 + gelu].to_vec(),
            exp: v[5 + gelu..5 + gelu + exp].to_vec(),
            exc: core::array::from_fn(|k| v[5 + gelu + exp + k]),
        }
    }
}

/// A claim on a segment of one of the two commitments, before it is placed.
#[derive(Clone, Debug)]
pub struct Pending {
    pub c: bool,
    pub seg: usize,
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

impl Claims {
    pub fn new(products: usize) -> Self {
        Claims { list: Vec::new(), y: vec![None; products] }
    }

    /// The values `vals` of a column's boxes `boxes` at the column's coordinates `x`: a claim a box.
    pub fn col(&mut self, c: bool, col: &Col, boxes: &[usize], x: &[Gl2], vals: &[Gl2]) {
        assert_eq!(boxes.len(), vals.len(), "a value a box");
        for (&b, &v) in boxes.iter().zip(vals) {
            self.list.push(Pending { c, seg: col.boxes[b].seg, point: col.box_point(b, x), value: v });
        }
    }

    /// The claims of a domain's zero-check at its point `rho`: its inputs' boxes' values `vals` (as the proof
    /// gives them, in order; one value for a product's output, none for a public input).
    pub fn domain<K: Relations>(&mut self, circ: &Circuit<K>, d: usize, rho: &[Gl2], vals: &[Vec<Gl2>]) {
        for (s, v) in circ.domains[d].inputs.iter().zip(vals) {
            match s {
                Src::C(c, map) => self.col(true, &circ.ccols[*c], &live(&circ.ccols[*c], map), &coords(map, rho), v),
                Src::W(c, map) => self.col(false, &circ.wcols[*c], &live(&circ.wcols[*c], map), &coords(map, rho), v),
                Src::Y(p) => {
                    assert!(self.y[*p].is_none(), "one claim on a product's output");
                    self.y[*p] = Some((rho.to_vec(), v[0]));
                }
                Src::P(..) => {}
            }
        }
    }

    /// The claims of one more sumcheck of a cut domain (milestone M19): the boxes' values at its point of the
    /// inputs its lookups read (`need`, of [`needs`]). Never a product's output: no lookup reads one (gpt2's
    /// test `no_lookup_reads_a_products_output`; the verifier refuses a statement where one does), so the
    /// output keeps its one claim.
    pub fn domain_cut<K: Relations>(&mut self, circ: &Circuit<K>, d: usize, rho: &[Gl2], vals: &[Vec<Gl2>], need: &[bool]) {
        for ((s, v), _) in circ.domains[d].inputs.iter().zip(vals).zip(need).filter(|(_, &n)| n) {
            match s {
                Src::C(c, map) => self.col(true, &circ.ccols[*c], &live(&circ.ccols[*c], map), &coords(map, rho), v),
                Src::W(c, map) => self.col(false, &circ.wcols[*c], &live(&circ.wcols[*c], map), &coords(map, rho), v),
                Src::Y(_) | Src::P(..) => {}
            }
        }
    }

    /// The claims of a product's sumcheck: its operands' boxes' values at their points, from the summed
    /// coordinates `s`, the shared ones `b` and the output's point `out`.
    #[allow(clippy::too_many_arguments)]
    pub fn product<K: Relations>(&mut self, circ: &Circuit<K>, p: usize, s: &[Gl2], b: &[Gl2], out: &[Gl2], av: &[Vec<Gl2>], bv: &[Vec<Gl2>]) {
        let prod = &circ.products[p];
        for (o, vals) in [(&prod.a, av), (&prod.b, bv)] {
            if let Opd::Cols { parts, .. } = o {
                let x = o.point(s, b, out);
                let lives = circ.opd_boxes(o);
                for ((&(r, _), boxes), v) in parts.iter().zip(&lives).zip(vals) {
                    self.col(matches!(r, Ref::C(_)), circ.col(r), boxes, &x, v);
                }
            }
        }
    }

    /// The claims of the tables' sides at the sides' argument's point `z`.
    pub fn sides<K: Relations>(&mut self, circ: &Circuit<K>, z: &[Gl2], v: &SideValues) {
        for k in 0..5 {
            let col = &circ.ccols[circ.sides.counts[k]];
            self.col(true, col, &[0], &z[..col.n as usize], &v.counts[k..k + 1]);
        }
        let g = &circ.wcols[circ.sides.gelu];
        let all_g: Vec<usize> = (0..g.boxes.len()).collect();
        self.col(false, g, &all_g, &z[..g.n as usize], &v.gelu);
        let e = &circ.wcols[circ.sides.exp];
        let all_e: Vec<usize> = (0..e.boxes.len()).collect();
        self.col(false, e, &all_e, &z[..e.n as usize], &v.exp);
        for k in 0..4 {
            let col = &circ.ccols[circ.sides.exc[k]];
            self.col(true, col, &[0], &z[..col.n as usize], &v.exc[k..k + 1]);
        }
    }

    /// The claims on each commitment, placed: (the request's, `R`'s).
    pub fn placed(&self, c_places: &[(u32, usize)], r_places: &[(u32, usize)]) -> (Vec<Claim>, Vec<Claim>) {
        let (mut c, mut r) = (Vec::new(), Vec::new());
        for x in &self.list {
            let (dst, (log, offset)) = if x.c { (&mut c, c_places[x.seg]) } else { (&mut r, r_places[x.seg]) };
            assert_eq!(x.point.len(), log as usize, "a claim's point has its segment's variables");
            dst.push(Claim { log, offset, point: x.point.clone(), value: x.value });
        }
        (c, r)
    }
}

/// The boxes of one side of `n` entries, from its binary digits, the largest first: `(log2 of the box's
/// entries, its first entry)`.
pub fn side_boxes(n: usize) -> Vec<(u32, usize)> {
    assert!(n >= 1, "a side has an entry");
    let mut out = Vec::new();
    let mut start = 0usize;
    for e in (0..usize::BITS).rev() {
        if n >> e & 1 == 1 {
            out.push((e, start));
            start += 1 << e;
        }
    }
    out
}

/// A side of a column: its variables, and its boxes, each the side's variables that are free in it and the
/// others with the bit each is fixed to.
#[derive(Clone, Debug)]
pub struct Side {
    pub vars: Vec<u32>,
    pub boxes: Vec<(Vec<u32>, Vec<(u32, bool)>)>,
}

impl Side {
    /// A side of `n` entries over the column's variables `lo..lo + ceil_log2(n)`, cut by [`side_boxes`].
    pub fn of(lo: u32, n: usize) -> Side {
        let m = tensor_verify::layout::ceil_log2(n);
        let vars: Vec<u32> = (lo..lo + m).collect();
        let boxes = side_boxes(n)
            .into_iter()
            .map(|(e, start)| ((lo..lo + e).collect(), (e..m).map(|p| (lo + p, start >> p & 1 == 1)).collect()))
            .collect();
        Side { vars, boxes }
    }

    /// The lower triangle, diagonal included, of a grid of 2^g by 2^g squares: the square `(a, c)` of the
    /// position looked at `j` and the position looking `r` whose top `g` bits are `a` and `c` (the variables
    /// `j_hi` and `r_hi`, lowest first) is in it when `a <= c`. Its boxes: for each `a`, the squares `c` from `a`
    /// to the last in aligned runs of powers of two.
    pub fn squares(j_hi: &[u32], r_hi: &[u32]) -> Side {
        let g = j_hi.len() as u32;
        assert_eq!(r_hi.len() as u32, g, "a grid of squares");
        let mut boxes = Vec::new();
        for a in 0..1usize << g {
            let mut c = a;
            while c < 1 << g {
                let e = if c == 0 { g } else { (c.trailing_zeros()).min(g) };
                let free: Vec<u32> = r_hi[..e as usize].to_vec();
                let mut fixed: Vec<(u32, bool)> = j_hi.iter().enumerate().map(|(p, &k)| (k, a >> p & 1 == 1)).collect();
                fixed.extend((e..g).map(|p| (r_hi[p as usize], c >> p & 1 == 1)));
                boxes.push((free, fixed));
                c += 1 << e;
            }
        }
        let mut vars = j_hi.to_vec();
        vars.extend_from_slice(r_hi);
        Side { vars, boxes }
    }
}

/// The boxes of a column of `n` variables from its sides: the product of the sides' boxes, the first side's
/// boxes varying fastest; a variable in no side is free in every box. Each box's segment is given by `seg`
/// from its size (log2), in the order of the boxes.
pub fn boxes_of(n: u32, sides: &[Side], mut seg: impl FnMut(u32) -> usize) -> Vec<Bx> {
    let mut combos: Vec<Vec<usize>> = vec![Vec::new()];
    for s in sides {
        let mut next = Vec::new();
        for b in 0..s.boxes.len() {
            for c in &combos {
                let mut c = c.clone();
                c.push(b);
                next.push(c);
            }
        }
        combos = next;
    }
    let in_side: Vec<bool> = (0..n).map(|k| sides.iter().any(|s| s.vars.contains(&k))).collect();
    let mut out = Vec::with_capacity(combos.len());
    for c in combos {
        let mut free: Vec<bool> = in_side.iter().map(|&s| !s).collect();
        let mut fixed = Vec::new();
        for (s, &b) in sides.iter().zip(&c) {
            let (f, x) = &s.boxes[b];
            for &k in f {
                free[k as usize] = true;
            }
            fixed.extend_from_slice(x);
        }
        fixed.sort_unstable();
        let vars: Vec<u32> = (0..n).filter(|&k| free[k as usize]).collect();
        let s = seg(vars.len() as u32);
        out.push(Bx { seg: s, vars, fixed });
    }
    out
}

/// [`boxes_of`], each box of more than 2^`cap` entries cut into boxes of 2^`cap`, its highest free variables fixed,
/// in the order of the box's entries (milestone M29): a box is then at most a column of a commitment (2^24 values,
/// `tensor_verify::layout::HEIGHT_LOG`), which the batching needs of every claim's segment. GPT-2's boxes are at most
/// 2^24 as they are, and its template does not cut them.
pub fn boxes_capped(n: u32, sides: &[Side], cap: u32, mut seg: impl FnMut(u32) -> usize) -> Vec<Bx> {
    let mut out = Vec::new();
    for b in boxes_of(n, sides, |_| usize::MAX) {
        let e = b.vars.len() as u32;
        if e <= cap {
            out.push(Bx { seg: seg(e), ..b });
            continue;
        }
        let (low, top) = b.vars.split_at(cap as usize);
        for k in 0..1usize << (e - cap) {
            let mut fixed = b.fixed.clone();
            fixed.extend(top.iter().enumerate().map(|(p, &v)| (v, k >> p & 1 == 1)));
            fixed.sort_unstable();
            out.push(Bx { seg: seg(cap), vars: low.to_vec(), fixed });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;

    #[test]
    fn a_box_above_the_cap_is_cut_in_the_order_of_its_entries() {
        // The places of a box, in the order of its entries: its free variables count, lowest first.
        let places = |b: &Bx| -> std::vec::Vec<usize> {
            let base: usize = b.fixed.iter().filter(|f| f.1).map(|f| 1usize << f.0).sum();
            (0..1usize << b.vars.len()).map(|i| base + b.vars.iter().enumerate().filter(|(k, _)| i >> k & 1 == 1).map(|(_, &v)| 1usize << v).sum::<usize>()).collect()
        };
        // 6 by 32 entries: boxes of 2^7 and 2^6, cut at 2^3 into 16 and 8 boxes, their segments in order.
        let sides = [Side::of(0, 6), Side::of(3, 32)];
        let whole = boxes_of(8, &sides, |_| 0);
        let mut k = 0;
        let cut = boxes_capped(8, &sides, 3, |_| {
            k += 1;
            k - 1
        });
        assert_eq!(whole.iter().map(|b| b.vars.len()).collect::<std::vec::Vec<_>>(), [7, 6]);
        assert_eq!(cut.len(), 24);
        assert!(cut.iter().all(|b| b.vars.len() == 3));
        assert_eq!(cut.iter().map(|b| b.seg).collect::<std::vec::Vec<_>>(), (0..24).collect::<std::vec::Vec<_>>());
        let all = |bs: &[Bx]| -> std::vec::Vec<usize> { bs.iter().flat_map(|b| places(b)).collect() };
        assert_eq!(all(&cut), all(&whole), "the same places in the same order");
        // Gemma 3's HEAD_W, 2^18 tokens by 640: boxes of 2^27 and 2^25 cut into eight and two of 2^24; a cap at
        // or above a box's size keeps it.
        let gemma = [Side::of(0, 640), Side::of(10, 1 << 18)];
        assert_eq!(boxes_capped(28, &gemma, 24, |_| 0).len(), 10);
        assert_eq!(boxes_capped(28, &gemma, 27, |_| 0).len(), 2);
    }

    #[test]
    fn sides_are_cut_by_their_binary_digits() {
        assert_eq!(side_boxes(768), vec![(9, 0), (8, 512)]);
        assert_eq!(side_boxes(1024), vec![(10, 0)]);
        assert_eq!(side_boxes(50_257), vec![(15, 0), (14, 32_768), (10, 49_152), (6, 50_176), (4, 50_240), (0, 50_256)]);
        assert_eq!(side_boxes(22_528), vec![(14, 0), (12, 16_384), (11, 20_480)]);
    }

    #[test]
    fn a_column_finds_its_places_in_its_boxes() {
        // A side of 768 over variables 0..10 and one of 3 over 10..12; variable 12 free.
        let mut segs = 0;
        let col = Col {
            name: "test",
            n: 13,
            boxes: boxes_of(13, &[Side::of(0, 768), Side::of(10, 3)], |_| {
                segs += 1;
                segs - 1
            }),
        };
        assert_eq!(col.boxes.len(), 4);
        let mut count = 0;
        for i in 0..1usize << 13 {
            let (j, w) = (i & 1023, i >> 10 & 3);
            match col.locate(i) {
                Some((b, at)) => {
                    assert!(j < 768 && w < 3);
                    assert_eq!(col.place(b, at), i);
                    count += 1;
                }
                None => assert!(j >= 768 || w >= 3),
            }
        }
        assert_eq!(count, 768 * 3 * 2);
        let total: usize = col.boxes.iter().map(|b| 1usize << b.vars.len()).sum();
        assert_eq!(total, 768 * 3 * 2);
    }

    #[test]
    fn a_column_is_the_sum_of_its_boxes() {
        let mut segs = 0;
        let col = Col {
            name: "test",
            n: 6,
            boxes: boxes_of(6, &[Side::of(0, 5), Side::of(3, 3)], |_| {
                segs += 1;
                segs - 1
            }),
        };
        let vals: Vec<u64> = (0..64u64).map(|i| if col.locate(i as usize).is_some() { i * 7 + 3 } else { 0 }).collect();
        let x: Vec<Gl2> = (0..6).map(|k| Gl2::small(3 + 5 * k as u64)).collect();
        let direct = (0..64usize).fold(Gl2::ZERO, |a, i| a.add(tensor_verify::tables::eq_bits(i, &x).mul(Gl2::small(vals[i]))));
        let boxes: Vec<usize> = (0..col.boxes.len()).collect();
        let bv: Vec<Gl2> = boxes
            .iter()
            .map(|&b| {
                let p = col.box_point(b, &x);
                (0..1usize << col.boxes[b].vars.len())
                    .fold(Gl2::ZERO, |a, at| a.add(tensor_verify::tables::eq_bits(at, &p).mul(Gl2::small(vals[col.place(b, at)]))))
            })
            .collect();
        assert_eq!(col_value(&col, &boxes, &x, &bv), direct);
    }

    #[test]
    fn the_squares_cover_the_lower_triangle_once() {
        for g in 0..4u32 {
            let j_hi: Vec<u32> = (0..g).collect();
            let r_hi: Vec<u32> = (g..2 * g).collect();
            let mut segs = 0;
            let col = Col {
                name: "test",
                n: 2 * g,
                boxes: boxes_of(2 * g, &[Side::squares(&j_hi, &r_hi)], |_| {
                    segs += 1;
                    segs - 1
                }),
            };
            for i in 0..1usize << (2 * g) {
                let (a, c) = (i & ((1 << g) - 1), i >> g);
                assert_eq!(col.locate(i).is_some(), a <= c, "g {g}, square ({a}, {c})");
            }
            let total: usize = col.boxes.iter().map(|b| 1usize << b.vars.len()).sum();
            assert_eq!(total, (1 << g) * ((1 << g) + 1) / 2);
        }
    }
}
