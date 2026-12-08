#!/usr/bin/env python3
"""Milestone M23 (roadmap item 17; docs/07-stage4-build-b.md, section 13): the work that milestone M20 did on the
machine's CPUs and that the card does since: the lookups' inputs read on the card from the cells it holds, the uses
of the tables' rows counted there, and the commitment's columns made there from the cells. The figures of the record
research/runs/M23-card.md, whose exit test is the run of research/runs/M22-card.md: one L40S, on which the request
was proved the card's way (the exit test) and then M20's way (the run `host`), so that the two stand on one machine.

Run: python3 -I model/m23_card.py [RECORD]       RECORD: the record of the run (default: research/runs/M22-card.md)

What it checks and derives:

1. The exit test, as model/m22_card.py and model/m20_card.py check it: the card's check passed before any time was
   taken; the proof is M20's byte for byte (its SHA-256), accepted natively; SP1's compressed proof VERIFIED on the
   card's machine and on the laptop. The request's time over the serving time of M12's third machine, beside M20's
   multiple and the two controls, and against the goal of 10,000 times.
2. Part by part, the run `host` (M20's way) and the exit test (the card's way) on the one machine: each part of the
   witness and each phase of the proof, and the card's way over M20's (derived). The two runs' proofs are the same
   bytes, so the parts did the same work.
3. What is left on the CPUs in the card's way: from the run `card-profile`, each phase's time outside the card's
   table (derived, as model/m22_card.py splits it), and the host's parts the passes time apart.

Grades: the times are measured; the sums, ratios and multiples derived. No security claim. Nothing here compares the
speed of two provers or of two systems: both runs are this prover's, on one machine. A time of this record stands
beside M20's only with the two controls. Only GPT-2 124M.
"""
import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M22 = load("m22_card")
M20 = M22.M20
GOAL, LINE = M22.GOAL, M22.LINE
RECORD = M22.RECORD
# The run of the record that proves the request M20's way, on the exit test's machine.
OLD_WAY = "host"
PROFILED = "card-profile"


def parts_of(prove, witness, phases):
    """[(name, seconds)]: the witness's parts, then the proof's phases, as their lines give them."""
    return ([("witness: " + w["part"], float(w["seconds"])) for w in witness]
            + [("proof: " + q["phase"], float(q["seconds"])) for q in phases])


def side_by_side(old, new):
    """[(part, M20's way, the card's way)] for the parts both runs name, in the order of the first."""
    b = dict(new)
    missing = [name for name, _ in old if name not in b]
    if missing or len(old) != len(new):
        sys.exit(f"the two runs do not name the same parts: {missing or 'another number of them'}")
    return [(name, s, b[name]) for name, s in old]


