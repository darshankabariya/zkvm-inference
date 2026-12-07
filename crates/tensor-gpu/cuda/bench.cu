// The bench of item 13 (plan/ROADMAP.md): build B's prover passes on one card, each first checked against
// the host's code of include/zk/ (which tests/agree.rs holds to the CPU prover of crates/tensor), then
// timed at the sizes of a full request. No security claim: a pass that matches is the same arithmetic as
// the prover's, nothing more.
//
//   bench info               the card
//   bench check              every kernel against the host's code, at small sizes; exit 1 on any difference
//   bench time [--quick]     the timings, RESULT lines on stdout (--quick: small sizes, to try the path)
//
// Build: nvcc -O3 -std=c++17 -arch=sm_89 (L40S) or sm_90 (H200) -Iinclude cuda/bench.cu -lcublas
// (scripts/m16-gpu.sh). The kernels are written to be read and checked, not tuned: a time here is what this
// code takes, an upper bound on what the passes need.

#include <cublas_v2.h>
#include <cuda_runtime.h>

#include <algorithm>
#include <array>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <string>
#include <vector>

#include "zk/host_ref.hpp"

using namespace zk;

// ---------------------------------------------------------------------------------------------------------
// Errors, timing, buffers

static void ck(cudaError_t e, const char* what, int line) {
    if (e != cudaSuccess) {
        fprintf(stderr, "CUDA error %s at line %d: %s\n", cudaGetErrorString(e), line, what);
        exit(2);
    }
}
#define CK(x) ck((x), #x, __LINE__)
#define CKL() ck(cudaGetLastError(), "kernel launch", __LINE__)

static void cb(cublasStatus_t s, const char* what, int line) {
    if (s != CUBLAS_STATUS_SUCCESS) {
        fprintf(stderr, "cuBLAS error %d at line %d: %s\n", (int)s, line, what);
        exit(2);
    }
}
#define CB(x) cb((x), #x, __LINE__)

template <class T>
static T* dalloc(u64 count) {
    T* p = nullptr;
    CK(cudaMalloc(&p, count * sizeof(T) + 16));
    return p;
}
template <class T>
static void dfree(T* p) {
    if (p) CK(cudaFree(p));
}
template <class T>
static T* upload(const std::vector<T>& v) {
    T* p = dalloc<T>(v.size());
    CK(cudaMemcpy(p, v.data(), v.size() * sizeof(T), cudaMemcpyHostToDevice));
    return p;
}
template <class T>
static std::vector<T> download(const T* p, u64 count) {
    std::vector<T> v(count);
    CK(cudaMemcpy(v.data(), p, count * sizeof(T), cudaMemcpyDeviceToHost));
    return v;
}

struct Timer {
    cudaEvent_t a, b;
    Timer() {
        CK(cudaEventCreate(&a));
        CK(cudaEventCreate(&b));
    }
    ~Timer() {
        cudaEventDestroy(a);
        cudaEventDestroy(b);
    }
    void start() { CK(cudaEventRecord(a)); }
    double stop() {
        CK(cudaEventRecord(b));
        CK(cudaEventSynchronize(b));
        float ms = 0;
        CK(cudaEventElapsedTime(&ms, a, b));
        return ms / 1e3;
    }
};

static int g_reps = 5;

// The median and the least of `g_reps` runs of `run` after one run not counted.
template <class F>
static std::pair<double, double> timed(F run) {
    Timer t;
    run();
    CK(cudaDeviceSynchronize());
    std::vector<double> s;
    for (int i = 0; i < g_reps; i++) {
        t.start();
        run();
        s.push_back(t.stop());
    }
    std::sort(s.begin(), s.end());
    return {s[s.size() / 2], s[0]};
}

static u32 grid_for(u64 n, u32 threads, u32 cap = 65535) {
    u64 g = (n + threads - 1) / threads;
    if (g == 0) g = 1;
    return (u32)std::min<u64>(g, cap);
}

#define GRID_STRIDE(i, n) for (u64 i = blockIdx.x * (u64)blockDim.x + threadIdx.x; i < (n); i += (u64)gridDim.x * blockDim.x)

// ---------------------------------------------------------------------------------------------------------
// Constants on the card

__constant__ u32 d_sha_k[64] = {ZK_SHA256_K_LIST};
__constant__ ShapeConsts d_shape;
static ShapeConsts h_shape;

// `Shape` on the card, with the constants in constant memory. Its body is the card's only.
struct ShapeDev {
    ZK_HD void operator()(u32 s[16]) const {
#if defined(__CUDA_ARCH__)
        shape_permute(s, d_shape);
#else
        (void)s;
#endif
    }
};

// ---------------------------------------------------------------------------------------------------------
// The encoding

// Stages t0 .. t0 + S - 1 of a transform on 2^logn elements, in place: the Möbius transform (b -= a), or the
// number-theoretic transform's butterflies (stage t: blocks of 2^(t+1), twiddle T[2^t - 1 + j]). A block of
// threads takes the 2^S indices that differ only in bits t0 .. t0 + S - 1, for 2^L consecutive values of
// the bits below L, into shared memory: every butterfly of those stages stays within it. With `src`, the
// first pass loads src at bit-reversed indices, zero past src_len (ntt.rs).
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
            u64 r = bitrev(idx, logn);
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
                u64 w = T[twiddle_offset(t) + j];
                u64 x = sh[k0], v = gmul(w, sh[k1]);
                sh[k0] = gadd(x, v);
                sh[k1] = gsub(x, v);
            } else {
                sh[k1] = gsub(sh[k1], sh[k0]);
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
        k_stages<NTT><<<(u32)blocks, threads, count * sizeof(u64)>>>(a, logn, t0, S, L, T, t0 == 0 ? src : nullptr,
                                                                    src_len);
        CKL();
        t0 += S;
    }
}

// Every stage's twiddles for a transform of 2^logn: entry 2^t - 1 + j is roots[t]^j, roots[t] a primitive
// 2^(t+1)-th root of unity.
__global__ void k_twiddles(u64* T, u32 logn, const u64* roots) {
    u64 total = (1ull << logn) - 1;
    GRID_STRIDE(idx, total) {
        u64 v = idx + 1;
        u32 t = 63 - __clzll(v);
        T[idx] = gpow(roots[t], v - (1ull << t));
    }
}

struct Encoder {
    u32 h;
    u64* tw = nullptr;     // twiddles of 2^(h+1)
    u64* roots = nullptr;  // roots[t], a primitive 2^(t+1)-th root of unity, t <= h
    u64* tmp = nullptr;    // the column during its Möbius transform
    explicit Encoder(u32 h_) : h(h_) {
        std::vector<u64> r(h + 1);
        for (u32 t = 0; t <= h; t++) r[t] = root_of_unity(t + 1);
        roots = upload(r);
        tw = dalloc<u64>(2ull << h);
        tmp = dalloc<u64>(1ull << h);
        make_twiddles();
        CK(cudaDeviceSynchronize());
    }
    void make_twiddles() {
        k_twiddles<<<grid_for(2ull << h, 256, 1 << 16), 256>>>(tw, h + 1, roots);
        CKL();
    }
    ~Encoder() {
        dfree(tw);
        dfree(roots);
        dfree(tmp);
    }
    // ntt.rs, encode: 2^h values to 2^(h+1).
    void encode(const u64* col, u64* out) {
        CK(cudaMemcpyAsync(tmp, col, (1ull << h) * sizeof(u64), cudaMemcpyDeviceToDevice));
        run_stages<false>(tmp, h, nullptr, nullptr, 0);
        run_stages<true>(out, h + 1, tw, tmp, 1ull << h);
    }
};

// ---------------------------------------------------------------------------------------------------------
// The rows' SHA-256, the leaves, the trees

