//! `intgpt2-sp1`: runs the guest in SP1's local executor, and proves it.
//!
//! ```text
//! intgpt2-sp1 execute --weights FILE --request FILE [--mode plain|checked] [--hints FILE] [--no-gas]
//! intgpt2-sp1 check   --weights FILE --request FILE --hints FILE
//! intgpt2-sp1 tamper  --weights FILE --request FILE [--only NAME,NAME...] [--native]
//! intgpt2-sp1 sweep   --weights FILE --request FILE (--all | --sample N | --per-kind N) [--seed S]
//! intgpt2-sp1 prove   --weights FILE --request FILE --hints FILE --proof OUT
//!                     [--prover cpu|cuda|mock] [--kind compressed|core] [--count] [--log]
//!                     [--any-program] [--unchecked]
//! intgpt2-sp1 prove-elf --elf FILE --proof OUT [--u32 N]... [--prover cpu|cuda|mock]
//!                     [--kind compressed|core] [--log]
//! intgpt2-sp1 program [--arch gpt2|gemma3]
//! intgpt2-sp1 vkey    [--arch gpt2|gemma3]
//! intgpt2-sp1 digests [--fixtures DIR]
//! ```
//!
//! Since milestone M10 this command holds two guest programs, that of the integer GPT-2
//! (`crates/guest`) and that of the integer Gemma 3 (`crates/guest-gemma3`). Every command that
//! takes a weights file runs the program of that file's architecture, which the magic of the file
//! names (`intgpt2_sp1::arch_of`); no option chooses it. `program` and `vkey` take no weights
//! file and name the architecture with `--arch`, the integer GPT-2 if it is not given.
//!
//! `program` runs nothing. It prints one line about a guest program this command was built
//! with: the size and the SHA-256 of its ELF file. Two checkouts that print the same line run the
//! same program; cycle counts and prover gas are figures of that program. `vkey` makes SP1's
//! verifying key of that program and prints the text of `crates/verifier/program.txt`, or with
//! `--arch gemma3` of `crates/verifier-gemma3/program.txt`.
//!
//! `execute` and `tamper` prove nothing.
//!
//! `execute` builds the guest's input from a request file (`intgpt2 make-request` writes one), runs the
//! guest, computes the native reference for the same request and compares: the committed claim,
//! the verdict on the reply and the digest of the logits. Exits non-zero on any difference.
//!
//! `--mode checked` runs the guest in mode checked (design 2): it gets the hints as a third input,
//! from `--hints FILE` (`intgpt2 witness` writes one) or, without that option, from a native run
//! made here. Before the guest runs, the same check is run natively on the same hints
//! (`intgpt2_host::check_hints`), which prints how many multiply-accumulates it made. The digest of
//! the hints is SP1's Poseidon2 since milestone M7 (`intgpt2_sp1::digest`); the guest writes the
//! one it computed with SP1's precompile on its standard error, and `execute` requires it to be
//! the native one.
//!
//! `check`, `sweep` and `tamper --native` run natively and start no guest. They are the native
//! side of milestones M3 and M4 and were commands of `intgpt2` (`crates/host`) until milestone M7;
//! they moved here because they need the digest of the hints, which the top-level workspace cannot
//! compute without SP1. `check` runs what the guest does with a hints file in mode checked and
//! prints how many multiply-accumulates the checks took (the line `CHECKED`); it exits non-zero if
//! a check fails. `tamper --native` makes the tamper cases of a request and runs natively what the
//! guest would do with each: one line `NATIVE` per case. `sweep` changes hinted values one at a
//! time, each in four ways, and requires the native check to reject every changed set of hints with
//! the check that the place of the value implies: all values (`--all`), a seeded sample of N
//! (`--sample`), or a seeded sample of N of each of the seven kinds of product (`--per-kind`); one
//! line `SWEEP` per count.
//!
//! `digests` prints `tests/vectors/digests.txt`: the digest of the hints of every request of the
//! synthetic models that the tests use, and of a few lists of values that try the padding, computed
//! natively (`intgpt2_sp1::digest::vector_file`). The Python oracle and the tests of the top-level
//! workspace read the digest from that file, and `tests/digest.rs` holds it to the guest.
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
//! `prove` proves the guest in mode checked on a request (milestone M5). It refuses to start
//! unless the guest it was built with is the recorded one (`crates/verifier/program.txt`), runs
//! the check of the hints natively first, as `execute` does, sets up the key, proves, asks SP1's
//! own client about the proof once, and writes the proof file, which `intgpt2-verify`
//! (crates/verifier) verifies. The file is written before what SP1's client says is looked at, so
//! that a proof that took hours is not lost; the command still fails if the client refuses it. `--count` also runs the guest in SP1's executor before proving, for
//! the cycles and the prover gas in the line it prints: SP1's provers report neither. `--log`
//! shows SP1's progress log (`RUST_LOG`, `info` if unset). Two options exist for the tests of the
//! verifier, which must refuse what they make: `--any-program` proves a guest that is not the
//! recorded one, `--unchecked` proves whatever the guest does with the hints, also a run that
//! stops. `prove-elf` proves another program, its input a list of 32-bit numbers, for the same
//! reason.
//!
//! `prove` ends with one `RESULT prove` line. Its times are wall times in seconds: of building
//! SP1's client, of making the key, of proving, and of the one verification by SP1's client.
//! `peak_rss_bytes` is the peak resident memory of this process alone. With the CUDA prover the
//! proving is done by another process, SP1's GPU server, whose memory is not in that figure; on
//! Linux its own peak is read from `/proc` (`gpu_server_peak_rss_bytes`).
//!
//! Lines starting with `RESULT`, `REGION`, `OPCODE`, `SYSCALL` and `CHECKED` carry the figures that
//! `model/m2_guest.py` and `model/m3_checked.py` read. All but `CHECKED` are counts the executor
//! reported for this run; `CHECKED` is counted by the native run of the check.

