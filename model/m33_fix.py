#!/usr/bin/env python3
"""Milestone M33's figures (research/soundness-terms-build-b.md, section 7; docs/07-stage4-build-b.md, section 16):
build B's whole request with every challenge drawn from three words a coordinate and a proof of work of 16 bits before
the lookups' challenges and before each opening's queries, on the laptop's CPU, from the RESULT lines of
scripts/m33-fix.sh.

    python3 -I model/m33_fix.py          # the record, research/runs/M33-fix.md
    python3 -I model/m33_fix.py LOG      # a log of scripts/m33-fix.sh (out/m33/fix.log)

What it checks, and exits naming what does not hold:
- the guest programs: before, the one M30's exit test ran (research/runs/M30-general.md); after, the one
  crates/tensor-model-verifier/program.txt records; Q241's another; the slice's and the block's, those of M15's record
  after Q35 and of M17's record, which M33 leaves as they were;
- GPT-2 124M's request of 16 + 16 tokens at 2^22, three times with each build: each accepted on M19's R with its
  reply and crates/model's outputs, R read from its saved file, no swap-out during it, the three proofs of a build one
  file, BEFORE's the file of M30's record (research/runs/M30-llama3.md); AFTER's proofs with three proofs of work,
  Q241's with one; each build's guest accepted stage after stage;
- Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens at 2^22 with AFTER: accepted on the R of their records
  (M29's and M30's), their swap-outs during them reported (a run that swapped gives no time to compare); their
  guest accepted stage after stage, its public values the claim, C
  and the description's SHA-256; every tamper case made refused with exit code 1, its message and the native
  verifier's the one expected, word for word.

What it derives: for each build, the median of the three times, the proof's size and the guest's gas (SP1's report
and with the input rows, model/m14_verifier.py); the ratios of AFTER and Q241 to BEFORE, and the stop rule (AFTER
within 5 % of BEFORE in time and in gas); which way of bringing the queries' term to 2^-100 costs less on these
three; the permutations the searches of AFTER's proofs of work needed, and their share of its proving time.
No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were not
tried. The CPU prover's times predict no GPU, and nothing here compares the speed of two systems: the three builds
are this repository's, on one machine, in one run.

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); whoever runs
scripts/m10-setup.sh is bound by them. Llama 3.2 1B is Meta's model, released under the Llama 3.2 Community License
Agreement; scripts/m30-setup.sh downloads it from Meta's repository, and whoever runs that script is bound by it.
"""
import importlib.util
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M33-fix.md")
M30_EXIT = os.path.join(ROOT, "research", "runs", "M30-general.md")
PROGRAM_TXT = os.path.join(ROOT, "crates", "tensor-model-verifier", "program.txt")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M30 = load("m30_llama3")
M29 = M30.M29
M19, M18, M15, M17 = M29.M19, M29.M18, M29.M15, M29.M17

BUILDS = ("before", "after", "q241")
SMALL_RUNS = 3                    # runs of GPT-2's request of 16 + 16 tokens, each build (scripts/m33-fix.sh)
SMALL_PIECE = M29.SMALL_PIECE     # 2^22: the requests of 16 + 16 tokens and the tamper cases
LIMIT = M29.LIMIT                 # the stop rule: within 5 % of the build before
WORK = 3                          # the proofs of work of a proof since M33: the lookups', the request's opening's, R's
GRIND_BITS = 16                   # crates/tensor/model/src/draw.rs, GRIND_BITS
GEMMA_CASES = M29.GEMMA_CASES + WORK  # crates/tensor/model-prove/src/tamper.rs's cases: one more a proof of work
LLAMA_CASES = M30.LLAMA_CASES + WORK
RE_STEP = re.compile(r"^RESULT m33_step build=(before|after|q241) step=(\S+)$")


def fail(msg):
    sys.exit(f"m33_fix: {msg}")


def parse(paths):
    """model/m29_gemma3.py's parser over this script's steps (`RESULT m33_step`)."""
    saved = M29.RE_STEP
    M29.RE_STEP = RE_STEP
    try:
        return M29.parse(paths)
    finally:
        M29.RE_STEP = saved


