#!/usr/bin/env python3
"""Milestone M31's figures (plan/ROADMAP.md, item 4b; docs/07-stage4-build-b.md, section 15): Llama 3.1 8B through
build B's general prover on a rented CPU machine with much memory, with the program M33 recorded, from the logs of
scripts/m31-llama3-8b.sh.

    python3 -I model/m31_llama3_8b.py              # the record, research/runs/M31-llama3-8b.md
    python3 -I model/m31_llama3_8b.py LOG ...      # logs of scripts/m31-llama3-8b.sh (out/m31/STAGE.log)

What it checks, and exits naming what does not hold:
- every command read by scripts/m31-measure.py: exit code 0, and no page swapped out while it ran; but for the
  prove stage's last step on the rented machine, the tamper cases, stopped there (SIGTERM, exit -15) and run again by
  the stage tamper (on the laptop, macOS), whose steps and runs are read as NAME@tamper;
- the weights file: its size the one SPEC-0005's section 5.2 gives for the description's sizes with 1,024 positions;
- the program: `tensor model-program` printed M33's, the one crates/tensor-model-verifier/program.txt recorded from
  M33 until M37 (its line in M33's exit test, research/runs/M33-general.md);
- GPT-2 124M's R by streaming, a control of the build: M19's root;
- Llama 3.1 8B: R made by streaming and saved with its description, on the file its request names; the request of
  16 + 16 tokens accepted on R, its reply the request file's and its outputs crates/llama3's, R's values read from the
  mapped file; its guest accepted stage after stage, its public values the claim, C and the SHA-256 of
  descriptions/llama-3.1-8b.txt; no swap-out; every one of the 56 tamper cases refused, natively and in the guest,
  by the stage tamper, on the weights file whose SHA-256 the machine's R names and the R saved there (its size);
- the layout's arithmetic: Llama 3.1 8B laid out with 32 blocks is its layout with one block and 31 more blocks, each
  what a second block adds, at every number of positions (the share of one block below rests on it);
- the stage agree, if run: crates/llama3's greedy reply to each prompt has, against the float model's, the same
  number of tokens the same, of leading tokens and the same identity as convert/intgpt2/llama3/forward.py's in the
  fidelity's table;
- the census: Llama 3.2 1B's census of 512 + 512 tokens on this machine is the one research/runs/M32-h200.md made on
  the laptop, phase for phase, to the byte; Llama 3.1 8B's at 512 + 512 tokens is the same with its witness in memory
  and in mapped files.

What it derives: the fidelity's figures beside Llama 3.2 1B's (research/runs/M30-llama3.md); the guest's gas with the
input rows (model/m14_verifier.py); and, for Llama 3.1 8B's full request of 512 + 512 tokens, against the benchmark's
machine for every prover row (one H200, at least 200 GiB of host memory and 500 GiB of disk): the card's bytes by
phase, as a range from the census to the census times what nvidia-smi saw over the census on Llama 3.2 1B's full
request on an H200 (M32); the host's peak by model/m32_plan.py's rule; the disk its witness's files take, from the
files measured at 128 + 128 tokens; and what each phase holds, with what one block of the 32 accounts for. Nothing
here is a proving time of the full request, which was not run.

No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were not
tried. The gas is SP1's executor's estimate, not a proving time; the CPU prover's times predict no GPU.

Llama 3.1 8B and Llama 3.2 1B are Meta's models, released under Meta's Llama 3.1 and Llama 3.2 Community License
Agreements, each with Meta's acceptable use policy; scripts/m30-setup.sh downloads them from Meta's repositories, and
whoever runs that script is bound by them.
"""
import datetime
import hashlib
import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M31-llama3-8b.md")
M30_RECORD = os.path.join(ROOT, "research", "runs", "M30-llama3.md")
M33_RECORD = os.path.join(ROOT, "research", "runs", "M33-fix.md")
M33_EXIT = os.path.join(ROOT, "research", "runs", "M33-general.md")   # M33's program, program.txt's until M37
DESC = os.path.join(ROOT, "descriptions", "llama-3.1-8b.txt")
SMALL_REQUEST = os.path.join(ROOT, "tests", "requests", "llama3-8b-16x16.txt")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M29 = load("m29_gemma3")
M19, M18 = M29.M19, M29.M18
P32 = load("m32_plan")
H32 = load("m32_h200")

SMALL_PIECE = 22                  # the request of 16 + 16 tokens and the tamper cases (scripts/m31-llama3-8b.sh)
FULL_PIECE = 28                   # the census of the full request: the cards' piece
N_CTX = 1024                      # the positions of the rotation tables of the weights file (scripts/m30-setup.sh)
HEADER_BYTES = 64                 # SPEC-0005, section 5.1
CASES = 56                        # crates/tensor/model-prove/src/tamper.rs's cases of Llama 3's form since M33 (53 at
                                  # M30, and three of the proofs of work), as crates/tensor-host/tests/llama3.rs holds them
SEMANTICS = b"intllama3-v1"
LLAMA_1B_FILE = "f028c2530e9bf87070bbf712f735f8e43b95c08b9f74c86e6d544aca18ce0906"  # M30's out/llama3-1b-int.bin
BLOCKS = 32                       # Llama 3.1 8B's blocks (its description)
STOPPED = "llama8b-tamper"        # the prove stage's tamper step on the rented machine: stopped there (SIGTERM) once
                                  # found to need about 23 hours there, and run by the stage tamper on the laptop
LAPTOP = "@tamper"                # the suffix of the stage tamper's steps and runs
WEIGHTS = "out/llama3-8b-int.bin" # the weights file, as the logs name it
MAC_PAGE = 16384                  # vm_stat's page, in bytes, on the laptop (Apple silicon), for its swap-outs
# The rented machine's creation and deletion, UTC (asserted: the times of the commands that made and deleted it), and
# its cards
MACHINE = (datetime.datetime(2026, 12, 16, 22, 12, 43), datetime.datetime(2026, 12, 17, 10, 40, 38))
MACHINE_CARDS = 3
MB, GIB = 1e6, 2**30
CARD_NOMINAL = 141e9              # an H200's memory as NVIDIA states it (asserted)
# The benchmark's machine for every prover row, `prover-h200-hosted`: one H200 SXM, at least 200 GiB of host memory
# and at least 500 GiB of disk (its STANDARD.md, section 4.6, at commit 353ee63c, read 17 Dec 2026; asserted).
BOARD_HOST = 200 * GIB
BOARD_DISK = 500 * GIB
HOST_MARGIN = 0.10                # the host held against its minimum less 10 %, about 180 GiB (assumed: room for the
                                  # system and what the census does not count)
