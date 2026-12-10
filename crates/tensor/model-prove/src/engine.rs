//! The passes of the prover that another engine can take (milestone M20): the commitment of a vector given a column
//! at a time, a lookup argument's leaves and tree, a domain's zero-check, the batching of the claims on a commitment,
//! and its opening. Each writes into the transcript what this crate's own pass writes; [`Cpu`] is this crate's
//! passes. `crates/tensor-card` gives the passes of a card, and its tests hold them to these, word for word.
use std::time::{Duration, Instant};

use tensor_full::terms::{Shape, MAX_COMPS};
use tensor_model::circuit::{Arg, Circuit, Leaf, Publics};
use tensor_model::kinds::Kind;
use tensor_prove::prover::Ctx;
use tensor_verify::field::Gl2;
use tensor_verify::layout::Layout;
use tensor_verify::sponge::Perm16;
use tensor_verify::verifier::Claim;

use crate::commit::{batch, commit, open, Columns, Com};
use crate::gkr::gkr;
use crate::prover::tree_leaves;
use crate::store::{Reader, Store};
use crate::zero::{zero_check, Input};

/// Which committed vector a pass reads: the request's, or `R`'s.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Which {
    Request,
    Weights,
}

/// What one lookup argument's leaves are made from.
pub struct ArgIn<'a> {
    pub circ: &'a Circuit<Kind>,
    pub shapes: &'a [Shape],
    pub arg: &'a Arg,
    pub tree: &'a Layout<Leaf>,
    pub cr: &'a Reader<'a>,
    pub wr: &'a Reader<'a>,
    pub y: &'a Store,
    pub pubs: &'a Publics<'a>,
    pub gamma: Gl2,
    pub eps: Gl2,
    pub dpow: &'a [Gl2; MAX_COMPS],
    /// Gives back the pages of a mapped store that the leaves read (`Columns::release`, `Store::release`), once
    /// the leaves are made and before the tree is (milestone M19).
    pub release: &'a dyn Fn(),
}

pub trait Engine {
    /// The commitment of `src` (commit.rs, `commit`).
    fn commit<P: Perm16 + Default + Sync>(&mut self, which: Which, src: &impl Columns) -> Com;
    /// One lookup argument (prover.rs, `tree_leaves`, then gkr.rs, `gkr`): its point, the segments' values `want`
    /// names, and the time its leaves took.
    fn argument<P: Perm16>(&mut self, cx: &mut Ctx<P>, name: &str, a: &ArgIn, want: &[(u32, usize)], strict: bool)
        -> (Vec<Gl2>, Vec<(Gl2, Gl2)>, Duration);
    /// A domain's zero-check (zero.rs, `zero_check`).
    #[allow(clippy::too_many_arguments)]
    fn zero_check<'a, P: Perm16>(
        &mut self,
        cx: &mut Ctx<P>,
        kind: &Kind,
        degree: usize,
        z: &[Gl2],
        inputs: Vec<Input<'a>>,
        ins: Option<Input<'a>>,
        coeff: &[Gl2],
        gamma: Gl2,
        dpow: &[Gl2; MAX_COMPS],
        claim: Gl2,
        strict: bool,
    ) -> (Vec<Gl2>, Vec<Gl2>, Gl2);
    /// The claims on a commitment reduced to one point (commit.rs, `batch`).
    fn batch<P: Perm16>(&mut self, cx: &mut Ctx<P>, which: Which, src: &impl Columns, claims: &[Claim], strict: bool, hold: u32)
        -> (Vec<Gl2>, Gl2);
    /// The opening of a commitment at a point (commit.rs, `open`).
    #[allow(clippy::too_many_arguments)]
    fn open<P: Perm16 + Default + Sync>(
        &mut self,
        cx: &mut Ctx<P>,
        which: Which,
        com: &Com,
        src: &impl Columns,
        point: &[Gl2],
        value: Gl2,
        queries: usize,
        name: &str,
        strict: bool,
    );
}

/// The CPU: this crate's passes.
pub struct Cpu;

impl Engine for Cpu {
    fn commit<P: Perm16 + Default + Sync>(&mut self, _: Which, src: &impl Columns) -> Com {
        commit::<P>(src)
    }

    fn argument<P: Perm16>(&mut self, cx: &mut Ctx<P>, name: &str, a: &ArgIn, want: &[(u32, usize)], strict: bool)
        -> (Vec<Gl2>, Vec<(Gl2, Gl2)>, Duration) {
        let t0 = Instant::now();
        let (tp, tq) = tree_leaves(a.circ, a.shapes, a.arg, a.tree, a.cr, a.wr, a.y, a.pubs, a.gamma, a.eps, a.dpow);
        let took = t0.elapsed();
        (a.release)();
        let (z, got) = gkr(cx, name, tp, tq, want, strict);
        (z, got, took)
    }

    fn zero_check<'a, P: Perm16>(
        &mut self,
        cx: &mut Ctx<P>,
        kind: &Kind,
        degree: usize,
        z: &[Gl2],
        inputs: Vec<Input<'a>>,
        ins: Option<Input<'a>>,
        coeff: &[Gl2],
        gamma: Gl2,
        dpow: &[Gl2; MAX_COMPS],
        claim: Gl2,
        strict: bool,
    ) -> (Vec<Gl2>, Vec<Gl2>, Gl2) {
        zero_check(cx, kind, degree, z, inputs, ins, coeff, gamma, dpow, claim, strict)
    }

    fn batch<P: Perm16>(&mut self, cx: &mut Ctx<P>, _: Which, src: &impl Columns, claims: &[Claim], strict: bool, hold: u32)
        -> (Vec<Gl2>, Gl2) {
        batch(cx, src, claims, strict, hold)
    }

    fn open<P: Perm16 + Default + Sync>(
        &mut self,
        cx: &mut Ctx<P>,
        _: Which,
        com: &Com,
        src: &impl Columns,
        point: &[Gl2],
        value: Gl2,
        queries: usize,
        name: &str,
        strict: bool,
    ) {
        open(cx, com, src, point, value, queries, name, strict)
    }
}