use std::process::ExitCode;

use std::time::Instant;

use intgpt2_claim::{split_public_values, MODE_CHECKED, MODE_PLAIN};
use intgpt2_host::tamper::{self, Base, Expect, SplitMix64, TWISTS};
use intgpt2_host::{
    check_hints, checked_report, commitment, header, hex, hints_line, parse_request_file,
    pass_orders, pass_orders_line, require_semantics, AnyModel, Arch, Threaded,
};
use intgpt2_sp1::digest::{self, guest_hints_digest};
use intgpt2_sp1::prove::{
    check_program_at, checked_stdin, kind_of, peak_rss_bytes, program_file, program_of,
    proof_bytes, prove, recorded, Backend, Kind, Proved,
};
use intgpt2_sp1::tamper::{case_line, run_case};
use intgpt2_sp1::{
    check, client, execute, execute_raw_checked, guest_elf, hints, native, program_line_of,
};
use sha2::{Digest, Sha256};
use sp1_sdk::{Elf, HashableKey, SP1Stdin};

const USAGE: &str =
    "usage: intgpt2-sp1 execute --weights FILE --request FILE [--mode plain|checked] [--hints FILE] [--no-gas]\n       intgpt2-sp1 check   --weights FILE --request FILE --hints FILE\n       intgpt2-sp1 tamper  --weights FILE --request FILE [--only NAME,NAME...] [--native]\n       intgpt2-sp1 sweep   --weights FILE --request FILE (--all | --sample N | --per-kind N) [--seed S]\n       intgpt2-sp1 prove   --weights FILE --request FILE --hints FILE --proof OUT [--prover cpu|cuda|mock] [--kind compressed|core] [--count] [--log] [--any-program] [--unchecked]\n       intgpt2-sp1 prove-elf --elf FILE --proof OUT [--u32 N]... [--prover cpu|cuda|mock] [--kind compressed|core] [--log]\n       intgpt2-sp1 program [--arch gpt2|gemma3]\n       intgpt2-sp1 vkey    [--arch gpt2|gemma3]\n       intgpt2-sp1 digests [--fixtures DIR]";

/// A weights file of either architecture, parsed, or the text of why it is not one.
fn load(data: &[u8]) -> Result<AnyModel<'_>, String> {
    AnyModel::new(data).map_err(|e| format!("weights file: {e:?}"))
}

/// The architecture that `--arch` names after a command without a weights file; the integer GPT-2
/// if the option is not given.
fn arch_option(args: &[String]) -> Result<Arch, String> {
    match args {
        [] => Ok(Arch::Gpt2),
        [flag, name] if flag == "--arch" => Arch::ALL
            .into_iter()
            .find(|a| a.name() == name)
            .ok_or(format!("unknown architecture {name}\n{USAGE}")),
        _ => Err(USAGE.to_string()),
    }
}

