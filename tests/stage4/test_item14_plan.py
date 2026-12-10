#!/usr/bin/env python3
"""Tests of model/item14_plan.py, the plan of roadmap items 14 and 15 (docs/07-stage4-build-b.md, section 12).

The bytes each phase holds are worked out here by hand for GPT-2 124M's full request, from the counts typed with where
they come from; the piece is asserted for the laptop's memory and for made-up memories, larger and smaller; the hours
of M16's two machines are worked out from the times of its record's MACHINE lines, typed here; the laptop's time is
held to its phases; the shifts of Quantise are worked out by hand from SPEC-0003's bounds; and `--check` is shown to
refuse a note without one of the figures. Nothing here is a measurement.

Run: python3 -I tests/stage4/test_item14_plan.py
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
import item14_plan as p  # noqa: E402

GB = 1e9
CELLS = 3_506_852_864           # GPT-2 124M's full request, cut into boxes (docs/07, section 3)
COLUMNS = 210                   # of 2^24 cells (docs/07, section 2)
ROWS = 1 << 25                  # a column of 2^24 encoded at rate 1/2
LAPTOP = 25_769_803_776         # `sysctl -n hw.memsize` in research/runs/M15-q35-rerun.md


def quiet(fn, *args):
    out = io.StringIO()
    with redirect_stdout(out):
        r = fn(*args)
    return r, out.getvalue()


class Held(unittest.TestCase):
    def test_the_phases_hold_what_is_worked_out_by_hand(self):
        piece = 1 << 26
        phases, sizes = p.holds(CELLS, piece)
        trace, states, tree, column = 2 * CELLS, 96 * ROWS, 2 * ROWS * 32, 2 * ROWS * 8
        self.assertEqual((sizes["columns"], sizes["rows"]), (COLUMNS, ROWS))
        self.assertEqual(phases["the commitment of the request"], trace + states + tree + column)
        self.assertEqual(phases["a lookup argument"], trace + 2 * tree + 96 * piece)
        self.assertEqual(phases["the opening of the request"], trace + 2 * tree + column + 2 * ROWS * 16)
        self.assertAlmostEqual(phases["a lookup argument"] / GB, 17.75, places=2)

    def test_a_piece_not_a_power_of_two_is_held_as_the_next_one(self):
        a, _ = p.holds(CELLS, (1 << 26) + 1)
        b, _ = p.holds(CELLS, 1 << 27)
        self.assertEqual(a["a lookup argument"], b["a lookup argument"])


class Piece(unittest.TestCase):
    def run_with(self, memory):
        before = p.laptop
        p.laptop = lambda rec: (memory, 14, "made up")
        try:
            return quiet(p.main, [])
        finally:
            p.laptop = before

    def test_the_laptop_takes_two_to_the_26(self):
        r, out = self.run_with(LAPTOP)
        self.assertEqual(r["piece"], 26)
        self.assertEqual(r["chosen"]["arguments"], 53)
        self.assertEqual(r["base"]["arguments"], 14)
        self.assertIn("2^28 lookups an argument: 14 arguments", out)

    def test_a_larger_memory_takes_the_cards_piece(self):
        r, _ = self.run_with(64_000_000_000)
        self.assertEqual(r["piece"], 28)
        self.assertEqual(r["chosen"]["gas"], r["base"]["gas"])

    def test_a_smaller_memory_takes_a_smaller_piece_or_none(self):
        r, _ = self.run_with(19_000_000_000)
        self.assertEqual(r["piece"], 25)
        with self.assertRaises(SystemExit):
            self.run_with(12_000_000_000)

    def test_smaller_pieces_cost_the_guest_more(self):
        u, now, u15 = p.current()
        gas = [p.at_piece(k, u15, now)["gas"] for k in p.PIECES]
        self.assertEqual(gas, sorted(gas))
        self.assertEqual(p.B.PIECE_LOG, 28)    # set back after each


class Hours(unittest.TestCase):
    def test_m16s_machines_by_hand(self):
        l40s = (8 * 60 + 30) / 3600        # 20:34:46 to 20:43:16, the run used (card1)
        h200 = (20 * 60 + 5) / 3600        # 20:39:10 to 20:59:15 (card2); the L40S of no run is not counted
        runs = p.card_runs(0)
        self.assertEqual([r[0] for r in runs], ["L40S", "H200"])
        self.assertAlmostEqual(runs[0][1], l40s)
        self.assertAlmostEqual(runs[1][1], h200)
        runs = p.card_runs(1800)
        self.assertAlmostEqual(runs[0][3], (l40s + 0.5) * p.ATTEMPTS)
        self.assertAlmostEqual(runs[1][3], (h200 + 0.5) * p.ATTEMPTS)

    def test_the_expected_use_is_under_the_cap(self):
        r, _ = quiet(p.main, [])
        self.assertLess(r["gpu_hours"], p.CAP_GPU_HOURS)
        self.assertLess(r["seconds"], p.LOCAL_HOURS * 3600)


class Seconds(unittest.TestCase):
    def test_each_phase_grows_with_its_count(self):
        u, now, u15 = p.current()
        full = p.at_piece(26, u15, now)
        sec, _ = p.laptop_seconds(now, full, CELLS)
        self.assertAlmostEqual(sec["commitment of the request"][1], COLUMNS / 4)
        self.assertAlmostEqual(sec["opening of the request"][1], COLUMNS / 4)
        self.assertAlmostEqual(sec["lookup argument"][1], 53)
        for was, ratio, s, _ in sec.values():
            self.assertAlmostEqual(s, was * ratio)


class Shift(unittest.TestCase):
    def test_the_shifts_of_quantise_worked_out_by_hand(self):
        # A LayerNorm's output: |n[j]| at most isqrt(768 * 2^28) + 1 = 454,047 (2^14 sqrt(768) is 454,046.1); times
        # a gain of 2^31, shifted by 8, plus a bias of 2^31: 454,047 * 2^23 + 2^31, of 42 bits, less A(768)'s 14 bits.
        self.assertEqual(p.math.isqrt(768 << 28) + 1, 454_047)
        ln = (454_047 * (1 << 31) + (1 << 7)) // (1 << 8) + (1 << 31)
        self.assertEqual((ln.bit_length(), p.B.M1.act_bound(768).bit_length()), (42, 14))
        # The mix: 2^16 * (2^14 - 1), of 30 bits, less 14; GELU's output: 2^31, of 32 bits, less A(3072)'s 12 bits.
        self.assertEqual(p.quantise_shifts(768, 3072), {"LayerNorm": 42 - 14, "mix": 30 - 14, "GELU": 32 - 12})

    def test_the_design_takes_every_shift_and_not_the_cap(self):
        self.assertEqual(p.design_shift(), 29)
        top = max(p.quantise_shifts(768, 3072).values())
        self.assertTrue(top <= p.design_shift() < p.B.M1.SHIFT_CAP)


class Check(unittest.TestCase):
    def test_check_passes_and_refuses_a_note_without_a_figure(self):
        _, out = quiet(p.main, ["--check"])
        self.assertIn("ITEM14-PLAN-OK", out)
        with open(p.NOTE, encoding="utf-8") as f:
            note = f.read()
        self.assertIn("53 arguments", note)
        with tempfile.TemporaryDirectory() as d:
            path = os.path.join(d, "note.md")
            with open(path, "w", encoding="utf-8") as f:
                f.write(note.replace("53 arguments", "52 arguments"))
            before = p.NOTE
            p.NOTE = path
            try:
                with self.assertRaises(SystemExit) as e:
                    quiet(p.main, ["--check"])
                self.assertIn("53 arguments", str(e.exception))
            finally:
                p.NOTE = before


if __name__ == "__main__":
    unittest.main(verbosity=1)
