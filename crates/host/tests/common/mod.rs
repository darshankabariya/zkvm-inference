//! Shared by the integration tests of `crates/host`: the digest of the hints.
#![allow(dead_code)]

use std::collections::HashMap;
use std::path::PathBuf;

use intgpt2_check::ValuesDigest;
use intgpt2_host::sha256_i32;

/// The digest of the hints (SPEC-0002, section 6) where `tests/vectors/digests.txt` records one for
/// the values, and a stand-in for any other values: their SHA-256. This workspace cannot compute the
/// real digest, SP1's Poseidon2: `crates/sp1` does, writes the file and holds it to the guest's
/// precompile (`crates/sp1/tests/digest.rs`). The stand-in gives other challenges than the guest
/// would derive; the tests that meet it change hints, and a changed hint must fail its check whatever
/// the challenges are. The same cases run with the real digest in `crates/sp1/tests/tamper.rs`.
pub struct Recorded(HashMap<[u8; 32], [u8; 32]>);

fn unhex32(text: &str) -> [u8; 32] {
    let bytes: Vec<u8> = (0..text.len() / 2)
        .map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
        .collect();
    bytes.try_into().unwrap()
}

impl Recorded {
    pub fn load() -> Self {
        let path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/vectors/digests.txt");
        let text = std::fs::read_to_string(&path).unwrap();
        let mut table = HashMap::new();
        for line in text.lines().filter(|l| l.starts_with("digest ")) {
            let w: Vec<&str> = line.split(' ').collect();
            assert_eq!(
                (w[2], w[4], w[6]),
                ("values", "sha256", "poseidon2"),
                "{line}"
            );
            table.insert(unhex32(w[5]), unhex32(w[7]));
        }
        Recorded(table)
    }

    /// The recorded digest of these values, if there is one.
    pub fn get(&self, values: &[i32]) -> Option<[u8; 32]> {
        self.0.get(&sha256_i32(values)).copied()
    }
}

impl ValuesDigest for Recorded {
    fn digest(&self, values: &[i32]) -> [u8; 32] {
        let key = sha256_i32(values);
        self.0.get(&key).copied().unwrap_or(key)
    }
}

/// One [`Recorded`] for the whole test binary.
pub fn recorded() -> &'static Recorded {
    static TABLE: std::sync::OnceLock<Recorded> = std::sync::OnceLock::new();
    TABLE.get_or_init(Recorded::load)
}
