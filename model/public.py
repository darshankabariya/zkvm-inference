#!/usr/bin/env python3
"""The figures that the public documents state (milestone M11).

Run: python3 -I model/public.py            prints them
     python3 -I model/public.py --check    prints them, then requires each one, written as printed, to
                                               stand in the documents that state it

`README.md`, `INTEGRATION.md`, `ADDING-A-MODEL.md`, `BUILDING.md`, `RESULTS.md`, `plan/ROADMAP.md`,
`docs/02-designs.md` and the four figures under `docs/figures/` state a small set of numbers about the models. This
script derives that set in one place, so that a number in a public document can be held to a record. It measures nothing and types no figure of a run: every proving
time, proof size, serving time, cycle count and verifying time is read from a record under
`research/runs/` through the scripts that already parse them (`serving.py`, `m5_proof.py`, `m2_guest.py`,
`m3_checked.py`, `m10_gemma3.py`), and the rest is arithmetic on those.

Grades, as in README.md: a time or a size of a run is measured; a multiple, a ratio or GPU-hours is
derived; the figures of stage 1 on the full request are projected. One proof of each row, each on one
rented machine; the models were proved on different machines by different programs, so no line here compares
one thing changed. No security claim follows from any of it.

Since 14 Dec 2026 (plan/DECISIONS.md, D-028) README.md states build B's figures only: GPT-2 124M's of milestone M34
(since 15 Dec 2026 of milestone M35, a reply of a session of five through the benchmark's harness, model/m35_h200.py;
M34's proof stays the release's asset),
Gemma 3 270M's and Llama 3.2 1B's of M32, and each model's fidelity. What it stated before is held where it was moved:
the first design's rows of its first table and the target, in RESULTS.md; the release v0.1.0's proofs, their digests
and times, in BUILDING.md; the products' share of the cycles and the check's saving, in docs/02-designs.md; the table
of the stages, in plan/ROADMAP.md. The stages are numbered as before 14 Dec 2026 in the lines printed below (stage 3
the precompile, stage 4 build B), as in the records; plan/ROADMAP.md numbers them anew (D-027).

Stage 3 since milestone M13: the projection of model/m13_precompile.py for a dedicated inner-product table in a
fork of SP1, on the full request of each model, and what SP1's own 256-bit multiply-add measured in its place
(research/runs/M13-exit-test.md). Of the projection the README stated the best case only (plan/DECISIONS.md,
D-020), and plan/ROADMAP.md does since 14 Dec 2026, under "Dropped"; its range stays in RESULTS.md and the record.

Stage 4 since 9 Dec 2026: build B, a tensor proof made beside the zkVM that the guest program in SP1 verifies, with
SP1's compressed proof of that run. Its proofs of GPT-2 124M's full request are read from the records of milestone
M34 on one H200 (the newest, research/runs/M34-h200.md, through model/m34_h200.py, which refuses a record whose
figures do not hold together and derives the serving time measured on the same machine in 32-bit floats by the
benchmark's ladder) and of milestone M21 (the first on that card, research/runs/M21-card.md, through the modules of
model/m27_card.py, which check the record: model/m20_card.py). Until 13 Dec 2026 the newest was M27's
(research/runs/M27-h200.md), of the program recorded on 9 Dec 2026, over serving on its machine in bfloat16. The
public documents lead with the H200: the multiple over the benchmark's serving time for an H200, which is asserted,
with the multiple over the serving time measured on the same machine beside it. Build B's runs on the L40S stay in
RESULTS.md and the records.
"""

import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RUNS = os.path.join(ROOT, "research", "runs")
M11_RECORD = os.path.join(RUNS, "M11-exit-test.md")
M12_RECORD = os.path.join(RUNS, "M12-exit-test.md")
# The full requests of M12 proved again after its exit test, with SP1's released GPU server, on another machine.
M12_LATER = os.path.join(RUNS, "M12-full-requests.md")

# The target of the question, as a multiple of serving cost (docs/00-question.md: "about 1,000 to 10,000
# times plain serving"). The only figures typed here; they are a goal, not a result.
TARGET = (1e3, 1e4)

# The proofs of the full request that the public documents name: (model, record, what the documents call
# it). The model is the name model/m5_proof.py gives it.
FULL_PROOFS = [
    ("GPT-2 124M", "M6-exit-test.md", "first proof of the full request"),
    ("GPT-2 124M", "M8-exit-test.md", "cheaper digests and tuned code"),
    ("GPT-2 124M", "M9-exit-test.md", "more CPUs and eight of SP1's core workers"),
    ("Gemma 3 270M", "M10-exit-test.md", "the second architecture"),
]
# The proofs of the full request of the record of milestone M12, both made on one machine, are read through
# model/m12_proofs.py, with the serving run of that machine: what the documents call them.
M12_WHAT = "the check's pass in blocks and a claim of several requests, the machine of both models"
M12_LATER_WHAT = "the same programs proved again on a faster machine, SP1's released GPU server"

# Build B's proofs of GPT-2 124M's full request that the public documents name: the newest on an H200, and the
# first on that card (milestones M34 and M21).
B_NEWEST = os.path.join(RUNS, "M34-h200.md")
B_FIRST = os.path.join(RUNS, "M21-card.md")
M32_RECORD = os.path.join(RUNS, "M32-h200.md")    # build B's three models on one H200 (model/m32_h200.py)
M35_RECORD = os.path.join(RUNS, "M35-h200.md")    # GPT-2 124M's session of five on one H200 (model/m35_h200.py)
M43_RECORD = os.path.join(RUNS, "M43-h200.md")    # Llama 3.1 8B's session of five on one H200 (model/m43_h200.py)
M44_RECORD = os.path.join(RUNS, "M44-instruct-8b.md")  # Llama 3.1 8B Instruct (model/m44_instruct.py)

RE_PROOF_FILE = re.compile(r"^proof file: (\d+) bytes, sha256 ([0-9a-f]{64})")
# The documents that give the stages' figures since 14 Dec 2026, which README.md's table of the stages gave until then
# (plan/DECISIONS.md, D-028): the table of plan/ROADMAP.md and the status of RESULTS.md.
STAGES = ["plan/ROADMAP.md", "RESULTS.md"]
RE_FIDELITY = re.compile(r"^FIDELITY top-token agreement, teacher-forced, every position: (\d+) of (\d+) = ([0-9.]+) %")


def load(name):
    sys.path.insert(0, HERE)
    try:
        return __import__(name)
    finally:
        sys.path.pop(0)


serving = load("serving")
m5 = serving.load("m5_proof")
m12p = load("m12_proofs")


