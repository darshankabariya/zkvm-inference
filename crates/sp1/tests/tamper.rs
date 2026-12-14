//! Tamper tests (milestone M4) in the guest, on the small synthetic models of `tests/fixtures/`.
//!
//! From a request that the guest accepts in mode checked, one thing is changed at a time: a
//! weight, a prompt token, a reply token, a hint. The guest must stop, and it must stop for the
//! expected reason: exit code 1, no public values, and a panic whose message names the
//! requirement that failed, with the product, block, head and position for a failed check. A
//! guest that stops for another reason, or crashes, does not pass (`intgpt2_sp1::tamper`).
//! The same cases ran on GPT-2 124M in `scripts/m4-exit-test.sh`, at commit `cc8f146`
//! (removed from `main` on 14 Dec 2026).
//!
//! No security claim: a test that passes shows that the change it makes is refused. It shows
//! nothing about changes that were not tried. Nothing is proved; this is SP1's local executor.

use std::path::PathBuf;

use intgpt2_check::{hints_to_bytes, Failure};
use intgpt2_claim::{Claim, MODE_CHECKED, MODE_PLAIN};
use intgpt2_host::tamper::{sample, Base, Expect, Reason, SplitMix64, SWEEP_SEED, TWISTS};
use intgpt2_host::{commitment, parse_token_file};
use intgpt2_model::{Kind, Model, SEMANTICS_ID};
use intgpt2_sp1::digest;
use intgpt2_sp1::tamper::{case_line, describe, run_case, stop_faults};
use intgpt2_sp1::*;

const SYNTH: [&str; 3] = ["synth-a", "synth-b", "synth-c"];
// As in convert/intgpt2/synth.py.
const GREEDY_PROMPT: usize = 4;

