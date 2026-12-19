// The host's build of include/card/: the table of include/card/api.h (`cardh_table`), each function a loop on
// the host over the functions the card's kernels call (include/card/passes.cuh and crates/tensor-gpu/include/zk/),
// and two functions for the tests of the relations. An element of Goldilocks is a word below g, one of its
// extension two words (c0, c1). Nothing here runs on a card.
#include <stdlib.h>
#include <string.h>

#include <algorithm>
#include <atomic>
#include <thread>
#include <vector>

#include "card/api.h"
#include "card/passes.cuh"
#include "card/trees.cuh"
#include "card/witness.cuh"
#include "card/lwitness.cuh"
#include "card/batching.cuh"
#include "zk/encode.cuh"
#include "zk/rounds.cuh"
#include "zk/sha256.cuh"

using namespace card;
using zk::u8;

static Gl2 at(const u64* w, size_t k) { return Gl2{w[2 * k], w[2 * k + 1]}; }

static void put2(u64* w, size_t k, Gl2 x) {
    w[2 * k] = x.c0;
    w[2 * k + 1] = x.c1;
}

static Gl2* ext(u64* p) { return reinterpret_cast<Gl2*>(p); }
static const Gl2* ext(const u64* p) { return reinterpret_cast<const Gl2*>(p); }

// Entry i of a column of the class of code `es` (include/card/api.h; include/card/passes.cuh, `cell`).
static u64 ld(const void* v, u32 es, u64 i) { return cell(v, es, i); }

static_assert(sizeof(CardZIn) == sizeof(ZIn), "CardZIn is card::ZIn");
static_assert(sizeof(CardLIn) == sizeof(LIn), "CardLIn is card::LIn");
static_assert(sizeof(CardKind) == sizeof(Kind), "CardKind is card::Kind");

extern "C" {

// The tests of the relations (tests/relations.rs): Eval and Leaves of a kind at one point.
void card_eval(u32 id, u32 bits, u64 a, u64 b, u64 c, const u64* v, u32 n_in, const u64* coeff, u32 n_terms,
               const u64* gamma, const u64* dpow, u64* out) {
    Gl2 vals[128], co[512], dp[MAX_COMPS];
    if (n_in > 128 || n_terms > 512) {
        out[0] = out[1] = ~0ull;
        return;
    }
    for (u32 k = 0; k < n_in; k++) vals[k] = at(v, k);
    for (u32 k = 0; k < n_terms; k++) co[k] = at(coeff, k);
    for (u32 k = 0; k < MAX_COMPS; k++) dp[k] = at(dpow, k);
    Kind kd{id, bits, a, b, c};
    put2(out, 0, eval(kd, vals, co, at(gamma, 0), dp));
}

u32 card_leaves(u32 id, u32 bits, u64 a, u64 b, u64 c, const u64* v, u32 n_in, const u64* gamma, const u64* dpow,
                u64* num, u64* den, u32 cap) {
    Gl2 vals[128], dp[MAX_COMPS], nn[128], dd[128];
    if (n_in > 128 || cap > 128) return ~0u;
    for (u32 k = 0; k < n_in; k++) vals[k] = at(v, k);
    for (u32 k = 0; k < MAX_COMPS; k++) dp[k] = at(dpow, k);
    Kind kd{id, bits, a, b, c};
    u32 n = leaves(kd, vals, at(gamma, 0), dp, nn, dd);
    for (u32 k = 0; k < n && k < cap; k++) {
        put2(num, k, nn[k]);
        put2(den, k, dd[k]);
    }
    return n;
}

}  // extern "C"

// A card hands out memory that holds whatever was there, and takes back memory that the next buffer may get at
// once; a host's large buffers come zeroed, and a freed one often keeps its bytes for a while. After
// `cardh_poison(1)` (the tests of crates/tensor-card call it) every buffer of the host's table is filled with a
// pattern when it is made and again when it is freed, so that a pass that reads what it never wrote, or what it
// gave back, differs on the host as it would on a card. Each buffer keeps its size in two words before it.
static std::atomic<bool> g_poison{false};
extern "C" void cardh_poison(uint32_t on) { g_poison.store(on != 0); }
static void* cardh_alloc(u64 bytes) {
    u64 n = bytes > 0 ? bytes : 8;
    u64* p = static_cast<u64*>(malloc(n + 16));
    p[0] = n;
    if (g_poison.load()) memset(p + 2, 0xA5, n);
    return p + 2;
}
static void cardh_free(void* p) {
    if (p == nullptr) return;
    u64* q = static_cast<u64*>(p) - 2;
    if (g_poison.load()) memset(p, 0x5A, q[0]);
    free(q);
}
static void cardh_put(void* dev, const void* host, u64 bytes) { memcpy(dev, host, bytes); }
static void cardh_get(void* host, const void* dev, u64 bytes) { memcpy(host, dev, bytes); }
static void cardh_copy(void* dst, const void* src, u64 bytes) { memmove(dst, src, bytes); }

