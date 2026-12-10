//! The tamper cases of milestone M17: a proof of one block of GPT-2 changed in one place, each with the
//! check that must refuse it and its message, word for word, and the source file of the verifier that
//! raises it (as the guest's panic names it: crates/tensor-full-guest reaches the verifier through its links
//! `full` and `verify`).
//!
//! Two kinds. The first changes one word of an honest proof, or the claim's `R`. The second changes the
//! witness and lets the prover, its own checks off, make a proof of it: the change is made once, and
//! everything an honest prover derives from what is committed (the counts of uses of the tables' rows,
//! [`crate::gpt2::recount`]) follows it, so that the change is the only thing wrong.
//!
//! A refused case shows that this change was refused, and nothing about changes that were not tried.
use tensor_full::block::{dom, ln, mlp, prod, qkv, qrow, scores, Block, S_MAX};
use tensor_full::circuit::Table;
use tensor_full::small::{shift_row, split};
use tensor_full::verify::{LEAF_MSG, PRODUCT_MSG, PRODUCT_ROUND_MSG, QUERIES_MSG, SIZES_MSG, VERSION_MSG, ZERO_MSG, ZERO_ROUND_MSG};
use tensor_verify::field::{Gl, G};
use tensor_verify::reader::{AFTER, ENDS_EARLY};
use tensor_verify::sponge::{Digest, Perm16};
use tensor_verify::verifier::{BALANCE_MSG, GKR_LAYER_MSG, GKR_ROUND_MSG, REQUEST_MSGS, WEIGHTS_MSGS};

use crate::gpt2::{prove_block, recount, Prepared};
use crate::prover::{prove, Data, Params, Proof, RCom, WData};

pub const FULL: &str = "full/src/verify.rs";
pub const VERIFIER: &str = "verify/src/verifier.rs";
pub const SUMCHECK: &str = "verify/src/sumcheck.rs";
pub const READER: &str = "verify/src/reader.rs";

/// One case: what changed, what must refuse it, and the claim's `R` and the proof the verifier gets.
pub struct Case {
    pub name: &'static str,
    pub change: String,
    pub expect: &'static str,
    pub file: &'static str,
    pub r: Digest,
    pub words: Vec<u64>,
    /// What the witness's own check of its relations and lookups finds (cases that change the witness).
    pub witness: Vec<String>,
}

impl Case {
    pub fn bytes(&self) -> Vec<u8> {
        self.words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }
}

fn bump(words: &mut [u64], at: usize) {
    words[at] = (words[at] + 1) % G;
}

fn loose() -> Params {
    Params { strict: false, ..Params::default() }
}

/// A proof of the witness `data` and the weights `wd`, made with the prover's checks off.
fn proof_of<P: Perm16 + Default + Sync>(p: &Prepared, data: &Data, wd: &WData, rc: &RCom) -> Proof {
    let dims = p.block.dims;
    prove::<_, P>(&p.block.circuit, tensor_full::block::ID, &dims.params(), dims.log_t, dims.log_e, data, wd, &rc.root(), rc, &loose())
}

/// The index of element `(j, r, h)` of the scores.
fn score_at(blk: &Block, j: usize, r: usize, h: usize) -> usize {
    let tn = 1usize << blk.dims.log_t;
    j + tn * r + tn * tn * h
}

