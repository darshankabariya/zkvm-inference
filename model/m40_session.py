#!/usr/bin/env python3
"""Milestone M40: the session's order (CARD_SP1, crates/tensor-host/src/card.rs) and the card's memory, before any card
runs it, from research/runs/M40-session.md.

`tensor card-session` with CARD_SP1=beside (the default, milestone M35's order) starts SP1's client, and with it SP1's
GPU server, before its first request, and proves each request's tensor proof and SP1's proof in turn: SP1's server
sits on the card beside the engine's pool, which keeps the engine's highest memory (its release threshold keeps
everything, crates/tensor-card/cuda/card.cu). With CARD_SP1=after it makes every tensor proof first, gives the card
back (the pool trimmed to nothing and the table's own buffers freed), and only then starts SP1's client and makes
the SP1 proofs. The tensor proofs, claims and SP1's public values are the same bytes in either order
(crates/tensor-host/tests/session.rs, on synth-b).

Run: python3 -I model/m40_session.py [RECORD]        RECORD: default research/runs/M40-session.md

1. The census by order (the record's section 1, scripts/m40-census.sh): the four models' requests of 512 + 512 tokens
   at a piece of 2^28, every block held, at beside and at after. In each order every line of a model's census but
   `form_order` must be the same, and the same as milestone M38's census of that model (research/runs/M38-census.md,
   model/m38_census.py); `form_order` must give the engine's peak in the tensor phase in both orders, and beside SP1's
   server the peak at beside and nothing at after. Section 2 must hold the refusal of an unknown order.
2. The card's peak by order, derived: beside, the engine's peak, the process's own and SP1's server at once (M38's
   census's "beside"); after, the higher of the tensor phase (the engine's peak and the process's own, M38's
   "SP1's server not beside") and the SP1 phase (SP1's server and what the process keeps once it has given the card
   back). No card has run the order yet, so what the process keeps is a range, from nothing to all of its own; for
   a model whose engine's peak is above SP1's server's, the card's peak is the tensor phase's at either end. Each
   against LIMIT and LINE (model/m38_census.py's, assumed).
3. The measured figures of milestone M38's run on one H200 that bear on the order (research/runs/M38-h200.md,
   model/m38_h200.py): SP1's server's own memory, read per process, and the tensor process's own while SP1's server
   proved (under beside it holds the engine's pool then; under after it gives it back first).
4. The record's tests (sections 3 and 4): the session's two orders on synth-b and the refusals (tests/session.rs),
   the census's order (tests/order.rs), and the card's step rehearsed (tests/m20/test_m40.py), each passed.
5. The GPU-hours of M40's own part of a rented run, projected: two sessions of milestone M35's five requests of GPT-2
   124M (scripts/m40-session.sh), M38's way "all" at beside and at after, each from the session M38 measured with
   those switches (model/m38_h200.py), and request 0's SP1 proof of each verified again; the rented run's own set-up,
   build and checks are not M40's and not counted.

Grades (README.md): the census's lines are derived (by `tensor model-memory-form`, from the statement: no witness, no
weights); M38's samples and seconds are measured; the process's own and SP1's server of M38's census are derived from
measured samples (model/m38_census.py); every sum, peak and ratio here is derived; the GPU-hours are projected, on the
assumptions of ASSUMED. No security claim. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2
and Llama 3.1 Community License Agreements; whoever runs scripts/m10-setup.sh or scripts/m30-setup.sh is bound by them.
"""
import functools
import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M40-session.md")
ORDERS = ("beside", "after")
MODELS = ["GPT-2 124M", "Gemma 3 270M", "Llama 3.2 1B", "Llama 3.1 8B"]
BIG = "Llama 3.1 8B"
SESSIONS = 2                # scripts/m40-session.sh: one session at beside, one at after
VERIFIED = 2                # request 0's SP1 proof of each order, verified again
# Assumptions of the projection: (taken, low, high).
ASSUMED = {
    # A session at beside over M38's session of the same switches and order (measured): the same work.
    "beside_over_m38": (1.00, 0.95, 1.10),
    # A session at after over M38's: the same work in another order, the card given back once, SP1's server started
    # once as before.
    "after_over_m38": (1.00, 0.95, 1.20),
    # `tensor card-sp1-verify`, seconds: SP1's light client, its key's set-up and the verification, on the CPU.
    "verify_s": (30.0, 10.0, 120.0),
}
TESTS = {  # the record's section: the tests that must have passed in it
    3: ["the_sessions_two_orders_give_the_same_proofs", "the_session_refuses_an_order_or_a_prover_it_does_not_know",
        "the_census_counts_the_engine_beside_sp1s_server_by_the_order", "the_census_refuses_an_order_it_does_not_know"],
    4: ["test_the_step_passes_on_the_lines_the_code_prints", "test_the_peaks_of_each_order"],
}


