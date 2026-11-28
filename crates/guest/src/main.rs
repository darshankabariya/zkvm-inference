//! The SP1 guest of the first prover.
//!
//! It reads a claim (`intgpt2_claim`: mode, model commitment, semantics identifier, prompt, reply)
//! and a weights file, and stops with a panic, which SP1 reports as exit code 1, unless all of
//! this holds:
//!
//! 1. the claim is well formed and names the semantics this program implements
//!    (`intgpt2_model::SEMANTICS_ID`);
//! 2. the SHA-256 of the weights file is the model commitment, and the file is a valid weights
//!    file (SPEC-0003, sections 5.3 and 6);
//! 3. at every reply position the reply token is the top token (SPEC-0003, section 4.10) of the
//!    logits that the integer forward pass gives at the position before, reading the prompt
//!    followed by the reply (SPEC-0001, section 3).
//!
//! Then it commits the claim, byte for byte as read, as its public values, followed by a digest of
//! the logits it computed. That digest is a test aid for comparing the guest with the native
//! forward pass; it is not part of the claim of SPEC-0001. Since milestone M7 it is
//! `intgpt2_check::digest` of the logits, the sponge over SP1's Poseidon2 precompile that also
//! gives the digest of the hints; until then it was the SHA-256 of their bytes.
//!
//! Since milestone M12 the claim is a batch of one or more requests on one model
//! (`intgpt2_claim::Batch`), and one run, so one proof, is about all of them. The guest hashes
//! and loads the weights file once, runs the requests one after the other, each from an empty
//! state, and commits the batch followed by one digest of logits for each request, in their
//! order. In mode checked the hints of all requests are one buffer with one digest and one seed,
//! and the pass over a weight matrix is made once, at the first product with that matrix
//! (`specs/SPEC-0002-checked-matmul.md`, section 10). One request is a batch of one.
//!
//! Two modes behind one field of the claim. The mode decides which implementation of
//! `intgpt2_model::Products` the forward pass gets, and what the guest reads for it; the forward
//! pass itself is the same code in both.
//!
//! - Plain (design 1, milestone M2): the guest computes every matrix product itself, with
//!   `intgpt2_model::Direct`.
//! - Checked (design 2, milestone M3): the guest computes no matrix product. It reads a third
//!   input, the hints: the result of every product, computed by the host. It hashes all of them,
//!   derives its challenges from that digest and the claim, and then runs the forward pass with
//!   `intgpt2_check::Checked`, which takes each product from the hints and checks it by a random
//!   projection (`specs/SPEC-0002-checked-matmul.md`). It also stops unless the hints have
//!   exactly the length the request implies, every check passes and every hint is used. Since
//!   milestone M7 the digest of the hints is `intgpt2_check::digest` with SP1's Poseidon2
//!   precompile (decision D-011), and the guest writes it on its standard error, one line, so
//!   that the host can hold its own computation of the digest to the precompile's. That line is a
//!   test aid like the digest of the logits, and not part of the public values.
//!
//! The numbered steps in the comments are those of `plan/ARCHITECTURE.md`, "Data flow". Nothing is
//! proved by running this program in SP1's executor, and no security claim is made for it:
//! SPEC-0002 is a draft, and whether a wrong hint can pass its check has not been worked out.
//!
//! Cycle tracking. The program prints the marker lines of SP1's cycle tracker, as read in SP1's
//! source at release 6.10.0 (`crates/core/executor/src/minimal/write.rs`): a line
//! `cycle-tracker-report-start: NAME` and a line `cycle-tracker-report-end: NAME` on standard
//! output make the executor add the cycles between the two to a total for NAME, when the host is
//! built with the feature `profiling` of `sp1-sdk`. Each marker is one `write` syscall of a
//! constant string. `crates/README.md` says what each region covers.
#![no_main]
sp1_zkvm::entrypoint!(main);

use intgpt2_check::{calls, Checked, Marks, Part, Seed, Sponge, RATE};
use intgpt2_claim::{Batch, Request, MODE_CHECKED, MODE_PLAIN};
use intgpt2_model::{prim, Direct, Kind, Model, NoObserver, ProductId, Products, SEMANTICS_ID};
use sha2::{Digest, Sha256};
use sp1_zkvm::io;
use sp1_zkvm::syscalls::Poseidon2State;

