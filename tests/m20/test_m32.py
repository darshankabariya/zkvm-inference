#!/usr/bin/env python3
"""Tests of scripts/m32-gpu.sh (milestone M32), on any machine: no card, no NVIDIA compiler, no network.

Run from anywhere: python3 -I tests/m20/test_m32.py

- the script is bash that parses (`bash -n`);
- it is rehearsed in a made-up bundle, laid out as scripts/m20-bundle.sh lays one out, with the stand-ins of
  tests/m20/test_scripts.py, the real scripts/m20-gpu.sh of this commit inside it, a made-up bundle of M27's build
  whose scripts/m20-gpu.sh is a stand-in, made-up inputs (the weights files, the laptop's proofs of 16 + 16 tokens, the
  folders the serving loads), and a stand-in for vLLM's environment: the whole run ends with `M32 GPU DONE`, its
  steps in the order of milestone M32, each model's proofs made with its own description, every model served at the
  two levels of concurrency on requests of 512 + 512 tokens only; a proof of 16 + 16 tokens that is not the laptop's
  stops it before that model's full request; a changed input stops it before anything; a second bundle of another
  commit stops it; a failed serving is printed and the run goes on; a second run makes again only what is not done;
- what the script reads from the archive is in it: every script, request and description it names.

Everything that stands in for a card, a compiler, a build, a proof or a serving run here was written by hand for these
tests. Nothing in this file is output of a real card or machine, and no number in it is a measurement.
"""

import hashlib
import os
import re
import subprocess
import sys
import tarfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import test_scripts as kit  # noqa: E402  (the stand-ins and the bundle of tests/m20/test_scripts.py)

ROOT = kit.ROOT
M32 = os.path.join(ROOT, "scripts", "m32-gpu.sh")
M27_COMMIT = "a7ec9be89108ee4592e7779df35803e23151b005"

# The stand-in `tensor` of tests/m20/test_scripts.py, with the CPU prover's two commands; a proof's bytes name the
# request and the description it was made with, so that a proof made with another description is another proof.
TENSOR = r"""#!/usr/bin/env bash
# A stand-in for the command `tensor` built with the card's passes, for scripts/m32-gpu.sh.
desc="$(basename "${DESCRIPTION:-default}")"
case "$1" in
  model-program) cat "$STAND_IN/model-program.txt" ;;
  model-root)
    [ -f "$2" ] || { echo "no weights" >&2; exit 1; }
    echo "a stand-in's R" > "$2.r"
    echo "model-root $(basename "$2") $desc" >> "$STAND_IN/calls.txt"
    echo "RESULT model_root R=$(printf '5%.0s' $(seq 64)) file_bytes=1 log_n=27 columns=8 streamed=yes commit_s=1.000 peak_rss_MB=1.0 saved=$2.r" ;;
  model-prove)
    [ -f "$2" ] && [ -f "$3" ] || { echo "no weights or request" >&2; exit 1; }
    echo "model-prove $(basename "$3") $4 $desc" >> "$STAND_IN/calls.txt"
    echo "a stand-in's proof of $(basename "$3") with $desc" > "$5"; echo "a stand-in's claim of $(basename "$3")" > "$6"
    echo "RESULT model_prove T=32 piece=$4 request_s=1.000 R_from=saved"
    echo "RESULT model_claim T=32 piece=$4 accepted=yes reply_equal_request=yes" ;;
  card-prove)
    [ "${FAIL:-}" = prove ] && { echo "Error: a stand-in's failure"; exit 1; }
    [ -f "$2" ] && [ -f "$3" ] || { echo "no weights or request" >&2; exit 1; }
    echo "card-prove $(basename "$3") $4 $desc" >> "$STAND_IN/calls.txt"
    echo "$4" > "$STAND_IN/piece.txt"
    echo "${*:7}" >> "$STAND_IN/options.txt"
    echo "a stand-in's proof of $(basename "$3") with $desc" > "$5"; echo "a stand-in's claim of $(basename "$3")" > "$6"
    grep -E '^RESULT card_(witness|phase|host|prove|claim) ' "$STAND_IN/card.txt" ;;
  card-sp1-prove)
    echo "card-sp1-prove $(basename "$2") $desc ${CUDA_VISIBLE_DEVICES:-none}" >> "$STAND_IN/calls.txt"
    [ "$6" = cuda ] || { echo "not on the card" >&2; exit 1; }
    echo "a stand-in's SP1 proof" > "$5"
    grep -E '^RESULT card_sp1_(client|prove) ' "$STAND_IN/card.txt" ;;
  card-sp1-verify)
    echo "card-sp1-verify $(basename "$2") $desc" >> "$STAND_IN/calls.txt"
    [ "${REFUSE:-}" = "$desc" ] && { echo "RESULT card_sp1_verify verdict=REFUSED"; exit 1; }
    grep -E '^RESULT card_sp1_verify ' "$STAND_IN/card.txt" ;;
  *) echo "stand-in tensor: unexpected arguments: $*" >&2; exit 3 ;;
esac
"""
# nvidia-smi of tests/m20/test_scripts.py, with the queries of scripts/m32-gpu.sh: the samples, a second apart, and
# the memory in use.
NVIDIA_SMI = kit.NVIDIA_SMI.replace(
    '  *) echo "stand-in nvidia-smi: unexpected arguments',
    '  *"--query-gpu=timestamp,utilization.gpu,memory.used "*)\n'
    '     while :; do echo "2026/12/13 00:00:00.000, 0 %, 0 MiB"; sleep 1; done ;;\n'
    '  *"--query-gpu=memory.used,utilization.gpu "*) echo "0 MiB, 0 %" ;;\n'
    '  *) echo "stand-in nvidia-smi: unexpected arguments')
