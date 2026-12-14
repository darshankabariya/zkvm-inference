#!/usr/bin/env python3
"""Figures derived from the recorded runs of milestone M12, "Stage 2 complete"
(plan/BUILD-PLAN.md, "Milestone M12"): the two guest programs of M12 in SP1's executor, one request
alone and several requests in one run, beside the programs of milestones M7 (GPT-2 124M) and M10
(Gemma 3 270M); and, once part B is recorded, the proofs made on the rented machine.

Run: python3 -I model/m12_stage2.py [RECORD]             the executor runs (part A)
     python3 -I model/m12_stage2.py --proofs [RECORD]    the proofs of part B, beside those of M9 and M10
     python3 -I model/m12_stage2.py --touched            what M12 touched, by area (git diff --numstat)

RECORD is research/runs/M12-exit-test.md by default: the output of scripts/m12-runs.sh (M12's scripts are at commit
cc8f146) for both
models, and after part B the log of scripts/m12-gpu-all.sh. A file that holds only the output of
scripts/m12-runs.sh can be given instead, which is how the figures were looked at before the record
was written.

What is read. Every run of a guest in the record is a section that scripts/m12-runs.sh starts with a
line `## Mode checked, MODEL-WHAT-SIZE: ...`, MODEL gpt2 or gemma3, WHAT `one`, `batch8` or `batch2`,
SIZE `16x16` or `512x512`, and ends with a line `RESULT execute ... cycles=C gas=G ... requests=N`;
the `REGION` lines before that line are the totals of SP1's cycle tracker for the run
(crates/README.md, "Cycle tracking"). These are measured. The programs before M12 are read from their
own records by the scripts that already read them: model/m7_guest.py (GPT-2 124M, the last step of
research/runs/M7-exit-test.md) and model/m10_gemma3.py (research/runs/M10-exit-test.md). The proofs
of M9 and M10 and the serving times are read by model/m5_proof.py and model/serving.py.

Grades. Cycles, prover gas and proving times are measured, one run each. Everything computed from
them here is derived. The proving times printed under "expected" are projected: a proof's prover gas
times the seconds per unit of gas of an earlier proof of the same model, on another machine, with
another program. Milestone M10 found that prover gas did not predict the proving time across two
programs (research/evidence/sp1-findings.md, section H16), so these are estimates for the cost
statement of M12 and nothing else; the proofs of part B replace them.

How a batch is taken apart. A run of N requests of one size costs F + N * m, with F what a run pays
once (the hash and the loading of the weights file, the pass over every weight matrix, the challenge
vectors) and m what each request adds. Two runs of the same size of request, of 1 and of N requests,
give m = (C_N - C_1) / (N - 1) and F = C_1 - m. That is exact for these two runs and an assumption
for any other N: the script prints the table for N = 1, 2, 4, 8 and for N without end from it, and
marks which rows were measured. F is "the part of a proof that does not grow with the tokens" for
requests of that size. The regions give the same part a second way, as the sum of the regions that
a batch enters once; the two are printed side by side.

No security claim follows from any figure here. Gemma 3 270M is Google's model, released under the
Gemma Terms of Use (https://ai.google.dev/gemma/terms); scripts/m10-setup.sh downloads it, and whoever
runs that script is bound by them.
"""
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M12-exit-test.md")
BASELINE = "69d6616ee1dc97ba6e3f56a92dd45eb7362d6438"      # the last commit of main before M12
MODELS = {"gpt2": "GPT-2 124M", "gemma3": "Gemma 3 270M"}
SIZES = {"16x16": (16, 16), "512x512": (512, 512)}

RE_SECTION = re.compile(r"^## Mode checked, (gpt2|gemma3)-(one|batch8|batch2)-(16x16|512x512): ")
RE_RESULT = re.compile(r"^RESULT execute mode=checked prompt=(\d+) reply=(\d+) weights_bytes=(\d+) hints_bytes=(\d+) "
                       r"cycles=(\d+) gas=(\d+) wall_s=([0-9.]+) checks_passed=(\d+) requests=(\d+)$")
