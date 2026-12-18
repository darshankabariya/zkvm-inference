#!/usr/bin/env python3
"""Tests of model/m39_census.py: on the record of milestone M39's laptop run (research/runs/M39-laptop.md), the checks
pass; on copies of the record changed in a temporary file, each change refused: the census's peak outside the margin
of the engine's own count, at every block held and at 2 blocks; no count of a way; no line LOG_E, or a census that does
not take it; a census without the card's witness; a census whose lines are not of its command's sizes and setting; no
census of Llama 3.1 8B's request of 512 + 512 tokens with every block held. The changed copies say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m39_census.py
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
import m39_census as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m39_census.py from the record of M39's laptop run: no number here is a measurement\n"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def checks(path):
    f = s.figures(path)
    with redirect_stdout(io.StringIO()):
        s.report(f)
    return f


def one(t, pattern, new, flags=re.M):
    found = re.findall(pattern, t, flags)
    assert len(found) == 1, (pattern, len(found))
    return re.sub(pattern, new, t, count=1, flags=flags)


class Record(unittest.TestCase):
    def test_the_record_passes(self):
        f = checks(s.DEFAULT_RECORD)
        self.assertEqual([c[0] for c in f["checks"]], ["all", "2"])
        for c in f["checks"]:
            self.assertLessEqual(abs(c[3] - 1), s.MARGIN)
        self.assertIn(("Llama 3.1 8B", "all"), f["cards"])
        self.assertIn(("Llama 3.2 1B", "all"), f["cards"])

    def test_the_card_witness_holds_its_products_outputs(self):
        """With the card's witness the census counts the products' outputs on the card, which M38's census of Llama
        3.1 8B, with the CPUs' witness, did not: the two peaks differ by them at most."""
        f = checks(s.DEFAULT_RECORD)
        e = f["every_8b"]
        self.assertGreater(e["ys"], 0)
        self.assertLessEqual(e["engine"] - f["m38_8b"], e["ys"])


class Changed(unittest.TestCase):
    def refused(self, t, why):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            path = f.name
        try:
            with self.assertRaises(SystemExit) as e:
                checks(path)
            self.assertIn(why, str(e.exception))
        finally:
            os.unlink(path)

    def test_a_peak_outside_the_margin_is_refused(self):
        t = text()
        way = re.escape(s.M38_WAY)
        m = re.search(rf"^BUFS_PEAK (\d+) {way}$", t, re.M)
        self.refused(one(t, rf"^BUFS_PEAK \d+ {way}$", f"BUFS_PEAK {int(m.group(1)) * 2} {s.M38_WAY}"), "outside")

    def test_a_peak_at_2_blocks_outside_the_margin_is_refused(self):
        t = text()
        way = re.escape(s.N_WAY)
        m = re.search(rf"^BUFS_PEAK (\d+) {way}$", t, re.M)
        self.refused(one(t, rf"^BUFS_PEAK \d+ {way}$", f"BUFS_PEAK {int(m.group(1)) // 2} {s.N_WAY}"), "outside")

    def test_no_count_of_a_way_is_refused(self):
        self.refused(one(text(), rf"^BUFS_PEAK \d+ {re.escape(s.N_WAY)}\n", ""), "no count of the way")

    def test_no_line_log_e_is_refused(self):
        self.refused(one(text(), r"^LOG_E \d+\n", ""), "not one line LOG_E")

    def test_a_census_without_the_count_s_log_e_is_refused(self):
        t = text()
        m = re.search(r"^LOG_E (\d+)$", t, re.M)
        self.refused(one(t, r"^LOG_E \d+$", f"LOG_E {int(m.group(1)) + 1}"), "does not take the count's exceptions' log")

    def test_a_census_without_the_card_s_witness_is_refused(self):
        self.refused(one(text(), r"^(\$ DESCRIPTION=descriptions/llama-3.1-8b.txt CARD_TREES=card) CARD_WITNESS=card (.*model-memory-form 1024 512 28 all)$",
                         r"\1 \2"), "without the card's witness")

    def test_no_census_of_8b_with_every_block_is_refused(self):
        block = r"^\$ DESCRIPTION=descriptions/llama-3.1-8b.txt [^\n]*model-memory-form 1024 512 28 all\n(?:(?!\$ )[^\n]*\n)*"
        self.refused(one(text(), block, ""), "no census of Llama 3.1 8B's request of 512 + 512 tokens with every block held")

    def test_a_census_not_of_its_command_is_refused(self):
        self.refused(one(text(), r"^(\$ DESCRIPTION=descriptions/llama-3.1-8b.txt .*model-memory-form 1024 512 28) all$", r"\1 3"),
                     "is not of its command's sizes and setting")


if __name__ == "__main__":
    unittest.main()
