//! Milestone M18 on the synthetic models of `tests/fixtures/` (synth-a: 2 layers, n_embd 16 of 2 heads of 8,
//! d_mlp 64, a vocabulary of 64; synth-b: 3 layers, n_embd 24 of 3 heads of 8, d_mlp 40, a vocabulary of 48,
//! so that n_embd, the heads and d_mlp are cut into boxes): the witness of a whole request gives crates/model's
//! integers and its reply, and its proof verifies with the stand-in permutation
//! (`tensor_verify::sponge::TestPerm`, not SP1's Poseidon2: the tests of crates/tensor-host use SP1's).
use std::panic::{catch_unwind, AssertUnwindSafe};

use intgpt2_model::{greedy, Direct, Model};
use tensor_model::circuit::{others, PIECE_MAX};
use tensor_model::claim::Claim;
use tensor_model::gpt2::{Sizes, SEMANTICS};
use tensor_model::desc::gpt2_text;
use tensor_model::verify::{digest_bytes, verify_described};
use tensor_model_prove::prover::{commit_r, prove, Params, Proof};
use tensor_model_prove::tamper;
use tensor_model_prove::witness::{prepare, prepare_in, sizes_of, tables_of, Prepared, RData};
use tensor_verify::reader::words_of;
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::verifier::Stage;

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/../../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The description of a synthetic model: GPT-2's decoder at the file's sizes.
fn desc_of(im: &Model) -> Vec<u8> {
    gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).into_bytes()
}

fn tokens(n: usize, vocab: usize) -> Vec<u32> {
    (0..n).map(|k| ((7 * k + 3) % vocab) as u32).collect()
}

/// The smallest piece that holds every lookup: the most lookup arguments. On the synthetic models it is below
/// the tables' sides, which have an argument of their own, and it cuts domains across arguments (milestone M19).
fn smallest_piece(p: &Prepared) -> u32 {
    let circ = &p.tm.circuit;
    let shapes = circ.shapes();
    (0..=PIECE_MAX).find(|&k| circ.args(&shapes, k).is_some()).expect("a piece holds the model")
}

/// The smallest piece that holds the tables' sides: no domain of the synthetic models is cut there.
fn sides_piece(p: &Prepared) -> u32 {
    let sides = p.tm.circuit.sides_size();
    (0..=PIECE_MAX).find(|&k| 1u64 << k >= sides).expect("a piece holds the sides")
}

struct Run {
    sizes: Sizes,
    desc: Vec<u8>,
    claim: Vec<u8>,
    proof: Proof,
    prepared: Prepared,
    arguments: usize,
    /// The sumchecks of cut domains' lookups after their own arguments' (tensor-model's `others`).
    cuts: usize,
}

/// Which piece a run takes.
#[derive(Clone, Copy)]
enum Piece {
    Smallest,
    Sides,
    Of(u32),
}

fn run(file: &str, p_len: usize, r_len: usize, piece: Piece) -> Run {
    let bytes = fixture(file);
    let im = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R of the fixture");
    let prompt = tokens(p_len, im.w.cfg.vocab);
    let reply = greedy(&im, &prompt, r_len, &mut Direct).expect("the greedy reply");
    let prepared = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
    let piece = match piece {
        Piece::Smallest => smallest_piece(&prepared),
        Piece::Sides => sides_piece(&prepared),
        Piece::Of(k) => k,
    };
    let circ = &prepared.tm.circuit;
    let args = circ.args(&circ.shapes(), piece).expect("the piece holds the model");
    let arguments = args.len();
    let cuts = others(&args, circ.domains.len()).iter().map(|o| o.len()).sum();
    let rcom = commit_r::<TestPerm>(&rd);
    let root = rcom.root();
    let proof = prove::<TestPerm>(&prepared, &rd, &rcom, &root, &Params::new(piece));
    let claim = Claim::one(digest_bytes(&root), SEMANTICS, &prompt, &reply).encode();
    Run { sizes: sizes_of(&im.w.cfg).expect("sizes"), desc: rd.desc.clone(), claim, proof, prepared, arguments, cuts }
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
            assert_eq!(v.desc, tensor_model::desc::digest(desc), "the description's SHA-256");
            Ok(())
        }
        Ok(None) => Err("stopped early".into()),
        Err(e) => Err(e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()),
    }
}

