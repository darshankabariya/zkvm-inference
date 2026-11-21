//! The claim a run of the guest is about, as bytes.
//!
//! `specs/SPEC-0001-claim.md`, section 2, lists the public inputs of a proof: the model commitment,
//! the semantics identifier, the prompt and the reply. That specification leaves their encoding
//! open. This crate fixes the encoding the first guest uses, in one place, so that the guest, the
//! host and later a verifier cannot disagree about it. It is the encoding of this build, not a
//! decision about the final one, and nothing here is a security claim.
//!
//! All integers are little-endian `u32`. A claim is, in this order:
//!
//! | Field | Bytes |
//! |---|---|
//! | `mode` | 4: [`MODE_PLAIN`] or [`MODE_CHECKED`] |
//! | model commitment | 32: SHA-256 of the weights file (SPEC-0003, section 6) |
//! | length of the semantics identifier | 4: at most [`MAX_SEMANTICS_BYTES`] |
//! | semantics identifier | that many bytes, ASCII |
//! | number of prompt tokens `P` | 4: at least 1 |
//! | prompt token ids | 4 each |
//! | number of reply tokens `R` | 4: at least 1 |
//! | reply token ids | 4 each |
//!
//! Nothing follows the last reply token. The guest reads these bytes as its first input and
//! commits the same bytes as the start of its public values.
//!
//! `mode` says how the guest computed, not what is claimed: plain means that it computed every
//! matrix product itself (design 1), checked that it took the products as hints and checked them
//! (design 2, since milestone M3; `specs/SPEC-0002-checked-matmul.md`, a draft that makes no
//! security claim). It is committed so that whoever reads the public values can tell which of the
//! two ran.
//!
//! After the claim the guest commits [`DIGEST_BYTES`] more bytes: the SHA-256 digest of the
//! logits it computed at the `R` positions that predict a reply token, each logit as a
//! little-endian int32, position after position. That digest is a test aid for comparing the
//! guest with the native forward pass bit for bit. It is not part of the claim of SPEC-0001.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::vec::Vec;

/// The guest computes every matrix product itself (design 1).
pub const MODE_PLAIN: u32 = 0;
/// The guest takes every matrix product as a hint and checks it (design 2).
pub const MODE_CHECKED: u32 = 1;
/// Length of the model commitment and of the digest of the logits.
pub const DIGEST_BYTES: usize = 32;
/// Longest semantics identifier the encoding accepts.
pub const MAX_SEMANTICS_BYTES: usize = 64;

/// Why a byte string is not a claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The bytes end before the claim does.
    Short,
    /// Bytes follow the last reply token.
    Trailing,
    /// The mode is neither plain nor checked.
    Mode,
    /// The semantics identifier is longer than [`MAX_SEMANTICS_BYTES`].
    Semantics,
    /// The prompt or the reply has no token.
    Empty,
}

/// The public inputs of one run of the guest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub mode: u32,
    pub commitment: [u8; DIGEST_BYTES],
    pub semantics: Vec<u8>,
    pub prompt: Vec<u32>,
    pub reply: Vec<u32>,
}

/// Reads the encoding front to back.
struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        if self.bytes.len() < n {
            return Err(Error::Short);
        }
        let (head, tail) = self.bytes.split_at(n);
        self.bytes = tail;
        Ok(head)
    }

    fn u32(&mut self) -> Result<u32, Error> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// A count followed by that many token ids. The length is checked before anything is
    /// allocated, so a large count in a short input costs nothing.
    fn tokens(&mut self) -> Result<Vec<u32>, Error> {
        let n = self.u32()? as usize;
        if n == 0 {
            return Err(Error::Empty);
        }
        let bytes = self.take(n.checked_mul(4).ok_or(Error::Short)?)?;
        Ok(bytes
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect())
    }
}

impl Claim {
    /// The claim as bytes.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(
            4 + DIGEST_BYTES
                + 4
                + self.semantics.len()
                + 8
                + 4 * (self.prompt.len() + self.reply.len()),
        );
        out.extend_from_slice(&self.mode.to_le_bytes());
        out.extend_from_slice(&self.commitment);
        out.extend_from_slice(&(self.semantics.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.semantics);
        for tokens in [&self.prompt, &self.reply] {
            out.extend_from_slice(&(tokens.len() as u32).to_le_bytes());
            for t in tokens {
                out.extend_from_slice(&t.to_le_bytes());
            }
        }
        out
    }

    /// Reads a claim. Every byte must belong to it.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader { bytes };
        let mode = r.u32()?;
        if mode != MODE_PLAIN && mode != MODE_CHECKED {
            return Err(Error::Mode);
        }
        let mut commitment = [0u8; DIGEST_BYTES];
        commitment.copy_from_slice(r.take(DIGEST_BYTES)?);
        let n = r.u32()? as usize;
        if n > MAX_SEMANTICS_BYTES {
            return Err(Error::Semantics);
        }
        let semantics = r.take(n)?.to_vec();
        let prompt = r.tokens()?;
        let reply = r.tokens()?;
        if !r.bytes.is_empty() {
            return Err(Error::Trailing);
        }
        Ok(Claim {
            mode,
            commitment,
            semantics,
            prompt,
            reply,
        })
    }
}

