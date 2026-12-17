//! Milestone M36: SP1's permutation on a table's functions (`crates/tensor-card`, `tree_perm`), its constants read
//! from SP1's own crate (`sp1_perm`), against SP1's permutation on this machine's CPU (`native_many`): all 16
//! elements of each state, on millions of states made by a counter and on every state that a tree of SP1's
//! permutation takes; and the trees, digest for digest. The host's table here; on a card the command `tensor
//! card-trees` does the same. No security claim.
#![cfg(feature = "card-host")]
use tensor_card::engine::Buf;
use tensor_card::trees::{checked, differs, host_tree, states, PIECE};
use tensor_host::{native_many, sp1_perm, Native};
use tensor_model_prove::commit::{tree_of_states, tree_of_states_many};

#[test]
fn the_tables_permutation_is_sp1s_on_millions_of_states() {
    let t = tensor_card::host();
    let perm = sp1_perm();
    checked(t, &perm, native_many);
    let n = 1 << 18;
    for k in 0..16u64 {
        assert_eq!(differs(t, &perm, native_many, &states(k * n, n as usize)), None, "a state of run {k}");
    }
}

#[test]
fn the_tables_trees_are_those_of_sp1s_permutation() {
    let t = tensor_card::host();
    let perm = sp1_perm();
    let k = 16u32;
    let rows: Vec<[u32; 8]> = states(5, 1 << k).iter().map(|s| core::array::from_fn(|i| s[i].wrapping_mul(0x9E37_79B1) ^ s[8 + i])).collect();
    let want = tree_of_states::<Native>(rows.clone());
    assert!(want.levels == tree_of_states_many(native_many, rows.clone()).levels, "the CPU's two ways");
    let words: Vec<u64> = rows.iter().flat_map(|r| [0, 2, 4, 6].map(|i| r[i] as u64 | (r[i + 1] as u64) << 32)).collect();
    let held = Buf::of(t, &words);
    for piece in [5, 13, 16, PIECE] {
        // SAFETY: a state of 8 words a leaf, the range inside them; `out` holds the leaves asked for.
        let got = host_tree(t, &perm, k, piece, |from, n, out| unsafe { (t.tree_rows)(&perm, (held.w() as *const u32).add(8 * from as usize), n, out) });
        assert!(got.levels == want.levels, "the tree in pieces of 2^{piece} leaves");
    }
    // Every state the tree's nodes take: the two digests below each.
    for level in 1..k as usize {
        let st: Vec<[u32; 16]> = want.levels[level].chunks_exact(2).map(|c| core::array::from_fn(|i| c[i / 8][i % 8])).collect();
        assert_eq!(differs(t, &perm, native_many, &st), None, "a state of the nodes above level {level}");
    }
}
