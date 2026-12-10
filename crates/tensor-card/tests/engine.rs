//! Milestone M20: a whole request's proof made with the passes of the card's table is the CPU prover's, word for
//! word, on the synthetic models of `tests/fixtures/` at the pieces of crates/tensor/model-prove's tests (the
//! smallest, where domains are cut across arguments, and the one that holds the tables' sides), with the batching
//! streamed for one round (the default) and for most of its rounds (a small `hold`), with the host's table always
//! and the card's too under the feature `cuda`; and on GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22
//! where `out/gpt2-int.bin` exists, with the host's table, or under the feature `cuda` with the card's alone. The
//! permutation is the stand-in (`TestPerm`): the passes are generic over it. No security claim.
use intgpt2_model::{greedy, Direct, Model};
use tensor_card::engine::CardEngine;
use tensor_card::Table;
use tensor_model::circuit::PIECE_MAX;
use tensor_model_prove::engine::Cpu;
use tensor_model_prove::prover::{commit_r, prove_with, Params, Proof};
use tensor_model_prove::witness::{prepare, Prepared, RData};
use tensor_verify::sponge::stand_in::TestPerm;

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", root());
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn tokens(n: usize, vocab: usize) -> Vec<u32> {
    (0..n).map(|k| ((7 * k + 3) % vocab) as u32).collect()
}

fn smallest_piece(p: &Prepared) -> u32 {
    let circ = &p.tm.circuit;
    let shapes = circ.shapes();
    (0..=PIECE_MAX).find(|&k| circ.args(&shapes, k).is_some()).expect("a piece holds the model")
}

fn sides_piece(p: &Prepared) -> u32 {
    let sides = p.tm.circuit.sides_size();
    (0..=PIECE_MAX).find(|&k| 1u64 << k >= sides).expect("a piece holds the sides")
}

/// The first word where two proofs differ, with the last mark before it.
fn first_difference(a: &Proof, b: &Proof) -> Option<(usize, String)> {
    let at = a.words.iter().zip(&b.words).position(|(x, y)| x != y).or_else(|| (a.words.len() != b.words.len()).then(|| a.words.len().min(b.words.len())))?;
    let mark = a.marks.iter().filter(|m| m.1 <= at).last().map_or("(start)".to_string(), |m| m.0.clone());
    Some((at, mark))
}

fn tables() -> Vec<(&'static str, &'static Table)> {
    #[allow(unused_mut)]
    let mut t = vec![("host", tensor_card::host())];
    #[cfg(feature = "cuda")]
    t.push(("card", tensor_card::card()));
    t
}

/// The CPU's proof of the request and each table's, compared word for word.
fn same(bytes: &[u8], prompt: &[u32], r_len: usize, pieces: &[Option<u32>], holds: &[Option<u32>],
        tables: &[(&'static str, &'static Table)]) -> usize {
    let im = Model::new(bytes).expect("a valid model");
    let rd = RData::new(bytes, &im).expect("R");
    let reply = greedy(&im, prompt, r_len, &mut Direct).expect("the greedy reply");
    let prepared = prepare(&im, &rd, prompt, &reply).expect("the witness holds");
    let rcom = commit_r::<TestPerm>(&rd);
    let root = rcom.root();
    let mut compared = 0;
    for piece in pieces {
        let piece = piece.unwrap_or_else(|| smallest_piece(&prepared));
        for hold in holds {
            let mut params = Params::new(piece);
            if let Some(h) = hold {
                params.hold = *h;
            }
            let cpu = prove_with::<TestPerm, Cpu>(&prepared, &rd, &rcom, &root, &params, &mut Cpu);
            for &(name, t) in tables {
                let mut eng = CardEngine::new(t);
                let got = prove_with::<TestPerm, CardEngine>(&prepared, &rd, &rcom, &root, &params, &mut eng);
                if let Some((at, mark)) = first_difference(&cpu, &got) {
                    panic!("the {name}'s table: the proof at a piece of 2^{piece}, hold {hold:?}, differs from the CPU's at word {at}, after mark {mark}");
                }
                assert_eq!(cpu.marks, got.marks, "the marks");
                assert_eq!(cpu.c, got.c, "the request's root");
                compared += 1;
            }
        }
    }
    compared
}

#[test]
fn the_tables_passes_give_the_cpus_proof_on_the_synthetic_models() {
    let mut n = 0;
    for (file, p, r) in [("synth-a.bin", 4, 4), ("synth-b.bin", 8, 8), ("synth-b.bin", 1, 1)] {
        let bytes = fixture(file);
        let vocab = Model::new(&bytes).expect("a valid fixture").w.cfg.vocab;
        let pieces = {
            let im = Model::new(&bytes).expect("a valid fixture");
            let rd = RData::new(&bytes, &im).expect("R");
            let prompt = tokens(p, vocab);
            let reply = greedy(&im, &prompt, r, &mut Direct).expect("the greedy reply");
            let prepared = prepare(&im, &rd, &prompt, &reply).expect("the witness holds");
            [None, Some(sides_piece(&prepared))]
        };
        n += same(&bytes, &tokens(p, vocab), r, &pieces, &[None, Some(2)], &tables());
    }
    assert_eq!(n, 12 * tables().len(), "every request, piece, hold and table compared");
}

/// GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22, the size of M19's tamper cases: where the integer
/// weights file exists (`scripts/m1-setup.sh`), as `tests/requests/gpt2-16x16.txt` gives it.
#[test]
fn the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16() {
    let path = format!("{}/out/gpt2-int.bin", root());
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: no {path}");
        return;
    };
    let req = std::fs::read_to_string(format!("{}/tests/requests/gpt2-16x16.txt", root())).expect("the request file");
    let (prompt, reply) = request(&req);
    let im = Model::new(&bytes).expect("GPT-2's integer weights");
    let want = greedy(&im, &prompt, reply.len(), &mut Direct).expect("the greedy reply");
    assert_eq!(want, reply, "the request file's reply is the model's");
    // On a card the card's table alone: the host's is held to the CPU prover on the laptop
    // (scripts/m20-local.sh), and a proof of GPT-2 made with it takes the card's machine minutes of its CPUs.
    let ts: Vec<(&'static str, &'static Table)> =
        tables().into_iter().filter(|&(name, _)| !cfg!(feature = "cuda") || name == "card").collect();
    let n = same(&bytes, &prompt, reply.len(), &[Some(22)], &[None], &ts);
    assert_eq!(n, ts.len());
}

/// The prompt and the reply of a request file: its lines `prompt` and `reply`, token ids separated by spaces (as
/// crates/tensor-host's `request` reads them).
fn request(text: &str) -> (Vec<u32>, Vec<u32>) {
    let ids = |key: &str| -> Vec<u32> {
        let line = text.lines().find(|l| l.split_whitespace().next() == Some(key)).unwrap_or_else(|| panic!("a line {key}"));
        line.split_whitespace().skip(1).map(|s| s.parse().expect("a token id")).collect()
    };
    (ids("prompt"), ids("reply"))
}
