//! The verifier of build B's proof of a whole request of GPT-2 124M (milestones M18 and M19), and of any
//! statement written as a [`Circuit`].
//!
//! | Stage | What the verifier does |
//! |---|---|
//! | 1, the claim | reads the model's description ([`crate::desc`]: its sizes and wiring, which must be a model this build proves), the claim of `SPEC-0001`, section 10 (one request; `P + R` and `R` powers of two; the tokens below the vocabulary's size) and the proof's header (version, `log_e`, the piece, the number of queries, the request's root `C`); the transcript takes SHA-256 of the identifier, the sizes, the piece, the tokens, SHA-256 of the description, `R` and `C` |
//! | 2, the lookup arguments | a proof of work (M33, [`crate::draw`]), then the lookups' challenges; the domains laid into arguments from the piece, a domain whose lookups are more than a piece cut across arguments, one lookup whole in one (M19); each argument's fractions checked by GKR in one tree (Q35's form), the arguments' roots summed to zero; then each lookup's leaves and the tables' values at its argument's point, which must give the tree's leaves there |
//! | 3, the zero-checks | one sumcheck a domain, at its argument's point: its relations and the leaves of the lookups that argument holds combined, inside its boxes; then its inputs' values (each box's) at the sumcheck's point. A cut domain has one more sumcheck at the point of each further argument holding lookups of it: those lookups' leaves alone, then the values of the inputs they read (`circuit::reads`), never a product's output |
//! | 4, the products | Thaler's sumcheck a product: the claimed output becomes a claim on each box of each part of each operand |
//! | 5, the batching | every claim on a commitment reduced to one point, one sumcheck of degree 2 a commitment |
//! | 6, 7, the openings | the request's, then `R`'s ([`crate::opening`]), each with a proof of work before its queries (M33) |
//!
//! Every challenge is drawn by [`crate::draw::challenge`], three words of the transcript a coordinate (M33).
//!
//! A failed check is a panic (D-010) whose message names the check. **No security claim.**
use alloc::vec;
use alloc::vec::Vec;
use sha2::{Digest as _, Sha256};
use tensor_full::small;
use tensor_full::terms::{combine, delta_powers, eval, Relations, MAX_COMPS};
use tensor_verify::field::Gl2;
use tensor_verify::layout::{Layout, QUERIES};
use tensor_verify::reader::Reader;
use tensor_verify::sponge::{Digest, Perm16, Sponge};
use tensor_verify::tables::{eq, eq_high, index_at, range_table_at};
use tensor_verify::verifier::{CommitmentMsgs, Stage, REQUEST_MSGS, WEIGHTS_MSGS};

use crate::circuit::*;
use crate::claim::Claim;
use crate::desc::{self, Desc, Template};
use crate::draw::{challenge, grind, rounds};
use crate::opening::{open, GRIND_REQUEST_MSG, GRIND_WEIGHTS_MSG};
use crate::gpt2::{model, Dims, Sizes, SEMANTICS};
use crate::rotary;

/// Version of the proof's format: the block's (M17) was 3, the whole request's of M18 4, of M19 to M27 5, of M28 to
/// M32 6, whose transcript takes the description's SHA-256 (the proof's words laid out as in 5); 7 since M33, whose
/// challenges are drawn from three words a coordinate and which has a proof of work before the lookups' challenges
/// and before each opening's queries, its nonce one word of the proof.
pub const VERSION: u64 = 7;
pub const MAX_LOG_E: u32 = 20;

