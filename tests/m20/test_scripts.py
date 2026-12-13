#!/usr/bin/env python3
"""Tests of the scripts of roadmap items 14 and 15's kit (milestones M20 and M21), on any machine: no card, no NVIDIA
compiler, no network.

Run from anywhere: python3 -I tests/m20/test_scripts.py

- the four scripts are bash that parses (`bash -n`);
- scripts/m20-gpu.sh is rehearsed in a made-up bundle, laid out as scripts/m20-bundle.sh lays one out from the paths
  of scripts/m20-paths.sh, with stand-ins on PATH for nvidia-smi, nvcc, taskset, cargo, rustc, df and tar, a made-up
  bundle of M5 whose two scripts are stand-ins, a stand-in for the command `tensor` (which the stand-in cargo puts
  where the build would) that prints made-up lines in the formats of crates/tensor-host/src/card.rs, a stand-in for
  SP1's GPU server, and made-up /proc and /sys files: the whole run ends with `M20 GPU DONE`, and the lines it saves,
  with the laptop's made-up lines, make a record that model/m20_card.py takes; a failure ends with
  `M20 GPU STOPPED` as the log's last line and the results packed, before any time is taken where it is the card,
  the CPUs, the memory, the disk, a program file, the program built or the card's check; SP1's proof is tried again
  with a GPU server started beforehand when it fails at once; a second run on the machine makes the set-up, the
  control and a passed check again only if their results are missing;
- the files of the bundle are those the run reads: every file the card's code includes, every crate a manifest of
  the archive names by path, the files the card's tests read, and no document; and what the bundle of M5 leaves out
  is named by none of the crates and scripts that SP1's smallest proof builds and runs.

Everything that stands in for a card, a compiler, a build or a proof here was written by hand for these tests.
Nothing in this file is output of a real card or machine, and no number in it is a measurement. The rehearsal shows
that the script's steps follow one another and that its output is what model/m20_card.py reads; it shows nothing
about nvcc, a card, or the prover on one.
"""

import hashlib
import io
import os
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import tomllib
import unittest
from contextlib import redirect_stdout

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
GPU = os.path.join(ROOT, "scripts", "m20-gpu.sh")
PATHS = os.path.join(ROOT, "scripts", "m20-paths.sh")
sys.path.insert(0, os.path.join(ROOT, "tests", "stage4"))
import test_m20_card as made_up  # noqa: E402  (the made-up lines of a card's run, and model/m20_card.py as .m)

REAL_TAR = shutil.which("tar")
PROGRAMS = ("tensor-guest", "tensor-full-guest", "tensor-model-guest")
MODEL_PROGRAM = "RESULT model_program bytes=845752 sha256=" + "5a" * 32 + " vkey=0x00" + "3c" * 31
SETUP = " setup_s=0.784"   # the time of SP1's set-up that `tensor model-program` prints since M28, not in programs.txt

# Made up, in the forms of nvidia-smi (tests/m5/test_scripts.py has the same).
QUERY = "NVIDIA L40S, 46068 MiB, 580.95.05\n"
BOX = ("+-----------------------------------------------------------------------------+\n"
       "| NVIDIA-SMI 580.95.05     Driver Version: 580.95.05     CUDA Version: 13.0    |\n"
       "|-----------------------------------------+-----------------------------------+\n")

