// The card's build of include/card/: the table of include/card/api.h (`cardd_table`), each function a kernel, or a
// few, over the functions that ffi/host.cpp runs on the host (include/card/passes.cuh, include/card/relations.cuh
// and crates/tensor-gpu/include/zk/). The encoding's kernels, the rows' SHA-256, the reductions of a round and the
// folds are those of crates/tensor-gpu/cuda/bench.cu (milestone M16), copied here with the changes noted beside
// them. Built by NVIDIA's compiler on a rented machine only (build.rs, feature `cuda`); the tests of
// tests/check.rs hold every function to the host's build at small sizes, and tests/engine.rs a proof made with
// this table to the CPU prover's, word for word. No security claim: a function that matches is the same
// arithmetic as the prover's, nothing more.
#include <cuda_runtime.h>

#include <algorithm>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <map>
#include <mutex>
#include <vector>

#include "card/api.h"
#include "card/passes.cuh"
#include "card/trees.cuh"
#include "card/witness.cuh"
#include "zk/encode.cuh"
#include "zk/rounds.cuh"
#include "zk/sha256.cuh"

using namespace card;
using zk::u8;

static_assert(sizeof(CardZIn) == sizeof(ZIn), "CardZIn is card::ZIn");
static_assert(sizeof(CardLIn) == sizeof(LIn), "CardLIn is card::LIn");
static_assert(sizeof(CardKind) == sizeof(Kind), "CardKind is card::Kind");

// ---------------------------------------------------------------------------------------------------------
// Errors and launches

static void ck(cudaError_t e, const char* what, int line) {
    if (e != cudaSuccess) {
        fprintf(stderr, "CUDA error %s at card.cu:%d: %s\n", cudaGetErrorString(e), line, what);
        exit(2);
    }
}
#define CK(x) ck((x), #x, __LINE__)
#define CKL() ck(cudaGetLastError(), "kernel launch", __LINE__)

static u32 grid_for(u64 n, u32 threads, u32 cap = 1u << 20) {
    u64 g = (n + threads - 1) / threads;
    if (g == 0) g = 1;
    return (u32)std::min<u64>(g, cap);
}
#define GRID_STRIDE(i, n) for (u64 i = blockIdx.x * (u64)blockDim.x + threadIdx.x; i < (n); i += (u64)gridDim.x * blockDim.x)

__constant__ u32 d_sha_k[64] = {ZK_SHA256_K_LIST};

// Entry i of a column of `es` bytes an entry: a signed word of 4 bytes stands for x mod g (ffi/host.cpp, `ld`).
__device__ __forceinline__ u64 ld(const void* v, u32 es, u64 i) {
    if (es == 8) return (static_cast<const u64*>(v))[i];
    int32_t x = (static_cast<const int32_t*>(v))[i];
    return x >= 0 ? (u64)x : zk::G - (u64)(-(int64_t)x);
}

static Gl2* ext(u64* p) { return reinterpret_cast<Gl2*>(p); }
static const Gl2* ext(const u64* p) { return reinterpret_cast<const Gl2*>(p); }
static Gl2 at(const u64* w, size_t k) { return Gl2{w[2 * k], w[2 * k + 1]}; }

// Small buffers of the card reused from call to call: the parameters of a pass, the sums of a round's blocks.
struct Scratch {
    void* p = nullptr;
    size_t bytes = 0;
    void* get(size_t want) {
        if (want > bytes) {
            if (p) CK(cudaFree(p));
            bytes = std::max(want, (size_t)1 << 20);
            CK(cudaMalloc(&p, bytes));
        }
        return p;
    }
};
static Scratch g_params, g_partials, g_tables;

// One caller at a time. The scratch buffers above, the encoders' tables and their working buffers are the build's,
// not a caller's: two threads in the table at once would read each other's parameters and sums (the flag of
// `narrow`, a round's sums, an encoder's working buffer). The prover calls the table from one thread; the tests of
// crates/tensor-card ran two at once on a card until milestone M22, whose longer check met it. Every function of
// the table takes this lock for its whole call; what a call leaves to the card's queue is read there before the
// next call's copy, which the default stream orders after it.
static std::recursive_mutex g_one;
#define ONE_CALLER std::lock_guard<std::recursive_mutex> one_caller(g_one)

// ---------------------------------------------------------------------------------------------------------
// Memory. The card's allocations are ordered on the default stream and kept by its pool once freed: the passes
// free and take buffers at every round.

static void init_pool() {
    static bool done = false;
    if (done) return;
    done = true;
    int dev = 0;
    CK(cudaGetDevice(&dev));
    cudaMemPool_t pool;
    CK(cudaDeviceGetDefaultMemPool(&pool, dev));
    uint64_t keep = ~0ull;
    CK(cudaMemPoolSetAttribute(pool, cudaMemPoolAttrReleaseThreshold, &keep));
}

static void* cardd_alloc(u64 bytes) {
    ONE_CALLER;
    init_pool();
    void* p = nullptr;
    CK(cudaMallocAsync(&p, bytes > 0 ? bytes : 8, 0));
    return p;
}
static void cardd_free(void* p) {
    ONE_CALLER;
    if (p) CK(cudaFreeAsync(p, 0));
}
static void cardd_put(void* dev, const void* host, u64 bytes) { ONE_CALLER; CK(cudaMemcpy(dev, host, bytes, cudaMemcpyHostToDevice)); }
static void cardd_get(void* host, const void* dev, u64 bytes) { ONE_CALLER; CK(cudaMemcpy(host, dev, bytes, cudaMemcpyDeviceToHost)); }
static void cardd_copy(void* dst, const void* src, u64 bytes) { ONE_CALLER; CK(cudaMemcpyAsync(dst, src, bytes, cudaMemcpyDeviceToDevice, 0)); }

