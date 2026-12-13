#!/usr/bin/env python3
"""Milestone M32, before the rental: what each model's request of 512 + 512 tokens holds on the card and on the
host at a piece of 2^28, and the GPU-hours of the run of scripts/m32-gpu.sh on one H200, projected.

Run: python3 -I model/m32_plan.py [RECORD]       RECORD: default research/runs/M32-h200.md
     python3 -I model/m32_plan.py --again         the same run again with M33's program (4. below)
     python3 -I model/m32_plan.py --gpt2          GPT-2 124M's part of it alone (5. below)
     python3 -I model/m32_plan.py --m34           M34's run as the maintainer chose it (6. below)

1. The card. The census of `tensor model-memory` (crates/tensor-host/src/memory.rs, milestone M32): the bytes of the
   card engine's buffers at each phase of a request's proof, from the request's witness made on the laptop and the
   rules of the engine (crates/tensor-card/src/engine.rs, the card's layout, `tensor card-prove`'s default). Its lines
   are the record's section `## Before the run: the census of the card's memory, on the laptop`, one part a model
   (`### NAME`). The census is held to what was measured: at 16 + 16 tokens to the engine's own count of its buffers
   in `tensor card-prove` on the laptop (`bufs_peak_MB`), model by model; at 512 + 512 tokens, for GPT-2 124M, to the
   high mark of the card's pool that the H200 of research/runs/M27-h200.md measured (`card_peak_MB`). Set against
   that H200's memory as nvidia-smi gave it. What the pool does not hold (CUDA's context, the buffers the card's table
   makes itself) is not in the census: the margin is what is left for them.
2. The host. A request's peak on the host, from GPT-2 124M's measured on that H200 (`peak_rss_MB`): the witness's
   cells and the products' outputs as words of 8 bytes, `R`'s values laid out unless they are read from the mapped
   weights file (above 2^30 bytes, as Llama 3.2 1B's), the weights file, the saved commitment of `R` read back where
   `R` is committed before the request (scripts/m32-gpu.sh: all but the first GPT-2 124M), and the rest. The rest is
   GPT-2 124M's measured peak less the parts above; for another model it is taken the same (the lower figure) or
   grown with the cells (the upper). Set against that machine's memory (its line CPUS, memory_kib).
3. The GPU-hours. The steps of scripts/m32-gpu.sh, in its order. A step that M27's run on the H200 made is timed from
   its record (its lines `== TIME step`, the serving run's lines `SUMMARY`); a proof of another model is that time
   scaled by the census's cells (the full request) or by the lookup arguments (SP1's proof); a step M27 did not make
   is named with its assumption (ASSUMED below). Projected throughout: a rented machine's times differ from one machine
   to the next, and nothing here was run on the machine the run will rent.

4. The same run again, with the program M33 recorded (research/runs/M33-fix.md), projected from M32's own run: each part
   as long as research/runs/M32-h200.md timed it (its lines `== TIME title`, its machine's line MACHINE), without
   M27's build, which is not made again, and with GPT-2 124M's try in 32-bit floats made as the benchmark serves (its
   pinned image of vLLM and its four flags), where M32's stopped before any reply was timed (AGAIN_ASSUMED below).
   M33's program adds three searches of a few hundredths of a second to a proof on the laptop's CPU (M33's record):
   not counted.
5. GPT-2 124M's run alone with that program (milestone M34, scripts/m34-gpu.sh): the machine's part and GPT-2 124M's
   part of 4., and a run that stops at GPT-2 124M's card check, as long as M32's run took from its machine's making to
   the end of that check, then M32's release. The machine's part is M32's, whose uploads held the inputs of the two
   other models.
6. M34's run as the maintainer chose it on 13 Dec 2026, scripts/m34-gpu.sh's defaults: GPT-2 124M's proof by
   scripts/m20-gpu.sh with the card's check on GPT-2's tests alone (--check gpt2), GPT-2 124M's files fetched without
   vLLM 0.11.0, and GPT-2 124M served in 32-bit floats the benchmark's way; nothing served in bfloat16, no R or
   request of 16 + 16 tokens apart, no inputs sent. Each part as long as M32's run took for it, but for three. The
   machine's part is M32's less its upload of the inputs (M34_ASSUMED). The check is M32's build of this commit's
   tests (its check's wall clock less its tests' time) and then GPT-2's tests as long as they took in the check of
   M27's build on the same machine, which ran GPT-2's tests alone: ASSUMED to hold for this commit, whose tests of
   GPT-2 changed in form only since M27 (generic types, the model's description passed in) while its prover gained
   M33's proofs of work. The serving in 32-bit floats is as in 4. GPT-2 124M's files take M32's whole serving's
   set-up, which installed vLLM 0.11.0 besides: a higher figure than the files alone.

Grades (README.md): the census's lines and M27's are measured; every sum, ratio, margin and peak here derived; the
GPU-hours projected, on the assumptions named. No security claim. Gemma 3 270M is Google's model, released under the
Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama 3.2 1B is Meta's model, released under Meta's Llama 3.2
Community License Agreement; whoever runs scripts/m10-setup.sh or scripts/m30-setup.sh is bound by them.
"""
import datetime
import importlib.util
import os
import re
import shlex
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M32-h200.md")
M27 = os.path.join(ROOT, "research", "runs", "M27-h200.md")
SECTION = "## Before the run: the census of the card's memory, on the laptop"
MODELS = (("gpt2", "GPT-2 124M"), ("gemma3", "Gemma 3 270M"), ("llama3", "Llama 3.2 1B"))
MB = 1e6

