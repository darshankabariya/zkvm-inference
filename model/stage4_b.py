#!/usr/bin/env python3
"""Build B of Stage 4: the field, the cells a request commits to, the commitment, the gas of the verifier in
SP1's guest, and a first estimate of the tensor prover's time on two cards (plan/ROADMAP.md, items 9 and 12;
plan/DECISIONS.md, D-024 and D-025; docs/07-stage4-build-b.md). Costed first before any of it was built;
since milestone M15, the first slice, the prover's work a unit is the CPU prover's own count and the
verifier's units are those the slice's guest measured.

Run: python3 -I model/stage4_b.py [--check] [RECORD | RECORD CURRENT COUNTS]

Four records of M15's exit test are read, each by model/m15_slice.py:
- RECORD, the slice as M15 built it (research/runs/M15-exit-test.md by default), or the log of
  scripts/m15-exit-test.sh;
- the record after Q34 (research/runs/M15-q34-rerun.md, always), whose lookup argument has 25 instances: its
  line prices the slice's two forms before Q35, and its units are what the runs after it are held to;
- COUNTS, the run after the prover's sums stopped depending on its threads (research/runs/M15-review-rerun.md by
  default), held to the two before it (after_review);
- CURRENT, the verifier and the prover as they now are (research/runs/M15-q35-rerun.md by default: after Q35, the
  lookup argument as one tree), held to COUNTS outside the lookup argument (after_q35). Section 4 is derived again
  from its units and stages, and the prover's counts a unit of work are its own.
With one record named, as the exit test names its own log, it is RECORD, CURRENT and COUNTS. --check prints the
same, then requires every figure listed at the end to stand, written as printed, in docs/07-stage4-build-b.md, and
the deciding figures to stand in five documents only in the sentences it holds; it takes the repository's records
and no record named.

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
   extrapolated from M14's degrees 2 and 3 (projected). These are the figures the slice was built to test.
   Then the same, derived again from the slice's own units (M15, measured): the openings counted as the
   slice's verifier makes them (crates/tensor/verify/src/verifier.rs, `open`) and priced with its measured
   fold, leaves, paths and multiply-adds; the other items, this design's counts priced with M15's rounds
   and multiply-add; and each item multiplied by what its stage of the slice's guest measured over what the
   same pricing gives for the slice, where that is above 1 (the larger of the two sizes): the work a count
   leaves out, taken to grow as the count does (an assumption). The lookup arguments are priced as the slice's
   verifier runs one: their rounds at the measured round, their instance-layers at a line through the slice's
   lookup stage at its two sizes, and the line's fixed part once an argument. In the form of one tree an argument,
   the form the slice runs since Q35, the line is the tree's own, and each segment of a tree beyond the slice's 25
   is priced at SEGMENT_FOLDS of the slice's folds (an assumption); the slice's two forms before Q35 are priced
   with the line of its 25 instances. The stop rule of section 8: over 3 x 10^8.

5. A first estimate of the tensor prover's time on each card (projected). The work is counted in three
   lanes: 8-bit multiply-accumulates on the tensor cores, instructions on the 32-bit integer lanes, bytes
   moved through the card's memory. The operations a unit of work takes (a cell, a lookup, an element
   committed, a row, an element of a column) are the CPU prover's own counts at 1,024 positions (M15's exit
   test, step 4, in its run after Q35, measured); they replace the assumptions this script made before the slice (COST_BEFORE,
   kept only to print them beside the counts). The bytes each unit moves through a card's memory, what the
   tensor cores take, and the instructions of each kind of operation (BYTES, DIGITS, MIX) stay assumptions:
   a CPU's run counts none of them. The rates are NVIDIA's (asserted), here called the peak rates: the
   datasheets for memory and the tensor cores; for the integer lanes, the rate of each kind of instruction
   in NVIDIA's table of instruction throughput (TABLE5), times the card's multiprocessors and clock. The
   time at the peak rates is a floor that no program reaches; the estimate is that time divided by the share
   of the peak rates a prover reaches, which is not known. One measured share stands beside it: what the
   serving run of M12's third machine reached of that card's datasheet rate.

6. The first slice (milestone M15): its cells and the gas M14's units predicted for its verifier, beside what
   the slice's guest measured, stage by stage.

Grades: M14's and M15's unit costs, M15's counts and M12's times are measured; the datasheet figures, NVIDIA's
table of instruction throughput and the serving time of the inference-proofs benchmark are asserted; the counts
of the full requests and the gas are derived; every time of the tensor prover on a card is projected. No
security claim: no parameter here is claimed to give any level of security, and the number of queries is SP1's
formula copied to count what a verifier opens and for nothing else. Only the slice of build B exists, on a CPU;
no figure here was measured on a card, and a CPU's counts predict no card's time. No figure here compares the
speed of two provers.
Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
scripts/m10-setup.sh downloads it, and whoever runs that script is bound by them.
"""
import importlib.util
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
NOTE = os.path.join(ROOT, "docs", "07-stage4-build-b.md")
# The documents that quote the figures which decide a stop rule or a condition of D-025. `--check` holds each
# such figure there to a sentence or a table row this script writes (held(), check_documents()).
DOCUMENTS = ("docs/07-stage4-build-b.md", "RESULTS.md", "plan/ROADMAP.md", "plan/DECISIONS.md",
             "docs/05-open-questions.md")
# Figures this script gave before 8 Dec 2026, when it priced a lookup argument by its rounds, and on 8 Dec 2026
# before Q35, when it priced one instance an argument with the line of the slice's 25 instances and took the
# prover's counts of the 25 instances: the gas derived again (with M15's units, after Q34 and before Q35), SP1's
# own part, the shares the goal needs and the multiples; and the H200's this script gave until 12 Dec 2026, over the
# benchmark's serving time of its run of 4 Dec 2026, which its run of 9 Dec 2026 replaced (SERVING_H200): its multiples
# in the three forms and at a third of the serving run's share, and the share the goal needs. In the documents above
# they may stand only in a held sentence that says they were replaced.
SUPERSEDED = ("1.34 x 10^8", "1.83 x 10^8", "1.20 x 10^8", "1.64 x 10^8", "15.44 s", "20.26 s", "7.88 s",
              "8,107", "7,243", "14,411", "8,049", "7,188", "14,262", "1.93 %", "2.07 %", "3.65 %", "1.94 %",
              "2.08 %", "3.72 %",
              "1.75 x 10^8", "3.66 x 10^8", "3.12 x 10^8", "4.63 x 10^8", "1.06 x 10^8", "7,987", "7,118", "14,102",
              "13,510", "9,111", "23,660", "9,119", "8,057", "17,031", "2,672", "39,604", "1.91 %", "2.05 %",
              "3.58 %", "13.81 s", "17.54 s",
              "15,021", "25,185", "17,882", "42,376", "3.84 %")
# Where a document holds the digits of a deciding figure as another quantity: (document, figure) to how many
# times, and what it is there. More than that many outside the held sentences fails.
OTHER = {
    ("RESULTS.md", "7,118"): 2,                   # seconds: 512 + 512 tokens projected from the proof of 64 + 64
    ("docs/05-open-questions.md", "7,118"): 2,    # the same
    ("RESULTS.md", "2.05 %"): 1,                  # the share of the full request's cycles on the weights file
}


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


V = load("m14_verifier")          # the unit costs and the counts of milestone M14
M15 = load("m15_slice")           # the record of milestone M15: the slice's units, gas and the prover's counts
M1, M10, M13 = V.M1, V.M10, V.M13
MODELS = {"gpt2": "GPT-2 124M", "gemma3": "Gemma 3 270M"}

# ---- 1. the field ----
KOALABEAR, MERSENNE61, GOLDILOCKS = V.PRIMES["kb4"], V.PRIMES["m61"], V.PRIMES["gl2"]
FIELDS = (("KoalaBear, 2^31 - 2^24 + 1", KOALABEAR), ("2^61 - 1", MERSENNE61),
          ("Goldilocks, 2^64 - 2^32 + 1", GOLDILOCKS))
OFFSET = 1 << 63                  # the largest power of two added to a signed value before it is cut into cells
ROOM = OFFSET - (1 << 32)         # a value with its rounding term stays below this in magnitude
MARGIN = 1 << 32                  # four cells name one integer only if the offset less the bound is at least this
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
# taken, an assumption that print_cards() checks against the H200's datasheet rate in single precision.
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
# this script, except SHA-256's, which are the operations of its specification counted.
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
# The operations of each unit of work are the CPU prover's own counts (milestone M15, from its record; see
# work()). A CPU's run counts neither the bytes a unit moves through a card's memory nor what a card's tensor
# cores take: those stay assumptions of this script.
BYTES = {
    "cell": 4,                    # a cell is written once and read once, 2 bytes each time
    "lookup": 8,
    "encode_passes": 4,           # times an encoding reads and writes its 16 bytes a cell
    "zero_cell": 40,              # a cell, over the rounds of a zero-check
    "lookup_argument": 400,       # a lookup: the layers of the fractional sum written once and read by their sumchecks
    "piece_live": 96,             # held on the card a lookup, while its argument runs
    "batching_cell": 10,          # a cell read by the batching sumcheck, 2 bytes in each of its first five rounds
    "state_row": 96,              # SHA-256's state and buffer, kept for each row while columns are encoded
    "reserve": 4e9,
}
DIGITS = {"field": 16, "cell": 2, "weight": 1}   # bytes of an element of the extension, a cell or activation, a weight
# The assumptions the counts replaced (this script before milestone M15), kept only to print them beside the
# counts: (what, the assumption, the key of model/m15_slice.py's per_unit and the kind it is set beside).
COST_BEFORE = (
    ("multiplications in the extension a cell, over a zero-check", 16, "zero", "ext_mul"),
    ("multiplications in the extension a lookup (ePrint 2023/1284, section 3.3)", 43, "lookup", "ext_mul"),
    ("additions in the extension a lookup (the same)", 29, "lookup", "ext_add"),
    ("calls of Poseidon2 a row of the codeword", 2, None, "poseidon2_row"),
    ("additions an element committed, before its encoding", 0, None, "moebius"),
    ("multiplications in the extension a cell, in the witness", 0, "witness", "ext_mul"),
    ("multiplications in the extension an element committed, in the batching (five rounds were on the tensor "
     "cores, then an addition a cell)", 0, "batching", "ext_mul"),
    ("multiplications in the extension an element of a column, in an opening (only a second encoding was "
     "counted)", 0, "open_column", "ext_mul"),
)
# Asserted: GPU-seconds a reply of GPT-2 124M served on one H200, the inference-proofs benchmark's, release v1.0: its
# run of 9 Dec 2026, served in 32-bit floats, the release's precision (its STANDARD.md, section 4.5), in its data since
# its commit 65ee6e41. It replaced the run of 4 Dec 2026, served in bfloat16, which the multiples of this repository
# divided by until 12 Dec 2026 (research/evidence/stage4-b-readings.md, section 4).
SERVING_H200 = {"gpt2": 0.013805526826822916}
SERVING_H200_SOURCE = ("asserted: the inference-proofs benchmark, release v1.0, its run of 9 Dec 2026 in 32-bit floats; "
                       "not reproduced")