def sha256_of_proof(record, size):
    """The SHA-256 that the record prints for its proof file of that size (the verifier's line)."""
    found = set()
    with open(record, encoding="utf-8") as f:
        for line in f:
            m = RE_PROOF_FILE.match(line)
            if m and int(m.group(1)) == size:
                found.add(m.group(2))
    if len(found) != 1:
        sys.exit(f"{record}: {len(found)} proof files of {size} bytes, expected one")
    return found.pop()


def serving_b(model):
    """b, the GPU-seconds per served reply of the full request at full load, of a model (derived from its
    recorded serving run)."""
    record = serving.DEFAULT_RECORD if model == "GPT-2 124M" else serving.M10_RECORD
    runs, _, _ = serving.parse(record)
    serving.check_runs(runs)
    return serving.serving_b(runs)[serving.FULL[0]][0]


def full_proofs():
    """One row per proof of FULL_PROOFS: the RESULT line of the compressed proof of the full request made on
    a GPU in that record, with the model's b and what follows from the two."""
    rows = []
    for model, name, what in FULL_PROOFS:
        record = os.path.join(RUNS, name)
        proofs, _ = m5.parse([record])
        mine = [p for p in proofs if p["command"] == "prove" and p["prover"] == "cuda"
                and p["kind"] == "compressed" and m5.is_model(p) and m5.model_name(p) == model
                and m5.request_of(p) == m5.FULL]
        if len(mine) != 1:
            sys.exit(f"{name}: {len(mine)} proofs of the full request of {model}, expected one")
        p = mine[0]
        b = serving_b(model)
        prove = float(p["prove_s"])
        size = int(p["proof_bytes"])
        rows.append({"model": model, "record": f"research/runs/{name}", "what": what, "prove_s": prove,
                     "setup_s": float(p["setup_s"]), "proof_bytes": size,
                     "sha256": sha256_of_proof(record, size), "b": b, "multiple": prove / b,
                     "gpu_hours": prove / 3600})
    for model, r in (m12p.full_requests(M12_RECORD) if os.path.exists(M12_RECORD) else {}).items():
        rows.append({"model": model, "record": "research/runs/M12-exit-test.md",
                     "what": M12_WHAT + (", SP1's GPU server patched" if r["server"] == "patched" else ""),
                     "prove_s": r["prove_s"], "setup_s": r["setup_s"], "proof_bytes": r["proof"]["bytes"],
                     "sha256": r["proof"]["sha256"], "b": r["b"], "multiple": r["prove_s"] / r["b"],
                     "gpu_hours": r["prove_s"] / 3600, "server": r["server"], "own_serving": True})
    for model, r in (m12p.full_requests(M12_LATER) if os.path.exists(M12_LATER) else {}).items():
        rows.append({"model": model, "record": "research/runs/M12-full-requests.md",
                     "what": M12_LATER_WHAT if r["server"] == "released" else M12_WHAT + ", again, SP1's GPU server patched",
                     "prove_s": r["prove_s"], "setup_s": r["setup_s"], "proof_bytes": r["proof"]["bytes"],
                     "sha256": r["proof"]["sha256"], "b": r["b"], "multiple": r["prove_s"] / r["b"],
                     "gpu_hours": r["prove_s"] / 3600, "server": r["server"], "own_serving": True})
    return rows


def headline(rows):
    """The proof of the full request with the lowest multiple of serving cost of each model: the first design's
    rows of the README's first table until 14 Dec 2026 (plan/DECISIONS.md, D-018), in RESULTS.md since (D-028). Not
    always the newest proof, nor a proof of the newest program."""
    out = {}
    for r in rows:
        if r["model"] not in out or r["multiple"] < out[r["model"]]["multiple"]:
            out[r["model"]] = r
    return list(out.values())


def first_and_lowest(rows):
    """For each model, its first proof of the full request and the one with the lowest multiple: the two ends
    of stage 2 in plan/ROADMAP.md's table of the stages (README.md's until 14 Dec 2026) and in its figure."""
    out = []
    for best in headline(rows):
        first = next(r for r in rows if r["model"] == best["model"])
        out.append((first, best))
    return out


def newest(rows):
    """The newest proof of the full request of each model: the files of the release, and the table of
    INTEGRATION.md."""
    out = {}
    for r in rows:
        out[r["model"]] = r
    return list(out.values())


def where_of(r, new):
    """The document that states, of a proof of the first design, what the README stated of it until 14 Dec 2026
    (plan/DECISIONS.md, D-028): the release's proofs in BUILDING.md, the lowest multiple's row in RESULTS.md."""
    return "BUILDING.md" if new else "RESULTS.md"


def plain(x):
    """A multiple as the public documents write it in a table (RESULTS.md, plan/ROADMAP.md): three significant
    figures, written out, with an x (8.02 x 10^4 is 80,200x)."""
    return f"{float(format(x, '.3g')):,.0f}x"


def verify_record():
    """The newest record that shows `scripts/verify-release.sh` with its time: that of the full requests of
    M12 proved again, then that of milestone M12, each once it holds such a run of its proofs, and that of M11
    before; None before any."""
    for record in (M12_LATER, M12_RECORD, M11_RECORD):
        if os.path.exists(record) and any(t["command"].endswith("scripts/verify-release.sh")
                                          for t in m5.timed_commands(record)):
            return record
    return None


def verify_times(record=None):
    """What scripts/verify-release.sh took in a record, where it was run in a fresh clone: {model: (seconds
    of the first run of its verifier on its proof of the full request, seconds of building that verifier)},
    and under "script" the seconds of the whole script; {} before such a record exists. By default the
    newest such record, whose proofs are the release's; the record of milestone M11 has the same for the
    proofs of M9 and M10, with the verifiers of their programs. Only the commands from the script's own line
    on count: a record may show the verifiers elsewhere too."""
    record = record or verify_record()
    if record is None:
        return {}
    timed = m5.timed_commands(record)
    start = next(i for i, t in enumerate(timed) if t["command"].endswith("scripts/verify-release.sh"))
    out, builds = {}, {}
    for t in timed[start:]:
        if "real" not in t:
            continue
        model = "Gemma 3 270M" if "crates/verifier-gemma3/" in t["command"] else "GPT-2 124M"
        if "intgpt2-verify --proof" in t["command"]:
            out.setdefault(model, t["real"])
        elif "cargo build" in t["command"] and "crates/verifier" in t["command"]:
            builds.setdefault(model, t["real"])
        elif t["command"].endswith("scripts/verify-release.sh"):
            out.setdefault("script", t["real"])
    return {k: (v, builds.get(k)) if k != "script" else v for k, v in out.items()}


