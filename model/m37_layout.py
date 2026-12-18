#!/usr/bin/env python3
"""Milestone M37's figures (docs/07-stage4-build-b.md, section 18): build B's request laid out block by block, with
RMSNorm's quotient held by form, on the laptop's CPU, from the RESULT lines of scripts/m37-layout.sh.

    python3 -I model/m37_layout.py          # the record, research/runs/M37-layout.md
    python3 -I model/m37_layout.py LOG      # a log of scripts/m37-layout.sh (out/m37/layout.log)

What it checks, and exits naming what does not hold:
- the guest programs: BEFORE's, M33's (the line of its exit test, research/runs/M33-general.md); AFTER's, the one
  crates/tensor-model-verifier/program.txt records; G1's a third; the slice's and the block's, those of M15's record
  after Q35 and of M17's record, which M37 leaves as they were;
- the layouts of the four descriptions at 2 to 1,024 positions: BEFORE's and AFTER's the same in all but the
  request's columns and n (the domains, the products, the leaves, the arguments and the cut domains' sumchecks at each
  piece, the request's elements, R's elements, n and columns); AFTER's columns at least BEFORE's, its height
  min(2^24, the request's cells), its n the height's and the columns' (n = h + ceil(log2 of the columns)), its parts
  one a block and three more, its lines of the description read; the three models' lines at 512 + 512 tokens at
  each number of exceptions a proof may name, 2^0 to 2^20: n and the height those of the soundness note's census
  at the same number (research/soundness-terms-build-b.md, section 10), the only figures of the request's layout
  its terms read, and n, the height and the columns those of its census at M37's code (section 12);
- GPT-2 124M's request of 16 + 16 tokens at 2^22, three times with each build: each accepted on M19's R with its reply
  and crates/model's outputs, R read from its saved file, no swap-out during it; the three proofs of a build one file;
  BEFORE's the file of M33's run (research/runs/M33-fix.md, its build after), G1's the same file and the same C (G1
  leaves GPT-2's statement as it was), AFTER's another file with another C, the root of the request laid out
  otherwise; each build's guest accepted stage after stage, its public values the claim, C and the description's
  SHA-256;
- Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens at 2^22, once with each build: accepted on the R of
  their records (M29's and M30's), R read from its saved file, the guest accepted stage after stage; a swap-out during
  one is reported, not refused, and its time is then no figure to compare;
- AFTER's tamper cases on those two requests: every case made refused, natively and in the guest, with exit code 1,
  no public values and its message word for word; the case of a column of the wrong part among them, refused by the
  request's batching in crates/tensor/model/src/verify.rs.

What it derives: each model's request columns and n at 16 + 16 and 512 + 512 tokens, before and after, and each
part's columns at 512 + 512; for each model at 16 + 16 the guest's gas of each build (SP1's report, and with the input
rows, model/m14_verifier.py), G1's change (G1 less BEFORE) and the layout's (AFTER less G1), in all and stage by
stage; beside the layout's, its projection: the guest's gas a column of the request's opening, from M33's exit test
(research/runs/M33-general.md: GPT-2 124M's stage "opening of the request" at 16 + 16 and at 512 + 512 tokens, 4 and
211 columns, one program), times the columns the layout adds; the same projection at 512 + 512 tokens for each model,
and, where this milestone's exit test is recorded (research/runs/M37-general.md), GPT-2 124M's change measured there
against M33's; GPT-2 124M's medians of the prover's time and of its phases, and the proofs' sizes.

No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were not
tried. The gas is SP1's executor's estimate, no proving time. The CPU prover's times predict no GPU, and nothing here
compares the speed of two systems: the three builds are this repository's, on one machine, in one run.

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); whoever runs
scripts/m10-setup.sh is bound by them. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2
and Llama 3.1 Community License Agreements; scripts/m30-setup.sh downloads them from Meta's repositories, and whoever
runs that script is bound by them. Llama 3.1 8B's description alone is read here, not its weights.
"""
import hashlib
import importlib.util
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M37-layout.md")
M33_EXIT = os.path.join(ROOT, "research", "runs", "M33-general.md")
M37_EXIT = os.path.join(ROOT, "research", "runs", "M37-general.md")
PROGRAM_TXT = os.path.join(ROOT, "crates", "tensor-model-verifier", "program.txt")
TERMS_NOTE = os.path.join(ROOT, "research", "soundness-terms-build-b.md")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M33 = load("m33_fix")
M30, M29 = M33.M30, M33.M29
M19, M18, M15, M17, V = M29.M19, M29.M18, M29.M15, M29.M17, M29.V
S = load("soundness_b")

