//! The host of milestone M15 (build B's first slice): the slice's data from the integer model, the
//! prover's runs, the guest of `crates/tensor-guest` in SP1's executor, its units, and the tamper cases;
//! since milestone M17 the same for one block of GPT-2 ([`block`]), and since milestone M18 for a whole
//! request ([`model`]).
//!
//! SP1 API as read in the source of version 6.10.0 (commit d83ed91), as `crates/sp1` and
//! `spike/m14/host` use it: `ProverClient::builder().light()` builds a client that executes and sets up
//! keys but cannot prove; `client.execute(elf, stdin).calculate_gas(true)` returns the public values and
//! an `ExecutionReport` with the cycles, the calls of each precompile, the prover gas and the exit code
//! (SP1 6.10.0 reports the exit code only with gas estimation on: `research/evidence/sp1-findings.md`,
//! H11); `.stderr(tx)` hands over what the guest wrote to its standard error.
//!
//! **No security claim.** The runs here measure cost and check that the verifier accepts and refuses
//! what it should; a refused tamper case shows that this change was refused, and nothing more.
#[cfg(feature = "card-host")]
pub mod batching;
pub mod block;
#[cfg(feature = "card-host")]
pub mod card;
pub mod data;
pub mod memory;
pub mod model;
pub mod tamper;
pub mod units;

use std::time::{Duration, Instant};

use sha2::{Digest as _, Sha256};
use slop_algebra::{AbstractField, Field, PackedValue, PrimeField32};
use slop_symmetric::Permutation;
use sp1_primitives::{poseidon2_init, SP1Field, SP1Perm};
use sp1_sdk::{
    include_elf, Elf, ExecutionReport, HashableKey, LightProver, Prover, ProverClient, ProvingKey, SP1PublicValues, SP1Stdin,
};
use tensor_verify::sponge::{Digest, Perm16};

pub const GUEST_ELF: Elf = include_elf!("tensor-guest");
/// The guest of milestone M17: the verifier of one block of GPT-2 (crates/tensor-full-guest).
pub const FULL_ELF: Elf = include_elf!("tensor-full-guest");
/// The guest of milestone M18: the verifier of a whole request of GPT-2 (crates/tensor-model-guest).
pub const MODEL_ELF: Elf = include_elf!("tensor-model-guest");

/// SP1's Poseidon2 permutation computed natively with SP1's own constants, as SP1's executor computes
/// the precompile (`sp1-core-executor` 6.10.0, `src/minimal/precompiles/poseidon2.rs`) and as
/// `crates/sp1/src/digest.rs` and `spike/m14/host` do. No constant of the permutation is written down
/// here.
#[derive(Clone)]
pub struct Native {
    perm: SP1Perm,
    state: [u32; 16],
}

impl Default for Native {
    fn default() -> Self {
        Native { perm: poseidon2_init(), state: [0; 16] }
    }
}

impl Perm16 for Native {
    fn state(&mut self) -> &mut [u32; 16] {
        &mut self.state
    }
    fn permute(&mut self) {
        self.state = self.perm.permute(self.state.map(SP1Field::from_canonical_u32)).map(|x| x.as_canonical_u32());
    }
}

/// SP1's field elements side by side, as many as the machine's vector instructions of this build hold (one where
/// the build has none): `slop-algebra` 6.10.0's `Field::Packing`, which SP1's permutation takes as it takes one.
type Packed = <SP1Field as Field>::Packing;

