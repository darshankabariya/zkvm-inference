//! M0 spike guest: read a large input, sum its bytes, hash it.
//!
//! Input stream: a `u32` mode, then (unless the mode is 0) one byte buffer.
//!
//! | Mode | Work | Public values committed |
//! |---|---|---|
//! | 0 | nothing (start-up only) | none |
//! | 1 | read the buffer | length |
//! | 3 | read, sum the bytes | length, sum |
//! | 5 | read, SHA-256 | length, digest |
//! | 7 | read, sum, SHA-256 | length, sum, digest |
#![no_main]
sp1_zkvm::entrypoint!(main);

use sha2::{Digest, Sha256};

pub fn main() {
    let mode = sp1_zkvm::io::read::<u32>();
    if mode == 0 {
        return;
    }

    // The whole buffer arrives through one HINT_LEN and one HINT_READ syscall, into the reserved
    // input region. Nothing is copied by guest instructions.
    let data = sp1_zkvm::io::read_vec();
    sp1_zkvm::io::commit(&(data.len() as u64));

    if mode & 2 != 0 {
        let sum: u64 = data.iter().map(|&b| b as u64).sum();
        sp1_zkvm::io::commit(&sum);
    }

    if mode & 4 != 0 {
        let digest: [u8; 32] = Sha256::digest(&data).into();
        sp1_zkvm::io::commit_slice(&digest);
    }
}