RE_REGION = re.compile(r"^REGION (\S+) cycles=(\d+) calls=(\d+)$")
RE_PROGRAM = re.compile(r"^PROGRAM bytes=(\d+) sha256=([0-9a-f]{64})$")
RE_ORDERS = re.compile(r"^PASS-ORDERS matrices=(\d+) values=(\d+) differing=(\d+) sha256=([0-9a-f]{64})$")
RE_FOOTPRINT = re.compile(r"^\s*(\d+)\s+peak memory footprint\s*$")


def load(name):
    sys.path.insert(0, HERE)
    try:
        return __import__(name)
    finally:
        sys.path.pop(0)


def parse(path):
    """{(model, what, size): run} of the record, and the PROGRAM lines it prints before its first run.
    A run: cycles, gas, requests, the tokens of its prompts and replies, its regions, the lines
    PASS-ORDERS of its section and the largest peak memory footprint printed in it."""
    runs, programs, key, regions, orders, footprint = {}, [], None, {}, [], 0
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = RE_SECTION.match(line)
            if m:
                key, regions, orders, footprint = m.groups(), {}, [], 0
                continue
            m = RE_PROGRAM.match(line)
            if m and key is None and (int(m.group(1)), m.group(2)) not in programs:
                programs.append((int(m.group(1)), m.group(2)))
            if key is None:
                continue
            m = RE_REGION.match(line)
            if m:
                regions[m.group(1)] = (int(m.group(2)), int(m.group(3)))
            m = RE_ORDERS.match(line)
            if m:
                orders.append(tuple(int(g) for g in m.groups()[:3]))
            m = RE_FOOTPRINT.match(line)
            if m:
                footprint = max(footprint, int(m.group(1)))
            m = RE_RESULT.match(line)
            if m:
                p, r, _, hints, cycles, gas, wall, _, n = m.groups()
                runs.setdefault(key, {"prompt": int(p), "reply": int(r), "hints_bytes": int(hints),
                                      "cycles": int(cycles), "gas": int(gas), "wall_s": float(wall),
                                      "requests": int(n), "regions": regions, "orders": orders,
                                      "footprint": footprint})
    return runs, programs


def before():
    """{(model, size): (cycles, gas)} of the programs before M12, from their records: GPT-2 124M with
    the program of M7, Gemma 3 270M with the program of M10."""
    m7 = load("m7_guest")
    _, _, m7_runs = m7.parse(m7.DEFAULT_TRANSCRIPT)[-1]
    gpt2 = m7.by_size(m7_runs)
    m10 = load("m10_gemma3")
    gemma = m10.parse_runs(m10.DEFAULT_RECORD)
    out = {}
    for size, (p, r) in SIZES.items():
        run = gpt2[(p, r)] if (p, r) in gpt2 else gpt2[size]
        out["gpt2", size] = (run["cycles"], run["gas"])
        out["gemma3", size] = (gemma[p, r]["cycles"], gemma[p, r]["gas"])
    return out


# The regions of the guest that a run enters once however many requests it holds, and the others
# (crates/README.md, "Cycle tracking"). The challenge vectors are derived at the first product that
# needs them and shared by the requests of a batch (SPEC-0002, section 10).
def once_regions(regions):
    names = [n for n in regions if n in ("hash-weights", "load-weights") or n.startswith("weight-pass-")
             or n.startswith("challenges-")]
    return sum(regions[n][0] for n in names), sorted(names)


def pct(new, old):
    return 100.0 * (new - old) / old


def split(one, batch):
    """(F, m) in cycles and in gas, from a run of one request and a run of N of the same size."""
    n = batch["requests"]
    out = []
    for what in ("cycles", "gas"):
        m = (batch[what] - one[what]) / (n - 1)
        out.append((one[what] - m, m))
    return out


