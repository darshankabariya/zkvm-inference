//! The integer Llama 3 of SPEC-0005 (milestone M30): its forward pass on the three synthetic models of
//! `tests/fixtures/llama3-synth-*`, against the values the NumPy reference wrote there
//! (`convert/intgpt2/llama3/synth.py`), the weights file's rules, and the sizes of the two models' files. RMSNorm and
//! the rotation are build A's Gemma 3's (`crates/gemma3`), whose tests hold them to their vectors; SiLU's rule is
//! GELU's with another table (`intgpt2_model::prim::gelu`).

// The readers of the tracked vectors and fixtures are those of the tests of the integer GPT-2.
#[path = "../../model/tests/common/mod.rs"]
mod common;

use common::{ints, lines, read_bytes, token_file};
use intgpt2_model::product::packed_len;
use intgpt2_model::{prim, Direct, Error, Logits, NoObserver, Observer, ProductId, Products, Stage};
use intllama3_model::weights::HEADER_BYTES;
use intllama3_model::{self as llama3, greedy, Config, Model, Weights};

const SYNTH: [&str; 3] = ["llama3-synth-a", "llama3-synth-b", "llama3-synth-c"];

fn fixture(name: &str, ext: &str) -> String {
    format!("tests/fixtures/{name}{ext}")
}

/// Collects the residual stream as the lines of a trace file, without the sequence name.
struct Trace {
    d: usize,
    lines: Vec<(String, usize, Vec<i32>)>,
}

impl Observer for Trace {
    fn stage(&mut self, stage: Stage, rows: &[i32]) {
        let name = match stage {
            Stage::Emb => "emb".to_string(),
            Stage::Attn(l) => format!("h{l}.attn"),
            Stage::Mlp(l) => format!("h{l}.mlp"),
        };
        for (t, row) in rows.chunks_exact(self.d).enumerate() {
            self.lines.push((name.clone(), t, row.to_vec()));
        }
    }
}

#[test]
fn every_logit_and_every_stage_equals_the_numpy_reference() {
    for name in SYNTH {
        let data = read_bytes(&fixture(name, ".bin"));
        let model = Model::new(&data).unwrap();
        let (d, vocab) = (model.w.cfg.n_embd, model.w.cfg.vocab);
        let want_logits = lines(&fixture(name, ".logits.txt"));
        let want_trace = lines(&fixture(name, ".trace.txt"));
        let (mut li, mut ti, mut compared) = (0, 0, 0);
        for (ident, ids) in token_file(&fixture(name, ".tokens.txt")) {
            let mut st = model.start();
            let mut trace = Trace {
                d,
                lines: Vec::new(),
            };
            let logits = model
                .extend(&mut st, &ids, Logits::All, &mut Direct, &mut trace)
                .unwrap();
            for (stage, t, row) in &trace.lines {
                let w = &want_trace[ti];
                assert_eq!(
                    (&w[0], &w[1], w[2].parse::<usize>().unwrap()),
                    (&ident, stage, *t)
                );
                assert_eq!(
                    row,
                    &ints::<i32>(&w[3..]),
                    "{name} {ident} {stage} position {t}"
                );
                ti += 1;
            }
            for (t, row) in logits.chunks_exact(vocab).enumerate() {
                let w = &want_logits[li];
                assert_eq!((&w[0], w[1].parse::<usize>().unwrap()), (&ident, t));
                assert_eq!(
                    row,
                    &ints::<i32>(&w[2..])[..],
                    "{name} {ident} position {t}"
                );
                li += 1;
                compared += row.len();
            }
        }
        assert_eq!(
            (li, ti),
            (want_logits.len(), want_trace.len()),
            "{name}: lines left over"
        );
        assert!(compared >= 500, "{name}: only {compared} logits compared");
    }
}

