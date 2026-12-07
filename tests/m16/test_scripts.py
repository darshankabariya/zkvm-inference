#!/usr/bin/env python3
"""Tests of the scripts of roadmap item 13's kit, on any machine: no card, no NVIDIA compiler, no network.

Run from anywhere: python3 -I tests/m16/test_scripts.py

- the three scripts are bash that parses (`bash -n`);
- scripts/m16-gpu.sh is rehearsed in a made-up bundle, laid out as scripts/m16-bundle.sh lays one out from the
  paths of scripts/m16-paths.sh, with stand-ins on PATH for nvidia-smi, nvcc, taskset and tar, a stand-in bench
  that prints made-up lines in the bench's formats, and made-up /proc and /sys files: the whole run ends with
  `M16 GPU DONE`, and the lines it saves make a record that model/m16_cards.py takes; with --with-sp1 and a
  made-up bundle of M5 whose two scripts are stand-ins, the smallest proof's line reaches the record and gives
  the control; a failure, with or without a step that names it, ends with `M16 GPU STOPPED` as the log's last
  line and with the results packed;
- the files of the bundle are those the run reads: every file the bench's code includes is packed, and what
  the bundle of M5 leaves out is named by none of the crates and scripts that SP1's smallest proof builds and
  runs.

Everything that stands in for a card, a compiler or a proof here was written by hand for these tests. Nothing in
this file is output of a real card or machine, and no number in it is a measurement. The rehearsal shows that
the script's steps follow one another and that its output is what the projection reads; it shows nothing about
nvcc, a card, or the bench on one.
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
import unittest
from contextlib import redirect_stdout

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
GPU = os.path.join(ROOT, "scripts", "m16-gpu.sh")
PATHS = os.path.join(ROOT, "scripts", "m16-paths.sh")
sys.path.insert(0, os.path.join(ROOT, "tests", "stage4"))
import test_m16_cards as made_up  # noqa: E402  (the made-up lines of the bench, and model/m16_cards.py as .m)

MADE_UP = made_up.MADE_UP
REAL_TAR = shutil.which("tar")

# Made up, in the forms of nvidia-smi (tests/m5/test_scripts.py has the same).
QUERY = "NVIDIA L40S, 46068 MiB, 570.124.06\n"
BOX = ("+-----------------------------------------------------------------------------+\n"
       "| NVIDIA-SMI 570.124.06    Driver Version: 570.124.06    CUDA Version: 12.8    |\n"
       "|-----------------------------------------+-----------------------------------+\n")

NVIDIA_SMI = r"""#!/usr/bin/env bash
# A stand-in for nvidia-smi, written for tests/m16/test_scripts.py. FAIL names the query it fails on.
case "$*" in
  "") [ "${FAIL:-}" = box ] && exit 9; cat "$STAND_IN/box.txt" ;;
  *"--query-gpu=name,memory.total,driver_version "*) [ "${FAIL:-}" = query ] && exit 9; cat "$STAND_IN/query.txt" ;;
  *"--query-gpu=compute_cap "*) [ "${FAIL:-}" = cap ] && exit 9; echo "${CAP:-8.9}" ;;
  *"--query-gpu=name,compute_cap,"*)
     [ "${FAIL:-}" = fields ] && { echo "Field is not a valid field to query."; exit 2; }
     echo "name, compute_cap, memory.total [MiB]"; echo "NVIDIA L40S, 8.9, 46068 MiB" ;;
  *) echo "stand-in nvidia-smi: unexpected arguments: $*" >&2; exit 3 ;;
esac
"""
NVCC = r"""#!/usr/bin/env bash
# A stand-in for nvcc: its "bench" prints the made-up lines of the mode asked for, with that mode's exit code.
if [ "$1" = "--version" ]; then
  echo "nvcc: a stand-in"; echo "Cuda compilation tools, release 12.8, a stand-in"; echo "Build stand-in"; exit 0
