#!/usr/bin/env python3
"""Milestone M26 (roadmap item 20; docs/07-stage4-build-b.md, section 14): the largest work that milestone M23 left
to the machine's CPUs, made faster there. The Merkle trees are made with SP1's permutation applied to several states
in one call, where the build's field has a packed form (the machine's build is for its own CPU since this
milestone); the witness's matrix products go through crates/model's 32-bit rows where 32 bits hold their sums; and
the witness finds a cell's place without a second read of memory. The figures of the record
research/runs/M26-card.md: one L40S, on which the request was proved this milestone's way (the exit test) and then
with the trees made a state at a time (the run `single`), so that the two stand on one machine.

Run: python3 -I model/m26_card.py [RECORD]       RECORD: the record of the run (default: research/runs/M26-card.md)

What it checks and derives:

1. The exit test, as model/m20_card.py checks it: the card's check passed before any time was taken; the proof is
   M20's byte for byte (its SHA-256), accepted natively; SP1's compressed proof VERIFIED on the card's machine and on
   the laptop. The request's time over the serving time, beside M23's exit test and the two controls, and against the
   goal of 10,000 times.
2. The build's flags (the record's BUILD line) and the states of the permutation a call of the trees took (the line
   `RESULT card_trees`): none in the run `single`.
3. The trees on the one machine: the host's part `trees` of the run `single` and of the exit test, and the two
   requests' times. The two runs' proofs are the same bytes.
4. The witness and the proof part by part, M23's exit test (research/runs/M22-card.md, another machine) and this
   one, with the two controls beside; and the parts of the witness's cells, each timed beside the others.
5. What is still the CPUs' alone in the exit test.

Grades: the times are measured; the sums, ratios and multiples derived. No security claim. Nothing here compares the
speed of two provers or of two systems: every run is this prover's. A time of this record stands beside M23's only
with the two controls. On an H200 the multiple over the serving time measured on the same machine comes from
model/m25_h200.py, given the record. Only GPT-2 124M.
"""
import importlib.util
import os
import shlex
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
RECORD = os.path.join(ROOT, "research", "runs", "M26-card.md")
# M23's exit test: the run of M22's record, on another machine with an L40S.
BEFORE = M22.RECORD
# The run of the record that makes the trees a state of the permutation at a time, on the exit test's machine.
OLD_TREES = "single"
NATIVE = "-C target-cpu=native"
# The parts that M23 left to the CPUs alone, as model/m23_card.py lists them.
WITNESS_LEFT = ("the cells and the products' outputs", "the forward pass of crates/model")


def build_line(path):
    """The fields of the record's line `BUILD ...`, or exit."""
    with open(path, encoding="utf-8") as f:
        got = [line for line in f if line.startswith("BUILD ")]
    if len(got) != 1:
        sys.exit(f"{path}: {len(got)} lines `BUILD`; one expected")
    return dict(x.split("=", 1) for x in shlex.split(got[0])[2:])


def states_a_call(path, lines, who):
    got = [x for x in lines if x["what"] == "card_trees"]
    if len(got) != 1:
        sys.exit(f"{path}: {who}: {len(got)} lines `RESULT card_trees`; one expected")
    return int(got[0]["states_a_call"])


def seconds_of(lines, key, name):
    got = [float(x["seconds"]) for x in lines if x[key] == name]
    return got[0] if len(got) == 1 else None


def parts_of(f):
    """[(name, seconds)]: the witness's parts, then the proof's phases, as their lines give them."""
    return ([("witness: " + w["part"], float(w["seconds"])) for w in f["witness"]]
            + [("proof: " + q["phase"], float(q["seconds"])) for q in f["phases"]])


