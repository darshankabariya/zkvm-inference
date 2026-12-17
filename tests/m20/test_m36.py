#!/usr/bin/env python3
"""Tests of milestone M36's scripts for a rented card, on the laptop: scripts/m36-gpu.sh and scripts/m36-bundle.sh
parse; the run refuses a wrong call, and a bundle with a changed file before it looks at the card; the pins that it
reads from scripts/m34-gpu.sh and scripts/m5-gpu-setup.sh are there; the tests and the commands that it names exist;
`m36-bundle.sh --list` gives one SHA-256, the same twice. The steps on the card are not rehearsed here: they ran on one
L40S and one H200 (research/runs/M36-card.md, M36-h200.md).

Run: python3 -I tests/m20/test_m36.py
"""
import os
import re
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
GPU, PACK = (os.path.join(ROOT, "scripts", name) for name in ("m36-gpu.sh", "m36-bundle.sh"))


def read(*parts):
    with open(os.path.join(ROOT, *parts), encoding="utf-8") as f:
        return f.read()


def stand_in(folder, name, body):
    path = os.path.join(folder, name)
    with open(path, "w", encoding="utf-8") as f:
        f.write("#!/bin/bash\n" + body)
    os.chmod(path, 0o755)


class Scripts(unittest.TestCase):
    def test_they_parse(self):
        for path in (GPU, PACK):
            out = subprocess.run(["bash", "-n", path], capture_output=True, text=True)
            self.assertEqual(out.returncode, 0, out.stderr)

    def test_a_wrong_call_is_refused(self):
        for args in ([], ["both"], ["check", "--cpus", "x"], ["session", "--other"]):
            out = subprocess.run(["bash", GPU] + args, capture_output=True, text=True, timeout=60)
            self.assertEqual(out.returncode, 2, (args, out.stdout, out.stderr))

    def test_a_changed_file_of_the_bundle_stops_it_before_the_card(self):
        with tempfile.TemporaryDirectory() as box:
            bundle, bin_ = os.path.join(box, "m36-bundle"), os.path.join(box, "bin")
            os.makedirs(bundle)
            os.makedirs(bin_)
            shutil.copy(GPU, bundle)
            for name in ("code.txt", "programs.txt", "expected.txt"):
                with open(os.path.join(bundle, name), "w", encoding="utf-8") as f:
                    f.write("made up\n")
            listed = subprocess.run(["shasum", "-a", "256", "code.txt", "programs.txt", "expected.txt"], cwd=bundle,
                                    capture_output=True, text=True, check=True).stdout
            with open(os.path.join(bundle, "SHA256SUMS"), "w", encoding="utf-8") as f:
                f.write(listed)
            with open(os.path.join(bundle, "expected.txt"), "a", encoding="utf-8") as f:
                f.write("changed\n")
            seen = os.path.join(box, "card-was-asked")
            stand_in(bin_, "sha256sum", 'exec shasum -a 256 "$@"\n')
            stand_in(bin_, "nvidia-smi", f'touch "{seen}"; exit 1\n')
            env = dict(os.environ, PATH=bin_ + os.pathsep + os.environ["PATH"])
            out = subprocess.run(["bash", os.path.join(bundle, "m36-gpu.sh"), "check", "--foreground"], env=env,
                                 capture_output=True, text=True, timeout=60)
            self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
            self.assertIn("M36 GPU STOPPED: a file of the bundle has another SHA-256", out.stdout)
            self.assertFalse(os.path.exists(seen), "the card was asked before the bundle was checked")

    def test_the_pins_it_reads_are_there(self):
        m34, setup = read("scripts", "m34-gpu.sh"), read("scripts", "m5-gpu-setup.sh")
        self.assertEqual(len(re.findall(r"^GPT2_REVISION=[0-9a-f]{40}$", m34, flags=re.M)), 1)
        self.assertEqual(len(re.findall(r"^IMAGE=\S+@sha256:[0-9a-f]{64}$", m34, flags=re.M)), 1)
        names = re.search(r"grep -E '\^\(([A-Z0-9_|]+)\)='", read("scripts", "m36-gpu.sh")).group(1).split("|")
        for name in names:
            self.assertEqual(len(re.findall(rf"^{name}=\S+", setup, flags=re.M)), 1, name)

    def test_the_tests_and_the_commands_it_names_exist(self):
        script, main = read("scripts", "m36-gpu.sh"), read("crates", "tensor-host", "src", "main.rs")
        tests = set(re.findall(r"^ *tests [\w-]+ --test (\w+)", script, flags=re.M))
        self.assertEqual(tests, {"trees", "witness", "relations", "engine"})
        for name in tests:
            self.assertTrue(os.path.isfile(os.path.join(ROOT, "crates", "tensor-card", "tests", name + ".rs")), name)
        for command in ("model-program", "card-trees", "model-root", "card-session", "card-prove"):
            self.assertIn(command, script)
            self.assertIn(f'"{command}"', main)

    def test_the_list_of_the_code_is_one_sha256(self):
        got = [subprocess.run(["bash", PACK, "--list"], capture_output=True, text=True, check=True).stdout for _ in range(2)]
        self.assertRegex(got[0], r"\A[0-9a-f]{64}\n\Z")
        self.assertEqual(got[0], got[1])


if __name__ == "__main__":
    unittest.main()
