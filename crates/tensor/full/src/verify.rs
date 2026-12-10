//! The verifier of a statement written as a [`Circuit`], and of one block of GPT-2 (milestone M17).
//!
//! | Stage | What the verifier does |
//! |---|---|
//! | 1, the claim | reads the header (version, `log_t`, `log_e`, the number of queries) and the request's root `C`; the transcript takes SHA-256 of the identifier, the sizes, `R` and `C` |
//! | 2, the lookup argument | the fractional sums of LogUp checked by GKR in one tree over every lookup of every domain and the five tables (Q35); then each lookup's leaves and the tables' values at the tree's point, which must give the tree's leaves there |
//! | 3, the zero-checks | one sumcheck a domain, at the tree's point on the domain's variables: its relations and its lookups' leaves combined; then its inputs' values at the sumcheck's point |
//! | 4, the products | Thaler's sumcheck a product: the claimed output becomes a claim on each part of each operand |
//! | 5, the batching | every claim on a commitment reduced to one point, one sumcheck of degree 2 a commitment (the first slice's) |
//! | 6, 7, the openings | the request's, then `R`'s (the first slice's) |
//!
//! A failed check is a panic (D-010) whose message names the check. **No security claim.**
use alloc::vec;
use alloc::vec::Vec;
use sha2::{Digest as _, Sha256};
use tensor_verify::field::Gl2;
use tensor_verify::layout::QUERIES;
use tensor_verify::reader::Reader;
use tensor_verify::sponge::{Digest, Perm16, Sponge};
use tensor_verify::sumcheck::rounds;
use tensor_verify::tables::{eq, eq_high, index_at, range_table_at};
use tensor_verify::verifier::{batch, gkr, open, Stage, REQUEST_MSGS, WEIGHTS_MSGS};

use crate::block::{block, Dims, ID, MAX_LOG_T};
use crate::circuit::*;
use crate::small;
use crate::terms::{delta_powers, eval, powers, Relations, MAX_COMPS};

/// Version of the proof's format: the first slice's was 2.
pub const VERSION: u64 = 3;
pub const MAX_LOG_E: u32 = 20;

pub const VERSION_MSG: &str = "proof reader: the proof's version is not 3";
pub const SIZES_MSG: &str = "proof reader: the proof's sizes are out of range";
pub const QUERIES_MSG: &str = "proof reader: the proof does not have the parameters' number of queries";
pub const LEAF_MSG: &str = "lookup argument: a leaf does not match the values given at the point";
pub const ZERO_ROUND_MSG: &str = "zero-check: a round does not sum to its claim";
pub const ZERO_MSG: &str = "zero-check: the relations do not hold at the point";
pub const PRODUCT_ROUND_MSG: &str = "matrix product: a round does not sum to its claim";
pub const PRODUCT_MSG: &str = "matrix product: the last round is not the product of the operands";

/// What a verified proof states: the two roots, which a guest commits as its public values.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Verified {
    pub r: Digest,
    pub c: Digest,
    pub log_t: u32,
    pub log_e: u32,
}

/// The transcript's start: SHA-256 of the identifier, the sizes, `R` and `C`.
pub fn start<P: Perm16>(t: &mut Sponge<P>, id: &[u8], params: &[u64], r: &Digest, c: &Digest) {
    let h: [u8; 32] = Sha256::digest(id).into();
    for pair in h.chunks_exact(2) {
        t.limb(u16::from_le_bytes([pair[0], pair[1]]) as u32);
    }
    for &p in params {
        t.int(p);
    }
    t.words(r);
    t.words(c);
}

/// The leaf of a table's side at the tree's point `z` on its variables: its numerator (the count) and its
/// denominator before the tag.
pub fn side_leaf<K: Relations>(
    circ: &Circuit<K>,
    table: Table,
    z: &[Gl2],
    gamma: Gl2,
    dpow: &[Gl2; MAX_COMPS],
    v: &SideValues,
) -> (Gl2, Gl2) {
    let count = v.counts[table as usize];
    let q = match table {
        Table::Range => {
            let (w, x) = range_table_at(z);
            gamma.sub(w.add(dpow[1].mul(x)))
        }
        Table::Gelu => gamma.sub(index_at(z).add(dpow[1].mul(v.gelu))),
        Table::Exp => gamma.sub(index_at(z).add(dpow[1].mul(v.exp))),
        Table::Exc => gamma.sub(combine_cells(&v.exc)),
        Table::Small => gamma.sub(small::at(z, dpow)),
    };
    let _ = circ;
    (count, q)
}

