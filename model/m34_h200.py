#!/usr/bin/env python3
"""Milestone M34: the figures of its run on one H200 (research/runs/M34-h200.md).

GPT-2 124M's request of 512 + 512 tokens proved on one rented H200 with the card's passes and the program recorded on
`main` by milestone M33 (crates/tensor-model-verifier/program.txt from M33 until M37; its line in M33's exit test,
research/runs/M33-general.md), SP1's compressed proof of the whole request's
verifier made on the card; then GPT-2 124M served on the same machine in 32-bit floats the way of the inference-proofs
benchmark (its STANDARD.md at commit b1522422, section 4.5: vLLM 0.32.0 of its image, the engine's defaults and four
options, the ladder of concurrency, by scripts/serve-ladder.py). This script reads the record's sections of the run
(the machine, the run's log, the card's run, the serving run, the laptop's checks, the samples of the GPU), refuses a
record whose figures do not hold together, and prints the figures the documents quote:

  - the proof: the witness, the proof, SP1's part and their sum (measured; the sum derived), the card's and the host's
    peaks, SP1's proof and the verifiers' verdicts;
  - the serving: each rung's rate r_c, its 3c timed replies over its timed span on one GPU; the full load, the lowest
    c whose rate is at least 0.95 of the highest; b = 1 / r there, the GPU-seconds a reply (derived from the measured
    spans by the standard's rule, over the rungs that ran: the ladder's top, 2048, was refused by the engine's server,
    which takes at most 1,024 prompts in one request); the multiples of serving cost, the proof's seconds over b and
    over the benchmark's serving time in 32-bit floats (asserted, model/stage4_b.py's SERVING_H200);
  - M34 beside M32, another H200 (research/runs/M32-h200.md, model/m32_h200.py): each part's ratio and the total's,
    over the ratio of the controls, SP1's smallest compressed proof on each machine;
  - the guest's gas on the laptop (SP1's executor's estimate, not a proving time), with the form of the lookup
    arguments and the piece;
  - the GPU-hours, from the record's MACHINE line, against the cap, beside the projection of model/m32_plan.py --m34.

Grades: a time, a span, a peak, a gas or a verdict of the record is measured; a sum, a rate, a ratio, a multiple and
the GPU-hours are derived here; the benchmark's serving time is asserted. One proof, made once: no spread is
measured. No tamper case was run on this proof (the laptop's ran on M33's program: research/runs/M33-general.md). No
security claim: VERIFIED means that SP1's verifier accepted the proof for the recorded program and that the public
values are the claim, C and the description's SHA-256.

Run: python3 -I model/m34_h200.py [RECORD]
"""
import importlib.util
import math
import os
import re
import shlex
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M34-h200.md")
M33_EXIT = os.path.join(ROOT, "research", "runs", "M33-general.md")   # M33's program, program.txt's until M37
CAP_GPU_HOURS = 2.0       # the cap the maintainer set for M34 before the rental, 13 Dec 2026, every machine counted
FULL = 0.95               # STANDARD.md 4.5: full load is the lowest c with r_c >= 0.95 x the highest rate
WITHIN = 0.05             # M34 beside M32 through the controls' ratio: within 5 % or not
GPUS = 1                  # the serving's GPUs: one H200 holds GPT-2 124M
TOKENS = 512              # a reply's tokens, as a prompt's (STANDARD.md 2, the request)
DTYPE = "torch.float32"   # the dtype the engine must resolve: GPT-2's release, F32 (STANDARD.md 3.1)
PROMPTS_A_REQUEST = 1024  # vLLM 0.32.0's VLLM_MAX_COMPLETION_PROMPTS, its default (vllm/envs.py at commit 5df63a72):
                          # the most prompts one completions request may hold
OPTIONS = "OPTIONS serve=float32 check=gpt2 extra=0 inputs=none cpus=15 piece=28"   # scripts/m34-gpu.sh's defaults
LAPTOP_FILES = "results/full"   # the proof's files as the laptop's commands name them


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


H = load("m32_h200")
P = H.P                   # model/m32_plan.py
M20 = H.M20               # model/m20_card.py
B = M20.B                 # model/stage4_b.py
section, parts, results, one, refuse = H.section, H.parts, H.results, H.one, H.refuse