#[test]
fn a_position_does_not_depend_on_later_tokens() {
    for name in SYNTH {
        let data = read_bytes(&fixture(name, ".bin"));
        let model = Model::new(&data).unwrap();
        let vocab = model.w.cfg.vocab;
        let ids = token_file(&fixture(name, ".tokens.txt"))[0].1.clone();
        let run = |st: &mut llama3::State, ids: &[u32], want| {
            model
                .extend(st, ids, want, &mut Direct, &mut NoObserver)
                .unwrap()
        };
        let whole = run(&mut model.start(), &ids, Logits::All);

        // The same tokens in pieces of 1, 2, 3, ... positions.
        let mut st = model.start();
        let (mut parts, mut at, mut step) = (Vec::new(), 0, 1);
        while at < ids.len() {
            let end = (at + step).min(ids.len());
            parts.extend(run(&mut st, &ids[at..end], Logits::All));
            at = end;
            step += 1;
        }
        assert!(parts == whole, "{name}: in pieces");

        // A prefix followed by other tokens: the prefix positions keep their logits.
        let cut = ids.len() / 2;
        let mut mixed = ids.clone();
        for t in mixed[cut..].iter_mut() {
            *t = (*t + 1) % vocab as u32;
        }
        let other = run(&mut model.start(), &mixed, Logits::All);
        assert!(
            other[..cut * vocab] == whole[..cut * vocab],
            "{name}: prefix"
        );
        if name == "llama3-synth-a" {
            assert!(
                other[cut * vocab..] != whole[cut * vocab..],
                "{name}: the changed tokens changed nothing"
            );
        }

        // Logits::Last is the last row of Logits::All.
        let last = run(&mut model.start(), &ids, Logits::Last);
        assert!(last[..] == whole[whole.len() - vocab..], "{name}: last row");
    }
}

/// Records what the forward pass asks of `Products`: for every call its kind, block, head, the position of its
/// first row, and the number of results.
#[derive(Default)]
struct Asked(Vec<(intgpt2_model::Kind, usize, usize, usize, usize)>);

impl Products for Asked {
    fn linear(&mut self, id: ProductId, w: &[u8], rows: usize, n: usize, x: &[i32], y: &mut [i32]) {
        self.0.push((id.kind, id.layer, id.head, id.first_row, y.len()));
        Direct.linear(id, w, rows, n, x, y);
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
        self.0.push((id.kind, id.layer, id.head, id.first_row, s.len()));
        Direct.scores(id, q, k, d, first, s);
    }

    fn mix(&mut self, id: ProductId, p: &[i32], v: &[i32], d: usize, first: usize, o: &mut [i32]) {
        self.0.push((id.kind, id.layer, id.head, id.first_row, o.len()));
        Direct.mix(id, p, v, d, first, o);
    }
}

#[test]
fn the_products_are_those_the_shape_states() {
    // What the forward pass asks for, call by call, against the sizes of `Config::shape`, in the order of
    // SPEC-0005, section 7.
    use intgpt2_model::Kind::*;
    for name in SYNTH {
        let data = read_bytes(&fixture(name, ".bin"));
        let model = Model::new(&data).unwrap();
        let shape = model.w.cfg.shape();
        let ids = token_file(&fixture(name, ".tokens.txt"))[0].1.clone();
        let (first, new) = (3, ids.len() - 3);
        let mut st = model.start();
        model
            .extend(&mut st, &ids[..first], Logits::None, &mut Direct, &mut NoObserver)
            .unwrap();
        let mut asked = Asked::default();
        model
            .extend(&mut st, &ids[first..], Logits::All, &mut asked, &mut NoObserver)
            .unwrap();
        let mut want = Vec::new();
        for l in 0..shape.n_layer {
            want.push((Attn, l, 0, first, new * shape.attn));
            for h in 0..shape.n_head {
                want.push((Scores, l, h, first, packed_len(first, new)));
                want.push((Mix, l, h, first, new * shape.d_head));
            }
            want.push((Proj, l, 0, first, new * shape.proj));
            want.push((Fc, l, 0, first, new * shape.fc));
            want.push((MlpProj, l, 0, first, new * shape.mlp_proj));
        }
        want.push((Head, shape.n_layer, 0, first, new * shape.vocab));
        assert_eq!(asked.0, want, "{name}");
    }
}

#[test]
fn the_embedding_reads_its_own_matrix_when_untied() {
    for (name, tied) in [
        ("llama3-synth-a", true),
        ("llama3-synth-b", false),
        ("llama3-synth-c", false),
    ] {
        let data = read_bytes(&fixture(name, ".bin"));
        let w = Weights::parse(&data).unwrap();
        assert_eq!(w.cfg.tied, tied, "{name}");
        assert_eq!(
            core::ptr::eq(w.emb_w.as_ptr(), w.head_w.as_ptr()),
            tied,
            "{name}"
        );
        if !tied {
            // EMB_W is the last matrix of the file.
            let at = data.len() - w.cfg.vocab * w.cfg.n_embd;
            assert!(core::ptr::eq(w.emb_w.as_ptr(), data[at..].as_ptr()), "{name}");
        }
    }
}

