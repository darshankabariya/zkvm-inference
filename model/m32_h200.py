#!/usr/bin/env python3
"""Milestone M32 (roadmap item 23, stage 2b): the figures of its run on one H200 (research/runs/M32-h200.md).

GPT-2 124M, Gemma 3 270M and Llama 3.2 1B, one request of 512 + 512 tokens each, proved on one rented H200 with the
card's passes and the program M30 recorded, SP1's compressed proof of the whole request's verifier made on the card,
then each model served on the same machine; GPT-2 124M's request proved there a second time with M27's build (commit
a7ec9be). This script reads the record's sections of the run (the machines, the run's log, the two builds of GPT-2
124M, the serving runs, the laptop's checks, the samples of the GPU), refuses a record whose figures do not hold
together, and prints the figures the documents quote:

  - each model's proof: the witness, the proof, SP1's part and their sum (measured); the card's peak beside the census
    of the laptop (model/m32_plan.py, derived) and the host's peak beside the range m32_plan.py derived;
  - b, the GPU-seconds a reply served on the same machine, at the faster of the two levels (model/serving.py's
    serving_b), and the multiple of serving cost: the proof's seconds over b (derived); GPT-2 124M's also over the
    benchmark's serving time (asserted, model/stage4_b.py's SERVING_H200);
  - GPT-2 124M by this commit's build and by M27's on one machine, part by part, and beside M27's exit test on another
    H200 (research/runs/M27-h200.md) with the control's ratio, SP1's smallest compressed proof;
  - the guest's gas on the laptop (SP1's executor's estimate, not a proving time), with the form of the lookup
    arguments and the piece;
  - the GPU-hours, from the record's MACHINE lines.

Grades: a time, a peak, a gas or a verdict of the record is measured; a sum, a ratio, a multiple and the GPU-hours
are derived here; the benchmark's serving time is asserted. One proof of each model, made once: no spread is
measured. No security claim: VERIFIED means that SP1's verifier accepted the proof for the recorded program and that
the public values are the claim, C and the description's SHA-256.

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama 3.2
1B is Meta's model, released under Meta's Llama 3.2 Community License Agreement; whoever runs scripts/m10-setup.sh or
scripts/m30-setup.sh is bound by them.

Run: python3 -I model/m32_h200.py [RECORD]
"""
import datetime
import importlib.util
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M32-h200.md")
M30_EXIT = os.path.join(ROOT, "research", "runs", "M30-general.md")   # the exit test that ran M30's program, the
                                                                      # one M32 proved (program.txt's until M33)
MODELS = (("gpt2", "GPT-2 124M"), ("gemma3", "Gemma 3 270M"), ("llama3", "Llama 3.2 1B"))
OUTPUTS = {"gpt2": "outputs_equal_crates_model", "gemma3": "outputs_equal_crates_gemma3",
           "llama3": "outputs_equal_crates_llama3"}
SERVED = {"gpt2": "gpt2-bfloat16", "gemma3": "gemma3", "llama3": "llama3"}   # the dtype of each: bfloat16
M27_VKEY = "0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6"   # M27's program, at commit a7ec9be
CAP_GPU_HOURS = 3.0       # the cap proposed with the estimate of model/m32_plan.py and accepted by the
                          # maintainer before the rental, 12 Dec 2026
MB = 1e6
FORM = "one tree a lookup argument"
PIECE = 28


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


P = load("m32_plan")
M20 = P.M20
SERVING = load("serving")


def refuse(path, why):
    sys.exit(f"{path}: refused: {why}")


def section(text, title, path):
    """The lines of `## title` (up to the next `## `), or the record is refused."""
    head = f"\n## {title}\n"
    i = text.find(head)
    if i == -1:
        refuse(path, f"no section '## {title}'")
    j = text.find("\n## ", i + len(head))
    return text[i + len(head):j if j != -1 else len(text)].splitlines()


