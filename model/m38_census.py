#!/usr/bin/env python3
"""Milestone M38, before any card runs it: what a card holds at once when build B's prover keeps every cell at its
class by form (crates/tensor-card, `Memory`), from the census of `tensor model-memory-form` (crates/tensor-host,
src/memory.rs) in the log of scripts/m38-census.sh, which research/runs/M38-census.md holds.

Run: python3 -I model/m38_census.py [LOG]        LOG: default research/runs/M38-census.md

1. The check. The census of GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22, every block held, the trees and
   the witness the card's table's (the log's section 1), against the engine's own count of its buffers in the host's
   build of the card's passes for the same request and way (section 2, measured). The census's peak must be within
   MARGIN of the count's, a margin stated on 18 Dec 2026 before the count was measured; the script refuses the log
   otherwise. Each phase is set beside its scope of the count, without a margin. M36's way, measured in the same run,
   is set beside M38's.
2. The four models' requests of 512 + 512 tokens at a piece of 2^28 (section 3): each one's cells at their classes,
   the bytes a cell, R's int8 copy and side table, the engine's peak and the phase that holds it. Then the card's
   peak two ways: the engine's plus what the process holds on the card beyond the engine's buffers (SP1's server not
   beside the prover: its proof made after the engine's buffers are given back, or on another card), and that plus
   SP1's server beside it, each from the records (below), set against LIMIT and against LINE, a tenth below it.
3. Llama 3.1 8B: for each line and each way, if its card's peak with every block held is above the line, the most
   blocks held (of those the log counts) whose peak is under it.
4. The setting N (M38's second part): the census of GPT-2 124M's request of 16 + 16 tokens with 2 blocks held (the
   log's section 4) against the engine's own count of that way (section 2), within the same MARGIN, stated on 18 Dec
   2026 before that count was measured.

The card's other users, derived from measured figures of the records, each taken at the largest the records give:
- the process's own beyond the engine's buffers: in M32's three full requests of 512 + 512 tokens on one H200
  (research/runs/M32-h200.md, model/m32_h200.py), whose samples hold the tensor proof alone, the highest memory
  nvidia-smi gave less the engine's peak; the most of the three, assumed for every model;
- SP1's server: in each of M36's two sessions of GPT-2 124M (research/runs/M36-h200.md, model/m36_h200.py), whose
  samples hold the engine's memory and that of SP1's GPU server together, the highest memory nvidia-smi gave less
  the engine's peak and less GPT-2 124M's own of M32; the larger of the two sessions (they differ: the records do not
  say at which moment each highest sample fell), measured beside GPT-2 124M's guest and assumed at each model's.

LIMIT (140,000 MiB of the H200's 143,771 MiB as nvidia-smi gave it in research/runs/M36-h200.md) and LINE (a tenth
below LIMIT) are the plan's lines, assumed: no card has run out of memory at either.

Grades (README.md): the census's lines are derived (by `tensor model-memory-form`, from the statement: no witness, no
weights); a setting of N blocks is GPT-2 124M's as the engine holds it since M38's second part, and projected for
Llama 3.1 8B, whose blocks the card does not make again; the engine's own count, the records' samples and peaks are
measured; every sum, ratio and peak of the card here is derived, and projected where it holds a setting of N blocks. No security claim. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2
and Llama 3.1 Community License Agreements; whoever runs scripts/m10-setup.sh or scripts/m30-setup.sh is bound by them.
"""
import functools
import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M38-census.md")
MB = 10**6
MIB = 2**20
MARGIN = 0.05                     # the census's peak against the engine's own count, stated before it was measured
LIMIT = 140_000 * MIB             # bytes: the plan's line on an H200 (assumed)
LINE = LIMIT * 9 // 10            # bytes: a tenth below it (assumed)
M38_WAY = "the card's layout, count, trees and witness, the memory of M38"
M36_WAY = "the card's layout, count, trees and witness"
N_WAY = "the card's layout, count, trees and witness, the memory of M38 with 2 blocks held"
# The census's phases, and the scopes of the engine's count that hold each (crates/tensor-card/src/profile.rs).
GROUPS = [
    (["witness"], ["witness"]),
    (["commitment"], ["commitment"]),
    (["arguments"], ["trees' leaves", "lookup arguments"]),
    (["zero_checks"], ["zero-checks"]),
    (["products"], ["products"]),
    (["batching_request", "batching_R"], ["batching"]),
    (["opening_request", "opening_R"], ["openings"]),
]
SCOPES = {
    "witness": ["witness"],
    "commitment": ["commitment"],
    "arguments": ["trees' leaves", "lookup arguments"],
    "zero_checks": ["zero-checks"],
    "products": ["products"],
    "batching_request": ["batching"],
    "batching_R": ["batching"],
    "opening_request": ["openings"],
    "opening_R": ["openings"],
}
MODELS = [  # (section 3's part, the model)
    ("GPT-2 124M, every block", "GPT-2 124M"),
    ("Gemma 3 270M, every block", "Gemma 3 270M"),
    ("Llama 3.2 1B, every block", "Llama 3.2 1B"),
    ("Llama 3.1 8B, every block", "Llama 3.1 8B"),
]


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def refuse(path, why):
    sys.exit(f"{path}: {why}")


