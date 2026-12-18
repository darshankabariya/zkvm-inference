//! Milestone M36: GPT-2's witness made by a table's functions, a part at a time (`tensor_card::witness`), against the
//! CPU's (`tensor_model_prove::witness::prepare`), value for value: every segment of every block's cells, every
//! product's output and the residual stream after every part, on the synthetic models, on GPT-2 124M's 16 + 16 tokens
//! where its integer weights are, and on its 512 + 512 when asked (`--ignored`: it maps a file of 31 GB). The host's
//! table always, the card's too under the feature `cuda`. Since milestone M38 each part also with its cells held at
//! their classes by form (`Blocks::by_form`): every segment of its class's code, every value the CPU's. No security
//! claim.
//!
//! Since milestone M39 the same of Llama 3's form of the rotated template (`tensor_card::lwitness`), against the CPU's
//! (`tensor_model_prove::rotary::prepare_llama_in`): on the three synthetic models of Llama 3's form, on Llama 3.2
//! 1B's 16 + 16 tokens where its integer weights are, and on its 512 + 512 when asked.
use intgpt2_model::{greedy, Direct, Model};
use intllama3_model::{greedy as llama3_greedy, Model as LModel};
use tensor_card::engine::{CardEngine, Lay};
use tensor_card::lwitness::{LBlocks, LTables};
use tensor_card::witness::{Blocks, Maker, Part};
use tensor_card::Table;
use tensor_model::circuit::Circuit;
use tensor_model::desc::{gpt2_text, rotary_text};
use tensor_model::gpt2::{model, Dims, SEMANTICS};
use tensor_model::kinds::Kind;
use tensor_model::rotary::{model as rmodel, Form, Model as RModel, Sizes as RSizes};
use tensor_model_prove::rotary::{owners as rowners, prepare_llama_in, RW};
use tensor_model_prove::widths::{classes, Classes};
use tensor_model_prove::witness::{host_segments, owners, prepare_in, prepare_with, sizes_of, Prepared, RData, Statement};

fn tables() -> Vec<(&'static str, &'static Table)> {
    tensor_card::host_poison(true);
    #[allow(unused_mut)]
    let mut t = vec![("host", tensor_card::host())];
    #[cfg(feature = "cuda")]
    t.push(("card", tensor_card::card()));
    t
}

/// The tests that use a card's table take turns (tests/engine.rs).
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn turn() -> std::sync::MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn root() -> String {
    format!("{}/../..", env!("CARGO_MANIFEST_DIR"))
}

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/tests/fixtures/{name}", root())).expect("a fixture")
}

fn desc_of(im: &Model) -> Vec<u8> {
    gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).into_bytes()
}

/// Tokens below `vocab` from a fixed sequence.
fn tokens(n: usize, vocab: usize) -> Vec<u32> {
    let mut x = 7u64;
    (0..n)
        .map(|_| {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((x >> 33) % vocab as u64) as u32
        })
        .collect()
}

