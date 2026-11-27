//! Verifies one proof of the guest of `crates/guest` against public inputs only (milestone M5).
//!
//! The verifier has no weights, no hints and no prover. It gets a proof file as SP1's SDK writes
//! it, and what the caller expects the proof to be about: a claim (`crates/claim`; the prompt, the
//! reply, the model commitment, the semantics identifier, the mode) and a program
//! ([`program::Program`], by default the recorded one). It works in two steps:
//!
//! 1. [`open`]: is this a compressed SP1 proof that a run of *that program* ended with *exit code
//!    0* and committed *these public values*? The last word on that is SP1's own verifier for
//!    compressed proofs (`SP1CompressedVerifier` of the crate `sp1-verifier`, release 6.10.0).
//! 2. [`compare`]: are the public values exactly the claim the caller expects, followed by the
//!    32-byte digest of the logits? That digest is a test aid of the guest and not part of the
//!    claim of SPEC-0001. It is read and reported, and nothing is required of it.
//!
//! Where SP1 keeps what step 1 asks for, as read in its source at release 6.10.0 (commit
//! d83ed91): a compressed proof carries a list of field elements, its recursion public values
//! (`RecursionPublicValues`, crates/recursion/executor/src/public_values.rs), among them
//! `sp1_vk_digest`, the hash of the program's verifying key; `exit_code`; and
//! `committed_value_digest`, the SHA-256 of the bytes the guest committed. `verify_compressed`
//! (crates/verifier/src/compressed/internal.rs) checks the proof itself, the exit code and the
//! key; `verify_compressed_with_public_values` also checks the digest. This crate reads the three
//! first, only to say in plain words why a proof is refused, and then calls that function: a
//! proof is accepted only if SP1's verifier accepts it. A reason that names one of the three says
//! what the file claims about itself, not that the rest of the proof is in order.
//!
//! No security claim is made. A `VERIFIED` says that SP1's verifier accepts the proof for the
//! recorded guest program and that the public values are the claim. What that is worth rests on
//! SP1, on the guest program, which nobody has audited, and on the check inside it, whose
//! specification is a draft (`specs/SPEC-0002-checked-matmul.md`).
#![forbid(unsafe_code)]

pub mod program;
pub mod request;

use std::borrow::Borrow;
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};

use bincode::Options;
use intgpt2_claim::{split_batch_public_values, Batch, Claim, DIGEST_BYTES};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use slop_algebra::{AbstractField, PrimeField32};
use sp1_hypercube::PROOF_MAX_NUM_PVS;
use sp1_primitives::{io::SP1PublicValues, SP1Field};
use sp1_recursion_executor::RecursionPublicValues;
use sp1_verifier::compressed::SP1CompressedVerifier;
use sp1_verifier::{SP1Proof, SP1ProofMode};

use program::Program;
use request::mode_name;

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
    /// The public values are not a claim followed by a digest.
    NotAClaim(String),
    /// The public values are a claim, and it differs from the expected one in this.
    Claim(Difference),
    /// The public values are a batch of the expected number of requests on the expected model,
    /// and request `request` of it, counted from 0, is another one than expected: its prompt or
    /// its reply differs (milestone M12). For a batch of one request the difference is reported
    /// as [`Refusal::Claim`], as before.
    Request {
        request: usize,
        difference: Difference,
    },
}

/// The first thing in which two claims differ, in the order of the encoding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Difference {
    Mode {
        found: u32,
        expected: u32,
    },
    Commitment,
    Semantics,
    /// Another number of prompt tokens, or the first position at which they differ.
    PromptLength {
        found: usize,
        expected: usize,
    },
    PromptToken {
        at: usize,
        found: u32,
        expected: u32,
    },
    ReplyLength {
        found: usize,
        expected: usize,
    },
    ReplyToken {
        at: usize,
        found: u32,
        expected: u32,
    },
    /// Another number of requests (milestone M12).
    Requests {
        found: usize,
        expected: usize,
    },
}

impl Refusal {
    /// One word for the reason, at the start of the line the command prints.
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
            Refusal::Claim(Difference::Mode { .. }) => "claim-mode",
            Refusal::Claim(Difference::Commitment) => "claim-commitment",
            Refusal::Claim(Difference::Semantics) => "claim-semantics",
            Refusal::Claim(Difference::PromptLength { .. } | Difference::PromptToken { .. }) => {
                "claim-prompt"
            }
            Refusal::Claim(Difference::ReplyLength { .. } | Difference::ReplyToken { .. }) => {
                "claim-reply"
            }
            Refusal::Claim(Difference::Requests { .. }) => "claim-requests",
            Refusal::Request { difference, .. } => match difference {
                Difference::ReplyLength { .. } | Difference::ReplyToken { .. } => "claim-reply",
                _ => "claim-prompt",
            },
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
            Refusal::NotAClaim(why) => {
                write!(f, "the public values are not a claim and a digest: {why}")
            }
            Refusal::Claim(d) => write!(f, "the proof is about another claim: {d}"),
            Refusal::Request {
                request,
                difference,
            } => write!(
                f,
                "the proof is about another claim: in request {request}, {difference}"
            ),
        }
    }
}

impl fmt::Display for Difference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Difference::Mode { found, expected } => write!(
                f,
                "mode {}, expected {}",
                mode_name(*found),
                mode_name(*expected)
            ),
            Difference::Commitment => write!(f, "another model commitment"),
            Difference::Semantics => write!(f, "another semantics identifier"),
            Difference::PromptLength { found, expected } => {
                write!(f, "a prompt of {found} tokens, expected {expected}")
            }
            Difference::PromptToken {
                at,
                found,
                expected,
            } => {
                write!(f, "prompt token {at} is {found}, expected {expected}")
            }
            Difference::ReplyLength { found, expected } => {
                write!(f, "a reply of {found} tokens, expected {expected}")
            }
            Difference::ReplyToken {
                at,
                found,
                expected,
            } => {
                write!(f, "reply token {at} is {found}, expected {expected}")
            }
            Difference::Requests { found, expected } => {
                write!(f, "a batch of {found} requests, expected {expected}")
            }
        }
    }
}