SERVING_H200_BEFORE = {"gpt2": 0.010218473472005208}    # its run of 4 Dec 2026, in bfloat16: replaced
SCENARIOS = (("three times the share the serving run reached", 3.0), ("the share the serving run reached", 1.0),
             ("a third of it", 1 / 3))
# times the serving time: the project's goal, and the line of roadmap item 9's stop rule
GOAL, LINE = 10_000, 20_000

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
          f"of x + half + a power of two instead: 2^63 for the widest values, and for the others the least "
          f"power of two above the bound that keeps the cells to one integer (offset())")
    return fits


# ---------------------------------------------------------------------------------------------------------
# 2. the cells: gadgets, then the operations of the two forward passes

def limbs(bound):
    """Cells of 16 bits that hold an integer from 0 to bound."""
    return max(1, -(-bound.bit_length() // LIMB))


def offset(bound):
    """(the power of two added to a signed value x with |x + half| <= bound, the cells of the sum Z): the least
    power of two above the bound, and the next one where Z takes four cells and the least one is less than 2^32
    above the bound. The cells then name Z and no other integer (docs/07-stage4-build-b.md, section 1). With
    three cells or fewer, Z and the integer the cells name are both below 2^48, under the modulus. With four,
    the integer is below 2^64 and Z lies from 2^32 to 2^64 - 2^32: Z + p is 2^64 or more, and Z - p is
    negative."""
    if bound >= ROOM:
        sys.exit(f"a rounded value of magnitude {bound:,d} is not below 2^63 - 2^32")
    two = 1 << bound.bit_length()
    if limbs(2 * two - 1) > 3 and two - bound < MARGIN:
        two <<= 1
    n = limbs(2 * two - 1)
    if n > 4 or (n == 4 and not (two - bound >= MARGIN and two + bound <= (1 << 64) - MARGIN)):
        sys.exit(f"a rounded value of magnitude {bound:,d}: no offset keeps its cells to one integer")
    return two, n


def rounding(bound, shift=None):
    """rshr of a value x with |x + half| <= bound: x + half + offset(bound) is cut into cells; one cell is split
    where the shift falls, unless the shift is a fixed multiple of 16. (cells, lookups, identities)."""
    n = offset(bound)[1]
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
    # Gemma 3's queries and keys have a norm of their own; GPT-2's have none.
    square_rounds = sum(d["count"] * V.log2_ceil(d["padded"]) for d in domains
                        if "Norm" in d["name"] or "norms" in d["name"]
                        or (model == "gemma3" and d["name"].startswith(("queries", "keys"))))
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
    print(f"   {'operation':<66} {'times':>5} {'elements':>12} {'cells':>6} {'lookups':>8} {'cells in all':>15} "
          f"{'share':>7}")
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
    states = c["rows"] * BYTES["state_row"]
    column = 2 * c["rows"] * FIELD[CHOICE]["bytes"]
    free = CARDS[card]["memory"] - trace - states - BYTES["reserve"]
    at_once = int(free // column)
    return {"trace": trace, "states": states, "at_once": at_once,
            "batches": math.ceil(c["columns"] / at_once) if at_once > 0 else None,
            "piece": (1 << PIECE_LOG) * BYTES["piece_live"], "free": free}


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
        if out[card]["piece"] + out[card]["trace"] + BYTES["reserve"] > CARDS[card]["memory"]:
            sys.exit(f"{pl['name']}: a lookup argument of 2^{PIECE_LOG} lookups does not fit the {card} beside the "
                     "cells")
    print(f"   lookup arguments: {args} ("
          + "; ".join(f"{blocks} x {a} of {leaves:,d} leaves" for blocks, _, a, leaves in pl["pieces"]) + ")")
    out["arguments"] = args
    return out


# ---------------------------------------------------------------------------------------------------------
# 4. the verifier's gas

def round_cost(u, field, degree):
    """A sumcheck round with its Poseidon2 transcript: as measured where the units hold the degree (M14: 2
    and 3; M15: 2, 3, 5 and 6), else continued in a straight line from 2 and 3 (projected)."""
    if ("round", field, degree, "poseidon2") in u:
        return u["round", field, degree, "poseidon2"]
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


def opening_built(m, cells, height=HEIGHT_LOG):
    """One opening as the slice's verifier makes it (crates/tensor/verify/src/verifier.rs, `open`, rate 1/2),
    priced with M15's units `m` (model/m15_slice.py): its h rounds of degree 2; then for each query two rows of
    the codeword with their leaves, the node above them and its path of depth h, the two rows combined (a
    multiply-add a column each) and folded; and for each of the h - 1 folded codewords a pair, its leaf, its
    path and its fold. What the units leave out (the inverse of the query's point, the comparisons, the
    proof's bytes read outside a unit) is not counted here. Returns the gas and the proof's bytes."""
    c, f = committed(cells, height, RATE_LOG), FIELD[CHOICE]
    q, cols, h = queries(RATE_LOG), c["columns"], c["h"]
    path = lambda depth: m["path_fixed"] + depth * m["level"]
    query = (2 * M15.leaf_row(m, cols) + m["level"] + path(h) + 2 * cols * m["multiply_add"] + m["fold"]
             + sum(m["leaf_pair"] + path(h - k) + m["fold"] for k in range(1, h)))
    nbytes = (h * 3 * f["ext"] + (h - 1) * V.DIGEST_BYTES + f["ext"]
              + q * (2 * cols * f["bytes"] + h * V.DIGEST_BYTES
                     + sum(2 * f["ext"] + (h - k) * V.DIGEST_BYTES for k in range(1, h))))
    return q * query + h * m["round", 2], nbytes


def verifier(u, pl, field=CHOICE, leaf="sha256", rate_log=RATE_LOG, height=HEIGHT_LOG, packing="boxes",
             cell_factor=1, built=False, lookup=None):
    """{item: PGU} of verifying the tensor proof of the plan in SP1's guest, and the proof's bytes. With
    `built`, the openings are counted as the slice's verifier makes them and priced with M15's units, which
    `u` then holds (m15_units). With `lookup`, a form of LOOKUP_FORMS and the line of lookup_fit(), the lookup
    arguments are counted as the slice's verifier runs one (lookup_work) and priced by that line; without it,
    by M14's count of their rounds alone."""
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
    if lookup is None:
        rounds3, layers = sum(blocks * a * V.argument_rounds(leaves * cell_factor, 0)
                              for blocks, _, a, leaves in pl["pieces"]), 0
        items["lookup arguments"] = rounds3 * round_cost(u, field, 3)
    else:
        form, line = lookup
        rounds3, layers, arguments = lookup_work(pl, form, cell_factor)
        items["lookup arguments"] = (rounds3 * round_cost(u, field, 3) + layers * line["layer"]
                                     + arguments * line["fixed"])
        if form == LOOKUP_FORMS[0][0] and line["form"] == "tree":
            extra = max(0, tree_segments(pl, cell_factor) - SLICE_SEGMENTS * arguments)
            items["lookup arguments"] += extra * SEGMENT_FOLDS * u["m15"]["fold"]
    nbytes += (rounds3 + layers) * 4 * f["ext"]            # a round's four values; an instance-layer's four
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
        gas, b = opening_built(u["m15"], n, height) if built else opening(u, n, field, height, rate_log, leaf)[:2]
        items["openings"] += gas
        nbytes += b
    if pl["tokens"]:
        items["the tokens in the embedding and the arg-max"] = (
            TOKEN_USES * pl["tokens"] * (2 * V.log2_ceil(pl["vocab"]) + 2) * mul)
    items["the claim read and committed"] = pl["claim_bytes"] * (
        u["byte", "touch", V.BIG] + u["omitted"] + u["byte", "sha256", V.BIG])
    items["the proof's input rows left out of SP1's report"] = nbytes * u["omitted"]
    return items, nbytes, {"zero_rounds": zero, "lookup_rounds": rounds3, "instance_layers": layers,
                           "claims": claims, "on_request": on_request, "on_weights": on_weights, "n_r": n_r,
                           "n_w": n_w}


def m15_units(u, m):
    """M14's unit costs `u` with those M15 measured again in their place (the same operation of the same
    field with the same transcript: rounds of degree 2 and 3, a path, the multiply-add), and M15's own: rounds
    of degree 5 and 6, and `m` itself, for the openings as built."""
    out = dict(u)
    for d in (2, 3, 5, 6):
        out["round", CHOICE, d, "poseidon2"] = m["round", d]
    out["multiply_add", CHOICE, V.LARGE] = m["multiply_add"]
    out["level", "poseidon2"], out["path_fixed", "poseidon2"] = m["level"], m["path_fixed"]
    out["m15"] = m
    return out


# The stage of the slice's guest (model/m15_slice.py, guest_items) that does the work of each item of
# verifier(). The sums of squares are sumchecks with a product at their end, as the matrix product's; the
# tokens are evaluations at a point, as the evaluation claims are.
STAGE = {
    "matrix-product sumchecks": "matrix-product sumchecks",
    "sums of squares of the normalisations": "matrix-product sumchecks",
    "zero-checks": "zero-checks",
    "lookup arguments": "lookup arguments",
    "evaluation claims": "batching sumchecks and evaluation claims",
    "batching sumchecks": "batching sumchecks and evaluation claims",
    "openings": "openings",
    "the tokens in the embedding and the arg-max": "batching sumchecks and evaluation claims",
    "the claim read and committed": "the claim read and committed",
    "the proof's input rows left out of SP1's report": "the proof's input rows left out of SP1's report",
}


def by_stage(items):
    out = {}
    for item, v in items.items():
        out[STAGE[item]] = out.get(STAGE[item], 0) + v
    return out


def slice_priced(u15, rec):
    """{positions: {stage: (measured, priced)}}: what the slice's guest measured, and what M15's units price
    for it with this design's counts (verifier(), openings as built) (derived)."""
    out = {}
    for positions in SLICE_POSITIONS:
        priced = by_stage(verifier(u15, slice_plan(positions), built=True)[0])
        out[positions] = {stage: (v, priced[stage]) for stage, v in M15.guest_items(rec, positions).items()}
    return out


def slice_ratios(u15, rec):
    """{stage: (ratio, positions)}: measured over priced, the larger of the slice's two sizes."""
    out = {}
    for positions, stages in slice_priced(u15, rec).items():
        for stage, (got, priced) in stages.items():
            if stage not in out or got / priced > out[stage][0]:
                out[stage] = (got / priced, positions)
    return out


# The slice's lookup argument as its verifier runs it (crates/tensor/verify/src/layout.rs, `instances` and
# `size_log`): 25 segments, each (how many, the size it grows with, layers beyond that). 14 of the hidden
# units (11 range lookups, the clamp's exception, GELU, the branch's exception), 2 range lookups of the
# activations, the row's shift, 4 range lookups of the exceptions and their table, then the tables of ranges
# (2^17 rows), of GELU (2^14) and of shifts (2^5). Until Q35 each segment was an instance of its own, a fraction
# tree ("instances": the records before research/runs/M15-q35-rerun.md); since Q35 they are the leaves of one tree,
# laid out longest first and each aligned to its length (`lookup_layout`), in the next power of two ("tree").
SLICE_INSTANCES = ((14, "t", 12), (2, "t", 10), (1, "t", 0), (5, "e", 0), (1, None, 17), (1, None, 14), (1, None, 5))
SLICE_FORMS = ("instances", "tree")

# The forms of a full request's lookup arguments that the gas is derived for (docs/05-open-questions.md, Q35).
# The first is how section 3 counts the arguments, and what the estimate of section 7 takes: no code has built
# it. The slice built the second kind.
LOOKUP_FORMS = (
    ("one", "one instance an argument, a tree over all its leaves, as section 3 counts the arguments and as the "
            "slice's verifier runs its own since Q35"),
    ("padded", "the slice's form before Q35, all through: every side padded and an instance for each lookup column "
               "of each domain"),
    ("boxes", "the slice's verifier before Q35, on the design's boxes: an instance for each lookup column of each "
              "box"),
)


def slice_lookup_work(log_t, log_e, form):
    """(rounds of degree 3, instance-layers) of the slice's lookup argument (verifier.rs, `gkr`) in a form of
    SLICE_FORMS: layer k has one sumcheck of k rounds, and for each instance of more than k layers four values
    that the verifier reads, takes into the transcript and combines. One tree has one instance, as deep as its
    leaves need."""
    sizes = [more + {"t": log_t, "e": log_e, None: 0}[grows] for n, grows, more in SLICE_INSTANCES for _ in range(n)]
    top = V.log2_ceil(sum(1 << x for x in sizes)) if form == "tree" else max(sizes)
    return top * (top - 1) // 2, top if form == "tree" else sum(sizes)


def slice_form(rec):
    """The form of SLICE_FORMS of the verifier that made a record, from its guest's calls of Poseidon2 in the
    lookup stage: three a round and three an instance-layer, and under 100 more (the roots, the values at the
    leaves' points, the challenges). Exactly one form must fit at both sizes."""
    k = M15.STAGES.index("lookup argument")
    fits = []
    for form in SLICE_FORMS:
        fit = True
        for positions in SLICE_POSITIONS:
            g = rec["guest"][positions]
            rounds, layers = slice_lookup_work(V.log2_ceil(positions), rec["sizes"][positions]["log_e"], form)
            fit = fit and 0 <= g[k]["poseidon2"] - g[k - 1]["poseidon2"] - 3 * (rounds + layers) < 100
        fits += [form] if fit else []
    if len(fits) != 1:
        sys.exit(f"the slice's lookup stage fits {len(fits)} of the forms {SLICE_FORMS}, not one: SLICE_INSTANCES is "
                 "not the layout of the verifier that made the record")
    return fits[0]


def lookup_fit(u15, rec):
    """The slice's lookup stage as a line in its instance-layers: {"layer": PGU an instance-layer, "fixed": PGU
    an argument, "sizes": [(positions, the stage's PGU, rounds, instance-layers)], "form": the record's form}.
    The stage's gas at the slice's two sizes, less its rounds at the measured round of degree 3 (derived: two
    sizes, two unknowns, so nothing holds the line but the stage's calls of Poseidon2, slice_form()). In the form
    of one tree an instance-layer is a layer, and its price holds what grows with the layers' depth: the
    equality polynomial of each layer's point, one factor a round."""
    r3, k = u15["round", CHOICE, 3, "poseidon2"], M15.STAGES.index("lookup argument")
    form = slice_form(rec)
    sizes = []
    for positions in SLICE_POSITIONS:
        g = rec["guest"][positions]
        rounds, layers = slice_lookup_work(V.log2_ceil(positions), rec["sizes"][positions]["log_e"], form)
        sizes.append((positions, g[k]["gas_of_stage"], rounds, layers))
    (_, g1, r1, l1), (_, g2, r2, l2) = sizes
    layer = ((g2 - r2 * r3) - (g1 - r1 * r3)) / (l2 - l1)
    fixed = g1 - r1 * r3 - l1 * layer
    if layer <= 0 or fixed < 0:
        sys.exit("the slice's lookup stage does not grow with its instance-layers")
    return {"layer": layer, "fixed": fixed, "sizes": sizes, "form": form, "r3": r3}


def slice_predicted(line, rec, form="tree"):
    """{positions: (PGU predicted, measured)} of the slice's lookup stage in `form`, priced by `line`, a line of
    lookup_fit() (derived), beside what `rec`'s guest measured."""
    k = M15.STAGES.index("lookup argument")
    out = {}
    for positions, _, _, _ in line["sizes"]:
        rounds, layers = slice_lookup_work(V.log2_ceil(positions), rec["sizes"][positions]["log_e"], form)
        out[positions] = (rounds * line["r3"] + layers * line["layer"] + line["fixed"],
                          rec["guest"][positions][k]["gas_of_stage"])
    return out


# The slice's tree holds 25 segments, and their work at its leaves is in the fixed part of its line (lookup_fit).
# A full request's tree, in the form of one instance an argument, holds a segment for each lookup column of each
# box (the instances of the form with boxes). Each segment beyond the slice's 25 an argument is priced at
# SEGMENT_FOLDS of M15's measured fold (a product in the extension, its sums and two values read): at the leaves
# it takes two products and their sums (crates/tensor/verify/src/verifier.rs, the tree's leaves) and its share
# of the factors of the high variables (tables.rs, `eq_high`), about one product more. An assumption, not a
# measurement; a full request's verifier will measure it.
SLICE_SEGMENTS = sum(n for n, _, _ in SLICE_INSTANCES)
SEGMENT_FOLDS = 3


def tree_segments(pl, cell_factor=1):
    """The segments of a full request's trees in the form of one instance an argument: one for each lookup
    column of each box of each domain, one more for a table's own side, and one for a row's values, as
    lookup_work() counts the instances of the form with boxes."""
    return sum(d["count"] * len(box_logs(d["dims"])) * (
        1 if d["name"].startswith("values of a row") else d["lookups"] * cell_factor + (d["kind"] == "tables"))
        for d in pl["domains"])


def box_logs(dims):
    """log2 of the places of each box of a tensor, cut as sizes() cuts it."""
    if dims[0] == "pairs":
        _, t, window, heads = dims
        side = V.log2_ceil(t // GRID)
        return [2 * side + k for _ in range(looked_at(t, window)[1]) for k in range(heads.bit_length())
                if heads >> k & 1]
    logs = [0]
    for d in dims:
        logs = [x + k for x in logs for k in range(d.bit_length()) if d >> k & 1]
    return logs


def lookup_work(pl, form, cell_factor=1):
    """(rounds of degree 3, instance-layers, arguments) of a full request's lookup arguments in a form of
    LOOKUP_FORMS, each argument run as the slice's verifier runs its own (slice_lookup_work). In the slice's two
    forms the instances of a domain are its lookups a place, one more for a table's own side, and one for a
    row's values, which the slice looks up as one tuple; an argument has the layers of the largest domain. These
    are readings of a verifier that does not exist (projected)."""
    arguments = sum(blocks * a for blocks, _, a, _ in pl["pieces"])
    if form == "one":
        depths = [(blocks * a, V.log2_ceil(leaves * cell_factor)) for blocks, _, a, leaves in pl["pieces"]]
        return sum(n * d * (d - 1) // 2 for n, d in depths), sum(n * d for n, d in depths), arguments
    layers = top = 0
    for d in pl["domains"]:
        logs = [V.log2_ceil(d["padded"])] if form == "padded" else box_logs(d["dims"])
        if form == "boxes" and (len(logs) != d["boxes"] or sum(1 << x for x in logs) != d["boxed"]):
            sys.exit(f"{d['name']}: box_logs() does not cut it as sizes() does")
        instances = 1 if d["name"].startswith("values of a row") else (
            d["lookups"] * cell_factor + (d["kind"] == "tables"))
        layers += d["count"] * instances * sum(logs)
        top = max(top, max(logs))
    return arguments * top * (top - 1) // 2, layers, arguments


def rederive(u15, pl, ratios, line, form=LOOKUP_FORMS[0][0]):
    """{item: PGU} of the full request derived again: the items priced with M15's units (openings as built; the
    lookup arguments by their rounds and instance-layers in `form`, at the line of lookup_fit()), each of the
    others times its stage's ratio where above 1 (derived; projected for a full request). Then the items as
    priced, the proof's bytes, and what each item was multiplied by."""
    # the form with every side padded pads the cells too, as the slice does: the claims and the openings follow
    items, nbytes, _ = verifier(u15, pl, built=True, packing="padded" if form == "padded" else "boxes",
                                lookup=(form, line))
    times = {k: 1.0 if k == "lookup arguments" else max(1.0, ratios[STAGE[k]][0]) for k in items}
    return {k: v * times[k] for k, v in items.items()}, items, nbytes, times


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


# A multiplication in the extension on a card: three in Goldilocks and seven additions, Karatsuba's form (an
# assumption; the CPU prover's schoolbook form takes four and two, 104 instructions against these 100). An
# addition in the extension: two in Goldilocks.
EXT_MUL = mix((3, MIX["gl_mul"]), (7, MIX["gl_add"]))
EXT_ADD = mix((2, MIX["gl_add"]))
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


def kind_mix(field=CHOICE):
    """The instructions on a card of one operation of each kind the CPU prover counts (model/m15_slice.py,
    KINDS): MIX's, an assumption. The bytes given to SHA-256 are in its blocks."""
    return {"base_mul": MIX["gl_mul"], "base_add": MIX["gl_add"], "ext_mul": EXT_MUL,
            "ext_base_mul": mix((2, MIX["gl_mul"])), "ext_add": EXT_ADD, "sha_bytes": {},
            "sha_blocks": MIX["sha256_block"], "poseidon2": MIX["poseidon2"], "butterfly": BUTTERFLY[field]}


def lanes(per, units, field=CHOICE):
    """Cycles of a multiprocessor of `units` units of work, each the operations `per` (counted by the CPU
    prover), at the rates of TABLE5."""
    k = kind_mix(field)
    return units * sum(v * cycles(k[kind]) for kind, v in per.items())


def work(pl, n, counts, cell_factor=1.0, field=CHOICE, rate_log=RATE_LOG):
    """[(part, {lane: amount})] of proving the plan: multiply-accumulates, cycles of a multiprocessor, bytes.
    The operations a unit of work are the CPU prover's own (`counts`, model/m15_slice.py's per_unit at 1,024
    positions): a cell for the witness and the zero-checks, a leaf for the lookup arguments, an element
    committed for the batching and the openings, an element of a column for the openings' folded codewords;
    the commitment by its structure (h + 1 butterflies and h/2 additions an element committed, each row in
    whole blocks of SHA-256, three calls of Poseidon2 a row). What stays an assumption: the forward pass's
    products and the matrix-product sumchecks on the tensor cores (DIGITS; the CPU prover counts one product
    by an element of the extension a weight and an activation, which is what the tensor cores are given), the
    shifts and masks that cut values into cells (MIX), every byte moved (BYTES), and an encoding done again for
    the rows the queries open, on both cards, as before."""
    N, K = n["boxed"] * cell_factor, n["lookups"] * cell_factor
    leaves = sum(blocks * a * x for blocks, _, a, x in pl["pieces"]) * cell_factor
    req, wts = committed(N, rate_log=rate_log), committed(pl["weights"], rate_log=rate_log)
    E, E_w = req["columns"] << req["h"], wts["columns"] << wts["h"]
    H, H_w = (1 << req["h"]) << (rate_log - 1), (1 << wts["h"]) << (rate_log - 1)
    size = FIELD[field]["bytes"]
    code = size << rate_log                                   # bytes of codeword a cell
    add = MIX["gl_add"] if field == "gl2" else MIX["kb_add"]
    encode = {"lanes": E * ((req["h"] + rate_log) * (1 << (rate_log - 1)) * cycles(BUTTERFLY[field])
                            + req["h"] / 2 * cycles(add)),
              "memory": N * code * 2 * BYTES["encode_passes"]}
    blocks = math.ceil((size * req["columns"] + 9) / 64)      # blocks of SHA-256 a row
    c = counts
    return [
        ("the forward pass and its cells", {
            "tensor": pl["macs"] * DIGITS["cell"] * DIGITS["weight"],
            "lanes": lanes(c["witness"], N) + cycles(mix((N, MIX["cell"]))),
            "memory": N * BYTES["cell"] + K * BYTES["lookup"]}),
        ("the commitment: encoding", encode),
        ("the commitment: hashing", {
            "lanes": req["rows"] * (blocks * cycles(MIX["sha256_block"])
                                    + c["poseidon2_row"] * cycles(MIX["poseidon2"])),
            "memory": N * code}),
        ("zero-checks", {"lanes": lanes(c["zero"], N), "memory": N * BYTES["zero_cell"]}),
        ("lookup arguments", {"lanes": lanes(c["lookup"], leaves), "memory": K * BYTES["lookup_argument"]}),
        ("matrix-product sumchecks", {
            "tensor": DIGITS["field"] * (pl["weights"] * DIGITS["weight"] + pl["hints"] * DIGITS["cell"])}),
        ("batching, and the openings", {
            "lanes": (encode["lanes"] + lanes(c["batching"], E + E_w) + lanes(c["open_element"], E + E_w)
                      + lanes(c["open_column"], H + H_w)),
            "memory": encode["memory"] + N * BYTES["batching_cell"]}),
    ]


def seconds(pl, n, card, counts, cell_factor=1.0, field=CHOICE, rate_log=RATE_LOG):
    r = rates(card)
    parts = [(name, {lane: amount / r[lane] for lane, amount in lanes_.items()})
             for name, lanes_ in work(pl, n, counts, cell_factor, field, rate_log)]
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
    print("   the bytes a unit of work moves through memory (assumptions of this script, BYTES): "
          + "; ".join(f"{k} {v:,.0f}" for k, v in BYTES.items())
          + "; the bytes of each operand on the tensor cores (DIGITS): "
          + "; ".join(f"{k} {v:,d}" for k, v in DIGITS.items()))


def serving_share(pl, b):
    """What the serving run reached of the L40S's datasheet rate in bfloat16: two operations a
    multiply-accumulate of the request, over the serving time (derived from a measured time)."""
    return 2 * pl["macs"] / b / CARDS["L40S"]["bf16"]


def estimate(pl, n, card, b, sp1, share, counts, cell_factor=1.0):
    """The time at the peak rates, the share of them the goal and the line need, and three shares. With
    `cell_factor`, every count that grows with the cells is that many times the plan's."""
    _, by_lane, floor = seconds(pl, n, card, counts, cell_factor)
    need = {times: floor / (times * b - sp1) for times in (GOAL, LINE)}
    cases = [(what, k * share, floor / (k * share), (floor / (k * share) + sp1) / b) for what, k in SCENARIOS]
    return {"floor": floor, "by_lane": by_lane, "need": need, "cases": cases, "budget": GOAL * b, "sp1": sp1,
            "b": b}


def print_estimate(pl, n, card, b, b_source, sp1, share, counts, sp1_note=""):
    parts, by_lane, floor = seconds(pl, n, card, counts)
    e = estimate(pl, n, card, b, sp1, share, counts)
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


def print_slice(u, rec, rate):
    """The slice's prediction (M14's units, derived before it was built) beside what it measured (M15)."""
    print("== 6. the first slice, milestone M15: product 5 of one block of GPT-2 124M, to the output of GELU; "
          "predicted before it was built (derived from M14's units) and as built (measured)")
    out = {}
    for positions in SLICE_POSITIONS:
        pl = slice_plan(positions)
        cells, lookups, _ = totals(pl)
        items, nbytes, _ = verifier(u, pl)
        total = sum(items.values())
        k = committed(cells)
        s = rec["sizes"][positions]
        measured = M15.guest_items(rec, positions)
        got = sum(measured.values())
        predicted = by_stage(items)
        print(f"   {positions:,d} positions: {positions * M1.F:,d} results of a product with inner dimension {M1.D}")
        print(f"      predicted: {cells:,d} cells = 2^{math.log2(cells):.2f} in {k['columns']} column(s) of "
              f"2^{k['h']}; {lookups:,d} lookups; the verifier in the guest {total:,.0f} PGU = {V.sci(total)}, "
              f"{total * rate:.2f} s at M12's rate (projected); the proof {nbytes:,.0f} bytes")
        print(f"      as built: {s['request_used']:,d} cells in {s['request_cols']} column(s) of 2^{s['request_h']}; "
              f"{s['lookups']:,d} lookups and {s['table_rows']:,d} rows of tables; the proof {s['proof_bytes']:,d} "
              f"bytes; the guest {got:,.0f} PGU = {V.sci(got)} (measured, with the input rows SP1's report leaves "
              f"out, derived), {got / total:.2f} times the prediction")
        print("      by stage, measured against predicted: "
              + "; ".join(f"{stage} {measured[stage]:,.0f} against {predicted[stage]:,.0f} "
                          f"({measured[stage] / predicted[stage]:.2f})" for stage in measured))
        out[positions] = {"cells": cells, "lookups": lookups, "gas": total, "bytes": nbytes, "columns": k["columns"],
                          "measured": got, "stages": {st: (measured[st], predicted[st]) for st in measured},
                          "built": s}
    return out


def print_counts(counts):
    """The CPU prover's operations a unit of work (M15, measured) beside this script's assumptions before."""
    print("   the operations a unit of work, as the CPU prover counted them at 1,024 positions (measured, model/"
          "m15_slice.py), beside what this script assumed before the slice:")
    out = {}
    for what, before, key, kind in COST_BEFORE:
        if kind == "poseidon2_row":
            now = counts["poseidon2_row"]
        elif kind == "moebius":
            now = HEIGHT_LOG / 2
        else:
            now = counts[key].get(kind, 0.0)
        out[what] = (before, now)
        print(f"      {what}: {before:,d} before, {now:,.2f} counted")
    for key, name in (("witness", "the witness, a cell"), ("zero", "a zero-check, a cell"),
                      ("lookup", "a lookup argument, a leaf"), ("batching", "the batching, an element committed"),
                      ("open_element", "an opening, an element committed"),
                      ("open_column", "an opening, an element of a column")):
        print(f"      {name}: " + ", ".join(f"{v:,.2f} {k}" for k, v in counts[key].items() if v > 5e-3))
    return out


# ---------------------------------------------------------------------------------------------------------

def print_rerun(u, before, units_now, rec, now):
    """The slice's verifier after the two cheaper forms of Q34 (the same exit test run again), against M15's:
    the units that changed, the stop rule on units, and the guest's gas by stage (measured)."""
    print("== 4, the slice's verifier after Q34 (the exit test run again, measured): a row's combination as one "
          "wide sum reduced once, and a row hashed with one update of SHA-256")
    over = []
    for (name, mine, theirs, what), (_, was, _, _) in zip(M15.against_m14(units_now, u), M15.against_m14(before, u)):
        if round(mine, 1) != round(was, 1):
            print(f"   {name}: {mine:,.1f} PGU, {was:,.1f} at M15; against {theirs:,.1f} ({what}): "
                  f"{mine / theirs:.2f} x")
        if mine / theirs > 2 and name.startswith(M15.NAMED):
            over.append(f"{name} ({mine / theirs:.2f} x)")
    print(f"   the stop rule on units, after Q34: {'met, by ' + '; '.join(over) if over else 'not met'}")
    drift = max(abs(M15.counts(now, t)[ph]["ext_add"] - M15.counts(rec, t)[ph]["ext_add"])
                / max(M15.counts(rec, t)[ph]["ext_add"], 1) for t in M15.SIZES for ph in M15.PHASES)
    print(f"   the prover's counts: those of M15's record, but the additions in the extension, which differ by at "
          f"most {drift:.1e} of themselves (its parallel sums were then combined as its threads split the work)")
    for t in M15.SIZES:
        was, got = M15.guest_items(rec, t), M15.guest_items(now, t)
        changed = "; ".join(f"{k} {got[k]:,.0f}, was {was[k]:,.0f}" for k in got if got[k] != was[k])
        print(f"   {t:,d} positions: the guest {M15.guest_total(now, t):,.0f} PGU = {V.sci(M15.guest_total(now, t))}, "
              f"{M15.guest_total(now, t) / M15.guest_total(rec, t):.3f} times M15's; {changed}")


def print_q35(before, now, again, counted):
    """The slice's verifier after Q35 against the record before it (measured): the guest's gas by stage at both
    sizes, the lookup stage against what the line of the 25 instances predicted for one tree, and the prover's
    lookup argument against the run after the review (`counted`), when that is another record than `now` (with
    one record named, as the exit test names its own log, there is nothing to set beside it)."""
    print("== 4, the slice's verifier after Q35 (the exit test run again, measured): the lookup argument as one "
          "tree over every lookup and every table, the tables told apart by a tag on the denominators; and the "
          "batching's products over the high variables of its point shared between segments")
    for t in M15.SIZES:
        was, got = M15.guest_items(before, t), M15.guest_items(now, t)
        print(f"   {t:,d} positions: the guest {M15.guest_total(now, t):,.0f} PGU = {V.sci(M15.guest_total(now, t))}, "
              f"{M15.guest_total(now, t) / M15.guest_total(before, t):.3f} times after Q34; "
              + "; ".join(f"{k} {got[k]:,.0f}, was {was[k]:,.0f} ({got[k] / was[k]:.2f})" for k in got
                          if got[k] != was[k]))
    for positions, (predicted, got) in slice_predicted(again["inst_line"], now).items():
        print(f"   the lookup stage at {positions:,d} positions: {got:,d} PGU measured, {predicted:,.0f} predicted for "
              f"one tree by the line of the 25 instances (derived): {got / predicted:.2f} times")
    if counted is now:
        return
    for t in M15.SIZES:
        a, b, s = M15.counts(now, t)["lookup argument"], M15.counts(counted, t)["lookup argument"], now["sizes"][t]
        leaves = s["lookups"] + s["table_rows"]
        print(f"   the prover's lookup argument at {t:,d} positions (measured, the feature count): products in the "
              f"extension {a['ext_mul']:,d}, {a['ext_mul'] / b['ext_mul']:.2f} times the run after the review's; "
              f"additions {a['ext_add']:,d}, {a['ext_add'] / b['ext_add']:.2f} times; the tree's "
              f"{1 << V.log2_ceil(leaves):,d} leaves for {leaves:,d} lookups and rows of tables "
              f"({(1 << V.log2_ceil(leaves)) / leaves:.2f} times)")
    print("   the prover's counts a unit of work below are taken from the run after Q35: outside the lookup argument "
          "they are those of the run after the review (model/m15_slice.py, after_q35)")


def print_line(line, what):
    r3 = line["r3"]
    print(f"   the slice's lookup stage as {what}: "
          + "; ".join(f"at {positions:,d} positions {gas:,d} PGU, {rounds} rounds of degree 3 "
                      f"({rounds * r3 / gas * 100:.0f} % of the stage at the measured {r3:,.1f} PGU a round) and "
                      f"{layers} instance-layers" for positions, gas, rounds, layers in line["sizes"])
          + f"; as a line in the instance-layers, {line['layer']:,.0f} PGU an instance-layer and "
          f"{line['fixed']:,.0f} PGU fixed an argument (derived: two sizes, two unknowns)")


def print_rederived(u, u15, rec, plans, rate, inst_line):
    """Section 4 derived again from the slice's units (M15), and its stop rule. The lookup arguments with one
    instance an argument are priced by the line of `rec`'s slice where its verifier runs one tree (after Q35,
    measured), else by `inst_line`, the line of the slice's 25 instances (before Q35); the slice's two other
    forms always by `inst_line`."""
    ratios = slice_ratios(u15, rec)
    line = lookup_fit(u15, rec)
    tree = line["form"] == "tree"
    lines = {"one": line if tree else inst_line, "padded": inst_line, "boxes": inst_line}
    print("== 4, derived again from the slice's units (M15, measured): the openings as the slice's verifier makes "
          "them, every item priced with M15's units; the lookup arguments by their rounds and their "
          "instance-layers; each other item times what its stage of the slice's guest measured over its price "
          "where above 1 (derived; projected for a full request)")
    for positions, stages in slice_priced(u15, rec).items():
        print(f"   the slice at {positions:,d} positions, by stage of its guest, measured against priced: "
              + "; ".join(f"{stage} {got:,.0f} against {priced:,.0f} ({got / priced:.2f})"
                          for stage, (got, priced) in stages.items()))
    print_line(inst_line, "its verifier ran it before Q35 (25 instances, research/runs/M15-q34-rerun.md)")
    if tree:
        print_line(line, "its verifier runs it since Q35 (one tree)")
        for positions, (predicted, got) in slice_predicted(inst_line, rec).items():
            print(f"   one tree at {positions:,d} positions, predicted by the line of the 25 instances "
                  f"{predicted:,.0f} PGU (derived), measured {got:,d} PGU: {got / predicted:.2f} times")
    out = {}
    for model, pl in plans.items():
        again, priced, nbytes, times = rederive(u15, pl, ratios, lines["one"])
        before = verifier(u, pl)[0]
        total = sum(again.values())
        rounds3, layers, arguments = lookup_work(pl, LOOKUP_FORMS[0][0])
        print(f"-- {pl['name']}, with {LOOKUP_FORMS[0][1]} ({arguments} arguments, {rounds3:,d} rounds, {layers:,d} "
              f"instance-layers, {tree_segments(pl):,d} segments at the leaves): {total:,.0f} PGU = {V.sci(total)}, {total / sum(before.values()):.2f} times "
              f"section 4's {V.sci(sum(before.values()))}; the proof {nbytes / 1e6:.2f} MB; {V.band(total)}, "
              f"{V.BANDS[0] / total:.1f} times under the line, {total / V.BANDS[0]:.2f} of it; "
              f"{total * rate[model][0]:.2f} s at M12's rate (projected, if proving time follows prover gas)")
        if tree:
            extra = max(0, tree_segments(pl) - SLICE_SEGMENTS * arguments)
            seg = extra * SEGMENT_FOLDS * u15["m15"]["fold"]
            print(f"      of which the {extra:,d} segments beyond the slice's {SLICE_SEGMENTS} an argument, at "
                  f"{SEGMENT_FOLDS} of M15's folds each (an assumption): {seg:,.0f} PGU, {seg / total * 100:.1f} % "
                  f"of the gas")
        for k in again:
            print(f"      {k:<50} M14's units {before[k]:>12,.0f}; M15's {priced[k]:>12,.0f}; "
                  f"times {times[k]:.2f}: {again[k]:>12,.0f}")
        forms = {}
        for form, what in LOOKUP_FORMS[1:]:
            other, _, other_bytes, _ = rederive(u15, pl, ratios, lines[form], form)
            rounds3, layers, _ = lookup_work(pl, form)
            forms[form] = {"total": sum(other.values()), "lookup": other["lookup arguments"], "layers": layers,
                           "rounds": rounds3, "bytes": other_bytes, "seconds": sum(other.values()) * rate[model][0]}
            print(f"      with {what} ({rounds3:,d} rounds, {layers:,d} instance-layers): the lookup arguments "
                  f"{other['lookup arguments']:,.0f} PGU, in all {sum(other.values()):,.0f} PGU = "
                  f"{V.sci(sum(other.values()))}, {sum(other.values()) / V.BANDS[0]:.2f} of the line; the proof "
                  f"{other_bytes / 1e6:.2f} MB (projected)")
        out[model] = {"items": again, "total": total, "seconds": total * rate[model][0], "priced": priced,
                      "bytes": nbytes, "before": sum(before.values()), "forms": forms, "times": times,
                      "work": lookup_work(pl, LOOKUP_FORMS[0][0])}
    for model in MODELS:
        if out[model]["total"] >= V.BANDS[0]:
            sys.exit(f"{MODELS[model]}: the verifier's gas derived again from the slice's units is not under "
                     f"3 x 10^8 PGU; the stop rule of docs/07-stage4-build-b.md, section 8")
    built = ("which the slice's verifier runs since Q35, its lookup stage measured" if tree
             else "which no code has built")
    print(f"   the stop rule of section 8 on the verifier's gas derived again (over 3 x 10^8 PGU): not met with "
          f"one instance an argument, {built}. In the forms the slice's code gave before Q35, of the line: "
          + "; ".join(f"{MODELS[model]} " + " and ".join(f"{out[model]['forms'][form]['total'] / V.BANDS[0]:.2f}"
                                                         for form, _ in LOOKUP_FORMS[1:]) for model in MODELS)
          + " (every side padded, with boxes)")
    out["line"], out["inst_line"] = line, inst_line
    return out, ratios


def held(v):
    """What `--check` holds beyond a figure standing somewhere in the note: [(document, text, times)], the
    sentences and table rows that carry a deciding figure with the words beside it, each to stand in its
    document that many times; and the deciding figures themselves, which may stand in DOCUMENTS only inside
    such a text. `v` holds main()'s values."""
    again, est, at_share, in_form = v["again"], v["est"], v["at_share"], v["in_form"]
    sci, line = V.sci, V.BANDS[0]
    keys = (("L40S", "gpt2"), ("L40S", "gemma3"), ("H200", "gpt2"))
    forms = [form for form, _ in LOOKUP_FORMS[1:]]
    total = {(m, f): again[m]["forms"][f]["total"] for m in MODELS for f in forms}
    total.update({(m, "one"): again[m]["total"] for m in MODELS})
    of = {k: x / line for k, x in total.items()}
    triple = lambda xs: "{:,.0f}, {:,.0f} and {:,.0f} times".format(*xs)             # noqa: E731
    multiples = {"one": [at_share[k] for k in keys]}
    multiples.update({f: [in_form[(f,) + k][1] for k in keys] for f in forms})
    sp1 = {"one": [est[k]["sp1"] for k in keys]}
    sp1.update({f: [in_form[(f,) + k][0] for k in keys] for f in forms})
    need = {t: [est[k]["need"][t] * 100 for k in keys] for t in (GOAL, LINE)}
    case = {k: {what: (s, m) for what, _, s, m in est[k]["cases"]} for k in keys}
    lo = min(m for k in keys for _, m in case[k].values())
    hi = max(m for k in keys for _, m in case[k].values())
    units = {name.split(",")[0]: (mine, theirs) for name, mine, theirs, _ in v["units"]}
    now = {name.split(",")[0]: (mine, theirs) for name, mine, theirs, _ in v["units_now"]}
    ratio = lambda d, name: d[name][0] / d[name][1]                                   # noqa: E731

    gas = f"{sci(total['gpt2', 'one'])} PGU for GPT-2 124M and {sci(total['gemma3', 'one'])} for Gemma 3 270M"
    slices = (f"{of['gpt2', 'padded']:.2f} and {of['gpt2', 'boxes']:.2f} of D-024's line for GPT-2 124M, "
              f"{of['gemma3', 'padded']:.2f} and {of['gemma3', 'boxes']:.2f} for Gemma 3 270M")
    share = (f"{need[GOAL][0]:.2f} % of the L40S's peak rates for GPT-2 124M, {need[GOAL][1]:.2f} % for "
             f"Gemma 3 270M, and {need[GOAL][2]:.2f} % of the H200's")
    one, padded, boxes = (triple(multiples[f]) for f in ("one", "padded", "boxes"))
    note, results, roadmap, decisions, questions = DOCUMENTS
    out = []

    def hold(document, text, times=1):
        out.append((document, text, times))

    # ---- the note ----
    hold(note, f"{gas} with one instance an argument, the form the slice's verifier runs since Q35; in the two "
               f"forms the slice's code gave before it, {slices} (projected)")
    hold(note, f"{min(need[GOAL][:2]):.2f} to {max(need[GOAL][:2]):.2f} % of the L40S's peak rates and "
               f"{need[GOAL][2]:.2f} % of the H200's, over 20,000 times below {min(need[LINE][:2]):.2f} to "
               f"{max(need[LINE][:2]):.2f} % and {need[LINE][2]:.2f} %")
    hold(note, f"SP1's own part is {sp1['one'][0]:.2f} s for GPT-2 124M and {sp1['one'][1]:.2f} s for Gemma 3 270M")
    hold(note, f"the multiply-add, {ratio(units, 'a multiply-add'):.2f} times, because M15's verifier reduced each "
               "product")
    hold(note, f"A fold is {ratio(units, 'a fold of a pair of the extension'):.2f} times the two multiply-adds this "
               "section priced it at")
    hold(note, f"The multiply-add measured {now['a multiply-add'][0]:.1f} PGU, "
               f"{ratio(now, 'a multiply-add'):.2f} times M14's")
    rows = (("One instance an argument: a tree over all the argument's leaves, as section 3 counts the arguments, "
             "and as the slice's verifier runs its own since Q35", "one"),
            ("The slice's form before Q35, all through: every side padded, and an instance for each lookup column "
             "of each domain", "padded"),
            ("The slice's verifier before Q35, on this design's boxes: an instance for each lookup column of each "
             "box", "boxes"))
    for what, form in rows:
        cells = []
        for m in MODELS:
            f = again[m]["forms"].get(form) or {"layers": again[m]["work"][1],
                                                "lookup": again[m]["items"]["lookup arguments"]}
            cells += [f"{f['layers']:,d}", f"{f['lookup']:,.0f}", sci(total[m, form]), f"{of[m, form]:.2f}"]
        hold(note, f"| {what} | " + " | ".join(cells) + " |")
    hold(note, f"| **In all** | **{sci(total['gpt2', 'one'])}**, {total['gpt2', 'one'] / again['gpt2']['before']:.2f} "
               f"times the figure above | **{sci(total['gemma3', 'one'])}**, "
               f"{total['gemma3', 'one'] / again['gemma3']['before']:.2f} times |")
    hold(note, f"In this form the gas is {line / total['gpt2', 'one']:.1f} times under D-024's line for GPT-2 124M "
               f"and {line / total['gemma3', 'one']:.1f} times for Gemma 3 270M")
    hold(note, "Before 8 Dec 2026 this section priced a lookup argument by its rounds, times the 3.25 of the slice's "
               "stage, and gave 1.20 x 10^8 PGU for GPT-2 124M and 1.64 x 10^8 for Gemma 3 270M. Both records of "
               "M15 quote those figures, and M15's own units had given 1.34 x 10^8 and 1.83 x 10^8")
    hold(note, "Before Q35, the same day, it priced one instance an argument with the line of the 25 instances, and "
               "gave 1.06 x 10^8 PGU for GPT-2 124M and 1.40 x 10^8 for Gemma 3 270M; in the slice's two forms, 1.75 x "
               "10^8 and 3.66 x 10^8, and 3.12 x 10^8 and 4.63 x 10^8. Those figures are replaced")
    hold(note, "Before Q35, with the prover's counts of the 25 instances and SP1's own part of 13.81 s and 17.54 s, "
               "this table gave 7,987, 7,118 and 14,102 times at the serving run's share, and needed 1.91 %, 2.05 % "
               "and 3.58 % for the goal. Those figures are replaced")
    hold(note, f"| SP1's own part (section 4, derived again, one instance a lookup argument) | {sp1['one'][0]:.2f} s "
               f"| {sp1['one'][1]:.2f} s | {sp1['one'][2]:.2f} s, the L40S's figure: not measured on an H200 |")
    hold(note, "| Share of the peak rates that meets 10,000 times | "
               + " | ".join(f"{x:.2f} %" for x in need[GOAL]) + " |")
    hold(note, "| Share that meets 20,000 times | " + " | ".join(f"{x:.2f} %" for x in need[LINE]) + " |")
    for label, (what, _) in zip(("At three times the serving run's share", "At the serving run's share",
                                 "At a third of it"), SCENARIOS):
        hold(note, f"| {label} | " + " | ".join(f"{case[k][what][0]:.0f} s, {case[k][what][1]:,.0f} times"
                                                for k in keys) + " |")
    over = lambda f, i: "; the gas is over D-024's line" if of[keys[i][1], f] >= 1 else ""       # noqa: E731
    hold(note, "| One instance a lookup argument (the table above) | SP1's part "
               + " | ".join(f"{s:.2f} s, {m:,.0f} times" for s, m in zip(sp1["one"], multiples["one"])) + " |")
    for what, f in (("The slice's form before Q35, every side padded", "padded"),
                    ("The slice's verifier before Q35, on this design's boxes", "boxes")):
        hold(note, f"| {what} | SP1's part "
                   + " | ".join(f"{s:.2f} s, {m:,.0f} times{over(f, i)}"
                                for i, (s, m) in enumerate(zip(sp1[f], multiples[f]))) + " |")
    hold(note, f"the three shares give from {lo:,.0f} to {hi:,.0f} times")
    hold(note, f"{one} with one instance a lookup argument. No figure is over 20,000, in this form or in the slice's "
               "two earlier ones")
    hold(note, f"reaches {need[GOAL][0]:.2f} % of the peak rates for GPT-2 124M and {need[GOAL][1]:.2f} % for "
               "Gemma 3 270M")
    hold(note, f"The prover needs {need[GOAL][2]:.2f} % for the goal and {need[LINE][2]:.2f} % for 20,000 times")
    third = SCENARIOS[2][0]
    hold(note, f"gives {multiples['one'][2]:,.0f} times, over the goal; a third of it gives "
               f"{case[keys[2]][third][1]:,.0f} times")
    hold(note, f"SP1's own part is {sp1['one'][2]:.2f} s of its budget of {est[keys[2]]['budget']:.1f} s")
    name = "a multiply-add"
    hold(note, f"| A multiply-add, an element of the extension by one of the base field | {units[name][0]:.1f} | "
               f"{units[name][1]:.1f} | **{ratio(units, name):.2f}** |")
    fold = "a fold of a pair of the extension"
    hold(note, f"| A fold of a pair of the extension, its two values read | {units[fold][0]:.1f} | "
               f"{units[fold][1]:.1f}: two multiply-adds, the price section 4 first gave a fold. M14 measured none | "
               f"**{ratio(units, fold):.2f}** |")
    hold(note, f"| A multiply-add, an element of the extension by one of the base field | {units[name][0]:.1f} | "
               f"{now[name][0]:.1f} | {ratio(now, name):.2f} |")
    hold(note, f"**Met** in M15, by the multiply-add ({ratio(units, name):.2f})")
    hold(note, f"After Q34 it is not met: the multiply-add is {ratio(now, name):.2f}, and no unit M14 measured is "
               f"over twice M14's. The fold is {ratio(now, fold):.2f} times the price this note first gave it")
    hold(note, f"Not met with one instance an argument, the form the slice's verifier runs since Q35: {gas}. Met in "
               f"the forms the slice's code gave before Q35: {slices} (every side padded, with boxes)")
    hold(note, f"{one} with one instance a lookup argument; {padded} with every side padded; {boxes} with boxes")
    hold(note, f"At {sp1['one'][0]:.2f} s of the L40S's {est[keys[0]]['budget']:.1f} s for GPT-2 124M")
    hold(note, f"it is {min(sp1['padded'][0], sp1['boxes'][0]):.2f} to {max(sp1['padded'][0], sp1['boxes'][0]):.2f} "
               "s (section 7)")
    hold(note, f"needs {need[GOAL][0]:.2f} % on the L40S for GPT-2 124M and {need[GOAL][2]:.2f} % on the H200")
    # ---- the other documents: the same sentences ----
    replaced = ("M15's record gave 1.34 x 10^8 and 1.83 x 10^8 PGU, and the record after Q34 1.20 x 10^8 and 1.64 x "
                "10^8, with a lookup argument priced by its rounds: those figures are replaced")
    for document, n_gas, n_slices in ((results, 2, 1), (roadmap, 1, 1), (decisions, 1, 1), (questions, 1, 2)):
        hold(document, gas, n_gas)
        hold(document, slices, n_slices)
    hold(results, replaced)
    hold(results, "Before Q35 the same day, with one instance an argument priced by the line of the 25 instances, "
                  "they were 1.06 x 10^8 and 1.40 x 10^8 PGU, and the multiples 7,987, 7,118 and 14,102 times: those "
                  "figures are replaced")
    hold(results, f"reaches {share}")
    hold(results, f"{one} with one instance a lookup argument; {padded} with every side padded; and {boxes} with "
                  "boxes: all under 20,000 on both cards")
    hold(results, f"the multiply-add, at {ratio(units, name):.2f} times")
    hold(results, f"The fold is {ratio(units, fold):.2f} times the two multiply-adds the note had priced it at")
    hold(results, f"{units[name][0]:.1f} PGU, {ratio(units, name):.2f} times | {units[name][1]:.1f}")
    hold(results, f"{units[fold][0]:.1f} PGU, {ratio(units, fold):.2f} times | {units[fold][1]:.1f}, the note's first "
                  "price")
    hold(results, f"The multiply-add measured {now[name][0]:.1f} PGU, {ratio(now, name):.2f} times M14's")
    hold(roadmap, f"{one} with one instance a lookup argument; {padded} with every side padded; and {boxes} with "
                  "boxes: all under 20,000")
    hold(roadmap, f"was over twice M14's, at {ratio(units, name):.2f} times")
    hold(roadmap, f"The fold was {ratio(units, fold):.2f} times the two multiply-adds the note had priced it at")
    hold(roadmap, f"the multiply-add is now {ratio(now, name):.2f} times M14's")
    hold(questions, f"reaches {share}")
    hold(questions, f"{sp1['one'][0]:.2f} s with one instance an argument, and "
                    f"{min(sp1['padded'][0], sp1['boxes'][0]):.2f} to {max(sp1['padded'][0], sp1['boxes'][0]):.2f} s "
                    "in the forms the slice's code gave before Q35")
    hold(questions, f"the multiples are {one} with one instance a lookup argument (Q25, Q35); {padded} with every "
                    f"side padded; and {boxes} with boxes: all under 20,000")
    # the held sentences say in words which card is over the line in which form; the words follow the figures
    problems = []
    if not max(m for ms in multiples.values() for m in ms) < LINE:
        problems.append("the sentences --check holds say that no card is over 20,000 times in any of the three forms; "
                        f"the figures no longer say so: {one}; {padded}; {boxes}")
    deciding = ([sci(x) for x in total.values()] + [f"{m:,.0f}" for ms in multiples.values() for m in ms]
                + [f"{lo:,.0f}", f"{hi:,.0f}"] + [f"{x:.2f} %" for x in need[GOAL]]
                + [f"{s:.2f} s" for s in sp1["one"][:2]])
    return out, list(dict.fromkeys(deciding)), problems


def check_documents(texts, quotes, holds, deciding, superseded=SUPERSEDED, other=OTHER):
    """The failures of `--check`, a list of sentences; empty if the documents hold. `texts` is {document: text}.

    1. Every figure of `quotes` stands in the note (somewhere: this binds a figure to no sentence).
    2. Every text of `holds` stands in its document the number of times given. A text that is part of a longer
       held text is counted outside it.
    3. No figure of `deciding` or of `superseded` stands in a document outside the held texts, but for the
       places `other` counts, where the same digits are another quantity. So a deciding figure changed in one
       place, quoted in a new sentence, or left over from before, fails.

    What it does not hold: that a held sentence is true of the code, the figures of the note that occur once
    and are no deciding figure beyond their presence (1), and any document outside `texts`."""
    flat = {name: " ".join(text.split()) for name, text in texts.items()}
    failures = [f"{DOCUMENTS[0]} does not hold: {x}" for x in quotes if " ".join(x.split()) not in flat[DOCUMENTS[0]]]
    for name, text, times in sorted(holds, key=lambda h: -len(h[1])):
        text = " ".join(text.split())
        found = flat[name].count(text)
        if found != times:
            failures.append(f"{name} holds {found} times, not {times}: {text}")
        flat[name] = flat[name].replace(text, " [held] ")
    for name, rest in flat.items():
        for figure, why in [(x, "a deciding figure") for x in deciding] + \
                           [(x, "a figure this script no longer gives") for x in superseded]:
            found = list(re.finditer(r"(?<![\d,.])" + re.escape(figure) + r"(?![\d,])", rest))
            if len(found) != other.get((name, figure), 0):
                failures.append(f"{name}: {figure}, {why}, stands {len(found)} times outside the sentences this "
                                f"check holds, not {other.get((name, figure), 0)}: "
                                + " ".join(f"...{rest[max(0, m.start() - 60):m.end() + 40]}..." for m in found))
    return failures


def read_documents():
    texts = {}
    for name in DOCUMENTS:
        try:
            with open(os.path.join(ROOT, *name.split("/")), encoding="utf-8") as f:
                texts[name] = f.read()
        except FileNotFoundError:
            sys.exit(f"STAGE4-B-CHECK FAILED: {name} is not there")
    return texts


def main(argv):
    check = argv.count("--check") == 1
    rest = [a for a in argv if a != "--check"]
    if argv.count("--check") > 1 or len(rest) not in (0, 1, 3) or any(a.startswith("-") for a in rest):
        sys.exit("usage: python3 -I model/stage4_b.py [--check] [RECORD | RECORD CURRENT COUNTS]")
    # Four records of one exit test: the slice as M15 built it (RECORD); its verifier after Q34, with 25
    # instances in its lookup argument, whose line prices the slice's forms before Q35; the run after the prover's
    # sums stopped depending on the threads (COUNTS); and the verifier and the prover as they now are (CURRENT:
    # after Q35, one tree), from which section 4 is derived again and the prover's counts a unit are taken. With
    # one record named, as the exit test names its own log, it is RECORD, CURRENT and COUNTS; the record after
    # Q34 is always the repository's.
    record = rest[0] if rest else M15.DEFAULT_RECORD
    current = rest[1] if len(rest) > 1 else (record if rest else M15.Q35_RECORD)
    counted = rest[2] if len(rest) > 2 else (record if rest else M15.COUNTS_RECORD)
    runs, programs = V.parse(V.DEFAULT_RECORD)
    V.check(runs, programs, V.DEFAULT_RECORD)
    u = V.unit_costs(runs)
    rec = M15.parse(record)
    M15.check(rec, record)
    m15 = M15.units(rec)
    u15 = m15_units(u, m15)
    # the verifier after Q34 and before Q35: its 25 instances' line, and its units and stages
    q34 = M15.parse(M15.RERUN_RECORD)
    M15.check(q34, M15.RERUN_RECORD)
    m15_before = M15.units(q34)
    u15_before = m15_units(u, m15_before)
    inst_line = lookup_fit(u15_before, q34)
    if inst_line["form"] != "instances":
        sys.exit(f"{M15.RERUN_RECORD}: its lookup argument is not that of 25 instances")
    # the run whose counts no longer depend on the threads, held to the two before it
    last = rec if counted == record else M15.after_review(counted, rec, q34)
    # the verifier and the prover as they now are: the units and the guest's stages, from which section 4 is
    # derived again, and the prover's counts a unit of work (outside the lookup argument they are those of `last`,
    # which after_q35 holds them to)
    now = rec if current == record else M15.after_q35(current, last, q34)
    counts = M15.per_unit(now)
    m15_now = M15.units(now)
    u15_now = m15_units(u, m15_now)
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
    again, ratios = print_rederived(u, u15_now, now, plans, machine3, inst_line)
    if not rest:
        print_rerun(u, m15, m15_before, rec, q34)
    if last is not rec:
        fewer = max((M15.counts(rec, t)[ph]["ext_add"] - M15.counts(last, t)[ph]["ext_add"])
                    / max(M15.counts(rec, t)[ph]["ext_add"], 1) for t in M15.SIZES for ph in M15.PHASES)
        print(f"   the prover's counts after the review (the exit test run a third time, measured): its parallel sums are joined "
              f"with no zero to start from, so the count no longer depends on the threads. Every count is that of "
              f"M15's record, but the additions in the extension, fewer by at most {fewer:.1e} of themselves; the "
              f"guest's gas, its units and the proofs are those of the record after Q34 "
              f"(model/m15_slice.py, after_review)")
    if again["line"]["form"] == "tree":
        print_q35(q34, now, again, last)
    print_cards()
    counted = print_counts(counts)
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
          f"{small + gas['gpt2']['seconds']:.2f} s; derived again from the slice's units "
          f"{small + again['gpt2']['seconds']:.2f} s (projected)")
    est = {}
    for model in MODELS:
        sp1 = small + again[model]["seconds"]
        est["L40S", model] = print_estimate(plans[model], cells[model], "L40S", machine3[model][1],
                                            "measured, M12's third machine", sp1, share[model], counts)
    sp1 = small + again["gpt2"]["seconds"]
    est["H200", "gpt2"] = print_estimate(
        plans["gpt2"], cells["gpt2"], "H200", SERVING_H200["gpt2"], SERVING_H200_SOURCE, sp1, share["gpt2"],
        counts, "; not measured on an H200, the L40S's figure is used")
    _, _, gl = seconds(plans["gpt2"], cells["gpt2"], "L40S", counts)
    _, _, kb = seconds(plans["gpt2"], cells["gpt2"], "L40S", counts, field="kb4")
    _, _, quarter = seconds(plans["gpt2"], cells["gpt2"], "L40S", counts, rate_log=2)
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
    at_share = {key: next(case[3] for case in e["cases"] if case[0] == SCENARIOS[1][0]) for key, e in est.items()}
    over = all(v > LINE for v in at_share.values())
    print(f"   the stop rule of section 8, over {LINE:,d} times serving on both cards at the serving run's share: "
          f"{'met' if over else 'not met'} ("
          + "; ".join(f"{MODELS[model]} on the {card} {v:,.0f} times" for (card, model), v in at_share.items())
          + f"), with {LOOKUP_FORMS[0][1]}")
    # The same with the lookup arguments in the forms the slice's code gives. SP1's part moves with the verifier's
    # gas. With boxes the card's work is the estimate's: a lookup argument is counted by its leaves in either
    # form. With every side padded the cells, lookups and leaves are those of the padded places.
    in_form = {}
    for form, what in LOOKUP_FORMS[1:]:
        for (card, model), e in est.items():
            f = again[model]["forms"][form]
            more = cells[model]["padded"] / cells[model]["boxed"] if form == "padded" else 1.0
            other = estimate(plans[model], cells[model], card, e["b"], small + f["seconds"], share[model], counts,
                             cell_factor=more)
            in_form[form, card, model] = (small + f["seconds"],
                                          next(c[3] for c in other["cases"] if c[0] == SCENARIOS[1][0]),
                                          f["total"] / V.BANDS[0], more, other["floor"])
        rows = {key[1:]: v for key, v in in_form.items() if key[0] == form}
        met = all(v[1] > LINE for v in rows.values())
        print(f"   the same with {what} (projected): "
              + "; ".join(f"{MODELS[model]} on the {card} "
                          + (f"{more:.2f} times the cells, {floor:.2f} s at the peak rates, " if more != 1 else "")
                          + f"SP1's part {s:.2f} s, {m:,.0f} times"
                          + (f" (over {LINE:,d})" if m > LINE else "")
                          + (f" (its gas is {of:.2f} of D-024's line: over it)" if of >= 1 else "")
                          for (card, model), (s, m, of, more, floor) in rows.items())
              + f"; over {LINE:,d} times on both cards: {'yes' if met else 'no'}")
    slices = print_slice(u, rec, machine3["gpt2"][0])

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
        # the slice as built (M15): its sizes, its guest's gas measured, and measured over predicted by stage
        b = s["built"]
        q(f"{b['request_used']:,d}"); q(f"{b['lookups'] + b['table_rows']:,d}"); q(f"{b['proof_bytes']:,d}")
        q(V.sci(s["measured"])); q(f"{s['measured'] / s['gas']:.2f} times")
        for stage, (got, predicted) in s["stages"].items():
            q(f"{got:,.0f}"); q(f"{got / predicted:.2f}")
        # the CPU prover on the machine of the record (measured; it predicts no GPU)
        p, ru = rec["prove"][positions], rec["rusage"][positions]
        q(f"{float(p['request_s']):.2f} s"); q(f"{float(p['commit_R_s']):.2f} s")
        q(f"{ru['maximum resident set size'] / 1e9:.2f} GB")
    q(M15.machine(rec))
    q(f"{queries(RATE_LOG)} queries")
    # section 4 derived again from M15's units, and the counts that replaced COST
    for model in MODELS:
        a = again[model]
        q(V.sci(a["total"])); q(f"{a['total'] / a['before']:.2f} times"); q(f"{V.BANDS[0] / a['total']:.1f} times")
        for k, v in a["items"].items():
            q(f"{v:,.0f}")
    for stage, (r, _) in ratios.items():
        q(f"{r:.2f}")
    q(f"{small + gas['gpt2']['seconds']:.2f} s")
    q(f"{small + gas['gpt2']['seconds']:.2f} s for GPT-2 124M and {small + gas['gemma3']['seconds']:.2f} s for "
      "Gemma 3 270M")
    # the lookup arguments as the slice's verifier ran them before Q35: the rows of the note's table, and the line
    fit, r3 = again["inst_line"], u15_before["round", CHOICE, 3, "poseidon2"]
    by_rounds = [got / priced for got, priced in (slice_priced(u15_before, q34)[positions]["lookup arguments"]
                                                  for positions, _, _, _ in fit["sizes"])]
    q("| The stage, PGU | " + " | ".join(f"{stage:,d}" for _, stage, _, _ in fit["sizes"]) + " |")
    q("| Its rounds of degree 3 | " + " | ".join(f"{rounds}" for _, _, rounds, _ in fit["sizes"]) + " |")
    q(f"at the measured {r3:,.1f} PGU a round | "
      + " | ".join(f"{rounds * r3 / stage * 100:.0f} %" for _, stage, rounds, _ in fit["sizes"]) + " |")
    q("| Its instance-layers | " + " | ".join(f"{layers}" for _, _, _, layers in fit["sizes"]) + " |")
    q("| Measured over its price by rounds alone | " + " | ".join(f"{x:.2f}" for x in by_rounds) + " |")
    q(f"{fit['layer']:,.0f} PGU an instance-layer and {fit['fixed']:,.0f} PGU fixed an argument")
    if again["line"]["form"] == "tree":                           # the lookup argument as one tree (Q35)
        tree, r3t = again["line"], u15_now["round", CHOICE, 3, "poseidon2"]
        q("| The stage, PGU | " + " | ".join(f"{stage:,d}" for _, stage, _, _ in tree["sizes"]) + " |")
        q("| Its rounds of degree 3 | " + " | ".join(f"{rounds}" for _, _, rounds, _ in tree["sizes"]) + " |")
        q(f"at the measured {r3t:,.1f} PGU a round | "
          + " | ".join(f"{rounds * r3t / stage * 100:.0f} %" for _, stage, rounds, _ in tree["sizes"]) + " |")
        q("| Its layers | " + " | ".join(f"{layers}" for _, _, _, layers in tree["sizes"]) + " |")
        q("| Measured over its price by rounds alone | " + " | ".join(
            f"{got / priced:.2f}" for got, priced in (slice_priced(u15_now, now)[positions]["lookup arguments"]
                                                      for positions, _, _, _ in tree["sizes"])) + " |")
        q(f"{tree['layer']:,.0f} PGU a layer and {tree['fixed']:,.0f} PGU fixed")
        predicted = slice_predicted(again["inst_line"], now)
        q("| One tree, predicted by the line of the 25 instances (derived) | "
          + " | ".join(f"{p:,.0f}" for p, _ in predicted.values()) + " |")
        q("| Measured over predicted | " + " | ".join(f"{g / p:.2f}" for p, g in predicted.values()) + " |")
        q(f"{tree_segments(plans['gpt2']):,d} for GPT-2 124M and {tree_segments(plans['gemma3']):,d} for Gemma 3 270M")
    q("| The proof read by the guest | " + " | ".join(f"{again[m]['bytes'] / 1e6:.2f} MB" for m in MODELS) + " |")
    q(f"{in_form['padded', 'L40S', 'gpt2'][3]:.2f} times the cells for GPT-2 124M and "
      f"{in_form['padded', 'L40S', 'gemma3'][3]:.2f} times for Gemma 3 270M")
    if last is not rec:                                           # the exit test's third run
        exponent = math.floor(math.log10(fewer))
        q(f"{fewer / 10 ** exponent:.1f} x 10^{exponent}")
    # the one signed value whose offset is the next power of two (section 1)
    hidden = M1.I32_MAG * M10.UP_MAX + (1 << 11)
    least = 1 << hidden.bit_length()
    if offset(hidden) != (2 * least, 4):
        sys.exit("the hidden unit of Gemma 3 270M's feed-forward layer no longer takes the next power of two")
    q(f"{least - hidden:,d} under 2^{least.bit_length() - 1}, takes 2^{least.bit_length()} and still four cells")
    for name, mine, theirs, _ in M15.against_m14(m15, u):        # the slice's units against M14's
        q(f"{mine:,.1f}"); q(f"{theirs:,.1f}"); q(f"{mine / theirs:.2f}")
    if not rest:                                                  # the units and the guest after Q34
        for (name, mine, theirs, _), (_, was, _, _) in zip(M15.against_m14(m15_before, u), M15.against_m14(m15, u)):
            if round(mine, 1) != round(was, 1):
                q(f"{mine:,.1f}"); q(f"{mine / theirs:.2f}")
        for t in M15.SIZES:
            q(V.sci(M15.guest_total(q34, t))); q(f"{M15.guest_total(q34, t) / M15.guest_total(rec, t):.3f}")
    for what, (b4, now) in counted.items():
        q(f"{now:,.2f}")
    for key in ("witness", "zero", "lookup", "batching", "open_element", "open_column"):
        for kind, v in counts[key].items():
            if v > 5e-3:
                q(f"{v:,.2f}")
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
        q(f"{fits[model][0]} values")
    quotes = list(dict.fromkeys(quotes))
    print(f"== the figures docs/07-stage4-build-b.md quotes, {len(quotes)}: " + " | ".join(quotes))
    holds, deciding, problems = held({"again": again, "est": est, "at_share": at_share, "in_form": in_form,
                                      "units": M15.against_m14(m15, u), "units_now": M15.against_m14(m15_before, u)})
    if check:
        if rest:
            sys.exit("STAGE4-B-CHECK FAILED: --check holds the documents to the four records of the repository; "
                     "name no record with it")
        failures = problems + check_documents(read_documents(), quotes, holds, deciding)
        if failures:
            sys.exit("STAGE4-B-CHECK FAILED:\n   " + "\n   ".join(failures))
        print(f"STAGE4-B-OK: the {len(quotes)} figures stand in {DOCUMENTS[0]}; the {len(deciding)} deciding "
              f"figures stand in {len(DOCUMENTS)} documents only in the {len(holds)} sentences and rows held")
    return {"plans": plans, "cells": cells, "commitments": commits, "gas": gas, "estimates": est, "slices": slices,
            "share": share, "fits": fits, "units": u, "on_card": on_card, "again": again, "ratios": ratios,
            "counts": counts, "at_share": at_share, "units_m15": m15, "in_form": in_form, "quotes": quotes,
            "holds": holds, "deciding": deciding}


if __name__ == "__main__":
    main(sys.argv[1:])