pub const VERSION_MSG: &str = "proof reader: the proof's version is not 7";
pub const SIZES_MSG: &str = "proof reader: the proof's sizes are out of range";
pub const QUERIES_MSG: &str = "proof reader: the proof does not have the parameters' number of queries";
pub const PIECE_MSG: &str = "proof reader: the piece is above 2^28 or below a lookup's leaves";
pub const SEMANTICS_MSG: &str = "the claim: the semantics identifier is not intgpt2-v1";
/// The same, for a model of the rotated decoders' template (milestone M29).
pub const SEMANTICS_ROTARY_MSG: &str = "the claim: the semantics identifier is not intgemma3-v1";
/// The same, for a model of the rotated decoders' template in Llama 3's form (milestone M30).
pub const SEMANTICS_LLAMA_MSG: &str = "the claim: the semantics identifier is not intllama3-v1";
pub const ONE_MSG: &str = "the claim: this build proves one request";
pub const SHAPE_MSG: &str = "the claim: the prompt and the reply are not of this build's sizes";
pub const TOKEN_MSG: &str = "the claim: a token is not below the vocabulary's size";
/// The proof of work before the lookups' challenges fails (M33).
pub const GRIND_LOOKUPS_MSG: &str = "lookup argument: the proof of work before its challenges does not hold";
pub const DENOMINATOR_MSG: &str = "lookup argument: a denominator is zero";
pub const BALANCE_MSG: &str = "lookup argument: the lookups and the tables do not balance";
pub const GKR_ROUND_MSG: &str = "lookup argument: a round does not sum to its claim";
pub const GKR_LAYER_MSG: &str = "lookup argument: a layer does not match its claim";
pub const LEAF_MSG: &str = "lookup argument: a leaf does not match the values given at the point";
pub const ZERO_ROUND_MSG: &str = "zero-check: a round does not sum to its claim";
pub const ZERO_MSG: &str = "zero-check: the relations do not hold at the point";
pub const CUT_ROUND_MSG: &str = "lookups of a cut domain: a round does not sum to its claim";
pub const CUT_MSG: &str = "lookups of a cut domain: the leaves do not hold at the point";
pub const CUT_Y_MSG: &str = "the statement: a lookup of a cut domain reads a product's output";
pub const PRODUCT_ROUND_MSG: &str = "matrix product: a round does not sum to its claim";
pub const PRODUCT_MSG: &str = "matrix product: the last round is not the product of the operands";

/// What a verified proof states: the claim's bytes, which a guest commits as its public values, the request's
/// root, and the SHA-256 of the model's description.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Verified {
    pub claim: Vec<u8>,
    pub c: Digest,
    pub desc: [u8; 32],
}

/// A digest from its 32 bytes, eight words little-endian.
pub fn digest_of(b: &[u8; 32]) -> Digest {
    core::array::from_fn(|k| u32::from_le_bytes([b[4 * k], b[4 * k + 1], b[4 * k + 2], b[4 * k + 3]]))
}

/// A digest's 32 bytes.
pub fn digest_bytes(d: &Digest) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (k, v) in d.iter().enumerate() {
        out[4 * k..4 * k + 4].copy_from_slice(&v.to_le_bytes());
    }
    out
}

/// The transcript's start: SHA-256 of the identifier, the sizes, the piece, the tokens, SHA-256 of the model's
/// description (M28: beside `R`, so that a proof names its model's wiring), `R` and `C`.
#[allow(clippy::too_many_arguments)]
pub fn start<P: Perm16>(t: &mut Sponge<P>, id: &[u8], dims: &Dims, piece: u32, prompt: &[u32], reply: &[u32], desc: &[u8; 32], r: &Digest, c: &Digest) {
    let h: [u8; 32] = Sha256::digest(id).into();
    for pair in h.chunks_exact(2) {
        t.limb(u16::from_le_bytes([pair[0], pair[1]]) as u32);
    }
    for p in dims.params() {
        t.int(p);
    }
    t.int(piece as u64);
    for toks in [prompt, reply] {
        t.int(toks.len() as u64);
        for &x in toks {
            t.int(x as u64);
        }
    }
    for pair in desc.chunks_exact(2) {
        t.limb(u16::from_le_bytes([pair[0], pair[1]]) as u32);
    }
    t.words(r);
    t.words(c);
}

/// The tag of a table: `eps` times its number (Q35).
pub fn tag_of(eps: Gl2, t: Table) -> Gl2 {
    eps.mul(Gl2::small(t as u64))
}