def words(line):
    """The key=value words of a RESULT line."""
    return dict(w.split("=", 1) for w in line.split()[2:] if "=" in w)


def parse(path):
    """{section: {part: [lines]}} of the log, the part '' before a section's first ### heading."""
    out, sec, part = {}, None, ""
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = re.match(r"^## (\d+)\. ", line)
            if m:
                sec, part = int(m.group(1)), ""
                out[sec] = {"": []}
                continue
            m = re.match(r"^### (.+)$", line)
            if m and sec is not None:
                part = m.group(1).strip()
                out[sec][part] = []
                continue
            if sec is not None:
                out[sec][part].append(line)
    for k in (1, 2, 3, 4):
        if k not in out:
            refuse(path, f"no section '## {k}.'")
    return out


def census(path, lines, where):
    """The census of one run: its phases, its census line and its peak line."""
    rows = [(l.split()[1], words(l)) for l in lines if l.startswith("RESULT form_")]
    phases = {w["phase"]: int(w["bytes"]) for k, w in rows if k == "form_phase"}
    cen = [w for k, w in rows if k == "form_census"]
    peak = [w for k, w in rows if k == "form_peak"]
    cells = {w["class"]: w for k, w in rows if k == "form_cells"}
    if len(cen) != 1 or len(peak) != 1 or set(phases) != set(SCOPES) or len(cells) != 5:
        refuse(path, f"{where}: not one census with its nine phases and five classes")
    top = max(phases.items(), key=lambda x: x[1])
    if (int(peak[0]["bytes"]), peak[0]["phase"]) != (top[1], top[0]):
        refuse(path, f"{where}: the peak line is not the highest phase")
    if sum(int(c["bytes"]) for c in cells.values()) != int(cen[0]["cells_bytes"]):
        refuse(path, f"{where}: the classes' bytes do not sum to the cells'")
    return {"phases": phases, "census": cen[0], "peak": top[1], "phase": top[0], "cells": cells}


def count(path, lines):
    """{way: (peak, {scope: bytes})} of the engine's own count (section 2)."""
    out = {}
    for l in lines:
        m = re.match(r"^BUFS_PEAK (\d+) (.+)$", l)
        if m:
            out.setdefault(m.group(2), [None, {}])[0] = int(m.group(1))
        m = re.match(r"^BUFS_SCOPE (\d+) ([^:]+): (.+)$", l)
        if m:
            out.setdefault(m.group(3), [None, {}])[1][m.group(2)] = int(m.group(1))
    if not any(l.startswith("test result: ok. 1 passed") for l in lines):
        refuse(path, "section 2: the engine's count did not pass")
    for way in (M36_WAY, M38_WAY, N_WAY):
        if way not in out or out[way][0] is None or not out[way][1]:
            refuse(path, f"section 2: no count of the way '{way}'")
    return {k: tuple(v) for k, v in out.items()}


