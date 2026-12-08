#!/usr/bin/env python3
"""Milestone M17 (roadmap item 14; docs/07-stage4-build-b.md, section 12): one block of GPT-2 124M with build B.
The figures of its record (research/runs/M17-block.md), derived from the RESULT lines of the exit test
(scripts/m17-exit-test.sh) that the record holds, or of a log of that script.

Run: python3 -I model/m17_block.py [RECORD]

What it checks and derives, in this order:

1. The run: the machine; the slice's guest program, which must be the one M15's record after Q35 has (the block's
   crates are new, and the slice's guest did not change); the block's guest program.
2. The block laid out at each number of positions (counted by `tensor block-sizes`).
3. At each size: the witness's outputs equal to crates/model's, and the proof accepted natively for the R that
   `tensor block-root` computes from the weights file; the prover's time by phase and its peak memory; the
   machine's swap-outs over the run (measured). A run of the exit test with a swap-out fails here. A run outside
   the exit test, at 256 positions, at which the machine swapped, is read from the record's section after the
   transcript if it is there, and set apart.
4. The guest: exit code 0 at every stage; the public values, the eight sizes, R and the request's root C, equal to
   those of the proof; its prover gas by stage, and in all with the input rows SP1's report leaves out (derived,
   as model/m15_slice.py adds them).
5. The zero-checks (Q36): one a domain, the domain's relations joined by the powers of one challenge. Their gas,
   measured, beside section 4's price: the rounds section 4 counts for one block at that number of positions
   (model/stage4_b.py, gpt2_domains, the domains of kind "block"), each priced at a round of degree 6 with M15's
   units after Q35 (model/stage4_b.py, round_cost; model/item14_plan.py, current). Beside it, the rounds this build
   makes, each at its domain's degree with the same units (degrees M15 did not measure are on model/stage4_b.py's
   straight line, projected), and what is left of the measured gas: the values at the point read and taken into
   the transcript, and the relations evaluated there, which section 4's price leaves out (derived, by difference).
6. The tamper cases: each refused natively and in the guest with exit code 1, no public values, and its file and
   message word for word.
7. What the zero-checks' measured gas would mean for a full request (projected): the zero-checks' item of GPT-2
   124M's full request as model/stage4_b.py derives it again (one tree a lookup argument, pieces of 2^28, as
   model/item14_plan.py takes the cards'), and the verifier's gas in all if that item cost what the block's did over
   section 4's price at the largest size measured. An assumption, not applied to the note's figures: the ratio falls
   as the positions grow (the rest is about the same a domain at both sizes, the rounds grow with them), and
   milestone M19 measures a full request's.

Grades: the times, the memory, the swap-outs and the gas are measured; the sums, the shares and the prices are
derived; a price at a degree M15 did not measure is projected. No security claim: a refused tamper case shows that
this change was refused, and nothing about changes that were not tried. The CPU prover's times predict no GPU, and
nothing here compares the speed of two provers. Only GPT-2 124M (the maintainer's decision of 8 Dec 2026).
"""
import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M17-block.md")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


P = load("item14_plan")
B, M15, V = P.B, P.M15, P.V

SIZES = (16, 128)                 # positions of the exit test's two runs
OVER = 256                        # the run outside the exit test, at which the machine swapped
STAGES = ("read", "claim", "lookup argument", "zero-checks", "products", "batching", "opening of the request",
          "opening of R")
CASES = 28                        # crates/tensor/full-prove/src/tamper.rs, as crates/tensor-host/tests/block.rs holds it
DOMAINS = 18                      # crates/tensor/full/src/block.rs, dom::COUNT
PARAMS = 8                        # the sizes the guest commits first: d, heads, log2 of a head, d_mlp, EXP's entries,
                                  # log2 of GELU's, log2 of positions, log2 of the exceptions' rows
GPT2 = (768, 12, 6, 3072)         # n_embd, n_head, log2 of a head's size, d_mlp
MACHINE = ("sysctl -n machdep.cpu.brand_string", "sysctl -n hw.ncpu", "sysctl -n hw.memsize", "sw_vers -productVersion",
           "sysctl -n vm.pagesize", "uname -srm", "nproc")

RE_PAIR = re.compile(r'(\w+)=("[^"]*"|\S+)')
RE_USAGE = re.compile(r"^\s*(\d+)\s+(maximum resident set size|peak memory footprint|swaps)$")
RE_REAL = re.compile(r"^\s*([\d.]+) real\s")
RE_PROVE = re.compile(r"tensor block-prove \S+ \S+ \d+ (\d+) \S+")
RE_VM = re.compile(r"^Swapouts:\s+(\d+)\.$")       # `vm_stat`'s line, read by hand around the run at 256 positions


