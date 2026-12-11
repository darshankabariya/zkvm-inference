#!/usr/bin/env python3
"""Tests of model/m16_cards.py, the projection of roadmap item 13 from the times of the bench of crates/tensor-gpu,
on records made up here in the bench's own line formats (crates/tensor-gpu/cuda/bench.cu: `info`, `check` and
`time` each begin with the device's line, so a record has it three times).

Each pass has a unit time of its own, a different whole number of nanoseconds, so that a time taken for another
pass's shows. The full request's counts of GPT-2 124M are typed here by hand, each with where it comes from, and
not taken from the script; each part, the sum and the multiple of serving are worked out from them and compared
with what the script computes and prints. The stop rule's line is asserted on three records: over the line on
both cards, under it on both, and over it on one only. Then the control, and the record's rules, each broken in a
copy and refused. The records say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m16_cards.py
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
import m16_cards as m  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m16_cards.py: no number here is a measurement\n"
NS = 1e-9
# Nanoseconds a unit of each pass's size: every one different, and none a multiple of another.
UNIT_NS = {"encode": 2, "sha_block": 3, "sha_final": 5, "leaves": 7, "tree": 11, "zero_check": 13, "gkr": 17,
           "batching": 19, "combine": 23, "opening": 29, "cells": 31}
# What the bench prints before `seconds=` on each pass's line (bench.cu, run_time).
BEFORE = {"encode": " h=24", "zero_check": " log_t=12", "gkr": " k=24", "batching": " n=24", "combine": " cols=8",
          "opening": " h=24"}
AFTER = {"sha_final": " remainder=2"}

# The full request of GPT-2 124M on 512 + 512 tokens, typed by hand (docs/07-stage4-build-b.md, sections 2 and 3).
GPT2 = {
    "macs": 232_816_115_712,           # 116,408,057,856 multiply-accumulates: two bytes of a cell, one of a weight
    "cells": 3_506_852_864,            # the cells, with boxes
    "elements": 3_523_215_360,         # 210 columns of 2^24
    "elements_w": 134_217_728,         # the weights: 8 columns of 2^24
    "rows": 33_554_432,                # 2^25 rows of the codeword at rate 1/2
    "blocks": 27,                      # 210 elements of 8 bytes and 9 of padding, in blocks of 64 bytes
    "leaves": 3_279_537_152,           # 12 arguments of 249,671,680 leaves and 2 of 141,738,496
    "column": 16_777_216,              # a column of the request, 2^24
    "column_w": 16_777_216,            # and of the weights
    "sumcheck_macs": 8_256_200_512,    # 16 bytes x (124,663,284 weights + 2 x 195,674,624 results)
}
POINTS_PER_CELL = 1024 * 4096 / 55_735_333    # the slice at 1,024 positions: its points over its cells (M15's record)
SERVING_L40S = 0.026459554036458333           # GPU-seconds a reply of GPT-2 124M, M12's third machine (measured)
SERVING_H200 = 0.013805526826822916           # the benchmark's (asserted), its run of 9 Dec 2026
SMALLEST_M12 = 1.606                          # SP1's smallest proof on M12's third machine, seconds (measured)
DEVICE = ('RESULT device name="{name}" cc=8.9 sms=142 clock_khz=2520000 memory_bytes=48305799168 '
          'memory_clock_khz=10000000 bus_bits=384 l2_bytes=100663296 runtime=13000 driver=13000')
# The line of scripts/m5-gpu-run.sh for SP1's smallest proof, as model/m16_cards.py reads it.
SMALLEST_LINE = ("RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 "
                 "prove_s={seconds} requests=1")


def gemm_lines(rate, reps=5, exact="yes", drop=False):
    out = []
    for model, shapes in m.GEMM_SHAPES.items():
        for i, (mm, k, n) in enumerate(shapes):
            if drop and i == 2:
                continue
            n_run = (n + 15) // 16 * 16
            macs = mm * k * n_run
            r = rate * (1 + i)                  # the lowest of a model's three is the first
            out.append(f"RESULT pass=gemm_i8 seconds={macs / r:.9f} min={macs / r:.9f} reps={reps} model={model} "
                       f"m={mm} k={k} n={n} n_run={n_run} pieces={1 + n_run // 65536} macs={macs} "
                       f"per_second={r:.6e} values=large exact={exact}")
    return out


def bench_outputs(name, gemm_rate, scale=1.0, quick=False, failed=False, gemm=None):
    """What `bench info`, `bench check` and `bench time` print (three lists of lines), made up."""
    device = DEVICE.format(name=name)
    info = [device]
    check = [device] + [f"CHECK encode ok h={h}" for h in (1, 3, 10)]
    check.append("CHECK zero_check FAIL n=14" if failed else "CHECK zero_check ok n=14")
    check.append(f"CHECKS {'FAILED' if failed else 'PASSED'}: {1 if failed else 0} failed")
    time = [device,
            "RESULT op=gl_mul seconds=0.010000000 min=0.010000000 reps=5 ops=1e9 per_second=1.000000e+11 "
            "threads=581632 iters=4096",
            "RESULT copy seconds=0.100000000 min=0.100000000 reps=5 bytes=4294967296 per_second=4.294967e+10",
            "RESULT pass=twiddles logn=25 seconds=0.010000000 min=0.010000000 reps=5 entries=67108863"]
    for name_, (key, size) in m.PASSES.items():
        if quick and name_ == "encode":
            size >>= 6
        s = size * UNIT_NS[name_] * NS * scale
        time.append(f"RESULT pass={name_}{BEFORE.get(name_, '')} seconds={s:.9f} min={s:.9f} reps=5 "
                    f"{key}={size}{AFTER.get(name_, '')}")
    time += gemm_lines(gemm_rate) if gemm is None else gemm
    return info, check, time


def card_lines(name, gemm_rate, smallest=None, devices=3, **more):
    """A card's section of a record: the three outputs one after the other, as scripts/m16-gpu.sh saves them
    (`devices=1`: with the device's line once), and the line of SP1's smallest proof."""
    info, check, time = bench_outputs(name, gemm_rate, **more)
    out = info + check + time + ["TIME exit=0 wall_s=600"]
    if devices == 1:
        out = info + check[1:] + time[1:]
    if smallest is not None:
        out.append(SMALLEST_LINE.format(seconds=smallest))
    return out


def record(cards):
    text = MADE_UP + "\n# M16, made up\n\nSome prose.\n\n"
    for i, (title, lines) in enumerate(cards, 1):
        text += f"## Card {i}: {title}\n\n```\n" + "\n".join(lines) + "\n```\n\n"
    return text + "## After the cards\n\nRESULT pass=encode seconds=99 elements=1 (outside a card: not read)\n"


def by_hand(k, rate, scale=1.0):
    """Seconds of each part from the typed counts and UNIT_NS, without what the bench does not time."""
    u = {name: v * NS * scale for name, v in UNIT_NS.items()}
    return {
        "the forward pass and its cells": k["macs"] / rate + k["cells"] * u["cells"],
        "the commitment: encoding": k["elements"] * u["encode"],
        # a row: 26 blocks of eight elements, its last block, its leaf, its share of the tree
        "the commitment: hashing": k["rows"] * (26 * u["sha_block"] + u["sha_final"] + u["leaves"] + u["tree"]),
        "zero-checks": k["cells"] * POINTS_PER_CELL * u["zero_check"],
        "lookup arguments": k["leaves"] * u["gkr"],
        "matrix-product sumchecks": k["sumcheck_macs"] / rate,
        # the encoding again; the batching and three elements combined, each an eighth of a position of 8 columns;
        # a column's opening, timed on a codeword of twice the column
        "batching, and the openings": k["elements"] * u["encode"]
        + (k["elements"] + k["elements_w"]) * (u["batching"] + 3 * u["combine"] / 8)
        + (k["column"] + k["column_w"]) * 2 * u["opening"],
    }


class Projection(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.base = m.baseline()
        cls.dir = tempfile.TemporaryDirectory()
        cls.n = 0

    @classmethod
    def tearDownClass(cls):
        cls.dir.cleanup()

    def write(self, text):
        Projection.n += 1
        path = os.path.join(self.dir.name, f"r{Projection.n}.md")
        with open(path, "w") as f:
            f.write(text)
        return path

    def two_cards(self, scale=1.0, scale_h200=None, l40s_smallest=2.0):
        return self.write(record([
            ("NVIDIA L40S", card_lines("NVIDIA L40S", 1e14, smallest=l40s_smallest, scale=scale)),
            ("NVIDIA H200", card_lines("NVIDIA H200", 2e14, smallest=2.5,
                                       scale=scale if scale_h200 is None else scale_h200))]))

    def printed(self, path):
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(m.main([path]), 0)
        return out.getvalue()

    def test_the_counts_are_the_ones_typed_here(self):
        k = m.counts_of(self.base, "gpt2")
        for name, v in GPT2.items():
            self.assertEqual(k[name], v, name)
        self.assertAlmostEqual(self.base["points_per_cell"], POINTS_PER_CELL, places=15)
        self.assertEqual(self.base["serving"]["L40S", "gpt2"][0], SERVING_L40S)
        self.assertEqual(self.base["serving"]["H200", "gpt2"][0], SERVING_H200)
        self.assertEqual(self.base["small"], SMALLEST_M12)

    def test_every_unit_time_is_its_own_pass(self):
        cards = m.parse(self.two_cards())
        for word in ("L40S", "H200"):
            m.require("made up", word, cards[word])
        ut = m.unit_times(cards["L40S"])
        want = {"encode": 2, "sha_block": 3, "sha_final": 5, "leaf": 7, "node": 11, "zero_point": 13, "gkr_leaf": 17,
                "batching": 19, "combine": 23 / 8, "opening": 2 * 29, "cell": 31}
        self.assertEqual(set(ut), set(want))
        for name, ns in want.items():
            self.assertAlmostEqual(ut[name], ns * NS, delta=1e-16, msg=name)
        self.assertEqual(m.gemm_rate(cards["L40S"], "gpt2"), 1e14)
        self.assertEqual(m.gemm_rate(cards["H200"], "gemma3"), 2e14)

    def test_every_part_is_its_typed_count_times_its_unit_time(self):
        cards = m.parse(self.two_cards())
        parts = {name: (a, b) for name, a, b in m.project(self.base, "gpt2", "L40S", m.unit_times(cards["L40S"]),
                                                          1e14)}
        want = by_hand(GPT2, 1e14)
        self.assertEqual(set(parts), set(want))
        for name, v in want.items():
            self.assertAlmostEqual(parts[name][0], v, delta=v * 1e-9, msg=name)
            if name != "the forward pass and its cells":
                self.assertEqual(parts[name][1], 0.0, msg=name)
        self.assertGreater(parts["the forward pass and its cells"][1], 0.0)     # what the bench does not time

    def test_the_printed_multiple_is_the_sum_over_the_serving_time(self):
        path = self.two_cards()
        text = self.printed(path)
        cards = m.parse(path)
        for word, rate, small, serving in (("L40S", 1e14, 2.0, SERVING_L40S), ("H200", 2e14, 2.5, SERVING_H200)):
            untimed = m.project(self.base, "gpt2", word, m.unit_times(cards[word]), rate)[0][2]
            tensor = sum(by_hand(GPT2, rate).values()) + untimed
            total = tensor + small + self.base["gas_s"]["gpt2"]
            block = text.split(f"-- GPT-2 124M on this {word}")[1].split("\n-- ")[0].split("\n== ")[0]
            got = re.search(r"in all ([\d,.]+) s, ([\d,]+) times serving \(projected\)", block)
            self.assertIsNotNone(got, word)
            self.assertAlmostEqual(float(got.group(1).replace(",", "")), total, delta=0.006, msg=word)
            self.assertEqual(got.group(2), f"{total / serving:,.0f}", word)
            self.assertIn(f"the tensor proof {tensor:,.2f} s", block)
            self.assertIn(f"the smallest proof measured on this {word}, {small:.3f} s", block)
        for line in ("-- Gemma 3 270M on this L40S", "the bench's 4 checks passed", "B's stop rule (D-025)"):
            self.assertIn(line, text)
        self.assertNotIn("Gemma 3 270M on this H200", text)    # no serving time of it there

    def test_the_stop_rule_is_met_only_over_the_line_on_every_card(self):
        def multiples(scale, word, rate, small, serving):
            return (sum(by_hand(GPT2, rate, scale).values()) + small + self.base["gas_s"]["gpt2"]) / serving

        # Without what the bench does not time, which only adds: the unit times as they are put the L40S under the
        # line and the H200 over it; five times slower, both over; five times faster, both under.
        self.assertLess(multiples(1.0, "L40S", 1e14, 2.0, SERVING_L40S), 15_000)
        self.assertGreater(multiples(1.0, "H200", 2e14, 2.5, SERVING_H200), m.B.LINE)
        self.assertGreater(multiples(5.0, "L40S", 1e14, 2.0, SERVING_L40S), m.B.LINE)
        for what, path, want in (("both over", self.two_cards(scale=5.0), "met"),
                                 ("both under", self.two_cards(scale=0.2), "not met"),
                                 ("the H200 over, the L40S under", self.two_cards(scale=1.0), "not met"),
                                 ("the L40S over, the H200 under", self.two_cards(scale=5.0, scale_h200=0.2),
                                  "not met")):
            with self.subTest(what):
                line = next(ln for ln in self.printed(path).splitlines() if ln.startswith("== B's stop rule"))
                self.assertIn(f"on every card timed: {want} (the L40S ", line)
                got = [int(x.replace(",", "")) for x in re.findall(r"the \w+ ([\d,]+) times", line)]
                self.assertEqual(len(got), 2)
                self.assertEqual(want == "met", all(v > m.B.LINE for v in got))

    def test_the_sp1_part_takes_the_cards_own_smallest_proof(self):
        cards = m.parse(self.two_cards(l40s_smallest=None))
        sp1, small, how = m.sp1_part(self.base, "gpt2", "H200", cards["H200"])
        self.assertEqual(small, 2.5)
        self.assertAlmostEqual(sp1, 2.5 + self.base["gas_s"]["gpt2"], places=9)
        self.assertIn("measured on this H200", how)
        sp1, small, how = m.sp1_part(self.base, "gpt2", "L40S", cards["L40S"])
        self.assertEqual(small, SMALLEST_M12)
        self.assertIn("M12's third machine", how)

    def test_the_control_is_the_smallest_proofs_ratio_on_the_l40s(self):
        cards = m.parse(self.two_cards(l40s_smallest=2.0))
        ratio, text = m.control(self.base, "L40S", cards["L40S"])
        self.assertAlmostEqual(ratio, 2.0 / SMALLEST_M12, places=12)
        self.assertIn(f"{2.0 / SMALLEST_M12:.3f} times the 1.606 s of M12's third machine", text)
        self.assertEqual(m.control(self.base, "H200", cards["H200"])[0], None)
        self.assertIn("no control", m.control(self.base, "H200", cards["H200"])[1])
        printed = self.printed(self.two_cards(l40s_smallest=None))
        self.assertIn("NO CONTROL: no smallest proof was made on this machine", printed)
        self.assertNotIn("NO CONTROL", self.printed(self.two_cards()))

    def test_the_form_of_the_lookup_arguments_is_said_beside_each_multiple(self):
        text = self.printed(self.two_cards())
        self.assertEqual(text.count("with one instance an argument"), 3)
        self.assertEqual(text.count("with the slice's form before Q35, all through: every side padded"), 3)
        self.assertEqual(text.count("with the slice's verifier before Q35, on the design's boxes"), 3)
        self.assertGreater(self.base["forms_s"]["gpt2"]["padded"], self.base["gas_s"]["gpt2"])
        # every side padded is more cells, and the tensor proof is taken as that many times its time
        more = self.base["forms_cells"]["gpt2"]
        self.assertEqual(more["boxes"], 1.0)
        self.assertAlmostEqual(more["padded"], 5_996_412_928 / 3_506_852_864)
        self.assertEqual(text.count(f"{more['padded']:.2f} times the cells, the tensor proof taken as that many"), 2)

    def test_the_record_is_refused_when(self):
        good = gemm_lines(1e14)
        stray = good + ["RESULT pass=gemm_i8 seconds=0.001000000 min=0.001000000 reps=1 model=gpt2 m=16 k=16 n=16 "
                        "n_run=16 pieces=1 macs=4096 per_second=4.096000e+06 values=large exact=yes"]
        zero = [ln.replace("seconds=", "seconds=0.000000000 was=", 1) if i == 0 else ln for i, ln in enumerate(good)]
        wrong_rate = [re.sub(r"per_second=\S+", "per_second=1.000000e+03", ln) if i == 0 else ln
                      for i, ln in enumerate(good)]
        l40s = lambda **kw: [("NVIDIA L40S", card_lines("NVIDIA L40S", 1e14, **kw))]      # noqa: E731
        other_device = card_lines("NVIDIA L40S", 1e14)
        other_device[1] = other_device[1].replace("sms=142", "sms=141")
        zero_pass = [re.sub(r"seconds=\S+ min=\S+", "seconds=0.000000000 min=0.000000000", ln)
                     if ln.startswith("RESULT pass=tree") else ln for ln in card_lines("NVIDIA L40S", 1e14)]
        cases = {
            "a pass at the sizes of --quick": l40s(quick=True),
            "an 8-bit product not exact": l40s(gemm=gemm_lines(1e14, exact="NO")),
            "the check failed": l40s(failed=True),
            "a shape missing": l40s(gemm=gemm_lines(1e14, drop=True)),
            "a product of a shape that is no model's, timed once": l40s(gemm=stray),
            "a product timed fewer than five times": l40s(gemm=gemm_lines(1e14, reps=4)),
            "a product twice": l40s(gemm=good + good[:1]),
            "a product with a time of zero": l40s(gemm=zero),
            "a product whose rate is not its count over its time": l40s(gemm=wrong_rate),
            "a pass with a time of zero": [("NVIDIA L40S", zero_pass)],
            "two sections of one card": l40s() * 2,
            "a section of another card": [("NVIDIA A100", card_lines("NVIDIA A100", 1e14))],
            "a device line of another card": [("NVIDIA L40S", card_lines("NVIDIA H200", 1e14))],
            "two device lines that differ": [("NVIDIA L40S", other_device)],
        }
        for what, cards in cases.items():
            with self.subTest(what):
                with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
                    m.main([self.write(record(cards))])

    def test_one_device_line_or_three_alike_are_one_card(self):
        for devices in (1, 3):
            with self.subTest(devices=devices):
                lines = card_lines("NVIDIA L40S", 1e14, devices=devices)
                self.assertEqual(sum(ln.startswith("RESULT device") for ln in lines), devices)
                self.assertIn("-- GPT-2 124M on this L40S", self.printed(self.write(record([("NVIDIA L40S", lines)]))))

    def test_the_gpu_hours_are_the_machines_lifetimes_summed(self):
        # 6 min 0 s, 8 min 30 s and 20 min 6 s, typed here: 0.100 + 0.1417 + 0.335 = 0.5767 GPU-hours
        lines = ['MACHINE card="NVIDIA L40S" created=2026-12-07T20:28:00Z released=2026-12-07T20:34:00Z run=none',
                 'MACHINE card="NVIDIA L40S" created=2026-12-07T20:34:30Z released=2026-12-07T20:43:00Z run=card1',
                 'MACHINE card="NVIDIA H200" created=2026-12-07T20:39:00Z released=2026-12-07T20:59:06Z run=card2']
        text = record([("NVIDIA L40S", card_lines("NVIDIA L40S", 1e14, smallest=2.0))])
        out = self.printed(self.write(text + "## The machines\n\n```\n" + "\n".join(lines) + "\n```\n"))
        self.assertIn("NVIDIA L40S 0.100 (no run used); NVIDIA L40S 0.142 (card1); NVIDIA H200 0.335 (card2); "
                      "in all 0.577, of the cap of 2", out)
        self.assertNotIn("GPU-hours", self.printed(self.write(text)))      # no MACHINE line, no such line
        backwards = lines[0].replace("released=2026-12-07T20:34:00Z", "released=2026-12-07T20:27:00Z")
        with self.assertRaises(SystemExit) as stop:
            m.main([self.write(text + "\n" + backwards + "\n")])
        self.assertIn("released before it was created", str(stop.exception))

    def test_no_record_yet_is_not_an_error(self):
        was = m.DEFAULT_RECORD
        m.DEFAULT_RECORD = os.path.join(self.dir.name, "none.md")
        try:
            out = io.StringIO()
            with redirect_stdout(out):
                self.assertEqual(m.main([]), 0)
            self.assertIn("no record of the cards (", out.getvalue())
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
