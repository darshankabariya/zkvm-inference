#!/usr/bin/env python3
"""Tests of model/m44_instruct.py and model/m44_bound.py on the record of milestone M44
(research/runs/M44-instruct-8b.md).

On the record, both scripts pass. The Instruct model's file is the size that SPEC-0005's layout gives. R's projected
time lies between the laptop's time times each control's ratio. No term of the bound is under 100 bits, and
SECURITY.md holds the bound's sentence.

On copies of the record, changed in a temporary file, each change is refused for its reason:
- GPT-2 124M's R not M32's;
- the weights file R was made on not the one the conversion wrote;
- the witness missing;
- a census line of the Instruct model not the base model's;
- a census line missing.

The fidelity part derives the benchmark's grade from made-up lines SCORE:
- replies equal to the reference's give 100 % and "Met";
- replies worse than the bar give "Failed".

The changed copies say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m44.py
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
import m44_bound as b  # noqa: E402
import m44_instruct as m  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m44.py from the record of M44: no number here is a measurement\n"


def text():
    with open(m.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def changed(t):
    f = tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8")
    f.write(MADE_UP + t)
    f.close()
    return f.name


class Instruct(unittest.TestCase):
    def run_on(self, path):
        with redirect_stdout(io.StringIO()) as buf:
            m.report(path)
        return buf.getvalue()

    def refused(self, t, why):
        path = changed(t)
        try:
            with self.assertRaises(SystemExit) as e, redirect_stdout(io.StringIO()):
                m.report(path)
            self.assertIn(why, str(e.exception))
        finally:
            os.unlink(path)

    def test_the_record_passes(self):
        out = self.run_on(m.DEFAULT_RECORD)
        self.assertIn("file: 8,038,383,436 bytes", out)
        self.assertIn("projected: 669 to 728 s", out)
        self.assertEqual(m.M31.file_bytes(m.M31.description_sizes(m.DESC)), 8_038_383_436)

    def test_a_control_not_m32s(self):
        t = text().replace("R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777",
                           "R=" + "0" * 64, 1)
        self.refused(t, "GPT-2 124M: the laptop's R is not the one M32's machine made")

    def test_r_of_another_file(self):
        t = text().replace("160e55c916cf2321b0b3beeeca144e6012083dbe664c653488ea4bca12bfa5d5  out/",
                           "1" * 64 + "  out/", 1)
        self.refused(t, "the file R was made on is not the one the conversion wrote")

    def test_no_witness(self):
        t = re.sub(r"^RESULT model_witness_alone .*\n", "", text(), flags=re.M)
        self.refused(t, "no witness of the request of 16 + 16 tokens")

    def fidelity(self, row, bar):
        """Made-up counts: the row's replies `row` of 100 fresh positions matched, the controls fixed."""
        lines = [MADE_UP]
        sets = {"zkvm-inference": row, "reference-2": [100] * 15, "q8_0": [98] * 15, "q4_k_m": [87] * 15,
                "q3_k_s": bar, "q2_k": [60] * 15}
        for s, rows in sets.items():
            src = "laptop" if s == "zkvm-inference" else "benchmark"
            for i, k in enumerate(rows):
                lines.append(f"SCORE source={src} set={s} prompt={i} fresh_matches={k} fresh=100 matches={k + 300} "
                             f"positions=512\n")
        path = changed("".join(lines))
        try:
            with redirect_stdout(io.StringIO()) as buf:
                m.fidelity(path)
            return buf.getvalue()
        finally:
            os.unlink(path)

    def test_fidelity_met(self):
        out = self.fidelity([100] * 15, [74] * 15)
        self.assertIn("grade (section 8.4): Met", out)
        self.assertIn("= 100.000 %", out)

    def test_fidelity_failed(self):
        out = self.fidelity([50] * 15, [74] * 15)
        self.assertIn("grade (section 8.4): Failed", out)

    def test_fidelity_mostly_met(self):
        out = self.fidelity([97, 98, 99] * 5, [74] * 15)
        self.assertIn("grade (section 8.4): Mostly met", out)


class Bound(unittest.TestCase):
    def test_the_record_passes(self):
        out, sentence, ok = b.report(b.RECORD)
        self.assertTrue(ok)
        self.assertIn("terms under 100: none", out)
        self.assertIn("Q x 2^-100.25 + Q^2 x 2^-247.9 + e_SP1", sentence)
        with open(b.SECURITY, encoding="utf-8") as f:
            self.assertIn(sentence, " ".join(f.read().split()))

    def refused(self, t, why):
        path = changed(t)
        try:
            with self.assertRaises(SystemExit) as e:
                b.report(path)
            self.assertIn(why, str(e.exception))
        finally:
            os.unlink(path)

    def test_the_instruct_census_not_the_bases(self):
        t = text()
        i = t.index("RESULT census description=descriptions/llama-3.1-8b-instruct.txt")
        j = t.index("domains=", i)
        t = t[:j] + "domains=999" + t[t.index(" ", j):]
        self.refused(t, "census and its Instruct's differ")

    def test_a_census_line_missing(self):
        t = re.sub(r"^RESULT census description=descriptions/llama-3.1-8b.txt T=1024 log_r=9 log_e=20 .*\n", "",
                   text(), flags=re.M)
        self.refused(t, "is not at each number of exceptions")


if __name__ == "__main__":
    unittest.main(verbosity=1)
