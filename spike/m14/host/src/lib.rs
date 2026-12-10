//! Host side of the M14 spike: builds the input of each measurement, runs the guest in SP1's
//! executor with gas estimation on, and checks what the guest commits against the same computation
//! made natively.
//!
//! Every measurement is two runs of the same program that differ only in the length of one buffer:
//! none of the measured thing, and `n` of it (paths, rounds, values or bytes). The difference of the
//! cycles and of the prover gas of the two runs, over `n`, is the cost of one (the method of
//! milestone M0, `research/runs/M0-exit-test.md`).
//!
//! SP1 API as read in the source of version 6.10.0 (commit d83ed91): `ProverClient::builder()
//! .light()` builds a client that executes and verifies but cannot prove; `client.execute(elf,
//! stdin).calculate_gas(true)` returns the public values and an `ExecutionReport` with the cycles,
//! the calls of each precompile, the prover gas and the exit code. SP1 6.10.0 reports the exit code
//! only with gas estimation on (`research/evidence/sp1-findings.md`, H11), so every run here has it on.

use std::time::{Duration, Instant};

use m14_verify::field::{Ext, Gl2, Kb4, M61, Q};
use m14_verify::merkle::{self, P2Digest, ShaDigest};
use m14_verify::transcript::{self, P2Transcript, Perm16, ShaTranscript, Transcript};
use m14_verify::{eq, sumcheck, SplitMix64};
use sha2::{Digest, Sha256};
use slop_algebra::{AbstractField, PrimeField32};
use slop_symmetric::Permutation;
use sp1_primitives::{poseidon2_init, SP1Field, SP1Perm};
use sp1_sdk::{
    include_elf, Elf, ExecutionReport, LightProver, Prover, ProverClient, SP1PublicValues, SP1Stdin,
};

pub const GUEST_ELF: Elf = include_elf!("m14-guest");

/// One execution of the guest in SP1's executor.
pub struct Run {
    pub public_values: SP1PublicValues,
    pub report: ExecutionReport,
    pub wall: Duration,
}

impl Run {
    /// RISC-V instructions executed, `ecall` included: what the documents call cycles.
    pub fn cycles(&self) -> u64 {
        self.report.total_instruction_count()
    }

    pub fn gas(&self) -> u64 {
        self.report.gas().expect("gas estimation was on")
    }

    pub fn exit_code(&self) -> u32 {
        self.report.exit_code as u32
    }

    /// Calls of one precompile, by the name SP1 prints for it (for example `POSEIDON2`).
    pub fn syscall(&self, name: &str) -> u64 {
        self.report
            .syscall_counts
            .iter()
            .filter(|(code, _)| format!("{code:?}") == name)
            .map(|(_, count)| *count)
            .sum()
    }

    pub fn committed(&self) -> Vec<u8> {
        self.public_values.as_slice().to_vec()
    }
}

pub async fn client() -> LightProver {
    ProverClient::builder().light().build().await
}

/// Execute the guest on `stdin`, with gas estimation on.
pub async fn execute(client: &LightProver, stdin: SP1Stdin) -> Run {
    let start = Instant::now();
    let (public_values, report) = client
        .execute(GUEST_ELF, stdin)
        .calculate_gas(true)
        .await
        .expect("SP1 executor returned an error");
    Run {
        public_values,
        report,
        wall: start.elapsed(),
    }
}