/// Shows SP1's progress log on this process and, because it inherits the variable, on the GPU
/// server. Off unless `--log` is given.
fn start_log() {
    if std::env::var_os("RUST_LOG").is_none() {
        std::env::set_var("RUST_LOG", "info");
    }
    sp1_sdk::setup_logger();
}

/// Writes the proof file. The first thing that is done with a proof: making one can take hours, and
/// a check that fails afterwards must not lose it. Returns the size of the file.
fn write_proof(proved: &Proved, backend: Backend, proof_path: &str) -> Result<usize, String> {
    let bytes = proof_bytes(&proved.proof)?;
    std::fs::write(proof_path, &bytes).map_err(|e| format!("{proof_path}: {e}"))?;
    let kind = kind_of(&proved.proof.proof);
    let what = match backend {
        Backend::Mock => format!("a mock of a {kind} proof, which is no proof,"),
        Backend::Cpu | Backend::Cuda => format!("a {kind} proof"),
    };
    println!(
        "proof file: {} bytes, sha256 {}, {what} for SP1 circuit version {}",
        bytes.len(),
        hex(&Sha256::digest(&bytes)),
        proved.proof.sp1_version
    );
    Ok(bytes.len())
}

/// What `prove` and `prove-elf` print about a finished proof: what SP1's client found, the public
/// values and the memory. Returns the fields of the RESULT line that are the same for both.
fn finish(proved: &Proved, backend: Backend, proof_len: usize) -> String {
    match (&proved.verdict, backend) {
        (_, Backend::Mock) => println!(
            "SP1's mock client accepts it, which says nothing: it accepts every mock. A mock proof is no proof"
        ),
        (Ok(()), _) => println!("SP1's client: the proof verifies, with exit code 0"),
        (Err(e), _) => println!("SP1's client: REFUSED: {e}"),
    }
    let values = proved.proof.public_values.as_slice();
    println!("public values: {} bytes: {}", values.len(), hex(values));
    if let Ok((committed, digest)) = split_public_values(values) {
        println!(
            "committed: mode {} commitment {} semantics {} prompt {} tokens reply {} tokens",
            committed.mode,
            hex(&committed.commitment),
            String::from_utf8_lossy(&committed.semantics),
            committed.prompt.len(),
            committed.reply.len()
        );
        println!("committed: digest of the logits {}", hex(&digest));
    }
    let rss = peak_rss_bytes();
    println!("memory: peak resident memory of this process {rss} bytes; no other process is in this figure");
    let mut server = "none".to_string();
    for child in &proved.children {
        println!(
            "memory: child process {}: peak resident memory {} bytes, not included above",
            child.name, child.peak_rss_bytes
        );
        if child.name == "sp1-gpu-server" {
            server = child.peak_rss_bytes.to_string();
        }
    }
    if backend == Backend::Cuda && server == "none" {
        println!("memory: the GPU server is another process; its memory is not included and was not read");
    }
    format!(
        "client_s={:.3} setup_s={:.3} prove_s={:.3} sp1_verify_s={:.3} peak_rss_bytes={rss} gpu_server_peak_rss_bytes={server} proof_bytes={} public_values_bytes={} vkey={}",
        proved.client.as_secs_f64(),
        proved.setup.as_secs_f64(),
        proved.prove.as_secs_f64(),
        proved.check.as_secs_f64(),
        proof_len,
        values.len(),
        proved.vk.bytes32()
    )
}

