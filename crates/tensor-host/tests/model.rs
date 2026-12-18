//! Milestones M18 and M19: the guest of a whole request (crates/tensor-model-guest) on synth-b
//! (`tests/fixtures/`, 3 layers, n_embd 24 of 3 heads of 8, d_mlp 40, a vocabulary of 48) at 8 + 8 tokens, the
//! reply the integer model's, with SP1's permutation computed natively, at the smallest piece, where the tables'
//! sides have an argument of their own and domains are cut across arguments (M19). The honest proof is accepted
//! in SP1's executor with exit code 0, and its public values are the claim's bytes, C and the SHA-256 of the
//! model's description (M28); a run that stops before the end commits nothing; each tamper case of
//! `tensor_model_prove::tamper::cases` is refused natively and in the guest, with exit code 1, no public values,
//! and the case's message and file word for word.
//! The cases on GPT-2 124M are the exit test's (scripts/m19-exit-test.sh).
//!
//! A refused case shows that this change was refused, and nothing about changes that were not tried.
//! Run with `--release`.
use intgpt2_model::{greedy, Direct, Model};
use tensor_host::model::{c_of, public_values, stdin};
use tensor_host::{client, digest_bytes, execute_elf, panic_message, Native, MODEL_ELF};
use tensor_model::circuit::PIECE_MAX;
use tensor_model::desc::gpt2_text;
use tensor_model::verify::verify_described;
use tensor_model_prove::prover::commit_r;
use tensor_model_prove::tamper::{cases, claim_of, honest};
use tensor_model_prove::witness::{prepare, sizes_of, tables_of, RData};
use tensor_verify::verifier::Stage;

/// The cases made on synth-b: those of the proof, those of the claim, those of the description, those of the
/// witness, and since M37 a column of the wrong part.
const CASES: usize = 54;

#[tokio::test(flavor = "multi_thread")]
async fn the_request_is_accepted_and_each_case_refused_for_its_reason() {
    let path = format!("{}/../../tests/fixtures/synth-b.bin", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let model = Model::new(&bytes).expect("a valid fixture");
    let vocab = model.w.cfg.vocab;
    let prompt: Vec<u32> = (0..8).map(|k| ((5 * k + 1) % vocab) as u32).collect();
    let reply = greedy(&model, &prompt, 8, &mut Direct).expect("the greedy reply");
    let desc = gpt2_text("synthetic", &sizes_of(&model.w.cfg).expect("sizes")).into_bytes();
    let mut rd = RData::new(&bytes, &model, &desc).expect("R");
    let mut p = prepare(&model, &rd, &prompt, &reply).expect("the witness holds");
    let circ = &p.tm.circuit;
    let shapes = circ.shapes();
    let piece = (0..=PIECE_MAX).find(|&k| circ.args(&shapes, k).is_some()).expect("a piece");
    let rcom = commit_r::<Native>(&rd);
    let proof = honest::<Native>(&p, &rd, &rcom, piece);
    let claim = claim_of(&p, &digest_bytes(&rcom.root()));

    let client = client().await;
    let run = execute_elf(&client, MODEL_ELF, stdin(7, &desc, &claim, &proof.bytes())).await;
    assert_eq!(run.exit_code(), 0, "the honest proof in the guest: {:?}", run.panic());
    let c = c_of(&proof.bytes()).unwrap();
    assert_eq!(c, digest_bytes(&proof.c));
    let committed = run.committed();
    assert_eq!(committed, public_values(&claim, &c, &desc), "the public values: the claim, C and the description's SHA-256");
    assert_eq!(&committed[..claim.len()], &claim[..], "the public values begin with the claim");
    for stop in 0..7 {
        let run = execute_elf(&client, MODEL_ELF, stdin(stop, &desc, &claim, &proof.bytes())).await;
        assert_eq!((run.exit_code(), run.committed().len()), (0, 0), "stop {stop}: exit 0, nothing committed");
    }

    let tables = tables_of(&model);
    let all = cases::<Native>(&mut p, &mut rd, &rcom, &model, &tables, &proof, piece);
    assert_eq!(all.len(), CASES, "the cases made");
    for (k, case) in all.iter().enumerate() {
        let what = format!("case {} ({}): {}", k + 1, case.name, case.change);
        let (w, tail) = tensor_host::words(&case.bytes());
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let d = case.description(&rd);
        let native = panic_message(|| {
            verify_described::<Native>(d, &case.claim, &w, tail, Stage::Full);
        });
        std::panic::set_hook(hook);
        assert_eq!(native.as_deref(), Some(case.expect), "{what}: natively");
        let run = execute_elf(&client, MODEL_ELF, stdin(7, d, &case.claim, &case.bytes())).await;
        let p = run.panic().unwrap_or_else(|| panic!("{what}: the guest did not panic"));
        assert_eq!((run.exit_code(), run.committed().len()), (1, 0), "{what}: in the guest");
        assert_eq!((p.file.as_str(), p.message.as_str()), (case.file, case.expect), "{what}: in the guest");
    }
}