NVIDIA_SMI = r"""#!/usr/bin/env bash
# A stand-in for nvidia-smi, written for tests/m20/test_scripts.py. FAIL names the query it fails on.
case "$*" in
  "") cat "$STAND_IN/box.txt" ;;
  *"--query-gpu=name,memory.total,driver_version "*) [ "${FAIL:-}" = query ] && exit 9; cat "$STAND_IN/query.txt" ;;
  *"--query-gpu=compute_cap "*) echo "${CAP:-8.9}" ;;
  *"--query-gpu=name,compute_cap,"*)
     echo "name, compute_cap, memory.total [MiB]"; echo "NVIDIA L40S, ${CAP:-8.9}, 46068 MiB" ;;
  *) echo "stand-in nvidia-smi: unexpected arguments: $*" >&2; exit 3 ;;
esac
"""
NVCC = r"""#!/usr/bin/env bash
# A stand-in for nvcc: its version, or the early compilation of the card's code, which writes an empty object file
# once it has seen the source (FAIL=nvcc: a compiler's error). The stand-in cargo builds nothing.
case "$*" in
  --version) echo "nvcc: a stand-in"; echo "Cuda compilation tools, release 13.0, a stand-in"; echo "Build stand-in" ;;
  *" -c -o "*)
    [ "${FAIL:-}" = nvcc ] && { echo "card.cu(1): error: a stand-in's error" >&2; exit 2; }
    src="${@: -1}"
    [ -f "$src" ] || { echo "no source $src" >&2; exit 1; }
    out=""; prev=""
    for a in "$@"; do [ "$prev" = -o ] && out="$a"; prev="$a"; done
    : > "$out"
    echo "nvcc $*" >> "$STAND_IN/nvcc.txt" ;;
  *) echo "stand-in nvcc: unexpected arguments: $*" >&2; exit 3 ;;
esac
"""
RUSTC = r"""#!/usr/bin/env bash
echo "rustc 1.99.0 (a stand-in)"
"""
CARGO = r"""#!/usr/bin/env bash
# A stand-in for cargo: `build` in crates/tensor-host puts the stand-in `tensor` where the build would, once it has
# seen the code and the three program files where SP1's build reads them; `test` in crates/tensor-card prints the
# made-up lines of the check, with its exit code.
case "$1" in
  --version) echo "cargo 1.99.0 (a stand-in)"; exit 0 ;;
  build)
    [ "${FAIL:-}" = build ] && { echo "error: a stand-in's build error"; exit 101; }
    echo "${RUSTFLAGS:-}" > "$STAND_IN/rustflags.txt"
    [ -f Cargo.toml ] && [ -f ../tensor-card/cuda/card.cu ] && [ -d ../tensor-gpu/include/zk ] ||
      { echo "the code is not here" >&2; exit 1; }
    for n in tensor-guest tensor-full-guest tensor-model-guest; do
      [ -f "../$n/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/$n" ] || { echo "no program $n" >&2; exit 1; }
    done
    [ "${SP1_SKIP_PROGRAM_BUILD:-}" = true ] && [ -n "${CARD_ARCH:-}" ] || { echo "no skip, or no CARD_ARCH" >&2; exit 1; }
    echo "build $CARD_ARCH $*" >> "$STAND_IN/cargo.txt"
    mkdir -p target/release
    cp "$STAND_IN/tensor" target/release/tensor
    chmod +x target/release/tensor ;;
  test)
    [ -f ../../out/gpt2-int.bin ] && [ -f ../../tests/requests/gpt2-16x16.txt ] || { echo "no weights" >&2; exit 1; }
    echo "test ${CARD_ARCH:-} $*" >> "$STAND_IN/cargo.txt"
    cat "$STAND_IN/check.txt"
    exit "$(cat "$STAND_IN/check.code" 2>/dev/null || echo 0)" ;;
  *) echo "stand-in cargo: unexpected arguments: $*" >&2; exit 3 ;;
esac
"""
TENSOR = r"""#!/usr/bin/env bash
# A stand-in for the command `tensor` built with the card's passes: the made-up lines of card.rs's formats.
case "$1" in
  model-program) cat "$STAND_IN/model-program.txt" ;;
  card-prove)
    [ "${FAIL:-}" = prove ] && { echo "Error: a stand-in's failure"; exit 1; }
    [ -f "$2" ] && [ -f "$3" ] || { echo "no weights or request" >&2; exit 1; }
    echo "$4" > "$STAND_IN/piece.txt"
    echo "${*:7}" >> "$STAND_IN/options.txt"
    [ "${FAIL:-}" = "time-${7:-}-${8:-}" ] && { echo "Error: a stand-in's failure"; exit 1; }
    echo "a stand-in's proof" > "$5"; echo "a stand-in's claim" > "$6"
    [ "${DIFFER:-}" = "${7:-}-${8:-}" ] && echo "another proof" > "$5"
    grep -E '^RESULT card_(witness|phase|host|prove|claim) ' "$STAND_IN/card.txt" ;;
  card-sp1-prove)
    n=$(( $(cat "$STAND_IN/sp1-attempts" 2>/dev/null || echo 0) + 1 )); echo "$n" > "$STAND_IN/sp1-attempts"
    [ "$n" -le "${SP1_FAILS:-0}" ] && { echo "Error: a stand-in's failure of the GPU server"; exit 1; }
    [ "$6" = cuda ] || { echo "not on the card" >&2; exit 1; }
    echo "a stand-in's SP1 proof" > "$5"
    grep -E '^RESULT card_sp1_(client|prove) ' "$STAND_IN/card.txt" ;;
  card-sp1-verify)
    [ "${FAIL:-}" = verify ] && { echo "RESULT card_sp1_verify verdict=REFUSED"; exit 1; }
    grep -E '^RESULT card_sp1_verify ' "$STAND_IN/card.txt" ;;
  *) echo "stand-in tensor: unexpected arguments: $*" >&2; exit 3 ;;
esac
"""
TIME = r"""#!/usr/bin/env bash
# A stand-in for GNU time -v: the command, then a line of time's own.
[ "$1" = -v ] && shift
"$@"; code=$?
echo "	Maximum resident set size (kbytes): 1" >&2
exit $code
"""
SERVER = r"""#!/usr/bin/env python3
# A stand-in for SP1's GPU server: it opens its socket and waits.
import os, socket, time
s = socket.socket(socket.AF_UNIX)
s.bind(os.environ["M20_SOCKET"])
s.listen(1)
time.sleep(120)
"""
TASKSET = r"""#!/usr/bin/env bash
# A stand-in for taskset.
echo "$1 $2 $3" >> "$STAND_IN/taskset.txt"
shift 2
exec "$@"
"""
DF = r"""#!/usr/bin/env bash
# A stand-in for df -Pk: DF_FREE KiB free (default 100 GiB).
echo "Filesystem 1024-blocks Used Available Capacity Mounted on"
echo "stand-in 209715200 1 ${DF_FREE:-104857600} 1% /"
"""
# GNU tar's options for a file without the machine's names and times, which the tar of macOS does not know.
TAR = r"""#!/usr/bin/env bash
# A stand-in for GNU tar where the system's tar is another: the same archive, without the options that only
# GNU tar has.
args=()
for a in "$@"; do
  case "$a" in --sort=*|--owner=*|--group=*|--numeric-owner|--mtime=*) ;; *) args+=("$a") ;; esac
done
COPYFILE_DISABLE=1 exec "$REAL_TAR" "${args[@]}"      # macOS: no files of extended attributes
"""
M5_SETUP = r"""#!/usr/bin/env bash
# A stand-in for scripts/m5-gpu-setup.sh.
echo "$*" >> "$STAND_IN/m5-setup.txt"
echo "SET UP. Next: scripts/m5-gpu-run.sh"
"""
M5_RUN = r"""#!/usr/bin/env bash
# A stand-in for scripts/m5-gpu-run.sh: the lines of the smallest proof, made up.
echo "RUN label=control request=$1 args=$*"
[ "${FAIL:-}" = proof ] && { echo "FAILED: a stand-in's failure"; exit 1; }
echo "{line}"
echo "VERIFIED"
echo "GPU RUN DONE"
"""