// The hints are read as 32-bit integers where they lie (`as_i32s`), which is the little-endian
// encoding of SPEC-0002 only on a little-endian machine. SP1's guest target is one.
const _: () = assert!(cfg!(target_endian = "little"));

/// A region of the cycle tracker: its two marker lines.
struct Region {
    start: &'static [u8],
    end: &'static [u8],
}

macro_rules! region {
    ($name:expr) => {
        Region {
            start: concat!("cycle-tracker-report-start: ", $name, "\n").as_bytes(),
            end: concat!("cycle-tracker-report-end: ", $name, "\n").as_bytes(),
        }
    };
}

/// Seven regions, one per kind of matrix product (SPEC-0003, section 7).
macro_rules! regions {
    ($prefix:literal) => {
        [
            region!(concat!($prefix, "1-attn")),
            region!(concat!($prefix, "2-scores")),
            region!(concat!($prefix, "3-mix")),
            region!(concat!($prefix, "4-proj")),
            region!(concat!($prefix, "5-fc")),
            region!(concat!($prefix, "6-mlp-proj")),
            region!(concat!($prefix, "7-head")),
        ]
    };
}

// Outside the forward pass.
const EMPTY: Region = region!("empty");
const HASH_WEIGHTS: Region = region!("hash-weights");
const LOAD_WEIGHTS: Region = region!("load-weights");
const HASH_HINTS: Region = region!("hash-hints");
const DERIVE_SEED: Region = region!("derive-seed");
const FORWARD: Region = region!("forward");
const ARGMAX: Region = region!("argmax");
const LOGITS_DIGEST: Region = region!("logits-digest");
const COMMIT: Region = region!("commit");
// Inside the forward pass: every call of `Products`, by kind of product. In mode plain a call
// computes the product; in mode checked it takes the result from the hints and checks it.
const PRODUCT: [Region; 7] = regions!("product-");
// Everything between two products, named after the product before it.
const BEFORE_FIRST: Region = region!("other-embedding");
const AFTER: [Region; 7] = regions!("other-after-");
// Mode checked only, inside a product region: copying the hinted values, deriving the challenges
// of a check, and the one pass over a weight matrix. What is left of a product region is the
// check proper: the sums over the hinted values and the operands.
const TAKE: [Region; 7] = regions!("take-");
const CHALLENGES: [Region; 7] = regions!("challenges-");
const WEIGHT_PASS: [Region; 7] = regions!("weight-pass-");

#[inline(always)]
fn start(region: &Region) {
    io::write(1, region.start);
}

#[inline(always)]
fn end(region: &Region) {
    io::write(1, region.end);
}

fn index(kind: Kind) -> usize {
    match kind {
        Kind::Attn => 0,
        Kind::Scores => 1,
        Kind::Mix => 2,
        Kind::Proj => 3,
        Kind::Fc => 4,
        Kind::MlpProj => 5,
        Kind::Head => 6,
    }
}

/// The parts of a checked product, as regions of the cycle tracker.
struct PartRegions;

impl PartRegions {
    fn region(part: Part, kind: Kind) -> &'static Region {
        let table = match part {
            Part::Take => &TAKE,
            Part::Challenges => &CHALLENGES,
            Part::WeightPass => &WEIGHT_PASS,
        };
        &table[index(kind)]
    }
}

impl Marks for PartRegions {
    fn start(&mut self, part: Part, kind: Kind) {
        start(Self::region(part, kind));
    }

    fn end(&mut self, part: Part, kind: Kind) {
        end(Self::region(part, kind));
    }
}

/// Passes every product on to `inner` and brackets it with markers, so that each cycle of a call
/// of the forward pass falls into one region: a product, or the stretch after a product.
struct Tracked<P> {
    inner: P,
    /// The region that is open between two products.
    between: Option<&'static Region>,
}

impl<P: Products> Tracked<P> {
    fn new(inner: P) -> Self {
        Tracked {
            inner,
            between: None,
        }
    }

    /// Call before each call of the forward pass.
    fn begin(&mut self) {
        start(&BEFORE_FIRST);
        self.between = Some(&BEFORE_FIRST);
    }

