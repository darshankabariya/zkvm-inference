#!/usr/bin/env python3
"""Milestone M30's figures (plan/ROADMAP.md, item 23, part 2; docs/07-stage4-build-b.md, section 15): Llama 3.2 1B
through build B's general prover on the laptop's CPU, its R's values read from the mapped weights file, and GPT-2
124M against the build before, from the RESULT lines of scripts/m30-llama3.sh.

    python3 -I model/m30_llama3.py                 # the record, research/runs/M30-llama3.md
    python3 -I model/m30_llama3.py LOG             # a log of scripts/m30-llama3.sh (out/m30/llama3.log)
    python3 -I model/m30_llama3.py --derive [LOG]  # Llama 3.2 1B's request of 16 + 16 tokens and its full request:
                                                   # their peak memory, derived

What it checks, and exits naming what does not hold:
- the guest programs: before, M28's (research/runs/M28-general.md); after, the one M30's exit test ran
  (research/runs/M30-general.md), which crates/tensor-model-verifier/program.txt records; the slice's and the block's,
  those of M15's record after Q35 and of M17's record, which M30 leaves as they were;
- GPT-2 124M, as model/m29_gemma3.py checks it: R by streaming M19's root; the six proofs of its request of 16 + 16
  tokens one file (M30 changed nothing of GPT-2's statement or its transcript); each build's guest accepted;
- Llama 3.2 1B: R's file is the one its request names, R made by streaming and saved with its description; the
  request of 16 + 16 tokens accepted on R, its reply the request file's and its outputs crates/llama3's, R's values
  read from the mapped file; its guest accepted stage after stage, its public values the claim, C and the SHA-256 of
  descriptions/llama-3.2-1b.txt; every one of the 53 tamper cases refused; no swap-out during R or the request;
- Gemma 3 270M's request of 16 + 16 tokens with R's values read from the mapped file and laid out in memory: the
  two proofs one file, byte for byte (milestone M30's test of the mapped file on a model whose R fits in memory).

What it derives: the ratios of the stop rule (after over before, at most 1.05: the median of three runs for the
time, the guest's prover gas on the first proof); the guest's gas with the input rows (model/m14_verifier.py); and,
before the runs, the peak memory of Llama 3.2 1B's request of 16 + 16 tokens and of its full request of 512 + 512
(`derive_small`, `derive_full`, their assumptions written there). No security claim: a refused tamper case shows that
this change was refused, and nothing about changes that were not tried. The CPU prover's times predict no GPU, and
nothing here compares the speed of two systems: the two builds are this repository's, on one machine, in one run.

Llama 3.2 1B is Meta's model, released under the Llama 3.2 Community License Agreement; scripts/m30-setup.sh
downloads it from Meta's repository, and whoever runs that script is bound by it.
"""
import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M30-llama3.md")
M30_EXIT = os.path.join(ROOT, "research", "runs", "M30-general.md")
LLAMA_DESC = os.path.join(ROOT, "descriptions", "llama-3.2-1b.txt")
LLAMA_SMALL_REQUEST = os.path.join(ROOT, "tests", "requests", "llama3-1b-16x16.txt")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M29 = load("m29_gemma3")
M28, M19 = M29.M28, M29.M19

LIMIT = M29.LIMIT                 # the stop rule: within 5 % of the build before
SMALL_PIECE = M29.SMALL_PIECE     # the requests of 16 + 16 tokens, and the tamper cases (scripts/m30-llama3.sh)
LLAMA_CASES = 53                  # crates/tensor/model-prove/src/tamper.rs's cases of Llama 3's form, as
                                  # crates/tensor-host/tests/llama3.rs holds them: the 34 of every model (the proof's
                                  # 22, the claim's 9, the description's 3) and 19 of the witness (LLAMA_MODULES)
SEMANTICS = b"intllama3-v1"       # SPEC-0005's identifier, in the claim of a request of Llama 3.2 1B
ELEMENT = M29.ELEMENT             # a base field element laid out, 8 bytes
TREE_BYTES_A_LEAF = M29.TREE_BYTES_A_LEAF
GIB = M29.GIB
RE_STEP = re.compile(r"^RESULT m30_step build=(before|after) step=(\S+)$")


def fail(msg):
    sys.exit(f"m30_llama3: {msg}")


