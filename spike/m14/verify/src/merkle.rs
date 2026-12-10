//! The root of a Merkle path: from a leaf's digest, its index and the digests of its siblings, one
//! two-to-one compression a level.
//!
//! - Poseidon2: a digest is 8 elements of KoalaBear; two digests are compressed by applying SP1's
//!   permutation to the 16 elements of their concatenation and keeping the first 8 (the truncated
//!   permutation of Plonky3's Merkle trees). One call of the precompile a level.
//! - SHA-256: a digest is 32 bytes; two are compressed by the SHA-256 of their 64 bytes, which with
//!   SHA-256's padding is two blocks of 64 bytes. Two compressions a level.
//!
//! Bit `k` of the index says whether the node at level `k` is the right child (1) or the left (0).

use sha2::{Digest, Sha256};

use crate::transcript::Perm16;

pub type P2Digest = [u32; 8];
pub type ShaDigest = [u8; 32];

#[inline(always)]
pub fn compress_p2<P: Perm16>(p: &mut P, left: &[u32], right: &[u32]) -> P2Digest {
    let st = p.state();
    st[..8].copy_from_slice(left);
    st[8..].copy_from_slice(right);
    p.permute();
    let mut out = [0u32; 8];
    out.copy_from_slice(&p.state()[..8]);
    out
}

/// The root that a leaf, its index and its siblings (8 elements a level, from the leaf up) give.
pub fn root_p2<P: Perm16>(p: &mut P, leaf: &[u32], index: u32, siblings: &[u32]) -> P2Digest {
    let mut cur: P2Digest = [0; 8];
    cur.copy_from_slice(leaf);
    let mut idx = index;
    for sibling in siblings.chunks_exact(8) {
        cur = if idx & 1 == 0 {
            compress_p2(p, &cur, sibling)
        } else {
            compress_p2(p, sibling, &cur)
        };
        idx >>= 1;
    }
    cur
}

#[inline(always)]
pub fn compress_sha(left: &[u8], right: &[u8]) -> ShaDigest {
    Sha256::new()
        .chain_update(left)
        .chain_update(right)
        .finalize()
        .into()
}

/// The root that a leaf, its index and its siblings (32 bytes a level, from the leaf up) give.
pub fn root_sha(leaf: &[u8], index: u32, siblings: &[u8]) -> ShaDigest {
    let mut cur: ShaDigest = [0; 32];
    cur.copy_from_slice(leaf);
    let mut idx = index;
    for sibling in siblings.chunks_exact(32) {
        cur = if idx & 1 == 0 {
            compress_sha(&cur, sibling)
        } else {
            compress_sha(sibling, &cur)
        };
        idx >>= 1;
    }
    cur
}

/// Words of one Poseidon2 path in an input buffer: root, leaf, index, siblings.
pub fn p2_path_words(depth: usize) -> usize {
    8 + 8 + 1 + 8 * depth
}

/// Bytes of one SHA-256 path in an input buffer: root, leaf, index as 8 bytes, siblings.
pub fn sha_path_bytes(depth: usize) -> usize {
    32 + 32 + 8 + 32 * depth
}

/// Checks `count` Poseidon2 paths laid out one after the other as [`p2_path_words`] says. Panics at
/// the first whose root is not the one given.
pub fn check_p2_paths<P: Perm16>(p: &mut P, depth: usize, words: &[u32]) -> usize {
    let per = p2_path_words(depth);
    assert!(words.len() % per == 0, "a path is cut short");
    let mut count = 0;
    for path in words.chunks_exact(per) {
        let root = root_p2(p, &path[8..16], path[16], &path[17..]);
        assert!(root[..] == path[..8], "merkle path: wrong root");
        count += 1;
    }
    count
}

/// Checks `count` SHA-256 paths laid out as [`sha_path_bytes`] says.
pub fn check_sha_paths(depth: usize, bytes: &[u8]) -> usize {
    let per = sha_path_bytes(depth);
    assert!(bytes.len() % per == 0, "a path is cut short");
    let mut count = 0;
    for path in bytes.chunks_exact(per) {
        let index = u32::from_le_bytes([path[64], path[65], path[66], path[67]]);
        let root = root_sha(&path[32..64], index, &path[72..]);
        assert!(root[..] == path[..32], "merkle path: wrong root");
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;
    extern crate std;

    #[test]
    fn a_sha_path_is_the_tree_it_comes_from() {
        // A tree of 8 leaves, built level by level, against the path of leaf 5.
        let leaves: std::vec::Vec<ShaDigest> = (0u8..8).map(|i| Sha256::digest([i]).into()).collect();
        let mut levels = std::vec![leaves];
        while levels.last().unwrap().len() > 1 {
            let up = levels
                .last()
                .unwrap()
                .chunks(2)
                .map(|c| compress_sha(&c[0], &c[1]))
                .collect();
            levels.push(up);
        }
        let root = levels[3][0];
        let index = 5u32;
        let mut siblings = std::vec::Vec::new();
        for (k, level) in levels.iter().take(3).enumerate() {
            siblings.extend_from_slice(&level[((index >> k) ^ 1) as usize]);
        }
        assert_eq!(root_sha(&levels[0][5], index, &siblings), root);
        assert_ne!(root_sha(&levels[0][5], 4, &siblings), root);
    }
}
