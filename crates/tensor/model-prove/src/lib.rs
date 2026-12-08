//! The prover of build B's whole request of GPT-2 (roadmap item 14, milestone M18), on the CPU.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`store`] | the committed values: a column's boxes found from its places, a commitment's vector laid out with its segments in it, an input's values over its domain's variables |
//! | [`witness`] | the witness of the whole model from crates/model's weights file and primitives: the embedding, the blocks, the final norm, the logits and the arg-max; `R`'s values |
//! | [`zero`] | the zero-check of a domain inside its boxes |
//! | [`gkr`] | one lookup argument's tree, layer by layer |
//! | [`tamper`] | the tamper cases of milestone M18 |
//! | [`product`] | a product's sumcheck, its operands' columns read through their slots |
//! | [`commit`] | the commitments, the batching and the openings, holding no codeword between them |
//! | [`prover`] | the proof, in the order of tensor-model's verifier |
//!
//! **No security claim.** This code measures what a prover of this kind costs. Nothing here is claimed to be
//! sound or secure.
pub mod commit;
pub mod gkr;
pub mod product;
pub mod prover;
pub mod store;
pub mod tamper;
pub mod witness;
pub mod zero;
