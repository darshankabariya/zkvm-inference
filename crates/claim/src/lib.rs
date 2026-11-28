//! The claim a run of the guest is about, as bytes.
//!
//! `specs/SPEC-0001-claim.md`, section 2, lists the public inputs of a proof: the model commitment,
//! the semantics identifier, and for each request its prompt and its reply. That specification
//! leaves their encoding open. This crate fixes the encoding the guests use, in one place, so
//! that the guest, the host and the verifier cannot disagree about it. It is the encoding of this
//! build, not a decision about the final one, and nothing here is a security claim.
//!
//! Since milestone M12 one run of the guest, and so one proof, is about a batch of `N >= 1`
//! requests on one model ([`Batch`]); one request is a batch of one ([`Claim`]). All integers are
//! little-endian `u32`. A batch is, in this order:
//!
//! | Field | Bytes |
//! |---|---|
//! | `version` | 4: [`VERSION`], which is 2 |
//! | `mode` | 4: [`MODE_PLAIN`] or [`MODE_CHECKED`] |
//! | model commitment | 32: SHA-256 of the weights file (SPEC-0003, section 6) |
//! | length of the semantics identifier | 4: at most [`MAX_SEMANTICS_BYTES`] |
//! | semantics identifier | that many bytes, ASCII |
//! | number of requests `N` | 4: at least 1 and at most [`MAX_REQUESTS`] |
//! | then, for each request in order: | |
//! | number of prompt tokens `P` | 4: at least 1 |
//! | prompt token ids | 4 each |
//! | number of reply tokens `R` | 4: at least 1 |
//! | reply token ids | 4 each |
//!
//! Nothing follows the last reply token of the last request. The guest reads these bytes as its
//! first input and commits the same bytes as the start of its public values.
//!
//! The version comes first. The encoding until milestone M12 had no version and began with the
//! mode, 0 or 1, so no claim of that encoding begins with the 2 of this one, and the bytes of an
//! old claim are refused as [`Error::Version`]. The order of the requests is part of the claim:
//! the same requests in another order are another batch, with other bytes.
//!
//! `mode` says how the guest computed, not what is claimed: plain means that it computed every
//! matrix product itself (design 1), checked that it took the products as hints and checked them
//! (design 2, since milestone M3; `specs/SPEC-0002-checked-matmul.md`, a draft that makes no
//! security claim). It is committed so that whoever reads the public values can tell which of the
//! two ran.
//!
//! After the batch the guest commits [`DIGEST_BYTES`] more bytes for each request, in the order
//! of the requests: a digest of the logits it computed at the `R` positions of that request that
//! predict a reply token (`specs/SPEC-0002-checked-matmul.md`, section 6, the sponge of the
//! digest of the hints). Those digests are a test aid for comparing the guest with the native
//! forward pass bit for bit. They are not part of the claim of SPEC-0001.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

/// The version of this encoding, its first field. 2 since milestone M12; the encoding before had
/// no such field and began with the mode.
pub const VERSION: u32 = 2;
/// The guest computes every matrix product itself (design 1).
pub const MODE_PLAIN: u32 = 0;
/// The guest takes every matrix product as a hint and checks it (design 2).
pub const MODE_CHECKED: u32 = 1;
/// Length of the model commitment and of a digest of logits.
pub const DIGEST_BYTES: usize = 32;
/// Longest semantics identifier the encoding accepts.
pub const MAX_SEMANTICS_BYTES: usize = 64;
/// Most requests one batch may hold.
pub const MAX_REQUESTS: usize = 256;

/// Why a byte string is not a claim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// The bytes end before the claim does.
    Short,
    /// Bytes follow the last reply token.
    Trailing,
    /// The first field is not [`VERSION`].
    Version,
    /// The mode is neither plain nor checked.
    Mode,
    /// The semantics identifier is longer than [`MAX_SEMANTICS_BYTES`].
    Semantics,
    /// The number of requests is zero or above [`MAX_REQUESTS`]; or the bytes are a batch of
    /// several requests where one request was asked for ([`Claim::decode`]).
    Requests,
    /// The prompt or the reply of a request has no token.
    Empty,
}

/// One request: a prompt and the reply claimed for it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub prompt: Vec<u32>,
    pub reply: Vec<u32>,
}

/// The public inputs of one run of the guest: `N` requests on one model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Batch {
    pub mode: u32,
    pub commitment: [u8; DIGEST_BYTES],
    pub semantics: Vec<u8>,
    /// At least one and at most [`MAX_REQUESTS`], in the order of the claim.
    pub requests: Vec<Request>,
}