# Assumptions of the projection, each named where it is used (none is measured on the machine the run will rent).
ASSUMED = {
    "boot_s": 90,             # the machine made, reachable and checked, before the uploads
    "upload_MB_s": 5.0,       # the uploads' rate from the laptop on 8 streams: a bundle of about 152 MB took 24 to 36 s
                              # (4.2 to 6.3 MB/s) on the earlier rentals of this card
    "release_s": 116,         # the results copied and the machine deleted: M27's, from its last step to its release
    "cpu_factor": 1.5,        # the machine's 15 CPUs over the laptop's 14, for `tensor model-root` and the CPU prover
    "gpt2_16_cpu_s": 51,      # GPT-2 124M's 16 + 16 tokens by the CPU prover on the laptop (50.9 s, 12 Dec 2026)
    "card_16_s": {"gpt2": 30, "gemma3": 60, "llama3": 120},
                              # a request of 16 + 16 tokens with the card's passes: under the laptop's CPU prover's
                              # 49, 95 and 213 s (12 Dec 2026), which the card's passes make shorter
    "check_factor": 1.5,      # the card's check of this commit over M27's: it holds the synthetic models of the three
                              # templates and R read from the mapped file, where M27's held GPT-2's template alone; on
                              # the laptop's host table the five tests took 403.5 s, M27's two 308.7 s (12 Dec 2026)
    "serving_factor": {"gpt2-float32": 2.0, "llama3": 3.0},
                              # a model's serving over GPT-2 124M's in bfloat16 on the same card, where none was
                              # measured; Gemma 3 270M's is M12's (SERVING_RATIO below)
    "sp1_factor": {"gemma3": 1.5, "llama3": 2.0},
                              # SP1's proof of another model's request over GPT-2 124M's
}
# The upload: the two bundles (about M27's, 152,084,480 bytes each, research/runs/M27-h200.md), the integer weights
# files of Gemma 3 270M and Llama 3.2 1B (the census's file_bytes), the files vLLM loads (the weights: Gemma 3 270M's
# 536,223,056 bytes, research/runs/M10-exit-test.md; Llama 3.2 1B's 2,471,645,608, scripts/m30-setup.sh; their
# tokenizers about 0.05 GB together), and the laptop's six files of 16 + 16 tokens (about 0.02 GB).
UPLOAD_OTHER_BYTES = 2 * 152_084_480 + 536_223_056 + 2_471_645_608 + 50_000_000 + 20_000_000
# The laptop's `tensor model-root` of each model (commit_s, saved_bytes): research/runs/M30-llama3.md for GPT-2 124M and
# Llama 3.2 1B, research/runs/M29-gemma3.md for Gemma 3 270M.
ROOTS = {"gpt2": ("M30-llama3.md", 128057104), "gemma3": ("M29-gemma3.md", 273120524),
         "llama3": ("M30-llama3.md", 1239057356)}
# The run again with M33's program (4. above): what M32's run did not measure.
AGAIN_ASSUMED = {
    "float32_setup": 1.0,     # the benchmark's pinned image of vLLM set up beside M32's: M32's serving's set-up, times this
    "float32_factor": 2.0,    # GPT-2 124M served in 32-bit floats, at M32's two levels, over M32's serving in bfloat16
                              # on the same card: ASSUMED["serving_factor"]["gpt2-float32"], as before M32
}
# M34's run as the maintainer chose it (6. above): what M32's record does not hold.
M34_ASSUMED = {
    "inputs_upload_s": 945.0,   # M32's inputs, 4,738,519,040 bytes, uploaded in 945 s on 32 streams (the laptop's
                                # helper of the rental, its log not kept in the repository, D-014): M34 sends none
}
# GPT-2's tests of the card's check (scripts/m20-gpu.sh --check gpt2): the two of tests/engine.rs and the one of
# tests/relations.rs, the tests that the check of M27's build ran in M32's run.
M34_GPT2_TESTS = ("the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16",
                  "the_tables_passes_give_the_cpus_proof_on_the_synthetic_models",
                  "every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms")
