//! The verifier on the real proof of milestone M27: SP1's compressed proof of build B's guest verifying the
//! tensor proof of the full request of 512 + 512 tokens on GPT-2 124M (`research/runs/M27-h200.md`).
//!
//! The proof is not tracked, so a plain `cargo test` skips this test, and says so. Run it with
//! `cargo test --release -- --ignored` where the proof is: `TENSOR_MODEL_PROOF` names the file, by default
//! `out/m27/run-h200/files/results/full.sp1` of the repository (1,276,835 bytes, SHA-256 `09a36778…a394`; on the
//! release page, `gpt2-124m-512x512-build-b.proof`). The request is the tracked one, `R` and `C` the record's.
//!
//! A refusal here shows that this change was refused. It shows nothing about changes that were not tried, and it
//! is no security claim.

use std::path::PathBuf;

use sha2::{Digest, Sha256};
use tensor_model_verifier::program::Program;
use tensor_model_verifier::request::{parse_digest, parse_request};
use tensor_model_verifier::{hex, open, verify, Claim, Difference, Refusal, AFTER_CLAIM};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

/// The value of `name=` in the line of M27's record that starts with `RESULT what `.
fn recorded(what: &str, name: &str) -> String {
    let text = std::fs::read_to_string(root().join("research/runs/M27-h200.md")).unwrap();
    let start = format!("RESULT {what} ");
    let line = text.lines().find(|l| l.starts_with(&start)).unwrap();
    line.split(' ')
        .find_map(|field| field.strip_prefix(&format!("{name}=")))
        .unwrap()
        .to_string()
}

fn proof() -> Vec<u8> {
    let path = std::env::var_os("TENSOR_MODEL_PROOF")
        .map(PathBuf::from)
        .unwrap_or_else(|| root().join("out/m27/run-h200/files/results/full.sp1"));
    let bytes = std::fs::read(&path)
        .unwrap_or_else(|e| panic!("{}: {e} (TENSOR_MODEL_PROOF names the proof)", path.display()));
    assert_eq!(
        hex(&Sha256::digest(&bytes)),
        recorded("card_sp1_prove", "proof_sha256"),
        "the proof of M27's record"
    );
    bytes
}

fn expected() -> Claim {
    let text = std::fs::read_to_string(root().join("tests/requests/gpt2-512x512.txt")).unwrap();
    let r = parse_digest(&recorded("card_claim", "R")).unwrap();
    Claim::expected(r, &parse_request(&text).unwrap())
}

#[test]
#[ignore = "needs M27's proof, which is not tracked: TENSOR_MODEL_PROOF, or out/m27/run-h200/files/results/full.sp1"]
fn m27s_proof_is_verified_and_each_changed_copy_refused_for_its_reason() {
    let bytes = proof();
    let program = Program::recorded();
    let expected = expected();

    let compared = verify(&bytes, &program, &expected).unwrap();
    assert_eq!(hex(&compared.c), recorded("card_claim", "C"));
    assert_eq!(compared.claim_bytes.to_string(), recorded("card_claim", "claim_bytes"));

    // Another R, another prompt token, another reply token, another identifier: another claim.
    let mut other = expected.clone();
    other.r[0] ^= 1;
    assert_eq!(
        verify(&bytes, &program, &other).unwrap_err(),
        Refusal::Claim(Difference::Root)
    );
    let mut other = expected.clone();
    other.requests[0].0[0] += 1;
    assert_eq!(verify(&bytes, &program, &other).unwrap_err().word(), "claim-prompt");
    let mut other = expected.clone();
    other.requests[0].1[511] += 1;
    assert_eq!(verify(&bytes, &program, &other).unwrap_err().word(), "claim-reply");
    let mut other = expected.clone();
    other.semantics = b"intgpt2-v2".to_vec();
    assert_eq!(verify(&bytes, &program, &other).unwrap_err().word(), "claim-semantics");

    // Another program: the proof names the recorded key, and a verifier of another one refuses it.
    let mut another = program.clone();
    another.vkey[0] ^= 1;
    assert_eq!(open(&bytes, &another).unwrap_err().word(), "program");

    // The public values in the file with n_layer 11: the proof commits to other values. The file ends with the
    // public values after their length, the version after its length, and one byte for no TEE signature.
    let values = expected.encode().len() + AFTER_CLAIM;
    let end = bytes.len() - 1 - "v6.1.0".len() - 8;
    let n_layer = end - values + expected.encode().len() + 32;
    assert_eq!(bytes[n_layer], 12);
    let mut changed = bytes.clone();
    changed[n_layer] = 11;
    assert_eq!(open(&changed, &program).unwrap_err(), Refusal::PublicValues);

    // The file cut short, and one bit of its middle byte changed: refused as no proof file, or by SP1's
    // verifier where the changed byte is a number inside the proof.
    assert_eq!(open(&bytes[..bytes.len() - 1], &program).unwrap_err().word(), "file");
    assert_eq!(open(&bytes[..bytes.len() / 2], &program).unwrap_err().word(), "file");
    let mut flipped = bytes.clone();
    flipped[bytes.len() / 2] ^= 1;
    let word = open(&flipped, &program).unwrap_err().word();
    assert!(["proof", "file"].contains(&word), "{word}");
}
