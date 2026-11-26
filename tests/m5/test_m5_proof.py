#!/usr/bin/env python3
"""Tests of model/m5_proof.py on made-up lines. Run: python3 -I tests/m5/test_m5_proof.py

The files beside this one, made-up-gpu-run.txt, made-up-gpu-run-m8.txt, made-up-gpu-run-m9.txt,
made-up-gpu-run-m10.txt, made-up-gpu-run-m10-gpt2.txt and made-up-cpu-run.txt, and those of the folders
made-up-m9-permits and made-up-m10-chunks, were written by hand and say so in their first lines. No number in them is a measurement, and none may be quoted.
"""

import importlib.util
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
SCRIPT = os.path.join(HERE, "..", "..", "model", "m5_proof.py")
# From the record of milestone M3 (research/runs/M3-exit-test.md), written here a second time so that
# the script's reading of that record is tested too.
CYCLES = {"16": 3260186740, "64": 4536845609, "512": 22108731834}
GAS = {"16": 4557022592, "64": 6345161780, "512": 31330818140}


def run(*paths):
    return subprocess.run([sys.executable, "-I", SCRIPT, *paths], capture_output=True, text=True, timeout=120)


class Keys(unittest.TestCase):
    def test_a_proof_of_gpt2_whose_key_no_record_names_is_not_counted(self):
        # The program of a proof is the hash of its key; without a record that pairs it with a guest file,
        # the cycles of the proof would be a guess, and none is made.
        with open(os.path.join(HERE, "made-up-gpu-run.txt"), encoding="ascii") as f:
            text = f.read().replace("vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe",
                                    "vkey=0x" + "ab" * 32)
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "other-key.txt")
            with open(path, "w", encoding="ascii") as f:
                f.write(text)
            out = run(path)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertNotIn("the record of milestone M3", out.stdout)
        self.assertEqual(out.stdout.count("cycles not counted"), 2)
        self.assertIn("none: no compressed proof of GPT-2 124M made with SP1's CUDA prover in the file has the cycles "
                      "of its program on record", out.stdout)


    def test_a_proof_of_the_program_of_m7_is_counted_from_the_record_of_m7(self):
        # The key of the program of milestone M7, which research/runs/M7-exit-test.md pairs with its file: the
        # cycles of a proof of it are those of step 3e there, and its projections stay inside that program.
        with open(os.path.join(HERE, "made-up-gpu-run.txt"), encoding="ascii") as f:
            text = f.read().replace("vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe",
                                    "vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5")
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, "m7-key.txt")
            with open(path, "w", encoding="ascii") as f:
                f.write(text)
            out = run(path)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("3,188,878,237 cycles and 4,347,023,801 PGU (measured, the record of milestone M7, step 3e)",
                      out.stdout)
        self.assertIn("512 + 512 tokens, 18,836,985,890 cycles and 21,618,071,690 PGU (measured in the record of "
                      "milestone M7, step 3e)", out.stdout)
        self.assertNotIn("the record of milestone M3)", out.stdout.split("== projections")[1])