/// What [`open`] found in a proof it accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Opened {
    /// The bytes the guest committed.
    pub public_values: Vec<u8>,
}

/// What [`verify`] found in a proof it accepts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verified {
    pub public_values: Vec<u8>,
    /// SHA-256 of the logits the guest computed. A test aid, reported and not required.
    pub logits_digest: [u8; DIGEST_BYTES],
}

/// What [`verify_batch`] found: the public values, and for each request of the batch, in order,
/// the digest of its logits that follows the claim. The digests are the guest's test aid;
/// nothing is required of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedBatch {
    pub public_values: Vec<u8>,
    pub logits_digests: Vec<[u8; DIGEST_BYTES]>,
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

/// The first thing in which the two claims differ.
pub fn difference(found: &Claim, expected: &Claim) -> Option<Difference> {
    if found.mode != expected.mode {
        return Some(Difference::Mode {
            found: found.mode,
            expected: expected.mode,
        });
    }
    if found.commitment != expected.commitment {
        return Some(Difference::Commitment);
    }
    if found.semantics != expected.semantics {
        return Some(Difference::Semantics);
    }
    let token = |a: &[u32], b: &[u32]| {
        a.iter()
            .zip(b)
            .enumerate()
            .find(|(_, (x, y))| x != y)
            .map(|(at, (x, y))| (at, *x, *y))
    };
    if found.prompt.len() != expected.prompt.len() {
        return Some(Difference::PromptLength {
            found: found.prompt.len(),
            expected: expected.prompt.len(),
        });
    }
    if let Some((at, found, expected)) = token(&found.prompt, &expected.prompt) {
        return Some(Difference::PromptToken {
            at,
            found,
            expected,
        });
    }
    if found.reply.len() != expected.reply.len() {
        return Some(Difference::ReplyLength {
            found: found.reply.len(),
            expected: expected.reply.len(),
        });
    }
    if let Some((at, found, expected)) = token(&found.reply, &expected.reply) {
        return Some(Difference::ReplyToken {
            at,
            found,
            expected,
        });
    }
    None
}

/// Step two for a batch (milestone M12): are these public values exactly the expected batch,
/// the same requests in the same order, followed by one digest of 32 bytes for each request?
/// Returns the digests. One request is a batch of one.
///
/// The comparison that counts is the one of the bytes: the public values without the digests
/// must be the encoding of the expected batch. The differences named before it only say where
/// two batches part: the mode, the commitment, the semantics identifier, the number of requests,
/// then request after request its prompt and its reply. So a batch with two requests exchanged,
/// one repeated, one left out or one token changed is refused, each for its reason.
pub fn compare_batch(
    public_values: &[u8],
    expected: &Batch,
) -> Result<Vec<[u8; DIGEST_BYTES]>, Refusal> {
    let (found, digests) = split_batch_public_values(public_values)
        .map_err(|e| Refusal::NotAClaim(format!("{e:?}")))?;
    let single = expected.requests.len() == 1 && found.requests.len() == 1;
    // What a batch states once: compared without the requests, which are looked at below.
    let head = |b: &Batch| Claim {
        prompt: Vec::new(),
        reply: Vec::new(),
        ..b.claim(0)
    };
    if let Some(d) = difference(&head(&found), &head(expected)) {
        return Err(Refusal::Claim(d));
    }
    if found.requests.len() != expected.requests.len() {
        return Err(Refusal::Claim(Difference::Requests {
            found: found.requests.len(),
            expected: expected.requests.len(),
        }));
    }
    for request in 0..expected.requests.len() {
        if let Some(difference) = difference(&found.claim(request), &expected.claim(request)) {
            return Err(if single {
                Refusal::Claim(difference)
            } else {
                Refusal::Request {
                    request,
                    difference,
                }
            });
        }
    }
    // The decoded batches are equal. The comparison that counts is the one of the bytes.
    let claim_len = public_values.len() - DIGEST_BYTES * digests.len();
    if public_values[..claim_len] != expected.encode()[..] {
        return Err(Refusal::NotAClaim("not the bytes of the claim".to_string()));
    }
    Ok(digests)
}

/// Step two for one request: [`compare_batch`] with the batch of that request. Returns the digest
/// of the logits that follows the claim.
pub fn compare(public_values: &[u8], expected: &Claim) -> Result<[u8; DIGEST_BYTES], Refusal> {
    compare_batch(public_values, &Batch::of(expected)).map(|digests| digests[0])
}

/// Both steps for one request.
pub fn verify(bytes: &[u8], program: &Program, expected: &Claim) -> Result<Verified, Refusal> {
    let Opened { public_values } = open(bytes, program)?;
    let logits_digest = compare(&public_values, expected)?;
    Ok(Verified {
        public_values,
        logits_digest,
    })
}

/// Both steps for a batch of requests.
pub fn verify_batch(
    bytes: &[u8],
    program: &Program,
    expected: &Batch,
) -> Result<VerifiedBatch, Refusal> {
    let Opened { public_values } = open(bytes, program)?;
    let logits_digests = compare_batch(&public_values, expected)?;
    Ok(VerifiedBatch {
        public_values,
        logits_digests,
    })
}

/// Bytes as lower-case hexadecimal.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
