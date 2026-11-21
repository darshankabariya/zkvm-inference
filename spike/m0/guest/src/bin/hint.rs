//! M0 spike guest: the smallest example of a hint.
//!
//! The host computes a quotient and remainder natively and passes them in. The guest does not
//! divide; it checks the hint with one multiplication. A hint is chosen by whoever runs the
//! prover, so the guest must check it: a wrong hint makes the assertion fail and the run end with
//! a non-zero exit code.
#![no_main]
sp1_zkvm::entrypoint!(main);

use sp1_zkvm::io;

pub fn main() {
    let a: u64 = io::read(); // input
    let b: u64 = io::read(); // input
    let (q, r): (u64, u64) = io::read(); // hint: claimed a / b and a % b
    let back = q.checked_mul(b).and_then(|x| x.checked_add(r));
    assert!(r < b && back == Some(a), "hint rejected");
    io::commit(&(a, b, q, r));
}
