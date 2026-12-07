#!/usr/bin/env python3
"""Tests of model/m16_cards.py, the projection of roadmap item 13 from the times of the bench of crates/tensor-gpu,
on records made up here: every unit time is 1 ns (each pass's time is its size times 10^-9 s), the 8-bit
product runs at 10^14 multiply-accumulates a second on one card and 2 x 10^14 on the other, so each part can be
worked out by hand from the counts. Then the record's rules, each broken in a copy and refused: a pass at the
sizes of `bench time --quick`, an 8-bit product that was not exact, a check that failed, a shape missing, two
sections of one card. And that what the script takes from model/stage4_b.py is what that script prints. The
records say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m16_cards.py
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
import m16_cards as m  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m16_cards.py: no number here is a measurement\n"
NS = 1e-9


def card_lines(name, gemm_rate, smallest=None, quick=False, exact="yes", failed=False, drop_shape=False):
    out = [f'RESULT device name="{name}" cc=9.0 sms=132 clock_khz=1980000 memory_bytes=150000000000']
    out += [f"CHECK encode ok h={h}" for h in (1, 3, 10)]
    out.append("CHECK zero_check FAIL n=14" if failed else "CHECK zero_check ok n=14")
    out.append(f"CHECKS {'FAILED' if failed else 'PASSED'}: {1 if failed else 0} failed")
    for name_, (key, size) in m.PASSES.items():
        if quick and name_ == "encode":
            size >>= 6
        extra = " cols=8" if name_ == "combine" else ""
        out.append(f"RESULT pass={name_} seconds={size * NS:.12f} min={size * NS:.12f} reps=5{extra} {key}={size}")
    for model, shapes in m.GEMM_SHAPES.items():
        for i, (mm, k, n) in enumerate(shapes):
            if drop_shape and i == 2:
                continue
            macs = mm * k * ((n + 15) // 16 * 16)
            rate = gemm_rate * (1 + i)          # the lowest of a model's three is the first
            out.append(f"RESULT pass=gemm_i8 seconds={macs / rate:.9f} min={macs / rate:.9f} reps=5 model={model} "
                       f"m={mm} k={k} n={n} n_run={(n + 15) // 16 * 16} macs={macs} per_second={rate:.6e} "
                       f"exact={exact}")
    if smallest is not None:
        out.append(f"RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 "
                   f"prove_s={smallest} requests=1")
    return out


def record(cards):
    text = MADE_UP + "\n# M16, made up\n\nSome prose.\n\n"
    for i, (title, lines) in enumerate(cards, 1):
        text += f"## Card {i}: {title}\n\n```\n" + "\n".join(lines) + "\n```\n\n"
    return text + "## After the cards\n\nRESULT pass=encode seconds=99 elements=1 (outside a card: not read)\n"


class Projection(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.base = m.baseline()
        cls.dir = tempfile.TemporaryDirectory()

    @classmethod
    def tearDownClass(cls):
        cls.dir.cleanup()

    def write(self, text):
        path = os.path.join(self.dir.name, f"r{abs(hash(text))}.md")
        with open(path, "w") as f:
            f.write(text)
        return path

    def good(self):
        return self.write(record([("NVIDIA L40S", card_lines("NVIDIA L40S", 1e14)),
                                  ("NVIDIA H200", card_lines("NVIDIA H200", 2e14, smallest=2.5))]))

    def test_every_part_is_its_count_times_the_unit_time(self):
        cards = m.parse(self.good())
        for word in ("L40S", "H200"):
            m.require("made up", word, cards[word])
        ut = m.unit_times(cards["L40S"])
        for name in ("encode", "sha_block", "sha_final", "leaf", "node", "zero_point", "gkr_leaf", "batching",
                     "cell"):
            self.assertAlmostEqual(ut[name], NS, delta=1e-15)
        self.assertAlmostEqual(ut["combine"], NS / 8, delta=1e-15)     # 8 columns a position
        self.assertAlmostEqual(ut["opening"], 2 * NS, delta=1e-15)     # a codeword of 2^25 is a column of 2^24
        self.assertEqual(m.gemm_rate(cards["L40S"], "gpt2"), 1e14)
        self.assertEqual(m.gemm_rate(cards["H200"], "gemma3"), 2e14)
        k = m.counts_of(self.base, "gpt2")
        parts = dict((name, (a, b)) for name, a, b in m.project(self.base, "gpt2", "L40S", ut, 1e14))
        want = {
            "the commitment: encoding": k["elements"] * NS,
            "the commitment: hashing": k["rows"] * (k["blocks"] + 2) * NS,
            "zero-checks": k["cells"] * self.base["points_per_cell"] * NS,
            "lookup arguments": k["leaves"] * NS,
            "matrix-product sumchecks": k["sumcheck_macs"] / 1e14,
            "batching, and the openings": k["elements"] * NS + (k["elements"] + k["elements_w"]) * (NS + 3 * NS / 8)
                                          + (k["column"] + k["column_w"]) * 2 * NS,
        }
        for name, v in want.items():
            self.assertAlmostEqual(parts[name][0], v, delta=v * 1e-9, msg=name)
            self.assertEqual(parts[name][1], 0.0, msg=name)
        fwd, untimed = parts["the forward pass and its cells"]
        self.assertAlmostEqual(fwd, k["macs"] / 1e14 + k["cells"] * NS, delta=fwd * 1e-9)
        self.assertGreater(untimed, 0.0)

    def test_the_sp1_part_takes_the_cards_own_smallest_proof(self):
        cards = m.parse(self.good())
        sp1, small, how = m.sp1_part(self.base, "gpt2", "H200", cards["H200"])
        self.assertEqual(small, 2.5)
        self.assertAlmostEqual(sp1, 2.5 + self.base["gas_s"]["gpt2"], places=9)
        self.assertIn("measured on this H200", how)
        sp1, small, how = m.sp1_part(self.base, "gpt2", "L40S", cards["L40S"])
        self.assertEqual(small, self.base["small"])
        self.assertIn("M12's third machine", how)

    def test_the_printed_projection_and_the_stop_rule(self):
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(m.main([self.good()]), 0)
        text = out.getvalue()
        for line in ("-- GPT-2 124M on this L40S", "-- Gemma 3 270M on this L40S", "-- GPT-2 124M on this H200",
                     "the bench's 4 checks passed", "B's stop rule (D-025)"):
            self.assertIn(line, text)
        self.assertNotIn("Gemma 3 270M on this H200", text)    # no serving time of it there

    def test_the_record_is_refused_when(self):
        cases = {
            "a pass at the sizes of --quick": [("NVIDIA L40S", card_lines("NVIDIA L40S", 1e14, quick=True))],
            "an 8-bit product not exact": [("NVIDIA L40S", card_lines("NVIDIA L40S", 1e14, exact="NO"))],
            "the check failed": [("NVIDIA L40S", card_lines("NVIDIA L40S", 1e14, failed=True))],
            "a shape missing": [("NVIDIA L40S", card_lines("NVIDIA L40S", 1e14, drop_shape=True))],
            "two sections of one card": [("NVIDIA L40S", card_lines("NVIDIA L40S", 1e14))] * 2,
            "a section of another card": [("NVIDIA A100", card_lines("NVIDIA A100", 1e14))],
            "a device line of another card": [("NVIDIA L40S", card_lines("NVIDIA H200", 1e14))],
        }
        for what, cards in cases.items():
            with self.subTest(what):
                with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
                    m.main([self.write(record(cards))])

    def test_no_record_yet_is_not_an_error(self):
        was = m.DEFAULT_RECORD
        m.DEFAULT_RECORD = os.path.join(self.dir.name, "none.md")
        try:
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(m.main([]), 0)
            self.assertIn("no record of the cards yet", out.getvalue())
        finally:
            m.DEFAULT_RECORD = was

    def test_what_it_takes_from_stage4_b_is_what_that_script_prints(self):
        b = self.base
        pl, n = b["plans"]["gpt2"], b["cells"]["gpt2"]
        sp1 = b["small"] + b["gas_s"]["gpt2"]
        serving = b["serving"]["L40S", "gpt2"][0]
        e = m.B.estimate(pl, n, "L40S", serving, sp1, b["share"]["gpt2"], b["counts"])
        at_share = next(case[3] for case in e["cases"] if case[0] == m.B.SCENARIOS[1][0])
        out = io.StringIO()
        with redirect_stdout(out):
            m.B.main([])
        text = out.getvalue()
        self.assertIn(f"SP1's own part: {sp1:.2f} s", text)
        self.assertIn(f"{at_share:,.0f} times serving", text)
        self.assertIn(f"{b['share']['gpt2'] * 100:.2f} %", text)


if __name__ == "__main__":
    unittest.main()
