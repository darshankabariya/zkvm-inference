// The witness of Llama 3's form of the rotated decoders' template made where the cells are used (milestone M39): one
// function an operation, compiled for the host (ffi/host.cpp) and for the card (cuda/card.cu) from this one text, as
// include/card/witness.cuh is for GPT-2's (whose writer `Pen`, passes and several operations these reuse). Each gives
// the cells and the outputs that crates/tensor/model-prove/src/ops writes for Llama 3's form (rmsnorm.rs, linear.rs's
// r_outputs1, r_qk and r_values, rotation.rs, attention.rs's r_attention, gated.rs, residual.rs's r_add, embedding.rs's
// r_embedding, head.rs's r_head_part), integer for integer; tests/witness.rs holds them to it, segment by segment.
//
// The products are int8 products (`run.gemm`, sums of 32 bits): each operand that is not int8 is cut into pieces of
// 7 bits, the last signed (`a = 128 hi + lo`, lo from 0 to 127), each pair of pieces is one product, and the pieces'
// products are added with their shifts in 64 bits. A piece is within [-128, 127], so a sum over k entries is within
// k 2^14: below 2^31 for k up to 2^17. model/m39_int8.py derives that every sum of these products at Llama 3.2 1B's
// and Llama 3.1 8B's sizes is within its 32 bits. The host's `gemm` is a loop and the card's cuBLAS's int8 product;
// the pieces and their sums are the same integers either way.
#pragma once

#include "card/witness.cuh"

