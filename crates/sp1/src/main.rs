//! `intgpt2-sp1`: runs the guest in SP1's local executor. Nothing is proved.
//!
//! ```text
//! intgpt2-sp1 execute --weights FILE --request FILE [--mode plain|checked] [--hints FILE] [--no-gas]
//! intgpt2-sp1 program
//! ```
//!
//! `program` runs nothing. It prints one line about the guest program this command was built
//! with: the size and SHA-256 of the file, and the SHA-256 of what SP1's executor loads from it
//! (`intgpt2_sp1::loaded_digest`). Two checkouts that print the same `loaded_sha256` run the same
//! program; cycle counts and prover gas are figures of that program.
//!
//! Builds the guest's input from a request file (`intgpt2 make-request` writes one), runs the
//! guest, computes the native reference for the same request and compares: the committed claim,
//! the verdict on the reply and the digest of the logits. Exits non-zero on any difference.
//!
//! `--mode checked` runs the guest in mode checked (design 2): it gets the hints as a third input,
//! from `--hints FILE` (`intgpt2 witness` writes one) or, without that option, from a native run
//! made here. Before the guest runs, the same check is run natively on the same hints
//! (`intgpt2_host::check_hints`), which prints how many multiply-accumulates it made.
//!
//! Lines starting with `RESULT`, `REGION`, `OPCODE`, `SYSCALL` and `CHECKED` carry the figures that
//! `model/m2_guest.py` and `model/m3_checked.py` read. All but `CHECKED` are counts the executor
//! reported for this run; `CHECKED` is counted by the native run of the check.

use std::process::ExitCode;

use intgpt2_claim::{split_public_values, MODE_CHECKED, MODE_PLAIN};
use intgpt2_host::{check_hints, checked_report, hex, hints_line, parse_request_file};
use intgpt2_sp1::{check, client, execute, execute_raw_checked, hints, native, program_line};

const USAGE: &str =
    "usage: intgpt2-sp1 execute --weights FILE --request FILE [--mode plain|checked] [--hints FILE] [--no-gas]\n       intgpt2-sp1 program";

async fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && args[0] == "program" {
        println!("{}", program_line()?);
        return Ok(());
    }
    if args.first().map(String::as_str) != Some("execute") {
        return Err(USAGE.to_string());
    }
    let (mut weights, mut request, mut gas) = (None, None, true);
    let (mut mode, mut hints_file) = ("plain".to_string(), None);
    let mut it = args[1..].iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--weights" => weights = it.next().cloned(),
            "--request" => request = it.next().cloned(),
            "--mode" => mode = it.next().cloned().ok_or(USAGE)?,
            "--hints" => hints_file = Some(it.next().cloned().ok_or(USAGE)?),
            "--no-gas" => gas = false,
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let (weights, request) = (weights.ok_or(USAGE)?, request.ok_or(USAGE)?);
    let checked = match mode.as_str() {
        "plain" => false,
        "checked" => true,
        other => return Err(format!("unknown mode {other}\n{USAGE}")),
    };
    if hints_file.is_some() && !checked {
        return Err(format!("--hints belongs to --mode checked\n{USAGE}"));
    }
    let data = std::fs::read(&weights).map_err(|e| format!("{weights}: {e}"))?;
    let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
    let mut claim = parse_request_file(&text)?;
    claim.mode = if checked { MODE_CHECKED } else { MODE_PLAIN };
    let (p, r) = (claim.prompt.len(), claim.reply.len());

    // Mode checked: the hints, and the check of them run natively first. That run reads the
    // hints as integers; the guest gets them as bytes, and the integers are dropped before it
    // starts, so that the memory figures of a run are about the executor.
    let (hint_bytes, checked_digest) = if checked {
        let values = match &hints_file {
            Some(path) => {
                let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
                intgpt2_check::hints_from_bytes(&bytes).ok_or(format!(
                    "{path}: the length is not a multiple of four bytes"
                ))?
            }
            None => hints(&claim, &data)?,
        };
        println!("{}", hints_line(&values));
        let native_check =
            check_hints(&data, &claim, &values).map_err(|e| format!("REJECTED natively: {e:?}"))?;
        println!("native check of the hints, as the guest makes it:");
        print!("{}", checked_report(&native_check));
        let bytes = intgpt2_check::hints_to_bytes(&values);
        (Some(bytes), Some(native_check.logits_digest))
    } else {
        (None, None)
    };
    let hints_len = hint_bytes.as_ref().map_or(0, Vec::len);

    let client = client().await;
    let run = match hint_bytes {
        Some(bytes) => execute_raw_checked(&client, &claim.encode(), &data, bytes, gas).await,
        None => execute(&client, &claim, &data, gas).await,
    };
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
    let mut checks = check(&run, &claim, &reference).map_err(|e| format!("MISMATCH {e}"))?;
    if let Some(digest) = checked_digest {
        // Three computations of the same logits: the guest with hinted products, the native code
        // with hinted products, and the native code that computes its products.
        if digest != reference.logits_digest {
            return Err(format!(
                "MISMATCH logits: native with hints {}, native {}",
                hex(&digest),
                hex(&reference.logits_digest)
            ));
        }
        checks.push(format!(
            "sha256 of the logits of the native run with hinted products equals both: {}",
            hex(&digest)
        ));
    }
    for line in &checks {
        println!("check: {line}");
    }

    let wall = run.wall.as_secs_f64();
    let hints_field = if checked {
        format!(" hints_bytes={hints_len}")
    } else {
        String::new()
    };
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
            "RESULT execute mode={mode} prompt={p} reply={r} weights_bytes={}{hints_field} cycles={} gas={} wall_s={wall:.3} checks_passed={}",
            data.len(),
            run.cycles(),
            run.gas().unwrap_or(0),
            checks.len()
        );
    } else {
        println!(
            "RESULT execute mode={mode} prompt={p} reply={r} weights_bytes={}{hints_field} gas=off wall_s={wall:.3} checks_passed={}",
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
