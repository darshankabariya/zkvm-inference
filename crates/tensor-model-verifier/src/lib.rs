//! Verifies one proof of build B's guest, `crates/tensor-model-guest`, against public inputs only.
//!
//! Build B (`docs/07-stage4-build-b.md`): a tensor proof of a whole request of the integer GPT-2 124M is made
//! beside SP1, SP1's guest `crates/tensor-model-guest` verifies it, and SP1 proves that run. This crate verifies
//! SP1's proof. It has no weights, no tensor proof, no hints and no prover.
//!
//! It gets a proof file as SP1's SDK writes it, and what the caller expects the proof to be about: a request (the
//! prompt and the reply, [`request::Request`]) and `R`, the root of the commitment to the weights (`SPEC-0001`,
//! section 10). It works in two steps:
//!
//! 1. [`open`]: is this a compressed SP1 proof that a run of the recorded program ([`program::Program`]) ended
//!    with exit code 0 and committed these public values? The last word on that is SP1's own verifier for
//!    compressed proofs (`SP1CompressedVerifier` of the crate `sp1-verifier`, release 6.10.0). [`read`] and
//!    [`open`] are those of `crates/verifier/src/lib.rs`, copied, where what SP1 keeps for each check is set out:
//!    a change to one is made in the other.
//! 2. [`compare`]: are the public values, in this order, the claim the caller expects (`SPEC-0001`, section 10),
//!    then 32 bytes, the request's root `C`, then 32 bytes, the SHA-256 of the model's description the caller
//!    expects (M28, `descriptions/`; GPT-2 124M's unless another is given)? `C` is the root of the tensor
//!    proof's commitment to the request; the proof is not published, so `C` is reported and nothing is required
//!    of it. The description states the model's sizes and its wiring; it is an input of the guest, which commits
//!    its SHA-256: nothing in the proof ties it to `R` (`research/review-2026-12-09-verifier.md`, finding F1, of
//!    the nine sizes the description took the place of on 11 Dec 2026). A proof with another description is a
//!    proof of another computation over the same weights, and is refused here: comparing it is the reader's duty
//!    (`SPEC-0001`, section 10).
//!
//! No security claim is made. A `VERIFIED` says that SP1's verifier accepts the proof for the recorded guest
//! program and that the public values are the claim, `C` and the expected description's SHA-256. What that is worth rests on SP1,
//! on the guest program, which nobody has audited, and on build B's checks inside it, whose design is a draft of
//! this repository (`docs/07-stage4-build-b.md`).
#![forbid(unsafe_code)]

pub mod program;
pub mod request;

use std::borrow::Borrow;
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};

use bincode::Options;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use slop_algebra::{AbstractField, PrimeField32};
use sp1_hypercube::PROOF_MAX_NUM_PVS;
use sp1_primitives::{io::SP1PublicValues, SP1Field};
use sp1_recursion_executor::RecursionPublicValues;
use sp1_verifier::compressed::SP1CompressedVerifier;
use sp1_verifier::{SP1Proof, SP1ProofMode};

use program::Program;
use request::{Request, DIGEST_BYTES};

/// The version number of build B's claim (`SPEC-0001`, section 10).
pub const VERSION: u32 = 3;
/// The mode of build B's claim: how the guest computed, not what is claimed.
pub const MODE_B: u32 = 2;
/// The only semantics identifier build B's guest proves (`SPEC-0003`).
pub const SEMANTICS: &str = "intgpt2-v1";
/// The longest semantics identifier and the most requests a claim may hold (`crates/tensor/model/src/claim.rs`).
pub const MAX_SEMANTICS_BYTES: usize = 64;
pub const MAX_REQUESTS: usize = 256;

/// SHA-256 of GPT-2 124M's description, `descriptions/gpt2-124m.txt` (M28): the description this command
/// expects unless it is given another. The file states GPT-2 124M's nine sizes and its wiring; `tests/claim.rs`
/// holds this to the tracked file, and the file to `tensor_model::gpt2::Sizes::GPT2`.
pub const GPT2_DESCRIPTION: &str = "0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426";

/// Bytes of the public values after the claim: `C`, then the SHA-256 of the model's description.
pub const AFTER_CLAIM: usize = 2 * DIGEST_BYTES;

/// [`GPT2_DESCRIPTION`] as bytes.
pub fn gpt2_description() -> [u8; DIGEST_BYTES] {
    request::parse_digest(GPT2_DESCRIPTION).expect("64 hexadecimal digits")
}

