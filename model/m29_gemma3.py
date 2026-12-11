#!/usr/bin/env python3
"""Milestone M29's figures (plan/ROADMAP.md, item 23, part 1; docs/07-stage4-build-b.md, section 15): Gemma 3 270M
through build B's general prover on the laptop's CPU, and GPT-2 124M against the build before, from the RESULT lines
of scripts/m29-gemma3.sh.

    python3 -I model/m29_gemma3.py                 # the record, research/runs/M29-gemma3.md
    python3 -I model/m29_gemma3.py LOG [LOG]       # logs of scripts/m29-gemma3.sh (out/m29/gemma3.log, full.log)
    python3 -I model/m29_gemma3.py --derive        # Gemma 3 270M's full request: its peak memory, derived

What it checks, and exits naming what does not hold:
- the guest programs: before, M28's (research/runs/M28-general.md); after, the one M29's exit test ran
  (research/runs/M29-general.md), which crates/tensor-model-verifier/program.txt recorded until milestone M30 recorded
  its own; the slice's and the block's, those of M15's record after Q35 and of M17's record, which M29 leaves as they
  were;
- GPT-2 124M: R by streaming the root of M19's record; each request of 16 + 16 tokens accepted on that R with its
  reply and crates/model's outputs; the six proofs the same bytes (M29 changed nothing of GPT-2's statement or its
  transcript); each build's guest accepted, stage after stage, its public values the claim, C and the SHA-256 of
  GPT-2 124M's description; no swap-out during a request;
- Gemma 3 270M: R's file is the one the request names; each request accepted on R, its reply the request file's and
  its outputs crates/gemma3's; its guest accepted stage after stage, its public values the claim, C and the SHA-256
  of descriptions/gemma-3-270m.txt; every tamper case made refused, and the window's case not made on a request
  shorter than the window; no swap-out during the request at 2^22 (the one at 2^27 is read for its memory only: a
  swap-out during it is reported beside its time, which is then not a figure to compare).

What it derives: the ratios of M29's stop rule (after over before, at most 1.05, the median of three runs for the
time, the guest's prover gas on the first proof); the guest's gas with the input rows (model/m14_verifier.py); and
the full request's peak memory before it is run (`derive_full`, its assumptions written there). No security claim:
a refused tamper case shows that this change was refused, and nothing about changes that were not tried. The CPU
prover's times predict no GPU, and nothing here compares the speed of two systems: the two builds are this
repository's, on one machine, in one run.

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
scripts/m10-setup.sh downloads it, and whoever runs that script is bound by them.
"""
import hashlib
import importlib.util
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M29-gemma3.md")
M28_EXIT = os.path.join(ROOT, "research", "runs", "M28-general.md")
M29_EXIT = os.path.join(ROOT, "research", "runs", "M29-general.md")
GEMMA_DESC = os.path.join(ROOT, "descriptions", "gemma-3-270m.txt")
GEMMA_SMALL_REQUEST = os.path.join(ROOT, "tests", "requests", "gemma3-16x16.txt")
GEMMA_FULL_REQUEST = os.path.join(ROOT, "tests", "requests", "gemma3-512x512.txt")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M28 = load("m28_general")
M19, M18, V = M28.M19, M28.M18, M28.V
M15, M17 = M18.M15, M18.M17

LIMIT = M28.LIMIT                 # the stop rule: within 5 % of the build before
SMALL_RUNS = M28.SMALL_RUNS       # runs of GPT-2's request of 16 + 16 tokens, each build
SMALL_PIECE = 22                  # the requests of 16 + 16 tokens, and the tamper cases (scripts/m29-gemma3.sh)
FULL_PIECE = 27                   # the smallest piece that holds Gemma 3 270M's full request: its logits' lookups,
                                  # 2^18 rows of the vocabulary by 2^9 of the reply, have 2^27 leaves each
GEMMA_CASES = 55                  # crates/tensor/model-prove/src/tamper.rs's cases of the rotated decoders, as
                                  # crates/tensor-host/tests/gemma3.rs holds them: the 34 of every model (the proof's
                                  # 22, the claim's 9, the description's 3) and 21 of the witness