/// [`Native`]'s permutation applied to every state of a slice, several states in one call of SP1's permutation
/// where the build's field has a packed form (milestone M26): `tensor_prove::merkle::Many` for the trees. The same
/// permutation with the same constants, SP1's own; `tests/many.rs` holds it to [`Native`] state for state.
pub fn native_many(states: &mut [[u32; 16]]) {
    static PERM: std::sync::OnceLock<SP1Perm> = std::sync::OnceLock::new();
    let perm = PERM.get_or_init(poseidon2_init);
    let width = <Packed as PackedValue>::WIDTH;
    let mut groups = states.chunks_exact_mut(width);
    for group in &mut groups {
        let mut st: [Packed; 16] = core::array::from_fn(|i| Packed::from_fn(|k| SP1Field::from_canonical_u32(group[k][i])));
        perm.permute_mut(&mut st);
        for (i, p) in st.iter().enumerate() {
            for (k, v) in p.as_slice().iter().enumerate() {
                group[k][i] = v.as_canonical_u32();
            }
        }
    }
    for s in groups.into_remainder() {
        *s = perm.permute(s.map(SP1Field::from_canonical_u32)).map(|x| x.as_canonical_u32());
    }
}

/// How many states [`native_many`] hands SP1's permutation in one call in this build.
pub fn native_width() -> usize {
    <Packed as PackedValue>::WIDTH
}

/// The constants of SP1's permutation for the card's trees (milestone M36), read from SP1's own crate when this
/// runs: the rounds' from the statics that `poseidon2_init` makes the permutation with (`slop-koala-bear` 6.10.0,
/// `koala_bear_poseidon2.rs`), the internal layer's by applying SP1's layer to the 16 unit vectors, whose images are
/// the columns of its matrix. None is written down here. Panics if that matrix is not a diagonal plus one value
/// everywhere, the form `CardPerm` of `crates/tensor-card/include/card/api.h` holds; that the whole is SP1's
/// permutation, the engine checks against [`native_many`] before it makes a tree.
#[cfg(feature = "card-host")]
pub fn sp1_perm() -> tensor_card::CPerm {
    use slop_koala_bear::{DiffusionMatrixKoalaBear, KoalaBear_BEGIN_EXT_CONSTS, KoalaBear_END_EXT_CONSTS, KoalaBear_PARTIAL_CONSTS};
    let word = |x: SP1Field| x.as_canonical_u32();
    let full: Vec<[u32; 16]> = KoalaBear_BEGIN_EXT_CONSTS.iter().chain(KoalaBear_END_EXT_CONSTS.iter()).map(|r| r.map(word)).collect();
    let image = |i: usize| -> [SP1Field; 16] {
        let mut e: [SP1Field; 16] = core::array::from_fn(|k| if k == i { SP1Field::one() } else { SP1Field::zero() });
        DiffusionMatrixKoalaBear.permute_mut(&mut e);
        e
    };
    let off = image(0)[1];
    let diag: [u32; 16] = core::array::from_fn(|i| {
        let col = image(i);
        assert!((0..16).all(|k| k == i || col[k] == off), "SP1's internal layer is not a diagonal plus one value everywhere");
        word(col[i] - off)
    });
    tensor_card::CPerm {
        kind: 1,
        full: full.try_into().expect("8 full rounds"),
        part: core::array::from_fn(|r| word(KoalaBear_PARTIAL_CONSTS[r])),
        diag,
        off: word(off),
    }
}

/// Bytes from hexadecimal.
pub fn unhex(s: &str) -> Result<Vec<u8>, String> {
    if s.len() % 2 != 0 {
        return Err("odd length".into());
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string())).collect()
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A digest as the guest commits it: its eight words little-endian.
pub fn digest_bytes(d: &Digest) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (k, v) in d.iter().enumerate() {
        out[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
    }
    out
}

pub fn digest_of_bytes(b: &[u8]) -> Result<Digest, String> {
    if b.len() != 32 {
        return Err(format!("a root is 32 bytes, not {}", b.len()));
    }
    Ok(core::array::from_fn(|k| u32::from_le_bytes([b[4 * k], b[4 * k + 1], b[4 * k + 2], b[4 * k + 3]])))
}