/// A proof file as SP1's SDK writes it: the fields of its `SP1ProofWithPublicValues`
/// (crates/sdk/src/proof.rs at release 6.10.0), in its order, encoded with bincode 1. The SDK is
/// not a dependency of this crate, so the struct is written out here.
#[derive(Serialize, Deserialize)]
pub struct ProofFile {
    pub proof: SP1Proof,
    pub public_values: SP1PublicValues,
    pub sp1_version: String,
    pub tee_proof: Option<Vec<u8>>,
}

/// Why a proof is not accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The bytes are not a proof file, or not the one encoding of what they say.
    File(String),
    /// The file names another version of SP1's circuits.
    Version { found: String, expected: String },
    /// The proof is of another kind than compressed.
    Kind(&'static str),
    /// The proof holds no recursion public values of the right number. A mock proof looks so.
    Shape { found: usize },
    /// The proof is about another program: the hash of its verifying key is another one.
    Program { found: [u32; 8] },
    /// The run that was proved ended with this exit code.
    ExitCode(u32),
    /// The public values in the file are not those the proof commits to.
    PublicValues,
    /// SP1's verifier rejects the proof. The text is SP1's.
    Proof(String),
    /// The public values do not begin with a claim, or do not hold `C` and a description's SHA-256 after it, and
    /// nothing else.
    NotAClaim(String),
    /// The public values begin with a claim, and it differs from the expected one in this.
    Claim(Difference),
    /// The claim and `C` are in order, and the description's SHA-256 is not the expected one: the proof is about
    /// another computation.
    Description {
        found: [u8; DIGEST_BYTES],
        expected: [u8; DIGEST_BYTES],
    },
}

/// The first thing in which two claims differ, in the order of the encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Difference {
    Version { found: u32, expected: u32 },
    Mode { found: u32, expected: u32 },
    /// Another `R`: a proof about other weights.
    Root,
    Semantics,
    Requests { found: usize, expected: usize },
    /// Another number of prompt tokens, or the first position at which they differ.
    PromptLength { found: usize, expected: usize },
    PromptToken { at: usize, found: u32, expected: u32 },
    ReplyLength { found: usize, expected: usize },
    ReplyToken { at: usize, found: u32, expected: u32 },
}

impl Refusal {
    /// One word for the reason, for the last line of the command and for the scripts that read it.
    pub fn word(&self) -> &'static str {
        match self {
            Refusal::File(_) => "file",
            Refusal::Version { .. } => "version",
            Refusal::Kind(_) => "kind",
            Refusal::Shape { .. } => "shape",
            Refusal::Program { .. } => "program",
            Refusal::ExitCode(_) => "exit-code",
            Refusal::PublicValues => "public-values",
            Refusal::Proof(_) => "proof",
            Refusal::NotAClaim(_) => "not-a-claim",
            Refusal::Claim(Difference::Version { .. }) => "claim-version",
            Refusal::Claim(Difference::Mode { .. }) => "claim-mode",
            Refusal::Claim(Difference::Root) => "claim-root",
            Refusal::Claim(Difference::Semantics) => "claim-semantics",
            Refusal::Claim(Difference::Requests { .. }) => "claim-requests",
            Refusal::Claim(Difference::PromptLength { .. } | Difference::PromptToken { .. }) => {
                "claim-prompt"
            }
            Refusal::Claim(Difference::ReplyLength { .. } | Difference::ReplyToken { .. }) => {
                "claim-reply"
            }
            Refusal::Description { .. } => "description",
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::File(why) => write!(f, "not a proof file: {why}"),
            Refusal::Version { found, expected } => {
                write!(
                    f,
                    "the file names SP1 circuit version {found:?}, expected {expected:?}"
                )
            }
            Refusal::Kind(kind) => write!(f, "a {kind} proof, expected a compressed one"),
            Refusal::Shape { found } => write!(
                f,
                "the proof holds {found} recursion public values, expected {PROOF_MAX_NUM_PVS}"
            ),
            Refusal::Program { found } => write!(
                f,
                "the proof is about another program: verifying key hash {}",
                program::bytes32(found)
            ),
            Refusal::ExitCode(code) => write!(
                f,
                "the run that was proved ended with exit code {code}, expected 0"
            ),
            Refusal::PublicValues => write!(
                f,
                "the public values in the file are not those the proof commits to"
            ),
            Refusal::Proof(why) => write!(f, "SP1's verifier rejects the proof: {why}"),
            Refusal::NotAClaim(why) => write!(
                f,
                "the public values are not a claim, C and a description's SHA-256: {why}"
            ),
            Refusal::Claim(d) => write!(f, "the proof is about another claim: {d}"),
            Refusal::Description { found, expected } => write!(
                f,
                "the proof is about another model's description: its SHA-256 is {}, expected {}",
                hex(found),
                hex(expected)
            ),
        }
    }
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Difference::Version { found, expected } => {
                write!(f, "version {found}, expected {expected}")
            }
            Difference::Mode { found, expected } => write!(f, "mode {found}, expected {expected}"),
            Difference::Root => write!(f, "another root R of the weights"),
            Difference::Semantics => write!(f, "another semantics identifier"),
            Difference::Requests { found, expected } => {
                write!(f, "{found} requests, expected {expected}")
            }
            Difference::PromptLength { found, expected } => {
                write!(f, "a prompt of {found} tokens, expected {expected}")
            }
            Difference::PromptToken {
                at,
                found,
                expected,
            } => write!(f, "prompt token {at} is {found}, expected {expected}"),
            Difference::ReplyLength { found, expected } => {
                write!(f, "a reply of {found} tokens, expected {expected}")
            }
            Difference::ReplyToken {
                at,
                found,
                expected,
            } => write!(f, "reply token {at} is {found}, expected {expected}"),
        }
    }
}

