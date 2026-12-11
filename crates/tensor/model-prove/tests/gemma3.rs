//! Milestone M29 on the synthetic models of Gemma 3's integers in `tests/fixtures/` (gemma3-synth-a: 3 layers,
//! n_embd 16, 2 query heads of 8 to 1 key-value head, d_mlp 24, a window of 6 in blocks 0 and 2; gemma3-synth-b: 3
//! layers, n_embd 20, 4 query heads of 6 to 2 key-value heads, d_mlp 28, a window of 4 in blocks 0 and 1;
//! gemma3-synth-c: 2 layers, n_embd 10, 4 heads of 6 to 2, d_mlp 14, a window of 5 in block 0, `EXP` of 48 entries
//! and `GELU` of 32; so that the width, a head's half, d_mlp and the vocabulary are cut into boxes, a head's size is
//! not a power of two, and the windows leave positions out): the witness of a whole request of the rotated
//! decoders' template gives crates/gemma3's integers and its reply, and its proof verifies with the stand-in
//! permutation (`tensor_verify::sponge::TestPerm`, not SP1's Poseidon2).
use std::panic::{catch_unwind, AssertUnwindSafe};

use intgemma3_model::{greedy, Model};
use intgpt2_model::Direct;
use tensor_model::circuit::PIECE_MAX;
use tensor_model::claim::Claim;
use tensor_model::desc::rotary_text;
use tensor_model::rotary::{Form, Model as RModel, Sizes, SEMANTICS};
use tensor_model::verify::{digest_bytes, verify_described};
use tensor_model_prove::prover::{commit_r, prove, Params, Proof};
use tensor_model_prove::rotary::{prepare, prepare_in, tables_of};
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
fn sizes_of(gm: &Model) -> Sizes {
    let c = &gm.w.cfg;
    let local = gm.w.layers.iter().enumerate().fold(0u64, |a, (l, b)| a | (b.local as u64) << l);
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
        gelu_log: c.n_gelu.trailing_zeros(),
        window: c.window,
        local,
        form: Form::Gemma3,
    }
}

