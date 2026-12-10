//! The claim of build B (`specs/SPEC-0001-claim.md`, section 10): the encoding of its section 9 with the
//! version 3, build B's mode and `R` as the model commitment. All integers little-endian, 32 bits.
//!
//! | Field | Bytes |
//! |---|---|
//! | version | 4: [`VERSION`], 3 |
//! | mode | 4: [`MODE_B`], 2: the guest verified a tensor proof of build B |
//! | model commitment | 32: `R` |
//! | length of the semantics identifier, then the identifier | 4, then at most 64 |
//! | number of requests `N` | 4: from 1 to 256 |
//! | for each request: `P`, the `P` prompt token ids, `R`, the `R` reply token ids | 4 + 4 P + 4 + 4 R |
//!
//! It is written here, in the tensor workspace, and not in `crates/claim`, which both recorded programs are
//! built from and which does not change (docs/07-stage4-build-b.md, section 12). A test of tensor-model-prove
//! holds its bytes to those `crates/claim` writes for the same fields, field by field. A proof of this build
//! is of one request: a claim of several is read, and the verifier refuses it.
use alloc::vec::Vec;

/// The version of the encoding of build B: section 9's was 2.
pub const VERSION: u32 = 3;
/// Build B's mode: section 9's are 0 (plain) and 1 (checked).
pub const MODE_B: u32 = 2;
pub const MAX_SEMANTICS_BYTES: usize = 64;
pub const MAX_REQUESTS: usize = 256;

/// Why bytes are not a claim of build B.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Short,
    Trailing,
    Version,
    Mode,
    Semantics,
    Requests,
    Empty,
}

impl Error {
    /// The verifier's message for each.
    pub fn message(self) -> &'static str {
        match self {
            Error::Short => "the claim: the bytes end before the claim does",
            Error::Trailing => "the claim: bytes follow the last reply token",
            Error::Version => "the claim: the version is not 3",
            Error::Mode => "the claim: the mode is not build B's",
            Error::Semantics => "the claim: the semantics identifier is longer than 64 bytes",
            Error::Requests => "the claim: the number of requests is not from 1 to 256",
            Error::Empty => "the claim: a prompt or a reply has no token",
        }
    }
}

/// One request: a prompt and its reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    pub prompt: Vec<u32>,
    pub reply: Vec<u32>,
}

/// A claim of build B: `R`, the semantics identifier and the requests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub mode: u32,
    pub r: [u8; 32],
    pub semantics: Vec<u8>,
    pub requests: Vec<Request>,
}

struct Rd<'a> {
    bytes: &'a [u8],
}

impl<'a> Rd<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Error> {
        if self.bytes.len() < n {
            return Err(Error::Short);
        }
        let (h, t) = self.bytes.split_at(n);
        self.bytes = t;
        Ok(h)
    }
    fn u32(&mut self) -> Result<u32, Error> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn tokens(&mut self) -> Result<Vec<u32>, Error> {
        let n = self.u32()? as usize;
        if n == 0 {
            return Err(Error::Empty);
        }
        let b = self.take(n.checked_mul(4).ok_or(Error::Short)?)?;
        Ok(b.chunks_exact(4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect())
    }
}

impl Claim {
    /// A claim of one request.
    pub fn one(r: [u8; 32], semantics: &[u8], prompt: &[u32], reply: &[u32]) -> Claim {
        Claim { mode: MODE_B, r, semantics: semantics.to_vec(), requests: alloc::vec![Request { prompt: prompt.to_vec(), reply: reply.to_vec() }] }
    }

    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&VERSION.to_le_bytes());
        out.extend_from_slice(&self.mode.to_le_bytes());
        out.extend_from_slice(&self.r);
        out.extend_from_slice(&(self.semantics.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.semantics);
        out.extend_from_slice(&(self.requests.len() as u32).to_le_bytes());
        for q in &self.requests {
            for toks in [&q.prompt, &q.reply] {
                out.extend_from_slice(&(toks.len() as u32).to_le_bytes());
                for t in toks.iter() {
                    out.extend_from_slice(&t.to_le_bytes());
                }
            }
        }
        out
    }

    /// Reads a claim; every byte must belong to it.
    pub fn decode(bytes: &[u8]) -> Result<Claim, Error> {
        let mut r = Rd { bytes };
        if r.u32()? != VERSION {
            return Err(Error::Version);
        }
        let mode = r.u32()?;
        if mode != MODE_B {
            return Err(Error::Mode);
        }
        let mut root = [0u8; 32];
        root.copy_from_slice(r.take(32)?);
        let n = r.u32()? as usize;
        if n > MAX_SEMANTICS_BYTES {
            return Err(Error::Semantics);
        }
        let semantics = r.take(n)?.to_vec();
        let count = r.u32()? as usize;
        if count == 0 || count > MAX_REQUESTS {
            return Err(Error::Requests);
        }
        let mut requests = Vec::with_capacity(count);
        for _ in 0..count {
            let prompt = r.tokens()?;
            let reply = r.tokens()?;
            requests.push(Request { prompt, reply });
        }
        if !r.bytes.is_empty() {
            return Err(Error::Trailing);
        }
        Ok(Claim { mode, r: root, semantics, requests })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn a_claim_reads_back() {
        let c = Claim::one([7u8; 32], b"intgpt2-v1", &[1, 2, 3], &[4]);
        let b = c.encode();
        assert_eq!(Claim::decode(&b), Ok(c.clone()));
        assert_eq!(b.len(), 8 + 32 + 4 + 10 + 4 + 4 + 12 + 4 + 4);
        let mut v = b.clone();
        v[0] = 2;
        assert_eq!(Claim::decode(&v), Err(Error::Version));
        let mut m = b.clone();
        m[4] = 1;
        assert_eq!(Claim::decode(&m), Err(Error::Mode));
        let mut t = b.clone();
        t.push(0);
        assert_eq!(Claim::decode(&t), Err(Error::Trailing));
        assert_eq!(Claim::decode(&b[..b.len() - 1]), Err(Error::Short));
        let two = Claim { requests: vec![c.requests[0].clone(), c.requests[0].clone()], ..c };
        assert_eq!(Claim::decode(&two.encode()).map(|x| x.requests.len()), Ok(2));
    }
}
