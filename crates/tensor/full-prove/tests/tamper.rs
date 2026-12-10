//! The tamper cases of milestone M17 (`tensor_full_prove::tamper::cases`) on a block of synth-b, natively,
//! with the stand-in permutation: each is refused with its message, word for word. The guest's runs, with
//! SP1's Poseidon2 and the file of each message, are crates/tensor-host's.
//!
//! A refused case shows that this change was refused, and nothing about changes that were not tried.
use intgpt2_model::Model;
use tensor_full::block::{self as b, Dims};
use tensor_full::verify::verify_block;
use tensor_full_prove::gpt2::{prepare, stages};
use tensor_full_prove::prover::RCom;
use tensor_full_prove::tamper::{cases, honest};
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::verifier::Stage;

fn message(f: impl FnOnce()) -> Option<String> {
    let err = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).err()?;
    Some(match err.downcast::<String>() {
        Ok(s) => *s,
        Err(e) => e.downcast::<&str>().map(|s| s.to_string()).unwrap_or_default(),
    })
}

#[test]
fn every_case_is_refused_for_its_reason() {
    let path = format!("{}/../../../tests/fixtures/synth-b.bin", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap();
    let model = Model::new(&bytes).unwrap();
    let toks: Vec<u32> = (0..8).map(|k| ((5 * k + 1) % model.w.cfg.vocab) as u32).collect();
    let st = stages(&model, &toks);
    let p = prepare(&model, 1, st.input(1), 3);
    let rc = RCom::new::<b::Kind, TestPerm>(&p.block.circuit, &p.wd);
    let proof = honest::<TestPerm>(&p, &rc);
    let all = cases::<TestPerm>(&p, &rc, &proof);
    let base = Dims { log_t: 0, log_e: 0, ..p.block.dims };
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut lines = Vec::new();
    for c in &all {
        let got = message(|| {
            verify_block::<TestPerm>(base, &c.r, &c.words, 0, Stage::Full);
        });
        lines.push((c.name, got.clone(), c.expect, c.witness.clone()));
    }
    std::panic::set_hook(hook);
    for (name, got, expect, witness) in &lines {
        println!("{name}: {got:?} (expected {expect:?}); witness: {witness:?}");
    }
    for (name, got, expect, _) in &lines {
        assert_eq!(got.as_deref(), Some(*expect), "case {name}");
    }
    let names: Vec<&str> = all.iter().map(|c| c.name).collect();
    for want in ["weight", "later", "residual", "product output", "LayerNorm", "shift", "GELU's lookup", "range", "GELU", "exception", "count"] {
        assert!(names.contains(&want), "case {want} made");
    }
}
