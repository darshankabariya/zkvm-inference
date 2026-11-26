#!/usr/bin/env python3
"""Tests of model/serving.py on made-up lines and on the record, and of the two serving scripts.
Run: python3 -I tests/serving/test_serving.py

made-up-serve-log.txt, beside this file, was written by hand and says so in its first line. No number in it
is a measurement, and none may be quoted. The proving times the script sets beside it are the recorded ones of
milestones M5 and M6, which this test writes a second time so that the script's reading of them is tested too.
"""

import hashlib
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
SCRIPT = os.path.join(ROOT, "model", "serving.py")
MADE_UP = os.path.join(HERE, "made-up-serve-log.txt")
# The SHA-256 of the serve.py that ran on the GPU machine (research/runs/serving-time.md, section 1).
SERVE_SHA256 = "54d5aa8ca216cf4bf022ccd69a5d5b128b3e51dc39b3dd3335c70ada8fd2f7ed"


def run(*args):
    return subprocess.run([sys.executable, "-I", SCRIPT, *args], capture_output=True, text=True, timeout=120)


class MadeUp(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        out = run(MADE_UP)
        assert out.returncode == 0, out.stderr
        cls.out = out.stdout

    def test_the_file_says_that_it_is_made_up(self):
        with open(MADE_UP, encoding="ascii") as f:
            self.assertTrue(f.readline().startswith("MADE UP FOR A TEST."))

    def test_a_line_seen_twice_is_one_run(self):
        self.assertIn("16 + 16 tokens, max_num_seqs 8: 2 timed runs of 100 requests", self.out)
        self.assertIn("wall time 2.000 to 4.000 s, mean 3.000 s", self.out)
        self.assertIn("3.0000e-02 GPU-seconds per reply (runs 2.0000e-02 to 4.0000e-02); 533 reply tokens", self.out)

    def test_b_is_the_faster_level_and_the_mean_of_all_runs(self):
        self.assertIn("16 + 16 tokens: b = 1.0000e-02 s at max_num_seqs 32, the faster of 8, 32; "
                      "2.3333e-02 s over all 3 timed runs", self.out)

    def test_the_multiples_use_the_recorded_proving_times(self):
        self.assertIn("proved in 1048.124 s of proving (measured, research/runs/M5-exit-test.md): "
                      "multiple 1.05 x 10^5 at the faster level, 4.49 x 10^4 over all runs", self.out)
        self.assertIn("proved in 6358.076 s of proving (measured, research/runs/M6-exit-test.md): "
                      "multiple 6.36 x 10^3 at the faster level, 6.36 x 10^3 over all runs", self.out)

    def test_several_proofs_of_one_request_each_get_a_multiple(self):
        # Since milestone M9 a record may have several proofs of one request; made-up RESULT lines in the form of
        # those of intgpt2-sp1 prove, in a temporary file that says it is made up.
        line = ("RESULT prove prover=cuda kind=compressed mode=checked prompt={n} reply={n} weights_bytes=128057104 "
                "hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=1.000 prove_s={t} "
                "sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=1 proof_bytes=1 public_values_bytes=218 "
                "vkey=0x00")
        with tempfile.TemporaryDirectory() as folder:
            record = os.path.join(folder, "made-up-record.md")
            with open(record, "w", encoding="ascii") as f:
                f.write("MADE UP FOR A TEST, not a measurement\n" + line.format(n=16, t="500.000") + "\n"
                        + line.format(n=16, t="400.000") + "\n" + line.format(n=16, t="500.000") + "\n"
                        + line.format(n=512, t="2000.000") + "\n")
            out = run(MADE_UP, "--proofs", record)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertEqual(out.stdout.count("proved in 500.000 s of proving"), 1, out.stdout)
        self.assertIn("proved in 400.000 s of proving", out.stdout)
        self.assertIn("proved in 2000.000 s of proving", out.stdout)
        # The ratio between requests needs one proof of each, so it is left out here.
        self.assertNotIn("tokens over 16 + 16", out.stdout)

    def test_the_second_model_is_served_and_proved_by_its_own_lines(self):
        # Milestone M10: --model gemma3 takes the proofs of the second model, told by the size of its weights file
        # (273,120,524 bytes, SPEC-0004), and leaves those of GPT-2 124M in the same record out.
        line = ("RESULT prove prover=cuda kind=compressed mode=checked prompt={n} reply={n} weights_bytes={w} "
                "hints_bytes=1 cycles=not-counted gas=not-counted client_s=1.000 setup_s=1.000 prove_s={t} "
                "sp1_verify_s=0.100 peak_rss_bytes=1 gpu_server_peak_rss_bytes=1 proof_bytes=1 public_values_bytes=218 "
                "vkey=0x00")
        with tempfile.TemporaryDirectory() as folder:
            record = os.path.join(folder, "made-up-record.md")
            with open(record, "w", encoding="ascii") as f:
                f.write("MADE UP FOR A TEST, not a measurement\n"
                        + line.format(n=16, t="900.000", w=273120524) + "\n"
                        + line.format(n=16, t="450.000", w=128057104) + "\n"
                        + line.format(n=512, t="4000.000", w=273120524) + "\n")
            second = run(MADE_UP, "--proofs", record, "--model", "gemma3")
            first = run(MADE_UP, "--proofs", record)
            named = run(MADE_UP, "--proofs", record, "--model", "gpt2")
            only_first = os.path.join(folder, "made-up-first.md")
            with open(only_first, "w", encoding="ascii") as f:
                f.write("MADE UP FOR A TEST, not a measurement\n" + line.format(n=16, t="450.000", w=128057104) + "\n")
            none = run(MADE_UP, "--proofs", only_first, "--model", "gemma3")
            bad = run(MADE_UP, "--model", "gpt3")
        self.assertEqual(second.returncode, 0, second.stderr)
        self.assertIn("== serving Gemma 3 270M at full load on one GPU", second.stdout)
        self.assertIn("proved in 900.000 s of proving", second.stdout)
        self.assertIn("proved in 4000.000 s of proving", second.stdout)
        self.assertNotIn("proved in 450.000 s", second.stdout)
        self.assertEqual(first.returncode, 0, first.stderr)
        self.assertIn("== serving GPT-2 124M at full load on one GPU", first.stdout)
        self.assertIn("proved in 450.000 s of proving", first.stdout)
        self.assertNotIn("proved in 900.000 s", first.stdout)
        self.assertEqual(named.stdout, first.stdout)
        self.assertNotEqual(none.returncode, 0)
        self.assertIn("no compressed proof of Gemma 3 270M made on a GPU", none.stderr)
        self.assertNotEqual(bad.returncode, 0)
        self.assertIn("usage:", bad.stderr)

    def test_a_request_with_no_proof_gets_no_multiple(self):
        self.assertIn("7 + 7 tokens: b = 1.0000e-01 s", self.out)
        self.assertIn("no proof of 7 + 7 tokens", self.out)

    def test_a_single_request_belongs_to_the_level_above_it(self):
        self.assertIn("16 + 16 tokens: 0.5000 s at max_num_seqs 8 (5 runs); 0.5000 s at max_num_seqs 32 (5 runs); "
                      "mean 0.5000 s; proving over it 2.10 x 10^3", self.out)

    def test_ratios(self):
        self.assertIn("16 + 16 tokens: slowest over fastest timed run at max_num_seqs 32: 1.000; b at 32 over b at 8: "
                      "0.333; one request alone over b: 50.0", self.out)
        self.assertIn("512 + 512 tokens over 16 + 16: serving (b) 100.0 times, proving 6.07 times", self.out)

    def test_samples_are_cut_into_stretches_with_a_model_loaded(self):
        self.assertIn("5 samples from 2026/01/01 00:00:00.000 to 2026/01/01 00:00:04.000; 3 of them with GPU "
                      "memory in use, in 2 stretches", self.out)
        self.assertIn("2 samples, utilisation 75.0 % on average, 90 % or more in 1, 70 % or more in 1, 0 % in 0; "
                      "at most 200 MiB", self.out)
        self.assertIn("all stretches: utilisation 76.7 % on average, 90 % or more in 1 of 3 samples", self.out)


class Refusals(unittest.TestCase):
    def write(self, text):
        f = tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False, encoding="utf-8")
        f.write(text)
        f.close()
        self.addCleanup(os.unlink, f.name)
        return f.name

    def test_a_reply_of_the_wrong_length(self):
        path = self.write("RESULT full-load n=16 max_num_seqs=8 run=1 requests=10 reply_tokens=159 wall_s=1.0\n")
        out = run(path)
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("is not 16 per request", out.stderr)

    def test_a_single_request_before_any_run(self):
        path = self.write("SUMMARY single n=16 runs=5 mean_wall_s=0.5\n"
                          "RESULT full-load n=16 max_num_seqs=8 run=1 requests=10 reply_tokens=160 wall_s=1.0\n")
        out = run(path)
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("before any line RESULT full-load", out.stderr)

    def test_no_run_at_all(self):
        out = run(self.write("nothing here\n"))
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("no RESULT full-load line", out.stderr)

    def test_a_file_that_does_not_exist_and_a_bad_option(self):
        self.assertNotEqual(run(os.path.join(HERE, "no-such-file.txt")).returncode, 0)
        self.assertNotEqual(run("--m6").returncode, 0)