static void cardh_fill2(u64* dev, u64 n, u64 c0, u64 c1) {
    for (u64 i = 0; i < n; i++) {
        dev[2 * i] = c0;
        dev[2 * i + 1] = c1;
    }
}

static void cardh_widen(u64* dst, const void* src, u32 es, u64 n) {
    for (u64 i = 0; i < n; i++) dst[i] = ld(src, es, i);
}

static u32 cardh_narrow(u32* dst, const u64* src, u64 n) {
    for (u64 i = 0; i < n; i++)
        if (!(src[i] < (1ull << 31) || src[i] >= zk::G - (1ull << 31))) return 0;
    for (u64 i = 0; i < n; i++) dst[i] = src[i] < (1ull << 31) ? (u32)src[i] : (u32)(-(int64_t)(zk::G - src[i]));
    return 1;
}

// Milestone M38: n elements packed at the class of code `es` (include/card/passes.cuh, `pack_at`); the number of
// values outside it, each written as zero.
static u64 cardh_pack(void* dst, const u64* src, u32 es, u64 n) {
    u64 bad = 0;
    for (u64 i = 0; i < n; i++) bad += pack_at(dst, src, es, i) ? 0 : 1;
    return bad;
}

static void cardh_sha_init(u32* states, u64 n) {
    for (u64 k = 0; k < n; k++) zk::sha256_init(states + 8 * k);
}

static void cardh_fold(const u64* v, u64 len, const u64* r, u64* out) {
    Gl2 rr = at(r, 0);
    for (u64 m = 0; m < len / 2; m++) ext(out)[m] = zk::fold_at(ext(v), m, rr);
}

static void cardh_fold_base(const void* v, u32 es, u64 len, const u64* r, u64* out) {
    Gl2 rr = at(r, 0);
    for (u64 m = 0; m < len / 2; m++) {
        u64 a = ld(v, es, 2 * m), b = ld(v, es, 2 * m + 1);
        ext(out)[m] = zk::e_add(zk::e_base(a), zk::e_mul_base(rr, zk::gsub(b, a)));
    }
}

static void cardh_eq_table(const u64* z, u32 k, u64* out) {
    Gl2* t = ext(out);
    for (u64 i = 0; i < (1ull << k); i++) t[i] = zero();
    t[0] = one();
    for (u32 i = 0; i < k; i++)
        for (u64 x = 0; x < (1ull << i); x++) zk::eq_step(t, x, 1ull << i, at(z, i));
}

static void cardh_add_eq(u64* w, const u64* point, u32 k, const u64* scale) {
    std::vector<u64> t(2ull << k);
    cardh_eq_table(point, k, t.data());
    Gl2 s = at(scale, 0);
    for (u64 i = 0; i < (1ull << k); i++) ext(w)[i] = ext(w)[i] + s * ext(t.data())[i];
}

static void cardh_add_at(u64* w, u64 i, const u64* x) { ext(w)[i] = ext(w)[i] + at(x, 0); }

static void cardh_up(const u64* p, const u64* q, u64 half, u64* pout, u64* qout) {
    for (u64 y = 0; y < half; y++) zk::up_at(ext(p), ext(q), half, y, ext(pout), ext(qout));
}

static void cardh_gkr_round(const u64* eqt, u64 pairs, const u64* p0, const u64* p1, const u64* q0, const u64* q1,
                     const u64* lp, u64* out) {
    const Gl2* arrs[4] = {ext(p0), ext(p1), ext(q0), ext(q1)};
    Gl2 lpv[2] = {at(lp, 0), at(lp, 1)};
    Gl2 acc[4] = {zero(), zero(), zero(), zero()};
    for (u64 m = 0; m < pairs; m++) {
        Gl2 o[4];
        zk::gkr_pair(ext(eqt), arrs, lpv, 1, m, o);
        for (int x = 0; x < 4; x++) acc[x] = acc[x] + o[x];
    }
    for (int x = 0; x < 4; x++) put2(out, x, acc[x]);
}

