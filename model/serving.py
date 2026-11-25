#!/usr/bin/env python3
"""The multiple of serving cost of GPT-2 124M (docs/00-question.md): the seconds of proving of one reply,
measured at milestones M5 and M6, over the GPU-seconds to serve one reply, measured with vLLM on the same
model of card (research/runs/serving-time.md).

Run: python3 -I model/serving.py [file] [--proofs record]
     python3 -I model/serving.py --design1

Nothing measured is typed in here. The serving side is read from a file, by default the record
research/runs/serving-time.md; the file may also be a log of scripts/serve-gpt2.py, or what
scripts/serve-gpt2-gpu.sh leaves, put together in one file. Read from it: the lines `RESULT full-load` and
`SUMMARY single` that scripts/serve-gpt2.py prints, and the samples of nvidia-smi, lines of the form
`2026/11/23 18:03:30.612, 0 %, 0 MiB`. A line `SUMMARY single` belongs to the level of concurrency
(max_num_seqs) of the last `RESULT full-load` line above it. A line that is the same as an earlier one,
to its last digit, is taken once. The proving side is the line `RESULT prove` of each compressed proof of
GPT-2 124M made on a GPU, read from the records of milestones M5 and M6 by model/m5_proof.py, which is
imported, not copied. With --proofs the proving side is read from that record instead, for example that of
milestone M8 (research/runs/M8-exit-test.md), whose proofs are of another program: the multiples are then
those of its proofs, and the serving side, the same model of card, stays. A record with several proofs of one
request, as that of milestone M9 (research/runs/M9-exit-test.md), gets a multiple for each of them, in the
order of the record; the time of one request served alone and the ratios between requests are then left out
for that request.

Grades (README.md): "measured" for a value copied from a file, "derived" for arithmetic done here.

What it prints:
- for each request and each level of concurrency tried: the timed runs, the GPU-seconds per served reply
  at full load (one GPU, so the wall time of a run over its replies) and the reply tokens per second;
- b, the GPU-seconds per reply of the yardstick, taken at the faster of the levels tried, and beside it
  the mean over every timed run of every level;
- the seconds of proving of the proof of the same request, and the multiple, proving over serving;
- the time of one request served alone, which is not the yardstick, and proving over it;
- how busy the GPU was in the samples, for each stretch in which a model was in GPU memory.

With --design1 it prints instead what design 1, the forward pass as ordinary code with no check, would take to
prove the full request on the same card, and its multiple: a projection, since design 1 was neither run on that
request nor proved. Its cycles are the projection of model/m2_guest.py from the recorded run of milestone M2, its
prover gas those cycles at the PGU per cycle of that run; the rates are the cycles and the gas per second of
proving of each proof of the full request in the records of milestones M6 and M8 (research/runs/M6-exit-test.md,
research/runs/M8-exit-test.md), whose counts model/m5_proof.py pairs with them. The assumptions are printed with
it.

What the multiple is and is not. The proving time is that of SP1's prover alone: the reply, the hints and
the key were made before it and are not in it. The serving time is of the float GPT-2 124M in bfloat16,
the proof is of the integer GPT-2 124M of SPEC-0003: the same architecture and size, not the same
arithmetic.
"""

import importlib.util
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_RECORD = os.path.join(HERE, "..", "research", "runs", "serving-time.md")
PROOF_RECORDS = [os.path.join(HERE, "..", "research", "runs", name)
                 for name in ["M5-exit-test.md", "M6-exit-test.md"]]
# The proofs of the full request whose rates the projection of design 1 uses: the programs of M3 and M7.
DESIGN1_RECORDS = [os.path.join(HERE, "..", "research", "runs", name)
                   for name in ["M6-exit-test.md", "M8-exit-test.md"]]

FULL = (512, 512)        # the request of the yardstick (docs/00-question.md)

RE_FULL = re.compile(r"^RESULT full-load (.*)$")
RE_SINGLE = re.compile(r"^SUMMARY single (.*)$")
RE_SAMPLE = re.compile(r"^(\d{4}/\d\d/\d\d \d\d:\d\d:\d\d\.\d+), (\d+) %, (\d+) MiB$")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def fields(text):
    return dict(item.split("=", 1) for item in text.split())


