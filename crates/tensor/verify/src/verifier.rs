//! The verifier of the first slice's tensor proof, step by step as the proof is laid out.
//!
//! | Stage | What the verifier does |
//! |---|---|
//! | 1, the claim | reads the header (version, `log_t`, `log_e`, the number of queries, `FC_K`) and the request's root `C`; the transcript takes SHA-256 of [`ID`], the sizes, `FC_K`, `R` and `C`, in that order, before any challenge |
//! | 2, the lookup argument | the fractional sums of LogUp (Haböck), checked by GKR (Papini and Haböck), in one tree over every lookup and every table (Q35; `layout::lookup_layout`): its root, which must balance, then a sumcheck of degree 3 a layer; then the 14 segments of domain `U` and the linear domains at their points, which give the tree's leaves at the point the last layer leaves |
//! | 3, the zero-check | one sumcheck of degree 5 over domain `U` at the point where the lookup argument left `U`'s leaves: the relations C1 to C7 and the 14 leaves of `U`, combined |
//! | 4, the matrix product | Thaler's sumcheck, 10 rounds of degree 2: the claimed `Y` at the zero-check's point becomes a claim on the activations and one on `FC_W` |
//! | 5, the batching | every claim on a commitment reduced to one point, one sumcheck of degree 2 a commitment |
//! | 6, 7, the openings | the request's, then `R`'s: one opening of the BaseFold kind each (Zeilberger, Chen and Fisch), 203 queries |
//!
//! A failed check is a panic (D-010) whose message names the check. The verifier runs to a given stage
//! only for the measurement of its gas, stage by stage ([`Stage`]); a run that stops early returns
//! nothing, so it can never be read as a verification.
//!
//! **No security claim.** Nothing here is claimed to be sound; the transcript, the hashes and the
//! number of queries are not claimed to give any level of security (docs/07-stage4-build-b.md).
use alloc::vec;
use alloc::vec::Vec;
use sha2::{Digest as _, Sha256};

use crate::field::{inner_base, root_of_unity, Gl, Gl2};
use crate::layout::*;
use crate::reader::Reader;
use crate::relations::{self, UPoint, RELATIONS, TERMS};
use crate::sponge::{compress, leaf_of_pair, leaf_of_row, root_of_path, Digest, Perm16, Sponge};
use crate::sumcheck::{round, rounds};
use crate::tables::{eq, eq_bits, eq_high, index_at, range_table_at, shift_table_at};

/// How far the verifier runs.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Stage {
    Claim = 1,
    Lookups = 2,
    ZeroCheck = 3,
    Product = 4,
    Batching = 5,
    OpenRequest = 6,
    Full = 7,
}

impl Stage {
    pub fn from_u32(v: u32) -> Stage {
        match v {
            1 => Stage::Claim,
            2 => Stage::Lookups,
            3 => Stage::ZeroCheck,
            4 => Stage::Product,
            5 => Stage::Batching,
            6 => Stage::OpenRequest,
            7 => Stage::Full,
            _ => panic!("no stage {v}"),
        }
    }
}

/// What a verified proof states: the two roots, which the guest commits as its public values.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Verified {
    pub r: Digest,
    pub c: Digest,
    pub log_t: u32,
    pub log_e: u32,
}

pub const VERSION_MSG: &str = "proof reader: the proof's version is not 2";
pub const SIZES_MSG: &str = "proof reader: the proof's sizes are out of range";
pub const QUERIES_MSG: &str = "proof reader: the proof does not have the parameters' number of queries";
pub const K_MSG: &str = "the claim: FC_K is not between 31 and 62";
pub const DENOMINATOR_MSG: &str = "lookup argument: a denominator is zero";
pub const BALANCE_MSG: &str = "lookup argument: the lookups and the tables do not balance";
pub const GKR_ROUND_MSG: &str = "lookup argument: a round does not sum to its claim";
pub const GKR_LAYER_MSG: &str = "lookup argument: a layer does not match its claim";
pub const LEAF_MSG: &str = "lookup argument: a leaf does not match the committed values";
pub const ZERO_ROUND_MSG: &str = "zero-check: a round does not sum to its claim";
pub const ZERO_MSG: &str = "zero-check: the relations do not hold at the point";
pub const PRODUCT_ROUND_MSG: &str = "matrix product: a round does not sum to its claim";
pub const PRODUCT_MSG: &str = "matrix product: the last round is not the product of the two claims";