/// `intgpt2-sp1 prove`: a proof of the guest in mode checked.
async fn prove_request(args: &[String]) -> Result<(), String> {
    let (mut weights, mut request, mut hints_file, mut out) = (None, None, None, None);
    let (mut backend, mut kind) = (Backend::Cpu, Kind::Compressed);
    let (mut count, mut log, mut any_program, mut unchecked) = (false, false, false, false);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--weights" => weights = it.next().cloned(),
            "--request" => request = it.next().cloned(),
            "--hints" => hints_file = it.next().cloned(),
            "--proof" => out = it.next().cloned(),
            "--prover" => backend = it.next().and_then(|v| Backend::parse(v)).ok_or(USAGE)?,
            "--kind" => kind = it.next().and_then(|v| Kind::parse(v)).ok_or(USAGE)?,
            "--count" => count = true,
            "--log" => log = true,
            "--any-program" => any_program = true,
            "--unchecked" => unchecked = true,
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let (weights, request) = (weights.ok_or(USAGE)?, request.ok_or(USAGE)?);
    let (hints_file, out) = (hints_file.ok_or(USAGE)?, out.ok_or(USAGE)?);

    // The program first: a proof of another guest is of no use to the verifier. Which program
    // it is follows from the weights file: the magic of the file names its architecture.
    let data = std::fs::read(&weights).map_err(|e| format!("{weights}: {e}"))?;
    let arch = Arch::of_file(&data).ok_or("weights file: Magic")?;
    let recorded = recorded(arch);
    println!("{}", program_line_of(arch));
    println!(
        "{}",
        check_program_at(&guest_elf(arch), &recorded, any_program, program_file(arch))?
    );

    let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
    let mut claim = parse_request_file(&text)?;
    claim.mode = MODE_CHECKED;
    let (p, r) = (claim.prompt.len(), claim.reply.len());
    let hint_bytes = std::fs::read(&hints_file).map_err(|e| format!("{hints_file}: {e}"))?;
    let hints_len = hint_bytes.len();

    // The native check of the hints, as `execute` makes it. Proving takes far longer than this,
    // and a guest that stops proves nothing about the request.
    let logits_digest = if unchecked {
        println!(
            "NOTE: --unchecked was given: the hints are not checked natively, and the run may stop"
        );
        None
    } else {
        let values = intgpt2_check::hints_from_bytes(&hint_bytes).ok_or(format!(
            "{hints_file}: the length is not a multiple of four bytes"
        ))?;
        println!("{}", hints_line(&values));
        let run = check_hints(&data, &claim, &values, digest::guest())
            .map_err(|e| format!("REJECTED natively: {e:?}"))?;
        println!("native check of the hints, as the guest makes it:");
        print!("{}", checked_report(&run));
        Some(digest::logits_digest(&run.logits))
    };

    // The executor, for the cycles and the prover gas of the same run.
    let counted = if count {
        let run = execute_raw_checked(
            &client().await,
            &claim.encode(),
            &data,
            hint_bytes.clone(),
            true,
        )
        .await;
        println!(
            "executor: exit code {}, {} bytes of public values, {} cycles, {} PGU, {:.3} s",
            run.exit_code().unwrap_or(u64::MAX),
            run.committed().len(),
            run.cycles(),
            run.gas().unwrap_or(0),
            run.wall.as_secs_f64()
        );
        format!("cycles={} gas={}", run.cycles(), run.gas().unwrap_or(0))
    } else {
        "cycles=not-counted gas=not-counted".to_string()
    };

    if log {
        start_log();
    }
    println!(
        "proving: prover {}, kind {}, prompt {p} reply {r}",
        backend.name(),
        kind.name()
    );
    let stdin = checked_stdin(&claim.encode(), &data, hint_bytes);
    let proved = prove(backend, guest_elf(arch), stdin, kind).await?;
    let proof_len = write_proof(&proved, backend, &out)?;
    if !any_program && proved.vk.bytes32() != recorded.vkey_bytes32 {
        return Err(format!(
            "the verifying key of the recorded guest program is {}, recorded is {}",
            proved.vk.bytes32(),
            recorded.vkey_bytes32
        ));
    }
    if !unchecked {
        if let Err(e) = &proved.verdict {
            return Err(format!("SP1's client refuses the proof it made: {e}"));
        }
        // The public values are the claim and the digest of the logits that the native run gave.
        let digest = intgpt2_verifier::compare(proved.proof.public_values.as_slice(), &claim)
            .map_err(|e| format!("MISMATCH {e}"))?;
        if Some(digest) != logits_digest {
            return Err(format!(
                "MISMATCH logits: the proof {}, native with hints {}",
                hex(&digest),
                hex(&logits_digest.unwrap_or_default())
            ));
        }
        println!("check: the public values are the claim and the digest of the native logits");
    }
    let fields = finish(&proved, backend, proof_len);
    println!(
        "RESULT prove prover={} kind={} mode=checked prompt={p} reply={r} weights_bytes={} hints_bytes={hints_len} {counted} {fields}",
        backend.name(),
        kind.name(),
        data.len()
    );
    Ok(())
}