def fields(line):
    return {k: (v[1:-1] if v.startswith('"') else v) for k, v in RE_PAIR.findall(line)}


def put(d, key, value, path):
    if key in d:
        sys.exit(f"{path}: two RESULT lines for {key}")
    d[key] = value


def parse(path):
    """Every RESULT line of the record or a log, by kind, with each prover run's memory and the swap-outs."""
    rec = {"machine": {}, "program": [], "block_program": [], "layout": {}, "root": [], "domain": {}, "phase": {},
           "prove": {}, "sizes": {}, "claim": {}, "guest": {}, "public": {}, "tamper": [], "tamper_total": None,
           "rusage": {}, "swap": {}}
    proving, machine_cmd, guest_t = None, None, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("$ "):
                m = RE_PROVE.search(line)
                proving = 1 << int(m.group(1)) if m else None
                machine_cmd = line[2:].strip()
                continue
            if machine_cmd in MACHINE:
                rec["machine"].setdefault(machine_cmd, line.strip())
                machine_cmd = None
                continue
            if proving is not None:
                m = RE_VM.match(line)
                if m:
                    put(rec["swap"], (proving, "after" if (proving, "before") in rec["swap"] else "before"),
                        int(m.group(1)), path)
                    continue
                m = RE_USAGE.match(line)
                if m:
                    rec["rusage"].setdefault(proving, {})[m.group(2)] = int(m.group(1))
                    continue
                m = RE_REAL.match(line)
                if m:
                    rec["rusage"].setdefault(proving, {})["real"] = float(m.group(1))
                    continue
            if not line.startswith("RESULT "):
                continue
            kind, f_ = line.split()[1], fields(line)
            if kind == "program":
                rec["program"].append((int(f_["bytes"]), f_["sha256"], f_["vkey"]))
            elif kind == "block_program":
                rec["block_program"].append((int(f_["bytes"]), f_["sha256"], f_["vkey"]))
            elif kind == "block_layout":
                put(rec["layout"], int(f_["T"]), {k: int(v) for k, v in f_.items()}, path)
            elif kind == "block_root":
                rec["root"].append(f_)
            elif kind == "domain":
                put(rec["domain"], (int(f_["T"]), int(f_["index"])), f_, path)
            elif kind == "phase":
                put(rec["phase"], (int(f_["T"]), f_["phase"]), float(f_["seconds"]), path)
            elif kind == "block_prove":
                put(rec["prove"], int(f_["T"]), f_, path)
            elif kind == "block_sizes":
                put(rec["sizes"], int(f_["T"]), f_, path)
            elif kind == "block_claim":
                put(rec["claim"], int(f_["T"]), f_, path)
            elif kind == "block_guest" and "public_values" in f_:
                rec["public"][guest_t] = f_
            elif kind == "block_guest":
                guest_t = int(f_["T"])
                rec["guest"].setdefault(guest_t, []).append(f_)
            elif kind == "block_tamper" and "made" in f_:
                rec["tamper_total"] = (int(f_["made"]), int(f_["refused"]))
            elif kind == "block_tamper":
                rec["tamper"].append(f_)
            elif kind == "swapouts":
                put(rec["swap"], (int(f_["T"]), f_["when"]), int(f_["pages"]), path)
    return rec


def swapped(rec, t):
    """Bytes the machine swapped out over the run at `t` positions (measured: its swap-outs, times a page)."""
    pages = rec["swap"][t, "after"] - rec["swap"][t, "before"]
    return pages * int(rec["machine"]["sysctl -n vm.pagesize"])


