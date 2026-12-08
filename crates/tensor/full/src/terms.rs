//! The relations and lookups of a domain at one index, and the gadgets of docs/07-stage4-build-b.md,
//! section 3, written once for the prover and the verifier.
//!
//! A domain's relations are a function of its inputs at one index ([`Relations::terms`]) that calls
//! [`Terms::rel`] for each relation, which must be zero, and [`Terms::look`] for each lookup: its
//! numerator (minus one, or minus a condition) and its tuple, whose components are combined as
//! `sum_c delta^c component_c` and enter the argument as the denominator `gamma - tuple`. The same
//! function runs in four modes:
//!
//! | Mode | Who | What it gives |
//! |---|---|---|
//! | `Shape` | both | how many terms, and the table of each lookup |
//! | `Eval` | both | `sum_k coefficient_k term_k`, the terms in the order of the calls, a lookup two terms (its numerator, then its denominator) |
//! | `Collect` | the prover | each relation's value and each lookup's table, numerator and components, at an index of the witness |
//! | `Leaves` | the prover | each lookup's numerator and denominator |
//!
//! A scale multiplies every relation and every numerator while it is set ([`Terms::scaled`]): the
//! causal mask of attention, under which a pair of positions that is not looked at has no relation.
use alloc::vec::Vec;
use tensor_verify::field::{Gl, Gl2};

use crate::circuit::Table;

/// The most components a lookup's tuple has (the small table's rows).
pub const MAX_COMPS: usize = 16;

/// The relations of a kind of domain.
pub trait Relations {
    fn terms(&self, v: &[Gl2], t: &mut Terms);
}

/// A lookup as the prover collects it.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub table: Table,
    pub num: Gl2,
    pub comps: [Gl2; MAX_COMPS],
    pub len: usize,
}

pub enum Mode<'a> {
    /// Each lookup's table and the place of its first term.
    Shape(&'a mut Vec<(Table, usize)>),
    Eval { coeff: &'a [Gl2], gamma: Gl2, dpow: &'a [Gl2; MAX_COMPS], acc: Gl2 },
    Collect { rels: &'a mut Vec<Gl2>, looks: &'a mut Vec<Look> },
    Leaves { gamma: Gl2, dpow: &'a [Gl2; MAX_COMPS], out: &'a mut Vec<(Gl2, Gl2)> },
}

pub struct Terms<'a> {
    pub mode: Mode<'a>,
    /// Terms so far.
    pub k: usize,
    scale: Option<Gl2>,
}

/// A domain's terms: their number, and of each lookup, in the order of the calls, its table and the place
/// of its numerator among the terms (its denominator is the next).
#[derive(Clone, Debug, Default)]
pub struct Shape {
    pub terms: usize,
    pub tables: Vec<Table>,
    pub at: Vec<usize>,
}

pub fn shape<K: Relations>(kind: &K, inputs: usize) -> Shape {
    let mut looks = Vec::new();
    let zero = alloc::vec![Gl2::ZERO; inputs];
    let mut t = Terms::new(Mode::Shape(&mut looks));
    kind.terms(&zero, &mut t);
    let terms = t.k;
    Shape { terms, tables: looks.iter().map(|l| l.0).collect(), at: looks.iter().map(|l| l.1).collect() }
}

/// `sum_k coeff_k term_k` of a domain at one point, its inputs `v`.
pub fn eval<K: Relations>(kind: &K, v: &[Gl2], coeff: &[Gl2], gamma: Gl2, dpow: &[Gl2; MAX_COMPS]) -> Gl2 {
    let mut t = Terms::new(Mode::Eval { coeff, gamma, dpow, acc: Gl2::ZERO });
    kind.terms(v, &mut t);
    debug_assert_eq!(t.k, coeff.len(), "one coefficient a term");
    t.value()
}

/// `1, mu, mu^2, ...`: `n` powers.
pub fn powers(mu: Gl2, n: usize) -> Vec<Gl2> {
    let mut out = Vec::with_capacity(n);
    let mut pw = Gl2::ONE;
    for _ in 0..n {
        out.push(pw);
        pw = pw.mul(mu);
    }
    out
}

