//! Field arithmetic, the seed, the challenges and the sums of each check against the tracked
//! vectors of `tests/vectors/check.txt`, which the Python side wrote with plain integers and
//! hashlib (`convert/intgpt2/checkvec.py`). Then: each check accepts the product and rejects a
//! changed value.

mod common;

use common::{digest32, ints, lines, pairs, unhex};
use intgpt2_check::challenge::{block, challenges, Label, Seed};
use intgpt2_check::checks::{Linear, Mix, Scores};
use intgpt2_check::field::{dot, reduce, reduce_pair, Pair, P};
use intgpt2_model::Kind;

const FILE: &str = "tests/vectors/check.txt";

fn kind(number: u8) -> Kind {
    [
        Kind::Attn,
        Kind::Scores,
        Kind::Mix,
        Kind::Proj,
        Kind::Fc,
        Kind::MlpProj,
        Kind::Head,
    ][number as usize - 1]
}

/// The cases of one sort: the line that starts with `name` and the `extra` lines after it.
fn cases(name: &str, extra: usize) -> Vec<Vec<Vec<String>>> {
    let all = lines(FILE);
    let out: Vec<_> = all
        .iter()
        .enumerate()
        .filter(|(_, w)| w[0] == name)
        .map(|(i, _)| all[i..=i + extra].to_vec())
        .collect();
    assert!(!out.is_empty(), "no {name} lines");
    out
}

#[test]
fn reduce_equals_python() {
    let all = cases("reduce", 0);
    assert!(all.len() > 300);
    for case in all {
        let x: i128 = case[0][1].parse().unwrap();
        let want: u64 = case[0][2].parse().unwrap();
        assert_eq!(reduce(x), want, "x = {x}");
        assert!(want < P);
    }
}

#[test]
fn the_seed_of_a_batch_equals_python() {
    // Milestone M12: the seed of a batch of requests. `batchseed C S D N P1 R1 ... PN RN seed`.
    let all = cases("batchseed", 0);
    assert!(all.len() >= 6);
    let ids = |text: &str| -> Vec<u32> { text.split(',').map(|t| t.parse().unwrap()).collect() };
    let mut seeds = Vec::new();
    for case in &all {
        let w = &case[0];
        let n: usize = w[4].parse().unwrap();
        assert_eq!(w.len(), 6 + 2 * n, "{w:?}");
        let tokens: Vec<(Vec<u32>, Vec<u32>)> = (0..n)
            .map(|i| (ids(&w[5 + 2 * i]), ids(&w[6 + 2 * i])))
            .collect();
        let requests: Vec<(&[u32], &[u32])> =
            tokens.iter().map(|(p, r)| (&p[..], &r[..])).collect();
        let seed = Seed::of_batch(&digest32(&w[1]), &unhex(&w[2]), &requests, &digest32(&w[3]));
        assert_eq!(seed.0, digest32(&w[5 + 2 * n]), "{w:?}");
        // A batch of one is the request alone.
        if n == 1 {
            let alone = Seed::new(&digest32(&w[1]), &unhex(&w[2]), &tokens[0].0, &tokens[0].1, &digest32(&w[3]));
            assert_eq!(alone, seed);
        }
        seeds.push(seed);
    }
    // The first three lines hold the same five tokens: as one request, as two, and as the same
    // two in the other order. Where a request ends and which comes first are part of the seed.
    assert!(seeds[0] != seeds[1] && seeds[1] != seeds[2] && seeds[0] != seeds[2]);
}

#[test]
fn seed_equals_python() {
    let all = cases("seed", 0);
    assert!(all.len() >= 6);
    for case in all {
        let w = &case[0];
        let ids =
            |text: &str| -> Vec<u32> { text.split(',').map(|t| t.parse().unwrap()).collect() };
        let semantics = if w[2] == "-" {
            Vec::new()
        } else {
            unhex(&w[2])
        };
        let seed = Seed::new(
            &digest32(&w[1]),
            &semantics,
            &ids(&w[3]),
            &ids(&w[4]),
            &digest32(&w[5]),
        );
        assert_eq!(seed.0, digest32(&w[6]), "{w:?}");
    }
}

#[test]
fn the_seed_depends_on_every_input() {
    let (c, d) = ([1u8; 32], [2u8; 32]);
    let base = Seed::new(&c, b"intgpt2-v1", &[1, 2, 3], &[4, 5], &d);
    let mut other_c = c;
    other_c[31] ^= 1;
    let mut other_d = d;
    other_d[0] ^= 0x80;
    let others = [
        Seed::new(&other_c, b"intgpt2-v1", &[1, 2, 3], &[4, 5], &d),
        Seed::new(&c, b"intgpt2-v2", &[1, 2, 3], &[4, 5], &d),
        Seed::new(&c, b"intgpt2-v1", &[1, 2, 4], &[4, 5], &d),
        Seed::new(&c, b"intgpt2-v1", &[1, 2, 3], &[4, 6], &d),
        Seed::new(&c, b"intgpt2-v1", &[1, 2, 3], &[4, 5], &other_d),
        // The same tokens cut differently between prompt and reply.
        Seed::new(&c, b"intgpt2-v1", &[1, 2], &[3, 4, 5], &d),
        Seed::new(&c, b"intgpt2-v1", &[1, 2, 3, 4], &[5], &d),
    ];
    for (i, other) in others.iter().enumerate() {
        assert_ne!(*other, base, "case {i}");
    }
}

