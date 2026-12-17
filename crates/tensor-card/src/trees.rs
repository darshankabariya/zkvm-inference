//! The commitment's Merkle trees made by a table's functions (milestone M36): the leaves and the nodes of
//! `tensor_prove::merkle`'s trees, digest for digest, a piece at a time. A piece is the subtree over a range of
//! 2^k leaves ([`subtree`]); the pieces' roots are the leaves of one more subtree, the top ([`TableTree::new`]). So a
//! tree whose nodes are more than the card's memory holds can be made: each piece is copied to the host and given
//! back before the next ([`host_tree`]), and nothing here needs two pieces at once.
//!
//! The permutation is given as [`CPerm`], SP1's with its constants read from SP1's own crate at run time;
//! [`checked`] holds it to the host's permutation, state for state, before an engine makes a tree with it. No security
//! claim.
use core::ffi::c_void;

use tensor_prove::merkle::{Many, Tree};
use tensor_verify::sponge::{Digest, Q};

use crate::engine::Buf;
use crate::{CPerm, Table};

/// The leaves of a piece, as a power of two, unless the engine is told otherwise: 2^23 digests of 32 bytes with its
/// nodes, 256 MiB.
pub const PIECE: u32 = 22;

/// How many states [`checked`] compares.
pub const CHECKED: usize = 1 << 12;

/// States for a comparison of two permutations: the zero state, the one of the largest elements, then elements made
/// from a counter that starts at `from`.
pub fn states(from: u64, n: usize) -> Vec<[u32; 16]> {
    let word = |i: u64| {
        let mut x = i.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
        x ^= x >> 29;
        x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        ((x ^ (x >> 32)) % Q as u64) as u32
    };
    (0..n as u64)
        .map(|i| match from + i {
            0 => [0; 16],
            1 => [Q - 1; 16],
            at => core::array::from_fn(|k| word(16 * at + k as u64)),
        })
        .collect()
}

/// `states` permuted by the table's `perm`.
pub fn permuted(t: &'static Table, perm: &CPerm, states: &[[u32; 16]]) -> Vec<[u32; 16]> {
    let mut b = Buf::new(t, 8 * states.len());
    let mut out = vec![[0u32; 16]; states.len()];
    let bytes = 64 * states.len() as u64;
    // SAFETY: the buffer and `out` hold 64 bytes a state.
    unsafe {
        (t.put)(b.wm() as *mut c_void, states.as_ptr() as *const c_void, bytes);
        (t.tree_perm)(perm, b.wm() as *mut u32, states.len() as u64);
        (t.get)(out.as_mut_ptr() as *mut c_void, b.w() as *const c_void, bytes);
    }
    out
}

/// The first state of `states` where the table's `perm` is not `many`, the host's permutation; none if they agree on
/// every one, all 16 elements.
pub fn differs(t: &'static Table, perm: &CPerm, many: Many, states: &[[u32; 16]]) -> Option<usize> {
    let got = permuted(t, perm, states);
    let mut want = states.to_vec();
    many(&mut want);
    (0..states.len()).find(|&i| got[i] != want[i])
}

/// Panics unless the table's `perm` gives what `many`, the host's permutation, gives on [`CHECKED`] states.
pub fn checked(t: &'static Table, perm: &CPerm, many: Many) {
    if let Some(i) = differs(t, perm, many, &states(0, CHECKED)) {
        panic!("the table's permutation is not the host's: state {i} of {CHECKED}");
    }
}

/// The digests before level `l` of a subtree of 2^k leaves, whose levels lie one after another from the leaves on.
fn before(k: u32, l: u32) -> usize {
    (2usize << k) - ((2usize << k) >> l)
}

/// A subtree of 2^k leaves in the table's memory: its 2^(k+1) - 1 digests, level after level, the leaves first.
pub struct Subtree {
    k: u32,
    nodes: Buf,
}

