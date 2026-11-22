"""Test vectors for the primitives of SPEC-0003, computed with plain Python integers (refint.py).

Run:  python -I -m intgpt2.vectors --out tests/vectors          (writes the files)
      python -I -m intgpt2.vectors --out tests/vectors --check  (fails if the tracked files differ)

Each file is text. Lines starting with '#' are comments; the first comment of a file gives its layout.
The NumPy reference (test_primitives.py) and the Rust crate (crates/model/tests/vectors.rs) are both
tested against these files, so the three agree on every primitive, edge cases included.
"""

import argparse
import hashlib
import math
import os
import random
import struct
import sys

from . import forward as F
from . import refint, tables


def signed(rng, bits):
    """Uniform in [-2^bits, 2^bits - 1]."""
    return rng.getrandbits(bits + 1) - (1 << bits)


def scalar_lines(rng):
    out = ["# rshr x s r: r = x if s = 0, else floor((x + 2^(s-1)) / 2^s)",
           "# isqrt v r: r = floor(sqrt(v))",
           "# bitlen v r: r = number of bits of v (0 for 0)"]
    cases = [(0, 0), (1, 1), (-1, 1), (3, 1), (-3, 1), (5, 2), (-5, 2), (6, 2), (-6, 2), (7, 3), (-7, 3),
             ((1 << 61) - 1, 62), (-(1 << 61), 62), ((1 << 62) - 1, 1), (-(1 << 62), 1), (1 << 40, 41), (-(1 << 40), 41)]
    cases += [(signed(rng, rng.randrange(1, 62)), rng.randrange(0, 63)) for _ in range(200)]
    out += [f"rshr {x} {s} {refint.rshr(x, s)}" for x, s in cases]
    roots = [0, 1, 2, 3, 4, 15, 16, 17, (1 << 31) - 1, 1 << 31, (1 << 31) + 1, 3037000499]
    values = sorted({v for r in roots for v in (r * r - 1, r * r, r * r + 1) if 0 <= v < 1 << 63}
                    | {(1 << 62) - 1, 1 << 62, (1 << 63) - 1}
                    | {rng.getrandbits(rng.randrange(1, 64)) for _ in range(200)})
    out += [f"isqrt {v} {math.isqrt(v)}" for v in values]
    values = sorted({0, 1, 2, 3, 4, (1 << 62) - 1, 1 << 62, (1 << 63) - 1}
                    | {rng.getrandbits(rng.randrange(1, 64)) for _ in range(60)})
    out += [f"bitlen {v} {v.bit_length()}" for v in values]
    return out


def layernorm_lines(rng):
    out = ["# Five lines per case: 'ln n eps', then x (n residual values), g, b, and the result o.",
           "# o = LayerNorm of SPEC-0003, section 4.3, in units of 2^-20."]

    def case(x, g, b, eps):
        o = refint.layer_norm(x, g, b, eps)
        row = lambda v: " ".join(str(e) for e in v)
        out.extend([f"ln {len(x)} {eps}", "x " + row(x), "g " + row(g), "b " + row(b), "o " + row(o)])

    R = F.RES_MAX
    gains = lambda n, bits: [signed(rng, bits) for _ in range(n)]
    wide = lambda n: [signed(rng, 24) % (R + 1) * (1 if rng.getrandbits(1) else -1) for _ in range(n)]
    for n in (1, 2, 5, 16, 64):
        case([signed(rng, 12) for _ in range(n)], gains(n, 15), gains(n, 20), 10)       # ordinary
        case([signed(rng, 2) for _ in range(n)], gains(n, 15), gains(n, 20), 10)        # tiny variance
        case([1234] * n, gains(n, 15), gains(n, 20), 10)                                # zero variance
        case([R if j % 2 else -R for j in range(n)], gains(n, 31), gains(n, 31), 1)     # largest variance
        case([R] + [0] * (n - 1), gains(n, 15), gains(n, 20), (1 << 31) - 1)            # one outlier, largest eps
        case([-R] * n, gains(n, 31), gains(n, 31), 1)                                   # at the clamp
        case(wide(n), gains(n, 31), gains(n, 31), rng.randrange(1, 1 << 31))            # everything wide
    n = 768                                                                             # GPT-2's width
    case([signed(rng, 12) for _ in range(n)], gains(n, 15), gains(n, 20), 10)
    case(wide(n), gains(n, 31), gains(n, 31), rng.randrange(1, 1 << 31))
    n = 4096                                                                            # the widest model allowed
    case([R if j % 2 else -R for j in range(n)], gains(n, 31), gains(n, 31), 1)
    return out


