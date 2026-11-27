//! The host side for the integer Gemma 3 (SPEC-0004, milestone M10), on the three synthetic models
//! of `tests/fixtures/gemma3-synth-*`: the commands print what the NumPy reference recorded, the
//! witness writes the hints of the NumPy forward pass, the order of the hints written out from
//! the specification is the order of the forward pass, and the native check accepts honest hints
//! and rejects every changed one by the check of its place. The same tests for the integer GPT-2
//! are `fixtures.rs`, `checked.rs` and `tamper.rs`; the functions under test are the same ones,
//! which tell the two architectures apart by the magic of the weights file (`src/arch.rs`).
//!
//! No security claim: a changed hint that is rejected shows that this change was rejected.

mod common;

use std::path::PathBuf;

use common::{recorded, Recorded};
use intgpt2_check::{hint_len_of, Failure};
use intgpt2_claim::{Claim, MODE_CHECKED};
use intgpt2_host::tamper::{native, sweep, Base, Expect, Layout, Reason, Sizes, SWEEP_SEED, TWISTS};
use intgpt2_host::{
    check_hints, commitment, digests, greedy_replies, hex, hints_line, make_request,
    parse_token_file, reference, witness, AnyModel, Arch, Rejected, Threaded,
};
use intgpt2_model::{Direct, ProductId, Products};

const SYNTH: [&str; 3] = ["gemma3-synth-a", "gemma3-synth-b", "gemma3-synth-c"];
// As in convert/intgpt2/synth.py.
const GREEDY_PROMPT: usize = 4;

