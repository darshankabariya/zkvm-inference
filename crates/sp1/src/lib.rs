//! The SP1 side of the host: runs the guest of `crates/guest` in SP1's local executor (no
//! proving) and compares what it commits with the native forward pass of `crates/host`. In mode
//! checked the guest gets a third input, the hints (`intgpt2_host::witness` makes them).
//!
//! SP1 API as read in the source of release 6.10.0 (commit d83ed91): `ProverClient::builder()
//! .light()` builds a client that executes but cannot prove; `client.execute(elf, stdin)` returns
//! the public values and an `ExecutionReport` with per-opcode counts, the prover gas and, with
//! the feature `profiling` of `sp1-sdk`, the totals of the cycle tracker. A guest that panics does
//! not make `execute` fail: the report carries a non-zero exit code.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use intgpt2_claim::{split_public_values, Claim};
use intgpt2_host::{hex, reference, Reference, Threaded};
use sha2::{Digest, Sha256};
use sp1_sdk::{
    include_elf, Elf, ExecutionReport, LightProver, Prover, ProverClient, SP1PublicValues, SP1Stdin,
};

pub const GUEST_ELF: Elf = include_elf!("intgpt2-guest");

/// SHA-256 of the parts of a guest program that SP1's executor runs: the entry point, then every
/// load segment and note segment, each as its program header followed by its bytes in the file.
/// Those are what SP1 6.10.0 takes from the file to build the program and its first memory
/// (`Elf::decode`, `crates/core/executor/src/disassembler/elf.rs`).
///
/// Why not the SHA-256 of the file: the file also holds a symbol table, which is not loaded, and
/// the names in it carry hashes that cargo derives from the absolute paths of `crates/model`,
/// `crates/claim` and `crates/check`, which lie outside the guest's workspace. So the file still
/// differs from one checkout to the next, in those names only, while this digest does not
/// (`build.rs`; `tests/program.rs`). Two checkouts that print the same digest run the same
/// instructions at the same addresses on the same first memory.
///
/// This is a way to compare two builds. It is not SP1's identity of a program, the verification
/// key, which needs the prover's set-up and was not computed.
pub fn loaded_digest(elf: &[u8]) -> Result<[u8; 32], String> {
    const PT_LOAD: u32 = 1;
    const PT_NOTE: u32 = 4;
    const PROGRAM_HEADER: usize = 56;
    let field = |at: usize, len: usize| -> Result<u64, String> {
        let bytes = at
            .checked_add(len)
            .and_then(|end| elf.get(at..end))
            .ok_or("the file ends inside a header")?;
        Ok(bytes
            .iter()
            .rev()
            .fold(0u64, |value, byte| (value << 8) | u64::from(*byte)))
    };
    // 64-bit, little-endian: the only kind the Succinct toolchain writes for this target.
    if elf.get(..6) != Some(&[0x7f, b'E', b'L', b'F', 2, 1][..]) {
        return Err("not a 64-bit little-endian ELF file".to_string());
    }
    let entry = field(24, 8)?;
    let headers_at = field(32, 8)? as usize;
    let header_size = field(54, 2)? as usize;
    let headers = field(56, 2)? as usize;
    if header_size != PROGRAM_HEADER {
        return Err(format!("program headers of {header_size} bytes"));
    }
    let mut hasher = Sha256::new();
    hasher.update(entry.to_le_bytes());
    for index in 0..headers {
        let at = headers_at
            .checked_add(index * PROGRAM_HEADER)
            .ok_or("program header offset out of range")?;
        let kind = field(at, 4)? as u32;
        if kind != PT_LOAD && kind != PT_NOTE {
            continue;
        }
        let (offset, size) = (field(at + 8, 8)? as usize, field(at + 32, 8)? as usize);
        let segment = offset
            .checked_add(size)
            .and_then(|end| elf.get(offset..end))
            .ok_or("a segment lies outside the file")?;
        hasher.update(&elf[at..at + PROGRAM_HEADER]);
        hasher.update(segment);
    }
    Ok(hasher.finalize().into())
}

/// One line about the guest program this crate was built with: the size and SHA-256 of the file,
/// and the digest of what the executor loads from it (`loaded_digest`).
pub fn program_line() -> Result<String, String> {
    let elf: &[u8] = &GUEST_ELF;
    Ok(format!(
        "PROGRAM file_bytes={} file_sha256={} loaded_sha256={}",
        elf.len(),
        hex(&Sha256::digest(elf)),
        hex(&loaded_digest(elf)?)
    ))
}

/// One execution of the guest in SP1's executor.
pub struct Run {
    pub public_values: SP1PublicValues,
    pub report: ExecutionReport,
    /// Wall time of the `execute` call: loading the program, executing it, and (when gas is on)
    /// the gas estimation that runs alongside.
    pub wall: Duration,
}

impl Run {
    /// 0 if the guest ran to its end; SP1 reports a panic as 1.
    pub fn exit_code(&self) -> u64 {
        self.report.exit_code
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
    let start = Instant::now();
    let (public_values, report) = client
        .execute(GUEST_ELF, stdin)
        .calculate_gas(gas)
        .await
        .expect("SP1 executor returned an error");
    Run {
        public_values,
        report,
        wall: start.elapsed(),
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

/// Compares an accepted run with the claim it was given and with the native forward pass.
/// Returns one line per check that passed, or what differs.
pub fn check(run: &Run, claim: &Claim, native: &Reference) -> Result<Vec<String>, String> {
    if run.exit_code() != 0 {
        return Err(format!(
            "the guest stopped with exit code {}",
            run.exit_code()
        ));
    }
    let (committed, digest) = split_public_values(run.committed())
        .map_err(|e| format!("the public values are not a claim and a digest: {e:?}"))?;
    if &committed != claim {
        return Err("the committed claim is not the claim the guest was given".to_string());
    }
    if !native.accepts(&claim.reply) {
        return Err("the guest accepted a reply that is not the native greedy reply".to_string());
    }
    if digest != native.logits_digest {
        return Err(format!(
            "logits: guest {}, native {}",
            hex(&digest),
            hex(&native.logits_digest)
        ));
    }
    Ok(vec![
        format!(
            "public values are the claim as given: {} bytes, then a digest of 32 bytes",
            claim.encode().len()
        ),
        format!(
            "reply accepted by the guest is the native greedy reply: {} tokens",
            claim.reply.len()
        ),
        format!("sha256 of the logits equals native: {}", hex(&digest)),
    ])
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
