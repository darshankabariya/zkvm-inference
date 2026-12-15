#!/usr/bin/env python3
"""Milestone M35: the figures of its run on one H200 (research/runs/M35-h200.md).

A session of five requests of GPT-2 124M, each of 512 + 512 tokens, proved on one rented H200 through the
inference-proofs benchmark's harness and the adapter of a fork (systems/zkvm-inference at commit d5d8de30, pinned at
this repository's commit 9cde090): the five replies written at once by `tensor model-request`, then the five requests
proved in one `tensor card-session`, with `tensor` built for x86-64-v4; then GPT-2 124M served on the same machine in
32-bit floats by the benchmark's ladder, as milestone M34 served it. This script reads the record's sections, refuses
a record whose figures do not hold together, and prints the figures the documents quote:

  - proving a reply: the prove call less the replies written between the generation marks, over the requests (both
    the harness's clock; derived), and its parts: the session's set-up once, each request's witness, tensor proof and
    SP1's compressed proof (measured; their means derived);
  - the multiples of serving cost: a reply's proving time over the benchmark's serving time in 32-bit floats
    (asserted, model/stage4_b.py's SERVING_H200) and over the serving time measured on the same machine, the full load
    of the ladder by the standard's rule (model/m34_h200.py's ladder, which this script imports);
  - the adapter's phases against the call (STANDARD.md 4.3: they sum to it within 1 %);
  - request 0 proved by both builds: the same tensor proof as the session's, and each build's time (measured);
  - the verdicts: every honest proof VERIFIED in the image and on the laptop, C1 to C3 and P1's proofs refused;
  - the replies against the adapter's test run of 14 Dec 2026;
  - the GPU-hours, from the record's MACHINE line, against the cap.

Grades: a time, a span, a peak or a verdict of the record is measured; a mean, a sum, a rate, a multiple and the
GPU-hours are derived here; the benchmark's serving time is asserted. One session, made once: no spread is measured.
No security claim: VERIFIED means that SP1's verifier accepted the proof for the recorded program and that the public
values are the claim, C and the description's SHA-256; a refused control shows that this change was refused, and
nothing about changes that were not tried.

Run: python3 -I model/m35_h200.py [RECORD]
"""
import importlib.util
import os
import statistics
import sys
from datetime import datetime

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M35-h200.md")
CAP_GPU_HOURS = 1.0       # the cap the maintainer set for M35 before the rental, 15 Dec 2026
REQUESTS = 5              # the benchmark's session: five requests (STANDARD.md 4.3, batches_per_session)
WITHIN = 0.01             # STANDARD.md 4.3: the adapter's phases sum to the prove call within 1 %
STATES_V4, STATES_V3 = 16, 8   # SP1's field packed for AVX-512 and for AVX2: states of the permutation a call
R = "96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777"   # GPT-2 124M's root (INTEGRATION.md)


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M34 = load("m34_h200")
B = M34.B                 # model/stage4_b.py
words, ladder, refuse, section = M34.words, M34.ladder, M34.refuse, M34.section


def block(path, text, title):
    """The lines of the one code block of `## title`."""
    lines = section(text, title, path)
    if lines.count("```text") != 1 or lines.count("```") != 1:
        refuse(path, f"the section '{title}' does not hold one code block")
    i, j = lines.index("```text"), lines.index("```")
    return lines[i + 1:j]


def blocks(path, text, title):
    """The lines of every code block of `## title`, block by block."""
    out, cur = [], None
    for line in section(text, title, path):
        if line == "```text":
            cur = []
        elif line == "```" and cur is not None:
            out.append(cur)
            cur = None
        elif cur is not None:
            cur.append(line)
    return out


def rows(lines, kind):
    """{key: value} of each line `RESULT kind ...`."""
    return [words(l) for l in lines if l.startswith(f"RESULT {kind} ")]


def verdicts(path, lines, honest):
    """The honest proofs accepted (VERIFIED) and C1 to C3 refused, from the lines of reverify_direct."""
    ok = [l for l in lines if l.startswith("honest-") and " verdict accept " in l and "'VERIFIED'" in l]
    refused = [l for l in lines if l.startswith(("C1-", "C2-", "C3-")) and " verdict reject raw_exit 1 " in l]
    if len(ok) != honest or len(refused) != 3:
        refuse(path, f"{len(ok)} honest proofs VERIFIED of {honest}, {len(refused)} of C1 to C3 refused")
    return len(ok), len(refused)


