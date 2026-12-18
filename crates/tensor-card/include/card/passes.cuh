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

// A domain's uses of the tables' rows at index `x` (prover.rs, `collect`): nothing outside its boxes. Returns
// whether something does not hold.
ZK_HD bool collect_at(const Kind& kd, u32 n_in, const LIn* ins, const LIn* ind, const CountTabs& T, u64 x) {
    if (ind != nullptr && lin_get(*ind, x) != 1) return false;
    Gl2 v[MAX_IN];
    for (u32 i = 0; i < n_in; i++) v[i] = zk::e_base(lin_get(ins[i], x));
    return collect(kd, v, T);
}

// The element x mod g of a signed integer x.
ZK_HD u64 of_int(int64_t x) { return x >= 0 ? (u64)x : zk::G - (u64)(-x); }

// Milestone M38 (api.h, planes): the eight signed base-256 digits of e, an element of the field below g. Eight digits
// in [-128, 127] give every integer from -128 (256^8 - 1) / 255 to 127 (256^8 - 1) / 255 = 0x7F7F7F7F7F7F7F7F. Up to
// that bound the digits are e's; above it they are e - g's, whose size, at most g - 0x7F7F7F7F7F7F7F80 =
// 0x8080807F80808081, has digits in [-127, 128], turned. Either way the digits times 256^p sum to e modulo g.
ZK_HD void planes_of(u64 e, int8_t* d) {
    const bool neg = e > 0x7F7F7F7F7F7F7F7Full;
    u64 v = neg ? zk::G - e : e;
    const u64 lo = neg ? 127 : 128;
    for (int p = 0; p < 8; p++) {
        const int64_t dd = (int64_t)((v + lo) & 255) - (int64_t)lo;
        v = (v - (u64)dd) >> 8;
        d[p] = (int8_t)(neg ? -dd : dd);
    }
}

// Milestone M38 (api.h, eq_split): eq over `vars` variables at the points z[0..vars), entry m: the product of z[b] or
// 1 - z[b] as bit b of m is 1 or 0.
ZK_HD u64 eq_entry(const u64* z, u32 vars, u64 m) {
    u64 acc = 1;
    for (u32 b = 0; b < vars; b++) acc = zk::gmul(acc, ((m >> b) & 1) ? z[b] : zk::gsub(1, z[b]));
    return acc;
}

// Entry i of a vector of values of one class, by the class's code `es` (include/card/api.h; milestone M38,
// crates/tensor/model-prove/src/widths.rs): 8, the element; 4, a signed integer x of 32 bits standing for x mod g;
// 3, a signed integer of 16 bits; 2, an unsigned one of 16 bits; 1, a signed one of 8 bits. Before M38 every
// vector was of code 8 or 4.
ZK_HD u64 cell(const void* v, u32 es, u64 i) {
    switch (es) {
        case 8: return (static_cast<const u64*>(v))[i];
        case 4: return of_int((static_cast<const int32_t*>(v))[i]);
        case 3: return of_int((static_cast<const int16_t*>(v))[i]);
        case 2: return (static_cast<const uint16_t*>(v))[i];
        case 1: return of_int((static_cast<const int8_t*>(v))[i]);
        default: return 0;
    }
}

// Whether element x is an integer of the class of code `es` (widths.rs, `Class::fits`): -v stands as g - v.
ZK_HD bool class_fits(u64 x, u32 es) {
    switch (es) {
        case 8: return true;
        case 4: return x < (1ull << 31) || x >= zk::G - (1ull << 31);
        case 3: return x < (1ull << 15) || x >= zk::G - (1ull << 15);
        case 2: return x < (1ull << 16);
        case 1: return x < (1ull << 7) || x >= zk::G - (1ull << 7);
        default: return false;
    }
}

// Writes element x, an integer of the class of code `es` (class_fits), as entry i of a vector of that class.
ZK_HD void class_put(void* v, u32 es, u64 i, u64 x) {
    int64_t s = x < (1ull << 63) ? (int64_t)x : -(int64_t)(zk::G - x);
    switch (es) {
        case 8: (static_cast<u64*>(v))[i] = x; return;
        case 4: (static_cast<int32_t*>(v))[i] = (int32_t)s; return;
        case 3: (static_cast<int16_t*>(v))[i] = (int16_t)s; return;
        case 2: (static_cast<uint16_t*>(v))[i] = (uint16_t)x; return;
        case 1: (static_cast<int8_t*>(v))[i] = (int8_t)s; return;
        default: return;
    }
}

