#!/usr/bin/env python3
"""Milestone M36: the figures of its runs on one H200 (research/runs/M36-h200.md) and one L40S
(research/runs/M36-card.md).

M36 moves two parts of build B's prover from the machine's CPUs to the card, for GPT-2 124M: the commitment's Merkle
trees (CARD_TREES=card) and the witness, a block of the model at a time (CARD_WITNESS=card). The H200 proved milestone
M35's five requests of 512 + 512 tokens in one `tensor card-session` with both switches on, then in another with both
off, then served GPT-2 124M by milestone M34's ladder. The L40S ran the card's checks and proved request 0 both ways.
This script reads the records' sections, refuses a record whose figures do not hold together, and prints the figures
the documents quote:

  - a reply of the session: the session's seconds, set-up with it, over the five requests (derived), switches on and
    off on one machine, and beside M35's session (model/m35_h200.py; another machine, with the same CPU model);
  - a request's parts, the mean of five: the witness, the tensor proof, SP1's proof; the trees' time;
  - the multiples of serving cost: a reply of the session over the benchmark's serving time in 32-bit floats
    (asserted) and over serving measured on the same machine (model/m34_h200.py's ladder);
  - what the benchmark's adapter would add to a reply if it took what it took in M35 (projected: M36 did not run
    through the adapter);
  - the tensor proofs: ten on the H200 and two on the L40S, each held to M35's, byte for byte by SHA-256;
  - the GPU-hours, from the records' MACHINE lines, against the caps.

Grades: a time, a span, a peak or a verdict of a record is measured; a mean, a sum, a ratio, a multiple and the
GPU-hours are derived here; the benchmark's serving time is asserted. One session each way: no spread is measured.
No security claim: VERIFIED means that SP1's verifier accepted the proof for the recorded program and that the public
values are the claim, C and the description's SHA-256; a refused changed case shows that this change was refused, and
nothing about changes that were not tried.

Run: python3 -I model/m36_h200.py [H200_RECORD [L40S_RECORD]]
"""
import importlib.util
import os
import statistics
import sys
from datetime import datetime

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
H200 = os.path.join(ROOT, "research", "runs", "M36-h200.md")
L40S = os.path.join(ROOT, "research", "runs", "M36-card.md")
CAP_H200, CAP_L40S = 1.5, 3.0     # GPU-hours, the caps of M36's plan, set before the rentals, 16 Dec 2026
CASES = 4                         # the changed cases tried on request 0's proof on the laptop


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M35 = load("m35_h200")
B, R, REQUESTS = M35.B, M35.R, M35.REQUESTS
words, ladder, refuse, block, rows = M35.words, M35.ladder, M35.refuse, M35.block, M35.rows
WAYS = {"on": ("table", "table"), "off": ("cpu", "cpu")}      # the witness's maker, the trees' maker


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def hours(path, lines, cap):
    """The GPU-hours of the MACHINE lines, refused over the cap."""
    total = 0.0
    for w in (words(l) for l in lines if l.startswith("MACHINE ")):
        a, b = (datetime.fromisoformat(w[k].replace("Z", "+00:00")) for k in ("created", "released"))
        if not a < b:
            refuse(path, f"a machine released before it was created: {w}")
        total += (b - a).total_seconds() / 3600
    if not 0 < total <= cap:
        refuse(path, f"{total:.3f} GPU-hours, not within the cap of {cap:g}")
    return total


def ways(path, lines, way, n):
    """The n requests' lines of one way of the switches: who made the witness and the trees is what the way says."""
    by, trees = rows(lines, "card_witness_by"), rows(lines, "card_trees")
    prove, claim = rows(lines, "card_prove"), rows(lines, "card_claim")
    if not len(by) == len(trees) == len(prove) == len(claim) == n:
        refuse(path, f"switches {way}: {len(by)}, {len(trees)}, {len(prove)}, {len(claim)} lines of the requests, not {n} each")
    if any((b["made_by"], b["refused"], t["made_by"]) != (WAYS[way][0], "no", WAYS[way][1]) for b, t in zip(by, trees)):
        refuse(path, f"switches {way}: a witness or a tree made the other way, or a witness the table refused")
    if any(c["accepted"] != "yes" or c["reply_equal_request"] != "yes" or c["R"] != R for c in claim):
        refuse(path, f"switches {way}: a proof not accepted, another reply or another root R")
    compared = {"on": "not_compared", "off": "yes"}[way]
    if any(c["outputs_equal_crates_model"] != compared for c in claim):
        refuse(path, f"switches {way}: outputs_equal_crates_model is not {compared}")
    if any(p["recounted"] != "0" or p["P"] != "512" or p["R"] != "512" for p in prove):
        refuse(path, f"switches {way}: a request recounted by the CPU, or not of 512 + 512 tokens")
    return prove


