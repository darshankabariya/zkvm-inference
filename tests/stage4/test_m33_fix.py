#!/usr/bin/env python3
"""Tests of model/m33_fix.py: on the record of milestone M33 (research/runs/M33-fix.md), the checks pass and the stop
rule is met; on copies of the record changed in a temporary file, each change refused: a swap-out during a request of
GPT-2 124M, a proof of AFTER not the same bytes as the others, BEFORE's three proofs another file than M30's, a nonce
of AFTER's second proof another, Q241's proofs with the openings' proofs of work, a tamper case of Gemma 3 270M not refused, a case of Llama 3.2 1B's proofs of work
refused elsewhere than crates/tensor/model/src/draw.rs, the program after not M33's recorded one. A request of AFTER
made 10 % slower in a copy is not refused by the checks: the stop rule reads it as not met. A swap-out during Gemma 3
270M's request is reported, not refused. The changed copies say in their first line that they are made up; no number
of them is a measurement.

Run: python3 -I tests/stage4/test_m33_fix.py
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
import m33_fix as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m33_fix.py from the record of M33: no number here is a measurement\n"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def in_step(t, build, step, pattern, new):
    """The record with `pattern` replaced by `new` in the first line after the marker of (build, step) that has it."""
    marker = f"RESULT m33_step build={build} step={step}\n"
    i = t.index(marker) + len(marker)
    m = re.compile(pattern).search(t, i)
    assert m is not None, (build, step, pattern)
    return t[:m.start()] + new + t[m.end():]


def checks(path):
    """Every check of the script, in its order; returns whether the stop rule is met."""
    rec = s.parse([path])
    progs = s.check_programs(rec)
    g = s.check_gpt2(rec)
    gemma_r = s.M29.one(s.M29.parse([s.M29.DEFAULT_RECORD]), ("after", "gemma-root"), "model_root")["R"]
    llama_r = s.M29.one(s.M30.parse([s.M30.DEFAULT_RECORD]), ("after", "llama-root"), "model_root")["R"]
    gm = s.check_model(rec, "gemma", s.M29.GEMMA_SMALL_REQUEST, s.M29.SEMANTICS, s.M29.GEMMA_DESC, gemma_r,
                       "crates_gemma3", s.GEMMA_CASES - 1)
    lm = s.check_model(rec, "llama", s.M30.LLAMA_SMALL_REQUEST, s.M30.SEMANTICS, s.M30.LLAMA_DESC, llama_r,
                       "crates_llama3", s.LLAMA_CASES)
    with redirect_stdout(io.StringIO()):
        met = s.report(rec, progs, g, gm, lm, [path])
    return met, gm, lm


class Record(unittest.TestCase):
    def test_the_record_passes_and_the_stop_rule_is_met(self):
        met, _, _ = checks(s.DEFAULT_RECORD)
        self.assertTrue(met)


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

    def outcome(self, t):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            path = f.name
        try:
            return checks(path)
        finally:
            os.unlink(path)

    def test_a_swap_out_during_a_request_of_gpt2(self):
        t = in_step(text(), "after", "small2", r"RESULT swapouts run=after-small2 when=after pages=(\d+)",
                    lambda_add(text(), "after", "small2"))
        self.refused(t, "swapped during the run after-small2")

    def test_a_proof_of_after_another_file(self):
        t = text()
        m = re.search(r"^([0-9a-f]{64})(  out/m33/after-32-2\.proof)$", t, re.M)
        self.assertIsNotNone(m)
        t = t[:m.start()] + "0" * 64 + m.group(2) + t[m.end():]
        self.refused(t, "the three proofs of after are not one and the same file")

    def test_befores_proofs_another_file_than_m30s(self):
        t = re.sub(r"^[0-9a-f]{64}(  out/m33/before-32-\d\.proof)$", "1" * 64 + r"\1", text(), flags=re.M)
        self.assertEqual(len(re.findall(r"^1{64}  out/m33/before-32-\d\.proof$", t, re.M)), 3)
        self.refused(t, "BEFORE's proof is not the file M30's record gives")

    def test_a_nonce_of_afters_second_proof_another(self):
        t = in_step(text(), "after", "small2", r"lookups\.work:(\d+)", "lookups.work:7")
        self.refused(t, "the proofs of work of after's three proofs differ")

    def test_q241_with_the_openings_proofs_of_work(self):
        t = text()
        for k in (1, 2, 3):
            t = in_step(t, "q241", f"small{k}", r"nonces=lookups\.work:(\d+)",
                        lambda_nonces(t, "q241", f"small{k}"))
        self.refused(t, "Q241's proofs do not have the lookups' proof of work alone")

    def test_a_tamper_case_of_gemma_not_refused(self):
        t = in_step(text(), "after", "gemma-tamper", r"refused=yes", "refused=no")
        self.refused(t, "gemma: ")

    def test_a_case_of_llamas_proofs_of_work_refused_elsewhere(self):
        t = text()
        marker = "RESULT m33_step build=after step=llama-tamper\n"
        i = t.index(marker)
        m = re.compile(r'(name="[^"]*work"[^\n]*?location=")model/src/draw\.rs').search(t, i)
        self.assertIsNotNone(m)
        t = t[:m.start()] + m.group(1) + "model/src/opening.rs" + t[m.end():]
        self.refused(t, "llama: ")

    def test_the_program_after_not_the_recorded_one(self):
        t = in_step(text(), "after", "program", r"vkey=0x([0-9a-f]{64})", "vkey=0x" + "1" * 64)
        self.refused(t, "the guest after is not the program of M33's exit test (research/runs/M33-general.md)")

    def test_after_ten_percent_slower_is_read_by_the_stop_rule(self):
        t = text()
        for k in (1, 2, 3):
            t = in_step(t, "after", f"small{k}", r"request_s=([0-9.]+)", lambda_slower(t, "after", f"small{k}"))
        met, _, _ = self.outcome(t)
        self.assertFalse(met)

    def test_a_swap_out_during_gemmas_request_is_reported(self):
        t = in_step(text(), "after", "gemma-32-22", r"RESULT swapouts run=gemma-32-22 when=after pages=(\d+)",
                    lambda_add(text(), "after", "gemma-32-22", 1000))
        _, gm, _ = self.outcome(t)
        self.assertGreater(gm["swapped"], 0)


def step_line(t, build, step, pattern):
    marker = f"RESULT m33_step build={build} step={step}\n"
    i = t.index(marker) + len(marker)
    return re.compile(pattern).search(t, i)


def lambda_add(t, build, step, pages=5):
    """The swap-outs line after a run, with `pages` more pages than the record's."""
    m = step_line(t, build, step, r"RESULT swapouts run=(\S+) when=after pages=(\d+)")
    return f"RESULT swapouts run={m.group(1)} when=after pages={int(m.group(2)) + pages}"


def lambda_nonces(t, build, step):
    m = step_line(t, build, step, r"nonces=lookups\.work:(\d+)")
    return f"nonces=lookups.work:{m.group(1)},open.request.work:1,open.weights.work:2"


def lambda_slower(t, build, step):
    m = step_line(t, build, step, r"request_s=([0-9.]+)")
    return f"request_s={float(m.group(1)) * 1.10:.3f}"


if __name__ == "__main__":
    unittest.main(verbosity=1)
