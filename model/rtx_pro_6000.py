#!/usr/bin/env python3
"""GPT-2 124M on one NVIDIA RTX PRO 6000 Blackwell Server Edition, beside machine 3 of milestone M12 (one NVIDIA
L40S): the time of each proof, the speed-ups, the serving time and the multiple of serving cost.

Run: python3 -I model/rtx_pro_6000.py [RECORD]

Nothing measured is typed in here. Read, through model/m12_proofs.py (the parser of the machine's log of
scripts/m12-gpu-all.sh) and model/serving.py:
- research/runs/rtx-pro-6000-gpt2.md (or RECORD): the runs of `scripts/m12-gpu-all.sh --gpt2-only`, the proof files
  the machine listed, its serving run of GPT-2 124M, and the GPU-hours the rental billed (the table under
  "## GPU-hours"); a record of one machine, with no heading `## Machine N: `;
- research/runs/M12-full-requests.md: the runs and the serving run of its machine 3, which made the release's proof
  of GPT-2 124M with the same program, script, settings (R5) and GPU server;
- the prover gas of each program from the records of M7 and M12 (model/m12_stage2.py), and the multiple that
  README.md led with until 14 Dec 2026 (RESULTS.md, "Status", since), M9's proof over the serving run of
  research/runs/serving-time.md (model/serving.py).

Grades (README.md): the times are measured, one proof of each run; every ratio, rate and multiple is derived. The
two machines differ in more than the card: the CPUs, the container's quota, the memory and the driver. Machines with
the same card differed by up to 1.33 times on the control (research/runs/M12-full-requests.md, "What machine 3
measured"), so one run on each places this card in a band, and gives no exact figure for the card. A multiple is of
one request proved alone, on 512 + 512 tokens, over the time to serve one such reply with vLLM at full load on the
same machine. No security claim.
"""

import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
RECORD = os.path.join(ROOT, "research", "runs", "rtx-pro-6000-gpt2.md")
BASE = os.path.join(ROOT, "research", "runs", "M12-full-requests.md")
BASE_MACHINE = 3
MODEL = "gpt2"
NAME = "GPT-2 124M"


def load(name):
    sys.path.insert(0, HERE)
    try:
        return __import__(name)
    finally:
        sys.path.pop(0)


def gpu_hours(path):
    """The rows of the table under "## GPU-hours": (what, GPU-hours), the GPU-hours a number in the last cell."""
    rows, inside = [], False
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("## "):
                inside = line.strip() == "## GPU-hours"
                continue
            if inside and line.startswith("|"):
                cells = [c.strip() for c in line.strip().strip("|").split("|")]
                try:
                    rows.append((cells[0], float(cells[-1].replace(",", "").strip("*"))))
                except ValueError:
                    pass  # the header and its rule
    return rows


RE_STEM = re.compile(r"^\s+(gpu-\S+): [\d.,]+ s from `Proving with mode`")
RE_KIND = re.compile(r"^\s+a (core shard|normalize proof|compress proof)[^:]*: ([\d,]+) permits, held ([\d.,]+) s; "
                     r"before its `Proving shard` ([\d.,]+) s")
KINDS = ("core shard", "normalize proof", "compress proof")


def permit_kinds(path):
    """{proof's stem: {kind: (permits, seconds held, seconds of it before `Proving shard`)}}, from the output of
    `model/m5_proof.py --permits` that a record quotes under each proof."""
    out, stem = {}, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            m = RE_STEM.match(line)
            if m:
                stem = m.group(1)
                continue
            m = RE_KIND.match(line)
            if m and stem:
                out.setdefault(stem, {})[m.group(1)] = (int(m.group(2).replace(",", "")),
                                                        float(m.group(3).replace(",", "")),
                                                        float(m.group(4).replace(",", "")))
            elif not line.startswith("    "):
                stem = None
    return out


def cpu_line(run):
    c = run.get("container")
    if not c:
        return "no samples of the container"
    return (f"the container used {float(c['mean_cpus']):.2f} CPUs on average of its quota of {run.get('cpu_quota', '?')}, "
            f"held back in {int(c['throttled_periods']):,d} of {int(c['periods']):,d} periods")


