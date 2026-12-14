#!/usr/bin/env python3
"""Figures of milestone M15: build B's first slice (plan/ROADMAP.md, item 12; docs/07-stage4-build-b.md,
section 8).

Run: python3 -I model/m15_slice.py [RECORD]

RECORD is research/runs/M15-exit-test.md by default, or the log of scripts/m15-exit-test.sh. The script reads
its RESULT lines and the peak memory /usr/bin/time printed for each run of the prover, and stops if a figure is
missing, is there twice with other figures, or does not hold with another (a stage's gas that is not the
difference of two runs, a per-unit figure that is not its runs' difference over its units, a proof for
another R than the weights file's).

What it gives, in this order:

1. The run: the machine, the guest program and its verifying key, R from the weights file.
2. The CPU prover at 16 and 1,024 positions (measured, on the machine of the record): the time of each phase,
   of a request and of R's commitment (made once a model), the peak memory, the proof's bytes.
3. The verifier as SP1's guest (measured: SP1 6.10.0's executor with gas estimation on): the prover gas of
   each stage, as the difference of a run that stops after it and one that stops before it. SP1's report
   leaves out the rows that initialise and finalise each word of the input; they are added for every byte of
   the proof as model/m14_verifier.py adds them (derived), so that the total stands beside the prediction.
4. The units of the guest, each from two runs (measured), against M14's (model/m14_verifier.py): the stop rule
   of section 8, "a unit of the guest measured at more than twice M14's unit cost in the same field", on the
   units M14 measured. A fold and a leaf, which M14 did not measure, are set beside the price section 4 of
   model/stage4_b.py gave them, and printed apart from the rule.
5. The prover's own counts for one proof (measured with the feature `count`, a run of its own with the
   stand-in permutation, whose calls are as many as SP1's), by phase, and per unit of the work each phase
   does (derived). model/stage4_b.py takes them in place of its old assumptions.
6. The tamper cases: made and refused, each with its message and file (measured).

No security claim: a refused tamper case shows that this change was refused, and nothing about changes that
were not tried. The prover's time is of a CPU and predicts no GPU. Nothing here compares this prover with
another system.
"""
import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M15-exit-test.md")
# The same exit test run again after the two cheaper forms of the slice's verifier (docs/05-open-questions.md,
# Q34): its units and its guest's gas as the verifier now is. model/stage4_b.py derives section 4 again from it.
RERUN_RECORD = os.path.join(ROOT, "research", "runs", "M15-q34-rerun.md")
# The exit test run a third time, after the prover's parallel sums were joined with no zero to start from
# (research/log.md, 8 Dec 2026): its count of additions in the extension no longer depends on how the threads
# split the work. The verifier is that of RERUN_RECORD and the prover's other counts those of DEFAULT_RECORD
# (after_review() holds it to both). model/stage4_b.py and model/m16_cards.py take the prover's counts from it.
COUNTS_RECORD = os.path.join(ROOT, "research", "runs", "M15-review-rerun.md")
# The exit test run a fourth time, after Q35 (docs/05-open-questions.md): the lookup argument as one tree over
# every lookup and every table, and the batching's products over the high variables shared between segments. Its
# guest, its lookup stage and its batching are new; the prover's other work is that of COUNTS_RECORD (after_q35()
# holds it to it). model/stage4_b.py derives section 4 again from it.
Q35_RECORD = os.path.join(ROOT, "research", "runs", "M15-q35-rerun.md")
# The phases of the prover that Q35 changed: the lookup argument, and the native verification, which runs the
# verifier.
Q35_PHASES = ("lookup argument", "verification, natively")
# The challenge that tags the tables (crates/tensor/prove/src/prover.rs, `eps`) is drawn after gamma and delta, before
# the lookup argument's phase begins: one more call of Poseidon2 in the commitment of the request.
Q35_CHALLENGES = {"commitment of the request": 1}
UNIT_DRIFT = 5e-3
# By how much of itself a count of additions in the extension may differ between two records made before that
# change (what the threads' split moved it by), and by how much of itself it may be lower after it (each part
# of a split sum no longer adds a zero): the three records differ by under a fifth of the second bound.
DRIFT = 1e-5
FEWER = 1e-3


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


V = load("m14_verifier")

SIZES = (16, 1024)                     # positions of the two runs of section 8
STAGES = ("read", "claim", "lookup argument", "zero-check", "matrix product", "batching",
          "opening of the request", "opening of R")
PHASES = ("witness", "commitment of the request", "commitment of the weights", "lookup argument", "zero-check",
          "matrix product", "batching", "opening of the request", "opening of R", "verification, natively")
KINDS = ("base_mul", "base_add", "ext_mul", "ext_base_mul", "ext_add", "sha_bytes", "sha_blocks", "poseidon2",
         "butterfly")