WINDOW_CASE = "window"            # made only where a local block's window is shorter than the request: Gemma 3
                                  # 270M's 512 positions are longer than a request of 16 + 16 tokens, so its request
                                  # makes the other 54 (rotary_cases in tamper.rs)
SEMANTICS = b"intgemma3-v1"       # SPEC-0004's identifier, in the claim of a request of Gemma 3 270M
BUILDS = M28.BUILDS
ELEMENT, EXT = M19.ELEMENT, M19.EXT
TREE_BYTES_A_LEAF = 4 * EXT       # one lookup argument's tree held whole (crates/tensor/model-prove/src/gkr.rs): the
                                  # numerators and the denominators at its leaves, an extension element each, and the
                                  # layers above them, as many again
GIB = 2 ** 30
RE_STEP = re.compile(r"^RESULT m29_step build=(before|after) step=(\S+)$")
RE_SHA = re.compile(r"^([0-9a-f]{64})  (\S+)$")


def fail(msg):
    sys.exit(f"m29_gemma3: {msg}")


def parse(paths):
    """The RESULT lines and the usage lines of each build's steps, over one or more logs: {(build, step): {kind:
    [fields, ...], "rusage": {...}}}, the swap-outs and the free memory by run, and the files' SHA-256."""
    runs, swap, free, shas, machine = {}, {}, {}, {}, {}
    for path in paths:
        step, cmd = None, None
        with open(path, encoding="utf-8") as f:
            for line in f:
                line = line.rstrip("\n")
                if line.startswith("$ "):
                    cmd = line[2:].strip()
                    continue
                if cmd in M19.MACHINE and cmd not in machine:
                    machine[cmd] = line.strip()
                m = RE_SHA.match(line)
                if m:
                    shas[m.group(2)] = m.group(1)
                    continue
                m = RE_STEP.match(line)
                if m:
                    step = (m.group(1), m.group(2))
                    if step in runs:
                        fail(f"{path}: the step {step} twice")
                    runs[step] = {"rusage": {}}
                    continue
                if not line.startswith("RESULT "):
                    if step is not None:
                        m = M18.RE_USAGE.match(line)
                        if m:
                            runs[step]["rusage"][m.group(2)] = int(m.group(1))
                            continue
                        m = M18.RE_REAL.match(line)
                        if m:
                            runs[step]["rusage"]["real"] = float(m.group(1))
                    continue
                kind, f_ = line.split()[1], M18.fields(line)
                if kind == "swapouts":
                    swap[(f_["run"], f_["when"])] = int(f_["pages"])
                elif kind == "free":
                    free[f_["run"]] = f_
                elif step is not None:
                    runs[step].setdefault(kind, []).append(f_)
    return {"runs": runs, "swap": swap, "free": free, "shas": shas, "machine": machine}


def one(rec, step, kind):
    lines = rec["runs"].get(step, {}).get(kind, [])
    if len(lines) != 1:
        fail(f"{len(lines)} RESULT {kind} lines in the step {step}, one expected")
    return lines[0]


def no_swap(rec, run):
    sw = rec["swap"]
    if (run, "before") not in sw or (run, "after") not in sw:
        fail(f"no swap-outs read around the run {run}")
    if sw[(run, "after")] != sw[(run, "before")]:
        fail(f"the machine swapped during the run {run}: {sw[(run, 'after')] - sw[(run, 'before')]:,d} pages")


def request_file(path):
    return M18.request_file(path)


def claim_bytes(r_hex, q, semantics):
    """The claim of SPEC-0001, section 10 (model/m18_model.py's encoding), for a request of the model whose
    integers `semantics` names."""
    u32 = lambda x: x.to_bytes(4, "little")  # noqa: E731
    out = u32(M18.CLAIM_VERSION) + u32(M18.MODE_B) + bytes.fromhex(r_hex) + u32(len(semantics)) + semantics + u32(1)
    for toks in (q["prompt"], q["reply"]):
        out += u32(len(toks)) + b"".join(u32(t) for t in toks)
    return out


