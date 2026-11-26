//! The matrix products of mode checked: every result is taken from the hints and checked.
//!
//! [`Checked`] implements the trait `Products` of `intgpt2_model`. The forward pass does not know
//! that it is not computing its products: it calls `linear`, `scores` and `mix` as always, and
//! finds in the output slice the next hinted values, which this implementation has checked against
//! the operands before it returns.
//!
//! State is kept across the calls of the forward pass, so that a request cut into several calls
//! (`crate::request::calls`) costs what one call would: the pass over a weight matrix is made at
//! the first product with that matrix and never again, and the running sums of the attention
//! checks go on where the call before left them.

use alloc::vec::Vec;

use intgpt2_model::product::packed_len;
use intgpt2_model::{Config, Kind, ProductId, Products};

use crate::challenge::{challenges, Label, Seed};
use crate::checks::{Linear, Mix, Scores};
use crate::request::hint_len;

/// Why a run in mode checked is rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The hints do not have the number of values the request implies.
    Length {
        expected: Option<usize>,
        found: usize,
    },
    /// A check failed: the hinted result of this product at this position is not the product.
    Check {
        kind: Kind,
        block: usize,
        head: usize,
        position: usize,
    },
    /// The forward pass asked for a product that the request does not have at this point: other
    /// positions, another shape, or more values than the hints hold.
    Order {
        kind: Kind,
        block: usize,
        head: usize,
    },
    /// The forward pass ended and hints are left over.
    Unused { left: usize },
}

/// A part of a product call that the guest counts cycles for. Everything else inside a call is
/// the check proper: the sums over the hinted values and the operands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Copying the hinted values into the output of the product.
    Take,
    /// Deriving the challenge vectors of a check, at the first product that needs them.
    Challenges,
    /// The one pass over a weight matrix.
    WeightPass,
}

/// Receives the start and the end of each [`Part`]. The guest prints marker lines for SP1's cycle
/// tracker; natively nothing happens.
pub trait Marks {
    fn start(&mut self, _part: Part, _kind: Kind) {}
    fn end(&mut self, _part: Part, _kind: Kind) {}
}

/// Marks nothing.
pub struct NoMarks;

impl Marks for NoMarks {}

/// What a run did, counted as it went. One multiply-accumulate is one term of one sum of a check,
/// taken with both challenges: two products of an integer with a field element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    /// Hinted values taken.
    pub hints: u64,
    /// Pairs of challenges derived.
    pub challenges: u64,
    /// Multiply-accumulates of the passes over the weight matrices.
    pub weight_pass: u64,
    /// Multiply-accumulates of the per-position sums of the checks of products 1, 4, 5, 6 and 7.
    pub linear_rows: u64,
    /// Multiply-accumulates of the two attention checks.
    pub attention: u64,
}

/// Takes every product from the hints and checks it. `'h`: the hints.
pub struct Checked<'h, M: Marks = NoMarks> {
    seed: Seed,
    hints: &'h [i32],
    at: usize,
    /// Positions of the request: the length of the challenge vectors of the scores checks.
    positions: usize,
    n_layer: usize,
    n_head: usize,
    /// Four per block (products 1, 4, 5, 6), then the output head.
    linear: Vec<Option<Linear>>,
    /// One per block and head.
    scores: Vec<Option<Scores>>,
    mix: Vec<Option<Mix>>,
    failure: Option<Failure>,
    panic_on_failure: bool,
    marks: M,
    stats: Stats,
}

impl<'h, M: Marks> Checked<'h, M> {
    /// `hints`: every hinted value of the request, in the order of SPEC-0002, section 8. `seed`
    /// must have been derived from a digest of exactly these hints. Fails if the hints do not have
    /// the length that a request of `p` prompt and `r` reply tokens implies for this model.
    pub fn new(
        seed: Seed,
        hints: &'h [i32],
        cfg: &Config,
        p: usize,
        r: usize,
        marks: M,
    ) -> Result<Self, Failure> {
        let expected = hint_len(cfg, p, r);
        if expected != Some(hints.len()) {
            return Err(Failure::Length {
                expected,
                found: hints.len(),
            });
        }
        let heads = cfg.n_layer * cfg.n_head;
        Ok(Checked {
            seed,
            hints,
            at: 0,
            positions: p + r,
            n_layer: cfg.n_layer,
            n_head: cfg.n_head,
            linear: (0..4 * cfg.n_layer + 1).map(|_| None).collect(),
            scores: (0..heads).map(|_| None).collect(),
            mix: (0..heads).map(|_| None).collect(),
            failure: None,
            panic_on_failure: false,
            marks,
            stats: Stats::default(),
        })
    }

