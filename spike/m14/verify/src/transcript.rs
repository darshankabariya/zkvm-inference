//! Two transcripts: what a verifier reads goes in, a challenge comes out.
//!
//! - [`P2Transcript`]: a sponge over SP1's Poseidon2 permutation (16 elements of KoalaBear, the
//!   first 8 the rate), in overwrite mode as SP1's `Poseidon2State` and `SPEC-0002`, section 6.
//!   A message is cut into limbs ([`Ext::LIMBS`] per element, each below 2^30, hence below q);
//!   every 8 limbs overwrite elements 0 to 7 of the state and the permutation is applied; a last
//!   block that is not full is filled up with zeros. The challenge is cut out of elements 0 to 7
//!   of the state after the last permutation ([`Ext::from_p2`]).
//! - [`ShaTranscript`]: a chain of SHA-256. The state is a digest; a message replaces it with the
//!   SHA-256 of the old digest followed by the message's bytes ([`Ext::to_bytes`]); the challenge
//!   is cut out of the new digest ([`Ext::from_sha`]).
//!
//! Both are the simplest form that is the same in the guest and natively. Neither is claimed to be
//! a sound Fiat-Shamir transform.

use sha2::{Digest, Sha256};

use crate::field::{Ext, Q};

/// SP1's Poseidon2 permutation on a state of 16 elements of KoalaBear, each below q. The guest
/// gives it the precompile, through SP1's `Poseidon2State`; the host gives it SP1's permutation
/// computed natively. Both keep the state where the permutation works on it, so no copy is made.
pub trait Perm16 {
    fn state(&mut self) -> &mut [u32; 16];
    fn permute(&mut self);
}

/// A transcript: absorbs the message of one round and returns the round's challenge.
pub trait Transcript<F: Ext> {
    fn absorb_squeeze(&mut self, msg: &[F]) -> F;
}

/// The sponge over Poseidon2.
pub struct P2Transcript<P: Perm16>(pub P);

impl<F: Ext, P: Perm16> Transcript<F> for P2Transcript<P> {
    #[inline(always)]
    fn absorb_squeeze(&mut self, msg: &[F]) -> F {
        let mut limbs = [0u32; 8];
        let mut n = 0;
        for x in msg {
            x.limbs(&mut limbs);
            for &l in &limbs[..F::LIMBS] {
                self.0.state()[n] = l;
                n += 1;
                if n == 8 {
                    self.0.permute();
                    n = 0;
                }
            }
        }
        if n != 0 {
            for k in n..8 {
                self.0.state()[k] = 0;
            }
            self.0.permute();
        }
        F::from_p2(&self.0.state()[..8])
    }
}

/// Permutations a message of `elements` elements of `F` takes in [`P2Transcript`].
pub fn p2_blocks<F: Ext>(elements: usize) -> usize {
    (elements * F::LIMBS).div_ceil(8)
}

/// The chain of SHA-256.
pub struct ShaTranscript(pub [u8; 32]);

/// The longest message of a round: four elements of 16 bytes, after the digest of 32.
const SHA_BUFFER: usize = 32 + 4 * 16;

impl<F: Ext> Transcript<F> for ShaTranscript {
    #[inline(always)]
    fn absorb_squeeze(&mut self, msg: &[F]) -> F {
        let mut buf = [0u8; SHA_BUFFER];
        buf[..32].copy_from_slice(&self.0);
        let mut n = 32;
        for x in msg {
            x.to_bytes(&mut buf[n..n + F::BYTES]);
            n += F::BYTES;
        }
        self.0 = Sha256::digest(&buf[..n]).into();
        F::from_sha(&self.0)
    }
}

/// SHA-256 blocks of 64 bytes for a message of `elements` elements of `F` in [`ShaTranscript`],
/// with SHA-256's padding (one byte 0x80 and the 8-byte length at least).
pub fn sha_blocks<F: Ext>(elements: usize) -> usize {
    (32 + elements * F::BYTES + 9).div_ceil(64)
}

