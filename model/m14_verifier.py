#!/usr/bin/env python3
"""Figures of milestone M14: the prover gas of verifying a tensor-style proof inside a guest (plan/ROADMAP.md,
item 11; plan/DECISIONS.md, D-024).

Run: python3 -I model/m14_verifier.py [RECORD]

RECORD is research/runs/M14-exit-test.md by default, or the log of scripts/m14-exit-test.sh (at commit cc8f146, with spike/m14). The script reads
its PROGRAM and RESULT lines, the 44 measurements of `m14 all` (spike/m14), and stops if one is missing, is
there twice with other figures, or did not make the calls of SP1's precompiles that its input asks for.

What is derived, in this order:

1. Unit costs. A RESULT line holds two runs of the guest of spike/m14 in SP1 6.10.0's executor with gas
   estimation on, one without the measured thing and one with N units of it (measured: cycles and prover gas
   as the executor reports them); a unit costs their difference over N (derived). From them: a level of a
   Merkle path and the rest of a path, from the paths of depth 20 and 24; a sumcheck round of degree 2 and 3
   with its transcript, in each of three fields; an element of an inner product with its table of
   challenges; a byte of a proof read, touched, or hashed. SP1's report leaves out the rows that initialise
   and finalise each word of the input (model/m0_sp1.py, "memory rows that the reported gas leaves out");
   their prover gas, as M0 derived it, is added for every byte of the proof the guest reads.

2. The counts of a full request, 512 + 512 tokens, of GPT-2 124M and of Gemma 3 270M, from their shapes
   (model/m1_products.py, model/designs.py, model/m10_gemma3.py): matrix-product claims and their sumcheck
   rounds; lookup claims by table, and the arguments that check them; the evaluation claims all of these
   leave on the committed tensors, and the openings that answer them. Two assumptions about batching, both
   printed (MAIN is the first):
   - batched: the products of all heads of a layer are one claim; each table is one lookup argument for
     the whole request; the evaluation claims on one commitment are reduced to one point by one sumcheck,
     so a request has two openings, one of the weights and one of the request's tensors;
   - not batched: one claim per head, one argument per table and layer (and one for the output head), one
     opening per evaluation claim.

3. Two opening costs, from the parameters of two polynomial commitments in SP1 6.10.0's own source
   (asserted: copied from the source and counted here by this script's reading of the two verifiers, see
   OPENINGS; nothing was reproduced): few queries, WHIR with the parameters of `big_beautiful_whir_config`;
   many queries, BaseFold with the parameters SP1's core prover uses. For one opening of a committed vector
   of 2^n elements of KoalaBear: the calls of Poseidon2, the field elements the verifier folds, the bytes.

4. The gas of verifying the request in the guest, item by item and in total; against the prover gas of the
   full request of milestone M12 (model/m12_stage2.py); in seconds at the prover-gas rate of that request on
   M12's third machine (model/m13_precompile.py), projected "if proving time follows prover gas"; and the
   band of D-024 each total falls in. Then what moves it: batching; trees and a transcript of SHA-256; the
   field; the size of the request's tensors; the tables evaluated in the guest; the model commitment of
   D-009 hashed in the guest for every request.

Grades: the runs are measured; the parameters of the two openings are asserted; the seconds are projected;
every other figure is derived. No security claim: no parameter set here is claimed to give any level of
security; SP1's parameters are used only to count what a verifier hashes. Nothing here proves anything, and
no figure here says how fast a tensor prover runs or that one exists. Gemma 3 270M is Google's model,
released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); scripts/m10-setup.sh downloads
it, and whoever runs that script is bound by them.
"""
import importlib.util
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M14-exit-test.md")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M0, M1, M10, M13 = (load(n) for n in ("m0_sp1", "m1_products", "m10_gemma3", "m13_precompile"))

# ---- the measurements of `m14 all` (spike/m14/host/src/lib.rs, `plan`) ----
HASHES = ("sha256", "poseidon2")
DEPTHS = (20, 24)
PATHS = 100
FIELDS = ("m61", "kb4", "gl2")
DEGREES = (2, 3)
TRANSCRIPTS = ("poseidon2", "sha256")
ROUNDS = 1000
STEPS = ("read", "table", "product")
LOG_LENGTHS = (16, 20)
PROOF_STEPS = ("read", "touch", "poseidon2-words", "poseidon2-bytes", "sha256")
PROOF_BYTES = (1_000_000, 16_000_000)
FIELD_NAMES = {"m61": "2^61 - 1", "kb4": "KoalaBear^4", "gl2": "Goldilocks^2"}
HASH_NAMES = {"sha256": "SHA-256", "poseidon2": "Poseidon2"}
# Limbs below 2^30 an element takes in the Poseidon2 transcript, bytes in the SHA-256 one
# (spike/m14/verify/src/field.rs, `Ext::LIMBS` and `Ext::BYTES`; transcript.rs).
LIMBS = {"m61": 3, "kb4": 4, "gl2": 6}
BYTES = {"m61": 8, "kb4": 16, "gl2": 16}
DIGEST_BYTES = 32            # 8 elements of KoalaBear, or a SHA-256 digest
BASE_BYTES = 4               # an element of KoalaBear
EXT = 4                      # KoalaBear^4: base elements an element of the extension takes