/// One argument's tree checked layer by layer from its root, as the first slice's verifier does it but with
/// no check of the root's numerator, which the arguments' sum checks: returns the root's numerator and
/// denominator, and the leaves' at the point.
pub fn gkr_arg<P: Perm16>(t: &mut Sponge<P>, rd: &mut Reader, n: u32) -> ((Gl2, Gl2), (Gl2, Gl2), Vec<Gl2>) {
    let (p0, q0) = (rd.gl2(), rd.gl2());
    t.gl2(p0);
    t.gl2(q0);
    assert!(!q0.is_zero(), "{}", DENOMINATOR_MSG);
    let (mut p, mut q) = (p0, q0);
    let mut r: Vec<Gl2> = Vec::new();
    for k in 0..n {
        let lambda = challenge(t);
        let claim = p.add(lambda.mul(q));
        let (last, rho) = rounds(claim, 3, k as usize, rd, t, GKR_ROUND_MSG);
        let v = [rd.gl2(), rd.gl2(), rd.gl2(), rd.gl2()];
        t.gl2s(&v);
        let [a0, a1, b0, b1] = v;
        let mut expected = a0.mul(b1).add(a1.mul(b0)).add(lambda.mul(b0.mul(b1)));
        if k > 0 {
            expected = expected.mul(eq(&r, &rho));
        }
        assert!(last == expected, "{}", GKR_LAYER_MSG);
        let beta = challenge(t);
        p = a0.add(beta.mul(a1.sub(a0)));
        q = b0.add(beta.mul(b1.sub(b0)));
        r = rho;
        r.push(beta);
    }
    ((p0, q0), (p, q), r)
}

/// The leaf of a table's side at its argument's point `z` on its variables: its numerator (the count) and its
/// denominator before the tag.
pub fn side_leaf<K: Relations>(circ: &Circuit<K>, table: Table, z: &[Gl2], gamma: Gl2, dpow: &[Gl2; MAX_COMPS], v: &SideValues) -> (Gl2, Gl2) {
    let count = v.counts[table as usize];
    let col_at = |c: usize, vals: &[Gl2]| {
        let col = &circ.wcols[c];
        let all: Vec<usize> = (0..col.boxes.len()).collect();
        col_value(col, &all, z, vals)
    };
    let q = match table {
        Table::Range => {
            let (w, x) = range_table_at(z);
            gamma.sub(w.add(dpow[1].mul(x)))
        }
        Table::Gelu => gamma.sub(index_at(z).add(dpow[1].mul(col_at(circ.sides.gelu, &v.gelu)))),
        Table::Exp => gamma.sub(index_at(z).add(dpow[1].mul(col_at(circ.sides.exp, &v.exp)))),
        Table::Exc => gamma.sub(combine(&v.exc)),
        Table::Small => gamma.sub(small::at(z, dpow)),
    };
    (count, q)
}

/// An argument's tree's leaves at its point `z`: each segment's at the low variables of `z`, times the factor
/// of its place over the high ones, with its table's tag; the padding's numerators 0 and denominators 1.
#[allow(clippy::too_many_arguments)]
pub fn leaves_at<K: Relations>(
    circ: &Circuit<K>,
    tree: &Layout<Leaf>,
    shapes: &[tensor_full::terms::Shape],
    looks: &[Vec<(Gl2, Gl2)>],
    sides: Option<&SideValues>,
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
                let (p, q) = side_leaf(circ, table, &z[..log as usize], gamma, dpow, sides.expect("the sides' argument"));
                (p, q, table)
            }
        };
        sp = sp.add(high[g].mul(pl));
        sq = sq.add(high[g].mul(ql.sub(tag_of(eps, table))));
        covered = covered.add(high[g]);
    }
    (sp, sq.add(Gl2::ONE.sub(covered)))
}

/// An input's value at the domain's point `rho`, from the values the proof gives of it (its boxes', or the
/// product's output).
pub fn input_value<K: Relations>(circ: &Circuit<K>, s: &Src, rho: &[Gl2], given: &[Gl2], pubs: &Publics) -> Gl2 {
    match s {
        Src::C(c, map) | Src::W(c, map) => {
            let col = if matches!(s, Src::C(..)) { &circ.ccols[*c] } else { &circ.wcols[*c] };
            sum_factor(map).mul(col_value(col, &live(col, map), &coords(map, rho), given))
        }
        Src::Y(_) => given[0],
        Src::P(p, map) => p.at(&coords(map, rho), pubs),
    }
}

