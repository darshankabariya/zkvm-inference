//! The native side of the tamper tests (milestone M4) on the synthetic models of
//! `tests/fixtures/`: the order of the hints written out from SPEC-0002 is the order the forward
//! pass asks for; every hinted value of a request, changed in turn, is rejected by the check of
//! its own product, block, head and position; and every tamper case ends natively for the reason
//! the case expects. The guest runs the same cases in `crates/sp1/tests/tamper.rs`.
//!
//! No security claim: these tests show that the changes they make are rejected, and nothing about
//! changes that were not made. The native check and the guest share `crates/check`, which is why
//! a sweep made here says something about the guest; it is not a run of the guest.

use std::path::PathBuf;
use std::process::Command;

use intgpt2_check::{hint_len, Failure};
use intgpt2_claim::{Claim, MODE_CHECKED};
use intgpt2_host::tamper::{
    downstream, native, sample, sample_per_kind, sweep, Base, Expect, HintChange, Layout, Place,
    Reason, SplitMix64, Twist, KINDS, SWEEP_SEED, TWISTS,
};
use intgpt2_host::{commitment, parse_token_file, witness, Threaded};
use intgpt2_model::{Config, Direct, Kind, Model, ProductId, Products, SEMANTICS_ID};

const SYNTH: [&str; 3] = ["synth-a", "synth-b", "synth-c"];
// As in convert/intgpt2/synth.py.
const GREEDY_PROMPT: usize = 4;

/// The names of the tamper cases, in the order `Base::cases` gives them.
const CASES: [&str; 29] = [
    "weight-first-byte",
    "weight-middle-byte",
    "weight-last-byte",
    "hints-one-byte-short",
    "hints-one-value-short",
    "hints-one-value-long",
    "hint-first-value",
    "hint-absorbed",
    "hints-neighbours-exchanged",
    "hints-far-apart-exchanged",
    "prompt-first-token-old-hints",
    "hint-product-1",
    "hint-product-2",
    "hint-product-3",
    "hint-product-4",
    "hint-product-5",
    "hint-product-6",
    "prompt-last-token-old-hints",
    "reply-first-token-old-hints",
    "reply-middle-token-old-hints",
    "hint-product-7",
    "reply-last-token-old-hints",
    "hint-last-value",
    "prompt-token-hints-made-again",
    "reply-first-token-hints-made-again",
    "reply-middle-token-hints-made-again",
    "reply-last-token-hints-made-again",
    "another-model-with-its-own-commitment",
    "control",
];

fn path(rel: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join(rel)
}

