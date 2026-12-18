#!/usr/bin/env python3
"""Milestone M39: no sum of the card's int8 products overflows its 32 bits, at Llama 3.2 1B's and Llama 3.1 8B's sizes
and at the largest sizes the statement takes for Llama 3's form (derived).

The card makes the witness of Llama 3's form with int8 products (crates/tensor-card/include/card/lwitness.cuh): each
operand that is not int8 is cut into pieces of PIECE_BITS bits, the low ones from 0 to 2^PIECE_BITS - 1 and the last
signed (a = 2^7 hi + lo), each pair of pieces is one product whose sums are 32-bit integers (on a card cuBLAS's int8
product to int32; on the host a loop), and the pieces' sums are added with their shifts in 64 bits. A product's sum
over k terms, whole or in part, is within k times the largest size of one term; this script derives that bound for
every pair of pieces of every product a block and the head make, and the bound of the whole sum, which is the
product's output (a 32-bit integer: its class is I32), and fails if either reaches 2^31.

The products (SPEC-0005, section 4.7; crates/tensor/model-prove/src/ops):
  - with an int8 matrix (product 1, the queries, keys and values; 4, the projection; 5, the gate and the up; 6, the
    MLP's projection; the head): the activations of a Quantise of `act_bits(n)` bits for n inputs, in [-(2^b - 1),
    2^b - 1], two pieces; the matrix's entries in [-128, 127], as they are;
  - product 2, the scores: a rotated query and key, each in [-qk_max, qk_max] (qk_max = 2^qk_bits(dh) - 1), two pieces
    each, over d_head terms;
  - product 3, the mix: the weights, in [0, 2^P_BITS], three pieces, and the values, in [-V_MAX, V_MAX], two pieces,
    over the request's positions, at most 2^MAX_LOG_T. The weights of a row sum to at most 2^P_BITS (each is
    floor(e floor(2^62 / sum e) / 2^46), include/card/witness.cuh, `WeightEl`), so the whole sum is within
    2^P_BITS V_MAX.

The constants are read from crates/tensor/full/src/block.rs (ACT_BITS_MAX, QK_BITS_MAX, P_BITS, V_MAX, MAX_LOG_T) and
lwitness.cuh (PIECE_BITS, and the pieces each operation cuts); `act_bits` and `qk_bits` are block.rs's, written again
here and held to its text. The models' sizes are their descriptions' (descriptions/llama-3.2-1b.txt,
descriptions/llama-3.1-8b.txt). Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and
Llama 3.1 Community License Agreements; whoever runs scripts/m30-setup.sh is bound by them. This script reads no
weights.

Grades (README.md): every bound here is derived. It bounds the integers the card's products take; it says nothing
of a card's arithmetic, which tests/witness.rs and tests/engine.rs check on a card against the CPU's (a card's run
only). No security claim.

Run: python3 -I model/m39_int8.py
"""
import ast
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
BLOCK_RS = os.path.join(ROOT, "crates", "tensor", "full", "src", "block.rs")
LWITNESS = os.path.join(ROOT, "crates", "tensor-card", "include", "card", "lwitness.cuh")
DESCRIPTIONS = {"Llama 3.2 1B": "llama-3.2-1b.txt", "Llama 3.1 8B": "llama-3.1-8b.txt"}
I32 = 2**31            # a sum of 32 bits is below this in size
WEIGHT_MAX = 128       # an int8 entry's largest size


def fail(msg):
    sys.exit(f"model/m39_int8.py: {msg}")


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def value(expr):
    """An integer constant of Rust or C++ (digits, shifts, + and -, parentheses), evaluated."""
    def ev(n):
        if isinstance(n, ast.Expression):
            return ev(n.body)
        if isinstance(n, ast.Constant) and isinstance(n.value, int):
            return n.value
        if isinstance(n, ast.BinOp) and isinstance(n.op, (ast.LShift, ast.Sub, ast.Add)):
            a, b = ev(n.left), ev(n.right)
            return a << b if isinstance(n.op, ast.LShift) else a - b if isinstance(n.op, ast.Sub) else a + b
        fail(f"not an integer constant: {expr}")
    return ev(ast.parse(expr.strip(), mode="eval"))


