#!/usr/bin/env python3
"""Milestone M43's run on one H200, 20 Dec 2026: what A and B gave, from research/runs/M43-h200.md.

The record's section "The run on one H200, 20 Dec 2026" holds the run's own lines (the files of `scripts/m43-gpu.sh`,
copied; measured), the card's use and memory in each proof (derived from the run's samples by
`python3 -I model/m43_plan.py --samples`) and the SP1 proofs verified again on the laptop (measured). From them this
script derives, for GPT-2 124M's session and Llama 3.1 8B's, five requests of 512 + 512 tokens each, with A (R's copy
on the card made once a session) and B (CARD_SP1=overlap: request k's SP1 proof beside request k + 1's tensor proof):

1. the bytes: each tensor proof and claim against those of milestone M42's run, SP1's public values against the claim,
   the SP1 proofs verified again on the machine and on the laptop;
2. c, a reply of a session of five with the set-up marked and with it divided, and Llama 3.1 8B's multiple per request
   of a session of five over the benchmark's serving time (asserted, docs/01-baseline.md), beside model/m43_plan.py's
   projection and M42's sessions, which ran on another H200 with no control between the two machines;
3. A: R's copy, made by the first request and given to the four others, against the witness's inputs in M42's;
4. B: each pair against the same two proofs one after the other, from the session's own lone proofs: request 0's
   tensor proof less R's copy and the last request's SP1 proof (assumed: the other requests' proofs, alone, would take
   what those took); each proof's time beside the other over its time alone; the card's mean use;
5. the card's memory at its highest sample against the card and Llama 3.1 8B's census at 21;
6. the rental's time against model/m43_plan.py's projection.

Grades (README.md): the record's lines are measured, its lines USE and PEAK derived from measured samples; every sum,
mean, ratio and difference here is derived; the plan's figures are projected; the serving time is asserted.

    python3 -I model/m43_h200.py [RECORD]
"""
import contextlib
import importlib.util
import io
import os
import re
import statistics
import sys
from datetime import datetime, timezone

HERE = os.path.dirname(os.path.abspath(__file__))
RECORD = os.path.join(HERE, "..", "research", "runs", "M43-h200.md")
RUN = "## The run on one H200, 20 Dec 2026"
RENT = "### M43's rental"
GPT2 = "### GPT-2 124M, CARD_SP1=overlap, every block held"
L8 = "### Llama 3.1 8B, CARD_SP1=overlap, 21 blocks held"
LAPTOP = "### The SP1 proofs verified again on the laptop"
M42_L8 = "### Llama 3.1 8B, CARD_SP1=after, every block held"
M42_GPT2 = "### GPT-2 124M, CARD_SP1=beside, every block held"
PARTS = {"create_to_ssh_s": "the machine made and SSH ready", "ready_to_run_s": "the bundle sent and the run started",
         "setup_s": "Rust, protoc and SP1's GPU server", "build_s": "the build of the command tensor",
         "program_and_trees_s": "the program and the trees' check", "gpt2_s": "GPT-2 124M's session and its check",
         "llama3_8b_s": "Llama 3.1 8B's session and its check",
         "copy_and_delete_s": "the results copied off and the machine deleted"}


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


plan = load("m43_plan")
REQUESTS, words, rows = plan.REQUESTS, plan.words, plan.rows
PATH = RECORD


def refuse(why):
    sys.exit(f"m43_h200: {PATH}: {why}")


def section(text, heading):
    if "\n" + heading + "\n" not in text:
        refuse(f"no heading {heading!r}")
    return plan.section(text, heading)


def lines_of(lines, head):
    return [words(l) for l in lines if l.startswith(head + " ")]


def unix(stamp):
    return datetime.strptime(stamp, "%Y-%m-%dT%H:%M:%SZ").replace(tzinfo=timezone.utc).timestamp()


