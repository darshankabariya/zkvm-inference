#!/usr/bin/env python3
"""Roadmap item 4: the fidelity check of the inference-proofs benchmark (its RFC-0018, FI-3 to FI-6) and the
grade of its Fidelity petal (FM-1 to FM-7), worked out for the integer GPT-2 124M from the matched prefixes that
scripts/fidelity-gate.py measured. The definition, as read, is in research/evidence/benchmark-fidelity-gate.md.

Run: python3 -I model/fidelity_gate.py [record] [--check]

Nothing measured is typed in here. Read from the record, by default research/runs/fidelity-gate.md: the lines that
scripts/fidelity-gate.py prints (SCORES for each row and control, in the level file's order of the controls; ALPHA
and EXACT_UP_TO, the test's settings; SLOTS, the requests at a time of the benchmark's fidelity run; SAME), and the
table under "## What the benchmark published", the benchmark's own figures, with the decoding policy of the claim.

The arithmetic is this repository's own, written from the RFC's text, not from the benchmark's code:
- FI-4, A over B on the same prompts: d_i = a_i - b_i, and p is the share of the 2^n sign vectors s with
  sum(s_i d_i) >= sum(d_i), ties counted (n is fixed, so the sum orders the vectors as the mean does). Only the exact
  test is done here, for n <= EXACT_UP_TO; the vectors are visited in the order of a Gray code, one sign changed per
  step. "A scores above B" when p < ALPHA.
- FI-5, the bar: among the damaged controls above which every honest control scores, the one with the highest
  mean. On a tie of means the first in the level file's order; the RFC does not say, and a tie is printed. No such
  control: no bar, and FIDELITY is undecided.
- FI-6: FIDELITY is held if the row scores above the bar, failed if the bar scores above the row, undecided
  otherwise.
- The petal: T_green = (mean(rerun) + mean(Q8_0)) / 2 and T_upper = (mean(Q8_0) + mean(Q4_K_M)) / 2. A row is
  shown above T when FI-4's test on d_i = 2 s_i - (a_i + b_i) gives p < ALPHA, a and b the scores of T's two
  controls. FM-1, FIDELITY failed: Failed. FM-2, undecided: Not decided. FM-3, a decoding policy other than exact
  match: Partly met. FM-4, a threshold missing: Partly met. FM-5, shown above T_green and SLOTS 1: Met. FM-6, shown
  above T_upper: Mostly met. FM-7, otherwise: Partly met.

With --check it also sets each of its figures beside the benchmark's in the record and exits 1 if one is neither the
same double nor within half a unit of the last digit the benchmark printed, if a word differs, or if this machine's
replies are not the sessions' claimed outputs.

Grades (README.md): the matched prefixes are measured, copied from the record; the means, p-values, thresholds,
states and the petal's grade are derived here; the benchmark's figures in the record are asserted.
"""

import os
import re
import sys
from fractions import Fraction

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RECORD = os.path.join(ROOT, "research", "runs", "fidelity-gate.md")
ROWS = ("laptop", "sessions")


def fail(message):
    sys.exit(f"fidelity_gate: {message}")


def read(path):
    """The record's lines SCORES, ALPHA, EXACT_UP_TO, SLOTS and SAME, and its table of published figures."""
    text = open(path, encoding="utf-8").read()
    scores, settings = {}, {}
    for line in text.splitlines():
        words = line.split()
        if not words:
            continue
        if words[0] == "SCORES" and len(words) > 4:
            if words[1] in scores:
                fail(f"{path}: two lines SCORES {words[1]}")
            scores[words[1]] = (words[2], words[3], [int(w) for w in words[4:]])
        elif words[0] in ("ALPHA", "EXACT_UP_TO", "SLOTS", "SAME") and len(words) >= 2:
            settings[words[0]] = words[1:]
    part = text.split("\n## What the benchmark published\n", 1)
    if len(part) != 2:
        fail(f"{path}: no section '## What the benchmark published'")
    published = {}
    for line in part[1].split("\n## ", 1)[0].splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if line.startswith("|") and len(cells) >= 2 and not set(cells[0]) <= set("-: ") and cells[0] != "Figure":
            published[cells[0]] = cells[1].strip("`")
    for name in ROWS:
        if name not in scores:
            fail(f"{path}: no line SCORES {name}")
    for key in ("ALPHA", "EXACT_UP_TO", "SLOTS", "SAME"):
        if key not in settings:
            fail(f"{path}: no line {key}")
    sizes = {len(s) for _, _, s in scores.values()}
    if len(sizes) != 1:
        fail(f"{path}: the rows do not have the same number of prompts")
    return scores, settings, published