    /// Makes the first failure a panic instead of something [`Checked::finish`] reports. The guest
    /// asks for this: a panic is how it rejects.
    pub fn panic_on_failure(mut self) -> Self {
        self.panic_on_failure = true;
        self
    }

    /// Call when the forward pass is over. Fails if a check failed or if hints are left over.
    pub fn finish(mut self) -> Result<Stats, Failure> {
        if self.at != self.hints.len() {
            self.fail(Failure::Unused {
                left: self.hints.len() - self.at,
            });
        }
        match self.failure {
            Some(f) => Err(f),
            None => Ok(self.stats),
        }
    }

    fn fail(&mut self, failure: Failure) {
        if self.panic_on_failure {
            panic!("mode checked rejects: {failure:?}");
        }
        self.failure.get_or_insert(failure);
    }

    /// Copies the next hinted values into `out`. False, with `out` zeroed, if the hints end first.
    fn take(&mut self, kind: Kind, out: &mut [i32]) -> bool {
        self.marks.start(Part::Take, kind);
        let ok = match self.hints.get(self.at..self.at + out.len()) {
            Some(src) => {
                out.copy_from_slice(src);
                self.at += out.len();
                self.stats.hints += out.len() as u64;
                true
            }
            None => {
                out.fill(0);
                false
            }
        };
        self.marks.end(Part::Take, kind);
        ok
    }

    fn derive(&mut self, kind: Kind, block: usize, head: usize, len: usize) -> Vec<[u64; 2]> {
        self.marks.start(Part::Challenges, kind);
        let r = challenges(&self.seed, Label::new(kind, block, head), len);
        self.marks.end(Part::Challenges, kind);
        self.stats.challenges += len as u64;
        r
    }
}

