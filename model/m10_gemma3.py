#!/usr/bin/env python3
"""Figures derived for milestone M10, the integer Gemma 3 of specs/SPEC-0004-integer-gemma3.md.

Run: python3 -I model/m10_gemma3.py            from the specification: the products, the hints, the
                                               weights file and the largest values inside the forward pass
     python3 -I model/m10_gemma3.py --runs [file]
                                               from the recorded runs of the guest in SP1's executor
                                               (research/runs/M10-exit-test.md by default), beside those
                                               of GPT-2 124M with the program of milestone M7
     python3 -I model/m10_gemma3.py --calibration [report]
                                               from the report the converter wrote beside the weights file
                                               (out/gemma3-convert-report.json by default, not tracked): the
                                               largest values its float copy saw on the calibration text, beside
                                               what the formats of SPEC-0004 hold
     python3 -I model/m10_gemma3.py --tamper [file]
                                               from the tamper cases of the same record: how many, which
                                               requirement of the guest refused how many, how far the guest
                                               ran, and the control against the run of the same request

Nothing measured is typed in here. The first form takes the sizes of Gemma 3 270M as SPEC-0004, section 3,
lists them, and the constants and limits of that specification; everything it prints is derived. The
second reads `RESULT execute`, `REGION` and `CHECKED` lines from the record, and the runs of GPT-2 124M
from the record of milestone M7 through model/m7_guest.py; "measured" marks a value copied from a record,
"derived" marks arithmetic done here (grades: README.md).

The helpers that both specifications share (the bounds of an activation and of a query or key entry) are
those of model/m1_products.py, imported and not copied.
"""

import importlib.util
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_RECORD = os.path.join(HERE, "..", "research", "runs", "M10-exit-test.md")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M1 = load("m1_products")
act_bound, qk_bound, power = M1.act_bound, M1.qk_bound, M1.power

# ---- Gemma 3 270M (SPEC-0004, section 3; research/evidence/gemma3-findings.md) ----
L, H, G, D_HEAD, D, VOCAB, F, WINDOW = 18, 4, 1, 256, 640, 262144, 2048, 512
N_CTX = 1024
N_EXP, N_GELU = M1.N_EXP, M1.N_GELU          # the two tables of SPEC-0003, taken unchanged
D_ATT = H * D_HEAD
R1 = (H + 2 * G) * D_HEAD
REQUESTS = ((16, 16), (512, 512))

# ---- constants and limits of the scheme (SPEC-0004, sections 3 and 5) ----
I32_MAX, I32_MAG, I64_MAX = (1 << 31) - 1, 1 << 31, (1 << 63) - 1
RES_MAX = RN_MAX = (1 << 26) - 1
V_MAX, P_ROW_SUM, GELU_IN_MAX, UP_MAX = (1 << 14) - 1, 1 << 16, 1 << 24, (1 << 24) - 1
ROT_MAX = 1 << 20
N_LIMIT = 2048                   # the most values an RMSNorm takes: n_embd and d_head are at most this
D_ATT_LIMIT, F_LIMIT = 4096, 16384
EPS_LIMIT = (1 << 31) - 1
EMB_MAG = (1 << 24) - 1


def calls(p, r):
    """The calls of the forward pass for a request (SPEC-0002, section 8): (first, positions, head)."""
    out = [(0, p - 1, False)] if p > 1 else []
    return out + [(p - 1, r, True), (p + r - 1, 1, False)]


def hints(p, r):
    """The number of hinted values of a request (SPEC-0004, section 7.3)."""
    t = p + r
    return L * t * (R1 + D + 2 * F + D) + L * H * t * (t + 1) // 2 + L * H * t * D_HEAD + r * VOCAB


