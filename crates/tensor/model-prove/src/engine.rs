//! The passes of the prover that another engine can take (milestone M20): the commitment of a vector given a column
//! at a time, a lookup argument's leaves and tree, a domain's zero-check, the batching of the claims on a commitment,
//! and its opening. Each writes into the transcript what this crate's own pass writes; [`Cpu`] is this crate's
//! passes. `crates/tensor-card` gives the passes of a card, and its tests hold them to these, word for word.
//!
//! Since milestone M22 a zero-check is given what its inputs are made from ([`ZeroIn`]) and not the inputs laid
//! out, so that an engine that holds the cells lays them out itself, and the values of a column's boxes at a point
//! are a pass too ([`Engine::box_values`]): on a card both were the host's work, and most of the zero-checks' time.
use std::time::{Duration, Instant};

use tensor_full::terms::{Shape, MAX_COMPS};
use tensor_model::circuit::{Arg, Circuit, Col, Domain, Leaf, Product, Publics};
use tensor_model::kinds::Kind;
use tensor_prove::prover::Ctx;
use tensor_verify::field::Gl2;
use tensor_verify::layout::Layout;
use tensor_verify::sponge::Perm16;
use tensor_verify::verifier::Claim;

use crate::commit::{batch, commit, open, Columns, Com};
use crate::gkr::gkr;
use crate::product::{box_values, prove_product};
use crate::prover::{based, dense_of, indicator, tree_leaves};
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

/// What one zero-check's inputs are made from: the inputs of domain `d` that `need` names (the others are the
/// constant zero), and the indicator of its boxes.
pub struct ZeroIn<'a> {
    pub circ: &'a Circuit<Kind>,
    pub d: usize,
    pub cr: &'a Reader<'a>,
    pub wr: &'a Reader<'a>,
    pub y: &'a Store,
    pub pubs: &'a Publics<'a>,
    pub need: &'a [bool],
}

impl<'a> ZeroIn<'a> {
    pub fn dom(&self) -> &'a Domain<Kind> {
        &self.circ.domains[self.d]
    }

    /// The inputs and the indicator laid out on the host: in the base field, borrowed where they can be, until
    /// their first fold (`zero::Data`).
    pub fn laid(&self) -> (Vec<Input<'a>>, Option<Input<'static>>) {
        let inputs = dense_of(self.circ, self.d, self.cr, self.wr, self.y, self.pubs, self.need).into_iter().map(based).collect();
        (inputs, indicator(self.dom(), self.pubs).map(based))
    }
}

pub trait Engine {
    /// The commitment of `src` (commit.rs, `commit`).
    fn commit<P: Perm16 + Default + Sync>(&mut self, which: Which, src: &impl Columns) -> Com;
    /// One lookup argument (prover.rs, `tree_leaves`, then gkr.rs, `gkr`): its point, the segments' values `want`
    /// names, and the time its leaves took.
    fn argument<P: Perm16>(&mut self, cx: &mut Ctx<P>, name: &str, a: &ArgIn, want: &[(u32, usize)], strict: bool)
        -> (Vec<Gl2>, Vec<(Gl2, Gl2)>, Duration);
    /// A domain's zero-check (zero.rs, `zero_check`), its inputs laid out first: the point, the inputs' values
    /// there, the indicator's, and the time the host took to lay the inputs out.
    #[allow(clippy::too_many_arguments)]
    fn zero_check<P: Perm16>(
        &mut self,
        cx: &mut Ctx<P>,
        zi: &ZeroIn,
        z: &[Gl2],
        coeff: &[Gl2],
        gamma: Gl2,
        dpow: &[Gl2; MAX_COMPS],
        claim: Gl2,
        strict: bool,
    ) -> (Vec<Gl2>, Vec<Gl2>, Gl2, Duration);
    /// The values of the live boxes `boxes` of `col`, a column of `which`, at the column's point `x`
    /// (product.rs, `box_values`).
    fn box_values(&mut self, _which: Which, col: &Col, boxes: &[usize], x: &[Gl2], rd: &Reader) -> Vec<Gl2> {
        box_values(col, boxes, x, rd)
    }
    /// A product's sumcheck (product.rs, `prove_product`; milestone M38): its point, and the values of its operands'
    /// boxes.
    #[allow(clippy::too_many_arguments)]
    fn product<P: Perm16>(
        &mut self,
        cx: &mut Ctx<P>,
        circ: &Circuit<Kind>,
        prod: &Product,
        out: &[Gl2],
        claim: Gl2,
        cr: &Reader,
        wr: &Reader,
        pubs: &Publics,
        strict: bool,
    ) -> (Vec<Gl2>, Vec<Vec<Gl2>>, Vec<Vec<Gl2>>) {
        prove_product(cx, circ, prod, out, claim, cr, wr, pubs, strict)
    }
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

    fn zero_check<P: Perm16>(
        &mut self,
        cx: &mut Ctx<P>,
        zi: &ZeroIn,
        z: &[Gl2],
        coeff: &[Gl2],
        gamma: Gl2,
        dpow: &[Gl2; MAX_COMPS],
        claim: Gl2,
        strict: bool,
    ) -> (Vec<Gl2>, Vec<Gl2>, Gl2, Duration) {
        let t0 = Instant::now();
        let (inputs, ins) = zi.laid();
        let laid = t0.elapsed();
        let dom = zi.dom();
        let (rho, vals, w) = zero_check(cx, &dom.kind, dom.degree as usize, z, inputs, ins, coeff, gamma, dpow, claim, strict);
        (rho, vals, w, laid)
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
