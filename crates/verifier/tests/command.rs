//! The command `intgpt2-verify`: what it prints last and the code it exits with. No prover is
//! needed: the proof is a forged one (`tests/common`) and must be refused. That the command accepts
//! a real proof was shown by `scripts/m5-exit-test.sh`, at commit `cc8f146`
//! (removed from `main` on 14 Dec 2026).

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::{bytes, claim, forged, public_values};
use intgpt2_verifier::hex;
use intgpt2_verifier::program::{Program, PROGRAM_FILE};

/// A folder with a forged proof of the claim of `tests/common` and the request of that claim.
fn folder(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::create_dir_all(&folder).unwrap();
    let claim = claim();
    let file = forged(&Program::recorded(), &public_values(&claim));
    std::fs::write(folder.join("forged.proof"), bytes(&file)).unwrap();
    let words = |ids: &[u32]| ids.iter().map(u32::to_string).collect::<Vec<_>>().join(" ");
    let request = format!(
        "# made for a test\ncommitment {}\nsemantics intgpt2-v1\nprompt {}\nreply {}\n",
        hex(&claim.commitment),
        words(&claim.prompt),
        words(&claim.reply)
    );
    std::fs::write(folder.join("request.txt"), request).unwrap();
    folder
}

/// Runs the command; its exit code, the last line of its output and its standard error.
fn run(folder: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_intgpt2-verify"))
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
fn a_refusal_is_the_last_line_and_exit_code_1() {
    let folder = folder("command-refused");
    let commitment = hex(&claim().commitment);
    let honest = [
        "--proof",
        "forged.proof",
        "--request",
        "request.txt",
        "--commitment",
        &commitment,
    ];
    let (code, last, _) = run(&folder, &honest);
    assert_eq!(code, 1, "{last}");
    assert!(last.starts_with("REFUSED proof: "), "{last}");

    // What the caller passes contradicts the request file: refused before the proof is opened.
    let other = "00".repeat(32);
    let (code, last, _) = run(&folder, &[&honest[..4], &["--commitment", &other]].concat());
    assert_eq!(code, 1);
    assert!(last.starts_with("REFUSED request: "), "{last}");
    let (code, last, _) = run(
        &folder,
        &[&honest[..], &["--semantics", "intgpt2-v2"]].concat(),
    );
    assert_eq!(code, 1);
    assert!(last.starts_with("REFUSED request: "), "{last}");

    // A file that is no proof.
    std::fs::write(folder.join("junk.proof"), b"no proof").unwrap();
    let (code, last, _) = run(
        &folder,
        &[&["--proof", "junk.proof"], &honest[2..]].concat(),
    );
    assert_eq!(code, 1);
    assert!(last.starts_with("REFUSED file: "), "{last}");
}

#[test]
fn a_command_that_cannot_start_exits_with_2_and_verifies_nothing() {
    let folder = folder("command-usage");
    let commitment = hex(&claim().commitment);
    for args in [
        &[][..],
        &["--proof", "forged.proof"],
        // No commitment: the one in the request file is not taken for it.
        &["--proof", "forged.proof", "--request", "request.txt"],
        &[
            "--proof",
            "forged.proof",
            "--request",
            "request.txt",
            "--commitment",
            "12",
        ],
        &[
            "--proof",
            "none.proof",
            "--request",
            "request.txt",
            "--commitment",
            &commitment,
        ],
        &[
            "--proof",
            "forged.proof",
            "--request",
            "none.txt",
            "--commitment",
            &commitment,
        ],
        &[
            "--proof",
            "forged.proof",
            "--request",
            "request.txt",
            "--commitment",
            &commitment,
            "--mode",
            "fast",
        ],
        &["--other", "x"],
        &["--proof"],
    ] {
        let (code, last, stderr) = run(&folder, args);
        assert_eq!(code, 2, "{args:?}: {last}");
        assert!(!stderr.is_empty(), "{args:?}");
        assert!(!last.contains("VERIFIED"), "{args:?}: {last}");
    }
}

#[test]
fn the_command_prints_the_program_it_accepts_proofs_of() {
    let folder = folder("command-program");
    let out = Command::new(env!("CARGO_BIN_EXE_intgpt2-verify"))
        .current_dir(folder)
        .arg("program")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(String::from_utf8(out.stdout).unwrap(), PROGRAM_FILE);
}