# vLLM's environment: python answers that vLLM 0.11.0 is there, fetches GPT-2 124M's files, and serves.
PYTHON = r"""#!/usr/bin/env bash
# A stand-in for the python of vLLM's environment.
if [ "$1" = -c ]; then
  case "$2" in
    *"import sys, vllm"*) exit 0 ;;
    *snapshot_download*) d="$STAND_IN/gpt2-snapshot"; mkdir -p "$d"; echo "made-up weights" > "$d/model.safetensors"
                         echo "GPT2_DIR $d" ;;
    *) echo "stand-in python: unexpected program" >&2; exit 3 ;;
  esac
  exit 0
fi
prog="$(basename "$1")"; shift
echo "$prog $*" >> "$STAND_IN/serve.txt"
s=0; dir=""; prev=""
for a in "$@"; do
  [ "$prev" = --max-num-seqs ] && s="$a"; [ "$prev" = --model-dir ] && dir="$a"; prev="$a"
done
echo "VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0 cuda=12.8 (a stand-in)"
[ -n "${SERVE_FAILS:-}" ] && [ "$(basename "$dir")" = "$SERVE_FAILS" ] && { echo "Traceback: a stand-in's failure"; exit 1; }
echo "RESULT full-load n=512 max_num_seqs=$s run=1 requests=2048 reply_tokens=1048576 wall_s=1.000 reply_tokens_per_s=1.0 gpu_s_per_reply=4.8828e-04"
echo "SUMMARY single n=512 runs=5 mean_wall_s=0.1000 min_wall_s=0.1000 max_wall_s=0.1000"
echo "SERVE DONE"
"""
PIP = r"""#!/usr/bin/env bash
# A stand-in for the pip of vLLM's environment.
[ "$1" = list ] && printf 'torch 2.8.0\ntransformers 4.57.6\nvllm 0.11.0\n'
exit 0
"""
LOGGED = r"""#!/usr/bin/env bash
# A stand-in that only notes its call ({name}): a real one here could stop a process of this machine.
echo "{name} $*" >> "$STAND_IN/calls.txt"
exit 1
"""
# M27's scripts/m20-gpu.sh, a stand-in: its results, and its last line.
M27_GPU = r"""#!/usr/bin/env bash
# A stand-in for M27's scripts/m20-gpu.sh.
cd "$(dirname "$0")"
echo "m27 $*" >> "$STAND_IN/calls.txt"
mkdir -p results
echo "RESULT card_prove made up by M27's stand-in" > results/full.txt
[ "${FAIL:-}" = m27 ] && { echo "M20 GPU STOPPED: a stand-in's failure"; exit 1; }
echo "M20 GPU DONE (a stand-in)"
"""


