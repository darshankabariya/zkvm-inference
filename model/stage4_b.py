#!/usr/bin/env python3
"""Build B of Stage 4, costed before any of it is built: the field, the cells a request commits to, the
commitment, the gas of the verifier in SP1's guest, and a first estimate of the tensor prover's time on two
cards (plan/ROADMAP.md, item 9; plan/DECISIONS.md, D-024 and D-025; docs/07-stage4-build-b.md).

Run: python3 -I model/stage4_b.py [--check]

--check prints the same, then requires every figure listed at the end to stand, written as printed, in
docs/07-stage4-build-b.md.

What is derived, in this order:

1. The field. Every value of SPEC-0003 and SPEC-0004 with its bound for every valid weights file, as
   model/m1_products.py and model/m10_gemma3.py derive them, and the values build B adds (what a clamp, a
   maximum, a division and the arg-max compare). For each of three fields: which bounds a signed value of
   the field can hold. The design needs every value, with its rounding term, below 2^63 - 2^32 in magnitude,
   so that the value plus 2^63 is one number below the modulus of Goldilocks; the script stops if one is not.

2. The cells. A committed cell is a number below 2^16, shown to be so by a lookup. Each operation of the two
   forward passes is written as gadgets (a rounding shift, a clamp, a quantisation, a table), each with its
   cells, lookups and identities; the shapes give the count for a request of 512 + 512 tokens. Three ways of
   packing are counted: no place wasted, tensors cut into boxes whose sides are powers of two, and every
   side padded to a power of two.

3. The commitment: Reed-Solomon columns of 2^24 cells at rate 1/2, one Merkle tree over their rows, and what
   each card's memory holds of it.

4. The gas of verifying the tensor proof in SP1's guest, from the unit costs of milestone M14
   (model/m14_verifier.py, measured) and this design's counts. A sumcheck round of a degree above 3 is
   extrapolated from M14's degrees 2 and 3 (projected).

5. A first estimate of the tensor prover's time on each card (projected). The work is counted in three
   lanes: 8-bit multiply-accumulates on the tensor cores, instructions on the 32-bit integer lanes, bytes
   moved through the card's memory. The counts per cell and per lookup are assumptions of this script, each
   named in COST, and so is the mix of instructions of each kind of integer work (MIX). The rates are
   NVIDIA's (asserted), here called the peak rates: the datasheets for memory and the tensor cores; for the
   integer lanes, the rate of each kind of instruction in NVIDIA's table of instruction throughput (TABLE5),
   times the card's multiprocessors and clock. The time at the peak rates is a floor that no program
   reaches; the estimate is that time divided by the share of the peak rates a prover reaches, which is not
   known. One measured share stands beside it: what the serving run of M12's third machine reached of that
   card's datasheet rate.

6. The first slice (milestone M15): its cells and the gas the same counts predict for its verifier.

Grades: M14's unit costs and M12's times are measured; the datasheet figures, NVIDIA's table of instruction
throughput and the serving time of the inference-proofs benchmark are asserted; the counts and the gas are
derived; every time of the tensor prover is projected. No security claim: no parameter here is claimed to give
any level of security, and the number of queries is SP1's formula copied to count what a verifier opens and for
nothing else. Nothing of build B exists; no figure here was measured on a tensor prover. No figure here compares
the speed of two provers.
Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
scripts/m10-setup.sh downloads it, and whoever runs that script is bound by them.
"""
import importlib.util
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
NOTE = os.path.join(ROOT, "docs", "07-stage4-build-b.md")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


V = load("m14_verifier")          # the unit costs and the counts of milestone M14
M1, M10, M13 = V.M1, V.M10, V.M13
MODELS = {"gpt2": "GPT-2 124M", "gemma3": "Gemma 3 270M"}

# ---- 1. the field ----
KOALABEAR, MERSENNE61, GOLDILOCKS = V.PRIMES["kb4"], V.PRIMES["m61"], V.PRIMES["gl2"]
FIELDS = (("KoalaBear, 2^31 - 2^24 + 1", KOALABEAR), ("2^61 - 1", MERSENNE61),
          ("Goldilocks, 2^64 - 2^32 + 1", GOLDILOCKS))
OFFSET = 1 << 63                  # added to a signed value before it is cut into cells
ROOM = OFFSET - (1 << 32)         # a value with its rounding term stays below this in magnitude
# The values of the two specifications that are never negative: they need no offset, only to be below the
# modulus. Named as the models' scripts name them; any other value is taken as signed.
NEVER_NEGATIVE = ("sum_j c[j]^2", "sum_j x[j]^2", "var", "ms", "sum_j e[j]", "e[j] * inv", "inv x (the sum")
CHOICE = "gl2"                    # Goldilocks, challenges in its extension of degree 2 (as M14 measured it)

# ---- 2. the cells ----
LIMB = 16                         # bits of a committed cell
RANGE_ROWS = 1 << (LIMB + 1)      # the table of (width w, value below 2^w), w from 0 to 16
GRID = 4                          # the square of positions is cut into GRID x GRID squares
ROW_CELLS = {"norm": 40, "softmax": 16, "linear": 12, "quantise": 8}    # an allowance: cells a row of each kind
EXCEPTIONS = 1 << 20              # an allowance: rows of the table of exceptions, per lookup argument

# ---- 3. the commitment ----
RATE_LOG = 1                      # Reed-Solomon at rate 1/2
HEIGHT_LOG = 24                   # a column holds 2^24 cells
PIECE_LOG = 28                    # a lookup argument takes at most 2^28 lookups
DIGEST_PERMS = 2                  # calls of Poseidon2 that take a SHA-256 digest into the tree
FIELD = {"gl2": {"bytes": 8, "words": 3, "ext": 16, "name": "Goldilocks^2"},
         "kb4": {"bytes": 4, "words": 1, "ext": 16, "name": "KoalaBear^4"}}
ZERO_DEGREE = 6                   # a zero-check round: identities of degree 4, the selector, the equality term
WEIGHT_CLAIMS = {"gpt2": (22, 10), "gemma3": (26, 9)}   # arrays of the weights a block reads, and those read once
TOKEN_USES = 4                    # the tokens enter twice in the embedding and twice in the arg-max
CLAIM_BYTES = 4 * 6 + 32 + 16     # the claim of SPEC-0001, section 9, without its tokens