impl<M: Marks> Products for Checked<'_, M> {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        let order = Failure::Order {
            kind: id.kind,
            block: id.layer,
            head: 0,
        };
        let slot = match id.kind {
            Kind::Attn => 4 * id.layer,
            Kind::Proj => 4 * id.layer + 1,
            Kind::Fc => 4 * id.layer + 2,
            Kind::MlpProj => 4 * id.layer + 3,
            Kind::Head => 4 * self.n_layer,
            Kind::Scores | Kind::Mix => usize::MAX,
        };
        let block_ok = id.kind == Kind::Head || id.layer < self.n_layer;
        if slot == usize::MAX || !block_ok || !self.take(id.kind, y) {
            y.fill(0);
            return self.fail(order);
        }
        if self.linear[slot].is_none() {
            // The first product with this matrix: its challenges, and the one pass over it.
            let r = self.derive(id.kind, id.layer, 0, rows);
            self.marks.start(Part::WeightPass, id.kind);
            self.linear[slot] = Some(Linear::new(w, n, r));
            self.marks.end(Part::WeightPass, id.kind);
            self.stats.weight_pass += (rows * n) as u64;
        }
        let check = self.linear[slot].as_ref().unwrap();
        if check.r.len() != rows || check.v.len() != n {
            return self.fail(order);
        }
        let new = y.len() / rows;
        let bad = x
            .chunks_exact(n)
            .zip(y.chunks_exact(rows))
            .position(|(xr, yr)| !check.row(xr, yr));
        self.stats.linear_rows += (new * (rows + n)) as u64;
        if let Some(t) = bad {
            self.fail(Failure::Check {
                kind: id.kind,
                block: id.layer,
                head: 0,
                position: id.first_row + t,
            });
        }
    }

    fn scores(
        &mut self,
        id: ProductId,
        q: &[i32],
        k: &[i32],
        d: usize,
        first: usize,
        s: &mut [i32],
    ) {
        let order = Failure::Order {
            kind: id.kind,
            block: id.layer,
            head: id.head,
        };
        let new = q.len() / d;
        let in_range = id.layer < self.n_layer && id.head < self.n_head;
        if !in_range || first + new > self.positions || !self.take(id.kind, s) {
            s.fill(0);
            return self.fail(order);
        }
        let slot = id.layer * self.n_head + id.head;
        if self.scores[slot].is_none() {
            let r = self.derive(id.kind, id.layer, id.head, self.positions);
            self.scores[slot] = Some(Scores::new(r, d));
        }
        let check = self.scores[slot].as_mut().unwrap();
        if check.seen != first || check.u.len() != d {
            return self.fail(order);
        }
        // Every row is processed even after a failure, so that the running sum stays the sum over
        // all positions seen.
        let (mut at, mut bad) = (0, None);
        for (row, qr) in q.chunks_exact(d).enumerate() {
            let i = first + row;
            let ok = check.row(&k[i * d..(i + 1) * d], qr, &s[at..at + i + 1]);
            at += i + 1;
            if !ok && bad.is_none() {
                bad = Some(i);
            }
        }
        self.stats.attention += (2 * new * d + packed_len(first, new)) as u64;
        if let Some(position) = bad {
            self.fail(Failure::Check {
                kind: id.kind,
                block: id.layer,
                head: id.head,
                position,
            });
        }
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        let order = Failure::Order {
            kind: id.kind,
            block: id.layer,
            head: id.head,
        };
        let new = o.len() / d;
        let in_range = id.layer < self.n_layer && id.head < self.n_head;
        if !in_range || !self.take(id.kind, o) {
            o.fill(0);
            return self.fail(order);
        }
        let slot = id.layer * self.n_head + id.head;
        if self.mix[slot].is_none() {
            let r = self.derive(id.kind, id.layer, id.head, d);
            self.mix[slot] = Some(Mix::new(r));
        }
        let check = self.mix[slot].as_mut().unwrap();
        if check.z.len() != first || check.r.len() != d || v.len() != (first + new) * d {
            return self.fail(order);
        }
        for vr in v[first * d..].chunks_exact(d) {
            check.value(vr);
        }
        let (mut at, mut bad) = (0, None);
        for (row, or) in o.chunks_exact(d).enumerate() {
            let i = first + row;
            if !check.row(&p[at..at + i + 1], or) && bad.is_none() {
                bad = Some(i);
            }
            at += i + 1;
        }
        self.stats.attention += (2 * new * d + packed_len(first, new)) as u64;
        if let Some(position) = bad {
            self.fail(Failure::Check {
                kind: id.kind,
                block: id.layer,
                head: id.head,
                position,
            });
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Milestone M10: a constructor that takes the sizes of the products from the model
// ---------------------------------------------------------------------------------------------
//
// Added below everything else, with no function above changed. `Checked::new` counts the hints
// with the sizes of the integer GPT-2. The checks themselves take every size from the call, so
// for a second architecture with the same seven kinds of product only that count differs
// (`SPEC-0004`, section 7.2).
//
// It is a function and not a method of `Checked`, on purpose. A further `impl` block in this
// module renumbers the implementations that the compiler derives in it, and with that the name
// of one symbol of the guest program of the integer GPT-2, which then is no longer the recorded
// file, though no instruction of it differs (`research/runs/M10-exit-test.md`).

/// [`Checked::new`] for a model that states the sizes of its products as a `Shape`: fails if the
/// hints do not have the length that a request of `p` prompt and `r` reply tokens implies for
/// those sizes (`crate::request::hint_len_of`). Everything else is as there.
pub fn with_shape<'h, M: Marks>(
    seed: Seed,
    hints: &'h [i32],
    shape: &intgpt2_model::Shape,
    p: usize,
    r: usize,
    marks: M,
) -> Result<Checked<'h, M>, Failure> {
    let expected = crate::request::hint_len_of(shape, p, r);
    if expected != Some(hints.len()) {
        return Err(Failure::Length {
            expected,
            found: hints.len(),
        });
    }
    let heads = shape.n_layer * shape.n_head;
    Ok(Checked {
        seed,
        hints,
        at: 0,
        positions: p + r,
        n_layer: shape.n_layer,
        n_head: shape.n_head,
        linear: (0..4 * shape.n_layer + 1).map(|_| None).collect(),
        scores: (0..heads).map(|_| None).collect(),
        mix: (0..heads).map(|_| None).collect(),
        failure: None,
        panic_on_failure: false,
        marks,
        stats: Stats::default(),
    })
}