/// `intgpt2-sp1 prove-elf`: a proof of another program, for the tests of the verifier.
async fn prove_elf(args: &[String]) -> Result<(), String> {
    let (mut elf, mut out) = (None, None);
    let (mut backend, mut kind, mut log) = (Backend::Cpu, Kind::Compressed, false);
    let mut stdin = SP1Stdin::new();
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--elf" => elf = it.next().cloned(),
            "--proof" => out = it.next().cloned(),
            "--u32" => {
                let n: u32 = it.next().and_then(|v| v.parse().ok()).ok_or(USAGE)?;
                stdin.write(&n);
            }
            "--prover" => backend = it.next().and_then(|v| Backend::parse(v)).ok_or(USAGE)?,
            "--kind" => kind = it.next().and_then(|v| Kind::parse(v)).ok_or(USAGE)?,
            "--log" => log = true,
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let (elf, out) = (elf.ok_or(USAGE)?, out.ok_or(USAGE)?);
    let bytes = std::fs::read(&elf).map_err(|e| format!("{elf}: {e}"))?;
    println!(
        "program: {} bytes, sha256 {}",
        bytes.len(),
        hex(&Sha256::digest(&bytes))
    );
    if log {
        start_log();
    }
    let proved = prove(backend, Elf::from(bytes), stdin, kind).await?;
    let proof_len = write_proof(&proved, backend, &out)?;
    let fields = finish(&proved, backend, proof_len);
    println!(
        "RESULT prove-elf prover={} kind={} {fields}",
        backend.name(),
        kind.name()
    );
    Ok(())
}

/// `intgpt2-sp1 tamper --native`: the tamper cases of a request, natively only, one `NATIVE` line
/// each. Until milestone M7 this was `intgpt2 tamper`; the lines are the same.
fn tamper_native(data: &[u8], base: &Base<'_>, start: Instant) -> Result<(), String> {
    print!("{}", header(data, &load(data)?));
    println!(
        "request prompt {} reply {}",
        base.claim.prompt.len(),
        base.claim.reply.len()
    );
    println!("{}", hints_line(&base.hints));
    let cases = base.cases()?;
    let mut passed = 0;
    for (i, case) in cases.iter().enumerate() {
        let inputs = base.inputs(&case.change)?;
        let found = tamper::native(
            &inputs.weights,
            &inputs.claim,
            &inputs.hint_bytes,
            base.digest,
        );
        let (ok, found) = match (&case.expect, found) {
            (Expect::Accept, Ok(_)) => (true, "accepted".to_string()),
            (Expect::Stop(want), Err(reason)) => (*want == reason, reason.to_string()),
            (_, Ok(_)) => (false, "accepted".to_string()),
            (_, Err(reason)) => (false, reason.to_string()),
        };
        passed += ok as usize;
        println!(
            "NATIVE {:02} {} {} | change: {} | expected: {} | native: {found}",
            i + 1,
            if ok { "pass" } else { "FAIL" },
            case.name,
            case.what,
            case.expect
        );
    }
    println!(
        "NATIVE cases={} passed={passed} failed={}",
        cases.len(),
        cases.len() - passed
    );
    eprintln!(
        "intgpt2-sp1 tamper --native: {} cases natively, {:.2} s (making the cases included)",
        cases.len(),
        start.elapsed().as_secs_f64()
    );
    if passed != cases.len() {
        return Err("a tamper case did not end as expected in the native run".to_string());
    }
    Ok(())
}