struct Cols8 {
    const u64* p[8];
};

__global__ void k_sha_init(u32* states, u64 rows) {
    GRID_STRIDE(j, rows) sha256_init(&states[8 * j]);
}

// One block of every row: eight codewords' elements at the row.
__global__ void k_sha_block(Cols8 c, u32* states, u64 rows) {
    GRID_STRIDE(j, rows) {
        u32 block[16];
#pragma unroll
        for (int i = 0; i < 8; i++) sha256_words_of(c.p[i][j], &block[2 * i]);
        u32 st[8];
#pragma unroll
        for (int i = 0; i < 8; i++) st[i] = states[8 * j + i];
        sha256_compress(st, block, d_sha_k);
#pragma unroll
        for (int i = 0; i < 8; i++) states[8 * j + i] = st[i];
    }
}

// The last block or two of every row: its last r codewords (below 8), and the padding.
__global__ void k_sha_final(Cols8 c, int r, u64 total, u32* states, u64 rows) {
    GRID_STRIDE(j, rows) {
        u64 rem[8];
        for (int i = 0; i < r; i++) rem[i] = c.p[i][j];
        u32 st[8];
#pragma unroll
        for (int i = 0; i < 8; i++) st[i] = states[8 * j + i];
        sha256_row_final(st, rem, r, total, d_sha_k);
#pragma unroll
        for (int i = 0; i < 8; i++) states[8 * j + i] = st[i];
    }
}

// merkle.rs, row_tree: leaf 2j is row j, leaf 2j + 1 row j + size / 2.
template <class P>
__global__ void k_row_leaves(const u32* states, u64 size, u32* leaves) {
    GRID_STRIDE(leaf, size) {
        u64 j = (leaf >> 1) + (leaf & 1) * (size / 2);
        leaf_of_sha(P{}, &states[8 * j], &leaves[8 * leaf]);
    }
}

template <class P>
__global__ void k_pair_leaves(const Gl2* v, u64 half, u32* leaves) {
    GRID_STRIDE(j, half) leaf_of_pair(P{}, v[j], v[j + half], &leaves[8 * j]);
}

template <class P>
__global__ void k_tree_level(const u32* in, u32* out, u64 nodes) {
    GRID_STRIDE(i, nodes) compress(P{}, &in[16 * i], &in[16 * i + 8], &out[8 * i]);
}

// The root of the tree over `count` leaves (a power of two) at `leaves`; `scratch` holds count / 2 nodes.
template <class P>
static void tree_root_dev(u32* leaves, u64 count, u32* scratch, u32 root[8]) {
    u32 *in = leaves, *out = scratch;
    while (count > 1) {
        u64 nodes = count / 2;
        k_tree_level<P><<<grid_for(nodes, 256), 256>>>(in, out, nodes);
        CKL();
        std::swap(in, out);
        count = nodes;
    }
    CK(cudaMemcpy(root, in, 32, cudaMemcpyDeviceToHost));
}

// The codewords' rows hashed as the columns come: one block of every row for each eight codewords, then
// the last.
static void hash_rows_dev(const std::vector<const u64*>& cw, u64 size, u32* states) {
    k_sha_init<<<grid_for(size, 256), 256>>>(states, size);
    CKL();
    u64 full = cw.size() / 8;
    for (u64 g = 0; g < full; g++) {
        Cols8 c;
        for (int i = 0; i < 8; i++) c.p[i] = cw[8 * g + i];
        k_sha_block<<<grid_for(size, 256), 256>>>(c, states, size);
        CKL();
    }
    Cols8 c;
    int r = (int)(cw.size() - 8 * full);
    for (int i = 0; i < 8; i++) c.p[i] = i < r ? cw[8 * full + i] : nullptr;
    k_sha_final<<<grid_for(size, 256), 256>>>(c, r, cw.size(), states, size);
    CKL();
}

// ---------------------------------------------------------------------------------------------------------
// Rounds: a block's sums, then one block sums the blocks'