def program():
    """{"bytes", "sha256", "vkey"} of the program M34 proved, M33's: the line `RESULT model_program` of M33's exit
    test (research/runs/M33-general.md); crates/tensor-model-verifier/program.txt recorded it from M33 until M37."""
    with open(M33_EXIT, encoding="utf-8") as f:
        lines = [l for l in f.read().splitlines() if l.startswith("RESULT model_program ")]
    if len(lines) != 1:
        sys.exit(f"{M33_EXIT}: {len(lines)} lines RESULT model_program, not one")
    got = dict(kv.split("=", 1) for kv in lines[0].split()[2:])
    return {k: got[k] for k in ("bytes", "sha256", "vkey")}


def words(line):
    """{key: value} of the words key=value of a line."""
    return dict(w.split("=", 1) for w in shlex.split(line) if "=" in w)


def ladder(path, lines):
    """The serving run's ladder by STANDARD.md 4.5, from the lines of scripts/serve-ladder.py: the engine's two starts,
    each rung's batches and timed span, and how the ladder ended. Refused where the run is not the standard's: another
    dtype resolved, a top that is not the first power of two at or above the capacity or that moved at the second
    start, rungs that are not 1, 2, 4, ... from 1, a rung not of one warm-up and three timed batches of c replies of 512
    tokens, a span shorter than its timed batches, or a full load at the last rung that ran (the rate still rising: no
    baseline)."""
    starts = [words(l) for l in lines if l.startswith("ENGINE ") and " ready_s=" in l]
    if len(starts) != 2:
        refuse(path, f"{len(starts)} starts of the engine, not two (the first at 1,024, the second at the top)")
    for s in starts:
        if s["dtype"] != DTYPE:
            refuse(path, f"the engine resolved {s['dtype']}, not {DTYPE}")
        top = 1 << math.ceil(math.log2(float(s["capacity"])))
        if int(s["top"]) != top:
            refuse(path, f"a capacity of {s['capacity']} requests gives the top {top}, not {s['top']}")
    if starts[0]["top"] != starts[1]["top"] or int(starts[1]["max_num_seqs"]) != int(starts[1]["top"]):
        refuse(path, f"the top moved, or the engine was not started again at it: {starts}")
    top = int(starts[1]["top"])
    batches = {}
    for l in lines:
        if l.startswith("BATCH "):
            w = words(l)
            batches.setdefault(int(w["c"]), []).append(w)
    rungs = []
    for l in lines:
        if not l.startswith("SPAN "):
            continue
        w = words(l)
        c, span, replies = int(w["c"]), float(w["span_s"]), int(w["replies"])
        if c != 1 << len(rungs):
            refuse(path, f"the rung c={c} after {[r[0] for r in rungs]}: not the ladder 1, 2, 4, ...")
        if replies != 3 * c or int(w["reply_tokens"]) != TOKENS * replies:
            refuse(path, f"the rung c={c}: {replies} replies of {w['reply_tokens']} tokens, not 3c of {TOKENS} each")
        got = batches.get(c, [])
        kinds = [b["kind"] for b in got]
        if kinds != ["warmup", "timed", "timed", "timed"] or any(int(b["replies"]) != c for b in got):
            refuse(path, f"the rung c={c}: its batches are not one warm-up and three timed of {c} replies: {kinds}")
        if span < sum(float(b["wall_s"]) for b in got[1:]) - 0.005:
            refuse(path, f"the rung c={c}: a timed span of {span} s, shorter than its three timed batches")
        rungs.append((c, span, replies, replies / (span * GPUS)))
    if not rungs:
        refuse(path, "no rung of the ladder")
    end = [l for l in lines if l.startswith("LADDER ")]
    if len(end) != 1:
        refuse(path, f"{len(end)} lines LADDER, not one")
    stopped = None
    if end[0].startswith("LADDER DONE"):
        if rungs[-1][0] != top:
            refuse(path, f"the ladder done at c={rungs[-1][0]}, below its top {top}")
    elif end[0].startswith("LADDER STOPPED: "):
        stopped = end[0][len("LADDER STOPPED: "):]
        if rungs[-1][0] >= top:
            refuse(path, "the ladder stopped after its top")
    else:
        refuse(path, f"the ladder's end is neither done nor stopped: {end[0]}")
    highest = max(r for _, _, _, r in rungs)
    full = next(x for x in rungs if x[3] >= FULL * highest)
    if full[0] == rungs[-1][0]:
        refuse(path, f"the full load is the last rung that ran, c={full[0]}: the rate was still rising, no baseline")
    return {"starts": starts, "top": top, "rungs": rungs, "highest": highest, "full": full[0], "r": full[3],
            "b": 1 / full[3], "stopped": stopped, "ran": rungs[-1][0]}


