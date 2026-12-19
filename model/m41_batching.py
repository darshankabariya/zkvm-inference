#!/usr/bin/env python3
"""Milestone M41: the step of build B's batching that makes the claims' tables when the card's engine holds the cells by
form (CARD_MEMORY=all or N, milestone M38), before and after its fix of 19 Dec 2026: the laptop's times, and the step
projected on one H200.

M38 measured that step on one H200 (research/runs/M38-h200.md), the host's lap "batching: the claims' tables": about
8.1 s of GPT-2 124M's request of 16 + 16 tokens and about 11.9 s of each of its requests of 512 + 512 tokens, while
the whole batching took 1.4 s and 3.1 s with the setting off. Before the fix the step called the card's table three
times a claim; its function fold_high (crates/tensor-card/cuda/card.cu) first summed a claim's segment against the
equality polynomial in about 2^20 threads, then added each of the 2^J sums' partial sums in one thread, one after
another: min(2^(20 - J), 2^(log - J)) of them for a claim on a segment of 2^log entries, one for a block of shorter
segments. J is the batching's number of streamed rounds (crates/tensor/model-prove, commit.rs, HOLD): 6 for GPT-2
124M's request of 512 + 512 tokens, so 2^14 values one after another in each of 64 threads. Since the fix the step
calls the table once a column (`claim_tables`, include/card/batching.cuh): a unit's sums cut into tiles of at most
2^16 entries, a block of threads a tile, the tiles' sums added by a thread a sum. The same sums of the same field
elements, in another order: the proof is the same bytes (crates/tensor-card, tests/batching.rs and tests/engine.rs).

The script:
1. reads the laptop's record (research/runs/M41-laptop.md): the bench `tensor card-batching` (crates/tensor-host,
   src/batching.rs), before the fix and after it, on four requests: GPT-2 124M's of 16 + 16 and of 512 + 512 tokens,
   Llama 3.2 1B's and Llama 3.1 8B's of 512 + 512 tokens, each on synthetic values in the request's layout, the
   host's build of the card's passes on the laptop's CPUs. It refuses a record whose counts are not the same before
   and after, do not hold together, or whose runs did not give their first run's words, or whose census of Llama 3.1
   8B's request differs before and after;
2. prints the laptop's times of the step and of the whole batching, before and after, and their ratios;
3. counts, from the record's claims, the values that the old step added one after another (the serial sums, S), the
   columns made again (C) and the entries the sums read (E), at each request;
4. sets M38's measured step beside S at GPT-2 124M's two requests: their quotients c agree within MODEL_WITHIN, or
   the script refuses the model: the old step on the card is the serial sums;
5. projects the step on an H200 at the four requests with the model step = c S + m C + u E (before) and m C + a C + u E
   (after), in two cases: u the time of an element combined of M16's bench on the H200 (measured, the closest of its
   passes: a value read and added times a coefficient of the extension) and c and m those that give M38's two
   measured steps exactly; or m = 0 and c and u those that give them;
6. projects the whole batching of GPT-2 124M after the fix at the setting all (both requests) and at N = 2 (512 + 512
   tokens), from M38's measured batching less its measured step, plus the step projected: the goal is no slower than
   the setting off, which M38 measured.

Grades (README.md): the laptop's times, M38's steps and batchings and M16's unit are measured; S, C, E, every ratio,
quotient and fitted c, m or u are derived; the step and the batching on an H200 are projected; the call's cost a
column after the fix (a, CALL_S) is assumed, and so is the model's form (no cost a claim; m the same before and after,
the columns made again where the step reads them; at N = 2 the blocks made again in the step the same before and
after). Two measured points fit two numbers: the model is checked only by step 4 and by the card's run, which the
card's check of scripts/m41-card.sh measures (GPT-2 124M's sessions of five requests at off and all). Times of the
laptop are not set beside the H200's. No security claim.

Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements; scripts/m30-setup.sh downloads them from Meta's repositories, and whoever runs that script is bound by
them. Only their descriptions were read here (descriptions/), not their weights.

Run: python3 -I model/m41_batching.py [RECORD]         RECORD: default research/runs/M41-laptop.md
"""
import importlib.util
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M41-laptop.md")
M38_RECORD = os.path.join(ROOT, "research", "runs", "M38-h200.md")
THREADS_LOG = 20          # cuda/card.cu before M41, cardd_fold_high: "About 2^20 threads, each over a run of z"
MODEL_WITHIN = 0.02       # step 4: c at GPT-2 124M's two requests within 2 % of each other, set before the fit
CALL_S = 60e-6            # assumed: a column's call after the fix, four launches and one copy with its wait
SESSION = 5               # the requests of a session of M38 and of the card's check (M35's session)
# The four requests of the record, in its order: (the key, the description the bench read, the words of a table).
REQUESTS = (("gpt2-16", "descriptions/gpt2-124m.txt", "GPT-2 124M, 16 + 16 tokens"),
            ("gpt2-512", "descriptions/gpt2-124m.txt", "GPT-2 124M, 512 + 512 tokens"),
            ("llama-1b", "descriptions/llama-3.2-1b.txt", "Llama 3.2 1B, 512 + 512 tokens"),
            ("llama-8b", "descriptions/llama-3.1-8b.txt", "Llama 3.1 8B, 512 + 512 tokens"))