/// Every part made with `t` is the CPU's witness `p`, its cells held by value or, with `form`, at their classes
/// (milestone M38); then each block made again by a maker of blocks again (`Blocks::again`, the setting N of M38),
/// from its weights and the stream before it, after every other part, is the same, cell for cell, at the same
/// classes. Returns the segments and the outputs of the first making compared.
fn same_parts(name: &str, t: &'static Table, im: &Model, p: &Prepared, form: bool) -> (usize, usize) {
    let dims = Dims { log_e: 0, ..p.tm.dims() };
    let tm = model(sizes_of(&im.w.cfg).expect("sizes"), dims);
    let circ = &tm.circuit;
    let cl = classes(&tm);
    let blocks = if form { Blocks::new(t, &tm, im).by_form(&cl) } else { Blocks::new(t, &tm, im) };
    let owner = owners(&tm, blocks.parts());
    let mut counted = (0, 0);
    let hold = |k: usize, part: &Part, again: bool, counted: &mut (usize, usize)| {
        let what = format!("the {name}'s table, part {k}{}", if again { ", made again" } else { "" });
        let mut got: Vec<usize> = part.cells.iter().map(|c| c.0).collect();
        got.sort_unstable();
        let want: Vec<usize> = (0..owner.len()).filter(|&s| owner[s] == Some(k)).collect();
        assert_eq!(got, want, "{what}: its segments");
        for (s, c) in &part.cells {
            let want = p.cells.seg(*s);
            if form {
                assert_eq!(c.code(), cl.segs[*s].code(), "{what}: {} held at its class", cl.name(*s));
            }
            let got = c.values(want.len());
            if let Some(i) = (0..want.len()).find(|&i| got[i] != want[i]) {
                panic!("{what}: segment {s} ({}), entry {i} is {} and the CPU's {}", circ.segs[*s].name, got[i].to_i64(), want[i].to_i64());
            }
            counted.0 += 1;
        }
        for (q, c) in &part.ys {
            let want = p.y.seg(*q);
            assert_eq!(c.code(), cl.ys[*q].code(), "{what}: {} made at its class", cl.y_name(*q));
            let got = c.values(want.len());
            if let Some(i) = (0..want.len()).find(|&i| got[i] != want[i]) {
                panic!("{what}: product {q}'s output, entry {i} is {} and the CPU's {}", got[i].to_i64(), want[i].to_i64());
            }
            counted.1 += 1;
        }
        p.cells.release();
        p.y.release();
    };
    let (part, mut x) = blocks.embedding(&p.tokens()).expect("the embedding holds");
    hold(0, &part, false, &mut counted);
    drop(part);
    // Each block's weights and the residual stream before it, kept to make the block again.
    let mut before = Vec::with_capacity(tm.sizes.n_layer);
    for l in 0..tm.sizes.n_layer {
        let w = blocks.layer(l);
        let (part, next) = blocks.block_with(l, &w, &x).expect("the block holds");
        hold(1 + l, &part, false, &mut counted);
        before.push((w, std::mem::replace(&mut x, next)));
    }
    let (part, logits) = blocks.head(&x, &p.reply).expect("the head holds");
    hold(1 + tm.sizes.n_layer, &part, false, &mut counted);
    drop(part);
    assert!(logits == p.logits, "the {name}'s table: the logits");
    assert_eq!(counted.1, circ.products.len(), "every product's output");
    assert_eq!(counted.0, owner.iter().flatten().count(), "every segment a part writes");
    // Milestone M38's setting N: each block made again, the last first, by a maker that holds no weights of the model.
    let again = Blocks::again(t, &tm, im.w.cfg.ln_eps, &im.w.exp, &im.w.gelu);
    let again = if form { again.by_form(&cl) } else { again };
    let mut remade = (0, 0);
    for (l, (w, x)) in before.iter().enumerate().rev() {
        let (part, _) = again.block_with(l, w, x).expect("the block made again holds");
        hold(1 + l, &part, true, &mut remade);
    }
    let blocks_segs = owner.iter().filter(|o| o.is_some_and(|k| k >= 1 && k <= tm.sizes.n_layer)).count();
    assert_eq!(remade.0, blocks_segs, "every segment of every block, made again");
    counted
}

fn request(text: &str) -> (Vec<u32>, Vec<u32>) {
    let ids = |key: &str| -> Vec<u32> {
        let line = text.lines().find(|l| l.split_whitespace().next() == Some(key)).unwrap_or_else(|| panic!("a line {key}"));
        line.split_whitespace().skip(1).map(|s| s.parse().expect("a token id")).collect()
    };
    (ids("prompt"), ids("reply"))
}

#[test]
fn every_part_is_the_cpus_on_the_synthetic_models() {
    let _turn = turn();
    for (file, p, r) in [("synth-a.bin", 4, 4), ("synth-a.bin", 3, 1), ("synth-b.bin", 8, 8), ("synth-b.bin", 1, 1), ("synth-b.bin", 12, 4)] {
        let bytes = fixture(file);
        let im = Model::new(&bytes).expect("a valid fixture");
        let rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R");
        let prompt = tokens(p, im.w.cfg.vocab);
        let reply = greedy(&im, &prompt, r, &mut Direct).expect("the greedy reply");
        let cpu = prepare_in(&im, &rd, &prompt, &reply, None).expect("the witness holds");
        assert_eq!(cpu.tm.semantics(), SEMANTICS);
        for (name, t) in tables() {
            for form in [false, true] {
                println!("the {name}'s table: {file}, {p} + {r} tokens, by form {form}");
                same_parts(name, t, &im, &cpu, form);
            }
        }
    }
}

