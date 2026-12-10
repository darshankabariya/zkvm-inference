#!/usr/bin/env python3
"""Roadmap items 14 and 15, the plan: GPT-2 124M's full request of 512 + 512 tokens with build B, on the laptop's
CPU and then on one L40S and one H200, with the lookup arguments in the form of one tree each (Q35;
plan/ROADMAP.md, items 14 and 15; docs/07-stage4-build-b.md, section 12).

Run: python3 -I model/item14_plan.py [--check]

What is derived, in this order, from model/stage4_b.py's counts (the request cut into boxes) and the records:

1. What the prover holds. The cells, two bytes each; SHA-256's state of every row while the columns are encoded;
   the Merkle trees of the request and of the weights; a column's codeword in and out; and, while a lookup
   argument runs, its leaves at model/stage4_b.py's allowance a lookup (BYTES["piece_live"], an assumption the
   note made for the card). The codeword itself is never held: columns are encoded and hashed one batch at a
   time, and encoded again for the opening (the note, section 2).
2. The piece: the largest power of two of lookups an argument may take, on each machine. The proof declares its
   piece, from 2^MIN_PIECE to the note's 2^28, and the verifier lays the arguments out from it, so that one guest
   program verifies the proofs of every machine. The laptop takes the largest piece whose largest phase it holds
   beside model/stage4_b.py's reserve, its memory being what M15's run after Q35 read (`sysctl -n hw.memsize`,
   measured); a card takes 2^28, which model/stage4_b.py shows each card holds beside the cells (the note,
   section 3, "Lookup arguments and pieces").
3. The verifier's gas at each machine's piece, in the form of one tree an argument (projected; model/stage4_b.py's
   pipeline with its PIECE_LOG set to the piece), and SP1's own part of a request at M12's rate.
4. The laptop's time for the full request (projected): each phase of the prover's run at 1,024 positions in M15's
   record after Q35 (measured), times what the full request has over the slice of the count that phase grows with
   (columns for the commitment and the opening, leaves for the lookup argument, cells for the rest). It assumes
   that each phase grows with that count alone, on the same laptop and threads.
5. The GPU-hours of each card run (projected): the hours M16's machine of that card was held for its run (derived
   from M16's record: the set-up, the builds, the bench and SP1's smallest proof), plus the laptop's projected time
   for the full request as an allowance for proving it there (an assumption: a card's machine proves it no slower
   than the laptop's CPU alone), times ATTEMPTS (an assumption); set against the cap of items 14 and 15.
6. The shift of Quantise (derived from SPEC-0003's bounds, as model/m1_products.py works them out for every
   header, here for GPT-2 124M's sizes): the largest shift each Quantise of a block can need for any valid file of
   those sizes, whatever its gains, biases and tables, against the largest the block's design takes
   (crates/tensor/full/src/block.rs, S_MAX) and SPEC-0003's cap, SHIFT_CAP. If the design's is below what a file
   can need, or not below the cap, the script fails.

Grades: the laptop's memory and M15's and M16's times are measured; the counts are derived; the gas, the times
and the GPU-hours are projected. No security claim. Only GPT-2 124M is planned here (the maintainer's decision of
8 Dec 2026): nothing of Gemma 3 270M is built, rented for or measured in items 14 and 15. No figure here compares
the speed of two provers.
"""
import importlib.util
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
NOTE = os.path.join(ROOT, "docs", "07-stage4-build-b.md")
ROADMAP = os.path.join(ROOT, "plan", "ROADMAP.md")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


B = load("stage4_b")
C16 = load("m16_cards")
V, M15, M13 = B.V, B.M15, B.M13
MODEL = "gpt2"

PIECES = (28, 27, 26, 25)          # the pieces tried, largest first; 2^28 is the note's (section 3)
MIN_PIECE = 20                     # the smallest piece the proof may declare
TREE_NODE = 32                     # bytes of a node of a Merkle tree: a digest
EXT = B.FIELD[B.CHOICE]["ext"]     # bytes of an element of the extension
BASE = B.FIELD[B.CHOICE]["bytes"]  # bytes of an element of the field
ATTEMPTS = 3                       # an assumption: a card run may need three starts (M16 needed two on the L40S)
CAP_GPU_HOURS = 10                 # items 14 and 15 together (the maintainer, 8 Dec 2026)
LOCAL_HOURS = 4                    # a local run longer than this needs the maintainer's decision
T = 1024                           # the slice's size whose phase times scale
BLOCK_RS = os.path.join(ROOT, "crates", "tensor", "full", "src", "block.rs")