__global__ void k_fill2(u64* d, u64 n, u64 c0, u64 c1) {
    GRID_STRIDE(i, n) {
        d[2 * i] = c0;
        d[2 * i + 1] = c1;
    }
}
static void cardd_fill2(u64* dev, u64 n, u64 c0, u64 c1) {
    ONE_CALLER;
    k_fill2<<<grid_for(n, 256), 256>>>(dev, n, c0, c1);
    CKL();
}

__global__ void k_widen(u64* dst, const void* src, u32 es, u64 n) {
    GRID_STRIDE(i, n) dst[i] = ld(src, es, i);
}
static void cardd_widen(u64* dst, const void* src, u32 es, u64 n) {
    ONE_CALLER;
    k_widen<<<grid_for(n, 256), 256>>>(dst, src, es, n);
    CKL();
}

__global__ void k_narrow_check(const u64* src, u64 n, u32* bad) {
    GRID_STRIDE(i, n) {
        if (!(src[i] < (1ull << 31) || src[i] >= zk::G - (1ull << 31))) *bad = 1;
    }
}
__global__ void k_narrow(u32* dst, const u64* src, u64 n) {
    GRID_STRIDE(i, n) dst[i] = src[i] < (1ull << 31) ? (u32)src[i] : (u32)(-(int64_t)(zk::G - src[i]));
}
static u32 cardd_narrow(u32* dst, const u64* src, u64 n) {
    ONE_CALLER;
    u32* bad = static_cast<u32*>(g_params.get(4));
    CK(cudaMemsetAsync(bad, 0, 4, 0));
    k_narrow_check<<<grid_for(n, 256), 256>>>(src, n, bad);
    CKL();
    u32 b = 0;
    CK(cudaMemcpy(&b, bad, 4, cudaMemcpyDeviceToHost));
    if (b) return 0;
    k_narrow<<<grid_for(n, 256), 256>>>(dst, src, n);
    CKL();
    return 1;
}

// ---------------------------------------------------------------------------------------------------------
// Folds and the tables of the equality polynomial

__global__ void k_fold(const Gl2* in, Gl2* out, u64 half, Gl2 r) {
    GRID_STRIDE(m, half) out[m] = zk::fold_at(in, m, r);
}
static void cardd_fold(const u64* v, u64 len, const u64* r, u64* out) {
    ONE_CALLER;
    k_fold<<<grid_for(len / 2, 256), 256>>>(ext(v), ext(out), len / 2, at(r, 0));
    CKL();
}

__global__ void k_fold_base(const void* in, u32 es, Gl2* out, u64 half, Gl2 r) {
    GRID_STRIDE(m, half) {
        u64 a = ld(in, es, 2 * m), b = ld(in, es, 2 * m + 1);
        out[m] = zk::e_add(zk::e_base(a), zk::e_mul_base(r, zk::gsub(b, a)));
    }
}
static void cardd_fold_base(const void* v, u32 es, u64 len, const u64* r, u64* out) {
    ONE_CALLER;
    k_fold_base<<<grid_for(len / 2, 256), 256>>>(v, es, ext(out), len / 2, at(r, 0));
    CKL();
}

// The table of eq at k coordinates as the product of two: entry x is lo[x mod 2^m] hi[x >> m], lo the table of
// the first m coordinates and hi of the others times `scale` (poly.rs, eq_table: bit i of x is coordinate i).
// With `add`, added to `out`.
__global__ void k_eq_lohi(Gl2* out, const Gl2* lo, const Gl2* hi, u32 m, u64 n, bool add) {
    GRID_STRIDE(x, n) {
        Gl2 v = zk::e_mul(hi[x >> m], lo[x & ((1ull << m) - 1)]);
        out[x] = add ? zk::e_add(out[x], v) : v;
    }
}
static std::vector<Gl2> eq_host(const u64* z, u32 k, Gl2 scale) {
    std::vector<Gl2> t(1ull << k, zero());
    t[0] = scale;
    for (u32 i = 0; i < k; i++)
        for (u64 x = 0; x < (1ull << i); x++) zk::eq_step(t.data(), x, 1ull << i, at(z, i));
    return t;
}
static void eq_dev(const u64* z, u32 k, Gl2 scale, u64* out, bool add) {
    u32 m = k / 2;
    std::vector<Gl2> lo = eq_host(z, m, one()), hi = eq_host(z + 2 * m, k - m, scale);
    Gl2* d = static_cast<Gl2*>(g_tables.get((lo.size() + hi.size()) * sizeof(Gl2)));
    CK(cudaMemcpy(d, lo.data(), lo.size() * sizeof(Gl2), cudaMemcpyHostToDevice));
    CK(cudaMemcpy(d + lo.size(), hi.data(), hi.size() * sizeof(Gl2), cudaMemcpyHostToDevice));
    u64 n = 1ull << k;
    k_eq_lohi<<<grid_for(n, 256), 256>>>(ext(out), d, d + lo.size(), m, n, add);
    CKL();
}
static void cardd_eq_table(const u64* z, u32 k, u64* out) { ONE_CALLER; eq_dev(z, k, one(), out, false); }
static void cardd_add_eq(u64* w, const u64* point, u32 k, const u64* scale) { ONE_CALLER; eq_dev(point, k, at(scale, 0), w, true); }

__global__ void k_add_at(Gl2* w, u64 i, Gl2 x) { w[i] = zk::e_add(w[i], x); }
static void cardd_add_at(u64* w, u64 i, const u64* x) {
    ONE_CALLER;
    k_add_at<<<1, 1>>>(ext(w), i, at(x, 0));
    CKL();
}

// ---------------------------------------------------------------------------------------------------------
// Rounds: a block's sums, then one block sums the blocks' (bench.cu)