RE_STEP = re.compile(r"^RESULT m31_step stage=(\S+) step=(\S+)$")
RE_SHA = re.compile(r"^([0-9a-f]{64})  (\S+)$")
RE_FID = re.compile(r"^FIDELITY top-token agreement, teacher-forced, every position: (\d+) of (\d+) = ([\d.]+) %"
                    r"(?: \(counts measured, percentage derived\))?$")
RE_LOW = re.compile(r"^FIDELITY lowest prompt: (\S+), (\d+) of (\d+) = ([\d.]+) %$")
RE_FIRST = re.compile(r"^FIDELITY first position of a prompt \(one token of context\): (\d+) of (\d+) agree$")
RE_IDENT = re.compile(r"^SECONDARY greedy replies of (\d+) tokens: (\d+) of (\d+) prompts identical = ([\d.]+) %$")
RE_SAME = re.compile(r"^SECONDARY greedy replies: (\d+) of (\d+) reply positions hold the same token = ([\d.]+) %$")
RE_LEAD = re.compile(r"^SECONDARY greedy replies: (\d+) of (\d+) matched leading tokens = ([\d.]+) %$")
RE_CLAMP = re.compile(r"^DIAGNOSTIC values changed by a clamp, over all teacher-forced passes and greedy replies: (.+)$")
RE_ROW = re.compile(r"^(p\d\d)\s+(\d+)\s+(\d+)\s+([\d.]+) %\s+(\d+) of (\d+)\s+(\d+)\s+(yes|no)$")


def fail(msg):
    sys.exit(f"m31_llama3_8b: {msg}")


def parse(paths):
    """{"runs": {step: {kind: [fields, ...], "rusage": {}}}, "layout": {blocks: {T: fields}}, "linux": {run: fields},
    "disk": {(run, when): fields}, "free": {run: fields}, "store": {run: fields}, "shas": {path: sha}, "machine":
    {command: [lines]}, "fidelity": {...}, "extra": {kind: [fields]}} over one or more logs (or the record)."""
    rec = {"runs": {}, "layout": {}, "linux": {}, "disk": {}, "free": {}, "store": {}, "shas": {}, "machine": {},
           "fidelity": {"rows": {}}, "extra": {}}
    for path in paths:
        step, cmd, suffix = None, None, ""
        with open(path, encoding="utf-8") as f:
            for line in f:
                line = line.rstrip("\n")
                if line.startswith("$ "):
                    cmd = line[2:].strip()
                    continue
                if line.startswith("## "):
                    cmd = None
                    continue
                m = RE_SHA.match(line)
                if m:
                    rec["shas"][m.group(2)] = m.group(1)
                    continue
                fid = rec["fidelity"]
                for key, rx in (("all", RE_FID), ("lowest", RE_LOW), ("first", RE_FIRST), ("identical", RE_IDENT),
                                ("same", RE_SAME), ("leading", RE_LEAD), ("clamps", RE_CLAMP)):
                    m = rx.match(line)
                    if m:
                        fid[key] = m.groups()
                        break
                else:
                    m = RE_ROW.match(line.strip())
                    if m:
                        fid["rows"][m.group(1)] = m.groups()[1:]
                m = RE_STEP.match(line)
                if m:
                    suffix = LAPTOP if m.group(1) == "tamper" else ""
                    step = m.group(2) + suffix
                    if step in rec["runs"]:
                        fail(f"{path}: the step {step} twice")
                    rec["runs"][step] = {"rusage": {}, "stage": m.group(1)}
                    continue
                if not line.startswith("RESULT "):
                    if cmd is not None and step is None and line.strip():
                        lines = rec["machine"].setdefault(cmd, [])
                        if len(lines) < 12 and line not in lines:
                            lines.append(line)
                    elif step is not None:
                        # /usr/bin/time -l (macOS, the stage tamper)
                        m = M18.RE_USAGE.match(line)
                        if m:
                            rec["runs"][step]["rusage"][m.group(2)] = int(m.group(1))
                        m = M18.RE_REAL.match(line)
                        if m:
                            rec["runs"][step]["rusage"]["real"] = float(m.group(1))
                    continue
                kind, x = line.split()[1], M18.fields(line)
                if suffix and "run" in x:
                    x["run"] += suffix
                if kind == "linux_memory":
                    rec["linux"][x["run"]] = x
                elif kind == "disk":
                    rec["disk"][(x["run"], x["when"])] = x
                elif kind == "free":
                    rec["free"][x["run"]] = x
                elif kind == "store":
                    rec["store"][x["run"]] = x
                elif kind == "model_layout" and cmd:
                    desc = re.search(r"DESCRIPTION=(\S+)", cmd).group(1)
                    m2 = re.search(r"-(\d+)-blocks\.txt$", desc)
                    blocks = int(m2.group(1)) if m2 else BLOCKS
                    rec["layout"].setdefault(blocks, {})[int(x["T"])] = x
                elif step is not None:
                    rec["runs"][step].setdefault(kind, []).append(x)
                else:
                    rec["extra"].setdefault(kind, []).append(x)
    return rec


def one(rec, step, kind):
    lines = rec["runs"].get(step, {}).get(kind, [])
    if len(lines) != 1:
        fail(f"{len(lines)} RESULT {kind} lines in the step {step}, one expected")
    return lines[0]


def description_sizes(path=DESC):
    """The description's numbers that SPEC-0005's file layout reads."""
    with open(path, encoding="utf-8") as f:
        kv = dict(l.split(None, 1) for l in f.read().splitlines() if l.strip() and not l.startswith("#"))
    n = lambda k: int(kv[k].split()[0])  # noqa: E731
    return {"L": n("layers"), "d": n("width"), "H": n("heads"), "G": n("kv-heads"), "dh": n("head-size"),
            "F": n("mlp-width"), "V": n("vocab"), "n_exp": n("exp-table"), "n_silu": n("activation-table"),
            "tied": 1 if kv["embedding"].strip() == "tied" else 0}


