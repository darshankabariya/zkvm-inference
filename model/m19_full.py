#!/usr/bin/env python3
"""Milestone M19 (roadmap item 14; docs/07-stage4-build-b.md, section 12): GPT-2 124M's full request with build B on
the laptop's CPU, the request tests/requests/gpt2-512x512.txt (512 + 512 tokens), beside M18's request of 16 + 16
tokens at a piece that cuts the logits across lookup arguments. The figures of its record (research/runs/M19-full.md),
derived from the RESULT lines of the exit test (scripts/m19-exit-test.sh) that the record holds, or of a log of that
script.

Run: python3 -I model/m19_full.py [RECORD]

What it checks and derives, in this order:

1. The run: the machine; the slice's guest program, which must be the one M15's record after Q35 has, and the
   block's, which must be the one M17's record has (their crates did not change); the whole model's guest program.
2. GPT-2 124M laid out at each number of positions, half of them the reply (counted by `tensor model-sizes`): the
   lookup arguments and the sumchecks of cut domains at pieces of 2^24, 2^26 and 2^28, and the leaves of the
   lookups, each over its domain's padded side, beside the lookups section 3 of the note counts (model/stage4_b.py).
3. R of the whole weights file (`tensor model-root`).
4. The control (measured): M15's slice at 1,024 positions proved again just before the full request, beside its time
   in M15's record after Q35: the same slice (its SHA-256), on the same laptop.
5. The full request: the witness's residual stream and logits equal to crates/model's, the reply to the request
   file's, the proof accepted natively for the R of step 3; the prover's time by phase, and over the control's
   (measured on one machine in one run), beside the plan's projection phase by phase (model/item14_plan.py); its peak
   memory, what the machine left free before it, and the machine's swap-outs over it (measured). A run with a
   swap-out fails here.
6. The guest on the full request: exit code 0 at every stage; the public values, which must be the claim's bytes of
   SPEC-0001, section 10, as this script encodes them again from the request file and R, then C and the model's nine
   sizes (from milestone M28 on, the SHA-256 of GPT-2 124M's description, descriptions/gpt2-124m.txt); its prover
   gas by stage, and in all with the input rows SP1's report leaves out (derived, as
   model/m15_slice.py adds them), beside the plan's projection at the same piece; the form of the lookup arguments
   (one tree an argument, Q35, a domain whose lookups are more than a piece cut across arguments) and the piece,
   which the gas depends on; SP1's own part at M12's rate (projected: a time of M12's third machine, set beside no
   time of the laptop); the zero-checks' stage beside section 4's price of the request's zero-checks (Q36; M17
   measured it for one block).
7. M18's request at the piece that cuts the logits: accepted natively and by the guest, with the claim's bytes.
8. The tamper cases: each refused natively and in the guest with exit code 1, no public values, and its file and
   message word for word: 47, 50 from milestone M28 on (three of the description), 53 from M33 on (three of the
   proofs of work) and 54 from M37 on (a column of the wrong part).

Grades: the times, the memory, the swap-outs and the gas are measured; the sums, the ratios and the counts are
derived; the plan's figures and SP1's own part are projected. No security claim: a refused tamper case shows that
this change was refused, and nothing about changes that were not tried. The CPU prover's times predict no GPU, and
nothing here compares the speed of two provers. Only GPT-2 124M (the maintainer's decision of 8 Dec 2026).
"""
import hashlib
import importlib.util
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M19-full.md")
FULL_REQUEST = os.path.join(ROOT, "tests", "requests", "gpt2-512x512.txt")
SMALL_REQUEST = os.path.join(ROOT, "tests", "requests", "gpt2-16x16.txt")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M18 = load("m18_model")
PLAN = load("item14_plan")
M17, M15, V, B, P = M18.M17, M18.M15, M18.V, M18.B, M18.P
M13 = P.M13

FULL_T, SMALL_T = 1024, 32        # positions of the two requests: 512 + 512 and 16 + 16
FULL_PIECE = 25                   # the full request's piece on the laptop (scripts/m19-exit-test.sh): the smallest
                                  # that holds it; at 2^26 the machine swapped (research/log.md, 8 Dec 2026)
