//! Build B's proof of a whole request (roadmap item 14, milestones M18 and M19; docs/07-stage4-build-b.md, sections 3
//! and 12): every operation of `SPEC-0003` on every position of a request, from the embedding to the
//! arg-max, with the sides that are not powers of two cut into boxes (Q32), the weights committed whole in
//! `R` (Q29), and the claim of `SPEC-0001`, section 10.
//!
//! | Module | What it holds |
//! |---|---|
//! | [`circuit`] | the description: committed columns cut into boxes, domains with their boxes and inputs, products with public operands, tables, lookup arguments (since M19 a domain whose lookups are more than a piece holds cut across them), and the layouts of the two commitments and of each argument's tree |
//! | [`layout`] | the request's commitment laid out block by block (since M37): the embedding's part, each block's, the head's, then the exceptions and the counts, each from a column boundary |
//! | [`pubs`] | the values the verifier computes itself: the causal mask, the bounds, the tokens' indicators, the shift of positions |
//! | [`kinds`] | the relations of the domains: a block's (tensor-full's `block::Kind`), the embedding's and the logits' with the arg-max |
//! | [`gpt2`] | GPT-2 124M as domains and products: `R`'s layout, the embedding, the blocks, the final norm, the head and the arg-max |
//! | [`verify`] | the verifier |
//! | [`claim`] | the claim of `SPEC-0001`, section 10: its encoding and its reading |
//!
//! The statement is built for a model's nine sizes ([`gpt2::Sizes`]): GPT-2 124M's are what the guest of milestone
//! M18 is run on, and the tests' synthetic models have their own. The guest reads the sizes with the claim and
//! commits them after the claim and the request's root, so that whoever reads its public values reads which
//! model's statement was verified.
//!
//! **No security claim.** Nothing here is claimed to be sound or secure, and no parameter is claimed to
//! give a level of security.
#![no_std]
extern crate alloc;

pub mod circuit;
pub mod claim;
pub mod desc;
pub mod draw;
pub mod gpt2;
pub mod kinds;
pub mod layout;
pub mod opening;
pub mod ops;
pub mod pubs;
pub mod rotary;
pub mod verify;
