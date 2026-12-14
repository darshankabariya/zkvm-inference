#!/usr/bin/env python3
"""The proofs of milestone M12, part B, from its record (research/runs/M12-exit-test.md): the runs that
scripts/m12-gpu-all.sh (at commit cc8f146) made on one rented machine with one NVIDIA L40S.

Run: python3 -I model/m12_stage2.py --proofs [RECORD]

Nothing measured is typed in here. Read from the record: the machine's log (the line `== TIME run LABEL:
MODEL REQUEST, the SERVER GPU server ...` that starts each run, the line `RESULT prove` of its proof and
the line `DONE run LABEL` that says the proof was made and verified there); the lines of proofs.txt,
which name the proof file of each run; for each proof file the count of its shards and the time its GPU
permit was held, as model/m5_proof.py prints them with --chunks and --permits from the proof's output on
the machine; and the two serving runs, each under a heading that names its model. The cycles and the
prover gas of a program of M12 are those of the executor runs of part A in the same record; those of the
programs before M12 come from their records, through model/m12_stage2.py.

Grades (README.md): "measured" for a value copied from the record, "derived" for arithmetic done here.

What it prints:
- every run with a verified proof: its time, per request, its shards, the share of the time in which
  the server's GPU permit was held, and the seconds per 10^9 PGU;
- item 4, the control: the program before M12 and the program of M12, each model, the request of
  16 + 16 tokens, the same machine and the released GPU server; and this machine beside those of M9
  and M10, by the control alone;
- item 1: the released GPU server against the patched one, and the two further runs of the patched one;
- item 2: a batch of eight requests of 16 + 16 tokens, per request, beside one request proved alone;
- the full request of 512 + 512 tokens, beside the proofs of M9 and M10 (their times, their shards from
  the record of M10, their serving runs), its multiple of serving cost with the serving run of the same
  machine, and the two models of this machine beside each other;
- how long the machine's script ran, from its last line where the record quotes it.

A record of further machines (research/runs/M12-full-requests.md) names each in a heading `## Machine N: `.
Its runs are printed machine by machine: the control beside the machines of M9 and M10 and beside that of
the exit test, and the full requests, with the serving runs of that record, in the same way.

One proof of each run, all on one machine: a ratio between two of them is of two runs. The patched GPU
server is not SP1's code and Succinct Labs has not reviewed it; the zkVM, its proof system and its
verifier are SP1's own in every run. No security claim.
"""

import os
import re
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
MODELS = {"gpt2": "GPT-2 124M", "gemma3": "Gemma 3 270M"}

RE_RUN = re.compile(r"^== (\S+) run (\S+): (gpt2|gemma3) (\S+), the (released|patched) GPU server \(sha256 ([0-9a-f]{64})\) ?(.*)$")
RE_DONE = re.compile(r"^DONE run (\S+)$")
RE_RESULT = re.compile(r"^RESULT prove (.*)$")
RE_PROOF = re.compile(r"^(\S+) (gpt2|gemma3) (\S+) (released|patched) (\S+/(gpu-[^/ ]+)\.proof) (\d+) ([0-9a-f]{64})$")
RE_SHARDS = re.compile(r"^\s+(gpu-\S+): .*: ([\d,]+) shards over ([\d,]+) units of the clock")
RE_PERMIT = re.compile(r"^\s+(gpu-\S+): ([\d.,]+) s from `Proving with mode` to `Destroying key`; ([\d,]+) permits "
                       r"released in it, held ([\d.,]+) s in all \(([\d.]+) %\), free ([\d.,]+) s")
RE_SERVING = re.compile(r"^#+ .*[Ss]erving run of (GPT-2 124M|Gemma 3 270M)")
RE_HEADING = re.compile(r"^#{2,3} ")
# A record of more than one machine names each in a heading of this form; what follows, up to the next such
# heading, is that machine's. The record of the exit test has one machine and no such heading.
RE_MACHINE = re.compile(r"^## Machine (\d+): ")
RE_BATCH = re.compile(r"^(\d+)x(\d+)x(\d+)$")
RE_CPU = re.compile(r"^CPU proof=(\S+) (.*)$")
RE_CONTAINER = re.compile(r"^CONTAINER proof=(\S+) (.*)$")
RE_QUOTA = re.compile(r"^RUN proof=\S+ .*cpus_allowed=(\d+) cpu_quota=(\S+)")