PARTS = ("request", "R")
SHAPE = ("n", "h", "j", "columns", "claimed_columns", "claims", "long_claims", "short_blocks", "units", "long_entries",
         "backing_segments")
LAP = "batching: the claims' tables"


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def refuse(path, why):
    sys.exit(f"{path}: refused: {why}")


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def words(line):
    """A line's words KEY=VALUE, a value in double quotes taken whole."""
    return {k: v[1:-1] if len(v) > 1 and v[0] == v[-1] == '"' else v
            for k, v in re.findall(r'(\w+)=("[^"]*"|\S*)', line)}


def section(text, title, path):
    """The lines of `## title` (up to the next `## `), or the record is refused."""
    head = f"\n## {title}\n"
    i = text.find(head)
    if i == -1:
        refuse(path, f"no section '## {title}'")
    j = text.find("\n## ", i + len(head))
    return text[i + len(head):j if j != -1 else len(text)].splitlines()


def blocks(lines):
    """The lines of each ```text block of a section, block by block."""
    out, cur = [], None
    for line in lines:
        if line == "```text":
            cur = []
        elif line == "```" and cur is not None:
            out.append(cur)
            cur = None
        elif cur is not None:
            cur.append(line)
    return out


def bench(path, text, title):
    """The four runs of the bench in `## title`: {key: {"command", "shape": {part: {...}}, "runs": {part: [...]},
    "fns": {part: {fn: (calls, seconds)}}}}, the first run's functions, in the order of REQUESTS."""
    got = blocks(section(text, title, path))
    if len(got) != len(REQUESTS):
        refuse(path, f"'{title}' holds {len(got)} runs of the bench, not {len(REQUESTS)}")
    out = {}
    for lines, (key, desc, name) in zip(got, REQUESTS):
        command = lines[0] if lines and lines[0].startswith("$ ") else ""
        read_desc = re.search(r"DESCRIPTION=(\S+)", command)
        if " card-batching " not in command or (read_desc.group(1) if read_desc else REQUESTS[0][1]) != desc:
            refuse(path, f"'{title}': the run of {name} is not the bench on {desc}: {command!r}")
        r = {"command": command, "shape": {}, "logs": {}, "runs": {p: [] for p in PARTS}, "fns": {p: {} for p in PARTS}}
        for line in lines:
            w = words(line)
            if line.startswith("RESULT card_batching_shape "):
                r["shape"][w["part"]] = {k: int(w[k]) for k in SHAPE}
            elif line.startswith("RESULT card_batching_logs "):
                r["logs"][w["part"]] = {int(a): int(b) for a, b in (x.split(":") for x in w["claims_by_log"].split(","))}
            elif line.startswith("RESULT card_batching "):
                r["runs"][w["part"]].append({"run": int(w["run"]), "seconds": float(w["seconds"]),
                                             "lap": float(w["claims_tables_seconds"]), "peak": float(w["bufs_peak_MB"]),
                                             "same": w["same_as_first"], "setting": w["setting"], "table": w["table"]})
            elif line.startswith("RESULT card_batching_fn ") and w["run"] == "1":
                r["fns"][w["part"]][w["fn"]] = (int(w["calls"]), float(w["seconds"]))
        for p in PARTS:
            if p not in r["shape"] or p not in r["logs"] or not r["runs"][p]:
                refuse(path, f"'{title}', {name}: the part {p} lacks its shape, its logs or its runs")
            runs = r["runs"][p]
            if [x["run"] for x in runs] != list(range(1, len(runs) + 1)) or runs[0]["same"] != "first" or \
                    any(x["same"] != "yes" for x in runs[1:]):
                refuse(path, f"'{title}', {name}, {p}: a run did not give the first run's words")
            if any((x["setting"], x["table"]) != ("all", "host") for x in runs):
                refuse(path, f"'{title}', {name}, {p}: not the setting all on the host's table")
            check(path, f"'{title}', {name}, {p}", r["shape"][p], r["logs"][p])
        out[key] = r
    return out