BUILDS = ("before", "g1", "after")
# The models a description names: the step's word, the name, the description's file.
MODELS = (("gpt2", "GPT-2 124M", "gpt2-124m.txt"), ("gemma", "Gemma 3 270M", "gemma-3-270m.txt"),
          ("llama", "Llama 3.2 1B", "llama-3.2-1b.txt"), ("llama8", "Llama 3.1 8B", "llama-3.1-8b.txt"))
CENSUS = (("gpt2", "gpt2-124m"), ("gemma", "gemma-3-270m"), ("llama", "llama-3.2-1b"))  # the soundness note's models
SMALL_RUNS = 3                    # runs of GPT-2's request of 16 + 16 tokens, each build (scripts/m37-layout.sh)
SMALL_PIECE = M29.SMALL_PIECE     # 2^22: the requests of 16 + 16 tokens and the tamper cases
SMALL_T, FULL_T = 32, 1024        # positions of a request of 16 + 16 and of 512 + 512 tokens
FULL_PIECE = M19.FULL_PIECE       # 2^25: GPT-2 124M's full request in the exit test
HEIGHT_LOG = 24                   # the request's columns hold 2^24 cells (tensor_verify::layout::HEIGHT_LOG)
MAX_LOG_E = S.MAX_LOG_E           # the most exceptions a proof may name, 2^20 (crates/tensor/model/src/verify.rs)
GEMMA_CASES = M33.GEMMA_CASES + 2   # M37's two: RMSNorm's second quotient (G1) and a column of the wrong part
LLAMA_CASES = M33.LLAMA_CASES + 2
WRONG_PART = "wrong part"
BATCH_MESSAGE = "batching of the request: the claims do not match the committed value"
OPENING = "opening of the request"
PHASES = ("commitment of the request", "batching", "opening of the request")   # the prover's phases the layout moves
# What the layout leaves as it was, at every number of positions (`tensor model-sizes`).
SAME = ("domains", "products", "leaves", "largest_domain_leaves", "arguments_24", "arguments_26", "arguments_28",
        "cut_sumchecks_24", "cut_sumchecks_26", "cut_sumchecks_28", "request_used", "r_used", "r_log_n", "r_columns")
RE_STEP = re.compile(r"^RESULT m37_step build=(before|g1|after) step=(\S+)$")


def fail(msg):
    sys.exit(f"m37_layout: {msg}")


def ceil_log2(x):
    return (x - 1).bit_length() if x > 1 else 0


def parse(paths):
    """model/m29_gemma3.py's parser over this script's steps (`RESULT m37_step`)."""
    saved = M29.RE_STEP
    M29.RE_STEP = RE_STEP
    try:
        return M29.parse(paths)
    finally:
        M29.RE_STEP = saved


def description(fname):
    """(SHA-256, layers) of a description of descriptions/."""
    with open(os.path.join(ROOT, "descriptions", fname), "rb") as f:
        data = f.read()
    m = re.search(rb"^layers (\d+)$", data, re.M)
    if not m:
        fail(f"descriptions/{fname} names no layers")
    return hashlib.sha256(data).hexdigest(), int(m.group(1))


def recorded_program():
    """(bytes, SHA-256, key) of crates/tensor-model-verifier/program.txt."""
    kv = {}
    with open(PROGRAM_TXT, encoding="utf-8") as f:
        for line in f:
            if line.strip() and not line.startswith("#"):
                k, v = line.split(" ", 1)
                kv[k] = v.strip()
    return int(kv["elf_bytes"]), kv["elf_sha256"], kv["vkey_bytes32"]


