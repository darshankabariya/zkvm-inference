#!/usr/bin/env python3
"""Milestone M22 (roadmap item 16; docs/07-stage4-build-b.md, section 13): where the time of build B's proof of GPT-2
124M's full request goes on a card, phase by phase, split into the card's work, the moving of data and the host's
work; and the first run with the lookups' inputs read on the card and the tables' rows counted there. The figures of
the record research/runs/M22-card.md, derived from the lines scripts/m20-gpu.sh --time saved on the card and that the
laptop printed after it.

Run: python3 -I model/m22_card.py [RECORD]       the figures of RECORD (default: research/runs/M22-card.md, when it
                                                 is there; the projection's arithmetic and the GPU-hours otherwise)
     python3 -I model/m22_card.py --next HOURS   the GPU-hours of items 16 to 19 so far, and whether HOURS more fit

What it checks and derives:

1. The record's exit test, as model/m20_card.py checks M20's: the card's check passed before any time was taken;
   the full request proved with the card's table on 15 CPUs, its reply the request file's, the proof accepted
   natively; SP1's compressed proof of the whole request's verifier made on the card and VERIFIED there and on the
   laptop; the guest's stages on the laptop. The multiple of serving, beside M20's and each run's control.
2. The runs of step 7 (`--time`): each proved the same request on the same machine after the exit test, and each
   proof was compared with the exit test's, byte for byte (the record's TIMES lines): a timer that changed a byte
   would show there. A run is named by how the lookups' inputs are laid out (`host`: on the CPUs, M20's way; `card`:
   read on the card from the cells it holds, and the tables' rows counted there) and by whether each function of the
   card's table was timed (`profile`).
3. For a run with the profile, each phase split in three (measured; the sums and the rest derived):
   - the card's work: the time inside the table's computing functions, each waited to its end (a card's functions
     return once their work is queued; the profile waits after each, so that a function's time is its own);
   - moving: the functions that allocate, free, fill or copy the card's memory, to and from the host;
   - the host's work: the rest of the phase, the CPUs' work between the calls, with the parts the passes time apart.
   The waits make a profiled run slower than an unprofiled one where the host worked while the card did: the record
   holds an unprofiled run of each way beside it, and the sum is not taken for a request's time.
4. What the zero-checks' time is made of, in M20's way, and what the card's way leaves of it.
5. The arithmetic of 8 Dec's plan (projected): M16's projection of the tensor proof with SP1's step as M20 and M21
   measured it, on each card.
6. The GPU-hours of items 16 to 19: each machine of the records there are from its creation to its release (their
   MACHINE lines, as the laptop's clock read them; derived, not a billed figure), against the cap of 4 (the
   maintainer, 8 Dec 2026: a ceiling).

Grades: the times and the memory are measured; the sums, shares and multiples derived; the projection projected. No
security claim. Nothing here compares the speed of two provers or of two systems. Machines differ: a time of this
record stands beside M20's only with the two controls, and beside another run of this record directly, since those
ran on one machine. Only GPT-2 124M.

The record holds what a record of model/m20_card.py holds (the MACHINE lines, `## Card 1: NAME`, `## The laptop`),
then one section `## Time run: NAME` for each run of step 7, with the lines of results/time-NAME.txt, and the TIMES
lines under `## The runs' proofs`.
"""
import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M22-card.md")
# The records of items 16 to 19, whose machines the cap covers.
LEDGER = [os.path.join(ROOT, "research", "runs", name)
          for name in ("M22-card.md", "M23-card.md", "M24-guest.md", "M25-card.md")]
CAP_GPU_HOURS = 4                 # items 16 to 19 together (the maintainer, 8 Dec 2026): a ceiling, not a result


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M20 = load("m20_card")
B, M16 = M20.B, M20.M16
GOAL, LINE, CPUS, FULL_T = M20.GOAL, M20.LINE, M20.CPUS, M20.FULL_T

# The table's functions that compute (the card's work); the others move or hold memory.
MOVING = ("alloc", "free", "put", "get", "copy", "zero")
# A scope of the profile (crates/tensor-card/src/profile.rs) and the lines whose seconds are its phase's.
SCOPES = {
    "witness": ("card_witness", None),
    "commitment": ("card_phase", ("commitment of the request",)),
    "trees' leaves": ("card_phase", ("the trees' leaves",)),
    "lookup arguments": ("card_phase", ("lookup arguments",)),
    "zero-checks": ("card_phase", ("zero-checks",)),
    "batching": ("card_phase", ("batching",)),
    "openings": ("card_phase", ("opening of the request", "opening of R")),
}
# The phase with no call of the table: the products' sumchecks, on the CPUs.
HOST_ONLY = ("products",)
# `single` since milestone M26: the trees made a state of the permutation at a time, as M20 to M25 made them.
RUN_WORDS = ("host", "card", "profile", "single")