static void cardh_product_round(const u64* a, const u64* b, u64 pairs, u64* out) {
    Gl2 acc[3] = {zero(), zero(), zero()};
    for (u64 m = 0; m < pairs; m++) {
        Gl2 o[3];
        zk::product_pair(ext(a), ext(b), m, o);
        for (int x = 0; x < 3; x++) acc[x] = acc[x] + o[x];
    }
    for (int x = 0; x < 3; x++) put2(out, x, acc[x]);
}

static void cardh_product_round_base(const void* a, u32 es, const u64* b, u64 pairs, u64* out) {
    Gl2 acc[3] = {zero(), zero(), zero()};
    for (u64 m = 0; m < pairs; m++) {
        u64 pair[2] = {ld(a, es, 2 * m), ld(a, es, 2 * m + 1)};
        Gl2 o[3];
        zk::product_pair_base(pair, ext(b) + 2 * m, 0, o);
        for (int x = 0; x < 3; x++) acc[x] = acc[x] + o[x];
    }
    for (int x = 0; x < 3; x++) put2(out, x, acc[x]);
}

static void cardh_zero_round(const CardKind* kind, u32 n_in, const CardZIn* ins, const CardZIn* ind, const u64* eqz,
                      u64 pairs, u32 degree, const u64* coeff, u32 n_terms, const u64* gamma, const u64* dpow,
                      u64* out) {
    std::vector<Gl2> co(n_terms);
    for (u32 k = 0; k < n_terms; k++) co[k] = at(coeff, k);
    Gl2 dp[MAX_COMPS];
    for (u32 k = 0; k < MAX_COMPS; k++) dp[k] = at(dpow, k);
    Gl2 acc[16];
    for (u32 x = 0; x <= degree; x++) acc[x] = zero();
    const Kind* kd = reinterpret_cast<const Kind*>(kind);
    const ZIn* zi = reinterpret_cast<const ZIn*>(ins);
    const ZIn* zind = reinterpret_cast<const ZIn*>(ind);
    for (u64 m = 0; m < pairs; m++) zero_pair(*kd, n_in, zi, zind, eqz, m, degree, co.data(), at(gamma, 0), dp, acc);
    for (u32 x = 0; x <= degree; x++) put2(out, x, acc[x]);
}

static void cardh_leaves(const CardKind* kind, u32 n_in, const CardLIn* ins, const CardLIn* ind, u64 size, u32 n_look,
                  const u64* off, const u64* tags, const u64* gamma, const u64* dpow, u64* tp, u64* tq) {
    Gl2 dp[MAX_COMPS];
    for (u32 k = 0; k < MAX_COMPS; k++) dp[k] = at(dpow, k);
    std::vector<Gl2> tg(n_look);
    for (u32 l = 0; l < n_look; l++) tg[l] = at(tags, l);
    const Kind* kd = reinterpret_cast<const Kind*>(kind);
    const LIn* li = reinterpret_cast<const LIn*>(ins);
    const LIn* lind = reinterpret_cast<const LIn*>(ind);
    for (u64 x = 0; x < size; x++)
        leaves_at(*kd, n_in, li, lind, n_look, off, tg.data(), at(gamma, 0), dp, x, ext(tp), ext(tq));
}

static void cardh_encode(const void* col, u32 es, u32 h, u64* out) {
    std::vector<u64> c(1ull << h);
    for (u64 i = 0; i < c.size(); i++) c[i] = ld(col, es, i);
    zk::encode_host(c.data(), h, out);
}

static void cardh_encode2(const u64* g, u32 h, u64* out) {
    u64 n = 1ull << h;
    std::vector<u64> a(n), b(n), ea(2 * n), eb(2 * n);
    for (u64 i = 0; i < n; i++) {
        a[i] = g[2 * i];
        b[i] = g[2 * i + 1];
    }
    zk::encode_host(a.data(), h, ea.data());
    zk::encode_host(b.data(), h, eb.data());
    for (u64 i = 0; i < 2 * n; i++) {
        out[2 * i] = ea[i];
        out[2 * i + 1] = eb[i];
    }
}

