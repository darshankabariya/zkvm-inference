#!/usr/bin/env python3
"""Roadmap item 13 (D-025): the projected time of a full request of 512 + 512 tokens with build B on each card
that the bench of crates/tensor-gpu timed, and its multiple of serving on that card.

model/stage4_b.py estimates the tensor prover's time on a card from datasheet rates, part by part (`work`),
and then at a share of those rates. Here each part is taken again from the times the bench measured on the
card (crates/tensor-gpu/cuda/bench.cu, `bench time`, the median of its runs), each divided by the size the
bench ran at and multiplied by the full request's count of the same unit (derived by model/stage4_b.py):

  the forward pass and its cells  the request's multiply-accumulates of bytes at the 8-bit product's rate
                                  measured at the model's own layer shapes (the lowest of them), and its cells
                                  cut at the measured rate; the witness's other operations and the lookups'
                                  bytes are not timed (below)
  the commitment: encoding        an element committed: the bench's encoding of a column of 2^24 into 2^25
  the commitment: hashing         a row: its blocks of SHA-256 (all but the last at the rate of one block of
                                  eight elements, the last at that of the bench's last block), its leaf and its
                                  share of the tree
  zero-checks                     a cell of the request: the first slice's zero-check timed on 2^24 points,
                                  a cell of the slice's 1,024 positions taking the points of that slice over
                                  its cells (milestone M15's record)
  lookup arguments                a leaf: the bench's lookup argument of one instance of 2^24 leaves
  matrix-product sumchecks        their multiply-accumulates of bytes at the same 8-bit product's rate
  batching, and the openings      an element committed: the encoding again (as model/stage4_b.py takes it),
                                  the batching's rounds, and three elements combined (the column's value and
                                  its two of the codeword at rate 1/2); an element of a column: the bench's
                                  opening of a codeword of 2^25, its rounds, folds and trees

What the bench does not time is taken as model/stage4_b.py takes it, at the share of the datasheet's rates that
the serving run reached; SP1's own part is the smallest compressed proof measured on the card (Q28), or where
none was, the figure model/stage4_b.py uses, plus the verifier's gas at M12's rate, with the lookup arguments
in the form model/stage4_b.py takes for its estimate (one instance an argument, the form the slice's verifier
runs since Q35), derived from the slice's units and stages after Q35 (research/runs/M15-q35-rerun.md). M16's
record gives the figures of its date, from the gas derived before Q35.
Every unit time is measured; every count is derived; the sum is projected: it assumes each pass's time grows
with its count of units, that the passes add, and that the bench's kernels, written to be read and not tuned,
take what the prover's would. A synthetic input is timed, not a request. Nothing here predicts another card.

The serving time a multiple divides by is not of the machine the bench ran on: for the L40S it is that of
M12's third machine, another machine of the same card, and for the H200 the benchmark's, asserted. Machines of
one card differ (M12). The control is SP1's smallest compressed proof, made on each rented machine
(scripts/m16-gpu.sh --with-sp1): its time over that of M12's third machine is printed beside the L40S's
multiples, which it does not change. For the H200 there is no control: no machine of this project with that
card has a measured serving time.

  python3 -I model/m16_cards.py [RECORD]    the projection from RECORD (default research/runs/M16-cards.md)

The cards were timed on 7 Dec 2026 (milestone M16, research/runs/M16-cards.md). Without a record the script
prints the counts it multiplies and ends with code 0. A record holds a section `## Card N: NAME` for each card,
with the lines of `bench info`, `bench check` and `bench time` as scripts/m16-gpu.sh saves them (each of the
three begins with the same `RESULT device` line), and the line `RESULT prove` of SP1's smallest proof. Its lines
`MACHINE card="..." created=... released=... run=...`, one for each machine rented, give the GPU-hours: each
machine from its creation to its release, whether its run was used or not (derived; not a billed figure).
"""

import contextlib
import datetime
import importlib.util
import io
import math
import os
import re
import shlex
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M16-cards.md")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


B = load("stage4_b")
V, M13, M15 = B.V, B.M13, B.M15