template <int D>
__device__ void block_sum(Gl2 acc[D], Gl2* dst) {
    __shared__ Gl2 sh[256 * D];
#pragma unroll
    for (int x = 0; x < D; x++) sh[threadIdx.x * D + x] = acc[x];
    __syncthreads();
    for (u32 s = blockDim.x / 2; s > 0; s >>= 1) {
        if (threadIdx.x < s)
#pragma unroll
            for (int x = 0; x < D; x++)
                sh[threadIdx.x * D + x] = e_add(sh[threadIdx.x * D + x], sh[(threadIdx.x + s) * D + x]);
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
    for (int x = 0; x < D; x++) acc[x] = e_zero();
    for (u32 i = threadIdx.x; i < n; i += blockDim.x)
#pragma unroll
        for (int x = 0; x < D; x++) acc[x] = e_add(acc[x], partials[i * D + x]);
    block_sum<D>(acc, out);
}

__global__ void k_zero_round(ZeroArrays A, u32 j, u64 pairs, Gl2 gamma, Gl2 delta, const Gl2* coeff, Gl2* partials) {
    Gl2 acc[6];
    for (int x = 0; x < 6; x++) acc[x] = e_zero();
    GRID_STRIDE(m, pairs) {
        Gl2 s[6];
        zero_pair(A, j, m, gamma, delta, coeff, s);
        for (int x = 0; x < 6; x++) acc[x] = e_add(acc[x], s[x]);
    }
    block_sum<6>(acc, &partials[6 * blockIdx.x]);
}

struct Gkr4 {
    const Gl2* a[4];
};

__global__ void k_gkr_round(const Gl2* eqt, Gkr4 arr, Gl2 lp0, Gl2 lp1, u64 pairs, Gl2* partials) {
    Gl2 lp[2] = {lp0, lp1};
    Gl2 acc[4];
    for (int x = 0; x < 4; x++) acc[x] = e_zero();
    GRID_STRIDE(m, pairs) {
        Gl2 s[4];
        gkr_pair(eqt, arr.a, lp, 1, m, s);
        for (int x = 0; x < 4; x++) acc[x] = e_add(acc[x], s[x]);
    }
    block_sum<4>(acc, &partials[4 * blockIdx.x]);
}

__global__ void k_product_round(const Gl2* a, const Gl2* b, u64 pairs, Gl2* partials) {
    Gl2 acc[3] = {e_zero(), e_zero(), e_zero()};
    GRID_STRIDE(m, pairs) {
        Gl2 s[3];
        product_pair(a, b, m, s);
        for (int x = 0; x < 3; x++) acc[x] = e_add(acc[x], s[x]);
    }
    block_sum<3>(acc, &partials[3 * blockIdx.x]);
}

__global__ void k_product_round_base(const u64* a, const Gl2* b, u64 pairs, Gl2* partials) {
    Gl2 acc[3] = {e_zero(), e_zero(), e_zero()};
    GRID_STRIDE(m, pairs) {
        Gl2 s[3];
        product_pair_base(a, b, m, s);
        for (int x = 0; x < 3; x++) acc[x] = e_add(acc[x], s[x]);
    }
    block_sum<3>(acc, &partials[3 * blockIdx.x]);
}

static Gl2* g_partials = nullptr;  // 1,024 blocks of up to 6 sums
static Gl2* g_sum = nullptr;
static const u32 ROUND_GRID = 1024;

// A round's sums on the host: the kernel `launch(grid)` writes a block's sums each, one block adds them, and
// the D sums are copied back, as a prover needs them before its next challenge.
template <int D, class Launch>
static void round_sums(Launch launch, u64 pairs, Gl2* out) {
    u32 grid = grid_for(pairs, 256, ROUND_GRID);
    launch(grid);
    CKL();
    k_reduce<D><<<1, 256>>>(g_partials, grid, g_sum);
    CKL();
    CK(cudaMemcpy(out, g_sum, D * sizeof(Gl2), cudaMemcpyDeviceToHost));
}

__global__ void k_fold(const Gl2* in, Gl2* out, u64 half, Gl2 r) {
    GRID_STRIDE(m, half) out[m] = fold_at(in, m, r);
}
__global__ void k_fold_base(const u64* in, Gl2* out, u64 half, Gl2 r) {
    GRID_STRIDE(m, half) out[m] = fold_base_at(in, m, r);
}
__global__ void k_eq_step(Gl2* t, u64 half, Gl2 z) {
    GRID_STRIDE(x, half) eq_step(t, x, half, z);
}
__global__ void k_up(const Gl2* p, const Gl2* q, u64 half, Gl2* pout, Gl2* qout) {
    GRID_STRIDE(y, half) up_at(p, q, half, y, pout, qout);
}
__global__ void k_to2(const u64* in, Gl2* out, u64 n) {
    GRID_STRIDE(i, n) out[i] = e_base(in[i]);
}
// verifier.rs, fold, over a codeword: position j from j and j + half at y = wk^j; a thread takes 16
// consecutive positions.
__global__ void k_codeword_fold(const Gl2* prev, Gl2* next, u64 half, Gl2 r, u64 wk) {
    GRID_STRIDE(c, (half + 15) / 16) {
        u64 j0 = 16 * c;
        u64 y = gpow(wk, j0);
        for (u64 j = j0; j < j0 + 16 && j < half; j++) {
            next[j] = fold_pair(prev[j], prev[j + half], r, y);
            y = gmul(y, wk);
        }
    }
}
__global__ void k_combine(const u64* cw, u64 size, u32 cols, const Gl2* coeff, Gl2* out) {
    GRID_STRIDE(j, size) out[j] = combine_at(cw, size, cols, coeff, j);
}

static void fold_dev(const Gl2* in, Gl2* out, u64 len, Gl2 r) {
    k_fold<<<grid_for(len / 2, 256), 256>>>(in, out, len / 2, r);
    CKL();
}

// poly.rs, eq_table, into t (2^k entries).
static void eq_table_dev(Gl2* t, const Vec2& z) {
    Gl2 one = e_one();
    CK(cudaMemcpy(t, &one, sizeof(Gl2), cudaMemcpyHostToDevice));
    for (u32 i = 0; i < z.size(); i++) {
        k_eq_step<<<grid_for(1ull << i, 256), 256>>>(t, 1ull << i, z[i]);
        CKL();
    }
}

// An array that the rounds fold: its first values (`src`, which the folds leave as they are) and room for the
// folds, which go to `a` and `b` in turn. `reset` starts again from `src` without a copy; `release` frees all
// three (a given `src` too).
struct Folding {
    Gl2* cur = nullptr;
    Gl2* src = nullptr;
    Gl2* a = nullptr;
    Gl2* b = nullptr;
    u64 len = 0, len0 = 0;
    void init(u64 n, Gl2* given = nullptr) {
        len = len0 = n;
        cur = src = given ? given : dalloc<Gl2>(n);
        a = dalloc<Gl2>(n / 2 + 1);
        b = dalloc<Gl2>(n / 4 + 1);
    }
    void reset() {
        cur = src;
        len = len0;
    }
    void fold(Gl2 r) {
        Gl2* next = cur == a ? b : a;
        fold_dev(cur, next, len, r);
        cur = next;
        len /= 2;
    }
    void release() {
        dfree(src);
        dfree(a);
        dfree(b);
        cur = src = a = b = nullptr;
    }
};

// ---------------------------------------------------------------------------------------------------------
// Whole passes on the card, the same as host_ref.hpp's

// The zero-check: the arrays already on the card (Gl2), the sums of every round to `sums` (6 a round).
struct ZeroDev {
    u32 n;
    Folding u[U_COLUMNS], y, eq, m, b, p[ROW_VALUES];
};

static void zero_check_dev(ZeroDev& Z, Gl2 gamma, Gl2 delta, const Gl2* coeff, const Gl2* r, Gl2* sums) {
    for (u32 j = 0; j < Z.n; j++) {
        ZeroArrays A;
        for (int c = 0; c < U_COLUMNS; c++) A.u[c] = Z.u[c].cur;
        A.y = Z.y.cur;
        A.eq = Z.eq.cur;
        A.m = Z.m.cur;
        A.b = Z.b.cur;
        for (int c = 0; c < ROW_VALUES; c++) A.p[c] = Z.p[c].cur;
        u64 pairs = Z.eq.len / 2;
        round_sums<6>([&](u32 grid) { k_zero_round<<<grid, 256>>>(A, j, pairs, gamma, delta, coeff, g_partials); },
                      pairs, &sums[6 * j]);
        for (int c = 0; c < U_COLUMNS; c++) Z.u[c].fold(r[j]);
        Z.y.fold(r[j]);
        Z.eq.fold(r[j]);
        if (j < F_LOG) {
            Z.m.fold(r[j]);
            Z.b.fold(r[j]);
        } else {
            for (int c = 0; c < ROW_VALUES; c++) Z.p[c].fold(r[j]);
        }
    }
}

// The room a lookup argument of 2^k leaves folds into: the table of the equality polynomial, and two sets
// of five arrays.
struct GkrBufs {
    Gl2* eq = nullptr;
    Gl2* s[2][5] = {};
    void alloc(u32 k) {
        u64 most = k >= 1 ? 1ull << (k - 1) : 1;
        eq = dalloc<Gl2>(most);
        for (int i = 0; i < 2; i++)
            for (int a = 0; a < 5; a++) s[i][a] = dalloc<Gl2>(most / 2 + 1);
    }
    void release() {
        dfree(eq);
        for (int i = 0; i < 2; i++)
            for (int a = 0; a < 5; a++) dfree(s[i][a]);
    }
};

// The lookup argument of one instance of 2^k leaves (host_ref.hpp, gkr_host). `P`, `Q`: k + 1 layers, the
// leaves at k.
static void gkr_dev(std::vector<Gl2*>& P, std::vector<Gl2*>& Q, u32 k, GkrBufs& B, Draw draw, Vec2* sums) {
    for (int d = (int)k - 1; d >= 0; d--) {
        u64 half = 1ull << d;
        k_up<<<grid_for(half, 256), 256>>>(P[d + 1], Q[d + 1], half, P[d], Q[d]);
        CKL();
    }
    Gl2* eqbuf = B.eq;
    Vec2 r;
    for (u32 layer = 0; layer < k; layer++) {
        Gl2 lambda = draw.gl2();
        u64 half = 1ull << layer;
        const Gl2* cur[5] = {eqbuf, P[layer + 1], P[layer + 1] + half, Q[layer + 1], Q[layer + 1] + half};
        eq_table_dev(eqbuf, r);
        Vec2 rho;
        u64 len = half;
        for (u32 j = 0; j < layer; j++) {
            Gkr4 arr = {{cur[1], cur[2], cur[3], cur[4]}};
            Gl2 s[4];
            round_sums<4>(
                [&](u32 grid) { k_gkr_round<<<grid, 256>>>(cur[0], arr, e_one(), lambda, len / 2, g_partials); },
                len / 2, s);
            if (sums) sums->insert(sums->end(), s, s + 4);
            Gl2 ch = draw.gl2();
            rho.push_back(ch);
            Gl2** out = B.s[j & 1];
            for (int a = 0; a < 5; a++) {
                fold_dev(cur[a], out[a], len, ch);
                cur[a] = out[a];
            }
            len /= 2;
        }
        Gl2 beta = draw.gl2();
        r = rho;
        r.push_back(beta);
    }
}

// The batching's sumcheck (host_ref.hpp, batching_host): v of the base field, w its weights, vv room for v
// folded (2^(n-1) entries).
static void batching_dev(const u64* v, Folding& w, Folding& vv, u32 n, Draw draw, Vec2* sums) {
    Gl2 s[3];
    u64 pairs = w.len / 2;
    round_sums<3>([&](u32 grid) { k_product_round_base<<<grid, 256>>>(v, w.cur, pairs, g_partials); }, pairs, s);
    if (sums) sums->insert(sums->end(), s, s + 3);
    Gl2 ch = draw.gl2();
    vv.reset();
    k_fold_base<<<grid_for(pairs, 256), 256>>>(v, vv.cur, pairs, ch);
    CKL();
    w.fold(ch);
    for (u32 j = 1; j < n; j++) {
        pairs = vv.len / 2;
        round_sums<3>([&](u32 grid) { k_product_round<<<grid, 256>>>(vv.cur, w.cur, pairs, g_partials); }, pairs, s);
        if (sums) sums->insert(sums->end(), s, s + 3);
        ch = draw.gl2();
        vv.fold(ch);
        w.fold(ch);
    }
}

// The room an opening of a codeword of `size` folds into: the folded codewords, alternately in A (size / 2)
// and B (size / 4), and the leaves and nodes of their trees.
struct OpenBufs {
    Gl2 *A = nullptr, *B = nullptr;
    u32 *leaves = nullptr, *nodes = nullptr;
    void alloc(u64 size) {
        A = dalloc<Gl2>(size / 2);
        B = dalloc<Gl2>(size / 4 + 1);
        leaves = dalloc<u32>(8 * (size / 4 + 1));
        nodes = dalloc<u32>(8 * (size / 8 + 1));
    }
    void release() {
        dfree(A);
        dfree(B);
        dfree(leaves);
        dfree(nodes);
    }
};

// An opening's rounds and folds (host_ref.hpp, opening_host); the roots of its trees to `roots`.
template <class P>
static void opening_dev(Folding& g, Folding& eqt, const Gl2* layer, u32 h, OpenBufs& ob, Draw draw, Vec2* sums,
                        std::vector<u32>* roots) {
    u64 wk = ginv(root_of_unity(h + 1));
    u64 size = 2ull << h;
    const Gl2* cur = layer;
    for (u32 k = 0; k < h; k++) {
        Gl2 s[3];
        u64 pairs = g.len / 2;
        round_sums<3>([&](u32 grid) { k_product_round<<<grid, 256>>>(g.cur, eqt.cur, pairs, g_partials); }, pairs, s);
        if (sums) sums->insert(sums->end(), s, s + 3);
        Gl2 r = draw.gl2();
        g.fold(r);
        eqt.fold(r);
        u64 half = size / 2;
        Gl2* next = (k % 2 == 0) ? ob.A : ob.B;
        k_codeword_fold<<<grid_for((half + 15) / 16, 256), 256>>>(cur, next, half, r, wk);
        CKL();
        wk = gmul(wk, wk);
        if (k + 1 < h) {
            k_pair_leaves<P><<<grid_for(half / 2, 256), 256>>>(next, half / 2, ob.leaves);
            CKL();
            u32 root[8];
            tree_root_dev<P>(ob.leaves, half / 2, ob.nodes, root);
            if (roots) roots->insert(roots->end(), root, root + 8);
        }
        cur = next;
        size = half;
    }
}

// ---------------------------------------------------------------------------------------------------------
// Rates of single operations: each thread runs four independent chains (one for SHA-256 and the
// permutation), so the card's integer lanes, not its memory, are timed.

template <int KIND>
ZK_HD u64 op_body(u64 t, u64 iters) {
    u64 x = (t * 0x9E3779B97F4A7C15ull) % G;
    if (KIND == 0 || KIND == 1) {  // Goldilocks: addition, multiplication
        u64 a[4] = {t + 1, t + 2, t + 3, t + 4};
        for (u64 i = 0; i < iters; i++)
            for (int c = 0; c < 4; c++) a[c] = KIND == 0 ? gadd(a[c], x) : gmul(a[c], x);
        return a[0] ^ a[1] ^ a[2] ^ a[3];
    } else if (KIND == 2 || KIND == 3 || KIND == 4) {  // the extension: addition, multiplication, by the base
        Gl2 a[4] = {Gl2{t + 1, t}, Gl2{t + 2, t}, Gl2{t + 3, t}, Gl2{t + 4, t}};
        Gl2 y = Gl2{x, (x >> 7) + 1};
        for (u64 i = 0; i < iters; i++)
            for (int c = 0; c < 4; c++)
                a[c] = KIND == 2 ? e_add(a[c], y) : (KIND == 3 ? e_mul(a[c], y) : e_mul_base(a[c], x));
        return a[0].c0 ^ a[1].c1 ^ a[2].c0 ^ a[3].c1;
    } else if (KIND == 5) {  // a butterfly of the encoding
        u64 a[4] = {t + 1, t + 2, t + 3, t + 4}, b[4] = {t + 5, t + 6, t + 7, t + 8};
        for (u64 i = 0; i < iters; i++)
            for (int c = 0; c < 4; c++) {
                u64 v = gmul(x, b[c]);
                b[c] = gsub(a[c], v);
                a[c] = gadd(a[c], v);
            }
        return a[0] ^ a[1] ^ b[2] ^ b[3];
    } else if (KIND == 6) {  // SHA-256: one block
        u32 st[8], block[16];
        for (int i = 0; i < 8; i++) st[i] = (u32)(t * (i + 1));
        for (int i = 0; i < 16; i++) block[i] = (u32)(x >> (i & 31));
        for (u64 i = 0; i < iters; i++) {
            block[0] ^= st[0];
#if defined(__CUDA_ARCH__)
            sha256_compress(st, block, d_sha_k);
#else
            sha256_compress(st, block, SHA256_K);
#endif
        }
        return st[0] ^ st[7];
    } else {  // the permutation of Poseidon2's shape
        u32 s[16];
        for (int i = 0; i < 16; i++) s[i] = (u32)((t * (i + 3)) % Q);
        for (u64 i = 0; i < iters; i++) {
#if defined(__CUDA_ARCH__)
            shape_permute(s, d_shape);
#else
            shape_permute(s, h_shape);
#endif
        }
        return s[0] ^ s[15];
    }
}

template <int KIND>
__global__ void k_op(u64 iters, u64* out) {
    u64 t = blockIdx.x * (u64)blockDim.x + threadIdx.x;
    out[t] = op_body<KIND>(t, iters);
}

static const char* OP_NAMES[8] = {"gl_add", "gl_mul", "ext_add", "ext_mul", "ext_base_mul", "butterfly",
                                  "sha256_block", "poseidon2_shape"};
static const int OP_CHAINS[8] = {4, 4, 4, 4, 4, 4, 1, 1};

template <int KIND>
static void run_op(u32 blocks, u64 iters, u64* out) {
    k_op<KIND><<<blocks, 256>>>(iters, out);
    CKL();
}

static void run_op_kind(int kind, u32 blocks, u64 iters, u64* out) {
    switch (kind) {
        case 0: run_op<0>(blocks, iters, out); break;
        case 1: run_op<1>(blocks, iters, out); break;
        case 2: run_op<2>(blocks, iters, out); break;
        case 3: run_op<3>(blocks, iters, out); break;
        case 4: run_op<4>(blocks, iters, out); break;
        case 5: run_op<5>(blocks, iters, out); break;
        case 6: run_op<6>(blocks, iters, out); break;
        default: run_op<7>(blocks, iters, out); break;
    }
}

static u64 op_host(int kind, u64 t, u64 iters) {
    switch (kind) {
        case 0: return op_body<0>(t, iters);
        case 1: return op_body<1>(t, iters);
        case 2: return op_body<2>(t, iters);
        case 3: return op_body<3>(t, iters);
        case 4: return op_body<4>(t, iters);
        case 5: return op_body<5>(t, iters);
        case 6: return op_body<6>(t, iters);
        default: return op_body<7>(t, iters);
    }
}

__global__ void k_copy(const u64* in, u64* out, u64 n) {
    GRID_STRIDE(i, n) out[i] = in[i];
}

// A value cut into the four cells of 16 bits of value + 2^63 (model/stage4_b.py, OFFSET).
__global__ void k_cells(const int64_t* v, uint16_t* cells, u64 n) {
    GRID_STRIDE(i, n) {
        u64 x = (u64)v[i] + (1ull << 63);
        for (int l = 0; l < 4; l++) cells[4 * i + l] = (uint16_t)(x >> (16 * l));
    }
}

// ---------------------------------------------------------------------------------------------------------
// The 8-bit product: C (m x n, int32) = A (m x k, int8) B (k x n, int8), A's rows and B's columns contiguous
// in k (cuBLAS's "TN" form, both operands with k their leading dimension). n is taken in pieces of at most
// 65,536 columns: NVIDIA's release notes of CUDA 13.0 Update 2 list cuBLASLt's 8-bit product to int32 as
// refusing N above 65,536 since 13.0 Update 1 (known issue 5541380), and later notes disagree on whether it is
// fixed (read 7 Dec 2026; not reproduced here; that cublasGemmEx goes through cuBLASLt is not established).
// Returns the number of pieces.

static const int GEMM_PIECE = 65536;

static int gemm_i8(cublasHandle_t hd, const int8_t* A, const int8_t* B, int32_t* C, int m, int n, int k) {
    int32_t alpha = 1, beta = 0;
    int pieces = 0;
    for (int j = 0; j < n; j += GEMM_PIECE, pieces++) {
        int w = std::min(GEMM_PIECE, n - j);
        CB(cublasGemmEx(hd, CUBLAS_OP_T, CUBLAS_OP_N, m, w, k, &alpha, A, CUDA_R_8I, k, B + (u64)j * k, CUDA_R_8I, k,
                        &beta, C + (u64)j * m, CUDA_R_32I, m, CUBLAS_COMPUTE_32I, CUBLAS_GEMM_DEFAULT));
    }
    return pieces;
}

// Entries of C against the integer sum on the host: `samples` entries, each exact.
static bool gemm_agrees(const std::vector<int8_t>& a, const std::vector<int8_t>& b, const int32_t* dC, int m, int n,
                        int k, int samples, Draw& d) {
    for (int s = 0; s < samples; s++) {
        int i = (int)(d.next64() % m), j = (int)(d.next64() % n);
        int64_t want = 0;
        for (int l = 0; l < k; l++) want += (int64_t)a[(u64)i * k + l] * b[(u64)j * k + l];
        int32_t got = 0;
        CK(cudaMemcpy(&got, dC + (u64)i + (u64)j * m, sizeof(int32_t), cudaMemcpyDeviceToHost));
        if (got != want) {
            fprintf(stderr, "gemm %dx%dx%d: C[%d,%d] = %d, want %lld\n", m, k, n, i, j, got, (long long)want);
            return false;
        }
    }
    return true;
}

static std::vector<int8_t> random_i8(u64 n, Draw& d) {
    std::vector<int8_t> v(n);
    for (u64 i = 0; i < n; i++) v[i] = (int8_t)(d.next64() & 0xff);
    return v;
}

// Operands of one sign and large: 100 to 127, or -101 to -128. With k of 2,048 or more their sums pass 2^24,
// beyond which a float of 32 bits loses low bits, so a product that went through floats would not be exact.
static std::vector<int8_t> big_i8(u64 n, Draw& d, bool negative) {
    std::vector<int8_t> v(n);
    for (u64 i = 0; i < n; i++) {
        int x = 100 + (int)(d.next64() % 28);
        v[i] = (int8_t)(negative ? -x - 1 : x);
    }
    return v;
}

// ---------------------------------------------------------------------------------------------------------
// check

static int g_failed = 0;

static void report(const char* name, bool ok, const std::string& detail = "") {
    printf("CHECK %s %s%s%s\n", name, ok ? "ok" : "FAIL", detail.empty() ? "" : " ", detail.c_str());
    fflush(stdout);
    if (!ok) g_failed++;
}

static Vec2 random2(u64 n, Draw& d) {
    Vec2 v(n);
    for (auto& x : v) x = d.gl2();
    return v;
}
static std::vector<u64> random1(u64 n, Draw& d) {
    std::vector<u64> v(n);
    for (auto& x : v) x = d.gl();
    return v;
}
static bool same2(const Vec2& a, const Vec2& b) {
    if (a.size() != b.size()) return false;
    for (u64 i = 0; i < a.size(); i++)
        if (!e_eq(a[i], b[i])) return false;
    return true;
}

template <class PH, class PD>
static void check_row_tree(const char* name, const PH& perm_host, u32 cols, u32 h, Draw& d) {
    u64 n = 1ull << h, size = 2 * n;
    std::vector<u64> host_cw(cols * size);
    Encoder enc(h);
    u64* col = dalloc<u64>(n);
    std::vector<u64*> dcw(cols);
    bool enc_ok = true;
    for (u32 c = 0; c < cols; c++) {
        std::vector<u64> v = random1(n, d);
        encode_host(v.data(), h, &host_cw[c * size]);
        CK(cudaMemcpy(col, v.data(), n * 8, cudaMemcpyHostToDevice));
        dcw[c] = dalloc<u64>(size);
        enc.encode(col, dcw[c]);
        std::vector<u64> got = download(dcw[c], size);
        enc_ok = enc_ok && std::equal(got.begin(), got.end(), &host_cw[c * size]);
    }
    u32* states = dalloc<u32>(8 * size);
    u32* leaves = dalloc<u32>(8 * size);
    u32* scratch = dalloc<u32>(4 * size + 8);
    std::vector<const u64*> cw(dcw.begin(), dcw.end());
    hash_rows_dev(cw, size, states);
    k_row_leaves<PD><<<grid_for(size, 256), 256>>>(states, size, leaves);
    CKL();
    u32 got[8], want[8];
    tree_root_dev<PD>(leaves, size, scratch, got);
    row_tree_root_host(perm_host, host_cw.data(), cols, size, want);
    char detail[96];
    snprintf(detail, sizeof detail, "cols=%u h=%u", cols, h);
    report(name, enc_ok && std::memcmp(got, want, 32) == 0, detail);
    for (auto p : dcw) dfree(p);
    dfree(col);
    dfree(states);
    dfree(leaves);
    dfree(scratch);
}

static int run_check() {
    Draw d{2026};
    // The encoding, against ntt.rs's order (host), across the passes' shapes.
    for (u32 h : {1u, 3u, 10u, 11u, 12u, 20u}) {
        u64 n = 1ull << h;
        std::vector<u64> v = random1(n, d), want(2 * n);
        encode_host(v.data(), h, want.data());
        u64* col = upload(v);
        u64* out = dalloc<u64>(2 * n);
        Encoder enc(h);
        enc.encode(col, out);
        std::vector<u64> got = download(out, 2 * n);
        report("encode", got == want, "h=" + std::to_string(h));
        dfree(col);
        dfree(out);
    }
    // The rows' hashes, leaves and tree, with the stand-in (the prover's tests) and with Shape.
    check_row_tree<StandIn, StandIn>("row_tree_standin", StandIn{}, 13, 9, d);
    check_row_tree<StandIn, StandIn>("row_tree_standin", StandIn{}, 210, 6, d);
    check_row_tree<StandIn, StandIn>("row_tree_standin", StandIn{}, 15, 5, d);
    check_row_tree<Shape, ShapeDev>("row_tree_shape", Shape{&h_shape}, 210, 8, d);

    // The zero-check of the first slice on 2^14 points.
    {
        u32 n = 2 + F_LOG;
        u64 len = 1ull << n;
        ZeroInput in;
        in.n = n;
        for (int c = 0; c < U_COLUMNS; c++) in.u[c] = random2(len, d);
        in.y = random2(len, d);
        in.eq = random2(len, d);
        in.m = random2(1ull << F_LOG, d);
        in.b = random2(1ull << F_LOG, d);
        for (int c = 0; c < ROW_VALUES; c++) in.p[c] = random2(1ull << (n - F_LOG), d);
        Gl2 gamma = d.gl2(), delta = d.gl2();
        Vec2 coeff = random2(TERMS, d), r = random2(n, d);
        Vec2 want(6 * n), got(6 * n);
        zero_check_host(in, gamma, delta, coeff.data(), r.data(), want.data());
        ZeroDev Z;
        Z.n = n;
        for (int c = 0; c < U_COLUMNS; c++) Z.u[c].init(len, upload(in.u[c]));
        Z.y.init(len, upload(in.y));
        Z.eq.init(len, upload(in.eq));
        Z.m.init(1ull << F_LOG, upload(in.m));
        Z.b.init(1ull << F_LOG, upload(in.b));
        for (int c = 0; c < ROW_VALUES; c++) Z.p[c].init(1ull << (n - F_LOG), upload(in.p[c]));
        Gl2* dcoeff = upload(coeff);
        zero_check_dev(Z, gamma, delta, dcoeff, r.data(), got.data());
        report("zero_check", same2(got, want), "n=" + std::to_string(n));
        dfree(dcoeff);
        for (int c = 0; c < U_COLUMNS; c++) Z.u[c].release();
        Z.y.release();
        Z.eq.release();
        Z.m.release();
        Z.b.release();
        for (int c = 0; c < ROW_VALUES; c++) Z.p[c].release();
    }
    // A lookup argument of 2^10 leaves.
    {
        u32 k = 10;
        Vec2 p = random2(1ull << k, d), q = random2(1ull << k, d), want, got;
        gkr_host(p, q, k, Draw{77}, want);
        std::vector<Gl2*> P(k + 1), Q(k + 1);
        for (u32 i = 0; i < k; i++) {
            P[i] = dalloc<Gl2>(1ull << i);
            Q[i] = dalloc<Gl2>(1ull << i);
        }
        P[k] = upload(p);
        Q[k] = upload(q);
        GkrBufs B;
        B.alloc(k);
        gkr_dev(P, Q, k, B, Draw{77}, &got);
        report("gkr", same2(got, want), "k=" + std::to_string(k));
        B.release();
        for (u32 i = 0; i <= k; i++) {
            dfree(P[i]);
            dfree(Q[i]);
        }
    }
    // The batching over 2^12 elements.
    {
        u32 n = 12;
        std::vector<u64> v = random1(1ull << n, d);
        Vec2 w = random2(1ull << n, d), want, got;
        batching_host(v, w, n, Draw{91}, want);
        u64* dv = upload(v);
        Folding fw, vv;
        fw.init(1ull << n, upload(w));
        vv.init(1ull << (n - 1));
        batching_dev(dv, fw, vv, n, Draw{91}, &got);
        report("batching", same2(got, want), "n=" + std::to_string(n));
        dfree(dv);
        fw.release();
        vv.release();
    }
    // An opening of a codeword of 2^11, with the stand-in and with Shape; and a combination of 13 columns.
    for (int shape = 0; shape < 2; shape++) {
        u32 h = 10;
        Vec2 g = random2(1ull << h, d), e = random2(1ull << h, d), layer = random2(2ull << h, d), want, got;
        std::vector<u32> want_roots, got_roots;
        Folding fg, fe;
        fg.init(1ull << h, upload(g));
        fe.init(1ull << h, upload(e));
        Gl2* dl = upload(layer);
        OpenBufs ob;
        ob.alloc(2ull << h);
        if (shape) {
            opening_host(Shape{&h_shape}, g, e, layer, h, Draw{92}, want, want_roots);
            opening_dev<ShapeDev>(fg, fe, dl, h, ob, Draw{92}, &got, &got_roots);
        } else {
            opening_host(StandIn{}, g, e, layer, h, Draw{92}, want, want_roots);
            opening_dev<StandIn>(fg, fe, dl, h, ob, Draw{92}, &got, &got_roots);
        }
        report(shape ? "opening_shape" : "opening_standin", same2(got, want) && got_roots == want_roots,
               "h=" + std::to_string(h));
        dfree(dl);
        ob.release();
        fg.release();
        fe.release();
    }
    {
        u32 cols = 13;
        u64 size = 1 << 11;
        std::vector<u64> cw = random1(cols * size, d);
        Vec2 coeff = random2(cols, d), want(size);
        for (u64 j = 0; j < size; j++) want[j] = combine_at(cw.data(), size, cols, coeff.data(), j);
        u64* dcw = upload(cw);
        Gl2* dc = upload(coeff);
        Gl2* out = dalloc<Gl2>(size);
        k_combine<<<grid_for(size, 256), 256>>>(dcw, size, cols, dc, out);
        CKL();
        report("combine", same2(download(out, size), want), "cols=13");
        dfree(dcw);
        dfree(dc);
        dfree(out);
    }
    // The rates' kernels compute what their host bodies compute.
    {
        u32 blocks = 4;
        u64 iters = 64;
        u64* out = dalloc<u64>(blocks * 256);
        for (int kind = 0; kind < 8; kind++) {
            run_op_kind(kind, blocks, iters, out);
            std::vector<u64> got = download(out, blocks * 256);
            bool ok = true;
            for (u64 t = 0; t < blocks * 256; t++) ok = ok && got[t] == op_host(kind, t, iters);
            report((std::string("op_") + OP_NAMES[kind]).c_str(), ok);
        }
        dfree(out);
    }
    // The cells.
    {
        u64 n = 4096;
        std::vector<int64_t> v(n);
        for (auto& x : v) x = (int64_t)d.next64();
        int64_t* dv = upload(v);
        uint16_t* dc = dalloc<uint16_t>(4 * n);
        k_cells<<<grid_for(n, 256), 256>>>(dv, dc, n);
        CKL();
        std::vector<uint16_t> got = download(dc, 4 * n);
        bool ok = true;
        for (u64 i = 0; i < n; i++)
            for (int l = 0; l < 4; l++) ok = ok && got[4 * i + l] == (uint16_t)(((u64)v[i] + (1ull << 63)) >> (16 * l));
        report("cells", ok);
        dfree(dv);
        dfree(dc);
    }
    // The 8-bit product, exact against the host on sampled entries.
    {
        cublasHandle_t hd;
        CB(cublasCreate(&hd));
        // values: 0 any byte; 1 large, of opposite signs (sums near -4 x 10^7 at k = 3,072). The third shape is
        // taken in two pieces.
        for (auto shape : std::vector<std::array<int, 4>>{{64, 96, 200, 0}, {1024, 768, 3072, 0}, {64, 3072, 96, 1},
                                                          {16, 64, 70016, 0}}) {
            int m = shape[0], k = shape[1], n = shape[2];
            bool big = shape[3] == 1;
            std::vector<int8_t> a = big ? big_i8((u64)m * k, d, false) : random_i8((u64)m * k, d);
            std::vector<int8_t> b = big ? big_i8((u64)n * k, d, true) : random_i8((u64)n * k, d);
            int8_t* dA = upload(a);
            int8_t* dB = upload(b);
            int32_t* dC = dalloc<int32_t>((u64)m * n);
            int pieces = gemm_i8(hd, dA, dB, dC, m, n, k);
            CK(cudaDeviceSynchronize());
            char detail[96];
            snprintf(detail, sizeof detail, "m=%d k=%d n=%d pieces=%d values=%s", m, k, n, pieces, big ? "large" : "any");
            report("gemm_i8", gemm_agrees(a, b, dC, m, n, k, 2000, d), detail);
            dfree(dA);
            dfree(dB);
            dfree(dC);
        }
        CB(cublasDestroy(hd));
    }
    printf("CHECKS %s: %d failed\n", g_failed ? "FAILED" : "PASSED", g_failed);
    return g_failed ? 1 : 0;
}

// ---------------------------------------------------------------------------------------------------------
// time

static void result(const std::string& what, std::pair<double, double> s, const std::string& extra = "") {
    printf("RESULT %s seconds=%.9f min=%.9f reps=%d%s%s\n", what.c_str(), s.first, s.second, g_reps,
           extra.empty() ? "" : " ", extra.c_str());
    fflush(stdout);
}

static int run_time(bool quick) {
    Draw d{13};
    cudaDeviceProp prop;
    CK(cudaGetDeviceProperties(&prop, 0));
    int sms = prop.multiProcessorCount;

    // Rates of single operations.
    {
        u32 blocks = 16 * sms;
        u64* out = dalloc<u64>((u64)blocks * 256);
        for (int kind = 0; kind < 8; kind++) {
            u64 iters = kind == 6 ? 256 : (kind == 7 ? 64 : (kind == 1 || kind == 3 || kind == 5 ? 4096 : 16384));
            if (quick) iters /= 16;
            auto s = timed([&] { run_op_kind(kind, blocks, iters, out); });
            double ops = (double)blocks * 256 * iters * OP_CHAINS[kind];
            char extra[160];
            snprintf(extra, sizeof extra, "ops=%.0f per_second=%.6e threads=%u iters=%llu", ops, ops / s.first,
                     blocks * 256, (unsigned long long)iters);
            result(std::string("op=") + OP_NAMES[kind], s, extra);
        }
        dfree(out);
    }
    // Memory: a copy.
    {
        u64 n = quick ? 1ull << 24 : 1ull << 28;
        u64* a = dalloc<u64>(n);
        u64* b = dalloc<u64>(n);
        CK(cudaMemset(a, 1, n * 8));
        auto s = timed([&] {
            k_copy<<<grid_for(n, 256, 1 << 20), 256>>>(a, b, n);
            CKL();
        });
        char extra[96];
        snprintf(extra, sizeof extra, "bytes=%llu per_second=%.6e", (unsigned long long)(16 * n), 16.0 * n / s.first);
        result("copy", s, extra);
        dfree(a);
        dfree(b);
    }
    // The encoding of a column of 2^h, its twiddles made once; then one block of SHA-256 of every row of 8
    // codewords, the last block of rows of 210 columns, the leaves and the tree, with Shape.
    u32 h = quick ? 18 : 24;
    {
        u64 n = 1ull << h, size = 2 * n;
        Encoder enc(h);
        auto s = timed([&] { enc.make_twiddles(); });
        result("pass=twiddles logn=" + std::to_string(h + 1), s, "entries=" + std::to_string((2ull << h) - 1));
        std::vector<u64> v = random1(n, d);
        u64* col = upload(v);
        std::vector<u64*> cw(8);
        for (auto& p : cw) p = dalloc<u64>(size);
        s = timed([&] { enc.encode(col, cw[0]); });
        result("pass=encode h=" + std::to_string(h), s, "elements=" + std::to_string(n));
        for (int c = 1; c < 8; c++) enc.encode(col, cw[c]);
        u32* states = dalloc<u32>(8 * size);
        k_sha_init<<<grid_for(size, 256), 256>>>(states, size);
        CKL();
        Cols8 c8;
        for (int i = 0; i < 8; i++) c8.p[i] = cw[i];
        s = timed([&] {
            k_sha_block<<<grid_for(size, 256), 256>>>(c8, states, size);
            CKL();
        });
        result("pass=sha_block", s, "rows=" + std::to_string(size));
        s = timed([&] {
            k_sha_final<<<grid_for(size, 256), 256>>>(c8, 2, 210, states, size);
            CKL();
        });
        result("pass=sha_final", s, "rows=" + std::to_string(size) + " remainder=2");
        for (auto p : cw) dfree(p);
        dfree(col);
        u32* leaves = dalloc<u32>(8 * size);
        s = timed([&] {
            k_row_leaves<ShapeDev><<<grid_for(size, 256), 256>>>(states, size, leaves);
            CKL();
        });
        result("pass=leaves", s, "rows=" + std::to_string(size));
        u32* scratch = dalloc<u32>(4 * size + 8);
        s = timed([&] {
            u32 root[8];
            tree_root_dev<ShapeDev>(leaves, size, scratch, root);
        });
        result("pass=tree", s, "leaves=" + std::to_string(size));
        dfree(states);
        dfree(leaves);
        dfree(scratch);
    }
    // The zero-check of the first slice on 2^n points (n = log T + F_LOG), from the committed values of the
    // base field: their conversion, the table of the equality polynomial, every round with its sums copied
    // back, and the folds.
    {
        u32 log_t = quick ? 4 : 12, n = log_t + F_LOG;
        u64 len = 1ull << n;
        std::vector<u64> base = random1(len, d);
        u64* dbase = upload(base);
        Vec2 z = random2(n, d), r = random2(n, d), coeff = random2(TERMS, d), sums(6 * n);
        Gl2* dcoeff = upload(coeff);
        Gl2 gamma = d.gl2(), delta = d.gl2();
        Vec2 small = random2(1ull << F_LOG, d), rowv = random2(1ull << log_t, d);
        ZeroDev Z;
        Z.n = n;
        for (int c = 0; c < U_COLUMNS; c++) Z.u[c].init(len);
        Z.y.init(len);
        Z.eq.init(len);
        Z.m.init(1ull << F_LOG);
        Z.b.init(1ull << F_LOG);
        for (int c = 0; c < ROW_VALUES; c++) Z.p[c].init(1ull << log_t);
        auto s = timed([&] {
            for (int c = 0; c < U_COLUMNS; c++) {
                Z.u[c].reset();
                k_to2<<<grid_for(len, 256), 256>>>(dbase, Z.u[c].cur, len);
                CKL();
            }
            Z.y.reset();
            k_to2<<<grid_for(len, 256), 256>>>(dbase, Z.y.cur, len);
            CKL();
            Z.eq.reset();
            eq_table_dev(Z.eq.cur, z);
            Z.m.reset();
            Z.b.reset();
            CK(cudaMemcpy(Z.m.cur, small.data(), small.size() * sizeof(Gl2), cudaMemcpyHostToDevice));
            CK(cudaMemcpy(Z.b.cur, small.data(), small.size() * sizeof(Gl2), cudaMemcpyHostToDevice));
            for (int c = 0; c < ROW_VALUES; c++) {
                Z.p[c].reset();
                CK(cudaMemcpy(Z.p[c].cur, rowv.data(), rowv.size() * sizeof(Gl2), cudaMemcpyHostToDevice));
            }
            zero_check_dev(Z, gamma, delta, dcoeff, r.data(), sums.data());
        });
        for (int c = 0; c < U_COLUMNS; c++) Z.u[c].release();
        Z.y.release();
        Z.eq.release();
        Z.m.release();
        Z.b.release();
        for (int c = 0; c < ROW_VALUES; c++) Z.p[c].release();
        result("pass=zero_check log_t=" + std::to_string(log_t), s, "points=" + std::to_string(len));
        dfree(dbase);
        dfree(dcoeff);
    }
    // A lookup argument of 2^k leaves: its layers, then every layer's rounds.
    {
        u32 k = quick ? 16 : 24;
        std::vector<Gl2*> P(k + 1), Q(k + 1);
        for (u32 i = 0; i <= k; i++) {
            P[i] = dalloc<Gl2>(1ull << i);
            Q[i] = dalloc<Gl2>(1ull << i);
        }
        Vec2 p = random2(1ull << k, d), q = random2(1ull << k, d);
        CK(cudaMemcpy(P[k], p.data(), p.size() * sizeof(Gl2), cudaMemcpyHostToDevice));
        CK(cudaMemcpy(Q[k], q.data(), q.size() * sizeof(Gl2), cudaMemcpyHostToDevice));
        GkrBufs B;
        B.alloc(k);
        auto s = timed([&] { gkr_dev(P, Q, k, B, Draw{5}, nullptr); });
        result("pass=gkr k=" + std::to_string(k), s, "leaves=" + std::to_string(1ull << k));
        B.release();
        for (u32 i = 0; i <= k; i++) {
            dfree(P[i]);
            dfree(Q[i]);
        }
    }
    // The batching over 2^n elements: the table of its weights, then its rounds.
    {
        u32 n = quick ? 18 : 24;
        std::vector<u64> v = random1(1ull << n, d);
        u64* dv = upload(v);
        Vec2 z = random2(n, d);
        Folding w, vv;
        w.init(1ull << n);
        vv.init(1ull << (n - 1));
        auto s = timed([&] {
            w.reset();
            eq_table_dev(w.cur, z);
            batching_dev(dv, w, vv, n, Draw{6}, nullptr);
        });
        result("pass=batching n=" + std::to_string(n), s, "elements=" + std::to_string(1ull << n));
        dfree(dv);
        w.release();
        vv.release();
    }
    // An opening: the combination of 8 columns of a codeword of 2^(h+1), then the rounds and folds with
    // their trees (Shape).
    {
        u64 size = 2ull << h;
        u32 cols = 8;
        std::vector<u64> cw = random1(cols * size, d);
        u64* dcw = upload(cw);
        Vec2 coeff = random2(cols, d);
        Gl2* dc = upload(coeff);
        Gl2* layer = dalloc<Gl2>(size);
        auto s = timed([&] {
            k_combine<<<grid_for(size, 256), 256>>>(dcw, size, cols, dc, layer);
            CKL();
        });
        result("pass=combine cols=8", s, "positions=" + std::to_string(size));
        dfree(dcw);
        Folding fg, fe;
        fg.init(size / 2, upload(random2(size / 2, d)));
        fe.init(size / 2, upload(random2(size / 2, d)));
        OpenBufs ob;
        ob.alloc(size);
        s = timed([&] {
            fg.reset();
            fe.reset();
            opening_dev<ShapeDev>(fg, fe, layer, h, ob, Draw{7}, nullptr, nullptr);
        });
        result("pass=opening h=" + std::to_string(h), s, "codeword=" + std::to_string(size));
        dfree(dc);
        dfree(layer);
        fg.release();
        fe.release();
        ob.release();
    }
    // Cutting values into cells.
    {
        u64 n = quick ? 1ull << 20 : 1ull << 26;
        std::vector<int64_t> v(n);
        for (auto& x : v) x = (int64_t)d.next64();
        int64_t* dv = upload(v);
        uint16_t* dcells = dalloc<uint16_t>(4 * n);
        auto s = timed([&] {
            k_cells<<<grid_for(n, 256, 1 << 20), 256>>>(dv, dcells, n);
            CKL();
        });
        result("pass=cells", s, "cells=" + std::to_string(4 * n));
        dfree(dv);
        dfree(dcells);
    }
    // The 8-bit product at the two models' layer shapes with 1,024 positions: GPT-2 124M (768, 3,072, the
    // head of 50,257) and Gemma 3 270M (640, 2,048, the head of 262,144); n rounded up to a multiple of 16.
    {
        cublasHandle_t hd;
        CB(cublasCreate(&hd));
        struct Shp {
            const char* model;
            int m, k, n;
        };
        std::vector<Shp> shapes = {{"gpt2", 1024, 768, 3072},   {"gpt2", 1024, 3072, 768},  {"gpt2", 1024, 768, 50257},
                                   {"gemma3", 1024, 640, 2048}, {"gemma3", 1024, 2048, 640}, {"gemma3", 1024, 640, 262144}};
        for (auto sh : shapes) {
            int n_run = (sh.n + 15) / 16 * 16;
            if (quick && sh.n > 4096) continue;
            // large operands of opposite signs, so that the sampled entries check sums past 2^24 where k allows
            std::vector<int8_t> a = big_i8((u64)sh.m * sh.k, d, false), b = big_i8((u64)n_run * sh.k, d, true);
            int8_t* dA = upload(a);
            int8_t* dB = upload(b);
            int32_t* dC = dalloc<int32_t>((u64)sh.m * n_run);
            int pieces = 0;
            auto s = timed([&] { pieces = gemm_i8(hd, dA, dB, dC, sh.m, n_run, sh.k); });
            bool ok = gemm_agrees(a, b, dC, sh.m, n_run, sh.k, 200, d);
            double macs = (double)sh.m * sh.k * n_run;
            char extra[220];
            snprintf(extra, sizeof extra,
                     "model=%s m=%d k=%d n=%d n_run=%d pieces=%d macs=%.0f per_second=%.6e values=large exact=%s",
                     sh.model, sh.m, sh.k, sh.n, n_run, pieces, macs, macs / s.first, ok ? "yes" : "NO");
            result("pass=gemm_i8", s, extra);
            if (!ok) g_failed++;
            dfree(dA);
            dfree(dB);
            dfree(dC);
        }
        CB(cublasDestroy(hd));
    }
    return g_failed ? 1 : 0;
}

static void info() {
    int dev = 0, rt = 0, drv = 0;
    cudaDeviceProp p;
    CK(cudaGetDeviceProperties(&p, dev));
    CK(cudaRuntimeGetVersion(&rt));
    CK(cudaDriverGetVersion(&drv));
    int clock_khz = 0, mem_clock_khz = 0, bus = 0;
    CK(cudaDeviceGetAttribute(&clock_khz, cudaDevAttrClockRate, dev));
    CK(cudaDeviceGetAttribute(&mem_clock_khz, cudaDevAttrMemoryClockRate, dev));
    CK(cudaDeviceGetAttribute(&bus, cudaDevAttrGlobalMemoryBusWidth, dev));
    printf("RESULT device name=\"%s\" cc=%d.%d sms=%d clock_khz=%d memory_bytes=%llu memory_clock_khz=%d "
           "bus_bits=%d l2_bytes=%d runtime=%d driver=%d\n",
           p.name, p.major, p.minor, p.multiProcessorCount, clock_khz, (unsigned long long)p.totalGlobalMem,
           mem_clock_khz, bus, p.l2CacheSize, rt, drv);
    fflush(stdout);
}

int main(int argc, char** argv) {
    if (argc < 2) {
        fprintf(stderr, "usage: bench info | check | time [--quick] [--reps N]\n");
        return 2;
    }
    std::string mode = argv[1];
    bool quick = false;
    for (int i = 2; i < argc; i++) {
        if (!strcmp(argv[i], "--quick")) quick = true;
        if (!strcmp(argv[i], "--reps") && i + 1 < argc) g_reps = std::max(1, atoi(argv[++i]));
    }
    shape_consts(&h_shape);
    CK(cudaMemcpyToSymbol(d_shape, &h_shape, sizeof(ShapeConsts)));
    g_partials = dalloc<Gl2>(ROUND_GRID * 6);
    g_sum = dalloc<Gl2>(6);
    info();
    if (mode == "info") return 0;
    if (mode == "check") return run_check();
    if (mode == "time") return run_time(quick);
    fprintf(stderr, "unknown mode %s\n", mode.c_str());
    return 2;
}