/// Splits the public values of a run into the claim and the digest of the logits.
pub fn split_public_values(bytes: &[u8]) -> Result<(Claim, [u8; DIGEST_BYTES]), Error> {
    if bytes.len() < DIGEST_BYTES {
        return Err(Error::Short);
    }
    let (claim, tail) = bytes.split_at(bytes.len() - DIGEST_BYTES);
    let mut digest = [0u8; DIGEST_BYTES];
    digest.copy_from_slice(tail);
    Ok((Claim::decode(claim)?, digest))
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn sample() -> Claim {
        Claim {
            mode: MODE_PLAIN,
            commitment: core::array::from_fn(|i| i as u8),
            semantics: b"intgpt2-v1".to_vec(),
            prompt: vec![464, 26450, 1364],
            reply: vec![50256, 0],
        }
    }

    #[test]
    fn encoding_is_the_documented_layout() {
        let bytes = sample().encode();
        assert_eq!(bytes.len(), 4 + 32 + 4 + 10 + 4 + 12 + 4 + 8);
        assert_eq!(&bytes[..4], &[0, 0, 0, 0]);
        assert_eq!(bytes[4..36], core::array::from_fn::<u8, 32, _>(|i| i as u8));
        assert_eq!(&bytes[36..40], &[10, 0, 0, 0]);
        assert_eq!(&bytes[40..50], b"intgpt2-v1");
        assert_eq!(&bytes[50..54], &[3, 0, 0, 0]);
        // 464 = 0x01d0, 26450 = 0x6752
        assert_eq!(&bytes[54..62], &[0xd0, 0x01, 0, 0, 0x52, 0x67, 0, 0]);
        assert_eq!(&bytes[66..70], &[2, 0, 0, 0]);
        // 50256 = 0xc450
        assert_eq!(&bytes[70..78], &[0x50, 0xc4, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn decode_inverts_encode() {
        let mut claim = sample();
        assert_eq!(Claim::decode(&claim.encode()), Ok(claim.clone()));
        claim.mode = MODE_CHECKED;
        claim.semantics.clear();
        claim.prompt = vec![u32::MAX];
        assert_eq!(Claim::decode(&claim.encode()), Ok(claim));
    }

    #[test]
    fn every_other_length_is_rejected() {
        let bytes = sample().encode();
        for cut in 0..bytes.len() {
            assert!(Claim::decode(&bytes[..cut]).is_err(), "cut at {cut}");
        }
        let mut longer = bytes.clone();
        longer.push(0);
        assert_eq!(Claim::decode(&longer), Err(Error::Trailing));
    }

    #[test]
    fn malformed_fields_are_rejected() {
        let mut claim = sample();
        claim.mode = 2;
        assert_eq!(Claim::decode(&claim.encode()), Err(Error::Mode));
        let mut claim = sample();
        claim.semantics = vec![b'x'; MAX_SEMANTICS_BYTES + 1];
        assert_eq!(Claim::decode(&claim.encode()), Err(Error::Semantics));
        let mut claim = sample();
        claim.reply.clear();
        assert_eq!(Claim::decode(&claim.encode()), Err(Error::Empty));
        let mut claim = sample();
        claim.prompt.clear();
        assert_eq!(Claim::decode(&claim.encode()), Err(Error::Empty));
        // A token count far beyond the input must fail without allocating for it.
        let mut bytes = sample().encode();
        bytes[50..54].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(Claim::decode(&bytes), Err(Error::Short));
    }

    #[test]
    fn public_values_are_the_claim_then_the_digest() {
        let claim = sample();
        let digest = [7u8; DIGEST_BYTES];
        let mut bytes = claim.encode();
        bytes.extend_from_slice(&digest);
        assert_eq!(split_public_values(&bytes), Ok((claim, digest)));
        assert_eq!(split_public_values(&digest[..31]), Err(Error::Short));
        assert!(split_public_values(&bytes[..bytes.len() - 1]).is_err());
    }
}
