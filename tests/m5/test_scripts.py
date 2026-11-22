#!/usr/bin/env python3
"""Tests of the scripts of milestone M5, on any machine: no GPU, no proof, no network.

Run from anywhere: python3 -I tests/m5/test_scripts.py

- every script under scripts/ is bash that parses (`bash -n`);
- the decisions of scripts/m5-gpu-setup.sh, fed made-up nvidia-smi output;
- scripts/m5-guard.sh stops a command for time and for memory, and passes an exit code on;
- scripts/m5-gpu-run.sh, with stand-ins for the proving command, the verifier and nvidia-smi: the
  order of the proofs, the second try with a GPU server started beforehand, a failed proof, a refused
  proof, the commitment the verifier is given, the time cap, the samples, the run in the background.

Everything that stands in for a card or a proof here was written by hand for these tests. Nothing in
this file is output of a real card or machine, and no number in it is a measurement.
"""

import glob
import os
import stat
import subprocess
import tempfile
import time
import unittest

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
SETUP = os.path.join(ROOT, "scripts", "m5-gpu-setup.sh")
GUARD = os.path.join(ROOT, "scripts", "m5-guard.sh")
RUN = os.path.join(ROOT, "scripts", "m5-gpu-run.sh")


def run(args, **more):
    return subprocess.run(args, capture_output=True, text=True, timeout=120, cwd=ROOT, **more)


# Made up, in the form of `nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader`.
L40S = "NVIDIA L40S, 46068 MiB, 570.124.06\n"
QUERIES = {
    "l40s": L40S,
    "two l40s": L40S + L40S,
    "h100": "NVIDIA H100 PCIe, 81559 MiB, 570.124.06\n",
    "rtx 5090": "NVIDIA GeForce RTX 5090, 32607 MiB, 570.124.06\n",
    "l40s and rtx 4090": L40S + "NVIDIA GeForce RTX 4090, 24564 MiB, 570.124.06\n",
    "titan": "NVIDIA TITAN RTX, 24220 MiB, 570.124.06\n",
    "lower case": "geforce rtx 3090, 24576 MiB, 570.124.06\n",
    "small": "NVIDIA T4, 15360 MiB, 570.124.06\n",
    "empty": "",
    "no devices": "No devices were found\n",
}


def smi(cuda):
    """Made up, in the form of the header of plain nvidia-smi."""
    word, cuda = ("UMD ", cuda[4:]) if cuda.startswith("UMD ") else ("", cuda)
    return ("+-----------------------------------------------------------------------------+\n"
            f"| NVIDIA-SMI 570.124.06    Driver Version: 570.124.06    CUDA {word}Version: {cuda:8s}|\n"
            "|-----------------------------------------+-----------------------------------+\n")


# (query, CUDA version or None, accepted, what the output must say)
DECISIONS = [
    ("l40s", "12.8", True, "ACCEPTED: 1 card(s)"),
    ("l40s", "12.9", True, "CUDA 12.9"),
    ("l40s", "12.10", True, "CUDA 12.10"),
    ("l40s", "13.0", True, "CUDA 13.0"),
    ("l40s", "UMD 13.2", True, "CUDA 13.2"),
    ("l40s", "UMD 12.2", False, "REFUSED: CUDA 12.2 is below 12.8"),
    ("two l40s", "12.8", True, "ACCEPTED: 2 card(s)"),
    ("h100", "12.8", True, "ACCEPTED: 1 card(s)"),
    ("l40s", "12.7", False, "REFUSED: CUDA 12.7 is below 12.8"),
    ("l40s", "12.4", False, "REFUSED: CUDA 12.4 is below 12.8"),
    ("l40s", "11.8", False, "REFUSED: CUDA 11.8 is below 12.8"),
    ("l40s", "9.9", False, "REFUSED: CUDA 9.9 is below 12.8"),
    ("l40s", None, False, "REFUSED: nvidia-smi names no CUDA version"),
    ("rtx 5090", "12.8", False, "REFUSED: NVIDIA GeForce RTX 5090 is a GeForce or Titan card"),
    ("l40s and rtx 4090", "12.8", False, "REFUSED: NVIDIA GeForce RTX 4090 is a GeForce or Titan card"),
    ("titan", "12.8", False, "REFUSED: NVIDIA TITAN RTX is a GeForce or Titan card"),
    ("lower case", "12.8", False, "REFUSED: geforce rtx 3090 is a GeForce or Titan card"),
    ("small", "12.8", False, "REFUSED: 15360 MiB of memory"),
    ("empty", "12.8", False, "REFUSED: nvidia-smi names no card"),
    ("no devices", "12.8", False, "REFUSED: cannot read this line of nvidia-smi"),
]


