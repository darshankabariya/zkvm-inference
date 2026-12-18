#!/usr/bin/env python3
"""Milestone M38: the figures of its run on one H200 (research/runs/M38-h200.md).

M38 lets the card's engine hold a request's values at their class by form and R as its int8 entries and a side table
(CARD_MEMORY=all), and hold N of GPT-2's blocks at once, the others made again by the card where a pass reads them
(CARD_MEMORY=N). Two H200s ran, one after the other. The first ran the checks of crates/tensor-card under the
feature cuda on GPT-2's template, all of which passed, and stopped after them on the run script's reading of a test's
line. The second ran the checks again, proved GPT-2 124M's request of 16 + 16 tokens three times with milestone M36's
switches and three times with CARD_MEMORY=all, then milestone M35's five requests of 512 + 512 tokens in three
sessions: M36's switches, CARD_MEMORY=all and CARD_MEMORY=2. This script reads the record's sections, refuses a record whose figures do not hold together, and prints
the figures the documents quote:

  - the GPU-hours, from the record's two MACHINE lines, each against the cap set before its rental, beside the
    projection of model/m38_plan.py; the card's check's time on each machine beside the plan's (the first machine
    stopped after its whole check had passed, on the run script's reading of a test's line, and ran nothing more);
  - the request of 16 + 16 tokens: the median of three, each way, beside milestone M37's medians on the laptop's CPUs
    (model/m37_layout.py): another machine and another prover, so set side by side and not divided;
  - each session: a reply (the session's seconds, its set-up with it, over its five requests), the engine's peak on
    the card (its own count of its buffers), the highest sample of the card's memory, and the makings of the blocks;
  - SP1's server's own memory on the card while it proves GPT-2 124M's guest, measured, beside the two figures the
    census derived from M36's samples (model/m38_census.py);
  - the census of research/runs/M38-census.md at 512 + 512 tokens, every block held and 2 blocks, beside the
    engine's peaks measured here;
  - the tensor proofs: the five of each session equal to the first session's, byte for byte (SHA-256);
  - request 0's SP1 proof of the first session verified again on the laptop.

Grades: a time, a span, a peak, a count or a verdict of the record is measured; a median, a mean, a sum, a ratio and the
GPU-hours are derived here; the census's figures are derived (model/m38_census.py) and the plan's projected
(model/m38_plan.py). One session each way: no spread of a session is measured. No security claim: VERIFIED means that
SP1's verifier accepted the proof for the recorded program and that the public values are the claim, C and the
description's SHA-256. Equal bytes mean that the card gave the same proof of these requests in each setting, and
nothing about other requests.

Run: python3 -I model/m38_h200.py [RECORD]
"""
import importlib.util
import os
import re
import statistics
import sys
from datetime import datetime

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M38-h200.md")
PROGRAM = os.path.join(ROOT, "crates", "tensor-model-verifier", "program.txt")
M37_RECORD = os.path.join(ROOT, "research", "runs", "M37-layout.md")
CAP = 1.5                 # GPU-hours, the master's cap for the rental, set before it, 18 Dec 2026
SMALL_RUNS = 3            # each way, scripts/m38-gpu.sh step 5
BLOCKS_N = 2              # the third session's setting, scripts/m38-gpu.sh --blocks
N_LAYER = 12              # GPT-2 124M's blocks
MB, MIB, GB = 10**6, 2**20, 10**9
# The card's checks (scripts/m38-gpu.sh step 3): each file of crates/tensor-card's tests, and the tests that pass.
CHECKS = {"trees": 4, "rows": 3, "classes": 4, "batching": 1, "witness": 4, "relations": 3, "engine": 4}
WAYS = {  # the session's way: (its section's title, the setting the engine printed)
    "m36": ("The session with M36's switches", "off"),
    "all": ("The session with every block held", "all"),
    "n": ("The session with 2 blocks held", str(BLOCKS_N)),
}


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M35 = load("m35_h200")
refuse, block = M35.refuse, M35.block
REQUESTS, R = M35.REQUESTS, M35.R


