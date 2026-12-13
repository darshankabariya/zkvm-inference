//! The whole request's draws from its transcript, since milestone M33 (`research/soundness-terms-build-b.md`,
//! section 7): each challenge from six words of one squeeze, three a coordinate, so that no value of a challenge has
//! probability above 2^-128.00; and a proof of work of [`GRIND_BITS`] bits before the lookups' challenges and before
//! each opening's query positions. The slice's and the block's proofs keep `crates/tensor/verify`'s draws
//! (`Sponge::challenge`, four words, and no proof of work): their programs are those of M15's and M17's records.
//!
//! **No security claim.** Nothing here is claimed to give any level of security.
use alloc::vec::Vec;

use tensor_verify::field::{Gl, Gl2};
use tensor_verify::reader::Reader;
use tensor_verify::sponge::{Perm16, Sponge, Q};
use tensor_verify::sumcheck::interpolate;

/// The bits of each proof of work: the low bits of the first word of a squeeze that must be zero.
pub const GRIND_BITS: u32 = 16;
const GRIND_MASK: u32 = (1 << GRIND_BITS) - 1;

/// The largest nonce the transcript takes: an integer below 2^60, two limbs of 30 bits.
pub const NONCE_MAX: u64 = (1 << 60) - 1;

/// q^2 as an element of Goldilocks: q^2 < 2^62 < g.
const Q2: Gl = Gl(Q as u64 * Q as u64);

/// One coordinate of a challenge from three words below q: w0 + q w1 + q^2 w2 reduced modulo g. When the words
/// are uniform the integer is uniform below q^3, so that no value has probability above ceil(q^3 / g) / q^3.
#[inline(always)]
fn coordinate(w: &[u32]) -> u64 {
    // w0 + q w1 is below q^2 < g, an element as it is.
    Gl(w[0] as u64 + Q as u64 * w[1] as u64).add(Q2.mul(Gl(w[2] as u64))).0
}

/// A challenge: its two coordinates from words 0 to 2 and 3 to 5 of one squeeze.
#[inline(always)]
pub fn challenge<P: Perm16>(t: &mut Sponge<P>) -> Gl2 {
    let w = t.squeeze_words();
    Gl2([coordinate(&w[0..3]), coordinate(&w[3..6])])
}

/// One round of a sumcheck read from the proof, as `tensor_verify::sumcheck::round` reads it, its challenge
/// drawn by [`challenge`]: checks the sum, absorbs the values, draws the challenge. Returns the next claim and
/// the challenge. A failed check is a panic with `what` as its message (D-010).
#[inline(always)]
pub fn round<P: Perm16>(claim: Gl2, degree: usize, rd: &mut Reader, t: &mut Sponge<P>, what: &'static str) -> (Gl2, Gl2) {
    let mut e = [Gl2::ZERO; 8];
    for v in e[..=degree].iter_mut() {
        *v = rd.gl2();
    }
    assert!(e[0].add(e[1]) == claim, "{}", what);
    t.gl2s(&e[..=degree]);
    let r = challenge(t);
    (interpolate(&e[..=degree], r), r)
}

/// `n` rounds one after the other; returns the last claim and the challenges, first round first.
pub fn rounds<P: Perm16>(mut claim: Gl2, degree: usize, n: usize, rd: &mut Reader, t: &mut Sponge<P>, what: &'static str) -> (Gl2, Vec<Gl2>) {
    let mut point = Vec::with_capacity(n);
    for _ in 0..n {
        let (c, r) = round(claim, degree, rd, t, what);
        claim = c;
        point.push(r);
    }
    (claim, point)
}

/// The proof of work before a draw, as the verifier checks it: the input absorbed so far is permuted in (a
/// squeeze), the transcript takes the proof's next word, the nonce, as an integer below 2^60, and the low
/// [`GRIND_BITS`] bits of the first word of the next squeeze must be zero. The draws that follow are of the state
/// after the nonce. A failed check is a panic with `what` as its message.
pub fn grind<P: Perm16>(t: &mut Sponge<P>, rd: &mut Reader, what: &'static str) {
    t.squeeze_words();
    let nonce = rd.u64();
    assert!(nonce <= NONCE_MAX, "{}", what);
    t.int(nonce);
    assert!(t.squeeze_words()[0] & GRIND_MASK == 0, "{}", what);
}

/// Whether `nonce` passes the proof of work from `state`, the transcript's state just after the squeeze that
/// [`grind`] begins with: what [`grind`] then computes, on a permutation of the caller's own, for a prover's
/// search. The transcript takes the nonce into elements 0 and 1 and pads elements 2 to 7 with zeros.
pub fn passes<P: Perm16>(probe: &mut P, state: &[u32; 16], nonce: u64) -> bool {
    let s = probe.state();
    *s = *state;
    s[0] = (nonce & 0x3FFF_FFFF) as u32;
    s[1] = (nonce >> 30) as u32;
    for v in s[2..8].iter_mut() {
        *v = 0;
    }
    probe.permute();
    probe.state()[0] & GRIND_MASK == 0
}
