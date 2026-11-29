#!/usr/bin/env python3
"""Bounds of the sums inside the check of the matrix products (specs/SPEC-0002-checked-matmul.md,
section 7): why no accumulation of crates/check overflows a signed 128-bit integer.

Run: python3 -I model/m3_bounds.py

crates/check adds products of an integer with a field element into a signed 128-bit integer and
reduces once at the end of a sum. That is exact as long as the sum of the magnitudes of the terms
stays below 2^127. This script evaluates that sum of magnitudes for every accumulation of the
crate, and stops with an error if one does not fit.

Two columns. "Any file": the operands are bounded by their type alone (an int8 weight, a 32-bit
word, a field element below p) and the lengths by the largest model a weights file may describe
(SPEC-0003, section 5.1). This is the bound the code relies on: it holds whatever the hints and the
weights are. "GPT-2 124M": the same sums with the operand bounds of the forward pass (SPEC-0003,
sections 3 and 7) and the dimensions of GPT-2 124M, for orientation.

Every figure printed is derived: arithmetic on the limits of SPEC-0003. Nothing here is a
statement about whether a wrong result can pass a check.
"""

import math

P = (1 << 61) - 1                       # the field of the check
I128_MAX = (1 << 127) - 1
I32 = 1 << 31                           # largest magnitude of a 32-bit word
I8 = 1 << 7                             # largest magnitude of an int8 weight

# The largest values of the header fields of a weights file (SPEC-0003, section 5.1).
LIMITS = {"n_layer": 64, "n_head": 64, "n_embd": 4096, "n_ctx": 65536, "vocab": 1 << 24, "d_mlp": 16384}
# GPT-2 124M (SPEC-0003, section 3).
GPT2 = {"n_layer": 12, "n_head": 12, "n_embd": 768, "n_ctx": 1024, "vocab": 50257, "d_mlp": 3072}
# Operand bounds of the forward pass for GPT-2 124M (SPEC-0003, sections 3 and 7).
A_D, A_F, QK, V_MAX, P_SUM = (1 << 14) - 1, (1 << 12) - 1, (1 << 12) - 1, (1 << 14) - 1, 1 << 16
Y_LINEAR = 1_610_514_432                # largest result of products 1, 4, 5, 6, 7 (section 7)
S_MAX, O_MAX = 1_073_217_600, 1_073_676_288


def shapes(cfg, widest_head):
    """Largest number of rows and of inputs of a weight matrix, positions, entries per head."""
    d, f, v = cfg["n_embd"], cfg["d_mlp"], cfg["vocab"]
    d_head = d if widest_head else d // cfg["n_head"]       # a file may have one head
    return {"rows": max(3 * d, f, v), "inputs": max(d, f), "positions": cfg["n_ctx"], "d_head": d_head}


def rows():
    """(what, where in crates/check, magnitude for any file, magnitude for GPT-2 124M)."""
    r = P - 1                                               # largest field element
    a, g = shapes(LIMITS, True), shapes(GPT2, False)
    out = [
        # Since milestone M12 the check adds the terms of this sum block after block of rows
        # (field::pass, each block's part by field::block_column); every partial sum is a sum of
        # some of the same terms, so the bound of the whole sum bounds each. field::dot_column
        # is the order until M12, kept for the tests.
        ("pass over a weight matrix: sum_i W[i][j] * r[i]", "field::pass, field::dot_column",
         a["rows"] * I8 * r, g["rows"] * I8 * r),
        ("weight product, hinted side: sum_i Y[i] * r[i]", "field::dot in checks::Linear::row",
         a["rows"] * I32 * r, g["rows"] * Y_LINEAR * r),
        ("weight product, operand side: sum_j X[j] * v[j]", "field::dot in checks::Linear::row",
         a["inputs"] * I32 * r, g["inputs"] * A_D * r),
        ("scores, running sum: u[c] + K[i][c] * r[i]", "checks::Scores::row",
         r + I32 * r, r + QK * r),
        ("scores, hinted side: sum_{j<=i} S[i][j] * r[j]", "field::dot in checks::Scores::row",
         a["positions"] * I32 * r, g["positions"] * S_MAX * r),
        ("scores, operand side: sum_c Q[i][c] * u[c]", "field::dot in checks::Scores::row",
         a["d_head"] * I32 * r, g["d_head"] * QK * r),
        ("mix, per position: z[j] = sum_c V[j][c] * r[c]", "field::dot in checks::Mix::value",
         a["d_head"] * I32 * r, g["d_head"] * V_MAX * r),
        ("mix, hinted side: sum_c O[i][c] * r[c]", "field::dot in checks::Mix::row",
         a["d_head"] * I32 * r, g["d_head"] * O_MAX * r),
        ("mix, operand side: sum_{j<=i} P[i][j] * z[j]", "field::dot in checks::Mix::row",
         a["positions"] * I32 * r, P_SUM * r),
    ]
    widest = max(row[2] for row in out)
    out.append(("difference of the two sides of a check", "field::agree", 2 * widest,
                2 * max(row[3] for row in out)))
    return out


def bits(v):
    """The n with v < 2^n: how the tables of SPEC-0002 state a bound."""
    return v.bit_length()