template <int D>
__device__ void block_sum(Gl2 acc[D], Gl2* dst) {
    __shared__ Gl2 sh[256 * D];
#pragma unroll
    for (int x = 0; x < D; x++) sh[threadIdx.x * D + x] = acc[x];
    __syncthreads();
    for (u32 s = blockDim.x / 2; s > 0; s >>= 1) {
        if (threadIdx.x < s)
#pragma unroll
            for (int x = 0; x < D; x++) sh[threadIdx.x * D + x] = zk::e_add(sh[threadIdx.x * D + x], sh[(threadIdx.x + s) * D + x]);
        __syncthreads();
    }
    if (threadIdx.x == 0)
#pragma unroll
        for (int x = 0; x < D; x++) dst[x] = sh[x];
}

template <int D>
__global__ void k_reduce(const Gl2* partials, u32 n, Gl2* out) {
    Gl2 acc[D];
#pragma unroll
    for (int x = 0; x < D; x++) acc[x] = zk::e_zero();
    for (u32 i = threadIdx.x; i < n; i += blockDim.x)
#pragma unroll
        for (int x = 0; x < D; x++) acc[x] = zk::e_add(acc[x], partials[i * D + x]);
    block_sum<D>(acc, out);
}

static const u32 ROUND_GRID = 1024;

// A round's D sums to the host (`out`, 2 D words): the kernel `launch(grid, partials)` writes a block's sums each.
template <int D, class Launch>
static void round_sums(Launch launch, u64 pairs, u64* out, u32 threads = 256) {
    u32 grid = grid_for(pairs, threads, ROUND_GRID);
    Gl2* part = static_cast<Gl2*>(g_partials.get((size_t)(grid + 1) * D * sizeof(Gl2)));
    launch(grid, part);
    CKL();
    k_reduce<D><<<1, 256>>>(part, grid, part + (size_t)grid * D);
    CKL();
    CK(cudaMemcpy(out, part + (size_t)grid * D, D * sizeof(Gl2), cudaMemcpyDeviceToHost));
}

__global__ void k_up(const Gl2* p, const Gl2* q, u64 half, Gl2* pout, Gl2* qout) {
    GRID_STRIDE(y, half) zk::up_at(p, q, half, y, pout, qout);
}
static void cardd_up(const u64* p, const u64* q, u64 half, u64* pout, u64* qout) {
    ONE_CALLER;
    k_up<<<grid_for(half, 256), 256>>>(ext(p), ext(q), half, ext(pout), ext(qout));
    CKL();
}

struct Gkr4 {
    const Gl2* a[4];
};
__global__ void k_gkr_round(const Gl2* eqt, Gkr4 arr, Gl2 lp0, Gl2 lp1, u64 pairs, Gl2* partials) {
    Gl2 lp[2] = {lp0, lp1};
    Gl2 acc[4];
    for (int x = 0; x < 4; x++) acc[x] = zk::e_zero();
    GRID_STRIDE(m, pairs) {
        Gl2 s[4];
        zk::gkr_pair(eqt, arr.a, lp, 1, m, s);
        for (int x = 0; x < 4; x++) acc[x] = zk::e_add(acc[x], s[x]);
    }
    block_sum<4>(acc, &partials[4 * blockIdx.x]);
}
static void cardd_gkr_round(const u64* eqt, u64 pairs, const u64* p0, const u64* p1, const u64* q0, const u64* q1,
                            const u64* lp, u64* out) {
    ONE_CALLER;
    Gkr4 arr{{ext(p0), ext(p1), ext(q0), ext(q1)}};
    Gl2 l0 = at(lp, 0), l1 = at(lp, 1);
    round_sums<4>([&](u32 grid, Gl2* part) { k_gkr_round<<<grid, 256>>>(ext(eqt), arr, l0, l1, pairs, part); }, pairs, out);
}

__global__ void k_product_round(const Gl2* a, const Gl2* b, u64 pairs, Gl2* partials) {
    Gl2 acc[3] = {zk::e_zero(), zk::e_zero(), zk::e_zero()};
    GRID_STRIDE(m, pairs) {
        Gl2 s[3];
        zk::product_pair(a, b, m, s);
        for (int x = 0; x < 3; x++) acc[x] = zk::e_add(acc[x], s[x]);
    }
    block_sum<3>(acc, &partials[3 * blockIdx.x]);
}
static void cardd_product_round(const u64* a, const u64* b, u64 pairs, u64* out) {
    ONE_CALLER;
    round_sums<3>([&](u32 grid, Gl2* part) { k_product_round<<<grid, 256>>>(ext(a), ext(b), pairs, part); }, pairs, out);
}

// bench.cu's k_product_round_base, its column read through `ld`.
__global__ void k_product_round_base(const void* a, u32 es, const Gl2* b, u64 pairs, Gl2* partials) {
    Gl2 acc[3] = {zk::e_zero(), zk::e_zero(), zk::e_zero()};
    GRID_STRIDE(m, pairs) {
        u64 pair[2] = {ld(a, es, 2 * m), ld(a, es, 2 * m + 1)};
        Gl2 s[3];
        zk::product_pair_base(pair, b + 2 * m, 0, s);
        for (int x = 0; x < 3; x++) acc[x] = zk::e_add(acc[x], s[x]);
    }
    block_sum<3>(acc, &partials[3 * blockIdx.x]);
}
static void cardd_product_round_base(const void* a, u32 es, const u64* b, u64 pairs, u64* out) {
    ONE_CALLER;
    round_sums<3>([&](u32 grid, Gl2* part) { k_product_round_base<<<grid, 256>>>(a, es, ext(b), pairs, part); }, pairs, out);
}

// ---------------------------------------------------------------------------------------------------------
// A domain's zero-check round and a lookup argument's leaves: the relations of include/card/relations.cuh

