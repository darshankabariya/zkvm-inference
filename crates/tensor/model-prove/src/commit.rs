//! The commitments, the batching and the openings of the first slice's prover (crates/tensor/prove), written
//! again to hold less memory, with the same proof word for word (the tests below compare the two). Each reads
//! its vector a column at a time ([`Columns`]): a full request's vector is 28 GB, more than the laptop holds,
//! and is made column by column from the segments of a store (milestone M19).
//!
//! | Step | The first slice's prover holds | This one holds |
//! |---|---|---|
//! | commitment | each column's codeword, and the tree of the rows with its leaves | eight columns' codewords at a time, and each row's SHA-256 state, taken one block further for each eight (eight elements are a block); then the tree without its leaves: an opening gives both rows of a leaf pair, so it reads the tree from the level above them |
//! | batching | the claims' weights over the whole vector, then the vector and the weights folded once | while the vector folded would be more than 2^`hold` entries, a round's sums column by column, each column folded on the fly and its weights made segment by segment; then the vector and the weights folded that far |
//! | opening | each column's codeword | the combined column made column by column, its codeword (the encoding is linear), and each column encoded again, one at a time, for the rows the queries open |
use std::collections::BTreeMap;

use rayon::prelude::*;
use tensor_prove::merkle::{pair_tree, Tree};
use tensor_prove::ntt::encode;
use tensor_prove::poly::{eq_table, fold, fold_base, line, PAR};
use tensor_prove::prover::Ctx;
use tensor_verify::field::{root_of_unity, Gl, Gl2};
use tensor_verify::layout::Layout;
use tensor_verify::sponge::{leaf_of_digest, Digest, Perm16};
use tensor_verify::sumcheck::interpolate;
use tensor_model::draw::{challenge, passes, NONCE_MAX};
use tensor_verify::tables::{eq, eq_bits};
use tensor_verify::verifier::{fold as fold_pair, Claim};

use crate::store::Store;

/// A vector given a column at a time: 2^`n` entries in columns of 2^`h`, of which the first `cols` may be
/// nonzero.
pub trait Columns: Sync {
    fn n(&self) -> u32;
    fn h(&self) -> u32;
    fn cols(&self) -> usize;
    /// Column `c`'s 2^h values.
    fn col(&self, c: usize) -> Vec<Gl>;
    /// Gives back the pages of a mapped store the columns are read from (`Store::release`), between phases.
    fn release(&self) {}
    /// Column `c` as the pieces of segments it is made of, if the vector is a store's segments laid out: each
    /// (segment, first entry of it, place in the column, entries). An engine that holds the segments makes the
    /// column from them (milestone M22).
    fn pieces(&self, _c: usize) -> Option<&[(usize, usize, usize, usize)]> {
        None
    }
}

/// A vector held whole.
pub struct Whole<'a> {
    pub v: &'a [Gl],
    pub h: u32,
    pub cols: usize,
}

impl Columns for Whole<'_> {
    fn n(&self) -> u32 {
        self.v.len().trailing_zeros()
    }
    fn h(&self) -> u32 {
        self.h
    }
    fn cols(&self) -> usize {
        self.cols
    }
    fn col(&self, c: usize) -> Vec<Gl> {
        self.v[c << self.h..(c + 1) << self.h].to_vec()
    }
}

/// The vector of a store's segments laid out by a layout, each column made from the segments in it.
pub struct Segments<'a> {
    store: &'a Store,
    lay: &'a Layout<usize>,
    /// Each column's pieces: the segment, the first entry of it in the column, where it goes, how many.
    by_col: Vec<Vec<(usize, usize, usize, usize)>>,
}

impl<'a> Segments<'a> {
    pub fn new(store: &'a Store, lay: &'a Layout<usize>) -> Self {
        let mut by_col = vec![Vec::new(); lay.cols];
        let height = 1usize << lay.h;
        for &(s, log, off) in &lay.segs {
            let len = 1usize << log;
            assert_eq!(store.seg(s).len(), len, "segment {s} has its layout's length");
            let mut from = 0;
            while from < len {
                let at = off + from;
                let (c, in_col) = (at >> lay.h, at & (height - 1));
                let n = (len - from).min(height - in_col);
                by_col[c].push((s, from, in_col, n));
                from += n;
            }
        }
        Segments { store, lay, by_col }
    }
}