fn path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn text(rel: &str) -> String {
    std::fs::read_to_string(path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The weights file of a synthetic model, its sequences, and the requests of the tests on it: for
/// every sequence its first four tokens and the greedy reply that the NumPy reference recorded.
fn fixture(name: &str) -> (Vec<u8>, Vec<(String, Vec<u32>)>, Vec<(String, Claim)>) {
    let data = std::fs::read(path(&format!("tests/fixtures/{name}.bin"))).unwrap();
    let sequences = parse_token_file(&text(&format!("tests/fixtures/{name}.tokens.txt"))).unwrap();
    let mut claims = Vec::new();
    for line in text(&format!("tests/fixtures/{name}.greedy.txt"))
        .lines()
        .filter(|l| l.starts_with("greedy "))
    {
        let words: Vec<&str> = line.split(' ').collect();
        let (_, ids) = sequences.iter().find(|(id, _)| id == words[1]).unwrap();
        claims.push((
            words[1].to_string(),
            Claim {
                mode: MODE_CHECKED,
                commitment: commitment(&data),
                semantics: Arch::Gemma3.semantics_id().as_bytes().to_vec(),
                prompt: ids[..ids.len().min(GREEDY_PROMPT)].to_vec(),
                reply: words[2..].iter().map(|w| w.parse().unwrap()).collect(),
            },
        ));
    }
    (data, sequences, claims)
}

fn eager() -> Threaded {
    Threaded {
        threads: 3,
        min_work: 0,
    }
}

#[test]
fn the_magic_names_the_architecture() {
    let (gemma3, _, _) = fixture("gemma3-synth-a");
    let gpt2 = std::fs::read(path("tests/fixtures/synth-a.bin")).unwrap();
    assert_eq!(Arch::of_file(&gemma3), Some(Arch::Gemma3));
    assert_eq!(Arch::of_file(&gpt2), Some(Arch::Gpt2));
    assert_eq!(Arch::of_file(b"INTGEM"), None);
    assert_eq!(Arch::of_semantics(b"intgemma3-v1"), Some(Arch::Gemma3));
    assert_eq!(Arch::of_semantics(b"intgpt2-v1"), Some(Arch::Gpt2));
    assert_eq!(Arch::of_semantics(b"intgpt2-v2"), None);
    let model = AnyModel::new(&gemma3).unwrap();
    assert_eq!((model.arch(), model.semantics_id()), (Arch::Gemma3, "intgemma3-v1"));
    assert!(model.config_line().starts_with("config n_layer=3 n_head=2 n_kv_head=1 d_head=8 "));
    assert_eq!(AnyModel::new(&gpt2).unwrap().arch(), Arch::Gpt2);
    assert!(AnyModel::new(b"no weights file").is_err());
}

#[test]
fn digests_and_greedy_replies_equal_the_numpy_reference() {
    for name in SYNTH {
        let (data, sequences, _) = fixture(name);
        for prod in [&mut Threaded::new(), &mut eager()] {
            assert_eq!(
                digests(&data, &sequences, true, prod).unwrap(),
                text(&format!("tests/fixtures/{name}.digests.txt")),
                "{name}"
            );
        }
        let short: Vec<(String, Vec<u32>)> = sequences
            .iter()
            .map(|(id, ids)| (id.clone(), ids[..ids.len().min(GREEDY_PROMPT)].to_vec()))
            .collect();
        assert_eq!(
            greedy_replies(&data, &short, 5, &mut Direct).unwrap(),
            text(&format!("tests/fixtures/{name}.greedy.txt")),
            "{name}"
        );
    }
}

#[test]
fn make_request_writes_the_recorded_greedy_reply() {
    for name in SYNTH {
        let (data, sequences, claims) = fixture(name);
        for ((ident, claim), (_, ids)) in claims.iter().zip(&sequences) {
            let n = ids.len().min(GREEDY_PROMPT);
            let made = make_request(&data, ids, n, 5, &mut Direct).unwrap();
            assert_eq!(made.semantics, b"intgemma3-v1", "{name} {ident}");
            assert_eq!((&made.prompt, &made.reply), (&claim.prompt, &claim.reply), "{name} {ident}");
        }
    }
}

#[test]
fn the_witness_writes_the_hints_of_the_numpy_reference() {
    for name in SYNTH {
        let (data, _, claims) = fixture(name);
        let lines = text(&format!("tests/fixtures/{name}.hints.txt"));
        let lines: Vec<&str> = lines.lines().filter(|l| !l.starts_with('#')).collect();
        assert_eq!(lines.len(), claims.len(), "{name}");
        for ((ident, claim), line) in claims.iter().zip(lines) {
            let w = witness(&data, &claim.prompt, &claim.reply, &mut Direct).unwrap();
            let threaded = witness(&data, &claim.prompt, &claim.reply, &mut eager()).unwrap();
            assert_eq!(w, threaded, "{name} {ident}");
            // `hints ID values N sha256 D seed S digest G`, against `hints values N bytes B sha256 D`.
            let words: Vec<&str> = line.split(' ').collect();
            assert_eq!(words[1], ident);
            assert_eq!(
                hints_line(&w.hints),
                format!("hints values {} bytes {} sha256 {}", words[3], 4 * w.hints.len(), words[5]),
                "{name} {ident}"
            );
            let native = reference(&data, &claim.prompt, &claim.reply, &mut Direct).unwrap();
            assert_eq!(w.logits_digest, native.logits_digest, "{name} {ident}");
            assert_eq!(w.top, claim.reply, "{name} {ident}");
            // The native check with the recorded digest of the hints: the seed of the Python oracle.
            let run = check_hints(&data, claim, &w.hints, &Recorded::load()).unwrap();
            assert_eq!(hex(&run.seed), words[7], "{name} {ident}");
            assert_eq!(hex(&run.hints_digest), words[9], "{name} {ident}");
            assert_eq!(run.logits_digest, native.logits_digest, "{name} {ident}");
            assert_eq!(run.stats.hints, w.hints.len() as u64);
        }
    }
}

/// Computes every product and writes down which product each call was and how many results it
/// gave: the order of the hints as the forward pass makes it.
struct Calls(Vec<(ProductId, usize)>);

impl Products for Calls {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        Direct.linear(id, w, rows, n, x, y);
        self.0.push((id, y.len()));
    }

    fn scores(
        &mut self,
        id: ProductId,
        q: &[i32],
        k: &[i32],
        d: usize,
        first: usize,
        s: &mut [i32],
    ) {
        Direct.scores(id, q, k, d, first, s);
        self.0.push((id, s.len()));
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        Direct.mix(id, p, v, d, first, o);
        self.0.push((id, o.len()));
    }
}

#[test]
fn the_order_written_out_from_the_specification_is_the_order_of_the_forward_pass() {
    let mut seen = 0;
    for name in SYNTH {
        let (data, _, claims) = fixture(name);
        let model = AnyModel::new(&data).unwrap();
        let AnyModel::Gemma3(inner) = &model else {
            panic!("{name} is not a file of SPEC-0004")
        };
        // The sizes written from SPEC-0004, section 7.3, are those the model states for the check.
        let sizes = Sizes::gemma3(&inner.w.cfg);
        let shape = model.shape();
        assert_eq!(
            (sizes.n_layer, sizes.n_head, sizes.attn, sizes.d_head, sizes.proj, sizes.fc, sizes.mlp_proj, sizes.vocab),
            (shape.n_layer, shape.n_head, shape.attn, shape.d_head, shape.proj, shape.fc, shape.mlp_proj, shape.vocab),
            "{name}"
        );
        assert_eq!(sizes, Sizes::of(&model));
        for (ident, claim) in &claims {
            let (p, r) = (claim.prompt.len(), claim.reply.len());
            let layout = Layout::gemma3(&inner.w.cfg, p, r);
            let mut calls = Calls(Vec::new());
            model.run(&claim.prompt, &claim.reply, &mut calls).unwrap();
            assert_eq!(layout.segments.len(), calls.0.len(), "{name} {ident}");
            let mut at = 0;
            for (seg, (id, len)) in layout.segments.iter().zip(&calls.0) {
                assert_eq!(
                    (seg.kind, seg.block, seg.head, seg.first, seg.start, seg.len),
                    (id.kind, id.layer, id.head, id.first_row, at, *len),
                    "{name} {ident}"
                );
                at += len;
            }
            assert_eq!(layout.len, at, "{name} {ident}");
            assert_eq!(Some(layout.len), hint_len_of(shape, p, r));
            seen += 1;
        }
    }
    assert_eq!(seen, 12);
}

#[test]
fn the_order_has_the_number_of_hints_of_gemma_3_270m() {
    let cfg = intgemma3_model::Config {
        n_layer: 18,
        n_head: 4,
        n_kv_head: 1,
        d_head: 256,
        n_embd: 640,
        n_ctx: 1024,
        vocab: 262144,
        d_mlp: 2048,
        window: 512,
        n_exp: 22528,
        n_gelu: 16384,
    };
    assert_eq!(Layout::gemma3(&cfg, 16, 16).len, 8_803_456);
    assert_eq!(Layout::gemma3(&cfg, 512, 512).len, 318_279_680);
    assert_eq!(cfg.file_size(), 273_120_524);
}

#[test]
fn every_changed_hint_is_rejected_by_the_check_of_its_place() {
    // As for the integer GPT-2: every hinted value of the first request of each model in an
    // optimised build, in the four ways of `TWISTS`; every sixty-first in a build with overflow
    // checks.
    let stride = if cfg!(debug_assertions) { 61 } else { 1 };
    std::thread::scope(|scope| {
        for name in SYNTH {
            scope.spawn(move || {
                let (data, _, claims) = fixture(name);
                let base = Base::new(&data, &claims[0].1, recorded()).unwrap();
                let indices: Vec<usize> = (0..base.hints.len()).step_by(stride).collect();
                let found = sweep(&base, indices.iter().copied(), &TWISTS, SWEEP_SEED);
                assert_eq!(found.tried, 4 * indices.len() as u64, "{name}");
                assert_eq!(found.as_expected, found.tried, "{name}: {:#?}", found.otherwise);
                assert!(found.by_kind.iter().all(|n| *n > 0), "{name}: {found:?}");
            });
        }
    });
}

#[test]
fn every_tamper_case_ends_natively_as_expected() {
    for name in SYNTH {
        let (data, _, claims) = fixture(name);
        let base = Base::new(&data, &claims[0].1, recorded()).unwrap();
        let cases = base.cases().unwrap();
        assert_eq!(cases.len(), 29, "{name}");
        for case in &cases {
            let inputs = base.inputs(&case.change).unwrap();
            let found = native(&inputs.weights, &inputs.claim, &inputs.hint_bytes, base.digest);
            match (&case.expect, found) {
                (Expect::Accept, Ok(_)) => {}
                (Expect::Stop(want), Err(reason)) => assert_eq!(*want, reason, "{name} {}", case.name),
                (expect, found) => panic!("{name} {}: expected {expect}, found {found:?}", case.name),
            }
        }
        // A changed weight is refused by the commitment, a changed hint by a check.
        assert!(cases.iter().any(|c| c.expect == Expect::Stop(Reason::Commitment)));
        assert!(cases
            .iter()
            .any(|c| matches!(c.expect, Expect::Stop(Reason::Hints(Failure::Check { .. })))));
    }
}

#[test]
fn the_native_check_refuses_the_claims_of_the_other_architecture() {
    let (gemma3, _, claims) = fixture("gemma3-synth-a");
    let claim = &claims[0].1;
    let w = witness(&gemma3, &claim.prompt, &claim.reply, &mut Direct).unwrap();
    // The identifier of the other specification with this weights file.
    let other = Claim {
        semantics: b"intgpt2-v1".to_vec(),
        ..claim.clone()
    };
    assert!(matches!(
        check_hints(&gemma3, &other, &w.hints, recorded()),
        Err(Rejected::Input(text)) if text == "the semantics identifier is not intgemma3-v1"
    ));
    // A file of the other specification with this claim: its commitment is another one.
    let gpt2 = std::fs::read(path("tests/fixtures/synth-a.bin")).unwrap();
    assert!(matches!(
        check_hints(&gpt2, claim, &w.hints, recorded()),
        Err(Rejected::Input(text)) if text == "the commitments differ"
    ));
    let renamed = Claim {
        commitment: commitment(&gpt2),
        ..claim.clone()
    };
    assert!(matches!(
        check_hints(&gpt2, &renamed, &w.hints, recorded()),
        Err(Rejected::Input(text)) if text == "the semantics identifier is not intgpt2-v1"
    ));
}