def host(lines, part, n):
    """The mean over the n requests of the seconds of one `part` of the host's lines."""
    s = [float(r["seconds"]) for r in rows(lines, "card_host") if r["part"] == part]
    return sum(s) / n


def phases(lines, n):
    """{phase of the tensor proof: its mean seconds over the n requests}, the longest first."""
    total = {}
    for p in rows(lines, "card_phase"):
        total[p["phase"]] = total.get(p["phase"], 0.0) + float(p["seconds"])
    return dict(sorted(((k, v / n) for k, v in total.items()), key=lambda x: -x[1]))


def session(path, text, way):
    """One session of five requests: its lines hold together, and its figures."""
    lines = block(path, text, f"The session with the switches {way}")
    prove = ways(path, lines, way, REQUESTS)
    setup, whole = rows(lines, "card_session_setup"), rows(lines, "card_session")
    sp1, req = rows(lines, "card_sp1_prove"), rows(lines, "card_session_request")
    if not (len(setup) == len(whole) == 1 and len(sp1) == len(req) == REQUESTS):
        refuse(path, f"switches {way}: not one session of {REQUESTS} requests")
    if [int(r["index"]) for r in req] != list(range(REQUESTS)):
        refuse(path, f"switches {way}: the requests are not 0 to 4 in order")
    if (setup[0]["R"], setup[0]["R_from"], setup[0]["backend"]) != (R, "saved", "cuda"):
        refuse(path, f"switches {way}: R not GPT-2 124M's, not read back, or SP1 not on the card")
    if any(s["public_values_equal_claim_C_description"] != "yes" for s in sp1):
        refuse(path, f"switches {way}: an SP1 proof whose public values are not the claim")
    seconds, setup_s = float(whole[0]["seconds"]), float(setup[0]["setup_s"])
    parts = setup_s + sum(float(r["seconds"]) for r in req)
    if abs(parts - seconds) > 0.01 * seconds:
        refuse(path, f"switches {way}: the set-up and the requests sum to {parts:.3f} s, not {seconds:.3f} s within 1 %")
    made, moved = host(lines, "trees", REQUESTS), host(lines, "trees: what they are made of, to the host", REQUESTS)
    return {"seconds": seconds, "a": seconds / REQUESTS, "setup": setup_s, "lines": lines,
            "witness": statistics.mean(float(p["witness_s"]) for p in prove),
            "tensor": statistics.mean(float(p["proof_s"]) for p in prove),
            "sp1": statistics.mean(float(s["prove_s"]) for s in sp1),
            "trees": made + moved, "trees_made": made, "trees_moved": moved, "phases": phases(lines, REQUESTS), "sha": [p["proof_sha256"] for p in prove],
            "peak": max(int(p["card_peak_MB"]) for p in prove), "rss": max(float(p["peak_rss_MB"]) for p in prove)}


def m35():
    """M35's figures, its session's own seconds and its five tensor proofs' SHA-256."""
    f = M35.figures()
    lines = block(M35.RECORD, read(M35.RECORD), "The session's lines")
    seconds = float(rows(lines, "card_session")[0]["seconds"])
    return {"f": f, "seconds": seconds, "a": seconds / REQUESTS, "sha": [p["proof_sha256"] for p in rows(lines, "card_prove")],
            "adapter": f["a"] - seconds / REQUESTS}


def perm(path, lines):
    """SP1's permutation and a tree of 2^24 leaves on the card, held to SP1's own on the CPUs; the tree's two times."""
    p, t = rows(lines, "card_perm"), rows(lines, "card_tree")
    if len(p) != 1 or len(t) != 1 or (p[0]["table"], p[0]["equal"]) != ("card", "yes") or \
            (t[0]["table"], t[0]["equal"], t[0]["node_states_equal"]) != ("card", "yes", "yes"):
        refuse(path, "SP1's permutation or the tree on the card is not the CPUs'")
    return {"states": int(p[0]["states"]), "leaves": int(t[0]["leaves"]), "nodes": int(t[0]["node_states"]),
            "cpu": float(t[0]["cpu_s"]), "card": float(t[0]["table_s"])}


