//! The host side of mode checked on the synthetic models of `tests/fixtures/`: the witness writes
//! the hints the NumPy reference gives (`tests/fixtures/NAME.hints.txt`, made by
//! `convert/intgpt2/checkvec.py`), on one thread and on several; the native run of the check
//! accepts them and rejects changed ones; and the command `witness`. The command `check` is
//! `intgpt2-sp1 check` since milestone M7, and `crates/sp1/tests/digest.rs` tests it; the native
//! check takes the digest of the hints from `tests/vectors/digests.txt` here (`common::Recorded`).

mod common;

use std::path::PathBuf;
use std::process::Command;

use intgpt2_check::Failure;
use intgpt2_claim::{Claim, MODE_CHECKED};
use intgpt2_host::{
    check_hints, commitment, hex, hints_line, parse_token_file, reference, witness, Rejected,
    Threaded,
};
use intgpt2_model::{Direct, Kind, SEMANTICS_ID};

use common::Recorded;

const SYNTH: [&str; 3] = ["synth-a", "synth-b", "synth-c"];
// As in convert/intgpt2/synth.py.
const GREEDY_PROMPT: usize = 4;

fn path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn text(rel: &str) -> String {
    std::fs::read_to_string(path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The weights file of a synthetic model and, for every sequence, the claim in mode checked made
/// of its first four tokens and its recorded greedy reply.
fn fixture(name: &str) -> (Vec<u8>, Vec<(String, Claim)>) {
    let data = std::fs::read(path(&format!("tests/fixtures/{name}.bin"))).unwrap();
    let sequences = parse_token_file(&text(&format!("tests/fixtures/{name}.tokens.txt"))).unwrap();
    let mut claims = Vec::new();
    for line in text(&format!("tests/fixtures/{name}.greedy.txt")).lines() {
        let words: Vec<&str> = line.split(' ').collect();
        if words[0] != "greedy" {
            continue;
        }
        let (_, ids) = sequences.iter().find(|(id, _)| id == words[1]).unwrap();
        claims.push((
            words[1].to_string(),
            Claim {
                mode: MODE_CHECKED,
                commitment: commitment(&data),
                semantics: SEMANTICS_ID.as_bytes().to_vec(),
                prompt: ids[..ids.len().min(GREEDY_PROMPT)].to_vec(),
                reply: words[2..].iter().map(|w| w.parse().unwrap()).collect(),
            },
        ));
    }
    (data, claims)
}

/// Threads even for the smallest product.
fn eager() -> Threaded {
    Threaded {
        threads: 3,
        min_work: 0,
    }
}

#[test]
fn the_witness_writes_the_hints_of_the_numpy_reference() {
    for name in SYNTH {
        let (data, claims) = fixture(name);
        let recorded = text(&format!("tests/fixtures/{name}.hints.txt"));
        let recorded: Vec<&str> = recorded.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(recorded.len(), claims.len(), "{name}");
        for ((ident, claim), line) in claims.iter().zip(recorded) {
            let w = witness(&data, &claim.prompt, &claim.reply, &mut Direct).unwrap();
            let threaded = witness(&data, &claim.prompt, &claim.reply, &mut eager()).unwrap();
            assert_eq!(w, threaded, "{name} {ident}");
            // `hints ID values N sha256 D seed S`, against `hints values N bytes B sha256 D`.
            let words: Vec<&str> = line.split(' ').collect();
            assert_eq!(words[1], ident);
            assert_eq!(
                hints_line(&w.hints),
                format!(
                    "hints values {} bytes {} sha256 {}",
                    words[3],
                    4 * w.hints.len(),
                    words[5]
                ),
                "{name} {ident}"
            );
            // The witness and the native reference, which makes one call with the head at every
            // position, agree on the logits and on the reply.
            let native = reference(&data, &claim.prompt, &claim.reply, &mut Direct).unwrap();
            assert_eq!(w.logits_digest, native.logits_digest, "{name} {ident}");
            assert_eq!(w.top, native.top, "{name} {ident}");
            assert_eq!(w.top, claim.reply, "{name} {ident}");

            let run = check_hints(&data, claim, &w.hints, &Recorded::load()).unwrap();
            assert_eq!(hex(&run.seed), words[7], "{name} {ident}");
            assert_eq!(hex(&run.hints_digest), words[9], "{name} {ident}");
            assert_eq!(run.logits_digest, native.logits_digest, "{name} {ident}");
            assert_eq!(run.stats.hints, w.hints.len() as u64);
        }
    }
}

#[test]
fn the_native_check_rejects_what_the_guest_must_reject() {
    let (data, claims) = fixture("synth-b");
    let (_, claim) = &claims[0];
    let w = witness(&data, &claim.prompt, &claim.reply, &mut Direct).unwrap();
    let digest = Recorded::load();
    assert!(check_hints(&data, claim, &w.hints, &digest).is_ok());

    // A changed hint: the check of its product fails.
    let mut wrong = w.hints.clone();
    wrong[7] += 1;
    assert_eq!(
        check_hints(&data, claim, &wrong, &digest),
        Err(Rejected::Check(Failure::Check {
            request: 0,
            kind: Kind::Attn,
            block: 0,
            head: 0,
            position: 0
        }))
    );
    // Hints of another length.
    assert!(matches!(
        check_hints(&data, claim, &w.hints[1..], &digest),
        Err(Rejected::Check(Failure::Length { .. }))
    ));
    // Another commitment, another semantics identifier, a weights file that is not valid.
    let mut other = claim.clone();
    other.commitment[0] ^= 1;
    assert!(matches!(
        check_hints(&data, &other, &w.hints, &digest),
        Err(Rejected::Input(_))
    ));
    let mut other = claim.clone();
    other.semantics = b"intgpt2-v0".to_vec();
    assert!(matches!(
        check_hints(&data, &other, &w.hints, &digest),
        Err(Rejected::Input(_))
    ));
    // A reply that is not the greedy reply, with the honest hints of that reply: every check
    // passes and the arg-max rule refuses, at the first token that differs.
    let mut other = claim.clone();
    other.reply[2] = (other.reply[2] + 1) % 48;
    let hints = witness(&data, &other.prompt, &other.reply, &mut Direct)
        .unwrap()
        .hints;
    assert_eq!(
        check_hints(&data, &other, &hints, &digest),
        Err(Rejected::Reply(2))
    );
}

#[test]
fn the_witness_command_and_where_check_went() {
    let bin = env!("CARGO_BIN_EXE_intgpt2");
    let weights = path("tests/fixtures/synth-a.bin");
    let w = weights.to_str().unwrap();
    let (_, claims) = fixture("synth-a");
    let (_, claim) = claims.iter().find(|(id, _)| id == "s3").unwrap();
    let dir = std::env::temp_dir().join(format!("intgpt2-checked-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let request = dir.join("request.txt");
    std::fs::write(&request, intgpt2_host::format_request_file(&[], claim)).unwrap();
    let hints = dir.join("hints.bin");
    let run = |args: &[&str]| {
        let out = Command::new(bin).args(args).output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };
    let (r, h) = (request.to_str().unwrap(), hints.to_str().unwrap());

    let (ok, out) = run(&["witness", "--weights", w, "--request", r, "--out", h]);
    assert!(ok, "{out}");
    let recorded = text("tests/fixtures/synth-a.hints.txt");
    let line: Vec<&str> = recorded
        .lines()
        .find(|l| l.starts_with("hints s3 "))
        .unwrap()
        .split(' ')
        .collect();
    let bytes = std::fs::read(&hints).unwrap();
    assert_eq!(bytes.len(), 4 * line[3].parse::<usize>().unwrap());
    assert!(out.contains(&format!(
        "hints values {} bytes {} sha256 {}\n",
        line[3],
        bytes.len(),
        line[5]
    )));
    assert!(out.contains("reply is the greedy reply: yes\n"));

    // `check` needs the digest of the hints, SP1's Poseidon2, and moved to intgpt2-sp1 at
    // milestone M7: the command says so and fails.
    let out = Command::new(bin)
        .args(["check", "--weights", w, "--request", r, "--hints", h])
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8(out.stderr)
        .unwrap()
        .contains("intgpt2-sp1 check"));
    std::fs::remove_dir_all(&dir).unwrap();
}