def load(name):
    if name in sys.modules:
        return sys.modules[name]
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def refuse(path, why):
    sys.exit(f"{path}: {why}")


def words(line):
    """The key=value words of a RESULT line."""
    return dict(w.split("=", 1) for w in line.split()[2:] if "=" in w)


def parse(path):
    """{section: {part: [lines]}} of the record, the part '' before a section's first ### heading."""
    out, sec, part = {}, None, ""
    try:
        f = open(path, encoding="utf-8")
    except OSError as e:
        refuse(path, e.strerror)
    with f:
        for line in f:
            line = line.rstrip("\n")
            m = re.match(r"^## (\d+)\. ", line)
            if m:
                sec, part = int(m.group(1)), ""
                out[sec] = {"": []}
                continue
            m = re.match(r"^### (.+)$", line)
            if m and sec is not None:
                part = m.group(1).strip()
                out[sec][part] = []
                continue
            if sec is not None:
                out[sec][part].append(line)
    for k in (1, 2, 3, 4):
        if k not in out:
            refuse(path, f"no section '## {k}.'")
    return out


def census_by_order(path, rec):
    """Section 1: {model: {order: census}}, each held to the other order's and to M38's census of the model."""
    m38 = load("m38_census")
    theirs = m38.models(m38.DEFAULT_RECORD, m38.parse(m38.DEFAULT_RECORD))
    out = {}
    for model in MODELS:
        out[model] = {}
        for order in ORDERS:
            part = f"{model}, {order}"
            lines = rec[1].get(part)
            if lines is None:
                refuse(path, f"section 1: no part '{part}'")
            if not any(l.startswith("$ ") and f"CARD_SP1={order} " in l for l in lines):
                refuse(path, f"section 1, {part}: not run with CARD_SP1={order}")
            c = m38.census(path, lines, f"section 1, {part}")
            x = c["census"]
            if (x["T"], x["R"], x["piece"], x["setting"]) != ("1024", "512", "28", "all"):
                refuse(path, f"section 1, {part}: not 512 + 512 tokens at 2^28, every block")
            order_lines = [words(l) for l in lines if l.startswith("RESULT form_order ")]
            if len(order_lines) != 1:
                refuse(path, f"section 1, {part}: not one line form_order")
            o = order_lines[0]
            beside = c["peak"] if order == "beside" else 0
            if (o["sp1"], int(o["engine_tensor_phase_bytes"]), int(o["engine_beside_sp1_bytes"])) != (order, c["peak"], beside):
                refuse(path, f"section 1, {part}: the line form_order is not the order's")
            c["lines"] = [l for l in lines if l.startswith("RESULT form_") and not l.startswith("RESULT form_order ")]
            c["order"] = o
            out[model][order] = c
        if out[model]["beside"]["lines"] != out[model]["after"]["lines"]:
            refuse(path, f"section 1, {model}: the order changed the census")
        ref = theirs[f"{model}, every block"]
        mine = out[model]["beside"]
        if (mine["peak"], mine["phase"], mine["phases"]) != (ref["peak"], ref["phase"], ref["phases"]):
            refuse(path, f"section 1, {model}: the engine's census is not M38's (research/runs/M38-census.md)")
    refused = [l for l in rec[2][""] if l.startswith("tensor: CARD_SP1=")]
    if refused != ["tensor: CARD_SP1=first: beside or after"] or "exit=1" not in rec[2][""]:
        refuse(path, "section 2: the unknown order not refused, with its reason and exit code 1")
    return out


def tests(path, rec):
    """Sections 3 and 4: each named test passed, and each run's summary ok."""
    for sec, names in TESTS.items():
        lines = [l for part in rec[sec].values() for l in part]
        for name in names:
            if not any(re.match(rf"^test {re.escape(name)}( - should panic)? \.\.\. ok$", l) or
                       re.match(rf"^{re.escape(name)} \(.*\) \.\.\. ok$", l) for l in lines):
                refuse(path, f"section {sec}: the test {name} did not pass")
        if any(re.search(r"\bFAILED\b|\bfailed\b", l) and "0 failed" not in l for l in lines):
            refuse(path, f"section {sec}: a run failed")


@functools.lru_cache(maxsize=None)
def measured():
    """M38's run on one H200: SP1's server's own and the tensor process's own while it proved, in each session (MiB),
    and the session of M38's way 'all' (seconds)."""
    h = load("m38_h200").figures()
    mem, s = h["memory"], h["sessions"]
    sp1 = [x for way in mem for x in mem[way]["sp1"]]
    tensor_during_sp1 = {way: mem[way]["sp1_tensor"] for way in mem}
    return {"sp1_min": min(sp1), "sp1_max": max(sp1), "tensor_during_sp1": tensor_during_sp1,
            "all_s": s["all"]["seconds"], "sessions": {w: s[w]["seconds"] for w in s}}