/// The messages of one commitment's batching and opening.
pub struct CommitmentMsgs {
    pub batch_round: &'static str,
    pub batch: &'static str,
    pub round: &'static str,
    pub last: &'static str,
    pub row_path: &'static str,
    pub pair_path: &'static str,
    pub fold: &'static str,
    pub last_fold: &'static str,
}

pub const REQUEST_MSGS: CommitmentMsgs = CommitmentMsgs {
    batch_round: "batching of the request: a round does not sum to its claim",
    batch: "batching of the request: the claims do not match the committed value",
    round: "opening of the request: a round of its sumcheck does not sum to its claim",
    last: "opening of the request: the folded constant does not match its sumcheck",
    row_path: "opening of the request: a row's path does not lead to the root",
    pair_path: "opening of the request: a folded pair's path does not lead to its root",
    fold: "opening of the request: a query's fold does not match the next layer",
    last_fold: "opening of the request: a query's last fold is not the folded constant",
};

pub const WEIGHTS_MSGS: CommitmentMsgs = CommitmentMsgs {
    batch_round: "batching of R: a round does not sum to its claim",
    batch: "batching of R: the claims do not match the committed value",
    round: "opening of R: a round of its sumcheck does not sum to its claim",
    last: "opening of R: the folded constant does not match its sumcheck",
    row_path: "opening of R: a row's path does not lead to the root",
    pair_path: "opening of R: a folded pair's path does not lead to its root",
    fold: "opening of R: a query's fold does not match the next layer",
    last_fold: "opening of R: a query's last fold is not the folded constant",
};

/// A claim on a commitment: the segment (log2 of its length, offset), the point, the value.
#[derive(Clone, Debug)]
pub struct Claim {
    pub log: u32,
    pub offset: usize,
    pub point: Vec<Gl2>,
    pub value: Gl2,
}

/// The transcript's start: SHA-256 of the identifier, the sizes, `FC_K`, `R` and `C`.
pub fn start<P: Perm16>(t: &mut Sponge<P>, log_t: u32, log_e: u32, k: u32, r: &Digest, c: &Digest) {
    let id: [u8; 32] = Sha256::digest(ID).into();
    for pair in id.chunks_exact(2) {
        t.limb(u16::from_le_bytes([pair[0], pair[1]]) as u32);
    }
    t.int(log_t as u64);
    t.int(log_e as u64);
    t.int(k as u64);
    t.words(r);
    t.words(c);
}

/// The tag of a table: a lookup into table `T` and the rows of `T` have `T` times `eps` taken from their
/// denominators, so that the one tree's sum can balance only where each table balances with its own
/// lookups (Q35). The table of ranges, `T` = 0, has none.
pub fn tag(eps: Gl2, table: Table) -> Gl2 {
    eps.mul_base(Gl(table as u64))
}

/// The lookup argument's tree of 2^`n` leaves, checked by GKR: its root, whose numerator must be zero, then
/// a sumcheck of degree 3 a layer. Returns the claimed numerator and denominator of the leaves at the point
/// it returns.
pub fn gkr<P: Perm16>(t: &mut Sponge<P>, rd: &mut Reader, n: u32) -> (Gl2, Gl2, Vec<Gl2>) {
    let (mut p, mut q) = (rd.gl2(), rd.gl2());
    t.gl2(p);
    t.gl2(q);
    // The sum of every leaf's fraction, p / q: zero when every lookup is paid for by a row of its table.
    assert!(!q.is_zero(), "{}", DENOMINATOR_MSG);
    assert!(p.is_zero(), "{}", BALANCE_MSG);
    let mut r: Vec<Gl2> = Vec::new();
    for k in 0..n {
        let lambda = t.challenge();
        let claim = p.add(lambda.mul(q));
        let (last, rho) = rounds(claim, 3, k as usize, rd, t, GKR_ROUND_MSG);
        let v = [rd.gl2(), rd.gl2(), rd.gl2(), rd.gl2()];
        t.gl2s(&v);
        let [p0, p1, q0, q1] = v;
        let mut expected = p0.mul(q1).add(p1.mul(q0)).add(lambda.mul(q0.mul(q1)));
        if k > 0 {
            expected = expected.mul(eq(&r, &rho));
        }
        assert!(last == expected, "{}", GKR_LAYER_MSG);
        let beta = t.challenge();
        p = p0.add(beta.mul(p1.sub(p0)));
        q = q0.add(beta.mul(q1.sub(q0)));
        r = rho;
        r.push(beta);
    }
    (p, q, r)
}

