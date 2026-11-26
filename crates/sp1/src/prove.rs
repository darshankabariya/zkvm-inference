//! Proving (milestone M5): the guest of `crates/guest` in mode checked, proved with SP1's CPU
//! prover, its CUDA prover or its mock.
//!
//! SP1 API as read in the source of release 6.10.0 (commit d83ed91): a client
//! (`ProverClient::builder().cpu()`, `.cuda()`, `.mock()`) sets up a key for a program, proves a
//! run of it on an input and verifies the result. Two kinds of proof matter here
//! (`SP1ProofMode`): a *core* proof is a list of shard proofs and grows with the run; a
//! *compressed* one has a size that does not. `crates/verifier` uses SP1's crate `sp1-verifier`,
//! which verifies compressed proofs and not core ones, so compressed is the kind this build is
//! about; core is here because it is the part of proving that a compressed proof contains.
//!
//! What a proof is checked with. [`prove_with`] asks SP1's own client once, which is part of the
//! prover's software. The verifier of this project is `crates/verifier`: it needs no prover and
//! is run as a command of its own (`intgpt2-verify`).
//!
//! The CUDA prover compiles only with the feature `cuda` of this crate and runs only on x86-64
//! Linux: the SDK starts a server, `~/.sp1/bin/sp1-gpu-server`, as a child process and talks to
//! it over a socket (`crates/cuda/src/server.rs`, `client.rs`). Its memory is not part of the
//! memory of this process; on Linux [`children`] reads its peak from `/proc`.
//!
//! A mock proof is no proof: SP1's mock prover runs the executor and fills a proof with zeros,
//! and its `verify` accepts every core and compressed proof (`crates/sdk/src/mock/mod.rs`). It is
//! here to try the command without proving. `crates/verifier` must refuse one.

use std::time::{Duration, Instant};

use intgpt2_verifier::program::Program;
use sha2::{Digest, Sha256};
use sp1_sdk::{
    Elf, HashableKey, LightProver, ProveRequest, Prover, ProverClient, ProvingKey, SP1Proof,
    SP1ProofWithPublicValues, SP1Stdin, SP1VerifyingKey, SP1_CIRCUIT_VERSION,
};

use crate::guest_elf;
use intgpt2_host::Arch;

/// The kind of proof to make.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Compressed,
    Core,
}

impl Kind {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "compressed" => Some(Kind::Compressed),
            "core" => Some(Kind::Core),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Compressed => "compressed",
            Kind::Core => "core",
        }
    }
}

/// The prover to use.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    Cpu,
    Cuda,
    Mock,
}

impl Backend {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "cpu" => Some(Backend::Cpu),
            "cuda" => Some(Backend::Cuda),
            "mock" => Some(Backend::Mock),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Backend::Cpu => "cpu",
            Backend::Cuda => "cuda",
            Backend::Mock => "mock",
        }
    }
}

/// A proof and how it was made.
pub struct Proved {
    pub proof: SP1ProofWithPublicValues,
    pub vk: SP1VerifyingKey,
    /// Building the client, which includes its tables and, for the CUDA prover, starting the
    /// server.
    pub client: Duration,
    /// Making the key of the program.
    pub setup: Duration,
    /// Proving: executing the program, the core proof and, for a compressed proof, the recursion.
    pub prove: Duration,
    /// What SP1's own client says about the proof when asked with no expected exit code, which
    /// makes it require 0. For a mock proof this says nothing.
    pub verdict: Result<(), String>,
    /// How long that took.
    pub check: Duration,
    /// The processes this one had started and that were still running when the proof was made:
    /// with the CUDA prover, SP1's GPU server, which ends when the client is dropped. Linux only.
    pub children: Vec<ProcessStatus>,
}

/// The guest's input stream in mode checked: the claim, the weights file, the hints.
pub fn checked_stdin(claim_bytes: &[u8], weights_file: &[u8], hint_bytes: Vec<u8>) -> SP1Stdin {
    let mut stdin = SP1Stdin::new();
    stdin.write_slice(claim_bytes);
    stdin.write_slice(weights_file);
    stdin.write_vec(hint_bytes);
    stdin
}

/// Sets up the key, proves, and asks SP1's own client about the proof once.
pub async fn prove_with<P: Prover>(
    client: &P,
    built: Duration,
    elf: Elf,
    stdin: SP1Stdin,
    kind: Kind,
) -> Result<Proved, String> {
    let start = Instant::now();
    let pk = client
        .setup(elf)
        .await
        .map_err(|e| format!("setting up the key: {e}"))?;
    let setup = start.elapsed();
    let start = Instant::now();
    let request = client.prove(&pk, stdin);
    let request = match kind {
        Kind::Compressed => request.compressed(),
        Kind::Core => request.core(),
    };
    let proof = request.await.map_err(|e| format!("proving: {e}"))?;
    let prove = start.elapsed();
    let children = children();
    let start = Instant::now();
    let verdict = client
        .verify(&proof, pk.verifying_key(), None)
        .map_err(|e| e.to_string());
    Ok(Proved {
        proof,
        vk: pk.verifying_key().clone(),
        client: built,
        setup,
        prove,
        verdict,
        check: start.elapsed(),
        children,
    })
}

