//! The guest of milestone M17: the verifier of build B's proof of one block of the integer GPT-2
//! (`tensor_full::verify::verify_block`).
//!
//! Input stream: `stop` (u32); the block's six sizes (`n_embd`, `n_head`, log2 of a head's size, `d_mlp`,
//! the entries of `EXP`, log2 of those of `GELU`; u64 each); `R` (32 bytes); the proof.
//!
//! | `stop` | Work | Committed |
//! |---|---|---|
//! | 0 | read the inputs and nothing else | nothing |
//! | 1 to 6 | verify up to that stage and stop | nothing |
//! | 7 | verify the whole proof | the eight sizes the transcript took (`Dims::params`: the six, then `log_t` and `log_e`), u64 each, little-endian; `R`; the request's root `C`: 128 bytes |
//!
//! A run that verifies part of a proof commits nothing, so that it cannot be read as a verification; its
//! prover gas is measured beside the next stage's (the method of milestone M0). A failed check is a panic,
//! exit code 1 (D-010).
#![no_main]
sp1_zkvm::entrypoint!(main);

extern crate alloc;

use sp1_zkvm::io;
use sp1_zkvm::syscalls::Poseidon2State;
use tensor_full::block::Dims;
use tensor_full::verify::verify_block;
use tensor_verify::sponge::{Digest, Perm16};
use tensor_verify::verifier::Stage;

/// SP1's Poseidon2 precompile, on SP1's own state (`sp1-lib` 6.10.0, `src/poseidon2.rs`), as
/// crates/tensor-guest uses it.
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
    let stop = io::read::<u32>();
    let sizes = io::read::<[u64; 6]>();
    let r_bytes = io::read_vec();
    let proof = io::read_vec();
    assert!(r_bytes.len() == 32, "the claim: R is 32 bytes");
    let r: Digest = core::array::from_fn(|k| u32::from_le_bytes([r_bytes[4 * k], r_bytes[4 * k + 1], r_bytes[4 * k + 2], r_bytes[4 * k + 3]]));
    if stop == 0 {
        return;
    }
    let [d, heads, dh_log, f, n_exp, gelu_log] = sizes;
    assert!(dh_log < 32 && gelu_log < 32, "the claim: the sizes are out of range");
    let base = Dims {
        d: d as usize,
        heads: heads as usize,
        dh_log: dh_log as u32,
        f: f as usize,
        n_exp: n_exp as usize,
        gelu_log: gelu_log as u32,
        log_t: 0,
        log_e: 0,
    };
    let (w, tail) = words(&proof);
    if let Some(v) = verify_block::<Precompile>(base, &r, w, tail, Stage::from_u32(stop)) {
        let dims = Dims { log_t: v.log_t, log_e: v.log_e, ..base };
        for p in dims.params() {
            io::commit_slice(&p.to_le_bytes());
        }
        io::commit_slice(&digest_bytes(&v.r));
        io::commit_slice(&digest_bytes(&v.c));
    }
}