def check_programs(rec):
    progs = {b: M29.one(rec, (b, "program"), "model_program") for b in BUILDS}
    key = {b: (int(p["bytes"]), p["sha256"], p["vkey"]) for b, p in progs.items()}
    if key["before"] != M19.parse(M33_EXIT)["model_program"][-1]:
        fail("the guest before is not M33's program (research/runs/M33-general.md)")
    if key["after"] != recorded_program():
        fail("the guest after is not the program crates/tensor-model-verifier/program.txt records")
    if len(set(key.values())) != 3:
        fail("two of the three builds have one guest program")
    q35 = M15.parse(M15.Q35_RECORD)["program"][-1]
    m17 = M17.parse(M17.DEFAULT_RECORD)["block_program"][-1]
    sl, bl = M29.one(rec, ("after", "programs"), "program"), M29.one(rec, ("after", "programs"), "block_program")
    if (int(sl["bytes"]), sl["sha256"], sl["vkey"]) != q35:
        fail("the slice's guest program is not the one of M15's record after Q35")
    if (int(bl["bytes"]), bl["sha256"], bl["vkey"]) != m17:
        fail("the block's guest program is not the one of M17's record")
    return progs, sl, bl


def check_layouts(rec):
    """{model: {"before": {T: line}, "after": {T: line}}}, BEFORE's and AFTER's alike but in the request's columns."""
    out = {}
    for key, name, fname in MODELS:
        sha, layers = description(fname)
        lines = {b: rec["runs"].get((b, f"sizes-{key}"), {}).get("model_layout", []) for b in ("before", "after")}
        by_t = {b: {int(x["T"]): x for x in ls} for b, ls in lines.items()}
        if not lines["before"] or sorted(by_t["before"]) != sorted(by_t["after"]) \
                or any(len(by_t[b]) != len(lines[b]) for b in by_t) or FULL_T not in by_t["after"] \
                or SMALL_T not in by_t["after"]:
            fail(f"{name}: the layouts before and after are not at the same positions, once each")
        for t, a in by_t["after"].items():
            bf = by_t["before"][t]
            for k in SAME:
                if a[k] != bf[k]:
                    fail(f"{name} at {t} positions: {k} is {a[k]} after the layout and {bf[k]} before")
            if a.get("description_sha256") != sha:
                fail(f"{name} at {t} positions: the layout is not of descriptions/{fname}")
            cols, h, n = int(a["request_columns"]), int(a["request_h"]), int(a["request_log_n"])
            if int(a["request_parts"]) != layers + 3 or int(a["log_e"]) != 0:
                fail(f"{name} at {t} positions: not one part a block and three more, at one row of exceptions")
            if h != min(HEIGHT_LOG, ceil_log2(int(a["request_used"]))) or n != h + ceil_log2(cols):
                fail(f"{name} at {t} positions: the height or n is not the rule's")
            if cols < int(bf["request_columns"]) or n < int(bf["request_log_n"]):
                fail(f"{name} at {t} positions: fewer columns or a smaller n than before")
        out[key] = by_t
    return out


def check_census(rec):
    """AFTER's layout at 512 + 512 tokens at each number of exceptions, 2^0 to 2^20, against the soundness note's
    census: n and the height section 10's, which the terms were computed from first; n, the height and the columns
    section 12's, the census at M37's code: {model: {log_e: line}}."""
    note = S.census_lines(TERMS_NOTE)
    again = S.census_lines(TERMS_NOTE, S.AGAIN)
    out = {}
    for key, note_key in CENSUS:
        fname = next(f for k, _, f in MODELS if k == key)
        sha, _ = description(fname)
        lines = rec["runs"].get(("after", f"census-{key}"), {}).get("model_layout", [])
        by_e = {int(x["log_e"]): x for x in lines}
        if sorted(by_e) != list(range(MAX_LOG_E + 1)) or len(lines) != MAX_LOG_E + 1:
            fail(f"{key}: the layout is not at each number of exceptions, 2^0 to 2^{MAX_LOG_E}, once")
        for e, x in by_e.items():
            if int(x["T"]) != FULL_T or x.get("description_sha256") != sha:
                fail(f"{key} at 2^{e} exceptions: not 512 + 512 tokens of descriptions/{fname}")
            c = note[note_key][e]
            if (int(x["request_log_n"]), int(x["request_h"])) != (c["request_log_n"], c["request_h"]):
                fail(f"{key} at 2^{e} exceptions: n or the height is not the census's; the soundness terms read them")
            if int(x["request_columns"]) < c["request_columns"]:
                fail(f"{key} at 2^{e} exceptions: fewer columns than the census's")
            a = again[note_key][e]
            if (int(x["request_log_n"]), int(x["request_h"]), int(x["request_columns"])) \
                    != (a["request_log_n"], a["request_h"], a["request_columns"]):
                fail(f"{key} at 2^{e} exceptions: n, the height or the columns are not those of the census at M37's "
                     "code (the soundness note's section 12)")
        out[key] = by_e
    return out


