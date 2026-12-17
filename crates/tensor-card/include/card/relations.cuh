// The relations and lookups of every kind of domain of GPT-2's statement and, since milestone M29, of the rotated
// decoders' (crates/tensor/model/src/rotary.rs, Gemma 3's integers), for the card and the host: the functions
// `terms` of crates/tensor/full/src/block.rs (a block's kinds) and crates/tensor/model/src/kinds.rs (the embedding
// and the logits, and the rotated decoders' eight kinds with RMSNorm's row and element), with the gadgets of
// crates/tensor/full/src/terms.rs and the rows of shifts of crates/tensor/full/src/small.rs, written again in C++.
// Each makes the same relations and lookups, in the same order, as the Rust it repeats, so that a term's place, and
// so its coefficient, is the same: tests/relations.rs holds every kind to the Rust at points drawn at random, in the
// modes `Eval` and `Leaves`; tests/engine.rs holds the third, `Collect`, by the witness counted with it, which must
// be the CPU's. Field arithmetic is exact, so the order in which a sum is taken does not change it.
//
// A kind is a number and up to two parameters (`Kind`); the Rust's input places (`block::qrow` and the others)
// are written here as numbers, with the module they come from. No security claim.
#pragma once

#include "zk/field.cuh"

namespace card {

using zk::Gl2;
using zk::u32;
using zk::u64;

// The most components of a lookup's tuple (terms.rs, MAX_COMPS).
constexpr u32 MAX_COMPS = 16;

// The tables, numbered as tensor-full's circuit::Table numbers them; a tag is that number times epsilon.
enum Table : u32 { RANGE = 0, GELU = 1, EXC = 2, SMALL = 3, EXP = 4 };

// The kinds of domain, and their parameters (tensor_model::kinds::Kind, tensor_full::block::Kind): GPT-2's 0 to 13,
// the rotated decoders' 14 to 21.
enum KindId : u32 {
    K_X = 0,
    K_LNROW = 1,   // a = n, b = pad, bits
    K_LN = 2,      // bits
    K_QKV = 3,     // a = bound
    K_HEAD = 4,
    K_SCORES = 5,  // a = n_exp
    K_SROW = 6,
    K_MIX = 7,     // bits
    K_QROW = 8,    // bits
    K_RESID = 9,
    K_MLP = 10,    // bits, a = half_gelu
    K_EXC = 11,
    K_EMBED = 12,
    K_LOGITS = 13,
    K_GEMBED = 14,     // a = the residual's bound
    K_NORMROW = 15,    // a = n, bits, b = the bits of the row's quotient (kinds.rs, rms::q2_bits)
    K_STATROW = 16,    // a = n, b = the bits of the row's quotient
    K_NORMEL = 17,     // bits, a = the residual's bound
    K_QKPRE = 18,
    K_ROT = 19,        // a = bound, b = window, c = the input's offset, bits = the block's LOCAL
    K_POSTRESID = 20,
    K_GATED = 21,      // bits, a = half_gelu
};

struct Kind {
    u32 id;
    u32 bits;
    u64 a;
    u64 b;
    u64 c;
};

// SPEC-0003's constants, as block.rs has them.
constexpr u64 RES_MAX = (1ull << 24) - 1;
constexpr u64 GELU_IN_MAX = 1ull << 24;
constexpr u32 LN_GAIN_SHIFT = 8;
constexpr u32 NRM_FRAC = 14;
constexpr u32 P_BITS = 16;
constexpr u64 S_MAX = 29;
constexpr u64 KIND_SHIFT = 0;
constexpr u64 KIND_POW4 = 2;

// SPEC-0004's constants, as crates/tensor/model/src/kinds.rs has them (`g`).
namespace g {
constexpr u64 RES_MAX = (1ull << 26) - 1;
constexpr u64 RN_MAX = (1ull << 26) - 1;
constexpr u64 UP_MAX = (1ull << 24) - 1;
constexpr u32 NRM_FRAC = 24;
constexpr u32 GAIN_SHIFT = 20;
constexpr u32 RES_SHIFT = 12;
constexpr u32 HID_SHIFT = 12;
}

ZK_HD Gl2 operator+(Gl2 a, Gl2 b) { return zk::e_add(a, b); }
ZK_HD Gl2 operator-(Gl2 a, Gl2 b) { return zk::e_sub(a, b); }
ZK_HD Gl2 operator*(Gl2 a, Gl2 b) { return zk::e_mul(a, b); }

// An element of Goldilocks below g, in the extension (terms.rs, `c`).
ZK_HD Gl2 c(u64 v) { return zk::e_base(v); }
ZK_HD Gl2 one() { return zk::e_one(); }
ZK_HD Gl2 zero() { return zk::e_zero(); }
// One half (circuit.rs, `half`).
ZK_HD Gl2 half() { return zk::e_base(zk::INV2); }

ZK_HD u32 bitlen(u64 v) {
    u32 n = 0;
    while (v != 0) {
        n += 1;
        v >>= 1;
    }
    return n;
}

// sum_c delta^c component_c (terms.rs, `compress`).
ZK_HD Gl2 compress(const Gl2* comps, u32 len, const Gl2* dpow) {
    Gl2 acc = comps[0];
    for (u32 k = 1; k < len; k++) acc = acc + dpow[k] * comps[k];
    return acc;
}

// Mode `Eval`: sum_k coefficient_k term_k, a lookup two terms, its numerator then its denominator.
struct Eval {
    const Gl2* coeff;
    Gl2 gamma;
    const Gl2* dpow;
    Gl2 acc;
    u32 k;
    bool scaled;
    Gl2 scale;