class Milestone8(unittest.TestCase):
    """The parts that milestone M8 added: the CPU columns of the samples, SP1's own lines, the readings of
    the container's cpu.stat, and the proof beside the proof of the same request by another program."""

    @classmethod
    def setUpClass(cls):
        out = run(os.path.join(HERE, "made-up-gpu-run-m8.txt"), "--against", os.path.join(HERE, "..", "..",
                  "research", "runs", "M5-exit-test.md"))
        assert out.returncode == 0, out.stderr
        cls.out = out.stdout

    def test_the_file_says_that_it_is_made_up(self):
        with open(os.path.join(HERE, "made-up-gpu-run-m8.txt"), encoding="utf-8") as f:
            self.assertTrue(f.readline().startswith("MADE UP FOR A TEST."))

    def test_the_first_line_names_the_record_of_m7_for_a_proof_of_its_program(self):
        self.assertIn("cycles and PGU of GPT-2 124M: research/runs/M3-exit-test.md and research/runs/M7-exit-test.md, "
                      "as the line of each proof says", self.out.splitlines()[0])

    def test_the_cpu_columns_by_how_busy_the_gpu_was(self):
        # Four of the five samples have CPU columns: two with the GPU at 0 %, two at 95 %.
        self.assertIn("CPU, samples with the GPU at 0 %: 2 of the 4 that have CPU columns; the machine 10.0 % busy on "
                      "average, of all its CPUs; SP1's GPU server 200.0 % and the proving command 0.0 % of one CPU",
                      self.out)
        self.assertIn("CPU, samples with the GPU at 1 to 89 %: none", self.out)
        self.assertIn("CPU, samples with the GPU at 90 % or more: 2 of the 4 that have CPU columns; the machine 20.0 % "
                      "busy on average, of all its CPUs; SP1's GPU server 400.0 %", self.out)

    def test_sp1_lines_with_the_seconds_between_them_and_without_terminal_codes(self):
        block = self.out.split("== SP1's own lines")[1].split("==")[0]
        self.assertIn("16x16: 5 lines over 591.000 s", block)
        for text in ["     0.000  initializing cuda prover", "     0.500  Connection accepted",
                     "    10.000  Running setup", "     0.500  Proving with mode: Compressed",
                     "   580.000  Destroying key"]:
            self.assertIn(text, block)
        self.assertNotIn("\x1b", self.out)

    def test_throttling_over_the_proof_and_by_how_busy_the_gpu_was(self):
        block = self.out.split("== the container's CPU time")[1].split("==")[0]
        self.assertIn("the quota: 400,000 microseconds of CPU time in every period of 100,000 (measured), that is 4.00 "
                      "CPUs (derived)", block)
        self.assertIn("16x16: 3 readings from 0 s to 300 s after its start: 900 s of CPU time in 300 s, 3.00 CPUs on "
                      "average; throttled in 1,200 of 3,000 periods (40.0 %), 60.0 s of throttling", block)
        # The first interval holds the samples at 0, 60 and 120 s, all with the GPU idle; the second those at 180
        # and 240 s, with it busy.
        self.assertIn("the 1 intervals with more than half of the samples with the GPU at 0 %: 300 s of CPU time in "
                      "150 s, 2.00 CPUs on average; throttled in 150 of 1,500 periods (10.0 %), 15.0 s", block)
        self.assertIn("the 1 intervals with half of the samples or fewer with the GPU at 0 %: 600 s of CPU time in "
                      "150 s, 4.00 CPUs on average; throttled in 1,050 of 1,500 periods (70.0 %), 45.0 s", block)

    def test_the_proof_beside_the_proof_of_the_same_request_by_the_program_of_m3(self):
        # 580 s against the 1048.124 s of the proof of 16 + 16 tokens of part B of M5, and the counts of the two
        # programs: step 3e of the record of M7 and the record of M3.
        self.assertIn("16 + 16 tokens: 580.000 s of proving with the program of key 0x007b46b32d, 1,048.124 s with that "
                      "of key 0x0071c455e1: 0.553 times; its cycles are 0.978 times and its PGU 0.954 times those of "
                      "the other", self.out)
        self.assertIn("samples: GPU at 0 % in 3 of 5 samples (60.0 %) for the first, GPU at 0 % in 75 of 205 samples "
                      "(36.6 %) for the second", self.out)

    def test_against_without_a_file_is_an_error(self):
        out = run(os.path.join(HERE, "made-up-gpu-run-m8.txt"), "--against")
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("usage:", out.stderr)

    def test_without_against_no_proof_stands_beside_another(self):
        out = run(os.path.join(HERE, "made-up-gpu-run-m8.txt"))
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertNotIn("== each proof beside the proof of the same request", out.stdout)


class SecondModel(unittest.TestCase):
    """Proofs of the second model (milestone M10), on made-up-gpu-run-m10.txt, which says that it is made up."""

    SECOND = os.path.join(HERE, "made-up-gpu-run-m10.txt")
    FIRST = os.path.join(HERE, "made-up-gpu-run-m10-gpt2.txt")

    def setUp(self):
        out = run(self.SECOND)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.text = out.stdout

    def module(self):
        spec = importlib.util.spec_from_file_location("m5_proof", SCRIPT)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def other_model(self, others):
        import contextlib
        import io

        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.module().print_other_model([self.SECOND], others, "a made-up file")
        return out.getvalue()

    def test_the_files_say_that_they_are_made_up(self):
        for path in (self.SECOND, self.FIRST):
            with open(path, encoding="ascii") as f:
                self.assertTrue(f.readline().startswith("MADE UP FOR A TEST. Not a measurement"), path)

    def test_the_model_is_told_by_the_size_of_its_weights_file(self):
        # 273,120,524 bytes: specs/SPEC-0004-integer-gemma3.md, section 5.2, written here a second time so that
        # the script's derivation of it is tested too.
        self.assertEqual(self.module().models(), {"128057104": "GPT-2 124M", "273120524": "Gemma 3 270M"})
        self.assertIn("  1. Gemma 3 270M, 16 + 16 tokens, mode checked, prover cuda, compressed", self.text)
        self.assertIn("  2. Gemma 3 270M, 512 + 512 tokens, mode checked, prover cuda, compressed", self.text)
        self.assertNotIn("GPT-2 124M, 16 + 16", self.text)
        self.assertIn("cycles and PGU of Gemma 3 270M: ", self.text.splitlines()[0])

    def test_a_proof_whose_key_no_record_names_is_not_counted(self):
        self.assertEqual(self.text.count("cycles not counted"), 2)
        self.assertIn("none: no compressed proof of Gemma 3 270M made with SP1's CUDA prover in the file has the cycles "
                      "of its program on record", self.text)

    def test_its_proofs_with_their_configurations(self):
        self.assertIn("== every proof of Gemma 3 270M with the configuration of its run", self.text)
        self.assertIn("  m10-16x16, 16 + 16 tokens: every CPU; the container's quota 32.00 CPUs; "
                      "SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, "
                      "SP1_WORKER_NUM_CORE_WORKERS=8; SP1's log raised by RUST_LOG", self.text)
        self.assertIn("     proving 4,000.000 s, 1.000 times the first proof of this request on machine m10", self.text)

    def test_each_proof_beside_the_other_model_with_the_same_settings(self):
        text = self.other_model([self.FIRST])
        self.assertIn("Two models, two programs, two machines and one proof each: no ratio here is of one thing changed",
                      text)
        self.assertIn("     Gemma 3 270M, run m10-16x16: 900.000 s of proving; GPT-2 124M, run m1-R5: 450.000 s; the "
                      "first over the second 2.000", text)
        self.assertIn("     Gemma 3 270M, run m10-512x512: 4,000.000 s of proving; GPT-2 124M, run m1-full: 2,000.000 s; "
                      "the first over the second 2.000", text)
        # The made-up keys are paired with no guest file, so no cycles stand beside the times.
        self.assertNotIn("per second of proving", text)

    def test_a_proof_with_other_settings_or_of_the_same_model_is_not_set_beside(self):
        # The made-up record of milestone M9 has proofs of GPT-2 124M of 16 + 16 tokens, none with these settings.
        text = self.other_model([os.path.join(HERE, "made-up-gpu-run-m9.txt")])
        self.assertIn("  16 + 16 tokens (SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, "
                      "SP1_WORKER_NUM_CORE_WORKERS=8): no proof of another model with these settings there", text)
        self.assertNotIn("the first over the second", text)
        self.assertNotIn("the first over the second", self.other_model([self.SECOND]))
        self.assertEqual(self.other_model([]), "")

    def test_gpt2_is_named_as_before(self):
        out = run(self.FIRST)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("cycles and PGU of GPT-2 124M: ", out.stdout.splitlines()[0])
        self.assertIn("== every proof of GPT-2 124M with the configuration of its run", out.stdout)


