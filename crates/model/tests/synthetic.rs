//! The forward pass on the three synthetic models of `tests/fixtures/`, against the values the
//! NumPy reference wrote there (`convert/intgpt2/synth.py`): every logit and, to locate a
//! difference, the residual stream after every half block.

mod common;

use common::{ints, lines, read_bytes, token_file, SYNTH};
use intgpt2_model::weights::HEADER_BYTES;
use intgpt2_model::{
    greedy, prim, Direct, Error, Logits, Model, NoObserver, Observer, Stage, Weights,
};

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
        let data = read_bytes(&format!("tests/fixtures/{name}.bin"));
        let model = Model::new(&data).unwrap();
        let (d, vocab) = (model.w.cfg.n_embd, model.w.cfg.vocab);
        let want_logits = lines(&format!("tests/fixtures/{name}.logits.txt"));
        let want_trace = lines(&format!("tests/fixtures/{name}.trace.txt"));
        let (mut li, mut ti, mut compared) = (0, 0, 0);
        for (ident, ids) in token_file(&format!("tests/fixtures/{name}.tokens.txt")) {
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
        assert!(compared >= 1000, "{name}: only {compared} logits compared");
    }
}

#[test]
fn a_position_does_not_depend_on_later_tokens() {
    for name in SYNTH {
        let data = read_bytes(&format!("tests/fixtures/{name}.bin"));
        let model = Model::new(&data).unwrap();
        let vocab = model.w.cfg.vocab;
        let ids = token_file(&format!("tests/fixtures/{name}.tokens.txt"))[0]
            .1
            .clone();
        let mut st = model.start();
        let whole = model
            .extend(&mut st, &ids, Logits::All, &mut Direct, &mut NoObserver)
            .unwrap();

        // The same tokens in pieces of 1, 2, 3, ... positions.
        let mut st = model.start();
        let (mut parts, mut at, mut step) = (Vec::new(), 0, 1);
        while at < ids.len() {
            let end = (at + step).min(ids.len());
            parts.extend(
                model
                    .extend(
                        &mut st,
                        &ids[at..end],
                        Logits::All,
                        &mut Direct,
                        &mut NoObserver,
                    )
                    .unwrap(),
            );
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
        let mut st = model.start();
        let other = model
            .extend(&mut st, &mixed, Logits::All, &mut Direct, &mut NoObserver)
            .unwrap();
        assert!(
            other[..cut * vocab] == whole[..cut * vocab],
            "{name}: prefix"
        );
        if name == "synth-a" {
            // In the two stress models the clamps can make every position look alike.
            assert!(
                other[cut * vocab..] != whole[cut * vocab..],
                "{name}: the changed tokens changed nothing"
            );
        }

        // Logits::Last is the last row of Logits::All.
        let mut st = model.start();
        let last = model
            .extend(&mut st, &ids, Logits::Last, &mut Direct, &mut NoObserver)
            .unwrap();
        assert!(last[..] == whole[whole.len() - vocab..], "{name}: last row");
    }
}

#[test]
fn greedy_equals_repeated_full_passes() {
    let data = read_bytes("tests/fixtures/synth-a.bin");
    let model = Model::new(&data).unwrap();
    let vocab = model.w.cfg.vocab;
    let prompt = token_file("tests/fixtures/synth-a.tokens.txt")[0].1[..5].to_vec();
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
    // One position too many.
    let n_ctx = model.w.cfg.n_ctx;
    assert_eq!(
        greedy(&model, &prompt, n_ctx - prompt.len() + 2, &mut Direct),
        Err(Error::Positions)
    );
    assert!(greedy(&model, &prompt, n_ctx - prompt.len() + 1, &mut Direct).is_ok());
}

#[test]
fn bad_input_is_rejected() {
    let data = read_bytes("tests/fixtures/synth-a.bin");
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

fn rejected(data: &[u8]) -> Error {
    match Weights::parse(data) {
        Ok(_) => panic!("an invalid file was accepted"),
        Err(e) => e,
    }
}

#[test]
fn invalid_weights_files_are_rejected() {
    let good = read_bytes("tests/fixtures/synth-c.bin");
    assert!(Weights::parse(&good).is_ok());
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
    let mut magic = good.clone();
    magic[6] = b'3';
    assert_eq!(rejected(&magic), Error::Magic);
    assert_eq!(rejected(&patched(8, 2)), Error::Header("version"));
    assert_eq!(rejected(&patched(36, 0)), Error::Header("ln_eps"));
    assert_eq!(rejected(&patched(36, 1 << 31)), Error::Header("ln_eps"));
    assert_eq!(rejected(&patched(20, 13)), Error::Header("n_embd"));
    assert_eq!(rejected(&patched(52, 1)), Error::Header("reserved"));
    assert_eq!(
        rejected(&patched(HEADER_BYTES, (1 << 30) - 1)),
        Error::Value("exp")
    );
    assert_eq!(
        rejected(&patched(HEADER_BYTES + 4, (1 << 30) + 1)),
        Error::Value("exp")
    );
    assert_eq!(
        rejected(&patched(HEADER_BYTES + 4, u32::MAX)),
        Error::Value("exp")
    );

    // Shifts and embedding multipliers out of range. Offsets follow the layout of section 5.2.
    let cfg = Weights::parse(&good).unwrap().cfg;
    let (d, f, h, v) = (cfg.n_embd, cfg.d_mlp, cfg.n_head, cfg.vocab);
    let word = |index: usize| HEADER_BYTES + 4 * index;
    let layer0 = cfg.n_exp + cfg.n_gelu + cfg.n_ctx * d;
    let attn_k = layer0 + 2 * d;
    let score_k = attn_k + 1 + 6 * d + h;
    let proj_k = score_k + h;
    let fc_k = proj_k + 1 + 2 * d + 2 * d;
    let mproj_k = fc_k + 1 + 2 * f;
    let layer_len = mproj_k + 1 + 2 * d - layer0;
    let head_k = layer0 + cfg.n_layer * layer_len + 2 * d;
    let emb_k = head_k + 1 + v;
    assert_eq!(rejected(&patched(word(attn_k), 30)), Error::Value("attn_k"));
    assert_eq!(rejected(&patched(word(attn_k), 63)), Error::Value("attn_k"));
    assert_eq!(
        rejected(&patched(word(score_k), 0)),
        Error::Value("score_k")
    );
    assert_eq!(rejected(&patched(word(proj_k), 30)), Error::Value("proj_k"));
    assert_eq!(rejected(&patched(word(fc_k), 63)), Error::Value("fc_k"));
    assert_eq!(
        rejected(&patched(word(mproj_k + layer_len), 30)),
        Error::Value("mproj_k")
    );
    assert_eq!(rejected(&patched(word(head_k), 30)), Error::Value("head_k"));
    assert_eq!(rejected(&patched(word(emb_k), 0)), Error::Value("emb_k"));
    assert_eq!(rejected(&patched(word(emb_k), 63)), Error::Value("emb_k"));
    assert_eq!(
        rejected(&patched(word(emb_k + 1), 1 << 24)),
        Error::Value("emb_m")
    );
    assert_eq!(
        rejected(&patched(word(emb_k + 1 + v), (-(1i32 << 24)) as u32)),
        Error::Value("emb_c")
    );
    // The valid extremes are accepted.
    assert!(Weights::parse(&patched(word(attn_k), 31)).is_ok());
    assert!(Weights::parse(&patched(word(emb_k + 1), (1 << 24) - 1)).is_ok());
}
