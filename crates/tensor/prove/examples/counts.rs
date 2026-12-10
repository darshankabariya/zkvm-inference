//! The prover's own counts for one proof (exit test of milestone M15, step 4): every multiplication and
//! addition in Goldilocks and in its extension, every byte given to SHA-256, every call of Poseidon2 and
//! every butterfly of the encoding, by phase of the protocol, and the sizes they are counted over.
//!
//! It runs on a slice file that `tensor data` (crates/tensor-host) wrote, with the stand-in permutation of
//! `tensor-verify`: the counts do not depend on the permutation's values, since the transcript draws its
//! challenges and its indices without rejection, so it is called as often as SP1's would be. The proof
//! made here is verified with the same permutation. Counting slows the prover down; its time is measured
//! by `tensor prove`, without this feature.
//!
//! Output: one line `RESULT counts T=.. phase="..." base_mul=.. ...` a phase of the prover, one for the
//! native verification after it (not the prover's work), then `RESULT sizes ...`.
use tensor_prove::prover::{phase, prove, Params, PHASES, WeightsCommitment};
use tensor_prove::slice;
use tensor_prove::witness::Witness;
use tensor_verify::count::{totals, KINDS};
use tensor_verify::layout::{instances, request_layout, weights_layout, Inst, D, F};
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::verifier::{verify, Stage};

/// The phase the native verification is counted under, after the prover's nine.
const VERIFICATION: usize = 9;

const KIND_NAMES: [&str; KINDS] =
    ["base_mul", "base_add", "ext_mul", "ext_base_mul", "ext_add", "sha_bytes", "sha_blocks", "poseidon2", "butterfly"];

fn main() {
    let path = std::env::args().nth(1).expect("usage: counts SLICE_FILE");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = slice::read(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
    phase(2);
    let wc = WeightsCommitment::new::<TestPerm>(&s.weights);
    phase(0);
    let mut wit = Witness::new(&s.input, &s.weights);
    wit.derive();
    assert!(wit.missing.is_empty(), "the witness does not hold: {:?}", &wit.missing[..wit.missing.len().min(4)]);
    assert!(wit.u == s.u, "the prover's u is not the slice file's");
    let proof = prove::<TestPerm>(&wc.root(), &wc, &s.weights, &wit, &wit, &Params::default());
    // The verifier's own work, natively, under a phase of its own: not the prover's.
    phase(VERIFICATION);
    let (words, tail) = tensor_verify::reader::words_of(&proof.bytes());
    assert!(verify::<TestPerm>(&wc.root(), &words, tail, Stage::Full).is_some());
    phase(0);
    let t = 1usize << s.input.log_t;
    let all = totals();
    let names = PHASES.iter().copied().chain(["verification, natively"]);
    for (p, name) in names.enumerate() {
        let row: Vec<String> = KIND_NAMES.iter().zip(all[p].iter()).map(|(k, v)| format!("{k}={v}")).collect();
        println!("RESULT counts T={t} phase=\"{name}\" {}", row.join(" "));
    }
    let lay = request_layout(s.input.log_t, proof.log_e);
    let wl = weights_layout();
    // Lookups: the leaves of the instances that look up; table rows: the leaves of the four tables.
    let is_table = |i: &Inst| matches!(i, Inst::ExcTable | Inst::RangeTable | Inst::GeluTable | Inst::ShiftTable);
    let leaves = |table: bool| -> u64 {
        instances().iter().filter(|i| is_table(i) == table).map(|i| 1u64 << i.size_log(s.input.log_t, proof.log_e)).sum()
    };
    let (lookups, table_rows) = (leaves(false), leaves(true));
    println!(
        "RESULT sizes T={t} results={} macs={} request_used={} request_n={} request_h={} request_cols={} weights_used={} weights_n={} weights_h={} log_e={} lookups={} table_rows={} proof_bytes={}",
        t * F,
        t * F * D,
        lay.used,
        lay.n,
        lay.h,
        lay.cols,
        wl.used,
        wl.n,
        wl.h,
        proof.log_e,
        lookups,
        table_rows,
        proof.bytes().len()
    );
}