def phase_medians(rec, steps):
    """The median seconds of each of PHASES over the runs `steps` (measured)."""
    out = {}
    for ph in PHASES:
        vals = []
        for st in steps:
            xs = [float(p["seconds"]) for p in rec["runs"][st].get("model_phase", []) if p["phase"] == ph]
            if len(xs) != 1:
                fail(f"{st}: {len(xs)} lines of the phase {ph!r}")
            vals.append(xs[0])
        out[ph] = statistics.median(vals)
    return out


def check_gpt2(rec):
    r_hex = M19.parse(M19.DEFAULT_RECORD)["root"][-1]["R"]
    q = M29.request_file(M19.SMALL_REQUEST)
    small, gas, sha, phases = {}, {}, {}, {}
    for b in BUILDS:
        small[b] = []
        for k in range(1, SMALL_RUNS + 1):
            step = (b, f"small{k}")
            small[b].append(M29.accepted(rec, step, SMALL_T, SMALL_PIECE, 16, r_hex, "crates_model"))
            M29.no_swap(rec, f"{b}-small{k}")
            if small[b][-1][0].get("R_from") != "saved":
                fail(f"{b}: R was not read from its saved file")
        proofs = {p: s for p, s in rec["shas"].items() if re.search(rf"/{b}-32-\d\.proof$", p)}
        if len(proofs) != SMALL_RUNS or len(set(proofs.values())) != 1:
            fail(f"the three proofs of {b} are not one and the same file")
        sha[b] = next(iter(proofs.values()))
        if len({(c["C"], int(p["proof_bytes"])) for p, c, _ in small[b]}) != 1:
            fail(f"the three requests of {b} differ in C or in the proof's size")
        gas[b] = M29.guest(rec, (b, "guest32"), SMALL_T, q, r_hex, M18.SEMANTICS, M19.DESCRIPTION, *small[b][0][:2])
        phases[b] = phase_medians(rec, [(b, f"small{k}") for k in range(1, SMALL_RUNS + 1)])
    m33 = {s for p, s in M33.parse([M33.DEFAULT_RECORD])["shas"].items() if re.search(r"/after-32-\d\.proof$", p)}
    if m33 != {sha["before"]}:
        fail("BEFORE's proof is not the file of M33's run for this request (research/runs/M33-fix.md)")
    c = {b: small[b][0][1]["C"] for b in BUILDS}
    if sha["g1"] != sha["before"] or c["g1"] != c["before"]:
        fail("G1's proof of GPT-2 124M's request is not BEFORE's file: G1 leaves GPT-2's statement as it was")
    if sha["after"] == sha["before"] or c["after"] == c["before"]:
        fail("AFTER's proof or its C is BEFORE's: the request is laid out otherwise")
    return {"r_hex": r_hex, "small": small, "gas": gas, "sha": sha, "C": c, "phases": phases}


def check_model(rec, m, request, semantics, desc, r_hex, outputs):
    """Gemma 3 270M's or Llama 3.2 1B's request of 16 + 16 tokens, once with each build."""
    q = M29.request_file(request)
    run = f"{m}-32-{SMALL_PIECE}"
    out = {}
    for b in BUILDS:
        p, c, u = M29.accepted(rec, (b, run), SMALL_T, SMALL_PIECE, 16, r_hex, outputs)
        if p.get("R_from") != "saved":
            fail(f"{m}, {b}: R was not read from its saved file")
        files = [s for f, s in rec["shas"].items() if f.endswith(f"/{b}-{run}.proof")]
        if len(files) != 1:
            fail(f"{m}, {b}: no SHA-256 of the proof")
        out[b] = {"prove": p, "claim": c, "swapped": M33.swap_pages(rec, f"{b}-{run}"), "sha": files[0],
                  "gas": M29.guest(rec, (b, f"guest-{run}"), SMALL_T, q, r_hex, semantics, desc, p, c)}
    if out["after"]["sha"] in (out["before"]["sha"], out["g1"]["sha"]) or out["after"]["claim"]["C"] == out["g1"]["claim"]["C"]:
        fail(f"{m}: AFTER's proof or its C is another build's: the request is laid out otherwise")
    return out