// The parameters of a pass, copied to the card at each call: the kind, the inputs, the indicator, the
// coefficients, gamma and delta's powers.
struct ZeroParams {
    Kind kd;
    u32 n_in, has_ind, degree, n_terms;
    ZIn ind;
    Gl2 gamma;
    Gl2 dpow[MAX_COMPS];
    ZIn ins[MAX_IN];
    // Then n_terms coefficients.
};

constexpr int ZD = 8;  // a round's sums: degree + 1, the degree at most 7 (circuit.rs)

__global__ void __launch_bounds__(128) k_zero_round(const ZeroParams* P, const Gl2* coeff, const u64* eqz, u64 pairs, Gl2* partials) {
    Gl2 acc[ZD];
#pragma unroll
    for (int x = 0; x < ZD; x++) acc[x] = zk::e_zero();
    GRID_STRIDE(m, pairs) {
        zero_pair(P->kd, P->n_in, P->ins, P->has_ind ? &P->ind : nullptr, eqz, m, P->degree, coeff, P->gamma, P->dpow, acc);
    }
    block_sum<ZD>(acc, &partials[ZD * blockIdx.x]);
}

static void cardd_zero_round(const CardKind* kind, u32 n_in, const CardZIn* ins, const CardZIn* ind, const u64* eqz,
                             u64 pairs, u32 degree, const u64* coeff, u32 n_terms, const u64* gamma, const u64* dpow,
                             u64* out) {
    ONE_CALLER;
    if (n_in > MAX_IN || degree + 1 > (u32)ZD) {
        fprintf(stderr, "card: a domain of %u inputs and degree %u is beyond the card's pass\n", n_in, degree);
        exit(2);
    }
    std::vector<u8> buf(sizeof(ZeroParams) + (size_t)n_terms * sizeof(Gl2));
    ZeroParams* P = reinterpret_cast<ZeroParams*>(buf.data());
    memcpy(&P->kd, kind, sizeof(Kind));
    P->n_in = n_in;
    P->has_ind = ind != nullptr;
    P->degree = degree;
    P->n_terms = n_terms;
    if (ind) memcpy(&P->ind, ind, sizeof(ZIn));
    P->gamma = at(gamma, 0);
    for (u32 k = 0; k < MAX_COMPS; k++) P->dpow[k] = at(dpow, k);
    memcpy(P->ins, ins, n_in * sizeof(ZIn));
    memcpy(buf.data() + sizeof(ZeroParams), coeff, (size_t)n_terms * sizeof(Gl2));
    u8* d = static_cast<u8*>(g_params.get(buf.size()));
    CK(cudaMemcpy(d, buf.data(), buf.size(), cudaMemcpyHostToDevice));
    const ZeroParams* dp = reinterpret_cast<const ZeroParams*>(d);
    const Gl2* dc = reinterpret_cast<const Gl2*>(d + sizeof(ZeroParams));
    u64 sums[2 * ZD];
    round_sums<ZD>([&](u32 grid, Gl2* part) { k_zero_round<<<grid, 128>>>(dp, dc, eqz, pairs, part); }, pairs, sums, 128);
    memcpy(out, sums, 2 * (degree + 1) * sizeof(u64));
}

struct LeafParams {
    Kind kd;
    u32 n_in, has_ind, n_look;
    LIn ind;
    Gl2 gamma;
    Gl2 dpow[MAX_COMPS];
    LIn ins[MAX_IN];
    u64 off[64];
    Gl2 tags[64];
};

__global__ void __launch_bounds__(128) k_leaves(const LeafParams* P, u64 size, Gl2* tp, Gl2* tq) {
    GRID_STRIDE(x, size) {
        leaves_at(P->kd, P->n_in, P->ins, P->has_ind ? &P->ind : nullptr, P->n_look, P->off, P->tags, P->gamma, P->dpow, x, tp, tq);
    }
}

static void cardd_leaves(const CardKind* kind, u32 n_in, const CardLIn* ins, const CardLIn* ind, u64 size, u32 n_look,
                         const u64* off, const u64* tags, const u64* gamma, const u64* dpow, u64* tp, u64* tq) {
    ONE_CALLER;
    if (n_in > MAX_IN || n_look > 64) {
        fprintf(stderr, "card: a domain of %u inputs and %u lookups is beyond the card's pass\n", n_in, n_look);
        exit(2);
    }
    LeafParams P;
    memset(&P, 0, sizeof P);
    memcpy(&P.kd, kind, sizeof(Kind));
    P.n_in = n_in;
    P.has_ind = ind != nullptr;
    P.n_look = n_look;
    if (ind) memcpy(&P.ind, ind, sizeof(LIn));
    P.gamma = at(gamma, 0);
    for (u32 k = 0; k < MAX_COMPS; k++) P.dpow[k] = at(dpow, k);
    memcpy(P.ins, ins, n_in * sizeof(LIn));
    for (u32 l = 0; l < n_look; l++) {
        P.off[l] = off[l];
        P.tags[l] = at(tags, l);
    }
    LeafParams* d = static_cast<LeafParams*>(g_params.get(sizeof P));
    CK(cudaMemcpy(d, &P, sizeof P, cudaMemcpyHostToDevice));
    k_leaves<<<grid_for(size, 128), 128>>>(d, size, ext(tp), ext(tq));
    CKL();
}

// ---------------------------------------------------------------------------------------------------------
// The encoding (bench.cu's kernels and Encoder; the column is widened from its words of 4 or 8 bytes first)