# The fields, as spike/m14/verify/src/field.rs builds them: the prime and the constant w of x^D = w.
PRIMES = {"m61": (1 << 61) - 1, "kb4": (1 << 31) - (1 << 24) + 1, "gl2": (1 << 64) - (1 << 32) + 1}
EXTENSIONS = {"kb4": (4, 3), "gl2": (2, 7)}

# ---- the main figure: SP1's own choices where SP1 has one ----
MAIN = {"field": "kb4", "transcript": "poseidon2", "tree": "poseidon2", "k_request": 4}
LARGE = 20                   # log2 of the inner products whose unit cost is used
BIG = 16_000_000             # bytes of the proof read whose unit cost is used

# ---- the two openings (asserted): SP1 6.10.0, commit d83ed91, read in cargo's registry on 7 Dec 2026 ----
# Few queries. WHIR, slop-whir 6.10.0, src/config.rs, lines 78 to 121, `big_beautiful_whir_config`, which
# SP1 uses in a benchmark test of 2^28 elements (src/prover.rs, lines 1299 to 1304, ignored by default).
# Verifier: src/verifier.rs, lines 276 to 371 and 470 to 495: the first queries open the first commitment
# in a tree of height interleaved_log_height + starting_log_inv_rate, a leaf holding 2^(n - 20) elements;
# the queries of round i open the commitment of round i - 1, of height its evaluation_domain_log_size, a
# leaf holding 2^folding_factor elements of the extension; the final queries open the last commitment.
WHIR = {
    "interleaved_log_height": 20,
    "starting_log_inv_rate": 1,
    "folding_factor": 4,
    "rounds": ((20, 84), (19, 21), (18, 12)),     # (evaluation_domain_log_size, num_queries)
    "final_queries": 9,
    "final_poly_log_degree": 8,
}
# Many queries. BaseFold with the parameters of SP1's core prover: sp1-primitives 6.10.0, src/fri_params.rs,
# lines 5 and 9 to 15, `core_fri_config`: log_blowup CORE_LOG_BLOWUP = 2 and unique_decoding_queries(2)
# queries (lines 45 to 59; evaluated below, `core_queries`), as sp1-prover 6.10.0, src/components.rs, line 63,
# gives it to the verifier of the core proofs, with the stacking height CORE_LOG_STACKING_HEIGHT of line 16
# (model/m13_precompile.py). Verifier: slop-basefold 6.10.0, src/verifier.rs, lines 228 to 285 (the
# commitments of the columns, opened at height log_len + log_blowup, a leaf a row of the columns) and 321
# to 420 (one folding by 2 a round, a tree of height round_idx, a leaf a pair of elements of the extension).
BASEFOLD = {
    "log_blowup": 2,
    "log_height": M13.CORE_LOG_STACKING_HEIGHT,
    "grinding_bits": 16,                          # SP1_PROOF_OF_WORK_BITS, line 45
    "sp1_constant": 100,                          # SP1_TARGET_BITS_OF_SECURITY, line 44, as SP1's formula uses it
}
# Merkle trees of both: slop-koala-bear 6.10.0, src/koala_bear_poseidon2.rs, lines 33 and 34: a leaf is
# hashed by a sponge of rate 8 over Poseidon2 of width 16, two digests compressed by one permutation;
# slop-merkle-tree 6.10.0, src/tcs.rs, lines 102 to 175: every path is checked on its own.
SPONGE_RATE = 8

# ---- assumptions of this script about a tensor proof (not taken from any source) ----
RANGE_TABLE = 1 << 16        # values checked against a table of 16-bit values
CLAIMS_PER_PRODUCT = 3       # evaluation claims a product leaves: its result and its two operands
CLAIMS_PER_ARGUMENT = 3      # a lookup argument: the values looked up, their multiplicities, the table
BANDS = (3e8, 1e9)           # D-024: under 3 x 10^8 PGU, B; over 10^9, A; between, item 9's note decides

RE_PROGRAM = re.compile(r"^PROGRAM bytes=(\d+) sha256=([0-9a-f]{64})$")
RE_RESULT = re.compile(
    r"^RESULT ((?:merkle|sumcheck|inner|proof)(?: \S+=\S+)+?) unit=(\S+) units=(\d+) cycles_0=(\d+) gas_0=(\d+) "
    r"cycles_n=(\d+) gas_n=(\d+) poseidon2_0=(\d+) sha_extend_0=(\d+) sha_compress_0=(\d+) poseidon2_n=(\d+) "
    r"sha_extend_n=(\d+) sha_compress_n=(\d+) cycles_per_unit=(-?[\d.]+) gas_per_unit=(-?[\d.]+) "
    r"wall_n_s=([\d.]+)$")
FIELDS_OF_RUN = ("units", "cycles_0", "gas_0", "cycles_n", "gas_n", "p2_0", "sha_extend_0", "sha_0", "p2_n",
                 "sha_extend_n", "sha_n")