# Where each part of M32's run begins: the first line `== TIME TITLE` of its record whose title starts so.
AGAIN_MARKS = (("gpt2", "GPT-2 124M, this commit's build"),
               ("gpt2-checking", "the card's check: its passes against the CPU prover"),
               ("gpt2-check", "the full request at a piece of 2^28"),
               ("gpt2-root", "GPT-2 124M: R committed by tensor model-root"),
               ("gpt2-m27", "GPT-2 124M, M27's build"),
               ("setup", "the serving's set-up"), ("gpt2-float32", "gpt2-float32 served"),
               ("gpt2-bfloat16", "gpt2-bfloat16 served"), ("gemma3", "gemma3: the files"),
               ("gemma3-served", "gemma3 served"), ("llama3", "llama3: the files"),
               ("llama3-served", "llama3 served"), ("end", "the end"))
# Gemma 3 270M's serving over GPT-2 124M's at 512 + 512 tokens, both in bfloat16 with vLLM 0.11.0, on M12's third
# machine, an L40S (research/runs/M12-full-requests.md, its sections 13 and 14): the sum of the two levels' mean walls.
SERVING_RATIO = ("M12-full-requests.md", "### 13. The serving run of GPT-2 124M on the same machine",
                 "### 14. The serving run of Gemma 3 270M on the same machine")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M20 = load("m20_card")


def census(path):
    """{model: {T: {"phase": {name: bytes}, "census": fields, "peak": fields}, "bufs": {T: MB}}} from the section."""
    out, where, inside = {}, None, False
    names = {title: key for key, title in MODELS}
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("## "):
                inside = line == SECTION
                where = None
                continue
            if not inside:
                continue
            if line.startswith("### "):
                where = names.get(line[4:].strip())
                if where is None:
                    sys.exit(f"{path}: the part '{line}' names none of {', '.join(names)}")
                out[where] = {"by_t": {}, "bufs": {}}
                continue
            if where is None or not line.startswith("RESULT "):
                continue
            x = M20.fields(line)
            m = out[where]
            if x["what"] == "card_prove":
                m["bufs"][int(x["T"])] = int(x["bufs_peak_MB"])
                continue
            if not x["what"].startswith("memory_"):
                continue
            t = m["by_t"].setdefault(int(x["T"]), {"phase": {}, "census": None, "peak": None, "piece": int(x["piece"])})
            if x["what"] == "memory_phase":
                t["phase"][x["phase"]] = int(x["bytes"])
            elif x["what"] == "memory_census":
                t["census"] = x
            elif x["what"] == "memory_peak":
                t["peak"] = x
    if not inside and not out:
        sys.exit(f"{path}: no section '{SECTION}'")
    return out


def m27():
    """What research/runs/M27-h200.md measured: the card's line, the machine, its steps' times, the serving."""
    rec = M20.parse(M27)
    card = rec["card"]
    prove = M20.one(M27, card["lines"], "card_prove")
    sp1 = M20.one(M27, card["lines"], "card_sp1_prove")
    total_mib = int(card["smi"]["memory.total [MiB]"].split()[0])
    steps, serving, done, level = [], {}, None, None
    with open(M27, encoding="utf-8") as f:
        for line in f:
            m = re.match(r"^== (\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ) (.+)$", line)
            if m:
                steps.append((stamp(m.group(1)), m.group(2).strip()))
            m = re.match(r"^M20 GPU DONE \((\S+)\)", line)
            if m:
                done = stamp(m.group(1))
            m = re.match(r"^=== max_num_seqs (\d+),", line)
            if m:
                level = int(m.group(1))
            m = re.match(r"^SUMMARY full-load n=(\d+) max_num_seqs=(\d+) runs=(\d+) requests=(\d+) mean_wall_s=([\d.]+)",
                         line)
            if m:
                n, seqs, runs, requests = (int(m.group(i)) for i in range(1, 5))
                wall = float(m.group(5))
                # a warm-up of one wave of max_num_seqs requests, then the timed runs (scripts/serve-gpt2.py)
                serving.setdefault("parts", {})[(seqs, n)] = wall * seqs / requests + runs * wall
            m = re.match(r"^SUMMARY single n=(\d+) runs=(\d+) mean_wall_s=([\d.]+)", line)
            if m:
                key = (level, int(m.group(1)))
                serving["parts"][key] = serving["parts"].get(key, 0) + int(m.group(2)) * float(m.group(3))
            m = re.match(r"^(start|setup done|ALL DONE) (\d{4}-\S+Z)$", line.strip())
            if m:
                serving.setdefault(m.group(1), []).append(stamp(m.group(2)))
    if done is None or len(steps) < 9:
        sys.exit(f"{M27}: not the steps of a whole run")
    took = {}
    for (t, name), nxt in zip(steps, [s[0] for s in steps[1:]] + [done]):
        took[name.split(":")[0].split(",")[0]] = (nxt - t).total_seconds()
    machine = M20.machines(M27)
    return {"prove": prove, "sp1": sp1, "total_bytes": total_mib * 1024 * 1024,
            "card_bytes": int(prove["card_memory_MB"]) * MB, "host_bytes":
            int(card["cpus"]["memory_kib"]) * 1024, "took": took, "steps": steps, "done": done,
            "serving": serving, "machine": machine}


def stamp(text):
    return datetime.datetime.strptime(text, "%Y-%m-%dT%H:%M:%SZ")