def products(p, r):
    """(number, name, results per request, bound of a result, how the bound is formed, multiply-accumulates
    if the product were computed)."""
    t = p + r
    pairs = t * (t + 1) // 2
    a_d, a_att, a_f, qk = act_bound(D), act_bound(D_ATT), act_bound(F), qk_bound(D_HEAD)
    return [
        (1, "query, key and value matrix", L * t * R1, D * 128 * a_d, f"{D} x 128 x {a_d}", L * t * R1 * D),
        (2, "scores, every earlier position", L * H * pairs, D_HEAD * qk * qk, f"{D_HEAD} x {qk} x {qk}",
         L * H * pairs * D_HEAD),
        (3, "mix (weights times values)", L * H * t * D_HEAD, P_ROW_SUM * V_MAX, f"2^16 x {V_MAX}",
         L * H * pairs * D_HEAD),
        (4, "attention projection", L * t * D, D_ATT * 128 * a_att, f"{D_ATT} x 128 x {a_att}", L * t * D * D_ATT),
        (5, "the two first MLP matrices", L * t * 2 * F, D * 128 * a_d, f"{D} x 128 x {a_d}", L * t * 2 * F * D),
        (6, "second MLP matrix", L * t * D, F * 128 * a_f, f"{F} x 128 x {a_f}", L * t * D * F),
        (7, "output head, reply positions only", r * VOCAB, D * 128 * a_d, f"{D} x 128 x {a_d}", r * VOCAB * D),
    ]


def unused_scores(p, r):
    """Hinted scores that a local block does not use: those of the positions before its window."""
    t = p + r
    local = sum(1 for l in range(L) if (l + 1) % 6 != 0)        # five local blocks, then one that is not
    return local * H * sum(max(0, pos + 1 - WINDOW) for pos in range(t)), local


def weights_file_bytes():
    """The length of the weights file from its layout (SPEC-0004, section 5.2): (header, int32, int8)."""
    n32 = (N_EXP + N_GELU + 2 * N_CTX * D_HEAD + L * (R1 + 2 * F + 6 * D + 2 * D_HEAD + 3 * H + G + 11)
           + 3 * D + 2 * VOCAB + 3)
    n8 = L * (R1 * D + D * D_ATT + 3 * D * F) + VOCAB * D
    return 64, 4 * n32, n8


def rshr_mag(a, s):
    """The largest magnitude of rshr(x, s) over |x| <= a, for s >= 1."""
    return (a + (1 << (s - 1))) >> s


def magnitudes():
    """The rows of SPEC-0004, section 9: (section, value, largest magnitude, why), for every valid file."""
    rows = []
    emb = 128 * EMB_MAG * EMB_MAG
    rows.append(("4.2", "HEAD_W[k][j] * EMB_M[k] * EMB_C[j], plus rounding", emb + (1 << 61),
                 "128 x (2^24 - 1)^2 is below 2^55; rounding adds at most 2^61"))
    ss = N_LIMIT * RN_MAX * RN_MAX
    rows.append(("4.3", "sum_j x[j]^2", ss, f"at most {N_LIMIT:,d} terms, each at most (2^26 - 1)^2"))
    ms = RN_MAX * RN_MAX + EPS_LIMIT
    rows.append(("4.3", "ms", ms, "at most the largest x[j]^2 plus eps, an int32; at least 1"))
    h_min, h_max = (62 - ms.bit_length()) >> 1, (62 - 1) >> 1
    scaled = (1 << 62) - 1
    rows.append(("4.3", "ms * 2^(2h)", scaled,
                 f"the choice of h, which is between {h_min} and {h_max}; at least 2^60, so s is at least 2^30 "
                 f"and inv at most 2^32"))
    inv = 1 << 32
    shift_min, shift_max = 38 - h_max, 38 - h_min
    rows.append(("4.3", "x[j] * inv, plus rounding", RN_MAX * inv + (1 << (shift_max - 1)),
                 f"x[j] is within 2^26, inv at most 2^32; the shift 38 - h is between {shift_min} and {shift_max}"))
    m = (1 << 24) * math.isqrt(N_LIMIT) + (1 << 24) + 1          # 2^24 x sqrt(n), rounded up, plus 1
    rows.append(("4.3", "m[j]", m, f"ms > x[j]^2 / n, so x[j]^2 / ms < n: at most 2^24 x sqrt({N_LIMIT:,d}) + 1"))
    prod = m * I32_MAG + (1 << 19)
    rows.append(("4.3", "m[j] * G[j], plus rounding", prod, "G[j] is an int32"))
    o = rshr_mag(m * I32_MAG, 20)
    rows.append(("4.3", "o[j]", o, "that product shifted by 20"))
    rot = 2 * o * ROT_MAX + (1 << 61)
    rows.append(("4.6", "an entry of Rot, plus the rounding of 4.7, step 4", rot,
                 "two products of an o[j] and a table entry within 2^20; rounding adds at most 2^61"))
    rows.append(("4.7, 4.9", "x[t][j] + rshr(y[j], 12)", RES_MAX + rshr_mag(o, 12),
                 "a residual value plus an o[j] shifted by 12"))
    gelu = max(I32_MAG, GELU_IN_MAX << 6)
    rows.append(("4.9", "Gelu(g[i]) * up[i], plus rounding", gelu * UP_MAX + (1 << 11),
                 "a GELU value is an int32 or at most 2^30; up[i] is within 2^24"))
    hid = rshr_mag(gelu * UP_MAX, 12)
    rows.append(("4.4", "hid[i], plus rounding", hid + (1 << 29), "that product shifted by 12; rounding adds at most 2^29"))
    return rows


