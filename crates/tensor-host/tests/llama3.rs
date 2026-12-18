//! Milestone M30: the guest of a whole request (crates/tensor-model-guest) on a synthetic model of Llama 3's
//! integers, llama3-synth-b (`tests/fixtures/`, 3 layers, n_embd 20, 4 query heads of 6 to 2 key-value heads,
//! d_mlp 28, a vocabulary of 48, untied), at 8 + 8 tokens, the reply the integer model's, with SP1's permutation
//! computed natively, at the smallest piece. As `tests/gemma3.rs` for gemma3-synth-b: the honest proof is accepted
//! in SP1's executor with exit code 0, its public values the claim's bytes, C and the SHA-256 of the model's
//! description; each tamper case of `tensor_model_prove::tamper::llama_cases` is refused natively and in the
//! guest, with exit code 1, no public values, and the case's message and file word for word.
//!
//! A refused case shows that this change was refused, and nothing about changes that were not tried.
//! Run with `--release`.
use intgpt2_model::Direct;
use intllama3_model::{greedy, Model};
use tensor_host::model::{c_of, public_values, stdin};
use tensor_host::{client, digest_bytes, execute_elf, panic_message, Native, MODEL_ELF};
use tensor_model::circuit::PIECE_MAX;
use tensor_model::desc::rotary_text;
use tensor_model::rotary::{Form, Sizes};
use tensor_model::verify::verify_described;
use tensor_model_prove::prover::commit_r;
use tensor_model_prove::rotary::{prepare_llama, tables_rw, RW};
use tensor_model_prove::tamper::{claim_of, honest, llama_cases};
use tensor_model_prove::witness::RData;
use tensor_verify::verifier::Stage;

/// The cases made on llama3-synth-b: those of the proof, of the claim, of the description, of the witness, and
/// since M37 a column of the wrong part.
const CASES: usize = 58;

#[tokio::test(flavor = "multi_thread")]
async fn a_llama3_request_is_accepted_and_each_case_refused_for_its_reason() {
    let path = format!("{}/../../tests/fixtures/llama3-synth-b.bin", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let model = Model::new(&bytes).expect("a valid fixture");
    let c = &model.w.cfg;
    let vocab = c.vocab;
    let prompt: Vec<u32> = (0..8).map(|k| ((5 * k + 1) % vocab) as u32).collect();
    let reply = greedy(&model, &prompt, 8, &mut Direct).expect("the greedy reply");
    let sizes = Sizes {
        n_layer: c.n_layer,
        d: c.n_embd,
        heads: c.n_head,
        kv_heads: c.n_kv_head,
        dh: c.d_head,
        f: c.d_mlp,
        vocab,
        context: c.n_ctx,
        n_exp: c.n_exp,
        gelu_log: c.n_silu.trailing_zeros(),
        window: 0,
        local: 0,
        form: Form::Llama3 { tied: c.tied },
    };
    let desc = rotary_text("synthetic", &sizes).into_bytes();
    let mut rd = RData::llama3(&bytes, &model, &desc).expect("R");
    let mut p = prepare_llama(&model, &rd, &prompt, &reply).expect("the witness holds");
    let circ = &p.tm.circuit;
    let shapes = circ.shapes();
    let piece = (0..=PIECE_MAX).find(|&k| circ.args(&shapes, k).is_some()).expect("a piece");
    let rcom = commit_r::<Native>(&rd);
    let proof = honest::<Native>(&p, &rd, &rcom, piece);
    let claim = claim_of(&p, &digest_bytes(&rcom.root()));

    let client = client().await;
    let run = execute_elf(&client, MODEL_ELF, stdin(7, &desc, &claim, &proof.bytes())).await;
    assert_eq!(run.exit_code(), 0, "the honest proof in the guest: {:?}", run.panic());
    let cc = c_of(&proof.bytes()).unwrap();
    assert_eq!(cc, digest_bytes(&proof.c));
    assert_eq!(run.committed(), public_values(&claim, &cc, &desc), "the public values: the claim, C and the description's SHA-256");

    let tables = tables_rw(&RW::llama3(&model.w));
    let all = llama_cases::<Native>(&mut p, &mut rd, &rcom, &model, &tables, &proof, piece);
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
