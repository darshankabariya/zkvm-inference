//! The trees of the commitment (docs/07-stage4-build-b.md, section 2): a node is SP1's Poseidon2 of its
//! two children ([`tensor_verify::sponge::compress`]). Leaves are made by the caller: SHA-256 of a row of
//! the codeword taken in by two calls of Poseidon2, or a pair of a folded codeword.
use rayon::prelude::*;
use tensor_verify::field::{Gl, Gl2};
use tensor_verify::sponge::{compress, leaf_of_pair, leaf_of_row, Digest, Perm16};

const CHUNK: usize = 1 << 10;

pub struct Tree {
    /// Level 0 the leaves, the last level the root.
    pub levels: Vec<Vec<Digest>>,
}

impl Tree {
    pub fn new<P: Perm16 + Default>(leaves: Vec<Digest>) -> Tree {
        assert!(leaves.len().is_power_of_two());
        let mut levels = vec![leaves];
        while levels.last().expect("a level").len() > 1 {
            let prev = levels.last().expect("a level");
            let mut next = vec![[0u32; 8]; prev.len() / 2];
            next.par_chunks_mut(CHUNK).enumerate().for_each(|(c, out)| {
                let mut p = P::default();
                for (k, o) in out.iter_mut().enumerate() {
                    let i = c * CHUNK + k;
                    *o = compress(&mut p, &prev[2 * i], &prev[2 * i + 1]);
                }
            });
            levels.push(next);
        }
        Tree { levels }
    }

    pub fn root(&self) -> Digest {
        self.levels.last().expect("a level")[0]
    }

    /// The siblings of node `index` of level `from` and of its ancestors, up to the level below the
    /// root.
    pub fn path(&self, from: usize, mut index: usize) -> Vec<Digest> {
        let mut out = Vec::with_capacity(self.levels.len() - 1 - from);
        for level in &self.levels[from..self.levels.len() - 1] {
            out.push(level[index ^ 1]);
            index >>= 1;
        }
        out
    }
}

/// The tree of a codeword's rows: `cols` codewords of `2n` elements; leaf `2j` is row `j`, leaf `2j + 1`
/// row `j + n`, so that the two points `x` and `-x` that a fold pairs are siblings.
pub fn row_tree<P: Perm16 + Default>(codewords: &[Vec<Gl>]) -> Tree {
    let size = codewords[0].len();
    let n = size / 2;
    let mut leaves = vec![[0u32; 8]; size];
    leaves.par_chunks_mut(CHUNK).enumerate().for_each(|(c, out)| {
        let mut p = P::default();
        let mut row = vec![Gl::ZERO; codewords.len()];
        for (k, o) in out.iter_mut().enumerate() {
            let leaf = c * CHUNK + k;
            let j = (leaf >> 1) + (leaf & 1) * n;
            for (r, cw) in row.iter_mut().zip(codewords) {
                *r = cw[j];
            }
            *o = leaf_of_row(&mut p, &row);
        }
    });
    Tree::new::<P>(leaves)
}

/// The tree of a folded codeword: leaf `j` is the pair `(v[j], v[j + half])`.
pub fn pair_tree<P: Perm16 + Default>(v: &[Gl2]) -> Tree {
    let half = v.len() / 2;
    let mut leaves = vec![[0u32; 8]; half];
    leaves.par_chunks_mut(CHUNK).enumerate().for_each(|(c, out)| {
        let mut p = P::default();
        for (k, o) in out.iter_mut().enumerate() {
            let j = c * CHUNK + k;
            *o = leaf_of_pair(&mut p, v[j], v[j + half]);
        }
    });
    Tree::new::<P>(leaves)
}

/// A function that applies the permutation to every state of a slice, each state permuted in place: what
/// [`Perm16::permute`] does to one. Whoever gives one gives the permutation the verifier uses: the trees below are
/// then the trees above, digest for digest (`tests/trees.rs` holds them together with the stand-in), and a host
/// whose permutation takes several states in one call builds them faster (milestone M26).
pub type Many = fn(&mut [[u32; 16]]);