SMALL_PIECE = 22                  # M18's request at a piece that cuts the logits, and the tamper cases there
LAYOUT_PIECES = (24, 26, 28)      # the pieces `tensor model-sizes` lays the model out at
PIECE_MAX = 28                    # the most lookups an argument takes (crates/tensor/model/src/circuit.rs, PIECE_MAX)
CONTROL_T = 1024                  # the control: M15's slice at 1,024 positions
STAGES = M18.STAGES
CASES = 47                        # crates/tensor/model-prove/src/tamper.rs, as crates/tensor-host/tests/model.rs holds it
CASES_DESCRIBED = 50              # the same since milestone M28: three more, of the model's description
CASES_WORKED = 53                 # the same since milestone M33: three more, one a proof of work
CASES_LAID = 54                   # the same since milestone M37: one more, a column of the wrong part
DOMAINS = M18.DOMAINS
SIZES = M18.SIZES
MACHINE = M18.MACHINE
ELEMENT = 8                       # bytes of an element of the field as the prover holds it
EXT = 16                          # bytes of an element of the extension
HEIGHT_LOG = 24                   # a column of the request holds 2^24 elements; its codeword at rate 1/2, 2^25
HOLD = 26                         # the batching holds its vectors from 2^26 elements (crates/tensor/model-prove, HOLD)
LOOKUP_PHASES = ("the trees' leaves", "lookup arguments")
# The prover's phases (crates/tensor/model-prove/src/prover.rs, PHASES) against the plan's (model/item14_plan.py).
PLAN_PHASES = (("witness", ("witness",)), ("commitment of the request", ("commitment of the request",)),
               ("lookup argument", ("the trees' leaves", "lookup arguments")), ("zero-check", ("zero-checks",)),
               ("matrix product", ("products",)), ("batching", ("batching",)),
               ("opening of the request", ("opening of the request",)), ("opening of R", ("opening of R",)))

DESCRIPTION = os.path.join(ROOT, "descriptions", "gpt2-124m.txt")   # GPT-2 124M's description (milestone M28)
RE_PAIR = M18.RE_PAIR
RE_USAGE = M18.RE_USAGE
RE_REAL = M18.RE_REAL
RE_REQUEST = re.compile(r"tensor model-prove \S+ \S+ (\d+) \S*request-(\d+)-(\d+)\.proof")
RE_GUEST = re.compile(r"tensor model-guest \S+ \S*request-(\d+)-(\d+)\.claim")
RE_OTHER = ((re.compile(r"tensor model-root "), "root"), (re.compile(r"tensor prove \S*slice-1024\.bin"), "control"))


def fields(line):
    return M18.fields(line)


def put(d, key, value, path):
    M18.put(d, key, value, path)


