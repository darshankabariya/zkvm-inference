//! A product's sumcheck (tensor-model's `Product`): `Y(out) = sum_{s, b} eq(out at batch, b) A(...) B(...)`.
//!
//! Each operand is first bound to the output's point on its output slots, which leaves a vector over the
//! summed variables `s` (low) and the shared ones `b` (high); then Thaler's rounds bind `s` and `b`, lowest
//! first, of degree 2, or 3 with shared variables (the factor `eq(out at batch, b)`). An operand's columns are
//! read at their places, zero outside their boxes; a public operand is computed. At the end the proof gives
//! the value of each live box of each part of each operand at its point.
use rayon::prelude::*;
use tensor_model::circuit::{Circuit, Col, Opd, Product, Publics, Ref, Slot};
use tensor_prove::poly::{eq_table, fold, line, mle, PAR};
use tensor_prove::prover::Ctx;
use tensor_model::draw::challenge;
use tensor_verify::field::{Gl, Gl2};
use tensor_verify::sponge::Perm16;
use tensor_verify::sumcheck::interpolate;

use crate::store::Reader;

/// Where an operand's slots put the bits of `(s, b)` and of the output's slots: a place is `fixed |
/// sb[(s, b)] | ob[out bits]`.
struct Places {
    fixed: usize,
    sb: Vec<usize>,
    ob: Vec<usize>,
    /// The output's variables the operand's output slots take, in the order of `ob`'s bits.
    out_vars: Vec<u32>,
}

/// The bits of an operand's places (milestone M38: an engine that binds the operand itself reads them): the fixed
/// bits; each bit of `(s, b)` (`s` low, `k` of them) and the place's bit it goes to; each bit of the output's slots,
/// in order, and the place's bit it goes to; and the output's variables those slots take.
pub struct Bits {
    pub fixed: u64,
    pub xs: Vec<(u32, u32)>,
    pub os: Vec<(u32, u32)>,
    pub out_vars: Vec<u32>,
}

pub fn slot_bits(slots: &[Slot], k: u32) -> Bits {
    let mut out = Bits { fixed: 0, xs: Vec::new(), os: Vec::new(), out_vars: Vec::new() };
    for (p, sl) in slots.iter().enumerate() {
        let p = p as u32;
        match *sl {
            Slot::S(i) => out.xs.push((i, p)),
            Slot::B(i) => out.xs.push((k + i, p)),
            Slot::O(v) => {
                out.os.push((out.os.len() as u32, p));
                out.out_vars.push(v);
            }
            Slot::Bit(b) => out.fixed |= (b as u64) << p,
        }
    }
    out
}

fn places(slots: &[Slot], k: u32, nb: u32) -> Places {
    let bits = slot_bits(slots, k);
    let sb: Vec<usize> = (0..1usize << (k + nb)).map(|x| bits.xs.iter().fold(0, |acc, &(i, p)| acc | ((x >> i) & 1) << p)).collect();
    let ob: Vec<usize> = (0..1usize << bits.os.len()).map(|x| bits.os.iter().fold(0, |acc, &(q, p)| acc | ((x >> q) & 1) << p)).collect();
    Places { fixed: bits.fixed as usize, sb, ob, out_vars: bits.out_vars }
}

/// The operand `o` bound to `out` on its output slots: a vector over `k` summed then `nb` shared variables.
pub fn bind(circ: &Circuit<tensor_model::kinds::Kind>, o: &Opd, k: u32, nb: u32, out: &[Gl2], cr: &Reader, wr: &Reader, pubs: &Publics) -> Vec<Gl2> {
    let pl = places(o.slots(), k, nb);
    let point: Vec<Gl2> = pl.out_vars.iter().map(|&v| out[v as usize]).collect();
    let eqo = eq_table(&point);
    let size = 1usize << (k + nb);
    match o {
        Opd::Cols { parts, offset, .. } => {
            let offset = Gl2::from_base(Gl::from_i64(*offset));
            let reads: Vec<(&Reader, usize, Gl)> = parts
                .iter()
                .map(|&(r, c)| match r {
                    Ref::C(i) => (cr, i, Gl::from_i64(c)),
                    Ref::W(i) => (wr, i, Gl::from_i64(c)),
                })
                .collect();
            let f = |x: usize| -> Gl2 {
                let base = pl.fixed | pl.sb[x];
                let mut acc = Gl2::ZERO;
                for (ob, &e) in pl.ob.iter().zip(&eqo) {
                    let place = base | ob;
                    let mut v = Gl::ZERO;
                    for &(rd, c, coeff) in &reads {
                        v = v.add(coeff.mul(rd.get(c, place)));
                    }
                    acc = acc.add(e.mul_base(v));
                }
                acc.add(offset)
            };
            let _ = circ;
            if size * eqo.len() >= PAR {
                (0..size).into_par_iter().map(f).collect()
            } else {
                (0..size).map(f).collect()
            }
        }
        Opd::Pub { p, slots } => {
            let m = slots.len() as u32;
            let f = |x: usize| -> Gl2 {
                let base = pl.fixed | pl.sb[x];
                let mut acc = Gl2::ZERO;
                for (ob, &e) in pl.ob.iter().zip(&eqo) {
                    if p.value(m, base | ob, pubs) == 1 {
                        acc = acc.add(e);
                    }
                }
                acc
            };
            if size * eqo.len() >= PAR {
                (0..size).into_par_iter().map(f).collect()
            } else {
                (0..size).map(f).collect()
            }
        }
    }
}