class Chunks(unittest.TestCase):
    """--chunks, on the two files of made-up-m10-chunks, which say that they are made up."""

    FOLDER = os.path.join(HERE, "made-up-m10-chunks")
    PLAIN = os.path.join(FOLDER, "gpu-16x16-20260103T000000Z.prove.txt")
    WITH_RESULT = os.path.join(FOLDER, "gpu-16x16-20260104T000000Z.prove.txt")

    def test_the_files_say_that_they_are_made_up(self):
        for path in (self.PLAIN, self.WITH_RESULT):
            with open(path, encoding="ascii") as f:
                self.assertTrue(f.readline().startswith("MADE UP FOR A TEST. Not a measurement"), path)

    def test_shards_are_counted_and_put_in_bands_of_their_length(self):
        out = run("--chunks", self.PLAIN)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("  gpu-16x16-20260103T000000Z: 5 shards over 92,000,000 units of the clock, one after the other "
                      "without a gap; the shortest 10,000,000, the longest 31,000,000", out.stdout)
        self.assertIn("     10 to 12  million:     3 shards,  32.6 % of the clock, mean length 10,000,000", out.stdout)
        self.assertIn("     30 to 32  million:     2 shards,  67.4 % of the clock, mean length 31,000,000", out.stdout)
        # No RESULT line, so no cycles: nothing per cycle, and nothing about the pass over a matrix.
        self.assertNotIn("per cycle", out.stdout)
        self.assertNotIn("the commonest band", out.stdout)

    def test_with_the_cycles_of_the_proofs_program_a_shard_gets_its_cycles_and_area(self):
        # The key of the program of milestone M7 and the request of 16 + 16 tokens: 3,188,878,237 cycles in the
        # record of M7. 41,000,000 units of the clock over them; SP1's area threshold is 2^28 + 2^27 elements.
        out = run("--chunks", self.WITH_RESULT)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("GPT-2 124M, 16 + 16 tokens: 2 shards over 41,000,000 units of the clock, 1 gaps between them",
                      out.stdout)
        per_cycle = 41_000_000 / 3_188_878_237
        self.assertIn(f"3,188,878,237 cycles (the record of milestone M7, step 3e): {per_cycle:.3f} units of the clock "
                      f"per cycle", out.stdout)
        area = ((1 << 28) + (1 << 27)) * per_cycle / 31_000_000
        self.assertIn(f"{31_000_000 / per_cycle:,.0f} cycles a shard, {area:6.1f} elements of trace per cycle if cut "
                      f"for its area", out.stdout)
        # The comparison with the pass over a weight matrix is for the second model only.
        self.assertNotIn("the commonest band", out.stdout)

    def test_two_proofs_with_cycles_are_set_side_by_side(self):
        out = run("--chunks", self.WITH_RESULT, self.WITH_RESULT)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("gpu-16x16-20260104T000000Z against gpu-16x16-20260104T000000Z: 2 shards against 2, 1.000 times, "
                      "for 1.000 times the cycles and 1.000 times the PGU", out.stdout)
        # A file without a RESULT line has no cycles, and is not set beside another.
        self.assertNotIn(" against ", run("--chunks", self.PLAIN, self.WITH_RESULT).stdout)

    def test_a_file_without_such_lines_and_a_missing_argument(self):
        out = run("--chunks", os.path.join(HERE, "made-up-gpu-run.txt"))
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("no line `tracing chunk at clk range`", out.stdout)
        self.assertNotEqual(run("--chunks").returncode, 0)