def parse(paths):
    """model/m29_gemma3.py's parser over this script's steps (`RESULT m30_step`)."""
    saved = M29.RE_STEP
    M29.RE_STEP = RE_STEP
    try:
        return M29.parse(paths)
    finally:
        M29.RE_STEP = saved


def layout(rec):
    lay = {int(f_["T"]): f_ for f_ in rec["runs"].get(("after", "llama-sizes"), {}).get("model_layout", [])}
    if 32 not in lay or 1024 not in lay:
        fail("Llama 3.2 1B is not laid out at 32 and 1,024 positions")
    return lay


def check_llama(rec):
    out = {"layout": layout(rec)}
    q = M29.request_file(LLAMA_SMALL_REQUEST)
    root = M29.one(rec, ("after", "llama-root"), "model_root")
    r_hex = root["R"]
    if root["sha256"] != q["commitment"] or q["semantics"] != SEMANTICS.decode():
        fail("Llama 3.2 1B's weights file is not the one its request names")
    if root.get("streamed") != "yes" or root.get("description_sha256") != M29.description(LLAMA_DESC)[0]:
        fail("Llama 3.2 1B's R was not made by streaming and saved with its description")
    M29.no_swap(rec, "llama-root")
    out["root"] = (root, rec["runs"][("after", "llama-root")]["rusage"])
    run = f"llama-32-{SMALL_PIECE}"
    out["small"] = M29.accepted(rec, ("after", run), 32, SMALL_PIECE, 16, r_hex, "crates_llama3")
    M29.no_swap(rec, run)
    p, c, _ = out["small"]
    if p.get("R_values") != "file" or p.get("R_from") != "saved":
        fail("Llama 3.2 1B's request did not read R's values from the mapped file and R from its saved file")
    out["gas"] = M29.guest(rec, ("after", f"guest-{run}"), 32, q, r_hex, SEMANTICS, LLAMA_DESC, p, c)
    cases = rec["runs"][("after", "llama-tamper")].get("model_tamper", [])
    each = [t for t in cases if "case" in t]
    totals = [t for t in cases if "refused" in t and "case" not in t]
    if len(each) != LLAMA_CASES or any(t["refused"] != "yes" or t["exit"] != "1" for t in each):
        fail(f"{len(each)} tamper cases, not every one refused with exit code 1 ({LLAMA_CASES} expected)")
    if not totals or totals[-1]["refused"] != str(LLAMA_CASES) or totals[-1]["made"] != str(LLAMA_CASES):
        fail("the tamper cases' total is not every case made and refused")
    made = [t for t in cases if "cases_s" in t]
    if len(made) != 1 or made[0].get("R_values") != "file":
        fail("the tamper cases were not made with R's values read from the mapped file")
    out.update(tamper=each, tamper_s=float(made[0]["cases_s"]), r_hex=r_hex)
    return out


def check_mapped(rec):
    """Gemma 3 270M's request of 16 + 16 tokens, R's values from the mapped file and in memory: one proof."""
    q = M29.request_file(M29.GEMMA_SMALL_REQUEST)
    out = {}
    for way in ("file", "memory"):
        run = f"gemma-32-{SMALL_PIECE}-{way}"
        p, c, u = accepted_any_r(rec, ("after", run), q)
        if p.get("R_values") != way:
            fail(f"{run}: R's values were not read {'from the file' if way == 'file' else 'from memory'}")
        M29.no_swap(rec, run)
        out[way] = (p, c, u)
    proofs = {path: sha for path, sha in rec["shas"].items() if re.search(r"gemma-32-\d+-(file|memory)\.proof$", path)}
    if len(proofs) != 2 or len(set(proofs.values())) != 1:
        fail("Gemma 3 270M's two proofs, R's values from the mapped file and in memory, are not one file")
    if out["file"][1]["R"] != out["memory"][1]["R"]:
        fail("Gemma 3 270M's two requests are not on one R")
    out["sha"] = next(iter(proofs.values()))
    return out


