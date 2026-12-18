//! The tracked files against the records: the program file of `programs/` is the one `program.txt` records and
//! the one milestone M37's exit test ran (`research/runs/M37-general.md`), one program for every model of its two
//! templates, the rotated one in Gemma 3's and Llama 3's forms, with the challenges and the proofs of work of M33 and
//! the request laid out block by block (M37);
//! that run's, milestone M33's, milestone M30's, milestone M29's and milestone M28's `R` of GPT-2 124M's weights, made by streaming,
//! are the `R` of milestone M27's run (`research/runs/M27-h200.md`), which made the proof this verifier was first run
//! on; and the claim this
//! verifier expects for the tracked request is the claim of that run. No proof is needed. The request files are
//! read with the reader of `src/request.rs`.

use std::path::PathBuf;

use sha2::{Digest, Sha256};
use tensor_model_verifier::program::Program;
use tensor_model_verifier::request::{parse_digest, parse_request};
use tensor_model_verifier::{hex, Claim, SEMANTICS};

/// The crate lies two folders below the repository root.
fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap()
        .to_path_buf()
}

/// The value of `name=` in the one line of M27's record that starts with `RESULT what `.
fn recorded(what: &str, name: &str) -> String {
    recorded_in("research/runs/M27-h200.md", what, name)
}

/// The value of `name=` in the one line of the record `path` that starts with `RESULT what `.
fn recorded_in(path: &str, what: &str, name: &str) -> String {
    let text = std::fs::read_to_string(root().join(path)).unwrap();
    let start = format!("RESULT {what} ");
    let lines: Vec<&str> = text.lines().filter(|l| l.starts_with(&start)).collect();
    assert_eq!(lines.len(), 1, "one line {start:?} in the record");
    lines[0]
        .split(' ')
        .find_map(|field| field.strip_prefix(&format!("{name}=")))
        .unwrap_or_else(|| panic!("{name}= in {start:?}"))
        .to_string()
}

#[test]
fn the_tracked_program_file_is_the_recorded_program() {
    let program = Program::recorded();
    let bytes = std::fs::read(root().join("programs/tensor-model-guest")).unwrap();
    assert_eq!(bytes.len() as u64, program.elf_bytes);
    assert_eq!(hex(&Sha256::digest(&bytes)), program.elf_sha256);
}

#[test]
fn the_recorded_program_is_the_one_m37s_exit_test_ran() {
    let program = Program::recorded();
    let m37 = |name: &str| recorded_in("research/runs/M37-general.md", "model_program", name);
    assert_eq!(m37("bytes"), program.elf_bytes.to_string());
    assert_eq!(m37("sha256"), program.elf_sha256);
    assert_eq!(m37("vkey"), program.vkey_bytes32);
    assert_eq!((program.sp1.as_str(), program.circuit.as_str()), ("6.10.0", "v6.1.0"));
    // M33's, M30's, M29's, M28's and M27's runs ran other programs: those this file recorded before M37, M33, M30,
    // M29 and M28. M33's is the one M34 proved and the release v0.2.0 names.
    let m33 = recorded_in("research/runs/M33-general.md", "model_program", "vkey");
    let m30 = recorded_in("research/runs/M30-general.md", "model_program", "vkey");
    let m29 = recorded_in("research/runs/M29-general.md", "model_program", "vkey");
    let m28 = recorded_in("research/runs/M28-general.md", "model_program", "vkey");
    for (name, earlier) in [("M33", &m33), ("M30", &m30), ("M29", &m29), ("M28", &m28)] {
        assert_ne!(earlier, &program.vkey_bytes32, "{name}");
    }
    assert_ne!(m33, m30);
    assert_ne!(m30, m29);
    assert_ne!(m29, m28);
    assert_ne!(recorded("model_program", "vkey"), program.vkey_bytes32);
    assert_ne!(recorded("model_program", "vkey"), m28);
    assert_eq!(recorded("card_sp1_prove", "kind"), "compressed");
}

#[test]
fn r_by_streaming_is_m27s_r() {
    for path in [
        "research/runs/M28-general.md",
        "research/runs/M29-general.md",
        "research/runs/M30-general.md",
        "research/runs/M33-general.md",
        "research/runs/M37-general.md",
    ] {
        let run = |name: &str| recorded_in(path, "model_root", name);
        assert_eq!(run("R"), recorded("model_root", "R"), "{path}");
        assert_eq!(run("sha256"), recorded("model_root", "sha256"), "{path}");
        assert_eq!(run("streamed"), "yes", "{path}");
    }
}

#[test]
fn the_claim_of_m27s_run_is_the_tracked_request_on_r() {
    let text = std::fs::read_to_string(root().join("tests/requests/gpt2-512x512.txt")).unwrap();
    let request = parse_request(&text).unwrap();
    let r = parse_digest(&recorded("card_claim", "R")).unwrap();
    let claim = Claim::expected(r, &request).encode();
    assert_eq!(claim.len().to_string(), recorded("card_claim", "claim_bytes"));
    assert_eq!(hex(&Sha256::digest(&claim)), recorded("card_claim", "claim_sha256"));
    // The request names the commitment H that M27's laptop computed beside R from the weights file.
    assert_eq!(hex(&request.commitment), recorded("model_root", "sha256"));
    assert_eq!(recorded("model_root", "R"), recorded("card_claim", "R"));
    assert_eq!(recorded("model_root", "sizes"), "12,768,12,6,3072,50257,1024,22528,14");
}

#[test]
fn every_tracked_request_of_gpt2_reads() {
    let mut read = 0;
    for entry in std::fs::read_dir(root().join("tests/requests")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !name.starts_with("gpt2-") {
            continue;
        }
        let request = parse_request(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(request.semantics, SEMANTICS.as_bytes(), "{name}");
        assert!(!request.prompt.is_empty() && !request.reply.is_empty(), "{name}");
        read += 1;
    }
    assert!(read >= 3, "{read} request files of GPT-2");
}

#[test]
fn a_damaged_request_file_is_refused() {
    let good = "# a comment\ncommitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a\nsemantics intgpt2-v1\nprompt 1 2 3\nreply 4\n";
    let request = parse_request(good).unwrap();
    assert_eq!((request.prompt, request.reply), (vec![1, 2, 3], vec![4]));
    let line = |name: &str| good.lines().find(|l| l.starts_with(&format!("{name} "))).unwrap();
    for name in ["commitment", "semantics", "prompt", "reply"] {
        let without = good.replace(&format!("{}\n", line(name)), "");
        assert!(parse_request(&without).is_err(), "{name} missing");
        let twice = format!("{good}{}\n", line(name));
        assert!(parse_request(&twice).is_err(), "{name} twice");
    }
    for bad in [
        good.replace("reply 4", "reply 4x"),
        good.replace("prompt 1 2 3", "prompt 1  2 3"),
        good.replace("reply 4", "reply 4294967296"),
        good.replace("commitment 9", "commitment "),
        format!("{good}other 1\n"),
    ] {
        assert!(parse_request(&bad).is_err(), "{bad}");
    }
    assert!(parse_digest(&"0".repeat(63)).is_none());
    assert!(parse_digest(&"g".repeat(64)).is_none());
}
