//! M14 spike: the pieces of a verifier of a proof made beside the zkVM, as plain guest code.
//!
//! Milestone M14 (roadmap item 11, decision D-024) asks what it costs SP1's guest, in prover gas, to
//! check a proof of the tensor work of a request that a prover outside the zkVM made: build B of
//! D-024. This crate holds the pieces such a check is made of, each small enough to be measured on
//! its own in SP1's executor (`../host`, which runs `../guest`):
//!
//! | Module | What |
//! |---|---|
//! | [`field`] | the field 2^61 - 1 of the check (`specs/SPEC-0002-checked-matmul.md`, section 3); KoalaBear, of modulus 2^31 - 2^24 + 1, with its extension of degree 4 by x^4 = 3; Goldilocks, of modulus 2^64 - 2^32 + 1, with its extension of degree 2 by x^2 = 7 |
//! | [`transcript`] | two transcripts that turn what the verifier reads into challenges: one over SP1's Poseidon2 permutation, one over SHA-256 |
//! | [`sumcheck`] | the check of one round of a sumcheck, of degree 2 or 3 |
//! | [`merkle`] | the root of a Merkle path, with Poseidon2 or with SHA-256 |
//! | [`eq`] | the table of the equality polynomial for a list of challenges, and an inner product against it |
//!
//! It is a spike, not a verifier: no protocol is put together here, nothing in it is a proof
//! system, and nothing in it is a security claim. In particular the way a challenge is cut out of
//! a hash, and the way field elements are written into a transcript, are chosen to be simple and
//! the same in the guest and natively, not to be sound.
//!
//! The same source runs in the guest and natively, and the host compares the two. Each module's
//! tests compare its arithmetic with a slow reference built on 128-bit remainders.
#![no_std]

extern crate alloc;

pub mod eq;
pub mod field;
pub mod merkle;
pub mod sumcheck;
pub mod transcript;

/// SplitMix64, a small public-domain generator (Steele, Lea and Flood, 2014), used only to make
/// deterministic test inputs, as in `spike/m0`. It is not a source of challenges.
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A value in `[0, m)`, drawn by rejection.
    pub fn below(&mut self, m: u64) -> u64 {
        if m <= 1 {
            return 0;
        }
        let bits = 64 - (m - 1).leading_zeros();
        loop {
            let v = if bits == 64 {
                self.next_u64()
            } else {
                self.next_u64() >> (64 - bits)
            };
            if v < m {
                return v;
            }
        }
    }
}
