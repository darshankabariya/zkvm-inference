//! A product's sumcheck (tensor-full's `Product`): `Y(out) = sum_{s, b} eq(out_b, b) A(...) B(...)`.
//!
//! Each operand is first bound to the output's point on its output variables, which leaves a vector over the
//! summed variables `s` (low) and the shared ones `b` (high); then Thaler's rounds bind `s` and `b`, lowest
//! first, of degree 2, or 3 with shared variables (the factor `eq(out_b, b)`).
use rayon::prelude::*;
use tensor_full::circuit::{Group, Operand, Product, Ref};
use tensor_prove::poly::{eq_table, fold, line, mle, PAR};
use tensor_prove::prover::Ctx;
use tensor_verify::field::{Gl, Gl2};
use tensor_verify::sponge::Perm16;
use tensor_verify::sumcheck::interpolate;

/// The operand `o` bound to `out` on its output variables: a vector over `k` summed then `nb` shared
/// variables. `data` gives a part's values.
pub fn bind<'a>(o: &Operand, k: u32, nb: u32, out: &[Gl2], data: &(dyn Fn(Ref) -> &'a [Gl] + Sync)) -> Vec<Gl2> {
    // The output variables in the order of the operand's groups, and where each group's bits are.
    let mut out_point = Vec::new();
    let mut places: Vec<(Group, u32)> = Vec::new();
    let mut at = 0u32;
    for g in &o.groups {
        let len = match *g {
            Group::Sum => k,
            Group::Batch => nb,
            Group::Out(v) => {
                out_point.extend_from_slice(v.of(out));
                v.len()
            }
        };
        places.push((*g, at));
        at += len;
    }
    let total = at;
    let eqo = eq_table(&out_point);
    let n_out = out_point.len() as u32;
    let parts: Vec<(&[Gl], Gl)> = o.parts.iter().map(|&(r, c)| (data(r), Gl::from_i64(c))).collect();
    for (d, _) in &parts {
        assert_eq!(d.len(), 1usize << total, "an operand's part has its groups' size");
    }
    let offset = Gl2::from_base(Gl::from_i64(o.offset));
    let size = 1usize << (k + nb);
    // The index of the segment for the canonical index `ci` and the output bits `ob`.
    let compose = |ci: usize, ob: usize| -> usize {
        let mut x = 0usize;
        let mut out_at = 0u32;
        for &(g, at) in &places {
            match g {
                Group::Sum => x |= (ci & ((1 << k) - 1)) << at,
                Group::Batch => x |= (ci >> k) << at,
                Group::Out(v) => {
                    x |= ((ob >> out_at) & ((1 << v.len()) - 1)) << at;
                    out_at += v.len();
                }
            }
        }
        x
    };
    let f = |ci: usize| -> Gl2 {
        let mut acc = Gl2::ZERO;
        for ob in 0..1usize << n_out {
            let x = compose(ci, ob);
            let mut v = Gl::ZERO;
            for (d, c) in &parts {
                v = v.add(c.mul(d[x]));
            }
            acc = acc.add(eqo[ob].mul_base(v));
        }
        acc.add(offset)
    };
    if size >= PAR {
        (0..size).into_par_iter().map(f).collect()
    } else {
        (0..size).map(f).collect()
    }
}

/// The sumcheck of product `prod` whose output is claimed `y` at `out`. Writes its rounds and its parts'
/// values; returns the point (summed variables, then shared ones) and the parts' values of `a` and of `b`.
pub fn prove_product<'a, P: Perm16>(
    cx: &mut Ctx<P>,
    prod: &Product,
    out: &[Gl2],
    mut claim: Gl2,
    data: &(dyn Fn(Ref) -> &'a [Gl] + Sync),
    strict: bool,
) -> (Vec<Gl2>, Vec<Gl2>, Vec<Gl2>) {
    let (k, nb) = (prod.k, prod.nb());
    let mut a = bind(&prod.a, k, nb, out, data);
    let mut b = bind(&prod.b, k, nb, out, data);
    let mut e: Vec<Gl2> = match prod.batch {
        Some(v) if nb > 0 => {
            let t = eq_table(v.of(out));
            (0..1usize << (k + nb)).map(|ci| t[ci >> k]).collect()
        }
        _ => vec![Gl2::ONE; 1 << (k + nb)],
    };
    let deg = prod.degree() as usize;
    let mut point = Vec::with_capacity((k + nb) as usize);
    for _ in 0..k + nb {
        let pairs = a.len() / 2;
        let f = |m: usize| -> [Gl2; 4] {
            let la = line::<4>(a[2 * m], a[2 * m + 1]);
            let lb = line::<4>(b[2 * m], b[2 * m + 1]);
            let le = line::<4>(e[2 * m], e[2 * m + 1]);
            core::array::from_fn(|x| le[x].mul(la[x]).mul(lb[x]))
        };
        let add4 = |p: [Gl2; 4], q: [Gl2; 4]| -> [Gl2; 4] { core::array::from_fn(|x| p[x].add(q[x])) };
        let s4 = if pairs >= PAR {
            (0..pairs).into_par_iter().map(f).reduce_with(add4).unwrap_or([Gl2::ZERO; 4])
        } else {
            (0..pairs).map(f).fold([Gl2::ZERO; 4], add4)
        };
        let s = &s4[..=deg];
        if strict {
            assert!(s[0].add(s[1]) == claim, "prover: a round of a product");
        }
        for v in s {
            cx.w.gl2(*v);
        }
        cx.t.gl2s(s);
        let r = cx.t.challenge();
        claim = interpolate(s, r);
        point.push(r);
        a = fold(&a, r);
        b = fold(&b, r);
        e = fold(&e, r);
    }
    if strict {
        assert!(claim == e[0].mul(a[0]).mul(b[0]), "prover: the last round of a product");
    }
    let (s, bt) = point.split_at(k as usize);
    let values = |o: &Operand| -> Vec<Gl2> {
        let p = o.point(s, bt, out);
        o.parts.iter().map(|&(r, _)| mle(data(r), &p)).collect()
    };
    let (av, bv) = (values(&prod.a), values(&prod.b));
    cx.w.mark("product.values");
    for v in av.iter().chain(&bv) {
        cx.w.gl2(*v);
    }
    cx.t.gl2s(&av);
    cx.t.gl2s(&bv);
    (point, av, bv)
}