fn text(rel: &str) -> String {
    std::fs::read_to_string(path(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The weights file of a synthetic model and, for every sequence, the claim in mode checked made
/// of its first four tokens and its recorded greedy reply.
fn fixture(name: &str) -> (Vec<u8>, Vec<(String, Claim)>) {
    let data = std::fs::read(path(&format!("tests/fixtures/{name}.bin"))).unwrap();
    let sequences = parse_token_file(&text(&format!("tests/fixtures/{name}.tokens.txt"))).unwrap();
    let mut claims = Vec::new();
    for line in text(&format!("tests/fixtures/{name}.greedy.txt")).lines() {
        let words: Vec<&str> = line.split(' ').collect();
        if words[0] != "greedy" {
            continue;
        }
        let (_, ids) = sequences.iter().find(|(id, _)| id == words[1]).unwrap();
        claims.push((
            words[1].to_string(),
            Claim {
                mode: MODE_CHECKED,
                commitment: commitment(&data),
                semantics: SEMANTICS_ID.as_bytes().to_vec(),
                prompt: ids[..ids.len().min(GREEDY_PROMPT)].to_vec(),
                reply: words[2..].iter().map(|w| w.parse().unwrap()).collect(),
            },
        ));
    }
    (data, claims)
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
        let (data, claims) = fixture(name);
        let model = Model::new(&data).unwrap();
        for (ident, claim) in &claims {
            let (p, r) = (claim.prompt.len(), claim.reply.len());
            let layout = Layout::new(&model.w.cfg, p, r);
            let mut calls = Calls(Vec::new());
            intgpt2_check::run(&model, &claim.prompt, &claim.reply, &mut calls).unwrap();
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
            assert_eq!(Some(layout.len), hint_len(&model.w.cfg, p, r));
            seen += 1;
        }
    }
    // The requests of the fixtures, one of them with a prompt of one token, which has two calls.
    assert_eq!(seen, 12);
}

#[test]
fn the_order_has_the_number_of_hints_of_gpt2() {
    let cfg = Config {
        n_layer: 12,
        n_head: 12,
        n_embd: 768,
        n_ctx: 1024,
        vocab: 50257,
        d_mlp: 3072,
        ln_eps: 10,
        n_exp: 22528,
        n_gelu: 16384,
    };
    assert_eq!(Layout::new(&cfg, 16, 16).len, 3_829_264);
    assert_eq!(Layout::new(&cfg, 512, 512).len, 195_674_624);
    assert_eq!(Layout::new(&cfg, 1, 1).len, hint_len(&cfg, 1, 1).unwrap());
}

#[test]
fn every_hint_has_one_place_and_every_place_one_hint() {
    for name in SYNTH {
        let (data, claims) = fixture(name);
        let cfg = Model::new(&data).unwrap().w.cfg;
        for (ident, claim) in &claims {
            let layout = Layout::new(&cfg, claim.prompt.len(), claim.reply.len());
            let mut last: Option<Place> = None;
            for index in 0..layout.len {
                let place = layout.place(index);
                assert_eq!(layout.index(place), Some(index), "{name} {ident} {index}");
                assert_ne!(Some(place), last, "{name} {ident} {index}");
                last = Some(place);
            }
            // A place the request does not have.
            let beyond = Place {
                position: claim.prompt.len() + claim.reply.len(),
                ..layout.place(0)
            };
            assert_eq!(layout.index(beyond), None);
            // The head is evaluated at the positions that predict a reply token and nowhere else.
            let head = |position| Place {
                kind: Kind::Head,
                block: cfg.n_layer,
                head: 0,
                position,
                entry: 0,
            };
            let (p, r) = (claim.prompt.len(), claim.reply.len());
            assert!(layout.index(head(p - 1)).is_some());
            assert!(layout.index(head(p + r - 2)).is_some());
            assert_eq!(layout.index(head(p + r - 1)), None);
            if p > 1 {
                assert_eq!(layout.index(head(p - 2)), None);
            }
        }
    }
}

#[test]
fn every_changed_hint_is_rejected_by_the_check_of_its_place() {
    // One request per model: the first, a prompt of four tokens and a reply of five. Every
    // hinted value in an optimised build, in the four ways of `TWISTS`; every sixty-first value
    // in a build with overflow checks, which runs the forward pass and the hashes far more
    // slowly. A changed value may be any 32-bit word: the forward pass goes on with it after the
    // failed check, where the guest stops, and must not overflow on the way.
    let stride = if cfg!(debug_assertions) { 61 } else { 1 };
    // The three models side by side: each sweep is one thread.
    std::thread::scope(|scope| {
        for name in SYNTH {
            scope.spawn(move || {
                let (data, claims) = fixture(name);
                let base = Base::new(&data, &claims[0].1).unwrap();
                let indices: Vec<usize> = (0..base.hints.len()).step_by(stride).collect();
                let found = sweep(&base, indices.iter().copied(), &TWISTS, SWEEP_SEED);
                assert_eq!(found.tried, 4 * indices.len() as u64, "{name}");
                assert_eq!(
                    found.as_expected, found.tried,
                    "{name}: {:#?}",
                    found.otherwise
                );
                assert!(found.otherwise.is_empty(), "{name}");
                // Every kind of product was hit, in every way.
                assert!(found.by_kind.iter().all(|n| *n > 0), "{name}: {found:?}");
                assert!(found.by_twist.iter().all(|(tried, ok)| tried == ok));
            });
        }
    });
}

#[test]
fn a_sweep_notices_a_value_that_is_not_changed() {
    // The sweep must not pass when a set of hints is accepted. Here the "change" is none: the
    // generator's word is replaced by the honest value, so the native check accepts.
    let (data, claims) = fixture("synth-c");
    let base = Base::new(&data, &claims[0].1).unwrap();
    let mut honest = Base::new(&data, &claims[0].1).unwrap();
    // A base whose recorded hints differ from the true ones in one value: changing that value
    // back by one gives the honest hints.
    honest.hints[5] = honest.hints[5].wrapping_sub(1);
    let found = sweep(&honest, [5], &[Twist::PlusOne], SWEEP_SEED);
    assert_eq!((found.tried, found.as_expected), (1, 0));
    assert_eq!(found.otherwise.len(), 1);
    assert!(
        found.otherwise[0].contains("Ok(())"),
        "{:?}",
        found.otherwise
    );
    // And the same value of the true base is rejected.
    let found = sweep(&base, [5], &[Twist::PlusOne], SWEEP_SEED);
    assert_eq!((found.tried, found.as_expected), (1, 1));
}

#[test]
fn the_sample_is_made_again_from_its_seed() {
    let a = sample(3380, 64, &mut SplitMix64(SWEEP_SEED));
    let b = sample(3380, 64, &mut SplitMix64(SWEEP_SEED));
    assert_eq!(a, b);
    assert_eq!(a.len(), 64);
    assert!(a.windows(2).all(|w| w[0] < w[1]));
    assert!(a.iter().all(|i| *i < 3380));
    assert_ne!(a, sample(3380, 64, &mut SplitMix64(SWEEP_SEED + 1)));
    // More asked for than there are: every index once.
    assert_eq!(sample(5, 9, &mut SplitMix64(1)), vec![0, 1, 2, 3, 4]);
    // A sample per kind of product has that many values of each kind, whatever their share of
    // the hints: here for GPT-2 124M, where a kind is between a thousandth and a third of them.
    let cfg = Config {
        n_layer: 12,
        n_head: 12,
        n_embd: 768,
        n_ctx: 1024,
        vocab: 50257,
        d_mlp: 3072,
        ln_eps: 10,
        n_exp: 22528,
        n_gelu: 16384,
    };
    let layout = Layout::new(&cfg, 16, 16);
    let picked = sample_per_kind(&layout, 3, &mut SplitMix64(SWEEP_SEED));
    assert_eq!(picked.len(), 21);
    assert!(picked.windows(2).all(|w| w[0] < w[1]));
    for kind in KINDS {
        let of_kind = picked
            .iter()
            .filter(|i| layout.place(**i).kind == kind)
            .count();
        assert_eq!(of_kind, 3, "{kind:?}");
    }
    assert_eq!(
        picked,
        sample_per_kind(&layout, 3, &mut SplitMix64(SWEEP_SEED))
    );
    // A changed value is never the value itself.
    let mut rng = SplitMix64(7);
    for twist in TWISTS {
        for value in [0, 1, -1, i32::MAX, i32::MIN, 12345] {
            assert_ne!(twist.apply(value, &mut rng), value, "{twist:?} {value}");
        }
    }
}

#[test]
fn every_tamper_case_ends_natively_as_expected() {
    for name in SYNTH {
        let (data, claims) = fixture(name);
        let base = Base::new(&data, &claims[0].1).unwrap();
        let cases = base.cases().unwrap();
        let names: Vec<&str> = cases.iter().map(|c| c.name).collect();
        // synth-b and synth-c write one token whatever the prompt is. For them no changed prompt
        // token makes the old reply wrong, and the case with a changed prompt and hints made
        // again is a true claim, which must be accepted.
        let one_reply = name != "synth-a";
        let mut want = CASES.to_vec();
        if one_reply {
            assert_eq!(want[23], "prompt-token-hints-made-again");
            want[23] = "another-prompt-with-the-same-reply";
        }
        assert_eq!(names, want, "{name}");
        let (mut stops, mut accepts) = (0, 0);
        for case in &cases {
            let inputs = base.inputs(&case.change).unwrap();
            let found = native(&inputs.weights, &inputs.claim, &inputs.hint_bytes);
            match (&case.expect, found) {
                (Expect::Accept, Ok(_)) => accepts += 1,
                (Expect::Stop(want), Err(reason)) => {
                    assert_eq!(*want, reason, "{name} {}", case.name);
                    // The guest has a message for every reason a case expects.
                    assert!(want.guest_message().is_some(), "{name} {}", case.name);
                    stops += 1;
                }
                (want, found) => panic!(
                    "{name} {}: expected {want}, found {:?}",
                    case.name,
                    found.map(|_| ())
                ),
            }
        }
        assert_eq!(
            (stops, accepts),
            if one_reply { (26, 3) } else { (27, 2) },
            "{name}"
        );

        // What the cases cover, by the requirement that must refuse: the commitment, the length
        // of the hints, a check of each of the seven kinds of product, the top-token rule.
        let reasons: Vec<&Reason> = cases
            .iter()
            .filter_map(|c| match &c.expect {
                Expect::Stop(reason) => Some(reason),
                Expect::Accept => None,
            })
            .collect();
        let count = |f: &dyn Fn(&Reason) -> bool| reasons.iter().filter(|r| f(r)).count();
        assert_eq!(count(&|r| *r == Reason::Commitment), 3);
        assert_eq!(count(&|r| *r == Reason::HintBytes), 1);
        assert_eq!(
            count(&|r| matches!(r, Reason::Hints(Failure::Length { .. }))),
            2
        );
        assert_eq!(
            count(&|r| matches!(r, Reason::Reply(_))),
            if one_reply { 3 } else { 4 }
        );
        for kind in KINDS {
            assert!(
                count(
                    &|r| matches!(r, Reason::Hints(Failure::Check { kind: k, .. }) if *k == kind)
                ) >= 1,
                "{name}: no case fails a check of {kind:?}"
            );
        }
        // The control changes nothing, and the claim about another model has another commitment.
        let control = base.inputs(&cases.last().unwrap().change).unwrap();
        assert_eq!(control.claim, base.claim);
        assert_eq!(control.weights.as_ref(), &data[..]);
        let another = cases.iter().find(|c| c.change.recommit).unwrap();
        let inputs = base.inputs(&another.change).unwrap();
        assert_ne!(inputs.claim.commitment, base.claim.commitment);
        assert_eq!(inputs.claim.commitment, commitment(&inputs.weights));
        assert_eq!(inputs.claim.reply, base.claim.reply);
    }
}

#[test]
fn the_cases_need_a_request_the_native_check_accepts() {
    let (data, claims) = fixture("synth-a");
    let claim = &claims[0].1;
    // A reply that is not the greedy reply.
    let mut wrong = claim.clone();
    wrong.reply[0] = (wrong.reply[0] + 1) % 64;
    assert!(Base::new(&data, &wrong).is_err());
    // Another commitment.
    let mut wrong = claim.clone();
    wrong.commitment[3] ^= 1;
    assert!(Base::new(&data, &wrong).is_err());
    // A prompt of one token: accepted as a base, but too short for the list of cases.
    let (_, short) = claims.iter().find(|(_, c)| c.prompt.len() == 1).unwrap();
    assert!(Base::new(&data, short).unwrap().cases().is_err());
}

#[test]
fn an_absorbed_change_leaves_every_later_value_as_it_was() {
    for name in SYNTH {
        let (data, claims) = fixture(name);
        let base = Base::new(&data, &claims[0].1).unwrap();
        let (prompt, reply) = (&base.claim.prompt, &base.claim.reply);
        let honest = downstream(&data, prompt, reply, &base.hints).unwrap();
        // With the honest hints the forward pass that takes its products from them gives the
        // logits of the forward pass that computes them.
        let w = witness(&data, prompt, reply, &mut Threaded::new()).unwrap();
        assert_eq!(honest.logits, w.logits_digest, "{name}");
        assert_eq!(honest.top, *reply, "{name}");

        let cases = base.cases().unwrap();
        let absorbed = cases.iter().find(|c| c.name == "hint-absorbed").unwrap();
        let HintChange::Add { index, delta } = absorbed.change.hints else {
            panic!("{name}: {:?}", absorbed.change);
        };
        assert!(delta == 1 || delta == -1);
        let mut hints = base.hints.clone();
        hints[index] = hints[index].wrapping_add(delta);
        // Nothing the forward pass computes after the changed value differs ...
        assert_eq!(
            downstream(&data, prompt, reply, &hints).unwrap(),
            honest,
            "{name}"
        );
        // ... and the check of its product rejects it all the same.
        assert_eq!(
            native(&data, &base.claim, &intgpt2_check::hints_to_bytes(&hints)).map(|_| ()),
            Err(Reason::Hints(base.layout.place(index).failure())),
            "{name}"
        );

        // A change that is not absorbed shows downstream: a logit with its top bit flipped.
        let big = cases.iter().find(|c| c.name == "hint-product-7").unwrap();
        let HintChange::Add { index, delta } = big.change.hints else {
            panic!("{name}: {:?}", big.change);
        };
        let mut hints = base.hints.clone();
        hints[index] = hints[index].wrapping_add(delta);
        let changed = downstream(&data, prompt, reply, &hints).unwrap();
        assert_ne!(changed.logits, honest.logits, "{name}");
        // The operands are computed before the head, so they are as they were.
        assert_eq!(changed.operands, honest.operands, "{name}");

        // Hints of another length are not a forward pass.
        assert!(downstream(&data, prompt, reply, &base.hints[1..]).is_err());
    }
}

#[test]
fn the_native_run_names_the_first_requirement_that_fails() {
    let (data, claims) = fixture("synth-b");
    let base = Base::new(&data, &claims[0].1).unwrap();
    let bytes = intgpt2_check::hints_to_bytes(&base.hints);
    assert!(native(&data, &base.claim, &bytes).is_ok());

    // A changed weight and hints that are too short: the commitment comes first, as in the
    // guest, which hashes the weights file before it reads a hint.
    let mut changed = data.clone();
    changed[100] ^= 1;
    let short = &bytes[..bytes.len() - 4];
    let found = |w: &[u8], c: &Claim, h: &[u8]| native(w, c, h).map(|_| ());
    assert_eq!(found(&changed, &base.claim, short), Err(Reason::Commitment));
    assert_eq!(
        found(&changed, &base.claim, &bytes[..bytes.len() - 1]),
        Err(Reason::Commitment)
    );
    // Hints that are not a whole number of values, with everything else in order.
    assert_eq!(
        found(&data, &base.claim, &bytes[..bytes.len() - 1]),
        Err(Reason::HintBytes)
    );
    // The length comes before any check: too short, and a wrong first value.
    let mut wrong = base.hints.clone();
    wrong[0] += 1;
    wrong.pop();
    assert_eq!(
        found(&data, &base.claim, &intgpt2_check::hints_to_bytes(&wrong)),
        Err(Reason::Hints(Failure::Length {
            expected: Some(base.hints.len()),
            found: base.hints.len() - 1
        }))
    );
    // A check comes before the top-token rule: a changed reply token with the hints as they
    // were fails the first check that reads its position, and the rule is never reached.
    let mut claim = base.claim.clone();
    claim.reply[4] = (claim.reply[4] + 1) % base.cfg.vocab as u32;
    assert_eq!(
        found(&data, &claim, &bytes),
        Err(Reason::Hints(Failure::Check {
            kind: Kind::Attn,
            block: 0,
            head: 0,
            position: base.claim.prompt.len() + 4
        }))
    );
    // Another semantics identifier is neither of these.
    let mut claim = base.claim.clone();
    claim.semantics = b"intgpt2-v0".to_vec();
    assert!(matches!(
        found(&data, &claim, &bytes),
        Err(Reason::Input(_))
    ));
}

#[test]
fn the_tamper_and_sweep_commands() {
    let bin = env!("CARGO_BIN_EXE_intgpt2");
    let weights = path("tests/fixtures/synth-a.bin");
    let (_, claims) = fixture("synth-a");
    let dir = std::env::temp_dir().join(format!("intgpt2-tamper-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let request = dir.join("request.txt");
    std::fs::write(
        &request,
        intgpt2_host::format_request_file(&[], &claims[0].1),
    )
    .unwrap();
    let (w, r) = (weights.to_str().unwrap(), request.to_str().unwrap());
    let run = |args: &[&str]| {
        let out = Command::new(bin).args(args).output().unwrap();
        (out.status.success(), String::from_utf8(out.stdout).unwrap())
    };

    let (ok, out) = run(&["tamper", "--weights", w, "--request", r]);
    assert!(ok, "{out}");
    assert!(
        out.contains("\nNATIVE cases=29 passed=29 failed=0\n"),
        "{out}"
    );
    assert_eq!(out.matches("\nNATIVE ").count(), 30, "{out}");
    assert!(!out.contains("FAIL"), "{out}");

    let (ok, out) = run(&["sweep", "--weights", w, "--request", r, "--sample", "40"]);
    assert!(ok, "{out}");
    assert!(
        out.contains("\nSWEEP total tried=160 rejected_by_the_expected_check=160 otherwise=0\n"),
        "{out}"
    );
    assert!(out.contains(&format!("seed {SWEEP_SEED}\n")), "{out}");
    // The same seed gives the same sweep; another seed is said so.
    let (_, again) = run(&["sweep", "--weights", w, "--request", r, "--sample", "40"]);
    assert_eq!(out, again);
    let (ok, other) = run(&[
        "sweep",
        "--weights",
        w,
        "--request",
        r,
        "--sample",
        "40",
        "--seed",
        "5",
    ]);
    assert!(ok && other.contains("seed 5\n") && other != out, "{other}");
    // A sample of each kind of product.
    let (ok, out) = run(&["sweep", "--weights", w, "--request", r, "--per-kind", "5"]);
    assert!(ok, "{out}");
    assert!(
        out.contains("\nSWEEP tried per kind of product: product_1=20 product_2=20 product_3=20 product_4=20 product_5=20 product_6=20 product_7=20\n"),
        "{out}"
    );
    assert!(
        out.contains("\nSWEEP total tried=140 rejected_by_the_expected_check=140 otherwise=0\n"),
        "{out}"
    );
    // None of --all, --sample and --per-kind, or two of them: refused.
    let (ok, _) = run(&["sweep", "--weights", w, "--request", r]);
    assert!(!ok);
    let (ok, _) = run(&[
        "sweep",
        "--weights",
        w,
        "--request",
        r,
        "--all",
        "--sample",
        "3",
    ]);
    assert!(!ok);
    std::fs::remove_dir_all(&dir).unwrap();
}
