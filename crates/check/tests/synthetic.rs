//! Mode checked, natively, on the small synthetic models of `tests/fixtures/`.
//!
//! For every request: the recorded hints are the ones the NumPy forward pass gives (count, SHA-256,
//! seed and digest in `tests/fixtures/NAME.hints.txt`, written by `convert/intgpt2/checkvec.py`); the
//! forward pass with every product taken from the hints and checked gives the logits of the
//! forward pass that computes its products; and a changed hint is rejected.
//!
//! The digest of the hints is SP1's Poseidon2 since milestone M7, which this workspace cannot
//! compute: the tests take it from `tests/vectors/digests.txt` (`common::Recorded`), which
//! `crates/sp1` writes, and use a stand-in for hints whose digest is not recorded there.

mod common;

use common::{digest32, fixture, hex, lines, sha256, Recorded, Request, SYNTH};
use intgpt2_check::{
    hint_len, hints_from_bytes, hints_to_bytes, run, Checked, Failure, NoMarks, Recording, Seed,
    Stats, ValuesDigest,
};
use intgpt2_model::{Direct, Kind, Model, SEMANTICS_ID};

/// The hints of a request and the logits at its reply positions, from the plain products.
fn witness(model: &Model, req: &Request) -> (Vec<i32>, Vec<i32>) {
    let mut direct = Direct;
    let mut rec = Recording::new(&mut direct);
    let logits = run(model, &req.prompt, &req.reply, &mut rec).unwrap();
    (rec.hints, logits)
}

fn seed_of(data: &[u8], req: &Request, hints: &[i32]) -> Seed {
    Seed::new(
        &sha256(data),
        SEMANTICS_ID.as_bytes(),
        &req.prompt,
        &req.reply,
        &Recorded::load().digest(hints),
    )
}

/// Mode checked as the guest runs it: the seed from the digest of the hints, then the forward
/// pass with every product checked. Returns the logits at the reply positions.
fn checked(
    model: &Model,
    data: &[u8],
    req: &Request,
    hints: &[i32],
) -> Result<(Vec<i32>, Stats), Failure> {
    let seed = seed_of(data, req, hints);
    let mut prod = Checked::new(
        seed,
        hints,
        &model.w.cfg,
        req.prompt.len(),
        req.reply.len(),
        NoMarks,
    )?;
    let logits = run(model, &req.prompt, &req.reply, &mut prod).unwrap();
    Ok((logits, prod.finish()?))
}

#[test]
fn hints_are_the_ones_of_the_numpy_reference() {
    for name in SYNTH {
        let (data, requests) = fixture(name);
        let model = Model::new(&data).unwrap();
        let recorded = lines(&format!("tests/fixtures/{name}.hints.txt"));
        assert_eq!(recorded.len(), requests.len(), "{name}");
        for (req, w) in requests.iter().zip(&recorded) {
            assert_eq!(
                (w[0].as_str(), w[1].as_str()),
                ("hints", req.ident.as_str())
            );
            let (hints, _) = witness(&model, req);
            let bytes = hints_to_bytes(&hints);
            assert_eq!(
                hints.len(),
                w[3].parse::<usize>().unwrap(),
                "{name} {}",
                req.ident
            );
            assert_eq!(
                Some(hints.len()),
                hint_len(&model.w.cfg, req.prompt.len(), req.reply.len())
            );
            assert_eq!(hex(&sha256(&bytes)), w[5], "{name} {}", req.ident);
            // The digest of the fixture is the one crates/sp1 recorded for these hints, and the
            // seed the NumPy side derived from it is the one this crate derives.
            assert_eq!(w[8], "digest");
            assert_eq!(
                Recorded::load().get(&hints),
                Some(digest32(&w[9])),
                "{name} {}",
                req.ident
            );
            assert_eq!(
                seed_of(&data, req, &hints).0,
                digest32(&w[7]),
                "{name} {}",
                req.ident
            );
            assert_eq!(hints_from_bytes(&bytes), Some(hints));
            assert_eq!(hints_from_bytes(&bytes[1..]), None);
        }
    }
}