/// The powers of delta that combine a tuple's components.
pub fn delta_powers(delta: Gl2) -> [Gl2; MAX_COMPS] {
    let mut p = [Gl2::ONE; MAX_COMPS];
    for c in 1..MAX_COMPS {
        p[c] = p[c - 1].mul(delta);
    }
    p
}

/// `sum_c delta^c component_c`.
#[inline(always)]
pub fn compress(comps: &[Gl2], dpow: &[Gl2; MAX_COMPS]) -> Gl2 {
    let mut acc = comps[0];
    for c in 1..comps.len() {
        acc = acc.add(dpow[c].mul(comps[c]));
    }
    acc
}

impl<'a> Terms<'a> {
    pub fn new(mode: Mode<'a>) -> Self {
        Terms { mode, k: 0, scale: None }
    }

    /// The value of `Eval`.
    pub fn value(&self) -> Gl2 {
        match self.mode {
            Mode::Eval { acc, .. } => acc,
            _ => panic!("a value only in mode Eval"),
        }
    }

    /// Runs `f` with every relation and numerator multiplied by `s`.
    pub fn scaled(&mut self, s: Gl2, f: impl FnOnce(&mut Self)) {
        let before = self.scale.replace(s);
        assert!(before.is_none(), "one scale at a time");
        f(self);
        self.scale = None;
    }

    #[inline(always)]
    fn sc(&self, x: Gl2) -> Gl2 {
        match self.scale {
            Some(s) => s.mul(x),
            None => x,
        }
    }

    /// A relation: `x` must be zero.
    #[inline(always)]
    pub fn rel(&mut self, x: Gl2) {
        let x = self.sc(x);
        match &mut self.mode {
            Mode::Shape(_) => {}
            Mode::Eval { coeff, acc, .. } => *acc = acc.add(coeff[self.k].mul(x)),
            Mode::Collect { rels, .. } => rels.push(x),
            Mode::Leaves { .. } => {}
        }
        self.k += 1;
    }

    /// A lookup of the tuple `comps` into `table`, with numerator `num`.
    #[inline(always)]
    pub fn look(&mut self, table: Table, num: Gl2, comps: &[Gl2]) {
        debug_assert!(!comps.is_empty() && comps.len() <= MAX_COMPS);
        let num = self.sc(num);
        match &mut self.mode {
            Mode::Shape(looks) => looks.push((table, self.k)),
            Mode::Eval { coeff, gamma, dpow, acc } => {
                let den = gamma.sub(compress(comps, dpow));
                *acc = acc.add(coeff[self.k].mul(num)).add(coeff[self.k + 1].mul(den));
            }
            Mode::Collect { looks, .. } => {
                let mut c = [Gl2::ZERO; MAX_COMPS];
                c[..comps.len()].copy_from_slice(comps);
                looks.push(Look { table, num, comps: c, len: comps.len() });
            }
            Mode::Leaves { gamma, dpow, out } => out.push((num, gamma.sub(compress(comps, dpow)))),
        }
        self.k += 2;
    }

    /// `v` is below 2^`w`, `w` from 0 to 16: one lookup into the table of ranges.
    #[inline(always)]
    pub fn range(&mut self, w: Gl2, v: Gl2) {
        self.look(Table::Range, Gl2::ONE.neg(), &[w, v]);
    }

    #[inline(always)]
    pub fn range_c(&mut self, w: u32, v: Gl2) {
        self.range(c(w as u64), v);
    }

    /// A conditional lookup into the table of exceptions: when `cond` is not zero, `value` is a number
    /// below 2^63 (an entry of the committed table).
    #[inline(always)]
    pub fn exception(&mut self, cond: Gl2, value: Gl2) {
        self.look(Table::Exc, cond.neg(), &[value]);
    }
}

#[inline(always)]
pub fn c(v: u64) -> Gl2 {
    Gl2::from_base(Gl(v))
}

