//! Where the challenges come from (SPEC-0002, section 6).
//!
//! The guest has no verifier to send it random numbers, so it derives them from a hash of
//! everything it was given: the model commitment, the semantics identifier, the prompt, the reply
//! and a digest of all hints. That hash is the [`Seed`]. Every challenge vector is then expanded
//! from the seed and a [`Label`] that names the check.
//!
//! Two hashes, both defined in this one module. The seed and the challenge vectors are SHA-256
//! (`plan/DECISIONS.md`, D-009). The digest of the hints is [`digest`], a sponge over SP1's
//! Poseidon2 permutation (D-011, milestone M7). This crate has no permutation of its own and
//! needs nothing of SP1: the permutation comes in through the trait [`Sponge`], which the guest
//! implements with SP1's precompile and the SP1 workspace (`crates/sp1`) natively with SP1's own
//! constants. Code that runs the check natively is handed the digest as a [`ValuesDigest`].
//! Nothing here is a security claim: the argument that this derivation is good enough has not been
//! written (SPEC-0002, section 9).

use alloc::vec::Vec;

use intgpt2_model::Kind;
use sha2::{Digest, Sha256};

use crate::field::{Pair, P};

/// First bytes of the message that is hashed into the seed. It names this derivation and the
/// layout of the hints (SPEC-0002, sections 6 and 8). `v2` since milestone M7: the digest of the
/// hints is [`digest`] and no longer SHA-256. `v3` since milestone M12: the message holds the
/// requests of a batch, their number first.
pub const SEED_TAG: &[u8; 16] = b"intgpt2-check-v3";

/// Elements of the state that a block overwrites: the rate of the sponge.
pub const RATE: usize = 8;

/// Values of 32 bits that one block holds: 24 bytes, 3 bytes per element.
pub const VALUES_PER_BLOCK: usize = 6;

/// The permutation behind [`digest`]: SP1's Poseidon2 over its field KoalaBear, whose modulus is
/// 2^31 - 2^24 + 1, on a state of 16 elements that starts at zero. A sponge in overwrite mode, as
/// SP1's own `Poseidon2State` of `sp1-lib` 6.10.0 (`src/poseidon2.rs`): each block replaces
/// elements 0 to 7 of the state, and the permutation is applied.
///
/// Implemented outside this crate: in the guest with SP1's precompile, in `crates/sp1` natively.
pub trait Sponge {
    /// Overwrites elements 0 to 7 of the state with `block` and applies the permutation. Every
    /// element of `block` is below 2^24, so below the modulus, which the precompile requires.
    fn absorb(&mut self, block: &[u32; RATE]);
    /// Elements 0 to 7 of the state.
    fn output(self) -> [u32; RATE];
}

/// The digest of 32-bit values (SPEC-0002, section 6), with the permutation that `sponge` gives.
///
/// The values are read as their bytes, each value little-endian, and hashed as `sp1-lib` 6.10.0
/// hashes bytes in `Poseidon2ByteHash::hash`: a first block that holds the number of bytes, as a
/// little-endian unsigned 64-bit integer followed by 16 zero bytes; then the bytes in blocks of 24,
/// the last one filled up with zero bytes; every block read as eight elements of three bytes each,
/// little-endian. Each element is below 2^24, and the bytes of a block are recovered from its
/// elements, so the encoding of a block is injective and the number of bytes comes first. The
/// digest is elements 0 to 7 of the state after the last block, each as a little-endian 32-bit
/// integer: 32 bytes.
///
/// The elements of a block are computed from six 32-bit values at once, without going through
/// single bytes; they are the elements the bytes give.
pub fn digest<S: Sponge>(mut sponge: S, values: &[i32]) -> [u8; 32] {
    let len = (4 * values.len() as u64).to_le_bytes();
    sponge.absorb(&[
        u32::from_le_bytes([len[0], len[1], len[2], 0]),
        u32::from_le_bytes([len[3], len[4], len[5], 0]),
        u32::from_le_bytes([len[6], len[7], 0, 0]),
        0,
        0,
        0,
        0,
        0,
    ]);
    let (blocks, rest) = values.as_chunks::<VALUES_PER_BLOCK>();
    for block in blocks {
        sponge.absorb(&elements(block));
    }
    if !rest.is_empty() {
        let mut last = [0i32; VALUES_PER_BLOCK];
        last[..rest.len()].copy_from_slice(rest);
        sponge.absorb(&elements(&last));
    }
    let out = sponge.output();
    let mut bytes = [0u8; 32];
    for (chunk, element) in bytes.chunks_exact_mut(4).zip(out) {
        chunk.copy_from_slice(&element.to_le_bytes());
    }
    bytes
}

