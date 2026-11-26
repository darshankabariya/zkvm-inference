//! The digest of the hints natively (SPEC-0002, section 6; decision D-011, milestone M7).
//!
//! `intgpt2_check::digest` defines the digest: a sponge whose permutation comes in through the
//! trait `intgpt2_check::Sponge`. The guest gives it SP1's precompile. This module gives it the same
//! permutation natively, with SP1's own constants, computed as SP1's executor computes the
//! precompile (`sp1-core-executor` 6.10.0, `src/minimal/precompiles/poseidon2.rs`, lines 24 to 26):
//! `sp1_hypercube::inner_perm()`, which is `sp1_primitives::poseidon2_init()`
//! (`sp1-hypercube` 6.10.0, `src/util.rs`, line 16), applied to the 16 elements of the state taken
//! as canonical integers. No constant of the permutation is written down in this repository.
//!
//! The top-level workspace (`crates/check`, `crates/host`) needs nothing of SP1, so it cannot compute
//! this digest; every native run of the check that must derive the guest's own seed is made from
//! here ([`Poseidon2`] is the `ValuesDigest` this crate hands to `intgpt2_host::check_hints`).
//! `tests/digest.rs` holds it to the digest the guest computes with the precompile in SP1's
//! executor, and `tests/vectors/digests.txt` keeps vectors of it for the tests that cannot compute
//! it: the Python oracle and the tests of the top-level workspace.

use intgpt2_check::{Sponge, ValuesDigest, RATE};
use slop_algebra::{AbstractField, PrimeField32};
use slop_symmetric::Permutation;
use sp1_primitives::{poseidon2_init, SP1Field, SP1Perm};

/// SP1's Poseidon2 permutation, natively.
#[derive(Clone)]
pub struct Poseidon2 {
    perm: SP1Perm,
}

impl Default for Poseidon2 {
    fn default() -> Self {
        Self::new()
    }
}

impl Poseidon2 {
    pub fn new() -> Self {
        Poseidon2 {
            perm: poseidon2_init(),
        }
    }

    /// The permutation of a state of 16 elements, each an integer below the modulus of KoalaBear,
    /// as SP1's executor applies it for the precompile.
    pub fn permute(&self, state: [u32; 16]) -> [u32; 16] {
        self.perm
            .permute(state.map(SP1Field::from_canonical_u32))
            .map(|x| x.as_canonical_u32())
    }

    /// A sponge at its start: every element of the state zero.
    pub fn sponge(&self) -> NativeSponge<'_> {
        NativeSponge {
            perm: self,
            state: [0; 16],
        }
    }
}

/// The sponge of `intgpt2_check::digest`, natively.
pub struct NativeSponge<'a> {
    perm: &'a Poseidon2,
    state: [u32; 16],
}

impl Sponge for NativeSponge<'_> {
    fn absorb(&mut self, block: &[u32; RATE]) {
        // The precompile takes the elements as they are; one at or above the modulus would not
        // be proved (`absorb_field_block_unchecked`, `sp1-lib` 6.10.0, `src/poseidon2.rs`).
        assert!(
            block.iter().all(|&e| e < (1 << 24)),
            "an element of a block is not below 2^24"
        );
        self.state[..RATE].copy_from_slice(block);
        self.state = self.perm.permute(self.state);
    }

    fn output(self) -> [u32; RATE] {
        core::array::from_fn(|i| self.state[i])
    }
}

impl ValuesDigest for Poseidon2 {
    fn digest(&self, values: &[i32]) -> [u8; 32] {
        intgpt2_check::digest(self.sponge(), values)
    }
}

/// The digest of the hints, natively: `intgpt2_check::digest` with SP1's permutation.
pub fn digest(values: &[i32]) -> [u8; 32] {
    shared().digest(values)
}

/// The digest of the logits that the guest commits after the claim since milestone M7 (change 2):
/// the same sponge as the digest of the hints, over the logits at the reply positions, natively.
/// A test aid, not part of the claim. The records name the logits of a request by their SHA-256
/// (`intgpt2_host::Reference::logits_digest`), which the commands print beside it.
pub fn logits_digest(logits: &[i32]) -> [u8; 32] {
    shared().digest(logits)
}

