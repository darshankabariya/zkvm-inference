//! The first slice's data and its witness (docs/07-stage4-build-b.md, section 8; the layout is
//! tensor-verify's `layout`).
//!
//! The witness is made in two steps. First the committed values, from the integers of the statement
//! ([`Witness::new`]): the cells of each hidden unit's rounding, clamp and GELU, the activations and the
//! values of each row. Then everything that follows from the committed values alone ([`Witness::derive`]):
//! the leaves of every lookup, computed in the field by the same expressions the verifier evaluates
//! (`tensor_verify::relations`), the table of exceptions those lookups name, and the count of uses of
//! every row of every table. A tamper case changes committed values between the two steps; the lookups
//! and counts then follow from what is committed, as an honest prover would make them, so that a tamper
//! case changes only what it names. A lookup whose value is in no row of its table is listed in
//! [`Witness::missing`].
use rayon::prelude::*;
use std::collections::BTreeMap;
use tensor_verify::field::{Gl, Gl2, G};
use tensor_verify::layout::*;
use tensor_verify::relations::{self, UPoint, RELATIONS, TERMS};
use tensor_verify::tables::shift_row;


/// The weights of the slice: block 0's first MLP matrix, its multipliers, biases and shift, and the
/// table GELU (SPEC-0003, sections 4.5 and 4.7).
#[derive(Clone, Debug)]
pub struct Weights {
    /// `F x D` int8 values, row `i` the weights of hidden unit `i`.
    pub fc_w: Vec<i8>,
    pub fc_m: Vec<i32>,
    pub fc_b: Vec<i32>,
    pub fc_k: u32,
    /// `2^14` entries.
    pub gelu: Vec<i32>,
}

/// The statement's given values: `T = 2^log_t` positions of activations and their shifts.
#[derive(Clone, Debug)]
pub struct Input {
    pub log_t: u32,
    /// `T x D`, each within 16,383.
    pub a: Vec<i32>,
    /// One a position, at most 30.
    pub s: Vec<u32>,
}

impl Weights {
    pub fn check(&self) {
        assert_eq!(self.fc_w.len(), F * D, "FC_W is 3,072 x 768");
        assert!(self.fc_m.len() == F && self.fc_b.len() == F, "FC_M and FC_B have 3,072 entries");
        assert_eq!(self.gelu.len(), 1 << N_GELU_LOG, "GELU has 2^14 entries");
        assert!((K_MIN..=K_MAX).contains(&self.fc_k), "FC_K is between 31 and 62");
    }

    /// The vector that `R` commits, in the layout of `layout::weights_layout`.
    pub fn vector(&self) -> Vec<Gl> {
        let l = weights_layout();
        let mut v = vec![Gl::ZERO; 1 << l.n];
        let (_, w0) = l.find(WSeg::W);
        v[w0..w0 + (F << D_LOG)].par_chunks_mut(1 << D_LOG).enumerate().for_each(|(i, row)| {
            for j in 0..D {
                row[j] = Gl::from_i64(self.fc_w[i * D + j] as i64);
            }
        });
        let (_, g0) = l.find(WSeg::Gelu);
        for (k, &x) in self.gelu.iter().enumerate() {
            v[g0 + k] = Gl::from_i64(x as i64);
        }
        let (_, m0) = l.find(WSeg::M);
        let (_, b0) = l.find(WSeg::B);
        for i in 0..F {
            v[m0 + i] = Gl::from_i64(self.fc_m[i] as i64);
            v[b0 + i] = Gl::from_i64(self.fc_b[i] as i64);
        }
        let (_, k0) = l.find(WSeg::K);
        v[k0] = Gl(self.fc_k as u64);
        v
    }

    /// `FC_M[i]`, `FC_B[i]` as field elements over the 4,096 padded hidden units.
    pub fn m_b(&self) -> (Vec<Gl>, Vec<Gl>) {
        let mut m = vec![Gl::ZERO; 1 << F_LOG];
        let mut b = vec![Gl::ZERO; 1 << F_LOG];
        for i in 0..F {
            m[i] = Gl::from_i64(self.fc_m[i] as i64);
            b[i] = Gl::from_i64(self.fc_b[i] as i64);
        }
        (m, b)
    }
}

impl Input {
    pub fn check(&self) {
        let t = 1usize << self.log_t;
        assert!(self.log_t <= MAX_LOG_T, "at most 2^10 positions");
        assert_eq!(self.a.len(), t * D, "T x 768 activations");
        assert_eq!(self.s.len(), t, "one shift a position");
        assert!(self.a.iter().all(|&x| (x as i64).abs() <= ACT_MAX), "activations within 16,383");
        assert!(self.s.iter().all(|&x| x <= SHIFT_CAP), "shifts at most 30");
    }
}

