//! Synthetic data of the slice's shape, for the tests of this workspace and of crates/tensor-host: weights
//! whose multipliers are spread so that some values pass the clamp and some fall on each branch of GELU,
//! and activations within their bounds. They are not the model's data; the exit test's are.
use crate::witness::{Input, Weights};
use tensor_verify::field::G;
use tensor_verify::layout::{D, F, N_GELU_LOG};

/// A linear congruential generator (Knuth's constants of MMIX), its high bits.
pub struct Rng(pub u64);

impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        self.0 >> 11
    }
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % (hi - lo + 1) as u64) as i64
    }
}

/// Weights of the slice's shape: one hidden unit in 97 with a multiplier near 2^30, the others below
/// 2^22, so that the values of some pass the clamp.
pub fn weights(seed: u64) -> Weights {
    let mut r = Rng(seed);
    Weights {
        fc_w: (0..F * D).map(|_| r.range(-127, 127) as i8).collect(),
        fc_m: (0..F).map(|i| if i % 97 == 0 { r.range(1 << 29, 1 << 30) as i32 } else { r.range(1, 1 << 22) as i32 }).collect(),
        fc_b: (0..F).map(|_| r.range(-5000, 5000) as i32).collect(),
        fc_k: 40,
        gelu: (0..1i64 << N_GELU_LOG).map(|k| ((k - 8192) * 37) as i32 / 3).collect(),
    }
}

/// Activations within 16,383 on `2^log_t` positions; position 0 has the largest shift of a row (30),
/// so that `K - s` is smallest there and its values pass the clamp.
pub fn input(seed: u64, log_t: u32) -> Input {
    let mut r = Rng(seed);
    let t = 1usize << log_t;
    Input {
        log_t,
        a: (0..t * D).map(|_| r.range(-16383, 16383) as i32).collect(),
        s: (0..t).map(|tt| if tt == 0 { 30 } else { r.range(0, 30) as u32 }).collect(),
    }
}

/// One word of a proof that holds an element of Goldilocks, moved by 1 and kept below g, so that the
/// change is refused by the check that reads the value and not by the reader's check of its range.
pub fn bump(words: &mut [u64], at: usize) {
    words[at] = (words[at] + 1) % G;
}
