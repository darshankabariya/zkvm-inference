//! Host side of the M0 spike: builds inputs, runs the guests in SP1's local executor (no proving)
//! and checks what they commit against values computed natively.
//!
//! SP1 API as read in the source of version 6.10.0 (commit d83ed91): `ProverClient::builder()
//! .light()` builds a client that executes and verifies but cannot prove; `client.execute(elf,
//! stdin)` returns the public values and an `ExecutionReport` with per-opcode counts and the
//! prover gas.

use std::time::{Duration, Instant};

use m0_field::{reference, SplitMix64};
use sha2::{Digest, Sha256};
use sp1_sdk::{
    include_elf, Elf, ExecutionReport, LightProver, Prover, ProverClient, SP1PublicValues, SP1Stdin,
};

pub const IO_ELF: Elf = include_elf!("m0-guest-io");
pub const HINT_ELF: Elf = include_elf!("m0-guest-hint");
pub const FIELD_ELF: Elf = include_elf!("m0-guest-field");

/// One execution of a guest in SP1's executor.
pub struct Run {
    pub public_values: SP1PublicValues,
    pub report: ExecutionReport,
    /// Wall time of the `execute` call: loading the program, executing it, and (when gas is on)
    /// the gas estimation that runs alongside.
    pub wall: Duration,
}

impl Run {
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