def figures(path=RECORD):
    """Every figure of the run, once the record's figures hold together; the record refused otherwise."""
    with open(path, encoding="utf-8") as f:
        text = f.read()
    machine = {l.split(" ", 1)[0]: words(l) for l in block(path, text, "The machine")}
    held = datetime.fromisoformat(machine["MACHINE"]["released"].replace("Z", "+00:00")) - \
        datetime.fromisoformat(machine["MACHINE"]["created"].replace("Z", "+00:00"))
    gpu_hours = held.total_seconds() / 3600
    if gpu_hours > CAP_GPU_HOURS:
        refuse(path, f"{gpu_hours:.3f} GPU-hours, over the cap of {CAP_GPU_HOURS}")

    ev = block(path, text, "The prove call: the harness's events and marks, the adapter's phases")
    at = {}
    for l in ev:
        if l.startswith(("EVENT ", "MARK ")):
            w = words(l)
            at.setdefault(w["name"], []).append(int(w["mono_ns"]))
    call = (at["prove.end"][0] - at["prove.start"][0]) / 1e9
    replies_s = (at["generation.end"][0] - at["generation.start"][0]) / 1e9
    released = sorted(at.get("proof.released", []))
    if len(released) != REQUESTS or not at["prove.start"][0] < released[0] <= released[-1] <= at["prove.end"][0]:
        refuse(path, f"{len(released)} proofs released inside the prove call, not {REQUESTS}")
    if not at["prove.start"][0] < at["generation.start"][0] < at["generation.end"][0] < released[0]:
        refuse(path, "the replies were not written between the call's start and its first proof")
    phases = {words(l)["name"]: float(words(l)["seconds"]) for l in ev if l.startswith("PHASE ")}
    prove_phases = sum(v for k, v in phases.items() if k.startswith("prove."))
    if abs(prove_phases - call) > WITHIN * call:
        refuse(path, f"the adapter's phases of prove sum to {prove_phases:.3f} s, not within 1 % of {call:.3f} s")
    metric = {words(l)["name"]: float(words(l)["value"]) for l in ev if l.startswith("METRIC ")}
    if abs(metric["prove_call_seconds"] - call) > 1e-6 or int(metric["proofs_count"]) != REQUESTS:
        refuse(path, "the harness's metrics are not the call of the events, or not five proofs")
    run = [words(l) for l in ev if l.startswith("RUN ")]
    if len(run) != 1 or run[0]["status"] != "completed" or run[0]["failure"] != "None":
        refuse(path, f"the run is not completed: {run}")

    ses = block(path, text, "The session's lines")
    setup = rows(ses, "card_session_setup")
    if len(setup) != 1:
        refuse(path, f"{len(setup)} lines card_session_setup, not one")
    setup = setup[0]
    if (int(setup["requests"]), int(setup["states_a_call"]), setup["R_from"], setup["R"], setup["backend"]) != \
            (REQUESTS, STATES_V4, "saved", R, "cuda"):
        refuse(path, f"the session's set-up is not five requests on the card, {STATES_V4} states a call, R saved: {setup}")
    prove, sp1, req = rows(ses, "card_prove"), rows(ses, "card_sp1_prove"), rows(ses, "card_session_request")
    trees = rows(ses, "card_trees")
    if not (len(prove) == len(sp1) == len(req) == len(trees) == REQUESTS):
        refuse(path, f"{len(prove)}, {len(sp1)}, {len(req)} lines of the requests, not {REQUESTS} each")
    if [int(r["index"]) for r in req] != list(range(REQUESTS)):
        refuse(path, "the requests are not 0 to 4 in order")
    if any(int(t["states_a_call"]) != STATES_V4 for t in trees):
        refuse(path, f"a request's trees not packed {STATES_V4} states a call")
    if any(s["public_values_equal_claim_C_description"] != "yes" or float(s["setup_s"]) != 0 for s in sp1):
        refuse(path, "an SP1 proof whose public values are not the claim, or a key set up again")
    if any(float(p["commit_R_s"]) != 0 or p["R"] != str(512) for p in prove):
        refuse(path, "a request that made R again, or a reply not of 512 tokens")
    witness = [float(p["witness_s"]) for p in prove]
    tensor = [float(p["proof_s"]) for p in prove]
    sp1_s = [float(s["prove_s"]) for s in sp1]
    session = rows(ses, "card_session")
    if len(session) != 1:
        refuse(path, "no line card_session")
    bytes_ = {int(s["proof_bytes"]) for s in sp1}
    if len(bytes_) != 1:
        refuse(path, f"SP1's proofs of {sorted(bytes_)} bytes, not one size")

    both = block(path, text, "Request 0 proved again by both builds")
    bt, bp = rows(both, "card_trees"), rows(both, "card_prove")
    sha = {l.split()[1]: l.split()[0] for l in both if len(l.split()) == 2 and len(l.split()[0]) == 64}
    if [int(t["states_a_call"]) for t in bt] != [STATES_V3, STATES_V4] or len(bp) != 2:
        refuse(path, f"request 0 not proved by the v3 build then the v4 build: {[t['states_a_call'] for t in bt]}")
    if not (sha["/b/v3.proof"] == sha["/b/v4.proof"] == prove[0]["proof_sha256"] == bp[0]["proof_sha256"]
            == bp[1]["proof_sha256"]) or sha["/b/v3.claim"] != sha["/b/v4.claim"]:
        refuse(path, "the two builds' tensor proofs of request 0, or the session's, differ")

    served = ladder(path, block(path, text, "The serving on the same machine"))

    image, laptop, p1 = blocks(path, text, "The proofs verified again")
    verdicts(path, image, REQUESTS)
    verdicts(path, laptop, REQUESTS)
    p1_refused = [l for l in p1 if l.startswith("P1 ") and " verdict reject raw_exit 1 " in l]
    if not p1 or p1[-1] != f"P1: {len(p1_refused)} proofs, accepted 0" or not p1_refused:
        refuse(path, f"P1's proofs not all refused: {p1[-1:]}")

    rep = [words(l) for l in block(path, text, "The replies") if l.startswith("REPLY ")]
    if len(rep) != REQUESTS or any(r["equal"] != "yes" for r in rep):
        refuse(path, "the five replies are not those of the run of 14 Dec 2026")

    a = (call - replies_s) / REQUESTS
    bench = B.SERVING_H200["gpt2"]
    return {"gpu_hours": gpu_hours, "call": call, "replies_s": replies_s, "a": a, "bench": bench,
            "bench_multiple": a / bench, "served": served, "multiple": a / served["b"],
            "all_in": call / REQUESTS, "setup": setup, "session_setup_s": float(setup["setup_s"]),
            "sp1_setup_s": float(setup["sp1_setup_s"]), "witness": statistics.mean(witness),
            "tensor": statistics.mean(tensor), "sp1": statistics.mean(sp1_s),
            "request": statistics.mean(witness) + statistics.mean(tensor) + statistics.mean(sp1_s),
            "phases": phases, "phases_sum": prove_phases, "gaps": [(b - c) / 1e9 for c, b in zip(released, released[1:])],
            "proof_bytes": bytes_.pop(), "card_peak_mib": metric["prove_gpu_memory_peak"],
            "v3_proof_s": float(bp[0]["proof_s"]), "v4_proof_s": float(bp[1]["proof_s"]),
            "same_proof": sha["/b/v4.proof"], "p1_refused": len(p1_refused)}


