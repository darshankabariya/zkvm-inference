// Goldilocks, g = 2^64 - 2^32 + 1, and its extension of degree 2 by x^2 = 7, computed as
// crates/tensor/verify/src/field.rs computes them: every value below g, the reduction of a 128-bit
// product by 2^64 = 2^32 - 1 and 2^96 = -1 modulo g, the product in the extension as four products.
#pragma once

#include "common.cuh"

namespace zk {

constexpr u64 G = 0xFFFFFFFF00000001ull;
constexpr u64 EPS = 0xFFFFFFFFull;  // 2^64 modulo g
constexpr u64 GL_W = 7;             // the extension is by x^2 = 7
constexpr u64 INV2 = 0x7FFFFFFF80000001ull;

ZK_HD u64 mulhi(u64 a, u64 b) {
#if defined(__CUDA_ARCH__)
    return __umul64hi(a, b);
#else
    return (u64)(((unsigned __int128)a * b) >> 64);
#endif
}

// hi * 2^64 + lo modulo g (field.rs, reduce_gl).
ZK_HD u64 reduce(u64 hi, u64 lo) {
    u64 hi_hi = hi >> 32, hi_lo = hi & EPS;
    u64 t0 = lo - hi_hi;
    if (lo < hi_hi) t0 -= EPS;
    u64 t1 = hi_lo * EPS;
    u64 t2 = t0 + t1;
    if (t2 < t0) t2 += EPS;
    return t2 >= G ? t2 - G : t2;
}

ZK_HD u64 gadd(u64 a, u64 b) {
    u64 s = a + b;
    if (s < a) return s + EPS;
    return s >= G ? s - G : s;
}

ZK_HD u64 gsub(u64 a, u64 b) { return a >= b ? a - b : (a - b) - EPS; }

ZK_HD u64 gmul(u64 a, u64 b) { return reduce(mulhi(a, b), a * b); }

ZK_HD u64 ghalf(u64 a) { return (a & 1) == 0 ? a >> 1 : (a >> 1) + (G >> 1) + 1; }

ZK_HD u64 gpow(u64 base, u64 e) {
    u64 acc = 1;
    while (e > 0) {
        if (e & 1) acc = gmul(acc, base);
        base = gmul(base, base);
        e >>= 1;
    }
    return acc;
}

// A primitive 2^log_n-th root of unity: 7 to the power (g - 1) / 2^log_n (field.rs, root_of_unity).
ZK_HD u64 root_of_unity(u32 log_n) { return gpow(7, (G - 1) >> log_n); }

// The inverse by Fermat; zero for zero.
ZK_HD u64 ginv(u64 a) { return gpow(a, G - 2); }

struct Gl2 {
    u64 c0, c1;
};

ZK_HD Gl2 e_zero() { return Gl2{0, 0}; }
ZK_HD Gl2 e_one() { return Gl2{1, 0}; }
ZK_HD Gl2 e_base(u64 b) { return Gl2{b, 0}; }
ZK_HD bool e_eq(Gl2 a, Gl2 b) { return a.c0 == b.c0 && a.c1 == b.c1; }
ZK_HD Gl2 e_add(Gl2 a, Gl2 b) { return Gl2{gadd(a.c0, b.c0), gadd(a.c1, b.c1)}; }
ZK_HD Gl2 e_sub(Gl2 a, Gl2 b) { return Gl2{gsub(a.c0, b.c0), gsub(a.c1, b.c1)}; }
ZK_HD Gl2 e_neg(Gl2 a) { return e_sub(e_zero(), a); }
ZK_HD Gl2 e_half(Gl2 a) { return Gl2{ghalf(a.c0), ghalf(a.c1)}; }

// (a0 + a1 x)(b0 + b1 x) = a0 b0 + 7 a1 b1 + (a0 b1 + a1 b0) x. The constant term adds 7 times a reduced
// product to an unreduced one, below 2^128 (field.rs, Gl2::mul).
ZK_HD Gl2 e_mul(Gl2 a, Gl2 b) {
    u64 r11 = gmul(a.c1, b.c1);
    u64 lo = a.c0 * b.c0, hi = mulhi(a.c0, b.c0);
    u64 w_lo = r11 * GL_W, w_hi = mulhi(r11, GL_W);
    u64 s = lo + w_lo;
    hi += w_hi + (s < lo ? 1 : 0);
    return Gl2{reduce(hi, s), gadd(gmul(a.c0, b.c1), gmul(a.c1, b.c0))};
}

// The product by an element of Goldilocks: two products.
ZK_HD Gl2 e_mul_base(Gl2 a, u64 b) { return Gl2{gmul(a.c0, b), gmul(a.c1, b)}; }

// The three limbs of an element in the transcript: 30, 30 and 4 bits (field.rs, gl_limbs).
ZK_HD void gl_limbs(u64 v, u32* out) {
    out[0] = (u32)(v & 0x3FFFFFFFull);
    out[1] = (u32)((v >> 30) & 0x3FFFFFFFull);
    out[2] = (u32)(v >> 60);
}

}  // namespace zk