def check_tamper(rec, m, cases):
    """AFTER's tamper cases of a model: (each case's line, the seconds they took)."""
    lines = rec["runs"].get(("after", f"{m}-tamper"), {}).get("model_tamper", [])
    each = [t for t in lines if "case" in t]
    totals = [t for t in lines if "refused" in t and "case" not in t]
    made = [t for t in lines if "cases_s" in t]
    if len(each) != cases or any(t["refused"] != "yes" or t["exit"] != "1" or t["public_values_bytes"] != "0"
                                 or t["message"] != t["expected"] or t["native"] != t["expected"] for t in each):
        fail(f"{m}: {len(each)} tamper cases, not every one refused for its reason ({cases} expected)")
    if not totals or totals[-1]["refused"] != str(cases) or totals[-1]["made"] != str(cases) or len(made) != 1:
        fail(f"{m}: the tamper cases' total is not every case made and refused")
    wrong = [t for t in each if t["name"] == WRONG_PART]
    if len(wrong) != 1 or not wrong[0]["location"].startswith("model/src/verify.rs") \
            or wrong[0]["message"] != BATCH_MESSAGE:
        fail(f"{m}: the case of a column of the wrong part is not refused by the request's batching")
    return each, float(made[0]["cases_s"])


def per_column():
    """The guest's gas a column of the request's opening (derived): GPT-2 124M's stage "opening of the request" in
    M33's exit test, at 16 + 16 tokens (2^22) and at 512 + 512 (2^25), over their columns; one program, one model."""
    r = M19.parse(M33_EXIT)
    pts = []
    for key in ((SMALL_T, SMALL_PIECE), (FULL_T, FULL_PIECE)):
        stage = [g for g in r["guest"][key] if g["stage"] == OPENING]
        if len(stage) != 1:
            fail(f"M33's exit test: no stage {OPENING!r} at {key}")
        pts.append((int(r["sizes"][key]["request_columns"]), int(stage[0]["gas_of_stage"])))
    (c0, g0), (c1, g1) = pts
    return (g1 - g0) / (c1 - c0), pts


def stage_change(a, b):
    """Stage by stage, b's gas less a's: {stage: PGU}."""
    return {name: gb - ga for (name, ga, _), (_, gb, _) in zip(a["stages"], b["stages"])}


def exit_change():
    """GPT-2 124M in this milestone's exit test against M33's, where it is recorded: at 512 + 512 tokens (2^25) and
    at 16 + 16 (2^22), each run's guest gas reported in all, its gas stage by stage, the request's columns, and the
    request's time: {key: ((total, {stage: gas}, columns, request_s), the same of M37)}."""
    if not os.path.exists(M37_EXIT):
        return None
    new, old = M19.parse(M37_EXIT), M19.parse(M33_EXIT)
    out = {}
    for key in ((FULL_T, FULL_PIECE), (SMALL_T, SMALL_PIECE)):
        pair = []
        for r in (old, new):
            g = r["guest"][key]
            if [x["stage"] for x in g] != list(M18.STAGES) or key not in r["mprove"]:
                fail(f"an exit test without the guest's stages or the proof at {key}")
            pair.append((int(g[-1]["gas"]), {x["stage"]: int(x["gas_of_stage"]) for x in g},
                         int(r["sizes"][key]["request_columns"]), float(r["mprove"][key]["request_s"])))
        out[key] = pair
    return out