/// `intgpt2-sp1 sweep`: changed hints, natively. Until milestone M7 this was `intgpt2 sweep`; the
/// lines are the same.
fn sweep(args: &[String]) -> Result<(), String> {
    let (mut weights, mut request) = (None, None);
    let (mut all, mut sample, mut per_kind, mut seed) = (false, None, None, None);
    let mut it = args.iter();
    let number = |text: Option<&String>| -> Result<usize, String> {
        text.ok_or(USAGE.to_string())?
            .parse::<usize>()
            .map_err(|e| e.to_string())
    };
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--weights" => weights = it.next().cloned(),
            "--request" => request = it.next().cloned(),
            "--all" => all = true,
            "--sample" => sample = Some(number(it.next())?),
            "--per-kind" => per_kind = Some(number(it.next())?),
            "--seed" => {
                let text = it.next().ok_or(USAGE)?;
                seed = Some(text.parse::<u64>().map_err(|e| format!("--seed: {e}"))?);
            }
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let (weights, request) = (weights.ok_or(USAGE)?, request.ok_or(USAGE)?);
    let data = std::fs::read(&weights).map_err(|e| format!("{weights}: {e}"))?;
    let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
    let start = Instant::now();
    let base = Base::new(&data, &parse_request_file(&text)?, digest::guest())?;
    print!("{}", header(&data, &load(&data)?));
    println!(
        "request prompt {} reply {}",
        base.claim.prompt.len(),
        base.claim.reply.len()
    );
    println!("{}", hints_line(&base.hints));
    // The seed of the sample and of the changed values. Written down so that the same changes can
    // be made again.
    let seed = seed.unwrap_or(tamper::SWEEP_SEED);
    let mut rng = SplitMix64(seed);
    let (indices, how): (Vec<usize>, String) = match (all, sample, per_kind) {
        (true, None, None) => ((0..base.hints.len()).collect(), "all".to_string()),
        (false, Some(count), None) => (
            tamper::sample(base.hints.len(), count, &mut rng),
            "a sample over all hints".to_string(),
        ),
        (false, None, Some(count)) => (
            tamper::sample_per_kind(&base.layout, count, &mut rng),
            format!("a sample of {count} of each kind of product"),
        ),
        _ => {
            return Err(format!(
                "sweep needs one of --all, --sample N and --per-kind N\n{USAGE}"
            ))
        }
    };
    println!(
        "sweep: {} of {} hinted values, each changed in {} ways, one value changed at a time; {how}; seed {seed}",
        indices.len(),
        base.hints.len(),
        TWISTS.len()
    );
    let found = tamper::sweep(&base, indices, &TWISTS, rng.next());
    print!("{}", tamper::sweep_report(&found));
    eprintln!(
        "intgpt2-sp1 sweep: {} native checks, 1 thread, {:.2} s",
        found.tried,
        start.elapsed().as_secs_f64()
    );
    if found.tried != found.as_expected {
        return Err("a changed hint was not rejected by the expected check".to_string());
    }
    Ok(())
}

/// `intgpt2-sp1 check`: what the guest does with a hints file in mode checked, natively. Until
/// milestone M7 this was `intgpt2 check`; it now also prints the digest of the hints.
fn check_command(args: &[String]) -> Result<(), String> {
    let (mut weights, mut request, mut hints_file) = (None, None, None);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--weights" => weights = it.next().cloned(),
            "--request" => request = it.next().cloned(),
            "--hints" => hints_file = it.next().cloned(),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let (weights, request) = (weights.ok_or(USAGE)?, request.ok_or(USAGE)?);
    let hints_file = hints_file.ok_or(USAGE)?;
    let data = std::fs::read(&weights).map_err(|e| format!("{weights}: {e}"))?;
    let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
    let claim = parse_request_file(&text)?;
    if claim.commitment != commitment(&data) {
        return Err("the request names another weights file: the commitments differ".to_string());
    }
    let model = load(&data)?;
    require_semantics(&model, &claim)?;
    print!("{}", header(&data, &model));
    let positions = claim.prompt.len() + claim.reply.len();
    drop(model);
    let start = Instant::now();
    let bytes = std::fs::read(&hints_file).map_err(|e| format!("{hints_file}: {e}"))?;
    let hints = intgpt2_check::hints_from_bytes(&bytes).ok_or(format!(
        "{hints_file}: the length is not a multiple of four bytes"
    ))?;
    drop(bytes);
    println!("{}", hints_line(&hints));
    let run = check_hints(&data, &claim, &hints, digest::guest())
        .map_err(|e| format!("REJECTED {e:?}"))?;
    print!("{}", checked_report(&run));
    println!("ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply");
    // Milestone M12: the pass over every weight matrix in the order of the check and in the
    // order it had before, with the challenges of this run.
    let orders = pass_orders(&data, &claim, run.seed, &mut Threaded::new())?;
    println!("{}", pass_orders_line(&orders));
    if orders.differing != 0 {
        return Err("the two orders of the pass over a weight matrix give different values".to_string());
    }
    eprintln!(
        "intgpt2-sp1 check: {positions} positions, 1 thread, {:.2} s (weights file read before the clock started; reading {hints_file} included)",
        start.elapsed().as_secs_f64()
    );
    Ok(())
}