def check(rec, path):
    """Exits naming what does not hold."""
    fail = lambda why: sys.exit(f"{path}: {why}")
    if not rec["program"] or not rec["block_program"]:
        fail("no line of the guest programs")
    q35 = M15.parse(M15.Q35_RECORD)["program"][-1]
    if rec["program"][-1] != q35:
        fail(f"the slice's guest program is not the one of {os.path.relpath(M15.Q35_RECORD, ROOT)}: {rec['program'][-1]}")
    roots = {r["R"] for r in rec["root"] if r["block"] == "0"}
    if len(roots) != 1:
        fail(f"block 0's R: {sorted(roots)}")
    (r_hex,) = roots
    for t in SIZES:
        for what in ("prove", "sizes", "claim", "guest", "public", "rusage"):
            if t not in rec[what]:
                fail(f"no {what} at {t} positions")
        c = rec["claim"][t]
        if c["accepted"] != "yes" or c["outputs_equal_crates_model"] != "yes" or c["R"] != r_hex:
            fail(f"at {t} positions the proof is not accepted, its outputs not crates/model's, or its R not block 0's")
        if (t, "before") not in rec["swap"] or (t, "after") not in rec["swap"]:
            fail(f"no swap-outs read around the run at {t} positions")
        if swapped(rec, t) != 0 or rec["rusage"][t].get("swaps", 0) != 0:
            fail(f"the machine swapped during the run at {t} positions")
        stages = rec["guest"][t]
        if [g["stage"] for g in stages] != list(STAGES) or any(g["exit"] != "0" for g in stages):
            fail(f"the guest at {t} positions: not every stage ran with exit code 0")
        if any(int(g["public_values_bytes"]) != 0 for g in stages[:-1]):
            fail(f"the guest at {t} positions committed values before its last stage")
        params, r, cc = public(rec["public"][t]["public_values"])
        if params[:4] != GPT2 or 1 << params[6] != t or r != r_hex or cc != c["C"] or params[7] != int(rec["sizes"][t]["log_e"]):
            fail(f"the guest's public values at {t} positions are not the proof's sizes, R and C")
        if len([k for k in rec["domain"] if k[0] == t]) != DOMAINS:
            fail(f"not {DOMAINS} domains at {t} positions")
    made, refused = rec["tamper_total"] or (0, 0)
    if (made, refused) != (CASES, CASES) or len(rec["tamper"]) != CASES:
        fail(f"tamper cases: {made} made, {refused} refused, {len(rec['tamper'])} lines; {CASES} expected")
    for c in rec["tamper"]:
        if c["refused"] != "yes" or c["exit"] != "1" or c["public_values_bytes"] != "0" \
                or c["message"] != c["expected"] or c["native"] != c["expected"]:
            fail(f"tamper case {c['case']} ({c['name']}) is not refused as it should be")
    return r_hex


def public(hex_):
    """(the eight sizes, R, C) of the guest's public values."""
    b = bytes.fromhex(hex_)
    if len(b) != 8 * PARAMS + 64:
        sys.exit(f"public values of {len(b)} bytes")
    params = tuple(int.from_bytes(b[8 * k:8 * k + 8], "little") for k in range(PARAMS))
    return params, b[8 * PARAMS:8 * PARAMS + 32].hex(), b[8 * PARAMS + 32:].hex()


def omitted(nbytes):
    """Prover gas of the input rows SP1's report leaves out, for a proof of `nbytes` bytes (derived)."""
    return nbytes * V.omitted_per_byte()


def guest_total(rec, t):
    stages = rec["guest"][t]
    return stages[-1]["gas"], int(stages[-1]["gas"]) + omitted(int(rec["prove"][t]["proof_bytes"]))


