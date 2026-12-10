//! The prover's own counts (feature `count`, exit test of milestone M15, step 4): the multiplications and
//! additions of the field and of its extension, the bytes and blocks given to SHA-256 for the rows of a
//! committed codeword, the calls of Poseidon2 and the butterflies of a transform, each under the phase of
//! the protocol the prover was in. The same counts are taken of the native verification of a proof.
//!
//! They are not all the work done (review of 7 Dec 2026, finding 27). Not counted: a negation, a halving
//! and a division by three (`neg`, `half`, `third` in `field.rs`); the products of an inverse after its
//! first; and SHA-256 of the transcript's identifier (`verifier::start`). So the native verification counts
//! fewer blocks of SHA-256 than the guest makes calls of SP1's precompile, which also makes calls of its
//! own. These are counts of operations, not of instructions or of time.
//!
//! Each thread counts into counters of its own, registered once in a global list, so that the threads
//! of the prover do not share a cache line; [`totals`] adds them up. The phase is one global value that
//! the prover's main thread sets between phases ([`set_phase`]); work of a phase finishes before the
//! next phase starts. Counting slows the prover down: its time is measured in a run without this
//! feature.
extern crate std;

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::vec::Vec;

/// What is counted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Kind {
    /// A multiplication of two elements of Goldilocks.
    BaseMul = 0,
    /// An addition or a subtraction in Goldilocks.
    BaseAdd = 1,
    /// A multiplication of two elements of the extension.
    ExtMul = 2,
    /// A multiplication of an element of the extension by one of Goldilocks.
    ExtBaseMul = 3,
    /// An addition or a subtraction in the extension.
    ExtAdd = 4,
    /// A byte given to SHA-256 (the message, without SHA-256's padding).
    ShaBytes = 5,
    /// A block of 64 bytes compressed by SHA-256, padding included.
    ShaBlocks = 6,
    /// A call of the Poseidon2 permutation.
    Poseidon2 = 7,
    /// A butterfly of a number-theoretic transform: one multiplication and two additions in Goldilocks,
    /// counted here and not again under [`Kind::BaseMul`] and [`Kind::BaseAdd`].
    Butterfly = 8,
}

pub const KINDS: usize = 9;
pub const PHASES: usize = 16;

struct Local([[AtomicU64; KINDS]; PHASES]);

static PHASE: AtomicUsize = AtomicUsize::new(0);
static ALL: Mutex<Vec<Arc<Local>>> = Mutex::new(Vec::new());

std::thread_local! {
    static MINE: Arc<Local> = {
        let local = Arc::new(Local(core::array::from_fn(|_| core::array::from_fn(|_| AtomicU64::new(0)))));
        ALL.lock().expect("counters").push(local.clone());
        local
    };
}

/// Adds `n` to the count of `kind` in the current phase.
#[inline(always)]
pub fn add(kind: Kind, n: u64) {
    let phase = PHASE.load(Relaxed);
    MINE.with(|l| l.0[phase][kind as usize].fetch_add(n, Relaxed));
}

/// Sets the phase that later counts go to.
pub fn set_phase(phase: usize) {
    assert!(phase < PHASES, "phase {phase}");
    PHASE.store(phase, Relaxed);
}

/// Every count, by phase and kind, summed over the threads.
pub fn totals() -> [[u64; KINDS]; PHASES] {
    let mut out = [[0u64; KINDS]; PHASES];
    for local in ALL.lock().expect("counters").iter() {
        for (p, row) in local.0.iter().enumerate() {
            for (k, c) in row.iter().enumerate() {
                out[p][k] += c.load(Relaxed);
            }
        }
    }
    out
}

/// Sets every count to zero.
pub fn reset() {
    for local in ALL.lock().expect("counters").iter() {
        for row in local.0.iter() {
            for c in row.iter() {
                c.store(0, Relaxed);
            }
        }
    }
    PHASE.store(0, Relaxed);
}