def p_value(d, exact_up_to):
    """FI-4's p for the differences d: the share of the sign vectors whose signed sum is at least sum(d)."""
    n = len(d)
    if n > exact_up_to:
        fail(f"{n} prompts: above {exact_up_to} the RFC's test draws vectors at random, which this script does not do")
    target = total = sum(d)
    signs, hits = [1] * n, 1  # the vector of all plus signs gives the observed sum itself
    for k in range(1, 1 << n):
        j = (k & -k).bit_length() - 1  # Gray code: the sign that changes at step k
        total -= 2 * signs[j] * d[j]
        signs[j] = -signs[j]
        hits += total >= target
    return Fraction(hits, 1 << n)


def above(a, b, exact_up_to):
    return p_value([x - y for x, y in zip(a, b)], exact_up_to)


def mean(s):
    return Fraction(sum(s), len(s))


def work(scores, settings):
    alpha = Fraction(settings["ALPHA"][0])
    exact_up_to = int(settings["EXACT_UP_TO"][0])
    slots = int(settings["SLOTS"][0])
    controls = [(name, kind, recipe, s) for name, (kind, recipe, s) in scores.items() if kind != "row"]
    honest = [c for c in controls if c[1] == "honest"]
    damaged = [c for c in controls if c[1] == "damaged"]
    tests = {(h[0], d[0]): above(h[3], d[3], exact_up_to) for d in damaged for h in honest}
    beaten = [d for d in damaged if all(tests[(h[0], d[0])] < alpha for h in honest)]
    bar, tie = None, False
    for d in beaten:  # the level file's order: a later control replaces the bar only with a higher mean
        if bar is None or mean(d[3]) > mean(bar[3]):
            bar = d
    if bar is not None:
        tie = sum(mean(d[3]) == mean(bar[3]) for d in beaten) > 1

    def control(recipe):
        found = [c for c in honest if c[2] == recipe]
        return found[0] if len(found) == 1 else None

    anchors = {"T_green": (control("rerun"), control("quantize:Q8_0")),
               "T_upper": (control("quantize:Q8_0"), control("quantize:Q4_K_M"))}
    rows = {}
    for name in ROWS:
        s = scores[name][2]
        out = {"mean": mean(s), "n": len(s)}
        if bar is None:
            out["state"], out["p_above"], out["p_below"] = "undecided", None, None
        else:
            out["p_above"], out["p_below"] = above(s, bar[3], exact_up_to), above(bar[3], s, exact_up_to)
            out["state"] = ("held" if out["p_above"] < alpha else
                            "failed" if out["p_below"] < alpha else "undecided")
        for t, (a, b) in anchors.items():
            if a is None or b is None:
                out[t] = None
                continue
            d = [2 * x - (y + z) for x, y, z in zip(s, a[3], b[3])]
            p = p_value(d, exact_up_to)
            out[t] = ((mean(a[3]) + mean(b[3])) / 2, p, p < alpha)
        rows[name] = out
    return {"alpha": alpha, "slots": slots, "controls": controls, "tests": tests, "bar": bar, "tie": tie,
            "rows": rows, "anchors": anchors}


def grade(row, policy, slots):
    """FM-1 to FM-7, in the RFC's order."""
    if row["state"] == "failed":
        return "Failed", "FM-1"
    if row["state"] == "undecided":
        return "Not decided", "FM-2"
    if policy != "exact match":
        return "Partly met", "FM-3"
    if row["T_green"] is None or row["T_upper"] is None:
        return "Partly met", "FM-4"
    if row["T_green"][2] and slots == 1:
        return "Met", "FM-5"
    if row["T_upper"][2]:
        return "Mostly met", "FM-6"
    return "Partly met", "FM-7"


def f(x, digits=4):
    return f"{float(x):.{digits}f}"


def p(x):
    return f"{float(x):.6g} ({x.numerator}/{x.denominator})" if x.denominator > 1 else str(x)


