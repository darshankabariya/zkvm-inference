// The card's build of include/card/: the table of include/card/api.h (`cardd_table`), each function a kernel, or a
// few, over the functions that ffi/host.cpp runs on the host (include/card/passes.cuh, include/card/relations.cuh
// and crates/tensor-gpu/include/zk/). The encoding's kernels, the rows' SHA-256, the reductions of a round and the
// folds are those of crates/tensor-gpu/cuda/bench.cu (milestone M16), copied here with the changes noted beside
// them. Built by NVIDIA's compiler on a rented machine only (build.rs, feature `cuda`); the tests of
// tests/check.rs hold every function to the host's build at small sizes, and tests/engine.rs a proof made with
// this table to the CPU prover's, word for word. No security claim: a function that matches is the same
// arithmetic as the prover's, nothing more.
#include <cublas_v2.h>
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
#include "card/lwitness.cuh"
#include "card/batching.cuh"
#include "zk/encode.cuh"
#include "zk/rounds.cuh"
#include "zk/sha256.cuh"

using namespace card;
using zk::u8;

static_assert(sizeof(CardZIn) == sizeof(ZIn), "CardZIn is card::ZIn");
static_assert(sizeof(CardLIn) == sizeof(LIn), "CardLIn is card::LIn");
static_assert(sizeof(CardKind) == sizeof(Kind), "CardKind is card::Kind");
static_assert(sizeof(CardCUnit) == sizeof(CUnit) && sizeof(CardCClaim) == sizeof(CClaim) && sizeof(CardCTab) == sizeof(CTab),
              "CardCUnit, CardCClaim and CardCTab are card::CUnit, card::CClaim and card::CTab");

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