def file_bytes(s, n_ctx=N_CTX):
    """SPEC-0005, section 5.2: HEADER + 4 N32 + N8."""
    d_att = s["H"] * s["dh"]
    r1 = d_att + 2 * s["G"] * s["dh"]
    n32 = (s["n_exp"] + s["n_silu"] + n_ctx * s["dh"] + s["L"] * (r1 + 2 * s["F"] + 4 * s["d"] + 3 * s["H"] + s["G"] + 6)
           + 3 * s["d"] + 2 * s["V"] + 3)
    n8 = s["L"] * (r1 * s["d"] + s["d"] * d_att + 3 * s["d"] * s["F"]) + (2 - s["tied"]) * s["V"] * s["d"]
    return HEADER_BYTES + 4 * n32 + n8


def program_record():
    """(bytes, SHA-256, key) of M33's program, which M31 ran: the line `RESULT model_program` of M33's exit test."""
    with open(M33_EXIT, encoding="utf-8") as f:
        lines = [l for l in f.read().splitlines() if l.startswith("RESULT model_program ")]
    if len(lines) != 1:
        fail(f"{M33_EXIT}: {len(lines)} lines RESULT model_program, not one")
    kv = dict(w.split("=", 1) for w in lines[0].split()[2:])
    return kv["bytes"], kv["sha256"], kv["vkey"]


def no_swap(rec, run):
    x = rec["linux"].get(run)
    if x is None:
        fail(f"no memory reading of the run {run}")
    if int(x["pswpout_pages"]) != 0 or float(x["peak_swap_MB"]) != 0:
        fail(f"the machine swapped during the run {run}")
    return x


def check_size(rec):
    w = one(rec, "convert", "weights_file")
    derived = file_bytes(description_sizes())
    if int(w["bytes"]) != derived or int(w["derived_bytes"]) != derived:
        fail(f"the weights file is {w['bytes']} bytes, the layout gives {derived}")
    return w, derived


def fidelity(rec):
    fid = rec["fidelity"]
    for key in ("all", "lowest", "first", "identical", "same", "leading", "clamps"):
        if key not in fid:
            fail(f"the fidelity's line '{key}' is missing")
    if len(fid["rows"]) != 20:
        fail(f"{len(fid['rows'])} prompts in the fidelity's table, 20 expected")
    agree, positions = int(fid["all"][0]), int(fid["all"][1])
    if sum(int(r[1]) for r in fid["rows"].values()) != agree or sum(int(r[0]) for r in fid["rows"].values()) != positions:
        fail("the fidelity's table does not add up to its total")
    return fid


def agree(rec, fid):
    """crates/llama3's greedy replies (the stage agree) against the float model's, held to NumPy's row by row."""
    lines = rec["runs"].get("agree", {}).get("agree", [])
    if sorted(x["id"] for x in lines) != sorted(fid["rows"]):
        fail("the stage agree does not have one reply for each prompt of the fidelity's table")
    out = {"identical": 0, "same": 0, "leading": 0, "tokens": 0, "rows": {}}
    for x in lines:
        rust, flt = [int(t) for t in x["rust"].split()], [int(t) for t in x["float"].split()]
        row = fid["rows"][x["id"]]
        if len(rust) != len(flt) or len(flt) != int(row[4]) or int(x["prompt_tokens"]) != int(row[0]):
            fail(f"the stage agree's reply to {x['id']} is not of the fidelity's lengths")
        same = sum(a == b for a, b in zip(rust, flt))
        lead = next((i for i, (a, b) in enumerate(zip(rust, flt)) if a != b), len(flt))
        ident = "yes" if rust == flt else "no"
        if (same, lead, ident) != (int(row[3]), int(row[5]), row[6]):
            fail(f"crates/llama3's reply to {x['id']} has {same} tokens the same, {lead} leading, identical {ident}; "
                 f"convert/intgpt2/llama3/forward.py's {row[3]}, {row[5]}, {row[6]}")
        out["rows"][x["id"]] = (same, lead, ident)
        out["identical"] += rust == flt
        out["same"] += same
        out["leading"] += lead
        out["tokens"] += len(flt)
    return out


def fidelity_1b():
    one_b = parse([M30_RECORD])["fidelity"]
    if "all" not in one_b:
        fail("research/runs/M30-llama3.md has no fidelity line")
    return one_b


def m33_llama_cases():
    """Llama 3.2 1B's tamper cases and its request's proof on the laptop, M33's build after its change (seconds):
    the ratio that projects the cases' time on the rented machine from its proof's."""
    with open(M33_RECORD, encoding="utf-8") as f:
        t = f.read()

    def after(step, pattern):
        i = t.find(f"RESULT m33_step build=after step={step}\n")
        m = re.compile(pattern, re.M).search(t, i) if i >= 0 else None
        if m is None:
            fail(f"no line of the step {step} in {os.path.relpath(M33_RECORD, ROOT)}")
        return float(m.group(1))

    proof = after("llama-32-22", r"^RESULT model_prove T=32 [^\n]* proof_s=([\d.]+) ")
    cases = after("llama-tamper", rf"^RESULT model_tamper made={CASES} cases_s=([\d.]+) R_values=file$")
    return cases, proof


def check_program(rec, step="program"):
    lines = rec["runs"].get(step, {}).get("model_program", [])
    want = program_record()
    if len(lines) != 1 or (lines[0]["bytes"], lines[0]["sha256"], lines[0]["vkey"]) != want:
        fail(f"the whole request's program built for the step {step} is not M33's, program.txt's until M37")
    return lines[0]


def check_gpt2(rec):
    root = one(rec, "gpt2-root", "model_root")
    if root["R"] != M19.parse(M19.DEFAULT_RECORD)["root"][-1]["R"]:
        fail("GPT-2 124M's R is not M19's")
    if root.get("streamed") != "yes" or root.get("description_sha256") != M19.description()[0]:
        fail("GPT-2 124M's R was not made by streaming with its description")
    return root, no_swap(rec, "gpt2-root")


