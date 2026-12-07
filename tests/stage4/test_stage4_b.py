#!/usr/bin/env python3
"""Tests of model/stage4_b.py: the field's bounds, the gadgets and their cells, the pairs of positions and their
squares, the counts of both models against the models' own scripts, the verifier's gas against D-024's line,
the time estimate's arithmetic, and the script on the record of M14 with its --check.

Run: python3 -I tests/stage4/test_stage4_b.py
"""
import io
import os
import sys
import unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(ROOT, "model"))
import stage4_b as m  # noqa: E402


class Field(unittest.TestCase):
    def test_moduli(self):
        self.assertEqual(m.GOLDILOCKS, 2 ** 64 - 2 ** 32 + 1)
        self.assertEqual(m.two_adicity(m.GOLDILOCKS - 1), 32)
        self.assertEqual(m.two_adicity(m.KOALABEAR - 1), 24)
        self.assertEqual(m.two_adicity(m.MERSENNE61 - 1), 1)
        # A value below ROOM in magnitude, plus the offset, is one number above 2^32 and below the modulus.
        self.assertGreater(m.OFFSET - (m.ROOM - 1), 1 << 32)
        self.assertLess(m.OFFSET + (m.ROOM - 1), m.GOLDILOCKS)

    def test_every_value_fits_goldilocks_and_not_the_others(self):
        with redirect_stdout(io.StringIO()):
            fits = m.print_field()
        for model in m.MODELS:
            n, (koalabear, mersenne, goldilocks) = fits[model]
            self.assertEqual(goldilocks, n)
            self.assertLess(mersenne, n)
            self.assertLess(koalabear, mersenne)

    def test_values_hold_the_products_and_the_added_ones(self):
        for model in m.MODELS:
            rows = m.values(model)
            self.assertIn(m.M1.I32_MAX, [r[2] for r in rows if r[0] == "7"])
            self.assertEqual(sum(1 for r in rows if r[0] == "B"), 3)


class Gadgets(unittest.TestCase):
    def test_limbs(self):
        self.assertEqual(m.limbs(0), 1)
        self.assertEqual(m.limbs(65535), 1)
        self.assertEqual(m.limbs(65536), 2)
        self.assertEqual(m.limbs(2 ** 64 - 1), 4)

    def test_rounding(self):
        self.assertEqual(m.rounding(m.LINEAR), (5, 5, 1))          # four cells and the split one
        self.assertEqual(m.rounding(1000, 16), (1, 1, 1))          # a shift by a whole cell splits none
        self.assertEqual(m.rounding(1000, 8), (2, 2, 1))
        with self.assertRaises(SystemExit):
            m.rounding(m.ROOM)

    def test_clamp(self):
        self.assertEqual(m.clamp(4095), (2, 3, 3))                 # one cell, the flag; two lookups, an exception
        self.assertEqual(m.clamp(2 ** 24 - 1), (5, 5, 3))          # two cells each way, the flag
        self.assertEqual(m.clamp(None, int32=True), (3, 3, 3))

    def test_quantise_and_the_two_fixed_gadgets(self):
        self.assertEqual(m.quantise(2 ** 30)[0], 3 + 2 + 1)
        self.assertEqual(m.SCORE[:2], (18, 17))
        self.assertEqual(m.LOGIT[:2], (10, 10))