/// A claim of build B (`SPEC-0001`, section 10): the version, the mode, `R`, the semantics identifier, and the
/// requests, each a prompt and a reply. Build B's guest proves claims of one request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Claim {
    pub version: u32,
    pub mode: u32,
    pub r: [u8; DIGEST_BYTES],
    pub semantics: Vec<u8>,
    /// Each request's prompt and reply.
    pub requests: Vec<(Vec<u32>, Vec<u32>)>,
}

impl Claim {
    /// The claim the caller expects: build B's version and mode, `r`, and the request file's identifier, prompt
    /// and reply. The request file's commitment `H` is not part of it.
    pub fn expected(r: [u8; DIGEST_BYTES], request: &Request) -> Claim {
        Claim {
            version: VERSION,
            mode: MODE_B,
            r,
            semantics: request.semantics.clone(),
            requests: vec![(request.prompt.clone(), request.reply.clone())],
        }
    }

    /// The claim's bytes: the version, the mode, `R`, the identifier after its length, the number of requests,
    /// then each prompt and each reply after its length; every number four bytes, little-endian.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.version.to_le_bytes());
        out.extend_from_slice(&self.mode.to_le_bytes());
        out.extend_from_slice(&self.r);
        out.extend_from_slice(&(self.semantics.len() as u32).to_le_bytes());
        out.extend_from_slice(&self.semantics);
        out.extend_from_slice(&(self.requests.len() as u32).to_le_bytes());
        for (prompt, reply) in &self.requests {
            for tokens in [prompt, reply] {
                out.extend_from_slice(&(tokens.len() as u32).to_le_bytes());
                for t in tokens {
                    out.extend_from_slice(&t.to_le_bytes());
                }
            }
        }
        out
    }

    /// Reads a claim from the start of `bytes`, and says how many bytes it took. Any version and mode are read
    /// in this layout, so that a difference can be named; build B's guest accepts only version 3 and mode 2,
    /// at most 64 bytes of identifier and from 1 to 256 requests, as read here.
    pub fn read(bytes: &[u8]) -> Result<(Claim, usize), String> {
        let mut rd = Reader { bytes, at: 0 };
        let version = rd.u32()?;
        let mode = rd.u32()?;
        let mut r = [0u8; DIGEST_BYTES];
        r.copy_from_slice(rd.take(DIGEST_BYTES)?);
        let n = rd.u32()? as usize;
        if n > MAX_SEMANTICS_BYTES {
            return Err(format!(
                "an identifier of {n} bytes, more than {MAX_SEMANTICS_BYTES}"
            ));
        }
        let semantics = rd.take(n)?.to_vec();
        let count = rd.u32()? as usize;
        if count == 0 || count > MAX_REQUESTS {
            return Err(format!("{count} requests, not from 1 to {MAX_REQUESTS}"));
        }
        let mut requests = Vec::with_capacity(count);
        for _ in 0..count {
            let prompt = rd.tokens()?;
            let reply = rd.tokens()?;
            requests.push((prompt, reply));
        }
        Ok((
            Claim {
                version,
                mode,
                r,
                semantics,
                requests,
            },
            rd.at,
        ))
    }
}

