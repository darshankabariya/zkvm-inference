//! Milestone M30 on the synthetic models of Llama 3's integers in `tests/fixtures/` (llama3-synth-a: 3 layers,
//! n_embd 16, 2 query heads of 8 to 1 key-value head, d_mlp 24, the embedding tied to the head; llama3-synth-b: 3
//! layers, n_embd 20, 4 query heads of 6 to 2 key-value heads, d_mlp 28, untied; llama3-synth-c: 2 layers, n_embd 10,
//! 4 heads of 6 to 2, d_mlp 14, untied, `EXP` of 48 entries and `SILU` of 32; so that the width, a head's half,
//! d_mlp and the vocabulary are cut into boxes, a head's size is not a power of two, and the embedding is read from
//! `HEAD_W` and from `EMB_W`): the witness of a whole request of the rotated decoders' template in Llama 3's form
//! gives crates/llama3's integers and its reply, and its proof verifies with the stand-in permutation
//! (`tensor_verify::sponge::TestPerm`, not SP1's Poseidon2).
use std::panic::{catch_unwind, AssertUnwindSafe};

use intgpt2_model::Direct;
use intllama3_model::{greedy, Model};
use tensor_model::circuit::PIECE_MAX;
use tensor_model::claim::Claim;
use tensor_model::desc::rotary_text;
use tensor_model::rotary::{Form, Model as RModel, Sizes, LLAMA3_SEMANTICS};
use tensor_model::verify::{digest_bytes, verify_described};
use tensor_model_prove::prover::{commit_r, prove, Params, Proof};
use tensor_model_prove::rotary::{prepare_llama, prepare_llama_in, tables_rw, RW};
use tensor_model_prove::rstream::Mapped;
use tensor_model_prove::tamper;
use tensor_model_prove::witness::{Prepared, RData};
use tensor_verify::reader::words_of;
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::verifier::Stage;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The sizes of a synthetic model from its file: the context its tables' rows.
fn sizes_of(lm: &Model) -> Sizes {
    let c = &lm.w.cfg;
    Sizes {
        n_layer: c.n_layer,
        d: c.n_embd,
        heads: c.n_head,
        kv_heads: c.n_kv_head,
        dh: c.d_head,
        f: c.d_mlp,
        vocab: c.vocab,
        context: c.n_ctx,
        n_exp: c.n_exp,
        gelu_log: c.n_silu.trailing_zeros(),
        window: 0,
        local: 0,
        form: Form::Llama3 { tied: c.tied },
    }
}

fn desc_of(lm: &Model) -> Vec<u8> {
    rotary_text("synthetic", &sizes_of(lm)).into_bytes()
}

fn tokens(n: usize, vocab: usize) -> Vec<u32> {
    (0..n).map(|k| ((7 * k + 3) % vocab) as u32).collect()
}

fn smallest_piece(p: &Prepared<RModel>) -> u32 {
    let circ = &p.tm.circuit;
    let shapes = circ.shapes();
    (0..=PIECE_MAX).find(|&k| circ.args(&shapes, k).is_some()).expect("a piece holds the model")
}

fn sides_piece(p: &Prepared<RModel>) -> u32 {
    let sides = p.tm.circuit.sides_size();
    (0..=PIECE_MAX).find(|&k| 1u64 << k >= sides).expect("a piece holds the sides")
}

struct Run {
    desc: Vec<u8>,
    claim: Vec<u8>,
    proof: Proof,
    prepared: Prepared<RModel>,
}

fn run(file: &str, p_len: usize, r_len: usize, small: bool) -> Run {
    let bytes = fixture(file);
    let lm = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::llama3(&bytes, &lm, &desc_of(&lm)).expect("R of the fixture");
    let prompt = tokens(p_len, lm.w.cfg.vocab);
    let reply = greedy(&lm, &prompt, r_len, &mut Direct).expect("the greedy reply");
    let prepared = prepare_llama(&lm, &rd, &prompt, &reply).expect("the witness holds");
    let piece = if small { smallest_piece(&prepared) } else { sides_piece(&prepared) };
    let rcom = commit_r::<TestPerm>(&rd);
    let root = rcom.root();
    let proof = prove::<TestPerm>(&prepared, &rd, &rcom, &root, &Params::new(piece));
    let claim = Claim::one(digest_bytes(&root), LLAMA3_SEMANTICS, &prompt, &reply).encode();
    Run { desc: rd.desc.clone(), claim, proof, prepared }
}

fn verify(r: &Run, claim: &[u8], words: &[u64]) -> Result<(), String> {
    verify_as(r, &r.desc, claim, words)
}

/// [`verify`] with the description `desc`.
fn verify_as(r: &Run, desc: &[u8], claim: &[u8], words: &[u64]) -> Result<(), String> {
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let (w, tail) = words_of(&bytes);
    let out = catch_unwind(AssertUnwindSafe(|| verify_described::<TestPerm>(desc, claim, &w, tail, Stage::Full)));
    match out {
        Ok(Some(v)) => {
            assert_eq!(v.claim, claim, "the verified claim is the claim given");
            assert_eq!(v.c, r.proof.c, "the request's root");
            Ok(())
        }
        Ok(None) => Err("stopped early".into()),
        Err(e) => Err(e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()),
    }
}