#[test]
fn greedy_equals_repeated_full_passes() {
    let data = read_bytes(&fixture("llama3-synth-a", ".bin"));
    let model = Model::new(&data).unwrap();
    let vocab = model.w.cfg.vocab;
    let prompt = token_file(&fixture("llama3-synth-a", ".tokens.txt"))[0].1[..5].to_vec();
    let reply = greedy(&model, &prompt, 6, &mut Direct).unwrap();
    let mut seq = prompt.clone();
    for &tok in &reply {
        let mut st = model.start();
        let logits = model
            .extend(&mut st, &seq, Logits::All, &mut Direct, &mut NoObserver)
            .unwrap();
        assert_eq!(prim::argmax(&logits[logits.len() - vocab..]) as u32, tok);
        seq.push(tok);
    }
    assert_eq!(reply.len(), 6);
    let n_ctx = model.w.cfg.n_ctx;
    assert_eq!(
        greedy(&model, &prompt, n_ctx - prompt.len() + 2, &mut Direct),
        Err(Error::Positions)
    );
    assert!(greedy(&model, &prompt, n_ctx - prompt.len() + 1, &mut Direct).is_ok());
}

#[test]
fn the_tracked_greedy_replies() {
    for name in SYNTH {
        let data = read_bytes(&fixture(name, ".bin"));
        let model = Model::new(&data).unwrap();
        let want: Vec<Vec<String>> = lines(&fixture(name, ".greedy.txt"))
            .into_iter()
            .filter(|w| w[0] == "greedy")
            .collect();
        let seqs = token_file(&fixture(name, ".tokens.txt"));
        assert_eq!(want.len(), seqs.len());
        for (w, (ident, ids)) in want.iter().zip(&seqs) {
            let prompt = &ids[..ids.len().min(4)];
            let reply = greedy(&model, prompt, 5, &mut Direct).unwrap();
            assert_eq!(w[1], *ident);
            assert_eq!(reply, ints::<u32>(&w[2..]), "{name} {ident}");
        }
    }
}

#[test]
fn bad_input_is_rejected() {
    let data = read_bytes(&fixture("llama3-synth-a", ".bin"));
    let model = Model::new(&data).unwrap();
    let cfg = model.w.cfg;
    let run = |ids: &[u32]| {
        model.extend(
            &mut model.start(),
            ids,
            Logits::None,
            &mut Direct,
            &mut NoObserver,
        )
    };
    assert_eq!(run(&[]), Err(Error::Positions));
    assert_eq!(run(&vec![0; cfg.n_ctx + 1]), Err(Error::Positions));
    assert_eq!(run(&[cfg.vocab as u32]), Err(Error::Token));
    assert_eq!(run(&[0]), Ok(Vec::new()));
}

#[test]
fn the_two_models_files() {
    // SPEC-0005, section 5.2: the files of Llama 3.2 1B and Llama 3.1 8B with n_ctx 1,024, as
    // convert/tests/test_llama3.py holds the Python layout to them.
    let one = Config {
        n_layer: 16,
        n_head: 32,
        n_kv_head: 8,
        d_head: 64,
        n_embd: 2048,
        n_ctx: 1024,
        vocab: 128256,
        d_mlp: 8192,
        tied: true,
        n_exp: 22528,
        n_silu: 32768,
    };
    let eight = Config {
        n_layer: 32,
        d_head: 128,
        n_embd: 4096,
        d_mlp: 14336,
        tied: false,
        ..one
    };
    assert_eq!(one.file_size(), 1_239_057_356);
    assert_eq!(eight.file_size(), 8_038_383_436);
    assert_eq!(one.kv_of(31), 7);
    assert_eq!(eight.r1(), 6144);
}

fn rejected(data: &[u8]) -> Error {
    match Weights::parse(data) {
        Ok(_) => panic!("an invalid file was accepted"),
        Err(e) => e,
    }
}

