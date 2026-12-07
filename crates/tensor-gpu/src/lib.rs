//! The C interface of `ffi/host.cpp`: the host's build of the code that the card's kernels run
//! (`include/zk/`). An element of Goldilocks is a `u64` below g; one of its extension two (`c0`, `c1`).
//! `tests/agree.rs` holds every function here to the CPU prover of `crates/tensor`. Nothing here runs on a
//! card; the card's side is `cuda/bench.cu`.

#![allow(clippy::missing_safety_doc)]

extern "C" {
    pub fn zkg_gl_ops(a: *const u64, b: *const u64, n: usize, add: *mut u64, sub: *mut u64, mul: *mut u64, half: *mut u64);
    pub fn zkg_gl2_ops(a: *const u64, b: *const u64, base: *const u64, n: usize, mul: *mut u64, mul_base: *mut u64,
                       half: *mut u64);
    pub fn zkg_root_of_unity(log_n: u32) -> u64;
    pub fn zkg_sha256(msg: *const u8, len: usize, out: *mut u8);
    pub fn zkg_row_sha(row: *const u64, n: usize, out: *mut u8);
    pub fn zkg_standin(s: *mut u32);
    pub fn zkg_leaf_of_row(row: *const u64, n: usize, out: *mut u32);
    pub fn zkg_leaf_of_pair(a: *const u64, b: *const u64, out: *mut u32);
    pub fn zkg_compress(left: *const u32, right: *const u32, out: *mut u32);
    pub fn zkg_row_tree_root(cw: *const u64, cols: u32, size: usize, root: *mut u32);
    pub fn zkg_pair_tree_root(v: *const u64, len: usize, root: *mut u32);
    pub fn zkg_encode(column: *const u64, h: u32, out: *mut u64);
    pub fn zkg_fold(v: *const u64, len: usize, r: *const u64, out: *mut u64);
    pub fn zkg_fold_base(v: *const u64, len: usize, r: *const u64, out: *mut u64);
    pub fn zkg_eq_table(z: *const u64, k: u32, out: *mut u64);
    pub fn zkg_up(p: *const u64, q: *const u64, len: usize, pout: *mut u64, qout: *mut u64);
    pub fn zkg_gkr_round(eqt: *const u64, eq_len: usize, arrs: *const *const u64, lp: *const u64, instances: u32,
                         out: *mut u64);
    pub fn zkg_zero_round(j: u32, u: *const *const u64, y: *const u64, eq: *const u64, len: usize, m: *const u64,
                          b: *const u64, p: *const *const u64, gamma: *const u64, delta: *const u64,
                          coeff: *const u64, out: *mut u64);
    pub fn zkg_zero_check(n: u32, u: *const *const u64, y: *const u64, eq: *const u64, m: *const u64, b: *const u64,
                          p: *const *const u64, gamma: *const u64, delta: *const u64, coeff: *const u64,
                          r: *const u64, sums: *mut u64);
    pub fn zkg_product_round(a: *const u64, b: *const u64, len: usize, out: *mut u64);
    pub fn zkg_product_round_base(a: *const u64, b: *const u64, len: usize, out: *mut u64);
    pub fn zkg_fold_pair(a: *const u64, b: *const u64, r: *const u64, y: u64, out: *mut u64);
    pub fn zkg_combine(cw: *const u64, size: usize, cols: u32, coeff: *const u64, out: *mut u64);
    pub fn zkg_gkr(p: *const u64, q: *const u64, k: u32, seed: u64, sums: *mut u64);
    pub fn zkg_batching(v: *const u64, w: *const u64, n: u32, seed: u64, sums: *mut u64);
    pub fn zkg_opening(g: *const u64, eqt: *const u64, layer: *const u64, h: u32, seed: u64, sums: *mut u64,
                       roots: *mut u32);
}

/// The challenges of the passes (`Draw` in include/zk/host_ref.hpp): SplitMix64 (Steele, Lea and Flood,
/// 2014) on a counter, each part reduced below g.
pub struct Draw(pub u64);

impl Draw {
    pub fn next64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    pub fn gl(&mut self) -> u64 {
        self.next64() % 0xFFFF_FFFF_0000_0001
    }
    pub fn gl2(&mut self) -> [u64; 2] {
        let a = self.gl();
        [a, self.gl()]
    }
}
