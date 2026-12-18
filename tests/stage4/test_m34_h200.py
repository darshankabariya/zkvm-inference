#!/usr/bin/env python3
"""Tests of model/m34_h200.py: on the record of milestone M34 (research/runs/M34-h200.md), the figures hold together
and are those the documents quote (the proof in all, b and the rung of the full load, the multiple over serving on the
same machine in 32-bit floats and over the benchmark's serving time, the ratio to M32's run through the controls, the
gas, the GPU-hours); on copies of the record changed in a temporary file, each change refused: another dtype served, a
top that is not the capacity's, a rung of other replies or batches, a span shorter than its batches, a full load at
the last rung that ran, a ladder that does not start at 1 or that says it was done below its top, a program not
program.txt's until M37 (M33's), a check not of GPT-2's tests alone or with one of them not passed, a proof SP1 did not verify, a
verdict REFUSED on the laptop, files on the laptop not the machine's, options not the run's defaults, machines over
the cap. The changed copies say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m34_h200.py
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
import m34_h200 as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m34_h200.py from the record of M34: no number here is a measurement\n"
SERVING = "The serving run on the same machine"


def text():
    with open(s.RECORD, encoding="utf-8") as f:
        return f.read()


def in_section(t, title, pattern, new, count=1):
    """The record with the first `count` matches of `pattern` in the section `## title` replaced by `new`."""
    a = t.index(f"\n## {title}\n")
    b = t.find("\n## ", a + 1)
    b = len(t) if b == -1 else b
    body, n = re.subn(pattern, new, t[a:b], count=count, flags=re.M)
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
            code = s.main(["m34_h200.py"])
        self.assertEqual(code, 0)
        self.assertIn("M34 HOLDS TOGETHER", out.getvalue())

    def test_the_figures_the_documents_quote(self):
        f = self.f
        self.assertEqual(f"{f['total']:.3f}", "66.556")
        self.assertEqual(f"{f['served']['b']:.6f}", "0.013596")
        self.assertEqual(f["served"]["full"], 512)
        self.assertEqual((f["served"]["ran"], f["served"]["top"]), (1024, 2048))
        self.assertEqual(f"{f['multiple']:,.0f}", "4,895")
        self.assertEqual(f"{f['bench_multiple']:,.0f}", "4,821")
        self.assertEqual(f"{f['control_ratio']:.3f}", "1.024")
        self.assertEqual(f"{f['ratios']['in all'][1]:.3f}", "0.984")
        self.assertTrue(f["within"])
        self.assertEqual(int(f["gas"]["gas"]), 151637942)
        self.assertEqual(f"{f['gpu_hours']:.3f}", "0.549")
        self.assertEqual(f"{f['projected']:.2f}", "0.81")
        self.assertEqual(f["walls"], [0.03, 0.03, 0.03])

    def test_b_is_the_full_loads_span_over_its_replies_and_the_multiples_divide_by_it(self):
        f = self.f
        full = [r for r in f["served"]["rungs"] if r[0] == f["served"]["full"]][0]
        self.assertAlmostEqual(f["served"]["b"], full[1] / full[2])
        self.assertAlmostEqual(f["multiple"], f["total"] / f["served"]["b"])
        self.assertAlmostEqual(f["bench_multiple"], f["total"] / s.B.SERVING_H200["gpt2"])
        self.assertAlmostEqual(f["total"], float(f["card"]["prove"]["request_s"]) + float(f["card"]["sp1"]["prove_s"]))

    def test_the_full_load_is_the_lowest_rung_at_095_of_the_highest(self):
        rungs = self.f["served"]["rungs"]
        top = max(r for *_, r in rungs)
        below = [c for c, _, _, r in rungs if r < 0.95 * top]
        self.assertEqual(below, [c for c, *_ in rungs if c < self.f["served"]["full"]])

    def test_another_dtype_is_refused(self):
        t = in_section(text(), SERVING, r"(ENGINE start=2 [^\n]*)dtype=torch\.float32", r"\1dtype=torch.bfloat16")
        self.refused(t, "the engine resolved torch.bfloat16")

    def test_a_top_not_the_capacitys_is_refused(self):
        t = in_section(text(), SERVING, r"(ENGINE start=1 [^\n]*)capacity=1809\.17", r"\g<1>capacity=2100.5")
        self.refused(t, "gives the top 4096, not 2048")

    def test_a_rung_of_other_replies_is_refused(self):
        t = in_section(text(), SERVING, r"^(SPAN c=512 span_s=20\.883) replies=1536", r"\1 replies=1535")
        self.refused(t, "not 3c")

    def test_a_rung_without_its_three_timed_batches_is_refused(self):
        t = in_section(text(), SERVING, r"^BATCH c=256 batch=3 kind=timed [^\n]*\n", "")
        self.refused(t, "the rung c=256: its batches are not one warm-up and three timed")

    def test_a_span_shorter_than_its_batches_is_refused(self):
        t = in_section(text(), SERVING, r"^SPAN c=1024 span_s=41\.898", "SPAN c=1024 span_s=30.000")
        self.refused(t, "shorter than its three timed batches")

    def test_a_full_load_at_the_last_rung_that_ran_is_refused(self):
        t = in_section(text(), SERVING, r"^(SPAN|BATCH) c=1024 [^\n]*\n", "", count=5)
        self.refused(t, "the rate was still rising")

    def test_a_ladder_that_does_not_start_at_1_is_refused(self):
        t = in_section(text(), SERVING, r"^SPAN c=1 [^\n]*\n", "")
        self.refused(t, "not the ladder 1, 2, 4")

    def test_a_ladder_done_below_its_top_is_refused(self):
        t = in_section(text(), SERVING, r"^LADDER STOPPED: [^\n]*", "LADDER DONE")
        self.refused(t, "the ladder done at c=1024, below its top 2048")

    def test_a_program_not_program_txts_is_refused(self):
        t = in_section(text(), "Card 1: NVIDIA H200", r"(RESULT model_program bytes=)1609104", r"\g<1>1609105")
        self.refused(t, "not program.txt's")

    def test_a_check_not_of_gpt2s_tests_alone_is_refused(self):
        t = in_section(text(), "Card 1: NVIDIA H200", r"^(CHECK exit=0 wall_s=415) tests=gpt2$", r"\1")
        self.refused(t, "not of GPT-2's tests alone")

    def test_a_test_of_the_check_not_passed_is_refused(self):
        t = in_section(text(), "Card 1: NVIDIA H200",
                       r"^(test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models) \.\.\. ok$", r"\1 ... FAILED")
        self.refused(t, "did not pass the test the_tables_passes_give_the_cpus_proof_on_the_synthetic_models")

    def test_a_proof_sp1_did_not_verify_is_refused(self):
        t = in_section(text(), "Card 1: NVIDIA H200", r"(RESULT card_sp1_verify [^\n]*) verdict=VERIFIED", r"\1 verdict=REFUSED")
        self.refused(t, "not VERIFIED")

    def test_a_verdict_refused_on_the_laptop_is_refused(self):
        t = in_section(text(), "After the run, on the laptop", r"^VERIFIED$", "REFUSED program: made up")
        self.refused(t, "the laptop's verdicts")

    def test_files_on_the_laptop_not_the_machines_are_refused(self):
        t = in_section(text(), "After the run, on the laptop", r"^492416aa([0-9a-f]{56})  results/full\.sp1$",
                       r"592416aa\1  results/full.sp1")
        self.refused(t, "the files the laptop checked are not")

    def test_options_not_the_runs_defaults_are_refused(self):
        t = in_section(text(), "The run's log", r"^OPTIONS serve=float32 ", "OPTIONS serve=bfloat16 ")
        self.refused(t, "the run's options are not")

    def test_machines_over_the_cap_are_refused(self):
        t = text().replace("released=2026-12-13T13:02:29Z run=m34-h200", "released=2026-12-13T15:02:29Z run=m34-h200")
        self.refused(t, "over the cap")


if __name__ == "__main__":
    unittest.main()
