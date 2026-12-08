//! Milestone M17: the guest of one block (crates/tensor-full-guest) on block 1 of synth-b (`tests/fixtures/`, 3
//! heads of 8 padded to 4, n_embd 24 padded to 32, d_mlp 40 padded to 64) at 8 positions, with SP1's
//! permutation computed natively. The honest proof is accepted in SP1's executor with exit code 0, and its
//! public values are the block's sizes, R and C; each tamper case of `tensor_full_prove::tamper::cases` is
//! refused natively and in the guest, with exit code 1, no public values, and the case's message and file word
//! for word. The cases on GPT-2 124M are the exit test's (scripts/m17-exit-test.sh).
//!
//! A refused case shows that this change was refused, and nothing about changes that were not tried.
//! Run with `--release`.
use intgpt2_model::Model;
use tensor_full::block::{self as b, Dims};
use tensor_full::verify::verify_block;
use tensor_full_prove::gpt2::{prepare, stages};
use tensor_full_prove::prover::RCom;
use tensor_full_prove::tamper::{cases, honest};
use tensor_host::block::{c_of, public_values, sizes, stdin};
use tensor_host::{client, digest_bytes, execute_elf, panic_message, Native, FULL_ELF};
use tensor_verify::verifier::Stage;

/// The cases made on this block: those of the proof and the claim, and those of the witness.
const CASES: usize = 28;

#[tokio::test(flavor = "multi_thread")]
async fn the_block_is_accepted_and_each_case_refused_for_its_reason() {
    let path = format!("{}/../../tests/fixtures/synth-b.bin", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let model = Model::new(&bytes).expect("a valid fixture");
    let toks: Vec<u32> = (0..8).map(|k| ((5 * k + 1) % model.w.cfg.vocab) as u32).collect();
    let st = stages(&model, &toks);
    let p = prepare(&model, 1, st.input(1), 3);
    assert_eq!((&p.r1, &p.r2), (&st.attn[1], &st.mlp[1]), "the block's outputs are crates/model's");
    let rc = RCom::new::<b::Kind, Native>(&p.block.circuit, &p.wd);
    let proof = honest::<Native>(&p, &rc);
    let base = Dims { log_t: 0, log_e: 0, ..p.block.dims };
    let r = digest_bytes(&rc.root());

    let client = client().await;
    let run = execute_elf(&client, FULL_ELF, stdin(7, sizes(&base), &r, &proof.bytes())).await;
    assert_eq!(run.exit_code(), 0, "the honest proof in the guest: {:?}", run.panic());
    let c = c_of(&proof.bytes()).unwrap();
    assert_eq!(c, digest_bytes(&proof.c));
    assert_eq!(run.committed(), public_values(&p.block.dims, &r, &c), "the public values: the sizes, R and C");

    let all = cases::<Native>(&p, &rc, &proof);
    assert_eq!(all.len(), CASES, "the cases made");
    for (k, case) in all.iter().enumerate() {
        let what = format!("case {} ({}): {}", k + 1, case.name, case.change);
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let native = panic_message(|| {
            verify_block::<Native>(base, &case.r, &case.words, 0, Stage::Full);
        });
        std::panic::set_hook(hook);
        assert_eq!(native.as_deref(), Some(case.expect), "{what}: natively");
        let run = execute_elf(&client, FULL_ELF, stdin(7, sizes(&base), &digest_bytes(&case.r), &case.bytes())).await;
        let p = run.panic().unwrap_or_else(|| panic!("{what}: the guest did not panic"));
        assert_eq!((run.exit_code(), run.committed().len()), (1, 0), "{what}: in the guest");
        assert_eq!((p.file.as_str(), p.message.as_str()), (case.file, case.expect), "{what}: in the guest");
    }
}
