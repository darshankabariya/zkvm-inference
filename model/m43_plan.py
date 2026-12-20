#!/usr/bin/env python3
"""Milestone M43, before its rental: what R's copy made once a session (A) and SP1's proof of a request made beside the
next request's tensor proof (B) would give Llama 3.1 8B's and GPT-2 124M's sessions on one H200, and where SP1's step
spends its gas (C), from the records.

It reads research/runs/M43-h200.md, the laptop's part of milestone M43's record:
  - the copy of R on the laptop (section 1, the lines R_COPY_TIMED of crates/tensor-card/tests/rcopy.rs's timing test,
    measured on the laptop, Llama 3.2 1B);
  - the census of Llama 3.1 8B's request of 512 + 512 tokens with SP1's server beside (section 2, the lines form_* of
    `tensor model-memory-form` with CARD_SP1=overlap, derived from the statement);
  - SP1's executor on milestone M42's proofs of Llama 3.1 8B, of 512 + 512 and 16 + 16 tokens (section 3, the lines
    model_guest of `tensor model-guest`, measured on the laptop);
  - milestone M42's sessions on one H200 (the section "Milestone M42's sessions this plan reads", measured on that
    machine, 19 Dec 2026: Llama 3.1 8B under CARD_SP1=after and GPT-2 124M under beside, every block held), with the
    card's mean use and the processes' highest memory in each proof, which this script derived from the run's samples
    (`--samples`, below);
and research/runs/M37-general.md for GPT-2 124M's guest at 512 + 512 tokens (measured, milestone M37), and
research/runs/M38-h200.md, through model/m38_h200.py, for the blocks GPT-2 124M's engine made again with 2 blocks held
and what they cost (measured on another H200, milestone M38).

Grades (README.md): the records' times, counts and samples are measured (on the laptop or on an H200, as each says);
the census's bytes derived from the statement; every sum, ratio, mean and fit here derived; the times of A and B, the
setting's makings and SP1's step for other sizes projected, on the assumptions named (ASSUMED below), each with its
low and its high. The serving time of a reply of Llama 3.1 8B, 512 / 11,876 GPU-seconds (docs/01-baseline.md), is the
benchmark's: asserted. No figure here was measured with A or B on a card. Llama 3.1 8B and Llama 3.2 1B are Meta's
models, released under Meta's Llama 3.1 and Llama 3.2 Community License Agreements; whoever runs scripts/m30-setup.sh
is bound by them. No security claim.

Run: python3 -I model/m43_plan.py [RECORD]
     python3 -I model/m43_plan.py --samples SAMPLES SESSION NAME   (the lines USE and PEAK of one session, from the
     samples of a rented run: SAMPLES as scripts/m40-peaks.py reads them, SESSION the output of `tensor card-session`)
"""
import importlib.util
import os
import re
import statistics
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RUNS = os.path.join(ROOT, "research", "runs")
RECORD = os.path.join(RUNS, "M43-h200.md")
M37 = os.path.join(RUNS, "M37-general.md")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


# Each assumption: (taken, low, high).
ASSUMED = {
    # R's copy packed by the H200 machine's 15 CPUs against the laptop's 14, a second an entry.
    "pack_cpu": (1.0, 0.7, 2.0),
    # R's copy sent from the host's memory to the card, GB a second (pageable memory, one call a piece).
    "send_GBps": (12.0, 6.0, 25.0),
    # A making again of one of Llama 3.1 8B's blocks on the card, seconds: M42's run gave its blocks' first making
    # 0.050 to 0.054 s; GPT-2 124M's made again cost less than its first (M38, derived below).
    "making_s": (0.052, 0.030, 0.100),
    # How often Llama 3.1 8B's passes read a block that goes, against GPT-2 124M's (M38's makings a block).
    "makings_factor": (1.0, 0.9, 1.3),
    # The rental (section 5): Llama 3.1 8B's two files downloaded by the machine, MB a second.
    "download_MBps": (50.0, 20.0, 150.0),
    # The rental: the machine's checks, the bundle sent and the script started, after SSH is ready, s (M42's took 234 s
    # with a route test and a bundle of 1.38 GB, neither in M43's run).
    "start_s": (60.0, 30.0, 120.0),
    # The rental: request 0's SP1 proof verified again on the machine, s (SP1's client and key set up first).
    "verify_s": (20.0, 10.0, 40.0),
}
SERVED_RATE = 11876          # tokens a GPU-second, the benchmark's serving of Llama 3.1 8B (docs/01-baseline.md), asserted
GOAL = 4000                  # the multiple the brief names
LINE = 132_120_576_000       # the line of M38's census, a tenth below an assumed 146.8 GB (research/runs/M38-census.md)
MIB = 1 << 20
REQUESTS = 5
STAGES = ["read", "claim", "lookup arguments", "zero-checks", "products", "batching", "opening of the request",
          "opening of R"]