/// An operand's value at the end of its product's sumcheck: `s` and `b` its summed and shared coordinates,
/// `out` the output's point, `vals` the values of each part's boxes.
pub fn opd_value<K: Relations>(circ: &Circuit<K>, o: &Opd, s: &[Gl2], b: &[Gl2], out: &[Gl2], vals: &[Vec<Gl2>], pubs: &Publics) -> Gl2 {
    let x = o.point(s, b, out);
    match o {
        Opd::Cols { parts, offset, .. } => {
            let lives = circ.opd_boxes(o);
            let mut acc = tensor_full::terms::ci(*offset);
            for ((&(r, coeff), boxes), v) in parts.iter().zip(&lives).zip(vals) {
                acc = acc.add(tensor_full::terms::ci(coeff).mul(col_value(circ.col(r), boxes, &x, v)));
            }
            acc
        }
        Opd::Pub { p, .. } => p.at(&x, pubs),
    }
}

/// How many points the batching keeps the equality polynomial of (milestone M24).
pub const KEPT: usize = 8;

/// One commitment's claims reduced to one point: `tensor_verify::verifier::batch`, its transcript and its checks,
/// with the equality polynomial kept for the last [`KEPT`] different points where that one keeps it for the
/// last. A domain's claims come input after input, one a box, so that the points of a column's boxes come back
/// in turn, and a column of a size that is no power of two has more than one box. The verifier's work is less;
/// what it reads, writes into the transcript and checks is the same.
pub fn batch<P: Perm16>(t: &mut Sponge<P>, rd: &mut Reader, claims: &[tensor_verify::verifier::Claim], n: u32, msgs: &CommitmentMsgs) -> (Vec<Gl2>, Gl2) {
    let lambda = challenge(t);
    let mut claim = Gl2::ZERO;
    let mut pw = Gl2::ONE;
    for c in claims {
        claim = claim.add(pw.mul(c.value));
        pw = pw.mul(lambda);
    }
    let (last, rho) = rounds(claim, 2, n as usize, rd, t, msgs.batch_round);
    let y = rd.gl2();
    t.gl2(y);
    let mut segs: Vec<(u32, usize)> = claims.iter().map(|c| (c.log, c.offset)).collect();
    segs.sort_unstable_by_key(|s| s.1);
    segs.dedup();
    let high = eq_high(&segs, &rho);
    let mut w = Gl2::ZERO;
    let mut pw = Gl2::ONE;
    // The claims whose points are kept, and the equality polynomial of each; the oldest gives way.
    let mut kept: [(usize, Gl2); KEPT] = [(usize::MAX, Gl2::ZERO); KEPT];
    let mut next = 0;
    for (k, c) in claims.iter().enumerate() {
        let low = match kept.iter().find(|&&(j, _)| j != usize::MAX && claims[j].point == c.point) {
            Some(&(_, v)) => v,
            None => {
                let v = eq(&c.point, &rho[..c.log as usize]);
                kept[next] = (k, v);
                next = (next + 1) % KEPT;
                v
            }
        };
        let at = segs.binary_search_by_key(&c.offset, |s| s.1).expect("a claim's segment");
        w = w.add(pw.mul(low).mul(high[at]));
        pw = pw.mul(lambda);
    }
    assert!(last == y.mul(w), "{}", msgs.batch);
    (rho, y)
}

