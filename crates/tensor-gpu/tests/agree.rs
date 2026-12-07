//! The host's build of the card's code (include/zk/, through ffi/host.cpp) against the CPU prover of
//! crates/tensor, value for value: the field, SHA-256, the stand-in permutation, the leaves and the trees,
//! the encoding, the folds and tables, and the rounds of the lookup argument, the zero-check, the
//! batching and an opening, each over its whole pass. The bench's `check` (cuda/bench.cu) then compares the
//! card's kernels with the same host code, so a kernel that passes computes what the prover computes.

use tensor_gpu::*;
use tensor_prove::{merkle, ntt, poly, prover};
use tensor_verify::field::{self, Gl, Gl2, G};
use tensor_verify::layout::F_LOG;
use tensor_verify::relations::TERMS;
use tensor_verify::sponge::{self, stand_in::{test_permute, TestPerm}};
use tensor_verify::verifier;

fn flat(v: &[Gl2]) -> Vec<u64> {
    v.iter().flat_map(|x| x.0).collect()
}
fn unflat(v: &[u64]) -> Vec<Gl2> {
    v.chunks(2).map(|c| Gl2([c[0], c[1]])).collect()
}
fn gl2s(d: &mut Draw, n: usize) -> Vec<Gl2> {
    (0..n).map(|_| Gl2(d.gl2())).collect()
}
fn gls(d: &mut Draw, n: usize) -> Vec<Gl> {
    (0..n).map(|_| Gl(d.gl())).collect()
}
fn words(v: &[Gl]) -> Vec<u64> {
    v.iter().map(|x| x.0).collect()
}

/// Values at the edges of the field's arithmetic, then random ones.
fn samples(d: &mut Draw, n: usize) -> Vec<u64> {
    let mut v = vec![0, 1, 2, 3, 7, G - 1, G - 2, G >> 1, (G >> 1) + 1, 1 << 32, (1 << 32) - 1, (1 << 32) + 1,
                     1 << 63, (1 << 63) - 1, 0xFFFF_FFFF_0000_0000, 0xFFFF_FFFE_FFFF_FFFF];
    while v.len() < n {
        v.push(d.gl());
    }
    v
}

