//! The integer Gemma 3 forward pass of `specs/SPEC-0004-integer-gemma3.md` (milestone M10).
//!
//! A second model beside the integer GPT-2 of `intgpt2_model`, under the same rules: integers
//! only, `no_std` with `alloc`, and every matrix product through the trait
//! [`intgpt2_model::Products`], so that the checked guest replaces the products of this model
//! exactly as it replaces those of the other. What SPEC-0004 takes from SPEC-0003 unchanged is
//! not written again: the scalar helpers, Quantise, requantisation, GELU, the attention weights
//! and the arg-max rule are those of [`intgpt2_model::prim`], and [`intgpt2_model::Logits`],
//! [`intgpt2_model::Observer`] and [`intgpt2_model::Error`] serve both models. Section numbers
//! in the comments of this crate are those of SPEC-0004.
//!
//! - [`consts`]: the constants that differ from those of SPEC-0003 (section 3).
//! - [`prim`]: RMSNorm and the rotation (sections 4.3 and 4.6).
//! - [`weights`]: the weights file (section 5).
//! - [`forward`]: the forward pass (section 4).
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod consts;
pub mod forward;
pub mod prim;
pub mod weights;

pub use forward::{greedy, Model, State};
pub use weights::{Config, Weights, MAGIC};

/// Which integer forward pass this crate implements (SPEC-0004, section 2).
pub const SEMANTICS_ID: &str = "intgemma3-v1";