def products_fit_every_header():
    widths = all(n * 128 * act_bound(n) <= I32_MAX for n in range(1, F_LIMIT + 1))     # n_embd, d_att, d_mlp
    heads = all(dh * qk_bound(dh) ** 2 <= I32_MAX for dh in range(1, N_LIMIT + 1))     # d_head
    return widths and heads and P_ROW_SUM * V_MAX <= I32_MAX


def from_the_specification():
    a_d, a_att, a_f, qk = act_bound(D), act_bound(D_ATT), act_bound(F), qk_bound(D_HEAD)
    print(f"== Gemma 3 270M (SPEC-0004, section 3): L = {L}, H = {H}, G = {G}, d_head = {D_HEAD}, d = {D}, "
          f"V = {VOCAB:,d}, F = {F:,d}, W = {WINDOW}; d_att = {D_ATT:,d}, R1 = {R1:,d}")
    print(f"== bounds of the activations: A({D}) = {a_d}, A({D_ATT}) = {a_att}, A({F}) = {a_f}, QK = {qk} "
          f"for d_head = {D_HEAD}")
    gpt2 = load("designs").gpt2(512, 512)["hinted"]
    for p, r in REQUESTS:
        rows = products(p, r)
        print(f"== the seven matrix products, request of {p} + {r} tokens (derived)")
        print("   #  product                              results per request   bound of a result   share of 2^31 - 1")
        for num, name, count, bound, how, _ in rows:
            if bound > I32_MAX:
                sys.exit(f"product {num}: bound {bound} does not fit int32")
            print(f"   {num}  {name:<35} {count:>19,d}   {bound:>17,d}   {100.0 * bound / I32_MAX:5.1f} %   ({how})")
        total = sum(row[2] for row in rows)
        if total != hints(p, r):
            sys.exit("the list of products and the formula of section 7.3 disagree")
        print(f"   all results of one request, the hints of mode checked: {total:,d} = {total:.2e} values, "
              f"{4 * total:,d} bytes; the formula of section 7.3 gives the same: yes")
        macs = sum(row[5] for row in rows)
        print(f"   multiply-accumulates if every product is computed instead: {macs:.3e}, "
              f"{macs / (p + r):.3e} per position")
        if (p, r) == (512, 512):
            print(f"   against the {gpt2:,d} hinted values of GPT-2 124M for the same request (model/designs.py): "
                  f"{total / gpt2:.3f} times")
        unused, local = unused_scores(p, r)
        print(f"   of the scores, in the {local} local blocks, hinted and checked and not used, the positions "
              f"before a window of {WINDOW}: {unused:,d}, {100.0 * unused / total:.2f} % of the hints")

    header, int32_bytes, n8 = weights_file_bytes()
    size = header + int32_bytes + n8
    gh, g32, g8 = M1.weights_file_bytes()
    gsize = gh + g32 + g8
    print("== the weights file (SPEC-0004, section 5.2), from its layout (derived)")
    print(f"   header {header} bytes + int32 arrays {int32_bytes:,d} bytes + int8 matrices {n8:,d} bytes = {size:,d} bytes "
          f"= {size / 1e6:.1f} MB; {N_CTX:,d} positions of rotation tables are {4 * 2 * N_CTX * D_HEAD:,d} of the bytes")
    print(f"   against the {gsize:,d} bytes of GPT-2 124M's (model/m1_products.py): {size / gsize:.3f} times; "
          f"the head matrix alone is {VOCAB * D:,d} bytes, {100.0 * VOCAB * D / size:.1f} % of the file")

    print("== the largest values inside the forward pass, for every valid weights file and every input "
          "(SPEC-0004, section 9; derived)")
    print(f"   limits used (SPEC-0004, sections 3 and 5): an RMSNorm of at most {N_LIMIT:,d} values, each within "
          f"RN_MAX = 2^26 - 1; eps <= 2^31 - 1; an int32 within {power(I32_MAG)}; a rotation table entry within "
          f"{power(ROT_MAX)}; EMB_M and EMB_C within 2^24 - 1; a GELU input within {power(GELU_IN_MAX)}; "
          f"the second factor within UP_MAX = 2^24 - 1")
    print("   'plus rounding': with the term 2^(s-1) that rshr adds before it divides")
    if not products_fit_every_header():
        sys.exit("a product bound of section 7 does not fit int32 for some valid header")
    print(f"   the bounds of the seven products are within 2^31 - 1 for every valid header (n_embd and d_head up to "
          f"{N_LIMIT:,d}, d_att up to {D_ATT_LIMIT:,d}, d_mlp up to {F_LIMIT:,d}): yes")
    print(f"   {'section':<9} {'value':<50} {'largest magnitude':>26}   {'that is':<11}  because")
    rows = magnitudes()
    for where, what, bound, why in rows:
        if bound > I64_MAX:
            sys.exit(f"{where}, {what}: {bound} does not fit a signed 64-bit integer")
        print(f"   {where:<9} {what:<50} {bound:>26,d}   {power(bound):<11}  {why}")
    print(f"   every one of the {len(rows)} is below 2^63, so it fits a signed 64-bit integer: yes")
    print("   the steps that are those of SPEC-0003 (Quantise, the linear layer, the scores, the attention weights, "
          "GELU) have its bounds: python3 -I model/m1_products.py")


