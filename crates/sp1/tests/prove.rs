//! The command `intgpt2-sp1 prove`, without proving: with SP1's mock prover, which runs the
//! executor and makes no proof.
//!
//! **A mock proof is no proof.** SP1's mock client accepts every mock core or compressed proof
//! without looking at it (`crates/sdk/src/mock/mod.rs` at release 6.10.0), so nothing here tests
//! verification. What is tested is what the command does around a prover: which inputs it refuses
//! to prove, what it writes and what it prints; and that the verifier refuses a mock proof. Real
//! proofs were made and verified by `scripts/m5-exit-test.sh`, at commit `cc8f146`
//! (removed from `main` on 14 Dec 2026).

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use intgpt2_claim::MODE_CHECKED;
use intgpt2_host::{format_request_file, make_request, parse_token_file, Threaded};
use intgpt2_sp1::hints;
use intgpt2_verifier::program::Program;
use intgpt2_verifier::{compare, read, verify, Refusal};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// A folder of this test's own, with the request of 4 + 5 tokens on `synth-c` and its hints.
struct Setup {
    folder: PathBuf,
    weights: PathBuf,
    claim: intgpt2_claim::Claim,
}

impl Setup {
    fn new(name: &str) -> Self {
        let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir_all(&folder).unwrap();
        let weights = root().join("tests/fixtures/synth-c.bin");
        let data = std::fs::read(&weights).unwrap();
        let tokens =
            std::fs::read_to_string(root().join("tests/fixtures/synth-c.tokens.txt")).unwrap();
        let sequence = &parse_token_file(&tokens).unwrap()[0].1;
        let mut claim = make_request(&data, sequence, 4, 5, &mut Threaded::new()).unwrap();
        claim.mode = MODE_CHECKED;
        std::fs::write(folder.join("request.txt"), format_request_file(&[], &claim)).unwrap();
        let values = hints(&claim, &data).unwrap();
        std::fs::write(
            folder.join("hints.bin"),
            intgpt2_check::hints_to_bytes(&values),
        )
        .unwrap();
        let _ = std::fs::remove_file(folder.join("out.proof"));
        Setup {
            folder,
            weights,
            claim,
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.folder.join(name)
    }

    fn prove(&self, more: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_intgpt2-sp1"))
            .arg("prove")
            .arg("--weights")
            .arg(&self.weights)
            .arg("--request")
            .arg(self.path("request.txt"))
            .arg("--hints")
            .arg(self.path("hints.bin"))
            .arg("--proof")
            .arg(self.path("out.proof"))
            .args(more)
            .output()
            .unwrap()
    }
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn the_command_writes_a_proof_file_and_one_result_line() {
    let setup = Setup::new("prove-result");
    let out = setup.prove(&["--prover", "mock", "--count"]);
    let (stdout, stderr) = (text(&out.stdout), text(&out.stderr));
    assert!(out.status.success(), "{stdout}{stderr}");
    let results: Vec<&str> = stdout
        .lines()
        .filter(|l| l.starts_with("RESULT "))
        .collect();
    assert_eq!(results.len(), 1, "{stdout}");
    let recorded = Program::recorded();
    for field in [
        "RESULT prove prover=mock kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=",
        " gas=",
        " client_s=",
        " setup_s=",
        " prove_s=",
        " sp1_verify_s=",
        " peak_rss_bytes=",
        " gpu_server_peak_rss_bytes=",
        " proof_bytes=",
        " public_values_bytes=134 ",
        &format!(" vkey={}", recorded.vkey_bytes32),
    ] {
        assert!(results[0].contains(field), "{field:?} in {}", results[0]);
    }
    // A mock proof is announced as what it is, also in the line about its file.
    assert!(stdout.contains("A mock proof is no proof"), "{stdout}");
    let file_line = stdout
        .lines()
        .find(|l| l.starts_with("proof file: "))
        .unwrap();
    assert!(
        file_line.contains(", a mock of a compressed proof, which is no proof, "),
        "{file_line}"
    );
    assert!(
        stdout.contains("no other process is in this figure"),
        "{stdout}"
    );

    // The file reads as a proof file of the recorded circuit version, its public values are the
    // claim and a digest, and the verifier refuses it: it holds no proof.
    let bytes = std::fs::read(setup.path("out.proof")).unwrap();
    let file = read(&bytes).unwrap();
    assert_eq!(file.sp1_version, recorded.circuit);
    assert!(compare(file.public_values.as_slice(), &setup.claim).is_ok());
    assert_eq!(
        verify(&bytes, &recorded, &setup.claim).unwrap_err(),
        Refusal::Shape { found: 0 }
    );
}

#[test]
fn without_count_the_line_says_that_the_cycles_were_not_counted() {
    let setup = Setup::new("prove-not-counted");
    let out = setup.prove(&["--prover", "mock", "--kind", "core"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}");
    assert!(
        stdout.contains("kind=core mode=checked prompt=4 reply=5"),
        "{stdout}"
    );
    assert!(
        stdout.contains(" cycles=not-counted gas=not-counted "),
        "{stdout}"
    );
}

#[test]
fn hints_that_the_native_check_rejects_are_not_proved() {
    let setup = Setup::new("prove-wrong-hint");
    let honest = std::fs::read(setup.path("hints.bin")).unwrap();
    // One value changed; one value short; not a whole number of values.
    let mut changed = honest.clone();
    changed[0] ^= 1;
    for (hints, why) in [
        (&changed[..], "REJECTED natively"),
        (&honest[..honest.len() - 4], "REJECTED natively"),
        (&honest[..honest.len() - 1], "not a multiple of four"),
    ] {
        std::fs::write(setup.path("hints.bin"), hints).unwrap();
        let out = setup.prove(&["--prover", "mock"]);
        let stderr = text(&out.stderr);
        assert!(!out.status.success(), "{stderr}");
        assert!(stderr.contains(why), "{stderr}");
        assert!(
            !setup.path("out.proof").exists(),
            "a proof file was written"
        );
        assert!(
            !text(&out.stdout).contains("RESULT"),
            "{}",
            text(&out.stdout)
        );
    }
    // Asked to, the command does not look at the hints; the guest stops and commits nothing.
    std::fs::write(setup.path("hints.bin"), &changed).unwrap();
    let out = setup.prove(&["--prover", "mock", "--unchecked"]);
    let stdout = text(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", text(&out.stderr));
    assert!(stdout.contains("NOTE: --unchecked"), "{stdout}");
    assert!(stdout.contains(" public_values_bytes=0 "), "{stdout}");
}

#[test]
fn a_request_about_other_weights_is_not_proved() {
    let setup = Setup::new("prove-other-weights");
    let request = std::fs::read_to_string(setup.path("request.txt")).unwrap();
    let other = request.replace("commitment d", "commitment e");
    assert_ne!(request, other);
    std::fs::write(setup.path("request.txt"), other).unwrap();
    let out = setup.prove(&["--prover", "mock"]);
    let stderr = text(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.contains("the commitments differ"), "{stderr}");
    assert!(!setup.path("out.proof").exists());
}

#[cfg(not(feature = "cuda"))]
#[test]
fn a_build_without_the_cuda_prover_says_so() {
    let setup = Setup::new("prove-no-cuda");
    let out = setup.prove(&["--prover", "cuda"]);
    let stderr = text(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(
        stderr.contains("build crates/sp1 with --features cuda"),
        "{stderr}"
    );
    assert!(!setup.path("out.proof").exists());
}

#[test]
fn arguments_that_make_no_sense_are_refused() {
    let setup = Setup::new("prove-arguments");
    for more in [
        &["--prover", "network"][..],
        &["--prover"],
        &["--kind", "groth16"],
        &["--other"],
        &["--count", "--kind"],
    ] {
        let out = setup.prove(more);
        assert!(!out.status.success(), "{more:?}");
        assert!(text(&out.stderr).contains("usage"), "{}", text(&out.stderr));
    }
}