    ZK_HD Eval(const Gl2* coeff_, Gl2 gamma_, const Gl2* dpow_)
        : coeff(coeff_), gamma(gamma_), dpow(dpow_), acc(zero()), k(0), scaled(false), scale(zero()) {}
    ZK_HD Gl2 sc(Gl2 x) const { return scaled ? scale * x : x; }
    ZK_HD void rel(Gl2 x) {
        acc = acc + coeff[k] * sc(x);
        k += 1;
    }
    ZK_HD void look(u32, Gl2 num, const Gl2* comps, u32 len) {
        Gl2 den = gamma - compress(comps, len, dpow);
        acc = acc + coeff[k] * sc(num) + coeff[k + 1] * den;
        k += 2;
    }
};

// Mode `Leaves`: each lookup's numerator and denominator, in the order of the calls.
struct Leaves {
    Gl2 gamma;
    const Gl2* dpow;
    Gl2* num;
    Gl2* den;
    u32 l;
    bool scaled;
    Gl2 scale;

    ZK_HD Leaves(Gl2 gamma_, const Gl2* dpow_, Gl2* num_, Gl2* den_)
        : gamma(gamma_), dpow(dpow_), num(num_), den(den_), l(0), scaled(false), scale(zero()) {}
    ZK_HD Gl2 sc(Gl2 x) const { return scaled ? scale * x : x; }
    ZK_HD void rel(Gl2) {}
    ZK_HD void look(u32, Gl2 n, const Gl2* comps, u32 len) {
        num[l] = sc(n);
        den[l] = gamma - compress(comps, len, dpow);
        l += 1;
    }
};

// Where mode `Collect` counts (api.h, CardCounts).
struct CountTabs {
    u64* range;
    u64* gelu;
    u64* small;
    u64* exp;
    u64* exc;
    u64* n_exc;
    u64 exc_cap;
    const u64* gelu_vals;
    const u64* exp_vals;
    const u64* small_rows;
    u64 gelu_len, exp_len;
};

// The table of ranges and the small table, as crates/tensor/verify/src/layout.rs and
// crates/tensor/full/src/small.rs have them.
constexpr u64 RANGE_W_MAX = 16;
constexpr u32 SMALL_WIDTH = 15;
constexpr u64 SMALL_SHIFTS = 63;
constexpr u64 SMALL_H_MAX = 30;

// One more use of a row. On a card many threads count at once.
ZK_HD void count_add(u64* p) {
#if defined(__CUDA_ARCH__)
    atomicAdd(reinterpret_cast<unsigned long long*>(p), 1ull);
#else
    *p += 1;
#endif
}
// The counter's value, then one more.
ZK_HD u64 count_take(u64* p) {
#if defined(__CUDA_ARCH__)
    return atomicAdd(reinterpret_cast<unsigned long long*>(p), 1ull);
#else
    u64 was = *p;
    *p += 1;
    return was;
#endif
}

// Mode `Collect` (terms.rs), with what crates/tensor/model-prove/src/prover.rs's `collect` does with each term: a
// relation must be zero; a lookup that is used (its numerator -1) must name a row of its table, and the row's
// use is counted, or the exception kept. `bad` once something does not hold; what is counted then is not used.
struct Collect {
    const CountTabs* T;
    bool bad;
    bool scaled;
    Gl2 scale;

