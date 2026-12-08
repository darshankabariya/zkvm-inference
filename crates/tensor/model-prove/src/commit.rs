//! The commitments, the batching and the openings of the first slice's prover (crates/tensor/prove), written
//! again to hold less memory, with the same proof word for word (the tests below compare the two).
//!
//! | Step | The first slice's prover holds | This one holds |
//! |---|---|---|
//! | commitment | each column's codeword, and the tree of the rows with its leaves | the tree without its leaves: an opening gives both rows of a leaf pair, so it reads the tree from the level above them |
//! | batching | the claims' weights over the whole vector, then the vector and the weights folded once | the weights folded once, made segment by segment in two passes, the first for the round's sums and the second, after its challenge, for the fold |
//! | opening | each column's codeword | the combined codeword encoded from the combined column (the encoding is linear), and each column encoded again, one at a time, for the rows the queries open |
use std::collections::BTreeMap;

use rayon::prelude::*;
use tensor_prove::merkle::{pair_tree, row_tree, Tree};
use tensor_prove::ntt::encode;
use tensor_prove::poly::{eq_table, fold, fold_base, line, PAR};
use tensor_prove::prover::Ctx;
use tensor_verify::field::{root_of_unity, Gl, Gl2};
use tensor_verify::layout::Layout;
use tensor_verify::sponge::{Digest, Perm16};
use tensor_verify::sumcheck::interpolate;
use tensor_verify::tables::{eq, eq_bits};
use tensor_verify::verifier::{fold as fold_pair, Claim};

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

/// The commitment of the vector `v` laid out by `lay`: each column of 2^h encoded, the tree of the rows, and
/// the codewords and the leaves dropped.
pub fn commit<P: Perm16 + Default>(v: &[Gl], lay: &Layout<usize>) -> Com {
    let (n, h, cols) = (lay.n, lay.h, lay.cols);
    assert!(v.len() == 1 << n && cols << h <= v.len(), "a vector of the layout's size");
    let codewords: Vec<Vec<Gl>> = (0..cols).map(|c| encode(&v[c << h..(c + 1) << h])).collect();
    let mut tree = row_tree::<P>(&codewords);
    drop(codewords);
    tree.levels[0] = Vec::new();
    Com { n, h, cols, tree }
}

/// A round of a sumcheck: its values written and taken into the transcript; the challenge.
fn round<P: Perm16>(cx: &mut Ctx<P>, e: &[Gl2]) -> Gl2 {
    for v in e {
        cx.w.gl2(*v);
    }
    cx.t.gl2s(e);
    cx.t.challenge()
}