struct Dst(*mut Gl);
// SAFETY: each segment of a column is copied to its own range, and the ranges do not overlap.
unsafe impl Sync for Dst {}
unsafe impl Send for Dst {}

impl Columns for Segments<'_> {
    fn n(&self) -> u32 {
        self.lay.n
    }
    fn h(&self) -> u32 {
        self.lay.h
    }
    fn cols(&self) -> usize {
        self.lay.cols
    }
    fn col(&self, c: usize) -> Vec<Gl> {
        let mut out = vec![Gl::ZERO; 1usize << self.lay.h];
        let dst = Dst(out.as_mut_ptr());
        let dst = &dst;
        self.by_col[c].par_iter().with_min_len(16).for_each(|&(s, from, at, n)| {
            let v = &self.store.seg(s)[from..from + n];
            // SAFETY: see `Dst`; the range lies inside the column (`Segments::new`).
            unsafe { core::ptr::copy_nonoverlapping(v.as_ptr(), dst.0.add(at), n) };
        });
        // A pass reads every column, more than the machine holds: the column's pages go back once it is read
        // (`Store::give_back`; nothing for a store held in memory).
        self.store.give_back(self.by_col[c].iter().map(|&(s, from, _, n)| (s, from, n)));
        out
    }
    fn release(&self) {
        self.store.release();
    }
    fn pieces(&self, c: usize) -> Option<&[(usize, usize, usize, usize)]> {
        Some(&self.by_col[c])
    }
}

/// A committed vector: its sizes and the tree of its codeword's rows, without the leaves.
pub struct Com {
    pub n: u32,
    pub h: u32,
    pub cols: usize,
    pub tree: Tree,
}

impl Com {
    pub fn root(&self) -> Digest {
        self.tree.root()
    }
}

