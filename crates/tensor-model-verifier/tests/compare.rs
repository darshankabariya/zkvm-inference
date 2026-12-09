//! Step 2 on made-up public values: no proof is needed. Each case changes one thing of what build B's guest
//! commits (the claim, `C`, the nine sizes) and requires the refusal that names it. A refusal here shows that
//! this change was refused, and nothing about changes that were not tried. No security claim.

mod common;

use common::{claim, public_values, request, C, R};
use tensor_model_verifier::{compare, Claim, Difference, Refusal, AFTER_CLAIM, SIZES};

#[test]
fn the_claim_then_c_then_gpt2s_sizes_is_accepted() {
    let expected = claim();
    let values = public_values(&expected);
    let compared = compare(&values, &expected).unwrap();
    assert_eq!(compared.c, C);
    assert_eq!(compared.claim_bytes, expected.encode().len());
    assert_eq!(values.len(), compared.claim_bytes + AFTER_CLAIM);
    // Nothing is required of C.
    let mut other = values.clone();
    other[compared.claim_bytes..compared.claim_bytes + 32].fill(0);
    assert_eq!(compare(&other, &expected).unwrap().c, [0; 32]);
}

/// The review of 9 Dec 2026, finding F1: the guest commits the sizes it was given, and the proof does not tie
/// them to `R`. Every size other than GPT-2 124M's is refused, by its name.
#[test]
fn a_size_other_than_gpt2s_is_refused_by_its_name() {
    let expected = claim();
    let start = expected.encode().len() + 32;
    for (k, &(name, size)) in SIZES.iter().enumerate() {
        for other in [size - 1, size + 1, 0, 1 << 32, u64::MAX] {
            let mut values = public_values(&expected);
            values[start + 8 * k..start + 8 * k + 8].copy_from_slice(&other.to_le_bytes());
            let refusal = compare(&values, &expected).unwrap_err();
            assert_eq!(
                refusal,
                Refusal::Size {
                    name,
                    found: other,
                    expected: size
                }
            );
            assert_eq!(refusal.word(), "sizes");
        }
    }
    // The example of the review: GPT-2 124M's sizes with 11 layers.
    let mut values = public_values(&expected);
    values[start..start + 8].copy_from_slice(&11u64.to_le_bytes());
    assert_eq!(
        compare(&values, &expected).unwrap_err().to_string(),
        "the proof is about a model of other sizes: n_layer is 11, GPT-2 124M's is 12"
    );
}

#[test]
fn a_claim_that_differs_is_refused_for_its_first_difference() {
    let expected = claim();
    let case = |change: &dyn Fn(&mut Claim), want: Difference, word: &str| {
        let mut found = expected.clone();
        change(&mut found);
        let refusal = compare(&public_values(&found), &expected).unwrap_err();
        assert_eq!(refusal, Refusal::Claim(want));
        assert_eq!(refusal.word(), word);
    };
    case(
        &|c| c.version = 2,
        Difference::Version {
            found: 2,
            expected: 3,
        },
        "claim-version",
    );
    case(
        &|c| c.mode = 1,
        Difference::Mode {
            found: 1,
            expected: 2,
        },
        "claim-mode",
    );
    case(&|c| c.r[31] ^= 1, Difference::Root, "claim-root");
    case(
        &|c| c.semantics = b"intgpt2-v2".to_vec(),
        Difference::Semantics,
        "claim-semantics",
    );
    case(
        &|c| c.requests.push(c.requests[0].clone()),
        Difference::Requests {
            found: 2,
            expected: 1,
        },
        "claim-requests",
    );
    case(
        &|c| c.requests[0].0.push(5),
        Difference::PromptLength {
            found: 5,
            expected: 4,
        },
        "claim-prompt",
    );
    case(
        &|c| c.requests[0].0[2] += 1,
        Difference::PromptToken {
            at: 2,
            found: 1365,
            expected: 1364,
        },
        "claim-prompt",
    );
    case(
        &|c| {
            c.requests[0].1.pop();
        },
        Difference::ReplyLength {
            found: 3,
            expected: 4,
        },
        "claim-reply",
    );
    case(
        &|c| c.requests[0].1[3] = 12,
        Difference::ReplyToken {
            at: 3,
            found: 12,
            expected: 11,
        },
        "claim-reply",
    );
}

#[test]
fn public_values_that_are_not_a_claim_c_and_the_sizes_are_refused() {
    let expected = claim();
    let values = public_values(&expected);
    let encoded = expected.encode();
    let mut no_requests = encoded.clone();
    // The number of requests follows the version, the mode, R and the identifier with its length.
    let at = 4 + 4 + 32 + 4 + expected.semantics.len();
    no_requests[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
    let mut long_identifier = encoded.clone();
    long_identifier[40..44].copy_from_slice(&65u32.to_le_bytes());
    let cases: [(&str, Vec<u8>); 8] = [
        ("one byte short", values[..values.len() - 1].to_vec()),
        ("one byte more", [&values[..], &[0]].concat()),
        ("without the sizes", values[..values.len() - 72].to_vec()),
        ("the claim alone", encoded.clone()),
        ("nothing", Vec::new()),
        ("the first 20 bytes of the claim", encoded[..20].to_vec()),
        ("a claim of no request", no_requests),
        ("an identifier of 65 bytes", long_identifier),
    ];
    for (what, values) in cases {
        let refusal = compare(&values, &expected).unwrap_err();
        assert_eq!(refusal.word(), "not-a-claim", "{what}: {refusal}");
    }
}

#[test]
fn the_expected_claim_is_the_request_on_r() {
    let c = claim();
    assert_eq!((c.version, c.mode, c.r), (3, 2, R));
    assert_eq!(c.semantics, request().semantics);
    assert_eq!(c.requests, vec![(request().prompt, request().reply)]);
    // Version, mode, R, the identifier after its length, one request, the prompt and the reply after theirs.
    assert_eq!(c.encode().len(), 4 + 4 + 32 + 4 + 10 + 4 + 4 + 16 + 4 + 16);
    let (read, used) = Claim::read(&c.encode()).unwrap();
    assert_eq!((read, used), (c.clone(), c.encode().len()));
}
