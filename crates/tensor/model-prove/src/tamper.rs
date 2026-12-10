//! The tamper cases of milestones M18 and M19: a proof of a whole request changed in one place, each with the check
//! that must refuse it and its message, word for word, and the source file of the verifier that raises it (as
//! the guest's panic names it: crates/tensor-model-guest reaches the verifier through its links `model`,
//! `full` and `verify`).
//!
//! Four kinds. The first changes one word of an honest proof. The second changes the claim and leaves the
//! proof as it is. The third gives the verifier another model's description (M28), the claim and the proof
//! as they are. The fourth changes the witness and lets the prover, its own checks off, make a proof of it:
//! the change is made once, and everything an honest prover derives from what is committed (the counts of
//! uses of the tables' rows, [`crate::witness::recount`]) follows it, so that the change is the only thing
//! wrong. A witness's change is undone after its proof, so that the cases share one witness.
//!
//! A refused case shows that this change was refused, and nothing about changes that were not tried.
use intgpt2_model::Model as IntModel;
use tensor_full::block::{ln, mlp, prod, qkv, qrow, resid, scores, S_MAX};
use tensor_full::circuit::Table;
use tensor_full::small::{shift_row, split};
use tensor_model::claim::{Claim, Request};
use tensor_model::gpt2::bd;
use tensor_model::kinds::{emb, logits};
use tensor_model::verify::{
    digest_bytes, BALANCE_MSG, CUT_MSG, CUT_ROUND_MSG, DENOMINATOR_MSG, GKR_LAYER_MSG, GKR_ROUND_MSG, LEAF_MSG, ONE_MSG,
    PIECE_MSG, PRODUCT_MSG, PRODUCT_ROUND_MSG, QUERIES_MSG, SEMANTICS_MSG, SHAPE_MSG, SIZES_MSG, TOKEN_MSG, VERSION_MSG,
    ZERO_MSG, ZERO_ROUND_MSG,
};
use tensor_verify::field::{Gl, G};
use tensor_verify::reader::{AFTER, ENDS_EARLY};
use tensor_verify::sponge::Perm16;
use tensor_verify::verifier::{REQUEST_MSGS, WEIGHTS_MSGS};

use crate::commit::Com;
use crate::prover::{prove, Params, Proof, Tables};
use crate::witness::{recount, Prepared, RData};

/// The verifier of the whole model, as the guest names it.
pub const MODEL: &str = "model/src/verify.rs";
pub const VERIFIER: &str = "verify/src/verifier.rs";
pub const SUMCHECK: &str = "verify/src/sumcheck.rs";
pub const READER: &str = "verify/src/reader.rs";

/// The module of the operation library (`tensor_model::ops`, and this crate's `ops`) each case of a witness's
/// change belongs to; the cases of a proof's and of a claim's change are the verifier's own, and those of the
/// tables' rows and counts the statement's. Every module built has cases.
pub const MODULES: [(&str, &str); 16] = [
    ("embedding", "embedding"),
    ("token's multiplier", "embedding"),
    ("weight", "attention"),
    ("later", "attention"),
    ("residual", "residual"),
    ("last block", "residual"),
    ("product output", "linear"),
    ("range", "linear"),
    ("LayerNorm", "layernorm"),
    ("shift", "layernorm"),
    ("GELU's lookup", "activation"),
    ("GELU", "activation"),
    ("logit", "head"),
    ("reply", "head"),
    ("exception", "the tables"),
    ("count", "the tables"),
];

/// A case's module ([`MODULES`]), or what else it checks: the proof's form, the claim and the description.
pub fn module_of(name: &str) -> &'static str {
    match MODULES.iter().find(|(n, _)| *n == name) {
        Some((_, m)) => m,
        None if CLAIM_CASES.contains(&name) => "the claim",
        None if DESCRIPTION_CASES.contains(&name) => "the description",
        None => "the proof",
    }
}

/// The cases of the description's change (M28).
pub const DESCRIPTION_CASES: [&str; 3] = ["description", "described sizes", "unbuilt operation"];

/// What the verifier says of a description that states RMSNorm, which this program does not build
/// (`tensor_model::desc::Desc::gpt2_sizes`).
pub const UNBUILT_MSG: &str = "the description: this program does not prove RMSNorm";

/// The cases of a claim's change.
pub const CLAIM_CASES: [&str; 9] = ["wrong R", "claim's version", "mode", "trailing", "semantics", "two requests", "shape", "token", "reply in the claim"];