/// The guest program as built: its size and SHA-256.
pub fn program() -> (usize, String) {
    let bytes: &[u8] = &GUEST_ELF;
    (bytes.len(), hex(&Sha256::digest(bytes)))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// -------------------------------------------------------------------------------------------------
// SP1's Poseidon2, natively
// -------------------------------------------------------------------------------------------------

/// SP1's Poseidon2 permutation computed natively with SP1's own constants, as SP1's executor
/// computes the precompile (`sp1-core-executor` 6.10.0, `src/minimal/precompiles/poseidon2.rs`) and
/// as `crates/sp1/src/digest.rs` does for the check of the repository. No constant of the
/// permutation is written down here.
pub struct Native {
    perm: SP1Perm,
    state: [u32; 16],
}

impl Native {
    pub fn new() -> Self {
        Native {
            perm: poseidon2_init(),
            state: [0; 16],
        }
    }
}

impl Default for Native {
    fn default() -> Self {
        Self::new()
    }
}

impl Perm16 for Native {
    fn state(&mut self) -> &mut [u32; 16] {
        &mut self.state
    }

    fn permute(&mut self) {
        self.state = self
            .perm
            .permute(self.state.map(SP1Field::from_canonical_u32))
            .map(|x| x.as_canonical_u32());
    }
}

// -------------------------------------------------------------------------------------------------
// Words as the guest reads them
// -------------------------------------------------------------------------------------------------

/// A machine word written little-endian into an input buffer, as the guest views it in place.
pub trait LeWord: Copy {
    fn put(self, out: &mut Vec<u8>);
}

impl LeWord for u32 {
    fn put(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}

impl LeWord for u64 {
    fn put(self, out: &mut Vec<u8>) {
        out.extend_from_slice(&self.to_le_bytes());
    }
}

fn put_element<F: Ext>(x: F, out: &mut Vec<u8>)
where
    F::Word: LeWord,
{
    let mut w = vec![F::Word::default(); F::WORDS];
    x.to_words(&mut w);
    for v in w {
        v.put(out);
    }
}

fn element_bytes<F: Ext>(x: F) -> Vec<u8> {
    let mut b = [0u8; 16];
    x.to_bytes(&mut b);
    b[..F::BYTES].to_vec()
}

fn u32s_to_bytes(w: &[u32]) -> Vec<u8> {
    w.iter().flat_map(|v| v.to_le_bytes()).collect()
}

// -------------------------------------------------------------------------------------------------
// What a measurement records
// -------------------------------------------------------------------------------------------------

pub const PRECOMPILES: [&str; 3] = ["POSEIDON2", "SHA_EXTEND", "SHA_COMPRESS"];

/// Two runs of one measurement: without the measured thing and with `units` of it.
pub struct Cost {
    /// `kind key=value ...`, the start of the RESULT line.
    pub label: String,
    pub unit: &'static str,
    pub units: u64,
    pub cycles_0: u64,
    pub gas_0: u64,
    pub cycles_n: u64,
    pub gas_n: u64,
    pub calls_0: [u64; 3],
    pub calls_n: [u64; 3],
    pub wall_n: Duration,
}

impl Cost {
    pub fn from_runs(label: String, unit: &'static str, units: u64, r0: &Run, rn: &Run) -> Self {
        Cost {
            label,
            unit,
            units,
            cycles_0: r0.cycles(),
            gas_0: r0.gas(),
            cycles_n: rn.cycles(),
            gas_n: rn.gas(),
            calls_0: PRECOMPILES.map(|p| r0.syscall(p)),
            calls_n: PRECOMPILES.map(|p| rn.syscall(p)),
            wall_n: rn.wall,
        }
    }

    pub fn cycles_per_unit(&self) -> f64 {
        (self.cycles_n as f64 - self.cycles_0 as f64) / self.units as f64
    }

    pub fn gas_per_unit(&self) -> f64 {
        (self.gas_n as f64 - self.gas_0 as f64) / self.units as f64
    }

    /// The RESULT line: the figures of both runs as the executor reported them, then the
    /// difference over the number of units.
    pub fn line(&self) -> String {
        let calls = |c: &[u64; 3], suffix: &str| {
            PRECOMPILES
                .iter()
                .zip(c)
                .map(|(p, v)| format!("{}_{suffix}={v}", p.to_lowercase()))
                .collect::<Vec<_>>()
                .join(" ")
        };
        format!(
            "RESULT {} unit={} units={} cycles_0={} gas_0={} cycles_n={} gas_n={} {} {} \
             cycles_per_unit={:.3} gas_per_unit={:.3} wall_n_s={:.3}",
            self.label,
            self.unit,
            self.units,
            self.cycles_0,
            self.gas_0,
            self.cycles_n,
            self.gas_n,
            calls(&self.calls_0, "0"),
            calls(&self.calls_n, "n"),
            self.cycles_per_unit(),
            self.gas_per_unit(),
            self.wall_n.as_secs_f64(),
        )
    }
}

fn expect_ok(run: &Run, what: &str) -> Result<(), String> {
    if run.exit_code() != 0 {
        return Err(format!("{what}: the guest exited with code {}", run.exit_code()));
    }
    Ok(())
}

fn expect_eq(got: &[u8], want: &[u8], what: &str) -> Result<(), String> {
    if got != want {
        return Err(format!(
            "MISMATCH {what}: guest {}, native {}",
            hex(got),
            hex(want)
        ));
    }
    Ok(())
}

// -------------------------------------------------------------------------------------------------
// 1. Merkle paths
// -------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Hash {
    Sha256,
    Poseidon2,
}

impl Hash {
    pub fn name(self) -> &'static str {
        match self {
            Hash::Sha256 => "sha256",
            Hash::Poseidon2 => "poseidon2",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "sha256" => Some(Hash::Sha256),
            "poseidon2" => Some(Hash::Poseidon2),
            _ => None,
        }
    }

    fn code(self) -> u32 {
        match self {
            Hash::Sha256 => 0,
            Hash::Poseidon2 => 1,
        }
    }
}

