//! Several requests in one run (milestone M12), natively, on the six synthetic models of
//! `tests/fixtures/`: the hints of a batch are those of its requests one after the other; the
//! native run of the check accepts them and gives each request the logits it has alone; the pass
//! over a weight matrix is made once for the batch; a changed hint is refused by the check of its
//! request; and the tamper cases of a batch end as expected (`intgpt2_host::tamper::BatchBase`).
//!
//! The digest of the hints of a batch is in no tracked file, so these runs take the stand-in of
//! `common::Recorded`: other challenges than the guest derives, and the same verdicts. The guest
//! runs the same batches with its own digest in `crates/sp1/tests/batch.rs`.
//!
//! No security claim: a case that passes shows that this change was refused.

mod common;

use std::path::PathBuf;

use common::recorded;
use intgpt2_check::Failure;
use intgpt2_claim::{Batch, Claim, Error, MODE_CHECKED};
use intgpt2_host::tamper::{native_batch, BatchBase, Expect, Reason};
use intgpt2_host::{
    check_batch, check_hints, commitment, parse_token_file, witness, witness_batch, AnyModel,
    Rejected,
};
use intgpt2_model::{Direct, Kind};

const MODELS: [&str; 6] = [
    "synth-a",
    "synth-b",
    "synth-c",
    "gemma3-synth-a",
    "gemma3-synth-b",
    "gemma3-synth-c",
];

fn path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn text(rel: &str) -> String {
    std::fs::read_to_string(path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The weights file of a synthetic model and its requests in mode checked: for every sequence its
/// first four tokens and the greedy reply that the NumPy reference recorded.
fn fixture(name: &str) -> (Vec<u8>, Vec<Claim>) {
    let data = std::fs::read(path(&format!("tests/fixtures/{name}.bin"))).unwrap();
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
            mode: MODE_CHECKED,
            commitment: commitment(&data),
            semantics: semantics.as_bytes().to_vec(),
            prompt: ids[..ids.len().min(4)].to_vec(),
            reply: words[2..].iter().map(|w| w.parse().unwrap()).collect(),
        });
    }
    assert!(claims.len() >= 3, "{name}");
    (data, claims)
}

#[test]
fn the_hints_of_a_batch_are_those_of_its_requests_and_the_check_accepts_them() {
    for name in MODELS {
        let (data, claims) = fixture(name);
        let batch = Batch::from_claims(&claims).unwrap();
        let (hints, each) = witness_batch(&data, &batch, &mut Direct).unwrap();
        let mut joined = Vec::new();
        let mut alone = Vec::new();
        for claim in &claims {
            let w = witness(&data, &claim.prompt, &claim.reply, &mut Direct).unwrap();
            joined.extend_from_slice(&w.hints);
            alone.push(check_hints(&data, claim, &w.hints, recorded()).unwrap());
        }
        assert_eq!(hints, joined, "{name}");
        assert_eq!(each.len(), claims.len(), "{name}");
        let run = check_batch(&data, &batch, &hints, recorded()).unwrap();
        // Each request has the logits it has alone.
        for (i, single) in alone.iter().enumerate() {
            assert_eq!(run.logits[i], single.logits, "{name}, request {i}");
            assert_eq!(run.logits_digests[i], single.logits_digest, "{name}, request {i}");
        }
        // The pass over the weight matrices is made once: what one request alone counts. The
        // sums per position and the attention checks are those of all requests together.
        let sum = |f: fn(&intgpt2_check::Stats) -> u64| alone.iter().map(|r| f(&r.stats)).sum::<u64>();
        assert_eq!(run.stats.weight_pass, alone[0].stats.weight_pass, "{name}");
        assert_eq!(run.stats.hints, hints.len() as u64, "{name}");
        assert_eq!(run.stats.hints, sum(|s| s.hints), "{name}");
        assert_eq!(run.stats.linear_rows, sum(|s| s.linear_rows), "{name}");
        assert_eq!(run.stats.attention, sum(|s| s.attention), "{name}");
        // The challenge vectors are derived once for the batch: no more than one request alone
        // derives, apart from the scores checks, whose vectors have a pair for each position of
        // the longest request.
        assert!(run.stats.challenges <= sum(|s| s.challenges), "{name}");
        assert!(run.stats.challenges >= alone[0].stats.challenges, "{name}");
        // A batch of one is the request alone, seed and all.
        let one = check_batch(&data, &Batch::of(&claims[0]), &joined[..alone[0].stats.hints as usize], recorded()).unwrap();
        assert_eq!(one.seed, alone[0].seed, "{name}");
        assert_ne!(run.seed, alone[0].seed, "{name}");
    }
}

