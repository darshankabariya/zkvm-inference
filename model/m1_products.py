#!/usr/bin/env python3
"""The matrix products and the weights file of the integer GPT-2 (specs/SPEC-0003), for GPT-2 124M.

Run: python3 -I model/m1_products.py

Everything printed here is derived: arithmetic on the configuration of GPT-2 124M and on the constants
and formulas of SPEC-0003 (sections 3, 5.2 and 7). Nothing is measured by this script. It prints

- the bound of every matrix product, which must fit int32;
- how many results the products of one request have, which is the number of values a prover hands to
  the guest in design 2, next to the count model/designs.py used before the scheme existed;
- the length of the weights file from its layout, next to the size the estimates assumed, and what the
  difference does to the M0 projection for hashing the weights (model/m0_sp1.py).

The measured counterparts (the length of the file the converter wrote, the digests, the fidelity
figures) are in research/runs/M1-exit-test.md.
"""

import contextlib
import importlib.util
import io
import os
import re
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

    designs_count = (12 * 1024 * (2304 + 768 + 3072 + 768) + 512 * 50257
                     + 12 * 12 * (1024 * 1025 // 2) + 12 * 1024 * 12 * 64)    # the formula in model/designs.py
    print(f"   the count in model/designs.py: {designs_count:,d}; the same: {'yes' if designs_count == total else 'NO'}")
    integer_macs = (L * t * (3 * D * D + D * D + F * D + D * F) + 2 * L * H * d_head * pairs + REPLY * D * VOCAB)
    print(f"   multiply-accumulates if every product is computed instead: {integer_macs:.3e}")

    n32 = N_EXP + N_GELU + N_CTX * D + L * (14 * D + 2 * F + 2 * H + 4) + 3 * D + 2 * VOCAB + 2
    n8 = L * (4 * D * D + 2 * D * F) + VOCAB * D
    size = 64 + 4 * n32 + n8
    print("== the weights file (SPEC-0003, section 5.2), from its layout (derived)")
    print(f"   header 64 bytes + int32 arrays {4 * n32:,d} bytes + int8 matrices {n8:,d} bytes = {size:,d} bytes "
          f"= {size / 1e6:.1f} MB")
    assumed = load("designs").gpt2()["params"]
    print(f"   the estimates assumed {assumed:,d} bytes = {assumed / 1e6:.1f} MB (one byte per parameter of the "
          f"matrices and the position table); the file is {100.0 * (size / assumed - 1):+.1f} %")

    # The M0 projection for hashing the weights in the guest scales with the number of bytes.
    m0 = load("m0_sp1")
    captured = io.StringIO()
    argv, sys.argv = sys.argv, [sys.argv[0]]
    try:
        with contextlib.redirect_stdout(captured):
            m0.main()
    finally:
        sys.argv = argv
    found = re.search(r"GPT-2 weights, int8: .*? -> ([0-9.e+]+) cycles, ([0-9.e+]+) PGU", captured.getvalue())
    if not found:
        sys.exit("model/m0_sp1.py no longer prints the line for the GPT-2 weights")
    cycles, gas = (float(v) for v in found.groups())
    print(f"   hashing it with SHA-256 in the guest, at the per-byte rates derived from the M0 run: "
          f"{cycles * size / assumed:.2e} cycles and {gas * size / assumed:.2e} PGU (projected), against "
          f"{cycles:.2e} and {gas:.2e} for the assumed size (model/m0_sp1.py)")


if __name__ == "__main__":
    main()