/// One case: what changed, what must refuse it, and the claim and the proof the verifier gets.
pub struct Case {
    pub name: &'static str,
    pub change: String,
    pub expect: &'static str,
    pub file: &'static str,
    pub claim: Vec<u8>,
    pub words: Vec<u64>,
    /// What the witness's own check of its relations and lookups finds (cases that change the witness).
    pub witness: Vec<String>,
    /// The description the verifier gets, if not the honest one (`RData::desc`).
    pub desc: Option<Vec<u8>>,
}

impl Case {
    pub fn bytes(&self) -> Vec<u8> {
        self.words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    /// The description the verifier gets: the case's, or the honest one of `rd`.
    pub fn description<'a>(&'a self, rd: &'a RData) -> &'a [u8] {
        self.desc.as_deref().unwrap_or(&rd.desc)
    }
}

/// The case of a cut domain's sumcheck: the domain, the argument, and the offset in words, from the start of
/// the values that sumcheck gives, of the first box's value of the one input that a lookup into the table of
/// ranges it holds reads.
fn cut_case(p: &Prepared, piece: u32) -> (usize, usize, usize) {
    use tensor_model::circuit::{needs, others, reads};
    let circ = &p.tm.circuit;
    let shapes = circ.shapes();
    let args = circ.args(&shapes, piece).expect("the piece holds the model");
    for (d, more) in others(&args, circ.domains.len()).iter().enumerate() {
        let dom = &circ.domains[d];
        let rs = reads(&dom.kind, dom.inputs.len());
        for (a, ls) in more {
            let mut held = vec![false; shapes[d].tables.len()];
            for &l in ls {
                held[l] = true;
            }
            let need = needs(&rs, &held, dom.inputs.len());
            for &l in ls {
                if shapes[d].tables[l] == Table::Range && rs[l].iter().filter(|&&x| x).count() == 1 {
                    let i = rs[l].iter().position(|&x| x).expect("one input");
                    let before: usize = (0..i).filter(|&j| need[j]).map(|j| circ.input_boxes(&dom.inputs[j]).len()).sum();
                    return (d, *a, 2 * before);
                }
            }
        }
    }
    panic!("the piece 2^{piece} cuts no domain with a lookup of one input into the table of ranges: two cases need one")
}

/// The claim of the request `p` on `R` as bytes.
pub fn claim_of(p: &Prepared, r: &[u8; 32]) -> Vec<u8> {
    Claim::one(*r, tensor_model::gpt2::SEMANTICS, &p.prompt, &p.reply).encode()
}

fn bump(words: &mut [u64], at: usize) {
    words[at] = (words[at] + 1) % G;
}

/// The changes of a witness, each with the value it replaced, to be undone in reverse order.
#[derive(Default)]
struct Journal {
    cells: Vec<(usize, usize, Gl)>,
    ys: Vec<(usize, usize, Gl)>,
    r: Vec<(usize, usize, Gl)>,
    counts: Vec<(usize, Vec<Gl>)>,
    reply: Option<Vec<u32>>,
}

/// The segment and the entry of column `col` at `place`, if the place is inside one of its boxes.
fn spot(p: &Prepared, col: usize, place: usize) -> Option<(usize, usize)> {
    p.locs[col].find(place)
}

fn get(p: &Prepared, d: usize, c: usize, place: usize) -> Option<Gl> {
    spot(p, p.tm.cols[d][c], place).map(|(s, k)| p.cells.seg(s)[k])
}

fn put(p: &mut Prepared, j: &mut Journal, d: usize, c: usize, place: usize, v: Gl) {
    let (s, k) = spot(p, p.tm.cols[d][c], place).expect("a place inside the column's boxes");
    let cell = &mut p.cells.seg_mut(s)[k];
    j.cells.push((s, k, *cell));
    *cell = v;
}

fn put_col(p: &mut Prepared, j: &mut Journal, col: usize, place: usize, v: Gl) {
    let (s, k) = spot(p, col, place).expect("a place inside the column's boxes");
    let cell = &mut p.cells.seg_mut(s)[k];
    j.cells.push((s, k, *cell));
    *cell = v;
}

fn put_y(p: &mut Prepared, j: &mut Journal, prod: usize, at: usize, v: Gl) {
    j.ys.push((prod, at, p.y.seg(prod)[at]));
    p.y.seg_mut(prod)[at] = v;
}

/// The segments of the counts of the tables' rows, saved before [`recount`] changes them.
fn save_counts(p: &Prepared, j: &mut Journal) {
    for t in [Table::Range, Table::Gelu, Table::Small, Table::Exp] {
        let s = p.tm.circuit.ccols[p.tm.counts[t as usize]].boxes[0].seg;
        j.counts.push((s, p.cells.seg(s).to_vec()));
    }
}

fn undo(p: &mut Prepared, rd: &mut RData, j: Journal) {
    for (s, v) in j.counts.into_iter().rev() {
        p.cells.seg_mut(s).copy_from_slice(&v);
    }
    for (s, k, v) in j.cells.into_iter().rev() {
        p.cells.seg_mut(s)[k] = v;
    }
    for (prod, at, v) in j.ys.into_iter().rev() {
        p.y.seg_mut(prod)[at] = v;
    }
    for (s, k, v) in j.r.into_iter().rev() {
        rd.laid.seg_mut(s)[k] = v;
    }
    if let Some(reply) = j.reply {
        p.reply = reply;
    }
}

/// The honest proof of `p` (for the cases below).
pub fn honest<P: Perm16 + Default + Sync>(p: &Prepared, rd: &RData, rcom: &Com, piece: u32) -> Proof {
    prove::<P>(p, rd, rcom, &rcom.root(), &Params::new(piece))
}

/// Every case, on the honest proof `honest` of `p`, its `R` committed in `rcom`. `im` is the integer model whose
/// request `p` is, `tables` its `GELU` and `EXP`. The witness and `R`'s values are changed and restored.
#[allow(clippy::too_many_arguments)]
pub fn cases<P: Perm16 + Default + Sync>(
    p: &mut Prepared,
    rd: &mut RData,
    rcom: &Com,
    im: &IntModel,
    tables: &Tables,
    honest: &Proof,
    piece: u32,
) -> Vec<Case> {
    let r = digest_bytes(&rcom.root());
    let claim = claim_of(p, &r);
    let mut out = Vec::new();

    // 1. Changes of the proof.
    let word = |name: &'static str, change: &str, at: usize, expect: &'static str, file: &'static str| {
        let mut words = honest.words.clone();
        bump(&mut words, at);
        Case { name, change: change.into(), expect, file, claim: claim.clone(), words, witness: Vec::new(), desc: None }
    };
    let set = |name: &'static str, change: &str, at: &[usize], v: u64, expect: &'static str, file: &'static str| {
        let mut words = honest.words.clone();
        for &a in at {
            words[a] = v;
        }
        Case { name, change: change.into(), expect, file, claim: claim.clone(), words, witness: Vec::new(), desc: None }
    };
    let (logits_d, head_p) = (p.tm.at.logits, p.tm.at.head);
    out.push(set("version", "the proof's version is 5, that of M19 to M27", &[0], 5, VERSION_MSG, MODEL));
    out.push(set("sizes", "log2 of the exceptions' rows is 21", &[1], 21, SIZES_MSG, MODEL));
    out.push(set("piece", "the piece is 2^29", &[honest.at("header.piece")], 29, PIECE_MSG, MODEL));
    out.push(set("small piece", "the piece is 2^1, below a lookup's leaves", &[honest.at("header.piece")], 1, PIECE_MSG, MODEL));
    out.push(set("queries", "202 queries", &[honest.at("header.queries")], 202, QUERIES_MSG, MODEL));
    let root = honest.at("gkr0.root");
    out.push(set("denominator", "the first lookup argument's root: its denominator 0", &[root + 2, root + 3], 0, DENOMINATOR_MSG, MODEL));
    out.push(word("root", "the first lookup argument's root: its numerator + 1", root, GKR_LAYER_MSG, MODEL));
    out.push(word("gkr round", "a round of the first lookup argument's second layer + 1", honest.at("gkr0.layer1"), GKR_ROUND_MSG, SUMCHECK));
    out.push(word("gkr layer", "the values of the first lookup argument's third layer + 1", honest.at("gkr0.layer2.values"), GKR_LAYER_MSG, MODEL));
    out.push(word("leaf", "a lookup's value at its argument's point + 1", honest.at("lookup.values"), LEAF_MSG, MODEL));
    out.push(word("side", "the count of the table of ranges at the sides' point + 1", honest.at("lookup.sides"), LEAF_MSG, MODEL));
    out.push(word("zero round", "a round of the logits' zero-check + 1", honest.at(&format!("zero.{logits_d}")), ZERO_ROUND_MSG, SUMCHECK));
    out.push(word("zero", "an input of the logits at the zero-check's point + 1", honest.at(&format!("zero.{logits_d}.values")), ZERO_MSG, MODEL));
    // The first domain cut across arguments whose sumcheck at a further argument holds a lookup into the table
    // of ranges that reads one input (milestone M19): a round of it, and that input's first box's value at its
    // point, which the lookup's denominator, gamma - (w + delta v), takes with a factor delta whatever the
    // witness (another input's value may change nothing that sumcheck checks, and is held by its claim).
    let (cut_d, cut_a, cut_at) = cut_case(p, piece);
    let cut_name = p.tm.circuit.domains[cut_d].name;
    let cut = format!("cut.{cut_d}.{cut_a}");
    out.push(word("cut round", &format!("a round of a cut domain's sumcheck at a further argument's point ({cut_name}) + 1"), honest.at(&cut), CUT_ROUND_MSG, SUMCHECK));
    out.push(word("cut", &format!("the value a range lookup of a cut domain reads at a further argument's point ({cut_name}) + 1"), honest.at(&format!("{cut}.values")) + cut_at, CUT_MSG, MODEL));
    out.push(word("product round", "a round of the head's product + 1", honest.at(&format!("product{head_p}")), PRODUCT_ROUND_MSG, SUMCHECK));
    out.push(word("product", "an operand of the head's product at its point + 1", honest.at(&format!("product{head_p}.values")), PRODUCT_MSG, MODEL));
    out.push(word("batch round", "a round of the request's batching + 1", honest.at("batch"), REQUEST_MSGS.batch_round, SUMCHECK));
    out.push(word("row", "a row of the request's first query + 1", honest.at("open.request.query0.row"), REQUEST_MSGS.row_path, VERIFIER));
    out.push(word("R's path", "a digest of the path of R's first query + 1", honest.at("open.weights.query0.path"), WEIGHTS_MSGS.row_path, VERIFIER));
    let mut words = honest.words.clone();
    words.push(0);
    out.push(Case { name: "after", change: "a word after the proof".into(), expect: AFTER, file: READER, claim: claim.clone(), words, witness: Vec::new(), desc: None });
    let mut words = honest.words.clone();
    words.pop();
    out.push(Case { name: "early", change: "the proof's last word removed".into(), expect: ENDS_EARLY, file: READER, claim: claim.clone(), words, witness: Vec::new(), desc: None });

    // 2. Changes of the claim, the proof unchanged.
    let with = |name: &'static str, change: &str, c: Vec<u8>, expect: &'static str, file: &'static str| Case {
        name,
        change: change.into(),
        expect,
        file,
        claim: c,
        words: honest.words.clone(),
        witness: Vec::new(),
        desc: None,
    };
    let one = |f: &dyn Fn(&mut Claim)| -> Vec<u8> {
        let mut c = Claim::decode(&claim).expect("the honest claim");
        f(&mut c);
        c.encode()
    };
    let vocab = p.tm.sizes.vocab as u32;
    let mut c = claim.clone();
    c[8] ^= 1;
    out.push(with("wrong R", "the claim's R with one bit changed", c, GKR_ROUND_MSG, SUMCHECK));
    let mut c = claim.clone();
    c[0..4].copy_from_slice(&2u32.to_le_bytes());
    out.push(with("claim's version", "the claim's version is 2, the recorded programs' claim's", c, "the claim: the version is not 3", MODEL));
    let mut c = claim.clone();
    c[4..8].copy_from_slice(&1u32.to_le_bytes());
    out.push(with("mode", "the claim's mode is 1, the recorded programs' checked mode", c, "the claim: the mode is not build B's", MODEL));
    let mut c = claim.clone();
    c.push(0);
    out.push(with("trailing", "a byte after the claim's last reply token", c, "the claim: bytes follow the last reply token", MODEL));
    out.push(with("semantics", "the semantics identifier intgpt2-v2", one(&|c| c.semantics = b"intgpt2-v2".to_vec()), SEMANTICS_MSG, MODEL));
    out.push(with(
        "two requests",
        "the request twice in one claim",
        one(&|c| {
            let q = c.requests[0].clone();
            c.requests.push(Request { prompt: q.prompt, reply: q.reply });
        }),
        ONE_MSG,
        MODEL,
    ));
    out.push(with("shape", "the prompt's first token removed", one(&|c| {
        c.requests[0].prompt.remove(0);
    }), SHAPE_MSG, MODEL));
    out.push(with("token", "the prompt's first token is the vocabulary's size", one(&|c| c.requests[0].prompt[0] = vocab), TOKEN_MSG, MODEL));
    out.push(with(
        "reply in the claim",
        "the claim's last reply token + 1, the proof made for the reply of the model",
        one(&|c| {
            let q = &mut c.requests[0].reply;
            let last = q.len() - 1;
            q[last] = (q[last] + 1) % vocab;
        }),
        GKR_ROUND_MSG,
        SUMCHECK,
    ));

    // 3. Changes of the description, the claim and the proof as they are (M28): one key's value in the honest
    // description replaced.
    let text = String::from_utf8(rd.desc.clone()).expect("a description is ASCII");
    let swap = |key: &str, value: &dyn Fn(&str) -> String| -> Vec<u8> {
        let mut out = String::new();
        for l in text.lines() {
            match l.split_once(' ') {
                Some((k, v)) if k == key => out.push_str(&format!("{k} {}", value(v))),
                _ => out.push_str(l),
            }
            out.push('\n');
        }
        out.into_bytes()
    };
    let described = |name: &'static str, change: &str, d: Vec<u8>, expect: &'static str, file: &'static str| Case {
        name,
        change: change.into(),
        expect,
        file,
        claim: claim.clone(),
        words: honest.words.clone(),
        witness: Vec::new(),
        desc: Some(d),
    };
    let layers = p.tm.sizes.n_layer;
    let fewer = if layers > 1 { layers - 1 } else { 2 };
    out.push(described("description", "the model's name in the description with a letter more", swap("model", &|v| format!("{v}x")), GKR_ROUND_MSG, SUMCHECK));
    out.push(described("described sizes", "a layer fewer in the description (one more for a model of one)", swap("layers", &|_| fewer.to_string()), GKR_ROUND_MSG, SUMCHECK));
    out.push(described("unbuilt operation", "RMSNorm for LayerNorm in the description", swap("norm", &|_| "rmsnorm".into()), UNBUILT_MSG, MODEL));

    // 4. Changes of the witness.
    let loose = Params { strict: false, ..Params::new(piece) };
    let mut witness_case =
        |p: &mut Prepared, rd: &mut RData, name: &'static str, change: String, expect: &'static str, file: &'static str, mut j: Journal, count: bool| {
            let witness = if count {
                save_counts(p, &mut j);
                recount(p, rd, tables)
            } else {
                Vec::new()
            };
            let proof = prove::<P>(p, rd, rcom, &rcom.root(), &loose);
            let c = claim_of(p, &r);
            undo(p, rd, j);
            out.push(Case { name, change, expect, file, claim: c, words: proof.words, witness, desc: None });
        };
    let s = p.tm.sizes;
    let lt = p.tm.dims.log_t;
    let (tn, dl, vl) = (1usize << lt, s.d_log(), s.v_log());
    let dm0 = p.tm.at.blocks[0];
    let score_at = |j: usize, r: usize, h: usize| j + tn * r + tn * tn * h;

    // A residual one more where the residual that adds to it is not clamped: a clamped one there would make its
    // exception another value, which the table of exceptions, left as it is, does not hold.
    let unclamped = |p: &Prepared, dd: usize, at: usize| get(p, dd, resid::F, at).is_some_and(|f| f == Gl::ZERO);
    // The embedding's output one more at one element.
    {
        let de = p.tm.at.embed;
        let n = 1usize << p.tm.circuit.domains[de].n;
        if let Some(at) = (0..n).find(|&at| get(p, de, emb::E0, at).is_some_and(|v| v.0 < 0xFFFF) && unclamped(p, dm0[bd::R1], at)) {
            let v = get(p, de, emb::E0, at).expect("inside");
            let mut j = Journal::default();
            put(p, &mut j, de, emb::E0, at, Gl(v.0 + 1));
            let change = format!("the embedding's output + 1 at index {at}, where the residual after block 0's attention is not clamped");
            witness_case(p, rd, "embedding", change, ZERO_ROUND_MSG, SUMCHECK, j, true);
        }
    }
    // The embedding's multiplier of an input token one more at one element, the rounding's cells following it
    // where its result does not change: the embedding's zero-check holds, and its product (the multiplier of the
    // input token, from the one-hot of the claim's tokens) must refuse it.
    {
        let tokens = p.tokens();
        let (de, y2) = (p.tm.at.embed, p.tm.at.y2);
        let k = im.w.emb_k;
        let half = if k == 0 { 0 } else { 1i128 << (k - 1) };
        let rs = |v: i128| (v + half) >> k;
        let found = (0..tokens.len()).find_map(|t| {
            let tok = tokens[t] as usize;
            let m = im.w.emb_m[tok] as i128;
            (0..s.d).find_map(|jj| {
                let hc = (im.w.head_w[tok * s.d + jj] as i8 as i128) * im.w.emb_c[jj] as i128;
                (rs(hc * (m + 1)) == rs(hc * m)).then_some((t, jj, hc * (m + 1)))
            })
        });
        if let Some((t, jj, expr)) = found {
            let mut j = Journal::default();
            let at = jj + (t << dl);
            let v = p.y.seg(y2)[at];
            put_y(p, &mut j, y2, at, v.add(Gl::ONE));
            let z = (expr + half + (1i128 << 63)) as u64;
            for (c, v) in split(z, k).iter().enumerate() {
                put(p, &mut j, de, emb::U + c, at, Gl(*v));
            }
            let change = format!("the embedding's multiplier of the token at position {t} + 1 at element {jj}, the rounding's cells following it");
            witness_case(p, rd, "token's multiplier", change, PRODUCT_ROUND_MSG, SUMCHECK, j, true);
        }
    }
    // An attention weight one more than its row gives it.
    {
        let at = score_at(0, tn - 1, 0);
        let (p0, p1) = (get(p, dm0[bd::SCORES], scores::P0, at), get(p, dm0[bd::SCORES], scores::P1, at));
        if let (Some(p0), Some(p1)) = (p0, p1) {
            if p0.0 < 0xFFFF && p1.0 == 0 {
                let mut j = Journal::default();
                put(p, &mut j, dm0[bd::SCORES], scores::P0, at, Gl(p0.0 + 1));
                let change = format!("the attention weight of position 0 in row {} of head 0 of block 0 + 1", tn - 1);
                witness_case(p, rd, "weight", change, ZERO_ROUND_MSG, SUMCHECK, j, true);
            }
        }
    }
    // A weight for a later position: row 0 attends to position 1.
    if lt >= 1 {
        let at = score_at(1, 0, 0);
        if get(p, dm0[bd::SCORES], scores::P0, at).is_some() {
            let mut j = Journal::default();
            put(p, &mut j, dm0[bd::SCORES], scores::P0, at, Gl(1));
            let change = "an attention weight of 1 from row 0 to position 1 of head 0 of block 0".to_string();
            witness_case(p, rd, "later", change, ZERO_ROUND_MSG, SUMCHECK, j, true);
        }
    }
    // The residual after attention, one more at one element.
    {
        let dd = dm0[bd::R1];
        let n = 1usize << p.tm.circuit.domains[dd].n;
        if let Some(at) = (0..n).find(|&at| get(p, dd, resid::E0, at).is_some_and(|v| v.0 < 0xFFFF) && unclamped(p, dm0[bd::R2], at)) {
            let v = get(p, dd, resid::E0, at).expect("inside");
            let mut j = Journal::default();
            put(p, &mut j, dd, resid::E0, at, Gl(v.0 + 1));
            let change = format!("the residual after block 0's attention + 1 at index {at}, where the residual after its MLP is not clamped");
            witness_case(p, rd, "residual", change, ZERO_ROUND_MSG, SUMCHECK, j, true);
        }
    }
    // A query's product one more, its rounding's cells following it where its result does not change: the
    // zero-check holds and the product's sumcheck must refuse it.
    {
        let dq = dm0[bd::Q];
        let yq = p.tm.at.bprod[0][prod::Q];
        let layer = &im.w.layers[0];
        let found = (0..tn << dl).find_map(|at| {
            let (jj, t) = (at & ((1 << dl) - 1), at >> dl);
            if jj >= s.d {
                return None;
            }
            let y = p.y.seg(yq)[at].to_i64();
            let m = layer.attn_m[jj] as i64;
            let sn = get(p, dm0[bd::LN1R], qrow::SN, t).expect("inside").0 as u32;
            let rs = |v: i64| -> i64 {
                if sn == 0 {
                    v
                } else {
                    (v + (1i64 << (sn - 1))) >> sn
                }
            };
            (m != 0 && rs((y + 1) * m) == rs(y * m)).then_some((at, y, m, sn))
        });
        if let Some((at, y, m, sn)) = found {
            let mut j = Journal::default();
            put_y(p, &mut j, yq, at, Gl::from_i64(y + 1));
            let half = if sn == 0 { 0 } else { 1i128 << (sn - 1) };
            let z = ((y + 1) as i128 * m as i128 + half + (1i128 << 63)) as u64;
            for (k, v) in split(z, sn).iter().enumerate() {
                put(p, &mut j, dq, qkv::U + k, at, Gl(*v));
            }
            let change = format!("the queries' product of block 0 (SPEC-0003's product 1) + 1 at index {at}, the rounding's cells following it");
            witness_case(p, rd, "product output", change, PRODUCT_ROUND_MSG, SUMCHECK, j, true);
        }
    }
    // LayerNorm's output, the activation of the queries, keys and values, one more at one element (within its
    // range).
    {
        let dd = dm0[bd::LN1];
        let amax = s.block(lt, 0).amax_d() as u64;
        let n = 1usize << p.tm.circuit.domains[dd].n;
        if let Some(at) = (0..n).find(|&at| get(p, dd, ln::CELL, at).is_some_and(|v| v.0 > 0 && v.0 + 1 < amax)) {
            let v = get(p, dd, ln::CELL, at).expect("inside");
            let mut j = Journal::default();
            put(p, &mut j, dd, ln::CELL, at, Gl(v.0 + 1));
            witness_case(p, rd, "LayerNorm", format!("the first LayerNorm's output of block 0 + 1 at index {at}"), ZERO_ROUND_MSG, SUMCHECK, j, true);
        }
    }
    // The shift of the first row of the first LayerNorm's Quantise one more, with its row of the small table
    // and its limit following it.
    {
        let dr = dm0[bd::LN1R];
        let sv = get(p, dr, qrow::S, 0).expect("inside").0;
        if sv < S_MAX {
            let mut j = Journal::default();
            put(p, &mut j, dr, qrow::S, 0, Gl(sv + 1));
            for (k, v) in shift_row(sv as u32 + 1).iter().enumerate() {
                put(p, &mut j, dr, qrow::G + k, 0, Gl(*v));
            }
            put(p, &mut j, dr, qrow::LIM, 0, Gl(S_MAX - sv - 1));
            let change = format!("the shift of row 0 of block 0's first LayerNorm's Quantise {sv} -> {}, its row of the small table and its limit following it", sv + 1);
            witness_case(p, rd, "shift", change, BALANCE_MSG, MODEL, j, true);
        }
    }
    // A value of GELU one more where it is looked up in GELU's table: the lookup names no row.
    {
        let dd = dm0[bd::MLP];
        let n = 1usize << p.tm.circuit.domains[dd].n;
        if let Some(at) = (0..n).find(|&at| get(p, dd, mlp::BR, at).is_some_and(|v| v.0 == 0) && get(p, dd, mlp::GV, at).is_some()) {
            let v = get(p, dd, mlp::GV, at).expect("inside");
            let mut j = Journal::default();
            put(p, &mut j, dd, mlp::GV, at, v.add(Gl::ONE));
            let change = format!("GELU's value + 1 at index {at} of block 0's MLP, where it is looked up in GELU's table");
            witness_case(p, rd, "GELU's lookup", change, BALANCE_MSG, MODEL, j, true);
        }
    }
    // A cell of 2^16 or more, the value it is part of unchanged: in the rounding of the queries' product, a cell
    // of 16 bits takes 2^16 from the cell above it (as milestone M17's case: the cells of 16 bits are those the
    // shift does not cut).
    {
        let dq = dm0[bd::Q];
        let lower = |p: &Prepared, t: usize| if get(p, dm0[bd::LN1R], qrow::SN, t).expect("inside").0 >> 4 <= 1 { 3 } else { 2 };
        let found = (0..tn << dl).find(|&at| {
            let t = at >> dl;
            (at & ((1 << dl) - 1)) < s.d && get(p, dq, qkv::U + lower(p, t) + 1, at).is_some_and(|v| v.0 > 0)
        });
        if let Some(at) = found {
            let l = lower(p, at >> dl);
            let (lo, hi) = (get(p, dq, qkv::U + l, at).expect("inside"), get(p, dq, qkv::U + l + 1, at).expect("inside"));
            let mut j = Journal::default();
            put(p, &mut j, dq, qkv::U + l, at, Gl(lo.0 + (1 << 16)));
            put(p, &mut j, dq, qkv::U + l + 1, at, Gl(hi.0 - 1));
            let change = format!("a cell of block 0's queries' rounding + 2^16 at index {at}, the cell above it - 1: the value is unchanged and the cell is 2^16 or more");
            witness_case(p, rd, "range", change, BALANCE_MSG, MODEL, j, true);
        }
    }
    // The residual after the last block's MLP, one more at its first element.
    {
        let dd = p.tm.at.blocks[s.n_layer - 1][bd::R2];
        if let Some(v) = get(p, dd, resid::E0, 0).filter(|v| v.0 < 0xFFFF) {
            let mut j = Journal::default();
            put(p, &mut j, dd, resid::E0, 0, Gl(v.0 + 1));
            let change = format!("the residual after block {}'s MLP + 1 at its first element", s.n_layer - 1);
            witness_case(p, rd, "last block", change, ZERO_ROUND_MSG, SUMCHECK, j, true);
        }
    }
    // A logit one more, its difference to the row's largest following it.
    {
        let dd = p.tm.at.logits;
        let want = p.reply[0] as usize;
        let found = (0..s.vocab).find(|&k| {
            k != want && get(p, dd, logits::E0, k).is_some_and(|v| v.0 < 0xFFFF) && {
                let d = get(p, dd, logits::D0, k).expect("inside").0 + (get(p, dd, logits::D1, k).expect("inside").0 << 16);
                d >= 1
            }
        });
        if let Some(k) = found {
            let e0 = get(p, dd, logits::E0, k).expect("inside");
            let dv = get(p, dd, logits::D0, k).expect("inside").0 + (get(p, dd, logits::D1, k).expect("inside").0 << 16) - 1;
            let mut j = Journal::default();
            put(p, &mut j, dd, logits::E0, k, Gl(e0.0 + 1));
            put(p, &mut j, dd, logits::D0, k, Gl(dv & 0xFFFF));
            put(p, &mut j, dd, logits::D1, k, Gl(dv >> 16));
            let change = format!("the logit of token {k} before the first reply token + 1, its difference to the largest following it");
            witness_case(p, rd, "logit", change, ZERO_ROUND_MSG, SUMCHECK, j, true);
        }
    }
    // Another last reply token, in the claim and the proof: the claimed token's logit as the largest of its row,
    // and each difference to it in its two cells as the field holds it. Where the claimed token's logit is not
    // the largest, a difference is negative, and its high cell is 2^16 or more.
    {
        let dd = p.tm.at.logits;
        let rn = p.reply.len();
        let t = rn - 1;
        let old = p.reply[t];
        let c = (old + 1) % vocab;
        let two31 = 1i64 << 31;
        let row: Vec<i64> = p.logits[t * s.vocab..(t + 1) * s.vocab].iter().map(|&x| x as i64 + two31).collect();
        let e = |k: usize| row[k];
        let top = e(c as usize);
        let mut j = Journal { reply: Some(p.reply.clone()), ..Journal::default() };
        p.reply[t] = c;
        let ytop = p.tm.at.top;
        for k in 0..1usize << vl {
            put_y(p, &mut j, ytop, k + (t << vl), Gl::from_i64(top));
        }
        for k in 0..s.vocab {
            let dv = Gl::from_i64(top - e(k) - (k < c as usize) as i64).0;
            put(p, &mut j, dd, logits::D0, k + (t << vl), Gl(dv & 0xFFFF));
            put(p, &mut j, dd, logits::D1, k + (t << vl), Gl(dv >> 16));
        }
        let change = format!("the last reply token {old} -> {c} in the claim and the proof, its logit taken as the largest of its row");
        witness_case(p, rd, "reply", change, BALANCE_MSG, MODEL, j, true);
    }
    // A value of GELU that no lookup uses, changed in the prover's values of R but not in R.
    {
        let counts = p.tm.counts[Table::Gelu as usize];
        let seg = p.tm.circuit.ccols[counts].boxes[0].seg;
        if let Some(y) = p.cells.seg(seg).iter().position(|c| c.0 == 0) {
            let (s_, k) = rd.locs[p.tm.w.gelu].find(y).expect("GELU's entry");
            let mut j = Journal::default();
            let cell = &mut rd.laid.seg_mut(s_)[k];
            j.r.push((s_, k, *cell));
            *cell = cell.add(Gl::ONE);
            let change = format!("GELU's entry {y}, which no lookup uses, + 1 in the prover's values of R, not in R");
            witness_case(p, rd, "GELU", change, WEIGHTS_MSGS.row_path, VERIFIER, j, false);
        }
    }
    // An exception's value one more in the table of exceptions.
    if p.exceptions > 0 {
        let col = p.tm.cols[p.tm.at.exc][0];
        let (sg, k) = spot(p, col, 0).expect("the first exception");
        let v = p.cells.seg(sg)[k];
        if v.0 < 0xFFFF {
            let mut j = Journal::default();
            put_col(p, &mut j, col, 0, Gl(v.0 + 1));
            witness_case(p, rd, "exception", "the first exception's value + 1 in the table of exceptions".into(), BALANCE_MSG, MODEL, j, false);
        }
    }
    // A use of a row of the table of ranges counted once more.
    {
        let col = p.tm.counts[Table::Range as usize];
        let seg = p.tm.circuit.ccols[col].boxes[0].seg;
        let y = p.cells.seg(seg).iter().position(|v| v.0 > 0).expect("a used row");
        let v = p.cells.seg(seg)[y];
        let mut j = Journal::default();
        put_col(p, &mut j, col, y, Gl(v.0 + 1));
        witness_case(p, rd, "count", format!("the count of row {y} of the table of ranges + 1"), BALANCE_MSG, MODEL, j, false);
    }
    out
}