# The passes of `bench time` and the size each one ran at: (the field that holds the size, its value at the full
# sizes). A record of `bench time --quick` has smaller sizes and is refused.
PASSES = {
    "encode": ("elements", 1 << 24),
    "sha_block": ("rows", 1 << 25),
    "sha_final": ("rows", 1 << 25),
    "leaves": ("rows", 1 << 25),
    "tree": ("leaves", 1 << 25),
    "zero_check": ("points", 1 << 24),
    "gkr": ("leaves", 1 << 24),
    "batching": ("elements", 1 << 24),
    "combine": ("positions", 1 << 25),
    "opening": ("codeword", 1 << 25),
    "cells": ("cells", 1 << 28),
}
GEMM_SHAPES = {"gpt2": ((1024, 768, 3072), (1024, 3072, 768), (1024, 768, 50257)),
               "gemma3": ((1024, 640, 2048), (1024, 2048, 640), (1024, 640, 262144))}
MIN_REPS = 5
# A time below this is not a time: a clock that did not run, or a zero typed in. The bench prints nine decimals.
MIN_SECONDS = 1e-7
SMALLEST = {"prompt": "4", "reply": "5", "weights_bytes": "5944"}   # the smallest proof's RESULT prove line
# The cards a record may hold, by a word of their name, and the serving times this projection divides by.
CARD_WORDS = ("L40S", "H200")


# ---------------------------------------------------------------------------------------------------------
# The record

def fields(line):
    """The words of a RESULT line: {"what": its first word, key: value for each key=value}."""
    words = shlex.split(line)
    if len(words) < 2 or words[0] != "RESULT":
        raise ValueError(f"not a RESULT line: {line!r}")
    out = {"what": words[1]}
    for w in words[1:]:
        if "=" in w:
            k, v = w.split("=", 1)
            out[k] = v
    return out


def parse(path):
    """{card word: {"title", "device", "passes": {name: fields}, "gemm": [fields], "ops": {name: fields},
    "checks": (passed, failed), "smallest": seconds or None}} from the record's sections `## Card N: NAME`."""
    cards, cur = {}, None
    with open(path) as f:
        for line in f:
            line = line.rstrip("\n")
            m = re.match(r"## Card (\d+): (.+)$", line)
            if m:
                words = [w for w in CARD_WORDS if w in m.group(2)]
                if len(words) != 1:
                    sys.exit(f"{path}: the section '{line}' names none of the cards {', '.join(CARD_WORDS)}")
                if words[0] in cards:
                    sys.exit(f"{path}: two sections of the {words[0]}")
                cur = cards[words[0]] = {"title": m.group(2).strip(), "lines": [], "check_lines": []}
                continue
            if line.startswith("## "):
                cur = None
                continue
            if cur is None:
                continue
            if line.startswith("RESULT "):
                cur["lines"].append(fields(line))
            elif line.startswith("CHECK"):
                cur["check_lines"].append(line)
    for word, c in cards.items():
        c.update(sort_lines(path, word, c))
    return cards


def sort_lines(path, word, c):
    # `bench info`, `bench check` and `bench time` each print the device's line first: one card, so one line,
    # however often it is repeated.
    devices = [x for x in c["lines"] if x["what"] == "device"]
    if not devices or any(x != devices[0] for x in devices) or word not in devices[0].get("name", ""):
        sys.exit(f"{path}, the {word}: its `RESULT device` lines must be the same line, naming the {word}")
    passes, gemm, ops, proofs = {}, [], {}, []
    for x in c["lines"]:
        what = x["what"]
        if what.startswith("pass=gemm_i8"):
            gemm.append(x)
        elif what.startswith("pass="):
            name = what[len("pass="):]
            if name in passes:
                sys.exit(f"{path}, the {word}: two lines of the pass {name}")
            passes[name] = x
        elif what.startswith("op="):
            ops[what[len("op="):]] = x
        elif what == "prove" and all(x.get(k) == v for k, v in SMALLEST.items()):
            proofs.append(float(x["prove_s"]))
    if len(proofs) > 1:
        sys.exit(f"{path}, the {word}: more than one smallest proof")
    checks = [ln for ln in c["check_lines"] if ln.startswith("CHECK ")]
    summary = [ln for ln in c["check_lines"] if ln.startswith("CHECKS ")]
    if not checks or len(summary) != 1 or not summary[0].startswith("CHECKS PASSED") \
            or any(not ln.split()[2] == "ok" for ln in checks):
        sys.exit(f"{path}, the {word}: the bench's check did not pass on this card, or its lines are not in the "
                 "record; its times are not used")
    return {"device": devices[0], "passes": passes, "gemm": gemm, "ops": ops,
            "checks": len(checks), "smallest": proofs[0] if proofs else None}


