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
    card_u64 a, b, c;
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

// The committed cells in the build's memory (card::Chunk, card::Seg): a chunk is a vector of `es` bytes an entry;
// entry `at` of a segment is entry (off + at) mod 2^h of chunk first + ((off + at) >> h), h given with the tables.
typedef struct {
    const void* p;  // dev
    card_u32 es, pad;
} CardChunk;
typedef struct {
    card_u64 off;
    card_u32 first, pad;
} CardSeg;

// `len` neighbouring bits from bit `from`, put at bit `to` (card::Run).
typedef struct {
    card_u32 from, len, to;
} CardRun;

// A box of a column (card::GBox; store.rs, BoxAt): the places whose bits under `mask` are `val`, entry
// sum of the runs of the place in segment `seg`.
typedef struct {
    card_u64 mask, val;
    card_u32 seg, n_runs;
    CardRun runs[8];
} CardBox;

// A column read through a map (card::GatherParams; store.rs, map_places): the place of index y is `fixed` and
// the runs of y; the value is the sum, over the 2^n_half settings of the bits `half`, of the column there.
typedef struct {
    card_u64 fixed;
    card_u32 n_runs, n_half, n_boxes, h;
    CardRun runs[32];
    card_u32 half[32];
    const CardChunk* chunks;  // dev
    const CardSeg* segs;      // dev
} CardGather;

// Where a domain's uses of the tables' rows are counted (card::CountTabs; prover.rs, Counts), all dev: the counts
// of the rows of the table of ranges, GELU, the small table and EXP; the exceptions found (`exc`, `exc_cap`
// entries, `n_exc` their number so far); and the tables' contents the uses are held to.
typedef struct {
    card_u64* range;
    card_u64* gelu;
    card_u64* small;
    card_u64* exp;
    card_u64* exc;
    card_u64* n_exc;
    card_u64 exc_cap;
    const card_u64* gelu_vals;
    const card_u64* exp_vals;
    const card_u64* small_rows;
    card_u64 gelu_len, exp_len;
} CardCounts;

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

    // A column of the cells read through a map (store.rs, input): out[y], y below n, in words of 8 bytes. `g`
    // and `boxes` (g->n_boxes of them) are the host's.
    void (*gather_in)(const CardGather* g, const CardBox* boxes, card_u64 n, card_u64* out);
    // The uses of the tables' rows by a domain of `size` indices (prover.rs, collect), added to `c`'s counts.
    // Returns 0 if every relation is zero and every used lookup names a row, and 1 otherwise: the caller then
    // runs the CPU's own count of the domain, which says what does not hold.
    card_u32 (*collect)(const CardKind* kind, card_u32 n_in, const CardLIn* ins, const CardLIn* ind, card_u64 size,
                        const CardCounts* c);
    // n words of 8 bytes set to zero.
    void (*zero)(card_u64* dev, card_u64 n);
} CardTable;

// The host's build, and the card's.
const CardTable* cardh_table(void);
// The host's table fills each buffer with a pattern when it is made and when it is freed (ffi/host.cpp).
void cardh_poison(uint32_t on);
const CardTable* cardd_table(void);

#ifdef __cplusplus
}
#endif
