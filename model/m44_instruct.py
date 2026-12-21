#!/usr/bin/env python3
"""Milestone M44's figures: Llama 3.1 8B Instruct, the model of the inference-proofs benchmark's rung of Llama 3.1 8B,
made ready on this project's side, on the laptop (research/runs/M44-instruct-8b.md).

    python3 -I model/m44_instruct.py              # the record, research/runs/M44-instruct-8b.md
    python3 -I model/m44_instruct.py RECORD       # another copy of it

What it checks, and exits naming what does not hold:
- the description descriptions/llama-3.1-8b-instruct.txt: its fields those of descriptions/llama-3.1-8b.txt but
  the model's name, so the two models have one shape;
- the weights file: its size the one SPEC-0005's section 5.2 gives for the description's sizes with 1,024 positions
  (model/m31_llama3_8b.py's rule), its SHA-256 the one the record's conversion gives, and R made on it with this
  description;
- the controls of the build: GPT-2 124M's and Llama 3.2 1B's R made on the laptop are the roots that M32's H200
  machine made of the same files (research/runs/M32-h200.md);
- the request of 16 + 16 tokens: its witness was made (the command's line RESULT model_witness_alone).

What it derives:
- the float model's parameters from the description's sizes, and the integer file's storage a parameter: the int8
  entries alone, and with the int32 scales, shifts and gains; the tables of exp, SiLU and the rotation are left out,
  as they hold no weight (the benchmark's figure 20, "mean storage bits per active weight, block scales included",
  STANDARD.md section 4.2);
- the time R takes on the benchmark's machine for this model, projected: the laptop's time times each of the two
  ratios of M32's H200 machine (15 CPUs) to the laptop, for GPT-2 124M and Llama 3.2 1B, the two models timed on
  both. The benchmark's machine is not M32's (its standard asks one H200, at least 15 CPUs on its NUMA node and 23
  in all, asserted); the range is projected, not measured.

- the inference-proofs benchmark's top-token fidelity check (its STANDARD.md, sections 7.3, 7.4 and 8.4, at commit
  195e53901c5a4967284a401d26d66d1c1aec3e12), from the per-reply counts the record copies (lines SCORE: the matches and
  positions, at fresh positions and at all, each counted by the benchmark's own code on the top tokens): the pooled
  figure and its bootstrap interval, the bar (the damaged control with the highest figure), the paired one-sided
  sign-flip tests, exact for 15 prompts, of the row over the bar and of the bar over the row, the thresholds T_green
  and T_upper and the tests over them, and the grade of section 8.4; once with the benchmark's own top tokens for the
  controls (its stored scores, asserted) and once with the run's own for the controls it scored. The arithmetic is
  this repository's own, written from the standard's text. The record's section 5 holds the lines SCORE: the
  row's from the run on the rented machine of the adapter's rehearsal (source run), the controls' from the benchmark's
  stored scores (source benchmark); with none, this part prints nothing.

No security claim is made here. Llama 3.1 8B Instruct, Llama 3.1 8B and Llama 3.2 1B are Meta's models, released under
Meta's Llama 3.1 and Llama 3.2 Community License Agreements; whoever runs scripts/m30-setup.sh is bound by them.
"""
import hashlib
import importlib.util
import math
import os
import random
import re
import sys
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M44-instruct-8b.md")
M32_RECORD = os.path.join(ROOT, "research", "runs", "M32-h200.md")
DESC = os.path.join(ROOT, "descriptions", "llama-3.1-8b-instruct.txt")
BASE_DESC = os.path.join(ROOT, "descriptions", "llama-3.1-8b.txt")
WEIGHTS = "out/llama3-8b-instruct-int.bin"      # the weights file, as the record names it


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M31 = load("m31_llama3_8b")

GPT2_BYTES = 128057104             # GPT-2 124M's integer weights file (research/runs/M32-h200.md)
LLAMA1B_BYTES = 1239057356         # Llama 3.2 1B's (research/runs/M30-llama3.md)

RE_ROOT = re.compile(r"^RESULT model_root R=([0-9a-f]{64}) sha256=([0-9a-f]{64}) file_bytes=(\d+) log_n=(\d+) "
                     r"columns=(\d+) streamed=(\S+) commit_s=([\d.]+) peak_rss_MB=([\d.]+) .*description_sha256=([0-9a-f]{64})")
RE_SHA = re.compile(r"^([0-9a-f]{64})  (\S+)$")
RE_WITNESS = re.compile(r"^RESULT model_witness_alone T=(\d+) threads=(\d+) seconds=([\d.]+) peak_rss_MB=([\d.]+)$")
RE_SCORE = re.compile(r"^SCORE source=(benchmark|run) set=(\S+) prompt=(\d+) fresh_matches=(\d+) fresh=(\d+) "
                      r"matches=(\d+) positions=(\d+)$")
