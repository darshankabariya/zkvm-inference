//! The SP1 side of the host: runs the guest of `crates/guest` in SP1's local executor and compares
//! what it commits with the native forward pass of `crates/host`, and since milestone M5 proves
//! it. In mode checked the guest gets a third input, the hints (`intgpt2_host::witness` makes
//! them).
//!
//! Since milestone M10 there are two guest programs, one per architecture: the guest of
//! `crates/guest` for the integer GPT-2 and the guest of `crates/guest-gemma3` for the integer
//! Gemma 3. Which one runs follows from the inputs ([`arch_of`]): a weights file is run by the
//! program of its architecture. Everything else here is the same code for both.
//!
//! SP1 API as read in the source of release 6.10.0 (commit d83ed91): `ProverClient::builder()
//! .light()` builds a client that executes but cannot prove; `client.execute(elf, stdin)` returns
//! the public values and an `ExecutionReport` with per-opcode counts, the prover gas and, with
//! the feature `profiling` of `sp1-sdk`, the totals of the cycle tracker. A guest that panics does
//! not make `execute` fail: the report carries a non-zero exit code, but only when gas estimation
//! is on ([`Run::exit_code`]); the message of the panic reaches the host on the guest's standard
//! error ([`Run::panic`]). What was read for this is in `research/evidence/sp1-findings.md`,
//! section H11.
//!
//! [`tamper`] runs the tamper cases of milestone M4 through the guest. [`prove`] proves the guest
//! (milestone M5).

pub mod digest;
pub mod prove;
pub mod tamper;

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use intgpt2_claim::{split_batch_public_values, Batch, Claim};
use intgpt2_host::{hex, reference, Arch, Reference, Threaded};
use sha2::{Digest, Sha256};
use sp1_sdk::{
    include_elf, Elf, ExecutionReport, LightProver, Prover, ProverClient, SP1PublicValues, SP1Stdin,
};

/// The guest program of the integer GPT-2 (`crates/guest`).
pub const GUEST_ELF: Elf = include_elf!("intgpt2-guest");
/// The guest program of the integer Gemma 3 (`crates/guest-gemma3`, milestone M10).
pub const GEMMA3_GUEST_ELF: Elf = include_elf!("intgemma3-guest");

/// The guest program of an architecture.
pub fn guest_elf(arch: Arch) -> Elf {
    match arch {
        Arch::Gpt2 => GUEST_ELF,
        Arch::Gemma3 => GEMMA3_GUEST_ELF,
    }
}

/// Which guest program runs the inputs it is given: that of the architecture the weights file is
/// of, by its magic. A weights file with neither magic, which the tamper tests make by changing
/// its first bytes, goes to the program that the claim names by its semantics identifier, so
/// that a changed file is refused by the guest of the model it was changed from; and inputs
/// that name no architecture at all go to the guest of the integer GPT-2, as before there were
/// two. Each guest still requires for itself that the claim names its semantics and that the
/// file is a valid one of its specification.
pub fn arch_of(claim_bytes: &[u8], weights_file: &[u8]) -> Arch {
    Arch::of_file(weights_file)
        .or_else(|| {
            Batch::decode(claim_bytes)
                .ok()
                .and_then(|batch| Arch::of_semantics(&batch.semantics))
        })
        .unwrap_or(Arch::Gpt2)
}

/// One line about the guest program this crate was built with: the size and the SHA-256 of its
/// ELF file. Cycle counts and prover gas are figures of that program, and SP1's prover gas
/// depends on the addresses its code lies at, so a record of a run names the program with this
/// line. The file is built to be the same in every folder the repository is checked out in
/// (`build.rs`; `../guest/Cargo.toml`; `tests/program.rs`).
///
/// This is a way to compare two builds. SP1's identity of a program is its verifying key; its hash
/// is in `crates/verifier/program.txt` beside this line's two figures ([`prove::program`]).
pub fn program_line() -> String {
    program_line_of(Arch::Gpt2)
}

/// [`program_line`] for the guest program of an architecture. The line of the integer GPT-2 is
/// as it was; the line of the integer Gemma 3 is the same line about its own file.
pub fn program_line_of(arch: Arch) -> String {
    let elf: &[u8] = &guest_elf(arch);
    format!(
        "PROGRAM bytes={} sha256={}",
        elf.len(),
        hex(&Sha256::digest(elf))
    )
}

/// One execution of the guest in SP1's executor.
pub struct Run {
    pub public_values: SP1PublicValues,
    pub report: ExecutionReport,
    /// Wall time of the `execute` call: loading the program, executing it, and (when gas is on)
    /// the gas estimation that runs alongside.
    pub wall: Duration,
    /// Whether SP1's gas estimation was on. Without it the report has no cycle count and no exit
    /// code.
    pub gas: bool,
    /// What the guest wrote to its standard error: SP1 hands the host the last 2 KiB of it.
    pub stderr: String,
}

/// A panic of the guest, as its standard error tells it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuestPanic {
    /// The source file that raised it, as the guest program names it: relative to the guest's
    /// workspace, for example `src/main.rs` or `check/src/checked.rs`.
    pub file: String,
    /// File, line and column.
    pub location: String,
    /// The message.
    pub message: String,
}

