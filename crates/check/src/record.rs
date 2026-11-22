//! The witness side: computing the products and writing their results down as hints.
//!
//! [`Recording`] passes every product on to another implementation of `Products` and appends the
//! result to a list. Run through the calls of `crate::request::calls`, that list is the hints of
//! the request in the order of SPEC-0002, section 8, which is by construction the order in which
//! [`crate::Checked`] takes them.

use alloc::vec::Vec;

use intgpt2_model::{ProductId, Products};

/// Computes every product with `inner` and records the results.
pub struct Recording<'a, P> {
    inner: &'a mut P,
    /// Every result so far, in the order of the calls.
    pub hints: Vec<i32>,
}

impl<'a, P: Products> Recording<'a, P> {
    pub fn new(inner: &'a mut P) -> Self {
        Recording {
            inner,
            hints: Vec::new(),
        }
    }
}

impl<P: Products> Products for Recording<'_, P> {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        self.inner.linear(id, w, rows, n, x, y);
        self.hints.extend_from_slice(y);
    }

    fn scores(
        &mut self,
        id: ProductId,
        q: &[i32],
        k: &[i32],
        d: usize,
        first: usize,
        s: &mut [i32],
    ) {
        self.inner.scores(id, q, k, d, first, s);
        self.hints.extend_from_slice(s);
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        self.inner.mix(id, p, v, d, first, o);
        self.hints.extend_from_slice(o);
    }
}

/// Hints as bytes: each value a little-endian int32, in order. This is what the guest reads and
/// what the digest of the hints is taken of.
pub fn hints_to_bytes(hints: &[i32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(4 * hints.len());
    for v in hints {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// The inverse of [`hints_to_bytes`]. `None` if the length is not a multiple of four.
pub fn hints_from_bytes(bytes: &[u8]) -> Option<Vec<i32>> {
    if bytes.len() % 4 != 0 {
        return None;
    }
    Some(
        bytes
            .chunks_exact(4)
            .map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect(),
    )
}
