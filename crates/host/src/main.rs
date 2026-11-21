//! `intgpt2`: runs the integer GPT-2 of SPEC-0003 natively.
//!
//!   intgpt2 digests --weights W --tokens F [--layers] [--threads N]
//!   intgpt2 greedy  --weights W --tokens F [--new 16] [--threads N]
//!   intgpt2 commit  --weights W
//!
//! `digests` and `greedy` print what `python -I -m intgpt2.run` prints for the same arguments, so
//! the two outputs can be compared with diff. The wall time goes to standard error.

use std::process::ExitCode;
use std::time::Instant;

use intgpt2_host::{commitment, digests, greedy_replies, hex, parse_token_file, Threaded};

const USAGE: &str = "usage:
  intgpt2 digests --weights FILE --tokens FILE [--layers] [--threads N]
  intgpt2 greedy  --weights FILE --tokens FILE [--new N] [--threads N]
  intgpt2 commit  --weights FILE";

fn run() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mode = args.first().ok_or(USAGE)?.as_str();
    let (mut weights, mut tokens, mut layers, mut n_new, mut threads) =
        (None, None, false, 16usize, None);
    let mut it = args[1..].iter();
    while let Some(arg) = it.next() {
        let mut value = |name: &str| {
            it.next()
                .cloned()
                .ok_or(format!("{name} needs a value\n{USAGE}"))
        };
        match arg.as_str() {
            "--weights" => weights = Some(value("--weights")?),
            "--tokens" => tokens = Some(value("--tokens")?),
            "--layers" => layers = true,
            "--new" => n_new = value("--new")?.parse().map_err(|e| format!("--new: {e}"))?,
            "--threads" => {
                threads = Some(
                    value("--threads")?
                        .parse::<usize>()
                        .map_err(|e| format!("--threads: {e}"))?,
                )
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let weights = weights.ok_or(USAGE)?;
    let data = std::fs::read(&weights).map_err(|e| format!("{weights}: {e}"))?;
    if mode == "commit" {
        println!("{}", hex(&commitment(&data)));
        return Ok(());
    }
    let tokens = tokens.ok_or(USAGE)?;
    let text = std::fs::read_to_string(&tokens).map_err(|e| format!("{tokens}: {e}"))?;
    let sequences = parse_token_file(&text)?;
    let mut prod = Threaded::new();
    if let Some(n) = threads {
        prod.threads = n;
    }
    let start = Instant::now();
    let out = match mode {
        "digests" => digests(&data, &sequences, layers, &mut prod)?,
        "greedy" => greedy_replies(&data, &sequences, n_new, &mut prod)?,
        _ => return Err(USAGE.to_string()),
    };
    print!("{out}");
    let positions: usize = sequences.iter().map(|(_, ids)| ids.len()).sum();
    eprintln!(
        "intgpt2 {mode}: {} sequences, {positions} prompt positions, {} threads, {:.2} s (weights file read before the clock started)",
        sequences.len(),
        prod.threads,
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
