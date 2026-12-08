//! Milestone M18 on the synthetic models of `tests/fixtures/` (synth-a: 2 layers, n_embd 16 of 2 heads of 8,
//! d_mlp 64, a vocabulary of 64; synth-b: 3 layers, n_embd 24 of 3 heads of 8, d_mlp 40, a vocabulary of 48,
//! so that n_embd, the heads and d_mlp are cut into boxes): the witness of a whole request gives crates/model's
//! integers and its reply, and its proof verifies with the stand-in permutation
//! (`tensor_verify::sponge::TestPerm`, not SP1's Poseidon2: the tests of crates/tensor-host use SP1's).
use std::panic::{catch_unwind, AssertUnwindSafe};

use intgpt2_model::{greedy, Direct, Model};
use tensor_model::circuit::PIECE_MAX;
use tensor_model::claim::Claim;
use tensor_model::gpt2::{Sizes, SEMANTICS};
use tensor_model::verify::{digest_bytes, verify_sized};
use tensor_model_prove::prover::{commit_r, prove, Params, Proof};
use tensor_model_prove::tamper;
use tensor_model_prove::witness::{prepare, sizes_of, tables_of, Prepared, RData};
use tensor_verify::reader::words_of;
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::verifier::Stage;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn tokens(n: usize, vocab: usize) -> Vec<u32> {
    (0..n).map(|k| ((7 * k + 3) % vocab) as u32).collect()
}

/// The smallest piece that holds every domain: the most lookup arguments.
fn smallest_piece(p: &Prepared) -> u32 {
    let circ = &p.tm.circuit;
    let shapes = circ.shapes();
    (0..=PIECE_MAX).find(|&k| circ.args(&shapes, k).is_some()).expect("a piece holds the model")
}

struct Run {
    sizes: Sizes,
    claim: Vec<u8>,
    proof: Proof,
    prepared: Prepared,
    arguments: usize,
}

fn run(file: &str, p_len: usize, r_len: usize, piece: Option<u32>) -> Run {
    let bytes = fixture(file);
    let im = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::new(&bytes, &im).expect("R of the fixture");
    let prompt = tokens(p_len, im.w.cfg.vocab);
    let reply = greedy(&im, &prompt, r_len, &mut Direct).expect("the greedy reply");
    let prepared = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
    let piece = piece.unwrap_or_else(|| smallest_piece(&prepared));
    let circ = &prepared.tm.circuit;
    let arguments = circ.args(&circ.shapes(), piece).expect("the piece holds the model").len();
    let rcom = commit_r::<TestPerm>(&rd);
    let root = rcom.root();
    let proof = prove::<TestPerm>(&prepared, &rd, &rcom, &root, &Params::new(piece));
    let claim = Claim::one(digest_bytes(&root), SEMANTICS, &prompt, &reply).encode();
    Run { sizes: sizes_of(&im.w.cfg).expect("sizes"), claim, proof, prepared, arguments }
}

