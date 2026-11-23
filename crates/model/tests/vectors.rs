//! The primitives against the tracked test vectors in `tests/vectors/`, which were written by the
//! Python side with plain integers (`convert/intgpt2/vectors.py`).

mod common;

use common::{ints, lines, read_bytes};
use intgpt2_model::{prim, Weights};

#[test]
fn scalar() {
    let mut count = [0; 3];
    for w in lines("tests/vectors/scalar.txt") {
        match w[0].as_str() {
            "rshr" => {
                let v: Vec<i64> = ints(&w[1..]);
                assert_eq!(prim::rshr(v[0], v[1] as u32), v[2], "{w:?}");
                count[0] += 1;
            }
            "isqrt" => {
                let v: Vec<u64> = ints(&w[1..]);
                assert_eq!(prim::isqrt(v[0]), v[1], "{w:?}");
                count[1] += 1;
            }
            "bitlen" => {
                let v: Vec<u64> = ints(&w[1..]);
                assert_eq!(prim::bitlen(v[0]) as u64, v[1], "{w:?}");
                count[2] += 1;
            }
            other => panic!("unknown line {other}"),
        }
    }
    assert!(count.iter().all(|&c| c > 50), "{count:?}");
}

#[test]
fn layer_norm() {
    let all = lines("tests/vectors/layernorm.txt");
    assert_eq!(all.len() % 5, 0);
    for case in all.chunks(5) {
        let eps: i64 = case[0][2].parse().unwrap();
        let (x, g, b): (Vec<i32>, Vec<i32>, Vec<i32>) = (
            ints(&case[1][1..]),
            ints(&case[2][1..]),
            ints(&case[3][1..]),
        );
        let want: Vec<i64> = ints(&case[4][1..]);
        let mut got = vec![0i64; x.len()];
        let big = prim::layer_norm(&x, &g, &b, eps, &mut got);
        assert_eq!(got, want, "n = {}, eps = {eps}", x.len());
        // Since milestone M7 it also returns the largest magnitude of its result.
        assert_eq!(big, got.iter().map(|v| v.unsigned_abs()).max().unwrap());
    }
    assert!(all.len() / 5 >= 30);
}

#[test]
fn quantise() {
    let all = lines("tests/vectors/quantise.txt");
    for case in all.chunks(3) {
        let (bits, shift): (u32, u32) = (case[0][1].parse().unwrap(), case[0][2].parse().unwrap());
        let o: Vec<i64> = ints(&case[1][1..]);
        let want: Vec<i32> = ints(&case[2][1..]);
        let mut got = vec![0i32; o.len()];
        assert_eq!(prim::quantise(&o, bits, &mut got), shift, "{o:?}");
        assert_eq!(got, want, "{o:?}");
    }
    assert!(all.len() / 3 >= 30);
}

#[test]
fn requant() {
    let all = lines("tests/vectors/requant.txt");
    for w in &all {
        let v: Vec<i64> = ints(&w[1..]);
        assert_eq!(
            prim::requant(v[0] as i32, v[1] as i32, (v[2] - v[3]) as u32),
            v[4],
            "{w:?}"
        );
    }
    assert!(all.len() >= 300);
}

