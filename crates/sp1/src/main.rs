//! `intgpt2-sp1`: runs the guest in SP1's local executor. Nothing is proved.
//!
//! ```text
//! intgpt2-sp1 execute --weights FILE --request FILE [--no-gas]
//! ```
//!
//! Builds the guest's input from a request file (`intgpt2 make-request` writes one), runs the
//! guest, computes the native reference for the same request and compares: the committed claim,
//! the verdict on the reply and the digest of the logits. Exits non-zero on any difference.
//! Lines starting with `RESULT`, `REGION`, `OPCODE` and `SYSCALL` carry the figures that
//! `model/m2_guest.py` reads; all of them are counts the executor reported for this run.

use std::process::ExitCode;

use intgpt2_claim::split_public_values;
use intgpt2_host::{hex, parse_request_file};
use intgpt2_sp1::{check, client, execute, native};

const USAGE: &str = "usage: intgpt2-sp1 execute --weights FILE --request FILE [--no-gas]";

async fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("execute") {
        return Err(USAGE.to_string());
    }
    let (mut weights, mut request, mut gas) = (None, None, true);
    let mut it = args[1..].iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--weights" => weights = it.next().cloned(),
            "--request" => request = it.next().cloned(),
            "--no-gas" => gas = false,
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let (weights, request) = (weights.ok_or(USAGE)?, request.ok_or(USAGE)?);
    let data = std::fs::read(&weights).map_err(|e| format!("{weights}: {e}"))?;
    let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
    let claim = parse_request_file(&text)?;
    let (p, r) = (claim.prompt.len(), claim.reply.len());

    let client = client().await;
    let run = execute(&client, &claim, &data, gas).await;
    println!(
        "guest: exit code {}, {} bytes of public values",
        run.exit_code(),
        run.committed().len()
    );
    if let Ok((committed, digest)) = split_public_values(run.committed()) {
        println!(
            "committed: mode {} commitment {} semantics {} prompt {} tokens reply {} tokens",
            committed.mode,
            hex(&committed.commitment),
            String::from_utf8_lossy(&committed.semantics),
            committed.prompt.len(),
            committed.reply.len()
        );
        println!("committed: sha256 of the logits {}", hex(&digest));
    }

    let reference = native(&claim, &data)?;
    println!(
        "native: sha256 of the logits {}",
        hex(&reference.logits_digest)
    );
    println!(
        "native: attention weights {} zero {}",
        reference.attention_weights, reference.attention_zeros
    );
    let checks = check(&run, &claim, &reference).map_err(|e| format!("MISMATCH {e}"))?;
    for line in &checks {
        println!("check: {line}");
    }

    let wall = run.wall.as_secs_f64();
    if gas {
        for (name, (cycles, calls)) in run.regions() {
            println!("REGION {name} cycles={cycles} calls={calls}");
        }
        for (op, count) in run.opcodes() {
            println!("OPCODE {op} {count}");
        }
        for (name, count) in run.syscalls() {
            println!("SYSCALL {name} {count}");
        }
        println!(
            "RESULT execute mode=plain prompt={p} reply={r} weights_bytes={} cycles={} gas={} wall_s={wall:.3} checks_passed={}",
            data.len(),
            run.cycles(),
            run.gas().unwrap_or(0),
            checks.len()
        );
    } else {
        println!(
            "RESULT execute mode=plain prompt={p} reply={r} weights_bytes={} gas=off wall_s={wall:.3} checks_passed={}",
            data.len(),
            checks.len()
        );
    }
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