def recorded_program():
    """(bytes, SHA-256, key) of crates/tensor-model-verifier/program.txt."""
    rec = {}
    with open(PROGRAM_TXT, encoding="utf-8") as f:
        for line in f:
            if line.strip() and not line.startswith("#"):
                k, v = line.split(" ", 1)
                rec[k] = v.strip()
    return int(rec["elf_bytes"]), rec["elf_sha256"], rec["vkey_bytes32"]


def check_programs(rec):
    progs = {b: M29.one(rec, (b, "program"), "model_program") for b in BUILDS}
    key = {b: (int(p["bytes"]), p["sha256"], p["vkey"]) for b, p in progs.items()}
    if key["before"] != M19.parse(M30_EXIT)["model_program"][-1]:
        fail("the guest before is not the program of M30's exit test")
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


def check_gpt2(rec):
    r_hex = M19.parse(M19.DEFAULT_RECORD)["root"][-1]["R"]
    q = M29.request_file(M19.SMALL_REQUEST)
    small, work, gas, sha = {}, {}, {}, {}
    for b in BUILDS:
        small[b], work[b] = [], []
        for k in range(1, SMALL_RUNS + 1):
            step = (b, f"small{k}")
            small[b].append(M29.accepted(rec, step, M19.SMALL_T, SMALL_PIECE, 16, r_hex, "crates_model"))
            M29.no_swap(rec, f"{b}-small{k}")
            if small[b][-1][0].get("R_from") != "saved":
                fail(f"{b}: R was not read from its saved file")
            if b != "before":
                work[b].append(M29.one(rec, step, "model_work"))
        proofs = {p: s for p, s in rec["shas"].items() if re.search(rf"{b}-32-\d\.proof$", p)}
        if len(proofs) != SMALL_RUNS or len(set(proofs.values())) != 1:
            fail(f"the three proofs of {b} are not one and the same file")
        sha[b] = next(iter(proofs.values()))
        if len({(c["C"], int(p["proof_bytes"])) for p, c, _ in small[b]}) != 1:
            fail(f"the three requests of {b} differ in C or in the proof's size")
        gas[b] = M29.guest(rec, (b, "guest32"), M19.SMALL_T, q, r_hex, M18.SEMANTICS, M19.DESCRIPTION, *small[b][0][:2])
    if len(set(sha.values())) != 3:
        fail("two builds made one proof: the transcripts should differ")
    m30 = {s for p, s in M30.parse([M30.DEFAULT_RECORD])["shas"].items() if re.search(r"/after-32-\d\.proof$", p)}
    if m30 != {sha["before"]}:
        fail("BEFORE's proof is not the file M30's record gives for this request (research/runs/M30-llama3.md)")
    if len({small[b][0][1]["C"] for b in BUILDS}) != 1:
        fail("the builds committed to different requests")
    nonces = {}
    for b in ("after", "q241"):
        each = {w["nonces"] for w in work[b]}
        if len(each) != 1:
            fail(f"the proofs of work of {b}'s three proofs differ")
        nonces[b] = dict(kv.split(":") for kv in next(iter(each)).split(","))
    if sorted(nonces["after"]) != ["lookups.work", "open.request.work", "open.weights.work"]:
        fail("AFTER's proofs do not have the three proofs of work")
    if sorted(nonces["q241"]) != ["lookups.work"]:
        fail("Q241's proofs do not have the lookups' proof of work alone")
    return {"r_hex": r_hex, "small": small, "work": work, "nonces": nonces, "gas": gas, "sha": sha}


def swap_pages(rec, run):
    """The machine's swap-outs during a run, in pages (measured). Gemma's and Llama's requests are here for what
    they accept and refuse, not for their times: a run that swapped is reported, and its time is not a figure to
    compare (as M29's record did with its request at 2^27). GPT-2's runs, on which the stop rule rests, may not swap."""
    sw = rec["swap"]
    if (run, "before") not in sw or (run, "after") not in sw:
        fail(f"no swap-outs read around the run {run}")
    return sw[(run, "after")] - sw[(run, "before")]