class Milestone9(unittest.TestCase):
    """The table of configurations of milestone M9, on made-up-gpu-run-m9.txt, which says that it is made up."""

    def setUp(self):
        out = run(os.path.join(HERE, "made-up-gpu-run-m9.txt"))
        self.assertEqual(out.returncode, 0, out.stderr)
        self.text = out.stdout

    def test_the_file_says_that_it_is_made_up(self):
        with open(os.path.join(HERE, "made-up-gpu-run-m9.txt"), encoding="utf-8") as f:
            self.assertTrue(f.readline().startswith("MADE UP FOR A TEST. Not a measurement"))

    def test_each_proof_once_with_its_configuration(self):
        self.assertEqual(self.text.count("  m1-R1, 16 + 16 tokens: "), 1)
        self.assertIn("  m1-R1, 16 + 16 tokens: every CPU; the container's quota 32.00 CPUs; SP1's defaults; SP1's log "
                      "raised by RUST_LOG", self.text)
        self.assertIn("  m1-R2, 16 + 16 tokens: 16 CPUs (0-15); the container's quota 32.00 CPUs; "
                      "SP1_WORKER_NUM_CORE_WORKERS=8; SP1's log raised by RUST_LOG", self.text)
        self.assertIn("  m2-R1, 16 + 16 tokens: every CPU; no quota of CPUs; SP1's defaults", self.text)

    def test_the_ratio_is_to_the_first_proof_of_the_same_machine(self):
        self.assertIn("proving 600.000 s, 1.200 times the first proof of this request on machine m1 (m1-R1)", self.text)
        self.assertIn("proving 700.000 s, 1.000 times the first proof of this request on machine m2 (m2-R1)", self.text)

    def test_the_samples_of_each_proof(self):
        # m1-R1: utilisation 0, 0, 50 and 100 %; the container 10, 20 and 30 CPUs, the server 10, 20 and 30; 20 of 150
        # periods throttled.
        self.assertIn("4 samples: the GPU 37.5 % on average, at 0 % in 2 of them (50.0 %); CPUs used on average: the "
                      "container 20.00, the GPU server 20.00; throttled in 20 of 150 periods (13.3 %)", self.text)
        # m2-R1 has no counters of a container.
        self.assertIn("2 samples: the GPU 20.0 % on average, at 0 % in 1 of them (50.0 %); CPUs used on average: the GPU "
                      "server 12.00\n", self.text)
        self.assertIn("| m1-R2 | 16 + 16 | 16 | SP1_WORKER_NUM_CORE_WORKERS=8 | 600.000 | 1.200 | 45.0 | 50.0 | 8.00 | "
                      "8.00 | 0.0 % |", self.text)

    def test_the_first_proofs_of_two_machines(self):
        self.assertIn("  16 + 16 tokens, the first proof on each of two machines, with the same settings: m1-R1 500.000 s, "
                      "m2-R1 700.000 s; m1-R1 over m2-R1 0.714, m2-R1 over m1-R1 1.400", self.text)

    def test_a_file_without_run_lines_has_no_such_table(self):
        out = run(os.path.join(HERE, "made-up-gpu-run-m8.txt"))
        self.assertNotIn("configuration of its run", out.stdout)

    def test_beside_the_same_program(self):
        out = run(os.path.join(HERE, "made-up-gpu-run-m9.txt"), "--beside", os.path.join(HERE, "..", "..", "research",
                                                                                         "runs", "M8-exit-test.md"))
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("  16 + 16 tokens: 500.000 s of proving here, 893.255 s there: 0.560 times", out.stdout)
        out = run(os.path.join(HERE, "made-up-gpu-run-m9.txt"), "--beside")
        self.assertNotEqual(out.returncode, 0)