/// Every case, on the honest proof `honest` of `p`.
pub fn cases<P: Perm16 + Default + Sync>(p: &Prepared, rc: &RCom, honest: &Proof) -> Vec<Case> {
    let r = rc.root();
    let mut out = Vec::new();
    let blk = &p.block;
    let seg = |d: usize, c: usize| blk.s.cols[d][c];

    // 1. Changes of the proof or of the claim.
    let word = |name: &'static str, change: &str, at: usize, expect: &'static str, file: &'static str| {
        let mut words = honest.words.clone();
        bump(&mut words, at);
        Case { name, change: change.into(), expect, file, r, words, witness: Vec::new() }
    };
    let set = |name: &'static str, change: &str, at: usize, v: u64, expect: &'static str, file: &'static str| {
        let mut words = honest.words.clone();
        words[at] = v;
        Case { name, change: change.into(), expect, file, r, words, witness: Vec::new() }
    };
    out.push(set("version", "the proof's version is 2", 0, 2, VERSION_MSG, FULL));
    out.push(set("sizes", "log_t is 11", 1, 11, SIZES_MSG, FULL));
    out.push(set("queries", "202 queries", honest.at("header.queries"), 202, QUERIES_MSG, FULL));
    out.push(word("balance", "the lookup argument's root: its numerator + 1", honest.at("gkr.root"), BALANCE_MSG, VERIFIER));
    out.push(word("gkr round", "a round of the lookup argument's second layer + 1", honest.at("gkr.layer1"), GKR_ROUND_MSG, SUMCHECK));
    out.push(word("gkr layer", "the values of the lookup argument's first layer + 1", honest.at("gkr.layer0.values"), GKR_LAYER_MSG, VERIFIER));
    out.push(word("leaf", "a lookup's value at the tree's point + 1", honest.at("lookup.values"), LEAF_MSG, FULL));
    out.push(word("zero round", "a round of the scores' zero-check + 1", honest.at("zero.scores"), ZERO_ROUND_MSG, SUMCHECK));
    out.push(word("zero", "an input of the scores at the zero-check's point + 1", honest.at("zero.scores.values"), ZERO_MSG, FULL));
    out.push(word("product round", "a round of the scores' product (SPEC-0003's product 2) + 1", honest.at(&format!("product{}", prod::SCORES)), PRODUCT_ROUND_MSG, SUMCHECK));
    out.push(word("product", "an operand of the scores' product at its point + 1", honest.at(&format!("product{}.values", prod::SCORES)), PRODUCT_MSG, FULL));
    out.push(word("batch round", "a round of the request's batching + 1", honest.at("batch"), REQUEST_MSGS.batch_round, SUMCHECK));
    out.push(word("row", "a row of the request's first query + 1", honest.at("open.request.query0.row"), REQUEST_MSGS.row_path, VERIFIER));
    out.push(word("R's path", "a digest of the path of R's first query + 1", honest.at("open.weights.query0.path"), WEIGHTS_MSGS.row_path, VERIFIER));
    let mut words = honest.words.clone();
    words.push(0);
    out.push(Case { name: "after", change: "a word after the proof".into(), expect: AFTER, file: READER, r, words, witness: Vec::new() });
    let mut words = honest.words.clone();
    words.pop();
    out.push(Case { name: "early", change: "the proof's last word removed".into(), expect: ENDS_EARLY, file: READER, r, words, witness: Vec::new() });
    let mut wrong = r;
    wrong[0] ^= 1;
    out.push(Case {
        name: "wrong R",
        change: "the claim's R with one bit changed".into(),
        expect: GKR_ROUND_MSG,
        file: SUMCHECK,
        r: wrong,
        words: honest.words.clone(),
        witness: Vec::new(),
    });

    // 2. Changes of the witness.
    let witness_case = |name: &'static str, change: String, expect: &'static str, file: &'static str, data: &mut Data, wd: &WData, count: bool| {
        let witness = if count { recount(blk, data, wd) } else { Vec::new() };
        let proof = proof_of::<P>(p, data, wd, rc);
        Case { name, change, expect, file, r, words: proof.words, witness }
    };
    // An attention weight one more than its row gives it.
    {
        let mut data = p.data.clone();
        let tn = 1usize << blk.dims.log_t;
        let r_at = tn - 1;
        let at = score_at(blk, 0, r_at, 0);
        let p0 = &mut data.segs[seg(dom::SCORES, scores::P0)];
        if p0[at].0 < 0xFFFF && data.segs[seg(dom::SCORES, scores::P1)][at].0 == 0 {
            data.segs[seg(dom::SCORES, scores::P0)][at].0 += 1;
            let change = format!("the attention weight of position 0 in row {r_at} of head 0 + 1");
            out.push(witness_case("weight", change, ZERO_ROUND_MSG, SUMCHECK, &mut data, &p.wd, true));
        }
    }
    // A weight for a later position: row 0 attends to position 1.
    if blk.dims.log_t >= 1 {
        let mut data = p.data.clone();
        let at = score_at(blk, 1, 0, 0);
        data.segs[seg(dom::SCORES, scores::P0)][at] = Gl(1);
        out.push(witness_case("later", "an attention weight of 1 from row 0 to position 1 of head 0".into(), ZERO_ROUND_MSG, SUMCHECK, &mut data, &p.wd, true));
    }
    // The residual after attention, one more at one element.
    {
        let mut data = p.data.clone();
        let e0 = &mut data.segs[seg(dom::R1, tensor_full::block::resid::E0)];
        let at = e0.iter().position(|v| v.0 < 0xFFFF).expect("an element");
        e0[at].0 += 1;
        out.push(witness_case("residual", format!("the residual after attention + 1 at index {at}"), ZERO_ROUND_MSG, SUMCHECK, &mut data, &p.wd, true));
    }
    // A query's product one more, its rounding's cells following it where its result does not change: the
    // zero-check holds and product 1's sumcheck must refuse it.
    {
        let mut data = p.data.clone();
        let (lt, dl) = (blk.dims.log_t, blk.dims.d_log());
        let found = (0..1usize << (lt + dl)).find_map(|at| {
            let (j, t) = (at & ((1 << dl) - 1), at >> dl);
            if j >= blk.dims.d {
                return None;
            }
            let y = data.y[prod::Q][at].to_i64();
            let m = p.wd.segs[blk.w.mq][j].to_i64();
            let sn = data.segs[blk.s.cols[dom::LN1R][tensor_full::block::qrow::SN]][t].0 as u32;
            let rs = |v: i64| -> i64 { if sn == 0 { v } else { (v + (1i64 << (sn - 1))) >> sn } };
            (m != 0 && rs((y + 1) * m) == rs(y * m)).then_some((at, y, m, sn))
        });
        if let Some((at, y, m, sn)) = found {
            data.y[prod::Q][at] = Gl::from_i64(y + 1);
            let half = if sn == 0 { 0 } else { 1i128 << (sn - 1) };
            let z = ((y + 1) as i128 * m as i128 + half + (1i128 << 63)) as u64;
            for (k, v) in split(z, sn).iter().enumerate() {
                data.segs[seg(dom::Q, qkv::U + k)][at] = Gl(*v);
            }
            let change = format!("the queries' product (SPEC-0003's product 1) + 1 at index {at}, the rounding's cells following it");
            out.push(witness_case("product output", change, PRODUCT_ROUND_MSG, SUMCHECK, &mut data, &p.wd, true));
        }
    }
    // LayerNorm's output, the activation of the queries, keys and values, one more at one element (within its
    // range).
    {
        let mut data = p.data.clone();
        let amax = blk.dims.amax_d() as u64;
        let cell = &mut data.segs[seg(dom::LN1, ln::CELL)];
        let at = cell.iter().position(|v| v.0 > 0 && v.0 + 1 < amax).expect("an element");
        cell[at].0 += 1;
        let change = format!("the first LayerNorm's output + 1 at index {at}");
        out.push(witness_case("LayerNorm", change, ZERO_ROUND_MSG, SUMCHECK, &mut data, &p.wd, true));
    }
    // The shift of the first row of the first LayerNorm's Quantise one more, with its row of the small table
    // and its limit following it.
    {
        let mut data = p.data.clone();
        let s = data.segs[seg(dom::LN1R, qrow::S)][0].0;
        if s < S_MAX {
            data.segs[seg(dom::LN1R, qrow::S)][0] = Gl(s + 1);
            for (k, v) in shift_row(s as u32 + 1).iter().enumerate() {
                data.segs[seg(dom::LN1R, qrow::G + k)][0] = Gl(*v);
            }
            data.segs[seg(dom::LN1R, qrow::LIM)][0] = Gl(S_MAX - s - 1);
            let change = format!("the shift of row 0 of the first LayerNorm's Quantise {s} -> {}, its row of the small table and its limit following it", s + 1);
            out.push(witness_case("shift", change, BALANCE_MSG, VERIFIER, &mut data, &p.wd, true));
        }
    }
    // A value of GELU one more where it is looked up in GELU's table: the lookup names no row.
    {
        let mut data = p.data.clone();
        let br = &data.segs[seg(dom::MLP, mlp::BR)];
        if let Some(at) = br.iter().position(|v| v.0 == 0) {
            data.segs[seg(dom::MLP, mlp::GV)][at].0 += 1;
            let change = format!("GELU's value + 1 at index {at} of the MLP's hidden units, where it is looked up in GELU's table");
            out.push(witness_case("GELU's lookup", change, BALANCE_MSG, VERIFIER, &mut data, &p.wd, true));
        }
    }
    // A cell of 2^16 or more, the value it is part of unchanged: in the rounding of the queries' product, a cell
    // of 16 bits takes 2^16 from the cell above it. The three cells of 16 bits are those of the value other than
    // the one the shift cuts (small::split): with the cut in cell 0 or 1, the second and third of them are
    // cells 2 and 3; in cell 2 or 3, the first and second are cells 0 and 1.
    {
        let mut data = p.data.clone();
        let sn = &data.segs[seg(dom::LN1R, qrow::SN)];
        let dl = blk.dims.d_log();
        let lower = |t: usize| if sn[t].0 >> 4 <= 1 { 3 } else { 2 };
        let found = (0..data.segs[seg(dom::Q, qkv::U)].len()).find(|&at| {
            let t = at >> dl;
            (at & ((1 << dl) - 1)) < blk.dims.d && data.segs[seg(dom::Q, qkv::U + lower(t) + 1)][at].0 > 0
        });
        if let Some(at) = found {
            let l = lower(at >> dl);
            data.segs[seg(dom::Q, qkv::U + l)][at].0 += 1 << 16;
            data.segs[seg(dom::Q, qkv::U + l + 1)][at].0 -= 1;
            let change = format!("a cell of the queries' rounding + 2^16 at index {at}, the cell above it - 1: the value is unchanged and the cell is 2^16 or more");
            out.push(witness_case("range", change, BALANCE_MSG, VERIFIER, &mut data, &p.wd, true));
        }
    }
    // A value of GELU that no lookup uses, changed in the prover's weights but not in R.
    {
        let counts = &p.data.segs[blk.s.counts[Table::Gelu as usize]];
        if let Some(y) = counts.iter().position(|c| c.0 == 0) {
            let mut wd = p.wd.clone();
            let g = &mut wd.segs[blk.w.gelu];
            g[y] = g[y].add(Gl::ONE);
            let mut data = p.data.clone();
            let change = format!("GELU's entry {y}, which no lookup uses, + 1 in the prover's weights, not in R");
            out.push(witness_case("GELU", change, WEIGHTS_MSGS.batch_round, SUMCHECK, &mut data, &wd, false));
        }
    }
    // An exception's value one more in the table of exceptions.
    if p.exceptions > 0 {
        let mut data = p.data.clone();
        let c0 = &mut data.segs[blk.s.cols[dom::EXC][0]];
        if c0[0].0 < 0xFFFF {
            c0[0].0 += 1;
            out.push(witness_case("exception", "the first exception's value + 1 in the table of exceptions".into(), BALANCE_MSG, VERIFIER, &mut data, &p.wd, false));
        }
    }
    // A use of a row of the table of ranges counted once more.
    {
        let mut data = p.data.clone();
        let c = &mut data.segs[blk.s.counts[Table::Range as usize]];
        let y = c.iter().position(|v| v.0 > 0).expect("a used row");
        c[y].0 += 1;
        out.push(witness_case("count", format!("the count of row {y} of the table of ranges + 1"), BALANCE_MSG, VERIFIER, &mut data, &p.wd, false));
    }
    out
}

/// An honest proof of `p` (for the cases above).
pub fn honest<P: Perm16 + Default + Sync>(p: &Prepared, rc: &RCom) -> Proof {
    prove_block::<P>(p, &rc.root(), rc, &Params::default())
}