# ---- the recorded runs ----
RE_RESULT = re.compile(r"^RESULT execute mode=(\w+) prompt=(\d+) reply=(\d+) weights_bytes=(\d+)"
                       r"(?: hints_bytes=(\d+))? cycles=(\d+) gas=(\d+) wall_s=([0-9.]+)")
RE_REGION = re.compile(r"^REGION (\S+) cycles=(\d+) calls=(\d+)$")
RE_PROGRAM = re.compile(r"^PROGRAM bytes=(\d+) sha256=([0-9a-f]{64})$")
STOP_RULE = 4               # plan/BUILD-PLAN.md, M10: more than four times GPT-2's cycles, report before renting


def parse_runs(path):
    """The runs of the guest in the record: for each `RESULT execute` line of the integer Gemma 3 (told by
    the size of its weights file) the regions printed before it. {(prompt, reply): run}, the first run of
    each request in mode checked."""
    header, int32_bytes, n8 = weights_file_bytes()
    size = header + int32_bytes + n8
    runs, regions, program = {}, {}, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = RE_PROGRAM.match(line)
            if m:
                program = (int(m.group(1)), m.group(2))
            m = RE_REGION.match(line)
            if m:
                regions[m.group(1)] = (int(m.group(2)), int(m.group(3)))
            m = RE_RESULT.match(line)
            if m:
                if int(m.group(4)) == size and m.group(1) == "checked":
                    key = (int(m.group(2)), int(m.group(3)))
                    runs.setdefault(key, {"hints_bytes": int(m.group(5) or 0), "cycles": int(m.group(6)),
                                          "gas": int(m.group(7)), "wall_s": float(m.group(8)),
                                          "regions": regions, "program": program})
                regions = {}
    return runs