# ---- 5. the cards (asserted: NVIDIA's datasheets, as research/evidence/stage4-b-readings.md quotes them) ----
# "sms" and "clock" give the integer lanes' rates with TABLE5. The L40S's datasheet prints 18,176 CUDA cores
# and no clock: 142 multiprocessors of 128 cores (the Ada whitepaper, V2.02, Appendix C, which lists the L40,
# the same 18,176 cores, as 142 multiprocessors), and the clock derived from its single-precision rate, two
# operations a core a cycle. The H200's datasheet prints neither: those of the H100 SXM5 in the H100
# whitepaper, V1.04, Table 3 (132 multiprocessors; 1,980 MHz, the boost clock for single precision) are
# taken, an assumption that main() checks against the H200's datasheet rate in single precision.
CARDS = {
    "L40S": {"name": "NVIDIA L40S", "memory": 48e9, "bandwidth": 864e9, "int8": 733e12, "fp32": 91.6e12,
             "bf16": 362.05e12, "sms": 142, "clock": 91.6e12 / (2 * 18176),
             "note": "datasheet 3110647, FEB24; the figures without sparsity",
             "sm_note": "18,176 CUDA cores on the datasheet, 128 a multiprocessor (the Ada whitepaper, V2.02); "
                        "the clock derived from the datasheet's single-precision rate; it prints no clock"},
    "H200": {"name": "NVIDIA H200", "memory": 141e9, "bandwidth": 4.8e12, "int8": 3958e12 / 2, "fp32": 67e12,
             "bf16": 1979e12 / 2, "sms": 132, "clock": 1.98e9,
             "note": "datasheet 3512650, NOV24, preliminary; it prints the tensor rates with sparsity only, "
                     "and half of each is taken here, as the H100 whitepaper prints for the same figures",
             "sm_note": "the H100 SXM5's, H100 whitepaper V1.04, Table 3: the H200's datasheet prints neither; "
                        "an assumption"},
}
# NVIDIA, CUDA C++ Best Practices Guide 13.5 (last updated 2 Nov 2026), section 12.1.1, Table 5: results a clock
# cycle a multiprocessor, the same for compute capabilities 8.9 (the L40S) and 9.0 (the H200). Read 7 Dec 2026;
# research/evidence/stage4-b-readings.md quotes the rows (asserted).
TABLE5 = {
    "fp32": 128,     # 32-bit floating-point add, multiply, multiply-add
    "add": 128,      # 32-bit integer add, subtract
    "add_x": 64,     # 32-bit integer extended-precision add, extended-precision subtract, 3-operand addition
    "mad": 64,       # 32-bit integer multiply, multiply-add
    "mad_x": 32,     # 32-bit integer extended-precision multiply-add (footnote 6 of the row above)
    "shift": 64,     # 32-bit integer shift
    "logic": 64,     # 32-bit bitwise AND, OR, XOR
}
# The instructions of one unit of each kind of integer work, by the row of TABLE5 it runs at: assumptions of
# this script, as COST, except SHA-256's, which are the operations of its specification counted.
MIX = {
    # a Goldilocks multiplication: the 64 x 64-bit product from eight 32-bit multiplies, two plain and six
    # that carry, then sixteen additions and subtractions with carry for the carries and the reduction modulo p
    "gl_mul": {"mad": 2, "mad_x": 6, "add_x": 16},
    "gl_add": {"add_x": 4},          # a 64-bit addition with its carry, and p taken off if it overflows
    # a KoalaBear multiplication: a 32 x 32-bit product, both halves, and a Montgomery reduction; an addition
    "kb_mul": {"mad": 4, "add": 4},
    "kb_add": {"add": 2},
    # SHA-256 on a block of 64 bytes, FIPS 180-4, section 6.2.2: each of 64 rounds 7 additions, 6 rotations
    # and 13 logical operations; each of 48 words of the message schedule 3 additions, 4 rotations, 2 shifts
    # and 4 exclusive ors; 8 additions at the end. A rotation is taken as one instruction at the shift rate.
    "sha256_block": {"add": 64 * 7 + 48 * 3 + 8, "shift": 64 * 6 + 48 * 6, "logic": 64 * 13 + 48 * 4},
    # one call of SP1's Poseidon2, for the tree's levels: its field is 31 bits, so its products are plain
    "poseidon2": {"mad": 6000},
    "cell": {"shift": 8, "logic": 8},    # cutting a value into a cell: shifts and masks
    "lookup": {"add": 8},                # one addition into the table's count of uses
}
# What one unit of each kind of work costs on a card: assumptions of this script, to be replaced by counts
# measured on the first slice.
COST = {
    "cell_bytes": 4,              # a cell is written once and read once, 2 bytes each time
    "lookup_bytes": 8,
    "encode_passes": 4,           # times an encoding reads and writes its 16 bytes a cell
    "ext_mul_muls": 3,            # a multiplication in the extension: three in Goldilocks and seven additions
    "ext_mul_adds": 7,
    "ext_add_adds": 2,            # an addition in the extension: two in Goldilocks
    "zero_muls_cell": 16,         # multiplications in the extension a cell, over all rounds of a zero-check
    "zero_bytes_cell": 40,
    "lookup_muls": 43,            # asserted: ePrint 2023/1284, section 3.3, a term of the fractional sum
    "lookup_adds": 29,
    "lookup_bytes_argument": 400,  # the layers of the fractional sum written once and read by their sumchecks
    "piece_live_bytes": 96,       # bytes held on the card a lookup, while its argument runs
    "digits_field": 16,           # bytes of an element of the extension
    "digits_cell": 2,             # bytes of a cell or of an activation
    "digits_weight": 1,
    "small_rounds": 5,            # rounds of the batching sumcheck done on the cells as bytes
    "state_bytes_row": 96,        # SHA-256's state and buffer, kept for each row while columns are encoded
    "reserve_bytes": 4e9,
}
SERVING_H200 = {"gpt2": 0.010218473472005208}    # asserted: GPU-seconds a reply, inference-proofs release v1.0
SCENARIOS = (("three times the share the serving run reached", 3.0), ("the share the serving run reached", 1.0),
             ("a third of it", 1 / 3))
GOAL, LINE = 10_000, 20_000       # times the serving time: the project's goal, and the line of roadmap item 9's stop rule

# ---- 6. the first slice ----
SLICE_POSITIONS = (16, 1024)
SLICE_ROW_CELLS = 20
SLICE_EXCEPTIONS = 64             # an allowance: rows of the slice's table of exceptions, per position


# ---------------------------------------------------------------------------------------------------------
# 1. the field

def two_adicity(n):
    return (n & -n).bit_length() - 1


def values(model):
    """[(section, value, bound, why)]: every value of the model's specification with its bound for every valid
    file, from the model's own script, then the values build B adds."""
    m = M1 if model == "gpt2" else M10
    rows = [tuple(r[:4]) for r in m.magnitudes()]
    out = M1.rshr_mag(M1.I32_MAX * M1.I32_MAG, 1) + M1.I32_MAG
    rows += [
        ("7", "a result of a matrix product", M1.I32_MAX, "the bound of section 7, for every valid file"),
        ("B", "a value before its clamp, less the clamped value", out + m.RES_MAX + M1.I32_MAG,
         "the largest clamped value is a linear layer's output added to the residual; a clamp's bound is "
         "an int32 at most"),
        ("B", "inv x (the sum it divides), and (s + 1)^2 for a square root s", 1 << 62,
         "inv is floor(2^62 / sum); s is below 2^31"),
        ("B", "the top logit less another logit, less 0 or 1", 1 << 32, "two int32 values"),
    ]
    return rows