#[test]
fn a_whole_request_of_each_synthetic_model_verifies() {
    // At the smallest piece the tables' sides (more than 2^18 leaves) have an argument of their own, and each
    // domain whose lookups are more than a piece is cut across arguments, with one more sumcheck at each
    // argument after its own (milestone M19). At the smallest piece that holds the sides, every domain is whole:
    // the domains fill one argument, and the sides take another where they do not fit with them (M18's
    // layouts).
    let mut got = Vec::new();
    for (file, p, r) in [("synth-a.bin", 4, 4), ("synth-b.bin", 8, 8), ("synth-b.bin", 1, 1), ("synth-a.bin", 12, 4)] {
        for piece in [Piece::Smallest, Piece::Sides] {
            let run = run(file, p, r, piece);
            verify(&run, &run.claim, &run.proof.words).unwrap_or_else(|e| panic!("{file} {p} + {r}: {e}"));
            let t = p + r;
            assert_eq!(run.prepared.logits.len(), r * run.sizes.vocab, "{file}: the logits of the reply's positions");
            assert_eq!(1usize << run.prepared.tm.dims.log_t, t);
            got.push((file, p, r, run.arguments, run.cuts));
        }
    }
    let want = [
        ("synth-a.bin", 4, 4, 120, 84),
        ("synth-a.bin", 4, 4, 1, 0),
        ("synth-b.bin", 8, 8, 50, 18),
        ("synth-b.bin", 8, 8, 2, 0),
        ("synth-b.bin", 1, 1, 41, 15),
        ("synth-b.bin", 1, 1, 1, 0),
        ("synth-a.bin", 12, 4, 124, 87),
        ("synth-a.bin", 12, 4, 2, 0),
    ];
    assert_eq!(got, want, "the lookup arguments and the cut domains' sumchecks, at each piece");
}

#[test]
fn one_argument_and_the_largest_piece_verify_too() {
    let run = run("synth-b.bin", 4, 4, Piece::Of(PIECE_MAX));
    assert_eq!(run.arguments, 1);
    verify(&run, &run.claim, &run.proof.words).expect("verifies");
}

#[test]
fn a_mapped_store_and_a_streamed_batching_give_the_same_proof() {
    // The cells and the products' outputs in files mapped into memory, and the batching taken column by column
    // from its first round (milestone M19): the proof is word for word the one made in memory.
    let bytes = fixture("synth-b.bin");
    let im = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R");
    let prompt = tokens(8, im.w.cfg.vocab);
    let reply = greedy(&im, &prompt, 8, &mut Direct).expect("the greedy reply");
    let held = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let mapped = prepare_in(&im, &rd, &prompt, &reply, Some(dir)).expect("the witness holds");
    assert!(mapped.cells.is_mapped() && mapped.y.is_mapped() && !held.cells.is_mapped());
    let rcom = commit_r::<TestPerm>(&rd);
    let root = rcom.root();
    for piece in [smallest_piece(&held), sides_piece(&held)] {
        let a = prove::<TestPerm>(&held, &rd, &rcom, &root, &Params::new(piece));
        let mut params = Params::new(piece);
        params.hold = 0;
        let b = prove::<TestPerm>(&mapped, &rd, &rcom, &root, &params);
        assert!(a.words == b.words, "the same proof at a piece of 2^{piece}");
    }
}

#[test]
fn a_reply_that_is_not_the_models_is_refused_by_the_witness() {
    let bytes = fixture("synth-a.bin");
    let im = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R");
    let prompt = tokens(4, im.w.cfg.vocab);
    let mut reply = greedy(&im, &prompt, 4, &mut Direct).expect("the greedy reply");
    reply[2] = (reply[2] + 1) % im.w.cfg.vocab as u32;
    let err = prepare(&im, &rd, &prompt, &reply).err().expect("refused");
    assert!(err.contains("reply token 2"), "{err}");
    assert!(prepare(&im, &rd, &prompt, &reply[..3]).is_err(), "a reply of 3 tokens");
}

#[test]
fn a_changed_word_at_each_place_is_refused() {
    let run = run("synth-b.bin", 4, 4, Piece::Smallest);
    assert!(run.cuts > 0, "the places of the cut domains' sumchecks too");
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

/// Every tamper case of milestones M18 and M19 on synth-b, at its smallest piece, which cuts domains, natively: each refused with its message, word for word; the
/// witness the same after them as before (its changes undone).
#[test]
fn every_tamper_case_is_refused_for_its_reason() {
    let bytes = fixture("synth-b.bin");
    let im = Model::new(&bytes).expect("a valid fixture");
    let mut rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R");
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
    let run = Run { sizes: sizes_of(&im.w.cfg).expect("sizes"), desc: rd.desc.clone(), claim: tamper::claim_of(&p, &digest_bytes(&rcom.root())), proof: honest, prepared: p, arguments: 0, cuts: 0 };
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
    assert_eq!(names.len(), 50, "every case is made on synth-b: {names:?}");
    for name in tamper::DESCRIPTION_CASES {
        assert!(names.contains(&name), "{name}: a case of the description");
    }
    // Each case of a witness's change is of one module of the operation library, and every module built has one.
    for (name, _) in tamper::MODULES {
        assert!(names.contains(&name), "{name}: a case of the modules' list");
    }
    for m in ["embedding", "layernorm", "linear", "attention", "activation", "residual", "head"] {
        assert!(names.iter().any(|n| tamper::module_of(n) == m), "{m}: no case");
    }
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
    let desc = std::fs::read(format!("{root}/descriptions/gpt2-124m.txt")).expect("GPT-2's description");
    let rd = RData::new(&bytes, &im, &desc).expect("R");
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
    let run = Run { sizes: Sizes::GPT2, desc: rd.desc.clone(), claim, proof, prepared, arguments: 0, cuts: 0 };
    let t0 = std::time::Instant::now();
    verify(&run, &run.claim, &run.proof.words).expect("verifies");
    eprintln!("verified natively: {:.1} s", t0.elapsed().as_secs_f64());
}