def plan():
    """[(label, units)] of the 44 measurements, as `m14 plan` lists them."""
    out = [(f"merkle hash={h} depth={d}", PATHS) for h in HASHES for d in DEPTHS]
    out += [(f"sumcheck field={f} degree={d} transcript={t}", ROUNDS)
            for f in FIELDS for d in DEGREES for t in TRANSCRIPTS]
    out += [(f"inner field={f} step={s} n={n}", (1 << n) - 1) for f in FIELDS for s in STEPS for n in LOG_LENGTHS]
    out += [(f"proof step={s} bytes={b}", b) for s in PROOF_STEPS for b in PROOF_BYTES]
    return out


def p2_blocks(field, elements):
    """Permutations a message of `elements` elements takes in the Poseidon2 transcript (transcript.rs)."""
    return math.ceil(elements * LIMBS[field] / 8)


def sha_blocks(field, elements):
    """Compressions of SHA-256 for the same message in the SHA-256 transcript (transcript.rs)."""
    return math.ceil((DIGEST_BYTES + elements * BYTES[field] + 9) / 64)


def expected_calls(label, units):
    """(calls of Poseidon2, compressions of SHA-256) that the measured thing makes, from its input."""
    kind, rest = label.split(" ", 1)
    a = dict(x.split("=") for x in rest.split())
    if kind == "merkle":
        d = int(a["depth"])
        return (units * d, 0) if a["hash"] == "poseidon2" else (0, 2 * units * d)
    if kind == "sumcheck":
        f, msg = a["field"], int(a["degree"]) + 1
        if a["transcript"] == "poseidon2":
            return units * p2_blocks(f, msg), 0
        return 0, units * sha_blocks(f, msg)
    if kind == "inner":
        return 0, 0
    # The run without the proof hashes an empty one: SP1's byte hash its block of the length, SHA-256 its
    # one padded block; so the difference is the blocks of the bytes alone.
    b = int(a["bytes"])
    return {"poseidon2-words": (math.ceil(b / 32), 0), "poseidon2-bytes": (math.ceil(b / 24), 0),
            "sha256": (0, math.ceil((b + 9) / 64) - 1)}.get(a["step"], (0, 0))


def parse(path):
    """({label: the two runs}, [(bytes, sha256) of every PROGRAM line]) of a record or a log."""
    runs, programs = {}, []
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = RE_PROGRAM.match(line)
            if m:
                programs.append((int(m.group(1)), m.group(2)))
                continue
            if not line.startswith("RESULT "):
                continue
            m = RE_RESULT.match(line)
            if not m:
                raise SystemExit(f"{path}: a RESULT line this script does not read: {line[:100]}")
            label = m.group(1)
            run = dict(zip(FIELDS_OF_RUN, (int(x) for x in m.groups()[2:13])))
            run["unit"] = m.group(2)
            for key, printed in (("cycles", m.group(14)), ("gas", m.group(15))):
                own = (run[f"{key}_n"] - run[f"{key}_0"]) / run["units"]
                if abs(own - float(printed)) > 0.0005 + 1e-9:
                    raise SystemExit(f"{path}: {label}: {key}_per_unit={printed} is not the line's own "
                                     f"difference over its units, {own:.3f}")
            if label in runs and any(runs[label][k] != run[k] for k in FIELDS_OF_RUN):
                raise SystemExit(f"{path}: {label} is there twice, with other figures")
            runs[label] = run
    return runs, programs


def check(runs, programs, path="the record"):
    """Every measurement of the plan is there, with its units and the calls its input asks for; nothing
    else; one guest program."""
    labels = dict(plan())
    missing = [label for label in labels if label not in runs]
    if missing:
        raise SystemExit(f"{path}: no RESULT line for {missing[0]} ({len(missing)} missing)")
    extra = [label for label in runs if label not in labels]
    if extra:
        raise SystemExit(f"{path}: a RESULT line that is not in the plan of `m14 all`: {extra[0]}")
    for label, units in labels.items():
        r = runs[label]
        if r["units"] != units:
            raise SystemExit(f"{path}: {label}: {r['units']} units, the plan has {units}")
        calls = (r["p2_n"] - r["p2_0"], r["sha_n"] - r["sha_0"])
        if calls != expected_calls(label, units):
            raise SystemExit(f"{path}: {label}: calls of Poseidon2 and compressions of SHA-256 {calls}, "
                             f"its input asks for {expected_calls(label, units)}")
    if len(set(programs)) != 1:
        raise SystemExit(f"{path}: {len(set(programs))} guest programs; one is expected")


def per_unit(run, key="gas"):
    return (run[f"{key}_n"] - run[f"{key}_0"]) / run["units"]


def omitted_per_byte():
    """Prover gas a byte of the input that SP1's report leaves out: the rows that initialise and finalise a
    word, each with its Global row (model/m0_sp1.py), over the 8 bytes of a word."""
    cells = M0.COLS["MemoryGlobalInit"] + M0.COLS["MemoryGlobalFinalize"] + 2 * M0.COLS["Global"]
    cons = M0.CONSTRAINTS["MemoryGlobalInit"] + M0.CONSTRAINTS["MemoryGlobalFinalize"] + 2 * M0.CONSTRAINTS["Global"]
    return M0.pgu(cells, cons) / M0.WORD_BYTES