def check_model(rec, m, request, semantics, desc, r_hex, outputs, cases):
    q = M29.request_file(request)
    run = f"{m}-32-{SMALL_PIECE}"
    small = M29.accepted(rec, ("after", run), 32, SMALL_PIECE, 16, r_hex, outputs)
    swapped = swap_pages(rec, run)
    p, c, _ = small
    if p.get("R_from") != "saved":
        fail(f"{m}: R was not read from its saved file")
    gas = M29.guest(rec, ("after", f"guest-{run}"), 32, q, r_hex, semantics, desc, p, c)
    lines = rec["runs"][("after", f"{m}-tamper")].get("model_tamper", [])
    each = [t for t in lines if "case" in t]
    totals = [t for t in lines if "refused" in t and "case" not in t]
    made = [t for t in lines if "cases_s" in t]
    if len(each) != cases or any(t["refused"] != "yes" or t["exit"] != "1" or t["public_values_bytes"] != "0"
                                 or t["message"] != t["expected"] or t["native"] != t["expected"] for t in each):
        fail(f"{m}: {len(each)} tamper cases, not every one refused for its reason ({cases} expected)")
    if not totals or totals[-1]["refused"] != str(cases) or totals[-1]["made"] != str(cases) or len(made) != 1:
        fail(f"{m}: the tamper cases' total is not every case made and refused")
    work = [t for t in each if t["name"].endswith("work")]
    if len(work) != WORK or any(not t["location"].startswith("model/src/draw.rs") for t in work):
        fail(f"{m}: the cases of the proofs of work are not refused in crates/tensor/model/src/draw.rs")
    return {"small": small, "gas": gas, "tamper": each, "tamper_s": float(made[0]["cases_s"]), "swapped": swapped}


def derive(g):
    """For each build: the median time, the proof's size, the guest's gas; the ratios to BEFORE."""
    out = {}
    for b in BUILDS:
        out[b] = {"time": statistics.median(float(p["request_s"]) for p, _, _ in g["small"][b]),
                  "proof_s": statistics.median(float(p["proof_s"]) for p, _, _ in g["small"][b]),
                  "bytes": int(g["small"][b][0][0]["proof_bytes"]),
                  "gas": g["gas"][b]["reported"], "gas_inputs": g["gas"][b]["with_inputs"]}
    for b in ("after", "q241"):
        out[b]["ratio"] = {k: out[b][k] / out["before"][k] for k in ("time", "bytes", "gas", "gas_inputs")}
    return out