def sha_file(path):
    with open(path, "rb") as f:
        return hashlib.sha256(f.read()).hexdigest()


def sums_of(folder, name="SHA256SUMS"):
    """A SHA256SUMS over every file under folder, as sha256sum -c reads it."""
    lines = []
    for at, _, files in os.walk(folder):
        for f in files:
            rel = os.path.relpath(os.path.join(at, f), folder)
            if rel != name:
                lines.append(f"{sha_file(os.path.join(at, f))}  {rel}\n")
    kit.write(os.path.join(folder, name), "".join(sorted(lines, key=lambda ln: ln.split("  ", 1)[1])))


class Rehearsal(unittest.TestCase):
    setUp_kit = kit.Rehearsal.setUp
    tearDown = kit.Rehearsal.tearDown
    with_m5_bundle = kit.Rehearsal.with_m5_bundle

    def setUp(self):
        self.setUp_kit()
        kit.script(os.path.join(self.stand_in, "tensor"), TENSOR)
        kit.script(os.path.join(self.bin, "nvidia-smi"), NVIDIA_SMI)
        for name in ("pkill", "pgrep", "apt-get"):
            kit.script(os.path.join(self.bin, name), LOGGED.replace("{name}", name))
        import shutil
        shutil.copy(M32, os.path.join(self.bundle, "m32-gpu.sh"))
        self.venv = os.path.join(self.folder, "venv")
        os.makedirs(os.path.join(self.venv, "bin"))
        kit.script(os.path.join(self.venv, "bin", "python"), PYTHON)
        kit.script(os.path.join(self.venv, "bin", "pip"), PIP)
        self.inputs = os.path.join(self.folder, "m32-inputs")
        self.make_inputs()
        self.env.update(M32_TIME=os.path.join(self.bin, "time"), M32_VENV=self.venv,
                        M32_SERVER=os.path.join(self.stand_in, "server"),
                        M32_SOCKET=os.path.join(self.folder, "s32.sock"))

    def make_inputs(self, commit=M27_COMMIT, differ=None):
        """The inputs: M27's bundle, the two weights files, the laptop's proofs, the serving's folders, their sums."""
        import shutil
        if os.path.isdir(self.inputs):
            shutil.rmtree(self.inputs)
        m27 = os.path.join(self.folder, "m27", "m20-bundle")
        if os.path.isdir(m27):
            shutil.rmtree(m27)
        os.makedirs(m27)
        kit.write(os.path.join(m27, "commit.txt"), commit + "\n")
        kit.script(os.path.join(m27, "m20-gpu.sh"), M27_GPU)
        os.makedirs(os.path.join(self.inputs, "laptop"))
        with tarfile.open(os.path.join(self.inputs, "m27-bundle.tar"), "w") as tar:
            tar.add(m27, arcname="m20-bundle")
        for name in ("gemma3-int.bin", "llama3-1b-int.bin"):
            kit.write(os.path.join(self.inputs, name), f"a stand-in for {name}\n")
        for name, request, desc in (("gpt2", "gpt2-16x16.txt", "gpt2-124m.txt"),
                                    ("gemma3", "gemma3-16x16.txt", "gemma-3-270m.txt"),
                                    ("llama3", "llama3-1b-16x16.txt", "llama-3.2-1b.txt")):
            proof = f"a stand-in's proof of {request} with {desc}\n"
            if differ == name:
                proof = "another proof\n"
            kit.write(os.path.join(self.inputs, "laptop", f"{name}-16x16.proof"), proof)
            kit.write(os.path.join(self.inputs, "laptop", f"{name}-16x16.claim"), f"a stand-in's claim of {request}\n")
        for name in ("gemma3", "llama3"):
            folder = os.path.join(self.inputs, "serve", name)
            os.makedirs(folder)
            for f in ("model.safetensors", "config.json", "tokenizer.json", "tokenizer_config.json"):
                kit.write(os.path.join(folder, f), f"a stand-in for {name}'s {f}\n")
            sums_of(folder)
        sums_of(self.inputs)

    def run_m32(self, **env):
        kit.sums(self.bundle, skip=("SHA256SUMS", "m20-results.tar", "m20-gpu.log", "m32-results.tar", "m32-gpu.log"))
        out = subprocess.run(["bash", os.path.join(self.bundle, "m32-gpu.sh"), "--inputs", self.inputs, "--foreground"],
                             capture_output=True, text=True, timeout=300, env=dict(self.env, **env))
        return out.returncode, out.stdout + out.stderr

    def results(self):
        with tarfile.open(os.path.join(self.bundle, "m32-results.tar")) as tar:
            return {m.name: tar.extractfile(m).read().decode(errors="replace") for m in tar.getmembers()
                    if m.isreg() and not os.path.basename(m.name).startswith("._")}

    def calls(self):
        path = os.path.join(self.stand_in, "calls.txt")
        return open(path, encoding="utf-8").read().splitlines() if os.path.exists(path) else []

    def last(self, out):
        """The script's last line of its own: the line DONE or STOPPED (a command's error may come after it)."""
        return [ln for ln in out.splitlines() if ln.startswith("M32 GPU ")][-1]

    def stopped(self, out, why):
        last = self.last(out)
        self.assertTrue(last.startswith("M32 GPU STOPPED: " + why), out[-3000:])
        self.assertEqual(out.count("M32 GPU STOPPED"), 1, out[-3000:])
        self.assertNotIn("M32 GPU DONE", out)
        self.assertFalse(os.path.exists(os.path.join(self.bundle, "BUSY")))

    def test_the_whole_run_ends_done_in_the_order_of_m32(self):
        code, out = self.run_m32()
        self.assertEqual(code, 0, out[-3000:])
        self.assertTrue(self.last(out).startswith("M32 GPU DONE"), out[-3000:])
        self.assertFalse(os.path.exists(os.path.join(self.bundle, "BUSY")))
        r = self.results()
        for name in ("results/full.txt", "results/sp1-verify.txt", "results/check.txt", "results-m27/full.txt",
                     "results-m32/gpt2-root.txt", "results-m32/gpt2-16-cpu.txt", "results-m32/gpt2-16-card.txt",
                     "results-m32/gemma3-root.txt", "results-m32/gemma3-full.txt", "results-m32/gemma3-full.proof",
                     "results-m32/gemma3-full.sp1", "results-m32/gemma3-sp1-verify.txt", "results-m32/llama3-full.txt",
                     "results-m32/llama3-full.claim", "results-m32/llama3-sp1-1.txt", "results-m32/serve-setup.log",
                     "results-m32/serve-gpt2-float32-256.log", "results-m32/serve-gpt2-bfloat16-1024.log",
                     "results-m32/serve-gemma3-1024.log", "results-m32/serve-llama3-256.log",
                     "results-m32/gpu-samples.csv", "results-m32/inputs-sums.txt", "results-m32/same.txt"):
            self.assertIn(name, r)
        done = [ln.split()[2] for ln in r["results-m32/steps.txt"].splitlines() if ln.startswith("DONE ")]
        self.assertEqual(done, ["gpt2-main", "gpt2-extra", "gpt2-m27", "serve-setup", "serve-gpt2-float32",
                                "serve-gpt2-bfloat16", "gemma3", "serve-gemma3", "llama3", "serve-llama3"])
        self.assertEqual(r["results-m32/same.txt"].count("verdict=yes"), 4)
        self.assertNotIn("verdict=no", r["results-m32/same.txt"])
        calls = self.calls()
        # each model's proofs with its own description; the full requests at the piece of 2^28
        for line in ("model-root gemma3-int.bin gemma-3-270m.txt", "card-prove gemma3-512x512.txt 28 gemma-3-270m.txt",
                     "card-sp1-prove gemma3-int.bin gemma-3-270m.txt 0", "card-sp1-verify gemma3-int.bin gemma-3-270m.txt",
                     "model-root llama3-1b-int.bin llama-3.2-1b.txt",
                     "card-prove llama3-1b-512x512.txt 28 llama-3.2-1b.txt",
                     "card-prove llama3-1b-16x16.txt 22 llama-3.2-1b.txt",
                     "model-prove gpt2-16x16.txt 22 gpt2-124m.txt", "card-prove gpt2-512x512.txt 28 default"):
            self.assertIn(line, calls)
        self.assertLess(calls.index("card-prove llama3-1b-16x16.txt 22 llama-3.2-1b.txt"),
                        calls.index("card-prove llama3-1b-512x512.txt 28 llama-3.2-1b.txt"))
        self.assertIn(f"m27 --foreground --cpus 15 --piece 28", calls)
        # the serving: 512 + 512 only, both levels, GPT-2 124M in its two dtypes
        with open(os.path.join(self.stand_in, "serve.txt"), encoding="utf-8") as f:
            served = f.read().splitlines()
        self.assertEqual(len(served), 8, served)
        for line in served:
            self.assertIn("--sizes 512 --runs 3", line)
        self.assertEqual(sum("serve-gpt2-dtype.py" in ln and "--dtype float32" in ln for ln in served), 2)
        self.assertEqual(sum("serve-gpt2-dtype.py" in ln and "--dtype bfloat16" in ln for ln in served), 2)
        self.assertEqual(sum(ln.startswith("serve-gemma3.py") for ln in served), 2)
        self.assertEqual(sum(ln.startswith("serve-llama3.py") and "/serve/llama3 " in ln for ln in served), 2)
        for s in ("256", "1024"):
            self.assertEqual(sum(f"--max-num-seqs {s} " in ln for ln in served), 4)
        # the timed parts are bound to the CPUs of scripts/m20-gpu.sh's list (one of each core first) and timed
        with open(os.path.join(self.stand_in, "taskset.txt"), encoding="utf-8") as f:
            bound = f.read().splitlines()
        # scripts/m20-gpu.sh's full request and SP1's proof; GPT-2 124M's R and its 16 + 16 tokens by the CPU prover;
        # each other model's R, full request and SP1's proof
        self.assertEqual(len(bound), 2 + 2 + 3 + 3, bound)
        for line in bound:
            self.assertTrue(line.startswith("-c 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14 "), line)
        for name in ("gpt2-root", "gpt2-16-cpu", "gemma3-root", "gemma3-full", "gemma3-sp1-1", "llama3-root",
                     "llama3-full", "llama3-sp1-1"):
            self.assertIn("Maximum resident set size", r[f"results-m32/{name}.txt"], name)

    def test_a_proof_of_16_tokens_not_the_laptops_stops_it_before_the_full_request(self):
        self.make_inputs(differ="llama3")
        code, out = self.run_m32()
        self.assertNotEqual(code, 0)
        self.stopped(out, "llama3: the card's proof of 16 + 16 tokens and the CPU prover's made on the laptop: not the "
                          "same bytes")
        r = self.results()
        self.assertIn("results-m32/gemma3-full.txt", r)
        self.assertNotIn("results-m32/llama3-full.txt", r)
        self.assertNotIn("card-prove llama3-1b-512x512.txt 28 llama-3.2-1b.txt", self.calls())

    def test_the_cpu_prover_here_not_the_laptops_stops_it_before_the_other_models(self):
        self.make_inputs(differ="gpt2")
        code, out = self.run_m32()
        self.assertNotEqual(code, 0)
        self.stopped(out, "gpt2: the CPU prover's proof of 16 + 16 tokens here and the laptop's: not the same bytes")
        self.assertFalse(any(c.startswith("m27 ") or "gemma" in c for c in self.calls()))

    def test_a_changed_input_stops_it_before_anything(self):
        kit.write(os.path.join(self.inputs, "gemma3-int.bin"), "changed\n")
        code, out = self.run_m32()
        self.assertNotEqual(code, 0)
        self.stopped(out, "a file of the inputs has another SHA-256")
        self.assertEqual(self.calls(), [])
        self.assertNotIn("results/cpus.txt", self.results())

    def test_a_second_bundle_of_another_commit_stops_it(self):
        self.make_inputs(commit="0" * 40)
        code, out = self.run_m32()
        self.assertNotEqual(code, 0)
        self.stopped(out, "the second bundle is not of M27's commit")

    def test_a_failed_serving_is_printed_and_the_run_goes_on(self):
        code, out = self.run_m32(SERVE_FAILS="gemma3")
        self.assertEqual(code, 0, out[-3000:])
        self.assertIn("SERVING gemma3 failed at max_num_seqs 256", out)
        self.assertIn("SERVING gemma3: not served", out)
        self.assertIn("results-m32/llama3-sp1-verify.txt", self.results())

    def test_a_second_run_makes_again_only_what_is_not_done(self):
        code, out = self.run_m32(REFUSE="llama-3.2-1b.txt")
        self.assertNotEqual(code, 0)
        self.stopped(out, "llama3: SP1's verifier did not accept the proof here")
        first = self.calls()
        code, out = self.run_m32()
        self.assertEqual(code, 0, out[-3000:])
        again = self.calls()[len(first):]
        self.assertIn("card-prove llama3-1b-512x512.txt 28 llama-3.2-1b.txt", again)
        self.assertFalse(any("gemma" in c or c.startswith("m27 ") or "gpt2" in c for c in again), again)
        self.assertIn("GPT-2 124M by this commit's scripts/m20-gpu.sh was done by an earlier run", out)