/// The store an engine's witness gives holds what `host_segments` says and nothing else, and reading the rest panics.
#[test]
fn the_host_holds_what_it_reads_and_no_zeros_for_the_rest() {
    let _turn = turn();
    let bytes = fixture("synth-b.bin");
    let im = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R");
    let prompt = tokens(8, im.w.cfg.vocab);
    let reply = greedy(&im, &prompt, 8, &mut Direct).expect("the greedy reply");
    let mut eng = CardEngine::with(tensor_card::host(), Lay::Card).witness_on_table();
    let p = prepare_with(&im, &rd, &prompt, &reply, None, &mut eng).expect("the witness holds");
    assert!(eng.made_witness() && eng.refused.is_none());
    let here = host_segments(p.tm.circuit(), 1 << 12, true);
    let absent: Vec<usize> = (0..p.cells.len()).filter(|&s| !p.cells.is_here(s)).collect();
    assert!((0..p.cells.len()).all(|s| !here[s] || p.cells.is_here(s)), "what the host reads is there");
    if let Some(&s) = absent.first() {
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| p.cells.seg(s).len())).is_err(), "a segment that is not there is not read as zeros");
    }
    assert!(!p.y.is_here(0), "the products' outputs are the engine's");
}

/// A reply that is not the model's is given back to the CPU's witness, which says what is wrong with it.
#[test]
fn a_wrong_reply_is_the_cpus_to_refuse() {
    let _turn = turn();
    let bytes = fixture("synth-a.bin");
    let im = Model::new(&bytes).expect("a valid fixture");
    let rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R");
    let prompt = tokens(4, im.w.cfg.vocab);
    let mut reply = greedy(&im, &prompt, 4, &mut Direct).expect("the greedy reply");
    reply[3] = (reply[3] + 1) % im.w.cfg.vocab as u32;
    let cpu = prepare_in(&im, &rd, &prompt, &reply, None).err().expect("the CPU's witness refuses it");
    for (_, t) in tables() {
        let mut eng = CardEngine::with(t, Lay::Card).witness_on_table();
        let got = prepare_with(&im, &rd, &prompt, &reply, None, &mut eng).err().expect("refused");
        assert_eq!(got, cpu);
        assert!(!eng.made_witness() && eng.refused.as_deref().is_some_and(|w| w.contains("reply token 3")), "{:?}", eng.refused);
    }
}

fn gpt2(name: &str, dir: Option<&std::path::Path>) {
    let path = format!("{}/out/gpt2-int.bin", root());
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: no {path}");
        return;
    };
    let im = Model::new(&bytes).expect("GPT-2's integer weights");
    let rd = RData::new(&bytes, &im, &desc_of(&im)).expect("R");
    let (prompt, reply) = request(&std::fs::read_to_string(format!("{}/tests/requests/{name}.txt", root())).expect("the request"));
    let cpu = prepare_in(&im, &rd, &prompt, &reply, dir).expect("the witness holds");
    for (name, t) in tables() {
        for form in [false, true] {
            let t0 = std::time::Instant::now();
            let (segs, outs) = same_parts(name, t, &im, &cpu, form);
            println!("the {name}'s table: {} + {} tokens, by form {form}, {segs} segments and {outs} outputs the CPU's, {:.1} s with the comparison", prompt.len(), reply.len(), t0.elapsed().as_secs_f64());
        }
    }
}

#[test]
fn every_part_is_the_cpus_on_gpt2_at_16_and_16() {
    let _turn = turn();
    gpt2("gpt2-16x16", None);
}