def main(argv):
    path = argv[1] if len(argv) > 1 else RECORD
    f = figures(path)
    s = f["served"]
    print(f"== milestone M35: GPT-2 124M, a session of {REQUESTS} requests of 512 + 512 tokens on one H200 ({os.path.relpath(path, ROOT)})")
    print(f"the prove call {f['call']:.3f} s; the replies written between the generation marks {f['replies_s']:.3f} s (measured)")
    print(f"proving a reply: ({f['call']:.3f} - {f['replies_s']:.3f}) / {REQUESTS} = {f['a']:.3f} s (derived); with the replies, "
          f"{f['all_in']:.3f} s a reply")
    print(f"once a session: {f['session_setup_s']:.3f} s, of which SP1's key {f['sp1_setup_s']:.3f} s; R read back "
          f"({f['setup']['R_from']}), {STATES_V4} states a call (measured)")
    print(f"a request, the mean of {REQUESTS}: the witness {f['witness']:.3f} s, the tensor proof {f['tensor']:.3f} s, SP1's "
          f"compressed proof {f['sp1']:.3f} s, {f['request']:.3f} s in all (derived from the measured)")
    print(f"the adapter's phases of prove sum to {f['phases_sum']:.3f} s, the call {f['call']:.3f} s "
          f"({100 * abs(f['phases_sum'] - f['call']) / f['call']:.2f} % apart; STANDARD.md 4.3 asks 1 %)")
    print("the proofs released " + ", ".join(f"{g:.1f}" for g in f["gaps"]) + " s apart")
    print(f"SP1's proof {f['proof_bytes']:,d} bytes; the card's peak {f['card_peak_mib']:,.0f} MiB (measured)")
    print(f"request 0 by both builds: one tensor proof, sha256 {f['same_proof']}; the tensor proof {f['v3_proof_s']:.3f} s "
          f"(x86-64-v3) and {f['v4_proof_s']:.3f} s (x86-64-v4), the same machine (measured)")
    for c, span, replies, r in s["rungs"]:
        mark = " <- the full load" if c == s["full"] else ""
        print(f"c={c:5d}: {replies:5d} replies in {span:7.3f} s, r {r:8.3f} replies a second{mark}")
    print(f"the ladder stopped after c={s['ran']}: {s['stopped']}")
    print(f"b = 1 / r at the full load, c={s['full']}: {s['b']:.6f} GPU-seconds a reply (derived)")
    print(f"over it: {f['multiple']:,.0f} times (derived)")
    print(f"over the benchmark's serving time in 32-bit floats, {f['bench']:.6f} GPU-seconds a reply (asserted): "
          f"{f['bench_multiple']:,.0f} times (derived)")
    print(f"verified: {REQUESTS} honest proofs in the image and on the laptop; C1 to C3 refused; P1's "
          f"{f['p1_refused']} proofs refused (measured)")
    print(f"GPU-hours {f['gpu_hours']:.3f} of the cap of {CAP_GPU_HOURS:g} (derived)")


if __name__ == "__main__":
    main(sys.argv)
