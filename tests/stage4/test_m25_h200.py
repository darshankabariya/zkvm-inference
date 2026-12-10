#!/usr/bin/env python3
"""Tests of model/m25_h200.py, the figures of roadmap item 19's record, on records made up here: the H200's record
of tests/stage4/test_m20_card.py with the fields `tensor card-prove` prints since M22, and a serving run in the line
format of scripts/serve-gpt2.py.

Every time is made up; b, the multiple over it, the multiple over the benchmark's asserted time and the control are
worked out here by hand and compared with what the script prints. Then the record's rules, each broken in a copy and
refused. The records say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m25_h200.py
"""
import io
import os
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(ROOT, "model"))
sys.path.insert(0, HERE)
import m25_h200 as m  # noqa: E402
import test_m20_card as base  # noqa: E402
import test_m22_card as t22  # noqa: E402

# Made-up wall times of the timed runs: {max_num_seqs: (requests, [seconds])}.
WALLS = {256: (2048, [20.0, 21.0, 22.0]), 1024: (8192, [80.0, 82.0, 84.0])}


def serving_lines(walls=WALLS, n=512):
    out = []
    for level, (requests, seconds) in walls.items():
        for i, s in enumerate(seconds, 1):
            out.append(f"RESULT full-load n={n} max_num_seqs={level} run={i} requests={requests} "
                       f"reply_tokens={n * requests} wall_s={s:.3f} reply_tokens_per_s={n * requests / s:.1f} "
                       f"gpu_s_per_reply={s / requests:.4e}")
    return out


def record(serving=None, word="H200", card=None):
    card = [x.replace("table=card", t22.LAY) if x.startswith("RESULT card_prove") else x
            for x in base.card_lines(word)] if card is None else card
    text = base.record(card=card, word=word, machines=(("2026-12-08T19:00:00Z", "2026-12-08T19:45:00Z", "m25-h200"),))
    text = text.replace(base.MADE_UP, "MADE UP for tests/stage4/test_m25_h200.py: no number here is a measurement\n")
    serving = serving_lines() if serving is None else serving
    return text + "\n## The serving run on the same machine\n\n```text\n" + "\n".join(serving) + "\n```\n"


class Figures(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.l40s = m.L40S_RECORD
        m.L40S_RECORD = os.path.join(self.tmp.name, "no-l40s.md")

    def tearDown(self):
        m.L40S_RECORD = self.l40s
        self.tmp.cleanup()

    def path(self, text, name="record.md"):
        p = os.path.join(self.tmp.name, name)
        with open(p, "w", encoding="utf-8") as f:
            f.write(text)
        return p

    def run_main(self, *args):
        out = io.StringIO()
        with redirect_stdout(out):
            code = m.main(list(args))
        return code, out.getvalue()

    def refused(self, text, why):
        with self.assertRaises(SystemExit) as e:
            self.run_main(self.path(text))
        self.assertIn(why, str(e.exception))

    def test_the_multiple_over_this_machines_serving_worked_out_by_hand(self):
        code, out = self.run_main(self.path(record()))
        self.assertEqual(code, 0)
        # b: 21 s over 2,048 replies at 256, 82 s over 8,192 at 1,024, the faster; over all six runs the mean of each.
        b = 82.0 / 8192
        every = (sum(s / 2048 for s in WALLS[256][1]) + sum(s / 8192 for s in WALLS[1024][1])) / 6
        self.assertLess(b, 21.0 / 2048)
        total = base.WITNESS_S + base.PROOF_S + base.SP1_S
        self.assertIn(f"{b:.6f} at max_num_seqs 1024, the faster of 256, 1024", out)
        self.assertIn("the slowest 1.050 times the fastest", out)
        self.assertIn(f"{every:.6f} over all 6 timed runs", out)
        self.assertIn(f"this machine's b is {b / base.SERVING_H200:.3f} times it", out)
        self.assertIn(f"{total:.3f} s over {b:.6f} GPU-seconds of serving: {total / b:,.0f} times serving (derived), "
                      f"over the goal of 10,000", out)
        self.assertIn(f"over all 6 timed runs, {total / every:,.0f} times", out)
        self.assertIn(f"as M21's multiple was taken: {total / base.SERVING_H200:,.0f} times", out)
        self.assertIn(f"met (the H200 {total / b:,.0f} times)", out)        # over 20,000 on the one card read
        self.assertIn("NVIDIA H200 0.750 (m25-h200", out)

    def test_the_stop_rule_reads_the_l40s_of_the_same_build_too(self):
        l40s = t22.record(runs={})
        m.L40S_RECORD = self.path(l40s, "l40s.md")
        code, out = self.run_main(self.path(record()))
        self.assertEqual(code, 0)
        total = base.WITNESS_S + base.PROOF_S + base.SP1_S
        self.assertIn(f"not met (the H200 {total / (82.0 / 8192):,.0f} times, the L40S "
                      f"{total / base.SERVING_L40S:,.0f} times)", out)

    def test_each_rule_broken_is_refused(self):
        two = {256: WALLS[256], 1024: (8192, [80.0, 82.0])}
        self.refused(record(serving=serving_lines(two)), "fewer than three timed runs")
        self.refused(record(serving=serving_lines(n=64)), "no serving run of 512 + 512 tokens")
        bad = [x.replace("reply_tokens=1048576", "reply_tokens=1048575") for x in serving_lines()]
        self.refused(record(serving=bad), "is not 512 per request")
        self.refused(record(word="L40S"), "not on the L40S")
        self.refused(record(card=[x for x in base.card_lines("H200") if not x.startswith("CHECK")]),
                     "the card's check did not pass")

    def test_without_a_record_it_says_so(self):
        m_record = m.RECORD
        m.RECORD = os.path.join(self.tmp.name, "none.md")
        try:
            code, out = self.run_main()
        finally:
            m.RECORD = m_record
        self.assertEqual(code, 0)
        self.assertIn("no record yet", out)


if __name__ == "__main__":
    unittest.main()