#[test]
#[ignore = "maps a file of 31 GB under out/ for the CPU's witness of a full request"]
fn every_part_is_the_cpus_on_gpt2_at_512_and_512() {
    let _turn = turn();
    let dir = std::path::PathBuf::from(format!("{}/out", root()));
    gpt2("gpt2-512x512", Some(&dir));
}

/// Part `k` made with a table is the CPU's witness `p`: its segments those `owner` gives it, each of their values, its
/// products' outputs at their classes (`cl`), its cells at theirs with `form`. Adds the segments and the outputs
/// compared to `counted`.
#[allow(clippy::too_many_arguments)]
fn held<M>(what: &str, k: usize, part: &Part, owner: &[Option<usize>], p: &Prepared<M>, cl: &Classes, circ: &Circuit<Kind>, form: bool,
           counted: &mut (usize, usize)) {
    let mut got: Vec<usize> = part.cells.iter().map(|c| c.0).collect();
    got.sort_unstable();
    let want: Vec<usize> = (0..owner.len()).filter(|&s| owner[s] == Some(k)).collect();
    assert_eq!(got, want, "{what}: its segments");
    // The products' outputs first: a cell made from a wrong output then names the output.
    for (q, c) in &part.ys {
        let want = p.y.seg(*q);
        assert_eq!(c.code(), cl.ys[*q].code(), "{what}: {} made at its class", cl.y_name(*q));
        let got = c.values(want.len());
        if let Some(i) = (0..want.len()).find(|&i| got[i] != want[i]) {
            panic!("{what}: product {q}'s output ({}), entry {i} is {} and the CPU's {}", cl.y_name(*q), got[i].to_i64(), want[i].to_i64());
        }
        counted.1 += 1;
    }
    for (s, c) in &part.cells {
        let want = p.cells.seg(*s);
        if form {
            assert_eq!(c.code(), cl.segs[*s].code(), "{what}: {} held at its class", cl.name(*s));
        }
        let got = c.values(want.len());
        if let Some(i) = (0..want.len()).find(|&i| got[i] != want[i]) {
            panic!("{what}: segment {s} ({}), entry {i} is {} and the CPU's {}", circ.segs[*s].name, got[i].to_i64(), want[i].to_i64());
        }
        counted.0 += 1;
    }
    p.cells.release();
    p.y.release();
}

/// The sizes of a model of Llama 3's form as its weights file gives them (tests/engine.rs).
fn llama3_sizes(lm: &LModel) -> RSizes {
    let c = &lm.w.cfg;
    RSizes {
        n_layer: c.n_layer,
        d: c.n_embd,
        heads: c.n_head,
        kv_heads: c.n_kv_head,
        dh: c.d_head,
        f: c.d_mlp,
        vocab: c.vocab,
        context: c.n_ctx,
        n_exp: c.n_exp,
        gelu_log: c.n_silu.trailing_zeros(),
        window: 0,
        local: 0,
        form: Form::Llama3 { tied: c.tied },
    }
}

