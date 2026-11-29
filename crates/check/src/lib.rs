//! The check of the matrix products (design 2): `specs/SPEC-0002-checked-matmul.md`.
//!
//! In mode checked the guest computes no matrix product. The host computes each one natively and
//! hands the results to the guest as hints; the guest checks every hinted result with a random
//! projection (Freivalds' check) and computes everything else itself. This crate is that check,
//! for the integer GPT-2 of `SPEC-0003`, and the host's side of it:
//!
//! - [`field`]: arithmetic in the field 2^61 - 1.
//! - [`challenge`]: the seed and the challenge vectors, derived from a hash of the model
//!   commitment, the semantics identifier, the prompt, the reply and a digest of all hints; and
//!   that digest, a sponge whose permutation, SP1's Poseidon2, comes in through the trait
//!   [`Sponge`] (milestone M7).
//! - [`checks`]: the check of a product with a weight matrix and the two attention checks.
//! - [`checked`]: [`Checked`], the implementation of `intgpt2_model::Products` that takes every
//!   result from the hints and checks it.
//! - [`request`]: the calls of the forward pass for a request, which fix the order of the hints,
//!   and the number of hints.
//! - [`record`]: [`Recording`], which computes the products and writes the hints down.
//!
//! **No security claim is made for any of this.** SPEC-0002 is a draft that nobody has reviewed.
//! Whether a wrong result can pass a check, how often, and what that means for a proof made with
//! this guest has not been worked out. The tests show that honest hints pass and that the changed
//! hints they try are rejected; they show nothing about a prover who chooses its hints with care.
//!
//! `no_std` with `alloc`, no unsafe code. Section numbers in the comments are those of SPEC-0002.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod challenge;
pub mod checked;
pub mod checks;
pub mod field;
pub mod record;
pub mod request;

pub use challenge::{
    challenges, digest, elements, Label, Seed, Sponge, ValuesDigest, RATE, SEED_TAG,
    VALUES_PER_BLOCK,
};
#[cfg(not(feature = "sums-uint256"))]
pub use checked::Checked;
pub use checked::{Failure, Marks, NoMarks, Part, Stats};
pub use field::{Pair, P};
pub use record::{hints_from_bytes, hints_to_bytes, Recording};
pub use request::{calls, hint_len, run, Call};

// Milestone M10: the count of the hints from the sizes that a model states (`request.rs`), beside
// `hint_len`, and the constructor of `Checked` that uses it (`checked.rs`), beside `Checked::new`.
#[cfg(not(feature = "sums-uint256"))]
pub use checked::with_shape as checked_with_shape;
pub use request::hint_len_of;

// Milestone M13 only: with the feature `sums-uint256`, which no recorded program has, `Checked` and
// `checked_with_shape` are those of `wide`, the check with its sums through a 256-bit multiply-add
// (SP1's `syscall_uint256_mul_with_carry` in the guest). Everything else is as above.
#[cfg(feature = "sums-uint256")]
pub mod wide;
#[cfg(feature = "sums-uint256")]
pub use wide::with_shape as checked_with_shape;
#[cfg(feature = "sums-uint256")]
pub use wide::Checked;