/// `count` paths of `depth` levels: random leaves, indices and siblings, and the root each gives,
/// computed natively. Laid out as the guest reads them (`m14_verify::merkle`).
pub fn merkle_paths(hash: Hash, depth: usize, count: usize, seed: u64) -> Vec<u8> {
    let mut rng = SplitMix64(seed);
    let mut out = Vec::new();
    let index_mask = if depth >= 32 { u32::MAX } else { (1u32 << depth) - 1 };
    for _ in 0..count {
        let index = rng.next_u64() as u32 & index_mask;
        match hash {
            Hash::Poseidon2 => {
                let leaf: Vec<u32> = (0..8).map(|_| rng.below(Q as u64) as u32).collect();
                let siblings: Vec<u32> = (0..8 * depth).map(|_| rng.below(Q as u64) as u32).collect();
                let root: P2Digest = merkle::root_p2(&mut Native::new(), &leaf, index, &siblings);
                let mut words = root.to_vec();
                words.extend_from_slice(&leaf);
                words.push(index);
                words.extend_from_slice(&siblings);
                out.extend(u32s_to_bytes(&words));
            }
            Hash::Sha256 => {
                let leaf: Vec<u8> = (0..32).map(|_| rng.next_u64() as u8).collect();
                let siblings: Vec<u8> = (0..32 * depth).map(|_| rng.next_u64() as u8).collect();
                let root: ShaDigest = merkle::root_sha(&leaf, index, &siblings);
                out.extend_from_slice(&root);
                out.extend_from_slice(&leaf);
                out.extend_from_slice(&(index as u64).to_le_bytes());
                out.extend_from_slice(&siblings);
            }
        }
    }
    out
}

pub fn merkle_stdin(hash: Hash, depth: usize, paths: &[u8]) -> SP1Stdin {
    let mut stdin = SP1Stdin::new();
    stdin.write(&1u32);
    stdin.write(&hash.code());
    stdin.write(&(depth as u32));
    stdin.write_vec(paths.to_vec());
    stdin
}

pub async fn run_merkle(client: &LightProver, hash: Hash, depth: usize, count: usize) -> Result<Run, String> {
    let run = execute(client, merkle_stdin(hash, depth, &merkle_paths(hash, depth, count, 14))).await;
    expect_ok(&run, "merkle")?;
    expect_eq(&run.committed(), &(count as u64).to_le_bytes(), "merkle count")?;
    Ok(run)
}

pub async fn measure_merkle(client: &LightProver, hash: Hash, depth: usize, count: usize) -> Result<Cost, String> {
    let r0 = run_merkle(client, hash, depth, 0).await?;
    let rn = run_merkle(client, hash, depth, count).await?;
    Ok(Cost::from_runs(
        format!("merkle hash={} depth={depth}", hash.name()),
        "path",
        count as u64,
        &r0,
        &rn,
    ))
}

// -------------------------------------------------------------------------------------------------
// 2. Sumcheck rounds
// -------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FieldName {
    M61,
    Kb4,
    Gl2,
}

impl FieldName {
    pub const ALL: [FieldName; 3] = [FieldName::M61, FieldName::Kb4, FieldName::Gl2];

    pub fn name(self) -> &'static str {
        match self {
            FieldName::M61 => M61::NAME,
            FieldName::Kb4 => Kb4::NAME,
            FieldName::Gl2 => Gl2::NAME,
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|f| f.name() == s)
    }

    fn code(self) -> u32 {
        match self {
            FieldName::M61 => 0,
            FieldName::Kb4 => 1,
            FieldName::Gl2 => 2,
        }
    }
}

