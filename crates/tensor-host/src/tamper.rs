//! The tamper cases of milestone M15 (docs/07-stage4-build-b.md, section 8, table "Tamper cases"). Each
//! makes one change the table names and leaves everything else as an honest prover would make it: a
//! changed committed value is followed by the lookups, counts and relations that an honest prover
//! derives from what is committed (`Witness::derive`), so that the change is the only thing wrong. Each
//! case says which check must refuse it and with which message, word for word.
//!
//! A refused case shows that this change was refused, and nothing about changes that were not tried.
use tensor_prove::prover::{prove, Params, Proof, WeightsCommitment};
use tensor_prove::synthetic::bump;
use tensor_prove::witness::{gelu as gelu_of, rshr, split_z, Input, Weights, Witness};
use tensor_verify::field::{Gl, G};
use tensor_verify::layout::{p, u, GELU_IN_MAX, HALF_GELU, TABLE_NAMES};
use tensor_verify::reader::{AFTER, ENDS_EARLY};
use tensor_verify::sponge::{Digest, Q};
use tensor_verify::tables::shift_row;
use tensor_verify::verifier::{GKR_LAYER_MSG, GKR_ROUND_MSG, QUERIES_MSG, REQUEST_MSGS, WEIGHTS_MSGS, ZERO_ROUND_MSG};

use crate::Native;

/// One case: what changed, what must refuse it, and the inputs the guest gets.
pub struct Case {
    pub row: &'static str,
    pub change: String,
    pub expect: &'static str,
    /// The source file of the verifier that raises the message.
    pub file: &'static str,
    pub r: Digest,
    pub proof: Vec<u8>,
    /// What the witness's own check of its lookups and relations finds (cases that change the witness).
    pub witness: Vec<String>,
}

pub const VERIFIER: &str = "verify/src/verifier.rs";
pub const SUMCHECK: &str = "verify/src/sumcheck.rs";
pub const READER: &str = "verify/src/reader.rs";

fn loose() -> Params {
    Params { strict: false, ..Params::default() }
}

/// The values of element `(t, i)` as the statement computes them: Z, v, g, the flag, the branch, u.
struct Values {
    z: u128,
    v: i64,
    g: i64,
    f: i64,
    branch: i64,
    out: i64,
    sh: u32,
    b: i64,
}

fn values(wit: &Witness, w: &Weights, inp: &Input, t: usize, i: usize) -> Values {
    let y = wit.y[(t << 12) + i].to_i64();
    let (m, b) = (w.fc_m[i] as i64, w.fc_b[i] as i64);
    let sh = w.fc_k - inp.s[t];
    let prod = y * m;
    let z = (prod as i128 + (1i128 << (sh - 1)) + (1i128 << 63)) as u128;
    let v = rshr(prod, sh) + b;
    let g = v.clamp(-GELU_IN_MAX, GELU_IN_MAX);
    let f = (v > GELU_IN_MAX) as i64 - (v < -GELU_IN_MAX) as i64;
    let (out, branch) = gelu_of(g, &w.gelu);
    Values { z, v, g, f, branch, out, sh, b }
}

/// Columns `E0 .. O1` from `g`, the flags and `u`, as field elements cut into a low cell of 16 bits and
/// the rest: for values in range these are the honest cells, and a value out of range keeps the field's
/// relations and fails its range.
fn after(c: &mut [u64; u::COLUMNS], g: i128, f: i64, branch: i64, out: i128) {
    let split = |x: i128| {
        let v = Gl::from_i128(x).0;
        (v & 0xFFFF, v >> 16)
    };
    (c[u::E0], c[u::E1]) = split(g + GELU_IN_MAX as i128);
    (c[u::D0], c[u::D1]) = split(GELU_IN_MAX as i128 - g);
    c[u::FLAG] = Gl::from_i64(f).0;
    c[u::BRANCH] = Gl::from_i64(branch).0;
    (c[u::O0], c[u::O1]) = split(out + (1i128 << 31));
}

/// The rounding's quotient `H` from the five parts of `Z` in the columns, as an integer.
fn quotient(c: &[u64; u::COLUMNS], sh: u32, k: u32, s: u32) -> i128 {
    let row = shift_row(s, k);
    let mut h = c[u::HI] as i128;
    for j in 0..3 {
        h += c[u::C2 + j] as i128 * row[p::BETA + j] as i128;
    }
    h - (1i128 << (63 - sh))
}

/// Everything after the rounding from a value `v` (an integer), as the statement computes it.
fn from_v(c: &mut [u64; u::COLUMNS], v: i128, table: &[i32]) {
    let lim = GELU_IN_MAX as i128;
    let g = v.clamp(-lim, lim);
    let f = (v > lim) as i64 - (v < -lim) as i64;
    let (out, branch) = gelu_of(g as i64, table);
    after(c, g, f, branch, out as i128);
}

