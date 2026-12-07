// What the prover's sumchecks compute at one pair of positions (crates/tensor/prove/src/prover.rs and
// poly.rs), and the relations of the first slice's domain U (crates/tensor/verify/src/relations.rs). Each
// function takes the pair (2m, 2m + 1): every sumcheck binds the lowest variable first.
#pragma once

#include "field.cuh"

namespace zk {

// poly.rs, fold: v[2m] + r (v[2m + 1] - v[2m]).
ZK_HD Gl2 fold_at(const Gl2* v, u64 m, Gl2 r) {
    Gl2 a = v[2 * m], b = v[2 * m + 1];
    return e_add(a, e_mul(r, e_sub(b, a)));
}

// poly.rs, fold_base.
ZK_HD Gl2 fold_base_at(const u64* v, u64 m, Gl2 r) {
    u64 a = v[2 * m], b = v[2 * m + 1];
    return e_add(e_base(a), e_mul_base(r, gsub(b, a)));
}

// poly.rs, eq_table: the step of one variable, for entry x below `half`.
ZK_HD void eq_step(Gl2* t, u64 x, u64 half, Gl2 z) {
    Gl2 v = e_mul(t[x], z);
    t[x + half] = v;
    t[x] = e_sub(t[x], v);
}

// prover.rs, up: entry y of the layer above, from entries y and y + half of the numerators p and the
// denominators q.
ZK_HD void up_at(const Gl2* p, const Gl2* q, u64 half, u64 y, Gl2* pout, Gl2* qout) {
    pout[y] = e_add(e_mul(p[y], q[y + half]), e_mul(p[y + half], q[y]));
    qout[y] = e_mul(q[y], q[y + half]);
}

// prover.rs, gkr: a pair of a layer's round, out[x] for x = 0 to 3, over `instances` instances, each
// four arrays (P0, P1, Q0, Q1) in `arrs`, with the coefficients `lp` (two an instance).
ZK_HD void gkr_pair(const Gl2* eqt, const Gl2* const* arrs, const Gl2* lp, u32 instances, u64 m, Gl2 out[4]) {
    Gl2 inner[4] = {e_zero(), e_zero(), e_zero(), e_zero()};
    for (u32 a = 0; a < instances; a++) {
        const Gl2 *P0 = arrs[4 * a], *P1 = arrs[4 * a + 1], *Q0 = arrs[4 * a + 2], *Q1 = arrs[4 * a + 3];
        Gl2 p0 = P0[2 * m], p1 = P1[2 * m], q0 = Q0[2 * m], q1 = Q1[2 * m];
        Gl2 dp0 = e_sub(P0[2 * m + 1], p0), dp1 = e_sub(P1[2 * m + 1], p1);
        Gl2 dq0 = e_sub(Q0[2 * m + 1], q0), dq1 = e_sub(Q1[2 * m + 1], q1);
        for (int x = 0; x < 4; x++) {
            if (x > 0) {
                p0 = e_add(p0, dp0);
                p1 = e_add(p1, dp1);
                q0 = e_add(q0, dq0);
                q1 = e_add(q1, dq1);
            }
            Gl2 num = e_add(e_mul(p0, q1), e_mul(p1, q0));
            inner[x] = e_add(e_add(inner[x], e_mul(lp[2 * a], num)), e_mul(lp[2 * a + 1], e_mul(q0, q1)));
        }
    }
    Gl2 e = eqt[2 * m], de = e_sub(eqt[2 * m + 1], e);
    for (int x = 0; x < 4; x++) {
        if (x > 0) e = e_add(e, de);
        out[x] = e_mul(e, inner[x]);
    }
}

// The first slice's domain U (crates/tensor/verify/src/layout.rs and relations.rs).
constexpr int U_COLUMNS = 13;
constexpr int ROW_VALUES = 12;
constexpr int RELATIONS = 7;
constexpr int U_INSTANCES = 14;
constexpr int TERMS = RELATIONS + 2 * U_INSTANCES;
constexpr u32 F_LOG = 12;
constexpr u64 HALF_GELU = 8192;
namespace ucol {
constexpr int LO = 0, HI = 1, C2 = 2, C3 = 3, C4 = 4, E0 = 5, E1 = 6, D0 = 7, D1 = 8, FLAG = 9, BRANCH = 10,
              O0 = 11, O1 = 12;
}

struct UPoint {
    Gl2 u[U_COLUMNS];
    Gl2 y, m, b;
    Gl2 p[ROW_VALUES];  // alpha (5), beta (3), half, off, w0, w1
};

// relations.rs, combined: sum_k coefficient_k term_k, the terms of relations.rs, terms, in its order.
ZK_HD Gl2 combined(const UPoint& x, Gl2 gamma, Gl2 delta, const Gl2* coeff) {
    using namespace ucol;
    const Gl2* uu = x.u;
    const Gl2 *alpha = &x.p[0], *beta = &x.p[5];
    Gl2 half = x.p[8], off = x.p[9], w0 = x.p[10], w1 = x.p[11];
    Gl2 two16 = e_base(1ull << 16);
    Gl2 z = e_add(e_add(e_add(e_add(e_mul(alpha[0], uu[LO]), e_mul(alpha[1], uu[HI])), e_mul(alpha[2], uu[C2])),
                        e_mul(alpha[3], uu[C3])),
                  e_mul(alpha[4], uu[C4]));
    Gl2 h = e_add(e_add(e_add(uu[HI], e_mul(beta[0], uu[C2])), e_mul(beta[1], uu[C3])), e_mul(beta[2], uu[C4]));
    Gl2 v = e_add(e_sub(h, off), x.b);
    Gl2 e = e_add(uu[E0], e_mul(two16, uu[E1]));
    Gl2 d = e_add(uu[D0], e_mul(two16, uu[D1]));
    Gl2 g = e_sub(e, e_base(1ull << 24));
    Gl2 o = e_sub(e_add(uu[O0], e_mul(two16, uu[O1])), e_base(1ull << 31));
    Gl2 f = uu[FLAG], b = uu[BRANCH];
    Gl2 f2 = e_mul(f, f), b2 = e_mul(b, b);

    Gl2 acc = e_zero();
    auto term = [&](int k, Gl2 t) { acc = e_add(acc, e_mul(coeff[k], t)); };
    term(0, e_sub(e_sub(e_sub(z, e_mul(x.y, x.m)), half), e_base(1ull << 63)));
    term(1, e_sub(e_add(e, d), e_base(1ull << 25)));
    term(2, e_sub(e_mul(f2, f), f));
    term(3, e_sub(e_sub(g, e_mul(e_sub(e_one(), f2), v)), e_mul(f, e_base(1ull << 24))));
    term(4, e_sub(e_mul(b2, b), b));
    term(5, e_mul(e_add(b2, b), e_sub(o, e_mul(g, e_base(64)))));
    term(6, e_mul(e_sub(b2, b), o));
    const int ranges[11] = {LO, HI, C2, C3, C4, E0, E1, D0, D1, O0, O1};
    Gl2 minus_one = e_neg(e_one());
    for (int k = 0; k < 11; k++) {
        int col = ranges[k];
        Gl2 w = col == LO ? w0 : (col == HI ? w1 : e_base(16));
        term(RELATIONS + 2 * k, minus_one);
        term(RELATIONS + 2 * k + 1, e_sub(gamma, e_add(w, e_mul(delta, uu[col]))));
    }
    const int k = RELATIONS + 2 * 11;
    term(k, e_neg(f2));
    term(k + 1, e_sub(gamma, e_sub(e_mul(f, v), e_base(1ull << 24))));
    term(k + 2, e_neg(e_sub(e_one(), b2)));
    term(k + 3, e_sub(gamma, e_add(e_add(g, e_base(HALF_GELU)), e_mul(delta, o))));
    term(k + 4, e_neg(b2));
    Gl2 branch_exc = e_sub(e_sub(e_mul(b, g), e_base(HALF_GELU)), e_mul_base(e_sub(b2, b), INV2));
    term(k + 5, e_sub(gamma, branch_exc));
    return acc;
}

// The arrays of the zero-check at round j (prover.rs, zero_check): the 13 columns of U, Y and the table of
// the equality polynomial, 2^(n - j) entries each; M and B, over the hidden units, 2^(F_LOG - j) entries
// before round F_LOG and one after; the row's 12 values, 2^(n - F_LOG) entries before round F_LOG and
// 2^(n - j) after.
struct ZeroArrays {
    const Gl2* u[U_COLUMNS];
    const Gl2* y;
    const Gl2* eq;
    const Gl2* m;
    const Gl2* b;
    const Gl2* p[ROW_VALUES];
};

// prover.rs, zero_check: a pair of round j, out[x] for x = 0 to 5.
ZK_HD void zero_pair(const ZeroArrays& A, u32 j, u64 mm, Gl2 gamma, Gl2 delta, const Gl2* coeff, Gl2 out[6]) {
    const u64 i0 = 2 * mm, i1 = i0 + 1;
    UPoint cur, d;
    for (int c = 0; c < U_COLUMNS; c++) {
        cur.u[c] = A.u[c][i0];
        d.u[c] = e_sub(A.u[c][i1], cur.u[c]);
    }
    cur.y = A.y[i0];
    d.y = e_sub(A.y[i1], cur.y);
    if (j < F_LOG) {
        u32 ib = F_LOG - j;
        u64 mi = i0 & ((1ull << ib) - 1), pi = i0 >> ib;
        cur.m = A.m[mi];
        d.m = e_sub(A.m[mi + 1], cur.m);
        cur.b = A.b[mi];
        d.b = e_sub(A.b[mi + 1], cur.b);
        for (int c = 0; c < ROW_VALUES; c++) {
            cur.p[c] = A.p[c][pi];
            d.p[c] = e_zero();
        }
    } else {
        cur.m = A.m[0];
        d.m = e_zero();
        cur.b = A.b[0];
        d.b = e_zero();
        for (int c = 0; c < ROW_VALUES; c++) {
            cur.p[c] = A.p[c][i0];
            d.p[c] = e_sub(A.p[c][i1], cur.p[c]);
        }
    }
    Gl2 e = A.eq[i0], de = e_sub(A.eq[i1], e);
    for (int x = 0; x < 6; x++) {
        if (x > 0) {
            e = e_add(e, de);
            for (int c = 0; c < U_COLUMNS; c++) cur.u[c] = e_add(cur.u[c], d.u[c]);
            cur.y = e_add(cur.y, d.y);
            cur.m = e_add(cur.m, d.m);
            cur.b = e_add(cur.b, d.b);
            for (int c = 0; c < ROW_VALUES; c++) cur.p[c] = e_add(cur.p[c], d.p[c]);
        }
        out[x] = e_mul(e, combined(cur, gamma, delta, coeff));
    }
}

// prover.rs, batch and open: a pair of a round of degree 2, out[x] = a(x) b(x) for x = 0 to 2.
ZK_HD void product_pair(const Gl2* a, const Gl2* b, u64 m, Gl2 out[3]) {
    Gl2 x = a[2 * m], y = b[2 * m];
    Gl2 dx = e_sub(a[2 * m + 1], x), dy = e_sub(b[2 * m + 1], y);
    out[0] = e_mul(x, y);
    x = e_add(x, dx);
    y = e_add(y, dy);
    out[1] = e_mul(x, y);
    x = e_add(x, dx);
    y = e_add(y, dy);
    out[2] = e_mul(x, y);
}

// The batching's first round, on the committed vector of the base field.
ZK_HD void product_pair_base(const u64* a, const Gl2* b, u64 m, Gl2 out[3]) {
    Gl2 x = e_base(a[2 * m]), y = b[2 * m];
    Gl2 dx = e_sub(e_base(a[2 * m + 1]), x), dy = e_sub(b[2 * m + 1], y);
    out[0] = e_mul(x, y);
    x = e_add(x, dx);
    y = e_add(y, dy);
    out[1] = e_mul(x, y);
    x = e_add(x, dx);
    y = e_add(y, dy);
    out[2] = e_mul(x, y);
}

// verifier.rs, fold: the pair (a, b) of a codeword at x and -x, y = 1/x, folded with r.
ZK_HD Gl2 fold_pair(Gl2 a, Gl2 b, Gl2 r, u64 y) {
    return e_half(e_add(e_add(a, b), e_mul(e_mul_base(r, y), e_sub(a, b))));
}

// prover.rs, open: position j of the combination of `cols` columns of `size` elements (column c at
// c * size), with coefficient coeff[c].
ZK_HD Gl2 combine_at(const u64* cw, u64 size, u32 cols, const Gl2* coeff, u64 j) {
    Gl2 acc = e_zero();
    for (u32 c = 0; c < cols; c++) acc = e_add(acc, e_mul_base(coeff[c], cw[c * size + j]));
    return acc;
}

}  // namespace zk
