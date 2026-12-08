//! The relations of every kind of domain, written again in C++ for the card (`include/card/relations.cuh`), against
//! the Rust of `crates/tensor/full` and `crates/tensor/model`: at points drawn at random, the sum `Eval` gives and the
//! numerators and denominators `Leaves` gives are the Rust's, for each domain of GPT-2 124M's statement and of the
//! two synthetic models'. Field arithmetic is exact, so a single wrong term, place or constant shows at a random
//! point but with a chance of about the degree over g.
use std::collections::HashSet;

use tensor_card::*;
use tensor_full::terms::{delta_powers, shape, Mode, Terms, MAX_COMPS};
use tensor_model::gpt2::{model, Dims, Sizes};
use tensor_model::kinds::Kind;
use tensor_verify::field::{Gl2, G};

/// SplitMix64: the same draws on every run.
struct Draw(u64);

impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn gl(&mut self) -> u64 {
        loop {
            let v = self.next();
            if v < G {
                return v;
            }
        }
    }
    fn gl2(&mut self) -> Gl2 {
        Gl2([self.gl(), self.gl()])
    }
    /// A value of a cell: small, as the witness has them.
    fn cell(&mut self) -> Gl2 {
        Gl2([self.next() & 0xFFFF, 0])
    }
}

fn flat(v: &[Gl2]) -> Vec<u64> {
    v.iter().flat_map(|x| x.0).collect()
}

fn rust_leaves(kind: &Kind, v: &[Gl2], gamma: Gl2, dpow: &[Gl2; MAX_COMPS]) -> Vec<(Gl2, Gl2)> {
    let mut out = Vec::new();
    let mut t = Terms::new(Mode::Leaves { gamma, dpow, out: &mut out });
    tensor_full::terms::Relations::terms(kind, v, &mut t);
    out
}

fn check(kind: &Kind, n_in: usize, d: &mut Draw, points: usize) {
    let ck = card_kind(kind);
    let sh = shape(kind, n_in);
    for p in 0..points {
        let v: Vec<Gl2> = (0..n_in).map(|_| if p % 2 == 0 { d.gl2() } else { d.cell() }).collect();
        let coeff: Vec<Gl2> = (0..sh.terms).map(|_| d.gl2()).collect();
        let (gamma, delta) = (d.gl2(), d.gl2());
        let dpow = delta_powers(delta);
        let want = tensor_full::terms::eval(kind, &v, &coeff, gamma, &dpow);
        let (fv, fc, fg, fd) = (flat(&v), flat(&coeff), flat(&[gamma]), flat(&dpow));
        let mut got = [0u64; 2];
        unsafe {
            card_eval(ck.id, ck.bits, ck.a, ck.b, fv.as_ptr(), n_in as u32, fc.as_ptr(), sh.terms as u32, fg.as_ptr(),
                      fd.as_ptr(), got.as_mut_ptr());
        }
        assert_eq!(Gl2(got), want, "Eval of {kind:?} ({n_in} inputs, {} terms) at point {p}", sh.terms);
        let leaves = rust_leaves(kind, &v, gamma, &dpow);
        assert_eq!(leaves.len(), sh.tables.len(), "the Rust's lookups of {kind:?}");
        let (mut num, mut den) = (vec![0u64; 256], vec![0u64; 256]);
        let n = unsafe {
            card_leaves(ck.id, ck.bits, ck.a, ck.b, fv.as_ptr(), n_in as u32, fg.as_ptr(), fd.as_ptr(), num.as_mut_ptr(),
                        den.as_mut_ptr(), 128)
        };
        assert_eq!(n as usize, leaves.len(), "the lookups of {kind:?}");
        for (l, &(nn, dd)) in leaves.iter().enumerate() {
            assert_eq!((Gl2([num[2 * l], num[2 * l + 1]]), Gl2([den[2 * l], den[2 * l + 1]])), (nn, dd),
                       "lookup {l} of {kind:?} at point {p}");
        }
    }
}

#[test]
fn every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms() {
    let synth_a = Sizes { n_layer: 2, d: 16, heads: 2, dh_log: 3, f: 64, vocab: 64, n_ctx: 24, n_exp: 22528, gelu_log: 14 };
    let synth_b = Sizes { n_layer: 3, d: 24, heads: 3, dh_log: 3, f: 40, vocab: 48, n_ctx: 20, n_exp: 22528, gelu_log: 14 };
    let mut d = Draw(0x6d32_3020_6361_7264);
    let mut seen: HashSet<(CardKind, usize)> = HashSet::new();
    let mut ids: HashSet<u32> = HashSet::new();
    for (s, dims) in [
        (Sizes::GPT2, Dims { log_t: 5, log_r: 4, log_e: 8 }),
        (Sizes::GPT2, Dims { log_t: 10, log_r: 9, log_e: 12 }),
        (synth_a, Dims { log_t: 3, log_r: 2, log_e: 2 }),
        (synth_b, Dims { log_t: 3, log_r: 2, log_e: 2 }),
    ] {
        let m = model(s, dims);
        for dom in &m.circuit.domains {
            if seen.insert((card_kind(&dom.kind), dom.inputs.len())) {
                ids.insert(card_kind(&dom.kind).id);
                check(&dom.kind, dom.inputs.len(), &mut d, 6);
            }
        }
    }
    // The kinds of the whole model's statement: the fourteen of `card_kind` but the block's input `X` (number 0),
    // which only the statement of one block has (crates/tensor/full, milestone M17).
    assert_eq!(ids.len(), 13, "every kind of domain is checked: {ids:?}");
    assert!(!ids.contains(&0), "no domain of the whole model is of the kind X");
}