class Permits(unittest.TestCase):
    """--permits on made-up-m9-permits/, two files that say in their first lines that they are made up."""

    PROVE = os.path.join(HERE, "made-up-m9-permits", "gpu-16x16-20260101T000000Z.prove.txt")

    def setUp(self):
        out = subprocess.run([sys.executable, "-I", SCRIPT, "--permits", self.PROVE], capture_output=True, text=True)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.text = out.stdout

    def test_the_files_say_that_they_are_made_up(self):
        for name in ("gpu-16x16-20260101T000000Z.prove.txt", "gpu-16x16-20260101T000000Z.samples.csv"):
            with open(os.path.join(HERE, "made-up-m9-permits", name), encoding="utf-8") as f:
                self.assertTrue(f.readline().startswith("MADE UP FOR A TEST. Not a measurement"), name)

    def test_the_permits_inside_the_proving(self):
        # The permit of the set-up, released before `Proving with mode`, is left out.
        self.assertIn("gpu-16x16-20260101T000000Z: 20.000 s from `Proving with mode` to `Destroying key`; 3 permits "
                      "released in it, held 9.5 s in all (47.5 %), free 10.5 s", self.text)

    def test_by_kind_and_the_wait_for_the_traces(self):
        self.assertIn("a core shard: 2 permits, held 8.0 s; before its `Proving shard` 5.0 s of it (62.5 %, over the 2 "
                      "with such a line)", self.text)
        self.assertIn("a compress proof: 1 permits, held 1.5 s; before its `Proving shard` 0.5 s", self.text)
        self.assertIn("from taking a permit to its `Proving shard`: 5.5 s in all, median 2.000 s, largest 3.000 s", self.text)

    def test_the_permits_do_not_overlap(self):
        self.assertIn("no two permits overlapped; the shortest time from a release to the next taking 500.000 ms", self.text)

    def test_where_the_permit_was_free(self):
        # Free from 10 to 10 s (none), 14 to 14.5, 16 to 18 and, after the last core shard's permit at 22 s, to 30 s.
        self.assertIn("the permit free: 0.0 s before the first permit; 8.0 s of the 8.0 s after the last core shard's "
                      "permit, when only recursion proofs were left; 2.5 s between", self.text)

    def test_the_idle_samples_by_the_permit(self):
        self.assertIn("samples inside that time: 6, with the GPU at 0 % in 5; at those moments the permit was held, before "
                      "its `Proving shard` in 2; held, after its `Proving shard` in 1; free in 2", self.text)

    def test_the_steps_of_the_tasks_of_core_shards(self):
        # Task a: tracing chunk at 1 s, core permit 3 to 5 s, normalize 7 to 7.5 s; task b: 2 s, 5 to 6 s, 8 to 9 s.
        other = os.path.join(HERE, "made-up-m9-permits", "gpu-16x16-20260102T000000Z.prove.txt")
        with open(other, encoding="utf-8") as f:
            self.assertTrue(f.readline().startswith("MADE UP FOR A TEST. Not a measurement"))
        out = subprocess.run([sys.executable, "-I", SCRIPT, "--permits", other], capture_output=True, text=True)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertIn("the 2 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before "
                      "the core permit 5.0 s in all, median 3.000 s; core permit held 3.0 s in all, median 2.000 s; between "
                      "the two permits 4.0 s in all, median 2.000 s; normalize permit held 1.5 s in all, median 1.000 s; "
                      "1.35 tasks in flight on average", out.stdout)
        self.assertIn("no table of samples beside it", out.stdout)

    def test_durations_as_rust_prints_them(self):
        spec = importlib.util.spec_from_file_location("m5_proof", SCRIPT)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        for text, seconds in [("1.5s", 1.5), ("812.3ms", 0.8123), ("45.6µs", 45.6e-6), ("123ns", 123e-9), ("2us", 2e-6)]:
            self.assertAlmostEqual(module.duration(text), seconds, places=12)
        with self.assertRaises(ValueError):
            module.duration("1.5 s")

    def test_without_a_file_is_an_error(self):
        out = subprocess.run([sys.executable, "-I", SCRIPT, "--permits"], capture_output=True, text=True)
        self.assertNotEqual(out.returncode, 0)


class After8(unittest.TestCase):
    """The proof of 64 + 64 tokens made after milestone M8 with the program of M7. Its record,
    research/runs/M8-64x64.md, has the run of that request in SP1's executor (its section "### Step 64x64"),
    and the proof's cycles and PGU come from there. These tests read that record, not a made-up file."""

    ROOT = os.path.join(HERE, "..", "..")
    RECORD = "research/runs/M8-64x64.md"
    COMMAND = ["research/runs/M8-64x64.md", "--against", "research/runs/M5-exit-test.md"]

    @classmethod
    def setUpClass(cls):
        # Run from the repository's root with the paths as the record shows them: the script names the files
        # as it was given them.
        out = subprocess.run([sys.executable, "-I", SCRIPT, *cls.COMMAND], capture_output=True, text=True,
                             timeout=120, cwd=cls.ROOT)
        assert out.returncode == 0, out.stderr
        cls.out = out.stdout

    def test_the_first_line_names_the_record_of_the_proof_for_its_counts(self):
        self.assertIn("cycles and PGU of GPT-2 124M: research/runs/M3-exit-test.md and research/runs/M8-64x64.md, "
                      "as the line of each proof says", self.out.splitlines()[0])

    def test_the_counts_are_those_of_its_run_in_the_executor(self):
        # The RESULT line of scripts/m7-runs.sh 64x64 in the record: cycles=4240827121 gas=5478469436.
        self.assertIn("4,240,827,121 cycles and 5,478,469,436 PGU (measured, research/runs/M8-64x64.md, step 64x64)",
                      self.out)

    def test_the_record_quotes_what_the_script_prints(self):
        with open(os.path.join(self.ROOT, self.RECORD), encoding="utf-8") as f:
            text = f.read()
        block = text.split("\n$ python3 -I model/m5_proof.py " + " ".join(self.COMMAND) + "\n", 1)[1]
        self.assertEqual(self.out, block.split("\n```\n", 1)[0] + "\n")

    def test_the_record_of_m8_quotes_what_the_script_prints(self):
        # Section 8 of research/runs/M8-exit-test.md quotes the output of --m8, then that of model/serving.py;
        # since this record exists, --m8 has one more line, the projection of 64 + 64 tokens, and so has the record.
        with open(os.path.join(self.ROOT, "research", "runs", "M8-exit-test.md"), encoding="utf-8") as f:
            text = f.read()
        block = text.split("\n$ python3 -I model/m5_proof.py --m8\n", 1)[1]
        block = block.split("$ python3 -I model/serving.py --proofs research/runs/M8-exit-test.md\n", 1)[0]
        out = run("--m8")
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertEqual(out.stdout, block)
        self.assertIn("  64 + 64 tokens, 4,240,827,121 cycles and 5,478,469,436 PGU (measured in research/runs/M8-64x64.md, "
                      "step 64x64): 1,188 s by cycles, 1,126 s by PGU", out.stdout)

    def test_the_proofs_of_the_other_records_keep_their_counts(self):
        # The run of 64 + 64 tokens in the new record is of the program of M7; the proof of that request in the
        # record of M5 is of the program of M3 and keeps the counts of the record of M3.
        out = run(M5_RECORD)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertNotIn("M8-64x64.md", out.stdout)
        self.assertIn(f"{CYCLES['64']:,d} cycles and {GAS['64']:,d} PGU (measured, the record of milestone M3)",
                      out.stdout)