# The units of `tensor units` (crates/tensor-host/src/units.rs), and the M14 unit each is held to.
UNITS = ("kind=round degree=2", "kind=round degree=3", "kind=round degree=5", "kind=round degree=6",
         "kind=path depth=20", "kind=path depth=24", "kind=leaf-row columns=1", "kind=leaf-row columns=4",
         "kind=leaf-row columns=256", "kind=leaf-pair", "kind=fold", "kind=multiply-add")
TAMPER_ROWS = 14
ELEMENT_BYTES = 8                      # an element of Goldilocks
FIELD = "gl2"                          # the slice's field, as M14 names it
SHA_BLOCK, SHA_PAD = 64, 9             # SHA-256 takes blocks of 64 bytes; a message ends with at least 9 more
D_PADDED, F_ROWS, D_ROWS = 1024, 3072, 768   # product 5: inner dimension padded, and FC_W's shape

RE_PAIR = re.compile(r'(\w+)=("[^"]*"|\S+)')
RE_TIME = re.compile(r"^\s*(\d+)\s+(maximum resident set size|peak memory footprint)$")
RE_REAL = re.compile(r"^\s*([\d.]+) real\s")


def fields(line):
    out = {}
    for k, v in RE_PAIR.findall(line):
        out[k] = v[1:-1] if v.startswith('"') else v
    return out


def number(v):
    return float(v) if any(c in v for c in ".e") else int(v)


def parse(path):
    """Every RESULT line of a record or a log, by kind, and the peak memory of each run of the prover."""
    rec = {"program": [], "root": [], "data": {}, "phase": {}, "prove": {}, "values": {}, "guest": {}, "public": {},
           "counts": {}, "sizes": {}, "tamper": [], "tamper_total": None, "units": {}, "rusage": {},
           "machine": {}}
    proving = None
    machine_cmd = None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("$ "):
                m = re.search(r"tensor prove \S*slice-(\d+)\.bin", line)
                proving = int(m.group(1)) if m else None
                machine_cmd = line[2:].strip()
                continue
            if machine_cmd in ("sysctl -n machdep.cpu.brand_string", "sysctl -n hw.ncpu", "sysctl -n hw.memsize",
                               "sw_vers -productVersion", "uname -srm", "nproc"):
                rec["machine"].setdefault(machine_cmd, line.strip())
                machine_cmd = None
                continue
            if proving is not None:
                m = RE_TIME.match(line)
                if m:
                    rec["rusage"].setdefault(proving, {})[m.group(2)] = int(m.group(1))
                    continue
                m = RE_REAL.match(line)
                if m:
                    rec["rusage"].setdefault(proving, {})["real"] = float(m.group(1))
                    continue
            if not line.startswith("RESULT "):
                continue
            kind = line.split()[1]
            f_ = fields(line)
            if kind == "program":
                rec["program"].append((int(f_["bytes"]), f_["sha256"], f_["vkey"]))
            elif kind == "root":
                rec["root"].append(f_)
            elif kind == "data":
                put(rec["data"], int(f_["T"]), f_, path)
            elif kind == "phase":
                put(rec["phase"], (int(f_["T"]), f_["phase"]), float(f_["seconds"]), path)
            elif kind == "prove":
                put(rec["prove"], int(f_["T"]), f_, path)
            elif kind == "values":
                put(rec["values"], int(f_["T"]), f_, path)
            elif kind == "guest" and "public_values" in f_:
                rec["public"].setdefault("runs", []).append(f_)
            elif kind == "guest":
                rec["guest"].setdefault("runs", []).append(f_)
            elif kind == "counts":
                put(rec["counts"], (int(f_["T"]), f_["phase"]), {k: int(f_[k]) for k in KINDS}, path)
            elif kind == "sizes":
                put(rec["sizes"], int(f_["T"]), {k: number(v) for k, v in f_.items()}, path)
            elif kind == "tamper" and "case" in f_:
                rec["tamper"].append(f_)
            elif kind == "tamper":
                rec["tamper_total"] = (int(f_["made"]), int(f_["refused"]))
            elif kind == "unit":
                label = f"kind={f_['kind']}" + "".join(f" {k}={f_[k]}" for k in ("degree", "depth", "columns")
                                                       if k in f_)
                run = {k: int(f_[k]) for k in ("units", "cycles_0", "gas_0", "cycles_n", "gas_n", "poseidon2_n",
                                               "sha_compress_n")}
                own = (run["gas_n"] - run["gas_0"]) / run["units"]
                if abs(own - float(f_["gas_per_unit"])) > 0.0005 + 1e-9:
                    raise SystemExit(f"{path}: {label}: gas_per_unit={f_['gas_per_unit']} is not its runs' "
                                     f"difference over its units, {own:.3f}")
                if f_["exit"] != "0/0":
                    raise SystemExit(f"{path}: {label}: exit codes {f_['exit']}")
                put(rec["units"], label, run, path)
            else:
                raise SystemExit(f"{path}: a RESULT line this script does not read: {line[:100]}")
    # The guest's runs come in order, one size after the other: eight stops each.
    runs = rec["guest"].pop("runs", [])
    publics = rec["public"].pop("runs", [])
    if len(runs) != len(SIZES) * len(STAGES) or len(publics) != len(SIZES):
        raise SystemExit(f"{path}: {len(runs)} runs of the guest and {len(publics)} public values; "
                         f"{len(SIZES) * len(STAGES)} and {len(SIZES)} are expected")
    for k, t in enumerate(SIZES):
        rec["guest"][t] = [{key: number(v) if key not in ("stage",) else v for key, v in r.items()}
                           for r in runs[k * len(STAGES):(k + 1) * len(STAGES)]]
        rec["public"][t] = publics[k]["public_values"]
    return rec


