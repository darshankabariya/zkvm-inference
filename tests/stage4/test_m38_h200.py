#!/usr/bin/env python3
"""Tests of model/m38_h200.py: on the record of milestone M38 on two H200s (research/runs/M38-h200.md), the figures
hold together and are those the documents quote (a reply and the engine's peak of each session, their ratios to M36's
switches, the medians of 16 + 16 tokens, SP1's server's own memory, the makings, the GPU-hours, the check's time on
each machine); on copies of the record changed in a temporary file, each change refused: a machine over the cap, one
MACHINE line, the machines out of order, the code changed, a check of either machine failed, the first machine
stopped for another reason, a permutation not SP1's, the six proofs of 16 + 16 tokens not the same bytes or not the
CPU prover's of M37's record, a request at another setting, a witness the table did not make, a block held made
again, a block made again where every block is held, makings that do not sum, a session whose parts do not sum to
it, a tensor proof not the first session's, a request without samples, a proof not VERIFIED. The changed copies say
in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m38_h200.py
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
import m38_h200 as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m38_h200.py from the record of M38: no number here is a measurement\n"
M36, ALL, N = "The session with M36's switches", "The session with every block held", "The session with 2 blocks held"


def in_section(t, title, pattern, new):
    """The record with the first match of `pattern` in the section `## title` replaced by `new`."""
    a = t.index(f"\n## {title}\n")
    b = t.find("\n## ", a + 1)
    b = len(t) if b == -1 else b
    body, n = re.subn(pattern, new, t[a:b], count=1, flags=re.M)
    assert n == 1, (title, pattern, n)
    return t[:a] + body + t[b:]


def made_up(text):
    f = tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8")
    f.write(MADE_UP + text)
    f.close()
    return f.name


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with redirect_stdout(io.StringIO()):
            cls.f = s.figures()

    def refused(self, title, pattern, new, says):
        path = made_up(in_section(s.read(s.RECORD), title, pattern, new))
        self.addCleanup(os.unlink, path)
        with self.assertRaises(SystemExit) as e, redirect_stdout(io.StringIO()):
            s.figures(path)
        self.assertIn(says, str(e.exception))

    def test_the_figures_the_documents_quote(self):
        f, se = self.f, self.f["sessions"]
        self.assertEqual([f"{se[w]['seconds']:.3f}" for w in ("m36", "all", "n")], ["268.558", "293.379", "308.764"])
        self.assertEqual([f"{se[w]['a']:.3f}" for w in ("m36", "all", "n")], ["53.712", "58.676", "61.753"])
        self.assertEqual([se[w]["peak"] for w in ("m36", "all", "n")], [36884, 26368, 19795])
        self.assertEqual([f"{se[w]['a'] / se['m36']['a']:.3f}" for w in ("all", "n")], ["1.092", "1.150"])
        self.assertEqual([f"{se[w]['peak'] / se['m36']['peak']:.3f}" for w in ("all", "n")], ["0.715", "0.537"])
        self.assertEqual([f"{se[w][k]:.3f}" for w in ("m36", "all", "n") for k in ("witness", "tensor", "sp1")],
                         ["2.418", "22.446", "28.231", "1.694", "27.925", "27.698", "1.713", "30.586", "28.188"])
        self.assertEqual([f["memory"][w]["max"] for w in ("m36", "all", "n")], [65233, 53951, 48451])
        sp1 = [x for w in ("m36", "all", "n") for x in f["memory"][w]["sp1"]]
        self.assertEqual((len(sp1), min(sp1), max(sp1)), (15, 26236, 26780))
        self.assertEqual(f"{f['others']['sp1'] / (max(sp1) * s.MIB):.3f}", "1.018")
        self.assertEqual(se["n"]["makings"], [[1] + [9] * 10 + [8]] * 5)
        self.assertEqual(se["n"]["again"], [87] * 5)
        self.assertEqual((f"{f['small']['m36_median']:.3f}", f"{f['small']['all_median']:.3f}"), ("6.287", "12.044"))
        self.assertEqual(f"{f['small']['all_median'] / f['small']['m36_median']:.3f}", "1.916")
        m = f["machine"]
        self.assertEqual((f"{m['hours']:.3f}", [f"{h:.3f}" for h in m["each"]]), ("1.188", ["0.469", "0.718"]))
        self.assertEqual((f["checks"]["wall"], f["first"]["wall"]), (1258, 1266))
        self.assertEqual((m["commit"][:7], f["first"]["commit"][:7]), ("e25fc1d", "ea7fdb7"))
        census = f["census"]["runs"]
        self.assertEqual([f"{census[p]['peak'] / (se[w]['peak'] * s.MB):.3f}" for p, w in
                          (("GPT-2 124M, every block", "all"), ("GPT-2 124M, two blocks", "n"))], ["1.000", "1.081"])

    def test_main_prints_the_record(self):
        out = io.StringIO()
        with redirect_stdout(out):
            s.main(["m38_h200.py"])
        self.assertIn("53.712 s a reply (derived)", out.getvalue())
        self.assertIn("the census over it 1.081", out.getvalue())

    def test_the_machines_changes_are_refused(self):
        self.refused("The machines", r"released=2026-12-18T20:13:23Z", "released=2026-12-18T22:13:23Z", "not within the cap")
        self.refused("The machines", r"^MACHINE .*released=2026-12-18T18:41:29Z run=h200$", "", "not two MACHINE lines")
        self.refused("The machines", r"released=2026-12-18T18:41:29Z", "released=2026-12-18T19:40:00Z",
                     "created before the first was released")
        self.refused("The machines", r"paths_changed_since=0", "paths_changed_since=2", "not one commit's, unchanged")
        self.refused("The first machine's check", r"CHECK name=engine exit=0", "CHECK name=engine exit=101",
                     "the first machine's checks are not")
        self.refused("The first machine's check", r"engine did not run", "engine failed on",
                     "did not stop on the run script's reading")

    def test_the_checks_changes_are_refused(self):
        self.refused("The card's checks", r"CHECK name=witness exit=0", "CHECK name=witness exit=101", "the card's checks are not")
        self.refused("The card's checks", r"(card_perm .*)equal=yes", r"\1equal=no", "permutation")
        self.refused("The card's checks", r"^CHECKED wall_s=", "CHECKED_NOT wall_s=", "not one line CHECKED")

    def test_the_small_requests_changes_are_refused(self):
        self.refused("The request of 16 + 16 tokens", r"^(SMALLPROOF way=all run=3 sha256=)f2869c3b", r"\1f2869c3c",
                     "not the same bytes")
        old = s.M37_RECORD
        path = made_up(s.read(old).replace("f2869c3bca1275", "f2869c3bca1276"))
        self.addCleanup(os.unlink, path)
        s.M37_RECORD = path
        try:
            with self.assertRaises(SystemExit) as e, redirect_stdout(io.StringIO()):
                s.figures()
        finally:
            s.M37_RECORD = old
        self.assertIn("not the CPU prover's of M37's record", str(e.exception))

    def test_the_sessions_changes_are_refused(self):
        self.refused(ALL, r"setting=all makings=", "setting=off makings=", "a request at another setting")
        self.refused(M36, r"made_by=table refused=no", "made_by=cpu refused=no", "a witness not the card's")
        self.refused(N, r"made_again=87 made_again_counting", "made_again=86 made_again_counting", "not 12 blocks' with their sum")
        self.refused(N, r"makings=1,9,9,9,9,9,9,9,9,9,9,8 made_again=87", "makings=2,9,9,9,9,9,9,9,9,9,9,8 made_again=88",
                     "the blocks held were made again")
        self.refused(ALL, r"made_again=0 made_again_counting=0", "made_again=1 made_again_counting=0",
                     "a block made again where every block is held")
        self.refused(M36, r"(card_session backend=.*)seconds=268", r"\1seconds=298", "within 1 %")
        self.refused("The tensor proofs, held to the first session's", r"^(PROOF way=all request=4 sha256=)0582", r"\g<1>0583",
                     "the tensor proofs are not the first session's")
        self.refused("The card's memory", r"^(SAMPLES session=n request=2 part=sp1 .*)rows=\d+", r"\1rows=0",
                     "no sample inside request 2's sp1 proof")
        self.refused("The proof verified again, on the laptop", r"last=VERIFIED", "last=REFUSED", "not VERIFIED on the laptop")


if __name__ == "__main__":
    unittest.main()