def report(path):
    rec = M20.parse(path)
    f = M20.check(rec, path)
    x = M20.figures(f)
    word, p = f["word"], f["prove"]
    if word != "L40S":
        sys.exit(f"{path}: item 17's exit test is on an L40S, not on the {word}")
    if p["lay"] != "card":
        sys.exit(f"{path}: the exit test did not read the lookups' inputs on the card")
    runs, same = M22.parse_runs(path)
    got = {name: M22.check_run(path, name, lines, same, p) for name, lines in runs.items()}
    for need in (OLD_WAY, PROFILED):
        if need not in got:
            sys.exit(f"{path}: no run {need}")
    old_path = M20.RECORDS["L40S"]
    m20 = M20.check(M20.parse(old_path), old_path)
    mx = M20.figures(m20)
    bytes_are = ("the proof is M20's byte for byte (its SHA-256)" if p["proof_sha256"] == m20["prove"]["proof_sha256"]
                 else "the proof is NOT M20's byte for byte")
    ratio, _ = M20.control(word, f["smallest"])
    mratio, _ = M20.control(word, m20["smallest"])
    print(f"== item 17's exit test ({os.path.relpath(path, ROOT)}, one {word}, {M22.CPUS} CPUs): the witness "
          f"{float(p['witness_s']):.3f} s and the proof {float(p['proof_s']):.3f} s, {x['request']:.3f} s; SP1's "
          f"compressed proof {x['sp1']:.3f} s; in all {x['total']:.3f} s (measured), over {x['serving']:.6f} "
          f"GPU-seconds of serving ({x['serving_how']}): {x['multiple']:,.0f} times serving (derived), "
          f"{'within' if x['multiple'] <= GOAL else 'over'} the goal of {GOAL:,d}")
    print(f"   M20's run, on another machine with an L40S: {mx['request']:.3f} s and {mx['sp1']:.3f} s, "
          f"{mx['total']:.3f} s, {mx['multiple']:,.0f} times; the controls, SP1's smallest proof over that of M12's "
          f"third machine: {ratio:.3f} here and {mratio:.3f} there (derived); {bytes_are}; {p['recounted']} domains were "
          f"counted again on the CPUs")
    old = got[OLD_WAY]
    rows = side_by_side(parts_of(old["prove"], old["witness"], old["phases"]),
                        parts_of(p, f["witness"], f["phases"]))
    to, tn = M22.request_seconds(old), x["request"]
    print(f"== on the one machine, M20's way (the run {OLD_WAY}) and the card's way (the exit test), the same proof "
          f"byte for byte (measured; the last column derived):")
    print("   | Part | M20's way | The card's way | The card's way over M20's |")
    print("   |---|---|---|---|")
    for name, a, b in rows:
        print(f"   | {name} | {a:.3f} s | {b:.3f} s | {b / a:.3f} |")
    print(f"   | the witness and the proof | {to:.3f} s | {tn:.3f} s | {tn / to:.3f} |")
    moved = sorted(((a - b, name) for name, a, b in rows), reverse=True)[:4]
    print("   the four parts that lost most: " + "; ".join(f"{name} {d:.3f} s less" for d, name in moved)
          + f"; in all {to - tn:.3f} s less (derived)")
    prof = got[PROFILED]
    split = M22.split(prof)
    tot = M22.request_seconds(prof)
    host = sum(r[4] for r in split) + sum(float(q["seconds"]) for q in prof["phases"] if q["phase"] in M22.HOST_ONLY)
    print(f"== what is left on the CPUs in the card's way (the run {PROFILED}, {tot:.3f} s with every function of the "
          f"card's table waited to its end; derived): {host:.3f} s outside the table, {host / tot * 100:.1f} % of "
          f"that run: " + "; ".join(f"{r[0]} {r[4]:.3f} s" for r in sorted(split, key=lambda r: -r[4]))
          + "; " + "; ".join(f"{q['phase']} {float(q['seconds']):.3f} s" for q in prof["phases"]
                             if q["phase"] in M22.HOST_ONLY))
    if f["host"]:
        print("   the host's parts the passes time apart, in the exit test (measured): "
              + "; ".join(f"{h['part']} {float(h['seconds']):.3f} s"
                          for h in sorted(f["host"], key=lambda h: -float(h["seconds"]))[:6]))
    left = ([("the Merkle trees", float(h["seconds"])) for h in f["host"] if h["part"] == "trees"]
            + [("witness: " + w["part"], float(w["seconds"])) for w in f["witness"]
               if w["part"] in ("the cells and the products' outputs", "the forward pass of crates/model")]
            + [("proof: " + q["phase"], float(q["seconds"])) for q in f["phases"] if q["phase"] in M22.HOST_ONLY])
    if left:
        print("   the largest parts that are the CPUs' alone in the exit test (measured; the sum derived): "
              + "; ".join(f"{name} {s:.3f} s" for name, s in left)
              + f"; in all {sum(s for _, s in left):.3f} s of the request's {x['request']:.3f} s")
    print(f"== SP1's step is {x['sp1'] / x['total'] * 100:.1f} % of the exit test's {x['total']:.3f} s, the witness "
          f"{float(p['witness_s']) / x['total'] * 100:.1f} % and the proof {float(p['proof_s']) / x['total'] * 100:.1f} "
          f"% (derived)")
    return x["multiple"]


def main(argv):
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m23_card.py [RECORD]")
    path = argv[0] if argv else RECORD
    if not os.path.exists(path):
        print(f"== no record yet ({os.path.relpath(path, ROOT)})")
        return 0
    multiple = report(path)
    print(f"== B's stop rule (D-025), GPT-2 124M over {LINE:,d} times serving on every card timed: "
          f"{'met' if multiple > LINE else 'not met'} on this L40S ({multiple:,.0f} times)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