/// SHA-256's initial state.
pub const IV: [u32; 8] = [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
const CHUNK: usize = 1 << 12;

/// The commitment of a vector given a column at a time: the columns encoded eight at a time, each row's
/// SHA-256 taken one block further for each eight, its last block or two with the padding; each row's leaf
/// what tensor-verify's `leaf_of_row` gives (row `(leaf >> 1) + (leaf & 1) * half` of the codewords, as
/// tensor-prove's `row_tree` has it); then the tree, without its leaves.
pub fn commit<P: Perm16 + Default>(src: &impl Columns) -> Com {
    let (n, h, cols) = (src.n(), src.h(), src.cols());
    assert!(cols >= 1 && cols << h <= 1usize << n, "a vector of its columns' sizes");
    let size = 2usize << h;
    let half = size / 2;
    let bits = 64 * cols as u64;
    let mut states = vec![IV; size];
    let mut c = 0;
    while c < cols {
        let g = (cols - c).min(8);
        let cws: Vec<Vec<Gl>> = (c..c + g).map(|k| encode(&src.col(k))).collect();
        let last = c + g == cols;
        states.par_chunks_mut(CHUNK).enumerate().for_each(|(ci, out)| {
            let mut buf = [0u8; 128];
            for (k, st) in out.iter_mut().enumerate() {
                let leaf = ci * CHUNK + k;
                let j = (leaf >> 1) + (leaf & 1) * half;
                for (i, cw) in cws.iter().enumerate() {
                    buf[8 * i..8 * i + 8].copy_from_slice(&cw[j].0.to_le_bytes());
                }
                let mut end = 64;
                if last {
                    // SHA-256's padding: 0x80, zeros, the length in bits, big-endian, in one block or two.
                    let used = 8 * g;
                    end = if used + 9 <= 64 { 64 } else { 128 };
                    buf[used] = 0x80;
                    buf[used + 1..end - 8].fill(0);
                    buf[end - 8..end].copy_from_slice(&bits.to_be_bytes());
                }
                for blk in buf[..end].chunks_exact(64) {
                    let block: [u8; 64] = blk.try_into().expect("a block of 64 bytes");
                    sha2::compress256(st, &[block.into()]);
                }
            }
        });
        c += g;
    }
    Com { n, h, cols, tree: tree_of_states::<P>(states) }
}

/// The tree of a commitment's rows from each row's SHA-256 state, without its leaves: each leaf what
/// tensor-verify's `leaf_of_digest` gives of the row's digest. Public for the card's commitment (milestone M20),
/// which takes the states on a card.
pub fn tree_of_states<P: Perm16 + Default>(states: Vec<[u32; 8]>) -> Tree {
    let mut leaves = vec![[0u32; 8]; states.len()];
    leaves.par_chunks_mut(CHUNK).zip(states.par_chunks(CHUNK)).for_each(|(out, st)| {
        let mut p = P::default();
        for (o, s) in out.iter_mut().zip(st) {
            let mut sha = [0u8; 32];
            for (i, w) in s.iter().enumerate() {
                sha[4 * i..4 * i + 4].copy_from_slice(&w.to_be_bytes());
            }
            *o = leaf_of_digest(&mut p, &sha);
        }
    });
    drop(states);
    let mut tree = Tree::new::<P>(leaves);
    tree.levels[0] = Vec::new();
    tree
}

/// [`tree_of_states`] with the permutation applied to many states together (`tensor_prove::merkle::Many`,
/// milestone M26): the same tree, digest for digest.
pub fn tree_of_states_many(many: tensor_prove::merkle::Many, states: Vec<[u32; 8]>) -> Tree {
    let leaves = tensor_prove::merkle::leaves_of_states_many(many, &states);
    drop(states);
    let mut tree = Tree::new_many(many, leaves);
    tree.levels[0] = Vec::new();
    tree
}

/// A round of a sumcheck: its values written and taken into the transcript; the challenge, drawn as the whole
/// request's verifier draws it (`tensor_model::draw::challenge`, milestone M33).
pub fn round<P: Perm16>(cx: &mut Ctx<P>, e: &[Gl2]) -> Gl2 {
    for v in e {
        cx.w.gl2(*v);
    }
    cx.t.gl2s(e);
    challenge(&mut cx.t)
}

/// Nonces tried together in the search of [`grind`].
const GRIND_CHUNK: u64 = 1 << 14;

/// The time the searches of [`grind`] took since the process began, in nanoseconds: the host's commands print it
/// for their records. Nothing of the proof depends on it.
pub static GRIND_NANOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// The proof of work before a draw (`tensor_model::draw::grind`, milestone M33): the input absorbed so far
/// permuted in, then the first nonce from 0 up that passes from that state, found [`GRIND_CHUNK`] nonces at a
/// time, each thread on a permutation of its own; written to the proof after the mark `name`, and taken into the
/// transcript with the squeeze the verifier checks. The first that passes is the same for every prover, so the
/// proof is the same word for word.
pub fn grind<P: Perm16 + Default>(cx: &mut Ctx<P>, name: &str) -> u64 {
    let start = std::time::Instant::now();
    cx.t.squeeze_words();
    let state = *cx.t.perm.state();
    let mut base = 0u64;
    let nonce = loop {
        assert!(base <= NONCE_MAX - GRIND_CHUNK, "prover: no nonce of the proof of work below 2^60");
        let found = (base..base + GRIND_CHUNK)
            .into_par_iter()
            .map_init(P::default, |probe, n| (n, passes(probe, &state, n)))
            .find_first(|&(_, ok)| ok);
        if let Some((n, _)) = found {
            break n;
        }
        base += GRIND_CHUNK;
    };
    GRIND_NANOS.fetch_add(start.elapsed().as_nanos() as u64, std::sync::atomic::Ordering::Relaxed);
    cx.w.mark(name.to_string());
    cx.w.u64(nonce);
    cx.t.int(nonce);
    let w = cx.t.squeeze_words();
    assert!(w[0] & ((1 << tensor_model::draw::GRIND_BITS) - 1) == 0, "prover: the nonce found does not pass");
    nonce
}

pub fn ensure(ok: bool, what: &str, strict: bool) {
    if !ok && strict {
        panic!("prover: {what}");
    }
}

type Sums = [Gl2; 3];

fn add3(a: Sums, b: Sums) -> Sums {
    core::array::from_fn(|x| a[x].add(b[x]))
}

/// The sums of one round of the batching over the pairs `m` of `pairs`, `a` the vector's pair and `b` the
/// weights'.
fn pair_sums(a0: Gl2, a1: Gl2, b0: Gl2, b1: Gl2) -> Sums {
    let a = line::<3>(a0, a1);
    let b = line::<3>(b0, b1);
    core::array::from_fn(|x| a[x].mul(b[x]))
}

/// The claims of one segment: its offset and log2 of its length, and each claim's weight and point.
pub type SegClaims<'a> = ((usize, u32), Vec<(Gl2, &'a Vec<Gl2>)>);

