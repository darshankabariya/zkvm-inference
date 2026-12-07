// Two permutations of 16 elements of KoalaBear, q = 2^31 - 2^24 + 1, the field of SP1's Poseidon2.
//
// - The stand-in of crates/tensor/verify/src/sponge.rs (`stand_in::test_permute`), bit for bit: the tests
//   of the prover use it, so the trees made here can be compared with the prover's.
// - `Shape`: a permutation of the shape of SP1's Poseidon2 (width 16, 8 full rounds and 20 partial ones,
//   the S-box x^3; research/evidence/sp1-findings.md, H21), to time on a card what a call costs. Its
//   constants are not SP1's: they are made by `shape_consts` from a counter, so its output is not
//   SP1's Poseidon2 and must never be taken for it. No constant of SP1's permutation is written in this
//   repository. Its internal layer multiplies by general constants where SP1's multiplies by powers of
//   two, so a call here costs at least what one of SP1's would on the same card, by this reading.
#pragma once

#include "common.cuh"

namespace zk {

constexpr u32 Q = 2130706433u;  // 2^31 - 2^24 + 1

// sponge.rs, stand_in::test_permute.
ZK_HD void standin_permute(u32 s[16]) {
    for (u64 round = 0; round < 8; round++) {
        u64 sum = 0;
        for (int i = 0; i < 16; i++) sum += s[i];
        for (int i = 0; i < 16; i++) {
            u64 x = ((u64)s[i] + sum + round * 31 + (u64)i * 7919) % Q;
            s[i] = (u32)(((x * x % Q) * x % Q + 1) % Q);
        }
    }
}

// KoalaBear in Montgomery form, R = 2^32: a value a is held as a R mod q.
constexpr u32 kb_inverse_mod_2_32(u32 p) {
    u32 inv = p;  // right to 3 bits, as p is odd
    for (int i = 0; i < 4; i++) inv *= 2u - p * inv;
    return inv;
}
constexpr u32 KB_MU = kb_inverse_mod_2_32(Q);
static_assert((u32)(Q * KB_MU) == 1u, "q times its inverse modulo 2^32");

ZK_HD u32 kb_add(u32 a, u32 b) {
    u32 s = a + b;  // below 2q < 2^32
    return s >= Q ? s - Q : s;
}
ZK_HD u32 kb_sub(u32 a, u32 b) { return a >= b ? a - b : a + Q - b; }
// x R^-1 mod q for x below q 2^32.
ZK_HD u32 kb_reduce(u64 x) {
    u32 t = (u32)x * KB_MU;
    u64 u = (u64)t * Q;
    u32 xh = (u32)(x >> 32), uh = (u32)(u >> 32);
    return xh >= uh ? xh - uh : xh + Q - uh;
}
ZK_HD u32 kb_mul(u32 a, u32 b) { return kb_reduce((u64)a * b); }
ZK_HD u32 kb_cube(u32 a) { return kb_mul(kb_mul(a, a), a); }

struct ShapeConsts {
    u32 full[8][16];
    u32 part[20];
    u32 diag[16];
};

// Constants for `Shape`, from SplitMix64 (Steele, Lea and Flood, 2014) on a counter, each reduced below q:
// stand-ins of the right size, nothing more.
inline void shape_consts(ShapeConsts* k) {
    u64 state = 0x6d31362d73686170ull;  // the bytes of "m16-shap"
    auto next = [&state]() {
        state += 0x9E3779B97F4A7C15ull;
        u64 z = state;
        z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ull;
        z = (z ^ (z >> 27)) * 0x94D049BB133111EBull;
        return (u32)((z ^ (z >> 31)) % Q);
    };
    for (int r = 0; r < 8; r++)
        for (int i = 0; i < 16; i++) k->full[r][i] = next();
    for (int r = 0; r < 20; r++) k->part[r] = next();
    for (int i = 0; i < 16; i++) k->diag[i] = next();
}

// Each four elements times the circulant matrix (2, 3, 1, 1), with ten additions, then each element plus
// the sum of the elements in its place in the other fours: the shape of Poseidon2's external layer
// (Grassi, Khovratovich and Schofnegger, ePrint 2023/323, section 5).
ZK_HD void shape_external(u32 s[16]) {
#pragma unroll
    for (int c = 0; c < 4; c++) {
        u32 x0 = s[4 * c], x1 = s[4 * c + 1], x2 = s[4 * c + 2], x3 = s[4 * c + 3];
        u32 t01 = kb_add(x0, x1), t23 = kb_add(x2, x3), t = kb_add(t01, t23);
        u32 t1 = kb_add(t, x1), t3 = kb_add(t, x3);
        s[4 * c] = kb_add(t1, t01);                // 2 x0 + 3 x1 + x2 + x3
        s[4 * c + 1] = kb_add(t1, kb_add(x2, x2));  // x0 + 2 x1 + 3 x2 + x3
        s[4 * c + 2] = kb_add(t3, t23);            // x0 + x1 + 2 x2 + 3 x3
        s[4 * c + 3] = kb_add(t3, kb_add(x0, x0));  // 3 x0 + x1 + x2 + 2 x3
    }
#pragma unroll
    for (int j = 0; j < 4; j++) {
        u32 t = kb_add(kb_add(s[j], s[4 + j]), kb_add(s[8 + j], s[12 + j]));
#pragma unroll
        for (int c = 0; c < 4; c++) s[4 * c + j] = kb_add(s[4 * c + j], t);
    }
}

// The internal layer: each element times its diagonal constant, plus the sum of all.
ZK_HD void shape_internal(u32 s[16], const u32* diag) {
    u32 sum = 0;
#pragma unroll
    for (int i = 0; i < 16; i++) sum = kb_add(sum, s[i]);
#pragma unroll
    for (int i = 0; i < 16; i++) s[i] = kb_add(kb_mul(s[i], diag[i]), sum);
}

ZK_HD void shape_permute(u32 s[16], const ShapeConsts& k) {
    shape_external(s);
    for (int r = 0; r < 4; r++) {
#pragma unroll
        for (int i = 0; i < 16; i++) s[i] = kb_cube(kb_add(s[i], k.full[r][i]));
        shape_external(s);
    }
    for (int r = 0; r < 20; r++) {
        s[0] = kb_cube(kb_add(s[0], k.part[r]));
        shape_internal(s, k.diag);
    }
    for (int r = 4; r < 8; r++) {
#pragma unroll
        for (int i = 0; i < 16; i++) s[i] = kb_cube(kb_add(s[i], k.full[r][i]));
        shape_external(s);
    }
}

// The permutation a tree is made with: the stand-in, or `Shape` with its constants.
struct StandIn {
    ZK_HD void operator()(u32 s[16]) const { standin_permute(s); }
};
struct Shape {
    const ShapeConsts* k;
    ZK_HD void operator()(u32 s[16]) const { shape_permute(s, *k); }
};

}  // namespace zk
