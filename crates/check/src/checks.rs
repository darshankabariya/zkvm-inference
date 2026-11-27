//! The three checks (SPEC-0002, section 4), each for one matrix or one attention head.
//!
//! A check never computes a matrix product. It is given the operands, which the guest computed
//! itself, and the result, which came as a hint, and compares two sums that are equal in the field
//! when the result is the product. Whether a wrong result can pass, and how often, is the subject
//! of SPEC-0002, section 9, which is a sketch: nothing here is a security claim.
//!
//! Each struct is the state of one check across the calls of the forward pass: what was derived
//! or summed for the positions already seen.

use alloc::vec;
use alloc::vec::Vec;

use crate::field::{agree, dot, pass, pass_by_columns, reduce, reduce_pair, Pair};

/// The check of a product with a weight matrix (products 1, 4, 5, 6 and 7): `y[t] = x[t] * W^T`
/// for every position `t`, with `W` of `rows` rows and `n` entries per row.
pub struct Linear {
    /// The challenges: one pair per row of the matrix.
    pub r: Vec<Pair>,
    /// `v[j] = sum_i W[i][j] * r[i]`: the one pass over the matrix.
    pub v: Vec<Pair>,
}

impl Linear {
    /// Makes the pass over the matrix. `w`: `r.len() * n` int8 values as bytes, row after row.
    /// Costs `rows * n` multiply-accumulates, once for all positions and all calls. Since
    /// milestone M12 the pass reads the matrix block after block of rows (`crate::field::pass`);
    /// until then it read it column after column, and [`Linear::by_columns`] still does. Both
    /// give the same `v`.
    pub fn new(w: &[u8], n: usize, r: Vec<Pair>) -> Self {
        let v = pass(w, n, &r);
        Linear { r, v }
    }

    /// [`Linear::new`] with the pass in the order it had until milestone M12. For the tests that
    /// compare the two orders; the check does not use it.
    pub fn by_columns(w: &[u8], n: usize, r: Vec<Pair>) -> Self {
        let v = pass_by_columns(w, n, &r);
        Linear { r, v }
    }

    /// One position: true if `sum_i y[i] * r[i] = sum_j x[j] * v[j]` in the field, for both
    /// challenges. `rows + n` multiply-accumulates.
    pub fn row(&self, x: &[i32], y: &[i32]) -> bool {
        debug_assert!(x.len() == self.v.len() && y.len() == self.r.len());
        agree(dot(y, &self.r), dot(x, &self.v))
    }
}

/// The check of the scores of one head (product 2): `s[i][j] = q[i] . k[j]` for `j <= i`.
pub struct Scores {
    /// The challenges: one pair per position of the request.
    pub r: Vec<Pair>,
    /// The running sum `u[c] = sum_{j < seen} r[j] * k[j][c]`, reduced.
    pub u: Vec<Pair>,
    /// Number of positions whose key has been added to `u`.
    pub seen: usize,
}

impl Scores {
    /// `r`: one pair per position. `d`: entries of a query or key of one head.
    pub fn new(r: Vec<Pair>, d: usize) -> Self {
        Scores {
            r,
            u: vec![[0, 0]; d],
            seen: 0,
        }
    }

    /// The next position `i = seen`: adds its key to the running sum, then returns true if
    /// `sum_{j <= i} s[j] * r[j] = q . u` in the field, for both challenges. `k`: the key of
    /// position `i`; `q`: its query; `s`: its `i + 1` scores. `2 * d + i + 1`
    /// multiply-accumulates. Panics if the request has no position `i`.
    pub fn row(&mut self, k: &[i32], q: &[i32], s: &[i32]) -> bool {
        let i = self.seen;
        debug_assert!(k.len() == self.u.len() && q.len() == self.u.len() && s.len() == i + 1);
        let ri = self.r[i];
        for (u, &k) in self.u.iter_mut().zip(k) {
            // Below 2^61 + 2^31 * 2^61 in magnitude.
            let k = k as i128;
            u[0] = reduce(u[0] as i128 + k * ri[0] as i128);
            u[1] = reduce(u[1] as i128 + k * ri[1] as i128);
        }
        self.seen = i + 1;
        agree(dot(s, &self.r[..=i]), dot(q, &self.u))
    }
}

/// The check of the mix of one head (product 3): `o[i][c] = sum_{j <= i} p[i][j] * v[j][c]`.
pub struct Mix {
    /// The challenges: one pair per entry of a value of one head.
    pub r: Vec<Pair>,
    /// `z[j] = v[j] . r`, reduced, for every position whose value has been seen.
    pub z: Vec<Pair>,
}

impl Mix {
    pub fn new(r: Vec<Pair>) -> Self {
        Mix { r, z: Vec::new() }
    }

    /// The value of the next position. `d` multiply-accumulates.
    pub fn value(&mut self, v: &[i32]) {
        debug_assert!(v.len() == self.r.len());
        self.z.push(reduce_pair(dot(v, &self.r)));
    }

    /// Position `i`: true if `o . r = sum_{j <= i} p[j] * z[j]` in the field, for both
    /// challenges. `p`: its `i + 1` attention weights; `o`: its result. The values of positions
    /// `0..=i` must have been given to [`Mix::value`]. `d + i + 1` multiply-accumulates.
    pub fn row(&self, p: &[i32], o: &[i32]) -> bool {
        debug_assert!(o.len() == self.r.len() && p.len() <= self.z.len());
        agree(dot(o, &self.r), dot(p, &self.z[..p.len()]))
    }
}