def print_runs(runs, programs, shown):
    old = before()
    print(f"== the guest programs of milestone M12 in SP1's executor ({shown}); one run each (measured), the rest derived")
    for size, sha in programs:
        print(f"   program: {size:,d} bytes, sha256 {sha}")
    print("-- one request, beside the program before M12 (GPT-2 124M: M7; Gemma 3 270M: M10)")
    print(f"   {'model':<13} {'request':<10} {'cycles, M12':>16} {'before':>16} {'change':>8}   "
          f"{'gas, M12 (PGU)':>16} {'before':>16} {'change':>8}")
    worse = []
    for model in MODELS:
        for size in SIZES:
            run = runs.get((model, "one", size))
            if run is None:
                continue
            c0, g0 = old[model, size]
            print(f"   {MODELS[model]:<13} {size:<10} {run['cycles']:>16,d} {c0:>16,d} {pct(run['cycles'], c0):>7.2f}%   "
                  f"{run['gas']:>16,d} {g0:>16,d} {pct(run['gas'], g0):>7.2f}%")
            if run["cycles"] > c0 or run["gas"] > g0:
                worse.append((model, size))
    print("   the plan's stop rule (a new program costs more cycles or prover gas than the old one on any request): "
          + ("FIRED for " + ", ".join(f"{MODELS[m]} {s}" for m, s in worse) if worse else "did not fire"))

    print("-- the pass over every weight matrix in both orders (item 3), with the challenges of each run: "
          "matrices, values, values that differ")
    for key in sorted(runs):
        for matrices, values, differing in runs[key]["orders"]:
            print(f"   {MODELS[key[0]]:<13} {key[1] + ' ' + key[2]:<18} {matrices:>4d} {values:>8,d} {differing:>4d}")
    if any(d for run in runs.values() for _, _, d in run["orders"]):
        sys.exit("the two orders of the pass differ in a recorded run")

    print("-- several requests in one run (item 2): the run, and what one request costs in it")
    print(f"   {'model':<13} {'run':<18} {'requests':>8} {'cycles':>16} {'per request':>16} {'gas (PGU)':>16} {'per request':>16}")
    for model in MODELS:
        for what, size in (("one", "16x16"), ("batch8", "16x16"), ("one", "512x512"), ("batch2", "512x512")):
            run = runs.get((model, what, size))
            if run is None:
                continue
            n = run["requests"]
            print(f"   {MODELS[model]:<13} {what + ' ' + size:<18} {n:>8d} {run['cycles']:>16,d} {run['cycles'] / n:>16,.0f} "
                  f"{run['gas']:>16,d} {run['gas'] / n:>16,.0f}")
    print("-- one request of a batch against one request alone (derived): how many times cheaper")
    for model in MODELS:
        for what, size in (("batch8", "16x16"), ("batch2", "512x512")):
            one, batch = runs.get((model, "one", size)), runs.get((model, what, size))
            if one is None or batch is None:
                continue
            n = batch["requests"]
            print(f"   {MODELS[model]:<13} {n} requests of {size}: {one['cycles'] / (batch['cycles'] / n):.3f} times fewer cycles, "
                  f"{one['gas'] / (batch['gas'] / n):.3f} times less prover gas, per request")

    print("-- the part of a run that does not grow with its requests, F, and what one request adds, m "
          "(derived from the two runs of each size; see the top of this script)")
    for model in MODELS:
        for what, size in (("batch8", "16x16"), ("batch2", "512x512")):
            one, batch = runs.get((model, "one", size)), runs.get((model, what, size))
            if one is None or batch is None:
                continue
            (fc, mc), (fg, mg) = split(one, batch)
            once, _ = once_regions(one["regions"])
            print(f"   {MODELS[model]:<13} {size}: F = {fc:,.0f} cycles, {100 * fc / one['cycles']:.1f} % of one request alone; "
                  f"m = {mc:,.0f} cycles")
            print(f"   {'':<13} {'':<{len(size)}}  F = {fg:,.0f} PGU, {100 * fg / one['gas']:.1f} % of one request alone; "
                  f"m = {mg:,.0f} PGU")
            print(f"   {'':<13} {'':<{len(size)}}  the regions a run enters once (hash and load of the weights, weight "
                  f"passes, challenges): {once:,d} cycles, {100 * once / one['cycles']:.1f} %")
    # The straight line through the two sizes of one request: the lower bound of the plan of M12.
    for model in MODELS:
        a, b = runs.get((model, "one", "16x16")), runs.get((model, "one", "512x512"))
        if a and b:
            slope = (b["cycles"] - a["cycles"]) / (1024 - 32)
            print(f"   {MODELS[model]:<13} a straight line through 16 + 16 and 512 + 512 tokens leaves "
                  f"{a['cycles'] - 32 * slope:,.0f} cycles at no tokens: a lower bound of F, because attention grows "
                  "faster than the tokens")

    print("-- the cost per request of a batch of N requests of 16 + 16 tokens, F / N + m (derived; N = 1 and 8 measured)")
    print(f"   {'model':<13} {'N':>8} {'cycles per request':>20} {'PGU per request':>18} {'against N = 1':>14}")
    for model in MODELS:
        one, batch = runs.get((model, "one", "16x16")), runs.get((model, "batch8", "16x16"))
        if one is None or batch is None:
            continue
        (fc, mc), (fg, mg) = split(one, batch)
        for n in (1, 2, 4, 8, None):
            c, g = (mc, mg) if n is None else (fc / n + mc, fg / n + mg)
            mark = " (measured)" if n in (1, 8) else ""
            print(f"   {MODELS[model]:<13} {'no end' if n is None else n:>8} {c:>20,.0f} {g:>18,.0f} "
                  f"{one['gas'] / g:>10.2f} x{mark}")


