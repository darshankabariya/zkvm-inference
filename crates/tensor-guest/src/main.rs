//! The guest of milestone M15: the verifier of build B's first slice, and the units it is made of.
//!
//! Input stream: a `u32` mode, then that mode's values.
//!
//! | Mode | Values | Work | Committed |
//! |---|---|---|---|
//! | 0, verify | `stop` (u32); `R` (32 bytes); the proof | `stop` 0: read the inputs and nothing else; 1 to 6: verify up to that stage and stop; 7: verify the whole proof | for 7 only: `R` and the request's root `C`, 64 bytes |
//! | 1, units | `kind`, a parameter (u32 each); one buffer | `kind` 1: rounds of degree `parameter`; 2: Merkle paths of depth `parameter`; 3: leaves of rows of `parameter` elements; 4: leaves of pairs; 5: folds of an opening; 6: multiply-adds | a value that depends on all the work |
//!
//! A run that verifies part of a proof commits nothing, so that it cannot be read as a verification;
//! its prover gas is measured beside the next stage's (the method of milestone M0). A failed check is a
//! panic, exit code 1 (D-010).
#![no_main]
sp1_zkvm::entrypoint!(main);

extern crate alloc;

use sp1_zkvm::io;
use sp1_zkvm::syscalls::Poseidon2State;
use tensor_verify::field::{inner_base, Gl, Gl2};
use tensor_verify::reader::Reader;
use tensor_verify::sponge::{leaf_of_pair, leaf_of_row, root_of_path, Digest, Perm16, Sponge};
use tensor_verify::sumcheck;
use tensor_verify::verifier::{fold, verify, Stage};

/// SP1's Poseidon2 precompile, on SP1's own state (`sp1-lib` 6.10.0, `src/poseidon2.rs`): 16 elements,
/// aligned to 8 bytes, which the call permutes in place. As spike/m14/guest uses it.
struct Precompile(Poseidon2State);

impl Default for Precompile {
    fn default() -> Self {
        Precompile(Poseidon2State::default())
    }
}

impl Perm16 for Precompile {
    #[inline(always)]
    fn state(&mut self) -> &mut [u32; 16] {
        // SAFETY: `Poseidon2State` is `repr(C)` over `[u32; 16]`, and `as_mut_ptr` points at its first
        // element; the reference lives no longer than the borrow of `self`.
        unsafe { &mut *(self.0.as_mut_ptr() as *mut [u32; 16]) }
    }

    #[inline(always)]
    fn permute(&mut self) {
        self.0.permute();
    }
}

/// An input buffer as 64-bit words, in place, and the number of bytes after the last whole word.
/// `read_vec` returns buffers aligned to 8 bytes.
fn words(bytes: &[u8]) -> (&[u64], usize) {
    // SAFETY: every bit pattern is a valid u64; the alignment is checked below.
    let (head, body, tail) = unsafe { bytes.align_to::<u64>() };
    assert!(head.is_empty(), "input buffer is not aligned");
    (body, tail.len())
}

fn digest_bytes(d: &Digest) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (k, v) in d.iter().enumerate() {
        out[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
    }
    out
}

pub fn main() {
    match io::read::<u32>() {
        0 => verify_mode(),
        1 => units_mode(),
        _ => panic!("unknown mode"),
    }
}

fn verify_mode() {
    let stop = io::read::<u32>();
    let r_bytes = io::read_vec();
    let proof = io::read_vec();
    assert!(r_bytes.len() == 32, "the claim: R is 32 bytes");
    let r: Digest = core::array::from_fn(|k| u32::from_le_bytes([r_bytes[4 * k], r_bytes[4 * k + 1], r_bytes[4 * k + 2], r_bytes[4 * k + 3]]));
    if stop == 0 {
        return;
    }
    let (w, tail) = words(&proof);
    if let Some(v) = verify::<Precompile>(&r, w, tail, Stage::from_u32(stop)) {
        io::commit_slice(&digest_bytes(&v.r));
        io::commit_slice(&digest_bytes(&v.c));
    }
}

fn units_mode() {
    let kind = io::read::<u32>();
    let param = io::read::<u32>() as usize;
    let buf = io::read_vec();
    let (w, _) = words(&buf);
    let mut rd = Reader::new(w, 0);
    let mut out = Gl2::ZERO;
    match kind {
        // Rounds: the first claim, then `d + 1` values a round.
        1 => {
            if !w.is_empty() {
                let claim = rd.gl2();
                let n = (w.len() - 2) / (2 * (param + 1));
                let mut t = Sponge::new(Precompile::default());
                out = sumcheck::rounds(claim, param, n, &mut rd, &mut t, "units: a round").0;
            }
        }
        // Paths: a leaf, its index and `param` siblings, then the root, each path.
        2 => {
            let n = w.len() / (4 + 1 + 4 * param + 4);
            let mut p = Precompile::default();
            let mut sib = alloc::vec::Vec::with_capacity(param);
            for _ in 0..n {
                let leaf = rd.digest();
                let index = rd.u64() as u32;
                sib.clear();
                for _ in 0..param {
                    sib.push(rd.digest());
                }
                let root = rd.digest();
                assert!(root_of_path(&mut p, leaf, index, &sib) == root, "units: a path");
            }
            out = Gl2([n as u64, 0]);
        }
        // Leaves of rows of `param` elements.
        3 => {
            let mut p = Precompile::default();
            let rows = if param == 0 { 0 } else { w.len() / param };
            for _ in 0..rows {
                let row = rd.row(param);
                // SAFETY: `Gl` is a single `u64`; the reader checked each is below g.
                let row: &[Gl] = unsafe { core::slice::from_raw_parts(row.as_ptr() as *const Gl, row.len()) };
                let d = leaf_of_row(&mut p, row);
                out = out.add(Gl2([d[0] as u64, d[1] as u64]));
            }
        }
        // Leaves of pairs of the extension.
        4 => {
            let mut p = Precompile::default();
            for _ in 0..w.len() / 4 {
                let (a, b) = (rd.gl2(), rd.gl2());
                let d = leaf_of_pair(&mut p, a, b);
                out = out.add(Gl2([d[0] as u64, d[1] as u64]));
            }
        }
        // Folds of an opening: a challenge and a point, then pairs; the point squared after each.
        5 => {
            if !w.is_empty() {
                let r = rd.gl2();
                let mut y = rd.gl();
                for _ in 0..(w.len() - 3) / 4 {
                    let (a, b) = (rd.gl2(), rd.gl2());
                    out = out.add(fold(a, b, r, y));
                    y = y.mul(y);
                }
            }
        }
        // Multiply-adds: n elements of the extension, then n of the base field, summed in the form of a
        // row's combination in an opening: one wide sum, reduced once a component (Q34).
        6 => {
            let n = w.len() / 3;
            let (c, v) = w.split_at(2 * n);
            out = out.add(inner_base((0..n).map(|k| (Gl2([c[2 * k], c[2 * k + 1]]), Gl(v[k])))));
        }
        _ => panic!("unknown unit"),
    }
    io::commit_slice(&out.0[0].to_le_bytes());
    io::commit_slice(&out.0[1].to_le_bytes());
}
