"""The NumPy primitives against the tracked test vectors, and a few properties checked exactly."""

import hashlib
import math
import random
import unittest
from fractions import Fraction

import numpy as np

from common import FIXTURES, ints, vector_lines
from intgpt2 import forward as F
from intgpt2 import refint, tables, weights


class Vectors(unittest.TestCase):
    def test_scalar(self):
        seen = set()
        for op, *rest in vector_lines("scalar.txt"):
            v = ints(rest)
            if op == "rshr":
                self.assertEqual(int(F.rshr(np.int64(v[0]), v[1])), v[2])
            elif op == "isqrt":
                self.assertEqual(int(F.isqrt(np.array([v[0]]))[0]), v[1])
            else:
                self.assertEqual(int(F.bitlen(np.array([v[0]]))[0]), v[1])
            seen.add(op)
        self.assertEqual(seen, {"rshr", "isqrt", "bitlen"})

    def test_layernorm(self):
        lines = vector_lines("layernorm.txt")
        self.assertEqual(len(lines) % 5, 0)
        for i in range(0, len(lines), 5):
            head, x, g, b, o = lines[i:i + 5]
            arr = lambda row: np.array(ints(row[1:]), dtype=np.int64)
            got = F.layer_norm(arr(x)[None, :], arr(g), arr(b), int(head[2]))
            self.assertEqual(got[0].tolist(), ints(o[1:]))

    def test_quantise(self):
        lines = vector_lines("quantise.txt")
        for i in range(0, len(lines), 3):
            head, o, a = lines[i:i + 3]
            got_a, got_s = F.quantise(np.array(ints(o[1:]), dtype=np.int64)[None, :], int(head[1]))
            self.assertEqual((got_a[0].tolist(), int(got_s[0])), (ints(a[1:]), int(head[2])))

    def test_requant(self):
        for _, *rest in vector_lines("requant.txt"):
            y, m, k, s, r = ints(rest)
            got = F.requant(np.array([[y]], dtype=np.int32), np.array([m], dtype=np.int64), k, np.array([s]))
            self.assertEqual(int(got[0, 0]), r)

    def test_gelu_softmax_and_tables(self):
        cfg, arrays = weights.read(FIXTURES + "/synth-a.bin")
        for _, g, r in vector_lines("gelu.txt"):
            self.assertEqual(int(F.gelu(np.array([int(g)]), arrays["gelu"])[0]), int(r))
        lines = vector_lines("softmax.txt")
        for i in range(0, len(lines), 2):
            z = np.array(ints(lines[i][1:]), dtype=np.int64)
            seen = np.ones((1, len(z)), dtype=bool)
            p = F.attention_weights(z[None, :], seen, arrays["exp"])
            self.assertEqual(p[0].tolist(), ints(lines[i + 1][1:]))
            self.assertLessEqual(int(p.sum()), 1 << F.P_BITS)
        sha = lambda a: hashlib.sha256(a.astype("<i4").tobytes()).hexdigest()
        for words in vector_lines("tables.txt"):
            if words[0] in ("exp", "gelu"):
                self.assertEqual(int(arrays[words[0]][int(words[1])]), int(words[2]))
            elif words[0].endswith("_entries"):
                self.assertEqual(len(arrays[words[0].split("_")[0]]), int(words[1]))
            else:
                self.assertEqual(sha(arrays[words[0].split("_")[0]]), words[1])

    def test_argmax(self):
        for _, index, *values in vector_lines("argmax.txt"):
            self.assertEqual(int(F.argmax_lowest(np.array(ints(values)))), int(index))


class Properties(unittest.TestCase):
    """The plain-integer oracle that wrote the vectors, against exact arithmetic."""

    def test_rshr_is_round_half_up(self):
        rng = random.Random(1)
        for _ in range(2000):
            x, s = rng.randrange(-1 << 61, 1 << 61), rng.randrange(0, 63)
            self.assertEqual(refint.rshr(x, s), math.floor(Fraction(x, 1 << s) + Fraction(1, 2)) if s else x)

    def test_layernorm_is_close_to_the_real_one(self):
        rng = random.Random(2)
        for n in (8, 64, 768):
            x = [rng.randrange(-40000, 40000) for _ in range(n)]
            g = [rng.randrange(-3 << 14, 3 << 14) for _ in range(n)]
            b = [rng.randrange(-1 << 20, 1 << 20) for _ in range(n)]
            o = refint.layer_norm(x, g, b, 10)
            mean = sum(x) / n
            var = sum((v - mean) ** 2 for v in x) / n + 10
            for j in range(n):
                exact = (x[j] - mean) / math.sqrt(var) * g[j] / 2 ** 14 + b[j] / 2 ** 20
                self.assertLess(abs(o[j] / 2 ** 20 - exact), 2e-3 * (1 + abs(exact)))

    def test_tables_against_floating_point(self):
        exp, gelu = tables.exp_table(), tables.gelu_table()
        self.assertEqual(exp[0], 1 << 30)
        self.assertEqual(exp[-1], 0)
        self.assertTrue(all(a >= b for a, b in zip(exp, exp[1:])))
        for u in range(0, len(exp), 97):
            self.assertLessEqual(abs(exp[u] - 2 ** 30 * math.exp(-u / 1024)), 1)
        half = len(gelu) // 2
        for i in range(0, len(gelu), 53):
            x = (i - half) / 1024
            ref = 0.5 * x * (1 + math.tanh(math.sqrt(2 / math.pi) * (x + 0.044715 * x ** 3)))
            self.assertLessEqual(abs(gelu[i] - 65536 * ref), 1)
        # the table meets the two rules that replace it outside its range
        self.assertEqual(gelu[0], 0)
        self.assertLessEqual(abs(gelu[-1] - ((half - 1) << 6)), 64)

    def test_bounds_of_the_products(self):
        for n in (1, 16, 768, 3072, 4096, 16384):
            self.assertLessEqual(n * 128 * ((1 << F.act_bits(n)) - 1), F.I32_MAX)
        for dh in (1, 8, 64, 128, 4096):
            self.assertLessEqual(dh * ((1 << F.qk_bits(dh)) - 1) ** 2, F.I32_MAX)
        self.assertLessEqual((1 << F.P_BITS) * F.V_MAX, F.I32_MAX)
        self.assertEqual((F.act_bits(768), F.act_bits(3072), F.qk_bits(64)), (14, 12, 12))


if __name__ == "__main__":
    unittest.main()