def words(line):
    """A line's words KEY=VALUE, a value in double quotes taken whole. Not shlex, as M35's reader is: the line
    card_memory names the scope "trees' leaves" as trees'_leaves, whose apostrophe shlex would take for a quote."""
    return {k: v[1:-1] if len(v) > 1 and v[0] == v[-1] == '"' else v
            for k, v in re.findall(r'(\w+)=("[^"]*"|\S*)', line)}


def rows(lines, kind):
    """The lines RESULT KIND of a section, as their words."""
    return [words(l) for l in lines if l.startswith(f"RESULT {kind} ")]


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def program():
    """The recorded program's ELF SHA-256 and its key's hash, as `tensor model-program` prints them."""
    rec = dict(l.split(" ", 1) for l in read(PROGRAM).splitlines() if l and not l.startswith("#"))
    return rec["elf_sha256"].strip(), rec["vkey_bytes32"].strip()


def machine(path, text):
    """The machines' lines: each machine's GPU-hours (refused over the cap), the second's code, program and R."""
    lines = block(path, text, "The machines")
    m = [words(l) for l in lines if l.startswith("MACHINE ")]
    if len(m) != 2:
        refuse(path, "not two MACHINE lines, the first machine's and the second's")
    spans = [tuple(datetime.fromisoformat(w[k].replace("Z", "+00:00")) for k in ("created", "released")) for w in m]
    hours = []
    for a, b in spans:
        h = (b - a).total_seconds() / 3600
        if not 0 < h <= CAP:
            refuse(path, f"a machine of {h:.3f} GPU-hours, not within the cap of {CAP:g}")
        hours.append(h)
    if not spans[0][1] < spans[1][0]:
        refuse(path, "the second machine was created before the first was released")
    code = [words(l) for l in lines if l.startswith("CODE ")]
    if len(code) != 1 or code[0]["paths_changed_since"] != "0":
        refuse(path, "the code is not one commit's, unchanged")
    elf, vkey = program()
    prog = rows(lines, "model_program")
    if len(prog) != 1 or (prog[0]["sha256"], prog[0]["vkey"]) != (elf, vkey):
        refuse(path, "the program built on the machine is not the recorded one")
    root = rows(lines, "model_root")
    if len(root) != 1 or root[0]["R"] != R:
        refuse(path, "R is not GPT-2 124M's")
    return {"hours": sum(hours), "each": hours, "spans": spans, "commit": code[0]["commit"], "card": m[1]["card"]}


def first(path, text):
    """The first machine's check: every file with exit code 0 and its tests passed, then the run script's stop."""
    lines = block(path, text, "The first machine's check")
    code = [words(l) for l in lines if l.startswith("CODE ")]
    if len(code) != 1 or code[0]["paths_changed_since"] != "0":
        refuse(path, "the first machine's code is not one commit's, unchanged")
    got = {c["name"]: c for c in (words(l) for l in lines if l.startswith("CHECK "))}
    if {k: (c["exit"], int(c["passed"])) for k, c in got.items()} != {k: ("0", n) for k, n in CHECKS.items()}:
        refuse(path, f"the first machine's checks are not {CHECKS}, each with exit code 0: {got}")
    stop = [l for l in lines if l.startswith("M38 GPU STOPPED: the card's check ")]
    if len(stop) != 1 or " did not run " not in stop[0]:
        refuse(path, "the first machine did not stop on the run script's reading of a test's line")
    return {"wall": sum(int(c["wall_s"]) for c in got.values()), "commit": code[0]["commit"]}


def checks(path, text):
    """The card's checks: each file with exit code 0 and its tests passed; the check's time."""
    lines = block(path, text, "The card's checks")
    got = {c["name"]: c for c in (words(l) for l in lines if l.startswith("CHECK "))}
    if {k: (c["exit"], int(c["passed"])) for k, c in got.items()} != {k: ("0", n) for k, n in CHECKS.items()}:
        refuse(path, f"the card's checks are not {CHECKS}, each with exit code 0: {got}")
    whole = [words(l) for l in lines if l.startswith("CHECKED ")]
    if len(whole) != 1:
        refuse(path, "not one line CHECKED")
    perm, tree = rows(lines, "card_perm"), rows(lines, "card_tree")
    if len(perm) != 1 or len(tree) != 1 or perm[0]["equal"] != "yes" or tree[0]["equal"] != "yes":
        refuse(path, "SP1's permutation or the tree on the card is not the CPUs'")
    failed = [l for l in lines if l.startswith("test ") and l.endswith(" FAILED")]
    if failed:
        refuse(path, f"a test failed: {failed}")
    return {"wall": int(whole[0]["wall_s"]), "files": {k: int(c["wall_s"]) for k, c in got.items()}}


