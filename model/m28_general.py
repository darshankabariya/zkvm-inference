#!/usr/bin/env python3
"""Milestone M28's stop rule, derived from the RESULT lines of scripts/m28-compare.sh: GPT-2 124M proved through the
operation library and its description (the build after) against the build before them (commit a7ec9be), on one
laptop, on the same requests, the two builds taking turns.

    python3 -I model/m28_general.py                     # the record research/runs/M28-compare.md
    python3 -I model/m28_general.py --compare LOG       # a log of scripts/m28-compare.sh
    python3 -I model/m28_general.py --scale LOG         # a log of scripts/m28-root-scale.sh

What it checks, and fails on otherwise:
1. Each build's guest program of a whole request: before, M24's (the program M24 to M27 recorded, as M24's record
   has it); after, the one M28's exit test ran (research/runs/M28-general.md), which
   crates/tensor-model-verifier/program.txt recorded until milestone M29 recorded its own.
2. R of the whole weights file: the same root from both builds, and M19's; the build after made it by streaming and
   saved it.
3. Each request accepted with the request file's reply, in both builds, with the same C and proofs of the same size:
   the witness and the commitment are the same; the transcript differs (the proof's version, 5 and 6, and the
   description's SHA-256), so the proofs' bytes differ.
4. The guest on each build's proof: exit code 0 at every stage; its public values, the claim and C, then the nine
   sizes before and the description's SHA-256 after (as model/m19_full.py encodes them again).
5. No swap-out during any request of either build (the swap-outs read around each run); those around R and the
   controls are reported.

What it derives (each figure from measured times; the ratios derived):
- the CPU prover's time of a request, `request_s` (the witness and the proof, as since M19; R is outside it, made
  for each request before and read from its saved file after), the median of three runs of the request of 16 + 16
  tokens and one run of the full request, after over before;
- the guest's prover gas, SP1's report and with the input rows it leaves out (model/m19_full.py), after over
  before, on each request;
- the controls (M15's slice, the same code in both builds) just before each full request, the second over the
  first: how much the machine itself moved between the two;
- R: the time and the peak memory of each way, and what the saved file holds.
The stop rule: the time and the gas after within 5 % of before's (ratio at most 1.05) on both requests.

From the runs of scripts/m28-root-scale.sh, R made by streaming on made-up weights files of GPT-2's decoder with R of
2^31 and 2^33 elements: each one's time and peak memory beside GPT-2 124M's (measured), its time over its columns
(derived), and the parameters of the three models described in descriptions/ with the smallest power of two that
holds them (derived from the descriptions; how many elements their R will have is set when their layout is built, so
that power is a lower bound, not a size).

No security claim. The CPU prover's times predict no GPU, and nothing here compares the speed of two systems: the two
builds are this repository's, on one machine, in one run.
"""
import importlib.util
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M28-compare.md")
PROGRAM_TXT = os.path.join(ROOT, "crates", "tensor-model-verifier", "program.txt")
M24_RECORD = os.path.join(ROOT, "research", "runs", "M24-guest.md")
M28_EXIT = os.path.join(ROOT, "research", "runs", "M28-general.md")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M19 = load("m19_full")
M18, V = M19.M18, M19.V

LIMIT = 1.05                      # the stop rule: within 5 % of the build before
SMALL_RUNS = 3                    # runs of the request of 16 + 16 tokens, each build
SMALL = (M19.SMALL_T, M19.SMALL_PIECE)
FULL = (M19.FULL_T, M19.FULL_PIECE)
BUILDS = ("before", "after")
RE_STEP = re.compile(r"^RESULT m28_step build=(before|after) step=(\S+)$")
RE_USAGE = M18.RE_USAGE
RE_REAL = M18.RE_REAL


def fail(msg):
    sys.exit(f"m28_general: {msg}")


def parse(path):
    """The RESULT lines and the usage lines of each build's steps: {(build, step): {kind: [fields, ...], "rusage":
    {...}}}, with the swap-outs by run."""
    runs, swap, step = {}, {}, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = RE_STEP.match(line)
            if m:
                step = (m.group(1), m.group(2))
                if step in runs:
                    fail(f"{path}: the step {step} twice")
                runs[step] = {"rusage": {}}
                continue
            if step is None:
                continue
            m = RE_USAGE.match(line)
            if m:
                runs[step]["rusage"][m.group(2)] = int(m.group(1))
                continue
            m = RE_REAL.match(line)
            if m:
                runs[step]["rusage"]["real"] = float(m.group(1))
                continue
            if not line.startswith("RESULT "):
                continue
            kind, f_ = line.split()[1], M18.fields(line)
            if kind == "swapouts":
                swap[(f_["run"], f_["when"])] = int(f_["pages"])
            else:
                runs[step].setdefault(kind, []).append(f_)
    return runs, swap


