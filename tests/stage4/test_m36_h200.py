#!/usr/bin/env python3
"""Tests of model/m36_h200.py: on the records of milestone M36 (research/runs/M36-h200.md and M36-card.md), the figures
hold together and are those the documents quote (a reply of the session with the switches on and off, the means of a
request's parts, the multiples, the L40S's two ways, the GPU-hours); on copies of a record changed in a temporary file,
each change refused: a machine over the cap, a witness the table refused or made the other way, a tree made by the
CPUs, a request recounted, another root, an SP1 proof whose public values are not the claim, a session whose parts do
not sum to it, a tensor proof that is not M35's, a permutation that is not SP1's, a proof not VERIFIED, a changed case
accepted, a card's check that failed. The changed copies say in their first line that they are made up; no number of
them is a measurement.

Run: python3 -I tests/stage4/test_m36_h200.py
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
import m36_h200 as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m36_h200.py from a record of M36: no number here is a measurement\n"
ON, OFF = "The session with the switches on", "The session with the switches off"
LAPTOP = "The proofs verified again, on the laptop"


def in_section(t, title, pattern, new):
    """The record with the first match of `pattern` in the section `## title` replaced by `new`."""
    a = t.index(f"\n## {title}\n")
    b = t.find("\n## ", a + 1)
    b = len(t) if b == -1 else b
    body, n = re.subn(pattern, new, t[a:b], count=1, flags=re.M)
    assert n == 1, (title, pattern, n)
    return t[:a] + body + t[b:]


class Records(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with redirect_stdout(io.StringIO()):
            cls.f, cls.c = s.h200(), s.l40s()

    def refused(self, figures, path, title, pattern, new, says):
        f = tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8")
        f.write(MADE_UP + in_section(s.read(path), title, pattern, new))
        f.close()
        self.addCleanup(os.unlink, f.name)
        with self.assertRaises(SystemExit) as e, redirect_stdout(io.StringIO()):
            figures(f.name)
        self.assertIn(says, str(e.exception))

    def h(self, title, pattern, new, says):
        self.refused(s.h200, s.H200, title, pattern, new, says)

    def l(self, title, pattern, new, says):
        self.refused(s.l40s, s.L40S, title, pattern, new, says)

    def test_the_figures_the_documents_quote(self):
        f, on, off = self.f, self.f["on"], self.f["off"]
        self.assertEqual((f"{on['seconds']:.3f}", f"{off['seconds']:.3f}"), ("261.866", "364.847"))
        self.assertEqual((f"{on['a']:.3f}", f"{off['a']:.3f}", f"{f['m35']['a']:.3f}"), ("52.373", "72.969", "73.575"))
        self.assertEqual([f"{on[k]:.3f}" for k in ("witness", "tensor", "sp1", "trees")], ["2.356", "19.599", "26.987", "0.717"])
        self.assertEqual([f"{off[k]:.3f}" for k in ("witness", "tensor", "sp1", "trees")], ["13.480", "27.700", "27.981", "8.215"])
        self.assertEqual((f"{f['bench_multiple']:,.0f}", f"{f['multiple']:,.0f}"), ("3,794", "3,869"))
        self.assertEqual((f"{f['served']['b']:.6f}", f["served"]["full"]), ("0.013538", 512))
        self.assertEqual(f"{off['a'] / f['m35']['a']:.3f}", "0.992")
        self.assertEqual((f"{f['gpu_hours']:.3f}", f"{self.c['gpu_hours']:.3f}"), ("0.507", "1.387"))
        self.assertEqual([f"{self.c[w]['request']:.3f}" for w in ("on", "off")], ["25.979", "40.495"])

    def test_main_prints_the_records(self):
        out = io.StringIO()
        with redirect_stdout(out):
            s.main(["m36_h200.py"])
        self.assertIn("52.373 s a reply (derived)", out.getvalue())

    def test_the_h200s_changes_are_refused(self):
        self.h("The machine", r"released=2026-12-17T00:", "released=2026-12-17T05:", "not within the cap")
        self.h("The card's checks", r"CHECK name=witness exit=0", "CHECK name=witness exit=101", "the card's checks are not")
        self.h("The card's checks", r"(card_perm .*)equal=yes", r"\1equal=no", "permutation")
        self.h(ON, r"made_by=table refused=no", "made_by=cpu refused=no", "made the other way")
        self.h(ON, r"made_by=table refused=no", 'made_by=table refused="a cell"', "made the other way")
        self.h(ON, r"made_by=table leaves", "made_by=cpu leaves", "made the other way")
        self.h(OFF, r"made_by=cpu leaves", "made_by=table leaves", "made the other way")
        self.h(ON, r"recounted=0", "recounted=1", "recounted")
        self.h(ON, r"(card_claim .* R=)9", r"\g<1>8", "another root R")
        self.h(ON, r"C_description=yes", "C_description=no", "public values")
        self.h(ON, r"(card_session backend=.*)seconds=261", r"\1seconds=201", "within 1 %")
        self.h(ON, r"proof_sha256=bd7b", "proof_sha256=bd7c", "are not M35's")
        self.h("The tensor proofs, held to M35's", r"sha256=bd7b", "sha256=bd7c", "not M35's five, twice")

    def test_the_laptops_changes_are_refused(self):
        self.h(LAPTOP, r"last='VERIFIED'", "last='REFUSED program'", "VERIFIED on the laptop")
        self.h(LAPTOP, r"^(CHANGED .*)exit=1", r"\1exit=0", "not all refused")

    def test_the_l40ss_changes_are_refused(self):
        self.l("The machines", r"released=2026-12-16T23:59", "released=2026-12-17T23:59", "not within the cap")
        self.l("The card's checks", r"CHECK name=relations exit=0", "CHECK name=relations exit=1", "the card's checks are not")
        self.l("Request 0 with the switches off", r"proof_sha256=bd7b", "proof_sha256=bd7c", "is not M35's")
        self.l("Request 0 with the switches on", r"made_by=table refused=no", "made_by=cpu refused=no", "made the other way")


if __name__ == "__main__":
    unittest.main()
