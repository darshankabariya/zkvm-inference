//! The host command on the synthetic models of `tests/fixtures/`: its output against what the NumPy
//! reference printed (`convert/intgpt2/synth.py`), the threaded products against the plain ones,
//! and the digests of the two tables.

use std::path::PathBuf;
use std::process::Command;

use intgpt2_claim::{Claim, MODE_PLAIN};
use intgpt2_host::{
    commitment, digest_i32, digests, format_request_file, greedy_replies, hex, make_request,
    parse_request_file, parse_token_file, reference, request_report, sha256_i32, Threaded,
};
use intgpt2_model::{Direct, Logits, Model, NoObserver, Weights, SEMANTICS_ID};

const SYNTH: [&str; 3] = ["synth-a", "synth-b", "synth-c"];
// As in convert/intgpt2/synth.py.
const GREEDY_PROMPT: usize = 4;
const GREEDY_NEW: usize = 5;

fn path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn text(rel: &str) -> String {
    std::fs::read_to_string(path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn fixture(name: &str) -> (Vec<u8>, Vec<(String, Vec<u32>)>) {
    let data = std::fs::read(path(&format!("tests/fixtures/{name}.bin"))).unwrap();
    let sequences = parse_token_file(&text(&format!("tests/fixtures/{name}.tokens.txt"))).unwrap();
    (data, sequences)
}

/// Threads even for the smallest product.
fn eager() -> Threaded {
    Threaded {
        threads: 3,
        min_work: 0,
    }
}

#[test]
fn digests_equal_the_numpy_reference() {
    for name in SYNTH {
        let (data, sequences) = fixture(name);
        let want = text(&format!("tests/fixtures/{name}.digests.txt"));
        assert_eq!(
            digests(&data, &sequences, true, &mut Direct).unwrap(),
            want,
            "{name}"
        );
        assert_eq!(
            digests(&data, &sequences, true, &mut eager()).unwrap(),
            want,
            "{name}, threaded"
        );
        assert!(want.starts_with(&format!("commitment {}\n", hex(&commitment(&data)))));
    }
}

#[test]
fn greedy_replies_equal_the_numpy_reference() {
    for name in SYNTH {
        let (data, sequences) = fixture(name);
        let short: Vec<_> = sequences
            .iter()
            .map(|(id, ids)| (id.clone(), ids[..ids.len().min(GREEDY_PROMPT)].to_vec()))
            .collect();
        let want = text(&format!("tests/fixtures/{name}.greedy.txt"));
        assert_eq!(
            greedy_replies(&data, &short, GREEDY_NEW, &mut Direct).unwrap(),
            want,
            "{name}"
        );
        assert_eq!(
            greedy_replies(&data, &short, GREEDY_NEW, &mut eager()).unwrap(),
            want,
            "{name}, threaded"
        );
    }
}

#[test]
fn the_command_prints_the_same() {
    let bin = env!("CARGO_BIN_EXE_intgpt2");
    let weights = path("tests/fixtures/synth-a.bin");
    let tokens = path("tests/fixtures/synth-a.tokens.txt");
    let run = |args: &[&str]| {
        let out = Command::new(bin).args(args).output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let (w, t) = (weights.to_str().unwrap(), tokens.to_str().unwrap());
    let (ok, out) = run(&["digests", "--weights", w, "--tokens", t, "--layers"]);
    assert!(ok);
    assert_eq!(out, text("tests/fixtures/synth-a.digests.txt"));
    let (ok, out) = run(&[
        "digests",
        "--weights",
        w,
        "--tokens",
        t,
        "--layers",
        "--threads",
        "1",
    ]);
    assert!(ok);
    assert_eq!(out, text("tests/fixtures/synth-a.digests.txt"));
    let (ok, out) = run(&["commit", "--weights", w]);
    assert!(ok);
    assert_eq!(
        out.trim(),
        hex(&commitment(&std::fs::read(&weights).unwrap()))
    );
    // A reply that needs more positions than the model has is an error, not a shorter reply.
    let (ok, _) = run(&["greedy", "--weights", w, "--tokens", t, "--new", "2"]);
    assert!(!ok);
    let (ok, _) = run(&["digests", "--weights", t, "--tokens", t]);
    assert!(!ok);
}

#[test]
fn table_digests() {
    // synth-a.bin holds the two real tables; tests/vectors/tables.txt has their digests.
    let (data, _) = fixture("synth-a");
    let w = Weights::parse(&data).unwrap();
    let mut seen = 0;
    for line in text("tests/vectors/tables.txt").lines() {
        let words: Vec<&str> = line.split(' ').collect();
        match words[0] {
            "exp_sha256" => assert_eq!(digest_i32(&w.exp), words[1]),
            "gelu_sha256" => assert_eq!(digest_i32(&w.gelu), words[1]),
            _ => continue,
        }
        seen += 1;
    }
    assert_eq!(seen, 2);
}

#[test]
fn commitment_is_sha256_of_the_file() {
    // SHA-256 of the empty string and of "abc" (FIPS 180-4 examples).
    assert_eq!(
        hex(&commitment(b"")),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        hex(&commitment(b"abc")),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(digest_i32(&[0x64636261]), hex(&commitment(b"abcd")));
}

#[test]
fn token_files() {
    let parsed = parse_token_file("# comment\n\na 1 2 3\nb 7\n").unwrap();
    assert_eq!(
        parsed,
        vec![("a".to_string(), vec![1, 2, 3]), ("b".to_string(), vec![7])]
    );
    assert!(parse_token_file("a 1 x\n").is_err());
    assert!(parse_token_file("a -1\n").is_err());
}

/// The requests the tests of milestone M2 use: for every sequence of a synthetic model, its first
/// `GREEDY_PROMPT` tokens as the prompt and the greedy reply recorded by the NumPy reference.
fn fixture_requests(name: &str) -> (Vec<u8>, Vec<(String, Claim)>) {
    let (data, sequences) = fixture(name);
    let greedy = text(&format!("tests/fixtures/{name}.greedy.txt"));
    let mut out = Vec::new();
    for line in greedy.lines().filter(|l| l.starts_with("greedy ")) {
        let words: Vec<&str> = line.split(' ').collect();
        let ident = words[1];
        let reply: Vec<u32> = words[2..].iter().map(|w| w.parse().unwrap()).collect();
        let (_, ids) = sequences.iter().find(|(id, _)| id == ident).unwrap();
        let claim = Claim {
            mode: MODE_PLAIN,
            commitment: commitment(&data),
            semantics: SEMANTICS_ID.as_bytes().to_vec(),
            prompt: ids[..ids.len().min(GREEDY_PROMPT)].to_vec(),
            reply,
        };
        out.push((ident.to_string(), claim));
    }
    assert_eq!(out.len(), sequences.len(), "{name}");
    (data, out)
}

#[test]
fn reference_of_a_request_equals_a_pass_position_by_position() {
    for name in SYNTH {
        let (data, requests) = fixture_requests(name);
        let model = Model::new(&data).unwrap();
        let vocab = model.w.cfg.vocab;
        for (ident, claim) in &requests {
            // Independent route: one position per call, the head at the last position only.
            let tokens: Vec<u32> = claim.prompt.iter().chain(&claim.reply).copied().collect();
            let (mut st, mut wanted) = (model.start(), Vec::new());
            for (t, tok) in tokens[..tokens.len() - 1].iter().enumerate() {
                let logits = model
                    .extend(&mut st, &[*tok], Logits::Last, &mut Direct, &mut NoObserver)
                    .unwrap();
                assert_eq!(logits.len(), vocab);
                if t + 1 >= claim.prompt.len() {
                    wanted.extend_from_slice(&logits);
                }
            }
            assert_eq!(wanted.len(), claim.reply.len() * vocab);
            for threaded in [false, true] {
                let got = if threaded {
                    reference(&data, &claim.prompt, &claim.reply, &mut eager())
                } else {
                    reference(&data, &claim.prompt, &claim.reply, &mut Direct)
                }
                .unwrap();
                assert_eq!(got.logits_digest, sha256_i32(&wanted), "{name} {ident}");
                assert_eq!(got.top, claim.reply, "{name} {ident}");
                assert!(got.accepts(&claim.reply));
                assert!(got.attention_zeros <= got.attention_weights);
                // Per block and head, position i has i + 1 weights.
                let t = tokens.len() as u64;
                let per_head = t * (t + 1) / 2;
                let heads = (model.w.cfg.n_layer * model.w.cfg.n_head) as u64;
                assert_eq!(got.attention_weights, heads * per_head, "{name} {ident}");
            }
        }
    }
}

#[test]
fn a_changed_reply_token_is_not_the_greedy_reply() {
    for name in SYNTH {
        let (data, requests) = fixture_requests(name);
        let vocab = Model::new(&data).unwrap().w.cfg.vocab as u32;
        for (ident, claim) in &requests {
            for at in 0..claim.reply.len() {
                let mut reply = claim.reply.clone();
                reply[at] = (reply[at] + 1) % vocab;
                let got = reference(&data, &claim.prompt, &reply, &mut Direct).unwrap();
                assert!(!got.accepts(&reply), "{name} {ident}, reply token {at}");
            }
        }
    }
}

#[test]
fn make_request_writes_the_recorded_greedy_reply() {
    for name in SYNTH {
        let (data, sequences) = fixture(name);
        let (_, requests) = fixture_requests(name);
        for ((ident, ids), (_, want)) in sequences.iter().zip(&requests) {
            let n = ids.len().min(GREEDY_PROMPT);
            let got = make_request(&data, ids, n, GREEDY_NEW, &mut Direct).unwrap();
            assert_eq!(&got, want, "{name} {ident}");
        }
        assert!(make_request(&data, &sequences[0].1, 0, GREEDY_NEW, &mut Direct).is_err());
        assert!(make_request(&data, &sequences[0].1, 4, 0, &mut Direct).is_err());
        assert!(make_request(&data, &sequences[0].1, 1000, 1, &mut Direct).is_err());
    }
}

#[test]
fn request_files() {
    let (data, requests) = fixture_requests("synth-a");
    let (_, claim) = &requests[0];
    let file = format_request_file(&["a comment".to_string()], claim);
    assert!(file.starts_with("# a comment\ncommitment "));
    assert_eq!(&parse_request_file(&file).unwrap(), claim);
    // The lines may come in any order; each must be there once.
    let mut lines: Vec<&str> = file.lines().collect();
    lines.reverse();
    assert_eq!(&parse_request_file(&lines.join("\n")).unwrap(), claim);
    for drop in ["commitment", "semantics", "prompt", "reply"] {
        let without: Vec<&str> = file.lines().filter(|l| !l.starts_with(drop)).collect();
        assert!(
            parse_request_file(&without.join("\n")).is_err(),
            "no {drop}"
        );
        let twice = format!(
            "{file}{}\n",
            file.lines().find(|l| l.starts_with(drop)).unwrap()
        );
        assert!(parse_request_file(&twice).is_err(), "{drop} twice");
    }
    assert!(parse_request_file(&file.replace("commitment ", "commitment 0")).is_err());
    assert!(parse_request_file(&file.replace("prompt ", "prompt x ")).is_err());
    assert!(parse_request_file(&format!("{file}other 1\n")).is_err());

    // The report names the weights file by its commitment and refuses another one.
    let (report, reference) = request_report(&data, claim, &mut Direct).unwrap();
    assert!(report.contains(&format!(
        "request prompt {} reply {} logits {} values ",
        claim.prompt.len(),
        claim.reply.len(),
        hex(&reference.logits_digest)
    )));
    assert!(report.contains("reply is the greedy reply: yes\n"));
    let mut other = claim.clone();
    other.commitment[0] ^= 1;
    assert!(request_report(&data, &other, &mut Direct).is_err());
    let mut other = claim.clone();
    other.semantics = b"intgpt2-v0".to_vec();
    assert!(request_report(&data, &other, &mut Direct).is_err());
}

#[test]
fn the_request_commands() {
    let bin = env!("CARGO_BIN_EXE_intgpt2");
    let weights = path("tests/fixtures/synth-a.bin");
    let tokens = path("tests/fixtures/synth-a.tokens.txt");
    let (w, t) = (weights.to_str().unwrap(), tokens.to_str().unwrap());
    let made = Command::new(bin)
        .args(["make-request", "--weights", w, "--tokens", t, "--id", "s3"])
        .args(["--prompt", "4", "--new", "5"])
        .output()
        .unwrap();
    assert!(made.status.success());
    let file = String::from_utf8(made.stdout).unwrap();
    let (_, requests) = fixture_requests("synth-a");
    let (_, want) = requests.iter().find(|(id, _)| id == "s3").unwrap();
    assert_eq!(&parse_request_file(&file).unwrap(), want);

    let dir = std::env::temp_dir().join(format!("intgpt2-request-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let good = dir.join("good.txt");
    std::fs::write(&good, &file).unwrap();
    let out = Command::new(bin)
        .args([
            "request",
            "--weights",
            w,
            "--request",
            good.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout)
        .unwrap()
        .contains("reply is the greedy reply: yes\n"));

    // A reply that is not the greedy reply: the report says so and the command fails.
    let mut wrong = want.clone();
    wrong.reply[2] ^= 1;
    let bad = dir.join("bad.txt");
    std::fs::write(&bad, format_request_file(&[], &wrong)).unwrap();
    let out = Command::new(bin)
        .args([
            "request",
            "--weights",
            w,
            "--request",
            bad.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8(out.stdout)
        .unwrap()
        .contains("reply is the greedy reply: NO\n"));
    std::fs::remove_dir_all(&dir).unwrap();
}
