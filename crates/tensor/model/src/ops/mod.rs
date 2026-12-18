//! The operation library (milestone M28, docs/07-stage4-build-b.md, section 15): each operation of a model is one
//! module, and a model's statement is its decoder's template ([`crate::gpt2::model`]) calling them slot after
//! slot, as its description ([`crate::desc`]) says.
//!
//! **What a module holds.** For each operation:
//!
//! | Part | Where |
//! |---|---|
//! | its cells: the columns of its domains, and its own columns' places | here, `cols`; the places of its kinds' cells in tensor-full's `block` and in [`crate::kinds`] |
//! | its relations and its tables | its kinds ([`crate::kinds::Kind`]): their relations and the tables they look up ([`KINDS`]) |
//! | its part of the statement | here, `domains` (each domain's inputs and boxes) and `products` |
//! | its part of the guest's verifier | its relations, which the verifier evaluates through [`crate::kinds::Kind`]; the public values its domains read ([`crate::pubs`]) |
//! | its prover's part | `tensor_model_prove::ops`, a module of the same name: the witness of its cells |
//! | its tamper cases | `tensor_model_prove::tamper`, each case under its module's name |
//!
//! **The modules built.** GPT-2's eight operations of library v1 in seven modules: [`embedding`] (with learned
//! positions), [`layernorm`], [`linear`], [`attention`], [`activation`], [`residual`], [`head`]; the tables'
//! columns and the exceptions' domain are the statement's own ([`Cx::tables_cols`]). Since milestone M29, Gemma 3's
//! (`SPEC-0004`) in the template of the rotated decoders ([`crate::rotary`]): three modules more, [`rmsnorm`] (the
//! norms with their gain plus one, the norms on the queries and keys, and the final norm), [`rotation`] (its two
//! bases, the tables in `R`) and [`gated`] (GELU's tanh form of one half times the other); and, in the modules
//! GPT-2's operations have, the forms Gemma 3 needs: the embedding scaled by its constants and no learned
//! positions ([`embedding`]); the queries, keys and values without biases, a head's size apart from the width, and
//! the multipliers of the queries and keys read as views ([`linear`]); keys and values shared by a group of query
//! heads and the sliding window ([`attention`]); the norms after each half block ([`residual`]); the head after
//! RMSNorm ([`head`]). Each template calls the functions of its own; GPT-2's statement is the one before the
//! library, digest for digest.
//!
//! **Adding an operation**: a module here with its `cols`, `domains` and `products`; a kind of
//! [`crate::kinds::Kind`] for each new relation, with its relations written once there and evaluated by the
//! verifier, the CPU prover (`tensor_model_prove`) and the card (`crates/tensor-card`, whose `card_kind` numbers the
//! kinds); its row in [`KINDS`]; a module of `tensor_model_prove::ops` for its witness; its tamper cases; its
//! operation built in [`crate::desc::Op::built`]; and the decoder's template given the slot the description names.
//! A relation of tensor-full's `block` is used as it is: the block's guest of milestone M17 shares it.
use alloc::vec;
use alloc::vec::Vec;
use tensor_full::block::{self as fb};
use tensor_full::small::SMALL_LOG;
use tensor_verify::layout::RANGE_LOG;

use crate::circuit::*;
use crate::gpt2::{At2, Dims, Sizes, WAt, EPS_WORD, GRID_LOG, HEADER_LOG};
use crate::kinds::Kind;

pub mod activation;
pub mod attention;
pub mod embedding;
pub mod gated;
pub mod head;
pub mod layernorm;
pub mod linear;
pub mod residual;
pub mod rmsnorm;
pub mod rotation;

/// Which module each kind of relation belongs to: GPT-2's, then those milestone M29 added for the rotated
/// decoders ([`crate::rotary`]).
pub const KINDS: [(&str, &[&str]); 11] = [
    ("embedding", &["emb row (Head)", "embed (Embed)", "embed of the rotated decoders (GEmbed)"]),
    ("layernorm", &["rows (LnRow)", "elements (Ln)"]),
    ("linear", &["q, k, v (Qkv)", "quantisation rows (QRow)"]),
    ("attention", &["heads (Head)", "scores (Scores)", "score rows (SRow)", "mix (Mix)"]),
    ("activation", &["mlp (Mlp)"]),
    ("residual", &["r1, r2 (Resid)", "r1, r2 with the norm before the addition (PostResid)"]),
    ("head", &["logits (Logits)"]),
    ("rmsnorm", &["rows (NormRow)", "elements (NormEl)", "rows of a norm without Quantise (StatRow)", "queries and keys (QkPre)"]),
    ("rotation", &["the heads' shifts (Head)", "rotated queries and keys (Rot)"]),
    ("gated", &["mlp (Gated)"]),
    ("the statement's own", &["exceptions (Exc)"]),
];

