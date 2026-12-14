#!/usr/bin/env python3
"""Figures derived from the tamper tests of milestone M4: the guest of the first prover in mode
checked, given inputs in which one thing was changed, in SP1's local executor.

Run: python3 -I model/m4_tamper.py [file]            figures of the recorded run
     python3 -I model/m4_tamper.py --control [file]  the control of the file against the recorded
                                                     run of its program: the record of milestone M3
                                                     for the program of M3, the record of milestone
                                                     M7 for one of M7's, the record of milestone M12
                                                     for the program it recorded (crates/verifier's
                                                     since M12); exits non-zero if they differ

Nothing measured is typed in here. The measured inputs are read from a file, by default the
recorded transcript research/runs/M4-exit-test.md; the file may also be the output of
scripts/m4-exit-test.sh (at commit cc8f146) alone, which calls this script on its own output. They are the lines
`CASE` and `TAMPER` that `intgpt2-sp1 tamper` prints about the cases it ran in the guest, the lines
`NATIVE` and `SWEEP` of the native command `intgpt2`, and the lines of /usr/bin/time. "measured"
marks a value copied from the file; "derived" marks arithmetic done here (grades: README.md).

What a case is: from a request that the guest accepts, one thing is changed, a weight, a prompt
token, a reply token or a hint, and the guest must stop for the reason the case expects
(crates/host/src/tamper.rs). A case that passes shows that this change was refused. It shows
nothing about changes that were not tried, and no security claim follows from any count below.

What it prints:
- the cases of the run: how many, how many passed, how many were to be refused and how many
  accepted, and which requirement of the guest refused how many;
- how far the guest ran before it stopped: the cycles of each case beside those of the control;
- the control against the run of milestone M3 on the same request (model/m2_guest.py parses that
  record; it is imported, not copied);
- the native sweeps: changed sets of hints tried and rejected, per sweep and in all;
- wall time and memory of the commands shown under /usr/bin/time, in seconds and in GB.
"""

import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M4-exit-test.md")
M3_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M3-exit-test.md")
M7_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M7-exit-test.md")
M12_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M12-exit-test.md")
M12_PROGRAMS = "## The guest programs of these runs"
M12_RUN = "## Mode checked, gpt2-one-16x16: "
GB = 1e9

RE_CASE = re.compile(
    r"^CASE (\d+) (pass|FAIL) (\S+) \| change: (.*) \| expected: (.*) \| native: (.*) \| guest: (.*) "
    r"\| cycles=(\d+) gas=(\d+) wall_s=([0-9.]+)")
RE_TAMPER = re.compile(r"^TAMPER cases=(\d+) passed=(\d+) failed=(\d+) guest_wall_s=([0-9.]+)")
RE_NATIVE = re.compile(r"^NATIVE cases=(\d+) passed=(\d+) failed=(\d+)")
RE_SWEEP_HEAD = re.compile(r"^sweep: (\d+) of (\d+) hinted values, each changed in (\d+) ways.*seed (\d+)")
RE_SWEEP_TOTAL = re.compile(r"^SWEEP total tried=(\d+) rejected_by_the_expected_check=(\d+) otherwise=(\d+)")
RE_CONFIG = re.compile(r"^config n_layer=(\d+) n_head=(\d+) n_embd=(\d+) n_ctx=\d+ vocab=(\d+) d_mlp=(\d+)")
RE_PROGRAM = re.compile(r"^PROGRAM bytes=(\d+) sha256=([0-9a-f]{64})")