class Record(unittest.TestCase):
    def test_the_figures_of_the_record(self):
        out = run()
        self.assertEqual(out.returncode, 0, out.stderr)
        for line in [
            "measured inputs: serving research/runs/serving-time.md; proving research/runs/M5-exit-test.md, "
            "research/runs/M6-exit-test.md",
            "16 + 16 tokens: b = 4.1684e-04 s at max_num_seqs 1024",
            "multiple 2.51 x 10^6 at the faster level, 2.51 x 10^6 over all runs",
            "64 + 64 tokens: b = 1.4106e-03 s at max_num_seqs 1024",
            "multiple 1.02 x 10^6 at the faster level, 9.69 x 10^5 over all runs",
            "512 + 512 tokens: b = 3.0962e-02 s at max_num_seqs 1024",
            "multiple 2.05 x 10^5 at the faster level, 2.04 x 10^5 over all runs",
            "1358 samples from 2026/11/23 18:03:30.612 to 2026/11/23 18:26:10.858; 1335 of them with GPU memory "
            "in use, in 2 stretches",
            "all stretches: utilisation 67.7 % on average, 90 % or more in 4 of 1335 samples",
        ]:
            self.assertIn(line, out.stdout)


class Proofs(unittest.TestCase):
    """--proofs takes the proving side from one record instead of those of M5 and M6: milestone M8 proves
    another program and states its own multiples. Tried here on the record of M6, which has one proof."""

    def test_the_proofs_of_one_record(self):
        out = run("--proofs", os.path.join(HERE, "..", "..", "research", "runs", "M6-exit-test.md"))
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("multiple 2.05 x 10^5 at the faster level, 2.04 x 10^5 over all runs", out.stdout)
        self.assertIn("no proof of 16 + 16 tokens in M6-exit-test.md", out.stdout)
        self.assertNotIn("2.51 x 10^6", out.stdout)

    def test_a_record_without_a_proof_and_a_missing_argument(self):
        out = run("--proofs", os.path.join(HERE, "..", "..", "research", "runs", "M3-exit-test.md"))
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("no compressed proof of GPT-2 124M made on a GPU", out.stderr)
        self.assertNotEqual(run("--proofs").returncode, 0)