def check_llama(rec):
    q = M29.request_file(SMALL_REQUEST)
    root = one(rec, "llama8b-root", "model_root")
    r_hex = root["R"]
    if root["sha256"] != q["commitment"] or q["semantics"] != SEMANTICS.decode():
        fail("Llama 3.1 8B's weights file is not the one its request names")
    if root.get("streamed") != "yes" or root.get("description_sha256") != M29.description(DESC)[0]:
        fail("Llama 3.1 8B's R was not made by streaming and saved with its description")
    out = {"root": (root, no_swap(rec, "llama8b-root")), "r_hex": r_hex, "q": q}
    run = f"llama8b-32-{SMALL_PIECE}"
    p, c, _ = M29.accepted(rec, run, 32, SMALL_PIECE, 16, r_hex, "crates_llama3")
    if p.get("R_values") != "file" or p.get("R_from") != "saved":
        fail("Llama 3.1 8B's request did not read R's values from the mapped file and R from its saved file")
    out["small"] = (p, c, no_swap(rec, run), one(rec, run, "model_sizes"))
    out["gas"] = M29.guest(rec, f"guest-{run}", 32, q, r_hex, SEMANTICS, DESC, p, c)
    tamper = STOPPED
    if STOPPED + LAPTOP in rec["runs"]:
        # The machine's run, stopped: SIGTERM after its honest proof, before any case was printed.
        stopped = rec["linux"].get(STOPPED)
        if stopped is None or stopped["exit"] != "-15" or rec["runs"].get(STOPPED, {}).get("model_tamper"):
            fail("the machine's tamper step is not the one stopped before its cases")
        out["stopped"] = stopped
        # The stage tamper: the recorded program, the machine's weights file and the size of the R saved there.
        out["laptop_program"] = check_program(rec, "program" + LAPTOP)
        wf = one(rec, "weights" + LAPTOP, "weights_file")
        if rec["shas"].get(WEIGHTS) != root["sha256"]:
            fail("the stage tamper's weights file is not the one Llama 3.1 8B's R was made on")
        if int(wf["bytes"]) != file_bytes(description_sizes()) or wf["saved_R_bytes"] != one(rec, "llama8b-root", "saved_R")["bytes"]:
            fail("the stage tamper's weights file or saved R is not the size the machine's were")
        tamper = STOPPED + LAPTOP
    cases = rec["runs"].get(tamper, {}).get("model_tamper", [])
    each = [t for t in cases if "case" in t]
    totals = [t for t in cases if "refused" in t and "case" not in t]
    if len(each) != CASES or any(t["refused"] != "yes" or t["exit"] != "1" for t in each):
        fail(f"{len(each)} tamper cases, not every one refused with exit code 1 ({CASES} expected)")
    if not totals or totals[-1]["refused"] != str(CASES) or totals[-1]["made"] != str(CASES):
        fail("the tamper cases' total is not every case made and refused")
    made = [t for t in cases if "cases_s" in t]
    if len(made) != 1 or made[0].get("R_values") != "file":
        fail("the tamper cases were not made with R's values read from the mapped file")
    if tamper == STOPPED:
        out.update(tamper=each, tamper_s=float(made[0]["cases_s"]), tamper_mem=no_swap(rec, STOPPED))
    else:
        sw = {x["when"]: int(x["pages"]) for x in rec["runs"][tamper].get("swapouts", [])}
        ru = rec["runs"][tamper]["rusage"]
        if set(sw) != {"before", "after"} or "real" not in ru or "maximum resident set size" not in ru:
            fail("the stage tamper's readings (/usr/bin/time -l, the swap-outs) are not all there")
        out.update(tamper=each, tamper_s=float(made[0]["cases_s"]), tamper_ru=ru,
                   tamper_swapped=(sw["after"] - sw["before"]) * MAC_PAGE)
    return out


def per_block(rec):
    """{T: (one block's fields, what is not in a block)} from the layouts with 1, 2 and 32 blocks; fails unless the
    32 blocks' layout is the 1 block's and 31 more."""
    lay = rec["layout"]
    if not all(b in lay for b in (1, 2, BLOCKS)):
        fail("Llama 3.1 8B is not laid out with 1, 2 and 32 blocks")
    out = {}
    for t, full in lay[BLOCKS].items():
        a, b = lay[1].get(t), lay[2].get(t)
        if a is None or b is None:
            fail(f"no layout of 1 and 2 blocks at {t} positions")
        blk = {k: int(b[k]) - int(a[k]) for k in ("request_used", "r_used", "domains", "products", "leaves")}
        rest = {k: int(a[k]) - blk[k] for k in blk}
        for k in blk:
            if rest[k] + BLOCKS * blk[k] != int(full[k]):
                fail(f"at {t} positions, {k} of 32 blocks is not one block's and 31 more")
        out[t] = (blk, rest, full)
    return out


def census_of(rec, step):
    r = rec["runs"].get(step)
    if r is None:
        return None
    phases = {x["phase"]: int(x["bytes"]) for x in r.get("memory_phase", [])}
    pools = {x["phase"]: int(x["pool_bytes"]) for x in r.get("memory_phase", [])}
    if len(phases) != 7 or len(r.get("memory_census", [])) != 1 or len(r.get("memory_peak", [])) != 1:
        fail(f"the census of {step} is not whole")
    return {"phase": phases, "pool": pools, "census": r["memory_census"][0], "peak": r["memory_peak"][0],
            "extra": {x["phase"]: x for x in r["memory_phase"]}, "linux": rec["linux"].get(step),
            "store": rec["store"].get(step)}


def check_census_1b(rec):
    """Llama 3.2 1B's census here against M32's on the laptop, phase for phase; then nvidia-smi's peak on the H200
    over it (M32's run)."""
    here = census_of(rec, "census-1b-1024-28")
    if here is None:
        fail("no census of Llama 3.2 1B's full request")
    there = P32.at(P32.census(P32.RECORD), "llama3", 1024)
    if here["phase"] != there["phase"]:
        fail("Llama 3.2 1B's census here is not M32's, phase for phase")
    f = H32.figures()
    pool_mb = int(f["models"]["llama3"]["prove"]["card_peak_MB"]) if "prove" in f["models"]["llama3"] else None
    smi = [v for k, v in f["samples"].items() if k.startswith("The full request, Llama 3.2 1B")]
    if len(smi) != 1:
        fail("research/runs/M32-h200.md has not one sampled full request of Llama 3.2 1B")
    top_bytes = smi[0][2] * 2**20
    peak = int(here["peak"]["bytes"])
    census = P32.census(P32.RECORD)
    excess = {}
    for model, name in (("gpt2", "GPT-2 124M, this commit's build"), ("gemma3", "Gemma 3 270M"), ("llama3", "Llama 3.2 1B")):
        top = [v for k, v in f["samples"].items() if k.startswith(f"The full request, {name}")]
        if len(top) != 1:
            fail(f"research/runs/M32-h200.md has not one sampled full request of {name}")
        excess[model] = top[0][2] * 2**20 - max(P32.at(census, model, 1024)["phase"].values())
    return {"here": here, "peak": peak, "pool_MB": pool_mb, "smi_bytes": top_bytes, "over": top_bytes / peak - 1,
            "excess": excess}