/// Verifies a proof of `circ` from the point where its transcript has taken the claim, to the stage given.
/// Returns whether it ran to the end.
#[allow(clippy::too_many_arguments)]
pub fn verify_circuit<K: Relations + Copy + PartialEq, P: Perm16>(
    circ: &Circuit<K>,
    pubs: &Publics,
    piece: u32,
    t: &mut Sponge<P>,
    hp: &mut P,
    rd: &mut Reader,
    r_root: &Digest,
    c_root: &Digest,
    stop: Stage,
) -> bool {
    // 2. The lookup arguments: laid out from the piece (no word of the proof read), then the proof of work and the
    // lookups' challenges; each argument's tree, then the sum of their roots, then the values at their points.
    let shapes = circ.shapes();
    let args = circ.args(&shapes, piece).expect(PIECE_MSG);
    let owner = arg_of(&args, circ.domains.len());
    let trees: Vec<Layout<Leaf>> = args.iter().map(|a| circ.tree_layout(a, &shapes)).collect();
    grind(t, rd, GRIND_LOOKUPS_MSG);
    let gamma = challenge(t);
    let delta = challenge(t);
    let eps = challenge(t);
    let dpow = delta_powers(delta);
    let mut tops = Vec::with_capacity(args.len());
    let mut points = Vec::with_capacity(args.len());
    let (mut sum_p, mut sum_q) = (Gl2::ZERO, Gl2::ONE);
    for tree in &trees {
        let ((p0, q0), leaf, z) = gkr_arg(t, rd, tree.n);
        sum_p = sum_p.mul(q0).add(p0.mul(sum_q));
        sum_q = sum_q.mul(q0);
        tops.push(leaf);
        points.push(z);
    }
    assert!(sum_p.is_zero(), "{}", BALANCE_MSG);
    let mut looks: Vec<Vec<(Gl2, Gl2)>> = vec![Vec::new(); circ.domains.len()];
    let (ng, ne) = circ.side_len();
    let mut sides: Option<SideValues> = None;
    for (d, sh) in shapes.iter().enumerate() {
        looks[d] = vec![(Gl2::ZERO, Gl2::ZERO); sh.tables.len()];
    }
    for arg in &args {
        for &(d, l) in &arg.looks {
            let (p, q) = (rd.gl2(), rd.gl2());
            t.gl2(p);
            t.gl2(q);
            looks[d][l] = (p, q);
        }
        if arg.sides {
            let sv: Vec<Gl2> = (0..5 + ng + ne + 4).map(|_| rd.gl2()).collect();
            t.gl2s(&sv);
            sides = Some(SideValues::from_slice(&sv, ng, ne));
        }
    }
    for (a, arg) in args.iter().enumerate() {
        let got = leaves_at(circ, &trees[a], &shapes, &looks, if arg.sides { sides.as_ref() } else { None }, &points[a], gamma, eps, &dpow);
        assert!(got == tops[a], "{}", LEAF_MSG);
    }
    let sides = sides.expect("an argument holds the sides");
    if stop == Stage::Lookups {
        return false;
    }

    // 3. The zero-checks, one a domain, at its argument's point; and one more sumcheck at the point of each
    // further argument holding lookups of a cut domain.
    let mu = challenge(t);
    let mut claims = Claims::new(circ.products.len());
    let held = held_home(&args, &shapes);
    let more = others(&args, circ.domains.len());
    let mut reads: Reads<K> = Reads::new();
    for (d, dom) in circ.domains.iter().enumerate() {
        let sh = &shapes[d];
        let mut sums: Vec<(usize, Vec<bool>, bool)> = vec![(owner[d], held[d].clone(), true)];
        for (a, ls) in &more[d] {
            let mut h = vec![false; sh.tables.len()];
            for &l in ls {
                h[l] = true;
            }
            sums.push((*a, h, false));
        }
        for (a, held, main) in sums {
            let z = &points[a][..dom.n as usize];
            let coeff = coefficients(sh, mu, &held, main);
            let outside = Gl2::ONE.sub(dom.inside_at(z, pubs));
            let mut claim = Gl2::ZERO;
            for (l, &k) in sh.at.iter().enumerate() {
                if held[l] {
                    let (p, q) = looks[d][l];
                    let q = q.sub(outside.mul(Gl2::ONE.add(tag_of(eps, sh.tables[l]))));
                    claim = claim.add(coeff[k].mul(p)).add(coeff[k + 1].mul(q));
                }
            }
            // The inputs whose values the sumcheck gives: all in a zero-check; in one more sumcheck of a cut
            // domain, those its lookups read, never a product's output.
            let need = if main { vec![true; dom.inputs.len()] } else { reads.needs(dom, &held) };
            if !main {
                assert!(!dom.inputs.iter().zip(&need).any(|(s, &n)| n && matches!(s, Src::Y(_))), "{}", CUT_Y_MSG);
            }
            let (last, rho) = rounds(claim, dom.degree as usize, dom.n as usize, rd, t, if main { ZERO_ROUND_MSG } else { CUT_ROUND_MSG });
            let given: Vec<Vec<Gl2>> = dom
                .inputs
                .iter()
                .zip(&need)
                .map(|(s, &nd)| {
                    let n = match s {
                        _ if !nd => 0,
                        Src::Y(_) => 1,
                        _ => circ.input_boxes(s).len(),
                    };
                    let v: Vec<Gl2> = (0..n).map(|_| rd.gl2()).collect();
                    t.gl2s(&v);
                    v
                })
                .collect();
            let vals: Vec<Gl2> = dom
                .inputs
                .iter()
                .zip(&given)
                .zip(&need)
                .map(|((s, g), &nd)| if nd { input_value(circ, s, &rho, g, pubs) } else { Gl2::ZERO })
                .collect();
            let f = eval(&dom.kind, &vals, &coeff, gamma, &dpow);
            assert!(last == eq(z, &rho).mul(dom.inside_at(&rho, pubs)).mul(f), "{}", if main { ZERO_MSG } else { CUT_MSG });
            if main {
                claims.domain(circ, d, &rho, &given);
            } else {
                claims.domain_cut(circ, d, &rho, &given, &need);
            }
        }
    }
    if stop == Stage::ZeroCheck {
        return false;
    }

    // 4. The products.
    for (p, prod) in circ.products.iter().enumerate() {
        let (out, y) = claims.y[p].clone().expect("each product's output is claimed by its domain");
        let (last, sb) = rounds(y, prod.degree() as usize, (prod.k + prod.nb()) as usize, rd, t, PRODUCT_ROUND_MSG);
        let read = |o: &Opd, rd: &mut Reader| -> Vec<Vec<Gl2>> { circ.opd_boxes(o).iter().map(|bx| bx.iter().map(|_| rd.gl2()).collect()).collect() };
        let av = read(&prod.a, rd);
        let bv = read(&prod.b, rd);
        for v in av.iter().chain(&bv) {
            t.gl2s(v);
        }
        let (s, b) = sb.split_at(prod.k as usize);
        let e = if prod.batch.is_empty() {
            Gl2::ONE
        } else {
            let ob: Vec<Gl2> = prod.batch.iter().map(|&v| out[v as usize]).collect();
            eq(&ob, b)
        };
        let a = opd_value(circ, &prod.a, s, b, &out, &av, pubs);
        let bb = opd_value(circ, &prod.b, s, b, &out, &bv, pubs);
        assert!(last == e.mul(a).mul(bb), "{}", PRODUCT_MSG);
        claims.product(circ, p, s, b, &out, &av, &bv);
    }
    if stop == Stage::Product {
        return false;
    }

    // 5. The batching: the tables' claims after the domains' and the products'.
    let sides_arg = args.iter().position(|a| a.sides).expect("an argument holds the sides");
    claims.sides(circ, &points[sides_arg], &sides);
    let (lay_c, lay_r) = (circ.request_layout(), circ.weights_layout());
    let (cp, rp) = (places(&lay_c, circ.segs.len()), places(&lay_r, circ.wsegs.len()));
    let (claims_c, claims_r) = claims.placed(&cp, &rp);
    let (rho_c, y_c) = batch(t, rd, &claims_c, lay_c.n, &REQUEST_MSGS);
    let (rho_r, y_r) = batch(t, rd, &claims_r, lay_r.n, &WEIGHTS_MSGS);
    if stop == Stage::Batching {
        return false;
    }

    // 6, 7. The openings.
    open(t, hp, rd, c_root, lay_c.h, lay_c.cols, &rho_c, y_c, &REQUEST_MSGS, GRIND_REQUEST_MSG);
    if stop == Stage::OpenRequest {
        return false;
    }
    open(t, hp, rd, r_root, lay_r.h, lay_r.cols, &rho_r, y_r, &WEIGHTS_MSGS, GRIND_WEIGHTS_MSG);
    rd.finish();
    true
}

