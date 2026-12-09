#!/usr/bin/env python3
"""Tests of the scripts of milestone M5, on any machine: no GPU, no proof, no network.

Run from anywhere: python3 -I tests/m5/test_scripts.py

- every script under scripts/ is bash that parses (`bash -n`);
- the decisions of scripts/m5-gpu-setup.sh, fed made-up nvidia-smi output;
- scripts/m5-guard.sh stops a command for time and for memory, and passes an exit code on;
- scripts/m5-gpu-run.sh, with stand-ins for the proving command, the verifier and nvidia-smi: the
  order of the proofs, the second try with a GPU server started beforehand, a failed proof, a refused
  proof, the commitment the verifier is given, the time cap, the samples, the run in the background;
- tests/m5/change.py on a made-up file in the form of a proof file: each copy differs from it where it
  says, and nowhere else;
- scripts/m5-gpu-verify.sh, with a stand-in for the verifier: it passes only if every changed copy is
  refused for the expected reason;
- since milestone M9: the options of scripts/m5-gpu-run.sh for a configuration (--label, --env, --cpus,
  --skip-smallest), its columns of the container and its lines RUN, AFFINITY and SERVER-ENV, on made-up
  /proc, /sys and cgroup files; and scripts/m9-gpu-runs.sh with a stand-in for scripts/m5-gpu-run.sh: the
  configurations, the choice of the full request's, and its stop rules;
- since milestone M11: scripts/verify-release.sh on made-up files that are no proofs: a file that is not the
  release's, a missing file, a release without the file. That it verifies the two real proofs is in
  research/runs/M11-exit-test.md, because the proofs are not tracked.
- since 3 Dec 2026: scripts/m12-gpu-all.sh in a made-up bundle, with stand-ins on PATH for nvidia-smi, apt-get,
  cargo and df and in each checkout for its set-up, its proving script, its native command and the serving
  scripts: the runs it makes with --gpt2-only and without, and the gate of the control.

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
GPU_VERIFY = os.path.join(ROOT, "scripts", "m5-gpu-verify.sh")
M9 = os.path.join(ROOT, "scripts", "m9-gpu-runs.sh")
CHANGE = os.path.join(ROOT, "tests", "m5", "change.py")
REQUEST_16 = os.path.join(ROOT, "tests", "requests", "gpt2-16x16.txt")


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
        # Random bytes, which the memory compressor of macOS cannot shrink: with 1,200 MiB of one byte
        # repeated, the resident size stayed below 1 GiB on the development machine on 29 Nov 2026 and
        # the guard rightly let the command run (research/runs/M13-exit-test.md, "Incidents").
        hog = "import os, time; x = os.urandom(1200 << 20); time.sleep(20)"
        out = run([GUARD, "30", "1", "python3", "-I", "-c", hog])
        self.assertEqual(out.returncode, 125, out.stderr)
        self.assertIn("stopped for memory", out.stderr)

    def test_a_child_of_the_command_counts_and_is_stopped_too(self):
        # As with /usr/bin/time in front: the memory is the child's.
        hog = "import os, time; x = os.urandom(1200 << 20); time.sleep(20); print('not stopped')"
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
        self.assertEqual([line.split(" ", 1)[0] for line in tail[-7:-1]],
                         ["RUN", "SAMPLES", "RESULT", "RUN", "SAMPLES", "RESULT"])
        # The count and the quota are this machine's own: 0 and none where there is no /proc (macOS).
        self.assertRegex(tail[-7], r"^RUN proof=smallest label=- cpus=all cpu_list=all "
                                   r"cpus_allowed=\d+ cpu_quota=(none|max|\d+\.\d\d)$")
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

        self.assertIn("--commitment " + recorded("tests/fixtures/synth-c.greedy.txt"), first)
        self.assertIn("--commitment " + recorded("tests/expected/gpt2-int.digests.txt"), second)

    def test_the_samples_of_the_cpus(self):
        # A made-up /proc. Once the proving command has started, the stand-in for nvidia-smi, which the
        # sampler calls at each sample before it reads the counters, moves them by one step more than at the
        # sample before. Each step adds 400 ticks to the machine's 4 CPUs, of which 100 idle, and 50 to the
        # command's own user time; so the machine is 75 % busy and the command takes half of one CPU, whatever
        # the number of steps between two samples. The counters move there and nowhere else: a step between
        # the sampler's read of the machine and its read of the command would make that sample's shares wrong,
        # as one did on a run of CI on 8 Dec 2026, when the command moved the counters on its own clock.
        # The stand-in for the proving command ends once the sampler has seen the counters three times, so
        # that at least two samples have shares however slow the machine is (until 9 Dec 2026 it slept
        # 3.5 s, which held two samples only on a machine fast enough); it gives up after 60 s, and the
        # assertions then show the rows.
        proc = os.path.join(self.folder, "proc")
        os.makedirs(proc)
        with open(os.path.join(self.folder, "nvidia-smi"), "w", encoding="ascii") as f:
            f.write("""#!/bin/sh
case "$*" in
  *memory.used*)
    set -- "$M5_PROC"/[0-9]*
    if [ -d "$1" ]; then
      n=$(($(cat "$M5_PROC/calls" 2>/dev/null || echo 0) + 1))
      echo "$n" > "$M5_PROC/calls"
      i=$((n * (n + 1) / 2))
      printf 'cpu  %d 0 %d %d 0 0 0 0 0 0\\ncpu0 0\\ncpu1 0\\ncpu2 0\\ncpu3 0\\n' $((200 * i)) $((100 * i)) $((100 * i)) > "$M5_PROC/stat"
      echo "${1##*/} (stand in) S 1 1 1 0 0 0 0 0 0 0 $((50 * i)) 0 0 0" > "$1/stat"
    fi
    echo "1234, 56" ;;
  *) echo "Stand-in, 24576 MiB, 0.0" ;;
esac
""")
        stand_in = os.path.join(self.folder, "intgpt2-sp1")
        with open(stand_in, encoding="ascii") as f:
            text = f.read()
        # `calls` may be read while the stand-in for nvidia-smi writes it: an empty read counts as 0.
        text = text.replace('sleep "${SECONDS_PER_PROOF:-1}"', """mkdir -p "$M5_PROC/$$"
t=0
while :; do
  c=$(cat "$M5_PROC/calls" 2>/dev/null || true)
  [ "${c:-0}" -lt 3 ] && [ "$t" -lt 600 ] || break
  sleep 0.1
  t=$((t + 1))
