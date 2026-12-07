//! The prover of build B's first slice (milestone M15, docs/07-stage4-build-b.md, section 8), on the
//! CPU. It writes the proof that `tensor-verify` reads; [`prover::prove`] follows the verifier's steps
//! one by one. Generic in the permutation of the tree and the transcript, as the verifier is: the host
//! gives it SP1's Poseidon2 computed natively, the tests a stand-in.
//!
//! **No security claim.** This code measures what a prover of this kind costs. Nothing here is claimed
//! to be sound or secure.
pub mod merkle;
pub mod ntt;
pub mod poly;
pub mod prover;
pub mod slice;
pub mod synthetic;
pub mod witness;
