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