done""")
        with open(stand_in, "w", encoding="ascii") as f:
            f.write(text)
        out = self.start("smallest", "--foreground", M5_PROC=proc)
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        (samples,) = glob.glob(os.path.join(self.out, "gpu-smallest-*.samples.csv"))
        with open(samples, encoding="ascii") as f:
            rows = [line.split(",") for line in f.read().splitlines()]
        self.assertEqual(rows[0][5:8], ["cpu_busy_percent", "gpu_server_cpu_percent", "prove_cpu_percent"])
        self.assertTrue(all(len(r) == 13 for r in rows), rows)
        # The first sample has nothing to compare with; every later one that saw the counters move has
        # the made-up shares. No GPU server ran, so its column is empty.
        self.assertEqual(rows[1][5:8], ["", "", ""])
        moved = [r for r in rows[2:] if r[5] != ""]
        self.assertTrue(moved, rows)
        for r in moved:
            self.assertEqual((r[5], r[6], r[7]), ("75.0", "", "50.0"), rows)
        self.assertIn(f"CPU proof=smallest samples={len(moved)} mean_cpu_busy_percent=75.0 "
                      f"mean_gpu_server_cpu_percent=0.0 mean_prove_cpu_percent=50.0", out.stdout)

    def test_without_proc_there_are_no_cpu_samples(self):
        out = self.start("smallest", "--foreground", M5_PROC=os.path.join(self.folder, "none"))
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        (samples,) = glob.glob(os.path.join(self.out, "gpu-smallest-*.samples.csv"))
        with open(samples, encoding="ascii") as f:
            rows = [line.split(",") for line in f.read().splitlines()]
        self.assertTrue(all(r[5:8] == ["", "", ""] and r[9:] == ["", "", "", ""] for r in rows[1:]), rows)
        self.assertNotIn("CPU proof=", out.stdout)
        self.assertNotIn("CONTAINER proof=", out.stdout)

    # ---- since milestone M9 ----

    def stand_in_prints(self, text):
        """Makes the stand-in for the proving command print `text` (shell, single-quoted lines) first."""
        stand_in = os.path.join(self.folder, "intgpt2-sp1")
        with open(stand_in, encoding="ascii") as f:
            old = f.read()
        with open(stand_in, "w", encoding="ascii") as f:
            f.write(old.replace('[ "$1" = prove ] || exit 9\n', '[ "$1" = prove ] || exit 9\n' + text))

    def test_settings_reach_the_command_and_are_printed(self):
        self.stand_in_prints('echo "ENVIRONMENT A_B=$A_B RUST_LOG=$RUST_LOG" >> "$STAND_IN/env.txt"\n')
        out = self.start("16x16", "--foreground", "--label", "R4", "--env", "A_B=1",
                         "--env", "RUST_LOG=info,sp1_hypercube::prover::permits=debug")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        with open(os.path.join(self.folder, "env.txt"), encoding="ascii") as f:
            self.assertEqual(f.read().splitlines(), ["ENVIRONMENT A_B=1 RUST_LOG=info,sp1_hypercube::prover::permits=debug"] * 2)
        runs = [x for x in out.stdout.splitlines() if x.startswith("RUN ")]
        self.assertEqual(len(runs), 4)                              # before each proof, and at the end
        for line in runs:
            self.assertTrue(line.endswith(" env=A_B=1 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug"), line)
            self.assertIn(" label=R4 cpus=all ", line)
        self.assertIn("configuration R4: CPUs all (all)", out.stdout)
        # The script's own environment does not get them.
        self.assertNotIn("A_B", os.environ)

    def made_up_cpus(self, allowed, cores):
        """A made-up /proc/self/status that allows `allowed`, and a made-up sysfs in which CPU i is on core
        cores[i] of package 0; each call in a folder of its own."""
        here = tempfile.mkdtemp(dir=self.folder)
        proc, sysfs = os.path.join(here, "proc"), os.path.join(here, "sys")
        os.makedirs(os.path.join(proc, "self"))
        with open(os.path.join(proc, "self", "status"), "w", encoding="ascii") as f:
            f.write(f"Name:\tmade up\nCpus_allowed_list:\t{allowed}\n")
        for cpu, core in enumerate(cores):
            topology = os.path.join(sysfs, "devices", "system", "cpu", f"cpu{cpu}", "topology")
            os.makedirs(topology)
            for name, value in [("physical_package_id", 0), ("core_id", core)]:
                with open(os.path.join(topology, name), "w", encoding="ascii") as f:
                    f.write(f"{value}\n")
        taskset = os.path.join(self.folder, "taskset")
        with open(taskset, "w", encoding="ascii") as f:
            f.write('#!/bin/sh\necho "$1 $2" >> "$STAND_IN/taskset.txt"\nshift 2\nexec "$@"\n')
        os.chmod(taskset, 0o755)
        return {"M5_PROC": proc, "M5_SYS": sysfs, "M5_TASKSET": taskset}

    def test_a_limit_on_the_cpus_takes_one_cpu_of_each_core_first(self):
        # Eight CPUs on four cores, the two CPUs of a core numbered four apart, as Linux numbers them.
        env = self.made_up_cpus("0-7", [0, 1, 2, 3, 0, 1, 2, 3])
        for n, chosen in [(4, "0,1,2,3"), (6, "0,1,2,3,4,5"), (2, "0,1"), (8, "0,1,2,3,4,5,6,7")]:
            if os.path.exists(os.path.join(self.folder, "taskset.txt")):
                os.remove(os.path.join(self.folder, "taskset.txt"))
            out = self.start("smallest", "--foreground", "--cpus", str(n), **env)
            self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
            with open(os.path.join(self.folder, "taskset.txt"), encoding="ascii") as f:
                self.assertEqual(f.read().splitlines(), [f"-c {chosen}"])
            self.assertIn(f"RUN proof=smallest label=- cpus={n} cpu_list={chosen} cpus_allowed=8 ", out.stdout)
        # Two CPUs on each core, numbered side by side; and only some of them allowed.
        env = self.made_up_cpus("2-5,8", [0, 0, 1, 1, 2, 2, 3, 3, 4, 4])
        out = self.start("smallest", "--foreground", "--cpus", "3", **env)
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("cpus=3 cpu_list=2,4,8 cpus_allowed=5 ", out.stdout)
        out = self.start("smallest", "--foreground", "--cpus", "6", **env)
        self.assertEqual(out.returncode, 2, out.stdout + out.stderr)
        self.assertIn("6 asked for, this script may run on 5", out.stderr)

    def test_without_the_list_of_cpus_no_limit_is_set(self):
        out = self.start("smallest", "--foreground", "--cpus", "4", M5_PROC=os.path.join(self.folder, "none"))
        self.assertEqual(out.returncode, 2, out.stdout + out.stderr)
        self.assertIn("cannot read the CPUs", out.stderr)
        self.assertFalse(os.path.exists(os.path.join(self.folder, "calls.txt")))

    def test_the_samples_of_the_container(self):
        # A made-up cgroup: the stand-in for the proving command adds, every tenth of a second, 150,000
        # microseconds of CPU time, one period and, every second step, a throttled one of 2,000 microseconds;
        # so the container uses about 1.5 CPUs. The quota is 2 CPUs.
        cgroup = os.path.join(self.folder, "cgroup")
        os.makedirs(cgroup)
        with open(os.path.join(cgroup, "cpu.max"), "w", encoding="ascii") as f:
            f.write("200000 100000\n")
        stand_in = os.path.join(self.folder, "intgpt2-sp1")
        with open(stand_in, encoding="ascii") as f:
            text = f.read()
        text = text.replace('sleep "${SECONDS_PER_PROOF:-1}"', """i=0
while [ "$i" -lt 30 ]; do
  printf 'usage_usec %d\\nuser_usec 0\\nsystem_usec 0\\nnr_periods %d\\nnr_throttled %d\\nthrottled_usec %d\\n' \\
    $((150000 * i)) "$i" $((i / 2)) $((2000 * (i / 2))) > "$M5_CGROUP/cpu.stat.new"
  mv "$M5_CGROUP/cpu.stat.new" "$M5_CGROUP/cpu.stat"
  i=$((i + 1))
  sleep 0.1
