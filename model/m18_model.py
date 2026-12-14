#!/usr/bin/env python3
"""Milestone M18 (roadmap item 14; docs/07-stage4-build-b.md, section 12): a whole request of GPT-2 124M with build
B, the request tests/requests/gpt2-16x16.txt (16 + 16 tokens). The figures of its record (research/runs/M18-model.md),
derived from the RESULT lines of the exit test (scripts/m18-exit-test.sh, at M18's commit 6e53dfc; removed from main after cc8f146) that the record holds, or of a log of that
script.

Run: python3 -I model/m18_model.py [RECORD]

What it checks and derives, in this order:

1. The run: the machine; the slice's guest program, which must be the one M15's record after Q35 has, and the
   block's, which must be the one M17's record has (their crates did not change); the whole model's guest program.
2. GPT-2 124M laid out at each number of positions, half of them the reply (counted by `tensor model-sizes`): the
   domains, the lookups, the arguments at pieces of 2^24, 2^26 and 2^28, the request's and R's elements. Where a
   domain has more lookups than 2^28, the most an argument takes (the note, section 3), no piece holds the model.
3. R of the whole weights file (`tensor model-root`): its elements, its time and its memory.
4. The control (measured): M15's slice at 1,024 positions proved again just before the request, beside its time in
   M15's record after Q35: the same slice (its SHA-256), on the same laptop, on two days.
5. At each piece: the witness's residual stream and logits equal to crates/model's, the reply to the request file's,
   and the proof accepted natively for the R of step 3; the prover's time by phase, and over the control's
   (measured on one machine in one run); its peak memory; the machine's swap-outs over the run (measured). A run
   with a swap-out fails here.
6. The guest at each piece: exit code 0 at every stage; the public values, which must be the claim's bytes of
   SPEC-0001, section 10, as this script encodes them again from the request file and R, then C and the model's nine
   sizes; its prover gas by stage, and in all with the input rows SP1's report leaves out (derived, as
   model/m15_slice.py adds them); the form of the lookup arguments (one tree an argument, Q35) and the piece, which
   the gas depends on; SP1's own part at M12's rate (projected: a time of M12's third machine, set beside no time of
   the laptop).
7. The tamper cases: each refused natively and in the guest with exit code 1, no public values, and its file and
   message word for word.

Grades: the times, the memory, the swap-outs and the gas are measured; the sums, the ratios and the counts are
derived; SP1's own part is projected. No security claim: a refused tamper case shows that this change was refused,
and nothing about changes that were not tried. The CPU prover's times predict no GPU, and nothing here compares the
speed of two provers. Only GPT-2 124M (the maintainer's decision of 8 Dec 2026).
"""
import importlib.util
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M18-model.md")
REQUEST = os.path.join(ROOT, "tests", "requests", "gpt2-16x16.txt")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M17 = load("m17_block")
P, B, M15, V = M17.P, M17.B, M17.M15, M17.V
M13 = P.M13

T = 32                            # positions of the request: 16 + 16
PIECES = (24, 26)                 # the pieces of the exit test's two proofs
TAMPER_PIECE = 24
PIECE_MAX = 28                    # the most lookups an argument takes (crates/tensor/model/src/circuit.rs, PIECE_MAX)
CONTROL_T = 1024                  # the control: M15's slice at 1,024 positions
STAGES = ("read", "claim", "lookup arguments", "zero-checks", "products", "batching", "opening of the request",
          "opening of R")
CASES = 45                        # crates/tensor/model-prove/src/tamper.rs, as crates/tensor-host/tests/model.rs holds it
DOMAINS = 198                     # the embedding's 2, each block's 16, the head's 3 and the exceptions' 1
SIZES = (12, 768, 12, 6, 3072, 50257, 1024, 22528, 14)   # GPT-2 124M's nine sizes, in the guest's order
CLAIM_VERSION, MODE_B = 3, 2      # SPEC-0001, section 10; crates/tensor/model/src/claim.rs
SEMANTICS = b"intgpt2-v1"
MACHINE = M17.MACHINE