    /// Call when a call of the forward pass has returned.
    fn finish(&mut self) {
        if let Some(open) = self.between.take() {
            end(open);
        }
    }

    #[inline(always)]
    fn enter(&mut self, kind: Kind) {
        self.finish();
        start(&PRODUCT[index(kind)]);
    }

    #[inline(always)]
    fn leave(&mut self, kind: Kind) {
        end(&PRODUCT[index(kind)]);
        let after = &AFTER[index(kind)];
        start(after);
        self.between = Some(after);
    }
}

impl<P: Products> Products for Tracked<P> {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        self.enter(id.kind);
        self.inner.linear(id, w, rows, n, x, y);
        self.leave(id.kind);
    }

    fn scores(
        &mut self,
        id: ProductId,
        q: &[i32],
        k: &[i32],
        d: usize,
        first: usize,
        s: &mut [i32],
    ) {
        self.enter(id.kind);
        self.inner.scores(id, q, k, d, first, s);
        self.leave(id.kind);
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        self.enter(id.kind);
        self.inner.mix(id, p, v, d, first, o);
        self.leave(id.kind);
    }
}

/// Steps 5 and 6 for one request: the forward pass over its prompt followed by its reply, and the
/// arg-max rule at every reply position. Returns the digest of the logits it compared. `prod`
/// goes on from one request of a batch to the next.
fn run<P: Products>(model: &Model, request: &Request, prod: &mut Tracked<P>) -> [u8; 32] {
    let (p, r) = (request.prompt.len(), request.reply.len());
    let tokens: Vec<u32> = request.prompt.iter().chain(&request.reply).copied().collect();
    let vocab = model.w.cfg.vocab;
    let mut st = model.start();

    // One pass over the p + r positions, in the calls of `intgpt2_check::calls`: three, because
    // the output head is needed only where a reply token is predicted, at positions p - 1 to
    // p + r - 2. A position depends only on the tokens up to it (SPEC-0003, section 4.11), so the
    // calls give what one call would. The last reply token predicts nothing, and SPEC-0001 does
    // not need the forward pass at its position. It is processed all the same, so that the
    // request has the p + r positions that the yardstick and the estimates of model/designs.py
    // count. In mode checked the order of the hints follows from these calls.
    start(&FORWARD);
    let mut logits = Vec::new();
    for call in calls(p, r) {
        prod.begin();
        let out = model
            .extend(
                &mut st,
                &tokens[call.first..call.end],
                call.logits(),
                prod,
                &mut NoObserver,
            )
            .expect("a token id or the number of positions is outside what the model accepts");
        prod.finish();
        if call.head {
            logits = out;
        }
    }
    end(&FORWARD);

    start(&ARGMAX);
    assert!(logits.len() == r * vocab);
    for (row, &token) in logits.chunks_exact(vocab).zip(&request.reply) {
        assert!(
            prim::argmax(row) as u32 == token,
            "a reply token is not the top token of the logits before it"
        );
    }
    end(&ARGMAX);

    // The test aid: the digest of the logits, the values position after position, with the
    // sponge of the digest of the hints (milestone M7; SHA-256 of their bytes until then).
    start(&LOGITS_DIGEST);
    let digest = intgpt2_check::digest(Precompile(Poseidon2State::default()), &logits);
    end(&LOGITS_DIGEST);
    digest
}

/// SP1's Poseidon2 precompile as the permutation of `intgpt2_check::digest`: SP1's own sponge
/// state (`sp1-lib` 6.10.0, `src/poseidon2.rs`), which overwrites elements 0 to 7 with a block and
/// permutes with one call of the precompile.
struct Precompile(Poseidon2State);

impl Sponge for Precompile {
    #[inline(always)]
    fn absorb(&mut self, block: &[u32; RATE]) {
        // Every element of a block is below 2^24 (`intgpt2_check::elements`), so below the
        // modulus, which is what `absorb_field_block_unchecked` asks of its caller.
        self.0.absorb_field_block_unchecked(block);
    }

    fn output(self) -> [u32; RATE] {
        self.0.output()
    }
}

