//! The pass over a weight matrix in its two orders (milestone M12), on the six synthetic models of
//! `tests/fixtures/`: block after block of rows, as the check reads a matrix since M12
//! (`intgpt2_check::field::pass`), and column after column, as it did until then
//! (`pass_by_columns`). Every value `v[j]` that the check computes from a weight matrix must be
//! the same in both, for the challenge vector that the check derives for that matrix.
//!
//! The synthetic models are small: their largest matrix has fewer rows than one block, so on
//! them the two orders differ only in the two rows of a step. The blocks are tried on matrices
//! of more rows in `crates/check/src/field.rs`, and on the matrices of the real models by
//! `intgpt2-sp1 check`, which prints the same line (`scripts/m12-exit-test.sh`, at commit `cc8f146`
//! (removed from `main` on 14 Dec 2026)).

use std::path::PathBuf;

use intgpt2_claim::{Claim, MODE_CHECKED};
use intgpt2_host::{commitment, parse_token_file, pass_orders, pass_orders_line, AnyModel};
use intgpt2_model::Direct;

const MODELS: [&str; 6] = [
    "synth-a",
    "synth-b",
    "synth-c",
    "gemma3-synth-a",
    "gemma3-synth-b",
    "gemma3-synth-c",
];

fn path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn text(rel: &str) -> String {
    std::fs::read_to_string(path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

#[test]
fn both_orders_give_the_same_values_on_every_matrix_of_the_synthetic_models() {
    for name in MODELS {
        let data = std::fs::read(path(&format!("tests/fixtures/{name}.bin"))).unwrap();
        let model = AnyModel::new(&data).unwrap();
        let (layers, columns) = {
            let s = model.shape();
            // Four matrices per block and the head; the columns of a matrix are the inputs of
            // its product, which the shape does not state, so they are only counted below.
            (s.n_layer, s.vocab)
        };
        assert!(columns > 0);
        let sequences =
            parse_token_file(&text(&format!("tests/fixtures/{name}.tokens.txt"))).unwrap();
        let greedy = text(&format!("tests/fixtures/{name}.greedy.txt"));
        let words: Vec<&str> = greedy
            .lines()
            .find(|l| l.starts_with("greedy "))
            .unwrap()
            .split(' ')
            .collect();
        let (_, ids) = sequences.iter().find(|(id, _)| id == words[1]).unwrap();
        let claim = Claim {
            mode: MODE_CHECKED,
            commitment: commitment(&data),
            semantics: model.semantics_id().as_bytes().to_vec(),
            prompt: ids[..ids.len().min(4)].to_vec(),
            reply: words[2..].iter().map(|w| w.parse().unwrap()).collect(),
        };
        let mut lines = Vec::new();
        for seed in [[0u8; 32], [0xff; 32], commitment(&data)] {
            let found = pass_orders(&data, &claim, seed, &mut Direct).unwrap();
            assert_eq!(found.matrices, 4 * layers + 1, "{name}");
            assert!(found.values > 0, "{name}");
            assert_eq!(found.differing, 0, "{name}: {}", pass_orders_line(&found));
            lines.push(pass_orders_line(&found));
        }
        // Other challenges, other values: the comparison is not of two constants.
        assert_ne!(lines[0], lines[1], "{name}");
        assert_ne!(lines[1], lines[2], "{name}");
    }
}