def print_outside(runs):
    """Part A, step 4: where the cycles of one request go, and the share outside the matrix products.
    A measurement for the roadmap; nothing was changed for it."""
    m10 = load("m10_gemma3")
    print("== where the cycles of one request go (measured regions, shares derived); \"between the products\" is the "
          "models' own code: normalisation, requantisation, the tables, the residual stream")
    for size in SIZES:
        rows = {}
        for model in MODELS:
            run = runs.get((model, "one", size))
            if run is not None:
                rows[model] = (dict(m10.groups(run["regions"])), run["cycles"])
        if len(rows) < 2:
            continue
        print(f"-- one request of {size} tokens")
        print(f"   {'part':<42} {'GPT-2 124M':>16} {'share':>7} {'Gemma 3 270M':>16} {'share':>7}")
        for part in rows["gpt2"][0]:
            cells = ""
            for model in MODELS:
                parts, total = rows[model]
                cells += f" {parts[part]:>16,d} {100 * parts[part] / total:>6.2f}%"
            print(f"   {part:<42}{cells}")
        between = "everything between the products"
        g, m = (100 * rows[k][0][between] / rows[k][1] for k in ("gpt2", "gemma3"))
        print(f"   outside the matrix products and their checks, the models' own code: {g:.2f} % of GPT-2 124M's cycles "
              f"(tuned at milestone M7), {m:.2f} % of Gemma 3 270M's (not tuned)")
        gt, mt = (rows[k][0][between] / sum(SIZES[size]) for k in ("gpt2", "gemma3"))
        print(f"   per position: {gt:,.0f} cycles for GPT-2 124M, {mt:,.0f} for Gemma 3 270M, {mt / gt:.2f} times as many, "
              "for a model with other sizes: not a comparison of one thing changed")


def old_proofs():
    """{(model, n): prove_s} of the proofs of M9 (GPT-2 124M, the fastest of its configurations) and of
    M10 (Gemma 3 270M), requests of n + n tokens, with the prover gas of their programs."""
    serving = load("serving")
    out = {}
    for model, record in (("gpt2", serving.M9_RECORD), ("gemma3", serving.M10_RECORD)):
        times = serving.proving_times([record], MODELS[model])
        for n in (16, 512):
            out[model, n] = min(t for t, _ in times[n])
    return out


RE_OLD_SHARDS = re.compile(r"^\s+gpu-(\d+)x\d+-\S+: (GPT-2 124M|Gemma 3 270M), \d+ \+ \d+ tokens: ([\d,]+) shards ")