def after_review(path, rec, now):
    """The record of the exit test after the review's change to the prover's sums, parsed, checked and held to
    the two before it. The verifier did not change: the guest program, its stages' gas and cycles, its units,
    the sizes and the proofs are those of `now` (the record after Q34). The prover's work did not change: every
    count is that of `rec` (M15's record), except the additions in the extension, which a sum that starts from
    no zero can only make fewer, and by no more than FEWER of themselves. The opening of R is the same work at
    every size, and now has the same count."""
    new = parse(path)
    check(new, path)

    def differs(what):
        raise SystemExit(f"{path}: {what} differ from the record after Q34; the verifier was not to change")

    if set(new["program"]) != set(now["program"]):
        differs("the guest program or its key")
    if new["units"] != now["units"]:
        differs("the units of the guest")
    if new["tamper"] != now["tamper"] or new["tamper_total"] != now["tamper_total"]:
        differs("the tamper cases")
    for t in SIZES:
        if [(g["gas"], g["cycles"], g["poseidon2"]) for g in new["guest"][t]] != \
                [(g["gas"], g["cycles"], g["poseidon2"]) for g in now["guest"][t]]:
            differs(f"the guest's stages at {t:,d} positions")
        if new["sizes"][t] != now["sizes"][t] or new["public"][t] != now["public"][t]:
            differs(f"the sizes or the public values at {t:,d} positions")
        for phase in PHASES:
            a, b = new["counts"][t, phase], rec["counts"][t, phase]
            if any(a[k] != b[k] for k in KINDS if k != "ext_add") or not 0 <= b["ext_add"] - a["ext_add"] <= \
                    FEWER * max(b["ext_add"], 1):
                raise SystemExit(f"{path}: the prover's counts ({phase}, {t:,d} positions) are not those of M15's "
                                 "record with the additions in the extension equal or a little fewer")
    if len({new["counts"][t, "opening of R"]["ext_add"] for t in SIZES}) != 1:
        raise SystemExit(f"{path}: the opening of R has other counts at the two sizes; its work is the same")
    return new


def after_q35(path, counted, before):
    """The record of the exit test after Q35, parsed, checked and held to the two before it. The prover's work
    outside the lookup argument did not change: its counts are those of `counted` (the run after the review) in
    every phase but Q35_PHASES, exactly, since that run's counts no longer depend on the threads. The data, the
    commitments (their roots in the public values) and the guest's units are those of `before` (the record after
    Q34). The tamper cases are the same rows, each made and refused."""
    new = parse(path)
    check(new, path)
    for t in SIZES:
        for phase in PHASES:
            want = dict(counted["counts"][t, phase])
            want["poseidon2"] += Q35_CHALLENGES.get(phase, 0)
            if phase not in Q35_PHASES and new["counts"][t, phase] != want:
                raise SystemExit(f"{path}: the prover's counts ({phase}, {t:,d} positions) are not those of the run "
                                 "after the review; Q35 changed only the lookup argument and the verifier")
        if new["public"][t] != before["public"][t] or new["data"][t] != before["data"][t]:
            raise SystemExit(f"{path}: the data or the roots R and C at {t:,d} positions differ from the record after "
                             "Q34; Q35 changed no committed value")
    # The units' own code did not change, but the program around it did: the compiler may place it otherwise, and
    # a round took 2 cycles more in the run after Q35 (measured). Each unit may move by UNIT_DRIFT of itself.
    for label, run in before["units"].items():
        was, got = ((r["gas_n"] - r["gas_0"]) / r["units"] for r in (run, new["units"][label]))
        if abs(got - was) > UNIT_DRIFT * was:
            raise SystemExit(f"{path}: the unit {label} measured {got:,.1f} PGU against {was:,.1f} after Q34; its "
                             "code did not change")
    rows = lambda r: [c["row"] for c in r["tamper"]]                          # noqa: E731
    if rows(new) != rows(before) or new["tamper_total"] != before["tamper_total"]:
        raise SystemExit(f"{path}: the tamper cases are not the rows and the count of the record after Q34")
    return new


def put(d, key, value, path):
    if key in d and d[key] != value:
        raise SystemExit(f"{path}: {key} is there twice, with other figures")
    d[key] = value