def store_bytes(c):
    """The bytes of a census's witness files: the most of its store's folder the command mapped at once
    (scripts/m31-measure.py, `peak_store_MB`), the files being removed as soon as they are mapped, so that a listing
    of the folder shows none; and the most the folder's file system grew (`peak_disk_MB`)."""
    lin = c["linux"] if c else None
    if not lin or "peak_store_MB" not in lin:
        return None, None
    return float(lin["peak_store_MB"]) * MB, float(lin["peak_disk_MB"]) * MB


def after_bytes(cz):
    """The engine's buffers held from the commitment to the end (crates/tensor-host/src/memory.rs, `after`): the
    request's columns, R's cells, the counts, and the cells' tables of places (two words a segment, twice)."""
    tables = 32 * (int(cz["cells_segments"]) + int(cz["r_segments"]))
    return int(cz["request_columns_bytes"]) + int(cz["r_cells_bytes"]) + int(cz["counts_bytes"]) + tables, tables


def host_rule(cz, saved_bytes, gpt2, measured_mb):
    """model/m32_plan.py's rule (`host`): 8 bytes a cell and an output, R laid out unless read from the file, the
    weights file, the saved R, and the rest of GPT-2 124M's peak measured on an H200 (M27), as it is (lower) and grown
    with the cells (upper)."""
    def parts(c):
        words = 8 * (int(c["cells_elements"]) + int(c["outputs_elements"]))
        laid = 0 if c["R_values"] == "file" else 8 * int(c["r_columns"]) << int(c["r_h"])
        return words, laid, int(c["file_bytes"])
    gw, gl, gf = parts(gpt2)
    rest = measured_mb * MB - (gw + gl + gf)
    w, laid, f_ = parts(cz)
    grow = int(cz["cells_elements"]) / int(gpt2["cells_elements"])
    lower = w + laid + f_ + saved_bytes + rest
    return {"words": w, "laid": laid, "file": f_, "saved": saved_bytes, "rest": rest, "grow": grow, "lower": lower,
            "upper": lower + rest * (grow - 1)}


