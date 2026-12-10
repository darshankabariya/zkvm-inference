//! Milestone M17 on the synthetic models of `tests/fixtures/` (synth-a: 2 heads of 8, d_mlp 64; synth-b: 3
//! heads of 8, padded to 4, n_embd 24 padded to 32, d_mlp 40 padded to 64): the witness of a block
//! holds together and gives crates/model's integers, and its proof verifies with the stand-in
//! permutation (`tensor_verify::sponge::TestPerm`, not SP1's Poseidon2: the tests of crates/tensor-host
//! use SP1's).
use intgpt2_model::{consts, Direct, Kind, Model, ProductId, Products};
use tensor_full::block::{self as b, dom, Dims};
use tensor_full::verify::verify_block;
use tensor_full_prove::gpt2::{prepare, prove_block, stages, Prepared};
use tensor_full_prove::prover::{Params, RCom};
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::verifier::Stage;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn tokens(n: usize, vocab: usize) -> Vec<u32> {
    (0..n).map(|k| ((7 * k + 3) % vocab) as u32).collect()
}

#[test]
fn the_constants_are_crates_models() {
    assert_eq!(b::RES_MAX as i64, consts::RES_MAX);
    assert_eq!(b::V_MAX as i64, consts::V_MAX);
    assert_eq!(b::GELU_IN_MAX as i64, consts::GELU_IN_MAX);
    assert_eq!(b::LN_GAIN_SHIFT, consts::LN_GAIN_SHIFT);
    assert_eq!(b::NRM_FRAC, consts::NRM_FRAC);
    assert_eq!(b::P_BITS, consts::P_BITS);
    assert_eq!(b::ACT_BITS_MAX, consts::ACT_BITS_MAX);
    assert_eq!(b::QK_BITS_MAX, consts::QK_BITS_MAX);
    assert!(b::S_MAX < consts::SHIFT_CAP as u64);
    for n in [1usize, 8, 16, 24, 40, 64, 768, 3072, 4096, 16384] {
        assert_eq!(b::act_bits(n), consts::act_bits(n), "act_bits({n})");
        assert_eq!(b::qk_bits(n), consts::qk_bits(n), "qk_bits({n})");
    }
    let g = Dims::gpt2(4, 0);
    assert_eq!((g.bits_d(), g.bits_f(), g.qk_max(), g.d_log(), g.f_log(), g.h_log()), (14, 12, 4095, 10, 12, 4));
}

/// What crates/model's forward pass hands each product of block `l`.
#[derive(Default)]
struct Recorder {
    l: usize,
    attn: Vec<i32>,
    p: Vec<Vec<i32>>,
    proj: Vec<i32>,
    fc: Vec<i32>,
    mproj: Vec<i32>,
}

impl Products for Recorder {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        Direct.linear(id, w, rows, n, x, y);
        if id.layer == self.l {
            match id.kind {
                Kind::Attn => self.attn = x.to_vec(),
                Kind::Proj => self.proj = x.to_vec(),
                Kind::Fc => self.fc = x.to_vec(),
                Kind::MlpProj => self.mproj = x.to_vec(),
                _ => {}
            }
        }
    }
    fn scores(&mut self, id: ProductId, q: &[i32], k: &[i32], d: usize, first: usize, s: &mut [i32]) {
        Direct.scores(id, q, k, d, first, s);
    }
    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        Direct.mix(id, p, v, d, first, o);
        if id.layer == self.l {
            self.p.push(p.to_vec());
        }
    }
}

fn check_block(file: &str, l: usize, log_t: u32) -> Prepared {
    let bytes = fixture(file);
    let model = Model::new(&bytes).expect("a valid fixture");
    let toks = tokens(1 << log_t, model.w.cfg.vocab);
    let st = stages(&model, &toks);
    let p = prepare(&model, l, st.input(l), log_t);
    assert_eq!(p.r1, st.attn[l], "{file} block {l}: the residual after attention");
    assert_eq!(p.r2, st.mlp[l], "{file} block {l}: the residual after the MLP");
    let mut rec = Recorder { l, ..Default::default() };
    let mut state = model.start();
    model.extend(&mut state, &toks, intgpt2_model::Logits::None, &mut rec, &mut intgpt2_model::NoObserver).unwrap();
    assert_eq!(p.acts.attn, rec.attn, "the attention's activations");
    assert_eq!(p.acts.p, rec.p, "the attention weights");
    assert_eq!(p.acts.proj, rec.proj, "the projection's activations");
    assert_eq!(p.acts.fc, rec.fc, "the MLP's activations");
    assert_eq!(p.acts.mproj, rec.mproj, "the second product of the MLP's activations");

    let rc = RCom::new::<b::Kind, TestPerm>(&p.block.circuit, &p.wd);
    let r = rc.root();
    let proof = prove_block::<TestPerm>(&p, &r, &rc, &Params::default());
    let base = Dims { log_t: 0, log_e: 0, ..p.block.dims };
    let v = verify_block::<TestPerm>(base, &r, &proof.words, 0, Stage::Full).expect("the proof verifies");
    assert_eq!((v.r, v.c, v.log_t, v.log_e), (r, proof.c, log_t, p.block.dims.log_e));
    p
}

#[test]
fn a_block_of_synth_a_verifies() {
    for (l, log_t) in [(0, 1), (0, 4), (1, 3)] {
        let p = check_block("synth-a.bin", l, log_t);
        assert_eq!(p.block.circuit.domains.len(), dom::COUNT);
    }
}

#[test]
fn a_block_of_synth_b_with_padding_verifies() {
    for (l, log_t) in [(0, 2), (2, 4)] {
        check_block("synth-b.bin", l, log_t);
    }
}

/// The verifier refuses a proof with one word changed at each named place, each for its reason. (The
/// tamper cases of crates/tensor-host run the guest in SP1's executor; these run natively.)
#[test]
fn a_changed_word_is_refused() {
    let bytes = fixture("synth-b.bin");
    let model = Model::new(&bytes).unwrap();
    let toks = tokens(8, model.w.cfg.vocab);
    let st = stages(&model, &toks);
    let p = prepare(&model, 0, st.input(0), 3);
    let rc = RCom::new::<b::Kind, TestPerm>(&p.block.circuit, &p.wd);
    let r = rc.root();
    let proof = prove_block::<TestPerm>(&p, &r, &rc, &Params::default());
    let base = Dims { log_t: 0, log_e: 0, ..p.block.dims };
    let names: Vec<String> = proof.marks.iter().map(|m| m.0.clone()).collect();
    let mut refused = 0;
    for name in &names {
        let at = proof.at(name);
        if at >= proof.words.len() {
            continue;
        }
        let mut words = proof.words.clone();
        words[at] = (words[at] + 1) % tensor_verify::field::G;
        let out = std::panic::catch_unwind(|| verify_block::<TestPerm>(base, &r, &words, 0, Stage::Full));
        let msg = match out {
            Ok(v) => panic!("{name}: a changed word verified: {v:?}"),
            Err(e) => e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default(),
        };
        println!("{name}: {msg}");
        refused += 1;
    }
    assert!(refused > 20, "{refused} places");
    // The wrong R.
    let mut r2 = r;
    r2[0] ^= 1;
    assert!(std::panic::catch_unwind(|| verify_block::<TestPerm>(base, &r2, &proof.words, 0, Stage::Full)).is_err());
}