def roots():
    """{model: (commit_s, saved_bytes)} of the laptop's `tensor model-root` lines in the records of ROOTS."""
    out = {}
    for key, (name, file_bytes) in ROOTS.items():
        path = os.path.join(ROOT, "research", "runs", name)
        with open(path, encoding="utf-8") as f:
            got = [M20.fields(line) for line in f if line.startswith("RESULT model_root ")]
        got = [x for x in got if int(x["file_bytes"]) == file_bytes]
        if not got:
            sys.exit(f"{path}: no line model_root of a file of {file_bytes} bytes")
        out[key] = (float(got[-1]["commit_s"]), int(got[-1]["saved_bytes"]))
    return out


def serving_ratio():
    """Gemma 3 270M's serving over GPT-2 124M's at 512 + 512 tokens on M12's third machine, from SERVING_RATIO."""
    name, first, second = SERVING_RATIO
    path = os.path.join(ROOT, "research", "runs", name)
    walls, where = {first: [], second: []}, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("#"):
                where = line if line in walls else None
                continue
            m = re.match(r"^SUMMARY full-load n=512 max_num_seqs=(\d+) .*mean_wall_s=([\d.]+)", line)
            if where and m:
                walls[where].append((int(m.group(1)), float(m.group(2))))
    if sorted(n for n, _ in walls[first]) != [256, 1024] or sorted(n for n, _ in walls[second]) != [256, 1024]:
        sys.exit(f"{path}: not the two levels of serving at 512 + 512 tokens in its sections 13 and 14")
    return sum(w for _, w in walls[second]) / sum(w for _, w in walls[first])


def at(m, model, t):
    try:
        return m[model]["by_t"][t]
    except KeyError:
        sys.exit(f"the census has no request of {t} tokens of {model}")


def checks(c, base):
    """The census held to what was measured; it stops the script if it is not."""
    for key, title in MODELS:
        if key not in c:
            continue
        small = at(c, key, 32)
        peak = int(small["peak"]["bytes"])
        bufs = c[key]["bufs"].get(32)
        if bufs is None or abs(peak / MB - bufs) > 1:
            sys.exit(f"{title}: the census's peak at 16 + 16 tokens, {peak / MB:.0f} MB, is not card-prove's count "
                     f"{bufs} MB")
        print(f"{title}, 16 + 16 tokens at a piece of 2^{small['piece']}: the census {peak / MB:,.0f} MB, the engine's "
              f"own count in tensor card-prove {bufs:,} MB (both measured on the laptop)")
    gpt2 = int(at(c, "gpt2", 1024)["peak"]["bytes"])
    measured = int(base["prove"]["card_peak_MB"])
    if abs(gpt2 / MB - measured) > 1:
        sys.exit(f"GPT-2 124M: the census's peak at 512 + 512 tokens, {gpt2 / MB:.0f} MB, is not the H200's "
                 f"card_peak_MB {measured}")
    print(f"GPT-2 124M, 512 + 512 tokens at a piece of 2^28: the census {gpt2 / MB:,.1f} MB, the H200's pool "
          f"{measured:,} MB (research/runs/M27-h200.md, measured)")


def card(c, base):
    """Each model's card peak (derived from the census) and what is left of the H200's memory."""
    rows = {}
    for key, title in MODELS:
        if key not in c:
            continue
        x = at(c, key, 1024)
        peak = int(x["peak"]["bytes"])
        rows[key] = {"peak": peak, "phase": x["peak"]["phase"], "left": base["card_bytes"] - peak,
                     "census": x["census"]}
    return rows


def host(c, base, saved, saved_bytes):
    """Each model's host peak, lower and upper (derived), on the calibration of GPT-2 124M's measured peak."""
    def parts(x, with_saved):
        cz = x["census"]
        words = 8 * (int(cz["cells_elements"]) + int(cz["outputs_elements"]))
        laid = 0 if cz["R_values"] == "file" else 8 * int(cz["r_columns"]) << int(cz["r_h"])
        return words, laid, int(cz["file_bytes"]), saved_bytes if with_saved else 0
    g = at(c, "gpt2", 1024)
    gw, gl, gf, gs = parts(g, False)            # M27's request committed R itself: no saved R read back
    measured = float(base["prove"]["peak_rss_MB"]) * MB
    rest = measured - (gw + gl + gf + gs)
    rows = {}
    for key, title in MODELS:
        if key not in c:
            continue
        x = at(c, key, 1024)
        w, laid, f, s = parts(x, saved[key])
        grow = int(x["census"]["cells_elements"]) / int(g["census"]["cells_elements"])
        lower = w + laid + f + s + rest
        rows[key] = {"words": w, "laid": laid, "file": f, "saved": s, "lower": lower, "upper": lower + rest * (grow - 1),
                     "grow": grow, "rest": rest}
    return rows