def one(runs, step, kind):
    lines = runs.get(step, {}).get(kind, [])
    if len(lines) != 1:
        fail(f"{len(lines)} RESULT {kind} lines in the step {step}, one expected")
    return lines[0]


def recorded_program(path):
    """(bytes, SHA-256, key) of a program.txt."""
    vals = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            k, v = line.split(None, 1)
            vals[k] = v.strip()
    return int(vals["elf_bytes"]), vals["elf_sha256"], vals["vkey_bytes32"]


def guest(runs, build, name, t, request_file, r_hex, prove, claim):
    """The guest's total gas (reported, with the input rows) on a build's proof, and each stage's (name, gas); fails
    unless every stage exited 0 and the public values are the claim, C and the third value of that build."""
    lines = runs.get((build, name), {}).get("model_guest", [])
    stages = [g for g in lines if "stop" in g]
    public = [g for g in lines if "public_values" in g]
    if [int(g["stop"]) for g in stages] != list(range(len(M19.STAGES))) or any(g["exit"] != "0" for g in stages):
        fail(f"{build}'s guest on {t} positions did not run every stage with exit code 0")
    if any(int(g["T"]) != t for g in stages) or len(public) != 1:
        fail(f"{build}'s guest on {t} positions: not its lines")
    q = M18.request_file(request_file)
    want = M18.claim_bytes(r_hex, q) + bytes.fromhex(claim["C"])
    if build == "after":
        digest, length = M19.description()
        if public[0].get("description_sha256") != digest:
            fail("the guest after did not read GPT-2 124M's description")
        want += bytes.fromhex(digest)
    else:
        length = 8 * len(M19.SIZES)
        want += b"".join(x.to_bytes(8, "little") for x in M19.SIZES)
    if bytes.fromhex(public[0]["public_values"]) != want:
        fail(f"{build}'s guest on {t} positions: public values not the claim, C and its third value")
    reported = int(stages[-1]["gas"])
    inputs = int(prove["proof_bytes"]) + int(claim["claim_bytes"]) + length
    by_stage = [(g["stage"], int(g["gas_of_stage"])) for g in stages]
    return reported, reported + inputs * V.omitted_per_byte(), by_stage