fn desc_of(gm: &Model) -> Vec<u8> {
    rotary_text("synthetic", &sizes_of(gm)).into_bytes()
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
    let gm = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::gemma3(&bytes, &gm, &desc_of(&gm)).expect("R of the fixture");
    let prompt = tokens(p_len, gm.w.cfg.vocab);
    let reply = greedy(&gm, &prompt, r_len, &mut Direct).expect("the greedy reply");
    let prepared = prepare(&gm, &rd, &prompt, &reply).expect("the witness holds");
    let piece = if small { smallest_piece(&prepared) } else { sides_piece(&prepared) };
    let rcom = commit_r::<TestPerm>(&rd);
    let root = rcom.root();
    let proof = prove::<TestPerm>(&prepared, &rd, &rcom, &root, &Params::new(piece));
    let claim = Claim::one(digest_bytes(&root), SEMANTICS, &prompt, &reply).encode();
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
fn a_whole_request_of_each_synthetic_gemma3_model_verifies() {
    for (file, p, r) in [("gemma3-synth-a.bin", 4, 4), ("gemma3-synth-b.bin", 8, 8), ("gemma3-synth-b.bin", 1, 1), ("gemma3-synth-c.bin", 12, 4), ("gemma3-synth-a.bin", 8, 8)] {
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
    let bytes = fixture("gemma3-synth-b.bin");
    let gm = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::gemma3(&bytes, &gm, &desc_of(&gm)).expect("R");
    let prompt = tokens(8, gm.w.cfg.vocab);
    let reply = greedy(&gm, &prompt, 8, &mut Direct).expect("the greedy reply");
    let held = prepare(&gm, &rd, &prompt, &reply).expect("the witness holds");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let mapped = prepare_in(&gm, &rd, &prompt, &reply, Some(dir)).expect("the witness holds");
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
fn a_reply_or_a_description_that_is_not_the_models_is_refused() {
    let bytes = fixture("gemma3-synth-a.bin");
    let gm = Model::new(&bytes).expect("a valid fixture");
    let desc = desc_of(&gm);
    let rd = RData::gemma3(&bytes, &gm, &desc).expect("R");
    let prompt = tokens(4, gm.w.cfg.vocab);
    let mut reply = greedy(&gm, &prompt, 4, &mut Direct).expect("the greedy reply");
    reply[2] = (reply[2] + 1) % gm.w.cfg.vocab as u32;
    let err = prepare(&gm, &rd, &prompt, &reply).err().expect("refused");
    assert!(err.contains("reply token 2"), "{err}");
    // A description whose window holds in other blocks than the file's LOCAL, or of another window.
    let text = String::from_utf8(desc).expect("ASCII");
    for (from, to) in [("window 6 layers 0 2", "window 6 layers 0 1"), ("window 6 layers 0 2", "window 5 layers 0 2")] {
        let other = text.replace(from, to);
        assert_ne!(other, text);
        assert!(RData::gemma3(&bytes, &gm, other.as_bytes()).is_err(), "{to}");
    }
}

#[test]
fn a_changed_word_at_each_place_is_refused() {
    let run = run("gemma3-synth-b.bin", 4, 4, true);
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

/// Every tamper case of the rotated decoders' template on gemma3-synth-b, at its smallest piece, which cuts
/// domains, natively: each refused with its message, word for word; the witness the same after them as before.
#[test]
fn every_tamper_case_is_refused_for_its_reason() {
    let bytes = fixture("gemma3-synth-b.bin");
    let gm = Model::new(&bytes).expect("a valid fixture");
    let mut rd = RData::gemma3(&bytes, &gm, &desc_of(&gm)).expect("R");
    let prompt = tokens(8, gm.w.cfg.vocab);
    let reply = greedy(&gm, &prompt, 8, &mut Direct).expect("the greedy reply");
    let mut p = prepare(&gm, &rd, &prompt, &reply).expect("the witness holds");
    let piece = smallest_piece(&p);
    let rcom = commit_r::<TestPerm>(&rd);
    let honest = tamper::honest::<TestPerm>(&p, &rd, &rcom, piece);
    let tables = tables_of(&gm);
    let cases = tamper::rotary_cases::<TestPerm>(&mut p, &mut rd, &rcom, &gm, &tables, &honest, piece);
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
    for (name, _) in tamper::ROTARY_MODULES {
        assert!(names.contains(&name), "{name}: a case of the modules' list");
    }
    for m in ["embedding", "rmsnorm", "linear", "rotation", "attention", "gated", "residual", "head"] {
        assert!(names.iter().any(|n| tamper::module_of(n) == m), "{m}: no case");
    }
    assert_eq!(names.len(), 55, "every case is made on gemma3-synth-b: {names:?}");
}

/// Gemma 3 270M's request of 16 + 16 tokens (`tests/requests/gemma3-16x16.txt`), with the stand-in permutation:
/// its witness equal to crates/gemma3's forward pass (residual stream and logits) and its reply, proved and verified
/// natively. Needs `out/gemma3-int.bin` (scripts/m10-setup.sh). Gemma 3 270M is Google's model, under the Gemma
/// Terms of Use (https://ai.google.dev/gemma/terms), which bind whoever runs that script.
#[test]
#[ignore]
fn gemma3_270m_16x16_with_the_stand_in() {
    let root = format!("{}/../../..", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(format!("{root}/out/gemma3-int.bin")).expect("out/gemma3-int.bin");
    let text = std::fs::read_to_string(format!("{root}/tests/requests/gemma3-16x16.txt")).expect("the request");
    let list = |key: &str| -> Vec<u32> {
        let line = text.lines().find(|l| l.split_whitespace().next() == Some(key)).expect("a line");
        line.split_whitespace().skip(1).map(|t| t.parse().expect("a token")).collect()
    };
    let (prompt, reply) = (list("prompt"), list("reply"));
    let piece: u32 = std::env::var("M29_PIECE").ok().and_then(|v| v.parse().ok()).unwrap_or(24);
    let t0 = std::time::Instant::now();
    let gm = Model::new(&bytes).expect("the weights file");
    let desc = std::fs::read(format!("{root}/descriptions/gemma-3-270m.txt")).expect("Gemma 3 270M's description");
    let rd = RData::gemma3(&bytes, &gm, &desc).expect("R");
    eprintln!("R's values: {:.1} s", t0.elapsed().as_secs_f64());
    let t0 = std::time::Instant::now();
    let prepared = prepare(&gm, &rd, &prompt, &reply).expect("the witness holds");
    eprintln!("witness: {:.1} s, {} exceptions", t0.elapsed().as_secs_f64(), prepared.exceptions);
    let rcom = commit_r::<TestPerm>(&rd);
    let root_r = rcom.root();
    let t0 = std::time::Instant::now();
    let proof = prove::<TestPerm>(&prepared, &rd, &rcom, &root_r, &Params::new(piece));
    eprintln!("proof: {:.1} s, {} bytes", t0.elapsed().as_secs_f64(), proof.words.len() * 8);
    let claim = Claim::one(digest_bytes(&root_r), SEMANTICS, &prompt, &reply).encode();
    let run = Run { desc: rd.desc.clone(), claim, proof, prepared };
    verify(&run, &run.claim, &run.proof.words).expect("verifies");
    eprintln!("verified natively");
}
