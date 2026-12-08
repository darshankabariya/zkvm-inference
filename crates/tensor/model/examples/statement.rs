//! The native time of building GPT-2 124M's statement for the request of milestone M18 (16 + 16 tokens, 2^8 rows of
//! exceptions), and of its parts: a measurement aid for the record of M18, which quotes it beside the guest's prover
//! gas of the stage "claim" (research/runs/M18-model.md). Not a test.
//!
//! Run: (cd crates/tensor && cargo run --release -p tensor-model --example statement)
use std::time::Instant;

use tensor_model::gpt2::{model, Dims, Sizes};

fn main() {
    let s = Sizes::GPT2;
    let d = Dims { log_t: 5, log_r: 4, log_e: 8 };
    for run in 1..=3 {
        let t = Instant::now();
        let m = model(s, d);
        let built = t.elapsed();
        let t = Instant::now();
        m.circuit.check();
        let checked = t.elapsed();
        let t = Instant::now();
        let shapes = m.circuit.shapes();
        let shaped = t.elapsed();
        println!(
            "run {run}: the statement built in {built:?}, of which its check {checked:?} once more alone; the shapes of its {} domains {shaped:?}; {} columns of the request, {} of R, {} segments",
            shapes.len(),
            m.circuit.ccols.len(),
            m.circuit.wcols.len(),
            m.circuit.segs.len()
        );
    }
}
