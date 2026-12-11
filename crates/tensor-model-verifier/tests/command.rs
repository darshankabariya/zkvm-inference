//! The command `tensor-model-verify`: what it prints last and the code it exits with, and the description it
//! expects. No prover is needed: the proof is a forged one (`tests/common`) and must be refused. That the command
//! of the commit that recorded M27's program accepts M27's proof is shown by `scripts/verify-release-b.sh`, run
//! there.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{bytes, claim, forged, public_values, request, R};
use sha2::{Digest, Sha256};
use tensor_model_verifier::{hex, GPT2_DESCRIPTION};
use tensor_model_verifier::program::{Program, PROGRAM_FILE};

/// A folder with a forged proof of the claim of `tests/common` and the request of that claim.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let file = forged(&Program::recorded(), &public_values(&claim()));
    std::fs::write(folder.join("forged.proof"), bytes(&file)).unwrap();
    let words = |ids: &[u32]| ids.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
    let q = request();
    let text = format!(
        "# made for a test\ncommitment {}\nsemantics intgpt2-v1\nprompt {}\nreply {}\n",
        hex(&q.commitment),
        words(&q.prompt),
        words(&q.reply)
    );
    std::fs::write(folder.join("request.txt"), text).unwrap();
    folder
}

/// Runs the command; its whole output.
fn output(folder: &Path, args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_tensor-model-verify"))
        .current_dir(folder)
        .args(args)
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap()
}

/// Runs the command; its exit code, the last line of its output and its standard error.
fn run(folder: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_tensor-model-verify"))
        .current_dir(folder)
        .args(args)
        .output()
        .unwrap();
    let stdout = String::from_utf8(out.stdout).unwrap();
    (
        out.status.code().unwrap(),
        stdout.lines().last().unwrap_or("").to_string(),
        String::from_utf8(out.stderr).unwrap(),
    )
}

#[test]
fn program_prints_the_tracked_file() {
    let out = Command::new(env!("CARGO_BIN_EXE_tensor-model-verify"))
        .arg("program")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), PROGRAM_FILE);
}

#[test]
fn a_forged_proof_is_refused_with_exit_code_1() {
    let f = folder("forged");
    let r = hex(&R);
    let (code, last, _) = run(&f, &["--proof", "forged.proof", "--request", "request.txt", "--root", &r]);
    assert_eq!(code, 1, "{last}");
    assert!(last.starts_with("REFUSED proof: SP1's verifier rejects the proof"), "{last}");
    // Bytes that are no proof file.
    std::fs::write(f.join("junk.proof"), b"no proof").unwrap();
    let (code, last, _) = run(&f, &["--proof", "junk.proof", "--request", "request.txt", "--root", &r]);
    assert_eq!(code, 1, "{last}");
    assert!(last.starts_with("REFUSED file: not a proof file"), "{last}");
}

#[test]
fn it_expects_gpt2s_description_or_the_one_given() {
    let f = folder("description");
    let r = hex(&R);
    let base = ["--proof", "forged.proof", "--request", "request.txt", "--root", &r];
    let said = output(&f, &base);
    let line = format!("expected description: GPT-2 124M's, descriptions/gpt2-124m.txt (built in), sha256 {GPT2_DESCRIPTION}");
    assert!(said.lines().any(|l| l == line), "{said}");
    let text = b"format 1\n# not a model: a test's file\n";
    std::fs::write(f.join("other.txt"), text).unwrap();
    let said = output(&f, &[&base[..], &["--description", "other.txt"]].concat());
    let line = format!("expected description: the file other.txt, {} bytes, sha256 {}", text.len(), hex(&Sha256::digest(text)));
    assert!(said.lines().any(|l| l == line), "{said}");
}

#[test]
fn what_it_cannot_start_with_exits_with_code_2() {
    let f = folder("start");
    let r = hex(&R);
    let cases: Vec<Vec<&str>> = vec![
        vec![],
        vec!["--proof"],
        vec!["--proof", "forged.proof", "--request", "request.txt"],
        vec!["--proof", "forged.proof", "--root", &r],
        vec!["--request", "request.txt", "--root", &r],
        vec!["--proof", "forged.proof", "--request", "request.txt", "--root", "abc"],
        vec!["--proof", "forged.proof", "--request", "request.txt", "--root", &r, "--other", "1"],
        vec!["--proof", "forged.proof", "--proof", "forged.proof", "--request", "request.txt", "--root", &r],
        vec!["--proof", "none.proof", "--request", "request.txt", "--root", &r],
        vec!["--proof", "forged.proof", "--request", "none.txt", "--root", &r],
        vec!["--proof", "forged.proof", "--request", "request.txt", "--root", &r, "--description", "none.txt"],
        vec!["--proof", "forged.proof", "--request", "request.txt", "--root", &r, "--description"],
        vec!["--proof", "forged.proof", "--request", "request.txt", "--root", &r, "--description", "request.txt", "--description", "request.txt"],
        vec!["program", "again"],
    ];
    for args in cases {
        let (code, last, err) = run(&f, &args);
        assert_eq!(code, 2, "{args:?}: {last} {err}");
        assert!(!err.is_empty(), "{args:?}");
    }
}