def session(lines, name, setting):
    """One of the run's sessions: its lines hold together; its figures (measured, and derived from them)."""
    s = plan.m42_session(lines, name, "overlap", setting)
    copies = rows(lines, "card_r_copy")
    if [c["copy"] for c in copies] != ["made"] + ["given"] * (REQUESTS - 1) or any(c["setting"] != setting for c in copies):
        refuse(f"{name}: R's copy is not made by the first request and given to the {REQUESTS - 1} others at {setting}")
    copy_s = sum(float(copies[0][k]) for k in ("packed_s", "sent_s", "side_s"))
    over = lines_of(lines, "OVERLAP")
    if [int(o["request"]) for o in over] != list(range(REQUESTS - 1)):
        refuse(f"{name}: not one line OVERLAP for each of the requests 0 to {REQUESTS - 2}")
    pairs = []
    for o in over:
        start = float(o["sp1_from_unix"])
        if abs(float(o["next_tensor_from_unix"]) - start) > 0.01:
            refuse(f"{name}: request {o['request']}'s SP1 proof and the next tensor proof did not start together")
        pairs.append(max(float(o["sp1_to_unix"]), float(o["next_tensor_to_unix"])) - start)
    marked = s["seconds"] - s["setup"]
    if abs(s["tensor"][0] + sum(pairs) + s["sp1"][-1] - marked) > 0.001 * marked:
        refuse(f"{name}: the first tensor proof, the pairs and the last SP1 proof do not sum to the session")
    same, proofs = lines_of(lines, "SAME"), lines_of(lines, "PROOF")
    if [int(x["request"]) for x in same] != list(range(REQUESTS)) or any(x["reference"] != "M42" for x in same):
        refuse(f"{name}: not a line SAME against M42's run for each request")
    if [(p["sha256"], p["claim_sha256"]) for p in proofs] != [(x["proof_sha256"], x["claim_sha256"]) for x in same]:
        refuse(f"{name}: a tensor proof or claim of the session is not the one held to M42's")
    verify = rows(lines, "card_sp1_verify")
    if len(verify) != 1 or verify[0]["verdict"] != "VERIFIED" or verify[0]["proof_sha256"] != proofs[0]["sp1_sha256"]:
        refuse(f"{name}: request 0's SP1 proof was not verified again on the machine")
    use = {(int(u["index"]), u["phase"]): float(u["mean_use"]) for u in lines_of(lines, "USE")}
    if sorted(use) != sorted((k, p) for k in range(REQUESTS) for p in ("tensor", "sp1")):
        refuse(f"{name}: not a line USE for each proof")
    peak = lines_of(lines, "PEAK")
    host = lines_of(lines, "HOSTPEAK")
    if len(peak) != 1 or len(host) != 1:
        refuse(f"{name}: not one line PEAK and one HOSTPEAK")
    t, sp = s["tensor"], s["sp1"]
    return dict(s, copy_s=copy_s, copies=copies, pairs=pairs, marked=marked, proofs=proofs, use=use,
                peak_mib=(int(peak[0]["tensor_MiB"]), int(peak[0]["sp1_server_MiB"])),
                host_kib=int(host[0]["max_rss_kib"]), verify=verify[0],
                t_alone=t[0] - copy_s, s_alone=sp[-1], t_beside=t[1:], s_beside=sp[:-1])


def projection(path):
    """model/m43_plan.py's figures for this run (projected), from its own output on the same record."""
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        plan.main([path])
    text = out.getvalue()

    def find(pattern):
        m = re.search(pattern, text, flags=re.M)
        if not m:
            refuse(f"model/m43_plan.py printed no line {pattern!r}")
        return [float(g) for g in m.groups()]
    return {"l8": find(r"^Llama 3\.1 8B, A and B at \d+ blocks held: c ([0-9.]+) to ([0-9.]+) s a reply"),
            "a": find(r"^  A under after: .*?; c ([0-9.]+) s a reply of a session of five \(([0-9.]+) to ([0-9.]+)\)"),
            "alone": find(r"^  one request proved alone with A: ([0-9.]+) s \(([0-9.]+) to ([0-9.]+)\)"),
            "gpt2": find(r"^GPT-2 124M, A and B, every block held: c ([0-9.]+) to ([0-9.]+) s a reply"),
            "billed": find(r"^  billed: ([0-9.]+) to ([0-9.]+) min, ([0-9.]+) to ([0-9.]+) GPU-hours")}


