//! `R` by streaming (milestone M28): the commitment made a column at a time from the mapped weights file is the one
//! made from `R`'s values laid out in memory, tree level for tree level, and it reads back once saved.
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
