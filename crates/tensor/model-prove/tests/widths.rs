//! Milestone M38: every value of every witness made here fits the class that `widths` gives it by form. That
//! covers the committed cells, the products' outputs and `R`'s segments. The runs are the synthetic models of
//! the three forms (`tests/fixtures/`) and, where their weights files are, the requests of 16 + 16 tokens of
//! GPT-2 124M, Gemma 3 270M and Llama 3.2 1B (`out/*-int.bin`, from scripts/m1-setup.sh, m10-setup.sh and
//! m30-setup.sh). Each run prints its cells' bytes by class and the element domains' columns held as whole
//! elements.
use std::collections::BTreeSet;

use intgpt2_model::{greedy as gpt2_greedy, Direct, Model as Gpt2};
use tensor_model::desc::{gpt2_text, rotary_text};
use tensor_model::kinds::Kind;
use tensor_model::rotary::{Form, Sizes as RSizes};
use tensor_model_prove::rotary::{prepare as prepare_gemma3, prepare_llama};
use tensor_model_prove::widths::{classes, col_class, misfit, Class};
use tensor_model_prove::witness::{prepare as prepare_gpt2, sizes_of, Prepared, RData, Statement};

fn root() -> String {
    format!("{}/../../..", env!("CARGO_MANIFEST_DIR"))
}

fn fixture(name: &str) -> Vec<u8> {
    let path = format!("{}/tests/fixtures/{name}", root());
    std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn tokens(n: usize, vocab: usize) -> Vec<u32> {
    (0..n).map(|k| ((7 * k + 3) % vocab) as u32).collect()
}

fn kind_name(k: &Kind) -> String {
    let s = format!("{k:?}");
    let s = s.strip_prefix("B(").unwrap_or(&s);
    s.split(|c: char| !c.is_alphanumeric()).next().unwrap_or("").to_string()
}

fn is_row(k: &Kind) -> bool {
    use tensor_full::block::Kind as B;
    matches!(
        k,
        Kind::B(B::X | B::LnRow { .. } | B::Head | B::SRow | B::QRow { .. } | B::Exc) | Kind::NormRow { .. } | Kind::StatRow { .. }
    )
}

/// Holds every value of `p` and of `rd` to its class, then prints the cells' bytes by class.
fn check<M: Statement>(what: &str, p: &Prepared<M>, rd: &RData) {
    let c = classes(&p.tm);
    let circ = p.tm.circuit();
    for s in 0..circ.segs.len() {
        if let Some((i, x)) = misfit(c.segs[s], p.cells.seg(s)) {
            panic!("{what}: {} holds {x:#x} at {i}, outside {:?}", c.name(s), c.segs[s]);
        }
    }
    for q in 0..circ.products.len() {
        if let Some((i, x)) = misfit(c.ys[q], p.y.seg(q)) {
            panic!("{what}: {} holds {x:#x} at {i}, outside {:?}", c.y_name(q), c.ys[q]);
        }
    }
    assert_eq!(circ.wsegs.len(), rd.wsegs.len(), "{what}: R's segments are the circuit's");
    let wr = rd.reader();
    for s in 0..circ.wsegs.len() {
        assert_eq!(circ.wsegs[s].name, rd.wsegs[s].name, "{what}: R's segment {s}");
        if let Some((i, x)) = misfit(c.r[s], &wr.seg_values(s)) {
            panic!("{what}: {} holds {x:#x} at {i}, outside {:?}", c.r_name(s), c.r[s]);
        }
    }
    let mut by_class = [0u64; 5];
    let mut cells = 0u64;
    for (s, g) in circ.segs.iter().enumerate() {
        let n = 1u64 << g.log;
        cells += n;
        by_class[Class::ALL.iter().position(|&k| k == c.segs[s]).expect("a class")] += n;
    }
    let bytes: u64 = Class::ALL.iter().zip(by_class).map(|(k, n)| n * k.bytes() as u64).sum();
    let ys: u64 = circ.products.iter().enumerate().map(|(q, pr)| (1u64 << circ.domains[pr.dom].n) * c.ys[q].bytes() as u64).sum();
    let mut whole = BTreeSet::new();
    for (d, own) in p.tm.cols().iter().enumerate() {
        let k = &circ.domains[d].kind;
        if !is_row(k) {
            for j in 0..own.len() {
                if col_class(k, j) == Class::W64 {
                    whole.insert(format!("{}:{j}", kind_name(k)));
                }
            }
        }
    }
    let counts: Vec<String> = Class::ALL.iter().zip(by_class).map(|(k, n)| format!("{k:?}={n}")).collect();
    eprintln!(
        "WIDTHS {what} cells={cells} bytes={bytes} bytes_a_cell={:.3} {} outputs_bytes={ys} whole_element_columns={}",
        bytes as f64 / cells as f64,
        counts.join(" "),
        whole.into_iter().collect::<Vec<_>>().join(",")
    );
}

fn gpt2_synth(file: &str, p_len: usize, r_len: usize) {
    let bytes = fixture(file);
    let im = Gpt2::new(&bytes).expect("a valid fixture");
    let desc = gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).into_bytes();
    let rd = RData::new(&bytes, &im, &desc).expect("R of the fixture");
    let prompt = tokens(p_len, im.w.cfg.vocab);
    let reply = gpt2_greedy(&im, &prompt, r_len, &mut Direct).expect("the greedy reply");
    let p = prepare_gpt2(&im, &rd, &prompt, &reply).expect("the witness holds");
    check(&format!("{file}:{p_len}+{r_len}"), &p, &rd);
}