namespace card {
namespace wit {

// tensor-model's columns (kinds.rs) of the rotated template, by the names they have there.
namespace rms {
constexpr u32 SL = 0, GL = 1, Q2 = 14, REM2 = 18, H = 19, P4 = 20, LO = 21, HI = 22, B1 = 23, B2 = 27, SC = 31, D1 = 33,
              D2 = 35, INV = 37, IC = 38, R3 = 40, R3B = 42;
}
namespace nrow { constexpr u32 RMS = 33; }
namespace nel { constexpr u32 DSQ = 0, U1 = 1, U2 = 6; }
namespace rot { constexpr u32 U = 0, QV = 5, F = 6; }
namespace gated { constexpr u32 U = 0, GC = 5, GF = 9, BR = 10, GV = 11, UU = 12, UC = 17, UF = 21, UH = 22; }

// kinds.rs's `g` and tensor-full's block.rs, beside witness.cuh's.
constexpr u32 L_NRM_FRAC = 24;
constexpr u32 L_GAIN_SHIFT = 20;
constexpr u32 L_HID_SHIFT = 12;
constexpr i64 L_UP_MAX = (1 << 24) - 1;
constexpr i64 L_GELU_IN_MAX = 1 << 24;
constexpr i64 V_MAX = (1 << 14) - 1;
// A piece of an operand: 7 bits.
constexpr u32 PIECE_BITS = 7;

// rmsnorm.rs, `wide`: the second cell's width of a value + b in a clamp to [-b, b].
ZK_HD u32 wide_hi(i64 b) { return bitlen((u64)(2 * b)) - 16; }

// rmsnorm.rs, clamp_cells: o + b and b - o, two cells each from c, the flag at f.
ZK_HD i64 clamp_cells(Pen& p, u32 c, u32 f, i64 r, i64 b) {
    i64 fl;
    const i64 o = clamp(r, b, fl);
    const u32 hi = wide_hi(b);
    p.cells(c, (i128)(o + b), 2, hi);
    p.cells(c + 2, (i128)(b - o), 2, hi);
    p.set(f, fl);
    return o;
}

// ---------------------------------------------------------------------------------------------------------
// The int8 products. An operand of `rows` rows of `k` entries, entry (r, j) of batch b at src[b bs + r rs + j cs], is cut
// into `pieces` planes of int8, plane p at out[((p batch + b) rows_pad + r) k_pad + j], zero in the padding.

struct Cut {
    const i32* src;
    u64 rows, k, rs, cs, bs, batch, rows_pad, k_pad;
    u32 pieces;
    int8_t* out;
    u64* bad;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at % k_pad, r = (at / k_pad) % rows_pad, b = at / (k_pad * rows_pad);
        const i64 v = r < rows && j < k ? (i64)src[b * bs + r * rs + j * cs] : 0;
        const u32 top = PIECE_BITS * (pieces - 1);
        const i64 hi = v >> top;
        if (hi < -128 || hi > 127) fail(bad);
        for (u32 p = 0; p < pieces; p++) {
            const i64 piece = p + 1 < pieces ? (v >> (PIECE_BITS * p)) & 127 : hi;
            out[((p * batch + b) * rows_pad + r) * k_pad + j] = (int8_t)piece;
        }
    }
};
template <class Run>
void cut(const Run& run, const Cut& c) {
    run(c.batch * c.rows_pad * c.k_pad, c);
}

// The pieces' products: for each pair (p, q) of pieces and each batch b, the plane
// cs[((p pb + q) batch + b) m n .. ] (m x n, column major) = A_p[b] B_q[b / group]^T, A of m rows of k and B of n
// rows of k, both padded; pb the pieces of B, 1 where B is int8 as it is (`b_int8`).
template <class Run>
void products(const Run& run, const int8_t* a, u32 pa, const int8_t* b, u32 pb, i32* cs, u64 m, u64 n, u64 k, u64 batch, u64 group) {
    const u64 sa = m * k, sb = n * k, sc = m * n, b_batch = batch / group;
    for (u32 p = 0; p < pa; p++)
        for (u32 q = 0; q < pb; q++)
            run.gemm(a + p * batch * sa, b + q * b_batch * sb, cs + (p * pb + q) * batch * sc, m, n, k, batch, group, sa, sb, sc);
}

// The product at entry `idx` of batch b's plane, the pieces' products added with their shifts.
ZK_HD i64 combined(const i32* cs, u32 pa, u32 pb, u64 batch, u64 b, u64 plane, u64 idx) {
    i64 sum = 0;
    for (u32 p = 0; p < pa; p++)
        for (u32 q = 0; q < pb; q++) sum += (i64)cs[((p * pb + q) * batch + b) * plane + idx] * ((i64)1 << (PIECE_BITS * (p + q)));
    return sum;
}

// ---------------------------------------------------------------------------------------------------------
// RMSNorm (rmsnorm.rs, rms_row and rms_el) of tn rows of n entries at x[t << n_log]: the rows' cells at `row` +
// nrow::RMS, the quotient's last cell of `last` bits; the elements' at `el`; the normalised values to `wide`, zero in
// the padding. tmp[2t ..]: a row's reciprocal and shift. `m` the gains, `eps` the norm's.

struct RmsRow {
    CardWit a;
    ZK_HD void operator()(u64 t) const {
        const i32* x = a.x + (t << a.n_log);
        const i64 n = a.n;
        i64 ss = 0;
        for (u32 j = 0; j < a.n; j++) ss += (i64)x[j] * x[j];
        const i64 q2 = ss / n, ms = q2 + a.eps;
        u64* out = a.tmp + 2 * t;
        out[0] = 0;
        out[1] = 0;
        if (ms <= 0 || bitlen((u64)ms) > 62) {
            fail(a.w.bad);
            return;
        }
        const u32 h = (62 - bitlen((u64)ms)) >> 1;
        const u64 vh = (u64)ms << (2 * h), sr = isqrt(vh), inv = (1ull << 62) / sr;
        const u32 shift = 62 - L_NRM_FRAC - h;
        out[0] = inv;
        out[1] = shift;
        Pen p(a.w, t);
        const u32 c = a.row + nrow::RMS;
        p.cells(c + rms::Q2, q2, 4, a.last);
        p.set(c + rms::REM2, ss - n * q2);
        p.put(c + rms::H, h);
        p.put(c + rms::P4, 1ull << (2 * h));
        p.put(c + rms::LO, 1ull << (60 - 2 * h));
        p.put(c + rms::HI, 1ull << (62 - 2 * h));
        p.cells(c + rms::B1, (i128)ms - ((i128)1 << (60 - 2 * h)), 4, 14);
        p.cells(c + rms::B2, ((i128)1 << (62 - 2 * h)) - 1 - ms, 4, 14);
        p.cells(c + rms::SC, (i128)sr - (1 << 30), 2, 14);
        const i128 dd = (i128)vh - (i128)sr * (i128)sr;
        p.cells(c + rms::D1, dd, 2, 16);
        p.cells(c + rms::D2, 2 * (i128)sr - dd, 2, 16);
        p.put(c + rms::INV, inv);
        p.cells(c + rms::IC, (i128)inv - 1, 2, 16);
        const i128 rr = ((i128)1 << 62) - (i128)inv * (i128)sr;
        p.cells(c + rms::R3, rr, 2, 15);
        p.cells(c + rms::R3B, (i128)sr - 1 - rr, 2, 15);
        p.put(c + rms::SL, shift);
        p.row(c + rms::GL, shift);
    }
};
struct RmsEl {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & ((1ull << a.n_log) - 1), t = at >> a.n_log;
        if (j >= a.n) {
            a.wide[at] = 0;
            return;
        }
        const u64* r = a.tmp + 2 * t;
        const i64 x = a.x[at];
        Pen p(a.w, at);
        p.set(a.el + nel::DSQ, x * x);
        const i64 m = p.round(a.el + nel::U1, (i128)x * (i128)r[0], (u32)r[1]);
        a.wide[at] = p.round(a.el + nel::U2, (i128)m * a.m[j], L_GAIN_SHIFT);
    }
};
template <class Run>
void wl_rms(const Run& run, const CardWit& a) {
    run.rows(a.tn, RmsRow{a});
    run(a.tn << a.n_log, RmsEl{a});
}

