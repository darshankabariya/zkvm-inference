// The witness of GPT-2's template made where the cells are used (milestone M36): one function an operation of the
// library (crates/tensor/model/src/ops), compiled for the host (ffi/host.cpp) and for the card (cuda/card.cu) from
// this one text. Each gives the cells and the outputs that crates/tensor/model-prove/src/ops writes, integer for
// integer; tests/witness.rs holds them to it, segment by segment.
//
// An operation is a few passes, each a functor run over an index: over the rows, where a thread makes what a row
// needs (a sum, a largest value), then over the elements. `Run` runs a pass: ffi/host.cpp on the host's threads, and
// cuda/card.cu as a kernel. A pass writes each place once, so the order of its indices does not matter.
//
// The cells go to columns as the CPU's writer puts them (witness.rs, `Wr`): a place in one of the column's boxes to
// its entry of the box's segment, a place in none only if the value is zero. The segments are words of 8 bytes, zero
// before. What the CPU asserts (a number within its cells, a rounding in range, a place inside a box) sets the word
// `bad` here, and the engine then leaves the request to the CPU, which says what does not hold.
#pragma once

#include "card/api.h"
#include "card/passes.cuh"

namespace card {
namespace wit {

typedef __int128 i128;
typedef int64_t i64;
typedef int32_t i32;

constexpr u64 TWO63 = 1ull << 63;

// tensor-full's columns (block.rs), by the names they have there.
namespace qrow { constexpr u32 S = 0, G = 1, LIM = 14, SG = 15, LB = 16, SN = 19, GN = 20; }
namespace lnrow {
constexpr u32 SL = 33, GL = 34, MEAN = 47, REM1 = 48, MC = 49, Q2 = 51, REM2 = 55, H = 56, P4 = 57, LO = 58, HI = 59, B1 = 60,
              B2 = 64, SC = 68, D1 = 70, D2 = 72, INV = 74, IC = 75, R3 = 77, R3B = 79;
}
namespace ln { constexpr u32 DSQ = 0, U1 = 1, U2 = 6; }
namespace qkv { constexpr u32 U = 0, CELL = 5, F = 6; }
namespace scores { constexpr u32 U = 0, O = 5, DC = 6, E = 10, MARK = 11, P0 = 12, P1 = 13, REM = 14; }
namespace srow { constexpr u32 INV = 0, IC = 1, P1 = 3, R4 = 6, R4B = 9; }
namespace resid { constexpr u32 U = 0, E0 = 5, D0 = 7, F = 9; }
namespace mlp { constexpr u32 U = 0, GC = 5, GF = 9, BR = 10, GV = 11; }
namespace emb { constexpr u32 U = 0, E0 = 5, D0 = 7, F = 9; }
namespace logits { constexpr u32 U = 0, E0 = 5, F = 7, D0 = 8; }

// crates/model/src/consts.rs, beside those of relations.cuh.
constexpr i64 RES_BOUND = (1 << 24) - 1;
constexpr i64 GELU_BOUND = 1 << 24;
constexpr u32 GELU_ID_SHIFT = 6;
constexpr u32 GAIN_SHIFT = 8;
constexpr u32 NORM_FRAC = 14;
constexpr u32 WEIGHT_BITS = 16;
constexpr u32 SHIFT_CAP = 30;
constexpr u32 SHIFT_MAX = 29;
constexpr u32 SHIFT_ROWS = 63;

ZK_HD u64 gl(i64 v) { return v >= 0 ? (u64)v : zk::G - (u64)(-v); }

ZK_HD u32 bitlen(u64 v) {
    u32 n = 0;
    for (u32 k = 32; k > 0; k >>= 1)
        if (v >> k) {
            v >>= k;
            n += k;
        }
    return n + (u32)v;
}

ZK_HD u64 size_of(i64 v) { return v < 0 ? (u64)0 - (u64)v : (u64)v; }

// prim.rs, isqrt: the floor of the square root, digit by digit.
ZK_HD u64 isqrt(u64 v) {
    u64 rem = v, root = 0, bit = 1ull << 62;
    while (bit > rem) bit >>= 2;
    while (bit != 0) {
        if (rem >= root + bit) {
            rem -= root + bit;
            root = (root >> 1) + bit;
        } else {
            root >>= 1;
        }
        bit >>= 2;
    }
    return root;
}

ZK_HD i64 floor_div(i64 a, i64 n) {
    i64 q = a / n;
    return a % n < 0 ? q - 1 : q;
}

ZK_HD i64 half_of(u32 s) { return s == 0 ? 0 : (i64)1 << (s - 1); }

ZK_HD i64 clamp(i64 r, i64 bound, i64& flag) {
    flag = r > bound ? 1 : r < -bound ? -1 : 0;
    return r > bound ? bound : r < -bound ? -bound : r;
}

ZK_HD void fail(u64* bad) {
#if defined(__CUDA_ARCH__)
    *(volatile u64*)bad = 1;
#else
    __atomic_store_n(bad, (u64)1, __ATOMIC_RELAXED);
#endif
}

// Writes the cells of one place of a domain: `c` a column of the writer's, all at the place `at`. The place's box and
// entry are found once for the columns that share their boxes.
struct Pen {
    const CardWriter& w;
    u64 at;
    u32 shape, box;
    u64 entry;

