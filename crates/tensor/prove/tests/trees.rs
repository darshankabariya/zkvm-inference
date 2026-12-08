//! The trees made with a permutation that takes many states in one call (`merkle::Many`, milestone M26) against
//! the trees made a state at a time, with the stand-in permutation: every level, digest for digest.
use tensor_prove::merkle::{leaves_of_states_many, pair_tree, pair_tree_many, Tree};
use tensor_verify::field::Gl2;
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::sponge::{leaf_of_digest, Digest, Perm16};

fn many(states: &mut [[u32; 16]]) {
    for s in states {
        let mut p = TestPerm::default();
        *p.state() = *s;
        p.permute();
        *s = *p.state();
    }
}

/// A word stream that needs no generator: a 64-bit mix of a counter.
fn word(i: u64) -> u64 {
    let mut x = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    x ^= x >> 29;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^ (x >> 32)
}

#[test]
fn the_tree_of_digests() {
    // Sizes on both sides of the chunk of 2^10 that the passes take at a time.
    for log in [0u32, 1, 5, 10, 11, 13] {
        let leaves: Vec<Digest> = (0..1u64 << log).map(|i| core::array::from_fn(|k| (word(8 * i + k as u64) % 2_130_706_433) as u32)).collect();
        let a = Tree::new::<TestPerm>(leaves.clone());
        let b = Tree::new_many(many, leaves);
        assert_eq!(a.levels, b.levels, "2^{log} leaves");
    }
}

#[test]
fn the_leaves_of_the_rows_states() {
    for n in [1usize, 7, 1024, 1025, 5000] {
        let states: Vec<[u32; 8]> = (0..n as u64).map(|i| core::array::from_fn(|k| word(1_000_003 * i + k as u64) as u32)).collect();
        let want: Vec<Digest> = states
            .iter()
            .map(|s| {
                let mut sha = [0u8; 32];
                for (i, w) in s.iter().enumerate() {
                    sha[4 * i..4 * i + 4].copy_from_slice(&w.to_be_bytes());
                }
                leaf_of_digest(&mut TestPerm::default(), &sha)
            })
            .collect();
        assert_eq!(leaves_of_states_many(many, &states), want, "{n} states");
    }
}

#[test]
fn the_tree_of_a_folded_codeword() {
    for log in [1u32, 2, 6, 11, 12] {
        // Elements over the whole of the field's 64 bits below its modulus, so that every limb is used.
        let g = 0xFFFF_FFFF_0000_0001u64;
        let v: Vec<Gl2> = (0..1u64 << log).map(|i| Gl2([word(2 * i) % g, word(2 * i + 1) % g])).collect();
        let a = pair_tree::<TestPerm>(&v);
        let b = pair_tree_many(many, &v);
        assert_eq!(a.levels, b.levels, "a codeword of 2^{log}");
    }
}