#[test]
fn every_value_fits_its_class_on_the_synthetic_gpt2_models() {
    // synth-c.bin's heads are not of a power of two: not a model build B takes.
    for (file, p_len, r_len) in [("synth-a.bin", 4, 4), ("synth-a.bin", 8, 8), ("synth-a.bin", 3, 1), ("synth-b.bin", 8, 8), ("synth-b.bin", 1, 1), ("synth-b.bin", 12, 4)] {
        gpt2_synth(file, p_len, r_len);
    }
}

fn gemma3_sizes(gm: &intgemma3_model::Model) -> RSizes {
    let c = &gm.w.cfg;
    let local = gm.w.layers.iter().enumerate().fold(0u64, |a, (l, b)| a | (b.local as u64) << l);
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
        gelu_log: c.n_gelu.trailing_zeros(),
        window: c.window,
        local,
        form: Form::Gemma3,
    }
}

fn llama3_sizes(lm: &intllama3_model::Model) -> RSizes {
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

#[test]
fn every_value_fits_its_class_on_the_synthetic_gemma3_models() {
    for (file, p_len, r_len) in [("gemma3-synth-a.bin", 4, 4), ("gemma3-synth-b.bin", 4, 4), ("gemma3-synth-b.bin", 1, 1), ("gemma3-synth-c.bin", 4, 4)] {
        let bytes = fixture(file);
        let gm = intgemma3_model::Model::new(&bytes).expect("a valid fixture");
        let desc = rotary_text("synthetic", &gemma3_sizes(&gm)).into_bytes();
        let rd = RData::gemma3(&bytes, &gm, &desc).expect("R of the fixture");
        let prompt = tokens(p_len, gm.w.cfg.vocab);
        let reply = intgemma3_model::greedy(&gm, &prompt, r_len, &mut Direct).expect("the greedy reply");
        let p = prepare_gemma3(&gm, &rd, &prompt, &reply).expect("the witness holds");
        check(&format!("{file}:{p_len}+{r_len}"), &p, &rd);
    }
}

#[test]
fn every_value_fits_its_class_on_the_synthetic_llama3_models() {
    for (file, p_len, r_len) in [("llama3-synth-a.bin", 4, 4), ("llama3-synth-b.bin", 4, 4), ("llama3-synth-b.bin", 1, 1), ("llama3-synth-c.bin", 4, 4)] {
        let bytes = fixture(file);
        let lm = intllama3_model::Model::new(&bytes).expect("a valid fixture");
        let desc = rotary_text("synthetic", &llama3_sizes(&lm)).into_bytes();
        let rd = RData::llama3(&bytes, &lm, &desc).expect("R of the fixture");
        let prompt = tokens(p_len, lm.w.cfg.vocab);
        let reply = intllama3_model::greedy(&lm, &prompt, r_len, &mut Direct).expect("the greedy reply");
        let p = prepare_llama(&lm, &rd, &prompt, &reply).expect("the witness holds");
        check(&format!("{file}:{p_len}+{r_len}"), &p, &rd);
    }
}

/// A request file's prompt and reply (`tests/requests/`).
fn request(name: &str) -> (Vec<u32>, Vec<u32>) {
    let text = std::fs::read_to_string(format!("{}/tests/requests/{name}", root())).expect("the request file");
    let list = |key: &str| -> Vec<u32> {
        let line = text.lines().find(|l| l.split_whitespace().next() == Some(key)).expect("a line");
        line.split_whitespace().skip(1).map(|t| t.parse().expect("a token")).collect()
    };
    (list("prompt"), list("reply"))
}

/// A weights file of `out/` kept for the life of the process, if it is there.
fn weights(name: &str) -> Option<&'static [u8]> {
    let path = format!("{}/out/{name}", root());
    match std::fs::read(&path) {
        Ok(b) => Some(Box::leak(b.into_boxed_slice())),
        Err(_) => {
            eprintln!("SKIP {path} is not here");
            None
        }
    }
}

fn description(name: &str) -> Vec<u8> {
    std::fs::read(format!("{}/descriptions/{name}", root())).expect("the description")
}

#[test]
fn every_value_fits_its_class_on_the_requests_of_16_and_16() {
    if let Some(bytes) = weights("gpt2-int.bin") {
        let im: &'static Gpt2 = Box::leak(Box::new(Gpt2::new(bytes).expect("the weights file")));
        let rd = RData::mapped(bytes, im, &description("gpt2-124m.txt")).expect("R");
        let (prompt, reply) = request("gpt2-16x16.txt");
        let p = prepare_gpt2(im, &rd, &prompt, &reply).expect("the witness holds");
        check("gpt2-124m:16+16", &p, &rd);
    }
    if let Some(bytes) = weights("gemma3-int.bin") {
        let gm: &'static intgemma3_model::Model = Box::leak(Box::new(intgemma3_model::Model::new(bytes).expect("the weights file")));
        let rd = RData::gemma3_mapped(bytes, gm, &description("gemma-3-270m.txt")).expect("R");
        let (prompt, reply) = request("gemma3-16x16.txt");
        let p = prepare_gemma3(gm, &rd, &prompt, &reply).expect("the witness holds");
        check("gemma-3-270m:16+16", &p, &rd);
    }
    if let Some(bytes) = weights("llama3-1b-int.bin") {
        let lm: &'static intllama3_model::Model = Box::leak(Box::new(intllama3_model::Model::new(bytes).expect("the weights file")));
        let rd = RData::llama3_mapped(bytes, lm, &description("llama-3.2-1b.txt")).expect("R");
        let (prompt, reply) = request("llama3-1b-16x16.txt");
        let p = prepare_llama(lm, &rd, &prompt, &reply).expect("the witness holds");
        check("llama-3.2-1b:16+16", &p, &rd);
    }
}