done""")
        with open(stand_in, "w", encoding="ascii") as f:
            f.write(text)
        out = self.start("smallest", "--foreground", M5_CGROUP=cgroup)
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("cpu_quota=2.00", out.stdout)
        (samples,) = glob.glob(os.path.join(self.out, "gpu-smallest-*.samples.csv"))
        with open(samples, encoding="ascii") as f:
            rows = [line.split(",") for line in f.read().splitlines()]
        self.assertEqual(rows[0][8:], ["time_unix", "container_cpus", "periods", "throttled_periods", "throttled_s"])
        moved = [r for r in rows[2:] if r[10] not in ("", "0")]
        self.assertTrue(moved, rows)
        for r in moved:
            self.assertAlmostEqual(float(r[9]), 1.5, delta=0.5, msg=rows)
            self.assertLessEqual(int(r[11]), int(r[10]), rows)
        times = [float(r[8]) for r in rows[1:]]
        self.assertEqual(times, sorted(times))
        self.assertRegex(out.stdout, r"CONTAINER proof=smallest samples=\d+ mean_cpus=\d+\.\d\d periods=\d+ "
                                     r"throttled_periods=\d+ throttled_s=\d+\.\d{3}")

    def test_lines_at_level_debug_stay_in_the_file(self):
        self.stand_in_prints("printf '\\033[2m2026-11-25T01:02:03.456789Z\\033[0m \\033[34mDEBUG\\033[0m a: permit acquired for 1.2s\\n'\n"
                             "printf '2026-11-25T01:02:04.000001Z  INFO sp1_gpu_server::server: Proving with mode: Compressed\\n'\n"
                             "printf '2026-11-25T01:02:05.000001Z DEBUG b: Proving shard\\n'\n")
        out = self.start("smallest", "--foreground")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("INFO sp1_gpu_server::server: Proving with mode: Compressed", out.stdout)
        self.assertNotIn("DEBUG", out.stdout)
        self.assertIn("(2 lines at level debug left out here; they are in ", out.stdout)
        (text,) = glob.glob(os.path.join(self.out, "gpu-smallest-*.prove.txt"))
        with open(text, encoding="utf-8") as f:
            self.assertEqual(f.read().count("DEBUG"), 2)

    def test_the_smallest_proof_may_be_left_out(self):
        out = self.start("16x16", "--foreground", "--skip-smallest")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual(len(self.calls()), 1)
        self.assertIn("16x16.txt", self.calls()[0])
        self.assertIn("GPU RUN DONE: 1 proof(s)", out.stdout)
        out = self.start("smallest", "--foreground", "--skip-smallest")
        self.assertEqual(out.returncode, 2, out.stdout + out.stderr)

    def test_the_server_s_cpus_and_settings_are_read_from_its_status(self):
        # A made-up GPU server of process number 4242 with a child 4243, which a stand-in for pgrep names,
        # with a made-up status and environment in a made-up /proc; only the variables given with --env
        # may be printed.
        proc = os.path.join(self.folder, "proc")
        for pid, comm, cpus in [("4242", "sp1-gpu-server", "0-3"), ("4243", "executor", "0-3")]:
            os.makedirs(os.path.join(proc, pid))
            with open(os.path.join(proc, pid, "status"), "w", encoding="ascii") as f:
                f.write(f"Cpus_allowed_list:\t{cpus}\n")
            with open(os.path.join(proc, pid, "comm"), "w", encoding="ascii") as f:
                f.write(comm + "\n")
        with open(os.path.join(proc, "4242", "environ"), "wb") as f:
            f.write(b"SECRET=no\0A_B=7\0OTHER=x\0")
        pgrep = os.path.join(self.folder, "pgrep")
        with open(pgrep, "w", encoding="ascii") as f:
            f.write('#!/bin/sh\ncase "$1 $2" in "-x sp1-gpu-server") echo 4242 ;; "-P 4242") echo 4243 ;; *) exit 1 ;; esac\n')
        os.chmod(pgrep, 0o755)
        self.stand_in_prints('mkdir -p "$M5_PROC/$$"\nprintf "Cpus_allowed_list:\\t0-3\\n" > "$M5_PROC/$$/status"\nsleep 2\n')
        out = self.start("smallest", "--foreground", "--env", "A_B=7", M5_PROC=proc, M5_PGREP=pgrep)
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("AFFINITY proof=smallest prove=0-3 gpu_server=0-3", out.stdout)
        self.assertIn("AFFINITY proof=smallest gpu_server_children: executor=0-3", out.stdout)
        self.assertIn("SERVER-ENV proof=smallest A_B=7", out.stdout)
        self.assertNotIn("SECRET", out.stdout)
        self.assertNotIn("OTHER", out.stdout)

    def test_the_time_cap(self):
        before = time.monotonic()
        out = self.start("smallest", "--foreground", SECONDS_PER_PROOF="60", M5_CAP_SECONDS="2")
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("CAP: 2 s are over", out.stdout)
        self.assertEqual(len(self.calls()), 1)
        self.assertLess(time.monotonic() - before, 30)

    def test_arguments(self):
        for args in [("32x32",), ("--cap-hours", "x"), ("--cap-hours", "0"), ("--other",),
                     ("--label", "a b"), ("--label", ""), ("--cpus", "0"), ("--cpus", "x"), ("--env", "lower=1"),
                     ("--env", "A_B"), ("--env", "A_B=two words"), ("--env", "1A=1")]:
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


# A stand-in for scripts/m5-gpu-run.sh for the tests of scripts/m9-gpu-runs.sh. It writes its arguments
# to runs.txt; the proving time of a run is the number after its label in M9T_TIMES ("LABEL=SECONDS ...");
# a label in M9T_REFUSE is refused by the verifier; a label in M9T_FAIL fails as often as it is named there.
M9_RUN_STAND_IN = """#!/bin/bash
echo "$*" >> "$STAND_IN/runs.txt"
request="$1"; label=""
while [ "$#" -gt 0 ]; do [ "$1" = --label ] && label="$2"; shift; done
base="${label%-again}"
calls=$(grep -c -- "--label $base\\(-again\\)\\? " "$STAND_IN/runs.txt" || true)
named=$(echo "${M9T_FAIL:-}" | tr ' ' '\\n' | grep -cx -- "$base" || true)
if [ "$calls" -le "$named" ]; then
  echo "FAILED: the proof of the request $request could not be made"; exit 1
