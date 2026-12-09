#!/usr/bin/env python3
"""Tests of model/fidelity_gate.py, roadmap item 4: its sign-flip test against a plain enumeration, the bar and the
states of FI-5 and FI-6 and the grades of FM-1 to FM-7 on rows made up here, and its record: --check passes on
research/runs/fidelity-gate.md and fails on a copy with one count changed. No number made up here is a measurement.

Run: python3 -I tests/fidelity/test_fidelity_gate.py
"""
import io
import itertools
import os
import random
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from fractions import Fraction

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(ROOT, "model"))
import fidelity_gate as g  # noqa: E402

RECORD = os.path.join(ROOT, "research", "runs", "fidelity-gate.md")
SETTINGS = {"ALPHA": ["0.05"], "EXACT_UP_TO": ["20"], "SLOTS": ["1"], "SAME": ["15", "of", "15"]}


def plain(d):
    """The share of sign vectors whose signed sum is at least sum(d), by listing them all."""
    hits = sum(sum(s * x for s, x in zip(signs, d)) >= sum(d) for signs in itertools.product((1, -1), repeat=len(d)))
    return Fraction(hits, 2 ** len(d))


def scores(row, damaged=None, rerun=512):
    """A made-up rung of n prompts: the row, three honest controls and two damaged ones."""
    n = len(row)
    damaged = damaged or {"d1": [1] * n, "d2": [0] * n}
    out = {"laptop": ("row", "intgpt2-greedy", list(row)), "sessions": ("row", "claimed-outputs", list(row)),
           "rerun": ("honest", "rerun", [rerun] * n), "q8": ("honest", "quantize:Q8_0", [40] * n),
           "q4": ("honest", "quantize:Q4_K_M", [30] * n)}
    for name, s in damaged.items():
        out[name] = ("damaged", "drop_blocks", list(s))
    return out


class Test(unittest.TestCase):
    def test_the_gray_code_gives_what_listing_every_vector_gives(self):
        rng = random.Random(4)
        for n in range(1, 11):
            for _ in range(20):
                d = [rng.choice((0, 0, 1, -1, 3, -7, 12, 512, -512)) for _ in range(n)]
                self.assertEqual(g.p_value(d, 20), plain(d), d)

    def test_the_ends_of_the_test(self):
        self.assertEqual(g.p_value([5] * 15, 20), Fraction(1, 2 ** 15))   # only the all-plus vector
        self.assertEqual(g.p_value([0] * 15, 20), 1)                       # every vector ties
        self.assertEqual(g.p_value([-5] * 15, 20), 1)
        with self.assertRaises(SystemExit):                                # no random draws here
            g.p_value([1] * 21, 20)

    def test_the_bar_is_the_highest_damaged_control_that_every_honest_one_is_above(self):
        r = g.work(scores([300] * 10), SETTINGS)
        self.assertEqual(r["bar"][0], "d1")
        self.assertFalse(r["tie"])
        # a damaged control above the 4-bit copy on most prompts cannot be the bar, whatever its mean
        r = g.work(scores([300] * 10, {"d1": [35] * 9 + [0], "d2": [0] * 10}), SETTINGS)
        self.assertEqual(r["bar"][0], "d2")
        # two damaged controls of the same mean: the first, and the tie is said
        r = g.work(scores([300] * 10, {"d1": [2] * 10, "d2": [2] * 10}), SETTINGS)
        self.assertEqual((r["bar"][0], r["tie"]), ("d1", True))
        # no damaged control below every honest one: no bar, FIDELITY undecided
        r = g.work(scores([300] * 10, {"d1": [45] * 10}), SETTINGS)
        self.assertIsNone(r["bar"])
        self.assertEqual(r["rows"]["laptop"]["state"], "undecided")

    def test_the_states_of_fi_6(self):
        self.assertEqual(g.work(scores([300] * 10), SETTINGS)["rows"]["laptop"]["state"], "held")
        self.assertEqual(g.work(scores([0] * 10, {"d1": [5] * 10}), SETTINGS)["rows"]["laptop"]["state"], "failed")
        self.assertEqual(g.work(scores([1] * 10), SETTINGS)["rows"]["laptop"]["state"], "undecided")

    def test_the_grades_of_fm_1_to_fm_7(self):
        def word(row, policy="exact match", slots="1"):
            r = g.work(scores(row), dict(SETTINGS, SLOTS=[slots]))
            return g.grade(r["rows"]["laptop"], policy, r["slots"])
        self.assertEqual(word([500] * 10), ("Met", "FM-5"))                    # above T_green = 276
        self.assertEqual(word([500] * 10, slots="2"), ("Mostly met", "FM-6"))  # green needs one request at a time
        self.assertEqual(word([100] * 10), ("Mostly met", "FM-6"))             # above T_upper = 35 only
        self.assertEqual(word([20] * 10), ("Partly met", "FM-7"))              # above the bar only
        self.assertEqual(word([500] * 10, policy="top-k"), ("Partly met", "FM-3"))
        self.assertEqual(word([0] * 10), ("Failed", "FM-1"))
        self.assertEqual(word([1] * 10), ("Not decided", "FM-2"))

    def test_the_record_holds_and_a_changed_count_is_refused(self):
        out = subprocess.run([sys.executable, "-I", os.path.join(ROOT, "model", "fidelity_gate.py"), "--check"],
                             capture_output=True, text=True)
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("FIDELITY held", out.stdout)
        self.assertIn("the petal: Mostly met (FM-6", out.stdout)
        text = open(RECORD, encoding="utf-8").read()
        line = next(l for l in text.splitlines() if l.startswith("SCORES sessions "))
        with tempfile.TemporaryDirectory() as tmp:
            for changed in (line.replace(" 302 ", " 301 ", 1), line):
                copy = os.path.join(tmp, "record.md")
                with open(copy, "w", encoding="utf-8") as f:
                    f.write(text.replace(line, changed, 1) if changed != line else text + "\n" + line + "\n")
                out = subprocess.run([sys.executable, "-I", os.path.join(ROOT, "model", "fidelity_gate.py"), copy,
                                      "--check"], capture_output=True, text=True)
                self.assertEqual(out.returncode, 1, out.stdout)

    def test_the_record_needs_its_lines(self):
        text = open(RECORD, encoding="utf-8").read()
        with tempfile.TemporaryDirectory() as tmp:
            for gone in ("SAME ", "SLOTS ", "SCORES laptop "):
                copy = os.path.join(tmp, "record.md")
                with open(copy, "w", encoding="utf-8") as f:
                    f.write("\n".join(l for l in text.splitlines() if not l.startswith(gone)))
                with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
                    g.read(copy)


if __name__ == "__main__":
    unittest.main()
