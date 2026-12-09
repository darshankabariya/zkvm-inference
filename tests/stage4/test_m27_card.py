#!/usr/bin/env python3
"""Tests of model/m27_card.py, the figures of milestone M27's records, on records made up here with the builders of
tests/stage4/test_m26_card.py: an exit test built for the machine's own CPU whose trees took 16 states of the
permutation a call, without the run `single`, and, in place of M26's exit test, another made-up record with the
same parts and other times of the witness's cells.

Every time is made up; the table of the two exit tests and the cells' time outside their parts are worked out here
by hand and compared with what the script prints. The records say in their first line that they are made up; no
number of them is a measurement.

Run: python3 -I tests/stage4/test_m27_card.py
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
sys.path.insert(0, HERE)
import m27_card as m  # noqa: E402
import test_m20_card as base  # noqa: E402
import test_m25_h200 as t25  # noqa: E402
import test_m26_card as t26  # noqa: E402


class Figures(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.before, self.ledger = m.BEFORE, m.M26.LEDGER
        # In place of M26's exit tests: 80 s of witness and 120 s of proof, with the cells' parts of test_m26_card.
        made = {w: self.path(t26.record(card=t26.exit_lines(w, witness=80.0, proof=120.0), word=w), f"m26-{w}.md")
                for w in ("L40S", "H200")}
        m.BEFORE = {w: (made[w], "M26") for w in made}
        m.M26.LEDGER = [made["L40S"], os.path.join(self.tmp.name, "record.md")]

    def tearDown(self):
        m.BEFORE, m.M26.LEDGER = self.before, self.ledger
        self.tmp.cleanup()

    def path(self, text, name="record.md"):
        p = os.path.join(self.tmp.name, name)
        with open(p, "w", encoding="utf-8") as f:
            f.write(text)
        return p

    def run_main(self, *args):
        out = io.StringIO()
        with redirect_stdout(out):
            code = m.main(list(args))
        return code, out.getvalue()

    def test_the_two_exit_tests_and_the_cells_outside_their_parts(self):
        code, out = self.run_main(self.path(t26.record(runs={})))
        self.assertEqual(code, 0)
        total = base.WITNESS_S + base.PROOF_S + base.SP1_S
        self.assertIn("== M27's exit test, roadmap item 20 (", out)
        self.assertIn(f"in all {total:.3f} s (measured), over {base.SERVING_L40S:.6f} GPU-seconds", out)
        self.assertIn("M26's exit test, on another machine with an L40S: 200.000 s and 63.125 s, 263.125 s", out)
        self.assertNotIn("a state at a time", out)             # no run single in this record, and none asked for
        self.assertIn("| Part | M26 | M27 | M27 over M26 |", out)
        self.assertIn("| witness: the cells and the products' outputs | 40.000 s | 20.625 s | 0.516 |", out)
        self.assertIn(f"| in all | 263.125 s | {total:.3f} s | {total / 263.125:.3f} |", out)
        # The cells: 20.625 s here and 40 s before, the longest part 11 s in both.
        self.assertIn("The whole took 20.625 s: 9.625 s more than its longest part", out)
        self.assertIn("in M26's exit test: the longest the head 11.000 s, their sum 27.500 s, the whole 40.000 s, "
                      "29.000 s more than its longest part", out)
        self.assertIn("not met on this L40S", out)
        # Two machines of 45 minutes, M26's and this one: 1.500 GPU-hours of the ceiling of 3.
        self.assertIn(": 1.500 of the ceiling of 3, within it", out)

    def test_on_an_h200_the_serving_run_gives_the_measured_multiple(self):
        code, out = self.run_main(self.path(t26.record(runs={}, word="H200", serving=t25.serving_lines())))
        self.assertEqual(code, 0)
        b = 82.0 / 8192
        total = base.WITNESS_S + base.PROOF_S + base.SP1_S
        self.assertIn("M26's exit test, on another machine with an H200", out)
        self.assertIn(f"{total:.3f} s over {b:.6f} GPU-seconds: {total / b:,.0f} times serving (derived)", out)

    def test_a_build_without_the_flag_is_refused_and_no_record_is_said(self):
        with self.assertRaises(SystemExit) as e:
            self.run_main(self.path(t26.record(runs={}, card=t26.exit_lines(flags="-C opt-level=3"))))
        self.assertIn("the build's flags are not", str(e.exception))
        code, out = self.run_main(os.path.join(self.tmp.name, "none.md"))
        self.assertEqual(code, 0)
        self.assertIn("no record yet", out)


if __name__ == "__main__":
    unittest.main()
