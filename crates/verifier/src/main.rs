//! `intgpt2-verify`: verifies one proof file against public inputs. No weights, no hints, no GPU.
//!
//! ```text
//! intgpt2-verify --proof FILE --request FILE --commitment HEX [--semantics ID] [--mode checked|plain]
//! intgpt2-verify program
//! ```
//!
//! The request file holds the prompt and the reply as token ids, and names the model commitment
//! and the semantics identifier it was made for (`intgpt2 make-request` writes one).
//! `--commitment` is the model commitment the caller trusts, 64 hexadecimal digits; it is not
//! taken from the request file, because whoever made the request chose that one. `--semantics`
//! (default `intgpt2-v1`) and `--mode` (default `checked`) say the same for the other two. A
//! request file that names another commitment or identifier than the caller is refused.
//!
//! The program is the recorded one (`program.txt`, built into the command); `program` prints it.
//!
//! Prints what it checked, one line per check, and as its last line `VERIFIED` or `REFUSED`, a
//! word for the reason and the reason. Exit code 0 for `VERIFIED`, 1 for `REFUSED`, 2 if the
//! command could not start (an unknown argument, a file that cannot be read).

use std::process::ExitCode;

use intgpt2_verifier::program::{Program, PROGRAM_FILE};
use intgpt2_verifier::request::{mode_name, parse_digest, parse_mode, parse_request};
use intgpt2_verifier::{compare, hex, open};
use sha2::{Digest, Sha256};

const USAGE: &str =
    "usage: intgpt2-verify --proof FILE --request FILE --commitment HEX [--semantics ID] [--mode checked|plain]\n       intgpt2-verify program";

/// `Ok(true)` for verified, `Ok(false)` for refused, `Err` if the command could not start.
fn run() -> Result<bool, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && args[0] == "program" {
        print!("{PROGRAM_FILE}");
        return Ok(true);
    }
    let (mut proof, mut request, mut commitment) = (None, None, None);
    let (mut semantics, mut mode) = ("intgpt2-v1".to_string(), "checked".to_string());
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let value = it.next().cloned().ok_or(USAGE)?;
        match arg.as_str() {
            "--proof" => proof = Some(value),
            "--request" => request = Some(value),
            "--commitment" => commitment = Some(value),
            "--semantics" => semantics = value,
            "--mode" => mode = value,
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let (proof, request) = (proof.ok_or(USAGE)?, request.ok_or(USAGE)?);
    let commitment =
        parse_digest(&commitment.ok_or(USAGE)?).ok_or("--commitment: not 64 hexadecimal digits")?;
    let mode = parse_mode(&mode).ok_or(format!("unknown mode {mode}\n{USAGE}"))?;
    let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
    let expected = parse_request(&text, mode)?;
    let bytes = std::fs::read(&proof).map_err(|e| format!("{proof}: {e}"))?;

    let program = Program::recorded();
    println!(
        "expected program: verifying key hash {}, guest file of {} bytes with sha256 {}, SP1 {}",
        program.vkey_bytes32, program.elf_bytes, program.elf_sha256, program.sp1
    );
    println!(
        "expected claim: mode {} commitment {} semantics {} prompt {} tokens reply {} tokens",
        mode_name(mode),
        hex(&commitment),
        semantics,
        expected.prompt.len(),
        expected.reply.len()
    );
    println!(
        "proof file: {} bytes, sha256 {}",
        bytes.len(),
        hex(&Sha256::digest(&bytes))
    );

    // The request file is the caller's own input. If it contradicts what the caller passed, there
    // is nothing to verify the proof against.
    if expected.commitment != commitment {
        println!(
            "REFUSED request: the request file names another model commitment than --commitment"
        );
        return Ok(false);
    }
    if expected.semantics != semantics.as_bytes() {
        println!(
            "REFUSED request: the request file names another semantics identifier than --semantics"
        );
        return Ok(false);
    }

    let opened = match open(&bytes, &program) {
        Ok(opened) => opened,
        Err(refusal) => {
            println!("REFUSED {}: {refusal}", refusal.word());
            return Ok(false);
        }
    };
    println!(
        "check: a compressed proof for SP1 circuit version {}",
        program.circuit
    );
    println!("check: the hash of the verifying key is the one of the expected program");
    println!("check: the exit code of the run is 0");
    println!(
        "check: the public values in the file, {} bytes, have the SHA-256 that the proof commits to",
        opened.public_values.len()
    );
    println!("check: SP1's verifier for compressed proofs accepts the proof, for that key and those values");
    let digest = match compare(&opened.public_values, &expected) {
        Ok(digest) => digest,
        Err(refusal) => {
            println!("REFUSED {}: {refusal}", refusal.word());
            return Ok(false);
        }
    };
    println!(
        "check: the public values are the expected claim, {} bytes, followed by a digest of {} bytes",
        opened.public_values.len() - digest.len(),
        digest.len()
    );
    println!(
        "reported, not required: the digest of the logits in the public values {} (a test aid)",
        hex(&digest)
    );
    println!("VERIFIED");
    Ok(true)
}

fn main() -> ExitCode {
    // SP1's verifier may panic on a file that no prover writes. The library turns that into a
    // refusal; this keeps the report of the panic to one line.
    std::panic::set_hook(Box::new(|info| {
        let place = info
            .location()
            .map(|l| format!(" at {l}"))
            .unwrap_or_default();
        eprintln!("a panic while verifying{place}");
    }));
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