# How the regions of the guest (crates/README.md, "Cycle tracking") are put together below.
def groups(regions):
    get = lambda name: regions.get(name, (0, 0))[0]
    names = ("1-attn", "2-scores", "3-mix", "4-proj", "5-fc", "6-mlp-proj", "7-head")
    weight_pass = sum(get("weight-pass-" + n) for n in names)
    challenges = sum(get("challenges-" + n) for n in names)
    take = sum(get("take-" + n) for n in names)
    product = sum(get("product-" + n) for n in names)
    other = get("other-embedding") + sum(get("other-after-" + n) for n in names)
    return [
        ("hashing the weights file (SHA-256)", get("hash-weights")),
        ("loading the weights file", get("load-weights")),
        ("the digest of the hints (Poseidon2)", get("hash-hints")),
        ("the one pass over every weight matrix", weight_pass),
        ("deriving the challenges", challenges),
        ("taking the hinted values", take),
        ("the sums of the checks", product - weight_pass - challenges - take),
        ("everything between the products", other),
        ("arg-max at the reply positions", get("argmax")),
        ("the digest of the logits (a test aid)", get("logits-digest")),
    ]


def from_the_runs(path, shown):
    runs = parse_runs(path)
    if not runs:
        sys.exit(f"{path}: no RESULT execute line of the integer Gemma 3 in mode checked")
    m7 = load("m7_guest")
    # The last step of the record of M7 is its final program, the first guest program at milestone
    # M10: the record of M10 prints its PROGRAM line before any other. (Until milestone M12 this
    # was also the program of crates/verifier/program.txt, and the comparison was made with that
    # file; M12 changed both programs, and the record of M10 keeps the one it ran beside.)
    name, _, m7_runs = m7.parse(m7.DEFAULT_TRANSCRIPT)[-1]
    last = m7.by_size(m7_runs)
    with open(os.path.join(HERE, "..", "research", "runs", "M10-exit-test.md"), encoding="utf-8") as f:
        recorded = re.search(r"^PROGRAM bytes=\d+ sha256=([0-9a-f]{64})$", f.read(), re.M).group(1)
    if any(run["program"][1] != recorded for run in m7_runs):
        sys.exit(f"step {name} of the record of M7 is not the first guest program of the record of M10")
    print(f"== the checked guest of the integer Gemma 3 in SP1's executor ({shown}), "
          f"beside GPT-2 124M with the program of milestone M7 (research/runs/M7-exit-test.md)")
    print(f"   {'request':<12} {'':<14} {'Gemma 3 270M':>18} {'GPT-2 124M':>18} {'ratio':>8}")
    for key in sorted(runs):
        run = runs[key]
        gpt2 = last.get(key) if last else None
        for what in ("cycles", "gas"):
            mine, theirs = run[what], (gpt2[what] if gpt2 else None)
            ratio = f"{mine / theirs:8.3f}" if theirs else "       -"
            unit = "cycles" if what == "cycles" else "PGU"
            theirs_text = f"{theirs:>18,d}" if theirs else f"{'not recorded':>18}"
            print(f"   {key[0]:>3} + {key[1]:<6} {unit + ' (measured)':<14} {mine:>18,d} {theirs_text} {ratio}  (ratio derived)")
        print(f"   {'':<12} {'hinted values':<14} {run['hints_bytes'] // 4:>18,d} {'':>18} {'':>8}  "
              f"(measured; the specification gives {hints(*key):,d})")
    full = runs.get((512, 512))
    if full and last and (512, 512) in last:
        limit = STOP_RULE * last[(512, 512)]["cycles"]
        print(f"== the stop rule of M10: the full request at more than {STOP_RULE} times the cycles of GPT-2's program "
              f"of M7, {limit:,d}")
        print(f"   {full['cycles']:,d} cycles (measured) is {full['cycles'] / last[(512, 512)]['cycles']:.3f} times "
              f"(derived): the rule {'FIRES' if full['cycles'] > limit else 'does not fire'}")
    for key in sorted(runs):
        run = runs[key]
        if not run["regions"]:
            continue
        print(f"== where the cycles of {key[0]} + {key[1]} tokens go (regions measured, sums and shares derived)")
        total = run["cycles"]
        listed = 0
        for name, cycles in groups(run["regions"]):
            listed += cycles
            print(f"   {name:<42} {cycles:>16,d}  {100.0 * cycles / total:5.1f} %")
        print(f"   {'everything else of the run':<42} {total - listed:>16,d}  {100.0 * (total - listed) / total:5.1f} %")
        get = lambda n: run["regions"].get(n, (0, 0))[0]
        head = (get("product-7-head") + get("other-after-7-head") + get("argmax") + get("logits-digest"))
        print(f"   of all of it, the output head with its arg-max and digest, {VOCAB:,d} logits at each of {key[1]} "
              f"positions: {head:,d}, {100.0 * head / total:.1f} %; without the pass over its matrix "
              f"{(head - get('weight-pass-7-head')) / key[1]:,.0f} cycles per reply position")
        fixed = get("hash-weights") + get("load-weights") + sum(
            get("weight-pass-" + n) for n in ("1-attn", "4-proj", "5-fc", "6-mlp-proj", "7-head"))
        print(f"   paid once per request whatever its length (hashing and loading the weights, the passes over "
              f"the matrices): {fixed:,d}, {100.0 * fixed / total:.1f} %")