/// [`same_parts`] for a model of Llama 3's form (milestone M39): every part made with `t` by `LBlocks` is the CPU's
/// witness `p`, by value or at the classes by form; then each block made again by a maker of blocks again
/// (`LBlocks::again`), from its weights and the stream before it, the last first, is the same.
fn same_lparts(name: &str, t: &'static Table, lm: &LModel, p: &Prepared<RModel>, form: bool) -> (usize, usize) {
    let dims = Dims { log_e: 0, ..p.tm.dims };
    let tm = rmodel(p.tm.sizes, dims);
    let circ = &tm.circuit;
    let cl = classes(&tm);
    let rw = RW::llama3(&lm.w);
    let blocks = LBlocks::new(t, &tm, &rw);
    let blocks = if form { blocks.by_form(&cl) } else { blocks };
    let owner = rowners(&tm, blocks.parts());
    let what = |k: usize, again: bool| format!("the {name}'s table, part {k}{}", if again { ", made again" } else { "" });
    let mut counted = (0, 0);
    let (part, mut x) = blocks.embedding(&p.tokens()).expect("the embedding holds");
    held(&what(0, false), 0, &part, &owner, p, &cl, circ, form, &mut counted);
    drop(part);
    let mut before = Vec::with_capacity(tm.sizes.n_layer);
    for l in 0..tm.sizes.n_layer {
        let w = blocks.layer(l);
        let (part, next) = blocks.block_with(l, &w, &x).expect("the block holds");
        held(&what(1 + l, false), 1 + l, &part, &owner, p, &cl, circ, form, &mut counted);
        before.push((w, std::mem::replace(&mut x, next)));
    }
    let (part, logits) = blocks.head(&x, &p.reply).expect("the head holds");
    held(&what(1 + tm.sizes.n_layer, false), 1 + tm.sizes.n_layer, &part, &owner, p, &cl, circ, form, &mut counted);
    drop(part);
    assert!(logits == p.logits, "the {name}'s table: the logits");
    assert_eq!(counted.1, circ.products.len(), "every product's output");
    assert_eq!(counted.0, owner.iter().flatten().count(), "every segment a part writes");
    let tabs = LTables::new(t, &tm, &rw);
    let again = LBlocks::again(t, &tm, &tabs);
    let again = if form { again.by_form(&cl) } else { again };
    let mut remade = (0, 0);
    for (l, (w, x)) in before.iter().enumerate().rev() {
        let (part, _) = again.block_with(l, w, x).expect("the block made again holds");
        held(&what(1 + l, true), 1 + l, &part, &owner, p, &cl, circ, form, &mut remade);
    }
    let blocks_segs = owner.iter().filter(|o| o.is_some_and(|k| k >= 1 && k <= tm.sizes.n_layer)).count();
    assert_eq!(remade.0, blocks_segs, "every segment of every block, made again");
    counted
}

fn llama3_cpu<'a>(bytes: &'a [u8], prompt: &[u32], reply: Option<&[u32]>, r: usize, dir: Option<&std::path::Path>) -> (LModel<'a>, Prepared<RModel>) {
    let lm = LModel::new(bytes).expect("a valid model");
    let desc = rotary_text("synthetic", &llama3_sizes(&lm)).into_bytes();
    let rd = RData::llama3(bytes, &lm, &desc).expect("R");
    let reply = reply.map_or_else(|| llama3_greedy(&lm, prompt, r, &mut Direct).expect("the greedy reply"), |r| r.to_vec());
    let cpu = prepare_llama_in(&lm, &rd, prompt, &reply, dir).expect("the witness holds");
    (lm, cpu)
}

#[test]
fn every_part_is_the_cpus_on_the_synthetic_llama3_models() {
    let _turn = turn();
    let requests = [("llama3-synth-a.bin", 4, 4), ("llama3-synth-a.bin", 3, 1), ("llama3-synth-b.bin", 8, 8), ("llama3-synth-b.bin", 1, 1),
                    ("llama3-synth-c.bin", 12, 4)];
    for (file, p, r) in requests {
        let bytes = fixture(file);
        let vocab = LModel::new(&bytes).expect("a valid model").w.cfg.vocab;
        let (lm, cpu) = llama3_cpu(&bytes, &tokens(p, vocab), None, r, None);
        for (name, t) in tables() {
            for form in [false, true] {
                println!("the {name}'s table: {file}, {p} + {r} tokens, by form {form}");
                same_lparts(name, t, &lm, &cpu, form);
            }
        }
    }
}

fn llama3_1b(name: &str, dir: Option<&std::path::Path>) {
    let path = format!("{}/out/llama3-1b-int.bin", root());
    let Ok(bytes) = std::fs::read(&path) else {
        eprintln!("skipped: no {path}");
        return;
    };
    let (prompt, reply) = request(&std::fs::read_to_string(format!("{}/tests/requests/{name}.txt", root())).expect("the request"));
    let lm = LModel::new(&bytes).expect("Llama 3.2 1B's integer weights");
    let desc = std::fs::read(format!("{}/descriptions/llama-3.2-1b.txt", root())).expect("the description");
    let rd = RData::llama3(&bytes, &lm, &desc).expect("R");
    let cpu = prepare_llama_in(&lm, &rd, &prompt, &reply, dir).expect("the witness holds");
    for (name, t) in tables() {
        for form in [false, true] {
            let t0 = std::time::Instant::now();
            let (segs, outs) = same_lparts(name, t, &lm, &cpu, form);
            println!("the {name}'s table: {} + {} tokens, by form {form}, {segs} segments and {outs} outputs the CPU's, {:.1} s with the comparison", prompt.len(), reply.len(), t0.elapsed().as_secs_f64());
        }
    }
}

