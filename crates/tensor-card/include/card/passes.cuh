// What the passes of the whole request's prover compute at one index or one pair of indices, for the card and the
// host: a lookup argument's leaves at one index of a domain (crates/tensor/model-prove/src/prover.rs, `tree_leaves`)
// and a pair of a round of a domain's zero-check (crates/tensor/model-prove/src/zero.rs, `round_sums`). The loops
// over the indices are ffi/host.cpp's on the host and cuda/card.cu's on a card; each calls these functions, so the
// two compute the same values. No security claim.
#pragma once

#include "card/relations.cuh"

namespace card {

// The most inputs a domain has (block::lnrow, 88).
constexpr u32 MAX_IN = 96;

// An input of a domain over its variables lo..hi, in the base field: its value at index x is
// base[(x >> lo) & (2^(hi - lo) - 1)] (prover.rs, `values_at`). An input the pass does not need is the constant
// zero: lo = hi = 0 and one entry, zero.
struct LIn {
    u32 lo, hi;
    const u64* base;
};

ZK_HD u64 lin_get(const LIn& in, u64 x) { return in.base[(x >> in.lo) & ((1ull << (in.hi - in.lo)) - 1)]; }

// A lookup argument's leaves at index `x` of a domain (`tree_leaves`): nothing outside its boxes; inside, each
// lookup the argument holds (off[l] not ~0) written at off[l] + x, its denominator less its table's tag.
ZK_HD void leaves_at(const Kind& kd, u32 n_in, const LIn* ins, const LIn* ind, u32 n_look, const u64* off,
                     const Gl2* tags, Gl2 gamma, const Gl2* dpow, u64 x, Gl2* tp, Gl2* tq) {
    if (ind != nullptr && lin_get(*ind, x) != 1) return;
    Gl2 v[MAX_IN], num[64], den[64];
    for (u32 i = 0; i < n_in; i++) v[i] = zk::e_base(lin_get(ins[i], x));
    u32 n = leaves(kd, v, gamma, dpow, num, den);
    for (u32 l = 0; l < n && l < n_look; l++) {
        if (off[l] == ~0ull) continue;
        tp[off[l] + x] = num[l];
        tq[off[l] + x] = den[l] - tags[l];
    }
}

// An input of a domain at round j of its zero-check (zero.rs, `mode`): a value, once every variable is bound;
// the same at both indices of a pair, entry (m >> shift) & mask, while its variables are above j; or varying,
// entries 2m & mask and the one after it. Its entries are in the base field until its first fold (`base`), then
// in the extension (`ext`, two words an entry).
enum ZMode : u32 { Z_VALUE = 0, Z_SAME = 1, Z_VARYING = 2 };

struct ZIn {
    u32 mode;
    u32 shift;
    u64 mask;
    u64 v0, v1;
    const u64* base;
    const u64* ext;
};

ZK_HD Gl2 zin_get(const ZIn& in, u64 k) {
    if (in.base != nullptr) return zk::e_base(in.base[k]);
    return Gl2{in.ext[2 * k], in.ext[2 * k + 1]};
}

// An input's value at pair m's first index, and its step to the second (zero.rs, `at`). Returns whether it varies.
ZK_HD bool zin_at(const ZIn& in, u64 m, Gl2* a, Gl2* d) {
    switch (in.mode) {
        case Z_VALUE:
            *a = Gl2{in.v0, in.v1};
            return false;
        case Z_SAME:
            *a = zin_get(in, (m >> in.shift) & in.mask);
            return false;
        default: {
            u64 k = (2 * m) & in.mask;
            Gl2 x = zin_get(in, k), y = zin_get(in, k + 1);
            *a = x;
            *d = y - x;
            return true;
        }
    }
}

// Pair m of a round of a domain's zero-check: adds eq(x) ins(x) F(inputs(x)) at x = 0 .. degree to out
// (zero.rs, `round_sums`). `ind` is the indicator of the domain's boxes, or null when every index is inside;
// eqz holds two words an entry.
ZK_HD void zero_pair(const Kind& kd, u32 n_in, const ZIn* ins, const ZIn* ind, const u64* eqz, u64 m, u32 degree,
                     const Gl2* coeff, Gl2 gamma, const Gl2* dpow, Gl2* out) {
    Gl2 w = one(), dw = zero();
    if (ind != nullptr) {
        if (!zin_at(*ind, m, &w, &dw)) dw = zero();
    }
    if (zk::e_eq(w, zero()) && zk::e_eq(dw, zero())) return;
    Gl2 vals[MAX_IN], step[MAX_IN];
    u32 vary[MAX_IN];
    u32 nv = 0;
    for (u32 i = 0; i < n_in; i++) {
        Gl2 d;
        if (zin_at(ins[i], m, &vals[i], &d)) {
            step[i] = d;
            vary[nv++] = i;
        }
    }
    Gl2 e0{eqz[4 * m], eqz[4 * m + 1]}, e1{eqz[4 * m + 2], eqz[4 * m + 3]};
    Gl2 de = e1 - e0;
    Gl2 e = e0;
    for (u32 x = 0; x <= degree; x++) {
        if (x > 0) {
            for (u32 k = 0; k < nv; k++) vals[vary[k]] = vals[vary[k]] + step[vary[k]];
            e = e + de;
            w = w + dw;
        }
        out[x] = out[x] + e * w * eval(kd, vals, coeff, gamma, dpow);
    }
}

}  // namespace card