/// Two calls of the permutation from a zero state, the first eight elements written before each: what
/// tensor-verify's `absorb_fresh` gives of 16 limbs, `first(i)` then `second(i)`, for every `i` of `out`.
fn absorb_two(many: Many, out: &mut [Digest], first: impl Fn(usize) -> [u32; 8] + Sync, second: impl Fn(usize) -> [u32; 8] + Sync) {
    out.par_chunks_mut(CHUNK).enumerate().for_each_init(Vec::new, |st: &mut Vec<[u32; 16]>, (c, out)| {
        st.clear();
        st.resize(out.len(), [0u32; 16]);
        for (k, s) in st.iter_mut().enumerate() {
            s[..8].copy_from_slice(&first(c * CHUNK + k));
        }
        many(st);
        for (k, s) in st.iter_mut().enumerate() {
            s[..8].copy_from_slice(&second(c * CHUNK + k));
        }
        many(st);
        for (o, s) in out.iter_mut().zip(st.iter()) {
            o.copy_from_slice(&s[..8]);
        }
    });
}

/// The leaves that tensor-verify's `leaf_of_digest` gives of each row's SHA-256 state (its eight words, the
/// digest's bytes big-endian).
pub fn leaves_of_states_many(many: Many, states: &[[u32; 8]]) -> Vec<Digest> {
    // Limb k of a digest is its bytes 2k and 2k + 1, little-endian: the two halves of word k / 2, the upper first.
    let limbs = |i: usize, from: usize| -> [u32; 8] {
        core::array::from_fn(|k| {
            let b = states[i][(from + k) / 2].to_be_bytes();
            let at = 2 * ((from + k) % 2);
            u16::from_le_bytes([b[at], b[at + 1]]) as u32
        })
    };
    let mut leaves = vec![[0u32; 8]; states.len()];
    absorb_two(many, &mut leaves, |i| limbs(i, 0), |i| limbs(i, 8));
    leaves
}

impl Tree {
    /// [`Tree::new`] with the permutation applied to a level's nodes together.
    pub fn new_many(many: Many, leaves: Vec<Digest>) -> Tree {
        assert!(leaves.len().is_power_of_two());
        let mut levels = vec![leaves];
        while levels.last().expect("a level").len() > 1 {
            let prev = levels.last().expect("a level");
            let mut next = vec![[0u32; 8]; prev.len() / 2];
            next.par_chunks_mut(CHUNK).enumerate().for_each_init(Vec::new, |st: &mut Vec<[u32; 16]>, (c, out)| {
                st.clear();
                st.resize(out.len(), [0u32; 16]);
                for (k, s) in st.iter_mut().enumerate() {
                    let i = c * CHUNK + k;
                    s[..8].copy_from_slice(&prev[2 * i]);
                    s[8..].copy_from_slice(&prev[2 * i + 1]);
                }
                many(st);
                for (o, s) in out.iter_mut().zip(st.iter()) {
                    o.copy_from_slice(&s[..8]);
                }
            });
            levels.push(next);
        }
        Tree { levels }
    }
}

/// [`pair_tree`] with the permutation applied to many states together.
pub fn pair_tree_many(many: Many, v: &[Gl2]) -> Tree {
    let half = v.len() / 2;
    // The 12 limbs of a pair, six an element; the second call takes the last four and four zeros.
    let limbs = |j: usize| -> [u32; 12] {
        let mut l = [0u32; 12];
        v[j].limbs(&mut l[..6]);
        v[j + half].limbs(&mut l[6..]);
        l
    };
    let mut leaves = vec![[0u32; 8]; half];
    absorb_two(
        many,
        &mut leaves,
        |j| {
            let l = limbs(j);
            core::array::from_fn(|k| l[k])
        },
        |j| {
            let l = limbs(j);
            core::array::from_fn(|k| if k < 4 { l[8 + k] } else { 0 })
        },
    );
    Tree::new_many(many, leaves)
}