def accepted_any_r(rec, step, q):
    """M29.accepted for a request of Gemma 3 270M on the R its claim names."""
    p, c = M29.one(rec, step, "model_prove"), M29.one(rec, step, "model_claim")
    if (int(p["T"]), int(p["piece"])) != (32, SMALL_PIECE):
        fail(f"{step}: not a request of 32 positions at 2^{SMALL_PIECE}")
    if (c["accepted"], c["reply_equal_request"], c.get("outputs_equal_crates_gemma3")) != ("yes",) * 3:
        fail(f"{step}: the request was not accepted with its reply and crates/gemma3's outputs")
    return p, c, rec["runs"][step]["rusage"]


def m29_gemma_small():
    """Gemma 3 270M's request of 16 + 16 tokens at 2^22 in M29's record (measured): its peak footprint and resident
    memory, its cells and the products' outputs, R's values in use, the saved commitment of R it read back."""
    rec = M29.parse([M29.DEFAULT_RECORD])
    gm = M29.check_gemma(rec)
    p, _, u = gm[SMALL_PIECE]
    root, _ = gm["root"]
    return {"footprint": u["peak memory footprint"], "resident": u["maximum resident set size"],
            "cells": int(p["cells_elements"]), "outputs": int(p["outputs_elements"]),
            "r_used": int(gm["layout"][32]["r_used"]), "saved": int(root["saved_bytes"])}


def weights_bytes(rec):
    """The weights file's size, from the line of R by streaming (measured), if the log has it."""
    lines = rec["runs"].get(("after", "llama-root"), {}).get("model_root", [])
    return int(lines[-1]["file_bytes"]) if lines else None


def derive_small(lay, weights):
    """Llama 3.2 1B's request of 16 + 16 tokens at 2^22, R's values read from the mapped file: its peak memory,
    derived before it is run from Gemma 3 270M's same request in M29 (measured: R laid out, the cells in memory).
    Gemma's footprint is taken apart in four:
    - R's values laid out, 8 bytes each (counted: R's elements in use), which the 1B does not lay out: its values are
      read from the mapped weights file, whose pages count in the resident memory and not in the footprint (they are
      the file's, and the system can drop them);
    - the cells and the products' outputs, 8 bytes each (counted: the request's line);
    - the saved commitment of R read back, its tree (counted: its file's size), the same size for both models, whose
      trees have 2^25 leaves (crates/tensor/model-prove's HEIGHT_LOG);
    - the rest, taken to grow with the request's cells (an assumption: the commitment's columns and the sumchecks'
      tables grow with them; R's columns in flight, as many as the threads, and the batching's vectors do not, so the
      figure is high).
    The 1B's outputs are taken to grow with the cells too. Two ways are derived: the cells in memory, and in mapped
    files (`tensor model-prove`'s STORE), where they leave the footprint for the resident memory."""
    g = m29_gemma_small()
    cells = int(lay[32]["request_used"])
    grow = cells / g["cells"]
    g_r = g["r_used"] * ELEMENT
    g_cells = (g["cells"] + g["outputs"]) * ELEMENT
    g_rest = g["footprint"] - g_r - g_cells - g["saved"]
    m_cells = g_cells * grow
    m_rest = g_rest * grow
    mapped = m_rest + g["saved"]
    memory = mapped + m_cells
    return {"gemma": g, "cells": cells, "grow": grow, "g_r": g_r, "g_cells": g_cells, "g_rest": g_rest,
            "m_cells": m_cells, "m_rest": m_rest, "memory": memory, "mapped": mapped, "weights": weights}