def refuse(where, why):
    sys.exit(f"m43_plan: {where}: {why}")


def words(line):
    return dict(re.findall(r'(\w+)=("[^"]*"|\S+)', line))


def section(text, heading):
    """The lines of the code blocks under the heading `heading` (to the next heading of the same or a higher level)."""
    level = heading.split(" ", 1)[0]
    at = text.find("\n" + heading + "\n")
    if at < 0:
        refuse(RECORD, f"no heading {heading!r}")
    rest = text[at + len(heading) + 2:]
    stop = re.search(r"(?m)^#{1,%d} " % len(level), rest)
    body = rest[: stop.start()] if stop else rest
    out, inside = [], False
    for line in body.splitlines():
        if line.startswith("```"):
            inside = not inside
        elif inside:
            out.append(line)
    return out


def rows(lines, kind):
    head = f"RESULT {kind} "
    return [words(l) for l in lines if l.startswith(head)]


def low_high(f):
    """f(the assumptions at their taken values), f at the values that make it least and most."""
    keys = list(ASSUMED)
    taken = f({k: ASSUMED[k][0] for k in keys})
    values = []
    for mask in range(1 << len(keys)):
        values.append(f({k: ASSUMED[k][1 + ((mask >> i) & 1)] for i, k in enumerate(keys)}))
    return taken, min(values), max(values)


# ---------------------------------------------------------------------------------------------------- the samples


def samples_cmd(samples, session, name):
    """The card's mean use in each of a session's proofs and the processes' highest memory in the session (derived from
    the samples, measured)."""
    req = rows(open(session, encoding="utf-8").read().splitlines(), "card_session_request")
    if len(req) != REQUESTS:
        refuse(session, f"{len(req)} requests, not {REQUESTS}")
    s = []
    for line in open(samples, encoding="utf-8"):
        if line.startswith("#"):
            continue
        p = line.rstrip("\n").split(",", 3)
        try:
            unix, use = float(p[0]), float(p[1])
        except (ValueError, IndexError):
            continue
        procs = {}
        for trip in (p[3].split(";") if len(p) > 3 and p[3] else []):
            f = trip.split(",")
            if len(f) == 3 and f[2].isdigit():
                procs[f[1].rsplit("/", 1)[-1]] = max(procs.get(f[1].rsplit("/", 1)[-1], 0), int(f[2]))
        s.append((unix, use, procs))
    lo, hi = float(req[0]["tensor_from_unix"]), max(float(r["sp1_to_unix"]) for r in req)
    for r in req:
        for phase in ("tensor", "sp1"):
            a, b = float(r[f"{phase}_from_unix"]), float(r[f"{phase}_to_unix"])
            use = [u for (t, u, _) in s if a <= t <= b]
            if not use:
                refuse(samples, f"{name}: no sample inside request {r['index']}'s {phase} proof")
            print(f"USE session={name} index={r['index']} phase={phase} samples={len(use)} mean_use={statistics.mean(use):.1f}")
    inside = [procs for (t, _, procs) in s if lo <= t <= hi]
    peak = {k: max(p.get(k, 0) for p in inside) for k in ("tensor", "sp1-gpu-server")}
    print(f"PEAK session={name} samples={len(inside)} tensor_MiB={peak['tensor']} sp1_server_MiB={peak['sp1-gpu-server']}")


# ---------------------------------------------------------------------------------------------------- the record