def check(rec, path="the record"):
    """Every figure the exit test asks for is there and holds with the others."""
    if len(set(rec["program"])) != 1:
        raise SystemExit(f"{path}: {len(set(rec['program']))} guest programs; one is expected")
    if len({r["R"] for r in rec["root"]}) != 1:
        raise SystemExit(f"{path}: no R, or more than one, from the weights file")
    r = rec["root"][0]["R"]
    for t in SIZES:
        for what in ("data", "prove", "values", "sizes"):
            if t not in rec[what]:
                raise SystemExit(f"{path}: no RESULT {what} line at {t} positions")
        p = rec["prove"][t]
        if p["R"] != r or p["accepted"] != "yes" or p["u_equal"] != "yes" or rec["data"][t]["u_checked"] != "yes":
            raise SystemExit(f"{path}: the proof at {t} positions is not accepted for the R of the weights file, "
                             f"or its u is not crates/model's")
        if rec["public"][t] != r + p["C"]:
            raise SystemExit(f"{path}: the guest's public values at {t} positions are not R and C")
        g = rec["guest"][t]
        if [x["stop"] for x in g] != list(range(len(STAGES))) or [x["stage"] for x in g] != list(STAGES):
            raise SystemExit(f"{path}: the guest's stages at {t} positions are not those of the verifier")
        for k, x in enumerate(g):
            before = g[k - 1]["gas"] if k else 0
            if x["exit"] != 0 or x["gas_of_stage"] != x["gas"] - before:
                raise SystemExit(f"{path}: stage {k} at {t} positions: exit code {x['exit']}, or its gas is not "
                                 f"the difference of two runs")
            if x["public_values_bytes"] != (2 * 32 if k == len(STAGES) - 1 else 0):
                raise SystemExit(f"{path}: stage {k} at {t} positions committed {x['public_values_bytes']} bytes")
        for ph in PHASES:
            if (t, ph) not in rec["counts"]:
                raise SystemExit(f"{path}: no counts of the phase {ph!r} at {t} positions")
        # The guest's lines carry no size: they are taken in order. The whole run's calls of Poseidon2 are those
        # of the native verification of the same proof, which is counted under its size.
        native = rec["counts"][t, PHASES[-1]]["poseidon2"]
        if g[-1]["poseidon2"] != native:
            raise SystemExit(f"{path}: the guest's whole run at {t} positions made {g[-1]['poseidon2']:,d} calls of "
                             f"Poseidon2 and the native verification {native:,d}: the guest's runs are not of "
                             f"this size")
        if rec["sizes"][t]["proof_bytes"] != int(p["proof_bytes"]):
            raise SystemExit(f"{path}: the counting run's proof at {t} positions is not the timed run's size")
        if t not in rec["rusage"] or "maximum resident set size" not in rec["rusage"][t]:
            raise SystemExit(f"{path}: no peak memory of the prover at {t} positions")
    missing = [u for u in UNITS if u not in rec["units"]]
    if missing:
        raise SystemExit(f"{path}: no unit {missing[0]}")
    made, refused = rec["tamper_total"] or (0, 0)
    rows = {c["row"] for c in rec["tamper"]}
    if made != len([c for c in rec["tamper"] if c.get("made") != "no"]) or refused != made \
            or rows != {str(k) for k in range(1, TAMPER_ROWS + 1)}:
        raise SystemExit(f"{path}: the tamper cases: {refused} of {made} refused, rows {sorted(rows)}")
    for c in rec["tamper"]:
        if c.get("made") == "no":
            raise SystemExit(f"{path}: tamper case {c['case']} was not made: {c['change']}")
        if c["refused"] != "yes" or c["exit"] != "1" or c["public_values_bytes"] != "0" \
                or c["message"] != c["expected"] or c["native"] != c["expected"]:
            raise SystemExit(f"{path}: tamper case {c['case']} is not refused as it should be")


# ---- 1. the run ----

def machine(rec):
    m = rec["machine"]
    if "sysctl -n machdep.cpu.brand_string" in m:
        mem = int(m["sysctl -n hw.memsize"])
        kernel, release, arch = m["uname -srm"].split()        # as the records of M0 and M1 name the machine
        return (f"{m['sysctl -n machdep.cpu.brand_string']}, {m['sysctl -n hw.ncpu']} cores, "
                f"{mem / 2**30:.0f} GB of memory (`hw.memsize` {mem:,d} bytes); macOS {m['sw_vers -productVersion']} "
                f"({kernel} {release}), {arch}")
    return f"{m.get('nproc', '?')} cores ({m.get('uname -srm', '?')})"


# ---- 3. the guest ----

def omitted(nbytes):
    """Prover gas of the input rows SP1's report leaves out, for a proof of `nbytes` bytes (derived)."""
    return nbytes * V.omitted_per_byte()


def guest_items(rec, t):
    """{item of model/stage4_b.py's verifier: PGU measured}, the stages added up as the items count them."""
    g = {x["stage"]: x["gas_of_stage"] for x in rec["guest"][t]}
    return {
        "the claim read and committed": g["read"] + g["claim"],
        "lookup arguments": g["lookup argument"],
        "zero-checks": g["zero-check"],
        "matrix-product sumchecks": g["matrix product"],
        "batching sumchecks and evaluation claims": g["batching"],
        "openings": g["opening of the request"] + g["opening of R"],
        "the proof's input rows left out of SP1's report": omitted(int(rec["prove"][t]["proof_bytes"])),
    }