RE_PAIR = M17.RE_PAIR
RE_USAGE = M17.RE_USAGE
RE_REAL = M17.RE_REAL
RE_RUNS = ((re.compile(r"tensor model-root "), "root"), (re.compile(r"tensor prove \S*slice-1024\.bin"), "control"),
           (re.compile(r"tensor model-prove \S+ \S+ (\d+) "), "piece"))
RE_GUEST = re.compile(r"tensor model-guest \S+ \S*request-(\d+)\.claim")


def fields(line):
    return {k: (v[1:-1] if v.startswith('"') else v) for k, v in RE_PAIR.findall(line)}


def put(d, key, value, path):
    if key in d:
        sys.exit(f"{path}: two RESULT lines for {key}")
    d[key] = value


def parse(path):
    """Every RESULT line of the record or a log, by kind, with each timed run's memory."""
    rec = {"machine": {}, "program": [], "block_program": [], "model_program": [], "layout": {}, "root": [],
           "data": {}, "phase": {}, "prove": {}, "mphase": {}, "argument": {}, "mprove": {}, "sizes": {}, "claim": {},
           "guest": {}, "public": {}, "tamper": [], "tamper_total": [], "rusage": {}, "swap": {}}
    timed, machine_cmd, guest_piece = None, None, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("$ "):
                timed = None
                for rx, what in RE_RUNS:
                    m = rx.search(line)
                    if m:
                        timed = ("piece", int(m.group(1))) if what == "piece" else what
                m = RE_GUEST.search(line)
                if m:
                    guest_piece = int(m.group(1))
                machine_cmd = line[2:].strip()
                continue
            if machine_cmd in MACHINE:
                rec["machine"].setdefault(machine_cmd, line.strip())
                machine_cmd = None
                continue
            if timed is not None:
                m = RE_USAGE.match(line)
                if m:
                    rec["rusage"].setdefault(timed, {})[m.group(2)] = int(m.group(1))
                    continue
                m = RE_REAL.match(line)
                if m:
                    rec["rusage"].setdefault(timed, {})["real"] = float(m.group(1))
                    continue
            if not line.startswith("RESULT "):
                continue
            kind, f_ = line.split()[1], fields(line)
            if kind in ("program", "block_program", "model_program"):
                rec[kind].append((int(f_["bytes"]), f_["sha256"], f_["vkey"]))
            elif kind == "model_layout":
                put(rec["layout"], int(f_["T"]), {k: (v if v == "none" else int(v)) for k, v in f_.items()}, path)
            elif kind == "model_root":
                rec["root"].append(f_)
            elif kind == "data":
                put(rec["data"], int(f_["T"]), f_, path)
            elif kind == "phase":
                put(rec["phase"], (int(f_["T"]), f_["phase"]), float(f_["seconds"]), path)
            elif kind == "prove":
                put(rec["prove"], int(f_["T"]), f_, path)
            elif kind == "model_phase":
                put(rec["mphase"], (int(f_["piece"]), f_["phase"]), float(f_["seconds"]), path)
            elif kind == "model_argument":
                put(rec["argument"], (int(f_["piece"]), int(f_["index"])), f_, path)
            elif kind == "model_prove":
                put(rec["mprove"], int(f_["piece"]), f_, path)
            elif kind == "model_sizes":
                put(rec["sizes"], int(f_["piece"]), f_, path)
            elif kind == "model_claim":
                put(rec["claim"], int(f_["piece"]), f_, path)
            elif kind == "model_guest" and "public_values" in f_:
                put(rec["public"], guest_piece, f_, path)
            elif kind == "model_guest":
                rec["guest"].setdefault(guest_piece, []).append(f_)
            elif kind == "model_tamper" and "case" not in f_:
                rec["tamper_total"].append(f_)
            elif kind == "model_tamper":
                rec["tamper"].append(f_)
            elif kind == "swapouts":
                put(rec["swap"], (f_["run"], f_["when"]), int(f_["pages"]), path)
    return rec


