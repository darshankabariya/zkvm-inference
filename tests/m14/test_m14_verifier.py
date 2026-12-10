#!/usr/bin/env python3
"""Tests of model/m14_verifier.py: the two openings counted from SP1's parameters, the counts of a request,
the reading of a record of milestone M14 on made-up input that says so in its first line, and the script on
the record of M14 itself.

Run: python3 -I tests/m14/test_m14_verifier.py
"""
import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(ROOT, "model"))
import m14_verifier as m  # noqa: E402

# Made-up gas a unit of each kind of measurement; the runs without the measured thing take 1,000 PGU.
MADE_UP_GAS = {"merkle": 100.0, "sumcheck": 10.0, "inner": 2.0, "proof": 1.0}


def made_up_line(label, units, gas=None, calls=None):
    kind = label.split(" ", 1)[0]
    per = MADE_UP_GAS[kind] if gas is None else gas
    if kind == "merkle":
        per *= int(label.rsplit("=", 1)[1])                  # a path costs its depth
    p2, sha = m.expected_calls(label, units) if calls is None else calls
    gas_n = 1000 + round(per * units)
    cycles_n = 500 + units
    return (f"RESULT {label} unit=x units={units} cycles_0=500 gas_0=1000 cycles_n={cycles_n} gas_n={gas_n} "
            f"poseidon2_0=0 sha_extend_0=1 sha_compress_0=1 poseidon2_n={p2} sha_extend_n={sha + 1} "
            f"sha_compress_n={sha + 1} cycles_per_unit={(cycles_n - 500) / units:.3f} "
            f"gas_per_unit={(gas_n - 1000) / units:.3f} wall_n_s=0.001")


def made_up_record(lines=None):
    if lines is None:
        lines = [made_up_line(label, units) for label, units in m.plan()]
    f = tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8")
    f.write("MADE UP for tests/m14/test_m14_verifier.py: no run or program below is real.\n\n")
    f.write("PROGRAM bytes=1000 sha256=" + "ab" * 32 + "\n")
    f.write("\n".join(lines) + "\n")
    f.close()
    return f.name


