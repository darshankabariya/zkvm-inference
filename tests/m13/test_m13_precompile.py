#!/usr/bin/env python3
"""Tests of model/m13_precompile.py: the figures read from SP1's source, the reading of a record of
milestone M13 and of SP1's key files, on made-up input that says so in its first line, and the script on
the record of M13 itself.

Run: python3 -I tests/m13/test_m13_precompile.py
"""
import io
import os
import struct
import sys
import tempfile
import unittest
from contextlib import redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
sys.path.insert(0, os.path.join(ROOT, "model"))
import m13_precompile as m  # noqa: E402

MADE_UP = os.path.join(HERE, "made-up-m13-record.md")


class FromTheSource(unittest.TestCase):
    def test_a_call_of_the_256_bit_operation(self):
        # (3 x 477 + 297) + (3 x 65 + 93) = 1728 + 288 = 2016 units, over 191.
        self.assertAlmostEqual(m.call_gas(), 2016 / 191)
        self.assertEqual(f"{m.call_gas():.3f}", "10.555")

    def test_a_word_met_first_in_a_shard(self):
        # 20 + 2 x 241 = 502 columns, 4 + 2 x 216 = 436 constraints: (1506 + 436) / 191.
        self.assertAlmostEqual(m.first_touch_gas(), 1942 / 191)

    def test_the_shapes_of_the_release(self):
        self.assertEqual(m.combinations(), (5808, 33))
        self.assertEqual(m.clusters(), 32)
        self.assertEqual(m.shapes(32), 185_862)
        self.assertEqual(m.shapes(m.clusters(7, 23)), 197_478)

    def test_every_instruction_has_a_table(self):
        self.assertAlmostEqual(m.instructions_gas(["ld", "mul", "bne"]),
                               (3 * (39 + 82 + 45) + 24 + 61 + 49) / 191)
        # The ecall also pays the row of the 256-bit table.
        self.assertAlmostEqual(m.instructions_gas(["ecall"]), m.call_gas())
        with self.assertRaises(SystemExit):
            m.instructions_gas(["vadd.vv"])

    def test_the_rows_of_a_dedicated_table(self):
        lower, upper = m.table_term("dot")
        cols = sum(m.ARITH.values()) + 3 * m.ACCESS_COLUMNS
        self.assertAlmostEqual(lower, (3 * cols + m.ARITH_CONSTRAINTS + 3 * m.ACCESS_CONSTRAINTS) / 191)
        self.assertAlmostEqual(upper, (3 * 477 + 297) / 191)
        shared, _ = m.table_term("shared", 64)
        self.assertLess(shared, lower)
        one, _ = m.table_term("shared", 1)
        self.assertAlmostEqual(one, lower)


class KeyFiles(unittest.TestCase):
    def test_a_made_up_map_and_verifier_file(self):
        with tempfile.TemporaryDirectory() as d:
            prover = os.path.join(d, "sp1-prover-6.10.0", "src")
            verifier = os.path.join(d, "sp1-verifier-6.10.0", "vk-artifacts")
            os.makedirs(prover)
            os.makedirs(verifier)
            # Made-up files of the layouts H17 reads, with the release's counts.
            for name, n in (("vk_map.bin", 185_862), ("vk_map_dummy.bin", 3)):
                with open(os.path.join(prover, name), "wb") as f:
                    f.write(struct.pack("<Q", n))
                    for i in reversed(range(n)):
                        f.write(struct.pack("<8I", *([i % 1000] * 8)) + struct.pack("<Q", i))
            with open(os.path.join(verifier, "verifier_vks.bin"), "wb") as f:
                f.write(struct.pack("<8I", *range(8)) + bytes([1]) + struct.pack("<Q", 185_862))
            out = io.StringIO()
            with redirect_stdout(out):
                m.print_sp1(d)
            text = out.getvalue()
            self.assertIn("185,862 keys, their indices 0 to 185,861, each once", text)
            self.assertIn("3 keys, their indices 0 to 2, each once", text)
            self.assertIn("agree: 185,862", text)
            # A map whose count is not the number of shapes is refused.
            with open(os.path.join(verifier, "verifier_vks.bin"), "wb") as f:
                f.write(struct.pack("<8I", *range(8)) + bytes([1]) + struct.pack("<Q", 10))
            with self.assertRaises(SystemExit), redirect_stdout(io.StringIO()):
                m.print_sp1(d)

    def test_a_map_of_another_length_is_refused(self):
        with tempfile.NamedTemporaryFile(delete=False) as f:
            f.write(struct.pack("<Q", 2) + bytes(40))
        try:
            with self.assertRaises(SystemExit):
                m.read_key_map(f.name)
        finally:
            os.unlink(f.name)


