//! The transcript and the hashes of the commitment's tree, over SP1's Poseidon2 permutation.
//!
//! The permutation acts on 16 elements of KoalaBear (modulus q = 2^31 - 2^24 + 1); it comes in through
//! [`Perm16`]: the guest gives it SP1's precompile, the host SP1's permutation computed natively, and
//! the tests of this workspace a stand-in. No constant of the permutation is written down here.
//!
//! - [`Sponge`]: the transcript, in overwrite mode with elements 0 to 7 the rate, as M14's
//!   `P2Transcript` (`spike/m14/verify/src/transcript.rs`): what the verifier reads is cut into limbs
//!   below 2^30, every 8 limbs overwrite the rate and the permutation is applied, a block that is not
//!   full is filled up with zeros before a challenge is drawn. A challenge in the extension is cut out
//!   of elements 0 to 3 of the state ([`Gl2::from_p2`]); a second challenge without anything absorbed
//!   in between applies the permutation again first.
//! - [`compress`]: two digests of 8 elements into one, the permutation of their concatenation cut to
//!   its first 8 elements, as M14's `compress_p2`.
//! - [`leaf_of_digest`]: a SHA-256 digest of a row taken into the tree: 16 limbs of 16 bits absorbed
//!   from a zero state, two calls of the permutation (`DIGEST_PERMS` of `model/stage4_b.py`).
//! - [`leaf_of_pair`]: two elements of the extension, a leaf of a folded codeword: 12 limbs, two calls.
//!
//! These are the simplest forms that compute the same thing in the guest and natively. None of them is
//! claimed to be a sound Fiat-Shamir transform or a collision-resistant hash.
use crate::field::{gl_limbs, Gl, Gl2};
use sha2::{Digest as _, Sha256};

/// The modulus of KoalaBear, 2^31 - 2^24 + 1.
pub const Q: u32 = 2_130_706_433;

/// SP1's Poseidon2 permutation on a state of 16 elements of KoalaBear, each below q, permuted in place.
pub trait Perm16 {
    fn state(&mut self) -> &mut [u32; 16];
    fn permute(&mut self);
}

/// A digest: 8 elements of KoalaBear.
pub type Digest = [u32; 8];

#[inline(always)]
fn permute<P: Perm16>(p: &mut P) {
    crate::field::count!(Poseidon2, 1);
    p.permute();
}

/// The transcript.
pub struct Sponge<P: Perm16> {
    pub perm: P,
    /// Rate elements written since the last permutation.
    pos: usize,
    /// Whether a challenge was cut out of the state since the last permutation.
    used: bool,
}

impl<P: Perm16> Sponge<P> {
    pub fn new(mut perm: P) -> Self {
        *perm.state() = [0; 16];
        Sponge {
            perm,
            pos: 0,
            used: false,
        }
    }

    #[inline(always)]
    pub fn limb(&mut self, l: u32) {
        self.perm.state()[self.pos] = l;
        self.pos += 1;
        if self.pos == 8 {
            permute(&mut self.perm);
            self.pos = 0;
            self.used = false;
        }
    }

    /// Words below q (digests, small integers), one limb each.
    pub fn words(&mut self, w: &[u32]) {
        for &v in w {
            assert!(v < Q, "transcript: a word is not an element of KoalaBear");
            self.limb(v);
        }
    }

    /// An integer below 2^60, as two limbs of 30 bits.
    pub fn int(&mut self, v: u64) {
        assert!(v < 1 << 60, "transcript: an integer of more than 60 bits");
        self.limb((v & 0x3FFF_FFFF) as u32);
        self.limb((v >> 30) as u32);
    }

    pub fn gl(&mut self, x: Gl) {
        let mut l = [0u32; 3];
        gl_limbs(x.0, &mut l);
        for v in l {
            self.limb(v);
        }
    }

    pub fn gl2(&mut self, x: Gl2) {
        let mut l = [0u32; 6];
        x.limbs(&mut l);
        for v in l {
            self.limb(v);
        }
    }

