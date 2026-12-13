#!/usr/bin/env python3
"""Tests of model/m32_h200.py: on the record of milestone M32 (research/runs/M32-h200.md), the figures hold together
and are those the documents quote (each model's proof in all, its multiple over serving on the same machine in
bfloat16, GPT-2 124M's over the benchmark's serving time, the control's ratio to M27's machine, the GPU-hours); on
copies of the record changed in a temporary file, each change refused: a proof of 16 + 16 tokens not the laptop's, a
claim not accepted, a card's peak not the census's, a proof SP1 did not verify, a model not served in bfloat16, M27's
proof not refused by this commit's verifier, a program not M30's (program.txt's until M33), machines over the cap.
The changed copies say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m32_h200.py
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
import m32_h200 as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m32_h200.py from the record of M32: no number here is a measurement\n"


def text():
    with open(s.RECORD, encoding="utf-8") as f:
        return f.read()


def in_section(t, title, pattern, new, count=1):
    """The record with the first `count` matches of `pattern` in the section `## title` replaced by `new`."""
    a = t.index(f"\n## {title}\n")
    b = t.find("\n## ", a + 1)
    b = len(t) if b == -1 else b
    body, n = re.subn(pattern, new, t[a:b], count=count)
    assert n == count, (title, pattern, n)
    return t[:a] + body + t[b:]


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.f = s.figures()

    def changed(self, t):
        f = tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8")
        f.write(MADE_UP + t)
        f.close()
        self.addCleanup(os.unlink, f.name)
        return f.name

    def refused(self, t, words):
        with self.assertRaises(SystemExit) as e, redirect_stdout(io.StringIO()):
            s.figures(self.changed(t))
        self.assertIn(words, str(e.exception))

    def test_the_record_holds_together(self):
        out = io.StringIO()
        with redirect_stdout(out):
            code = s.main(["m32_h200.py"])
        self.assertEqual(code, 0)
        self.assertIn("M32 HOLDS TOGETHER", out.getvalue())

    def test_the_figures_the_documents_quote(self):
        m = self.f["models"]
        self.assertEqual([f"{m[k]['total']:.3f}" for k, _ in s.MODELS], ["66.088", "121.051", "204.320"])
        self.assertEqual([f"{m[k]['multiple']:,.0f}" for k, _ in s.MODELS], ["4,900", "6,195", "12,665"])
        self.assertEqual([m[k]["level"] for k, _ in s.MODELS], [1024, 256, 1024])
        self.assertEqual(f"{self.f['bench_multiple']:,.0f}", "4,787")
        self.assertEqual(f"{self.f['control_ratio']:.3f}", "0.962")
        self.assertEqual(f"{self.f['gpu_hours']:.3f}", "1.885")
        self.assertTrue(self.f["same_as_9_dec"])

    def test_each_multiple_is_the_proof_over_the_serving_of_its_own_model(self):
        for key, _ in s.MODELS:
            x = self.f["models"][key]
            self.assertAlmostEqual(x["multiple"], (float(x["prove"]["request_s"]) + float(x["sp1"]["prove_s"])) / x["b"])
        self.assertIsNone(self.f["served"]["gpt2-float32"][0])

    def test_the_card_peaks_are_the_census(self):
        for key, _ in s.MODELS:
            self.assertLessEqual(abs(int(self.f["models"][key]["prove"]["card_peak_MB"]) -
                                     self.f["cards"][key]["peak"] / s.MB), 1, key)

    def test_a_short_proof_not_the_laptops_is_refused(self):
        t = in_section(text(), "The run's log", r"(SAME what=\"gemma3: [^\n]*) verdict=yes", r"\1 verdict=no")
        self.refused(t, "a proof of 16 + 16 tokens that is not the laptop's")

    def test_a_claim_not_accepted_is_refused(self):
        t = in_section(text(), "The run's log", r"(RESULT card_claim T=1024 piece=28) accepted=yes(?=[^\n]*intllama3|[^\n]*outputs_equal_crates_llama3)",
                       r"\1 accepted=no")
        self.refused(t, "llama3's full claim has accepted=no")

    def test_a_card_peak_not_the_census_is_refused(self):
        t = in_section(text(), "The run's log", r"(T=1024 P=512 R=512 piece=28 [^\n]*card_peak_MB=)48093", r"\g<1>50093")
        self.refused(t, "Gemma 3 270M: the card's peak 50093 MB is not the census's")

    def test_a_proof_sp1_did_not_verify_is_refused(self):
        t = in_section(text(), "Card 1: NVIDIA H200", r"(RESULT card_sp1_verify [^\n]*) verdict=VERIFIED", r"\1 verdict=REFUSED")
        self.refused(t, "not VERIFIED")

    def test_a_model_not_served_in_bfloat16_is_refused(self):
        t = text()
        a = t.index("\n## The serving runs on the same machine\n")
        b = t.index("\n### llama3\n", a)
        c = t.index("\n## ", b + 1)
        self.refused(t[:b] + t[c:], "no part '### llama3' among the serving runs")

    def test_m27s_proof_not_refused_by_this_commits_verifier_is_refused(self):
        t = in_section(text(), "After the run, on the laptop", r"REFUSED program: the proof is about another program[^\n]*",
                       "VERIFIED")
        self.refused(t, "the laptop's verdicts")

    def test_a_program_not_m30s_is_refused(self):
        t = in_section(text(), "Card 1: NVIDIA H200", r"(RESULT model_program bytes=)1605136", r"\g<1>1605137")
        self.refused(t, "not M30's")

    def test_machines_over_the_cap_are_refused(self):
        t = text().replace("released=2026-12-12T09:03:32Z run=m32-h200", "released=2026-12-12T11:03:32Z run=m32-h200")
        self.refused(t, "over the cap")


if __name__ == "__main__":
    unittest.main()
