//! The sizes of the matrix products of a model, as a count of hinted values needs them.
//!
//! Added at milestone M10, when a second architecture arrived. The seven kinds of product
//! ([`crate::Kind`]) are those of both specifications; what differs from one model to the next
//! is how many results a product has per position. A model states those numbers here, and
//! `intgpt2_check` counts the hints of a request from them (`hint_len_of`,
//! `Checked::with_shape`). The functions written for the integer GPT-2 alone, which take its
//! [`crate::Config`], are as they were.

/// How many results each product of a model has. A block has one product of each of the kinds 1,
/// 4, 5 and 6, and one product 2 and one product 3 for each of its `n_head` heads; the output
/// head is product 7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub n_layer: usize,
    /// Heads that have a product 2 and a product 3 of their own.
    pub n_head: usize,
    /// Results per position of product 1.
    pub attn: usize,
    /// Results per position of product 3, for one head.
    pub d_head: usize,
    /// Results per position of product 4.
    pub proj: usize,
    /// Results per position of product 5.
    pub fc: usize,
    /// Results per position of product 6.
    pub mlp_proj: usize,
    /// Results per position of product 7.
    pub vocab: usize,
}

impl crate::weights::Config {
    /// The products of the integer GPT-2 (SPEC-0003, section 7).
    pub fn shape(&self) -> Shape {
        Shape {
            n_layer: self.n_layer,
            n_head: self.n_head,
            attn: 3 * self.n_embd,
            d_head: self.d_head(),
            proj: self.n_embd,
            fc: self.d_mlp,
            mlp_proj: self.n_embd,
            vocab: self.vocab,
        }
    }
}