    pub fn gl2s(&mut self, xs: &[Gl2]) {
        for x in xs {
            self.gl2(*x);
        }
    }

    /// Elements 0 to 7 of the state after the absorbed input has been permuted in.
    pub fn squeeze_words(&mut self) -> [u32; 8] {
        if self.pos > 0 {
            for k in self.pos..8 {
                self.perm.state()[k] = 0;
            }
            permute(&mut self.perm);
            self.pos = 0;
        } else if self.used {
            permute(&mut self.perm);
        }
        self.used = true;
        let mut out = [0u32; 8];
        out.copy_from_slice(&self.perm.state()[..8]);
        out
    }

    pub fn challenge(&mut self) -> Gl2 {
        Gl2::from_p2(&self.squeeze_words()[..4])
    }

    /// `n` indices below 2^`bits`, `bits` <= 30, eight from each squeeze: the low bits of each word.
    pub fn indices(&mut self, n: usize, bits: u32) -> alloc::vec::Vec<u32> {
        assert!(bits <= 30, "an index of more than 30 bits");
        let mut out = alloc::vec::Vec::with_capacity(n);
        while out.len() < n {
            let w = self.squeeze_words();
            for v in w {
                if out.len() < n {
                    out.push(v & ((1u32 << bits) - 1));
                }
            }
        }
        out
    }
}

/// Two digests into one: the permutation of their concatenation, its first 8 elements.
#[inline(always)]
pub fn compress<P: Perm16>(p: &mut P, left: &Digest, right: &Digest) -> Digest {
    let st = p.state();
    st[..8].copy_from_slice(left);
    st[8..].copy_from_slice(right);
    permute(p);
    let mut out = [0u32; 8];
    out.copy_from_slice(&p.state()[..8]);
    out
}

/// Limbs absorbed from a zero state, 8 to a call, the last block filled up with zeros; elements 0 to 7
/// of the state after the last call.
#[inline(always)]
fn absorb_fresh<P: Perm16>(p: &mut P, limbs: &[u32]) -> Digest {
    *p.state() = [0; 16];
    for block in limbs.chunks(8) {
        let st = p.state();
        for k in 0..8 {
            st[k] = block.get(k).copied().unwrap_or(0);
        }
        permute(p);
    }
    let mut out = [0u32; 8];
    out.copy_from_slice(&p.state()[..8]);
    out
}

/// A SHA-256 digest taken into the tree: 16 limbs of 16 bits, little-endian, two calls.
#[inline(always)]
pub fn leaf_of_digest<P: Perm16>(p: &mut P, sha: &[u8; 32]) -> Digest {
    let mut limbs = [0u32; 16];
    for (k, v) in limbs.iter_mut().enumerate() {
        *v = u16::from_le_bytes([sha[2 * k], sha[2 * k + 1]]) as u32;
    }
    absorb_fresh(p, &limbs)
}

/// The SHA-256 of a row of the commitment: its elements, 8 bytes each, little-endian. On a little-endian
/// target the row's memory is those bytes, so it is hashed with one update and no copy (Q34); the digest
/// is the same either way.
#[inline(always)]
pub fn row_sha(row: &[Gl]) -> [u8; 32] {
    crate::field::count!(ShaBytes, 8 * row.len() as u64);
    crate::field::count!(ShaBlocks, (8 * row.len() as u64 + 9).div_ceil(64));
    let mut h = Sha256::new();
    #[cfg(target_endian = "little")]
    {
        // SAFETY: `Gl` is `repr(transparent)` over `u64`, so the row is 8 * len initialised bytes, and on a
        // little-endian target the bytes of each element are its `to_le_bytes`.
        let bytes = unsafe { core::slice::from_raw_parts(row.as_ptr() as *const u8, 8 * row.len()) };
        h.update(bytes);
    }
    #[cfg(not(target_endian = "little"))]
    for x in row {
        h.update(x.0.to_le_bytes());
    }
    h.finalize().into()
}