/// The public inputs of a run of the guest on one request: a batch of one.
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

    /// A batch, and nothing of what follows it.
    fn batch(&mut self) -> Result<Batch, Error> {
        if self.u32()? != VERSION {
            return Err(Error::Version);
        }
        let mode = self.u32()?;
        if mode != MODE_PLAIN && mode != MODE_CHECKED {
            return Err(Error::Mode);
        }
        let mut commitment = [0u8; DIGEST_BYTES];
        commitment.copy_from_slice(self.take(DIGEST_BYTES)?);
        let n = self.u32()? as usize;
        if n > MAX_SEMANTICS_BYTES {
            return Err(Error::Semantics);
        }
        let semantics = self.take(n)?.to_vec();
        let count = self.u32()? as usize;
        if count == 0 || count > MAX_REQUESTS {
            return Err(Error::Requests);
        }
        let mut requests = Vec::with_capacity(count);
        for _ in 0..count {
            let prompt = self.tokens()?;
            let reply = self.tokens()?;
            requests.push(Request { prompt, reply });
        }
        Ok(Batch {
            mode,
            commitment,
            semantics,
            requests,
        })
    }
}

impl Batch {
    /// The batch of one request that a claim is.
    pub fn of(claim: &Claim) -> Batch {
        Batch {
            mode: claim.mode,
            commitment: claim.commitment,
            semantics: claim.semantics.clone(),
            requests: vec![Request {
                prompt: claim.prompt.clone(),
                reply: claim.reply.clone(),
            }],
        }
    }

    /// The batch of these claims, in their order. `None` if there is none, if there are more than
    /// [`MAX_REQUESTS`], or if they do not all name the same mode, commitment and semantics.
    pub fn from_claims(claims: &[Claim]) -> Option<Batch> {
        let first = claims.first()?;
        let same = |c: &Claim| {
            c.mode == first.mode && c.commitment == first.commitment && c.semantics == first.semantics
        };
        if claims.len() > MAX_REQUESTS || !claims.iter().all(same) {
            return None;
        }
        Some(Batch {
            mode: first.mode,
            commitment: first.commitment,
            semantics: first.semantics.clone(),
            requests: claims
                .iter()
                .map(|c| Request {
                    prompt: c.prompt.clone(),
                    reply: c.reply.clone(),
                })
                .collect(),
        })
    }

    /// Request `i` as a claim of its own, with the mode, commitment and semantics of the batch.
    pub fn claim(&self, i: usize) -> Claim {
        Claim {
            mode: self.mode,
            commitment: self.commitment,
            semantics: self.semantics.clone(),
            prompt: self.requests[i].prompt.clone(),
            reply: self.requests[i].reply.clone(),
        }
    }

    /// Every request as a claim of its own, in order.
    pub fn claims(&self) -> Vec<Claim> {
        (0..self.requests.len()).map(|i| self.claim(i)).collect()
    }

    /// The numbers of prompt and of reply tokens of every request, in order.
    pub fn sizes(&self) -> Vec<(usize, usize)> {
        self.requests
            .iter()
            .map(|r| (r.prompt.len(), r.reply.len()))
            .collect()
    }

    /// The batch as bytes.
    pub fn encode(&self) -> Vec<u8> {
        let tokens: usize = self
            .requests
            .iter()
            .map(|r| r.prompt.len() + r.reply.len())
            .sum();
        let mut out = Vec::with_capacity(
            8 + DIGEST_BYTES + 4 + self.semantics.len() + 4 + 8 * self.requests.len() + 4 * tokens,
        );
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&self.mode.to_le_bytes());
        out.extend_from_slice(&self.commitment);
        out.extend_from_slice(&(self.semantics.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.semantics);
        out.extend_from_slice(&(self.requests.len() as u32).to_le_bytes());
        for request in &self.requests {
            for tokens in [&request.prompt, &request.reply] {
                out.extend_from_slice(&(tokens.len() as u32).to_le_bytes());
                for t in tokens {
                    out.extend_from_slice(&t.to_le_bytes());
                }
            }
        }
        out
    }

    /// Reads a batch. Every byte must belong to it.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let mut r = Reader { bytes };
        let batch = r.batch()?;
        if !r.bytes.is_empty() {
            return Err(Error::Trailing);
        }
        Ok(batch)
    }
}

impl Claim {
    /// The claim as bytes: the encoding of the batch of this one request.
    pub fn encode(&self) -> Vec<u8> {
        Batch::of(self).encode()
    }

    /// Reads a claim: a batch of exactly one request. Every byte must belong to it.
    pub fn decode(bytes: &[u8]) -> Result<Self, Error> {
        let batch = Batch::decode(bytes)?;
        if batch.requests.len() != 1 {
            return Err(Error::Requests);
        }
        Ok(batch.claim(0))
    }
}