def quantise_lines(rng):
    out = ["# Three lines per case: 'q bits s', then o (the values), then a (the activations).",
           "# (a, s) = Quantise of SPEC-0003, section 4.4."]

    def case(o, bits):
        a, s = refint.quantise(o, bits)
        out.extend([f"q {bits} {s}", "o " + " ".join(map(str, o)), "a " + " ".join(map(str, a))])

    for bits in (12, 14):
        case([0] * 4, bits)
        case([1, -1, 0, (1 << bits) - 1], bits)                       # no shift
        case([1 << bits, -(1 << bits), 3, -3], bits)                  # shift 1; halves round up
        case([(1 << (bits + 5)) - 1, -((1 << (bits + 5)) - 1), 17, -17], bits)   # rounds to 2^bits: clamped
        case([(1 << 50), -(1 << 50) + 12345, 1 << 40, -(1 << 44)], bits)         # the shift cap of 30
        case([-(1 << 62), (1 << 62) - 1, 0, 1], bits)
        for _ in range(12):
            w = rng.randrange(1, 46)
            case([signed(rng, w) for _ in range(rng.randrange(1, 40))], bits)
    return out


def requant_lines(rng):
    out = ["# requant y m k s r: r = rshr(y * m, k - s), SPEC-0003, section 4.5.",
           "# y and m are int32, 1 <= k - s <= 62."]
    lo, hi = F.I32_MIN, F.I32_MAX
    cases = [(hi, hi, 31, 30), (hi, lo, 31, 30), (-hi, lo, 62, 0), (-hi, hi, 62, 0), (hi, lo, 62, 0),
             (1, 1, 31, 30), (-1, 1, 31, 30), (3, 1, 32, 30), (-3, 1, 32, 30), (0, lo, 40, 7)]
    for _ in range(300):
        k = rng.randrange(31, 63)
        cases.append((signed(rng, rng.randrange(1, 32)) if rng.getrandbits(3) else rng.choice((hi, -hi)),
                      signed(rng, rng.randrange(1, 32)), k, rng.randrange(0, 31)))
    for y, m, k, s in cases:
        y = max(-hi, min(hi, y))
        m = max(lo, min(hi, m))
        out.append(f"requant {y} {m} {k} {s} {refint.rshr(y * m, k - s)}")
    return out


def gelu_lines(rng, table):
    out = ["# gelu g r: r = GELU of SPEC-0003, section 4.7, with the table of the weights file synth-a.bin",
           f"# (the real table, {len(table)} entries). g in units of 2^-10, r in units of 2^-16."]
    half = len(table) // 2
    gs = [-F.GELU_IN_MAX, -half - 1, -half, -half + 1, -1025, -1024, -1, 0, 1, 1024, 3000, half - 1, half,
          half + 1, F.GELU_IN_MAX]
    gs += [signed(rng, 14) for _ in range(150)] + [signed(rng, 24) for _ in range(30)]
    return out + [f"gelu {g} {refint.gelu(g, table)}" for g in gs]


def softmax_row(z, exp):
    """One row of attention weights from its logits (SPEC-0003, section 4.6, steps 3 to 6)."""
    zmax = max(z)
    e = [exp[zmax - zj] if zmax - zj < len(exp) else 0 for zj in z]
    inv = (1 << 62) // sum(e)
    return [(ej * inv) >> (62 - F.P_BITS) for ej in e]