def parts(lines):
    """{title: lines} of the `### title` parts of a section."""
    out, where = {}, None
    for line in lines:
        if line.startswith("### "):
            where = line[4:].strip()
            out[where] = []
        elif where is not None:
            out[where].append(line)
    return out


def results(lines):
    return [M20.fields(l) for l in lines if l.startswith("RESULT ")]


def one(path, rows, what, **want):
    got = [r for r in rows if r["what"] == what and all(r.get(k) == v for k, v in want.items())]
    if len(got) != 1:
        refuse(path, f"{len(got)} lines RESULT {what} {want}, not one")
    return got[0]


def timed(lines, after):
    """(wall seconds, peak resident MB) of /usr/bin/time -v after the line that starts with `after`."""
    i = next((k for k, l in enumerate(lines) if l.startswith(after)), None)
    if i is None:
        return None
    wall = rss = None
    for l in lines[i + 1:]:
        m = re.search(r"Elapsed \(wall clock\) time \(h:mm:ss or m:ss\): (?:(\d+):)?(\d+):([\d.]+)", l)
        if m and wall is None:
            wall = int(m.group(1) or 0) * 3600 + int(m.group(2)) * 60 + float(m.group(3))
        m = re.search(r"Maximum resident set size \(kbytes\): (\d+)", l)
        if m and rss is None:
            rss = int(m.group(1)) * 1024 / MB
        if wall is not None and rss is not None:
            break
    return wall, rss


def build(path, lines, vkey):
    """GPT-2 124M by one build's scripts/m20-gpu.sh: its control, check, full request, SP1's proof and verdict."""
    rows = results(lines)
    control = [r for r in rows if r["what"] == "prove" and all(r.get(k) == v for k, v in M20.SMALLEST.items())]
    if len(control) != 1:
        refuse(path, f"{len(control)} lines of the control, SP1's smallest compressed proof, not one")
    prove = one(path, rows, "card_prove", T="1024")
    claim = one(path, rows, "card_claim", T="1024")
    sp1 = one(path, rows, "card_sp1_prove")
    verify = one(path, rows, "card_sp1_verify")
    check = [l for l in lines if l.startswith("CHECK ")]
    if not any(l.startswith("M20 GPU DONE") for l in lines):
        refuse(path, "a build's run without M20 GPU DONE")
    if len(check) != 1 or "exit=0" not in check[0].split():
        refuse(path, f"the card's check did not pass: {check}")
    for k in ("accepted", "reply_equal_request", OUTPUTS["gpt2"]):
        if claim.get(k) != "yes":
            refuse(path, f"GPT-2 124M's full claim has {k}={claim.get(k)}")
    if verify.get("verdict") != "VERIFIED" or verify.get("vkey") != vkey:
        refuse(path, f"SP1's verdict {verify.get('verdict')} for the key {verify.get('vkey')}, not VERIFIED for {vkey}")
    if verify["proof_sha256"] != sp1["proof_sha256"]:
        refuse(path, "the proof SP1 verified is not the one it made")
    return {"control": float(control[0]["prove_s"]), "prove": prove, "claim": claim, "sp1": sp1, "verify": verify,
            "check_s": int(re.search(r"wall_s=(\d+)", check[0]).group(1)), "timed": timed(lines, "RESULT card_prove "),
            "rows": rows}


def run_log(path, lines):
    """{model: {lines of its steps}} of the run's log, and the serving that failed."""
    out, where, failed = {k: [] for k, _ in MODELS}, None, []
    for line in lines:
        m = re.match(r"^== \S+ (.+)$", line)
        if m:
            step = m.group(1)
            where = ("gpt2" if step.startswith("GPT-2 124M: ") else
                     "gemma3" if step.startswith("gemma3: ") else "llama3" if step.startswith("llama3: ") else None)
            continue
        m = re.match(r"^SERVING (\S+) failed at max_num_seqs (\d+)", line)
        if m:
            failed.append((m.group(1), int(m.group(2))))
        if where is not None:
            out[where].append(line)
    if not any(l.startswith("M32 GPU DONE") for l in lines):
        refuse(path, "the run's log does not end with M32 GPU DONE")
    return out, failed


