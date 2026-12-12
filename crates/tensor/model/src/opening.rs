//! The opening of a commitment in the whole request's proof, since milestone M33: `tensor_verify::verifier::open`,
//! its checks and its messages, with the whole request's draws ([`crate::draw`]): the challenges of its rounds from
//! three words a coordinate, and a proof of work before its query positions. The slice's and the block's proofs
//! keep `tensor_verify::verifier::open`.
//!
//! **No security claim.** Nothing here is claimed to give any level of security.
use alloc::vec;
use alloc::vec::Vec;

use tensor_verify::field::{inner_base, root_of_unity, Gl, Gl2};
use tensor_verify::layout::QUERIES;
use tensor_verify::reader::Reader;
use tensor_verify::sponge::{compress, leaf_of_pair, leaf_of_row, root_of_path, Digest, Perm16, Sponge};
use tensor_verify::tables::{eq, eq_bits};
use tensor_verify::verifier::{fold, CommitmentMsgs};

use crate::draw::{grind, round};

/// The proof of work before the request's queries fails.
pub const GRIND_REQUEST_MSG: &str = "opening of the request: the proof of work before its queries does not hold";
/// The proof of work before R's queries fails.
pub const GRIND_WEIGHTS_MSG: &str = "opening of R: the proof of work before its queries does not hold";

/// Checks the opening of the commitment `root` of `cols` columns of 2^`h` at `point` to `value`: the columns
/// combined by the equality polynomial of the point's last coordinates, `h` rounds that fold the combination with
/// the sumcheck's challenges, each layer's root, the folded constant; then the proof of work (`work`, its message)
/// and [`QUERIES`] queries, each a row of the codeword at `x` and `-x` and the folded pairs down to the constant,
/// with their paths.
#[allow(clippy::too_many_arguments)]
pub fn open<P: Perm16>(
    t: &mut Sponge<P>,
    hp: &mut P,
    rd: &mut Reader,
    root: &Digest,
    h: u32,
    cols: usize,
    point: &[Gl2],
    value: Gl2,
    msgs: &CommitmentMsgs,
    work: &'static str,
) {
    let (low, high) = point.split_at(h as usize);
    let coeff: Vec<Gl2> = (0..cols).map(|c| eq_bits(c, high)).collect();
    let mut claim = value;
    let mut rs = Vec::with_capacity(h as usize);
    let mut roots = vec![*root];
    for k in 0..h {
        let (c, r) = round(claim, 2, rd, t, msgs.round);
        claim = c;
        rs.push(r);
        if k + 1 < h {
            let d = rd.digest();
            t.words(&d);
            roots.push(d);
        }
    }
    let constant = rd.gl2();
    t.gl2(constant);
    assert!(claim == constant.mul(eq(low, &rs)), "{}", msgs.last);
    grind(t, rd, work);
    let indices = t.indices(QUERIES, h);
    // The domain of the codeword has 2^(h+1) points; the inverses of its generator's powers 2^i.
    let w_inv = root_of_unity(h + 1).inverse();
    let mut pows = Vec::with_capacity(h as usize);
    let mut x = w_inv;
    for _ in 0..h {
        pows.push(x);
        x = x.mul(x);
    }
    let size = 1usize << (h + 1);
    let mut siblings: Vec<Digest> = Vec::with_capacity(h as usize);
    for &j in &indices {
        let row_a = rd.row(cols);
        let row_b = rd.row(cols);
        siblings.clear();
        for _ in 0..h {
            siblings.push(rd.digest());
        }
        let la = leaf_of_row(hp, gl_slice(row_a));
        let lb = leaf_of_row(hp, gl_slice(row_b));
        let parent = compress(hp, &la, &lb);
        assert!(root_of_path(hp, parent, j, &siblings) == roots[0], "{}", msgs.row_path);
        // Each row's combination as one wide sum, reduced once a component (Q34).
        let a = inner_base(coeff.iter().copied().zip(gl_slice(row_a).iter().copied()));
        let b = inner_base(coeff.iter().copied().zip(gl_slice(row_b).iter().copied()));
        let mut y = Gl::ONE;
        for (i, pw) in pows.iter().enumerate() {
            if j >> i & 1 == 1 {
                y = y.mul(*pw);
            }
        }
        let mut v = fold(a, b, rs[0], y);
        let mut pos = j as usize;
        for k in 1..h as usize {
            let half = size >> (k + 1);
            let second = pos >= half;
            let jk = if second { pos - half } else { pos };
            let pa = rd.gl2();
            let pb = rd.gl2();
            siblings.clear();
            for _ in 0..(h as usize - k) {
                siblings.push(rd.digest());
            }
            let leaf = leaf_of_pair(hp, pa, pb);
            assert!(root_of_path(hp, leaf, jk as u32, &siblings) == roots[k], "{}", msgs.pair_path);
            assert!((if second { pb } else { pa }) == v, "{}", msgs.fold);
            y = y.mul(y);
            if second {
                y = y.neg();
            }
            v = fold(pa, pb, rs[k], y);
            pos = jk;
        }
        assert!(v == constant, "{}", msgs.last_fold);
    }
}

#[inline(always)]
fn gl_slice(words: &[u64]) -> &[Gl] {
    // SAFETY: as `tensor_verify::verifier`'s: `Gl` is a single-field struct over `u64`, and every word was
    // checked to be below g by the reader.
    unsafe { core::slice::from_raw_parts(words.as_ptr() as *const Gl, words.len()) }
}