/// An exception's value from its four cells: `e0 + 2^16 e1 + 2^32 e2 + 2^48 e3`.
pub fn combine_cells(e: &[Gl2; 4]) -> Gl2 {
    crate::terms::combine(e)
}

/// The tag of a table: `eps` times its number (Q35, as `tensor_verify::verifier::tag`), so 0 for the table
/// of ranges.
pub fn tag_of(eps: Gl2, t: Table) -> Gl2 {
    eps.mul(Gl2::small(t as u64))
}

/// The input values a proof gives at a domain's point: every input but the public ones, in order.
pub fn given(dom_inputs: &[Src]) -> usize {
    dom_inputs.iter().filter(|s| !matches!(s, Src::P(..))).count()
}

/// Verifies a proof of `circ` from the point where its transcript has taken the claim, to the stage given.
/// Returns whether it ran to the end.
#[allow(clippy::too_many_arguments)]
pub fn verify_circuit<K: Relations, P: Perm16>(
    circ: &Circuit<K>,
    t: &mut Sponge<P>,
    hp: &mut P,
    rd: &mut Reader,
    r_root: &Digest,
    c_root: &Digest,
    stop: Stage,
) -> bool {
    let gamma = t.challenge();
    let delta = t.challenge();
    let eps = t.challenge();
    let dpow = delta_powers(delta);

    // 2. The lookup argument.
    let shapes = circ.shapes();
    let tree = circ.tree_layout(&shapes);
    let (tree_p, tree_q, z) = gkr(t, rd, tree.n);
    let looks: Vec<Vec<(Gl2, Gl2)>> = shapes.iter().map(|s| (0..s.tables.len()).map(|_| (rd.gl2(), rd.gl2())).collect()).collect();
    let sv: Vec<Gl2> = (0..SideValues::LEN).map(|_| rd.gl2()).collect();
    for l in &looks {
        for &(p, q) in l {
            t.gl2(p);
            t.gl2(q);
        }
    }
    t.gl2s(&sv);
    let sides = SideValues::from_slice(&sv);
    let (lp, lq) = leaves_at(circ, &tree, &shapes, &looks, &sides, &z, gamma, eps, &dpow);
    assert!(lp == tree_p && lq == tree_q, "{}", LEAF_MSG);
    if stop == Stage::Lookups {
        return false;
    }

    // 3. The zero-checks, one a domain.
    let mu = t.challenge();
    let mut claims = Claims::new(circ.products.len());
    for (d, dom) in circ.domains.iter().enumerate() {
        let sh = &shapes[d];
        let coeff = powers(mu, sh.terms);
        let mut claim = Gl2::ZERO;
        for (l, &k) in sh.at.iter().enumerate() {
            claim = claim.add(coeff[k].mul(looks[d][l].0)).add(coeff[k + 1].mul(looks[d][l].1));
        }
        let (last, rho) = rounds(claim, dom.degree as usize, dom.n as usize, rd, t, ZERO_ROUND_MSG);
        let mut vals = vec![Gl2::ZERO; dom.inputs.len()];
        for (i, s) in dom.inputs.iter().enumerate() {
            if !matches!(s, Src::P(..)) {
                vals[i] = rd.gl2();
                t.gl2(vals[i]);
            }
        }
        for (i, s) in dom.inputs.iter().enumerate() {
            if let Src::P(p, v) = *s {
                vals[i] = p.at(v.of(&rho));
            }
        }
        let f = eval(&dom.kind, &vals, &coeff, gamma, &dpow);
        assert!(last == eq(&z[..dom.n as usize], &rho).mul(f), "{}", ZERO_MSG);
        claims.domain(circ, d, &rho, &vals);
    }
    if stop == Stage::ZeroCheck {
        return false;
    }

    // 4. The products.
    for (p, prod) in circ.products.iter().enumerate() {
        let (out, y) = claims.y[p].clone().expect("each product's output is claimed by its domain");
        let (last, sb) = rounds(y, prod.degree() as usize, (prod.k + prod.nb()) as usize, rd, t, PRODUCT_ROUND_MSG);
        let av: Vec<Gl2> = prod.a.parts.iter().map(|_| rd.gl2()).collect();
        let bv: Vec<Gl2> = prod.b.parts.iter().map(|_| rd.gl2()).collect();
        t.gl2s(&av);
        t.gl2s(&bv);
        let e = match prod.batch {
            Some(b) if prod.nb() > 0 => eq(b.of(&out), &sb[prod.k as usize..]),
            _ => Gl2::ONE,
        };
        assert!(last == e.mul(prod.a.value(&av)).mul(prod.b.value(&bv)), "{}", PRODUCT_MSG);
        claims.product(circ, p, &out, &sb, &av, &bv);
    }
    if stop == Stage::Product {
        return false;
    }

    // 5. The batching: the tables' claims after the domains' and the products'.
    claims.sides(circ, &z, &sides);
    let (lay_c, lay_r) = (circ.request_layout(), circ.weights_layout());
    let (cp, rp) = (places(&lay_c, circ.segs.len()), places(&lay_r, circ.wsegs.len()));
    let (claims_c, claims_r) = claims.placed(&cp, &rp);
    let (rho_c, y_c) = batch(t, rd, &claims_c, lay_c.n, &REQUEST_MSGS);
    let (rho_r, y_r) = batch(t, rd, &claims_r, lay_r.n, &WEIGHTS_MSGS);
    if stop == Stage::Batching {
        return false;
    }

    // 6, 7. The openings.
    open(t, hp, rd, c_root, lay_c.h, lay_c.cols, &rho_c, y_c, &REQUEST_MSGS);
    if stop == Stage::OpenRequest {
        return false;
    }
    open(t, hp, rd, r_root, lay_r.h, lay_r.cols, &rho_r, y_r, &WEIGHTS_MSGS);
    rd.finish();
    true
}