def number(text):
    return float(text.replace(",", ""))


def fields(text):
    return dict(item.split("=", 1) for item in text.split() if "=" in item)


def parse(path):
    """(runs, serving): the runs of the machine's log that ended with a verified proof, in its order, each
    with the fields of its `RESULT prove` line, its proof file, its shards and its permit; and the text of
    each serving run, by model, of a record of one machine. A run has under "machine" the number of the
    heading `## Machine N: ` it stands under, or None in a record of one machine; a label counts once per
    machine. For a record of several machines the serving runs are those of parse_machines."""
    runs, serving = parse_machines(path)
    return runs, serving.get(None, {})


def parse_machines(path):
    """(runs, serving): as parse, with the serving runs kept apart by machine: {machine: {model: text}}. A
    serving run belongs to the machine under whose heading it stands, like a run."""
    runs, order, current, proofs, shards, permits = {}, [], None, {}, {}, {}
    serving, serving_model, done, machine = {}, None, set(), None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if RE_HEADING.match(line):
                m = RE_MACHINE.match(line)
                if m:
                    machine = int(m.group(1))
                m = RE_SERVING.match(line)
                serving_model = m.group(1) if m else None
                current = None
                continue
            if serving_model:
                serving.setdefault(machine, {}).setdefault(serving_model, []).append(line)
            m = RE_RUN.match(line)
            if m:
                _, label, model, request, server, sha, options = m.groups()
                current = {"label": label, "model": model, "request": request, "server": server,
                           "server_sha256": sha, "options": options, "results": [], "machine": machine}
                if (machine, label) not in runs:
                    order.append((machine, label))
                runs[machine, label] = current
                continue
            if line.startswith("== "):
                current = None
            m = RE_DONE.match(line)
            if m:
                done.add((machine, m.group(1)))
            m = RE_RESULT.match(line)
            if m and current is not None:
                r = fields(m.group(1))
                if r not in current["results"]:
                    current["results"].append(r)
            if current is not None:
                for name, pattern in (("cpu", RE_CPU), ("container", RE_CONTAINER)):
                    m = pattern.match(line)
                    if m and m.group(1) == current["request"]:
                        current[name] = fields(m.group(2))
                m = RE_QUOTA.match(line)
                if m:
                    current["cpus_allowed"], current["cpu_quota"] = m.groups()
            m = RE_PROOF.match(line)
            if m:
                proofs[machine, m.group(1)] = {"path": m.group(5), "stem": m.group(6), "bytes": int(m.group(7)), "sha256": m.group(8)}
            m = RE_SHARDS.match(line)
            if m:
                shards[m.group(1)] = int(number(m.group(2)))
            m = RE_PERMIT.match(line)
            if m:
                permits[m.group(1)] = {"span_s": number(m.group(2)), "held_s": number(m.group(4)),
                                       "held_percent": float(m.group(5)), "free_s": number(m.group(6))}
    out = []
    for label in order:
        run = runs[label]
        if label not in done or not run["results"]:
            continue
        # A run that made the smallest proof first prints two lines: the proof of the run is the larger.
        result = max(run["results"], key=lambda r: int(r["prompt"]))
        run.update(prove_s=float(result["prove_s"]), requests=int(result.get("requests", "1")),
                   prompt=int(result["prompt"]), reply=int(result["reply"]), vkey=result["vkey"],
                   proof_bytes=int(result["proof_bytes"]), setup_s=float(result["setup_s"]),
                   server_rss=int(result["gpu_server_peak_rss_bytes"]))
        proof = proofs.get(label)
        if proof:
            run["proof"] = proof
            run["shards"] = shards.get(proof["stem"])
            run["permit"] = permits.get(proof["stem"])
        out.append(run)
    return out, {m: {k: "\n".join(v) + "\n" for k, v in by_model.items()} for m, by_model in serving.items()}