fn verify(r: &Run, claim: &[u8], words: &[u64]) -> Result<(), String> {
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let (w, tail) = words_of(&bytes);
    let out = catch_unwind(AssertUnwindSafe(|| verify_sized::<TestPerm>(&r.sizes, claim, &w, tail, Stage::Full)));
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
fn a_whole_request_of_each_synthetic_model_verifies() {
    // The smallest piece holds the domains in one lookup argument and the tables' sides in another where they
    // do not fit together (the tables have more than 2^17 rows; GPT-2's domains fill five arguments of 2^24 at
    // 16 + 16 tokens, which the exit test of M18 proves).
    for (file, p, r, args) in [("synth-a.bin", 4, 4, 1), ("synth-b.bin", 8, 8, 2), ("synth-b.bin", 1, 1, 1), ("synth-a.bin", 12, 4, 2)] {
        let run = run(file, p, r, None);
        assert_eq!(run.arguments, args, "{file} {p} + {r}: lookup arguments at the smallest piece");
        verify(&run, &run.claim, &run.proof.words).unwrap_or_else(|e| panic!("{file} {p} + {r}: {e}"));
        let t = p + r;
        assert_eq!(run.prepared.logits.len(), r * run.sizes.vocab, "{file}: the logits of the reply's positions");
        assert_eq!(1usize << run.prepared.tm.dims.log_t, t);
    }
}

#[test]
fn one_argument_and_the_largest_piece_verify_too() {
    let run = run("synth-b.bin", 4, 4, Some(PIECE_MAX));
    assert_eq!(run.arguments, 1);
    verify(&run, &run.claim, &run.proof.words).expect("verifies");
}

#[test]
fn a_reply_that_is_not_the_models_is_refused_by_the_witness() {
    let bytes = fixture("synth-a.bin");
    let im = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::new(&bytes, &im).expect("R");
    let prompt = tokens(4, im.w.cfg.vocab);
    let mut reply = greedy(&im, &prompt, 4, &mut Direct).expect("the greedy reply");
    reply[2] = (reply[2] + 1) % im.w.cfg.vocab as u32;
    let err = prepare(&im, &rd, &prompt, &reply).err().expect("refused");
    assert!(err.contains("reply token 2"), "{err}");
    assert!(prepare(&im, &rd, &prompt, &reply[..3]).is_err(), "a reply of 3 tokens");
}

#[test]
fn a_changed_word_at_each_place_is_refused() {
    let run = run("synth-b.bin", 4, 4, None);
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
        let got = verify(&run, &run.claim, &words);
        assert!(got.is_err(), "a changed word at {name} ({at}) is refused");
        refused += 1;
    }
    assert!(refused > 100, "{refused} places");
    // The claim: another R, another reply token, another prompt token, another mode.
    let mut c = run.claim.clone();
    c[8] ^= 1;
    assert!(verify(&run, &c, &run.proof.words).is_err(), "another R");
    let mut c = run.claim.clone();
    let last = c.len() - 4;
    c[last] ^= 1;
    assert!(verify(&run, &c, &run.proof.words).is_err(), "another reply token");
    let mut c = run.claim.clone();
    c[4] = 1;
    assert_eq!(verify(&run, &c, &run.proof.words).unwrap_err(), "the claim: the mode is not build B's");
}

#[test]
fn the_claim_is_crates_claims_but_for_the_version_and_the_mode() {
    let r = [0x5au8; 32];
    let (prompt, reply) = (vec![464u32, 26450, 1364], vec![1588u32, 11]);
    let ours = Claim::one(r, SEMANTICS, &prompt, &reply).encode();
    let theirs = intgpt2_claim::Batch {
        mode: intgpt2_claim::MODE_CHECKED,
        commitment: r,
        semantics: SEMANTICS.to_vec(),
        requests: vec![intgpt2_claim::Request { prompt: prompt.clone(), reply: reply.clone() }],
    }
    .encode();
    assert_eq!(ours.len(), theirs.len());
    // Field by field: the version, the mode, then the model commitment, the semantics identifier, the number of
    // requests and each request, byte for byte.
    assert_eq!(&ours[0..4], &tensor_model::claim::VERSION.to_le_bytes());
    assert_eq!(&theirs[0..4], &intgpt2_claim::VERSION.to_le_bytes());
    assert_eq!(&ours[4..8], &tensor_model::claim::MODE_B.to_le_bytes());
    assert_eq!(&ours[8..40], &theirs[8..40]);
    assert_eq!(&ours[40..], &theirs[40..]);
    assert_ne!(tensor_model::claim::VERSION, intgpt2_claim::VERSION);
    assert!(![intgpt2_claim::MODE_PLAIN, intgpt2_claim::MODE_CHECKED].contains(&tensor_model::claim::MODE_B));
}