/// `rounds` rounds that pass the guest's checks: `g(0)` drawn at random, `g(1)` the claim minus
/// `g(0)`, the other values drawn at random; the challenge and the next claim from the native
/// transcript. Returns the buffer (the first claim, then the rounds) and the last claim.
fn rounds_input<F: Ext, T: Transcript<F>>(degree: usize, rounds: usize, mut t: T, seed: u64) -> (Vec<u8>, F)
where
    F::Word: LeWord,
{
    let mut rng = SplitMix64(seed);
    let mut claim = F::random(&mut rng);
    let mut out = Vec::new();
    put_element(claim, &mut out);
    for _ in 0..rounds {
        let mut e = [F::ZERO; 4];
        e[0] = F::random(&mut rng);
        e[1] = claim.sub(e[0]);
        for v in e.iter_mut().take(degree + 1).skip(2) {
            *v = F::random(&mut rng);
        }
        for v in &e[..=degree] {
            put_element(*v, &mut out);
        }
        claim = sumcheck::round(claim, &e[..=degree], &mut t);
    }
    (out, claim)
}


fn rounds_for<F: Ext>(degree: usize, hash: Hash, rounds: usize) -> (Vec<u8>, Vec<u8>)
where
    F::Word: LeWord,
{
    let (buf, last) = match hash {
        Hash::Sha256 => rounds_input::<F, _>(degree, rounds, ShaTranscript([0; 32]), 2),
        Hash::Poseidon2 => rounds_input::<F, _>(degree, rounds, P2Transcript(Native::new()), 2),
    };
    (buf, element_bytes(last))
}

/// The buffer of `rounds` rounds and the last claim, as bytes.
pub fn sumcheck_input(field: FieldName, degree: usize, hash: Hash, rounds: usize) -> (Vec<u8>, Vec<u8>) {
    match field {
        FieldName::M61 => rounds_for::<M61>(degree, hash, rounds),
        FieldName::Kb4 => rounds_for::<Kb4>(degree, hash, rounds),
        FieldName::Gl2 => rounds_for::<Gl2>(degree, hash, rounds),
    }
}

pub fn sumcheck_stdin(field: FieldName, degree: usize, hash: Hash, buf: &[u8]) -> SP1Stdin {
    let mut stdin = SP1Stdin::new();
    stdin.write(&2u32);
    stdin.write(&field.code());
    stdin.write(&(degree as u32));
    stdin.write(&hash.code());
    stdin.write_vec(buf.to_vec());
    stdin
}

pub async fn run_sumcheck(
    client: &LightProver,
    field: FieldName,
    degree: usize,
    hash: Hash,
    rounds: usize,
) -> Result<Run, String> {
    let (buf, last) = sumcheck_input(field, degree, hash, rounds);
    let run = execute(client, sumcheck_stdin(field, degree, hash, &buf)).await;
    expect_ok(&run, "sumcheck")?;
    expect_eq(&run.committed(), &last, "sumcheck last claim")?;
    Ok(run)
}

pub async fn measure_sumcheck(
    client: &LightProver,
    field: FieldName,
    degree: usize,
    hash: Hash,
    rounds: usize,
) -> Result<Cost, String> {
    let r0 = run_sumcheck(client, field, degree, hash, 0).await?;
    let rn = run_sumcheck(client, field, degree, hash, rounds).await?;
    Ok(Cost::from_runs(
        format!(
            "sumcheck field={} degree={degree} transcript={}",
            field.name(),
            hash.name()
        ),
        "round",
        rounds as u64,
        &r0,
        &rn,
    ))
}

// -------------------------------------------------------------------------------------------------
// 3. Inner products
// -------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Read the vector.
    Read,
    /// And build the table of the equality polynomial.
    Table,
    /// And take the inner product of the vector with the table.
    Product,
}

impl Step {
    pub const ALL: [Step; 3] = [Step::Read, Step::Table, Step::Product];

    pub fn name(self) -> &'static str {
        match self {
            Step::Read => "read",
            Step::Table => "table",
            Step::Product => "product",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.name() == s)
    }

    fn code(self) -> u32 {
        match self {
            Step::Read => 1,
            Step::Table => 2,
            Step::Product => 3,
        }
    }
}