#[test]
fn honest_hints_pass_and_give_the_logits_of_the_plain_forward_pass() {
    for name in SYNTH {
        let (data, requests) = fixture(name);
        let model = Model::new(&data).unwrap();
        let cfg = model.w.cfg;
        for req in &requests {
            let (hints, plain) = witness(&model, req);
            let (logits, stats) = checked(&model, &data, req, &hints)
                .unwrap_or_else(|f| panic!("{name} {}: {f:?}", req.ident));
            assert_eq!(logits, plain, "{name} {}", req.ident);
            assert_eq!(logits.len(), req.reply.len() * cfg.vocab);

            // What was counted is what the dimensions give (SPEC-0002, section 5).
            let (d, f, h, dh) = (cfg.n_embd, cfg.d_mlp, cfg.n_head, cfg.d_head());
            let (t, r) = (req.prompt.len() + req.reply.len(), req.reply.len());
            let pairs = t * (t + 1) / 2;
            let weights = cfg.n_layer * (3 * d * d + d * d + f * d + d * f) + cfg.vocab * d;
            let rows =
                cfg.n_layer * t * ((d + 3 * d) + (d + d) + (d + f) + (f + d)) + r * (d + cfg.vocab);
            let attention = 2 * cfg.n_layer * h * (2 * t * dh + pairs);
            let challenges =
                cfg.n_layer * (3 * d + d + f + d) + cfg.vocab + cfg.n_layer * h * (t + dh);
            assert_eq!(
                stats,
                Stats {
                    hints: hints.len() as u64,
                    challenges: challenges as u64,
                    weight_pass: weights as u64,
                    linear_rows: rows as u64,
                    attention: attention as u64,
                },
                "{name} {}",
                req.ident
            );
        }
    }
}

#[test]
fn every_changed_hint_is_rejected() {
    // One request per model, the one with the shortest prompt, and its hinted values changed by
    // one in turn: every value in an optimised build, every eleventh in a build with overflow
    // checks, which runs the forward pass far more slowly.
    let stride = if cfg!(debug_assertions) { 11 } else { 1 };
    for name in SYNTH {
        let (data, requests) = fixture(name);
        let model = Model::new(&data).unwrap();
        let req = requests.iter().min_by_key(|r| r.prompt.len()).unwrap();
        let (hints, _) = witness(&model, req);
        let mut seen = std::collections::BTreeSet::new();
        for at in (0..hints.len()).step_by(stride) {
            let mut wrong = hints.clone();
            wrong[at] = wrong[at].wrapping_add(if at % 2 == 0 { 1 } else { -1 });
            match checked(&model, &data, req, &wrong) {
                Err(Failure::Check { request: 0, kind, .. }) => {
                    seen.insert(format!("{kind:?}"));
                }
                other => panic!(
                    "{name} {}: hint {at} changed, got {:?}",
                    req.ident,
                    other.map(|_| ())
                ),
            }
        }
        // Every kind of product was hit.
        assert_eq!(seen.len(), 7, "{name}: {seen:?}");
    }
}

#[test]
fn the_failure_names_the_product_and_the_position() {
    let (data, requests) = fixture("synth-a");
    let model = Model::new(&data).unwrap();
    let cfg = model.w.cfg;
    let req = &requests[0];
    let (p, r) = (req.prompt.len(), req.reply.len());
    assert!(p > 2 && r > 2);
    let (hints, _) = witness(&model, req);
    let d = cfg.n_embd;

    // The very first hint: product 1 of block 0, position 0.
    let mut wrong = hints.clone();
    wrong[0] += 1;
    assert_eq!(
        checked(&model, &data, req, &wrong).unwrap_err(),
        Failure::Check {
            request: 0,
            kind: Kind::Attn,
            block: 0,
            head: 0,
            position: 0
        }
    );
    // The same product at the second position of the first call.
    let mut wrong = hints.clone();
    wrong[3 * d] -= 1;
    assert_eq!(
        checked(&model, &data, req, &wrong).unwrap_err(),
        Failure::Check {
            request: 0,
            kind: Kind::Attn,
            block: 0,
            head: 0,
            position: 1
        }
    );
    // The first score of head 0: it follows the (p - 1) * 3d results of product 1.
    let mut wrong = hints.clone();
    wrong[(p - 1) * 3 * d] += 1;
    assert_eq!(
        checked(&model, &data, req, &wrong).unwrap_err(),
        Failure::Check {
            request: 0,
            kind: Kind::Scores,
            block: 0,
            head: 0,
            position: 0
        }
    );
    // The last hint is a result of the last block's second MLP product at the last position,
    // which the third call processes.
    let mut wrong = hints.clone();
    *wrong.last_mut().unwrap() += 1;
    assert_eq!(
        checked(&model, &data, req, &wrong).unwrap_err(),
        Failure::Check {
            request: 0,
            kind: Kind::MlpProj,
            block: cfg.n_layer - 1,
            head: 0,
            position: p + r - 1
        }
    );
}