def constants():
    text = read(BLOCK_RS)
    got = {}
    for name in ("ACT_BITS_MAX", "QK_BITS_MAX", "P_BITS", "V_MAX", "MAX_LOG_T"):
        m = re.findall(rf"^pub const {name}: u(?:32|64) = ([^;]+);$", text, re.M)
        if len(m) != 1:
            fail(f"block.rs: not one constant {name}")
        got[name] = value(m[0])
    # act_bits and qk_bits as block.rs writes them, held to its text.
    for want in (r"while b > 1 && \(n as i64\) \* 128 \* \(\(1i64 << b\) - 1\) > i32::MAX as i64",
                 r"while b > 1 && \(dh as i64\) \* \(\(1i64 << b\) - 1\) \* \(\(1i64 << b\) - 1\) > i32::MAX as i64"):
        if not re.search(want, text):
            fail(f"block.rs: act_bits or qk_bits is not the one this script writes again ({want})")
    cu = read(LWITNESS)
    m = re.findall(r"constexpr u32 PIECE_BITS = (\d+);", cu)
    if len(m) != 1:
        fail("lwitness.cuh: not one PIECE_BITS")
    got["PIECE_BITS"] = int(m[0])
    # The pieces each operation cuts its operands into: (the activations', the matrix's), the scores', the mix's.
    for op, want in (("wl_linear", r"products\(run, a\.pa, 2, a\.mat, 1,"), ("wl_scores", r"products\(run, a\.pa, 2, pb, 2,"),
                     ("wl_mix", r"products\(run, a\.pa, 3, pb, 2,")):
        body = cu.split(f"void {op}(", 1)
        if len(body) != 2 or not re.search(want, body[1].split("\n}\n", 1)[0]):
            fail(f"lwitness.cuh: {op} does not cut its operands as this script reads them ({want})")
    return got


def act_bits(n, c):
    b = c["ACT_BITS_MAX"]
    while b > 1 and n * 128 * ((1 << b) - 1) > I32 - 1:
        b -= 1
    return b


def qk_bits(dh, c):
    b = c["QK_BITS_MAX"]
    while b > 1 and dh * ((1 << b) - 1) ** 2 > I32 - 1:
        b -= 1
    return b


def pieces(lo, hi, n, c):
    """The pieces of a value in [lo, hi] cut in n: each piece's (smallest, largest). The low pieces are from 0 to
    2^PIECE_BITS - 1; the last is the value shifted right by PIECE_BITS (n - 1) bits, rounded down."""
    pb = c["PIECE_BITS"]
    top = pb * (n - 1)
    low = [(0, (1 << pb) - 1)] * (n - 1)
    last = (lo >> top, hi >> top)
    if last[0] < -128 or last[1] > 127:
        fail(f"a value in [{lo}, {hi}] cut in {n} pieces: its last piece {last} is not an int8")
    return low + [last]


def size(r):
    return max(abs(r[0]), abs(r[1]))


def products(s, c):
    """Each product of a block and of the head: (name, terms, A's range and pieces, B's range and pieces, the whole
    sum's bound)."""
    d, f, dh, h = s["width"], s["mlp-width"], s["head-size"], s["heads"]
    d_att = h * dh
    t_max = 1 << min(c["MAX_LOG_T"], s["context"].bit_length() - 1)
    w = (-128, 127)
    out = []
    for name, k in (("1, queries, keys, values", d), ("4, projection", d_att), ("5, gate and up", d),
                    ("6, MLP's projection", f), ("the head", d)):
        a = (1 << act_bits(k, c)) - 1
        out.append((name, k, (-a, a), 2, w, 1, k * a * WEIGHT_MAX))
    q = (1 << qk_bits(dh, c)) - 1
    out.append(("2, scores", dh, (-q, q), 2, (-q, q), 2, dh * q * q))
    v = c["V_MAX"]
    out.append(("3, mix", t_max, (0, 1 << c["P_BITS"]), 3, (-v, v), 2, (1 << c["P_BITS"]) * v))
    return out


