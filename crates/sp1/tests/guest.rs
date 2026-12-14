//! The guest against the native forward pass on the small synthetic models of `tests/fixtures/`.
//!
//! For every sequence of every model the request is its first four tokens (or the whole sequence
//! if it is shorter) as the prompt, and the greedy reply of five tokens that the NumPy reference
//! recorded. The guest must accept each, commit the claim it was given, and commit the digest of
//! the logits that the native Rust forward pass computes: in mode plain, where it computes every
//! matrix product, and in mode checked, where it takes every product from the hints and checks
//! it. Then the cases the guest must refuse, a wrong hinted value among them.
//! The runs on GPT-2 124M were in `scripts/m2-exit-test.sh` and `scripts/m3-exit-test.sh`, at commit `cc8f146`
//! (removed from `main` on 14 Dec 2026).

use std::path::PathBuf;

use intgpt2_claim::{split_public_values, Claim, MODE_CHECKED, MODE_PLAIN};
use intgpt2_host::{check_hints, commitment, parse_token_file};
use intgpt2_model::{Model, SEMANTICS_ID};
use intgpt2_sp1::digest::{self, guest_hints_digest};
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
                Some(0),
                "{name} {ident}: wrong reply token {at} accepted"
            );
            assert!(!native(&wrong, &data).unwrap().accepts(&wrong.reply));
            // A guest that stopped has committed nothing.
            assert!(run.committed().is_empty(), "{name} {ident}");
        }
        // The honest claim still passes with this client.
        let run = execute(&client, claim, &data, true).await;
        assert_eq!(run.exit_code(), Some(0), "{name} {ident}");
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
    assert_ne!(
        execute(&client, &wrong, &data, true).await.exit_code(),
        Some(0)
    );

    // The right commitment, one weight byte changed (the last int8 of the head matrix).
    let mut changed = data.clone();
    *changed.last_mut().unwrap() ^= 1;
    assert_ne!(
        execute(&client, claim, &changed, true).await.exit_code(),
        Some(0)
    );

    // Another semantics identifier.
    let mut wrong = claim.clone();
    wrong.semantics = b"intgpt2-v0".to_vec();
    assert_ne!(
        execute(&client, &wrong, &data, true).await.exit_code(),
        Some(0)
    );

    // Mode checked without hints: refused, not silently run as plain. (SP1 stops a guest that
    // reads past the end of its input with exit code 3.)
    let mut checked = claim.clone();
    checked.mode = MODE_CHECKED;
    assert_ne!(
        execute(&client, &checked, &data, true).await.exit_code(),
        Some(0)
    );

    // A token id outside the vocabulary, in the prompt and in the reply.
    let vocab = Model::new(&data).unwrap().w.cfg.vocab as u32;
    let mut wrong = claim.clone();
    wrong.prompt[0] = vocab;
    assert_ne!(
        execute(&client, &wrong, &data, true).await.exit_code(),
        Some(0)
    );
    let mut wrong = claim.clone();
    *wrong.reply.last_mut().unwrap() = vocab;
    assert_ne!(
        execute(&client, &wrong, &data, true).await.exit_code(),
        Some(0)
    );

    // More positions than the model has.
    let n_ctx = Model::new(&data).unwrap().w.cfg.n_ctx;
    let mut long = claim.clone();
    long.prompt = vec![claim.prompt[0]; n_ctx];
    assert_ne!(
        execute(&client, &long, &data, true).await.exit_code(),
        Some(0)
    );

    // Bytes that are not a claim: one byte too many, and one too few.
    let mut bytes = claim.encode();
    bytes.push(0);
    assert_ne!(
        execute_raw(&client, &bytes, &data, true).await.exit_code(),
        Some(0)
    );
    bytes.truncate(bytes.len() - 2);
    assert_ne!(
        execute_raw(&client, &bytes, &data, true).await.exit_code(),
        Some(0)
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_cycle_tracker_accounts_for_the_forward_pass() {
    let client = client().await;
    let (data, requests) = fixture("synth-a");
    let claim = &requests[0].1;
    let cfg = Model::new(&data).unwrap().w.cfg;
    let run = execute(&client, claim, &data, true).await;
    assert_eq!(run.exit_code(), Some(0));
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
    // padded file and of the public values at exit. The logits go through SP1's Poseidon2
    // precompile since milestone M7: one call for the number of bytes and one for every six values
    // or part of six.
    let blocks = |bytes: u64| (bytes + 9).div_ceil(64);
    let logits = claim.reply.len() as u64 * cfg.vocab as u64;
    let public_bytes = claim.encode().len() as u64 + 32;
    let want = blocks(data.len() as u64) + blocks(public_bytes);
    assert_eq!(run.syscall("SHA_COMPRESS"), want);
    assert_eq!(run.syscall("SHA_EXTEND"), want);
    assert_eq!(run.syscall("POSEIDON2"), 1 + logits.div_ceil(6));
}

// ---------------------------------------------------------------------------------------------
// Mode checked (design 2, milestone M3)
// ---------------------------------------------------------------------------------------------

/// A claim of the fixtures in mode checked.
fn in_mode_checked(claim: &Claim) -> Claim {
    Claim {
        mode: MODE_CHECKED,
        ..claim.clone()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn mode_checked_gives_the_digests_of_mode_plain_and_of_the_native_run() {
    let client = client().await;
    let mut seen = 0;
    for name in SYNTH {
        let (data, requests) = fixture(name);
        for (ident, plain_claim) in &requests {
            let claim = in_mode_checked(plain_claim);
            let values = hints(&claim, &data).unwrap();
            let run = execute_checked(&client, &claim, &data, &values, true).await;
            let reference = native(&claim, &data).unwrap();
            // The committed claim is the claim given, mode included; the digest is the native one.
            let checks =
                check(&run, &claim, &reference).unwrap_or_else(|e| panic!("{name} {ident}: {e}"));
            assert_eq!(checks.len(), 3, "{name} {ident}");
            let (committed, digest) = split_public_values(run.committed()).unwrap();
            assert_eq!(committed.mode, MODE_CHECKED, "{name} {ident}");

            // The same request in mode plain commits the same digest ...
            let plain = execute(&client, plain_claim, &data, true).await;
            let (plain_committed, plain_digest) = split_public_values(plain.committed()).unwrap();
            assert_eq!(plain_committed.mode, MODE_PLAIN);
            assert_eq!(digest, plain_digest, "{name} {ident}");
            // ... and so does the check run natively on the same hints.
            let native_check = check_hints(&data, &claim, &values, digest::guest()).unwrap();
            assert_eq!(
                digest,
                digest::logits_digest(&native_check.logits),
                "{name} {ident}"
            );
            // The digest of the hints that the guest computed with SP1's precompile and wrote on
            // its standard error is the native one (milestone M7).
            assert_eq!(
                guest_hints_digest(&run.stderr),
                Some(native_check.hints_digest),
                "{name} {ident}"
            );
            seen += 1;
        }
    }
    assert_eq!(seen, 12);
}

#[tokio::test(flavor = "multi_thread")]
async fn one_wrong_hinted_value_makes_the_guest_fail() {
    let client = client().await;
    for name in SYNTH {
        let (data, requests) = fixture(name);
        let cfg = Model::new(&data).unwrap().w.cfg;
        let (ident, plain_claim) = &requests[0];
        let claim = in_mode_checked(plain_claim);
        let values = hints(&claim, &data).unwrap();
        let (p, d) = (claim.prompt.len(), cfg.n_embd);
        // One value of each kind of product, by its place in the order of the hints (SPEC-0002,
        // section 8): the first call covers p - 1 positions.
        let attn = (p - 1) * 3 * d;
        let tri = (p - 1) * p / 2;
        let head_block = tri + (p - 1) * cfg.d_head();
        let after_heads = attn + cfg.n_head * head_block;
        let proj = (p - 1) * d;
        let fc = (p - 1) * cfg.d_mlp;
        let places = [
            ("product 1, first value", 0),
            ("product 1, last value of the call", attn - 1),
            ("product 2, a score", attn + tri - 1),
            ("product 3, a mix value", attn + tri),
            ("product 4", after_heads + 1),
            ("product 5", after_heads + proj + fc / 2),
            ("product 6", after_heads + proj + fc + 2),
            ("the last value", values.len() - 1),
            ("the middle value", values.len() / 2),
        ];
        for (what, at) in places {
            for delta in [1, -1] {
                let mut wrong = values.clone();
                wrong[at] = wrong[at].wrapping_add(delta);
                let run = execute_checked(&client, &claim, &data, &wrong, true).await;
                assert_ne!(
                    run.exit_code(),
                    Some(0),
                    "{name} {ident}: {what} changed by {delta} and accepted"
                );
                // A guest that stopped has committed nothing.
                assert!(run.committed().is_empty(), "{name} {ident}: {what}");
                // The native run of the check rejects the same hints.
                assert!(
                    check_hints(&data, &claim, &wrong, digest::guest()).is_err(),
                    "{name} {ident}: {what}"
                );
            }
        }
        // A logit before requantisation (product 7): the last hint of the second call. Found
        // from the end: the third call adds the products of one position, without the head.
        let last_call = cfg.n_layer
            * (3 * d + d + cfg.d_mlp + d + cfg.n_head * (p + claim.reply.len() + cfg.d_head()));
        let mut wrong = values.clone();
        let at = values.len() - last_call - 1;
        wrong[at] = wrong[at].wrapping_add(1);
        let run = execute_checked(&client, &claim, &data, &wrong, true).await;
        assert_ne!(
            run.exit_code(),
            Some(0),
            "{name} {ident}: a product 7 value changed"
        );
        assert_eq!(
            check_hints(&data, &claim, &wrong, digest::guest()),
            Err(intgpt2_host::Rejected::Check(
                intgpt2_check::Failure::Check {
                    request: 0,
                    kind: intgpt2_model::Kind::Head,
                    block: cfg.n_layer,
                    head: 0,
                    position: p + claim.reply.len() - 2
                }
            ))
        );
        // The honest hints still pass with this client.
        let run = execute_checked(&client, &claim, &data, &values, true).await;
        assert_eq!(run.exit_code(), Some(0), "{name} {ident}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn hints_the_guest_must_refuse() {
    let client = client().await;
    let (data, requests) = fixture("synth-a");
    let claim = in_mode_checked(&requests[0].1);
    let values = hints(&claim, &data).unwrap();
    let bytes = intgpt2_check::hints_to_bytes(&values);
    let encoded = claim.encode();
    let run_with = |bytes: Vec<u8>| execute_raw_checked(&client, &encoded, &data, bytes, true);
    assert_eq!(run_with(bytes.clone()).await.exit_code(), Some(0));

    // One value too few, one too many, none; a number of bytes that is not a whole number of
    // values.
    assert_ne!(
        run_with(bytes[..bytes.len() - 4].to_vec())
            .await
            .exit_code(),
        Some(0)
    );
    let mut longer = bytes.clone();
    longer.extend_from_slice(&[0; 4]);
    assert_ne!(run_with(longer).await.exit_code(), Some(0));
    assert_ne!(run_with(Vec::new()).await.exit_code(), Some(0));
    assert_ne!(
        run_with(bytes[..bytes.len() - 1].to_vec())
            .await
            .exit_code(),
        Some(0)
    );

    // The hints of another request with the same numbers of tokens.
    let other = requests
        .iter()
        .map(|(_, c)| in_mode_checked(c))
        .find(|c| c.prompt.len() == claim.prompt.len() && c.prompt != claim.prompt)
        .unwrap();
    let other_values = hints(&other, &data).unwrap();
    assert_eq!(other_values.len(), values.len());
    let run = execute_checked(&client, &claim, &data, &other_values, true).await;
    assert_ne!(run.exit_code(), Some(0));

    // Honest hints, and a reply that is not the greedy reply: every check passes, because the
    // hints are the products of this prompt and this reply, and the arg-max rule refuses.
    let vocab = Model::new(&data).unwrap().w.cfg.vocab as u32;
    let mut wrong = claim.clone();
    wrong.reply[1] = (wrong.reply[1] + 1) % vocab;
    let wrong_values = hints(&wrong, &data).unwrap();
    let run = execute_checked(&client, &wrong, &data, &wrong_values, true).await;
    assert_ne!(run.exit_code(), Some(0));
    assert_eq!(
        check_hints(&data, &wrong, &wrong_values, digest::guest()),
        Err(intgpt2_host::Rejected::Reply(1))
    );

    // In mode plain a third input is not read: the claim decides, and the hints change nothing.
    let plain = &requests[0].1;
    let run = execute_raw_checked(&client, &plain.encode(), &data, bytes, true).await;
    check(&run, plain, &native(plain, &data).unwrap()).unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn the_cycle_tracker_accounts_for_mode_checked() {
    let client = client().await;
    let (data, requests) = fixture("synth-a");
    let claim = in_mode_checked(&requests[0].1);
    let cfg = Model::new(&data).unwrap().w.cfg;
    let values = hints(&claim, &data).unwrap();
    let run = execute_checked(&client, &claim, &data, &values, true).await;
    assert_eq!(run.exit_code(), Some(0));
    let regions = run.regions();
    let get = |name: &str| {
        *regions
            .get(name)
            .unwrap_or_else(|| panic!("no region {name}"))
    };

    // The product regions are entered as often as in mode plain: once per call of `Products`.
    let calls = 3u64;
    let (layers, heads) = (cfg.n_layer as u64, cfg.n_head as u64);
    let per_kind = [
        ("1-attn", calls * layers, layers),
        ("2-scores", calls * layers * heads, layers * heads),
        ("3-mix", calls * layers * heads, layers * heads),
        ("4-proj", calls * layers, layers),
        ("5-fc", calls * layers, layers),
        ("6-mlp-proj", calls * layers, layers),
        ("7-head", 1, 1),
    ];
    for (kind, product_calls, checks) in per_kind {
        assert_eq!(get(&format!("product-{kind}")).1, product_calls, "{kind}");
        // Every call takes its hints; the challenges of a check are derived once, at its first
        // call; and the pass over a weight matrix is made once per matrix, not once per call.
        assert_eq!(get(&format!("take-{kind}")).1, product_calls, "{kind}");
        assert_eq!(get(&format!("challenges-{kind}")).1, checks, "{kind}");
        let pass = regions.get(&format!("weight-pass-{kind}")).map(|v| v.1);
        if kind == "2-scores" || kind == "3-mix" {
            assert_eq!(pass, None, "{kind}");
        } else {
            assert_eq!(pass, Some(checks), "{kind}");
        }
        // The parts lie inside the product region.
        let parts: u64 = ["take", "challenges", "weight-pass"]
            .iter()
            .filter_map(|part| regions.get(&format!("{part}-{kind}")))
            .map(|v| v.0)
            .sum();
        assert!(parts < get(&format!("product-{kind}")).0, "{kind}");
    }
    for name in [
        "hash-hints",
        "derive-seed",
        "hash-weights",
        "load-weights",
        "forward",
    ] {
        assert_eq!(get(name).1, 1, "{name}");
    }

    // SHA-256 compressions: the weights file and the public values, as in mode plain; the message
    // of the seed; and two hashes of one block for every four entries of a challenge vector
    // (SPEC-0002, section 6). The hints and the logits go through SP1's Poseidon2 precompile since
    // milestone M7: for each, one call for the number of bytes and one for every six values or
    // part of six.
    let blocks = |bytes: u64| (bytes + 9).div_ceil(64);
    let (p, r) = (claim.prompt.len() as u64, claim.reply.len() as u64);
    let (d, f, v, dh) = (
        cfg.n_embd as u64,
        cfg.d_mlp as u64,
        cfg.vocab as u64,
        cfg.d_head() as u64,
    );
    let logits = r * v;
    let public_bytes = claim.encode().len() as u64 + 32;
    let seed_bytes = 16 + 32 + 4 + claim.semantics.len() as u64 + 4 + 4 * p + 4 + 4 * r + 32;
    let vector = |len: u64| 2 * len.div_ceil(4);
    let challenge_hashes = layers * (vector(3 * d) + vector(d) + vector(f) + vector(d))
        + vector(v)
        + layers * heads * (vector(p + r) + vector(dh));
    let want =
        blocks(data.len() as u64) + blocks(public_bytes) + blocks(seed_bytes) + challenge_hashes;
    assert_eq!(run.syscall("SHA_COMPRESS"), want);
    assert_eq!(run.syscall("SHA_EXTEND"), want);
    assert_eq!(
        run.syscall("POSEIDON2"),
        1 + (values.len() as u64).div_ceil(6) + 1 + logits.div_ceil(6)
    );
}