/// The line `hints digest HEX` that the guest writes on its standard error in mode checked: the
/// digest of the hints as the precompile computed it. `None` if the guest wrote no such line.
pub fn guest_hints_digest(stderr: &str) -> Option<[u8; 32]> {
    let line = stderr
        .lines()
        .find_map(|line| line.strip_prefix("hints digest "))?;
    let line = line.trim();
    if line.len() != 64 || !line.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&line[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}

/// A list of values for the vectors of the padding: `n` values, value `i` the low 32 bits of
/// `0x9e3779b9 * (i + 1)`, which takes every sign and every byte.
pub fn pattern(n: usize) -> Vec<i32> {
    (0..n)
        .map(|i| 0x9e37_79b9u32.wrapping_mul(i as u32 + 1) as i32)
        .collect()
}

/// The lists of values of the vectors that are not hints of a request: every number of values
/// from 0 to 13, which covers each place where the last block ends, then 47 to 49, and six values
/// of -1 and six of `i32::MIN`, whose elements are the largest and the smallest nonzero ones.
pub fn padding_vectors() -> Vec<(String, Vec<i32>)> {
    let mut out: Vec<(String, Vec<i32>)> = (0..=13)
        .chain(47..=49)
        .map(|n| (format!("pattern-{n}"), pattern(n)))
        .collect();
    out.push(("minus-one-6".to_string(), vec![-1; 6]));
    out.push(("min-6".to_string(), vec![i32::MIN; 6]));
    out
}

/// One line of `tests/vectors/digests.txt`.
pub fn vector_line(name: &str, values: &[i32], perm: &Poseidon2) -> String {
    format!(
        "digest {name} values {} sha256 {} poseidon2 {}",
        values.len(),
        intgpt2_host::hex(&intgpt2_host::sha256_i32(values)),
        intgpt2_host::hex(&perm.digest(values))
    )
}

/// The requests of a synthetic model that the tests use, as `convert/intgpt2/checkvec.py` makes
/// them: for every sequence of `NAME.tokens.txt` its first four tokens as the prompt and its
/// recorded greedy reply of `NAME.greedy.txt`. With the weights file. (identifier, prompt, reply).
#[allow(clippy::type_complexity)]
pub fn synthetic_requests(
    fixtures: &std::path::Path,
    name: &str,
) -> Result<(Vec<u8>, Vec<(String, Vec<u32>, Vec<u32>)>), String> {
    let read = |file: String| {
        let path = fixtures.join(&file);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    };
    let data = read(format!("{name}.bin"))?;
    let tokens = String::from_utf8(read(format!("{name}.tokens.txt"))?)
        .map_err(|e| format!("{name}.tokens.txt: {e}"))?;
    let sequences = intgpt2_host::parse_token_file(&tokens)?;
    let greedy = String::from_utf8(read(format!("{name}.greedy.txt"))?)
        .map_err(|e| format!("{name}.greedy.txt: {e}"))?;
    let mut out = Vec::new();
    for line in greedy.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.first() != Some(&"greedy") {
            continue;
        }
        let (_, ids) = sequences
            .iter()
            .find(|(id, _)| id == words[1])
            .ok_or(format!("{name}: no sequence {}", words[1]))?;
        let reply = words[2..]
            .iter()
            .map(|w| {
                w.parse::<u32>()
                    .map_err(|e| format!("{name}.greedy.txt: {e}"))
            })
            .collect::<Result<Vec<u32>, String>>()?;
        out.push((
            words[1].to_string(),
            ids[..ids.len().min(GREEDY_PROMPT)].to_vec(),
            reply,
        ));
    }
    Ok((data, out))
}

/// As in `convert/intgpt2/synth.py`: a request of the tests is the first four tokens of a sequence
/// (or all of it, if it is shorter) and the recorded greedy reply.
pub const GREEDY_PROMPT: usize = 4;

/// The three synthetic models of `tests/fixtures/`.
pub const SYNTH: [&str; 3] = ["synth-a", "synth-b", "synth-c"];

/// The three synthetic models of Gemma 3's shape (SPEC-0004, milestone M10).
pub const GEMMA3_SYNTH: [&str; 3] = ["gemma3-synth-a", "gemma3-synth-b", "gemma3-synth-c"];