/// `rshr(x, s) = floor((x + 2^(s-1)) / 2^s)`, `1 <= s <= 62` (SPEC-0003, section 4.1).
pub fn rshr(x: i64, s: u32) -> i64 {
    (x + (1i64 << (s - 1))) >> s
}

/// `Gelu(g)` (SPEC-0003, section 4.7) and its branch: -1 below the table, 0 in it, 1 above.
pub fn gelu(g: i64, table: &[i32]) -> (i64, i64) {
    let half = HALF_GELU as i64;
    if g < -half {
        (0, -1)
    } else if g >= half {
        (g << 6, 1)
    } else {
        (table[(g + half) as usize] as i64, 0)
    }
}

/// The 13 committed values of one hidden unit of one position, from the integers of the statement.
/// Returns them as field elements (canonical) and the output `u`.
pub fn element(y: i64, m: i64, b: i64, sh: u32, table: &[i32]) -> ([u64; u::COLUMNS], i64) {
    let prod = y * m;
    let z = (prod as i128 + (1i128 << (sh - 1)) + (1i128 << 63)) as u128;
    assert!(z < 1u128 << 64, "Y * M + half + 2^63 is below 2^64");
    let mut c = [0u64; u::COLUMNS];
    split_z(z, sh, &mut c);
    let v = rshr(prod, sh) + b;
    let g = v.clamp(-GELU_IN_MAX, GELU_IN_MAX);
    let f = if v > GELU_IN_MAX {
        1
    } else if v < -GELU_IN_MAX {
        -1
    } else {
        0
    };
    let (out, branch) = gelu(g, table);
    set_after_rounding(&mut c, g, f, branch, out);
    (c, out)
}

/// The five parts of `Z` (the low and high part of the cell that the shift splits, then the other three
/// cells in increasing order of place) into columns `LO .. C4`. A cell above the top one may hold more
/// than 16 bits (tamper case 5 puts `Z + g` here).
pub fn split_z(z: u128, sh: u32, c: &mut [u64; u::COLUMNS]) {
    let (cell, rho) = ((sh >> 4) as usize, sh & 15);
    let cells: [u64; 4] = core::array::from_fn(|k| if k < 3 { (z >> (16 * k)) as u64 & 0xFFFF } else { (z >> 48) as u64 });
    c[u::LO] = cells[cell] & ((1u64 << rho) - 1);
    c[u::HI] = cells[cell] >> rho;
    let mut slot = u::C2;
    for (k, &v) in cells.iter().enumerate() {
        if k != cell {
            c[slot] = v;
            slot += 1;
        }
    }
}

/// Columns `E0 .. O1` from the clamped value, the flags and the output.
pub fn set_after_rounding(c: &mut [u64; u::COLUMNS], g: i64, f: i64, branch: i64, out: i64) {
    let e = (g + GELU_IN_MAX) as u64;
    let d = (GELU_IN_MAX - g) as u64;
    c[u::E0] = e & 0xFFFF;
    c[u::E1] = e >> 16;
    c[u::D0] = d & 0xFFFF;
    c[u::D1] = d >> 16;
    c[u::FLAG] = Gl::from_i64(f).0;
    c[u::BRANCH] = Gl::from_i64(branch).0;
    let o = (out + (1i64 << 31)) as u64;
    c[u::O0] = o & 0xFFFF;
    c[u::O1] = o >> 16;
}

/// What a lookup asks for: a row of one of the four tables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wanted {
    Range { w: u64, v: u64 },
    Gelu { index: u64, value: u64 },
    Exception(u64),
}

/// The names of the 14 lookups of domain `U`, in the order of their instances.
pub const U_NAMES: [&str; U_INSTANCES] =
    ["LO", "HI", "C2", "C3", "C4", "E0", "E1", "D0", "D1", "O0", "O1", "clamp exception", "GELU", "branch exception"];

/// Counts of uses gathered over part of a domain.
struct Counts {
    range_counts: Vec<Gl>,
    gelu: Vec<Gl>,
    exceptions: BTreeMap<u64, Gl>,
    missing: Vec<String>,
}

impl Counts {
    fn new() -> Counts {
        Counts {
            range_counts: vec![Gl::ZERO; 1 << RANGE_LOG],
            gelu: vec![Gl::ZERO; 1 << N_GELU_LOG],
            exceptions: BTreeMap::new(),
            missing: Vec::new(),
        }
    }

