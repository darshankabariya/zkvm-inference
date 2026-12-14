#!/usr/bin/env python3
"""Tests of the scripts of milestone M5 that build B's runs on a rented card still use, on any machine: no GPU,
no proof, no network.

Run from anywhere: python3 -I tests/m5/test_scripts.py

- every script under scripts/ is bash that parses (`bash -n`);
- the decisions of scripts/m5-gpu-setup.sh, fed made-up nvidia-smi output;
- scripts/m5-gpu-run.sh, with stand-ins for the proving command, the verifier and nvidia-smi: the
  order of the proofs, the second try with a GPU server started beforehand, a failed proof, a refused
  proof, the commitment the verifier is given, the time cap, the samples, the run in the background;
- since milestone M9: the options of scripts/m5-gpu-run.sh for a configuration (--label, --env, --cpus,
  --skip-smallest), its columns of the container and its lines RUN, AFFINITY and SERVER-ENV, on made-up
  /proc, /sys and cgroup files;
- since milestone M10: the option of scripts/m5-gpu-run.sh that names the model.

Build B's run on a rented card (scripts/m20-gpu.sh, step 2) makes SP1's set-up with scripts/m5-gpu-setup.sh and
its control with `scripts/m5-gpu-run.sh smallest`, SP1's smallest compressed proof of the first design's guest.
The tests of the scripts removed from `main` on 14 Dec 2026 (scripts/m5-guard.sh, tests/m5/change.py,
scripts/m5-gpu-verify.sh, scripts/m9-gpu-runs.sh, scripts/m10-gpu-runs.sh, scripts/verify-release.sh and
scripts/m12-gpu-all.sh) are in this file at commit cc8f146 (research/log.md, 14 Dec 2026).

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
RUN = os.path.join(ROOT, "scripts", "m5-gpu-run.sh")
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


def recorded(path):
    """The model commitment of a tracked file of recorded digests."""
    with open(os.path.join(ROOT, path), encoding="ascii") as f:
        return next(line.split()[1] for line in f if line.startswith("commitment "))


# ---------------------------------------------------------------------------------------------
# Milestone M10: the option that names the model
# ---------------------------------------------------------------------------------------------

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


if __name__ == "__main__":
    unittest.main()