/// The sizes a claim gives, or the reason it is not one this build proves.
pub fn dims_of_claim(claim: &Claim, s: &Sizes, log_e: u32) -> Result<Dims, &'static str> {
    dims_of(claim, SEMANTICS, SEMANTICS_MSG, s.max_log_t(), s.vocab, log_e)
}

/// The sizes a claim gives for a model of the template whose semantics identifier is `semantics` (refused with
/// `msg`), of at most 2^`max_log_t` positions and a vocabulary of `vocab`; or the reason it is not one this build
/// proves.
pub fn dims_of(claim: &Claim, semantics: &[u8], msg: &'static str, max_log_t: u32, vocab: usize, log_e: u32) -> Result<Dims, &'static str> {
    if claim.semantics != semantics {
        return Err(msg);
    }
    if claim.requests.len() != 1 {
        return Err(ONE_MSG);
    }
    let q = &claim.requests[0];
    let (p, r) = (q.prompt.len(), q.reply.len());
    let t = p + r;
    if !t.is_power_of_two() || !r.is_power_of_two() || t > 1 << max_log_t || r >= t {
        return Err(SHAPE_MSG);
    }
    if q.prompt.iter().chain(&q.reply).any(|&x| x as usize >= vocab) {
        return Err(TOKEN_MSG);
    }
    Ok(Dims { log_t: t.trailing_zeros(), log_r: r.trailing_zeros(), log_e })
}

/// Verifies a proof of a whole request against the claim's bytes and the model's description (`description`,
/// its bytes), to the stage given: what the guest runs. Returns, for a full run, the claim's bytes, the request's
/// root and the description's SHA-256. The description must be of a model this build proves, of either template
/// ([`Desc::template`]).
pub fn verify_described<P: Perm16 + Default>(description: &[u8], claim_bytes: &[u8], words: &[u64], tail: usize, stop: Stage) -> Option<Verified> {
    let tpl = Desc::parse(description).and_then(|d| d.template()).unwrap_or_else(|m| panic!("{}", m));
    let h = desc::digest(description);
    let claim = Claim::decode(claim_bytes).unwrap_or_else(|e| panic!("{}", e.message()));
    let mut rd = Reader::new(words, tail);
    let mut t = Sponge::new(P::default());
    let mut hp = P::default();
    assert!(rd.u64() == VERSION, "{}", VERSION_MSG);
    let log_e = rd.u64();
    let piece = rd.u64();
    assert!(log_e <= MAX_LOG_E as u64, "{}", SIZES_MSG);
    assert!(piece <= PIECE_MAX as u64, "{}", PIECE_MSG);
    assert!(rd.u64() == QUERIES as u64, "{}", QUERIES_MSG);
    let c = rd.digest();
    let dims = match tpl {
        Template::Gpt2(s) => dims_of_claim(&claim, &s, log_e as u32),
        Template::Rotary(s) => {
            let msg = if s.llama() { SEMANTICS_LLAMA_MSG } else { SEMANTICS_ROTARY_MSG };
            dims_of(&claim, s.semantics(), msg, s.max_log_t(), s.vocab, log_e as u32)
        }
    }
    .unwrap_or_else(|m| panic!("{}", m));
    let q = &claim.requests[0];
    let r = digest_of(&claim.r);
    let mut input = q.prompt.clone();
    input.extend_from_slice(&q.reply);
    let pubs = Publics { input: &input, reply: &q.reply };
    let (circuit, id) = match tpl {
        Template::Gpt2(s) => (model(s, dims).circuit, s.id()),
        Template::Rotary(s) => (rotary::model(s, dims).circuit, s.id()),
    };
    start(&mut t, &id, &dims, piece as u32, &q.prompt, &q.reply, &h, &r, &c);
    if stop == Stage::Claim {
        return None;
    }
    if verify_circuit(&circuit, &pubs, piece as u32, &mut t, &mut hp, &mut rd, &r, &c, stop) {
        Some(Verified { claim: claim_bytes.to_vec(), c, desc: h })
    } else {
        None
    }
}