/// The subtree over 2^k leaves that `leaves` writes, 8 words each, at the address it is given.
pub fn subtree(t: &'static Table, perm: &CPerm, k: u32, leaves: impl FnOnce(*mut u32)) -> Subtree {
    let mut nodes = Buf::new(t, 4 * (2usize << k));
    let at = nodes.wm() as *mut u32;
    leaves(at);
    for l in 0..k {
        // SAFETY: level l holds 2^(k - l) digests from `before(k, l)` on, level l + 1 half as many after them, inside
        // the buffer.
        unsafe { (t.tree_nodes)(perm, at.add(8 * before(k, l)), 1u64 << (k - l - 1), at.add(8 * before(k, l + 1))) };
    }
    Subtree { k, nodes }
}

impl Subtree {
    /// Level `l`'s digests copied into `out`, as many as the level has.
    fn level(&self, l: u32, out: &mut [Digest]) {
        assert_eq!(out.len(), 1usize << (self.k - l), "a level's digests");
        self.nodes.copy_to(4 * before(self.k, l), out);
    }

    fn root(&self) -> Digest {
        let mut out = [[0u32; 8]];
        self.level(self.k, &mut out);
        out[0]
    }
}

/// The top: the subtree whose leaves are the roots of the pieces.
fn top_of(t: &'static Table, perm: &CPerm, roots: &[Digest]) -> Subtree {
    assert!(roots.len().is_power_of_two(), "a power of two of pieces");
    subtree(t, perm, roots.len().trailing_zeros(), |out| {
        // SAFETY: room for a digest of 32 bytes a leaf.
        unsafe { (t.put)(out as *mut c_void, roots.as_ptr() as *const c_void, 32 * roots.len() as u64) }
    })
}

/// Pieces of at most 2^`piece` leaves of a tree of 2^k: a piece's bits, and how many there are.
fn pieces_of(k: u32, piece: u32) -> (u32, usize) {
    let p = piece.min(k);
    (p, 1usize << (k - p))
}

/// The tree of 2^k leaves on the host, without its leaves (level 0 is left empty, as `tree_of_states` leaves it),
/// made a piece at a time: `leaves(from, n, out)` writes the leaves `from..from + n` at `out`, in the table's memory.
pub fn host_tree(t: &'static Table, perm: &CPerm, k: u32, piece: u32, leaves: impl Fn(u64, u64, *mut u32)) -> Tree {
    let (p, n) = pieces_of(k, piece);
    let mut levels: Vec<Vec<Digest>> = (0..=k).map(|l| if l == 0 { Vec::new() } else { vec![[0u32; 8]; 1usize << (k - l)] }).collect();
    let mut roots = vec![[0u32; 8]; n];
    for (i, root) in roots.iter_mut().enumerate() {
        let sub = subtree(t, perm, p, |out| leaves((i as u64) << p, 1u64 << p, out));
        for l in 1..=p {
            let w = 1usize << (p - l);
            sub.level(l, &mut levels[l as usize][i * w..(i + 1) * w]);
        }
        *root = sub.root();
    }
    let top = top_of(t, perm, &roots);
    for l in 1..=top.k {
        top.level(l, &mut levels[(p + l) as usize]);
    }
    if k == 0 {
        levels[0] = roots;
    }
    Tree { levels }
}

/// A tree kept in the table's memory: its pieces and its top.
pub struct TableTree {
    k: u32,
    p: u32,
    pieces: Vec<Subtree>,
    top: Subtree,
    root: Digest,
}

impl TableTree {
    /// The tree of 2^k leaves, as [`host_tree`] makes it, kept.
    pub fn new(t: &'static Table, perm: &CPerm, k: u32, piece: u32, leaves: impl Fn(u64, u64, *mut u32)) -> TableTree {
        let (p, n) = pieces_of(k, piece);
        let pieces: Vec<Subtree> = (0..n as u64).map(|i| subtree(t, perm, p, |out| leaves(i << p, 1u64 << p, out))).collect();
        let roots: Vec<Digest> = pieces.iter().map(|s| s.root()).collect();
        let top = top_of(t, perm, &roots);
        let root = top.root();
        TableTree { k, p, pieces, top, root }
    }

