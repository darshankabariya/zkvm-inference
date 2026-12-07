//! The verifier of build B's first slice (milestone M15, docs/07-stage4-build-b.md, section 8): the
//! field, the transcript and hashes, the sumchecks, the lookup argument, the matrix product and the
//! openings. It depends on no part of SP1: the permutation of the tree and the transcript is a trait
//! ([`sponge::Perm16`]) that the program running the verifier provides. `no_std`, so the same code runs
//! natively and in a zkVM's guest.
//!
//! **No security claim.** This code is a measurement of cost. Nothing here is claimed to be sound or
//! secure, and no parameter is claimed to give a level of security.
#![no_std]
extern crate alloc;

#[cfg(feature = "count")]
pub mod count;
pub mod field;
pub mod layout;
pub mod reader;
pub mod relations;
pub mod sponge;
pub mod sumcheck;
pub mod tables;
pub mod verifier;