    /// Calls of one precompile, by the name SP1 prints for it (for example `SHA_COMPRESS`).
    pub fn syscall(&self, name: &str) -> u64 {
        self.report
            .syscall_counts
            .iter()
            .filter(|(code, _)| format!("{code:?}") == name)
            .map(|(_, count)| *count)
            .sum()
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

    pub fn cycles_per_second(&self) -> f64 {
        self.cycles() as f64 / self.wall.as_secs_f64()
    }
}

/// A client that can execute and verify but not prove. Enough for every M0 measurement.
pub async fn client() -> LightProver {
    ProverClient::builder().light().build().await
}

/// Execute `elf` on `stdin`. With `gas` off SP1 skips gas estimation and the report is empty.
pub async fn execute(client: &LightProver, elf: Elf, stdin: SP1Stdin, gas: bool) -> Run {
    let start = Instant::now();
    let (public_values, report) = client
        .execute(elf, stdin)
        .calculate_gas(gas)
        .await
        .expect("SP1 executor returned an error");
    Run {
        public_values,
        report,
        wall: start.elapsed(),
    }
}

// ---------------------------------------------------------------------------------------------
// Large input: read, sum, hash
// ---------------------------------------------------------------------------------------------

pub const MODE_NONE: u32 = 0;
pub const MODE_READ: u32 = 1;
pub const MODE_SUM: u32 = 3;
pub const MODE_HASH: u32 = 5;
pub const MODE_BOTH: u32 = 7;

/// The modes of the io guest with their names on the command line.
pub const IO_MODES: [(&str, u32); 5] = [
    ("none", MODE_NONE),
    ("read", MODE_READ),
    ("sum", MODE_SUM),
    ("hash", MODE_HASH),
    ("both", MODE_BOTH),
];

/// `len` deterministic pseudo-random bytes.
pub fn test_bytes(len: usize, seed: u64) -> Vec<u8> {
    let mut rng = SplitMix64(seed);
    let mut out = Vec::with_capacity(len + 8);
    while out.len() < len {
        out.extend_from_slice(&rng.next_u64().to_le_bytes());
    }
    out.truncate(len);
    out
}

pub fn native_sum(data: &[u8]) -> u64 {
    data.iter().map(|&b| b as u64).sum()
}

/// SHA-256 with the unpatched `sha2` crate from crates.io, compiled for the host.
pub fn native_sha256(data: &[u8]) -> [u8; 32] {
    Sha256::digest(data).into()
}

/// What the io guest committed, in the order it commits.
pub struct IoRun {
    pub run: Run,
    pub len: Option<u64>,
    pub sum: Option<u64>,
    pub digest: Option<[u8; 32]>,
}

pub async fn run_io(client: &LightProver, mode: u32, data: &[u8], gas: bool) -> IoRun {
    let mut stdin = SP1Stdin::new();
    stdin.write(&mode);
    if mode != MODE_NONE {
        stdin.write_slice(data);
    }
    let mut run = execute(client, IO_ELF, stdin, gas).await;
    assert_eq!(
        run.report.exit_code, 0,
        "io guest exited with a non-zero code"
    );

    let len = (mode != MODE_NONE).then(|| run.public_values.read::<u64>());
    let sum = (mode & 2 != 0).then(|| run.public_values.read::<u64>());
    let digest = (mode & 4 != 0).then(|| {
        let mut d = [0u8; 32];
        run.public_values.read_slice(&mut d);
        d
    });
    IoRun {
        run,
        len,
        sum,
        digest,
    }
}

/// Compare what the guest committed with the native values. Returns one line per check.
pub fn check_io(mode: u32, data: &[u8], out: &IoRun) -> Result<Vec<String>, String> {
    let mut lines = Vec::new();
    if let Some(len) = out.len {
        if len != data.len() as u64 {
            return Err(format!("length: guest {len}, native {}", data.len()));
        }
        lines.push(format!("length equals native: {len} bytes"));
    }
    if let Some(sum) = out.sum {
        let want = native_sum(data);
        if sum != want {
            return Err(format!("sum: guest {sum}, native {want}"));
        }
        lines.push(format!("byte sum equals native: {sum}"));
    }
    if let Some(digest) = out.digest {
        let want = native_sha256(data);
        if digest != want {
            return Err(format!(
                "sha256: guest {}, native {}",
                hex(&digest),
                hex(&want)
            ));
        }
        lines.push(format!("sha256 equals native: {}", hex(&digest)));
    }
    let expected =
        (mode != MODE_NONE) as usize + (mode & 2 != 0) as usize + (mode & 4 != 0) as usize;
    if lines.len() != expected {
        return Err(format!(
            "expected {expected} committed values, checked {}",
            lines.len()
        ));
    }
    Ok(lines)
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// ---------------------------------------------------------------------------------------------
// Hint
// ---------------------------------------------------------------------------------------------

/// Run the hint guest on inputs `a`, `b` with the claimed quotient and remainder `hint`.
/// The guest accepts (exit code 0) only if the hint is right.
pub async fn run_hint(client: &LightProver, a: u64, b: u64, hint: (u64, u64)) -> Run {
    let mut stdin = SP1Stdin::new();
    stdin.write(&a); // input
    stdin.write(&b); // input
    stdin.write(&hint); // hint: computed natively by the host, checked by the guest
    execute(client, HINT_ELF, stdin, true).await
}

// ---------------------------------------------------------------------------------------------
// Field multiply-accumulate
// ---------------------------------------------------------------------------------------------

/// The loops of the field guest: selector, short name, what one multiply-accumulate is.
pub const FIELD_LOOPS: [(u32, &str, &str); 7] = [
    (
        0,
        "ff_each",
        "field x field, product and accumulator reduced every step",
    ),
    (
        1,
        "ff_lazy",
        "field x field, u128 accumulator, one reduction per 32 products",
    ),
    (
        2,
        "i8f_each",
        "int8 x field, int8 mapped into the field, reduced every step",
    ),
    (
        3,
        "i8f_lazy",
        "int8 x field, i128 accumulator, one reduction at the end",
    ),
    (
        4,
        "i32f_each",
        "int32 x field, int32 mapped into the field, reduced every step",
    ),
    (
        5,
        "i32f_lazy",
        "int32 x field, i128 accumulator, one reduction at the end",
    ),
    (
        6,
        "i8f2_lazy",
        "int8 x two field elements in one pass (two challenge vectors), two i128 accumulators",
    ),
];

/// Operands for the field loops. `a` and `r` are field elements below p.
pub struct FieldInputs {
    pub a: Vec<u64>,
    pub r: Vec<u64>,
    pub w: Vec<i8>,
    pub y: Vec<i32>,
}

impl FieldInputs {
    pub fn generate(n: usize, seed: u64) -> Self {
        let mut rng = SplitMix64(seed);
        let a = (0..n).map(|_| rng.field()).collect();
        let r = (0..n).map(|_| rng.field()).collect();
        let w = (0..n).map(|_| rng.next_u64() as i8).collect();
        let y = (0..n).map(|_| rng.next_u64() as i32).collect();
        Self { a, r, w, y }
    }

    /// The values loop `selector` must return over the first `n` elements, computed natively with
    /// 128-bit remainders (`m0_field::reference`). One value, or two for the two-challenge loop.
    pub fn expected(&self, selector: u32, n: usize) -> Vec<u64> {
        let (a, r) = (&self.a[..n], &self.r[..n]);
        let w = || self.w[..n].iter().map(|x| *x as i64);
        let y = || self.y[..n].iter().map(|x| *x as i64);
        match selector {
            0 | 1 => vec![reference::mac_ff(a, r)],
            2 | 3 => vec![reference::mac_signed(w(), r)],
            4 | 5 => vec![reference::mac_signed(y(), r)],
            6 => vec![reference::mac_signed(w(), r), reference::mac_signed(w(), a)],
            _ => panic!("unknown selector"),
        }
    }

    fn stdin(&self, selector: u32, n: usize) -> SP1Stdin {
        let mut stdin = SP1Stdin::new();
        stdin.write(&selector);
        stdin.write(&(n as u32));
        stdin.write_vec(self.a.iter().flat_map(|v| v.to_le_bytes()).collect());
        stdin.write_vec(self.r.iter().flat_map(|v| v.to_le_bytes()).collect());
        stdin.write_vec(self.w.iter().map(|v| *v as u8).collect());
        stdin.write_vec(self.y.iter().flat_map(|v| v.to_le_bytes()).collect());
        stdin
    }
}

/// Run loop `selector` over the first `n` elements; returns the run and the committed results.
pub async fn run_field(
    client: &LightProver,
    selector: u32,
    n: usize,
    inputs: &FieldInputs,
) -> (Run, Vec<u64>) {
    let mut run = execute(client, FIELD_ELF, inputs.stdin(selector, n), true).await;
    assert_eq!(
        run.report.exit_code, 0,
        "field guest exited with a non-zero code"
    );
    let count = if selector == 6 { 2 } else { 1 };
    let results = (0..count)
        .map(|_| run.public_values.read::<u64>())
        .collect();
    (run, results)
}

/// The cost of `n` multiply-accumulates of one loop, as the difference between a run over `n`
/// elements and a run over none.
pub struct FieldCost {
    pub name: &'static str,
    pub what: &'static str,
    pub n: usize,
    pub cycles_n: u64,
    pub cycles_0: u64,
    pub gas_n: u64,
    pub gas_0: u64,
    pub result: Vec<u64>,
    /// Instructions per multiply-accumulate by opcode, largest first.
    pub mix: Vec<(String, f64)>,
}

impl FieldCost {
    pub fn cycles_per_mac(&self) -> f64 {
        (self.cycles_n as f64 - self.cycles_0 as f64) / self.n as f64
    }

    pub fn gas_per_mac(&self) -> f64 {
        (self.gas_n as f64 - self.gas_0 as f64) / self.n as f64
    }
}

/// Measure one loop and check its result against the native reference.
pub async fn measure_field(
    client: &LightProver,
    selector: u32,
    n: usize,
    inputs: &FieldInputs,
) -> Result<FieldCost, String> {
    let (_, name, what) = FIELD_LOOPS[selector as usize];
    let (run_0, result_0) = run_field(client, selector, 0, inputs).await;
    let (run_n, result_n) = run_field(client, selector, n, inputs).await;
    if result_0.iter().any(|v| *v != 0) {
        return Err(format!("{name}: empty sum is {result_0:?}, not 0"));
    }
    let want = inputs.expected(selector, n);
    if result_n != want {
        return Err(format!("{name}: guest {result_n:?}, native {want:?}"));
    }

    let base: std::collections::HashMap<String, u64> = run_0.opcodes().into_iter().collect();
    let mut mix: Vec<(String, f64)> = run_n
        .opcodes()
        .into_iter()
        .map(|(op, count)| {
            // Signed: outside the loop a few instructions differ between the two runs.
            let before = base.get(&op).copied().unwrap_or(0);
            (op, (count as f64 - before as f64) / n as f64)
        })
        .filter(|(_, per_mac)| per_mac.abs() >= 0.005)
        .collect();
    mix.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap().then(x.0.cmp(&y.0)));

    Ok(FieldCost {
        name,
        what,
        n,
        cycles_n: run_n.cycles(),
        cycles_0: run_0.cycles(),
        gas_n: run_n.gas().expect("gas was on"),
        gas_0: run_0.gas().expect("gas was on"),
        result: result_n,
        mix,
    })
}

// ---------------------------------------------------------------------------------------------
// Host memory
// ---------------------------------------------------------------------------------------------

/// Peak resident set size of this process so far, in bytes. On this machine SP1 6.10.0 runs its
/// portable executor inside the host process, so this covers the executor as well as the host's
/// own copies of the input.
pub fn peak_rss_bytes() -> u64 {
    // SAFETY: getrusage only writes into the struct it is given.
    let max = unsafe {
        let mut usage: libc::rusage = std::mem::zeroed();
        libc::getrusage(libc::RUSAGE_SELF, &mut usage);
        usage.ru_maxrss as u64
    };
    // macOS reports bytes, Linux reports kibibytes.
    if cfg!(target_os = "macos") {
        max
    } else {
        max * 1024
    }
}