class Design1(unittest.TestCase):
    """--design1 projects design 1 on the full request from the records: the cycles of model/m2_guest.py and the
    rates of the proofs of M6 and M8. The figures are those the documents quote."""

    def test_the_projection_from_the_records(self):
        out = run("--design1")
        self.assertEqual(out.returncode, 0, out.stderr)
        for line in [
            "cycles 8.599e+11 (projected by model/m2_guest.py from the run of milestone M2, 16 + 16 tokens)",
            "at the 0.9548 PGU per cycle of that run (23,056,097,599 PGU over 24,147,804,228 cycles, measured)",
            "(3,477,268 cycles and 4,927,720 PGU per second; derived): 247,300 s by cycles, 166,619 s by gas",
            "(4,030,567 cycles and 4,625,638 PGU per second; derived): 213,352 s by cycles, 177,500 s by gas",
            "design 1: 166,619 to 247,300 s of proving, 46.3 to 68.7 hours; multiple of serving cost "
            "5.38 x 10^6 to 7.99 x 10^6, over b = 3.0962e-02 s (projected)",
            "multiple 2.05 x 10^5: design 1 takes 26.2 to 38.9 times as long (projected)",
            "multiple 1.51 x 10^5: design 1 takes 35.7 to 52.9 times as long (projected)",
        ]:
            self.assertIn(line, out.stdout)

    def test_design1_takes_no_other_argument(self):
        self.assertNotEqual(run("--design1", "x").returncode, 0)


class Scripts(unittest.TestCase):
    def test_serve_gpt2_is_the_script_that_ran(self):
        with open(os.path.join(ROOT, "scripts", "serve-gpt2.py"), "rb") as f:
            self.assertEqual(hashlib.sha256(f.read()).hexdigest(), SERVE_SHA256)

    def test_serve_gpt2_parses_its_options_without_vllm(self):
        out = subprocess.run([sys.executable, "-I", os.path.join(ROOT, "scripts", "serve-gpt2.py"), "--help"],
                             capture_output=True, text=True, timeout=60)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("--max-num-seqs", out.stdout)

    def test_the_script_for_the_gpu_machine_parses(self):
        out = subprocess.run(["bash", "-n", os.path.join(ROOT, "scripts", "serve-gpt2-gpu.sh")],
                             capture_output=True, text=True, timeout=60)
        self.assertEqual(out.returncode, 0, out.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2)