static void cardh_sha_rows(u32* states, u32 h, const u64* const* cws, u32 g, u32 last, u64 total_cols) {
    u64 size = 2ull << h, half = 1ull << h;
    for (u64 leaf = 0; leaf < size; leaf++) {
        u32* st = states + 8 * leaf;
        u64 j = (leaf >> 1) + (leaf & 1) * half;
        u64 rem[8];
        for (u32 i = 0; i < g; i++) rem[i] = cws[i][j];
        if (g == 8) {
            u32 block[16];
            for (u32 i = 0; i < 8; i++) zk::sha256_words_of(rem[i], &block[2 * i]);
            zk::sha256_compress(st, block, zk::SHA256_K);
            if (last) zk::sha256_row_final(st, rem, 0, total_cols, zk::SHA256_K);
        } else {
            zk::sha256_row_final(st, rem, (int)g, total_cols, zk::SHA256_K);
        }
    }
}

static void cardh_axpy_base(u64* g, const void* col, u32 es, u64 n, const u64* k) {
    Gl2 kk = at(k, 0);
    for (u64 i = 0; i < n; i++) ext(g)[i] = ext(g)[i] + zk::e_mul_base(kk, ld(col, es, i));
}

static void cardh_fold_layer(const u64* prev, u64 half, const u64* r, const u64* wk, u64* next) {
    Gl2 rr = at(r, 0);
    u64 y = 1;
    for (u64 j = 0; j < half; j++) {
        ext(next)[j] = zk::fold_pair(ext(prev)[j], ext(prev)[j + half], rr, y);
        y = zk::gmul(y, wk[0]);
    }
}

static void cardh_gather(const u64* cw, const u64* idx, u32 n, u64* out) {
    for (u32 q = 0; q < n; q++) out[q] = cw[idx[q]];
}

static_assert(sizeof(CardChunk) == sizeof(Chunk) && sizeof(CardSeg) == sizeof(Seg), "CardChunk and CardSeg are card's");
static_assert(sizeof(CardBox) == sizeof(GBox) && sizeof(CardGather) == sizeof(GatherParams), "CardBox and CardGather are card's");
static_assert(sizeof(CardCounts) == sizeof(CountTabs), "CardCounts is card::CountTabs");

static void cardh_gather_in(const CardGather* g, const CardBox* boxes, u64 n, u64* out) {
    const GatherParams* P = reinterpret_cast<const GatherParams*>(g);
    const GBox* bx = reinterpret_cast<const GBox*>(boxes);
    for (u64 y = 0; y < n; y++) out[y] = gather_at(*P, bx, y);
}

static u32 cardh_collect(const CardKind* kind, u32 n_in, const CardLIn* ins, const CardLIn* ind, u64 size,
                         const CardCounts* c) {
    const Kind* kd = reinterpret_cast<const Kind*>(kind);
    const LIn* li = reinterpret_cast<const LIn*>(ins);
    const LIn* lind = reinterpret_cast<const LIn*>(ind);
    const CountTabs* T = reinterpret_cast<const CountTabs*>(c);
    u32 bad = 0;
    for (u64 x = 0; x < size; x++)
        if (collect_at(*kd, n_in, li, lind, *T, x)) bad = 1;
    return bad;
}

static void cardh_zero(u64* dev, u64 n) { memset(dev, 0, n * sizeof(u64)); }

// f(i) for every i below n, in runs of neighbours on the machine's threads (milestone M36): each index writes its own
// place, so the order does not matter.
template <class F>
static void par(u64 n, u64 least, const F& f) {
    u64 threads = std::max(1u, std::thread::hardware_concurrency());
    threads = std::min<u64>(threads, n / std::max<u64>(least, 1));
    if (threads <= 1) {
        for (u64 i = 0; i < n; i++) f(i);
        return;
    }
    std::vector<std::thread> all;
    for (u64 k = 0; k < threads; k++)
        all.emplace_back([&f, n, threads, k]() {
            for (u64 i = n * k / threads; i < n * (k + 1) / threads; i++) f(i);
        });
    for (auto& t : all) t.join();
}

// Milestone M38: a product's operand bound to the output's point (include/card/passes.cuh, `bind_sum`), the indices on
// the machine's threads, each writing its own entry.
static void cardh_bind(const CardBind* b, const CardBox* boxes, u64 n, u64* out) {
    const BindParams* P = reinterpret_cast<const BindParams*>(b);
    const GBox* bx = reinterpret_cast<const GBox*>(boxes);
    Gl2* o = reinterpret_cast<Gl2*>(out);
    u64 least = std::max<u64>(1, (1ull << 12) >> std::min<u32>(P->n_o, 12));
    par(n, least, [&](u64 x) { o[x] = zk::e_add(o[x], zk::e_mul_base(bind_sum(*P, bx, x, 0, 1), P->coeff)); });
}

