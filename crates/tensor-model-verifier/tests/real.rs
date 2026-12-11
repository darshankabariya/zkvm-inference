//! The verifier on the real proof of milestone M27: SP1's compressed proof of build B's guest verifying the
//! tensor proof of the full request of 512 + 512 tokens on GPT-2 124M (`research/runs/M27-h200.md`).
//!
//! Since milestone M28 the recorded program is another one (one guest for every model, which reads the model's
//! description and commits its SHA-256 where M27's committed GPT-2 124M's nine sizes): this checkout's verifier
//! refuses M27's proof as a proof about another program, which says that the code changed and nothing about the
//! proof. M27's program, written again here from M27's record, still opens it: SP1's verifier accepts it for that
//! program's key, and its public values are the claim, `C` and the nine sizes. The command that accepts it whole
//! is the one of the commit that recorded M27's program, which `scripts/verify-release-b.sh` builds there.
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
use tensor_model_verifier::program::{bytes32, Program};
use tensor_model_verifier::request::{parse_digest, parse_request};
use tensor_model_verifier::{hex, open, Claim, Refusal};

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

/// The eight words of a key's hash from SP1's way of printing it (`bytes32`): 31 bits each, from the top.
fn words(printed: &str) -> [u32; 8] {
    let b = parse_digest(printed.strip_prefix("0x").unwrap()).unwrap();
    let bit = |k: usize| u32::from(b[k / 8] >> (7 - k % 8) & 1);
    std::array::from_fn(|w| (0..31).fold(0, |acc, j| acc << 1 | bit(8 + 31 * w + j)))
}

/// M27's program, from the line `RESULT model_program` of M27's record.
fn m27s_program() -> Program {
    let printed = recorded("model_program", "vkey");
    let key = words(&printed);
    assert_eq!(bytes32(&key), printed, "the words give the key back");
    let hash: Vec<String> = key.iter().map(|w| format!("{w:08x}")).collect();
    Program::parse(&format!(
        "sp1 6.10.0\ncircuit v6.1.0\nelf_bytes {}\nelf_sha256 {}\nvkey_hash {}\nvkey_bytes32 {printed}\n",
        recorded("model_program", "bytes"),
        recorded("model_program", "sha256"),
        hash.join(" ")
    ))
    .unwrap()
}

/// GPT-2 124M's nine sizes as M27's guest committed them.
const SIZES: [u64; 9] = [12, 768, 12, 6, 3072, 50257, 1024, 22528, 14];

#[test]
fn m27s_key_is_read_back_from_its_record() {
    let m27 = m27s_program();
    assert_ne!(m27.vkey, Program::recorded().vkey, "M28 recorded another program");
    assert_eq!(m27.elf_sha256, "aecc1086a667e3088b4ff5167c41d982f763d36e299352426662c3e70c391371");
}

#[test]
#[ignore = "needs M27's proof, which is not tracked: TENSOR_MODEL_PROOF, or out/m27/run-h200/files/results/full.sp1"]
fn m27s_proof_is_another_programs_here_and_opens_for_m27s_program() {
    let bytes = proof();
    let m27 = m27s_program();

    // This checkout's program is M28's: M27's proof is about another one.
    assert_eq!(
        open(&bytes, &Program::recorded()).unwrap_err(),
        Refusal::Program { found: m27.vkey }
    );

    // M27's program opens it, and its public values are the claim, C and the nine sizes.
    let opened = open(&bytes, &m27).unwrap();
    let mut values = expected().encode();
    values.extend_from_slice(&parse_digest(&recorded("card_claim", "C")).unwrap());
    for x in SIZES {
        values.extend_from_slice(&x.to_le_bytes());
    }
    assert_eq!(opened.public_values, values);

    // Another program: the proof names M27's key, and a verifier of another one refuses it.
    let mut another = m27.clone();
    another.vkey[0] ^= 1;
    assert_eq!(open(&bytes, &another).unwrap_err().word(), "program");

    // The public values in the file with n_layer 11: the proof commits to other values. The file ends with the
    // public values after their length, the version after its length, and one byte for no TEE signature.
    let end = bytes.len() - 1 - "v6.1.0".len() - 8;
    let n_layer = end - values.len() + expected().encode().len() + 32;
    assert_eq!(bytes[n_layer], 12);
    let mut changed = bytes.clone();
    changed[n_layer] = 11;
    assert_eq!(open(&changed, &m27).unwrap_err(), Refusal::PublicValues);

    // The file cut short, and one bit of its middle byte changed: refused as no proof file, or by SP1's
    // verifier where the changed byte is a number inside the proof.
    assert_eq!(open(&bytes[..bytes.len() - 1], &m27).unwrap_err().word(), "file");
    assert_eq!(open(&bytes[..bytes.len() / 2], &m27).unwrap_err().word(), "file");
    let mut flipped = bytes.clone();
    flipped[bytes.len() / 2] ^= 1;
    let word = open(&flipped, &m27).unwrap_err().word();
    assert!(["proof", "file"].contains(&word), "{word}");
    let _ = hex(&Sha256::digest(&bytes));
}
