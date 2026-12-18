//! `tensor card-session` (15 Dec 2026) against `tensor card-prove` and `tensor card-sp1-prove`, on synth-b
//! (`tests/fixtures/`, 3 layers) at 8 + 8 tokens, three requests, with the host's build of the card's passes and
//! SP1's CPU prover: each tensor proof and claim of the session is the same bytes as `card-prove`'s of the same
//! request, and each of the session's SP1 proofs and of `card-sp1-prove`'s is accepted by `card-sp1-verify`, with
//! the claim, `C` and the description's SHA-256 as its public values.
//!
//! It makes six of SP1's compressed proofs on the CPU, so it is ignored by default. Run it with
//! `cargo test --release --features card-host --test session -- --ignored`. On a laptop of 24 GB, SP1's default
//! workers ran out of memory; with `SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1
//! SP1_WORKER_NUM_SPLICING_WORKERS=1` it passed in 2,622 s, at 16.6 GB resident (15 Dec 2026).
//!
//! Milestone M38's second part (18 Dec 2026) adds the switch `CARD_MEMORY` to a session: one request of synth-b,
//! proved by `card-session` with the memory of M38, every block held and two (`the_session_holds_the_memory_of_m38`,
//! two of SP1's proofs, ignored as the first).
#![cfg(feature = "card-host")]

use std::path::Path;
use std::process::Command;

use intgpt2_model::{greedy, Direct, Model};
use sha2::{Digest as _, Sha256};
use tensor_host::hex;
use tensor_model::circuit::PIECE_MAX;
use tensor_model::desc::gpt2_text;
use tensor_model::gpt2::SEMANTICS;
use tensor_model_prove::witness::{prepare, sizes_of, RData};

const TENSOR: &str = env!("CARGO_BIN_EXE_tensor");

/// Runs `tensor` with `args` and the description `desc`; its standard output, or a panic with both outputs.
fn tensor(desc: &Path, args: &[&str]) -> String {
    tensor_with(desc, &[], args)
}

/// [`tensor`] with the variables `vars` set and `CARD_MEMORY` unset unless `vars` sets it.
fn tensor_with(desc: &Path, vars: &[(&str, &str)], args: &[&str]) -> String {
    let mut cmd = Command::new(TENSOR);
    cmd.args(args).env("DESCRIPTION", desc).env_remove("CARD_MEMORY");
    for (k, v) in vars {
        cmd.env(k, v);
    }
    let out = cmd.output().expect("tensor runs");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "tensor {args:?}: {}\n{stdout}\n{}", out.status, String::from_utf8_lossy(&out.stderr));
    stdout
}

/// The value of `field=` on the lines of `stdout` that start with `RESULT line `, in order.
fn fields(stdout: &str, line: &str, field: &str) -> Vec<String> {
    let head = format!("RESULT {line} ");
    stdout
        .lines()
        .filter(|l| l.starts_with(&head))
        .filter_map(|l| l.split_whitespace().find_map(|w| w.strip_prefix(&format!("{field}=")).map(str::to_string)))
        .collect()
}

/// What the tests use: synth-b's weights file and description in a folder of their own, `n` requests of 8 + 8 tokens
/// with the integer model's greedy replies, the smallest piece at which their lookups have their arguments, and `R`
/// saved beside the file, as the adapter's commit leaves it.
struct Fixture {
    dir: std::path::PathBuf,
    weights: String,
    desc: std::path::PathBuf,
    requests: Vec<String>,
    piece: String,
}