# The requirement of the guest that refuses, by how the expected reason starts
# (`Display` of `Reason` in crates/host/src/tamper.rs).
REQUIREMENTS = [
    ("commitment:", "the SHA-256 of the weights file is the commitment of the claim"),
    ("hints: not a whole number", "the hints are a whole number of 32-bit values"),
    ("length of the hints:", "the hints have the number of values the request implies"),
    ("check:", "every hinted product passes its check"),
    ("top-token rule:", "every reply token is the top token of the logits before it"),
]


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def parse(path):
    """The cases in the guest, the TAMPER lines, the NATIVE lines and the sweeps of a file, in
    order. A file may hold more than one run of `intgpt2-sp1 tamper` (the exit test, and the exit
    test again inside the test suite); a run is the CASE lines up to its TAMPER line."""
    runs, cases, natives, sweeps, programs = [], [], [], [], []
    config, head = None, None
    if not os.path.exists(path):
        sys.exit(f"{path} does not exist; scripts/m4-exit-test.sh at commit cc8f146 makes a run")
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = RE_CASE.match(line)
            if m:
                cases.append({
                    "number": int(m.group(1)), "pass": m.group(2) == "pass", "name": m.group(3),
                    "change": m.group(4), "expected": m.group(5), "native": m.group(6),
                    "guest": m.group(7), "cycles": int(m.group(8)), "gas": int(m.group(9)),
                    "wall": float(m.group(10))})
                continue
            m = RE_TAMPER.match(line)
            if m:
                runs.append({"cases": cases, "count": int(m.group(1)), "passed": int(m.group(2)),
                             "failed": int(m.group(3)), "wall": float(m.group(4)), "config": config})
                cases = []
                continue
            m = RE_NATIVE.match(line)
            if m:
                natives.append(tuple(int(x) for x in m.groups()))
                continue
            m = RE_CONFIG.match(line)
            if m:
                config = tuple(int(x) for x in m.groups())
                continue
            m = RE_SWEEP_HEAD.match(line)
            if m:
                head = {"values": int(m.group(1)), "of": int(m.group(2)), "ways": int(m.group(3)),
                        "seed": int(m.group(4)), "config": config}
                continue
            m = RE_SWEEP_TOTAL.match(line)
            if m and head is not None:
                head.update({"tried": int(m.group(1)), "rejected": int(m.group(2)), "otherwise": int(m.group(3))})
                sweeps.append(head)
                head = None
                continue
            m = RE_PROGRAM.match(line)
            if m:
                programs.append((int(m.group(1)), m.group(2)))
    return runs, natives, sweeps, programs


def gpt2_run(runs, path):
    """The run of the cases that the figures are about: the one whose control executed the most
    cycles. A file may also hold runs on the small synthetic models; the run on GPT-2 124M is far
    longer than any of them."""
    if not runs:
        sys.exit(f"{path}: no TAMPER line; scripts/m4-exit-test.sh at commit cc8f146 makes a run")
    return max(runs, key=lambda run: control_of(run)["cycles"])


def control_of(run):
    found = [c for c in run["cases"] if c["name"] == "control"]
    if len(found) != 1:
        sys.exit("the run has no case called control")
    return found[0]


def m3_checked_run():
    """Cycles and prover gas of the request of 16 + 16 tokens in mode checked, from the record of
    milestone M3 (measured there)."""
    every, _ = load("m2_guest").parse(M3_TRANSCRIPT)
    for x in every:
        if x.get("mode") == "checked" and x.get("gas") != "off" and (x["prompt"], x["reply"]) == ("16", "16"):
            return int(x["cycles"]), int(x["gas"])
    sys.exit("research/runs/M3-exit-test.md has no run of 16 + 16 tokens in mode checked")


def m7_checked_run(program):
    """Cycles and prover gas of the request of 16 + 16 tokens in mode checked with this program, from
    the record of milestone M7 (measured there), and the step of that record; None if it has none."""
    if os.path.exists(M7_TRANSCRIPT):
        for name, _, runs in load("m7_guest").parse(M7_TRANSCRIPT):
            for run in runs:
                if run["program"] == program and run["size"] == (16, 16):
                    return run["cycles"], run["gas"], name
    return None


