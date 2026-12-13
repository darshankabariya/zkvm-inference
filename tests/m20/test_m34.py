#!/usr/bin/env python3
"""Tests of scripts/m34-gpu.sh and scripts/serve-ladder.py (milestone M34), on any machine: no card, no NVIDIA
compiler, no docker, no network.

Run from anywhere: python3 -I tests/m20/test_m34.py

- the script is bash that parses (`bash -n`);
- it is rehearsed in a made-up bundle, laid out as scripts/m20-bundle.sh lays one out, with the stand-ins of
  tests/m20/test_scripts.py and tests/m20/test_m32.py, the real scripts/m20-gpu.sh and scripts/serve-ladder.py of this
  commit inside it, a stand-in for docker and for vLLM 0.32.0's server, which answers the completions requests of
  scripts/serve-ladder.py on a port of this machine. By default (the maintainer's choice of 13 Dec 2026) the run proves
  GPT-2 124M with the card's check on GPT-2's tests alone, fetches GPT-2 124M's files with huggingface_hub alone and
  serves them in 32-bit floats by the benchmark's image, with the switch of its forward compatibility on a driver
  older than 580 and without it on 580, and ends with `M34 GPU DONE`; with --serve bfloat16,float32 --check all
  --extra --inputs it is M32's way for GPT-2 124M: every test of the check, R and the request of 16 + 16 tokens held
  to the laptop's proof, both servings. The ladder sends each batch whole, its c distinct prompts with a cache salt of
  its own, and starts the engine again at the top its capacity gives; an image that does not start, or is not pulled,
  gives way to vLLM 0.32.0 from PyPI; another dtype resolved, or a top that changes at the second start, is refused
  and nothing else is tried; a check on GPT-2's tests that did not run one of them stops it before any time; a proof
  of 16 + 16 tokens that is not the laptop's stops it before the serving; a changed input stops it before anything; a
  second run makes again only what is not done; options it does not know are refused;
- what the script reads from the archive is in it.

Everything that stands in for a card, a compiler, a build, a proof, docker or a serving engine here was written by hand
for these tests. Nothing in this file is output of a real card or machine, and no number in it is a measurement.
"""

import json
import os
import re
import shutil
import subprocess
import sys
import tarfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import test_m32 as m32t  # noqa: E402  (its stand-ins: tensor, vLLM 0.11.0's python and pip)
import test_scripts as kit  # noqa: E402  (the stand-ins and the bundle of tests/m20/test_scripts.py)

ROOT = kit.ROOT
M34 = os.path.join(ROOT, "scripts", "m34-gpu.sh")
LADDER = os.path.join(ROOT, "scripts", "serve-ladder.py")
COMMIT = "5df63a7203cdb9328d824a27b682e77c7b9928be"

# nvidia-smi of tests/m20/test_m32.py, with the driver's version (DRIVER, 570.211.01 unless set).
NVIDIA_SMI = m32t.NVIDIA_SMI.replace(
    '  *) echo "stand-in nvidia-smi: unexpected arguments',
    '  *"--query-gpu=driver_version "*) echo "${DRIVER:-570.211.01}" ;;\n'
    '  *) echo "stand-in nvidia-smi: unexpected arguments')