// ---------------------------------------------------------------------------------------------------------
// A product with an int8 matrix (linear.rs, linear and y_seg): the activations `a` (tn rows of n at t << n_log) cut in
// two pieces to pa, times `mat` (n_pad rows of k_pad, the matrix's `rows` outputs of `n` inputs, zero in the padding),
// the pieces' products to cs; then y[t][o] = their sum, to yout[o + (t << rows_log)] for o below `split` and to
// yout2[o - split + (t << rows_log)] from it (all of them to yout where split is rows), zero in the padding. A sum
// outside 32 bits sets `bad`: the activations' bits (SPEC-0005's act_bits) keep every one within.

struct LinOut {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 w = 1ull << a.rows_log, o = at & (w - 1), t = at >> a.rows_log;
        const u64 first = a.split, second = a.rows - a.split;
        if (o < first) {
            const i64 y = combined(a.cs, 2, 1, 1, 0, a.m_pad * a.n_pad, t + o * a.m_pad);
            if (y != (i32)y) fail(a.w.bad);
            a.yout[at] = (i32)y;
        } else {
            a.yout[at] = 0;
        }
        if (a.yout2 != nullptr) {
            if (o < second) {
                const i64 y = combined(a.cs, 2, 1, 1, 0, a.m_pad * a.n_pad, t + (first + o) * a.m_pad);
                if (y != (i32)y) fail(a.w.bad);
                a.yout2[at] = (i32)y;
            } else {
                a.yout2[at] = 0;
            }
        }
    }
};
template <class Run>
void wl_linear(const Run& run, const CardWit& a) {
    cut(run, Cut{a.a, a.tn, a.n, 1ull << a.n_log, 1, 0, 1, a.m_pad, a.k_pad, 2, a.pa, a.w.bad});
    products(run, a.pa, 2, a.mat, 1, a.cs, a.m_pad, a.n_pad, a.k_pad, 1, 1);
    run(a.tn << a.rows_log, LinOut{a});
}