def parse(path):
    """(runs, singles, samples): runs {(n, level): [run]}, singles {(n, level): fields}, samples
    [(time, util, mib)], each in the order of the file."""
    if not os.path.exists(path):
        sys.exit(f"{path} does not exist")
    runs, singles, samples, seen, level = {}, {}, [], set(), None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = RE_FULL.match(line)
            if m:
                r = fields(m.group(1))
                level = int(r["max_num_seqs"])
                if line not in seen:
                    seen.add(line)
                    runs.setdefault((int(r["n"]), level), []).append(r)
                continue
            m = RE_SINGLE.match(line)
            if m:
                if level is None:
                    sys.exit(f"{path}: a line SUMMARY single before any line RESULT full-load")
                if (level, line) not in seen:
                    seen.add((level, line))
                    singles[(int(fields(m.group(1))["n"]), level)] = fields(m.group(1))
                continue
            m = RE_SAMPLE.match(line)
            if m:
                samples.append((m.group(1), int(m.group(2)), int(m.group(3))))
    return runs, singles, samples


def proving_times(records=None):
    """{n: [(prove_s, record), ...]} of the compressed proofs of GPT-2 124M made on a GPU, request n + n, in the
    records of milestones M5 and M6, or in the records given, in their order; a proof that a record prints
    twice, to the last digit, is one proof."""
    m5 = load("m5_proof")
    out = {}
    for path in records or PROOF_RECORDS:
        proofs, _ = m5.parse([path])
        for p in proofs:
            if (p["command"] == "prove" and p["prover"] == "cuda" and p["kind"] == "compressed"
                    and m5.is_gpt2(p) and p["public_values_bytes"] != "0" and p["prompt"] == p["reply"]):
                n = int(p["prompt"])
                entry = (float(p["prove_s"]), os.path.relpath(path, os.path.join(HERE, "..")))
                if entry not in out.setdefault(n, []):
                    out[n].append(entry)
    return out


def sci(x, digits=3):
    """2.51 x 10^6, the way the documents write it."""
    mantissa, exponent = f"{x:.{digits - 1}e}".split("e")
    return f"{mantissa} x 10^{int(exponent)}"


def per_reply(r):
    return float(r["wall_s"]) / int(r["requests"])


def check_runs(runs):
    for (n, level), rs in runs.items():
        for r in rs:
            if int(r["reply_tokens"]) != n * int(r["requests"]):
                sys.exit(f"n={n} max_num_seqs={level}: {r['reply_tokens']} reply tokens is not {n} per request")


def print_runs(runs):
    print("== serving GPT-2 124M at full load on one GPU (wall times, requests and tokens measured; the rest "
          "derived)")
    for (n, level), rs in sorted(runs.items()):
        walls = [float(r["wall_s"]) for r in rs]
        requests = int(rs[0]["requests"])
        mean = statistics.mean(walls)
        each = [per_reply(r) for r in rs]
        print(f"  {n} + {n} tokens, max_num_seqs {level}: {len(rs)} timed runs of {requests:,d} requests, "
              f"{int(rs[0]['reply_tokens']):,d} reply tokens each; wall time {min(walls):.3f} to {max(walls):.3f} s, "
              f"mean {mean:.3f} s")
        print(f"      {mean / requests:.4e} GPU-seconds per reply (runs {min(each):.4e} to {max(each):.4e}); "
              f"{n * requests / mean:,.0f} reply tokens and {requests / mean:,.1f} replies per second")


def serving_b(runs):
    """{n: (b at the faster level, that level, b as the mean of every run, runs, levels)}."""
    out = {}
    for n in sorted({n for n, _ in runs}):
        levels = sorted(level for m, level in runs if m == n)
        by_level = {level: statistics.mean(float(r["wall_s"]) for r in runs[(n, level)])
                    / int(runs[(n, level)][0]["requests"]) for level in levels}
        best = min(levels, key=lambda level: by_level[level])
        every = [per_reply(r) for level in levels for r in runs[(n, level)]]
        out[n] = (by_level[best], best, statistics.mean(every), len(every), levels)
    return out


def print_multiples(b, proofs, records=None):
    print("== b, the GPU-seconds per served reply, and the multiple of serving cost: seconds of proving over b "
          "(derived)")
    for n, (best, level, mean_all, count, levels) in b.items():
        print(f"  {n} + {n} tokens: b = {best:.4e} s at max_num_seqs {level}, the faster of "
              f"{', '.join(str(x) for x in levels)}; {mean_all:.4e} s over all {count} timed runs")
        if n not in proofs:
            print(f"      no proof of {n} + {n} tokens in {', '.join(os.path.basename(p) for p in records or PROOF_RECORDS)}")
            continue
        for prove, where in proofs[n]:
            print(f"      proved in {prove:.3f} s of proving (measured, {where}): multiple {sci(prove / best)} at the "
                  f"faster level, {sci(prove / mean_all)} over all runs")