# vLLM 0.32.0's OpenAI-compatible server, a stand-in: it logs the two lines scripts/serve-ladder.py reads (the resolved
# configuration and the capacity), then answers /health and /v1/completions, each reply max_tokens zeros. CAP is the
# capacity in requests of the first start (--max-num-seqs 1024), CAP2 of a later one; ENGINE_DTYPE the dtype it
# resolves, if not the one asked for. Each request is noted in requests.jsonl.
ENGINE = r'''#!/usr/bin/env python3
"""A stand-in for vLLM 0.32.0's OpenAI-compatible server, written for tests/m20/test_m34.py."""
import http.server, json, os, sys
args = sys.argv[1:]
model, opts = args[0], dict(zip(args[1::2], args[2::2]))
seqs = int(opts["--max-num-seqs"])
cap = os.environ.get("CAP", "2.93") if seqs == 1024 else os.environ.get("CAP2", os.environ.get("CAP", "2.93"))
dtype = os.environ.get("ENGINE_DTYPE") or "torch." + opts["--dtype"]
print(f"INFO a stand-in: Initializing a V1 LLM engine (v0.32.0) with config: model='{model}', "
      f"tokenizer='{model}', dtype={dtype}, max_seq_len={opts['--max-model-len']}, kv_cache_dtype=auto", flush=True)
print(f"INFO a stand-in: GPU KV cache size: 3,000 tokens, Maximum concurrency for 1,024 tokens per request: {cap}x",
      flush=True)
with open(os.path.join(os.environ["STAND_IN"], "starts.txt"), "a") as f:
    f.write(" ".join(args) + "\n")

class H(http.server.BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def do_GET(self):
        self.send_response(200 if self.path == "/health" else 404)
        self.end_headers()

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
        prompts, n = body["prompt"], body["max_tokens"]
        with open(os.path.join(os.environ["STAND_IN"], "requests.jsonl"), "a") as f:
            f.write(json.dumps({"seqs": seqs, "model": body["model"], "c": len(prompts),
                                "lens": sorted({len(p) for p in prompts}), "distinct": len({tuple(p) for p in prompts}),
                                "max_tokens": n, "temperature": body["temperature"], "ignore_eos": body["ignore_eos"],
                                "salt": body.get("cache_salt")}) + "\n")
        doc = {"choices": [{"index": i, "token_ids": [0] * n, "finish_reason": "length"} for i in range(len(prompts))],
               "usage": {"completion_tokens": n * len(prompts)}}
        out = json.dumps(doc).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(out)))
        self.end_headers()
        self.wfile.write(out)

http.server.ThreadingHTTPServer((opts["--host"], int(opts["--port"])), H).serve_forever()
'''
# docker, a stand-in: pull and inspect answer for the benchmark's image (PULL_FAILS: the pull fails); run starts the
# stand-in server with what follows the image (IMAGE_FAILS: it stops at once, as a run without the card's runtime).
DOCKER = r"""#!/usr/bin/env bash
# A stand-in for docker, written for tests/m20/test_m34.py.
echo "docker $*" >> "$STAND_IN/calls.txt"
case "$1" in
  --version) echo "Docker version 0.0, a stand-in" ;;
  pull) [ -n "${PULL_FAILS:-}" ] && { echo "Error: a stand-in's failed pull"; exit 1; }; echo "pulled $2" ;;
  image)
    case "$*" in
      *.Id*) echo "IMAGE id=sha256:$(printf '1%.0s' $(seq 64)) digests=[\"$3\"]" ;;
      *.Config.Env*) printf 'PATH=/usr/bin\nVLLM_BUILD_COMMIT=%s\nCUDA_VERSION=13.0.2\nVLLM_ENABLE_CUDA_COMPATIBILITY=0\n' \
                       "${IMAGE_COMMIT:-5df63a7203cdb9328d824a27b682e77c7b9928be}" ;;
    esac ;;
  rm|stop) exit 0 ;;
  run)
    [ -n "${IMAGE_FAILS:-}" ] && { echo "docker: Error response from daemon: a stand-in's failure"; exit 125; }
    shift
    while [ "$#" -gt 0 ] && [ "${1#vllm/vllm-openai@}" = "$1" ]; do shift; done
    shift
    exec python3 "$STAND_IN/engine" "$@" ;;
  *) echo "stand-in docker: unexpected arguments: $*" >&2; exit 3 ;;
esac
"""
# vLLM 0.32.0 from PyPI, a stand-in: `vllm serve DIR ...` starts the stand-in server; the environment it was given is
# noted.
VLLM = r"""#!/usr/bin/env bash
# A stand-in for the command vllm of vLLM 0.32.0 in its own environment.
echo "vllm $* compat=${VLLM_ENABLE_CUDA_COMPATIBILITY:-unset} path=${VLLM_CUDA_COMPATIBILITY_PATH:-unset}" >> "$STAND_IN/calls.txt"
[ "$1" = serve ] || exit 3
shift
exec python3 "$STAND_IN/engine" "$@"
"""


# The python and the pip of the serving's environment: M32's, and huggingface_hub at M32's version (the files' set-up
# of a run that serves nothing in bfloat16).
PYTHON = m32t.PYTHON.replace('    *"import sys, vllm"*) exit 0 ;;',
                             '    *"import sys, vllm"*) exit 0 ;;\n    *"huggingface_hub as h"*) exit 0 ;;')
