//! Milestone M40 (19 Dec 2026): the session's order, `CARD_SP1`, in the census by form (`tensor model-memory-form`,
//! `src/memory.rs`): on GPT-2 124M's description, its request of 16 + 16 tokens at a piece of 2^22 with the trees and
//! the witness the table's (the census of `research/runs/M38-census.md`, section 1), the line `form_order` gives the
//! engine's bytes in the tensor phase, the engine's peak in either order, and beside SP1's server: the peak at
//! `beside` (the pool keeps it), none at `after`; the order changes nothing else of the census; any other word is
//! refused. From the statement alone: no weights, no witness, no card.
//!
//! Milestone M43 (20 Dec 2026): the order `overlap` counts as `beside`; the line `form_session` gives what a session
//! holds between two requests (R's copy and side table, handed from one request's engine to the next) and the
//! session's peak, the larger of the request's and of its witness with R's copy held from the start: on this census
//! the copy kept moves no peak.

use std::process::Command;

const TENSOR: &str = env!("CARGO_BIN_EXE_tensor");

/// `tensor model-memory-form 32 16 22 all` on GPT-2 124M's description with `CARD_SP1` set to `order` (unset if
/// `None`): its exit code, standard output and standard error.
fn census(order: Option<&str>) -> (Option<i32>, String, String) {
    let desc = concat!(env!("CARGO_MANIFEST_DIR"), "/../../descriptions/gpt2-124m.txt");
    let mut cmd = Command::new(TENSOR);
    cmd.args(["model-memory-form", "32", "16", "22", "all"])
        .env("DESCRIPTION", desc)
        .env("CARD_TREES", "card")
        .env("CARD_WITNESS", "card")
        .env("LOG_E", "8")
        .env_remove("CARD_TREES_PIECE")
        .env_remove("CARD_SP1");
    if let Some(o) = order {
        cmd.env("CARD_SP1", o);
    }
    let out = cmd.output().expect("tensor runs");
    (out.status.code(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
}

/// The fields of the one line `RESULT head ` of `stdout`.
fn line(stdout: &str, head: &str) -> Vec<(String, String)> {
    let start = format!("RESULT {head} ");
    let found: Vec<&str> = stdout.lines().filter(|l| l.starts_with(&start)).collect();
    assert_eq!(found.len(), 1, "one line {head}: {stdout}");
    found[0].split_whitespace().filter_map(|w| w.split_once('=')).map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn field(fields: &[(String, String)], key: &str) -> String {
    fields.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone()).unwrap_or_else(|| panic!("no field {key}: {fields:?}"))
}

#[test]
fn the_census_counts_the_engine_beside_sp1s_server_by_the_order() {
    let mut seen = Vec::new();
    for order in [None, Some("beside"), Some("after"), Some("overlap")] {
        let (code, out, err) = census(order);
        assert_eq!(code, Some(0), "{order:?}: {err}");
        let peak = field(&line(&out, "form_peak"), "bytes");
        let session = line(&out, "form_session");
        assert_eq!(field(&session, "session_peak_bytes"), peak, "{order:?}: R's copy kept between requests moves no peak here");
        assert_eq!(field(&session, "peak_moves"), "no", "{order:?}");
        let between: u64 = field(&session, "between_requests_bytes").parse().expect("bytes");
        let r_copy: u64 = field(&line(&out, "form_census"), "r_copy_bytes").parse().expect("bytes");
        assert!(between > r_copy, "{order:?}: between two requests the session holds R's copy and side table");
        let o = line(&out, "form_order");
        assert_eq!(field(&o, "sp1"), order.unwrap_or("beside"));
        assert_eq!(field(&o, "engine_tensor_phase_bytes"), peak, "{order:?}: the tensor phase holds the engine's peak");
        let beside = if order == Some("after") { "0".to_string() } else { peak.clone() };
        assert_eq!(field(&o, "engine_beside_sp1_bytes"), beside, "{order:?}");
        // Every other line of the census is the same in each order.
        seen.push(out.lines().filter(|l| !l.starts_with("RESULT form_order ")).map(str::to_string).collect::<Vec<_>>());
    }
    assert!(seen.windows(2).all(|w| w[0] == w[1]), "the order changed the census");
}

#[test]
fn the_census_refuses_an_order_it_does_not_know() {
    let (code, out, err) = census(Some("first"));
    assert_eq!((code, err.trim()), (Some(1), "tensor: CARD_SP1=first: beside, after or overlap"));
    assert!(out.is_empty(), "a refused census printed {out}");
}