@functools.lru_cache(maxsize=None)
def others():
    """The card's memory beyond the engine's buffers, from M32's and M36's records (bytes): the process's own, and
    SP1's server beside the prover, each the largest the records give."""
    m32, m36 = load("m32_h200"), load("m36_h200")
    f, h = m32.figures(), m36.h200()
    own = {}
    for key, title in m32.MODELS:
        top = [v[2] for n, v in f["samples"].items()
               if n.startswith(f"The full request, {title}") and "M27's build" not in n]
        if len(top) != 1:
            sys.exit(f"model/m32_h200.py: not one window of samples of {title}'s full request")
        own[title] = top[0] * MIB - int(f["models"][key]["prove"]["card_peak_MB"]) * MB
    process_of = max(own, key=own.get)
    sp1 = {way: h["peaks"][way] * MIB - h[way]["peak"] * MB - own["GPT-2 124M"] for way in ("on", "off")}
    sp1_of = max(sp1, key=sp1.get)
    return {"own": own, "process": own[process_of], "process_of": process_of, "sp1_ways": sp1,
            "sp1": sp1[sp1_of], "sp1_of": sp1_of,
            "m36_top": {w: h["peaks"][w] * MIB for w in ("on", "off")},
            "m36_peak": {w: h[w]["peak"] * MB for w in ("on", "off")}}


def check(path, rec):
    """Section 1 against section 2: the census's peak within MARGIN of the engine's own count; each phase beside the
    scopes of the count that hold it."""
    c = census(path, rec[1][""], "section 1")
    if (c["census"]["T"], c["census"]["R"], c["census"]["piece"], c["census"]["setting"]) != ("32", "16", "22", "all"):
        refuse(path, "section 1: not GPT-2's request of 16 + 16 tokens at 2^22, every block")
    if (c["census"]["witness"], c["census"]["trees"]) != ("card", "card"):
        refuse(path, "section 1: not the way the count measures (the trees and the witness the table's)")
    n = count(path, rec[2][""])
    peak, scopes = n[M38_WAY]
    ratio = c["peak"] / peak
    if abs(ratio - 1) > MARGIN:
        refuse(path, f"section 1: the census's peak {c['peak']:,d} B is {ratio:.4f} of the count's {peak:,d} B, "
                     f"outside {MARGIN:.0%}")
    groups, far = [], 0.0
    for phases, names in GROUPS:
        mine = max(c["phases"][p] for p in phases)
        theirs = max(scopes.get(k, 0) for k in names)
        if theirs == 0:
            refuse(path, f"section 2: no scope {' or '.join(names)} in the count of M38's way")
        if phases != ["witness"]:
            far = max(far, abs(mine / theirs - 1))
        groups.append((phases, names, mine, theirs))
    c2 = census(path, rec[4][""], "section 4")
    if (c2["census"]["T"], c2["census"]["R"], c2["census"]["piece"], c2["census"]["setting"]) != ("32", "16", "22", "2"):
        refuse(path, "section 4: not GPT-2's request of 16 + 16 tokens at 2^22, 2 blocks held")
    if (c2["census"]["witness"], c2["census"]["trees"]) != ("card", "card"):
        refuse(path, "section 4: not the way the count measures (the trees and the witness the table's)")
    ratio2 = c2["peak"] / n[N_WAY][0]
    if abs(ratio2 - 1) > MARGIN:
        refuse(path, f"section 4: the census's peak {c2['peak']:,d} B is {ratio2:.4f} of the count's {n[N_WAY][0]:,d} B, "
                     f"outside {MARGIN:.0%}")
    return {"census": c, "count": n, "ratio": ratio, "groups": groups, "far": far,
            "m36": n[M36_WAY][0], "m38": peak, "n_census": c2, "n_count": n[N_WAY][0], "n_ratio": ratio2}