def cpu_proofs():
    """The proving time of a compressed proof that SP1's CPU prover made of the checked guest on a synthetic
    model of each architecture, one request, on the laptop (measured). The newest program's: the proof of one
    request in the record of milestone M12, of the synthetic model (by the size of its weights file) that the
    first such proof of the records of part A of milestones M5 and M10 was of; before that record holds one,
    those first proofs. It says nothing about the real models and predicts no GPU."""
    def synthetic(record):
        proofs, _ = m5.parse([record])
        return [p for p in proofs if p["command"] == "prove" and p["prover"] == "cpu" and p["kind"] == "compressed"
                and p.get("mode") == "checked" and not m5.is_model(p)]

    newest = synthetic(M12_RECORD) if os.path.exists(M12_RECORD) else []
    out = []
    for model, name in (("GPT-2 124M", "M5-exit-test.md"), ("Gemma 3 270M", "M10-exit-test.md")):
        mine = synthetic(os.path.join(RUNS, name))
        if not mine:
            sys.exit(f"{name}: no compressed proof of a synthetic model made on a CPU")
        same = [p for p in newest if p["weights_bytes"] == mine[0]["weights_bytes"] and p.get("requests") == "1"]
        if same:
            out.append((model, "research/runs/M12-exit-test.md", float(same[0]["prove_s"])))
        else:
            out.append((model, f"research/runs/{name}", float(mine[0]["prove_s"])))
    return out


def fidelity():
    """[(model, positions at which the integer model has the float model's top token, positions, record)]:
    the first line FIDELITY of the exit test of each model, of Llama 3.2 1B the record of milestone M30 (counts
    measured; the percentage is derived here). Each model has its own tokenizer, so the positions are not the same."""
    out = []
    for model, name in (("GPT-2 124M", "M1-exit-test.md"), ("Gemma 3 270M", "M10-exit-test.md"),
                        ("Llama 3.2 1B", "M30-llama3.md")):
        with open(os.path.join(RUNS, name), encoding="utf-8") as f:
            found = [RE_FIDELITY.match(line) for line in f]
        found = [m for m in found if m]
        if not found:
            sys.exit(f"{name}: no line FIDELITY")
        out.append((model, int(found[0].group(1)), int(found[0].group(2)), f"research/runs/{name}"))
    return out


def touched():
    """What the second architecture added to the check and to the first model's crate, as git counts it
    between the two commits that model/m10_touched.py names: {path: (files, lines added, lines removed)}."""
    m10 = load("m10_touched")
    out = {}
    for prefix in ("crates/check/src/", "crates/model/src/", "crates/guest/", "crates/claim/", "crates/verifier/src/"):
        rows = [line.split("\t") for line in m10.git("diff", "--numstat", "--no-renames", m10.BASE, m10.HEAD,
                                                     "--", prefix).splitlines()]
        out[prefix] = (len(rows), sum(int(r[0]) for r in rows), sum(int(r[1]) for r in rows))
    return out


def products_share():
    """The share of the cycles of the plain guest's recorded run that lie in the matrix products, with the
    request of that run: the regions that SP1's cycle tracker gives it (measured), divided (derived)."""
    m2 = load("m2_guest").recorded()
    inside = sum(cycles for name, (cycles, _) in m2["regions"].items() if name.startswith("product-"))
    return inside / m2["cycles"], (int(m2["prompt"]), int(m2["reply"]))


def stage1():
    """Stage 1, the whole model as ordinary code: the cycles of its measured run on 16 + 16 tokens, the
    share of them in the matrix products, and the projected full request with its multiple."""
    m2, cycles, gas, rows = serving.design1()
    times = [t for _, _, by_cycles, by_gas, _, _ in rows for t in (by_cycles, by_gas)]
    b = serving_b("GPT-2 124M")
    return {"short_cycles": m2["cycles"], "short": (int(m2["prompt"]), int(m2["reply"])),
            "full_cycles": cycles, "lo_s": min(times), "hi_s": max(times),
            "lo_multiple": min(times) / b, "hi_multiple": max(times) / b}


def check_of_products():
    """What checking the products instead of computing them saved on 16 + 16 tokens, one program in its two
    modes (derived from the measured runs of milestone M3), as (cycles plain, cycles checked)."""
    runs, _ = load("m2_guest").parse(os.path.join(RUNS, "M3-exit-test.md"))
    plain = [int(r["cycles"]) for r in runs if r.get("mode") == "plain" and (r["prompt"], r["reply"]) == ("16", "16")
             and "cycles" in r]
    checked = [int(r["cycles"]) for r in runs if r.get("mode") == "checked"
               and (r["prompt"], r["reply"]) == ("16", "16") and "cycles" in r]
    if not plain or not checked:
        sys.exit("research/runs/M3-exit-test.md: no run of 16 + 16 tokens in both modes")
    return plain[-1], checked[0]