def checks(path, lines, want):
    """The card's checks by name: {name: the tests that passed}, each of `want` with exit code 0."""
    got = [words(l) for l in lines if l.startswith("CHECK ")]
    ok = {c["name"]: int(c["passed"]) for c in got if c["exit"] == "0"}
    if any(ok.get(name) != n for name, n in want.items()):
        refuse(path, f"the card's checks are not {want}: {ok}")
    return ok


def h200(path=H200):
    """Every figure of the H200's run, once the record's figures hold together; the record refused otherwise."""
    text, old = read(path), m35()
    machine = block(path, text, "The machine")
    gpu_hours = hours(path, machine, CAP_H200)
    tests = block(path, text, "The card's checks")
    checks(path, tests, {"trees": 4, "witness": 4})
    on, off = session(path, text, "on"), session(path, text, "off")
    if not on["sha"] == off["sha"] == old["sha"]:
        refuse(path, "the five tensor proofs are not M35's, both ways")
    proofs = [words(l) for l in block(path, text, "The tensor proofs, held to M35's") if l.startswith("PROOF ")]
    if [p["sha256"] for p in proofs] != old["sha"] * 2 or any(p["same"] != "yes" for p in proofs):
        refuse(path, "the proofs' files are not M35's five, twice")
    served = ladder(path, block(path, text, "The serving on the same machine"))
    laptop = block(path, text, "The proofs verified again, on the laptop")
    ok = [w for w in (words(l) for l in laptop if l.startswith("VERIFY ")) if (w["exit"], w["last"]) == ("0", "VERIFIED")]
    if sorted((w["switches"], w["request"]) for w in ok) != sorted((s, str(k)) for s in WAYS for k in range(REQUESTS)):
        refuse(path, f"{len(ok)} proofs VERIFIED on the laptop, not five each way")
    cases = [l for l in laptop if l.startswith("CHANGED ")]
    if len(cases) != CASES or any(" exit=1 last='REFUSED " not in l for l in cases):
        refuse(path, f"the {CASES} changed cases are not all refused")
    peaks = {w["switches"]: int(w["max_mib"]) for w in (words(l) for l in block(path, text, "The card's memory")
                                                       if l.startswith("SAMPLES "))}
    bench = old["f"]["bench"]
    return {"gpu_hours": gpu_hours, "on": on, "off": off, "m35": old, "served": served, "bench": bench,
            "bench_multiple": on["a"] / bench, "multiple": on["a"] / served["b"],
            "off_bench_multiple": off["a"] / bench, "off_multiple": off["a"] / served["b"],
            "through_adapter": on["a"] + old["adapter"], "perm": perm(path, tests), "peaks": peaks}


def l40s(path=L40S):
    """The L40S's figures: its checks, and request 0 proved both ways."""
    text, old = read(path), m35()
    gpu_hours = hours(path, block(path, text, "The machines"), CAP_L40S)
    tests = block(path, text, "The card's checks")
    checks(path, tests, {"trees": 4, "witness": 4, "witness-512": 1, "relations": 3})
    cut = [words(l) for l in tests if l.startswith("CHECK name=engine ")]
    if [int(c["passed"]) for c in cut] != [2, 4] or any(c["exit"] == "0" for c in cut):
        refuse(path, "the whole proofs' check is not two runs cut short, the second after 4 of its 5 tests")
    out = {"gpu_hours": gpu_hours, "perm": perm(path, tests), "engine": int(cut[-1]["passed"])}
    for way in WAYS:
        lines = block(path, text, f"Request 0 with the switches {way}")
        p = ways(path, lines, way, 1)[0]
        if p["proof_sha256"] != old["sha"][0]:
            refuse(path, f"switches {way}: request 0's tensor proof is not M35's")
        out[way] = {"witness": float(p["witness_s"]), "tensor": float(p["proof_s"]), "request": float(p["request_s"]),
                    "peak": int(p["card_peak_MB"]),
                    "trees": host(lines, "trees", 1) + host(lines, "trees: what they are made of, to the host", 1)}
    return out