def print_singles(singles, proofs):
    if not singles:
        return
    print("== one request served alone, a batch of one: not the yardstick, which serves at full load "
          "(mean of the runs measured; the rest derived)")
    for n in sorted({n for n, _ in singles}):
        means = [(level, float(s["mean_wall_s"]), s["runs"]) for (m, level), s in sorted(singles.items()) if m == n]
        mean = statistics.mean(x for _, x, _ in means)
        each = "; ".join(f"{x:.4f} s at max_num_seqs {level} ({runs} runs)" for level, x, runs in means)
        line = f"  {n} + {n} tokens: {each}; mean {mean:.4f} s"
        if n in proofs:
            line += f"; proving over it {sci(proofs[n][0] / mean)}"
        print(line)


def print_ratios(runs, b, singles, proofs):
    print("== ratios (derived)")
    for n, (best, level, _, _, levels) in b.items():
        others = [x for x in levels if x != level]
        walls = [float(r["wall_s"]) for r in runs[(n, level)]]
        line = f"  {n} + {n} tokens: slowest over fastest timed run at max_num_seqs {level}: {max(walls) / min(walls):.3f}"
        for other in others:
            rs = runs[(n, other)]
            b_other = statistics.mean(float(r["wall_s"]) for r in rs) / int(rs[0]["requests"])
            line += f"; b at {level} over b at {other}: {best / b_other:.3f}"
        alone = [float(s["mean_wall_s"]) for (m, _), s in singles.items() if m == n]
        if alone:
            line += f"; one request alone over b: {statistics.mean(alone) / best:.1f}"
        print(line)
    ns = sorted(n for n in b if n in proofs)
    for small in ns:
        for large in ns:
            if small < large:
                print(f"  {large} + {large} tokens over {small} + {small}: serving (b) {b[large][0] / b[small][0]:.1f} "
                      f"times, proving {proofs[large][0] / proofs[small][0]:.2f} times")


def print_samples(samples):
    if not samples:
        return
    print("== the GPU in the samples of nvidia-smi, one about every second (measured; counts and averages "
          "derived)")
    stretches, current = [], None
    for s in samples:
        if s[2] > 0:
            if current is None:
                current = []
                stretches.append(current)
            current.append(s)
        else:
            current = None
    print(f"  {len(samples)} samples from {samples[0][0]} to {samples[-1][0]}; "
          f"{sum(len(x) for x in stretches)} of them with GPU memory in use, in {len(stretches)} stretches")
    for i, x in enumerate(stretches, 1):
        util = [u for _, u, _ in x]
        print(f"  stretch {i}, {x[0][0]} to {x[-1][0]}: {len(x)} samples, utilisation {statistics.mean(util):.1f} % "
              f"on average, 90 % or more in {sum(u >= 90 for u in util)}, 70 % or more in "
              f"{sum(u >= 70 for u in util)}, 0 % in {sum(u == 0 for u in util)}; at most {max(m for _, _, m in x):,d} MiB")
    util = [u for x in stretches for _, u, _ in x]
    if util:
        print(f"  all stretches: utilisation {statistics.mean(util):.1f} % on average, 90 % or more in "
              f"{sum(u >= 90 for u in util)} of {len(util)} samples. The stretches include loading the model, "
              f"warming up and the requests served alone, not only the timed runs")


def full_request_rates(records=None):
    """[(record, prove_s, cycles, gas)] of each compressed proof of GPT-2 124M of the full request made on a
    GPU in the records, with the cycles and prover gas of its program in SP1's executor, as
    model/m5_proof.py pairs them."""
    m5 = load("m5_proof")
    recorded, keys = m5.recorded_counts(), m5.program_keys()
    out = []
    for path in records or DESIGN1_RECORDS:
        proofs, _ = m5.parse([path])
        for p in proofs:
            if (p["command"] == "prove" and p["prover"] == "cuda" and p["kind"] == "compressed"
                    and m5.is_gpt2(p) and m5.request_of(p) == FULL):
                counts = m5.counts_of(p, recorded, keys)
                if counts is None:
                    sys.exit(f"{path}: a proof of the full request whose program has no recorded counts")
                out.append((os.path.relpath(path, os.path.join(HERE, "..")), float(p["prove_s"]), counts[0], counts[1]))
    if not out:
        sys.exit("no proof of the full request in the records")
    return out