/// The weights of the claims on column `c` (2^`h` places, the segments in `segs`), folded on their lowest `j`
/// variables with `r`: 2^(h - j) entries. A claim's table folded is `eq(point[..j], r)` times the table of the
/// rest of its point; a segment shorter than 2^j folds into one entry, times `eq` of its offset's bits from its
/// length to `j` with `r`.
fn weights(segs: &[SegClaims], c: usize, h: u32, j: u32, r: &[Gl2]) -> Vec<Gl2> {
    let mut w = vec![Gl2::ZERO; 1usize << (h - j)];
    for ((off, log), list) in segs {
        let rel = off - (c << h);
        if *log >= j {
            let at = rel >> j;
            let dst = &mut w[at..at + (1usize << (log - j))];
            for (p, point) in list {
                let scale = p.mul(eq(&point[..j as usize], r));
                let et = eq_table(&point[j as usize..]);
                dst.par_iter_mut().zip(et.par_iter()).with_min_len(PAR).for_each(|(d, e)| *d = d.add(scale.mul(*e)));
            }
        } else {
            let mut bitf = Gl2::ONE;
            for b in *log..j {
                let rb = r[b as usize];
                bitf = bitf.mul(if (rel >> b) & 1 == 1 { rb } else { Gl2::ONE.sub(rb) });
            }
            let sum = list.iter().fold(Gl2::ZERO, |acc, (p, point)| acc.add(p.mul(eq(point, &r[..*log as usize]))));
            w[rel >> j] = w[rel >> j].add(sum.mul(bitf));
        }
    }
    w
}

/// Column `c` of `src` folded on its lowest `j` variables with `r`.
fn folded(src: &impl Columns, c: usize, r: &[Gl2]) -> Vec<Gl2> {
    let col = src.col(c);
    if r.is_empty() {
        return col.par_iter().with_min_len(PAR).map(|&x| Gl2::from_base(x)).collect();
    }
    let mut v = fold_base(&col, r[0]);
    drop(col);
    for &x in &r[1..] {
        v = fold(&v, x);
    }
    v
}

/// The batching's claim, the sum of the claims' values weighted by the powers of `lambda`, and the claims grouped
/// by segment, in order, then by column (2^`h` places a column), each with its weight.
pub fn by_column(claims: &[Claim], lambda: Gl2, h: u32, cols: usize) -> (Gl2, Vec<Vec<SegClaims<'_>>>) {
    let mut claim = Gl2::ZERO;
    let mut pw = Gl2::ONE;
    let mut by_seg: BTreeMap<(usize, u32), Vec<(Gl2, &Vec<Gl2>)>> = BTreeMap::new();
    for c in claims {
        claim = claim.add(pw.mul(c.value));
        assert_eq!(c.point.len(), c.log as usize, "a claim's point has its segment's variables");
        by_seg.entry((c.offset, c.log)).or_default().push((pw, &c.point));
        pw = pw.mul(lambda);
    }
    let mut by_col: Vec<Vec<SegClaims>> = (0..cols).map(|_| Vec::new()).collect();
    for (k, list) in by_seg {
        let c = k.0 >> h;
        assert!(c < cols && k.0 + (1usize << k.1) <= (c + 1) << h, "a claim inside one column");
        by_col[c].push((k, list));
    }
    (claim, by_col)
}

