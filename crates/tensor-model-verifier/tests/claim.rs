//! What this verifier expects against the guest's own code (`crates/tensor/model`, a dependency of the tests
//! only): the claim's encoding is the one of `crates/tensor/model/src/claim.rs`, byte for byte, and its reader
//! reads it back; the nine sizes are `tensor_model::gpt2::Sizes::GPT2`, in the order the guest commits them; and
//! the string of `id` that `SPEC-0001`, section 10, writes out is the one the guest writes for those sizes.

use tensor_model::claim::{Claim as GuestClaim, Request as GuestRequest};
use tensor_model::gpt2::{Sizes, SEMANTICS as GUEST_SEMANTICS};
use tensor_model_verifier::{Claim, MAX_REQUESTS, MAX_SEMANTICS_BYTES, MODE_B, SEMANTICS, SIZES, VERSION};

fn ours(guest: &GuestClaim) -> Claim {
    Claim {
        version: VERSION,
        mode: guest.mode,
        r: guest.r,
        semantics: guest.semantics.clone(),
        requests: guest
            .requests
            .iter()
            .map(|q| (q.prompt.clone(), q.reply.clone()))
            .collect(),
    }
}

#[test]
fn the_constants_are_the_guests() {
    assert_eq!(VERSION, tensor_model::claim::VERSION);
    assert_eq!(MODE_B, tensor_model::claim::MODE_B);
    assert_eq!(MAX_SEMANTICS_BYTES, tensor_model::claim::MAX_SEMANTICS_BYTES);
    assert_eq!(MAX_REQUESTS, tensor_model::claim::MAX_REQUESTS);
    assert_eq!(SEMANTICS.as_bytes(), GUEST_SEMANTICS);
}

#[test]
fn the_sizes_are_gpt2s_in_the_guests_order() {
    let s = Sizes::GPT2;
    let guest = [
        s.n_layer as u64,
        s.d as u64,
        s.heads as u64,
        s.dh_log as u64,
        s.f as u64,
        s.vocab as u64,
        s.n_ctx as u64,
        s.n_exp as u64,
        s.gelu_log as u64,
    ];
    let here: Vec<u64> = SIZES.iter().map(|(_, v)| *v).collect();
    assert_eq!(here, guest);
}

#[test]
fn the_encoding_is_the_guests_and_reads_back() {
    let mut claims = vec![
        GuestClaim::one([7; 32], b"intgpt2-v1", &[1, 2, 3], &[4]),
        GuestClaim::one(
            std::array::from_fn(|i| i as u8),
            b"intgpt2-v1",
            &(0..512).collect::<Vec<u32>>(),
            &(0..512).rev().collect::<Vec<u32>>(),
        ),
        GuestClaim::one([0xff; 32], b"another", &[50256], &[0, 50256]),
    ];
    let mut two = claims[0].clone();
    two.requests.push(GuestRequest {
        prompt: vec![9, 8],
        reply: vec![7],
    });
    claims.push(two);
    for guest in claims {
        let bytes = guest.encode();
        assert_eq!(ours(&guest).encode(), bytes);
        assert_eq!(GuestClaim::decode(&ours(&guest).encode()), Ok(guest.clone()));
        assert_eq!(Claim::read(&bytes), Ok((ours(&guest), bytes.len())));
        // What follows the claim is not read as part of it.
        let longer = [&bytes[..], &[1, 2, 3]].concat();
        assert_eq!(Claim::read(&longer), Ok((ours(&guest), bytes.len())));
    }
}

#[test]
fn the_identifier_written_in_spec_0001_is_the_guests_for_gpt2() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../specs/SPEC-0001-claim.md");
    let spec = std::fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = spec
        .lines()
        .filter(|l| l.starts_with("zkvm-inference build-b "))
        .collect();
    assert_eq!(lines.len(), 1, "one line of the identifier in the specification");
    assert_eq!(lines[0].as_bytes(), Sizes::GPT2.id().as_slice());
}