/// Words of the field of KoalaBear, 8 to a permutation, overwriting the rate; a last block that is
/// not full is filled up with zeros. The hash of a proof made of elements of KoalaBear, without a
/// length block: its length is fixed by the protocol. Each word is checked to be below q as it is
/// absorbed (a panic otherwise), as a verifier that reads field elements must. Returns elements 0
/// to 7 of the state.
pub fn hash_words_p2<P: Perm16>(p: &mut P, words: &[u32]) -> [u32; 8] {
    let mut blocks = words.chunks_exact(8);
    for block in &mut blocks {
        let st = p.state();
        for (v, w) in st[..8].iter_mut().zip(block) {
            assert!(*w < Q, "not an element of KoalaBear");
            *v = *w;
        }
        p.permute();
    }
    let rest = blocks.remainder();
    if !rest.is_empty() {
        let st = p.state();
        for (k, v) in st[..8].iter_mut().enumerate() {
            let w = rest.get(k).copied().unwrap_or(0);
            assert!(w < Q, "not an element of KoalaBear");
            *v = w;
        }
        p.permute();
    }
    let mut out = [0u32; 8];
    out.copy_from_slice(&p.state()[..8]);
    out
}

/// SP1's `Poseidon2ByteHash::hash` (`sp1-lib` 6.10.0, `src/poseidon2.rs`), written again for the
/// host: a first block with the number of bytes as a little-endian 64-bit integer, then the bytes
/// in blocks of 24, three to an element, little-endian, the last block filled up with zeros. The
/// guest calls SP1's own function; the host holds it to this one.
pub fn hash_bytes_p2<P: Perm16>(p: &mut P, bytes: &[u8]) -> [u32; 8] {
    let absorb = |p: &mut P, block: &[u8]| {
        let st = p.state();
        for (i, v) in st[..8].iter_mut().enumerate() {
            let b = |k: usize| block.get(3 * i + k).copied().unwrap_or(0) as u32;
            *v = b(0) | b(1) << 8 | b(2) << 16;
        }
        p.permute();
    };
    absorb(p, &(bytes.len() as u64).to_le_bytes());
    for block in bytes.chunks(24) {
        absorb(p, block);
    }
    let mut out = [0u32; 8];
    out.copy_from_slice(&p.state()[..8]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::field::{Gl2, Kb4, M61};

    /// A stand-in permutation for the tests of the encoding: it records what it was given.
    struct Recorder {
        state: [u32; 16],
        seen: std::vec::Vec<[u32; 8]>,
    }
    extern crate std;

    impl Perm16 for Recorder {
        fn state(&mut self) -> &mut [u32; 16] {
            &mut self.state
        }
        fn permute(&mut self) {
            let mut rate = [0u32; 8];
            rate.copy_from_slice(&self.state[..8]);
            self.seen.push(rate);
            for (i, v) in self.state.iter_mut().enumerate() {
                *v = (*v).wrapping_mul(31).wrapping_add(i as u32) % crate::field::Q;
            }
        }
    }

    #[test]
    fn blocks_per_round() {
        // Degree 2 and 3: three and four elements a round.
        assert_eq!((p2_blocks::<M61>(3), p2_blocks::<M61>(4)), (2, 2));
        assert_eq!((p2_blocks::<Kb4>(3), p2_blocks::<Kb4>(4)), (2, 2));
        assert_eq!((p2_blocks::<Gl2>(3), p2_blocks::<Gl2>(4)), (3, 3));
        for n in [3, 4] {
            assert_eq!(sha_blocks::<M61>(n), 2);
            assert_eq!(sha_blocks::<Kb4>(n), 2);
            assert_eq!(sha_blocks::<Gl2>(n), 2);
        }
    }

    #[test]
    fn a_round_is_cut_into_blocks_of_eight_limbs() {
        let mut t = P2Transcript(Recorder {
            state: [0; 16],
            seen: std::vec::Vec::new(),
        });
        let msg = [Kb4([1, 2, 3, 4]), Kb4([5, 6, 7, 8]), Kb4([9, 10, 11, 12])];
        let _ = Transcript::<Kb4>::absorb_squeeze(&mut t, &msg);
        assert_eq!(t.0.seen, std::vec![[1, 2, 3, 4, 5, 6, 7, 8], [9, 10, 11, 12, 0, 0, 0, 0]]);
    }

    #[test]
    fn the_byte_hash_starts_with_the_length() {
        let mut p = Recorder {
            state: [0; 16],
            seen: std::vec::Vec::new(),
        };
        let bytes: std::vec::Vec<u8> = (1..=30).collect();
        hash_bytes_p2(&mut p, &bytes);
        assert_eq!(p.seen.len(), 3);
        assert_eq!(p.seen[0], [30, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(p.seen[1][0], 1 | 2 << 8 | 3 << 16);
        assert_eq!(p.seen[2], [25 | 26 << 8 | 27 << 16, 28 | 29 << 8 | 30 << 16, 0, 0, 0, 0, 0, 0]);
    }
}
