#!/usr/bin/env python3
"""The matrix products and the weights file of the integer GPT-2 (specs/SPEC-0003), for GPT-2 124M,
and the largest values inside its forward pass, for any model.

Run: python3 -I model/m1_products.py

Everything printed here is derived: arithmetic on the configuration of GPT-2 124M and on the constants
and formulas of SPEC-0003 (sections 3, 4, 5 and 7). Nothing is measured by this script. It prints

- the bound of every matrix product, which must fit int32;
- how many results the products of one request have, which is the number of values a prover hands to
  the guest in design 2, next to the count model/designs.py used before the scheme existed;
- the length of the weights file from its layout, next to the size the estimates assumed, and what the
  difference does to the M0 projection for hashing the weights (model/m0_sp1.py);
- the largest magnitude of the values inside the forward pass, for any valid weights file and any
  input, each of which must fit a signed 64-bit integer: the table of SPEC-0003, section 9. This part
  uses the limits of the specification, not the configuration of GPT-2 124M. The script stops with an
  error if one of them does not fit.

The measured counterparts (the length of the file the converter wrote, the digests, the fidelity
figures) are in research/runs/M1-exit-test.md.
"""

import importlib.util
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
I32_MAX = (1 << 31) - 1

# GPT-2 124M (config.json of openai-community/gpt2) and the two table lengths the converter writes.
L, H, D, N_CTX, VOCAB, F = 12, 12, 768, 1024, 50257, 3072
N_EXP, N_GELU = 22528, 16384
# The request of the yardstick: 512 prompt and 512 reply tokens.
PROMPT, REPLY = 512, 512

# SPEC-0003, section 3.
V_MAX = (1 << 14) - 1
P_ROW_SUM = 1 << 16
RES_MAX = (1 << 24) - 1
SHIFT_CAP = 30
GELU_IN_MAX = 1 << 24

# What holds for every valid weights file (SPEC-0003, sections 5.1 and 5.3), as magnitudes.
I64_MAX = (1 << 63) - 1
I8_MAG = 128                    # an int8 entry; -128 is allowed
I32_MAG = 1 << 31               # an int32 entry; -2^31 is allowed
EMB_MAG = (1 << 24) - 1         # EMB_M and EMB_C (rule 6)
EXP_TOP = 1 << 30               # an entry of EXP (rule 3)
D_LIMIT, CTX_LIMIT, F_LIMIT = 4096, 65536, 16384    # n_embd, n_ctx, d_mlp
EPS_LIMIT = (1 << 31) - 1       # ln_eps
K_LIMIT = 62                    # the shifts K of the linear layers, SCORE_K and EMB_K


def act_bound(n):
    b = 14
    while b > 1 and n * 128 * ((1 << b) - 1) > I32_MAX:
        b -= 1
    return (1 << b) - 1


def qk_bound(d_head):
    c = 12
    while c > 1 and d_head * ((1 << c) - 1) ** 2 > I32_MAX:
        c -= 1
    return (1 << c) - 1


def power(v):
    """How large v is, in words: '2^n' if v is a power of two, else 'below 2^n' with the smallest n."""
    n = v.bit_length()
    return f"2^{n - 1}" if v == 1 << (n - 1) else f"below 2^{n}"


def rshr_mag(a, s):
    """The largest magnitude of rshr(x, s) over |x| <= a, for s >= 1 (SPEC-0003, section 4.1)."""
    return (a + (1 << (s - 1))) >> s