def bash_array(name):
    """An array of scripts/m20-paths.sh."""
    out = subprocess.run(["bash", "-c", f'source "$1"; printf "%s\\n" "${{{name}[@]}}"', "-", PATHS],
                         capture_output=True, text=True, check=True)
    return out.stdout.split()


def tracked(paths):
    """The tracked files under `paths`, as `git archive` would pack them (files added to the index count)."""
    out = subprocess.run(["git", "ls-files", "--"] + paths, capture_output=True, text=True, check=True, cwd=ROOT)
    return out.stdout.split("\n")[:-1]


def sums(folder, skip=("SHA256SUMS", "m20-results.tar", "m20-gpu.log")):
    """SHA256SUMS of a bundle's own files, those of its subfolders with them, as scripts/m20-bundle.sh writes it."""
    lines = []
    for at, dirs, files in os.walk(folder):
        dirs[:] = [d for d in dirs if d not in ("work", "results")]
        for name in files:
            rel = os.path.relpath(os.path.join(at, name), folder)
            if rel in skip:
                continue
            with open(os.path.join(at, name), "rb") as fh:
                lines.append(f"{hashlib.sha256(fh.read()).hexdigest()}  {rel}\n")
    with open(os.path.join(folder, "SHA256SUMS"), "w", encoding="ascii") as fh:
        fh.writelines(sorted(lines, key=lambda ln: ln.split("  ", 1)[1]))


def script(path, text):
    with open(path, "w", encoding="ascii") as f:
        f.write(text)
    os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)


def write(path, text):
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