def check(path, where, s, logs):
    """The counts hold together: the claims by log are the claims; the long ones and their entries; the units."""
    j = s["j"]
    long_ = sum(k for log, k in logs.items() if log >= j)
    entries = sum(k << log for log, k in logs.items() if log >= j)
    if (sum(logs.values()), long_, entries) != (s["claims"], s["long_claims"], s["long_entries"]):
        refuse(path, f"{where}: the claims by log do not give the claims, the long ones or their entries")
    if s["units"] != s["long_claims"] + s["short_blocks"] or s["short_blocks"] > s["claims"] - long_:
        refuse(path, f"{where}: the units are not the long claims and the blocks of the short ones")
    if s["j"] != max(1, min(s["n"] - 26, s["h"])) or s["claimed_columns"] > s["columns"]:
        refuse(path, f"{where}: J is not n - 26 between 1 and h, or more columns claimed than there are")


def census(path, text):
    """The census of Llama 3.1 8B's request, before the fix and after it: the same lines."""
    got = blocks(section(text, "The census of Llama 3.1 8B's request, before and after", path))
    if len(got) != 2:
        refuse(path, "the census is not two runs, before and after")
    lines = [[l for l in b if l.startswith("RESULT form_")] for b in got]
    if not lines[0] or lines[0] != lines[1]:
        refuse(path, "the census of Llama 3.1 8B's request is not the same before and after the fix")
    phases = {w["phase"]: int(w["bytes"]) for w in (words(l) for l in lines[1] if l.startswith("RESULT form_phase "))}
    peak = [words(l) for l in lines[1] if l.startswith("RESULT form_peak ")]
    if len(peak) != 1 or "batching_request" not in phases:
        refuse(path, "the census lacks its peak or its batching")
    return {"peak": int(peak[0]["bytes"]), "peak_phase": peak[0]["phase"], "batching": phases["batching_request"],
            "batching_R": phases["batching_R"]}


def serial(s, logs):
    """The values the old step added one after another, over its claims (cardd_fold_high, k_sum_runs)."""
    j = s["j"]
    runs = sum(k * min(1 << (THREADS_LOG - min(j, THREADS_LOG)), 1 << (log - j)) for log, k in logs.items() if log >= j)
    return runs + s["short_blocks"]


def counts(r):
    """S, C and E of a request, its request's part and R's together."""
    s = sum(serial(r["shape"][p], r["logs"][p]) for p in PARTS)
    c = sum(r["shape"][p]["claimed_columns"] for p in PARTS)
    e = sum(r["shape"][p]["long_entries"] + (r["shape"][p]["short_blocks"] << r["shape"][p]["j"]) for p in PARTS)
    return s, c, e


