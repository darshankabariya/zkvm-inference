//! The digest of the hints since milestone M7 (SPEC-0002, section 6; `plan/DECISIONS.md`, D-011):
//! `intgpt2_check::digest` over SP1's Poseidon2 permutation.
//!
//! - The native digest (`intgpt2_sp1::digest`), which packs six 32-bit values into a block at once, is
//!   the digest written a second time from the text of `SPEC-0002`, section 6, byte by byte, with the
//!   permutation applied natively: the construction of `Poseidon2ByteHash::hash` of `sp1-lib` 6.10.0
//!   (`src/poseidon2.rs`, lines 81 to 109), read there. SP1's own function calls the precompile and runs
//!   only in the zkVM.
//! - `tests/vectors/digests.txt` is what the native digest gives (`intgpt2-sp1 digests`).
//! - The guest computes every digest of that file with SP1's precompile in SP1's executor, and
//!   writes it on its standard error: the native digest is held to the precompile.

use std::path::{Path, PathBuf};

use intgpt2_claim::{Claim, MODE_CHECKED};
use intgpt2_host::{commitment, hex, sha256_i32};
use intgpt2_model::SEMANTICS_ID;
use intgpt2_sp1::digest::{
    guest_hints_digest, pattern, shared, synthetic_requests, vector_file, Poseidon2,
};
use intgpt2_sp1::{client, execute_raw_checked};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn fixtures() -> PathBuf {
    root().join("tests/fixtures")
}

/// The digest of `SPEC-0002`, section 6, written a second time from that text and byte by byte: the message
/// is the number of bytes as a little-endian `u64` filled up to 24 bytes, then the bytes, filled up with zeros
/// to a whole number of blocks of 24; each block is eight elements of three bytes, the first the lowest, which
/// overwrite elements 0 to 7 of the state before the permutation. That is the construction of
/// `Poseidon2ByteHash::hash` in `sp1-lib` 6.10.0 (`src/poseidon2.rs`), read there; SP1's own function calls the
/// precompile and runs only in the zkVM, so it is not called here.
fn byte_hash(perm: &Poseidon2, input: &[u8]) -> [u32; 8] {
    let mut message = (input.len() as u64).to_le_bytes().to_vec();
    message.resize(24, 0);
    message.extend_from_slice(input);
    message.resize(message.len().div_ceil(24) * 24, 0);
    let mut state = [0u32; 16];
    for block in message.chunks_exact(24) {
        for (i, three) in block.chunks_exact(3).enumerate() {
            state[i] = u32::from_le_bytes([three[0], three[1], three[2], 0]);
        }
        state = perm.permute(state);
    }
    core::array::from_fn(|i| state[i])
}

fn le(values: &[i32]) -> Vec<u8> {
    values.iter().flat_map(|v| v.to_le_bytes()).collect()
}

fn words(digest: &[u8; 32]) -> [u32; 8] {
    core::array::from_fn(|i| u32::from_le_bytes(digest[4 * i..4 * i + 4].try_into().unwrap()))
}

#[test]
fn the_native_digest_is_the_byte_hash_of_sp1_lib() {
    let perm = shared();
    use intgpt2_check::ValuesDigest;
    let mut lists: Vec<Vec<i32>> = (0..=60).map(pattern).collect();
    lists.push(vec![-1; 6]);
    lists.push(vec![i32::MIN; 7]);
    let (data, requests) = synthetic_requests(&fixtures(), "synth-a").unwrap();
    let (_, prompt, reply) = &requests[0];
    lists.push(
        intgpt2_host::witness(&data, prompt, reply, &mut intgpt2_model::Direct)
            .unwrap()
            .hints,
    );
    for values in &lists {
        assert_eq!(
            words(&perm.digest(values)),
            byte_hash(perm, &le(values)),
            "{} values",
            values.len()
        );
    }
}