class Syntax(unittest.TestCase):
    def test_every_script_parses(self):
        scripts = sorted(glob.glob(os.path.join(ROOT, "scripts", "*.sh")))
        self.assertGreater(len(scripts), 10)
        for script in scripts:
            self.assertEqual(run(["bash", "-n", script]).returncode, 0, script)


class Decisions(unittest.TestCase):
    def test_the_card_and_the_driver(self):
        for query, cuda, accepted, says in DECISIONS:
            with tempfile.TemporaryDirectory() as folder:
                q, s = os.path.join(folder, "query.txt"), os.path.join(folder, "smi.txt")
                with open(q, "w", encoding="ascii") as f:
                    f.write(QUERIES[query])
                with open(s, "w", encoding="ascii") as f:
                    f.write(smi(cuda) if cuda else "NVIDIA-SMI has failed\n")
                out = run([SETUP, "--decide", q, s])
            what = f"{query}, CUDA {cuda}: {out.stdout}{out.stderr}"
            self.assertEqual(out.returncode == 0, accepted, what)
            self.assertIn(says, out.stdout, what)
            self.assertEqual("ACCEPTED" in out.stdout, accepted, what)
            self.assertEqual("REFUSED" in out.stdout, not accepted, what)

    def test_shared_memory(self):
        for kib, accepted in [(65536, False), (4 * 1024 * 1024 - 1, False), (4 * 1024 * 1024, True),
                              (16 * 1024 * 1024, True)]:
            out = run([SETUP, "--decide-shm", str(kib)])
            self.assertEqual(out.returncode == 0, accepted, f"{kib}: {out.stdout}")

    def test_without_a_bundle_nothing_starts(self):
        self.assertEqual(run([SETUP]).returncode, 2)
        self.assertEqual(run([SETUP, os.path.join(ROOT, "tests")]).returncode, 2)


class Guard(unittest.TestCase):
    def test_time(self):
        out = run([GUARD, "1", "8", "sleep", "30"])
        self.assertEqual(out.returncode, 124, out.stderr)
        self.assertIn("stopped for time", out.stderr)

    def test_memory(self):
        hog = "import time; x = bytearray(b'a' * (1200 << 20)); time.sleep(20)"
        out = run([GUARD, "30", "1", "python3", "-I", "-c", hog])
        self.assertEqual(out.returncode, 125, out.stderr)
        self.assertIn("stopped for memory", out.stderr)

    def test_a_child_of_the_command_counts_and_is_stopped_too(self):
        # As with /usr/bin/time in front: the memory is the child's.
        hog = "import time; x = bytearray(b'a' * (1200 << 20)); time.sleep(20); print('not stopped')"
        out = run([GUARD, "30", "1", "sh", "-c", "python3 -I -c \"$0\"; true", hog])
        self.assertEqual(out.returncode, 125, out.stderr)
        self.assertNotIn("not stopped", out.stdout)

    def test_the_exit_code_and_the_output_are_the_commands(self):
        out = run([GUARD, "30", "8", "sh", "-c", "echo hello; exit 7"])
        self.assertEqual((out.returncode, out.stdout), (7, "hello\n"), out.stderr)
        self.assertIn("not stopped", out.stderr)


# A stand-in for intgpt2-sp1. `FAIL_FIRST` proofs fail before one is made; the request 16x16 can be
# made to fail or to take long.
SP1 = """#!/bin/sh
if [ "$1" = program ]; then echo "PROGRAM bytes=1 sha256=stand-in"; exit 0; fi
[ "$1" = prove ] || exit 9
echo "$*" >> "$STAND_IN/calls.txt"
while [ "$#" -gt 0 ]; do
  case "$1" in --proof) out="$2" ;; --request) request="$2" ;; esac
  shift
done
n=$(wc -l < "$STAND_IN/calls.txt" | tr -d ' ')
if [ "$n" -le "${FAIL_FIRST:-0}" ]; then echo "Could not connect to a socket (stand-in)" >&2; exit 1; fi
sleep "${SECONDS_PER_PROOF:-1}"
echo "stand-in, not a proof" > "$out"
echo "RESULT prove prover=stand-in request=$(basename "$request")"
"""
VERIFY = """#!/bin/sh
echo "check: nothing, a stand-in"
echo "${SAYS:-VERIFIED}"
[ "${SAYS:-VERIFIED}" = VERIFIED ]
"""
# A stand-in for the GPU server: opens a socket after a moment and stays.
SERVER = """#!/bin/sh
echo started >> "$STAND_IN/server.txt"
exec python3 -I -c "
import socket, sys, time
s = socket.socket(socket.AF_UNIX); s.bind(sys.argv[1]); s.listen()
time.sleep(60)
" "$M5_SOCKET"
"""
SMI = """#!/bin/sh
case "$*" in
  *memory.used*) echo "1234, 56" ;;
  *) echo "Stand-in, 24576 MiB, 0.0" ;;
esac
"""


