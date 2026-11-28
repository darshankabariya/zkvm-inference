"""Test vectors for the check of the matrix products (SPEC-0002), computed with plain Python integers
and hashlib (checkref.py), and the digests of the hints of the synthetic models.

Run:  python -I -m intgpt2.checkvec --out tests          (writes the files)
      python -I -m intgpt2.checkvec --out tests --check  (fails if the tracked files differ)

It writes tests/vectors/check.txt, which crates/check is tested against, and for every synthetic
model tests/fixtures/NAME.hints.txt: for each request of the guest's tests the number of hints, their
SHA-256, the seed of the challenges and the digest of the hints, from the NumPy forward pass.
crates/host must write the same hints. The digest is SP1's Poseidon2 since milestone M7 and is read
from tests/vectors/digests.txt, which crates/sp1 writes (`intgpt2-sp1 digests`): this generator, like
checkref.py, does not compute Poseidon2. Lines starting with '#' are comments; the comments of each
file give its layout.
"""

import argparse
import os
import random
import sys

from . import arch
from . import checkref as C
from .tokens import read_token_file

I32_MIN, I32_MAX = -(1 << 31), (1 << 31) - 1
I128_MIN, I128_MAX = -(1 << 127), (1 << 127) - 1
# The synthetic models of the integer GPT-2, and since milestone M10 those of the integer Gemma 3.
SYNTH = ("synth-a", "synth-b", "synth-c", "gemma3-synth-a", "gemma3-synth-b", "gemma3-synth-c")
GREEDY_PROMPT = 4                  # as in synth.py: a request is the first four tokens and the greedy reply


def row(values):
    return " ".join(str(int(v)) for v in values)


def pairs(values):
    return " ".join(f"{a} {b}" for a, b in values)


def reduce_lines(rng):
    p = C.P
    out = ["# reduce x r: r = x mod p for p = 2^61 - 1, with 0 <= r < p; x is any signed 128-bit integer"]
    cases = [0, 1, -1, p - 1, p, p + 1, -p, -p - 1, -p + 1, 2 * p, 1 << 61, 1 << 122, -(1 << 122),
             (1 << 122) - 1, I128_MAX, I128_MIN, I128_MIN + 1, (1 << 64) - 1, -(1 << 64), p * p, -p * p,
             32 * (1 << 122) - 1]
    cases += [rng.getrandbits(rng.randrange(1, 128)) * rng.choice((1, -1)) for _ in range(300)]
    cases += [k * p + d for k in (1, -1, 1 << 60, -(1 << 60)) for d in (-2, -1, 0, 1, 2)]
    return out + [f"reduce {x} {C.reduce(x)}" for x in cases]


def seed_cases(rng):
    """(commitment, semantics, prompt, reply, digest of the hints)."""
    blob = lambda: bytes(rng.getrandbits(8) for _ in range(32))
    cases = [(bytes(32), b"", [0], [0], bytes(32)),
             (bytes(range(32)), b"intgpt2-v1", [464, 26450, 1364], [50256, 0], bytes(range(32, 64)))]
    for _ in range(4):
        cases.append((blob(), b"intgpt2-v1", [rng.randrange(50257) for _ in range(rng.randrange(1, 40))],
                      [rng.randrange(50257) for _ in range(rng.randrange(1, 40))], blob()))
    return cases


def seed_lines(cases):
    out = ["# seed C S P R D seed: the seed of SPEC-0002, section 6. C: model commitment, 64 hex digits;",
           "#   S: semantics identifier as hex ('-' if empty); P and R: prompt and reply token ids, separated",
           "#   by commas; D: the digest of the hints, 32 bytes as 64 hex digits; seed: 64 hex digits"]
    ids = lambda t: ",".join(str(v) for v in t)
    for c, s, p, r, d in cases:
        out.append(f"seed {c.hex()} {s.hex() or '-'} {ids(p)} {ids(r)} {d.hex()} {C.seed(c, s, p, r, d).hex()}")
    return out