def description(path):
    with open(path, "rb") as f:
        text = f.read()
    return hashlib.sha256(text).hexdigest(), len(text)


def guest(rec, step, t, q, r_hex, semantics, desc_path, prove, claim):
    """The guest's total gas (reported, with the input rows) on a proof, and each stage's (name, gas); fails unless
    every stage exited 0 and the public values are the claim, C and the description's SHA-256."""
    lines = rec["runs"].get(step, {}).get("model_guest", [])
    stages = [g for g in lines if "stop" in g]
    public = [g for g in lines if "public_values" in g]
    if [int(g["stop"]) for g in stages] != list(range(len(M19.STAGES))) or any(g["exit"] != "0" for g in stages):
        fail(f"the guest of {step} did not run every stage with exit code 0")
    if any(int(g["T"]) != t for g in stages) or len(public) != 1:
        fail(f"the guest of {step}: not its lines")
    digest, length = description(desc_path)
    if public[0].get("description_sha256") != digest:
        fail(f"the guest of {step} did not read {os.path.relpath(desc_path, ROOT)}")
    want = claim_bytes(r_hex, q, semantics) + bytes.fromhex(claim["C"]) + bytes.fromhex(digest)
    if bytes.fromhex(public[0]["public_values"]) != want:
        fail(f"the guest of {step}: public values not the claim, C and the description's SHA-256")
    reported = int(stages[-1]["gas"])
    inputs = int(prove["proof_bytes"]) + int(claim["claim_bytes"]) + length
    by_stage = [(g["stage"], int(g["gas_of_stage"]), int(g["cycles"])) for g in stages]
    return {"reported": reported, "with_inputs": reported + inputs * V.omitted_per_byte(), "stages": by_stage,
            "wall_s": sum(float(g["wall_s"]) for g in stages)}


def accepted(rec, step, t, piece, reply, r_hex, outputs):
    p, c = one(rec, step, "model_prove"), one(rec, step, "model_claim")
    if (int(p["T"]), int(p["piece"])) != (t, piece):
        fail(f"{step}: a request at {p['T']} positions and 2^{p['piece']}, not at {t} and 2^{piece}")
    ok = (c["accepted"], c["reply_equal_request"], c.get(f"outputs_equal_{outputs}")) == ("yes",) * 3
    if not ok or int(c["reply_tokens"]) != reply or c["R"] != r_hex:
        fail(f"{step}: the request on {t} positions was not accepted with its reply and {outputs}'s outputs on R")
    return p, c, rec["runs"][step]["rusage"]


def m28_program():
    """(bytes, SHA-256, key) of the whole request's program of M28's exit test."""
    return M19.parse(M28_EXIT)["model_program"][-1]


def check_programs(rec, after_exit=M29_EXIT):
    """The guest programs: before, M28's exit test's; after, the program of the exit test `after_exit`, M29's unless
    another milestone's script names its own."""
    out = {}
    bp, ap = one(rec, ("before", "program"), "model_program"), one(rec, ("after", "program"), "model_program")
    if (int(bp["bytes"]), bp["sha256"], bp["vkey"]) != m28_program():
        fail("the guest before is not the program of M28's exit test")
    if (int(ap["bytes"]), ap["sha256"], ap["vkey"]) != M19.parse(after_exit)["model_program"][-1]:
        fail(f"the guest after is not the program of {os.path.relpath(after_exit, ROOT)}")
    q35 = M15.parse(M15.Q35_RECORD)["program"][-1]
    m17 = M17.parse(M17.DEFAULT_RECORD)["block_program"][-1]
    sl, bl = one(rec, ("after", "programs"), "program"), one(rec, ("after", "programs"), "block_program")
    if (int(sl["bytes"]), sl["sha256"], sl["vkey"]) != q35:
        fail("the slice's guest program is not the one of M15's record after Q35")
    if (int(bl["bytes"]), bl["sha256"], bl["vkey"]) != m17:
        fail("the block's guest program is not the one of M17's record")
    out["programs"] = (bp, ap, sl, bl)
    return out


