#!/usr/bin/env python3
"""Tests of model/m40_session.py: on the record of milestone M40's laptop part (research/runs/M40-session.md), the
checks pass and the figures are those of milestone M38's census in each order; on copies of the record changed in a
temporary file, each change refused: a model's census in an order missing, a census not run in its order, the line
form_order not the order's, the order changing the census, a census that is not M38's, the unknown order not refused,
a named test not passed. The changed copies say in their first line that they are made up; no number of them is a
measurement.

Run: python3 -I tests/stage4/test_m40_session.py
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
import m40_session as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m40_session.py from the record of M40's laptop part: no number here is a measurement\n"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def checks(path):
    """Every check of the script, and its report; returns its figures."""
    f = s.figures(path)
    with redirect_stdout(io.StringIO()):
        s.main(["m40_session.py", path])
    return f


def part(t, name):
    """The span of the part `### name` of the record."""
    a = t.index(f"\n### {name}\n")
    b = t.find("\n##", a + 1)
    return a, (len(t) if b < 0 else b)


def in_part(t, name, pattern, new):
    """The record with the one match of `pattern` in its part `### name` replaced by `new`."""
    a, b = part(t, name)
    found = re.findall(pattern, t[a:b], re.M)
    assert len(found) == 1, (name, pattern, len(found))
    return t[:a] + re.sub(pattern, new, t[a:b], count=1, flags=re.M) + t[b:]


def a_phase(t, name):
    """A phase of the part `### name` that is not its peak, and its line's pattern."""
    a, b = part(t, name)
    peak = re.search(r"^RESULT form_peak .* phase=(\w+)$", t[a:b], re.M).group(1)
    phase = next(p for p in ("products", "commitment", "zero_checks") if p != peak)
    return rf"^(RESULT form_phase [^\n]* phase={phase} bytes=)(\d+)( MB=\d+)$"


def plus8(m):
    return m.group(1) + str(int(m.group(2)) + 8) + m.group(3)


class Record(unittest.TestCase):
    def test_the_record_passes(self):
        f = checks(s.DEFAULT_RECORD)
        m38 = s.load("m38_census").figures()
        for model in s.MODELS:
            c, theirs = f["cards"][model], m38["cards"][model]
            self.assertEqual(c["engine"], theirs["engine"])
            self.assertEqual(c["beside"], theirs["beside"])
            self.assertEqual(c["tensor_phase"], theirs["alone"])
            self.assertLessEqual(c["after"][0], c["after"][1])
        big = f["cards"][s.BIG]
        self.assertEqual(big["after"], (big["tensor_phase"], big["tensor_phase"]))
        self.assertLess(big["after"][1], s.load("m38_census").LINE)
        self.assertGreater(big["beside"], s.load("m38_census").LIMIT)

    def test_the_hours(self):
        t, lo, hi = s.figures()["hours"]
        self.assertLess(lo, t)
        self.assertLess(t, hi)
        a = s.measured()["all_s"]
        self.assertAlmostEqual(t, (2 * a + 2 * s.ASSUMED["verify_s"][0]) / 3600)


class Changed(unittest.TestCase):
    def refused(self, t, words):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            path = f.name
        try:
            with self.assertRaises(SystemExit) as e:
                checks(path)
            self.assertIn(words, str(e.exception))
        finally:
            os.unlink(path)

    def test_a_models_census_in_an_order_missing(self):
        t = text().replace("\n### Llama 3.1 8B, after\n", "\n### Llama 3.1 8B, later\n", 1)
        self.refused(t, "section 1: no part 'Llama 3.1 8B, after'")

    def test_a_census_not_run_in_its_order(self):
        t = in_part(text(), "Gemma 3 270M, after", r"^(\$ [^\n]*) CARD_SP1=after ", r"\1 CARD_SP1=beside ")
        self.refused(t, "section 1, Gemma 3 270M, after: not run with CARD_SP1=after")

    def test_form_order_not_the_orders(self):
        t = in_part(text(), "Llama 3.2 1B, after", r"engine_beside_sp1_bytes=0 ", "engine_beside_sp1_bytes=8 ")
        self.refused(t, "section 1, Llama 3.2 1B, after: the line form_order is not the order's")

    def test_the_order_changing_the_census(self):
        t = text()
        t = in_part(t, "GPT-2 124M, after", a_phase(t, "GPT-2 124M, after"), plus8)
        self.refused(t, "section 1, GPT-2 124M: the order changed the census")

    def test_a_census_not_m38s(self):
        t = text()
        for order in s.ORDERS:
            t = in_part(t, f"Gemma 3 270M, {order}", a_phase(t, f"Gemma 3 270M, {order}"), plus8)
        self.refused(t, "section 1, Gemma 3 270M: the engine's census is not M38's")

    def test_the_unknown_order_not_refused(self):
        t = text()
        a = t.index("\n## 2. ")
        b = t.index("\n## 3. ")
        self.assertEqual(t[a:b].count("exit=1"), 1)
        t = t[:a] + t[a:b].replace("exit=1", "exit=0") + t[b:]
        self.refused(t, "section 2: the unknown order not refused")

    def test_a_named_test_not_passed(self):
        t = text()
        pattern = r"^test the_sessions_two_orders_give_the_same_proofs \.\.\. ok$"
        self.assertEqual(len(re.findall(pattern, t, re.M)), 1)
        t = re.sub(pattern, "test the_sessions_two_orders_give_the_same_proofs ... FAILED", t, flags=re.M)
        self.refused(t, "section 3: the test the_sessions_two_orders_give_the_same_proofs did not pass")


if __name__ == "__main__":
    unittest.main()
