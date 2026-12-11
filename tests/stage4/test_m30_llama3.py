#!/usr/bin/env python3
"""Tests of model/m30_llama3.py: on the record of milestone M30 (research/runs/M30-llama3.md), the checks pass, the
stop rule is read from the ratios, and the peak memory of Llama 3.2 1B's requests is derived from its parts; on copies
of the record changed in a temporary file, each change refused: GPT-2 124M's R not M19's, a proof of GPT-2 124M not
the same bytes as the others, a swap-out during a request, Llama 3.2 1B's R from another weights file, its outputs not
crates/llama3's, its request with R's values laid out in memory, its guest with another description's SHA-256, a
stage of its guest missing, a tamper case not refused, a tamper case missing, Gemma 3 270M's two proofs not one file,
the program after not the recorded one, the slice's program another. A request of GPT-2 124M made 10 % slower in a
copy is not refused: it is reported over the line. The changed copies say in their first line that they are made up;
no number of them is a measurement.

Run: python3 -I tests/stage4/test_m30_llama3.py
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
import m30_llama3 as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m30_llama3.py from the record of M30: no number here is a measurement\n"
SMALL = f"llama-32-{s.SMALL_PIECE}"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def in_step(t, build, step, pattern, new):
    """The record with `pattern` replaced by `new` in the first line after the marker of (build, step) that has it."""
    marker = f"RESULT m30_step build={build} step={step}\n"
    i = t.index(marker) + len(marker)
    m = re.compile(pattern).search(t, i)
    assert m is not None, (build, step, pattern)
    return t[:m.start()] + new + t[m.end():]


def run_all(path):
    rec = s.parse([path])
    progs = s.M29.check_programs(rec, s.M30_EXIT)
    g = s.M29.check_gpt2(rec)
    lm = s.check_llama(rec)
    mp = s.check_mapped(rec)
    return rec, progs, g, lm, mp


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with redirect_stdout(io.StringIO()):
            cls.rec, cls.progs, cls.g, cls.lm, cls.mp = run_all(s.DEFAULT_RECORD)

    def test_the_six_proofs_of_gpt2_are_one_file(self):
        cs = {c["C"] for b in s.M29.BUILDS for _, c, _ in self.g["small"][b]}
        self.assertEqual(len(cs), 1)
        self.assertEqual(len(self.g["proof_sha"]), 64)

    def test_the_ratios_are_after_over_before(self):
        d = s.M29.derive_compare(self.g)
        for name, (b, a, r) in d.items():
            self.assertAlmostEqual(r, a / b, places=12, msg=name)
        self.assertEqual(len(d), 3)

    def test_the_report_states_the_rule(self):
        with redirect_stdout(io.StringIO()) as buf:
            met = s.report(self.rec, self.progs, self.g, self.lm, self.mp, [s.DEFAULT_RECORD], 16384)
        self.assertIn("the stop rule is", buf.getvalue())
        self.assertEqual(met, all(r <= s.LIMIT for _, _, r in s.M29.derive_compare(self.g).values()))

    def test_every_tamper_case_of_llama_was_made_and_refused(self):
        names = {t["name"] for t in self.lm["tamper"]}
        self.assertEqual(len(self.lm["tamper"]), s.LLAMA_CASES)
        self.assertEqual(len(names), s.LLAMA_CASES)

    def test_the_request_read_r_from_the_mapped_file(self):
        p, _, _ = self.lm["small"]
        self.assertEqual((p["R_values"], p["R_from"]), ("file", "saved"))

    def test_the_peaks_are_their_parts(self):
        lay = s.layout(self.rec)
        d = s.derive_small(lay, s.weights_bytes(self.rec))
        self.assertAlmostEqual(d["memory"], d["mapped"] + d["m_cells"], places=3)
        self.assertAlmostEqual(d["mapped"], d["m_rest"] + d["gemma"]["saved"], places=3)
        self.assertGreater(d["grow"], 1)
        f = s.derive_full(lay, self.lm["small"])
        self.assertAlmostEqual(f["footprint"], f["m_rest"] + f["m_tree"], places=3)
        self.assertAlmostEqual(f["low"], f["s_rest"] + f["m_tree"], places=3)
        self.assertLess(f["low"], f["footprint"])
        self.assertEqual(f["m_tree"], s.TREE_BYTES_A_LEAF * 2 ** f["piece"])
        self.assertGreater(f["resident"], f["footprint"])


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
        m = re.search(r"^[0-9a-f]{64}(  out/m30/after-32-2\.proof)$", t, re.M)
        self.refused(t[:m.start()] + "0" * 64 + m.group(1) + t[m.end():])

    def test_a_swap_during_a_request(self):
        t = text()
        m = re.search(r"RESULT swapouts run=after-small2 when=after pages=(\d+)", t)
        self.refused(t[:m.start(1)] + str(int(m.group(1)) + 1) + t[m.end(1):])

    def test_a_swap_during_llamas_request(self):
        t = text()
        m = re.search(rf"RESULT swapouts run={SMALL} when=after pages=(\d+)", t)
        self.refused(t[:m.start(1)] + str(int(m.group(1)) + 1) + t[m.end(1):])

    def test_llamas_r_from_another_file(self):
        self.refused(in_step(text(), "after", "llama-root", r"sha256=[0-9a-f]{8}", "sha256=00000000"))

    def test_llamas_outputs_not_crates_llama3s(self):
        self.refused(in_step(text(), "after", SMALL, r"outputs_equal_crates_llama3=yes", "outputs_equal_crates_llama3=no"))

    def test_llamas_request_with_r_laid_out(self):
        self.refused(in_step(text(), "after", SMALL, r"R_values=file", "R_values=memory"))

    def test_llamas_guest_with_another_description(self):
        self.refused(in_step(text(), "after", f"guest-{SMALL}", r"description_sha256=[0-9a-f]{8}",
                             "description_sha256=00000000"))

    def test_a_stage_of_llamas_guest_missing(self):
        t = text()
        marker = f"RESULT m30_step build=after step=guest-{SMALL}\n"
        i = t.index(marker)
        m = re.compile(r"RESULT model_guest T=32 stop=3 [^\n]*\n").search(t, i)
        self.refused(t[:m.start()] + t[m.end():])

    def test_a_tamper_case_not_refused(self):
        self.refused(in_step(text(), "after", "llama-tamper", r"refused=yes exit=1", "refused=no exit=0"))

    def test_a_tamper_case_missing(self):
        t = text()
        marker = "RESULT m30_step build=after step=llama-tamper\n"
        i = t.index(marker)
        m = re.compile(r"RESULT model_tamper case=7 [^\n]*\n").search(t, i)
        self.refused(t[:m.start()] + t[m.end():])

    def test_gemmas_two_proofs_not_one_file(self):
        t = text()
        m = re.search(rf"^[0-9a-f]{{64}}(  out/m30/gemma-32-{s.SMALL_PIECE}-file\.proof)$", t, re.M)
        self.refused(t[:m.start()] + "0" * 64 + m.group(1) + t[m.end():])

    def test_the_program_after_not_the_recorded_one(self):
        self.refused(in_step(text(), "after", "program", r"sha256=[0-9a-f]{8}", "sha256=00000000"))

    def test_the_slices_program_another(self):
        self.refused(in_step(text(), "after", "programs", r"sha256=[0-9a-f]{8}", "sha256=00000000"))

    def test_a_slower_request_is_over_the_line_not_refused(self):
        t = text()
        for k in (1, 2, 3):
            marker = f"RESULT m30_step build=after step=small{k}\n"
            i = t.index(marker)
            m = re.compile(r"request_s=([0-9.]+)").search(t, i)
            t = t[:m.start(1)] + f"{float(m.group(1)) * 1.1:.3f}" + t[m.end(1):]
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            path = f.name
        try:
            rec, progs, g, lm, mp = run_all(path)
            with redirect_stdout(io.StringIO()) as buf:
                met = s.report(rec, progs, g, lm, mp, [path], 16384)
            self.assertFalse(met)
            self.assertIn("OVER THE LINE", buf.getvalue())
        finally:
            os.unlink(path)


if __name__ == "__main__":
    unittest.main()