def main(argv):
    path, card = argv[1] if len(argv) > 1 else H200, argv[2] if len(argv) > 2 else L40S
    f, c = h200(path), l40s(card)
    on, off, old, s = f["on"], f["off"], f["m35"], f["served"]
    print(f"== milestone M36: GPT-2 124M, sessions of {REQUESTS} requests of 512 + 512 tokens on one H200 ({os.path.relpath(path, ROOT)})")
    for name, w in (("on", on), ("off", off)):
        print(f"switches {name}: the session {w['seconds']:.3f} s (measured), {w['a']:.3f} s a reply (derived); once, {w['setup']:.3f} s")
        print(f"  a request, the mean of {REQUESTS}: the witness {w['witness']:.3f} s, the tensor proof {w['tensor']:.3f} s, "
              f"SP1's proof {w['sp1']:.3f} s (derived); the trees {w['trees']:.3f} s of the tensor proof, {w['trees_made']:.3f} s "
              f"to make and {w['trees_moved']:.3f} s to move what they are made of to the host")
        print("  the tensor proof's phases: " + ", ".join(f"{k} {v:.3f} s" for k, v in w["phases"].items()) + " (derived)")
        print(f"  the engine's peak on the card {w['peak']:,d} MB, the process's {w['rss']:,.0f} MB; the card's samples at most "
              f"{f['peaks'][name]:,d} MiB, SP1's server with it (measured)")
    print(f"M35's session, another machine with the same CPU model: {old['seconds']:.3f} s, {old['a']:.3f} s a reply; the "
          f"control, this machine's with the switches off over it: {off['a'] / old['a']:.3f}")
    print(f"on over off, one machine: a reply {off['a'] - on['a']:.3f} s less, {off['a'] / on['a']:.2f} times shorter; the witness "
          f"{off['witness'] / on['witness']:.1f} times; the trees {off['trees'] / on['trees']:.1f} times (derived)")
    print(f"served on the same machine in 32-bit floats: full load at c={s['full']}, {s['b']:.6f} GPU-seconds a reply (derived); "
          f"the ladder stopped after c={s['ran']}: {s['stopped']}")
    print(f"a reply over serving on the same machine: {f['multiple']:,.0f} times; switches off {f['off_multiple']:,.0f} (derived)")
    print(f"over the benchmark's serving time, {f['bench']:.6f} GPU-seconds (asserted): {f['bench_multiple']:,.0f} times; switches "
          f"off {f['off_bench_multiple']:,.0f} (derived)")
    print(f"through the benchmark's adapter, if it added what it added in M35, {old['adapter']:.3f} s a reply: "
          f"{f['through_adapter']:.3f} s and {f['through_adapter'] / f['bench']:,.0f} times (projected; M35's measured call gives "
          f"{old['f']['a']:.3f} s and {old['f']['bench_multiple']:,.0f})")
    for name, p in (("H200", f["perm"]), ("L40S", c["perm"])):
        print(f"{name}: SP1's permutation equal on {p['states']:,d} states; a tree of {p['leaves']:,d} leaves, its {p['nodes']:,d} "
              f"node states equal, {p['card']:.3f} s on the card and {p['cpu']:.3f} s on the CPUs (measured)")
    print(f"== the L40S ({os.path.relpath(card, ROOT)}): request 0 alone, one machine")
    for way in WAYS:
        w = c[way]
        print(f"switches {way}: the witness {w['witness']:.3f} s, the tensor proof {w['tensor']:.3f} s, {w['request']:.3f} s in all; "
              f"the trees {w['trees']:.3f} s (measured)")
    print(f"{c['engine']} of the 5 tests of whole proofs finished on the card")
    print(f"the tensor proofs: 10 on the H200 and 2 on the L40S, each M35's byte for byte (SHA-256)")
    print(f"GPU-hours: the H200 {f['gpu_hours']:.3f} of {CAP_H200:g}, the L40S {c['gpu_hours']:.3f} of {CAP_L40S:g}, "
          f"{f['gpu_hours'] + c['gpu_hours']:.3f} in all (derived)")


if __name__ == "__main__":
    main(sys.argv)
