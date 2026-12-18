//! Milestone M38: R's queried rows by int8 products (include/card/api.h, `eq_split`, `planes`, `rows_int8` and
//! `rows_side`) and its combined column from the int8 copy (`combine_int8`), against what the engine did before:
//! each column encoded and its symbols gathered at the queries' indices (`encode`, `gather`), and the combined column
//! made by `axpy_base` over whole columns. Columns of 2^18 entries, so that the sums of int8 products cross their
//! chunks of 2^17, with side pieces of 32-bit and whole elements, one across a chunk's end and one at an odd place.
//! The host's table always, the card's too under the feature `cuda`. No security claim.
use core::ffi::c_void;

use tensor_card::engine::Buf;
use tensor_card::Table;
use tensor_verify::field::{root_of_unity, Gl, Gl2, G};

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

/// SplitMix64: the test's own numbers, the same on every run.
struct Mix(u64);

impl Mix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn el(&mut self) -> u64 {
        self.next() % G
    }
}

/// A side piece: its column, its place and its values, of the class of `es` (4: i32, 8: whole elements).
struct Piece {
    col: usize,
    at: usize,
    es: u32,
    v: Vec<u64>,
}

impl Piece {
    /// The piece's entries as the table holds them: four bytes each for i32, eight for whole elements.
    fn held(&self, t: &'static Table) -> Buf {
        match self.es {
            4 => {
                let bytes: Vec<u8> = self.v.iter().flat_map(|&x| (Gl(x).to_i64() as i32).to_le_bytes()).collect();
                let words: Vec<u64> = bytes.chunks(8).map(|c| {
                    let mut w = [0u8; 8];
                    w[..c.len()].copy_from_slice(c);
                    u64::from_le_bytes(w)
                }).collect();
                Buf::of(t, &words)
            }
            _ => Buf::of(t, &self.v),
        }
    }
}

const H: u32 = 18;
const COLS: usize = 3;
const QUERIES: usize = 203;

/// Three columns of 2^18 int8 entries, zero where a side piece lies, and the side pieces.
fn columns() -> (Vec<Vec<i8>>, Vec<Piece>) {
    let mut mix = Mix(38);
    let n = 1usize << H;
    let mut cols: Vec<Vec<i8>> = (0..COLS).map(|_| (0..n).map(|_| mix.next() as i8).collect()).collect();
    // The ends of the class first, then any value.
    let mut i32s = vec![i32::MIN, i32::MAX, -1, 0, 1, -128, 127];
    i32s.extend((0..2993).map(|_| mix.next() as i32));
    let mut els = vec![0, 1, G - 1, 0x7F7F_7F7F_7F7F_7F7F, 0x7F7F_7F7F_7F7F_7F80, 1 << 63];
    els.extend((0..95).map(|_| mix.el()));
    let pieces = vec![
        // Across the end of the first chunk of 2^17 entries.
        Piece { col: 0, at: (1 << 17) - 1500, es: 4, v: i32s.iter().map(|&x| Gl::from_i64(i64::from(x)).0).collect() },
        // At an odd place.
        Piece { col: 2, at: 7, es: 8, v: els },
        // At the column's end.
        Piece { col: 1, at: n - 64, es: 4, v: (0..64).map(|_| Gl::from_i64(i64::from(mix.next() as i32)).0).collect() },
    ];
    for p in &pieces {
        cols[p.col][p.at..p.at + p.v.len()].iter_mut().for_each(|x| *x = 0);
    }
    (cols, pieces)
}

/// Column c whole, as field elements: its int8 entries with the side pieces' values in their places.
fn whole(cols: &[Vec<i8>], pieces: &[Piece], c: usize) -> Vec<u64> {
    let mut w: Vec<u64> = cols[c].iter().map(|&x| Gl::from_i64(i64::from(x)).0).collect();
    for p in pieces.iter().filter(|p| p.col == c) {
        w[p.at..p.at + p.v.len()].copy_from_slice(&p.v);
    }
    w
}

/// Bytes as the words of a buffer.
fn words(b: &[i8]) -> Vec<u64> {
    b.chunks(8)
        .map(|c| {
            let mut w = [0u8; 8];
            for (x, &y) in w.iter_mut().zip(c) {
                *x = y as u8;
            }
            u64::from_le_bytes(w)
        })
        .collect()
}

#[test]
fn a_values_eight_digits_give_it_back() {
    let _turn = turn();
    let mut mix = Mix(8);
    // The bound of the digits' first form and its neighbours, the field's ends, and any value.
    let mut v = vec![0, 1, 2, 127, 128, 255, 256, G - 1, G - 2, 1 << 63, (1 << 63) - 1, 0x7F7F_7F7F_7F7F_7F7F];
    v.extend([0x7F7F_7F7F_7F7F_7F80, 0x7F7F_7F7F_7F7F_7F7E, 0x8080_8080_8080_8080, G - 0x8080_807F_8080_8081]);
    v.extend((0..1000).map(|_| mix.el()));
    let n = v.len();
    for (name, t) in tables() {
        let vals = Buf::of(t, &v);
        let mut out = Buf::new(t, n);
        // SAFETY: n values in, eight bytes each out.
        unsafe { (t.planes)(vals.w(), n as u64, 0, out.wm() as *mut c_void) };
        let bytes: Vec<u8> = out.get(0, n).iter().flat_map(|w| w.to_le_bytes()).collect();
        for (q, &x) in v.iter().enumerate() {
            let back = (0..8).fold(Gl::ZERO, |acc, p| acc.add(Gl::from_i64(i64::from(bytes[q * 8 + p] as i8)).mul(Gl(1 << (8 * p)))));
            assert_eq!(back, Gl(x), "the {name}'s table: the digits of {x:#x}");
        }
    }
}