def small(path, text):
    """GPT-2 124M's request of 16 + 16 tokens: three runs each way, every proof the same bytes; each run's request_s."""
    lines = block(path, text, "The request of 16 + 16 tokens")
    runs, cur = {}, None
    for l in lines:
        g = re.fullmatch(r"# (m36|all), run (\d)", l)
        if g:
            cur = runs.setdefault((g[1], int(g[2])), [])
        elif cur is not None and l.startswith("RESULT "):
            cur.append(l)
    if sorted(runs) != sorted((w, i) for w in ("m36", "all") for i in range(1, SMALL_RUNS + 1)):
        refuse(path, f"the runs of 16 + 16 tokens are not three each way: {sorted(runs)}")
    shas = {words(l)["sha256"] for l in lines if l.startswith("SMALLPROOF ")}
    if len([l for l in lines if l.startswith("SMALLPROOF ")]) != 2 * SMALL_RUNS or len(shas) != 1:
        refuse(path, "the six proofs of 16 + 16 tokens are not the same bytes")
    out = {"m36": [], "all": [], "sha": shas.pop()}
    for (way, _), got in sorted(runs.items()):
        prove, mem, by = rows(got, "card_prove"), rows(got, "card_memory"), rows(got, "card_witness_by")
        if len(prove) != 1 or len(mem) != 1 or len(by) != 1:
            refuse(path, f"a run of 16 + 16 tokens ({way}) without its lines")
        if (prove[0]["P"], prove[0]["R"], prove[0]["recounted"], by[0]["made_by"], by[0]["refused"]) != ("16", "16", "0", "table", "no"):
            refuse(path, f"a run of 16 + 16 tokens ({way}) not of 16 + 16 tokens, recounted, or its witness not the card's")
        if mem[0]["setting"] != {"m36": "off", "all": "all"}[way]:
            refuse(path, f"a run of 16 + 16 tokens ({way}) at the setting {mem[0]['setting']}")
        out[way].append({"request": float(prove[0]["request_s"]), "peak": int(prove[0]["card_peak_MB"])})
    for way in ("m36", "all"):
        out[f"{way}_median"] = statistics.median(r["request"] for r in out[way])
    return out