/// The first element of a real hidden unit for which `want` holds.
fn find(wit: &Witness, w: &Weights, inp: &Input, want: impl Fn(&Values, &[u64; u::COLUMNS]) -> bool) -> (usize, usize) {
    for t in 0..wit.t() {
        for i in 0..tensor_verify::layout::F {
            let c = wit.cells(t, i);
            if want(&values(wit, w, inp, t, i), &c) {
                return (t, i);
            }
        }
    }
    panic!("no element of the data fits this tamper case");
}

fn bytes(words: &[u64]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

/// A changed witness proved against the true commitment of the weights.
fn proof_of(wc: &WeightsCommitment, w: &Weights, committed: &Witness, wit: &Witness) -> Proof {
    prove::<Native>(&wc.root(), wc, w, committed, wit, &loose())
}

/// A copy of the honest witness with one element's columns changed, derived again.
fn with_cells(inp: &Input, w: &Weights, t: usize, i: usize, c: &[u64; u::COLUMNS]) -> Witness {
    let mut wit = Witness::new(inp, w);
    wit.set_cells(t, i, c);
    wit.derive();
    wit
}

/// Activations that drive one hidden unit past the clamp, for the second half of case 8: real data do
/// not reach the clamp. Position 0 gets 16,383 with the sign of each weight of the hidden unit whose
/// value can grow largest, and the largest shift of a row (30); the other positions keep their data.
pub fn saturating(w: &Weights, inp: &Input) -> Option<(Input, usize)> {
    let d = tensor_verify::layout::D;
    let best = (0..tensor_verify::layout::F)
        .map(|i| {
            let y: i64 = w.fc_w[i * d..(i + 1) * d].iter().map(|&x| (x as i64).abs() * 16383).sum();
            let v = rshr(y * (w.fc_m[i] as i64).abs(), w.fc_k - 30) + (w.fc_b[i] as i64).abs();
            (v, i)
        })
        .max()?;
    if best.0 <= GELU_IN_MAX {
        return None;
    }
    let i = best.1;
    let sign = (w.fc_m[i] as i64).signum();
    let mut a = inp.a.clone();
    for j in 0..d {
        a[j] = ((w.fc_w[i * d + j] as i64).signum() * sign * 16383) as i32;
    }
    let mut s = inp.s.clone();
    s[0] = 30;
    Some((Input { log_t: inp.log_t, a, s }, i))
}

/// Every case, made from the honest data at `inp`.
pub fn cases(w: &Weights, wc: &WeightsCommitment, inp: &Input, honest: &Witness, proof: &Proof) -> Vec<Case> {
    let r = wc.root();
    let k = w.fc_k;
    let mut out = Vec::new();
    let mut push = |row: &'static str, change: String, expect: &'static str, file: &'static str, r: Digest, proof: Vec<u8>, witness: Vec<String>| {
        out.push(Case { row, change, expect, file, r, proof, witness });
    };
    let missing = |wit: &Witness| wit.missing.iter().take(4).cloned().collect::<Vec<_>>();

    // 1. One activation changed after the commitment.
    {
        let mut j = 0;
        let (wit2, j) = loop {
            let mut inp2 = inp.clone();
            inp2.a[j] += if inp2.a[j] < 16383 { 1 } else { -1 };
            let mut wit2 = Witness::new(&inp2, w);
            wit2.derive();
            if wit2.log_e == honest.log_e {
                break (wit2, j);
            }
            j += 1;
        };
        let pr = proof_of(wc, w, honest, &wit2);
        push("1", format!("activation (t 0, j {j}) moved by 1 after the request was committed"), REQUEST_MSGS.round, SUMCHECK, r, pr.bytes(), missing(&wit2));
    }
    // 2. One weight, one multiplier, one entry of GELU changed; R stays the true one.
    {
        let (t0, i0) = find(honest, w, inp, |v, _| v.branch == 0);
        let vals = values(honest, w, inp, t0, i0);
        let idx = (vals.g + HALF_GELU as i64) as usize;
        let changes: [(&str, Box<dyn Fn(&mut Weights)>); 3] = [
            ("FC_W[0][0] moved by 1", Box::new(|w: &mut Weights| w.fc_w[0] = if w.fc_w[0] < 127 { w.fc_w[0] + 1 } else { w.fc_w[0] - 1 })),
            ("FC_M[0] moved by 1", Box::new(|w: &mut Weights| w.fc_m[0] += 1)),
            ("GELU entry used by element (t 0) moved by 1", Box::new(move |w: &mut Weights| w.gelu[idx] += 1)),
        ];
        for (name, change) in changes {
            let mut w2 = w.clone();
            change(&mut w2);
            let mut wit2 = Witness::new(inp, &w2);
            wit2.derive();
            let pr = prove::<Native>(&r, wc, &w2, &wit2, &wit2, &loose());
            push("2", format!("{name}; the claim's R is the root of the true weights"), WEIGHTS_MSGS.round, SUMCHECK, r, pr.bytes(), missing(&wit2));
        }
    }
    // 3. Another R in the claim than the proof was made for: the root of the weights with FC_W[0][0]
    // moved by 1.
    {
        let mut w2 = w.clone();
        w2.fc_w[0] = if w2.fc_w[0] < 127 { w2.fc_w[0] + 1 } else { w2.fc_w[0] - 1 };
        let r2 = WeightsCommitment::new::<Native>(&w2).root();
        push("3", "the claim's R is the root of weights with FC_W[0][0] moved by 1; the proof is honest".into(), GKR_ROUND_MSG, SUMCHECK, r2, proof.bytes(), Vec::new());
    }
    // 4. One output u moved by 1, on GELU's table branch.
    {
        let (t, i) = find(honest, w, inp, |v, _| v.branch == 0);
        let vals = values(honest, w, inp, t, i);
        let mut c = honest.cells(t, i);
        after(&mut c, vals.g as i128, vals.f, 0, vals.out as i128 + 1);
        let wit2 = with_cells(inp, w, t, i, &c);
        let pr = proof_of(wc, w, &wit2, &wit2);
        push("4", format!("u of element (t {t}, i {i}) moved by 1"), TABLE_NAMES[1], VERIFIER, r, pr.bytes(), missing(&wit2));
    }
    // 5. The cells of x + 2^63 + g in place of those of x + 2^63.
    {
        let (t, i) = (0, 0);
        let vals = values(honest, w, inp, t, i);
        let mut c = honest.cells(t, i);
        split_z(vals.z + G as u128, vals.sh, &mut c);
        let v = quotient(&c, vals.sh, k, inp.s[t]) + vals.b as i128;
        from_v(&mut c, v, &w.gelu);
        let wit2 = with_cells(inp, w, t, i, &c);
        let pr = proof_of(wc, w, &wit2, &wit2);
        push("5", format!("element (t {t}, i {i}): the cells of Y*M + half + 2^63 + g"), TABLE_NAMES[0], VERIFIER, r, pr.bytes(), missing(&wit2));
    }
    // 6. A quotient one larger and a remainder that is 2^w0 smaller in the field: the rounding holds in
    // the field and not over the integers.
    {
        let (t, i) = find(honest, w, inp, |v, c| c[u::HI] + 1 < 1 << (16 - (v.sh & 15)));
        let vals = values(honest, w, inp, t, i);
        let rho = vals.sh & 15;
        let mut c = honest.cells(t, i);
        c[u::HI] += 1;
        c[u::LO] = Gl(c[u::LO]).sub(Gl(1 << rho)).0;
        from_v(&mut c, vals.v as i128 + 1, &w.gelu);
        let wit2 = with_cells(inp, w, t, i, &c);
        let pr = proof_of(wc, w, &wit2, &wit2);
        push("6", format!("element (t {t}, i {i}): quotient + 1, remainder - 2^{rho} in the field"), TABLE_NAMES[0], VERIFIER, r, pr.bytes(), missing(&wit2));
    }
    // 7. A part of a split cell outside its width: 2^w0 moved from the high part to the low part.
    {
        let (t, i) = find(honest, w, inp, |_, c| c[u::HI] >= 1);
        let vals = values(honest, w, inp, t, i);
        let rho = vals.sh & 15;
        let mut c = honest.cells(t, i);
        c[u::HI] -= 1;
        c[u::LO] += 1 << rho;
        from_v(&mut c, vals.v as i128 - 1, &w.gelu);
        let wit2 = with_cells(inp, w, t, i, &c);
        let pr = proof_of(wc, w, &wit2, &wit2);
        push("7", format!("element (t {t}, i {i}): the low part of the split cell {} with width {rho}", c[u::LO]), TABLE_NAMES[0], VERIFIER, r, pr.bytes(), missing(&wit2));
    }
    // 8. A clamp flag set on a value inside the bounds ...
    {
        let (t, i) = find(honest, w, inp, |v, _| v.f == 0);
        let lim = GELU_IN_MAX as i128;
        let mut c = honest.cells(t, i);
        after(&mut c, lim, 1, 1, lim << 6);
        let wit2 = with_cells(inp, w, t, i, &c);
        let pr = proof_of(wc, w, &wit2, &wit2);
        push("8", format!("element (t {t}, i {i}): clamp flag 1 on v = {} inside the bounds, g = 2^24", values(honest, w, inp, t, i).v), TABLE_NAMES[0], VERIFIER, r, pr.bytes(), missing(&wit2));
    }
    // ... and not set on one outside: activations that pass the clamp (real data do not).
    match saturating(w, inp) {
        Some((sat, i)) => {
            let mut wit_s = Witness::new(&sat, w);
            wit_s.derive();
            let vals = values(&wit_s, w, &sat, 0, i);
            let mut c = wit_s.cells(0, i);
            let g = vals.v as i128;
            after(&mut c, g, 0, 1, g << 6);
            let wit2 = with_cells(&sat, w, 0, i, &c);
            let pr = proof_of(wc, w, &wit2, &wit2);
            push("8", format!("constructed activations, element (t 0, i {i}): v = {} past the clamp, flag 0, g = v", vals.v), TABLE_NAMES[0], VERIFIER, r, pr.bytes(), missing(&wit2));
        }
        None => push("8", "no activations within the bounds take a value past the clamp: not made".into(), "", "", r, Vec::new(), Vec::new()),
    }
    // 9. An exception that is negative: a row -1 in the table of exceptions, used by no lookup.
    {
        let mut wit2 = Witness::new(inp, w);
        wit2.extra_exceptions = vec![G - 1];
        wit2.derive();
        let pr = proof_of(wc, w, &wit2, &wit2);
        push("9", "a row -1 added to the table of exceptions, its count 0".into(), TABLE_NAMES[0], VERIFIER, r, pr.bytes(), missing(&wit2));
    }
    // 10. The wrong branch of GELU: the upper branch (u = 64 g) for a value in the table's range.
    {
        let (t, i) = find(honest, w, inp, |v, _| v.branch == 0 && v.g >= 0);
        let vals = values(honest, w, inp, t, i);
        let mut c = honest.cells(t, i);
        after(&mut c, vals.g as i128, vals.f, 1, (vals.g as i128) << 6);
        let wit2 = with_cells(inp, w, t, i, &c);
        let pr = proof_of(wc, w, &wit2, &wit2);
        push("10", format!("element (t {t}, i {i}): branch 1 and u = 64 g for g = {} in the table's range", vals.g), TABLE_NAMES[0], VERIFIER, r, pr.bytes(), missing(&wit2));
    }
    // 11. A count of uses changed.
    {
        let mut wit2 = Witness::new(inp, w);
        wit2.derive();
        let row = wit2.count_range.iter().position(|c| c.0 != 0).expect("a used row");
        wit2.count_range[row] = wit2.count_range[row].add(Gl::ONE);
        let pr = proof_of(wc, w, &wit2, &wit2);
        push("11", format!("the count of row {row} of the table of ranges moved by 1"), TABLE_NAMES[0], VERIFIER, r, pr.bytes(), Vec::new());
    }
    // 12. One message of a sumcheck, and one claimed evaluation.
    {
        let mut words = proof.words.clone();
        bump(&mut words, proof.at("zero.round2") + 10);
        push("12", "the last value of round 2 of the zero-check moved by 1".into(), ZERO_ROUND_MSG, SUMCHECK, r, bytes(&words), Vec::new());
        let mut words = proof.words.clone();
        bump(&mut words, proof.at("gkr.layer5.values"));
        push("12", "a claimed numerator of layer 5 of the lookup argument moved by 1".into(), GKR_LAYER_MSG, VERIFIER, r, bytes(&words), Vec::new());
    }
    // 13. One opened row, and one node of a Merkle path.
    {
        let mut words = proof.words.clone();
        bump(&mut words, proof.at("open.request.query0.row"));
        push("13", "the first element of the first row opened in the request moved by 1".into(), REQUEST_MSGS.row_path, VERIFIER, r, bytes(&words), Vec::new());
        let mut words = proof.words.clone();
        let at = proof.at("open.weights.query0.path");
        let lo = (words[at] as u32 + 1) % Q;
        words[at] = (words[at] & !0xFFFF_FFFF) | lo as u64;
        push("13", "a node of the first path of R's opening moved by 1".into(), WEIGHTS_MSGS.row_path, VERIFIER, r, bytes(&words), Vec::new());
    }
    // 14. Fewer queries than the parameters ask, a truncated proof, bytes after the proof.
    {
        let fewer = Params { queries: tensor_verify::layout::QUERIES - 1, ..Params::default() };
        let pr = prove::<Native>(&r, wc, w, honest, honest, &fewer);
        push("14", "a proof with 202 queries an opening".into(), QUERIES_MSG, VERIFIER, r, pr.bytes(), Vec::new());
        let b = proof.bytes();
        push("14", "the proof without its last 8 bytes".into(), ENDS_EARLY, READER, r, b[..b.len() - 8].to_vec(), Vec::new());
        let mut b2 = b.clone();
        b2.push(0);
        push("14", "one byte after the proof".into(), AFTER, READER, r, b2, Vec::new());
    }
    out
}
