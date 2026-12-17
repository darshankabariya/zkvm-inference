//! RMSNorm's row of the rotated decoders' template (`tensor_model::kinds`, `rms_row`) at a width of 4,096, Llama 3.1
//! 8B's: `n q2 + rem2 = ss` holds in the field, with `q2` held below 2^Q by its cells' widths and `rem2` from 0 to
//! `n - 1`. Where `n 2^Q - 1 >= ss + p`, the pair `((ss + p) div n, (ss + p) mod n)`, the second quotient, is in the
//! cells' ranges too (model/norm_ranges.py derives where). This test builds an honest row, then the same row with the
//! second quotient and every later cell of the row made from it (the scale, the square root, the reciprocal, the
//! shift), and one element normalised with them, and reads each relation and each lookup of the kinds as the
//! verifier's relations write them (`Terms` in mode `Collect`, the tables' rows as the verifier takes them).
//!
//! With the quotient held below 2^52, as every row of the template held it before 18 Dec 2026, the second quotient
//! meets every check of the row and of the element; with Llama 3's 48 bits ([`rms::q2_bits`] of its residual's bound)
//! the row refuses it, by the lookup of the quotient's top cell alone. And at every width each template's cap allows,
//! the quotient's bits leave no second quotient. A refused change shows that this change was refused, and nothing
//! about changes that were not tried.
use intgpt2_model::prim::{bitlen, isqrt};
use tensor_full::block::{act_bits, qrow, S_MAX};
use tensor_full::circuit::Table;
use tensor_full::small::{rows as small_rows, shift_row, split};
use tensor_full::terms::{cells_of, Mode, Relations, Terms};
use tensor_model::gpt2::Sizes as Gpt2Sizes;
use tensor_model::kinds::{g, nel, nrow, rms, strow, Kind};
use tensor_model::rotary::{GEMMA3, LLAMA31_8B, LLAMA32_1B};
use tensor_verify::field::{Gl, Gl2};

const P: u128 = (1 << 64) - (1 << 32) + 1;
/// Llama 3's residual bound (`SPEC-0005`): every input of its RMSNorm is within it.
const RES: u64 = (1 << 24) - 1;
const N: u64 = 4096;

fn gl(v: u128) -> Gl2 {
    assert!(v < P, "a value below p");
    Gl2::from_base(Gl(v as u64))
}

fn gs(v: i128) -> Gl2 {
    gl(v.rem_euclid(P as i128) as u128)
}

/// What a row of `kind` fails: each relation that is not zero, and each lookup with a numerator whose tuple is no row
/// of its table (the table of ranges: `(w, v)`, `v` below 2^`w`, `w` at most 16; the small table: its rows).
fn failures(kind: Kind, v: &[Gl2]) -> Vec<String> {
    let (mut rels, mut looks) = (Vec::new(), Vec::new());
    let mut t = Terms::new(Mode::Collect { rels: &mut rels, looks: &mut looks });
    kind.terms(v, &mut t);
    let small = small_rows();
    let mut out = Vec::new();
    for (i, r) in rels.iter().enumerate() {
        if *r != Gl2::ZERO {
            out.push(format!("relation {i}"));
        }
    }
    for (i, l) in looks.iter().enumerate() {
        if l.num == Gl2::ZERO {
            continue;
        }
        let base: Option<Vec<u64>> = l.comps[..l.len].iter().map(|x| (x.0[1] == 0).then_some(x.0[0])).collect();
        let ok = match (l.table, base) {
            (_, None) => false,
            (Table::Range, Some(b)) => b[0] <= 16 && b[1] < 1 << b[0],
            (Table::Small, Some(b)) => small.iter().any(|r| r.iter().enumerate().all(|(k, &x)| x == b.get(k).copied().unwrap_or(0))),
            (other, _) => panic!("a lookup into {other:?} in a norm's row"),
        };
        if !ok {
            let comps: Vec<u64> = l.comps[..l.len].iter().map(|x| x.0[0]).collect();
            out.push(format!("lookup {i} into {:?}: {comps:?}", l.table));
        }
    }
    out
}