def m12_checked_run(program):
    """Cycles and prover gas of the request of 16 + 16 tokens in mode checked with this program, from
    the record of milestone M12 (measured there, its section 4): the program is GPT-2 124M's of that
    section, the line `PROGRAM` that `intgpt2-sp1 program` printed under the heading M12_PROGRAMS, and
    the run is the first `RESULT execute` line of 16 + 16 tokens in mode checked under the heading
    M12_RUN. None if the record has no such program or run."""
    if not os.path.exists(M12_TRANSCRIPT):
        return None
    with open(M12_TRANSCRIPT, encoding="utf-8") as f:
        lines = f.read().splitlines()
    recorded, section = None, None
    for i, line in enumerate(lines):
        if line.startswith("## "):
            section = line
            continue
        if section and section.startswith(M12_PROGRAMS) and recorded is None \
                and line.endswith("intgpt2-sp1 program") and i + 1 < len(lines):
            m = RE_PROGRAM.match(lines[i + 1])
            if m:
                recorded = (int(m.group(1)), m.group(2))
        if section and section.startswith(M12_RUN) and recorded == program \
                and line.startswith("RESULT execute mode=checked prompt=16 reply=16 "):
            kv = dict(x.split("=", 1) for x in line.split()[2:])
            return int(kv["cycles"]), int(kv["gas"])
    return None


def compare_control(path):
    """The control against the recorded run of the same program on the same request: the program of
    milestone M3 is in the record of M3; a program of milestone M7 in the record of M7; the program
    recorded at milestone M12, crates/verifier's since, in the record of M12."""
    runs, _, _, programs = parse(path)
    control = control_of(gpt2_run(runs, path))
    with open(M3_TRANSCRIPT, encoding="utf-8") as f:
        m3_lines = f.read().splitlines()
    program = programs[-1] if programs else None
    if program is None or f"PROGRAM bytes={program[0]} sha256={program[1]}" in m3_lines:
        cycles, gas = m3_checked_run()
        print(f"control of this run:        cycles={control['cycles']} gas={control['gas']} (measured)")
        print(f"record of milestone M3:     cycles={cycles} gas={gas} (measured, research/runs/M3-exit-test.md, section 2)")
        if (control["cycles"], control["gas"]) != (cycles, gas):
            print("MISMATCH: the control did not execute the cycles of the record of milestone M3")
            sys.exit(1)
        print("IDENTICAL: the control executed the cycles and reported the prover gas of the run of milestone M3 "
              "on the same request")
        return
    m7 = m7_checked_run(program)
    if m7 is not None:
        cycles, gas, step = m7
        source = f"research/runs/M7-exit-test.md, step {step}"
        milestone = "M7"
    else:
        m12 = m12_checked_run(program)
        if m12 is None:
            sys.exit("none of research/runs/M3-exit-test.md, M7-exit-test.md and M12-exit-test.md has a run of "
                     "16 + 16 tokens in mode checked with the program of this file")
        cycles, gas = m12
        source = "research/runs/M12-exit-test.md, section 4, gpt2-one-16x16"
        milestone = "M12"
    print(f"control of this run:        cycles={control['cycles']} gas={control['gas']} (measured)")
    print(f"record of milestone {milestone}:{' ' * (7 - len(milestone))}cycles={cycles} gas={gas} (measured, {source})")
    if (control["cycles"], control["gas"]) != (cycles, gas):
        print(f"MISMATCH: the control did not execute the cycles of the record of milestone {milestone} for this "
              f"program")
        sys.exit(1)
    print("IDENTICAL: the control executed the cycles and reported the prover gas of the recorded run of the "
          "same program on the same request")


def requirement(expected):
    for start, text in REQUIREMENTS:
        if expected.startswith(start):
            return text
    return None