def samples(path, lines):
    """{part: (rows, rows with memory in use, highest memory in use MiB, mean utilization % over those rows)}."""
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
    return out


def walls_of(path, lines):
    """The wall-clock seconds of `main`'s verifier on the laptop: the lines `real S` of `/usr/bin/time -p`, each after a
    VERIFIED, under the one command that times it."""
    command, out, last = "", [], None
    for line in lines:
        if line.startswith("$ "):
            command, last = line, None
            continue
        if line in ("VERIFIED", "REFUSED") or line.startswith("REFUSED"):
            last = line
        m = re.match(r"^real (\d+\.\d+)$", line)
        if m:
            if "/usr/bin/time -p " not in command or "tensor-model-verify " not in command or last != "VERIFIED":
                refuse(path, f"a time on the laptop that is not of main's verifier accepting the proof: {command}")
            out.append(float(m.group(1)))
            last = None
    if not out:
        refuse(path, "no wall-clock time of main's verifier on the laptop")
    return out


def figures(path=RECORD):
    """Every figure of the run, once the record's figures hold together; the record refused otherwise."""
    with open(path, encoding="utf-8") as f:
        text = f.read()
    rec = program()
    vkey = rec["vkey"]
    card_lines = section(text, "Card 1: NVIDIA H200", path)
    card = H.build(path, card_lines, vkey)
    prog = one(path, card["rows"], "model_program")
    if (prog["bytes"], prog["sha256"], prog["vkey"]) != (rec["bytes"], rec["sha256"], vkey):
        refuse(path, f"the program built on the machine is not program.txt's until M37 (M33's): {prog}")
    check = [l for l in card_lines if l.startswith("CHECK ")][0]
    if "tests=gpt2" not in check.split():
        refuse(path, f"the card's check is not of GPT-2's tests alone: {check}")
    for name in P.M34_GPT2_TESTS:
        if f"test {name} ... ok" not in card_lines:
            refuse(path, f"the card's check did not pass the test {name}")
    log = section(text, "The run's log", path)
    if OPTIONS not in log:
        refuse(path, f"the run's options are not '{OPTIONS}'")
    if not any(l.startswith("M34 GPU DONE") for l in log):
        refuse(path, "the run's log does not end with M34 GPU DONE")
    served = ladder(path, section(text, "The serving run on the same machine", path))
    lap = H.laptop(path, section(text, "After the run, on the laptop", path))
    smi = samples(path, section(text, "The samples of the GPU", path))
    machines = M20.machines(path)

    if not lap["verified"] or lap["refused"]:
        refuse(path, f"the laptop's verdicts: {len(lap['verified'])} VERIFIED, {len(lap['refused'])} REFUSED")
    for command in lap["verified"]:
        if f"--proof {LAPTOP_FILES}.sp1 " not in command + " ":
            refuse(path, f"a VERIFIED on the laptop that is not of the run's proof: {command}")
    walls = walls_of(path, section(text, "After the run, on the laptop", path))
    if lap["sha"].get(f"{LAPTOP_FILES}.proof") != card["prove"]["proof_sha256"] or \
            lap["sha"].get(f"{LAPTOP_FILES}.sp1") != card["sp1"]["proof_sha256"] or \
            lap["sha"].get(f"{LAPTOP_FILES}.claim") != card["claim"]["claim_sha256"]:
        refuse(path, "the files the laptop checked are not the proof, the claim and SP1's proof the machine made")
    sp1 = [r for _, r in lap["sp1"] if r.get("verdict") == "VERIFIED" and r.get("vkey") == vkey
           and r.get("proof_sha256") == card["sp1"]["proof_sha256"]]
    if len(sp1) != 1 or len(lap["sp1"]) != 1:
        refuse(path, "the laptop's SP1 verdict is not one VERIFIED of the run's proof for the recorded program")
    if "gpt2" not in lap["gas"]:
        refuse(path, "no gas of the guest on the laptop")

    used = sum(s for _, s, _ in machines) / 3600
    if not machines or machines[-1][2] != "m34-h200" or any(r != "none" for _, _, r in machines[:-1]):
        refuse(path, f"the MACHINE lines are not given-back machines then the run's: {machines}")
    if used > CAP_GPU_HOURS:
        refuse(path, f"{used:.3f} GPU-hours, over the cap of {CAP_GPU_HOURS}")

    total = H.total(card)
    m32 = H.figures()
    old = m32["models"]["gpt2"]
    control_ratio = card["control"] / m32["main"]["control"]
    pairs = {"witness": (float(card["prove"]["witness_s"]), float(old["prove"]["witness_s"])),
             "proof": (float(card["prove"]["proof_s"]), float(old["prove"]["proof_s"])),
             "SP1's step": (float(card["sp1"]["prove_s"]), float(old["sp1"]["prove_s"])),
             "in all": (total, old["total"])}
    ratios = {k: (a / b, a / b / control_ratio) for k, (a, b) in pairs.items()}
    plan, stop, _ = P.m34(P.RECORD)
    check_projected = [s for _, name, s, _ in plan if name.startswith("the card's check")]
    if len(check_projected) != 1:
        refuse(path, "the estimate has no one step of the card's check")
    bench = B.SERVING_H200["gpt2"]
    return {"program": rec, "card": card, "check": check, "served": served, "laptop": lap, "samples": smi,
            "machines": machines, "gpu_hours": used, "projected": sum(s for _, _, s, _ in plan) / 3600,
            "projected_stop": stop / 3600, "check_projected": check_projected[0], "total": total, "multiple": total / served["b"], "bench": bench,
            "bench_multiple": total / bench, "m32": old, "m32_control": m32["main"]["control"],
            "control_ratio": control_ratio, "ratios": ratios, "within": abs(ratios["in all"][1] - 1) <= WITHIN,
            "gas": lap["gas"]["gpt2"], "laptop_verify_s": float(sp1[0]["verify_s"]), "walls": walls}