/// The columns of `R` and of the request, and their segments, as the statement makes them.
#[derive(Default)]
pub struct B {
    pub segs: Vec<SegSpec>,
    /// The first segment of each part of the request's commitment ([`crate::layout`], milestone M37), marked by
    /// [`B::part`] as the template makes its columns.
    pub parts: Vec<usize>,
    pub wsegs: Vec<SegSpec>,
    pub ccols: Vec<Col>,
    pub wcols: Vec<Col>,
    /// The most variables of a box ([`crate::circuit::boxes_capped`]): none in GPT-2's template, the commitment's
    /// column (2^24) in the rotated decoders' (milestone M29).
    pub cap: Option<u32>,
}

/// The boxes of a column, cut at `cap` variables if there is one ([`crate::circuit::boxes_capped`]).
fn cut(cap: Option<u32>, n: u32, sides: &[Side], seg: impl FnMut(u32) -> usize) -> Vec<Bx> {
    match cap {
        None => boxes_of(n, sides, seg),
        Some(c) => boxes_capped(n, sides, c, seg),
    }
}

impl B {
    /// A part of the request's commitment begins with the next segment made: the embedding's, each block's, the
    /// head's, the tables' ([`crate::layout`]).
    pub fn part(&mut self) {
        self.parts.push(self.segs.len());
    }
    pub fn ccol(&mut self, name: &'static str, n: u32, sides: &[Side]) -> usize {
        let segs = &mut self.segs;
        let boxes = cut(self.cap, n, sides, |log| {
            segs.push(SegSpec { name, log });
            segs.len() - 1
        });
        self.ccols.push(Col { name, n, boxes });
        self.ccols.len() - 1
    }
    pub fn wcol(&mut self, name: &'static str, n: u32, sides: &[Side]) -> usize {
        let segs = &mut self.wsegs;
        let boxes = cut(self.cap, n, sides, |log| {
            segs.push(SegSpec { name, log });
            segs.len() - 1
        });
        self.wcols.push(Col { name, n, boxes });
        self.wcols.len() - 1
    }
    /// `count` columns of one shape. Their boxes are the same but for their segments: they are made once, and
    /// each further column takes a copy with its own segments, in the order `ccol` gives them (milestone M24).
    pub fn ccols(&mut self, name: &'static str, n: u32, sides: &[Side], count: usize) -> Vec<usize> {
        if count == 0 {
            return Vec::new();
        }
        let first = self.ccol(name, n, sides);
        let mut out = Vec::with_capacity(count);
        out.push(first);
        for _ in 1..count {
            let mut boxes = self.ccols[first].boxes.clone();
            for bx in &mut boxes {
                self.segs.push(SegSpec { name, log: bx.vars.len() as u32 });
                bx.seg = self.segs.len() - 1;
            }
            self.ccols.push(Col { name, n, boxes });
            out.push(self.ccols.len() - 1);
        }
        out
    }
}

/// A domain's own columns, each over all its indices.
pub fn own(cols: &[usize], n: u32) -> Vec<Src> {
    cols.iter().map(|&c| Src::C(c, span(0, n))).collect()
}

/// Columns `at..at + n` of `cols` over the map `m`.
pub fn of(cols: &[usize], at: usize, n: usize, m: &[At]) -> Vec<Src> {
    cols[at..at + n].iter().map(|&c| Src::C(c, m.to_vec())).collect()
}

pub fn cat(a: Vec<At>, b: Vec<At>) -> Vec<At> {
    let mut a = a;
    a.extend(b);
    a
}

pub fn opd(parts: &[(Ref, i64)], offset: i64, slots: Vec<Slot>) -> Opd {
    Opd::Cols { parts: parts.to_vec(), offset, slots }
}

pub fn cat_s(parts: &[Vec<Slot>]) -> Vec<Slot> {
    parts.iter().flatten().copied().collect()
}

/// The residual stream's cells as an operation leaves them: two cells, `e0 + 2^16 e1` the value plus its
/// bound, over `(j, t)`.
pub type Stream = (usize, usize);

/// The statement as the modules build it: the sizes and their logarithms, the columns, the domains and the
/// products so far.
pub struct Cx {
    pub s: Sizes,
    pub dims: Dims,
    pub b: B,
    pub w: WAt,
    pub cols: Vec<Vec<usize>>,
    pub at: At2,
    pub zmax: Vec<usize>,
    pub counts: [usize; 5],
    pub domains: Vec<Domain<Kind>>,
    pub products: Vec<Product>,
    pub np: usize,
    pub bdims: fb::Dims,
    pub lt: u32,
    pub lr: u32,
    pub le: u32,
    pub dl: u32,
    pub fl: u32,
    pub hl: u32,
    pub vl: u32,
    pub dhl: u32,
    /// `(j, t)`, `(i, t)`, `(j, r, h)`, `(r, h)`, `(j, t')`, `(v, t')`.
    pub el: u32,
    pub ml: u32,
    pub sl: u32,
    pub rl: u32,
    pub hrl: u32,
    pub vrl: u32,
    /// The causal squares' sides, and the boxes of the domains over `n_embd`, `d_mlp` and the scores.
    pub sq: [Side; 2],
    pub in_d: Vec<(Pub, Vec<At>)>,
    pub in_f: Vec<(Pub, Vec<At>)>,
    pub in_sq: Vec<(Pub, Vec<At>)>,
    /// The header's word of the norms' epsilon.
    pub eps_map: Vec<At>,
}

