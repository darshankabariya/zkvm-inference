// The host's whole passes, made of the functions the card's kernels call: the trees of rows and of pairs,
// the rounds of the zero-check, of a layer of the lookup argument and of the batching, the combination and
// the folds of an opening. ffi/host.cpp gives them to the tests of tests/agree.rs, which compare them with
// the prover; cuda/bench.cu compares its kernels with them (`check`).
#pragma once

#include <cstring>
#include <vector>

#include "encode.cuh"
#include "merkle.cuh"
#include "rounds.cuh"

namespace zk {

typedef std::vector<Gl2> Vec2;

// merkle.rs, Tree::new: the root of a tree over 2^k leaves (k >= 0).
template <class P>
inline void tree_root_host(const P& perm, std::vector<u32> level, u32 root[8]) {
    while (level.size() > 8) {
        std::vector<u32> next(level.size() / 2);
        for (size_t i = 0; i < next.size() / 8; i++) compress(perm, &level[16 * i], &level[16 * i + 8], &next[8 * i]);
        level.swap(next);
    }
    std::memcpy(root, level.data(), 32);
}

// merkle.rs, row_tree: `cols` codewords of `size` elements, column c at c * size; leaf 2j is row j and leaf
// 2j + 1 row j + size / 2.
template <class P>
inline void row_tree_root_host(const P& perm, const u64* cw, u32 cols, u64 size, u32 root[8]) {
    std::vector<u32> leaves(8 * size);
    std::vector<u64> row(cols);
    u64 n = size / 2;
    for (u64 leaf = 0; leaf < size; leaf++) {
        u64 j = (leaf >> 1) + (leaf & 1) * n;
        for (u32 c = 0; c < cols; c++) row[c] = cw[c * size + j];
        u32 st[8];
        sha256_row(row.data(), cols, st, SHA256_K);
        leaf_of_sha(perm, st, &leaves[8 * leaf]);
    }
    tree_root_host(perm, leaves, root);
}

// merkle.rs, pair_tree: leaf j is the pair (v[j], v[j + len / 2]).
template <class P>
inline void pair_tree_root_host(const P& perm, const Gl2* v, u64 len, u32 root[8]) {
    u64 half = len / 2;
    std::vector<u32> leaves(8 * half);
    for (u64 j = 0; j < half; j++) leaf_of_pair(perm, v[j], v[j + half], &leaves[8 * j]);
    tree_root_host(perm, leaves, root);
}

inline Vec2 fold_host(const Vec2& v, Gl2 r) {
    Vec2 out(v.size() / 2);
    for (u64 m = 0; m < out.size(); m++) out[m] = fold_at(v.data(), m, r);
    return out;
}

inline Vec2 eq_table_host(const Gl2* z, u32 k) {
    Vec2 t(1ull << k, e_zero());
    t[0] = e_one();
    for (u32 i = 0; i < k; i++)
        for (u64 x = 0; x < (1ull << i); x++) eq_step(t.data(), x, 1ull << i, z[i]);
    return t;
}

// A layer's round over its instances (prover.rs, gkr): the sum of gkr_pair over the pairs.
inline void gkr_round_host(const Gl2* eqt, u64 pairs, const Gl2* const* arrs, const Gl2* lp, u32 instances,
                           Gl2 out[4]) {
    for (int x = 0; x < 4; x++) out[x] = e_zero();
    for (u64 m = 0; m < pairs; m++) {
        Gl2 s[4];
        gkr_pair(eqt, arrs, lp, instances, m, s);
        for (int x = 0; x < 4; x++) out[x] = e_add(out[x], s[x]);
    }
}

inline void zero_round_host(const ZeroArrays& A, u32 j, u64 pairs, Gl2 gamma, Gl2 delta, const Gl2* coeff,
                            Gl2 out[6]) {
    for (int x = 0; x < 6; x++) out[x] = e_zero();
    for (u64 m = 0; m < pairs; m++) {
        Gl2 s[6];
        zero_pair(A, j, m, gamma, delta, coeff, s);
        for (int x = 0; x < 6; x++) out[x] = e_add(out[x], s[x]);
    }
}

inline void product_round_host(const Gl2* a, const Gl2* b, u64 pairs, Gl2 out[3]) {
    for (int x = 0; x < 3; x++) out[x] = e_zero();
    for (u64 m = 0; m < pairs; m++) {
        Gl2 s[3];
        product_pair(a, b, m, s);
        for (int x = 0; x < 3; x++) out[x] = e_add(out[x], s[x]);
    }
}

inline void product_round_base_host(const u64* a, const Gl2* b, u64 pairs, Gl2 out[3]) {
    for (int x = 0; x < 3; x++) out[x] = e_zero();
    for (u64 m = 0; m < pairs; m++) {
        Gl2 s[3];
        product_pair_base(a, b, m, s);
        for (int x = 0; x < 3; x++) out[x] = e_add(out[x], s[x]);
    }
}

// The challenges of the passes that the bench runs: SplitMix64 on a counter, each part below g. A prover
// draws them from its transcript after each round; here they only need to be the same on the card and on
// the host.
struct Draw {
    u64 state;
    u64 next64() {
        state += 0x9E3779B97F4A7C15ull;
        u64 z = state;
        z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ull;
        z = (z ^ (z >> 27)) * 0x94D049BB133111EBull;
        return z ^ (z >> 31);
    }
    u64 gl() { return next64() % G; }
    Gl2 gl2() {
        u64 a = gl();
        return Gl2{a, gl()};
    }
};

// The zero-check of the first slice on 2^n positions of domain U (n = log T + F_LOG), round by round
// (prover.rs, zero_check): the sums of every round into `sums` (6 a round), with the challenges `r`.
// The arrays are taken by value and folded as the prover folds them.
struct ZeroInput {
    u32 n;
    Vec2 u[U_COLUMNS];
    Vec2 y, eq, m, b;
    Vec2 p[ROW_VALUES];
};

inline void zero_check_host(ZeroInput in, Gl2 gamma, Gl2 delta, const Gl2* coeff, const Gl2* r, Gl2* sums) {
    for (u32 j = 0; j < in.n; j++) {
        ZeroArrays A;
        for (int c = 0; c < U_COLUMNS; c++) A.u[c] = in.u[c].data();
        A.y = in.y.data();
        A.eq = in.eq.data();
        A.m = in.m.data();
        A.b = in.b.data();
        for (int c = 0; c < ROW_VALUES; c++) A.p[c] = in.p[c].data();
        zero_round_host(A, j, in.eq.size() / 2, gamma, delta, coeff, &sums[6 * j]);
        for (int c = 0; c < U_COLUMNS; c++) in.u[c] = fold_host(in.u[c], r[j]);
        in.y = fold_host(in.y, r[j]);
        in.eq = fold_host(in.eq, r[j]);
        if (j < F_LOG) {
            in.m = fold_host(in.m, r[j]);
            in.b = fold_host(in.b, r[j]);
        } else {
            for (int c = 0; c < ROW_VALUES; c++) in.p[c] = fold_host(in.p[c], r[j]);
        }
    }
}

// The lookup argument of one instance of 2^k leaves (prover.rs, gkr), its layers' rounds with challenges
// drawn in this order: lambda, then each round's, then beta, layer after layer from the root. The sums of
// every round go to `sums` (4 a round, sum over layers of the rounds: k (k - 1) / 2 rounds).
inline void gkr_host(const Vec2& p_leaves, const Vec2& q_leaves, u32 k, Draw draw, Vec2& sums) {
    std::vector<Vec2> P(k + 1), Q(k + 1);
    P[k] = p_leaves;
    Q[k] = q_leaves;
    for (int d = (int)k - 1; d >= 0; d--) {
        u64 half = P[d + 1].size() / 2;
        P[d].resize(half);
        Q[d].resize(half);
        for (u64 y = 0; y < half; y++) up_at(P[d + 1].data(), Q[d + 1].data(), half, y, P[d].data(), Q[d].data());
    }
    Vec2 r;
    for (u32 layer = 0; layer < k; layer++) {
        Gl2 lambda = draw.gl2();
        Gl2 lp[2] = {e_one(), lambda};
        u64 half = 1ull << layer;
        Vec2 arr[4] = {Vec2(P[layer + 1].begin(), P[layer + 1].begin() + half),
                       Vec2(P[layer + 1].begin() + half, P[layer + 1].end()),
                       Vec2(Q[layer + 1].begin(), Q[layer + 1].begin() + half),
                       Vec2(Q[layer + 1].begin() + half, Q[layer + 1].end())};
        Vec2 eqt = eq_table_host(r.data(), (u32)r.size());
        Vec2 rho;
        for (u32 j = 0; j < layer; j++) {
            const Gl2* ptrs[4] = {arr[0].data(), arr[1].data(), arr[2].data(), arr[3].data()};
            Gl2 s[4];
            gkr_round_host(eqt.data(), eqt.size() / 2, ptrs, lp, 1, s);
            for (int x = 0; x < 4; x++) sums.push_back(s[x]);
            Gl2 ch = draw.gl2();
            rho.push_back(ch);
            eqt = fold_host(eqt, ch);
            for (int a = 0; a < 4; a++) arr[a] = fold_host(arr[a], ch);
        }
        Gl2 beta = draw.gl2();
        r = rho;
        r.push_back(beta);
    }
}

// The batching's sumcheck over a committed vector of 2^n elements and its weights (prover.rs, batch):
// the first round on the base field, then on the folded vector; the challenges drawn after each round.
inline void batching_host(const std::vector<u64>& v, Vec2 w, u32 n, Draw draw, Vec2& sums) {
    Gl2 s[3];
    product_round_base_host(v.data(), w.data(), v.size() / 2, s);
    for (int x = 0; x < 3; x++) sums.push_back(s[x]);
    Gl2 ch = draw.gl2();
    Vec2 vv(v.size() / 2);
    for (u64 m = 0; m < vv.size(); m++) vv[m] = fold_base_at(v.data(), m, ch);
    w = fold_host(w, ch);
    for (u32 j = 1; j < n; j++) {
        product_round_host(vv.data(), w.data(), vv.size() / 2, s);
        for (int x = 0; x < 3; x++) sums.push_back(s[x]);
        ch = draw.gl2();
        vv = fold_host(vv, ch);
        w = fold_host(w, ch);
    }
}

// An opening's rounds and folds (prover.rs, open), without its queries: at each of h rounds, the round of
// degree 2 of the combined vector g and the table eqt, a challenge r, g and eqt folded, and the combined
// codeword folded with r, position j of the next from j and j + half at y = w_k^-j (w_k^-1 the inverse of
// the root of unity of the codeword's size, squared at each fold); then the root of the tree of its pairs
// while more than one pair is left.
template <class P>
inline void opening_host(const P& perm, Vec2 g, Vec2 eqt, Vec2 layer, u32 h, Draw draw, Vec2& sums,
                         std::vector<u32>& roots) {
    u64 wk = ginv(root_of_unity(h + 1));
    for (u32 k = 0; k < h; k++) {
        Gl2 s[3];
        product_round_host(g.data(), eqt.data(), g.size() / 2, s);
        for (int x = 0; x < 3; x++) sums.push_back(s[x]);
        Gl2 r = draw.gl2();
        g = fold_host(g, r);
        eqt = fold_host(eqt, r);
        u64 half = layer.size() / 2;
        Vec2 next(half);
        u64 y = 1;
        for (u64 j = 0; j < half; j++) {
            next[j] = fold_pair(layer[j], layer[j + half], r, y);
            y = gmul(y, wk);
        }
        wk = gmul(wk, wk);
        if (k + 1 < h) {
            u32 root[8];
            pair_tree_root_host(perm, next.data(), next.size(), root);
            roots.insert(roots.end(), root, root + 8);
        }
        layer.swap(next);
    }
}

}  // namespace zk
