//! The lookup argument's tree proved layer by layer from its root (GKR, as the first slice's prover does it,
//! one instance), and each segment's leaves at the tree's point.
//!
//! A segment of 2^m leaves at offset `o` lies in one half of the tree (it is aligned and at most half of it),
//! and the last layer's rounds bind the leaves' low variables first: after `m` rounds, entry `(o mod half) >>
//! m` of that half's folded vectors is the segment's leaves at the point's low `m` variables.
use tensor_prove::poly::{eq_table, fold};
use tensor_prove::prover::{gkr_round, up, Ctx};
use tensor_verify::field::Gl2;
use tensor_verify::sponge::Perm16;
use tensor_verify::sumcheck::interpolate;
use tensor_verify::tables::eq;

/// Proves the tree of the leaves `(p, q)`, 2^n of each. Returns the point and, for each segment `(log,
/// offset)` of `want`, its numerator and denominator at the point's low `log` variables.
pub fn gkr<P: Perm16>(cx: &mut Ctx<P>, p: Vec<Gl2>, q: Vec<Gl2>, want: &[(u32, usize)], strict: bool) -> (Vec<Gl2>, Vec<(Gl2, Gl2)>) {
    let n = p.len().trailing_zeros();
    assert!(p.len() == 1 << n && q.len() == p.len() && n >= 1, "a tree of 2^n leaves");
    let half_n = 1usize << (n - 1);
    for &(log, off) in want {
        assert!(log < n && off >> log << log == off && off + (1 << log) <= p.len(), "a segment in one half of the tree");
    }
    let mut layers: Vec<(Vec<Gl2>, Vec<Gl2>)> = vec![(Vec::new(), Vec::new()); n as usize + 1];
    layers[n as usize] = (p, q);
    for d in (0..n as usize).rev() {
        layers[d] = up(&layers[d + 1].0, &layers[d + 1].1);
    }
    let (mut pc, mut qc) = (layers[0].0[0], layers[0].1[0]);
    cx.w.mark("gkr.root");
    cx.w.gl2(pc);
    cx.w.gl2(qc);
    cx.t.gl2(pc);
    cx.t.gl2(qc);
    let mut out = vec![(Gl2::ZERO, Gl2::ZERO); want.len()];
    let take = |arr: &[Vec<Gl2>; 4], m: usize, out: &mut Vec<(Gl2, Gl2)>| {
        for (w, &(log, off)) in want.iter().enumerate() {
            if log as usize == m {
                let (hp, hq) = if off < half_n { (&arr[0], &arr[2]) } else { (&arr[1], &arr[3]) };
                let at = (off & (half_n - 1)) >> m;
                out[w] = (hp[at], hq[at]);
            }
        }
    };
    let mut r: Vec<Gl2> = Vec::new();
    for k in 0..n {
        let lambda = cx.t.challenge();
        let lp = [Gl2::ONE, lambda];
        let mut claim = pc.add(lambda.mul(qc));
        let half = 1usize << k;
        let (lp_, lq_) = core::mem::take(&mut layers[k as usize + 1]);
        let mut arr = vec![[lp_[..half].to_vec(), lp_[half..].to_vec(), lq_[..half].to_vec(), lq_[half..].to_vec()]];
        drop((lp_, lq_));
        let last = k + 1 == n;
        if last {
            take(&arr[0], 0, &mut out);
        }
        let mut eqt = eq_table(&r);
        let mut rho = Vec::with_capacity(k as usize);
        cx.w.mark(format!("gkr.layer{k}"));
        for _ in 0..k {
            let s = gkr_round(&eqt, &arr, &lp);
            if strict {
                assert!(s[0].add(s[1]) == claim, "prover: a round of the lookup argument");
            }
            for v in &s {
                cx.w.gl2(*v);
            }
            cx.t.gl2s(&s);
            let ch = cx.t.challenge();
            claim = interpolate(&s, ch);
            rho.push(ch);
            eqt = fold(&eqt, ch);
            for v in arr[0].iter_mut() {
                *v = fold(v, ch);
            }
            if last {
                take(&arr[0], rho.len(), &mut out);
            }
        }
        let [p0, p1, q0, q1] = [arr[0][0][0], arr[0][1][0], arr[0][2][0], arr[0][3][0]];
        cx.w.mark(format!("gkr.layer{k}.values"));
        for x in [p0, p1, q0, q1] {
            cx.w.gl2(x);
        }
        cx.t.gl2s(&[p0, p1, q0, q1]);
        if strict {
            let mut expected = p0.mul(q1).add(p1.mul(q0)).add(lambda.mul(q0.mul(q1)));
            if k > 0 {
                expected = expected.mul(eq(&r, &rho));
            }
            assert!(claim == expected, "prover: a layer of the lookup argument");
        }
        let beta = cx.t.challenge();
        pc = p0.add(beta.mul(p1.sub(p0)));
        qc = q0.add(beta.mul(q1.sub(q0)));
        r = rho;
        r.push(beta);
    }
    (r, out)
}
