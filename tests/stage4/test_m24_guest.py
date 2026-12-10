#!/usr/bin/env python3
"""Tests of model/m24_guest.py, the figures of roadmap item 18's record, on a record made up here from M19's: the
same lines, with another line of the whole request's guest program and every figure of the guest's gas and cycles
halved, as a lighter guest's record would differ from M19's.

The table of the gas stage by stage and the totals are worked out here from M19's record and compared with what the
script prints; then the record's rules, each broken in a copy and refused, and the trials' lines. The made-up record
says in its first line that it is made up; no number of it is a measurement of a lighter guest.

Run: python3 -I tests/stage4/test_m24_guest.py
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
sys.path.insert(0, HERE)
import m24_guest as m  # noqa: E402
import test_m20_card as base  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m24_guest.py from the record of M19: no number here is a measurement\n"
PROGRAM = f"RESULT model_program bytes=800000 sha256={'9a' * 32} vkey={base.VKEY}"


def halved(match):
    return f"{match.group(1)}={int(match.group(2)) // 2}"


def text(program=PROGRAM, guest=True):
    out = []
    with open(m.M19.DEFAULT_RECORD, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("RESULT model_program ") and program is not None:
                line = program
            elif line.startswith("RESULT model_guest T=") and guest:
                line = re.sub(r"\b(cycles|gas|gas_of_stage)=(\d+)", halved, line)
            out.append(line)
    return MADE_UP + "\n".join(out) + "\n"


class Figures(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.cards = m.CARDS
        m.CARDS = {}

    def tearDown(self):
        m.CARDS = self.cards
        self.tmp.cleanup()

    def path(self, body, name="record.md"):
        p = os.path.join(self.tmp.name, name)
        with open(p, "w", encoding="utf-8") as f:
            f.write(body)
        return p

    def run_main(self, *args):
        out = io.StringIO()
        with redirect_stdout(out):
            code = m.main(list(args))
        return code, out.getvalue()

    def refused(self, body, why):
        with self.assertRaises(SystemExit) as e:
            self.run_main(self.path(body))
        self.assertIn(why, str(e.exception))

    def test_the_gas_stage_by_stage_beside_m19s(self):
        code, out = self.run_main(self.path(text()))
        self.assertEqual(code, 0)
        old = m.M19.parse(m.M19.DEFAULT_RECORD)
        for key in m.KEYS:
            for g in old["guest"][key]:
                a = int(g["gas_of_stage"])
                self.assertIn(f"| {g['stage']} | {a:,d} | {a // 2:,d} | {(a // 2) / a:.3f} |", out)
            reported = int(old["guest"][key][-1]["gas"])
            self.assertIn(f"| every stage, as SP1 reports it | {reported:,d} | {reported // 2:,d} | "
                          f"{(reported // 2) / reported:.3f} |", out)
            rows = m.M19.input_bytes(old, key) * m.V.omitted_per_byte()
            self.assertIn(f"{reported + rows:,.0f} PGU and {reported // 2 + rows:,.0f} PGU", out)
        self.assertIn("47 tamper cases, each refused natively and in the guest with exit code 1", out)
        self.assertIn(f"800,000 bytes, SHA-256 {'9a' * 32}", out)

    def test_the_trials_are_set_beside_the_first(self):
        body = text() + ('\nTRIAL what="M19\'s guest" cycles=200 gas=1000\n'
                         'TRIAL what="with SP1\'s bump allocator" cycles=150 gas=800\n')
        code, out = self.run_main(self.path(body))
        self.assertEqual(code, 0)
        self.assertIn("M19's guest: 1,000 PGU reported, 200 cycles; 1.000 of the first", out)
        self.assertIn("with SP1's bump allocator: 800 PGU reported, 150 cycles; 0.800 of the first", out)

    def test_each_rule_broken_is_refused(self):
        self.refused(text(program=None), "the whole request's guest program is M19's: nothing changed")
        self.refused(text().replace('exit=1 public_values_bytes=0', 'exit=0 public_values_bytes=0', 1),
                     "is not refused as it should be")
        # A card's record whose SP1 proof is of another program, then one whose tensor proof is not M20's.
        card = self.path(base.record(), "card.md")
        m.CARDS = {"L40S": card}
        self.refused(text(program=PROGRAM.replace(base.VKEY, "0x00" + "34" * 31)), "is not of this guest program")
        self.refused(text(), "the tensor proof is not the one of")

    def test_without_a_record_it_says_so(self):
        code, out = self.run_main(os.path.join(self.tmp.name, "none.md"))
        self.assertEqual(code, 0)
        self.assertIn("no record yet", out)


if __name__ == "__main__":
    unittest.main()