def report(path, shown):
    runs, natives, sweeps, programs = parse(path)
    run = gpt2_run(runs, path)
    cases = run["cases"]
    control = control_of(run)
    print(f"== figures of the tamper tests in {shown}")
    print("   A case that passes shows that this change was refused. It shows nothing about changes that were")
    print("   not tried, and no security claim follows from any count here.")
    if programs:
        same = len(set(programs)) == 1
        lines = "one PROGRAM line in the file" if len(programs) == 1 else (
            f"{len(programs)} PROGRAM lines in the file, {'all the same' if same else 'NOT all the same'}")
        print(f"   guest program: {programs[0][0]:,d} bytes, SHA-256 {programs[0][1]} (measured; {lines})")

    print(f"== the cases in the guest (measured: the lines CASE and TAMPER of intgpt2-sp1 tamper)")
    passed = sum(1 for c in cases if c["pass"])
    if (run["count"], run["passed"]) != (len(cases), passed):
        sys.exit(f"the TAMPER line says {run['count']} cases and {run['passed']} passed; the CASE lines are "
                 f"{len(cases)} and {passed}")
    refused = [c for c in cases if c["expected"] != "accepted"]
    accepted = [c for c in cases if c["expected"] == "accepted"]
    print(f"   cases: {len(cases)}; ended as expected: {passed}; did not: {run['failed']}")
    print(f"   expected to be refused: {len(refused)}; expected to be accepted: {len(accepted)} "
          f"({', '.join(c['name'] for c in accepted)})")
    print("   the refused cases, by the requirement of the guest that the case expects to refuse (counted here):")
    seen = 0
    for start, text in REQUIREMENTS:
        group = [c for c in refused if c["expected"].startswith(start)]
        seen += len(group)
        print(f"   {len(group):>5}  {text}")
        if start == "check:":
            for k in range(1, 8):
                n = sum(1 for c in group if c["expected"].startswith(f"check: product {k} "))
                print(f"          {n:>2}  of them a check of product {k}")
    if seen != len(refused):
        sys.exit("a refused case expects a reason this script does not know")
    for c in refused:
        if c["pass"] and not c["guest"].startswith("exit code 1, 0 bytes of public values, panic at "):
            sys.exit(f"case {c['name']} passed without exit code 1, empty public values and a panic")
    print(f"   every refused case that passed: exit code 1, 0 bytes of public values, and a panic with the "
          f"expected message (read from the lines)")
    by_group = {}
    for c in cases:
        by_group.setdefault(c["name"].split("-")[0].rstrip("s"), []).append(c)
    print("   by what was changed (the first word of the case name): "
          + ", ".join(f"{k} {len(v)}" for k, v in by_group.items()))

    print("== how far the guest ran before it ended (cycles and PGU measured; shares of the control derived)")
    print(f"   {'case':<40} {'cycles':>14} {'% of control':>13} {'PGU':>14} {'wall s':>7}")
    for c in cases:
        share = 100.0 * c["cycles"] / control["cycles"]
        print(f"   {c['name']:<40} {c['cycles']:>14,d} {share:>12.2f}% {c['gas']:>14,d} {c['wall']:>7.1f}")
    commit = [c for c in refused if c["expected"].startswith("commitment:")]
    if commit:
        lo = min(c["cycles"] for c in commit)
        hi = max(c["cycles"] for c in commit)
        print(f"   a changed weight stops the guest after {lo:,d} cycles" + ("" if lo == hi else f" to {hi:,d}")
              + f", {100.0 * hi / control['cycles']:.2f} % of the control: after the hash of the weights file, "
              f"before the file is loaded, a hint is read or a check is made")
    late = [c for c in refused if c["expected"].startswith("top-token rule:")]
    if late:
        lo = min(c["cycles"] for c in late)
        hi = max(c["cycles"] for c in late)
        print(f"   the top-token rule stops the guest after {lo:,d} to {hi:,d} cycles, "
              f"{100.0 * lo / control['cycles']:.2f} % to {100.0 * hi / control['cycles']:.2f} % of the control: "
              f"after every check has passed")
    total = sum(c["cycles"] for c in cases)
    print(f"   all {len(cases)} guest runs together: {total:,d} cycles, {total / control['cycles']:.2f} times the "
          f"control (derived); {run['wall']:.1f} s of executor time (the sum the command printed), "
          f"{total / run['wall']:.2e} cycles per second (derived)")

    print("== the control against the record of milestone M3 (both measured)")
    cycles, gas = m3_checked_run()
    same = (control["cycles"], control["gas"]) == (cycles, gas)
    print(f"   control: {control['cycles']:,d} cycles, {control['gas']:,d} PGU; milestone M3, the same request in mode "
          f"checked: {cycles:,d} cycles, {gas:,d} PGU: {'the same' if same else 'DIFFERENT'}")

    if natives:
        print("== the same cases run natively (measured: the lines NATIVE of intgpt2 tamper)")
        for count, ok, failed in natives:
            print(f"   cases: {count}; ended as expected: {ok}; did not: {failed}")
    if sweeps:
        print("== the native sweeps (measured: the lines SWEEP of intgpt2 sweep; the sums derived)")
        for s in sweeps:
            layers, heads, d, vocab, f = s["config"] if s["config"] else (0, 0, 0, 0, 0)
            print(f"   model with {layers} blocks, {heads} heads, width {d}, vocabulary {vocab}: "
                  f"{s['values']:,d} of {s['of']:,d} hinted values, {s['ways']} ways each, seed {s['seed']}: "
                  f"{s['tried']:,d} changed sets of hints tried, {s['rejected']:,d} rejected by the expected check, "
                  f"{s['otherwise']} otherwise")
        whole = [s for s in sweeps if s["values"] == s["of"]]
        part = [s for s in sweeps if s["values"] != s["of"]]
        for label, group in (("sweeps over every hinted value of a request", whole),
                             ("sweeps over a seeded sample", part)):
            if group:
                print(f"   {label}: {len(group)}; hinted values {sum(s['values'] for s in group):,d}; "
                      f"tried {sum(s['tried'] for s in group):,d}; rejected by the expected check "
                      f"{sum(s['rejected'] for s in group):,d}; otherwise {sum(s['otherwise'] for s in group)}")

    _, timed = load("m2_guest").parse(path)
    if timed:
        print("== wall time and largest resident set of every command shown under /usr/bin/time -l "
              "(measured; GB = 10^9 bytes, derived)")
        for t in timed:
            if "real" not in t or "rss" not in t:
                sys.exit(f"no time or memory line after: {t['command']}")
            command = t["command"] if len(t["command"]) <= 70 else t["command"][:67] + "..."
            print(f"  {t['real']:8.2f} s  {t['rss']:>13,d} bytes = {t['rss'] / GB:5.2f} GB  {command}")
        feet = footprints(path)
        for command, value in feet:
            command = command if len(command) <= 70 else command[:67] + "..."
            print(f"   peak memory footprint {value:>13,d} bytes = {value / GB:5.2f} GB  {command}")


def footprints(path):
    """(command, peak memory footprint) of the timed commands that print one. The line belongs to
    the innermost timed command that is still open, which is the last one started without it."""
    out, open_cmds = [], []
    re_timed = re.compile(r"^\$ (?:/usr/bin/time -l )(.*)$")
    re_foot = re.compile(r"^\s*(\d+)\s+peak memory footprint")
    with open(path, encoding="utf-8") as f:
        for line in f:
            m = re_timed.match(line.rstrip("\n"))
            if m:
                open_cmds.append(m.group(1))
                continue
            m = re_foot.match(line)
            if m and open_cmds:
                out.append((open_cmds.pop(), int(m.group(1))))
    return out


def main():
    args = sys.argv[1:]
    if args and args[0] == "--control":
        compare_control(args[1] if len(args) > 1 else DEFAULT_TRANSCRIPT)
        return
    # The file is named as it was given, so that a script that scrubs its own paths finds it.
    if args:
        report(args[0], args[0])
    else:
        report(DEFAULT_TRANSCRIPT, "research/runs/M4-exit-test.md")


if __name__ == "__main__":
    main()
