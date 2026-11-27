//! Step 2 of the verifier: public values against the claim the caller expects.

mod common;

use common::{claim, public_values};
use intgpt2_claim::{Batch, Claim, Request, DIGEST_BYTES, MODE_PLAIN};
use intgpt2_verifier::{compare, compare_batch, Difference, Refusal};

fn refused(found: &Claim, expected: &Claim) -> Difference {
    match compare(&public_values(found), expected) {
        Err(Refusal::Claim(d)) => d,
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_claim_and_any_digest_are_accepted_and_the_digest_is_returned() {
    let digest = compare(&public_values(&claim()), &claim()).unwrap();
    assert_eq!(digest, [7u8; 32]);
    // The digest is a test aid: another one is accepted and reported.
    let mut other = public_values(&claim());
    let last = other.len() - 1;
    other[last] ^= 0xff;
    assert_ne!(compare(&other, &claim()).unwrap(), digest);
}

#[test]
fn a_change_in_each_field_is_refused_and_named() {
    let expected = claim();
    let mut found = claim();
    found.mode = MODE_PLAIN;
    assert_eq!(
        refused(&found, &expected),
        Difference::Mode {
            found: 0,
            expected: 1
        }
    );
    for at in 0..32 {
        let mut found = claim();
        found.commitment[at] ^= 1;
        assert_eq!(refused(&found, &expected), Difference::Commitment);
    }
    for semantics in ["intgpt2-v2", "intgpt2-v", "", "intgpt2-v1 "] {
        let mut found = claim();
        found.semantics = semantics.as_bytes().to_vec();
        assert_eq!(refused(&found, &expected), Difference::Semantics);
    }
    for at in 0..expected.prompt.len() {
        let mut found = claim();
        found.prompt[at] += 1;
        assert_eq!(
            refused(&found, &expected),
            Difference::PromptToken {
                at,
                found: expected.prompt[at] + 1,
                expected: expected.prompt[at]
            }
        );
    }
    for at in 0..expected.reply.len() {
        let mut found = claim();
        found.reply[at] ^= 1;
        assert_eq!(
            refused(&found, &expected),
            Difference::ReplyToken {
                at,
                found: expected.reply[at] ^ 1,
                expected: expected.reply[at]
            }
        );
    }
}

#[test]
fn another_length_is_refused_also_if_the_tokens_run_on() {
    let expected = claim();
    let mut found = claim();
    found.prompt.pop();
    assert_eq!(
        refused(&found, &expected),
        Difference::PromptLength {
            found: 3,
            expected: 4
        }
    );
    let mut found = claim();
    found.reply.push(0);
    assert_eq!(
        refused(&found, &expected),
        Difference::ReplyLength {
            found: 4,
            expected: 3
        }
    );
    // The same tokens in a row, with the border between prompt and reply moved by one.
    let mut found = claim();
    let moved = found.prompt.pop().unwrap();
    found.reply.insert(0, moved);
    assert_eq!(
        refused(&found, &expected),
        Difference::PromptLength {
            found: 3,
            expected: 4
        }
    );
}

#[test]
fn values_that_are_no_claim_are_refused() {
    let whole = public_values(&claim());
    for cut in 0..whole.len() {
        let refusal = compare(&whole[..cut], &claim()).unwrap_err();
        assert_eq!(refusal.word(), "not-a-claim", "cut at {cut}: {refusal}");
    }
    let longer = [&whole[..], &[0]].concat();
    assert_eq!(
        compare(&longer, &claim()).unwrap_err().word(),
        "not-a-claim"
    );
    assert_eq!(compare(&[], &claim()).unwrap_err().word(), "not-a-claim");
    // The claim without a digest is not enough, and neither is the claim twice.
    let bare = claim().encode();
    assert_eq!(compare(&bare, &claim()).unwrap_err().word(), "not-a-claim");
    let twice = [&bare[..], &whole[..]].concat();
    assert_eq!(compare(&twice, &claim()).unwrap_err().word(), "not-a-claim");
    // Every single byte of the claim matters.
    for at in 0..bare.len() {
        let mut changed = whole.clone();
        changed[at] ^= 0x80;
        assert!(compare(&changed, &claim()).is_err(), "byte {at}");
    }
}

// ---------------------------------------------------------------------------------------------
// A batch of requests (milestone M12)
// ---------------------------------------------------------------------------------------------

/// Three requests on the model of `claim()`: its own, and two more of other sizes.
fn batch() -> Batch {
    let mut batch = Batch::of(&claim());
    batch.requests.push(Request {
        prompt: vec![5],
        reply: vec![6, 7, 8],
    });
    batch.requests.push(Request {
        prompt: vec![9, 10],
        reply: vec![11],
    });
    batch
}

/// The public values of a run on a batch: its bytes, then one digest for each request.
fn batch_values(batch: &Batch) -> Vec<u8> {
    let mut bytes = batch.encode();
    for i in 0..batch.requests.len() {
        bytes.extend_from_slice(&[i as u8 + 1; DIGEST_BYTES]);
    }
    bytes
}

#[test]
fn a_batch_is_accepted_with_one_digest_for_each_request() {
    let digests = compare_batch(&batch_values(&batch()), &batch()).unwrap();
    assert_eq!(digests, [[1u8; 32], [2; 32], [3; 32]]);
    // A batch of one is the claim of one request.
    let one = Batch::of(&claim());
    assert_eq!(
        compare_batch(&public_values(&claim()), &one).unwrap(),
        [compare(&public_values(&claim()), &claim()).unwrap()]
    );
}

#[test]
fn another_order_number_or_token_of_the_requests_is_refused_and_named() {
    let expected = batch();
    let refused = |found: &Batch| compare_batch(&batch_values(found), &expected).unwrap_err();
    // Two requests exchanged: the first of the two is another one than expected.
    let mut swapped = batch();
    swapped.requests.swap(0, 1);
    match refused(&swapped) {
        Refusal::Request { request: 0, .. } => {}
        other => panic!("{other:?}"),
    }
    let mut swapped = batch();
    swapped.requests.swap(1, 2);
    let refusal = refused(&swapped);
    assert_eq!(
        refusal,
        Refusal::Request {
            request: 1,
            difference: Difference::PromptLength {
                found: 2,
                expected: 1
            }
        }
    );
    assert_eq!(refusal.word(), "claim-prompt");
    assert!(refusal.to_string().contains("in request 1, a prompt of 2 tokens, expected 1"));
    // A request repeated, a request left out, and no request but the first.
    let mut repeated = batch();
    repeated.requests.push(expected.requests[0].clone());
    let mut dropped = batch();
    dropped.requests.pop();
    for (found, count) in [(repeated, 4), (dropped, 2), (Batch::of(&claim()), 1)] {
        let refusal = refused(&found);
        assert_eq!(
            refusal,
            Refusal::Claim(Difference::Requests {
                found: count,
                expected: 3
            })
        );
        assert_eq!(refusal.word(), "claim-requests");
    }
    // And the other way round: a batch where one request is expected.
    assert_eq!(
        compare(&batch_values(&expected), &claim()).unwrap_err(),
        Refusal::Claim(Difference::Requests {
            found: 3,
            expected: 1
        })
    );
    // One token of each request, in its prompt and in its reply.
    for request in 0..3 {
        let mut found = batch();
        found.requests[request].prompt[0] += 1;
        let refusal = refused(&found);
        assert_eq!(refusal.word(), "claim-prompt");
        assert!(matches!(refusal, Refusal::Request { request: r, difference: Difference::PromptToken { at: 0, .. } } if r == request));
        let mut found = batch();
        let last = found.requests[request].reply.len() - 1;
        found.requests[request].reply[last] += 1;
        let refusal = refused(&found);
        assert_eq!(refusal.word(), "claim-reply");
        assert!(matches!(refusal, Refusal::Request { request: r, difference: Difference::ReplyToken { .. } } if r == request));
    }
    // What a batch states once.
    let mut found = batch();
    found.commitment[0] ^= 1;
    assert_eq!(refused(&found), Refusal::Claim(Difference::Commitment));
    let mut found = batch();
    found.mode = MODE_PLAIN;
    assert!(matches!(refused(&found), Refusal::Claim(Difference::Mode { .. })));
}

#[test]
fn the_number_of_requests_changed_in_the_bytes_is_not_a_claim() {
    let expected = batch();
    let values = batch_values(&expected);
    // The count lies after the version, the mode, the commitment and the semantics identifier.
    let at = 4 + 4 + 32 + 4 + expected.semantics.len();
    assert_eq!(&values[at..at + 4], &3u32.to_le_bytes());
    for count in [0u32, 1, 2, 4, 5, u32::MAX] {
        let mut changed = values.clone();
        changed[at..at + 4].copy_from_slice(&count.to_le_bytes());
        match compare_batch(&changed, &expected) {
            Err(Refusal::NotAClaim(_)) => {}
            other => panic!("count {count}: {other:?}"),
        }
    }
    // A digest too few or too many, and every byte of the batch changed.
    for cut in [values.len() - DIGEST_BYTES, values.len() - 1] {
        assert!(matches!(compare_batch(&values[..cut], &expected), Err(Refusal::NotAClaim(_))));
    }
    let mut longer = values.clone();
    longer.extend_from_slice(&[0; DIGEST_BYTES]);
    assert!(matches!(compare_batch(&longer, &expected), Err(Refusal::NotAClaim(_))));
    let claim_len = expected.encode().len();
    for at in 0..claim_len {
        let mut changed = values.clone();
        changed[at] ^= 1;
        assert!(compare_batch(&changed, &expected).is_err(), "byte {at}");
    }
}