impl Cx {
    /// A statement for a model of sizes `s` at a request's sizes `dims`, with `R`'s columns laid out by
    /// `weights`.
    pub fn new(s: Sizes, dims: Dims, weights: fn(&mut B, &Sizes) -> WAt) -> Cx {
        s.check();
        dims.check(&s);
        let (lt, lr, le) = (dims.log_t, dims.log_r, dims.log_e);
        let (dl, fl, hl, vl) = (s.d_log(), s.f_log(), s.h_log(), s.v_log());
        let mut b = B::default();
        let w = weights(&mut b, &s);
        let g = lt.min(GRID_LOG);
        let j_hi: Vec<u32> = (lt - g..lt).collect();
        let r_hi: Vec<u32> = (2 * lt - g..2 * lt).collect();
        let sl = 2 * lt + hl;
        let sq = [Side::squares(&j_hi, &r_hi), Side::of(2 * lt, s.heads)];
        let mut causal_map = j_hi.iter().map(|&k| At::V(k)).collect::<Vec<_>>();
        causal_map.extend(r_hi.iter().map(|&k| At::V(k)));
        let mut in_sq = vec![(Pub::Below(s.heads as u64), span(2 * lt, sl))];
        if g > 0 {
            in_sq.insert(0, (Pub::Causal, causal_map));
        }
        Cx {
            s,
            dims,
            b,
            w,
            cols: Vec::new(),
            at: At2::default(),
            zmax: Vec::new(),
            counts: [0; 5],
            domains: Vec::new(),
            products: Vec::new(),
            np: 0,
            bdims: s.block(lt, le),
            lt,
            lr,
            le,
            dl,
            fl,
            hl,
            vl,
            dhl: s.dh_log,
            el: dl + lt,
            ml: fl + lt,
            sl,
            rl: lt + hl,
            hrl: dl + lr,
            vrl: vl + lr,
            sq,
            in_d: vec![(Pub::Below(s.d as u64), span(0, dl))],
            in_f: vec![(Pub::Below(s.f as u64), span(0, fl))],
            in_sq,
            eps_map: bits(EPS_WORD, HEADER_LOG),
        }
    }

    /// A domain of `count` columns, each of 2^`n` cells cut by `sides`.
    pub fn dom(&mut self, name: &'static str, n: u32, sides: &[Side], count: usize) -> usize {
        let c = self.b.ccols(name, n, sides, count);
        self.cols.push(c);
        self.cols.len() - 1
    }

    /// The side of the heads, starting at variable `lo`.
    pub fn heads_side(&self, lo: u32) -> Side {
        Side::of(lo, self.s.heads)
    }

    /// The boxes of a domain over the heads, starting at variable `lo`.
    pub fn in_h(&self, lo: u32) -> Vec<(Pub, Vec<At>)> {
        vec![(Pub::Below(self.s.heads as u64), span(lo, lo + self.hl))]
    }

    /// The columns of block `l`'s domain `k` (of [`bd`]).
    pub fn c(&self, l: usize, k: usize) -> &[usize] {
        &self.cols[self.at.blocks[l][k]]
    }

    /// A domain's relations and inputs, in the order of its columns.
    pub fn add(&mut self, name: &'static str, n: u32, degree: u32, kind: Kind, inputs: Vec<Src>, inside: Vec<(Pub, Vec<At>)>) {
        self.domains.push(Domain { name, n, degree, inputs, kind, inside });
    }

    /// The next product's place.
    pub fn place(&mut self) -> usize {
        self.np += 1;
        self.np - 1
    }

    /// The tables' own columns: the exceptions' domain, and each table's count.
    pub fn tables_cols(&mut self) {
        let rows: [Side; 0] = [];
        self.at.exc = self.dom("exceptions", self.le, &rows, fb::exc::COLS);
        self.counts = [
            self.b.ccol("count range", RANGE_LOG, &rows),
            self.b.ccol("count GELU", self.s.gelu_log, &rows),
            self.b.ccol("count exceptions", self.le, &rows),
            self.b.ccol("count small", SMALL_LOG, &rows),
            self.b.ccol("count EXP", self.s.exp_log(), &rows),
        ];
    }

    /// The exceptions' domain: each exception found, below 2^63.
    pub fn tables_domain(&mut self) {
        let i = own(&self.cols[self.at.exc], self.le);
        self.add("exceptions", self.le, 2, Kind::B(fb::Kind::Exc), i, Vec::new());
    }
}
