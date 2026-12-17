#!/usr/bin/env python3
"""Tests of model/m31_llama3_8b.py: on the record of milestone M31 (research/runs/M31-llama3-8b.md), every check
passes, the weights file is the size SPEC-0005's layout gives, the fidelity's table adds up to its total, the layout
of 32 blocks is one block's and 31 more, Llama 3.2 1B's census is M32's to the byte, Llama 3.1 8B's census is the
same with its witness in memory and in mapped files, and the witness's files take 8 bytes a cell and an output; on
copies of the record changed in a temporary file, each change refused: the weights file of another size, a row of
the fidelity's table changed, a layout of two blocks changed, a phase of Llama 3.2 1B's census changed, a phase of
the census in mapped files changed, a swap-out during a command, a command that failed; of the stage agree, a reply
of crates/llama3 not NumPy's, a prompt missing; and, of the stage that
proves, the program not the recorded one, GPT-2 124M's R not M19's, Llama 3.1 8B's R from another weights file, its
request with R's values laid out in memory, its outputs not crates/llama3's, its guest with another description's
SHA-256, the machine's tamper run, stopped, read as a failure; and, of the stage tamper (on the laptop), the program
not the recorded one, the weights file not the one R was made on, its memory reading missing, a tamper case not
refused, a tamper case missing. The changed copies say in their first line that they are made up; no number of them
is a measurement.

Run: python3 -I tests/stage4/test_m31_llama3_8b.py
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
import m31_llama3_8b as s  # noqa: E402

MADE_UP = "MADE UP for tests/stage4/test_m31_llama3_8b.py from the record of M31: no number here is a measurement\n"
SMALL = f"llama8b-32-{s.SMALL_PIECE}"


def text():
    with open(s.DEFAULT_RECORD, encoding="utf-8") as f:
        return f.read()


def in_step(t, step, pattern, new, stage=r"\S+"):
    """The record with `pattern` replaced by `new` in the first line after the marker of `step` (of `stage`) that has
    it."""
    m0 = re.search(rf"^RESULT m31_step stage={stage} step={re.escape(step)}\n", t, re.M)
    assert m0 is not None, step
    m = re.compile(pattern).search(t, m0.end())
    assert m is not None, (step, pattern)
    return t[:m.start()] + new + t[m.end():]


def proved(t):
    return re.search(r"^RESULT m31_step stage=prove step=llama8b-root$", t, re.M) is not None


def tampered(t):
    """The stage tamper (the laptop's run of the tamper cases) is in the record."""
    return re.search(r"^RESULT m31_step stage=tamper step=llama8b-tamper$", t, re.M) is not None


def run_all(path):
    with redirect_stdout(io.StringIO()) as buf:
        s.report([path])
    return buf.getvalue()


class Record(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.out = run_all(s.DEFAULT_RECORD)
        cls.rec = s.parse([s.DEFAULT_RECORD])

    def test_the_weights_files_are_the_layouts_size(self):
        w, derived = s.check_size(self.rec)
        self.assertEqual((int(w["bytes"]), derived), (8_038_383_436, 8_038_383_436))
        one_b = os.path.join(ROOT, "descriptions", "llama-3.2-1b.txt")
        self.assertEqual(s.file_bytes(s.description_sizes(one_b)), 1_239_057_356)

    def test_the_fidelity_adds_up(self):
        fid = s.fidelity(self.rec)
        self.assertEqual(fid["all"][:2], ("1037", "1058"))
        self.assertEqual(sum(int(r[0]) - int(r[1]) for r in fid["rows"].values()), 1058 - 1037)

    def test_one_block_and_31_more(self):
        blk, rest, full = s.per_block(self.rec)[1024]
        self.assertEqual(rest["request_used"] + s.BLOCKS * blk["request_used"], int(full["request_used"]))
        self.assertEqual(blk["request_used"], 1_255_797_744)

    def test_the_census_of_llama_1b_is_m32s(self):
        one_b = s.check_census_1b(self.rec)
        self.assertEqual(one_b["peak"], 81_150_804_256)
        self.assertLess(one_b["over"], 0.10)

    def test_the_census_in_files_is_the_census_in_memory(self):
        a = s.census_of(self.rec, "census-8b-1024-28")
        b = s.census_of(self.rec, "census-8b-1024-28-mapped")
        self.assertEqual(a["phase"], b["phase"])
        self.assertEqual((a["census"]["store"], b["census"]["store"]), ("memory", "mapped"))

    def test_the_witness_files_are_8_bytes_a_cell_and_an_output(self):
        for run in ("census-8b-256-28", "census-8b-1024-28-mapped"):
            c = s.census_of(self.rec, run)
            mapped, _ = s.store_bytes(c)
            words = 8 * (int(c["census"]["cells_elements"]) + int(c["census"]["outputs_elements"]))
            self.assertAlmostEqual(mapped, words, delta=0.1e6, msg=run)

    def test_the_report_has_every_section(self):
        for k in range(1, 13):
            if k in (3, 4, 5, 6) and not proved(text()):
                continue
            self.assertIn(f"== {k}. ", self.out)

    def test_the_proof_and_the_tamper_cases(self):
        if not proved(text()) or not tampered(text()):
            self.skipTest("the stages prove and tamper are not both in the record")
        self.assertEqual(s.check_program(self.rec)["sha256"], s.program_record()[1])
        lm = s.check_llama(self.rec)
        self.assertEqual(lm["stopped"]["exit"], "-15")
        self.assertEqual(lm["laptop_program"]["sha256"], s.program_record()[1])
        self.assertEqual(len(lm["tamper"]), s.CASES)
        self.assertEqual(len({t["name"] for t in lm["tamper"]}), s.CASES)
        p, _, _, _ = lm["small"]
        self.assertEqual((p["R_values"], p["R_from"]), ("file", "saved"))


class Changed(unittest.TestCase):
    def refused(self, t):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write(MADE_UP + t)
            path = f.name
        try:
            with self.assertRaises(SystemExit):
                run_all(path)
        finally:
            os.unlink(path)

    def test_the_weights_file_of_another_size(self):
        self.refused(in_step(text(), "convert", r"RESULT weights_file bytes=8038383436", "RESULT weights_file bytes=8038383437"))

    def test_a_row_of_the_fidelity_changed(self):
        t = text()
        m = re.search(r"^(p01 +\d+ +)(\d+)", t, re.M)
        self.refused(t[:m.start(2)] + str(int(m.group(2)) - 1) + t[m.end(2):])

    def test_a_layout_of_two_blocks_changed(self):
        t = text()
        m0 = re.search(r"^\$ DESCRIPTION=\S+-2-blocks\.txt .*model-sizes$", t, re.M)
        m = re.compile(r"RESULT model_layout T=1024 [^\n]*?request_used=(\d+)").search(t, m0.end())
        self.refused(t[:m.start(1)] + str(int(m.group(1)) + 1) + t[m.end(1):])

    def test_a_phase_of_llama_1bs_census_changed(self):
        t = text()
        m = re.compile(r"phase=witness bytes=(\d+)").search(t, t.index("step=census-1b-1024-28"))
        self.refused(t[:m.start(1)] + str(int(m.group(1)) + 1) + t[m.end(1):])

    def test_a_phase_of_the_census_in_files_changed(self):
        t = text()
        m = re.compile(r"phase=R_opening bytes=(\d+)").search(t, t.index("step=census-8b-1024-28-mapped"))
        self.refused(t[:m.start(1)] + str(int(m.group(1)) + 1) + t[m.end(1):])

    def test_a_swap_during_a_command(self):
        self.refused(in_step(text(), "census-8b-1024-28", r"pswpout_pages=0", "pswpout_pages=1"))

    def test_a_command_that_failed(self):
        self.refused(in_step(text(), "census-8b-256-28", r"exit=0 wall_s", "exit=1 wall_s"))

    def test_a_reply_of_crates_llama3_not_numpys(self):
        t = text()
        if "step=agree\n" not in t:
            self.skipTest("the stage agree is not in the record")
        m = re.compile(r'RESULT agree id=p01 prompt_tokens=\d+ rust="(\d+)').search(t, t.index("step=agree\n"))
        self.refused(t[:m.start(1)] + str(int(m.group(1)) + 1) + t[m.end(1):])

    def test_a_prompt_missing_from_the_stage_agree(self):
        t = text()
        if "step=agree\n" not in t:
            self.skipTest("the stage agree is not in the record")
        m = re.compile(r"RESULT agree id=p20 [^\n]*\n").search(t, t.index("step=agree\n"))
        self.refused(t[:m.start()] + t[m.end():])

    def test_the_program_not_the_recorded_one(self):
        if not proved(text()):
            self.skipTest("the stage prove is not in the record")
        self.refused(in_step(text(), "program", r"sha256=[0-9a-f]{8}", "sha256=00000000"))

    def test_gpt2s_r_not_m19s(self):
        if not proved(text()):
            self.skipTest("the stage prove is not in the record")
        self.refused(in_step(text(), "gpt2-root", r"R=[0-9a-f]{8}", "R=00000000"))

    def test_llamas_r_from_another_file(self):
        if not proved(text()):
            self.skipTest("the stage prove is not in the record")
        self.refused(in_step(text(), "llama8b-root", r"sha256=[0-9a-f]{8}", "sha256=00000000"))

    def test_llamas_request_with_r_laid_out(self):
        if not proved(text()):
            self.skipTest("the stage prove is not in the record")
        self.refused(in_step(text(), SMALL, r"R_values=file", "R_values=memory"))

    def test_llamas_outputs_not_crates_llama3s(self):
        if not proved(text()):
            self.skipTest("the stage prove is not in the record")
        self.refused(in_step(text(), SMALL, r"outputs_equal_crates_llama3=yes", "outputs_equal_crates_llama3=no"))

    def test_llamas_guest_with_another_description(self):
        if not proved(text()):
            self.skipTest("the stage prove is not in the record")
        self.refused(in_step(text(), f"guest-{SMALL}", r"description_sha256=[0-9a-f]{8}", "description_sha256=00000000"))

    def test_the_machines_tamper_run_read_as_a_failure(self):
        if not proved(text()) or not tampered(text()):
            self.skipTest("the stages prove and tamper are not both in the record")
        self.refused(in_step(text(), "llama8b-tamper", r"exit=-15 ", "exit=1 ", stage="prove"))

    def test_the_laptops_program_not_the_recorded_one(self):
        if not tampered(text()):
            self.skipTest("the stage tamper is not in the record")
        self.refused(in_step(text(), "program", r"sha256=[0-9a-f]{8}", "sha256=00000000", stage="tamper"))

    def test_the_laptops_weights_file_not_the_machines(self):
        if not proved(text()) or not tampered(text()):
            self.skipTest("the stages prove and tamper are not both in the record")
        self.refused(in_step(text(), "weights", r"[0-9a-f]{8}(?=[0-9a-f]{56}  out/llama3-8b-int\.bin\n)", "00000000",
                             stage="tamper"))

    def test_the_laptops_memory_reading_missing(self):
        if not proved(text()) or not tampered(text()):
            self.skipTest("the stages prove and tamper are not both in the record")
        self.refused(in_step(text(), "llama8b-tamper", r"[^\n]*maximum resident set size\n", "", stage="tamper"))

    def test_a_tamper_case_not_refused(self):
        if not tampered(text()):
            self.skipTest("the stage tamper is not in the record")
        self.refused(in_step(text(), "llama8b-tamper", r"refused=yes exit=1", "refused=no exit=0", stage="tamper"))

    def test_a_tamper_case_missing(self):
        if not tampered(text()):
            self.skipTest("the stage tamper is not in the record")
        t = text()
        i = t.index("stage=tamper step=llama8b-tamper\n")
        m = re.compile(r"RESULT model_tamper case=7 [^\n]*\n").search(t, i)
        self.refused(t[:m.start()] + t[m.end():])


if __name__ == "__main__":
    unittest.main()
