//! Host-side checks of the M0 spike at small sizes: what each guest commits must equal the value
//! computed natively. The full-size runs (100 MB, one million products) are in
//! `scripts/m0-exit-test.sh` and make the same checks.

use m0_host::*;

/// An input whose length is a multiple of neither 8 (SP1's word) nor 64 (the SHA-256 block).
const SMALL_INPUT: usize = (1 << 20) + 13;

#[tokio::test(flavor = "multi_thread")]
async fn io_guest_matches_native_in_every_mode() {
    let data = test_bytes(SMALL_INPUT, 7);
    let client = client().await;
    for (name, mode) in IO_MODES {
        let out = run_io(&client, mode, &data, true).await;
        let checks = check_io(mode, &data, &out).unwrap_or_else(|e| panic!("mode {name}: {e}"));
        assert_eq!(checks.len(), mode.count_ones() as usize, "mode {name}");
        assert!(out.run.cycles() > 0, "mode {name}: no cycle count");
        assert!(out.run.gas().unwrap() > 0, "mode {name}: no gas");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn hashing_uses_the_sha256_precompiles() {
    let data = test_bytes(SMALL_INPUT, 8);
    let client = client().await;
    let hashed = run_io(&client, MODE_HASH, &data, true).await;
    let read_only = run_io(&client, MODE_READ, &data, true).await;
    // Every SP1 program hashes its public values once at exit; here they fit one block.
    assert_eq!(read_only.run.syscall("SHA_COMPRESS"), 1);
    assert_eq!(read_only.run.syscall("SHA_EXTEND"), 1);
    // On top of that, one compression per 64-byte block of the padded message.
    let blocks = (SMALL_INPUT as u64 + 9).div_ceil(64);
    assert_eq!(hashed.run.syscall("SHA_COMPRESS"), blocks + 1);
    assert_eq!(hashed.run.syscall("SHA_EXTEND"), blocks + 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn reading_costs_the_same_cycles_at_any_size() {
    // The buffer arrives through one syscall, so the cycle count does not depend on its length.
    let client = client().await;
    let small = run_io(&client, MODE_READ, &test_bytes(64, 9), true).await;
    let large = run_io(&client, MODE_READ, &test_bytes(SMALL_INPUT, 9), true).await;
    assert_eq!(small.run.cycles(), large.run.cycles());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_changed_input_byte_changes_the_committed_values() {
    let mut data = test_bytes(SMALL_INPUT, 10);
    let client = client().await;
    let before = run_io(&client, MODE_BOTH, &data, true).await;
    data[SMALL_INPUT / 2] ^= 1;
    let after = run_io(&client, MODE_BOTH, &data, true).await;
    check_io(MODE_BOTH, &data, &after).unwrap();
    assert_ne!(before.digest, after.digest);
    assert_ne!(before.sum, after.sum);
}

#[tokio::test(flavor = "multi_thread")]
async fn hint_guest_accepts_an_honest_hint_and_rejects_a_wrong_one() {
    let (a, b) = (1_000_000_007u64, 12_345u64);
    let client = client().await;

    let mut good = run_hint(&client, a, b, (a / b, a % b)).await;
    assert_eq!(good.report.exit_code, 0);
    assert_eq!(
        good.public_values.read::<(u64, u64, u64, u64)>(),
        (a, b, a / b, a % b)
    );

    for wrong in [
        (a / b + 1, a % b),
        (a / b, a % b + 1),
        (a / b - 1, a % b + b),
        (0, a),
    ] {
        let bad = run_hint(&client, a, b, wrong).await;
        assert_ne!(bad.report.exit_code, 0, "wrong hint {wrong:?} was accepted");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn field_loops_match_native() {
    let n = 10_000;
    let inputs = FieldInputs::generate(n, 11);
    let client = client().await;
    for (selector, name, _) in FIELD_LOOPS {
        let cost = measure_field(&client, selector, n, &inputs).await.unwrap();
        assert_eq!(cost.result, inputs.expected(selector, n), "{name}");
        let per_mac = cost.cycles_per_mac();
        assert!(
            per_mac > 4.0 && per_mac < 100.0,
            "{name}: {per_mac} cycles per product"
        );
    }
    // A length that is not a multiple of the lazy loop's block of 32.
    for selector in [0, 1, 6] {
        let (_, result) = run_field(&client, selector, 9_999, &inputs).await;
        assert_eq!(result, inputs.expected(selector, 9_999));
    }
}