def main():
    args = [a for a in sys.argv[1:] if a != "--check"]
    path = args[0] if args else RECORD
    scores, settings, published = read(path)
    r = work(scores, settings)
    policy = published.get("decoding policy of the claim")
    if policy is None:
        fail(f"{path}: the table of published figures has no row 'decoding policy of the claim'")
    n = len(scores["laptop"][2])
    same = settings["SAME"]

    print(f"The benchmark's fidelity check on its GPT-2 rung, {n} prompts, alpha {f(r['alpha'], 2)}; record: "
          f"{os.path.relpath(path, ROOT)}")
    print("Matched prefix (FI-3), measured; mean, derived:")
    for name, (kind, recipe, s) in scores.items():
        print(f"  {name:22s} {kind:8s} {recipe:16s} mean {f(mean(s)):>9s}   {' '.join(map(str, s))}")
    print(f"  this machine's replies equal the sessions' claimed outputs, token for token: {' '.join(same)}")
    print("FI-5: each honest control above each damaged one (p, derived):")
    for (h, d), pv in r["tests"].items():
        print(f"  {h:12s} above {d:22s} p = {p(pv)}{'' if pv < r['alpha'] else '   not above'}")
    bar = r["bar"]
    if bar is None:
        print("  the bar: none (no damaged control has every honest control above it)")
    else:
        print(f"  the bar: {bar[0]}, mean {f(mean(bar[3]))}{' (a tie of means; the first in the level file)' if r['tie'] else ''}")
    for name in ROWS:
        row = r["rows"][name]
        label = "this machine's replies" if name == "laptop" else "the sessions' claimed outputs"
        print(f"Row {name} ({label}): mean {f(row['mean'])}")
        if bar is not None:
            print(f"  FI-6: p above the bar {p(row['p_above'])}, p below the bar {p(row['p_below'])}: "
                  f"FIDELITY {row['state']}")
        else:
            print("  FI-6: FIDELITY undecided (no bar)")
        for t in ("T_green", "T_upper"):
            if row[t] is None:
                print(f"  {t}: none (a control of it is missing)")
            else:
                value, pv, shown = row[t]
                print(f"  {t} = {f(value)}: p = {p(pv)}, {'shown above' if shown else 'not shown above'}")
        word, rule = grade(row, policy, r["slots"])
        print(f"  the petal: {word} ({rule}; decoding policy {policy}; SLOTS {r['slots']})")

    if "--check" not in sys.argv[1:]:
        return
    row = r["rows"]["sessions"]
    mine = {f"mean of {c[0]}": mean(c[3]) for c in r["controls"]}
    mine.update({
        "bar": bar[0] if bar else "none", "mean of the bar": mean(bar[3]) if bar else None,
        "prompts": n, "mean of the row": row["mean"],
        "p above the bar": row["p_above"], "p below the bar": row["p_below"], "FIDELITY": row["state"],
        "T_upper": row["T_upper"][0], "p above T_upper": row["T_upper"][1],
        "above T_upper": "shown" if row["T_upper"][2] else "not shown",
        "T_green": row["T_green"][0], "p above T_green": row["T_green"][1],
        "above T_green": "shown" if row["T_green"][2] else "not shown",
        "the petal": grade(row, policy, r["slots"])[0],
    })
    bad = 0
    print("Check: each figure derived here beside the benchmark's (the row of the sessions' claimed outputs)")
    for key, theirs in published.items():
        if key == "decoding policy of the claim":
            continue
        if key not in mine:
            fail(f"the table of published figures has a row '{key}' that this script does not derive")
        ours = mine[key]
        if isinstance(ours, str) or ours is None:
            ok = str(ours) == theirs
        else:
            places = len(theirs.split(".")[1]) if "." in theirs else 0
            ok = (float(ours) == float(theirs)  # a figure printed in full as a double
                  or abs(Fraction(ours) - Fraction(theirs)) <= Fraction(1, 2 * 10 ** places))
        bad += not ok
        shown = ours if isinstance(ours, (str, int)) or ours is None else f"{float(ours):.12g}"
        print(f"  {key:28s} benchmark {theirs:20s} here {shown}{'' if ok else '   DIFFERS'}")
    laptop, sessions = scores["laptop"][2], scores["sessions"][2]
    if laptop != sessions or same[0] != same[-1]:
        bad += 1
        print("  this machine's replies are not the sessions' claimed outputs   DIFFERS")
    if bad:
        fail(f"{bad} of the figures differ from the benchmark's")
    print("Check passed: every figure is the benchmark's, and this machine's row is the sessions' row.")


if __name__ == "__main__":
    main()