    ZK_HD Pen(const CardWriter& w_, u64 at_) : w(w_), at(at_), shape(~0u), box(~0u), entry(0) {}

    ZK_HD void put(u32 c, u64 v) {
        const CardWCol& col = w.cols[c];
        if (col.box != shape) {
            shape = col.box;
            box = ~0u;
            for (u32 b = 0; b < col.n_boxes; b++) {
                const CardWBox& bx = w.boxes[col.box + b];
                if ((at & bx.mask) == bx.val) {
                    box = b;
                    entry = 0;
                    for (u32 r = 0; r < bx.n_runs; r++)
                        entry |= ((at >> bx.runs[r].from) & ((1ull << bx.runs[r].len) - 1)) << bx.runs[r].to;
                    break;
                }
            }
        }
        if (box != ~0u)
            w.segs[col.seg + box][entry] = v;
        else if (v != 0)
            fail(w.bad);
    }
    ZK_HD void set(u32 c, i64 v) { put(c, gl(v)); }
    // A number in n cells, the last of `last` bits, the others of 16.
    ZK_HD void cells(u32 c, i128 v, u32 n, u32 last) {
        if (v < 0 || (v >> (16 * (n - 1) + last)) != 0) fail(w.bad);
        for (u32 k = 0; k < n; k++) put(c + k, (u64)(v >> (16 * k)) & 0xFFFF);
    }
    // small.rs, shift_row.
    ZK_HD void row(u32 c, u32 s) {
        if (s >= SHIFT_ROWS) {
            fail(w.bad);
            return;
        }
        u32 cell = s >> 4, rho = s & 15, slot = 0;
        put(c + 0, 1ull << (16 * cell));
        put(c + 1, 1ull << (16 * cell + rho));
        for (u32 k = 0; k < 4; k++) {
            if (k == cell) continue;
            put(c + 2 + slot, 1ull << (16 * k));
            put(c + 5 + slot, k > cell ? 1ull << (16 * (k - cell) - rho) : 0);
            slot++;
        }
        put(c + 8, s == 0 ? 0 : 1ull << (s - 1));
        put(c + 9, 1ull << (63 - s));
        put(c + 10, rho);
        put(c + 11, 16 - rho);
        put(c + 12, 1ull << s);
    }
    // witness.rs, round: the five cells of the rounding of `expr` by s, and the rounded number.
    ZK_HD i64 round(u32 c, i128 expr, u32 s) {
        if (s >= SHIFT_ROWS) {
            fail(w.bad);
            return 0;
        }
        i128 z = expr + half_of(s) + (i128)TWO63;
        if (z < 0 || (z >> 64) != 0) {
            fail(w.bad);
            return 0;
        }
        u64 x = (u64)z;
        u32 cell = s >> 4, rho = s & 15, slot = 2;
        u64 mine = (x >> (16 * cell)) & 0xFFFF;
        put(c + 0, mine & ((1ull << rho) - 1));
        put(c + 1, mine >> rho);
        for (u32 k = 0; k < 4; k++)
            if (k != cell) put(c + slot++, (x >> (16 * k)) & 0xFFFF);
        return (i64)((x >> s) - (TWO63 >> s));
    }
};

// The rounded number alone, as Pen::round returns it.
ZK_HD i64 rounded(i128 expr, u32 s, u64* bad) {
    i128 z = expr + half_of(s < SHIFT_ROWS ? s : 0) + (i128)TWO63;
    if (s >= SHIFT_ROWS || z < 0 || (z >> 64) != 0) {
        fail(bad);
        return 0;
    }
    return (i64)(((u64)z >> s) - (TWO63 >> s));
}

// ---------------------------------------------------------------------------------------------------------
// Shifts of rows of their own (attention.rs, step 6; embedding.rs): S and its row's values at `row`.

struct Shifts {
    CardWit a;
    ZK_HD void operator()(u64 i) const {
        Pen p(a.w, i);
        p.put(a.row + qrow::S, a.ks[i]);
        p.row(a.row + qrow::G, a.ks[i]);
    }
};
template <class Run>
void w_shifts(const Run& run, const CardWit& a) {
    run(a.tn, Shifts{a});
}

// ---------------------------------------------------------------------------------------------------------
// A product with an int8 matrix (linear.rs, linear and y_seg): yout[(t << rows_log) + o] = sum_i mat[o n + i]
// a[(t << n_log) + i] for o below `rows`, zero beyond. The sums fit 32 bits for activations of SPEC-0003's bits.

struct Linear {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        u64 o = at & ((1ull << a.rows_log) - 1), t = at >> a.rows_log;
        if (o >= a.rows) {
            a.yout[at] = 0;
            return;
        }
        const int8_t* w = a.mat + o * a.n;
        const i32* x = a.a + (t << a.n_log);
        i32 sum = 0;
        if ((a.n & 3) == 0) {
            const u32* w4 = reinterpret_cast<const u32*>(w);
            for (u32 i = 0; i < a.n; i += 4) {
                u32 v = w4[i >> 2];
                sum += (i32)(int8_t)v * x[i] + (i32)(int8_t)(v >> 8) * x[i + 1] + (i32)(int8_t)(v >> 16) * x[i + 2] +
                       (i32)(int8_t)(v >> 24) * x[i + 3];
            }
        } else {
            for (u32 i = 0; i < a.n; i++) sum += (i32)w[i] * x[i];
        }
        a.yout[at] = sum;
    }
};
template <class Run>
void w_linear(const Run& run, const CardWit& a) {
    run(a.tn << a.rows_log, Linear{a});
}

// ---------------------------------------------------------------------------------------------------------
// LayerNorm (layernorm.rs) of tn rows of n entries at x[t << n_log]: the rows' cells at `row`, the elements' at `el`,
// the normalised values to `wide`. tmp[3t ..]: a row's mean, its reciprocal and its shift.

struct NormRow {
    CardWit a;
    ZK_HD void operator()(u64 t) const {
        const i32* x = a.x + (t << a.n_log);
        const i64 n = a.n;
        i64 total = 0;
        for (u32 j = 0; j < a.n; j++) total += x[j];
        const i64 mean = floor_div(total + (n >> 1), n);
        i64 sq = 0;
        for (u32 j = 0; j < a.n; j++) sq += ((i64)x[j] - mean) * ((i64)x[j] - mean);
        const i64 q2 = sq / n, var = q2 + a.eps;
        u64* out = a.tmp + 3 * t;
        out[0] = (u64)mean;
        out[1] = 0;
        out[2] = 0;
        if (var <= 0 || bitlen((u64)var) > 62) {
            fail(a.w.bad);
            return;
        }
        const u32 h = (62 - bitlen((u64)var)) >> 1;
        const u64 vh = (u64)var << (2 * h), sr = isqrt(vh), inv = (1ull << 62) / sr;
        const u32 shift = 62 - NORM_FRAC - h;
        out[1] = inv;
        out[2] = shift;
        Pen p(a.w, t);
        const u32 c = a.row;
        p.set(c + lnrow::MEAN, mean);
        p.set(c + lnrow::REM1, total + (n >> 1) - n * mean);
        p.cells(c + lnrow::MC, (i128)mean + (1 << 24), 2, 9);
        p.cells(c + lnrow::Q2, q2, 4, 3);
        p.set(c + lnrow::REM2, sq - n * q2);
        p.put(c + lnrow::H, h);
        p.put(c + lnrow::P4, 1ull << (2 * h));
        p.put(c + lnrow::LO, 1ull << (60 - 2 * h));
        p.put(c + lnrow::HI, 1ull << (62 - 2 * h));
        p.cells(c + lnrow::B1, (i128)var - ((i128)1 << (60 - 2 * h)), 4, 14);
        p.cells(c + lnrow::B2, ((i128)1 << (62 - 2 * h)) - 1 - var, 4, 14);
        p.cells(c + lnrow::SC, (i128)sr - (1 << 30), 2, 14);
        const i128 dd = (i128)vh - (i128)sr * (i128)sr;
        p.cells(c + lnrow::D1, dd, 2, 16);
        p.cells(c + lnrow::D2, 2 * (i128)sr - dd, 2, 16);
        p.put(c + lnrow::INV, inv);
        p.cells(c + lnrow::IC, (i128)inv - 1, 2, 16);
        const i128 rr = ((i128)1 << 62) - (i128)inv * (i128)sr;
        p.cells(c + lnrow::R3, rr, 2, 15);
        p.cells(c + lnrow::R3B, (i128)sr - 1 - rr, 2, 15);
        p.put(c + lnrow::SL, shift);
        p.row(c + lnrow::GL, shift);
    }
};
struct NormEl {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & ((1ull << a.n_log) - 1), t = at >> a.n_log;
        if (j >= a.n) {
            a.wide[at] = 0;
            return;
        }
        const u64* r = a.tmp + 3 * t;
        const i64 dx = (i64)a.x[at] - (i64)r[0];
        Pen p(a.w, at);
        p.set(a.el + ln::DSQ, dx * dx);
        const i64 nrm = p.round(a.el + ln::U1, (i128)dx * (i128)r[1], (u32)r[2]);
        a.wide[at] = p.round(a.el + ln::U2, (i128)nrm * a.m[j], GAIN_SHIFT) + a.b[j];
    }
};
template <class Run>
void w_norm(const Run& run, const CardWit& a) {
    run.rows(a.tn, NormRow{a});
    run(a.tn << a.n_log, NormEl{a});
}

