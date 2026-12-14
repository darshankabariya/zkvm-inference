//! The verifier on real proofs, made by SP1's CPU prover on this machine.
//!
//! The proofs are not tracked. `scripts/m5-exit-test.sh`, at commit `cc8f146` (removed from `main` on
//! 14 Dec 2026), made them in `out/m5` and then ran these tests with `--ignored`; a plain `cargo test` skips them, and says so. `INTGPT2_PROOFS`
//! names another folder. What is needed there:
//!
//! | File | What it is a proof of |
//! |---|---|
//! | `synth-c.proof` | the guest in mode checked on the request `synth-c-4x5.txt` of the synthetic model `synth-c`; compressed |
//! | `synth-c-core.proof` | the same run; core |
//! | `stopped.proof` | the same request with one hinted value changed: the guest stops with exit code 1; compressed |
//! | `other-program.proof` | another program, the trivial guest of milestone M0; compressed |
//! | `mock.proof` | nothing: SP1's mock of the first |
//! | `synth-c-4x5.txt` | the request |
//!
//! A refusal here shows that this change was refused. It shows nothing about changes that were
//! not tried, and it is no security claim.

mod common;

use std::borrow::BorrowMut;
use std::collections::BTreeMap;
use std::path::PathBuf;

use common::SplitMix64;
use intgpt2_claim::{Claim, MODE_CHECKED, MODE_PLAIN};
use intgpt2_verifier::program::{Program, FIELD_MODULUS};
use intgpt2_verifier::request::parse_request;
use intgpt2_verifier::{open, read, verify, Difference, ProofFile, Refusal};
use slop_algebra::AbstractField;
use sp1_primitives::io::SP1PublicValues;
use sp1_primitives::SP1Field;
use sp1_recursion_executor::RecursionPublicValues;
use sp1_verifier::compressed::SP1CompressedVerifier;
use sp1_verifier::SP1Proof;

/// How many places of the proof the sweeps change, and the seed of the places.
const SWEEP: usize = 400;
const SWEEP_SEED: u64 = 20261122;

fn proof(name: &str) -> Vec<u8> {
    let folder = std::env::var_os("INTGPT2_PROOFS")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../out/m5"));
    let path = folder.join(name);
    std::fs::read(&path)
        .unwrap_or_else(|e| panic!("{}: {e}: scripts/m5-exit-test.sh at commit cc8f146 makes it", path.display()))
}

fn request() -> Claim {
    let text = String::from_utf8(proof("synth-c-4x5.txt")).unwrap();
    parse_request(&text, MODE_CHECKED).unwrap()
}

fn refused(bytes: &[u8], claim: &Claim) -> Refusal {
    verify(bytes, &Program::recorded(), claim).unwrap_err()
}

