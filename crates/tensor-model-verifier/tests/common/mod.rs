//! Shared by the tests of the verifier: a copy of crates/verifier/tests/common/mod.rs, with build B's claim and
//! public values.
#![allow(dead_code)]

use std::borrow::BorrowMut;

use sha2::{Digest, Sha256};
use slop_algebra::AbstractField;
use sp1_hypercube::septic_digest::SepticDigest;
use sp1_hypercube::{
    create_dummy_recursion_proof, MachineVerifyingKey, SP1VerifyingKey, UntrustedConfig,
    PROOF_MAX_NUM_PVS,
};
use sp1_primitives::io::SP1PublicValues;
use sp1_primitives::SP1Field;
use sp1_recursion_executor::RecursionPublicValues;
use sp1_verifier::SP1Proof;
use tensor_model_verifier::program::Program;
use tensor_model_verifier::request::Request;
use tensor_model_verifier::{Claim, ProofFile, SIZES};

/// A request that no model was asked about.
pub fn request() -> Request {
    Request {
        commitment: [9; 32],
        semantics: b"intgpt2-v1".to_vec(),
        prompt: vec![464, 26450, 1364, 262],
        reply: vec![7022, 379, 17577, 11],
    }
}

/// `R` of no model.
pub const R: [u8; 32] = [0x96; 32];
/// `C` of no request.
pub const C: [u8; 32] = [0x73; 32];

/// The claim the caller expects for [`request`] and [`R`].
pub fn claim() -> Claim {
    Claim::expected(R, &request())
}

/// The nine sizes as the guest commits them.
pub fn sizes() -> Vec<u8> {
    SIZES.iter().flat_map(|(_, v)| v.to_le_bytes()).collect()
}

/// The public values of a run of build B's guest on a claim: the claim, `C`, GPT-2 124M's sizes.
pub fn public_values(claim: &Claim) -> Vec<u8> {
    let mut bytes = claim.encode();
    bytes.extend_from_slice(&C);
    bytes.extend_from_slice(&sizes());
    bytes
}

/// A forged proof: SP1's dummy of a compressed proof, with zeros where a proof would be, whose
/// recursion public values say what the proof of a run of `program` with exit code 0 and these
/// public values would say. Everything the verifier can read off it without verifying is as it
/// should be.
pub fn forged(program: &Program, public_values: &[u8]) -> ProofFile {
    let zero = SP1Field::zero();
    let vk = SP1VerifyingKey {
        vk: MachineVerifyingKey {
            pc_start: [zero; 3],
            initial_global_cumulative_sum: SepticDigest::zero(),
            preprocessed_commit: [zero; 8],
            untrusted_config: UntrustedConfig::zero(),
        },
    };
    let mut proof = create_dummy_recursion_proof(&vk);
    proof.proof.public_values = vec![zero; PROOF_MAX_NUM_PVS];
    let digest = Sha256::digest(public_values);
    let values: &mut RecursionPublicValues<SP1Field> =
        proof.proof.public_values.as_mut_slice().borrow_mut();
    values.sp1_vk_digest = program.vkey.map(SP1Field::from_canonical_u32);
    values.is_complete = SP1Field::one();
    for (i, byte) in digest.iter().enumerate() {
        values.committed_value_digest[i / 4][i % 4] = SP1Field::from_canonical_u8(*byte);
    }
    ProofFile {
        proof: SP1Proof::Compressed(Box::new(proof)),
        public_values: SP1PublicValues::from(public_values),
        sp1_version: program.circuit.clone(),
        tee_proof: None,
    }
}

/// Changes the recursion public values of a compressed proof.
pub fn with_values(
    mut file: ProofFile,
    change: impl FnOnce(&mut RecursionPublicValues<SP1Field>),
) -> ProofFile {
    let SP1Proof::Compressed(proof) = &mut file.proof else {
        panic!("not a compressed proof");
    };
    change(proof.proof.public_values.as_mut_slice().borrow_mut());
    file
}

/// The bytes of a proof file.
pub fn bytes(file: &ProofFile) -> Vec<u8> {
    bincode::serialize(file).unwrap()
}

/// SplitMix64, for seeded samples that are the same in every run.
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}