def main(argv):
    global PATH
    PATH = argv[0] if argv else RECORD
    text = open(PATH, encoding="utf-8").read()
    section(text, RUN)
    rent = section(text, RENT)
    g2 = session(section(text, GPT2), "GPT-2 124M", "all")
    l8 = session(section(text, L8), "Llama 3.1 8B", "21")
    m42 = {"l8": plan.m42_session(section(text, M42_L8), "Llama 3.1 8B", "after"),
           "gpt2": plan.m42_session(section(text, M42_GPT2), "GPT-2 124M", "beside")}
    proj = projection(PATH)
    b = 512 / plan.SERVED_RATE

    print("Milestone M43's run on one H200, 20 Dec 2026: GPT-2 124M's and Llama 3.1 8B's sessions of five requests of "
          "512 + 512 tokens with A and B (CARD_SP1=overlap); the record's lines measured, every figure below derived "
          "from them unless it says otherwise")

    # ----------------------------------------------------------------------------------------------- the bytes
    print("\n== 1. The bytes")
    prog = rows(rent, "model_program")
    if len(prog) != 1:
        refuse("not one line of the program")
    print(f"the program: {prog[0]['bytes']} bytes, SHA-256 {prog[0]['sha256'][:8]}...{prog[0]['sha256'][-4:]}, its key's "
          f"hash {prog[0]['vkey'][:10]}...{prog[0]['vkey'][-6:]} (measured: milestone M37's, unchanged)")
    laptop = section(text, LAPTOP)
    checked = lines_of(laptop, "VERIFY")
    for key, ses in (("gpt2", g2), ("llama3-8b", l8)):
        mine = [v for v in checked if v["model"] == key]
        if [int(v["request"]) for v in mine] != list(range(REQUESTS)) or any(v["result"] != "VERIFIED" for v in mine) \
                or [v["sp1_sha256"] for v in mine] != [p["sp1_sha256"] for p in ses["proofs"]]:
            refuse(f"{key}: the laptop did not verify each of the session's SP1 proofs")
    refused = [l for l in laptop if l.startswith("CHECK ")]
    if len(checked) != 2 * REQUESTS or not refused or any(" REFUSED " not in l + " " for l in refused):
        refuse("the laptop's lines are not ten proofs verified and the changed cases refused")
    print(f"each of the {2 * REQUESTS} tensor proofs and claims is the one of milestone M42's run for the same request, "
          f"byte for byte; each SP1 proof's public values are the claim, C and the description; request 0's SP1 proof of "
          f"each session verified again on the machine, and the {2 * REQUESTS} SP1 proofs on the laptop with "
          f"`tensor-model-verify` (measured); {len(refused)} changed cases refused, each for its reason (a refused case "
          f"says nothing of changes that were not tried)")

    # --------------------------------------------------------------------------------------------- the replies
    print("\n== 2. A reply of a session of five")
    print(f"serving time of a reply of Llama 3.1 8B: 512 / {plan.SERVED_RATE:,} = {b:.5f} GPU-s (asserted, the "
          f"benchmark's); {plan.GOAL:,} times it is {plan.GOAL * b:.1f} s")
    for key, name, ses, low_high in (("l8", "Llama 3.1 8B at 21 blocks held", l8, proj["l8"]),
                                     ("gpt2", "GPT-2 124M, every block held", g2, proj["gpt2"])):
        c, cd = ses["marked"] / REQUESTS, ses["seconds"] / REQUESTS
        old = m42[key]
        c42 = (old["seconds"] - old["setup"]) / REQUESTS
        mult = f"; multiple {c / b:,.0f} per request of a session of five ({cd / b:,.0f} with the set-up divided)" \
            if key == "l8" else ""
        print(f"{name}, A and B: session {ses['seconds']:.3f} s, set-up {ses['setup']:.3f} s (measured); c {c:.1f} s a "
              f"reply with the set-up marked, {cd:.1f} s with it divided{mult}")
        print(f"  projected by model/m43_plan.py: {low_high[0]:.1f} to {low_high[1]:.1f} s; M42's session "
              f"({'after' if key == 'l8' else 'beside'}, every block held, on another H200, no control between the two "
              f"machines): {c42:.1f} s")
    print(f"  Llama 3.1 8B's under {plan.GOAL:,} times needs {plan.GOAL * b:.1f} s a reply; with A alone the plan "
          f"projected {proj['a'][0]:.1f} s ({proj['a'][1]:.1f} to {proj['a'][2]:.1f})")
    one = l8["tensor"][0] + l8["s_alone"]
    m42_one = statistics.mean(m42["l8"]["tensor"]) + statistics.mean(m42["l8"]["sp1"])
    print(f"one request of Llama 3.1 8B proved alone with A, from the session's two lone proofs (request 0's tensor proof "
          f"with R's copy made, {l8['tensor'][0]:.3f} s, and the last SP1 proof, {l8['s_alone']:.3f} s): {one:.1f} s with "
          f"the set-up marked, multiple {one / b:,.0f} of one request proved alone; projected {proj['alone'][0]:.1f} s "
          f"({proj['alone'][1]:.1f} to {proj['alone'][2]:.1f}); M42's tensor and SP1 proofs {m42_one:.1f} s (another H200); "
          f"B gives one request proved alone nothing")

    # ------------------------------------------------------------------------------------------------------ A
    print("\n== 3. A: R's copy, made once a session")
    for name, ses, key in (("Llama 3.1 8B", l8, "l8"), ("GPT-2 124M", g2, "gpt2")):
        made, rest = ses["copies"][0], ses["inputs"][1:]
        print(f"{name}: R's copy, {int(made['int8_entries']):,} int8 entries and {int(made['side_entries']):,} of the "
              f"side table, made by request 0 in {ses['copy_s']:.3f} s (packed on the CPUs {float(made['packed_s']):.3f}, "
              f"sent {float(made['sent_s']):.3f}, side table {float(made['side_s']):.3f}) and given to the "
              f"{REQUESTS - 1} others (measured); the witness's inputs to the card {ses['inputs'][0]:.3f} s in request 0, "
              f"{min(rest):.3f} to {max(rest):.3f} s in the others (measured), {statistics.mean(ses['inputs']):.3f} s "
              f"a request, against {statistics.mean(m42[key]['inputs']):.3f} s in M42's session (another H200)")

    # ------------------------------------------------------------------------------------------------------ B
    print("\n== 4. B: request k's SP1 proof beside request k + 1's tensor proof")
    print("the session: request 0's tensor proof alone, then four pairs, then the last SP1 proof alone; one after the "
          "other is the order of M42's sessions, request by request; the lone proofs stand for the others' proofs "
          "alone (assumed)")
    for name, ses in (("Llama 3.1 8B", l8), ("GPT-2 124M", g2)):
        t, s = ses["t_alone"], ses["s_alone"]
        pairs = ses["pairs"]
        without = (ses["tensor"][0] + (REQUESTS - 1) * (t + s) + s) / REQUESTS
        c = ses["marked"] / REQUESTS
        u = ses["use"]
        ut, us = u[(0, "tensor")] / 100, u[(REQUESTS - 1, "sp1")] / 100
        lo, hi = max(t, s, ut * t + us * s), max(t + us * s, s + ut * t)
        side = statistics.mean([u[(k, "sp1")] for k in range(REQUESTS - 1)] + [u[(k, "tensor")] for k in range(1, REQUESTS)])
        print(f"{name}: alone, a tensor proof {t:.3f} s (request 0's, less R's copy) and an SP1 proof {s:.3f} s (the "
              f"last), {t + s:.3f} s one after the other; side by side, the four pairs {min(pairs):.3f} to "
              f"{max(pairs):.3f} s, {statistics.mean(pairs):.3f} s on average, {statistics.mean(pairs) / (t + s):.3f} of "
              f"one after the other")
        print(f"  beside the other, a tensor proof took {statistics.mean(ses['t_beside']):.3f} s, "
              f"{statistics.mean(ses['t_beside']) / t:.2f} times its time alone, and an SP1 proof "
              f"{statistics.mean(ses['s_beside']):.3f} s, {statistics.mean(ses['s_beside']) / s:.2f} times; the card's "
              f"mean use {u[(0, 'tensor')]:.1f} % in the tensor proof alone, {u[(REQUESTS - 1, 'sp1')]:.1f} % in the SP1 "
              f"proof alone, {side:.1f} % side by side")
        mean = statistics.mean(pairs)
        where = f"{mean - hi:.1f} s beyond the higher" if mean > hi else \
            f"within them, {hi - mean:.1f} s under the higher" if mean >= lo else f"{lo - mean:.1f} s under the lower"
        print(f"  the plan's bounds of a pair with these uses (at least the card's busy time shared with no loss, at most "
              f"each one's busy time added whole to the other's): {lo:.1f} to {hi:.1f} s; the pairs, {mean:.1f} s on "
              f"average, {where}")
        print(f"  c with B {c:.1f} s a reply (measured session), without B {without:.1f} s (one after the other, "
              f"derived): B {'saves' if without > c else 'costs'} {abs(without - c):.1f} s a reply of a session of "
              f"five, {abs(without - c) / without * 100:.1f} %")

    # ------------------------------------------------------------------------------------------------- memory
    print("\n== 5. The card's memory")
    card = [l for l in rent if l.startswith("card: ")]
    census = lines_of(rent, "CENSUS")
    m = re.match(r"card: (.+?), (\d+) MiB", card[0]) if len(card) == 1 else None
    if not m or len(census) != 1 or census[0]["fits"] != "yes":
        refuse("the rental's lines lack the card's or the census's")
    total_mib = int(m.group(2))
    for name, ses in (("Llama 3.1 8B", l8), ("GPT-2 124M", g2)):
        tm, sm = ses["peak_mib"]
        print(f"{name}: at its highest sample the command tensor held {tm:,} MiB and SP1's server {sm:,} MiB, "
              f"{tm + sm:,} MiB of the card's {total_mib:,} (derived from the samples, one a second: a shorter peak may "
              f"be missed); the host's highest resident memory {ses['host_kib'] / 2**20:.1f} GiB (measured)")
    c0 = census[0]
    need, line = int(c0["need_bytes"]), int(c0["line_bytes"])
    tm = l8["peak_mib"][0] * 2**20
    print(f"  Llama 3.1 8B's census at 21 (derived): the engine {int(c0['engine_beside_sp1_bytes']):,} bytes, SP1's "
          f"server {int(c0['sp1_server_bytes']):,}, the process's own {int(c0['own_bytes']):,}: {need:,} under the line "
          f"{line:,}; the command tensor's highest sample {tm:,} bytes, {tm / (int(c0['engine_beside_sp1_bytes']) + int(c0['own_bytes'])):.3f} "
          f"of the census's engine and own")

    # ------------------------------------------------------------------------------------------------- rental
    print("\n== 6. The rental")
    rent_w = [words(l) for l in rent if l.startswith("RENTAL run=m43 ")]
    mach = lines_of(rent, "MACHINE")
    if len(rent_w) != 1 or len(mach) != 1:
        refuse("not one line RENTAL of M43 and one MACHINE")
    r = {k: int(v) for k, v in rent_w[0].items() if k.endswith("_s")}
    billed = r.pop("billed_s", -1)
    if list(r) != list(PARTS):
        refuse(f"the line RENTAL of M43 does not give the parts {', '.join(PARTS)}")
    span = unix(mach[0]["released"]) - unix(mach[0]["created"])
    if abs(span - billed) > 1 or abs(sum(r.values()) - billed) > 2:
        refuse("the rental's parts, its line MACHINE and its billed time disagree")
    fetch = lines_of(rent, "FETCH")
    got = sum(int(f["bytes"]) for f in fetch if "bytes" in f)
    starts = [int(f["from_unix"]) for f in fetch if "from_unix" in f]
    ends = [int(f["to_unix"]) for f in fetch if "to_unix" in f]
    if not starts or not ends or any(f.get("same", "yes") != "yes" for f in fetch):
        refuse("the downloads' lines are not whole")
    pb = proj["billed"]
    print(f"billed {billed} s, {billed / 60:.1f} min, {billed / 3600:.2f} GPU-hours, from the call that made the machine "
          f"to its deletion (measured); projected {pb[0]:.1f} to {pb[1]:.1f} min, {pb[2]:.2f} to {pb[3]:.2f} GPU-hours")
    print("  " + ", ".join(f"{PARTS[k]} {v} s" for k, v in r.items()) + " (measured)")
    print(f"  the four files, {got:,} bytes, downloaded in {max(ends) - min(starts)} s beside the build, "
          f"{got / (max(ends) - min(starts)) / 1e6:.1f} MB/s, each held to its SHA-256")


if __name__ == "__main__":
    main(sys.argv[1:])
