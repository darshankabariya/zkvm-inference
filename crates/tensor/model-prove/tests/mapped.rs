//! The weights read through the mapped file in a request (milestone M30): with `R`'s values made from the mapped
//! weights file when the proof reads them, never laid out (`RData::from_file`), the proof of a request is the one
//! made with `R` laid out in memory, word for word, for each template: GPT-2's (synth-b), Gemma 3's (gemma3-synth-b)
//! and Llama 3's (llama3-synth-a, tied; llama3-synth-b and llama3-synth-c, untied). The stand-in permutation
//! (`tensor_verify::sponge::TestPerm`, not SP1's Poseidon2). The mapping and the parsed file are kept for the life of
//! the test's process, as the host keeps them for a request.
use intgpt2_model::Direct;
use tensor_model::circuit::PIECE_MAX;
use tensor_model::desc::{gpt2_text, rotary_text};
use tensor_model::rotary::{Form, Sizes};
use tensor_model_prove::prover::{commit_r, prove, Params, Proof};
use tensor_model_prove::rstream::Mapped;
use tensor_model_prove::witness::{sizes_of, RData, Statement};
use tensor_verify::sponge::stand_in::TestPerm;

fn path(name: &str) -> String {
    format!("{}/../../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// The fixture's bytes read into memory, and mapped for the life of the process.
fn both(name: &str) -> (Vec<u8>, &'static [u8]) {
    let read = std::fs::read(path(name)).expect("the fixture");
    let map: &'static Mapped = Box::leak(Box::new(Mapped::open(std::path::Path::new(&path(name))).expect("mapped")));
    assert_eq!(map.bytes(), &read[..]);
    (read, map.bytes())
}

fn tokens(n: usize, vocab: usize) -> Vec<u32> {
    (0..n).map(|k| ((7 * k + 3) % vocab) as u32).collect()
}

fn smallest_piece<M: Statement>(p: &tensor_model_prove::witness::Prepared<M>) -> u32 {
    let circ = p.tm.circuit();
    let shapes = circ.shapes();
    (0..=PIECE_MAX).find(|&k| circ.args(&shapes, k).is_some()).expect("a piece holds the model")
}

/// The proof of the request `p` against `rd`, at the smallest piece, and `R`'s root.
fn proof_of<M: Statement>(p: &tensor_model_prove::witness::Prepared<M>, rd: &RData) -> (Proof, Vec<u32>) {
    let rcom = commit_r::<TestPerm>(rd);
    let root = rcom.root();
    let proof = prove::<TestPerm>(p, rd, &rcom, &root, &Params::new(smallest_piece(p)));
    (proof, root.to_vec())
}

fn same(name: &str, a: (Proof, Vec<u32>), b: (Proof, Vec<u32>)) {
    assert_eq!(a.1, b.1, "{name}: R's root");
    assert!(a.0.words == b.0.words, "{name}: the same proof, word for word");
}

#[test]
fn gpt2s_proof_with_r_from_the_mapped_file_is_the_one_in_memory() {
    let (read, mapped) = both("synth-b.bin");
    let im = intgpt2_model::Model::new(&read).expect("a valid fixture");
    let desc = gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).into_bytes();
    let prompt = tokens(4, im.w.cfg.vocab);
    let reply = intgpt2_model::greedy(&im, &prompt, 4, &mut Direct).expect("the greedy reply");
    let rd = RData::new(&read, &im, &desc).expect("R");
    let a = proof_of(&tensor_model_prove::witness::prepare(&im, &rd, &prompt, &reply).expect("the witness"), &rd);
    let mm: &'static intgpt2_model::Model<'static> = Box::leak(Box::new(intgpt2_model::Model::new(mapped).expect("a valid fixture")));
    let rf = RData::mapped(mapped, mm, &desc).expect("R from the file");
    assert!(rf.from_the_file() && !rd.from_the_file());
    let b = proof_of(&tensor_model_prove::witness::prepare(mm, &rf, &prompt, &reply).expect("the witness"), &rf);
    same("synth-b", a, b);
}

#[test]
fn gemma3s_proof_with_r_from_the_mapped_file_is_the_one_in_memory() {
    let (read, mapped) = both("gemma3-synth-b.bin");
    let gm = intgemma3_model::Model::new(&read).expect("a valid fixture");
    let c = &gm.w.cfg;
    let local = gm.w.layers.iter().enumerate().fold(0u64, |a, (l, b)| a | (b.local as u64) << l);
    let s = Sizes {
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
    let desc = rotary_text("synthetic", &s).into_bytes();
    let prompt = tokens(8, c.vocab);
    let reply = intgemma3_model::greedy(&gm, &prompt, 8, &mut Direct).expect("the greedy reply");
    let rd = RData::gemma3(&read, &gm, &desc).expect("R");
    let a = proof_of(&tensor_model_prove::rotary::prepare(&gm, &rd, &prompt, &reply).expect("the witness"), &rd);
    let gmm: &'static intgemma3_model::Model<'static> = Box::leak(Box::new(intgemma3_model::Model::new(mapped).expect("a valid fixture")));
    let rf = RData::gemma3_mapped(mapped, gmm, &desc).expect("R from the file");
    let b = proof_of(&tensor_model_prove::rotary::prepare(gmm, &rf, &prompt, &reply).expect("the witness"), &rf);
    same("gemma3-synth-b", a, b);
}

#[test]
fn llama3s_proof_with_r_from_the_mapped_file_is_the_one_in_memory() {
    for (name, p, r) in [("llama3-synth-a.bin", 4, 4), ("llama3-synth-b.bin", 8, 8), ("llama3-synth-c.bin", 12, 4)] {
        let (read, mapped) = both(name);
        let lm = intllama3_model::Model::new(&read).expect("a valid fixture");
        let c = &lm.w.cfg;
        let s = Sizes {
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
        };
        let desc = rotary_text("synthetic", &s).into_bytes();
        let prompt = tokens(p, c.vocab);
        let reply = intllama3_model::greedy(&lm, &prompt, r, &mut Direct).expect("the greedy reply");
        let rd = RData::llama3(&read, &lm, &desc).expect("R");
        let a = proof_of(&tensor_model_prove::rotary::prepare_llama(&lm, &rd, &prompt, &reply).expect("the witness"), &rd);
        let lmm: &'static intllama3_model::Model<'static> = Box::leak(Box::new(intllama3_model::Model::new(mapped).expect("a valid fixture")));
        let rf = RData::llama3_mapped(mapped, lmm, &desc).expect("R from the file");
        let b = proof_of(&tensor_model_prove::rotary::prepare_llama(lmm, &rf, &prompt, &reply).expect("the witness"), &rf);
        same(name, a, b);
    }
}