#[test]
fn challenges_equal_python() {
    let all = cases("challenge", 0);
    assert!(all.len() > 400);
    for case in all {
        let w = &case[0];
        let seed = Seed(digest32(&w[1]));
        let v: Vec<u64> = ints(&w[2..]);
        let (number, blk, head, copy, e, want) = (v[0] as u8, v[1], v[2], v[3] as u8, v[4], v[5]);
        let label = Label::new(kind(number), blk as usize, head as usize);
        assert_eq!(
            (label.kind, label.block as u64, label.head as u64),
            (number, blk, head)
        );
        let got = block(&seed, label, copy, (e / 4) as u32)[(e % 4) as usize];
        assert_eq!(got, want, "{w:?}");
        assert!(got < P);
        // The vector as a whole holds the same entry, when it is short enough to build here.
        if e < 2000 {
            let r = challenges(&seed, label, e as usize + 1);
            assert_eq!(r.len(), e as usize + 1);
            assert_eq!(r[e as usize][copy as usize], want, "{w:?}");
        }
    }
}

#[test]
fn labels_ignore_what_a_product_does_not_have() {
    // The output head has no block and no head; a weight matrix has no head.
    assert_eq!(Label::new(Kind::Head, 12, 5), Label::new(Kind::Head, 0, 0));
    assert_eq!(Label::new(Kind::Fc, 3, 9), Label::new(Kind::Fc, 3, 0));
    assert_ne!(
        Label::new(Kind::Scores, 3, 9),
        Label::new(Kind::Scores, 3, 0)
    );
    assert_ne!(Label::new(Kind::Scores, 3, 9), Label::new(Kind::Mix, 3, 9));
}

#[test]
fn dot_equals_python() {
    let all = cases("dot", 3);
    assert!(all.len() >= 14);
    for case in all {
        let a: Vec<i32> = ints(&case[1][1..]);
        let r = pairs(&case[2][1..]);
        assert_eq!(a.len(), case[0][1].parse::<usize>().unwrap());
        assert_eq!(
            reduce_pair(dot(&a, &r)),
            pairs(&case[3][1..])[0],
            "n = {}",
            a.len()
        );
    }
}

/// A slice with one entry changed by `delta`.
fn changed(values: &[i32], at: usize, delta: i32) -> Vec<i32> {
    let mut out = values.to_vec();
    out[at] = out[at].wrapping_add(delta);
    out
}

#[test]
fn linear_check_equals_python_accepts_the_product_and_rejects_a_changed_value() {
    let all = cases("linear", 5);
    assert!(all.len() >= 5);
    for case in all {
        let head = &case[0];
        let seed = Seed(digest32(&head[1]));
        let dims: Vec<usize> = ints(&head[2..]);
        let (number, blk, rows, n, t) = (dims[0] as u8, dims[1], dims[2], dims[3], dims[4]);
        let w: Vec<u8> = ints::<i8>(&case[1][1..]).iter().map(|&v| v as u8).collect();
        let (x, y): (Vec<i32>, Vec<i32>) = (ints(&case[2][1..]), ints(&case[3][1..]));
        assert_eq!((w.len(), x.len(), y.len()), (rows * n, t * n, t * rows));

        let r = challenges(&seed, Label::new(kind(number), blk, 0), rows);
        let check = Linear::new(&w, n, r);
        assert_eq!(check.v, pairs(&case[4][1..]), "v, {head:?}");
        let a: Vec<Pair> = pairs(&case[5][1..]);
        for (pos, (xr, yr)) in x.chunks_exact(n).zip(y.chunks_exact(rows)).enumerate() {
            assert_eq!(reduce_pair(dot(yr, &check.r)), a[pos], "a, {head:?}");
            assert_eq!(reduce_pair(dot(xr, &check.v)), a[pos], "b, {head:?}");
            assert!(check.row(xr, yr), "{head:?}");
            // Every result changed by one, up and down, and by the largest step an int32 allows.
            for i in 0..rows {
                for delta in [1, -1, i32::MAX, i32::MIN] {
                    assert!(
                        !check.row(xr, &changed(yr, i, delta)),
                        "{head:?} y[{pos}][{i}] {delta}"
                    );
                }
            }
            // An operand changed instead. Where column j of the matrix is not all zero, the
            // hinted result is no longer the product, and the check must say so.
            for j in 0..n {
                if (0..rows).any(|i| w[i * n + j] != 0) {
                    assert!(!check.row(&changed(xr, j, 1), yr), "{head:?} x[{pos}][{j}]");
                }
            }
        }
        // Another matrix: one weight changed.
        let mut other = w.clone();
        other[0] ^= 1;
        let check = Linear::new(
            &other,
            n,
            challenges(&seed, Label::new(kind(number), blk, 0), rows),
        );
        let any_x = x.chunks_exact(n).any(|xr| xr[0] != 0);
        let all_pass = x
            .chunks_exact(n)
            .zip(y.chunks_exact(rows))
            .all(|(xr, yr)| check.row(xr, yr));
        assert!(
            !(any_x && all_pass),
            "{head:?}: a changed weight went unnoticed"
        );
    }
}

