//! The matrix products of the forward pass (SPEC-0003, section 7).
//!
//! The forward pass computes no product itself: it calls a [`Products`] implementation. [`Direct`]
//! computes each product. The checked guest of `SPEC-0002` (milestone M3) supplies another
//! implementation, `intgpt2_check::Checked`, which takes the result as a hint and checks it; that
//! is why the interface is this narrow and why every call carries a [`ProductId`].
//!
//! Every product is exact in `i32`: the operand bounds of section 7 keep each result, and each
//! partial sum, within int32.

/// Which of the seven kinds of product a call is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 1. Normalised residual times the query, key and value matrix.
    Attn,
    /// 2. Queries times keys, one head.
    Scores,
    /// 3. Attention weights times values, one head.
    Mix,
    /// 4. Attention output times the projection matrix.
    Proj,
    /// 5. Normalised residual times the first MLP matrix.
    Fc,
    /// 6. GELU output times the second MLP matrix.
    MlpProj,
    /// 7. Final normalised residual times the head matrix.
    Head,
}

/// Names one product of one call of the forward pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ProductId {
    pub kind: Kind,
    /// The block; `n_layer` for the head.
    pub layer: usize,
    /// The head, for `Scores` and `Mix`; 0 otherwise.
    pub head: usize,
    /// The position of the first row this call computes.
    pub first_row: usize,
}

/// The three shapes of matrix product in the forward pass.
///
/// Rows are positions. "New" rows are the positions a call of the forward pass adds, numbered
/// `first..first + new`; attention also reads the keys and values of all earlier positions.
/// A row of a triangle belonging to position `i` has `i + 1` entries, for positions `0..=i`; the
/// rows of the new positions are stored one after the other ("packed").
pub trait Products {
    /// `y[t][i] = sum_j x[t][j] * w[i][j]`.
    /// `w`: `rows * n` int8 values stored as bytes, row-major. `x`: `new * n`. `y`: `new * rows`.
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]);

    /// `s[i][j] = sum_c q[i][c] * k[j][c]` for every new position `i` and every `j <= i`.
    /// `q`: `new * d` (new positions only). `k`: `(first + new) * d` (all positions). `s`: packed.
    fn scores(
        &mut self,
        id: ProductId,
        q: &[i32],
        k: &[i32],
        d: usize,
        first: usize,
        s: &mut [i32],
    );

    /// `o[i][c] = sum_{j <= i} p[i][j] * v[j][c]` for every new position `i`.
    /// `p`: packed, like `s`. `v`: `(first + new) * d`. `o`: `new * d`.
    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]);
}

/// Number of entries in the packed triangle rows of positions `first..first + new`.
pub fn packed_len(first: usize, new: usize) -> usize {
    // sum of (i + 1) for i in first..first + new
    new * first + new * (new + 1) / 2
}

/// Inner product of an int8 row (stored as bytes) with an int32 row.
#[inline]
pub fn dot_w(w: &[u8], x: &[i32]) -> i32 {
    let mut acc = 0i32;
    for (&a, &b) in w.iter().zip(x) {
        acc += (a as i8 as i32) * b;
    }
    acc
}

/// Inner product of two int32 rows.
#[inline]
pub fn dot(a: &[i32], b: &[i32]) -> i32 {
    let mut acc = 0i32;
    for (&x, &y) in a.iter().zip(b) {
        acc += x * y;
    }
    acc
}

/// `linear` for a run of rows: `x` holds whole rows of `n`, `y` the matching rows of `rows`.
pub fn linear_rows(w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
    for (xr, yr) in x.chunks_exact(n).zip(y.chunks_exact_mut(rows)) {
        for (dst, wr) in yr.iter_mut().zip(w.chunks_exact(n)) {
            *dst = dot_w(wr, xr);
        }
    }
}

/// `scores` for the single position `i`: `q` is its row, `s` its `i + 1` entries.
pub fn scores_row(q: &[i32], k: &[i32], d: usize, s: &mut [i32]) {
    for (dst, kr) in s.iter_mut().zip(k.chunks_exact(d)) {
        *dst = dot(q, kr);
    }
}

/// `mix` for the single position `i`: `p` holds its `i + 1` weights, `o` its row.
pub fn mix_row(p: &[i32], v: &[i32], d: usize, o: &mut [i32]) {
    o.fill(0);
    for (&pj, vr) in p.iter().zip(v.chunks_exact(d)) {
        if pj != 0 {
            for (dst, &x) in o.iter_mut().zip(vr) {
                *dst += pj * x;
            }
        }
    }
}

/// Computes every product, one row after the other.
#[derive(Clone, Copy, Debug, Default)]
pub struct Direct;

impl Products for Direct {
    fn linear(
        &mut self,
        _id: ProductId,
        w: &[u8],
        rows: usize,
        n: usize,
        x: &[i32],
        y: &mut [i32],
    ) {
        linear_rows(w, rows, n, x, y);
    }

    fn scores(
        &mut self,
        _id: ProductId,
        q: &[i32],
        k: &[i32],
        d: usize,
        first: usize,
        s: &mut [i32],
    ) {
        let mut at = 0;
        for (r, qr) in q.chunks_exact(d).enumerate() {
            let len = first + r + 1;
            scores_row(qr, k, d, &mut s[at..at + len]);
            at += len;
        }
    }

    fn mix(&mut self, _id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        let mut at = 0;
        for (r, or) in o.chunks_exact_mut(d).enumerate() {
            let len = first + r + 1;
            mix_row(&p[at..at + len], v, d, or);
            at += len;
        }
    }
}