// ---------------------------------------------------------------------------------------------------------
// The queries, keys or values (linear.rs, r_outputs1 with r_qk or r_values): product 1's output y (rows at t <<
// rows_log) at the rows (first + h) dh + c of the `heads` heads of this kind, over the domain's places, `layout` 0 the
// queries' and keys' (i, b, t, h), 1 the values' (i, b, h, t) (h_log the bits of h); each requantised by m (ATTN_M)
// with the shift k - s[t] and clamped to `bound`, its cells at `el`; the values to out[(h tn + t) dh + c]; the product's
// output to yout and, where `words` is given, ATTN_M's entry to words at each place; zero in the padding.

struct Qkv {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u32 ci = a.hf_log + 1;
        const u64 i = at & ((1ull << a.hf_log) - 1), b = (at >> a.hf_log) & 1;
        u64 t, h;
        if (a.layout == 0) {
            t = (at >> ci) & (a.tn - 1);
            h = at >> (ci + a.t_log);
        } else {
            h = (at >> ci) & ((1ull << a.h_log) - 1);
            t = at >> (ci + a.h_log);
        }
        if (i >= a.half || h >= a.heads) {
            a.yout[at] = 0;
            if (a.words != nullptr) a.words[at] = 0;
            return;
        }
        const u64 c = b * a.half + i, row = (a.first + h) * a.dh + c;
        const i64 y = a.y[row + (t << a.rows_log)];
        a.yout[at] = (i32)y;
        if (a.words != nullptr) a.words[at] = gl(a.m[row]);
        Pen p(a.w, at);
        const i64 r = p.round(a.el + qkv::U, (i128)y * a.m[row], a.k - a.s[t]);
        i64 fl;
        const i64 o = clamp(r, a.bound, fl);
        p.set(a.el + qkv::CELL, o + a.bound);
        p.set(a.el + qkv::F, fl);
        a.out[(h * a.tn + t) * a.dh + c] = (i32)o;
    }
};
template <class Run>
void wl_qkv(const Run& run, const CardWit& a) {
    run(a.tn << (a.hf_log + 1 + a.h_log), Qkv{a});
}

// ---------------------------------------------------------------------------------------------------------
// The rotation (rotation.rs, rotate, after the heads' shifts, which `w_shifts` writes): each pair (i, half + i) of
// head h's values x[(h tn + t) dh ..] turned by cos and sin at t half + i, rounded by ks[h], clamped to `bound`; the
// cells at `el`, places i + 2^hf t + 2^(hf + t_log) h + 2^(hf + t_log + h_log) k; the values to out in x's order.

struct Rotate {
    CardWit a;
    ZK_HD void operator()(u64 u) const {
        const u64 i = u % a.half, t = (u / a.half) % a.tn, h = u / (a.half * a.tn);
        const u64 base = (h * a.tn + t) * a.dh;
        const i128 x0 = a.x[base + i], x1 = a.x[base + a.half + i];
        const i128 c = a.cos[t * a.half + i], s = a.sin[t * a.half + i];
        const i128 expr[2] = {x0 * c - x1 * s, x1 * c + x0 * s};
        for (u64 k = 0; k < 2; k++) {
            const u64 at = i + (t << a.hf_log) + (h << (a.hf_log + a.t_log)) + (k << (a.hf_log + a.t_log + a.h_log));
            Pen p(a.w, at);
            const i64 r = p.round(a.el + rot::U, expr[k], a.ks[h]);
            i64 fl;
            const i64 v = clamp(r, a.bound, fl);
            p.set(a.el + rot::QV, v);
            p.set(a.el + rot::F, fl);
            a.out[base + k * a.half + i] = (i32)v;
        }
    }
};
template <class Run>
void wl_rotate(const Run& run, const CardWit& a) {
    run(a.heads * a.tn * a.half, Rotate{a});
}

