#!/usr/bin/env python3
"""Tests of model/m28_general.py: on the record of milestone M28's comparison, the checks pass and the stop rule is
read from the ratios; on copies of the record changed in a temporary file, each change refused: R not the same root
in both builds, R after not made by streaming, a swap-out during a full request, another C in one build, the guest
after with another description's SHA-256, the program after not the recorded one, a stage of a guest missing. A
request made 10 % slower in a copy is not refused: it is reported over the line. The parameters the script counts
from the three descriptions are held to the counts it gave when the descriptions were written. The changed copies
say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m28_general.py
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
import m28_general as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m28_general.py from the record of M28: no number here is a measurement\n"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def in_step(t, build, step, pattern, new):
    """The record with `pattern` replaced by `new` in the first line after the marker of (build, step) that has it."""
    marker = f"RESULT m28_step build={build} step={step}\n"
    i = t.index(marker) + len(marker)
    m = re.compile(pattern).search(t, i)
    assert m is not None, (build, step, pattern)
    return t[:m.start()] + new + t[m.end():]


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.runs, cls.swap = s.parse(s.DEFAULT_RECORD)
        cls.out = s.check(cls.runs, cls.swap)

    def test_both_builds_made_the_same_r_and_the_same_cs(self):
        rb, ra = self.out["root"][0], self.out["root"][1]
        self.assertEqual(rb["R"], ra["R"])
        self.assertEqual(ra["streamed"], "yes")
        cs = {c["C"] for b in s.BUILDS for _, c, _ in self.out["small"][b]}
        self.assertEqual(len(cs), 1)

    def test_the_ratios_are_after_over_before(self):
        for name, (b, a, r) in s.derive(self.out).items():
            self.assertAlmostEqual(r, a / b, places=12, msg=name)
        self.assertEqual(len(s.derive(self.out)), 6)

    def test_the_report_states_the_rule(self):
        with redirect_stdout(io.StringIO()) as buf:
            met = s.report(self.out, s.DEFAULT_RECORD)
        self.assertIn("the stop rule is", buf.getvalue())
        self.assertEqual(met, all(r <= s.LIMIT for _, _, r in s.derive(self.out).values()))

    def test_the_larger_sizes_are_made_by_streaming(self):
        rows = s.scale(self.runs, self.swap, (self.out["root"][1], self.out["root"][3]))
        self.assertEqual([int(line["log_n"]) for _, line, _ in rows], [27, 31, 33])

    def test_the_parameters_counted_from_the_descriptions(self):
        self.assertEqual(s.described_parameters("gemma-3-270m"), 268_098_176)
        self.assertEqual(s.described_parameters("llama-3.2-1b"), 1_235_814_400)
        self.assertEqual(s.described_parameters("llama-3.1-8b"), 8_030_261_248)


class Changed(unittest.TestCase):
    def refused(self, t):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            path = f.name
        try:
            with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
                runs, swap = s.parse(path)
                s.check(runs, swap)
                s.scale(runs, swap, (runs[("after", "root")]["model_root"][0], {}))
        finally:
            os.unlink(path)

    def test_r_not_the_same_root(self):
        self.refused(in_step(text(), "after", "root", r"R=[0-9a-f]{8}", "R=00000000"))

    def test_r_after_not_streamed(self):
        self.refused(in_step(text(), "after", "root", r" streamed=yes", " streamed=no"))

    def test_a_swap_during_a_full_request(self):
        t = text()
        m = re.search(r"RESULT swapouts run=full-after when=after pages=(\d+)", t)
        self.refused(t[:m.start(1)] + str(int(m.group(1)) + 1) + t[m.end(1):])

    def test_another_c_in_one_build(self):
        self.refused(in_step(text(), "after", "small2", r" C=[0-9a-f]{8}", " C=00000000"))

    def test_the_guest_after_with_another_description(self):
        self.refused(in_step(text(), "after", "guest32", r"description_sha256=[0-9a-f]{8}", "description_sha256=00000000"))

    def test_the_program_after_not_the_recorded_one(self):
        self.refused(in_step(text(), "after", "program", r"sha256=[0-9a-f]{8}", "sha256=00000000"))

    def test_a_stage_of_a_guest_missing(self):
        t = text()
        marker = "RESULT m28_step build=before step=guest1024\n"
        i = t.index(marker)
        m = re.compile(r"RESULT model_guest T=1024 stop=3 [^\n]*\n").search(t, i)
        self.refused(t[:m.start()] + t[m.end():])

    def test_a_larger_size_not_streamed(self):
        self.refused(in_step(text(), "after", "scale33", r" streamed=yes", " streamed=no"))

    def test_a_slower_request_is_over_the_line_not_refused(self):
        t = text()
        p = in_step(t, "after", "full", r"request_s=([0-9.]+)", "request_s=PLACE")
        old = float(re.search(r"request_s=([0-9.]+)", t[t.index("RESULT m28_step build=after step=full\n"):]).group(1))
        t = p.replace("request_s=PLACE", f"request_s={old * 1.10:.3f}")
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            path = f.name
        try:
            out = s.check(*s.parse(path))
            with redirect_stdout(io.StringIO()) as buf:
                met = s.report(out, path)
            self.assertFalse(met)
            self.assertIn("OVER THE LINE", buf.getvalue())
        finally:
            os.unlink(path)


if __name__ == "__main__":
    unittest.main()