/// One commitment's claims reduced to one point by a sumcheck of degree 2 over its `n` variables.
/// Returns the point and the committed vector's value there.
pub fn batch<P: Perm16>(
    t: &mut Sponge<P>,
    rd: &mut Reader,
    claims: &[Claim],
    n: u32,
    msgs: &CommitmentMsgs,
) -> (Vec<Gl2>, Gl2) {
    let lambda = t.challenge();
    let mut claim = Gl2::ZERO;
    let mut pw = Gl2::ONE;
    for c in claims {
        claim = claim.add(pw.mul(c.value));
        pw = pw.mul(lambda);
    }
    let (last, rho) = rounds(claim, 2, n as usize, rd, t, msgs.batch_round);
    let y = rd.gl2();
    t.gl2(y);
    // W(rho) = sum_k lambda^k eq(r_k, rho_low) eq(segment's place, rho_high). Claims at one point share
    // their first factor. The second is one a segment, in the order of their places, each sharing its
    // product over the high variables with the segment before it (Q35's weaker half).
    let mut segs: Vec<(u32, usize)> = claims.iter().map(|c| (c.log, c.offset)).collect();
    segs.sort_unstable_by_key(|s| s.1);
    segs.dedup();
    let high = eq_high(&segs, &rho);
    let mut w = Gl2::ZERO;
    let mut pw = Gl2::ONE;
    let mut cached: Option<(usize, Gl2)> = None;
    for (k, c) in claims.iter().enumerate() {
        let m = c.log as usize;
        let low = match cached {
            Some((j, v)) if claims[j].point == c.point => v,
            _ => eq(&c.point, &rho[..m]),
        };
        cached = Some((k, low));
        let at = segs.binary_search_by_key(&c.offset, |s| s.1).expect("a claim's segment");
        w = w.add(pw.mul(low).mul(high[at]));
        pw = pw.mul(lambda);
    }
    assert!(last == y.mul(w), "{}", msgs.batch);
    (rho, y)
}

/// One opening of the BaseFold kind of the committed vector at `point` (n coordinates), with value
/// `value`: columns of 2^h, `cols` of them, combined at the point's high coordinates.
#[allow(clippy::too_many_arguments)]
pub fn open<P: Perm16>(
    t: &mut Sponge<P>,
    hp: &mut P,
    rd: &mut Reader,
    root: &Digest,
    h: u32,
    cols: usize,
    point: &[Gl2],
    value: Gl2,
    msgs: &CommitmentMsgs,
) {
    let (low, high) = point.split_at(h as usize);
    let coeff: Vec<Gl2> = (0..cols).map(|c| eq_bits(c, high)).collect();
    let mut claim = value;
    let mut rs = Vec::with_capacity(h as usize);
    let mut roots = vec![*root];
    for k in 0..h {
        let (c, r) = round(claim, 2, rd, t, msgs.round);
        claim = c;
        rs.push(r);
        if k + 1 < h {
            let d = rd.digest();
            t.words(&d);
            roots.push(d);
        }
    }
    let constant = rd.gl2();
    t.gl2(constant);
    assert!(claim == constant.mul(eq(low, &rs)), "{}", msgs.last);
    let indices = t.indices(QUERIES, h);
    // The domain of the codeword has 2^(h+1) points; the inverses of its generator's powers 2^i.
    let w_inv = root_of_unity(h + 1).inverse();
    let mut pows = Vec::with_capacity(h as usize);
    let mut x = w_inv;
    for _ in 0..h {
        pows.push(x);
        x = x.mul(x);
    }
    let size = 1usize << (h + 1);
    let mut siblings: Vec<Digest> = Vec::with_capacity(h as usize);
    for &j in &indices {
        let row_a = rd.row(cols);
        let row_b = rd.row(cols);
        siblings.clear();
        for _ in 0..h {
            siblings.push(rd.digest());
        }
        let la = leaf_of_row(hp, gl_slice(row_a));
        let lb = leaf_of_row(hp, gl_slice(row_b));
        let parent = compress(hp, &la, &lb);
        assert!(root_of_path(hp, parent, j, &siblings) == roots[0], "{}", msgs.row_path);
        // Each row's combination as one wide sum, reduced once a component (Q34).
        let a = inner_base(coeff.iter().copied().zip(gl_slice(row_a).iter().copied()));
        let b = inner_base(coeff.iter().copied().zip(gl_slice(row_b).iter().copied()));
        let mut y = Gl::ONE;
        for (i, pw) in pows.iter().enumerate() {
            if j >> i & 1 == 1 {
                y = y.mul(*pw);
            }
        }
        let mut v = fold(a, b, rs[0], y);
        let mut pos = j as usize;
        for k in 1..h as usize {
            let half = size >> (k + 1);
            let second = pos >= half;
            let jk = if second { pos - half } else { pos };
            let pa = rd.gl2();
            let pb = rd.gl2();
            siblings.clear();
            for _ in 0..(h as usize - k) {
                siblings.push(rd.digest());
            }
            let leaf = leaf_of_pair(hp, pa, pb);
            assert!(root_of_path(hp, leaf, jk as u32, &siblings) == roots[k], "{}", msgs.pair_path);
            assert!((if second { pb } else { pa }) == v, "{}", msgs.fold);
            y = y.mul(y);
            if second {
                y = y.neg();
            }
            v = fold(pa, pb, rs[k], y);
            pos = jk;
        }
        assert!(v == constant, "{}", msgs.last_fold);
    }
}