/// Six values, 24 bytes little-endian, as eight elements of three bytes: element `i` is bytes
/// `3i`, `3i + 1` and `3i + 2`, the first the lowest.
#[inline(always)]
pub fn elements(values: &[i32; VALUES_PER_BLOCK]) -> [u32; RATE] {
    const LOW24: u32 = 0x00ff_ffff;
    let w = values.map(|v| v as u32);
    [
        w[0] & LOW24,
        (w[0] >> 24) | ((w[1] & 0xffff) << 8),
        (w[1] >> 16) | ((w[2] & 0xff) << 16),
        w[2] >> 8,
        w[3] & LOW24,
        (w[3] >> 24) | ((w[4] & 0xffff) << 8),
        (w[4] >> 16) | ((w[5] & 0xff) << 16),
        w[5] >> 8,
    ]
}

/// What gives [`digest`] to code that runs the check natively (`crates/host`): SP1's permutation
/// in `crates/sp1`, or a stand-in in a test that is about the check and not about the digest.
pub trait ValuesDigest {
    fn digest(&self, values: &[i32]) -> [u8; 32];
}

/// What every challenge of one run is derived from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seed(pub [u8; 32]);

impl Seed {
    /// The seed of a run on one request: [`Seed::of_batch`] for the batch of that request.
    pub fn new(
        commitment: &[u8; 32],
        semantics: &[u8],
        prompt: &[u32],
        reply: &[u32],
        hints_digest: &[u8; 32],
    ) -> Self {
        Self::of_batch(commitment, semantics, &[(prompt, reply)], hints_digest)
    }

    /// SHA-256 of: the tag, the model commitment, the length of the semantics identifier and the
    /// identifier, the number of requests, then for each request in order the number of its
    /// prompt tokens and the prompt and the number of its reply tokens and the reply, and last
    /// the digest of the hints of all requests. Lengths and token ids are little-endian `u32`.
    /// `requests`: the prompt and the reply of each.
    pub fn of_batch(
        commitment: &[u8; 32],
        semantics: &[u8],
        requests: &[(&[u32], &[u32])],
        hints_digest: &[u8; 32],
    ) -> Self {
        let mut h = Sha256::new();
        h.update(SEED_TAG);
        h.update(commitment);
        h.update((semantics.len() as u32).to_le_bytes());
        h.update(semantics);
        h.update((requests.len() as u32).to_le_bytes());
        let mut bytes = Vec::new();
        for (prompt, reply) in requests {
            for tokens in [prompt, reply] {
                bytes.clear();
                bytes.extend_from_slice(&(tokens.len() as u32).to_le_bytes());
                for t in tokens.iter() {
                    bytes.extend_from_slice(&t.to_le_bytes());
                }
                h.update(&bytes);
            }
        }
        h.update(hints_digest);
        Seed(h.finalize().into())
    }
}

/// Names one check: the kind of product, the block and the head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Label {
    /// 1 to 7: the number of the product in SPEC-0003, section 7.
    pub kind: u8,
    /// The block; 0 for the output head (product 7).
    pub block: u8,
    /// The attention head for products 2 and 3; 0 otherwise.
    pub head: u8,
}

/// The number of a kind of product in SPEC-0003, section 7.
pub fn kind_number(kind: Kind) -> u8 {
    match kind {
        Kind::Attn => 1,
        Kind::Scores => 2,
        Kind::Mix => 3,
        Kind::Proj => 4,
        Kind::Fc => 5,
        Kind::MlpProj => 6,
        Kind::Head => 7,
    }
}

impl Label {
    /// The label of the check of one product. `block` is ignored for the output head and `head`
    /// for every product that has no head. A weights file has at most 64 blocks and 64 heads
    /// (SPEC-0003, section 5.1), so both fit a byte.
    pub fn new(kind: Kind, block: usize, head: usize) -> Self {
        let block = if kind == Kind::Head { 0 } else { block };
        let head = if matches!(kind, Kind::Scores | Kind::Mix) {
            head
        } else {
            0
        };
        assert!(
            block < 256 && head < 256,
            "block or head does not fit the label"
        );
        Label {
            kind: kind_number(kind),
            block: block as u8,
            head: head as u8,
        }
    }
}