def request_file(path=REQUEST):
    """{commitment, semantics, prompt, reply} of a request file."""
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            w = line.split()
            if w and w[0] in ("commitment", "semantics"):
                out[w[0]] = w[1]
            elif w and w[0] in ("prompt", "reply"):
                out[w[0]] = [int(x) for x in w[1:]]
    return out


def claim_bytes(r_hex, q):
    """The claim of SPEC-0001, section 10, encoded again here: version 3, build B's mode, R, then section 9's
    fields for one request (the semantics identifier's length and bytes, one request, the prompt and the reply,
    each a count and its tokens). Every integer little-endian, four bytes."""
    u32 = lambda x: x.to_bytes(4, "little")
    out = u32(CLAIM_VERSION) + u32(MODE_B) + bytes.fromhex(r_hex) + u32(len(SEMANTICS)) + SEMANTICS + u32(1)
    for toks in (q["prompt"], q["reply"]):
        out += u32(len(toks)) + b"".join(u32(t) for t in toks)
    return out


def swapped(rec, run):
    """Bytes the machine swapped out over a run (measured: its swap-outs, times a page)."""
    pages = rec["swap"][run, "after"] - rec["swap"][run, "before"]
    return pages * int(rec["machine"]["sysctl -n vm.pagesize"])


def check(rec, path):
    """Exits naming what does not hold; returns R."""
    fail = lambda why: sys.exit(f"{path}: {why}")
    for kind in ("program", "block_program", "model_program"):
        if not rec[kind]:
            fail(f"no line of {kind}")
    q35 = M15.parse(M15.Q35_RECORD)
    if rec["program"][-1] != q35["program"][-1]:
        fail(f"the slice's guest program is not the one of {os.path.relpath(M15.Q35_RECORD, ROOT)}")
    m17 = M17.parse(M17.DEFAULT_RECORD)
    if rec["block_program"][-1] != m17["block_program"][-1]:
        fail(f"the block's guest program is not the one of {os.path.relpath(M17.DEFAULT_RECORD, ROOT)}")
    roots = {r["R"] for r in rec["root"]}
    if len(roots) != 1:
        fail(f"R: {sorted(roots)}")
    (r_hex,) = roots
    q = request_file()
    if rec["root"][-1]["sha256"] != q["commitment"]:
        fail("the weights file's SHA-256 is not the request file's commitment")
    if tuple(int(x) for x in rec["root"][-1]["sizes"].split(",")) != SIZES:
        fail("the weights file's sizes are not GPT-2 124M's")
    if CONTROL_T not in rec["prove"] or rec["prove"][CONTROL_T]["accepted"] != "yes":
        fail("the control is not there, or not accepted")
    if rec["data"][CONTROL_T]["slice_sha256"] != q35["data"][CONTROL_T]["slice_sha256"]:
        fail("the control's slice is not the one of M15's record after Q35")
    if any(("control", w) not in rec["swap"] for w in ("before", "after")) or swapped(rec, "control") != 0:
        fail("the machine swapped during the control, or its swap-outs were not read")
    if len(rec["layout"]) != 10 or any(rec["layout"][t]["domains"] != DOMAINS for t in rec["layout"]):
        fail(f"the layout is not of {DOMAINS} domains at 2 to 1,024 positions")
    for piece in PIECES:
        for what in ("mprove", "claim", "guest", "public"):
            if piece not in rec[what]:
                fail(f"no {what} at a piece of 2^{piece}")
        if ("piece", piece) not in rec["rusage"]:
            fail(f"no memory of the run at a piece of 2^{piece}")
        c = rec["claim"][piece]
        if (c["accepted"], c["reply_equal_request"], c["outputs_equal_crates_model"], c["R"], int(c["reply_tokens"])) \
                != ("yes", "yes", "yes", r_hex, len(q["reply"])):
            fail(f"at a piece of 2^{piece} the proof is not accepted, its reply or outputs not the model's, or its R "
                 f"not the file's")
        run = f"piece{piece}"
        if any((run, w) not in rec["swap"] for w in ("before", "after")):
            fail(f"no swap-outs read around the run at a piece of 2^{piece}")
        if swapped(rec, run) != 0 or rec["rusage"][("piece", piece)].get("swaps", 0) != 0:
            fail(f"the machine swapped during the run at a piece of 2^{piece}")
        stages = rec["guest"][piece]
        if [g["stage"] for g in stages] != list(STAGES) or any(g["exit"] != "0" for g in stages):
            fail(f"the guest at a piece of 2^{piece}: not every stage ran with exit code 0")
        if any(int(g["public_values_bytes"]) != 0 for g in stages[:-1]):
            fail(f"the guest at a piece of 2^{piece} committed values before its last stage")
        want = claim_bytes(r_hex, q) + bytes.fromhex(c["C"]) + b"".join(x.to_bytes(8, "little") for x in SIZES)
        if bytes.fromhex(rec["public"][piece]["public_values"]) != want:
            fail(f"the guest's public values at a piece of 2^{piece} are not the claim, C and the sizes")
        if int(c["claim_bytes"]) != len(claim_bytes(r_hex, q)):
            fail("the claim's bytes are not of the length SPEC-0001's section 10 gives")
        args = [rec["argument"][k] for k in sorted(rec["argument"]) if k[0] == piece]
        if piece not in rec["sizes"] or len(args) != int(rec["sizes"][piece]["arguments"]):
            fail(f"the lookup arguments listed at a piece of 2^{piece} are not the sizes' count")
        if int(rec["sizes"][piece]["domains"]) != DOMAINS or sum(int(a["domains"]) for a in args) != DOMAINS:
            fail(f"the arguments at a piece of 2^{piece} do not hold the {DOMAINS} domains")
        if [a["sides"] for a in args].count("yes") != 1:
            fail(f"the tables' sides are not in one argument at a piece of 2^{piece}")
        if int(rec["layout"][T]["arguments_" + str(piece)]) != len(args):
            fail(f"`tensor model-sizes` counts another number of arguments at a piece of 2^{piece}")
        if any(int(a["leaves_used"]) > 1 << piece for a in args):
            fail(f"an argument holds more lookups than the piece 2^{piece}")
    totals = rec["tamper_total"]
    if not totals or "refused" not in totals[-1]:
        fail("no total of the tamper cases")
    made, refused = int(totals[-1]["made"]), int(totals[-1]["refused"])
    if (made, refused) != (CASES, CASES) or len(rec["tamper"]) != CASES:
        fail(f"tamper cases: {made} made, {refused} refused, {len(rec['tamper'])} lines; {CASES} expected")
    for c in rec["tamper"]:
        if c["refused"] != "yes" or c["exit"] != "1" or c["public_values_bytes"] != "0" \
                or c["message"] != c["expected"] or c["native"] != c["expected"]:
            fail(f"tamper case {c['case']} ({c['name']}) is not refused as it should be")
    return r_hex, q