def m42_session(lines, name, order, setting="all"):
    """One of M42's sessions: its lines hold together, and its figures (measured)."""
    setup, whole, req = rows(lines, "card_session_setup"), rows(lines, "card_session"), rows(lines, "card_session_request")
    sp1 = rows(lines, "card_sp1_prove")
    inputs = [float(w["seconds"]) for w in rows(lines, "card_host") if w["part"] == '"witness: inputs to the card"']
    if not (len(setup) == len(whole) == 1 and len(req) == len(sp1) == len(inputs) == REQUESTS):
        refuse(RECORD, f"{name}: not one session of {REQUESTS} requests with their lines")
    if (whole[0]["sp1"], setup[0]["card_memory"], setup[0]["backend"]) != (order, setting, "cuda"):
        refuse(RECORD, f"{name}: not {order}, {setting} and cuda")
    if [int(r["index"]) for r in req] != list(range(REQUESTS)):
        refuse(RECORD, f"{name}: the requests are not 0 to {REQUESTS - 1}")
    if any(w["public_values_equal_claim_C_description"] != "yes" for w in sp1):
        refuse(RECORD, f"{name}: an SP1 proof whose public values are not the claim")
    seconds, setup_s = float(whole[0]["seconds"]), float(setup[0]["setup_s"])
    if abs(setup_s + sum(float(r["seconds"]) for r in req) - seconds) > 0.01 * seconds:
        refuse(RECORD, f"{name}: the set-up and the requests do not sum to the session")
    return {"seconds": seconds, "setup": setup_s, "tensor": [float(r["tensor_s"]) for r in req],
            "sp1": [float(r["sp1_s"]) for r in req], "prove": [float(w["prove_s"]) for w in sp1],
            "reply": [float(r["seconds"]) for r in req], "inputs": inputs}


def guest(lines, t):
    """The guest's eight stops on one proof (measured): {stage: (cycles, gas)} cumulative, and the syscalls."""
    got = [w for w in rows(lines, "model_guest") if w.get("T") == str(t) and "stop" in w]
    if [int(w["stop"]) for w in got] != list(range(8)) or any(w["exit"] != "0" for w in got):
        refuse(RECORD, f"the guest at T={t}: not the eight stops, each with exit code 0")
    if [w["stage"].strip('"') for w in got] != STAGES:
        refuse(RECORD, f"the guest at T={t}: the stages are not {STAGES}")
    return [(int(w["cycles"]), int(w["gas"]), int(w["sha_compress"]), int(w["poseidon2"])) for w in got]


def census(lines):
    """The census of Llama 3.1 8B with SP1's server beside: {setting: (peak bytes, session peak, going blocks)}."""
    out = {}
    cen, peak, ses, order = (rows(lines, k) for k in ("form_census", "form_peak", "form_session", "form_order"))
    if not (len(cen) == len(peak) == len(ses) == len(order)) or not cen:
        refuse(RECORD, "the census: each setting's four lines")
    for c, p, s, o in zip(cen, peak, ses, order):
        setting = c["setting"]
        if not (p["setting"] == s["setting"] == o["setting"] == setting) or o["sp1"] != "overlap":
            refuse(RECORD, f"the census at {setting}: its lines are not of one setting under overlap")
        if (c["T"], c["R"], c["piece"], c["witness"], c["trees"]) != ("1024", "512", "28", "card", "card"):
            refuse(RECORD, f"the census at {setting}: not 512 + 512 tokens at a piece of 2^28 with the card's witness and trees")
        out[setting] = {"peak": int(p["bytes"]), "session": int(s["session_peak_bytes"]),
                        "moves": s["peak_moves"], "going": int(c["going_blocks"]), "blocks": int(c["blocks"]),
                        "r_copy": int(c["r_copy_bytes"]), "beside": int(o["engine_beside_sp1_bytes"]),
                        "columns": int(c["request_columns"]), "between": int(s["between_requests_bytes"])}
    return out


