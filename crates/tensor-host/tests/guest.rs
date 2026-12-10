//! The guest of M15 in SP1's executor, with gas estimation on, on a small synthetic proof made with SP1's
//! permutation computed natively (two positions; `tensor_prove::synthetic`): accepted, with `R` and `C`
//! as its public values; a run that stops before the end commits nothing; a changed proof is refused with
//! exit code 1, no public values and the verifier's message and file; each kind of unit runs, and the
//! fold, the multiply-add and the two kinds of leaf give what they give natively (the rounds and the
//! paths are checked by the guest itself). The tamper cases on synthetic data are in `tests/tamper.rs`;
//! the real data and the measured runs are the exit test's (scripts/m15-exit-test.sh). Run with
//! `--release`.
use tensor_host::{client, digest_bytes, execute, units, units_stdin, verify_stdin, Native};
use tensor_prove::prover::{prove, Params, WeightsCommitment};
use tensor_prove::synthetic::{bump, input, weights, Rng};
use tensor_prove::witness::Witness;
use tensor_verify::field::{Gl, Gl2, G};
use tensor_verify::reader::ENDS_EARLY;
use tensor_verify::sponge::{leaf_of_pair, leaf_of_row};
use tensor_verify::verifier::{fold, ZERO_ROUND_MSG};

fn bytes(words: &[u64]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn the_guest_accepts_a_proof_and_refuses_changed_ones() {
    let w = weights(1);
    let wc = WeightsCommitment::new::<Native>(&w);
    let r = wc.root();
    let mut wit = Witness::new(&input(2, 1), &w);
    wit.derive();
    assert!(wit.missing.is_empty());
    let proof = prove::<Native>(&r, &wc, &w, &wit, &wit, &Params::default());
    let rb = digest_bytes(&r);
    let client = client().await;

    let run = execute(&client, verify_stdin(7, &rb, &proof.bytes())).await;
    assert_eq!(run.exit_code(), 0, "{}", run.stderr);
    let mut want = rb.to_vec();
    want.extend_from_slice(&digest_bytes(&proof.c));
    assert_eq!(run.committed(), want);

    for stop in 0..7 {
        let run = execute(&client, verify_stdin(stop, &rb, &proof.bytes())).await;
        assert_eq!((run.exit_code(), run.committed().len()), (0, 0), "stage {stop}");
    }

    let mut words = proof.words.clone();
    bump(&mut words, proof.at("zero.round2") + 10);
    let run = execute(&client, verify_stdin(7, &rb, &bytes(&words))).await;
    let p = run.panic().expect("a panic");
    assert_eq!((run.exit_code(), run.committed().len()), (1, 0));
    assert_eq!((p.file.as_str(), p.message.as_str()), ("verify/src/sumcheck.rs", ZERO_ROUND_MSG));

    let run = execute(&client, verify_stdin(7, &rb, &bytes(&proof.words[..proof.words.len() - 1]))).await;
    let p = run.panic().expect("a panic");
    assert_eq!((run.exit_code(), run.committed().len()), (1, 0));
    assert_eq!((p.file.as_str(), p.message.as_str()), ("verify/src/reader.rs", ENDS_EARLY));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_units_run_and_agree_with_the_native_computation() {
    let client = client().await;
    for m in units::all(&client).await {
        assert_eq!((m.zero.exit_code(), m.with.exit_code()), (0, 0), "{}", m.label);
        assert!(m.gas_per_unit() > 0.0, "{}", m.label);
    }
    let mut rng = Rng(5);
    let mut gl = || Gl(rng.next() % G);
    let value = |run: &tensor_host::Run| {
        let c = run.committed();
        Gl2([u64::from_le_bytes(c[..8].try_into().unwrap()), u64::from_le_bytes(c[8..16].try_into().unwrap())])
    };
    // Folds: a challenge and a point, then pairs; the point squared after each.
    let (r, mut y) = (Gl2([gl().0, gl().0]), gl());
    let pairs: Vec<(Gl2, Gl2)> = (0..5).map(|_| (Gl2([gl().0, gl().0]), Gl2([gl().0, gl().0]))).collect();
    let mut words = vec![r.0[0], r.0[1], y.0];
    let mut want = Gl2::ZERO;
    for (a, b) in &pairs {
        words.extend_from_slice(&[a.0[0], a.0[1], b.0[0], b.0[1]]);
        want = want.add(fold(*a, *b, r, y));
        y = y.mul(y);
    }
    let run = execute(&client, units_stdin(5, 0, bytes(&words))).await;
    assert_eq!(value(&run), want);
    // Multiply-adds: n elements of the extension, then n of the base field.
    let c: Vec<Gl2> = (0..7).map(|_| Gl2([gl().0, gl().0])).collect();
    let v: Vec<Gl> = (0..7).map(|_| gl()).collect();
    let mut words: Vec<u64> = c.iter().flat_map(|x| x.0).collect();
    words.extend(v.iter().map(|x| x.0));
    let want = c.iter().zip(&v).fold(Gl2::ZERO, |acc, (c, v)| acc.add(c.mul_base(*v)));
    let run = execute(&client, units_stdin(6, 0, bytes(&words))).await;
    assert_eq!(value(&run), want);
    // Leaves of rows of four elements, and of pairs of the extension: the guest commits the sum of each
    // leaf's first two limbs.
    let mut perm = Native::default();
    let sum = |acc: Gl2, d: [u32; 8]| acc.add(Gl2([d[0] as u64, d[1] as u64]));
    let rows: Vec<Vec<Gl>> = (0..3).map(|_| (0..4).map(|_| gl()).collect()).collect();
    let words: Vec<u64> = rows.iter().flatten().map(|x| x.0).collect();
    let want = rows.iter().fold(Gl2::ZERO, |acc, row| sum(acc, leaf_of_row(&mut perm, row)));
    let run = execute(&client, units_stdin(3, 4, bytes(&words))).await;
    assert_eq!(value(&run), want);
    let words: Vec<u64> = pairs.iter().flat_map(|(a, b)| [a.0[0], a.0[1], b.0[0], b.0[1]]).collect();
    let want = pairs.iter().fold(Gl2::ZERO, |acc, (a, b)| sum(acc, leaf_of_pair(&mut perm, *a, *b)));
    let run = execute(&client, units_stdin(4, 0, bytes(&words))).await;
    assert_eq!(value(&run), want);
}