/// The values of the live boxes `boxes` of `col` at the column's point `x`: each box's segment at its own
/// variables (made from the weights file, one at a time, where `R` is read from it: milestone M30).
pub fn box_values(col: &Col, boxes: &[usize], x: &[Gl2], rd: &Reader) -> Vec<Gl2> {
    boxes.iter().map(|&b| mle(&rd.seg_values(col.boxes[b].seg), &col.box_point(b, x))).collect()
}

/// The sumcheck of product `prod` whose output is claimed `y` at `out`. Writes its rounds and its operands'
/// boxes' values; returns the point (summed variables, then shared ones) and the values of `a`'s and of `b`'s
/// boxes, part by part.
#[allow(clippy::too_many_arguments)]
pub fn prove_product<P: Perm16>(
    cx: &mut Ctx<P>,
    circ: &Circuit<tensor_model::kinds::Kind>,
    prod: &Product,
    out: &[Gl2],
    claim: Gl2,
    cr: &Reader,
    wr: &Reader,
    pubs: &Publics,
    strict: bool,
) -> (Vec<Gl2>, Vec<Vec<Gl2>>, Vec<Vec<Gl2>>) {
    let (k, nb) = (prod.k, prod.nb());
    let a = bind(circ, &prod.a, k, nb, out, cr, wr, pubs);
    let b = bind(circ, &prod.b, k, nb, out, cr, wr, pubs);
    let mut values = |r: Ref, col: &Col, boxes: &[usize], x: &[Gl2]| box_values(col, boxes, x, if matches!(r, Ref::C(_)) { cr } else { wr });
    prove_bound(cx, circ, prod, out, claim, a, b, pubs, strict, &mut values)
}

/// [`prove_product`] from its operands bound ([`bind`]), the values of a column's live boxes at a point given by
/// `values` (milestone M38: an engine that holds the cells binds the operands and gives the values itself).
#[allow(clippy::too_many_arguments)]
pub fn prove_bound<P: Perm16>(
    cx: &mut Ctx<P>,
    circ: &Circuit<tensor_model::kinds::Kind>,
    prod: &Product,
    out: &[Gl2],
    mut claim: Gl2,
    mut a: Vec<Gl2>,
    mut b: Vec<Gl2>,
    pubs: &Publics,
    strict: bool,
    values: &mut dyn FnMut(Ref, &Col, &[usize], &[Gl2]) -> Vec<Gl2>,
) -> (Vec<Gl2>, Vec<Vec<Gl2>>, Vec<Vec<Gl2>>) {
    let (k, nb) = (prod.k, prod.nb());
    assert!(a.len() == 1 << (k + nb) && b.len() == a.len(), "the operands bound over the summed and shared variables");
    let mut e: Vec<Gl2> = if nb > 0 {
        let ob: Vec<Gl2> = prod.batch.iter().map(|&v| out[v as usize]).collect();
        let t = eq_table(&ob);
        (0..1usize << (k + nb)).map(|ci| t[ci >> k]).collect()
    } else {
        vec![Gl2::ONE; 1 << (k + nb)]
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
        let r = challenge(&mut cx.t);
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
    let mut of = |o: &Opd| -> Vec<Vec<Gl2>> {
        let x = o.point(s, bt, out);
        let lives = circ.opd_boxes(o);
        match o {
            Opd::Cols { parts, .. } => parts.iter().zip(&lives).map(|(&(r, _), boxes)| values(r, circ.col(r), boxes, &x)).collect(),
            Opd::Pub { .. } => Vec::new(),
        }
    };
    let (av, bv) = (of(&prod.a), of(&prod.b));
    if strict {
        let va = tensor_model::verify::opd_value(circ, &prod.a, s, bt, out, &av, pubs);
        let vb = tensor_model::verify::opd_value(circ, &prod.b, s, bt, out, &bv, pubs);
        assert!(va == a[0] && vb == b[0], "prover: an operand's boxes do not give its value");
    }
    cx.w.mark("product.values");
    for v in av.iter().chain(&bv) {
        for x in v {
            cx.w.gl2(*x);
        }
    }
    for v in av.iter().chain(&bv) {
        cx.t.gl2s(v);
    }
    (point, av, bv)
}