def check_gpt2(rec):
    out = {}
    root = one(rec, ("after", "gpt2-root"), "model_root")
    r_hex = root["R"]
    if r_hex != M19.parse(M19.DEFAULT_RECORD)["root"][-1]["R"]:
        fail("GPT-2 124M's R is not M19's")
    if root.get("streamed") != "yes" or root.get("description_sha256") != M19.description()[0]:
        fail("GPT-2 124M's R was not made by streaming and saved with its description")
    out["gpt2_root"] = (root, rec["runs"][("after", "gpt2-root")]["rusage"])
    q = request_file(M19.SMALL_REQUEST)
    small = {b: [] for b in BUILDS}
    for b in BUILDS:
        for k in range(1, SMALL_RUNS + 1):
            small[b].append(accepted(rec, (b, f"small{k}"), M19.SMALL_T, SMALL_PIECE, 16, r_hex, "crates_model"))
            no_swap(rec, f"{b}-small{k}")
            if small[b][-1][0].get("R_from") != "saved":
                fail(f"{b}: R was not read from its saved file")
    proofs = {path: sha for path, sha in rec["shas"].items() if re.search(r"(before|after)-32-\d\.proof$", path)}
    if len(proofs) != 2 * SMALL_RUNS or len(set(proofs.values())) != 1:
        fail("the six proofs of GPT-2 124M's request of 16 + 16 tokens are not one and the same file")
    cs = {(c["C"], int(p["proof_bytes"])) for b in BUILDS for p, c, _ in small[b]}
    if len(cs) != 1:
        fail("the two builds' requests differ in C or in the proof's size")
    gas = {b: guest(rec, (b, "guest32"), M19.SMALL_T, q, r_hex, M18.SEMANTICS, M19.DESCRIPTION, *small[b][0][:2])
           for b in BUILDS}
    out.update(gpt2_r=r_hex, small=small, gas=gas, proof_sha=next(iter(proofs.values())))
    return out


def check_gemma(rec):
    out = {}
    q = request_file(GEMMA_SMALL_REQUEST)
    root = one(rec, ("after", "gemma-root"), "model_root")
    r_hex = root["R"]
    if root["sha256"] != q["commitment"] or q["semantics"] != SEMANTICS.decode():
        fail("Gemma 3 270M's weights file is not the one its request names")
    if root.get("streamed") != "yes" or root.get("description_sha256") != description(GEMMA_DESC)[0]:
        fail("Gemma 3 270M's R was not made by streaming and saved with its description")
    no_swap(rec, "gemma-root")
    out["root"] = (root, rec["runs"][("after", "gemma-root")]["rusage"])
    layout = {int(f_["T"]): f_ for f_ in rec["runs"][("after", "gemma-sizes")].get("model_layout", [])}
    if 32 not in layout or 1024 not in layout:
        fail("Gemma 3 270M is not laid out at 32 and 1,024 positions")
    out["layout"] = layout
    for piece in (SMALL_PIECE, FULL_PIECE):
        run = f"gemma-32-{piece}"
        out[piece] = accepted(rec, ("after", run), 32, piece, 16, r_hex, "crates_gemma3")
        if piece == SMALL_PIECE:
            no_swap(rec, run)
    # The run at 2^27 is for its peak memory, which the footprint counts whether its pages were in memory or swapped
    # out; if the machine swapped during it, its time is not a figure to compare, and the report says so.
    sw = rec["swap"]
    run = f"gemma-32-{FULL_PIECE}"
    if (run, "before") not in sw or (run, "after") not in sw:
        fail(f"no swap-outs read around the run {run}")
    out["swapped_27"] = sw[(run, "after")] - sw[(run, "before")]
    p, c, _ = out[SMALL_PIECE]
    out["gas"] = guest(rec, ("after", f"guest-gemma-32-{SMALL_PIECE}"), 32, q, r_hex, SEMANTICS, GEMMA_DESC, p, c)
    cases = rec["runs"][("after", "gemma-tamper")].get("model_tamper", [])
    each = [t for t in cases if "case" in t]
    totals = [t for t in cases if "refused" in t and "case" not in t]
    made = GEMMA_CASES - 1                 # every case but the window's (WINDOW_CASE)
    if len(each) != made or any(t["refused"] != "yes" or t["exit"] != "1" for t in each):
        fail(f"{len(each)} tamper cases, not every one refused with exit code 1 ({made} expected)")
    if any(t["name"] == WINDOW_CASE for t in each):
        fail("the window's case was made on a request shorter than the window")
    if not totals or totals[-1]["refused"] != str(made) or totals[-1]["made"] != str(made):
        fail("the tamper cases' total is not every case made and refused")
    out["tamper"] = each
    out["r_hex"] = r_hex
    full = ("after", f"gemma-1024-{FULL_PIECE}")
    if full in rec["runs"]:
        qf = request_file(GEMMA_FULL_REQUEST)
        out["full"] = accepted(rec, full, 1024, FULL_PIECE, 512, r_hex, "crates_gemma3")
        pf, cf, _ = out["full"]
        if pf["store"] != "mapped":
            fail("the full request's cells were not in mapped files")
        out["full_swapped"] = rec["swap"].get((full[1], "after"), 0) - rec["swap"].get((full[1], "before"), 0)
        out["full_gas"] = guest(rec, ("after", f"guest-gemma-1024-{FULL_PIECE}"), 1024, qf, r_hex, SEMANTICS,
                                GEMMA_DESC, pf, cf)
    return out


