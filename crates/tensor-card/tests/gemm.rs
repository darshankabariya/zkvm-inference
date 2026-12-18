//! Milestone M39: the card's int8 products of Llama 3's form (`include/card/lwitness.cuh`: an operand cut into pieces
//! of 7 bits, each pair of pieces one int8 product with 32-bit sums, the pieces' sums added with their shifts) give
//! the plain integer products, on every product shape of Llama 3.2 1B and Llama 3.1 8B (their descriptions'), with
//! the operands at their extremes and between them, and refuse a value its pieces do not hold. On the laptop the
//! table is the host's build, whose products are a loop of 32-bit sums; under the feature `cuda` also the card's,
//! whose products are cuBLAS's int8 products (on a rented machine only). That no sum of a pair of pieces reaches
//! 2^31 at any size the statement takes is derived in `model/m39_int8.py`.
//!
//! Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
//! Agreements; whoever runs `scripts/m30-setup.sh` is bound by them. This test reads their descriptions only, no
//! weights.

use tensor_card::lwitness::int8_product;
use tensor_card::Table;
use tensor_full::block as fb;
use tensor_model::desc::Desc;

fn tables() -> Vec<(&'static str, &'static Table)> {
    tensor_card::host_poison(true);
    #[allow(unused_mut)]
    let mut t = vec![("host", tensor_card::host())];
    #[cfg(feature = "cuda")]
    t.push(("card", tensor_card::card()));
    t
}

/// The tests that use a card's table take turns (tests/engine.rs).
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn turn() -> std::sync::MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// A product: its name, the terms of a sum, the pieces of A and of B, and the ranges of their entries.
struct Shape {
    name: String,
    k: usize,
    pieces: (u32, u32),
    a: (i64, i64),
    b: (i64, i64),
}

/// The products of a block and of the head of a model of Llama 3's form, as `crates/tensor-card/src/lwitness.rs` makes
/// them: the int8 matrices' (A the quantised activations, two pieces; B the matrix's entries, as they are), the
/// scores' (two pieces each) and the mix's (the weights in three pieces, the values in two), over the request's
/// positions at the most a proof takes.
fn shapes(model: &str, desc: &str) -> Vec<Shape> {
    let path = format!("{}/../../descriptions/{desc}", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let s = Desc::parse(&bytes).and_then(|d| d.llama_sizes()).unwrap_or_else(|e| panic!("{path}: {e}"));
    let act = |b: u32| (1i64 << b) - 1;
    let w8 = (-128, 127);
    let mut out = Vec::new();
    for (what, k, bits) in [
        ("1, the queries, keys and values", s.d, s.bits_d()),
        ("4, the projection", s.d_att(), s.bits_att()),
        ("5, the gate and the up", s.d, s.bits_d()),
        ("6, the MLP's projection", s.f, s.bits_f()),
        ("the head", s.d, s.bits_d()),
    ] {
        out.push(Shape { name: format!("{model}, product {what}"), k, pieces: (2, 1), a: (-act(bits), act(bits)), b: w8 });
    }
    let q = s.qk_max() as i64;
    out.push(Shape { name: format!("{model}, product 2, the scores"), k: s.dh, pieces: (2, 2), a: (-q, q), b: (-q, q) });
    let v = fb::V_MAX as i64;
    out.push(Shape {
        name: format!("{model}, product 3, the mix"),
        k: s.ctx(),
        pieces: (3, 2),
        a: (0, 1 << fb::P_BITS),
        b: (-v, v),
    });
    out
}

/// A plain integer product: out[i n + j] = sum_l a[i k + l] b[j k + l].
fn plain(a: &[i32], m: usize, b: &[i32], n: usize, k: usize) -> Vec<i64> {
    let mut out = vec![0i64; m * n];
    for i in 0..m {
        for j in 0..n {
            out[i * n + j] = (0..k).map(|l| a[i * k + l] as i64 * b[j * k + l] as i64).sum();
        }
    }
    out
}

/// A generator of the tests' values (a linear congruential one): the same values on every machine.
struct Lcg(u64);

impl Lcg {
    fn within(&mut self, lo: i64, hi: i64) -> i32 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (lo + ((self.0 >> 11) % (hi - lo + 1) as u64) as i64) as i32
    }
}

/// The operands of a pattern: `fill(i, l)` an entry of A, B's from its own rule.
fn operands(m: usize, n: usize, k: usize, a: impl Fn(usize, usize) -> i64, b: impl Fn(usize, usize) -> i64) -> (Vec<i32>, Vec<i32>) {
    let x = (0..m * k).map(|at| a(at / k, at % k) as i32).collect();
    let y = (0..n * k).map(|at| b(at / k, at % k) as i32).collect();
    (x, y)
}

/// The values of a range at the pieces' edges: each piece's largest and smallest, and around a carry.
fn edges((lo, hi): (i64, i64)) -> Vec<i64> {
    let mut v = vec![lo, hi, 0, -1, 1, 127, 128, -127, -128, -129, 16_383, -16_384, (1 << 14) + 127, 65_535, 1 << 16];
    v.retain(|x| (lo..=hi).contains(x));
    v.sort_unstable();
    v.dedup();
    v
}