    ZK_HD explicit Collect(const CountTabs* T_) : T(T_), bad(false), scaled(false), scale(zero()) {}
    ZK_HD Gl2 sc(Gl2 x) const { return scaled ? scale * x : x; }
    ZK_HD void rel(Gl2 x) {
        if (!zk::e_eq(sc(x), zero())) bad = true;
    }
    ZK_HD void look(u32 table, Gl2 num, const Gl2* comps, u32 len) {
        Gl2 used = zero() - sc(num);
        if (zk::e_eq(used, zero())) return;
        if (!zk::e_eq(used, one())) {
            bad = true;
            return;
        }
        for (u32 k = 0; k < len; k++) {
            if (comps[k].c1 != 0) {
                bad = true;
                return;
            }
        }
        switch (table) {
            case RANGE: {
                u64 w = comps[0].c0, v = comps[1].c0;
                if (w > RANGE_W_MAX || (v >> w) != 0) {
                    bad = true;
                    return;
                }
                count_add(&T->range[(1ull << w) + v]);
                break;
            }
            case GELU:
            case EXP: {
                u64 idx = comps[0].c0, val = comps[1].c0;
                const u64* vals = table == GELU ? T->gelu_vals : T->exp_vals;
                u64 rows = table == GELU ? T->gelu_len : T->exp_len;
                if (idx >= rows || vals[idx] != val) {
                    bad = true;
                    return;
                }
                count_add(table == GELU ? &T->gelu[idx] : &T->exp[idx]);
                break;
            }
            case SMALL: {
                u64 row;
                if (comps[0].c0 == KIND_SHIFT && comps[1].c0 < SMALL_SHIFTS) {
                    row = comps[1].c0;
                } else if (comps[0].c0 == KIND_POW4 && comps[1].c0 <= SMALL_H_MAX) {
                    row = SMALL_SHIFTS + comps[1].c0;
                } else {
                    bad = true;
                    return;
                }
                for (u32 k = 0; k < SMALL_WIDTH; k++) {
                    u64 want = k < len ? comps[k].c0 : 0;
                    if (T->small_rows[row * SMALL_WIDTH + k] != want) {
                        bad = true;
                        return;
                    }
                }
                count_add(&T->small[row]);
                break;
            }
            default: {  // EXC
                u64 val = comps[0].c0;
                if ((val >> 63) != 0) {
                    bad = true;
                    return;
                }
                u64 slot = count_take(T->n_exc);
                if (slot < T->exc_cap) {
                    T->exc[slot] = val;
                } else {
                    bad = true;  // more exceptions than the buffer holds: the CPU counts this domain
                }
                break;
            }
        }
    }
};

// The gadgets of terms.rs.
template <class T>
ZK_HD void range(T& t, Gl2 w, Gl2 v) {
    Gl2 comps[2] = {w, v};
    t.look(RANGE, zero() - one(), comps, 2);
}

template <class T>
ZK_HD void range_c(T& t, u32 w, Gl2 v) {
    range(t, c(w), v);
}

template <class T>
ZK_HD void exception(T& t, Gl2 cond, Gl2 value) {
    Gl2 comps[1] = {value};
    t.look(EXC, zero() - cond, comps, 1);
}

// The places of a row of the rounding gadget (terms.rs, `row`).
namespace row {
constexpr u32 ALPHA = 0, BETA = 5, HALF = 8, OFF = 9, W0 = 10, W1 = 11, POW = 12;
}

struct Rounded {
    Gl2 out, z, h;
};

template <class T>
ZK_HD Rounded round(T& t, const Gl2* u, const Gl2* g, Gl2 expr) {
    Gl2 z = zero();
    for (u32 j = 0; j < 5; j++) z = z + g[row::ALPHA + j] * u[j];
    t.rel(z - expr - g[row::HALF] - c(1ull << 63));
    range(t, g[row::W0], u[0]);
    range(t, g[row::W1], u[1]);
    for (u32 j = 2; j < 5; j++) range_c(t, 16, u[j]);
    Gl2 h = u[1];
    for (u32 j = 0; j < 3; j++) h = h + g[row::BETA + j] * u[2 + j];
    return Rounded{h - g[row::OFF], z, h};
}

template <class T>
ZK_HD void flag(T& t, Gl2 f) {
    t.rel(f * f * f - f);
}

template <class T>
ZK_HD Gl2 clamp_small(T& t, Gl2 r, Gl2 cell, Gl2 f, u64 b) {
    Gl2 out = cell - c(b);
    flag(t, f);
    Gl2 f2 = f * f;
    t.rel(out - (one() - f2) * r - f * c(b));
    u32 w = bitlen(2 * b);
    range_c(t, w, cell);
    range_c(t, w, c(2 * b) - cell);
    exception(t, f2, f * r - c(b));
    return out;
}

template <class T>
ZK_HD Gl2 clamp_wide(T& t, Gl2 r, const Gl2* cells, Gl2 f, u64 b) {
    u32 w = bitlen(2 * b);
    Gl2 e = cells[0] + c(1ull << 16) * cells[1];
    Gl2 d = cells[2] + c(1ull << 16) * cells[3];
    t.rel(e + d - c(2 * b));
    Gl2 out = e - c(b);
    flag(t, f);
    Gl2 f2 = f * f;
    t.rel(out - (one() - f2) * r - f * c(b));
    range_c(t, 16, cells[0]);
    range_c(t, w - 16, cells[1]);
    range_c(t, 16, cells[2]);
    range_c(t, w - 16, cells[3]);
    exception(t, f2, f * r - c(b));
    return out;
}

template <class T>
ZK_HD Gl2 quantise(T& t, Gl2 v, const Gl2* u, const Gl2* g, Gl2 cell, Gl2 f, Gl2 mark, Gl2 mv, u32 bits) {
    Rounded rd = round(t, u, g, v);
    u64 amax = (1ull << bits) - 1;
    Gl2 a = cell - c(amax);
    flag(t, f);
    Gl2 f2 = f * f;
    t.rel(a - rd.out + f);
    t.rel(f * rd.out - f2 * c(1ull << bits));
    u32 w = bits + 1;
    range_c(t, w, cell);
    range_c(t, w, c(2 * amax) - cell);
    Gl2 rem = rd.z - g[row::POW] * rd.h;
    exception(t, f2, f * (g[row::HALF] - rem) - one());
    t.rel(mark * mark - mark);
    t.rel(mv - mark * v);
    return a;
}

template <class T>
ZK_HD void nonneg(T& t, Gl2 x, const Gl2* cells, const u32* widths, u32 n) {
    Gl2 acc = zero();
    for (u32 k = 0; k < n; k++) {
        acc = acc + c(1ull << (16 * k)) * cells[k];
        range_c(t, widths[k], cells[k]);
    }
    t.rel(x - acc);
}

template <class T>
ZK_HD void ranged(T& t, const Gl2* cells, const u32* widths, u32 n) {
    for (u32 k = 0; k < n; k++) range_c(t, widths[k], cells[k]);
}

ZK_HD Gl2 combine(const Gl2* cells, u32 n) {
    Gl2 acc = cells[0];
    for (u32 k = 1; k < n; k++) acc = acc + c(1ull << (16 * k)) * cells[k];
    return acc;
}

// The 13 values of the rounding gadget for shift `s`, 0 to 62 (small.rs, `shift_row`).
ZK_HD void shift_row(u32 s, Gl2* out) {
    u32 cell = s >> 4, rho = s & 15;
    u64 r[13];
    for (u32 k = 0; k < 13; k++) r[k] = 0;
    r[0] = 1ull << (16 * cell);
    r[1] = 1ull << (16 * cell + rho);
    u32 slot = 2;
    for (u32 k = 0; k < 4; k++) {
        if (k == cell) continue;
        r[slot] = 1ull << (16 * k);
        r[5 + slot - 2] = k > cell ? 1ull << (16 * (k - cell) - rho) : 0;
        slot += 1;
    }
    r[8] = s == 0 ? 0 : 1ull << (s - 1);
    r[9] = 1ull << (63 - s);
    r[10] = rho;
    r[11] = 16 - rho;
    r[12] = 1ull << s;
    for (u32 k = 0; k < 13; k++) out[k] = c(r[k]);
}

// A shift's row looked up in the small table: kind 0, the shift, its 13 values (block.rs, `shift`).
template <class T>
ZK_HD void shift(T& t, Gl2 s, const Gl2* g) {
    Gl2 comps[15];
    comps[0] = c(KIND_SHIFT);
    comps[1] = s;
    for (u32 k = 0; k < 13; k++) comps[2 + k] = g[k];
    t.look(SMALL, zero() - one(), comps, 15);
}

// A cell from 0 to `m`, looked up from both sides (block.rs, `within`).
template <class T>
ZK_HD void within(T& t, Gl2 cell, u64 m) {
    u32 w = bitlen(m);
    if (w < 1) w = 1;
    range_c(t, w, cell);
    range_c(t, w, c(m) - cell);
}

// block::qrow.
namespace qrow {
constexpr u32 S = 0, G = 1, LIM = 14, SG = 15, LB = 16, SN = 19, GN = 20, SMARK = 33, SMV = 34, K = 35;
}

template <class T>
ZK_HD void quantise_row(T& t, const Gl2* v, u32 bits, Gl2 smark, Gl2 smv, Gl2 k) {
    const u32 LB_W[3] = {16, 16, 12};
    Gl2 s = v[qrow::S];
    const Gl2* g = v + qrow::G;
    shift(t, s, g);
    t.rel(v[qrow::LIM] + s - c(S_MAX));
    range_c(t, 5, v[qrow::LIM]);
    t.rel(smark - one());
    Gl2 sg = v[qrow::SG];
    t.rel(sg * sg - one());
    nonneg(t, sg * smv - c(1ull << bits) * g[row::HALF], v + qrow::LB, LB_W, 3);
    Gl2 sn = v[qrow::SN];
    t.rel(sn - k + s);
    shift(t, sn, v + qrow::GN);
}

// kinds::rms: RMSNorm's row, from the first of its cells.
namespace rms {
constexpr u32 SL = 0, GL = 1, Q2 = 14, REM2 = 18, H = 19, P4 = 20, LO = 21, HI = 22, B1 = 23, B2 = 27, SC = 31, D1 = 33,
              D2 = 35, INV = 37, IC = 38, R3 = 40, R3B = 42;
}

// RMSNorm's row, its cells from `at` (kinds.rs, `rms_row`): LayerNorm's row (K_LNROW) without the mean, with
// `floor(ss / n)` in its own cells, held below 2^q2_bits (kinds.rs, `rms::q2_w`), and the shift 38 - h.
template <class T>
ZK_HD void rms_row(T& t, const Gl2* v, u32 at, u64 n, u32 q2_bits, Gl2 sdsq, Gl2 eps) {
    const u32 Q2_W[4] = {16, 16, 16, q2_bits - 48}, B_W[4] = {16, 16, 16, 14}, SC_W[2] = {16, 14}, D_W[2] = {16, 16},
              R3_W[2] = {16, 15};
    const Gl2* r = v + at;
    Gl2 q2 = combine(r + rms::Q2, 4);
    ranged(t, r + rms::Q2, Q2_W, 4);
    t.rel(sdsq - c(n) * q2 - r[rms::REM2]);
    within(t, r[rms::REM2], n - 1);
    Gl2 var = q2 + eps;
    Gl2 h = r[rms::H], p4 = r[rms::P4], lo = r[rms::LO], hi = r[rms::HI];
    Gl2 pw[5] = {c(KIND_POW4), h, p4, lo, hi};
    t.look(SMALL, zero() - one(), pw, 5);
    nonneg(t, var - lo, r + rms::B1, B_W, 4);
    nonneg(t, hi - one() - var, r + rms::B2, B_W, 4);
    Gl2 vh = var * p4;
    Gl2 s = c(1ull << 30) + combine(r + rms::SC, 2);
    ranged(t, r + rms::SC, SC_W, 2);
    Gl2 dd = vh - s * s;
    nonneg(t, dd, r + rms::D1, D_W, 2);
    nonneg(t, s + s - dd, r + rms::D2, D_W, 2);
    Gl2 inv = r[rms::INV];
    nonneg(t, inv - one(), r + rms::IC, D_W, 2);
    Gl2 rr = c(1ull << 62) - inv * s;
    nonneg(t, rr, r + rms::R3, R3_W, 2);
    nonneg(t, s - one() - rr, r + rms::R3B, R3_W, 2);
    t.rel(r[rms::SL] + h - c(62 - g::NRM_FRAC));
    shift(t, r[rms::SL], r + rms::GL);
}

// m = rshr(x inv, 38 - h) and o = rshr(m G, 20) (kinds.rs, `rms_el`): the rounding of the normalisation at `u1`,
// with the row's shift's values at `gl`, and of the gain at `u2`. Returns o.
template <class T>
ZK_HD Gl2 rms_el(T& t, const Gl2* v, Gl2 x, u32 u1, u32 u2, u32 gl, Gl2 inv, Gl2 gain) {
    Gl2 m = round(t, v + u1, v + gl, x * inv).out;
    Gl2 fixed[13];
    shift_row(g::GAIN_SHIFT, fixed);
    return round(t, v + u2, fixed, m * gain).out;
}

// The kinds' relations (block.rs, `impl Relations for Kind`; kinds.rs, `impl Relations for Kind`).
template <class T>
ZK_HD void terms(const Kind& kd, const Gl2* v, T& t) {
    const u32 RES_W[2] = {16, 9};
    switch (kd.id) {
        case K_X: {  // block::x
            const u32 E0 = 0, E1 = 1, D0 = 2, D1 = 3, SEL = 4;
            Gl2 e = v[E0] + c(1ull << 16) * v[E1];
            Gl2 d = v[D0] + c(1ull << 16) * v[D1];
            t.rel(e + d - c(2 * RES_MAX));
            t.rel((one() - v[SEL]) * (e - c(RES_MAX)));
            ranged(t, v + E0, RES_W, 2);
            ranged(t, v + D0, RES_W, 2);
            break;
        }
        case K_LNROW: {  // block::lnrow
            const u32 SL = 33, GL = 34, MEAN = 47, REM1 = 48, MC = 49, Q2 = 51, REM2 = 55, H = 56, P4 = 57, LO = 58,
                      HI = 59, B1 = 60, B2 = 64, SC = 68, D1 = 70, D2 = 72, INV = 74, IC = 75, R3 = 77, R3B = 79,
                      SX0 = 81, SX1 = 82, SDSQ = 83, SMARK = 84, SMV = 85, EPS = 86, K = 87;
            const u32 MC_W[2] = {16, 9}, Q2_W[4] = {16, 16, 16, 3}, B_W[4] = {16, 16, 16, 14}, SC_W[2] = {16, 14},
                      D_W[2] = {16, 16}, R3_W[2] = {16, 15};
            u64 n = kd.a, pad = kd.b;
            quantise_row(t, v, kd.bits, v[SMARK], v[SMV], v[K]);
            Gl2 sum = v[SX0] + c(1ull << 16) * v[SX1] - c(pad * RES_MAX);
            Gl2 mean = v[MEAN];
            t.rel(c(n) * mean + v[REM1] - sum - c(n / 2));
            within(t, v[REM1], n - 1);
            nonneg(t, mean + c(1ull << 24), v + MC, MC_W, 2);
            Gl2 q2 = combine(v + Q2, 4);
            ranged(t, v + Q2, Q2_W, 4);
            t.rel(v[SDSQ] - c(n) * q2 - v[REM2]);
            within(t, v[REM2], n - 1);
            Gl2 var = q2 + v[EPS];
            Gl2 h = v[H], p4 = v[P4], lo = v[LO], hi = v[HI];
            Gl2 pw[5] = {c(KIND_POW4), h, p4, lo, hi};
            t.look(SMALL, zero() - one(), pw, 5);
            nonneg(t, var - lo, v + B1, B_W, 4);
            nonneg(t, hi - one() - var, v + B2, B_W, 4);
            Gl2 vh = var * p4;
            Gl2 s = c(1ull << 30) + combine(v + SC, 2);
            ranged(t, v + SC, SC_W, 2);
            Gl2 dd = vh - s * s;
            nonneg(t, dd, v + D1, D_W, 2);
            nonneg(t, s + s - dd, v + D2, D_W, 2);
            Gl2 inv = v[INV];
            nonneg(t, inv - one(), v + IC, D_W, 2);
            Gl2 rr = c(1ull << 62) - inv * s;
            nonneg(t, rr, v + R3, R3_W, 2);
            nonneg(t, s - one() - rr, v + R3B, R3_W, 2);
            t.rel(v[SL] + h - c(62 - NRM_FRAC));
            shift(t, v[SL], v + GL);
            break;
        }
        case K_LN: {  // block::ln
            const u32 DSQ = 0, U1 = 1, U2 = 6, UQ = 11, CELL = 16, F = 17, MARK = 18, MV = 19, X0 = 20, X1 = 21,
                      MEAN = 22, INV = 23, GL = 24, GQ = 37, GAIN = 50, BIAS = 51, SEL = 52;
            Gl2 xv = v[X0] + c(1ull << 16) * v[X1] - c(RES_MAX);
            Gl2 dx = xv - v[MEAN];
            t.rel(v[DSQ] - v[SEL] * dx * dx);
            Gl2 nrm = round(t, v + U1, v + GL, dx * v[INV]).out;
            Gl2 fixed[13];
            shift_row(LN_GAIN_SHIFT, fixed);
            Gl2 vv = round(t, v + U2, fixed, nrm * v[GAIN]).out + v[BIAS];
            quantise(t, vv, v + UQ, v + GQ, v[CELL], v[F], v[MARK], v[MV], kd.bits);
            break;
        }
        case K_QKV: {  // block::qkv
            const u32 U = 0, CELL = 5, F = 6, Y = 7, M = 8, B = 9, GN = 10;
            Gl2 r = round(t, v + U, v + GN, v[Y] * v[M]).out + v[B];
            clamp_small(t, r, v[CELL], v[F], kd.a);
            break;
        }
        case K_HEAD: {  // block::head
            const u32 S = 0, G = 1, K = 14;
            t.rel(v[S] - v[K]);
            shift(t, v[S], v + G);
            break;
        }
        case K_SCORES: {  // block::scores
            const u32 U = 0, O = 5, DC = 6, E = 10, MARK = 11, P0 = 12, P1 = 13, REM = 14, Y = 17, M = 18, G = 19,
                      ZMAX = 32, INV = 33, MASK = 34;
            const u32 DC_W[4] = {16, 16, 16, 14}, REM_W[3] = {16, 16, 14};
            Gl2 mask = v[MASK];
            Gl2 e = v[E], mark = v[MARK], p0 = v[P0], p1 = v[P1];
            t.scaled = true;
            t.scale = mask;
            {
                Gl2 z = round(t, v + U, v + G, v[Y] * v[M]).out;
                Gl2 dist = v[ZMAX] - z;
                Gl2 o = v[O];
                t.rel(o * o - o);
                nonneg(t, dist - o * c(kd.a), v + DC, DC_W, 4);
                Gl2 pair[2] = {dist, e};
                t.look(EXP, o - one(), pair, 2);
                t.rel(o * e);
                t.rel(mark * mark - mark);
                t.rel(mark * dist);
                Gl2 p = p0 + c(1ull << 16) * p1;
                t.rel(e * v[INV] - c(1ull << (62 - P_BITS)) * p - combine(v + REM, 3));
                ranged(t, v + REM, REM_W, 3);
                range_c(t, 16, p0);
                t.rel(p1 * p1 - p1);
                t.rel(p1 * p0);
            }
            t.scaled = false;
            Gl2 off = one() - mask;
            t.rel(off * e);
            t.rel(off * mark);
            t.rel(off * p0);
            t.rel(off * p1);
            break;
        }
        case K_SROW: {  // block::srow
            const u32 INV = 0, IC = 1, P1 = 3, R4 = 6, R4B = 9, TOTAL = 12, SMARK = 13;
            const u32 IC_W[2] = {16, 16}, P1_W[3] = {16, 16, 15}, R4_W[3] = {16, 16, 16};
            Gl2 total = v[TOTAL];
            t.rel(v[SMARK] - one());
            Gl2 inv = v[INV];
            nonneg(t, inv - one(), v + IC, IC_W, 2);
            Gl2 i1 = v[IC + 1];
            Gl2 i0 = inv - c(1ull << 16) * i1;
            Gl2 p1 = combine(v + P1, 3);
            ranged(t, v + P1, P1_W, 3);
            t.rel(p1 - i1 * total);
            Gl2 rr = c(1ull << 62) - i0 * total - c(1ull << 16) * p1;
            nonneg(t, rr, v + R4, R4_W, 3);
            nonneg(t, total - one() - rr, v + R4B, R4_W, 3);
            break;
        }
        case K_MIX: {  // block::mix
            const u32 UQ = 0, CELL = 5, F = 6, MARK = 7, MV = 8, Y = 9, GQ = 10;
            quantise(t, v[Y], v + UQ, v + GQ, v[CELL], v[F], v[MARK], v[MV], kd.bits);
            break;
        }
        case K_QROW: {  // block::qrow
            quantise_row(t, v, kd.bits, v[qrow::SMARK], v[qrow::SMV], v[qrow::K]);
            break;
        }
        case K_RESID: {  // block::resid
            const u32 U = 0, E0 = 5, F = 9, Y = 10, M = 11, B = 12, GN = 13, X0 = 26, X1 = 27;
            Gl2 delta = round(t, v + U, v + GN, v[Y] * v[M]).out + v[B];
            Gl2 xv = v[X0] + c(1ull << 16) * v[X1] - c(RES_MAX);
            clamp_wide(t, xv + delta, v + E0, v[F], RES_MAX);
            break;
        }
        case K_MLP: {  // block::mlp
            const u32 U = 0, GC = 5, GF = 9, BR = 10, GV = 11, UQ = 12, CELL = 17, F = 18, MARK = 19, MV = 20, Y = 21,
                      M = 22, B = 23, GN = 24, GQ = 37, SEL = 50;
            u64 half_gelu = kd.a;
            Gl2 r = round(t, v + U, v + GN, v[Y] * v[M]).out + v[B];
            Gl2 g = clamp_wide(t, r, v + GC, v[GF], GELU_IN_MAX);
            Gl2 br = v[BR];
            flag(t, br);
            Gl2 b2 = br * br;
            Gl2 pair[2] = {g + c(half_gelu), v[GV]};
            t.look(GELU, b2 - one(), pair, 2);
            exception(t, b2, br * g - c(half_gelu) - (b2 - br) * half());
            Gl2 hidden = (one() - b2) * v[GV] + (b2 + br) * c(32) * g;
            quantise(t, v[SEL] * hidden, v + UQ, v + GQ, v[CELL], v[F], v[MARK], v[MV], kd.bits);
            break;
        }
        case K_EXC: {  // block::exc
            const u32 W[4] = {16, 16, 16, 15};
            ranged(t, v, W, 4);
            break;
        }
        case K_EMBED: {  // tensor_model::kinds::emb
            const u32 U = 0, E0 = 5, F = 9, Y1 = 10, Y2 = 11, C = 12, G = 13, WPE = 26;
            Gl2 e = round(t, v + U, v + G, v[Y1] * v[Y2] * v[C]).out;
            clamp_wide(t, e + v[WPE], v + E0, v[F], RES_MAX);
            break;
        }
        case K_LOGITS: {  // tensor_model::kinds::logits
            const u32 U = 0, E0 = 5, E1 = 6, F = 7, D0 = 8, D1 = 9, Y = 10, M = 11, GN = 12, TOP = 25, LESS = 26;
            Gl2 r = round(t, v + U, v + GN, v[Y] * v[M]).out;
            Gl2 f = v[F];
            flag(t, f);
            Gl2 f2 = f * f;
            Gl2 e = v[E0] + c(1ull << 16) * v[E1];
            Gl2 clamped = (one() - f2) * r + (f * c((1ull << 32) - 1) - f2) * half();
            t.rel(e - c(1ull << 31) - clamped);
            range_c(t, 16, v[E0]);
            range_c(t, 16, v[E1]);
            exception(t, f2, f * r - c(1ull << 31) + (one() + f) * half());
            Gl2 d = v[D0] + c(1ull << 16) * v[D1];
            t.rel(d - v[TOP] + e + v[LESS]);
            range_c(t, 16, v[D0]);
            range_c(t, 16, v[D1]);
            break;
        }
        case K_GEMBED: {  // tensor_model::kinds::emb, with `EMB_B[j]` at BIAS, the place of WPE
            const u32 U = 0, E0 = 5, F = 9, Y1 = 10, Y2 = 11, C = 12, G = 13, BIAS = 26;
            Gl2 e = round(t, v + U, v + G, v[Y1] * v[Y2] * v[C]).out;
            clamp_wide(t, e + v[BIAS], v + E0, v[F], kd.a);
            break;
        }
        case K_NORMROW: {  // tensor_model::kinds::nrow: Quantise's row (qrow), then RMSNorm's (rms) from RMS
            const u32 RMS = 33, SDSQ = 77, SMARK = 78, SMV = 79, EPS = 80, K = 81;
            quantise_row(t, v, kd.bits, v[SMARK], v[SMV], v[K]);
            rms_row(t, v, RMS, kd.a, (u32)kd.b, v[SDSQ], v[EPS]);
            break;
        }
        case K_STATROW: {  // tensor_model::kinds::strow: RMSNorm's row (rms) alone
            const u32 RMS = 0, SDSQ = 44, EPS = 45;
            rms_row(t, v, RMS, kd.a, (u32)kd.b, v[SDSQ], v[EPS]);
            break;
        }
        case K_NORMEL: {  // tensor_model::kinds::nel
            const u32 DSQ = 0, U1 = 1, U2 = 6, UQ = 11, CELL = 16, F = 17, MARK = 18, MV = 19, X0 = 20, X1 = 21,
                      INV = 22, GL = 23, GQ = 36, GAIN = 49;
            Gl2 x = v[X0] + c(1ull << 16) * v[X1] - c(kd.a);
            t.rel(v[DSQ] - x * x);
            Gl2 o = rms_el(t, v, x, U1, U2, GL, v[INV], v[GAIN]);
            quantise(t, o, v + UQ, v + GQ, v[CELL], v[F], v[MARK], v[MV], kd.bits);
            break;
        }
        case K_QKPRE: {  // tensor_model::kinds::qk
            const u32 U = 0, E = 5, F = 9, DSQ = 10, U1 = 11, U2 = 16, O = 21, Y = 22, M = 23, GN = 24, INV = 37,
                      GL = 38, GAIN = 51;
            Gl2 r = round(t, v + U, v + GN, v[Y] * v[M]).out;
            Gl2 x = clamp_wide(t, r, v + E, v[F], g::RN_MAX);
            t.rel(v[DSQ] - x * x);
            Gl2 o = rms_el(t, v, x, U1, U2, GL, v[INV], v[GAIN]);
            t.rel(v[O] - o);
            break;
        }
        case K_ROT: {  // tensor_model::kinds::rot
            const u32 U = 0, QV = 5, F = 6, OLO = 7, OHI = 8, COS = 9, SIN = 10, LO = 11, GS = 12, LOCAL = 25,
                      WINDOW = 26;
            u64 bound = kd.a;
            // The first half o[i] C - o[half + i] S, the second o[half + i] C + o[i] S, o the input less its offset.
            Gl2 a = v[OLO] - c(kd.c), b = v[OHI] - c(kd.c), cs = v[COS], sn = v[SIN], lo = v[LO];
            Gl2 first = a * cs - b * sn;
            Gl2 second = b * cs + a * sn;
            Gl2 r = round(t, v + U, v + GS, lo * first + (one() - lo) * second).out;
            clamp_small(t, r, v[QV] + c(bound), v[F], bound);
            t.rel(v[LOCAL] - c(kd.bits));
            t.rel(v[WINDOW] - c(kd.b));
            break;
        }
        case K_POSTRESID: {  // tensor_model::kinds::post
            const u32 U = 0, E = 5, F = 9, DSQ = 10, U1 = 11, U2 = 16, U3 = 21, XE0 = 26, FX = 30, Y = 31, M = 32,
                      GN = 33, INV = 46, GL = 47, GAIN = 60, X0 = 61, X1 = 62;
            Gl2 r = round(t, v + U, v + GN, v[Y] * v[M]).out;
            Gl2 u = clamp_wide(t, r, v + E, v[F], g::RN_MAX);
            t.rel(v[DSQ] - u * u);
            Gl2 o = rms_el(t, v, u, U1, U2, GL, v[INV], v[GAIN]);
            Gl2 fixed[13];
            shift_row(g::RES_SHIFT, fixed);
            Gl2 y = round(t, v + U3, fixed, o).out;
            Gl2 xv = v[X0] + c(1ull << 16) * v[X1] - c(g::RES_MAX);
            clamp_wide(t, xv + y, v + XE0, v[FX], g::RES_MAX);
            break;
        }
        case K_GATED: {  // tensor_model::kinds::gated
            const u32 U = 0, GC = 5, GF = 9, BR = 10, GV = 11, UU = 12, UC = 17, UF = 21, UH = 22, UQ = 27, CELL = 32,
                      F = 33, MARK = 34, MV = 35, YG = 36, YU = 37, MG = 38, MU = 39, GN = 40, GQ = 53;
            u64 half_gelu = kd.a;
            Gl2 rg = round(t, v + U, v + GN, v[YG] * v[MG]).out;
            Gl2 gv = clamp_wide(t, rg, v + GC, v[GF], GELU_IN_MAX);
            // GELU as K_MLP has it: the branch -1, 0 or 1; on 0 the table, on 1 64 g, on -1 zero.
            Gl2 br = v[BR];
            flag(t, br);
            Gl2 b2 = br * br;
            Gl2 pair[2] = {gv + c(half_gelu), v[GV]};
            t.look(GELU, b2 - one(), pair, 2);
            exception(t, b2, br * gv - c(half_gelu) - (b2 - br) * half());
            Gl2 gelu = (one() - b2) * v[GV] + (b2 + br) * c(32) * gv;
            Gl2 ru = round(t, v + UU, v + GN, v[YU] * v[MU]).out;
            Gl2 up = clamp_wide(t, ru, v + UC, v[UF], g::UP_MAX);
            Gl2 fixed[13];
            shift_row(g::HID_SHIFT, fixed);
            Gl2 hid = round(t, v + UH, fixed, gelu * up).out;
            quantise(t, hid, v + UQ, v + GQ, v[CELL], v[F], v[MARK], v[MV], kd.bits);
            break;
        }
        default:
            break;
    }
}

// sum_k coeff_k term_k at the inputs `v` (terms.rs, `eval`).
ZK_HD Gl2 eval(const Kind& kd, const Gl2* v, const Gl2* coeff, Gl2 gamma, const Gl2* dpow) {
    Eval t(coeff, gamma, dpow);
    terms(kd, v, t);
    return t.acc;
}

// Each lookup's numerator and denominator at the inputs `v`; returns their number.
ZK_HD u32 leaves(const Kind& kd, const Gl2* v, Gl2 gamma, const Gl2* dpow, Gl2* num, Gl2* den) {
    Leaves t(gamma, dpow, num, den);
    terms(kd, v, t);
    return t.l;
}

// A domain's uses of the tables' rows at the inputs `v`, counted in `T` (prover.rs, `collect`): whether something
// does not hold.
ZK_HD bool collect(const Kind& kd, const Gl2* v, const CountTabs& T) {
    Collect t(&T);
    terms(kd, v, t);
    return t.bad;
}

}  // namespace card
