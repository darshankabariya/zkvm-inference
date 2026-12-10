//! The guest of milestone M18 and of milestone M28: the verifier of build B's proof of a whole request
//! (`tensor_model::verify::verify_described`). One program for every model: the model is named by its
//! description (`descriptions/`, `tensor_model::desc`), an input, whose SHA-256 the proof's transcript takes beside
//! `R` and which the program commits; a description of operations its library does not build is refused.
//!
//! Input stream: `stop` (u32); the model's description (its bytes); the claim of `SPEC-0001`, section 10 (its
//! bytes); the proof.
//!
//! | `stop` | Work | Committed |
//! |---|---|---|
//! | 0 | read the inputs and nothing else | nothing |
//! | 1 to 6 | verify up to that stage and stop | nothing |
//! | 7 | verify the whole proof | the claim's bytes as given; the request's root `C` (32 bytes); the description's SHA-256 (32 bytes) |
//!
//! The public values begin with the claim, byte for byte. A run that verifies part of a proof commits
//! nothing, so that it cannot be read as a verification; its prover gas is measured beside the next stage's
//! (the method of milestone M0). A failed check is a panic, exit code 1 (D-010).
#![no_main]
sp1_zkvm::entrypoint!(main);

extern crate alloc;

use sp1_zkvm::io;
use sp1_zkvm::syscalls::Poseidon2State;
use tensor_model::verify::{digest_bytes, verify_described};
use tensor_verify::sponge::Perm16;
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

pub fn main() {
    let stop = io::read::<u32>();
    let description = io::read_vec();
    let claim = io::read_vec();
    let proof = io::read_vec();
    if stop == 0 {
        return;
    }
    let (w, tail) = words(&proof);
    if let Some(v) = verify_described::<Precompile>(&description, &claim, w, tail, Stage::from_u32(stop)) {
        io::commit_slice(&v.claim);
        io::commit_slice(&digest_bytes(&v.c));
        io::commit_slice(&v.desc);
    }
}