/// The claims on one commitment reduced to one point: what tensor-prove's `batch` writes. While the vector
/// folded would be more than 2^`hold` entries (and at least for the first round), a round's sums are taken
/// column by column, each column folded on the fly and its weights made segment by segment; then the vector
/// and the weights folded that far are held for the rounds left.
pub fn batch<P: Perm16>(cx: &mut Ctx<P>, src: &impl Columns, claims: &[Claim], strict: bool, hold: u32) -> (Vec<Gl2>, Gl2) {
    let (n, h, cols) = (src.n(), src.h(), src.cols());
    assert!(n >= 1 && h >= 1 && cols << h <= 1usize << n, "a vector of 2^n, n at least 1");
    let lambda = challenge(&mut cx.t);
    let (mut claim, by_col) = by_column(claims, lambda, h, cols);
    let streamed = n.saturating_sub(hold).clamp(1, h);
    let mut rho: Vec<Gl2> = Vec::with_capacity(n as usize);
    // The columns are read in turn; the pages of each go back once it is read (`Segments::col`).
    for j in 0..streamed {
        let mut s: Sums = [Gl2::ZERO; 3];
        for c in 0..cols {
            let segs = &by_col[c];
            if segs.is_empty() {
                continue;
            }
            let v = folded(src, c, &rho);
            let w = weights(segs, c, h, j, &rho);
            let part = (0..v.len() / 2)
                .into_par_iter()
                .with_min_len(PAR)
                .map(|m| pair_sums(v[2 * m], v[2 * m + 1], w[2 * m], w[2 * m + 1]))
                .reduce_with(add3)
                .unwrap_or([Gl2::ZERO; 3]);
            s = add3(s, part);
        }
        ensure(s[0].add(s[1]) == claim, "a round of the batching", strict);
        let r = round(cx, &s);
        claim = interpolate(&s, r);
        rho.push(r);
    }
    // The vector and the weights folded `streamed` times, column after column.
    let per = 1usize << (h - streamed);
    let mut vv = vec![Gl2::ZERO; 1usize << (n - streamed)];
    let mut wl = vec![Gl2::ZERO; 1usize << (n - streamed)];
    for c in 0..cols {
        vv[c * per..(c + 1) * per].copy_from_slice(&folded(src, c, &rho));
        wl[c * per..(c + 1) * per].copy_from_slice(&weights(&by_col[c], c, h, streamed, &rho));
    }
    for _ in streamed..n {
        let s = (0..vv.len() / 2)
            .into_par_iter()
            .with_min_len(PAR)
            .map(|m| pair_sums(vv[2 * m], vv[2 * m + 1], wl[2 * m], wl[2 * m + 1]))
            .reduce_with(add3)
            .unwrap_or([Gl2::ZERO; 3]);
        ensure(s[0].add(s[1]) == claim, "a round of the batching", strict);
        let r = round(cx, &s);
        claim = interpolate(&s, r);
        rho.push(r);
        vv = fold(&vv, r);
        wl = fold(&wl, r);
    }
    let y = vv[0];
    cx.w.gl2(y);
    cx.t.gl2(y);
    ensure(claim == y.mul(wl[0]), "the batching's last round", strict);
    (rho, y)
}

/// The codeword of a column of the extension: each of its two parts encoded (the encoding is linear over
/// Goldilocks).
fn encode2(g: &[Gl2]) -> Vec<Gl2> {
    let (a, b): (Vec<Gl>, Vec<Gl>) = g.par_iter().with_min_len(PAR).map(|x| (Gl(x.0[0]), Gl(x.0[1]))).unzip();
    let (ea, eb) = rayon::join(|| encode(&a), || encode(&b));
    drop((a, b));
    ea.par_iter().zip(eb.par_iter()).with_min_len(PAR).map(|(x, y)| Gl2([x.0, y.0])).collect()
}

