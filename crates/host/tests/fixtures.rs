//! The host command on the synthetic models of `tests/fixtures/`: its output against what the NumPy
//! reference printed (`convert/intgpt2/synth.py`), the threaded products against the plain ones,
//! and the digests of the two tables.

use std::path::PathBuf;
use std::process::Command;

use intgpt2_host::{
    commitment, digest_i32, digests, greedy_replies, hex, parse_token_file, Threaded,
};
use intgpt2_model::{Direct, Weights};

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