/// Writes the digest of the hints on the guest's standard error: `hints digest`, then 64
/// hexadecimal digits. The host reads it there (`intgpt2_sp1::digest::guest_hints_digest`).
fn report_hints_digest(digest: &[u8; 32]) {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut line = [b'\n'; 78];
    line[..13].copy_from_slice(b"hints digest ");
    for (i, byte) in digest.iter().enumerate() {
        line[13 + 2 * i] = HEX[(byte >> 4) as usize];
        line[14 + 2 * i] = HEX[(byte & 15) as usize];
    }
    io::write(2, &line);
}

/// The hint buffer as 32-bit integers, where it lies: no value is copied or decoded.
fn as_i32s(bytes: &[u8]) -> &[i32] {
    assert!(
        bytes.len() % 4 == 0 && bytes.as_ptr() as usize % 4 == 0,
        "the hints are not a whole number of aligned 32-bit values"
    );
    // SAFETY: the pointer is aligned for i32 and the length is a multiple of four, both checked
    // above; every bit pattern is an i32; the result borrows `bytes`, so it lives no longer; the
    // bytes were written by SP1's read of the input (`sp1_zkvm::io::read_vec`, which reads into
    // a buffer at an address that is a multiple of eight: `crates/zkvm/entrypoint/src/lib.rs`
    // at release 6.10.0).
    unsafe { core::slice::from_raw_parts(bytes.as_ptr().cast::<i32>(), bytes.len() / 4) }
}

pub fn main() {
    // What two markers cost when nothing is between them: the overhead inside every region.
    start(&EMPTY);
    end(&EMPTY);

    // Step 1: the public inputs: a batch of one or more requests on one model (`intgpt2_claim`).
    // They come from the input stream, which whoever runs the prover controls; step 7 commits
    // the same bytes, so the public values say what this run was about.
    let claim_bytes = io::read_vec();
    let batch = Batch::decode(&claim_bytes).expect("the first input is not a claim");
    assert!(
        batch.semantics == SEMANTICS_ID.as_bytes(),
        "the claim names a semantics identifier this program does not implement"
    );

    // Step 2: the weights file. One buffer, two syscalls; no instruction copies it.
    let weights = io::read_vec();
    start(&HASH_WEIGHTS);
    let digest: [u8; 32] = Sha256::digest(&weights).into();
    end(&HASH_WEIGHTS);
    assert!(
        digest == batch.commitment,
        "the SHA-256 of the weights file is not the model commitment"
    );
    start(&LOAD_WEIGHTS);
    let model = Model::new(&weights).expect("the weights file is not valid");
    end(&LOAD_WEIGHTS);

    // The mode chooses the implementation of the matrix products, and nothing else of the
    // forward pass. Either way the requests of the batch are run one after the other, each from
    // an empty state, and one digest of logits is kept for each.
    let logits_digests: Vec<[u8; 32]> = match batch.mode {
        MODE_PLAIN => {
            let mut prod = Tracked::new(Direct);
            batch
                .requests
                .iter()
                .map(|request| run(&model, request, &mut prod))
                .collect()
        }
        MODE_CHECKED => {
            // Step 3: all hints of all requests, read as one buffer, looked at as 32-bit values
            // where they lie, and hashed into one digest before any challenge exists.
            let hint_bytes = io::read_vec();
            let hints = as_i32s(&hint_bytes);
            start(&HASH_HINTS);
            #[cfg(not(feature = "hints-keccak"))]
            let digest = intgpt2_check::digest(Precompile(Poseidon2State::default()), hints);
            #[cfg(feature = "hints-keccak")]
            let digest = keccak::digest(hints);
            end(&HASH_HINTS);
            report_hints_digest(&digest);
            // Step 4: the seed of every challenge, from the batch and that digest. The challenge
            // vectors themselves are expanded from the seed when a check first needs them; each
            // is a function of the seed and of the label of its check alone, and the requests of
            // a batch share them.
            start(&DERIVE_SEED);
            let requests: Vec<(&[u32], &[u32])> = batch
                .requests
                .iter()
                .map(|request| (&request.prompt[..], &request.reply[..]))
                .collect();
            let seed = Seed::of_batch(&batch.commitment, &batch.semantics, &requests, &digest);
            end(&DERIVE_SEED);
            // Step 5, with every product taken from the hints and checked. `Checked::batch`
            // requires the hints to have exactly the length the requests imply for the sizes of
            // this model's products; a failed check panics. The pass over a weight matrix is made
            // once, at the first product with that matrix, whichever request that is in.
            let checked = Checked::batch(
                seed,
                hints,
                &model.w.cfg.shape(),
                &batch.sizes(),
                PartRegions,
            )
            .expect("the hints do not have the length the request implies")
            .panic_on_failure();
            let mut prod = Tracked::new(checked);
            let mut digests = Vec::with_capacity(batch.requests.len());
            for (i, request) in batch.requests.iter().enumerate() {
                prod.inner
                    .begin(i, request.prompt.len(), request.reply.len());
                digests.push(run(&model, request, &mut prod));
            }
            // Every hint must have been used.
            prod.inner.finish().expect("hints are left over");
            digests
        }
        _ => unreachable!("Batch::decode accepts no other mode"),
    };

    // Step 7: the public values.
    start(&COMMIT);
    io::commit_slice(&claim_bytes);
    for digest in &logits_digests {
        io::commit_slice(digest);
    }
    end(&COMMIT);
}