def lines():
    """(text printed, the strings that the documents must hold, the documents) for every figure."""
    out = []
    rows = full_proofs()
    verified = verify_times()
    where = "research/runs/" + os.path.basename(verify_record() or M11_RECORD)
    sci = serving.sci
    out.append(("== the full request, 512 prompt + 512 reply tokens, proved once on one rented NVIDIA L40S "
                "(times and sizes measured; multiples and GPU-hours derived)", [], []))
    earlier = verify_times(M11_RECORD) if os.path.exists(M11_RECORD) else {}
    # From 29 Nov 2026 README.md stated, of each proof, only what its first table and its section on the release
    # showed (plan/DECISIONS.md, D-021); since 14 Dec 2026 (D-028) the first table's rows of the first design stand in
    # RESULTS.md and the release's proofs in BUILDING.md. Every proof, with its proving time and multiple, stands in
    # RESULTS.md and the records, and the newest of each model in INTEGRATION.md.
    for r in rows:
        new, head = r in newest(rows), r in headline(rows)
        docs = ["INTEGRATION.md"] if new else []
        must, readme = [f"{r['prove_s']:,.3f} s", sci(r["multiple"])], []
        text = (f"  {r['model']}, {r['what']} ({r['record']}): {r['prove_s']:,.3f} s of proving, "
                f"{r['gpu_hours']:.2f} GPU-hours; proof {r['proof_bytes']:,d} bytes, sha256 {r['sha256']}; "
                f"b = {r['b']:.4e} GPU-s per served reply; multiple of serving cost {sci(r['multiple'])}")
        if head:
            text += (f"; the lowest multiple of this model, the row of the first design in RESULTS.md, where its proving "
                     f"time stands as {r['prove_s'] / 60:.1f} min and its proof as {r['proof_bytes'] / 1e6:.2f} MB")
        if new:
            text += "; the newest proof of this model, the release's file"
            must += [f"{r['proof_bytes']:,d} bytes", f"{r['gpu_hours']:.2f} GPU-hours", r["sha256"]]
            readme += [f"{r['proof_bytes']:,d} bytes", r["sha256"]]
            v = verified.get(r["model"])
            if v:
                text += (f"; on the laptop, in a fresh clone, its verifier built in {v[1]:.2f} s and verified it in "
                         f"{v[0]:.2f} s (measured, one run, {where})")
                must += [f"{v[0]:.2f} s", f"{v[1]:.2f} s"]
                readme += [f"{v[0]:.2f} s", f"{v[1]:.2f} s"]
            else:
                text += "; verifying time on the laptop: not recorded yet"
        elif head and r["record"] in ("research/runs/M9-exit-test.md", "research/runs/M10-exit-test.md"):
            v = earlier.get(r["model"])
            if v:
                text += (f"; on the laptop, in a fresh clone, the verifier of its program verified it in {v[0]:.2f} s "
                         "(measured, one run, research/runs/M11-exit-test.md)")
                must += [f"{v[0]:.2f} s"]
                readme += [f"{v[0]:.2f} s"]
        out.append((text, must, docs))
        if readme:
            out.append((f"    of it, in {where_of(r, new)}: " + ", ".join(readme), readme, [where_of(r, new)]))
        if head:
            minutes, mb = f"{r['prove_s'] / 60:.1f} min", f"{r['proof_bytes'] / 1e6:.2f} MB"
            out.append((f"  {r['model']}, as RESULTS.md's table of the first design states them: {minutes} of proving (measured as "
                        f"{r['prove_s']:,.3f} s, shown in minutes), a proof of {mb} (measured as "
                        f"{r['proof_bytes']:,d} bytes, shown in units of 10^6 bytes), cost vs serving "
                        f"{plain(r['multiple'])} ({sci(r['multiple'])} written out, derived)",
                        [minutes, mb, f"**{plain(r['multiple'])}**"], ["RESULTS.md"]))
    if "script" in verified:
        out.append((f"  scripts/verify-release.sh, at the tag v0.1.0, both proofs, the builds of the two verifiers "
                    f"included: {verified['script']:.2f} s (measured, one run, {where})",
                    [f"{verified['script']:.2f} s"], ["BUILDING.md"]))
    first, last = [r for r in rows if r["model"] == "GPT-2 124M"][0], newest(rows)[0]
    out.append((f"  GPT-2 124M, the newest proof over the first: {last['prove_s'] / first['prove_s']:.3f} times the "
                f"proving time (derived; two proofs, two machines, two programs)", [], []))
    two = headline(rows)
    last = two[0]
    for r, n in zip(two, newest(rows)):
        if r is not n:
            out.append((f"  {r['model']}: the lowest multiple, {sci(r['multiple'])}, is not that of the newest proof, "
                        f"{sci(n['multiple'])}: the newest took {n['prove_s'] / r['prove_s']:.3f} times the proving time, "
                        f"and its machine's serving run {n['b'] / r['b']:.3f} times the GPU-seconds per reply of the "
                        f"serving run that the lowest is derived with (derived)", [], []))
    out.append((f"  the two models on the full request, the proof with the lowest multiple of each, in round figures: "
                f"about 10^{round_log(two[0]['multiple'])} "
                f"times serving; a reply served in {two[0]['b']:.2f} to {two[1]['b']:.2f} GPU-seconds at full load "
                f"took {two[0]['prove_s'] / 60:.0f} to {two[1]['prove_s'] / 60:.0f} minutes to prove (derived)",
                [], []))
    cpu = cpu_proofs()
    out.append(("  on the laptop's CPU, a small synthetic model of each architecture (measured; says nothing about "
                "the real models): " + "; ".join(f"{m}'s architecture {s:.3f} s of proving ({w})" for m, w, s in cpu),
                [], []))

    s1 = stage1()
    computed, checked = check_of_products()
    share, of = products_share()
    out.append((f"  the matrix products in the whole model run as ordinary code, GPT-2 124M on {of[0]} + {of[1]} "
                f"tokens: {100 * share:.2f} % of the cycles (cycles measured, share derived)",
                [f"{100 * share:.2f} %"], ["docs/02-designs.md"]))
    out.append(("== the stages (stage 1 projected on the full request; stage 2 measured; stage 3 projected; stage 4, "
                "build B, measured on GPT-2 124M)", [], []))
    out.append((f"  stage 1, the whole model as ordinary code, GPT-2 124M: {s1['short_cycles']:,d} cycles for "
                f"{s1['short'][0]} + {s1['short'][1]} tokens in SP1's executor (measured); the full request "
                f"{s1['lo_s']:,.0f} to {s1['hi_s']:,.0f} s of proving, {s1['lo_s'] / 3600:.0f} to "
                f"{s1['hi_s'] / 3600:.0f} hours, multiple {sci(s1['lo_multiple'])} to {sci(s1['hi_multiple'])} "
                f"(projected: never run on that request, never proved)",
                [], []))
    out.append((f"    as plan/ROADMAP.md's table of the stages and RESULTS.md state it: {plain(s1['lo_multiple'])} to "
                f"{plain(s1['hi_multiple'])}, {s1['lo_s'] / 3600:.0f} to {s1['hi_s'] / 3600:.0f} hours",
                [f"{plain(s1['lo_multiple'])} to {plain(s1['hi_multiple'])}",
                 f"{s1['lo_s'] / 3600:.0f} to {s1['hi_s'] / 3600:.0f} hours"], STAGES))
    out.append((f"  stage 2, the products checked, on 16 + 16 tokens: {checked:,d} cycles against {computed:,d} for the "
                f"same program computing them, {computed / checked:.2f} times fewer (derived from measured runs)",
                [f"{computed / checked:.2f} times fewer"], ["docs/02-designs.md"]))
    for r in rows:
        out.append((f"  stage 2, {r['model']}, {r['what']}: multiple {sci(r['multiple'])}", [], []))
    for first, best in first_and_lowest(rows):
        out.append((f"    as plan/ROADMAP.md's table of the stages and RESULTS.md state it, {first['model']}: its first proof of the full "
                    f"request to its lowest multiple, {plain(first['multiple'])} to {plain(best['multiple'])} "
                    f"(derived; one proof each, on different machines)",
                    [f"{plain(first['multiple'])} to {plain(best['multiple'])}"], STAGES))
    out.append((f"  the target of the question: {TARGET[0]:,.0f} to {TARGET[1]:,.0f} times serving "
                f"(docs/00-question.md); the lowest multiple of GPT-2 124M is {last['multiple'] / TARGET[1]:.1f} times "
                f"above its upper end, that of Gemma 3 270M {two[1]['multiple'] / TARGET[1]:.1f} times (derived)",
                [f"{last['multiple'] / TARGET[1]:.1f} times", f"{two[1]['multiple'] / TARGET[1]:.1f} times"],
                ["RESULTS.md"]))
    out += batches()
    out += short_proofs()
    out += later_machine()
    out += stage3()
    out += build_b_lines()
    out += m32_lines()
    out += m35_lines()
    out += m43_lines()
    out.append(("== the integer models beside their float models, and what the second model touched", [], []))
    for model, agree, positions, where in fidelity():
        out.append((f"  {model}: the float model's top token at {agree:,d} of {positions:,d} positions of the 20 "
                    f"prompts, {100 * agree / positions:.2f} % (counts measured, {where}; percentage derived)",
                    [f"{100 * agree / positions:.2f} %"], ["README.md", "INTEGRATION.md"]))
    for path, (files, added, removed) in touched().items():
        out.append((f"  {path}: {files} files, {added} lines added, {removed} changed or removed, for the second "
                    f"architecture (derived, model/m10_touched.py)",
                    [f"**{added}**"] if added else [], ["ADDING-A-MODEL.md"]))
    return out


