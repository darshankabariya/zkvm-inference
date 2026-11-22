//! The guest against the native forward pass on the small synthetic models of `tests/fixtures/`.
//!
//! For every sequence of every model the request is its first four tokens (or the whole sequence
//! if it is shorter) as the prompt, and the greedy reply of five tokens that the NumPy reference
//! recorded. The guest must accept each, commit the claim it was given, and commit the digest of
//! the logits that the native Rust forward pass computes. Then the cases the guest must refuse.
//! The run on GPT-2 124M is in `scripts/m2-exit-test.sh`.

use std::path::PathBuf;

use intgpt2_claim::{Claim, MODE_CHECKED, MODE_PLAIN};
use intgpt2_host::{commitment, parse_token_file};
use intgpt2_model::{Model, SEMANTICS_ID};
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

/// The weights file of a synthetic model and its requests.
fn fixture(name: &str) -> (Vec<u8>, Vec<(String, Claim)>) {
    let data = read(&format!("tests/fixtures/{name}.bin"));
    let sequences = parse_token_file(&text(&format!("tests/fixtures/{name}.tokens.txt"))).unwrap();
    let mut requests = Vec::new();
    for line in text(&format!("tests/fixtures/{name}.greedy.txt")).lines() {
        let words: Vec<&str> = line.split(' ').collect();
        if words[0] != "greedy" {
            continue;
        }
        let (_, ids) = sequences.iter().find(|(id, _)| id == words[1]).unwrap();
        let claim = Claim {
            mode: MODE_PLAIN,
            commitment: commitment(&data),
            semantics: SEMANTICS_ID.as_bytes().to_vec(),
            prompt: ids[..ids.len().min(GREEDY_PROMPT)].to_vec(),
            reply: words[2..].iter().map(|w| w.parse().unwrap()).collect(),
        };
        requests.push((words[1].to_string(), claim));
    }
    assert_eq!(requests.len(), sequences.len(), "{name}");
    (data, requests)
}

#[tokio::test(flavor = "multi_thread")]
async fn guest_equals_native_on_every_request_of_the_synthetic_models() {
    let client = client().await;
    let mut seen = 0;
    for name in SYNTH {
        let (data, requests) = fixture(name);
        for (ident, claim) in &requests {
            let run = execute(&client, claim, &data, true).await;
            let reference = native(claim, &data).unwrap();
            let checks =
                check(&run, claim, &reference).unwrap_or_else(|e| panic!("{name} {ident}: {e}"));
            assert_eq!(checks.len(), 3, "{name} {ident}");
            assert!(run.cycles() > 0 && run.gas().unwrap() > 0, "{name} {ident}");
            seen += 1;
        }
    }
    assert_eq!(seen, 12);
}