def models(path, rec):
    """Section 3's runs: {part: census}."""
    out = {}
    for part, lines in rec[3].items():
        if part:
            out[part] = census(path, lines, f"section 3, {part}")
    for part, _ in MODELS:
        if part not in out:
            refuse(path, f"section 3: no part '{part}'")
        c = out[part]["census"]
        if (c["T"], c["R"], c["piece"], c["setting"]) != ("1024", "512", "28", "all"):
            refuse(path, f"section 3, {part}: not 512 + 512 tokens at 2^28, every block")
    return out


def blocks_held(runs, model, add):
    """{N: the card's peak} of the runs of `model` with N blocks held, every block counted as its number."""
    out = {}
    for part, r in runs.items():
        m = re.match(rf"^{re.escape(model)}, (\d+) blocks$", part)
        if m:
            out[int(m.group(1))] = r["peak"] + add
        elif part == f"{model}, every block":
            out[int(r["census"]["blocks"])] = r["peak"] + add
    return out


def figures(path=DEFAULT_RECORD):
    """Every figure, once the record's lines hold together; the record refused otherwise."""
    rec = parse(path)
    k = check(path, rec)
    runs = models(path, rec)
    o = others()
    cards = {}
    for part, model in MODELS:
        e = runs[part]["peak"]
        cards[model] = {"engine": e, "alone": e + o["process"], "beside": e + o["process"] + o["sp1"]}
    big = "Llama 3.1 8B"
    every = int(runs[f"{big}, every block"]["census"]["blocks"])
    fewer = {}
    for way, add in (("alone", o["process"]), ("beside", o["process"] + o["sp1"])):
        held = blocks_held(runs, big, add)
        for name, line in (("line", LINE), ("limit", LIMIT)):
            under = [n for n, b in held.items() if b <= line]
            fewer[(way, name)] = {"every": held[every], "most": max(under) if under else None, "held": held}
    return {"path": path, "check": k, "runs": runs, "others": o, "cards": cards, "every": every, "fewer": fewer}


def gb(b):
    return f"{b / 1e9:,.1f} GB"


def where(b):
    """A card's peak against the two lines."""
    if b <= LINE:
        return f"{b / LIMIT:.3f} of the limit, under the line"
    if b <= LIMIT:
        return f"{b / LIMIT:.3f} of the limit, above the line, under the limit"
    return f"{b / LIMIT:.3f} of the limit, ABOVE both lines"