class Files(unittest.TestCase):
    def test_the_script_parses(self):
        out = subprocess.run(["bash", "-n", M32], capture_output=True, text=True)
        self.assertEqual(out.returncode, 0, out.stderr)

    def test_what_it_reads_from_the_archive_is_in_it(self):
        kept = set(kit.tracked(kit.bash_array("M20_PATHS")))
        with open(M32, encoding="utf-8") as f:
            body = "".join(ln for ln in f if not ln.lstrip().startswith("#"))
        named = set(re.findall(r"\b((?:scripts|tests|descriptions)/[\w./-]+)", body))
        named |= {"scripts/" + p for p in re.findall(r"\b(serve-[\w-]+\.py)\b", body)}
        self.assertIn("scripts/serve-llama3.py", named)
        self.assertIn("descriptions/llama-3.2-1b.txt", named)
        for path in sorted(named):
            self.assertIn(path, kept, f"scripts/m32-gpu.sh names {path}, which the bundle lacks")
        self.assertIn("scripts/m32-gpu.sh", kit.bash_array("M20_M5_LEAVE_OUT"))
        with open(os.path.join(ROOT, "scripts", "m20-bundle.sh"), encoding="utf-8") as f:
            self.assertIn('cp scripts/m32-gpu.sh "$DIR/m32-gpu.sh"', f.read())


if __name__ == "__main__":
    unittest.main()