def role(run):
    """What a run is, by its label: control, new, patched, patched-off, patched-8, batch8 or full; a label
    may end with -again (the second try) or -released (made with the released server after the patched)."""
    label = run["label"]
    for suffix in ("-again", "-released"):
        while label.endswith(suffix):
            label = label[: -len(suffix)]
    name, _, model = label.rpartition("-")
    return name if model in MODELS else label


def counts(run, part_a, old):
    """(cycles, gas) of a run's program on its request: part A's executor run for a program of M12, the
    earlier records for a program before M12; None where the record has no such run."""
    m = RE_BATCH.match(run["request"])
    if role(run) == "control":
        return old.get((run["model"], run["request"]))
    key = (run["model"], f"batch{m.group(1)}", f"{m.group(2)}x{m.group(3)}") if m else (run["model"], "one", run["request"])
    a = part_a.get(key)
    return (a["cycles"], a["gas"]) if a else None


def find(runs, name, model):
    """The last run of that role and model with a verified proof, or None."""
    found = [r for r in runs if role(r) == name and r["model"] == model]
    return found[-1] if found else None


def ratio(a, b):
    return f"{a / b:.3f}" if a and b else "n/a"


def print_all(runs, part_a, old):
    print("== every run of the machine that ended with a proof verified there (times measured; shards counted and "
          "the permit's share derived from SP1's lines; per request and per PGU derived). One proof each.")
    print(f"   {'run':<24} {'model':<13} {'request':<9} {'server':<9} {'prove s':>10} {'per request':>12} {'shards':>7} "
          f"{'permit held':>12} {'gas (PGU)':>15} {'s per 10^9 PGU':>15}")
    for r in runs:
        if r["request"] == "smallest":
            continue
        c = counts(r, part_a, old)
        gas = f"{c[1]:,d}" if c else "n/a"
        rate = f"{r['prove_s'] / c[1] * 1e9:.3f}" if c else "n/a"
        shards = f"{r['shards']:,d}" if r.get("shards") else "n/a"
        held = f"{r['permit']['held_percent']:.1f} %" if r.get("permit") else "n/a"
        print(f"   {r['label']:<24} {MODELS[r['model']]:<13} {r['request']:<9} {r['server']:<9} {r['prove_s']:>10,.3f} "
              f"{r['prove_s'] / r['requests']:>12,.3f} {shards:>7} {held:>12} {gas:>15} {rate:>15}")
        if r["options"].replace("--skip-smallest", "").strip():
            print(f"   {'':<24} with {r['options'].replace('--skip-smallest', '').strip()}")
    quota = sorted({(r.get("cpus_allowed"), r.get("cpu_quota")) for r in runs if r.get("cpu_quota")})
    if quota:
        print("   the machine's container: " + "; ".join(f"{a} CPUs allowed, a quota of {q}" for a, q in quota))


RE_ALL_DONE = re.compile(r"^M12 ALL DONE: (\d+) runs ended with a verified proof \(\S+, (\d+) s\)$", re.M)


def print_whole(path, machine=None):
    """The last line of the machine's script, where the record quotes it: how long the whole list took. In a
    record of several machines, the line under that machine's heading."""
    with open(path, encoding="utf-8") as f:
        text = f.read()
    if machine is not None:
        parts = re.split(r"^(?=## Machine \d+: )", text, flags=re.M)
        text = "".join(part for part in parts if part.startswith(f"## Machine {machine}: "))
    m = RE_ALL_DONE.search(text)
    if m:
        s = int(m.group(2))
        print(f"   the machine's script, from its start to its last line: {s:,d} s, {s / 3600:.2f} hours, {m.group(1)} runs "
              "with a verified proof, the smallest proof among them (measured; hours derived)")