def check(runs, swap):
    out = {}
    # 1. The programs.
    before_prog = one(runs, ("before", "program"), "model_program")
    after_prog = one(runs, ("after", "program"), "model_program")
    m24 = M19.parse(M24_RECORD)["model_program"][-1]
    if (int(before_prog["bytes"]), before_prog["sha256"], before_prog["vkey"]) != m24:
        fail("the guest before is not the program of M24's record")
    if (int(after_prog["bytes"]), after_prog["sha256"], after_prog["vkey"]) != M19.parse(M28_EXIT)["model_program"][-1]:
        fail("the guest after is not the program of M28's exit test")
    out["programs"] = (before_prog, after_prog)

    # 2. R.
    rb, ra = one(runs, ("before", "root"), "model_root"), one(runs, ("after", "root"), "model_root")
    r_hex = rb["R"]
    m19_r = M19.parse(M19.DEFAULT_RECORD)["root"][-1]["R"]
    if ra["R"] != r_hex or r_hex != m19_r:
        fail("R is not the same root from both builds and M19's")
    if ra.get("streamed") != "yes" or "streamed" in rb:
        fail("R was not made in memory before and by streaming after")
    if ra.get("description_sha256") != M19.description()[0]:
        fail("R after was not saved with GPT-2 124M's description")
    out["root"] = (rb, ra, runs[("before", "root")]["rusage"], runs[("after", "root")]["rusage"])

    # 3, 4. The requests and the guests.
    small, full, gas = {b: [] for b in BUILDS}, {}, {}
    cs = set()
    for b in BUILDS:
        for k in range(1, SMALL_RUNS + 1):
            p, c = one(runs, (b, f"small{k}"), "model_prove"), one(runs, (b, f"small{k}"), "model_claim")
            small[b].append((p, c, runs[(b, f"small{k}")]["rusage"]))
        p, c = one(runs, (b, "full"), "model_prove"), one(runs, (b, "full"), "model_claim")
        full[b] = (p, c, runs[(b, "full")]["rusage"])
        for (t, piece), lines, request_file, reply in ((SMALL, small[b], M19.SMALL_REQUEST, 16),
                                                       (FULL, [full[b]], M19.FULL_REQUEST, 512)):
            for p, c, _ in lines:
                if (int(p["T"]), int(p["piece"])) != (t, piece):
                    fail(f"{b}: a request at {p['T']} positions and 2^{p['piece']}, not at {t} and 2^{piece}")
                ok = (c["accepted"], c["reply_equal_request"], c["outputs_equal_crates_model"]) == ("yes",) * 3
                if not ok or int(c["reply_tokens"]) != reply or c["R"] != r_hex:
                    fail(f"{b}: the request on {t} positions was not accepted with its reply on R")
                cs.add((t, c["C"], int(p["proof_bytes"])))
        if (b == "after") != all(p.get("R_from") == "saved" for p, _, _ in small[b] + [full[b]]):
            fail(f"{b}: R was {'not ' if b == 'after' else ''}read from its saved file")
        if full[b][0]["store"] == "memory":
            fail(f"{b}: the full request's cells were held in memory, not in mapped files")
        gas[b] = {SMALL: guest(runs, b, "guest32", SMALL[0], M19.SMALL_REQUEST, r_hex, *small[b][0][:2]),
                  FULL: guest(runs, b, "guest1024", FULL[0], M19.FULL_REQUEST, r_hex, *full[b][:2])}
    if len(cs) != 2:
        fail("the two builds' requests differ in C or in the proof's size")
    out.update(small=small, full=full, gas=gas)

    # 5. Swaps, and the controls.
    for b in BUILDS:
        for run in [f"{b}-small{k}" for k in range(1, SMALL_RUNS + 1)] + [f"full-{b}"]:
            if (run, "before") not in swap or (run, "after") not in swap:
                fail(f"no swap-outs read around the run {run}")
            if swap[(run, "after")] != swap[(run, "before")]:
                fail(f"the machine swapped during the run {run}")
    out["control"] = {b: one(runs, (b, "control"), "prove") for b in BUILDS}
    out["swap"] = swap
    return out


def derive(out):
    """The ratios of the stop rule: {name: (before, after, after / before)}."""
    med = {b: statistics.median(float(p["request_s"]) for p, _, _ in out["small"][b]) for b in BUILDS}
    full = {b: float(out["full"][b][0]["request_s"]) for b in BUILDS}
    d = {
        "time, 16 + 16 tokens (median of 3)": (med["before"], med["after"]),
        "time, 512 + 512 tokens": (full["before"], full["after"]),
    }
    for key, what in ((SMALL, "16 + 16 tokens"), (FULL, "512 + 512 tokens")):
        d[f"gas, {what}, SP1's report"] = (out["gas"]["before"][key][0], out["gas"]["after"][key][0])
        d[f"gas, {what}, with the input rows"] = (out["gas"]["before"][key][1], out["gas"]["after"][key][1])
    return {k: (b, a, a / b) for k, (b, a) in d.items()}