template <bool NTT>
__global__ void __launch_bounds__(1024) k_stages(u64* a, u32 logn, u32 t0, u32 S, u32 L, const u64* T, const u64* src, u64 src_len) {
    extern __shared__ u64 sh[];
    const u32 count = 1u << (S + L);
    const u64 b = blockIdx.x;
    const u32 midbits = t0 - L;
    const u64 lowmid = b & ((1ull << midbits) - 1);
    const u64 high = b >> midbits;
    const u64 base = (high << (t0 + S)) | (lowmid << L);
    const u32 lmask = (1u << L) - 1;
    for (u32 k = threadIdx.x; k < count; k += blockDim.x) {
        u64 idx = base | ((u64)(k >> L) << t0) | (k & lmask);
        if (src) {
            u64 r = zk::bitrev(idx, logn);
            sh[k] = r < src_len ? src[r] : 0;
        } else {
            sh[k] = a[idx];
        }
    }
    __syncthreads();
    for (u32 s = 0; s < S; s++) {
        const u32 t = t0 + s, pos = L + s;
        for (u32 q = threadIdx.x; q < count / 2; q += blockDim.x) {
            u32 k0 = ((q >> pos) << (pos + 1)) | (q & ((1u << pos) - 1));
            u32 k1 = k0 | (1u << pos);
            if (NTT) {
                u64 idx0 = base | ((u64)(k0 >> L) << t0) | (k0 & lmask);
                u64 j = idx0 & ((1ull << t) - 1);
                u64 w = T[zk::twiddle_offset(t) + j];
                u64 x = sh[k0], v = zk::gmul(w, sh[k1]);
                sh[k0] = zk::gadd(x, v);
                sh[k1] = zk::gsub(x, v);
            } else {
                sh[k1] = zk::gsub(sh[k1], sh[k0]);
            }
        }
        __syncthreads();
    }
    for (u32 k = threadIdx.x; k < count; k += blockDim.x) {
        u64 idx = base | ((u64)(k >> L) << t0) | (k & lmask);
        a[idx] = sh[k];
    }
}

template <bool NTT>
static void run_stages(u64* a, u32 logn, const u64* T, const u64* src, u64 src_len) {
    u32 t0 = 0;
    while (t0 < logn) {
        u32 S, L;
        if (t0 == 0) {
            S = std::min(11u, logn);
            L = 0;
        } else {
            S = std::min(8u, logn - t0);
            L = std::min(t0, 11u - S);
        }
        u32 count = 1u << (S + L);
        u64 blocks = 1ull << (logn - S - L);
        u32 threads = std::max(1u, std::min(1024u, count / 2));
        k_stages<NTT><<<(u32)blocks, threads, count * sizeof(u64)>>>(a, logn, t0, S, L, T, t0 == 0 ? src : nullptr, src_len);
        CKL();
        t0 += S;
    }
}

__global__ void k_twiddles(u64* T, u32 logn, const u64* roots) {
    u64 total = (1ull << logn) - 1;
    GRID_STRIDE(idx, total) {
        u64 v = idx + 1;
        u32 t = 63 - __clzll(v);
        T[idx] = zk::gpow(roots[t], v - (1ull << t));
    }
}

struct Encoder {
    u32 h;
    u64* tw = nullptr;
    u64* roots = nullptr;
    u64* tmp = nullptr;
    explicit Encoder(u32 h_) : h(h_) {
        std::vector<u64> r(h + 1);
        for (u32 t = 0; t <= h; t++) r[t] = zk::root_of_unity(t + 1);
        CK(cudaMalloc(&roots, r.size() * sizeof(u64)));
        CK(cudaMemcpy(roots, r.data(), r.size() * sizeof(u64), cudaMemcpyHostToDevice));
        CK(cudaMalloc(&tw, (2ull << h) * sizeof(u64)));
        CK(cudaMalloc(&tmp, (1ull << h) * sizeof(u64)));
        if (h + 1 > 0) {
            k_twiddles<<<grid_for(2ull << h, 256, 1 << 16), 256>>>(tw, h + 1, roots);
            CKL();
        }
        CK(cudaDeviceSynchronize());
    }
    // ntt.rs, encode: 2^h values to 2^(h+1); the column first widened to words of 8 bytes.
    void encode(const void* col, u32 es, u64* out) {
        k_widen<<<grid_for(1ull << h, 256), 256>>>(tmp, col, es, 1ull << h);
        CKL();
        run_stages<false>(tmp, h, nullptr, nullptr, 0);
        run_stages<true>(out, h + 1, tw, tmp, 1ull << h);
    }
};

static Encoder& encoder(u32 h) {
    static std::map<u32, Encoder*> all;
    auto it = all.find(h);
    if (it != all.end()) return *it->second;
    Encoder* e = new Encoder(h);
    all[h] = e;
    return *e;
}

static void cardd_encode(const void* col, u32 es, u32 h, u64* out) { ONE_CALLER; encoder(h).encode(col, es, out); }

__global__ void k_split(const Gl2* g, u64* a, u64* b, u64 n) {
    GRID_STRIDE(i, n) {
        a[i] = g[i].c0;
        b[i] = g[i].c1;
    }
}
__global__ void k_join(const u64* a, const u64* b, Gl2* out, u64 n) {
    GRID_STRIDE(i, n) out[i] = Gl2{a[i], b[i]};
}
// commit.rs, encode2: each of the two parts encoded.
static void cardd_encode2(const u64* g, u32 h, u64* out) {
    ONE_CALLER;
    u64 n = 1ull << h;
    u64 *a, *b, *ea, *eb;
    CK(cudaMallocAsync(&a, n * 8, 0));
    CK(cudaMallocAsync(&b, n * 8, 0));
    CK(cudaMallocAsync(&ea, 2 * n * 8, 0));
    CK(cudaMallocAsync(&eb, 2 * n * 8, 0));
    k_split<<<grid_for(n, 256), 256>>>(ext(g), a, b, n);
    CKL();
    encoder(h).encode(a, 8, ea);
    encoder(h).encode(b, 8, eb);
    k_join<<<grid_for(2 * n, 256), 256>>>(ea, eb, ext(out), 2 * n);
    CKL();
    CK(cudaFreeAsync(a, 0));
    CK(cudaFreeAsync(b, 0));
    CK(cudaFreeAsync(ea, 0));
    CK(cudaFreeAsync(eb, 0));
}

