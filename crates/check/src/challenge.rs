//! Where the challenges come from (SPEC-0002, section 6).
//!
//! The guest has no verifier to send it random numbers, so it derives them from a hash of
//! everything it was given: the model commitment, the semantics identifier, the prompt, the reply
//! and a digest of all hints. That hash is the [`Seed`]. Every challenge vector is then expanded
//! from the seed and a [`Label`] that names the check.
//!
//! The hash is SHA-256, in this one module. Decision P-8 of `plan/DECISIONS.md` (how weights and
//! hints are bound) is pending and may replace it; nothing outside this module calls the hash.
//! Nothing here is a security claim: the argument that this derivation is good enough has not been
//! written (SPEC-0002, section 9).

use alloc::vec::Vec;

use intgpt2_model::Kind;
use sha2::{Digest, Sha256};

use crate::field::{Pair, P};

/// First bytes of the message that is hashed into the seed. It names this derivation and the
/// layout of the hints (SPEC-0002, sections 6 and 8).
pub const SEED_TAG: &[u8; 16] = b"intgpt2-check-v1";

/// The digest of all hints: SHA-256 of the hinted values as little-endian int32, in the order of
/// SPEC-0002, section 8.
pub fn hints_digest(hint_bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(hint_bytes).into()
}

/// What every challenge of one run is derived from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seed(pub [u8; 32]);

impl Seed {
    /// SHA-256 of: the tag, the model commitment, the length of the semantics identifier and the
    /// identifier, the number of prompt tokens and the prompt, the number of reply tokens and the
    /// reply, and the digest of the hints. Lengths and token ids are little-endian `u32`.
    pub fn new(
        commitment: &[u8; 32],
        semantics: &[u8],
        prompt: &[u32],
        reply: &[u32],
        hints_digest: &[u8; 32],
    ) -> Self {
        let mut h = Sha256::new();
        h.update(SEED_TAG);
        h.update(commitment);
        h.update((semantics.len() as u32).to_le_bytes());
        h.update(semantics);
        let mut bytes = Vec::with_capacity(4 * prompt.len().max(reply.len()) + 4);
        for tokens in [prompt, reply] {
            bytes.clear();
            bytes.extend_from_slice(&(tokens.len() as u32).to_le_bytes());
            for t in tokens {
                bytes.extend_from_slice(&t.to_le_bytes());
            }
            h.update(&bytes);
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