def magnitudes():
    """The largest values inside the forward pass: rows of (section, value, bound, reason).

    Each bound follows from the clamps of the forward pass and the validity rules of the weights
    file alone. 'plus rounding' means: with the term 2^(s-1) that rshr adds before it divides.
    """
    rows = []

    # 4.2, embedding.
    emb = I8_MAG * EMB_MAG * EMB_MAG
    rows.append(("4.2", "HEAD_W[k][j] * EMB_M[k] * EMB_C[j], plus rounding", emb + (1 << (K_LIMIT - 1)),
                 f"128 x (2^24 - 1)^2 is {power(emb)}; rounding adds at most 2^{K_LIMIT - 1}"))
    rows.append(("4.2", "rshr(...) + WPE[t][j]", rshr_mag(emb, 1) + I32_MAG,
                 "the shift EMB_K is at least 1; WPE[t][j] is an int32"))

    # 4.3, LayerNorm.
    rows.append(("4.3", "sum_j x[j] + floor(d / 2)", D_LIMIT * RES_MAX + D_LIMIT // 2,
                 f"at most {D_LIMIT:,d} values within RES_MAX"))
    c = 2 * RES_MAX
    rows.append(("4.3", "c[j]", c, "x[j] and mean are both within RES_MAX"))
    rows.append(("4.3", "sum_j c[j]^2", D_LIMIT * c * c, f"at most {D_LIMIT:,d} terms, each {power(c * c)}"))
    var = c * c + EPS_LIMIT
    rows.append(("4.3", "var", var, "at most the largest c[j]^2 plus ln_eps; at least 1, as ln_eps is"))
    # var * 2^(2h) and h, over every bit length n that var can have.
    lengths = range(1, var.bit_length() + 1)
    hs = [(62 - n) >> 1 for n in lengths]
    top = max(min((1 << n) - 1, var) << (2 * h) for n, h in zip(lengths, hs))
    low = min(1 << (n - 1 + 2 * h) for n, h in zip(lengths, hs))
    s_min, s_max = math.isqrt(low), math.isqrt(top)
    if s_min < 1 << 30 or s_max >= 1 << 31:
        sys.exit("LayerNorm: s leaves the range 2^30 <= s < 2^31")
    inv = (1 << 62) // s_min
    rows.append(("4.3", "var * 2^(2h)", top,
                 f"the choice of h, which is between {min(hs)} and {max(hs)}; at least {power(low)}, so s is "
                 f"at least {power(s_min)} and inv at most {power(inv)}"))
    k_min, k_max = 48 - max(hs), 48 - min(hs)
    rows.append(("4.3", "c[j] * inv, plus rounding", c * inv + (1 << (k_max - 1)),
                 f"inv is at most {power(inv)}; the shift 48 - h is between {k_min} and {k_max}"))
    # The magnitude of n[j] is at most that of c[j] * inv / 2^(48 - h), plus 1/2, with inv <= 2^62 / s.
    # s > sqrt(var) * 2^h * (1 - 2^-30), because isqrt(v) > sqrt(v) - 1 and var * 2^(2h) >= 2^60.
    # var > c[j]^2 / d, because var is floor(sum / d) + ln_eps and ln_eps >= 1.
    # Together: below 2^14 * sqrt(d) * (1 + 2^-29) + 1/2, and so, n[j] being an integer and d at most
    # 4,096, at most isqrt(d * 2^28) + 1.
    n_max = math.isqrt(D_LIMIT << 28) + 1
    rows.append(("4.3", "n[j]", n_max,
                 f"var > c[j]^2 / d, so c[j]^2 / var < d: at most 2^14 x sqrt({D_LIMIT:,d}) + 1"))
    rows.append(("4.3", "n[j] * G[j], plus rounding", n_max * I32_MAG + (1 << 7),
                 "G[j] is an int32; rounding adds 2^7"))
    o_ln = rshr_mag(n_max * I32_MAG, 8) + I32_MAG
    rows.append(("4.3", "o[j]", o_ln, "that product shifted by 8, plus B[j], an int32"))

    # 4.4, Quantise: its inputs are LayerNorm outputs, the mix of 4.6 and GELU outputs.
    o_mix = P_ROW_SUM * V_MAX
    o_gelu = max(I32_MAG, GELU_IN_MAX << 6)         # a GELU table entry may be any int32
    if max(o_mix, o_gelu) > o_ln:
        sys.exit("Quantise: the largest input is not a LayerNorm output")
    rows.append(("4.4", "o[j], plus rounding", o_ln + (1 << (SHIFT_CAP - 1)),
                 f"the largest input is a LayerNorm output; rounding adds at most 2^{SHIFT_CAP - 1}"))

    # 4.5 and 4.9, requantisation. A product result is within 2^31 - 1 (section 7; checked below).
    ym = I32_MAX * I32_MAG
    rows.append(("4.5, 4.9", "Y[i] * M[i], plus rounding", ym + (1 << (K_LIMIT - 1)),
                 f"Y[i] is within 2^31 - 1 (section 7), M[i] is an int32; rounding adds at most 2^{K_LIMIT - 1}"))
    out = rshr_mag(ym, 1) + I32_MAG
    rows.append(("4.5", "out[i]", out, "the shift K - s is at least 1; B[i] is an int32"))
    rows.append(("4.6, 4.8", "x[t][j] + r[j]", RES_MAX + out, "a residual value plus an out[i]"))

    # 4.6, attention.
    rows.append(("4.6", "S[j] * SCORE_M[h], plus rounding", ym + (1 << (K_LIMIT - 1)),
                 f"S[j] is within 2^31 - 1 (section 7), SCORE_M[h] is an int32; rounding adds at most "
                 f"2^{K_LIMIT - 1}"))
    z = rshr_mag(ym, 1)
    rows.append(("4.6", "zmax - z[j]", 2 * z, f"the magnitude of z[j] is {power(z)}, because SCORE_K is at least 1"))
    e_sum = CTX_LIMIT * EXP_TOP
    inv_e = (1 << 62) // EXP_TOP
    rows.append(("4.6", "sum_j e[j]", e_sum,
                 f"at most {CTX_LIMIT:,d} positions, each at most {power(EXP_TOP)}; at least {power(EXP_TOP)}, "
                 f"since the largest z gives EXP[0], so inv is at most {power(inv_e)}"))
    rows.append(("4.6", "e[j] * inv", EXP_TOP * inv_e,
                 f"e[j] is at most {power(EXP_TOP)} and inv at most {power(inv_e)}"))

    # 4.7, GELU.
    rows.append(("4.7", "g * 2^6", GELU_IN_MAX << 6, f"g is within GELU_IN_MAX = {power(GELU_IN_MAX)}"))
    return rows