def model_steps(path, key, lines, vkey):
    rows = results(lines)
    root = one(path, rows, "model_root")
    same = [l for l in lines if l.startswith("SAME ") and " verdict=" in l]
    if not same or any(not l.endswith("verdict=yes") for l in same):
        refuse(path, f"{key}: a proof of 16 + 16 tokens that is not the laptop's: {same}")
    card16 = one(path, rows, "card_prove", T="32")
    out = {"root": root, "root_timed": timed(lines, "RESULT model_root "), "same": len(same), "card16": card16}
    if key == "gpt2":
        out["cpu16"] = one(path, rows, "model_prove", T="32")
        return out
    prove = one(path, rows, "card_prove", T="1024")
    claim = one(path, rows, "card_claim", T="1024")
    sp1 = one(path, rows, "card_sp1_prove")
    verify = one(path, rows, "card_sp1_verify")
    for k in ("accepted", "reply_equal_request", OUTPUTS[key]):
        if claim.get(k) != "yes":
            refuse(path, f"{key}'s full claim has {k}={claim.get(k)}")
    if claim["R"] != root["R"]:
        refuse(path, f"{key}: the claim's R is not the R committed")
    if verify.get("verdict") != "VERIFIED" or verify.get("vkey") != vkey:
        refuse(path, f"{key}: SP1's verdict {verify.get('verdict')} for the key {verify.get('vkey')}")
    if verify["proof_sha256"] != sp1["proof_sha256"]:
        refuse(path, f"{key}: the proof SP1 verified is not the one it made")
    out.update({"prove": prove, "claim": claim, "sp1": sp1, "verify": verify,
                "timed": timed(lines, "RESULT card_prove T=1024 ")})
    return out


def serving(path, lines):
    """{name: serving_b's (b, level, mean of every run, runs, levels)} of the requests of 512 + 512 tokens, or None
    with its error where no run was timed."""
    out = {}
    for name, body in parts(lines).items():
        runs = {}
        for r in results(body):
            if r["what"] == "full-load":
                runs.setdefault((int(r["n"]), int(r["max_num_seqs"])), []).append(r)
        if not runs:
            err = next((m.group(1) for m in (re.search(r"(\w+Error: .*)$", l) for l in body) if m), "no timed run")
            out[name] = (None, err)
            continue
        b = SERVING.serving_b(runs)
        if 512 not in b:
            refuse(path, f"{name}: no timed run of 512 + 512 tokens")
        out[name] = (b[512], None)
    return out


def laptop(path, lines):
    """The laptop's verdicts, gas and the proofs' SHA-256s, by the command each line follows."""
    out = {"verified": [], "refused": [], "sp1": [], "gas": {}, "sha": {}}
    command = ""
    for line in lines:
        if line.startswith("$ "):
            command = line
            continue
        m = re.match(r"^([0-9a-f]{64})  (\S+)$", line)
        if m:
            out["sha"][m.group(2)] = m.group(1)
        if line == "VERIFIED":
            out["verified"].append(command)
        if line.startswith("REFUSED"):
            out["refused"].append((command, line))
        if line.startswith("RESULT card_sp1_verify "):
            out["sp1"].append((command, M20.fields(line)))
        if line.startswith("RESULT model_guest ") and " stop=7 " in line:
            weights = next((w for w in command.split() if w.endswith("-int.bin")), "")
            key = {"out/gpt2-int.bin": "gpt2", "out/gemma3-int.bin": "gemma3", "out/llama3-1b-int.bin": "llama3"}.get(weights)
            if key is None:
                refuse(path, f"the guest's gas of an unknown weights file: {command}")
            out["gas"][key] = M20.fields(line)
    return out