def unit_costs(runs):
    """The unit costs, in PGU (and cycles where the record prints them), derived from the runs."""
    g = {label: per_unit(r) for label, r in runs.items()}
    c = {label: per_unit(r, "cycles") for label, r in runs.items()}
    u = {"omitted": omitted_per_byte()}
    for h in HASHES:
        p20, p24 = g[f"merkle hash={h} depth=20"], g[f"merkle hash={h} depth=24"]
        u["path", h, 20], u["path", h, 24] = p20, p24
        u["path_cycles", h, 20] = c[f"merkle hash={h} depth=20"]
        u["level", h] = (p24 - p20) / (24 - 20)
        u["path_fixed", h] = p20 - 20 * u["level", h]
    for f in FIELDS:
        for d in DEGREES:
            for t in TRANSCRIPTS:
                label = f"sumcheck field={f} degree={d} transcript={t}"
                u["round", f, d, t], u["round_cycles", f, d, t] = g[label], c[label]
        for n in LOG_LENGTHS:
            for s in STEPS:
                u[s, f, n] = g[f"inner field={f} step={s} n={n}"]
            u["multiply_add", f, n] = u["product", f, n] - u["table", f, n]
    for s in PROOF_STEPS:
        for b in PROOF_BYTES:
            u["byte", s, b] = g[f"proof step={s} bytes={b}"]
    u["perm"] = u["byte", "poseidon2-words", BIG] * SPONGE_RATE * BASE_BYTES   # a leaf's 8 words absorbed
    return u


# ---- the two openings ----

def core_queries():
    """unique_decoding_queries(CORE_LOG_BLOWUP), sp1-primitives 6.10.0, src/fri_params.rs, lines 47 to 59,
    evaluated: SP1's formula, copied to count queries and for nothing else."""
    b = BASEFOLD
    rate = 1.0 / (1 << b["log_blowup"])
    return math.ceil(-(b["sp1_constant"] - b["grinding_bits"]) / math.log2(0.5 + rate / 2.0))