#[tokio::test(flavor = "multi_thread")]
async fn shortest_prompt_and_shortest_reply() {
    let client = client().await;
    let (data, requests) = fixture("synth-a");
    // s1 is a sequence of one token: a prompt of one token.
    let (_, one) = requests.iter().find(|(id, _)| id == "s1").unwrap();
    assert_eq!(one.prompt.len(), 1);
    // A reply of one token: the head is evaluated at one position.
    let mut short = requests[0].1.clone();
    short.reply.truncate(1);
    let run = execute(&client, &short, &data, true).await;
    check(&run, &short, &native(&short, &data).unwrap()).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_wrong_reply_token_makes_the_guest_fail() {
    let client = client().await;
    for name in SYNTH {
        let (data, requests) = fixture(name);
        let vocab = Model::new(&data).unwrap().w.cfg.vocab as u32;
        let (ident, claim) = &requests[0];
        // First, middle and last reply token, each replaced by another valid token id.
        for at in [0, claim.reply.len() / 2, claim.reply.len() - 1] {
            let mut wrong = claim.clone();
            wrong.reply[at] = (wrong.reply[at] + 1) % vocab;
            let run = execute(&client, &wrong, &data, true).await;
            assert_ne!(
                run.exit_code(),
                0,
                "{name} {ident}: wrong reply token {at} accepted"
            );
            assert!(!native(&wrong, &data).unwrap().accepts(&wrong.reply));
            // A guest that stopped has committed nothing.
            assert!(run.committed().is_empty(), "{name} {ident}");
        }
        // The honest claim still passes with this client.
        let run = execute(&client, claim, &data, true).await;
        assert_eq!(run.exit_code(), 0, "{name} {ident}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn claims_the_guest_must_refuse() {
    let client = client().await;
    let (data, requests) = fixture("synth-a");
    let claim = &requests[0].1;

    // Another commitment than the SHA-256 of the weights file.
    let mut wrong = claim.clone();
    wrong.commitment[31] ^= 1;
    assert_ne!(execute(&client, &wrong, &data, true).await.exit_code(), 0);

    // The right commitment, one weight byte changed (the last int8 of the head matrix).
    let mut changed = data.clone();
    *changed.last_mut().unwrap() ^= 1;
    assert_ne!(execute(&client, claim, &changed, true).await.exit_code(), 0);

    // Another semantics identifier.
    let mut wrong = claim.clone();
    wrong.semantics = b"intgpt2-v0".to_vec();
    assert_ne!(execute(&client, &wrong, &data, true).await.exit_code(), 0);

    // Mode checked is milestone M3 and is not built: refused, not silently run as plain.
    let mut checked = claim.clone();
    checked.mode = MODE_CHECKED;
    assert_ne!(execute(&client, &checked, &data, true).await.exit_code(), 0);

    // A token id outside the vocabulary, in the prompt and in the reply.
    let vocab = Model::new(&data).unwrap().w.cfg.vocab as u32;
    let mut wrong = claim.clone();
    wrong.prompt[0] = vocab;
    assert_ne!(execute(&client, &wrong, &data, true).await.exit_code(), 0);
    let mut wrong = claim.clone();
    *wrong.reply.last_mut().unwrap() = vocab;
    assert_ne!(execute(&client, &wrong, &data, true).await.exit_code(), 0);

    // More positions than the model has.
    let n_ctx = Model::new(&data).unwrap().w.cfg.n_ctx;
    let mut long = claim.clone();
    long.prompt = vec![claim.prompt[0]; n_ctx];
    assert_ne!(execute(&client, &long, &data, true).await.exit_code(), 0);

    // Bytes that are not a claim: one byte too many, and one too few.
    let mut bytes = claim.encode();
    bytes.push(0);
    assert_ne!(
        execute_raw(&client, &bytes, &data, true).await.exit_code(),
        0
    );
    bytes.truncate(bytes.len() - 2);
    assert_ne!(
        execute_raw(&client, &bytes, &data, true).await.exit_code(),
        0
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_cycle_tracker_accounts_for_the_forward_pass() {
    let client = client().await;
    let (data, requests) = fixture("synth-a");
    let claim = &requests[0].1;
    let cfg = Model::new(&data).unwrap().w.cfg;
    let run = execute(&client, claim, &data, true).await;
    assert_eq!(run.exit_code(), 0);
    let regions = run.regions();
    let get = |name: &str| {
        *regions
            .get(name)
            .unwrap_or_else(|| panic!("no region {name}"))
    };

    // The guest makes three calls of the forward pass (one fewer for a prompt of one token).
    let calls = 3u64;
    let (layers, heads) = (cfg.n_layer as u64, cfg.n_head as u64);
    assert_eq!(get("product-1-attn").1, calls * layers);
    assert_eq!(get("product-2-scores").1, calls * layers * heads);
    assert_eq!(get("product-3-mix").1, calls * layers * heads);
    assert_eq!(get("product-4-proj").1, calls * layers);
    assert_eq!(get("product-5-fc").1, calls * layers);
    assert_eq!(get("product-6-mlp-proj").1, calls * layers);
    assert_eq!(get("product-7-head").1, 1);
    assert_eq!(get("other-embedding").1, calls);
    for name in [
        "empty",
        "hash-weights",
        "load-weights",
        "forward",
        "argmax",
        "logits-digest",
        "commit",
    ] {
        assert_eq!(get(name).1, 1, "{name}");
    }

    // Every cycle of the forward pass is in a product, or in a stretch between two products, or
    // is one of the few instructions between the end marker of one region and the start marker
    // of the next: at most as many as an empty region has, per region.
    let inner: Vec<(u64, u64)> = regions
        .iter()
        .filter(|(name, _)| name.starts_with("product-") || name.starts_with("other-"))
        .map(|(_, v)| *v)
        .collect();
    let (inside, entered): (u64, u64) = inner.iter().fold((0, 0), |a, v| (a.0 + v.0, a.1 + v.1));
    let (forward, empty) = (get("forward").0, get("empty").0);
    assert!(inside <= forward, "{inside} > {forward}");
    assert!(
        forward - inside <= (entered + 1) * empty.max(1) * 2,
        "{forward} - {inside}, {entered} regions, empty {empty}"
    );

    // The regions outside the forward pass, and the forward pass, fit in the run.
    let outside: u64 = [
        "hash-weights",
        "load-weights",
        "forward",
        "argmax",
        "logits-digest",
        "commit",
    ]
    .iter()
    .map(|name| get(name).0)
    .sum();
    assert!(outside < run.cycles());

    // The weights are hashed through the precompile: one compression per 64-byte block of the
    // padded file, of the padded logits, and of the public values at exit.
    let blocks = |bytes: u64| (bytes + 9).div_ceil(64);
    let logits_bytes = 4 * claim.reply.len() as u64 * cfg.vocab as u64;
    let public_bytes = claim.encode().len() as u64 + 32;
    let want = blocks(data.len() as u64) + blocks(logits_bytes) + blocks(public_bytes);
    assert_eq!(run.syscall("SHA_COMPRESS"), want);
    assert_eq!(run.syscall("SHA_EXTEND"), want);
}
