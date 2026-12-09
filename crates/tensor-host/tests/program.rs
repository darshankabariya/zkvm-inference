//! Build B's guest of a whole request as this crate builds it, against its record: the file
//! `programs/tensor-model-guest` and `crates/tensor-model-verifier/program.txt` (recorded on 9 Dec 2026). The
//! program this crate proves with must be the one whose proofs that verifier accepts.
//!
//! A change under `crates/tensor-model-guest`, `crates/tensor/model`, `crates/tensor/full` or
//! `crates/tensor/verify` changes the program, even a moved line (a panic's message carries its file and line).
//! This test then fails until both are written again from `tensor model-program`, which prints the size, the
//! SHA-256 and the hash of the verifying key; the hash's eight words are SP1's (`bytes32` in
//! `crates/tensor-model-verifier/src/program.rs` packs them). The verifier of `main` then refuses the proofs of the
//! program before, which still verify at the commit that recorded it.
//!
//! The record is read as text: this crate does not depend on the verifier's. Run with `--release`.

use std::collections::HashMap;
use std::path::PathBuf;

use tensor_host::{client, program_of, vkey_of, MODEL_ELF};

/// The crate lies two folders below the repository root.
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("crates/tensor-host has a repository root above it")
        .to_path_buf()
}

/// The lines of the record that are not comments: a name and a value each.
fn record() -> HashMap<String, String> {
    let path = root().join("crates/tensor-model-verifier/program.txt");
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let (name, value) = l.split_once(' ').expect("a name and a value");
            (name.to_string(), value.to_string())
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_model_guest_as_built_is_the_recorded_program() {
    let record = record();
    let (size, sha) = program_of(&MODEL_ELF);
    let elf: &[u8] = &MODEL_ELF;
    let tracked = std::fs::read(root().join("programs/tensor-model-guest")).unwrap();
    let again = "write programs/tensor-model-guest and crates/tensor-model-verifier/program.txt again from \
                 `tensor model-program` (this test's comment says how)";
    assert_eq!(size.to_string(), record["elf_bytes"], "the size: {again}");
    assert_eq!(sha, record["elf_sha256"], "the SHA-256: {again}");
    assert!(tracked == elf, "programs/tensor-model-guest is another file: {again}");
    let client = client().await;
    let vkey = vkey_of(&client, MODEL_ELF).await.unwrap();
    assert_eq!(vkey, record["vkey_bytes32"], "the verifying key: {again}");
    assert_eq!(record["sp1"], "6.10.0");
}