/// Reads a panic out of what a guest wrote to its standard error. The standard library of the
/// guest writes a line `thread '...' panicked at FILE:LINE:COLUMN:`, then the message, then a
/// line `stack backtrace:`; SP1's `sys_panic` writes the message once more before it halts with
/// exit code 1 (seen in the output of the runs; `crates/zkvm/entrypoint/src/syscalls/sys.rs` at
/// release 6.10.0 for the last step).
pub fn parse_panic(stderr: &str) -> Option<GuestPanic> {
    let (_, rest) = stderr.split_once("panicked at ")?;
    let (location, rest) = rest.split_once('\n')?;
    let location = location.strip_suffix(':').unwrap_or(location);
    let message = match rest.split_once("\nstack backtrace:") {
        Some((message, _)) => message,
        None => rest.trim_end_matches('\n'),
    };
    Some(GuestPanic {
        file: location.split(':').next().unwrap_or("").to_string(),
        location: location.to_string(),
        message: message.to_string(),
    })
}

impl Run {
    /// The exit code of the guest as SP1 reports it: 0 if it ran to its end, 1 for a panic, 3 if
    /// SP1 halted it for reading past its input. `None` for a run made with gas estimation off:
    /// at release 6.10.0 the exit code reaches the report through the gas-estimating executor,
    /// and without it the report holds 0 whatever the guest did (read in
    /// `crates/prover/src/worker/prover/execute.rs`, and measured: `tests/tamper.rs`).
    pub fn exit_code(&self) -> Option<u64> {
        self.gas.then_some(self.report.exit_code)
    }

    /// The panic of the guest, if its standard error tells of one.
    pub fn panic(&self) -> Option<GuestPanic> {
        parse_panic(&self.stderr)
    }

    /// RISC-V instructions executed, `ecall` included. This is what the documents call cycles.
    /// Zero when the run was made with gas estimation off: SP1 6.10.0 fills the opcode counts in
    /// the same pass that estimates gas.
    pub fn cycles(&self) -> u64 {
        self.report.total_instruction_count()
    }

    /// SP1's prover gas for the run, or `None` when gas estimation was off.
    pub fn gas(&self) -> Option<u64> {
        self.report.gas()
    }

    /// The cycle tracker: for every region the guest marked, its total cycles and how often it
    /// was entered. Sorted by name.
    pub fn regions(&self) -> BTreeMap<String, (u64, u64)> {
        self.report
            .cycle_tracker
            .iter()
            .map(|(name, cycles)| {
                let calls = self
                    .report
                    .invocation_tracker
                    .get(name)
                    .copied()
                    .unwrap_or(0);
                (name.clone(), (*cycles, calls))
            })
            .collect()
    }

    /// Calls of one precompile, by the name SP1 prints for it (for example `SHA_COMPRESS`).
    pub fn syscall(&self, name: &str) -> u64 {
        self.syscalls()
            .iter()
            .filter(|(code, _)| code == name)
            .map(|(_, count)| *count)
            .sum()
    }

    /// The syscalls the report counts, by the name SP1 prints for each, zero counts left out.
    /// At release 6.10.0 the report counts a syscall only if it has a table of its own
    /// (`crates/core/executor/src/vm/gas.rs`, `generate_report`), which the SHA-256 precompiles
    /// have. Every syscall is also one `ECALL` in the opcode counts.
    pub fn syscalls(&self) -> Vec<(String, u64)> {
        let mut v: Vec<(String, u64)> = self
            .report
            .syscall_counts
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(code, count)| (format!("{code:?}"), *count))
            .collect();
        v.sort();
        v
    }

    /// Executed instructions per opcode, largest first, zero counts left out.
    pub fn opcodes(&self) -> Vec<(String, u64)> {
        let mut v: Vec<(String, u64)> = self
            .report
            .opcode_counts
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(op, count)| (format!("{op:?}"), *count))
            .collect();
        v.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
        v
    }

    /// The public values as bytes.
    pub fn committed(&self) -> &[u8] {
        self.public_values.as_slice()
    }
}

/// A client that can execute but not prove. Enough for every measurement so far.
pub async fn client() -> LightProver {
    ProverClient::builder().light().build().await
}

/// Runs the guest on raw input: the bytes it reads as its claim, and the weights file. With `gas`
/// off SP1 skips gas estimation and the report has no cycle count.
pub async fn execute_raw(
    client: &LightProver,
    claim_bytes: &[u8],
    weights_file: &[u8],
    gas: bool,
) -> Run {
    execute_inputs(client, claim_bytes, weights_file, None, gas).await
}

/// Runs the guest on raw input with a third buffer, which mode checked reads as its hints: the
/// hinted values as little-endian int32.
pub async fn execute_raw_checked(
    client: &LightProver,
    claim_bytes: &[u8],
    weights_file: &[u8],
    hint_bytes: Vec<u8>,
    gas: bool,
) -> Run {
    execute_inputs(client, claim_bytes, weights_file, Some(hint_bytes), gas).await
}

