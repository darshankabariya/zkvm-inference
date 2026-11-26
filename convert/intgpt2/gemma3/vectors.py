"""Test vectors for the primitives that SPEC-0004 adds to those of SPEC-0003, computed with plain
Python integers (refint.py).

Run:  python -I -m intgpt2.gemma3.vectors --out tests/vectors          (writes the files)
      python -I -m intgpt2.gemma3.vectors --out tests/vectors --check  (fails if the tracked files differ)

Each file is text. Lines starting with '#' are comments; the first comment of a file gives its layout.
The NumPy reference (convert/tests/test_gemma3.py) and the Rust crate (crates/model/tests/gemma3.rs) are
both tested against these files. The primitives that SPEC-0004 takes from SPEC-0003 have their vectors
there (`vectors` one folder up).
"""

import argparse
import hashlib
import os
import random
import struct
import sys

from . import forward as F
from . import refint, tables
from ..refint import clamp, gelu, rshr
from ..vectors import signed, softmax_row

PREFIX = "gemma3-"
QK_MAX = (1 << 12) - 1


def rmsnorm_lines(rng):
    out = ["# Four lines per case: 'rn n eps', then x (n values within 2^26 - 1), g (the gains), and the",
           "# result o. o = RMSNorm of SPEC-0004, section 4.3, in units of 2^-20."]

    def case(x, g, eps):
        o = refint.rms_norm(x, g, eps)
        row = lambda v: " ".join(str(e) for e in v)
        out.extend([f"rn {len(x)} {eps}", "x " + row(x), "g " + row(g), "o " + row(o)])

    R = F.RN_MAX
    gains = lambda n, bits: [signed(rng, bits) for _ in range(n)]
    wide = lambda n: [signed(rng, 26) % (R + 1) * (1 if rng.getrandbits(1) else -1) for _ in range(n)]
    for n in (1, 2, 5, 16, 64):
        case([signed(rng, 12) for _ in range(n)], gains(n, 17), 1)                  # ordinary
        case([signed(rng, 2) for _ in range(n)], gains(n, 17), 1)                   # tiny values
        case([0] * n, gains(n, 17), 1)                                              # all zero: eps alone
        case([1234] * n, gains(n, 17), 4295)                                        # all equal
        case([R if j % 2 else -R for j in range(n)], gains(n, 31), 1)               # largest mean square
        case([R] + [0] * (n - 1), gains(n, 17), (1 << 31) - 1)                      # one outlier, largest eps
        case([-R] * n, gains(n, 31), 1)                                             # at the bound
        case(wide(n), gains(n, 31), rng.randrange(1, 1 << 31))                      # everything wide
    for n in (256, 640):                                                            # Gemma 3 270M's head and width
        case([signed(rng, 14) for _ in range(n)], gains(n, 20), 1)
        case(wide(n), gains(n, 31), rng.randrange(1, 1 << 31))
    n = 2048                                                                        # the widest norm allowed
    case([R if j % 2 else -R for j in range(n)], gains(n, 31), 1)
    return out