def m38(path=M38_RECORD):
    """M38's measured step and batching on one H200: GPT-2 124M's request of 16 + 16 tokens (three runs each way,
    medians) and its sessions of five requests of 512 + 512 tokens (means a request)."""
    text = read(path)
    small = {"all": [], "m36": []}
    cur = None
    for line in section(text, "The request of 16 + 16 tokens", path):
        g = re.fullmatch(r"# (m36|all), run (\d)", line)
        if g:
            cur = {"way": g[1]}
            small[g[1]].append(cur)
        elif cur is not None and line.startswith("RESULT card_phase ") and words(line)["phase"] == "batching":
            cur["phase"] = float(words(line)["seconds"])
        elif cur is not None and line.startswith("RESULT card_host ") and words(line)["part"] == LAP:
            cur["lap"] = float(words(line)["seconds"])
    if any(len(v) != 3 for v in small.values()) or any("phase" not in x for v in small.values() for x in v) or \
            any("lap" not in x for x in small["all"]) or any("lap" in x for x in small["m36"]):
        refuse(path, "the request of 16 + 16 tokens: not three runs each way with their batching, and the step at all")
    out = {"16": {"off": statistics.median(x["phase"] for x in small["m36"]),
                  "all": statistics.median(x["phase"] for x in small["all"]),
                  "lap": statistics.median(x["lap"] for x in small["all"])}}
    big = {}
    for way, title in (("off", "The session with M36's switches"), ("all", "The session with every block held"),
                       ("n", "The session with 2 blocks held")):
        lines = section(text, title, path)
        phase = [float(words(l)["seconds"]) for l in lines
                 if l.startswith("RESULT card_phase ") and words(l)["phase"] == "batching"]
        lap = [float(words(l)["seconds"]) for l in lines if l.startswith("RESULT card_host ") and words(l)["part"] == LAP]
        if len(phase) != 5 or len(lap) != (0 if way == "off" else 5):
            refuse(path, f"{title}: not five requests' batching, and their steps where the cells are held by form")
        whole = [float(words(l)["seconds"]) for l in lines if l.startswith("RESULT card_session ")]
        if len(whole) != 1:
            refuse(path, f"{title}: not one line of the session's time")
        big[way] = statistics.mean(phase)
        if lap:
            big[f"{way}_lap"] = statistics.mean(lap)
        big[f"{way}_sum"] = sum(phase)
        big[f"{way}_session"] = whole[0]
    out["512"] = big
    return out


def unit():
    """M16's measured time of an element combined on the H200 (model/m16_cards.py)."""
    m16 = load("m16_cards")
    rec = m16.parse(m16.DEFAULT_RECORD)
    m16.require(m16.DEFAULT_RECORD, "H200", rec["H200"])
    return m16.unit_times(rec["H200"])["combine"]


def solve(p1, p2):
    """x, y with a1 x + b1 y = l1 and a2 x + b2 y = l2."""
    (a1, b1, l1), (a2, b2, l2) = p1, p2
    d = a1 * b2 - a2 * b1
    return (l1 * b2 - l2 * b1) / d, (a1 * l2 - a2 * l1) / d