def batches():
    """Milestone M12: what one request costs in a batch against one request alone, in the prover gas of
    SP1's executor, for the runs that the record of M12 holds (derived by model/m12_stage2.py from measured
    runs). Nothing before that record exists."""
    m12 = load("m12_stage2")
    if not os.path.exists(m12.DEFAULT_RECORD):
        return []
    runs, _ = m12.parse(m12.DEFAULT_RECORD)
    out = []
    for model, name in m12.MODELS.items():
        for what, size, words in (("batch8", "16x16", "eight requests of 16 + 16 tokens"),
                                  ("batch2", "512x512", "two requests of 512 + 512 tokens")):
            one, batch = runs.get((model, "one", size)), runs.get((model, what, size))
            if one is None or batch is None:
                continue
            ratio = one["gas"] / (batch["gas"] / batch["requests"])
            out.append((f"  stage 2, several requests in one run, {name}, {words}: {ratio:.2f} times less prover "
                        f"gas per request than one such request alone, in SP1's executor (derived from measured "
                        f"runs, research/runs/M12-exit-test.md; not a proving time)",
                        [f"{ratio:.2f} times"], ["INTEGRATION.md"]))
    return out


def short_proofs():
    """Milestone M12, part B: what the proofs of 16 + 16 tokens made on its one machine show (times and
    shards measured, one proof each; ratios derived by model/m12_proofs.py's reading of the record). Nothing
    before the record holds those proofs."""
    if not os.path.exists(M12_RECORD):
        return []
    short = m12p.short_requests(M12_RECORD)
    old = load("m12_stage2").old_proofs()
    out, src = [], "research/runs/M12-exit-test.md"
    for key, (model, r) in zip(("gpt2", "gemma3"), short.items()):
        if "control" in r and "new" in r:
            c, n = r["control"], r["new"]
            text = (f"  stage 2, the check's pass over the weights in blocks, {model}, 16 + 16 tokens, one machine, "
                    f"the released GPU server: {n['prove_s']:,.3f} s against {c['prove_s']:,.3f} s for the program "
                    f"before, {n['prove_s'] / c['prove_s']:.3f} times the time")
            must = [f"{n['prove_s'] / c['prove_s']:.3f} times"]
            if c.get("shards") and n.get("shards"):
                text += f"; {n['shards']:,d} shards against {c['shards']:,d}"
                must += [f"{n['shards']:,d} shards against {c['shards']:,d}"]
            out.append((text + f" (measured, one proof each; ratio derived, {src})", must, []))
            before = old.get((key, 16))
            if before:
                out.append((f"  that machine beside the machine of the earlier proofs, {model}, the same program, request "
                            f"and settings: {c['prove_s']:,.3f} s against {before:,.3f} s, "
                            f"{c['prove_s'] / before:.3f} times as long (derived, one proof on each)",
                            [f"{c['prove_s'] / before:.3f} times as long"], []))
    if all("new" in r and "patched" in r for r in short.values()) and len(short) == 2:
        released = sum(r["new"]["prove_s"] for r in short.values())
        patched = sum(r["patched"]["prove_s"] for r in short.values())
        out.append((f"  SP1's GPU server with this repository's patch against the released one, both models, 16 + 16 "
                    f"tokens, one machine: {patched:,.3f} s against {released:,.3f} s, {patched / released:.3f} times "
                    f"the time (derived from four proofs, one of each; {src}). The patch is not SP1's code",
                    [f"{patched / released:.3f} times"], []))
    for model, r in short.items():
        if "batch" in r and "alone" in r:
            b, one = r["batch"], r["alone"]
            per = b["prove_s"] / b["requests"]
            out.append((f"  stage 2, eight requests of 16 + 16 tokens in one proof, {model}: {b['prove_s']:,.3f} s, "
                        f"{per:,.3f} s per request, {one['prove_s'] / per:.2f} times cheaper per request than one such "
                        f"request proved alone in {one['prove_s']:,.3f} s on the same machine, both with the "
                        f"{b['server']} GPU server (times measured, one proof each; the rest derived, {src})",
                        [f"{per:,.3f} s per request", f"{one['prove_s'] / per:.2f} times cheaper"],
                        ["INTEGRATION.md"]))
    return out


def later_machine():
    """The machine on which the full requests of M12 were proved again: its control, the programs before M12
    on 16 + 16 tokens, beside the same proofs on the machines of the earlier milestones and on the machine of
    the exit test of M12 (times measured, one proof each; ratios derived). Nothing before that record exists."""
    if not os.path.exists(M12_LATER):
        return []
    runs, _ = m12p.parse(M12_LATER)
    full = m12p.find(runs, "full", "gpt2") or m12p.find(runs, "full", "gemma3")
    if not full:
        return []
    mine = [r for r in runs if r["machine"] == full["machine"]]
    there, _ = m12p.parse(M12_RECORD)
    old = load("m12_stage2").old_proofs()
    out = []
    for key, model in m12p.MODELS.items():
        c, before, exit_c = m12p.find(mine, "control", key), old.get((key, 16)), m12p.find(there, "control", key)
        if not c or not before or not exit_c:
            continue
        out.append((f"  the machine of the newest proofs, by the control, {model}, the program before, 16 + 16 tokens: "
                    f"{c['prove_s']:,.3f} s, {c['prove_s'] / before:.3f} times as long as on the machine of the earlier "
                    f"proof ({before:,.3f} s) and {c['prove_s'] / exit_c['prove_s']:.3f} times as long as on the slower "
                    f"machine ({exit_c['prove_s']:,.3f} s) (derived, one proof on each; research/runs/M12-full-requests.md)",
                    [f"{c['prove_s']:,.3f} s", f"{c['prove_s'] / before:.3f} times as long"], []))
    return out