/// Milestone M7 only, for the measurement of the second candidate of D-011: Keccak-256 of the hints
/// as little-endian bytes, through SP1's Keccak precompile (`syscall_keccak_permute`, `sp1-zkvm`
/// 6.10.0, `src/syscalls/keccak_permute.rs`). Keccak-256 as `tiny-keccak` 2.0.2 defines it
/// (`src/keccak.rs`): rate 136 bytes, the byte 0x01 after the message and 0x80 in the last byte of
/// its block. Compiled only with the feature `hints-keccak`, which the recorded program does not
/// have; the host computes the same digest natively (`intgpt2_sp1::digest::Keccak256`).
#[cfg(feature = "hints-keccak")]
mod keccak {
    use sp1_zkvm::syscalls::syscall_keccak_permute;

    /// Values in one block of 136 bytes.
    const VALUES: usize = 34;

    pub fn digest(values: &[i32]) -> [u8; 32] {
        let mut state = [0u64; 25];
        let (blocks, rest) = values.as_chunks::<VALUES>();
        for block in blocks {
            for (lane, pair) in state.iter_mut().zip(block.as_chunks::<2>().0) {
                *lane ^= u64::from(pair[0] as u32) | u64::from(pair[1] as u32) << 32;
            }
            syscall_keccak_permute(&mut state);
        }
        let mut last = [0u8; 136];
        for (chunk, v) in last.chunks_exact_mut(4).zip(rest) {
            chunk.copy_from_slice(&v.to_le_bytes());
        }
        last[4 * rest.len()] ^= 0x01;
        last[135] ^= 0x80;
        for (lane, bytes) in state.iter_mut().zip(last.as_chunks::<8>().0) {
            *lane ^= u64::from_le_bytes(*bytes);
        }
        syscall_keccak_permute(&mut state);
        let mut out = [0u8; 32];
        for (chunk, lane) in out.chunks_exact_mut(8).zip(&state[..4]) {
            chunk.copy_from_slice(&lane.to_le_bytes());
        }
        out
    }
}

/// Milestone M13 only, for step 3 of its plan: SP1's 256-bit multiply-add
/// (`syscall_uint256_mul_with_carry`, `sp1-zkvm` 6.10.0, `src/syscalls/uint256_ops.rs`, line 52) as the
/// operation of `intgpt2_check::wide`, the accumulator both its third operand and its result
/// (`research/evidence/sp1-findings.md`, section H17). The 256 bits above the result go to `high`, a
/// place the caller keeps for a whole sum, and are zero for every sum of the check. Compiled only with
/// the feature `sums-uint256`, which the recorded program does not have.
#[cfg(feature = "sums-uint256")]
impl intgpt2_check::wide::MulAdd for PartRegions {
    #[inline(always)]
    fn mul_add(&mut self, a: &[u64; 4], b: &[u64; 4], acc: &mut [u64; 4], high: &mut [u64; 4]) {
        let acc: *mut [u64; 4] = acc;
        sp1_zkvm::syscalls::syscall_uint256_mul_with_carry(a, b, acc, acc, high);
    }
}
