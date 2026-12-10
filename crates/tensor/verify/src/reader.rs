//! The reader of a proof. A proof is a sequence of 64-bit little-endian words: integers, elements of
//! Goldilocks (one word, below g), elements of the extension (two words) and digests (four words, each
//! the two 32-bit elements of KoalaBear it holds, each below q). The guest reads them in place from its
//! input buffer, which SP1 aligns to 8 bytes.
//!
//! The reader refuses a proof that ends before the verifier has read what it needs, a value that is not
//! canonical, and anything after the last value the verifier reads ([`Reader::finish`]). A failed check
//! is a panic (D-010).
use crate::field::{Gl, Gl2, G};
use crate::sponge::{Digest, Q};

pub const ENDS_EARLY: &str = "proof reader: the proof ends early";
pub const AFTER: &str = "proof reader: bytes after the proof";
pub const NOT_CANONICAL: &str = "proof reader: a value is not below its modulus";

pub struct Reader<'a> {
    words: &'a [u64],
    /// Bytes after the last whole word.
    tail: usize,
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(words: &'a [u64], tail: usize) -> Self {
        Reader { words, tail, pos: 0 }
    }

    /// Words read so far: the offset of the next value.
    pub fn position(&self) -> usize {
        self.pos
    }

    #[inline(always)]
    pub fn u64(&mut self) -> u64 {
        assert!(self.pos < self.words.len(), "{}", ENDS_EARLY);
        let v = self.words[self.pos];
        self.pos += 1;
        v
    }

    #[inline(always)]
    pub fn gl(&mut self) -> Gl {
        let v = self.u64();
        assert!(v < G, "{}", NOT_CANONICAL);
        Gl(v)
    }

    #[inline(always)]
    pub fn gl2(&mut self) -> Gl2 {
        Gl2([self.gl().0, self.gl().0])
    }

    #[inline(always)]
    pub fn digest(&mut self) -> Digest {
        let mut d = [0u32; 8];
        for k in 0..4 {
            let w = self.u64();
            d[2 * k] = w as u32;
            d[2 * k + 1] = (w >> 32) as u32;
        }
        assert!(d.iter().all(|&v| v < Q), "{}", NOT_CANONICAL);
        d
    }

    /// `n` elements of Goldilocks in place: a row of the commitment.
    #[inline(always)]
    pub fn row(&mut self, n: usize) -> &'a [u64] {
        assert!(self.pos + n <= self.words.len(), "{}", ENDS_EARLY);
        let r = &self.words[self.pos..self.pos + n];
        self.pos += n;
        assert!(r.iter().all(|&v| v < G), "{}", NOT_CANONICAL);
        r
    }

    /// The proof must end where the verifier stopped reading.
    pub fn finish(&self) {
        assert!(self.pos == self.words.len() && self.tail == 0, "{}", AFTER);
    }
}

/// The words of a proof from its bytes, natively; the bytes after the last whole word are counted.
pub fn words_of(bytes: &[u8]) -> (alloc::vec::Vec<u64>, usize) {
    let words = bytes
        .chunks_exact(8)
        .map(|c| u64::from_le_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
        .collect();
    (words, bytes.len() % 8)
}