def samples(path, lines):
    """{part: (rows, rows with memory in use, highest memory in use MiB, mean utilization % over the rows with memory
    in use)} of the samples of the GPU."""
    out = {}
    for name, body in parts(lines).items():
        rows = []
        for l in body:
            m = re.match(r"^\d{4}/\d\d/\d\d \d\d:\d\d:\d\d\.\d+, (\d+) %, (\d+) MiB$", l.strip())
            if m:
                rows.append((int(m.group(1)), int(m.group(2))))
        held = [u for u, mib in rows if mib > 0]
        if not held:
            refuse(path, f"no sample of the GPU with memory in use in '{name}'")
        out[name] = (len(rows), len(held), max(mib for _, mib in rows), statistics.mean(held))
    if sum(1 for n in out if n.startswith("The full request, ")) != 4:
        refuse(path, "not the samples of four full requests")
    return out


def program():
    """The program M32 proved, M30's (at commit 61a87bc; crates/tensor-model-verifier/program.txt recorded it until
    M33): {"bytes", "sha256", "vkey"} of the line `RESULT model_program` of M30's exit test."""
    with open(M30_EXIT, encoding="utf-8") as f:
        lines = [l for l in f.read().splitlines() if l.startswith("RESULT model_program ")]
    if len(lines) != 1:
        sys.exit(f"{M30_EXIT}: {len(lines)} lines RESULT model_program, not one")
    got = dict(kv.split("=", 1) for kv in lines[0].split()[2:])
    return {k: got[k] for k in ("bytes", "sha256", "vkey")}


def m27_h200():
    """M27's exit test on another H200 (research/runs/M27-h200.md): its total, control and same-machine serving."""
    with open(P.M27, encoding="utf-8") as f:
        text = f.read()
    card = build(P.M27, section(text, "Card 1: NVIDIA H200", P.M27), M27_VKEY)
    runs = {}
    for r in results(section(text, "The serving run on the same machine", P.M27)):
        if r["what"] == "full-load":
            runs.setdefault((int(r["n"]), int(r["max_num_seqs"])), []).append(r)
    b = SERVING.serving_b(runs)[512]
    return card, b


def total(x):
    return float(x["prove"]["request_s"]) + float(x["sp1"]["prove_s"])