RE_DIFFER = re.compile(r"^DIFFER set=(\S+) positions=(\d+) of=(\d+)$")

ROW = "zkvm-inference"                                     # the row's id, which seeds its interval (an assumption)
HONEST = ("reference-2", "q8_0", "q4_k_m")                  # the level's rerun, Q8_0 and Q4_K_M
DAMAGED = ("q3_k_s", "q2_k", "drop-every-4th-block", "smaller-model")
ALPHA = 0.05                                               # the level's fidelity constants (asserted)
EXACT_UP_TO = 20
PROMPTS = 15                                               # 3 sessions of 5 prompts


def fail(msg):
    sys.exit(f"m44_instruct: {msg}")


def fields(path):
    """A description's fields, its comments left out."""
    with open(path, encoding="utf-8") as f:
        return [l for l in f.read().splitlines() if l.strip() and not l.startswith("#")]


def sha256_of(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def parts(s, n_ctx=M31.N_CTX):
    """SPEC-0005, section 5.2, by kind: the int8 entries, the int32 values of the three tables, and the other int32
    values (the multipliers, shifts and score factors of the quantisation, the norms' gains and epsilons)."""
    d_att = s["H"] * s["dh"]
    r1 = d_att + 2 * s["G"] * s["dh"]
    tables = s["n_exp"] + s["n_silu"] + n_ctx * s["dh"]
    other = s["L"] * (r1 + 2 * s["F"] + 4 * s["d"] + 3 * s["H"] + s["G"] + 6) + 3 * s["d"] + 2 * s["V"] + 3
    n8 = s["L"] * (r1 * s["d"] + s["d"] * d_att + 3 * s["d"] * s["F"]) + (2 - s["tied"]) * s["V"] * s["d"]
    if M31.HEADER_BYTES + 4 * (tables + other) + n8 != M31.file_bytes(s, n_ctx):
        fail("the parts of the file do not add up to model/m31_llama3_8b.py's size")
    return {"int8": n8, "tables": tables, "other": other}


def parameters(s):
    """The float model's parameters: its matrices, its embedding (and head, if untied) and its norms' gains."""
    d_att = s["H"] * s["dh"]
    per_block = d_att * s["d"] + 2 * s["G"] * s["dh"] * s["d"] + s["d"] * d_att + 3 * s["d"] * s["F"] + 2 * s["d"]
    return s["L"] * per_block + (2 - s["tied"]) * s["V"] * s["d"] + s["d"]


def parse(path):
    roots, shas, witness = {}, {}, []
    with open(path, encoding="utf-8") as f:
        for line in f.read().splitlines():
            line = line.strip()
            m = RE_ROOT.match(line)
            if m:
                roots[int(m.group(3))] = {"R": m.group(1), "sha256": m.group(2), "log_n": int(m.group(4)),
                                          "columns": int(m.group(5)), "seconds": float(m.group(7)),
                                          "peak_MB": float(m.group(8)), "description": m.group(9)}
                continue
            m = RE_SHA.match(line)
            if m:
                shas[m.group(2)] = m.group(1)
                continue
            m = RE_WITNESS.match(line)
            if m:
                witness.append({"T": int(m.group(1)), "seconds": float(m.group(3)), "peak_MB": float(m.group(4))})
    return roots, shas, witness


def report(path):
    if [l for l in fields(DESC) if not l.startswith("model ")] != \
            [l for l in fields(BASE_DESC) if not l.startswith("model ")]:
        fail("the Instruct model's description differs from Llama 3.1 8B's in more than its name")
    s = M31.description_sizes(DESC)
    size = M31.file_bytes(s)
    p = parts(s)
    n = parameters(s)
    laptop, shas, witness = parse(path)
    h200, _, _ = parse(M32_RECORD)
    for b, name in ((GPT2_BYTES, "GPT-2 124M"), (LLAMA1B_BYTES, "Llama 3.2 1B")):
        if b not in laptop or b not in h200:
            fail(f"no root of {name}'s file on the laptop and on M32's machine")
        if laptop[b]["R"] != h200[b]["R"]:
            fail(f"{name}: the laptop's R is not the one M32's machine made of the same file")
    if size not in laptop:
        fail(f"no root of a file of {size:,d} bytes, SPEC-0005's size for the description")
    mine = laptop[size]
    if shas.get(WEIGHTS) != mine["sha256"]:
        fail("the file R was made on is not the one the conversion wrote")
    if mine["description"] != sha256_of(DESC):
        fail("R was not made with descriptions/llama-3.1-8b-instruct.txt")
    if not any(w["T"] == 32 for w in witness):
        fail("no witness of the request of 16 + 16 tokens")

    bits8 = 8 * p["int8"] / n
    bits = (8 * p["int8"] + 32 * p["other"]) / n
    bits_file = 8 * size / n
    print("Llama 3.1 8B Instruct's integer weights file (SPEC-0005, section 5.2; derived from the description):")
    print(f"  float model's parameters: {n:,d}")
    print(f"  file: {size:,d} bytes = {M31.HEADER_BYTES} + 4 x {p['tables'] + p['other']:,d} + {p['int8']:,d}; "
          f"its SHA-256 {mine['sha256']}")
    print(f"  int8 entries {p['int8']:,d}; int32 scales, shifts and gains {p['other']:,d}; int32 of the tables "
          f"{p['tables']:,d}")
    print(f"  bits a parameter: the int8 entries alone {bits8:.4f}; with the scales, shifts and gains {bits:.4f}; "
          f"the whole file {bits_file:.4f}")

    print("R on the laptop (measured) and on M32's H200 machine, 15 CPUs (measured), by tensor model-root:")
    ratios = []
    for b, name in ((GPT2_BYTES, "GPT-2 124M"), (LLAMA1B_BYTES, "Llama 3.2 1B")):
        r = h200[b]["seconds"] / laptop[b]["seconds"]
        ratios.append(r)
        print(f"  {name}: laptop {laptop[b]['seconds']:.3f} s, M32's machine {h200[b]['seconds']:.3f} s; "
              f"ratio {r:.3f} (derived); the same R on both")
    print(f"  Llama 3.1 8B Instruct: laptop {mine['seconds']:.3f} s ({mine['seconds'] / 60:.1f} min), "
          f"{mine['columns']} columns at 2^{mine['log_n']}, {mine['peak_MB']:,.1f} MB at peak; R {mine['R']}")
    lo, hi = min(ratios) * mine["seconds"], max(ratios) * mine["seconds"]
    print(f"  on the benchmark's machine, projected: {lo:,.0f} to {hi:,.0f} s ({lo / 60:.1f} to {hi / 60:.1f} min), "
          "the laptop's time times the two ratios; it assumes that machine commits as M32's did")
    w = [x for x in witness if x["T"] == 32][0]
    print(f"Witness of the request of 16 + 16 tokens, on the laptop's CPUs (measured): {w['seconds']:.3f} s, "
          f"{w['peak_MB']:,.1f} MB at peak")
    fidelity(path)
    return 0


def scores_of(path):
    """{(source, set): [(fresh_matches, fresh, matches, positions)] in prompt order} and {set: (differ, of)}."""
    found, differ = {}, {}
    with open(path, encoding="utf-8") as f:
        for line in f.read().splitlines():
            m = RE_SCORE.match(line.strip())
            if m:
                rows = found.setdefault((m.group(1), m.group(2)), [])
                if int(m.group(3)) != len(rows):
                    fail(f"the counts of {m.group(1)} {m.group(2)} are not in prompt order")
                rows.append(tuple(int(m.group(k)) for k in range(4, 8)))
                continue
            m = RE_DIFFER.match(line.strip())
            if m:
                differ[m.group(1)] = (int(m.group(2)), int(m.group(3)))
    for key, rows in found.items():
        if len(rows) != PROMPTS or any(not 0 <= fm <= fr <= pos and fm <= ma <= pos for fm, fr, ma, pos in rows):
            fail(f"{key}: not {PROMPTS} replies of counts that hold together")
    return found, differ


def agreement(row):
    """STANDARD.md 7.3: one reply's score, its matches at fresh positions over its fresh positions, exact."""
    return Fraction(row[0], row[1])


def percent(rows):
    """7.4: the matches at fresh positions over the fresh positions, pooled over the replies, in percent."""
    return sum(r[0] for r in rows) / sum(r[1] for r in rows) * 100


def interval(ident, rows, resamples=10_000, tail=250):
    """7.4: the 95 % bootstrap interval of the pooled figure: 10,000 resamples of the replies with replacement by
    random.Random(seed).choices, seed the first 8 big-endian bytes of sha256("fidelity-interval" 0x00 id); the
    251st to the 9,750th sorted resample figure."""
    seed = int.from_bytes(hashlib.sha256(b"fidelity-interval\x00" + ident.encode()).digest()[:8], "big")
    draw = random.Random(seed).choices
    found = sorted(percent(draw(rows, k=len(rows))) for _ in range(resamples))
    return found[tail], found[resamples - tail - 1]


def sign_flip_p(diffs):
    """7.3: the share of the 2^n sign vectors whose sum is at least the observed sum (ties count), exact for
    n <= 20; the differences scaled to integers by one positive factor, which changes no p."""
    if len(diffs) > EXACT_UP_TO:
        fail("more prompts than the exact test takes")
    scale = math.lcm(*(d.denominator for d in diffs))
    ints = [int(d * scale) for d in diffs]
    observed = sum(ints)
    hits = 0
    for mask in range(1 << len(ints)):
        if sum(-d if mask >> i & 1 else d for i, d in enumerate(ints)) >= observed:
            hits += 1
    return hits / (1 << len(ints))


def above(a, b):
    """7.3: p of "a scores above b", each a list of replies' counts on the same prompts in the same order."""
    return sign_flip_p([agreement(x) - agreement(y) for x, y in zip(a, b)])


def threshold(a, b):
    """8.4: T = (mean(a) + mean(b)) / 2 in percent, each mean over the replies' scores; and the pairs' sums."""
    sums = [agreement(x) + agreement(y) for x, y in zip(a, b)]
    return float(sum(sums, Fraction(0)) / (2 * len(sums)) * 100), sums


def shown_above(rows, sums):
    """8.4: p of "the row is shown above T", the test of 7.3 on d_i = 2 s_i - (a_i + b_i)."""
    return sign_flip_p([2 * agreement(x) - s for x, s in zip(rows, sums)])


def grade(row, controls):
    """8.4 on the controls given, {set: rows}: (the bar, its figure, p row over bar, p bar over row, {T: (value, p)},
    the grade). FIDELITY (7.3) holds when the row scores above the bar, fails when the bar scores above the row."""
    bar = max((s for s in DAMAGED if s in controls), key=lambda s: Fraction(sum(r[0] for r in controls[s]),
                                                                          sum(r[1] for r in controls[s])))
    p_row, p_bar = above(row, controls[bar]), above(controls[bar], row)
    steps = {}
    for name, (x, y) in (("T_green", ("reference-2", "q8_0")), ("T_upper", ("q8_0", "q4_k_m"))):
        if x in controls and y in controls:
            value, sums = threshold(controls[x], controls[y])
            steps[name] = (value, shown_above(row, sums))
    if p_row >= ALPHA:
        state = "Failed" if p_bar < ALPHA else "Not decided"
    elif "T_green" in steps and steps["T_green"][1] < ALPHA:
        state = "Met"
    elif "T_upper" in steps and steps["T_upper"][1] < ALPHA:
        state = "Mostly met"
    elif len(steps) < 2:
        state = "Partly met (a threshold missing)"
    else:
        state = "Partly met"
    return bar, percent(controls[bar]), p_row, p_bar, steps, state


def fidelity(path):
    found, differ = scores_of(path)
    if not found:
        return False
    row = found.get(("run", ROW))
    if row is None or any(r[3] != 512 for r in row):
        fail(f"no counts of the row's {PROMPTS} replies of 512 tokens from the run")
    print("The benchmark's top-token check of the Instruct model's integer replies (STANDARD.md 7.3, 7.4, "
          "8.4; counts measured, every figure derived here):")
    lo, hi = interval(ROW, row)
    loops = sum(r[3] - r[1] for r in row) / sum(r[3] for r in row) * 100
    print(f"  the row: {sum(r[0] for r in row):,d} of {sum(r[1] for r in row):,d} fresh positions = {percent(row):.3f} %, "
          f"interval {lo:.2f} to {hi:.2f} (seeded by the id {ROW!r}); every position "
          f"{sum(r[2] for r in row) / sum(r[3] for r in row) * 100:.3f} %; loop share {loops:.1f} %")
    print("  per reply: " + ", ".join(f"{float(agreement(r)) * 100:.1f}" for r in row))
    for source, label in (("benchmark", "the benchmark's own top tokens for the controls (its stored scores, asserted)"),
                          ("run", "the run's own top tokens for the controls it scored")):
        controls = {s: rows for (src, s), rows in found.items() if src == source and s != ROW}
        if not any(s in controls for s in DAMAGED):
            continue
        print(f"  with {label}:")
        for s in ("reference",) + HONEST + DAMAGED:
            if s in controls:
                print(f"    {s:22s} {percent(controls[s]):7.3f} %  (mean per reply "
                      f"{float(sum(map(agreement, controls[s]), Fraction(0)) / PROMPTS) * 100:.3f} %)")
        bar, bar_pct, p_row, p_bar, steps, state = grade(row, controls)
        print(f"    the bar: {bar}, {bar_pct:.3f} %; the row above it p = {p_row:.6f}, the bar above the row p = {p_bar:.6f}")
        for name, (value, p) in steps.items():
            print(f"    {name} = {value:.3f} %: the row shown above it p = {p:.6f}")
        print(f"    grade (section 8.4): {state}")
    if differ:
        print("  the run's top token against the benchmark's stored one, on the controls' replies (measured):")
        for s, (d, n) in differ.items():
            print(f"    {s:22s} {d:5d} of {n:,d} positions differ, {d / n * 100:.3f} %")
    return True


def main(argv):
    path = argv[1] if len(argv) > 1 else DEFAULT_RECORD
    if not os.path.exists(path):
        fail(f"no file {path}")
    return report(path)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