/// The tree's leaves at `z`: each segment's at the low variables of `z`, times the factor of its place over
/// the high ones, with its table's tag; the padding's numerators 0 and denominators 1.
#[allow(clippy::too_many_arguments)]
pub fn leaves_at<K: Relations>(
    circ: &Circuit<K>,
    tree: &tensor_verify::layout::Layout<Leaf>,
    shapes: &[crate::terms::Shape],
    looks: &[Vec<(Gl2, Gl2)>],
    sides: &SideValues,
    z: &[Gl2],
    gamma: Gl2,
    eps: Gl2,
    dpow: &[Gl2; MAX_COMPS],
) -> (Gl2, Gl2) {
    let places: Vec<(u32, usize)> = tree.segs.iter().map(|&(_, log, off)| (log, off)).collect();
    let high = eq_high(&places, z);
    let (mut sp, mut sq, mut covered) = (Gl2::ZERO, Gl2::ZERO, Gl2::ZERO);
    for (g, &(leaf, log, _)) in tree.segs.iter().enumerate() {
        let (pl, ql, table) = match leaf {
            Leaf::Look(d, l) => (looks[d][l].0, looks[d][l].1, shapes[d].tables[l]),
            Leaf::Side(table) => {
                let (p, q) = side_leaf(circ, table, &z[..log as usize], gamma, dpow, sides);
                (p, q, table)
            }
        };
        sp = sp.add(high[g].mul(pl));
        sq = sq.add(high[g].mul(ql.sub(tag_of(eps, table))));
        covered = covered.add(high[g]);
    }
    (sp, sq.add(Gl2::ONE.sub(covered)))
}

/// Verifies a proof of one block of the sizes `base` (its `log_t` and `log_e` are the proof's) against the
/// claim's `R`, to the stage given. Returns the roots for a full run.
pub fn verify_block<P: Perm16 + Default>(base: Dims, r: &Digest, words: &[u64], tail: usize, stop: Stage) -> Option<Verified> {
    let mut rd = Reader::new(words, tail);
    let mut t = Sponge::new(P::default());
    let mut hp = P::default();
    assert!(rd.u64() == VERSION, "{}", VERSION_MSG);
    let (log_t, log_e) = (rd.u64(), rd.u64());
    assert!(log_t <= MAX_LOG_T as u64 && log_e <= MAX_LOG_E as u64, "{}", SIZES_MSG);
    let (log_t, log_e) = (log_t as u32, log_e as u32);
    assert!(rd.u64() == QUERIES as u64, "{}", QUERIES_MSG);
    let c = rd.digest();
    let dims = Dims { log_t, log_e, ..base };
    let b = block(dims);
    start(&mut t, ID, &dims.params(), r, &c);
    if stop == Stage::Claim {
        return None;
    }
    if verify_circuit(&b.circuit, &mut t, &mut hp, &mut rd, r, &c, stop) {
        Some(Verified { r: *r, c, log_t, log_e })
    } else {
        None
    }
}
