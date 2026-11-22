//! `intgpt2-sp1`: runs the guest in SP1's local executor. Nothing is proved.
//!
//! ```text
//! intgpt2-sp1 execute --weights FILE --request FILE [--mode plain|checked] [--hints FILE] [--no-gas]
//! intgpt2-sp1 tamper  --weights FILE --request FILE [--only NAME,NAME...]
//! intgpt2-sp1 program
//! ```
//!
//! `program` runs nothing. It prints one line about the guest program this command was built
//! with: the size and the SHA-256 of its ELF file. Two checkouts that print the same line run the
//! same program; cycle counts and prover gas are figures of that program.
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
//! `--no-gas` runs without SP1's gas estimation. The report then has no cycle count and no exit
//! code (`intgpt2_sp1::Run::exit_code`); the comparison of the public values still tells whether
//! the guest ran to its end.
//!
//! `tamper` runs the tamper cases of milestone M4 (`intgpt2_host::tamper`): from a request the
//! guest accepts it changes one thing at a time, a weight, a prompt token, a reply token or a
//! hint, runs the guest in mode checked on each, and requires the guest to stop for the expected
//! reason and to commit nothing. `execute` cannot do this: it refuses to start the guest when its
//! native check rejects the hints. One `CASE` line per case and a `TAMPER` line with the count;
//! exits non-zero unless every case ends as expected. `--only` runs the cases with those names.
//! Nothing is proved, and a case that passes says nothing about changes that were not tried.
//!
//! Lines starting with `RESULT`, `REGION`, `OPCODE`, `SYSCALL` and `CHECKED` carry the figures that
//! `model/m2_guest.py` and `model/m3_checked.py` read. All but `CHECKED` are counts the executor
//! reported for this run; `CHECKED` is counted by the native run of the check.

use std::process::ExitCode;

use intgpt2_claim::{split_public_values, MODE_CHECKED, MODE_PLAIN};
use intgpt2_host::tamper::Base;
use intgpt2_host::{check_hints, checked_report, hex, hints_line, parse_request_file};
use intgpt2_sp1::tamper::{case_line, run_case};
use intgpt2_sp1::{check, client, execute, execute_raw_checked, hints, native, program_line};

const USAGE: &str =
    "usage: intgpt2-sp1 execute --weights FILE --request FILE [--mode plain|checked] [--hints FILE] [--no-gas]\n       intgpt2-sp1 tamper  --weights FILE --request FILE [--only NAME,NAME...]\n       intgpt2-sp1 program";

/// `intgpt2-sp1 tamper`: every tamper case of the request, natively and through the guest.
async fn tamper(args: &[String]) -> Result<(), String> {
    let (mut weights, mut request, mut only) = (None, None, None);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--weights" => weights = it.next().cloned(),
            "--request" => request = it.next().cloned(),
            "--only" => only = Some(it.next().cloned().ok_or(USAGE)?),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let (weights, request) = (weights.ok_or(USAGE)?, request.ok_or(USAGE)?);
    let data = std::fs::read(&weights).map_err(|e| format!("{weights}: {e}"))?;
    let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
    let base = Base::new(&data, &parse_request_file(&text)?)?;
    println!(
        "request prompt {} reply {} commitment {}",
        base.claim.prompt.len(),
        base.claim.reply.len(),
        hex(&base.claim.commitment)
    );
    println!("{}", hints_line(&base.hints));
    let mut cases = base.cases()?;
    let all = cases.len();
    if let Some(names) = &only {
        let wanted: Vec<&str> = names.split(',').collect();
        if let Some(unknown) = wanted
            .iter()
            .find(|name| !cases.iter().any(|c| c.name == **name))
        {
            return Err(format!("no tamper case is called {unknown}"));
        }
        cases.retain(|c| wanted.contains(&c.name));
    }
    println!(
        "tamper cases: {} of {all}, each run natively and in the guest in mode checked, with gas estimation on",
        cases.len()
    );
    let client = client().await;
    let (mut passed, mut wall) = (0, 0.0);
    for (i, case) in cases.iter().enumerate() {
        let outcome = run_case(&client, &base, case).await;
        passed += outcome.pass as usize;
        wall += outcome.wall.as_secs_f64();
        println!("{}", case_line(i + 1, case, &outcome));
    }
    println!(
        "TAMPER cases={} passed={passed} failed={} guest_wall_s={wall:.1}",
        cases.len(),
        cases.len() - passed
    );
    if passed != cases.len() {
        return Err("a tamper case did not end as expected".to_string());
    }
    Ok(())
}

async fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && args[0] == "program" {
        println!("{}", program_line());
        return Ok(());
    }
    if args.first().map(String::as_str) == Some("tamper") {
        return tamper(&args[1..]).await;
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
    match run.exit_code() {
        Some(code) => println!(
            "guest: exit code {code}, {} bytes of public values",
            run.committed().len()
        ),
        None => println!(
            "guest: exit code not reported (gas estimation is off), {} bytes of public values",
            run.committed().len()
        ),
    }
    // What the guest wrote to its standard error, which holds the message if it panicked. SP1
    // hands it to this command instead of printing it; an accepted run writes nothing there.
    for line in run.stderr.lines().filter(|line| !line.trim().is_empty()) {
        println!("guest standard error: {line}");
    }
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