def session(path, text, way):
    """One session of five requests: its lines hold together, and its figures."""
    title, setting = WAYS[way]
    lines = block(path, text, title)
    setup, whole = rows(lines, "card_session_setup"), rows(lines, "card_session")
    req, sp1, prove = rows(lines, "card_session_request"), rows(lines, "card_sp1_prove"), rows(lines, "card_prove")
    mem, by, claim = rows(lines, "card_memory"), rows(lines, "card_witness_by"), rows(lines, "card_claim")
    if not (len(setup) == len(whole) == 1 and len(req) == len(sp1) == len(prove) == len(mem) == len(by) == len(claim) == REQUESTS):
        refuse(path, f"{way}: not one session of {REQUESTS} requests with each request's lines")
    if [int(r["index"]) for r in req] != list(range(REQUESTS)):
        refuse(path, f"{way}: the requests are not 0 to 4 in order")
    if (setup[0]["R"], setup[0]["backend"], setup[0]["card_memory"]) != (R, "cuda", setting):
        refuse(path, f"{way}: R not GPT-2 124M's, SP1 not on the card, or the setting not {setting}")
    if any(m["setting"] != setting for m in mem) or any((b["made_by"], b["refused"]) != ("table", "no") for b in by):
        refuse(path, f"{way}: a request at another setting, or a witness not the card's")
    if any(p["recounted"] != "0" or p["P"] != "512" or p["R"] != "512" for p in prove):
        refuse(path, f"{way}: a request recounted by the CPU, or not of 512 + 512 tokens")
    if any(c["accepted"] != "yes" or c["reply_equal_request"] != "yes" or c["R"] != R for c in claim):
        refuse(path, f"{way}: a proof not accepted, another reply or another root R")
    if any(s["public_values_equal_claim_C_description"] != "yes" for s in sp1):
        refuse(path, f"{way}: an SP1 proof whose public values are not the claim")
    seconds, setup_s = float(whole[0]["seconds"]), float(setup[0]["setup_s"])
    parts = setup_s + sum(float(r["seconds"]) for r in req)
    if abs(parts - seconds) > 0.01 * seconds:
        refuse(path, f"{way}: the set-up and the requests sum to {parts:.3f} s, not {seconds:.3f} s within 1 %")
    for r in req:
        t = [float(r[k]) for k in ("tensor_from_unix", "tensor_to_unix", "sp1_from_unix", "sp1_to_unix")]
        if t != sorted(t):
            refuse(path, f"{way}: request {r['index']}'s times on the machine's clock are not in order")
    again = [int(m["made_again"]) for m in mem]
    if any(m["made_again_counting"] != "0" for m in mem):
        refuse(path, f"{way}: a block made again for the count")
    if way != "n":
        # Every block held: the engine counts no makings (the line's makings are empty) and makes none again.
        if any(m["makings"] for m in mem) or any(again):
            refuse(path, f"{way}: a block made again where every block is held")
        makings = []
    else:
        makings = [[int(x) for x in m["makings"].split(",")] if m["makings"] else [] for m in mem]
        if any(len(b) != N_LAYER or sum(x - 1 for x in b) != a for b, a in zip(makings, again)):
            refuse(path, f"{way}: the makings are not {N_LAYER} blocks' with their sum")
        if any(b[: BLOCKS_N - 1] != [1] * (BLOCKS_N - 1) for b in makings) or not all(again):
            refuse(path, f"{way}: the blocks held were made again, or the blocks that go were not")
    return {"seconds": seconds, "a": seconds / REQUESTS, "setup": setup_s, "req": req,
            "tensor": statistics.mean(float(r["tensor_s"]) for r in req),
            "sp1": statistics.mean(float(r["sp1_s"]) for r in req),
            "witness": statistics.mean(float(p["witness_s"]) for p in prove),
            "peak": max(int(p["card_peak_MB"]) for p in prove), "rss": max(float(p["peak_rss_MB"]) for p in prove),
            "makings": makings, "again": again, "sha": [p["proof_sha256"] for p in prove]}


def proofs(path, text, s):
    """Every tensor proof of the second and third sessions has the first session's SHA-256, request for request."""
    lines = [words(l) for l in block(path, text, "The tensor proofs, held to the first session's") if l.startswith("PROOF ")]
    first = [p["sha256"] for p in lines if p["way"] == "m36"]
    if first != s["m36"]["sha"]:
        refuse(path, "the first session's proofs are not its lines' proofs")
    for way in ("all", "n"):
        got = [p for p in lines if p["way"] == way]
        if [p["sha256"] for p in got] != first or [p["reference"] for p in got] != first or any(p["same"] != "yes" for p in got):
            refuse(path, f"{way}: the tensor proofs are not the first session's")
        if s[way]["sha"] != first:
            refuse(path, f"{way}: the session's lines give other proofs than the first session's")
    return first


def memory(path, text, s):
    """The card's samples: the highest of each session, and of SP1's server and of the prover in each request's parts."""
    lines = [words(l) for l in block(path, text, "The card's memory") if l.startswith("SAMPLES ")]
    out = {}
    for way in WAYS:
        whole = [x for x in lines if x.get("session") == way and x["part"] == "session"]
        parts = {(int(x["request"]), x["part"]): x for x in lines if x.get("session") == way and x["part"] in ("tensor", "sp1")}
        if len(whole) != 1 or sorted(parts) != sorted((k, p) for k in range(REQUESTS) for p in ("tensor", "sp1")):
            refuse(path, f"{way}: the samples are not of the session and of each request's two parts")
        for (k, part), x in parts.items():
            r = s[way]["req"][k]
            if (float(x["from_unix"]), float(x["to_unix"])) != (float(r[f"{part}_from_unix"]), float(r[f"{part}_to_unix"])):
                refuse(path, f"{way}: request {k}'s window of samples is not its {part} proof's")
            if int(x["rows"]) < 1:
                refuse(path, f"{way}: no sample inside request {k}'s {part} proof")
        sp1 = [int(parts[(k, "sp1")]["sp1_server_max_mib"]) for k in range(REQUESTS)]
        out[way] = {"max": int(whole[0]["max_mib"]), "rows": int(whole[0]["rows"]), "sp1": sp1,
                    "sp1_tensor": [int(parts[(k, "sp1")]["tensor_max_mib"]) for k in range(REQUESTS)],
                    "tensor_tensor": [int(parts[(k, "tensor")]["tensor_max_mib"]) for k in range(REQUESTS)],
                    "tensor_sp1": [int(parts[(k, "tensor")]["sp1_server_max_mib"]) for k in range(REQUESTS)]}
    return out