def products_fit_every_header():
    """True if the bounds of section 7 are within int32 for every header the validity rules allow."""
    widths = all(n * 128 * act_bound(n) <= I32_MAX for n in range(1, F_LIMIT + 1))     # n_embd, d_mlp
    heads = all(dh * qk_bound(dh) ** 2 <= I32_MAX for dh in range(1, D_LIMIT + 1))     # d_head
    return widths and heads and P_ROW_SUM * V_MAX <= I32_MAX


def weights_file_bytes():
    """The length of the weights file of GPT-2 124M from its layout (SPEC-0003, section 5.2):
    (header, int32 arrays, int8 matrices), in bytes."""
    n32 = N_EXP + N_GELU + N_CTX * D + L * (14 * D + 2 * F + 2 * H + 4) + 3 * D + 2 * VOCAB + 2
    n8 = L * (4 * D * D + 2 * D * F) + VOCAB * D
    return 64, 4 * n32, n8


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main():
    d_head = D // H
    t = PROMPT + REPLY
    pairs = t * (t + 1) // 2
    a_d, a_f, qk = act_bound(D), act_bound(F), qk_bound(d_head)
    # (number, name, results per request, bound of a result, how the bound is formed)
    products = [
        (1, "query-key-value matrix", L * t * 3 * D, D * 128 * a_d, f"{D} x 128 x {a_d}"),
        (2, "scores", L * H * pairs, d_head * qk * qk, f"{d_head} x {qk} x {qk}"),
        (3, "mix (weights times values)", L * H * t * d_head, P_ROW_SUM * V_MAX, f"2^16 x {V_MAX}"),
        (4, "attention projection", L * t * D, D * 128 * a_d, f"{D} x 128 x {a_d}"),
        (5, "first MLP matrix", L * t * F, D * 128 * a_d, f"{D} x 128 x {a_d}"),
        (6, "second MLP matrix", L * t * D, F * 128 * a_f, f"{F} x 128 x {a_f}"),
        (7, "output head, reply positions only", REPLY * VOCAB, D * 128 * a_d, f"{D} x 128 x {a_d}"),
    ]
    print(f"== bounds of the activations (SPEC-0003, section 3): A({D}) = {a_d}, A({F}) = {a_f}, QK = {qk} "
          f"for d_head = {d_head}")
    print(f"== the seven matrix products for GPT-2 124M, request of {PROMPT} + {REPLY} tokens (derived)")
    print("   #  product                              results per request   bound of a result   share of 2^31 - 1")
    for num, name, count, bound, how in products:
        if bound > I32_MAX:
            sys.exit(f"product {num}: bound {bound} does not fit int32")
        print(f"   {num}  {name:<35} {count:>19,d}   {bound:>17,d}   {100.0 * bound / I32_MAX:5.1f} %   ({how})")
    total = sum(p[2] for p in products)
    print(f"   all results of one request: {total:,d} = {total:.2e} values, {4 * total / 1e9:.2f} GB as int32")

    designs = load("designs").gpt2(PROMPT, REPLY)
    designs_count = designs["hinted"]               # imported, not copied: one definition of the count
    print(f"   the count in model/designs.py: {designs_count:,d}; the same: {'yes' if designs_count == total else 'NO'}")
    integer_macs = (L * t * (3 * D * D + D * D + F * D + D * F) + 2 * L * H * d_head * pairs + REPLY * D * VOCAB)
    print(f"   multiply-accumulates if every product is computed instead: {integer_macs:.3e}")

    header, int32_bytes, n8 = weights_file_bytes()
    size = header + int32_bytes + n8
    print("== the weights file (SPEC-0003, section 5.2), from its layout (derived)")
    print(f"   header {header} bytes + int32 arrays {int32_bytes:,d} bytes + int8 matrices {n8:,d} bytes = {size:,d} bytes "
          f"= {size / 1e6:.1f} MB")
    assumed = designs["params"]
    print(f"   the estimates assumed {assumed:,d} bytes = {assumed / 1e6:.1f} MB (one byte per parameter of the "
          f"matrices and the position table); the file is {100.0 * (size / assumed - 1):+.1f} %")

    # The M0 projection for hashing the weights in the guest: bytes times the per-byte rates of the
    # recorded M0 run, taken unrounded from model/m0_sp1.py. (Until 22 Nov 2026 this line scaled the
    # two figures that script prints, which are rounded to three digits, and so printed 1.63e+09
    # PGU where the unrounded rate gives 1.62e+09.)
    rates = load("m0_sp1").recorded_rates()
    per_byte_cycles, per_byte_gas = rates["hash_cycles_per_byte"], rates["hash_gas_per_byte"]
    print(f"   hashing it with SHA-256 in the guest, at the per-byte rates derived from the M0 run: "
          f"{size * per_byte_cycles:.2e} cycles and {size * per_byte_gas:.2e} PGU (projected), against "
          f"{assumed * per_byte_cycles:.2e} and {assumed * per_byte_gas:.2e} for the assumed size (model/m0_sp1.py)")

    print("== the largest values inside the forward pass, for every valid weights file and every input "
          "(SPEC-0003, section 9; derived)")
    print(f"   limits used (SPEC-0003, sections 3 and 5): n_embd <= {D_LIMIT:,d}, n_ctx <= {CTX_LIMIT:,d}, "
          f"d_mlp <= {F_LIMIT:,d}, ln_eps <= 2^31 - 1; the shifts K, SCORE_K and EMB_K <= {K_LIMIT}; an int8 "
          f"within {I8_MAG}, an int32 within {power(I32_MAG)}; EMB_M and EMB_C within 2^24 - 1; an EXP entry "
          f"within {power(EXP_TOP)}; a residual value within RES_MAX = 2^24 - 1")
    print("   'plus rounding': with the term 2^(s-1) that rshr adds before it divides")
    if not products_fit_every_header():
        sys.exit("a product bound of section 7 does not fit int32 for some valid header")
    print(f"   the bounds of the seven products are within 2^31 - 1 for every valid header (n_embd and d_head "
          f"up to {D_LIMIT:,d}, d_mlp up to {F_LIMIT:,d}): yes")
    print(f"   {'section':<9} {'value':<50} {'largest magnitude':>26}   {'that is':<11}  because")
    rows = magnitudes()
    for where, what, bound, why in rows:
        if bound > I64_MAX:
            sys.exit(f"{where}, {what}: {bound} does not fit a signed 64-bit integer")
        print(f"   {where:<9} {what:<50} {bound:>26,d}   {power(bound):<11}  {why}")
    print(f"   every one of the {len(rows)} is below 2^63, so it fits a signed 64-bit integer: yes")


if __name__ == "__main__":
    main()