def from_the_tamper_cases(path, shown):
    """The tamper cases of the record. The lines are those of `intgpt2-sp1 tamper`, which milestone M4
    defined; model/m4_tamper.py parses them, and its list of the guest's requirements is used here."""
    m4 = load("m4_tamper")
    runs, natives, sweeps, _ = m4.parse(path)
    run = m4.gpt2_run(runs, path)           # the run whose control executed the most cycles
    cases, control = run["cases"], m4.control_of(run)
    print(f"== the tamper cases of the integer Gemma 3 in {shown}")
    print("   A case that passes shows that this change was refused. It shows nothing about changes that were")
    print("   not tried, and no security claim follows from any count here.")
    passed = sum(1 for c in cases if c["pass"])
    if (run["count"], run["passed"]) != (len(cases), passed):
        sys.exit(f"the TAMPER line says {run['count']} cases and {run['passed']} passed; the CASE lines are "
                 f"{len(cases)} and {passed}")
    refused = [c for c in cases if c["expected"] != "accepted"]
    accepted = [c for c in cases if c["expected"] == "accepted"]
    print(f"   cases in the guest (measured): {len(cases)}; ended as expected: {passed}; did not: {run['failed']}")
    print(f"   expected to be refused: {len(refused)}; expected to be accepted: {len(accepted)} "
          f"({', '.join(c['name'] for c in accepted)})")
    print("   the refused cases, by the requirement of the guest that the case expects to refuse (counted here):")
    seen = 0
    for start, text in m4.REQUIREMENTS:
        group = [c for c in refused if c["expected"].startswith(start)]
        seen += len(group)
        print(f"   {len(group):>5}  {text}")
        if start == "check:":
            per = [sum(1 for c in group if c["expected"].startswith(f"check: product {k} ")) for k in range(1, 8)]
            print(f"          of them a check of product 1 to 7: {', '.join(str(n) for n in per)}")
    if seen != len(refused):
        sys.exit("a refused case expects a reason this script does not know")
    for c in refused:
        if c["pass"] and not c["guest"].startswith("exit code 1, 0 bytes of public values, panic at "):
            sys.exit(f"case {c['name']} passed without exit code 1, empty public values and a panic")
    print("   every refused case that passed: exit code 1, 0 bytes of public values, and a panic with the "
          "expected message (read from the lines)")
    commit = [c["cycles"] for c in refused if c["expected"].startswith("commitment:")]
    late = [c["cycles"] for c in refused if c["expected"].startswith("top-token rule:")]
    if commit:
        print(f"   a changed weight stops the guest after {min(commit):,d} cycles, "
              f"{100.0 * max(commit) / control['cycles']:.2f} % of the control (derived): after the hash of the "
              f"weights file")
    if late:
        print(f"   the top-token rule stops it after {min(late):,d} to {max(late):,d} cycles, "
              f"{100.0 * min(late) / control['cycles']:.2f} % to {100.0 * max(late) / control['cycles']:.2f} % of the "
              f"control (derived): after every check has passed")
    total = sum(c["cycles"] for c in cases)
    print(f"   all {len(cases)} guest runs together: {total:,d} cycles, {total / control['cycles']:.2f} times the "
          f"control (derived); {run['wall']:.1f} s of executor time (the sum the command printed)")
    request = parse_runs(path).get((16, 16))
    if request:
        same = (control["cycles"], control["gas"]) == (request["cycles"], request["gas"])
        print(f"   the control, {control['cycles']:,d} cycles and {control['gas']:,d} PGU, against the run of the same "
              f"request in the same file, {request['cycles']:,d} and {request['gas']:,d} (both measured): "
              f"{'the same' if same else 'DIFFERENT'}")
        if not same:
            sys.exit(1)
    for count, ok, failed in natives:
        print(f"   the same cases run natively (measured): {count}; ended as expected: {ok}; did not: {failed}")
    for sweep in sweeps:
        print(f"   a native sweep (measured): {sweep['values']:,d} of {sweep['of']:,d} hinted values, {sweep['ways']} "
              f"ways each, seed {sweep['seed']}: {sweep['tried']:,d} changed sets of hints tried, "
              f"{sweep['rejected']:,d} rejected by the expected check, {sweep['otherwise']} otherwise")