def report(rec, progs, lay, cen, g, models, tamper, paths):
    print("M37: the request laid out block by block, with RMSNorm's quotient held by form ("
          + ", ".join(os.path.relpath(p, ROOT) for p in paths) + ")")
    pr, sl, bl = progs
    print("== 1. the guest programs (measured)")
    for b, what in (("before", "M33's"), ("g1", "RMSNorm's quotient held by form alone, never recorded"),
                    ("after", "M37's, program.txt's")):
        p = pr[b]
        print(f"   {b:6s} ({what}): {int(p['bytes']):,d} bytes, SHA-256 {p['sha256'][:8]}…{p['sha256'][-4:]}, key "
              f"{p['vkey'][:10]}…{p['vkey'][-4:]}; SP1's set-up {float(p['setup_s']):.3f} s")
    print(f"   the slice's {sl['sha256'][:8]}… and the block's {bl['sha256'][:8]}…: as M15's and M17's records have them")

    print("== 2. the request's layout (`tensor model-sizes`, derived from each description; one row of exceptions); "
          "every other count of the statement the same before and after, at 2 to 1,024 positions")
    for key, name, _ in MODELS:
        x = lay[key]
        cells = {t: f"{int(x['before'][t]['request_columns']):,d} columns, n = {x['before'][t]['request_log_n']} -> "
                    f"{int(x['after'][t]['request_columns']):,d}, n = {x['after'][t]['request_log_n']}"
                 for t in (SMALL_T, FULL_T)}
        print(f"   {name}: 16 + 16 tokens {cells[SMALL_T]}; 512 + 512 tokens {cells[FULL_T]}; "
              f"{int(x['after'][FULL_T]['request_parts']) - 3} blocks")
    print(f"   at 512 + 512 tokens and 2^0 to 2^{MAX_LOG_E} exceptions (after): "
          + "; ".join(f"{k} n = {sorted({x['request_log_n'] for x in v.values()})[0]}, height 2^"
                      f"{sorted({x['request_h'] for x in v.values()})[0]}, "
                      f"{min(int(x['request_columns']) for x in v.values()):,d} to "
                      f"{max(int(x['request_columns']) for x in v.values()):,d} columns"
                      for k, v in cen.items())
          + "; n and the height those of the soundness note's census at each number, and the columns too those of its "
            "census at M37's code")

    rate, pts = per_column()
    print(f"== 3. the guest's gas a column of the request's opening (derived): M33's exit test, GPT-2 124M's stage "
          f"{OPENING!r}, {pts[0][1]:,d} PGU at {pts[0][0]} columns (16 + 16 tokens) and {pts[1][1]:,d} at {pts[1][0]} "
          f"(512 + 512): {rate:,.0f} PGU a column")
    print("   the layout's projected change at 512 + 512 tokens, that rate times the columns it adds (projected): "
          + "; ".join(f"{name} +{int(lay[k]['after'][FULL_T]['request_columns']) - int(lay[k]['before'][FULL_T]['request_columns'])}"
                      f" columns, {rate * (int(lay[k]['after'][FULL_T]['request_columns']) - int(lay[k]['before'][FULL_T]['request_columns'])) / 1e6:+.2f} M PGU"
                      for k, name, _ in MODELS))

    print(f"== 4. 16 + 16 tokens at 2^{SMALL_PIECE}: the guest's gas of each build (measured; the changes derived; the "
          "projection projected)")
    rows = [("gpt2", "GPT-2 124M", g["gas"])] + [(m, n, {b: models[m][b]["gas"] for b in BUILDS})
                                                 for m, n in (("gemma", "Gemma 3 270M"), ("llama", "Llama 3.2 1B"))]
    for key, name, gas in rows:
        added = int(lay[key]["after"][SMALL_T]["request_columns"]) - int(lay[key]["before"][SMALL_T]["request_columns"])
        g1c, g2c = gas["g1"]["reported"] - gas["before"]["reported"], gas["after"]["reported"] - gas["g1"]["reported"]
        st = stage_change(gas["g1"], gas["after"])
        print(f"   {name}: before {gas['before']['reported']:,d}, G1 {gas['g1']['reported']:,d}, after "
              f"{gas['after']['reported']:,d} PGU reported; with the input rows "
              + ", ".join(f"{gas[b]['with_inputs']:,.0f}" for b in BUILDS))
        print(f"      G1 less before {g1c:+,d}; after less G1 {g2c:+,d} PGU ({g2c / gas['g1']['reported']:+.2%}), of it "
              f"the opening of the request {st[OPENING]:+,d} and the batching {st['batching']:+,d}; projected for "
              f"+{added} columns {rate * added:+,.0f}")

    print(f"== 5. GPT-2 124M's request of 16 + 16 tokens at 2^{SMALL_PIECE}, three times each build (measured; the "
          "medians derived)")
    for b in BUILDS:
        runs = ", ".join(f"{float(p['request_s']):.3f}" for p, _, _ in g["small"][b])
        med = statistics.median(float(p["request_s"]) for p, _, _ in g["small"][b])
        ph = g["phases"][b]
        print(f"   {b:6s}: request_s {runs} s, median {med:.3f} s; of the phases, the medians "
              + ", ".join(f"{k} {v:.3f} s" for k, v in ph.items())
              + f"; the proof {int(g['small'][b][0][0]['proof_bytes']):,d} bytes, SHA-256 {g['sha'][b][:16]}…")
    print("   no swap-out during a request; the three proofs of a build one file; BEFORE's the file of M33's run; G1's "
          "the same file and C; AFTER's another file, and another C: the request's root, its vector laid out otherwise")
    for m, name in (("gemma", "Gemma 3 270M"), ("llama", "Llama 3.2 1B")):
        x = models[m]
        print(f"   {name}: " + "; ".join(
            f"{b} request_s {float(x[b]['prove']['request_s']):.3f} s, the proof {int(x[b]['prove']['proof_bytes']):,d} "
            f"bytes" + (f", {x[b]['swapped']:,d} pages swapped out during it: its time no figure to compare"
                        if x[b]["swapped"] else "") for b in BUILDS)
              + f"; G1's proof {'the same file as' if x['g1']['sha'] == x['before']['sha'] else 'another file than'} "
              f"before's")

    ex = exit_change()
    if ex:
        print("== 6. GPT-2 124M in this milestone's exit test against M33's (research/runs/M37-general.md and "
              "M33-general.md; measured, the changes derived, the projection projected); one run each, on the laptop")
        for key, what in (((FULL_T, FULL_PIECE), "512 + 512 tokens"), ((SMALL_T, SMALL_PIECE), "16 + 16 tokens")):
            (o_tot, o_st, o_cols, o_s), (n_tot, n_st, n_cols, n_s) = ex[key]
            moved = ", ".join(f"{k} {n_st[k] - o_st[k]:+,d}" for k in M18.STAGES if n_st[k] != o_st[k])
            print(f"   {what} at 2^{key[1]}: {o_cols} -> {n_cols} columns; the guest {o_tot:,d} -> {n_tot:,d} PGU "
                  f"reported, {n_tot - o_tot:+,d} ({(n_tot - o_tot) / o_tot:+.2%}; projected {rate * (n_cols - o_cols):+,.0f}"
                  f" for the columns); by stage: {moved}; request_s {o_s:.3f} -> {n_s:.3f} s")

    print(f"== 7. AFTER's tamper cases at 2^{SMALL_PIECE}, natively and in the guest (measured)")
    for m, name in (("gemma", "Gemma 3 270M"), ("llama", "Llama 3.2 1B")):
        each, secs = tamper[m]
        w = next(t for t in each if t["name"] == WRONG_PART)
        print(f"   {name}: {len(each)} made in {secs:.1f} s and refused, each with exit code 1, no public values and its "
              f"message word for word; {WRONG_PART!r} in {w['location']}: {w['message']!r}")
    print("   a refused case shows that this change was refused, and nothing about changes that were not tried")