// Milestone M38: a segment folded on its high variables (api.h, fold_high), the entries y on the machine's threads.
static void cardh_fold_high(const void* col, u32 es, u64 off, u32 j, u32 log, const u64* eq, u64* out) {
    u64 ny = 1ull << j, nz = 1ull << (log - j);
    const Gl2* e = reinterpret_cast<const Gl2*>(eq);
    Gl2* o = reinterpret_cast<Gl2*>(out);
    u64 least = std::max<u64>(1, (1ull << 12) >> std::min<u32>(log - j, 12));
    par(ny, least, [&](u64 y) {
        Gl2 acc = zk::e_zero();
        for (u64 z = 0; z < nz; z++) {
            u64 v = ld(col, es, off + y + (z << j));
            if (v != 0) acc = zk::e_add(acc, zk::e_mul_base(e[z], v));
        }
        o[y] = acc;
    });
}

// Milestone M38: R's combined column from its int8 copy (api.h, combine_int8), the entries on the machine's threads.
static void cardh_combine_int8(u64* g, const void* const* cols, u32 ncols, u64 n, const u64* k) {
    Gl2* gg = reinterpret_cast<Gl2*>(g);
    const Gl2* kk = reinterpret_cast<const Gl2*>(k);
    par(n, 1ull << 12, [&](u64 i) {
        Gl2 acc = gg[i];
        for (u32 c = 0; c < ncols; c++) {
            int v = static_cast<const int8_t*>(cols[c])[i];
            if (v != 0) acc = zk::e_add(acc, zk::e_mul_base(kk[c], of_int(v)));
        }
        gg[i] = acc;
    });
}

// Milestone M38: R's queried rows by int8 products (api.h, eq_split, planes, rows_int8, rows_side): the card's
// arithmetic, its sums of int8 products in 32 bits, on the machine's threads.
static void cardh_eq_split(const u64* xs, u32 nq, u32 h, u32 lo, u64* elo, u64* ehi) {
    const u32 zn = h - 1, hi = zn - lo;
    std::vector<u64> zs((size_t)nq * zn + 1);
    for (u32 q = 0; q < nq; q++) {
        u64 z = zk::gmul(xs[q], xs[q]);
        for (u32 b = 0; b < zn; b++) {
            zs[(size_t)q * zn + b] = z;
            z = zk::gmul(z, z);
        }
    }
    const u64 nlo = (u64)nq << lo, nhi = (u64)nq << hi;
    par(nlo + nhi, 1ull << 12, [&](u64 i) {
        if (i < nlo) {
            elo[i] = eq_entry(zs.data() + (i >> lo) * zn, lo, i & ((1ull << lo) - 1));
        } else {
            const u64 j = i - nlo;
            ehi[j] = eq_entry(zs.data() + (j >> hi) * zn + lo, hi, j & ((1ull << hi) - 1));
        }
    });
}

static void cardh_planes(const u64* v, u64 n, u32 log, void* out) {
    int8_t* o = static_cast<int8_t*>(out);
    par(n, 1ull << 12, [&](u64 i) {
        int8_t d[8];
        planes_of(v[i], d);
        const u64 q = i >> log, m = i & ((1ull << log) - 1);
        for (int p = 0; p < 8; p++) o[((q * 8 + p) << log) + m] = d[p];
    });
}

static void cardh_rows_int8(const void* const* cols, u32 ncols, u32 h, u32 lo, u32 nq, const void* planes,
                            const u64* ehi, u64* sums) {
    const u32 hi = h - 1 - lo;
    const u64 M = 1ull << lo, nc = 1ull << hi, chunks = (u64)ncols * nc;
    const int8_t* pl = static_cast<const int8_t*>(planes);
    std::vector<u64> part(chunks * nq * 2);
    par(chunks, 1, [&](u64 ck) {
        const u64 c = ck / nc, k = ck % nc;
        const int8_t* r = static_cast<const int8_t*>(cols[c]) + (k << (lo + 1));
        std::vector<int8_t> h0(M), h1(M);
        for (u64 m = 0; m < M; m++) {
            h0[m] = r[2 * m];
            h1[m] = r[2 * m + 1];
        }
        for (u32 q = 0; q < nq; q++) {
            u64 s0 = 0, s1 = 0;
            for (u32 p = 0; p < 8; p++) {
                const int8_t* b = pl + (((u64)q * 8 + p) << lo);
                int32_t d0 = 0, d1 = 0;
                for (u64 m = 0; m < M; m++) {
                    d0 += (int32_t)h0[m] * (int32_t)b[m];
                    d1 += (int32_t)h1[m] * (int32_t)b[m];
                }
                s0 = zk::gadd(s0, zk::gmul(of_int(d0), 1ull << (8 * p)));
                s1 = zk::gadd(s1, zk::gmul(of_int(d1), 1ull << (8 * p)));
            }
            const u64 e = ehi[((u64)q << hi) + k];
            part[(ck * nq + q) * 2] = zk::gmul(s0, e);
            part[(ck * nq + q) * 2 + 1] = zk::gmul(s1, e);
        }
    });
    par((u64)ncols * nq * 2, 1ull << 10, [&](u64 i) {
        const u64 c = i / (2ull * nq), r = i % (2ull * nq);
        u64 s = sums[i];
        for (u64 k = 0; k < nc; k++) s = zk::gadd(s, part[(c * nc + k) * nq * 2 + r]);
        sums[i] = s;
    });
}