def whir_trees(n):
    """[(queries, height of the tree, base elements a leaf, elements the verifier folds a leaf)] of one
    WHIR opening of 2^n elements, as slop-whir's verifier opens them."""
    w = WHIR
    first = n - w["interleaved_log_height"]
    if first < 0:
        raise SystemExit(f"WHIR as configured opens at least 2^{w['interleaved_log_height']} elements, not 2^{n}")
    rounds = w["rounds"]
    trees = [(rounds[0][1], w["interleaved_log_height"] + w["starting_log_inv_rate"], 1 << first, 1 << first)]
    leaf = (1 << w["folding_factor"]) * EXT
    trees += [(rounds[i][1], rounds[i - 1][0], leaf, leaf // EXT) for i in range(1, len(rounds))]
    trees.append((w["final_queries"], rounds[-1][0], leaf, leaf // EXT))
    return trees


def basefold_trees(n):
    """The same for one BaseFold opening of 2^n elements stacked in columns of 2^log_height."""
    b = BASEFOLD
    width = 1 << max(0, n - b["log_height"])
    q = core_queries()
    top = b["log_height"] + b["log_blowup"]
    return [(q, top, width, width)] + [(q, h, 2 * EXT, 2) for h in range(top - 1, b["log_blowup"] - 1, -1)]


def other_elements(scheme, n):
    """Field operations of a WHIR verifier besides folding the leaves, counted as multiply-adds: the final
    polynomial at every final query, and two a variable for every query's point. BaseFold: none."""
    if scheme == "many":
        return 0
    queries = sum(q for q, _, _, _ in whir_trees(n))
    return WHIR["final_queries"] * (1 << WHIR["final_poly_log_degree"]) + 2 * n * queries


OPENINGS = {
    "few": ("few queries: WHIR, slop-whir 6.10.0, src/config.rs, lines 78 to 121, big_beautiful_whir_config",
            whir_trees),
    "many": ("many queries: BaseFold with SP1's core parameters, sp1-primitives 6.10.0, src/fri_params.rs, "
             "core_fri_config", basefold_trees),
}


def round_gas(u, field, degree, transcript):
    """A sumcheck round as measured, with its transcript (the bytes it reads are counted apart)."""
    return u["round", field, degree, transcript]


def leaf_gas(u, tree, width):
    if tree == "poseidon2":
        return math.ceil(width / SPONGE_RATE) * u["perm"]
    return width * BASE_BYTES * u["byte", "sha256", BIG]


def opening(u, scheme, n, field="kb4", transcript="poseidon2", tree="poseidon2"):
    """One opening of 2^n elements: its gas without the bytes it reads, the calls of the tree's hash, the
    elements folded, and its bytes (paths, leaves, and the messages of its own sumcheck)."""
    trees = OPENINGS[scheme][1](n)
    mul = u["multiply_add", field, LARGE]
    gas = calls = elements = nbytes = 0
    for q, height, width, fold in trees:
        gas += q * (u["path_fixed", tree] + height * u["level", tree] + leaf_gas(u, tree, width) + fold * mul)
        if tree == "poseidon2":
            calls += q * (height + math.ceil(width / SPONGE_RATE))
        else:
            calls += q * (2 * height + math.ceil((width * BASE_BYTES + 9) / 64))
        elements += q * fold
        nbytes += q * (height * DIGEST_BYTES + width * BASE_BYTES)
    # Its own sumcheck, one round of degree 2 a variable (an upper bound for BaseFold, whose rounds are linear).
    gas += n * round_gas(u, field, 2, transcript)
    nbytes += n * 3 * BYTES[field]
    other = other_elements(scheme, n)
    gas += other * mul
    return {"gas": gas, "calls": calls, "elements": elements + other, "bytes": nbytes,
            "queries": sum(t[0] for t in trees), "trees": trees}


# ---- the requests ----

def log2_ceil(x):
    return max(0, math.ceil(math.log2(x)))


def shape(model):
    """The shapes of a full request, 512 + 512 tokens: products as (number, name, inner dimension, one
    claim per head (True), per layer (False) or once (None), an operand in the weights)."""
    if model == "gpt2":
        m = M1
        p, r = m.PROMPT, m.REPLY
        t = p + r
        d_head = m.D // m.H
        products = [(1, "query-key-value matrix", m.D, False, True), (2, "scores", d_head, True, False),
                    (3, "mix (weights times values)", t, True, False), (4, "attention projection", m.D, False, True),
                    (5, "first MLP matrix", m.D, False, True), (6, "second MLP matrix", m.F, False, True),
                    (7, "output head, reply positions only", m.D, None, True)]
        _, int32_bytes, n8 = m.weights_file_bytes()
        hints = load("designs").gpt2(p, r)["hinted"]       # model/m1_products.py checks it is its own count
        return {"model": "gpt2", "name": "GPT-2 124M", "L": m.L, "H": m.H, "t": t, "p": p, "r": r,
                "vocab": m.VOCAB, "F": m.F, "products": products, "hints": hints,
                "weights": n8 + int32_bytes // 4, "file": sum(m.weights_file_bytes()),
                "tables": {"exp": m.N_EXP, "gelu": m.N_GELU}}
    m = M10
    p, r = m.REQUESTS[-1]
    t = p + r
    inner = {1: m.D, 2: m.D_HEAD, 3: t, 4: m.D_ATT, 5: m.D, 6: m.F, 7: m.D}
    per_head = {2: True, 3: True, 7: None}
    products = [(num, name, inner[num], per_head.get(num, False), num not in (2, 3))
                for num, name, *_ in m.products(p, r)]
    _, int32_bytes, n8 = m.weights_file_bytes()
    return {"model": "gemma3", "name": "Gemma 3 270M", "L": m.L, "H": m.H, "t": t, "p": p, "r": r,
            "vocab": m.VOCAB, "F": m.F, "products": products, "hints": m.hints(p, r),
            "weights": n8 + int32_bytes // 4, "file": sum(m.weights_file_bytes()),
            "tables": {"exp": m.N_EXP, "gelu": m.N_GELU}}


def lookups(s):
    """{table: (claims, length of the table)}: one claim a value looked up. exp: one an attention weight;
    gelu: one an input of GELU; range: one a result of a product (rounded and clamped before use) and one a
    logit of a reply position (compared with the top one). The other roundings of SPEC-0003 and SPEC-0004
    (normalisation, rotation) are left out: they move an argument's rounds through a logarithm only."""
    pairs = s["t"] * (s["t"] + 1) // 2
    head = s["r"] * s["vocab"]
    return {"exp": (s["L"] * s["H"] * pairs, s["tables"]["exp"]),
            "gelu": (s["L"] * s["t"] * s["F"], s["tables"]["gelu"]),
            "range": (s["hints"] + head, RANGE_TABLE)}


def argument_rounds(claims, table):
    """Rounds of degree 3 of a lookup argument checked with a GKR-style sumcheck over a binary tree of
    claims + table leaves, depth d: a sumcheck of k rounds on layer k, and one round's worth for the values
    each layer ends with (an assumption of this script)."""
    d = log2_ceil(claims + table)
    return d * (d + 1) // 2 + d


def counts(s, batched, k_request=4, openings_batched=None):
    """The counts of a request; `openings_batched` (by default as `batched`) reduces the evaluation claims on
    each commitment to one point, so that there are two openings."""
    if openings_batched is None:
        openings_batched = batched
    L, H = s["L"], s["H"]
    matmuls = []                       # (number, inner dimension, claims, an operand in the weights)
    for num, _, inner, per_head, weights in s["products"]:
        copies = 1 if per_head is None else (L * H if per_head and not batched else L)
        matmuls.append((num, inner, copies, weights))
    claims = sum(c for _, _, c, _ in matmuls)
    matmul_rounds = sum(c * (log2_ceil(inner) + 1) for _, inner, c, _ in matmuls)   # + 1: the final values
    look = lookups(s)
    arguments = []                     # (table, claims, length of the table, count)
    for table, (n, size) in look.items():
        if batched:
            arguments.append((table, n, size, 1))
        elif table == "range":
            head = 2 * s["r"] * s["vocab"]
            arguments += [(table, (n - head) // L, size, L), (table, head, size, 1)]
        else:
            arguments.append((table, n // L, size, L))
    n_arguments = sum(a[3] for a in arguments)
    lookup_rounds = sum(count * argument_rounds(n, size) for _, n, size, count in arguments)
    on_weights = (sum(c for _, _, c, w in matmuls if w)
                  + sum(count for table, _, _, count in arguments if table != "range"))
    evaluation = CLAIMS_PER_PRODUCT * claims + CLAIMS_PER_ARGUMENT * n_arguments
    # The range table's values are the verifier's to compute (a structured table), so it is not opened.
    evaluation -= sum(count for table, _, _, count in arguments if table == "range")
    on_request = evaluation - on_weights
    n_w, n_r = log2_ceil(s["weights"]), log2_ceil(k_request * s["hints"])
    openings = [(n_w, 1), (n_r, 1)] if openings_batched else [(n_w, on_weights), (n_r, on_request)]
    return {"matmuls": matmuls, "claims": claims, "matmul_rounds": matmul_rounds, "lookups": look,
            "arguments": arguments, "n_arguments": n_arguments, "lookup_rounds": lookup_rounds,
            "evaluation": evaluation, "on_weights": on_weights, "on_request": on_request,
            "n_w": n_w, "n_r": n_r, "openings": openings, "batched": batched,
            "openings_batched": openings_batched}


def request(u, s, scheme, batched=True, field="kb4", transcript="poseidon2", tree="poseidon2", k_request=4,
            tables_in_guest=False, openings_batched=None):
    """The gas of verifying the request in the guest, item by item: {item: PGU}, with its bytes."""
    c = counts(s, batched, k_request, openings_batched)
    mul = u["multiply_add", field, LARGE]
    r2, r3 = round_gas(u, field, 2, transcript), round_gas(u, field, 3, transcript)
    items, nbytes = {}, 0
    items["matrix-product sumchecks"] = c["matmul_rounds"] * r2
    nbytes += c["matmul_rounds"] * 3 * BYTES[field]
    items["lookup arguments"] = c["lookup_rounds"] * r3
    nbytes += c["lookup_rounds"] * 4 * BYTES[field]
    if c["openings_batched"]:
        rounds = c["n_w"] + c["n_r"]
        eq = 2 * (c["on_weights"] * c["n_w"] + c["on_request"] * c["n_r"])
        items["batching sumchecks"] = rounds * r2 + eq * mul
        nbytes += rounds * 3 * BYTES[field]
    items["openings"] = 0
    for n, count in c["openings"]:
        o = opening(u, scheme, n, field, transcript, tree)
        items["openings"] += count * o["gas"]
        nbytes += count * o["bytes"]
    tokens = s["p"] + s["r"]
    items["public input (the tokens)"] = tokens * u["product", field, LOG_LENGTHS[0]]
    if tables_in_guest:
        n = sum(1 << log2_ceil(v) for v in s["tables"].values())
        items["tables evaluated in the guest"] = n * (u["product", field, LOG_LENGTHS[0]] + BASE_BYTES * u["omitted"])
    items["the proof's input rows left out of SP1's report"] = nbytes * u["omitted"]
    return items, nbytes, c


def band(gas):
    """The band of D-024 a figure of prover gas falls in."""
    if gas < BANDS[0]:
        return "under 3 x 10^8 PGU (B)"
    if gas > BANDS[1]:
        return "over 10^9 PGU (A)"
    return "between 3 x 10^8 and 10^9 PGU (item 9's note decides)"


def ratio(x):
    return f"{x:.3g} x"


def full_requests():
    """{model: (prover gas of the full request of M12, seconds per PGU on M12's third machine)}."""
    m12 = load("m12_stage2")
    runs12, _ = m12.parse(M13.M12_RECORD)
    rates = M13.machine3()
    return {model: (runs12[(model, "one", "512x512")]["gas"], rates[model][0]) for model in ("gpt2", "gemma3")}


# ---- printing ----

def sci(x):
    e = int(math.floor(math.log10(abs(x)))) if x else 0
    return f"{x / 10 ** e:.2f} x 10^{e}"


def field_checks():
    """The two extensions are fields. x^D - w, for D a power of 2, is irreducible over the field of q
    elements when w is not a square and, if 4 divides D, q = 1 (mod 4): every prime factor of D (2) then
    divides the order of w and not (q - 1) over it. w is not a square when w^((q - 1)/2) = -1 (Euler)."""
    out = []
    for f, (d, w) in EXTENSIONS.items():
        q = PRIMES[f]
        out.append((f, pow(w, (q - 1) // 2, q) == q - 1 and (d % 4 != 0 or q % 4 == 1)))
    return out


def print_units(u, runs, programs):
    print("== the measurements (measured: two runs each in SP1 6.10.0's executor with gas estimation on)")
    size, sha = programs[0]
    print(f"   {len(plan())} pairs of runs of one guest program, {size:,d} bytes, SHA-256 {sha[:16]}..., each with "
          f"the calls of SP1's precompiles its input asks for")
    print("== unit costs (derived: the difference of the two runs over the units)")
    for h in ("poseidon2", "sha256"):
        how = "one call of the precompile" if h == "poseidon2" else "two compressions"
        print(f"   a Merkle path of {HASH_NAMES[h]}: depth 20 {u['path', h, 20]:,.1f} PGU ({u['path_cycles', h, 20]:,.1f} "
              f"cycles), depth 24 {u['path', h, 24]:,.1f}; a level {u['level', h]:,.2f} PGU ({how}), the rest of "
              f"a path {u['path_fixed', h]:,.1f}")
    print(f"   a hash: Poseidon2 {u['level', 'poseidon2']:,.2f} PGU a call; SHA-256 {u['level', 'sha256'] / 2:,.2f} PGU "
          f"a compression; a level of SHA-256 costs {u['level', 'sha256'] / u['level', 'poseidon2']:.1f} times one of "
          f"Poseidon2")
    print("   a sumcheck round with its transcript, PGU (cycles):")
    for f in FIELDS:
        cells = [f"degree {d}, {HASH_NAMES[t]} {u['round', f, d, t]:,.1f} ({u['round_cycles', f, d, t]:,.0f})"
                 for t in TRANSCRIPTS for d in DEGREES]
        print(f"      {FIELD_NAMES[f]:<13} " + "; ".join(cells))
    print("   an inner product with its table of challenges, PGU an element at 2^16 and 2^20 elements:")
    for f in FIELDS:
        parts = [f"{s} {u[s, f, 16]:.3f} and {u[s, f, 20]:.3f}" for s in STEPS]
        print(f"      {FIELD_NAMES[f]:<13} " + "; ".join(parts) + f"; the multiply-add alone "
              f"{u['multiply_add', f, 20]:.3f}")
    parts = [f"{s} {u['byte', s, PROOF_BYTES[0]]:.3f} and {u['byte', s, PROOF_BYTES[1]]:.3f}" for s in PROOF_STEPS]
    print("   a proof read as input, PGU a byte at 1 MB and 16 MB: " + "; ".join(parts))
    m0 = M0.recorded_rates()["hash_gas_per_byte"]
    print(f"      SHA-256 at milestone M0, 100 MB: {m0:.3f} PGU a byte (model/m0_sp1.py); here "
          f"{u['byte', 'sha256', BIG]:.3f}")
    print(f"      a call of Poseidon2 on 8 words read: {u['perm']:.1f} PGU")
    print(f"   rows of the input that SP1's report leaves out (model/m0_sp1.py): {u['omitted'] * 8:.2f} PGU a word "
          f"of 8 bytes, {u['omitted']:.3f} a byte; reading alone costs "
          f"{u['byte', 'read', BIG] + u['omitted']:.3f} PGU a byte with them, touching each word once "
          f"{u['byte', 'touch', BIG] + u['omitted']:.3f}")
    checks = ", ".join(f"{FIELD_NAMES[f]} {'yes' if ok else 'NO'}" for f, ok in field_checks())
    print(f"   the extensions are fields (x^D - w irreducible, by Euler's criterion): {checks}")


def print_openings(u, sizes):
    print("== two opening costs (asserted: SP1 6.10.0's parameters, counted by this script's reading of its "
          "verifiers; no security level is claimed for either)")
    for scheme in ("few", "many"):
        print(f"   {OPENINGS[scheme][0]}")
        for n in sizes:
            o = opening(u, scheme, n)
            trees = ", ".join(f"{q} x height {h} x leaf {w}" for q, h, w, _ in o["trees"][:4])
            more = f", and {len(o['trees']) - 4} trees more" if len(o["trees"]) > 4 else ""
            print(f"      2^{n} elements: {o['queries']:,d} paths ({trees}{more}): {o['calls']:,d} calls of "
                  f"Poseidon2, {o['elements']:,d} elements folded, {o['bytes'] / 1e6:.2f} MB; "
                  f"{o['gas']:,.0f} PGU without the input rows (derived)")
    print(f"   BaseFold's queries: unique_decoding_queries(2) = {core_queries()}; SP1's Merkle trees: a leaf by a "
          f"sponge of rate {SPONGE_RATE}, a level by one permutation; each path checked alone (no shared nodes)")


def print_counts(s, cb, cu):
    print(f"-- {s['name']}, {s['p']} + {s['r']} tokens: counts (derived from the shapes)")
    print(f"   matrix-product claims: {cb['claims']} with the heads of a layer in one claim, {cu['claims']} with "
          f"one per head; sumcheck rounds of degree 2 (one more a claim for its final values): "
          f"{cb['matmul_rounds']:,d} and {cu['matmul_rounds']:,d}")
    parts = [f"{t} {n:,d} into {size:,d}" for t, (n, size) in cb["lookups"].items()]
    print(f"   lookup claims, by table: {'; '.join(parts)}")
    print(f"   lookup arguments: {cb['n_arguments']} (one a table) or {cu['n_arguments']} (one a table and layer); "
          f"rounds of degree 3: {cb['lookup_rounds']:,d} and {cu['lookup_rounds']:,d}")
    print(f"   evaluation claims: {cb['evaluation']:,d} ({cb['on_weights']} on the weights) batched, "
          f"{cu['evaluation']:,d} ({cu['on_weights']} on the weights) not")
    print(f"   committed: the weights, {s['weights']:,d} elements, 2^{cb['n_w']}; the request's tensors, taken as "
          f"{MAIN['k_request']} times its {s['hints']:,d} hints, 2^{cb['n_r']}")
    print(f"   openings: 2 batched (one a commitment, after a sumcheck of {cb['n_w']} and {cb['n_r']} rounds); "
          f"{sum(k for _, k in cu['openings']):,d} not batched")


def print_request(u, s, full):
    gas12, rate = full
    totals = {}
    for scheme in ("few", "many"):
        items, nbytes, _ = request(u, s, scheme)
        total = sum(items.values())
        totals[scheme] = total
        detail = "; ".join(f"{k} {v:,.0f}" for k, v in items.items())
        rows = items["the proof's input rows left out of SP1's report"]
        print(f"   {scheme} queries: {total:,.0f} PGU = {sci(total)} (derived); the proof {nbytes / 1e6:.2f} MB")
        print(f"      {detail}")
        print(f"      against the full request of M12, {gas12:,d} PGU (measured): {100 * total / gas12:.3f} %, or "
              f"{1 / (total / gas12):,.0f} times less; without the input rows SP1's report leaves out (as M12's "
              f"figure is reported): {100 * (total - rows) / gas12:.3f} %")
        print(f"      at the rate of M12's full request on its third machine, {rate * 1e9:.3f} s per 10^9 PGU: "
              f"{total * rate:.2f} s (projected, if proving time follows prover gas)")
        print(f"      D-024: {band(total)}")
    return totals


def print_moves(u, s):
    """What moves the main figure, each change alone."""
    base = {k: sum(request(u, s, k)[0].values()) for k in ("few", "many")}

    def line(text, **kw):
        t = {k: sum(request(u, s, k, **kw)[0].values()) for k in ("few", "many")}
        print(f"   {text}: few {sci(t['few'])} ({ratio(t['few'] / base['few'])}), many {sci(t['many'])} "
              f"({ratio(t['many'] / base['many'])}); {band(t['few'])} and {band(t['many'])}")
        return t

    print(f"-- {s['name']}: what moves it, one change at a time (derived)")
    unbatched = line("nothing batched: one claim a head, one argument a table and layer, one opening an "
                     "evaluation claim", batched=False)
    line("one claim a head and one argument a table and layer, but the openings still batched, two",
         batched=False, openings_batched=True)
    line("trees and transcript of SHA-256 instead of Poseidon2", tree="sha256", transcript="sha256")
    line("sumcheck rounds and folds in 2^61 - 1", field="m61")
    line("sumcheck rounds and folds in Goldilocks^2", field="gl2")
    for k in (1, 16):
        line(f"the request's tensors {k} times the hints instead of {MAIN['k_request']}", k_request=k)
    line("the tables exp and gelu evaluated in the guest by the inner product of measurement 3", tables_in_guest=True)
    hashed = s["file"] * (M0.recorded_rates()["hash_gas_per_byte"] + u["omitted"])
    print(f"   the weights file, {s['file']:,d} bytes, also hashed with SHA-256 in the guest for every request, as "
          f"the recorded programs check the model commitment of D-009 (M0's rate a byte and the file's input "
          f"rows): + {sci(hashed)} PGU (projected); with it, few {sci(base['few'] + hashed)}, many "
          f"{sci(base['many'] + hashed)}; {band(base['few'] + hashed)} and {band(base['many'] + hashed)}")
    return unbatched, hashed


def main(argv):
    path = argv[0] if argv else DEFAULT_RECORD
    runs, programs = parse(path)
    check(runs, programs, path)
    if not all(ok for _, ok in field_checks()):
        raise SystemExit("an extension of spike/m14 is not a field")
    u = unit_costs(runs)
    print_units(u, runs, programs)
    shapes = {model: shape(model) for model in ("gpt2", "gemma3")}
    sizes = sorted({n for sh in shapes.values() for n in (counts(sh, True)["n_w"], counts(sh, True)["n_r"])})
    print_openings(u, sizes)
    print("== the gas of verifying a full request in the guest (main: batched; KoalaBear^4; trees and transcript "
          "of Poseidon2; the request's tensors 4 times its hints)")
    full = full_requests()
    results = {"units": u}
    for model, s in shapes.items():
        cb, cu = counts(s, True, MAIN["k_request"]), counts(s, False, MAIN["k_request"])
        print_counts(s, cb, cu)
        totals = print_request(u, s, full[model])
        unbatched, hashed = print_moves(u, s)
        results[model] = {"counts": cb, "counts_unbatched": cu, "totals": totals, "unbatched": unbatched,
                          "hashed_weights": hashed, "full": full[model]}
    worst = max(results["gpt2"]["totals"].values())
    print(f"== D-024 for GPT-2 124M's full request, both opening costs, batched: {band(worst)}; item 11's stop "
          f"rule (over 10^9 PGU with both): {'met' if min(results['gpt2']['totals'].values()) > BANDS[1] else 'not met'}")
    return results


if __name__ == "__main__":
    main(sys.argv[1:])