// ---------------------------------------------------------------------------------------------------------
// Quantise (linear.rs, quantise) of tn rows of n values at vals[t << n_log]: the rows' cells at `row`, the elements'
// at the columns q (UQ, CELL, F, MARK, MV); the activations to `out`, the rows' shifts to `sout`. tmp[t]: the place of
// the row's largest.

struct QuantRow {
    CardWit a;
    ZK_HD void operator()(u64 t) const {
        const i64* v = a.vals + (t << a.n_log);
        u64 mx = 0;
        u32 mark = 0;
        for (u32 j = 0; j < a.n; j++) {
            const u64 m = size_of(v[j]);
            if (m > mx) {
                mx = m;
                mark = j;
            }
        }
        const u32 len = bitlen(mx);
        u32 s = len > a.bits ? len - a.bits : 0;
        if (s > SHIFT_CAP) s = SHIFT_CAP;
        if (s > SHIFT_MAX) fail(a.w.bad);
        a.sout[t] = s;
        a.tmp[t] = mark;
        const i64 sign = v[mark] < 0 ? -1 : 1;
        Pen p(a.w, t);
        p.put(a.row + qrow::S, s);
        p.row(a.row + qrow::G, s);
        p.put(a.row + qrow::LIM, s > SHIFT_MAX ? 0 : SHIFT_MAX - s);
        p.set(a.row + qrow::SG, sign);
        p.cells(a.row + qrow::LB, (i128)sign * v[mark] - ((i128)1 << a.bits) * half_of(s), 3, 12);
        p.put(a.row + qrow::SN, a.k - s);
        p.row(a.row + qrow::GN, a.k - s);
    }
};
struct QuantEl {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & ((1ull << a.n_log) - 1), t = at >> a.n_log;
        if (j >= a.n) {
            a.out[at] = 0;
            return;
        }
        const i64 amax = ((i64)1 << a.bits) - 1, v = a.vals[at];
        const bool mark = a.tmp[t] == j;
        Pen p(a.w, at);
        const i64 r = p.round(a.q[0], v, a.sout[t]);
        if (r > amax + 1 || r < -amax - 1) fail(a.w.bad);
        i64 fl;
        const i64 x = clamp(r, amax, fl);
        p.set(a.q[1], x + amax);
        p.set(a.q[2], fl);
        p.put(a.q[3], mark);
        p.set(a.q[4], mark ? v : 0);
        a.out[at] = (i32)x;
    }
};
template <class Run>
void w_quantise(const Run& run, const CardWit& a) {
    run.rows(a.tn, QuantRow{a});
    run(a.tn << a.n_log, QuantEl{a});
}