def parse(path):
    """Every RESULT line of the record or a log, by kind, with each timed run's memory; a request's lines keyed by
    its positions and its piece."""
    rec = {"machine": {}, "program": [], "block_program": [], "model_program": [], "layout": {}, "root": [],
           "data": {}, "phase": {}, "prove": {}, "mphase": {}, "argument": {}, "mprove": {}, "sizes": {}, "claim": {},
           "guest": {}, "public": {}, "tamper": [], "tamper_total": [], "rusage": {}, "swap": {}, "free": {},
           "work": {}}
    timed, machine_cmd, guest_key = None, None, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("$ "):
                timed = None
                for rx, what in RE_OTHER:
                    if rx.search(line):
                        timed = what
                m = RE_REQUEST.search(line)
                if m:
                    timed = ("request", int(m.group(2)), int(m.group(3)))
                m = RE_GUEST.search(line)
                if m:
                    guest_key = (int(m.group(1)), int(m.group(2)))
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
            tp = (int(f_["T"]), int(f_["piece"])) if "T" in f_ and "piece" in f_ else None
            if kind in ("program", "block_program", "model_program"):
                rec[kind].append((int(f_["bytes"]), f_["sha256"], f_["vkey"]))
            elif kind == "model_layout":
                put(rec["layout"], int(f_["T"]), {k: (v if v == "none" or k == "description_sha256" else int(v))
                                                  for k, v in f_.items()}, path)
            elif kind == "model_root":
                rec["root"].append(f_)
            elif kind == "data":
                put(rec["data"], int(f_["T"]), f_, path)
            elif kind == "phase":
                put(rec["phase"], (int(f_["T"]), f_["phase"]), float(f_["seconds"]), path)
            elif kind == "prove":
                put(rec["prove"], int(f_["T"]), f_, path)
            elif kind == "model_phase":
                put(rec["mphase"], tp + (f_["phase"],), float(f_["seconds"]), path)
            elif kind == "model_argument":
                put(rec["argument"], tp + (int(f_["index"]),), f_, path)
            elif kind in ("model_prove", "model_sizes", "model_claim"):
                put(rec[{"model_prove": "mprove", "model_sizes": "sizes", "model_claim": "claim"}[kind]], tp, f_, path)
            elif kind == "model_guest" and "public_values" in f_:
                put(rec["public"], guest_key, f_, path)
            elif kind == "model_guest":
                rec["guest"].setdefault(guest_key, []).append(f_)
            elif kind == "model_tamper" and "case" not in f_:
                rec["tamper_total"].append(f_)
            elif kind == "model_tamper":
                rec["tamper"].append(f_)
            elif kind == "model_work":
                put(rec["work"], tp, f_, path)
            elif kind == "swapouts":
                put(rec["swap"], (f_["run"], f_["when"]), int(f_["pages"]), path)
            elif kind == "free":
                put(rec["free"], f_["run"], f_, path)
    return rec


def description():
    """GPT-2 124M's description: (its SHA-256 in hexadecimal, its length in bytes)."""
    with open(DESCRIPTION, "rb") as f:
        text = f.read()
    return hashlib.sha256(text).hexdigest(), len(text)


def worked(rec):
    """Whether the record's proofs have the proofs of work of milestone M33: its requests print their nonces."""
    return bool(rec["work"])


def laid(rec):
    """Whether the record's request is laid out block by block (milestone M37 on): `tensor model-sizes` prints its
    parts."""
    return any("request_parts" in lay for lay in rec["layout"].values())


def described(rec):
    """Whether the record's guest reads the model's description and commits its SHA-256 (milestone M28 on), where
    the guests of M18 to M27 read and committed the nine sizes."""
    return any("description_sha256" in p for p in rec["public"].values())


def third_value(rec, key):
    """The guest's third public value: the description's SHA-256 (M28 on) or the nine sizes, as bytes."""
    pub = rec["public"][key]
    if "description_sha256" in pub:
        return bytes.fromhex(pub["description_sha256"])
    return b"".join(x.to_bytes(8, "little") for x in SIZES)


def swapped(rec, run):
    """Bytes the machine swapped out over a run (measured: its swap-outs, times a page)."""
    return M18.swapped(rec, run)


def arguments(rec, key):
    """The lookup arguments of a request at a piece, in order."""
    return [rec["argument"][k] for k in sorted(rec["argument"]) if k[:2] == key]