    pub fn root(&self) -> Digest {
        self.root
    }

    /// `Tree::path(0, index)` for each index: the siblings of the leaf and of its ancestors up to the level below the
    /// root.
    pub fn paths(&self, t: &'static Table, indices: &[usize]) -> Vec<Vec<Digest>> {
        let depth = self.k as usize;
        let mut out = vec![vec![[0u32; 8]; depth]; indices.len()];
        // The digests wanted of each piece, and of the top: the place in it, and where it goes.
        let mut wants: Vec<Vec<(usize, usize, usize)>> = vec![Vec::new(); self.pieces.len() + 1];
        for (q, &index) in indices.iter().enumerate() {
            assert!(index >> self.k == 0, "a leaf of the tree");
            for l in 0..self.k {
                let node = (index >> l) ^ 1;
                if l < self.p {
                    let w = self.p - l;
                    wants[node >> w].push((before(self.p, l) + (node & ((1 << w) - 1)), q, l as usize));
                } else {
                    wants[self.pieces.len()].push((before(self.top.k, l - self.p) + node, q, l as usize));
                }
            }
        }
        for (i, want) in wants.iter().enumerate().filter(|(_, w)| !w.is_empty()) {
            let sub = self.pieces.get(i).unwrap_or(&self.top);
            let idx: Vec<u64> = want.iter().flat_map(|&(at, _, _)| (0..4).map(move |j| (4 * at + j) as u64)).collect();
            let mut got = vec![0u64; idx.len()];
            // SAFETY: each digest wanted lies inside the subtree, four words of 8 bytes.
            unsafe { (t.gather)(sub.nodes.w(), idx.as_ptr(), idx.len() as u32, got.as_mut_ptr()) };
            for (&(_, q, l), w) in want.iter().zip(got.chunks_exact(4)) {
                // The digest's words of 4 bytes, two in each word gathered, the lower first: both sides are
                // little-endian.
                out[q][l] = core::array::from_fn(|j| (w[j / 2] >> (32 * (j % 2))) as u32);
            }
        }
        out
    }
}

/// A folded codeword and its tree in the table's memory, for the queries of an opening.
pub struct Folded {
    /// 2 `half` entries of the extension.
    pub v: Buf,
    pub half: usize,
    pub tree: TableTree,
}

/// What a query reads of a folded codeword: the pair of its leaf and the leaf's path.
pub struct Read {
    pub pair: [[u64; 2]; 2],
    pub path: Vec<Digest>,
}

impl Folded {
    /// The codeword `v` of 2 `half` entries with the tree of its pairs (`tensor_prove::merkle::pair_tree`).
    pub fn new(t: &'static Table, perm: &CPerm, piece: u32, v: Buf, half: usize) -> Folded {
        assert!(half.is_power_of_two(), "a codeword of a power of two");
        let at = v.w();
        let tree = TableTree::new(t, perm, half.trailing_zeros(), piece, |from, n, out| {
            // SAFETY: the codeword holds 2 half entries, `out` n digests; the range lies below half.
            unsafe { (t.tree_pairs)(perm, at, half as u64, from, n, out) }
        });
        Folded { v, half, tree }
    }

    /// What the queries at the pairs `places` read.
    pub fn reads(&self, t: &'static Table, places: &[usize]) -> Vec<Read> {
        let idx: Vec<u64> = places.iter().flat_map(|&j| [2 * j, 2 * j + 1, 2 * (j + self.half), 2 * (j + self.half) + 1]).map(|x| x as u64).collect();
        let mut got = vec![0u64; idx.len()];
        assert!(places.iter().all(|&j| j < self.half), "a pair of the codeword");
        // SAFETY: the codeword holds 4 half words.
        unsafe { (t.gather)(self.v.w(), idx.as_ptr(), idx.len() as u32, got.as_mut_ptr()) };
        let paths = self.tree.paths(t, places);
        got.chunks_exact(4).zip(paths).map(|(w, path)| Read { pair: [[w[0], w[1]], [w[2], w[3]]], path }).collect()
    }
}