// ---------------------------------------------------------------------------------------------------------
// The queries', keys' or values' requantisation (linear.rs, qkv): y by m with the shift k - s[t], plus b, clamped to
// `bound`.

struct Requant {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & ((1ull << a.n_log) - 1), t = at >> a.n_log;
        if (j >= a.n) {
            a.out[at] = 0;
            return;
        }
        Pen p(a.w, at);
        const i64 r = p.round(a.el + qkv::U, (i128)a.y[at] * a.m[j], a.k - a.s[t]) + a.b[j];
        i64 fl;
        const i64 o = clamp(r, a.bound, fl);
        p.set(a.el + qkv::CELL, o + a.bound);
        p.set(a.el + qkv::F, fl);
        a.out[at] = (i32)o;
    }
};
template <class Run>
void w_requant(const Run& run, const CardWit& a) {
    run(a.tn << a.n_log, Requant{a});
}

// ---------------------------------------------------------------------------------------------------------
// The scores (attention.rs, step 7): yout[j + T r + T^2 h] the product of head h's query at r (`x`) and key at j (`a`),
// entries of 2^dh_log; at a head past the last, 2^dh_log bound^2.

struct Scores {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & (a.tn - 1), r = (at >> a.t_log) & (a.tn - 1), h = at >> (2 * a.t_log);
        const u64 dh = 1ull << a.dh_log;
        if (h >= a.heads) {
            a.yout[at] = (i32)((i64)dh * a.bound * a.bound);
            return;
        }
        const i32* q = a.x + (r << a.n_log) + (h << a.dh_log);
        const i32* k = a.a + (j << a.n_log) + (h << a.dh_log);
        i32 sum = 0;
        for (u64 c = 0; c < dh; c++) sum += q[c] * k[c];
        a.yout[at] = sum;
    }
};
template <class Run>
void w_scores(const Run& run, const CardWit& a) {
    run(a.tn * a.tn << a.h_log, Scores{a});
}