// ---------------------------------------------------------------------------------------------------------
// The scores (attention.rs, r_attention, product 2): yout[j + T r + T^2 h] the product of head h's rotated query at r
// (x, heads of tn rows of dh) and its key head's (h / (heads / kv_heads)) rotated key at j (a), at every pair of
// positions: both cut in two pieces, four products.

struct ScoreOut {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & (a.tn - 1), r = (at >> a.t_log) & (a.tn - 1), h = at >> (2 * a.t_log);
        const i64 s = combined(a.cs, 2, 2, a.heads, h, a.m_pad * a.n_pad, r + j * a.m_pad);
        if (s != (i32)s) fail(a.w.bad);
        a.yout[at] = (i32)s;
    }
};
template <class Run>
void wl_scores(const Run& run, const CardWit& a) {
    const u64 rows = a.tn * a.dh;
    int8_t* pb = a.pa + 2 * a.heads * a.m_pad * a.k_pad;
    cut(run, Cut{a.x, a.tn, a.dh, a.dh, 1, rows, a.heads, a.m_pad, a.k_pad, 2, a.pa, a.w.bad});
    cut(run, Cut{a.a, a.tn, a.dh, a.dh, 1, rows, a.kv_heads, a.n_pad, a.k_pad, 2, pb, a.w.bad});
    products(run, a.pa, 2, pb, 2, a.cs, a.m_pad, a.n_pad, a.k_pad, a.heads, a.heads / a.kv_heads);
    run(a.tn * a.tn * a.heads, ScoreOut{a});
}

// ---------------------------------------------------------------------------------------------------------
// The mix (attention.rs, r_attention, product 3) over (i, b, h, t): the weights pw[j + T t + T^2 h] (cut in three
// pieces) times the values of h's key head x[(g tn + j) dh + c] (cut in two, each head's taken by its entry c), six
// products; at the padding of i, -V_MAX times the row's weights' sum. To yout (the product's output) and to wide (the
// values of the Quantise after it). tmp[h tn + t]: a row's weights' sum.

struct MixSum {
    CardWit a;
    ZK_HD void operator()(u64 ht) const {
        const u32* p = a.pw + ht * a.tn;
        i64 sum = 0;
        for (u64 j = 0; j < a.tn; j++) sum += p[j];
        a.tmp[ht] = (u64)sum;
    }
};
struct MixOut {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u32 ci = a.hf_log + 1, al = ci + a.h_log;
        const u64 i = at & ((1ull << a.hf_log) - 1), b = (at >> a.hf_log) & 1, h = (at >> ci) & ((1ull << a.h_log) - 1), t = at >> al;
        i64 o = 0;
        if (h < a.heads) {
            if (i < a.half) {
                const u64 c = b * a.half + i;
                o = combined(a.cs, 3, 2, a.heads, h, a.m_pad * a.n_pad, t + c * a.m_pad);
            } else {
                o = -V_MAX * (i64)a.tmp[h * a.tn + t];
            }
        }
        if (o != (i32)o) fail(a.w.bad);
        a.yout[at] = (i32)o;
        a.wide[at] = o;
    }
};
template <class Run>
void wl_mix(const Run& run, const CardWit& a) {
    int8_t* pb = a.pa + 3 * a.heads * a.m_pad * a.k_pad;
    cut(run, Cut{(const i32*)a.pw, a.tn, a.tn, a.tn, 1, a.tn * a.tn, a.heads, a.m_pad, a.k_pad, 3, a.pa, a.w.bad});
    cut(run, Cut{a.x, a.dh, a.tn, 1, a.dh, a.tn * a.dh, a.kv_heads, a.n_pad, a.k_pad, 2, pb, a.w.bad});
    products(run, a.pa, 3, pb, 2, a.cs, a.m_pad, a.n_pad, a.k_pad, a.heads, a.heads / a.kv_heads);
    run.rows(a.heads * a.tn, MixSum{a});
    run(a.tn << (a.hf_log + 1 + a.h_log), MixOut{a});
}