class MadeUpRecord(unittest.TestCase):
    def setUp(self):
        self.runs, self.loops = m.parse(MADE_UP)

    def test_the_runs_and_their_lines(self):
        self.assertEqual(sorted(self.runs), [("gpt2", "recorded", "16x16"), ("gpt2", "uint256", "16x16")])
        rec = self.runs["gpt2", "recorded", "16x16"]
        self.assertEqual((rec["cycles"], rec["gas"]), (1000, 2000))
        self.assertEqual(rec["regions"]["weight-pass-1-attn"], (300, 1))
        self.assertEqual(rec["checked"]["linear_rows"], 40)
        var = self.runs["gpt2", "uint256", "16x16"]
        self.assertEqual(var["syscalls"]["UINT256_MUL_CARRY"], 160)

    def test_the_loops_of_each_program(self):
        rec = self.loops["gpt2", "recorded"]
        # The loop of mode plain under its own heading is not taken.
        self.assertEqual(sorted(rec), ["intgpt2_check::Checked::linear", "intgpt2_check::checks::Scores::row"])
        self.assertEqual(len(rec["intgpt2_check::Checked::linear"]), 2)
        per, length = m.classify(rec)
        self.assertEqual(length["pass"], 5)       # 10 instructions, two terms
        self.assertEqual(length["linear"], 6)
        self.assertEqual(length["running"], 8)
        self.assertEqual(per["attention"], per["linear"])   # no attention sum loop: the linear one
        var = self.loops["gpt2", "uint256"]
        per_v, length_v = m.classify(var)
        self.assertAlmostEqual(per_v["linear"], m.instructions_gas(["lwu", "xor", "sd", "ecall", "bne"]))

    def test_a_loop_whose_count_is_wrong_is_refused(self):
        with open(MADE_UP, encoding="utf-8") as f:
            text = f.read().replace("6 instructions at", "7 instructions at", 1)
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(text)
        try:
            with self.assertRaises(SystemExit):
                m.parse(f.name)
        finally:
            os.unlink(f.name)

    def test_the_kinds_of_multiply_accumulate(self):
        k = m.macs("gpt2", "16x16", {"weight_pass": 100, "linear_rows": 40, "attention": 12 * 12 * 32 * 64 + 7})
        self.assertEqual(k, {"pass": 100, "linear": 40, "running": 12 * 12 * 32 * 64, "attention": 7})


class TheRecord(unittest.TestCase):
    def test_the_script_on_the_record_of_m13(self):
        if not m.parse(m.DEFAULT_RECORD)[0]:
            self.skipTest("the record of M13 holds no run yet")
        out = io.StringIO()
        with redirect_stdout(out):
            results = m.main([])
        text = out.getvalue()
        self.assertIn("the recorded program's runs give the cycles and the prover gas of the record of M12", text)
        for model in m.MODELS:
            gas, rows = results[model, "512x512"]
            # The ceiling below the lower bound, the lower below the upper, the upper below the run.
            self.assertLess(rows["ceiling"], rows["lower"])
            self.assertLess(rows["lower"], rows["upper"])
            self.assertLess(rows["upper"], gas)


if __name__ == "__main__":
    unittest.main()