// Entry i of a column of the class of code `es` (include/card/passes.cuh, `cell`; ffi/host.cpp, `ld`).
__device__ __forceinline__ u64 ld(const void* v, u32 es, u64 i) { return cell(v, es, i); }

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
    // Milestone M40: the buffer freed (made again when next asked for); its bytes.
    u64 release() {
        u64 had = bytes;
        if (p) CK(cudaFree(p));
        p = nullptr;
        bytes = 0;
        return had;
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

// Milestone M38: n elements packed at the class of code `es` (include/card/passes.cuh, `pack_at`); the number of
// values outside it, each written as zero.
__global__ void k_pack(void* dst, const u64* src, u32 es, u64 n, unsigned long long* bad) {
    GRID_STRIDE(i, n) {
        if (!pack_at(dst, src, es, i)) atomicAdd(bad, 1ull);
    }
}
static u64 cardd_pack(void* dst, const u64* src, u32 es, u64 n) {
    ONE_CALLER;
    unsigned long long* bad = static_cast<unsigned long long*>(g_params.get(8));
    CK(cudaMemsetAsync(bad, 0, 8, 0));
    k_pack<<<grid_for(n, 256), 256>>>(dst, src, es, n, bad);
    CKL();
    unsigned long long b = 0;
    CK(cudaMemcpy(&b, bad, 8, cudaMemcpyDeviceToHost));
    return b;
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
    // Milestone M40: its three buffers freed; their bytes.
    u64 release() {
        u64 had = ((u64)h + 1 + (2ull << h) + (1ull << h)) * sizeof(u64);
        CK(cudaFree(roots));
        CK(cudaFree(tw));
        CK(cudaFree(tmp));
        roots = tw = tmp = nullptr;
        return had;
    }
};

// The encoders made so far, one a height; at file scope since milestone M40, so that they can be given back.
static std::map<u32, Encoder*> g_encoders;

static Encoder& encoder(u32 h) {
    auto it = g_encoders.find(h);
    if (it != g_encoders.end()) return *it->second;
    Encoder* e = new Encoder(h);
    g_encoders[h] = e;
    return *e;
}

// Milestone M40: every encoder freed, made again when next asked for; their bytes.
static u64 release_encoders() {
    u64 had = 0;
    for (auto& kv : g_encoders) {
        had += kv.second->release();
        delete kv.second;
    }
    g_encoders.clear();
    return had;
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

// Milestone M38: a product's operand bound to the output's point (include/card/passes.cuh, `bind_sum`). A block an
// index x, its threads over the settings o, where they are many; a thread an index where they are few.
__global__ void k_bind_wide(const BindParams* P, const GBox* boxes, u64 n, Gl2* out) {
    for (u64 x = blockIdx.x; x < n; x += gridDim.x) {
        Gl2 acc[1] = {bind_sum(*P, boxes, x, threadIdx.x, blockDim.x)};
        Gl2 s[1];
        block_sum<1>(acc, s);
        if (threadIdx.x == 0) out[x] = zk::e_add(out[x], zk::e_mul_base(s[0], P->coeff));
        __syncthreads();
    }
}
__global__ void k_bind_narrow(const BindParams* P, const GBox* boxes, u64 n, Gl2* out) {
    GRID_STRIDE(x, n) out[x] = zk::e_add(out[x], zk::e_mul_base(bind_sum(*P, boxes, x, 0, 1), P->coeff));
}
static void cardd_bind(const CardBind* b, const CardBox* boxes, u64 n, u64* out) {
    ONE_CALLER;
    size_t bytes = sizeof(BindParams) + (size_t)b->g.n_boxes * sizeof(GBox);
    std::vector<u8> buf(bytes);
    memcpy(buf.data(), b, sizeof(BindParams));
    if (b->g.n_boxes > 0) memcpy(buf.data() + sizeof(BindParams), boxes, (size_t)b->g.n_boxes * sizeof(GBox));
    u8* d = static_cast<u8*>(g_params.get(bytes));
    CK(cudaMemcpy(d, buf.data(), bytes, cudaMemcpyHostToDevice));
    const BindParams* P = reinterpret_cast<const BindParams*>(d);
    const GBox* bx = reinterpret_cast<const GBox*>(d + sizeof(BindParams));
    if (b->n_o >= 6)
        k_bind_wide<<<(u32)(n < 65535 ? n : 65535), 256>>>(P, bx, n, ext(out));
    else
        k_bind_narrow<<<grid_for(n, 256), 256>>>(P, bx, n, ext(out));
    CKL();
}

// Milestone M38: a segment folded on its high variables (api.h, fold_high): a thread an entry y and a run of `per`
// settings z, then the runs summed. Neighbouring threads read neighbouring entries.
__global__ void k_fold_high(const void* col, u32 es, u64 off, u32 j, u64 nz, u64 per, u64 runs, const Gl2* eq, Gl2* part) {
    u64 ny = 1ull << j;
    GRID_STRIDE(i, ny * runs) {
        u64 y = i & (ny - 1), q = i >> j;
        Gl2 acc = zk::e_zero();
        u64 end = (q + 1) * per < nz ? (q + 1) * per : nz;
        for (u64 z = q * per; z < end; z++) {
            u64 v = ld(col, es, off + y + (z << j));
            if (v != 0) acc = zk::e_add(acc, zk::e_mul_base(eq[z], v));
        }
        part[i] = acc;
    }
}
__global__ void k_sum_runs(const Gl2* part, u64 ny, u64 runs, Gl2* out) {
    GRID_STRIDE(y, ny) {
        Gl2 acc = zk::e_zero();
        for (u64 q = 0; q < runs; q++) acc = zk::e_add(acc, part[q * ny + y]);
        out[y] = acc;
    }
}
static void cardd_fold_high(const void* col, u32 es, u64 off, u32 j, u32 log, const u64* eq, u64* out) {
    ONE_CALLER;
    u64 ny = 1ull << j, nz = 1ull << (log - j);
    // About 2^20 threads, each over a run of z.
    u64 runs = (1ull << 20) >> (j < 20 ? j : 20);
    if (runs > nz) runs = nz;
    if (runs < 1) runs = 1;
    u64 per = (nz + runs - 1) / runs;
    runs = (nz + per - 1) / per;
    Gl2* part = static_cast<Gl2*>(g_partials.get((size_t)(runs * ny) * sizeof(Gl2)));
    k_fold_high<<<grid_for(ny * runs, 256), 256>>>(col, es, off, j, nz, per, runs, ext(eq), part);
    CKL();
    k_sum_runs<<<grid_for(ny, 256), 256>>>(part, ny, runs, ext(out));
    CKL();
}

// Milestone M41: the claims' tables of one column (include/card/batching.cuh), in place of milestone M38's
// fold_high, eq_table and add_eq a claim, whose sums of the runs (k_sum_runs) took 2^j threads, each adding up to
// 2^(20 - j) values one after another. Here: each unit's eq tables, a block a unit; each tile's 2^j sums, a block a
// tile, its threads over y and z, the values of eq at a chunk of z in shared memory, the lanes added in shared memory;
// then a thread an entry of a unit for the tiles' sums and for the weights.
__global__ void k_ct_tabs(CTab a) {
    const CUnit U = a.units[blockIdx.x];
    Gl2* t = reinterpret_cast<Gl2*>(a.tabs) + U.tab;
    for (u64 i = threadIdx.x; i < ct_tab_len(U); i += blockDim.x) t[i] = ct_tab_entry(a, U, i);
}
constexpr u32 CT_THREADS = 256, CT_CHUNK = 1024;
__global__ void __launch_bounds__(CT_THREADS) k_ct_fold(const void* col, u32 es, CTab a) {
    __shared__ Gl2 e[CT_CHUNK];
    __shared__ Gl2 red[CT_THREADS];
    const u32 tile = blockIdx.x;
    const CUnit U = a.units[a.tiles[tile]];
    const u64 ny = 1ull << a.j, z0 = ct_tile_first(U, tile), zn = ct_tile_len(U);
    // A strip of `width` entries y at a time, `lanes` threads an entry, each over every lanes-th z of a chunk.
    const u64 width = ny < CT_THREADS ? ny : CT_THREADS, lanes = CT_THREADS / width;
    const u64 ly = threadIdx.x % width, lane = threadIdx.x / width;
    Gl2* part = reinterpret_cast<Gl2*>(a.part) + (u64)tile * ny;
    for (u64 y0 = 0; y0 < ny; y0 += width) {
        Gl2 acc = zk::e_zero();
        for (u64 c0 = 0; c0 < zn; c0 += CT_CHUNK) {
            const u64 nc = zn - c0 < CT_CHUNK ? zn - c0 : CT_CHUNK;
            __syncthreads();
            for (u64 i = threadIdx.x; i < nc; i += CT_THREADS) e[i] = ct_eq_high(a, U, z0 + c0 + i);
            __syncthreads();
            for (u64 i = lane; i < nc; i += lanes) acc = ct_term(col, es, U, a.j, y0 + ly, z0 + c0 + i, e[i], acc);
        }
        red[threadIdx.x] = acc;
        __syncthreads();
        for (u64 s = CT_THREADS / 2; s >= width; s >>= 1) {
            if (threadIdx.x < s) red[threadIdx.x] = zk::e_add(red[threadIdx.x], red[threadIdx.x + s]);
            __syncthreads();
        }
        if (threadIdx.x < width) part[y0 + threadIdx.x] = red[threadIdx.x];
        __syncthreads();
    }
}
__global__ void k_ct_sums(CTab a) {
    const u64 ny = 1ull << a.j;
    GRID_STRIDE(i, (u64)a.n_units * ny) ct_sum_at(a, i >> a.j, i & (ny - 1));
}
__global__ void k_ct_weights(CTab a) {
    const u64 ny = 1ull << a.j;
    GRID_STRIDE(i, (u64)a.n_units * ny) ct_weight_at(a, i >> a.j, i & (ny - 1));
}
static void cardd_claim_tables(const void* col, u32 es, const CardCTab* ca) {
    ONE_CALLER;
    const CTab a = *reinterpret_cast<const CTab*>(ca);
    if (a.n_units == 0) return;
    const u64 n = (u64)a.n_units << a.j;
    k_ct_tabs<<<a.n_units, 256>>>(a);
    CKL();
    k_ct_fold<<<a.n_tiles, CT_THREADS>>>(col, es, a);
    CKL();
    k_ct_sums<<<grid_for(n, 256), 256>>>(a);
    CKL();
    k_ct_weights<<<grid_for(n, 256), 256>>>(a);
    CKL();
}

// Milestone M38: R's combined column from its int8 copy (api.h, combine_int8), a thread an entry.
__global__ void k_combine_int8(Gl2* g, const int8_t* const* cols, u32 ncols, u64 n, const Gl2* k) {
    GRID_STRIDE(i, n) {
        Gl2 acc = g[i];
        for (u32 c = 0; c < ncols; c++) {
            int v = cols[c][i];
            if (v != 0) acc = zk::e_add(acc, zk::e_mul_base(k[c], of_int(v)));
        }
        g[i] = acc;
    }
}
static void cardd_combine_int8(u64* g, const void* const* cols, u32 ncols, u64 n, const u64* k) {
    ONE_CALLER;
    size_t pb = (size_t)ncols * sizeof(void*), kb = (size_t)ncols * 2 * sizeof(u64);
    u8* d = static_cast<u8*>(g_params.get(pb + kb));
    CK(cudaMemcpy(d, cols, pb, cudaMemcpyHostToDevice));
    CK(cudaMemcpy(d + pb, k, kb, cudaMemcpyHostToDevice));
    k_combine_int8<<<grid_for(n, 256), 256>>>(ext(g), reinterpret_cast<const int8_t* const*>(d), ncols, n,
                                              reinterpret_cast<const Gl2*>(d + pb));
    CKL();
}

// Milestone M38: R's queried rows by int8 products (api.h, eq_split, planes, rows_int8, rows_side). The powers
// z_b = x^(2^b) of each query's point, b from 1 to h - 1, on the host; then elo and ehi a thread an entry.
__global__ void k_eq_split(const u64* zs, u32 nq, u32 h, u32 lo, u64* elo, u64* ehi) {
    const u32 zn = h - 1, hi = zn - lo;
    const u64 nlo = (u64)nq << lo, nhi = (u64)nq << hi;
    GRID_STRIDE(i, nlo + nhi) {
        if (i < nlo) {
            elo[i] = eq_entry(zs + (i >> lo) * zn, lo, i & ((1ull << lo) - 1));
        } else {
            const u64 j = i - nlo;
            ehi[j] = eq_entry(zs + (j >> hi) * zn + lo, hi, j & ((1ull << hi) - 1));
        }
    }
}
static void cardd_eq_split(const u64* xs, u32 nq, u32 h, u32 lo, u64* elo, u64* ehi) {
    ONE_CALLER;
    const u32 zn = h - 1;
    std::vector<u64> zs((size_t)nq * zn + 1);
    for (u32 q = 0; q < nq; q++) {
        u64 z = zk::gmul(xs[q], xs[q]);
        for (u32 b = 0; b < zn; b++) {
            zs[(size_t)q * zn + b] = z;
            z = zk::gmul(z, z);
        }
    }
    u64* d = static_cast<u64*>(g_params.get(zs.size() * sizeof(u64)));
    CK(cudaMemcpy(d, zs.data(), zs.size() * sizeof(u64), cudaMemcpyHostToDevice));
    const u64 n = ((u64)nq << lo) + ((u64)nq << (zn - lo));
    k_eq_split<<<grid_for(n, 256), 256>>>(d, nq, h, lo, elo, ehi);
    CKL();
}

__global__ void k_planes(const u64* v, u64 n, u32 log, int8_t* out) {
    GRID_STRIDE(i, n) {
        int8_t d[8];
        planes_of(v[i], d);
        const u64 q = i >> log, m = i & ((1ull << log) - 1);
        for (int p = 0; p < 8; p++) out[((q * 8 + p) << log) + m] = d[p];
    }
}
static void cardd_planes(const u64* v, u64 n, u32 log, void* out) {
    ONE_CALLER;
    k_planes<<<grid_for(n, 256), 256>>>(v, n, log, static_cast<int8_t*>(out));
    CKL();
}

// A block of k_rows_int8: RB_CHUNKS chunks of one column (2^(lo+1) entries each, 2^lo of each value of bit 0) times
// RB_Q queries, in steps of RB_K entries of each half. Its 256 threads: thread (ci, ql, ph) sums for chunk ci and
// query ql the products with planes 4 ph to 4 ph + 3, both halves, in 32 bits (at most 2^16 products of two bytes).
constexpr u32 RB_CHUNKS = 16, RB_Q = 8, RB_K = 128;
__global__ void __launch_bounds__(256) k_rows_int8(const int8_t* const* cols, u32 h, u32 lo, u32 nq,
                                                   const int8_t* planes, const u64* ehi, u64* part) {
    __shared__ u32 as[2 * RB_CHUNKS][RB_K / 4 + 1];
    __shared__ u32 bs[RB_Q * 8][RB_K / 4 + 1];
    __shared__ u64 red[RB_CHUNKS][RB_Q][2];
    const u32 hi = h - 1 - lo;
    const u64 M = 1ull << lo, nc = 1ull << hi;
    const u64 cb = nc < RB_CHUNKS ? nc : RB_CHUNKS, groups = nc / cb;
    const u64 c = blockIdx.x / groups, k0 = (blockIdx.x % groups) * cb;
    const u32 q0 = blockIdx.y * RB_Q;
    const u32 tid = threadIdx.x, ci = tid / 16, g = tid % 16, ql = g / 2, ph = g % 2;
    const int8_t* col = cols[c];
    int acc[2][4] = {{0, 0, 0, 0}, {0, 0, 0, 0}};
    for (u64 m0 = 0; m0 < M; m0 += RB_K) {
        const bool whole = m0 + RB_K <= M;
        {
            // R: chunk ca, the 16 bytes from 16 pa of the step's 256 (entries 8 pa to 8 pa + 7 of each half).
            const u32 ca = tid / 16, pa = tid % 16;
            u32 w[4] = {0, 0, 0, 0};
            if (ca < cb) {
                const int8_t* src = col + ((k0 + ca) << (lo + 1)) + 2 * m0 + 16 * pa;
                if (whole) {
                    for (int x = 0; x < 4; x++) w[x] = reinterpret_cast<const u32*>(src)[x];
                } else {
                    for (int x = 0; x < 16; x++)
                        if (m0 + 8 * pa + x / 2 < M) w[x / 4] |= (u32)(uint8_t)src[x] << (8 * (x % 4));
                }
            }
            as[2 * ca][2 * pa] = __byte_perm(w[0], w[1], 0x6420);
            as[2 * ca][2 * pa + 1] = __byte_perm(w[2], w[3], 0x6420);
            as[2 * ca + 1][2 * pa] = __byte_perm(w[0], w[1], 0x7531);
            as[2 * ca + 1][2 * pa + 1] = __byte_perm(w[2], w[3], 0x7531);
        }
        {
            // The planes: column cp (query q0 + cp / 8, plane cp % 8), the 32 bytes from 32 pb of the step's 128.
            const u32 cp = tid / 4, pb = tid % 4, q = q0 + cp / 8, p = cp % 8;
            for (int x = 0; x < 8; x++) {
                u32 word = 0;
                if (q < nq) {
                    const int8_t* src = planes + (((u64)q * 8 + p) << lo) + m0 + 32 * pb + 4 * x;
                    if (whole) {
                        word = *reinterpret_cast<const u32*>(src);
                    } else {
                        for (int y = 0; y < 4; y++)
                            if (m0 + 32 * pb + 4 * x + y < M) word |= (u32)(uint8_t)src[y] << (8 * y);
                    }
                }
                bs[cp][8 * pb + x] = word;
            }
        }
        __syncthreads();
#pragma unroll 8
        for (u32 w = 0; w < RB_K / 4; w++) {
            const int a0 = (int)as[2 * ci][w], a1 = (int)as[2 * ci + 1][w];
#pragma unroll
            for (int j = 0; j < 4; j++) {
                const int b = (int)bs[ql * 8 + ph * 4 + j][w];
                acc[0][j] = __dp4a(a0, b, acc[0][j]);
                acc[1][j] = __dp4a(a1, b, acc[1][j]);
            }
        }
        __syncthreads();
    }
    // The four planes' sums to the field, then the neighbour's four (the query's other planes) added.
    u64 v[2];
    for (int t = 0; t < 2; t++) {
        u64 s = 0;
        for (int j = 0; j < 4; j++) s = zk::gadd(s, zk::gmul(of_int(acc[t][j]), 1ull << (8 * (ph * 4 + j))));
        v[t] = zk::gadd(s, (u64)__shfl_down_sync(0xffffffffu, (unsigned long long)s, 1));
    }
    const u32 q = q0 + ql;
    if (ph == 0)
        for (int t = 0; t < 2; t++)
            red[ci][ql][t] = (ci < cb && q < nq) ? zk::gmul(v[t], ehi[((u64)q << hi) + k0 + ci]) : 0;
    __syncthreads();
    if (tid < RB_Q * 2) {
        const u32 qq = tid / 2, t = tid % 2;
        u64 s = 0;
        for (u32 x = 0; x < RB_CHUNKS; x++) s = zk::gadd(s, red[x][qq][t]);
        if (q0 + qq < nq) part[((u64)blockIdx.x * nq + q0 + qq) * 2 + t] = s;
    }
}
__global__ void k_rows_sum(const u64* part, u32 ncols, u64 groups, u32 nq, u64* sums) {
    GRID_STRIDE(i, (u64)ncols * nq * 2) {
        const u64 c = i / (2ull * nq), r = i % (2ull * nq);
        u64 s = sums[i];
        for (u64 g = 0; g < groups; g++) s = zk::gadd(s, part[(c * groups + g) * nq * 2 + r]);
        sums[i] = s;
    }
}
static void cardd_rows_int8(const void* const* cols, u32 ncols, u32 h, u32 lo, u32 nq, const void* planes,
                            const u64* ehi, u64* sums) {
    ONE_CALLER;
    const u64 nc = 1ull << (h - 1 - lo), cb = nc < RB_CHUNKS ? nc : RB_CHUNKS, groups = nc / cb;
    void* d = g_params.get((size_t)ncols * sizeof(void*));
    CK(cudaMemcpy(d, cols, (size_t)ncols * sizeof(void*), cudaMemcpyHostToDevice));
    u64* part = static_cast<u64*>(g_partials.get((size_t)ncols * groups * nq * 2 * sizeof(u64)));
    k_rows_int8<<<dim3((unsigned)(ncols * groups), (nq + RB_Q - 1) / RB_Q), 256>>>(
        static_cast<const int8_t* const*>(d), h, lo, nq, static_cast<const int8_t*>(planes), ehi, part);
    CKL();
    k_rows_sum<<<grid_for((u64)ncols * nq * 2, 256), 256>>>(part, ncols, groups, nq, sums);
    CKL();
}

// A block: 4,096 entries of a piece of the side table and one query, the two halves' sums as one pair.
__global__ void k_rows_side(const void* p, u32 es, u64 at, u64 n, u32 lo, u32 hi, const u64* elo, const u64* ehi,
                            Gl2* part) {
    const u64 q = blockIdx.y, from = (u64)blockIdx.x * 4096;
    Gl2 acc[1] = {zk::e_zero()};
    for (u64 i = from + threadIdx.x; i < n && i < from + 4096; i += blockDim.x) {
        const u64 v = cell(p, es, i);
        if (v == 0) continue;
        const u64 pos = at + i, m = (pos >> 1) & ((1ull << lo) - 1), k = pos >> (lo + 1);
        const u64 e = zk::gmul(v, zk::gmul(elo[(q << lo) + m], ehi[(q << hi) + k]));
        if (pos & 1)
            acc[0].c1 = zk::gadd(acc[0].c1, e);
        else
            acc[0].c0 = zk::gadd(acc[0].c0, e);
    }
    block_sum<1>(acc, &part[q * gridDim.x + blockIdx.x]);
}
__global__ void k_side_sum(const Gl2* part, u32 nb, u32 nq, u32 c, u64* sums) {
    GRID_STRIDE(q, nq) {
        Gl2 s = zk::e_zero();
        for (u32 b = 0; b < nb; b++) s = zk::e_add(s, part[q * nb + b]);
        u64* o = sums + ((u64)c * nq + q) * 2;
        o[0] = zk::gadd(o[0], s.c0);
        o[1] = zk::gadd(o[1], s.c1);
    }
}
static void cardd_rows_side(const void* p, u32 es, u64 at, u64 n, u32 c, u32 h, u32 lo, u32 nq, const u64* elo,
                            const u64* ehi, u64* sums) {
    ONE_CALLER;
    if (n == 0) return;
    const u32 nb = (u32)((n + 4095) / 4096);
    Gl2* part = static_cast<Gl2*>(g_partials.get((size_t)nb * nq * sizeof(Gl2)));
    k_rows_side<<<dim3(nb, nq), 256>>>(p, es, at, n, lo, h - 1 - lo, elo, ehi, part);
    CKL();
    k_side_sum<<<grid_for(nq, 256), 256>>>(part, nb, nq, c, sums);
    CKL();
}

// Milestone M38: the uses counted, added from domain to domain in the card's memory (api.h, add_words).
__global__ void k_add_words(u64* dst, const u64* src, u64 n) {
    GRID_STRIDE(i, n) dst[i] += src[i];
}
static void cardd_add_words(u64* dst, const u64* src, u64 n) {
    ONE_CALLER;
    if (n == 0) return;
    k_add_words<<<grid_for(n, 256), 256>>>(dst, src, n);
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
// Milestone M39: the int8 products of include/card/lwitness.cuh by cuBLAS, in the form crates/tensor-gpu/cuda/bench.cu
// measured (milestone M16, `gemm_i8`): C (m x n, int32, column major) = A (m rows of k, int8) times B (n rows of k)
// transposed, cuBLAS's "TN" form, each sum in 32 bits on the card's int8 units; n in pieces of at most 65,536 columns
// (bench.cu says why). One product a batch's entry: C + b sc = (A + b sa) (B + (b / group) sb)^T. The handle is the
// build's, made at the first product, and its calls are on the default stream, ordered with the passes'.
static void cb(cublasStatus_t s, const char* what, int line) {
    if (s != CUBLAS_STATUS_SUCCESS) {
        fprintf(stderr, "cuBLAS error %d at card.cu:%d: %s\n", (int)s, line, what);
        exit(2);
    }
}
#define CB(x) cb((x), #x, __LINE__)
static const u64 GEMM_PIECE = 65536;
static cublasHandle_t blas() {
    static cublasHandle_t h = nullptr;
    if (h == nullptr) CB(cublasCreate(&h));
    return h;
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
    void gemm(const int8_t* A, const int8_t* B, int32_t* C, u64 m, u64 n, u64 k, u64 batch, u64 group, u64 sa, u64 sb,
              u64 sc) const {
        const int32_t one = 1, zero = 0;
        for (u64 b = 0; b < batch; b++)
            for (u64 j = 0; j < n; j += GEMM_PIECE) {
                const u64 w = std::min<u64>(GEMM_PIECE, n - j);
                CB(cublasGemmEx(blas(), CUBLAS_OP_T, CUBLAS_OP_N, (int)m, (int)w, (int)k, &one, A + b * sa, CUDA_R_8I, (int)k,
                                B + (b / group) * sb + j * k, CUDA_R_8I, (int)k, &zero, C + b * sc + j * m, CUDA_R_32I, (int)m,
                                CUBLAS_COMPUTE_32I, CUBLAS_GEMM_DEFAULT));
            }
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

// Milestone M39: the witness of Llama 3's form (include/card/lwitness.cuh), each function under the one caller's lock.
#define CARD_WL(name)                        \
    static void cardd_##name(const CardWit* a) { \
        ONE_CALLER;                          \
        wit::name(OnCard{}, *a);             \
    }
CARD_WL(wl_rms)
CARD_WL(wl_linear)
CARD_WL(wl_qkv)
CARD_WL(wl_rotate)
CARD_WL(wl_scores)
CARD_WL(wl_mix)
CARD_WL(wl_quant_at)
CARD_WL(wl_gated)
CARD_WL(wl_embed)
CARD_WL(wl_gemm_test)
#undef CARD_WL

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
    t.pack = cardd_pack;
    t.bind = cardd_bind;
    t.fold_high = cardd_fold_high;
    t.combine_int8 = cardd_combine_int8;
    t.eq_split = cardd_eq_split;
    t.planes = cardd_planes;
    t.rows_int8 = cardd_rows_int8;
    t.rows_side = cardd_rows_side;
    t.add_words = cardd_add_words;
    t.wl_rms = cardd_wl_rms;
    t.wl_linear = cardd_wl_linear;
    t.wl_qkv = cardd_wl_qkv;
    t.wl_rotate = cardd_wl_rotate;
    t.wl_scores = cardd_wl_scores;
    t.wl_mix = cardd_wl_mix;
    t.wl_quant_at = cardd_wl_quant_at;
    t.wl_gated = cardd_wl_gated;
    t.wl_embed = cardd_wl_embed;
    t.wl_gemm_test = cardd_wl_gemm_test;
    t.claim_tables = cardd_claim_tables;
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

// Milestone M40 (`CARD_SP1`, crates/tensor-host/src/card.rs): the card's memory just before SP1's server starts and,
// with `give_back`, the card given back first: the encoders' tables and the scratch buffers freed (each made again if
// asked for later) and the pool trimmed to nothing, its release threshold kept. Writes, in bytes: out[0] the pool's
// reserved memory before, out[1] after, out[2] the table's own buffers freed, out[3] the card's free memory after,
// out[4] its whole memory (cudaMemGetInfo: every process's use, as nvidia-smi gives it).
extern "C" void cardd_card_memory(u32 give_back, u64* out) {
    ONE_CALLER;
    CK(cudaDeviceSynchronize());
    int dev = 0;
    CK(cudaGetDevice(&dev));
    cudaMemPool_t pool;
    CK(cudaDeviceGetDefaultMemPool(&pool, dev));
    uint64_t before = 0, after = 0;
    CK(cudaMemPoolGetAttribute(pool, cudaMemPoolAttrReservedMemCurrent, &before));
    u64 own = 0;
    if (give_back) {
        own = release_encoders() + g_params.release() + g_partials.release() + g_tables.release();
        CK(cudaDeviceSynchronize());
        CK(cudaMemPoolTrimTo(pool, 0));
    }
    CK(cudaMemPoolGetAttribute(pool, cudaMemPoolAttrReservedMemCurrent, &after));
    size_t free_bytes = 0, total_bytes = 0;
    CK(cudaMemGetInfo(&free_bytes, &total_bytes));
    out[0] = (u64)before;
    out[1] = (u64)after;
    out[2] = own;
    out[3] = (u64)free_bytes;
    out[4] = (u64)total_bytes;
}
