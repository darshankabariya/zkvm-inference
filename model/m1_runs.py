#!/usr/bin/env python3
"""Figures derived from the recorded run of milestone M1, research/runs/M1-exit-test.md.

Run: python3 -I model/m1_runs.py [file]

Nothing is typed in here: every input is read from a file, by default the recorded transcript. The
file may also be the output of scripts/m1-exit-test.sh alone, which calls this script on its own
output; such a file has no commands under `/usr/bin/time -l`, and that part is then left out.
"measured" marks a value copied from it (a figure a command printed about its own run); "derived"
marks arithmetic done here (grades: README.md). It prints

- the wall time and the largest resident set of every command the transcript shows under
  `/usr/bin/time -l`, the memory also in GB;
- the top-token agreement of the two attempts as percentages, recomputed from the counts, their
  difference, and where each stands against the 80 % of the M1 stop rule (plan/BUILD-PLAN.md);
- how many logits the NumPy and the Rust implementation were compared on.
"""

import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M1-exit-test.md")
STOP_RULE_PERCENT = 80          # plan/BUILD-PLAN.md, stop rule of M1
GB = 1e9

RE_TIMED = re.compile(r"^\$ /usr/bin/time -l (.*)$")
RE_REAL = re.compile(r"^\s*([0-9.]+) real\s")
RE_RSS = re.compile(r"^\s*(\d+)\s+maximum resident set size")
RE_FIDELITY = re.compile(r"^FIDELITY top-token agreement.*: (\d+) of (\d+) = ([0-9.]+) %")
RE_TOTAL = re.compile(r"^total sequences (\d+) positions (\d+) logits (\d+)")
RE_REPLY = re.compile(r"^SECONDARY greedy replies of (\d+) tokens: (\d+) of (\d+) prompts identical")


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_TRANSCRIPT
    with open(path, encoding="utf-8") as f:
        lines = f.read().split("\n")

    runs, current = [], None
    fidelity, totals, replies = [], [], []
    for line in lines:
        # The time and memory lines of a command are the first ones after it, possibly several
        # blocks further down: the exit test is shown in pieces.
        m = RE_TIMED.match(line)
        if m:
            current = {"command": m.group(1)}
            runs.append(current)
        elif current is not None and "real" not in current and RE_REAL.match(line):
            current["real"] = float(RE_REAL.match(line).group(1))
        elif current is not None and "rss" not in current and RE_RSS.match(line):
            current["rss"] = int(RE_RSS.match(line).group(1))
        if RE_FIDELITY.match(line):
            fidelity.append(tuple(RE_FIDELITY.match(line).groups()))
        if RE_TOTAL.match(line):
            totals.append(tuple(int(v) for v in RE_TOTAL.match(line).groups()))
        if RE_REPLY.match(line):
            replies.append(tuple(int(v) for v in RE_REPLY.match(line).groups()))
    if len(fidelity) != 2 or not totals:
        sys.exit(f"{path}: not output of the M1 exit test (FIDELITY lines: {len(fidelity)})")

    if runs:
        print("== wall time and largest resident set of every timed command (measured; GB = 10^9 bytes, derived)")
        for r in runs:
            if "real" not in r or "rss" not in r:
                sys.exit(f"{path}: no time or memory line after: {r['command']}")
            command = r["command"] if len(r["command"]) <= 60 else r["command"][:57] + "..."
            print(f"  {r['real']:7.2f} s  {r['rss']:>13,d} bytes = {r['rss'] / GB:4.2f} GB  {command}")

    print("== top-token agreement with the float reference, teacher-forced, every position of the prompt set "
          "(sections: research/runs/M1-exit-test.md)")
    (a2, n2, p2), (a1, n1, p1) = fidelity          # the transcript shows attempt 2 first (section 5)
    a1, n1, a2, n2 = int(a1), int(n1), int(a2), int(n2)
    for label, a, n, printed in (("attempt 1 (section 6), head matrix with one scale per row", a1, n1, p1),
                                 ("attempt 2 (section 5), the scheme of SPEC-0003", a2, n2, p2)):
        pct = 100.0 * a / n
        if f"{pct:.2f}" != printed:
            sys.exit(f"the transcript prints {printed} % for {a} of {n}")
        side = "below" if pct < STOP_RULE_PERCENT else "not below"
        print(f"  {label}: {a} of {n} (measured) = {pct:.2f} % (derived); {n - a} positions differ = "
              f"{100.0 * (n - a) / n:.2f} %; {side} the {STOP_RULE_PERCENT} % of the stop rule")
    print(f"  attempt 2 over attempt 1: {a2 - a1} more positions agree = "
          f"{100.0 * a2 / n2 - 100.0 * a1 / n1:.2f} percentage points (derived)")
    fired = 100.0 * a1 / n1 < STOP_RULE_PERCENT and 100.0 * a2 / n2 < STOP_RULE_PERCENT
    print(f"  stop rule of M1 (below {STOP_RULE_PERCENT} % after two attempts): {'FIRES' if fired else 'does not fire'}")
    for (tokens, same, n), label in zip(replies, ("attempt 2", "attempt 1")):
        print(f"  {label}, greedy replies of {tokens} tokens identical to the float model's: {same} of {n} (measured)")

    print("== logits on which the NumPy and the Rust implementation were compared (from the 'total' lines)")
    for seqs, positions, count in totals:
        print(f"  {seqs} sequence(s), {positions} positions: {count:,d} logits (measured)")
    print(f"  together: {sum(t[2] for t in totals):,d} logits (derived)")


if __name__ == "__main__":
    main()