/// Reads the numbers of a claim, little-endian, from the front.
struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .at
            .checked_add(n)
            .filter(|end| *end <= self.bytes.len())
            .ok_or_else(|| format!("they end inside the claim, at byte {}", self.bytes.len()))?;
        let out = &self.bytes[self.at..end];
        self.at = end;
        Ok(out)
    }

    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    /// A list of tokens after its length. No more is allocated than the bytes hold.
    fn tokens(&mut self) -> Result<Vec<u32>, String> {
        let n = self.u32()? as usize;
        let b = self.take(n.checked_mul(4).ok_or("a list of tokens too long")?)?;
        Ok(b.chunks_exact(4)
            .map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]))
            .collect())
    }
}

/// The first thing in which the two claims differ, in the order of the encoding.
pub fn difference(found: &Claim, expected: &Claim) -> Option<Difference> {
    if found.version != expected.version {
        return Some(Difference::Version {
            found: found.version,
            expected: expected.version,
        });
    }
    if found.mode != expected.mode {
        return Some(Difference::Mode {
            found: found.mode,
            expected: expected.mode,
        });
    }
    if found.r != expected.r {
        return Some(Difference::Root);
    }
    if found.semantics != expected.semantics {
        return Some(Difference::Semantics);
    }
    if found.requests.len() != expected.requests.len() {
        return Some(Difference::Requests {
            found: found.requests.len(),
            expected: expected.requests.len(),
        });
    }
    let token = |a: &[u32], b: &[u32]| {
        a.iter()
            .zip(b)
            .enumerate()
            .find(|(_, (x, y))| x != y)
            .map(|(at, (x, y))| (at, *x, *y))
    };
    for ((fp, fr), (ep, er)) in found.requests.iter().zip(&expected.requests) {
        if fp.len() != ep.len() {
            return Some(Difference::PromptLength {
                found: fp.len(),
                expected: ep.len(),
            });
        }
        if let Some((at, found, expected)) = token(fp, ep) {
            return Some(Difference::PromptToken {
                at,
                found,
                expected,
            });
        }
        if fr.len() != er.len() {
            return Some(Difference::ReplyLength {
                found: fr.len(),
                expected: er.len(),
            });
        }
        if let Some((at, found, expected)) = token(fr, er) {
            return Some(Difference::ReplyToken {
                at,
                found,
                expected,
            });
        }
    }
    None
}

/// What [`open`] found in a proof it accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    /// The bytes the guest committed.
    pub public_values: Vec<u8>,
}

/// What [`compare`] found in public values it accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Compared {
    /// Bytes of the claim at the start of the public values.
    pub claim_bytes: usize,
    /// The request's root `C`. Reported; nothing is required of it.
    pub c: [u8; DIGEST_BYTES],
}

fn kind(proof: &SP1Proof) -> &'static str {
    match SP1ProofMode::from(proof) {
        SP1ProofMode::Core => "core",
        SP1ProofMode::Compressed => "compressed",
        SP1ProofMode::Plonk => "PLONK",
        SP1ProofMode::Groth16 => "Groth16",
    }
}

/// Reads a proof file. The bytes must be the one encoding of what they say: nothing may follow
/// the last field, and encoding what was read must give the same bytes back, so that two
/// different files are never read as one proof (a field element of 31 bits fits a 32-bit word
/// more than once).
pub fn read(bytes: &[u8]) -> Result<ProofFile, Refusal> {
    let file = |why: String| Refusal::File(why);
    let decode = || {
        bincode::DefaultOptions::new()
            .with_fixint_encoding()
            .with_limit(bytes.len() as u64)
            .reject_trailing_bytes()
            .deserialize::<ProofFile>(bytes)
    };
    let read = catch_unwind(AssertUnwindSafe(decode))
        .map_err(|_| file("reading it makes SP1's code panic".to_string()))?
        .map_err(|e| file(e.to_string()))?;
    let again = bincode::serialize(&read).map_err(|e| file(e.to_string()))?;
    if again != bytes {
        return Err(file(
            "the bytes are not the encoding of what they say".to_string(),
        ));
    }
    if read.tee_proof.is_some() {
        return Err(file(
            "it carries a TEE signature, which nothing here checks".to_string(),
        ));
    }
    Ok(read)
}