def gpu_hours(c, base, laptop_roots, ratio):
    """[(model, step, seconds, whence)] of scripts/m32-gpu.sh in its order (projected), and a stop at the card's check."""
    a, took, s = ASSUMED, base["took"], base["serving"]
    full = took["the full request at a piece of 2^28"]
    sp1 = took["SP1's compressed proof of the whole request's verifier"] + took["SP1's verifier on this machine's CPU"]
    check = took["the card's check"]
    m20 = (base["done"] - base["steps"][0][0]).total_seconds()
    setup = (s["setup done"][0] - s["start"][0]).total_seconds()        # the serving's venv and GPT-2 124M's files
    # M27 served requests of 16, 64 and 512 tokens at each level; M32 serves 512 + 512 alone: the engine's start at a
    # level is what M27's serving took beyond its parts, and a level of M32 is that start and the part of 512 tokens
    whole = (s["ALL DONE"][0] - s["start"][1]).total_seconds()
    parts = s["parts"]
    levels = sorted({seqs for seqs, _ in parts})
    start = (whole - sum(parts.values())) / len(levels)
    served = sum(start + parts[(seqs, 512)] for seqs in levels)       # GPT-2 124M at 512 + 512, both levels
    cells = {k: int(at(c, k, 1024)["census"]["cells_elements"]) for k, _ in MODELS}
    up = UPLOAD_OTHER_BYTES + sum(int(at(c, k, 1024)["census"]["file_bytes"]) for k in ("gemma3", "llama3"))
    factor = dict(a["serving_factor"], gemma3=ratio)
    root = {k: v[0] * a["cpu_factor"] for k, v in laptop_roots.items()}

    steps = [("machine", "made and checked", a["boot_s"], "ASSUMED boot_s"),
             ("machine", "the uploads", up / MB / a["upload_MB_s"],
              f"{up / 1e9:.2f} GB at {a['upload_MB_s']} MB/s, ASSUMED upload_MB_s"),
             ("gpt2", "scripts/m20-gpu.sh, this commit's build", m20 + check * (a["check_factor"] - 1),
              f"M27's run, {m20 / 60:.1f} min, its check of {check / 60:.1f} min times ASSUMED check_factor"),
             ("gpt2", "R by tensor model-root", root["gpt2"], "the laptop's, times ASSUMED cpu_factor"),
             ("gpt2", "16 + 16 tokens, the CPU prover and the card's passes",
              a["gpt2_16_cpu_s"] * a["cpu_factor"] + a["card_16_s"]["gpt2"], "ASSUMED gpt2_16_cpu_s, card_16_s"),
             ("gpt2-m27", "scripts/m20-gpu.sh, M27's build", m20, "M27's run, its set-up and control made again"),
             ("machine", "the serving's set-up", setup, "M27's"),
             ("gpt2", "served in float32", served * factor["gpt2-float32"],
              f"M27's serving in bfloat16, {served / 60:.1f} min, times ASSUMED {factor['gpt2-float32']}"),
             ("gpt2", "served in bfloat16", served,
              f"M27's serving at 512 + 512 tokens, both levels, each with the engine's start ({start:.0f} s)")]
    for key in ("gemma3", "llama3"):
        grow = cells[key] / cells["gpt2"]
        steps += [(key, "R by tensor model-root", root[key], "the laptop's, times ASSUMED cpu_factor"),
                  (key, "16 + 16 tokens, the card's passes", a["card_16_s"][key], "ASSUMED card_16_s"),
                  (key, "the full request", full * grow,
                   f"M27's, {full:.0f} s with R's commitment, times the census's cells, {grow:.3f}"),
                  (key, "SP1's compressed proof and its verifier", sp1 * a["sp1_factor"][key],
                   f"M27's, {sp1:.0f} s, times ASSUMED sp1_factor {a['sp1_factor'][key]}"),
                  (key, "served in bfloat16", served * factor[key],
                   f"M27's GPT-2 124M, times {factor[key]:.3f}" + (" (M12's third machine)" if key == "gemma3"
                                                                   else ", ASSUMED"))]
    steps.append(("machine", "the results copied, the machine deleted", a["release_s"], "ASSUMED release_s, M27's"))
    first = base["steps"][0][0]
    to_check = next(t for t, name in base["steps"] if name.startswith("the full request")) - first
    stop = steps[0][2] + steps[1][2] + to_check.total_seconds() + check * (a["check_factor"] - 1) + a["release_s"]
    return steps, stop


def m32_marks(path):
    """({part: when it began}, (created, released)) of the run of research/runs/M32-h200.md and of its machine."""
    marks, machine = {}, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            m = re.match(r"^== (\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ) (.+)$", line)
            if m:
                for part, title in AGAIN_MARKS:
                    if part not in marks and m.group(2).startswith(title):
                        marks[part] = stamp(m.group(1))
            if line.startswith("MACHINE ") and line.rstrip().endswith(" run=m32-h200"):
                kv = dict(x.split("=", 1) for x in shlex.split(line)[1:])
                machine = (stamp(kv["created"]), stamp(kv["released"]))
    missing = [part for part, _ in AGAIN_MARKS if part not in marks]
    if missing or machine is None:
        sys.exit(f"{path}: not M32's run: no line of {', '.join(missing) or 'its machine'}")
    times = [machine[0]] + [marks[part] for part, _ in AGAIN_MARKS] + [machine[1]]
    if times != sorted(times):
        sys.exit(f"{path}: the parts of M32's run are not in their order")
    return marks, machine