#[test]
fn gelu_softmax_and_the_tables() {
    // synth-a.bin holds the two real tables.
    let data = read_bytes("tests/fixtures/synth-a.bin");
    let w = Weights::parse(&data).unwrap();

    let all = lines("tests/vectors/gelu.txt");
    for v in &all {
        let (g, want): (i64, i64) = (v[1].parse().unwrap(), v[2].parse().unwrap());
        assert_eq!(prim::gelu(g, &w.gelu), want, "g = {g}");
    }
    assert!(all.len() >= 150);

    let all = lines("tests/vectors/softmax.txt");
    for case in all.chunks(2) {
        let z: Vec<i64> = ints(&case[0][1..]);
        let want: Vec<i32> = ints(&case[1][1..]);
        let mut got = vec![0i32; z.len()];
        prim::attention_weights(&z, &w.exp, &mut got);
        assert_eq!(got, want);
        assert!(got.iter().map(|&p| p as i64).sum::<i64>() <= 1 << 16);
    }
    assert!(all.len() / 2 >= 30);

    let mut entries = 0;
    for v in lines("tests/vectors/tables.txt") {
        match v[0].as_str() {
            "exp" | "gelu" => {
                let table = if v[0] == "exp" { &w.exp } else { &w.gelu };
                assert_eq!(
                    table[v[1].parse::<usize>().unwrap()],
                    v[2].parse::<i32>().unwrap(),
                    "{v:?}"
                );
                entries += 1;
            }
            "exp_entries" => assert_eq!(w.exp.len(), v[1].parse::<usize>().unwrap()),
            "gelu_entries" => assert_eq!(w.gelu.len(), v[1].parse::<usize>().unwrap()),
            // The digests of the whole tables are checked where SHA-256 is at hand: crates/host.
            "exp_sha256" | "gelu_sha256" => {}
            other => panic!("unknown line {other}"),
        }
    }
    assert!(entries >= 20);
}

#[test]
fn argmax_takes_the_smallest_index_on_ties() {
    let all = lines("tests/vectors/argmax.txt");
    for w in &all {
        let v: Vec<i32> = ints(&w[2..]);
        assert_eq!(prim::argmax(&v), w[1].parse::<usize>().unwrap(), "{v:?}");
    }
    assert!(all.len() >= 20);
}

/// A small generator for the tests that compare two ways of computing the same integers.
struct SplitMix64(u64);

impl SplitMix64 {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn between(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % (hi - lo + 1) as u64) as i64
    }
}

#[test]
fn the_fused_row_of_attention_gives_the_integers_of_its_two_steps() {
    // Milestone M7 joined the requantisation of a row of scores and its attention weights into one
    // function, `attention_row`. It must give what `requant` and `attention_weights` give one after
    // the other, for rows of every length, with spreads beyond the table and with ties.
    let data = read_bytes("tests/fixtures/synth-a.bin");
    let w = Weights::parse(&data).unwrap();
    let mut rng = SplitMix64(20261124);
    for case in 0..400 {
        let len = 1 + (rng.next() % 300) as usize;
        let spread = [1i64, 1 << 8, 1 << 16, 1 << 24, i32::MAX as i64][case % 5];
        let s: Vec<i32> = (0..len)
            .map(|_| rng.between(-spread, spread.min(i32::MAX as i64)) as i32)
            .collect();
        let m = rng.between(1, 1 << 20) as i32;
        let k = 1 + (rng.next() % 40) as u32;
        let z: Vec<i64> = s.iter().map(|&v| prim::requant(v, m, k)).collect();
        let mut want = vec![0i32; len];
        prim::attention_weights(&z, &w.exp, &mut want);
        let mut scratch = vec![7i64; len + 3];
        let mut got = vec![0i32; len];
        prim::attention_row(&s, m, k, &w.exp, &mut scratch, &mut got);
        assert_eq!(got, want, "case {case}");
        assert_eq!(&scratch[..len], &z[..], "case {case}");
    }
}

#[test]
fn the_arg_max_is_the_first_index_of_the_largest_entry() {
    // Milestone M7 keeps the largest entry so far in a variable instead of reading it again at
    // every step. It must give what the definition gives: the smallest index among the largest
    // entries, and 0 for an empty row.
    let mut rng = SplitMix64(4);
    assert_eq!(prim::argmax(&[]), 0);
    for case in 0..500 {
        let len = 1 + (rng.next() % 200) as usize;
        let range = [1i64, 3, 100, i32::MAX as i64][case % 4];
        let v: Vec<i32> = (0..len)
            .map(|_| rng.between(-range - 1, range) as i32)
            .collect();
        let top = *v.iter().max().unwrap();
        let want = v.iter().position(|&x| x == top).unwrap();
        assert_eq!(prim::argmax(&v), want, "{v:?}");
    }
}