def derive_full(lay, small=None):
    """Llama 3.2 1B's full request of 512 + 512 tokens, its cells and the products' outputs in mapped files and R's
    values read from the mapped weights file: its peak memory, derived two ways, at the smallest piece of 2^24, 2^26
    and 2^28 that holds the request (`tensor model-sizes`), one lookup argument's tree held whole there (counted):
    - high: as model/m29_gemma3.py derives Gemma 3 270M's, from GPT-2 124M's full request in M28's exit test
      (measured), its footprint less its R's values and one argument's tree taken to grow with the request's cells;
    - low, once the 1B's request of 16 + 16 tokens is measured (`small`): its footprint less its cells and outputs in
      memory and one argument's tree at 2^22 (counted), the rest taken not to grow with the cells (an assumption: the
      1B's rest is below Gemma 3 270M's, whose request has 0.56 times its cells; GPT-2 124M's is about the same at 16 +
      16 tokens and at 512 + 512, 35 times the cells).
    The resident memory adds the mapped files' pages in use, taken from GPT-2's full request and grown with the cells.
    Its cells' files take 8 bytes an element on the disk."""
    g = M29.gpt2_full()
    full = lay[1024]
    cells = int(full["request_used"])
    grow = cells / g["cells"]
    piece = next(k for k in (24, 26, 28) if full[f"arguments_{k}"] != "none")
    g_rest = g["footprint"] - g["r_used"] * ELEMENT - TREE_BYTES_A_LEAF * 2 ** g["piece"]
    m_rest = g_rest * grow
    m_tree = TREE_BYTES_A_LEAF * 2 ** piece
    footprint = m_rest + m_tree
    g_mapped = g["resident"] - g["footprint"]
    out = {"gpt2": g, "cells": cells, "grow": grow, "piece": piece, "g_rest": g_rest, "m_rest": m_rest,
           "m_tree": m_tree, "footprint": footprint, "resident": footprint + g_mapped * grow,
           "disk": cells * ELEMENT}
    if small is not None:
        p, _, u = small
        in_memory = (int(p["cells_elements"]) + int(p["outputs_elements"])) * ELEMENT if p["store"] == "memory" else 0
        s_rest = u["peak memory footprint"] - in_memory - TREE_BYTES_A_LEAF * 2 ** SMALL_PIECE
        out.update(s_footprint=u["peak memory footprint"], s_cells=in_memory, s_rest=s_rest, low=s_rest + m_tree)
    return out


def report_derive(lay, weights=None, free=None, page=16384, small=None):
    s, f = derive_small(lay, weights), derive_full(lay, small)
    g = s["gemma"]
    print("Llama 3.2 1B's peak memory, derived before it is run")
    print(f"   16 + 16 tokens at 2^{SMALL_PIECE}, R's values from the mapped file: from Gemma 3 270M's at 2^{SMALL_PIECE} "
          f"(M29, measured): {g['footprint'] / GIB:.2f} GiB footprint, of which R's values laid out "
          f"{s['g_r'] / GIB:.2f} GiB, the cells and outputs {s['g_cells'] / GIB:.2f} GiB, R's saved tree "
          f"{g['saved'] / GIB:.2f} GiB (counted); the rest {s['g_rest'] / GIB:.2f} GiB, taken to grow with the cells, "
          f"{s['cells']:,d} over {g['cells']:,d} ({s['grow']:.3f} times)")
    extra = f", {(s['mapped'] + s['m_cells'] + weights) / GIB:.1f} GiB resident with the weights file's and the cells' pages" \
        if weights else ""
    print(f"     derived: {s['memory'] / GIB:.1f} GiB footprint with the cells in memory; {s['mapped'] / GIB:.1f} GiB with "
          f"them in mapped files{extra}")
    print(f"   512 + 512 tokens at 2^{f['piece']}, its cells mapped: from GPT-2 124M's full request (M28's exit test, "
          f"measured): the rest {f['g_rest'] / GIB:.2f} GiB, taken to grow with the cells, {f['cells']:,d} over "
          f"{f['gpt2']['cells']:,d} ({f['grow']:.3f} times); one argument's tree {f['m_tree'] / GIB:.2f} GiB (counted)")
    print(f"     derived, high: {f['footprint'] / GIB:.1f} GiB footprint, {f['resident'] / GIB:.1f} GiB resident with the "
          f"mapped files' pages; its cells' files {f['disk'] / GIB:,.0f} GiB on the disk")
    if "low" in f:
        print(f"   the same from the 1B's request of 16 + 16 tokens at 2^{SMALL_PIECE} (measured above): {f['s_footprint'] / GIB:.2f}"
              f" GiB footprint, less its cells and outputs in memory {f['s_cells'] / GIB:.2f} GiB and one argument's tree "
              f"{TREE_BYTES_A_LEAF * 2 ** SMALL_PIECE / GIB:.2f} GiB (counted): the rest {f['s_rest'] / GIB:.2f} GiB, taken not "
              f"to grow with the cells")
        print(f"     derived, low: {f['low'] / GIB:.1f} GiB footprint with one argument's tree at 2^{f['piece']}")
    if free is not None:
        left = M29.free_bytes(free, page)
        print(f"   the machine left {left / GIB:.1f} GiB free, inactive or speculative at the start of the run "
              f"(measured): the request of 16 + 16 tokens with its cells mapped "
              f"{'fits' if s['mapped'] < left else 'does NOT fit'}, in memory "
              f"{'fits' if s['memory'] < left else 'does NOT fit'}; the full request "
              f"{'fits' if f['footprint'] < left else 'does NOT fit'} derived high"
              + (f", {'fits' if f['low'] < left else 'does NOT fit'} derived low" if "low" in f else ""))
    return s, f