/// The guest's input stream: the claim, the weights file and, if given, the hints, each one
/// buffer. The hints are moved into the stream, not copied: for a full request they are large.
async fn execute_inputs(
    client: &LightProver,
    claim_bytes: &[u8],
    weights_file: &[u8],
    hint_bytes: Option<Vec<u8>>,
    gas: bool,
) -> Run {
    let mut stdin = SP1Stdin::new();
    stdin.write_slice(claim_bytes);
    stdin.write_slice(weights_file);
    if let Some(hints) = hint_bytes {
        stdin.write_vec(hints);
    }
    let (stderr_tx, stderr_rx) = tokio::sync::watch::channel(String::new());
    let start = Instant::now();
    let (public_values, report) = client
        .execute(guest_elf(arch_of(claim_bytes, weights_file)), stdin)
        .calculate_gas(gas)
        .stderr(stderr_tx)
        .await
        .expect("SP1 executor returned an error");
    let stderr = stderr_rx.borrow().clone();
    Run {
        public_values,
        report,
        wall: start.elapsed(),
        gas,
        stderr,
    }
}

/// Runs the guest on a claim and a weights file: mode plain.
pub async fn execute(client: &LightProver, claim: &Claim, weights_file: &[u8], gas: bool) -> Run {
    execute_raw(client, &claim.encode(), weights_file, gas).await
}

/// Runs the guest on a claim, a weights file and hints: mode checked, if the claim says so.
pub async fn execute_checked(
    client: &LightProver,
    claim: &Claim,
    weights_file: &[u8],
    hints: &[i32],
    gas: bool,
) -> Run {
    let bytes = intgpt2_check::hints_to_bytes(hints);
    execute_raw_checked(client, &claim.encode(), weights_file, bytes, gas).await
}

/// The hints of a claim, from the native forward pass on all cores.
pub fn hints(claim: &Claim, weights_file: &[u8]) -> Result<Vec<i32>, String> {
    intgpt2_host::witness(
        weights_file,
        &claim.prompt,
        &claim.reply,
        &mut Threaded::new(),
    )
    .map(|w| w.hints)
}

/// Compares an accepted run with the batch it was given and with the native forward pass of
/// each of its requests. Returns one line per check that passed, or what differs. For a batch of
/// one request the lines are those of [`check`] before there were batches.
pub fn check_batch(run: &Run, batch: &Batch, natives: &[Reference]) -> Result<Vec<String>, String> {
    // With gas estimation off SP1 reports no exit code. The guest commits its public values as
    // its last step, so public values that are the claim and its digests say that it got there.
    if let Some(code) = run.exit_code().filter(|code| *code != 0) {
        return Err(format!("the guest stopped with exit code {code}"));
    }
    let (committed, digests) = split_batch_public_values(run.committed())
        .map_err(|e| format!("the public values are not a claim and a digest: {e:?}"))?;
    if &committed != batch {
        return Err("the committed claim is not the claim the guest was given".to_string());
    }
    let n = batch.requests.len();
    assert_eq!(natives.len(), n, "one native reference for each request");
    let which = |i: usize| {
        if n == 1 {
            String::new()
        } else {
            format!("request {i} of {n}: ")
        }
    };
    let mut lines = vec![format!(
        "public values are the claim as given: {} bytes, then {}",
        batch.encode().len(),
        if n == 1 {
            "a digest of 32 bytes".to_string()
        } else {
            format!("{n} digests of 32 bytes, one for each request")
        }
    )];
    for (i, ((request, native), digest)) in batch.requests.iter().zip(natives).zip(&digests).enumerate() {
        if !native.accepts(&request.reply) {
            return Err(format!(
                "{}the guest accepted a reply that is not the native greedy reply",
                which(i)
            ));
        }
        // The guest commits SP1's Poseidon2 digest of the logits since milestone M7.
        let want = digest::logits_digest(&native.logits);
        if *digest != want {
            return Err(format!(
                "{}logits: guest {}, native {}",
                which(i),
                hex(digest),
                hex(&want)
            ));
        }
        lines.push(format!(
            "{}reply accepted by the guest is the native greedy reply: {} tokens",
            which(i),
            request.reply.len()
        ));
        lines.push(format!(
            "{}digest of the logits equals native: {}; the native logits have the sha256 {}",
            which(i),
            hex(digest),
            hex(&native.logits_digest)
        ));
    }
    Ok(lines)
}

/// Compares an accepted run with the claim it was given and with the native forward pass.
/// Returns one line per check that passed, or what differs.
pub fn check(run: &Run, claim: &Claim, native: &Reference) -> Result<Vec<String>, String> {
    check_batch(run, &Batch::of(claim), std::slice::from_ref(native))
}

/// The native reference for a claim, on all cores.
pub fn native(claim: &Claim, weights_file: &[u8]) -> Result<Reference, String> {
    reference(
        weights_file,
        &claim.prompt,
        &claim.reply,
        &mut Threaded::new(),
    )
}