def main(argv):
    path = argv[1] if len(argv) > 1 else RECORD
    f = figures(path)
    c, s, rec = f["card"], f["served"], f["program"]
    print(f"== GPT-2 124M's request of 512 + 512 tokens on one H200, at a piece of 2^{H.PIECE}, the program recorded on "
          f"main ({rec['bytes']} bytes, key {rec['vkey'][:10]}...) (measured; the sum derived)")
    print(f"the witness {float(c['prove']['witness_s']):.3f} s, the proof {float(c['prove']['proof_s']):.3f} s, "
          f"together {float(c['prove']['request_s']):.3f} s; SP1's compressed proof {float(c['sp1']['prove_s']):.3f} s; "
          f"in all {f['total']:.3f} s")
    print(f"the card's check, GPT-2's tests alone: {f['check']}; the card's peak {int(c['prove']['card_peak_MB']):,d} "
          f"MB; the host's peak, resident {c['timed'][1]:,.0f} MB; SP1's set-up of the key apart "
          f"{float(c['sp1']['setup_s']):.3f} s")
    print(f"SP1's proof: {int(c['sp1']['proof_bytes']):,d} bytes, SHA-256 {c['sp1']['proof_sha256']}; VERIFIED on the "
          f"machine (its verify call {float(c['verify']['verify_s']):.3f} s) and on the laptop (SP1's verify call "
          f"{f['laptop_verify_s']:.3f} s; main's verifier, crates/tensor-model-verifier, "
          f"{', '.join(f'{w:.2f}' for w in f['walls'])} s of wall clock in {len(f['walls'])} runs)")
    print(f"the claim: accepted={c['claim']['accepted']}, the reply equal to the request's: "
          f"{c['claim']['reply_equal_request']}, the outputs equal to crates/model's: "
          f"{c['claim']['outputs_equal_crates_model']}; R {c['claim']['R']}")

    print(f"\n== b, the GPU-seconds a reply of 512 tokens served on the same machine in 32-bit floats: vLLM 0.32.0 of the "
          f"benchmark's image, its ladder (STANDARD.md 4.5; the rates derived from the measured spans)")
    for st in s["starts"]:
        print(f"the engine's start {st['start']} at max_num_seqs {st['max_num_seqs']}: {st['dtype']}, a capacity of "
              f"{st['capacity']} requests, the top {st['top']}, ready in {st['ready_s']} s")
    for cc, span, replies, r in s["rungs"]:
        mark = " <- the full load" if cc == s["full"] else ""
        print(f"c={cc:5d}: {replies:5d} replies in {span:7.3f} s, r {r:8.3f} replies a second "
              f"({r / s['highest']:.3f} of the highest){mark}")
    if s["stopped"]:
        print(f"the rung c={2 * s['ran']} (the top {s['top']}) did not run: {s['stopped']} (the engine's server takes at "
              f"most {PROMPTS_A_REQUEST:,d} prompts in one request); the rule applied to the rungs that ran, 1 to "
              f"{s['ran']:,d}")
    print(f"b = 1 / r at the full load, c={s['full']}: {s['b']:.6f} GPU-seconds a reply (derived)")
    print(f"the multiple of serving cost, the request proved alone over b: {f['multiple']:,.0f} times (derived; "
          f"both measured on one machine, in 32-bit floats)")
    print(f"over the benchmark's serving time in 32-bit floats, {f['bench']:.6f} GPU-seconds a reply (asserted): "
          f"{f['bench_multiple']:,.0f} times; b here over the benchmark's {s['b'] / f['bench']:.3f}")

    print(f"\n== Beside M32's GPT-2 124M on another H200 (research/runs/M32-h200.md, M30's program): the ratio of each "
          f"part, M34's over M32's, then over the ratio of the controls (derived)")
    print(f"the control, SP1's smallest compressed proof: {f['card']['control']:.3f} s here, {f['m32_control']:.3f} s "
          f"there, ratio {f['control_ratio']:.3f}")
    for k, (raw, adj) in f["ratios"].items():
        print(f"{k:11s} {raw:.3f}, over the controls' ratio {adj:.3f}")
    print(f"in all, over the controls' ratio: {(f['ratios']['in all'][1] - 1) * 100:+.1f} %, "
          f"{'within' if f['within'] else 'not within'} {WITHIN * 100:.0f} %")
    here, there = int(c["prove"]["proof_bytes"]), int(f["m32"]["prove"]["proof_bytes"])
    print(f"the tensor proof: {here:,d} bytes here, {there:,d} there ({here - there:+d}); the claim the same bytes as "
          f"M32's: {'yes' if c['claim']['claim_sha256'] == f['m32']['claim']['claim_sha256'] else 'no'}")

    g = f["gas"]
    print(f"\n== The guest's prover gas on the laptop (SP1's executor's estimate, not a proving time; {H.FORM} at a "
          f"piece of 2^{H.PIECE}): {int(g['gas']):,d}, {int(g['cycles']):,d} cycles; M32's, of M30's program, "
          f"{int(f['m32']['gas']['gas']):,d} (ratio {int(g['gas']) / int(f['m32']['gas']['gas']):.4f})")
    print("\n== The samples of the GPU, once a second: rows, rows with memory in use, the highest memory in use, the "
          "mean utilization over those rows (measured)")
    for name, (rows, held, mib, util) in f["samples"].items():
        print(f"{name}: {rows} rows, {held} with memory in use, at most {mib:,d} MiB, {util:.1f} % on average")
    used, n = f["gpu_hours"], len(f["machines"])
    print(f"\n== GPU-hours: {used:.3f} for {'the one machine' if n == 1 else f'the {n} machines'} rented, of the cap of "
          f"{CAP_GPU_HOURS:g} (derived from the MACHINE lines, not a billed figure); projected before the run "
          f"{f['projected']:.2f} (model/m32_plan.py --m34), {f['projected_stop']:.2f} had the run stopped at the card's "
          f"check; the card's check took {c['check_s']} s, {f['check_projected']:.0f} s projected")
    print("\nM34 HOLDS TOGETHER: the program built on the machine is program.txt's; the card's check ran and passed each "
          "of GPT-2's tests; the claim accepted, its reply the integer model's; the proof VERIFIED for the recorded "
          "program on the machine and on the laptop, no verdict REFUSED; the ladder the standard's from 1, its full load "
          "below the last rung that ran; the GPU-hours under the cap")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
