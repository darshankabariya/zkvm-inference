//! The native commands of `intgpt2-sp1`, on the synthetic model `synth-a`: `check`, `tamper
//! --native` and `sweep`. They run no guest. They were `intgpt2 check`, `intgpt2 tamper` and
//! `intgpt2 sweep` (`crates/host`) until milestone M7, and moved here with the digest of the hints,
//! SP1's Poseidon2, which the top-level workspace cannot compute; these tests were in
//! `crates/host/tests/checked.rs` and `crates/host/tests/tamper.rs` before, and their lines are the
//! same but for the line `hints digest` that `check` prints now.
//!
//! No security claim: a case or a changed hint that is refused shows that this change was refused.

use std::path::PathBuf;
use std::process::Command;

use intgpt2_claim::{Claim, MODE_CHECKED};
use intgpt2_host::tamper::SWEEP_SEED;
use intgpt2_host::{commitment, format_request_file};
use intgpt2_model::SEMANTICS_ID;
use intgpt2_sp1::digest::synthetic_requests;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A request of synth-a, written to a request file in a folder of its own.
fn request_file(ident: &str, tag: &str) -> (PathBuf, PathBuf) {
    let (data, requests) = synthetic_requests(&root().join("tests/fixtures"), "synth-a").unwrap();
    let (_, prompt, reply) = requests.iter().find(|(id, _, _)| id == ident).unwrap();
    let claim = Claim {
        mode: MODE_CHECKED,
        commitment: commitment(&data),
        semantics: SEMANTICS_ID.as_bytes().to_vec(),
        prompt: prompt.clone(),
        reply: reply.clone(),
    };
    let dir = std::env::temp_dir().join(format!("intgpt2-sp1-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let request = dir.join("request.txt");
    std::fs::write(&request, format_request_file(&[], &claim)).unwrap();
    (dir, request)
}

fn run(args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_intgpt2-sp1"))
        .args(args)
        .output()
        .unwrap();
    (out.status.success(), String::from_utf8(out.stdout).unwrap())
}

#[test]
fn the_check_command() {
    let weights = root().join("tests/fixtures/synth-a.bin");
    let w = weights.to_str().unwrap();
    let (dir, request) = request_file("s3", "check");
    let hints = dir.join("hints.bin");
    let (r, h) = (request.to_str().unwrap(), hints.to_str().unwrap());
    let int = root().join("target/release/intgpt2");
    // The hints, from the native command of crates/host if it is built, else from the library.
    let bytes = if int.exists() {
        let out = Command::new(&int)
            .args(["witness", "--weights", w, "--request", r, "--out", h])
            .output()
            .unwrap();
        assert!(out.status.success());
        std::fs::read(&hints).unwrap()
    } else {
        let text = std::fs::read_to_string(&request).unwrap();
        let claim = intgpt2_host::parse_request_file(&text).unwrap();
        let data = std::fs::read(&weights).unwrap();
        let w = intgpt2_host::witness(
            &data,
            &claim.prompt,
            &claim.reply,
            &mut intgpt2_model::Direct,
        )
        .unwrap();
        let bytes = intgpt2_check::hints_to_bytes(&w.hints);
        std::fs::write(&hints, &bytes).unwrap();
        bytes
    };
    let recorded =
        std::fs::read_to_string(root().join("tests/fixtures/synth-a.hints.txt")).unwrap();
    // `hints ID values N sha256 H seed S digest D`.
    let line: Vec<&str> = recorded
        .lines()
        .find(|l| l.starts_with("hints s3 "))
        .unwrap()
        .split(' ')
        .collect();
    assert_eq!(bytes.len(), 4 * line[3].parse::<usize>().unwrap());

    let (ok, out) = run(&["check", "--weights", w, "--request", r, "--hints", h]);
    assert!(ok, "{out}");
    assert!(out.contains(&format!(
        "hints values {} bytes {} sha256 {}\n",
        line[3],
        bytes.len(),
        line[5]
    )));
    assert!(
        out.contains(&format!("hints digest {}\n", line[9])),
        "{out}"
    );
    assert!(out.contains(&format!("seed {}\n", line[7])), "{out}");
    assert!(out.contains("\nCHECKED hints="));
    assert!(out.contains("\nACCEPTED: "));

    // One byte of the hints changed: the command fails and does not print ACCEPTED.
    let mut changed = bytes.clone();
    changed[bytes.len() / 2] ^= 1;
    std::fs::write(&hints, &changed).unwrap();
    let (ok, out) = run(&["check", "--weights", w, "--request", r, "--hints", h]);
    assert!(!ok);
    assert!(!out.contains("ACCEPTED"));
    // A file that is not a whole number of values.
    std::fs::write(&hints, &bytes[..bytes.len() - 1]).unwrap();
    let (ok, _) = run(&["check", "--weights", w, "--request", r, "--hints", h]);
    assert!(!ok);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_tamper_native_and_sweep_commands() {
    let weights = root().join("tests/fixtures/synth-a.bin");
    let (dir, request) = request_file("s0", "tamper");
    let (w, r) = (weights.to_str().unwrap(), request.to_str().unwrap());

    let (ok, out) = run(&["tamper", "--weights", w, "--request", r, "--native"]);
    assert!(ok, "{out}");
    assert!(
        out.contains("\nNATIVE cases=29 passed=29 failed=0\n"),
        "{out}"
    );
    assert_eq!(out.matches("\nNATIVE ").count(), 30, "{out}");
    assert!(!out.contains("FAIL"), "{out}");
    let (ok, _) = run(&[
        "tamper",
        "--weights",
        w,
        "--request",
        r,
        "--native",
        "--only",
        "control",
    ]);
    assert!(!ok);

    let (ok, out) = run(&["sweep", "--weights", w, "--request", r, "--sample", "40"]);
    assert!(ok, "{out}");
    assert!(
        out.contains("\nSWEEP total tried=160 rejected_by_the_expected_check=160 otherwise=0\n"),
        "{out}"
    );
    assert!(out.contains(&format!("seed {SWEEP_SEED}\n")), "{out}");
    // The same seed gives the same sweep; another seed is said so.
    let (_, again) = run(&["sweep", "--weights", w, "--request", r, "--sample", "40"]);
    assert_eq!(out, again);
    let (ok, other) = run(&[
        "sweep",
        "--weights",
        w,
        "--request",
        r,
        "--sample",
        "40",
        "--seed",
        "5",
    ]);
    assert!(ok && other.contains("seed 5\n") && other != out, "{other}");
    // A sample of each kind of product.
    let (ok, out) = run(&["sweep", "--weights", w, "--request", r, "--per-kind", "5"]);
    assert!(ok, "{out}");
    assert!(
        out.contains("\nSWEEP tried per kind of product: product_1=20 product_2=20 product_3=20 product_4=20 product_5=20 product_6=20 product_7=20\n"),
        "{out}"
    );
    assert!(
        out.contains("\nSWEEP total tried=140 rejected_by_the_expected_check=140 otherwise=0\n"),
        "{out}"
    );
    // None of --all, --sample and --per-kind, or two of them: refused.
    let (ok, _) = run(&["sweep", "--weights", w, "--request", r]);
    assert!(!ok);
    let (ok, _) = run(&[
        "sweep",
        "--weights",
        w,
        "--request",
        r,
        "--all",
        "--sample",
        "3",
    ]);
    assert!(!ok);
    std::fs::remove_dir_all(&dir).unwrap();
}