fi
case " ${M9T_REFUSE:-} " in *" $label "*) echo "REFUSED proof: a stand-in"; exit 1 ;; esac
t=$(echo " ${M9T_TIMES:-} " | tr ' ' '\\n' | sed -n "s/^$base=//p")
n="${request%x*}"
echo "RUN proof=$request label=$label"
echo "RESULT prove prover=cuda kind=compressed mode=checked prompt=$n reply=$n prove_s=${t:-900.000} vkey=0x00"
echo "GPU RUN DONE: 1 proof(s) made and verified, 5 s"
"""
# A stand-in for the witness command: writes three made-up values and says so in the form of `intgpt2 witness`.
WITNESS_STAND_IN = """#!/bin/sh
while [ "$#" -gt 0 ]; do [ "$1" = --out ] && out="$2"; shift; done
printf 'abc' > "$out"
echo "hints values 3 bytes 3 sha256 ${M9T_SHA:-0}"
"""
ABC_SHA256 = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"


class M9Runs(unittest.TestCase):
    """scripts/m9-gpu-runs.sh with a stand-in for scripts/m5-gpu-run.sh: the configurations, their order and
    options, the choice of the configuration of the full request, and the stop rules."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.folder = self.tmp.name
        for name, text in [("run", M9_RUN_STAND_IN), ("witness", WITNESS_STAND_IN)]:
            path = os.path.join(self.folder, name)
            with open(path, "w", encoding="ascii") as f:
                f.write(text)
            os.chmod(path, 0o755)
        self.record = os.path.join(self.folder, "record.md")
        with open(self.record, "w", encoding="ascii") as f:
            f.write(f"made up for a test\nhints values 3 bytes 3 sha256 {ABC_SHA256}\n")

    def start(self, *args, **env):
        everything = dict(os.environ)
        everything.update({"STAND_IN": self.folder, "M9_RUN": os.path.join(self.folder, "run"),
                           "M9_OUT": os.path.join(self.folder, "out"), "M9_ALL_CPUS": "42",
                           "M9_WITNESS": os.path.join(self.folder, "witness"), "M9_RECORD": self.record,
                           "M9_WEIGHTS": os.path.join(self.folder, "run"), "M9T_SHA": ABC_SHA256})
        everything.update(env)
        return run([M9, "--machine", "1", "--foreground", *args], env=everything)

    def runs(self):
        with open(os.path.join(self.folder, "runs.txt"), encoding="ascii") as f:
            return f.read().splitlines()

    def test_the_configurations_in_order(self):
        out = self.start("--no-full", M9T_TIMES="m1-R1=900 m1-R2=950 m1-R3=1200 m1-R4=800 m1-R5=790")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        runs = self.runs()
        self.assertEqual(len(runs), 5, runs)
        debug = " --env RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,"
        for line, label in zip(runs, ["R1", "R2", "R3", "R4", "R5"]):
            self.assertTrue(line.startswith(f"16x16 --foreground --log --cap-hours 1 --label m1-{label}{debug}"), line)
        self.assertNotIn("--skip-smallest", runs[0])
        self.assertTrue(runs[1].endswith(" --skip-smallest --cpus 21"), runs[1])
        self.assertTrue(runs[2].endswith(" --skip-smallest --cpus 10"), runs[2])
        self.assertTrue(runs[3].endswith(" --skip-smallest --env SP1_WORKER_VERIFY_INTERMEDIATES=false "
                                         "--env SP1_WORKER_USE_FIXED_PK=true"), runs[3])
        # R5 is the fastest of R1 to R4, here R4, with eight core workers.
        self.assertTrue(runs[4].endswith(" --skip-smallest --env SP1_WORKER_VERIFY_INTERMEDIATES=false "
                                         "--env SP1_WORKER_USE_FIXED_PK=true --env SP1_WORKER_NUM_CORE_WORKERS=8"), runs[4])
        self.assertIn("every CPU of the container: 42; half: 21; a quarter, at least 8: 10", out.stdout)
        self.assertTrue(out.stdout.rstrip().splitlines()[-1].startswith("M9 RUNS DONE: 5 run(s) of 16 + 16 tokens ("))

    def test_the_full_request_takes_a_configuration_at_least_5_percent_faster(self):
        out = self.start(M9T_TIMES="m1-R1=900 m1-R2=950 m1-R3=1200 m1-R4=860 m1-R5=850 m1-full=4000")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        runs = self.runs()
        self.assertEqual(len(runs), 6, runs)
        self.assertTrue(runs[5].startswith("512x512 --foreground --log --cap-hours 2 --label m1-full "), runs[5])
        # 850 s is at most 0.95 times 900 s: R5's configuration.
        self.assertTrue(runs[5].endswith(" --skip-smallest --env SP1_WORKER_VERIFY_INTERMEDIATES=false "
                                         "--env SP1_WORKER_USE_FIXED_PK=true --env SP1_WORKER_NUM_CORE_WORKERS=8"), runs[5])
        self.assertIn("IDENTICAL: the hints of 512 + 512 tokens made here", out.stdout)
        self.assertIn("the full request is proved with the configuration of m1-R5", out.stdout)
        self.assertTrue(out.stdout.rstrip().splitlines()[-1].startswith("M9 RUNS DONE: 5 run(s) of 16 + 16 tokens and the full request"))

    def test_the_full_request_takes_r1_otherwise(self):
        out = self.start(M9T_TIMES="m1-R1=900 m1-R2=950 m1-R3=1200 m1-R4=860 m1-R5=856")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        runs = self.runs()
        self.assertTrue(runs[5].endswith(" --label m1-full --env RUST_LOG=info,sp1_hypercube::prover::permits=debug,"
                                         "sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,"
                                         "sp1_prover::worker=debug --skip-smallest"), runs[5])
        self.assertIn("the full request is proved with the configuration of m1-R1", out.stdout)

    def test_a_refused_configuration_is_dropped(self):
        out = self.start("--no-full", M9T_TIMES="m1-R1=900 m1-R2=870 m1-R3=1200 m1-R4=800", M9T_REFUSE="m1-R4")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("run m1-R4: the verifier refused a proof; this configuration is dropped", out.stdout)
        # R5 starts from the fastest that was not refused, R2.
        self.assertTrue(self.runs()[4].endswith(" --skip-smallest --cpus 21 --env SP1_WORKER_NUM_CORE_WORKERS=8"))

    def test_a_failed_run_is_made_once_more(self):
        out = self.start("--no-full", M9T_FAIL="m1-R2")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        labels = [line.split(" --label ")[1].split()[0] for line in self.runs()]
        self.assertEqual(labels, ["m1-R1", "m1-R2", "m1-R2-again", "m1-R3", "m1-R4", "m1-R5"])

    def test_two_failures_end_the_runs(self):
        out = self.start("--no-full", M9T_FAIL="m1-R2 m1-R2")
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertEqual(len(self.runs()), 3)
        self.assertIn("M9 RUNS STOPPED: run m1-R2 failed twice", out.stdout.rstrip().splitlines()[-1])

    def test_too_little_time_left(self):
        out = self.start("--no-full", M9_CAP_SECONDS="600")
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("M9 RUNS STOPPED: ", out.stdout)
        self.assertFalse(os.path.exists(os.path.join(self.folder, "runs.txt")))
        # Enough for the runs of 16 + 16 tokens, not for the full request.
        out = self.start(M9_CAP_SECONDS="3000", M9T_TIMES="m1-R1=900")
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("too little time left for the full request", out.stdout)
        self.assertFalse(any(line.startswith("512x512") for line in self.runs()))

    def test_the_time_left_holds_at_least_45_minutes(self):
        # 1.5 times the larger of 30 minutes and the slowest run: 2,700 s before the first run, when no run has a time;
        # after a fast first run the floor is the same, since the slowest only grows from 30 minutes (not tried here).
        out = self.start("--no-full", M9_CAP_SECONDS="2650")
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("less than 1.5 times 1800 s for run m1-R1", out.stdout)
        out = self.start("--only", "R1", M9_CAP_SECONDS="2750")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)

    def test_r1_alone(self):
        out = self.start("--only", "R1")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual(len(self.runs()), 1)
        self.assertNotIn("hints of 512 + 512", out.stdout)

    def test_the_hints_must_be_those_of_the_record(self):
        out = self.start(M9T_SHA="1" * 64)
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("the hints are not those of the record of M7", out.stdout)
        with open(self.record, "a", encoding="ascii") as f:
            f.write("hints values 3 bytes 3 sha256 " + "1" * 64 + "\n")
        out = self.start(M9T_SHA="1" * 64)
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("the file of the hints has another SHA-256", out.stdout)
        self.assertFalse(os.path.exists(os.path.join(self.folder, "runs.txt")))

    def test_arguments(self):
        for args in [(), ("--machine", "x"), ("--machine", "1", "--only", "R2"), ("--machine", "1", "--cap-hours", "0"),
                     ("--machine", "1", "--other")]:
            everything = dict(os.environ, M9_RUN=os.path.join(self.folder, "run"))
            out = run([M9, "--foreground", *args], env=everything)
            self.assertEqual(out.returncode, 2, f"{args}: {out.stdout}{out.stderr}")


def recorded(path):
    """The model commitment of a tracked file of recorded digests."""
    with open(os.path.join(ROOT, path), encoding="ascii") as f:
        return next(line.split()[1] for line in f if line.startswith("commitment "))


def made_up_proof(request):
    """A made-up file in the form of a proof file (crates/verifier/src/lib.rs, `ProofFile`): 4,000 bytes
    that are no proof, then the public values of the request, then the version and the last byte."""
    with open(request, encoding="ascii") as f:
        fields = dict(line.split(" ", 1) for line in f.read().splitlines() if not line.startswith("#"))

    def words(text):
        tokens = [int(x) for x in text.split()]
        return b"".join(n.to_bytes(4, "little") for n in [len(tokens)] + tokens)
    semantics = fields["semantics"].encode()
    # The claim since milestone M12: version 2, mode checked, and after the identifier one request.
    values = (b"\x02\0\0\0" + b"\x01\0\0\0" + bytes.fromhex(fields["commitment"]) +
              len(semantics).to_bytes(4, "little") + semantics + (1).to_bytes(4, "little") +
              words(fields["prompt"]) + words(fields["reply"]) + bytes(range(32)))
    return (bytes(i * 7 % 251 for i in range(4000)) + len(values).to_bytes(8, "little") + values +
            (6).to_bytes(8, "little") + b"v6.1.0" + b"\0")


