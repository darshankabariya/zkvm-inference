// The C interface of the card's library: the vector operations that the whole request's prover, run from Rust
// (src/engine.rs), asks of a card, as a table of functions. Two builds give one: ffi/host.cpp on the host
// (`cardh_table`), and cuda/card.cu on a card (`cardd_table`). The card's check runs both on the same inputs and
// compares them, and the host's build is held to the CPU prover by the tests.
//
// Memory: `dev` is the build's own memory (the host's for cardh_, the card's for cardd_), `host` the host's. An
// element of Goldilocks is a word below g; one of its extension two words. A column is a vector of the base
// field held in words of `es` bytes: 8, the element itself; or 4, a signed integer x of 32 bits standing for the
// element x mod g (a column whose every element is one, as most of a request's are). Since milestone M38 `es` is a
// class's code (`pack`): 8 and 4 as before, 3 a signed integer of 16 bits (2 bytes), 2 an unsigned one of 16 bits,
// 1 a signed one of 8 bits.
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

// A product's operand bound to the output's point on its output slots (milestone M38; card::BindParams; product.rs,
// bind): the column `g` reads, at the place of `g.fixed`, the runs of an index x of the summed and shared variables
// (`g.runs`) and the runs of a setting o of the output's slots (`oruns`), zero outside its boxes; `g.n_half` is 0.
typedef struct {
    CardGather g;
    card_u32 n_oruns, n_o;
    CardRun oruns[32];
    const card_u64* eq;  // dev: the 2^n_o entries of the extension of eq at the output's point
    card_u64 coeff;      // an element
} CardBind;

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

// The permutation of the Merkle trees (card::PermConsts; milestone M36): `kind` 0 the stand-in of the tests
// (tensor-verify's sponge.rs, stand_in), which reads nothing else here; 1 a permutation of Poseidon2's form, width 16
// over KoalaBear, the S-box x^3, with the constants below, each an element below q: the 8 full rounds', the 20
// partial rounds', and the internal layer, which makes element i diag[i] s[i] + off (the sum of all 16). The host
// gives SP1's, read from SP1's own crate at run time: none is written in this repository.
typedef struct {
    card_u32 kind;
    card_u32 full[8][16];
    card_u32 part[20];
    card_u32 diag[16];
    card_u32 off;
} CardPerm;

// Where the witness's operations write their cells (milestone M36; witness.rs, Wr): box b of a column's shape holds the
// places whose bits under `mask` are `val`, entry the sum of the place's runs; column c has the boxes `box` to `box +
// n_boxes` of `boxes`, and the segment of its box b is `segs[seg + b]`, words of 8 bytes, zero before the first
// operation. `bad` is a word set to 1 when something the CPU's witness asserts does not hold. All dev.
typedef struct {
    card_u64 mask, val;
    card_u32 n_runs, pad;
    CardRun runs[4];
} CardWBox;
typedef struct {
    card_u32 box, n_boxes, seg, pad;
} CardWCol;
typedef struct {
    const CardWBox* boxes;
    const CardWCol* cols;
    card_u64* const* segs;
    card_u64* bad;
} CardWriter;

// An operation of the witness (milestone M36; include/card/witness.cuh says of each which fields it reads): `row`, `el`,
// `zcol` and `q` are columns of the writer; `tn` rows of `n` entries, row t at t << n_log, zero from n on; the rest the
// operation's sizes, its inputs and its outputs, all vectors dev.
typedef struct {
    CardWriter w;
    card_u32 row, el, zcol, q[5];
    card_u32 n, n_log, rows, rows_log, t_log, h_log, dh_log, heads, bits, k, n_tab, pad;
    card_u64 tn;
    int64_t eps, bound;
    const int8_t* mat;
    const int32_t *x, *y, *a, *m, *b, *c, *tab;
    const card_u32 *ks, *s, *pw;
    const int64_t* vals;
    int32_t *out, *yout, *yout2;
    int64_t* wide;
    card_u32 *sout, *pout;
    card_u64 *words, *tmp;
    // Milestone M39 (include/card/lwitness.cuh, Llama 3's form of the rotated template): a head's sizes, the bits of
    // RMSNorm's quotient's last cell, which rows and which layout a group of heads takes, where a product's outputs
    // are split in two; the int8 products' padded sizes and their pieces (int8, `pa`) and the pieces' products (`cs`);
    // a matrix's row's bytes; the rotation's tables.
    card_u32 kv_heads, dh, half, hf_log, last, first, layout, split, pieces_a, pieces_b;
    card_u64 m_pad, n_pad, k_pad, ld;
    const int32_t *cos, *sin;
    int8_t* pa;
    int32_t* cs;
} CardWit;