fn read(rel: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn text(rel: &str) -> String {
    String::from_utf8(read(rel)).unwrap()
}

/// The weights file of a synthetic model and its first request in mode checked: the first four
/// tokens of its first sequence and the greedy reply of five tokens that the NumPy reference
/// recorded.
fn fixture(name: &str) -> (Vec<u8>, Claim) {
    let data = read(&format!("tests/fixtures/{name}.bin"));
    let sequences = parse_token_file(&text(&format!("tests/fixtures/{name}.tokens.txt"))).unwrap();
    let greedy = text(&format!("tests/fixtures/{name}.greedy.txt"));
    let words: Vec<&str> = greedy
        .lines()
        .find(|l| l.starts_with("greedy "))
        .unwrap()
        .split(' ')
        .collect();
    let (_, ids) = sequences.iter().find(|(id, _)| id == words[1]).unwrap();
    let claim = Claim {
        mode: MODE_CHECKED,
        commitment: commitment(&data),
        semantics: SEMANTICS_ID.as_bytes().to_vec(),
        prompt: ids[..GREEDY_PROMPT].to_vec(),
        reply: words[2..].iter().map(|w| w.parse().unwrap()).collect(),
    };
    (data, claim)
}

#[tokio::test(flavor = "multi_thread")]
async fn every_tamper_case_ends_as_expected_on_the_synthetic_models() {
    let client = client().await;
    for name in SYNTH {
        let (data, claim) = fixture(name);
        let base = Base::new(&data, &claim, digest::guest()).unwrap();
        let cases = base.cases().unwrap();
        assert_eq!(cases.len(), 29, "{name}");
        let (mut stopped, mut accepted) = (0, 0);
        for (i, case) in cases.iter().enumerate() {
            let outcome = run_case(&client, &base, case).await;
            assert!(outcome.pass, "{name}: {}", case_line(i + 1, case, &outcome));
            match case.expect {
                Expect::Stop(_) => stopped += 1,
                Expect::Accept => accepted += 1,
            }
        }
        // synth-a answers a changed prompt with another reply; the other two write one token
        // whatever they read, so for them that case is a true claim and is accepted.
        let want = if name == "synth-a" { (27, 2) } else { (26, 3) };
        assert_eq!((stopped, accepted), want, "{name}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_seeded_sample_of_changed_hints_stops_the_guest_at_the_check_of_its_place() {
    // The wider sweep runs natively (`crates/host/tests/tamper.rs`: every hinted value of a
    // request, in four ways). The native check and the guest share `crates/check`, but a native
    // run is not a run of the guest, so a sample goes through the guest here: 96 hinted values
    // per model, chosen by the generator from the seed below, each changed in one of the four
    // ways in turn. The place of a value, worked out from the order of the hints in SPEC-0002,
    // says which check must fail; the guest must name exactly that check.
    const PER_MODEL: usize = 96;
    let client = client().await;
    let mut runs = 0;
    for (m, name) in SYNTH.into_iter().enumerate() {
        let (data, claim) = fixture(name);
        let base = Base::new(&data, &claim, digest::guest()).unwrap();
        let mut rng = SplitMix64(SWEEP_SEED + m as u64);
        let indices = sample(base.hints.len(), PER_MODEL, &mut rng);
        assert_eq!(indices.len(), PER_MODEL);
        let mut kinds = std::collections::BTreeSet::new();
        for (n, index) in indices.into_iter().enumerate() {
            let twist = TWISTS[n % TWISTS.len()];
            let place = base.layout.place(index);
            let mut hints = base.hints.clone();
            hints[index] = twist.apply(hints[index], &mut rng);
            let run = execute_checked(&client, &base.claim, &data, &hints, true).await;
            let reason = Reason::Hints(place.failure());
            let faults = stop_faults(&run, &reason);
            assert!(
                faults.is_empty(),
                "{name}: hint {index} ({place}) {}: {faults:?}; {}",
                twist.name(),
                describe(&run)
            );
            kinds.insert(format!("{:?}", place.kind));
            runs += 1;
        }
        // The sample reaches every kind of product.
        assert_eq!(kinds.len(), 7, "{name}: {kinds:?}");
    }
    assert_eq!(runs, 3 * PER_MODEL);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_stop_for_another_reason_does_not_pass() {
    // The harness itself: a run that stops is not enough. It must stop for the reason asked for.
    let client = client().await;
    let (data, claim) = fixture("synth-a");
    let base = Base::new(&data, &claim, digest::guest()).unwrap();
    let place = base.layout.place(0);
    let mut hints = base.hints.clone();
    hints[0] += 1;
    let run = execute_checked(&client, &claim, &data, &hints, true).await;
    let right = Reason::Hints(place.failure());
    assert!(stop_faults(&run, &right).is_empty(), "{}", describe(&run));

    // The same run held against other reasons: another position, another product, another
    // block, the commitment, the length of the hints, the top-token rule.
    let Failure::Check {
        request: 0,
        kind,
        block,
        head,
        position,
    } = place.failure()
    else {
        unreachable!()
    };
    let others = [
        Reason::Hints(Failure::Check {
            request: 0,
            kind,
            block,
            head,
            position: position + 1,
        }),
        Reason::Hints(Failure::Check {
            request: 0,
            kind: Kind::Proj,
            block,
            head,
            position,
        }),
        Reason::Hints(Failure::Check {
            request: 0,
            kind,
            block: block + 1,
            head,
            position,
        }),
        Reason::Commitment,
        Reason::HintBytes,
        Reason::Hints(Failure::Length {
            expected: Some(hints.len()),
            found: hints.len(),
        }),
        Reason::Reply(0),
    ];
    for other in &others {
        assert!(!stop_faults(&run, other).is_empty(), "{other}");
    }

    // A run that is accepted is not a stop, whatever the reason asked for.
    let run = execute_checked(&client, &claim, &data, &base.hints, true).await;
    assert_eq!(run.exit_code(), Some(0));
    for reason in others.iter().chain([&right]) {
        let faults = stop_faults(&run, reason);
        assert!(faults.len() >= 3, "{reason}: {faults:?}");
    }

    // A guest that SP1 halts for reading past its input has not panicked for any of the
    // reasons: mode checked without hints.
    let run = execute(&client, &claim, &data, true).await;
    assert_eq!(run.exit_code(), Some(3));
    for reason in others.iter().chain([&right]) {
        assert!(!stop_faults(&run, reason).is_empty(), "{reason}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guest_without_its_hints_is_halted_by_sp1_with_exit_code_3() {
    // The one case in which this guest ends with SP1's exit code for a prover's bad input: the
    // claim says mode checked and the input stream has no third buffer. The halt is SP1's own
    // (`read_vec` on an empty stream: `crates/zkvm/lib/src/io.rs` at release 6.10.0), not a
    // check of this guest. Every check of the guest ends in a panic, exit code 1.
    let client = client().await;
    let (data, claim) = fixture("synth-a");
    let run = execute(&client, &claim, &data, true).await;
    assert_eq!(run.exit_code(), Some(3), "{}", describe(&run));
    assert!(run.committed().is_empty());
    assert!(run.panic().is_none(), "{}", run.stderr);
    assert!(
        run.stderr
            .contains("Halting with exit code 3 (invalid prover hint)"),
        "{}",
        run.stderr
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn without_gas_estimation_sp1_reports_no_exit_code() {
    // SP1 6.10.0 fills the exit code of its report in the executor that estimates gas. With gas
    // estimation off the report is the default one, whose exit code is 0, also for a guest that
    // panicked (`crates/prover/src/worker/prover/execute.rs`). This test holds that reading
    // against a run, so that a later SP1 that behaves otherwise is noticed, and shows what the
    // host still has without gas: the panic message and the empty public values.
    let client = client().await;
    let (data, claim) = fixture("synth-a");
    let base = Base::new(&data, &claim, digest::guest()).unwrap();
    let mut hints = base.hints.clone();
    hints[0] += 1;
    let reason = Reason::Hints(base.layout.place(0).failure());

    let run = execute_checked(&client, &claim, &data, &hints, false).await;
    assert_eq!(
        run.report.exit_code, 0,
        "SP1 reports an exit code without gas estimation: Run::exit_code can use it"
    );
    assert_eq!(run.exit_code(), None);
    assert_eq!(run.cycles(), 0);
    assert!(run.committed().is_empty());
    let panic = run.panic().expect("the panic message without gas");
    assert_eq!(Some(panic.message), reason.guest_message());
    // Without an exit code the run does not count as a stop for the tamper tests.
    assert!(!stop_faults(&run, &reason).is_empty());

    // With gas estimation on the same input gives exit code 1.
    let run = execute_checked(&client, &claim, &data, &hints, true).await;
    assert_eq!(run.exit_code(), Some(1));
    assert!(stop_faults(&run, &reason).is_empty());

    // An accepted run without gas: no exit code either, and the public values tell that the
    // guest ran to its end.
    let run = execute_checked(&client, &claim, &data, &base.hints, false).await;
    assert_eq!(run.exit_code(), None);
    check(&run, &claim, &native(&claim, &data).unwrap()).unwrap();
    // The comparison does not take a guest that stopped for one that passed.
    let run = execute_checked(&client, &claim, &data, &hints, false).await;
    assert!(check(&run, &claim, &native(&claim, &data).unwrap()).is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn every_refusal_of_a_claim_says_why() {
    // The claims the guest refuses before it reads a hint, in both modes, each with the message
    // of its panic. `tests/guest.rs` has the same claims and asks only that the guest fails.
    let client = client().await;
    let (data, checked) = fixture("synth-a");
    let base = Base::new(&data, &checked, digest::guest()).unwrap();
    let hint_bytes = hints_to_bytes(&base.hints);
    let cfg = Model::new(&data).unwrap().w.cfg;
    for mode in [MODE_PLAIN, MODE_CHECKED] {
        let claim = Claim {
            mode,
            ..checked.clone()
        };
        let run_bytes = |bytes: Vec<u8>, weights: Vec<u8>| {
            let (client, hints) = (&client, hint_bytes.clone());
            async move { execute_raw_checked(client, &bytes, &weights, hints, true).await }
        };
        let expect = |run: &Run, file: &str, message: &str| {
            assert_eq!(run.exit_code(), Some(1), "mode {mode}: {}", describe(run));
            assert!(run.committed().is_empty(), "mode {mode}");
            let panic = run.panic().unwrap_or_else(|| panic!("{}", describe(run)));
            assert_eq!(
                (panic.file.as_str(), panic.message.as_str()),
                (file, message),
                "mode {mode}"
            );
        };

        // Another commitment; and the right commitment with one weight byte changed.
        let mut wrong = claim.clone();
        wrong.commitment[31] ^= 1;
        let run = run_bytes(wrong.encode(), data.clone()).await;
        expect(
            &run,
            "src/main.rs",
            "the SHA-256 of the weights file is not the model commitment",
        );
        let mut changed = data.clone();
        *changed.last_mut().unwrap() ^= 1;
        let run = run_bytes(claim.encode(), changed).await;
        expect(
            &run,
            "src/main.rs",
            "the SHA-256 of the weights file is not the model commitment",
        );

        // Another semantics identifier.
        let mut wrong = claim.clone();
        wrong.semantics = b"intgpt2-v0".to_vec();
        let run = run_bytes(wrong.encode(), data.clone()).await;
        expect(
            &run,
            "src/main.rs",
            "the claim names a semantics identifier this program does not implement",
        );

        // Bytes that are not a claim: one too many, one too few.
        let mut bytes = claim.encode();
        bytes.push(0);
        let run = run_bytes(bytes.clone(), data.clone()).await;
        expect(
            &run,
            "src/main.rs",
            "the first input is not a claim: Trailing",
        );
        bytes.truncate(bytes.len() - 2);
        let run = run_bytes(bytes, data.clone()).await;
        expect(&run, "src/main.rs", "the first input is not a claim: Short");

        // A weights file that is the file the claim commits to and is not a valid weights file:
        // its last byte left out.
        let short = data[..data.len() - 1].to_vec();
        let mut wrong = claim.clone();
        wrong.commitment = commitment(&short);
        let run = run_bytes(wrong.encode(), short).await;
        assert_eq!(run.exit_code(), Some(1));
        let panic = run.panic().unwrap();
        assert!(
            panic.message.starts_with("the weights file is not valid: "),
            "{}",
            panic.message
        );

        // A token id outside the vocabulary: the forward pass refuses it, in both modes (the
        // number of hints does not depend on the token ids, so mode checked gets that far).
        let mut wrong = claim.clone();
        wrong.prompt[0] = cfg.vocab as u32;
        let run = run_bytes(wrong.encode(), data.clone()).await;
        expect(
            &run,
            "src/main.rs",
            "a token id or the number of positions is outside what the model accepts: Token",
        );

        // More positions than the model has. Mode plain: the forward pass refuses them. Mode
        // checked: such a request implies another number of hints, and the guest stops there.
        let mut long = claim.clone();
        long.prompt = vec![claim.prompt[0]; cfg.n_ctx];
        let run = run_bytes(long.encode(), data.clone()).await;
        if mode == MODE_PLAIN {
            expect(
                &run,
                "src/main.rs",
                "a token id or the number of positions is outside what the model accepts: Positions",
            );
        } else {
            assert_eq!(run.exit_code(), Some(1));
            assert!(run.committed().is_empty());
            let panic = run.panic().unwrap();
            assert!(
                panic
                    .message
                    .starts_with("the hints do not have the length the request implies: Length"),
                "{}",
                panic.message
            );
        }
    }
}

#[test]
fn a_panic_is_read_from_the_standard_error_of_the_guest() {
    // As SP1 6.10.0 hands it over for the guest of this repository.
    let stderr = "\nthread '<unnamed>' (1) panicked at check/src/checked.rs:167:13:\nmode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 2 }\nstack backtrace:\nnote: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.\nmode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 2 }\n";
    let panic = parse_panic(stderr).unwrap();
    assert_eq!(panic.file, "check/src/checked.rs");
    assert_eq!(panic.location, "check/src/checked.rs:167:13");
    assert_eq!(
        panic.message,
        "mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 2 }"
    );
    // No backtrace line: the message is what follows the location.
    let panic =
        parse_panic("thread 'main' panicked at src/main.rs:266:9:\na reply token\n").unwrap();
    assert_eq!(
        (panic.file.as_str(), panic.message.as_str()),
        ("src/main.rs", "a reply token")
    );
    // SP1's halt for an empty input stream is not a panic, and neither is silence.
    assert_eq!(
        parse_panic("Tried to read from the input stream, but it was empty @ src/main.rs:337:30\nHalting with exit code 3 (invalid prover hint).\n"),
        None
    );
    assert_eq!(parse_panic(""), None);
}