class Rehearsal(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.folder = self.tmp.name
        self.bundle = os.path.join(self.folder, "m20-bundle")
        self.stand_in = os.path.join(self.folder, "stand-in")
        self.bin = os.path.join(self.folder, "bin")
        for d in (self.bundle, self.stand_in, self.bin, os.path.join(self.bundle, "programs")):
            os.makedirs(d)
        # the bundle, as scripts/m20-bundle.sh lays it out: the paths of M20_PATHS, from the working tree
        files = tracked(bash_array("M20_PATHS"))
        self.assertIn("crates/tensor-card/cuda/card.cu", files)
        with tarfile.open(os.path.join(self.bundle, "repo.tar"), "w") as tar:
            for name in files:
                tar.add(os.path.join(ROOT, name), arcname="zkvm-inference/" + name)
        shutil.copy(GPU, os.path.join(self.bundle, "m20-gpu.sh"))
        write(os.path.join(self.bundle, "commit.txt"), "0" * 40 + "\n")
        listing = ""
        for name in PROGRAMS:
            body = f"a stand-in for the program file {name}\n".encode()
            with open(os.path.join(self.bundle, "programs", name), "wb") as f:
                f.write(body)
            listing += f"file {name} {hashlib.sha256(body).hexdigest()}\n"
        write(os.path.join(self.bundle, "programs.txt"), listing + MODEL_PROGRAM + "\n")
        self.with_m5_bundle()
        # the stand-ins
        for name, text in (("nvidia-smi", NVIDIA_SMI), ("nvcc", NVCC), ("rustc", RUSTC), ("cargo", CARGO),
                           ("taskset", TASKSET), ("df", DF), ("tar", TAR), ("time", TIME)):
            script(os.path.join(self.bin, name), text)
        script(os.path.join(self.stand_in, "tensor"), TENSOR)
        script(os.path.join(self.stand_in, "server"), SERVER)
        # `tensor model-program` prints the time of SP1's set-up too (since M28), which programs.txt does not hold
        for name, text in (("query.txt", QUERY), ("box.txt", BOX), ("model-program.txt", MODEL_PROGRAM + SETUP + "\n"),
                           ("card.txt", "\n".join(made_up.card_lines()) + "\n"),
                           ("check.txt", "test the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 ... ok\n"
                                         "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured\n")):
            write(os.path.join(self.stand_in, name), text)
        # /proc and /sys, made up: 32 CPUs, two of each of 16 cores (cpu n and cpu n + 16), 251 GiB of memory
        proc, sysfs = os.path.join(self.folder, "proc"), os.path.join(self.folder, "sys")
        os.makedirs(os.path.join(proc, "self"))
        write(os.path.join(proc, "self", "status"), "Name:\tbash\nCpus_allowed_list:\t0-31\n")
        write(os.path.join(proc, "cpuinfo"), "processor\t: 0\nmodel name\t: Stand-in CPU\n")
        write(os.path.join(proc, "meminfo"), "MemTotal:       263000000 kB\n")
        for cpu in range(32):
            at = os.path.join(sysfs, "devices", "system", "cpu", f"cpu{cpu}", "topology")
            os.makedirs(at)
            write(os.path.join(at, "physical_package_id"), "0\n")
            write(os.path.join(at, "core_id"), f"{cpu % 16}\n")
        self.proc = proc
        self.env = dict(os.environ, PATH=self.bin + os.pathsep + os.environ["PATH"], STAND_IN=self.stand_in,
                        REAL_TAR=REAL_TAR, M20_PROC=proc, M20_SYS=sysfs, M20_TIME=os.path.join(self.bin, "time"),
                        M20_SERVER=os.path.join(self.stand_in, "server"),
                        M20_SOCKET=os.path.join(self.folder, "s.sock"), HOME=os.path.join(self.folder, "home"))

    def tearDown(self):
        self.tmp.cleanup()

    def with_m5_bundle(self, seconds="2.500"):
        """A made-up bundle of M5 inside this one: its two scripts are stand-ins, its weights file made up."""
        m5 = os.path.join(self.folder, "m5-bundle")
        scripts = os.path.join(self.folder, "m5-repo", "zkvm-inference", "scripts")
        os.makedirs(m5)
        os.makedirs(scripts)
        script(os.path.join(scripts, "m5-gpu-setup.sh"), M5_SETUP)
        script(os.path.join(scripts, "m5-gpu-run.sh"),
               M5_RUN.replace("{line}", made_up.SMALLEST_LINE.format(seconds=seconds)))
        with tarfile.open(os.path.join(m5, "repo.tar"), "w") as tar:
            tar.add(os.path.join(self.folder, "m5-repo", "zkvm-inference"), arcname="zkvm-inference")
        write(os.path.join(m5, "commit.txt"), "0" * 40 + "\n")
        write(os.path.join(m5, "gpt2-int.bin"), "a stand-in for the integer weights file\n")
        sums(m5)
        with tarfile.open(os.path.join(self.bundle, "m5-bundle.tar"), "w") as tar:
            tar.add(m5, arcname="m5-bundle")

    def run_gpu(self, *args, **env):
        sums(self.bundle)
        out = subprocess.run(["bash", os.path.join(self.bundle, "m20-gpu.sh"), "--foreground"] + list(args),
                             capture_output=True, text=True, timeout=180, env=dict(self.env, **env))
        return out.returncode, out.stdout + out.stderr

    def results(self):
        with tarfile.open(os.path.join(self.bundle, "m20-results.tar")) as tar:
            return {m.name: tar.extractfile(m).read().decode(errors="replace") for m in tar.getmembers()
                    if m.isreg() and not os.path.basename(m.name).startswith("._")}

    def last(self, out):
        return out.strip().splitlines()[-1]

    def stopped(self, out, why):
        self.assertTrue(self.last(out).startswith("M20 GPU STOPPED: " + why), out)
        self.assertEqual(out.count("M20 GPU STOPPED"), 1, out)
        self.assertNotIn("M20 GPU DONE", out)

    def record(self, results):
        """A record from the results and the laptop's made-up lines, as the record of a card is written."""
        r = lambda name: results.get(f"results/{name}", "")         # noqa: E731
        card = r("card.txt") + r("cpus.txt")
        card += "".join(ln + "\n" for ln in r("sp1-smallest.log").splitlines() if ln.startswith("RESULT prove"))
        card += "".join(ln + "\n" for ln in r("check.txt").splitlines() if ln.startswith("CHECK "))
        for name in ("full.txt", "sp1-full-1.txt", "sp1-full-2.txt", "sp1-verify.txt"):
            card += "".join(ln + "\n" for ln in r(name).splitlines() if ln.startswith("RESULT card_"))
        text = made_up.MADE_UP + "\n# M20, made up\n\n"
        text += 'MACHINE card="NVIDIA L40S" created=2026-12-08T10:00:00Z released=2026-12-08T11:00:00Z run=M20\n'
        text += "\n## Card 1: NVIDIA L40S\n\n```text\n" + card + "```\n"
        text += "\n## The laptop\n\n```text\n" + "\n".join(made_up.laptop_lines()) + "\n```\n"
        path = os.path.join(self.folder, "record.md")
        write(path, text)
        return path

    def test_the_whole_run_ends_done_and_its_results_make_a_record(self):
        code, out = self.run_gpu()
        self.assertEqual(code, 0, out)
        self.assertTrue(self.last(out).startswith("M20 GPU DONE ("), out)
        self.assertNotIn("STOPPED", out)
        self.assertIn("ACCEPTED: 1 card(s)", out)
        cpus = ",".join(str(c) for c in range(15))
        self.assertIn(f'CPUS n=15 list={cpus} allowed=32 model="Stand-in CPU" memory_kib=263000000', out)
        with open(os.path.join(self.stand_in, "taskset.txt")) as f:
            bound = f.read().split("\n")[:-1]
        self.assertEqual([b.split()[:2] for b in bound], [["-c", cpus]] * 2)
        self.assertEqual([b.split()[2] for b in bound], [self.env["M20_TIME"]] * 2)
        with open(os.path.join(self.stand_in, "cargo.txt")) as f:
            self.assertEqual(f.read().split("\n")[:-1], ["build sm_89 build --release --locked --features card,cuda",
                                                         "test sm_89 test --release --locked --features cuda"])
        with open(os.path.join(self.stand_in, "piece.txt")) as f:
            self.assertEqual(f.read().strip(), "28")
        with open(os.path.join(self.stand_in, "nvcc.txt")) as f:
            early = f.read().split("\n")[:-1]
        self.assertEqual(len(early), 1, early)
        self.assertIn("-std=c++17 -O3 -arch=sm_89 -c -o ", early[0])
        self.assertTrue(early[0].endswith("/crates/tensor-card/cuda/card.cu"), early[0])
        results = self.results()
        self.assertEqual(sorted(results), [f"results/{n}" for n in sorted((
            "build.txt", "bundle-sums.txt", "card.txt", "cargo-build.txt", "check.txt", "commit.txt", "cpus.txt",
            "decide.txt", "full.claim", "full.proof", "full.sp1", "full.txt", "m5-bundle-sums.txt",
            "model-program.txt", "nvcc-early.txt", "nvcc.txt", "programs.txt", "query.txt", "sp1-full-1.txt",
            "sp1-setup.log", "sp1-smallest.log", "sp1-verify.txt"))])
        self.assertIn("NVCC card.cu sm_89 built in ", results["results/nvcc.txt"])
        self.assertIn("args=smallest --foreground --cpus 15 --label control", results["results/sp1-smallest.log"])
        self.assertIn("CHECK exit=0", results["results/check.txt"])
        self.assertIn("BUILD sm_89", results["results/build.txt"])
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(made_up.m.main([self.record(results)]), 0)
        text = out.getvalue()
        total = made_up.WITNESS_S + made_up.PROOF_S + made_up.SP1_S
        self.assertIn(f"{total / made_up.SERVING_L40S:,.0f} times serving (derived)", text)
        self.assertIn("the control: SP1's smallest compressed proof took 2.500 s on this machine", text)

    def test_with_time_three_more_runs_follow_each_bound_and_held_to_the_full_requests_proof(self):
        code, out = self.run_gpu("--time")
        self.assertEqual(code, 0, out)
        self.assertTrue(self.last(out).startswith("M20 GPU DONE ("), out)
        with open(os.path.join(self.stand_in, "options.txt")) as f:
            self.assertEqual(f.read().split("\n")[:-1], ["", "host", "host profile", "card profile"])
        with open(os.path.join(self.stand_in, "taskset.txt")) as f:
            self.assertEqual(len(f.read().split("\n")[:-1]), 5)
        results = self.results()
        for run in ("host", "host-profile", "card-profile"):
            self.assertIn("RESULT card_prove ", results[f"results/time-{run}.txt"])
            self.assertIn(f"TIMES run={run} same_bytes_as_full=yes", results["results/times.txt"])
        self.assertFalse([n for n in results if n.endswith(".proof") and "time-" in n], "the runs' proofs are not packed")

    def test_with_trees_one_more_run_follows_with_the_trees_a_state_at_a_time(self):
        code, out = self.run_gpu("--trees")
        self.assertEqual(code, 0, out)
        self.assertTrue(self.last(out).startswith("M20 GPU DONE ("), out)
        with open(os.path.join(self.stand_in, "options.txt")) as f:
            self.assertEqual(f.read().split("\n")[:-1], ["", "single"])
        results = self.results()
        self.assertIn("RESULT card_prove ", results["results/time-single.txt"])
        self.assertEqual(results["results/times.txt"], "TIMES run=single same_bytes_as_full=yes\n")
        shutil.rmtree(os.path.join(self.bundle, "results"))
        code, out = self.run_gpu("--trees", DIFFER="single-")
        self.assertEqual(code, 1, out)
        self.stopped(out, "the proof of the run single is not the full request's, byte for byte")

    def test_the_build_is_for_the_machines_own_cpu_and_its_line_says_so(self):
        code, out = self.run_gpu()
        self.assertEqual(code, 0, out)
        with open(os.path.join(self.stand_in, "rustflags.txt")) as f:
            self.assertEqual(f.read(), "-C target-cpu=native\n")
        self.assertRegex(self.results()["results/build.txt"], r'BUILD sm_89 build_s=\d+ tensor_sha256=[0-9a-f]{64} rustflags="-C target-cpu=native"\n')

    def test_with_time_a_run_that_fails_or_another_proof_stops_it_after_the_exit_test(self):
        code, out = self.run_gpu("--time", FAIL="time-host-profile")
        self.assertEqual(code, 1, out)
        self.stopped(out, "the full request was not proved in the run host-profile")
        results = self.results()
        self.assertIn("RESULT card_sp1_verify", results["results/sp1-verify.txt"])
        self.assertIn("TIMES run=host same_bytes_as_full=yes", results["results/times.txt"])
        shutil.rmtree(os.path.join(self.bundle, "results"))
        code, out = self.run_gpu("--time", DIFFER="card-profile")
        self.assertEqual(code, 1, out)
        self.stopped(out, "the proof of the run card-profile is not the full request's, byte for byte")
        self.assertIn("TIMES run=card-profile same_bytes_as_full=no", self.results()["results/times.txt"])

    def test_the_cpus_the_memory_or_the_disk_short_stop_it_before_the_set_up(self):
        code, out = self.run_gpu("--cpus", "33")
        self.assertEqual(code, 1, out)
        self.stopped(out, "33 CPUs asked for, this script may run on 32")
        code, out = self.run_gpu("--cpus", "4")
        self.assertIn("CPUS n=4 list=0,1,2,3 allowed=32", out)
        self.assertTrue(self.last(out).startswith("M20 GPU DONE ("), out)
        write(os.path.join(self.proc, "meminfo"), "MemTotal:       32000000 kB\n")
        os.remove(os.path.join(self.bundle, "m20-results.tar"))
        shutil.rmtree(os.path.join(self.bundle, "results"))
        code, out = self.run_gpu()
        self.stopped(out, "the machine has 30 GiB of memory; the run wants 60")
        self.assertNotIn("SET UP", out)
        write(os.path.join(self.proc, "meminfo"), "MemTotal:       263000000 kB\n")
        code, out = self.run_gpu(DF_FREE=str(20 * 1024 * 1024))
        self.stopped(out, "20 GiB of disk free where the run wants 40")
        self.assertIn("results/cpus.txt", self.results())

    def test_another_card_or_no_nvcc_stops_it_before_the_set_up(self):
        code, out = self.run_gpu(CAP="8.6")
        self.assertEqual(code, 1, out)
        self.stopped(out, "compute capability '86'")
        code, out = self.run_gpu(FAIL="nvcc")
        self.stopped(out, "nvcc did not build the card's code, crates/tensor-card/cuda/card.cu")
        self.assertIn("a stand-in's error", out)
        self.assertIn("results/nvcc-early.txt", self.results())
        self.assertFalse(os.path.exists(os.path.join(self.stand_in, "m5-setup.txt")))
        os.remove(os.path.join(self.bin, "nvcc"))
        # the system's folders only (sha256sum is in /usr/bin on Ubuntu, in /sbin on macOS), none of which holds nvcc
        code, out = self.run_gpu(PATH=self.bin + os.pathsep + "/usr/bin:/bin:/usr/sbin:/sbin")
        self.stopped(out, "no nvcc")
        self.assertFalse(os.path.exists(os.path.join(self.stand_in, "m5-setup.txt")))

    def test_a_program_file_or_the_program_built_not_the_bundles_stops_it_before_any_time(self):
        with open(os.path.join(self.bundle, "programs", "tensor-model-guest"), "ab") as f:
            f.write(b"changed\n")
        code, out = self.run_gpu()
        self.stopped(out, "the program file tensor-model-guest is not the one of programs.txt")
        self.assertNotIn("results/full.txt", self.results())
        self.tearDown()
        self.setUp()
        write(os.path.join(self.stand_in, "model-program.txt"),
              MODEL_PROGRAM.replace("vkey=0x00", "vkey=0x01") + SETUP + "\n")
        code, out = self.run_gpu()
        self.stopped(out, "the whole model's program built here is not the one of programs.txt")
        self.assertNotIn("results/check.txt", self.results())

    def test_a_failed_check_stops_it_before_any_time(self):
        write(os.path.join(self.stand_in, "check.code"), "101\n")
        write(os.path.join(self.stand_in, "check.txt"), "thread 'x' panicked: the card's table: the proof at a "
                                                         "piece of 2^22, hold None, differs from the CPU's at word 7\n")
        code, out = self.run_gpu()
        self.stopped(out, "the card's passes did not give the CPU prover's proof (exit code 101): no time is taken")
        self.assertIn("differs from the CPU's at word 7", out)
        results = self.results()
        self.assertIn("CHECK exit=101", results["results/check.txt"])
        self.assertNotIn("results/full.txt", results)

    GPT2_TESTS = ("the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16",
                  "the_tables_passes_give_the_cpus_proof_on_the_synthetic_models",
                  "every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms")

    def test_with_check_gpt2_the_check_runs_gpt2s_tests_alone_and_says_so(self):
        write(os.path.join(self.stand_in, "check.txt"), "".join(f"test {n} ... ok\n" for n in self.GPT2_TESTS) +
              "test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 4 filtered out\n")
        code, out = self.run_gpu("--check", "gpt2")
        self.assertEqual(code, 0, out)
        self.assertTrue(self.last(out).startswith("M20 GPU DONE ("), out)
        self.assertIn("the card's check: its passes against the CPU prover, word for word, on GPT-2's tests alone", out)
        with open(os.path.join(self.stand_in, "cargo.txt")) as f:
            self.assertEqual(f.read().split("\n")[:-1][1],
                             "test sm_89 test --release --locked --features cuda -- on_gpt2_at_16_and_16 "
                             "on_the_synthetic_models every_kind_of_gpt2")
        check = [ln for ln in self.results()["results/check.txt"].splitlines() if ln.startswith("CHECK ")]
        self.assertEqual(len(check), 1)
        self.assertRegex(check[0], r"^CHECK exit=0 wall_s=\d+ tests=gpt2$")

    def test_with_check_gpt2_a_test_that_did_not_run_stops_it_before_any_time(self):
        write(os.path.join(self.stand_in, "check.txt"), f"test {self.GPT2_TESTS[0]} ... ok\n"
                                                         "test result: ok. 1 passed; 0 failed; 0 ignored\n")
        code, out = self.run_gpu("--check", "gpt2")
        self.stopped(out, "the check on GPT-2's tests alone did not run each of them: no time is taken")
        results = self.results()
        self.assertIn(f"NOT RUN: {self.GPT2_TESTS[1]}", results["results/check.txt"])
        self.assertIn("CHECK exit=99 ", results["results/check.txt"])
        self.assertNotIn("results/full.txt", results)

    def test_a_check_of_gpt2s_tests_passed_earlier_does_not_stand_for_every_test(self):
        write(os.path.join(self.stand_in, "check.txt"), "".join(f"test {n} ... ok\n" for n in self.GPT2_TESTS))
        code, out = self.run_gpu("--check", "gpt2", FAIL="prove")
        self.assertNotEqual(code, 0, out)
        code, out = self.run_gpu()
        self.assertNotIn("the check passed in an earlier run", out)
        with open(os.path.join(self.stand_in, "cargo.txt")) as f:
            tests = [ln for ln in f.read().split("\n") if ln.startswith("test ")]
        self.assertEqual(tests[-1], "test sm_89 test --release --locked --features cuda")

    def test_check_takes_gpt2_or_all(self):
        code, out = self.run_gpu("--check", "gemma3")
        self.assertEqual(code, 2, out)
        self.assertIn("--check takes gpt2 (or all, the default)", out)

    def test_sp1_is_tried_again_with_a_server_started_beforehand(self):
        code, out = self.run_gpu(SP1_FAILS="1")
        self.assertEqual(code, 0, out)
        self.assertIn("attempt 1 of SP1's proof failed (exit code 1)", out)
        self.assertIn("a GPU server was started beforehand; its socket is there", out)
        self.assertTrue(self.last(out).startswith("M20 GPU DONE ("), out)
        self.assertIn("results/sp1-full-2.txt", self.results())

    def test_a_second_run_makes_again_only_what_is_missing(self):
        code, out = self.run_gpu(FAIL="prove")
        self.stopped(out, "the full request was not proved (exit code 1)")
        code, out = self.run_gpu()
        self.assertEqual(code, 0, out)
        self.assertIn("SP1's set-up and the control were made by an earlier run of this script on this machine", out)
        self.assertIn("the check passed in an earlier run of this script on this machine", out)
        with open(os.path.join(self.stand_in, "m5-setup.txt")) as f:
            self.assertEqual(len(f.read().split("\n")[:-1]), 1)
        with open(os.path.join(self.stand_in, "cargo.txt")) as f:
            self.assertEqual(sum(1 for ln in f if ln.startswith("test ")), 1)

    def test_a_failure_ends_with_stopped_as_the_last_line_and_the_results_packed(self):
        cases = {
            "query": "a command failed (exit code 9) in the step last named above",   # no step names it: the trap
            "proof": "the smallest proof was not made and verified",
            "build": "crates/tensor-host did not build with the card's passes",
            "verify": "SP1's verifier did not accept the proof here",
        }
        for fail, want in cases.items():
            with self.subTest(fail=fail):
                for name in ("m20-results.tar", "results"):
                    path = os.path.join(self.bundle, name)
                    if os.path.isdir(path):
                        shutil.rmtree(path)
                    elif os.path.exists(path):
                        os.remove(path)
                code, out = self.run_gpu(FAIL=fail)
                self.assertNotEqual(code, 0, out)
                self.stopped(out, want)
                self.assertIn("results/bundle-sums.txt", self.results())

    def test_a_changed_file_of_the_bundle_stops_it_first(self):
        sums(self.bundle)
        with open(os.path.join(self.bundle, "commit.txt"), "a") as f:
            f.write("changed\n")
        out = subprocess.run(["bash", os.path.join(self.bundle, "m20-gpu.sh"), "--foreground"], capture_output=True,
                             text=True, timeout=60, env=self.env)
        self.assertEqual(out.returncode, 1, out.stdout)
        self.stopped(out.stdout, "a file of the bundle has another SHA-256")


class Files(unittest.TestCase):
    def test_the_scripts_parse(self):
        for name in ("m20-gpu.sh", "m20-bundle.sh", "m20-local.sh", "m20-paths.sh"):
            out = subprocess.run(["bash", "-n", os.path.join(ROOT, "scripts", name)], capture_output=True, text=True)
            self.assertEqual(out.returncode, 0, out.stderr)

    def test_every_path_of_the_lists_is_tracked(self):
        for array in ("M20_PATHS", "M20_M5_LEAVE_OUT"):
            for path in bash_array(array):
                self.assertTrue(tracked([path]), f"{array}: {path} names no tracked file")

    def test_the_archive_holds_what_the_run_builds_and_reads_and_no_document(self):
        files = tracked(bash_array("M20_PATHS"))
        kept = set(files)
        # every file the card's code and the host's include
        for name in files:
            if not name.startswith(("crates/tensor-card/", "crates/tensor-gpu/")) or name.endswith(".rs"):
                continue
            if not name.endswith((".cu", ".cuh", ".cpp", ".h", ".hpp")):
                continue
            with open(os.path.join(ROOT, name), encoding="utf-8") as f:
                for inc in re.findall(r'^\s*#\s*include\s+"([^"]+)"', f.read(), flags=re.M):
                    there = {os.path.normpath(os.path.join(base, inc)) for base in (
                        os.path.dirname(name), "crates/tensor-card/include", "crates/tensor-gpu/include")}
                    self.assertTrue(there & kept, f"{name} includes {inc}, which the bundle lacks")
        # every crate a manifest of the archive names by path, through a guest's symbolic links too
        for name in files:
            if not name.endswith("Cargo.toml") or not name.startswith("crates/"):
                continue
            with open(os.path.join(ROOT, name), encoding="utf-8") as f:
                for dep in re.findall(r'path\s*=\s*"([^"]+)"', f.read()):
                    target = os.path.normpath(os.path.join(os.path.dirname(name), dep))
                    if dep.endswith(".rs"):
                        self.assertIn(target, kept, f"{name}: {dep}")
                        continue
                    real = os.path.relpath(os.path.realpath(os.path.join(ROOT, target)), os.path.realpath(ROOT))
                    self.assertIn(real + "/Cargo.toml", kept, f"{name} depends on {dep}, which the bundle lacks")
                    if real != target:
                        self.assertIn(target, kept, f"{name}: the link {target} is not in the bundle")
                    self.assertTrue(any(f.startswith(real + "/src/") for f in kept), f"{real}'s code is missing")
        # every target a kept manifest declares ([[bin]], [[example]], [[test]], [[bench]]): cargo looks for its file
        # whenever it reads the manifest, even when it builds none of them (the build of M21's first run stopped there)
        for name in files:
            if not name.endswith("Cargo.toml"):
                continue
            with open(os.path.join(ROOT, name), "rb") as f:
                manifest = tomllib.load(f)
            base = os.path.dirname(name)
            package = manifest.get("package", {}).get("name")
            for kind, folder in (("bin", "src/bin"), ("example", "examples"), ("test", "tests"), ("bench", "benches")):
                for target in manifest.get(kind, []):
                    if "path" in target:
                        wanted = {target["path"]}
                    else:
                        wanted = {f"{folder}/{target['name']}.rs", f"{folder}/{target['name']}/main.rs"}
                        if kind == "bin" and target["name"] == package:
                            wanted.add("src/main.rs")
                    wanted = {os.path.normpath(os.path.join(base, w)) for w in wanted}
                    self.assertTrue(wanted & kept, f"{name} declares the {kind} {target['name']}, whose file the "
                                                   f"bundle lacks")
        # the top-level manifest, whose [workspace.package] crates/model inherits
        self.assertIn("Cargo.toml", kept)
        # every file a kept Rust source includes, and the files the card's tests read
        for name in files:
            if name.endswith(".rs"):
                with open(os.path.join(ROOT, name), encoding="utf-8") as f:
                    body = f.read()
                for inc in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"', body):
                    self.assertIn(os.path.normpath(os.path.join(os.path.dirname(name), inc)), kept, name)
                if name.startswith("crates/tensor-card/tests/"):
                    for fixture in re.findall(r'"(synth-[\w.-]+\.bin)"', body):
                        self.assertIn("tests/fixtures/" + fixture, kept, f"{name} reads {fixture}")
                    for request in re.findall(r'tests/requests/([\w.-]+\.txt)', body):
                        self.assertIn("tests/requests/" + request, kept, f"{name} reads {request}")
        # what scripts/m20-gpu.sh runs and reads from the archive: its commands, not its comments, and not
        # scripts/m5-gpu-run.sh, which it runs from the bundle of M5 inside this one
        with open(GPU, encoding="utf-8") as f:
            body = "".join(ln for ln in f if not ln.lstrip().startswith("#"))
        for path in set(re.findall(r"\b((?:scripts|tests|crates)/[\w./-]+)", body)):
            path = path.rstrip("./")
            if path.startswith("crates/") and "/target/" in path or path.endswith("/target"):
                continue
            if path == "scripts/m5-gpu-run.sh":
                continue
            if tracked([path]):
                self.assertTrue(any(f == path or f.startswith(path + "/") for f in kept),
                                f"scripts/m20-gpu.sh names {path}, which the bundle lacks")
        with open(os.path.join(ROOT, "scripts", "m5-gpu-setup.sh"), encoding="utf-8") as f:
            self.assertIn('source "$(dirname "${BASH_SOURCE[0]}")/env.sh"', f.read())
        self.assertIn("scripts/env.sh", kept)
        for name in files:
            self.assertFalse(name.endswith(".md") or name.split("/")[0] in ("docs", "plan", "research", "model"),
                             name)
            self.assertNotIn("/cuda/stub/", name)              # the stand-ins of NVIDIA's headers stay here

    def test_what_the_bundle_of_m5_leaves_out_is_named_by_nothing_it_builds_or_runs(self):
        left_out = bash_array("M20_M5_LEAVE_OUT")
        gone = lambda path: any(path == p or path.startswith(p + "/") for p in left_out)      # noqa: E731
        kept = [f for f in tracked(["."]) if not gone(f)]
        for must in ("scripts/env.sh", "scripts/install-protoc.sh", "scripts/m5-gpu-setup.sh", "scripts/m5-gpu-run.sh",
                     "Cargo.toml", "Cargo.lock", "crates/sp1/Cargo.toml", "crates/sp1/Cargo.lock",
                     "crates/verifier/program.txt", "crates/verifier-gemma3/program.txt",
                     "tests/fixtures/synth-c.bin", "tests/fixtures/synth-c.greedy.txt"):
            self.assertIn(must, kept)
        for leave in ("crates/tensor-card", "tests/m20", "scripts/m20-gpu.sh", "scripts/m20-paths.sh"):
            self.assertTrue(gone(leave), leave)
        for name in kept:
            if not name.endswith("Cargo.toml") or not name.startswith("crates/"):
                continue
            with open(os.path.join(ROOT, name), encoding="utf-8") as f:
                for dep in re.findall(r'path\s*=\s*"([^"]+)"', f.read()):
                    target = os.path.normpath(os.path.join(os.path.dirname(name), dep))
                    if dep.endswith(".rs"):
                        self.assertIn(target, kept, f"{name}: {dep}")
                        continue
                    real = os.path.relpath(os.path.realpath(os.path.join(ROOT, target)), os.path.realpath(ROOT))
                    self.assertIn(real + "/Cargo.toml", kept, f"{name} depends on {dep}, which is left out")
        for name in ("scripts/m5-gpu-setup.sh", "scripts/m5-gpu-run.sh"):
            with open(os.path.join(ROOT, name), encoding="utf-8") as f:
                body = "".join(ln for ln in f if not ln.lstrip().startswith("#"))
            for path in set(re.findall(r"\b((?:scripts|tests|crates|programs|patches|convert|model)/[\w./-]+)", body)):
                path = path.rstrip("./")
                if tracked([path]):
                    self.assertFalse(gone(path), f"{name} names {path}, which the bundle of M5 leaves out")


if __name__ == "__main__":
    unittest.main()