def main(argv):
    paths = argv[1:] or [DEFAULT_RECORD]
    rec = parse(paths)
    progs = check_programs(rec)
    lay = check_layouts(rec)
    cen = check_census(rec)
    g = check_gpt2(rec)
    gemma_r = M29.one(M29.parse([M29.DEFAULT_RECORD]), ("after", "gemma-root"), "model_root")["R"]
    llama_r = M29.one(M30.parse([M30.DEFAULT_RECORD]), ("after", "llama-root"), "model_root")["R"]
    models = {"gemma": check_model(rec, "gemma", M29.GEMMA_SMALL_REQUEST, M29.SEMANTICS, M29.GEMMA_DESC, gemma_r,
                                   "crates_gemma3"),
              "llama": check_model(rec, "llama", M30.LLAMA_SMALL_REQUEST, M30.SEMANTICS, M30.LLAMA_DESC, llama_r,
                                   "crates_llama3")}
    tamper = {"gemma": check_tamper(rec, "gemma", GEMMA_CASES - 1),  # every case but the window's, which a request
              "llama": check_tamper(rec, "llama", LLAMA_CASES)}      # shorter than the window lacks
    report(rec, progs, lay, cen, g, models, tamper, paths)


if __name__ == "__main__":
    main(sys.argv)
