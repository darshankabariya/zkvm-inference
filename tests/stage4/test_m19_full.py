#!/usr/bin/env python3
"""Tests of model/m19_full.py: on the record of milestone M19, the claim's bytes of the full request encoded again
from the request file and R, the guest's public values on both requests, and the stages of the guest adding up; on
copies of the record changed in a temporary file, each change refused: a swap-out during the full request, a tamper
case not refused, a slice's guest program other than M15's, public values with another reply token, a stage of the
guest missing, a line twice with other figures, a reply that is not the request file's, the full request's cells
held in memory rather than in mapped files, no domain cut at the small piece. The changed copies say in their first
line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m19_full.py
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
import m19_full as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m19_full.py from the record of M19: no number here is a measurement\n"
FULL = f"T={s.FULL_T} piece={s.FULL_PIECE}"
SMALL = f"T={s.SMALL_T} piece={s.SMALL_PIECE}"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rec = s.parse(s.DEFAULT_RECORD)
        cls.r, cls.full, cls.small = s.check(cls.rec, s.DEFAULT_RECORD)

    def test_the_claim_is_section_10s_encoding(self):
        # Version 3, mode 2, R, the semantics identifier's length and bytes, one request, 512 and 512 tokens.
        c = s.M18.claim_bytes(self.r, self.full)
        self.assertEqual(len(c), 4 + 4 + 32 + 4 + len(s.M18.SEMANTICS) + 4 + 4 + 4 * 512 + 4 + 4 * 512)
        self.assertEqual(c[:8], bytes([3, 0, 0, 0, 2, 0, 0, 0]))
        self.assertEqual(c[8:40].hex(), self.r)
        self.assertEqual(c[-4:], self.full["reply"][-1].to_bytes(4, "little"))

    def test_the_public_values_begin_with_the_claim(self):
        for key, q in (((s.FULL_T, s.FULL_PIECE), self.full), ((s.SMALL_T, s.SMALL_PIECE), self.small)):
            c = s.M18.claim_bytes(self.r, q)
            v = bytes.fromhex(self.rec["public"][key]["public_values"])
            self.assertEqual(v[:len(c)], c)
            self.assertEqual(len(v), len(c) + 32 + 8 * len(s.SIZES))

    def test_the_guest_stages_add_up_to_its_total(self):
        for key in ((s.FULL_T, s.FULL_PIECE), (s.SMALL_T, s.SMALL_PIECE)):
            g = self.rec["guest"][key]
            self.assertEqual(sum(int(x["gas_of_stage"]) for x in g), int(g[-1]["gas"]))

    def test_the_measured_phases_are_the_provers(self):
        key = (s.FULL_T, s.FULL_PIECE)
        p = self.rec["mprove"][key]
        phases = sum(sec for k, sec in self.rec["mphase"].items() if k[:2] == key)
        self.assertAlmostEqual(sum(s.measured_phases(self.rec, key).values()),
                               float(p["witness_s"]) + phases, places=6)

    def test_the_script_runs(self):
        with redirect_stdout(io.StringIO()) as out:
            s.main([s.DEFAULT_RECORD])
        self.assertIn("== 8. the tamper cases", out.getvalue())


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

    def test_a_swap_out_during_the_full_request(self):
        def change(t):
            m = re.search(rf"RESULT swapouts run=request{s.FULL_T} when=after pages=(\d+)", t)
            return t.replace(m.group(0), f"RESULT swapouts run=request{s.FULL_T} when=after pages={int(m.group(1)) + 1}",
                             1)
        self.refused(change)

    def test_a_tamper_case_not_refused(self):
        self.refused(lambda t: re.sub(r"(RESULT model_tamper case=5 name=\"[^\"]*\") refused=yes", r"\1 refused=NO",
                                      t, count=1))

    def test_another_slice_program(self):
        def change(t):
            m = re.search(r"RESULT program bytes=\d+ sha256=([0-9a-f])", t)
            new = "0" if m.group(1) != "0" else "1"
            return t.replace(m.group(0), m.group(0)[:-1] + new, 1)
        self.refused(change)

    def test_public_values_with_another_reply_token(self):
        def change(t):
            m = re.search(r"(RESULT model_guest public_values_bytes=\d+ [^\n]*public_values=)([0-9a-f]+)", t)
            v = m.group(2)
            k = 2 * (len(s.M18.claim_bytes("00" * 32, s.M18.request_file(s.FULL_REQUEST))) - 4)
            flipped = v[:k] + ("0" if v[k] != "0" else "1") + v[k + 1:]
            return t.replace(m.group(0), m.group(1) + flipped, 1)
        self.refused(change)

    def test_a_stage_of_the_guest_missing(self):
        self.refused(lambda t: re.sub(rf"RESULT model_guest T={s.FULL_T} stop=4 [^\n]*\n", "", t, count=1))

    def test_a_line_twice_with_other_figures(self):
        def change(t):
            m = re.search(rf"RESULT model_claim {SMALL} [^\n]*", t)
            return t.replace(m.group(0), m.group(0) + "\n" + m.group(0).replace("accepted=yes", "accepted=no"), 1)
        self.refused(change)

    def test_a_reply_not_the_request_files(self):
        self.refused(lambda t: re.sub(rf"(RESULT model_claim {FULL} [^\n]*)reply_equal_request=yes",
                                      r"\1reply_equal_request=no", t, count=1))

    def test_the_cells_held_in_memory(self):
        self.refused(lambda t: re.sub(rf"(RESULT model_prove T={s.FULL_T} P=\d+ R=\d+ piece={s.FULL_PIECE} "
                                      r"[^\n]*)store=mapped", r"\1store=memory", t, count=1))

    def test_no_domain_cut_at_the_small_piece(self):
        self.refused(lambda t: re.sub(rf"(RESULT model_sizes {SMALL} [^\n]*)cut_sumchecks=\d+", r"\1cut_sumchecks=0",
                                      t, count=1))


if __name__ == "__main__":
    unittest.main()