def derive_compare(g):
    med = {b: statistics.median(float(p["request_s"]) for p, _, _ in g["small"][b]) for b in BUILDS}
    d = {"time, 16 + 16 tokens (median of 3)": (med["before"], med["after"]),
         "gas, 16 + 16 tokens, SP1's report": (g["gas"]["before"]["reported"], g["gas"]["after"]["reported"]),
         "gas, 16 + 16 tokens, with the input rows": (g["gas"]["before"]["with_inputs"],
                                                      g["gas"]["after"]["with_inputs"])}
    return {k: (b, a, a / b) for k, (b, a) in d.items()}


def m28_figures():
    """M28's own figures of the build after, on the request of 16 + 16 tokens (research/runs/M28-compare.md): the
    median time and the guest's gas, reported."""
    runs, swap = M28.parse(M28.DEFAULT_RECORD)
    out = M28.check(runs, swap)
    med = statistics.median(float(p["request_s"]) for p, _, _ in out["small"]["after"])
    return med, out["gas"]["after"][M28.SMALL][0]


def gpt2_full():
    """GPT-2 124M's full request in M28's exit test (research/runs/M28-general.md): its peak footprint and resident
    memory, its cells and products' outputs, R's values, its piece."""
    rec = M19.parse(M28_EXIT)
    key = (M19.FULL_T, M19.FULL_PIECE)
    p, s = rec["mprove"][key], rec["sizes"][key]
    ru = rec["rusage"][("request", M19.FULL_T, M19.FULL_PIECE)]
    return {"footprint": ru["peak memory footprint"], "resident": ru["maximum resident set size"],
            "cells": int(p["cells_elements"]), "outputs": int(p["outputs_elements"]), "r_used": int(s["r_used"]),
            "piece": M19.FULL_PIECE, "free": rec["free"].get(f"request{M19.FULL_T}")}