/// The two buffers (challenges, values) and what the guest must commit.
fn inner_for<F: Ext>(step: Step, n: usize, seed: u64) -> (Vec<u8>, Vec<u8>, Vec<u8>)
where
    F::Word: LeWord,
    F::BaseWord: LeWord,
{
    let mut rng = SplitMix64(seed);
    let r: Vec<F> = (0..n).map(|_| F::random(&mut rng)).collect();
    let v: Vec<F::BaseWord> = (0..1usize << n).map(|_| F::random_base(&mut rng)).collect();
    let mut challenges = Vec::new();
    for x in &r {
        put_element(*x, &mut challenges);
    }
    let mut values = Vec::new();
    for x in &v {
        x.put(&mut values);
    }
    let want = match step {
        Step::Read => ((1u64 << n).to_le_bytes()).to_vec(),
        Step::Table => {
            let t = eq::eq_table(&r);
            [t[0], t[t.len() / 3], t[t.len() - 1]]
                .iter()
                .flat_map(|x| element_bytes(*x))
                .collect()
        }
        Step::Product => element_bytes(eq::evaluate(&v, &r)),
    };
    (challenges, values, want)
}

pub fn inner_input(field: FieldName, step: Step, n: usize) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    match field {
        FieldName::M61 => inner_for::<M61>(step, n, 3),
        FieldName::Kb4 => inner_for::<Kb4>(step, n, 3),
        FieldName::Gl2 => inner_for::<Gl2>(step, n, 3),
    }
}

pub async fn run_inner(client: &LightProver, field: FieldName, step: Step, n: usize) -> Result<Run, String> {
    let (challenges, values, want) = inner_input(field, step, n);
    let mut stdin = SP1Stdin::new();
    stdin.write(&3u32);
    stdin.write(&field.code());
    stdin.write(&step.code());
    stdin.write(&(n as u32));
    stdin.write_vec(challenges);
    stdin.write_vec(values);
    let run = execute(client, stdin).await;
    expect_ok(&run, "inner product")?;
    expect_eq(&run.committed(), &want, "inner product")?;
    Ok(run)
}

/// Against a run over one value (n = 0): what 2^n - 1 more values cost.
pub async fn measure_inner(client: &LightProver, field: FieldName, step: Step, n: usize) -> Result<Cost, String> {
    let r0 = run_inner(client, field, step, 0).await?;
    let rn = run_inner(client, field, step, n).await?;
    Ok(Cost::from_runs(
        format!("inner field={} step={} n={n}", field.name(), step.name()),
        "value",
        (1u64 << n) - 1,
        &r0,
        &rn,
    ))
}

// -------------------------------------------------------------------------------------------------
// 4. Reading a proof
// -------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Proof {
    Read,
    Touch,
    Poseidon2Words,
    Poseidon2Bytes,
    Sha256,
}

impl Proof {
    pub const ALL: [Proof; 5] = [
        Proof::Read,
        Proof::Touch,
        Proof::Poseidon2Words,
        Proof::Poseidon2Bytes,
        Proof::Sha256,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Proof::Read => "read",
            Proof::Touch => "touch",
            Proof::Poseidon2Words => "poseidon2-words",
            Proof::Poseidon2Bytes => "poseidon2-bytes",
            Proof::Sha256 => "sha256",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|v| v.name() == s)
    }

    fn code(self) -> u32 {
        match self {
            Proof::Read => 1,
            Proof::Touch => 2,
            Proof::Poseidon2Words => 3,
            Proof::Poseidon2Bytes => 4,
            Proof::Sha256 => 5,
        }
    }
}

/// `bytes` bytes of a made-up proof: words of KoalaBear, each below q, so that every step reads
/// the same buffer. `bytes` is a multiple of 8.
pub fn proof_bytes(bytes: usize, seed: u64) -> Vec<u8> {
    assert!(bytes % 8 == 0, "a multiple of 8 bytes");
    let mut rng = SplitMix64(seed);
    let words: Vec<u32> = (0..bytes / 4).map(|_| rng.below(Q as u64) as u32).collect();
    u32s_to_bytes(&words)
}

pub fn proof_expected(step: Proof, data: &[u8]) -> Vec<u8> {
    let mut want = (data.len() as u64).to_le_bytes().to_vec();
    match step {
        Proof::Read => {}
        Proof::Touch => {
            let sum = data
                .chunks_exact(8)
                .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
                .fold(0u64, |a, w| a.wrapping_add(w));
            want.extend_from_slice(&sum.to_le_bytes());
        }
        Proof::Poseidon2Words => {
            let words: Vec<u32> = data
                .chunks_exact(4)
                .map(|c| u32::from_le_bytes(c.try_into().unwrap()))
                .collect();
            want.extend(u32s_to_bytes(&transcript::hash_words_p2(&mut Native::new(), &words)));
        }
        Proof::Poseidon2Bytes => {
            want.extend(u32s_to_bytes(&transcript::hash_bytes_p2(&mut Native::new(), data)));
        }
        Proof::Sha256 => want.extend_from_slice(&Sha256::digest(data)),
    }
    want
}