/// Step 1: is `bytes` a compressed proof that a run of `program` ended with exit code 0, and
/// what did that run commit?
pub fn open(bytes: &[u8], program: &Program) -> Result<Opened, Refusal> {
    let file = read(bytes)?;
    if file.sp1_version != program.circuit {
        return Err(Refusal::Version {
            found: file.sp1_version,
            expected: program.circuit.clone(),
        });
    }
    let SP1Proof::Compressed(proof) = &file.proof else {
        return Err(Refusal::Kind(kind(&file.proof)));
    };
    let values = &proof.proof.public_values;
    if values.len() != PROOF_MAX_NUM_PVS {
        return Err(Refusal::Shape {
            found: values.len(),
        });
    }

    // What the proof says about itself, for a refusal in plain words.
    let claimed: &RecursionPublicValues<SP1Field> = values.as_slice().borrow();
    let vkey = claimed.sp1_vk_digest.map(|x| x.as_canonical_u32());
    if vkey != program.vkey {
        return Err(Refusal::Program { found: vkey });
    }
    let exit_code = claimed.exit_code.as_canonical_u32();
    if exit_code != 0 {
        return Err(Refusal::ExitCode(exit_code));
    }
    let public_values = file.public_values.to_vec();
    let committed: Vec<u32> = claimed
        .committed_value_digest
        .iter()
        .flat_map(|word| word.iter().map(|x| x.as_canonical_u32()))
        .collect();
    let digest = Sha256::digest(&public_values);
    if !committed
        .iter()
        .copied()
        .eq(digest.iter().map(|b| u32::from(*b)))
    {
        return Err(Refusal::PublicValues);
    }

    // The proof itself, with the key, the exit code and the digest of the public values once
    // more: SP1's verifier has the last word. A proof it panics on is refused.
    let expected_key = program.vkey.map(SP1Field::from_canonical_u32);
    let check = || {
        SP1CompressedVerifier::new().verify_compressed_with_public_values(
            proof,
            &public_values,
            &expected_key,
        )
    };
    match catch_unwind(AssertUnwindSafe(check)) {
        Ok(Ok(())) => Ok(Opened { public_values }),
        Ok(Err(e)) => Err(Refusal::Proof(e.to_string())),
        Err(_) => Err(Refusal::Proof("it panics on it".to_string())),
    }
}

/// Step 2: are `public_values` the expected claim, then 32 bytes (`C`), then the SHA-256 of the expected
/// description, `description`, and nothing else? In that order: the first thing that is not as expected is the
/// reason.
pub fn compare(
    public_values: &[u8],
    expected: &Claim,
    description: &[u8; DIGEST_BYTES],
) -> Result<Compared, Refusal> {
    let (found, used) = Claim::read(public_values).map_err(Refusal::NotAClaim)?;
    if let Some(d) = difference(&found, expected) {
        return Err(Refusal::Claim(d));
    }
    // Equal fields give equal bytes, since a claim has one encoding; this holds the reader to it.
    if public_values[..used] != expected.encode()[..] {
        return Err(Refusal::NotAClaim(
            "its first bytes read as the expected claim but are not its encoding".to_string(),
        ));
    }
    let rest = &public_values[used..];
    if rest.len() != AFTER_CLAIM {
        return Err(Refusal::NotAClaim(format!(
            "{} bytes follow the claim, expected {AFTER_CLAIM}: C, then the description's SHA-256",
            rest.len()
        )));
    }
    let mut c = [0u8; DIGEST_BYTES];
    c.copy_from_slice(&rest[..DIGEST_BYTES]);
    let mut found = [0u8; DIGEST_BYTES];
    found.copy_from_slice(&rest[DIGEST_BYTES..]);
    if found != *description {
        return Err(Refusal::Description {
            found,
            expected: *description,
        });
    }
    Ok(Compared {
        claim_bytes: used,
        c,
    })
}

/// Both steps.
pub fn verify(
    bytes: &[u8],
    program: &Program,
    expected: &Claim,
    description: &[u8; DIGEST_BYTES],
) -> Result<Compared, Refusal> {
    let opened = open(bytes, program)?;
    compare(&opened.public_values, expected, description)
}

/// Lower-case hexadecimal.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