def guest_total(rec, t):
    return sum(guest_items(rec, t).values())


# ---- 4. the units ----

def units(rec):
    """{name: PGU} of the guest's units (derived from the runs: their difference over the units)."""
    g = {label: (r["gas_n"] - r["gas_0"]) / r["units"] for label, r in rec["units"].items()}
    u = {("round", d): g[f"kind=round degree={d}"] for d in (2, 3, 5, 6)}
    u.update({
        ("path", 20): g["kind=path depth=20"], ("path", 24): g["kind=path depth=24"],
        ("leaf_row", 1): g["kind=leaf-row columns=1"], ("leaf_row", 4): g["kind=leaf-row columns=4"],
        ("leaf_row", 256): g["kind=leaf-row columns=256"],
        "leaf_pair": g["kind=leaf-pair"], "fold": g["kind=fold"], "multiply_add": g["kind=multiply-add"],
    })
    u["level"] = (u["path", 24] - u["path", 20]) / 4
    u["path_fixed"] = u["path", 20] - 20 * u["level"]
    # A row's leaf: a part of its own, a part a block of SHA-256 and a part a byte of the row, from the three
    # widths measured (one block at 1 and 4 columns, 33 at 256), three equations for three parts (derived).
    (b1, b4, b256), (n1, n4, n256) = ((sha_blocks(c) for c in (1, 4, 256)), (ELEMENT_BYTES * c for c in (1, 4, 256)))
    u["leaf_byte"] = (u["leaf_row", 4] - u["leaf_row", 1]) / (n4 - n1)
    u["leaf_block"] = (u["leaf_row", 256] - u["leaf_row", 4] - (n256 - n4) * u["leaf_byte"]) / (b256 - b4)
    u["leaf_fixed"] = u["leaf_row", 1] - b1 * u["leaf_block"] - n1 * u["leaf_byte"]
    if (b1, b4, b256) != (1, 1, 33):
        raise SystemExit("the blocks of SHA-256 of a row are not 1, 1 and 33 at 1, 4 and 256 columns")
    sha = {c: rec["units"][f"kind=leaf-row columns={c}"]["sha_compress_n"] for c in (1, 4, 256)}
    for c, n in ((1, 1000), (4, 1000), (256, 250)):
        if sha[c] - 1 != n * sha_blocks(c):          # one call of the precompile is the program's own
            raise SystemExit(f"the guest's calls of SHA-256 at {c} columns are not {sha_blocks(c)} a leaf")
    return u