/// Proves with the prover asked for.
pub async fn prove(
    backend: Backend,
    elf: Elf,
    stdin: SP1Stdin,
    kind: Kind,
) -> Result<Proved, String> {
    let start = Instant::now();
    match backend {
        Backend::Cpu => {
            let client = ProverClient::builder().cpu().build().await;
            prove_with(&client, start.elapsed(), elf, stdin, kind).await
        }
        Backend::Mock => {
            let client = ProverClient::builder().mock().build().await;
            prove_with(&client, start.elapsed(), elf, stdin, kind).await
        }
        #[cfg(feature = "cuda")]
        Backend::Cuda => {
            let client = ProverClient::builder().cuda().build().await;
            prove_with(&client, start.elapsed(), elf, stdin, kind).await
        }
        #[cfg(not(feature = "cuda"))]
        Backend::Cuda => Err(
            "this build has no CUDA prover: build crates/sp1 with --features cuda, on x86-64 Linux"
                .to_string(),
        ),
    }
}

/// The kind of a proof in a word.
pub fn kind_of(proof: &SP1Proof) -> &'static str {
    match proof {
        SP1Proof::Core(_) => "core",
        SP1Proof::Compressed(_) => "compressed",
        SP1Proof::Plonk(_) => "plonk",
        SP1Proof::Groth16(_) => "groth16",
    }
}

/// The verifying key of a program, made by SP1's client that cannot prove.
pub async fn verifying_key(client: &LightProver, elf: Elf) -> Result<SP1VerifyingKey, String> {
    client
        .setup(elf)
        .await
        .map(|pk| pk.verifying_key().clone())
        .map_err(|e| format!("setting up the key: {e}"))
}

/// The tracked file of the guest program of the integer Gemma 3 (milestone M10), in the format of
/// `crates/verifier/program.txt`. `crates/verifier-gemma3` is the verifier built with it.
pub const GEMMA3_PROGRAM_FILE: &str = include_str!("../../verifier-gemma3/program.txt");

/// Where the tracked file of an architecture's guest program lies.
pub fn program_file(arch: Arch) -> &'static str {
    match arch {
        Arch::Gpt2 => "crates/verifier/program.txt",
        Arch::Gemma3 => "crates/verifier-gemma3/program.txt",
    }
}

/// The recorded guest program of an architecture: what its tracked file says.
pub fn recorded(arch: Arch) -> Program {
    match arch {
        Arch::Gpt2 => Program::recorded(),
        Arch::Gemma3 => Program::parse(GEMMA3_PROGRAM_FILE)
            .expect("the tracked program.txt of the integer Gemma 3 is well formed (a test reads it)"),
    }
}

/// The guest program of this build as `crates/verifier/program.txt` records it: the size and the
/// SHA-256 of its ELF file and the hash of its verifying key.
pub async fn program(client: &LightProver) -> Result<Program, String> {
    program_of(client, Arch::Gpt2).await
}

/// [`program`] for the guest program of an architecture.
pub async fn program_of(client: &LightProver, arch: Arch) -> Result<Program, String> {
    let vk = verifying_key(client, guest_elf(arch)).await?;
    let elf: &[u8] = &guest_elf(arch);
    Ok(Program {
        sp1: sp1_primitives::SP1_CRATE_VERSION.to_string(),
        circuit: SP1_CIRCUIT_VERSION.to_string(),
        elf_bytes: elf.len() as u64,
        elf_sha256: intgpt2_host::hex(&Sha256::digest(elf)),
        vkey: vk.hash_u32(),
        vkey_bytes32: vk.bytes32(),
    })
}

/// Is `elf` the recorded guest program? A line to print if it may be proved, an error if not:
/// another program is proved only if `any_program` asks for that.
pub fn check_program(elf: &[u8], recorded: &Program, any_program: bool) -> Result<String, String> {
    check_program_at(elf, recorded, any_program, program_file(Arch::Gpt2))
}

/// [`check_program`] with the path of the tracked file that `recorded` was read from, for the
/// line it prints.
pub fn check_program_at(
    elf: &[u8],
    recorded: &Program,
    any_program: bool,
    file: &str,
) -> Result<String, String> {
    let sha256 = intgpt2_host::hex(&Sha256::digest(elf));
    if elf.len() as u64 == recorded.elf_bytes && sha256 == recorded.elf_sha256 {
        return Ok(format!("the guest program is the recorded one ({file})"));
    }
    if any_program {
        return Ok(
            "NOTE: the guest program is not the recorded one; --any-program was given".to_string(),
        );
    }
    Err(format!(
        "the guest program is not the recorded one ({} bytes, sha256 {}): nothing is proved",
        recorded.elf_bytes, recorded.elf_sha256
    ))
}