def figures(path=RECORD):
    text = read(path)
    before, after = bench(path, text, "The bench before the fix"), bench(path, text, "The bench after the fix")
    for key, _, name in REQUESTS:
        if before[key]["shape"] != after[key]["shape"] or before[key]["logs"] != after[key]["logs"]:
            refuse(path, f"{name}: the counts are not the same before and after the fix")
    cen = census(path, text)
    h = m38(M38_RECORD)
    u = unit()
    n = {key: counts(before[key]) for key, _, _ in REQUESTS}
    (s1, c1, e1), (s2, c2, e2) = n["gpt2-16"], n["gpt2-512"]
    l1, l2 = h["16"]["lap"], h["512"]["all_lap"]
    q1, q2 = l1 / s1, l2 / s2
    if abs(q2 / q1 - 1) > MODEL_WITHIN:
        refuse(M38_RECORD, f"the old step over its serial sums: {q1 * 1e9:.1f} ns and {q2 * 1e9:.1f} ns, not within "
                           f"{MODEL_WITHIN:.0%}: the serial sums are not the step")
    # Case 1: u measured; c and m from M38's two steps. Case 2: m = 0; c and u from them.
    c_1, m_1 = solve((s1, c1, l1 - u * e1), (s2, c2, l2 - u * e2))
    c_2, u_2 = solve((s1, e1, l1), (s2, e2, l2))
    if m_1 < 0 or u_2 < 0:
        refuse(M38_RECORD, f"the fit gives a column's cost {m_1:.2e} s or an entry's {u_2:.2e} s below zero")
    cases = {"1": (c_1, m_1, u), "2": (c_2, 0.0, u_2)}
    proj = {}
    for case, (c, m, uu) in cases.items():
        for key, _, _ in REQUESTS:
            s, col, e = n[key]
            proj[case, key] = {"before": c * s + m * col + uu * e, "after": m * col + CALL_S * col + uu * e,
                               "removed": c * s - CALL_S * col}
    goal = {}
    for case in cases:
        a16, a512 = proj[case, "gpt2-16"]["after"], proj[case, "gpt2-512"]["after"]
        goal[case] = {"16_all": h["16"]["all"] - l1 + a16, "512_all": h["512"]["all"] - l2 + a512,
                      "512_n": h["512"]["n"] - l2 + a512}
    # The card's check (scripts/m41-card.sh): M38's two sessions, the second's batchings as projected after the fix.
    check = {case: (h["512"]["off_session"] + h["512"]["all_session"] - SESSION * (h["512"]["all"] - goal[case]["512_all"]))
             / 3600 for case in cases}
    return {"before": before, "after": after, "census": cen, "m38": h, "u": u, "counts": n, "q": (q1, q2),
            "cases": cases, "proj": proj, "goal": goal, "check": check}


def median_of(runs, k):
    return statistics.median(x[k] for x in runs)