def report(rec, progs, g, lm, mp, paths, page):
    print("M30: Llama 3.2 1B through build B's general prover, and GPT-2 124M against the build before ("
          + ", ".join(os.path.relpath(p, ROOT) for p in paths) + ")")
    bp, ap, sl, bl = progs["programs"]
    print("== 1. the guest programs (measured)")
    print(f"   whole request, before (M28's): {int(bp['bytes']):,d} bytes, SHA-256 {bp['sha256'][:8]}…, key "
          f"{bp['vkey'][:10]}…; SP1's set-up {float(bp['setup_s']):.3f} s")
    print(f"   whole request, after (M30's exit test's): {int(ap['bytes']):,d} bytes, SHA-256 {ap['sha256']}, key "
          f"{ap['vkey']}; SP1's set-up {float(ap['setup_s']):.3f} s on the laptop")
    print(f"   the slice's {sl['sha256'][:8]}… and the block's {bl['sha256'][:8]}…: as M15's and M17's records have them")

    print("== 2. GPT-2 124M against the build before (measured; the ratios derived)")
    root, ru = g["gpt2_root"]
    print(f"   R by streaming: {root['R'][:8]}…, M19's; {float(root['commit_s']):.2f} s")
    for b in M29.BUILDS:
        runs = ", ".join(f"{float(p['request_s']):.3f}" for p, _, _ in g["small"][b])
        peak = max(u.get("peak memory footprint", 0) for _, _, u in g["small"][b]) / GIB
        print(f"   {b:6s}: 16 + 16 tokens at 2^{SMALL_PIECE}, request_s {runs} s; peak footprint {peak:.2f} GiB")
    p0, c0, _ = g["small"]["after"][0]
    print(f"   the six proofs: one file, SHA-256 {g['proof_sha'][:16]}…, {int(p0['proof_bytes']):,d} bytes; C "
          f"{c0['C'][:8]}…; no swap-out during a request")
    met = True
    for name, (b, a, r) in M29.derive_compare(g).items():
        ok = r <= LIMIT
        met &= ok
        fmt = (lambda x: f"{x:,.3f} s") if name.startswith("time") else (lambda x: f"{x:,.0f} PGU")
        print(f"   {name}: {fmt(b)} before, {fmt(a)} after: {r:.4f}{'' if ok else '  OVER THE LINE'}")
    print(f"   the stop rule is {'met: GPT-2 124M stays within 5 % of M28' if met else 'NOT met'}")

    print("== 3. Llama 3.2 1B (measured; the gas with the input rows derived)")
    for t in (32, 1024):
        lay = lm["layout"][t]
        print(f"   laid out at {t:,d} positions: {int(lay['domains'])} domains, {int(lay['products'])} products, "
              f"the request's cells {int(lay['request_used']):,d} (2^{lay['request_log_n']}, {lay['request_columns']} "
              f"columns), R {int(lay['r_used']):,d} (2^{lay['r_log_n']}, {lay['r_columns']} columns); lookup arguments "
              f"at 2^24, 2^26, 2^28: {lay['arguments_24']}, {lay['arguments_26']}, {lay['arguments_28']}")
    root, ru = lm["root"]
    print(f"   R by streaming: {root['R']}: {int(root['file_bytes']):,d} bytes of weights, 2^{root['log_n']} in "
          f"{root['columns']} columns, committed in {float(root['commit_s']):.2f} s ({ru.get('real', 0):.2f} s the "
          f"command); peak {ru.get('maximum resident set size', 0) / GIB:.2f} GiB resident, "
          f"{ru.get('peak memory footprint', 0) / GIB:.2f} GiB footprint; saved, {int(root['saved_bytes']):,d} bytes")
    p, c, u = lm["small"]
    print(f"   16 + 16 tokens at 2^{SMALL_PIECE}, R's values from the mapped file: request_s {float(p['request_s']):.3f} s "
          f"(the witness {float(p['witness_s']):.3f} s, the proof {float(p['proof_s']):.3f} s; R read back in "
          f"{float(p['commit_R_s']):.2f} s), verified natively in {float(p['verify_native_s']):.3f} s; the proof "
          f"{int(p['proof_bytes']):,d} bytes; peak {u.get('peak memory footprint', 0) / GIB:.2f} GiB footprint, "
          f"{u.get('maximum resident set size', 0) / GIB:.2f} GiB resident; C {c['C'][:8]}…")
    gas = lm["gas"]
    print(f"   the guest on it (lookup arguments in the form of one tree an argument, a piece of 2^{SMALL_PIECE}), stage "
          f"by stage, exit code 0, public values the claim, C and the description's SHA-256:")
    for name, gas_, cycles in gas["stages"]:
        print(f"     {name:24s} {gas_:>13,d} PGU {cycles:>14,d} cycles")
    print(f"     every stage, reported {gas['reported']:,d} PGU; with the input rows {gas['with_inputs']:,.0f} PGU "
          f"(derived)")
    print(f"   the tamper cases at 2^{SMALL_PIECE}, R's values from the mapped file: {len(lm['tamper'])} made in "
          f"{lm['tamper_s']:.1f} s, {len(lm['tamper'])} refused, natively and in the guest, each with exit code 1 (a "
          f"refused case shows that this change was refused, and nothing about changes that were not tried)")

    print("== 4. R's values from the mapped file against R laid out in memory, on Gemma 3 270M (measured)")
    for way in ("file", "memory"):
        p, _, u = mp[way]
        print(f"   {way:6s}: 16 + 16 tokens at 2^{SMALL_PIECE}, request_s {float(p['request_s']):.3f} s; peak "
              f"{u.get('peak memory footprint', 0) / GIB:.2f} GiB footprint, "
              f"{u.get('maximum resident set size', 0) / GIB:.2f} GiB resident")
    print(f"   the two proofs: one file, SHA-256 {mp['sha'][:16]}…")
    sizes = M29.one(rec, ("after", f"gemma-32-{SMALL_PIECE}-memory"), "model_sizes")
    laid = 8 * 2 ** int(sizes["r_log_n"])
    diff = mp["memory"][2].get("peak memory footprint", 0) - mp["file"][2].get("peak memory footprint", 0)
    print(f"   laid out less from the file: {diff / GIB:.2f} GiB of footprint; R's values laid out at their padded "
          f"size, 2^{sizes['r_log_n']} of 8 bytes: {laid / GIB:.2f} GiB (derived)")
    (pl, _, ul), (pg, _, ug) = lm["small"], mp["file"]
    cells = 8 * (int(pl["cells_elements"]) + int(pl["outputs_elements"])
                 - int(pg["cells_elements"]) - int(pg["outputs_elements"]))
    foot = ul.get("peak memory footprint", 0) - ug.get("peak memory footprint", 0)
    print(f"   Llama 3.2 1B's request less Gemma 3 270M's, both with R's values from the file: {foot / GIB:.2f} GiB of "
          f"footprint; their cells and the products' outputs in memory, 8 bytes each: {cells / GIB:.2f} GiB (derived)")
    return met


def main(argv):
    args = argv[1:]
    derive_only = bool(args) and args[0] == "--derive"
    paths = args[1:] if derive_only else args
    paths = paths or [DEFAULT_RECORD]
    if derive_only:
        rec = parse(paths)
        page = int(rec["machine"].get("sysctl -n vm.pagesize", "16384"))
        report_derive(layout(rec), weights_bytes(rec), rec["free"].get("start"), page)
        return
    rec = parse(paths)
    page = int(rec["machine"].get("sysctl -n vm.pagesize", "16384"))
    progs = M29.check_programs(rec, M30_EXIT)
    g = M29.check_gpt2(rec)
    lm = check_llama(rec)
    mp = check_mapped(rec)
    met = report(rec, progs, g, lm, mp, paths, page)
    report_derive(lm["layout"], weights_bytes(rec), rec["free"].get("start"), page, lm["small"])
    if not met:
        sys.exit(1)


if __name__ == "__main__":
    main(sys.argv)
