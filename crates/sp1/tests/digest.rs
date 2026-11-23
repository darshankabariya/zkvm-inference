//! The digest of the hints since milestone M7 (SPEC-0002, section 6; `plan/DECISIONS.md`, D-011):
//! `intgpt2_check::digest` over SP1's Poseidon2 permutation.
//!
//! - The native digest (`intgpt2_sp1::digest`) is the byte hash of `sp1-lib` 6.10.0
//!   (`Poseidon2ByteHash::hash`, `src/poseidon2.rs`, lines 81 to 109) applied to the values as
//!   little-endian bytes, written out again here line for line with the permutation applied
//!   natively. SP1's own function calls the precompile and runs only in the zkVM.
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

/// `sp1-lib` 6.10.0, `src/poseidon2.rs`, `Poseidon2ByteHash::hash`, with the permutation natively.
fn byte_hash(perm: &Poseidon2, input: &[u8]) -> [u32; 8] {
    const BYTE_BLOCK_SIZE: usize = 24;
    let mut state = [0u32; 16];
    let mut absorb_byte_block = |block: &[u8; BYTE_BLOCK_SIZE]| {
        let mut field_block = [0u32; 8];
        for (i, element) in field_block.iter_mut().enumerate() {
            let start_idx = 3 * i;
            *element += block[start_idx] as u32;
            *element += (block[start_idx + 1] as u32) << 8;
            *element += (block[start_idx + 2] as u32) << 16;
        }
        state[0..8].copy_from_slice(&field_block);
        state = perm.permute(state);
    };
    // `input.len().to_le_bytes()`: a usize, eight bytes on SP1's 64-bit target and here.
    let len_bytes = (input.len() as u64).to_le_bytes();
    let mut len_block = [0u8; BYTE_BLOCK_SIZE];
    len_block[..len_bytes.len()].copy_from_slice(&len_bytes);
    absorb_byte_block(&len_block);
    let (chunks, remainder) = input.as_chunks::<BYTE_BLOCK_SIZE>();
    for chunk in chunks {
        absorb_byte_block(chunk);
    }
    if !remainder.is_empty() {
        let mut last_block = [0u8; BYTE_BLOCK_SIZE];
        last_block[..remainder.len()].copy_from_slice(remainder);
        absorb_byte_block(&last_block);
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
        semantics: SEMANTICS_ID.as_bytes().to_vec(),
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
    assert_eq!(seen, 31);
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
