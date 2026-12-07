//! Every check of the verifier is made to fire, natively, with the stand-in permutation, on synthetic
//! weights of the slice's shape: a change to an honest proof is made for each, and it must be refused with
//! that check's message. Then single words of the proof are moved by 1, and none may be accepted.
//!
//! The tamper cases of the exit test (crates/tensor-host, `tensor tamper`) stop at ten of the verifier's
//! messages; this test holds the others too, so that a check cannot be removed without a test failing.
//! A refused change shows that this change was refused, and nothing about changes that were not tried.
use std::panic::{catch_unwind, AssertUnwindSafe};

use tensor_prove::prover::{prove, Params, Proof, WeightsCommitment};
use tensor_prove::synthetic::{input, weights};
use tensor_prove::witness::Witness;
use tensor_verify::field::G;
use tensor_verify::layout::*;
use tensor_verify::reader::{AFTER, ENDS_EARLY, NOT_CANONICAL};
use tensor_verify::sponge::stand_in::TestPerm;
use tensor_verify::sponge::Q;
use tensor_verify::verifier::{self, verify, Stage, REQUEST_MSGS, WEIGHTS_MSGS};

fn message(f: impl FnOnce()) -> Option<String> {
    let err = catch_unwind(AssertUnwindSafe(f)).err()?;
    Some(match err.downcast::<String>() {
        Ok(s) => *s,
        Err(e) => e.downcast::<&str>().map(|s| s.to_string()).unwrap_or_default(),
    })
}

fn refused(r: &[u32; 8], words: &[u64], tail: usize) -> Option<String> {
    message(|| {
        verify::<TestPerm>(r, words, tail, Stage::Full);
    })
}

/// The places of the proof's parts, counted from the layout alone and held to the prover's marks.
struct Places {
    roots: usize,
    linear: usize,
    n_linear: usize,
    zero: usize,
    n_u: usize,
    upoint: usize,
    n_upoint: usize,
    product: usize,
    stars: usize,
    /// For the request and for R: the batching's rounds, its value, the opening's rounds, the constant,
    /// the first query, the words of a query, the variables, the height and the columns.
    openings: [Opening; 2],
}

#[derive(Clone, Copy)]
struct Opening {
    batch: usize,
    y: usize,
    rounds: usize,
    constant: usize,
    queries: usize,
    query_words: usize,
    n: usize,
    h: usize,
    cols: usize,
}

fn places(proof: &Proof, log_t: u32, log_e: u32) -> Places {
    let insts = instances();
    let sizes: Vec<u32> = insts.iter().map(|i| i.size_log(log_t, log_e)).collect();
    let roots = 9usize;
    let mut at = roots + 4 * insts.len();
    for k in 0..*sizes.iter().max().unwrap() {
        at += k as usize * 8;
        assert_eq!(at, proof.at(&format!("gkr.layer{k}.values")));
        at += sizes.iter().filter(|&&s| s > k).count() * 8;
    }
    assert_eq!(at, proof.at("linear.values"));
    let linear = at;
    let n_linear = 1 + p::COLUMNS + e::COLUMNS + 4;
    at += 2 * n_linear;
    assert_eq!(at, proof.at("zero.round0"));
    let (zero, n_u) = (at, (log_t + F_LOG) as usize);
    at += n_u * 12;
    let (upoint, n_upoint) = (at, u::COLUMNS + 3 + (p::COLUMNS - 1));
    at += 2 * n_upoint;
    let product = at;
    at += D_LOG as usize * 6;
    let stars = at;
    at += 4;
    let (lay, wl) = (request_layout(log_t, log_e), weights_layout());
    // The variables, the height and the columns of the two committed vectors.
    let shapes = [(lay.n as usize, lay.h as usize, lay.cols), (wl.n as usize, wl.h as usize, wl.cols)];
    let batches: Vec<(usize, usize)> = shapes
        .iter()
        .map(|&(n, _, _)| {
            let batch = at;
            at += n * 6;
            let y = at;
            at += 2;
            (batch, y)
        })
        .collect();
    let query_words = |h: usize, cols: usize| 2 * cols + 4 * h + (1..h).map(|k| 4 + 4 * (h - k)).sum::<usize>();
    let mut openings = Vec::new();
    for (name, (n, h, cols), (batch, y)) in [("request", shapes[0], batches[0]), ("weights", shapes[1], batches[1])] {
        let rounds = at;
        at += h * 6 + (h - 1) * 4;
        let constant = at;
        at += 2;
        assert_eq!(at, proof.at(&format!("open.{name}.query0.row")));
        let queries = at;
        at += QUERIES * query_words(h, cols);
        openings.push(Opening { batch, y, rounds, constant, queries, query_words: query_words(h, cols), n, h, cols });
    }
    assert_eq!(at, proof.at("end"));
    assert_eq!(at, proof.words.len());
    let openings = [openings[0], openings[1]];
    Places { roots, linear, n_linear, zero, n_u, upoint, n_upoint, product, stars, openings }
}