/// `intgpt2-sp1 tamper`: every tamper case of the request, natively and through the guest; with
/// `--native`, natively only.
async fn tamper(args: &[String]) -> Result<(), String> {
    let (mut weights, mut request, mut only, mut native_only) = (None, None, None, false);
    let mut it = args.iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--weights" => weights = it.next().cloned(),
            "--request" => request = it.next().cloned(),
            "--only" => only = Some(it.next().cloned().ok_or(USAGE)?),
            "--native" => native_only = true,
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    let (weights, request) = (weights.ok_or(USAGE)?, request.ok_or(USAGE)?);
    let data = std::fs::read(&weights).map_err(|e| format!("{weights}: {e}"))?;
    let text = std::fs::read_to_string(&request).map_err(|e| format!("{request}: {e}"))?;
    let start = Instant::now();
    let base = Base::new(&data, &parse_request_file(&text)?, digest::guest())?;
    if native_only {
        if only.is_some() {
            return Err(format!("--only and --native do not go together\n{USAGE}"));
        }
        return tamper_native(&data, &base, start);
    }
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
    match args.first().map(String::as_str) {
        Some("program") => {
            println!("{}", program_line_of(arch_option(&args[1..])?));
            return Ok(());
        }
        Some("vkey") => {
            let arch = arch_option(&args[1..])?;
            print!("{}", program_of(&client().await, arch).await?.format());
            return Ok(());
        }
        Some("tamper") => return tamper(&args[1..]).await,
        Some("check") => return check_command(&args[1..]),
        Some("digests") => {
            let dir = match &args[1..] {
                [] => "tests/fixtures".to_string(),
                [flag, dir] if flag == "--fixtures" => dir.clone(),
                _ => return Err(USAGE.to_string()),
            };
            print!(
                "{}",
                intgpt2_sp1::digest::vector_file(std::path::Path::new(&dir))?
            );
            return Ok(());
        }
        Some("sweep") => return sweep(&args[1..]),
        Some("prove") => return prove_request(&args[1..]).await,
        Some("prove-elf") => return prove_elf(&args[1..]).await,
        _ => {}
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
        let native_check = check_hints(&data, &claim, &values, digest::guest())
            .map_err(|e| format!("REJECTED natively: {e:?}"))?;
        println!("native check of the hints, as the guest makes it:");
        print!("{}", checked_report(&native_check));
        let bytes = intgpt2_check::hints_to_bytes(&values);
        (Some(bytes), Some(native_check))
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
        println!("committed: digest of the logits {}", hex(&digest));
    }

    let reference = native(&claim, &data)?;
    println!(
        "native: digest of the logits {}",
        hex(&digest::logits_digest(&reference.logits))
    );
    println!(
        "native: sha256 of the logits {}",
        hex(&reference.logits_digest)
    );
    println!(
        "native: attention weights {} zero {}",
        reference.attention_weights, reference.attention_zeros
    );
    let mut checks = check(&run, &claim, &reference).map_err(|e| format!("MISMATCH {e}"))?;
    if let Some(native_check) = checked_digest {
        // The digest of the hints: the guest's, made with SP1's precompile, and the native one.
        let hints_digest = native_check.hints_digest;
        match guest_hints_digest(&run.stderr) {
            Some(guest) if guest == hints_digest => checks.push(format!(
                "digest of the hints of the guest ({}) equals the native one: {}",
                digest::guest_name(),
                hex(&hints_digest)
            )),
            Some(guest) => {
                return Err(format!(
                    "MISMATCH digest of the hints: guest {}, native {}",
                    hex(&guest),
                    hex(&hints_digest)
                ))
            }
            None => {
                return Err(
                    "MISMATCH the guest wrote no digest of the hints on its standard error"
                        .to_string(),
                )
            }
        }
        // Three computations of the same logits: the guest with hinted products, the native code
        // with hinted products, and the native code that computes its products.
        if native_check.logits != reference.logits {
            return Err(format!(
                "MISMATCH logits: native with hints, sha256 {}; native, sha256 {}",
                hex(&native_check.logits_digest),
                hex(&reference.logits_digest)
            ));
        }
        checks.push(format!(
            "the logits of the native run with hinted products are those of the native run: sha256 {}",
            hex(&native_check.logits_digest)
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
