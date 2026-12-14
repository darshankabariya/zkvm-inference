#!/usr/bin/env python3
"""Figures derived from the runs of milestone M7 (plan/BUILD-PLAN.md, "Milestones M7 and M8"): the
checked guest in SP1's executor on the requests of 16 + 16 and 512 + 512 tokens of GPT-2 124M, with
the program of milestone M3 and after each change of M7.

Run: python3 -I model/m7_guest.py [file]

Nothing measured is typed in here, except the figure the plan compares the last program with, the
prover gas of the request of 512 + 512 tokens at milestone M3, which is read again from
research/runs/M3-exit-test.md by model/m2_guest.py and must equal the run of the program of M3 in
the file. The measured inputs are read from a file, by default the recorded transcript
research/runs/M7-exit-test.md. The file is cut into steps at its headings `### Step NAME: ...`; a
step holds what scripts/m7-runs.sh or scripts/m7-keccak.sh (at commit cc8f146) printed for one program. In a step, every
`RESULT execute` line belongs to the command that ran it (`$ COMMAND execute ...`), and the program
of that command is the last `PROGRAM` line that the same command printed (`$ COMMAND program`).
"measured" marks a value copied from the file; "derived" marks arithmetic done here (grades:
README.md).

The steps of the record: `m3`, the program of milestone M3, the baseline; `1`, the digest of the
hints by SP1's Poseidon2 (decision D-011); `1k`, the same program with the digest of the hints by
Keccak-256, the second candidate that D-011 asks M7 to measure, never the recorded program; `2`, the
digest of the logits by the same Poseidon2 sponge; `3...`, the code outside the products tuned,
one step per change. Each step is compared with the step it changed: `1` and `1k` with `m3`, `2`
with `1`, a step `3x` with the step before it in the file.

What it prints:
- the runs: the program, cycles and prover gas of each request;
- each change against the step it changed, and every step against the program of M3;
- D-011's condition: Poseidon2 must lower the gas of the full request by at least 10 % against
  SHA-256 over the same hints; and Keccak-256 against Poseidon2 over the same hints;
- the stop rule of M7: the gas of the full request after the changes must be below the gas of M3;
- where the cycles and the hashing go with the last program, by region of the cycle tracker.
No security claim follows from any of it: these are counts of one program in SP1's executor.
"""

import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M7-exit-test.md")
M3_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M3-exit-test.md")
D011_MIN_SAVING = 0.10          # plan/DECISIONS.md, D-011: at least 10 % less gas on the full request
SIZES = ((16, 16), (512, 512))

RE_STEP = re.compile(r"^### Step (\S+): (.*)$")
RE_COMMAND = re.compile(r"^\$ (\S+) (\S+)")
RE_PROGRAM = re.compile(r"^PROGRAM bytes=(\d+) sha256=([0-9a-f]{64})$")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M2 = load("m2_guest")
M0 = load("m0_sp1")


def parse(path):
    """[(name, title, [run, ...])], in the order of the file. A run: the program, the fields of its
    RESULT line and its regions and syscalls."""
    steps, programs = [], {}
    command, kind, pending = None, None, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = RE_STEP.match(line)
            if m:
                steps.append((m.group(1), m.group(2), []))
                command = kind = pending = None
                continue
            m = RE_COMMAND.match(line)
            if m:
                command, kind = m.group(1), m.group(2)
                pending = {"regions": {}, "syscalls": {}} if kind == "execute" else None
                continue
            m = RE_PROGRAM.match(line)
            if m and kind == "program":
                programs[command] = (int(m.group(1)), m.group(2))
                continue
            if pending is None or not steps:
                continue
            m = M2.RE_REGION.match(line)
            if m:
                pending["regions"][m.group(1)] = int(m.group(2))
                continue
            m = M2.RE_SYSCALL.match(line)
            if m:
                pending["syscalls"][m.group(1)] = int(m.group(2))
                continue
            m = M2.RE_RESULT.match(line)
            if m:
                fields = dict(kv.split("=", 1) for kv in m.group(1).split())
                if fields.get("mode") != "checked":
                    continue
                if command not in programs:
                    sys.exit(f"{path}: a run of {command} with no PROGRAM line of it before")
                steps[-1][2].append({
                    "program": programs[command],
                    "size": (int(fields["prompt"]), int(fields["reply"])),
                    "cycles": int(fields["cycles"]),
                    "gas": int(fields["gas"]),
                    "hints_bytes": int(fields["hints_bytes"]),
                    "regions": pending["regions"],
                    "syscalls": pending["syscalls"],
                })
                pending = None
    return steps


def by_size(runs):
    out = {}
    for run in runs:
        if run["size"] in out:
            sys.exit(f"two runs of {run['size']} in one step")
        out[run["size"]] = run
    return out