/// A pair `(a, b)` of a codeword at the points `x` and `-x`, `y = 1/x`, folded with `r`:
/// `(a + b)/2 + r (a - b) y / 2`.
#[inline(always)]
pub fn fold(a: Gl2, b: Gl2, r: Gl2, y: Gl) -> Gl2 {
    a.add(b).add(r.mul_base(y).mul(a.sub(b))).half()
}

#[inline(always)]
fn gl_slice(words: &[u64]) -> &[Gl] {
    // SAFETY: `Gl` is a `repr(transparent)`-like single-field struct over `u64`, and every word was
    // checked to be below g by the reader.
    unsafe { core::slice::from_raw_parts(words.as_ptr() as *const Gl, words.len()) }
}

/// The values the zero-check claims at its last point, read in this order.
fn read_upoint(rd: &mut Reader) -> UPoint {
    let mut x = UPoint::default();
    for v in x.u.iter_mut() {
        *v = rd.gl2();
    }
    x.y = rd.gl2();
    x.m = rd.gl2();
    x.b = rd.gl2();
    for v in x.p.iter_mut() {
        *v = rd.gl2();
    }
    x
}

fn absorb_upoint<P: Perm16>(t: &mut Sponge<P>, x: &UPoint) {
    t.gl2s(&x.u);
    t.gl2(x.y);
    t.gl2(x.m);
    t.gl2(x.b);
    t.gl2s(&x.p);
}