def rotate_lines(rng):
    out = ["# Five lines per case: 'rot d_head shift max', then o (d_head outputs of a norm), cos and sin",
           "# (d_head / 2 table entries each, within 2^20), and r with",
           "# r[e] = clamp(rshr(Rot(o)[e], shift), -max, max): SPEC-0004, section 4.6 and step 4 of 4.7."]

    def case(o, cos, sin, shift, top):
        r = [clamp(rshr(e, shift), -top, top) for e in refint.rot(o, cos, sin)]
        row = lambda v: " ".join(str(e) for e in v)
        out.extend([f"rot {len(o)} {shift} {top}", "o " + row(o), "cos " + row(cos), "sin " + row(sin),
                    "r " + row(r)])

    one = 1 << F.ROT_FRAC
    table = lambda n: [rng.randrange(-one, one + 1) for _ in range(n)]
    big = (1 << 40) + (1 << 39)                    # about the largest output of a norm
    case([5 << 20, -3 << 20], [one], [0], 20, QK_MAX)                               # angle 0
    case([5 << 20, -3 << 20], [0], [one], 20, QK_MAX)                               # a quarter turn
    case([5 << 20, -3 << 20], [-one], [0], 20, QK_MAX)                              # half a turn
    case([big, big], [one], [-one], 62, 2047)                                       # largest sums, largest shift
    case([-big, big], [one], [one], 1, 2047)                                        # smallest shift: the clamp
    for dh in (2, 4, 8, 256):
        for _ in range(4):
            bits = rng.randrange(8, 41)
            case([signed(rng, bits) for _ in range(dh)], table(dh // 2), table(dh // 2),
                 rng.randrange(1, 63), rng.choice((2047, QK_MAX, 1)))
    return out


def window_lines(rng, exp):
    out = ["# Three lines per case: 'win lo', then z (the attention logits of positions 0..t, units of",
           "# 2^-10) and p (the weights, units of 2^-16): the weights of SPEC-0003 over positions lo..t,",
           "# and 0 before lo (SPEC-0004, step 5 of 4.7). With the exp table of gemma3-synth-a.bin, the",
           f"# real table of {len(exp)} entries."]

    def case(z, lo):
        p = [0] * lo + softmax_row(z[lo:], exp)
        out.extend([f"win {lo}", "z " + " ".join(map(str, z)), "p " + " ".join(map(str, p))])

    case([0], 0)
    case([7, 7, 7], 2)                      # only the position itself
    case([1 << 40, 0, 0, 0], 1)             # the largest logit lies before the window
    for _ in range(20):
        n = rng.randrange(1, 40)
        w = rng.randrange(1, 16)
        case([signed(rng, w) for _ in range(n)], rng.randrange(0, n))
    return out


def hidden_lines(rng, table):
    out = ["# hid g up r: r = rshr(Gelu(g) * up, 12), SPEC-0004, step 3 of 4.9, with g within 2^24 and up",
           f"# within 2^24 - 1, and the GELU table of gemma3-synth-a.bin (the real table, {len(table)} entries)."]
    half = len(table) // 2
    cases = [(F.GELU_IN_MAX, F.UP_MAX), (F.GELU_IN_MAX, -F.UP_MAX), (-F.GELU_IN_MAX, F.UP_MAX), (0, F.UP_MAX),
             (half, 1), (half - 1, -1), (-half, 4096), (1024, 4096), (-1024, 4096), (3000, 0)]
    cases += [(signed(rng, 14), signed(rng, rng.randrange(1, 24))) for _ in range(150)]
    cases += [(signed(rng, 24), clamp(signed(rng, 24), -F.UP_MAX, F.UP_MAX)) for _ in range(30)]
    return out + [f"hid {g} {up} {rshr(gelu(g, table) * up, 12)}" for g, up in cases]


def table_lines():
    sha = lambda rows: hashlib.sha256(b"".join(struct.pack("<i", v) for row in rows for v in row)).hexdigest()
    out = ["# The rotation tables of SPEC-0004, sections 4.6 and 8, for 1,024 positions and a head of 256,",
           "# with the two bases of Gemma 3 270M: 'rot_sha256 base cos|sin digest', the SHA-256 of a table",
           "# as little-endian int32, row after row; and entries, 'rot base position i cos sin'."]
    for theta in (1000000.0, 10000.0):
        cos, sin = tables.rot_tables(1024, 256, theta)
        base = int(theta)
        out += [f"rot_sha256 {base} cos {sha(cos)}", f"rot_sha256 {base} sin {sha(sin)}"]
        out += [f"rot {base} {t} {i} {cos[t][i]} {sin[t][i]}"
                for t, i in ((0, 0), (0, 127), (1, 0), (1, 1), (1, 127), (2, 0), (511, 64), (512, 3), (1023, 0),
                             (1023, 127))]
    return out


def build(out_dir):
    rng = random.Random(20261126)
    exp, gelu_table = tables.exp_table(), tables.gelu_table()
    files = {
        PREFIX + "rmsnorm.txt": rmsnorm_lines(rng),
        PREFIX + "rotate.txt": rotate_lines(rng),
        PREFIX + "window.txt": window_lines(rng, exp),
        PREFIX + "hidden.txt": hidden_lines(rng, gelu_table),
        PREFIX + "tables.txt": table_lines(),
    }
    for name, lines in files.items():
        with open(os.path.join(out_dir, name), "w", encoding="ascii") as f:
            f.write("# Test vectors for SPEC-0004. Made by convert/intgpt2/gemma3/vectors.py with plain Python "
                    "integers.\n")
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