def print_field():
    print("== 1. the field (derived: the bounds are those of model/m1_products.py and model/m10_gemma3.py, "
          "for every valid weights file)")
    for name, p in FIELDS:
        print(f"   {name}: {p:,d}; the largest power of two that divides p - 1 is 2^{two_adicity(p - 1)}, "
              f"and p^2 - 1, 2^{two_adicity(p * p - 1)}")
    fits = {}
    for model, title in MODELS.items():
        rows = values(model)
        signed = [r for r in rows if not r[1].startswith(NEVER_NEGATIVE)]
        unsigned = [r for r in rows if r[1].startswith(NEVER_NEGATIVE)]
        over = [r for r in signed if r[2] >= ROOM] + [r for r in unsigned if r[2] >= GOLDILOCKS]
        if over:
            sys.exit(f"{title}: {over[0][1]} is not below 2^63 - 2^32, or not below the modulus if it is never "
                     f"negative; the cells of this script do not hold it")
        counts = [sum(1 for r in signed if r[2] <= (p - 1) // 2) + sum(1 for r in unsigned if r[2] < p)
                  for _, p in FIELDS]
        fits[model] = (len(rows), counts)
        a, b = max(signed, key=lambda r: r[2]), max(unsigned, key=lambda r: r[2])
        print(f"   {title}: {len(rows)} values, {len(unsigned)} of them never negative. Held by one element of "
              f"the field, with nothing else done: "
              + "; ".join(f"{name.split(',')[0]} {c}" for (name, _), c in zip(FIELDS, counts)))
        print(f"      the largest signed value: {a[1]}, {a[2]:,d}, {a[2] / ROOM * 100:.1f} % of 2^63 - 2^32; the "
              f"largest that is never negative: {b[1]}, {b[2]:,d}, {b[2] / GOLDILOCKS * 100:.1f} % of "
              f"Goldilocks' modulus")
    product = max(r[2] for r in values("gpt2") if r[0] == "7")
    print(f"   a result of a matrix product is bounded by {product:,d}; signed, it has {2 * product + 1:,d} "
          f"possible values, {(2 * product + 1) / KOALABEAR:.2f} times KoalaBear's modulus")
    example = M1.GELU_IN_MAX
    print(f"   why a quotient and a remainder are not enough: Goldilocks' modulus over 2^40 is "
          f"{GOLDILOCKS / (1 << 40):,.2f}, so a quotient moved by about 2^24 = {example:,d} still satisfies "
          f"x = q * 2^40 + rem in the field; a clamp to 2^24 does not see it. The cells below hold the whole "
          f"of x + 2^63 instead")
    return fits


# ---------------------------------------------------------------------------------------------------------
# 2. the cells: gadgets, then the operations of the two forward passes

def limbs(bound):
    """Cells of 16 bits that hold an integer from 0 to bound."""
    return max(1, -(-bound.bit_length() // LIMB))


def rounding(bound, shift=None):
    """rshr of a value x with |x + half| <= bound: x + half + offset is cut into cells, the offset the least
    power of two above the bound; one cell is split where the shift falls, unless the shift is a fixed
    multiple of 16. (cells, lookups, identities)."""
    if bound >= ROOM:
        sys.exit(f"a rounded value of magnitude {bound:,d} is not below 2^63 - 2^32")
    n = limbs((2 << bound.bit_length()) - 1)
    split = 0 if (shift is not None and shift % LIMB == 0) else 1
    return n + split, n + split, 1


def clamp(c, int32=False):
    """clamp(v, -c, c): the result plus c in cells and, when it needs more than one cell, c less the result
    as well; a flag of three values; one conditional lookup into the table of exceptions for a saturated
    value. An int32 clamp is two full cells."""
    n = 2 if int32 else limbs(2 * c)
    if int32 or n == 1:
        return n + 1, (n if int32 else 2) + 1, 3
    return 2 * n + 1, 2 * n + 1, 3


def quantise(bound):
    """Quantise of SPEC-0003, section 4.4, on values of magnitude `bound`: the rounding by the row's shift,
    the clamp, a mark on the element that shows the shift is not too large, and two conditional lookups
    (that element, and a saturated element's upper edge)."""
    r = rounding(bound + (1 << (M1.SHIFT_CAP - 1)))
    c = clamp((1 << 14) - 1)
    return r[0] + c[0] + 1, r[1] + c[1] + 2, r[2] + c[2] + 3


def add(*parts):
    return tuple(sum(p[i] for p in parts) for i in range(3))


LINEAR = M1.I32_MAX * M1.I32_MAG + (1 << (M1.K_LIMIT - 1))        # Y * M and its rounding term
EXP_E = limbs(M1.EXP_TOP)                                         # an entry of the exp table
SCORE = add(rounding(LINEAR),                                     # z = rshr(S * SCORE_M, SCORE_K)
            (1, 0, 2),                                            # whether zmax - z is outside the table
            (limbs((1 << 62) - 1), limbs((1 << 62) - 1), 1),      # zmax - z, less n_exp when outside
            (EXP_E, EXP_E + 1, 1),                                # e, and its lookup in the table
            (limbs((1 << 46) - 1) + limbs(M1.P_ROW_SUM), limbs((1 << 46) - 1) + limbs(M1.P_ROW_SUM), 1),
            (1, 0, 2))                                            # the mark on the largest z of the row
LOGIT = add(rounding(LINEAR), clamp(None, int32=True), (2, 2, 1))  # and the top logit less this one


def looked_at(t, window):
    """(pairs, squares of side t / GRID that hold one): the positions j that a position looks at, 0..pos, or
    the last `window` of them."""
    side = t // GRID
    pairs, squares = 0, set()
    for pos in range(t):
        lo = 0 if window is None else max(0, pos + 1 - window)
        pairs += pos + 1 - lo
        squares.update((pos // side, c) for c in range(lo // side, pos // side + 1))
    return pairs, len(squares)


def pow2(n):
    return 1 << V.log2_ceil(n)


def sizes(dims):
    """(elements, places when cut into boxes, places when padded, boxes) of a tensor. A side that is not a
    power of two is cut by its binary digits (768 = 512 + 256); the pairs of positions are cut into squares."""
    if dims[0] == "pairs":
        _, t, window, heads = dims
        pairs, squares = looked_at(t, window)
        side = t // GRID
        return pairs * heads, squares * side * side * heads, t * t * pow2(heads), squares * bin(heads).count("1")
    return (math.prod(dims), math.prod(dims), math.prod(pow2(d) for d in dims),
            math.prod(bin(d).count("1") for d in dims))


def domain(name, kind, count, dims, gadget, results=0):
    e, boxed, padded, boxes = sizes(dims)
    return {"name": name, "kind": kind, "count": count, "dims": dims, "cells": gadget[0], "lookups": gadget[1],
            "identities": gadget[2], "elements": e, "boxed": boxed, "padded": padded, "boxes": boxes,
            "results": results}


def gpt2_domains(p, r):
    m, t = M1, p + r
    resid = add(rounding(LINEAR), clamp(m.RES_MAX))
    ln_n = (1 << 14) * math.isqrt(m.D_LIMIT) + 1
    ln_o = m.rshr_mag(ln_n * m.I32_MAG, 8) + m.I32_MAG
    norm = add(rounding(2 * m.RES_MAX * (1 << 32) + (1 << 42)),          # n = rshr(c * inv, 48 - h)
               rounding(ln_n * m.I32_MAG + (1 << 7), 8),                 # o = rshr(n * G, 8) + B
               quantise(ln_o))
    narrow = add(rounding(LINEAR), clamp(m.V_MAX))
    unit = add(rounding(LINEAR), clamp(m.GELU_IN_MAX), (1, 2, 3),        # the branch of GELU, its two lookups
               quantise(max(m.I32_MAG, m.GELU_IN_MAX << 6)))
    rows = (2 * ROW_CELLS["norm"] + m.H * ROW_CELLS["softmax"] + 4 * ROW_CELLS["linear"]
            + 4 * ROW_CELLS["quantise"])
    L = m.L
    return [
        domain("embedding", "once", 1, (t, m.D),
               add(rounding(m.I8_MAG * m.EMB_MAG ** 2 + (1 << 61)), clamp(m.RES_MAX))),
        domain("LayerNorm and Quantise, twice a block", "block", 2 * L, (t, m.D), norm),
        domain("queries and keys (product 1)", "block", L, (t, 2 * m.D), narrow, 1),
        domain("values (product 1)", "block", L, (t, m.D), narrow, 1),
        domain("attention scores to weights (product 2)", "block", L, ("pairs", t, None, m.H), SCORE, 1),
        domain("Quantise of the mix (product 3)", "block", L, (t, m.D), quantise(m.P_ROW_SUM * m.V_MAX), 1),
        domain("residual additions (products 4 and 6)", "block", 2 * L, (t, m.D), resid, 1),
        domain("MLP hidden units (product 5, GELU, Quantise)", "block", L, (t, m.F), unit, 1),
        domain("values of a row (an allowance)", "block", L, (t,), (rows, rows, rows)),
        domain("LayerNorm and Quantise before the head", "once", 1, (r, m.D), norm),
        domain("logits and the arg-max (product 7)", "once", 1, (r, m.VOCAB), LOGIT, 1),
    ]


def gemma3_domains(p, r):
    m, t = M10, p + r
    rn_m = (1 << 24) * (math.isqrt(m.N_LIMIT) + 1) + 1
    rn_o = M1.rshr_mag(rn_m * M1.I32_MAG, 20)
    rn = add(rounding(m.RN_MAX * (1 << 32) + (1 << 33)),                 # m = rshr(x * inv, 38 - h)
             rounding(rn_m * M1.I32_MAG + (1 << 19), 20))                # o = rshr(m * G, 20)
    norm = add(rn, quantise(rn_o))
    wide = add(rounding(LINEAR), clamp(m.RN_MAX))
    turned = add(wide, rn, rounding(2 * rn_o * m.ROT_MAX + (1 << 61)), clamp(M1.qk_bound(m.D_HEAD)))
    back = add(wide, rn, rounding(rn_o + (1 << 11), 12), clamp(m.RES_MAX))
    hid = M1.rshr_mag(M1.I32_MAG * m.UP_MAX, 12)
    unit = add(rounding(LINEAR), clamp(m.GELU_IN_MAX),                   # g
               rounding(LINEAR), clamp(m.UP_MAX),                        # up
               (1 + limbs(2 * M1.I32_MAG - 1), 2 + limbs(2 * M1.I32_MAG - 1), 4),    # GELU's branch and value
               rounding(M1.I32_MAG * m.UP_MAX + (1 << 11), 12),          # hid = rshr(Gelu(g) * up, 12)
               quantise(hid))
    norms = 4 + m.H + m.G
    rows = (norms * ROW_CELLS["norm"] + m.H * ROW_CELLS["softmax"] + 4 * ROW_CELLS["linear"]
            + 4 * ROW_CELLS["quantise"])
    L = m.L
    local = sum(1 for l in range(L) if (l + 1) % 6 != 0)                 # as model/m10_gemma3.py, unused_scores
    return [
        domain("embedding", "once", 1, (t, m.D),
               add(rounding(M1.I8_MAG * M1.EMB_MAG ** 2 + (1 << 61)), clamp(m.RES_MAX))),
        domain("RMSNorm and Quantise, twice a block", "block", 2 * L, (t, m.D), norm),
        domain("queries: clamp, RMSNorm, rotation (product 1)", "block", L, (t, m.H * m.D_HEAD), turned, 1),
        domain("keys: the same (product 1)", "block", L, (t, m.G * m.D_HEAD), turned, 1),
        domain("values (product 1)", "block", L, (t, m.G * m.D_HEAD), add(rounding(LINEAR), clamp(m.V_MAX)), 1),
        domain("attention scores to weights, local blocks (product 2)", "local", local,
               ("pairs", t, m.WINDOW, m.H), SCORE, 1),
        domain("attention scores to weights, the other blocks (product 2)", "global", L - local,
               ("pairs", t, None, m.H), SCORE, 1),
        domain("Quantise of the mix (product 3)", "block", L, (t, m.D_ATT), quantise(m.P_ROW_SUM * m.V_MAX), 1),
        domain("second norms and residual additions (products 4 and 6)", "block", 2 * L, (t, m.D), back, 1),
        domain("MLP hidden units (product 5, GELU, the product of two, Quantise)", "block", L, (t, m.F), unit, 2),
        domain("values of a row (an allowance)", "block", L, (t,), (rows, rows, rows)),
        domain("RMSNorm and Quantise before the head", "once", 1, (r, m.D), norm),
        domain("logits and the arg-max (product 7)", "once", 1, (r, m.VOCAB), LOGIT, 1),
    ]


def plan(model):
    """The request of 512 + 512 tokens as build B would prove it: its domains, and what the verifier counts."""
    s = V.shape(model)
    p, r = s["p"], s["r"]
    domains = gpt2_domains(p, r) if model == "gpt2" else gemma3_domains(p, r)
    results = sum(d["count"] * d["elements"] * d["results"] for d in domains)
    unused = M10.unused_scores(p, r)[0] if model == "gemma3" else 0
    if results + unused != s["hints"]:
        sys.exit(f"{s['name']}: the domains hold {results:,d} product results and {unused:,d} unused scores, "
                 f"not the {s['hints']:,d} of the model's script")
    c = V.counts(s, True)
    norms = sum(d["count"] for d in domains if "Norm" in d["name"] or "norms" in d["name"])
    if model == "gemma3":
        norms += 2 * M10.L                                    # the norms of the queries and of the keys
    square_rounds = sum(d["count"] * V.log2_ceil(d["padded"]) for d in domains
                        if "Norm" in d["name"] or "norms" in d["name"] or d["name"].startswith(("queries", "keys")))
    per_block, once = WEIGHT_CLAIMS[model]
    exception = limbs(OFFSET - 1)                              # cells of an exception: a number below 2^63
    rows = RANGE_ROWS + s["tables"]["exp"] + s["tables"]["gelu"] + EXCEPTIONS
    tables = rows + EXCEPTIONS * exception                     # leaves a lookup argument has beside its lookups
    arguments = sum(blocks * a for blocks, _, a, _ in pieces(domains, tables))
    # What each lookup argument commits to beside the cells above: how often each row of its tables is used
    # (one element of the field a row, not a cell of 16 bits), and its exceptions, cut into cells.
    domains += [
        domain("counts of uses of the tables' rows, one set a lookup argument", "tables", arguments, (pow2(rows),),
               (1, 0, 0)),
        domain("the exceptions, one table a lookup argument (an allowance)", "tables", arguments, (EXCEPTIONS,),
               (exception, exception, 1)),
    ]
    macs = (V.load("designs").gpt2(p, r)["macs"] if model == "gpt2"
            else sum(row[5] for row in M10.products(p, r)))
    embedding = 2 * (V.log2_ceil(s["vocab"]) + 1)              # the token's row of HEAD_W, and its EMB_M
    return {"model": model, "name": s["name"], "shape": s, "domains": domains,
            "matmul_rounds": c["matmul_rounds"] + embedding,
            "matmul_claims": c["claims"] + 2, "norms": norms, "square_rounds": square_rounds,
            "pieces": pieces(domains, tables), "tables": tables, "weights": s["weights"],
            "weight_claims": per_block * s["L"] + once, "tokens": p + r, "vocab": s["vocab"],
            "claim_bytes": CLAIM_BYTES + 4 * (p + r), "macs": macs, "hints": s["hints"]}


def pieces(domains, tables):
    """[(blocks, lookups a block, arguments a block, leaves an argument)]: one lookup argument a block, cut
    where a block has more than 2^PIECE_LOG lookups; what is proved once is one more group."""
    each = sum(d["count"] // max(1, blocks_of(domains)) * d["elements"] * d["lookups"]
               for d in domains if d["kind"] == "block")
    groups = []
    kinds = [d for d in domains if d["kind"] in ("local", "global")]
    if kinds:
        for d in kinds:
            groups.append((d["count"], each + d["elements"] * d["lookups"]))
    else:
        groups.append((blocks_of(domains), each))
    groups.append((1, sum(d["count"] * d["elements"] * d["lookups"] for d in domains if d["kind"] == "once")))
    out = []
    for blocks, lookups in groups:
        n = math.ceil(lookups / (1 << PIECE_LOG))
        out.append((blocks, lookups, n, math.ceil(lookups / n) + tables))
    return out


def blocks_of(domains):
    """The number of blocks: the count of a domain that a block has once."""
    return min(d["count"] for d in domains if d["kind"] == "block")


def totals(pl, packing="boxes"):
    key = {"dense": "elements", "boxes": "boxed", "padded": "padded"}[packing]
    cells = sum(d["count"] * d[key] * d["cells"] for d in pl["domains"])
    lookups = sum(d["count"] * d["elements"] * d["lookups"] for d in pl["domains"])
    identities = sum(d["count"] * d["elements"] * d["identities"] for d in pl["domains"])
    return cells, lookups, identities


def print_cells(pl):
    dense, lookups, identities = totals(pl, "dense")
    boxed, padded = totals(pl, "boxes")[0], totals(pl, "padded")[0]
    print(f"-- {pl['name']}, 512 + 512 tokens: the cells of the request (derived from the shapes and the gadgets)")
    print(f"   {'operation':<66} {'times':>5} {'elements':>12} {'cells':>6} {'lookups':>8} {'cells in all':>15} {'share':>7}")
    for d in pl["domains"]:
        n = d["count"] * d["elements"] * d["cells"]
        print(f"   {d['name']:<66} {d['count']:>5} {d['elements']:>12,d} {d['cells']:>6} {d['lookups']:>8} "
              f"{n:>15,d} {n / dense * 100:>6.1f} %")
    print(f"   cells: {dense:,d} = 2^{math.log2(dense):.2f} with no place wasted; {boxed:,d} = "
          f"2^{math.log2(boxed):.2f} cut into boxes ({boxed / dense:.3f} x); {padded:,d} = 2^{math.log2(padded):.2f} "
          f"with every side padded ({padded / dense:.2f} x)")
    print(f"   lookups: {lookups:,d} ({lookups / dense:.2f} a cell); identities: {identities:,d}; "
          f"against the {pl['hints']:,d} results of the matrix products: {dense / pl['hints']:.1f} cells a result "
          f"(M14 took 4)")
    return {"dense": dense, "boxed": boxed, "padded": padded, "lookups": lookups, "identities": identities}


# ---------------------------------------------------------------------------------------------------------
# 3. the commitment

def queries(rate_log):
    """SP1's unique_decoding_queries (sp1-primitives 6.10.0, src/fri_params.rs, lines 47 to 59) at another
    rate: copied to count queries and for nothing else."""
    b = V.BASEFOLD
    return math.ceil(-(b["sp1_constant"] - b["grinding_bits"]) / math.log2(0.5 + 0.5 ** (rate_log + 1)))


def committed(cells, height=HEIGHT_LOG, rate_log=RATE_LOG):
    n = V.log2_ceil(cells)
    h = min(height, n)
    columns = math.ceil(cells / (1 << h))
    return {"n": n, "h": h, "columns": columns, "rows": 1 << (h + rate_log),
            "codeword": columns * (1 << (h + rate_log)) * FIELD[CHOICE]["bytes"]}


def memory(card, cells):
    """What the card holds while it commits: the cells as 2 bytes each, SHA-256's state of every row, and as
    many columns at a time as the rest holds (a column in and a column out)."""
    c = committed(cells)
    trace = cells * 2
    states = c["rows"] * COST["state_bytes_row"]
    column = 2 * c["rows"] * FIELD[CHOICE]["bytes"]
    free = CARDS[card]["memory"] - trace - states - COST["reserve_bytes"]
    at_once = int(free // column)
    return {"trace": trace, "states": states, "at_once": at_once,
            "batches": math.ceil(c["columns"] / at_once) if at_once > 0 else None,
            "piece": (1 << PIECE_LOG) * COST["piece_live_bytes"], "free": free}


def print_commitment(pl, n):
    c, w = committed(n["boxed"]), committed(pl["weights"])
    print(f"-- {pl['name']}: the commitment (derived)")
    print(f"   the request: {n['boxed']:,d} cells in {c['columns']} columns of 2^{c['h']}; encoded at rate "
          f"1/{1 << RATE_LOG}, {c['codeword'] / 1e9:.1f} GB of codeword, one Merkle tree of 2^{c['h'] + RATE_LOG} "
          f"rows; the cells themselves, 2 bytes each, {n['boxed'] * 2 / 1e9:.1f} GB")
    print(f"   the weights, once per model: {pl['weights']:,d} cells in {w['columns']} columns of 2^{w['h']}; "
          f"{w['codeword'] / 1e9:.1f} GB of codeword")
    out = {"request": c, "weights": w}
    for card in CARDS:
        m = memory(card, n["boxed"])
        out[card] = m
        print(f"   {CARDS[card]['name']}, {CARDS[card]['memory'] / 1e9:.0f} GB: {m['at_once']} columns encoded "
              f"at a time, so one commitment in {m['batches']} pass(es) over the columns; a lookup argument of "
              f"2^{PIECE_LOG} lookups holds {m['piece'] / 1e9:.1f} GB")
    args = sum(blocks * a for blocks, _, a, _ in pl["pieces"])
    for card in CARDS:
        if out[card]["piece"] + out[card]["trace"] + COST["reserve_bytes"] > CARDS[card]["memory"]:
            sys.exit(f"{pl['name']}: a lookup argument of 2^{PIECE_LOG} lookups does not fit the {card} beside the cells")
    print(f"   lookup arguments: {args} ("
          + "; ".join(f"{blocks} x {a} of {leaves:,d} leaves" for blocks, _, a, leaves in pl["pieces"]) + ")")
    out["arguments"] = args
    return out


# ---------------------------------------------------------------------------------------------------------
# 4. the verifier's gas

def round_cost(u, field, degree):
    """A sumcheck round with its Poseidon2 transcript: measured by M14 at degrees 2 and 3, and continued in
    a straight line above 3 (projected)."""
    r2, r3 = u["round", field, 2, "poseidon2"], u["round", field, 3, "poseidon2"]
    return r2 + (degree - 2) * (r3 - r2)


def opening(u, cells, field=CHOICE, height=HEIGHT_LOG, rate_log=RATE_LOG, leaf="sha256"):
    """One opening of a commitment of `cells` cells: each query opens a row of the tree (one element a
    column) and a pair of every folded codeword, each with its Merkle path."""
    f, mul = FIELD[field], u["multiply_add", field, V.LARGE]
    level, fixed, perm = u["level", "poseidon2"], u["path_fixed", "poseidon2"], u["perm"]
    c = committed(cells, height, rate_log)
    q, columns, top = queries(rate_log), c["columns"], c["h"] + rate_log
    if leaf == "sha256":
        leaf_gas = columns * f["bytes"] * u["byte", "sha256", V.BIG] + DIGEST_PERMS * perm
    else:
        leaf_gas = math.ceil(columns * f["words"] / V.SPONGE_RATE) * perm
    gas = q * (fixed + top * level + leaf_gas + columns * mul)
    nbytes = q * (top * V.DIGEST_BYTES + columns * f["bytes"])
    pair_words = 2 * (f["ext"] // f["bytes"]) * f["words"]
    for t in range(top - 1, rate_log - 1, -1):
        gas += q * (fixed + t * level + math.ceil(pair_words / V.SPONGE_RATE) * perm + 2 * mul)
        nbytes += q * (t * V.DIGEST_BYTES + 2 * f["ext"])
    gas += c["h"] * round_cost(u, field, 2)
    nbytes += c["h"] * 3 * f["ext"]
    return gas, nbytes, q


def verifier(u, pl, field=CHOICE, leaf="sha256", rate_log=RATE_LOG, height=HEIGHT_LOG, packing="boxes",
             cell_factor=1):
    """{item: PGU} of verifying the tensor proof of the plan in SP1's guest, and the proof's bytes."""
    f, mul = FIELD[field], u["multiply_add", field, V.LARGE]
    read = u["byte", "poseidon2-words", V.BIG]
    items, nbytes = {}, 0
    rounds = pl["matmul_rounds"]
    items["matrix-product sumchecks"] = rounds * round_cost(u, field, 2)
    nbytes += rounds * 3 * f["ext"]
    items["sums of squares of the normalisations"] = pl["square_rounds"] * round_cost(u, field, 3)
    nbytes += pl["square_rounds"] * 4 * f["ext"]
    zero = sum(d["count"] * V.log2_ceil(d["padded"]) for d in pl["domains"])
    items["zero-checks"] = zero * round_cost(u, field, ZERO_DEGREE)
    nbytes += zero * (ZERO_DEGREE + 1) * f["ext"]
    lookup = sum(blocks * a * V.argument_rounds(leaves * cell_factor, 0) for blocks, _, a, leaves in pl["pieces"])
    items["lookup arguments"] = lookup * round_cost(u, field, 3)
    nbytes += lookup * 4 * f["ext"]
    boxes = (lambda d: 1) if packing == "padded" else (lambda d: d["boxes"])
    groups = sum(2 * d["count"] * boxes(d) for d in pl["domains"])
    on_request = sum(2 * d["count"] * boxes(d) * d["cells"] * cell_factor for d in pl["domains"])
    on_weights = pl["weight_claims"] + pl["matmul_claims"] + 2 * sum(b * a for b, _, a, _ in pl["pieces"])
    cells = totals(pl, packing)[0] * cell_factor
    n_r, n_w = V.log2_ceil(cells), V.log2_ceil(pl["weights"])
    claims = on_request + on_weights
    items["evaluation claims"] = ((groups * n_r + on_weights * n_w + 3 * claims) * mul + claims * f["ext"] * read)
    nbytes += claims * f["ext"]
    items["batching sumchecks"] = (n_r + n_w) * round_cost(u, field, 2)
    nbytes += (n_r + n_w) * 3 * f["ext"]
    items["openings"] = 0
    for n in (cells, pl["weights"]):
        gas, b, _ = opening(u, n, field, height, rate_log, leaf)
        items["openings"] += gas
        nbytes += b
    if pl["tokens"]:
        items["the tokens in the embedding and the arg-max"] = (
            TOKEN_USES * pl["tokens"] * (2 * V.log2_ceil(pl["vocab"]) + 2) * mul)
    items["the claim read and committed"] = pl["claim_bytes"] * (
        u["byte", "touch", V.BIG] + u["omitted"] + u["byte", "sha256", V.BIG])
    items["the proof's input rows left out of SP1's report"] = nbytes * u["omitted"]
    return items, nbytes, {"zero_rounds": zero, "lookup_rounds": lookup, "claims": claims, "on_request": on_request,
                           "on_weights": on_weights, "n_r": n_r, "n_w": n_w}


def smallest_proof():
    """Seconds of SP1's compressed proof of the smallest program on M12's third machine (measured)."""
    runs, _ = V.load("m12_proofs").parse_machines(M13.M12_MACHINES)
    times = [r["prove_s"] for r in runs if r["request"] == "smallest" and r["machine"] == 3 and r.get("prove_s")]
    if len(times) != 1:
        sys.exit("the record of M12 does not hold one smallest proof of its third machine")
    return times[0]


def print_verifier(u, pl, rate):
    items, nbytes, c = verifier(u, pl)
    total = sum(items.values())
    print(f"-- {pl['name']}: the gas of verifying the tensor proof in SP1's guest (derived from M14's unit costs; "
          f"the rounds of degree {ZERO_DEGREE} projected)")
    print(f"   {pl['matmul_rounds']:,d} rounds of matrix products, {pl['square_rounds']:,d} of sums of squares, "
          f"{c['zero_rounds']:,d} of zero-checks, {c['lookup_rounds']:,d} of lookup arguments; "
          f"{c['claims']:,d} evaluation claims ({c['on_weights']:,d} on the weights); two openings, of "
          f"2^{c['n_r']} and 2^{c['n_w']} cells, {queries(RATE_LOG)} queries each")
    print("   " + "; ".join(f"{k} {v:,.0f}" for k, v in items.items()))
    m14 = {scheme: sum(V.request(u, pl["shape"], scheme)[0].values()) for scheme in ("few", "many")}
    seconds = total * rate
    print(f"   in all {total:,.0f} PGU = {V.sci(total)}; the proof {nbytes / 1e6:.2f} MB; {V.band(total)}, "
          f"{V.BANDS[0] / total:.1f} times under the line; M14's two figures were {V.sci(m14['few'])} and "
          f"{V.sci(m14['many'])}, so this is {total / m14['many']:.1f} times the larger")
    print(f"   at the rate of M12's full request on its third machine: {seconds:.2f} s (projected, if proving "
          f"time follows prover gas)")
    moves = [
        ("KoalaBear^4's unit costs on the same counts (not a design: the same cells are not exact there)",
         dict(field="kb4")),
        ("leaves hashed with Poseidon2 instead of SHA-256", dict(leaf="poseidon2")),
        ("rate 1/4", dict(rate_log=2)),
        ("columns of 2^21 cells", dict(height=21)),
        ("columns of 2^26 cells", dict(height=26)),
        ("every side padded, no boxes", dict(packing="padded")),
        ("twice the cells and lookups", dict(cell_factor=2)),
    ]
    out = {}
    for what, change in moves:
        t = sum(verifier(u, pl, **change)[0].values())
        out[what] = t
        print(f"   {what}: {V.sci(t)} ({t / total:.2f} x); {V.band(t)}")
    return {"items": items, "total": total, "bytes": nbytes, "seconds": seconds, "moves": out, "counts": c,
            "m14": m14}


# ---------------------------------------------------------------------------------------------------------
# 5. the tensor prover on a card

def mix(*terms):
    """The instructions of a sum of units of integer work, by row of TABLE5: terms are (count, {row: n})."""
    out = {}
    for count, unit in terms:
        for row, k in unit.items():
            out[row] = out.get(row, 0) + count * k
    return out


def cycles(instructions):
    """Clock cycles of one multiprocessor that instructions by row of TABLE5 take at the table's rates."""
    return sum(k / TABLE5[row] for row, k in instructions.items())


EXT_MUL = mix((COST["ext_mul_muls"], MIX["gl_mul"]), (COST["ext_mul_adds"], MIX["gl_add"]))
EXT_ADD = mix((COST["ext_add_adds"], MIX["gl_add"]))
BUTTERFLY = {"gl2": mix((1, MIX["gl_mul"]), (2, MIX["gl_add"])),        # a multiplication and two additions
             "kb4": mix((1, MIX["kb_mul"]), (2, MIX["kb_add"]))}


def integer_rate(card, row):
    """Instructions a second of one row of TABLE5 on a card: results a cycle a multiprocessor, times the
    multiprocessors and the clock (asserted)."""
    return TABLE5[row] * CARDS[card]["sms"] * CARDS[card]["clock"]


def rates(card):
    """A card's three lanes: 8-bit multiply-accumulates a second on the tensor cores (two operations each, the
    datasheet's), cycles a second of the integer lanes (the multiprocessors times the clock: an instruction
    takes 1/TABLE5[row] of a cycle of one), bytes a second through its memory (the datasheet's)."""
    c = CARDS[card]
    return {"tensor": c["int8"] / 2, "lanes": c["sms"] * c["clock"], "memory": c["bandwidth"]}


def work(pl, n, cell_factor=1.0, field=CHOICE, rate_log=RATE_LOG):
    """[(part, {lane: amount})] of proving the plan: multiply-accumulates, cycles of a multiprocessor, bytes."""
    N, K, c = n["boxed"] * cell_factor, n["lookups"] * cell_factor, COST
    h = committed(n["boxed"])["h"]
    code = FIELD[field]["bytes"] << rate_log                  # bytes of codeword a cell
    encode = {"lanes": N * (h + rate_log) * (1 << (rate_log - 1)) * cycles(BUTTERFLY[field]),
              "memory": N * code * 2 * c["encode_passes"]}
    return [
        ("the forward pass and its cells", {
            "tensor": pl["macs"] * c["digits_cell"] * c["digits_weight"],
            "lanes": cycles(mix((N, MIX["cell"]), (K, MIX["lookup"]))),
            "memory": N * c["cell_bytes"] + K * c["lookup_bytes"]}),
        ("the commitment: encoding", encode),
        ("the commitment: hashing", {
            "lanes": cycles(mix((N * code / 64, MIX["sha256_block"]),
                                (2 * committed(n["boxed"])["rows"], MIX["poseidon2"]))),
            "memory": N * code}),
        ("zero-checks", {"lanes": N * c["zero_muls_cell"] * cycles(EXT_MUL), "memory": N * c["zero_bytes_cell"]}),
        ("lookup arguments", {
            "lanes": K * cycles(mix((c["lookup_muls"], EXT_MUL), (c["lookup_adds"], EXT_ADD))),
            "memory": K * c["lookup_bytes_argument"]}),
        ("matrix-product sumchecks", {
            "tensor": c["digits_field"] * (pl["weights"] * c["digits_weight"] + pl["hints"] * c["digits_cell"])}),
        ("batching, and the rows the queries open", {
            "tensor": N * c["small_rounds"] * 2 * c["digits_field"] * c["digits_cell"],
            "lanes": encode["lanes"] + N * cycles(EXT_ADD),
            "memory": encode["memory"] + N * 2 * c["small_rounds"]}),
    ]


def seconds(pl, n, card, cell_factor=1.0, field=CHOICE, rate_log=RATE_LOG):
    r = rates(card)
    parts = [(name, {lane: amount / r[lane] for lane, amount in lanes.items()})
             for name, lanes in work(pl, n, cell_factor, field, rate_log)]
    by_lane = {lane: sum(p.get(lane, 0.0) for _, p in parts) for lane in r}
    return parts, by_lane, sum(by_lane.values())


ROW_NAMES = {"add": "additions", "add_x": "extended-precision additions", "mad": "multiplies and multiply-adds",
             "mad_x": "extended-precision multiply-adds", "shift": "shifts", "logic": "logical operations"}


def print_cards():
    print("== 5. the tensor prover on a card: a first estimate of its time (projected)")
    print("   NVIDIA's table of instruction throughput (asserted: CUDA C++ Best Practices Guide 13.5, section "
          "12.1.1, Table 5, compute capabilities 8.9 and 9.0), results a cycle a multiprocessor: "
          + "; ".join(f"{ROW_NAMES.get(row, 'single precision')} {k}" for row, k in TABLE5.items()))
    for card, c in CARDS.items():
        r = rates(card)
        single = 2 * TABLE5["fp32"] * c["sms"] * c["clock"]
        print(f"   {c['name']} (asserted: {c['note']}): {c['memory'] / 1e9:.0f} GB at "
              f"{c['bandwidth'] / 1e9:,.0f} GB/s; INT8 on the tensor cores {c['int8'] / 1e12:,.1f} x 10^12 "
              f"operations a second; single precision {c['fp32'] / 1e12:.1f} x 10^12")
        print(f"      {c['sms']} multiprocessors at {c['clock'] / 1e6:,.0f} MHz ({c['sm_note']}); with the "
              f"table they give {single / 1e12:.1f} x 10^12 single-precision operations a second, "
              f"{single / c['fp32']:.3f} times the datasheet's")
        if abs(single / c["fp32"] - 1) > 0.005:
            sys.exit(f"{c['name']}: its multiprocessors and clock do not give its datasheet's single precision")
        rows = {}
        for row in ROW_NAMES:
            rows.setdefault(integer_rate(card, row), []).append(ROW_NAMES[row])
        print(f"      taken as: {r['tensor'] / 1e12:,.1f} x 10^12 multiply-accumulates of bytes a second; "
              f"{r['memory'] / 1e9:,.0f} GB a second moved; integer instructions a second: "
              + "; ".join(f"{', '.join(names)} {v / 1e12:.1f} x 10^12"
                          for v, names in sorted(rows.items(), reverse=True)))
    print("   the instructions of a unit of integer work (assumptions of this script, MIX; SHA-256's counted from "
          "its specification), and the cycles of a multiprocessor it takes at the table's rates: "
          + "; ".join(f"{name} {sum(m.values()):,d} ({', '.join(f'{k:,d} {row}' for row, k in m.items())}), "
                      f"{cycles(m):.4g} cycles"
                      for name, m in (("a Goldilocks multiplication", MIX["gl_mul"]),
                                      ("addition", MIX["gl_add"]),
                                      ("a multiplication in its extension", EXT_MUL), ("addition", EXT_ADD),
                                      ("a KoalaBear multiplication", MIX["kb_mul"]), ("addition", MIX["kb_add"]),
                                      ("SHA-256 on 64 bytes", MIX["sha256_block"]),
                                      ("a call of Poseidon2", MIX["poseidon2"]), ("a cell", MIX["cell"]),
                                      ("a lookup", MIX["lookup"]))))
    print("   the costs of a unit of work (assumptions of this script, COST): "
          + "; ".join(f"{k} {v:,.0f}" for k, v in COST.items()))


def serving_share(pl, b):
    """What the serving run reached of the L40S's datasheet rate in bfloat16: two operations a
    multiply-accumulate of the request, over the serving time (derived from a measured time)."""
    return 2 * pl["macs"] / b / CARDS["L40S"]["bf16"]


def estimate(pl, n, card, b, sp1, share):
    """The time at the peak rates, the share of them the goal and the line need, and three shares."""
    _, by_lane, floor = seconds(pl, n, card)
    need = {times: floor / (times * b - sp1) for times in (GOAL, LINE)}
    cases = [(what, k * share, floor / (k * share), (floor / (k * share) + sp1) / b) for what, k in SCENARIOS]
    return {"floor": floor, "by_lane": by_lane, "need": need, "cases": cases, "budget": GOAL * b, "sp1": sp1,
            "b": b}


def print_estimate(pl, n, card, b, b_source, sp1, share, sp1_note=""):
    parts, by_lane, floor = seconds(pl, n, card)
    e = estimate(pl, n, card, b, sp1, share)
    print(f"-- {pl['name']} on one {CARDS[card]['name']}: serving {b:.6f} GPU-seconds a reply ({b_source}); "
          f"{GOAL:,d} times that is {GOAL * b:.1f} s")
    print(f"   at the peak rates: {floor:.2f} s in all (tensor cores {by_lane['tensor']:.3f} s, integer "
          f"lanes {by_lane['lanes']:.2f} s, memory {by_lane['memory']:.2f} s; the integer lanes "
          f"{by_lane['lanes'] / floor * 100:.0f} % of it). No program reaches these rates: this is a floor")
    for name, p in parts:
        t = sum(p.values())
        print(f"      {name:<42} {t:>7.3f} s ({t / floor * 100:>4.1f} %)  "
              + ", ".join(f"{lane} {v:.3f}" for lane, v in p.items()))
    print(f"   SP1's own part: {sp1:.2f} s (the smallest compressed proof and the verifier's gas at M12's "
          f"rate{sp1_note}; projected)")
    print(f"   the goal of {GOAL:,d} times is met if the prover reaches {e['need'][GOAL] * 100:.2f} % of the "
          f"peak rates; {LINE:,d} times, {e['need'][LINE] * 100:.2f} %")
    for what, s, t, multiple in e["cases"]:
        print(f"      at {s * 100:.2f} % ({what}): {t:,.0f} s for the tensor proof, {t + sp1:,.0f} s with SP1's "
              f"part, {multiple:,.0f} times serving")
    e["parts"] = parts
    return e


# ---------------------------------------------------------------------------------------------------------
# 6. the first slice

def slice_plan(positions):
    """Product 5 of one block of GPT-2 124M with what follows it, to the output of GELU, on `positions`
    positions: one matrix product, its rounding and clamp, one table."""
    m = M1
    unit = add(rounding(LINEAR), clamp(m.GELU_IN_MAX), (1, 2, 3),
               (limbs(2 * m.I32_MAG - 1), limbs(2 * m.I32_MAG - 1), 1))          # the output, an int32
    domains = [
        domain("activations (given)", "once", 1, (positions, m.D), (1, 2, 0)),
        domain("one MLP hidden unit: product 5, rounding, clamp, GELU", "once", 1, (positions, m.F), unit, 1),
        domain("values of a row", "once", 1, (positions,), (SLICE_ROW_CELLS,) * 3),
    ]
    weights = m.F * m.D + 2 * m.F + m.N_GELU + 1
    exception, exceptions = limbs(OFFSET - 1), positions * SLICE_EXCEPTIONS
    rows = RANGE_ROWS + m.N_GELU + exceptions
    tables = rows + exceptions * exception
    lookups = sum(d["elements"] * d["lookups"] for d in domains)
    domains += [
        domain("counts of uses of the tables' rows", "tables", 1, (pow2(rows),), (1, 0, 0)),
        domain("the exceptions (an allowance)", "tables", 1, (exceptions,), (exception, exception, 1)),
    ]
    return {"model": "slice", "name": f"the first slice, {positions:,d} positions", "domains": domains,
            "matmul_rounds": V.log2_ceil(m.D) + 1, "matmul_claims": 1, "square_rounds": 0, "norms": 0,
            "pieces": [(1, lookups, 1, lookups + tables)], "tables": tables, "weights": weights,
            "weight_claims": 5, "tokens": 0, "vocab": 0, "claim_bytes": 4 * 4 + 32 * 2,
            "macs": positions * m.F * m.D, "hints": positions * m.F}


def print_slice(u, rate):
    print("== 6. the first slice, milestone M15: product 5 of one block of GPT-2 124M, to the output of GELU "
          "(derived; nothing of it is built)")
    out = {}
    for positions in SLICE_POSITIONS:
        pl = slice_plan(positions)
        cells, lookups, _ = totals(pl)
        items, nbytes, c = verifier(u, pl)
        total = sum(items.values())
        k = committed(cells)
        muls = (cells * COST["zero_muls_cell"] + lookups * COST["lookup_muls"])
        print(f"   {positions:,d} positions: {positions * M1.F:,d} results of a product with inner dimension "
              f"{M1.D}; {cells:,d} cells = 2^{math.log2(cells):.2f} in {k['columns']} column(s) of 2^{k['h']}; "
              f"{lookups:,d} lookups; the weights {pl['weights']:,d} cells")
        print(f"      the verifier in the guest: {total:,.0f} PGU = {V.sci(total)} (openings "
              f"{items['openings']:,.0f}; lookup argument {items['lookup arguments']:,.0f}; zero-checks "
              f"{items['zero-checks']:,.0f}); the proof {nbytes / 1e6:.2f} MB; {total * rate:.2f} s at M12's rate "
              f"(projected)")
        print(f"      the prover on a CPU, by COST: {muls:,.0f} multiplications in the extension, "
              f"{cells * (k['h'] + 1):,.0f} butterflies, {cells * 16:,.0f} bytes hashed")
        out[positions] = {"cells": cells, "lookups": lookups, "gas": total, "bytes": nbytes, "columns": k["columns"]}
    return out


# ---------------------------------------------------------------------------------------------------------

def main(argv):
    if argv not in ([], ["--check"]):
        sys.exit("usage: python3 -I model/stage4_b.py [--check]")
    runs, programs = V.parse(V.DEFAULT_RECORD)
    V.check(runs, programs, V.DEFAULT_RECORD)
    u = V.unit_costs(runs)
    quotes = []

    def q(text):
        quotes.append(text)
        return text

    fits = print_field()
    plans = {model: plan(model) for model in MODELS}
    print(f"== 2. the cells (a cell is a number below 2^{LIMB}; the table of ranges has {RANGE_ROWS:,d} rows)")
    cells = {model: print_cells(pl) for model, pl in plans.items()}
    print(f"== 3. the commitment: Reed-Solomon over Goldilocks at rate 1/{1 << RATE_LOG}, columns of "
          f"2^{HEIGHT_LOG} cells, rows hashed with SHA-256 and the tree with Poseidon2; {queries(RATE_LOG)} "
          f"queries by SP1's formula at this rate ({queries(2)} at rate 1/4, as M14 counted)")
    if queries(V.BASEFOLD["log_blowup"]) != V.core_queries():
        sys.exit("queries() does not give M14's count at SP1's rate")
    commits = {model: print_commitment(pl, cells[model]) for model, pl in plans.items()}
    machine3 = M13.machine3()
    print("== 4. the verifier in SP1's guest")
    gas = {model: print_verifier(u, pl, machine3[model][0]) for model, pl in plans.items()}
    for model in MODELS:
        if gas[model]["total"] >= V.BANDS[0]:
            sys.exit(f"{MODELS[model]}: the verifier is not under 3 x 10^8 PGU; the stop rule of roadmap item 9")
    plain = {k: gas["gpt2"]["items"][k] for k in ("the tokens in the embedding and the arg-max",
                                                   "the claim read and committed")}
    print(f"   what stays plain guest code that is not the verifier, GPT-2 124M: "
          + "; ".join(f"{k} {v:,.0f} PGU" for k, v in plain.items())
          + ". Every operation of the forward pass is in the tensor proof")
    print_cards()
    small = smallest_proof()
    share = {model: serving_share(plans[model], machine3[model][1]) for model in MODELS}
    for model in MODELS:
        print(f"   one measured share, {MODELS[model]}: the serving run of M12's third machine did "
              f"{2 * plans[model]['macs']:,d} operations a reply in {machine3[model][1]:.6f} GPU-seconds, "
              f"{share[model] * 100:.2f} % of the L40S's datasheet rate in bfloat16 (derived)")
    before = [small + gas["gpt2"]["m14"][scheme] * machine3["gpt2"][0] for scheme in ("few", "many")]
    print(f"   SP1's own part of a request of GPT-2 124M, the smallest compressed proof of M12's third machine "
          f"({small:.3f} s, measured) and the verifier's gas at that machine's rate: with M14's two figures "
          f"{before[0]:.1f} to {before[1]:.1f} s; with this design's counts "
          f"{small + gas['gpt2']['seconds']:.2f} s (projected)")
    est = {}
    for model in MODELS:
        sp1 = small + gas[model]["seconds"]
        est["L40S", model] = print_estimate(plans[model], cells[model], "L40S", machine3[model][1],
                                            "measured, M12's third machine", sp1, share[model])
    sp1 = small + gas["gpt2"]["seconds"]
    est["H200", "gpt2"] = print_estimate(
        plans["gpt2"], cells["gpt2"], "H200", SERVING_H200["gpt2"],
        "asserted: the inference-proofs benchmark, release v1.0, 4 Dec 2026; not reproduced", sp1, share["gpt2"],
        "; not measured on an H200, the L40S's figure is used")
    _, _, gl = seconds(plans["gpt2"], cells["gpt2"], "L40S")
    _, _, kb = seconds(plans["gpt2"], cells["gpt2"], "L40S", field="kb4")
    _, _, quarter = seconds(plans["gpt2"], cells["gpt2"], "L40S", rate_log=2)
    on_card = {"kb": kb, "gl": gl, "quarter": quarter}
    print(f"   the field on the card (GPT-2 124M, the L40S, peak rates): KoalaBear with the same cells, "
          f"{kb:.2f} s against {gl:.2f} s; it is the cheaper field only if it needs fewer than {gl / kb:.2f} "
          f"times the cells; that it needs more is argued in docs/07-stage4-build-b.md, section 1, and not "
          f"counted here")
    print(f"   the rate on the card: rate 1/4, {quarter:.2f} s against {gl:.2f} s ({quarter / gl:.2f} x)")
    print("   the same counts by SP1's own measure of work, for one more reading (projected: if a cell and an "
          "identity of build B cost the prover what SP1's gas formula gives a cell and a constraint of its own "
          "tables, at the rate of M12's full request on its third machine; B's cells are of a field twice as "
          "wide, so this reads low, and it compares no two provers):")
    same = {}
    for model, pl in plans.items():
        g = M13.gas(cells[model]["boxed"], cells[model]["identities"])
        same[model] = (g, g * machine3[model][0])
        print(f"      {pl['name']}: {g:,.0f} PGU, {g * machine3[model][0]:.1f} s")
    worst = max(case[3] for e in est.values() for case in e["cases"])
    best = min(case[3] for e in est.values() for case in e["cases"])
    print(f"   over {LINE:,d} times serving on both cards even at its best: "
          f"{'yes' if best > LINE else 'no'} (the three shares give from {best:,.0f} to {worst:,.0f} times). "
          f"The shares are assumptions, not bounds")
    slices = print_slice(u, machine3["gpt2"][0])

    # ---- the figures the note quotes ----
    g2, g3 = cells["gpt2"], cells["gemma3"]
    q(f"{g2['dense']:,d}"); q(f"{g2['boxed']:,d}"); q(f"{g2['padded']:,d}"); q(f"{g2['lookups']:,d}")
    q(f"{g3['dense']:,d}"); q(f"{g3['boxed']:,d}"); q(f"{g3['padded']:,d}"); q(f"{g3['lookups']:,d}")
    for model in MODELS:
        q(V.sci(gas[model]["total"]))
        q(f"{gas[model]['seconds']:.2f} s")
        q(f"{gas[model]['bytes'] / 1e6:.2f} MB")
        q(f"{commits[model]['request']['columns']} columns")
        q(f"{commits[model]['request']['codeword'] / 1e9:.1f} GB")
        q(f"{share[model] * 100:.2f} %")
        q(f"{same[model][1]:.1f} s")
        for k, v in gas[model]["items"].items():
            q(f"{v:,.0f}")
        for t in gas[model]["moves"].values():
            q(V.sci(t))
    for (card, model), e in est.items():
        q(f"{e['floor']:.2f} s"); q(f"{e['budget']:.1f} s"); q(f"{e['sp1']:.2f} s")
        q(f"{e['need'][GOAL] * 100:.2f} %"); q(f"{e['need'][LINE] * 100:.2f} %")
        for _, s, t, multiple in e["cases"]:
            q(f"{t:,.0f} s"); q(f"{multiple:,.0f} times")
    for positions, s in slices.items():
        q(f"{s['cells']:,d}"); q(f"{s['lookups']:,d}"); q(V.sci(s["gas"]))
    q(f"{queries(RATE_LOG)} queries")
    q(f"{before[0]:.1f} to {before[1]:.1f} s")
    # the field
    product = max(r[2] for r in values("gpt2") if r[0] == "7")
    q(f"{2 * product + 1:,d}"); q(f"{(2 * product + 1) / KOALABEAR:.2f} times the modulus")
    q(f"{M1.GELU_IN_MAX:,d}")
    largest = {}
    for model in MODELS:
        rows = values(model)
        largest[model] = (max(r[2] for r in rows if not r[1].startswith(NEVER_NEGATIVE)),
                          max(r[2] for r in rows if r[1].startswith(NEVER_NEGATIVE)))
        q("| " + " | ".join(str(c) for c in fits[model][1]) + " |")
    signed, unsigned = (max(v[k] for v in largest.values()) for k in (0, 1))
    q(f"{signed:,d}"); q(f"{signed / ROOM * 100:.1f} %"); q(f"{unsigned / GOLDILOCKS * 100:.1f} %")
    # the cells of every operation, and the commitment on each card
    for model, pl in plans.items():
        for d in pl["domains"]:
            q(f"{d['elements']:,d}"); q(f"{d['count'] * d['elements'] * d['cells']:,d}")
        q(f"{cells[model]['boxed'] * 2 / 1e9:.1f} GB"); q(f"{pl['weights']:,d}")
        q(f"in {commits[model]['weights']['columns']} columns"); q(f"{commits[model]['arguments']} arguments")
        for card in CARDS:
            m = commits[model][card]
            q(f"{m['at_once']}, so {m['batches']} pass"); q(f"{m['piece'] / 1e9:.1f} GB")
        q(f"{V.BANDS[0] / gas[model]['total']:.1f} times")
        q(V.sci(same[model][0]))
    top = max(plans["gpt2"]["domains"], key=lambda d: d["count"] * d["elements"] * d["cells"])
    q(f"{top['count'] * top['elements'] * top['cells'] / g2['dense'] * 100:.1f} %")
    q(f"{plans['gpt2']['hints']:,d}"); q(f"{g2['dense'] / plans['gpt2']['hints']:.1f} cells")
    q(f"{g2['padded'] / g2['boxed']:.1f} times the cells")
    q(f"{gas['gpt2']['total'] / gas['gpt2']['m14']['many']:.1f} times M14's larger figure")
    q(f"{u['level', 'poseidon2']:,.2f}"); q(f"{RANGE_ROWS:,d}")
    # the estimate: the serving times, the three lanes, and where the time goes
    for (card, model), e in est.items():
        q(f"{e['b']:.6f}")
        q(f"{e['by_lane']['memory']:.2f}, {e['by_lane']['lanes']:.2f}, {e['by_lane']['tensor']:.3f} s")
    for name, part in est["L40S", "gpt2"]["parts"]:
        q(f"{sum(part.values()) / est['L40S', 'gpt2']['floor'] * 100:.1f} %")
    q(f"{CARDS['H200']['bandwidth'] / CARDS['L40S']['bandwidth']:.1f} times faster")
    # the rates of the integer lanes, and the instructions of a unit of integer work
    for card, c in CARDS.items():
        q(f"{c['sms']} at {c['clock'] / 1e6:,.0f} MHz")
        q(f"{2 * TABLE5['fp32'] * c['sms'] * c['clock'] / 1e12:.1f} x 10^12")
        for row in ("add", "mad", "mad_x"):
            q(f"{integer_rate(card, row) / 1e12:.1f} x 10^12")
    for card, model in (("L40S", "gpt2"), ("H200", "gpt2")):
        e = est[card, model]
        q(f"{e['by_lane']['lanes'] / e['floor'] * 100:.0f} %")
    q(f"{sum(MIX['sha256_block'].values()):,d} operations"); q(f"{cycles(MIX['sha256_block']):.1f} cycles")
    q(f"{cycles(MIX['gl_mul']):.2f} cycles"); q(f"{cycles(EXT_MUL):.2f} cycles")
    for positions in slices:
        q(f"{positions * M1.F:,d}")
    q(f"{on_card['kb']:.2f} s"); q(f"{on_card['gl'] / on_card['kb']:.2f} times the cells")
    q(f"{on_card['quarter'] / on_card['gl']:.2f} x")
    for model in MODELS:
        n, counts = fits[model]
        q(f"{n} values")
    quotes = list(dict.fromkeys(quotes))
    print(f"== the figures docs/07-stage4-build-b.md quotes, {len(quotes)}: " + " | ".join(quotes))
    if argv == ["--check"]:
        try:
            with open(NOTE, encoding="utf-8") as f:
                text = f.read()
        except FileNotFoundError:
            sys.exit("STAGE4-B-CHECK FAILED: docs/07-stage4-build-b.md is not there")
        missing = [x for x in quotes if x not in text]
        if missing:
            sys.exit("STAGE4-B-CHECK FAILED: docs/07-stage4-build-b.md does not hold: " + " | ".join(missing))
        print(f"STAGE4-B-OK: the {len(quotes)} figures stand in docs/07-stage4-build-b.md")
    return {"plans": plans, "cells": cells, "commitments": commits, "gas": gas, "estimates": est, "slices": slices,
            "share": share, "fits": fits, "units": u, "on_card": on_card}


if __name__ == "__main__":
    main(sys.argv[1:])
