#!/usr/bin/env python3
"""Tests of model/stage4_b.py: the field's bounds, the gadgets and their cells, the pairs of positions and their
squares, the counts of both models against the models' own scripts, the verifier's gas against D-024's line,
derived from M14's units and again from M15's, the time estimate's arithmetic on the counts of M15's prover,
the script on the records of M14 and M15 with its --check, and its refusal of a second record whose prover counts
are not M15's (copies changed in a temporary file, which say in their first line that they are made up).

Run: python3 -I tests/stage4/test_stage4_b.py
"""
import io
import os
import re
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(ROOT, "model"))
import stage4_b as m  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_stage4_b.py from the record of M15 run again: no number here is a measurement\n"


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


def m15_record():
    rec = m.M15.parse(m.M15.DEFAULT_RECORD)
    m.M15.check(rec, m.M15.DEFAULT_RECORD)
    return rec


class Gas(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        runs, _ = m.V.parse(m.V.DEFAULT_RECORD)
        cls.u = m.V.unit_costs(runs)
        cls.rec = m15_record()
        cls.m15 = m.M15.units(cls.rec)
        cls.u15 = m.m15_units(cls.u, cls.m15)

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

    def test_m15_units_take_the_measured_degrees(self):
        for d in (2, 3, 5, 6):
            self.assertEqual(m.round_cost(self.u15, "gl2", d), self.m15["round", d])
        self.assertEqual(self.u15["multiply_add", "gl2", m.V.LARGE], self.m15["multiply_add"])
        # M14's own units are not changed
        self.assertNotIn(("round", "gl2", 6, "poseidon2"), self.u)

    def test_the_openings_as_built_are_most_of_what_the_slice_measured(self):
        # The units leave out a little of an opening (the query's point, the comparisons): priced over
        # measured stays between 0.85 and 1 at both sizes.
        for positions, stages in m.slice_priced(self.u15, self.rec).items():
            got, priced = stages["openings"]
            self.assertLess(priced, got)
            self.assertGreater(priced / got, 0.85)

    def test_the_rederived_gas_is_no_less_than_its_pricing(self):
        ratios = m.slice_ratios(self.u15, self.rec)
        self.assertEqual(set(ratios), set(m.STAGE.values()))
        for model in m.MODELS:
            again, priced, _ = m.rederive(self.u15, m.plan(model), ratios)
            for k in again:
                self.assertGreaterEqual(again[k], priced[k])
            self.assertLess(sum(again.values()), m.V.BANDS[0])


class Time(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.counts = m.M15.per_unit(m15_record())

    def test_estimate(self):
        pl = m.plan("gpt2")
        n = {"boxed": m.totals(pl)[0], "lookups": m.totals(pl)[1], "identities": m.totals(pl)[2]}
        e = m.estimate(pl, n, "L40S", 0.02, 5.0, 0.02, self.counts)
        self.assertAlmostEqual(e["floor"], sum(e["by_lane"].values()))
        self.assertGreater(e["need"][m.GOAL], e["need"][m.LINE])
        multiples = [case[3] for case in e["cases"]]
        self.assertEqual(multiples, sorted(multiples))            # a smaller share, a larger multiple
        _, _, twice = m.seconds(pl, n, "L40S", self.counts, cell_factor=2)
        self.assertGreater(twice, e["floor"])
        _, _, quarter = m.seconds(pl, n, "L40S", self.counts, rate_log=2)
        self.assertGreater(quarter, e["floor"])

    def test_the_counts_drive_the_lanes(self):
        pl = m.plan("gpt2")
        n = {"boxed": m.totals(pl)[0], "lookups": m.totals(pl)[1], "identities": m.totals(pl)[2]}
        base = dict(m.work(pl, n, self.counts))
        more = dict(self.counts, zero={k: 2 * v for k, v in self.counts["zero"].items()})
        doubled = dict(m.work(pl, n, more))
        self.assertAlmostEqual(doubled["zero-checks"]["lanes"], 2 * base["zero-checks"]["lanes"])
        self.assertEqual(doubled["lookup arguments"], base["lookup arguments"])
        # one multiplication in the extension a cell is one EXT_MUL's cycles a cell
        one = {k: {} for k in ("witness", "zero", "lookup", "batching", "open_element", "open_column")}
        one.update(poseidon2_row=0, zero={"ext_mul": 1})
        self.assertAlmostEqual(dict(m.work(pl, n, one))["zero-checks"]["lanes"], n["boxed"] * m.cycles(m.EXT_MUL))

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
        self.assertIn("over 20,000 times serving on both cards at the serving run's share: not met", text)
        self.assertIn("on the verifier's gas derived again (over 3 x 10^8 PGU): not met", text)
        self.assertIn("the stop rule on units, after Q34: met, by a fold", text)
        self.assertNotIn("after Q34: met, by a fold of a pair of the extension, its two values read (3.54 x);",
                         text)
        self.assertEqual(set(results["estimates"]), {("L40S", "gpt2"), ("L40S", "gemma3"), ("H200", "gpt2")})
        if os.path.exists(m.NOTE):
            with redirect_stdout(io.StringIO()) as out:
                m.main(["--check"])
            self.assertIn("STAGE4-B-OK", out.getvalue())

    def test_usage(self):
        for argv in (["--other"], ["--check", "--check"], ["a", "b", "c"]):
            with self.assertRaises(SystemExit):
                m.main(argv)


class Current(unittest.TestCase):
    """A second record, of the verifier as it now is, must leave the prover's work as M15's record has it."""

    def run_with(self, pattern, repl):
        with open(m.M15.RERUN_RECORD, encoding="utf-8") as f:
            text, n = re.subn(pattern, repl, f.read(), count=1, flags=re.M)
        self.assertEqual(n, 1, pattern)
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + text)
            path = f.name
        try:
            with redirect_stdout(io.StringIO()):
                return m.main([m.M15.DEFAULT_RECORD, path])
        finally:
            os.unlink(path)

    def test_another_count_is_refused(self):
        with self.assertRaises(SystemExit):
            self.run_with(r'(^RESULT counts T=1024 phase="zero-check" [^\n]*ext_mul=)(\d+)',
                          lambda g: g.group(1) + str(int(g.group(2)) + 1))

    def test_the_additions_in_the_extension_may_move_a_little(self):
        self.run_with(r'(^RESULT counts T=1024 phase="zero-check" [^\n]*ext_add=)(\d+)',
                      lambda g: g.group(1) + str(int(g.group(2)) + 1000))
        with self.assertRaises(SystemExit):
            self.run_with(r'(^RESULT counts T=1024 phase="zero-check" [^\n]*ext_add=)(\d+)',
                          lambda g: g.group(1) + str(int(g.group(2)) * 2))


if __name__ == "__main__":
    unittest.main()
