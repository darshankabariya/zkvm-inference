//! Files that are no proofs, or forged ones, each refused for the reason it should be: a copy of
//! crates/verifier/tests/forged.rs, for the copy of `read` and `open` here. No prover is needed: the forged
//! proofs are SP1's dummy of a compressed proof with the recursion public values filled in (`tests/common`).
//! These are not SP1's mock proofs run through the code that verifies real ones and accepted there: every one
//! of them must be refused.
//!
//! The test with the real proof of milestone M27 is in `tests/real.rs`.

mod common;

use common::{bytes, claim, forged, public_values, with_values};
use tensor_model_verifier::program::{Program, FIELD_MODULUS};
use tensor_model_verifier::{gpt2_description, open, read, verify, ProofFile, Refusal};
use slop_algebra::AbstractField;
use sp1_primitives::SP1Field;
use sp1_verifier::{Groth16Bn254Proof, PlonkBn254Proof, SP1Proof};

fn good() -> (Program, Vec<u8>, ProofFile) {
    let program = Program::recorded();
    let values = public_values(&claim());
    let file = forged(&program, &values);
    (program, values, file)
}

#[test]
fn a_forged_proof_with_everything_in_order_is_refused_by_sp1s_verifier() {
    let (program, _, file) = good();
    let refusal = verify(&bytes(&file), &program, &claim(), &gpt2_description()).unwrap_err();
    assert_eq!(refusal.word(), "proof", "{refusal}");
    // Nothing before SP1's verifier noticed anything: the file reads, and the three values the
    // verifier reads off a proof are the expected ones.
    assert!(read(&bytes(&file)).is_ok());
}

#[test]
fn another_program_is_refused() {
    let (program, _, _) = good();
    for at in 0..8 {
        let (_, _, file) = good();
        let file = with_values(file, |v| v.sp1_vk_digest[at] += SP1Field::one());
        let refusal = open(&bytes(&file), &program).unwrap_err();
        let mut found = program.vkey;
        found[at] = (found[at] + 1) % FIELD_MODULUS;
        assert_eq!(refusal, Refusal::Program { found }, "word {at}");
    }
}

#[test]
fn another_exit_code_is_refused() {
    for code in [1u32, 3, 2, 255, FIELD_MODULUS - 1] {
        let (program, _, file) = good();
        let file = with_values(file, |v| v.exit_code = SP1Field::from_canonical_u32(code));
        let refusal = open(&bytes(&file), &program).unwrap_err();
        assert_eq!(refusal, Refusal::ExitCode(code));
        assert_eq!(refusal.word(), "exit-code");
    }
}

#[test]
fn public_values_that_the_proof_does_not_commit_to_are_refused() {
    let (program, values, _) = good();
    // Every byte of the public values changed in turn, one byte more, one fewer, none.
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
    for v in changed {
        let (_, _, mut file) = good();
        file.public_values = sp1_primitives::io::SP1PublicValues::from(&v);
        assert_eq!(
            open(&bytes(&file), &program).unwrap_err(),
            Refusal::PublicValues
        );
    }
    // And the other way round: the digest in the proof changed, every byte of it.
    for at in 0..32 {
        let (_, _, file) = good();
        let file = with_values(file, |v| {
            v.committed_value_digest[at / 4][at % 4] += SP1Field::one();
        });
        assert_eq!(
            open(&bytes(&file), &program).unwrap_err(),
            Refusal::PublicValues,
            "{at}"
        );
        // A digest that has the right bytes only when each element is cut to eight bits.
        let (_, _, file) = good();
        let file = with_values(file, |v| {
            v.committed_value_digest[at / 4][at % 4] += SP1Field::from_canonical_u32(256);
        });
        assert_eq!(
            open(&bytes(&file), &program).unwrap_err(),
            Refusal::PublicValues,
            "{at}"
        );
    }
}

#[test]
fn another_kind_of_proof_is_refused() {
    let (program, _, _) = good();
    let kinds = [
        (SP1Proof::Core(vec![]), "core"),
        (SP1Proof::Plonk(PlonkBn254Proof::default()), "PLONK"),
        (SP1Proof::Groth16(Groth16Bn254Proof::default()), "Groth16"),
    ];
    for (proof, name) in kinds {
        let (_, _, mut file) = good();
        file.proof = proof;
        assert_eq!(
            open(&bytes(&file), &program).unwrap_err(),
            Refusal::Kind(name)
        );
    }
}

#[test]
fn another_number_of_recursion_public_values_is_refused() {
    for len in [0, 1, 186, 188] {
        let (program, _, mut file) = good();
        let SP1Proof::Compressed(proof) = &mut file.proof else {
            panic!("not a compressed proof");
        };
        proof.proof.public_values.resize(len, SP1Field::zero());
        let refusal = open(&bytes(&file), &program).unwrap_err();
        assert_eq!(refusal, Refusal::Shape { found: len });
    }
}

#[test]
fn another_version_is_refused() {
    let (program, _, mut file) = good();
    file.sp1_version = "v6.0.0".to_string();
    let refusal = open(&bytes(&file), &program).unwrap_err();
    assert_eq!(refusal.word(), "version", "{refusal}");
}

#[test]
fn a_file_with_a_tee_signature_is_refused() {
    let (program, _, mut file) = good();
    file.tee_proof = Some(vec![1, 2, 3]);
    let refusal = open(&bytes(&file), &program).unwrap_err();
    assert_eq!(refusal.word(), "file", "{refusal}");
}

#[test]
fn a_truncated_or_extended_file_is_refused() {
    let (program, _, file) = good();
    let whole = bytes(&file);
    for cut in 0..whole.len() {
        let refusal = open(&whole[..cut], &program).unwrap_err();
        assert_eq!(refusal.word(), "file", "cut at {cut}: {refusal}");
    }
    for extra in [vec![0u8], vec![1], vec![0; 100]] {
        let longer = [&whole[..], &extra[..]].concat();
        let refusal = open(&longer, &program).unwrap_err();
        assert_eq!(refusal.word(), "file", "{refusal}");
    }
}

#[test]
fn bytes_that_are_no_proof_are_refused() {
    let program = Program::recorded();
    for junk in [
        vec![],
        vec![0u8; 1],
        vec![0xff; 64],
        vec![0; 4096],
        b"intgpt2".to_vec(),
    ] {
        let refusal = open(&junk, &program).unwrap_err();
        // A file of zeros can read as a proof of another kind, an empty core proof.
        assert!(
            ["file", "version", "kind"].contains(&refusal.word()),
            "{} bytes: {refusal}",
            junk.len()
        );
    }
}

#[test]
fn another_encoding_of_the_same_values_is_refused() {
    // A field element is below 2^31 and is written as a 32-bit word, so adding the modulus gives
    // another word that reads as the same element. Find the words of the file for which that is
    // so: the file must be refused for its encoding, not read as the same proof.
    let (program, _, file) = good();
    let whole = bytes(&file);
    let mut encodings = 0;
    for at in 0..whole.len() - 4 {
        let word = u32::from_le_bytes(whole[at..at + 4].try_into().unwrap());
        let Some(other) = word.checked_add(FIELD_MODULUS) else {
            continue;
        };
        let mut changed = whole.clone();
        changed[at..at + 4].copy_from_slice(&other.to_le_bytes());
        let refusal = open(&changed, &program).unwrap_err();
        if refusal == Refusal::File("the bytes are not the encoding of what they say".to_string()) {
            encodings += 1;
        }
    }
    // The 187 recursion public values are all field elements, most of them zero.
    assert!(encodings >= 187, "{encodings}");
}