// The attention's weights (attention.rs, step 8) of the scores y by the head's m and ks: the elements' cells at `el`,
// the rows' at `row`, the rows' largest at `zcol`; the weights to pout[j + T r + T^2 h], zero past r. tmp[4 rh ..]: a
// row's largest, its first place, the sum of its entries of EXP, the reciprocal.

struct WeightRow {
    CardWit a;
    ZK_HD void operator()(u64 rh) const {
        const u64 r = rh & (a.tn - 1), h = rh >> a.t_log;
        const i32* y = a.y + (rh << a.t_log);
        const i64 m = a.m[h];
        const u32 k = a.ks[h];
        i64 top = 0;
        u64 mark = 0;
        for (u64 j = 0; j <= r; j++) {
            const i64 z = rounded((i128)y[j] * m, k, a.w.bad);
            if (j == 0 || z > top) {
                top = z;
                mark = j;
            }
        }
        i64 total = 0;
        for (u64 j = 0; j <= r; j++) {
            const i64 dist = top - rounded((i128)y[j] * m, k, a.w.bad);
            if (dist < (i64)a.n_tab) total += a.tab[dist];
        }
        u64* out = a.tmp + 4 * rh;
        out[0] = (u64)top;
        out[1] = mark;
        out[2] = (u64)total;
        out[3] = 0;
        if (total <= 0) {
            fail(a.w.bad);
            return;
        }
        const i64 inv = ((i64)1 << 62) / total;
        out[3] = (u64)inv;
        Pen p(a.w, rh);
        p.set(a.zcol, top);
        p.set(a.row + srow::INV, inv);
        p.cells(a.row + srow::IC, (i128)inv - 1, 2, 16);
        p.cells(a.row + srow::P1, (i128)((inv - 1) >> 16) * total, 3, 15);
        const i128 rr = ((i128)1 << 62) - (i128)inv * total;
        p.cells(a.row + srow::R4, rr, 3, 16);
        p.cells(a.row + srow::R4B, (i128)total - 1 - rr, 3, 16);
    }
};
struct WeightEl {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & (a.tn - 1), rh = at >> a.t_log, r = rh & (a.tn - 1), h = rh >> a.t_log;
        if (j > r) {
            a.pout[at] = 0;
            return;
        }
        const u64* row = a.tmp + 4 * rh;
        Pen p(a.w, at);
        const i64 z = p.round(a.el + scores::U, (i128)a.y[at] * a.m[h], a.ks[h]);
        const i64 dist = (i64)row[0] - z, n_exp = a.n_tab;
        const bool over = dist >= n_exp;
        p.put(a.el + scores::O, over);
        p.cells(a.el + scores::DC, over ? dist - n_exp : dist, 4, 14);
        const i64 e = over || dist < 0 ? 0 : a.tab[dist];
        p.set(a.el + scores::E, e);
        p.put(a.el + scores::MARK, row[1] == j);
        const i128 full = (i128)e * (i64)row[3];
        const u64 w = (u64)(full >> (62 - WEIGHT_BITS));
        p.put(a.el + scores::P0, w & 0xFFFF);
        p.put(a.el + scores::P1, w >> 16);
        p.cells(a.el + scores::REM, full - ((i128)w << (62 - WEIGHT_BITS)), 3, 14);
        a.pout[at] = (u32)w;
    }
};
template <class Run>
void w_weights(const Run& run, const CardWit& a) {
    run.rows(a.heads * a.tn, WeightRow{a});
    run(a.heads * a.tn * a.tn, WeightEl{a});
}