    fn range(&mut self, w: u64, v: u64, n: Gl, what: impl Fn() -> String) {
        if w <= 16 && v < (1u64 << w) {
            let r = (1usize << w) + v as usize;
            self.range_counts[r] = self.range_counts[r].add(n);
        } else {
            self.missing.push(format!("{}: ({w}, {v}) is not a row of the table of ranges", what()));
        }
    }

    fn merge(&mut self, o: Counts) {
        for (a, b) in self.range_counts.iter_mut().zip(o.range_counts) {
            *a = a.add(b);
        }
        for (a, b) in self.gelu.iter_mut().zip(o.gelu) {
            *a = a.add(b);
        }
        for (v, n) in o.exceptions {
            let e = self.exceptions.entry(v).or_insert(Gl::ZERO);
            *e = e.add(n);
        }
        self.missing.extend(o.missing);
    }
}

/// The witness of one proof.
pub struct Witness {
    pub log_t: u32,
    pub k: u32,
    /// The 13 columns of domain `U`, `T x 4096` each, index `t * 4096 + i`.
    pub ucols: Vec<Vec<Gl>>,
    /// `Y`, the product's result, `T x 4096` (not committed).
    pub y: Vec<Gl>,
    /// `a + 16383`, `T x 1024`, index `t * 1024 + j`.
    pub acol: Vec<Gl>,
    /// The activations as field elements, `T x 1024` (for the matrix product's sumcheck).
    pub a: Vec<Gl>,
    /// The 13 columns of domain `P`.
    pub pcols: Vec<Vec<Gl>>,
    /// `FC_M`, `FC_B` over 4,096 hidden units, and `GELU`, as the witness uses them.
    pub m: Vec<Gl>,
    pub b: Vec<Gl>,
    pub gelu: Vec<i32>,
    /// The outputs `u`, `T x 3072`, as the statement computes them (before any tamper case).
    pub u: Vec<i64>,
    // Derived from the committed values (`derive`):
    pub log_e: u32,
    /// The table of exceptions: four cells and the count of uses, `2^log_e` rows.
    pub ecols: Vec<Vec<Gl>>,
    pub count_range: Vec<Gl>,
    pub count_gelu: Vec<Gl>,
    pub count_shift: Vec<Gl>,
    /// Lookups whose value is in no row of their table, and relations that do not hold, in words.
    pub missing: Vec<String>,
    /// Rows of the table of exceptions added by tamper case 9, appended before the padding.
    pub extra_exceptions: Vec<u64>,
}

impl Witness {
    /// The committed values of the statement for `input` and `w`.
    pub fn new(input: &Input, w: &Weights) -> Witness {
        input.check();
        w.check();
        let t = 1usize << input.log_t;
        let fsz = 1usize << F_LOG;
        // Y = a W^T over the padded sides; zero rows of W beyond 3,072.
        let mut y = vec![0i64; t * fsz];
        y.par_chunks_mut(fsz).enumerate().for_each(|(tt, row)| {
            let a = &input.a[tt * D..(tt + 1) * D];
            for i in 0..F {
                let wr = &w.fc_w[i * D..(i + 1) * D];
                row[i] = a.iter().zip(wr).map(|(&x, &v)| x as i64 * v as i64).sum();
            }
        });
        let mut ucols = vec![vec![Gl::ZERO; t * fsz]; u::COLUMNS];
        let mut u = vec![0i64; t * F];
        {
            let mut per: Vec<([u64; u::COLUMNS], i64)> = vec![([0; u::COLUMNS], 0); t * fsz];
            per.par_chunks_mut(fsz).enumerate().for_each(|(tt, row)| {
                let sh = w.fc_k - input.s[tt];
                for (i, slot) in row.iter_mut().enumerate() {
                    let (m, b) = if i < F { (w.fc_m[i] as i64, w.fc_b[i] as i64) } else { (0, 0) };
                    *slot = element(y[tt * fsz + i], m, b, sh, &w.gelu);
                }
            });
            for (x, (c, out)) in per.iter().enumerate() {
                for (col, &v) in ucols.iter_mut().zip(c.iter()) {
                    col[x] = Gl(v);
                }
                let (tt, i) = (x / fsz, x % fsz);
                if i < F {
                    u[tt * F + i] = *out;
                }
            }
        }
        let dsz = 1usize << D_LOG;
        let mut acol = vec![Gl(ACT_MAX as u64); t * dsz];
        let mut a = vec![Gl::ZERO; t * dsz];
        for tt in 0..t {
            for j in 0..D {
                let v = input.a[tt * D + j] as i64;
                acol[tt * dsz + j] = Gl((v + ACT_MAX) as u64);
                a[tt * dsz + j] = Gl::from_i64(v);
            }
        }
        let mut pcols = vec![vec![Gl::ZERO; t]; p::COLUMNS];
        for tt in 0..t {
            let row = shift_row(input.s[tt], w.fc_k);
            for c in 0..p::COLUMNS {
                pcols[c][tt] = Gl(row[c]);
            }
        }
        let (m, b) = w.m_b();
        Witness {
            log_t: input.log_t,
            k: w.fc_k,
            ucols,
            y: y.iter().map(|&v| Gl::from_i64(v)).collect(),
            acol,
            a,
            pcols,
            m,
            b,
            gelu: w.gelu.clone(),
            u,
            log_e: 0,
            ecols: Vec::new(),
            count_range: Vec::new(),
            count_gelu: Vec::new(),
            count_shift: Vec::new(),
            missing: Vec::new(),
            extra_exceptions: Vec::new(),
        }
    }