def print_control(runs, part_a, old, old_proofs):
    print("== item 4, the control, and items 2 and 3: the program before M12 and the program of M12 on the request "
          "of 16 + 16 tokens, the same machine, the released GPU server (times measured, shards counted from SP1's lines; ratios derived, "
          "each of two runs)")
    for model in MODELS:
        c, n = find(runs, "control", model), find(runs, "new", model)
        if not c or not n:
            print(f"   {MODELS[model]}: the record has not both proofs")
            continue
        cc, nc = counts(c, part_a, old), counts(n, part_a, old)
        print(f"   {MODELS[model]}: before M12 {c['prove_s']:,.3f} s, M12 {n['prove_s']:,.3f} s: "
              f"{ratio(n['prove_s'], c['prove_s'])} times the time ({100 * (n['prove_s'] / c['prove_s'] - 1):+.2f} %)")
        if cc and nc:
            print(f"      prover gas {cc[1]:,d} and {nc[1]:,d} PGU: {ratio(nc[1], cc[1])} times "
                  f"({100 * (nc[1] / cc[1] - 1):+.2f} %); cycles {cc[0]:,d} and {nc[0]:,d}: {ratio(nc[0], cc[0])} times")
        if c.get("shards") and n.get("shards"):
            print(f"      shards {c['shards']:,d} and {n['shards']:,d}: {ratio(n['shards'], c['shards'])} times "
                  f"({100 * (n['shards'] / c['shards'] - 1):+.2f} %)")
        if cc and nc:
            print(f"      seconds per 10^9 PGU: {c['prove_s'] / cc[1] * 1e9:.3f} before, {n['prove_s'] / nc[1] * 1e9:.3f} with M12")
        before = old_proofs.get((model, 16))
        if before:
            print(f"      this machine beside that of {'M9' if model == 'gpt2' else 'M10'}, by the control: "
                  f"{c['prove_s']:,.3f} s here, {before:,.3f} s there, {ratio(c['prove_s'], before)} times: the same program, "
                  "request and settings, another machine")


def print_machine(runs, old_proofs, exit_runs):
    """A further machine, by its control: beside the machines of M9 and M10 and beside that of the exit test."""
    print("   the control, the program before M12 on the request of 16 + 16 tokens with the released GPU server: the "
          "same program, request and settings on each machine (times measured; ratios derived, each of two runs)")
    for model in MODELS:
        c = find(runs, "control", model)
        if not c:
            print(f"   {MODELS[model]}: no proof of the control on this machine")
            continue
        line = f"   {MODELS[model]}: {c['prove_s']:,.3f} s here"
        before = old_proofs.get((model, 16))
        if before:
            line += (f"; {before:,.3f} s on the machine of {'M9' if model == 'gpt2' else 'M10'}, "
                     f"{ratio(c['prove_s'], before)} times")
        there = find(exit_runs, "control", model)
        if there:
            line += (f"; {there['prove_s']:,.3f} s on the machine of the exit test of M12, "
                     f"{ratio(c['prove_s'], there['prove_s'])} times")
        if c.get("shards"):
            line += f"; {c['shards']:,d} shards"
        print(line)


def print_server(runs):
    print("== item 1: the released GPU server and the patched one, the programs of M12 on 16 + 16 tokens, the same "
          "machine (times measured, the permit's share derived from SP1's lines; ratios derived, each of two runs). The patched server is not SP1's "
          "code and Succinct Labs has not reviewed it; the zkVM, its proof system and its verifier are SP1's own.")
    sums = [0.0, 0.0]
    both = True
    for model in MODELS:
        a, b = find(runs, "new", model), find(runs, "patched", model)
        if not a or not b:
            print(f"   {MODELS[model]}: the record has not both proofs")
            both = False
            continue
        sums[0] += a["prove_s"]
        sums[1] += b["prove_s"]
        line = (f"   {MODELS[model]}: released {a['prove_s']:,.3f} s, patched {b['prove_s']:,.3f} s: "
                f"{ratio(b['prove_s'], a['prove_s'])} times ({100 * (b['prove_s'] / a['prove_s'] - 1):+.2f} %)")
        if a.get("permit") and b.get("permit"):
            line += (f"; the permit held {a['permit']['held_percent']:.1f} % and {b['permit']['held_percent']:.1f} % "
                     f"of the time, free {a['permit']['free_s']:,.1f} s and {b['permit']['free_s']:,.1f} s")
        print(line)
    if both:
        print(f"   both models: released {sums[0]:,.3f} s, patched {sums[1]:,.3f} s: {ratio(sums[1], sums[0])} times "
              f"({100 * (sums[1] / sums[0] - 1):+.2f} %). The rule of the machine's script for going on: the patched "
              f"server if its sum is smaller, so the {'patched' if sums[1] < sums[0] else 'released'} one")
    base, patched = find(runs, "new", "gpt2"), find(runs, "patched", "gpt2")
    for name, what in (("patched-off", "the patched build told to take the permit first, as the release does "
                                       "(SP1_GPU_PERMIT_AFTER_HOST_TRACES=0)"),
                       ("patched-8", "the patched build with 8 pinned buffers for the core prover "
                                     "(SP1_GPU_CORE_PINNED_BUFFERS=8; the release has 4)")):
        r = find(runs, name, "gpt2")
        if not r:
            print(f"   GPT-2 124M, {what}: no proof in the record")
            continue
        line = f"   GPT-2 124M, {what}: {r['prove_s']:,.3f} s"
        if base:
            line += f", {ratio(r['prove_s'], base['prove_s'])} times the released server's"
        if patched:
            line += f", {ratio(r['prove_s'], patched['prove_s'])} times the patched one's"
        print(line)


