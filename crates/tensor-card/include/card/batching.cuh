// The claims' tables of the batching, a column at a time (milestone M41): what the host (ffi/host.cpp) and the card
// (cuda/card.cu) compute at one entry, from this one text. crates/tensor-card/src/engine.rs, `claim_tables`, gives a
// claimed column's units (crates/tensor/model-prove/src/commit.rs, `batch`, folds every claimed column again at each
// of its first J rounds; the engine's pass 1 runs those rounds on these tables instead):
//
// - a claim on a segment of 2^log entries, log at least j: table entry y (y below 2^j) is the sum, over z below
//   2^(log - j), of eq(z) col[off + y + z 2^j], eq at the claim's coordinates j to log - 1; its weight at y is the
//   claim's power of lambda times eq at its coordinates 0 to j - 1, at y;
// - an aligned block of 2^j entries of the column that holds claims on shorter segments: its entries, and at entry y
//   the sum, over its claims whose segment holds y, of each one's power of lambda times eq at its coordinates, at
//   y less the segment's first entry in the block.
//
// eq at k coordinates, entry x, is the product over b of z_b or 1 - z_b as bit b of x is 1 or 0 (poly.rs,
// eq_table). A unit's eq over its coordinates j and above is the product of two tables made first: lo over its first m
// (`tabs` from the unit's `tab`), hi over the others (after lo). A unit's sums are cut into 2^q tiles of 2^(log - j - q)
// values of z each: each tile's 2^j sums (`part`), then the tiles' sums added (`tv`). Every sum is of field elements,
// so its order does not change it: the tables are those of milestone M38's `fold_high` and `add_eq`, word for word.
// tests/batching.rs holds the batching made with them to commit.rs's, words and all. No security claim.
#pragma once

#include "card/passes.cuh"

namespace card {

// A unit of a column's claims' tables (api.h, CardCUnit).
struct CUnit {
    u64 off;    // its first entry in the column
    u64 tab;    // its eq tables in `tabs`, from this entry of the extension: lo (2^m entries), then hi (2^(k - m))
    u64 at;     // its place among the tables: entries 2^j at to 2^j at + 2^j - 1 of tv and wv
    u32 k, m;   // its segment's log less j (0 for a block of short claims); lo's coordinates
    u32 tile, q;  // its first tile in `part`, and 2^q tiles
    u32 claim, n_claims;  // its claims in `claims`
    u32 coord, pad;       // its coordinates j to log - 1 in `coords`, k of them
};

// A claim of a unit, for the weights (api.h, CardCClaim).
struct CClaim {
    u64 p[2];   // its power of lambda, an entry of the extension
    u32 rel;    // the first entry of its segment in its unit (0 for a claim on a segment of 2^j entries or more)
    u32 vars;   // its coordinates for the weights in `coords`: j of a long claim's, every one of a short claim's
    u32 coord, pad;
};

// A column's claims' tables (api.h, CardCTab): every pointer the build's memory.
struct CTab {
    u32 j, n_units, n_tiles, n_claims;
    const CUnit* units;
    const u32* tiles;      // each tile's unit; a unit's tiles follow one another from its `tile`
    const CClaim* claims;
    const u64* coords;     // entries of the extension
    u64* tabs;             // every unit's eq tables
    u64* part;             // n_tiles 2^j sums
    u64* tv;               // the tables, 2^j entries a unit at its `at`
    u64* wv;               // the weights, the same
};

ZK_HD Gl2 ct_coord(const u64* coords, u64 i) { return Gl2{coords[2 * i], coords[2 * i + 1]}; }

// eq at `vars` coordinates from coords[c], entry x.
ZK_HD Gl2 ct_eq(const u64* coords, u64 c, u32 vars, u64 x) {
    Gl2 acc = zk::e_one();
    for (u32 b = 0; b < vars; b++) {
        const Gl2 z = ct_coord(coords, c + b);
        acc = zk::e_mul(acc, ((x >> b) & 1) ? z : zk::e_sub(zk::e_one(), z));
    }
    return acc;
}

// The entries of unit U's two tables: 2^m + 2^(k - m).
ZK_HD u64 ct_tab_len(const CUnit& U) { return (1ull << U.m) + (1ull << (U.k - U.m)); }

// Entry i of unit U's tables: lo's entry i below 2^m, hi's entry i - 2^m from there.
ZK_HD Gl2 ct_tab_entry(const CTab& a, const CUnit& U, u64 i) {
    const u64 lo = 1ull << U.m;
    return i < lo ? ct_eq(a.coords, U.coord, U.m, i) : ct_eq(a.coords, U.coord + U.m, U.k - U.m, i - lo);
}

// eq at unit U's coordinates j and above, entry z: lo's entry z mod 2^m times hi's entry z >> m.
ZK_HD Gl2 ct_eq_high(const CTab& a, const CUnit& U, u64 z) {
    const Gl2* lo = reinterpret_cast<const Gl2*>(a.tabs) + U.tab;
    const Gl2* hi = lo + (1ull << U.m);
    return zk::e_mul(lo[z & ((1ull << U.m) - 1)], hi[z >> U.m]);
}

// The values of z of a tile of unit U: 2^(k - q) from the first.
ZK_HD u64 ct_tile_len(const CUnit& U) { return 1ull << (U.k - U.q); }
ZK_HD u64 ct_tile_first(const CUnit& U, u32 tile) { return (u64)(tile - U.tile) << (U.k - U.q); }

// acc + eq(z) col[off + y + z 2^j]: one term of a table's sum.
ZK_HD Gl2 ct_term(const void* col, u32 es, const CUnit& U, u32 j, u64 y, u64 z, Gl2 e, Gl2 acc) {
    const u64 v = cell(col, es, U.off + y + (z << j));
    return v != 0 ? zk::e_add(acc, zk::e_mul_base(e, v)) : acc;
}

// Table entry y of unit u: the sum of its tiles' sums.
ZK_HD void ct_sum_at(const CTab& a, u64 u, u64 y) {
    const CUnit& U = a.units[u];
    const u64 ny = 1ull << a.j;
    const Gl2* part = reinterpret_cast<const Gl2*>(a.part);
    Gl2 acc = zk::e_zero();
    for (u64 i = 0; i < (1ull << U.q); i++) acc = zk::e_add(acc, part[((u64)U.tile + i) * ny + y]);
    reinterpret_cast<Gl2*>(a.tv)[U.at * ny + y] = acc;
}

// Weight entry y of unit u: the sum, over its claims whose entries hold y, of the claim's power of lambda times eq
// at its coordinates, at y less its first entry.
ZK_HD void ct_weight_at(const CTab& a, u64 u, u64 y) {
    const CUnit& U = a.units[u];
    Gl2 acc = zk::e_zero();
    for (u32 c = U.claim; c < U.claim + U.n_claims; c++) {
        const CClaim& C = a.claims[c];
        if (y < C.rel || y - C.rel >= (1ull << C.vars)) continue;
        acc = zk::e_add(acc, zk::e_mul(Gl2{C.p[0], C.p[1]}, ct_eq(a.coords, C.coord, C.vars, y - C.rel)));
    }
    reinterpret_cast<Gl2*>(a.wv)[U.at * (1ull << a.j) + y] = acc;
}

}  // namespace card
