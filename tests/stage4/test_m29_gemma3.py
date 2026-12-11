#!/usr/bin/env python3
"""Tests of model/m29_gemma3.py: on the record of milestone M29 (research/runs/M29-gemma3.md), the checks pass, the
stop rule is read from the ratios, and the full request's peak memory is derived from its parts; on copies of the
record changed in a temporary file, each change refused: GPT-2 124M's R not M19's, a proof of GPT-2 124M not the same
bytes as the others, a swap-out during a request, Gemma 3 270M's R from another weights file, its outputs not
crates/gemma3's, its guest with another description's SHA-256, a stage of its guest missing, a tamper case not
refused, the window's case made on a request shorter than the window, the program after not the recorded one, the
slice's program another. A request of GPT-2 124M made 10 % slower in a copy is not refused: it is reported over the
line; nor is a swap-out during Gemma's request at 2^27, read for its memory only: it is reported beside it. The
changed copies say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m29_gemma3.py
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
import m29_gemma3 as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m29_gemma3.py from the record of M29: no number here is a measurement\n"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def in_step(t, build, step, pattern, new):
    """The record with `pattern` replaced by `new` in the first line after the marker of (build, step) that has it."""
    marker = f"RESULT m29_step build={build} step={step}\n"
    i = t.index(marker) + len(marker)
    m = re.compile(pattern).search(t, i)
    assert m is not None, (build, step, pattern)
    return t[:m.start()] + new + t[m.end():]


def run_all(path):
    rec = s.parse([path])
    gm = s.check_gemma(rec)
    progs = s.check_programs(rec)
    g = s.check_gpt2(rec)
    return rec, progs, g, gm


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rec, cls.progs, cls.g, cls.gm = run_all(s.DEFAULT_RECORD)

    def test_the_six_proofs_of_gpt2_are_one_file(self):
        cs = {c["C"] for b in s.BUILDS for _, c, _ in self.g["small"][b]}
        self.assertEqual(len(cs), 1)
        self.assertEqual(len(self.g["proof_sha"]), 64)

    def test_the_ratios_are_after_over_before(self):
        d = s.derive_compare(self.g)
        for name, (b, a, r) in d.items():
            self.assertAlmostEqual(r, a / b, places=12, msg=name)
        self.assertEqual(len(d), 3)

    def test_the_report_states_the_rule(self):
        with redirect_stdout(io.StringIO()) as buf:
            met = s.report(self.rec, self.progs, self.g, self.gm, [s.DEFAULT_RECORD], 16384)
        self.assertIn("the stop rule is", buf.getvalue())
        self.assertEqual(met, all(r <= s.LIMIT for _, _, r in s.derive_compare(self.g).values()))

    def test_every_tamper_case_of_gemma_but_the_windows_was_made_and_refused(self):
        names = {t["name"] for t in self.gm["tamper"]}
        self.assertEqual(len(self.gm["tamper"]), s.GEMMA_CASES - 1)
        self.assertEqual(len(names), s.GEMMA_CASES - 1)
        self.assertNotIn(s.WINDOW_CASE, names)

    def test_the_swap_at_2_27_is_reported(self):
        self.assertGreater(self.gm["swapped_27"], 0)
        with redirect_stdout(io.StringIO()) as buf:
            s.report(self.rec, self.progs, self.g, self.gm, [s.DEFAULT_RECORD], 16384)
        self.assertIn("its time is not a figure to compare", buf.getvalue())

    def test_the_full_requests_peak_is_its_parts(self):
        d = s.derive_full(self.gm, 16384)
        self.assertAlmostEqual(d["footprint"], d["m_r"] + max(d["m_tree"], d["m_tree_measured"]) + d["m_rest"], places=3)
        self.assertEqual(d["m_tree"], s.TREE_BYTES_A_LEAF * 2 ** s.FULL_PIECE)
        self.assertGreater(d["grow"], 1)
        self.assertGreater(d["resident"], d["footprint"])


class Changed(unittest.TestCase):
    def refused(self, t):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            path = f.name
        try:
            with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
                run_all(path)
        finally:
            os.unlink(path)

    def test_gpt2s_r_not_m19s(self):
        self.refused(in_step(text(), "after", "gpt2-root", r"R=[0-9a-f]{8}", "R=00000000"))

    def test_a_proof_of_gpt2_not_the_same_bytes(self):
        t = text()
        m = re.search(r"^[0-9a-f]{64}(  out/m29/after-32-2\.proof)$", t, re.M)
        self.refused(t[:m.start()] + "0" * 64 + m.group(1) + t[m.end():])

    def test_a_swap_during_a_request(self):
        t = text()
        m = re.search(r"RESULT swapouts run=after-small2 when=after pages=(\d+)", t)
        self.refused(t[:m.start(1)] + str(int(m.group(1)) + 1) + t[m.end(1):])

    def test_gemmas_r_from_another_file(self):
        self.refused(in_step(text(), "after", "gemma-root", r"sha256=[0-9a-f]{8}", "sha256=00000000"))

    def test_gemmas_outputs_not_crates_gemma3s(self):
        self.refused(in_step(text(), "after", f"gemma-32-{s.SMALL_PIECE}", r"outputs_equal_crates_gemma3=yes",
                             "outputs_equal_crates_gemma3=no"))

    def test_gemmas_guest_with_another_description(self):
        self.refused(in_step(text(), "after", f"guest-gemma-32-{s.SMALL_PIECE}", r"description_sha256=[0-9a-f]{8}",
                             "description_sha256=00000000"))

    def test_a_stage_of_gemmas_guest_missing(self):
        t = text()
        marker = f"RESULT m29_step build=after step=guest-gemma-32-{s.SMALL_PIECE}\n"
        i = t.index(marker)
        m = re.compile(r"RESULT model_guest T=32 stop=3 [^\n]*\n").search(t, i)
        self.refused(t[:m.start()] + t[m.end():])

    def test_a_tamper_case_not_refused(self):
        self.refused(in_step(text(), "after", "gemma-tamper", r"refused=yes exit=1", "refused=no exit=0"))

    def test_a_swap_during_gemmas_request_at_2_22(self):
        t = text()
        m = re.search(rf"RESULT swapouts run=gemma-32-{s.SMALL_PIECE} when=after pages=(\d+)", t)
        self.refused(t[:m.start(1)] + str(int(m.group(1)) + 1) + t[m.end(1):])

    def test_the_windows_case_on_a_short_request(self):
        self.refused(in_step(text(), "after", "gemma-tamper", r'name="[^"]*"', f'name="{s.WINDOW_CASE}"'))

    def test_the_program_after_not_the_recorded_one(self):
        self.refused(in_step(text(), "after", "program", r"sha256=[0-9a-f]{8}", "sha256=00000000"))

    def test_the_slices_program_another(self):
        self.refused(in_step(text(), "after", "programs", r"sha256=[0-9a-f]{8}", "sha256=00000000"))

    def test_a_slower_request_is_over_the_line_not_refused(self):
        t = text()
        for k in (1, 2, 3):
            marker = f"RESULT m29_step build=after step=small{k}\n"
            i = t.index(marker)
            m = re.compile(r"request_s=([0-9.]+)").search(t, i)
            t = t[:m.start(1)] + f"{float(m.group(1)) * 1.1:.3f}" + t[m.end(1):]
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            path = f.name
        try:
            rec, progs, g, gm = run_all(path)
            with redirect_stdout(io.StringIO()) as buf:
                met = s.report(rec, progs, g, gm, [path], 16384)
            self.assertFalse(met)
            self.assertIn("OVER THE LINE", buf.getvalue())
        finally:
            os.unlink(path)


if __name__ == "__main__":
    unittest.main()