def main(path):
    proofs, serving, stage2 = load("m12_proofs"), load("serving"), load("m12_stage2")
    shown = os.path.relpath(path, ROOT)
    runs, served = proofs.parse_machines(path)
    runs = [r for r in runs if r["machine"] is None]
    base_runs, base_served = proofs.parse_machines(BASE)
    base_runs = [r for r in base_runs if r["machine"] == BASE_MACHINE]
    if not runs:
        sys.exit(f"{shown}: no run of scripts/m12-gpu-all.sh (at commit cc8f146) with a verified proof")
    part_a, _ = stage2.parse(stage2.DEFAULT_RECORD)
    old = stage2.before()

    print(f"{NAME} on one RTX PRO 6000 Blackwell Server Edition ({shown}) and on machine 3 of M12, one L40S "
          f"(research/runs/M12-full-requests.md)")
    print("Times measured, one proof of each run, each verified on its machine; ratios and rates derived.")
    rows = [("the smallest proof (a synthetic model)", "m12-smallest"),
            ("the control: the program before M12, 16 + 16 tokens", "control"),
            ("the full request: the program of M12, 512 + 512 tokens", "full")]
    found = {}
    for title, key in rows:
        r, b = proofs.find(runs, key, MODEL), proofs.find(base_runs, key, MODEL)
        found[key] = (r, b)
        if not r:
            print(f"  {title}: no proof in {shown}")
            continue
        line = f"  {title}: {r['prove_s']:,.3f} s here"
        if b:
            line += f", {b['prove_s']:,.3f} s on machine 3: machine 3's time over this card's {b['prove_s'] / r['prove_s']:.3f}"
        print(line)
        if key == "m12-smallest":
            continue
        c = proofs.counts(r, part_a, old)
        if c:
            line = f"      {r['prove_s'] / c[1] * 1e9:.3f} s per 10^9 PGU here ({c[1]:,d} PGU)"
            if b:
                line += f", {b['prove_s'] / c[1] * 1e9:.3f} on machine 3"
            print(line)
        print(f"      here: {cpu_line(r)}")
        if b:
            print(f"      machine 3: {cpu_line(b)}")
        if r.get("proof"):
            print(f"      the proof file: {r['proof']['bytes']:,d} bytes")
        k = permit_kinds(path).get(r.get("proof", {}).get("stem"), {})
        kb = permit_kinds(BASE).get(b.get("proof", {}).get("stem"), {}) if b else {}
        for kind in KINDS:
            if kind in k and kind in kb:
                (n, held, before), (nb, held_b, before_b) = k[kind], kb[kind]
                print(f"      the GPU permit for a {kind} ({n:,d} here, {nb:,d} there): held {held:.1f} s here, {before:.1f} s of it "
                      f"before `Proving shard`; {held_b:.1f} s and {before_b:.1f} s on machine 3: machine 3's over this card's "
                      f"{held_b / held:.3f}")

    control, base_control = found["control"]
    full, base_full = found["full"]
    if control and base_control and control.get("proof") and base_control.get("proof"):
        k = permit_kinds(path).get(control["proof"]["stem"], {})
        kb = permit_kinds(BASE).get(base_control["proof"]["stem"], {})
        if "core shard" in k and "core shard" in kb:
            core = kb["core shard"][1] / k["core shard"][1]
            print()
            print(f"Projected, not measured: if every part of a proof gained here what the control's core shards gained "
                  f"({core:.3f} times), and none more, a proof would take machine 3's time over {core:.3f}: the control "
                  f"{base_control['prove_s'] / core:,.0f} s", end="")
            print(f", the full request {base_full['prove_s'] / core:,.0f} s" if base_full else "", end="")
            print(f". The control took {control['prove_s']:,.3f} s.")
    print()
    print("The multiple of serving cost: the full request proved alone over one reply of 512 + 512 tokens served with")
    print("vLLM at full load on the same machine (derived)")
    here = proofs.serving_of(served.get(None, {}).get(NAME))
    there = proofs.serving_of(base_served.get(BASE_MACHINE, {}).get(NAME))
    if isinstance(here, str):
        print(f"  this card: {here}: no multiple")
    else:
        print(f"  this card: b = {here[0]:.4e} GPU-seconds per reply at max_num_seqs {here[1]}, the faster of "
              f"{', '.join(str(x) for x in here[2])}")
    if not isinstance(there, str):
        print(f"  machine 3: b = {there[0]:.4e} at max_num_seqs {there[1]}")
        if not isinstance(here, str):
            print(f"  served: machine 3's GPU-seconds per reply over this card's {there[0] / here[0]:.3f}")
    if full and not isinstance(here, str):
        print(f"  multiple on this card: {full['prove_s']:,.3f} s / {here[0]:.4e} s = {serving.sci(full['prove_s'] / here[0])}")
    if base_full and not isinstance(there, str):
        line = f"  multiple on machine 3: {base_full['prove_s']:,.3f} s / {there[0]:.4e} s = {serving.sci(base_full['prove_s'] / there[0])}"
        if full and not isinstance(here, str):
            line += f"; this card's over machine 3's {(full['prove_s'] / here[0]) / (base_full['prove_s'] / there[0]):.3f}"
        print(line)
    m9 = stage2.old_proofs()[MODEL, 512]
    earlier_runs, _, _ = serving.parse(serving.DEFAULT_RECORD)
    earlier = serving.serving_b(earlier_runs)[512][0]
    print(f"  the first design's lowest multiple of {NAME} (README.md's until 14 Dec 2026, RESULTS.md's since): "
          f"{m9:,.3f} s (M9's proof, the program before M12) / {earlier:.4e} s "
          f"(research/runs/serving-time.md, another machine) = {serving.sci(m9 / earlier)}: another program, and its "
          "proof and serving run were made on two machines")

    print()
    print("GPU-hours (D-014: no price)")
    for title, key in rows[1:]:
        r = found[key][0]
        if r:
            print(f"  {title}: {r['prove_s'] / 3600:.3f} GPU-hours of proving (derived)")
    billed = gpu_hours(path)
    for what, hours in billed:
        print(f"  billed: {what}: {hours:.3f} GPU-hours (measured, the rental's record)")
    if billed:
        print(f"  billed in all: {sum(h for _, h in billed):.3f} GPU-hours")


if __name__ == "__main__":
    given = sys.argv[1] if len(sys.argv) > 1 else RECORD
    if not os.path.exists(given):
        sys.exit(f"{given}: no such record")
    main(given)