#[test]
fn a_changed_bit_changes_the_digest() {
    use intgpt2_check::ValuesDigest;
    let perm = shared();
    let values = pattern(13);
    let honest = perm.digest(&values);
    for index in 0..values.len() {
        for bit in [0, 7, 8, 23, 24, 31] {
            let mut changed = values.clone();
            changed[index] ^= 1 << bit;
            assert_ne!(perm.digest(&changed), honest, "value {index} bit {bit}");
        }
    }
    // A value more or less, even a zero, changes it: the number of bytes is hashed first.
    let mut longer = values.clone();
    longer.push(0);
    assert_ne!(perm.digest(&longer), honest);
    assert_ne!(perm.digest(&values[..12]), honest);
}

#[test]
fn the_tracked_vectors_are_what_the_native_digest_gives() {
    let tracked = std::fs::read_to_string(root().join("tests/vectors/digests.txt")).unwrap();
    assert_eq!(vector_file(&fixtures()).unwrap(), tracked);
}

/// The values of a line of `tests/vectors/digests.txt`, and the claim a guest is given with them:
/// the request's own for the hints of a request, else the first request of synth-a.
fn values_of(name: &str) -> (Vec<u8>, Claim, Vec<i32>) {
    let (model, ident) = name.split_once('/').unwrap_or(("synth-a", ""));
    let (data, requests) = synthetic_requests(&fixtures(), model).unwrap();
    let (_, prompt, reply) = if ident.is_empty() {
        requests[0].clone()
    } else {
        requests
            .iter()
            .find(|(id, _, _)| id == ident)
            .unwrap()
            .clone()
    };
    let claim = Claim {
        mode: MODE_CHECKED,
        commitment: commitment(&data),
        // The identifier of the model's specification: since milestone M10 the file also holds the
        // hints of the requests of the synthetic models of the integer Gemma 3, which its guest runs.
        semantics: intgpt2_host::Arch::of_file(&data)
            .map_or(SEMANTICS_ID, |arch| arch.semantics_id())
            .as_bytes()
            .to_vec(),
        prompt,
        reply,
    };
    let values = if ident.is_empty() {
        intgpt2_sp1::digest::padding_vectors()
            .into_iter()
            .find(|(n, _)| n == name)
            .unwrap()
            .1
    } else {
        intgpt2_host::witness(
            &data,
            &claim.prompt,
            &claim.reply,
            &mut intgpt2_model::Direct,
        )
        .unwrap()
        .hints
    };
    (data, claim, values)
}

#[tokio::test(flavor = "multi_thread")]
async fn the_guest_computes_every_recorded_digest_with_the_precompile() {
    let client = client().await;
    let tracked = std::fs::read_to_string(root().join("tests/vectors/digests.txt")).unwrap();
    let mut seen = 0;
    for line in tracked.lines().filter(|l| l.starts_with("digest ")) {
        let w: Vec<&str> = line.split(' ').collect();
        let (data, claim, values) = values_of(w[1]);
        assert_eq!(values.len().to_string(), w[3], "{line}");
        assert_eq!(hex(&sha256_i32(&values)), w[5], "{line}");
        let run = execute_raw_checked(
            &client,
            &claim.encode(),
            &data,
            intgpt2_check::hints_to_bytes(&values),
            true,
        )
        .await;
        let guest = guest_hints_digest(&run.stderr)
            .unwrap_or_else(|| panic!("{line}: no digest on the guest's standard error"));
        assert_eq!(hex(&guest), w[7], "{line}");
        // The hints of a request are accepted; a list of values of another length is not, and the
        // guest stops after it has hashed them, when it counts them.
        if w[1].contains('/') {
            assert_eq!(run.exit_code(), Some(0), "{line}");
        } else {
            assert_eq!(run.exit_code(), Some(1), "{line}");
            assert!(run.committed().is_empty(), "{line}");
        }
        seen += 1;
    }
    // 31 lines until milestone M10, and the 12 requests of the synthetic models of the integer Gemma 3.
    assert_eq!(seen, 43);
}

#[test]
fn the_digests_command_prints_the_tracked_file() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_intgpt2-sp1"))
        .args(["digests", "--fixtures"])
        .arg(Path::new(&fixtures()))
        .output()
        .unwrap();
    assert!(out.status.success());
    let tracked = std::fs::read_to_string(root().join("tests/vectors/digests.txt")).unwrap();
    assert_eq!(String::from_utf8(out.stdout).unwrap(), tracked);
}