#[test]
fn every_part_is_the_cpus_on_llama3_1b_at_16_and_16() {
    let _turn = turn();
    llama3_1b("llama3-1b-16x16", None);
}

#[test]
#[ignore = "maps large files under out/ for the CPU's witness of a full request of Llama 3.2 1B"]
fn every_part_is_the_cpus_on_llama3_1b_at_512_and_512() {
    let _turn = turn();
    let dir = std::path::PathBuf::from(format!("{}/out", root()));
    llama3_1b("llama3-1b-512x512", Some(&dir));
}

/// Milestone M39: a reply that is not Llama 3's model's is given back to the CPU's witness, which says what is wrong
/// with it: the table's maker refuses it at the head, and the engine holds no witness of its own.
#[test]
fn a_wrong_reply_of_llama3_is_the_cpus_to_refuse() {
    let _turn = turn();
    let bytes = fixture("llama3-synth-b.bin");
    let lm = LModel::new(&bytes).expect("a valid fixture");
    let desc = rotary_text("synthetic", &llama3_sizes(&lm)).into_bytes();
    let rd = RData::llama3(&bytes, &lm, &desc).expect("R");
    let prompt = tokens(8, lm.w.cfg.vocab);
    let mut reply = llama3_greedy(&lm, &prompt, 8, &mut Direct).expect("the greedy reply");
    reply[5] = (reply[5] + 1) % lm.w.cfg.vocab as u32;
    let cpu = prepare_llama_in(&lm, &rd, &prompt, &reply, None).err().expect("the CPU's witness refuses it");
    for (_, t) in tables() {
        let mut eng = CardEngine::with(t, Lay::Card).witness_on_table();
        let got = tensor_model_prove::rotary::prepare_llama_with(&lm, &rd, &prompt, &reply, None, &mut eng).err().expect("refused");
        assert_eq!(got, cpu);
        assert!(!eng.made_witness() && eng.refused.as_deref().is_some_and(|w| w.contains("reply token 5")), "{:?}", eng.refused);
    }
}

/// Milestone M39: Gemma 3's form of the rotated template stays the CPU's: the engine asked to make the witness makes
/// none of it, and refuses nothing.
#[test]
fn gemma3s_witness_stays_the_cpus() {
    let _turn = turn();
    let bytes = fixture("gemma3-synth-a.bin");
    let gm = intgemma3_model::Model::new(&bytes).expect("a valid fixture");
    let c = &gm.w.cfg;
    let local = gm.w.layers.iter().enumerate().fold(0u64, |a, (l, b)| a | (b.local as u64) << l);
    let sizes = RSizes {
        n_layer: c.n_layer,
        d: c.n_embd,
        heads: c.n_head,
        kv_heads: c.n_kv_head,
        dh: c.d_head,
        f: c.d_mlp,
        vocab: c.vocab,
        context: c.n_ctx,
        n_exp: c.n_exp,
        gelu_log: c.n_gelu.trailing_zeros(),
        window: c.window,
        local,
        form: Form::Gemma3,
    };
    let rd = RData::gemma3(&bytes, &gm, &rotary_text("synthetic", &sizes).into_bytes()).expect("R");
    let prompt = tokens(4, c.vocab);
    let reply = intgemma3_model::greedy(&gm, &prompt, 4, &mut Direct).expect("the greedy reply");
    let mut eng = CardEngine::with(tensor_card::host(), Lay::Card).witness_on_table();
    tensor_model_prove::rotary::prepare_with(&gm, &rd, &prompt, &reply, None, &mut eng).expect("the witness holds");
    assert!(!eng.made_witness() && eng.refused.is_none(), "{:?}", eng.refused);
}