def stage3_numbers():
    """Milestone M13, through model/m13_precompile.py: for the full request of each model, what SP1's 256-bit
    multiply-add did in SP1's executor in place of the loop of the check (prover gas measured, ratio derived),
    and the projection for a dedicated inner-product table in a fork of SP1, in prover gas, in proving time at
    the seconds per unit of gas of the newest proof of the model, and as a multiple of serving cost with that
    proof's machine (projected). Empty before the record of M13 holds its runs."""
    import io
    from contextlib import redirect_stdout
    m13 = load("m13_precompile")
    if not os.path.exists(m13.DEFAULT_RECORD) or not m13.parse(m13.DEFAULT_RECORD)[0]:
        return []
    with redirect_stdout(io.StringIO()):
        results = m13.main([])
    runs, _ = m13.parse(m13.DEFAULT_RECORD)
    shown = m13.machine3()
    out = []
    for key, name in m13.MODELS.items():
        if (key, "512x512") not in results or key not in shown:
            continue
        gas, rows = results[key, "512x512"]
        s_per, b, _ = shown[key]
        t_hi, t_lo = rows["upper"] * s_per, rows["lower"] * s_per
        out.append({"model": name, "variant": runs[key, "uint256", "512x512"]["gas"] / gas,
                    "hi": gas / rows["upper"], "lo": gas / rows["lower"], "ceiling": gas / rows["ceiling"],
                    "t_hi": t_hi, "t_lo": t_lo, "m_hi": t_hi / b, "m_lo": t_lo / b})
    return out


def stage3():
    """The lines of stage 3 (stage3_numbers), or "not estimated yet" before the record of M13 holds its runs."""
    sci = serving.sci
    numbers = stage3_numbers()
    if not numbers:
        return [("  stage 3 (an inner-product precompile): not estimated yet", ["not estimated yet"], ["plan/ROADMAP.md"])]
    out = []
    for n in numbers:
        out.append((f"  stage 3, {n['model']}, the full request: SP1's own 256-bit multiply-add in place of the sums of "
                    f"the check took {n['variant']:.3f} times the prover gas of the program of M12 (measured in SP1's "
                    f"executor; ratio derived)", [], []))
        out.append((f"  stage 3, {n['model']}, the full request, a dedicated inner-product table in a fork of SP1, the "
                    f"best case of the projection (the README states this one, D-020): {n['lo']:.2f} times less prover "
                    f"gas, {n['t_lo']:,.0f} s of proving and {sci(n['m_lo'])} times serving at the rates of the newest "
                    f"proof's machine (projected, model/m13_precompile.py; the whole range, {n['hi']:.2f} to "
                    f"{n['lo']:.2f} times, and at most {n['ceiling']:.2f} times if the sums cost nothing, stays in "
                    f"RESULTS.md)",
                    [], []))
    if len(numbers) == 2:
        best = [plain(n["m_lo"]) for n in numbers]
        out.append((f"    as plan/ROADMAP.md (under \"Dropped\") and RESULTS.md state it: {best[0]} and {best[1]} at best (projected)",
                    [f"{best[0]} and {best[1]}"], STAGES))
    return out


def build_b():
    """Build B's newest proof of GPT-2 124M's full request on an H200 and its first on that card: the tensor proof's
    time, SP1's, their sum, SP1's proof's size, SHA-256 and its verify call on the laptop (measured), the benchmark's
    serving time for an H200 (asserted) and the multiple over it (derived). The first is checked as
    model/m20_card.py checks a card's record; the newest by model/m34_h200.py, with the serving time measured on the
    same machine in 32-bit floats by the benchmark's ladder, the multiple over it and the GPU's mean utilisation over
    the ladder's samples with memory in use, every rung (derived)."""
    import io
    from contextlib import redirect_stdout
    M20 = load("m27_card").M26.M20
    f = M20.check(M20.parse(B_FIRST), B_FIRST)
    x = M20.figures(f)
    out = {"first": {"record": "research/runs/" + os.path.basename(B_FIRST), "card": f["word"],
                     "request": x["request"], "sp1": x["sp1"], "total": x["total"], "b_bench": x["serving"],
                     "multiple": x["multiple"], "proof_bytes": int(f["sp1"]["proof_bytes"]),
                     "sha256": f["sp1"]["proof_sha256"], "verify_s": float(f["verify"]["verify_s"]),
                     "tensor_bytes": int(f["prove"]["proof_bytes"]), "setup_s": float(f["sp1"]["setup_s"])}}
    with redirect_stdout(io.StringIO()):
        m = load("m34_h200").figures(B_NEWEST)
    c = m["card"]
    served = [v for k, v in m["samples"].items() if k.startswith("Served, gpt2-float32")]
    if len(served) != 1:
        sys.exit(f"{B_NEWEST}: {len(served)} parts of the samples of the serving, not one")
    out["newest"] = {"record": "research/runs/" + os.path.basename(B_NEWEST), "card": "H200",
                     "request": float(c["prove"]["request_s"]), "sp1": float(c["sp1"]["prove_s"]), "total": m["total"],
                     "b_bench": m["bench"], "multiple": m["bench_multiple"], "proof_bytes": int(c["sp1"]["proof_bytes"]),
                     "sha256": c["sp1"]["proof_sha256"], "verify_s": m["laptop_verify_s"],
                     "tensor_bytes": int(c["prove"]["proof_bytes"]), "setup_s": float(c["sp1"]["setup_s"]),
                     "b_same": m["served"]["b"], "same_multiple": m["multiple"], "utilisation": served[0][3]}
    return out


def build_b_lines():
    """The lines of stage 4: build B's proofs of GPT-2 124M's full request (build_b)."""
    b = build_b()
    new, first = b["newest"], b["first"]
    seconds, mb = f"{new['total']:.1f} s", f"{new['proof_bytes'] / 1e6:.2f} MB"
    bench, same = f"{new['multiple']:,.0f}x", f"{new['same_multiple']:,.0f}x"
    out = [(f"  stage 4, build B, GPT-2 124M's full request on one {new['card']} ({new['record']}): the tensor proof "
            f"{new['request']:.3f} s and SP1's compressed proof {new['sp1']:.3f} s, {new['total']:.3f} s in all; SP1's "
            f"proof {new['proof_bytes']:,d} bytes, sha256 {new['sha256']}, its verify call on the laptop "
            f"{new['verify_s']:.3f} s (measured); over the benchmark's serving time for an H200, "
            f"{new['b_bench']:.6f} GPU-seconds a reply (asserted), {new['multiple']:,.0f} times; over the serving time "
            f"measured on the same machine in 32-bit floats, {new['b_same']:.6f} GPU-seconds, "
            f"{new['same_multiple']:,.0f} times (derived); the GPU {new['utilisation']:.1f} % used on average over the "
            f"ladder's samples (derived); "
            f"the tensor proof {new['tensor_bytes']:,d} bytes and SP1's set-up of the key {new['setup_s']:.3f} s "
            f"(measured)",
            [f"{new['request']:.3f} s", f"{new['sp1']:.3f} s", f"{new['total']:.3f} s",
             f"{new['proof_bytes']:,d} bytes", new["sha256"], f"{new['b_bench']:.6f}", f"{new['b_same']:.6f}",
             f"{new['multiple']:,.0f} times", f"{new['same_multiple']:,.0f} times", f"{new['utilisation']:.1f} %",
             f"{new['verify_s']:.3f} s", f"{new['tensor_bytes']:,d} bytes", f"{new['setup_s']:.3f} s"],
            ["INTEGRATION.md"]),
           (f"    as README.md states it since 15 Dec 2026 (its GPT-2 124M row is M35's, m35_lines): M34's proof, the "
            f"release's asset, of {new['proof_bytes']:,d} bytes, sha256 {new['sha256']}; the benchmark's serving time "
            f"{new['b_bench']:.6f} GPU-seconds a reply; the GPU {new['utilisation']:.1f} % used over M34's ladder "
            f"(derived). Until then it stated {seconds} of proving, a proof of {mb}, {new['verify_s']:.2f} s to verify, "
            f"cost vs serving {bench}, with {same} over serving on the same machine",
            [f"{new['b_bench']:.6f}", f"{new['utilisation']:.1f} %", f"{new['proof_bytes']:,d} bytes", new["sha256"]],
            ["README.md"]),
           (f"  stage 4, build B, GPT-2 124M on one {first['card']}, the first proof on that card ({first['record']}): "
            f"{first['total']:.3f} s in all, {first['multiple']:,.0f} times the benchmark's serving time (measured; "
            f"derived)", [], []),
           (f"    as plan/ROADMAP.md's table of the stages and RESULTS.md state it: the first proof on one {new['card']} to the newest, "
            f"{first['multiple']:,.0f}x to {bench}, over the benchmark's serving time (derived; one proof each, on "
            f"different machines)", [f"{first['multiple']:,.0f}x to {bench}"], STAGES)]
    return out