    pub fn t(&self) -> usize {
        1 << self.log_t
    }

    /// The values that the relations of domain `U` read at element `x`, as a point of the extension.
    pub fn upoint(&self, x: usize) -> UPoint {
        let i = x & ((1 << F_LOG) - 1);
        let tt = x >> F_LOG;
        let mut pt = UPoint::default();
        for c in 0..u::COLUMNS {
            pt.u[c] = Gl2::from_base(self.ucols[c][x]);
        }
        pt.y = Gl2::from_base(self.y[x]);
        pt.m = Gl2::from_base(self.m[i]);
        pt.b = Gl2::from_base(self.b[i]);
        for c in 0..relations::ROW_VALUES {
            pt.p[c] = Gl2::from_base(self.pcols[c + 1][tt]);
        }
        pt
    }

    /// The 14 lookups of element `x` of domain `U`: the multiplicity of each (the negated numerator of
    /// its leaf) and what it asks for, both from the relations' own expressions (`relations::terms`
    /// with gamma = 0 and delta = 0 gives the negated value; the tuples are read off with delta = 1
    /// and delta = 2).
    pub fn u_lookups(&self, x: usize) -> ([Gl; U_INSTANCES], [Wanted; U_INSTANCES], [Gl; RELATIONS]) {
        let pt = self.upoint(x);
        let mut t0 = [Gl2::ZERO; TERMS];
        let mut t1 = [Gl2::ZERO; TERMS];
        // gamma = 0, delta = 0: the denominator is minus the tuple's first part; delta = 1 adds the
        // second part. Base-field values throughout.
        relations::terms(&pt, Gl2::ZERO, Gl2::ZERO, &mut t0);
        relations::terms(&pt, Gl2::ZERO, Gl2::ONE, &mut t1);
        let mut n = [Gl::ZERO; U_INSTANCES];
        let mut wanted = [Wanted::Exception(0); U_INSTANCES];
        for g in 0..U_INSTANCES {
            let num = t0[RELATIONS + 2 * g].0[0];
            n[g] = Gl(num).neg();
            let first = Gl(t0[RELATIONS + 2 * g + 1].0[0]).neg();
            let second = Gl(t1[RELATIONS + 2 * g + 1].0[0]).neg().sub(first);
            wanted[g] = match g {
                0..=10 => Wanted::Range { w: first.0, v: second.0 },
                11 | 13 => Wanted::Exception(first.0),
                12 => Wanted::Gelu { index: first.0, value: second.0 },
                _ => unreachable!(),
            };
        }
        let rel: [Gl; RELATIONS] = core::array::from_fn(|k| Gl(t0[k].0[0]));
        (n, wanted, rel)
    }