fn ensure(ok: bool, what: &str, strict: bool) {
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

/// The claims on one commitment reduced to one point: what tensor-prove's `batch` writes, with the weights
/// never laid out over the whole vector. `v` is the vector of 2^`n`.
pub fn batch<P: Perm16>(cx: &mut Ctx<P>, v: &[Gl], n: u32, claims: &[Claim], strict: bool) -> (Vec<Gl2>, Gl2) {
    assert!(n >= 1 && v.len() == 1 << n, "a vector of 2^n, n at least 1");
    let lambda = cx.t.challenge();
    // Each claim's weight, and the claims grouped by segment, in order.
    let mut claim = Gl2::ZERO;
    let mut pw = Gl2::ONE;
    let mut by_seg: BTreeMap<(usize, u32), Vec<(Gl2, &Vec<Gl2>)>> = BTreeMap::new();
    for c in claims {
        claim = claim.add(pw.mul(c.value));
        assert_eq!(c.point.len(), c.log as usize, "a claim's point has its segment's variables");
        by_seg.entry((c.offset, c.log)).or_default().push((pw, &c.point));
        pw = pw.mul(lambda);
    }
    // The segments of one entry, by pair: their weights at the pair's two entries.
    let mut singles: BTreeMap<usize, [Gl2; 2]> = BTreeMap::new();
    for (&(off, log), list) in &by_seg {
        if log == 0 {
            let w = list.iter().fold(Gl2::ZERO, |acc, (p, _)| acc.add(*p));
            let e = singles.entry(off / 2).or_insert([Gl2::ZERO; 2]);
            e[off & 1] = e[off & 1].add(w);
        }
    }
    let local = |list: &[(Gl2, &Vec<Gl2>)], log: u32| -> Vec<Gl2> {
        let mut w = vec![Gl2::ZERO; 1usize << log];
        for (p, point) in list {
            let et = eq_table(point);
            w.par_iter_mut().zip(et.par_iter()).with_min_len(PAR).for_each(|(d, e)| *d = d.add(p.mul(*e)));
        }
        w
    };
    // Pass 1: the first round's sums.
    let mut s: Sums = [Gl2::ZERO; 3];
    for (&(off, log), list) in &by_seg {
        if log == 0 {
            continue;
        }
        let w = local(list, log);
        let seg = &v[off..off + (1usize << log)];
        let part = (0..w.len() / 2)
            .into_par_iter()
            .with_min_len(PAR)
            .map(|m| pair_sums(Gl2::from_base(seg[2 * m]), Gl2::from_base(seg[2 * m + 1]), w[2 * m], w[2 * m + 1]))
            .reduce_with(add3)
            .unwrap_or([Gl2::ZERO; 3]);
        s = add3(s, part);
    }
    for (&m, w) in &singles {
        s = add3(s, pair_sums(Gl2::from_base(v[2 * m]), Gl2::from_base(v[2 * m + 1]), w[0], w[1]));
    }
    ensure(s[0].add(s[1]) == claim, "a round of the batching", strict);
    let r = round(cx, &s);
    claim = interpolate(&s, r);
    let mut rho = vec![r];
    // Pass 2: the weights folded once. A claim's table folded on its lowest variable is eq(p0, r) times the
    // table of the rest of its point.
    let mut wl = vec![Gl2::ZERO; 1usize << (n - 1)];
    for (&(off, log), list) in &by_seg {
        if log == 0 {
            continue;
        }
        let dst = &mut wl[off / 2..off / 2 + (1usize << (log - 1))];
        for (p, point) in list {
            let scale = p.mul(eq(&point[..1], &[r]));
            let et = eq_table(&point[1..]);
            dst.par_iter_mut().zip(et.par_iter()).with_min_len(PAR).for_each(|(d, e)| *d = d.add(scale.mul(*e)));
        }
    }
    for (&m, w) in &singles {
        wl[m] = wl[m].add(w[0].add(r.mul(w[1].sub(w[0]))));
    }
    let mut vv = fold_base(v, r);
    for _ in 1..n {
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

/// One opening of the BaseFold kind of the vector `v` committed in `com`, at `point`, value `value`: what
/// tensor-prove's `open` writes, from no codeword held.
#[allow(clippy::too_many_arguments)]
pub fn open<P: Perm16 + Default>(cx: &mut Ctx<P>, com: &Com, v: &[Gl], point: &[Gl2], value: Gl2, queries: usize, name: &str, strict: bool) {
    let (h, cols) = (com.h, com.cols);
    let nsz = 1usize << h;
    let (low, high) = point.split_at(h as usize);
    let coeff: Vec<Gl2> = (0..cols).map(|c| eq_bits(c, high)).collect();
    let mut g: Vec<Gl2> = (0..nsz)
        .into_par_iter()
        .with_min_len(PAR)
        .map(|x| (0..cols).fold(Gl2::ZERO, |acc, c| acc.add(coeff[c].mul_base(v[(c << h) + x]))))
        .collect();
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
    let indices = cx.t.indices(queries, h);
    // The rows the queries open, each column encoded again.
    let mut rows: Vec<Vec<[Gl; 2]>> = vec![Vec::with_capacity(cols); indices.len()];
    for c in 0..cols {
        let cw = encode(&v[c << h..(c + 1) << h]);
        for (q, &j) in indices.iter().enumerate() {
            rows[q].push([cw[j as usize], cw[j as usize + nsz]]);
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

    #[test]
    fn the_batching_writes_what_the_first_slices_writes() {
        let (lay, v, claims) = instance();
        let (mut a, mut b) = (ctx(), ctx());
        let ra = batch(&mut a, &v, lay.n, &claims, true);
        let rb = tensor_prove::prover::batch(&mut b, &v, lay.n, &claims);
        assert_eq!(ra, rb);
        assert_eq!(a.w.words, b.w.words);
    }

    #[test]
    fn the_opening_writes_what_the_first_slices_writes() {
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
        let com = commit::<TestPerm>(&v, &lay2);
        let full = tensor_prove::prover::commit::<TestPerm>(&v, n, h, cols);
        assert_eq!(com.root(), full.tree.root());
        let (mut a, mut b) = (ctx(), ctx());
        open(&mut a, &com, &v, &point, value, 20, "x", true);
        tensor_prove::prover::open(&mut b, &full, &v, &point, value, 20, "x", None);
        assert_eq!(a.w.words, b.w.words);
        assert_eq!(a.w.marks, b.w.marks);
        let _ = claims;
    }
}
