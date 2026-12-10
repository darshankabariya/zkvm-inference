//! A proof made by the prover is accepted by the verifier, natively, with the stand-in permutation, on
//! synthetic weights of the slice's shape; and a few changes to it are refused with the verifier's
//! messages. The real data, SP1's permutation and the guest are the exit test's (scripts/m15-exit-test.sh).
use std::panic::{catch_unwind, AssertUnwindSafe};

use tensor_prove::prover::{prove, Params, Proof, WeightsCommitment};
use tensor_prove::synthetic::{bump, input, weights};
use tensor_prove::witness::Witness;
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::verifier::{self, verify, Stage};

fn message(f: impl FnOnce()) -> Option<String> {
    let err = catch_unwind(AssertUnwindSafe(f)).err()?;
    Some(match err.downcast::<String>() {
        Ok(s) => *s,
        Err(e) => e.downcast::<&str>().map(|s| s.to_string()).unwrap_or_default(),
    })
}

fn refused(r: &[u32; 8], words: &[u64], tail: usize) -> Option<String> {
    message(|| {
        verify::<TestPerm>(r, words, tail, Stage::Full);
    })
}

#[test]
fn an_honest_proof_is_accepted_and_changes_to_it_are_refused() {
    let w = weights(1);
    let wc = WeightsCommitment::new::<TestPerm>(&w);
    let r = wc.root();
    let inp = input(2, 1);
    let mut wit = Witness::new(&inp, &w);
    wit.derive();
    assert!(wit.missing.is_empty(), "{:?}", &wit.missing[..wit.missing.len().min(5)]);
    let flags = wit.ucols[9].iter().filter(|v| v.0 != 0).count();
    let branches = wit.ucols[10].iter().filter(|v| v.0 != 0).count();
    assert!(flags > 0 && branches > 0, "the synthetic data reach the clamp ({flags}) and GELU's branches ({branches})");
    let proof: Proof = prove::<TestPerm>(&r, &wc, &w, &wit, &wit, &Params::default());
    let v = verify::<TestPerm>(&r, &proof.words, 0, Stage::Full).expect("a full run");
    assert_eq!((v.c, v.r, v.log_t, v.log_e), (proof.c, r, 1, wit.log_e));

    // One value of a round of the zero-check: refused by the round after it.
    let mut words = proof.words.clone();
    bump(&mut words, proof.at("zero.round2") + 10);
    assert_eq!(refused(&r, &words, 0).as_deref(), Some("zero-check: a round does not sum to its claim"));
    // One claimed value of a layer of the lookup argument.
    let mut words = proof.words.clone();
    bump(&mut words, proof.at("gkr.layer5.values"));
    assert_eq!(refused(&r, &words, 0).as_deref(), Some(verifier::GKR_LAYER_MSG));
    // One opened row of the request.
    let mut words = proof.words.clone();
    bump(&mut words, proof.at("open.request.query0.row"));
    assert_eq!(refused(&r, &words, 0).as_deref(), Some(verifier::REQUEST_MSGS.row_path));
    // A truncated proof, and bytes after it.
    assert_eq!(refused(&r, &proof.words[..proof.words.len() - 1], 0).as_deref(), Some(tensor_verify::reader::ENDS_EARLY));
    assert_eq!(refused(&r, &proof.words, 1).as_deref(), Some(tensor_verify::reader::AFTER));
    // Another R.
    let mut other = r;
    other[0] = (other[0] + 1) % tensor_verify::sponge::Q;
    assert_eq!(refused(&other, &proof.words, 0).as_deref(), Some(verifier::GKR_ROUND_MSG));
}