def check_request(rec, key, r_hex, q, fail):
    """The checks of one request's proof, its guest and its arguments."""
    t, piece = key
    for what in ("mprove", "claim", "guest", "public", "sizes"):
        if key not in rec[what]:
            fail(f"no {what} of {t} positions at a piece of 2^{piece}")
    if ("request", t, piece) not in rec["rusage"]:
        fail(f"no memory of the run of {t} positions")
    c = rec["claim"][key]
    if (c["accepted"], c["reply_equal_request"], c["outputs_equal_crates_model"], c["R"], int(c["reply_tokens"])) \
            != ("yes", "yes", "yes", r_hex, len(q["reply"])):
        fail(f"the proof of {t} positions is not accepted, its reply or outputs not the model's, or its R not the "
             f"file's")
    run = f"request{t}"
    if any((run, w) not in rec["swap"] for w in ("before", "after")):
        fail(f"no swap-outs read around the run of {t} positions")
    if swapped(rec, run) != 0 or rec["rusage"][("request", t, piece)].get("swaps", 0) != 0:
        fail(f"the machine swapped during the run of {t} positions")
    stages = rec["guest"][key]
    if [g["stage"] for g in stages] != list(STAGES) or any(g["exit"] != "0" for g in stages):
        fail(f"the guest on {t} positions: not every stage ran with exit code 0")
    if any(int(g["public_values_bytes"]) != 0 for g in stages[:-1]):
        fail(f"the guest on {t} positions committed values before its last stage")
    want = M18.claim_bytes(r_hex, q) + bytes.fromhex(c["C"]) + third_value(rec, key)
    if bytes.fromhex(rec["public"][key]["public_values"]) != want:
        fail(f"the guest's public values on {t} positions are not the claim, C and the sizes or the description's "
             f"SHA-256")
    if "description_sha256" in rec["public"][key] and rec["public"][key]["description_sha256"] != description()[0]:
        fail(f"the description the guest read on {t} positions is not GPT-2 124M's ({os.path.relpath(DESCRIPTION, ROOT)})")
    if int(c["claim_bytes"]) != len(M18.claim_bytes(r_hex, q)):
        fail("the claim's bytes are not of the length SPEC-0001's section 10 gives")
    args = arguments(rec, key)
    s = rec["sizes"][key]
    if len(args) != int(s["arguments"]):
        fail(f"the lookup arguments listed for {t} positions are not the sizes' count")
    if int(s["domains"]) != DOMAINS or sum(int(a["domains"]) for a in args) != DOMAINS:
        fail(f"the arguments of {t} positions do not hold the {DOMAINS} domains' zero-checks")
    if [a["sides"] for a in args].count("yes") != 1:
        fail(f"the tables' sides are not in one argument for {t} positions")
    sides = [a for a in args if a["sides"] == "yes"][0]
    if any(int(a["leaves_used"]) > 1 << piece for a in args if a is not sides or int(a["lookups"]) > 0):
        fail(f"an argument of {t} positions holds more lookups than the piece 2^{piece}")
    if piece in LAYOUT_PIECES and t in rec["layout"]:
        lay = rec["layout"][t]
        if (lay[f"arguments_{piece}"], lay[f"cut_sumchecks_{piece}"]) != (len(args), int(s["cut_sumchecks"])):
            fail(f"`tensor model-sizes` counts other arguments or cut sumchecks for {t} positions at 2^{piece}")
    return c


def check(rec, path):
    """Exits naming what does not hold; returns R and the two request files."""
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
    full, small = M18.request_file(FULL_REQUEST), M18.request_file(SMALL_REQUEST)
    if rec["root"][-1]["sha256"] != full["commitment"] or full["commitment"] != small["commitment"]:
        fail("the weights file's SHA-256 is not the request files' commitment")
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
    check_request(rec, (FULL_T, FULL_PIECE), r_hex, full, fail)
    if rec["mprove"][(FULL_T, FULL_PIECE)]["store"] != "mapped":
        fail("the full request's cells were not in mapped files")
    if f"request{FULL_T}" not in rec["free"]:
        fail("what the machine left free before the full request was not read")
    check_request(rec, (SMALL_T, SMALL_PIECE), r_hex, small, fail)
    if int(rec["sizes"][(SMALL_T, SMALL_PIECE)]["cut_sumchecks"]) < 1:
        fail(f"no domain is cut across arguments at a piece of 2^{SMALL_PIECE}")
    totals = rec["tamper_total"]
    if not totals or "refused" not in totals[-1]:
        fail("no total of the tamper cases")
    made, refused = int(totals[-1]["made"]), int(totals[-1]["refused"])
    cases = CASES_LAID if laid(rec) else CASES_WORKED if worked(rec) else CASES_DESCRIBED if described(rec) else CASES
    if (made, refused) != (cases, cases) or len(rec["tamper"]) != cases:
        fail(f"tamper cases: {made} made, {refused} refused, {len(rec['tamper'])} lines; {cases} expected")
    for c in rec["tamper"]:
        if c["refused"] != "yes" or c["exit"] != "1" or c["public_values_bytes"] != "0" \
                or c["message"] != c["expected"] or c["native"] != c["expected"]:
            fail(f"tamper case {c['case']} ({c['name']}) is not refused as it should be")
    return r_hex, full, small


