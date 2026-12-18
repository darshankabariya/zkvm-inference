#!/usr/bin/env python3
"""Tests of milestone M38's scripts for a rented card, on the laptop: scripts/m38-gpu.sh and scripts/m38-bundle.sh
parse; the run refuses a wrong call, and a bundle with a changed file before it looks at the card; the pins that it
reads from scripts/m5-gpu-setup.sh are there; the test files, the tests and the commands that it names exist;
`m38-bundle.sh --list` gives one SHA-256, the same twice. The steps on the card are not rehearsed here.

Run: python3 -I tests/m20/test_m38.py
"""
import os
import re
import shutil
import subprocess
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "..")
GPU, PACK = (os.path.join(ROOT, "scripts", name) for name in ("m38-gpu.sh", "m38-bundle.sh"))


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
        for args in (["check"], ["--cpus", "x"], ["--blocks", "0"], ["--blocks", "two"], ["--blocks"], ["--other"]):
            out = subprocess.run(["bash", GPU] + args, capture_output=True, text=True, timeout=60)
            self.assertEqual(out.returncode, 2, (args, out.stdout, out.stderr))

    def test_a_changed_file_of_the_bundle_stops_it_before_the_card(self):
        with tempfile.TemporaryDirectory() as box:
            bundle, bin_ = os.path.join(box, "m38-bundle"), os.path.join(box, "bin")
            os.makedirs(bundle)
            os.makedirs(bin_)
            shutil.copy(GPU, bundle)
            for name in ("code.txt", "programs.txt"):
                with open(os.path.join(bundle, name), "w", encoding="utf-8") as f:
                    f.write("made up\n")
            listed = subprocess.run(["shasum", "-a", "256", "code.txt", "programs.txt"], cwd=bundle,
                                    capture_output=True, text=True, check=True).stdout
            with open(os.path.join(bundle, "SHA256SUMS"), "w", encoding="utf-8") as f:
                f.write(listed)
            with open(os.path.join(bundle, "programs.txt"), "a", encoding="utf-8") as f:
                f.write("changed\n")
            seen = os.path.join(box, "card-was-asked")
            stand_in(bin_, "sha256sum", 'exec shasum -a 256 "$@"\n')
            stand_in(bin_, "nvidia-smi", f'touch "{seen}"; exit 1\n')
            env = dict(os.environ, PATH=bin_ + os.pathsep + os.environ["PATH"])
            out = subprocess.run(["bash", os.path.join(bundle, "m38-gpu.sh"), "--foreground"], env=env,
                                 capture_output=True, text=True, timeout=60)
            self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
            self.assertIn("M38 GPU STOPPED: a file of the bundle has another SHA-256", out.stdout)
            self.assertFalse(os.path.exists(seen), "the card was asked before the bundle was checked")

    def test_the_pins_it_reads_are_there(self):
        setup = read("scripts", "m5-gpu-setup.sh")
        names = re.search(r"grep -E '\^\(([A-Z0-9_|]+)\)='", read("scripts", "m38-gpu.sh")).group(1).split("|")
        for name in names:
            self.assertEqual(len(re.findall(rf"^{name}=\S+", setup, flags=re.M)), 1, name)

    def test_the_tests_and_the_commands_it_names_exist(self):
        script, main = read("scripts", "m38-gpu.sh"), read("crates", "tensor-host", "src", "main.rs")
        files = set(re.findall(r"^tests (\w+) --test (\w+)", script, flags=re.M))
        self.assertEqual({f for _, f in files}, {"trees", "rows", "classes", "batching", "witness", "relations", "engine"})
        self.assertTrue(all(name == f for name, f in files), files)
        for _, name in files:
            self.assertTrue(os.path.isfile(os.path.join(ROOT, "crates", "tensor-card", "tests", name + ".rs")), name)
        # Each test the run must see pass is a test of its file.
        for name, tests in re.findall(r"^ran (\w+) ((?:[\w ]|\\\n)+)$", script, flags=re.M):
            source = read("crates", "tensor-card", "tests", name + ".rs")
            for t in tests.replace("\\\n", " ").split():
                self.assertRegex(source, rf"#\[test\]\n(#\[[^\n]+\]\n)*fn {t}\(", (name, t))
        for command in ("model-program", "card-trees", "model-root", "card-session", "card-prove"):
            self.assertIn(command, script)
            self.assertIn(f'"{command}"', main)

    def test_the_check_takes_the_lines_cargo_prints_for_the_tests_it_names(self):
        # cargo prints a test that must panic as `test NAME - should panic ... ok`: M38's first rental stopped after
        # its whole check had passed, because the run looked for `test NAME ... ok` alone.
        script = read("scripts", "m38-gpu.sh")
        ran = re.search(r"^ran\(\) \{.*?^\}$", script, flags=re.M | re.S).group(0)
        named = re.findall(r"^ran (\w+) ((?:[\w ]|\\\n)+)$", script, flags=re.M)
        self.assertTrue(named)
        panics = 0
        for name, tests in named:
            source = read("crates", "tensor-card", "tests", name + ".rs")
            tests = tests.replace("\\\n", " ").split()
            printed = []
            for t in tests:
                attrs = re.search(rf"#\[test\]\n((?:#\[[^\n]+\]\n)*)fn {t}\(", source).group(1)
                panics += "should_panic" in attrs
                printed.append(f"test {t}{' - should panic' if 'should_panic' in attrs else ''} ... ok")
            for lines, code in ((printed, 0), (printed[1:], 1), ([printed[0].replace(" ... ok", " ... FAILED")] + printed[1:], 1)):
                with tempfile.TemporaryDirectory() as res:
                    with open(os.path.join(res, f"test-{name}.txt"), "w", encoding="utf-8") as f:
                        f.write("\n".join(["running 5 tests"] + lines + ["test result: ok."]) + "\n")
                    call = f'RES="{res}"\nstop() {{ echo "STOPPED: $*"; exit 1; }}\n{ran}\nran {name} {" ".join(tests)}\n'
                    out = subprocess.run(["bash", "-c", call], capture_output=True, text=True, timeout=60)
                    self.assertEqual(out.returncode, code, (name, lines, out.stdout))
        self.assertEqual(panics, 2, "the two refusals of the setting N are tests that must panic")

    def test_the_switch_it_sets_is_the_commands(self):
        script, card = read("scripts", "m38-gpu.sh"), read("crates", "tensor-host", "src", "card.rs")
        for word in ("off", "all"):
            self.assertIn(f"CARD_MEMORY={word}", script)
            self.assertIn(f'Ok("{word}")', card)
        self.assertIn('std::env::var("CARD_MEMORY")', card)

    def test_the_list_of_the_code_is_one_sha256(self):
        got = [subprocess.run(["bash", PACK, "--list"], capture_output=True, text=True, check=True).stdout for _ in range(2)]
        self.assertRegex(got[0], r"\A[0-9a-f]{64}\n\Z")
        self.assertEqual(got[0], got[1])


if __name__ == "__main__":
    unittest.main()