def again(path):
    """[(model, step, seconds, whence)] of the run again with M33's program, projected from M32's run, in its order;
    and what M32 ran that is not made again, [(step, seconds)]."""
    marks, (created, released) = m32_marks(path)
    a = AGAIN_ASSUMED

    def took(p, q):
        return (marks[q] - marks[p]).total_seconds()

    setup, bf16 = took("setup", "gpt2-float32"), took("gpt2-bfloat16", "gemma3")
    steps = [("machine", "made and checked, the uploads, the inputs", (marks["gpt2"] - created).total_seconds(), "M32's"),
             ("gpt2", "scripts/m20-gpu.sh with the program to prove, R, 16 + 16 tokens", took("gpt2", "gpt2-m27"),
              "M32's"),
             ("machine", "the serving's set-up", setup, "M32's"),
             ("gpt2", "the benchmark's image of vLLM set up", setup * a["float32_setup"],
              f"M32's set-up, times ASSUMED float32_setup {a['float32_setup']}"),
             ("gpt2", "served in float32 with the benchmark's four flags", bf16 * a["float32_factor"],
              f"M32's serving in bfloat16, {bf16 / 60:.1f} min, times ASSUMED float32_factor {a['float32_factor']}"),
             ("gpt2", "served in bfloat16", bf16, "M32's"),
             ("gemma3", "R, 16 + 16 tokens, the full request, SP1's proof and its verifier", took("gemma3", "gemma3-served"),
              "M32's"),
             ("gemma3", "served in bfloat16", took("gemma3-served", "llama3"), "M32's"),
             ("llama3", "R, 16 + 16 tokens, the full request, SP1's proof and its verifier", took("llama3", "llama3-served"),
              "M32's"),
             ("llama3", "served in bfloat16", took("llama3-served", "end"), "M32's"),
             ("machine", "the results copied, the machine deleted", (released - marks["end"]).total_seconds(), "M32's")]
    dropped = [("M27's build, scripts/m20-gpu.sh at commit a7ec9be", took("gpt2-m27", "setup")),
               ("GPT-2 124M's try in float32 with vLLM 0.11.0, stopped before any reply", took("gpt2-float32", "gpt2-bfloat16"))]
    return steps, dropped


def gpt2_alone(path):
    """GPT-2 124M's run alone with M33's program (5. above): [(model, step, seconds, whence)], the machine's part and
    GPT-2 124M's of the run again, in its order; and the seconds of such a run stopped at GPT-2 124M's card check (the
    check ends where the full request begins), with M32's release after it."""
    steps, _ = again(path)
    kept = [s for s in steps if s[0] in ("machine", "gpt2")]
    marks, (created, released) = m32_marks(path)
    stop = (marks["gpt2-check"] - created).total_seconds() + (released - marks["end"]).total_seconds()
    return kept, stop


def m32_checks(path):
    """{stamp: (wall seconds, the tests' seconds, the tests passed)} of each card check of M32's run that passed: its
    line CHECK, the sum of the `finished in` of its test binaries (which cargo runs one after another), and the names
    of its tests that passed. The record gives each check's lines twice, in its timeline without the tests' output and
    in its log with it: the copy with the tests' results is read."""
    checks, stamp, block = {}, None, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            m = re.match(r"^== (\S+) (.*)$", line)
            if m:
                block = None
                if m.group(2).startswith("the card's check: its passes against the CPU prover"):
                    stamp, block = m.group(1), ([], [])
                continue
            if block is None:
                continue
            m = re.match(r"^test result: ok\. \d+ passed; .*finished in ([\d.]+)s$", line)
            if m:
                block[0].append(float(m.group(1)))
            m = re.match(r"^test (\S+) \.\.\. ok$", line)
            if m:
                block[1].append(m.group(1))
            m = re.match(r"^CHECK exit=0 wall_s=(\d+)", line)
            if m:
                if block[0]:
                    checks[stamp] = (float(m.group(1)), sum(block[0]), tuple(block[1]))
                block = None
    return checks


def m34_check(path):
    """((wall, tests) of the check of this commit's build, (wall, tests, passed) of the check of M27's build) in M32's
    run: the first after the line where GPT-2 124M's part began and the first after the line where M27's build began."""
    marks, _ = m32_marks(path)
    checks = m32_checks(path)

    def after(mark):
        later = sorted(s for s in checks if stamp(s) >= marks[mark])
        if not later:
            sys.exit(f"{path}: no card check of M32's run that passed with its tests' results after {mark}")
        return checks[later[0]]

    main, m27 = after("gpt2"), after("gpt2-m27")
    if sorted(m27[2]) != sorted(M34_GPT2_TESTS):
        sys.exit(f"{path}: the check of M27's build did not run GPT-2's tests alone: {', '.join(m27[2]) or 'none'}")
    return main, m27