def short(program):
    size, sha = program
    return f"{size:,d} bytes {sha[:8]}...{sha[-4:]}"


def pct(new, old):
    return 100.0 * (new - old) / old


def base_of(name, names):
    """The step a step changed."""
    if name in ("1", "1k"):
        return "m3"
    if name == "2":
        return "1"
    i = names.index(name)
    return [n for n in names[:i] if n != "1k"][-1]


def m3_record():
    """(cycles, gas) of the request of 512 + 512 tokens in mode checked at milestone M3."""
    runs, _ = M2.parse(M3_TRANSCRIPT)
    for run in runs:
        if run.get("mode") == "checked" and run.get("prompt") == "512" and "cycles" in run:
            return int(run["cycles"]), int(run["gas"])
    sys.exit("research/runs/M3-exit-test.md has no run of 512 + 512 tokens in mode checked")


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_TRANSCRIPT
    steps = parse(path)
    names = [name for name, _, _ in steps]
    table = {name: by_size(runs) for name, _, runs in steps}
    titles = {name: title for name, title, _ in steps}
    for need in ("m3", "1"):
        if need not in table:
            sys.exit(f"{path}: no step {need}")
    for name in names:
        for size in SIZES:
            if size not in table[name]:
                sys.exit(f"{path}: step {name} has no run of {size[0]} + {size[1]} tokens")

    print("== the runs, mode checked (program, cycles and PGU measured)")
    print(f"   {'step':<5} {'program':<26} {'16 + 16 cycles':>15} {'16 + 16 PGU':>15} "
          f"{'512 + 512 cycles':>17} {'512 + 512 PGU':>16}")
    for name in names:
        a, b = table[name][(16, 16)], table[name][(512, 512)]
        if a["program"] != b["program"]:
            sys.exit(f"step {name}: the two requests ran different programs")
        print(f"   {name:<5} {short(a['program']):<26} {a['cycles']:>15,d} {a['gas']:>15,d} "
              f"{b['cycles']:>17,d} {b['gas']:>16,d}")
    for name in names:
        print(f"   {name}: {titles[name]}")

    print()
    print("== each change against the step it changed, and against the program of M3 (derived)")
    for name in names[1:]:
        base = base_of(name, names)
        parts = []
        for size in SIZES:
            new, old, m3 = table[name][size], table[base][size], table["m3"][size]
            text = (f"{size[0]} + {size[1]}: cycles {pct(new['cycles'], old['cycles']):+.2f} %, "
                    f"gas {pct(new['gas'], old['gas']):+.2f} % against {base}")
            if base != "m3":
                text += (f"; cycles {pct(new['cycles'], m3['cycles']):+.2f} %, "
                         f"gas {pct(new['gas'], m3['gas']):+.2f} % against m3")
            parts.append(text)
        print(f"   {name}: " + "\n      ".join(parts))

    full_m3 = table["m3"][(512, 512)]
    record = m3_record()
    print()
    print("== the program of M3 against its record")
    same = (full_m3["cycles"], full_m3["gas"]) == record
    print(f"   step m3, 512 + 512: {full_m3['cycles']:,d} cycles, {full_m3['gas']:,d} PGU (measured); "
          f"research/runs/M3-exit-test.md: {record[0]:,d} cycles, {record[1]:,d} PGU (measured): "
          f"{'the same' if same else 'DIFFERENT'}")
    if not same:
        sys.exit("the baseline of this file is not the record of M3")

    print()
    print("== D-011: the digest of the hints by Poseidon2 against SHA-256 over the same hints, request of 512 + 512 tokens")
    p2 = table["1"][(512, 512)]
    saving = (full_m3["gas"] - p2["gas"]) / full_m3["gas"]
    print(f"   gas: {full_m3['gas']:,d} PGU with SHA-256 (step m3), {p2['gas']:,d} with Poseidon2 (step 1): "
          f"{100 * saving:.2f} % less (derived)")
    print(f"   D-011's condition, at least {100 * D011_MIN_SAVING:.0f} % less: "
          f"{'met' if saving >= D011_MIN_SAVING else 'NOT MET'}")
    hb = p2["hints_bytes"]
    print(f"   per byte of hints ({hb:,d} bytes): {(full_m3['gas'] - p2['gas']) / hb:.3f} PGU and "
          f"{(full_m3['cycles'] - p2['cycles']) / hb:.3f} cycles less (derived; the whole run's "
          f"difference over the bytes of the hints, the only thing that changed)")
    saved_per_byte = (full_m3["gas"] - p2["gas"]) / hb
    sha_m0 = M0.recorded_rates()["hash_gas_per_byte"]
    print(f"   beside milestone M0, where SHA-256 of 100 MB took {sha_m0:.3f} PGU per byte (model/m0_sp1.py): "
          f"{sha_m0 - saved_per_byte:.3f} PGU per byte left for Poseidon2, {(sha_m0 - saved_per_byte) / sha_m0:.3f} "
          f"of SHA-256 (derived from two runs, so an estimate of the hash alone, not a measurement of it)")
    hh_old, hh_new = full_m3["regions"].get("hash-hints"), p2["regions"].get("hash-hints")
    if hh_old and hh_new:
        print(f"   region hash-hints: {hh_old:,d} cycles with SHA-256, {hh_new:,d} with Poseidon2 "
              f"(measured): {hh_old / hb:.3f} and {hh_new / hb:.3f} cycles per byte (derived)")
    calls = p2["syscalls"].get("POSEIDON2")
    if calls:
        print(f"   POSEIDON2 calls: {calls:,d} (measured); 1 + bytes / 24 rounded up = "
              f"{1 + -(-hb // 24):,d} (derived)")
    if "1k" in table:
        k = table["1k"][(512, 512)]
        print()
        print("== Keccak-256 against Poseidon2 over the same hints (step 1k against step 1), request of 512 + 512 tokens")
        print(f"   gas: {k['gas']:,d} PGU with Keccak-256, {p2['gas']:,d} with Poseidon2: Keccak-256 "
              f"{pct(k['gas'], p2['gas']):+.2f} % (derived); cycles {pct(k['cycles'], p2['cycles']):+.2f} %")
        print(f"   against SHA-256 (step m3): Keccak-256 {pct(k['gas'], full_m3['gas']):+.2f} % gas")
        hk = k["regions"].get("hash-hints")
        if hk:
            print(f"   region hash-hints: {hk:,d} cycles with Keccak-256 (measured): {hk / k['hints_bytes']:.3f} "
                  f"cycles per byte (derived)")
        better = k["gas"] < p2["gas"]
        print(f"   Keccak-256 measures better than Poseidon2: {'YES, decide D-011 again' if better else 'no'}")

    last = [n for n in names if n != "1k"][-1]
    final = table[last][(512, 512)]
    tuned = [n for n in names if n.startswith("3")]
    if "2" in table and tuned:
        print()
        print(f"== change 3 as a whole: step {tuned[-1]} against step 2 (derived)")
        for size in SIZES:
            new, old = table[tuned[-1]][size], table["2"][size]
            print(f"   {size[0]} + {size[1]}: cycles {pct(new['cycles'], old['cycles']):+.2f} %, "
                  f"gas {pct(new['gas'], old['gas']):+.2f} %")
    print()
    print(f"== the stop rule of M7: the gas of the full request after the changes (step {last}) below that of M3")
    print(f"   {final['gas']:,d} PGU against {full_m3['gas']:,d}: {pct(final['gas'], full_m3['gas']):+.2f} % "
          f"(derived): {'below' if final['gas'] < full_m3['gas'] else 'NOT BELOW: stop and report'}")
    print(f"   cycles: {final['cycles']:,d} against {full_m3['cycles']:,d}: "
          f"{pct(final['cycles'], full_m3['cycles']):+.2f} % (derived)")

    print()
    print(f"== where the cycles of the full request go, step {last} beside step m3 (regions measured, shares derived)")
    top = ["hash-weights", "load-weights", "hash-hints", "derive-seed", "forward", "argmax",
           "logits-digest", "commit"]
    print(f"   {'region':<24} {'m3 cycles':>15} {'share':>7} {last + ' cycles':>15} {'share':>7}")
    for region in top:
        old, new = full_m3["regions"].get(region, 0), final["regions"].get(region, 0)
        print(f"   {region:<24} {old:>15,d} {100 * old / full_m3['cycles']:>6.2f}% {new:>15,d} "
              f"{100 * new / final['cycles']:>6.2f}%")
    inner = sorted((r for r in final["regions"] if r.startswith("other-")),
                   key=lambda r: -final["regions"][r])
    print("   inside forward, the code outside the products, largest first:")
    for region in inner:
        old, new = full_m3["regions"].get(region, 0), final["regions"][region]
        print(f"   {region:<24} {old:>15,d} {100 * old / full_m3['cycles']:>6.2f}% {new:>15,d} "
              f"{100 * new / final['cycles']:>6.2f}%")
    old_sum = sum(full_m3["regions"].get(r, 0) for r in inner)
    new_sum = sum(final["regions"][r] for r in inner)
    print(f"   {'the regions above':<24} {old_sum:>15,d} {100 * old_sum / full_m3['cycles']:>6.2f}% "
          f"{new_sum:>15,d} {100 * new_sum / final['cycles']:>6.2f}%")


if __name__ == "__main__":
    main()