def print_design1(b):
    """Design 1 on the full request, proved on the card of the proofs: projected."""
    n = FULL[0]
    if n not in b:
        sys.exit(f"no serving time of {n} + {n} tokens")
    best = b[n][0]
    m2 = load("m2_guest").recorded()
    cycles = m2["full_request_projected"]
    per_cycle = m2["gas"] / m2["cycles"]
    gas = cycles * per_cycle
    print(f"== design 1, the forward pass as ordinary code, on the request of {n} + {n} tokens, proved on the card "
          f"of the proofs (projected: design 1 was neither run on this request nor proved)")
    print(f"  cycles {cycles:.3e} (projected by model/m2_guest.py from the run of milestone M2, "
          f"{m2['prompt']} + {m2['reply']} tokens); prover gas {gas:.3e} PGU, at the {per_cycle:.4f} PGU per cycle "
          f"of that run ({m2['gas']:,d} PGU over {m2['cycles']:,d} cycles, measured)")
    times, ours = [], []
    for where, prove, c, g in full_request_rates():
        by_cycles, by_gas = cycles / (c / prove), gas / (g / prove)
        times += [by_cycles, by_gas]
        ours.append((where, prove, by_cycles, by_gas))
        print(f"  at the rate of the proof in {where}, {prove:.3f} s of proving of {c:,d} cycles and {g:,d} PGU "
              f"({c / prove:,.0f} cycles and {g / prove:,.0f} PGU per second; derived): {by_cycles:,.0f} s by cycles, "
              f"{by_gas:,.0f} s by gas")
    lo, hi = min(times), max(times)
    print(f"  design 1: {lo:,.0f} to {hi:,.0f} s of proving, {lo / 3600:.1f} to {hi / 3600:.1f} hours; multiple of "
          f"serving cost {sci(lo / best)} to {sci(hi / best)}, over b = {best:.4e} s (projected)")
    for where, prove, by_cycles, by_gas in ours:
        print(f"  beside the proof of design 2 in {where}, {prove:.3f} s (measured), multiple {sci(prove / best)}: "
              f"design 1 takes {lo / prove:.1f} to {hi / prove:.1f} times as long (projected)")
    print("  assumptions: design 1 proves at the cycles or the gas per second of design 2 on the same card; the PGU "
          "per cycle of the plain guest on the short request holds on the full one; the projection of cycles of "
          "model/m2_guest.py, with its own assumptions")


USAGE = "usage: python3 -I model/serving.py [file] [--proofs record] | --design1"


def main():
    args = sys.argv[1:]
    if args == ["--design1"]:
        runs, _, _ = parse(DEFAULT_RECORD)
        check_runs(runs)
        print("measured inputs: serving research/runs/serving-time.md; proving "
              f"{', '.join(os.path.relpath(r, os.path.join(HERE, '..')) for r in DESIGN1_RECORDS)}; the plain guest "
              "research/runs/M2-exit-test.md")
        print_design1(serving_b(runs))
        return
    records = None
    if "--proofs" in args:
        at = args.index("--proofs")
        if at + 1 >= len(args) or args[at + 1].startswith("-"):
            sys.exit(USAGE)
        records = [args[at + 1]]
        del args[at:at + 2]
    if len(args) > 1 or (args and args[0].startswith("-")):
        sys.exit(USAGE)
    path = args[0] if args else DEFAULT_RECORD
    shown = args[0] if args else "research/runs/serving-time.md"
    runs, singles, samples = parse(path)
    if not runs:
        sys.exit(f"{shown}: no RESULT full-load line")
    check_runs(runs)
    every = proving_times(records)
    if records and not every:
        sys.exit(f"{records[0]}: no compressed proof of GPT-2 124M made on a GPU")
    # The single proof of each request that has one; the others are shown in the multiples only.
    proofs = {n: v[0] for n, v in every.items() if len(v) == 1}
    print(f"measured inputs: serving {shown}; proving {', '.join(sorted({w for v in every.values() for _, w in v}))}")
    print_runs(runs)
    b = serving_b(runs)
    print_multiples(b, every, records)
    print_singles(singles, proofs)
    print_ratios(runs, b, singles, proofs)
    print_samples(samples)


if __name__ == "__main__":
    main()