/// The peak resident memory of this process so far, in bytes.
pub fn peak_rss_bytes() -> u64 {
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::zeroed();
    // SAFETY: getrusage writes a struct rusage to the address it is given, which is one; all its fields
    // are integers, for which all bytes zero is a value.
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

/// The guest program as built: its size and SHA-256.
pub fn program() -> (usize, String) {
    program_of(&GUEST_ELF)
}

/// A program as built: its size and SHA-256.
pub fn program_of(elf: &Elf) -> (usize, String) {
    let bytes: &[u8] = elf;
    (bytes.len(), hex(&Sha256::digest(bytes)))
}

pub async fn client() -> LightProver {
    ProverClient::builder().light().build().await
}

/// The verifying key's hash of the guest program (`bytes32`), as `crates/sp1` computes it for a
/// recorded program.
pub async fn vkey(client: &LightProver) -> Result<String, String> {
    vkey_of(client, GUEST_ELF).await
}

/// The verifying key's hash of a program.
pub async fn vkey_of(client: &LightProver, elf: Elf) -> Result<String, String> {
    let pk = client.setup(elf).await.map_err(|e| format!("setting up the key: {e}"))?;
    Ok(pk.verifying_key().bytes32())
}

/// A panic of the guest, as its standard error tells it (as `crates/sp1/src/lib.rs` reads it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuestPanic {
    pub file: String,
    pub location: String,
    pub message: String,
}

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

/// One execution of the guest in SP1's executor, with gas estimation on.
pub struct Run {
    pub public_values: SP1PublicValues,
    pub report: ExecutionReport,
    pub wall: Duration,
    pub stderr: String,
}

impl Run {
    pub fn cycles(&self) -> u64 {
        self.report.total_instruction_count()
    }
    pub fn gas(&self) -> u64 {
        self.report.gas().expect("gas estimation was on")
    }
    pub fn exit_code(&self) -> u64 {
        self.report.exit_code
    }
    pub fn panic(&self) -> Option<GuestPanic> {
        parse_panic(&self.stderr)
    }
    pub fn committed(&self) -> Vec<u8> {
        self.public_values.as_slice().to_vec()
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
}

pub async fn execute(client: &LightProver, stdin: SP1Stdin) -> Run {
    execute_elf(client, GUEST_ELF, stdin).await
}

/// One execution of a program in SP1's executor, with gas estimation on.
pub async fn execute_elf(client: &LightProver, elf: Elf, stdin: SP1Stdin) -> Run {
    let (tx, rx) = tokio::sync::watch::channel(String::new());
    let start = Instant::now();
    let (public_values, report) = client
        .execute(elf, stdin)
        .calculate_gas(true)
        .stderr(tx)
        .await
        .expect("SP1 executor returned an error");
    let stderr = rx.borrow().clone();
    Run { public_values, report, wall: start.elapsed(), stderr }
}

/// The guest's input for verifying a proof, up to `stop` (0 reads only; 7 verifies all of it).
pub fn verify_stdin(stop: u32, r: &[u8], proof: &[u8]) -> SP1Stdin {
    let mut stdin = SP1Stdin::new();
    stdin.write(&0u32);
    stdin.write(&stop);
    stdin.write_slice(r);
    stdin.write_slice(proof);
    stdin
}

/// The guest's input for one kind of unit.
pub fn units_stdin(kind: u32, param: u32, buf: Vec<u8>) -> SP1Stdin {
    let mut stdin = SP1Stdin::new();
    stdin.write(&1u32);
    stdin.write(&kind);
    stdin.write(&param);
    stdin.write_vec(buf);
    stdin
}

/// The words of a proof file.
pub fn words(bytes: &[u8]) -> (Vec<u64>, usize) {
    tensor_verify::reader::words_of(bytes)
}

/// The message of a native panic, if `f` panics.
pub fn panic_message(f: impl FnOnce()) -> Option<String> {
    let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).err()?;
    Some(match err.downcast::<String>() {
        Ok(s) => *s,
        Err(e) => e.downcast::<&str>().map(|s| s.to_string()).unwrap_or_default(),
    })
}