// The weights times the values (attention.rs, step 9): wide and yout at (r << n_log) + c the sum over j of
// pw[j + T r + T^2 h] x[(j << n_log) + c], h the head of entry c.

struct Mix {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 c = at & ((1ull << a.n_log) - 1), r = at >> a.n_log, h = c >> a.dh_log;
        i64 sum = 0;
        if (h < a.heads) {
            const u32* p = a.pw + (((h << a.t_log) + r) << a.t_log);
            for (u64 j = 0; j <= r; j++) sum += (i64)p[j] * a.x[(j << a.n_log) + c];
        }
        if (sum != (i32)sum) fail(a.w.bad);
        a.wide[at] = sum;
        a.yout[at] = (i32)sum;
    }
};
template <class Run>
void w_mix(const Run& run, const CardWit& a) {
    run(a.tn << a.n_log, Mix{a});
}

// ---------------------------------------------------------------------------------------------------------
// The addition to the residual (residual.rs, residual): x plus y requantised by m with the shift k - s[t] and biased,
// clamped.

struct Residual {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & ((1ull << a.n_log) - 1), t = at >> a.n_log;
        if (j >= a.n) {
            a.out[at] = 0;
            return;
        }
        Pen p(a.w, at);
        const i64 delta = p.round(a.el + resid::U, (i128)a.y[at] * a.m[j], a.k - a.s[t]) + a.b[j];
        i64 fl;
        const i64 o = clamp(a.x[at] + delta, RES_BOUND, fl);
        p.cells(a.el + resid::E0, o + RES_BOUND, 2, 9);
        p.cells(a.el + resid::D0, RES_BOUND - o, 2, 9);
        p.set(a.el + resid::F, fl);
        a.out[at] = (i32)o;
    }
};
template <class Run>
void w_residual(const Run& run, const CardWit& a) {
    run(a.tn << a.n_log, Residual{a});
}

// ---------------------------------------------------------------------------------------------------------
// GELU (activation.rs, activation, before its Quantise): y requantised by m with the shift k - s[t], biased, clamped,
// and looked up in the table `tab` of n_tab entries; the values to `wide`.

struct Gelu {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 i = at & ((1ull << a.n_log) - 1), t = at >> a.n_log;
        if (i >= a.n) {
            a.wide[at] = 0;
            return;
        }
        const i64 half = a.n_tab >> 1;
        Pen p(a.w, at);
        const i64 r = p.round(a.el + mlp::U, (i128)a.y[at] * a.m[i], a.k - a.s[t]) + a.b[i];
        i64 fl;
        const i64 g = clamp(r, GELU_BOUND, fl);
        p.cells(a.el + mlp::GC, g + GELU_BOUND, 2, 10);
        p.cells(a.el + mlp::GC + 2, GELU_BOUND - g, 2, 10);
        p.set(a.el + mlp::GF, fl);
        const i64 br = g < -half ? -1 : g >= half ? 1 : 0;
        p.set(a.el + mlp::BR, br);
        const i64 gv = br == 0 ? a.tab[g + half] : 0;
        p.set(a.el + mlp::GV, gv);
        a.wide[at] = br < 0 ? 0 : br > 0 ? g * ((i64)1 << GELU_ID_SHIFT) : gv;
    }
};
template <class Run>
void w_gelu(const Run& run, const CardWit& a) {
    run(a.tn << a.n_log, Gelu{a});
}

