#!/usr/bin/env python3
"""Tests of model/m12_proofs.py, which reads the proofs of milestone M12, part B, from its record.
Run: python3 -I tests/m5/test_m12_proofs.py

made-up-m12-record.md and made-up-m12-machines.md, beside this file, were written by hand in the form of the
records and say so in their first line. No number in it is a measurement, and none may be quoted. The figures of the programs before
M12 that the script sets beside it are the recorded ones, read from their records.
"""

import os
import subprocess
import sys
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
SCRIPT = os.path.join(ROOT, "model", "m12_stage2.py")
MADE_UP = os.path.join(HERE, "made-up-m12-record.md")
RECORD = os.path.join(ROOT, "research", "runs", "M12-exit-test.md")
MACHINES = os.path.join(HERE, "made-up-m12-machines.md")
LATER = os.path.join(ROOT, "research", "runs", "M12-full-requests.md")

sys.path.insert(0, os.path.join(ROOT, "model"))
import m12_proofs  # noqa: E402


def run(*args):
    return subprocess.run([sys.executable, "-I", SCRIPT, *args], capture_output=True, text=True, timeout=300, cwd=ROOT)


class MadeUp(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        out = run("--proofs", MADE_UP)
        assert out.returncode == 0, out.stderr
        cls.out = out.stdout
        cls.runs, cls.serving = m12_proofs.parse(MADE_UP)

    def test_the_file_says_that_it_is_made_up(self):
        with open(MADE_UP, encoding="ascii") as f:
            self.assertTrue(f.readline().startswith("MADE UP FOR A TEST."))

    def test_only_a_run_with_a_proof_verified_on_the_machine_counts(self):
        # new-gemma3 and the first full-gpt2 have a header and neither a proof nor a line DONE. patched-gemma3
        # has a line RESULT prove and a line in the list of the proofs, and no line DONE: its proof was made
        # and not verified on the machine, and it must not count either.
        self.assertEqual([r["label"] for r in self.runs],
                         ["control-gpt2", "new-gpt2", "patched-gpt2", "patched-8-gpt2", "batch8-gpt2", "full-gpt2-again"])
        self.assertNotIn("new-gemma3", self.out)
        self.assertNotIn("patched-gemma3", self.out)
        self.assertNotIn("77.000", self.out)
        with open(MADE_UP, encoding="ascii") as f:
            text = f.read()
        self.assertIn("label=patched-gemma3", text)
        self.assertIn("prove_s=77.000", text)
        self.assertNotIn("DONE run patched-gemma3", text)

    def test_the_serving_run_of_one_model_is_not_read_for_the_other(self):
        # The made-up record has a serving run of each model and a proof of the full request of GPT-2 124M only.
        self.assertEqual(sorted(self.serving), ["GPT-2 124M", "Gemma 3 270M"])
        self.assertEqual(m12_proofs.serving_of(self.serving["GPT-2 124M"])[0], 0.01)
        self.assertEqual(m12_proofs.serving_of(self.serving["Gemma 3 270M"])[0], 0.04)
        self.assertNotIn("4.0000e-02", self.out)

    def test_the_role_of_a_run_is_in_its_label(self):
        self.assertEqual([m12_proofs.role(r) for r in self.runs],
                         ["control", "new", "patched", "patched-8", "batch8", "full"])
        self.assertEqual(m12_proofs.find(self.runs, "full", "gpt2")["label"], "full-gpt2-again")
        self.assertIsNone(m12_proofs.find(self.runs, "full", "gemma3"))

    def test_a_run_has_its_proof_its_shards_and_its_permit(self):
        batch = m12_proofs.find(self.runs, "batch8", "gpt2")
        self.assertEqual((batch["requests"], batch["prove_s"], batch["shards"], batch["server"]), (8, 160.0, 16, "patched"))
        self.assertEqual(batch["proof"]["stem"], "gpu-8x16x16-20990101T000600Z")
        self.assertEqual(batch["permit"]["held_percent"], 97.0)
        self.assertEqual((batch["cpus_allowed"], batch["cpu_quota"]), ("64", "32.00"))

    def test_the_control_and_the_program_of_m12(self):
        self.assertIn("GPT-2 124M: before M12 200.000 s, M12 100.000 s: 0.500 times the time (-50.00 %)", self.out)
        self.assertIn("shards 20 and 10: 0.500 times", self.out)
        self.assertIn("Gemma 3 270M: the record has not both proofs", self.out)

    def test_the_two_servers(self):
        self.assertIn("GPT-2 124M: released 100.000 s, patched 90.000 s: 0.900 times (-10.00 %)", self.out)
        self.assertIn("is not SP1's code and Succinct Labs has not reviewed it", self.out)
        # The sum over both models is printed only with both models' proofs.
        self.assertNotIn("both models: released", self.out)
        self.assertIn("with 8 pinned buffers for the core prover (SP1_GPU_CORE_PINNED_BUFFERS=8; the release has 4): "
                      "95.000 s", self.out)

    def test_a_batch_is_set_beside_one_request_made_with_the_same_server(self):
        self.assertIn("GPT-2 124M: 8 requests in 160.000 s, 20.000 s per request; one alone 90.000 s (patched-gpt2, "
                      "the patched server; the batch with the patched one): 4.500 times cheaper per request", self.out)
        short = m12_proofs.short_requests(MADE_UP)
        self.assertEqual(sorted(short), ["GPT-2 124M"])
        self.assertEqual(sorted(short["GPT-2 124M"]), ["alone", "batch", "control", "new", "patched"])
        self.assertEqual(short["GPT-2 124M"]["alone"]["label"], "patched-gpt2")

    def test_the_full_request_and_its_multiple(self):
        # b is the faster of the two levels of the serving run under the heading of the model: 20.48 s for
        # 2,048 replies. The line RESULT under the next heading is not part of that run.
        self.assertIn("GPT-2 124M: 1,000.000 s with the patched server, 100 shards", self.out)
        self.assertIn("b = 1.0000e-02 GPU-seconds per reply at max_num_seqs 256, the faster of 256, 1024; multiple of "
                      "serving cost 1.00 x 10^5", self.out)
        full = m12_proofs.full_requests(MADE_UP)
        self.assertEqual(sorted(full), ["GPT-2 124M"])
        self.assertEqual((full["GPT-2 124M"]["prove_s"], full["GPT-2 124M"]["b"], full["GPT-2 124M"]["server"]),
                         (1000.0, 0.01, "patched"))
        self.assertEqual(full["GPT-2 124M"]["proof"]["bytes"], 1000)

    def test_a_model_without_a_serving_run_has_no_multiple(self):
        self.assertEqual(m12_proofs.serving_of(None), "no serving run of this model in the record")
        self.assertEqual(m12_proofs.serving_of("nothing\n"), "the serving run of this model has no line RESULT full-load")


class Machines(unittest.TestCase):
    """A record of more than one machine: each under a heading `## Machine N: `, the labels the same."""

    @classmethod
    def setUpClass(cls):
        out = run("--proofs", MACHINES)
        assert out.returncode == 0, out.stderr
        cls.out = out.stdout
        cls.runs, cls.serving = m12_proofs.parse(MACHINES)

    def test_the_file_says_that_it_is_made_up(self):
        with open(MACHINES, encoding="ascii") as f:
            self.assertTrue(f.readline().startswith("MADE UP FOR A TEST."))

    def test_a_label_counts_once_for_each_machine(self):
        self.assertEqual([(r["machine"], r["label"], r["prove_s"]) for r in self.runs],
                         [(2, "control-gpt2", 300.0), (3, "control-gpt2", 150.0), (3, "full-gpt2", 800.0)])
        self.assertEqual([r["proof"]["stem"] for r in self.runs],
                         ["gpu-16x16-20990102T000100Z", "gpu-16x16-20990103T000100Z", "gpu-512x512-20990103T000300Z"])
        self.assertEqual([r["cpu_quota"] for r in self.runs], ["50.00", "40.00", "40.00"])
        # The two controls have the same label: each has the file of its own machine's list.
        self.assertEqual([(r["proof"]["bytes"], r["proof"]["sha256"][0]) for r in self.runs],
                         [(1100, "2"), (1300, "3"), (2000, "4")])

    def test_a_record_of_one_machine_has_no_number(self):
        runs, _ = m12_proofs.parse(MADE_UP)
        self.assertEqual({r["machine"] for r in runs}, {None})

    def test_each_machine_is_printed_by_itself(self):
        lines = self.out.splitlines()
        two, three = lines.index("== machine 2 of this record"), lines.index("== machine 3 of this record")
        self.assertLess(two, three)
        second, third = "\n".join(lines[two:three]), "\n".join(lines[three:])
        self.assertIn("   GPT-2 124M: 300.000 s here; ", second)
        self.assertIn("a quota of 50.00", second)
        self.assertNotIn("512x512", second)
        self.assertNotIn("the machine's script, from its start", second)
        self.assertIn("   GPT-2 124M: 150.000 s here; ", third)
        self.assertIn("   GPT-2 124M: 800.000 s with the released server, 90 shards", third)
        self.assertIn("the machine's script, from its start to its last line: 3,600 s, 1.00 hours, 3 runs", third)
        self.assertIn("b = 2.0000e-02 GPU-seconds per reply", third)
        self.assertIn("multiple of serving cost 4.00 x 10^4", third)
        self.assertNotIn("300.000", third)

    def test_the_full_request_is_that_of_the_machine_that_proved_it(self):
        full = m12_proofs.full_requests(MACHINES)
        self.assertEqual(sorted(full), ["GPT-2 124M"])
        r = full["GPT-2 124M"]
        self.assertEqual((r["machine"], r["prove_s"], r["b"], r["server"], r["proof"]["bytes"]),
                         (3, 800.0, 0.02, "released", 2000))

    def test_a_serving_run_is_read_for_the_proofs_of_its_own_machine_only(self):
        # Both machines have a serving run of GPT-2 124M, of 4.0e-02 (machine 2) and 2.0e-02 (machine 3) GPU-seconds
        # per reply. The full request was proved on machine 3: its multiple is with machine 3's run alone.
        _, serving = m12_proofs.parse_machines(MACHINES)
        self.assertEqual(sorted(serving), [2, 3])
        self.assertEqual(m12_proofs.serving_of(serving[2]["GPT-2 124M"])[0], 0.04)
        self.assertEqual(m12_proofs.serving_of(serving[3]["GPT-2 124M"])[0], 0.02)
        self.assertEqual(m12_proofs.full_requests(MACHINES)["GPT-2 124M"]["b"], 0.02)
        self.assertNotIn("4.0000e-02", self.out)
        self.assertNotIn("3.0000e-02", self.out)

    def test_a_full_request_without_a_serving_run_of_its_machine_has_no_multiple(self):
        import tempfile
        with open(MACHINES, encoding="ascii") as f:
            text = f.read()
        head, _, tail = text.partition("## Machine 3: ")
        cut = tail.index("### The serving run of GPT-2 124M on the same machine")
        with tempfile.NamedTemporaryFile("w", suffix=".md", encoding="ascii", delete=False) as f:
            f.write(head + "## Machine 3: " + tail[:cut])
        try:
            self.assertEqual(m12_proofs.full_requests(f.name), {})
            out = run("--proofs", f.name)
            self.assertEqual(out.returncode, 0, out.stderr)
            self.assertIn("no serving run of this model in the record: no multiple", out.stdout)
            self.assertNotIn("multiple of serving cost", out.stdout.split("== machine 3 of this record")[1])
        finally:
            os.unlink(f.name)


class Record(unittest.TestCase):
    def test_the_record_quotes_what_the_script_prints(self):
        """Once part B is recorded: every line that the script prints from the record stands in the record."""
        runs, _ = m12_proofs.parse(RECORD)
        if not runs:
            self.skipTest("part B is not in the record")
        out = run("--proofs")
        self.assertEqual(out.returncode, 0, out.stderr)
        with open(RECORD, encoding="utf-8") as f:
            record = f.read()
        for line in out.stdout.splitlines():
            self.assertIn(line, record)

    def test_the_record_of_the_later_machines_quotes_what_the_script_prints(self):
        if not os.path.exists(LATER):
            self.skipTest("no record of later machines")
        out = run("--proofs", "research/runs/M12-full-requests.md")
        self.assertEqual(out.returncode, 0, out.stderr)
        with open(LATER, encoding="utf-8") as f:
            record = f.read()
        for line in out.stdout.splitlines():
            self.assertIn(line, record)


if __name__ == "__main__":
    unittest.main()