def report(f):
    k, runs, o = f["check"], f["runs"], f["others"]
    c = k["census"]
    print("== 1. The census held to the engine's own count: GPT-2 124M, 16 + 16 tokens, a piece of 2^22, every block, "
          "the trees and the witness the table's (the census derived; the count measured on the laptop's host build)")
    print(f"  the engine's peak: census {c['peak']:,d} B ({c['phase']}), count {k['m38']:,d} B: {k['ratio']:.5f} "
          f"(within {MARGIN:.0%}: yes)")
    for phases, names, mine, theirs in k["groups"]:
        print(f"  {' and '.join(phases)}: census {mine:,d} B; the count's {' and '.join(names)} {theirs:,d} B; "
              f"{mine / theirs:.5f}")
    print(f"  every phase but the witness within {k['far']:.3%} of the count's scopes; the witness: the census leaves "
          "out the buffers of the table's witness itself (GPT-2 124M's weights and activations as it makes the cells)")
    print(f"  M36's way on the same request: {k['m36']:,d} B (measured); M38's holds {k['m38'] / k['m36']:.3f} of it "
          "(derived)")
    print(f"  the cells: {int(c['census']['cells_bytes']):,d} B, {float(c['census']['bytes_a_cell']):.4f} B a cell")
    c2 = k["n_census"]
    going = int(c2["census"]["going_blocks"])
    print(f"  2 blocks held (M38's second part): census {c2['peak']:,d} B ({c2['phase']}), count {k['n_count']:,d} B: "
          f"{k['n_ratio']:.5f} (within {MARGIN:.0%}: yes); the census's cells held "
          f"{int(c2['census']['held_cells_bytes']):,d} B of {int(c2['census']['cells_bytes']):,d} B; {going} blocks "
          f"go, each keeping {int(c2['census']['kept_for_again_bytes']) // max(1, going):,d} B to be made again")

    print("\n== 2. The four models' requests of 512 + 512 tokens at a piece of 2^28, every block held (derived)")
    print("  the process's own beyond the engine's buffers (M32, the highest sample less the engine's peak): " +
          ", ".join(f"{t} {gb(b)}" for t, b in o["own"].items()) + f"; taken: {gb(o['process'])}, {o['process_of']}'s")
    print("  SP1's server (M36, the highest sample less the engine's peak and GPT-2 124M's own): " + ", ".join(
        f"switches {w} {gb(o['m36_top'][w])} - {gb(o['m36_peak'][w])} - {gb(o['own']['GPT-2 124M'])} = {gb(b)}"
        for w, b in o["sp1_ways"].items()) + f"; taken: {gb(o['sp1'])}, switches {o['sp1_of']}'s")
    print(f"  the lines: {LIMIT:,d} B ({gb(LIMIT)}) and a tenth below, {LINE:,d} B ({gb(LINE)}) (assumed)")
    for part, model in MODELS:
        r, x, card = runs[part], runs[part]["census"], f["cards"][model]
        print(f"  {model}: cells {int(x['cells_elements']):,d} elements, {gb(int(x['cells_bytes']))}, "
              f"{float(x['bytes_a_cell']):.4f} B a cell; R's copy {gb(int(x['r_copy_bytes']))} ({x['r_columns']} columns), "
              f"its side table {int(x['r_side_bytes']) / MB:,.1f} MB; the exceptions' log {x['log_e']} ({x['log_e_from']})")
        print(f"    the engine's peak {gb(card['engine'])} ({r['phase']}); the card's, SP1's server not beside, "
              f"{gb(card['alone'])}: {where(card['alone'])}; with SP1's server beside {gb(card['beside'])}: "
              f"{where(card['beside'])}")
    g2 = runs.get("GPT-2 124M, two blocks")
    if g2:
        print(f"  GPT-2 124M, two blocks held (derived, the engine's setting N): the engine's peak {gb(g2['peak'])} ({g2['phase']}); "
              f"the card's, SP1's server not beside, {gb(g2['peak'] + o['process'])}; with it beside "
              f"{gb(g2['peak'] + o['process'] + o['sp1'])}")
    print("  the classes, bytes: " + "; ".join(
        f"{model}: " + ", ".join(f"{cls} {int(w['bytes']) / 1e9:,.2f} GB" for cls, w in runs[part]["cells"].items())
        for part, model in MODELS))

    print("\n== 3. Llama 3.1 8B with fewer blocks held (projected)")
    for way, title in (("alone", "SP1's server not beside"), ("beside", "SP1's server beside")):
        for name, line in (("line", LINE), ("limit", LIMIT)):
            x = f["fewer"][(way, name)]
            if x["every"] <= line:
                print(f"  {title}: every block held {gb(x['every'])}, under the {name} of {gb(line)}")
            elif x["most"] is not None:
                print(f"  {title}: every block held {gb(x['every'])}, above the {name} of {gb(line)}; the most blocks "
                      f"held under it: {x['most']} of {f['every']}, {gb(x['held'][x['most']])}")
            else:
                print(f"  {title}: every block held {gb(x['every'])}, above the {name} of {gb(line)}; none of the "
                      f"counted settings ({min(x['held'])} to {max(x['held'])} blocks) is under it")
        held = f["fewer"][(way, "line")]["held"]
        print(f"  {title}, each setting: " + ", ".join(f"{n} {gb(b)}" for n, b in sorted(held.items(), reverse=True)))


def main(argv):
    report(figures(argv[1] if len(argv) > 1 else DEFAULT_RECORD))


if __name__ == "__main__":
    main(sys.argv)