/// A norm's row as the witness writes it (tensor-model-prove's `rms_row`), for the quotient `q2` of `total` (the sum of
/// the squares, or the sum plus p) by `n`: its cells from `at`. Returns `(inv, the shift 38 - h)`.
fn row(v: &mut [Gl2], at: usize, n: u64, total: u128, q2: u64, eps: u64) -> (u64, u32) {
    let rem2 = total - n as u128 * q2 as u128;
    assert!(rem2 < n as u128, "a remainder below n");
    let ms = q2 + eps;
    let h = (62 - bitlen(ms)) >> 1;
    let vh = ms << (2 * h);
    let sr = isqrt(vh);
    let inv = (1u64 << 62) / sr;
    let shift = 62 - g::NRM_FRAC - h;
    // A value in `k` cells of 16 bits, or (k = 0) whole in one place.
    let mut put = |c: usize, x: u128, k: usize| {
        if k == 0 {
            v[at + c] = gl(x);
            return;
        }
        for (j, w) in cells_of(x as u64, k).into_iter().enumerate() {
            v[at + c + j] = gl(w as u128);
        }
    };
    put(rms::Q2, q2 as u128, 4);
    put(rms::REM2, rem2, 0);
    put(rms::H, h as u128, 0);
    put(rms::P4, 1 << (2 * h), 0);
    put(rms::LO, 1 << (60 - 2 * h), 0);
    put(rms::HI, 1 << (62 - 2 * h), 0);
    put(rms::B1, ms as u128 - (1 << (60 - 2 * h)), 4);
    put(rms::B2, (1 << (62 - 2 * h)) - 1 - ms as u128, 4);
    put(rms::SC, sr as u128 - (1 << 30), 2);
    let dd = vh as u128 - sr as u128 * sr as u128;
    put(rms::D1, dd, 2);
    put(rms::D2, 2 * sr as u128 - dd, 2);
    put(rms::INV, inv as u128, 0);
    put(rms::IC, inv as u128 - 1, 2);
    let rr = (1u128 << 62) - inv as u128 * sr as u128;
    put(rms::R3, rr, 2);
    put(rms::R3B, sr as u128 - 1 - rr, 2);
    put(rms::SL, shift as u128, 0);
    for (k, w) in shift_row(shift).iter().enumerate() {
        v[at + rms::GL + k] = gl(*w as u128);
    }
    (inv, shift)
}

/// The row of RMSNorm alone (`StatRow`): its cells and its inputs, the sum of the squares and `eps`.
fn stat_row(n: u64, ss: u64, total: u128, q2: u64, eps: u64) -> (Vec<Gl2>, u64, u32) {
    let mut v = vec![Gl2::ZERO; strow::INPUTS];
    let (inv, shift) = row(&mut v, strow::RMS, n, total, q2, eps);
    v[strow::SDSQ] = gl(ss as u128);
    v[strow::EPS] = gl(eps as u128);
    (v, inv, shift)
}

/// The row of RMSNorm with Quantise's before it (`NormRow`, Llama 3's `n1 rows`): Quantise's row with the shift 0, its
/// marked element of value 0, and the next product's shift `K` = 40.
fn norm_row(n: u64, ss: u64, total: u128, q2: u64, eps: u64) -> Vec<Gl2> {
    let mut v = vec![Gl2::ZERO; nrow::INPUTS];
    let k = 40u32;
    v[qrow::S] = gl(0);
    for (j, w) in shift_row(0).iter().enumerate() {
        v[qrow::G + j] = gl(*w as u128);
    }
    v[qrow::LIM] = gl(S_MAX as u128);
    v[qrow::SG] = gl(1);
    v[qrow::SN] = gl(k as u128);
    for (j, w) in shift_row(k).iter().enumerate() {
        v[qrow::GN + j] = gl(*w as u128);
    }
    row(&mut v, nrow::RMS, n, total, q2, eps);
    v[nrow::SDSQ] = gl(ss as u128);
    v[nrow::SMARK] = gl(1);
    v[nrow::SMV] = gl(0);
    v[nrow::EPS] = gl(eps as u128);
    v[nrow::K] = gl(k as u128);
    v
}