def timed(path, word, name, x):
    """A line of a timed pass: at least MIN_REPS runs, and a median and a least time that are times."""
    try:
        reps, seconds, least = int(x["reps"]), float(x["seconds"]), float(x["min"])
    except (KeyError, ValueError):
        sys.exit(f"{path}, the {word}: the line of {name} lacks reps=, seconds= or min=")
    if reps < MIN_REPS:
        sys.exit(f"{path}, the {word}: {name} was timed {reps} times, fewer than {MIN_REPS}")
    if not (MIN_SECONDS <= least <= seconds and math.isfinite(seconds)):
        sys.exit(f"{path}, the {word}: {name} has seconds={x['seconds']} and min={x['min']}: not a median and a "
                 f"least time of at least {MIN_SECONDS} s")


def require(path, word, card):
    """Every pass at the full sizes, timed at least MIN_REPS times, with a time that is one; the 8-bit products
    those of the two models' three shapes and no other, each once, exact, its rate its count over its time."""
    for name, (key, size) in PASSES.items():
        x = card["passes"].get(name)
        if x is None:
            sys.exit(f"{path}, the {word}: no line of the pass {name}")
        if int(x.get(key, -1)) != size:
            sys.exit(f"{path}, the {word}: the pass {name} ran at {key}={x.get(key)}, not {size:,d}: "
                     "a run of `bench time --quick` is not a record")
        timed(path, word, f"the pass {name}", x)
    if card["passes"]["combine"].get("cols") != "8":
        sys.exit(f"{path}, the {word}: the combination was not of 8 columns")
    seen = []
    for x in card["gemm"]:
        try:
            shape = (x["model"], int(x["m"]), int(x["k"]), int(x["n"]))
            macs, rate = float(x["macs"]), float(x["per_second"])
        except (KeyError, ValueError):
            sys.exit(f"{path}, the {word}: a line of the 8-bit product lacks its model, shape, count or rate ({x})")
        if shape[1:] not in GEMM_SHAPES.get(shape[0], ()) or shape in seen:
            sys.exit(f"{path}, the {word}: the 8-bit product {shape} is not one of the two models' shapes, or is "
                     "there twice")
        seen.append(shape)
        if x.get("exact") != "yes":
            sys.exit(f"{path}, the {word}: an 8-bit product was not exact ({x})")
        timed(path, word, f"the 8-bit product {shape}", x)
        n_run = (shape[3] + 15) // 16 * 16                 # as the bench rounds the columns up
        if macs != shape[1] * shape[2] * n_run or abs(rate * float(x["seconds"]) / macs - 1) > 1e-3:
            sys.exit(f"{path}, the {word}: the 8-bit product {shape} has a count or a rate that is not its shape's "
                     "count over its time")
    for model, shapes in GEMM_SHAPES.items():
        missing = [s for s in shapes if (model, *s) not in seen]
        if missing:
            sys.exit(f"{path}, the {word}: no 8-bit product of {B.MODELS[model]} at {missing}")


def unit_times(card):
    """Seconds a unit of each pass (measured: the median over the runs, divided by the size it ran at)."""
    p = card["passes"]
    per = lambda name: float(p[name]["seconds"]) / int(p[name][PASSES[name][0]])
    return {
        "encode": per("encode"),                       # an element committed, into two of the codeword
        "sha_block": per("sha_block"),                 # a row: one block of eight elements
        "sha_final": per("sha_final"),                 # a row: its last block
        "leaf": per("leaves"),                         # a row: its leaf, two calls of the permutation
        "node": per("tree"),                           # a leaf: its share of the tree
        "zero_point": per("zero_check"),               # a point of the slice's zero-check
        "gkr_leaf": per("gkr"),                        # a leaf of the lookup argument
        "batching": per("batching"),                   # an element of the batching
        "combine": float(p["combine"]["seconds"]) / (8 * int(p["combine"]["positions"])),   # an element combined
        "opening": float(p["opening"]["seconds"]) / (int(p["opening"]["codeword"]) >> B.RATE_LOG),  # of a column
        "cell": per("cells"),                          # a cell cut from a value
    }