class Shapes(unittest.TestCase):
    def test_looked_at(self):
        self.assertEqual(m.looked_at(1024, None), (1024 * 1025 // 2, 10))
        self.assertEqual(m.looked_at(1024, 512), (512 * 513 // 2 + 512 * 512, 9))
        self.assertEqual(m.looked_at(8, None), (36, 10))
        self.assertEqual(m.looked_at(8, 1), (8, 4))

    def test_sizes(self):
        self.assertEqual(m.sizes((1024, 768)), (786432, 786432, 1048576, 2))
        self.assertEqual(m.sizes((512, 50257))[3], 6)              # 50,257 has six binary digits set
        e, boxed, padded, boxes = m.sizes(("pairs", 1024, None, 12))
        self.assertEqual((e, boxed, padded, boxes), (524800 * 12, 10 * 256 * 256 * 12, 1024 * 1024 * 16, 20))

    def test_plans_hold_the_models_own_counts(self):
        for model in m.MODELS:
            pl = m.plan(model)                                     # stops if the product results differ
            dense, boxed, padded = (m.totals(pl, k)[0] for k in ("dense", "boxes", "padded"))
            self.assertLessEqual(dense, boxed)
            self.assertLess(boxed, padded)
            self.assertGreater(dense, 4 * pl["hints"])             # more than M14 took


class Gas(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        runs, _ = m.V.parse(m.V.DEFAULT_RECORD)
        cls.u = m.V.unit_costs(runs)

    def test_queries(self):
        self.assertEqual(m.queries(2), m.V.core_queries())
        self.assertEqual(m.queries(1), 203)

    def test_round_cost(self):
        r2, r3 = (self.u["round", "gl2", d, "poseidon2"] for d in (2, 3))
        self.assertEqual(m.round_cost(self.u, "gl2", 2), r2)
        self.assertAlmostEqual(m.round_cost(self.u, "gl2", 3), r3)
        self.assertAlmostEqual(m.round_cost(self.u, "gl2", 6), r3 + 3 * (r3 - r2))

    def test_verifier_under_the_line_and_growing_with_the_cells(self):
        for model in m.MODELS:
            pl = m.plan(model)
            total = sum(m.verifier(self.u, pl)[0].values())
            self.assertLess(total, m.V.BANDS[0])
            self.assertGreater(sum(m.verifier(self.u, pl, cell_factor=2)[0].values()), total)
            self.assertGreater(sum(m.verifier(self.u, pl, height=21)[0].values()), total)

    def test_opening_grows_with_the_columns(self):
        small, _, q = m.opening(self.u, 1 << 24)
        large, _, _ = m.opening(self.u, 1 << 30)
        self.assertEqual(q, 203)
        self.assertGreater(large, small)


class Time(unittest.TestCase):
    def test_estimate(self):
        pl = m.plan("gpt2")
        n = {"boxed": m.totals(pl)[0], "lookups": m.totals(pl)[1], "identities": m.totals(pl)[2]}
        e = m.estimate(pl, n, "L40S", 0.02, 5.0, 0.02)
        self.assertAlmostEqual(e["floor"], sum(e["by_lane"].values()))
        self.assertGreater(e["need"][m.GOAL], e["need"][m.LINE])
        multiples = [case[3] for case in e["cases"]]
        self.assertEqual(multiples, sorted(multiples))            # a smaller share, a larger multiple
        _, _, twice = m.seconds(pl, n, "L40S", cell_factor=2)
        self.assertGreater(twice, e["floor"])
        _, _, quarter = m.seconds(pl, n, "L40S", rate_log=2)
        self.assertGreater(quarter, e["floor"])

    def test_the_h200_is_taken_without_sparsity(self):
        self.assertEqual(m.CARDS["H200"]["int8"], 3958e12 / 2)
        self.assertEqual(m.rates("L40S")["tensor"], 733e12 / 2)

    def test_the_integer_lanes_take_nvidias_table(self):
        for card, c in m.CARDS.items():
            single = 2 * m.TABLE5["fp32"] * c["sms"] * c["clock"]    # two operations a multiply-add
            self.assertAlmostEqual(single / c["fp32"], 1, delta=0.005)
            self.assertEqual(m.rates(card)["lanes"], c["sms"] * c["clock"])
            self.assertEqual(m.integer_rate(card, "add"), 2 * m.integer_rate(card, "mad"))
            self.assertEqual(m.integer_rate(card, "mad"), 2 * m.integer_rate(card, "mad_x"))
        self.assertEqual(m.CARDS["L40S"]["sms"] * 128, 18176)
        self.assertAlmostEqual(m.CARDS["L40S"]["clock"], 2.52e9, delta=1e6)

    def test_the_mixes(self):
        self.assertEqual(m.MIX["sha256_block"], {"add": 600, "shift": 672, "logic": 1024})    # FIPS 180-4
        self.assertEqual(sum(m.MIX["gl_mul"].values()), 24)
        self.assertEqual(sum(m.EXT_MUL.values()), 100)
        self.assertEqual(sum(m.EXT_ADD.values()), 8)
        self.assertEqual(sum(m.BUTTERFLY["gl2"].values()), 32)
        self.assertEqual(sum(m.BUTTERFLY["kb4"].values()), 12)
        self.assertAlmostEqual(m.cycles(m.MIX["gl_mul"]), 2 / 64 + 6 / 32 + 16 / 64)
        for unit in list(m.MIX.values()) + [m.EXT_MUL, m.EXT_ADD]:
            self.assertTrue(set(unit) <= set(m.TABLE5) - {"fp32"})
            # no row is faster than an integer addition, so no unit takes less than its instructions at 128
            self.assertGreaterEqual(m.cycles(unit), sum(unit.values()) / m.TABLE5["add"])


class Script(unittest.TestCase):
    def test_main_and_check(self):
        with redirect_stdout(io.StringIO()) as out:
            results = m.main([])
        text = out.getvalue()
        self.assertIn("== 1. the field", text)
        self.assertIn("over 20,000 times serving on both cards even at its best: no", text)
        self.assertEqual(set(results["estimates"]), {("L40S", "gpt2"), ("L40S", "gemma3"), ("H200", "gpt2")})
        if os.path.exists(m.NOTE):
            with redirect_stdout(io.StringIO()) as out:
                m.main(["--check"])
            self.assertIn("STAGE4-B-OK", out.getvalue())

    def test_usage(self):
        with self.assertRaises(SystemExit):
            m.main(["--other"])


if __name__ == "__main__":
    unittest.main()