def report(out, path):
    print(f"M28: GPT-2 124M through the operation library and its description, against the build before "
          f"({os.path.relpath(path, ROOT)})")
    bp, ap = out["programs"]
    print("== 1. the guest programs of a whole request (measured)")
    print(f"   before: {int(bp['bytes']):,d} bytes, SHA-256 {bp['sha256'][:8]}…, key {bp['vkey'][:10]}… (M24 to M27's)")
    print(f"   after:  {int(ap['bytes']):,d} bytes, SHA-256 {ap['sha256'][:8]}…, key {ap['vkey'][:10]}… "
          f"(M28's exit test's); SP1's set-up of it {float(ap['setup_s']):.3f} s on the laptop")
    rb, ra, ub, ua = out["root"]
    gb = lambda u, k: u.get(k, 0) / 2**30  # noqa: E731
    print("== 2. R of the whole weights file (measured)")
    print(f"   the same root from both: {rb['R']}")
    print(f"   before, in memory: committed in {float(rb['commit_s']):.2f} s; peak {gb(ub, 'maximum resident set size'):.2f} "
          f"GiB resident, {gb(ub, 'peak memory footprint'):.2f} GiB footprint; made again for every request")
    print(f"   after, by streaming: committed in {float(ra['commit_s']):.2f} s; peak {gb(ua, 'maximum resident set size'):.2f} "
          f"GiB resident, {gb(ua, 'peak memory footprint'):.2f} GiB footprint; saved in {float(ra['save_s']):.2f} s, "
          f"{int(ra['saved_bytes']):,d} bytes, read back by each request")
    loads = [float(p["commit_R_s"]) for p, _, _ in out["small"]["after"]] + [float(out["full"]["after"][0]["commit_R_s"])]
    makes = [float(p["commit_R_s"]) for p, _, _ in out["small"]["before"]] + [float(out["full"]["before"][0]["commit_R_s"])]
    print(f"   in a request: R made in {min(makes):.2f} to {max(makes):.2f} s before, read back in {min(loads):.2f} to "
          f"{max(loads):.2f} s after (measured; outside the request's time, as since M19)")
    print("== 3. the CPU prover's time of a request, the witness and the proof (measured)")
    for b in BUILDS:
        runs = ", ".join(f"{float(p['request_s']):.3f}" for p, _, _ in out["small"][b])
        fp = out["full"][b][0]
        print(f"   {b:6s}: 16 + 16 tokens at 2^{SMALL[1]}: {runs} s; 512 + 512 tokens at 2^{FULL[1]}: "
              f"{float(fp['request_s']):.3f} s (the witness {float(fp['witness_s']):.3f} s, the proof "
              f"{float(fp['proof_s']):.3f} s), peak {float(fp['peak_rss_MB']) / 1024:.2f} GiB")
    cb, ca = (float(out["control"][b]["request_s"]) for b in BUILDS)
    print(f"   the control just before each full request: {cb:.3f} s before, {ca:.3f} s after: {ca / cb:.3f} times "
          f"(the same code in both builds: how much the machine moved)")
    sw = out["swap"]
    moved = {run: sw[(run, "after")] - sw[(run, "before")] for run, w in sw if w == "before" and (run, "after") in sw}
    print(f"   swap-outs during the requests: none; around R and the controls: "
          + ", ".join(f"{run} {n:,d} pages" for run, n in sorted(moved.items()) if not run.startswith(("full", "before-small", "after-small"))))
    print("== 4. the guest's prover gas on each build's proof, PGU, stage by stage (measured; with the input rows, "
          "derived)")
    for key, what in ((SMALL, "16 + 16 tokens"), (FULL, "512 + 512 tokens")):
        gb_, ga_ = out["gas"]["before"][key], out["gas"]["after"][key]
        print(f"   {what}: {'before':>13s} {'after':>13s}")
        for (name, b), (_, a) in zip(gb_[2], ga_[2]):
            print(f"     {name:24s} {b:>13,d} {a:>13,d}")
        print(f"     {'every stage, reported':24s} {gb_[0]:>13,d} {ga_[0]:>13,d}")
        print(f"     {'with the input rows':24s} {gb_[1]:>13,.0f} {ga_[1]:>13,.0f}")
    print("== 5. after over before (derived); the stop rule: at most 1.05")
    met = True
    for name, (b, a, r) in derive(out).items():
        ok = r <= LIMIT
        met &= ok
        fmt = (lambda x: f"{x:,.3f} s") if name.startswith("time") else (lambda x: f"{x:,.0f} PGU")
        print(f"   {name}: {fmt(b)} before, {fmt(a)} after: {r:.4f}{'' if ok else '  OVER THE LINE'}")
    print(f"   the stop rule is {'met: GPT-2 124M stays within 5 %' if met else 'NOT met'}")
    return met


ELEMENT_BYTES = M19.ELEMENT        # bytes of an element of the field as the prover holds it
SCALES = ("scale31", "scale33")    # the made-up files of scripts/m28-root-scale.sh, by the log of R's elements
DESCRIBED = ("gemma-3-270m", "llama-3.2-1b", "llama-3.1-8b")