def gemm_rate(card, model):
    """Multiply-accumulates of bytes a second of the 8-bit product: the lowest over the model's shapes."""
    return min(float(x["per_second"]) for x in card["gemm"] if x.get("model") == model)


# ---------------------------------------------------------------------------------------------------------
# What model/stage4_b.py gives

def baseline():
    """What model/stage4_b.py's main() computes and this projection takes (its printing silenced): the plans and
    cells of both models, the prover's counts a unit, the serving times and the serving run's share, SP1's
    smallest proof and the verifier's gas at M12's rate."""
    with contextlib.redirect_stdout(io.StringIO()):
        runs, programs = V.parse(V.DEFAULT_RECORD)
        V.check(runs, programs, V.DEFAULT_RECORD)
        u = V.unit_costs(runs)
        rec = M15.parse(M15.DEFAULT_RECORD)
        M15.check(rec, M15.DEFAULT_RECORD)
        q34 = M15.parse(M15.RERUN_RECORD)
        M15.check(q34, M15.RERUN_RECORD)
        last = M15.after_review(M15.COUNTS_RECORD, rec, q34)
        now = M15.after_q35(M15.Q35_RECORD, last, q34)
        inst_line = B.lookup_fit(B.m15_units(u, M15.units(q34)), q34)
        plans = {model: B.plan(model) for model in B.MODELS}
        cells = {model: B.print_cells(pl) for model, pl in plans.items()}
        machine3 = M13.machine3()
        again, _ = B.print_rederived(u, B.m15_units(u, M15.units(now)), now, plans, machine3, inst_line)
        small = B.smallest_proof()
    s = rec["sizes"][M15.SIZES[-1]]
    hidden = s["results"] // s["T"]
    serving = {("L40S", model): (machine3[model][1], "measured, M12's third machine") for model in B.MODELS}
    serving["H200", "gpt2"] = (B.SERVING_H200["gpt2"], "asserted: the inference-proofs benchmark, release v1.0, "
                                                      "4 Dec 2026; not reproduced")
    return {"plans": plans, "cells": cells, "counts": M15.per_unit(now), "serving": serving,
            "share": {model: B.serving_share(plans[model], machine3[model][1]) for model in B.MODELS},
            "gas_s": {model: again[model]["seconds"] for model in B.MODELS}, "small": small,
            # the verifier's gas at M12's rate with the lookup arguments in the forms the slice built before Q35
            "forms_s": {model: {form: f["seconds"] for form, f in again[model]["forms"].items()}
                        for model in B.MODELS},
            # and the cells of each form over the estimate's: more only where every side is padded
            "forms_cells": {model: {form: cells[model]["padded"] / cells[model]["boxed"] if form == "padded" else 1.0
                                    for form in again[model]["forms"]} for model in B.MODELS},
            # the slice's points over its cells, at the positions the prover's counts are taken at
            "points_per_cell": s["T"] * (1 << V.log2_ceil(hidden)) / s["request_used"]}


def counts_of(base, model):
    """The full request's count of each unit (derived by model/stage4_b.py's functions)."""
    pl, n = base["plans"][model], base["cells"][model]
    req, wts = B.committed(n["boxed"]), B.committed(pl["weights"])
    return {
        "macs": pl["macs"] * B.DIGITS["cell"] * B.DIGITS["weight"],
        "cells": n["boxed"],
        "elements": req["columns"] << req["h"],
        "elements_w": wts["columns"] << wts["h"],
        "rows": req["rows"],
        "blocks": math.ceil((B.FIELD[B.CHOICE]["bytes"] * req["columns"] + 9) / 64),
        "leaves": sum(blocks * a * x for blocks, _, a, x in pl["pieces"]),
        "column": (1 << req["h"]) << (B.RATE_LOG - 1),
        "column_w": (1 << wts["h"]) << (B.RATE_LOG - 1),
        "sumcheck_macs": B.DIGITS["field"] * (pl["weights"] * B.DIGITS["weight"] + pl["hints"] * B.DIGITS["cell"]),
        "lookups": n["lookups"],
    }


