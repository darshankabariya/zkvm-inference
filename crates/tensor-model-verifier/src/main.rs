//! `tensor-model-verify`: verifies one SP1 proof file of build B against public inputs. No weights, no tensor
//! proof, no hints, no GPU.
//!
//! ```text
//! tensor-model-verify --proof FILE --request FILE --root HEX [--description FILE]
//! tensor-model-verify program
//! ```
//!
//! The request file holds the prompt and the reply as token ids, in the format of `crates/host`
//! (`intgpt2 make-request` writes one). `--root` is `R`, the root of the commitment to the weights that the
//! caller trusts (`SPEC-0001`, section 10), 64 hexadecimal digits; it is not taken from anything the prover sent.
//! Build B's claim holds `R`, not the commitment `H` that a request file names (the SHA-256 of the weights file):
//! `H` is printed and not compared. That `R` and `H` are of one weights file is checked outside the proof, by
//! whoever has the file: `tensor model-root WEIGHTS` (crates/tensor-host) prints both.
//!
//! `--description` is the model's description the caller expects (M28, `descriptions/`): the proof's last
//! public value must be its SHA-256. Without it, GPT-2 124M's is expected (`descriptions/gpt2-124m.txt`, its
//! SHA-256 built into the command).
//!
//! The program is the recorded one (`program.txt`, built into the command); `program` prints it.
//!
//! Prints what it checked, one line per check, and as its last line `VERIFIED` or `REFUSED`, a word for the
//! reason and the reason. Exit code 0 for `VERIFIED`, 1 for `REFUSED`, 2 if the command could not start (an
//! unknown argument, a file that cannot be read).

use std::process::ExitCode;

use sha2::{Digest, Sha256};
use tensor_model_verifier::program::{Program, PROGRAM_FILE};
use tensor_model_verifier::request::{parse_digest, parse_request};
use tensor_model_verifier::{compare, gpt2_description, hex, open, Claim, SEMANTICS};

const USAGE: &str = "usage: tensor-model-verify --proof FILE --request FILE --root HEX [--description FILE]\n       tensor-model-verify program";

/// `Ok(true)` for verified, `Ok(false)` for refused, `Err` if the command could not start.
fn run() -> Result<bool, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && args[0] == "program" {
        print!("{PROGRAM_FILE}");
        return Ok(true);
    }
    let (mut proof, mut request, mut root, mut description) = (None, None, None, None);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        let value = it.next().cloned().ok_or(USAGE)?;
        let slot = match arg.as_str() {
            "--proof" => &mut proof,
            "--request" => &mut request,
            "--root" => &mut root,
            "--description" => &mut description,
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        };
        if slot.replace(value).is_some() {
            return Err(format!("{arg} given twice\n{USAGE}"));
        }
    }
    let (proof, request, root) = (
        proof.ok_or(USAGE)?,
        request.ok_or(USAGE)?,
        root.ok_or(USAGE)?,
    );
    let r = parse_digest(&root).ok_or("--root: not 64 hexadecimal digits")?;
    let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
    let request = parse_request(&text)?;
    let bytes = std::fs::read(&proof).map_err(|e| format!("{proof}: {e}"))?;
    let (desc, desc_said) = match &description {
        Some(path) => {
            let text = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            let h: [u8; 32] = Sha256::digest(&text).into();
            (h, format!("the file {path}, {} bytes", text.len()))
        }
        None => (
            gpt2_description(),
            "GPT-2 124M's, descriptions/gpt2-124m.txt (built in)".to_string(),
        ),
    };

    let program = Program::recorded();
    let expected = Claim::expected(r, &request);
    let claim = expected.encode();
    println!(
        "expected program: build B's guest of a whole request, verifying key hash {}, guest file of {} bytes with sha256 {}, SP1 {}",
        program.vkey_bytes32, program.elf_bytes, program.elf_sha256, program.sp1
    );
    println!(
        "expected claim: version {} mode {} root R {} semantics {} prompt {} tokens reply {} tokens; {} bytes, sha256 {}",
        expected.version,
        expected.mode,
        hex(&r),
        String::from_utf8_lossy(&request.semantics),
        request.prompt.len(),
        request.reply.len(),
        claim.len(),
        hex(&Sha256::digest(&claim))
    );
    println!("expected description: {desc_said}, sha256 {}", hex(&desc));
    println!(
        "not compared: the request file names the commitment H {} (SHA-256 of the weights file), which build B's claim does not hold; that R and H are of one file is checked outside the proof",
        hex(&request.commitment)
    );
    if request.semantics != SEMANTICS.as_bytes() {
        println!(
            "note: the request file names the semantics identifier {:?}; build B's guest proves {SEMANTICS} only",
            String::from_utf8_lossy(&request.semantics)
        );
    }
    println!(
        "proof file: {} bytes, sha256 {}",
        bytes.len(),
        hex(&Sha256::digest(&bytes))
    );

    let opened = match open(&bytes, &program) {
        Ok(opened) => opened,
        Err(refusal) => {
            println!("REFUSED {}: {refusal}", refusal.word());
            return Ok(false);
        }
    };
    let compared = match compare(&opened.public_values, &expected, &desc) {
        Ok(compared) => compared,
        Err(refusal) => {
            println!("REFUSED {}: {refusal}", refusal.word());
            return Ok(false);
        }
    };
    // Every check has passed: what they were, then the verdict.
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
    println!(
        "check: the public values begin with the expected claim, {} bytes",
        compared.claim_bytes
    );
    println!(
        "check: then 32 bytes, the request's root C; reported, not required: C {}",
        hex(&compared.c)
    );
    println!(
        "check: then 32 bytes, the SHA-256 of the expected description, {}, and nothing else",
        hex(&desc)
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