def report(paths):
    rec = parse(paths)
    for run in rec["linux"]:
        no_swap(rec, run)
        if run == STOPPED and rec["linux"][run]["exit"] == "-15" and STOPPED + LAPTOP in rec["runs"]:
            continue  # stopped on the machine, run by the stage tamper (check_llama)
        if rec["linux"][run]["exit"] != "0":
            fail(f"the command of the run {run} ended with exit code {rec['linux'][run]['exit']}")
    print("Milestone M31: Llama 3.1 8B through build B's general prover, on a rented CPU machine (logs: "
          + ", ".join(os.path.relpath(p, ROOT) for p in paths) + ")")
    print("\n== The machine (measured)")
    for cmd, lines in rec["machine"].items():
        if any(k in cmd for k in ("uname", "os-release", "nproc", "lscpu", "avx512", "meminfo", "cgroup", "df -B1")):
            print(f"  $ {cmd[:90]}")
            for l in lines[:8]:
                print(f"      {l[:140]}")

    if "convert" in rec["runs"]:
        w, derived = check_size(rec)
        print(f"\n== 1. The weights file: {int(w['bytes']):,d} bytes (measured), the size SPEC-0005's section 5.2 gives for "
              f"descriptions/llama-3.1-8b.txt with {N_CTX:,d} positions, {derived:,d} (derived): the same; SHA-256 "
              f"{w['sha256']}")
        one_b = file_bytes(description_sizes(os.path.join(ROOT, "descriptions", "llama-3.2-1b.txt")))
        m30 = {int(x["file_bytes"]) for x in parse([M30_RECORD])["extra"].get("model_root", [])
               if x["sha256"] == LLAMA_1B_FILE}
        if m30 != {one_b}:
            fail(f"Llama 3.2 1B's file in research/runs/M30-llama3.md is not {one_b:,d} bytes, as the layout gives")
        print(f"   Llama 3.2 1B's by the same layout, descriptions/llama-3.2-1b.txt with {N_CTX:,d} positions: {one_b:,d} "
              f"bytes (derived), the size of M30's file (measured there)")

    if "all" in rec["fidelity"]:
        fid, ref = fidelity(rec), fidelity_1b()
        print("\n== 2. Fidelity, SPEC-0005's section 10 (counts measured; percentages derived by "
              "convert/intgpt2/fidelity.py), beside Llama 3.2 1B's (research/runs/M30-llama3.md)")
        rows = (("top-token agreement, teacher-forced, every position", "all", lambda x: f"{int(x[0]):,d} of "
                 f"{int(x[1]):,d}, {x[2]} %"),
                ("the lowest prompt", "lowest", lambda x: f"{x[0]}, {x[1]} of {x[2]}, {x[3]} %"),
                ("the first position of a prompt", "first", lambda x: f"{x[0]} of {x[1]}"),
                ("greedy replies of 16 tokens identical", "identical", lambda x: f"{x[1]} of {x[2]}, {x[3]} %"),
                ("reply positions holding the same token", "same", lambda x: f"{x[0]} of {x[1]}, {x[2]} %"),
                ("matched leading tokens", "leading", lambda x: f"{x[0]} of {x[1]}, {x[2]} %"))
        for name, key, show in rows:
            print(f"  {name:42s} 8B: {show(fid[key]):24s} 1B: {show(ref[key])}")
        print(f"  values changed by a clamp, 8B: {fid['clamps'][0]}")
        print(f"  values changed by a clamp, 1B: {ref['clamps'][0]}")
        low = sorted(fid["rows"].items(), key=lambda kv: float(kv[1][2]))[:5]
        print("  the five lowest prompts, 8B: " + ", ".join(f"{p} {r[2]} %" for p, r in low))
        if "agree" in rec["runs"]:
            a = agree(rec, fid)
            print(f"  crates/llama3 (tensor model-request), the integer model the proof's witness is held to, its greedy "
                  f"replies to the same prompts (measured): {a['identical']} of {len(a['rows'])} identical to the float "
                  f"model's, {a['same']} of {a['tokens']} tokens the same, {a['leading']} leading; on every prompt the "
                  f"counts of convert/intgpt2/llama3/forward.py's above, so the same reply token for token on the "
                  f"{a['identical']} prompts where both are the float model's, and the same counts on the other "
                  f"{len(a['rows']) - a['identical']}")
        if float(fid["all"][2]) < 90:
            print("  BELOW 90 %")

    if "program" in rec["runs"]:
        prog = check_program(rec)
        print(f"\n== 3. The program: tensor model-program printed {int(prog['bytes']):,d} bytes, SHA-256 "
              f"{prog['sha256']}, key {prog['vkey']}: M33's, the one program.txt recorded until M37 (measured)")
        root, mem = check_gpt2(rec)
        print(f"   GPT-2 124M's R by streaming, the build's control: {root['R']}, M19's; committed in "
              f"{float(root['commit_s']):.2f} s, peak resident {float(mem['maxrss_MB']):,.0f} MB (measured)")

    if "llama8b-root" in rec["runs"]:
        lm = check_llama(rec)
        root, mem = lm["root"]
        print(f"\n== 4. Llama 3.1 8B's R by streaming, saved beside its weights file (measured): R = {root['R']}; "
              f"2^{root['log_n']} in {root['columns']} columns; committed in {float(root['commit_s']):.2f} s "
              f"({float(mem['wall_s']):.2f} s the command); peak resident {float(mem['maxrss_MB']):,.0f} MB "
              f"({float(mem['maxrss_MB']) * MB / GIB:.2f} GiB), of which the mapped file's pages at most "
              f"{float(mem['peak_file_MB']):,.0f} MB and its own {float(mem['peak_anon_MB']):,.0f} MB (sampled); "
              f"saved {int(root['saved_bytes']):,d} bytes")
        p, c, mem, sz = lm["small"]
        print(f"\n== 5. Its request of 16 + 16 tokens at a piece of 2^{SMALL_PIECE}, R's values from the mapped file "
              f"(measured): request_s {float(p['request_s']):.3f} s (the witness {float(p['witness_s']):.3f} s, the "
              f"proof {float(p['proof_s']):.3f} s; R read back in {float(p['commit_R_s']):.2f} s), verified natively in "
              f"{float(p['verify_native_s']):.3f} s; the proof {int(p['proof_bytes']):,d} bytes; peak resident "
              f"{float(mem['maxrss_MB']):,.0f} MB ({float(mem['maxrss_MB']) * MB / GIB:.2f} GiB), its own pages at "
              f"most {float(mem['peak_anon_MB']):,.0f} MB (sampled); {p['threads']} threads; outputs equal to "
              f"crates/llama3's: {c['outputs_equal_crates_llama3']}")
        ph = rec["runs"][f"llama8b-32-{SMALL_PIECE}"].get("model_phase", [])
        tot = sum(float(x["seconds"]) for x in ph)
        print(f"   the proof's phases (measured; each one's share of their sum, {tot:,.1f} s, derived): "
              + "; ".join(f"{x['phase']} {float(x['seconds']):,.1f} s ({float(x['seconds']) / tot:.0%})" for x in ph))
        g = lm["gas"]
        print(f"   the guest on it, in SP1's executor (lookup arguments in the form of one tree an argument, a piece of "
              f"2^{SMALL_PIECE}), stage by stage, exit code 0, public values the claim, C and the description's "
              f"SHA-256:")
        for name, gas, cycles in g["stages"]:
            print(f"     {name:28s} {gas:>14,d} PGU {cycles:>14,d} cycles")
        print(f"     every stage, reported {g['reported']:,d} PGU; with the input rows {g['with_inputs']:,.0f} PGU "
              f"(derived)")
        refused = (f"{CASES} refused, natively and in the guest, each with exit code 1 (measured; a refused case "
                   f"shows that this change was refused, and nothing about changes that were not tried)")
        if "stopped" in lm:
            st, ru = lm["stopped"], lm["tamper_ru"]
            c1, p1 = m33_llama_cases()
            there = c1 / p1 * float(p["proof_s"])
            print(f"\n== 6. The tamper cases at 2^{SMALL_PIECE}, R's values from the mapped file. On the rented machine "
                  f"the step was stopped after {float(st['wall_s']):,.1f} s (exit {st['exit']}, SIGTERM; peak resident "
                  f"{float(st['maxrss_MB']):,.0f} MB, measured): each case that changes the witness makes a whole "
                  f"proof again. Llama 3.2 1B's cases took {c1 / p1:.2f} times its request's proof on the laptop "
                  f"(M33: {c1:,.1f} s and {p1:,.3f} s, measured); at that ratio this proof's {float(p['proof_s']):,.1f} s "
                  f"gives {there:,.0f} s of cases on the machine, {there / 3600:.1f} hours, after its honest proof "
                  f"(projected). On the laptop (the stage tamper, macOS; the program printed "
                  f"{lm['laptop_program']['sha256'][:8]}…, the recorded one; the machine's weights file, its SHA-256 "
                  f"the one R names, and the R saved there): {CASES} made in {lm['tamper_s']:,.1f} s, {refused}; the "
                  f"command {ru['real']:,.1f} s ({ru['real'] / 3600:.1f} hours, derived), its honest proof first; "
                  f"peak {ru['maximum resident set size'] / GIB:.2f} GiB resident, "
                  f"{ru.get('peak memory footprint', 0) / GIB:.2f} GiB footprint; {lm['tamper_swapped'] / MB:,.0f} MB "
                  f"swapped out by the laptop while it ran (measured; the laptop's times are of another machine)")
        else:
            tm = lm["tamper_mem"]
            print(f"\n== 6. The tamper cases at 2^{SMALL_PIECE}, R's values from the mapped file: {CASES} made in "
                  f"{lm['tamper_s']:.1f} s, {refused}; peak resident {float(tm['maxrss_MB']):,.0f} MB")

    blocks = per_block(rec) if rec["layout"] else None
    one_b = check_census_1b(rec) if "census-1b-1024-28" in rec["runs"] else None
    if one_b:
        print(f"\n== 7. The census's method, on Llama 3.2 1B's full request of 512 + 512 tokens at 2^{FULL_PIECE}")
        print(f"   here: {one_b['peak']:,d} bytes at its peak, every phase the census M32 made on the laptop, to the "
              f"byte (measured); the H200's pool in M32's run: {one_b['pool_MB']} MB (measured)")
        print(f"   nvidia-smi's highest reading during that request on the H200: {one_b['smi_bytes'] / MB:,.0f} MB, "
              f"{one_b['over']:.1%} above the census (measured; derived): what the pool does not hold, carried to "
              f"Llama 3.1 8B as the top of a range" + ("" if one_b["over"] <= 0.10 else "; MORE THAN 10 %"))
        ex = one_b["excess"]
        print(f"   nvidia-smi's highest reading over the census, M32's three full requests: GPT-2 124M "
              f"{ex['gpt2'] / MB:+,.0f} MB, Gemma 3 270M {ex['gemma3'] / MB:+,.0f} MB, Llama 3.2 1B "
              f"{ex['llama3'] / MB:+,.0f} MB (derived): about the same bytes for each model, not the same share")
    full = census_of(rec, "census-8b-1024-28")
    if full:
        cz = full["census"]
        over = one_b["over"] if one_b else 0.0
        peak = int(full["peak"]["bytes"])
        card = P32.m27()["card_bytes"]
        print(f"\n== 8. Llama 3.1 8B's full request of 512 + 512 tokens at 2^{FULL_PIECE}: the card's bytes by phase "
              f"(the census, measured; the top of each range derived), against one H200: {card / MB:,.0f} MB as the "
              f"program saw it on M27's H200, {CARD_NOMINAL / 1e9:.0f} GB as NVIDIA states it")
        print(f"  {'phase':16s} {'bytes on the card, MB':>27s}  {'times 150,121 MB':>16s}  {'times 141 GB':>14s}")
        for name, b in full["phase"].items():
            print(f"  {name:16s} {b / MB:>10,.0f} to {b * (1 + over) / MB:>10,.0f} MB  {b / card:5.2f} to "
                  f"{b * (1 + over) / card:4.2f}  {b / CARD_NOMINAL:6.2f} to {b * (1 + over) / CARD_NOMINAL:4.2f}")
        if one_b:
            lo, hi = min(one_b["excess"].values()), max(one_b["excess"].values())
            print(f"  (with nvidia-smi's excess of M32's three models in bytes in place of Llama 3.2 1B's share: "
                  f"{(peak + lo) / MB:,.0f} to {(peak + hi) / MB:,.0f} MB at the peak, inside the range)")
        print(f"  peak: {peak / MB:,.0f} to {peak * (1 + over) / MB:,.0f} MB at the phase {full['peak']['phase']}, "
              f"{peak / card:.2f} to {peak * (1 + over) / card:.2f} times the card as the program saw it, "
              f"{peak / CARD_NOMINAL:.2f} to {peak * (1 + over) / CARD_NOMINAL:.2f} times 141 GB; its lowest phase "
              f"{min(full['phase'].values()) / MB:,.0f} MB ({min(full['phase'], key=full['phase'].get)}); the table's "
              f"own pool at its peak {int(full['peak']['pool_bytes']) / MB:,.0f} MB")
        print(f"  the trend, at a piece of 2^{FULL_PIECE} (measured): the request's cells, the card's peak and its phase, "
              f"R's opening, the arguments' phase")
        for run in ("census-8b-32-28", "census-8b-256-28", "census-8b-1024-28"):
            c = census_of(rec, run)
            if c:
                print(f"    {int(c['census']['T']) // 2:>4d} + {int(c['census']['T']) // 2:<4d} tokens: "
                      f"{int(c['census']['cells_elements']):>14,d} cells  {int(c['peak']['bytes']) / MB:>9,.0f} MB at "
                      f"{c['peak']['phase']:10s} R_opening {c['phase']['R_opening'] / MB:>9,.0f} MB  arguments "
                      f"{c['phase']['arguments'] / MB:>9,.0f} MB")
        small = census_of(rec, f"census-8b-32-{SMALL_PIECE}")
        if small:
            print(f"    16 + 16 tokens at 2^{SMALL_PIECE}: {int(small['peak']['bytes']) / MB:,.0f} MB at "
                  f"{small['peak']['phase']}")
        mapped = census_of(rec, "census-8b-1024-28-mapped")
        if mapped:
            if mapped["phase"] != full["phase"]:
                fail("the census with the witness in mapped files is not the census with it in memory, phase for phase")
            print(f"  the census again with the witness in mapped files: the same bytes in every phase (measured); the "
                  f"witness made in {float(mapped['census']['witness_s']):,.1f} s there")
        print(f"  the request's cells {int(cz['cells_elements']):,d}, outputs {int(cz['outputs_elements']):,d}; "
              f"columns {cz['request_columns']} at 2^{cz['request_h']} ({cz['request_columns_narrow']} of 4-byte "
              f"words); R's {cz['r_columns']}; {cz['arguments']} lookup arguments; the witness made in "
              f"{float(cz['witness_s']):,.1f} s, the census in {float(cz['census_s']):,.1f} s, store "
              f"{cz['store']} (measured)")

        base = P32.m27()
        g = P32.at(P32.census(P32.RECORD), "gpt2", 1024)["census"]
        # the saved R, read back by a request (measured by tensor model-root; before the stage prove, R's tree of
        # 2^33 leaves without them, assumed: 32 bytes a node of the tree above the leaves' level of 2^24 rows)
        if "llama8b-root" in rec["runs"]:
            saved_b = int(one(rec, "llama8b-root", "model_root")["saved_bytes"])
        else:
            saved_b = 32 * (1 << (int(cz["r_h"]) + 1))
        h = host_rule(cz, saved_b, g, float(base["prove"]["peak_rss_MB"]))
        limit = BOARD_HOST * (1 - HOST_MARGIN)
        print(f"\n== 9. The host at 512 + 512 tokens (derived by model/m32_plan.py's rule, the rest calibrated on GPT-2 "
              f"124M's {base['prove']['peak_rss_MB']} MB measured on an H200), against the benchmark's machine's "
              f"{BOARD_HOST / GIB:.0f} GiB less {HOST_MARGIN:.0%}, {limit / GIB:.0f} GiB")
        print(f"  cells and outputs {h['words'] / GIB:,.1f} GiB, R laid out {h['laid'] / GIB:,.1f} GiB, the weights "
              f"file {h['file'] / GIB:,.1f} GiB, the saved R {h['saved'] / GIB:,.1f} GiB, the rest {h['rest'] / GIB:,.1f} "
              f"to {h['rest'] * h['grow'] / GIB:,.1f} GiB: {h['lower'] / GIB:,.1f} to {h['upper'] / GIB:,.1f} GiB, "
              f"{h['lower'] / limit:.2f} to {h['upper'] / limit:.2f} times {limit / GIB:.0f} GiB")
        for run in ("census-8b-1024-28", "census-8b-1024-28-mapped"):
            c = census_of(rec, run)
            mem = c["linux"] if c else None
            if mem:
                where = "in memory" if c["census"]["store"] == "memory" else "in mapped files"
                print(f"  the census's own peak, the witness {where}: {float(mem['maxrss_MB']) * MB / GIB:,.1f} GiB "
                      f"resident, {float(mem['maxrss_MB']) * MB / limit:.2f} times {limit / GIB:.0f} GiB; its own pages "
                      f"at most {float(mem['peak_anon_MB']) * MB / GIB:,.1f} GiB, mapped files' pages at most "
                      f"{float(mem['peak_file_MB']) * MB / GIB:,.1f} GiB (measured on this machine, which had "
                      f"room for them; no proof was made)")

        mid = census_of(rec, "census-8b-256-28")
        disk_full = census_of(rec, "census-8b-1024-28-mapped")
        print(f"\n== 10. The disk at 512 + 512 tokens, against the benchmark's machine's {BOARD_DISK / GIB:.0f} GiB")
        mapped, grew = store_bytes(mid)
        if mapped:
            ratio = mapped / (8 * (int(mid["census"]["cells_elements"]) + int(mid["census"]["outputs_elements"])))
            words = 8 * (int(cz["cells_elements"]) + int(cz["outputs_elements"]))
            print(f"  128 + 128 tokens: the witness's files {mapped / GIB:,.1f} GiB mapped at most, the disk grew by "
                  f"{grew / GIB:,.1f} GiB at most (measured): {ratio:.4f} times 8 bytes a cell and an output")
            est = words * ratio
            print(f"  512 + 512 tokens: the witness's files {est / GIB:,.1f} GiB (derived from 128 + 128's)")
            mapped_full, grew_full = store_bytes(disk_full)
            if mapped_full:
                est = mapped_full
                print(f"  512 + 512 tokens: the witness's files {est / GIB:,.1f} GiB mapped at most, the disk grew by "
                      f"{grew_full / GIB:,.1f} GiB at most (measured)")
            others = int(cz["file_bytes"]) + saved_b
            print(f"  with the weights file and the saved R ({others / GIB:,.1f} GiB): {(est + others) / GIB:,.1f} GiB, "
                  f"{(est + others) / BOARD_DISK:.0%} of {BOARD_DISK / GIB:.0f} GiB")

        after, tables = after_bytes(cz)
        r_cols = int(cz["r_columns_bytes"])
        print("\n== 11. What the peak holds (derived from the census; describes, does not design)")
        print(f"  held from the commitment to the end: {after / MB:,.0f} MB = the request's columns "
              f"{int(cz['request_columns_bytes']) / MB:,.0f} + R's cells {int(cz['r_cells_bytes']) / MB:,.0f} + the "
              f"counts {int(cz['counts_bytes']) / MB:,.0f} + the tables of places {tables / MB:,.0f}")
        for name in ("arguments", "zero_checks", "box_values", "request_opening", "R_opening"):
            more = full["extra"][name]
            what = {"arguments": f"a lookup argument's tree, 2^{more.get('tree_log', '?')} leaves, and its inputs",
                    "zero_checks": f"the largest domain's inputs and table, {more.get('domain', '?')}",
                    "box_values": "the largest box's table", "request_opening": "the request's batching and opening",
                    "R_opening": "R's columns made from the file, its batching and opening"}[name]
            print(f"  {name:16s} {full['phase'][name] / MB:>10,.0f} MB = that + {(full['phase'][name] - after) / MB:>9,.0f}"
                  f" MB: {what}")
        print(f"  witness          {full['phase']['witness'] / MB:>10,.0f} MB; commitment {full['phase']['commitment'] / MB:,.0f}"
              f" MB (the cells going as the columns come)")
        if blocks and 1024 in blocks:
            blk, rest, all_ = blocks[1024]
            share = blk["request_used"] / int(all_["request_used"])
            rshare = blk["r_used"] / int(all_["r_used"])
            ds = description_sizes()
            vd = ds["V"] * ds["d"]
            print(f"  the embedding and the head, untied: {vd:,d} elements each, {2 * vd:,d} of R's "
                  f"{rest['r_used']:,d} outside the blocks (derived from the description)")
            print(f"  one block of 32 at 1,024 positions (laid out with 1 and 2 blocks, derived): "
                  f"{blk['request_used']:,d} of the request's {int(all_['request_used']):,d} cells ({share:.2%}); "
                  f"outside the blocks {rest['request_used']:,d} ({rest['request_used'] / int(all_['request_used']):.2%}); "
                  f"R: {blk['r_used']:,d} a block ({rshare:.2%}), {rest['r_used']:,d} outside ({rest['r_used'] / int(all_['r_used']):.2%})")
            col = int(cz["request_columns_bytes"])
            print(f"  the request's columns, {col / MB:,.0f} MB: {share * col / MB:,.0f} MB a block and "
                  f"{rest['request_used'] / int(all_['request_used']) * col / MB:,.0f} MB outside the blocks, if their "
                  f"bytes follow the cells (assumed)")
            fixed = int(cz["r_cells_bytes"]) + int(cz["counts_bytes"]) + tables
            print(f"  what does not depend on the number of blocks a phase holds: R's cells "
                  f"{int(cz['r_cells_bytes']) / MB:,.0f} MB, held from the commitment to the end (R covers every "
                  f"weight), the counts {int(cz['counts_bytes']) / MB:,.0f} MB and the tables of places "
                  f"{tables / MB:,.0f} MB: {fixed / MB:,.0f} MB in every phase after the witness; at R's opening also "
                  f"R's columns, {r_cols / MB:,.0f} MB, and its batching, {(full['phase']['R_opening'] - after - r_cols) / MB:,.0f} MB: "
                  f"{(fixed + full['phase']['R_opening'] - after) / MB:,.0f} MB at that phase; a lookup argument's "
                  f"tree and inputs at the piece of 2^{FULL_PIECE}, {(full['phase']['arguments'] - after) / MB:,.0f} MB, "
                  f"which follow the piece and not the blocks")
    hours = (MACHINE[1] - MACHINE[0]).total_seconds() / 3600
    print(f"\n== 12. The rented machine: created {MACHINE[0]:%d %b %Y %H:%M:%S}, deleted {MACHINE[1]:%d %b %Y %H:%M:%S} "
          f"UTC (asserted: the times of the commands that made and deleted it): {hours:.2f} hours (derived); it had {MACHINE_CARDS} NVIDIA "
          f"L40 cards, unused: 0 GPU-hours of work, {MACHINE_CARDS * hours:.1f} if the rented cards are counted (derived)")
    return 0


def main(argv):
    paths = argv[1:] or [DEFAULT_RECORD]
    for p in paths:
        if not os.path.exists(p):
            fail(f"no file {p}")
    return report(paths)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
