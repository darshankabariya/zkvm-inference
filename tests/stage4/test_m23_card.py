#!/usr/bin/env python3
"""Tests of model/m23_card.py, the figures of roadmap item 17's record, on records made up here with the builders of
tests/stage4/test_m20_card.py and test_m22_card.py: an exit test the card's way, a run `host` on the same machine
with the same parts, and a run `card-profile`.

Every time is made up; the table of the two ways, part by part, and what is left on the CPUs are worked out here by
hand and compared with what the script prints. Then the record's rules, each broken in a copy and refused. The
records say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m23_card.py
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
import m23_card as m  # noqa: E402
import test_m20_card as base  # noqa: E402
import test_m22_card as t22  # noqa: E402

# M20's way on the made-up machine: the witness's four parts and the proof's two phases, as the exit test names them.
OLD_WITNESS = (("the forward pass of crates/model", 10.0), ("the cells and the products' outputs", 21.0),
               ("the uses of the tables' rows", 80.0), ("the table of exceptions", 9.0))
OLD_PHASES = {"commitment of the request": (150.0, {}), "lookup arguments": (60.0, {})}


def host_run(witness=OLD_WITNESS, phases=OLD_PHASES):
    total = sum(s for _, s in witness)
    lines = [x for x in t22.run_lines("host", witness=(total, {}), phases=phases) if "card_witness" not in x]
    return [f'RESULT card_witness T=1024 piece=28 part="{p}" seconds={s:.3f}' for p, s in witness] + lines


def record(runs=None, card=None):
    runs = {"host": host_run(), "card-profile": t22.run_lines("card-profile")} if runs is None else runs
    return t22.record(runs=runs, card=card)


class Figures(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()

    def tearDown(self):
        self.tmp.cleanup()

    def path(self, text):
        p = os.path.join(self.tmp.name, "record.md")
        with open(p, "w", encoding="utf-8") as f:
            f.write(text)
        return p

    def run_main(self, *args):
        out = io.StringIO()
        with redirect_stdout(out):
            code = m.main(list(args))
        return code, out.getvalue()

    def refused(self, text, why):
        with self.assertRaises(SystemExit) as e:
            self.run_main(self.path(text))
        self.assertIn(why, str(e.exception))

    def test_the_two_ways_part_by_part_worked_out_by_hand(self):
        code, out = self.run_main(self.path(record()))
        self.assertEqual(code, 0)
        # The exit test's parts are test_m20_card's: the witness 41.25 s in 1/4, 1/2, 1/8, 1/8; the proof 97.5 s in halves.
        self.assertIn("| witness: the forward pass of crates/model | 10.000 s | 10.312 s | 1.031 |", out)
        self.assertIn("| witness: the uses of the tables' rows | 80.000 s | 5.156 s | 0.064 |", out)
        self.assertIn("| proof: commitment of the request | 150.000 s | 48.750 s | 0.325 |", out)
        self.assertIn("| proof: lookup arguments | 60.000 s | 48.750 s | 0.812 |", out)
        self.assertIn(f"| the witness and the proof | 330.000 s | 138.750 s | {138.75 / 330:.3f} |", out)
        # Most lost: the commitment 101.25 s, the rows' uses 74.844 s, the lookup arguments 11.25 s, the cells 0.375 s.
        self.assertIn("the four parts that lost most: proof: commitment of the request 101.250 s less; witness: the "
                      "uses of the tables' rows 74.844 s less; proof: lookup arguments 11.250 s less; ", out)
        self.assertIn("in all 191.250 s less", out)
        total = base.WITNESS_S + base.PROOF_S + base.SP1_S
        self.assertIn(f"in all {total:.3f} s (measured), over {base.SERVING_L40S:.6f} GPU-seconds", out)
        self.assertIn(f"{total / base.SERVING_L40S:,.0f} times serving (derived), within the goal of 10,000", out)
        self.assertIn("the proof is NOT M20's byte for byte", out)      # a made-up SHA-256
        self.assertIn("not met on this L40S", out)

    def test_what_is_left_on_the_cpus_is_the_profiled_runs_time_outside_the_table(self):
        code, out = self.run_main(self.path(record()))
        self.assertEqual(code, 0)
        # test_m22_card's profiled run: 126.5 s; the card's work 53 s and the moving 11.3125 s (worked out there).
        host = 126.5 - (8 + 11.75 + 4.5 + 5 + 15.5 + 1.75 + 3.5) - (4.5 + 1.625 + 0.25 + 0.875 + 0.0625)
        self.assertIn(f"{host:.3f} s outside the table, {host / 126.5 * 100:.1f} % of that run", out)
        self.assertIn("zero-checks 23.625 s", out)
        self.assertIn("products 4.500 s", out)
        sp1 = base.SP1_S / (base.WITNESS_S + base.PROOF_S + base.SP1_S) * 100
        self.assertIn(f"SP1's step is {sp1:.1f} % of the exit test's", out)

    def test_each_rule_broken_is_refused(self):
        ok = {"host": host_run(), "card-profile": t22.run_lines("card-profile")}
        self.refused(record(runs={"card-profile": ok["card-profile"]}), "no run host")
        self.refused(record(runs={"host": ok["host"]}), "no run card-profile")
        self.refused(record(runs={**ok, "host": host_run(witness=OLD_WITNESS[:3])}), "do not name the same parts")
        self.refused(record(card=[x.replace("lay=card", "lay=host") for x in t22.main_lines()]),
                     "did not read the lookups' inputs on the card")
        self.refused(base.record(card=[x.replace("table=card", t22.LAY) if x.startswith("RESULT card_prove") else x
                                       for x in base.card_lines("H200")], word="H200"), "not on the H200")

    def test_without_a_record_it_says_so(self):
        code, out = self.run_main(os.path.join(self.tmp.name, "none.md"))
        self.assertEqual(code, 0)
        self.assertIn("no record yet", out)


if __name__ == "__main__":
    unittest.main()