def lanes():
    """Milestone M13, the variant of crates/check/src/wide.rs (never a recorded program): every sum of the
    check made by SP1's 256-bit multiply-add, both challenges in one call, copy 0 in the low 128 bits and
    copy 1 in the high 128. A term adds (x + offset) * r_c to lane c, with x + 2^31 from 0 to 2^32 - 1 for a
    32-bit word and x + 2^7 from 0 to 255 for an int8 weight, so every term is at most (2^32 - 1) * (p - 1)
    or 255 * (p - 1), never negative. (what, where in wide.rs, largest lane for any file, largest offset sum
    subtracted afterwards.) A lane below 2^128 carries nothing into the other, and the whole stays below
    2^256, so the call's high 256 bits are zero."""
    r = P - 1
    a = shapes(LIMITS, True)
    word, byte = (1 << 32) - 1, 255
    return [
        ("pass over a weight matrix, lane c", "wide::pass_sums", a["rows"] * byte * r, (1 << 7) * a["rows"] * r),
        ("weight product, hinted side, lane c", "wide::dot in Linear::row", a["rows"] * word * r, I32 * a["rows"] * r),
        ("weight product, operand side, lane c", "wide::dot in Linear::row", a["inputs"] * word * r, I32 * a["inputs"] * r),
        ("scores, running sum: u[c] + (K + 2^31) * r", "wide::Scores::row", r + word * r, I32 * r),
        ("scores, hinted side, lane c", "wide::dot in Scores::row", a["positions"] * word * r, I32 * a["positions"] * r),
        ("scores, operand side, lane c", "wide::dot in Scores::row", a["d_head"] * word * r, I32 * a["d_head"] * r),
        ("mix, per position, lane c", "wide::dot in Mix::value", a["d_head"] * word * r, I32 * a["d_head"] * r),
        ("mix, hinted side, lane c", "wide::dot in Mix::row", a["d_head"] * word * r, I32 * a["d_head"] * r),
        ("mix, operand side, lane c", "wide::dot in Mix::row", a["positions"] * word * r, I32 * a["positions"] * r),
    ]


def main():
    print(f"== the field: p = 2^61 - 1 = {P:,d}; a signed 128-bit integer holds magnitudes below 2^127")
    a = shapes(LIMITS, True)
    print(f"   largest model a weights file may describe (SPEC-0003, section 5.1): a weight matrix of up to "
          f"{a['rows']:,d} rows (the vocabulary) and {a['inputs']:,d} inputs, {a['positions']:,d} positions, "
          f"{a['d_head']:,d} entries per head (one head)")
    print("== the largest magnitude of each accumulation of crates/check (derived)")
    print(f"   {'sum':<50} {'any file':>11} {'GPT-2 124M':>11}   where")
    for what, where, anyfile, gpt2 in rows():
        if anyfile > I128_MAX or gpt2 > anyfile:
            raise SystemExit(f"{what}: does not fit a signed 128-bit integer, or the GPT-2 bound is the larger")
        print(f"   {what:<50} {'below 2^' + str(bits(anyfile)):>11} {'below 2^' + str(bits(gpt2)):>11}   {where}")
    worst = max(row[2] for row in rows())
    print(f"   all {len(rows())} are below 2^127; the largest is below 2^{bits(worst)}, "
          f"{127 - bits(worst)} bits to spare")
    print("   the mix weights of a row are not negative and sum to at most 2^16, so for GPT-2 124M the operand "
          "side of the mix is bounded by that sum, not by the number of positions")

    print("== milestone M13 only, the variant with the sums through SP1's 256-bit multiply-add "
          "(crates/check/src/wide.rs, never a recorded program): the largest lane of each sum, any file (derived)")
    print(f"   {'sum':<50} {'lane':>11} {'offset sum':>11}   where")
    for what, where, lane, offset in lanes():
        if lane >= 1 << 128 or offset > I128_MAX:
            raise SystemExit(f"{what}: a lane reaches 2^128, or the offset sum does not fit a signed 128-bit integer")
        print(f"   {what:<50} {'below 2^' + str(bits(lane)):>11} {'below 2^' + str(bits(offset)):>11}   {where}")
    widest = max(lane for _, _, lane, _ in lanes())
    print(f"   every lane is below 2^128, the largest below 2^{bits(widest)}: no lane carries into the other, and "
          f"the two together stay below 2^{128 + bits(widest)}, under 2^256")

    print("== reduction to a field element (field::reduce), for any signed 128-bit integer x")
    lo = mid = P
    top_max = 31
    s = lo + mid + (P + top_max)
    print(f"   x = lo + 2^61 * mid + 2^122 * top with lo, mid below 2^61 and -32 <= top <= 31; lo + mid + (p + top) "
          f"is at most {s:,d}, below 2^{bits(s)}, so it fits an unsigned 64-bit integer")
    # The larger of: every low bit set under the largest quotient but one, and the largest sum itself.
    folded = max(P + (s >> 61) - 1, (s & P) + (s >> 61))
    print(f"   folded once more it is at most p + {folded - P}, below 2 p: one conditional subtraction gives a "
          f"value below p")
    if s >= 1 << 64 or folded >= 2 * P:
        raise SystemExit("the reduction does not fit")

    print("== why equality in the field is equality of integers, for one result")
    gap = (I32 - 1) + (1 << 31)
    print(f"   a hinted result is a 32-bit word, at most 2^31 in magnitude; the product it stands for is at most "
          f"2^31 - 1 (SPEC-0003, section 7); they differ by at most {gap:,d}, below 2^{bits(gap)}, which is "
          f"below p: a difference that is not zero is not zero in the field")
    if gap >= P:
        raise SystemExit("a result and its hint could differ by a multiple of p")

    print("== a challenge entry: 61 bits of a hash")
    print(f"   a 61-bit string takes 2^61 values and the field has p = 2^61 - 1 elements: the one string that is "
          f"not a field element, p itself, is mapped to 0, so 0 is drawn with probability 2 / 2^61 and every "
          f"other element with 1 / 2^61, if the hash output is uniform (an assumption about SHA-256, not a result)")
    print(f"   log2(p) = {math.log2(P):.6f}")


if __name__ == "__main__":
    main()
