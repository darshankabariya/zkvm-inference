#!/usr/bin/env python3
"""Milestone M26 (roadmap item 20; docs/07-stage4-build-b.md, section 14): the largest work that milestone M23 left
to the machine's CPUs, made faster there. The Merkle trees are made with SP1's permutation applied to several states
in one call, where the build's field has a packed form (the machine's build is for its own CPU since this
milestone); the witness's matrix products go through crates/model's 32-bit rows where 32 bits hold their sums; and
the witness finds a cell's place without a second read of memory. The figures of the records
research/runs/M26-card.md, one L40S, and research/runs/M26-h200.md, one H200: on each the request was proved this
milestone's way (the exit test) and then with the trees made a state at a time (the run `single`), so that the two
stand on one machine; on the H200 GPT-2 124M was then served, as in milestone M25.

Run: python3 -I model/m26_card.py [RECORD]       RECORD: the record of a run (default: research/runs/M26-card.md)

What it checks and derives:

1. The exit test, as model/m20_card.py checks it: the card's check passed before any time was taken; the proof is
   M20's byte for byte (its SHA-256), accepted natively; SP1's compressed proof VERIFIED on the card's machine and on
   the laptop. The request's time over the serving time, beside M23's exit test and the two controls, and against the
   goal of 10,000 times.
2. The build's flags (the record's BUILD line) and the states of the permutation a call of the trees took (the line
   `RESULT card_trees`): none in the run `single`.
3. The trees on the one machine: the host's part `trees` of the run `single` and of the exit test, and the two
   requests' times. The two runs' proofs are the same bytes.
4. The witness and the proof part by part, the exit test before this milestone on a card of the same kind (M23's,
   research/runs/M22-card.md, for the L40S; M25's, research/runs/M25-card.md, for the H200: another machine each)
   and this one, with the two machines' controls beside; and the parts of the witness's cells, each timed beside the
   others.
5. What is still the CPUs' alone in the exit test.
6. On the H200, the serving run of the same machine (model/m25_h200.py reads it): the multiple with both halves
   measured on one machine, beside the multiple over the benchmark's asserted serving time.
7. The GPU-hours of item 20 against its ceiling of 3 (the records' MACHINE lines).

Grades: the times are measured; the sums, ratios and multiples derived. No security claim. Nothing here compares the
speed of two provers or of two systems: every run is this prover's. A time of this record stands beside M23's only
with the two controls. What was served on the H200 is the float GPT-2 124M in bfloat16 with vLLM, untuned; what was
proved is the integer GPT-2 124M of SPEC-0003. A multiple is of one request proved alone, on 512 + 512 tokens. Only
GPT-2 124M.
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


M25 = load("m25_h200")
M22 = M25.M22
M20 = M22.M20
GOAL, LINE = M22.GOAL, M22.LINE
RECORD = os.path.join(ROOT, "research", "runs", "M26-card.md")
H200_RECORD = os.path.join(ROOT, "research", "runs", "M26-h200.md")
# The records whose machines are item 20's (this milestone's two, and the two of milestone M27, which
# model/m27_card.py reads), and the ceiling the maintainer set for the item (9 Dec 2026): a ceiling, not a result.
LEDGER = [RECORD, H200_RECORD] + [os.path.join(ROOT, "research", "runs", name) for name in ("M27-card.md", "M27-h200.md")]
CAP_GPU_HOURS = 3
# The exit test before this milestone on a card of each kind, each on another machine: the record and its milestone.
BEFORE = {"L40S": (M22.RECORD, "M23"), "H200": (M25.RECORD, "M25")}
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


def cells_of(rec, f):
    """(the time of the witness's cells as a whole, [(seconds, part)] longest first) of a record's exit test."""
    by = sorted(((float(c["seconds"]), c["part"]) for c in rec["card"]["lines"] if c["what"] == "card_witness_part"),
                reverse=True)
    return seconds_of(f["witness"], "part", WITNESS_LEFT[0]), by


def report(path, before=None, name="M26", trees=True):
    """Prints the figures of the record at `path`, a milestone `name` of item 20. `before`: {card: (record,
    milestone)}, the exit test before it on a card of each kind. `trees`: whether the record must hold the run with
    the trees a state at a time."""
    before = BEFORE if before is None else before
    rec = M20.parse(path)
    f = M20.check(rec, path)
    x = M20.figures(f)
    word, p = f["word"], f["prove"]
    if p["lay"] != "card":
        sys.exit(f"{path}: the exit test did not read the lookups' inputs on the card")
    runs, same = M22.parse_runs(path)
    got = {run: M22.check_run(path, run, lines, same, p) for run, lines in runs.items()}
    if trees and OLD_TREES not in got:
        sys.exit(f"{path}: no run {OLD_TREES}")
    build = build_line(path)
    if build.get("rustflags") != NATIVE:
        sys.exit(f"{path}: the build's flags are not `{NATIVE}`")
    many = states_a_call(path, rec["card"]["lines"], "the exit test")
    if many < 1 or (trees and states_a_call(path, runs[OLD_TREES], f"the run {OLD_TREES}") != 0):
        sys.exit(f"{path}: the exit test's trees were not made with the permutation applied to states together, or "
                 f"the run {OLD_TREES}'s were")
    old_path = M20.RECORDS[word]
    m20 = M20.check(M20.parse(old_path), old_path)
    bytes_are = ("the proof is M20's byte for byte (its SHA-256)" if p["proof_sha256"] == m20["prove"]["proof_sha256"]
                 else "the proof is NOT M20's byte for byte")
    print(f"== {name}'s exit test, roadmap item 20 ({os.path.relpath(path, ROOT)}, one {word}, {M22.CPUS} CPUs): the witness "
          f"{float(p['witness_s']):.3f} s and the proof {float(p['proof_s']):.3f} s, {x['request']:.3f} s; SP1's "
          f"compressed proof {x['sp1']:.3f} s; in all {x['total']:.3f} s (measured), over {x['serving']:.6f} "
          f"GPU-seconds of serving ({x['serving_how']}): {x['multiple']:,.0f} times serving (derived), "
          f"{'within' if x['multiple'] <= GOAL else 'over'} the goal of {GOAL:,d}; {bytes_are}")
    print(f"   the build is for the machine's own CPU (`{build['rustflags']}`), and a call of the trees' permutation "
          f"took {many} states (measured: the record's lines BUILD and `RESULT card_trees`)")
    before_path, before_name = before[word]
    before_rec = M20.parse(before_path)
    before = M20.check(before_rec, before_path)
    bx = M20.figures(before)
    if f["smallest"] is None or before["smallest"] is None:
        control = "NO CONTROL between the two machines: no smallest proof on one of them"
    else:
        control = (f"the control between the two machines: SP1's smallest compressed proof took {f['smallest']:.3f} s "
                   f"here and {before['smallest']:.3f} s there, {f['smallest'] / before['smallest']:.3f} times "
                   f"(measured; derived)")
    print(f"   {before_name}'s exit test, on another machine with an {word}: {bx['request']:.3f} s and "
          f"{bx['sp1']:.3f} s, {bx['total']:.3f} s, {bx['multiple']:,.0f} times over the same serving time; {control}")
    t_new = seconds_of(f["host"], "part", "trees")
    if t_new is None:
        sys.exit(f"{path}: no line of the host's part `trees` in the exit test")
    if OLD_TREES in got:
        old = got[OLD_TREES]
        t_old, r_old = seconds_of(old["host"], "part", "trees"), M22.request_seconds(old)
        if t_old is None:
            sys.exit(f"{path}: no line of the host's part `trees` in the run {OLD_TREES}")
        print(f"== the Merkle trees on the one machine, the same proof byte for byte (measured; the ratios derived): "
              f"a state at a time (the run {OLD_TREES}) {t_old:.3f} s of a request of {r_old:.3f} s; {many} states a "
              f"call (the exit test) {t_new:.3f} s of {x['request']:.3f} s: {t_new / t_old:.3f} of the trees' time, "
              f"and {r_old - x['request']:.3f} s less for the request, of which the trees are {t_old - t_new:.3f} s")
    a = dict(parts_of(before))
    rows = [(part, a[part], s) for part, s in parts_of(f) if part in a]
    if len(rows) != len(a):
        sys.exit(f"{path}: the exit test does not name the parts of {before_name}'s")
    ta, tb = float(before["prove"]["request_s"]), x["request"]
    print(f"== part by part, {before_name}'s exit test (another machine: the control above) and this one (measured; "
          f"the last column derived):")
    print(f"   | Part | {before_name} | {name} | {name} over {before_name} |")
    print("   |---|---|---|---|")
    for part, s0, s1 in rows:
        print(f"   | {part} | {s0:.3f} s | {s1:.3f} s | {s1 / s0:.3f} |")
    for part, key in (("the witness", "witness_s"), ("the proof", "proof_s")):
        s0, s1 = float(before["prove"][key]), float(p[key])
        print(f"   | {part} | {s0:.3f} s | {s1:.3f} s | {s1 / s0:.3f} |")
    print(f"   | the witness and the proof | {ta:.3f} s | {tb:.3f} s | {tb / ta:.3f} |")
    print(f"   | SP1's compressed proof | {bx['sp1']:.3f} s | {x['sp1']:.3f} s | {x['sp1'] / bx['sp1']:.3f} |")
    print(f"   | in all | {bx['total']:.3f} s | {x['total']:.3f} s | {x['total'] / bx['total']:.3f} |")
    whole, by = cells_of(rec, f)
    if by:
        print(f"== the parts of the witness's cells, each timed from its start to its end beside the others "
              f"(measured): the longest {by[0][1]} {by[0][0]:.3f} s, the shortest {by[-1][1]} {by[-1][0]:.3f} s; "
              f"their sum {sum(s for s, _ in by):.3f} s (derived) on {M22.CPUS} CPUs. The whole took {whole:.3f} s: "
              f"{whole - by[0][0]:.3f} s more than its longest part (derived), the time before the parts start and after "
              f"the last ends")
        whole0, by0 = cells_of(before_rec, before)
        if by0:
            print(f"   in {before_name}'s exit test: the longest {by0[0][1]} {by0[0][0]:.3f} s, their sum "
                  f"{sum(s for s, _ in by0):.3f} s, the whole {whole0:.3f} s, {whole0 - by0[0][0]:.3f} s more than its "
                  f"longest part (measured; derived)")
    left = ([("the Merkle trees", t_new)]
            + [("witness: " + w["part"], float(w["seconds"])) for w in f["witness"] if w["part"] in WITNESS_LEFT]
            + [("proof: " + q["phase"], float(q["seconds"])) for q in f["phases"] if q["phase"] in M22.HOST_ONLY])
    print("== the largest parts that are the CPUs' alone in the exit test (measured; the sum derived): "
          + "; ".join(f"{part} {s:.3f} s" for part, s in left)
          + f"; in all {sum(s for _, s in left):.3f} s of the request's {x['request']:.3f} s")
    print(f"== SP1's step is {x['sp1'] / x['total'] * 100:.1f} % of the exit test's {x['total']:.3f} s, the witness "
          f"{float(p['witness_s']) / x['total'] * 100:.1f} % and the proof {float(p['proof_s']) / x['total'] * 100:.1f} "
          f"% (derived)")
    measured = None
    if word == "H200":
        runs, _, _ = M25.S.parse(path)
        if any(n == M25.N for n, _ in runs):
            best, level, _, _, levels, spread, _, samples = M25.served(path)
            measured = x["total"] / best
            print(f"== served on the same machine after the proofs (model/m25_h200.py reads the lines): a reply of "
                  f"{M25.N} tokens took {best:.6f} GPU-seconds at max_num_seqs {level}, the faster of "
                  f"{', '.join(str(v) for v in levels)} (derived: the mean of its timed runs, the slowest "
                  f"{spread:.3f} times the fastest), {best / x['serving']:.3f} times the benchmark's asserted "
                  f"{x['serving']:.6f}; the serving set-up is untuned")
            print(f"-- both halves measured on one machine: {x['total']:.3f} s over {best:.6f} GPU-seconds: "
                  f"{measured:,.0f} times serving (derived), {'within' if measured <= GOAL else 'over'} the goal of "
                  f"{GOAL:,d}; over the benchmark's asserted time: {x['multiple']:,.0f} times, "
                  f"{'within' if x['multiple'] <= GOAL else 'over'} the goal")
            M25.S.print_samples(samples)
        else:
            print("== no serving run in this record: the multiple above is over the benchmark's asserted time alone")
    return word, x["multiple"], measured


def print_ledger():
    """The GPU-hours of item 20: each machine of its records from its creation to its release."""
    rented = [(os.path.relpath(p, ROOT),) + mach for p in LEDGER if os.path.exists(p) for mach in M20.machines(p)]
    used = sum(s for _, _, s, _ in rented) / 3600
    print("== GPU-hours of item 20 (derived from the records' MACHINE lines: each machine from its creation to its "
          "release, as the laptop's clock read them; not a billed figure): "
          + "; ".join(f"{card} {s / 3600:.3f} ({run}, {rec})" for rec, card, s, run in rented)
          + f": {used:.3f} of the ceiling of {CAP_GPU_HOURS}, {'within' if used <= CAP_GPU_HOURS else 'OVER'} it")


def main(argv):
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m26_card.py [RECORD]")
    path = argv[0] if argv else RECORD
    if not os.path.exists(path):
        print(f"== no record yet ({os.path.relpath(path, ROOT)})")
        return 0
    stop_rule(*report(path))
    print_ledger()
    return 0


def stop_rule(word, multiple, measured):
    which = ("the serving time of M12's third machine, another machine" if word == "L40S"
             else "the benchmark's serving time, asserted")
    also = "" if measured is None else f"; {measured:,.0f} times over the serving time measured on this machine"
    print(f"== B's stop rule (D-025), GPT-2 124M over {LINE:,d} times serving on every card timed: "
          f"{'met' if multiple > LINE and (measured is None or measured > LINE) else 'not met'} on this {word} "
          f"({multiple:,.0f} times, over {which}{also})")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