class Gpu(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        out = run(os.path.join(HERE, "made-up-gpu-run.txt"))
        assert out.returncode == 0, out.stderr
        cls.out = out.stdout

    def test_the_file_says_that_it_is_made_up(self):
        for name in ["made-up-gpu-run.txt", "made-up-cpu-run.txt"]:
            with open(os.path.join(HERE, name), encoding="ascii") as f:
                self.assertTrue(f.readline().startswith("MADE UP FOR A TEST."), name)

    def test_a_proof_is_listed_once(self):
        # The proof of 16 + 16 tokens is printed twice in the file, as in the log of a run.
        self.assertEqual(self.out.count("GPT-2 124M, 16 + 16 tokens, mode checked, prover cuda, compressed"), 1)
        self.assertEqual(self.out.count("  4. "), 1)
        self.assertEqual(self.out.count("  5. "), 0)

    def test_the_rate_comes_from_the_recorded_cycles(self):
        # 1,000 s: the rates are the recorded counts divided by a thousand.
        self.assertIn(f"{CYCLES['16']:,d} cycles and {GAS['16']:,d} PGU (measured, the record of milestone M3): "
                      f"{CYCLES['16'] / 1000:,.0f} cycles and {GAS['16'] / 1000:,.0f} PGU per second of proving (derived)",
                      self.out)
        # The synthetic one has its own counts.
        self.assertIn("500,000 cycles and 800,000 PGU (measured, SP1's executor in the same command): 50,000 cycles and "
                      "80,000 PGU per second of proving (derived)", self.out)

    def test_the_projections(self):
        for n in ["64", "512"]:
            by_cycles = CYCLES[n] / (CYCLES["16"] / 1000)
            by_gas = GAS[n] / (GAS["16"] / 1000)
            self.assertIn(f"  {n} + {n} tokens, {CYCLES[n]:,d} cycles and {GAS[n]:,d} PGU (measured at milestone M3): "
                          f"{by_cycles:,.0f} s by cycles, {by_gas:,.0f} s by PGU", self.out)
        self.assertEqual(self.out.count("(projected)"), 2)
        # The proof of 512 + 512 tokens of the file, 5,000 s, beside its projection.
        ratio = 5000 / (CYCLES["512"] / (CYCLES["16"] / 1000))
        self.assertIn(f"proved in 5,000.000 s (measured): {ratio:.3f} times the projection by cycles", self.out)

    def test_every_proof_is_projected_from_and_only_to_larger_requests(self):
        # The same file with a proof of 64 + 64 tokens, 1,500 s, made from its line of 512 + 512.
        with open(os.path.join(HERE, "made-up-gpu-run.txt"), encoding="ascii") as f:
            lines = f.read().splitlines()
        at = next(i for i, line in enumerate(lines) if "prompt=512 reply=512" in line)
        more = lines[at].replace("prompt=512 reply=512", "prompt=64 reply=64").replace("prove_s=5000.000", "prove_s=1500.000")
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "run.log")
            with open(path, "w", encoding="ascii") as f:
                f.write("\n".join(lines[:at] + [more] + lines[at:]) + "\n")
            out = run(path)
        self.assertEqual(out.returncode, 0, out.stderr)
        # From 16 + 16 to 64 + 64 and 512 + 512, from 64 + 64 to 512 + 512, from 512 + 512 to nothing.
        self.assertEqual(out.stdout.count("(projected)"), 3)
        self.assertEqual(out.stdout.count("== projections from the proof of "), 2)
        blocks = out.stdout.split("== projections from the proof of ")
        self.assertTrue(blocks[1].startswith("16 + 16 tokens: 1000.000 s of proving (measured), "))
        self.assertTrue(blocks[2].startswith("64 + 64 tokens: 1500.000 s of proving (measured), "))
        by_cycles = CYCLES["64"] / (CYCLES["16"] / 1000)
        self.assertIn(f"proved in 1,500.000 s (measured): {1500 / by_cycles:.3f} times the projection by cycles", blocks[1])
        by_cycles, by_gas = CYCLES["512"] / (CYCLES["64"] / 1500), GAS["512"] / (GAS["64"] / 1500)
        self.assertIn(f"  512 + 512 tokens, {CYCLES['512']:,d} cycles and {GAS['512']:,d} PGU (measured at milestone M3): "
                      f"{by_cycles:,.0f} s by cycles, {by_gas:,.0f} s by PGU", blocks[2])
        self.assertIn(f"proved in 5,000.000 s (measured): {5000 / by_cycles:.3f} times the projection by cycles", blocks[2])
        self.assertNotIn("  64 + 64 tokens, ", blocks[2])

    def test_memory_and_samples(self):
        self.assertIn("another process: 20,000,000,000 bytes = 20.00 GB", self.out)
        self.assertIn("16x16: GPU memory in use 30,000 MiB; GPU server 20,000,000 KiB = 20.48 GB", self.out)

    def test_a_table_of_samples(self):
        self.assertIn("gpu-made-up-16x16: 4 samples over 15 s; GPU utilisation 0 % in 2 of them and 90 % or more in 1 "
                      "(measured), 40.0 % on average over the samples (derived); largest GPU memory in use 30,000 MiB "
                      "(measured)", self.out)

    def test_a_table_of_samples_in_a_file_of_its_own(self):
        # As scripts/m5-gpu-run.sh leaves it, beside the log.
        with tempfile.TemporaryDirectory() as folder:
            log, samples = os.path.join(folder, "run.log"), os.path.join(folder, "gpu-x.samples.csv")
            with open(os.path.join(HERE, "made-up-gpu-run.txt"), encoding="ascii") as f:
                lines = f.read().splitlines()
            at = lines.index("$ cat out/m5/gpu-made-up-16x16.samples.csv")
            with open(log, "w", encoding="ascii") as f:
                f.write("\n".join(lines[:at]) + "\n")
            with open(samples, "w", encoding="ascii") as f:
                f.write("\n".join(lines[at + 1:]) + "\n")
            out = run(log, samples)
            self.assertEqual(out.returncode, 0, out.stderr)
            self.assertIn("gpu-x: 4 samples over 15 s; GPU utilisation 0 % in 2 of them", out.stdout)
            self.assertIn(f"measured inputs: {log}, {samples};", out.stdout)
            # The figures of the proofs are the same as from one file.
            self.assertEqual(out.stdout.split("\n", 1)[1].replace("gpu-x:", "gpu-made-up-16x16:"),
                             self.out.split("\n", 1)[1])
            self.assertNotIn("gpu-x", run(log).stdout)

    def test_a_mock_gives_no_figure(self):
        self.assertIn("a mock: no proof, nothing is derived from its times", self.out)

    def test_the_full_request_beside_its_projections(self):
        # The proof of 512 + 512 tokens of the file, 5,000 s, over what the one of 16 + 16 tokens projects.
        by_cycles = CYCLES["512"] / (CYCLES["16"] / 1000)
        by_gas = GAS["512"] / (GAS["16"] / 1000)
        block = self.out.split("== the proof of 512 + 512 tokens, the full request, beside what the proofs of smaller "
                               "requests project for it\n")[1]
        self.assertTrue(block.startswith("  proved in 5,000.000 s of proving (measured), that is 83.3 minutes (derived)\n"))
        self.assertIn(f"  from the proof of 16 + 16 tokens, 1,000.000 s: {by_cycles:,.0f} s by cycles and {by_gas:,.0f} s by "
                      f"PGU, as projected above; the proof took {5000 / by_cycles:.3f} and {5000 / by_gas:.3f} times these "
                      f"(derived)", block)
        self.assertEqual(self.out.count("== the proof of 512 + 512 tokens"), 1)