static void cardh_rows_side(const void* p, u32 es, u64 at, u64 n, u32 c, u32 h, u32 lo, u32 nq, const u64* elo,
                            const u64* ehi, u64* sums) {
    const u32 hi = h - 1 - lo;
    par(nq, 1, [&](u64 q) {
        u64 s[2] = {0, 0};
        for (u64 i = 0; i < n; i++) {
            const u64 v = cell(p, es, i);
            if (v == 0) continue;
            const u64 pos = at + i, m = (pos >> 1) & ((1ull << lo) - 1), k = pos >> (lo + 1);
            s[pos & 1] = zk::gadd(s[pos & 1], zk::gmul(v, zk::gmul(elo[(q << lo) + m], ehi[(q << hi) + k])));
        }
        u64* o = sums + ((u64)c * nq + q) * 2;
        o[0] = zk::gadd(o[0], s[0]);
        o[1] = zk::gadd(o[1], s[1]);
    });
}

// Milestone M38: the uses counted, added from domain to domain (api.h, add_words).
static void cardh_add_words(u64* dst, const u64* src, u64 n) {
    par(n, 1ull << 14, [&](u64 i) { dst[i] += src[i]; });
}

// The Merkle trees (milestone M36): `run` is given the permutation that `perm` names.
struct HostPerm {
    const PermConsts* k;
    void operator()(u32 s[16]) const { perm_permute(s, *k); }
};
template <class F>
static void with_perm(const CardPerm* perm, const F& run) {
    if (perm->kind == 0) {
        run(zk::StandIn{});
    } else {
        PermConsts k = perm_consts(*perm);
        run(HostPerm{&k});
    }
}
constexpr u64 LEAST = 1 << 10;

static void cardh_tree_perm(const CardPerm* perm, u32* states, u64 n) {
    with_perm(perm, [&](const auto& p) { par(n, LEAST, [&](u64 i) { p(states + 16 * i); }); });
}
static void cardh_tree_rows(const CardPerm* perm, const u32* states, u64 n, u32* out) {
    with_perm(perm, [&](const auto& p) { par(n, LEAST, [&](u64 i) { zk::leaf_of_sha(p, states + 8 * i, out + 8 * i); }); });
}
static void cardh_tree_pairs(const CardPerm* perm, const u64* v, u64 half, u64 from, u64 n, u32* out) {
    with_perm(perm, [&](const auto& p) { par(n, LEAST, [&](u64 i) { pair_leaf(p, v, half, from + i, out + 8 * i); }); });
}
static void cardh_tree_nodes(const CardPerm* perm, const u32* below, u64 n, u32* out) {
    with_perm(perm, [&](const auto& p) {
        par(n, LEAST, [&](u64 i) { zk::compress(p, below + 16 * i, below + 16 * i + 8, out + 8 * i); });
    });
}

// Milestone M41: the claims' tables of one column (include/card/batching.cuh). Each part is a task a unit, a tile or an
// entry, taken in turn by the machine's threads (a unit's and a tile's work differ from one to the next), each task
// writing its own place.
static_assert(sizeof(CardCUnit) == sizeof(CUnit) && sizeof(CardCClaim) == sizeof(CClaim) && sizeof(CardCTab) == sizeof(CTab),
              "CardCUnit, CardCClaim and CardCTab are card::CUnit, card::CClaim and card::CTab");