#[test]
fn hints_of_another_length_are_rejected_before_anything_is_checked() {
    let (data, requests) = fixture("synth-a");
    let model = Model::new(&data).unwrap();
    let req = &requests[0];
    let (hints, _) = witness(&model, req);
    let expected = Some(hints.len());
    let mut longer = hints.clone();
    longer.push(0);
    for other in [&hints[..hints.len() - 1], &longer[..], &[][..]] {
        assert_eq!(
            checked(&model, &data, req, other).map(|_| ()).unwrap_err(),
            Failure::Length {
                expected,
                found: other.len()
            }
        );
    }
    // The hints of another request of the same model, when their number differs.
    let other = requests
        .iter()
        .find(|r| r.prompt.len() != req.prompt.len())
        .unwrap();
    let (other_hints, _) = witness(&model, other);
    assert!(matches!(
        checked(&model, &data, req, &other_hints).map(|_| ()),
        Err(Failure::Length { .. })
    ));
}

#[test]
fn hints_of_another_request_of_the_same_shape_are_rejected() {
    // Two requests with the same numbers of tokens have hints of the same length; the hints of
    // one are not the products of the other.
    for name in SYNTH {
        let (data, requests) = fixture(name);
        let model = Model::new(&data).unwrap();
        let same: Vec<&Request> = requests.iter().filter(|r| r.prompt.len() == 4).collect();
        assert!(same.len() >= 2, "{name}");
        let (hints, _) = witness(&model, same[1]);
        assert!(matches!(
            checked(&model, &data, same[0], &hints).map(|_| ()),
            Err(Failure::Check { .. })
        ));
    }
}

#[test]
fn hints_must_all_be_used_and_must_not_run_out() {
    let (data, requests) = fixture("synth-a");
    let model = Model::new(&data).unwrap();
    let req = &requests[0];
    let (hints, _) = witness(&model, req);
    let seed = seed_of(&data, req, &hints);
    let (p, r) = (req.prompt.len(), req.reply.len());

    // A forward pass that stops early leaves hints over.
    let prod = Checked::new(seed, &hints, &model.w.cfg, p, r, NoMarks).unwrap();
    assert_eq!(prod.finish(), Err(Failure::Unused { left: hints.len() }));

    // The forward pass run a second time asks for hints that are not there.
    let mut prod = Checked::new(seed, &hints, &model.w.cfg, p, r, NoMarks).unwrap();
    run(&model, &req.prompt, &req.reply, &mut prod).unwrap();
    let _ = run(&model, &req.prompt, &req.reply, &mut prod);
    assert_eq!(
        prod.finish(),
        Err(Failure::Order {
            kind: Kind::Attn,
            block: 0,
            head: 0
        })
    );

    // A forward pass over more positions than the request has does not pass either.
    let mut prod = Checked::new(seed, &hints, &model.w.cfg, p, r, NoMarks).unwrap();
    let mut longer = req.reply.clone();
    longer.push(req.reply[0]);
    let _ = run(&model, &req.prompt, &longer, &mut prod);
    assert!(prod.finish().is_err());
}

#[test]
#[should_panic(expected = "mode checked rejects")]
fn the_guest_setting_panics_at_the_first_failure() {
    let (data, requests) = fixture("synth-a");
    let model = Model::new(&data).unwrap();
    let req = &requests[0];
    let (mut hints, _) = witness(&model, req);
    hints[0] += 1;
    let seed = seed_of(&data, req, &hints);
    let (p, r) = (req.prompt.len(), req.reply.len());
    let mut prod = Checked::new(seed, &hints, &model.w.cfg, p, r, NoMarks)
        .unwrap()
        .panic_on_failure();
    let _ = run(&model, &req.prompt, &req.reply, &mut prod);
}