def m34(path):
    """[(model, step, seconds, whence)] of M34's run as chosen (6. above), in its order; the seconds of such a run
    stopped at the end of GPT-2 124M's card check, with M32's release after it; and what scripts/m34-gpu.sh's options
    would add, [(option, seconds)]."""
    marks, (created, released) = m32_marks(path)
    a, aa = M34_ASSUMED, AGAIN_ASSUMED

    def took(p, q):
        return (marks[q] - marks[p]).total_seconds()

    (wall, tests, _), (_, gpt2_tests, _) = m34_check(path)
    check = (wall - tests) + gpt2_tests
    setup, bf16 = took("setup", "gpt2-float32"), took("gpt2-bfloat16", "gemma3")
    machine = (marks["gpt2"] - created).total_seconds() - a["inputs_upload_s"]
    steps = [("machine", "made and checked, the bundle's upload", machine,
              f"M32's, less its inputs' upload, ASSUMED inputs_upload_s {a['inputs_upload_s']:.0f} s"),
             ("gpt2", "the card's code, SP1's set-up and the control, the build", took("gpt2", "gpt2-checking"),
              "M32's"),
             ("gpt2", "the card's check on GPT-2's tests alone", check,
              f"M32's check of {wall:.0f} s less its tests' {tests:.2f} s, then GPT-2's tests as long as in the check "
              f"of M27's build on that machine, {gpt2_tests:.2f} s, ASSUMED for this commit"),
             ("gpt2", "the full request, SP1's compressed proof, SP1's verifier", took("gpt2-check", "gpt2-root"),
              "M32's"),
             ("gpt2", "GPT-2 124M's files", setup, "M32's serving's set-up, which installed vLLM 0.11.0 besides"),
             ("gpt2", "the benchmark's image of vLLM set up", setup * aa["float32_setup"],
              f"M32's set-up, times ASSUMED float32_setup {aa['float32_setup']}"),
             ("gpt2", "served in float32 the benchmark's way", bf16 * aa["float32_factor"],
              f"M32's serving in bfloat16, {bf16 / 60:.1f} min, times ASSUMED float32_factor {aa['float32_factor']}"),
             ("machine", "the results copied, the machine deleted", (released - marks["end"]).total_seconds(), "M32's")]
    stop = machine + took("gpt2", "gpt2-checking") + check + (released - marks["end"]).total_seconds()
    options = [("--serve bfloat16,float32", bf16), ("--check all", wall - check),
               ("--extra", took("gpt2-root", "gpt2-m27"))]
    return steps, stop, options


def main_m34(path):
    steps, stop, options = m34(path)
    print(f"== The GPU-hours of M34's run as the maintainer chose it, on one H200 (scripts/m34-gpu.sh's defaults; "
          f"projected from M32's own run, {os.path.relpath(path, ROOT)})")
    total, per = 0.0, {}
    for key, name, sec, why in steps:
        total += sec
        per[key] = per.get(key, 0) + sec
        print(f"{sec / 60:7.1f} min  {key}: {name}  ({why})")
    print(f"\nTOTAL {total / 3600:.2f} GPU-hours ({total / 60:.0f} min), projected; by part: " +
          ", ".join(f"{k} {v / 3600:.2f}" for k, v in per.items()))
    print(f"A STOP at GPT-2 124M's card check: {stop / 3600:.2f} GPU-hours ({stop / 60:.0f} min), projected")
    print("each option of scripts/m34-gpu.sh would add: " +
          "; ".join(f"{o} {sec / 60:.1f} min" for o, sec in options))
    return 0


def main_gpt2(path):
    steps, stop = gpt2_alone(path)
    print(f"== The GPU-hours of GPT-2 124M's run alone with M33's program, on one H200 (projected from M32's own run, "
          f"{os.path.relpath(path, ROOT)}: the machine's part and GPT-2 124M's of the run again)")
    total, per = 0.0, {}
    for key, name, sec, why in steps:
        total += sec
        per[key] = per.get(key, 0) + sec
        print(f"{sec / 60:7.1f} min  {key}: {name}  ({why})")
    print(f"\nTOTAL {total / 3600:.2f} GPU-hours ({total / 60:.0f} min), projected; by part: " +
          ", ".join(f"{k} {v / 3600:.2f}" for k, v in per.items()))
    print(f"A STOP at GPT-2 124M's card check: {stop / 3600:.2f} GPU-hours ({stop / 60:.0f} min), projected (M32's run "
          f"from its machine's making to the end of that check, then its release)")
    return 0