PIP = m32t.PIP.replace("printf 'torch 2.8.0\\ntransformers 4.57.6\\nvllm 0.11.0\\n'",
                       "printf 'huggingface_hub 0.36.2\\ntorch 2.8.0\\ntransformers 4.57.6\\nvllm 0.11.0\\n'")
GPT2_TESTS = ("the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16",
              "the_tables_passes_give_the_cpus_proof_on_the_synthetic_models",
              "every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms")


class Rehearsal(unittest.TestCase):
    setUp_kit = kit.Rehearsal.setUp
    tearDown = kit.Rehearsal.tearDown
    with_m5_bundle = kit.Rehearsal.with_m5_bundle

    def setUp(self):
        self.setUp_kit()
        kit.script(os.path.join(self.stand_in, "tensor"), m32t.TENSOR)
        kit.script(os.path.join(self.stand_in, "engine"), ENGINE)
        kit.script(os.path.join(self.bin, "nvidia-smi"), NVIDIA_SMI)
        kit.script(os.path.join(self.bin, "docker"), DOCKER)
        for name in ("pkill", "pgrep", "apt-get"):
            kit.script(os.path.join(self.bin, name), m32t.LOGGED.replace("{name}", name))
        # the check's made-up lines: GPT-2's tests among the others, each passed
        kit.write(os.path.join(self.stand_in, "check.txt"), "".join(f"test {n} ... ok\n" for n in GPT2_TESTS) +
                  "test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured\n")
        shutil.copy(M34, os.path.join(self.bundle, "m34-gpu.sh"))
        self.venv = os.path.join(self.folder, "venv")
        self.venv32 = os.path.join(self.folder, "venv32")
        for v in (self.venv, self.venv32):
            os.makedirs(os.path.join(v, "bin"))
            kit.script(os.path.join(v, "bin", "python"), PYTHON)
            kit.script(os.path.join(v, "bin", "pip"), PIP)
        kit.script(os.path.join(self.venv32, "bin", "vllm"), VLLM)
        self.compat = os.path.join(self.folder, "cuda-13.0", "compat")
        self.inputs = os.path.join(self.folder, "m34-inputs")
        self.make_inputs()
        self.env.update(M34_TIME=os.path.join(self.bin, "time"), M34_VENV=self.venv, M34_VENV32=self.venv32,
                        M34_COMPAT=self.compat)

    def make_inputs(self, differ=False):
        """The inputs of --extra: the laptop's proof and claim of GPT-2 124M's 16 + 16 tokens, their sums."""
        if os.path.isdir(self.inputs):
            shutil.rmtree(self.inputs)
        os.makedirs(os.path.join(self.inputs, "laptop"))
        proof = "another proof\n" if differ else "a stand-in's proof of gpt2-16x16.txt with gpt2-124m.txt\n"
        kit.write(os.path.join(self.inputs, "laptop", "gpt2-16x16.proof"), proof)
        kit.write(os.path.join(self.inputs, "laptop", "gpt2-16x16.claim"), "a stand-in's claim of gpt2-16x16.txt\n")
        m32t.sums_of(self.inputs)

    def m32s_way(self):
        return ("--serve", "bfloat16,float32", "--check", "all", "--extra", "--inputs", self.inputs)

    def run_m34(self, *args, **env):
        kit.sums(self.bundle, skip=("SHA256SUMS", "m20-results.tar", "m20-gpu.log", "m34-results.tar", "m34-gpu.log"))
        out = subprocess.run(["bash", os.path.join(self.bundle, "m34-gpu.sh"), "--foreground"] + list(args),
                             capture_output=True, text=True, timeout=300, env=dict(self.env, **env))
        return out.returncode, out.stdout + out.stderr

    def results(self):
        with tarfile.open(os.path.join(self.bundle, "m34-results.tar")) as tar:
            return {m.name: tar.extractfile(m).read().decode(errors="replace") for m in tar.getmembers()
                    if m.isreg() and not os.path.basename(m.name).startswith("._")}

    def lines(self, name):
        path = os.path.join(self.stand_in, name)
        if not os.path.exists(path):
            return []
        with open(path, encoding="utf-8") as f:
            return f.read().splitlines()

    def requests(self):
        return [json.loads(ln) for ln in self.lines("requests.jsonl")]

    def last(self, out):
        return [ln for ln in out.splitlines() if ln.startswith("M34 GPU ")][-1]

    def stopped(self, out, why):
        last = self.last(out)
        self.assertTrue(last.startswith("M34 GPU STOPPED: " + why), out[-3000:])
        self.assertEqual(out.count("M34 GPU STOPPED"), 1, out[-3000:])
        self.assertNotIn("M34 GPU DONE", out)
        self.assertFalse(os.path.exists(os.path.join(self.bundle, "BUSY")))

    def done(self, out, code):
        self.assertEqual(code, 0, out[-3000:])
        self.assertTrue(self.last(out).startswith("M34 GPU DONE"), out[-3000:])
        self.assertFalse(os.path.exists(os.path.join(self.bundle, "BUSY")))

    def steps(self):
        return [ln.split()[2] for ln in self.results()["results-m34/steps.txt"].splitlines() if ln.startswith("DONE ")]

    def test_by_default_it_proves_with_gpt2s_check_and_serves_float32_alone(self):
        code, out = self.run_m34()
        self.done(out, code)
        r = self.results()
        self.assertEqual(self.steps(), ["gpt2-main", "files-setup", "serve-gpt2-float32"])
        self.assertEqual(r["results-m34/options.txt"].strip(),
                         "OPTIONS serve=float32 check=gpt2 extra=0 inputs=none cpus=15 piece=28")
        # the check of scripts/m20-gpu.sh on GPT-2's tests alone, and its line says so
        tests = [ln for ln in self.lines("cargo.txt") if ln.startswith("test ")]
        self.assertEqual(len(tests), 1, tests)
        self.assertTrue(tests[0].endswith("test --release --locked --features cuda -- on_gpt2_at_16_and_16 "
                                          "on_the_synthetic_models every_kind_of_gpt2"), tests[0])
        self.assertRegex(r["results/check.txt"], r"(?m)^CHECK exit=0 wall_s=\d+ tests=gpt2$")
        self.assertIn("m20-gpu.sh --foreground --cpus 15 --piece 28 --check gpt2", out)
        # the full request and SP1's proof; nothing of 16 + 16 tokens, no R apart, no other model
        calls = self.lines("calls.txt")
        self.assertIn("card-prove gpt2-512x512.txt 28 default", calls)
        self.assertIn("card-sp1-verify gpt2-int.bin default", calls)
        self.assertFalse(any(c.startswith(("model-root", "model-prove")) or "16x16" in c for c in calls), calls)
        self.assertFalse(any("gemma" in c or "llama" in c or c.startswith("m27 ") for c in calls), calls)
        self.assertIn("GPT-2 124M's R and request of 16 + 16 tokens apart: not made (no --extra)", out)
        # GPT-2 124M's files by huggingface_hub alone: no vLLM 0.11.0, nothing served in bfloat16
        self.assertIn("results-m34/files-setup.log", r)
        self.assertNotIn("results-m34/serve-setup.log", r)
        self.assertIn("huggingface_hub 0.36.2", r["results-m34/files-setup.log"])
        self.assertEqual(self.lines("serve.txt"), [])
        # float32 by the image pulled by its digest, with the switch of forward compatibility on driver 570
        runs = [c for c in calls if c.startswith("docker run ")]
        self.assertEqual(len(runs), 2, runs)
        for c in runs:
            self.assertIn("-e VLLM_ENABLE_CUDA_COMPATIBILITY=1", c)
            self.assertIn("vllm/vllm-openai@sha256:befccf0e7e4089aa23926bb6f887a85c0d46c2a99e6de5c5ffdf5cb7957c5b34 "
                          "/models --host 127.0.0.1 --port ", c)
        self.assertIn("docker pull vllm/vllm-openai@sha256:befccf0e7e4089aa23926bb6f887a85c0d46c2a99e6de5c5ffdf5cb7957"
                      "c5b34", calls)
        self.assertFalse(any(c.startswith("vllm ") for c in calls))
        # the engine's options: the four and the address, nothing else; started at 1024, then again at its top, 4
        starts = self.lines("starts.txt")
        self.assertEqual(len(starts), 2, starts)
        for seqs, line in zip((1024, 4), starts):
            self.assertRegex(line, r"^/models --host 127\.0\.0\.1 --port \d+ --max-num-seqs %d --tensor-parallel-size 1 "
                                   r"--max-model-len 1024 --dtype float32$" % seqs)
        log = r["results-m34/serve-gpt2-float32.txt"]
        self.assertIn("DRIVER version=570.211.01 compat=1", log)
        self.assertIn("SERVED gpt2-float32 way=image", log)
        self.assertEqual(re.findall(r"^SPAN c=(\d+) ", log, re.M), ["1", "2", "4"])
        self.assertIn("LADDER DONE top=4 rungs=3 timed=3", log)
        self.assertIn("VLLM_BUILD_COMMIT=" + COMMIT, r["results-m34/image.txt"])
        for name in ("results/full.txt", "results/sp1-verify.txt", "results-m34/machine-serving.txt",
                     "results-m34/gpu-samples.csv", "results-m34/engine-image.log"):
            self.assertIn(name, r)

    def test_m32s_way_checks_every_test_holds_16_tokens_to_the_laptop_and_serves_both(self):
        code, out = self.run_m34(*self.m32s_way())
        self.done(out, code)
        r = self.results()
        self.assertEqual(self.steps(), ["gpt2-main", "gpt2-extra", "serve-setup", "serve-gpt2-bfloat16",
                                        "serve-gpt2-float32"])
        self.assertEqual(r["results-m34/options.txt"].strip(),
                         "OPTIONS serve=bfloat16,float32 check=all extra=1 inputs=yes cpus=15 piece=28")
        tests = [ln for ln in self.lines("cargo.txt") if ln.startswith("test ")]
        self.assertTrue(tests[0].endswith("test --release --locked --features cuda"), tests)
        self.assertRegex(r["results/check.txt"], r"(?m)^CHECK exit=0 wall_s=\d+$")
        self.assertEqual(r["results-m34/same.txt"].count("verdict=yes"), 2)
        calls = self.lines("calls.txt")
        self.assertIn("model-prove gpt2-16x16.txt 22 gpt2-124m.txt", calls)
        self.assertIn("card-prove gpt2-16x16.txt 22 gpt2-124m.txt", calls)
        served = self.lines("serve.txt")
        self.assertEqual(len(served), 2, served)
        for s, line in zip(("256", "1024"), served):
            self.assertTrue(line.startswith("serve-gpt2-dtype.py "), line)
            self.assertIn(f"--max-num-seqs {s} --sizes 512 --runs 3 --dtype bfloat16", line)
        self.assertIn("SERVED gpt2-float32 way=image", r["results-m34/serve-gpt2-float32.txt"])
        self.assertNotIn("results-m34/files-setup.log", r)

    def test_serving_nothing_proves_and_ends(self):
        code, out = self.run_m34("--serve", "none")
        self.done(out, code)
        self.assertEqual(self.steps(), ["gpt2-main"])
        self.assertFalse(any(c.startswith(("docker run", "docker pull")) for c in self.lines("calls.txt")))
        self.assertNotIn("SERVING", out)

    def test_bfloat16_alone_is_served_as_m32_served_it(self):
        code, out = self.run_m34("--serve", "bfloat16")
        self.done(out, code)
        self.assertEqual(self.steps(), ["gpt2-main", "serve-setup", "serve-gpt2-bfloat16"])
        self.assertFalse(any(c.startswith("docker run") for c in self.lines("calls.txt")))

    def test_the_ladder_sends_each_batch_whole_with_its_own_salt(self):
        code, out = self.run_m34()
        self.done(out, code)
        reqs = self.requests()
        self.assertEqual([q["c"] for q in reqs], [1] * 4 + [2] * 4 + [4] * 4)
        for q in reqs:
            self.assertEqual(q["seqs"], 4)                           # every batch at the top, none at the first start
            self.assertEqual(q["model"], "/models")
            self.assertEqual(q["lens"], [512])
            self.assertEqual(q["distinct"], q["c"])
            self.assertEqual((q["max_tokens"], q["temperature"], q["ignore_eos"]), (512, 0.0, True))
        self.assertEqual(len({q["salt"] for q in reqs}), len(reqs))
        lines = self.results()["results-m34/serve-gpt2-float32-image.log"].splitlines()
        batches = [ln for ln in lines if ln.startswith("BATCH ")]
        self.assertEqual(len(batches), 12)
        self.assertEqual(sum(" kind=warmup " in b for b in batches), 3)
        self.assertTrue(any(re.match(r"^SPAN c=4 span_s=[\d.]+ replies=12 reply_tokens=6144$", ln) for ln in lines))

    def test_a_driver_of_580_runs_the_image_without_the_switch(self):
        code, out = self.run_m34(DRIVER="580.65.06")
        self.done(out, code)
        runs = [c for c in self.lines("calls.txt") if c.startswith("docker run ")]
        self.assertTrue(runs)
        self.assertFalse(any("VLLM_ENABLE_CUDA_COMPATIBILITY" in c for c in runs), runs)
        self.assertIn("DRIVER version=580.65.06 compat=0", self.results()["results-m34/serve-gpt2-float32.txt"])

    def test_an_image_that_does_not_start_gives_way_to_the_release_from_pypi(self):
        os.makedirs(self.compat)
        code, out = self.run_m34(IMAGE_FAILS="1")
        self.done(out, code)
        calls = self.lines("calls.txt")
        venv = [c for c in calls if c.startswith("vllm serve ")]
        self.assertEqual(len(venv), 2, calls)
        for c in venv:
            self.assertTrue(c.endswith(f"compat=1 path={self.compat}"), c)
        self.assertFalse(any(c.startswith("apt-get ") for c in calls))      # the libraries were there
        log = self.results()["results-m34/serve-gpt2-float32.txt"]
        self.assertIn("SERVE name=gpt2-float32 way=image exit=3", log)
        self.assertIn("SERVED gpt2-float32 way=venv", log)

    def test_an_image_not_pulled_gives_way_to_the_release_from_pypi_and_its_libraries(self):
        # apt-get, a stand-in that finds no package: the update passes, the install fails
        kit.script(os.path.join(self.bin, "apt-get"), '#!/usr/bin/env bash\necho "apt-get $*" >> "$STAND_IN/calls.txt"\n'
                                                      '[ "$1" = update ]\n')
        code, out = self.run_m34(PULL_FAILS="1")
        self.done(out, code)
        calls = self.lines("calls.txt")
        self.assertFalse(any(c.startswith("docker run ") for c in calls))
        self.assertTrue(any(c.startswith("apt-get install") and "cuda-compat-13-0" in c for c in calls), calls)
        # the package was not found: the release is not served, and the run goes on to its end
        self.assertIn("SERVING gpt2-float32 failed (way venv, exit code 3)", out)
        self.assertIn("SERVING gpt2-float32: not served", out)
        self.assertFalse(any(c.startswith("vllm serve ") for c in calls))

    def test_another_dtype_resolved_is_refused_and_nothing_else_is_tried(self):
        code, out = self.run_m34(ENGINE_DTYPE="torch.bfloat16")
        self.done(out, code)
        self.assertIn("SERVING gpt2-float32 failed (way image, exit code 4)", out)
        log = self.results()["results-m34/serve-gpt2-float32.txt"]
        self.assertIn("LADDER STOPPED: --dtype float32, the engine resolved dtype torch.bfloat16", log)
        self.assertFalse(any(c.startswith("vllm ") for c in self.lines("calls.txt")))
        self.assertEqual(self.requests(), [])

    def test_a_top_that_changes_at_the_second_start_is_refused(self):
        code, out = self.run_m34(CAP2="9.5")
        self.done(out, code)
        log = self.results()["results-m34/serve-gpt2-float32.txt"]
        self.assertIn("LADDER STOPPED: the capacity at --max-num-seqs 1024 gave the top 4, at 4 the top 16", log)
        self.assertIn("SERVING gpt2-float32 failed (way image, exit code 4)", out)
        self.assertEqual(self.requests(), [])

    def test_a_check_on_gpt2s_tests_that_did_not_run_one_stops_it_before_any_time(self):
        kit.write(os.path.join(self.stand_in, "check.txt"), f"test {GPT2_TESTS[0]} ... ok\n")
        code, out = self.run_m34()
        self.assertNotEqual(code, 0)
        self.stopped(out, "scripts/m20-gpu.sh did not end with M20 GPU DONE")
        self.assertIn("M20 GPU STOPPED: the check on GPT-2's tests alone did not run each of them", out)
        self.assertFalse(any(c.startswith("card-prove gpt2-512x512") for c in self.lines("calls.txt")))
        self.assertFalse(any(c.startswith("docker run ") for c in self.lines("calls.txt")))

    def test_a_proof_of_16_tokens_not_the_laptops_stops_it_before_the_serving(self):
        self.make_inputs(differ=True)
        code, out = self.run_m34(*self.m32s_way())
        self.assertNotEqual(code, 0)
        self.stopped(out, "gpt2: the CPU prover's proof of 16 + 16 tokens here and the laptop's: not the same bytes")
        self.assertEqual(self.lines("serve.txt"), [])
        self.assertFalse(any(c.startswith("docker run ") for c in self.lines("calls.txt")))

    def test_a_changed_input_stops_it_before_anything(self):
        kit.write(os.path.join(self.inputs, "laptop", "gpt2-16x16.claim"), "changed\n")
        code, out = self.run_m34(*self.m32s_way())
        self.assertNotEqual(code, 0)
        self.stopped(out, "a file of the inputs has another SHA-256")
        self.assertEqual([c for c in self.lines("calls.txt") if not c.startswith("docker rm ")], [])
        self.assertNotIn("results/cpus.txt", self.results())

    def test_a_second_run_makes_again_only_what_is_not_done(self):
        code, out = self.run_m34(ENGINE_DTYPE="torch.bfloat16")
        self.done(out, code)
        first = len(self.lines("calls.txt"))
        code, out = self.run_m34()
        self.done(out, code)
        again = self.lines("calls.txt")[first:]
        self.assertTrue(any(c.startswith("docker run ") for c in again), again)
        self.assertFalse(any(c.startswith(("model-", "card-")) for c in again), again)
        self.assertIn("GPT-2 124M by this commit's scripts/m20-gpu.sh was done by an earlier run", out)
        self.assertNotIn("GPT-2 124M's files at revision", out)

    def test_options_it_does_not_know_are_refused(self):
        for args, why in ((("--serve", "fp16"), "--serve takes float32, bfloat16, bfloat16,float32 or none"),
                          (("--check", "gemma3"), "--check takes gpt2 or all"),
                          (("--extra",), "--extra needs --inputs"),
                          (("--inputs", "/no/such/folder"), "--inputs names no folder")):
            code, out = self.run_m34(*args)
            self.assertEqual(code, 2, (args, out))
            self.assertIn(why, out)