def input_bytes(rec, key):
    """The bytes the guest reads: the proof, the claim, and the nine sizes or (milestone M28 on) the description."""
    third = description()[1] if described(rec) else 8 * len(SIZES)
    return int(rec["mprove"][key]["proof_bytes"]) + int(rec["claim"][key]["claim_bytes"]) + third


def guest_total(rec, key):
    """(reported, in all) prover gas of the guest: SP1's report, and with the input rows it leaves out."""
    reported = int(rec["guest"][key][-1]["gas"])
    return reported, reported + input_bytes(rec, key) * V.omitted_per_byte()


def store_bytes(rec, key):
    """Bytes of the files the prover maps: the request's cells and the products' outputs, at ELEMENT bytes."""
    p = rec["mprove"][key]
    return (int(p["cells_elements"]) + int(p["outputs_elements"])) * ELEMENT


def measured_phases(rec, key):
    """The full request's seconds by the plan's phases (measured)."""
    p = rec["mprove"][key]
    out = {}
    for plan_name, ours in PLAN_PHASES:
        if ours == ("witness",):
            out[plan_name] = float(p["witness_s"])
        else:
            out[plan_name] = sum(rec["mphase"][key + (o,)] for o in ours)
    return out


def zero_checks(rec, key):
    """Q36 on the full request: the guest's stage of the zero-checks, which holds the sumchecks of cut domains too
    (measured), beside section 4's price of the request's zero-checks as model/stage4_b.py derives it again at the
    same piece (one zero-check a domain, its rounds at degree 6 priced with M15's unit after Q35; derived), and the
    ratios M17 measured for one block (model/m17_block.py)."""
    measured = int(next(g for g in rec["guest"][key] if g["stage"] == "zero-checks")["gas_of_stage"])
    _, now, u15 = PLAN.current()

    # model/item14_plan.py sets the piece on its own instance of model/stage4_b.py (PLAN.B), which this one is not.
    pb = PLAN.B

    def run():
        pl = pb.plan(PLAN.MODEL)
        again, _, _, _ = pb.rederive(u15, pl, pb.slice_ratios(u15, now), pb.lookup_fit(u15, now), "one")
        return again["zero-checks"], sum(d["count"] * V.log2_ceil(d["padded"]) for d in pl["domains"])
    price, rounds = PLAN.with_piece(key[1], run)
    r17 = M17.parse(M17.DEFAULT_RECORD)
    block = [(t, M17.zero_checks(r17, t, u15)) for t in M17.SIZES]
    return {"measured": measured, "price": price, "rounds": rounds,
            "block": [(t, z["measured"] / z["s4_price"]) for t, z in block]}


def projection(piece):
    """The plan's figures for the laptop at `piece` (projected, model/item14_plan.py): its arguments, the verifier's
    gas and the proof's bytes, and the seconds of each phase."""
    _, now, u15 = PLAN.current()
    chosen = PLAN.at_piece(piece, u15, now)
    cells = B.totals(chosen["plan"])[0]
    sec, _ = PLAN.laptop_seconds(now, chosen, cells)
    return chosen, {name: s for name, (_, _, s, _) in sec.items()}