def m32_lines():
    """Milestone M32: build B's full requests of Gemma 3 270M and Llama 3.2 1B on one H200, each over serving
    measured on the same machine in bfloat16 (model/m32_h200.py, which refuses a record whose figures do not hold
    together), as README.md and INTEGRATION.md state them; and the set-up and serving figures beside them. GPT-2 124M's
    row is M34's since 13 Dec 2026 (build_b_lines). Nothing before the record holds the run."""
    if not os.path.exists(M32_RECORD):
        return []
    import io
    from contextlib import redirect_stdout
    with redirect_stdout(io.StringIO()):
        f = load("m32_h200").figures(M32_RECORD)
    m = f["models"]
    g, l = m["gemma3"], m["llama3"]
    out = [("== build B's three models on one H200 (research/runs/M32-h200.md, model/m32_h200.py)", [], [])]
    for key, name in (("gemma3", "Gemma 3 270M"), ("llama3", "Llama 3.2 1B")):
        x = m[key]
        seconds, mb = f"{x['total']:.1f} s", f"{int(x['sp1']['proof_bytes']) / 1e6:.2f} MB"
        out.append((f"  stage 4, build B, {name}'s full request on one H200: the tensor proof "
                    f"{float(x['prove']['request_s']):.3f} s and SP1's compressed proof {float(x['sp1']['prove_s']):.3f} s, "
                    f"{x['total']:.3f} s in all; SP1's proof {int(x['sp1']['proof_bytes']):,d} bytes, its verify call on "
                    f"the laptop {x['laptop_verify_s']:.3f} s (measured); over the serving time measured on the same "
                    f"machine in bfloat16, {x['b']:.6f} GPU-seconds a reply, {x['multiple']:,.0f} times (derived)",
                    [f"{x['total']:.3f} s"], ["INTEGRATION.md"]))
        out.append((f"    as README.md states it: {seconds} of proving on one NVIDIA H200, a proof of {mb}, "
                    f"{x['laptop_verify_s']:.2f} s to verify (the verify call), cost vs serving {x['multiple']:,.0f}x over "
                    f"serving on the same machine, in bfloat16, {x['b']:.6f} GPU-seconds a reply",
                    [f"**{seconds}**", f"{x['laptop_verify_s']:.2f} s, the verify call alone",
                     f"**{x['multiple']:,.0f}x** over serving on the same machine, in bfloat16", f"{x['b']:.6f}"],
                    ["README.md"]))
    pair = f"{g['multiple']:,.0f}x and {l['multiple']:,.0f}x over serving on the same machine"
    out.append((f"    as plan/ROADMAP.md's table of the stages and RESULTS.md state them: {pair}, untuned (derived; one proof each)",
                [pair], STAGES))
    pair_i = f"{g['multiple']:,.0f} and {l['multiple']:,.0f} times serving measured on that machine in bfloat16"
    out.append((f"    as INTEGRATION.md states them: {pair_i}", [pair_i], ["INTEGRATION.md"]))
    use = {name: held for name, (_, _, _, held) in f["samples"].items()}
    served = f"{use_of(use, 'Served, gemma3'):.1f} % and {use_of(use, 'Served, llama3'):.1f} %"
    out.append((f"  the GPU while Gemma 3 270M and Llama 3.2 1B were served on that H200: {served} in use on average over "
                f"the samples with memory in use (derived)", [served], ["README.md"]))
    roots = {k: float(m[k]["root"]["commit_s"]) for k in m}
    setup = float(f["main"]["sp1"]["setup_s"])
    key = f"SP1's key, about {setup:.0f} s"
    roots_w = f"from {roots['gpt2']:.0f} s for GPT-2 124M to {roots['llama3']:.0f} s for Llama 3.2 1B"
    out.append((f"  the set-up a request is proved without, on that H200 (measured): {key}, and the commitment of the "
                f"weights, {roots_w}", [key, roots_w], ["README.md"]))
    return out


def m35_lines():
    """Milestone M35: GPT-2 124M, a session of five requests on one H200 through the benchmark's harness
    (research/runs/M35-h200.md, model/m35_h200.py, which refuses a record whose figures do not hold together): a reply's
    proving time, the prove call less the replies' writing over five, and its multiples, as README.md states them since
    15 Dec 2026. A multiple of a reply of a session, not of one request proved alone: the sentence says so."""
    if not os.path.exists(M35_RECORD):
        return []
    import io
    from contextlib import redirect_stdout
    with redirect_stdout(io.StringIO()):
        f = load("m35_h200").figures(M35_RECORD)
    s = f["served"]
    seconds, bench, same = f"{f['a']:.1f} s", f"{f['bench_multiple']:,.0f}x", f"{f['multiple']:,.0f}x"
    return [("== build B's session of five requests of GPT-2 124M on one H200 (research/runs/M35-h200.md, model/m35_h200.py)",
             [], []),
            (f"  a reply of the session: the prove call {f['call']:.3f} s less the replies {f['replies_s']:.3f} s, over five, "
             f"{f['a']:.3f} s (derived); over the benchmark's serving time for an H200, {f['bench']:.6f} GPU-seconds "
             f"(asserted), {f['bench_multiple']:,.0f} times; over serving measured on the same machine in 32-bit floats, "
             f"{s['b']:.6f} GPU-seconds, {f['multiple']:,.0f} times (derived)",
             [f"{f['call']:.3f} s", f"{f['a']:.3f} s", f"{f['bench_multiple']:,.0f} times", f"{f['multiple']:,.0f} times",
              f"{s['b']:.6f}"], ["research/runs/M35-h200.md"]),
            (f"    as README.md states it: {seconds} a reply, in a session of five, cost vs serving {bench}, with {same} "
             f"over serving on the same machine, {s['b']:.6f} GPU-seconds a reply",
             [f"**{seconds}** a reply, in a session of five", f"**{bench}**", f"{same} over serving on the same machine",
              f"{s['b']:.6f}", "[M35](research/runs/M35-h200.md)"], ["README.md"])]