fn check(t: &'static Table, what: &str, sh: &Shape, m: usize, n: usize, k: usize, a: &[i32], b: &[i32]) {
    let got = int8_product(t, a, m, b, n, k, sh.pieces).unwrap_or_else(|e| panic!("{what}: {e}"));
    let want = plain(a, m, b, n, k);
    if let Some(at) = (0..m * n).find(|&at| got[at] != want[at]) {
        panic!("{what}: entry ({}, {}) is {} and the plain product's {}", at / n, at % n, got[at], want[at]);
    }
}

#[test]
fn the_pieces_products_are_the_plain_products_on_every_shape_of_llama3_1b_and_8b() {
    let _turn = turn();
    let mut shapes_ = shapes("Llama 3.2 1B", "llama-3.2-1b.txt");
    shapes_.extend(shapes("Llama 3.1 8B", "llama-3.1-8b.txt"));
    assert_eq!(shapes_.len(), 14);
    for (name, t) in tables() {
        let mut runs = 0;
        for sh in &shapes_ {
            let (lo_a, hi_a) = sh.a;
            let (lo_b, hi_b) = sh.b;
            let ea = edges(sh.a);
            let eb = edges(sh.b);
            // Rows of A and of B not multiples of 16 (the products' padding), and multiples of it.
            for (m, n) in [(5, 7), (16, 32), (1, 1)] {
                let k = sh.k;
                let mut rng = Lcg(k as u64 * 31 + m as u64);
                let patterns: Vec<(&str, (Vec<i32>, Vec<i32>))> = vec![
                    ("A and B their largest", operands(m, n, k, |_, _| hi_a, |_, _| hi_b)),
                    ("A its smallest, B its largest", operands(m, n, k, |_, _| lo_a, |_, _| hi_b)),
                    ("A its largest, B its smallest", operands(m, n, k, |_, _| hi_a, |_, _| lo_b)),
                    ("A and B their smallest", operands(m, n, k, |_, _| lo_a, |_, _| lo_b)),
                    (
                        "A and B at the pieces' edges",
                        operands(m, n, k, |i, l| ea[(i + l) % ea.len()], |j, l| eb[(j * 3 + l) % eb.len()]),
                    ),
                    ("A and B within their ranges", {
                        let x = (0..m * k).map(|_| rng.within(lo_a, hi_a)).collect();
                        let y = (0..n * k).map(|_| rng.within(lo_b, hi_b)).collect();
                        (x, y)
                    }),
                ];
                for (what, (a, b)) in &patterns {
                    check(t, &format!("the {name}'s table, {}, {m} x {n}, {what}", sh.name), sh, m, n, k, a, b);
                    runs += 1;
                }
            }
        }
        assert_eq!(runs, 14 * 3 * 6);
    }
}

#[test]
fn the_pieces_products_are_the_plain_products_with_more_columns_than_a_card_takes_at_once() {
    // A card makes a product of more than 65,536 columns in pieces of 65,536 (cuda/card.cu, GEMM_PIECE): the head of
    // Llama 3's vocabulary of 128,256 is such a product.
    let _turn = turn();
    let sh = Shape { name: "the head's columns".into(), k: 32, pieces: (2, 1), a: (-16_383, 16_383), b: (-128, 127) };
    let (m, n, k) = (3, 65_536 + 17, sh.k);
    let mut rng = Lcg(7);
    let a: Vec<i32> = (0..m * k).map(|_| rng.within(sh.a.0, sh.a.1)).collect();
    let b: Vec<i32> = (0..n * k).map(|_| rng.within(sh.b.0, sh.b.1)).collect();
    for (name, t) in tables() {
        check(t, &format!("the {name}'s table, {}", sh.name), &sh, m, n, k, &a, &b);
    }
}

#[test]
fn a_value_its_pieces_do_not_hold_is_refused() {
    let _turn = turn();
    // In n pieces of 7 bits the last is the value shifted right by 7 (n - 1) bits, an int8: [-2^(7n), 2^(7n) - 1]
    // for n > 1, [-128, 127] for one.
    let (m, n, k) = (2, 3, 4);
    for (name, t) in tables() {
        for (pieces, held, refused) in [
            ((1, 1), [-128i64, 127], [-129i64, 128]),
            ((2, 1), [-(1 << 14), (1 << 14) - 1], [-(1 << 14) - 1, 1 << 14]),
            ((3, 1), [-(1 << 21), (1 << 21) - 1], [-(1 << 21) - 1, 1 << 21]),
        ] {
            let b = vec![1i32; n * k];
            for v in held {
                let mut a = vec![0i32; m * k];
                a[m * k - 1] = v as i32;
                let got = int8_product(t, &a, m, &b, n, k, pieces).unwrap_or_else(|e| panic!("the {name}'s table, {v} in {pieces:?}: {e}"));
                assert_eq!(got, plain(&a, m, &b, n, k), "the {name}'s table, {v} in {pieces:?}");
            }
            for v in refused {
                let mut a = vec![0i32; m * k];
                a[m * k - 1] = v as i32;
                let got = int8_product(t, &a, m, &b, n, k, pieces);
                assert_eq!(got, Err("a value outside what its pieces hold".to_string()), "the {name}'s table, {v} in {pieces:?}");
                // B's pieces too.
                let a = vec![1i32; m * k];
                let mut b2 = b.clone();
                b2[0] = v as i32;
                let got = int8_product(t, &a, m, &b2, n, k, (pieces.1, pieces.0));
                assert_eq!(got, Err("a value outside what its pieces hold".to_string()), "the {name}'s table, B's {v} in {pieces:?}");
            }
        }
    }
}