#[test]
fn a_whole_request_of_each_synthetic_llama3_model_verifies() {
    for (file, p, r) in [("llama3-synth-a.bin", 4, 4), ("llama3-synth-b.bin", 8, 8), ("llama3-synth-b.bin", 1, 1), ("llama3-synth-c.bin", 12, 4), ("llama3-synth-a.bin", 8, 8)] {
        for small in [true, false] {
            let run = run(file, p, r, small);
            verify(&run, &run.claim, &run.proof.words).unwrap_or_else(|e| panic!("{file} {p} + {r}: {e}"));
            assert_eq!(1usize << run.prepared.tm.dims.log_t, p + r);
            assert_eq!(run.prepared.logits.len(), r * run.prepared.tm.sizes.vocab);
        }
    }
}

#[test]
fn a_mapped_store_gives_the_same_proof() {
    let bytes = fixture("llama3-synth-b.bin");
    let lm = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::llama3(&bytes, &lm, &desc_of(&lm)).expect("R");
    let prompt = tokens(8, lm.w.cfg.vocab);
    let reply = greedy(&lm, &prompt, 8, &mut Direct).expect("the greedy reply");
    let held = prepare_llama(&lm, &rd, &prompt, &reply).expect("the witness holds");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let mapped = prepare_llama_in(&lm, &rd, &prompt, &reply, Some(dir)).expect("the witness holds");
    assert!(mapped.cells.is_mapped() && !held.cells.is_mapped());
    let rcom = commit_r::<TestPerm>(&rd);
    let root = rcom.root();
    let piece = smallest_piece(&held);
    let a = prove::<TestPerm>(&held, &rd, &rcom, &root, &Params::new(piece));
    let mut params = Params::new(piece);
    params.hold = 0;
    let b = prove::<TestPerm>(&mapped, &rd, &rcom, &root, &params);
    assert!(a.words == b.words, "the same proof");
}

#[test]
fn a_reply_a_description_or_a_claim_that_is_not_the_models_is_refused() {
    let bytes = fixture("llama3-synth-a.bin");
    let lm = Model::new(&bytes).expect("a valid fixture");
    let desc = desc_of(&lm);
    let rd = RData::llama3(&bytes, &lm, &desc).expect("R");
    let prompt = tokens(4, lm.w.cfg.vocab);
    let mut reply = greedy(&lm, &prompt, 4, &mut Direct).expect("the greedy reply");
    reply[2] = (reply[2] + 1) % lm.w.cfg.vocab as u32;
    let err = prepare_llama(&lm, &rd, &prompt, &reply).err().expect("refused");
    assert!(err.contains("reply token 2"), "{err}");
    // A description of another embedding, of a sliding window, or of Gemma 3's integers.
    let text = String::from_utf8(desc).expect("ASCII");
    for (from, to) in [("embedding tied", "embedding untied"), ("window none", "window 6 layers 0 2"), ("semantics intllama3-v1", "semantics intgemma3-v1")] {
        let other = text.replace(from, to);
        assert_ne!(other, text);
        assert!(RData::llama3(&bytes, &lm, other.as_bytes()).is_err(), "{to}");
    }
    // A claim of another semantics identifier.
    let run = run("llama3-synth-a.bin", 4, 4, true);
    let reply = greedy(&lm, &prompt, 4, &mut Direct).expect("the greedy reply");
    let root = commit_r::<TestPerm>(&rd).root();
    let other = Claim::one(digest_bytes(&root), tensor_model::rotary::SEMANTICS, &prompt, &reply).encode();
    let err = verify(&run, &other, &run.proof.words).err().expect("refused");
    assert_eq!(err, tensor_model::verify::SEMANTICS_LLAMA_MSG);
}

#[test]
fn a_changed_word_at_each_place_is_refused() {
    let run = run("llama3-synth-b.bin", 4, 4, true);
    let mut places: Vec<(String, usize)> = run.proof.marks.iter().filter(|m| m.0 != "end").cloned().collect();
    places.push(("header.version".into(), 0));
    places.push(("last word".into(), run.proof.words.len() - 1));
    let mut refused = 0;
    for (name, at) in &places {
        if *at >= run.proof.words.len() {
            continue;
        }
        let mut words = run.proof.words.clone();
        words[*at] = (words[*at] + 1) % tensor_verify::field::G;
        assert!(verify(&run, &run.claim, &words).is_err(), "a changed word at {name} ({at}) is refused");
        refused += 1;
    }
    assert!(refused > 100, "{refused} places");
}