fi
[ "${FAIL:-}" = nvcc ] && { echo "bench.cu: error: a stand-in's error"; exit 1; }
out=""; src=""
while [ "$#" -gt 0 ]; do
  case "$1" in -o) out="$2"; shift ;; *.cu) src="$1" ;; esac
  shift
done
[ -f "$src" ] && [ -f crates/tensor-gpu/include/zk/host_ref.hpp ] ||
  { echo "the bench's code is not here" >&2; exit 1; }
{
  echo '#!/usr/bin/env bash'
  echo 'cat "$STAND_IN/bench-$1.txt"'
  echo 'exit "$(cat "$STAND_IN/bench-$1.code" 2>/dev/null || echo 0)"'
} > "$out"
chmod +x "$out"
"""
TASKSET = r"""#!/usr/bin/env bash
# A stand-in for taskset.
echo "$1 $2" >> "$STAND_IN/taskset.txt"
shift 2
exec "$@"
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
echo "SET UP. Next: scripts/m5-gpu-run.sh"
"""
M5_RUN = r"""#!/usr/bin/env bash
# A stand-in for scripts/m5-gpu-run.sh: the lines of the smallest proof, made up.
echo "RUN label=q28 request=$1 args=$*"
[ "${FAIL:-}" = proof ] && { echo "FAILED: a stand-in's failure"; exit 1; }
echo "{line}"
echo "VERIFIED"
echo "GPU RUN DONE"
"""


def bash_array(name):
    """An array of scripts/m16-paths.sh."""
    out = subprocess.run(["bash", "-c", f'source "$1"; printf "%s\\n" "${{{name}[@]}}"', "-", PATHS],
                         capture_output=True, text=True, check=True)
    return out.stdout.split()


def tracked(paths):
    """The tracked files under `paths`, as `git archive` would pack them (files added to the index count)."""
    out = subprocess.run(["git", "ls-files", "--"] + paths, capture_output=True, text=True, check=True, cwd=ROOT)
    return out.stdout.split("\n")[:-1]


def sums(folder):
    """SHA256SUMS of a bundle's own files: those at its top, as the bundle scripts lay one out, and requests/."""
    lines = []
    for name in sorted(os.listdir(folder)):
        path = os.path.join(folder, name)
        if os.path.isfile(path) and name not in ("SHA256SUMS", "m16-results.tar", "m16-gpu.log"):
            with open(path, "rb") as fh:
                lines.append(f"{hashlib.sha256(fh.read()).hexdigest()}  {name}\n")
    with open(os.path.join(folder, "SHA256SUMS"), "w", encoding="ascii") as fh:
        fh.writelines(lines)


def script(path, text):
    with open(path, "w", encoding="ascii") as f:
        f.write(text)
    os.chmod(path, os.stat(path).st_mode | stat.S_IXUSR)


