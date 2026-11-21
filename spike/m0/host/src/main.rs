//! `m0`: the measurements of milestone M0, one subcommand each. Everything runs in SP1's local
//! executor; nothing is proved.
//!
//! ```text
//! m0 io <none|read|sum|hash|both> <bytes> [--no-gas]   large input: read, sum, SHA-256
//! m0 hint [--bad]                                      the ten-line hint example
//! m0 field <n>                                         cycles per field multiply-accumulate
//! ```
//!
//! Each subcommand checks the guest's results against native values and exits non-zero on a
//! mismatch. Lines starting with `RESULT` carry the figures quoted in the documents.

use std::process::ExitCode;

use m0_host::*;

const INPUT_SEED: u64 = 20261121;

fn usage() -> ExitCode {
    eprintln!("usage: m0 io <none|read|sum|hash|both> <bytes> [--no-gas]");
    eprintln!("       m0 hint [--bad]");
    eprintln!("       m0 field <n>");
    ExitCode::from(2)
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["io", mode, bytes] => io(mode, bytes, true).await,
        ["io", mode, bytes, "--no-gas"] => io(mode, bytes, false).await,
        ["hint"] => hint(false).await,
        ["hint", "--bad"] => hint(true).await,
        ["field", n] => field(n).await,
        _ => usage(),
    }
}

async fn io(mode_name: &str, bytes: &str, gas: bool) -> ExitCode {
    let Some((_, mode)) = IO_MODES.iter().find(|(name, _)| *name == mode_name) else {
        return usage();
    };
    let Ok(bytes) = bytes.replace('_', "").parse::<usize>() else {
        return usage();
    };
    let data = test_bytes(bytes, INPUT_SEED);
    let client = client().await;
    let out = run_io(&client, *mode, &data, gas).await;
    let checks = match check_io(*mode, &data, &out) {
        Ok(lines) => lines,
        Err(e) => {
            eprintln!("MISMATCH {e}");
            return ExitCode::FAILURE;
        }
    };
    for line in &checks {
        println!("check: {line}");
    }
    let run = &out.run;
    let wall = run.wall.as_secs_f64();
    let rss = peak_rss_bytes() as f64 / 1e6;
    if gas {
        println!(
            "syscalls: SHA_EXTEND {} SHA_COMPRESS {} (precompile calls; zero means software hashing)",
            run.syscall("SHA_EXTEND"),
            run.syscall("SHA_COMPRESS")
        );
        let top: Vec<String> = run
            .opcodes()
            .iter()
            .take(8)
            .map(|(op, n)| format!("{op} {n}"))
            .collect();
        println!("opcodes: {}", top.join(", "));
        println!(
            "RESULT io mode={mode_name} bytes={bytes} cycles={} gas={} wall_s={wall:.3} cycles_per_s={:.3e} peak_rss_mb={rss:.0} checks_passed={}",
            run.cycles(),
            run.gas().unwrap_or(0),
            run.cycles_per_second(),
            checks.len()
        );
    } else {
        println!(
            "RESULT io mode={mode_name} bytes={bytes} gas=off wall_s={wall:.3} peak_rss_mb={rss:.0} checks_passed={}",
            checks.len()
        );
    }
    ExitCode::SUCCESS
}

async fn hint(bad: bool) -> ExitCode {
    let (a, b) = (1_000_000_007u64, 12_345u64);
    let honest = (a / b, a % b); // computed natively by the host
    let hint = if bad {
        (honest.0 + 1, honest.1)
    } else {
        honest
    };
    let client = client().await;
    let mut run = run_hint(&client, a, b, hint).await;
    let exit = run.report.exit_code;
    println!(
        "host: a={a} b={b} hint=(q={}, r={}) honest={}",
        hint.0, hint.1, !bad
    );
    if exit == 0 {
        let committed = run.public_values.read::<(u64, u64, u64, u64)>();
        println!("guest: accepted, committed (a, b, q, r) = {committed:?}");
    } else {
        println!("guest: rejected the hint, exit code {exit}");
    }
    println!(
        "RESULT hint honest={} exit_code={exit} cycles={}",
        !bad,
        run.cycles()
    );
    // An honest hint must be accepted and a wrong one rejected.
    if (exit == 0) == !bad {
        ExitCode::SUCCESS
    } else {
        eprintln!("MISMATCH the guest's verdict on the hint is wrong");
        ExitCode::FAILURE
    }
}

async fn field(n: &str) -> ExitCode {
    let Ok(n) = n.replace('_', "").parse::<usize>() else {
        return usage();
    };
    let inputs = FieldInputs::generate(n, INPUT_SEED);
    let client = client().await;
    for (selector, _, _) in FIELD_LOOPS {
        let cost = match measure_field(&client, selector, n, &inputs).await {
            Ok(cost) => cost,
            Err(e) => {
                eprintln!("MISMATCH {e}");
                return ExitCode::FAILURE;
            }
        };
        let mix: Vec<String> = cost
            .mix
            .iter()
            .map(|(op, per)| format!("{op} {per:.2}"))
            .collect();
        println!("{}: {}", cost.name, cost.what);
        println!("  check: result equals native: {:?}", cost.result);
        println!(
            "  instructions per multiply-accumulate by opcode: {}",
            mix.join(", ")
        );
        println!(
            "RESULT field loop={} n={} cycles_n={} cycles_0={} cycles_per_mac={:.3} gas_n={} gas_0={} gas_per_mac={:.3}",
            cost.name,
            cost.n,
            cost.cycles_n,
            cost.cycles_0,
            cost.cycles_per_mac(),
            cost.gas_n,
            cost.gas_0,
            cost.gas_per_mac()
        );
    }
    ExitCode::SUCCESS
}
