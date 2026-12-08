#!/usr/bin/env python3
"""Tests of model/stage4_b.py: the field's bounds, the gadgets and their cells, the pairs of positions and their
squares, the counts of both models against the models' own scripts, the verifier's gas against D-024's line,
derived from M14's units and again from M15's, the time estimate's arithmetic on the counts of M15's prover,
the script on the records of M14 and M15 with its --check, and the records after the review and after Q35 held to
those before them (copies changed in a temporary file, which say in their first line that they are made up).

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

    def test_the_offset_keeps_four_cells_to_one_integer(self):
        # three cells or fewer: the least power of two above the bound
        self.assertEqual(m.offset(1000), (1024, 1))
        self.assertEqual(m.offset(2 ** 43 + 5), (2 ** 44, 3))
        # four cells: the least power of two if it is 2^32 or more above the bound
        self.assertEqual(m.offset(m.LINEAR), (2 ** 63, 4))
        self.assertEqual(m.offset(2 ** 51 + 2 ** 20), (2 ** 52, 4))
        # and the next one if it is not: Gemma 3's hidden unit, 2^31 * 2^24 less 2^31, with its rounding term
        bound = m.M1.I32_MAG * m.M10.UP_MAX + (1 << 11)
        self.assertEqual((1 << bound.bit_length()) - bound, 2 ** 31 - 2 ** 11)
        self.assertEqual(m.offset(bound), (2 ** 56, 4))
        self.assertEqual(m.offset(2 ** 60 - 1), (2 ** 61, 4))          # one below a power of two: the next
        for bound in (1000, 2 ** 43 + 5, m.LINEAR, bound, 2 ** 60 - 1, m.ROOM - 1):
            two, cells = m.offset(bound)
            if cells == 4:                                  # Z = x + offset lies from 2^32 to 2^64 - 2^32
                self.assertGreaterEqual(two - bound, 2 ** 32)
                self.assertLessEqual(two + bound, 2 ** 64 - 2 ** 32)
            else:                                           # Z and the cells' integer are below 2^48
                self.assertLessEqual(two + bound, 2 ** 48)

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

    def test_the_slices_lookup_argument_is_counted_as_its_verifier_runs_it(self):
        # crates/tensor/verify/src/layout.rs: 14 segments of 2^(log_t + 12), 2 of 2^(log_t + 10), 1 of 2^log_t,
        # 5 of 2^log_e, and the tables of 2^17, 2^14 and 2^5; layer k has a sumcheck of k rounds. Before Q35 each
        # was an instance; since Q35 they are one tree, padded to a power of two.
        self.assertEqual(sum(n for n, _, _ in m.SLICE_INSTANCES), 25)
        self.assertEqual(m.SLICE_SEGMENTS, 25)
        self.assertEqual(m.slice_lookup_work(4, 0, "instances"),
                         (16 * 17 // 2, 14 * 16 + 2 * 14 + 4 + 17 + 14 + 5))
        self.assertEqual(m.slice_lookup_work(4, 0, "instances"), (136, 292))
        self.assertEqual(m.slice_lookup_work(10, 0, "instances"), (231, 394))
        self.assertEqual(m.slice_lookup_work(10, 12, "instances"), (231, 394 + 5 * 12))
        # the tree: 1,097,781 leaves at 16 positions, under 2^21; 60,965,925 at 1,024, under 2^26
        leaves = 14 * 2 ** 16 + 2 * 2 ** 14 + 2 ** 4 + 5 + 2 ** 17 + 2 ** 14 + 2 ** 5
        self.assertEqual(leaves, 1_097_781)
        self.assertEqual(m.slice_lookup_work(4, 0, "tree"), (20 * 21 // 2, 21))
        self.assertEqual(m.slice_lookup_work(10, 0, "tree"), (325, 26))
        self.assertEqual(m.slice_lookup_work(4, 12, "tree"), (210, 21))      # 5 x 2^12 more leaves still fit

    def test_the_form_of_each_record(self):
        self.assertEqual(m.slice_form(self.rec), "instances")
        self.assertEqual(m.slice_form(m.M15.parse(m.M15.RERUN_RECORD)), "instances")
        self.assertEqual(m.slice_form(m.M15.parse(m.M15.Q35_RECORD)), "tree")

    def test_the_trees_segments(self):
        # A tree has a segment for each lookup column of each box (each a lookup's or a cell's), one for each
        # table's own side, and one for each box of a row's values: more than the slice's 25 an argument.
        for model in m.MODELS:
            pl = m.plan(model)
            segments = m.tree_segments(pl)
            self.assertGreater(segments, m.SLICE_SEGMENTS * m.lookup_work(pl, "one")[2])
            self.assertGreater(m.tree_segments(pl, cell_factor=2), segments)
        self.assertEqual(m.tree_segments(m.plan("gpt2")), 6766)
        self.assertEqual(m.tree_segments(m.plan("gemma3")), 8471)

    def test_the_trees_line_and_what_its_segments_add(self):
        q35 = m.M15.parse(m.M15.Q35_RECORD)
        u15 = m.m15_units(self.u, m.M15.units(q35))
        line = m.lookup_fit(u15, q35)
        self.assertEqual(line["form"], "tree")
        r3 = u15["round", "gl2", 3, "poseidon2"]
        for _, gas, rounds, layers in line["sizes"]:
            self.assertAlmostEqual(rounds * r3 + layers * line["layer"] + line["fixed"], gas, delta=1e-6)
            self.assertGreater(rounds * r3, 0.5 * gas)     # the rounds are over half of the stage
        ratios = m.slice_ratios(u15, q35)
        for model in m.MODELS:
            pl = m.plan(model)
            again, _, _, _ = m.rederive(u15, pl, ratios, line, "one")
            rounds, layers, arguments = m.lookup_work(pl, "one")
            extra = m.tree_segments(pl) - m.SLICE_SEGMENTS * arguments
            self.assertGreater(extra, 0)
            self.assertAlmostEqual(again["lookup arguments"],
                                   rounds * r3 + layers * line["layer"] + arguments * line["fixed"]
                                   + extra * m.SEGMENT_FOLDS * u15["m15"]["fold"], delta=1e-3)

    def test_the_lookup_line_gives_the_stage_back_at_both_sizes(self):
        line = m.lookup_fit(self.u15, self.rec)
        r3 = self.u15["round", "gl2", 3, "poseidon2"]
        self.assertEqual([s[0] for s in line["sizes"]], [16, 1024])
        for _, gas, rounds, layers in line["sizes"]:
            self.assertAlmostEqual(rounds * r3 + layers * line["layer"] + line["fixed"], gas, delta=1e-6)
            self.assertLess(rounds * r3, 0.25 * gas)       # the rounds are under a quarter of the stage
        self.assertGreater(line["layer"], r3)              # an instance-layer costs more than a round
        self.assertGreater(line["fixed"], 0)

    def test_a_full_requests_lookup_arguments_in_the_three_forms(self):
        gpt2 = m.plan("gpt2")
        # 14 arguments, each under 2^28 leaves: 27 * 28 / 2 rounds and 28 instance-layers
        self.assertEqual(m.lookup_work(gpt2, "one"), (14 * 378, 14 * 28, 14))
        for model in m.MODELS:
            pl = m.plan(model)
            one, padded, boxes = (m.lookup_work(pl, form) for form, _ in m.LOOKUP_FORMS)
            self.assertLess(one[1], padded[1])
            self.assertLess(padded[1], boxes[1])           # a box is an instance of its own
            self.assertEqual(one[2], padded[2])
            self.assertGreater(m.lookup_work(pl, "padded", cell_factor=2)[1], padded[1])
        self.assertEqual(sorted(m.box_logs((1024, 768))), [18, 19])         # 768 = 512 + 256
        self.assertEqual(sorted(m.box_logs((512, 50257))), sorted(
            9 + k for k in range(16) if 50257 >> k & 1))
        self.assertEqual(len(m.box_logs(("pairs", 1024, None, 12))), m.sizes(("pairs", 1024, None, 12))[3])

    def test_the_rederived_gas_and_what_its_form_decides(self):
        ratios = m.slice_ratios(self.u15, self.rec)
        line = m.lookup_fit(self.u15, self.rec)
        self.assertEqual(set(ratios), set(m.STAGE.values()))
        under = {}
        for model in m.MODELS:
            pl = m.plan(model)
            for form, _ in m.LOOKUP_FORMS:
                again, priced, _, times = m.rederive(self.u15, pl, ratios, line, form)
                for k in again:
                    self.assertGreaterEqual(again[k], priced[k])
                self.assertEqual(times["lookup arguments"], 1.0)   # priced by its line, not by a ratio
                rounds, layers, arguments = m.lookup_work(pl, form)
                self.assertAlmostEqual(again["lookup arguments"],
                                       rounds * self.u15["round", "gl2", 3, "poseidon2"] + layers * line["layer"]
                                       + arguments * line["fixed"], delta=1e-3)
                under[model, form] = sum(again.values()) < m.V.BANDS[0]
        # Under D-024's line with one instance an argument; in the form the slice built, GPT-2 124M only when
        # padded, Gemma 3 270M in neither. Projected: no verifier of a full request exists.
        self.assertEqual(under, {("gpt2", "one"): True, ("gpt2", "padded"): True, ("gpt2", "boxes"): False,
                                 ("gemma3", "one"): True, ("gemma3", "padded"): False, ("gemma3", "boxes"): False})

    def test_the_sums_of_squares_are_of_the_norms_alone(self):
        # GPT-2 124M: two LayerNorms a block on 2^20 padded places, and one of 2^19 before the head. Its queries
        # and keys have no norm; Gemma 3 270M's have one.
        self.assertEqual(m.plan("gpt2")["square_rounds"], 24 * 20 + 19)
        gemma = m.plan("gemma3")
        with_qk = sum(d["count"] * m.V.log2_ceil(d["padded"]) for d in gemma["domains"]
                      if d["name"].startswith(("queries", "keys")))
        self.assertGreater(with_qk, 0)
        self.assertGreater(gemma["square_rounds"], with_qk)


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
        # By hand, with a serving time of 0.02 s, SP1's part 5 s and a share of 2 %: the tensor proof takes the
        # floor over the share; the multiple is that and SP1's part over the serving time; the goal of 10,000
        # times leaves 200 s less SP1's 5 s, and the line of 20,000 times 400 s less 5 s.
        floor = e["floor"]
        self.assertEqual([round(case[1], 12) for case in e["cases"]], [0.06, 0.02, round(0.02 / 3, 12)])
        for (_, share, seconds, multiple), k in zip(e["cases"], (3, 1, 1 / 3)):
            self.assertAlmostEqual(seconds, floor / (0.02 * k), delta=seconds * 1e-12)
            self.assertAlmostEqual(multiple, (floor / (0.02 * k) + 5.0) / 0.02, delta=multiple * 1e-12)
        self.assertAlmostEqual(e["need"][m.GOAL], floor / 195.0, delta=1e-15)
        self.assertAlmostEqual(e["need"][m.LINE], floor / 395.0, delta=1e-15)
        self.assertEqual((e["budget"], e["sp1"], e["b"]), (200.0, 5.0, 0.02))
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
        self.assertIn("on the verifier's gas derived again (over 3 x 10^8 PGU): not met with one instance an "
                      "argument, which the slice's verifier runs since Q35, its lookup stage measured", text)
        self.assertIn("== 4, the slice's verifier after Q35 (the exit test run again, measured)", text)
        self.assertIn("the prover's lookup argument at 1,024 positions (measured, the feature count)", text)
        self.assertIn("the stop rule on units, after Q34: not met", text)
        self.assertIn("as a line in the instance-layers", text)
        for model in m.MODELS:
            forms = results["again"][model]["forms"]
            self.assertEqual(set(forms), {"padded", "boxes"})
            self.assertGreater(forms["boxes"]["total"], forms["padded"]["total"])
            self.assertGreater(forms["padded"]["total"], results["again"][model]["total"])
        self.assertEqual(set(results["estimates"]), {("L40S", "gpt2"), ("L40S", "gemma3"), ("H200", "gpt2")})
        if os.path.exists(m.NOTE):
            with redirect_stdout(io.StringIO()) as out:
                m.main(["--check"])
            self.assertIn("STAGE4-B-OK", out.getvalue())

    def test_usage(self):
        for argv in (["--other"], ["--check", "--check"], ["a", "b", "c", "d"]):
            with self.assertRaises(SystemExit):
                m.main(argv)

    def test_the_check_names_no_record(self):
        # --check holds the documents to the repository's three records, not to one named on the command line
        with redirect_stdout(io.StringIO()), self.assertRaises(SystemExit) as stop:
            m.main(["--check", m.M15.DEFAULT_RECORD])
        self.assertIn("name no record", str(stop.exception.code))


class Check(unittest.TestCase):
    """`--check` on copies of the documents changed in memory: a deciding figure changed in one of the places
    that quote it, quoted in a sentence the check does not hold, or left over from before, fails. Before 8 Dec
    2026 the check asked only that each figure stood somewhere in the note, and passed the first four."""

    @classmethod
    def setUpClass(cls):
        with redirect_stdout(io.StringIO()):
            cls.r = m.main([])
        # one line a document, as the check reads them: a sentence may run across a line break
        cls.texts = {name: " ".join(text.split()) for name, text in m.read_documents().items()}
        cls.note, cls.results, cls.roadmap, cls.decisions, cls.questions = m.DOCUMENTS

    def failures(self, texts):
        return m.check_documents(texts, self.r["quotes"], self.r["holds"], self.r["deciding"])

    def changed(self, name, old, new, which=0):
        """The documents with occurrence `which` of `old` in one of them replaced."""
        text = self.texts[name]
        at = [g.start() for g in re.finditer(re.escape(old), text)]
        self.assertGreater(len(at), which, old)
        return dict(self.texts, **{name: text[:at[which]] + new + text[at[which] + len(old):]})

    def test_the_documents_hold(self):
        self.assertEqual(self.failures(self.texts), [])
        self.assertEqual(len(self.r["deciding"]), 22)
        self.assertGreater(len(self.r["holds"]), 50)

    def test_a_deciding_figure_changed_in_any_one_place_fails(self):
        a, b, c = (f"{self.r['at_share'][k]:,.0f}" for k in (("L40S", "gpt2"), ("L40S", "gemma3"), ("H200", "gpt2")))
        triple = f"{a}, {b} and {c}"
        gas = m.V.sci(self.r["again"]["gpt2"]["total"])
        need = f"{self.r['estimates']['L40S', 'gpt2']['need'][m.GOAL] * 100:.2f} %"
        for name in m.DOCUMENTS:
            text = self.texts[name]
            for old, new in ((triple, "9,999, 9,999 and 29,999"), (gas, "2.99 x 10^8"), (need, "0.91 %")):
                for which in range(text.count(old)):
                    self.assertNotEqual(self.failures(self.changed(name, old, new, which)), [], (name, old, which))
        self.assertGreaterEqual(self.texts[self.note].count(triple), 2)       # the reading and the stop rule's row
        for name in m.DOCUMENTS[1:]:
            self.assertGreaterEqual(self.texts[name].count(gas), 1, name)
        self.assertGreaterEqual(self.texts[self.note].count(gas), 4)
        self.assertGreaterEqual(self.texts[self.note].count(need), 3)

    def test_a_units_ratio_changed_fails(self):
        # the multiply-add's 2.37 stands in four held places of the note
        for which in range(self.texts[self.note].count("2.37")):
            self.assertNotEqual(self.failures(self.changed(self.note, "2.37", "1.37", which)), [], which)
        self.assertGreaterEqual(self.texts[self.note].count("2.37"), 3)

    def test_the_slices_forms_changed_in_another_document_fails(self):
        for name in (self.results, self.roadmap, self.decisions, self.questions):
            self.assertIn("0.57 and 1.20 of D-024's line", self.texts[name])
            self.assertNotEqual(self.failures(self.changed(name, "0.57 and 1.20 of D-024's line",
                                                           "0.28 and 0.92 of D-024's line")), [], name)

    def test_a_deciding_figure_in_a_sentence_not_held_fails(self):
        figure = f"{self.r['at_share']['L40S', 'gpt2']:,.0f}"
        texts = dict(self.texts, **{self.roadmap: self.texts[self.roadmap] + f"\nIt is about {figure} times.\n"})
        self.assertTrue(any("stands 1 times outside" in f for f in self.failures(texts)))

    def test_a_figure_from_before_fails(self):
        for old in ("1.20 x 10^8", "8,049", "7.88 s", "1.93 %", "1.06 x 10^8", "7,987", "13.81 s", "1.91 %"):
            self.assertIn(old, m.SUPERSEDED)
            texts = dict(self.texts, **{self.results: self.texts[self.results] + f"\nThe figure was {old}.\n"})
            self.assertTrue(any("no longer gives" in f for f in self.failures(texts)), old)

    def test_the_same_digits_as_another_quantity_are_counted(self):
        # 7,118 s stands twice in RESULTS.md as seconds of another milestone; a third is refused
        self.assertEqual(m.OTHER["RESULTS.md", "7,118"], 2)
        texts = dict(self.texts, **{self.results: self.texts[self.results] + "\nAnd 7,118 s once more.\n"})
        self.assertTrue(any("7,118" in f and "not 2" in f for f in self.failures(texts)))

    def test_a_figure_of_the_note_that_is_gone_fails(self):
        self.assertTrue(any("does not hold: 471,060" in f
                            for f in self.failures(self.changed(self.note, "471,060", "471,061"))))


def made_up(source, pattern, repl):
    """A copy of a record in a temporary file, with one match of `pattern` changed; its path."""
    with open(source, encoding="utf-8") as f:
        text, n = re.subn(pattern, repl, f.read(), count=1, flags=re.M)
    if n != 1:
        raise AssertionError(pattern)
    with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
        f.write(MADE_UP + text)
        return f.name


ZERO = r'(^RESULT counts T=1024 phase="zero-check" [^\n]*{}=)(\d+)'


class Third(unittest.TestCase):
    """The record of the exit test's third run, after the review, is held to the two before it."""

    def run_with(self, pattern, repl):
        path = made_up(m.M15.COUNTS_RECORD, pattern, repl)
        try:
            return m.M15.after_review(path, m.M15.parse(m.M15.DEFAULT_RECORD), m.M15.parse(m.M15.RERUN_RECORD))
        finally:
            os.unlink(path)

    def test_the_counts_are_taken_from_the_run_after_q35(self):
        with redirect_stdout(io.StringIO()):
            default = m.main([])
            one = m.main([m.M15.DEFAULT_RECORD])
        q35 = m.M15.per_unit(m.M15.parse(m.M15.Q35_RECORD))
        third = m.M15.per_unit(m.M15.parse(m.M15.COUNTS_RECORD))
        first = m.M15.per_unit(m.M15.parse(m.M15.DEFAULT_RECORD))
        self.assertEqual(default["counts"], q35)                   # the script returned another value here once
        self.assertEqual(one["counts"], first)                     # with one record named, its own
        self.assertLess(third["zero"]["ext_add"], first["zero"]["ext_add"])
        self.assertEqual(third["zero"]["ext_mul"], first["zero"]["ext_mul"])
        self.assertEqual(q35["zero"], third["zero"])                # Q35 changed the lookup argument only
        self.assertGreater(q35["lookup"]["ext_mul"], third["lookup"]["ext_mul"])

    def test_additions_that_are_more_or_far_fewer_are_refused(self):
        count = ZERO.format("ext_add")
        self.run_with(count, lambda g: g.group(1) + str(int(g.group(2)) - 1000))
        for change in (lambda n: n + 10 ** 6, lambda n: n - n // 100):
            with self.assertRaises(SystemExit):
                self.run_with(count, lambda g: g.group(1) + str(change(int(g.group(2)))))

    def test_another_count_or_another_guest_is_refused(self):
        with self.assertRaises(SystemExit):
            self.run_with(ZERO.format("ext_mul"), lambda g: g.group(1) + str(int(g.group(2)) + 1))
        with self.assertRaises(SystemExit):                        # the verifier was not to change
            self.run_with(r"(^RESULT unit kind=fold [^\n]*gas_n=)(\d+)([^\n]*gas_per_unit=)([\d.]+)",
                          lambda g: g.group(1) + str(int(g.group(2)) + 1000) + g.group(3)
                          + f"{float(g.group(4)) + 1:.3f}")

    def test_the_opening_of_r_counts_the_same_at_both_sizes(self):
        rec = m.M15.parse(m.M15.COUNTS_RECORD)
        self.assertEqual(len({rec["counts"][t, "opening of R"]["ext_add"] for t in m.M15.SIZES}), 1)
        first = m.M15.parse(m.M15.DEFAULT_RECORD)
        self.assertEqual(len({first["counts"][t, "opening of R"]["ext_add"] for t in m.M15.SIZES}), 2)


class Current(unittest.TestCase):
    """The record after Q35, of the verifier and the prover as they now are, is held to the run after the review
    outside the lookup argument, and to the record after Q34 in its data, roots, units and tamper cases."""

    @classmethod
    def setUpClass(cls):
        cls.q34 = m.M15.parse(m.M15.RERUN_RECORD)
        cls.last = m.M15.after_review(m.M15.COUNTS_RECORD, m.M15.parse(m.M15.DEFAULT_RECORD), cls.q34)

    def run_with(self, pattern, repl):
        path = made_up(m.M15.Q35_RECORD, pattern, repl)
        try:
            return m.M15.after_q35(path, self.last, self.q34)
        finally:
            os.unlink(path)

    def test_the_record_holds(self):
        now = m.M15.after_q35(m.M15.Q35_RECORD, self.last, self.q34)
        self.assertEqual(m.slice_form(now), "tree")

    def test_another_count_outside_the_lookup_argument_is_refused(self):
        for kind in ("ext_mul", "ext_add"):                         # no longer moved by the threads
            with self.assertRaises(SystemExit):
                self.run_with(ZERO.format(kind), lambda g: g.group(1) + str(int(g.group(2)) + 1))

    def test_the_lookup_arguments_counts_are_its_own(self):
        self.run_with(r'(^RESULT counts T=1024 phase="lookup argument" [^\n]*ext_mul=)(\d+)',
                      lambda g: g.group(1) + str(int(g.group(2)) + 1))

    def test_the_challenge_of_the_tags_is_one_call_more(self):
        self.assertEqual(m.M15.Q35_CHALLENGES, {"commitment of the request": 1})
        with self.assertRaises(SystemExit):
            self.run_with(r'(^RESULT counts T=1024 phase="commitment of the request" [^\n]*poseidon2=)(\d+)',
                          lambda g: g.group(1) + str(int(g.group(2)) - 1))

    def test_a_unit_may_move_a_little(self):
        # the fold's runs: 1,000 units, and its gas a unit their difference over them (parse holds the two together)
        unit = r"(^RESULT unit kind=fold [^\n]*units=)(\d+)([^\n]*gas_0=)(\d+)([^\n]*gas_n=)(\d+)([^\n]*gas_per_unit=)([\d.]+)"

        def scaled(by):
            def repl(g):
                units, gas0, gasn = int(g.group(2)), int(g.group(4)), int(g.group(6))
                gasn = gas0 + round((gasn - gas0) * by)
                return (g.group(1) + g.group(2) + g.group(3) + g.group(4) + g.group(5) + str(gasn) + g.group(7)
                        + f"{(gasn - gas0) / units:.3f}")
            return repl
        self.run_with(unit, scaled(1.004))                          # under UNIT_DRIFT of itself
        with self.assertRaises(SystemExit):
            self.run_with(unit, scaled(1.01))


if __name__ == "__main__":
    unittest.main()