def m43_lines():
    """Milestone M43: Llama 3.1 8B, a session of five requests on one H200 (research/runs/M43-h200.md,
    model/m43_h200.py, which refuses a record whose figures do not hold together): a reply with the session's set-up
    marked apart, and its multiple over the benchmark's serving time; the base model's fidelity of milestone M31; and of
    Llama 3.1 8B Instruct, milestone M44's top-token figure (model/m44_instruct.py) and the time a reply of the adapter's
    rehearsal (research/runs/M44-instruct-8b.md, section 8), as README.md states them since 21 Dec 2026."""
    if not os.path.exists(M43_RECORD):
        return []
    import io
    from contextlib import redirect_stdout
    m43 = load("m43_h200")
    m43.PATH = M43_RECORD
    with open(M43_RECORD, encoding="utf-8") as f:
        text = f.read()
    with redirect_stdout(io.StringIO()):
        ses = m43.session(m43.section(text, m43.L8), "Llama 3.1 8B", "21")
    b = 512 / m43.plan.SERVED_RATE
    c = ses["marked"] / m43.REQUESTS
    seconds, bench = f"{c:.1f} s", f"{c / b:,.0f}x"
    with open(os.path.join(RUNS, "M31-llama3-8b.md"), encoding="utf-8") as f:
        found = [m for m in map(RE_FIDELITY.match, f) if m]
    if not found:
        sys.exit("M31-llama3-8b.md: no line FIDELITY")
    agree, positions = int(found[0].group(1)), int(found[0].group(2))
    fid = f"{100 * agree / positions:.2f} %"
    out = [("== build B's session of five requests of Llama 3.1 8B on one H200 (research/runs/M43-h200.md, "
            "model/m43_h200.py)", [], []),
           (f"  a reply of the session with its set-up marked: the session {ses['seconds']:.3f} s less the set-up "
            f"{ses['setup']:.3f} s, over five, {c:.3f} s (derived); over the benchmark's serving time for an H200, "
            f"{b:.6f} GPU-seconds (asserted), {c / b:,.0f} times; the base model's top-token agreement {agree:,d} of "
            f"{positions:,d} positions, {fid} (counts measured, research/runs/M31-llama3-8b.md)", [], []),
           (f"    as README.md states it: {seconds} a reply, in a session of five, cost vs serving {bench}, fidelity {fid}",
            [f"**{seconds}** a reply, in a session of five", f"**{bench}**", fid, f"{b:.6f}",
             "[M43](research/runs/M43-h200.md)"], ["README.md"])]
    if not os.path.exists(M44_RECORD):
        return out
    m44 = load("m44_instruct")
    found44, _ = m44.scores_of(M44_RECORD)
    row = found44.get(("run", m44.ROW))
    with open(M44_RECORD, encoding="utf-8") as f:
        rehearsal = re.search(r"less the replies' writing, over\s+five: ([0-9.]+) s, ([0-9,]+) times serving", f.read())
    if row is None or rehearsal is None:
        return out
    pct = f"{m44.percent(row):.2f} %"
    out.append((f"  Llama 3.1 8B Instruct (research/runs/M44-instruct-8b.md): the top token of the benchmark's reference at "
                f"{pct} of the fresh positions of its fifteen replies (derived, model/m44_instruct.py); the adapter's "
                f"rehearsal, {rehearsal.group(1)} s a reply, {rehearsal.group(2)} times serving (derived by the "
                f"benchmark's formulas, section 8)",
                [pct, f"{rehearsal.group(1)} s a reply", f"{rehearsal.group(2)}x"], ["README.md"]))
    return out


def use_of(use, prefix):
    """The mean utilization of the one part of the samples whose title begins with `prefix`."""
    got = [v for k, v in use.items() if k.startswith(prefix + ":")]
    if len(got) != 1:
        sys.exit(f"{M32_RECORD}: {len(got)} parts of the samples named '{prefix}', not one")
    return got[0]


def round_log(x):
    """The exponent of the power of ten nearest to x on a logarithmic scale."""
    import math
    return round(math.log10(x))


def figure_numbers():
    """What model/figures.py draws: the multiples of the four proofs of the full request, the range of
    stage 1, the target, and the size of the newest proof of GPT-2 124M."""
    rows = full_proofs()
    return {"rows": rows, "stage1": stage1(), "target": TARGET, "headline": headline(rows), "newest": newest(rows),
            "stage3": stage3_numbers(), "build_b": build_b()}


def main():
    args = sys.argv[1:]
    if args not in ([], ["--check"]):
        sys.exit("usage: python3 -I model/public.py [--check]")
    print("measured inputs: research/runs/M2-exit-test.md, M3-exit-test.md, M6-exit-test.md, M8-exit-test.md, "
          "M9-exit-test.md, M10-exit-test.md, serving-time.md, M21-card.md, M34-h200.md" +
          (", M32-h200.md" if os.path.exists(M32_RECORD) else "") +
          (", M35-h200.md" if os.path.exists(M35_RECORD) else "") +
          (", M43-h200.md, M31-llama3-8b.md" if os.path.exists(M43_RECORD) else "") +
          (", M44-instruct-8b.md" if os.path.exists(M44_RECORD) else "") +
          (", M11-exit-test.md" if os.path.exists(M11_RECORD) else "") +
          (", M12-exit-test.md" if os.path.exists(M12_RECORD) else "") +
          (", M12-full-requests.md" if os.path.exists(M12_LATER) else ""))
    every = lines()
    for text, _, _ in every:
        print(text)
    if not args:
        return
    missing = []
    for _, must, docs in every:
        for doc in docs:
            with open(os.path.join(ROOT, doc), encoding="utf-8") as f:
                body = f.read()
            missing += [(doc, s) for s in must if s not in body]
    print("== check: every figure above, as printed, in the documents that state it")
    for doc, s in missing:
        print(f"  MISSING in {doc}: {s}")
    if missing:
        sys.exit(1)
    print("  all there")


if __name__ == "__main__":
    main()