def laptop(rec):
    """The laptop's memory and CPUs, as the record's machine section read them (measured)."""
    m = rec["machine"]
    return int(m["sysctl -n hw.memsize"]), int(m["sysctl -n hw.ncpu"]), m["sysctl -n machdep.cpu.brand_string"]


def current():
    """M14's units; the record after Q35, held to those before it; and the slice's units on M14's (as
    model/stage4_b.py's main() derives them)."""
    runs, programs = V.parse(V.DEFAULT_RECORD)
    V.check(runs, programs, V.DEFAULT_RECORD)
    u = V.unit_costs(runs)
    rec = M15.parse(M15.DEFAULT_RECORD)
    M15.check(rec, M15.DEFAULT_RECORD)
    q34 = M15.parse(M15.RERUN_RECORD)
    M15.check(q34, M15.RERUN_RECORD)
    last = M15.after_review(M15.COUNTS_RECORD, rec, q34)
    now = M15.after_q35(M15.Q35_RECORD, last, q34)
    return u, now, B.m15_units(u, M15.units(now))


def with_piece(piece_log, fn):
    """fn() with model/stage4_b.py's piece set to 2^piece_log lookups, then set back."""
    before = B.PIECE_LOG
    B.PIECE_LOG = piece_log
    try:
        return fn()
    finally:
        B.PIECE_LOG = before


def at_piece(piece_log, u15, now):
    """The plan of GPT-2 124M with that piece; its lookup arguments; the verifier's gas in the form of one tree
    an argument (projected) and the proof's bytes."""
    def run():
        pl = B.plan(MODEL)
        again, _, nbytes, _ = B.rederive(u15, pl, B.slice_ratios(u15, now), B.lookup_fit(u15, now), "one")
        return pl, sum(again.values()), nbytes
    pl, gas, nbytes = with_piece(piece_log, run)
    args = [(blocks * a, leaves) for blocks, _, a, leaves in pl["pieces"]]
    return {"plan": pl, "gas": gas, "bytes": nbytes, "arguments": sum(n for n, _ in args),
            "largest": max(leaves for _, leaves in args),
            "padded": sum(n * (1 << V.log2_ceil(leaves)) for n, leaves in args)}


def holds(cells, piece):
    """Bytes the prover holds in each phase of a full request, with lookup arguments of at most `piece`
    leaves (derived; the allowance of a lookup is model/stage4_b.py's assumption)."""
    c, w = B.committed(cells), B.committed(B.plan(MODEL)["weights"])
    trace = cells * B.DIGITS["cell"]
    tree, wtree = 2 * c["rows"] * TREE_NODE, 2 * w["rows"] * TREE_NODE
    column = 2 * c["rows"] * BASE                      # a column's codeword, and the next one encoded
    phases = {
        "the commitment of the request": trace + c["rows"] * B.BYTES["state_row"] + tree + column,
        "a lookup argument": trace + tree + wtree + (1 << V.log2_ceil(piece)) * B.BYTES["piece_live"],
        "the opening of the request": trace + tree + wtree + column + 2 * c["rows"] * EXT,
    }
    return phases, {"trace": trace, "tree": tree, "wtree": wtree, "column": column, "rows": c["rows"],
                    "columns": c["columns"], "codeword": c["codeword"], "wcolumns": w["columns"]}


def laptop_seconds(now, full, cells):
    """The laptop's seconds for the full request, phase by phase (projected; see the module's point 4)."""
    s = now["sizes"][T]
    ph = M15.phase_seconds(now, T)
    c, w = B.committed(cells), B.committed(B.plan(MODEL)["weights"])
    slice_cells = s["request_used"]
    by = {
        "witness": (float(now["prove"][T]["witness_s"]), cells / slice_cells, "cells"),
        "commitment of the request": (ph["commitment of the request"], c["columns"] / s["request_cols"],
                                      "columns"),
        "lookup argument": (ph["lookup argument"], full["padded"] / (1 << V.log2_ceil(s["lookups"] + s["table_rows"])),
                            "leaves, each argument padded to a power of two"),
        "zero-check": (ph["zero-check"], cells / slice_cells, "cells"),
        "matrix product": (ph["matrix product"], B.plan(MODEL)["weights"] / s["weights_used"], "weights"),
        "batching": (ph["batching"], cells / slice_cells, "cells"),
        "opening of the request": (ph["opening of the request"], c["columns"] / s["request_cols"], "columns"),
        "opening of R": (ph["opening of R"], w["columns"] * (1 << w["h"]) / (1 << s["weights_n"]),
                         "elements of the weights' columns"),
    }
    once = (float(now["prove"][T]["commit_R_s"]), w["columns"] * (1 << w["h"]) / (1 << s["weights_n"]))
    return {k: (sec, ratio, sec * ratio, what) for k, (sec, ratio, what) in by.items()}, once