// ---------------------------------------------------------------------------------------------------------
// Quantise of the mix (linear.rs, quantise_at): row t's n = heads dh values at vals[(t << rows_log) + place(e)],
// place(e) the entry (e % dh, e / dh) (linear.rs, entry); the rows' cells at `row`, the elements' at q; the
// activations to out[e + (t << n_log)], the rows' shifts to sout. tmp[t]: the row's mark.

ZK_HD u64 place_of(const CardWit& a, u64 e) {
    const u64 c = e % a.dh, h = e / a.dh;
    return (c % a.half) + ((c / a.half) << a.hf_log) + (h << (a.hf_log + 1));
}
struct QuantAtRow {
    CardWit a;
    ZK_HD void operator()(u64 t) const {
        const i64* v = a.vals + (t << a.rows_log);
        u64 mx = 0;
        u32 mark = 0;
        for (u32 e = 0; e < a.n; e++) {
            const u64 m = size_of(v[place_of(a, e)]);
            if (m > mx) {
                mx = m;
                mark = e;
            }
        }
        const u32 len = bitlen(mx);
        u32 s = len > a.bits ? len - a.bits : 0;
        if (s > SHIFT_CAP) s = SHIFT_CAP;
        if (s > SHIFT_MAX) fail(a.w.bad);
        a.sout[t] = s;
        a.tmp[t] = mark;
        const i64 top = v[place_of(a, mark)];
        const i64 sign = top < 0 ? -1 : 1;
        Pen p(a.w, t);
        p.put(a.row + qrow::S, s);
        p.row(a.row + qrow::G, s);
        p.put(a.row + qrow::LIM, s > SHIFT_MAX ? 0 : SHIFT_MAX - s);
        p.set(a.row + qrow::SG, sign);
        p.cells(a.row + qrow::LB, (i128)sign * top - ((i128)1 << a.bits) * half_of(s), 3, 12);
        p.put(a.row + qrow::SN, a.k - s);
        p.row(a.row + qrow::GN, a.k - s);
    }
};
struct QuantAtEl {
    CardWit a;
    ZK_HD void operator()(u64 u) const {
        const u64 e = u & ((1ull << a.n_log) - 1), t = u >> a.n_log;
        if (e >= a.n) {
            a.out[u] = 0;
            return;
        }
        const u64 at = place_of(a, e) + (t << a.rows_log);
        const i64 amax = ((i64)1 << a.bits) - 1, v = a.vals[at];
        const bool mark = a.tmp[t] == e;
        Pen p(a.w, at);
        const i64 r = p.round(a.q[0], v, a.sout[t]);
        if (r > amax + 1 || r < -amax - 1) fail(a.w.bad);
        i64 fl;
        const i64 x = clamp(r, amax, fl);
        p.set(a.q[1], x + amax);
        p.set(a.q[2], fl);
        p.put(a.q[3], mark);
        p.set(a.q[4], mark ? v : 0);
        a.out[u] = (i32)x;
    }
};
template <class Run>
void wl_quant_at(const Run& run, const CardWit& a) {
    run.rows(a.tn, QuantAtRow{a});
    run(a.tn << a.n_log, QuantAtEl{a});
}

// ---------------------------------------------------------------------------------------------------------
// The gated MLP (gated.rs, gated, before its Quantise): the gate y and the up x (rows of n at t << n_log), each
// requantised by its multiplier (m, c) with the shift k - s[t] and clamped; the gate looked up in the table `tab` of
// n_tab entries under GELU's rule (prim.rs, gelu); their product rounded by 12 bits, to `wide`, zero in the padding.

