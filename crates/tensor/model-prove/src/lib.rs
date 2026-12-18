//! The prover of build B's whole request of GPT-2 (roadmap item 14, milestones M18 and M19), on the CPU.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`store`] | the committed values: a column's boxes found from its places, a list of segments held in memory or in a file mapped into memory (M19), a commitment's vector laid out with its segments in it, an input's values over its domain's variables |
//! | [`witness`] | the witness of the whole model from crates/model's weights file and primitives: the embedding, the blocks, the final norm, the logits and the arg-max; `R`'s values |
//! | [`rotary`] | the witness of the rotated decoders' template from crates/gemma3's weights file and forward pass (M29), and `R`'s values |
//! | [`zero`] | the zero-check of a domain inside its boxes, and the sumcheck of a cut domain's lookups at a further argument's point (M19) |
//! | [`gkr`] | one lookup argument's tree, layer by layer |
//! | [`tamper`] | the tamper cases of milestones M18 and M19 |
//! | [`product`] | a product's sumcheck, its operands' columns read through their slots |
//! | [`commit`] | the commitments, the batching and the openings, holding no codeword between them; since M19 a column, or eight, at a time |
//! | [`engine`] | the passes another engine can take: the commitment, a lookup argument, a zero-check, the batching, an opening; the CPU's (M20) |
//! | [`prover`] | the proof, in the order of tensor-model's verifier, with the CPU's passes or another engine's |
//! | [`widths`] | the width at which a card holds each value: a class from the value's form, never from the value (M38) |
//!
//! **No security claim.** This code measures what a prover of this kind costs. Nothing here is claimed to be
//! sound or secure.
pub mod commit;
pub mod engine;
pub mod gkr;
pub mod ops;
pub mod product;
pub mod prover;
pub mod rotary;
pub mod rstream;
pub mod store;
pub mod tamper;
pub mod widths;
pub mod witness;
pub mod zero;