def main_again(path):
    steps, dropped = again(path)
    print(f"== The GPU-hours of M32's run again with M33's program, on one H200 (projected from M32's own run, "
          f"{os.path.relpath(path, ROOT)})")
    total, per = 0.0, {}
    for key, name, sec, why in steps:
        total += sec
        per[key] = per.get(key, 0) + sec
        print(f"{sec / 60:7.1f} min  {key}: {name}  ({why})")
    print("not made again: " + "; ".join(f"{name}, {sec / 60:.1f} min" for name, sec in dropped))
    print(f"\nTOTAL {total / 3600:.2f} GPU-hours ({total / 60:.0f} min), projected; by part: " +
          ", ".join(f"{k} {v / 3600:.2f}" for k, v in per.items()))
    return 0


def main(argv):
    if "--again" in argv:
        rest = [a for a in argv[1:] if a != "--again"]
        return main_again(rest[0] if rest else RECORD)
    if "--gpt2" in argv:
        rest = [a for a in argv[1:] if a != "--gpt2"]
        return main_gpt2(rest[0] if rest else RECORD)
    if "--m34" in argv:
        rest = [a for a in argv[1:] if a != "--m34"]
        return main_m34(rest[0] if rest else RECORD)
    path = argv[1] if len(argv) > 1 else RECORD
    c = census(path)
    base = m27()
    print("== The census held to what was measured")
    checks(c, base)
    print(f"\n== The card at 512 + 512 tokens, a piece of 2^28: the engine's buffers at their peak (derived from the "
          f"census), against the H200's memory as its program saw it, {base['card_bytes'] / MB:,.0f} MB (card_memory_MB; "
          f"nvidia-smi gave {base['total_bytes'] / 2**20:,.0f} MiB, {base['total_bytes'] / MB:,.0f} MB)")
    rows = card(c, base)
    for key, title in MODELS:
        if key in rows:
            r = rows[key]
            cz = r["census"]
            print(f"{title:13s} {r['peak'] / MB:>9,.0f} MB at the phase {r['phase']:15s} {r['peak'] / base['card_bytes']:6.1%} "
                  f"of the card; left {r['left'] / MB:>8,.0f} MB; the request's columns {cz['request_columns']} "
                  f"({cz['request_columns_narrow']} of 4-byte words), R's {cz['r_columns']}, R's values from the "
                  f"{cz['R_values']}")
    fits = all(r["left"] > 0 for r in rows.values())
    print(f"\n== The host at 512 + 512 tokens (derived; the rest calibrated on GPT-2 124M's {base['prove']['peak_rss_MB']} "
          f"MB measured on the H200), against its {base['host_bytes'] / 2**30:,.1f} GiB ({base['host_bytes'] / MB:,.0f} MB)")
    saved = {"gpt2": False, "gemma3": True, "llama3": True}      # R committed before the request (scripts/m32-gpu.sh)
    laptop_roots = roots()
    saved_bytes = {v[1] for v in laptop_roots.values()}
    if len(saved_bytes) != 1:
        sys.exit(f"the saved commitments of R differ in size: {sorted(saved_bytes)}")
    hrows = host(c, base, saved, saved_bytes.pop())
    for key, title in MODELS:
        if key in hrows:
            h = hrows[key]
            print(f"{title:13s} cells and outputs {h['words'] / MB:>9,.0f} MB, R laid out {h['laid'] / MB:>6,.0f} MB, "
                  f"file {h['file'] / MB:>6,.0f} MB, saved R {h['saved'] / MB:>6,.0f} MB, the rest {h['rest'] / MB:,.0f} "
                  f"to {h['rest'] * h['grow'] / MB:,.0f} MB: {h['lower'] / MB:>9,.0f} to {h['upper'] / MB:>9,.0f} MB, "
                  f"{h['upper'] / base['host_bytes']:.1%} of the host at most")
    fits = fits and all(h["upper"] < base["host_bytes"] for h in hrows.values())
    print("\nEVERY MODEL FITS the card and the host (derived; the card's margin is for what the pool does not hold)"
          if fits else "\nA MODEL DOES NOT FIT: stop and tell the maintainer")
    if any(k not in c for k, _ in MODELS):
        print("\nThe GPU-hours need the census of the three models")
        return 0 if fits else 1
    ratio = serving_ratio()
    steps, stop = gpu_hours(c, base, laptop_roots, ratio)
    print(f"\n== The GPU-hours of scripts/m32-gpu.sh on one H200 (projected; Gemma 3 270M's serving over GPT-2 124M's "
          f"on M12's third machine {ratio:.3f})")
    total, per = 0.0, {}
    for key, name, sec, why in steps:
        total += sec
        per[key] = per.get(key, 0) + sec
        print(f"{sec / 60:7.1f} min  {key}: {name}  ({why})")
    print(f"\nTOTAL {total / 3600:.2f} GPU-hours ({total / 60:.0f} min), projected; by part: " +
          ", ".join(f"{k} {v / 3600:.2f}" for k, v in per.items()))
    print(f"A STOP at GPT-2 124M's card check: {stop / 3600:.2f} GPU-hours, projected (the machine, the uploads, the "
          f"set-up and the control, the build, the check, the release)")
    return 0 if fits else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