/// Verifies a proof against the claim's `R`, to the stage given. Returns the roots for a full run.
pub fn verify<P: Perm16 + Default>(r_claim: &Digest, words: &[u64], tail: usize, stop: Stage) -> Option<Verified> {
    let mut rd = Reader::new(words, tail);
    let mut t = Sponge::new(P::default());
    let mut hp = P::default();

    // 1. The claim.
    assert!(rd.u64() == VERSION, "{}", VERSION_MSG);
    let log_t = rd.u64();
    let log_e = rd.u64();
    assert!(log_t <= MAX_LOG_T as u64 && log_e <= MAX_LOG_E as u64, "{}", SIZES_MSG);
    let (log_t, log_e) = (log_t as u32, log_e as u32);
    assert!(rd.u64() == QUERIES as u64, "{}", QUERIES_MSG);
    let k = rd.u64();
    assert!((K_MIN as u64..=K_MAX as u64).contains(&k), "{}", K_MSG);
    let k = k as u32;
    let c_root = rd.digest();
    start(&mut t, log_t, log_e, k, r_claim, &c_root);
    let gamma = t.challenge();
    let delta = t.challenge();
    let eps = t.challenge();
    if stop == Stage::Claim {
        return None;
    }

    // 2. The lookup argument: one tree over every lookup and every table.
    let lay = lookup_layout(log_t, log_e);
    let (tree_p, tree_q, z) = gkr(&mut t, &mut rd, lay.n);
    // A segment of 2^m leaves is at the low m variables of the tree's point.
    let pre = |m: u32| z[..m as usize].to_vec();
    let (z_u, z_a, z_p, z_e) = (pre(log_t + F_LOG), pre(log_t + D_LOG), pre(log_t), pre(log_e));
    let (z_r, z_g, z_s) = (pre(RANGE_LOG), pre(N_GELU_LOG), pre(SHIFT_LOG));
    // Domain U's 14 segments at their point, without their tags: the claims the zero-check takes over.
    let mut u_leaves = [(Gl2::ZERO, Gl2::ZERO); U_INSTANCES];
    for v in u_leaves.iter_mut() {
        *v = (rd.gl2(), rd.gl2());
    }
    // The linear domains' values at their points.
    let a_z = rd.gl2();
    let mut p_z = [Gl2::ZERO; p::COLUMNS];
    for v in p_z.iter_mut() {
        *v = rd.gl2();
    }
    let mut e_z = [Gl2::ZERO; e::COLUMNS];
    for v in e_z.iter_mut() {
        *v = rd.gl2();
    }
    let (count_range, count_gelu, gelu_z, count_shift) = (rd.gl2(), rd.gl2(), rd.gl2(), rd.gl2());
    for (pl, ql) in &u_leaves {
        t.gl2(*pl);
        t.gl2(*ql);
    }
    t.gl2(a_z);
    t.gl2s(&p_z);
    t.gl2s(&e_z);
    t.gl2s(&[count_range, count_gelu, gelu_z, count_shift]);
    let minus_one = Gl2::ONE.neg();
    let small = |v: u64| Gl2::from_base(Gl(v));
    let tuple = |w: Gl2, v: Gl2| gamma.sub(w.add(delta.mul(v)));
    // The tree's leaves at z: each segment's at the low variables of z, times the factor of its place over
    // the high ones, with its table's tag; the padding's numerators are 0 and its denominators 1.
    let places: Vec<(u32, usize)> = lay.segs.iter().map(|&(_, log, off)| (log, off)).collect();
    let high = eq_high(&places, &z);
    let (mut sum_p, mut sum_q, mut covered) = (Gl2::ZERO, Gl2::ZERO, Gl2::ZERO);
    let mut next_u = 0;
    for (g, &(inst, _, _)) in lay.segs.iter().enumerate() {
        let (pl, ql) = match inst {
            // Domain U's segments come in the order of the instances (layout.rs, its test).
            Inst::URange(_) | Inst::UClampExc | Inst::UGelu | Inst::UBranchExc => {
                next_u += 1;
                u_leaves[next_u - 1]
            }
            Inst::ARange(0) => (minus_one, tuple(small(15), a_z)),
            Inst::ARange(_) => (minus_one, tuple(small(15), small(2 * ACT_MAX as u64).sub(a_z))),
            Inst::PShift => {
                let mut acc = Gl2::ZERO;
                let mut d = Gl2::ONE;
                for v in &p_z {
                    acc = acc.add(d.mul(*v));
                    d = d.mul(delta);
                }
                (minus_one, gamma.sub(acc))
            }
            Inst::ERange(c) => (minus_one, tuple(small(E_WIDTHS[c]), e_z[c])),
            Inst::ExcTable => {
                let value = e_z[0]
                    .add(e_z[1].mul_base(Gl(1 << 16)))
                    .add(e_z[2].mul_base(Gl(1 << 32)))
                    .add(e_z[3].mul_base(Gl(1 << 48)));
                (e_z[e::COUNT], gamma.sub(value))
            }
            Inst::RangeTable => {
                let (w, v) = range_table_at(&z_r);
                (count_range, tuple(w, v))
            }
            Inst::GeluTable => (count_gelu, tuple(index_at(&z_g), gelu_z)),
            Inst::ShiftTable => (count_shift, gamma.sub(shift_table_at(&z_s, k, delta))),
        };
        let ql = match inst.table() {
            Table::Range => ql,
            table => ql.sub(tag(eps, table)),
        };
        sum_p = sum_p.add(high[g].mul(pl));
        sum_q = sum_q.add(high[g].mul(ql));
        covered = covered.add(high[g]);
    }
    sum_q = sum_q.add(Gl2::ONE.sub(covered));
    assert!(sum_p == tree_p && sum_q == tree_q, "{}", LEAF_MSG);
    if stop == Stage::Lookups {
        return None;
    }

    // 3. The zero-check over domain U, with U's leaves.
    let mu = t.challenge();
    let mut coeff = [Gl2::ZERO; TERMS];
    let mut pw = Gl2::ONE;
    for c in coeff.iter_mut() {
        *c = pw;
        pw = pw.mul(mu);
    }
    let mut claim = Gl2::ZERO;
    for (j, (pl, ql)) in u_leaves.iter().enumerate() {
        claim = claim.add(coeff[RELATIONS + 2 * j].mul(*pl)).add(coeff[RELATIONS + 2 * j + 1].mul(*ql));
    }
    let n_u = (log_t + F_LOG) as usize;
    let (last, rho_u) = rounds(claim, 5, n_u, &mut rd, &mut t, ZERO_ROUND_MSG);
    let x = read_upoint(&mut rd);
    absorb_upoint(&mut t, &x);
    let at = relations::combined(&x, gamma, delta, &coeff);
    assert!(last == eq(&z_u, &rho_u).mul(at), "{}", ZERO_MSG);
    let rho_i = &rho_u[..F_LOG as usize];
    let rho_t = &rho_u[F_LOG as usize..];
    if stop == Stage::ZeroCheck {
        return None;
    }

    // 4. The matrix product: Y(rho_t, rho_i) = sum_j a(rho_t, j) W(rho_i, j).
    let (last, rho_j) = rounds(x.y, 2, D_LOG as usize, &mut rd, &mut t, PRODUCT_ROUND_MSG);
    let a_star = rd.gl2();
    let w_star = rd.gl2();
    t.gl2(a_star);
    t.gl2(w_star);
    assert!(last == a_star.mul(w_star), "{}", PRODUCT_MSG);
    if stop == Stage::Product {
        return None;
    }

    // 5. The claims on the two commitments, each batched to one point.
    let lay = request_layout(log_t, log_e);
    let seg = |s: Seg, point: Vec<Gl2>, value: Gl2| {
        let (log, offset) = lay.find(s);
        Claim { log, offset, point, value }
    };
    let mut claims_c: Vec<Claim> = Vec::new();
    for c in 0..u::COLUMNS {
        claims_c.push(seg(Seg::U(c), rho_u.clone(), x.u[c]));
    }
    for c in 1..p::COLUMNS {
        claims_c.push(seg(Seg::P(c), rho_t.to_vec(), x.p[c - 1]));
    }
    for c in 0..p::COLUMNS {
        claims_c.push(seg(Seg::P(c), z_p.clone(), p_z[c]));
    }
    claims_c.push(seg(Seg::A, z_a.clone(), a_z));
    let mut a_point = rho_j.clone();
    a_point.extend_from_slice(rho_t);
    claims_c.push(seg(Seg::A, a_point, a_star.add(small(ACT_MAX as u64))));
    for c in 0..e::COLUMNS {
        claims_c.push(seg(Seg::E(c), z_e.clone(), e_z[c]));
    }
    claims_c.push(seg(Seg::CountRange, z_r.clone(), count_range));
    claims_c.push(seg(Seg::CountGelu, z_g.clone(), count_gelu));
    claims_c.push(seg(Seg::CountShift, z_s.clone(), count_shift));

    let wl = weights_layout();
    let wseg = |s: WSeg, point: Vec<Gl2>, value: Gl2| {
        let (log, offset) = wl.find(s);
        Claim { log, offset, point, value }
    };
    let mut w_point = rho_j.clone();
    w_point.extend_from_slice(rho_i);
    let claims_r = vec![
        wseg(WSeg::W, w_point, w_star),
        wseg(WSeg::M, rho_i.to_vec(), x.m),
        wseg(WSeg::B, rho_i.to_vec(), x.b),
        wseg(WSeg::Gelu, z_g.clone(), gelu_z),
        wseg(WSeg::K, Vec::new(), small(k as u64)),
    ];
    let (rho_c, y_c) = batch(&mut t, &mut rd, &claims_c, lay.n, &REQUEST_MSGS);
    let (rho_r, y_r) = batch(&mut t, &mut rd, &claims_r, wl.n, &WEIGHTS_MSGS);
    if stop == Stage::Batching {
        return None;
    }

    // 6, 7. The openings.
    open(&mut t, &mut hp, &mut rd, &c_root, lay.h, lay.cols, &rho_c, y_c, &REQUEST_MSGS);
    if stop == Stage::OpenRequest {
        return None;
    }
    open(&mut t, &mut hp, &mut rd, r_claim, wl.h, wl.cols, &rho_r, y_r, &WEIGHTS_MSGS);
    rd.finish();
    Some(Verified {
        r: *r_claim,
        c: c_root,
        log_t,
        log_e,
    })
}