def report(f):
    print("M41: the step of the batching that makes the claims' tables (CARD_MEMORY=all), before and after its fix")
    print()
    print("1. The laptop's times (measured; research/runs/M41-laptop.md): the bench on synthetic values in each")
    print("   request's layout, the host's build of the card's passes, the setting all; the median of the runs:")
    print(f"   {'request':<32} {'part':<8} {'step before':>12} {'after':>9} {'ratio':>7} {'batching before':>16} "
          f"{'after':>9} {'ratio':>7}")
    for key, _, name in REQUESTS:
        for p in PARTS:
            b, a = f["before"][key]["runs"][p], f["after"][key]["runs"][p]
            lb, la, sb, sa = median_of(b, "lap"), median_of(a, "lap"), median_of(b, "seconds"), median_of(a, "seconds")
            print(f"   {name:<32} {p:<8} {lb:>10.3f} s {la:>7.3f} s {lb / la:>6.2f}x {sb:>14.3f} s {sa:>7.3f} s "
                  f"{sb / sa:>6.2f}x")
    peaks = all(median_of(f["before"][k]["runs"][p], "peak") == median_of(f["after"][k]["runs"][p], "peak")
                for k, _, _ in REQUESTS for p in PARTS)
    print(f"   The engine's own count of its buffers in the batching, before and after: "
          f"{'the same at every request and part' if peaks else 'NOT the same'} (measured).")
    cen = f["census"]
    print(f"   The census of Llama 3.1 8B's request of 512 + 512 tokens, every block held, SP1's server after (derived,")
    print(f"   `tensor model-memory-form`): the same lines before and after; its peak {cen['peak'] / 1e6:,.0f} MB in the "
          f"phase {cen['peak_phase']}, the batching {cen['batching'] / 1e6:,.0f} MB (its second pass's).")
    print()
    print("2. The counts of each request (derived from the record's claims; request and R together): the values the")
    print("   old step added one after another (S), the columns made again (C), the entries its sums read (E):")
    for key, _, name in REQUESTS:
        s, c, e = f["counts"][key]
        js = "/".join(str(f["before"][key]["shape"][p]["j"]) for p in PARTS)
        print(f"   {name:<32} J {js:<6} S {s / 1e6:>7.2f} M   C {c:>5,d}   E {e / 1e9:>6.2f} G")
    h = f["m38"]
    q1, q2 = f["q"]
    print()
    print("3. M38's step on one H200 (measured, research/runs/M38-h200.md) over S (derived):")
    print(f"   GPT-2 124M, 16 + 16 tokens:   {h['16']['lap']:.3f} s (median of three)    over S: {q1 * 1e9:.1f} ns")
    print(f"   GPT-2 124M, 512 + 512 tokens: {h['512']['all_lap']:.3f} s (mean of five)    over S: {q2 * 1e9:.1f} ns")
    print(f"   Within {abs(q2 / q1 - 1):.1%} of each other (the check: within {MODEL_WITHIN:.0%}), while C is "
          f"{f['counts']['gpt2-16'][1]} and {f['counts']['gpt2-512'][1]}: the old step on the card is the serial sums.")
    print()
    print("4. The step projected on an H200 (projected), a request; the model step = c S + m C + u E before the fix,")
    print(f"   m C + a C + u E after it, a = {CALL_S * 1e6:.0f} us a column (assumed), no cost a claim (assumed):")
    labels = {"1": f"u = {f['u'] * 1e12:.2f} ps, an element combined of M16's bench on the H200 (measured); c, m fitted",
              "2": "m = 0; c and u fitted (the most of the old step that the entries can explain)"}
    for case, (c, m, uu) in f["cases"].items():
        print(f"   Case {case}: {labels[case]}:")
        print(f"     c = {c * 1e9:.1f} ns a serial value, m = {m * 1e3:.3f} ms a column, u = {uu * 1e12:.2f} ps an entry "
              "(derived)")
        print(f"     {'request':<32} {'before':>9} {'after':>9} {'removed':>9}")
        for key, _, name in REQUESTS:
            p = f["proj"][case, key]
            print(f"     {name:<32} {p['before']:>7.3f} s {p['after']:>7.3f} s {p['removed']:>7.3f} s")
    print()
    print("5. GPT-2 124M's whole batching after the fix, projected: M38's batching less M38's step (measured), plus the")
    print("   step projected; beside the setting off's batching, measured by M38 on the same machine. The goal: no slower.")
    print("   M38's batching a request and its step (measured; medians of three at 16 + 16 tokens, means of five at 512 + 512):")
    for w, b, s in (("16 + 16 tokens, all", h["16"]["all"], h["16"]["lap"]),
                    ("512 + 512 tokens, all", h["512"]["all"], h["512"]["all_lap"]),
                    ("512 + 512 tokens, N = 2", h["512"]["n"], h["512"]["n_lap"])):
        print(f"     {w:<24} {b:>6.3f} s, the step {s:.3f} s")
    for case in f["cases"]:
        g = f["goal"][case]
        rows = (("16 + 16 tokens, all", g["16_all"], h["16"]["off"]), ("512 + 512 tokens, all", g["512_all"], h["512"]["off"]),
                ("512 + 512 tokens, N = 2", g["512_n"], h["512"]["off"]))
        print(f"   Case {case}:")
        for w, x, o in rows:
            print(f"     {w:<24} {x:>6.2f} s a request, against off's {o:.2f} s: {'met' if x <= o else 'NOT met'}")
    print()
    print("6. The card's check (scripts/m41-card.sh): GPT-2 124M's sessions of five requests of 512 + 512 tokens at off and")
    print(f"   all, as M38's first two ({h['512']['off_session']:.1f} s and {h['512']['all_session']:.1f} s, measured), the second's batchings "
          "as projected:")
    print("   " + "; ".join(f"case {case}: {g:.3f} GPU-hours (projected)" for case, g in f["check"].items())
          + ", on one H200, without building the command tensor.")
    print()
    print("What only a card can show: the step's time with the new kernels, and the batching at off and all on the")
    print("same machine; scripts/m41-card.sh, the card's check for the next rental, measures GPT-2 124M's.")


def main(argv):
    if len(argv) > 2:
        sys.exit("usage: python3 -I model/m41_batching.py [RECORD]")
    report(figures(argv[1] if len(argv) == 2 else RECORD))


if __name__ == "__main__":
    main(sys.argv)