template <class F>
static void par_each(u64 n, const F& f) {
    const u64 threads = std::min<u64>(std::max(1u, std::thread::hardware_concurrency()), n);
    if (threads <= 1) {
        for (u64 i = 0; i < n; i++) f(i);
        return;
    }
    std::atomic<u64> next{0};
    std::vector<std::thread> all;
    for (u64 k = 0; k < threads; k++)
        all.emplace_back([&f, &next, n]() {
            for (u64 i = next.fetch_add(1); i < n; i = next.fetch_add(1)) f(i);
        });
    for (auto& t : all) t.join();
}
static void cardh_claim_tables(const void* col, u32 es, const CardCTab* ca) {
    const CTab& a = *reinterpret_cast<const CTab*>(ca);
    const u64 ny = 1ull << a.j;
    par_each(a.n_units, [&](u64 u) {
        const CUnit& U = a.units[u];
        Gl2* t = reinterpret_cast<Gl2*>(a.tabs) + U.tab;
        for (u64 i = 0; i < ct_tab_len(U); i++) t[i] = ct_tab_entry(a, U, i);
    });
    par_each(a.n_tiles, [&](u64 tile) {
        const CUnit& U = a.units[a.tiles[tile]];
        std::vector<Gl2> acc(ny, zk::e_zero());
        const u64 z0 = ct_tile_first(U, (u32)tile);
        for (u64 z = z0; z < z0 + ct_tile_len(U); z++) {
            const Gl2 e = ct_eq_high(a, U, z);
            for (u64 y = 0; y < ny; y++) acc[y] = ct_term(col, es, U, a.j, y, z, e, acc[y]);
        }
        std::copy(acc.begin(), acc.end(), reinterpret_cast<Gl2*>(a.part) + tile * ny);
    });
    par((u64)a.n_units * ny, 1ull << 12, [&](u64 i) { ct_sum_at(a, i >> a.j, i & (ny - 1)); });
    par((u64)a.n_units * ny, 1ull << 10, [&](u64 i) { ct_weight_at(a, i >> a.j, i & (ny - 1)); });
}

// The witness's operations (milestone M36; include/card/witness.cuh): a pass on the machine's threads. Since milestone
// M39 also the int8 products of include/card/lwitness.cuh: for each b below `batch`, C + b sc (m x n, column major) =
// A + b sa (m rows of k) times B + (b / group) sb (n rows of k) transposed, each sum in 32 bits, a column a task.
struct OnHost {
    template <class F>
    void operator()(u64 n, const F& f) const {
        par(n, LEAST, f);
    }
    template <class F>
    void rows(u64 n, const F& f) const {
        par(n, 1, f);
    }
    void gemm(const int8_t* A, const int8_t* B, int32_t* C, u64 m, u64 n, u64 k, u64 batch, u64 group, u64 sa, u64 sb,
              u64 sc) const {
        par(batch * n, 1, [&](u64 bo) {
            const u64 b = bo / n, o = bo % n;
            const int8_t* col = B + (b / group) * sb + o * k;
            const int8_t* rows = A + b * sa;
            int32_t* c = C + b * sc + o * m;
            for (u64 r = 0; r < m; r++) {
                const int8_t* row = rows + r * k;
                int32_t sum = 0;
                for (u64 j = 0; j < k; j++) sum += (int32_t)row[j] * (int32_t)col[j];
                c[r] = sum;
            }
        });
    }
};
static void cardh_w_shifts(const CardWit* a) { wit::w_shifts(OnHost{}, *a); }
static void cardh_w_linear(const CardWit* a) { wit::w_linear(OnHost{}, *a); }
static void cardh_w_norm(const CardWit* a) { wit::w_norm(OnHost{}, *a); }
static void cardh_w_quantise(const CardWit* a) { wit::w_quantise(OnHost{}, *a); }
static void cardh_w_requant(const CardWit* a) { wit::w_requant(OnHost{}, *a); }
static void cardh_w_scores(const CardWit* a) { wit::w_scores(OnHost{}, *a); }
static void cardh_w_weights(const CardWit* a) { wit::w_weights(OnHost{}, *a); }
static void cardh_w_mix(const CardWit* a) { wit::w_mix(OnHost{}, *a); }
static void cardh_w_residual(const CardWit* a) { wit::w_residual(OnHost{}, *a); }
static void cardh_w_gelu(const CardWit* a) { wit::w_gelu(OnHost{}, *a); }
static void cardh_w_embed(const CardWit* a) { wit::w_embed(OnHost{}, *a); }
static void cardh_w_shifted(const CardWit* a) { wit::w_shifted(OnHost{}, *a); }
static void cardh_w_logits(const CardWit* a) { wit::w_logits(OnHost{}, *a); }
static void cardh_wl_rms(const CardWit* a) { wit::wl_rms(OnHost{}, *a); }
static void cardh_wl_linear(const CardWit* a) { wit::wl_linear(OnHost{}, *a); }
static void cardh_wl_qkv(const CardWit* a) { wit::wl_qkv(OnHost{}, *a); }
static void cardh_wl_rotate(const CardWit* a) { wit::wl_rotate(OnHost{}, *a); }
static void cardh_wl_scores(const CardWit* a) { wit::wl_scores(OnHost{}, *a); }
static void cardh_wl_mix(const CardWit* a) { wit::wl_mix(OnHost{}, *a); }
static void cardh_wl_quant_at(const CardWit* a) { wit::wl_quant_at(OnHost{}, *a); }
static void cardh_wl_gated(const CardWit* a) { wit::wl_gated(OnHost{}, *a); }
static void cardh_wl_embed(const CardWit* a) { wit::wl_embed(OnHost{}, *a); }
static void cardh_wl_gemm_test(const CardWit* a) { wit::wl_gemm_test(OnHost{}, *a); }

