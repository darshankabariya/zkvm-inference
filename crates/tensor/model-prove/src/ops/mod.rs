//! The prover's part of each operation of the library (`tensor_model::ops`, milestone M28): the witness of its cells,
//! written by [`crate::witness`] block after block in the order of the decoder's template. A module here has the
//! name of its module there; the tamper cases of each are listed in [`crate::tamper::MODULES`].
//!
//! | Module | Its witness |
//! |---|---|
//! | [`embedding`] | the embedding and the learned positions |
//! | [`layernorm`] | a block's two norms and the final norm |
//! | [`linear`] | the quantisation before a product, the products with `R`'s matrices, the queries', keys' and values' requantisation |
//! | [`attention`] | the heads' shifts, the scores, the weights, the weights times the values |
//! | [`activation`] | the MLP's activation by `GELU` |
//! | [`residual`] | the two additions to the residual stream |
//! | [`head`] | the logits and the arg-max |
//! | [`rmsnorm`] | RMSNorm's rows and elements, with Quantise or not, and the norms on the queries and keys (M29) |
//! | [`rotation`] | the heads' shifts and the rotation of the queries and keys (M29) |
//! | [`gated`] | the gated MLP: GELU of one half times the other, quantised (M29) |
pub mod activation;
pub mod attention;
pub mod embedding;
pub mod gated;
pub mod head;
pub mod layernorm;
pub mod linear;
pub mod residual;
pub mod rmsnorm;
pub mod rotation;