/// One element of the row (`NormEl`): `x`, its square, `m = rshr(x inv, shift)`, `o = rshr(m gain, 20)`, Quantise of `o`
/// with the least shift that needs no clamp (no mark). Returns the cells and inputs, and `(m, o)`.
fn element(x: i64, inv: u64, shift: u32, gain: i64) -> (Vec<Gl2>, i64, i64) {
    let bits = act_bits(N as usize);
    let amax = (1i64 << bits) - 1;
    let mut v = vec![Gl2::ZERO; nel::INPUTS];
    let xc = (x + RES as i64) as u64;
    v[nel::X0] = gl((xc & 0xFFFF) as u128);
    v[nel::X1] = gl((xc >> 16) as u128);
    v[nel::DSQ] = gs(x as i128 * x as i128);
    let rounded = |expr: i128, s: u32| -> ([u64; 5], i64) {
        let half = if s == 0 { 0 } else { 1i128 << (s - 1) };
        let z = expr + half + (1i128 << 63);
        (split(z as u64, s), ((expr + half) >> s) as i64)
    };
    let (u1, m) = rounded(x as i128 * inv as i128, shift);
    let (u2, o) = rounded(m as i128 * gain as i128, g::GAIN_SHIFT);
    // Quantise's shift for this element alone: the least that brings it within its bound, so that no clamp acts.
    let sq = (0..=S_MAX as u32).find(|&s| rounded(o as i128, s).1.abs() <= amax).expect("a shift");
    let (uq, a) = rounded(o as i128, sq);
    for j in 0..5 {
        v[nel::U1 + j] = gl(u1[j] as u128);
        v[nel::U2 + j] = gl(u2[j] as u128);
        v[nel::UQ + j] = gl(uq[j] as u128);
    }
    v[nel::CELL] = gl((a + amax) as u128);
    v[nel::INV] = gl(inv as u128);
    for (j, w) in shift_row(shift).iter().enumerate() {
        v[nel::GL + j] = gl(*w as u128);
    }
    for (j, w) in shift_row(sq).iter().enumerate() {
        v[nel::GQ + j] = gl(*w as u128);
    }
    v[nel::GAIN] = gs(gain as i128);
    (v, m, o)
}

/// A row of 4,096 residual values within 1,000 of 0 (sum of squares below 2^32), and one whose sum of squares is
/// exactly 2^32 - 2 (4,092 values 1,024 and four that make up the rest).
fn rows() -> Vec<Vec<i64>> {
    let small: Vec<i64> = (0..N as i64).map(|j| (j * 7919) % 2001 - 1000).collect();
    let rest = (1i64 << 32) - 2 - 4092 * 1024 * 1024;
    let four = (0..=2048i64)
        .rev()
        .find_map(|a| {
            (0..=a).rev().find_map(|b| {
                let left = rest - a * a - b * b;
                (left >= 0).then(|| (0..=b).rev().find_map(|c| {
                    let d2 = left - c * c;
                    let d = (d2 >= 0).then(|| (d2 as f64).sqrt() as i64)?;
                    (d <= c && d * d == d2).then_some([a, b, c, d])
                }))?
            })
        })
        .expect("a sum of four squares");
    let mut edge = vec![1024i64; 4092];
    edge.extend(four);
    vec![small, edge]
}

/// The tuple of the range lookup of the quotient's top cell for a row whose quotient is `q2`, held below 2^`bits`.
fn top_cell(bits: u32, q2: u64, lookup: usize) -> String {
    format!("lookup {lookup} into Range: [{}, {}]", bits - 48, q2 >> 48)
}