/// Every tamper case of Llama 3's form of the rotated decoders' template on llama3-synth-b, at its smallest piece,
/// which cuts domains, natively: each refused with its message, word for word; the witness the same after them as
/// before.
#[test]
fn every_tamper_case_is_refused_for_its_reason() {
    let bytes = fixture("llama3-synth-b.bin");
    let lm = Model::new(&bytes).expect("a valid fixture");
    let mut rd = RData::llama3(&bytes, &lm, &desc_of(&lm)).expect("R");
    let prompt = tokens(8, lm.w.cfg.vocab);
    let reply = greedy(&lm, &prompt, 8, &mut Direct).expect("the greedy reply");
    let mut p = prepare_llama(&lm, &rd, &prompt, &reply).expect("the witness holds");
    let piece = smallest_piece(&p);
    let rcom = commit_r::<TestPerm>(&rd);
    let honest = tamper::honest::<TestPerm>(&p, &rd, &rcom, piece);
    let tables = tables_rw(&RW::llama3(&lm.w));
    let cases = tamper::llama_cases::<TestPerm>(&mut p, &mut rd, &rcom, &lm, &tables, &honest, piece);
    let again = tamper::honest::<TestPerm>(&p, &rd, &rcom, piece);
    assert!(again.words == honest.words, "the witness is the honest one again after the cases");
    let run = Run { desc: rd.desc.clone(), claim: tamper::claim_of(&p, &digest_bytes(&rcom.root())), proof: honest, prepared: p };
    verify(&run, &run.claim, &run.proof.words).expect("the honest proof verifies");
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let got: Vec<(String, Result<(), String>)> = cases.iter().map(|c| (c.name.to_string(), verify_as(&run, c.description(&rd), &c.claim, &c.words))).collect();
    std::panic::set_hook(hook);
    let mut wrong = Vec::new();
    for (case, (name, g)) in cases.iter().zip(&got) {
        eprintln!("{name}: {g:?} (expected {:?}); witness {:?}", case.expect, case.witness);
        if g.as_ref().err().map(|m| m.as_str()) != Some(case.expect) {
            wrong.push(name.clone());
        }
    }
    assert!(wrong.is_empty(), "not refused for their reason: {wrong:?}");
    let names: Vec<&str> = cases.iter().map(|c| c.name).collect();
    for name in tamper::DESCRIPTION_CASES.iter().chain(tamper::CLAIM_CASES.iter()) {
        assert!(names.contains(name), "{name}: a case of the description or the claim");
    }
    // Each case of a witness's change is of one module of the library, and every module of the template has one.
    let missing: Vec<&str> = tamper::LLAMA_MODULES.iter().map(|(n, _)| *n).filter(|n| !names.contains(n)).collect();
    assert!(missing.is_empty(), "cases of the modules' list not made: {missing:?}");
    for m in ["embedding", "rmsnorm", "linear", "rotation", "attention", "gated", "residual", "head"] {
        assert!(names.iter().any(|n| tamper::module_of(n) == m), "{m}: no case");
    }
    for gemma in ["query norm", "window", "post norm"] {
        assert!(!names.contains(&gemma), "{gemma}: a case of Gemma 3's alone");
    }
    assert_eq!(names.len(), 53, "every case is made on llama3-synth-b: {names:?}");
}

/// The tamper cases with `R` read from the mapped weights file are those with `R` laid out, word for word: the one
/// case that changes `R`'s values (GELU's, here SiLU's table) changes the prover's values over the file's.
#[test]
fn the_tamper_cases_with_r_from_the_mapped_file_are_those_in_memory() {
    let name = "llama3-synth-a.bin";
    let bytes = fixture(name);
    let lm = Model::new(&bytes).expect("a valid fixture");
    let desc = desc_of(&lm);
    let prompt = tokens(4, lm.w.cfg.vocab);
    let reply = greedy(&lm, &prompt, 4, &mut Direct).expect("the greedy reply");
    let path = format!("{}/../../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    let map: &'static Mapped = Box::leak(Box::new(Mapped::open(std::path::Path::new(&path)).expect("mapped")));
    let lmm: &'static Model<'static> = Box::leak(Box::new(Model::new(map.bytes()).expect("a valid fixture")));
    let mut out = Vec::new();
    for from_file in [false, true] {
        let mut rd = if from_file { RData::llama3_mapped(map.bytes(), lmm, &desc) } else { RData::llama3(&bytes, &lm, &desc) }.expect("R");
        assert_eq!(rd.from_the_file(), from_file);
        let mut p = prepare_llama(&lm, &rd, &prompt, &reply).expect("the witness holds");
        let piece = smallest_piece(&p);
        let rcom = commit_r::<TestPerm>(&rd);
        let honest = tamper::honest::<TestPerm>(&p, &rd, &rcom, piece);
        let tables = tables_rw(&RW::llama3(&lm.w));
        let cases = tamper::llama_cases::<TestPerm>(&mut p, &mut rd, &rcom, &lm, &tables, &honest, piece);
        assert!(cases.iter().any(|c| c.name == "GELU"), "the case that changes R is made");
        let again = tamper::honest::<TestPerm>(&p, &rd, &rcom, piece);
        assert!(again.words == honest.words, "R and the witness are the honest ones again after the cases");
        out.push(cases.into_iter().map(|c| (c.name, c.words)).collect::<Vec<_>>());
    }
    assert!(out[0] == out[1], "the same cases, word for word");
}