def card_runs(prove_seconds):
    """[(card, the hours M16's machine of that card was held for the run that was used, the projected hours of
    a run of item 14 or 15 with `prove_seconds` of proving, the GPU-hours with its attempts)]."""
    held = {}
    for card, seconds, run in C16.machines(C16.DEFAULT_RECORD):
        if run != "none":                                   # a machine whose run was used (`card1`, `card2`)
            word = [w for w in C16.CARD_WORDS if w in card]
            if len(word) != 1 or word[0] in held:
                sys.exit(f"{C16.DEFAULT_RECORD}: a MACHINE line of no card or a second of one: {card}")
            held[word[0]] = seconds / 3600
    if sorted(held) != ["H200", "L40S"]:
        sys.exit(f"{C16.DEFAULT_RECORD}: one used run of each card is expected, got {sorted(held)}")
    run = {card: held[card] + prove_seconds / 3600 for card in held}
    return [(card, held[card], run[card], run[card] * ATTEMPTS) for card in ("L40S", "H200")]


def quantise_shifts(d, f):
    """The largest shift each Quantise of a block can need, for any valid file with `d` and `f` (derived): the bit
    length of the largest magnitude of its input, less its bits of A(n) (SPEC-0003, sections 3 and 4.4). A
    LayerNorm's output: |n[j]| at most isqrt(d * 2^28) + 1 (model/m1_products.py says why), times a gain, shifted
    by 8, plus a bias, both any int32. The mix of product 3: a row's weights sum to at most 2^16, and a value is at
    most V_MAX. GELU's output: an entry of its table, any int32, or g * 2^6 with g within GELU_IN_MAX."""
    m = B.M1
    bits = lambda n: m.act_bound(n).bit_length()
    ln = m.rshr_mag((math.isqrt(d << 28) + 1) * m.I32_MAG, 8) + m.I32_MAG
    mix = m.P_ROW_SUM * m.V_MAX
    gelu = max(m.I32_MAG, m.GELU_IN_MAX << 6)
    return {"LayerNorm": max(0, ln.bit_length() - bits(d)), "mix": max(0, mix.bit_length() - bits(d)),
            "GELU": max(0, gelu.bit_length() - bits(f))}


def design_shift():
    """The largest shift of Quantise the block's design takes: S_MAX of crates/tensor/full/src/block.rs."""
    with open(BLOCK_RS, encoding="utf-8") as f:
        found = re.findall(r"^pub const S_MAX: u64 = (\d+);$", f.read(), re.M)
    if len(found) != 1:
        sys.exit(f"{BLOCK_RS}: no single S_MAX")
    return int(found[0])