/// Splits the public values of a run into the batch and the digests of the logits, one for each
/// request in order.
pub fn split_batch_public_values(bytes: &[u8]) -> Result<(Batch, Vec<[u8; DIGEST_BYTES]>), Error> {
    let mut r = Reader { bytes };
    let batch = r.batch()?;
    let want = batch.requests.len() * DIGEST_BYTES;
    if r.bytes.len() < want {
        return Err(Error::Short);
    }
    if r.bytes.len() > want {
        return Err(Error::Trailing);
    }
    let digests = r
        .bytes
        .chunks_exact(DIGEST_BYTES)
        .map(|c| {
            let mut digest = [0u8; DIGEST_BYTES];
            digest.copy_from_slice(c);
            digest
        })
        .collect();
    Ok((batch, digests))
}

/// Splits the public values of a run on one request into the claim and the digest of the logits.
pub fn split_public_values(bytes: &[u8]) -> Result<(Claim, [u8; DIGEST_BYTES]), Error> {
    let (batch, digests) = split_batch_public_values(bytes)?;
    if batch.requests.len() != 1 {
        return Err(Error::Requests);
    }
    Ok((batch.claim(0), digests[0]))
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

    fn batch() -> Batch {
        let mut b = Batch::of(&sample());
        b.mode = MODE_CHECKED;
        b.requests.push(Request {
            prompt: vec![7],
            reply: vec![8, 9, 10],
        });
        b.requests.push(Request {
            prompt: vec![1, 2],
            reply: vec![3],
        });
        b
    }

    #[test]
    fn encoding_is_the_documented_layout() {
        let bytes = sample().encode();
        assert_eq!(bytes.len(), 4 + 4 + 32 + 4 + 10 + 4 + 4 + 12 + 4 + 8);
        assert_eq!(&bytes[..4], &[2, 0, 0, 0]);
        assert_eq!(&bytes[4..8], &[0, 0, 0, 0]);
        assert_eq!(bytes[8..40], core::array::from_fn::<u8, 32, _>(|i| i as u8));
        assert_eq!(&bytes[40..44], &[10, 0, 0, 0]);
        assert_eq!(&bytes[44..54], b"intgpt2-v1");
        assert_eq!(&bytes[54..58], &[1, 0, 0, 0]);
        assert_eq!(&bytes[58..62], &[3, 0, 0, 0]);
        // 464 = 0x01d0, 26450 = 0x6752
        assert_eq!(&bytes[62..70], &[0xd0, 0x01, 0, 0, 0x52, 0x67, 0, 0]);
        assert_eq!(&bytes[74..78], &[2, 0, 0, 0]);
        // 50256 = 0xc450
        assert_eq!(&bytes[78..86], &[0x50, 0xc4, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn a_batch_is_its_header_and_then_request_after_request() {
        let b = batch();
        let bytes = b.encode();
        let one = sample().encode();
        // The header of the batch of one, with the mode and the count changed, then the requests.
        assert_eq!(&bytes[..4], &one[..4]);
        assert_eq!(&bytes[4..8], &[1, 0, 0, 0]);
        assert_eq!(&bytes[8..54], &one[8..54]);
        assert_eq!(&bytes[54..58], &[3, 0, 0, 0]);
        assert_eq!(&bytes[58..86], &one[58..]);
        let rest: Vec<u32> = bytes[86..]
            .chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect();
        assert_eq!(rest, [1, 7, 3, 8, 9, 10, 2, 1, 2, 1, 3]);
        assert_eq!(b.sizes(), [(3, 2), (1, 3), (2, 1)]);
    }

    #[test]
    fn decode_inverts_encode() {
        let mut claim = sample();
        assert_eq!(Claim::decode(&claim.encode()), Ok(claim.clone()));
        claim.mode = MODE_CHECKED;
        claim.semantics.clear();
        claim.prompt = vec![u32::MAX];
        assert_eq!(Claim::decode(&claim.encode()), Ok(claim));
        let b = batch();
        assert_eq!(Batch::decode(&b.encode()), Ok(b.clone()));
        assert_eq!(Batch::from_claims(&b.claims()), Some(b.clone()));
        assert_eq!(Batch::of(&b.claim(0)).encode(), b.claim(0).encode());
        // A batch of several requests is not a claim of one.
        assert_eq!(Claim::decode(&b.encode()), Err(Error::Requests));
    }

    #[test]
    fn every_other_length_is_rejected() {
        for bytes in [sample().encode(), batch().encode()] {
            for cut in 0..bytes.len() {
                assert!(Batch::decode(&bytes[..cut]).is_err(), "cut at {cut}");
            }
            let mut longer = bytes.clone();
            longer.push(0);
            assert_eq!(Batch::decode(&longer), Err(Error::Trailing));
        }
    }

    #[test]
    fn the_order_and_the_number_of_the_requests_are_part_of_the_bytes() {
        let b = batch();
        let bytes = b.encode();
        // Two requests exchanged: another batch, other bytes.
        let mut swapped = b.clone();
        swapped.requests.swap(0, 1);
        assert_ne!(swapped.encode(), bytes);
        assert_eq!(Batch::decode(&swapped.encode()), Ok(swapped));
        // One repeated, one dropped.
        let mut repeated = b.clone();
        repeated.requests.push(b.requests[0].clone());
        assert_ne!(repeated.encode(), bytes);
        let mut dropped = b.clone();
        dropped.requests.pop();
        assert_ne!(dropped.encode(), bytes);
        // The count alone changed, the requests as they were: not a batch. One more is short of a
        // request, one fewer leaves a request over.
        let mut more = bytes.clone();
        more[54..58].copy_from_slice(&4u32.to_le_bytes());
        assert_eq!(Batch::decode(&more), Err(Error::Short));
        let mut fewer = bytes.clone();
        fewer[54..58].copy_from_slice(&2u32.to_le_bytes());
        assert_eq!(Batch::decode(&fewer), Err(Error::Trailing));
        let mut none = bytes.clone();
        none[54..58].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(Batch::decode(&none), Err(Error::Requests));
        let mut many = bytes;
        many[54..58].copy_from_slice(&(MAX_REQUESTS as u32 + 1).to_le_bytes());
        assert_eq!(Batch::decode(&many), Err(Error::Requests));
    }

    #[test]
    fn claims_that_differ_in_what_a_batch_shares_make_no_batch() {
        let a = sample();
        assert_eq!(Batch::from_claims(&[]), None);
        for change in 0..3 {
            let mut b = a.clone();
            match change {
                0 => b.mode = MODE_CHECKED,
                1 => b.commitment[0] ^= 1,
                _ => b.semantics.push(b'x'),
            }
            assert_eq!(Batch::from_claims(&[a.clone(), b]), None);
        }
        assert_eq!(Batch::from_claims(&vec![a.clone(); MAX_REQUESTS]).unwrap().requests.len(), MAX_REQUESTS);
        assert_eq!(Batch::from_claims(&vec![a; MAX_REQUESTS + 1]), None);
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
        bytes[58..62].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(Claim::decode(&bytes), Err(Error::Short));
    }

    #[test]
    fn a_claim_of_the_encoding_before_the_version_field_is_refused() {
        // The encoding until milestone M12: mode, commitment, semantics, prompt, reply.
        for mode in [MODE_PLAIN, MODE_CHECKED] {
            let v2 = Claim { mode, ..sample() }.encode();
            let mut old = v2[4..54].to_vec();
            old.extend_from_slice(&v2[58..]);
            assert_eq!(&old[..4], &mode.to_le_bytes());
            assert_eq!(Batch::decode(&old), Err(Error::Version));
        }
        let mut bytes = sample().encode();
        bytes[0] = 3;
        assert_eq!(Batch::decode(&bytes), Err(Error::Version));
    }

    #[test]
    fn public_values_are_the_claim_then_the_digest() {
        let claim = sample();
        let digest = [7u8; DIGEST_BYTES];
        let mut bytes = claim.encode();
        bytes.extend_from_slice(&digest);
        assert_eq!(split_public_values(&bytes), Ok((claim, digest)));
        assert_eq!(split_public_values(&bytes[..3]), Err(Error::Short));
        assert_eq!(split_public_values(&digest[..31]), Err(Error::Version));
        assert!(split_public_values(&bytes[..bytes.len() - 1]).is_err());
    }

    #[test]
    fn public_values_of_a_batch_are_the_batch_then_one_digest_for_each_request() {
        let b = batch();
        let digests = vec![[1u8; DIGEST_BYTES], [2; DIGEST_BYTES], [3; DIGEST_BYTES]];
        let mut bytes = b.encode();
        for d in &digests {
            bytes.extend_from_slice(d);
        }
        assert_eq!(split_batch_public_values(&bytes), Ok((b, digests)));
        // One digest short, one byte long, and a batch where one request was asked for.
        assert_eq!(
            split_batch_public_values(&bytes[..bytes.len() - DIGEST_BYTES]),
            Err(Error::Short)
        );
        let mut longer = bytes.clone();
        longer.push(0);
        assert_eq!(split_batch_public_values(&longer), Err(Error::Trailing));
        assert_eq!(split_public_values(&bytes), Err(Error::Requests));
    }
}
