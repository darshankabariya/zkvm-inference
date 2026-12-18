#!/usr/bin/env python3
"""Tests of model/m37_layout.py: on the record of milestone M37's comparison (research/runs/M37-layout.md), the checks
pass; on copies of the record changed in a temporary file, each change refused: the program after not the one
program.txt records, a count of the statement other before and after, the parts not one a block and three more, a
height not the census's, the columns not those of the census at M37's code, G1's proof of GPT-2 124M not BEFORE's file, AFTER's C the same as BEFORE's, a swap-out during
a request of GPT-2 124M, a tamper case of Llama 3.2 1B not refused, the case of a column of the wrong part refused
elsewhere than the request's batching. A swap-out during Gemma 3 270M's request is reported, not refused. The changed
copies say in their first line that they are made up; no number of them is a measurement.

Run: python3 -I tests/stage4/test_m37_layout.py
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
import m37_layout as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m37_layout.py from the record of M37: no number here is a measurement\n"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def in_step(t, build, step, pattern, new):
    """The record with `pattern` replaced by `new` in the first line after the marker of (build, step) that has it."""
    marker = f"RESULT m37_step build={build} step={step}\n"
    i = t.index(marker) + len(marker)
    m = re.compile(pattern).search(t, i)
    assert m is not None, (build, step, pattern)
    return t[:m.start()] + new + t[m.end():]


def checks(path):
    """Every check of the script, in its order; returns the two rotated models' figures."""
    rec = s.parse([path])
    progs = s.check_programs(rec)
    lay = s.check_layouts(rec)
    cen = s.check_census(rec)
    g = s.check_gpt2(rec)
    gemma_r = s.M29.one(s.M29.parse([s.M29.DEFAULT_RECORD]), ("after", "gemma-root"), "model_root")["R"]
    llama_r = s.M29.one(s.M30.parse([s.M30.DEFAULT_RECORD]), ("after", "llama-root"), "model_root")["R"]
    models = {"gemma": s.check_model(rec, "gemma", s.M29.GEMMA_SMALL_REQUEST, s.M29.SEMANTICS, s.M29.GEMMA_DESC,
                                     gemma_r, "crates_gemma3"),
              "llama": s.check_model(rec, "llama", s.M30.LLAMA_SMALL_REQUEST, s.M30.SEMANTICS, s.M30.LLAMA_DESC,
                                     llama_r, "crates_llama3")}
    tamper = {"gemma": s.check_tamper(rec, "gemma", s.GEMMA_CASES - 1),
              "llama": s.check_tamper(rec, "llama", s.LLAMA_CASES)}
    with redirect_stdout(io.StringIO()):
        s.report(rec, progs, lay, cen, g, models, tamper, [path])
    return models


class Record(unittest.TestCase):
    def test_the_record_passes(self):
        models = checks(s.DEFAULT_RECORD)
        self.assertEqual(set(models), {"gemma", "llama"})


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

    def outcome(self, t):
        path = self.path_of(t)
        try:
            return checks(path)
        finally:
            os.unlink(path)

    def test_the_program_after_not_the_recorded_one(self):
        t = in_step(text(), "after", "program", r"vkey=0x([0-9a-f]{64})", "vkey=0x" + "1" * 64)
        self.refused(t, "the guest after is not the program crates/tensor-model-verifier/program.txt records")

    def test_a_count_of_the_statement_other_after(self):
        t = in_step(text(), "after", "sizes-gemma", r" domains=(\d+)", " domains=1")
        self.refused(t, "Gemma 3 270M at 2 positions: domains is 1 after the layout")

    def test_the_parts_not_one_a_block_and_three_more(self):
        t = re.sub(r"(RESULT model_layout T=1024 [^\n]*request_parts=)15 ", r"\g<1>14 ", text(), count=1)
        self.refused(t, "not one part a block and three more")

    def test_a_height_not_the_census(self):
        t = in_step(text(), "after", "census-llama", r"request_h=24", "request_h=23")
        self.refused(t, "llama at 2^0 exceptions: n or the height is not the census's")

    def test_the_columns_not_the_census_at_m37s_code(self):
        t = in_step(text(), "after", "census-llama", r"request_columns=860", "request_columns=861")
        self.refused(t, "llama at 2^0 exceptions: n, the height or the columns are not those of the census at M37's code")

    def test_g1s_proof_of_gpt2_another_file(self):
        t = re.sub(r"^[0-9a-f]{64}(  out/m37/g1-32-\d\.proof)$", "1" * 64 + r"\1", text(), flags=re.M)
        self.assertEqual(len(re.findall(r"^1{64}  out/m37/g1-32-\d\.proof$", t, re.M)), 3)
        self.refused(t, "G1's proof of GPT-2 124M's request is not BEFORE's file")

    def test_afters_c_befores(self):
        t = text()
        c = {b: re.search(rf"RESULT m37_step build={b} step=small1\n(?:[^\n]*\n)*?RESULT model_claim [^\n]* C=(\w+)",
                          t).group(1) for b in ("before", "after")}
        for k in (1, 2, 3):
            t = in_step(t, "after", f"small{k}", r" C=\w+", f" C={c['before']}")
        # The guest's public values hold C too: the made-up record keeps them the claim's, C and the description's.
        t = in_step(t, "after", "guest32", c["after"], c["before"])
        self.refused(t, "AFTER's proof or its C is BEFORE's")

    def test_a_swap_out_during_a_request_of_gpt2(self):
        t = in_step(text(), "after", "small2", r"RESULT swapouts run=after-small2 when=after pages=(\d+)",
                    swap_added(text(), "after", "small2", 5))
        self.refused(t, "swapped during the run after-small2")

    def test_a_tamper_case_of_llama_not_refused(self):
        t = in_step(text(), "after", "llama-tamper", r"refused=yes", "refused=no")
        self.refused(t, "llama: ")

    def test_the_wrong_part_refused_elsewhere(self):
        t = text()
        i = t.index("RESULT m37_step build=after step=gemma-tamper\n")
        m = re.compile(r'(name="wrong part"[^\n]*?location=")model/src/verify\.rs').search(t, i)
        self.assertIsNotNone(m)
        t = t[:m.start()] + m.group(1) + "model/src/opening.rs" + t[m.end():]
        self.refused(t, "gemma: the case of a column of the wrong part is not refused by the request's batching")

    def test_a_swap_out_during_gemmas_request_is_reported(self):
        t = in_step(text(), "after", "gemma-32-22", r"RESULT swapouts run=after-gemma-32-22 when=after pages=(\d+)",
                    swap_added(text(), "after", "gemma-32-22", 1000))
        models = self.outcome(t)
        self.assertGreater(models["gemma"]["after"]["swapped"], 0)


def swap_added(t, build, step, pages):
    """The swap-outs line after a run, with `pages` more pages than the record's."""
    marker = f"RESULT m37_step build={build} step={step}\n"
    i = t.index(marker) + len(marker)
    m = re.compile(r"RESULT swapouts run=(\S+) when=after pages=(\d+)").search(t, i)
    return f"RESULT swapouts run={m.group(1)} when=after pages={int(m.group(2)) + pages}"


if __name__ == "__main__":
    unittest.main(verbosity=1)