#[test]
fn the_order_of_the_requests_is_part_of_what_is_checked() {
    for name in MODELS {
        let (data, claims) = fixture(name);
        let batch = Batch::from_claims(&claims[..2]).unwrap();
        let (hints, _) = witness_batch(&data, &batch, &mut Direct).unwrap();
        check_batch(&data, &batch, &hints, recorded()).unwrap();
        let mut swapped = batch.clone();
        swapped.requests.swap(0, 1);
        if swapped == batch {
            continue;
        }
        // The other order with its own hints is another batch, and accepted; with the hints of
        // the first order it is refused, in request 0.
        let (other, _) = witness_batch(&data, &swapped, &mut Direct).unwrap();
        let run = check_batch(&data, &swapped, &other, recorded()).unwrap();
        assert_ne!(run.seed, check_batch(&data, &batch, &hints, recorded()).unwrap().seed);
        let refused = check_batch(&data, &swapped, &hints, recorded()).unwrap_err();
        match refused.why {
            Rejected::Check(Failure::Check { request, .. }) => assert_eq!(request, 0, "{name}"),
            Rejected::Check(Failure::Length { .. }) | Rejected::Check(Failure::Order { .. }) => {}
            other => panic!("{name}: {other:?}"),
        }
    }
}

#[test]
fn a_changed_hint_is_refused_by_the_check_of_its_request() {
    for name in MODELS {
        let (data, claims) = fixture(name);
        let batch = Batch::from_claims(&claims[..3]).unwrap();
        let (hints, each) = witness_batch(&data, &batch, &mut Direct).unwrap();
        let lens: Vec<usize> = each.iter().map(|w| w.hints).collect();
        let mut start = 0;
        for (n, len) in lens.iter().enumerate() {
            // The first hint of request n is a result of product 1 of block 0 at its position 0;
            // its last is a result of the last product of its last call.
            for (index, first) in [(start, true), (start + len - 1, false)] {
                let mut changed = hints.clone();
                changed[index] = changed[index].wrapping_add(1);
                let refused = check_batch(&data, &batch, &changed, recorded()).unwrap_err();
                match refused.why {
                    Rejected::Check(Failure::Check {
                        request,
                        kind,
                        block,
                        position,
                        ..
                    }) => {
                        assert_eq!(request, n, "{name}, hint {index}");
                        if first {
                            assert_eq!((kind, block, position), (Kind::Attn, 0, 0), "{name}");
                        }
                    }
                    other => panic!("{name}, hint {index}: {other:?}"),
                }
            }
            start += len;
        }
        // One hint short or long, and the hints of one request alone for the batch.
        for other in [&hints[..hints.len() - 1], &hints[..lens[0]]] {
            let refused = check_batch(&data, &batch, other, recorded()).unwrap_err();
            assert_eq!(
                refused.why,
                Rejected::Check(Failure::Length {
                    expected: Some(hints.len()),
                    found: other.len()
                }),
                "{name}"
            );
        }
    }
}

#[test]
fn a_reply_that_is_not_the_greedy_reply_is_refused_in_its_request() {
    for name in MODELS {
        let (data, claims) = fixture(name);
        let model = AnyModel::new(&data).unwrap();
        let mut batch = Batch::from_claims(&claims[..2]).unwrap();
        let last = batch.requests[1].reply.len() - 1;
        let token = &mut batch.requests[1].reply[last];
        *token = (*token + 1) % model.vocab() as u32;
        // Hints made for the changed batch: every check passes, the rule refuses, in request 1.
        let (hints, _) = witness_batch(&data, &batch, &mut Direct).unwrap();
        let refused = check_batch(&data, &batch, &hints, recorded()).unwrap_err();
        assert_eq!(refused.request, Some(1), "{name}");
        assert_eq!(refused.why, Rejected::Reply(last), "{name}");
    }
}

#[test]
fn the_tamper_cases_of_a_batch_end_as_expected_natively() {
    for name in MODELS {
        let (data, claims) = fixture(name);
        for count in [2, claims.len()] {
            let base = BatchBase::new(&data, &claims[..count], recorded()).unwrap();
            let cases = base.cases();
            let names: Vec<&str> = cases.iter().map(|c| c.name).collect();
            assert_eq!(
                names,
                [
                    "batch-count-one-more",
                    "batch-count-one-fewer",
                    "batch-request-repeated",
                    "batch-request-dropped",
                    "batch-requests-swapped",
                    "batch-first-request-reply-token",
                    "batch-last-request-prompt-token",
                    "batch-control",
                ],
                "{name}"
            );
            let mut stops = 0;
            for case in &cases {
                let found = native_batch(&data, &case.claim_bytes, &case.hint_bytes, recorded());
                match (&case.expect, found) {
                    (Expect::Accept, Ok(_)) => {}
                    (Expect::Stop(want), Err(reason)) => {
                        assert_eq!(*want, reason, "{name} {}", case.name);
                        assert!(reason.guest_message().is_some(), "{name} {}", case.name);
                        stops += 1;
                    }
                    (want, found) => panic!("{name} {}: expected {want}, found {found:?}", case.name),
                }
            }
            // Every case but the control stops, unless two equal requests were exchanged.
            assert!(stops >= cases.len() - 2, "{name}");
            // What each of the first two is refused for.
            assert_eq!(cases[0].expect, Expect::Stop(Reason::Claim(Error::Short)), "{name}");
            assert_eq!(cases[1].expect, Expect::Stop(Reason::Claim(Error::Trailing)), "{name}");
            assert_eq!(
                Reason::Claim(Error::Short).guest_message().unwrap(),
                "the first input is not a claim: Short"
            );
        }
        // One request is no batch for these cases.
        assert!(BatchBase::new(&data, &claims[..1], recorded()).is_err(), "{name}");
    }
}