/// The text of `tests/vectors/digests.txt`, computed natively from the synthetic models in
/// `fixtures`: the digest of the hints of every request of the tests, then the vectors of the
/// padding. `intgpt2-sp1 digests` prints it.
pub fn vector_file(fixtures: &std::path::Path) -> Result<String, String> {
    let perm = Poseidon2::new();
    let mut out = String::from(
        "# The digest of the hints of SPEC-0002, section 6, since milestone M7: the sponge of
# crates/check (`intgpt2_check::digest`) over SP1's Poseidon2 permutation, computed natively by
# crates/sp1 with SP1's own constants. Written by `intgpt2-sp1 digests`; crates/sp1/tests/digest.rs
# requires every line to be what the native digest gives and what the guest computes with SP1's
# precompile in SP1's executor. The Python oracle (convert/intgpt2/checkref.py) and the tests of the
# top-level workspace cannot compute Poseidon2 without SP1 and read the digests from here.
# digest NAME values N sha256 S poseidon2 D: N 32-bit values; S the SHA-256 of them as little-endian
#   int32, which names them; D their digest, 32 bytes. NAME is MODEL/ID for the hints of the
#   request ID of a synthetic model (its first four tokens and its recorded greedy reply), or the
#   name of a list of values that tries the padding: pattern-N is N values, value i the low 32 bits
#   of 0x9e3779b9 * (i + 1); minus-one-6 and min-6 are six values of -1 and of -2^31.
",
    );
    for name in SYNTH {
        let (data, requests) = synthetic_requests(fixtures, name)?;
        for (ident, prompt, reply) in requests {
            let w = intgpt2_host::witness(&data, &prompt, &reply, &mut intgpt2_model::Direct)?;
            out.push_str(&vector_line(&format!("{name}/{ident}"), &w.hints, &perm));
            out.push('\n');
        }
    }
    for (name, values) in padding_vectors() {
        out.push_str(&vector_line(&name, &values, &perm));
        out.push('\n');
    }
    // Milestone M10: the same for the requests of the synthetic models of Gemma 3's shape, after
    // the lines the file had before.
    out.push_str(
        "# Since milestone M10: the hints of the requests of the synthetic models of the integer Gemma 3
# (SPEC-0004), made in the same way; convert/intgpt2/gemma3 reads them from here.
",
    );
    for name in GEMMA3_SYNTH {
        let (data, requests) = synthetic_requests(fixtures, name)?;
        for (ident, prompt, reply) in requests {
            let w = intgpt2_host::witness(&data, &prompt, &reply, &mut intgpt2_model::Direct)?;
            out.push_str(&vector_line(&format!("{name}/{ident}"), &w.hints, &perm));
            out.push('\n');
        }
    }
    Ok(out)
}

/// One [`Poseidon2`] for the whole process: making one builds SP1's round constants.
pub fn shared() -> &'static Poseidon2 {
    static PERM: std::sync::OnceLock<Poseidon2> = std::sync::OnceLock::new();
    PERM.get_or_init(Poseidon2::new)
}

/// Keccak-256 of the values as little-endian bytes, natively (`tiny-keccak` 2.0.2). The digest of
/// the hints of the variant of the guest built with the feature `hints-keccak`, which milestone M7
/// measures beside Poseidon2; never the recorded program's.
pub struct Keccak256;

impl ValuesDigest for Keccak256 {
    fn digest(&self, values: &[i32]) -> [u8; 32] {
        use tiny_keccak::{Hasher, Keccak};
        let mut h = Keccak::v256();
        for chunk in values.chunks(4096) {
            let bytes: Vec<u8> = chunk.iter().flat_map(|v| v.to_le_bytes()).collect();
            h.update(&bytes);
        }
        let mut out = [0u8; 32];
        h.finalize(&mut out);
        out
    }
}

/// The features the guest of this build was compiled with (`build.rs`): empty for the recorded
/// program.
pub const GUEST_FEATURES: &str = env!("INTGPT2_GUEST_FEATURES");

/// The digest of the hints that the guest of this build computes, natively: SP1's Poseidon2, or
/// Keccak-256 for the variant of milestone M7. Every native run of the check in this crate takes
/// its digest from here, so that it derives the guest's own seed.
pub fn guest() -> &'static dyn ValuesDigest {
    if GUEST_FEATURES.split(',').any(|f| f == "hints-keccak") {
        &Keccak256
    } else {
        shared()
    }
}

/// The name of [`guest`], for what the commands print.
pub fn guest_name() -> &'static str {
    if GUEST_FEATURES.split(',').any(|f| f == "hints-keccak") {
        "Keccak-256, the variant of milestone M7 (feature hints-keccak)"
    } else {
        "SP1's Poseidon2"
    }
}
