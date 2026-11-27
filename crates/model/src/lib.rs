//! The integer GPT-2 forward pass of `specs/SPEC-0003-integer-gpt2.md`.
//!
//! Integers only: there is no floating-point type or operation in this crate. It is `no_std` with
//! `alloc` and has no dependencies, so that the same source can be compiled natively and for a
//! zkVM guest. Section numbers in the comments are those of SPEC-0003.
//!
//! - [`consts`]: the constants of the scheme (section 3).
//! - [`prim`]: the primitives (section 4.1 and the row operations of sections 4.3 to 4.10).
//! - [`weights`]: the weights file (section 5).
//! - [`product`]: the matrix products (section 7). Every product of the forward pass goes through
//!   the [`product::Products`] trait, so that a hinted result can be checked there instead of
//!   being computed, without touching the rest (`crates/check`, since milestone M3).
//! - [`forward`]: the forward pass itself (section 4).
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod consts;
pub mod forward;
pub mod prim;
pub mod product;
pub mod weights;

pub use forward::{greedy, Logits, Model, NoObserver, Observer, Stage, State};
pub use product::{Direct, Kind, ProductId, Products};
pub use weights::{Config, Error, Weights};

/// Which integer forward pass this crate implements (SPEC-0003, section 2).
pub const SEMANTICS_ID: &str = "intgpt2-v1";

// Milestone M10, a second architecture: the sizes of a model's products, from which
// `intgpt2_check` counts the hints of a request. Added below everything else, so that no line of
// the integer GPT-2 moved. The integer Gemma 3 of SPEC-0004 is a crate of its own, ../gemma3.
pub mod shape;

pub use shape::Shape;