#[test]
fn every_check_of_the_verifier_fires_and_no_moved_word_is_accepted() {
    let w = weights(1);
    let wc = WeightsCommitment::new::<TestPerm>(&w);
    let r = wc.root();
    let inp = input(2, 1);
    let mut wit = Witness::new(&inp, &w);
    wit.derive();
    assert!(wit.missing.is_empty());
    let proof: Proof = prove::<TestPerm>(&r, &wc, &w, &wit, &wit, &Params::default());
    let v = verify::<TestPerm>(&r, &proof.words, 0, Stage::Full).expect("a full run");
    let pl = places(&proof, v.log_t, v.log_e);
    let insts = instances();

    // The hundreds of panics below are the verifier's refusals: they are compared, not printed.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));

    let with = |i: usize, value: u64| {
        let mut words = proof.words.clone();
        words[i] = value;
        refused(&r, &words, 0)
    };
    let moved = |i: usize| with(i, (proof.words[i] + 1) % G);
    let low_half = |i: usize| with(i, (proof.words[i] & !0xFFFF_FFFF) | Q as u64);
    let high_half = |i: usize| with(i, (proof.words[i] & 0xFFFF_FFFF) | (Q as u64) << 32);
    let mut named: Vec<(String, Option<String>, &'static str)> = Vec::new();
    let mut expect = |what: String, got: Option<String>, want: &'static str| named.push((what, got, want));

    // The header.
    expect("the version 2".into(), with(0, 2), verifier::VERSION_MSG);
    expect("the version 0".into(), with(0, 0), verifier::VERSION_MSG);
    expect("log_t 11".into(), with(1, 11), verifier::SIZES_MSG);
    expect("log_t 2^32 + 1".into(), with(1, (1 << 32) + 1), verifier::SIZES_MSG);
    expect("log_e 21".into(), with(2, 21), verifier::SIZES_MSG);
    expect("202 queries".into(), with(3, 202), verifier::QUERIES_MSG);
    expect("204 queries".into(), with(3, 204), verifier::QUERIES_MSG);
    expect("FC_K 30".into(), with(4, 30), verifier::K_MSG);
    expect("FC_K 63".into(), with(4, 63), verifier::K_MSG);
    expect("FC_K 2^32 + 40".into(), with(4, (1 << 32) + 40), verifier::K_MSG);

    // The lookup argument's roots: a denominator of zero, then each of the four tables out of balance.
    let root_of = |want: Inst| pl.roots + 4 * insts.iter().position(|i| *i == want).unwrap();
    {
        let mut words = proof.words.clone();
        let q = root_of(Inst::URange(u::LO)) + 2;
        words[q] = 0;
        words[q + 1] = 0;
        expect("a root's denominator 0".into(), refused(&r, &words, 0), verifier::DENOMINATOR_MSG);
    }
    for (what, inst, table) in [
        ("a range lookup", Inst::URange(u::LO), 0),
        ("the lookup in GELU", Inst::UGelu, 1),
        ("the table GELU", Inst::GeluTable, 1),
        ("the clamp's exception", Inst::UClampExc, 2),
        ("the table of exceptions", Inst::ExcTable, 2),
        ("the lookup of the shift", Inst::PShift, 3),
        ("the table of shifts", Inst::ShiftTable, 3),
    ] {
        expect(format!("a root's numerator, {what}"), moved(root_of(inst)), TABLE_NAMES[table]);
    }

    // The leaves of the lookup argument against the committed values; the zero-check; the product.
    for i in 0..2 * pl.n_linear {
        expect(format!("word {i} of the linear values"), moved(pl.linear + i), verifier::LEAF_MSG);
    }
    expect("the zero-check's last round".into(), moved(pl.zero + (pl.n_u - 1) * 12 + 10), verifier::ZERO_MSG);
    for i in 0..2 * pl.n_upoint {
        expect(format!("word {i} of the values at the zero-check's point"), moved(pl.upoint + i), verifier::ZERO_MSG);
    }
    let last = D_LOG as usize - 1;
    expect("round 3 of the product".into(), moved(pl.product + 3 * 6 + 4), verifier::PRODUCT_ROUND_MSG);
    expect("the product's last round".into(), moved(pl.product + last * 6 + 4), verifier::PRODUCT_MSG);
    expect("a*".into(), moved(pl.stars), verifier::PRODUCT_MSG);
    expect("w*".into(), moved(pl.stars + 2), verifier::PRODUCT_MSG);

    // The two batchings and the two openings.
    for (name, o, m) in [("the request", pl.openings[0], &REQUEST_MSGS), ("R", pl.openings[1], &WEIGHTS_MSGS)] {
        let (q0, pair) = (o.queries, o.queries + 2 * o.cols + 4 * o.h);
        expect(format!("{name}: the batching's round 0"), moved(o.batch + 4), m.batch_round);
        expect(format!("{name}: the batching's last round"), moved(o.batch + (o.n - 1) * 6 + 4), m.batch);
        expect(format!("{name}: the batched value"), moved(o.y), m.batch);
        expect(format!("{name}: the opening's round 0"), moved(o.rounds + 4), m.round);
        expect(format!("{name}: the opening's last round"), moved(o.rounds + (o.h - 1) * 10 + 4), m.last);
        expect(format!("{name}: the constant"), moved(o.constant), m.last);
        expect(format!("{name}: the first folded root"), moved(o.rounds + 6), m.round);
        expect(format!("{name}: the last folded root"), moved(o.rounds + (o.h - 2) * 10 + 6), m.last);
        expect(format!("{name}: query 0, its first row"), moved(q0), m.row_path);
        expect(format!("{name}: query 0, its second row"), moved(q0 + o.cols), m.row_path);
        expect(format!("{name}: query 0, the row path's last sibling"), moved(pair - 1), m.row_path);
        expect(format!("{name}: query 0, the first pair's first value"), moved(pair), m.pair_path);
        expect(format!("{name}: query 0, the first pair's second value"), moved(pair + 2), m.pair_path);
        expect(format!("{name}: query 0, a sibling of the first pair"), moved(pair + 4), m.pair_path);
        // Values that are not below their modulus.
        expect(format!("{name}: the batched value g"), with(o.y, G), NOT_CANONICAL);
        expect(format!("{name}: the constant 2^64 - 1"), with(o.constant + 1, u64::MAX), NOT_CANONICAL);
        expect(format!("{name}: an element of a row g"), with(q0, G), NOT_CANONICAL);
        expect(format!("{name}: an element of a pair g"), with(pair + 1, G), NOT_CANONICAL);
        expect(format!("{name}: a folded root's low half q"), low_half(o.rounds + 6), NOT_CANONICAL);
        expect(format!("{name}: a sibling's high half q"), high_half(q0 + 2 * o.cols), NOT_CANONICAL);
    }
    expect("the root C's low half q".into(), low_half(5), NOT_CANONICAL);
    expect("a lookup root g".into(), with(pl.roots, G), NOT_CANONICAL);
    expect("a value of the zero-check g".into(), with(pl.zero + 3, G), NOT_CANONICAL);

    // The end of the proof.
    let len = proof.words.len();
    for cut in [1usize, 2, 5, pl.openings[1].query_words, len - 9, len - pl.openings[0].queries, len] {
        let got = refused(&r, &proof.words[..len - cut], 0);
        expect(format!("the proof without its last {cut} words"), got, ENDS_EARLY);
    }
    for tail in 1..8usize {
        expect(format!("{tail} bytes after the proof"), refused(&r, &proof.words, tail), AFTER);
    }
    {
        let mut words = proof.words.clone();
        words.push(0);
        expect("one word after the proof".into(), refused(&r, &words, 0), AFTER);
    }

    // A folded codeword that is not the fold of the one before it, in a tree of its own
    // (`Params::shown`): first every element of the first one, then elements of the last committed one,
    // which has four. Both of the opening's fold checks are reached.
    let shown = |k: u32, mask: u64| {
        let bad = prove::<TestPerm>(&r, &wc, &w, &wit, &wit, &Params { shown: Some((k, mask)), ..Params::default() });
        refused(&r, &bad.words, 0)
    };
    expect("the first folded codeword, every element moved".into(), shown(0, u64::MAX), REQUEST_MSGS.fold);
    let h = pl.openings[0].h as u32;
    let lasts: Vec<Option<String>> = [1u64, 4, 2, 8, 3, 12].iter().map(|&mask| shown(h - 2, mask)).collect();

    // Single words moved by 1: one in five of the words before the request's queries and of R's opening
    // before its queries, one in seven of the first and of the last query of each opening, and 300 of the
    // other queries' words.
    let (c, rr) = (pl.openings[0], pl.openings[1]);
    let mut tried: Vec<usize> = (0..c.queries).step_by(5).collect();
    tried.extend((rr.rounds..rr.queries).step_by(5));
    for o in [c, rr] {
        tried.extend((o.queries..o.queries + o.query_words).step_by(7));
        tried.extend((o.queries + (QUERIES - 1) * o.query_words..o.queries + QUERIES * o.query_words).step_by(7));
    }
    let mut s = 0x1234_5678u64;
    for _ in 0..300 {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        tried.push(c.queries + (s >> 11) as usize % (len - c.queries));
    }
    let accepted: Vec<usize> = tried.iter().copied().filter(|&i| moved(i).is_none()).collect();

    std::panic::set_hook(hook);
    for (what, got, want) in &named {
        assert_eq!(got.as_deref(), Some(*want), "{what}");
    }
    assert!(named.len() > 150, "{} named changes", named.len());
    for (mask, got) in [1u64, 4, 2, 8, 3, 12].iter().zip(&lasts) {
        let m = got.as_deref();
        assert!(m == Some(REQUEST_MSGS.fold) || m == Some(REQUEST_MSGS.last_fold), "mask {mask}: {got:?}");
    }
    assert!(lasts.iter().any(|m| m.as_deref() == Some(REQUEST_MSGS.last_fold)), "the last fold's check is not reached");
    assert!(lasts.iter().any(|m| m.as_deref() == Some(REQUEST_MSGS.fold)), "the fold's check is not reached again");
    assert!(accepted.is_empty(), "words moved by 1 and accepted: {:?}", &accepted[..accepted.len().min(20)]);
    // A run that stops early gives nothing, at every stage.
    for stop in 1..=6u32 {
        assert!(verify::<TestPerm>(&r, &proof.words, 0, Stage::from_u32(stop)).is_none());
    }
}