def main(argv):
    if argv[:1] == ["--samples"]:
        if len(argv) != 4:
            refuse("usage", "--samples SAMPLES SESSION NAME")
        samples_cmd(*argv[1:])
        return
    path = argv[0] if argv else RECORD
    text = open(path, encoding="utf-8").read()
    m38 = load("m38_h200")
    t38 = m38.read(m38.RECORD)
    s38 = {w: m38.session(m38.RECORD, t38, w) for w in ("all", "n")}

    b8 = m42_session(section(text, "### Llama 3.1 8B, CARD_SP1=after, every block held"), "Llama 3.1 8B", "after")
    g2 = m42_session(section(text, "### GPT-2 124M, CARD_SP1=beside, every block held"), "GPT-2 124M", "beside")
    small = rows(section(text, "### SP1's proof of Llama 3.1 8B's request of 16 + 16 tokens"), "card_sp1_prove")
    use_lines = [l for l in section(text, "### The card's use in each proof") if l.startswith(("USE ", "PEAK "))]
    use = {}
    for l in use_lines:
        if l.startswith("USE "):
            w = words(l)
            use.setdefault((w["session"], w["phase"]), []).append(float(w["mean_use"]))
    peak = {words(l)["session"]: words(l) for l in use_lines if l.startswith("PEAK ")}
    if sorted(use) != [("gpt2", "sp1"), ("gpt2", "tensor"), ("llama3-8b", "sp1"), ("llama3-8b", "tensor")] \
            or any(len(v) != REQUESTS for v in use.values()) or sorted(peak) != ["gpt2", "llama3-8b"]:
        refuse(path, "the card's use: five proofs of each kind in both sessions, and each session's PEAK")
    timed = {words(l).get("way"): words(l) for l in section(text, "### The copy of R on the laptop")
             if l.startswith("R_COPY_TIMED llama3-1b way=")}
    if sorted(timed) != ["m38", "m43"]:
        refuse(path, "the copy of R on the laptop: the two ways' lines")
    cs = census(section(text, "### The census of Llama 3.1 8B with SP1's server beside"))
    held = rows(section(text, "### What a session holds between two requests"), "form_session")
    if len(held) != 6 or any(w["session_peak_bytes"] != p["bytes"] for w, p in
                             zip(held, rows(section(text, "### What a session holds between two requests"), "form_peak"))):
        refuse(path, "what a session holds: six settings, each session's peak the request's")
    g8 = guest(section(text, "### SP1's executor on M42's proofs of Llama 3.1 8B"), 1024)
    g8s = guest(section(text, "### SP1's executor on M42's proofs of Llama 3.1 8B"), 32)
    g37 = guest(open(M37, encoding="utf-8").read().splitlines(), 1024)
    if len(small) != 1:
        refuse(path, "SP1's proof of the request of 16 + 16 tokens: one line")

    b = 512 / SERVED_RATE
    print("== milestone M43, before its rental: R's copy once a session (A), SP1 beside the next tensor proof (B), SP1's "
          "cycles (C); Llama 3.1 8B and GPT-2 124M at 512 + 512 tokens on one H200")
    print(f"serving time of a reply of Llama 3.1 8B: 512 / {SERVED_RATE:,} = {b:.5f} GPU-s (asserted, the benchmark's; "
          f"docs/01-baseline.md); {GOAL:,} times it is {GOAL * b:.1f} s")

    # ------------------------------------------------------------------------------------------- A
    print("\n== 1. A: R's copy made once a session")
    sess = b8["seconds"]
    print(f"M42's session of Llama 3.1 8B (after, every block held; measured): {sess:.3f} s, set-up {b8['setup']:.3f} s; "
          f"c {sess / REQUESTS:.3f} s a reply with the set-up divided, {(sess - b8['setup']) / REQUESTS:.3f} s with it marked "
          f"(derived); multiples {sess / REQUESTS / b:,.0f} and {(sess - b8['setup']) / REQUESTS / b:,.0f} (derived)")
    print(f"  a request's tensor proof {min(b8['tensor']):.3f} to {max(b8['tensor']):.3f} s, of which the witness's "
          f"inputs to the card {min(b8['inputs']):.3f} to {max(b8['inputs']):.3f} s (measured), "
          f"{statistics.mean(b8['inputs']) / statistics.mean(b8['tensor']):.3f} of it (derived)")
    entries = cs["all"]["r_copy"]
    per = statistics.mean(b8["inputs"]) / entries * 1e9
    print(f"  R's copy holds {entries:,} int8 entries (the census, derived): {per:.2f} ns an entry the old way on the H200 "
          f"(derived; M38's way: each value made as 8 bytes, sent as 8 bytes, packed by a kernel)")
    m38w, m43w = timed["m38"], timed["m43"]
    n1 = int(m43w["int8_entries"])
    print(f"  on the laptop, Llama 3.2 1B's {n1:,} entries (measured): M38's way {float(m38w['total_s']):.3f} s, M43's "
          f"{float(m43w['total_s']):.3f} s (packed {float(m43w['packed_s']):.3f}, sent {float(m43w['sent_s']):.3f}, side "
          f"table {float(m43w['side_s']):.3f}); {float(m43w['total_s']) / float(m38w['total_s']):.3f} of it (derived)")
    pack_ns = float(m43w["packed_s"]) / n1 * 1e9

    def copy_8b(a):
        return pack_ns * a["pack_cpu"] * entries / 1e9 + entries / (a["send_GBps"] * 1e9)
    c_new = low_high(copy_8b)
    print(f"  the new copy of Llama 3.1 8B's R on the H200: {c_new[0]:.1f} s ({c_new[1]:.1f} to {c_new[2]:.1f}) (projected: "
          f"the laptop's {pack_ns:.3f} ns an entry packed x ASSUMED pack_cpu {ASSUMED['pack_cpu']}, and {entries / 1e9:.2f} GB "
          f"sent at ASSUMED send_GBps {ASSUMED['send_GBps']})")
    inputs, tensor, sp1 = statistics.mean(b8["inputs"]), b8["tensor"], b8["sp1"]
    tens_rest = statistics.mean(tensor) - inputs

    def after_a(a):
        return (sum(tensor) - REQUESTS * inputs + copy_8b(a) + sum(sp1)) / REQUESTS
    aa = low_high(after_a)
    print(f"  A under after: the requests after the first {tens_rest:.1f} s of tensor proof, not {statistics.mean(tensor):.1f}; "
          f"c {aa[0]:.1f} s a reply of a session of five ({aa[1]:.1f} to {aa[2]:.1f}) with the set-up marked, "
          f"{aa[0] + b8['setup'] / REQUESTS:.1f} s with it divided; multiple {aa[0] / b:,.0f} ({aa[1] / b:,.0f} to "
          f"{aa[2] / b:,.0f}) per request of a session of five (projected)")

    def alone_a(a):  # one request proved alone with A: its tensor proof with the copy made, then its SP1 proof
        return tens_rest + copy_8b(a) + statistics.mean(sp1)
    al = low_high(alone_a)
    print(f"  one request proved alone with A: {al[0]:.1f} s ({al[1]:.1f} to {al[2]:.1f}) with the set-up marked, against "
          f"{statistics.mean(tensor) + statistics.mean(sp1):.1f} s for M42's tensor and SP1 proofs (derived); multiple "
          f"{al[0] / b:,.0f} ({al[1] / b:,.0f} to {al[2] / b:,.0f}) of one request proved alone (projected)")
    print(f"  the census by form: a session holds R's copy and side table between two requests, {cs['all']['between'] / 1e9:.2f} GB, "
          f"and from its second request on from the start of the witness; at every setting counted its peak is the "
          f"request's (peak_moves={','.join(sorted(set([v['moves'] for v in cs.values()] + [w['peak_moves'] for w in held])))}; "
          f"also at GPT-2 124M's and Llama 3.2 1B's, every block held and 2; derived)")
    print(f"GPT-2 124M (M42's session, beside, every block held; measured): the witness's inputs to the card "
          f"{min(g2['inputs']):.3f} to {max(g2['inputs']):.3f} s of a tensor proof of {min(g2['tensor']):.3f} to "
          f"{max(g2['tensor']):.3f} s: A takes {statistics.mean(g2['inputs']) * (REQUESTS - 1) / REQUESTS:.2f} s off c at most "
          f"(derived)")

    # ------------------------------------------------------------------------------------------- B: the setting
    print("\n== 2. B: Llama 3.1 8B with SP1's server beside (overlap), the most blocks held under the line")
    sp1_mib = int(peak["llama3-8b"]["sp1_server_MiB"])
    t_mib = int(peak["llama3-8b"]["tensor_MiB"])
    own = t_mib * MIB
    print(f"SP1's server's highest sample in M42's session of Llama 3.1 8B: {sp1_mib:,} MiB ({sp1_mib * MIB / 1e9:.2f} GB); "
          f"the tensor process's {t_mib:,} MiB ({own / 1e9:.2f} GB) (measured); the line {LINE / 1e9:.1f} GB (assumed, M38's census)")
    engine_all = cs["all"]["peak"]
    own_extra = max(0, own - engine_all)
    print(f"  the engine's peak at every block held (the census, derived) {engine_all / 1e9:.2f} GB: the process's own beyond "
          f"it at most {own_extra / 1e9:.2f} GB at its highest sample (derived)")
    fits = {}
    for setting, v in cs.items():
        need = v["beside"] + sp1_mib * MIB
        fits[setting] = (need <= LINE, need + own_extra <= LINE)
        print(f"  {setting:>3}: blocks that go {v['going']:2d}, engine's peak {v['peak'] / 1e9:7.2f} GB, with SP1's server "
              f"{need / 1e9:7.2f} GB ({'under' if fits[setting][0] else 'ABOVE'} the line), with the process's own too "
              f"{(need + own_extra) / 1e9:7.2f} GB ({'under' if fits[setting][1] else 'ABOVE'}) (derived)")
    numbered = sorted((int(k) for k in cs if k.isdigit()), reverse=True)
    best = next((n for n in numbered if fits[str(n)][0]), None)
    best_own = next((n for n in numbered if fits[str(n)][1]), None)
    if best is None or best_own is None:
        refuse(path, "no setting of the census fits under the line")
    print(f"  the most blocks held under the line with SP1's server beside: {best} of {cs['all']['blocks']}; counting the "
          f"process's own as well: {best_own} (derived); taken for the run: {best_own}")
    again_38 = statistics.mean(s38["n"]["again"])
    going_38 = sum(1 for x in s38["n"]["makings"][0] if x > 1)
    per_block = again_38 / going_38
    cost_38 = (s38["n"]["tensor"] - s38["all"]["tensor"]) / again_38
    print(f"  GPT-2 124M with 2 blocks held (M38, measured): {again_38:.0f} makings again for {going_38} blocks that go, "
          f"{per_block:.2f} a block; its tensor proof {s38['n']['tensor'] - s38['all']['tensor']:.3f} s longer than with "
          f"every block held, {cost_38:.4f} s a making (derived, on M38's H200)")
    go = cs[str(best_own)]["going"]

    def makings_s(a):
        return go * per_block * a["makings_factor"] * a["making_s"]
    mk = low_high(makings_s)
    print(f"  Llama 3.1 8B at {best_own}: {go} blocks go, about {go * per_block:.0f} makings a request, {mk[0]:.1f} s "
          f"({mk[1]:.1f} to {mk[2]:.1f}) added to each tensor proof (projected: ASSUMED making_s {ASSUMED['making_s']}, "
          f"makings_factor {ASSUMED['makings_factor']})")

    # ------------------------------------------------------------------------------------------- B: c
    print("\n== 3. A and B on c, five requests of 512 + 512 tokens (projected)")
    u8t, u8s = statistics.mean(use[("llama3-8b", "tensor")]), statistics.mean(use[("llama3-8b", "sp1")])
    u2t, u2s = statistics.mean(use[("gpt2", "tensor")]), statistics.mean(use[("gpt2", "sp1")])
    print(f"the card's mean use in a proof (derived from M42's samples, once a second): Llama 3.1 8B's tensor proofs "
          f"{min(use[('llama3-8b', 'tensor')]):.1f} to {max(use[('llama3-8b', 'tensor')]):.1f} %, its SP1 proofs "
          f"{min(use[('llama3-8b', 'sp1')]):.1f} to {max(use[('llama3-8b', 'sp1')]):.1f} %; GPT-2 124M's "
          f"{min(use[('gpt2', 'tensor')]):.1f} to {max(use[('gpt2', 'tensor')]):.1f} % and "
          f"{min(use[('gpt2', 'sp1')]):.1f} to {max(use[('gpt2', 'sp1')]):.1f} %")
    print("a pair, request k's SP1 proof beside request k + 1's tensor proof, of t and s seconds alone: at least "
          "max(t, s, u_t t + u_s s) (the card's busy time shared with no loss), at most max(t + u_s s, s + u_t t) (each "
          "one's busy time added whole to the other's); without MPS the two processes take the card by turns")

    def overlap(t0, t, s, ut, us, last):
        lo = max(t, s, ut * t + us * s)
        hi = max(t + us * s, s + ut * t)
        return (t0 + (REQUESTS - 1) * lo + last) / REQUESTS, (t0 + (REQUESTS - 1) * hi + last) / REQUESTS

    s8 = statistics.mean(sp1)

    def b8_c(a, which):
        t = tens_rest + makings_s(a)
        lo, hi = overlap(t + copy_8b(a), t, s8, u8t / 100, u8s / 100, s8)
        return lo if which == 0 else hi
    lo8 = low_high(lambda a: b8_c(a, 0))
    hi8 = low_high(lambda a: b8_c(a, 1))
    print(f"Llama 3.1 8B, A and B at {best_own} blocks held: c {lo8[0]:.1f} to {hi8[0]:.1f} s a reply of a session of five "
          f"with the set-up marked ({lo8[1]:.1f} to {hi8[2]:.1f} over the assumptions), {lo8[0] + b8['setup'] / REQUESTS:.1f} "
          f"to {hi8[0] + b8['setup'] / REQUESTS:.1f} s with it divided; multiples {lo8[0] / b:,.0f} to {hi8[0] / b:,.0f} "
          f"({lo8[1] / b:,.0f} to {hi8[2] / b:,.0f}) per request of a session of five (projected); under {GOAL:,} times "
          f"needs {GOAL * b:.1f} s")
    print("  B overlaps two requests' proofs: a request's SP1 proof still starts after its own tensor proof, so one request "
          "proved alone gains nothing from B; its figures are of a session of requests, not of one request proved alone")
    t2, s2 = statistics.mean(g2["tensor"]) - statistics.mean(g2["inputs"]), statistics.mean(g2["sp1"])
    lo2, hi2 = overlap(statistics.mean(g2["tensor"]), t2, s2, u2t / 100, u2s / 100, s2)
    print(f"GPT-2 124M, A and B, every block held: c {lo2:.1f} to {hi2:.1f} s a reply of a session of five with the set-up marked, "
          f"{lo2 + g2['setup'] / REQUESTS:.1f} to {hi2 + g2['setup'] / REQUESTS:.1f} s with it divided, against M42's "
          f"{(g2['seconds'] - g2['setup']) / REQUESTS:.1f} and {g2['seconds'] / REQUESTS:.1f} s under beside (projected; measured)")

    # ------------------------------------------------------------------------------------------- C
    print("\n== 4. C: SP1's cycles and gas, the recorded guest in SP1's executor on the laptop (measured)")
    for name, g in (("Llama 3.1 8B, 512 + 512 tokens, M42's proof of request 0 (piece 2^28)", g8),
                    ("Llama 3.1 8B, 16 + 16 tokens, M42's proof (piece 2^22)", g8s),
                    ("GPT-2 124M, 512 + 512 tokens, M37's record (piece 2^25)", g37)):
        cyc, gas = g[-1][0], g[-1][1]
        parts = []
        for k in range(1, 8):
            dg = g[k][1] - g[k - 1][1]
            parts.append(f"{STAGES[k]} {dg / 1e6:.1f}M ({dg / gas * 100:.1f} %)")
        print(f"{name}: {cyc:,} cycles, {gas:,} gas; SHA-256 blocks {g[-1][2]:,}, Poseidon2 calls {g[-1][3]:,}")
        print("  gas by stage: " + "; ".join(parts))
    sha_open = g8[6][2] - g8[5][2]
    print(f"  Llama 3.1 8B at 512 + 512: the opening of the request hashes {sha_open:,} SHA-256 blocks (its rows, "
          f"{cs['all']['columns']:,} columns of 8 bytes, by SHA-256 at the leaves), {sha_open / max(1, g8s[6][2] - g8s[5][2]):.0f} "
          f"times as many as at 16 + 16; its gas {(g8[6][1] - g8[5][1]) / (g8s[6][1] - g8s[5][1]):.1f} times")
    p_small, p_big = float(small[0]["prove_s"]), statistics.mean(b8["prove"])
    slope = (p_big - p_small) / (g8[-1][1] - g8s[-1][1])
    fixed = p_small - slope * g8s[-1][1]
    print(f"SP1's proof on the H200, alone (M42, measured): {p_small:.3f} s at 16 + 16, {min(b8['prove']):.3f} to "
          f"{max(b8['prove']):.3f} s at 512 + 512; a line through the two: {slope * 1e6:.4f} s a million gas and {fixed:.1f} s "
          f"a proof (derived from two points, so a projection elsewhere)")
    one = fixed + slope * REQUESTS * g8[-1][1]
    print(f"  one SP1 proof of five requests' verifications, if the line held so far beyond its points: {one:.0f} s against "
          f"{REQUESTS * p_big:.0f} s for five, {(REQUESTS * p_big - one) / REQUESTS:.1f} s a reply less (projected, rough); "
          f"it would be another guest program and key, and STANDARD.md reads it as a batch (research/runs/M43-h200.md, "
          f"section 3)")

    # ------------------------------------------------------------------------------------------- the rental
    print("\n== 5. The run on one H200 (scripts/m43-gpu.sh): GPT-2 124M's session and Llama 3.1 8B's, with A and B; "
          "Llama 3.1 8B's with A alone only where that one fails by itself (projected)")
    held = section(text, "## Milestone M42's rental this plan reads")
    rent = {k: int(v) for l in held if l.startswith("RENTAL ") for k, v in words(l).items() if v.isdigit()}
    files = {words(l).get("model"): {k: int(v) for k, v in words(l).items() if k != "model"}
             for l in held if l.startswith("FILES ")}
    need = ("create_to_ssh_s", "setup_s", "build_s", "program_and_trees_s", "copy_and_delete_s")
    if any(k not in rent for k in need) or sorted(files, key=str) != ["gpt2", "llama3-8b"] \
            or any(set(f) != {"weights_bytes", "r_tree_bytes"} for f in files.values()):
        refuse(RECORD, "the section of M42's rental lacks a line RENTAL or FILES")
    bytes2, bytes8 = sum(files["gpt2"].values()), sum(files["llama3-8b"].values())
    # The downloads run beside the build and the checks after it, GPT-2 124M's files first; Llama 3.1 8B's go on beside
    # GPT-2 124M's session too. What they take beyond that the run waits for.
    hidden = rent["build_s"] + rent["program_and_trees_s"]

    def gpt2_s(a, c2):
        return g2["setup"] + REQUESTS * c2 + a["verify_s"]

    def parts(a, c, c2):
        rate = a["download_MBps"] * 1e6
        wait2 = max(0.0, bytes2 / rate - hidden)
        wait8 = max(0.0, (bytes2 + bytes8) / rate - hidden - wait2 - gpt2_s(a, c2))
        return [("the machine made and ready for SSH (M42's)", rent["create_to_ssh_s"]),
                ("checks, the bundle, the start", a["start_s"]),
                ("Rust, protoc, SP1's GPU server (M42's)", rent["setup_s"]),
                ("the build (M42's)", rent["build_s"]),
                ("the program and SP1's permutation on the card (M42's)", rent["program_and_trees_s"]),
                ("waiting for GPT-2 124M's two files", wait2),
                ("GPT-2 124M's session's set-up (M42's)", g2["setup"]),
                ("its five replies at c", REQUESTS * c2),
                ("its request 0's SP1 proof verified again", a["verify_s"]),
                ("waiting for Llama 3.1 8B's two files", wait8),
                ("Llama 3.1 8B's session's set-up (M42's)", b8["setup"]),
                ("its five replies at c", REQUESTS * c),
                ("its request 0's SP1 proof verified again", a["verify_s"]),
                ("results copied, the machine deleted (M42's)", rent["copy_and_delete_s"])]

    def gpu_h(a, which):
        return sum(s for _, s in parts(a, b8_c(a, which), lo2 if which == 0 else hi2)) / 3600
    taken = {k: ASSUMED[k][0] for k in ASSUMED}
    fast = parts(taken, lo8[0], lo2)
    print(f"the four files, {bytes2 + bytes8:,} bytes (GPT-2 124M's {bytes2:,}, first), downloaded beside the build and "
          f"GPT-2 124M's session: hidden at {(bytes2 + bytes8) / (hidden + gpt2_s(taken, lo2)) / 1e6:.1f} MB/s or more "
          f"(derived); ASSUMED download_MBps {ASSUMED['download_MBps']}")
    print("  at the fast end, the assumptions as taken: " + "; ".join(f"{n} {s:.0f} s" for n, s in fast))
    g_lo, g_hi = low_high(lambda a: gpu_h(a, 0)), low_high(lambda a: gpu_h(a, 1))
    print(f"  billed: {sum(s for _, s in fast) / 60:.1f} to {g_hi[0] * 60:.1f} min, {g_lo[0]:.2f} to {g_hi[0]:.2f} GPU-hours "
          f"({g_lo[1]:.2f} to {g_hi[2]:.2f} over the assumptions) (projected); the watchdog deletes the machine at 1.5")
    fb = b8["setup"] + REQUESTS * aa[0]
    print(f"  where Llama 3.1 8B's session with A and B fails by itself (the card's memory, say), its session with A alone "
          f"follows, every block held, SP1 after the tensor proofs: {fb / 60:.1f} min more (its set-up, M42's, and five "
          f"replies at A's c); billed at most {sum(s for _, s in fast) / 60 + fb / 60:.1f} to {g_hi[0] * 60 + fb / 60:.1f} "
          f"min, {g_lo[0] + fb / 3600:.2f} to {g_hi[0] + fb / 3600:.2f} GPU-hours (projected)")
    print(f"RUN8B setting={best_own} blocks_going={go} sp1_server_bytes={sp1_mib * MIB} own_bytes={own_extra} "
          f"line_bytes={LINE}")


if __name__ == "__main__":
    main(sys.argv[1:])