def project(base, model, word, ut, rate):
    """[(part, measured seconds, seconds not timed)] of the tensor proof of `model` on the card `word`."""
    k, c = counts_of(base, model), base["counts"]
    r = B.rates(word)
    untimed = (B.lanes(c["witness"], k["cells"]) / r["lanes"]
               + k["lookups"] * B.BYTES["lookup"] / r["memory"]) / base["share"][model]
    zero_cell = ut["zero_point"] * base["points_per_cell"]
    combined = 1 + (1 << B.RATE_LOG)
    return [
        ("the forward pass and its cells", k["macs"] / rate + k["cells"] * ut["cell"], untimed),
        ("the commitment: encoding", k["elements"] * ut["encode"], 0.0),
        ("the commitment: hashing", k["rows"] * ((k["blocks"] - 1) * ut["sha_block"] + ut["sha_final"]
                                                 + ut["leaf"] + ut["node"]), 0.0),
        ("zero-checks", k["cells"] * zero_cell, 0.0),
        ("lookup arguments", k["leaves"] * ut["gkr_leaf"], 0.0),
        ("matrix-product sumchecks", k["sumcheck_macs"] / rate, 0.0),
        ("batching, and the openings", k["elements"] * ut["encode"]
         + (k["elements"] + k["elements_w"]) * (ut["batching"] + combined * ut["combine"])
         + (k["column"] + k["column_w"]) * ut["opening"], 0.0),
    ]


def sp1_part(base, model, word, card):
    """SP1's own part on the card: its smallest proof (measured there, or the figure model/stage4_b.py uses) and
    the verifier's gas at M12's rate (projected)."""
    if card["smallest"] is not None:
        small, how = card["smallest"], f"the smallest proof measured on this {word}"
    else:
        small, how = base["small"], "the smallest proof of M12's third machine, an L40S (measured there)"
        if word != "L40S":
            how += f"; none was made on this {word}, the L40S's is used"
    return small + base["gas_s"][model], small, how


# Item 13's cap, set by the maintainer on 8 Dec 2026 (plan/ROADMAP.md, item 13): a limit, not a result.
CAP_GPU_HOURS = 2


def machines(path):
    """[(card, seconds, run)] from the record's lines `MACHINE card="..." created=... released=... run=...`: each
    machine rented for the run, from the moment it was created to the moment it was released, as the laptop's
    clock read them (UTC), whether its run was used or not. Each machine had one card."""
    out = []
    with open(path) as f:
        for line in f:
            if not line.startswith("MACHINE "):
                continue
            kv = dict(x.split("=", 1) for x in shlex.split(line)[1:])
            t = [datetime.datetime.strptime(kv[k], "%Y-%m-%dT%H:%M:%SZ") for k in ("created", "released")]
            if t[1] <= t[0]:
                sys.exit(f"{path}: a MACHINE line released before it was created: {line.strip()}")
            out.append((kv["card"], (t[1] - t[0]).total_seconds(), kv["run"]))
    return out


def control(base, word, card):
    """What sets this machine beside the machine whose serving time its multiples divide by: for the L40S the
    ratio of SP1's smallest proof here to that of M12's third machine (both measured), or None where none was
    made here; for another card, that there is none."""
    if word != "L40S":
        return None, (f"no control: the serving time is the benchmark's (asserted), of a machine this project "
                      f"did not run; nothing sets this {word} beside it")
    if card["smallest"] is None:
        return None, ("NO CONTROL: no smallest proof was made on this machine (scripts/m16-gpu.sh --with-sp1), so "
                      "nothing sets it beside M12's third machine, whose serving time the multiples divide by")
    ratio = card["smallest"] / base["small"]
    return ratio, (f"the control: SP1's smallest proof took {card['smallest']:.3f} s on this machine, "
                   f"{ratio:.3f} times the {base['small']:.3f} s of M12's third machine, whose serving time the "
                   f"multiples divide by (both measured; the multiples are not changed by it)")


# ---------------------------------------------------------------------------------------------------------
# Printing