def main(argv):
    path = argv[0] if argv else DEFAULT_RECORD
    rec = parse(path)
    r_hex, full, small = check(rec, path)
    fk, sk = (FULL_T, FULL_PIECE), (SMALL_T, SMALL_PIECE)

    m = rec["machine"]
    mem = int(m["sysctl -n hw.memsize"])
    page = int(m["sysctl -n vm.pagesize"])
    print(f"== 1. the run (measured): {m['sysctl -n machdep.cpu.brand_string']}, {m['sysctl -n hw.ncpu']} CPUs, "
          f"{mem / 2**30:.0f} GB of memory (`hw.memsize` {mem:,d} bytes); macOS {m['sw_vers -productVersion']}")
    print(f"   the slice's guest program: the program of {os.path.relpath(M15.Q35_RECORD, ROOT)}, unchanged; the "
          f"block's: the program of {os.path.relpath(M17.DEFAULT_RECORD, ROOT)}, unchanged")
    size, sha, vkey = rec["model_program"][-1]
    print(f"   the whole model's guest program (crates/tensor-model-guest): {size:,d} bytes, SHA-256 {sha}, key {vkey}")
    print(f"   the full request: {len(full['prompt'])} + {len(full['reply'])} tokens; M18's: {len(small['prompt'])} + "
          f"{len(small['reply'])}; their commitment, the weights file's SHA-256, {full['commitment']}")

    print("== 2. GPT-2 124M laid out (derived by `tensor model-sizes`; half the positions the reply; one row of "
          "exceptions); a domain whose lookups are more than a piece is cut across arguments, one lookup whole in one")
    for t, l in sorted(rec["layout"].items()):
        print(f"   {t:>5,d} positions: {l['leaves']:>14,d} leaves of lookups; arguments (and sumchecks of cut domains) "
              f"at 2^24, 2^26, 2^28: " + ", ".join(f"{l[f'arguments_{k}']} ({l[f'cut_sumchecks_{k}']})"
                                                     for k in LAYOUT_PIECES)
              + f"; the request {l['request_used']:>14,d} elements ({l['request_columns']} column(s) of "
                f"2^{l.get('request_h', HEIGHT_LOG)})")
    counted = B.totals(B.plan(P.MODEL))[1]
    leaves = rec["layout"][FULL_T]["leaves"]
    print(f"   the full request: {leaves:,d} leaves, each lookup over its domain's padded side, where section 3 of the "
          f"note counts {counted:,d} lookups, inside the boxes: {leaves / counted:.2f} times (derived)")

    print("== 3. R of the whole weights file (measured)")
    root = rec["root"][-1]
    ru = rec["rusage"].get("root", {})
    # Since milestone M28 R is made by streaming (`streamed=yes`), and its line gives the elements as their log.
    elements = int(root["elements"]) if "elements" in root else 1 << int(root["log_n"])
    how = ", by streaming from the mapped file, and saved" if root.get("streamed") == "yes" else ""
    print(f"   R = {r_hex}: {elements:,d} elements, committed in {float(root['commit_s']):.2f} s{how}; peak "
          f"{ru.get('maximum resident set size', 0) / 1e9:.2f} GB resident")

    print("== 4. the control: M15's slice at 1,024 positions proved again just before the full request (measured)")
    ctl = float(rec["prove"][CONTROL_T]["request_s"])
    was = float(M15.parse(M15.Q35_RECORD)["prove"][CONTROL_T]["request_s"])
    print(f"   {ctl:.3f} s here; {was:.3f} s in {os.path.relpath(M15.Q35_RECORD, ROOT)}: {ctl / was:.2f} times, the "
          f"same slice on the same laptop")

    print(f"== 5. the full request on the laptop's CPU, at a piece of 2^{FULL_PIECE} (measured; it predicts no GPU)")
    p, ru, s = rec["mprove"][fk], rec["rusage"][("request", FULL_T, FULL_PIECE)], rec["sizes"][fk]
    req = float(p["request_s"])
    print(f"   the witness {float(p['witness_s']):.1f} s, the proof {float(p['proof_s']):.1f} s: the request "
          f"{req:.1f} s = {req / 60:.1f} minutes = {req / ctl:.1f} times the control (derived); R committed once a "
          f"model in {float(p['commit_R_s']):.2f} s; {p['threads']} threads; the proof {int(p['proof_bytes']):,d} "
          f"bytes, verified natively in {float(p['verify_native_s']):.3f} s")
    fr = rec["free"][f"request{FULL_T}"]
    free = (int(fr["pages_free"]) + int(fr["pages_inactive"]) + int(fr["pages_speculative"])) * page
    print(f"   before it the machine left {free / 1e9:.2f} GB free, inactive or speculative, with {fr['swap_used']} of "
          f"swap in use; its peak memory: {ru.get('peak memory footprint', 0) / 1e9:.2f} GB of footprint and "
          f"{ru.get('maximum resident set size', 0) / 1e9:.2f} GB resident (/usr/bin/time -l; resident counts the "
          f"pages of the mapped files); the machine's swap-outs over it: {swapped(rec, f'request{FULL_T}') / 1e9:.2f} GB")
    print(f"   {s['domains']} domains, {s['products']} products, {int(s['leaves']):,d} leaves of lookups in "
          f"{s['arguments']} arguments, {s['cut_sumchecks']} sumchecks of cut domains; the request "
          f"{int(s['request_used']):,d} elements (2^{s['request_log_n']}, {s['request_columns']} columns), R "
          f"{int(s['r_used']):,d}; exceptions {s['exceptions']} (2^{s['log_e']} rows); rows of the tables used: ranges "
          f"{int(s['rows_used_range']):,d}, GELU {int(s['rows_used_gelu']):,d}, the small table "
          f"{s['rows_used_small']}, EXP {int(s['rows_used_exp']):,d}")
    disk = store_bytes(rec, fk)
    print(f"   the mapped files: the request's cells, {int(p['cells_elements']):,d} elements, and the products' outputs, "
          f"{int(p['outputs_elements']):,d}, at {ELEMENT} bytes an element: {disk / 1e9:.1f} GB on disk while the "
          f"prover runs (derived)")
    print(f"   the values the sumchecks over domains give: the zero-checks {int(s['zero_values']):,d}, the "
          f"{s['cut_sumchecks']} sumchecks of cut domains {int(s['cut_values']):,d}, those of the inputs their lookups "
          f"read, where every input but a product's output would be {int(s['cut_values_every_input']):,d} (counted by "
          f"the prover on its statement)")
    cols, log_n = int(s["request_columns"]), int(s["request_log_n"])
    print(f"   never held whole (derived): the request's codeword at rate 1/2, {cols} columns of 2^{HEIGHT_LOG + 1} "
          f"elements, {cols * 2 ** (HEIGHT_LOG + 1) * ELEMENT / 1e9:.1f} GB, hashed eight columns at a time; the "
          f"batching's vector in the extension, 2^{log_n} elements, {2 ** log_n * EXT / 1e9:.1f} GB, streamed column "
          f"by column until it is folded to 2^{HOLD}, {2 ** HOLD * EXT / 1e9:.2f} GB")
    plan, proj = projection(FULL_PIECE)
    ours = measured_phases(rec, fk)
    print(f"   by phase, measured beside the plan's projection at 2^{FULL_PIECE} (model/item14_plan.py, from M15's "
          f"slice; projected):")
    for name, _ in PLAN_PHASES:
        print(f"      {name:<26} {ours[name]:8.1f} s measured, {proj[name]:8.1f} s projected, "
              f"{ours[name] / proj[name]:6.2f} times")
    tot_m, tot_p = sum(ours.values()), sum(proj.values())
    print(f"      {'in all':<26} {tot_m:8.1f} s measured, {tot_p:8.1f} s projected, {tot_m / tot_p:6.2f} times")
    print(f"   the plan's arguments at 2^{FULL_PIECE}: {plan['arguments']} (projected, section 3's lookups in boxes); "
          f"the statement's: {s['arguments']} (derived, each lookup over its domain's padded side)")
    lookups_s = sum(rec["mphase"][fk + (o,)] for o in LOOKUP_PHASES)
    proof_s = float(p["proof_s"])
    saved = lookups_s * (1 - counted / int(s["leaves"]))
    print(f"   the lookup phases ({', '.join(LOOKUP_PHASES)}) took {lookups_s:.1f} s of the proof's {proof_s:.1f} s "
          f"({lookups_s / proof_s:.0%}); if their time is in proportion to the leaves (an assumption: each argument is "
          f"padded to a power of two), leaves laid box by box, as section 3 counts the lookups, would take "
          f"{saved:.1f} s less, {saved / proof_s:.0%} of the proof (derived)")

    print("== 6. the full request's verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)")
    rate = M13.machine3()[P.MODEL][0]
    small_proof = B.smallest_proof()
    g = rec["guest"][fk]
    reported, total = guest_total(rec, fk)
    print(f"   one tree an argument (Q35), a domain whose lookups are more than a piece cut across arguments, a piece of "
          f"2^{FULL_PIECE}, {s['arguments']} arguments: " + "; ".join(f"{x['stage']} {int(x['gas_of_stage']):,d}"
                                                                     for x in g))
    print(f"      in all {reported:,d} PGU reported, {int(g[-1]['cycles']):,d} cycles, {int(g[-1]['poseidon2']):,d} "
          f"calls of Poseidon2; with the input rows SP1's report leaves out ({input_bytes(rec, fk):,d} bytes at "
          f"{V.omitted_per_byte():.3f} PGU a byte, derived): {total:,.0f} PGU = {V.sci(total)}, "
          f"{total / V.BANDS[0]:.2f} of D-024's line ({V.sci(V.BANDS[0])} PGU), in this form and at this piece; the "
          f"claim's stage, which builds GPT-2's statement, {int(g[1]['gas_of_stage']) / total:.0%} of it")
    print(f"      the plan's projection at 2^{FULL_PIECE}: {plan['gas']:,.0f} PGU = {V.sci(plan['gas'])}, the proof "
          f"{plan['bytes'] / 1e6:.2f} MB (projected); measured {total / plan['gas']:.2f} times it, the proof "
          f"{int(p['proof_bytes']) / plan['bytes']:.2f} times")
    print(f"      SP1's own part at M12's rate (projected, a time of M12's third machine): "
          f"{small_proof + total * rate:.2f} s")
    z = zero_checks(rec, fk)
    print(f"   the zero-checks (Q36), with the {s['cut_sumchecks']} sumchecks of cut domains in the same stage: "
          f"{z['measured']:,d} PGU measured, {z['measured'] / total:.1%} of the guest's gas; section 4's price at "
          f"2^{FULL_PIECE}, {z['rounds']:,d} rounds of degree {B.ZERO_DEGREE} at M15's unit after Q35 "
          f"(model/stage4_b.py): {z['price']:,.0f} PGU (derived); measured over price {z['measured'] / z['price']:.2f}, "
          f"where M17 measured " + " and ".join(f"{r:.2f} for one block at {t:,d} positions" for t, r in z["block"]))
    third = ("the SHA-256 of GPT-2 124M's description, descriptions/gpt2-124m.txt" if described(rec)
             else "the nine sizes")
    print(f"   public values: the claim's {int(rec['claim'][fk]['claim_bytes'])} bytes as this script encodes SPEC-0001's "
          f"section 10 again from the request file and R, then C and {third} "
          f"({int(rec['public'][fk]['public_values_bytes'])} bytes)")

    print(f"== 7. M18's request at a piece of 2^{SMALL_PIECE}, which cuts the logits across arguments (measured)")
    p2, s2 = rec["mprove"][sk], rec["sizes"][sk]
    reported2, total2 = guest_total(rec, sk)
    print(f"   {s2['arguments']} arguments, {s2['cut_sumchecks']} sumchecks of cut domains; the request "
          f"{float(p2['request_s']):.2f} s; the proof {int(p2['proof_bytes']):,d} bytes, accepted natively and by the "
          f"guest: {reported2:,d} PGU reported, {total2:,.0f} PGU with the input rows")

    print(f"== 8. the tamper cases (measured: natively and in the guest, on M18's request at a piece of 2^{SMALL_PIECE})")
    made, refused = int(rec["tamper_total"][-1]["made"]), int(rec["tamper_total"][-1]["refused"])
    print(f"   {refused} of {made} refused, each with exit code 1, no public values, and its message and file word for "
          f"word")
    for c in rec["tamper"]:
        print(f"   {int(c['case']):>2} {c['name']}: {c['change']}: {c['location']}, {c['message']!r}")
    print("   A refused case shows that this change was refused, and nothing about changes that were not tried")
    return rec


if __name__ == "__main__":
    main(sys.argv[1:])