/// The bytes of the proof file: what `SP1ProofWithPublicValues::save` writes.
pub fn proof_bytes(proof: &SP1ProofWithPublicValues) -> Result<Vec<u8>, String> {
    bincode::serialize(proof).map_err(|e| format!("encoding the proof: {e}"))
}

/// Peak resident memory of this process in bytes, as the system counts it. Other processes are
/// not included.
pub fn peak_rss_bytes() -> u64 {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    // SAFETY: getrusage writes a struct rusage to the address it is given, which is one; all its
    // fields are integers, for which all bytes zero is a value.
    let maxrss = unsafe {
        if libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) != 0 {
            return 0;
        }
        usage.assume_init().ru_maxrss
    };
    // macOS reports bytes, Linux units of 1024 bytes.
    let unit = if cfg!(target_os = "macos") { 1 } else { 1024 };
    maxrss as u64 * unit
}

/// A process as `/proc/PID/status` describes it on Linux.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProcessStatus {
    /// The name, of which Linux keeps the first 15 bytes.
    pub name: String,
    pub parent: u32,
    /// Peak resident memory in bytes.
    pub peak_rss_bytes: u64,
}

/// Reads the text of a `/proc/PID/status` file. `None` for a process without the three lines,
/// such as a kernel thread.
pub fn parse_status(text: &str) -> Option<ProcessStatus> {
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
            .map(str::trim)
    };
    let kib: u64 = field("VmHWM")?.strip_suffix("kB")?.trim().parse().ok()?;
    Some(ProcessStatus {
        name: field("Name")?.to_string(),
        parent: field("PPid")?.parse().ok()?,
        peak_rss_bytes: kib * 1024,
    })
}

/// The processes this one has started and that are still running, with the peak of their resident
/// memory. Read from `/proc`, so empty on a system that has none, such as macOS.
pub fn children() -> Vec<ProcessStatus> {
    let me = std::process::id();
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .flatten()
        .filter(|e| {
            e.file_name()
                .to_string_lossy()
                .bytes()
                .all(|b| b.is_ascii_digit())
        })
        .filter_map(|e| std::fs::read_to_string(e.path().join("status")).ok())
        .filter_map(|text| parse_status(&text))
        .filter(|p| p.parent == me)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GUEST_ELF;

    #[test]
    fn the_status_of_a_process_is_read_from_its_three_lines() {
        // Made up in the format of proc_pid_status(5).
        let text = "Name:\tsp1-gpu-server\nUmask:\t0022\nState:\tS (sleeping)\nPid:\t4242\n\
                    PPid:\t4240\nVmPeak:\t 9000000 kB\nVmHWM:\t 1234567 kB\nVmRSS:\t 1000000 kB\n";
        assert_eq!(
            parse_status(text),
            Some(ProcessStatus {
                name: "sp1-gpu-server".to_string(),
                parent: 4240,
                peak_rss_bytes: 1_234_567 * 1024,
            })
        );
        // A kernel thread has no memory of its own.
        assert_eq!(parse_status("Name:\tkthreadd\nPPid:\t0\n"), None);
        assert_eq!(parse_status(""), None);
    }

    #[test]
    fn this_process_has_a_peak_and_it_is_in_bytes() {
        // Touch 64 MiB, so that the peak is at least that.
        let buffer = vec![1u8; 64 << 20];
        assert!(
            std::hint::black_box(&buffer)
                .iter()
                .map(|b| u64::from(*b))
                .sum::<u64>()
                > 0
        );
        let peak = peak_rss_bytes();
        assert!(peak >= 64 << 20, "{peak}");
        assert!(peak < 1 << 40, "{peak}");
    }

    #[test]
    fn only_the_recorded_program_is_proved_unless_asked_otherwise() {
        let elf: &[u8] = &GUEST_ELF;
        let recorded = Program::recorded();
        assert!(check_program(elf, &recorded, false).is_ok());
        // One byte of the program changed; the program one byte longer; another recorded program.
        let mut changed = elf.to_vec();
        changed[elf.len() / 2] ^= 1;
        let longer = [elf, &[0]].concat();
        for other in [&changed[..], &longer[..], &[]] {
            let refused = check_program(other, &recorded, false).unwrap_err();
            assert!(refused.contains("nothing is proved"), "{refused}");
            assert!(check_program(other, &recorded, true)
                .unwrap()
                .starts_with("NOTE"));
        }
        let mut moved = recorded.clone();
        moved.elf_sha256 = "0".repeat(64);
        assert!(check_program(elf, &moved, false).is_err());
    }

    #[test]
    fn names_read_back() {
        for kind in [Kind::Compressed, Kind::Core] {
            assert_eq!(Kind::parse(kind.name()), Some(kind));
        }
        for backend in [Backend::Cpu, Backend::Cuda, Backend::Mock] {
            assert_eq!(Backend::parse(backend.name()), Some(backend));
        }
        assert_eq!(Kind::parse("groth16"), None);
        assert_eq!(Backend::parse("network"), None);
    }
}
