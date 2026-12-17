// The commitment's Merkle trees for the card and the host (milestone M36): the permutation a tree is made with, its
// constants given at run time, and the leaves and nodes of crates/tensor-gpu/include/zk/merkle.cuh over it, which
// are those of crates/tensor/verify/src/sponge.rs and crates/tensor/prove/src/merkle.rs.
//
// No constant of SP1's permutation is written here or anywhere in this repository. The round constants and the two
// numbers that give the internal layer (`diag`, `off`) come from SP1's own crate when the program runs
// (crates/tensor-host/src/lib.rs, `sp1_perm`), through `CardPerm` of include/card/api.h; the engine compares the
// permutation made of them with SP1's own on the host before it makes a tree with it (src/trees.rs, `checked`).
#pragma once

#include "card/api.h"
#include "zk/merkle.cuh"

namespace card {

using zk::u32;
using zk::u64;

// 2^64 mod q: kb_mul of a value and this is the value's Montgomery form.
constexpr u64 KB_R = (1ull << 32) % zk::Q;
constexpr u32 KB_R2 = (u32)(KB_R * KB_R % zk::Q);

ZK_HD u32 kb_to_mont(u32 a) { return zk::kb_mul(a, KB_R2); }
ZK_HD u32 kb_from_mont(u32 a) { return zk::kb_reduce((u64)a); }

// A permutation of Poseidon2's form at width 16 with 8 full and 20 partial rounds and the S-box x^3
// (research/evidence/sp1-findings.md, H21), its constants in Montgomery form, `off` in it twice (perm_internal).
struct PermConsts {
    u32 full[8][16];
    u32 part[20];
    u32 diag[16];
    u32 off;
};

inline PermConsts perm_consts(const CardPerm& p) {
    PermConsts k;
    for (int r = 0; r < 8; r++)
        for (int i = 0; i < 16; i++) k.full[r][i] = kb_to_mont(p.full[r][i]);
    for (int r = 0; r < 20; r++) k.part[r] = kb_to_mont(p.part[r]);
    for (int i = 0; i < 16; i++) k.diag[i] = kb_to_mont(p.diag[i]);
    k.off = kb_to_mont(kb_to_mont(p.off));
    return k;
}

// The internal layer: element i becomes diag[i] s[i] + off (the sum of all). The sum of 16 words is below 2^35, and
// kb_reduce takes 2^32 out of it, which `off` holds once more. The two products are below q^2 each, so their sum is
// below q 2^32, which kb_reduce takes.
ZK_HD void perm_internal(u32 s[16], const PermConsts& k) {
    u64 all = 0;
#pragma unroll
    for (int i = 0; i < 16; i++) all += s[i];
    u64 t = (u64)zk::kb_reduce(all) * k.off;
#pragma unroll
    for (int i = 0; i < 16; i++) s[i] = zk::kb_reduce((u64)s[i] * k.diag[i] + t);
}

// The permutation of a state of elements below q, not in Montgomery form, as the trees hold them.
ZK_HD void perm_permute(u32 s[16], const PermConsts& k) {
#pragma unroll
    for (int i = 0; i < 16; i++) s[i] = kb_to_mont(s[i]);
    zk::shape_external(s);
    for (int r = 0; r < 4; r++) {
#pragma unroll
        for (int i = 0; i < 16; i++) s[i] = zk::kb_cube(zk::kb_add(s[i], k.full[r][i]));
        zk::shape_external(s);
    }
    for (int r = 0; r < 20; r++) {
        s[0] = zk::kb_cube(zk::kb_add(s[0], k.part[r]));
        perm_internal(s, k);
    }
    for (int r = 4; r < 8; r++) {
#pragma unroll
        for (int i = 0; i < 16; i++) s[i] = zk::kb_cube(zk::kb_add(s[i], k.full[r][i]));
        zk::shape_external(s);
    }
#pragma unroll
    for (int i = 0; i < 16; i++) s[i] = kb_from_mont(s[i]);
}

// Leaf j of a folded codeword's tree (merkle.rs, pair_tree): the pair (v[j], v[j + half]), two words an entry.
template <class P>
ZK_HD void pair_leaf(const P& perm, const u64* v, u64 half, u64 j, u32 out[8]) {
    zk::leaf_of_pair(perm, zk::Gl2{v[2 * j], v[2 * j + 1]}, zk::Gl2{v[2 * (j + half)], v[2 * (j + half) + 1]}, out);
}

}  // namespace card