/// Four consecutive entries of one copy of a challenge vector: entries `4 * block_no` to
/// `4 * block_no + 3`.
///
/// They are the four little-endian 64-bit words of
/// `SHA-256(seed, kind, block, head, copy, block_no as little-endian u32)`, a message of 40
/// bytes, each word cut to its low 61 bits; the one value of 61 bits that is not a field element,
/// p itself, becomes 0.
pub fn block(seed: &Seed, label: Label, copy: u8, block_no: u32) -> [u64; 4] {
    let mut msg = [0u8; 40];
    msg[..32].copy_from_slice(&seed.0);
    msg[32..36].copy_from_slice(&[label.kind, label.block, label.head, copy]);
    msg[36..].copy_from_slice(&block_no.to_le_bytes());
    let digest: [u8; 32] = Sha256::digest(msg).into();
    core::array::from_fn(|i| {
        let word = u64::from_le_bytes(digest[8 * i..8 * i + 8].try_into().unwrap()) & P;
        if word == P {
            0
        } else {
            word
        }
    })
}

/// The first `len` entries of both copies of the challenge vector with this label.
pub fn challenges(seed: &Seed, label: Label, len: usize) -> Vec<Pair> {
    let mut out = Vec::with_capacity(len + 3);
    let mut block_no = 0u32;
    while out.len() < len {
        let (a, b) = (
            block(seed, label, 0, block_no),
            block(seed, label, 1, block_no),
        );
        for i in 0..4 {
            out.push([a[i], b[i]]);
        }
        block_no += 1;
    }
    out.truncate(len);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    /// Records the blocks it absorbs; its state is the last block. Not a permutation: it is for
    /// what [`digest`] hands to the sponge, not for the digest itself.
    struct Blocks(Vec<[u32; RATE]>);

    impl Sponge for &mut Blocks {
        fn absorb(&mut self, block: &[u32; RATE]) {
            self.0.push(*block);
        }
        fn output(self) -> [u32; RATE] {
            *self.0.last().unwrap()
        }
    }

    /// The elements of 24 bytes as `sp1-lib` 6.10.0 packs them in `absorb_byte_block`
    /// (`src/poseidon2.rs`): three bytes per element, the first the lowest.
    fn bytewise(bytes: &[u8; 24]) -> [u32; RATE] {
        core::array::from_fn(|i| {
            bytes[3 * i] as u32 | (bytes[3 * i + 1] as u32) << 8 | (bytes[3 * i + 2] as u32) << 16
        })
    }

    fn le_bytes(values: &[i32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn pattern(n: usize) -> Vec<i32> {
        (0..n)
            .map(|i| 0x9e37_79b9u32.wrapping_mul(i as u32 + 1) as i32)
            .collect()
    }

    #[test]
    fn a_block_has_the_elements_of_its_bytes_and_each_is_below_2_to_the_24() {
        let mut cases = vec![[0i32; 6], [-1; 6], [i32::MIN; 6], [i32::MAX; 6]];
        for start in 0..50 {
            let v = pattern(start + 6);
            cases.push(v[start..].try_into().unwrap());
        }
        for values in cases {
            let bytes: [u8; 24] = le_bytes(&values).try_into().unwrap();
            let e = elements(&values);
            assert_eq!(e, bytewise(&bytes), "{values:?}");
            assert!(e.iter().all(|&x| x < 1 << 24));
            // The bytes come back from the elements: the encoding of a block is injective.
            let back: Vec<u8> = e
                .iter()
                .flat_map(|x| x.to_le_bytes()[..3].to_vec())
                .collect();
            assert_eq!(back, bytes);
        }
    }

    #[test]
    fn the_sponge_gets_the_length_then_the_values_in_blocks_padded_with_zeros() {
        for n in 0..=20 {
            let values = pattern(n);
            let mut seen = Blocks(Vec::new());
            digest(&mut seen, &values);
            // The length block, then one block per six values or part of six.
            assert_eq!(seen.0.len(), 1 + n.div_ceil(6), "{n}");
            let mut len = [0u8; 24];
            len[..8].copy_from_slice(&(4 * n as u64).to_le_bytes());
            assert_eq!(seen.0[0], bytewise(&len), "{n}");
            let mut bytes = le_bytes(&values);
            bytes.resize(24 * n.div_ceil(6), 0);
            for (k, block) in seen.0[1..].iter().enumerate() {
                let want: [u8; 24] = bytes[24 * k..24 * k + 24].try_into().unwrap();
                assert_eq!(*block, bytewise(&want), "{n} block {k}");
            }
        }
    }

    #[test]
    fn the_digest_is_the_output_as_little_endian_words() {
        let mut seen = Blocks(Vec::new());
        let d = digest(&mut seen, &pattern(7));
        let last = *seen.0.last().unwrap();
        for (i, element) in last.iter().enumerate() {
            assert_eq!(d[4 * i..4 * i + 4], element.to_le_bytes());
        }
    }
}