def verified(path, text):
    """Request 0's SP1 proof of the first session, verified again on the laptop."""
    lines = [words(l) for l in block(path, text, "The proof verified again, on the laptop") if l.startswith("VERIFY ")]
    if len(lines) != 1 or (lines[0]["exit"], lines[0]["last"]) != ("0", "VERIFIED") or lines[0]["request"] != "0":
        refuse(path, "request 0's proof is not VERIFIED on the laptop")
    return lines[0]


def m37_proof():
    """The SHA-256 of the CPU prover's proof of the request of 16 + 16 tokens with M37's build, on the laptop, as
    milestone M37's record gives it (its three runs `after-32-N`)."""
    got = set(re.findall(r"^([0-9a-f]{64})  out/m37/after-32-[123]\.proof$", read(M37_RECORD), flags=re.M))
    if len(got) != 1:
        refuse(M37_RECORD, "not one SHA-256 of M37's three proofs of 16 + 16 tokens")
    return got.pop()


def figures(path=RECORD):
    """Every figure of the run, once the record's figures hold together; the record refused otherwise."""
    text = read(path)
    s = {way: session(path, text, way) for way in WAYS}
    sm = small(path, text)
    if sm["sha"] != m37_proof():
        refuse(path, "the card's proof of 16 + 16 tokens is not the CPU prover's of M37's record")
    out = {"path": path, "machine": machine(path, text), "checks": checks(path, text), "small": sm,
           "sessions": s, "proofs": proofs(path, text, s), "memory": memory(path, text, s), "verify": verified(path, text),
           "first": first(path, text)}
    plan = load("m38_plan")
    out["plan"] = plan.plan()
    out["m37"] = plan.m37_ratio()
    census = load("m38_census")
    out["others"] = census.others()
    out["census"] = census.figures()
    return out


def gb(b):
    return f"{b / GB:.1f} GB"