def derive_full(gemma, page):
    """Gemma 3 270M's full request at a piece of 2^27, its cells and the products' outputs in mapped files: its peak
    memory, derived before it is run from GPT-2 124M's full request (M28's exit test) and Gemma's layout and short
    requests (measured). Three parts:
    - R's values, laid out in memory, 8 bytes each (counted: R's elements in use);
    - one lookup argument's tree, held whole while it is proved, one argument at a time (crates/tensor/model-prove,
      prover.rs and gkr.rs): 4 extension elements a leaf at the piece (counted); beside it the difference measured
      between Gemma's request of 16 + 16 tokens at 2^27 and at 2^22;
    - the rest, GPT-2's peak less its two parts above, taken to grow with the request's cells (an assumption: some of
      it, the batching's vectors and the commitment's columns in flight, does not grow, so the figure is high).
    The resident memory adds the pages of the mapped files in use, taken to grow with the cells too; the system can
    write them back and drop them, so the footprint, not the resident memory, is what must fit."""
    g = gpt2_full()
    lay = gemma["layout"][1024]
    cells = int(lay["request_used"])
    r_used = int(lay["r_used"])
    grow = cells / g["cells"]
    tree = lambda piece: TREE_BYTES_A_LEAF * 2 ** piece  # noqa: E731
    g_r, g_tree = g["r_used"] * ELEMENT, tree(g["piece"])
    g_rest = g["footprint"] - g_r - g_tree
    g_mapped = g["resident"] - g["footprint"]
    m_r, m_tree = r_used * ELEMENT, tree(FULL_PIECE)
    small = {piece: gemma[piece][2]["peak memory footprint"] for piece in (SMALL_PIECE, FULL_PIECE)}
    m_tree_measured = small[FULL_PIECE] - small[SMALL_PIECE] + tree(SMALL_PIECE)
    m_rest = g_rest * grow
    footprint = m_r + max(m_tree, m_tree_measured) + m_rest
    resident = footprint + g_mapped * grow
    free = gemma.get("free_start")
    return {"gpt2": g, "cells": cells, "grow": grow, "g_r": g_r, "g_tree": g_tree, "g_rest": g_rest,
            "g_mapped": g_mapped, "m_r": m_r, "m_tree": m_tree, "m_tree_measured": m_tree_measured, "m_rest": m_rest,
            "footprint": footprint, "resident": resident, "small": small,
            "free": free, "page": page}


def free_bytes(f_, page):
    return (int(f_["pages_free"]) + int(f_["pages_inactive"]) + int(f_["pages_speculative"])) * page