def print_plan(base):
    print("== the full request's counts of the units the bench times (derived by model/stage4_b.py)")
    for model in B.MODELS:
        k = counts_of(base, model)
        print(f"   {B.MODELS[model]}: {k['macs']:,d} multiply-accumulates of bytes in the forward pass; "
              f"{k['cells']:,d} cells; {k['elements']:,d} elements committed of the request and "
              f"{k['elements_w']:,d} of the weights; {k['rows']:,d} rows of {k['blocks']} blocks of SHA-256; "
              f"{k['leaves']:,d} leaves of lookup arguments; columns of {k['column']:,d} and {k['column_w']:,d}; "
              f"{k['sumcheck_macs']:,d} multiply-accumulates of bytes in the matrix-product sumchecks")
    print(f"   a cell of the zero-check: {base['points_per_cell']:.6f} points of the slice's (derived from M15's "
          "record)")


def main(argv):
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m16_cards.py [RECORD]")
    path = argv[0] if argv else DEFAULT_RECORD
    base = baseline()
    print_plan(base)
    if not os.path.exists(path):
        if argv:
            sys.exit(f"no record at {path}")
        print(f"== no record of the cards ({os.path.relpath(path, ROOT)}): the counts only")
        return 0
    cards = parse(path)
    if not cards:
        sys.exit(f"{path}: no section `## Card N: NAME`")
    multiples = {}
    for word, card in cards.items():
        require(path, word, card)
        ut = unit_times(card)
        d = card["device"]
        print(f"== {d['name']} (card of the record: {card['title']}), compute capability {d.get('cc')}, "
              f"{d.get('sms')} multiprocessors; the bench's {card['checks']} checks passed on it")
        print("   unit times (measured, the median of the runs over the size): "
              + "; ".join(f"{k} {v * 1e9:.4g} ns" for k, v in ut.items()))
        print(f"   {control(base, word, card)[1]}")
        for model in B.MODELS:
            if (word, model) not in base["serving"]:
                continue
            rate = gemm_rate(card, model)
            parts = project(base, model, word, ut, rate)
            tensor = sum(m + n for _, m, n in parts)
            sp1, small, how = sp1_part(base, model, word, card)
            b, b_how = base["serving"][word, model]
            multiple = (tensor + sp1) / b
            multiples[word, model] = multiple
            print(f"-- {B.MODELS[model]} on this {word}: serving {b:.6f} GPU-seconds a reply ({b_how})")
            print(f"   the 8-bit product: {rate / 1e12:.2f} x 10^12 multiply-accumulates a second, the lowest of the "
                  f"model's three shapes (measured, exact)")
            for name, m, n in parts:
                extra = f" (measured units {m:.3f} s, not timed {n:.3f} s at the serving run's share)" if n else ""
                print(f"      {name:<42} {m + n:>9.3f} s ({(m + n) / tensor * 100:>4.1f} %){extra}")
            print(f"   the tensor proof {tensor:,.2f} s; SP1's own part {sp1:.2f} s ({how}, {small:.3f} s; the "
                  f"verifier's gas at M12's rate {base['gas_s'][model]:.2f} s, projected, with "
                  f"{B.LOOKUP_FORMS[0][1]}); in all {tensor + sp1:,.2f} s, {multiple:,.0f} times serving "
                  f"(projected)")
            for form, what in B.LOOKUP_FORMS[1:]:
                other = small + base["forms_s"][model][form]
                more = base["forms_cells"][model][form]
                cells = f"{more:.2f} times the cells, the tensor proof taken as that many times its time; " \
                    if more != 1 else ""
                print(f"      with {what}: {cells}SP1's own part {other:.2f} s, "
                      f"{(tensor * more + other) / b:,.0f} times serving (projected)")
    gpt2 = {word: v for (word, model), v in multiples.items() if model == "gpt2"}
    over = all(v > B.LINE for v in gpt2.values())
    print(f"== B's stop rule (D-025), GPT-2 124M over {B.LINE:,d} times serving on every card timed: "
          f"{'met' if over else 'not met'} ("
          + "; ".join(f"the {word} {v:,.0f} times" for word, v in gpt2.items()) + ")")
    rented = machines(path)
    if rented:
        hours = [seconds / 3600 for _, seconds, _ in rented]
        print("== GPU-hours (derived from the record's MACHINE lines: each machine from its creation to its "
              "release, as the laptop's clock read them; not a billed figure): "
              + "; ".join(f"{card} {h:.3f}" + (" (no run used)" if run == "none" else f" ({run})")
                          for (card, _, run), h in zip(rented, hours))
              + f"; in all {sum(hours):.3f}, of the cap of {CAP_GPU_HOURS}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
