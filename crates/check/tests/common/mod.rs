//! Shared by the integration tests: reading the tracked vectors and fixtures under `tests/`.
#![allow(dead_code)]

use std::collections::HashMap;
use std::path::PathBuf;

use intgpt2_check::{hints_to_bytes, ValuesDigest};
use sha2::{Digest, Sha256};

pub const SYNTH: [&str; 3] = ["synth-a", "synth-b", "synth-c"];
/// As in convert/intgpt2/synth.py: a request is the first four tokens of a sequence (or all of it,
/// if it is shorter) and the recorded greedy reply.
pub const GREEDY_PROMPT: usize = 4;

pub fn read_bytes(rel: &str) -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel);
    std::fs::read(&path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The lines of a text file as lists of words, comments and empty lines left out.
pub fn lines(rel: &str) -> Vec<Vec<String>> {
    let text = String::from_utf8(read_bytes(rel)).unwrap();
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split(' ').map(str::to_string).collect())
        .collect()
}

pub fn ints<T: std::str::FromStr>(words: &[String]) -> Vec<T>
where
    T::Err: std::fmt::Debug,
{
    words.iter().map(|w| w.parse().unwrap()).collect()
}

/// Pairs of field elements written as `a0 b0 a1 b1 ...`.
pub fn pairs(words: &[String]) -> Vec<[u64; 2]> {
    let flat: Vec<u64> = ints(words);
    flat.chunks_exact(2).map(|c| [c[0], c[1]]).collect()
}

pub fn unhex(text: &str) -> Vec<u8> {
    assert!(text.len() % 2 == 0, "{text}");
    (0..text.len() / 2)
        .map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).unwrap())
        .collect()
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn digest32(text: &str) -> [u8; 32] {
    unhex(text).try_into().unwrap()
}

pub fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// One request on a synthetic model.
pub struct Request {
    pub ident: String,
    pub prompt: Vec<u32>,
    pub reply: Vec<u32>,
}

/// The weights file of a synthetic model and the requests of its sequences.
pub fn fixture(name: &str) -> (Vec<u8>, Vec<Request>) {
    let data = read_bytes(&format!("tests/fixtures/{name}.bin"));
    let sequences = lines(&format!("tests/fixtures/{name}.tokens.txt"));
    let mut requests = Vec::new();
    for w in lines(&format!("tests/fixtures/{name}.greedy.txt")) {
        if w[0] != "greedy" {
            continue;
        }
        let seq = sequences.iter().find(|s| s[0] == w[1]).unwrap();
        let ids: Vec<u32> = ints(&seq[1..]);
        requests.push(Request {
            ident: w[1].clone(),
            prompt: ids[..ids.len().min(GREEDY_PROMPT)].to_vec(),
            reply: ints(&w[2..]),
        });
    }
    assert_eq!(requests.len(), sequences.len(), "{name}");
    (data, requests)
}

/// The digest of the hints (SPEC-0002, section 6) where `tests/vectors/digests.txt` records one for
/// the values, and a stand-in for any other values: their SHA-256. This workspace cannot compute the
/// real digest, SP1's Poseidon2: `crates/sp1` does, writes the file and holds it to the guest's
/// precompile. The stand-in gives other challenges than the guest would derive; the tests that meet
/// it change hints, and a changed hint must fail its check whatever the challenges are.
pub struct Recorded(HashMap<[u8; 32], [u8; 32]>);

impl Recorded {
    pub fn load() -> Self {
        let mut table = HashMap::new();
        for w in lines("tests/vectors/digests.txt") {
            assert_eq!(
                (w[2].as_str(), w[4].as_str(), w[6].as_str()),
                ("values", "sha256", "poseidon2")
            );
            table.insert(digest32(&w[5]), digest32(&w[7]));
        }
        Recorded(table)
    }

    /// The recorded digest of these values, if there is one.
    pub fn get(&self, values: &[i32]) -> Option<[u8; 32]> {
        self.0.get(&sha256(&hints_to_bytes(values))).copied()
    }
}

impl ValuesDigest for Recorded {
    fn digest(&self, values: &[i32]) -> [u8; 32] {
        let key = sha256(&hints_to_bytes(values));
        self.0.get(&key).copied().unwrap_or(key)
    }
}