fn fixture(n: usize, tag: &str) -> Fixture {
    let fixture = format!("{}/../../tests/fixtures/synth-b.bin", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&fixture).unwrap_or_else(|e| panic!("{fixture}: {e}"));
    let model = Model::new(&bytes).expect("a valid fixture");
    let vocab = model.w.cfg.vocab;
    let text = gpt2_text("synthetic", &sizes_of(&model.w.cfg).expect("sizes"));
    let dir = std::env::temp_dir().join(format!("tensor-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    let (weights, desc) = (dir.join("synth-b.bin"), dir.join("synthetic.txt"));
    std::fs::write(&weights, &bytes).expect("the weights file");
    std::fs::write(&desc, &text).expect("the description");
    let w = weights.to_str().expect("a path").to_string();

    // The smallest piece at which the request's lookups have their arguments, as tests/model.rs finds it.
    let mut requests = Vec::new();
    let mut piece = None;
    for k in 0..n {
        let prompt: Vec<u32> = (0..8).map(|i| ((5 * i + 3 * k + 1) % vocab) as u32).collect();
        let reply = greedy(&model, &prompt, 8, &mut Direct).expect("the greedy reply");
        if piece.is_none() {
            let rd = RData::new(&bytes, &model, text.as_bytes()).expect("R's values");
            let p = prepare(&model, &rd, &prompt, &reply).expect("the witness holds");
            let shapes = p.tm.circuit.shapes();
            piece = (0..=PIECE_MAX).find(|&n| p.tm.circuit.args(&shapes, n).is_some());
        }
        let ids = |v: &[u32]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ");
        let path = dir.join(format!("request-{k}.txt"));
        let body = format!(
            "commitment {}\nsemantics {}\nprompt {}\nreply {}\n",
            hex(&Sha256::digest(&bytes)),
            String::from_utf8_lossy(SEMANTICS),
            ids(&prompt),
            ids(&reply)
        );
        std::fs::write(&path, body).expect("a request file");
        requests.push(path.to_str().expect("a path").to_string());
    }
    let piece = piece.expect("a piece").to_string();

    // R saved beside the file, as the adapter's commit leaves it.
    tensor(&desc, &["model-root", &w]);
    Fixture { dir, weights: w, desc, requests, piece }
}

#[test]
#[ignore = "six of SP1's proofs on the CPU: run with --ignored"]
fn the_session_makes_the_proofs_of_the_commands() {
    let f = fixture(3, "session");
    let (dir, desc, w, piece, requests) = (&f.dir, &f.desc, f.weights.as_str(), &f.piece, &f.requests);
    let out = dir.join("session");
    let mut args = vec!["card-session", w, piece, out.to_str().expect("a path"), "cpu"];
    args.extend(requests.iter().map(|s| s.as_str()));
    let session = tensor(desc, &args);
    assert_eq!(fields(&session, "card_session_setup", "R_from"), ["saved"]);
    assert_eq!(fields(&session, "card_session_request", "index"), ["0", "1", "2"]);
    assert_eq!(fields(&session, "card_sp1_prove", "public_values_equal_claim_C_description"), ["yes"; 3]);
    assert_eq!(fields(&session, "card_prove", "commit_R_s"), ["0.000"; 3]);

    for (k, request) in requests.iter().enumerate() {
        let (proof, claim, sp1) = (out.join(format!("{k}.proof")), out.join(format!("{k}.claim")), out.join(format!("{k}.sp1")));
        let (one_proof, one_claim, one_sp1) = (dir.join(format!("one-{k}.proof")), dir.join(format!("one-{k}.claim")), dir.join(format!("one-{k}.sp1")));
        let (op, oc, os) = (one_proof.to_str().unwrap(), one_claim.to_str().unwrap(), one_sp1.to_str().unwrap());
        tensor(desc, &["card-prove", w, request, piece, op, oc]);
        assert!(std::fs::read(&proof).unwrap() == std::fs::read(&one_proof).unwrap(), "request {k}: the tensor proofs differ");
        assert!(std::fs::read(&claim).unwrap() == std::fs::read(&one_claim).unwrap(), "request {k}: the claims differ");
        tensor(desc, &["card-sp1-prove", w, oc, op, os, "cpu"]);
        for s in [&sp1, &one_sp1] {
            let v = tensor(desc, &["card-sp1-verify", w, oc, op, s.to_str().unwrap()]);
            assert_eq!(fields(&v, "card_sp1_verify", "verdict"), ["VERIFIED"], "request {k}: {}", s.display());
            assert_eq!(fields(&v, "card_sp1_verify", "public_values_equal_claim_C_description"), ["yes"], "request {k}");
        }
    }
    let leftovers: Vec<_> = std::fs::read_dir(&out).unwrap().filter_map(|e| e.ok()).map(|e| e.file_name()).filter(|n| n.to_string_lossy().ends_with(".tmp")).collect();
    assert!(leftovers.is_empty(), "no temporary file stays: {leftovers:?}");
    let _ = std::fs::remove_dir_all(dir);
}

/// Milestone M38's switch in a session: one request of synth-b at 8 + 8 tokens, proved by `card-session` with the
/// trees and the witness the table's and `CARD_MEMORY=all`, then `2` (synth-b's last block made again where it is
/// read): each tensor proof and claim the same bytes as `card-prove`'s with the switch off, each of the two SP1 proofs
/// accepted by `card-sp1-verify`; and the lines that the rented run reads (`scripts/m38-gpu.sh`): `card_witness_by`,
/// the witness made by the table; `card_memory`, the setting and, at 2, blocks made again; `card_session_request`, the
/// proofs' starts and ends on the machine's clock, in order.
#[test]
#[ignore = "two of SP1's proofs on the CPU: run with --ignored"]
fn the_session_holds_the_memory_of_m38() {
    let f = fixture(1, "memory");
    let (dir, desc, w, piece, request) = (&f.dir, &f.desc, f.weights.as_str(), f.piece.as_str(), f.requests[0].as_str());
    let on = [("CARD_TREES", "card"), ("CARD_WITNESS", "card")];
    let (one_proof, one_claim) = (dir.join("one.proof"), dir.join("one.claim"));
    let (op, oc) = (one_proof.to_str().unwrap(), one_claim.to_str().unwrap());
    let off = tensor_with(desc, &on, &["card-prove", w, request, piece, op, oc]);
    assert_eq!(fields(&off, "card_memory", "setting"), ["off"]);
    for setting in ["all", "2"] {
        let out = dir.join(format!("session-{setting}"));
        let vars = [on[0], on[1], ("CARD_MEMORY", setting)];
        let session = tensor_with(desc, &vars, &["card-session", w, piece, out.to_str().expect("a path"), "cpu", request]);
        assert_eq!(fields(&session, "card_session_setup", "card_memory"), [setting]);
        assert_eq!(fields(&session, "card_witness_by", "made_by"), ["table"], "{setting}");
        assert_eq!(fields(&session, "card_witness_by", "refused"), ["no"], "{setting}");
        assert_eq!(fields(&session, "card_memory", "setting"), [setting]);
        let again: usize = fields(&session, "card_memory", "made_again")[0].parse().expect("a count");
        assert_eq!(again > 0, setting == "2", "{setting}: {again} makings again");
        let times: Vec<f64> = ["tensor_from_unix", "tensor_to_unix", "sp1_from_unix", "sp1_to_unix"]
            .iter()
            .map(|k| fields(&session, "card_session_request", k)[0].parse().expect("seconds"))
            .collect();
        assert!(times[0] > 1.7e9 && times.windows(2).all(|p| p[0] <= p[1]), "{setting}: the times in order: {times:?}");
        assert_eq!(fields(&session, "card_sp1_prove", "public_values_equal_claim_C_description"), ["yes"], "{setting}");
        assert!(std::fs::read(out.join("0.proof")).unwrap() == std::fs::read(&one_proof).unwrap(), "{setting}: the tensor proofs differ");
        assert!(std::fs::read(out.join("0.claim")).unwrap() == std::fs::read(&one_claim).unwrap(), "{setting}: the claims differ");
        let v = tensor(desc, &["card-sp1-verify", w, oc, op, out.join("0.sp1").to_str().expect("a path")]);
        assert_eq!(fields(&v, "card_sp1_verify", "verdict"), ["VERIFIED"], "{setting}");
        assert_eq!(fields(&v, "card_sp1_verify", "public_values_equal_claim_C_description"), ["yes"], "{setting}");
    }
    let _ = std::fs::remove_dir_all(dir);
}