def bound(s, c):
    """[(name, terms, the largest piece pair's sum's size, the whole sum's size, A's bits, B's bits)]"""
    rows = []
    for name, k, ra, na, rb, nb, whole in products(s, c):
        pa = pieces(ra[0], ra[1], na, c) if na > 1 else [ra]
        pbs = pieces(rb[0], rb[1], nb, c) if nb > 1 else [rb]
        part = max(k * size(x) * size(y) for x in pa for y in pbs)
        rows.append((name, k, part, whole, ra, na, rb, nb))
    return rows


def description(path):
    keys = {"layers", "width", "heads", "kv-heads", "head-size", "mlp-width", "vocab", "context"}
    got = {}
    for line in read(path).splitlines():
        parts = line.split()
        if len(parts) == 2 and parts[0] in keys:
            got[parts[0]] = int(parts[1])
    if set(got) != keys:
        fail(f"{path}: the description's sizes {sorted(keys - set(got))} are missing")
    return got


def models():
    out = [(name, description(os.path.join(ROOT, "descriptions", f))) for name, f in DESCRIPTIONS.items()]
    # The largest sizes the statement takes for Llama 3's form (crates/tensor/model/src/rotary.rs, `in_range`): width
    # 4,096, at most 64 heads and the heads' width at most 4,096 (64 heads of 64, and 2 of 2,048, the largest head and
    # the largest scores' sums), the MLP's width 16,384, a context of 2^30 - 1 cut to 2^MAX_LOG_T positions.
    for dh in (64, 2048):
        out.append((f"the statement's largest, heads of {dh}", {"layers": 1, "width": 4096, "heads": min(64, 4096 // dh), "kv-heads": 1,
                    "head-size": dh, "mlp-width": 16384, "vocab": 1 << 24, "context": (1 << 30) - 1}))
    return out


def main(argv):
    if len(argv) > 1:
        print(__doc__)
        return 2
    c = constants()
    print("== M39: the card's int8 products of Llama 3's form, their sums against 2^31 (derived)")
    print(f"PIECES of {c['PIECE_BITS']} bits; ACT_BITS_MAX {c['ACT_BITS_MAX']}, QK_BITS_MAX {c['QK_BITS_MAX']}, P_BITS {c['P_BITS']}, "
          f"V_MAX {c['V_MAX']}, positions at most 2^{c['MAX_LOG_T']} (block.rs)")
    worst = (0.0, "")
    for name, s in models():
        print(f"-- {name}: width {s['width']}, heads {s['heads']} of {s['head-size']}, key heads {s['kv-heads']}, "
              f"MLP {s['mlp-width']}")
        for prod, k, part, whole, ra, na, rb, nb in bound(s, c):
            for what, x in (("a pair of pieces", part), ("the whole sum", whole)):
                if x >= I32:
                    fail(f"{name}, product {prod}: {what} reaches {x:,}, not below 2^31")
                if x / I32 > worst[0]:
                    worst = (x / I32, f"{name}, product {prod}, {what}")
            print(f"BOUND {name} | product {prod} | {k:,} terms | A in [{ra[0]:,}, {ra[1]:,}] in {na} | "
                  f"B in [{rb[0]:,}, {rb[1]:,}] in {nb} | a pair's sum within {part:,} ({part / I32:.4f} of 2^31) | "
                  f"the whole within {whole:,} ({whole / I32:.4f})")
    print(f"WORST {worst[0]:.4f} of 2^31: {worst[1]}")
    print("Every sum of every pair of pieces and every whole sum is below 2^31 (derived).")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
