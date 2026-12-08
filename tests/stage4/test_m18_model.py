#!/usr/bin/env python3
"""Tests of model/m18_model.py: on the record of milestone M18, the claim's bytes encoded again from the request file
and R, the guest's public values, and the stages of the guest adding up; on copies of the record changed in a
temporary file, each change refused: a swap-out during a run of the exit test, a tamper case not refused, a block's
guest program other than M17's, public values with another reply token, a stage of the guest missing, a line twice
with other figures, a reply that is not the request file's. The changed copies say in their first line that they are
made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m18_model.py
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
import m18_model as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m18_model.py from the record of M18: no number here is a measurement\n"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rec = s.parse(s.DEFAULT_RECORD)
        cls.r, cls.q = s.check(cls.rec, s.DEFAULT_RECORD)

    def test_the_claim_is_section_10s_encoding(self):
        # Version 3, mode 2, R, the semantics identifier's length and bytes, one request, 16 and 16 tokens.
        c = s.claim_bytes(self.r, self.q)
        self.assertEqual(len(c), 4 + 4 + 32 + 4 + len(s.SEMANTICS) + 4 + 4 + 4 * 16 + 4 + 4 * 16)
        self.assertEqual(c[:8], bytes([3, 0, 0, 0, 2, 0, 0, 0]))
        self.assertEqual(c[8:40].hex(), self.r)
        self.assertEqual(c[-4:], self.q["reply"][-1].to_bytes(4, "little"))

    def test_the_public_values_begin_with_the_claim(self):
        c = s.claim_bytes(self.r, self.q)
        for piece in s.PIECES:
            v = bytes.fromhex(self.rec["public"][piece]["public_values"])
            self.assertEqual(v[:len(c)], c)
            self.assertEqual(len(v), len(c) + 32 + 8 * len(s.SIZES))

    def test_the_guest_stages_add_up_to_its_total(self):
        for piece in s.PIECES:
            g = self.rec["guest"][piece]
            self.assertEqual(sum(int(x["gas_of_stage"]) for x in g), int(g[-1]["gas"]))

    def test_the_script_runs(self):
        with redirect_stdout(io.StringIO()) as out:
            s.main([s.DEFAULT_RECORD])
        self.assertIn("== 7. the tamper cases", out.getvalue())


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
            m = re.search(r"RESULT swapouts run=piece24 when=after pages=(\d+)", t)
            return t.replace(m.group(0), f"RESULT swapouts run=piece24 when=after pages={int(m.group(1)) + 1}", 1)
        self.refused(change)

    def test_a_tamper_case_not_refused(self):
        self.refused(lambda t: re.sub(r"(RESULT model_tamper case=5 name=\"[^\"]*\") refused=yes", r"\1 refused=NO",
                                      t, count=1))

    def test_another_block_program(self):
        def change(t):
            m = re.search(r"RESULT block_program bytes=\d+ sha256=([0-9a-f])", t)
            new = "0" if m.group(1) != "0" else "1"
            return t.replace(m.group(0), m.group(0)[:-1] + new, 1)
        self.refused(change)

    def test_public_values_with_another_reply_token(self):
        def change(t):
            m = re.search(r"(RESULT model_guest public_values_bytes=\d+ [^\n]*public_values=)([0-9a-f]+)", t)
            v = m.group(2)
            k = 2 * (len(s.claim_bytes("00" * 32, s.request_file())) - 4)   # the last reply token's first byte
            flipped = v[:k] + ("0" if v[k] != "0" else "1") + v[k + 1:]
            return t.replace(m.group(0), m.group(1) + flipped, 1)
        self.refused(change)

    def test_a_stage_of_the_guest_missing(self):
        self.refused(lambda t: re.sub(r"RESULT model_guest T=32 stop=4 [^\n]*\n", "", t, count=1))

    def test_a_line_twice_with_other_figures(self):
        def change(t):
            m = re.search(r"RESULT model_claim T=32 piece=24 [^\n]*", t)
            return t.replace(m.group(0), m.group(0) + "\n" + m.group(0).replace("accepted=yes", "accepted=no"), 1)
        self.refused(change)

    def test_a_reply_not_the_request_files(self):
        self.refused(lambda t: re.sub(r"(RESULT model_claim T=32 piece=26 [^\n]*)reply_equal_request=yes",
                                      r"\1reply_equal_request=no", t, count=1))


if __name__ == "__main__":
    unittest.main()