    /// The table of exceptions, the counts of uses and the list of what is missing, from the committed
    /// values.
    pub fn derive(&mut self) {
        let tsz = self.t();
        let n_u = tsz << F_LOG;
        let gelu_values: Vec<u64> = self.gelu.iter().map(|&v| Gl::from_i64(v as i64).0).collect();
        // Domain U in chunks, each with counts of its own, added up in the order of the chunks.
        const CH: usize = 1 << 16;
        let chunks: Vec<Counts> = (0..n_u.div_ceil(CH))
            .into_par_iter()
            .map(|c| {
                let mut k = Counts::new();
                for x in c * CH..((c + 1) * CH).min(n_u) {
                    let at = || format!("element (t {}, i {})", x >> F_LOG, x & ((1 << F_LOG) - 1));
                    let (n, wanted, rel) = self.u_lookups(x);
                    for (r, v) in rel.iter().enumerate() {
                        if *v != Gl::ZERO {
                            k.missing.push(format!("{}: relation C{} does not hold", at(), r + 1));
                        }
                    }
                    for g in 0..U_INSTANCES {
                        if n[g] == Gl::ZERO {
                            continue;
                        }
                        match wanted[g] {
                            Wanted::Range { w, v } => k.range(w, v, n[g], || format!("{} {}", at(), U_NAMES[g])),
                            Wanted::Exception(v) => {
                                let e = k.exceptions.entry(v).or_insert(Gl::ZERO);
                                *e = e.add(n[g]);
                            }
                            Wanted::Gelu { index, value } => {
                                if index < gelu_values.len() as u64 && gelu_values[index as usize] == value {
                                    k.gelu[index as usize] = k.gelu[index as usize].add(n[g]);
                                } else {
                                    k.missing.push(format!("{} GELU: ({index}, {value}) is not a row of GELU", at()));
                                }
                            }
                        }
                    }
                }
                k
            })
            .collect();
        let mut all = Counts::new();
        for c in chunks {
            all.merge(c);
        }
        // Domain A: two ranges of width 15 an activation.
        for (x, c) in self.acol.iter().enumerate() {
            let other = Gl(2 * ACT_MAX as u64).sub(*c);
            for (k, v) in [c.0, other.0].into_iter().enumerate() {
                all.range(15, v, Gl::ONE, || format!("activation {x}, range {k}"));
            }
        }
        // Domain P: one lookup a row into the table of shifts.
        let mut shift = vec![Gl::ZERO; 1 << SHIFT_LOG];
        for tt in 0..tsz {
            let row: [u64; p::COLUMNS] = core::array::from_fn(|c| self.pcols[c][tt].0);
            let s = row[p::S];
            if s < 32 && shift_row(s as u32, self.k) == row {
                shift[s as usize] = shift[s as usize].add(Gl::ONE);
            } else {
                all.missing.push(format!("row {tt}: its values are not a row of the table of shifts"));
            }
        }
        // The table of exceptions: the values named, each once, with its count; then rows added by
        // tamper case 9; then zero rows with count zero.
        let mut rows: Vec<(u64, Gl)> = core::mem::take(&mut all.exceptions).into_iter().collect();
        for &v in &self.extra_exceptions {
            rows.push((v, Gl::ZERO));
        }
        self.log_e = ceil_log2(rows.len().max(1));
        assert!(self.log_e <= MAX_LOG_E, "at most 2^20 exceptions");
        let esz = 1usize << self.log_e;
        let mut ecols = vec![vec![Gl::ZERO; esz]; e::COLUMNS];
        for (r, (v, cnt)) in rows.iter().enumerate() {
            ecols[0][r] = Gl(v & 0xFFFF);
            ecols[1][r] = Gl((v >> 16) & 0xFFFF);
            ecols[2][r] = Gl((v >> 32) & 0xFFFF);
            ecols[3][r] = Gl(v >> 48);
            ecols[e::COUNT][r] = *cnt;
        }
        for r in 0..esz {
            for c in 0..e::CELLS {
                all.range(E_WIDTHS[c], ecols[c][r].0, Gl::ONE, || format!("exception row {r}, cell {c}"));
            }
        }
        self.ecols = ecols;
        self.count_range = all.range_counts;
        self.count_gelu = all.gelu;
        self.count_shift = shift;
        self.missing = all.missing;
    }

    /// The request's committed vector, in the layout of `layout::request_layout`.
    pub fn vector(&self) -> Vec<Gl> {
        let l = request_layout(self.log_t, self.log_e);
        let mut v = vec![Gl::ZERO; 1 << l.n];
        for &(seg, log, off) in &l.segs {
            let src: &[Gl] = match seg {
                Seg::U(c) => &self.ucols[c],
                Seg::A => &self.acol,
                Seg::P(c) => &self.pcols[c],
                Seg::E(c) => &self.ecols[c],
                Seg::CountRange => &self.count_range,
                Seg::CountGelu => &self.count_gelu,
                Seg::CountShift => &self.count_shift,
            };
            assert_eq!(src.len(), 1 << log, "segment {seg:?}");
            v[off..off + src.len()].copy_from_slice(src);
        }
        v
    }

    /// Element `(t, i)`'s committed values, as integers where they are canonical.
    pub fn cells(&self, tt: usize, i: usize) -> [u64; u::COLUMNS] {
        let x = (tt << F_LOG) + i;
        core::array::from_fn(|c| self.ucols[c][x].0)
    }

    pub fn set_cells(&mut self, tt: usize, i: usize, c: &[u64; u::COLUMNS]) {
        let x = (tt << F_LOG) + i;
        for (col, &v) in self.ucols.iter_mut().zip(c.iter()) {
            assert!(v < G);
            col[x] = Gl(v);
        }
    }
}