// Entry i of `src` packed at the class of code `es` into `dst`: a value outside the class is written as zero, and
// the caller counts it (the table's `pack`). Returns whether the value was of the class.
ZK_HD bool pack_at(void* dst, const u64* src, u32 es, u64 i) {
    u64 x = src[i];
    bool ok = class_fits(x, es);
    class_put(dst, es, i, ok ? x : 0);
    return ok;
}

// The committed cells in the build's memory, and a column of them read through a map
// (crates/tensor/model-prove/src/store.rs: `Locator::find`, `map_places`, `input`). The layouts are api.h's.
struct Chunk {
    const void* p;
    u32 es, pad;
};
struct Seg {
    u64 off;
    u32 first, pad;
};
struct Run {
    u32 from, len, to;
};
constexpr u32 MAX_BOX_RUNS = 8;
constexpr u32 MAX_MAP_RUNS = 32;
struct GBox {
    u64 mask, val;
    u32 seg, n_runs;
    Run runs[MAX_BOX_RUNS];
};
struct GatherParams {
    u64 fixed;
    u32 n_runs, n_half, n_boxes, h;
    Run runs[MAX_MAP_RUNS];
    u32 half[MAX_MAP_RUNS];
    const Chunk* chunks;
    const Seg* segs;
};

ZK_HD u64 runs_of(const Run* runs, u32 n, u64 x) {
    u64 out = 0;
    for (u32 r = 0; r < n; r++) out |= ((x >> runs[r].from) & ((1ull << runs[r].len) - 1)) << runs[r].to;
    return out;
}

// The column at place i: zero outside its boxes (store.rs, `Reader::get`).
ZK_HD u64 place_get(const GatherParams& P, const GBox* boxes, u64 i) {
    for (u32 b = 0; b < P.n_boxes; b++) {
        const GBox& bx = boxes[b];
        if ((i & bx.mask) == bx.val) {
            u64 g = P.segs[bx.seg].off + runs_of(bx.runs, bx.n_runs, i);
            const Chunk& c = P.chunks[P.segs[bx.seg].first + (g >> P.h)];
            return cell(c.p, c.es, g & ((1ull << P.h) - 1));
        }
    }
    return 0;
}

// The input's value at index y of its variables (store.rs, `input`): the sum over the variables summed over.
ZK_HD u64 gather_at(const GatherParams& P, const GBox* boxes, u64 y) {
    u64 base = P.fixed | runs_of(P.runs, P.n_runs, y);
    u64 acc = 0;
    for (u64 k = 0; k < (1ull << P.n_half); k++) {
        u64 i = base;
        for (u32 q = 0; q < P.n_half; q++) i |= ((k >> q) & 1) << P.half[q];
        acc = zk::gadd(acc, place_get(P, boxes, i));
    }
    return acc;
}

// A product's operand bound to the output's point (api.h, CardBind; milestone M38; product.rs, `bind`).
struct BindParams {
    GatherParams g;
    u32 n_oruns, n_o;
    Run oruns[MAX_MAP_RUNS];
    const u64* eq;
    u64 coeff;
};

// The sum, over the settings o from o0 below 2^n_o in steps of `step`, of eq[o] times the column at the place of
// (x, o): a part of entry x of the operand bound.
ZK_HD Gl2 bind_sum(const BindParams& P, const GBox* boxes, u64 x, u64 o0, u64 step) {
    u64 base = P.g.fixed | runs_of(P.g.runs, P.g.n_runs, x);
    Gl2 acc = zk::e_zero();
    for (u64 o = o0; o < (1ull << P.n_o); o += step) {
        u64 v = place_get(P.g, boxes, base | runs_of(P.oruns, P.n_oruns, o));
        if (v != 0) acc = zk::e_add(acc, zk::e_mul_base(Gl2{P.eq[2 * o], P.eq[2 * o + 1]}, v));
    }
    return acc;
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