def figures(path=RECORD):
    """Every figure of the run, once the record's figures hold together; the record refused otherwise."""
    with open(path, encoding="utf-8") as f:
        text = f.read()
    rec = program()
    vkey = rec["vkey"]
    main_build = build(path, section(text, "Card 1: NVIDIA H200", path), vkey)
    m27_build = build(path, section(text, "M27's build on the same machine", path), M27_VKEY)
    prog = one(path, main_build["rows"], "model_program")
    if (prog["bytes"], prog["sha256"], prog["vkey"]) != (rec["bytes"], rec["sha256"], vkey):
        refuse(path, f"the program built on the machine is not M30's, program.txt's until M33: {prog}")
    steps, failed = run_log(path, section(text, "The run's log", path))
    models = {k: model_steps(path, k, steps[k], vkey) for k, _ in MODELS}
    models["gpt2"].update({k: main_build[k] for k in ("prove", "claim", "sp1", "verify", "timed")})
    if models["gpt2"]["claim"]["R"] != models["gpt2"]["root"]["R"]:
        refuse(path, "GPT-2 124M: the claim's R is not the R committed")
    served = serving(path, section(text, "The serving runs on the same machine", path))
    lap = laptop(path, section(text, "After the run, on the laptop", path))
    smi = samples(path, section(text, "The samples of the GPU", path))
    machines = M20.machines(path)

    # the laptop: the verifier of this commit accepts each model's proof, M27's at a7ec9be, and refuses M27's here
    if len(lap["verified"]) != 4 or len(lap["refused"]) != 1:
        refuse(path, f"the laptop's verdicts: {len(lap['verified'])} VERIFIED (not 4), {len(lap['refused'])} REFUSED "
                     f"(not 1)")
    if "another program" not in lap["refused"][0][1] or "results-m27/full.sp1" not in lap["refused"][0][0]:
        refuse(path, f"the refusal is not of M27's proof as another program's: {lap['refused'][0]}")
    keys = sorted(r["vkey"] for _, r in lap["sp1"] if r.get("verdict") == "VERIFIED")
    if keys != sorted([vkey] * 3 + [M27_VKEY]):
        refuse(path, f"the laptop's SP1 verdicts are not VERIFIED for the three proofs and M27's: {keys}")
    files = {"gpt2": "results/full", "gemma3": "results-m32/gemma3-full", "llama3": "results-m32/llama3-full"}
    for key, p in files.items():
        x = models[key]
        if lap["sha"].get(f"{p}.proof") != x["prove"]["proof_sha256"] or lap["sha"].get(f"{p}.sp1") != x["sp1"]["proof_sha256"]:
            refuse(path, f"{key}: the files the laptop checked are not the proofs the machine made")
        on_laptop = [r for _, r in lap["sp1"] if r["proof_sha256"] == x["sp1"]["proof_sha256"]]
        if len(on_laptop) != 1:
            refuse(path, f"{key}: {len(on_laptop)} verdicts of SP1 on the laptop for its proof, not one")
        x["laptop_verify_s"] = float(on_laptop[0]["verify_s"])
    if lap["sha"].get("results-m27/full.proof") != m27_build["prove"]["proof_sha256"]:
        refuse(path, "M27's proof the laptop checked is not the one the machine made")

    # the card's peak against the census of the laptop (model/m32_plan.py)
    c = P.census(path)
    base = P.m27()
    cards = P.card(c, base)
    saved = {"gpt2": False, "gemma3": True, "llama3": True}
    laptop_roots = P.roots()
    hosts = P.host(c, base, saved, {v[1] for v in laptop_roots.values()}.pop())
    for key, title in MODELS:
        got = int(models[key]["prove"]["card_peak_MB"])
        want = cards[key]["peak"] / MB
        if abs(got - want) > 1:
            refuse(path, f"{title}: the card's peak {got} MB is not the census's {want:,.0f} MB")

    for key, title in MODELS:
        if SERVED[key] not in served:
            refuse(path, f"{title}: no part '### {SERVED[key]}' among the serving runs")
        (b, level, mean_all, n, _), err = served[SERVED[key]]
        if b is None:
            refuse(path, f"{title}: no serving run in bfloat16 ({err})")
        models[key].update({"b": b, "level": level, "b_all": mean_all, "runs": n,
                            "total": total(models[key]), "multiple": total(models[key]) / b})
    for name, level in failed:
        if served.get(name, (None,))[0] is not None:
            refuse(path, f"{name}: the log says it failed, the serving section has its runs")
    for key, title in MODELS:
        if key not in lap["gas"]:
            refuse(path, f"{title}: no gas of the guest on the laptop")
        models[key]["gas"] = lap["gas"][key]

    used = sum(s for _, s, _ in machines) / 3600
    if not machines or machines[-1][2] != "m32-h200" or any(r != "none" for _, _, r in machines[:-1]):
        refuse(path, f"the MACHINE lines are not given-back machines then the run's: {machines}")
    if used > CAP_GPU_HOURS:
        refuse(path, f"{used:.3f} GPU-hours, over the cap of {CAP_GPU_HOURS}")
    plan_steps, _ = P.gpu_hours(c, base, laptop_roots, P.serving_ratio())
    old, old_b = m27_h200()
    return {"program": rec, "models": models, "main": main_build, "m27": m27_build, "old": old, "old_b": old_b,
            "cards": cards, "hosts": hosts, "served": served, "failed": failed, "samples": smi,
            "machines": machines, "gpu_hours": used, "projected": sum(sec for _, _, sec, _ in plan_steps) / 3600,
            "bench": M20.B.SERVING_H200["gpt2"], "bench_multiple": total(models["gpt2"]) / M20.B.SERVING_H200["gpt2"],
            "control_ratio": main_build["control"] / old["control"],
            "same_as_9_dec": m27_build["prove"]["proof_sha256"] == old["prove"]["proof_sha256"]}