struct Gated {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 i = at & ((1ull << a.n_log) - 1), t = at >> a.n_log;
        if (i >= a.n) {
            a.wide[at] = 0;
            return;
        }
        const i64 half = a.n_tab >> 1;
        const u32 sh = a.k - a.s[t];
        Pen p(a.w, at);
        const i64 rg = p.round(a.el + gated::U, (i128)a.y[at] * a.m[i], sh);
        const i64 gv = clamp_cells(p, a.el + gated::GC, a.el + gated::GF, rg, L_GELU_IN_MAX);
        const i64 br = gv < -half ? -1 : gv >= half ? 1 : 0;
        p.set(a.el + gated::BR, br);
        const i64 tv = br == 0 ? a.tab[gv + half] : 0;
        p.set(a.el + gated::GV, tv);
        const i64 ru = p.round(a.el + gated::UU, (i128)a.x[at] * a.c[i], sh);
        const i64 u = clamp_cells(p, a.el + gated::UC, a.el + gated::UF, ru, L_UP_MAX);
        const i64 act = br < 0 ? 0 : br > 0 ? gv * ((i64)1 << GELU_ID_SHIFT) : tv;
        a.wide[at] = p.round(a.el + gated::UH, (i128)act * u, L_HID_SHIFT);
    }
};
template <class Run>
void wl_gated(const Run& run, const CardWit& a) {
    run(a.tn << a.n_log, Gated{a});
}

// ---------------------------------------------------------------------------------------------------------
// The embedding (embedding.rs, r_embedding): mat the rows of EMB_W (HEAD_W where tied), each of `ld` bytes; c EMB_M,
// m EMB_C, b EMB_B, k EMB_K; yout and yout2 the two products' outputs, out the residual stream, clamped to `bound`.

struct LEmbed {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 j = at & ((1ull << a.n_log) - 1), t = at >> a.n_log, tok = a.ks[t];
        a.yout2[at] = a.c[tok];
        if (j >= a.n) {
            a.yout[at] = 0;
            a.out[at] = 0;
            return;
        }
        const i64 hv = a.mat[tok * a.ld + j];
        a.yout[at] = (i32)hv;
        Pen p(a.w, at);
        const i64 e = p.round(a.el + emb::U, (i128)hv * a.c[tok] * a.m[j], a.k);
        const i64 o = clamp_cells(p, a.el + emb::E0, a.el + emb::F, e + a.b[j], a.bound);
        a.out[at] = (i32)o;
    }
};
template <class Run>
void wl_embed(const Run& run, const CardWit& a) {
    run(a.tn << a.n_log, LEmbed{a});
}

// ---------------------------------------------------------------------------------------------------------
// The int8 products alone, for the tests (tests/gemm.rs): A (m rows of k at x[r k + j]) cut in pieces_a pieces and B
// (n rows of k at a[c k + j]) in pieces_b, their product to wide[r n + c] in 64 bits; the same cuts, products and sums
// as the operations'.

struct TestOut {
    CardWit a;
    ZK_HD void operator()(u64 at) const {
        const u64 c = at % a.rows, r = at / a.rows;
        a.wide[at] = combined(a.cs, a.pieces_a, a.pieces_b, 1, 0, a.m_pad * a.n_pad, r + c * a.m_pad);
    }
};
template <class Run>
void wl_gemm_test(const Run& run, const CardWit& a) {
    const u64 m = a.tn, n = a.rows, k = a.n;
    int8_t* pb = a.pa + a.pieces_a * a.m_pad * a.k_pad;
    cut(run, Cut{a.x, m, k, k, 1, 0, 1, a.m_pad, a.k_pad, a.pieces_a, a.pa, a.w.bad});
    cut(run, Cut{a.a, n, k, k, 1, 0, 1, a.n_pad, a.k_pad, a.pieces_b, pb, a.w.bad});
    products(run, a.pa, a.pieces_a, pb, a.pieces_b, a.cs, a.m_pad, a.n_pad, a.k_pad, 1, 1);
    run(m * n, TestOut{a});
}

}  // namespace wit
}  // namespace card