class GpuRun(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.folder = self.tmp.name
        for name, text in [("intgpt2-sp1", SP1), ("intgpt2-verify", VERIFY), ("nvidia-smi", SMI),
                           ("server", SERVER)]:
            path = os.path.join(self.folder, name)
            with open(path, "w", encoding="ascii") as f:
                f.write(text)
            os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)
        self.out = os.path.join(self.folder, "out")
        os.makedirs(os.path.join(self.out, "requests"))
        for name in ["smallest", "16x16"]:
            with open(os.path.join(self.out, "requests", name + ".txt"), "w", encoding="ascii") as f:
                f.write("commitment " + "ab" * 32 + "\n")
            open(os.path.join(self.out, "requests", name + ".hints.bin"), "w", encoding="ascii").close()

    def start(self, *args, **env):
        everything = dict(os.environ)
        everything.update({"STAND_IN": self.folder, "M5_OUT": self.out, "M5_SAMPLE_SECONDS": "1",
                           "M5_PROVER": "cpu", "M5_WEIGHTS": os.path.join(self.folder, "intgpt2-sp1"),
                           "M5_SP1": os.path.join(self.folder, "intgpt2-sp1"),
                           "M5_VERIFY": os.path.join(self.folder, "intgpt2-verify"),
                           "M5_SERVER": os.path.join(self.folder, "server"),
                           "M5_SOCKET": os.path.join(self.folder, "s"),
                           "PATH": self.folder + os.pathsep + os.environ["PATH"]})
        everything.update(env)
        return run([RUN, *args], env=everything)

    def calls(self):
        with open(os.path.join(self.folder, "calls.txt"), encoding="ascii") as f:
            return f.read().splitlines()

    def test_the_smallest_proof_alone(self):
        out = self.start("smallest", "--foreground")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual(len(self.calls()), 1)
        self.assertIn("--prover cpu --kind compressed", self.calls()[0])
        self.assertIn("tests/fixtures/synth-c.bin", self.calls()[0])
        tail = out.stdout.rstrip().splitlines()
        self.assertTrue(tail[-1].startswith("GPU RUN DONE: 1 proof(s)"), tail)
        self.assertEqual(tail[-2], "RESULT prove prover=stand-in request=smallest.txt")
        self.assertRegex(tail[-3], r"^SAMPLES proof=smallest prover=cpu samples=[1-9]\d* gpu_mem_mib=1234 "
                                   r"gpu_util_percent=56 gpu_server_rss_kib=0 prove_rss_kib=\d+$")
        self.assertEqual(out.stdout.count("RESULT prove"), 2)      # in the output of the proof, and at the end

    def test_the_smallest_proof_comes_before_the_request(self):
        out = self.start("--foreground")                           # 16x16 is the default
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual(len(self.calls()), 2)
        self.assertIn("smallest.txt", self.calls()[0])
        self.assertIn("16x16.txt", self.calls()[1])
        tail = out.stdout.rstrip().splitlines()
        self.assertTrue(tail[-1].startswith("GPU RUN DONE: 2 proof(s)"), tail)
        self.assertEqual([line.split(" ", 1)[0] for line in tail[-5:-1]],
                         ["SAMPLES", "RESULT", "SAMPLES", "RESULT"])
        self.assertEqual(tail[-2], "RESULT prove prover=stand-in request=16x16.txt")
        # The time of the start and of the end of each proof, in UTC.
        self.assertEqual(len([x for x in out.stdout.splitlines() if x.startswith("start 20")]), 2)
        self.assertEqual(len([x for x in out.stdout.splitlines() if x.startswith("end   20")]), 2)

    def test_a_second_run_overwrites_nothing(self):
        for n in [1, 2]:
            out = self.start("smallest", "--foreground")
            self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
            self.assertEqual(len(glob.glob(os.path.join(self.out, "gpu-smallest-*Z.proof"))), n)
            self.assertEqual(len(glob.glob(os.path.join(self.out, "gpu-smallest-*Z.samples.csv"))), n)
            time.sleep(1.1)

    def test_a_proof_that_fails_at_once_is_tried_again(self):
        out = self.start("smallest", "--foreground", FAIL_FIRST="2")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual(len(self.calls()), 3)
        self.assertIn("attempt 2 of the proof smallest failed", out.stdout)
        # Without the CUDA prover there is no GPU server to start beforehand.
        self.assertFalse(os.path.exists(os.path.join(self.folder, "server.txt")))

    def test_the_second_try_has_a_gpu_server_started_beforehand(self):
        out = self.start("smallest", "--foreground", FAIL_FIRST="2", M5_PROVER="cuda")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual(len(self.calls()), 3)
        self.assertEqual(out.stdout.count("a GPU server was started beforehand; its socket is there"), 2)
        with open(os.path.join(self.folder, "server.txt"), encoding="ascii") as f:
            self.assertEqual(len(f.read().splitlines()), 2)
        # It is stopped with the script.
        left = subprocess.run(["pgrep", "-f", os.path.join(self.folder, "s") + "$"], capture_output=True, text=True)
        self.assertEqual(left.stdout, "")

    def test_a_proof_that_fails_late_is_not_tried_again(self):
        out = self.start("smallest", "--foreground", FAIL_FIRST="9", M5_RETRY_SECONDS="-1")
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertEqual(len(self.calls()), 1)

    def test_three_failures_are_the_end(self):
        out = self.start("smallest", "--foreground", FAIL_FIRST="9")
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertEqual(len(self.calls()), 3)
        self.assertIn("FAILED: the smallest proof could not be made", out.stdout)
        self.assertNotIn("GPU RUN DONE", out.stdout)

    def test_a_refused_proof_is_the_end(self):
        out = self.start("16x16", "--foreground", SAYS="REFUSED proof: a stand-in")
        self.assertNotEqual(out.returncode, 0)
        self.assertNotIn("GPU RUN DONE", out.stdout)
        self.assertEqual(len(self.calls()), 1)                     # the request is not even started

    def test_the_verifier_is_given_the_commitment_the_repository_records(self):
        with open(os.path.join(self.folder, "intgpt2-verify"), "w", encoding="ascii") as f:
            f.write('#!/bin/sh\necho "$*" >> "$STAND_IN/verify.txt"\necho VERIFIED\n')
        out = self.start("--foreground")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        with open(os.path.join(self.folder, "verify.txt"), encoding="ascii") as f:
            first, second = f.read().splitlines()

        def recorded(path):
            with open(os.path.join(ROOT, path), encoding="ascii") as f:
                return next(line.split()[1] for line in f if line.startswith("commitment "))
        self.assertIn("--commitment " + recorded("tests/fixtures/synth-c.greedy.txt"), first)
        self.assertIn("--commitment " + recorded("tests/expected/gpt2-int.digests.txt"), second)

    def test_the_time_cap(self):
        before = time.monotonic()
        out = self.start("smallest", "--foreground", SECONDS_PER_PROOF="60", M5_CAP_SECONDS="2")
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("CAP: 2 s are over", out.stdout)
        self.assertEqual(len(self.calls()), 1)
        self.assertLess(time.monotonic() - before, 30)

    def test_arguments(self):
        for args in [("32x32",), ("--cap-hours", "x"), ("--cap-hours", "0"), ("--other",)]:
            out = self.start(*args)
            self.assertEqual(out.returncode, 2, f"{args}: {out.stdout}{out.stderr}")
        # Hints of a request that did not come with the bundle.
        out = self.start("64x64", "--foreground")
        self.assertEqual(out.returncode, 1, out.stderr)
        self.assertIn("missing", out.stderr)

    def test_in_the_background(self):
        out = self.start("smallest", "--cap-hours", "1")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("started in the background", out.stdout)
        logs = glob.glob(os.path.join(self.out, "gpu-run-smallest-*.log"))
        self.assertEqual(len(logs), 1)
        for _ in range(60):
            with open(logs[0], encoding="utf-8") as f:
                text = f.read()
            if "GPU RUN DONE" in text:
                break
            time.sleep(0.5)
        self.assertIn("GPU RUN DONE: 1 proof(s)", text)
        self.assertIn("time cap 1 hours", text)


if __name__ == "__main__":
    unittest.main()