def described_parameters(name):
    """The parameters of a model described in descriptions/, from its description's sizes: the embedding (and the
    head if untied), and in each layer the queries, keys, values and output, the MLP (three matrices if gated, two
    if plain), the biases a description names, the norms' gains (and LayerNorm's biases), the query and key norms."""
    d = {}
    with open(os.path.join(ROOT, "descriptions", name + ".txt"), encoding="ascii") as f:
        for line in f:
            if line.strip() and not line.startswith("#"):
                k, v = line.rstrip("\n").split(" ", 1)
                d[k] = v
    n = lambda k: int(d[k])  # noqa: E731
    w, heads, kv, hs, mlp = n("width"), n("heads"), n("kv-heads"), n("head-size"), n("mlp-width")
    norm = 2 * w if d["norm"] == "layernorm" else w
    layer = w * heads * hs + 2 * w * kv * hs + heads * hs * w
    layer += (3 if d["mlp"] == "gated" else 2) * w * mlp
    layer += (2 if d["post-norms"] == "yes" else 1) * 2 * norm + (2 * hs if d["qk-norm"] == "yes" else 0)
    if d["attention-bias"] in ("all", "qkv"):
        layer += (heads + 2 * kv) * hs + (w if d["attention-bias"] == "all" else 0)
    if d["mlp-bias"] == "yes":
        layer += mlp + w
    total = n("layers") * layer + n("vocab") * w + norm
    if d["embedding"].split()[0] == "untied":
        total += n("vocab") * w
    if d["positions"] == "learned":
        total += n("context") * w
    return total


def scale(runs, swap, gpt2_root):
    """The made-up files' R beside GPT-2 124M's, all made by streaming: (name, line, usage) in order of size."""
    rows = [("GPT-2 124M", gpt2_root[0], gpt2_root[1])]
    for name in SCALES:
        line = one(runs, ("after", name), "model_root")
        if line.get("streamed") != "yes":
            fail(f"{name}: R was not made by streaming")
        if (name, "before") not in swap or (name, "after") not in swap:
            fail(f"{name}: no swap-outs read around R")
        if swap[(name, "after")] != swap[(name, "before")]:
            fail(f"{name}: the machine swapped while R was made")
        if int(line["log_n"]) != int(name[len("scale"):]):
            fail(f"{name}: R of 2^{line['log_n']} elements")
        rows.append((f"made up, 2^{line['log_n']}", line, runs[("after", name)]["rusage"]))
    return rows


def report_scale(rows):
    print("== 6. R by streaming at larger sizes, on made-up files of GPT-2's decoder (measured; per column, derived)")
    base = float(rows[0][1]["commit_s"]) / int(rows[0][1]["columns"])
    for name, line, u in rows:
        cols, t = int(line["columns"]), float(line["commit_s"])
        print(f"   {name:16s}: 2^{int(line['log_n'])} elements, {cols:4d} columns of 2^24, file {int(line['file_bytes']):>14,d} "
              f"bytes: committed in {t:8.2f} s, {t / cols:.2f} s a column ({t / cols / base:.2f} times GPT-2's); peak "
              f"{u.get('maximum resident set size', 0) / 2**30:.2f} GiB resident, "
              f"{u.get('peak memory footprint', 0) / 2**30:.2f} GiB footprint; saved {int(line['saved_bytes']):,d} bytes")
    print("   resident memory counts the mapped file's pages, which the system takes back without swapping; the "
          "footprint is the command's own memory")
    print(f"   in a request, the prover still lays R's values out in memory, {ELEMENT_BYTES} bytes each (derived): "
          + ", ".join(f"{(1 << int(line['log_n'])) * ELEMENT_BYTES / 2**30:,.0f} GiB at 2^{int(line['log_n'])}"
                      for _, line, _ in rows))
    print("   the models described in descriptions/, their parameters from the description (derived), and the smallest "
          "power of two that holds them, a lower bound on their R's elements:")
    for name in DESCRIBED:
        p = described_parameters(name)
        print(f"   {name:13s}: {p:>14,d} parameters, at least 2^{(p - 1).bit_length()} elements")


def main(argv):
    args = argv[1:]
    compare_log = scale_log = None
    while args:
        if len(args) >= 2 and args[0] in ("--compare", "--scale"):
            if args[0] == "--compare":
                compare_log = args[1]
            else:
                scale_log = args[1]
            args = args[2:]
        else:
            sys.exit("usage: python3 -I model/m28_general.py [--compare LOG] [--scale LOG]")
    if compare_log is None and scale_log is None:
        compare_log = scale_log = DEFAULT_RECORD
    if compare_log is not None:
        runs, swap = parse(compare_log)
        out = check(runs, swap)
        report(out, compare_log)
        gpt2_root = out["root"][1], out["root"][3]
    else:
        runs0, _ = parse(DEFAULT_RECORD)
        gpt2_root = one(runs0, ("after", "root"), "model_root"), runs0[("after", "root")]["rusage"]
    if scale_log is not None:
        runs, swap = parse(scale_log)
        report_scale(scale(runs, swap, gpt2_root))


if __name__ == "__main__":
    main(sys.argv)