fn count(reasons: &mut BTreeMap<&'static str, usize>, refusal: &Refusal) {
    *reasons.entry(refusal.word()).or_default() += 1;
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn the_real_proof_is_accepted_for_its_claim() {
    let claim = request();
    let found = verify(&proof("synth-c.proof"), &Program::recorded(), &claim).unwrap();
    assert_eq!(found.public_values.len(), claim.encode().len() + 32);
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn a_changed_claim_is_refused() {
    let bytes = proof("synth-c.proof");
    let honest = request();
    let mut tried = 0;
    let mut check = |claim: &Claim, want: Difference| {
        assert_eq!(refused(&bytes, claim), Refusal::Claim(want));
        tried += 1;
    };

    let mut claim = honest.clone();
    claim.mode = MODE_PLAIN;
    check(
        &claim,
        Difference::Mode {
            found: MODE_CHECKED,
            expected: MODE_PLAIN,
        },
    );
    for at in [0, 15, 31] {
        let mut claim = honest.clone();
        claim.commitment[at] ^= 1;
        check(&claim, Difference::Commitment);
    }
    let mut claim = honest.clone();
    claim.semantics = b"intgpt2-v2".to_vec();
    check(&claim, Difference::Semantics);
    for at in 0..honest.prompt.len() {
        let mut claim = honest.clone();
        claim.prompt[at] += 1;
        check(
            &claim,
            Difference::PromptToken {
                at,
                found: honest.prompt[at],
                expected: honest.prompt[at] + 1,
            },
        );
    }
    for at in 0..honest.reply.len() {
        let mut claim = honest.clone();
        claim.reply[at] += 1;
        check(
            &claim,
            Difference::ReplyToken {
                at,
                found: honest.reply[at],
                expected: honest.reply[at] + 1,
            },
        );
    }
    // One token fewer and one more.
    let mut claim = honest.clone();
    claim.prompt.pop();
    check(
        &claim,
        Difference::PromptLength {
            found: honest.prompt.len(),
            expected: honest.prompt.len() - 1,
        },
    );
    let mut claim = honest.clone();
    claim.reply.push(29);
    check(
        &claim,
        Difference::ReplyLength {
            found: honest.reply.len(),
            expected: honest.reply.len() + 1,
        },
    );
    println!("REFUSALS changed claims tried={tried} refused={tried}");
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn changed_public_values_are_refused() {
    let bytes = proof("synth-c.proof");
    let claim = request();
    let values = read(&bytes).unwrap().public_values.to_vec();
    // Every byte of the public values in the file changed in turn, one fewer, one more, none. The
    // proof itself is as it was.
    let mut changed: Vec<Vec<u8>> = (0..values.len())
        .map(|at| {
            let mut v = values.clone();
            v[at] ^= 1;
            v
        })
        .collect();
    changed.push(values[..values.len() - 1].to_vec());
    changed.push([&values[..], &[0]].concat());
    changed.push(Vec::new());
    let tried = changed.len();
    for v in changed {
        let mut file = read(&bytes).unwrap();
        file.public_values = SP1PublicValues::from(&v);
        assert_eq!(
            refused(&common::bytes(&file), &claim),
            Refusal::PublicValues
        );
    }
    println!("REFUSALS changed public values tried={tried} refused={tried}");
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn a_changed_proof_is_refused() {
    let bytes = proof("synth-c.proof");
    let claim = request();
    let mut rng = SplitMix64(SWEEP_SEED);
    let mut reasons = BTreeMap::new();
    // One bit at a place of a seeded sample; and the last 40 bytes, one by one, where the public
    // values, the version and the empty TEE field lie. None of them may be accepted.
    let places: Vec<usize> = (0..SWEEP)
        .map(|_| rng.below(bytes.len()))
        .chain(bytes.len() - 40..bytes.len())
        .collect();
    for at in &places {
        let mut changed = bytes.clone();
        changed[*at] ^= 1 << (rng.next() % 8);
        let refusal = refused(&changed, &claim);
        count(&mut reasons, &refusal);
    }
    println!(
        "REFUSALS changed proof: one bit tried={} refused={} seed={SWEEP_SEED} reasons={reasons:?}",
        places.len(),
        reasons.values().sum::<usize>()
    );
    // Most places of a proof file are in the proof, and there it is SP1's verifier that refuses.
    assert!(reasons["proof"] > SWEEP / 2, "{reasons:?}");
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn a_changed_statement_inside_the_proof_is_refused() {
    // The fields of the proof's own public values, one at a time, changed consistently: the
    // digest that binds them is made again, so that only the proof itself is against them.
    let bytes = proof("synth-c.proof");
    let claim = request();
    let verifier = SP1CompressedVerifier::new();
    let honest = match read(&bytes).unwrap().proof {
        SP1Proof::Compressed(proof) => proof.proof.public_values.clone(),
        _ => panic!("not a compressed proof"),
    };
    let mut reasons = BTreeMap::new();
    for at in 0..honest.len() {
        let mut file = read(&bytes).unwrap();
        let SP1Proof::Compressed(proof) = &mut file.proof else {
            panic!("not a compressed proof");
        };
        proof.proof.public_values[at] += SP1Field::one();
        let values: &mut RecursionPublicValues<SP1Field> =
            proof.proof.public_values.as_mut_slice().borrow_mut();
        values.digest = verifier.recursion_public_values_digest(values);
        let changed = common::bytes(&file);
        // The digest itself is made from the others: changing it alone changes nothing here.
        if changed == bytes {
            count(&mut reasons, &Refusal::File("as it was".to_string()));
            continue;
        }
        let refusal = refused(&changed, &claim);
        count(&mut reasons, &refusal);
    }
    println!(
        "REFUSALS changed statement tried={} reasons={reasons:?} (file: the places of the digest itself, where nothing changed)",
        honest.len()
    );
    assert_eq!(reasons["file"], 8, "{reasons:?}");
    assert_eq!(reasons["program"], 8, "{reasons:?}");
    assert_eq!(reasons["exit-code"], 1, "{reasons:?}");
    assert_eq!(reasons["public-values"], 32, "{reasons:?}");
    assert_eq!(reasons.values().sum::<usize>(), honest.len());
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn a_truncated_or_extended_proof_is_refused() {
    let bytes = proof("synth-c.proof");
    let claim = request();
    let mut rng = SplitMix64(SWEEP_SEED);
    let mut cuts = vec![0, 1, 8, bytes.len() / 2, bytes.len() - 2, bytes.len() - 1];
    cuts.extend((0..20).map(|_| rng.below(bytes.len())));
    for cut in &cuts {
        assert_eq!(
            refused(&bytes[..*cut], &claim).word(),
            "file",
            "cut at {cut}"
        );
    }
    let longer = [&bytes[..], &[0]].concat();
    assert_eq!(refused(&longer, &claim).word(), "file");
    println!(
        "REFUSALS truncated or extended proof tried={0} refused={0}",
        cuts.len() + 1
    );
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn another_encoding_of_the_proof_is_refused() {
    // Adding the modulus to the 32-bit word of a field element gives a word that reads as the
    // same element: without the check of the encoding this would be a second file for one proof.
    let bytes = proof("synth-c.proof");
    let claim = request();
    let mut rng = SplitMix64(SWEEP_SEED);
    let mut reasons = BTreeMap::new();
    let mut same_proof = 0;
    while reasons.values().sum::<usize>() < 100 {
        let at = rng.below(bytes.len() - 4);
        let word = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
        let Some(other) = word.checked_add(FIELD_MODULUS) else {
            continue;
        };
        let mut changed = bytes.clone();
        changed[at..at + 4].copy_from_slice(&other.to_le_bytes());
        // What bincode reads from it without the check of the encoding.
        if let Ok(file) = bincode::deserialize::<ProofFile>(&changed) {
            if common::bytes(&file) == bytes {
                same_proof += 1;
                assert_eq!(refused(&changed, &claim).word(), "file", "at {at}");
            }
        }
        let refusal = refused(&changed, &claim);
        count(&mut reasons, &refusal);
    }
    println!(
        "REFUSALS another encoding tried=100 refused={} of which {same_proof} read as the same proof, reasons={reasons:?}",
        reasons.values().sum::<usize>()
    );
    assert!(same_proof > 0);
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn a_proof_of_another_program_is_refused_for_that_and_for_nothing_else() {
    let bytes = proof("other-program.proof");
    let Refusal::Program { found } = refused(&bytes, &request()) else {
        panic!("{}", refused(&bytes, &request()));
    };
    // It is a valid proof of that program: with the other program's key it opens. That run
    // committed nothing, so it is about no claim.
    let other = Program {
        vkey: found,
        ..Program::recorded()
    };
    assert_eq!(open(&bytes, &other).unwrap().public_values, b"");
    assert_eq!(
        verify(&bytes, &other, &request()).unwrap_err().word(),
        "not-a-claim"
    );
    // And the proof of the recorded program does not open with the other key.
    assert_eq!(
        open(&proof("synth-c.proof"), &other).unwrap_err().word(),
        "program"
    );
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn a_run_that_stopped_is_refused_for_its_exit_code() {
    let bytes = proof("stopped.proof");
    assert_eq!(refused(&bytes, &request()), Refusal::ExitCode(1));
    // SP1's verifier refuses it too, by itself: the build of this crate does not have the feature
    // `experimental`, with which it would accept.
    let file = read(&bytes).unwrap();
    let SP1Proof::Compressed(proof) = &file.proof else {
        panic!("not a compressed proof");
    };
    let key = Program::recorded().vkey.map(SP1Field::from_canonical_u32);
    let e = SP1CompressedVerifier::new()
        .verify_compressed_with_public_values(proof, &[], &key)
        .unwrap_err()
        .to_string();
    assert!(e.contains("non-zero exit codes"), "{e}");
    // The run that stopped committed nothing: there is no claim it could be about.
    assert!(file.public_values.as_slice().is_empty());
}

#[test]
#[ignore = "needs the proofs made by scripts/m5-exit-test.sh at commit cc8f146"]
fn a_core_proof_and_a_mock_proof_are_refused() {
    assert_eq!(
        refused(&proof("synth-c-core.proof"), &request()),
        Refusal::Kind("core")
    );
    assert_eq!(
        refused(&proof("mock.proof"), &request()),
        Refusal::Shape { found: 0 }
    );
}
