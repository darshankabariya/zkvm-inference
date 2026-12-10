//! The prover of build B beyond the first slice (roadmap item 14), on the CPU.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`zero`] | the zero-check of a domain, for any relations, with inputs over any of the domain's variables |
//! | [`product`] | a product's sumcheck: each operand bound to the output's point, then Thaler's rounds |
//! | [`gkr`] | the lookup argument's tree proved layer by layer, and each segment's leaves at the tree's point |
//! | [`prover`] | the proof of a statement written as a `Circuit`, in the order of tensor-full's verifier |
//! | [`gpt2`] | the witness of one block of the integer GPT-2 and the block's part of `R` |
//! | [`tamper`] | the tamper cases of milestone M17 |
//!
//! **No security claim.** This code measures what a prover of this kind costs. Nothing here is claimed to be
//! sound or secure.
pub mod gkr;
pub mod gpt2;
pub mod product;
pub mod prover;
pub mod tamper;
pub mod zero;
