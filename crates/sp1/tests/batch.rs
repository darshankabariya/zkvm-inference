//! Several requests in one run of the guest (milestone M12), in SP1's executor, on the six
//! synthetic models of `tests/fixtures/`, three of each architecture: the guest accepts a batch in
//! both modes and commits the batch and one digest of logits for each request, each equal to the
//! native one; a batch costs fewer cycles than its requests alone, because the hash of the
//! weights file and the passes over the weight matrices are paid once; the tamper cases of a
//! batch end in the guest for the reason each implies; and a claim of the encoding before the
//! version field is refused.
//!
//! Nothing is proved here, and no security claim is made: a case that passes shows that this
//! change was refused, and nothing about changes that were not tried.

use std::path::PathBuf;

use intgpt2_claim::{Batch, Claim, MODE_CHECKED, MODE_PLAIN};
use intgpt2_host::tamper::BatchBase;
use intgpt2_host::{check_batch as check_natively, commitment, parse_token_file, witness_batch, AnyModel, Threaded};
use intgpt2_sp1::digest::{self, guest_hints_digest};
use intgpt2_sp1::tamper::{batch_case_line, run_batch_case};
use intgpt2_sp1::*;

const MODELS: [&str; 6] = [
    "synth-a",
    "synth-b",
    "synth-c",
    "gemma3-synth-a",
    "gemma3-synth-b",
    "gemma3-synth-c",
];

fn read(rel: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn text(rel: &str) -> String {
    String::from_utf8(read(rel)).unwrap()
}

/// The weights file of a synthetic model and its requests, in mode plain.
fn fixture(name: &str) -> (Vec<u8>, Vec<Claim>) {
    let data = read(&format!("tests/fixtures/{name}.bin"));
    let semantics = AnyModel::new(&data).unwrap().semantics_id();
    let sequences = parse_token_file(&text(&format!("tests/fixtures/{name}.tokens.txt"))).unwrap();
    let mut claims = Vec::new();
    for line in text(&format!("tests/fixtures/{name}.greedy.txt"))
        .lines()
        .filter(|l| l.starts_with("greedy "))
    {
        let words: Vec<&str> = line.split(' ').collect();
        let (_, ids) = sequences.iter().find(|(id, _)| id == words[1]).unwrap();
        claims.push(Claim {
            mode: MODE_PLAIN,
            commitment: commitment(&data),
            semantics: semantics.as_bytes().to_vec(),
            prompt: ids[..ids.len().min(4)].to_vec(),
            reply: words[2..].iter().map(|w| w.parse().unwrap()).collect(),
        });
    }
    assert_eq!(claims.len(), 4, "{name}");
    (data, claims)
}

fn in_mode(claims: &[Claim], mode: u32) -> Vec<Claim> {
    claims
        .iter()
        .map(|c| Claim { mode, ..c.clone() })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_guest_accepts_a_batch_in_both_modes_and_commits_a_digest_for_each_request() {
    let client = client().await;
    for name in MODELS {
        let (data, claims) = fixture(name);
        let natives: Vec<_> = claims.iter().map(|c| native(c, &data).unwrap()).collect();

        // Mode plain: the guest computes every product of every request.
        let plain = Batch::from_claims(&claims).unwrap();
        let run = execute_raw(&client, &plain.encode(), &data, true).await;
        assert_eq!(run.exit_code(), Some(0), "{name}");
        let lines = check_batch(&run, &plain, &natives).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(lines.len(), 1 + 2 * claims.len(), "{name}");

        // Mode checked: every product of every request from the hints, each checked.
        let checked = Batch::from_claims(&in_mode(&claims, MODE_CHECKED)).unwrap();
        let (hints, _) = witness_batch(&data, &checked, &mut Threaded::new()).unwrap();
        let natively = check_natively(&data, &checked, &hints, digest::guest()).unwrap();
        let bytes = intgpt2_check::hints_to_bytes(&hints);
        let run = execute_raw_checked(&client, &checked.encode(), &data, bytes, true).await;
        assert_eq!(run.exit_code(), Some(0), "{name}: {}", run.stderr);
        check_batch(&run, &checked, &natives).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(
            guest_hints_digest(&run.stderr),
            Some(natively.hints_digest),
            "{name}"
        );
        for (i, reference) in natives.iter().enumerate() {
            assert_eq!(natively.logits[i], reference.logits, "{name}, request {i}");
        }
        // The public values: the batch, then 32 bytes for each request.
        assert_eq!(
            run.committed().len(),
            checked.encode().len() + 32 * claims.len(),
            "{name}"
        );

        // The same requests one at a time: each alone commits its own digest, and together they
        // cost more cycles than the batch, which hashes the weights file and passes over each
        // weight matrix once.
        let (mut alone, mut at) = (0, 0);
        for (i, claim) in in_mode(&claims, MODE_CHECKED).iter().enumerate() {
            let len = intgpt2_check::hint_len_of(
                AnyModel::new(&data).unwrap().shape(),
                claim.prompt.len(),
                claim.reply.len(),
            )
            .unwrap();
            let single = execute_checked(&client, claim, &data, &hints[at..at + len], true).await;
            check(&single, claim, &natives[i]).unwrap_or_else(|e| panic!("{name} {i}: {e}"));
            alone += single.cycles();
            at += len;
        }
        assert_eq!(at, hints.len(), "{name}");
        assert!(
            run.cycles() < alone,
            "{name}: the batch took {} cycles, its requests alone {alone}",
            run.cycles()
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_tamper_cases_of_a_batch_stop_the_guest_for_their_reason() {
    let client = client().await;
    for name in MODELS {
        let (data, claims) = fixture(name);
        for count in [2, 4] {
            let base = BatchBase::new(&data, &claims[..count], digest::guest()).unwrap();
            let cases = base.cases();
            assert_eq!(cases.len(), 8, "{name}");
            for (i, case) in cases.iter().enumerate() {
                let outcome = run_batch_case(&client, &base, case).await;
                assert!(
                    outcome.pass,
                    "{name}, {count} requests: {}",
                    batch_case_line(i + 1, case, &outcome)
                );
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_claim_of_the_encoding_before_the_version_field_is_refused_by_both_guests() {
    let client = client().await;
    for name in ["synth-a", "gemma3-synth-a"] {
        let (data, claims) = fixture(name);
        for mode in [MODE_PLAIN, MODE_CHECKED] {
            let claim = Claim { mode, ..claims[0].clone() };
            // The encoding until milestone M12: no version, no number of requests.
            let now = claim.encode();
            let count_at = 4 + 4 + 32 + 4 + claim.semantics.len();
            let mut old = now[4..count_at].to_vec();
            old.extend_from_slice(&now[count_at + 4..]);
            let run = execute_raw(&client, &old, &data, true).await;
            assert_eq!(run.exit_code(), Some(1), "{name}");
            assert!(run.committed().is_empty(), "{name}");
            let panic = run.panic().unwrap_or_else(|| panic!("{name}: {}", run.stderr));
            assert_eq!(panic.file, "src/main.rs", "{name}");
            assert_eq!(panic.message, "the first input is not a claim: Version", "{name}");
        }
    }
}