def sha_blocks(columns):
    """Blocks of SHA-256 in a row of `columns` elements of Goldilocks."""
    return -(-(ELEMENT_BYTES * columns + SHA_PAD) // SHA_BLOCK)


def leaf_row(u, columns):
    """The guest's leaf of a row of `columns` elements (derived from the three widths measured)."""
    return u["leaf_fixed"] + sha_blocks(columns) * u["leaf_block"] + ELEMENT_BYTES * columns * u["leaf_byte"]


def m14_round(m, degree):
    r2, r3 = m["round", FIELD, 2, "poseidon2"], m["round", FIELD, 3, "poseidon2"]
    return r2 + (degree - 2) * (r3 - r2)


# The units section 8's stop rule names: "a round, a path, an element folded", each against "M14's unit cost in
# the same field". The rule is evaluated on the units M14 measured: its rounds, its paths, a level, and its
# multiply-add, which is M14's unit of an element folded (model/m14_verifier.py, opening: `fold * mul`). M14
# measured no fold of a pair and no leaf: those are set beside the price section 4 first gave them, which for
# the fold was two of M14's multiply-adds where a fold takes about six reduced products, and are printed apart.
NAMED = ("a sumcheck round", "a Merkle path", "a level", "a multiply-add")

# Words of input that the measured run of the multiply-add reads for the first time, an element, here and in
# M14's unit: the slice's run without the measured thing reads no input, so its unit holds the coefficient's two
# words and the value's one; both of M14's runs of its inner product build the table, so only the value is new to
# its product (spike/m14/guest/src/main.rs at commit cc8f146, steps 2 and 3).
FIRST_READ = (3, 1)


def first_read_word():
    """Prover gas of a word of memory that a shard touches for the first time: one row of MemoryLocal and two of
    Global (research/evidence/sp1-findings.md, H16), each priced as model/m0_sp1.py prices a row (derived)."""
    M0 = V.M0
    return M0.pgu(M0.COLS["MemoryLocal"] + 2 * M0.COLS["Global"],
                  M0.CONSTRAINTS["MemoryLocal"] + 2 * M0.CONSTRAINTS["Global"])


def against_m14(u, m):
    """[(unit, M15's PGU, the price M14 gives it, what that price is)]: M14's own unit where it measured one
    (same field, same transcript), else the price model/stage4_b.py's opening gave it from M14's units."""
    mul = m["multiply_add", FIELD, V.LARGE]
    leaf_m14 = lambda columns: columns * ELEMENT_BYTES * m["byte", "sha256", V.BIG] + 2 * m["perm"]
    pair_words = 2 * V.LIMBS[FIELD]                      # two elements of the extension, each LIMBS words
    return [
        ("a sumcheck round of degree 2", u["round", 2], m["round", FIELD, 2, "poseidon2"], "M14's unit"),
        ("a sumcheck round of degree 3", u["round", 3], m["round", FIELD, 3, "poseidon2"], "M14's unit"),
        ("a sumcheck round of degree 5", u["round", 5], m14_round(m, 5),
         "M14's degrees 2 and 3 continued in a straight line, as model/stage4_b.py did"),
        ("a sumcheck round of degree 6", u["round", 6], m14_round(m, 6), "the same"),
        ("a Merkle path of depth 20", u["path", 20], m["path", "poseidon2", 20], "M14's unit"),
        ("a Merkle path of depth 24", u["path", 24], m["path", "poseidon2", 24], "M14's unit"),
        ("a level of a path", u["level"], m["level", "poseidon2"], "M14's unit"),
        ("a multiply-add, an element of the extension by one of the base field", u["multiply_add"], mul,
         "M14's unit: an inner product that reduces once at its end"),
        ("a fold of a pair of the extension, its two values read", u["fold"], 2 * mul,
         "the price section 4 first gave a fold, two of M14's multiply-adds; M14 measured no fold"),
        ("a leaf of a row of one element", u["leaf_row", 1], leaf_m14(1),
         "the price in model/stage4_b.py: its bytes at M14's SHA-256 a byte, two calls of Poseidon2"),
        ("a leaf of a row of four elements", u["leaf_row", 4], leaf_m14(4), "the same"),
        ("a leaf of a row of 256 elements", u["leaf_row", 256], leaf_m14(256), "the same"),
        ("a leaf of a pair of the extension", u["leaf_pair"], -(-pair_words // V.SPONGE_RATE) * m["perm"],
         "the price in model/stage4_b.py: its words absorbed by Poseidon2"),
    ]


# ---- 5. the counts ----

def counts(rec, t):
    return {ph: rec["counts"][t, ph] for ph in PHASES}


def commitments(s):
    """The request's commitment and R's, at a size: (elements committed, elements of a column, rows of the
    codeword at rate 1/2, columns)."""
    cols_w = 1 << (s["weights_n"] - s["weights_h"])
    return ((s["request_cols"] << s["request_h"], 1 << s["request_h"], 2 << s["request_h"], s["request_cols"]),
            (cols_w << s["weights_h"], 1 << s["weights_h"], 2 << s["weights_h"], cols_w))


def check_commitment(c, elements, height, rows, columns, what):
    """A commitment's counts are those of its structure: h + 1 butterflies and h/2 additions (the Moebius
    transform) an element committed, each row's bytes in whole blocks of SHA-256, three calls of Poseidon2 a
    row (two take its digest in, one is a node of the tree; the tree has one node fewer than its rows, and
    the request's phase holds a few calls more)."""
    h = height.bit_length() - 1
    want = {"butterfly": (h + 1) * elements, "base_add": h * elements // 2,
            "sha_blocks": rows * sha_blocks(columns), "sha_bytes": rows * ELEMENT_BYTES * columns}
    for k, v in want.items():
        if c[k] != v:
            raise SystemExit(f"the commitment of {what}: {k} {c[k]:,d}, not {v:,d}")
    if abs(c["poseidon2"] - 3 * rows) >= 16:
        raise SystemExit(f"the commitment of {what}: {c['poseidon2']:,d} calls of Poseidon2 for {rows:,d} rows")


def per_unit(rec, t=SIZES[-1]):
    """The prover's counts a unit of the work of each phase (derived from the counts at `t` positions), as
    model/stage4_b.py takes them:

    - witness, zero-check: a cell of the request (its used elements);
    - lookup argument: a leaf (its lookups and its tables' rows);
    - matrix product: a weight of FC_W and an activation (the inner dimension padded to 1,024);
    - batching: an element committed, of both commitments (each padded to whole columns);
    - an opening: a part an element committed and a part an element of a column, from the two openings
      (the request's 4 columns of 2^24 and R's 1 of 2^23 at 1,024 positions): two equations a kind;
    - the commitments: their structure (check_commitment), with three calls of Poseidon2 a row.
    """
    c, s = counts(rec, t), rec["sizes"][t]
    (e_r, h_r, rows_r, cols_r), (e_w, h_w, rows_w, cols_w) = commitments(s)
    check_commitment(c["commitment of the request"], e_r, h_r, rows_r, cols_r, f"the request at {t:,d} positions")
    check_commitment(c["commitment of the weights"], e_w, h_w, rows_w, cols_w, "R")
    det = e_r * h_w - e_w * h_r
    if det == 0:
        raise SystemExit(f"at {t:,d} positions the two openings do not separate a part an element and a part a column")
    a, b = c["opening of the request"], c["opening of R"]
    per = lambda phase, n: {k: v / n for k, v in c[phase].items() if v}
    keep = lambda d: {k: v for k, v in d.items() if abs(v) > 1e-9}
    return {
        "witness": per("witness", s["request_used"]),
        "zero": per("zero-check", s["request_used"]),
        "lookup": per("lookup argument", s["lookups"] + s["table_rows"]),
        "product": per("matrix product", F_ROWS * D_ROWS + t * D_PADDED),
        "batching": per("batching", e_r + e_w),
        "open_element": keep({k: (a[k] * h_w - b[k] * h_r) / det for k in KINDS}),
        "open_column": keep({k: (e_r * b[k] - e_w * a[k]) / det for k in KINDS}),
        "poseidon2_row": 3,
    }


def predicted_counts(rec, t, per):
    """{phase: {kind: count}} at `t` positions from the counts a unit `per` (derived), for the phases they
    describe."""
    s = rec["sizes"][t]
    (e_r, h_r, _, _), (e_w, h_w, _, _) = commitments(s)
    times = lambda d, n: {k: v * n for k, v in d.items()}
    add = lambda x, y: {k: x.get(k, 0) + y.get(k, 0) for k in set(x) | set(y)}
    return {
        "witness": times(per["witness"], s["request_used"]),
        "zero-check": times(per["zero"], s["request_used"]),
        "lookup argument": times(per["lookup"], s["lookups"] + s["table_rows"]),
        "matrix product": times(per["product"], F_ROWS * D_ROWS + t * D_PADDED),
        "batching": times(per["batching"], e_r + e_w),
        "opening of the request": add(times(per["open_element"], e_r), times(per["open_column"], h_r)),
        "opening of R": add(times(per["open_element"], e_w), times(per["open_column"], h_w)),
    }


def phase_seconds(rec, t):
    return {ph: rec["phase"][t, ph] for ph in PHASES[:9] if (t, ph) in rec["phase"]}


def sci(x):
    return V.sci(x)


def main(argv):
    path = argv[0] if argv else DEFAULT_RECORD
    rec = parse(path)
    check(rec, path)
    m14 = V.unit_costs(V.parse(V.DEFAULT_RECORD)[0])
    size, sha, vkey = rec["program"][0]
    root = rec["root"][0]
    print("== 1. the run")
    print(f"   machine: {machine(rec)}")
    print(f"   the guest program crates/tensor-guest: {size:,d} bytes, SHA-256 {sha}; its verifying key {vkey}")
    print(f"   R from the weights file (SHA-256 {root['H']}): {root['R']}, over {int(root['elements']):,d} "
          f"elements; the id's SHA-256 {root['id_sha256']}; both proofs are for this R, and the guest's public "
          f"values at both sizes are this R and the request's root C")

    print("== 2. the CPU prover (measured, on the machine above; it predicts no GPU)")
    for t in SIZES:
        p, ru = rec["prove"][t], rec["rusage"][t]
        print(f"   {t:,d} positions: a request {float(p['request_s']):.2f} s (the witness "
              f"{float(p['witness_s']):.2f} s,"
              f" the proof {float(p['proof_s']):.2f} s); R committed once a model in {float(p['commit_R_s']):.2f} s;"
              f" {p['threads']} threads; the proof {int(p['proof_bytes']):,d} bytes, verified natively in "
              f"{float(p['verify_native_s']):.3f} s")
        foot = ru.get("peak memory footprint")
        print(f"      peak memory: {ru['maximum resident set size'] / 1e9:.2f} GB resident (/usr/bin/time -l)"
              + (f", {foot / 1e9:.2f} GB footprint (counts compressed pages)" if foot else "")
              + f"; the process's peak after R's commitment, before the witness: "
              f"{float(p['peak_rss_after_R_MB']) / 1e3:.2f} GB")
        print("      " + "; ".join(f"{ph} {s:.3f} s" for ph, s in phase_seconds(rec, t).items()))
        v = rec["values"][t]
        print(f"      the data: shifts {rec['data'][t]['shifts']}, FC_K {rec['data'][t]['FC_K']}; clamp flags "
              f"{v['flag_minus']} and {v['flag_plus']}; GELU's branches: below the table {v['branch_low']}, in it "
              f"{int(v['branch_table']):,d}, above it {v['branch_high']}; exceptions: 2^{p['log_e']} rows")

    print("== 3. the verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)")
    for t in SIZES:
        g = rec["guest"][t]
        print(f"   {t:,d} positions: " + "; ".join(f"{x['stage']} {x['gas_of_stage']:,d}" for x in g)
              + f"; in all {g[-1]['gas']:,d} PGU reported, {g[-1]['cycles']:,d} cycles, "
              f"{g[-1]['poseidon2']:,d} calls of Poseidon2")
        items = guest_items(rec, t)
        print(f"      with the input rows SP1's report leaves out ({int(rec['prove'][t]['proof_bytes']):,d} bytes "
              f"at {V.omitted_per_byte():.3f} PGU a byte, derived): {guest_total(rec, t):,.0f} PGU = "
              f"{sci(guest_total(rec, t))}")

    print("== 4. the units of the guest against M14's (measured; the stop rule of section 8)")
    u = units(rec)
    over, others = [], []
    for name, mine, theirs, what in against_m14(u, m14):
        ratio = mine / theirs
        flag = " OVER TWICE" if ratio > 2 else ""
        if ratio > 2:
            (over if name.startswith(NAMED) else others).append(f"{name} ({ratio:.2f} x)")
        print(f"   {name}: {mine:,.1f} PGU against {theirs:,.1f} ({what}): {ratio:.2f} x{flag}")
    w, (mine, theirs) = first_read_word(), FIRST_READ
    gap = u["multiply_add"] - m14["multiply_add", FIELD, V.LARGE]
    print(f"   the multiply-add's gap to M14's unit, {gap:.1f} PGU: its measured run reads {mine} words of input an "
          f"element for the first time and M14's {theirs}, at {w:.2f} PGU a word (a row of MemoryLocal and two of "
          f"Global, research/evidence/sp1-findings.md, H16), {(mine - theirs) * w:.1f} PGU; the rest "
          f"{gap - (mine - theirs) * w:.1f}")
    print(f"   a round of degree 5 (the zero-check): {u['round', 5]:,.1f} PGU; a leaf: {u['leaf_fixed']:,.1f} PGU and "
          f"{u['leaf_byte']:.2f} a byte of its row; the rest of a path: {u['path_fixed']:,.1f} PGU")
    print(f"   the stop rule, a unit over twice M14's: {'met, by ' + '; '.join(over) if over else 'not met'}"
          + (f". Over twice the price section 4 gave them, and not units M14 measured: {'; '.join(others)}"
             if others else ""))

    print("== 5. the prover's own counts for one proof (measured: the feature count, the stand-in permutation)")
    for t in SIZES:
        c = counts(rec, t)
        s = rec["sizes"][t]
        print(f"   {t:,d} positions: {s['request_used']:,d} cells of the request in {s['request_cols']} column(s) of "
              f"2^{s['request_h']}; {s['lookups']:,d} lookups and {s['table_rows']:,d} rows of tables; the weights "
              f"2^{s['weights_n']}")
        for ph in PHASES:
            print(f"      {ph:<28} " + " ".join(f"{k} {c[ph][k]:,d}" for k in KINDS if c[ph][k]))
    per = per_unit(rec)
    print(f"   the commitments' counts are those of their structure at both sizes and for R: h + 1 butterflies "
          f"and h/2 additions an element committed, each row in whole blocks of SHA-256, 3 calls of Poseidon2 a row")
    for t in SIZES[:-1]:
        request, weights = commitments(rec["sizes"][t])
        check_commitment(counts(rec, t)["commitment of the request"], *request, f"the request at {t:,d} positions")
        check_commitment(counts(rec, t)["commitment of the weights"], *weights, "R")
    print(f"   a unit of work, at {SIZES[-1]:,d} positions (derived; what model/stage4_b.py takes):")
    names = {"witness": "the witness, a cell", "zero": "the zero-check, a cell",
             "lookup": "the lookup argument, a leaf",
             "product": "the matrix product, a weight or an activation",
             "batching": "the batching, an element committed (both commitments)",
             "open_element": "an opening, an element committed", "open_column": "an opening, an element of a column"}
    for key, name in names.items():
        print(f"      {name:<54} " + " ".join(f"{k} {v:,.3f}" for k, v in per[key].items() if abs(v) > 5e-4))
    for t in SIZES[:-1]:
        pred = predicted_counts(rec, t, per)
        print(f"   the counts at {t:,d} positions from those a unit at {SIZES[-1]:,d}, over the counts measured "
              f"(1 is exact; the cells' mix differs between sizes):")
        for ph, d in pred.items():
            got = counts(rec, t)[ph]
            top = max(got.values())
            print(f"      {ph:<28} " + " ".join(f"{k} {d.get(k, 0) / got[k]:.3f}" for k in KINDS
                                              if got[k] > top / 100 and k in d))

    print("== 6. the tamper cases (measured: natively and in the guest, at 16 positions)")
    made, refused = rec["tamper_total"]
    print(f"   {refused} of {made} refused, over the {TAMPER_ROWS} rows of section 8's table; each with exit code 1, "
          f"no public values, and its message and file word for word")
    for c in rec["tamper"]:
        print(f"   {c['case']:>2} (row {c['row']:>2}) {c['change']}: {c['location']}, {c['message']!r}")
    print("   A refused case shows that this change was refused, and nothing about changes that were not tried")
    return {"rec": rec, "units": u, "over": over, "apart": others}


if __name__ == "__main__":
    main(sys.argv[1:])