pub async fn run_proof(client: &LightProver, step: Proof, bytes: usize) -> Result<Run, String> {
    let data = proof_bytes(bytes, 4);
    let want = proof_expected(step, &data);
    let mut stdin = SP1Stdin::new();
    stdin.write(&4u32);
    stdin.write(&step.code());
    stdin.write_vec(data);
    let run = execute(client, stdin).await;
    expect_ok(&run, "proof")?;
    expect_eq(&run.committed(), &want, "proof")?;
    Ok(run)
}

pub async fn measure_proof(client: &LightProver, step: Proof, bytes: usize) -> Result<Cost, String> {
    let r0 = run_proof(client, step, 0).await?;
    let rn = run_proof(client, step, bytes).await?;
    Ok(Cost::from_runs(
        format!("proof step={} bytes={bytes}", step.name()),
        "byte",
        bytes as u64,
        &r0,
        &rn,
    ))
}

// -------------------------------------------------------------------------------------------------
// Every measurement of the exit test
// -------------------------------------------------------------------------------------------------

/// Paths per Merkle measurement, rounds per sumcheck measurement, and the rest of the plan of the
/// exit test (`research/runs/M14-exit-test.md`).
pub const PATHS: usize = 100;
pub const DEPTHS: [usize; 2] = [20, 24];
pub const ROUNDS: usize = 1000;
pub const LOG_LENGTHS: [usize; 2] = [16, 20];
pub const PROOF_BYTES: [usize; 2] = [1_000_000, 16_000_000];

/// One line per measurement of the plan, as `m14 all` prints them, each with its own command.
pub fn plan() -> Vec<Vec<String>> {
    let mut cmds = Vec::new();
    for hash in [Hash::Sha256, Hash::Poseidon2] {
        for depth in DEPTHS {
            cmds.push(vec!["merkle".into(), hash.name().into(), depth.to_string(), PATHS.to_string()]);
        }
    }
    for field in FieldName::ALL {
        for degree in [2, 3] {
            for hash in [Hash::Poseidon2, Hash::Sha256] {
                cmds.push(vec![
                    "sumcheck".into(),
                    field.name().into(),
                    degree.to_string(),
                    hash.name().into(),
                    ROUNDS.to_string(),
                ]);
            }
        }
    }
    for field in FieldName::ALL {
        for step in Step::ALL {
            for n in LOG_LENGTHS {
                cmds.push(vec!["inner".into(), field.name().into(), step.name().into(), n.to_string()]);
            }
        }
    }
    for step in Proof::ALL {
        for bytes in PROOF_BYTES {
            cmds.push(vec!["proof".into(), step.name().into(), bytes.to_string()]);
        }
    }
    cmds
}

/// Run one measurement from its command words (without the program's name).
pub async fn measure(client: &LightProver, args: &[String]) -> Result<Cost, String> {
    let usage = || format!("usage: m14 {} (see m14 help)", args.join(" "));
    let num = |s: &String| s.parse::<usize>().map_err(|_| usage());
    match args.first().map(String::as_str) {
        Some("merkle") if args.len() == 4 => {
            let hash = Hash::parse(&args[1]).ok_or_else(usage)?;
            measure_merkle(client, hash, num(&args[2])?, num(&args[3])?).await
        }
        Some("sumcheck") if args.len() == 5 => {
            let field = FieldName::parse(&args[1]).ok_or_else(usage)?;
            let degree = num(&args[2])?;
            if degree != 2 && degree != 3 {
                return Err(usage());
            }
            let hash = Hash::parse(&args[3]).ok_or_else(usage)?;
            measure_sumcheck(client, field, degree, hash, num(&args[4])?).await
        }
        Some("inner") if args.len() == 4 => {
            let field = FieldName::parse(&args[1]).ok_or_else(usage)?;
            let step = Step::parse(&args[2]).ok_or_else(usage)?;
            measure_inner(client, field, step, num(&args[3])?).await
        }
        Some("proof") if args.len() == 3 => {
            let step = Proof::parse(&args[1]).ok_or_else(usage)?;
            measure_proof(client, step, num(&args[2])?).await
        }
        _ => Err(usage()),
    }
}