def batch_seed_lines(rng):
    """The seed of a batch of several requests (milestone M12)."""
    blob = lambda: bytes(rng.getrandbits(8) for _ in range(32))
    ids = lambda t: ",".join(str(v) for v in t)
    tokens = lambda: [rng.randrange(50257) for _ in range(rng.randrange(1, 12))]
    out = ["# batchseed C S D N P1 R1 ... PN RN seed: the seed of a batch of N requests (SPEC-0002, section 6).",
           "#   C, S and D as for 'seed'; then N and, for each request in order, its prompt and its reply"]
    cases = [(bytes(range(32)), b"intgpt2-v1", bytes(range(32, 64)), [([464, 26450, 1364], [50256, 0])]),
             (bytes(range(32)), b"intgpt2-v1", bytes(range(32, 64)), [([464], [26450]), ([1364], [50256, 0])]),
             (bytes(range(32)), b"intgpt2-v1", bytes(range(32, 64)), [([1364], [50256, 0]), ([464], [26450])])]
    for n in (2, 3, 8):
        cases.append((blob(), b"intgemma3-v1", blob(), [(tokens(), tokens()) for _ in range(n)]))
    for c, s, d, requests in cases:
        words = " ".join(f"{ids(p)} {ids(r)}" for p, r in requests)
        out.append(f"batchseed {c.hex()} {s.hex()} {d.hex()} {len(requests)} {words} "
                   f"{C.seed_batch(c, s, requests, d).hex()}")
    return out


def challenge_lines(rng, seeds):
    out = ["# challenge seed kind block head copy e value: entry e of copy `copy` of the challenge vector with",
           "#   the label (kind, block, head), SPEC-0002, section 6"]
    labels = [(1, 0, 0), (2, 0, 0), (2, 11, 11), (3, 5, 7), (4, 63, 0), (5, 1, 0), (6, 2, 0), (7, 0, 0)]
    for s in seeds:
        for kind, block, head in labels:
            for copy in (0, 1):
                for e in (0, 1, 2, 3, 4, 7, 8, 1023, 50256, rng.randrange(1 << 24)):
                    out.append(f"challenge {s.hex()} {kind} {block} {head} {copy} {e} "
                               f"{C.challenge(s, kind, block, head, copy, e)}")
    return out


def dot_lines(rng):
    out = ["# Three lines per case: 'dot n', then 'a' with n int32 values and 'r' with n pairs of field elements,",
           "#   then 'sum' with the pair sum_i a[i] * r[i][c], reduced. The kernel of every check."]

    def case(a, r):
        out.extend([f"dot {len(a)}", "a " + row(a), "r " + pairs(r), "sum " + pairs([tuple(C.reduce(s) for s in C.dot(a, r))])])

    field = lambda: rng.randrange(C.P)
    for n in (1, 2, 3, 7, 64, 257):
        case([rng.randrange(I32_MIN, I32_MAX + 1) for _ in range(n)], [(field(), field()) for _ in range(n)])
        case([rng.randrange(-16383, 16384) for _ in range(n)], [(field(), field()) for _ in range(n)])
    for extreme in (I32_MIN, I32_MAX):                  # the largest magnitudes: nothing may overflow
        case([extreme] * 300, [(C.P - 1, C.P - 1)] * 300)
    return out