def report(path):
    rec = M20.parse(path)
    f = M20.check(rec, path)
    x = M20.figures(f)
    word, p = f["word"], f["prove"]
    if p["lay"] != "card":
        sys.exit(f"{path}: the exit test did not read the lookups' inputs on the card")
    runs, same = M22.parse_runs(path)
    got = {name: M22.check_run(path, name, lines, same, p) for name, lines in runs.items()}
    if OLD_TREES not in got:
        sys.exit(f"{path}: no run {OLD_TREES}")
    build = build_line(path)
    if build.get("rustflags") != NATIVE:
        sys.exit(f"{path}: the build's flags are not `{NATIVE}`")
    many = states_a_call(path, rec["card"]["lines"], "the exit test")
    if many < 1 or states_a_call(path, runs[OLD_TREES], f"the run {OLD_TREES}") != 0:
        sys.exit(f"{path}: the exit test's trees were not made with the permutation applied to states together, or "
                 f"the run {OLD_TREES}'s were")
    old_path = M20.RECORDS[word]
    m20 = M20.check(M20.parse(old_path), old_path)
    bytes_are = ("the proof is M20's byte for byte (its SHA-256)" if p["proof_sha256"] == m20["prove"]["proof_sha256"]
                 else "the proof is NOT M20's byte for byte")
    ratio, _ = M20.control(word, f["smallest"])
    print(f"== item 20's exit test ({os.path.relpath(path, ROOT)}, one {word}, {M22.CPUS} CPUs): the witness "
          f"{float(p['witness_s']):.3f} s and the proof {float(p['proof_s']):.3f} s, {x['request']:.3f} s; SP1's "
          f"compressed proof {x['sp1']:.3f} s; in all {x['total']:.3f} s (measured), over {x['serving']:.6f} "
          f"GPU-seconds of serving ({x['serving_how']}): {x['multiple']:,.0f} times serving (derived), "
          f"{'within' if x['multiple'] <= GOAL else 'over'} the goal of {GOAL:,d}; {bytes_are}")
    print(f"   the build is for the machine's own CPU (`{build['rustflags']}`), and a call of the trees' permutation "
          f"took {many} states (measured: the record's lines BUILD and `RESULT card_trees`)")
    before = None
    if word == "L40S":
        b = M20.check(M20.parse(BEFORE), BEFORE)
        bx = M20.figures(b)
        bratio, _ = M20.control(word, b["smallest"])
        before = b
        print(f"   M23's exit test, on another machine with an L40S: {bx['request']:.3f} s and {bx['sp1']:.3f} s, "
              f"{bx['total']:.3f} s, {bx['multiple']:,.0f} times; the controls, SP1's smallest proof over that of "
              f"M12's third machine: {ratio:.3f} here and {bratio:.3f} there (derived)")
    old = got[OLD_TREES]
    t_old, t_new = seconds_of(old["host"], "part", "trees"), seconds_of(f["host"], "part", "trees")
    r_old = M22.request_seconds(old)
    if t_old is None or t_new is None:
        sys.exit(f"{path}: no line of the host's part `trees` in the exit test or in the run {OLD_TREES}")
    print(f"== the Merkle trees on the one machine, the same proof byte for byte (measured; the ratios derived): a "
          f"state at a time (the run {OLD_TREES}) {t_old:.3f} s of a request of {r_old:.3f} s; {many} states a call "
          f"(the exit test) {t_new:.3f} s of {x['request']:.3f} s: {t_new / t_old:.3f} of the trees' time, and "
          f"{r_old - x['request']:.3f} s less for the request, of which the trees are {t_old - t_new:.3f} s")
    if before is not None:
        a = dict(parts_of(before))
        rows = [(name, a[name], s) for name, s in parts_of(f) if name in a]
        if len(rows) != len(a):
            sys.exit(f"{path}: the exit test does not name the parts of M23's")
        ta, tb = float(before["prove"]["request_s"]), x["request"]
        print("== part by part, M23's exit test (another machine: the controls above) and this one (measured; the "
              "last column derived):")
        print("   | Part | M23 | M26 | M26 over M23 |")
        print("   |---|---|---|---|")
        for name, s0, s1 in rows:
            print(f"   | {name} | {s0:.3f} s | {s1:.3f} s | {s1 / s0:.3f} |")
        print(f"   | the witness and the proof | {ta:.3f} s | {tb:.3f} s | {tb / ta:.3f} |")
    cells = [x_ for x_ in rec["card"]["lines"] if x_["what"] == "card_witness_part"]
    if cells:
        by = sorted(((float(c["seconds"]), c["part"]) for c in cells), reverse=True)
        whole = seconds_of(f["witness"], "part", WITNESS_LEFT[0])
        print(f"== the parts of the witness's cells, each timed from its start to its end beside the others "
              f"(measured): the longest {by[0][1]} {by[0][0]:.3f} s, the shortest {by[-1][1]} {by[-1][0]:.3f} s; "
              f"their sum {sum(s for s, _ in by):.3f} s (derived) on {M22.CPUS} CPUs, where the whole took "
              f"{whole:.3f} s")
    left = ([("the Merkle trees", t_new)]
            + [("witness: " + w["part"], float(w["seconds"])) for w in f["witness"] if w["part"] in WITNESS_LEFT]
            + [("proof: " + q["phase"], float(q["seconds"])) for q in f["phases"] if q["phase"] in M22.HOST_ONLY])
    print("== the largest parts that are the CPUs' alone in the exit test (measured; the sum derived): "
          + "; ".join(f"{name} {s:.3f} s" for name, s in left)
          + f"; in all {sum(s for _, s in left):.3f} s of the request's {x['request']:.3f} s")
    print(f"== SP1's step is {x['sp1'] / x['total'] * 100:.1f} % of the exit test's {x['total']:.3f} s, the witness "
          f"{float(p['witness_s']) / x['total'] * 100:.1f} % and the proof {float(p['proof_s']) / x['total'] * 100:.1f} "
          f"% (derived)")
    return word, x["multiple"]


def main(argv):
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m26_card.py [RECORD]")
    path = argv[0] if argv else RECORD
    if not os.path.exists(path):
        print(f"== no record yet ({os.path.relpath(path, ROOT)})")
        return 0
    word, multiple = report(path)
    which = ("the serving time of M12's third machine, another machine" if word == "L40S"
             else "the benchmark's serving time, asserted (model/m25_h200.py gives the multiple over the time "
                  "measured on this machine)")
    print(f"== B's stop rule (D-025), GPT-2 124M over {LINE:,d} times serving on every card timed: "
          f"{'met' if multiple > LINE else 'not met'} on this {word} ({multiple:,.0f} times, over {which})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