/// The leaf of a row: [`row_sha`], then [`leaf_of_digest`].
#[inline(always)]
pub fn leaf_of_row<P: Perm16>(p: &mut P, row: &[Gl]) -> Digest {
    leaf_of_digest(p, &row_sha(row))
}

/// The leaf of a pair of a folded codeword: 12 limbs, two calls.
#[inline(always)]
pub fn leaf_of_pair<P: Perm16>(p: &mut P, a: Gl2, b: Gl2) -> Digest {
    let mut limbs = [0u32; 12];
    a.limbs(&mut limbs[..6]);
    b.limbs(&mut limbs[6..]);
    absorb_fresh(p, &limbs)
}

/// The root that a leaf, its index and its siblings (from the leaf up) give. Bit `k` of the index says
/// whether the node at level `k` is the right child (1) or the left (0).
pub fn root_of_path<P: Perm16>(p: &mut P, leaf: Digest, index: u32, siblings: &[Digest]) -> Digest {
    let mut cur = leaf;
    let mut idx = index;
    for s in siblings {
        cur = if idx & 1 == 0 {
            compress(p, &cur, s)
        } else {
            compress(p, s, &cur)
        };
        idx >>= 1;
    }
    cur
}

/// A stand-in permutation for the tests of this workspace and for the prover's counting runs (feature
/// `stand-in`): a few rounds of cubing and mixing modulo q. It is not SP1's permutation and not a hash; it
/// only has to change its output when its input changes, so that the protocol's checks can be exercised
/// without SP1. It calls the permutation as often as SP1's would be called, so counts of calls made with
/// it are those of a run with SP1's.
#[cfg(any(test, feature = "stand-in"))]
pub mod stand_in {
    use super::{Perm16, Q};

    #[derive(Default, Clone)]
    pub struct TestPerm(pub [u32; 16]);

    impl Perm16 for TestPerm {
        fn state(&mut self) -> &mut [u32; 16] {
            &mut self.0
        }
        fn permute(&mut self) {
            test_permute(&mut self.0);
        }
    }

    pub fn test_permute(s: &mut [u32; 16]) {
        for round in 0..8u64 {
            let sum: u64 = s.iter().map(|&v| v as u64).sum();
            for (i, v) in s.iter_mut().enumerate() {
                let x = (*v as u64 + sum + round * 31 + i as u64 * 7919) % Q as u64;
                *v = ((x * x % Q as u64) * x % Q as u64 + 1) as u32 % Q;
            }
        }
    }
}

#[cfg(test)]
pub mod tests {
    extern crate std;
    use super::stand_in::TestPerm;
    use super::*;

    #[test]
    fn a_second_challenge_permutes_again() {
        let mut t = Sponge::new(TestPerm::default());
        t.gl2(Gl2([5, 6]));
        let a = t.challenge();
        let b = t.challenge();
        assert_ne!(a, b);
        let mut u = Sponge::new(TestPerm::default());
        u.gl2(Gl2([5, 6]));
        assert_eq!(u.challenge(), a);
        u.gl2(Gl2([5, 7]));
        assert_ne!(u.challenge(), b);
    }

    #[test]
    fn a_path_leads_to_its_root() {
        let mut p = TestPerm::default();
        let leaves: std::vec::Vec<Digest> = (0..8u32).map(|i| [i; 8]).collect();
        let mut level = leaves.clone();
        let mut levels = std::vec![level.clone()];
        while level.len() > 1 {
            level = level.chunks(2).map(|c| compress(&mut p, &c[0], &c[1])).collect();
            levels.push(level.clone());
        }
        let root = levels.last().unwrap()[0];
        let idx = 5usize;
        let siblings: std::vec::Vec<Digest> = (0..3).map(|k| levels[k][(idx >> k) ^ 1]).collect();
        assert_eq!(root_of_path(&mut p, leaves[idx], idx as u32, &siblings), root);
        assert_ne!(root_of_path(&mut p, leaves[idx], 4, &siblings), root);
    }
}
