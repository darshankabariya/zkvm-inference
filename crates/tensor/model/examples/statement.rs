//! The native time of building GPT-2 124M's statement for the request of milestone M18 (16 + 16 tokens, 2^8 rows of
//! exceptions), and of its parts; then the domains with the most leaves at 512 + 512 tokens, the request of M19. A
//! measurement aid for the record of M18 (research/runs/M18-model.md), which quotes it beside the guest's prover gas
//! of the stage "claim". Not a test.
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
    // 512 + 512 tokens, one row of exceptions, as `tensor model-sizes` lays it out: a lookup's leaves are its
    // domain's 2^n indices, inside its boxes or not.
    let m = model(s, Dims { log_t: 10, log_r: 9, log_e: 0 });
    let shapes = m.circuit.shapes();
    let mut by: Vec<(u64, usize)> = (0..m.circuit.domains.len()).map(|k| (m.circuit.leaves_of(&shapes, k), k)).collect();
    by.sort_by(|a, b| b.cmp(a));
    println!("512 + 512 tokens: {} leaves in all; the five domains with the most:", by.iter().map(|x| x.0).sum::<u64>());
    for &(leaves, k) in by.iter().take(5) {
        let dom = &m.circuit.domains[k];
        println!("  domain {k}, {}: 2^{} indices, {} lookups, {leaves} leaves", dom.name, dom.n, shapes[k].tables.len());
    }
}