#[inline(always)]
pub fn ci(v: i64) -> Gl2 {
    Gl2::from_base(Gl::from_i64(v))
}

pub const fn bitlen(v: u64) -> u32 {
    64 - v.leading_zeros()
}

/// The 13 values of a row of the rounding gadget for a shift `s` (`crate::small::shift_row`): the weights
/// of the five parts of `Z` (low part, high part, the other three cells), the weights of the three cells
/// in the quotient, `half`, `off`, the widths of the low and high parts, and `2^s`.
pub type Row = [Gl2; 13];

pub mod row {
    pub const ALPHA: usize = 0;
    pub const BETA: usize = 5;
    pub const HALF: usize = 8;
    pub const OFF: usize = 9;
    pub const W0: usize = 10;
    pub const W1: usize = 11;
    pub const POW: usize = 12;
}

/// What a rounding gives: `rshr(expr, s)`, and `Z` and its quotient `H = Z >> s`.
pub struct Rounded {
    pub out: Gl2,
    pub z: Gl2,
    pub h: Gl2,
}

/// The rounding gadget, `rshr(expr, s)` (section 3): the five cells `u` (low part, high part, three
/// cells) of `Z = expr + half + 2^63` split at the shift, with the row `g` of the shift.
#[inline(always)]
pub fn round(t: &mut Terms, u: &[Gl2], g: &Row, expr: Gl2) -> Rounded {
    let mut z = Gl2::ZERO;
    for j in 0..5 {
        z = z.add(g[row::ALPHA + j].mul(u[j]));
    }
    t.rel(z.sub(expr).sub(g[row::HALF]).sub(c(1 << 63)));
    t.range(g[row::W0], u[0]);
    t.range(g[row::W1], u[1]);
    for &x in &u[2..5] {
        t.range_c(16, x);
    }
    let mut h = u[1];
    for j in 0..3 {
        h = h.add(g[row::BETA + j].mul(u[2 + j]));
    }
    Rounded { out: h.sub(g[row::OFF]), z, h }
}

/// A flag of three values, -1, 0 or 1.
#[inline(always)]
pub fn flag(t: &mut Terms, f: Gl2) {
    t.rel(f.mul(f).mul(f).sub(f));
}

/// A clamp of `r` to `[-b, b]`, `b` below 2^15 (section 3): the cell `cell` = result + b, looked up from
/// both sides, and the flag `f`; at a flag of 1 or -1, `f r - b` is an exception. Returns the result.
#[inline(always)]
pub fn clamp_small(t: &mut Terms, r: Gl2, cell: Gl2, f: Gl2, b: u64) -> Gl2 {
    debug_assert!(b < 1 << 15);
    let out = cell.sub(c(b));
    flag(t, f);
    let f2 = f.mul(f);
    t.rel(out.sub(Gl2::ONE.sub(f2).mul(r)).sub(f.mul(c(b))));
    let w = bitlen(2 * b);
    t.range_c(w, cell);
    t.range_c(w, c(2 * b).sub(cell));
    t.exception(f2, f.mul(r).sub(c(b)));
    out
}

/// A clamp of `r` to `[-b, b]`, `b` from 2^15 to below 2^31: the result + b and b less the result, two cells
/// each (16 bits and the rest), and the flag `f`. Returns the result.
#[inline(always)]
pub fn clamp_wide(t: &mut Terms, r: Gl2, cells: &[Gl2], f: Gl2, b: u64) -> Gl2 {
    let w = bitlen(2 * b);
    debug_assert!(w > 16 && w <= 32);
    let e = cells[0].add(c(1 << 16).mul(cells[1]));
    let d = cells[2].add(c(1 << 16).mul(cells[3]));
    t.rel(e.add(d).sub(c(2 * b)));
    let out = e.sub(c(b));
    flag(t, f);
    let f2 = f.mul(f);
    t.rel(out.sub(Gl2::ONE.sub(f2).mul(r)).sub(f.mul(c(b))));
    t.range_c(16, cells[0]);
    t.range_c(w - 16, cells[1]);
    t.range_c(16, cells[2]);
    t.range_c(w - 16, cells[3]);
    t.exception(f2, f.mul(r).sub(c(b)));
    out
}