def old_shards():
    """{(model, n): shards} of the proofs of M9 (GPT-2 124M) and of M10 (Gemma 3 270M), requests of n + n
    tokens, from the output of `model/m5_proof.py --chunks` that the record of M10 holds for all four
    (measured there)."""
    serving = load("serving")
    names = {v: k for k, v in MODELS.items()}
    out = {}
    with open(serving.M10_RECORD, encoding="utf-8") as f:
        for line in f:
            m = RE_OLD_SHARDS.match(line)
            if m:
                out.setdefault((names[m.group(2)], int(m.group(1))), int(m.group(3).replace(",", "")))
    return out


def print_expected(runs):
    """The proving times that the executor's prover gas projects, at the seconds per PGU of M9 and M10."""
    old, proofs = before(), old_proofs()
    print("== expected proving times on one NVIDIA L40S with M9's configuration R5 (projected: prover gas times the "
          "seconds per PGU of the proof of the same model and size at M9 or M10, another machine and another program)")
    print(f"   {'model':<13} {'run':<18} {'gas (PGU)':>16} {'s per 10^9 PGU':>15} {'expected s':>11} {'per request':>12} "
          f"{'M9 or M10, s':>13}")
    total = 0.0
    for model in MODELS:
        for what, size in (("one", "16x16"), ("batch8", "16x16"), ("one", "512x512"), ("batch2", "512x512")):
            run = runs.get((model, what, size))
            if run is None:
                continue
            n = SIZES[size][0]
            rate = proofs[model, n] / old[model, size][1]
            t = run["gas"] * rate
            print(f"   {MODELS[model]:<13} {what + ' ' + size:<18} {run['gas']:>16,d} {rate * 1e9:>15.3f} {t:>11,.0f} "
                  f"{t / run['requests']:>12,.0f} {proofs[model, n]:>13,.3f}")
            if what != "batch2":
                total += t
    return total


def print_cost(runs):
    """The cost statement of part A, step 8: the list of scripts/m12-gpu-all.sh in machine-hours. No
    price is here (plan/DECISIONS.md, D-014): the hours times the hourly price of the machine that is
    rented, with a margin of 30 %, is compared with the cap set before the run."""
    old, proofs = before(), old_proofs()
    t = {}
    for model in MODELS:
        for what, size in (("one", "16x16"), ("batch8", "16x16"), ("one", "512x512")):
            run = runs.get((model, what, size))
            n = SIZES[size][0]
            t[model, what, size] = run["gas"] * proofs[model, n] / old[model, size][1] if run else 0.0
    rows = [
        ("set-up of two checkouts and the patched GPU server (an estimate; the build is cut off at 45 minutes)", 2700.0),
        ("the smallest proof (an estimate)", 60.0),
        ("control: the programs of M9 and M10 on 16 + 16 tokens (their times at M9 and M10)",
         proofs["gpt2", 16] + proofs["gemma3", 16]),
        ("the programs of M12 on 16 + 16 tokens, the released server", t["gpt2", "one", "16x16"] + t["gemma3", "one", "16x16"]),
        ("the same with the patched server, and GPT-2 124M twice more (no change assumed)",
         3 * t["gpt2", "one", "16x16"] + t["gemma3", "one", "16x16"]),
        ("a batch of 8 requests of 16 + 16 tokens, both models", t["gpt2", "batch8", "16x16"] + t["gemma3", "batch8", "16x16"]),
        ("the executor: two requests of 512 + 512 tokens of the second model (an estimate)", 900.0),
        ("the full request, both models", t["gpt2", "one", "512x512"] + t["gemma3", "one", "512x512"]),
        ("serving both models with vLLM (an estimate, from the runs of M10)", 1800.0),
        ("between the proofs: starting each run, verifying, packing (an estimate, 60 s for each of 13 runs)", 780.0),
    ]
    print("== the list of part B in seconds on the machine (projected and estimated; see print_expected)")
    total = 0.0
    for what, seconds in rows:
        total += seconds
        print(f"   {seconds:>8,.0f} s  {what}")
    print(f"   {total:>8,.0f} s  in all: {total / 3600:.2f} machine-hours; with a margin of 30 %: {1.3 * total / 3600:.2f}")
    return total