def parse_runs(path):
    """({name: [fields of each RESULT line]}, {name: same_bytes}) from the sections `## Time run: NAME` and the
    TIMES lines."""
    runs, same, where = {}, {}, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = re.match(r"## Time run: (\S+)$", line)
            if m:
                where = m.group(1)
                if where in runs:
                    sys.exit(f"{path}: two sections of the run {where}")
                if not all(w in RUN_WORDS for w in where.split("-")):
                    sys.exit(f"{path}: the run {where} is not made of the words {', '.join(RUN_WORDS)}")
                runs[where] = []
                continue
            if line.startswith("## "):
                where = None
                continue
            if line.startswith("TIMES "):
                kv = dict(x.split("=", 1) for x in line.split()[1:])
                if kv["run"] in same:
                    sys.exit(f"{path}: two TIMES lines of the run {kv['run']}")
                same[kv["run"]] = kv["same_bytes_as_full"]
            elif where is not None and line.startswith("RESULT "):
                runs[where].append(M20.fields(line))
    return runs, same


def check_run(path, name, lines, same, main):
    """Exits naming what does not hold of a run of step 7; returns its figures."""
    fail = lambda why: sys.exit(f"{path}: the run {name}: {why}")       # noqa: E731
    words = name.split("-")
    prove = M20.one(path, lines, "card_prove")
    # The card lays a domain's inputs out unless the run's name says the host does (`tensor card-prove`).
    lay = "host" if "host" in words else "card"
    profile = "yes" if "profile" in words else "no"
    if (prove["table"], prove["lay"], prove["profile"]) != ("card", lay, profile):
        fail(f"its line names another table, layout or profile than the run's name")
    for k in ("T", "P", "R", "piece", "threads", "arguments", "cut_sumchecks", "proof_bytes", "card"):
        if prove[k] != main[k]:
            fail(f"its {k} is not the exit test's")
    if same.get(name) != "yes" or prove["proof_sha256"] != main["proof_sha256"]:
        fail("its proof is not the exit test's byte for byte, or no TIMES line says so")
    phases = [x for x in lines if x["what"] == "card_phase"]
    witness = [x for x in lines if x["what"] == "card_witness"]
    if abs(sum(float(x["seconds"]) for x in phases) - float(prove["proof_s"])) > 0.05 * len(phases) + 1.0:
        fail("its phases do not add up to the proof's time")
    funcs = [x for x in lines if x["what"] == "card_func"]
    if (profile == "yes") != bool(funcs):
        fail("the lines of the table's functions are there without the profile, or missing with it")
    for x in funcs:
        if x["scope"] not in SCOPES:
            fail(f"a function's scope is not one of the profile's: {x['scope']}")
    return {"name": name, "lay": lay, "profile": profile == "yes", "prove": prove, "phases": phases,
            "witness": witness, "funcs": funcs,
            "host": [x for x in lines if x["what"] == "card_host"],
            "parts": [x for x in lines if x["what"] == "card_part"]}


def phase_seconds(run, scope):
    what, names = SCOPES[scope]
    if what == "card_witness":
        return float(run["prove"]["witness_s"])
    got = [float(x["seconds"]) for x in run["phases"] if x["phase"] in names]
    if len(got) != len(names):
        sys.exit(f"the run {run['name']}: no line of the phase {names}")
    return sum(got)


def split(run):
    """[(scope, phase seconds, the card's work, moving, the host's work, [(function, calls, seconds)])] of a run
    with the profile. The host's work is the phase less the two others."""
    out = []
    for scope in SCOPES:
        total = phase_seconds(run, scope)
        funcs = [(x["func"], int(x["calls"]), float(x["seconds"])) for x in run["funcs"] if x["scope"] == scope]
        moving = sum(s for f, _, s in funcs if f in MOVING)
        work = sum(s for f, _, s in funcs if f not in MOVING)
        out.append((scope, total, work, moving, total - work - moving, sorted(funcs, key=lambda q: -q[2])))
    return out


def request_seconds(run):
    return float(run["prove"]["request_s"])


def plan_of_8_dec():
    """{card: (tensor proof projected by M16, SP1's step measured by M20 or M21, serving, the multiple)}: M16's
    projection of the tensor proof with SP1's step as measured (projected, since its first part is)."""
    out = {}
    for word, path in M20.RECORDS.items():
        f = M20.check(M20.parse(path), path)
        pr = M20.projected(word, int(f["prove"]["piece"]))
        sp1 = float(f["sp1"]["prove_s"])
        b, _ = M20.serving(word)
        out[word] = (pr["tensor"], sp1, b, (pr["tensor"] + sp1) / b)
    return out