/// Quantise of one element (`SPEC-0003`, 4.4): `a = clamp(rshr(v, s), -amax, amax)`, `amax = 2^bits - 1`,
/// with the row's shift `s` (row `g`). Cells: the rounding's five `u`, `cell` = a + amax, the flag `f`,
/// the mark `mark` and `mv` = mark times v. The flag is not zero only where the rounding gave exactly
/// `f 2^bits`; there `f (half - L) - 1`, `L` the remainder of the rounding, is an exception. With the
/// clamp this shows `|v| <= 2^(s + bits) - 1`; the row shows by the marked element that `s` is not too
/// large. Returns `a`.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
pub fn quantise(t: &mut Terms, v: Gl2, u: &[Gl2], g: &Row, cell: Gl2, f: Gl2, mark: Gl2, mv: Gl2, bits: u32) -> Gl2 {
    let rd = round(t, u, g, v);
    let amax = (1u64 << bits) - 1;
    let a = cell.sub(c(amax));
    flag(t, f);
    let f2 = f.mul(f);
    t.rel(a.sub(rd.out).add(f));
    t.rel(f.mul(rd.out).sub(f2.mul(c(1 << bits))));
    let w = bits + 1;
    t.range_c(w, cell);
    t.range_c(w, c(2 * amax).sub(cell));
    let rem = rd.z.sub(g[row::POW].mul(rd.h));
    t.exception(f2, f.mul(g[row::HALF].sub(rem)).sub(Gl2::ONE));
    t.rel(mark.mul(mark).sub(mark));
    t.rel(mv.sub(mark.mul(v)));
    a
}

/// `x = sum_k 2^(16k) cells_k`, each cell below 2^`widths_k`: `x` is a number from 0 to below
/// 2^(16 (n-1) + the last width).
#[inline(always)]
pub fn nonneg(t: &mut Terms, x: Gl2, cells: &[Gl2], widths: &[u32]) {
    debug_assert_eq!(cells.len(), widths.len());
    let mut acc = Gl2::ZERO;
    for (k, (&cl, &w)) in cells.iter().zip(widths).enumerate() {
        debug_assert!(w <= 16 && (k + 1 == cells.len() || w == 16));
        acc = acc.add(c(1u64 << (16 * k)).mul(cl));
        t.range_c(w, cl);
    }
    t.rel(x.sub(acc));
}

/// The cells of a number, each below 2^`widths_k`, with no relation: the number is their combination
/// ([`combine`]).
#[inline(always)]
pub fn ranged(t: &mut Terms, cells: &[Gl2], widths: &[u32]) {
    debug_assert_eq!(cells.len(), widths.len());
    for (&cl, &w) in cells.iter().zip(widths) {
        t.range_c(w, cl);
    }
}

/// `sum_k 2^(16k) cells_k`.
#[inline(always)]
pub fn combine(cells: &[Gl2]) -> Gl2 {
    let mut acc = cells[0];
    for (k, &cl) in cells.iter().enumerate().skip(1) {
        acc = acc.add(c(1u64 << (16 * k)).mul(cl));
    }
    acc
}

/// The cells of `x`, a number below 2^(16 (n-1) + last), little-endian 16 bits at a time.
pub fn cells_of(x: u64, n: usize) -> Vec<u64> {
    (0..n).map(|k| if 16 * k < 64 { x >> (16 * k) & 0xFFFF } else { 0 }).collect()
}

/// The widths of the cells of a number below 2^`bits`.
pub fn widths_of(bits: u32) -> Vec<u32> {
    let n = bits.div_ceil(16).max(1) as usize;
    (0..n).map(|k| if k + 1 < n { 16 } else { bits - 16 * k as u32 }).collect()
}
