//! Shared by the integration tests: reading the tracked vectors and fixtures under `tests/`.
#![allow(dead_code)]

use std::path::PathBuf;

pub fn repo_file(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

pub fn read_bytes(rel: &str) -> Vec<u8> {
    std::fs::read(repo_file(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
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

/// A token file: (identifier, token ids) per line.
pub fn token_file(rel: &str) -> Vec<(String, Vec<u32>)> {
    lines(rel)
        .into_iter()
        .map(|w| (w[0].clone(), ints(&w[1..])))
        .collect()
}

pub const SYNTH: [&str; 3] = ["synth-a", "synth-b", "synth-c"];