// ---------------------------------------------------------------------------------------------------------
// The embedding (embedding.rs, embedding): mat the rows of HEAD_W, c EMB_M, m EMB_C, b WPE, k EMB_K; yout and yout2 the
// two products' outputs, out the residual stream.

struct Embed {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & ((1ull << a.n_log) - 1), t = at >> a.n_log, tok = a.ks[t];
        a.yout2[at] = a.c[tok];
        if (j >= a.n) {
            a.yout[at] = 0;
            a.out[at] = 0;
            return;
        }
        const i64 hv = a.mat[tok * a.n + j];
        a.yout[at] = (i32)hv;
        Pen p(a.w, at);
        const i64 e = p.round(a.el + emb::U, (i128)(hv * a.c[tok]) * a.m[j], a.k);
        i64 fl;
        const i64 o = clamp(e + a.b[t * a.n + j], RES_BOUND, fl);
        p.cells(a.el + emb::E0, o + RES_BOUND, 2, 9);
        p.cells(a.el + emb::D0, RES_BOUND - o, 2, 9);
        p.set(a.el + emb::F, fl);
        a.out[at] = (i32)o;
    }
};
template <class Run>
void w_embed(const Run& run, const CardWit& a) {
    run(a.tn << a.n_log, Embed{a});
}

// ---------------------------------------------------------------------------------------------------------
// The head (head.rs, head_part). The shift of positions: yout the residual x plus its bound, words[t] a row's sum.

struct ShiftedRow {
    CardWit a;
    ZK_HD void operator()(u64 t) const {
        u64 sum = 0;
        for (u64 j = 0; j < (1ull << a.n_log); j++) {
            const u64 at = (t << a.n_log) + j;
            const i64 e = j < a.n ? a.x[at] + RES_BOUND : 0;
            if (e < 0) fail(a.w.bad);
            a.yout[at] = (i32)e;
            sum += (u64)e;
        }
        a.words[t] = sum;
    }
};
template <class Run>
void w_shifted(const Run& run, const CardWit& a) {
    run.rows(a.tn, ShiftedRow{a});
}

// The logits (head.rs, logits_rows) of the head's product y, rows of n at t << n_log: requantised by m with the shift k -
// s[t], clamped to 32 bits (`out`); sout[t] the row's arg-max, the smallest place of its largest; the distances from
// it; words the row's top plus 2^31 at each of the 2^n_log places of the row.

struct LogitEl {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 v = at & ((1ull << a.n_log) - 1), t = at >> a.n_log;
        if (v >= a.n) {
            a.out[at] = 0;
            return;
        }
        Pen p(a.w, at);
        const i64 r = p.round(a.el + logits::U, (i128)a.y[at] * a.m[v], a.k - a.s[t]);
        const i64 hi = INT32_MAX, lo = INT32_MIN, lg = r > hi ? hi : r < lo ? lo : r;
        p.cells(a.el + logits::E0, (i128)lg + ((i64)1 << 31), 2, 16);
        p.set(a.el + logits::F, r > hi ? 1 : r < lo ? -1 : 0);
        a.out[at] = (i32)lg;
    }
};
struct LogitTop {
    CardWit a;
    ZK_HD void operator()(u64 t) const {
        const i32* l = a.out + (t << a.n_log);
        u32 best = 0;
        i32 top = l[0];
        for (u32 v = 1; v < a.n; v++)
            if (l[v] > top) {
                top = l[v];
                best = v;
            }
        a.sout[t] = best;
    }
};
struct LogitFrom {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 v = at & ((1ull << a.n_log) - 1), t = at >> a.n_log;
        const u64 best = a.sout[t];
        const i64 top = (i64)a.out[(t << a.n_log) + best] + ((i64)1 << 31);
        a.words[at] = (u64)top;
        if (v >= a.n) return;
        const i64 e = (i64)a.out[at] + ((i64)1 << 31);
        Pen p(a.w, at);
        p.cells(a.el + logits::D0, (i128)(top - e) - (v < best ? 1 : 0), 2, 16);
    }
};
template <class Run>
void w_logits(const Run& run, const CardWit& a) {
    run(a.tn << a.n_log, LogitEl{a});
    run.rows(a.tn, LogitTop{a});
    run(a.tn << a.n_log, LogitFrom{a});
}

}  // namespace wit
}  // namespace card