// ---------------------------------------------------------------------------------------------------------
// The rows' SHA-256 (bench.cu's kernels, a state a leaf: leaf `leaf` reads entry (leaf >> 1) + (leaf & 1) 2^h of
// each codeword, as commit.rs does)

struct Cols8 {
    const u64* p[8];
};

__global__ void k_sha_init(u32* states, u64 n) {
    GRID_STRIDE(j, n) zk::sha256_init(&states[8 * j]);
}
static void cardd_sha_init(u32* states, u64 n) {
    ONE_CALLER;
    k_sha_init<<<grid_for(n, 256), 256>>>(states, n);
    CKL();
}

__global__ void k_sha_rows(Cols8 c, u32 g, u32 last, u64 total, u32* states, u64 size, u64 half) {
    GRID_STRIDE(leaf, size) {
        u64 j = (leaf >> 1) + (leaf & 1) * half;
        u64 rem[8];
        for (u32 i = 0; i < g; i++) rem[i] = c.p[i][j];
        u32 st[8];
#pragma unroll
        for (int i = 0; i < 8; i++) st[i] = states[8 * leaf + i];
        if (g == 8) {
            u32 block[16];
#pragma unroll
            for (int i = 0; i < 8; i++) zk::sha256_words_of(rem[i], &block[2 * i]);
            zk::sha256_compress(st, block, d_sha_k);
            if (last) zk::sha256_row_final(st, rem, 0, total, d_sha_k);
        } else {
            zk::sha256_row_final(st, rem, (int)g, total, d_sha_k);
        }
#pragma unroll
        for (int i = 0; i < 8; i++) states[8 * leaf + i] = st[i];
    }
}
static void cardd_sha_rows(u32* states, u32 h, const u64* const* cws, u32 g, u32 last, u64 total_cols) {
    ONE_CALLER;
    Cols8 c;
    for (u32 i = 0; i < 8; i++) c.p[i] = i < g ? cws[i] : nullptr;
    u64 size = 2ull << h;
    k_sha_rows<<<grid_for(size, 256), 256>>>(c, g, last, total_cols, states, size, size / 2);
    CKL();
}

// ---------------------------------------------------------------------------------------------------------
// The opening

__global__ void k_axpy_base(Gl2* g, const void* col, u32 es, u64 n, Gl2 k) {
    GRID_STRIDE(i, n) g[i] = zk::e_add(g[i], zk::e_mul_base(k, ld(col, es, i)));
}
static void cardd_axpy_base(u64* g, const void* col, u32 es, u64 n, const u64* k) {
    ONE_CALLER;
    k_axpy_base<<<grid_for(n, 256), 256>>>(ext(g), col, es, n, at(k, 0));
    CKL();
}

// bench.cu's k_codeword_fold: a thread takes 16 consecutive positions.
__global__ void k_codeword_fold(const Gl2* prev, Gl2* next, u64 half, Gl2 r, u64 wk) {
    GRID_STRIDE(c, (half + 15) / 16) {
        u64 j0 = 16 * c;
        u64 y = zk::gpow(wk, j0);
        for (u64 j = j0; j < j0 + 16 && j < half; j++) {
            next[j] = zk::fold_pair(prev[j], prev[j + half], r, y);
            y = zk::gmul(y, wk);
        }
    }
}
static void cardd_fold_layer(const u64* prev, u64 half, const u64* r, const u64* wk, u64* next) {
    ONE_CALLER;
    k_codeword_fold<<<grid_for((half + 15) / 16, 256), 256>>>(ext(prev), ext(next), half, at(r, 0), wk[0]);
    CKL();
}

__global__ void k_gather(const u64* cw, const u64* idx, u32 n, u64* out) {
    GRID_STRIDE(q, n) out[q] = cw[idx[q]];
}
static void cardd_gather(const u64* cw, const u64* idx, u32 n, u64* out) {
    ONE_CALLER;
    u64* d = static_cast<u64*>(g_params.get(2 * (size_t)n * sizeof(u64)));
    CK(cudaMemcpy(d, idx, n * sizeof(u64), cudaMemcpyHostToDevice));
    k_gather<<<grid_for(n, 256), 256>>>(cw, d, n, d + n);
    CKL();
    CK(cudaMemcpy(out, d + n, n * sizeof(u64), cudaMemcpyDeviceToHost));
}

// ---------------------------------------------------------------------------------------------------------
// The cells read through a map, and the uses of the tables' rows (milestone M22: what the host laid out and
// counted before)

static_assert(sizeof(CardChunk) == sizeof(Chunk) && sizeof(CardSeg) == sizeof(Seg), "CardChunk and CardSeg are card's");
static_assert(sizeof(CardBox) == sizeof(GBox) && sizeof(CardGather) == sizeof(GatherParams), "CardBox and CardGather are card's");
static_assert(sizeof(CardCounts) == sizeof(CountTabs), "CardCounts is card::CountTabs");

__global__ void k_gather_in(const GatherParams* P, const GBox* boxes, u64 n, u64* out) {
    GRID_STRIDE(y, n) out[y] = gather_at(*P, boxes, y);
}
static void cardd_gather_in(const CardGather* g, const CardBox* boxes, u64 n, u64* out) {
    ONE_CALLER;
    size_t bytes = sizeof(GatherParams) + (size_t)g->n_boxes * sizeof(GBox);
    std::vector<u8> buf(bytes);
    memcpy(buf.data(), g, sizeof(GatherParams));
    if (g->n_boxes > 0) memcpy(buf.data() + sizeof(GatherParams), boxes, (size_t)g->n_boxes * sizeof(GBox));
    u8* d = static_cast<u8*>(g_params.get(bytes));
    CK(cudaMemcpy(d, buf.data(), bytes, cudaMemcpyHostToDevice));
    k_gather_in<<<grid_for(n, 256), 256>>>(reinterpret_cast<const GatherParams*>(d),
                                           reinterpret_cast<const GBox*>(d + sizeof(GatherParams)), n, out);
    CKL();
}