M6_RECORD = os.path.join(HERE, "..", "..", "research", "runs", "M6-exit-test.md")
M5_RECORD = os.path.join(HERE, "..", "..", "research", "runs", "M5-exit-test.md")


class Bases(unittest.TestCase):
    """--bases: a file of the full request alone, with the made-up run of 16 + 16 tokens as the start of
    the projections, as --m6 does with the records of milestones M6 and M5."""

    @classmethod
    def setUpClass(cls):
        with open(os.path.join(HERE, "made-up-gpu-run.txt"), encoding="ascii") as f:
            lines = f.read().splitlines()
        full = next(line for line in lines if "prompt=512 reply=512" in line).replace("prove_s=5000.000", "prove_s=6000.000")
        cls.folder = tempfile.TemporaryDirectory()
        cls.full = os.path.join(cls.folder.name, "full.log")
        with open(cls.full, "w", encoding="ascii") as f:
            f.write("MADE UP FOR A TEST, from made-up-gpu-run.txt.\n" + full + "\n" + full + "\n")
        cls.bases = os.path.join(HERE, "made-up-gpu-run.txt")
        out = run(cls.full, "--bases", cls.bases)
        assert out.returncode == 0, out.stderr
        cls.out = out.stdout

    @classmethod
    def tearDownClass(cls):
        cls.folder.cleanup()

    def test_the_files_are_named(self):
        self.assertTrue(self.out.startswith(f"measured inputs: {self.full}; projected from the proofs of GPT-2 124M on a "
                                            f"GPU in: {self.bases}; cycles and PGU of GPT-2 124M: "
                                            "research/runs/M3-exit-test.md\n"))

    def test_only_the_proofs_of_the_measured_file_are_listed(self):
        self.assertIn("  1. GPT-2 124M, 512 + 512 tokens, mode checked, prover cuda, compressed", self.out)
        self.assertNotIn("  2. ", self.out)
        # The proof of 512 + 512 tokens of the bases, 5,000 s, its samples and its mock are not used.
        self.assertNotIn("5,000.000", self.out)
        self.assertNotIn("GPU memory in use", self.out)
        self.assertNotIn("mock", self.out)

    def test_the_proof_beside_the_projection_from_the_bases(self):
        by_cycles = CYCLES["512"] / (CYCLES["16"] / 1000)
        by_gas = GAS["512"] / (GAS["16"] / 1000)
        self.assertIn("== projections from the proof of 16 + 16 tokens: 1000.000 s of proving (measured), ", self.out)
        self.assertIn(f"proved in 6,000.000 s (measured): {6000 / by_cycles:.3f} times the projection by cycles, "
                      f"{6000 / by_gas:.3f} times the one by PGU (derived)", self.out)
        # 64 + 64 tokens is projected, and the measured file has no proof of it to put beside it.
        self.assertEqual(self.out.count("proved in 6,000.000 s (measured)"), 1)
        self.assertIn(f"from the proof of 16 + 16 tokens, 1,000.000 s: {by_cycles:,.0f} s by cycles and {by_gas:,.0f} s "
                      f"by PGU, as projected above; the proof took {6000 / by_cycles:.3f} and {6000 / by_gas:.3f} times "
                      f"these (derived)", self.out)
        self.assertIn("  proved in 6,000.000 s of proving (measured), that is 100.0 minutes (derived)", self.out)

    def test_without_bases_nothing_is_projected(self):
        out = run(self.full)
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertNotIn("== projections from", out.stdout)
        self.assertNotIn("the full request", out.stdout)

    def test_bases_alone_or_without_a_file_is_an_error(self):
        for args in [("--bases",), ("--bases", self.bases), (self.full, "--bases"), (self.full, "--other")]:
            out = run(*args)
            self.assertNotEqual(out.returncode, 0, args)
            self.assertIn("usage: python3 -I model/m5_proof.py", out.stderr)