#[test]
fn rmsnorm_second_quotient_at_width_4096() {
    let bits = act_bits(N as usize);
    let gain = 1i64 << 16; // a gain of one, in units of 2^-16
    let llama = rms::q2_bits(RES);
    assert_eq!((llama, rms::q2_bits(g::RES_MAX), rms::q2_bits(g::RN_MAX)), (48, 52, 52), "the quotient's bits of each bound");
    // The lookup of the quotient's top cell: StatRow's fourth; NormRow's after the six of Quantise's row (its two
    // shifts' rows, its limit, its bound's three cells).
    let (stat_at, norm_at) = (3, 9);
    for x in rows() {
        let ss: u64 = x.iter().map(|&v| (v * v) as u64).sum();
        assert!(ss <= (1 << 32) - 2, "a row with a second quotient");
        for eps in [1u64, 10, (1 << 31) - 1] {
            let q2 = ss / N;
            let total = ss as u128 + P;
            let q2b = (total / N as u128) as u64;
            let (hv, inv, shift) = stat_row(N, ss, ss as u128, q2, eps);
            let (cv, inv_b, shift_b) = stat_row(N, ss, total, q2b, eps);
            let (hn, cn) = (norm_row(N, ss, ss as u128, q2, eps), norm_row(N, ss, total, q2b, eps));
            // One element, normalised with each row's reciprocal and shift: its relations alone hold either way.
            let j = x.iter().position(|&v| v.abs() >= 900).expect("an element");
            let (ev, m, o) = element(x[j], inv, shift, gain);
            let (ebv, mb, ob) = element(x[j], inv_b, shift_b, gain);
            assert_eq!(failures(Kind::NormEl { bits, res: RES }, &ev), Vec::<String>::new(), "the honest element");
            assert_eq!(failures(Kind::NormEl { bits, res: RES }, &ebv), Vec::<String>::new(), "the element of the second quotient");
            for q in [52, llama] {
                let (stat, norm) = (Kind::StatRow { n: N, q2: q }, Kind::NormRow { n: N, bits, q2: q });
                assert_eq!(failures(stat, &hv), Vec::<String>::new(), "the honest row, {q} bits");
                assert_eq!(failures(norm, &hn), Vec::<String>::new(), "the honest row, {q} bits");
                let (fs, fn_) = (failures(stat, &cv), failures(norm, &cn));
                println!(
                    "RESULT n {N} q2 below 2^{q} ss {ss} eps {eps}: q2 {q2} rem2 {} inv {inv} shift {shift}; second q2 {q2b} (2^{:.6}) rem2 {} inv \
{inv_b} shift {shift_b}; x[{j}] = {}: m {m} -> {mb}, o {o} -> {ob}; StatRow fails {fs:?}; NormRow fails {fn_:?}",
                    ss - q2 * N,
                    (q2b as f64).log2(),
                    total - q2b as u128 * N as u128,
                    x[j]
                );
                if q == 52 {
                    assert!(fs.is_empty() && fn_.is_empty(), "below 2^52 the second quotient meets every check of the row");
                } else {
                    assert_eq!(fs, [top_cell(q, q2b, stat_at)], "Llama 3's row refuses it by its quotient's top cell");
                    assert_eq!(fn_, [top_cell(q, q2b, norm_at)], "Llama 3's row refuses it by its quotient's top cell");
                }
            }
        }
    }
    // A sum of squares of 2^32 - 1 has no second quotient below 2^52.
    let ss = (1u64 << 32) - 1;
    assert!((ss as u128 + P) / N as u128 >= 1 << 52);
}

/// At each template's cap on the width, and at every size a row of RMSNorm or LayerNorm takes there, `n 2^Q <= p` for
/// its quotient's bits `Q`: no second quotient. One more than the cap is refused by the description's check.
#[test]
fn no_second_quotient_at_any_width_the_caps_allow() {
    let fits = |n: u64, q: u32| (n as u128) << q <= P;
    let cap = |s: tensor_model::rotary::Sizes| {
        let mut w = s;
        w.d = 1;
        while {
            let mut next = w;
            next.d += 1;
            next.in_range()
        } {
            w.d += 1;
        }
        w.d as u64
    };
    for (name, s, bound) in [("Gemma 3", GEMMA3, g::RES_MAX), ("Llama 3.2 1B", LLAMA32_1B, RES), ("Llama 3.1 8B", LLAMA31_8B, RES)] {
        let c = cap(s);
        let q = rms::q2_bits(bound);
        println!("RESULT {name}'s form: width cap {c}, the residual's quotient below 2^{q}: c 2^q {} p", if fits(c, q) { "<=" } else { ">" });
        assert!(fits(c, q), "{name}: the width cap {c} and a quotient of {q} bits");
        assert!(s.in_range() && s.d as u64 <= c);
    }
    // Gemma 3's norms on the queries and keys and after each half block: a head's size and the width, within RN_MAX.
    assert!(fits(2048, rms::q2_bits(g::RN_MAX)));
    // GPT-2's template: LayerNorm's quotient below 2^51 (tensor-full's lnrow::Q2_W), the width below 2^13.
    let mut s = Gpt2Sizes::GPT2;
    s.d = 8191;
    assert!(s.in_range() && fits(8191, 51));
    s.d = 8192;
    assert!(!s.in_range() && !fits(8192, 51));
}