def print_plan():
    plan = plan_of_8_dec()
    print("== the arithmetic of 8 Dec's plan (projected): M16's projection of the tensor proof, one tree a lookup "
          "argument (model/m16_cards.py; the work its bench did not time at the serving run's share of a card's peak "
          "rates, an assumption and not a bound), with SP1's step as M20 and M21 measured it: "
          + "; ".join(f"the {w}: {t:.2f} s projected and {s:.3f} s measured over {b:.6f} GPU-seconds of serving, "
                      f"{m:,.0f} times" for w, (t, s, b, m) in plan.items())
          + ". The L40S's serving time is of M12's third machine (measured, another machine); the H200's is the "
            "benchmark's (asserted), with no control")
    return plan


def ledger(paths=()):
    """[(record, card, seconds, run)] of every machine of the records given and of the records of items 16 to 19
    there are."""
    out, seen = [], set()
    for path in list(paths) + LEDGER:
        real = os.path.realpath(path)
        if real in seen or not os.path.exists(path):
            continue
        seen.add(real)
        out += [(os.path.relpath(path, ROOT),) + m for m in M20.machines(path)]
    return out


def print_ledger(extra=None, paths=()):
    rented = ledger(paths)
    used = sum(s for _, _, s, _ in rented) / 3600
    parts = "; ".join(f"{card} {s / 3600:.3f} ({run}, {rec})" for rec, card, s, run in rented) or "none yet"
    print(f"== GPU-hours of items 16 to 19 (derived from the records' MACHINE lines: each machine from its creation "
          f"to its release, as the laptop's clock read them; not a billed figure): {parts}; in all {used:.3f} of the "
          f"cap of {CAP_GPU_HOURS}")
    if extra is not None:
        fits = used + extra <= CAP_GPU_HOURS
        print(f"   the next rental, {extra:.2f} GPU-hours expected: {used + extra:.3f} in all, "
              f"{'within' if fits else 'OVER'} the cap of {CAP_GPU_HOURS}")
        return fits
    return True


def seconds(x):
    return f"{x:.3f} s"