struct CollectParams {
    Kind kd;
    u32 n_in, has_ind;
    LIn ind;
    CountTabs T;
    LIn ins[MAX_IN];
    u32 bad;
};

__global__ void __launch_bounds__(128) k_collect(CollectParams* P, u64 size) {
    bool bad = false;
    GRID_STRIDE(x, size) {
        if (collect_at(P->kd, P->n_in, P->ins, P->has_ind ? &P->ind : nullptr, P->T, x)) bad = true;
    }
    if (bad) P->bad = 1;
}

static u32 cardd_collect(const CardKind* kind, u32 n_in, const CardLIn* ins, const CardLIn* ind, u64 size,
                         const CardCounts* c) {
    ONE_CALLER;
    if (n_in > MAX_IN) {
        fprintf(stderr, "card: a domain of %u inputs is beyond the card's pass\n", n_in);
        exit(2);
    }
    CollectParams P;
    memset(&P, 0, sizeof P);
    memcpy(&P.kd, kind, sizeof(Kind));
    P.n_in = n_in;
    P.has_ind = ind != nullptr;
    if (ind) memcpy(&P.ind, ind, sizeof(LIn));
    memcpy(&P.T, c, sizeof(CountTabs));
    memcpy(P.ins, ins, n_in * sizeof(LIn));
    CollectParams* d = static_cast<CollectParams*>(g_params.get(sizeof P));
    CK(cudaMemcpy(d, &P, sizeof P, cudaMemcpyHostToDevice));
    k_collect<<<grid_for(size, 128), 128>>>(d, size);
    CKL();
    u32 bad = 0;
    CK(cudaMemcpy(&bad, &d->bad, sizeof bad, cudaMemcpyDeviceToHost));
    return bad;
}

static void cardd_zero(u64* dev, u64 n) { ONE_CALLER; CK(cudaMemsetAsync(dev, 0, n * sizeof(u64), 0)); }

// ---------------------------------------------------------------------------------------------------------
// The Merkle trees (milestone M36): the permutation's constants in the card's constant memory, put there when they
// change; a thread a leaf or a node.

__constant__ PermConsts d_perm;
struct DevPerm {
    __device__ __forceinline__ void operator()(u32 s[16]) const { perm_permute(s, d_perm); }
};
static void set_perm(const CardPerm* perm) {
    static PermConsts held;
    static bool any = false;
    PermConsts k = perm_consts(*perm);
    if (any && memcmp(&k, &held, sizeof k) == 0) return;
    // The kernels launched before this read the constants before: they end first.
    CK(cudaDeviceSynchronize());
    CK(cudaMemcpyToSymbol(d_perm, &k, sizeof k));
    held = k;
    any = true;
}

template <class P>
__global__ void k_tree_perm(P p, u32* states, u64 n) {
    GRID_STRIDE(i, n) {
        u32 s[16];
#pragma unroll
        for (int k = 0; k < 16; k++) s[k] = states[16 * i + k];
        p(s);
#pragma unroll
        for (int k = 0; k < 16; k++) states[16 * i + k] = s[k];
    }
}
template <class P>
__global__ void k_tree_rows(P p, const u32* states, u64 n, u32* out) {
    GRID_STRIDE(i, n) zk::leaf_of_sha(p, states + 8 * i, out + 8 * i);
}
template <class P>
__global__ void k_tree_pairs(P p, const u64* v, u64 half, u64 from, u64 n, u32* out) {
    GRID_STRIDE(i, n) pair_leaf(p, v, half, from + i, out + 8 * i);
}
template <class P>
__global__ void k_tree_nodes(P p, const u32* below, u64 n, u32* out) {
    GRID_STRIDE(i, n) zk::compress(p, below + 16 * i, below + 16 * i + 8, out + 8 * i);
}

static void cardd_tree_perm(const CardPerm* perm, u32* states, u64 n) {
    ONE_CALLER;
    if (perm->kind == 0) {
        k_tree_perm<<<grid_for(n, 256), 256>>>(zk::StandIn{}, states, n);
    } else {
        set_perm(perm);
        k_tree_perm<<<grid_for(n, 256), 256>>>(DevPerm{}, states, n);
    }
    CKL();
}
static void cardd_tree_rows(const CardPerm* perm, const u32* states, u64 n, u32* out) {
    ONE_CALLER;
    if (perm->kind == 0) {
        k_tree_rows<<<grid_for(n, 256), 256>>>(zk::StandIn{}, states, n, out);
    } else {
        set_perm(perm);
        k_tree_rows<<<grid_for(n, 256), 256>>>(DevPerm{}, states, n, out);
    }
    CKL();
}
static void cardd_tree_pairs(const CardPerm* perm, const u64* v, u64 half, u64 from, u64 n, u32* out) {
    ONE_CALLER;
    if (perm->kind == 0) {
        k_tree_pairs<<<grid_for(n, 256), 256>>>(zk::StandIn{}, v, half, from, n, out);
    } else {
        set_perm(perm);
        k_tree_pairs<<<grid_for(n, 256), 256>>>(DevPerm{}, v, half, from, n, out);
    }
    CKL();
}
static void cardd_tree_nodes(const CardPerm* perm, const u32* below, u64 n, u32* out) {
    ONE_CALLER;
    if (perm->kind == 0) {
        k_tree_nodes<<<grid_for(n, 256), 256>>>(zk::StandIn{}, below, n, out);
    } else {
        set_perm(perm);
        k_tree_nodes<<<grid_for(n, 256), 256>>>(DevPerm{}, below, n, out);
    }
    CKL();
}

