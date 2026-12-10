#!/usr/bin/env python3
"""Tests of model/m17_block.py: on the record of milestone M17, the rounds section 4 counts for one block and the
guest's public values; on copies of the record changed in a temporary file, each change refused: a swap-out during
a run of the exit test, a tamper case not refused, a slice's guest program other than M15's after Q35, public values
with another R, a stage of the guest missing, a line twice with other figures. The changed copies say in their first
line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m17_block.py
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
import m17_block as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m17_block.py from the record of M17: no number here is a measurement\n"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rec = s.parse(s.DEFAULT_RECORD)
        cls.r = s.check(cls.rec, s.DEFAULT_RECORD)

    def test_section_4_counts_11_rounds_a_doubling_of_positions(self):
        # Eight domains a block, two of them twice, of sides that grow with the positions; the scores' twice.
        rounds = {t: sum(n * h for _, n, h in s.section4_rounds(t)) for t in (16, 128, 1024)}
        self.assertEqual(rounds, {16: 131, 128: 164, 1024: 197})

    def test_the_public_values_are_the_proofs(self):
        for t in s.SIZES:
            params, r, c = s.public(self.rec["public"][t]["public_values"])
            self.assertEqual((params[:4], 1 << params[6], r, c), (s.GPT2, t, self.r, self.rec["claim"][t]["C"]))

    def test_the_guest_stages_add_up_to_its_total(self):
        for t in s.SIZES:
            g = self.rec["guest"][t]
            self.assertEqual(sum(int(x["gas_of_stage"]) for x in g), int(g[-1]["gas"]))

    def test_the_script_runs(self):
        with redirect_stdout(io.StringIO()) as out:
            s.main([s.DEFAULT_RECORD])
        self.assertIn("== 6. the tamper cases", out.getvalue())


class Changed(unittest.TestCase):
    def refused(self, change):
        changed = change(text())
        self.assertNotEqual(changed, text(), "the change changed nothing")
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + changed)
            path = f.name
        try:
            with self.assertRaises(SystemExit):
                s.check(s.parse(path), path)
        finally:
            os.unlink(path)

    def test_a_swap_out_during_a_run(self):
        def change(t):
            m = re.search(r"RESULT swapouts T=128 when=after pages=(\d+)", t)
            return t.replace(m.group(0), f"RESULT swapouts T=128 when=after pages={int(m.group(1)) + 1}", 1)
        self.refused(change)

    def test_a_tamper_case_not_refused(self):
        self.refused(lambda t: re.sub(r"(RESULT block_tamper case=5 name=\"[^\"]*\") refused=yes", r"\1 refused=NO",
                                      t, count=1))

    def test_another_slice_program(self):
        self.refused(lambda t: re.sub(r"(RESULT program bytes=\d+ sha256=)[0-9a-f]", r"\g<1>0", t, count=1)
                     if not re.search(r"RESULT program bytes=\d+ sha256=0", t) else
                     re.sub(r"(RESULT program bytes=\d+ sha256=)[0-9a-f]", r"\g<1>1", t, count=1))

    def test_public_values_with_another_r(self):
        def change(t):
            m = re.search(r"RESULT block_guest public_values=([0-9a-f]+)", t)
            v = m.group(1)
            k = 2 * 8 * s.PARAMS
            flipped = v[:k] + ("0" if v[k] != "0" else "1") + v[k + 1:]
            return t.replace(m.group(0), f"RESULT block_guest public_values={flipped}", 1)
        self.refused(change)

    def test_a_stage_of_the_guest_missing(self):
        self.refused(lambda t: re.sub(r"RESULT block_guest T=16 stop=4 [^\n]*\n", "", t, count=1))

    def test_a_line_twice_with_other_figures(self):
        def change(t):
            m = re.search(r"RESULT block_claim T=16 [^\n]*", t)
            return t.replace(m.group(0), m.group(0) + "\n" + m.group(0).replace("accepted=yes", "accepted=no"), 1)
        self.refused(change)


if __name__ == "__main__":
    unittest.main()
