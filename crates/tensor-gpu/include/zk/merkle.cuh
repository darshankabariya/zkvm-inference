// The leaves and nodes of the commitment's trees (crates/tensor/verify/src/sponge.rs and
// crates/tensor/prove/src/merkle.rs): a node is the permutation of its two children's eight elements, its
// first eight elements kept; a leaf takes 8 limbs a call into a fresh state.
#pragma once

#include "field.cuh"
#include "perm.cuh"
#include "sha256.cuh"

namespace zk {

// sponge.rs, absorb_fresh: a zero state, then `n` limbs eight at a time, each block written over the
// first eight elements (zero past the end) and permuted. The first eight elements are the digest.
template <class P>
ZK_HD void absorb_fresh(const P& perm, const u32* limbs, int n, u32 out[8]) {
    u32 s[16];
#pragma unroll
    for (int i = 0; i < 16; i++) s[i] = 0;
    for (int k = 0; k < n; k += 8) {
        for (int i = 0; i < 8; i++) s[i] = (k + i < n) ? limbs[k + i] : 0;
        perm(s);
    }
#pragma unroll
    for (int i = 0; i < 8; i++) out[i] = s[i];
}

// sponge.rs, leaf_of_digest: the 32 bytes of SHA-256 as 16 limbs of 16 bits, little-endian.
template <class P>
ZK_HD void leaf_of_sha(const P& perm, const u32 st[8], u32 out[8]) {
    u32 limbs[16];
#pragma unroll
    for (int i = 0; i < 8; i++) {
        // bytes 4i .. 4i+3 of the digest are st[i] big-endian.
        u32 b0 = st[i] >> 24, b1 = (st[i] >> 16) & 0xff, b2 = (st[i] >> 8) & 0xff, b3 = st[i] & 0xff;
        limbs[2 * i] = b0 | (b1 << 8);
        limbs[2 * i + 1] = b2 | (b3 << 8);
    }
    absorb_fresh(perm, limbs, 16, out);
}

// sponge.rs, leaf_of_pair: two elements of the extension as 12 limbs.
template <class P>
ZK_HD void leaf_of_pair(const P& perm, Gl2 a, Gl2 b, u32 out[8]) {
    u32 limbs[12];
    gl_limbs(a.c0, &limbs[0]);
    gl_limbs(a.c1, &limbs[3]);
    gl_limbs(b.c0, &limbs[6]);
    gl_limbs(b.c1, &limbs[9]);
    absorb_fresh(perm, limbs, 12, out);
}

// sponge.rs, compress.
template <class P>
ZK_HD void compress(const P& perm, const u32* left, const u32* right, u32 out[8]) {
    u32 s[16];
#pragma unroll
    for (int i = 0; i < 8; i++) {
        s[i] = left[i];
        s[8 + i] = right[i];
    }
    perm(s);
#pragma unroll
    for (int i = 0; i < 8; i++) out[i] = s[i];
}

}  // namespace zk