#[test]
fn scores_check_equals_python_accepts_the_product_and_rejects_a_changed_value() {
    let all = cases("scores", 5);
    assert!(all.len() >= 4);
    for case in all {
        let head = &case[0];
        let seed = Seed(digest32(&head[1]));
        let dims: Vec<usize> = ints(&head[2..]);
        let (blk, hd, d, t) = (dims[0], dims[1], dims[2], dims[3]);
        let (q, k, s): (Vec<i32>, Vec<i32>, Vec<i32>) = (
            ints(&case[1][1..]),
            ints(&case[2][1..]),
            ints(&case[3][1..]),
        );
        assert_eq!((q.len(), k.len(), s.len()), (t * d, t * d, t * (t + 1) / 2));
        let r = challenges(&seed, Label::new(Kind::Scores, blk, hd), t);
        let lhs: Vec<Pair> = pairs(&case[5][1..]);

        // The honest scores, position by position. `tamper`: (position, entry, delta).
        let run = |tamper: Option<(usize, usize, i32)>| -> (Vec<bool>, Vec<Pair>) {
            let mut check = Scores::new(r.clone(), d);
            let (mut at, mut verdicts) = (0, Vec::new());
            for i in 0..t {
                let mut row = s[at..at + i + 1].to_vec();
                if let Some((pos, j, delta)) = tamper {
                    if pos == i {
                        row[j] = row[j].wrapping_add(delta);
                    }
                }
                if tamper.is_none() {
                    assert_eq!(reduce_pair(dot(&row, &r[..=i])), lhs[i], "{head:?}");
                }
                verdicts.push(check.row(&k[i * d..(i + 1) * d], &q[i * d..(i + 1) * d], &row));
                at += i + 1;
            }
            assert_eq!(check.seen, t);
            (verdicts, check.u)
        };
        let (verdicts, u) = run(None);
        assert!(verdicts.iter().all(|&ok| ok), "{head:?}");
        assert_eq!(u, pairs(&case[4][1..]), "u, {head:?}");
        // Every score changed: its position is rejected, and no other position is.
        for i in 0..t {
            for j in 0..=i {
                for delta in [1, -1, i32::MIN] {
                    let (verdicts, _) = run(Some((i, j, delta)));
                    let want: Vec<bool> = (0..t).map(|pos| pos != i).collect();
                    assert_eq!(verdicts, want, "{head:?} s[{i}][{j}] {delta}");
                }
            }
        }
    }
}

#[test]
fn mix_check_equals_python_accepts_the_product_and_rejects_a_changed_value() {
    let all = cases("mix", 5);
    assert!(all.len() >= 4);
    for case in all {
        let head = &case[0];
        let seed = Seed(digest32(&head[1]));
        let dims: Vec<usize> = ints(&head[2..]);
        let (blk, hd, d, t) = (dims[0], dims[1], dims[2], dims[3]);
        let (p, v, o): (Vec<i32>, Vec<i32>, Vec<i32>) = (
            ints(&case[1][1..]),
            ints(&case[2][1..]),
            ints(&case[3][1..]),
        );
        assert_eq!((p.len(), v.len(), o.len()), (t * (t + 1) / 2, t * d, t * d));
        let mut check = Mix::new(challenges(&seed, Label::new(Kind::Mix, blk, hd), d));
        for vr in v.chunks_exact(d) {
            check.value(vr);
        }
        assert_eq!(check.z, pairs(&case[4][1..]), "z, {head:?}");
        let lhs: Vec<Pair> = pairs(&case[5][1..]);
        let mut at = 0;
        for i in 0..t {
            let (pr, or) = (&p[at..at + i + 1], &o[i * d..(i + 1) * d]);
            assert_eq!(reduce_pair(dot(or, &check.r)), lhs[i], "{head:?}");
            assert!(check.row(pr, or), "{head:?} position {i}");
            for c in 0..d {
                for delta in [1, -1, i32::MAX] {
                    assert!(
                        !check.row(pr, &changed(or, c, delta)),
                        "{head:?} o[{i}][{c}] {delta}"
                    );
                }
            }
            at += i + 1;
        }
    }
}

#[test]
fn a_check_with_no_challenge_would_accept_anything() {
    // Why the tests above mean something: with every challenge zero both sums are zero, and a
    // wrong result passes. The check is the challenge.
    let zero = vec![[0u64, 0u64]; 3];
    let check = Linear::new(&[1, 2, 3, 4, 5, 6], 2, zero);
    assert!(check.row(&[7, 8], &[1, 2, 3]));
}