#[test]
fn the_field_is_the_provers() {
    let mut d = Draw(1);
    let s = samples(&mut d, 400);
    let (mut a, mut b) = (Vec::new(), Vec::new());
    for &x in &s {
        for &y in s.iter().step_by(7).chain(s.iter().take(16)) {
            a.push(x);
            b.push(y);
        }
    }
    let n = a.len();
    let (mut add, mut sub, mut mul, mut half) = (vec![0; n], vec![0; n], vec![0; n], vec![0; n]);
    unsafe { zkg_gl_ops(a.as_ptr(), b.as_ptr(), n, add.as_mut_ptr(), sub.as_mut_ptr(), mul.as_mut_ptr(), half.as_mut_ptr()) };
    for i in 0..n {
        assert_eq!(add[i], field::gl_add(a[i], b[i]), "add {} {}", a[i], b[i]);
        assert_eq!(sub[i], field::gl_sub(a[i], b[i]), "sub {} {}", a[i], b[i]);
        assert_eq!(mul[i], field::gl_mul(a[i], b[i]), "mul {} {}", a[i], b[i]);
        assert_eq!(half[i], Gl(a[i]).half().0, "half {}", a[i]);
    }
    // The extension: pairs of edge and random values.
    let x: Vec<Gl2> = (0..n).map(|i| Gl2([a[i], b[(i * 31) % n]])).collect();
    let y: Vec<Gl2> = (0..n).map(|i| Gl2([b[i], a[(i * 17) % n]])).collect();
    let (xf, yf) = (flat(&x), flat(&y));
    let (mut m2, mut mb, mut h2) = (vec![0; 2 * n], vec![0; 2 * n], vec![0; 2 * n]);
    unsafe { zkg_gl2_ops(xf.as_ptr(), yf.as_ptr(), b.as_ptr(), n, m2.as_mut_ptr(), mb.as_mut_ptr(), h2.as_mut_ptr()) };
    for i in 0..n {
        assert_eq!(Gl2([m2[2 * i], m2[2 * i + 1]]), x[i].mul(y[i]));
        assert_eq!(Gl2([mb[2 * i], mb[2 * i + 1]]), x[i].mul_base(Gl(b[i])));
        assert_eq!(Gl2([h2[2 * i], h2[2 * i + 1]]), x[i].half());
    }
    for log_n in 0..=32 {
        assert_eq!(unsafe { zkg_root_of_unity(log_n) }, field::root_of_unity(log_n).0);
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

#[test]
fn sha256_is_that_of_fips_180_4_and_the_provers() {
    // FIPS 180-4's examples (the NIST examples of SHA-256: one block, two blocks) and the empty message.
    for (msg, digest) in [
        (&b"abc"[..], "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        (&b""[..], "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        (&b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"[..],
         "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"),
    ] {
        let mut out = [0u8; 32];
        unsafe { zkg_sha256(msg.as_ptr(), msg.len(), out.as_mut_ptr()) };
        assert_eq!(hex(&out), digest);
    }
    // Rows of every length up to 40 elements (each remainder modulo 8, one block or two at the end), and
    // the 210 of GPT-2 124M's full request.
    let mut d = Draw(2);
    for n in (0..=40).chain([210, 327]) {
        let row = gls(&mut d, n);
        let mut out = [0u8; 32];
        unsafe { zkg_row_sha(words(&row).as_ptr(), n, out.as_mut_ptr()) };
        assert_eq!(out, sponge::row_sha(&row), "a row of {n}");
    }
}

#[test]
fn the_stand_in_and_the_leaves_are_the_provers() {
    let mut d = Draw(3);
    for _ in 0..200 {
        let mut s: [u32; 16] = core::array::from_fn(|_| (d.next64() % sponge::Q as u64) as u32);
        let mut t = s;
        unsafe { zkg_standin(s.as_mut_ptr()) };
        test_permute(&mut t);
        assert_eq!(s, t);
    }
    let mut p = TestPerm::default();
    for n in (1..=20).chain([210]) {
        let row = gls(&mut d, n);
        let mut out = [0u32; 8];
        unsafe { zkg_leaf_of_row(words(&row).as_ptr(), n, out.as_mut_ptr()) };
        assert_eq!(out, sponge::leaf_of_row(&mut p, &row));
    }
    for _ in 0..50 {
        let (a, b) = (Gl2(d.gl2()), Gl2(d.gl2()));
        let mut out = [0u32; 8];
        unsafe { zkg_leaf_of_pair(a.0.as_ptr(), b.0.as_ptr(), out.as_mut_ptr()) };
        assert_eq!(out, sponge::leaf_of_pair(&mut p, a, b));
        let l: [u32; 8] = core::array::from_fn(|_| (d.next64() % sponge::Q as u64) as u32);
        let r: [u32; 8] = core::array::from_fn(|_| (d.next64() % sponge::Q as u64) as u32);
        unsafe { zkg_compress(l.as_ptr(), r.as_ptr(), out.as_mut_ptr()) };
        assert_eq!(out, sponge::compress(&mut p, &l, &r));
    }
}

#[test]
fn the_trees_are_the_provers() {
    let mut d = Draw(4);
    for (cols, size) in [(1usize, 1usize), (1, 2), (2, 4), (7, 8), (8, 16), (9, 32), (13, 64), (210, 16)] {
        let cw: Vec<Vec<Gl>> = (0..cols).map(|_| gls(&mut d, size)).collect();
        let flat_cw: Vec<u64> = cw.iter().flat_map(|c| words(c)).collect();
        let mut root = [0u32; 8];
        unsafe { zkg_row_tree_root(flat_cw.as_ptr(), cols as u32, size, root.as_mut_ptr()) };
        assert_eq!(root, merkle::row_tree::<TestPerm>(&cw).root(), "{cols} columns of {size}");
    }
    for len in [2usize, 4, 64, 256] {
        let v = gl2s(&mut d, len);
        let mut root = [0u32; 8];
        unsafe { zkg_pair_tree_root(flat(&v).as_ptr(), len, root.as_mut_ptr()) };
        assert_eq!(root, merkle::pair_tree::<TestPerm>(&v).root(), "pairs of {len}");
    }
}

#[test]
fn the_encoding_is_the_provers() {
    let mut d = Draw(5);
    for h in [1u32, 2, 3, 6, 11, 12, 15] {
        let col = gls(&mut d, 1 << h);
        let mut out = vec![0u64; 2 << h];
        unsafe { zkg_encode(words(&col).as_ptr(), h, out.as_mut_ptr()) };
        assert_eq!(out, words(&ntt::encode(&col)), "h = {h}");
    }
}

#[test]
fn the_folds_and_the_tables_are_the_provers() {
    let mut d = Draw(6);
    for len in [2usize, 8, 1024] {
        let v = gl2s(&mut d, len);
        let vb = gls(&mut d, len);
        let r = Gl2(d.gl2());
        let mut out = vec![0u64; len];
        unsafe { zkg_fold(flat(&v).as_ptr(), len, r.0.as_ptr(), out.as_mut_ptr()) };
        assert_eq!(unflat(&out), poly::fold(&v, r));
        unsafe { zkg_fold_base(words(&vb).as_ptr(), len, r.0.as_ptr(), out.as_mut_ptr()) };
        assert_eq!(unflat(&out), poly::fold_base(&vb, r));
    }
    for k in 0..8u32 {
        let z = gl2s(&mut d, k as usize);
        let mut out = vec![0u64; 2 << k];
        unsafe { zkg_eq_table(flat(&z).as_ptr(), k, out.as_mut_ptr()) };
        assert_eq!(unflat(&out), poly::eq_table(&z));
    }
    for _ in 0..100 {
        let (a, b, r, y) = (Gl2(d.gl2()), Gl2(d.gl2()), Gl2(d.gl2()), Gl(d.gl()));
        let mut out = [0u64; 2];
        unsafe { zkg_fold_pair(a.0.as_ptr(), b.0.as_ptr(), r.0.as_ptr(), y.0, out.as_mut_ptr()) };
        assert_eq!(Gl2(out), verifier::fold(a, b, r, y));
    }
    // A row's combination in an opening (prover.rs, open).
    let (cols, size) = (13usize, 64usize);
    let cw: Vec<Vec<Gl>> = (0..cols).map(|_| gls(&mut d, size)).collect();
    let coeff = gl2s(&mut d, cols);
    let flat_cw: Vec<u64> = cw.iter().flat_map(|c| words(c)).collect();
    let mut out = vec![0u64; 2 * size];
    unsafe { zkg_combine(flat_cw.as_ptr(), size, cols as u32, flat(&coeff).as_ptr(), out.as_mut_ptr()) };
    let want: Vec<Gl2> =
        (0..size).map(|j| (0..cols).fold(Gl2::ZERO, |acc, c| acc.add(coeff[c].mul_base(cw[c][j])))).collect();
    assert_eq!(unflat(&out), want);
}

#[test]
fn the_lookup_arguments_rounds_are_the_provers() {
    let mut d = Draw(7);
    let (p, q) = (gl2s(&mut d, 64), gl2s(&mut d, 64));
    let (mut po, mut qo) = (vec![0u64; 64], vec![0u64; 64]);
    unsafe { zkg_up(flat(&p).as_ptr(), flat(&q).as_ptr(), 64, po.as_mut_ptr(), qo.as_mut_ptr()) };
    let (pw, qw) = prover::up(&p, &q);
    assert_eq!((unflat(&po), unflat(&qo)), (pw, qw));
    for instances in [1usize, 3] {
        let eqt = gl2s(&mut d, 32);
        let arr: Vec<[Vec<Gl2>; 4]> = (0..instances).map(|_| core::array::from_fn(|_| gl2s(&mut d, 32))).collect();
        let lp = gl2s(&mut d, 2 * instances);
        let flats: Vec<Vec<u64>> = arr.iter().flat_map(|a| a.iter().map(|v| flat(v))).collect();
        let ptrs: Vec<*const u64> = flats.iter().map(|v| v.as_ptr()).collect();
        let mut out = [0u64; 8];
        unsafe {
            zkg_gkr_round(flat(&eqt).as_ptr(), 32, ptrs.as_ptr(), flat(&lp).as_ptr(), instances as u32, out.as_mut_ptr())
        };
        assert_eq!(unflat(&out), prover::gkr_round(&eqt, &arr, &lp).to_vec(), "{instances} instances");
    }
    // The whole argument of one instance, as prover.rs's gkr draws its challenges: lambda, each round's,
    // beta, layer after layer.
    let k = 7u32;
    let (pl, ql) = (gl2s(&mut d, 1 << k), gl2s(&mut d, 1 << k));
    let mut sums = vec![0u64; 8 * (k * (k - 1) / 2) as usize];
    unsafe { zkg_gkr(flat(&pl).as_ptr(), flat(&ql).as_ptr(), k, 77, sums.as_mut_ptr()) };
    let mut layers = vec![(pl, ql)];
    while layers.last().unwrap().0.len() > 1 {
        let (p, q) = layers.last().unwrap();
        let next = prover::up(p, q);
        layers.push(next);
    }
    layers.reverse(); // layers[d]: the layer at depth d
    let mut draw = Draw(77);
    let mut want = Vec::new();
    let mut r: Vec<Gl2> = Vec::new();
    for layer in 0..k as usize {
        let lambda = Gl2(draw.gl2());
        let lp = [Gl2::ONE, lambda];
        let half = 1usize << layer;
        let (p, q) = &layers[layer + 1];
        let mut arr = vec![[p[..half].to_vec(), p[half..].to_vec(), q[..half].to_vec(), q[half..].to_vec()]];
        let mut eqt = poly::eq_table(&r);
        let mut rho = Vec::new();
        for _ in 0..layer {
            want.extend(prover::gkr_round(&eqt, &arr, &lp));
            let ch = Gl2(draw.gl2());
            rho.push(ch);
            eqt = poly::fold(&eqt, ch);
            for v in arr[0].iter_mut() {
                *v = poly::fold(v, ch);
            }
        }
        r = rho;
        r.push(Gl2(draw.gl2()));
    }
    assert_eq!(unflat(&sums), want);
}

#[test]
fn the_zero_check_is_the_provers() {
    // Eight positions: 2^15 points of domain U; every round, before and after round F_LOG.
    let mut d = Draw(8);
    let n = 3 + F_LOG as usize;
    let len = 1usize << n;
    let mut uu: Vec<Vec<Gl2>> = (0..13).map(|_| gl2s(&mut d, len)).collect();
    let (mut y, mut eqz) = (gl2s(&mut d, len), gl2s(&mut d, len));
    let (mut m, mut b) = (gl2s(&mut d, 1 << F_LOG), gl2s(&mut d, 1 << F_LOG));
    let mut pp: Vec<Vec<Gl2>> = (0..12).map(|_| gl2s(&mut d, 1 << 3)).collect();
    let (gamma, delta) = (Gl2(d.gl2()), Gl2(d.gl2()));
    let coeff: [Gl2; TERMS] = core::array::from_fn(|_| Gl2(d.gl2()));
    let r = gl2s(&mut d, n);

    let uf: Vec<Vec<u64>> = uu.iter().map(|c| flat(c)).collect();
    let pf: Vec<Vec<u64>> = pp.iter().map(|c| flat(c)).collect();
    let up: Vec<*const u64> = uf.iter().map(|v| v.as_ptr()).collect();
    let ppt: Vec<*const u64> = pf.iter().map(|v| v.as_ptr()).collect();
    let mut sums = vec![0u64; 12 * n];
    unsafe {
        zkg_zero_check(n as u32, up.as_ptr(), flat(&y).as_ptr(), flat(&eqz).as_ptr(), flat(&m).as_ptr(),
                       flat(&b).as_ptr(), ppt.as_ptr(), gamma.0.as_ptr(), delta.0.as_ptr(), flat(&coeff).as_ptr(),
                       flat(&r).as_ptr(), sums.as_mut_ptr())
    };
    // prover.rs, zero_check: the rounds and the folds.
    let mut want = Vec::new();
    for (j, &rj) in r.iter().enumerate() {
        want.extend(prover::zero_round(j, &uu, &y, &eqz, &m, &b, &pp, gamma, delta, &coeff));
        uu = uu.iter().map(|c| poly::fold(c, rj)).collect();
        y = poly::fold(&y, rj);
        eqz = poly::fold(&eqz, rj);
        if j < F_LOG as usize {
            m = poly::fold(&m, rj);
            b = poly::fold(&b, rj);
        } else {
            pp = pp.iter().map(|c| poly::fold(c, rj)).collect();
        }
    }
    assert_eq!(unflat(&sums), want);
}

fn product_round(a: &[Gl2], b: &[Gl2]) -> [Gl2; 3] {
    // prover.rs, batch and open: the round of degree 2.
    (0..a.len() / 2)
        .map(|mm| {
            let x = poly::line::<3>(a[2 * mm], a[2 * mm + 1]);
            let y = poly::line::<3>(b[2 * mm], b[2 * mm + 1]);
            core::array::from_fn(|i| x[i].mul(y[i]))
        })
        .fold([Gl2::ZERO; 3], |s, t: [Gl2; 3]| core::array::from_fn(|i| s[i].add(t[i])))
}

#[test]
fn the_batching_and_an_opening_are_the_provers() {
    let mut d = Draw(9);
    // The batching (prover.rs, batch): the first round on the base field's vector.
    let n = 9u32;
    let v = gls(&mut d, 1 << n);
    let mut w = gl2s(&mut d, 1 << n);
    let mut sums = vec![0u64; 6 * n as usize];
    unsafe { zkg_batching(words(&v).as_ptr(), flat(&w).as_ptr(), n, 91, sums.as_mut_ptr()) };
    let mut draw = Draw(91);
    let v2: Vec<Gl2> = v.iter().map(|x| Gl2::from_base(*x)).collect();
    let mut want = product_round(&v2, &w).to_vec();
    let ch = Gl2(draw.gl2());
    let mut vv = poly::fold_base(&v, ch);
    w = poly::fold(&w, ch);
    for _ in 1..n {
        want.extend(product_round(&vv, &w));
        let ch = Gl2(draw.gl2());
        vv = poly::fold(&vv, ch);
        w = poly::fold(&w, ch);
    }
    assert_eq!(unflat(&sums), want);

    // An opening's rounds and folds (prover.rs, open), without its queries.
    let h = 7u32;
    let (mut g, mut eqt, mut layer) = (gl2s(&mut d, 1 << h), gl2s(&mut d, 1 << h), gl2s(&mut d, 2 << h));
    let mut sums = vec![0u64; 6 * h as usize];
    let mut roots = vec![0u32; 8 * (h - 1) as usize];
    unsafe {
        zkg_opening(flat(&g).as_ptr(), flat(&eqt).as_ptr(), flat(&layer).as_ptr(), h, 92, sums.as_mut_ptr(),
                    roots.as_mut_ptr())
    };
    let mut draw = Draw(92);
    let (mut want, mut want_roots) = (Vec::new(), Vec::new());
    let mut wk = field::root_of_unity(h + 1).inverse();
    for k in 0..h {
        want.extend(product_round(&g, &eqt));
        let r = Gl2(draw.gl2());
        g = poly::fold(&g, r);
        eqt = poly::fold(&eqt, r);
        let half = layer.len() / 2;
        let mut y = Gl::ONE;
        let next: Vec<Gl2> = (0..half)
            .map(|j| {
                let f = verifier::fold(layer[j], layer[j + half], r, y);
                y = y.mul(wk);
                f
            })
            .collect();
        wk = wk.mul(wk);
        if k + 1 < h {
            want_roots.extend(merkle::pair_tree::<TestPerm>(&next).root());
        }
        layer = next;
    }
    assert_eq!(unflat(&sums), want);
    assert_eq!(roots, want_roots);
}
