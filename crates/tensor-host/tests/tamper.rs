//! The tamper cases of milestone M15 (`tensor_host::tamper::cases`; docs/07-stage4-build-b.md, section 8,
//! table "Tamper cases") on a small synthetic proof made with SP1's permutation computed natively (two
//! positions; `tensor_prove::synthetic`): all 21 cases of the 14 rows are made, and each is refused
//! natively and by the guest in SP1's executor, with exit code 1, no public values, and the case's message
//! and file word for word. The cases on the real data are the exit test's (scripts/m15-exit-test.sh).
//!
//! A refused case shows that this change was refused, and nothing about changes that were not tried.
//! Run with `--release`.
use tensor_host::{client, digest_bytes, execute, panic_message, tamper, verify_stdin, words, Native};
use tensor_prove::prover::{prove, Params, WeightsCommitment};
use tensor_prove::synthetic::{input, weights};
use tensor_prove::witness::Witness;
use tensor_verify::verifier::{verify, Stage};

/// The cases of each row of the note's table, rows 1 to 14.
const CASES_OF_ROW: [usize; 14] = [1, 3, 1, 1, 1, 1, 1, 2, 1, 1, 1, 2, 2, 3];

#[tokio::test(flavor = "multi_thread")]
async fn every_tamper_case_is_refused_for_its_reason_natively_and_in_the_guest() {
    let w = weights(1);
    let wc = WeightsCommitment::new::<Native>(&w);
    let inp = input(2, 1);
    let mut wit = Witness::new(&inp, &w);
    wit.derive();
    assert!(wit.missing.is_empty());
    let proof = prove::<Native>(&wc.root(), &wc, &w, &wit, &wit, &Params::default());
    let cases = tamper::cases(&w, &wc, &inp, &wit, &proof);

    let rows: Vec<usize> = (1..=14).map(|row| cases.iter().filter(|c| c.row == row.to_string()).count()).collect();
    assert_eq!(rows, CASES_OF_ROW, "the cases of rows 1 to 14");
    assert_eq!(cases.len(), CASES_OF_ROW.iter().sum::<usize>());

    let client = client().await;
    for (k, case) in cases.iter().enumerate() {
        let what = format!("case {} (row {}): {}", k + 1, case.row, case.change);
        assert!(!case.proof.is_empty(), "{what}: not made on the synthetic data");
        let (w, tail) = words(&case.proof);
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let native = panic_message(|| {
            verify::<Native>(&case.r, &w, tail, Stage::Full);
        });
        std::panic::set_hook(hook);
        assert_eq!(native.as_deref(), Some(case.expect), "{what}: natively");
        let run = execute(&client, verify_stdin(7, &digest_bytes(&case.r), &case.proof)).await;
        let p = run.panic().unwrap_or_else(|| panic!("{what}: the guest did not panic"));
        assert_eq!((run.exit_code(), run.committed().len()), (1, 0), "{what}: in the guest");
        assert_eq!((p.file.as_str(), p.message.as_str()), (case.file, case.expect), "{what}: in the guest");
    }
}
