// The host's code of include/zk/, with a C interface for the tests of tests/agree.rs. An element of
// Goldilocks is a u64 below g; one of its extension two u64, (c0, c1), as struct Gl2 lays them out.
// Nothing here runs on a card.

#include <cstring>
#include <vector>

#include "zk/host_ref.hpp"

using namespace zk;

static const Gl2* as2(const u64* p) { return reinterpret_cast<const Gl2*>(p); }
static Gl2* as2(u64* p) { return reinterpret_cast<Gl2*>(p); }
static Vec2 vec2(const u64* p, size_t len) { return Vec2(as2(p), as2(p) + len); }

extern "C" {

void zkg_gl_ops(const u64* a, const u64* b, size_t n, u64* add, u64* sub, u64* mul, u64* half) {
    for (size_t i = 0; i < n; i++) {
        add[i] = gadd(a[i], b[i]);
        sub[i] = gsub(a[i], b[i]);
        mul[i] = gmul(a[i], b[i]);
        half[i] = ghalf(a[i]);
    }
}

void zkg_gl2_ops(const u64* a, const u64* b, const u64* base, size_t n, u64* mul, u64* mul_base, u64* half) {
    for (size_t i = 0; i < n; i++) {
        as2(mul)[i] = e_mul(as2(a)[i], as2(b)[i]);
        as2(mul_base)[i] = e_mul_base(as2(a)[i], base[i]);
        as2(half)[i] = e_half(as2(a)[i]);
    }
}

u64 zkg_root_of_unity(u32 log_n) { return root_of_unity(log_n); }

void zkg_sha256(const u8* msg, size_t len, u8* out) { sha256_message(msg, len, out); }

void zkg_row_sha(const u64* row, size_t n, u8* out) {
    u32 st[8];
    sha256_row(row, n, st, SHA256_K);
    sha256_bytes_of(st, out);
}

void zkg_standin(u32* s) { standin_permute(s); }

void zkg_leaf_of_row(const u64* row, size_t n, u32* out) {
    u32 st[8];
    sha256_row(row, n, st, SHA256_K);
    leaf_of_sha(StandIn{}, st, out);
}

void zkg_leaf_of_pair(const u64* a, const u64* b, u32* out) { leaf_of_pair(StandIn{}, as2(a)[0], as2(b)[0], out); }

void zkg_compress(const u32* left, const u32* right, u32* out) { compress(StandIn{}, left, right, out); }

void zkg_row_tree_root(const u64* cw, u32 cols, size_t size, u32* root) {
    row_tree_root_host(StandIn{}, cw, cols, size, root);
}

void zkg_pair_tree_root(const u64* v, size_t len, u32* root) { pair_tree_root_host(StandIn{}, as2(v), len, root); }

void zkg_encode(const u64* column, u32 h, u64* out) { encode_host(column, h, out); }

void zkg_fold(const u64* v, size_t len, const u64* r, u64* out) {
    for (size_t m = 0; m < len / 2; m++) as2(out)[m] = fold_at(as2(v), m, as2(r)[0]);
}

void zkg_fold_base(const u64* v, size_t len, const u64* r, u64* out) {
    for (size_t m = 0; m < len / 2; m++) as2(out)[m] = fold_base_at(v, m, as2(r)[0]);
}

void zkg_eq_table(const u64* z, u32 k, u64* out) {
    Vec2 t = eq_table_host(as2(z), k);
    std::memcpy(out, t.data(), t.size() * sizeof(Gl2));
}

void zkg_up(const u64* p, const u64* q, size_t len, u64* pout, u64* qout) {
    for (size_t y = 0; y < len / 2; y++) up_at(as2(p), as2(q), len / 2, y, as2(pout), as2(qout));
}

// arrs: 4 * instances arrays of eq_len / 2 ... each of eq_len entries; lp: 2 * instances.
void zkg_gkr_round(const u64* eqt, size_t eq_len, const u64* const* arrs, const u64* lp, u32 instances, u64* out) {
    std::vector<const Gl2*> a(4 * instances);
    for (u32 i = 0; i < 4 * instances; i++) a[i] = as2(arrs[i]);
    gkr_round_host(as2(eqt), eq_len / 2, a.data(), as2(lp), instances, as2(out));
}

static ZeroArrays zero_arrays(const u64* const* u, const u64* y, const u64* eq, const u64* m, const u64* b,
                              const u64* const* p) {
    ZeroArrays A;
    for (int c = 0; c < U_COLUMNS; c++) A.u[c] = as2(u[c]);
    A.y = as2(y);
    A.eq = as2(eq);
    A.m = as2(m);
    A.b = as2(b);
    for (int c = 0; c < ROW_VALUES; c++) A.p[c] = as2(p[c]);
    return A;
}

void zkg_zero_round(u32 j, const u64* const* u, const u64* y, const u64* eq, size_t len, const u64* m, const u64* b,
                    const u64* const* p, const u64* gamma, const u64* delta, const u64* coeff, u64* out) {
    ZeroArrays A = zero_arrays(u, y, eq, m, b, p);
    zero_round_host(A, j, len / 2, as2(gamma)[0], as2(delta)[0], as2(coeff), as2(out));
}

// The whole zero-check on 2^n positions with challenges r (n of them); sums: 6 n.
void zkg_zero_check(u32 n, const u64* const* u, const u64* y, const u64* eq, const u64* m, const u64* b,
                    const u64* const* p, const u64* gamma, const u64* delta, const u64* coeff, const u64* r,
                    u64* sums) {
    ZeroInput in;
    in.n = n;
    size_t len = 1ull << n, mlen = 1ull << F_LOG, plen = 1ull << (n - F_LOG);
    for (int c = 0; c < U_COLUMNS; c++) in.u[c] = vec2(u[c], len);
    in.y = vec2(y, len);
    in.eq = vec2(eq, len);
    in.m = vec2(m, mlen);
    in.b = vec2(b, mlen);
    for (int c = 0; c < ROW_VALUES; c++) in.p[c] = vec2(p[c], plen);
    zero_check_host(in, as2(gamma)[0], as2(delta)[0], as2(coeff), as2(r), as2(sums));
}

void zkg_product_round(const u64* a, const u64* b, size_t len, u64* out) {
    product_round_host(as2(a), as2(b), len / 2, as2(out));
}

void zkg_product_round_base(const u64* a, const u64* b, size_t len, u64* out) {
    product_round_base_host(a, as2(b), len / 2, as2(out));
}

void zkg_fold_pair(const u64* a, const u64* b, const u64* r, u64 y, u64* out) {
    as2(out)[0] = fold_pair(as2(a)[0], as2(b)[0], as2(r)[0], y);
}

void zkg_combine(const u64* cw, size_t size, u32 cols, const u64* coeff, u64* out) {
    for (size_t j = 0; j < size; j++) as2(out)[j] = combine_at(cw, size, cols, as2(coeff), j);
}

// The lookup argument of one instance of 2^k leaves; sums: 4 a round, k (k - 1) / 2 rounds.
void zkg_gkr(const u64* p, const u64* q, u32 k, u64 seed, u64* sums) {
    Vec2 out;
    gkr_host(vec2(p, 1ull << k), vec2(q, 1ull << k), k, Draw{seed}, out);
    std::memcpy(sums, out.data(), out.size() * sizeof(Gl2));
}

// The batching's sumcheck over v (2^n elements of the base field) and w; sums: 3 n.
void zkg_batching(const u64* v, const u64* w, u32 n, u64 seed, u64* sums) {
    Vec2 out;
    batching_host(std::vector<u64>(v, v + (1ull << n)), vec2(w, 1ull << n), n, Draw{seed}, out);
    std::memcpy(sums, out.data(), out.size() * sizeof(Gl2));
}

// An opening's rounds and folds: g and eqt of 2^h entries, the combined codeword of 2^(h+1); sums: 3 h;
// roots: 8 (h - 1).
void zkg_opening(const u64* g, const u64* eqt, const u64* layer, u32 h, u64 seed, u64* sums, u32* roots) {
    Vec2 s;
    std::vector<u32> r;
    opening_host(StandIn{}, vec2(g, 1ull << h), vec2(eqt, 1ull << h), vec2(layer, 2ull << h), h, Draw{seed}, s, r);
    std::memcpy(sums, s.data(), s.size() * sizeof(Gl2));
    std::memcpy(roots, r.data(), r.size() * sizeof(u32));
}

}  // extern "C"