class Change(unittest.TestCase):
    """The changed copies that the verifier is shown."""

    def check(self, request, proof_bytes, out):
        def read(name, how="rb"):
            with open(os.path.join(out, name), how) as f:
                return f.read()

        def differing(name):
            other = read(name)
            self.assertEqual(len(other), len(proof_bytes), name)
            return [i for i in range(len(other)) if other[i] != proof_bytes[i]]

        with open(request, encoding="ascii") as f:
            before = f.read().splitlines()
        for name, field in [("commitment.txt", "commitment"), ("semantics.txt", "semantics"),
                            ("prompt.txt", "prompt"), ("reply.txt", "reply")]:
            after = read(name, "r").splitlines()
            changed = [(a, b) for a, b in zip(before, after, strict=True) if a != b]
            self.assertEqual(len(changed), 1, name)
            a, b = changed[0][0].split(), changed[0][1].split()
            self.assertEqual((a[0], len(a)), (field, len(b)))
            self.assertEqual(sum(x != y for x, y in zip(a, b)), 1, name)
        # The last token of the reply, in the public values: one place, 32 bytes of digest and 15 of
        # the version before the end of the file; its lowest byte is the only one that changes here.
        places = differing("public-values.proof")
        self.assertEqual(places, [len(proof_bytes) - 15 - 32 - 4])
        reply = next(x for x in before if x.startswith("reply ")).split()
        self.assertEqual(read("public-values.proof")[places[0]], (int(reply[-1]) + 1) % 256)
        self.assertEqual(differing("flipped.proof"), [len(proof_bytes) // 2])
        self.assertEqual(read("half.proof"), proof_bytes[:len(proof_bytes) // 2])
        self.assertEqual(read("short.proof"), proof_bytes[:-1])

    def test_a_proof_a_request_and_a_folder(self):
        with tempfile.TemporaryDirectory() as folder:
            proof = os.path.join(folder, "made-up.proof")
            with open(proof, "wb") as f:
                f.write(made_up_proof(REQUEST_16))
            out = os.path.join(folder, "copies")
            done = run(["python3", "-I", CHANGE, proof, REQUEST_16, out])
            self.assertEqual(done.returncode, 0, done.stderr)
            self.assertIn("prompt token 0 changed from 464 to 465", done.stdout)
            self.assertIn("reply token 15 changed from 553 to 554", done.stdout)
            self.check(REQUEST_16, made_up_proof(REQUEST_16), out)

    def test_the_folder_of_the_exit_test_of_part_a(self):
        with tempfile.TemporaryDirectory() as folder:
            request = os.path.join(folder, "synth-c-4x5.txt")
            with open(request, "w", encoding="ascii") as f:
                f.write("# made up\ncommitment " + "ab" * 32 + "\nsemantics intgpt2-v1\nprompt 1 2 3 4\nreply 5 6 7 8 9\n")
            with open(os.path.join(folder, "synth-c.proof"), "wb") as f:
                f.write(made_up_proof(request))
            done = run(["python3", "-I", CHANGE, folder])
            self.assertEqual(done.returncode, 0, done.stderr)
            self.assertTrue(done.stdout.startswith(f"in {folder}/changed:\n"), done.stdout)
            self.check(request, made_up_proof(request), os.path.join(folder, "changed"))

    def test_a_proof_of_another_request_is_an_error(self):
        with tempfile.TemporaryDirectory() as folder:
            proof = os.path.join(folder, "made-up.proof")
            with open(proof, "wb") as f:
                f.write(made_up_proof(REQUEST_16)[:-1] + b"\x01")
            self.assertNotEqual(run(["python3", "-I", CHANGE, proof, REQUEST_16, folder]).returncode, 0)
            with open(proof, "wb") as f:
                f.write(made_up_proof(REQUEST_16))
            other = os.path.join(ROOT, "tests", "requests", "gpt2-512x512.txt")
            self.assertNotEqual(run(["python3", "-I", CHANGE, proof, other, folder]).returncode, 0)


# A stand-in for intgpt2-verify in front of scripts/m5-gpu-verify.sh: it looks at the names of the files it is
# given and says what the real one should say. `WRONG=name` makes it accept that copy; `REASON` makes it
# give that word for every refusal.
JUDGE = """#!/bin/sh
echo "$*" >> "$STAND_IN/verify.txt"
word=""
mode=checked
while [ "$#" -gt 0 ]; do
  case "$1" in
    --proof) proof="$2" ;;
    --request) request="$2" ;;
    --commitment) commitment="$2" ;;
    --mode) mode="$2" ;;
  esac
  shift
done
named="$(sed -n 's/^commitment //p' "$request")"
case "$(basename "$proof")" in
  public-values.proof) word=public-values ;;
  flipped.proof) word=proof ;;
  flipped-more.proof) word=proof; more=1 ;;
  half.proof|short.proof) word=file ;;
esac
if [ -z "$word" ]; then
  case "$(basename "$request")" in
    commitment.txt) word=claim-commitment ;;
    semantics.txt) word=claim-semantics ;;
    prompt.txt) word=claim-prompt ;;
    reply.txt) word=claim-reply ;;
  esac
fi
[ "$named" = "$commitment" ] || word=request
[ "$mode" = checked ] || word=claim-mode
if [ -n "$word" ] && [ "$word" != "${WRONG:-}" ]; then
  echo "REFUSED ${REASON:-$word}: a stand-in"
  exit 1
fi
echo "VERIFIED"
"""


class GpuVerify(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.folder = self.tmp.name
        self.judge = os.path.join(self.folder, "intgpt2-verify")
        with open(self.judge, "w", encoding="ascii") as f:
            f.write(JUDGE)
        os.chmod(self.judge, os.stat(self.judge).st_mode | stat.S_IXUSR)
        self.proof = os.path.join(self.folder, "gpu-16x16-made-up.proof")
        with open(self.proof, "wb") as f:
            f.write(made_up_proof(REQUEST_16))

    def start(self, *args, **env):
        everything = dict(os.environ)
        everything.update({"STAND_IN": self.folder, "M5_VERIFY": self.judge,
                           "M5_CHANGED": os.path.join(self.folder, "changed")})
        everything.update(env)
        return run([GPU_VERIFY, *args], env=everything)

    def test_every_case_as_expected(self):
        out = self.start(self.proof)
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("VERIFIER cases=11 faults=0", out.stdout)
        self.assertEqual(out.stdout.count(" pass: accepted, exit code 0"), 1)
        self.assertEqual(out.stdout.count(" pass: refused for the expected reason, exit code 1"), 10)
        self.assertTrue(out.stdout.rstrip().endswith("M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED"), out.stdout)
        # What the verifier is given: the commitment of the repository, except in the cases about it.
        with open(os.path.join(self.folder, "verify.txt"), encoding="ascii") as f:
            calls = f.read().splitlines()
        self.assertEqual(len(calls), 12)                           # once in full, then the 11 cases
        commitment = recorded("tests/expected/gpt2-int.digests.txt")
        self.assertEqual(sum("--commitment " + commitment in call for call in calls), 10)
        # Nothing of the proof file itself changed.
        with open(self.proof, "rb") as f:
            self.assertEqual(f.read(), made_up_proof(REQUEST_16))

    def test_a_copy_that_is_accepted_fails_the_script(self):
        for word in ["claim-mode", "claim-commitment", "claim-prompt", "claim-reply", "public-values", "proof", "file"]:
            out = self.start(self.proof, WRONG=word)
            self.assertNotEqual(out.returncode, 0, word)
            # The copy with one bit changed may be refused for one of two reasons, which the script names.
            self.assertIn("FAIL: expected 'REFUSED " + word + ":" + ("|" if word == "proof" else "'"), out.stdout, word)
            self.assertNotIn("REFUSED\n", out.stdout)
            self.assertNotIn("M5 GPU PROOF VERIFIED", out.stdout)

    def test_a_changed_bit_that_breaks_the_encoding_is_a_refusal_as_no_proof_file(self):
        # One bit of the middle byte changed: SP1's verifier rejects the proof, or the file no longer
        # decodes. Both pass; a third reason for that copy does not.
        with open(self.judge, encoding="ascii") as f:
            judge = f.read()
        with open(self.judge, "w", encoding="ascii") as f:
            f.write(judge.replace('echo "REFUSED ${REASON:-$word}: a stand-in"',
                                  'if [ "$word" = proof ] && [ -z "${more:-}" ]; then echo "REFUSED ${FLIPPED}"; exit 1; fi\n'
                                  'if [ "$word" = proof ] && [ -n "${ACCEPT_MORE:-}" ]; then echo "VERIFIED"; exit 0; fi\n'
                                  'if [ "$word" = proof ] && [ -n "${MORE:-}" ]; then echo "REFUSED ${MORE}"; exit 1; fi\n'
                                  '  echo "REFUSED ${REASON:-$word}: a stand-in"'))
        out = self.start(self.proof, FLIPPED="file: not a proof file: the bytes are not the encoding of what they say")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("VERIFIER cases=11 faults=0", out.stdout)
        # Then no changed proof has reached SP1's verifier, and the script makes a further copy, with a bit of
        # a later byte changed, which must decode and be rejected as a proof.
        self.assertIn("a further copy, with one bit of the byte 1 after the middle changed, decodes, and SP1's "
                      "verifier rejects it:\nREFUSED proof: a stand-in", out.stdout)
        with open(os.path.join(self.folder, "changed", "flipped-more.proof"), "rb") as f:
            more = f.read()
        with open(self.proof, "rb") as f:
            whole = f.read()
        self.assertEqual([i for i in range(len(whole)) if whole[i] != more[i]], [len(whole) // 2 + 1])
        # If no further copy decodes, the case fails: a changed proof must reach SP1's verifier.
        out = self.start(self.proof, FLIPPED="file: not a proof file: the bytes are not the encoding of what they say",
                         MORE="file: not a proof file: the bytes are not the encoding of what they say")
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("FAIL: no changed copy of the proof reached SP1's verifier", out.stdout)
        self.assertIn("VERIFIER cases=11 faults=1", out.stdout)
        # A further copy refused for another reason leads to the next byte, and so to the same end.
        out = self.start(self.proof, FLIPPED="file: not a proof file: the bytes are not the encoding of what they say",
                         MORE="public-values: a stand-in")
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("FAIL: no changed copy of the proof reached SP1's verifier", out.stdout)
        # A further copy that the verifier accepts: a changed proof accepted, which must fail the script.
        out = self.start(self.proof, FLIPPED="file: not a proof file: the bytes are not the encoding of what they say",
                         ACCEPT_MORE="1")
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("FAIL: a copy of the proof with one bit of the byte 1 after the middle changed was not refused, "
                      "exit code 0", out.stdout)
        self.assertNotIn("no changed copy of the proof reached", out.stdout)
        self.assertIn("VERIFIER cases=11 faults=1", out.stdout)
        self.assertNotIn("M5 GPU PROOF VERIFIED", out.stdout)
        out = self.start(self.proof, FLIPPED="file: not a proof file: io error: unexpected end of file")
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("VERIFIER cases=11 faults=1", out.stdout)

    def test_a_refusal_for_another_reason_fails_the_script(self):
        out = self.start(self.proof, REASON="file")
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("VERIFIER cases=11 faults=8", out.stdout)        # two of the ten are refused for `file`
        self.assertNotIn("M5 GPU PROOF VERIFIED", out.stdout)

    def test_a_proof_that_is_refused_fails_the_script(self):
        with open(self.judge, "w", encoding="ascii") as f:
            f.write("#!/bin/sh\necho 'REFUSED proof: a stand-in'\nexit 1\n")
        out = self.start(self.proof)
        self.assertNotEqual(out.returncode, 0)
        self.assertIn("REFUSED proof: a stand-in", out.stdout)
        self.assertNotIn("\nexit code 0", out.stdout)
        self.assertNotIn("CASE", out.stdout)                       # it stops there

    def test_arguments(self):
        for args in [(), (os.path.join(self.folder, "missing.proof"),), (self.proof, "missing.txt"),
                     (self.proof, REQUEST_16, "more")]:
            out = self.start(*args)
            self.assertEqual(out.returncode, 2, f"{args}: {out.stdout}{out.stderr}")


# ---------------------------------------------------------------------------------------------
# Milestone M10: the option that names the model, and the driver of its runs
# ---------------------------------------------------------------------------------------------

M10 = os.path.join(ROOT, "scripts", "m10-gpu-runs.sh")
REQUEST_GEMMA3_16 = os.path.join(ROOT, "tests", "requests", "gemma3-16x16.txt")


class GpuRunOfAModel(GpuRun):
    """scripts/m5-gpu-run.sh --model gemma3: what the name of the model changes, and nothing else."""

    def test_the_smallest_proof_alone(self):
        out = self.start("smallest", "--foreground", "--model", "gemma3")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual(len(self.calls()), 1)
        self.assertIn("tests/fixtures/gemma3-synth-c.bin", self.calls()[0])
        self.assertIn("model gemma3", out.stdout)

    def test_the_verifier_is_given_the_commitment_the_repository_records(self):
        with open(os.path.join(self.folder, "intgpt2-verify"), "w", encoding="ascii") as f:
            f.write('#!/bin/sh\necho "$*" >> "$STAND_IN/verify.txt"\necho VERIFIED\n')
        out = self.start("--foreground", "--model", "gemma3")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        with open(os.path.join(self.folder, "verify.txt"), encoding="ascii") as f:
            first, second = f.read().splitlines()
        self.assertIn("--commitment " + recorded("tests/fixtures/gemma3-synth-c.greedy.txt"), first)
        self.assertIn("--commitment " + recorded("tests/expected/gemma3-int.digests.txt"), second)
        # The verifier is told the identifier of the model's specification; for the integer GPT-2 it
        # is told none, as before.
        for call in (first, second):
            self.assertTrue(call.endswith(" --semantics intgemma3-v1"), call)

    def test_without_the_option_nothing_names_another_model(self):
        with open(os.path.join(self.folder, "intgpt2-verify"), "w", encoding="ascii") as f:
            f.write('#!/bin/sh\necho "$*" >> "$STAND_IN/verify.txt"\necho VERIFIED\n')
        out = self.start("--foreground")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        with open(os.path.join(self.folder, "verify.txt"), encoding="ascii") as f:
            calls = f.read()
        self.assertNotIn("--semantics", calls)
        self.assertNotIn("gemma3", "\n".join(self.calls()) + out.stdout)

    def test_the_defaults_of_the_model(self):
        # Without the variables of the tests, the weights file and the verifier are the model's: the
        # script stops at the first that is missing, and names it.
        everything = dict(os.environ, M5_OUT=self.out, M5_SP1=os.path.join(self.folder, "intgpt2-sp1"))
        for model, verifier in [("gemma3", "crates/verifier-gemma3"), ("gpt2", "crates/verifier/")]:
            out = run([RUN, "--foreground", "--model", model], env=dict(
                everything, M5_WEIGHTS=os.path.join(self.folder, "missing")))
            text = out.stdout + out.stderr
            if "missing: " + verifier not in text:      # the verifier is built here: then the weights
                self.assertIn("missing: " + os.path.join(self.folder, "missing"), text)
        out = self.start("--foreground", "--model", "llama")
        self.assertEqual(out.returncode, 2)


class GpuVerifyOfAModel(GpuVerify):
    """scripts/m5-gpu-verify.sh --model gemma3 on a made-up proof of the tracked request."""

    def setUp(self):
        super().setUp()
        self.proof = os.path.join(self.folder, "gpu-16x16-made-up-gemma3.proof")
        with open(self.proof, "wb") as f:
            f.write(made_up_proof(REQUEST_GEMMA3_16))

    def start(self, *args, **env):
        return super().start("--model", "gemma3", *args, **env)

    def test_every_case_as_expected(self):
        out = self.start(self.proof)
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertIn("VERIFIER cases=11 faults=0", out.stdout)
        self.assertTrue(out.stdout.rstrip().endswith("M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED"), out.stdout)
        with open(os.path.join(self.folder, "verify.txt"), encoding="ascii") as f:
            calls = f.read().splitlines()
        self.assertEqual(len(calls), 12)
        commitment = recorded("tests/expected/gemma3-int.digests.txt")
        self.assertEqual(sum("--commitment " + commitment in call for call in calls), 10)
        # Every call names the identifier of SPEC-0004, but the one about another identifier.
        self.assertEqual(sum("--semantics intgemma3-v1" in call for call in calls), 11)
        self.assertEqual(sum("--semantics intgpt2-v2" in call for call in calls), 1)
        self.assertEqual(sum("tests/requests/gemma3-16x16.txt" in call for call in calls), 7)

    def test_arguments(self):
        for args in [(), (os.path.join(self.folder, "missing.proof"),), (self.proof, "missing.txt"),
                     (self.proof, REQUEST_GEMMA3_16, "more")]:
            out = self.start(*args)
            self.assertEqual(out.returncode, 2, f"{args}: {out.stdout}{out.stderr}")
        out = GpuVerify.start(self, "--model", "llama", self.proof)
        self.assertEqual(out.returncode, 2)


class M10Runs(unittest.TestCase):
    """scripts/m10-gpu-runs.sh with the stand-ins of the tests of scripts/m9-gpu-runs.sh: the two runs, their
    options, the hints of the full request, and the stop rules."""

    LINE = f"hints values 3 bytes 3 sha256 {ABC_SHA256}"

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.folder = self.tmp.name
        for name, text in [("run", M9_RUN_STAND_IN), ("witness", WITNESS_STAND_IN)]:
            path = os.path.join(self.folder, name)
            with open(path, "w", encoding="ascii") as f:
                f.write(text)
            os.chmod(path, 0o755)
        requests = os.path.join(self.folder, "out", "requests")
        os.makedirs(requests)
        with open(os.path.join(requests, "512x512.txt"), "w", encoding="ascii") as f:
            f.write("made up for a test\n")
        with open(os.path.join(requests, "512x512.hints.line"), "w", encoding="ascii") as f:
            f.write(self.LINE + "\n")

    def start(self, *args, **env):
        everything = dict(os.environ)
        everything.update({"STAND_IN": self.folder, "M10_RUN": os.path.join(self.folder, "run"),
                           "M10_OUT": os.path.join(self.folder, "out"),
                           "M10_WITNESS": os.path.join(self.folder, "witness"),
                           "M10_WEIGHTS": os.path.join(self.folder, "run"), "M9T_SHA": ABC_SHA256})
        everything.update(env)
        return run([M10, "--foreground", *args], env=everything)

    def runs(self):
        with open(os.path.join(self.folder, "runs.txt"), encoding="ascii") as f:
            return f.read().splitlines()

    def test_both_requests_with_the_configuration_of_r5(self):
        out = self.start(M9T_TIMES="m10-16x16=900 m10-full=3700")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        short, full = self.runs()
        settings = (" --env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true"
                    " --env SP1_WORKER_NUM_CORE_WORKERS=8")
        self.assertTrue(short.startswith("16x16 --model gemma3 --foreground --log --cap-hours 1 --label m10-16x16 "
                                         "--env RUST_LOG=info,sp1_hypercube::prover::permits=debug,"), short)
        self.assertTrue(short.endswith(settings), short)
        self.assertTrue(full.startswith("512x512 --model gemma3 --foreground --log --cap-hours 4 --label m10-full "), full)
        self.assertTrue(full.endswith(settings + " --skip-smallest"), full)
        self.assertIn("IDENTICAL: the hints of 512 + 512 tokens made here are those of the bundle's line", out.stdout)
        self.assertIn("the full request: 3680 s projected (900 s times 4.089)", out.stdout)
        last = out.stdout.rstrip().splitlines()[-1]
        self.assertTrue(last.startswith("M10 RUNS DONE: 16 + 16 tokens in 900 s and 512 + 512 tokens in 3700 s"), last)

    def test_the_short_request_alone(self):
        out = self.start("--only-short")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual(len(self.runs()), 1)
        self.assertTrue(out.stdout.rstrip().splitlines()[-1].startswith("M10 RUNS DONE: 16 + 16 tokens in "))

    def test_a_failed_run_is_made_once_more_and_two_failures_end_the_runs(self):
        out = self.start(M9T_FAIL="m10-16x16")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual([line.split(" --label ")[1].split()[0] for line in self.runs()],
                         ["m10-16x16", "m10-16x16-again", "m10-full"])
        os.remove(os.path.join(self.folder, "runs.txt"))
        out = self.start(M9T_FAIL="m10-16x16 m10-16x16")
        self.assertNotEqual(out.returncode, 0)
        self.assertEqual(len(self.runs()), 2)
        self.assertTrue(out.stdout.rstrip().splitlines()[-1].startswith("M10 RUNS STOPPED: run m10-16x16 failed twice"))

    def test_a_refused_proof_ends_the_runs(self):
        out = self.start(M9T_REFUSE="m10-16x16")
        self.assertNotEqual(out.returncode, 0)
        self.assertEqual(len(self.runs()), 1)
        self.assertIn("M10 RUNS STOPPED: the verifier refused the proof of run m10-16x16", out.stdout)

    def test_the_hints_must_be_those_of_the_bundle(self):
        out = self.start(M9T_SHA="0" * 64)
        self.assertNotEqual(out.returncode, 0)
        self.assertEqual(len(self.runs()), 1)                      # nothing is proved with other hints
        self.assertIn("M10 RUNS STOPPED: the hints are not those the laptop made", out.stdout)
        os.remove(os.path.join(self.folder, "out", "requests", "512x512.hints.line"))
        out = self.start()
        self.assertIn("M10 RUNS STOPPED: the bundle has no requests/512x512.hints.line", out.stdout)

    def test_too_little_time_left_for_the_full_request(self):
        out = self.start(M10_CAP_SECONDS="3000", M9T_TIMES="m10-16x16=900")
        self.assertNotEqual(out.returncode, 0)
        self.assertEqual(len(self.runs()), 1)
        self.assertRegex(out.stdout.rstrip().splitlines()[-1],
                         r"^M10 RUNS STOPPED: \d+ s left, less than the 5084 s the full request needs")

    def test_arguments(self):
        for args in [("--cap-hours", "0"), ("--cap-hours", "x"), ("--machine", "1"), ("more",)]:
            out = self.start(*args)
            self.assertEqual(out.returncode, 2, f"{args}: {out.stdout}{out.stderr}")


# ---------------------------------------------------------------------------------------------
# Milestone M11: the script that verifies the proofs published with a release
# ---------------------------------------------------------------------------------------------

RELEASE = os.path.join(ROOT, "scripts", "verify-release.sh")
SUMS = os.path.join(ROOT, "release", "v0.1.0", "SHA256SUMS")


class VerifyRelease(unittest.TestCase):
    """What can be tried without the two proofs, which are not tracked: that a file which is not the
    release's stops the script before anything is verified, and that a missing file is asked for. The
    files here are made up and are no proofs."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.folder = os.path.join(self.tmp.name, "proofs")
        self.served = os.path.join(self.tmp.name, "served")
        os.makedirs(self.folder)
        os.makedirs(self.served)
        with open(SUMS, encoding="ascii") as f:
            self.sums = [line.split() for line in f.read().splitlines()]

    def start(self, *args):
        # A folder of this machine stands in for the release page: nothing here uses the network.
        return run([RELEASE, *args], env=dict(os.environ, RELEASE_URL="file://" + self.served))

    def test_the_sums_name_two_proof_files(self):
        self.assertEqual([name for _, name in self.sums], ["gpt2-124m-512x512.proof", "gemma3-270m-512x512.proof"])
        for sha, _ in self.sums:
            self.assertRegex(sha, r"^[0-9a-f]{64}$")
        with open(os.path.join(ROOT, "README.md"), encoding="utf-8") as f:
            readme = f.read()
        for sha, name in self.sums:
            self.assertIn(f"{sha}  {name}", readme)

    def test_a_file_that_is_not_the_release_s_is_not_verified(self):
        for _, name in self.sums:
            with open(os.path.join(self.folder, name), "w", encoding="ascii") as f:
                f.write("made up: not a proof\n")
        out = self.start(self.folder)
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn("MISMATCH: ", out.stderr)
        self.assertNotIn("VERIFIED", out.stdout)
        self.assertNotIn("downloading", out.stdout)

    def test_a_missing_file_is_asked_for_and_held_to_its_sum(self):
        with open(os.path.join(self.served, self.sums[0][1]), "w", encoding="ascii") as f:
            f.write("made up: not a proof\n")
        out = self.start(self.folder)
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertIn(f"downloading {self.sums[0][1]} from the release v0.1.0", out.stdout)
        self.assertIn("MISMATCH: ", out.stderr)
        self.assertNotIn("VERIFIED", out.stdout)

    def test_a_release_without_the_file_stops_the_script(self):
        out = self.start(self.folder)
        self.assertNotEqual(out.returncode, 0)
        self.assertNotIn("VERIFIED", out.stdout)
        self.assertEqual(os.listdir(self.folder), [])

    def test_arguments(self):
        out = self.start(self.folder, "more")
        self.assertEqual(out.returncode, 2, out.stdout + out.stderr)


# ---------------------------------------------------------------------------------------------
# Milestone M12 and after: the script the rented machine runs, with stand-ins
# ---------------------------------------------------------------------------------------------

M12_ALL = os.path.join(ROOT, "scripts", "m12-gpu-all.sh")

# Stand-ins on PATH for the card, the system's packages, the build and the size of /dev/shm.
M12_PATH_STAND_INS = {
    "nvidia-smi": "#!/bin/sh\necho 'Made-up Card, 97000 MiB, 000.00'\n",
    "apt-get": "#!/bin/sh\nexit 0\n",
    "cargo": "#!/bin/sh\necho '    Finished `release` profile [optimized] target(s) in 0.01s'\n",
    "df": "#!/bin/sh\necho 'Filesystem 1024-blocks Used Available Capacity Mounted'\n"
          "echo 'shm 8388608 0 8388608 0% /dev/shm'\n",
}
# Stand-ins in each checkout: its set-up, its proving script, its native command and the serving scripts.
M12_TREE_STAND_INS = {
    "scripts/m5-gpu-setup.sh": "#!/bin/sh\necho 'PROGRAM made up'\necho 'IDENTICAL: made up'\necho 'SET UP. made up'\n",
    # One proof: its time from M12T_TIMES (label=seconds), a failure for a label in M12T_FAIL.
    "scripts/m5-gpu-run.sh": """#!/bin/bash
request="$1"; shift
label=""; model=gpt2; args="$*"
while [ "$#" -gt 0 ]; do
  case "$1" in --label) label="$2"; shift ;; --model) model="$2"; shift ;; esac
  shift
done
echo "$label $model $request $args" >> "$STAND_IN/runs.txt"
case " ${M12T_FAIL:-} " in *" $label "*) echo "FAILED: made up"; exit 1 ;; esac
t=100
for pair in ${M12T_TIMES:-}; do [ "${pair%%=*}" = "$label" ] && t="${pair#*=}"; done
mkdir -p "$M5_OUT"
printf 'made up' > "$M5_OUT/gpu-$request-$label.proof"
echo "RESULT prove prover=cuda prompt=16 reply=16 setup_s=1.0 prove_s=$t sp1_verify_s=0.1 requests=1"
echo "VERIFIED"
echo "GPU RUN DONE: 1 proof(s) made and verified, $t s"
""",
    "target/release/intgpt2": """#!/bin/bash
out=""
while [ "$#" -gt 0 ]; do [ "$1" = --out ] && out="$2"; shift; done
if [ -n "$out" ]; then printf 'made up' > "$out"; echo "hints values made up"; else echo "made up request"; fi
""",
    "scripts/serve-gpt2-gpu.sh": "#!/bin/sh\necho 'serve gpt2' >> \"$STAND_IN/runs.txt\"\necho 'RESULT made up'\n",
    "scripts/serve-gpt2.py": "made up\n",
    "scripts/serve-gemma3-gpu.sh": "#!/bin/sh\necho 'serve gemma3' >> \"$STAND_IN/runs.txt\"\necho 'RESULT made up'\n",
    "scripts/serve-gemma3.py": "made up\n",
}
# The options of the runs after the exit test of M12 (research/runs/M12-full-requests.md).
M12_SHORT_LIST = ("--released-only", "--skip-batch", "--skip-executor", "--skip-new-short")


class M12GpuAll(unittest.TestCase):
    """scripts/m12-gpu-all.sh in a made-up bundle, with stand-ins for the card, the set-up, the proofs and the
    serving runs: which runs it makes, with --gpt2-only and without, and the gate of the control. Nothing here
    is a measurement; the times are made up."""

    def write(self, path, text, mode=0o644):
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="ascii") as f:
            f.write(text)
        os.chmod(path, mode)

    def make(self, models):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.folder = self.tmp.name
        self.bundle = os.path.join(self.folder, "bundle")
        for name, text in M12_PATH_STAND_INS.items():
            self.write(os.path.join(self.folder, "bin", name), text, 0o755)
        self.write(os.path.join(self.folder, "home", ".sp1", "bin", "sp1-gpu-server"), "made up\n", 0o755)
        with open(M12_ALL, encoding="utf-8") as f:
            self.write(os.path.join(self.bundle, "m12-gpu-all.sh"), f.read(), 0o755)
        files = {"commit.txt": "made up\n", "baseline-commit.txt": "made up\n", "requests/smallest.txt": "made up\n",
                 "baseline-guests/intgpt2-guest": "made up\n", "baseline-guests/intgemma3-guest": "made up\n",
                 "hints.lines": "".join(f"{m}-{r} hints values made up\n" for m in models
                                        for r in ("16x16", "512x512", "8x16x16")),
                 # The full request has five times the prover gas of the short one: 5 times the control's time.
                 "gas.lines": "".join(f"{m}-16x16 10\n{m}-512x512 50\n{m}-8x16x16 20\n" for m in models)}
        files.update({f"{m}-int.bin": "made up\n" for m in models})
        for name, text in files.items():
            self.write(os.path.join(self.bundle, name), text)
        with open(os.path.join(self.bundle, "SHA256SUMS"), "w", encoding="ascii") as sums:
            for name in sorted(files):
                sums.write(f"{run(['shasum', '-a', '256', os.path.join(self.bundle, name)]).stdout.split()[0]}  {name}\n")
        # The two checkouts, already unpacked: the script then leaves repo.tar and baseline.tar alone.
        for tree in ("work/zkvm-inference", "work/baseline/zkvm-inference"):
            for name, text in M12_TREE_STAND_INS.items():
                self.write(os.path.join(self.bundle, tree, name), text, 0o755)
            for m in ("gpt2", "gemma3"):
                for r in ["16x16", "512x512"] + [f"16x16-p0{i}" for i in range(2, 9)]:
                    self.write(os.path.join(self.bundle, tree, "tests", "requests", f"{m}-{r}.txt"), "made up\n")

    def start(self, *args, **env):
        everything = dict(os.environ)
        everything.update({"STAND_IN": self.folder, "HOME": os.path.join(self.folder, "home"),
                           "PATH": os.path.join(self.folder, "bin") + os.pathsep + os.environ["PATH"]})
        everything.update(env)
        return run(["bash", os.path.join(self.bundle, "m12-gpu-all.sh"), "--foreground", *args], env=everything)

    def runs(self):
        path = os.path.join(self.folder, "runs.txt")
        if not os.path.exists(path):
            return []
        with open(path, encoding="ascii") as f:
            return f.read().splitlines()

    def labels(self):
        return [line.split()[0] if not line.startswith("serve ") else line for line in self.runs()]

    def test_gpt2_alone(self):
        self.make(["gpt2"])
        out = self.start("--cap-hours", "2", *M12_SHORT_LIST, "--gpt2-only", "--min-cpus", "1", "--gate-control", "368",
                         M12_CAP_SECONDS="5400", M12T_TIMES="control-gpt2=300 full-gpt2=1500")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        self.assertEqual(self.labels(), ["m12-smallest", "control-gpt2", "full-gpt2", "serve gpt2"])
        self.assertNotIn("gemma3", "\n".join(self.runs()))
        self.assertTrue(self.runs()[2].startswith("full-gpt2 gpt2 512x512 --model gpt2 --foreground --log "), self.runs()[2])
        self.assertIn("the models: gpt2", out.stdout)
        self.assertIn("GATE: the control of GPT-2 124M took 300 s; the gate is 368 s", out.stdout)
        self.assertIn("CONTROL prove_s gpt2=300 gemma3=none", out.stdout)
        self.assertIn("full request, gpt2: 1500 s estimated, 2250 s needed", out.stdout)
        for left_out in ["the control of Gemma 3 270M: left out (--gpt2-only)",
                         "the serving run of Gemma 3 270M: left out (--gpt2-only)"]:
            self.assertIn(left_out, out.stdout)
        with open(os.path.join(self.bundle, "results", "proofs.txt"), encoding="ascii") as f:
            self.assertEqual([line.split()[0] for line in f], ["m12-smallest", "control-gpt2", "full-gpt2"])
        self.assertTrue(os.path.exists(os.path.join(self.bundle, "m12-results.tar")))
        self.assertTrue(out.stdout.rstrip().splitlines()[-1].startswith("M12 ALL DONE: 3 runs ended with a verified proof"))

    def test_the_gate_stops_before_the_full_request(self):
        self.make(["gpt2"])
        out = self.start(*M12_SHORT_LIST, "--gpt2-only", "--gate-control", "368", M12T_TIMES="control-gpt2=400")
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertEqual(self.labels(), ["m12-smallest", "control-gpt2"])
        self.assertTrue(out.stdout.rstrip().splitlines()[-1].startswith(
            "M12 ALL STOPPED: the control of GPT-2 124M took 400 s, more than the 368 s of the gate"), out.stdout)

    def test_a_bundle_without_the_second_model_needs_the_option(self):
        self.make(["gpt2"])
        out = self.start(*M12_SHORT_LIST)
        self.assertEqual(out.returncode, 1, out.stdout + out.stderr)
        self.assertEqual(self.runs(), [])
        self.assertIn("M12 ALL STOPPED: the bundle has no gemma3-int.bin", out.stdout)

    def test_both_models_without_the_option(self):
        self.make(["gpt2", "gemma3"])
        out = self.start(*M12_SHORT_LIST, M12T_TIMES="control-gpt2=300 control-gemma3=900")
        self.assertEqual(out.returncode, 0, out.stdout + out.stderr)
        # The serving run of the second model needs its files, which this bundle does not have.
        self.assertEqual(self.labels(), ["m12-smallest", "control-gpt2", "control-gemma3", "full-gpt2", "full-gemma3",
                                         "serve gpt2"])
        self.assertIn("CONTROL prove_s gpt2=300 gemma3=900", out.stdout)
        self.assertIn("the files of Gemma 3 270M are not here", out.stdout)

    def test_arguments(self):
        self.make(["gpt2"])
        for args in [("--gpt2", "only"), ("--cap-hours", "0"), ("--gate-control", "x"), ("--min-cpus", "x")]:
            out = self.start(*args)
            self.assertEqual(out.returncode, 2, f"{args}: {out.stdout}{out.stderr}")
            self.assertEqual(self.runs(), [])


if __name__ == "__main__":
    unittest.main()