def cards(runs):
    """The card's peak of each model by order (bytes), derived."""
    m38 = load("m38_census")
    o = m38.others()
    own, sp1 = o["process"], o["sp1"]
    out = {}
    for model in MODELS:
        e = runs[model]["beside"]["peak"]
        tensor_phase = e + own
        out[model] = {"engine": e, "beside": e + own + sp1, "tensor_phase": tensor_phase,
                      "sp1_phase": (sp1, sp1 + own),
                      "after": (max(tensor_phase, sp1), max(tensor_phase, sp1 + own))}
    return out, own, sp1


def hours():
    """The GPU-hours of M40's two sessions and two verifications: (taken, low, high), projected."""
    m = measured()
    a = m["all_s"]
    out = []
    for i in range(3):
        secs = a * ASSUMED["beside_over_m38"][i] + a * ASSUMED["after_over_m38"][i] + VERIFIED * ASSUMED["verify_s"][i]
        out.append(secs / 3600)
    return tuple(out), a


def figures(path=DEFAULT_RECORD):
    rec = parse(path)
    runs = census_by_order(path, rec)
    tests(path, rec)
    c, own, sp1 = cards(runs)
    h, all_s = hours()
    return {"path": path, "runs": runs, "cards": c, "own": own, "sp1": sp1, "measured": measured(), "hours": h,
            "all_s": all_s}


def gb(b):
    return f"{b / 1e9:,.1f} GB"


def main(argv):
    path = argv[1] if len(argv) > 1 else DEFAULT_RECORD
    f = figures(path)
    m38 = load("m38_census")
    print("== 1. The census by order: the four models' requests of 512 + 512 tokens at 2^28, every block held "
          "(derived, by tensor model-memory-form)")
    for model in MODELS:
        b, a = f["runs"][model]["beside"], f["runs"][model]["after"]
        print(f"  {model}: the engine's peak {gb(b['peak'])} ({b['phase']}), the same in both orders and as M38's census; "
              f"beside SP1's server: {gb(int(b['order']['engine_beside_sp1_bytes']))} at beside, "
              f"{gb(int(a['order']['engine_beside_sp1_bytes']))} at after")
    print("  an unknown order (CARD_SP1=first): refused, exit code 1")
    print(f"\n== 2. The card's peak by order (derived): the process's own {gb(f['own'])} and SP1's server {gb(f['sp1'])}, "
          f"model/m38_census.py's; the lines {gb(m38.LIMIT)} and {gb(m38.LINE)} (assumed)")
    for model in MODELS:
        c = f["cards"][model]
        lo, hi = c["after"]
        after = gb(lo) if lo == hi else f"{gb(lo)} to {gb(hi)}"
        print(f"  {model}: beside {gb(c['beside'])} ({m38.where(c['beside'])}); after {after} "
              f"(the tensor phase {gb(c['tensor_phase'])}, the SP1 phase {gb(c['sp1_phase'][0])} to {gb(c['sp1_phase'][1])}; "
              f"{m38.where(hi)})")
    big = f["cards"][BIG]
    print(f"  {BIG} under after: {gb(big['after'][1])}, {gb(m38.LINE - big['after'][1])} under the line; "
          f"under beside {gb(big['beside'])}, {gb(big['beside'] - m38.LIMIT)} above the limit")
    m = f["measured"]
    print("\n== 3. Measured on one H200 in M38's run (research/runs/M38-h200.md), GPT-2 124M's sessions in M35's order")
    print(f"  SP1's server's own, read per process while it proved: {m['sp1_min']:,d} to {m['sp1_max']:,d} MiB "
          f"({gb(m['sp1_min'] * m38.MIB)} to {gb(m['sp1_max'] * m38.MIB)}), against the census's {gb(f['sp1'])}")
    for way, xs in m["tensor_during_sp1"].items():
        print(f"  the tensor process's own while SP1's server proved, session {way}: {min(xs):,d} to {max(xs):,d} MiB "
              "(held beside SP1's server under beside; given back first under after)")
    print("\n== 4. The record's tests: each named test passed (sections 3 and 4)")
    t, lo, hi = f["hours"]
    print(f"\n== 5. The GPU-hours of M40's own part of a rented run (projected): {SESSIONS} sessions of five requests "
          f"from M38's session 'all' ({f['all_s']:,.3f} s, measured) and {VERIFIED} verifications: {t:.3f} GPU-h "
          f"(from {lo:.3f} to {hi:.3f}); the run's own set-up, build and checks not counted")
    print("  assumed: " + "; ".join(f"{k} {v[0]} ({v[1]} to {v[2]})" for k, v in ASSUMED.items()))


if __name__ == "__main__":
    main(sys.argv)
