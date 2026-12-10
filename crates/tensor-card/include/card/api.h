// The C interface of the card's library: the vector operations that the whole request's prover, run from Rust
// (src/engine.rs), asks of a card, as a table of functions. Two builds give one: ffi/host.cpp on the host
// (`cardh_table`), and cuda/card.cu on a card (`cardd_table`). The card's check runs both on the same inputs and
// compares them, and the host's build is held to the CPU prover by the tests.
//
// Memory: `dev` is the build's own memory (the host's for cardh_, the card's for cardd_), `host` the host's. An
// element of Goldilocks is a word below g; one of its extension two words. A column is a vector of the base
// field held in words of `es` bytes: 8, the element itself; or 4, a signed integer x of 32 bits standing for the
// element x mod g (a column whose every element is one, as most of a request's are).
#pragma once

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef uint64_t card_u64;
typedef uint32_t card_u32;

// A kind of domain (card::Kind).
typedef struct {
    card_u32 id, bits;
    card_u64 a, b;
} CardKind;

// An input of a domain over its variables lo..hi in the base field (card::LIn).
typedef struct {
    card_u32 lo, hi;
    const card_u64* base;  // dev
} CardLIn;

// An input at a round of a zero-check (card::ZIn).
typedef struct {
    card_u32 mode, shift;
    card_u64 mask, v0, v1;
    const card_u64* base;  // dev, or null
    const card_u64* ext;   // dev, or null
} CardZIn;

typedef struct {
    // Memory.
    void* (*alloc)(card_u64 bytes);
    void (*free)(void* p);
    void (*put)(void* dev, const void* host, card_u64 bytes);
    void (*get)(void* host, const void* dev, card_u64 bytes);
    void (*copy)(void* dst, const void* src, card_u64 bytes);
    // n entries of the extension, each (c0, c1).
    void (*fill2)(card_u64* dev, card_u64 n, card_u64 c0, card_u64 c1);
    // A column's entries as words of 8 bytes.
    void (*widen)(card_u64* dst, const void* src, card_u32 es, card_u64 n);
    // A column of n words of 8 bytes as signed words of 4 (es = 4): returns 1 if every element is one, and
    // writes `dst` then; 0 otherwise.
    card_u32 (*narrow)(card_u32* dst, const card_u64* src, card_u64 n);

    // Folds (poly.rs): out[m] = v[2m] + r (v[2m + 1] - v[2m]), m below len / 2.
    void (*fold)(const card_u64* v, card_u64 len, const card_u64* r, card_u64* out);
    void (*fold_base)(const void* v, card_u32 es, card_u64 len, const card_u64* r, card_u64* out);
    // The table of the equality polynomial at z (k coordinates, host), 2^k entries (poly.rs, eq_table).
    void (*eq_table)(const card_u64* z, card_u32 k, card_u64* out);
    // w[i] += scale eq_table(point)[i], i below 2^k (commit.rs, weights).
    void (*add_eq)(card_u64* w, const card_u64* point, card_u32 k, const card_u64* scale);
    // w[i] += x (one entry).
    void (*add_at)(card_u64* w, card_u64 i, const card_u64* x);

    // A lookup argument's layer above (prover.rs, up), and a round of one of its layers (prover.rs, gkr_round, one
    // instance): the four values at x = 0 to 3, to `out` (host).
    void (*up)(const card_u64* p, const card_u64* q, card_u64 half, card_u64* pout, card_u64* qout);
    void (*gkr_round)(const card_u64* eqt, card_u64 pairs, const card_u64* p0, const card_u64* p1,
                            const card_u64* q0, const card_u64* q1, const card_u64* lp, card_u64* out);
    // A round of degree 2 (commit.rs, pair_sums): sum over the pairs of a(x) b(x), x = 0 to 2, to `out` (host).
    void (*product_round)(const card_u64* a, const card_u64* b, card_u64 pairs, card_u64* out);
    void (*product_round_base)(const void* a, card_u32 es, const card_u64* b, card_u64 pairs, card_u64* out);

    // A round of a domain's zero-check (zero.rs, round_sums): degree + 1 sums to `out` (host). `ins` (host) holds
    // n_in inputs; `ind` (host) the indicator, or null.
    void (*zero_round)(const CardKind* kind, card_u32 n_in, const CardZIn* ins, const CardZIn* ind,
                             const card_u64* eqz, card_u64 pairs, card_u32 degree, const card_u64* coeff,
                             card_u32 n_terms, const card_u64* gamma, const card_u64* dpow, card_u64* out);
    // A lookup argument's leaves of one domain of 2^n indices (prover.rs, tree_leaves): `off` (host) the offset of
    // each lookup's leaves in tp and tq, or ~0 for a lookup the argument does not hold; `tags` (host) each
    // lookup's table's tag.
    void (*leaves)(const CardKind* kind, card_u32 n_in, const CardLIn* ins, const CardLIn* ind, card_u64 size,
                         card_u32 n_look, const card_u64* off, const card_u64* tags, const card_u64* gamma,
                         const card_u64* dpow, card_u64* tp, card_u64* tq);

    // The codeword of a column of 2^h entries, 2^(h+1) words (ntt.rs, encode); and of a vector of the extension,
    // each of its two parts encoded (commit.rs, encode2).
    void (*encode)(const void* col, card_u32 es, card_u32 h, card_u64* out);
    void (*encode2)(const card_u64* g, card_u32 h, card_u64* out);
    // n SHA-256 states set to SHA-256's initial state.
    void (*sha_init)(card_u32* states, card_u64 n);
    // Each of the 2^(h+1) rows' SHA-256 states taken on by the entries of g codewords (cws, host array of dev
    // pointers), row `leaf` reading entry (leaf >> 1) + (leaf & 1) 2^h; with `last`, the padding of a row of
    // total_cols elements (commit.rs, commit).
    void (*sha_rows)(card_u32* states, card_u32 h, const card_u64* const* cws, card_u32 g, card_u32 last,
                           card_u64 total_cols);
    // g[i] += k col[i], i below n (commit.rs, open: the combination of the columns).
    void (*axpy_base)(card_u64* g, const void* col, card_u32 es, card_u64 n, const card_u64* k);
    // A folded codeword: next[j] = fold_pair(prev[j], prev[j + half], r, wk^j), j below half (commit.rs, open).
    void (*fold_layer)(const card_u64* prev, card_u64 half, const card_u64* r, const card_u64* wk,
                             card_u64* next);
    // Entries idx[q] of a codeword of the base field, to `out` (host).
    void (*gather)(const card_u64* cw, const card_u64* idx, card_u32 n, card_u64* out);
} CardTable;

// The host's build, and the card's.
const CardTable* cardh_table(void);
const CardTable* cardd_table(void);

#ifdef __cplusplus
}
#endif