def section4_rounds(t):
    """[(domain, count a block, log2 of its padded size)] of one block at `t` positions, as section 4 counts its
    zero-checks (model/stage4_b.py, gpt2_domains; the prompt and reply split does not matter to a block)."""
    L = B.M1.L
    return [(d["name"], d["count"] // L, V.log2_ceil(d["padded"])) for d in B.gpt2_domains(t - 1, 1)
            if d["kind"] == "block"]


def zero_checks(rec, t, u15):
    """The zero-checks at `t` positions: measured, section 4's price, this build's rounds priced, the rest."""
    measured = int(next(g for g in rec["guest"][t] if g["stage"] == "zero-checks")["gas_of_stage"])
    unit6 = B.round_cost(u15, B.CHOICE, B.ZERO_DEGREE)
    s4 = sum(n * h for _, n, h in section4_rounds(t))
    doms = [rec["domain"][t, k] for k in range(DOMAINS)]
    mine = sum(int(d["log_n"]) for d in doms)
    at_degree = sum(int(d["log_n"]) * B.round_cost(u15, B.CHOICE, int(d["degree"])) for d in doms)
    measured_degrees = sorted({d for (kind, field, d, *_rest) in
                               [k for k in u15 if isinstance(k, tuple) and k[0] == "round" and len(k) == 4]
                               if field == B.CHOICE})
    projected = sorted({int(d["degree"]) for d in doms} - set(measured_degrees))
    return {"measured": measured, "unit6": unit6, "s4_rounds": s4, "s4_price": s4 * unit6, "rounds": mine,
            "at_6": mine * unit6, "at_degree": at_degree, "rest": measured - at_degree, "doms": doms,
            "projected": projected}


def main(argv):
    path = argv[0] if argv else DEFAULT_RECORD
    rec = parse(path)
    r_hex = check(rec, path)
    _, _, u15 = P.current()

    m = rec["machine"]
    mem = int(m["sysctl -n hw.memsize"])
    print(f"== 1. the run (measured): {m['sysctl -n machdep.cpu.brand_string']}, {m['sysctl -n hw.ncpu']} CPUs, "
          f"{mem / 2**30:.0f} GB of memory (`hw.memsize` {mem:,d} bytes); macOS {m['sw_vers -productVersion']}")
    size, sha, vkey = rec["program"][-1]
    print(f"   the slice's guest program: {size:,d} bytes, SHA-256 {sha[:16]}..., key {vkey[:18]}...: the program of "
          f"{os.path.relpath(M15.Q35_RECORD, ROOT)}, unchanged")
    size, sha, vkey = rec["block_program"][-1]
    print(f"   the block's guest program (crates/tensor-full-guest): {size:,d} bytes, SHA-256 {sha}, key {vkey}")
    print(f"   R of block 0: {r_hex}")

    print("== 2. the block laid out (derived by `tensor block-sizes`: elements used, and log2 of the padded size)")
    for t, l in sorted(rec["layout"].items()):
        print(f"   {t:>5,d} positions: the request {l['request_used']:>11,d} (2^{l['request_log_n']}, "
              f"{l['request_columns']} column(s) of 2^24); the tree of the lookup argument {l['tree_leaves_used']:>11,d} "
              f"leaves (2^{l['tree_log_n']}); R {l['r_used']:,d} (2^{l['r_log_n']})")

    print("== 3. the CPU prover (measured, on the machine above; it predicts no GPU)")
    for t in SIZES + ((OVER,) if OVER in rec["prove"] else ()):
        p, ru, s = rec["prove"][t], rec["rusage"].get(t, {}), rec["sizes"][t]
        apart = " (outside the exit test, the record's section after the transcript)" if t not in SIZES else ""
        print(f"   {t:,d} positions{apart}: the witness {float(p['witness_s']):.2f} s after crates/model's forward pass "
              f"({float(p['forward_s']):.2f} s); the proof {float(p['proof_s']):.2f} s; R committed once a block in "
              f"{float(p['commit_R_s']):.2f} s; {p['threads']} threads; the proof {int(p['proof_bytes']):,d} bytes, "
              f"verified natively in {float(p['verify_native_s']):.3f} s")
        print(f"      peak memory: {ru.get('maximum resident set size', 0) / 1e9:.2f} GB resident and "
              f"{ru.get('peak memory footprint', 0) / 1e9:.2f} GB of footprint (/usr/bin/time -l); the machine's "
              f"swap-outs over the run: {swapped(rec, t) / 1e9:.2f} GB")
        print("      " + "; ".join(f"{ph} {sec:.3f} s" for (tt, ph), sec in rec["phase"].items() if tt == t))
        print(f"      {s['domains']} domains, {s['products']} products; exceptions: {s['exceptions']} "
              f"(2^{s['log_e']} rows); rows of the tables used: ranges {int(s['rows_used_range']):,d}, GELU "
              f"{int(s['rows_used_gelu']):,d}, the small table {s['rows_used_small']}, EXP {int(s['rows_used_exp']):,d}")

    print("== 4. the verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)")
    for t in SIZES:
        g = rec["guest"][t]
        reported, total = guest_total(rec, t)
        print(f"   {t:,d} positions: " + "; ".join(f"{x['stage']} {int(x['gas_of_stage']):,d}" for x in g)
              + f"; in all {int(reported):,d} PGU reported, {int(g[-1]['cycles']):,d} cycles, "
              f"{int(g[-1]['poseidon2']):,d} calls of Poseidon2")
        print(f"      with the input rows SP1's report leaves out ({int(rec['prove'][t]['proof_bytes']):,d} bytes at "
              f"{V.omitted_per_byte():.3f} PGU a byte, derived): {total:,.0f} PGU = {V.sci(total)}; the openings "
              f"{(int(g[6]['gas_of_stage']) + int(g[7]['gas_of_stage'])) / total:.0%} of it")
        print(f"      public values: the eight sizes, R and C of the proof ({8 * PARAMS + 64} bytes)")

    print("== 5. the zero-checks, one a domain (Q36): measured beside section 4's price")
    print(f"   section 4's price of a round: degree {B.ZERO_DEGREE}, M15's unit after Q35 (measured), "
          f"{B.round_cost(u15, B.CHOICE, B.ZERO_DEGREE):,.1f} PGU")
    for t in SIZES:
        z = zero_checks(rec, t, u15)
        print(f"   {t:,d} positions: measured {z['measured']:,d} PGU. Section 4's price: {z['s4_rounds']} rounds a "
              f"block at degree {B.ZERO_DEGREE}, {z['s4_price']:,.0f} PGU; measured over price "
              f"{z['measured'] / z['s4_price']:.2f}")
        degs = sorted({int(d["degree"]) for d in z["doms"]})
        print(f"      this build: {len(z['doms'])} domains, {z['rounds']} rounds (log2 of each domain's size), of "
              f"degrees {degs[0]} to {degs[-1]}; at section 4's unit of degree {B.ZERO_DEGREE}, {z['at_6']:,.0f} PGU; "
              f"each at its own degree, {z['at_degree']:,.0f} PGU"
              + (f" (degrees {', '.join(map(str, z['projected']))} on the straight line, projected)"
                 if z["projected"] else ""))
        print(f"      the rounds at their own degrees over section 4's price: {z['at_degree'] / z['s4_price']:.2f}; the "
              f"rest, {z['rest']:,.0f} PGU ({z['rest'] / z['measured']:.0%} of the measured): the values at the point "
              f"read and taken into the transcript, and the relations and both terms of each lookup evaluated there "
              f"(derived, by difference), which section 4's price leaves out")
    print("      by domain at 128 positions (name, log2 of its size, degree, inputs, terms, lookups):")
    for d in zero_checks(rec, SIZES[-1], u15)["doms"]:
        print(f"         {d['name']:<12} 2^{d['log_n']:<3} degree {d['degree']}, {d['inputs']:>3} inputs, "
              f"{d['terms']:>4} terms, {d['lookups']:>3} lookups")

    print("== 6. the tamper cases (measured: natively and in the guest, at 16 positions)")
    tampers(rec)

    print("== 7. what it would mean for a full request (projected; not applied to the note's figures)")
    full = full_request(rec, u15)
    print(f"   GPT-2 124M's full request, as model/stage4_b.py derives it again (one tree a lookup argument, pieces of "
          f"2^{FULL_PIECE}): the verifier's gas {V.sci(full['total'])} PGU, its zero-checks {full['zero']:,.0f} PGU "
          f"({full['zero'] / full['total']:.1%}), {full['rounds']:,d} rounds at section 4's price")
    print(f"   if they cost {full['ratio']:.2f} times that price, what the block's cost at {SIZES[-1]:,d} positions: "
          f"{full['raised']:,.0f} PGU, and the verifier's gas {V.sci(full['total_raised'])} PGU, "
          f"{full['total_raised'] / full['total']:.2f} times; {full['total_raised'] / V.BANDS[0]:.2f} of D-024's line "
          f"in this form and piece")
    print(f"   the zero-checks do not depend on the form of the lookup arguments: in the two forms the slice's code "
          f"gave before Q35 (model/stage4_b.py), the verifier's gas would rise by the same "
          f"{full['raised'] - full['zero']:,.0f} PGU")
    print(f"   the ratio fell from {full['ratios'][0]:.2f} at {SIZES[0]:,d} positions to {full['ratios'][1]:.2f} at "
          f"{SIZES[1]:,d}: the rest is about the same a domain at both sizes, while the rounds grow with the positions; "
          f"a full request's is measured by milestone M19")
    return rec


FULL_PIECE = 28                   # the cards' piece, as model/item14_plan.py and the note's figures take it


def full_request(rec, u15):
    """The full request's zero-checks and verifier gas derived again, and both if the zero-checks cost the block's
    measured ratio at the largest size (projected)."""
    _, now, _ = P.current()

    def run():
        pl = B.plan(P.MODEL)
        again, _, _, _ = B.rederive(u15, pl, B.slice_ratios(u15, now), B.lookup_fit(u15, now), B.LOOKUP_FORMS[0][0])
        return pl, again
    pl, again = P.with_piece(FULL_PIECE, run)
    ratios = [zero_checks(rec, t, u15)["measured"] / zero_checks(rec, t, u15)["s4_price"] for t in SIZES]
    zero, total = again["zero-checks"], sum(again.values())
    raised = zero * ratios[-1]
    return {"zero": zero, "total": total, "rounds": sum(d["count"] * V.log2_ceil(d["padded"]) for d in pl["domains"]),
            "ratio": ratios[-1], "ratios": ratios, "raised": raised, "total_raised": total - zero + raised}


def tampers(rec):
    made, refused = rec["tamper_total"]
    print(f"   {refused} of {made} refused, each with exit code 1, no public values, and its message and file word for "
          f"word")
    for c in rec["tamper"]:
        print(f"   {int(c['case']):>2} {c['name']}: {c['change']}: {c['location']}, {c['message']!r}")
    print("   A refused case shows that this change was refused, and nothing about changes that were not tried")


if __name__ == "__main__":
    main(sys.argv[1:])