def main(argv):
    check = argv == ["--check"]
    if argv and not check:
        sys.exit("usage: python3 -I model/item14_plan.py [--check]")
    quotes = []

    def q(text):
        quotes.append(text)
        return text

    u, now, u15 = current()
    memory, cpus, brand = laptop(now)
    print(f"== the laptop (measured, research/runs/M15-q35-rerun.md, its machine): {brand}, {cpus} CPUs, "
          f"{q(f'{memory:,d}')} bytes of memory ({q(f'{memory / 1e9:.1f} GB')})")

    base = at_piece(B.PIECE_LOG, u15, now)
    if B.PIECE_LOG != PIECES[0] or round(base["gas"]) != 105_341_437:
        sys.exit("model/stage4_b.py's piece or its gas for GPT-2 124M is not the one this plan starts from")
    pl = base["plan"]
    cells = B.totals(pl)[0]
    phases, sizes = holds(cells, 1 << PIECES[0])
    print(f"== 1. what the prover holds for GPT-2 124M's full request (derived)")
    print(f"   {q(f'{cells:,d}')} cells in {q(f'{sizes['columns']} columns')} of 2^{B.HEIGHT_LOG}; the codeword "
          f"{q(f'{sizes['codeword'] / 1e9:.1f} GB')}, never held: each column is encoded, hashed into its rows and "
          f"dropped, and encoded again for the opening")
    print(f"   the cells, {B.DIGITS['cell']} bytes each, {q(f'{sizes['trace'] / 1e9:.2f} GB')}; SHA-256's state of the "
          f"{sizes['rows']:,d} rows at {B.BYTES['state_row']} bytes, {q(f'{sizes['rows'] * B.BYTES['state_row'] / 1e9:.2f} GB')}; "
          f"the request's Merkle tree {q(f'{sizes['tree'] / 1e9:.2f} GB')}; the weights' "
          f"({sizes['wcolumns']} columns) {sizes['wtree'] / 1e9:.2f} GB; a column's codeword in and out "
          f"{sizes['column'] / 1e9:.2f} GB")
    slice_peak = float(now["prove"][T]["peak_rss_MB"]) * 1e6
    footprint = now["rusage"][T]["peak memory footprint"]
    slice_cells = 1 << now["sizes"][T]["request_n"]
    per_cell = footprint / slice_cells
    print(f"   the slice at {T:,d} positions, after Q35 (measured, its record): {slice_peak / 1e9:.2f} GB resident at "
          f"its peak, a footprint of {q(f'{footprint / 1e9:.2f} GB')}, for 2^{now['sizes'][T]['request_n']} cells and "
          f"as many leaves; its prover holds the whole proof at once, {per_cell:.0f} bytes a cell. At those bytes a "
          f"full request would hold {q(f'{per_cell * sizes['columns'] * (1 << B.HEIGHT_LOG) / 1e9:,.0f} GB')}")
    reserve = B.BYTES["reserve"]
    print(f"   the laptop holds {memory / 1e9:.1f} GB less model/stage4_b.py's reserve of {reserve / 1e9:.0f} GB: "
          f"{q(f'{(memory - reserve) / 1e9:.1f} GB')} for the prover")

    print("== 2. the piece of a lookup argument on each machine, and what each phase holds with it (derived; the "
          f"allowance of {B.BYTES['piece_live']} bytes a lookup is an assumption)")
    fits = []
    for k in PIECES:
        r = at_piece(k, u15, now)
        ph, _ = holds(cells, 1 << k)
        peak = max(ph.values())
        ok = peak + reserve <= memory
        fits += [k] if ok else []
        print(f"   2^{k} lookups an argument: {r['arguments']} arguments, the largest of {r['largest']:,d} leaves; "
              + "; ".join(f"{name} {v / 1e9:.2f} GB" for name, v in ph.items())
              + f"; the largest {peak / 1e9:.2f} GB: {'fits' if ok else 'does not fit'} the laptop")
    if not fits:
        sys.exit("no piece tried fits the laptop: the prover must hold less than this plan says")
    piece = fits[0]
    chosen = at_piece(piece, u15, now)
    ph, _ = holds(cells, 1 << piece)
    print(f"   the laptop: {q(f'2^{piece} lookups')} an argument, the largest it holds: "
          f"{q(f'{chosen['arguments']} arguments')}; the prover's largest phase holds "
          f"{q(f'{max(ph.values()) / 1e9:.1f} GB')} of the {(memory - reserve) / 1e9:.1f} GB")
    for card in B.CARDS:
        m = B.memory(card, cells)
        if m["piece"] + m["trace"] + reserve > B.CARDS[card]["memory"]:
            sys.exit(f"the {card} does not hold a lookup argument of 2^{PIECES[0]} lookups beside the cells")
        print(f"   the {card}, {B.CARDS[card]['memory'] / 1e9:.0f} GB: 2^{PIECES[0]} lookups an argument, "
              f"{base['arguments']} arguments; an argument holds {m['piece'] / 1e9:.1f} GB beside the cells' "
              f"{m['trace'] / 1e9:.1f} GB (model/stage4_b.py)")

    print("== 3. the verifier's gas at each machine's piece, one tree an argument (projected; model/stage4_b.py's "
          "pipeline)")
    machine3 = M13.machine3()
    rate = machine3[MODEL][0]
    small = B.smallest_proof()
    for label, r in ((f"a card's proof, 2^{PIECES[0]}", base), (f"the laptop's proof, 2^{piece}", chosen)):
        print(f"   {label}: {r['gas']:,.0f} PGU = {V.sci(r['gas'])}, {r['gas'] / V.BANDS[0]:.2f} of D-024's line; "
              f"the proof read by the guest {r['bytes'] / 1e6:.2f} MB; SP1's own part {small + r['gas'] * rate:.2f} s "
              f"at M12's rate")
    q(V.sci(chosen["gas"]))
    q(f"{chosen['gas'] / V.BANDS[0]:.2f} of D-024's line")
    q(f"{chosen['gas'] / base['gas']:.2f} times")
    q(f"{chosen['bytes'] / 1e6:.2f} MB")
    print(f"   the laptop's proof takes {chosen['gas'] / base['gas']:.2f} times a card's gas: each argument has its "
          "own layers, rounds and fixed part")

    print("== 4. the laptop's time for the full request (projected: each phase of M15's run after Q35 at 1,024 "
          "positions, measured, times the full request's count over the slice's)")
    sec, once = laptop_seconds(now, chosen, cells)
    for name, (was, ratio, s, what) in sec.items():
        print(f"   {name:<26} {was:8.3f} s x {ratio:9.2f} ({what}) = {s:8.1f} s")
    total = sum(s for _, _, s, _ in sec.values())
    print(f"   in all {q(f'{total / 60:.0f} minutes')} a request; the weights' commitment, once per model, "
          f"{once[0]:.3f} s x {once[1]:.0f} = {once[0] * once[1]:.0f} s; under the {LOCAL_HOURS} hours a local run "
          f"may take without the maintainer's decision: {'yes' if total < LOCAL_HOURS * 3600 else 'NO'}")

    print(f"== 5. the GPU-hours of the card runs (projected; the allowance for proving and ATTEMPTS {ATTEMPTS} are "
          "assumptions)")
    runs = card_runs(total)
    for card, held, run, hours in runs:
        print(f"   {card}: M16's machine was held {held:.3f} hours for its run (derived from M16's record); with the "
              f"laptop's {total / 3600:.2f} hours for the proof, {run:.2f} hours a run, "
              f"{q(f'{hours:.2f} GPU-hours')} with {ATTEMPTS} attempts")
    expected = sum(h for _, _, _, h in runs)
    print(f"   in all {q(f'{expected:.1f} GPU-hours')} of the cap of {CAP_GPU_HOURS}")
    if expected > CAP_GPU_HOURS:
        sys.exit("the card runs expected take more than the cap")

    shifts, design = quantise_shifts(B.M1.D, B.M1.F), design_shift()
    top = max(shifts.values())
    print(f"== 6. the shift of Quantise for GPT-2 124M's sizes (derived from SPEC-0003's bounds), for any valid file")
    print(f"   {q(f'{shifts['LayerNorm']} after a LayerNorm')}, whose gains and biases may be any int32; "
          f"{q(f'{shifts['mix']} for the mix of product 3')}; {q(f'{shifts['GELU']} for GELU\'s output')}; so "
          f"{q(f'a row needs at most {top}')}")
    print(f"   the block's design takes {q(f'shifts up to {design}')} (crates/tensor/full/src/block.rs, S_MAX), below "
          f"SPEC-0003's cap of {B.M1.SHIFT_CAP}: the cap never acts")
    if not top <= design < B.M1.SHIFT_CAP:
        sys.exit("the block's design does not take every shift a valid file of GPT-2 124M can need, or takes the cap")

    if check:
        with open(NOTE, encoding="utf-8") as f:
            note = " ".join(f.read().split())
        missing = [x for x in quotes if x not in note]
        if missing:
            sys.exit("ITEM14-PLAN-CHECK FAILED: not in docs/07-stage4-build-b.md: " + "; ".join(missing))
        print(f"ITEM14-PLAN-OK: the {len(quotes)} figures stand in docs/07-stage4-build-b.md")
    return {"piece": piece, "chosen": chosen, "base": base, "phases": ph, "seconds": total, "gpu_hours": expected,
            "memory": memory, "quotes": quotes, "shifts": shifts, "design_shift": design}


if __name__ == "__main__":
    main(sys.argv[1:])