def from_the_calibration(path):
    """What the converter's float copy saw on the calibration text (SPEC-0004, section 8), from its report."""
    import json

    if not os.path.exists(path):
        sys.exit(f"{path} does not exist; scripts/m10-setup.sh writes it")
    with open(path, encoding="utf-8") as f:
        report = json.load(f)
    seen = report["largest_seen_in_calibration"]
    flat = lambda v: [x for item in v for x in (flat(item) if isinstance(item, list) else [item])]
    print(f"== the largest magnitudes that the converter's float copy saw on the calibration text, "
          f"{report['calibration_texts']} texts and {report['calibration_tokens']} tokens (measured; the weights file "
          f"of this report has the SHA-256 {report['sha256']})")
    names = [("resid", "the residual stream"), ("q_raw", "queries before their norm"), ("k_raw", "keys before their norm"),
             ("attn_out", "the output of product 4, before its norm"), ("mlp_out", "the output of product 6, before its norm"),
             ("q", "queries after norm and rotation"), ("k", "keys after norm and rotation"), ("v", "values")]
    for key, what in names:
        per_block = [max(flat([row])) for row in seen[key]]
        print(f"   {what:<44} {max(per_block):>12,.1f} in block {per_block.index(max(per_block))}; the smallest of the "
              f"blocks' largest values {min(per_block):,.1f}")
    largest = max(flat(seen["resid"]))
    holds = (RES_MAX + 1) / 256
    print(f"   the residual stream is kept in units of 2^-8 within RES_MAX = 2^26 - 1, which holds magnitudes up to "
          f"{holds:,.0f}: {holds / largest:.2f} times the largest seen (derived)")
    first = (M1.RES_MAX + 1) / 1024
    print(f"   the format of SPEC-0003, units of 2^-10 within 2^24 - 1, holds magnitudes up to {first:,.0f}: "
          f"{'less' if first < largest else 'more'} than the largest seen here (derived)")


def main():
    args = sys.argv[1:]
    if args[:1] == ["--calibration"]:
        from_the_calibration(args[1] if len(args) > 1 else os.path.join(HERE, "..", "out", "gemma3-convert-report.json"))
        return
    # A file is named as it was given, so that a script that scrubs its own paths finds it.
    given = (args[1], args[1]) if len(args) > 1 else (DEFAULT_RECORD, "research/runs/M10-exit-test.md")
    if args[:1] == ["--runs"]:
        from_the_runs(*given)
    elif args[:1] == ["--tamper"]:
        from_the_tamper_cases(*given)
    elif args:
        sys.exit("usage: python3 -I model/m10_gemma3.py [--runs [file] | --tamper [file] | --calibration [report]]")
    else:
        from_the_specification()


if __name__ == "__main__":
    main()
