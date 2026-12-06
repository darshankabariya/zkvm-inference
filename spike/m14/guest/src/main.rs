//! The guest of milestone M14: the pieces of a proof verifier, one kind at a time.
//!
//! Input stream: a `u32` mode, then the values of that mode, then its buffers. The number of paths,
//! rounds or bytes is the length of a buffer, so a run with an empty buffer is the same program doing
//! the same work except the measured part: the host subtracts the two (the method of milestone M0).
//!
//! | Mode | Values | Buffers | Work | Committed |
//! |---|---|---|---|---|
//! | 1, Merkle | hash (0 SHA-256, 1 Poseidon2), depth | the paths | the root of each path, compared with the one given | number of paths |
//! | 2, sumcheck | field (0 2^61 - 1, 1 KoalaBear^4, 2 Goldilocks^2), degree (2, 3), transcript (0 SHA-256, 1 Poseidon2) | the first claim, then each round's `d + 1` values | the check of each round | the last claim |
//! | 3, inner product | field, step (1 read, 2 table, 3 product), n | n challenges; 2^n values of the base field | read; build the table of the equality polynomial; and the inner product of the values with it | the length; three entries of the table; the inner product |
//! | 4, proof | step (1 read, 2 touch, 3 Poseidon2 of words, 4 Poseidon2 of bytes, 5 SHA-256) | the proof | read; add up its 8-byte words; hash it | the length, and the sum or the digest |
//!
//! A failed check is a panic, exit code 1.
#![no_main]
sp1_zkvm::entrypoint!(main);

extern crate alloc;

use m14_verify::eq;
use m14_verify::field::{Ext, Gl2, Kb4, M61};
use m14_verify::merkle;
use m14_verify::sumcheck;
use m14_verify::transcript::{hash_words_p2, P2Transcript, Perm16, ShaTranscript};
use sha2::{Digest, Sha256};
use sp1_zkvm::io;
use sp1_zkvm::syscalls::{Poseidon2ByteHash, Poseidon2State};

/// SP1's Poseidon2 precompile, on SP1's own state (`sp1-lib` 6.10.0, `src/poseidon2.rs`): 16
/// elements, aligned to 8 bytes, which the call permutes in place.
struct Precompile(Poseidon2State);

impl Precompile {
    fn new() -> Self {
        Precompile(Poseidon2State::default())
    }
}

impl Perm16 for Precompile {
    #[inline(always)]
    fn state(&mut self) -> &mut [u32; 16] {
        // SAFETY: `Poseidon2State` is `repr(C)` over `[u32; 16]`, and `as_mut_ptr` points at its
        // first element; the reference lives no longer than the borrow of `self`.
        unsafe { &mut *(self.0.as_mut_ptr() as *mut [u32; 16]) }
    }

    #[inline(always)]
    fn permute(&mut self) {
        self.0.permute();
    }
}

/// View an input buffer as a slice of a wider integer type, without copying. `read_vec` returns
/// 8-byte aligned buffers, so the prefix and suffix are empty (as in `spike/m0`).
fn cast<T: Copy>(bytes: &[u8]) -> &[T] {
    // SAFETY: every bit pattern is a valid u32 or u64, and the alignment is checked below.
    let (head, body, tail) = unsafe { bytes.align_to::<T>() };
    assert!(head.is_empty() && tail.is_empty(), "input buffer is not aligned");
    body
}

fn commit_element<F: Ext>(x: F) {
    let mut bytes = [0u8; 16];
    x.to_bytes(&mut bytes);
    io::commit_slice(&bytes[..F::BYTES]);
}

pub fn main() {
    match io::read::<u32>() {
        1 => merkle_paths(),
        2 => sumcheck_rounds(),
        3 => inner_product(),
        4 => proof(),
        _ => panic!("unknown mode"),
    }
}

fn merkle_paths() {
    let hash = io::read::<u32>();
    let depth = io::read::<u32>() as usize;
    let paths = io::read_vec();
    let count = match hash {
        0 => merkle::check_sha_paths(depth, &paths),
        1 => merkle::check_p2_paths(&mut Precompile::new(), depth, cast::<u32>(&paths)),
        _ => panic!("unknown hash"),
    };
    io::commit(&(count as u64));
}

fn rounds_of<F: Ext>(degree: usize, transcript: u32, words: &[F::Word]) -> F {
    let claim = F::from_words(&words[..F::WORDS]);
    let rest = &words[F::WORDS..];
    match transcript {
        0 => sumcheck::rounds(claim, rest, degree, &mut ShaTranscript([0; 32])),
        1 => sumcheck::rounds(claim, rest, degree, &mut P2Transcript(Precompile::new())),
        _ => panic!("unknown transcript"),
    }
}

fn sumcheck_rounds() {
    let field = io::read::<u32>();
    let degree = io::read::<u32>() as usize;
    let transcript = io::read::<u32>();
    let buf = io::read_vec();
    match field {
        0 => commit_element(rounds_of::<M61>(degree, transcript, cast(&buf))),
        1 => commit_element(rounds_of::<Kb4>(degree, transcript, cast(&buf))),
        2 => commit_element(rounds_of::<Gl2>(degree, transcript, cast(&buf))),
        _ => panic!("unknown field"),
    }
}

fn inner_product_of<F: Ext>(step: u32, n: usize, challenges: &[F::Word], values: &[F::BaseWord]) {
    assert_eq!(challenges.len(), n * F::WORDS, "n challenges");
    assert_eq!(values.len(), 1 << n, "2^n values");
    let r: alloc::vec::Vec<F> = challenges.chunks_exact(F::WORDS).map(F::from_words).collect();
    if step == 1 {
        io::commit(&(values.len() as u64));
        return;
    }
    let table = eq::eq_table(&r);
    if step == 2 {
        commit_element(table[0]);
        commit_element(table[table.len() / 3]);
        commit_element(table[table.len() - 1]);
        return;
    }
    commit_element(F::inner_product(values, &table));
}

fn inner_product() {
    let field = io::read::<u32>();
    let step = io::read::<u32>();
    let n = io::read::<u32>() as usize;
    let challenges = io::read_vec();
    let values = io::read_vec();
    match field {
        0 => inner_product_of::<M61>(step, n, cast(&challenges), cast(&values)),
        1 => inner_product_of::<Kb4>(step, n, cast(&challenges), cast(&values)),
        2 => inner_product_of::<Gl2>(step, n, cast(&challenges), cast(&values)),
        _ => panic!("unknown field"),
    }
}

fn proof() {
    let step = io::read::<u32>();
    let data = io::read_vec();
    io::commit(&(data.len() as u64));
    match step {
        1 => {}
        2 => {
            let sum = cast::<u64>(&data).iter().fold(0u64, |a, w| a.wrapping_add(*w));
            io::commit(&sum);
        }
        3 => {
            // A proof made of elements of KoalaBear: `hash_words_p2` checks that each word is
            // below q as it absorbs it.
            let words = cast::<u32>(&data);
            io::commit_slice(&words_to_bytes(&hash_words_p2(&mut Precompile::new(), words)));
        }
        4 => io::commit_slice(&words_to_bytes(&Poseidon2ByteHash::hash(&data))),
        5 => {
            let digest: [u8; 32] = Sha256::digest(&data).into();
            io::commit_slice(&digest);
        }
        _ => panic!("unknown step"),
    }
}

fn words_to_bytes(w: &[u32; 8]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (k, v) in w.iter().enumerate() {
        out[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
    }
    out
}