class FromTheSource(unittest.TestCase):
    def test_the_queries_of_sp1s_core_proofs(self):
        # unique_decoding_queries(2): ceil(84 / -log2(0.625)) = ceil(123.9).
        self.assertEqual(m.core_queries(), 124)

    def test_a_whir_opening_of_2_to_the_27(self):
        # 84 paths of height 21 with leaves of 2^7 elements (16 sponge calls), then 21, 12 and 9 paths of
        # heights 20, 19 and 18 with leaves of 16 elements of the extension (64, 8 calls).
        trees = m.whir_trees(27)
        self.assertEqual([(q, h, w) for q, h, w, _ in trees], [(84, 21, 128), (21, 20, 64), (12, 19, 64), (9, 18, 64)])
        calls = sum(q * (h + -(-w // 8)) for q, h, w, _ in trees)
        self.assertEqual(calls, 84 * 37 + 21 * 28 + 12 * 27 + 9 * 26)
        self.assertEqual(calls, 4254)
        with self.assertRaises(SystemExit):
            m.whir_trees(19)

    def test_a_basefold_opening_of_2_to_the_27(self):
        # The columns of 2^21 at rate 1/4: one tree of height 23 with rows of 64 elements, then 21 trees of
        # heights 22 down to 2 with leaves of a pair of elements of the extension.
        trees = m.basefold_trees(27)
        self.assertEqual(len(trees), 22)
        self.assertEqual(trees[0], (124, 23, 64, 64))
        self.assertEqual([h for _, h, _, _ in trees[1:]], list(range(22, 1, -1)))
        calls = sum(q * (h + -(-w // 8)) for q, h, w, _ in trees)
        self.assertEqual(calls, 124 * (23 + 8 + sum(h + 1 for h in range(2, 23))))

    def test_the_rows_sp1s_report_leaves_out(self):
        # 2 x (30 + 241) columns and 2 x (31 + 216) constraints a word: (1626 + 494) / 191 over 8 bytes.
        self.assertAlmostEqual(m.omitted_per_byte(), 2120 / 191 / 8)

    def test_the_extensions_are_fields(self):
        self.assertTrue(all(ok for _, ok in m.field_checks()))
        # 4 is a square, so x^2 - 4 = (x - 2)(x + 2): the same test refuses it.
        q = m.PRIMES["gl2"]
        self.assertNotEqual(pow(4, (q - 1) // 2, q), q - 1)


class Counts(unittest.TestCase):
    def test_the_matrix_product_claims(self):
        gpt2, gemma = m.shape("gpt2"), m.shape("gemma3")
        # 12 layers of 4 dense products and 2 per head (12 heads), and the head once.
        self.assertEqual(m.counts(gpt2, False)["claims"], 12 * (4 + 2 * 12) + 1)
        self.assertEqual(m.counts(gpt2, True)["claims"], 12 * (4 + 2) + 1)
        self.assertEqual(m.counts(gemma, False)["claims"], 18 * (4 + 2 * 4) + 1)
        self.assertEqual(m.counts(gemma, True)["claims"], 18 * (4 + 2) + 1)

    def test_the_rounds_of_a_layer_of_gpt2(self):
        # Inner dimensions 768, 64, 1024, 768, 768, 3072: 10, 6, 10, 10, 10, 12 rounds, one more a claim.
        c = m.counts(m.shape("gpt2"), True)
        self.assertEqual(c["matmul_rounds"], 12 * (11 + 7 + 11 + 11 + 11 + 13) + 11)

    def test_a_lookup_argument(self):
        # 2^20 claims into a table of 2^16: depth 21, 21 x 22 / 2 + 21 rounds.
        self.assertEqual(m.argument_rounds(1 << 20, 1 << 16), 21 * 22 // 2 + 21)

    def test_the_lookup_claims_of_gpt2(self):
        look = m.lookups(m.shape("gpt2"))
        self.assertEqual(look["exp"][0], 12 * 12 * 1024 * 1025 // 2)
        self.assertEqual(look["gelu"][0], 12 * 1024 * 3072)
        self.assertEqual(look["range"][0], 195_674_624 + 512 * 50257)

    def test_two_openings_when_batched(self):
        for model in ("gpt2", "gemma3"):
            s = m.shape(model)
            c = m.counts(s, True)
            self.assertEqual([k for _, k in c["openings"]], [1, 1])
            u = m.counts(s, False)
            self.assertEqual(sum(k for _, k in u["openings"]), u["evaluation"])
            self.assertEqual(u["on_weights"] + u["on_request"], u["evaluation"])

    def test_the_bands_of_d_024(self):
        self.assertIn("(B)", m.band(2.9e8))
        self.assertIn("item 9", m.band(5e8))
        self.assertIn("(A)", m.band(1.1e9))


class MadeUpRecord(unittest.TestCase):
    def tearDown(self):
        for path in getattr(self, "paths", []):
            os.unlink(path)

    def record(self, lines=None):
        path = made_up_record(lines)
        self.paths = getattr(self, "paths", []) + [path]
        return path

    def test_the_unit_costs(self):
        path = self.record()
        runs, programs = m.parse(path)
        m.check(runs, programs, path)
        u = m.unit_costs(runs)
        self.assertAlmostEqual(u["level", "poseidon2"], 100.0)
        self.assertAlmostEqual(u["path_fixed", "sha256"], 0.0)
        self.assertAlmostEqual(u["round", "kb4", 3, "poseidon2"], 10.0)
        self.assertAlmostEqual(u["multiply_add", "kb4", 20], 0.0)
        self.assertAlmostEqual(u["perm"], 32.0)

    def test_a_missing_line_is_refused(self):
        lines = [made_up_line(label, units) for label, units in m.plan()[1:]]
        path = self.record(lines)
        runs, programs = m.parse(path)
        with self.assertRaises(SystemExit):
            m.check(runs, programs, path)

    def test_a_line_twice_with_other_figures_is_refused(self):
        label, units = m.plan()[0]
        lines = [made_up_line(lb, un) for lb, un in m.plan()] + [made_up_line(label, units, gas=7.0)]
        with self.assertRaises(SystemExit):
            m.parse(self.record(lines))

    def test_calls_the_input_does_not_ask_for_are_refused(self):
        label, units = "sumcheck field=gl2 degree=2 transcript=poseidon2", m.ROUNDS
        lines = [made_up_line(lb, un, calls=(2 * un, 0) if lb == label else None) for lb, un in m.plan()]
        path = self.record(lines)
        runs, programs = m.parse(path)
        with self.assertRaises(SystemExit):
            m.check(runs, programs, path)

    def test_a_figure_that_is_not_the_lines_own_difference_is_refused(self):
        label, units = m.plan()[0]
        lines = [made_up_line(lb, un) for lb, un in m.plan()]
        lines[0] = lines[0].replace("gas_per_unit=", "gas_per_unit=1")
        with self.assertRaises(SystemExit):
            m.parse(self.record(lines))

    def test_the_script_on_a_made_up_record(self):
        with redirect_stdout(io.StringIO()) as out:
            results = m.main([self.record()])
        self.assertIn("D-024 for GPT-2 124M", out.getvalue())
        self.assertGreater(results["gpt2"]["totals"]["many"], results["gpt2"]["totals"]["few"])


class TheRecord(unittest.TestCase):
    def test_the_script_on_the_record_of_m14(self):
        if not os.path.exists(m.DEFAULT_RECORD):
            self.skipTest("no record of M14 yet")
        with redirect_stdout(io.StringIO()) as out:
            results = m.main([])
        text = out.getvalue()
        self.assertIn("44 pairs of runs", text)
        # the four figures of the record, typed here: "under the line" alone would pass a figure thirty times less
        totals = {("gpt2", "few"): 8_702_709, ("gpt2", "many"): 18_287_404,
                  ("gemma3", "few"): 14_592_135, ("gemma3", "many"): 22_763_732}
        for (model, scheme), pgu in totals.items():
            self.assertEqual(round(results[model]["totals"][scheme]), pgu, (model, scheme))
            self.assertLess(results[model]["totals"][scheme], m.BANDS[0])
        self.assertEqual([m.sci(results["gpt2"]["totals"][s]) for s in ("few", "many")],
                         ["8.70 x 10^6", "1.83 x 10^7"])
        self.assertEqual([m.sci(results["gemma3"]["totals"][s]) for s in ("few", "many")],
                         ["1.46 x 10^7", "2.28 x 10^7"])


if __name__ == "__main__":
    unittest.main()
