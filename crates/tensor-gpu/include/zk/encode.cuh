// The encoding of a column (crates/tensor/prove/src/ntt.rs): the Möbius transform of its 2^h values, then
// a number-theoretic transform of 2^(h+1) points, the input loaded in bit-reversed order and zero past
// 2^h, butterflies from the smallest blocks up. The host's functions below follow ntt.rs step by step;
// the card's kernels (cuda/bench.cu) do the same butterflies in another order of memory and must give the
// same codeword, which the bench's `check` compares.
#pragma once

#include <vector>

#include "field.cuh"

namespace zk {

ZK_HD u64 bitrev(u64 i, u32 bits) {
    if (bits == 0) return 0;
#if defined(__CUDA_ARCH__)
    return __brevll(i) >> (64 - bits);
#else
    u64 r = 0;
    for (u32 b = 0; b < bits; b++) r |= ((i >> b) & 1) << (bits - 1 - b);
    return r;
#endif
}

// The twiddle of stage t (blocks of 2^(t+1)) at position j below 2^t: w_(t+1)^j, w_(t+1) a primitive
// 2^(t+1)-th root of unity. ntt.rs takes it as tw[j * n / 2^(t+1)] of the powers of the n-th root; the
// two are the same element, as root_of_unity(log n)^(2^(log n - t - 1)) = root_of_unity(t + 1). The
// card keeps one table of every stage's twiddles, stage t at offset 2^t - 1.
ZK_HD u64 twiddle_offset(u32 t) { return (1ull << t) - 1; }

// ntt.rs, mobius.
inline void mobius_host(u64* v, u32 h) {
    u64 n = 1ull << h;
    for (u64 half = 1; half < n; half *= 2)
        for (u64 blk = 0; blk < n; blk += 2 * half)
            for (u64 i = 0; i < half; i++) v[blk + half + i] = gsub(v[blk + half + i], v[blk + i]);
}

// ntt.rs, ntt: out[j] = sum_m c[m] w^(j m), j below 2^log_n.
inline void ntt_host(const u64* c, u64 clen, u32 log_n, u64* a) {
    u64 n = 1ull << log_n;
    for (u64 i = 0; i < n; i++) {
        u64 k = bitrev(i, log_n);
        a[i] = k < clen ? c[k] : 0;
    }
    u64 w = root_of_unity(log_n);
    std::vector<u64> tw(n / 2 > 1 ? n / 2 : 1, 1);
    for (u64 i = 1; i < tw.size(); i++) tw[i] = gmul(tw[i - 1], w);
    for (u64 m = 2; m <= n; m *= 2) {
        u64 half = m / 2, stride = n / m;
        for (u64 blk = 0; blk < n; blk += m)
            for (u64 j = 0; j < half; j++) {
                u64 t = gmul(tw[j * stride], a[blk + half + j]);
                u64 x = a[blk + j];
                a[blk + j] = gadd(x, t);
                a[blk + half + j] = gsub(x, t);
            }
    }
}

// ntt.rs, encode: the codeword of a column of 2^h values, 2^(h+1) elements.
inline void encode_host(const u64* column, u32 h, u64* out) {
    std::vector<u64> c(column, column + (1ull << h));
    mobius_host(c.data(), h);
    ntt_host(c.data(), c.size(), h + 1, out);
}

}  // namespace zk