def main(argv):
    path = argv[1] if len(argv) > 1 else RECORD
    f = figures(path)
    models, rec = f["models"], f["program"]
    print(f"== The proofs on one H200, a request of 512 + 512 tokens at a piece of 2^{PIECE}, M30's program, "
          f"program.txt's until M33 ({rec['bytes']} bytes, key {rec['vkey'][:10]}...) (measured; the sums derived)")
    print(f"{'':13s} {'witness':>9s} {'proof':>9s} {'request':>9s} {'SP1':>8s} {'in all':>9s} {'card peak':>11s} "
          f"{'census':>9s} {'host peak':>11s} {'host derived':>18s}")
    for key, title in MODELS:
        x, h = models[key], f["hosts"][key]
        peak = float(x["prove"]["peak_rss_MB"]) * MB
        where = ("" if h["lower"] <= peak <= h["upper"] else
                 f", {(peak - h['upper']) / MB:+,.0f}" if peak > h["upper"] else f", {(peak - h['lower']) / MB:+,.0f}")
        derived = ("M27's, the calibration" if key == "gpt2" else
                   f"{h['lower'] / MB:>7,.0f} to {h['upper'] / MB:>7,.0f} MB{where}")
        print(f"{title:13s} {float(x['prove']['witness_s']):8.3f}s {float(x['prove']['proof_s']):8.3f}s "
              f"{float(x['prove']['request_s']):8.3f}s {float(x['sp1']['prove_s']):7.3f}s {x['total']:8.3f}s "
              f"{int(x['prove']['card_peak_MB']):>8,d} MB {f['cards'][key]['peak'] / MB:>6,.0f} MB "
              f"{float(x['prove']['peak_rss_MB']):>8,.0f} MB {derived:>22s}")
    print("  R committed apart, once a model (tensor model-root on the machine's CPUs, measured): " +
          "; ".join(f"{t} {float(models[k]['root']['commit_s']):.3f} s, {models[k]['root_timed'][1]:,.0f} MB resident "
                    f"at most" for k, t in MODELS) +
          f"; SP1's set-up apart, once a program: {float(f['main']['sp1']['setup_s']):.3f} s")
    g = models["gpt2"]
    print("  over GPT-2 124M's (derived): " + "; ".join(
        f"{t} the request in all {models[k]['total'] / g['total']:.3f}, SP1's step "
        f"{float(models[k]['sp1']['prove_s']) / float(g['sp1']['prove_s']):.3f}, the guest's gas "
        f"{int(models[k]['gas']['gas']) / int(g['gas']['gas']):.3f}, a reply served {models[k]['b'] / g['b']:.3f}"
        for k, t in MODELS[1:]))
    print("  R read back in the request (commit_R_s, measured): " +
          "; ".join(f"{t} {float(models[k]['prove']['commit_R_s']):.3f} s" for k, t in MODELS[1:]) +
          "; GPT-2 124M's request, by scripts/m20-gpu.sh, committed R itself: "
          f"{float(models['gpt2']['prove']['commit_R_s']):.3f} s")
    print("  SP1's set-up of the key, in each model's run (measured): " +
          "; ".join(f"{t} {float(models[k]['sp1']['setup_s']):.3f} s" for k, t in MODELS))
    print("  SP1's proof: " + "; ".join(f"{t} {int(models[k]['sp1']['proof_bytes']):,d} bytes, its verify call on the "
                                        f"laptop {models[k]['laptop_verify_s']:.3f} s" for k, t in MODELS) +
          " (measured)")

    print("\n== b, the GPU-seconds a reply of 512 tokens served on the same machine (vLLM 0.11.0, bfloat16, the faster "
          "of the levels 256 and 1024: model/serving.py), and the multiple of serving cost, a request proved alone "
          "over b (derived)")
    for key, title in MODELS:
        x = models[key]
        print(f"{title:13s} b = {x['b']:.6f} s at max_num_seqs {x['level']} ({x['b_all']:.6f} over its {x['runs']} "
              f"runs): {x['total']:.3f} s over b = {x['multiple']:,.0f} times serving (bfloat16)")
    print(f"  GPT-2 124M over the benchmark's serving time, {f['bench']:.6f} GPU-seconds a reply (asserted, its run of "
          f"9 Dec 2026 in 32-bit floats): {f['bench_multiple']:,.0f} times")
    for name, (b, err) in f["served"].items():
        if b is None:
            print(f"  {name}: not served: {err}")

    main_build, m27_build, old = f["main"], f["m27"], f["old"]
    print(f"\n== GPT-2 124M by this commit's build and by M27's (commit a7ec9be) on this machine, and M27's exit test on "
          f"another H200 (measured; the ratios derived)")
    print(f"{'':34s} {'this commit':>12s} {'M27, here':>12s} {'M27, 9 Dec':>12s}")
    for label, g in (("the witness and the proof", lambda x: float(x["prove"]["request_s"])),
                     ("SP1's compressed proof", lambda x: float(x["sp1"]["prove_s"])),
                     ("in all", total),
                     ("the control: SP1's smallest proof", lambda x: x["control"])):
        print(f"{label:34s} {g(main_build):11.3f}s {g(m27_build):11.3f}s {g(old):11.3f}s")
    print(f"  this commit over M27's build on one machine: {total(main_build) / total(m27_build):.3f} in all; the tensor "
          f"proofs {int(main_build['prove']['proof_bytes']):,d} and {int(m27_build['prove']['proof_bytes']):,d} bytes, "
          f"SHA-256 {main_build['prove']['proof_sha256'][:8]}... and {m27_build['prove']['proof_sha256'][:8]}...; M27's "
          f"build made {'the same file as' if f['same_as_9_dec'] else 'ANOTHER FILE THAN'} on 9 Dec")
    print(f"  this machine over M27's of 9 Dec, the control: {f['control_ratio']:.3f}; the proof in all: "
          f"{total(main_build) / total(old):.3f} (two machines: set side by side only with the control's ratio)")
    print(f"  M27's multiple on its machine, 9 Dec: {total(old):.3f} s over {f['old_b'][0]:.6f} = "
          f"{total(old) / f['old_b'][0]:,.0f} times serving (bfloat16 there)")

    print(f"\n== The whole request's verifier in SP1's executor on the laptop, the form {FORM}, a piece of 2^{PIECE} "
          f"(measured: the executor's estimate of prover gas, not a proving time)")
    for key, title in MODELS:
        g = models[key]["gas"]
        print(f"{title:13s} gas {int(g['gas']):>13,d}  cycles {int(g['cycles']):>13,d}")

    print("\n== The GPU during each full request and each serving run (nvidia-smi once a second; measured; the means "
          "derived, over the samples with memory in use: loading and warming up included in a serving run's)")
    for name, (n, held, top, use) in f["samples"].items():
        print(f"  {name}: {n} samples, {held} with memory in use, at most {top:,d} MiB ({top * 2**20 / MB:,.0f} MB); "
              f"utilization {use:.1f} % on average")

    print(f"\n== GPU-hours (derived from the MACHINE lines: each machine from its creation to its release, as the "
          f"laptop's clock read them; not a billed figure): " +
          "; ".join(f"{card} {s / 3600:.3f} ({run})" for card, s, run in f["machines"]) +
          f"; in all {f['gpu_hours']:.3f}, against the {f['projected']:.2f} projected (model/m32_plan.py) and the cap "
          f"of {CAP_GPU_HOURS}")
    print("\nM32 HOLDS TOGETHER: every proof of 16 + 16 tokens the laptop's, every claim accepted, every proof VERIFIED "
          "for the recorded program on the machine and on the laptop, M27's proof refused here and VERIFIED at a7ec9be, "
          "the card's peaks the census's")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
