#!/usr/bin/env python3
"""Tests of model/m15_slice.py: on the record of milestone M15, its units, the leaf's three parts, the counts
a unit of work and the commitments' structure; on the record of the same exit test run again after Q34, the
units its two forms touch lower, the others and the prover's work as they were; and on copies of the record
changed in a temporary file, each
change refused: a missing line, a line twice with other figures, a stage's gas that is not the difference of its
two runs, a unit that is not its runs' difference over its units, a tamper case not refused, a proof for another
R. The changed copies say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m15_slice.py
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
import m15_slice as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m15_slice.py from the record of M15: no number here is a measurement\n"


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rec = s.parse(s.DEFAULT_RECORD)
        s.check(cls.rec, s.DEFAULT_RECORD)
        cls.u = s.units(cls.rec)

    def test_the_leaf_parts_give_the_three_widths_back(self):
        for cols in (1, 4, 256):
            self.assertAlmostEqual(s.leaf_row(self.u, cols), self.u["leaf_row", cols], places=6)
        self.assertEqual([s.sha_blocks(c) for c in (1, 4, 6, 7, 256)], [1, 1, 1, 2, 33])

    def test_the_counts_a_unit_give_the_counts_back(self):
        per = s.per_unit(self.rec)
        pred = s.predicted_counts(self.rec, 1024, per)
        got = s.counts(self.rec, 1024)
        for phase, d in pred.items():
            for kind, v in d.items():
                self.assertAlmostEqual(v / got[phase][kind], 1, places=6, msg=(phase, kind))

    def test_the_openings_separate_only_at_1024_positions(self):
        with self.assertRaises(SystemExit):
            s.per_unit(self.rec, 16)          # one column at 16 positions, as R's: the two equations are one

    def test_the_guest_items_add_up_to_its_total(self):
        for t in s.SIZES:
            items = s.guest_items(self.rec, t)
            reported = self.rec["guest"][t][-1]["gas"]
            omitted = items.pop("the proof's input rows left out of SP1's report")
            self.assertEqual(sum(items.values()), reported)
            self.assertAlmostEqual(omitted, int(self.rec["prove"][t]["proof_bytes"]) * s.V.omitted_per_byte())

    def test_main_prints_the_stop_rule_on_units(self):
        with redirect_stdout(io.StringIO()) as out:
            result = s.main([])
        self.assertIn("the stop rule, a unit over twice M14's: met, by", out.getvalue())
        self.assertIn("a multiply-add", " ".join(result["over"]))


class Rerun(unittest.TestCase):
    """The exit test run again after the two cheaper forms of Q34 (research/runs/M15-q34-rerun.md)."""

    @classmethod
    def setUpClass(cls):
        cls.rec = s.parse(s.DEFAULT_RECORD)
        cls.now = s.parse(s.RERUN_RECORD)
        s.check(cls.now, s.RERUN_RECORD)
        cls.u, cls.u_now = s.units(cls.rec), s.units(cls.now)

    def test_the_forms_lower_the_units_they_touch(self):
        # a row's combination as one wide sum (the multiply-add); a row hashed with one update (the leaves)
        self.assertLess(self.u_now["multiply_add"], 0.75 * self.u["multiply_add"])
        self.assertLess(self.u_now["leaf_row", 256], 0.75 * self.u["leaf_row", 256])
        for cols in (1, 4):
            self.assertLess(self.u_now["leaf_row", cols], self.u["leaf_row", cols])

    def test_the_units_they_do_not_touch_are_as_they_were(self):
        for key in (("round", 2), ("round", 3), ("round", 5), ("round", 6), ("path", 20), ("path", 24), "fold",
                    "leaf_pair"):
            self.assertAlmostEqual(self.u_now[key] / self.u[key], 1, delta=0.01, msg=key)

    def test_the_prover_is_that_of_m15(self):
        # the same R and sizes; every count equal, but the additions in the extension, which the prover's
        # parallel sums move by a few millionths from run to run
        self.assertEqual(self.now["root"][0]["R"], self.rec["root"][0]["R"])
        for t in s.SIZES:
            self.assertEqual(self.now["sizes"][t], self.rec["sizes"][t])
            for phase in s.PHASES:
                a, b = s.counts(self.now, t)[phase], s.counts(self.rec, t)[phase]
                for k in s.KINDS:
                    if k == "ext_add":
                        self.assertLessEqual(abs(a[k] - b[k]), 1e-5 * max(b[k], 1), msg=(t, phase))
                    else:
                        self.assertEqual(a[k], b[k], msg=(t, phase, k))

    def test_the_tamper_cases_are_refused_with_the_same_messages(self):
        # the same file and message; a line in the verifier's file may move, as the forms changed that file
        self.assertEqual(self.now["tamper_total"], self.rec["tamper_total"])
        where = lambda c: (c["case"], c["location"].rsplit(":", 2)[0], c["message"])
        self.assertEqual([where(c) for c in self.now["tamper"]], [where(c) for c in self.rec["tamper"]])
        moved = {c["location"].rsplit(":", 2)[0] for c, d in zip(self.now["tamper"], self.rec["tamper"])
                 if c["location"] != d["location"]}
        self.assertLessEqual(moved, {"verify/src/verifier.rs"})

    def test_the_multiply_adds_gap_is_its_first_reads(self):
        # its measured run reads two more words of input an element for the first time than M14's (H16)
        m14 = s.V.unit_costs(s.V.parse(s.V.DEFAULT_RECORD)[0])
        gap = self.u_now["multiply_add"] - m14["multiply_add", s.FIELD, s.V.LARGE]
        extra = (s.FIRST_READ[0] - s.FIRST_READ[1]) * s.first_read_word()
        self.assertLess(abs(gap - extra), 1.0)
        self.assertGreater(self.u["multiply_add"] - m14["multiply_add", s.FIELD, s.V.LARGE] - extra, 20)

    def test_the_stop_rule_on_units_is_met_by_the_fold_alone(self):
        # the fold is held to the note's old price, two multiply-adds, which was wrong (Q34)
        with redirect_stdout(io.StringIO()):
            result = s.main([s.RERUN_RECORD])
        self.assertEqual(len(result["over"]), 1)
        self.assertTrue(result["over"][0].startswith("a fold"))


class Changed(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
            cls.text = f.read()

    def refused(self, text):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + text)
            path = f.name
        try:
            with self.assertRaises(SystemExit):
                s.check(s.parse(path), path)
        finally:
            os.unlink(path)

    def change(self, pattern, repl):
        text, n = re.subn(pattern, repl, self.text, count=1, flags=re.M)
        self.assertEqual(n, 1, pattern)
        return text

    def test_a_missing_line(self):
        self.refused(self.change(r"^RESULT unit kind=fold .*\n", ""))
        self.refused(self.change(r"^RESULT counts T=16 phase=\"zero-check\" .*\n", ""))

    def test_a_line_twice_with_other_figures(self):
        line = re.search(r"^RESULT sizes T=16 .*$", self.text, re.M).group(0)
        self.refused(self.text.replace(line, line + "\n" + line.replace("proof_bytes=", "proof_bytes=1"), 1))

    def test_a_stage_that_is_not_a_difference(self):
        self.refused(self.change(r"(^RESULT guest stop=3 [^\n]*gas_of_stage=)(\d+)", lambda m: m.group(1) + str(int(m.group(2)) + 1)))

    def test_a_unit_that_is_not_its_runs_difference(self):
        self.refused(self.change(r"(^RESULT unit kind=fold [^\n]*gas_per_unit=)([\d.]+)", r"\g<1>1.000"))

    def test_a_tamper_case_not_refused(self):
        self.refused(self.change(r"^(RESULT tamper case=5 row=3 )refused=yes exit=1", r"\1refused=NO exit=0"))

    def test_a_proof_for_another_r(self):
        self.refused(self.change(r"(^RESULT prove T=1024 [^\n]* R=)([0-9a-f])", lambda m: m.group(1) + ("1" if m.group(2) != "1" else "2")))


if __name__ == "__main__":
    unittest.main()