class Rehearsal(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.folder = self.tmp.name
        self.bundle = os.path.join(self.folder, "m16-bundle")
        self.stand_in = os.path.join(self.folder, "stand-in")
        self.bin = os.path.join(self.folder, "bin")
        for d in (self.bundle, self.stand_in, self.bin):
            os.makedirs(d)
        # the bundle, as scripts/m16-bundle.sh lays it out: the paths of M16_BENCH_PATHS, from the working tree
        files = tracked(bash_array("M16_BENCH_PATHS"))
        self.assertIn("crates/tensor-gpu/cuda/bench.cu", files)
        with tarfile.open(os.path.join(self.bundle, "repo.tar"), "w") as tar:
            for name in files:
                tar.add(os.path.join(ROOT, name), arcname="zkvm-inference/" + name)
        shutil.copy(GPU, os.path.join(self.bundle, "m16-gpu.sh"))
        with open(os.path.join(self.bundle, "commit.txt"), "w") as f:
            f.write("0" * 40 + "\n")
        # the stand-ins
        script(os.path.join(self.bin, "nvidia-smi"), NVIDIA_SMI)
        script(os.path.join(self.bin, "nvcc"), NVCC)
        script(os.path.join(self.bin, "taskset"), TASKSET)
        script(os.path.join(self.bin, "tar"), TAR)
        for name, text in (("query.txt", QUERY), ("box.txt", BOX)):
            with open(os.path.join(self.stand_in, name), "w") as f:
                f.write(text)
        self.bench(*made_up.bench_outputs("NVIDIA L40S", 1e14))
        # /proc and /sys, made up: 16 CPUs, two of each of 8 cores (cpu n and cpu n + 8)
        proc, sysfs = os.path.join(self.folder, "proc"), os.path.join(self.folder, "sys")
        os.makedirs(os.path.join(proc, "self"))
        with open(os.path.join(proc, "self", "status"), "w") as f:
            f.write("Name:\tbash\nCpus_allowed_list:\t0-15\n")
        with open(os.path.join(proc, "cpuinfo"), "w") as f:
            f.write("processor\t: 0\nmodel name\t: Stand-in CPU\n")
        for cpu in range(16):
            at = os.path.join(sysfs, "devices", "system", "cpu", f"cpu{cpu}", "topology")
            os.makedirs(at)
            for name, value in (("physical_package_id", 0), ("core_id", cpu % 8)):
                with open(os.path.join(at, name), "w") as f:
                    f.write(f"{value}\n")
        self.env = dict(os.environ, PATH=self.bin + os.pathsep + os.environ["PATH"], STAND_IN=self.stand_in,
                        REAL_TAR=REAL_TAR, M16_PROC=proc, M16_SYS=sysfs)

    def tearDown(self):
        self.tmp.cleanup()

    def bench(self, info, check, time, check_code=0):
        for mode, lines in (("info", info), ("check", check), ("time", time)):
            with open(os.path.join(self.stand_in, f"bench-{mode}.txt"), "w") as f:
                f.write("\n".join(lines) + "\n")
        with open(os.path.join(self.stand_in, "bench-check.code"), "w") as f:
            f.write(f"{check_code}\n")

    def with_m5_bundle(self, seconds="2.000"):
        """A made-up bundle of M5 inside this one: its two scripts are stand-ins."""
        m5 = os.path.join(self.folder, "m5-bundle")
        scripts = os.path.join(self.folder, "m5-repo", "zkvm-inference", "scripts")
        os.makedirs(m5)
        os.makedirs(scripts)
        script(os.path.join(scripts, "m5-gpu-setup.sh"), M5_SETUP)
        script(os.path.join(scripts, "m5-gpu-run.sh"),
               M5_RUN.replace("{line}", made_up.SMALLEST_LINE.format(seconds=seconds)))
        with tarfile.open(os.path.join(m5, "repo.tar"), "w") as tar:
            tar.add(os.path.join(self.folder, "m5-repo", "zkvm-inference"), arcname="zkvm-inference")
        sums(m5)
        with tarfile.open(os.path.join(self.bundle, "m5-bundle.tar"), "w") as tar:
            tar.add(m5, arcname="m5-bundle")

    def run_gpu(self, *args, **env):
        sums(self.bundle)
        out = subprocess.run(["bash", os.path.join(self.bundle, "m16-gpu.sh"), "--foreground"] + list(args),
                             capture_output=True, text=True, timeout=120, env=dict(self.env, **env))
        return out.returncode, out.stdout + out.stderr

    def results(self):
        with tarfile.open(os.path.join(self.bundle, "m16-results.tar")) as tar:
            return {m.name: tar.extractfile(m).read().decode() for m in tar.getmembers()
                    if m.isreg() and not os.path.basename(m.name).startswith("._")}

    def record(self, results, name="NVIDIA L40S"):
        """A record's section from the results, as its header says a record is written."""
        text = MADE_UP + f"\n# M16, made up\n\n## Card 1: {name}\n\n```\n"
        for part in ("results/info.txt", "results/check.txt", "results/time.txt"):
            text += results[part]
        if "results/sp1-smallest.log" in results:
            text += "".join(ln + "\n" for ln in results["results/sp1-smallest.log"].splitlines()
                            if ln.startswith("RESULT prove"))
        path = os.path.join(self.folder, "record.md")
        with open(path, "w") as f:
            f.write(text + "```\n")
        return path

    def projection(self, path):
        out = io.StringIO()
        with redirect_stdout(out):
            self.assertEqual(made_up.m.main([path]), 0)
        return out.getvalue()

    def test_the_whole_run_ends_done_and_its_results_make_a_record(self):
        code, out = self.run_gpu()
        self.assertEqual(code, 0, out)
        self.assertTrue(out.strip().splitlines()[-1].startswith("M16 GPU DONE ("), out)
        self.assertNotIn("STOPPED", out)
        self.assertIn("ACCEPTED: 1 card(s)", out)
        self.assertIn('CPUS n=15 list=0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 allowed=16 model="Stand-in CPU"', out)
        with open(os.path.join(self.stand_in, "taskset.txt")) as f:
            self.assertEqual(f.read().split("\n")[:-1], ["-c 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14"] * 3)
        results = self.results()
        self.assertEqual(sorted(results), [f"results/{n}" for n in (
            "build.txt", "bundle-sums.txt", "card.txt", "check.txt", "cpus.txt", "decide.txt", "info.txt",
            "nvcc.txt", "query.txt", "time.txt")])
        self.assertIn("-arch=sm_89", results["results/build.txt"])
        self.assertIn("TIME exit=0", results["results/time.txt"])
        text = self.projection(self.record(results))
        self.assertIn("-- GPT-2 124M on this L40S", text)
        self.assertIn("the bench's 4 checks passed on it", text)
        self.assertIn("NO CONTROL", text)                  # no smallest proof was made in this run

    def test_fewer_cpus_than_one_of_each_core_takes_one_of_each(self):
        code, out = self.run_gpu("--cpus", "4", "--reps", "7")
        self.assertEqual(code, 0, out)
        self.assertIn("CPUS n=4 list=0,1,2,3 allowed=16", out)
        code, out = self.run_gpu("--cpus", "17")
        self.assertEqual(code, 1, out)
        self.assertTrue(out.strip().splitlines()[-1].startswith("M16 GPU STOPPED: 17 CPUs asked for"), out)

    def test_with_sp1_the_smallest_proof_reaches_the_record_and_is_the_control(self):
        self.with_m5_bundle("2.000")
        code, out = self.run_gpu("--with-sp1")
        self.assertEqual(code, 0, out)
        self.assertTrue(out.strip().splitlines()[-1].startswith("M16 GPU DONE ("), out)
        self.assertIn("SET UP", out)
        results = self.results()
        self.assertIn("results/sp1-setup.log", results)
        self.assertIn("args=smallest --foreground --cpus 15 --label q28", results["results/sp1-smallest.log"])
        text = self.projection(self.record(results))
        self.assertNotIn("NO CONTROL", text)
        self.assertIn(f"SP1's smallest proof took 2.000 s on this machine, {2.0 / made_up.SMALLEST_M12:.3f} times",
                      text)

    def test_with_sp1_and_no_bundle_of_m5_or_a_failed_proof_it_stops(self):
        code, out = self.run_gpu("--with-sp1")
        self.assertEqual(code, 1, out)
        self.assertIn("M16 GPU STOPPED: --with-sp1 needs the bundle", out.strip().splitlines()[-1])
        self.assertIn("results/time.txt", self.results())  # the bench's times are kept all the same
        self.with_m5_bundle()
        code, out = self.run_gpu("--with-sp1", FAIL="proof")
        self.assertEqual(code, 1, out)
        self.assertIn("M16 GPU STOPPED: the smallest proof was not made and verified", out.strip().splitlines()[-1])

    def test_a_failure_ends_with_stopped_as_the_last_line_and_the_results_packed(self):
        cases = {
            # no step names these: the trap does
            "query": "M16 GPU STOPPED: a command failed (exit code 9) in the step last named above",
            "box": "M16 GPU STOPPED: a command failed (exit code 9) in the step last named above",
            # a step names these
            "cap": "M16 GPU STOPPED: nvidia-smi did not give the card's compute capability",
            "nvcc": "M16 GPU STOPPED: the bench did not build",
        }
        for fail, want in cases.items():
            with self.subTest(fail=fail):
                if os.path.exists(os.path.join(self.bundle, "m16-results.tar")):
                    os.remove(os.path.join(self.bundle, "m16-results.tar"))
                code, out = self.run_gpu(FAIL=fail)
                self.assertNotEqual(code, 0, out)
                last = out.strip().splitlines()[-1]
                self.assertTrue(last.startswith(want), out)
                self.assertNotIn("M16 GPU DONE", out)
                self.assertEqual(out.count("M16 GPU STOPPED"), 1, out)
                self.assertIn("results/bundle-sums.txt", self.results())

    def test_a_field_the_driver_does_not_know_does_not_stop_the_run(self):
        code, out = self.run_gpu(FAIL="fields")
        self.assertEqual(code, 0, out)
        self.assertIn("NOTE: nvidia-smi did not answer the query", out)
        self.assertTrue(out.strip().splitlines()[-1].startswith("M16 GPU DONE ("), out)

    def test_another_card_a_failed_check_or_a_changed_file_stops_before_any_time(self):
        code, out = self.run_gpu(CAP="8.6")
        self.assertEqual(code, 1, out)
        self.assertIn("M16 GPU STOPPED: compute capability '86'", out.strip().splitlines()[-1])
        self.bench(*made_up.bench_outputs("NVIDIA L40S", 1e14, failed=True), check_code=1)
        code, out = self.run_gpu()
        self.assertEqual(code, 1, out)
        self.assertIn("CHECKS FAILED: 1 failed", out)
        self.assertIn("M16 GPU STOPPED: the bench's check did not pass (exit code 1): no times are taken",
                      out.strip().splitlines()[-1])
        results = self.results()
        self.assertIn("results/check.txt", results)
        self.assertNotIn("results/time.txt", results)
        sums(self.bundle)
        with open(os.path.join(self.bundle, "commit.txt"), "a") as f:
            f.write("changed\n")
        out = subprocess.run(["bash", os.path.join(self.bundle, "m16-gpu.sh"), "--foreground"], capture_output=True,
                             text=True, timeout=120, env=self.env)
        self.assertEqual(out.returncode, 1, out.stdout)
        self.assertIn("M16 GPU STOPPED: a file of the bundle has another SHA-256", out.stdout.strip().splitlines()[-1])


class Files(unittest.TestCase):
    def test_the_scripts_parse(self):
        for name in ("m16-gpu.sh", "m16-bundle.sh", "m16-local.sh", "m16-paths.sh", "m5-bundle.sh"):
            out = subprocess.run(["bash", "-n", os.path.join(ROOT, "scripts", name)], capture_output=True, text=True)
            self.assertEqual(out.returncode, 0, out.stderr)

    def test_every_path_of_the_lists_is_tracked(self):
        for array in ("M16_BENCH_PATHS", "M16_M5_LEAVE_OUT"):
            for path in bash_array(array):
                self.assertTrue(tracked([path]), f"{array}: {path} names no tracked file")

    def test_the_bench_archive_holds_the_code_it_includes_and_no_document(self):
        files = tracked(bash_array("M16_BENCH_PATHS"))
        code = [f for f in files if f.startswith("crates/tensor-gpu/")]
        self.assertTrue(code)
        for name in code:
            with open(os.path.join(ROOT, name), encoding="utf-8") as f:
                for inc in re.findall(r'^\s*#\s*include\s+"([^"]+)"', f.read(), flags=re.M):
                    there = [os.path.normpath(os.path.join(base, inc))
                             for base in (os.path.dirname(name), "crates/tensor-gpu/include")]
                    self.assertTrue(set(there) & set(files), f"{name} includes {inc}, which the bundle lacks")
        for name in files:
            self.assertFalse(name.endswith(".md") or name.split("/")[0] in ("docs", "plan", "research", "model"),
                             name)
        # what scripts/m16-gpu.sh runs and builds from the archive
        with open(GPU, encoding="utf-8") as f:
            body = f.read()
        for command, needs in (('scripts/m5-gpu-setup.sh --decide "$RES/query.txt"', "scripts/m5-gpu-setup.sh"),
                               ("-Icrates/tensor-gpu/include crates/tensor-gpu/cuda/bench.cu",
                                "crates/tensor-gpu/cuda/bench.cu")):
            self.assertIn(command, body)
            self.assertIn(needs, files)
        with open(os.path.join(ROOT, "scripts", "m5-gpu-setup.sh"), encoding="utf-8") as f:
            self.assertIn('source "$(dirname "${BASH_SOURCE[0]}")/env.sh"', f.read())
        self.assertIn("scripts/env.sh", files)

    def test_what_the_bundle_of_m5_leaves_out_is_named_by_nothing_it_builds_or_runs(self):
        left_out = bash_array("M16_M5_LEAVE_OUT")
        gone = lambda path: any(path == p or path.startswith(p + "/") for p in left_out)      # noqa: E731
        kept = [f for f in tracked(["."]) if not gone(f)]
        for must in ("scripts/env.sh", "scripts/install-protoc.sh", "scripts/m5-gpu-setup.sh", "scripts/m5-gpu-run.sh",
                     "Cargo.toml", "Cargo.lock", "crates/sp1/Cargo.toml", "crates/sp1/Cargo.lock",
                     "crates/verifier/program.txt", "crates/verifier-gemma3/program.txt",
                     "tests/fixtures/synth-c.bin", "tests/fixtures/synth-c.greedy.txt"):
            self.assertIn(must, kept)
        # every crate a kept manifest names by path is kept
        for name in kept:
            if not name.endswith("Cargo.toml") or not name.startswith("crates/"):
                continue
            with open(os.path.join(ROOT, name), encoding="utf-8") as f:
                for dep in re.findall(r'path\s*=\s*"([^"]+)"', f.read()):
                    target = os.path.normpath(os.path.join(os.path.dirname(name), dep))
                    if dep.endswith(".rs"):
                        self.assertIn(target, kept, f"{name}: {dep}")
                        continue
                    # a guest reaches a crate through a symbolic link in its own folder: the link and the crate
                    real = os.path.relpath(os.path.realpath(os.path.join(ROOT, target)), os.path.realpath(ROOT))
                    self.assertIn(real + "/Cargo.toml", kept, f"{name} depends on {dep}, which is left out")
                    if real != target:
                        self.assertIn(target, kept, f"{name}: the link {target} is left out")
        # every tracked path the two scripts of the machine name is kept
        for name in ("scripts/m5-gpu-setup.sh", "scripts/m5-gpu-run.sh"):
            with open(os.path.join(ROOT, name), encoding="utf-8") as f:
                body = "".join(ln for ln in f if not ln.lstrip().startswith("#"))
            for path in set(re.findall(r"\b((?:scripts|tests|crates|programs|patches|convert|model)/[\w./-]+)", body)):
                path = path.rstrip("./")
                if tracked([path]):
                    self.assertFalse(gone(path), f"{name} names {path}, which the bundle of M5 leaves out")
        # and nothing that is left out is a part of the build: no kept Rust source includes a file from it
        for name in kept:
            if name.endswith(".rs") and name.startswith("crates/"):
                with open(os.path.join(ROOT, name), encoding="utf-8") as f:
                    for inc in re.findall(r'include_(?:str|bytes)!\(\s*"([^"]+)"', f.read()):
                        target = os.path.normpath(os.path.join(os.path.dirname(name), inc))
                        self.assertFalse(gone(target), f"{name} includes {inc}, which is left out")


if __name__ == "__main__":
    unittest.main()