static CardTable make_host() {
    CardTable t;
    t.alloc = cardh_alloc;
    t.free = cardh_free;
    t.put = cardh_put;
    t.get = cardh_get;
    t.copy = cardh_copy;
    t.fill2 = cardh_fill2;
    t.widen = cardh_widen;
    t.narrow = cardh_narrow;
    t.fold = cardh_fold;
    t.fold_base = cardh_fold_base;
    t.eq_table = cardh_eq_table;
    t.add_eq = cardh_add_eq;
    t.add_at = cardh_add_at;
    t.up = cardh_up;
    t.gkr_round = cardh_gkr_round;
    t.product_round = cardh_product_round;
    t.product_round_base = cardh_product_round_base;
    t.zero_round = cardh_zero_round;
    t.leaves = cardh_leaves;
    t.encode = cardh_encode;
    t.encode2 = cardh_encode2;
    t.sha_init = cardh_sha_init;
    t.sha_rows = cardh_sha_rows;
    t.axpy_base = cardh_axpy_base;
    t.fold_layer = cardh_fold_layer;
    t.gather = cardh_gather;
    t.gather_in = cardh_gather_in;
    t.collect = cardh_collect;
    t.zero = cardh_zero;
    t.tree_perm = cardh_tree_perm;
    t.tree_rows = cardh_tree_rows;
    t.tree_pairs = cardh_tree_pairs;
    t.tree_nodes = cardh_tree_nodes;
    t.w_shifts = cardh_w_shifts;
    t.w_linear = cardh_w_linear;
    t.w_norm = cardh_w_norm;
    t.w_quantise = cardh_w_quantise;
    t.w_requant = cardh_w_requant;
    t.w_scores = cardh_w_scores;
    t.w_weights = cardh_w_weights;
    t.w_mix = cardh_w_mix;
    t.w_residual = cardh_w_residual;
    t.w_gelu = cardh_w_gelu;
    t.w_embed = cardh_w_embed;
    t.w_shifted = cardh_w_shifted;
    t.w_logits = cardh_w_logits;
    t.pack = cardh_pack;
    t.bind = cardh_bind;
    t.fold_high = cardh_fold_high;
    t.combine_int8 = cardh_combine_int8;
    t.eq_split = cardh_eq_split;
    t.planes = cardh_planes;
    t.rows_int8 = cardh_rows_int8;
    t.rows_side = cardh_rows_side;
    t.add_words = cardh_add_words;
    t.wl_rms = cardh_wl_rms;
    t.wl_linear = cardh_wl_linear;
    t.wl_qkv = cardh_wl_qkv;
    t.wl_rotate = cardh_wl_rotate;
    t.wl_scores = cardh_wl_scores;
    t.wl_mix = cardh_wl_mix;
    t.wl_quant_at = cardh_wl_quant_at;
    t.wl_gated = cardh_wl_gated;
    t.wl_embed = cardh_wl_embed;
    t.wl_gemm_test = cardh_wl_gemm_test;
    t.claim_tables = cardh_claim_tables;
    return t;
}

extern "C" const CardTable* cardh_table(void) {
    static const CardTable t = make_host();
    return &t;
}

// The size of the table, which the Rust side checks against its own.
extern "C" u64 card_table_size(void) { return sizeof(CardTable); }
// And of an operation of the witness (milestone M39, which made it longer).
extern "C" u64 card_wit_size(void) { return sizeof(CardWit); }