/// Every tamper case of milestone M18 on synth-b, natively: each refused with its message, word for word; the
/// witness the same after them as before (its changes undone).
#[test]
fn every_tamper_case_is_refused_for_its_reason() {
    let bytes = fixture("synth-b.bin");
    let im = Model::new(&bytes).expect("a valid fixture");
    let mut rd = RData::new(&bytes, &im).expect("R");
    let prompt = tokens(8, im.w.cfg.vocab);
    let reply = greedy(&im, &prompt, 8, &mut Direct).expect("the greedy reply");
    let mut p = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
    let piece = smallest_piece(&p);
    let rcom = commit_r::<TestPerm>(&rd);
    let honest = tamper::honest::<TestPerm>(&p, &rd, &rcom, piece);
    let tables = tables_of(&im);
    let cases = tamper::cases::<TestPerm>(&mut p, &mut rd, &rcom, &im, &tables, &honest, piece);
    let again = tamper::honest::<TestPerm>(&p, &rd, &rcom, piece);
    assert!(again.words == honest.words, "the witness is the honest one again after the cases");
    let run = Run { sizes: sizes_of(&im.w.cfg).expect("sizes"), claim: tamper::claim_of(&p, &digest_bytes(&rcom.root())), proof: honest, prepared: p, arguments: 0 };
    verify(&run, &run.claim, &run.proof.words).expect("the honest proof verifies");
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let got: Vec<(String, Result<(), String>)> = cases.iter().map(|c| (c.name.to_string(), verify(&run, &c.claim, &c.words))).collect();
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
    assert_eq!(names.len(), 45, "every case is made on synth-b: {names:?}");
}

/// GPT-2 124M's request of 16 + 16 tokens (`tests/requests/gpt2-16x16.txt`), with the stand-in permutation:
/// needs `out/gpt2-int.bin` (scripts/m1-setup.sh). The exit test of M18 runs it with SP1's Poseidon2.
#[test]
#[ignore]
fn gpt2_16x16_with_the_stand_in() {
    let root = format!("{}/../../..", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(format!("{root}/out/gpt2-int.bin")).expect("out/gpt2-int.bin");
    let text = std::fs::read_to_string(format!("{root}/tests/requests/gpt2-16x16.txt")).expect("the request");
    let list = |key: &str| -> Vec<u32> {
        let line = text.lines().find(|l| l.split_whitespace().next() == Some(key)).expect("a line");
        line.split_whitespace().skip(1).map(|t| t.parse().expect("a token")).collect()
    };
    let (prompt, reply) = (list("prompt"), list("reply"));
    let piece: u32 = std::env::var("M18_PIECE").ok().and_then(|v| v.parse().ok()).unwrap_or(24);
    let t0 = std::time::Instant::now();
    let im = Model::new(&bytes).expect("the weights file");
    let rd = RData::new(&bytes, &im).expect("R");
    eprintln!("R's values: {:.1} s", t0.elapsed().as_secs_f64());
    let t0 = std::time::Instant::now();
    let prepared = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
    eprintln!("witness: {:.1} s, {} exceptions", t0.elapsed().as_secs_f64(), prepared.exceptions);
    let t0 = std::time::Instant::now();
    let rcom = commit_r::<TestPerm>(&rd);
    eprintln!("R committed: {:.1} s", t0.elapsed().as_secs_f64());
    let root_r = rcom.root();
    let t0 = std::time::Instant::now();
    let proof = prove::<TestPerm>(&prepared, &rd, &rcom, &root_r, &Params::new(piece));
    eprintln!("proof: {:.1} s, {} bytes", t0.elapsed().as_secs_f64(), proof.words.len() * 8);
    for (name, d) in &proof.times {
        eprintln!("  {name}: {:.2} s", d.as_secs_f64());
    }
    let claim = Claim::one(digest_bytes(&root_r), SEMANTICS, &prompt, &reply).encode();
    let run = Run { sizes: Sizes::GPT2, claim, proof, prepared, arguments: 0 };
    let t0 = std::time::Instant::now();
    verify(&run, &run.claim, &run.proof.words).expect("verifies");
    eprintln!("verified natively: {:.1} s", t0.elapsed().as_secs_f64());
}
