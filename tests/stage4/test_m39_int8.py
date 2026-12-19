#!/usr/bin/env python3
"""Tests of model/m39_int8.py: the bound of the card's int8 products' sums holds at Llama 3.2 1B's and Llama 3.1 8B's
sizes and at the largest the statement takes, with the constants of crates/tensor/full/src/block.rs and the pieces of
crates/tensor-card/include/card/lwitness.cuh; act_bits and qk_bits, written again in the script, give the widths
SPEC-0005's sizes give by hand; and the script stops where a constant would let a sum reach 2^31 or a piece leave int8.

Run: python3 -I tests/stage4/test_m39_int8.py
"""
import contextlib
import importlib.util
import io
import os
import subprocess
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
SCRIPT = os.path.join(ROOT, "model", "m39_int8.py")

spec = importlib.util.spec_from_file_location("m39_int8", SCRIPT)
M = importlib.util.module_from_spec(spec)
spec.loader.exec_module(M)


class Bound(unittest.TestCase):
    def test_it_runs_and_holds(self):
        out = subprocess.run([sys.executable, "-I", SCRIPT], capture_output=True, text=True, timeout=60)
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("Every sum of every pair of pieces and every whole sum is below 2^31 (derived).", out.stdout)
        for name in ("Llama 3.2 1B", "Llama 3.1 8B", "the statement's largest, heads of 64", "the statement's largest, heads of 2048"):
            self.assertEqual(sum(l.startswith(f"BOUND {name} |") for l in out.stdout.splitlines()), 7, name)

    def test_the_constants_are_the_codes(self):
        c = M.constants()
        self.assertEqual((c["ACT_BITS_MAX"], c["QK_BITS_MAX"], c["P_BITS"], c["V_MAX"], c["MAX_LOG_T"], c["PIECE_BITS"]),
                         (14, 12, 16, 2**14 - 1, 10, 7))

    def test_the_widths_are_those_by_hand(self):
        c = M.constants()
        # n 128 (2^b - 1) <= 2^31 - 1: 2^18 (2^13 - 1) fits and 2^18 (2^14 - 1) does not.
        for n, b in ((2048, 13), (4096, 12), (8192, 11), (14336, 10), (16384, 10), (16, 14)):
            self.assertEqual(M.act_bits(n, c), b, n)
        # dh (2^b - 1)^2 <= 2^31 - 1.
        for dh, b in ((64, 12), (128, 12), (2048, 10), (2, 12)):
            self.assertEqual(M.qk_bits(dh, c), b, dh)

    def test_a_piece_outside_int8_stops_it(self):
        c = dict(M.constants(), PIECE_BITS=6)
        with self.assertRaises(SystemExit):
            M.pieces(-(2**14 - 1), 2**14 - 1, 2, c)
        self.assertEqual(M.pieces(-(2**14), 2**14 - 1, 2, M.constants()), [(0, 127), (-128, 127)])

    def test_a_larger_value_stops_it(self):
        # Values of 2^20 in the mix do not fit two pieces of 7 bits.
        c = dict(M.constants(), V_MAX=2**20 - 1)
        with self.assertRaises(SystemExit):
            M.bound(M.models()[0][1], c)

    def test_a_sum_past_2_31_stops_it(self):
        # Weights of 2^18 would make the mix's whole sum 2^18 V_MAX, past 2^31: the script stops on it.
        real = M.constants
        try:
            M.constants = lambda: dict(real(), P_BITS=18)
            with self.assertRaises(SystemExit) as stop, contextlib.redirect_stdout(io.StringIO()):
                M.main(["m39_int8.py"])
            self.assertIn("product 3, mix: the whole sum reaches", str(stop.exception))
        finally:
            M.constants = real

    def test_the_mix_bound_is_the_weights_sum(self):
        # The weights of a row sum to at most 2^16, each floor(e floor(2^62 / sum e) / 2^46): the whole sum's bound is
        # 2^16 V_MAX whatever the positions.
        c = M.constants()
        for name, s in M.models():
            whole = {r[0]: r[3] for r in M.bound(s, c)}
            self.assertEqual(whole["3, mix"], 2**16 * (2**14 - 1), name)


if __name__ == "__main__":
    unittest.main()