def print_batch(runs, part_a, old):
    print("== item 2: eight requests of 16 + 16 tokens in one proof, per request, beside one request proved alone on "
          "the same machine (times measured; the rest derived, each ratio of two runs)")
    for model in MODELS:
        b = find(runs, "batch8", model)
        if not b:
            print(f"   {MODELS[model]}: no proof of a batch in the record")
            continue
        # The proof of one request made with the same GPU server, if there is one.
        one = find(runs, "patched" if b["server"] == "patched" else "new", model) or find(runs, "new", model)
        per = b["prove_s"] / b["requests"]
        line = f"   {MODELS[model]}: {b['requests']} requests in {b['prove_s']:,.3f} s, {per:,.3f} s per request"
        if one:
            line += (f"; one alone {one['prove_s']:,.3f} s ({one['label']}, the {one['server']} server; the batch with "
                     f"the {b['server']} one): {one['prove_s'] / per:.3f} times cheaper per request")
        print(line)
        bc, oc = counts(b, part_a, old), counts(one, part_a, old) if one else None
        if bc and oc:
            print(f"      by the prover gas of part A: {oc[1] / (bc[1] / b['requests']):.3f} times; the batch took "
                  f"{b['prove_s'] / bc[1] * 1e9:.3f} s per 10^9 PGU, the one request {one['prove_s'] / oc[1] * 1e9:.3f}")
        if b.get("shards") and one and one.get("shards"):
            print(f"      shards: {b['shards']:,d} for the batch, {one['shards']:,d} for the one request")


def serving_of(text):
    """(b, the level of max_num_seqs it was measured at, the levels tried) of the full request of 512 + 512
    tokens, from the text of a serving run in the record; or, as a string, why there is none. b is the
    GPU-seconds per served reply at full load, as model/serving.py derives it."""
    serving = __import__("serving")
    if not text:
        return "no serving run of this model in the record"
    with tempfile.NamedTemporaryFile("w", suffix=".txt", encoding="utf-8", delete=False) as f:
        f.write(text)
    try:
        s_runs, _, _ = serving.parse(f.name)
    finally:
        os.unlink(f.name)
    if not s_runs:
        return "the serving run of this model has no line RESULT full-load"
    serving.check_runs(s_runs)
    b = serving.serving_b(s_runs)
    if 512 not in b:
        return "the serving run has no request of 512 + 512 tokens"
    best, level, _, _, levels = b[512]
    return best, level, levels


def full_requests(path):
    """For model/public.py: {name of the model: the run of its full request of 512 + 512 tokens, with "b",
    the GPU-seconds per served reply of the serving run of the same machine}, for the models whose proof
    the record holds together with a serving run of the machine that made it."""
    sys.path.insert(0, HERE)
    try:
        runs, serving_text = parse_machines(path)
        out = {}
        for model, name in MODELS.items():
            r = find(runs, "full", model)
            served = serving_of(serving_text.get(r["machine"], {}).get(name)) if r else "no proof"
            if r and r.get("proof") and not isinstance(served, str):
                out[name] = dict(r, b=served[0])
        return out
    finally:
        sys.path.remove(HERE)