class Records(unittest.TestCase):
    def test_the_record_of_m5_is_what_the_script_prints(self):
        # Section B7 of research/runs/M5-exit-test.md quotes the output without arguments, whole; the
        # command line stands there more than once, and the last time is that block.
        with open(M5_RECORD, encoding="utf-8") as f:
            text = f.read()
        block = text.rsplit("\n$ python3 -I model/m5_proof.py\n", 1)[1].split("\n```\n", 1)[0] + "\n"
        out = run()
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertEqual(out.stdout, block)

    def test_m6_reads_the_two_records(self):
        out = run("--m6")
        if not os.path.exists(M6_RECORD):
            # Before the record of milestone M6 is written, --m6 says that it is missing.
            self.assertNotEqual(out.returncode, 0)
            self.assertIn("M6-exit-test.md does not exist", out.stderr)
            return
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertTrue(out.stdout.startswith("measured inputs: research/runs/M6-exit-test.md; projected from the proofs of "
                                              "GPT-2 124M on a GPU in: research/runs/M5-exit-test.md; "))
        self.assertIn("== the proof of 512 + 512 tokens, the full request, beside what the proofs of smaller requests "
                      "project for it", out.stdout)
        self.assertIn("  from the proof of 16 + 16 tokens, ", out.stdout)
        self.assertIn("  from the proof of 64 + 64 tokens, ", out.stdout)


class Cpu(unittest.TestCase):
    def test_a_cpu_proof_of_a_synthetic_model_gives_no_projection(self):
        out = run(os.path.join(HERE, "made-up-cpu-run.txt"))
        self.assertEqual(out.returncode, 0, out.stderr)
        self.assertNotIn("(projected)", out.stdout)
        self.assertIn("none: the file has no compressed proof of GPT-2 124M made with SP1's CUDA prover", out.stdout)
        self.assertIn("They say nothing about GPT-2 and do not predict a GPU", out.stdout)
        self.assertIn("a run that stopped (no public values)", out.stdout)
        self.assertIn("another program, prover cpu, compressed", out.stdout)
        self.assertIn("cycles not counted", out.stdout)

    def test_timed_commands(self):
        out = run(os.path.join(HERE, "made-up-cpu-run.txt")).stdout
        self.assertIn("   40.00 s  10,000,000,000 bytes = 10.00 GB; footprint 15.00 GB  env scripts/m5-guard.sh 100 17 "
                      "/usr/bin/time -l intgpt2-sp1 prove --prover cpu", out)
        # A command inside another: the inner one ends first.
        self.assertIn("    1.00 s   1,000,000,000 bytes =  1.00 GB  /usr/bin/time -l scripts/inner.sh", out)
        self.assertIn("    2.00 s   3,000,000,000 bytes =  3.00 GB  /usr/bin/time -l scripts/outer.sh", out)

    def test_samples_of_a_run_without_a_gpu_give_no_gpu_figure(self):
        out = run(os.path.join(HERE, "made-up-cpu-run.txt")).stdout
        self.assertIn("smallest, prover cpu: no GPU took part", out)
        self.assertNotIn("1,234", out)
        self.assertNotIn("GPU memory in use", out)

    def test_a_file_without_a_proof_is_an_error(self):
        with tempfile.TemporaryDirectory() as folder:
            path = os.path.join(folder, "empty.txt")
            with open(path, "w", encoding="ascii") as f:
                f.write("RESULT execute mode=checked\n")
            out = run(path)
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("no RESULT prove line", out.stderr)
        self.assertNotEqual(run(path).returncode, 0)


if __name__ == "__main__":
    unittest.main()
