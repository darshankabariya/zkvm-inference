//! Build B beyond the first slice (roadmap item 14; docs/07-stage4-build-b.md, sections 3 and 12): a
//! statement as build B proves it, written as data, and one verifier for any statement so written.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`circuit`] | the description: committed segments, domains with their inputs, products, tables, and the layouts of the two commitments and of the lookup argument's tree |
//! | [`terms`] | the relations and lookups of a domain at one index, with the gadgets of section 3 (rounding, clamps, the flag of three values, the exceptions), in the modes the prover and the verifier need |
//! | [`small`] | the small table the verifier evaluates itself: the rows of the rounding gadget for each shift, and the powers of four of LayerNorm |
//! | [`block`] | one block of GPT-2 124M (`SPEC-0003`, sections 4.3 to 4.8) as domains and products, at any size |
//! | [`verify`] | the verifier |
//!
//! The field, the transcript, the hashes, the sumcheck, the lookup argument's tree, the batching and the
//! openings are those of the first slice (`tensor-verify`), unchanged.
//!
//! **No security claim.** Nothing here is claimed to be sound or secure, and no parameter is claimed to
//! give a level of security.
#![no_std]
extern crate alloc;

pub mod block;
pub mod circuit;
pub mod small;
pub mod terms;
pub mod verify;