def report(rec, progs, g, gm, paths, page):
    print("M29: Gemma 3 270M through build B's general prover, and GPT-2 124M against the build before ("
          + ", ".join(os.path.relpath(p, ROOT) for p in paths) + ")")
    bp, ap, sl, bl = progs["programs"]
    print("== 1. the guest programs (measured)")
    print(f"   whole request, before (M28's): {int(bp['bytes']):,d} bytes, SHA-256 {bp['sha256'][:8]}…, key "
          f"{bp['vkey'][:10]}…; SP1's set-up {float(bp['setup_s']):.3f} s")
    print(f"   whole request, after (M29's exit test's): {int(ap['bytes']):,d} bytes, SHA-256 {ap['sha256']}, key "
          f"{ap['vkey']}; SP1's set-up {float(ap['setup_s']):.3f} s on the laptop")
    print(f"   the slice's {sl['sha256'][:8]}… and the block's {bl['sha256'][:8]}…: as M15's and M17's records have them")

    print("== 2. GPT-2 124M against the build before (measured; the ratios derived)")
    root, ru = g["gpt2_root"]
    print(f"   R by streaming: {root['R'][:8]}…, M19's; {float(root['commit_s']):.2f} s, peak "
          f"{ru.get('maximum resident set size', 0) / GIB:.2f} GiB resident, {ru.get('peak memory footprint', 0) / GIB:.2f}"
          f" GiB footprint")
    for b in BUILDS:
        runs = ", ".join(f"{float(p['request_s']):.3f}" for p, _, _ in g["small"][b])
        peak = max(u.get("peak memory footprint", 0) for _, _, u in g["small"][b]) / GIB
        print(f"   {b:6s}: 16 + 16 tokens at 2^{SMALL_PIECE}, request_s {runs} s; peak footprint {peak:.2f} GiB")
    p0, c0, _ = g["small"]["after"][0]
    print(f"   the six proofs: one file, SHA-256 {g['proof_sha'][:16]}…, {int(p0['proof_bytes']):,d} bytes; C "
          f"{c0['C'][:8]}…; no swap-out during a request")
    print("   the guest's prover gas on each build's first proof, PGU, stage by stage (measured; with the input rows, "
          "derived):")
    print(f"     {'':24s} {'before':>13s} {'after':>13s} {'after - before':>15s}")
    for (name, b, _), (_, a, _) in zip(g["gas"]["before"]["stages"], g["gas"]["after"]["stages"]):
        print(f"     {name:24s} {b:>13,d} {a:>13,d} {a - b:>+15,d}")
    print(f"     {'every stage, reported':24s} {g['gas']['before']['reported']:>13,d} {g['gas']['after']['reported']:>13,d}")
    print(f"     {'with the input rows':24s} {g['gas']['before']['with_inputs']:>13,.0f} "
          f"{g['gas']['after']['with_inputs']:>13,.0f}")
    met = True
    for name, (b, a, r) in derive_compare(g).items():
        ok = r <= LIMIT
        met &= ok
        fmt = (lambda x: f"{x:,.3f} s") if name.startswith("time") else (lambda x: f"{x:,.0f} PGU")
        print(f"   {name}: {fmt(b)} before, {fmt(a)} after: {r:.4f}{'' if ok else '  OVER THE LINE'}")
    m28_med, m28_gas = m28_figures()
    med_after = statistics.median(float(p["request_s"]) for p, _, _ in g["small"]["after"])
    print(f"   beside M28's record of its build after (another run, the same machine): {m28_med:.3f} s and "
          f"{m28_gas:,d} PGU; this run's after over it {med_after / m28_med:.4f} and "
          f"{g['gas']['after']['reported'] / m28_gas:.4f}")
    print(f"   the stop rule is {'met: GPT-2 124M stays within 5 % of the build before' if met else 'NOT met'}")

    print("== 3. Gemma 3 270M (measured; the gas with the input rows derived)")
    for t in (32, 1024):
        lay = gm["layout"][t]
        print(f"   laid out at {t:,d} positions: {int(lay['domains'])} domains, {int(lay['products'])} products, "
              f"the request's cells {int(lay['request_used']):,d} (2^{lay['request_log_n']}, {lay['request_columns']} "
              f"columns), R {int(lay['r_used']):,d} (2^{lay['r_log_n']}, {lay['r_columns']} columns); lookup arguments "
              f"at 2^24, 2^26, 2^28: {lay['arguments_24']}, {lay['arguments_26']}, {lay['arguments_28']}")
    root, ru = gm["root"]
    print(f"   R by streaming: {root['R']}: {int(root['file_bytes']):,d} bytes of weights, 2^{root['log_n']} in "
          f"{root['columns']} columns, committed in {float(root['commit_s']):.2f} s ({ru.get('real', 0):.2f} s the "
          f"command); peak {ru.get('maximum resident set size', 0) / GIB:.2f} GiB resident, "
          f"{ru.get('peak memory footprint', 0) / GIB:.2f} GiB footprint; saved, {int(root['saved_bytes']):,d} bytes")
    for piece in (SMALL_PIECE, FULL_PIECE):
        p, c, u = gm[piece]
        swapped = gm["swapped_27"] if piece == FULL_PIECE else 0
        when = (f"; the machine swapped during it, {swapped:,d} pages ({swapped * page / GIB:.2f} GiB): its time is "
                f"not a figure to compare, its footprint counts the pages swapped out") if swapped else ""
        print(f"   16 + 16 tokens at 2^{piece}: request_s {float(p['request_s']):.3f} s (the witness "
              f"{float(p['witness_s']):.3f} s, the proof {float(p['proof_s']):.3f} s; R read back in "
              f"{float(p['commit_R_s']):.2f} s), verified natively in {float(p['verify_native_s']):.3f} s; the proof "
              f"{int(p['proof_bytes']):,d} bytes; peak {u.get('peak memory footprint', 0) / GIB:.2f} GiB footprint, "
              f"{u.get('maximum resident set size', 0) / GIB:.2f} GiB resident; C {c['C'][:8]}…{when}")
    gas = gm["gas"]
    print(f"   the guest on the proof at 2^{SMALL_PIECE} (lookup arguments in the form of one tree an argument, a piece "
          f"of 2^{SMALL_PIECE}), stage by stage, exit code 0, public values the claim, C and the description's "
          f"SHA-256:")
    for name, gas_, cycles in gas["stages"]:
        print(f"     {name:24s} {gas_:>13,d} PGU {cycles:>14,d} cycles")
    print(f"     every stage, reported {gas['reported']:,d} PGU; with the input rows {gas['with_inputs']:,.0f} PGU "
          f"(derived)")
    print(f"   the tamper cases at 2^{SMALL_PIECE}: {len(gm['tamper'])} made, {len(gm['tamper'])} refused, natively and in "
          f"the guest, each with exit code 1; the window's case, the {GEMMA_CASES}th, is made only on a request "
          f"longer than the window of 512 positions (a refused case shows that this change was refused, and nothing "
          f"about changes that were not tried)")
    if "full" in gm:
        p, c, u = gm["full"]
        print(f"   512 + 512 tokens at 2^{FULL_PIECE}, mapped: request_s {float(p['request_s']):.3f} s (the witness "
              f"{float(p['witness_s']):.3f} s, the proof {float(p['proof_s']):.3f} s), verified natively; the proof "
              f"{int(p['proof_bytes']):,d} bytes; peak {u.get('peak memory footprint', 0) / GIB:.2f} GiB footprint, "
              f"{u.get('maximum resident set size', 0) / GIB:.2f} GiB resident; swap-outs during it "
              f"{gm['full_swapped']:,d} pages")
        fg = gm["full_gas"]
        print(f"   its guest: {fg['reported']:,d} PGU reported, {fg['with_inputs']:,.0f} with the input rows (one tree a "
              f"lookup argument, a piece of 2^{FULL_PIECE})")
    return met


