//! `R` by streaming (milestone M28): the commitment made a column at a time from the mapped weights file is the one
//! made from `R`'s values laid out in memory, tree level for tree level, and it reads back once saved; of GPT-2's
//! files, Gemma 3's (milestone M29) and Llama 3's (milestone M30).
use std::path::Path;

use intgpt2_model::Model;
use tensor_model::desc::gpt2_text;
use tensor_model_prove::prover::commit_r;
use tensor_model_prove::rstream::{commit_streamed, load, save};
use tensor_model_prove::witness::{sizes_of, RData};
use tensor_verify::sponge::stand_in::TestPerm;

fn streamed_is_whole(path: &str, desc: Option<Vec<u8>>) {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let im = Model::new(&bytes).expect("a weights file");
    let desc = desc.unwrap_or_else(|| gpt2_text("synthetic", &sizes_of(&im.w.cfg).expect("sizes")).into_bytes());
    let rd = RData::new(&bytes, &im, &desc).expect("R");
    let whole = commit_r::<TestPerm>(&rd);
    drop(rd);
    let (streamed, h) = commit_streamed::<TestPerm>(Path::new(path), &desc).expect("R by streaming");
    assert_eq!((streamed.n, streamed.h, streamed.cols), (whole.n, whole.h, whole.cols));
    assert!(streamed.tree.levels == whole.tree.levels, "{path}: the same tree");
    let dir = std::env::temp_dir().join(format!("zkvm-rstream-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a folder");
    let saved = dir.join("r");
    let dh = tensor_model::desc::digest(&desc);
    save(&saved, &streamed, &h, &dh).expect("saved");
    let back = load(&saved, &h, &dh).expect("read back");
    assert!(back.tree.levels == whole.tree.levels && back.root() == whole.root());
    assert!(load(&saved, &[0; 32], &dh).is_err(), "another weights file");
    assert!(load(&saved, &h, &[0; 32]).is_err(), "another description");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn r_by_streaming_is_r_and_reads_back() {
    for name in ["synth-a.bin", "synth-b.bin"] {
        streamed_is_whole(&format!("{}/../../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR")), None);
    }
}

/// GPT-2 124M's `R`, of 8 columns: needs `out/gpt2-int.bin` (scripts/m1-setup.sh).
#[test]
#[ignore]
fn gpt2s_r_by_streaming_is_r() {
    let root = format!("{}/../../..", env!("CARGO_MANIFEST_DIR"));
    let desc = std::fs::read(format!("{root}/descriptions/gpt2-124m.txt")).expect("GPT-2's description");
    streamed_is_whole(&format!("{root}/out/gpt2-int.bin"), Some(desc));
}

/// [`streamed_is_whole`] for a weights file of Gemma 3's integers (milestone M29): `R` of the rotated decoders'
/// template, its description `desc` or the synthetic one of the file's sizes.
fn gemma3_streamed_is_whole(path: &str, desc: Option<Vec<u8>>) {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let gm = intgemma3_model::Model::new(&bytes).expect("a weights file");
    let desc = desc.unwrap_or_else(|| {
        let c = &gm.w.cfg;
        let local = gm.w.layers.iter().enumerate().fold(0u64, |a, (l, b)| a | (b.local as u64) << l);
        let s = tensor_model::rotary::Sizes {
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
            form: tensor_model::rotary::Form::Gemma3,
        };
        tensor_model::desc::rotary_text("synthetic", &s).into_bytes()
    });
    let rd = RData::gemma3(&bytes, &gm, &desc).expect("R");
    let whole = commit_r::<TestPerm>(&rd);
    drop(rd);
    let (streamed, _) = commit_streamed::<TestPerm>(Path::new(path), &desc).expect("R by streaming");
    assert_eq!((streamed.n, streamed.h, streamed.cols), (whole.n, whole.h, whole.cols));
    assert!(streamed.tree.levels == whole.tree.levels, "{path}: the same tree");
}

#[test]
fn gemma3s_r_by_streaming_is_r() {
    for name in ["gemma3-synth-a.bin", "gemma3-synth-b.bin", "gemma3-synth-c.bin"] {
        gemma3_streamed_is_whole(&format!("{}/../../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR")), None);
    }
}

/// Gemma 3 270M's `R`: needs `out/gemma3-int.bin` (scripts/m10-setup.sh).
#[test]
#[ignore]
fn gemma3_270ms_r_by_streaming_is_r() {
    let root = format!("{}/../../..", env!("CARGO_MANIFEST_DIR"));
    let desc = std::fs::read(format!("{root}/descriptions/gemma-3-270m.txt")).expect("Gemma 3 270M's description");
    gemma3_streamed_is_whole(&format!("{root}/out/gemma3-int.bin"), Some(desc));
}

/// [`streamed_is_whole`] for a weights file of Llama 3's integers (milestone M30): `R` of the rotated decoders'
/// template in Llama 3's form, its description `desc` or the synthetic one of the file's sizes.
fn llama3_streamed_is_whole(path: &str, desc: Option<Vec<u8>>) {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let lm = intllama3_model::Model::new(&bytes).expect("a weights file");
    let desc = desc.unwrap_or_else(|| {
        let c = &lm.w.cfg;
        let s = tensor_model::rotary::Sizes {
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
            form: tensor_model::rotary::Form::Llama3 { tied: c.tied },
        };
        tensor_model::desc::rotary_text("synthetic", &s).into_bytes()
    });
    let rd = RData::llama3(&bytes, &lm, &desc).expect("R");
    let whole = commit_r::<TestPerm>(&rd);
    drop(rd);
    let (streamed, _) = commit_streamed::<TestPerm>(Path::new(path), &desc).expect("R by streaming");
    assert_eq!((streamed.n, streamed.h, streamed.cols), (whole.n, whole.h, whole.cols));
    assert!(streamed.tree.levels == whole.tree.levels, "{path}: the same tree");
}

#[test]
fn llama3s_r_by_streaming_is_r() {
    for name in ["llama3-synth-a.bin", "llama3-synth-b.bin", "llama3-synth-c.bin"] {
        llama3_streamed_is_whole(&format!("{}/../../../tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR")), None);
    }
}