def short_requests(path):
    """For model/public.py: {name of the model: what the proofs of 16 + 16 tokens of the record show}. Under
    "control" and "new" the proofs of the program before M12 and of the program of M12 with the released
    GPU server; under "patched" that of the program of M12 with the patched server; under "batch" the
    proof of eight requests and under "alone" the proof of one request made with the same server as it.
    A key is missing where the record has no such proof."""
    sys.path.insert(0, HERE)
    try:
        runs, _ = parse(path)
    finally:
        sys.path.remove(HERE)
    out = {}
    for model, name in MODELS.items():
        row = {}
        for key in ("control", "new", "patched"):
            r = find(runs, key, model)
            if r:
                row[key] = r
        b = find(runs, "batch8", model)
        if b:
            row["batch"] = b
            one = find(runs, "patched" if b["server"] == "patched" else "new", model) or find(runs, "new", model)
            if one:
                row["alone"] = one
        if row:
            out[name] = row
    return out


def print_full(runs, part_a, old, old_proofs, old_shards, serving_text, exit_runs=()):
    print("== the full request of 512 + 512 tokens, one request proved alone (times measured; ratios and multiples "
          "derived). Beside it the proof of M9 (GPT-2 124M) or M10 (Gemma 3 270M): another program, on another machine")
    serving = __import__("serving")
    for model in MODELS:
        r = find(runs, "full", model)
        if not r:
            print(f"   {MODELS[model]}: no proof of the full request in the record")
            continue
        before = old_proofs.get((model, 512))
        c = counts(r, part_a, old)
        line = f"   {MODELS[model]}: {r['prove_s']:,.3f} s with the {r['server']} server"
        if r.get("shards"):
            line += f", {r['shards']:,d} shards"
        if c:
            line += f", {r['prove_s'] / c[1] * 1e9:.3f} s per 10^9 PGU"
        if before:
            line += f"; {before:,.3f} s at {'M9' if model == 'gpt2' else 'M10'}: {ratio(r['prove_s'], before)} times"
        print(line)
        control = find(runs, "control", model)
        if control and before and old_proofs.get((model, 16)):
            machine = control["prove_s"] / old_proofs[model, 16]
            print(f"      this machine took {machine:.3f} times as long as that one on the control of 16 + 16 tokens; "
                  f"the earlier proof at that ratio would be {before * machine:,.0f} s here (projected, from one pair of runs), "
                  f"and this proof took {r['prove_s'] / (before * machine):.3f} times that")
        was = old_shards.get((model, 512))
        if was and r.get("shards") and (model, "512x512") in old and c:
            gas = old[model, "512x512"][1]
            print(f"      shards: {was:,d} for the earlier proof, {r['shards']:,d} for this one: {ratio(r['shards'], was)} times, "
                  f"for {ratio(c[1], gas)} times the prover gas; the earlier proof took {before / gas * 1e9:.3f} s per 10^9 PGU "
                  "on its machine")
        there, there_control = find(exit_runs, "full", model), find(exit_runs, "control", model)
        if there:
            line = (f"      on the machine of the exit test of M12, with the {there['server']} server: {there['prove_s']:,.3f} s; "
                    f"this proof took {ratio(r['prove_s'], there['prove_s'])} times that")
            if control and there_control:
                line += (f", and the control {ratio(control['prove_s'], there_control['prove_s'])} times its control there "
                         "(two machines; the full requests with two builds of the GPU server)")
            print(line)
        served = serving_of(serving_text.get(MODELS[model]))
        if isinstance(served, str):
            print(f"      {served}: no multiple")
            continue
        best, level, levels = served
        print(f"      served on the same machine: b = {best:.4e} GPU-seconds per reply at max_num_seqs {level}, the "
              f"faster of {', '.join(str(x) for x in levels)}; multiple of serving cost {serving.sci(r['prove_s'] / best)}")
        earlier_runs, _, _ = serving.parse(serving.DEFAULT_RECORD if model == "gpt2" else serving.M10_RECORD)
        earlier = serving.serving_b(earlier_runs)[512][0]
        if before:
            print(f"      the earlier proof: b = {earlier:.4e} in its record, multiple {serving.sci(before / earlier)}; this "
                  f"machine served {best / earlier:.3f} times as slowly as that serving run's, and the multiple is "
                  f"{r['prove_s'] / best / (before / earlier):.3f} times the earlier one")
        batch2 = part_a.get((model, "batch2", "512x512"))
        if batch2 and c:
            per = batch2["gas"] / batch2["requests"]
            print(f"      two such requests in one run, in the executor: {batch2['gas']:,d} PGU, {per:,.0f} per request, "
                  f"{c[1] / per:.3f} times cheaper; at this proof's seconds per PGU {per * r['prove_s'] / c[1]:,.0f} s per "
                  "request (projected: no such proof was made)")
    a, b = find(runs, "full", "gpt2"), find(runs, "full", "gemma3")
    ca, cb = (counts(x, part_a, old) if x else None for x in (a, b))
    if a and b and ca and cb and a.get("shards") and b.get("shards"):
        print(f"   the two models on this machine, {MODELS['gemma3']} over {MODELS['gpt2']}: {b['prove_s'] / a['prove_s']:.3f} times "
              f"the time for {cb[1] / ca[1]:.3f} times the prover gas and {b['shards'] / a['shards']:.3f} times the shards "
              "(two models, two programs, one machine)")
        ob, oa = old_proofs.get(("gemma3", 512)), old_proofs.get(("gpt2", 512))
        sb, sa = old_shards.get(("gemma3", 512)), old_shards.get(("gpt2", 512))
        if oa and ob and sa and sb:
            ga, gb = old["gpt2", "512x512"][1], old["gemma3", "512x512"][1]
            print(f"      at M9 and M10: {ob / oa:.3f} times the time for {gb / ga:.3f} times the prover gas and "
                  f"{sb / sa:.3f} times the shards (two machines)")