def input_bytes(rec, piece):
    """The bytes the guest reads: the proof, the claim and the nine sizes."""
    return int(rec["mprove"][piece]["proof_bytes"]) + int(rec["claim"][piece]["claim_bytes"]) + 8 * len(SIZES)


def guest_total(rec, piece):
    """(reported, in all) prover gas of the guest at a piece: SP1's report, and with the input rows it leaves out."""
    reported = int(rec["guest"][piece][-1]["gas"])
    return reported, reported + input_bytes(rec, piece) * V.omitted_per_byte()


def request_seconds(rec, piece):
    """The request's time at a piece: the witness and the proof (measured); R's commitment is once a model."""
    return float(rec["mprove"][piece]["request_s"])


def main(argv):
    path = argv[0] if argv else DEFAULT_RECORD
    rec = parse(path)
    r_hex, q = check(rec, path)

    m = rec["machine"]
    mem = int(m["sysctl -n hw.memsize"])
    print(f"== 1. the run (measured): {m['sysctl -n machdep.cpu.brand_string']}, {m['sysctl -n hw.ncpu']} CPUs, "
          f"{mem / 2**30:.0f} GB of memory (`hw.memsize` {mem:,d} bytes); macOS {m['sw_vers -productVersion']}")
    print(f"   the slice's guest program: the program of {os.path.relpath(M15.Q35_RECORD, ROOT)}, unchanged; the "
          f"block's: the program of {os.path.relpath(M17.DEFAULT_RECORD, ROOT)}, unchanged")
    size, sha, vkey = rec["model_program"][-1]
    print(f"   the whole model's guest program (crates/tensor-model-guest): {size:,d} bytes, SHA-256 {sha}, key {vkey}")
    print(f"   the request: {len(q['prompt'])} + {len(q['reply'])} tokens; its commitment, the weights file's SHA-256, "
          f"{q['commitment']}")

    print("== 2. GPT-2 124M laid out (derived by `tensor model-sizes`; half the positions the reply; one row of "
          "exceptions)")
    for t, l in sorted(rec["layout"].items()):
        big = l["largest_domain_leaves"]
        over = " (more than 2^28: no piece holds it)" if big > 1 << PIECE_MAX else ""
        print(f"   {t:>5,d} positions: {l['leaves']:>14,d} lookups, the largest domain's {big:>12,d} "
              f"(2^{math.log2(big):.2f}){over}; "
              f"arguments at 2^24, 2^26, 2^28: {l['arguments_24']}, {l['arguments_26']}, {l['arguments_28']}; the request "
              f"{l['request_used']:>14,d} elements (2^{l['request_log_n']}, {l['request_columns']} column(s) of 2^24)")
    r0 = rec["layout"][2]
    print(f"   R at every size: {r0['r_used']:,d} elements (2^{r0['r_log_n']}, {r0['r_columns']} columns of 2^24)")

    print("== 3. R of the whole weights file (measured)")
    root = rec["root"][-1]
    ru = rec["rusage"].get("root", {})
    print(f"   R = {r_hex}: {int(root['elements']):,d} elements laid out from the {int(root['file_bytes']):,d} bytes of "
          f"the file in {float(root['values_s']):.2f} s, committed in {float(root['commit_s']):.2f} s; peak "
          f"{ru.get('maximum resident set size', 0) / 1e9:.2f} GB resident")

    print("== 4. the control: M15's slice at 1,024 positions proved again (measured)")
    ctl = float(rec["prove"][CONTROL_T]["request_s"])
    was = float(M15.parse(M15.Q35_RECORD)["prove"][CONTROL_T]["request_s"])
    print(f"   {ctl:.3f} s here; {was:.3f} s in {os.path.relpath(M15.Q35_RECORD, ROOT)}: {ctl / was:.2f} times, the "
          f"same slice on the same laptop")

    print("== 5. the CPU prover of the whole request (measured, on the machine above; it predicts no GPU)")
    for piece in PIECES:
        p, ru = rec["mprove"][piece], rec["rusage"][("piece", piece)]
        req = request_seconds(rec, piece)
        print(f"   a piece of 2^{piece}: the witness {float(p['witness_s']):.2f} s, the proof {float(p['proof_s']):.2f} s, "
              f"the request {req:.2f} s = {req / ctl:.2f} times the control; R committed once a model in "
              f"{float(p['commit_R_s']):.2f} s; {p['threads']} threads; the proof {int(p['proof_bytes']):,d} bytes, "
              f"verified natively in {float(p['verify_native_s']):.3f} s")
        print(f"      peak memory: {ru.get('maximum resident set size', 0) / 1e9:.2f} GB resident and "
              f"{ru.get('peak memory footprint', 0) / 1e9:.2f} GB of footprint (/usr/bin/time -l); the machine's "
              f"swap-outs over the run: {swapped(rec, f'piece{piece}') / 1e9:.2f} GB")
        print("      " + "; ".join(f"{ph} {sec:.2f} s" for (pc, ph), sec in rec["mphase"].items() if pc == piece))
        args = [rec["argument"][k] for k in sorted(rec["argument"]) if k[0] == piece]
        print(f"      {len(args)} lookup arguments: " + ", ".join(
            f"{a['domains']} domains{' and the sides' if a['sides'] == 'yes' else ''} {int(a['leaves_used']):,d} "
            f"lookups (2^{a['log_n']})" for a in args))
    s = rec["sizes"][PIECES[0]]
    print(f"   {s['domains']} domains, {s['products']} products, {int(s['leaves']):,d} lookups; the request "
          f"{int(s['request_used']):,d} elements (2^{s['request_log_n']}), R {int(s['r_used']):,d} (2^{s['r_log_n']}); "
          f"exceptions {s['exceptions']} (2^{s['log_e']} rows); rows of the tables used: ranges "
          f"{int(s['rows_used_range']):,d}, GELU {int(s['rows_used_gelu']):,d}, the small table {s['rows_used_small']}, "
          f"EXP {int(s['rows_used_exp']):,d}")

    print("== 6. the verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)")
    rate = M13.machine3()[P.MODEL][0]
    small = B.smallest_proof()
    for piece in PIECES:
        g = rec["guest"][piece]
        reported, total = guest_total(rec, piece)
        args = len([k for k in rec["argument"] if k[0] == piece])
        print(f"   one tree an argument (Q35), a piece of 2^{piece}, {args} arguments: " + "; ".join(
            f"{x['stage']} {int(x['gas_of_stage']):,d}" for x in g))
        print(f"      in all {reported:,d} PGU reported, {int(g[-1]['cycles']):,d} cycles, {int(g[-1]['poseidon2']):,d} "
              f"calls of Poseidon2; with the input rows SP1's report leaves out ({input_bytes(rec, piece):,d} bytes at "
              f"{V.omitted_per_byte():.3f} PGU a byte, derived): {total:,.0f} PGU = {V.sci(total)}, "
              f"{total / V.BANDS[0]:.2f} of D-024's line ({V.sci(V.BANDS[0])} PGU) for this request of 16 + 16 "
              f"tokens, in this form and at this piece, and not a full request's (M19); the claim's stage "
              f"{int(g[1]['gas_of_stage']) / total:.0%} of it")
        print(f"      SP1's own part at M12's rate (projected, a time of M12's third machine): "
              f"{small + total * rate:.2f} s")
    print(f"   public values: the claim's {int(rec['claim'][PIECES[0]]['claim_bytes'])} bytes as this script encodes "
          f"SPEC-0001's section 10 again from the request file and R, then C and the nine sizes "
          f"({int(rec['public'][PIECES[0]]['public_values_bytes'])} bytes)")

    print("== 7. the tamper cases (measured: natively and in the guest, at a piece of 2^24)")
    made, refused = int(rec["tamper_total"][-1]["made"]), int(rec["tamper_total"][-1]["refused"])
    print(f"   {refused} of {made} refused, each with exit code 1, no public values, and its message and file word for "
          f"word")
    for c in rec["tamper"]:
        print(f"   {int(c['case']):>2} {c['name']}: {c['change']}: {c['location']}, {c['message']!r}")
    print("   A refused case shows that this change was refused, and nothing about changes that were not tried")
    return rec


if __name__ == "__main__":
    main(sys.argv[1:])
