#!/usr/bin/env python3
"""Tests of model/m38_census.py: on the record of milestone M38's census (research/runs/M38-census.md), the checks
pass; on copies of the record changed in a temporary file, each change refused: the census's peak outside the margin
of the engine's own count, no count of M38's way, the count's test not passed, a scope of the count missing, the
census of section 1 not GPT-2 124M's request of 16 + 16 tokens or not of the way the count measures, a model's census
missing, a census's peak line not its highest phase, the classes' bytes not summing to the cells'; and of section 4
(M38's second part), the census at 2 blocks outside the margin of the engine's count of that way, no count of that
way, a census of another setting. The changed copies
say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m38_census.py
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
import m38_census as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m38_census.py from the record of M38's census: no number here is a measurement\n"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def checks(path):
    """Every check of the script, and its report; returns its figures."""
    f = s.figures(path)
    with redirect_stdout(io.StringIO()):
        s.report(f)
    return f


def one(t, pattern, new, flags=re.M):
    """The record with the one match of `pattern` replaced by `new`."""
    found = re.findall(pattern, t, flags)
    assert len(found) == 1, (pattern, len(found))
    return re.sub(pattern, new, t, count=1, flags=flags)


def in_section(t, k, pattern, new):
    """The record with the one match of `pattern` in its section `## k.` replaced by `new`."""
    a = t.index(f"\n## {k}. ")
    b = t.find("\n## ", a + 1)
    b = len(t) if b < 0 else b
    return t[:a] + one(t[a:b], pattern, new) + t[b:]


class Record(unittest.TestCase):
    def test_the_record_passes(self):
        f = checks(s.DEFAULT_RECORD)
        self.assertLessEqual(abs(f["check"]["ratio"] - 1), s.MARGIN)
        self.assertEqual(set(f["cards"]), {m for _, m in s.MODELS})
        self.assertLess(f["check"]["m38"], f["check"]["m36"])
        self.assertLessEqual(abs(f["check"]["n_ratio"] - 1), s.MARGIN)
        self.assertEqual(f["every"], 32)


class Changed(unittest.TestCase):
    def path_of(self, t):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            return f.name

    def refused(self, t, words):
        path = self.path_of(t)
        try:
            with self.assertRaises(SystemExit) as e:
                checks(path)
            self.assertIn(words, str(e.exception))
        finally:
            os.unlink(path)

    def test_the_census_outside_the_margin(self):
        t = text()
        m = re.search(rf"^BUFS_PEAK (\d+) {re.escape(s.M38_WAY)}$", t, re.M)
        lower = int(int(m.group(1)) * 0.9)
        t = t[:m.start(1)] + str(lower) + t[m.end(1):]
        self.refused(t, "outside 5%")

    def test_no_count_of_m38s_way(self):
        t = one(text(), rf"^BUFS_PEAK \d+ {re.escape(s.M38_WAY)}\n", "")
        self.refused(t, "no count of the way")

    def test_the_count_not_passed(self):
        t = one(text(), r"^test result: ok\. 1 passed", "test result: FAILED. 0 passed")
        self.refused(t, "the engine's count did not pass")

    def test_a_scope_of_the_count_missing(self):
        t = one(text(), rf"^BUFS_SCOPE \d+ zero-checks: {re.escape(s.M38_WAY)}\n", "")
        self.refused(t, "no scope zero-checks in the count of M38's way")

    def test_section_1_another_request(self):
        t = in_section(text(), 1, r"^(RESULT form_census) T=32 R=16 ", r"\1 T=64 R=16 ")
        self.refused(t, "section 1: not GPT-2's request of 16 + 16 tokens")

    def test_section_1_another_way(self):
        t = in_section(text(), 1, r"^(RESULT form_census T=32 [^\n]*?) witness=card ", r"\1 witness=cpu ")
        self.refused(t, "section 1: not the way the count measures")

    def test_a_models_census_missing(self):
        t = one(text(), r"^### Llama 3\.1 8B, every block$", "### Llama 3.1 8B, all of it")
        self.refused(t, "section 3: no part 'Llama 3.1 8B, every block'")

    def test_a_peak_line_not_the_highest_phase(self):
        t = text()
        i = t.index("### Gemma 3 270M, every block")
        m = re.compile(r"^RESULT form_peak [^\n]*? phase=(\w+)$", re.M).search(t, i)
        other = "witness" if m.group(1) != "witness" else "commitment"
        t = t[:m.start(1)] + other + t[m.end(1):]
        self.refused(t, "section 3, Gemma 3 270M, every block: the peak line is not the highest phase")

    def test_the_classes_not_the_cells(self):
        t = in_section(text(), 1, r"^(RESULT form_cells T=32 R=16 piece=22 class=I32 segments=\d+ elements=\d+ bytes=)(\d+)$",
                       lambda m: m.group(1) + str(int(m.group(2)) + 4))
        self.refused(t, "section 1: the classes' bytes do not sum to the cells'")

    def test_the_census_at_2_blocks_outside_the_margin(self):
        t = text()
        m = re.search(rf"^BUFS_PEAK (\d+) {re.escape(s.N_WAY)}$", t, re.M)
        t = t[:m.start(1)] + str(int(int(m.group(1)) * 0.9)) + t[m.end(1):]
        self.refused(t, "section 4: the census's peak")

    def test_no_count_of_the_way_at_2_blocks(self):
        t = one(text(), rf"^BUFS_PEAK \d+ {re.escape(s.N_WAY)}\n", "")
        self.refused(t, "no count of the way")

    def test_section_4_another_setting(self):
        t = in_section(text(), 4, r"^(RESULT form_census T=32 R=16 piece=22) setting=2 ", r"\1 setting=all ")
        self.refused(t, "section 4: not GPT-2's request of 16 + 16 tokens at 2^22, 2 blocks held")


if __name__ == "__main__":
    unittest.main()
