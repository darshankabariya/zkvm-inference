#!/usr/bin/env python3
"""Tests of model/m35_h200.py: on the record of milestone M35 (research/runs/M35-h200.md), the figures hold together
and are those the documents quote (a reply's proving time, the multiples over the benchmark's serving time and over
serving on the same machine, the means of a request's parts, the two builds' times, the GPU-hours); on copies of the
record changed in a temporary file, each change refused: a machine over the cap, the phases not summing to the call,
a proof released outside the call, a session not of five requests or not of 16 states a call or with R made again, a
request's SP1 proof whose public values are not the claim, the two builds' tensor proofs not one, an honest proof not
VERIFIED, a control or one of P1's proofs accepted, a reply not the earlier run's. The changed copies say in their
first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m35_h200.py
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
import m35_h200 as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m35_h200.py from the record of M35: no number here is a measurement\n"
EVENTS = "The prove call: the harness's events and marks, the adapter's phases"
SESSION = "The session's lines"
BOTH = "Request 0 proved again by both builds"
VERIFY = "The proofs verified again"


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
        with redirect_stdout(io.StringIO()):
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

    def test_the_figures_the_documents_quote(self):
        f = self.f
        self.assertEqual(f"{f['call']:.3f}", "387.977")
        self.assertEqual(f"{f['replies_s']:.3f}", "17.705")
        self.assertEqual(f"{f['a']:.3f}", "74.054")
        self.assertEqual(f"{f['bench_multiple']:,.0f}", "5,364")
        self.assertEqual(f"{f['served']['b']:.6f}", "0.013269")
        self.assertEqual(f["served"]["full"], 512)
        self.assertEqual(f"{f['multiple']:,.0f}", "5,581")
        self.assertEqual(f"{f['session_setup_s']:.3f}", "14.874")
        self.assertEqual([f"{f[k]:.3f}" for k in ("witness", "tensor", "sp1")], ["13.581", "28.340", "27.789"])
        self.assertEqual((f"{f['v3_proof_s']:.3f}", f"{f['v4_proof_s']:.3f}"), ("31.480", "27.850"))
        self.assertEqual(f["proof_bytes"], 1276795)
        self.assertEqual(f"{f['gpu_hours']:.3f}", "0.728")
        self.assertEqual(f["p1_refused"], 3)

    def test_main_prints(self):
        out = io.StringIO()
        with redirect_stdout(out):
            s.main(["m35_h200.py"])
        self.assertIn("proving a reply: (387.977 - 17.705) / 5 = 74.054 s (derived)", out.getvalue())

    def test_over_the_cap(self):
        self.refused(text().replace("released=2026-12-15T12:46:47Z", "released=2026-12-15T13:46:47Z"), "over the cap")

    def test_phases_not_the_call(self):
        t = in_section(text(), EVENTS, r"name=prove\.tensor_proof seconds=213\.093", "name=prove.tensor_proof seconds=253.093")
        self.refused(t, "not within 1 %")

    def test_a_proof_released_after_the_call(self):
        t = in_section(text(), EVENTS, r"name=proof\.released mono_ns=\d+", "name=proof.released mono_ns=1999999999999")
        self.refused(t, "released inside the prove call")

    def test_a_session_of_other_states(self):
        t = in_section(text(), SESSION, r"(RESULT card_session_setup .*?)states_a_call=16", r"\1states_a_call=8")
        self.refused(t, "16 states a call")

    def test_a_request_short(self):
        t = in_section(text(), SESSION, r"^RESULT card_session_request index=4 .*\n", "")
        self.refused(t, "not 5 each")

    def test_public_values_not_the_claim(self):
        t = in_section(text(), SESSION, r"public_values_equal_claim_C_description=yes", "public_values_equal_claim_C_description=no")
        self.refused(t, "public values are not the claim")

    def test_two_builds_two_proofs(self):
        t = in_section(text(), BOTH, r"^[0-9a-f]{64}(  /b/v4\.proof)$", "0" * 64 + r"\1")
        self.refused(t, "differ")

    def test_an_honest_proof_refused(self):
        t = in_section(text(), VERIFY, r"^(honest-\S+ exit 0 verdict) accept", r"\1 reject")
        self.refused(t, "honest proofs VERIFIED")

    def test_p1_accepted(self):
        t = in_section(text(), VERIFY, r"^P1: 3 proofs, accepted 0$", "P1: 3 proofs, accepted 1")
        self.refused(t, "P1's proofs not all refused")

    def test_a_reply_not_the_earlier_runs(self):
        t = in_section(text(), "The replies", r"equal=yes", "equal=no")
        self.refused(t, "not those of the run of 14 Dec 2026")


if __name__ == "__main__":
    unittest.main()