class Files(unittest.TestCase):
    def test_the_scripts_parse(self):
        out = subprocess.run(["bash", "-n", M34], capture_output=True, text=True)
        self.assertEqual(out.returncode, 0, out.stderr)
        out = subprocess.run([sys.executable, "-I", "-m", "py_compile", LADDER], capture_output=True, text=True)
        self.assertEqual(out.returncode, 0, out.stderr)

    def test_the_ladder_wants_an_engine(self):
        out = subprocess.run([sys.executable, "-I", LADDER, "--model-dir", "/models", "--dtype", "float32", "--log", "x"],
                             capture_output=True, text=True)
        self.assertEqual(out.returncode, 2)
        self.assertIn("the engine's command follows --", out.stderr)

    def test_what_it_reads_from_the_archive_is_in_it(self):
        kept = set(kit.tracked(kit.bash_array("M20_PATHS")))
        with open(M34, encoding="utf-8") as f:
            body = "".join(ln for ln in f if not ln.lstrip().startswith("#"))
        named = set(re.findall(r"\b((?:scripts|tests|descriptions)/[\w./-]+)", body))
        named |= {"scripts/" + p for p in re.findall(r"\b(serve-[\w-]+\.py)\b", body)}
        for path in ("scripts/serve-ladder.py", "scripts/serve-gpt2-dtype.py", "descriptions/gpt2-124m.txt",
                     "tests/requests/gpt2-16x16.txt"):
            self.assertIn(path, named)
        for path in sorted(named):
            self.assertIn(path, kept, f"scripts/m34-gpu.sh names {path}, which the bundle lacks")
        self.assertIn("scripts/m34-gpu.sh", kit.bash_array("M20_M5_LEAVE_OUT"))
        with open(os.path.join(ROOT, "scripts", "m20-bundle.sh"), encoding="utf-8") as f:
            self.assertIn('cp scripts/m34-gpu.sh "$DIR/m34-gpu.sh"', f.read())


if __name__ == "__main__":
    unittest.main()