def main(path, shown, part_a):
    sys.path.insert(0, HERE)
    try:
        stage2 = __import__("m12_stage2")
        runs, serving_by_machine = parse_machines(path)
        serving_text = serving_by_machine.get(None, {})
        if not runs:
            sys.exit(f"{shown}: no run of scripts/m12-gpu-all.sh (at commit cc8f146) with a verified proof (part B is not recorded)")
        old = stage2.before()
        old_proofs = stage2.old_proofs()
        machines = []
        for r in runs:
            if r["machine"] not in machines:
                machines.append(r["machine"])
        if machines == [None]:
            print(f"measured inputs: {shown} (part B: the machine's log, proofs.txt, the shards and the permits of each "
                  "proof, the serving runs; part A: the executor runs), and the records of M7, M9 and M10")
        else:
            print(f"measured inputs: {shown} (each machine's log, proofs.txt, the shards and the permits of each proof, "
                  "the serving runs), research/runs/M12-exit-test.md (the executor runs of its part A and the proofs of "
                  "its machine), and the records of M7, M9 and M10")
        if machines == [None]:
            print_all(runs, part_a, old)
            print_whole(path)
            print_control(runs, part_a, old, old_proofs)
            print_server(runs)
            print_batch(runs, part_a, old)
            print_full(runs, part_a, old, old_proofs, stage2.old_shards(), serving_text)
            return
        # A record of further machines: each by its heading, beside the machine of the exit test.
        exit_runs = [] if os.path.samefile(path, stage2.DEFAULT_RECORD) else parse(stage2.DEFAULT_RECORD)[0]
        exit_runs = [r for r in exit_runs if r["machine"] is None]
        for machine in machines:
            mine = [r for r in runs if r["machine"] == machine]
            print(f"== machine {machine} of this record")
            print_all(mine, part_a, old)
            print_whole(path, machine)
            print_machine(mine, old_proofs, exit_runs)
            if any(role(r) == "full" for r in mine):
                print_full(mine, part_a, old, old_proofs, stage2.old_shards(), serving_by_machine.get(machine, {}),
                           exit_runs)
    finally:
        sys.path.remove(HERE)
