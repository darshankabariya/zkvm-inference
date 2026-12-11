//! The integer Llama 3 forward pass of `specs/SPEC-0005-integer-llama3.md` (roadmap item 23, milestone M30).
//!
//! A third model beside the integer GPT-2 of `intgpt2_model` and the integer Gemma 3 of `intgemma3_model`, under
//! the same rules: integers only, `no_std` with `alloc`, and every matrix product through the trait
//! [`intgpt2_model::Products`]. What SPEC-0005 takes from SPEC-0003 unchanged is not written again: the scalar
//! helpers, Quantise, requantisation, the activation's rule (here with the table `SILU`), the attention weights and
//! the arg-max rule are those of [`intgpt2_model::prim`]; RMSNorm and the rotation, which it takes from SPEC-0004,
//! are those of [`intgemma3_model::prim`]; [`intgpt2_model::Logits`], [`intgpt2_model::Observer`] and
//! [`intgpt2_model::Error`] serve the three models. Section numbers in the comments of this crate are those of
//! SPEC-0005.
//!
//! - [`consts`]: the constants of section 3 that are not those of SPEC-0003.
//! - [`weights`]: the weights file (section 5).
//! - [`forward`]: the forward pass (section 4).
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod consts;
pub mod forward;
pub mod weights;

pub use forward::{greedy, Model, State};
pub use weights::{Config, Weights, MAGIC};

/// Which integer forward pass this crate implements (SPEC-0005, section 2).
pub const SEMANTICS_ID: &str = "intllama3-v1";