AREAS = [
    ("the check: its code", ("crates/check/src/",)),
    ("the check: its tests", ("crates/check/tests/",)),
    ("the claim", ("crates/claim/",)),
    ("the two guest programs", ("crates/guest/", "crates/guest-gemma3/")),
    ("the two models' code", ("crates/model/", "crates/gemma3/")),
    ("the host side, natively", ("crates/host/",)),
    ("the SP1 side: commands and tests", ("crates/sp1/",)),
    ("the verifier: its code", ("crates/verifier/src/",)),
    ("the verifier: its tests and the two program files", ("crates/verifier/tests/", "crates/verifier/program.txt",
                                                        "crates/verifier-gemma3/")),
    ("the Python side", ("convert/",)),
    ("specifications", ("specs/",)),
    ("the patch to SP1's GPU server", ("patches/",)),
    ("scripts", ("scripts/",)),
    ("the cost model", ("model/",)),
    ("tracked test data", ("tests/",)),
    ("records, evidence and the log", ("research/",)),
    ("planning", ("plan/",)),
    ("the release's files", ("release/",)),
]


def touched(until="HEAD"):
    """What M12 touched, by area: files, lines added and removed, as `git diff --numstat BASELINE..until`
    counts them. A binary file counts as a file with no lines."""
    text = subprocess.run(["git", "-C", ROOT, "diff", "--numstat", f"{BASELINE}..{until}"],
                          check=True, capture_output=True, text=True).stdout
    rows = {name: [0, 0, 0] for name, _ in AREAS}
    rows["documents at the top and under docs/"] = [0, 0, 0]
    for line in text.splitlines():
        added, removed, path = line.split("\t")
        area = next((name for name, prefixes in AREAS if path.startswith(prefixes)), "documents at the top and under docs/")
        rows[area][0] += 1
        rows[area][1] += 0 if added == "-" else int(added)
        rows[area][2] += 0 if removed == "-" else int(removed)
    return rows


def print_touched(until):
    rows = touched(until)
    print(f"== what milestone M12 touched, by area: git diff --numstat {BASELINE[:7]}..{until} (derived)")
    print(f"   {'area':<52} {'files':>6} {'lines added':>12} {'removed':>9}")
    total = [0, 0, 0]
    for name, (files, added, removed) in rows.items():
        if files:
            print(f"   {name:<52} {files:>6d} {added:>12,d} {removed:>9,d}")
        total = [a + b for a, b in zip(total, (files, added, removed))]
    print(f"   {'in all':<52} {total[0]:>6d} {total[1]:>12,d} {total[2]:>9,d}")
    print("   nothing under SP1: its crates are pinned at =6.10.0 as before; the patch to its GPU server is a file of "
          "this repository, applied on the rented machine only")


def main():
    args = sys.argv[1:]
    if args[:1] == ["--touched"]:
        print_touched(args[1] if len(args) > 1 else "HEAD")
        return
    proofs = args[:1] == ["--proofs"]
    if proofs:
        args = args[1:]
    given = (args[0], args[0]) if args else (DEFAULT_RECORD, "research/runs/M12-exit-test.md")
    if not os.path.exists(given[0]):
        sys.exit(f"{given[1]}: no such record")
    runs, programs = parse(given[0])
    if proofs and not runs and not os.path.samefile(given[0], DEFAULT_RECORD):
        # A record of further machines holds no executor run: those of part A are in the record of the exit test.
        runs, programs = parse(DEFAULT_RECORD)
    if not runs:
        sys.exit(f"{given[1]}: no run of scripts/m12-runs.sh (at commit cc8f146)")
    if proofs:
        load("m12_proofs").main(given[0], given[1], runs)
        return
    print_runs(runs, programs, given[1])
    print_outside(runs)
    print_expected(runs)
    print_cost(runs)


if __name__ == "__main__":
    main()