#[test]
fn r_s_rows_by_int8_products_are_the_encoded_columns_symbols() {
    let _turn = turn();
    let (cols, pieces) = columns();
    let n = 1usize << H;
    let mut mix = Mix(406);
    let indices: Vec<u64> = (0..QUERIES).map(|_| mix.next() % n as u64).collect();
    let idx: Vec<u64> = indices.iter().flat_map(|&j| [j, j + n as u64]).collect();
    let lo = (H - 1).min(16);
    let w = root_of_unity(H + 1);
    let xs: Vec<u64> = indices.iter().map(|&j| w.pow(j).0).collect();
    for (name, t) in tables() {
        // What the engine did before: each column whole, encoded, its symbols gathered.
        let mut want = vec![vec![0u64; idx.len()]; COLS];
        let mut cw = Buf::new(t, 2 * n);
        for (c, got) in want.iter_mut().enumerate() {
            let col = Buf::of(t, &whole(&cols, &pieces, c));
            // SAFETY: the column holds 2^h words, the codeword 2^(h+1); the indices lie inside it.
            unsafe {
                (t.encode)(col.w() as *const c_void, 8, H, cw.wm());
                (t.gather)(cw.w(), idx.as_ptr(), idx.len() as u32, got.as_mut_ptr());
            }
        }
        // The int8 products and the side pieces.
        let copy: Vec<Buf> = cols.iter().map(|c| Buf::of(t, &words(c))).collect();
        let held: Vec<Buf> = pieces.iter().map(|p| p.held(t)).collect();
        let ptrs: Vec<*const c_void> = copy.iter().map(|b| b.w() as *const c_void).collect();
        let nq = QUERIES;
        let (mut elo, mut ehi) = (Buf::new(t, nq << lo), Buf::new(t, nq << (H - 1 - lo)));
        let (mut planes, mut sums) = (Buf::new(t, nq << lo), Buf::new(t, 2 * COLS * nq));
        // SAFETY: the sizes of api.h's functions.
        unsafe {
            (t.zero)(sums.wm(), (2 * COLS * nq) as u64);
            (t.eq_split)(xs.as_ptr(), nq as u32, H, lo, elo.wm(), ehi.wm());
            (t.planes)(elo.w(), (nq << lo) as u64, lo, planes.wm() as *mut c_void);
            (t.rows_int8)(ptrs.as_ptr(), COLS as u32, H, lo, nq as u32, planes.w() as *const c_void, ehi.w(), sums.wm());
            for (p, b) in pieces.iter().zip(&held) {
                let len = p.v.len() as u64;
                (t.rows_side)(b.w() as *const c_void, p.es, p.at as u64, len, p.col as u32, H, lo, nq as u32, elo.w(), ehi.w(), sums.wm());
            }
        }
        let got = sums.get(0, 2 * COLS * nq);
        for q in 0..nq {
            let x = Gl(xs[q]);
            for c in 0..COLS {
                let (a0, a1) = (Gl(got[2 * (c * nq + q)]), Gl(got[2 * (c * nq + q) + 1]));
                let at_x = Gl::ONE.sub(x).mul(a0).add(x.mul(a1));
                let at_minus_x = Gl::ONE.add(x).mul(a0).sub(x.mul(a1));
                assert_eq!(at_x.0, want[c][2 * q], "the {name}'s table: column {c}, query {q} (index {})", indices[q]);
                assert_eq!(at_minus_x.0, want[c][2 * q + 1], "the {name}'s table: column {c}, query {q} at -x");
            }
        }
    }
}

#[test]
fn r_s_combined_column_from_its_copy_is_axpy_bases() {
    let _turn = turn();
    let (cols, pieces) = columns();
    let n = 1usize << H;
    let mut mix = Mix(7);
    let coeff: Vec<Gl2> = (0..COLS).map(|_| Gl2([mix.el(), mix.el()])).collect();
    let flat: Vec<u64> = coeff.iter().flat_map(|k| k.0).collect();
    for (name, t) in tables() {
        let mut want = Buf::ext(t, n, Gl2::ZERO);
        for (c, k) in coeff.iter().enumerate() {
            let col = Buf::of(t, &whole(&cols, &pieces, c));
            // SAFETY: the column and g hold 2^h entries.
            unsafe { (t.axpy_base)(want.wm(), col.w() as *const c_void, 8, n as u64, k.0.as_ptr()) };
        }
        let copy: Vec<Buf> = cols.iter().map(|c| Buf::of(t, &words(c))).collect();
        let ptrs: Vec<*const c_void> = copy.iter().map(|b| b.w() as *const c_void).collect();
        let mut g = Buf::ext(t, n, Gl2::ZERO);
        // SAFETY: the copy's columns and g hold 2^h entries; a coefficient a column; each piece inside its column.
        unsafe {
            (t.combine_int8)(g.wm(), ptrs.as_ptr(), COLS as u32, n as u64, flat.as_ptr());
            for p in &pieces {
                let b = p.held(t);
                (t.axpy_base)(g.wm().add(2 * p.at), b.w() as *const c_void, p.es, p.v.len() as u64, coeff[p.col].0.as_ptr());
            }
        }
        assert_eq!(g.exts(n), want.exts(n), "the {name}'s table: the combined column");
    }
}