def report(f):
    m, c, sm, s, mem = f["machine"], f["checks"], f["small"], f["sessions"], f["memory"]
    print(f"== milestone M38 on two H200s, one after the other ({os.path.relpath(f['path'], ROOT)}): GPT-2 124M, the card's memory by form")
    total = [sum(p[1][i] for p in f["plan"]) for i in range(3)]
    print(f"GPU-hours: {m['hours']:.3f} for the two machines (derived): the first {m['each'][0]:.3f}, from "
          f"{m['spans'][0][0]:%H:%M:%S} to {m['spans'][0][1]:%H:%M:%S} (UTC), the second {m['each'][1]:.3f}, from "
          f"{m['spans'][1][0]:%H:%M:%S} to {m['spans'][1][1]:%H:%M:%S}, each within the cap of {CAP:g}; model/m38_plan.py "
          f"projected {total[0] / 3600:.2f} ({total[1] / 3600:.2f} to {total[2] / 3600:.2f}) for one whole run")
    check = [p for p in f["plan"] if p[0].startswith("the card's check")][0][1]
    print(f"the card's check: {c['wall']} s, {c['wall'] / 60:.1f} min on the second machine, {f['first']['wall']} s, "
          f"{f['first']['wall'] / 60:.1f} min on the first, the sum of its files (measured; projected {check[0] / 60:.1f} min, "
          f"{check[1] / 60:.1f} to {check[2] / 60:.1f}); each file on the second: " +
          ", ".join(f"{k} {v} s" for k, v in c["files"].items()) + "; every test passed, each against the CPU's, on both")
    g1, after = f["m37"]
    for way, name in (("m36", "M36's switches"), ("all", "every block held")):
        runs = ", ".join(f"{r['request']:.3f}" for r in sm[way])
        print(f"16 + 16 tokens, {name}: {runs} s; the median {sm[f'{way}_median']:.3f} s (derived); the engine's peak "
              f"{max(r['peak'] for r in sm[way]):,d} MB (measured)")
    print(f"  every block held over M36's switches at this size: the median {sm['all_median'] / sm['m36_median']:.3f} times, "
          f"the engine's peak {max(r['peak'] for r in sm['all']) / max(r['peak'] for r in sm['m36']):.3f} (derived)")
    print(f"  beside the laptop's CPUs, M37's medians (another machine and prover, not divided): {after:.3f} s with M37's "
          f"layout, {g1:.3f} s with M33's; the six proofs the same bytes (SHA-256 {sm['sha'][:16]}...), the CPU prover's "
          f"proof of this request in M37's record (research/runs/M37-layout.md)")
    first = s["m36"]
    for way, (title, setting) in WAYS.items():
        w = s[way]
        print(f"{title[4].upper()}{title[5:]} (setting {setting}): the session {w['seconds']:.3f} s (measured), {w['a']:.3f} s a reply "
              f"(derived); once {w['setup']:.3f} s; a request, the mean of {REQUESTS}: the witness {w['witness']:.3f} s, the tensor "
              f"proof {w['tensor']:.3f} s, SP1's {w['sp1']:.3f} s (derived)")
        print(f"  the engine's peak on the card {w['peak']:,d} MB, the process's {w['rss']:,.0f} MB; the card's samples at most "
              f"{mem[way]['max']:,d} MiB ({gb(mem[way]['max'] * MIB)}) in the session (measured)")
        if way != "m36":
            print(f"  over M36's switches on this machine: a reply {w['a'] / first['a']:.3f} times, the engine's peak "
                  f"{w['peak'] / first['peak']:.3f} (derived)")
        if way == "n":
            print(f"  makings of the {N_LAYER} blocks, each request: " + "; ".join(",".join(map(str, b)) for b in w["makings"]) +
                  f"; made again {', '.join(map(str, w['again']))} times for {N_LAYER - BLOCKS_N + 1} blocks that go (measured)")
    sp1 = [x for way in WAYS for x in mem[way]["sp1"]]
    o = f["others"]
    print(f"SP1's server's own memory on the card while it proves GPT-2 124M's guest, the highest sample of each of the "
          f"{len(sp1)} SP1 proofs: {min(sp1):,d} to {max(sp1):,d} MiB, {gb(min(sp1) * MIB)} to {gb(max(sp1) * MIB)} (measured); "
          f"the census derived {gb(o['sp1_ways']['on'])} and {gb(o['sp1_ways']['off'])} from M36's samples (the card's "
          f"highest, less the engine's peak and the process's own) and took {gb(o['sp1'])}, {o['sp1'] / (max(sp1) * MIB):.3f} "
          f"of the highest measured (derived)")
    tt = [x for way in WAYS for x in mem[way]["sp1_tensor"]]
    ts = [x for way in WAYS for x in mem[way]["tensor_sp1"]]
    print(f"  beside it, the prover's own memory while SP1 proves: {min(tt):,d} to {max(tt):,d} MiB; SP1's server's while "
          f"the tensor proof runs: {min(ts):,d} to {max(ts):,d} MiB (measured)")
    for way, part in (("all", "GPT-2 124M, every block"), ("n", "GPT-2 124M, two blocks")):
        cen = f["census"]["runs"][part]["peak"]
        got, top = s[way]["peak"] * MB, mem[way]["max"] * MIB
        beside = cen + o["process"] + o["sp1"]
        print(f"the census at 512 + 512 tokens, {part[12:]} (derived, research/runs/M38-census.md): the engine {gb(cen)}, "
              f"measured {gb(got)}, the census over it {cen / got:.3f}; the card with the process and SP1's server beside "
              f"{gb(beside)}, the highest sample {gb(top)}, the census over it {beside / top:.3f}")
    print(f"the tensor proofs: the {REQUESTS} of each session the first session's, byte for byte (SHA-256); request 0's "
          f"SP1 proof VERIFIED on the laptop by the verifier of the recorded program")


def main(argv):
    path = argv[1] if len(argv) > 1 else RECORD
    report(figures(path))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