def softmax_lines(rng, exp):
    out = ["# Two lines per case: z (attention logits of one row, units of 2^-10), then p (the weights,",
           f"# units of 2^-16). With the exp table of synth-a.bin (the real table, {len(exp)} entries)."]

    def case(z):
        out.extend(["z " + " ".join(map(str, z)), "p " + " ".join(map(str, softmax_row(z, exp)))])

    case([0])
    case([5, 5])
    case([-(1 << 61), 1 << 61])
    case([0, -len(exp) + 1, -len(exp), -len(exp) - 1])
    case([1000] * 1024)
    case([j for j in range(1024)])
    for _ in range(25):
        w = rng.randrange(1, 20)
        case([signed(rng, w) for _ in range(rng.randrange(1, 50))])
    return out


def argmax_lines(rng):
    out = ["# argmax i v...: i = the smallest index holding the largest value (SPEC-0003, section 4.10)."]
    cases = [[7], [1, 1], [1, 2, 2], [-5, -5, -9], [F.I32_MAX, F.I32_MAX], [F.I32_MIN, F.I32_MIN, F.I32_MIN],
             [0, 3, 3, 1, 3]]
    for _ in range(20):
        n = rng.randrange(1, 30)
        cases.append([rng.randrange(-4, 5) for _ in range(n)])
    return out + [f"argmax {max(range(len(c)), key=lambda i: (c[i], -i))} " + " ".join(map(str, c)) for c in cases]


def table_lines(exp, gelu):
    sha = lambda t: hashlib.sha256(b"".join(struct.pack("<i", v) for v in t)).hexdigest()
    out = ["# The two tables of the weights file (SPEC-0003, section 5.2): entries at chosen indices, and",
           "# the SHA-256 of each table as little-endian int32. 'exp u value', 'gelu i value'.",
           f"exp_entries {len(exp)}", f"gelu_entries {len(gelu)}",
           f"exp_sha256 {sha(exp)}", f"gelu_sha256 {sha(gelu)}"]
    out += [f"exp {u} {exp[u]}" for u in (0, 1, 2, 512, 1023, 1024, 1025, 2048, 10240, 20480, 21000, len(exp) - 1)]
    half = len(gelu) // 2
    out += [f"gelu {i} {gelu[i]}" for i in (0, 1, half - 3072, half - 1024, half - 770, half - 1, half,
                                             half + 1, half + 512, half + 1024, half + 4096, len(gelu) - 1)]
    return out


def build(out_dir):
    rng = random.Random(20261121)
    exp, gelu = tables.exp_table(), tables.gelu_table()
    files = {
        "scalar.txt": scalar_lines(rng),
        "layernorm.txt": layernorm_lines(rng),
        "quantise.txt": quantise_lines(rng),
        "requant.txt": requant_lines(rng),
        "gelu.txt": gelu_lines(rng, gelu),
        "softmax.txt": softmax_lines(rng, exp),
        "argmax.txt": argmax_lines(rng),
        "tables.txt": table_lines(exp, gelu),
    }
    for name, lines in files.items():
        with open(os.path.join(out_dir, name), "w", encoding="ascii") as f:
            f.write("# Test vectors for SPEC-0003. Made by convert/intgpt2/vectors.py with plain Python integers.\n")
            f.write("\n".join(lines) + "\n")
    return files


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", required=True)
    ap.add_argument("--check", action="store_true", help="write to a temporary folder and compare")
    args = ap.parse_args()
    if not args.check:
        os.makedirs(args.out, exist_ok=True)
        for name, lines in build(args.out).items():
            print(f"{name}: {sum(1 for l in lines if not l.startswith('#'))} lines")
        return
    import tempfile
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        for name in build(tmp):
            with open(os.path.join(tmp, name), "rb") as f1, open(os.path.join(args.out, name), "rb") as f2:
                same = f1.read() == f2.read()
            print(f"{name}: {'same as tracked' if same else 'DIFFERS from the tracked file'}")
            bad += not same
    if bad:
        sys.exit(f"{bad} vector files differ from what vectors.py writes now")


if __name__ == "__main__":
    main()
