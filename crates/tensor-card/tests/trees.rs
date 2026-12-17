//! Milestone M36: the Merkle trees made by a table's functions (`tensor_card::trees`) against
//! `tensor_prove::merkle`'s, digest for digest, whole and in pieces of every size; and the table's permutation of
//! Poseidon2's form against the same permutation written plainly here in 64-bit arithmetic, with constants made up by
//! a counter. SP1's permutation, whose constants come from SP1's crate, is held to SP1's own in crates/tensor-host
//! (`tests/trees.rs` there). The host's table always, the card's too under the feature `cuda`. No security claim.
use tensor_card::trees::{checked, differs, host_tree, states, Folded, TableTree};
use tensor_card::{CPerm, Table};
use tensor_model_prove::commit::tree_of_states;
use tensor_prove::merkle::pair_tree;
use tensor_verify::field::Gl2;
use tensor_verify::sponge::stand_in::{test_permute, TestPerm};
use tensor_verify::sponge::Q;

fn tables() -> Vec<(&'static str, &'static Table)> {
    tensor_card::host_poison(true);
    #[allow(unused_mut)]
    let mut t = vec![("host", tensor_card::host())];
    #[cfg(feature = "cuda")]
    t.push(("card", tensor_card::card()));
    t
}

fn stand_in_many(states: &mut [[u32; 16]]) {
    states.iter_mut().for_each(test_permute);
}

/// Constants of the right size for a permutation of Poseidon2's form, from a counter: not SP1's, nor anyone's.
fn made_up() -> CPerm {
    let w = states(1 << 20, 11);
    CPerm {
        kind: 1,
        full: core::array::from_fn(|r| w[r]),
        part: core::array::from_fn(|r| if r < 16 { w[8][r] } else { w[9][r - 16] }),
        diag: w[10],
        off: w[9][15],
    }
}

/// The permutation with [`made_up`]'s constants, step by step as Poseidon2's paper gives it (Grassi, Khovratovich and
/// Schofnegger, ePrint 2023/323), each product reduced by a division.
fn plain(states: &mut [[u32; 16]]) {
    let p = made_up();
    let q = Q as u64;
    let cube = |x: u64| x * x % q * x % q;
    let external = |s: &mut [u64; 16]| {
        const M: [[u64; 4]; 4] = [[2, 3, 1, 1], [1, 2, 3, 1], [1, 1, 2, 3], [3, 1, 1, 2]];
        let mut m = [0u64; 16];
        for c in 0..4 {
            for i in 0..4 {
                m[4 * c + i] = (0..4).map(|j| M[i][j] * s[4 * c + j]).sum::<u64>() % q;
            }
        }
        for i in 0..16 {
            s[i] = (m[i] + (0..4).map(|c| m[4 * c + i % 4]).sum::<u64>()) % q;
        }
    };
    for st in states {
        let mut s: [u64; 16] = st.map(|x| x as u64);
        external(&mut s);
        for r in 0..28 {
            if (4..24).contains(&r) {
                s[0] = cube((s[0] + p.part[r - 4] as u64) % q);
                let all = s.iter().sum::<u64>() % q;
                s = core::array::from_fn(|i| (s[i] * p.diag[i] as u64 % q + all * p.off as u64 % q) % q);
            } else {
                let k = &p.full[if r < 4 { r } else { r - 20 }];
                s = core::array::from_fn(|i| cube((s[i] + k[i] as u64) % q));
                external(&mut s);
            }
        }
        *st = s.map(|x| x as u32);
    }
}

#[test]
fn the_tables_permutation_is_the_one_its_constants_give() {
    for (name, t) in tables() {
        let st = states(0, 100_003);
        assert_eq!(differs(t, &CPerm::stand_in(), stand_in_many, &st), None, "the {name}'s table, the stand-in");
        assert_eq!(differs(t, &made_up(), plain, &st), None, "the {name}'s table, Poseidon2's form");
        checked(t, &made_up(), plain);
    }
}

/// One constant changed, whichever it is, is found by the check an engine makes before its first tree.
#[test]
fn a_changed_constant_is_found() {
    let t = tensor_card::host();
    let st = states(0, 64);
    let mut tried = 0;
    let mut hold = |p: CPerm| {
        assert!(differs(t, &p, plain, &st).is_some(), "a changed constant was not found");
        tried += 1;
    };
    let up = |x: u32| (x + 1) % Q;
    for i in 0..16 {
        for r in 0..8 {
            let mut p = made_up();
            p.full[r][i] = up(p.full[r][i]);
            hold(p);
        }
        let mut p = made_up();
        p.diag[i] = up(p.diag[i]);
        hold(p);
    }
    for r in 0..20 {
        let mut p = made_up();
        p.part[r] = up(p.part[r]);
        hold(p);
    }
    let mut p = made_up();
    p.off = up(p.off);
    hold(p);
    assert_eq!(tried, 8 * 16 + 16 + 20 + 1);
}

#[test]
#[should_panic(expected = "the table's permutation is not the host's")]
fn an_engine_refuses_another_permutation() {
    checked(tensor_card::host(), &made_up(), stand_in_many);
}

#[test]
fn the_tables_trees_are_the_provers() {
    for (name, t) in tables() {
        let perm = CPerm::stand_in();
        for k in 1..=11u32 {
            // The rows' SHA-256 states may be any words.
            let rows: Vec<[u32; 8]> = states(7, 1 << k).iter().map(|s| core::array::from_fn(|i| s[i].wrapping_mul(0x9E37_79B1) ^ s[8 + i])).collect();
            let v: Vec<Gl2> = states(99, 2 << k).iter().map(|s| Gl2([s[0] as u64 * s[1] as u64, s[2] as u64])).collect();
            let want = tree_of_states::<TestPerm>(rows.clone());
            let want_pairs = pair_tree::<TestPerm>(&v);
            let flat: Vec<u64> = v.iter().flat_map(|x| x.0).collect();
            for piece in 0..=k + 1 {
                let what = format!("the {name}'s table, 2^{k} leaves in pieces of 2^{piece}");
                // SAFETY: each state and pair a leaf reads lies inside the buffers, `out` holds the leaves asked for.
                let held = tensor_card::engine::Buf::of(t, &rows.iter().flat_map(|r| [0, 2, 4, 6].map(|i| r[i] as u64 | (r[i + 1] as u64) << 32)).collect::<Vec<u64>>());
                let leaves = |from: u64, n: u64, out: *mut u32| unsafe { (t.tree_rows)(&perm, (held.w() as *const u32).add(8 * from as usize), n, out) };
                let got = host_tree(t, &perm, k, piece, leaves);
                assert!(got.levels == want.levels, "{what}: the rows' tree on the host");
                let got = TableTree::new(t, &perm, k, piece, leaves);
                assert_eq!(got.root(), want.root(), "{what}: the rows' root");

                let places: Vec<usize> = (0..1usize << k).rev().step_by(3).chain([0, 0]).collect();
                let folded = Folded::new(t, &perm, piece, tensor_card::engine::Buf::of(t, &flat), 1 << k);
                assert_eq!(folded.tree.root(), want_pairs.root(), "{what}: the pairs' root");
                for (r, &j) in folded.reads(t, &places).iter().zip(&places) {
                    assert_eq!(r.pair, [v[j].0, v[j + (1 << k)].0], "{what}: pair {j}");
                    assert_eq!(r.path, want_pairs.path(0, j), "{what}: the path of pair {j}");
                }
            }
        }
    }
}