def linear_lines(rng, seed_):
    out = ["# The check of a product with a weight matrix (SPEC-0002, section 4.1). Six lines per case:",
           "#   'linear seed kind block rows n t', 'w' (rows x n int8, row after row), 'x' (t x n), 'y' (t x rows,",
           "#   the product), 'v' (n pairs: the pass over the matrix), 'a' (t pairs: sum_i y[t][i] * r[i], reduced,",
           "#   which equals sum_j x[t][j] * v[j])."]
    for kind, block, rows, n, t, wide in ((1, 0, 6, 2, 3, False), (5, 3, 8, 5, 2, False), (7, 0, 9, 4, 4, True),
                                          (6, 1, 3, 16, 2, True), (4, 2, 1, 1, 1, True)):
        w = [[rng.choice((-128, 127)) if wide and rng.random() < 0.3 else rng.randrange(-128, 128)
              for _ in range(n)] for _ in range(rows)]
        amax = 16383 if not wide else min(16383, I32_MAX // (128 * n))
        x = [[rng.choice((-amax, amax)) if wide else rng.randrange(-amax, amax + 1) for _ in range(n)] for _ in range(t)]
        y = [[sum(x[k][j] * w[i][j] for j in range(n)) for i in range(rows)] for k in range(t)]
        assert all(I32_MIN <= e <= I32_MAX for r_ in y for e in r_)
        r = C.challenges(seed_, kind, block, 0, rows)
        v = C.weight_pass(w, r)
        a = [tuple(C.reduce(s) for s in C.dot(y[k], r)) for k in range(t)]
        assert all(C.same(C.dot(y[k], r), C.dot(x[k], v)) for k in range(t))
        out += [f"linear {seed_.hex()} {kind} {block} {rows} {n} {t}", "w " + row(e for r_ in w for e in r_),
                "x " + row(e for r_ in x for e in r_), "y " + row(e for r_ in y for e in r_), "v " + pairs(v),
                "a " + pairs(a)]
    return out


def attention_lines(rng, seed_):
    out = ["# The two attention checks (SPEC-0002, sections 4.2 and 4.3), for one head and t positions.",
           "# scores, six lines: 'scores seed block head d t', 'q' and 'k' (t x d each), 's' (the scores of position",
           "#   i for j = 0..i, position after position), 'u' (d pairs: the running sum after the last position),",
           "#   'lhs' (t pairs: sum_{j<=i} s[i][j] * r[j], reduced).",
           "# mix, six lines: 'mix seed block head d t', 'p' (the weights of position i for j = 0..i, position",
           "#   after position), 'v' (t x d), 'o' (t x d, the product), 'z' (t pairs: v[j] . r, reduced), 'lhs'",
           "#   (t pairs: o[i] . r, reduced)."]
    for block, head, d, t in ((0, 0, 2, 3), (11, 11, 8, 6), (2, 1, 1, 1), (5, 3, 4, 9)):
        q = [[rng.randrange(-4095, 4096) for _ in range(d)] for _ in range(t)]
        k = [[rng.randrange(-4095, 4096) for _ in range(d)] for _ in range(t)]
        s = [[sum(a * b for a, b in zip(q[i], k[j])) for j in range(i + 1)] for i in range(t)]
        r = C.challenges(seed_, C.SCORES, block, head, t)
        u, lhs = [(0, 0)] * d, []
        for i in range(t):
            u = [tuple(C.reduce(u[c][e] + k[i][c] * r[i][e]) for e in (0, 1)) for c in range(d)]
            lhs.append(tuple(C.reduce(v) for v in C.dot(s[i], r)))
            assert C.same(C.dot(s[i], r), C.dot(q[i], u))
        out += [f"scores {seed_.hex()} {block} {head} {d} {t}", "q " + row(e for r_ in q for e in r_),
                "k " + row(e for r_ in k for e in r_), "s " + row(e for r_ in s for e in r_), "u " + pairs(u),
                "lhs " + pairs(lhs)]

        p = []
        for i in range(t):                              # weights of a row: not negative, summing to at most 2^16
            cuts = sorted(rng.randrange(0, (1 << 16) + 1) for _ in range(i + 1))
            p.append([b - a for a, b in zip([0] + cuts, cuts)])
        v = [[rng.randrange(-16383, 16384) for _ in range(d)] for _ in range(t)]
        o = [[sum(p[i][j] * v[j][c] for j in range(i + 1)) for c in range(d)] for i in range(t)]
        r = C.challenges(seed_, C.MIX, block, head, d)
        z = [tuple(C.reduce(e) for e in C.dot(v[j], r)) for j in range(t)]
        lhs = [tuple(C.reduce(e) for e in C.dot(o[i], r)) for i in range(t)]
        assert all(C.same(C.dot(o[i], r), C.dot(p[i], z)) for i in range(t))
        out += [f"mix {seed_.hex()} {block} {head} {d} {t}", "p " + row(e for r_ in p for e in r_),
                "v " + row(e for r_ in v for e in r_), "o " + row(e for r_ in o for e in r_), "z " + pairs(z),
                "lhs " + pairs(lhs)]
    return out


def vector_lines():
    rng = random.Random(20261122)
    cases = seed_cases(rng)
    seeds = [C.seed(*c) for c in cases[:3]]
    head = ["# Test vectors for crates/check, written by convert/intgpt2/checkvec.py with plain Python integers.",
            "# The field is p = 2^61 - 1. A pair is the two entries of the two challenge vectors of one check."]
    return (head + reduce_lines(rng) + seed_lines(cases) + challenge_lines(rng, seeds) + dot_lines(rng)
            + linear_lines(rng, seeds[1]) + attention_lines(rng, seeds[2]) + batch_seed_lines(rng))


def requests(fixtures, name):
    """The requests of the guest's tests on a synthetic model: for every sequence its first four
    tokens (or all of it, if shorter) and the recorded greedy reply. (identifier, prompt, reply)."""
    sequences = dict(read_token_file(os.path.join(fixtures, name + ".tokens.txt")))
    out = []
    with open(os.path.join(fixtures, name + ".greedy.txt"), encoding="ascii") as f:
        for line in f:
            words = line.split()
            if words and words[0] == "greedy":
                out.append((words[1], sequences[words[1]][:GREEDY_PROMPT], [int(w) for w in words[2:]]))
    return out


def hints_lines(fixtures, name):
    path = os.path.join(fixtures, name + ".bin")
    a, _, _, model = arch.load(path)                 # a file of SPEC-0003 or of SPEC-0004
    commitment = bytes.fromhex(a.weights.commitment(path))
    out = [f"# The hints of the requests of {name}: for every sequence the request made of its first",
           "# four tokens and its recorded greedy reply (SPEC-0002, section 8). Made by",
           "# convert/intgpt2/checkvec.py with the NumPy forward pass.",
           "# hints ID values N sha256 H seed S digest D: N hinted values; H the SHA-256 of them as little-endian",
           "#   int32, a name for them; S the seed of the challenges for this request; D the digest of the hints",
           "#   (section 6), as tests/vectors/digests.txt records it, which S is derived from"]
    for ident, prompt, reply in requests(fixtures, name):
        hints, _ = C.witness(model, prompt, reply)
        digest = C.hints_digest(hints)
        s = C.seed(commitment, a.semantics_id.encode(), prompt, reply, digest)
        out.append(f"hints {ident} values {len(hints)} sha256 {C.hints_sha256(hints).hex()} seed {s.hex()} digest {digest.hex()}")
    return out


def build(tests_dir, out_dir):
    """Writes every file under out_dir, reading the synthetic models from tests_dir. Returns the
    relative paths written."""
    files = {os.path.join("vectors", "check.txt"): vector_lines()}
    for name in SYNTH:
        files[os.path.join("fixtures", name + ".hints.txt")] = hints_lines(os.path.join(tests_dir, "fixtures"), name)
    for rel, lines in files.items():
        os.makedirs(os.path.dirname(os.path.join(out_dir, rel)), exist_ok=True)
        with open(os.path.join(out_dir, rel), "w", encoding="ascii", newline="\n") as f:
            f.write("\n".join(lines) + "\n")
    return list(files)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--out", required=True, help="the folder tests/ of the repository")
    ap.add_argument("--check", action="store_true", help="compare with the tracked files instead of writing")
    args = ap.parse_args()
    if not args.check:
        for rel in build(args.out, args.out):
            print(f"wrote {os.path.join(args.out, rel)}")
        return
    import tempfile
    bad = 0
    with tempfile.TemporaryDirectory() as tmp:
        for rel in build(args.out, tmp):
            with open(os.path.join(tmp, rel), "rb") as f1, open(os.path.join(args.out, rel), "rb") as f2:
                same = f1.read() == f2.read()
            print(f"{rel}: {'same as tracked' if same else 'DIFFERS from the tracked file'}")
            bad += not same
    if bad:
        sys.exit(f"{bad} files differ from what checkvec.py writes now")


if __name__ == "__main__":
    main()