def report(rec, progs, g, gm, lm, paths):
    print("M33: every challenge from three words a coordinate, and proofs of work of 16 bits; the two ways of the "
          "queries (" + ", ".join(os.path.relpath(p, ROOT) for p in paths) + ")")
    (pr, sl, bl) = progs
    print("== 1. the guest programs (measured)")
    for b, what in (("before", "M30's"), ("after", "M33's, program.txt's"), ("q241", "241 queries, not recorded")):
        p = pr[b]
        print(f"   {b:6s} ({what}): {int(p['bytes']):,d} bytes, SHA-256 {p['sha256'][:8]}…{p['sha256'][-4:]}, key "
              f"{p['vkey'][:10]}…{p['vkey'][-4:]}; SP1's set-up {float(p['setup_s']):.3f} s")
    print(f"   the slice's {sl['sha256'][:8]}… and the block's {bl['sha256'][:8]}…: as M15's and M17's records have them")

    d = derive(g)
    print(f"== 2. GPT-2 124M's request of 16 + 16 tokens at 2^{SMALL_PIECE}, three times each build (measured; the "
          "medians and ratios derived)")
    for b in BUILDS:
        runs = ", ".join(f"{float(p['request_s']):.3f}" for p, _, _ in g["small"][b])
        print(f"   {b:6s}: request_s {runs} s, median {d[b]['time']:.3f} s (the proof's part {d[b]['proof_s']:.3f} s); "
              f"the proof {d[b]['bytes']:,d} bytes, SHA-256 {g['sha'][b][:16]}…; the guest {d[b]['gas']:,d} PGU "
              f"reported, {d[b]['gas_inputs']:,.0f} PGU with the input rows")
    print("   no swap-out during a request; the three proofs of each build one file; the three builds' proofs differ; "
          "BEFORE's is the file of M30's record, byte for byte")
    for b in ("after", "q241"):
        r = d[b]["ratio"]
        print(f"   {b} over before: time {r['time']:.4f}, the proof's size {r['bytes']:.4f}, gas {r['gas']:.4f} "
              f"reported, {r['gas_inputs']:.4f} with the input rows")
    met = all(d["after"]["ratio"][k] <= LIMIT for k in ("time", "gas", "gas_inputs"))
    print(f"   the stop rule is {'met: AFTER stays within 5 % of BEFORE in time and in gas' if met else 'NOT met'}")

    print("== 3. the two ways of bringing the queries' term to 2^-100: 16 bits of work (AFTER) or 241 queries (Q241) "
          "(derived from the measured figures above)")
    a, q = d["after"], d["q241"]
    print(f"   Q241 less AFTER: time {q['time'] - a['time']:+.3f} s (median), the proof {q['bytes'] - a['bytes']:+,d} "
          f"bytes, the guest {q['gas'] - a['gas']:+,d} PGU reported ({q['gas'] / a['gas'] - 1:+.2%})")
    cheaper = q["time"] <= a["time"] and q["bytes"] <= a["bytes"] and q["gas"] <= a["gas"]
    print(f"   241 queries cost less on all three: {'yes' if cheaper else 'no'}")
    n = g["nonces"]["after"]
    perms = sum(int(v) + 1 for v in n.values())
    search = [float(w["search_s"]) for w in g["work"]["after"]]
    print(f"   AFTER's nonces: " + ", ".join(f"{k} {int(v):,d}" for k, v in sorted(n.items()))
          + f"; the permutations a search in order needs, {perms:,d} (2^{GRIND_BITS} = {2 ** GRIND_BITS:,d} expected "
          f"each); its searches took {', '.join(f'{s:.3f}' for s in search)} s, at most "
          f"{max(search) / min(float(p['proof_s']) for p, _, _ in g['small']['after']):.2%} of the proof's part")
    nq = g["nonces"]["q241"]
    print(f"   Q241's nonce: lookups.work {int(nq['lookups.work']):,d}"
          + (" (AFTER's: the transcript is the same up to it)" if nq["lookups.work"] == n["lookups.work"] else ""))

    print(f"== 4. Gemma 3 270M and Llama 3.2 1B with AFTER, 16 + 16 tokens at 2^{SMALL_PIECE} (measured; the gas with "
          "the input rows derived)")
    for name, m in (("Gemma 3 270M", gm), ("Llama 3.2 1B", lm)):
        p, c, u = m["small"]
        print(f"   {name}: request_s {float(p['request_s']):.3f} s (the proof {float(p['proof_s']):.3f} s), verified "
              f"natively in {float(p['verify_native_s']):.3f} s; the proof {int(p['proof_bytes']):,d} bytes; R's values "
              f"from {p.get('R_values')}; the guest stage after stage, exit code 0, public values the claim, C and the "
              f"description's SHA-256: {m['gas']['reported']:,d} PGU reported, {m['gas']['with_inputs']:,.0f} PGU "
              f"with the input rows")
        print(f"   {name}'s request: the machine swapped out {m['swapped']:,d} pages during it"
              + (": its time is not a figure to compare" if m["swapped"] else ""))
        print(f"   {name}'s tamper cases: {len(m['tamper'])} made in {m['tamper_s']:.1f} s and refused, natively and in "
              f"the guest, each with exit code 1, no public values and its message word for word ({WORK} of them the "
              f"proofs of work; a refused case shows that this change was refused, and nothing about changes that were "
              f"not tried)")
    return met


def main(argv):
    paths = argv[1:] or [DEFAULT_RECORD]
    rec = parse(paths)
    progs = check_programs(rec)
    g = check_gpt2(rec)
    gemma_r = M29.one(M29.parse([M29.DEFAULT_RECORD]), ("after", "gemma-root"), "model_root")["R"]
    llama_r = M29.one(M30.parse([M30.DEFAULT_RECORD]), ("after", "llama-root"), "model_root")["R"]
    gm = check_model(rec, "gemma", M29.GEMMA_SMALL_REQUEST, M29.SEMANTICS, M29.GEMMA_DESC, gemma_r, "crates_gemma3",
                     GEMMA_CASES - 1)  # every case but the window's, which a request shorter than the window lacks
    lm = check_model(rec, "llama", M30.LLAMA_SMALL_REQUEST, M30.SEMANTICS, M30.LLAMA_DESC, llama_r, "crates_llama3",
                     LLAMA_CASES)
    if not report(rec, progs, g, gm, lm, paths):
        sys.exit(1)


if __name__ == "__main__":
    main(sys.argv)