// Milestone M41: the claims' tables of the batching for one column (include/card/batching.cuh says what each entry
// is; card::CUnit, card::CClaim and card::CTab): a unit's first entry in the column, its eq tables in `tabs`, its
// place among the tables; its segment's log less j and lo's coordinates; its first tile and 2^q tiles; its claims and
// its coordinates j and above.
typedef struct {
    card_u64 off, tab, at;
    card_u32 k, m, tile, q, claim, n_claims, coord, pad;
} CardCUnit;
// A claim of a unit, for the weights: its power of lambda, its segment's first entry in the unit, its coordinates.
typedef struct {
    card_u64 p[2];
    card_u32 rel, vars, coord, pad;
} CardCClaim;
// A column's units, tiles, claims and coordinates, the room for eq's tables and the tiles' sums, and the tables and
// weights written (2^j entries of the extension a unit): every pointer dev.
typedef struct {
    card_u32 j, n_units, n_tiles, n_claims;
    const CardCUnit* units;
    const card_u32* tiles;
    const CardCClaim* claims;
    const card_u64* coords;
    card_u64* tabs;
    card_u64* part;
    card_u64* tv;
    card_u64* wv;
} CardCTab;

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

    // The Merkle trees (milestone M36; merkle.rs). A digest is 8 words of 4 bytes. `perm` is the host's.
    // Each of n states of 16 words permuted in place.
    void (*tree_perm)(const CardPerm* perm, card_u32* states, card_u64 n);
    // n leaves of rows, from each row's SHA-256 state of 8 words (sponge.rs, leaf_of_digest).
    void (*tree_rows)(const CardPerm* perm, const card_u32* states, card_u64 n, card_u32* out);
    // n leaves of a folded codeword v of 2 half entries of the extension: those of the pairs (v[j], v[j + half]), j
    // from `from` on (sponge.rs, leaf_of_pair).
    void (*tree_pairs)(const CardPerm* perm, const card_u64* v, card_u64 half, card_u64 from, card_u64 n, card_u32* out);
    // A level: n nodes, node i of the digests 2i and 2i + 1 of `below` (sponge.rs, compress).
    void (*tree_nodes)(const CardPerm* perm, const card_u32* below, card_u64 n, card_u32* out);

    // The witness's operations (milestone M36; crates/tensor/model-prove/src/ops), `a` the host's: the rows of shifts
    // alone, a product with an int8 matrix, LayerNorm, Quantise, the queries', keys' and values' requantisation, the
    // scores, the attention's weights, the weights times the values, the addition to the residual, GELU, the
    // embedding, the head's shift of positions and its logits.
    void (*w_shifts)(const CardWit* a);
    void (*w_linear)(const CardWit* a);
    void (*w_norm)(const CardWit* a);
    void (*w_quantise)(const CardWit* a);
    void (*w_requant)(const CardWit* a);
    void (*w_scores)(const CardWit* a);
    void (*w_weights)(const CardWit* a);
    void (*w_mix)(const CardWit* a);
    void (*w_residual)(const CardWit* a);
    void (*w_gelu)(const CardWit* a);
    void (*w_embed)(const CardWit* a);
    void (*w_shifted)(const CardWit* a);
    void (*w_logits)(const CardWit* a);

    // Milestone M38: n elements of `src` written to `dst` at the class of code `es` (8 the element; 4, 3, 2 and 1 a
    // signed integer of 32 bits, a signed and an unsigned one of 16 and a signed one of 8, standing for x mod g;
    // crates/tensor/model-prove/src/widths.rs). Returns the number of values outside the class, each written as zero:
    // the caller stops the proof if it is not 0. A vector of every function above that takes `es` may be of any code.
    card_u64 (*pack)(void* dst, const card_u64* src, card_u32 es, card_u64 n);
    // Milestone M38: out[x] += coeff times the sum, over the 2^n_o settings o, of eq[o] times the column at the place
    // of (x, o) (CardBind), x below n; `out` holds n entries of the extension (dev); `b` and `boxes` (b->g.n_boxes of
    // them) are the host's.
    void (*bind)(const CardBind* b, const CardBox* boxes, card_u64 n, card_u64* out);
    // Milestone M38: out[y] = the sum, over z below 2^(log - j), of eq[z] col[off + y + z 2^j], y below 2^j: the 2^log
    // entries of a vector of code `es` from entry `off` folded on their variables j and above by the equality table
    // `eq` (commit.rs, batch: a claim's table). All dev; `out` holds 2^j entries of the extension.
    void (*fold_high)(const void* col, card_u32 es, card_u64 off, card_u32 j, card_u32 log, const card_u64* eq,
                      card_u64* out);
    // Milestone M38: g[i] += the sum, over c below ncols, of k[c] cols[c][i], i below n: columns of int8 (R's copy),
    // each k[c] an entry of the extension (commit.rs, open: the combined column). `cols` (dev pointers) and `k` are
    // the host's; g is dev.
    void (*combine_int8)(card_u64* g, const void* const* cols, card_u32 ncols, card_u64 n, const card_u64* k);
    // Milestone M38: R's queried rows by int8 products (engine.rs, `open`). A row of a column of 2^h entries (h at
    // least 1) at a query's point x of the base field is the sum of its entries times eq at (x, x^2, x^4, ...); bit
    // b of an entry's index is variable b. Variable 0 apart, eq over the variables 1 to h - 1 is elo (x) ehi: elo
    // over the variables 1 to lo (2^lo words a query), ehi over the rest (2^(h-1-lo) words a query), both at
    // z_b = x^(2^b). xs: the host's, nq points.
    void (*eq_split)(const card_u64* xs, card_u32 nq, card_u32 h, card_u32 lo, card_u64* elo, card_u64* ehi);
    // The eight signed base-256 digits of n values, n a multiple of 2^log: out[((q * 8 + p) << log) + m] is digit p
    // of v[(q << log) + m], in [-128, 127]; the sum of a value's digits times 256^p is the value modulo g.
    void (*planes)(const card_u64* v, card_u64 n, card_u32 log, void* out);
    // sums[(c * nq + q) * 2 + t] += the sum over the entries i of column c whose bit 0 is t of
    // cols[c][i] elo[q][(i >> 1) mod 2^lo] ehi[q][i >> (lo + 1)], from elo's planes: cols, the host's array of ncols
    // columns of 2^h int8 entries (R's copy), lo at most 16, so that a sum of int8 products stays inside 32 bits.
    void (*rows_int8)(const void* const* cols, card_u32 ncols, card_u32 h, card_u32 lo, card_u32 nq,
                      const void* planes, const card_u64* ehi, card_u64* sums);
    // The same sums over n entries of the class of code `es` at p, placed from `at` in column c (R's side table).
    void (*rows_side)(const void* p, card_u32 es, card_u64 at, card_u64 n, card_u32 c, card_u32 h, card_u32 lo,
                      card_u32 nq, const card_u64* elo, const card_u64* ehi, card_u64* sums);
    // Milestone M38: dst[i] += src[i], i below n, as integers of 64 bits (the uses of a table's rows).
    void (*add_words)(card_u64* dst, const card_u64* src, card_u64 n);

    // Milestone M39: the witness of Llama 3's form of the rotated template (include/card/lwitness.cuh says what each
    // reads and writes), its products by int8 products; and those products alone, for the tests.
    void (*wl_rms)(const CardWit* a);
    void (*wl_linear)(const CardWit* a);
    void (*wl_qkv)(const CardWit* a);
    void (*wl_rotate)(const CardWit* a);
    void (*wl_scores)(const CardWit* a);
    void (*wl_mix)(const CardWit* a);
    void (*wl_quant_at)(const CardWit* a);
    void (*wl_gated)(const CardWit* a);
    void (*wl_embed)(const CardWit* a);
    void (*wl_gemm_test)(const CardWit* a);

    // Milestone M41: the claims' tables of the batching for one column `col` of code `es`, and their weights
    // (CardCTab; include/card/batching.cuh): in place of a fold_high, an eq_table and an add_eq a claim. `a` is the
    // host's; what it points to is dev.
    void (*claim_tables)(const void* col, card_u32 es, const CardCTab* a);
} CardTable;

// The host's build, and the card's.
const CardTable* cardh_table(void);
// The host's table fills each buffer with a pattern when it is made and when it is freed (ffi/host.cpp).
void cardh_poison(uint32_t on);
const CardTable* cardd_table(void);

#ifdef __cplusplus
}
#endif
