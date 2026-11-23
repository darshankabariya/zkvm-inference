//! Step 2 of the verifier: public values against the claim the caller expects.

mod common;

use common::{claim, public_values};
use intgpt2_claim::{Claim, MODE_PLAIN};
use intgpt2_verifier::{compare, Difference, Refusal};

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