def report(path):
    rec = M20.parse(path)
    f = M20.check(rec, path)
    x = M20.figures(f)
    word, p = f["word"], f["prove"]
    if word != "L40S":
        sys.exit(f"{path}: item 16 is measured on an L40S, not on the {word}")
    runs, same = parse_runs(path)
    if set(same) != set(runs):
        sys.exit(f"{path}: the TIMES lines name other runs than the sections")
    got = {name: check_run(path, name, lines, same, p) for name, lines in runs.items()}
    old_path = M20.RECORDS["L40S"]
    old = M20.check(M20.parse(old_path), old_path)
    ox = M20.figures(old)
    bytes_are = ("the bytes of M20's proof (its SHA-256)" if p["proof_sha256"] == old["prove"]["proof_sha256"]
                 else "NOT the bytes of M20's proof")
    ratio, sentence = M20.control(word, f["smallest"])
    oratio, _ = M20.control(word, old["smallest"])
    c = rec["card"]
    print(f"== {os.path.relpath(path, ROOT)}: {c['smi']['name']}, {CPUS} CPUs ({c['cpus'].get('model', '?')}); the "
          f"card's check passed before any time was taken")
    print(f"   the exit test (the lookups' inputs laid out on the {p['lay']}, {p['recounted']} domains counted again "
          f"on the CPUs): the witness {float(p['witness_s']):.3f} s, the proof {float(p['proof_s']):.3f} s, SP1's "
          f"compressed proof {x['sp1']:.3f} s: {x['total']:.3f} s (measured); the proof {int(p['proof_bytes']):,d} "
          f"bytes, {bytes_are}, "
          f"accepted natively, SP1's proof VERIFIED on the card's machine and on the laptop; the card's peak "
          f"{float(p['card_peak_MB']):,.0f} MB of {float(p['card_memory_MB']):,.0f} MB, the process's "
          f"{float(p['peak_rss_MB']):,.1f} MB")
    print("   the witness (measured): " + "; ".join(f"{w['part']} {float(w['seconds']):.3f} s" for w in f["witness"]))
    print("   the proof by phase (measured): " + "; ".join(f"{q['phase']} {float(q['seconds']):.3f} s"
                                                         for q in f["phases"]))
    print(f"   {sentence}")
    print(f"-- the request on this {word}: {x['total']:.3f} s over {x['serving']:.6f} GPU-seconds of serving "
          f"({x['serving_how']}): {x['multiple']:,.0f} times serving (derived), "
          f"{'within' if x['multiple'] <= GOAL else 'over'} the goal of {GOAL:,d}; M20's run, on another machine with "
          f"an L40S: {ox['total']:.3f} s, {ox['multiple']:,.0f} times; the controls {ratio:.3f} here and "
          f"{oratio:.3f} there; this run's time is {x['total'] / ox['total']:.3f} of M20's (derived; two machines)")
    for name, run in got.items():
        rp = run["prove"]
        print(f"== the run {name} (step 7, the same machine; its proof the exit test's byte for byte): the witness "
              f"{float(rp['witness_s']):.3f} s, the proof {float(rp['proof_s']):.3f} s, together "
              f"{request_seconds(run):.3f} s (measured); the card's peak {float(rp['card_peak_MB']):,.0f} MB")
        print("   the witness: " + "; ".join(f"{w['part']} {float(w['seconds']):.3f} s" for w in run["witness"]))
        print("   the proof by phase: " + "; ".join(f"{q['phase']} {float(q['seconds']):.3f} s" for q in run["phases"]))
        if run["host"]:
            print("   the host's parts the passes time apart: "
                  + "; ".join(f"{h['part']} {float(h['seconds']):.3f} s" for h in run["host"]))
        if run["parts"]:
            print("   the prover's parts: " + "; ".join(f"{h['part']} {float(h['seconds']):.3f} s" for h in run["parts"]))
        if not run["profile"]:
            continue
        rows = split(run)
        print("   each phase split (the card's work and the moving measured, each function waited to its end; the "
              "host's work the rest of the phase, derived):")
        print("   | Phase | Seconds | The card's work | Moving | The host's work | The functions, most time first |")
        print("   |---|---|---|---|---|---|")
        for scope, total, work, moving, host, funcs in rows:
            top = "; ".join(f"{fn} {s:.2f} s ({n:,d})" for fn, n, s in funcs[:6])
            print(f"   | {scope} | {total:.3f} | {work:.3f} | {moving:.3f} | {host:.3f} | {top} |")
        for q in run["phases"]:
            if q["phase"] in HOST_ONLY:
                print(f"   | {q['phase']} | {float(q['seconds']):.3f} | 0.000 | 0.000 | {float(q['seconds']):.3f} | "
                      f"no call of the table |")
        tw, tm, th = (sum(r[k] for r in rows) for k in (2, 3, 4))
        th += sum(float(q["seconds"]) for q in run["phases"] if q["phase"] in HOST_ONLY)
        tot = request_seconds(run)
        print(f"   in all {tot:.3f} s: the card's work {tw:.3f} s ({tw / tot * 100:.1f} %), moving {tm:.3f} s "
              f"({tm / tot * 100:.1f} %), the host's work {th:.3f} s ({th / tot * 100:.1f} %) (derived)")
        zero = next(r for r in rows if r[0] == "zero-checks")
        print(f"   the zero-checks in this run: {zero[1]:.3f} s, of which the card's work {zero[2]:.3f} s, moving "
              f"{zero[3]:.3f} s and the host's work {zero[4]:.3f} s ({zero[4] / zero[1] * 100:.1f} %); the prover's "
              f"parts above name the host's")
    pairs = [("host", "card"), ("host-profile", "card-profile")]
    for a, b in pairs:
        if a in got and b in got:
            ta, tb = request_seconds(got[a]), request_seconds(got[b])
            print(f"-- on one machine, the witness and the proof: the run {a} {ta:.3f} s, the run {b} {tb:.3f} s, "
                  f"{tb / ta:.3f} of it (derived)")
    if "host" in got:
        ta = request_seconds(got["host"])
        print(f"-- on one machine, the witness and the proof: the run host {ta:.3f} s, the exit test "
              f"{x['request']:.3f} s, {x['request'] / ta:.3f} of it (derived); with SP1's step as the exit test "
              f"measured it, the host's way would be {(ta + x['sp1']) / x['serving']:,.0f} times serving and the exit "
              f"test is {x['multiple']:,.0f}")
    return x["multiple"]


def main(argv):
    if argv[:1] == ["--next"]:
        if len(argv) != 2:
            sys.exit("usage: python3 -I model/m22_card.py --next HOURS")
        return 0 if print_ledger(float(argv[1])) else 1
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m22_card.py [RECORD] | --next HOURS")
    path = argv[0] if argv else RECORD
    if argv and not os.path.exists(path):
        sys.exit(f"no record at {path}")
    if os.path.exists(path):
        multiple = report(path)
        print(f"== B's stop rule (D-025), GPT-2 124M over {LINE:,d} times serving on every card timed: "
              f"{'met' if multiple > LINE else 'not met'} on this L40S ({multiple:,.0f} times)")
    else:
        print(f"== no record yet ({os.path.relpath(path, ROOT)})")
    print_plan()
    print_ledger(paths=[path])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
