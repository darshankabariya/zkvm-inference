//! The guest of M14 at small sizes: every mode equals the native computation, and a changed input
//! ends with exit code 1 (the reason is not compared: the spike's runs keep no message of the guest).
//! `cargo test --release` in spike/m14; a few seconds once built.

use m14_host::*;

#[tokio::test]
async fn every_mode_equals_the_native_computation() {
    let client = client().await;
    for hash in [Hash::Sha256, Hash::Poseidon2] {
        let cost = measure_merkle(&client, hash, 4, 3).await.unwrap();
        assert!(cost.gas_n > cost.gas_0);
    }
    for field in FieldName::ALL {
        for degree in [2, 3] {
            for hash in [Hash::Sha256, Hash::Poseidon2] {
                measure_sumcheck(&client, field, degree, hash, 5).await.unwrap();
            }
        }
        for step in Step::ALL {
            measure_inner(&client, field, step, 4).await.unwrap();
        }
    }
    for step in Proof::ALL {
        measure_proof(&client, step, 1000).await.unwrap();
    }
}

#[tokio::test]
async fn a_changed_path_or_round_ends_with_exit_code_1() {
    let client = client().await;
    for hash in [Hash::Sha256, Hash::Poseidon2] {
        let mut paths = merkle_paths(hash, 4, 2, 7);
        // A byte of the second path's last sibling: its root no longer follows.
        let last = paths.len() - 1;
        paths[last] ^= 1;
        let run = execute(&client, merkle_stdin(hash, 4, &paths)).await;
        assert_eq!(run.exit_code(), 1, "{hash:?}");
    }
    for field in FieldName::ALL {
        for hash in [Hash::Sha256, Hash::Poseidon2] {
            let (mut buf, _) = sumcheck_input(field, 2, hash, 3);
            // The lowest byte of the first round's g(0), which follows the first claim (8 bytes in
            // the field 2^61 - 1, 16 in the two extensions): g(0) + g(1) is no longer the claim.
            let first_round = if field == FieldName::M61 { 8 } else { 16 };
            buf[first_round] ^= 1;
            let run = execute(&client, sumcheck_stdin(field, 2, hash, &buf)).await;
            assert_eq!(run.exit_code(), 1, "{field:?} {hash:?}");
        }
    }
}

#[test]
fn the_plan_has_the_44_measurements_of_the_exit_test() {
    // 4 Merkle, 12 sumcheck, 18 inner-product and 10 proof measurements.
    assert_eq!(plan().len(), 4 + 12 + 18 + 10);
}

#[test]
fn the_program_holds_no_path_of_this_machine() {
    let elf: &[u8] = &GUEST_ELF;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .unwrap()
        .canonicalize()
        .unwrap();
    let needle = root.to_str().unwrap().as_bytes();
    assert!(
        !elf.windows(needle.len()).any(|w| w == needle),
        "the guest holds the path of the repository"
    );
    if let Some(home) = std::env::var_os("HOME") {
        let needle = home.to_str().unwrap().as_bytes();
        assert!(
            !elf.windows(needle.len()).any(|w| w == needle),
            "the guest holds the home directory"
        );
    }
}