#[test]
fn invalid_weights_files_are_rejected() {
    let good = read_bytes(&fixture("llama3-synth-c", ".bin"));
    let cfg = Weights::parse(&good).unwrap().cfg;
    assert_eq!(good.len(), cfg.file_size());
    let patched = |offset: usize, value: u32| {
        let mut data = good.clone();
        data[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        data
    };
    assert_eq!(rejected(&good[..good.len() - 1]), Error::Length);
    let mut longer = good.clone();
    longer.push(0);
    assert_eq!(rejected(&longer), Error::Length);
    assert_eq!(rejected(&good[..10]), Error::Magic);
    // A file of another specification is not one of this, and the other way round.
    for other in ["tests/fixtures/synth-c.bin", "tests/fixtures/gemma3-synth-c.bin"] {
        assert_eq!(rejected(&read_bytes(other)), Error::Magic, "{other}");
    }
    assert!(matches!(intgpt2_model::Weights::parse(&good), Err(Error::Magic)));
    assert!(matches!(intgemma3_model::Weights::parse(&good), Err(Error::Magic)));

    // The header: the fields lie at 8 + 4 * index, in the order of SPEC-0005, section 5.1.
    let field = |index: usize| 8 + 4 * index;
    assert_eq!(rejected(&patched(field(0), 2)), Error::Header("version"));
    assert_eq!(rejected(&patched(field(1), 257)), Error::Header("n_layer"));
    assert_eq!(rejected(&patched(field(3), 3)), Error::Header("n_kv_head"));
    assert_eq!(rejected(&patched(field(3), 0)), Error::Header("n_kv_head"));
    assert_eq!(rejected(&patched(field(4), 7)), Error::Header("d_head"));
    assert_eq!(rejected(&patched(field(4), 1026)), Error::Header("d_head"));
    assert_eq!(rejected(&patched(field(5), 16385)), Error::Header("n_embd"));
    assert_eq!(rejected(&patched(field(9), 2)), Error::Header("tied"));
    assert_eq!(rejected(&patched(field(11), 31)), Error::Header("n_silu"));
    assert_eq!(rejected(&patched(56, 1)), Error::Header("reserved"));
    // Tied or not changes the file's length.
    assert_eq!(rejected(&patched(field(9), 1)), Error::Length);

    // The body. Offsets follow the layout of section 5.2.
    let (d, f) = (cfg.n_embd, cfg.d_mlp);
    let (h, g, v) = (cfg.n_head, cfg.n_kv_head, cfg.vocab);
    let word = |index: usize| HEADER_BYTES + 4 * index;
    let table = cfg.n_ctx * cfg.d_head / 2;
    let rot = cfg.n_exp + cfg.n_silu;
    let layer0 = rot + 2 * table;
    let n1_eps = layer0;
    let attn_k = n1_eps + 1 + d;
    let q_shift = attn_k + 1 + cfg.r1();
    let k_shift = q_shift + h;
    let score_k = k_shift + g + h;
    let proj_k = score_k + h;
    let n2_eps = proj_k + 1 + d;
    let fc_k = n2_eps + 1 + d;
    let mproj_k = fc_k + 1 + 2 * f;
    let layer_len = mproj_k + 1 + d - layer0;
    assert_eq!(layer_len, cfg.r1() + 2 * f + 4 * d + 3 * h + g + 6);
    let nf_eps = layer0 + cfg.n_layer * layer_len;
    let head_k = nf_eps + 1 + d;
    let emb_k = head_k + 1 + v;
    let cases: [(usize, u32, &str); 18] = [
        (0, (1 << 30) - 1, "exp"),
        (1, (1 << 30) + 1, "exp"),
        (rot, (1 << 20) + 1, "rot_cos"),
        (rot + table, (-(1i32 << 20) - 1) as u32, "rot_sin"),
        (n1_eps, 0, "n1_eps"),
        (n2_eps + layer_len, u32::MAX, "n2_eps"),
        (nf_eps, 0, "nf_eps"),
        (attn_k, 30, "attn_k"),
        (q_shift, 0, "q_shift"),
        (k_shift + layer_len, 63, "k_shift"),
        (score_k, 0, "score_k"),
        (proj_k, 63, "proj_k"),
        (fc_k, 30, "fc_k"),
        (mproj_k + layer_len, 30, "mproj_k"),
        (head_k, 30, "head_k"),
        (emb_k, 0, "emb_k"),
        (emb_k + 1, 1 << 24, "emb_m"),
        (emb_k + 1 + v, (-(1i32 << 24)) as u32, "emb_c"),
    ];
    for (index, value, name) in cases {
        assert_eq!(rejected(&patched(word(index), value)), Error::Value(name), "{name}");
    }
    // The valid extremes are accepted.
    assert!(Weights::parse(&patched(word(attn_k), 31)).is_ok());
    assert!(Weights::parse(&patched(word(q_shift), 62)).is_ok());
    assert!(Weights::parse(&patched(word(rot), 1 << 20)).is_ok());
    assert!(Weights::parse(&patched(word(rot), (-(1i32 << 20)) as u32)).is_ok());
    assert!(Weights::parse(&patched(word(n1_eps), i32::MAX as u32)).is_ok());
    assert!(Weights::parse(&patched(word(emb_k + 1), (1 << 24) - 1)).is_ok());
}