def report_derive(d):
    g = d["gpt2"]
    print(f"Gemma 3 270M's full request, 512 + 512 tokens at a piece of 2^{FULL_PIECE}, its cells in mapped files: its peak "
          f"memory, derived before it is run")
    print(f"   from GPT-2 124M's full request at 2^{g['piece']} (M28's exit test, measured): {g['footprint'] / GIB:.2f} GiB "
          f"footprint, {g['resident'] / GIB:.2f} GiB resident; its cells {g['cells']:,d}")
    print(f"     R's values {d['g_r'] / GIB:.2f} GiB, one argument's tree {d['g_tree'] / GIB:.2f} GiB (counted), the rest "
          f"{d['g_rest'] / GIB:.2f} GiB; the mapped files' pages in use {d['g_mapped'] / GIB:.2f} GiB")
    print(f"   Gemma 3 270M's cells {d['cells']:,d} (`tensor model-sizes`, measured): {d['grow']:.3f} times GPT-2's")
    print(f"     R's values {d['m_r'] / GIB:.2f} GiB; one argument's tree at 2^{FULL_PIECE} {d['m_tree'] / GIB:.2f} GiB "
          f"counted, {d['m_tree_measured'] / GIB:.2f} GiB from the short request at 2^{FULL_PIECE} and 2^{SMALL_PIECE} "
          f"(their footprints {d['small'][FULL_PIECE] / GIB:.2f} and {d['small'][SMALL_PIECE] / GIB:.2f} GiB); the rest "
          f"{d['m_rest'] / GIB:.2f} GiB")
    print(f"   derived peak: {d['footprint'] / GIB:.1f} GiB footprint, {d['resident'] / GIB:.1f} GiB resident with the "
          f"mapped files' pages")
    if d["free"] is not None:
        print(f"   the machine left {free_bytes(d['free'], d['page']) / GIB:.1f} GiB free, inactive or speculative at the "
              f"start of the run (measured)")


def main(argv):
    args = argv[1:]
    derive_only = bool(args) and args[0] == "--derive"
    if derive_only:
        args = args[1:]
    paths = args or [DEFAULT_RECORD]
    rec = parse(paths)
    page = int(rec["machine"].get("sysctl -n vm.pagesize", "16384"))
    gm = check_gemma(rec)
    gm["free_start"] = rec["free"].get("start")
    if derive_only:
        report_derive(derive_full(gm, page))
        return
    progs = check_programs(rec)
    g = check_gpt2(rec)
    met = report(rec, progs, g, gm, paths, page)
    report_derive(derive_full(gm, page))
    if not met:
        sys.exit(1)


if __name__ == "__main__":
    main(sys.argv)
