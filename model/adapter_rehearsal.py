#!/usr/bin/env python3
"""The benchmark adapter's rehearsal on one rented H200 (item 6 of plan/ROADMAP.md): its GPU-hours.

Run: python3 -I model/adapter_rehearsal.py

Everything it prints is derived from two files of this repository:
- research/runs/adapter-rehearsal.md: the seconds of each step of the adapter in the table under "## Steps"
  (measured, one run, 2 Dec 2026), and the GPU-hours billed for every start of a rented machine for item 6 in the
  table under "## GPU-hours" (measured, the rental's own record);
- plan/ROADMAP.md: the GPU-hours cap of item 6, "A benchmark adapter".

Costs are GPU-hours (D-014): no price is used. The proving time is of one machine and is set beside no other's
(machines differ: research/runs/M12-full-requests.md).
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RECORD = ROOT / "research" / "runs" / "adapter-rehearsal.md"
ROADMAP = ROOT / "plan" / "ROADMAP.md"


def table(text, heading):
    """The rows of the first table after a heading, each a list of its cells, header and rule left out."""
    start = text.index("\n" + heading + "\n") + len(heading) + 2
    rows = []
    for line in text[start:].splitlines():
        if line.startswith("## "):
            break
        if line.startswith("|"):
            rows.append([c.strip() for c in line.strip().strip("|").split("|")])
        elif rows:
            break
    return [r for r in rows[2:]]


def number(cell):
    return float(cell.replace(",", "").strip("*"))


def cap_of_item_6(text):
    m = re.search(r"\*\*6\. A benchmark adapter\.\*\*.*?\*GPU-hours cap:\* ([0-9.]+)", text, re.S)
    if not m:
        sys.exit("plan/ROADMAP.md: no GPU-hours cap found for item 6")
    return float(m.group(1))


def main():
    record = RECORD.read_text()
    steps = {r[0]: number(r[1]) for r in table(record, "## Steps")}
    starts = [(r[0], r[1], number(r[2])) for r in table(record, "## GPU-hours")]
    cap = cap_of_item_6(ROADMAP.read_text())

    print("The benchmark adapter on one rented H200, 2 Dec 2026 (research/runs/adapter-rehearsal.md)")
    for name in ("prove", "proving"):
        s = steps[name]
        print(f"  {name:<8} {s:>9,.3f} s = {s / 3600:.3f} GPU-hours of the one GPU (seconds measured; hours derived)")
    print()
    print("GPU-hours billed for each start of a rented machine for item 6 (measured):")
    for start, date, hours in starts:
        print(f"  start {start}, {date}: {hours:.3f}")
    total = sum(h for _, _, h in starts)
    print(f"  in all: {total:.3f} GPU-hours, {100 * total / cap:.0f} % of the item's cap of {cap:g} (derived)")


if __name__ == "__main__":
    main()