// ---------------------------------------------------------------------------------------------------------
// The witness's operations (milestone M36; include/card/witness.cuh): a pass a kernel, a thread an index; a pass over
// rows, where a thread runs along its row, in blocks of 32 threads, so that a few hundred rows reach many of the card's
// processors.

template <class F>
__global__ void k_pass(F f, u64 n) {
    GRID_STRIDE(i, n) f(i);
}
struct OnCard {
    template <class F>
    void operator()(u64 n, const F& f) const {
        k_pass<<<grid_for(n, 256), 256>>>(f, n);
        CKL();
    }
    template <class F>
    void rows(u64 n, const F& f) const {
        k_pass<<<grid_for(n, 32), 32>>>(f, n);
        CKL();
    }
};
static void cardd_w_shifts(const CardWit* a) {
    ONE_CALLER;
    wit::w_shifts(OnCard{}, *a);
}
static void cardd_w_linear(const CardWit* a) {
    ONE_CALLER;
    wit::w_linear(OnCard{}, *a);
}
static void cardd_w_norm(const CardWit* a) {
    ONE_CALLER;
    wit::w_norm(OnCard{}, *a);
}
static void cardd_w_quantise(const CardWit* a) {
    ONE_CALLER;
    wit::w_quantise(OnCard{}, *a);
}
static void cardd_w_requant(const CardWit* a) {
    ONE_CALLER;
    wit::w_requant(OnCard{}, *a);
}
static void cardd_w_scores(const CardWit* a) {
    ONE_CALLER;
    wit::w_scores(OnCard{}, *a);
}
static void cardd_w_weights(const CardWit* a) {
    ONE_CALLER;
    wit::w_weights(OnCard{}, *a);
}
static void cardd_w_mix(const CardWit* a) {
    ONE_CALLER;
    wit::w_mix(OnCard{}, *a);
}
static void cardd_w_residual(const CardWit* a) {
    ONE_CALLER;
    wit::w_residual(OnCard{}, *a);
}
static void cardd_w_gelu(const CardWit* a) {
    ONE_CALLER;
    wit::w_gelu(OnCard{}, *a);
}
static void cardd_w_embed(const CardWit* a) {
    ONE_CALLER;
    wit::w_embed(OnCard{}, *a);
}
static void cardd_w_shifted(const CardWit* a) {
    ONE_CALLER;
    wit::w_shifted(OnCard{}, *a);
}
static void cardd_w_logits(const CardWit* a) {
    ONE_CALLER;
    wit::w_logits(OnCard{}, *a);
}

// ---------------------------------------------------------------------------------------------------------
// The table

static CardTable make_card() {
    CardTable t;
    t.alloc = cardd_alloc;
    t.free = cardd_free;
    t.put = cardd_put;
    t.get = cardd_get;
    t.copy = cardd_copy;
    t.fill2 = cardd_fill2;
    t.widen = cardd_widen;
    t.narrow = cardd_narrow;
    t.fold = cardd_fold;
    t.fold_base = cardd_fold_base;
    t.eq_table = cardd_eq_table;
    t.add_eq = cardd_add_eq;
    t.add_at = cardd_add_at;
    t.up = cardd_up;
    t.gkr_round = cardd_gkr_round;
    t.product_round = cardd_product_round;
    t.product_round_base = cardd_product_round_base;
    t.zero_round = cardd_zero_round;
    t.leaves = cardd_leaves;
    t.encode = cardd_encode;
    t.encode2 = cardd_encode2;
    t.sha_init = cardd_sha_init;
    t.sha_rows = cardd_sha_rows;
    t.axpy_base = cardd_axpy_base;
    t.fold_layer = cardd_fold_layer;
    t.gather = cardd_gather;
    t.gather_in = cardd_gather_in;
    t.collect = cardd_collect;
    t.zero = cardd_zero;
    t.tree_perm = cardd_tree_perm;
    t.tree_rows = cardd_tree_rows;
    t.tree_pairs = cardd_tree_pairs;
    t.tree_nodes = cardd_tree_nodes;
    t.w_shifts = cardd_w_shifts;
    t.w_linear = cardd_w_linear;
    t.w_norm = cardd_w_norm;
    t.w_quantise = cardd_w_quantise;
    t.w_requant = cardd_w_requant;
    t.w_scores = cardd_w_scores;
    t.w_weights = cardd_w_weights;
    t.w_mix = cardd_w_mix;
    t.w_residual = cardd_w_residual;
    t.w_gelu = cardd_w_gelu;
    t.w_embed = cardd_w_embed;
    t.w_shifted = cardd_w_shifted;
    t.w_logits = cardd_w_logits;
    return t;
}

extern "C" const CardTable* cardd_table(void) {
    static const CardTable t = make_card();
    return &t;
}

// The card's name and memory, for the record: writes up to `cap` bytes of the name.
extern "C" u64 cardd_info(char* name, u64 cap) {
    cudaDeviceProp p;
    CK(cudaGetDeviceProperties(&p, 0));
    snprintf(name, cap, "%s", p.name);
    return (u64)p.totalGlobalMem;
}

// Waits for the card's work, for a time taken of it.
extern "C" void cardd_sync(void) { CK(cudaDeviceSynchronize()); }

// The most memory the pool of the passes' buffers held at once, in bytes.
extern "C" u64 cardd_peak(void) {
    int dev = 0;
    CK(cudaGetDevice(&dev));
    cudaMemPool_t pool;
    CK(cudaDeviceGetDefaultMemPool(&pool, dev));
    uint64_t high = 0;
    CK(cudaMemPoolGetAttribute(pool, cudaMemPoolAttrUsedMemHigh, &high));
    return (u64)high;
}
