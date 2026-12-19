#!/usr/bin/env python3
"""Tests of model/m41_batching.py: on the record of milestone M41's laptop part (research/runs/M41-laptop.md) and
M38's record on one H200, the checks pass and the figures hold: the serial sums of each request, M38's step over them
within the stated margin, the goal met at GPT-2 124M in both cases, the fix removing time at every request. On copies
of the records changed in a temporary file, each change refused: the counts not the same before and after, the claims
by log not the claims, the units not the long claims and the blocks, a run without the first run's words, a run at
another setting, a run of the bench on another description, a part missing, the census not the same before and after,
M38's steps no longer within the margin over the serial sums. The changed copies say in their first line that they
are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m41_batching.py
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
import m41_batching as m  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m41_batching.py from a record: no number here is a measurement\n"


def text(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def section(t, title):
    """The span of `## title` in the text."""
    a = t.index(f"\n## {title}\n")
    b = t.find("\n## ", a + 1)
    return a, (len(t) if b < 0 else b)


def change(t, title, pattern, new, count=1):
    """The text with the first `count` matches of `pattern` in its section `## title` replaced by `new`."""
    a, b = section(t, title)
    got, n = re.subn(pattern, new, t[a:b], count=count, flags=re.M)
    assert n == count, (title, pattern, n)
    return t[:a] + got + t[b:]


class Figures(unittest.TestCase):
    def run_on(self, record_text, m38_text=None):
        """The script's figures and report on a made-up copy of the record (and of M38's record, if given)."""
        with tempfile.TemporaryDirectory() as box:
            path = os.path.join(box, "M41-laptop.md")
            with open(path, "w", encoding="utf-8") as f:
                f.write(MADE_UP + record_text)
            saved = m.M38_RECORD
            try:
                if m38_text is not None:
                    m.M38_RECORD = os.path.join(box, "M38-h200.md")
                    with open(m.M38_RECORD, "w", encoding="utf-8") as f:
                        f.write(MADE_UP + m38_text)
                f = m.figures(path)
                with redirect_stdout(io.StringIO()):
                    m.report(f)
                return f
            finally:
                m.M38_RECORD = saved

    def refused(self, record_text, why, m38_text=None):
        with self.assertRaises(SystemExit) as e:
            self.run_on(record_text, m38_text)
        self.assertIn(why, str(e.exception))

    def test_the_record_holds_and_its_figures(self):
        f = m.figures(m.RECORD)
        with redirect_stdout(io.StringIO()):
            m.main(["m41_batching.py"])
        s = {k: round(v[0] / 1e4) / 100 for k, v in f["counts"].items()}
        self.assertEqual(s, {"gpt2-16": 75.92, "gpt2-512": 109.86, "llama-1b": 27.11, "llama-8b": 21.02})
        self.assertEqual([v[1] for v in f["counts"].values()], [23, 230, 934, 2925])
        q1, q2 = f["q"]
        self.assertLessEqual(abs(q2 / q1 - 1), m.MODEL_WITHIN)
        self.assertAlmostEqual(f["u"], 4.74e-12, delta=0.01e-12)
        for case in f["cases"]:
            for key, _, _ in m.REQUESTS:
                p = f["proj"][case, key]
                self.assertLess(p["after"], p["before"], (case, key))
                self.assertGreater(p["removed"], 0, (case, key))
            # The fitted model gives M38's two measured steps.
            self.assertAlmostEqual(f["proj"][case, "gpt2-16"]["before"], f["m38"]["16"]["lap"], places=6)
            self.assertAlmostEqual(f["proj"][case, "gpt2-512"]["before"], f["m38"]["512"]["all_lap"], places=6)
            g = f["goal"][case]
            self.assertLess(g["16_all"], f["m38"]["16"]["off"])
            self.assertLess(g["512_all"], f["m38"]["512"]["off"])
            self.assertLess(g["512_n"], f["m38"]["512"]["off"])
            self.assertTrue(0.05 < f["check"][case] < 0.3, f["check"][case])

    def test_changed_copies_are_refused(self):
        t = text(m.RECORD)
        before, after = "The bench before the fix", "The bench after the fix"
        cases = [
            (change(t, after, r"(card_batching_shape [^\n]*part=request [^\n]* columns=)(\d+)", r"\g<1>9999"),
             "the counts are not the same before and after the fix"),
            (change(t, before, r"(card_batching_logs [^\n]*claims_by_log=\d+:)(\d+)", r"\g<1>999"),
             "the claims by log do not give the claims"),
            (change(t, before, r"(card_batching_shape [^\n]* units=)(\d+)", r"\g<1>1"),
             "the units are not the long claims"),
            (change(t, after, r"(card_batching [^\n]* run=2 [^\n]*same_as_first=)yes", r"\g<1>no"),
             "a run did not give the first run's words"),
            (change(t, before, r"(card_batching [^\n]*setting=)all", r"\g<1>off"),
             "not the setting all on the host's table"),
            (change(t, before, r"^\$ DESCRIPTION=descriptions/llama-3\.2-1b\.txt", "$ DESCRIPTION=descriptions/gemma-3-270m.txt"),
             "is not the bench on descriptions/llama-3.2-1b.txt"),
            (change(t, after, r"^RESULT card_batching_logs [^\n]*part=R [^\n]*\n", ""),
             "lacks its shape, its logs or its runs"),
            (change(t, "The census of Llama 3.1 8B's request, before and after",
                    r"(phase=batching_request bytes=)(\d+)", r"\g<1>1"),
             "is not the same before and after the fix"),
        ]
        for changed, why in cases:
            with self.subTest(why=why):
                self.refused(changed, why)

    def test_m38s_steps_off_the_serial_sums_are_refused(self):
        t, h = text(m.RECORD), text(m.M38_RECORD)
        # One request's step of M38's session with every block held 2 s longer: its mean over the serial sums moves
        # about 5 %, outside the margin.
        changed = change(h, "The session with every block held",
                         r"(RESULT card_host T=1024 piece=28 part=\"batching: the claims' tables\" seconds=)11\.895",
                         r"\g<1>13.895")
        self.refused(t, "the serial sums are not the step", changed)


if __name__ == "__main__":
    unittest.main()