/// One opening of the BaseFold kind of the vector of `src` committed in `com`, at `point`, value `value`: what
/// tensor-prove's `open` writes, from no codeword held.
#[allow(clippy::too_many_arguments)]
pub fn open<P: Perm16 + Default>(cx: &mut Ctx<P>, com: &Com, src: &impl Columns, point: &[Gl2], value: Gl2, queries: usize, name: &str, strict: bool) {
    let (h, cols) = (com.h, com.cols);
    let nsz = 1usize << h;
    let (low, high) = point.split_at(h as usize);
    let coeff: Vec<Gl2> = (0..cols).map(|c| eq_bits(c, high)).collect();
    let mut g: Vec<Gl2> = vec![Gl2::ZERO; nsz];
    for (c, &k) in coeff.iter().enumerate() {
        let col = src.col(c);
        g.par_iter_mut().zip(col.par_iter()).with_min_len(PAR).for_each(|(a, &x)| *a = a.add(k.mul_base(x)));
    }
    let mut layer: Vec<Gl2> = encode2(&g);
    let mut eqt = eq_table(low);
    let mut claim = value;
    let mut rs = Vec::with_capacity(h as usize);
    let mut layers: Vec<Vec<Gl2>> = Vec::with_capacity(h as usize);
    let mut trees: Vec<Tree> = Vec::with_capacity(h as usize);
    let w_inv = root_of_unity(h + 1).inverse();
    let mut wk = w_inv;
    for k in 0..h {
        let s = (0..g.len() / 2)
            .into_par_iter()
            .with_min_len(PAR)
            .map(|m| pair_sums(g[2 * m], g[2 * m + 1], eqt[2 * m], eqt[2 * m + 1]))
            .reduce_with(add3)
            .unwrap_or([Gl2::ZERO; 3]);
        ensure(s[0].add(s[1]) == claim, "a round of an opening", strict);
        let r = round(cx, &s);
        claim = interpolate(&s, r);
        rs.push(r);
        g = fold(&g, r);
        eqt = fold(&eqt, r);
        let half = layer.len() / 2;
        const CH: usize = 1 << 12;
        let mut next = vec![Gl2::ZERO; half];
        let prev = &layer;
        next.par_chunks_mut(CH).enumerate().for_each(|(c, out)| {
            let mut y = wk.pow((c * CH) as u64);
            for (i, o) in out.iter_mut().enumerate() {
                let j = c * CH + i;
                *o = fold_pair(prev[j], prev[j + half], r, y);
                y = y.mul(wk);
            }
        });
        wk = wk.mul(wk);
        if k + 1 < h {
            let tree = pair_tree::<P>(&next);
            let root = tree.root();
            cx.w.digest(&root);
            cx.t.words(&root);
            trees.push(tree);
        }
        layers.push(core::mem::replace(&mut layer, next));
    }
    let constant = layer[0];
    ensure(layer.len() == 2 && layer[1] == constant && g[0] == constant, "the folded constant", strict);
    cx.w.gl2(constant);
    cx.t.gl2(constant);
    ensure(claim == constant.mul(eq(low, &rs)), "the opening's last round", strict);
    grind(cx, &format!("open.{name}.work"));
    let indices = cx.t.indices(queries, h);
    // The rows the queries open, each column encoded again.
    let mut rows: Vec<Vec<[Gl; 2]>> = vec![vec![[Gl::ZERO; 2]; cols]; indices.len()];
    for c in 0..cols {
        let cw = encode(&src.col(c));
        for (q, &j) in indices.iter().enumerate() {
            rows[q][c] = [cw[j as usize], cw[j as usize + nsz]];
        }
    }
    for (qi, &j) in indices.iter().enumerate() {
        let j = j as usize;
        if qi == 0 {
            cx.w.mark(format!("open.{name}.query0.row"));
        }
        for c in 0..cols {
            cx.w.gl(rows[qi][c][0]);
        }
        for c in 0..cols {
            cx.w.gl(rows[qi][c][1]);
        }
        if qi == 0 {
            cx.w.mark(format!("open.{name}.query0.path"));
        }
        for d in com.tree.path(1, j) {
            cx.w.digest(&d);
        }
        let mut pos = j;
        for k in 1..h as usize {
            let lk = &layers[k];
            let half = lk.len() / 2;
            let jk = if pos >= half { pos - half } else { pos };
            cx.w.gl2(lk[jk]);
            cx.w.gl2(lk[jk + half]);
            for d in trees[k - 1].path(0, jk) {
                cx.w.digest(&d);
            }
            pos = jk;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tensor_prove::prover::Writer;
    use tensor_verify::sponge::stand_in::TestPerm;
    use tensor_verify::sponge::Sponge;

    fn rng(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        *seed >> 11
    }

    fn ctx() -> Ctx<TestPerm> {
        Ctx { t: Sponge::new(TestPerm::default()), w: Writer::default() }
    }

    /// The claims of a layout of segments of 2^0 to 2^5, several on some, some sharing a point.
    fn instance() -> (Layout<usize>, Vec<Gl>, Vec<Claim>) {
        let logs = [5u32, 0, 3, 0, 0, 1, 4, 2, 0];
        let lay = Layout::new(logs.iter().enumerate().map(|(i, &l)| (i, l)).collect());
        let mut s = 7u64;
        let v: Vec<Gl> = (0..1usize << lay.n).map(|_| Gl(rng(&mut s) % tensor_verify::field::G)).collect();
        let mut claims = Vec::new();
        for &(seg, log, off) in &lay.segs {
            for k in 0..1 + seg % 3 {
                let point: Vec<Gl2> = (0..log).map(|_| Gl2([rng(&mut s) % 1000, rng(&mut s) % 1000])).collect();
                let value = tensor_prove::poly::mle(&v[off..off + (1 << log)], &point);
                claims.push(Claim { log, offset: off, point: point.clone(), value });
                if k == 0 && log > 0 {
                    claims.push(Claim { log, offset: off, point, value });
                }
            }
        }
        (lay, v, claims)
    }

    /// The claims at the points of `claims`, their values those of `v`.
    fn claims_of(lay: &Layout<usize>, v: &[Gl], claims: &[Claim]) -> Vec<Claim> {
        let _ = lay;
        claims.iter().map(|c| Claim { value: tensor_prove::poly::mle(&v[c.offset..c.offset + (1 << c.log)], &c.point), ..c.clone() }).collect()
    }

    #[test]
    fn the_batching_is_accepted_by_the_whole_requests_verifier_at_any_hold() {
        // Columns of 2^5; from every round streamed (`hold` 0) to the first alone (`hold` at least n - 1). Until
        // M33 the batching was held word for word to the first slice's prover; since M33 its challenges are the
        // whole request's (tensor_model::draw), so it is held to the whole request's verifier, and its words to
        // be the same at every `hold`.
        let (lay, v, claims) = instance();
        assert!(lay.n == 7 && lay.segs.iter().all(|&(_, log, off)| off >> 5 == (off + (1 << log) - 1) >> 5));
        // The four columns, and the first three with the fourth zero, as a commitment's columns past its
        // `cols` are.
        let mut v3 = v.clone();
        v3[96..].iter_mut().for_each(|x| *x = Gl::ZERO);
        for (v, cols) in [(&v, 4), (&v3, 3)] {
            let mut first: Option<Vec<u64>> = None;
            for hold in [0, 2, 3, 6, 7, 30] {
                let mut a = ctx();
                let cl = claims_of(&lay, v, &claims);
                let ra = batch(&mut a, &Whole { v, h: 5, cols }, &cl, true, hold);
                let mut t = Sponge::new(TestPerm::default());
                let mut rd = tensor_verify::reader::Reader::new(&a.w.words, 0);
                let rb = tensor_model::verify::batch(&mut t, &mut rd, &cl, lay.n, &tensor_verify::verifier::REQUEST_MSGS);
                rd.finish();
                assert_eq!(ra, rb, "{cols} columns, hold {hold}");
                match &first {
                    None => first = Some(a.w.words.clone()),
                    Some(w) => assert_eq!(&a.w.words, w, "{cols} columns, hold {hold}"),
                }
            }
        }
    }

    #[test]
    fn the_commitment_is_the_first_slices_at_any_number_of_columns() {
        // Eight columns make a block of each row's SHA-256: fewer, eight, more, and a multiple of eight.
        let mut s = 11u64;
        let v: Vec<Gl> = (0..1usize << 10).map(|_| Gl(rng(&mut s) % tensor_verify::field::G)).collect();
        for cols in [1usize, 2, 7, 8, 9, 15, 16, 17, 32] {
            let com = commit::<TestPerm>(&Whole { v: &v[..], h: 5, cols });
            let full = tensor_prove::prover::commit::<TestPerm>(&v, 10, 5, cols);
            assert_eq!(com.root(), full.tree.root(), "{cols} columns");
        }
    }

    #[test]
    fn a_stores_columns_are_its_laid_vector() {
        let (lay, _, _) = instance();
        let mut lens = vec![0usize; lay.segs.len()];
        for &(sg, log, _) in &lay.segs {
            lens[sg] = 1usize << log;
        }
        let mut st = crate::store::Store::memory(&lens);
        let mut s = 5u64;
        for (i, seg) in st.all_mut().into_iter().enumerate() {
            for x in seg.iter_mut() {
                *x = Gl(rng(&mut s) % 1000 + i as u64);
            }
        }
        let mut lay2 = lay.clone();
        lay2.h = 5;
        lay2.cols = 3;
        let laid = st.laid(&lay2);
        let seg = Segments::new(&st, &lay2);
        for c in 0..3 {
            assert_eq!(seg.col(c), laid.vec[c << 5..(c + 1) << 5].to_vec());
        }
    }

    #[test]
    fn the_opening_is_accepted_by_the_whole_requests_verifier() {
        // Until M33 the opening was held word for word to the first slice's prover; since M33 its challenges are
        // the whole request's and it has a proof of work before its queries (tensor_model::draw), so it is held
        // to the whole request's verifier, with the commitment the first slice's.
        let (lay, v, claims) = instance();
        // Columns of 2^h for a vector of 2^n: h below n, so that there are several columns.
        let (h, cols) = (lay.n - 2, 4usize);
        let mut s = 3u64;
        let point: Vec<Gl2> = (0..lay.n).map(|_| Gl2([rng(&mut s) % 1000, rng(&mut s) % 1000])).collect();
        let value = tensor_prove::poly::mle(&v, &point);
        let n = lay.n;
        let mut lay2 = lay;
        lay2.h = h;
        lay2.cols = cols;
        let src = Whole { v: &v, h: lay2.h, cols: lay2.cols };
        let com = commit::<TestPerm>(&src);
        let full = tensor_prove::prover::commit::<TestPerm>(&v, n, h, cols);
        assert_eq!(com.root(), full.tree.root());
        let mut a = ctx();
        open(&mut a, &com, &src, &point, value, tensor_verify::layout::QUERIES, "x", true);
        let names: Vec<&str> = a.w.marks.iter().map(|m| m.0.as_str()).collect();
        assert_eq!(names, ["open.x.work", "open.x.query0.row", "open.x.query0.path"]);
        let mut t = Sponge::new(TestPerm::default());
        let mut hp = TestPerm::default();
        let mut rd = tensor_verify::reader::Reader::new(&a.w.words, 0);
        let msgs = &tensor_verify::verifier::REQUEST_MSGS;
        tensor_model::opening::open(&mut t, &mut hp, &mut rd, &com.root(), h, cols, &point, value, msgs, "the proof of work");
        rd.finish();
        let _ = claims;
    }
}
