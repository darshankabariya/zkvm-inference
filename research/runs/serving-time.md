# The time to serve GPT-2 124M: transcript

Date: measured on 23 Nov 2026 (UTC) on a rented GPU machine with one NVIDIA L40S, the model of card of the
proofs of milestones M5 and M6, and recorded here on 24 Nov 2026. **Result: the serving half of the yardstick
of `docs/00-question.md` for GPT-2 124M, and with the proving times of M5 and M6 the multiple of serving cost
of each of the three requests that were proved.** This was the item of `plan/ROADMAP.md`, "Measure the time to
serve GPT-2 124M on the request of 512 + 512 tokens, on the card of the proofs or on the benchmark's"; it is not
a milestone of `plan/BUILD-PLAN.md`.

| Request | b: GPU-seconds per served reply, at full load | Reply tokens served per second | Proving, one proof (M5, M6) | **Multiple: proving over serving** |
|---|---|---|---|---|
| 16 + 16 tokens | 4.1684 x 10^-4 s | 38,384 | 1048.124 s | **2.51 x 10^6** |
| 64 + 64 tokens | 1.4106 x 10^-3 s | 45,369 | 1441.584 s | **1.02 x 10^6** |
| 512 + 512 tokens, the full request | 3.0962 x 10^-2 s | 16,536 | 6358.076 s | **2.05 x 10^5** |

Wall times, requests and tokens are measured (section 3); b, tokens per second and the multiples are derived
by `python3 -I model/serving.py` (section 5); the proving times are measured, one proof each, and are those of
`research/runs/M5-exit-test.md`, part B, and `research/runs/M6-exit-test.md`. b is the mean of three timed runs
at the faster of the two levels of concurrency tried; over all six runs of both levels the multiples are
2.51 x 10^6, 9.69 x 10^5 and 2.04 x 10^5 (derived).

**What the multiple is, and what it is not.**

- **Both halves on one model of card, one GPU each.** The yardstick serves on the fewest H200 GPUs that hold
  the model, and this is an L40S: so these are multiples of an L40S over an L40S, not the benchmark's figure,
  and no conversion to an H200 is applied (`docs/00-question.md`, "Limits of using this yardstick here").
  The two halves ran on two machines with the same model of card and another driver (section 2).
- **Not the same arithmetic.** What was served is the float GPT-2 124M of OpenAI's release, in bfloat16, with
  vLLM. What was proved is the integer GPT-2 124M of `specs/SPEC-0003-integer-gpt2.md`: the same architecture
  and size, other arithmetic. An integer model served by vLLM was not tried; whether it would serve faster or
  slower is not known.
- **The proving time is SP1's prover alone**, as recorded at M5 and M6: the reply, the hints and the key were
  made before it and are not in it. The yardstick's m includes generation.
- **The serving time is of this set-up**, not of the best one can do. The GPU was at 90 % utilisation or more
  in 4 of 1,335 samples taken while a model was loaded (section 5), and vLLM was run with the settings of
  section 3, untuned. A server that kept the card busier would lower b and raise every multiple here; by how
  much was not measured.
- **One proof of each request, three timed serving runs of each.** How the proving time varies from run to run
  is not known; of the three serving runs at the faster level, the slowest took up to 1.110 times the
  fastest (section 5).

**Who ran what.** One session did everything here: the session that directs the build. The owner asked in that
session for the serving time to be measured on a GPU, and allowed one to be rented after a stated cost. The
session rented the machine, ran the commands of sections 2 and 3 on it, copied the files off, gave it back and
wrote this record. **What sections 2 to 4 show cannot be run again without such a machine**: it is what the
files say. The machine is described by its hardware only. Nothing of the rental is recorded: no provider, no
host, no address, no price.

| | |
|---|---|
| GPU machine | one NVIDIA L40S, 46,068 MiB, driver 580.178.04; 192 logical CPUs and 2,113,403,772 kB of memory visible. All printed by the set-up (section 2). The machines of the proofs had driver 570.211.01 (`research/runs/M6-exit-test.md`); the system of the container was not printed here |
| Software | Python 3.12.3, vLLM 0.11.0, PyTorch 2.8.0+cu128, CUDA 12.8 as PyTorch reports it (section 3); transformers 4.57.6, see section 2 |
| Model | `openai-community/gpt2` from the Hugging Face hub, revision `607a30d783dfa663caf39e06633721c8d4cfcd7e`; `model.safetensors` with the SHA-256 `248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707`, printed on the machine (sections 2 and 3) |
| Scripts | `scripts/serve-gpt2.py`, the same bytes as the `serve.py` that ran (section 1); the shell commands that ran are quoted whole in sections 2 and 3, and `scripts/serve-gpt2-gpu.sh` puts them together in one file, which was not run as one file (section 2) |

**How the time was measured** (`scripts/serve-gpt2.py`; its docstring says the same):

- vLLM's offline engine, `LLM.generate`, in one process per level of concurrency, on one GPU: bfloat16, a
  maximum length of 1,024 tokens, prefix caching off, seed 0, 90 % of the GPU's memory for vLLM, and
  `max_num_seqs`, the most requests vLLM runs at once, at 256 and then at 1024.
- For n = 16, 64 and 512, requests of n prompt tokens and n reply tokens. The prompts are random token ids from
  a seeded generator (seed 1000 + n), so that no two share a prefix. Decoding is greedy (temperature 0), every
  reply is exactly n tokens (at least and at most n, end-of-text ignored), and the reply is not turned back into
  text. The proofs were of real text (`tests/requests/`); with a fixed length and a greedy reply, which tokens
  they are does not change the work of a forward pass. That is reasoning, not a measurement.
- For each n: one warm-up batch of `max_num_seqs` requests, not timed; then three timed runs, each handing all
  its requests to the engine at once, max(8 x `max_num_seqs`, 2^20 / n) of them, the same requests in each run;
  then one request alone, five times. **Full load**: the engine is given at least 8 times as many requests as it runs
  at once, so requests wait for it during most of a run; at the end of each run the queue drains, and no file
  shows the queue. **GPU-seconds per reply**: the wall time of a run over its requests, on one GPU. The check in the script
  that every reply has exactly n tokens held in every run.
- A sample of `nvidia-smi` about every second, for the whole run: utilisation and memory in use (section 4).

How to read it:

- **Recorded at branch `serving-time-2026-11-24`**, in the working copy that the files were copied into. The
  files of the GPU machine are in `out/serve/gpu`, which git ignores; whoever repeats this needs them there with
  the SHA-256 of section 1. Sections 1 to 4 only read them. Section 5 runs `model/serving.py` on this file
  once written, and section 6 the tests.
- Commands are shown as run from the repository root.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in the files printed about its own
  run. *Derived*: arithmetic on measured figures, done by `model/serving.py`: GPU-seconds per reply, tokens per
  second, means, multiples, counts and averages of samples.
- **Utilisation is what `nvidia-smi` reports**: the share of the last sample period in which a kernel ran on the
  GPU, not how much of the card's work was useful.

**What the files do not show, as the session that made the run reports it.** These are not in any file that is
quoted here, except where a section is named:

- The machine was rented from 17:24:36Z to 18:26:59Z on 23 Nov 2026.
- The first attempt (section 2) stopped at 17:31:58Z, before any request was served, because the transformers
  that pip installed with vLLM, 5.24.0, has no attribute that vLLM 0.11.0 reads from GPT-2's tokenizer. The
  session then installed transformers below 5 in the same environment, with `/root/venv/bin/pip install -q
  "transformers>=4.56,<5"`, after which `pip list` printed `tokenizers 0.22.2`, `torch 2.8.0`, `transformers
  4.57.6` and `vllm 0.11.0`; renamed the logs of the first attempt to `setup-attempt1.log`,
  `serve-256-attempt1.log` and `serve-1024-attempt1.log`; wrote `run.sh` (section 3) and started it at
  18:03:29Z. The environment, the model files and `serve.py` were those of the first attempt.
- From 17:32 to 18:03 the machine was idle: the session's watcher of the first attempt did not see it stop.

### 1. The files of the GPU machine

The thirteen files copied off the GPU machine, in `out/serve/gpu`, which git ignores; the session reports that
a copy of them, byte for byte, is kept outside the repository. `remote-sha256.txt` is the output of `sha256sum`
on the machine, made there over the other twelve files just before they were copied off; the second command checks each file here
against it. The third shows that `scripts/serve-gpt2.py` is the `serve.py` that ran.

- `setup-and-run.sh`: the script of the first attempt, set-up and run (section 2). `setup-attempt1.log`: its
  output, renamed after it stopped; `nohup.out`: the output of the same script as the command that started it
  caught it, the same bytes. `serve-256-attempt1.log`, `serve-1024-attempt1.log`: the logs of `serve.py` in that
  attempt, which stopped before serving anything; they are not quoted, and section 2 quotes the lines of the
  set-up log that say why.
- `run.sh`, `run.log`, `run.nohup`: the run of section 3, its log and the same bytes as caught by the command
  that started it. `serve-256.log`, `serve-1024.log`: the whole output of `serve.py` at each level, vLLM's own
  lines among it. `gpu-samples.csv`: the samples of section 4.

```
$ ls out/serve/gpu
gpu-samples.csv
nohup.out
remote-sha256.txt
run.log
run.nohup
run.sh
serve-1024-attempt1.log
serve-1024.log
serve-256-attempt1.log
serve-256.log
serve.py
setup-and-run.sh
setup-attempt1.log
$ cd out/serve/gpu && shasum -a 256 -c remote-sha256.txt
gpu-samples.csv: OK
nohup.out: OK
run.log: OK
run.nohup: OK
run.sh: OK
serve-1024-attempt1.log: OK
serve-1024.log: OK
serve-256-attempt1.log: OK
serve-256.log: OK
serve.py: OK
setup-and-run.sh: OK
setup-attempt1.log: OK
$ cmp out/serve/gpu/serve.py scripts/serve-gpt2.py && shasum -a 256 scripts/serve-gpt2.py
54d5aa8ca216cf4bf022ccd69a5d5b128b3e51dc39b3dd3335c70ada8fd2f7ed  scripts/serve-gpt2.py
```

### 2. The machine, the set-up and the first attempt

The script of the first attempt, then its log, cut of two lines: the progress bars of the download of the model
files, the first of which also carries the hub client's warning that the requests were made without a token. The log has the card,
its memory and driver, the processors and memory that the container sees, the packages pip installed, the model
files and the SHA-256 of the weights, and then, at each level, the error that stopped the attempt. The lines
`Error retrieving safetensors` are vLLM looking up the model on the hub by its local path; vLLM goes on after
them, and they are in the logs of the run of section 3 too.

What ran after this, as the session reports it (above, "What the files do not show"): transformers 4.57.6 put
in place of 5.24.0 in the same environment, and `run.sh` of section 3 in place of the run part of this script.
`scripts/serve-gpt2-gpu.sh` puts the set-up of this script, that install and `run.sh` together in one file; its
first lines list what else differs. It was not run as one file.

```
$ cat out/serve/gpu/setup-and-run.sh
#!/usr/bin/env bash
# On the rented GPU machine: install vLLM in a venv, fetch GPT-2 124M (safetensors and configs only),
# then run serve.py at two levels of concurrency, sampling the GPU every second. Output in /root/serve.
set -euo pipefail
cd /root/serve
exec > >(tee -a setup-and-run.log) 2>&1
echo "start $(date -u +%Y-%m-%dT%H:%M:%SZ)"
nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader
nproc; grep MemTotal /proc/meminfo
export DEBIAN_FRONTEND=noninteractive
apt-get update -q >/dev/null
apt-get install -y -q --no-install-recommends python3 python3-venv python3-dev build-essential curl ca-certificates >/dev/null
python3 -m venv /root/venv
/root/venv/bin/pip install -q --upgrade pip
/root/venv/bin/pip install -q "vllm==0.11.0"
/root/venv/bin/pip list 2>/dev/null | grep -iE '^(vllm|torch|transformers|triton|huggingface.hub) '
D=$(/root/venv/bin/python -c "
from huggingface_hub import snapshot_download
print(snapshot_download('openai-community/gpt2', allow_patterns=['config.json','generation_config.json','model.safetensors','tokenizer.json','tokenizer_config.json','vocab.json','merges.txt']))")
echo "MODEL_DIR $D"; ls -la "$D"/; sha256sum "$D"/model.safetensors
echo "setup done $(date -u +%Y-%m-%dT%H:%M:%SZ)"
nvidia-smi --query-gpu=timestamp,utilization.gpu,memory.used --format=csv,noheader -l 1 > gpu-samples.csv &
SMI=$!
for S in 256 1024; do
  echo "=== max_num_seqs $S, $(date -u +%H:%M:%SZ)"
  /root/venv/bin/python serve.py --model-dir "$D" --max-num-seqs "$S" --runs 3 2>&1 | tee "serve-$S.log" | grep -E '^(VERSIONS|MODEL|RESULT|SUMMARY|SERVE|Traceback)|Error' || true
done
kill $SMI || true
echo "ALL DONE $(date -u +%Y-%m-%dT%H:%M:%SZ)"
$ grep -v 'Fetching 7 files' out/serve/gpu/setup-attempt1.log
start 2026-11-23T17:25:35Z
NVIDIA L40S, 46068 MiB, 580.178.04
192
MemTotal:       2113403772 kB
debconf: delaying package configuration, since apt-utils is not installed
huggingface_hub                          2.4.0
torch                                    2.8.0
transformers                             5.24.0
triton                                   3.4.0
vllm                                     0.11.0
MODEL_DIR /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e
total 4
drwxr-xr-x 2 root root 4096 Nov 23 17:31 .
drwxr-xr-x 3 root root   62 Nov 23 17:31 ..
lrwxrwxrwx 1 root root   52 Nov 23 17:31 config.json -> ../../blobs/10c66461e4c109db5a2196bff4bb59be30396ed8
lrwxrwxrwx 1 root root   52 Nov 23 17:31 generation_config.json -> ../../blobs/3dc481ecc3b2c47a06ab4e20dba9d7f4b447bdf3
lrwxrwxrwx 1 root root   52 Nov 23 17:31 merges.txt -> ../../blobs/226b0752cac7789c48f0cb3ec53eda48b7be36cc
lrwxrwxrwx 1 root root   76 Nov 23 17:31 model.safetensors -> ../../blobs/248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707
lrwxrwxrwx 1 root root   52 Nov 23 17:31 tokenizer.json -> ../../blobs/4b988bccc9dc5adacd403c00b4704976196548f8
lrwxrwxrwx 1 root root   52 Nov 23 17:31 tokenizer_config.json -> ../../blobs/be4d21d94f3b4687e5a54d84bf6ab46ed0f8defd
lrwxrwxrwx 1 root root   52 Nov 23 17:31 vocab.json -> ../../blobs/1f1d9aaca301414e7f6c9396df506798ff4eb9a6
248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e/model.safetensors
setup done 2026-11-23T17:31:35Z
=== max_num_seqs 256, 17:31:35Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
MODEL /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e
ERROR 11-23 17:31:48 [config.py:278] Error retrieving safetensors: Repo id must be in the form 'repo_name' or 'namespace/repo_name': '/root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e'. Use `repo_type` argument if needed., retrying 1 of 2
ERROR 11-23 17:31:50 [config.py:276] Error retrieving safetensors: Repo id must be in the form 'repo_name' or 'namespace/repo_name': '/root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e'. Use `repo_type` argument if needed.
Traceback (most recent call last):
    raise AttributeError(f"{self.__class__.__name__} has no attribute {key}")
AttributeError: GPT2Tokenizer has no attribute all_special_tokens_extended. Did you mean: 'num_special_tokens_to_add'?
=== max_num_seqs 1024, 17:31:51Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
MODEL /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e
ERROR 11-23 17:31:55 [config.py:278] Error retrieving safetensors: Repo id must be in the form 'repo_name' or 'namespace/repo_name': '/root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e'. Use `repo_type` argument if needed., retrying 1 of 2
ERROR 11-23 17:31:57 [config.py:276] Error retrieving safetensors: Repo id must be in the form 'repo_name' or 'namespace/repo_name': '/root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e'. Use `repo_type` argument if needed.
Traceback (most recent call last):
    raise AttributeError(f"{self.__class__.__name__} has no attribute {key}")
AttributeError: GPT2Tokenizer has no attribute all_special_tokens_extended. Did you mean: 'num_special_tokens_to_add'?
ALL DONE 2026-11-23T17:31:58Z
$ cmp out/serve/gpu/setup-attempt1.log out/serve/gpu/nohup.out && echo same
same
```

### 3. The run

`run.sh`, written on the machine by the session after the first attempt, then its log whole. The log has, for
each level, the lines of `serve.py` that the script picks out: the versions, every timed run (`RESULT
full-load`), the mean of each request (`SUMMARY full-load`) and the request served alone (`SUMMARY single`).
These are the lines of `serve-256.log` and `serve-1024.log`, the whole output of `serve.py`, that `run.sh`
picks out, line for line (the third command). Then the lines in which vLLM says how it was
set up, at each level, without their colour codes: the arguments that are not vLLM's defaults; chunked prefill,
at most 8,192 tokens in one step; the attention kernel; that FlashInfer was not installed, so the sampler is
PyTorch's own (greedy here); the KV cache, room for 1,141,872 tokens at the level 256 and 1,102,048 at 1024,
so for every request the engine runs at once; and the CUDA graphs, captured for batches of up to 512 requests, so a step of more than 512 requests at
the level 1024 runs without one. Whether any of these limited the rate was not measured.

```
$ cat out/serve/gpu/run.sh
#!/usr/bin/env bash
set -uo pipefail
cd /root/serve; exec > >(tee -a run.log) 2>&1
D=/root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e
echo "start $(date -u +%Y-%m-%dT%H:%M:%SZ)"; sha256sum "$D"/model.safetensors
nvidia-smi --query-gpu=timestamp,utilization.gpu,memory.used --format=csv,noheader -l 1 > gpu-samples.csv &
SMI=$!
for S in 256 1024; do
  echo "=== max_num_seqs $S, $(date -u +%H:%M:%SZ)"
  /root/venv/bin/python serve.py --model-dir "$D" --max-num-seqs "$S" --runs 3 > "serve-$S.log" 2>&1
  grep -E "^(VERSIONS|RESULT|SUMMARY|SERVE DONE)|Traceback|Error:" "serve-$S.log" | grep -v "Error retrieving safetensors"
done
kill $SMI
echo "ALL DONE $(date -u +%Y-%m-%dT%H:%M:%SZ)"
$ cat out/serve/gpu/run.log
start 2026-11-23T18:03:29Z
248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  /root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e/model.safetensors
=== max_num_seqs 256, 18:03:30Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
RESULT full-load n=16 max_num_seqs=256 run=1 requests=65536 reply_tokens=1048576 wall_s=28.277 reply_tokens_per_s=37081.7 gpu_s_per_reply=4.3148e-04
RESULT full-load n=16 max_num_seqs=256 run=2 requests=65536 reply_tokens=1048576 wall_s=27.045 reply_tokens_per_s=38770.9 gpu_s_per_reply=4.1268e-04
RESULT full-load n=16 max_num_seqs=256 run=3 requests=65536 reply_tokens=1048576 wall_s=27.092 reply_tokens_per_s=38703.7 gpu_s_per_reply=4.1340e-04
SUMMARY full-load n=16 max_num_seqs=256 runs=3 requests=65536 mean_wall_s=27.472 min_wall_s=27.045 max_wall_s=28.277 mean_gpu_s_per_reply=4.1919e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0209 min_wall_s=0.0186 max_wall_s=0.0281
RESULT full-load n=64 max_num_seqs=256 run=1 requests=16384 reply_tokens=1048576 wall_s=25.179 reply_tokens_per_s=41644.6 gpu_s_per_reply=1.5368e-03
RESULT full-load n=64 max_num_seqs=256 run=2 requests=16384 reply_tokens=1048576 wall_s=26.329 reply_tokens_per_s=39826.5 gpu_s_per_reply=1.6070e-03
RESULT full-load n=64 max_num_seqs=256 run=3 requests=16384 reply_tokens=1048576 wall_s=25.443 reply_tokens_per_s=41213.3 gpu_s_per_reply=1.5529e-03
SUMMARY full-load n=64 max_num_seqs=256 runs=3 requests=16384 mean_wall_s=25.650 min_wall_s=25.179 max_wall_s=26.329 mean_gpu_s_per_reply=1.5656e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0700 min_wall_s=0.0682 max_wall_s=0.0726
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=64.002 reply_tokens_per_s=16383.6 gpu_s_per_reply=3.1251e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=65.265 reply_tokens_per_s=16066.4 gpu_s_per_reply=3.1868e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=64.114 reply_tokens_per_s=16354.8 gpu_s_per_reply=3.1306e-02
SUMMARY full-load n=512 max_num_seqs=256 runs=3 requests=2048 mean_wall_s=64.460 min_wall_s=64.002 max_wall_s=65.265 mean_gpu_s_per_reply=3.1475e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.6650 min_wall_s=0.5798 max_wall_s=0.8304
SERVE DONE
=== max_num_seqs 1024, 18:09:58Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=28.272 reply_tokens_per_s=37088.5 gpu_s_per_reply=4.3140e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=28.205 reply_tokens_per_s=37177.5 gpu_s_per_reply=4.3037e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=25.478 reply_tokens_per_s=41156.5 gpu_s_per_reply=3.8876e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=27.318 min_wall_s=25.478 max_wall_s=28.272 mean_gpu_s_per_reply=4.1684e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0216 min_wall_s=0.0197 max_wall_s=0.0247
RESULT full-load n=64 max_num_seqs=1024 run=1 requests=16384 reply_tokens=1048576 wall_s=23.083 reply_tokens_per_s=45427.2 gpu_s_per_reply=1.4088e-03
RESULT full-load n=64 max_num_seqs=1024 run=2 requests=16384 reply_tokens=1048576 wall_s=23.070 reply_tokens_per_s=45452.5 gpu_s_per_reply=1.4081e-03
RESULT full-load n=64 max_num_seqs=1024 run=3 requests=16384 reply_tokens=1048576 wall_s=23.183 reply_tokens_per_s=45230.6 gpu_s_per_reply=1.4150e-03
SUMMARY full-load n=64 max_num_seqs=1024 runs=3 requests=16384 mean_wall_s=23.112 min_wall_s=23.070 max_wall_s=23.183 mean_gpu_s_per_reply=1.4106e-03
SUMMARY single n=64 runs=5 mean_wall_s=0.0710 min_wall_s=0.0700 max_wall_s=0.0739
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=253.837 reply_tokens_per_s=16523.6 gpu_s_per_reply=3.0986e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=254.555 reply_tokens_per_s=16477.0 gpu_s_per_reply=3.1074e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=252.536 reply_tokens_per_s=16608.7 gpu_s_per_reply=3.0827e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=253.643 min_wall_s=252.536 max_wall_s=254.555 mean_gpu_s_per_reply=3.0962e-02
SUMMARY single n=512 runs=5 mean_wall_s=0.5895 min_wall_s=0.5850 max_wall_s=0.6016
SERVE DONE
ALL DONE 2026-11-23T18:26:11Z
$ cmp out/serve/gpu/run.log out/serve/gpu/run.nohup && echo same
same
$ grep -h -E '^(VERSIONS|RESULT|SUMMARY|SERVE DONE)' out/serve/gpu/serve-256.log out/serve/gpu/serve-1024.log | diff - <(grep -E '^(VERSIONS|RESULT|SUMMARY|SERVE DONE)' out/serve/gpu/run.log) && echo same
same
$ perl -pe 's/\e\[[0-9;]*m//g' out/serve/gpu/serve-256.log out/serve/gpu/serve-1024.log | grep -E 'non-default args|Chunked prefill|Flash Attention backend|FlashInfer|Model loading took|Available KV cache|GPU KV cache size|Maximum concurrency|Graph capturing finished' | cut -c1-300
INFO 11-23 18:03:34 [utils.py:233] non-default args: {'dtype': 'bfloat16', 'seed': 0, 'max_model_len': 1024, 'enable_prefix_caching': False, 'max_num_seqs': 256, 'disable_log_stats': True, 'model': '/root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c
INFO 11-23 18:03:36 [scheduler.py:205] Chunked prefill is enabled with max_num_batched_tokens=8192.
(EngineCore_DP0 pid=4145) WARNING 11-23 18:03:39 [topk_topp_sampler.py:66] FlashInfer is not available. Falling back to the PyTorch-native implementation of top-p & top-k sampling. For the best performance, please install FlashInfer.
(EngineCore_DP0 pid=4145) INFO 11-23 18:03:39 [cuda.py:366] Using Flash Attention backend on V1 engine.
(EngineCore_DP0 pid=4145) INFO 11-23 18:03:41 [gpu_model_runner.py:2653] Model loading took 0.2378 GiB and 1.628241 seconds
(EngineCore_DP0 pid=4145) INFO 11-23 18:03:48 [gpu_worker.py:298] Available KV cache memory: 39.20 GiB
(EngineCore_DP0 pid=4145) INFO 11-23 18:03:48 [kv_cache_utils.py:1087] GPU KV cache size: 1,141,872 tokens
(EngineCore_DP0 pid=4145) INFO 11-23 18:03:48 [kv_cache_utils.py:1091] Maximum concurrency for 1,024 tokens per request: 1115.11x
(EngineCore_DP0 pid=4145) INFO 11-23 18:03:50 [gpu_model_runner.py:3480] Graph capturing finished in 1 secs, took 0.21 GiB
INFO 11-23 18:10:04 [utils.py:233] non-default args: {'dtype': 'bfloat16', 'seed': 0, 'max_model_len': 1024, 'enable_prefix_caching': False, 'max_num_seqs': 1024, 'disable_log_stats': True, 'model': '/root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721
INFO 11-23 18:10:06 [scheduler.py:205] Chunked prefill is enabled with max_num_batched_tokens=8192.
(EngineCore_DP0 pid=4953) WARNING 11-23 18:10:10 [topk_topp_sampler.py:66] FlashInfer is not available. Falling back to the PyTorch-native implementation of top-p & top-k sampling. For the best performance, please install FlashInfer.
(EngineCore_DP0 pid=4953) INFO 11-23 18:10:10 [cuda.py:366] Using Flash Attention backend on V1 engine.
(EngineCore_DP0 pid=4953) INFO 11-23 18:10:12 [gpu_model_runner.py:2653] Model loading took 0.2378 GiB and 1.565217 seconds
(EngineCore_DP0 pid=4953) INFO 11-23 18:10:16 [gpu_worker.py:298] Available KV cache memory: 37.84 GiB
(EngineCore_DP0 pid=4953) INFO 11-23 18:10:16 [kv_cache_utils.py:1087] GPU KV cache size: 1,102,048 tokens
(EngineCore_DP0 pid=4953) INFO 11-23 18:10:16 [kv_cache_utils.py:1091] Maximum concurrency for 1,024 tokens per request: 1076.22x
(EngineCore_DP0 pid=4953) INFO 11-23 18:10:18 [gpu_model_runner.py:3480] Graph capturing finished in 2 secs, took 0.25 GiB
$ grep -o -E '"(max_capture_size|cudagraph_mode)":[0-9]+|enforce_eager=[A-Za-z]+' out/serve/gpu/serve-256.log out/serve/gpu/serve-1024.log
out/serve/gpu/serve-256.log:enforce_eager=False
out/serve/gpu/serve-256.log:"max_capture_size":512
out/serve/gpu/serve-1024.log:enforce_eager=False
out/serve/gpu/serve-1024.log:"max_capture_size":512
```

### 4. The samples of the GPU

The samples of `nvidia-smi`, one about every second from the start of `run.sh` to its end: time (UTC),
utilisation, GPU memory in use. Memory in use is 0 while no model is loaded: before the first level, between
the two, and at the end. Section 5 counts them. They were not aligned with the timed runs, so the stretches
with a model loaded include loading it, warming up, the runs and the requests served alone.

```
$ wc -l < out/serve/gpu/gpu-samples.csv
    1358
$ cat out/serve/gpu/gpu-samples.csv
2026/11/23 18:03:30.612, 0 %, 0 MiB
2026/11/23 18:03:31.612, 0 %, 0 MiB
2026/11/23 18:03:32.613, 0 %, 0 MiB
2026/11/23 18:03:33.613, 0 %, 0 MiB
2026/11/23 18:03:34.614, 0 %, 0 MiB
2026/11/23 18:03:35.614, 0 %, 0 MiB
2026/11/23 18:03:36.614, 0 %, 0 MiB
2026/11/23 18:03:37.615, 0 %, 0 MiB
2026/11/23 18:03:38.615, 0 %, 0 MiB
2026/11/23 18:03:39.617, 1 %, 865 MiB
2026/11/23 18:03:40.617, 0 %, 865 MiB
2026/11/23 18:03:41.618, 0 %, 791 MiB
2026/11/23 18:03:42.618, 0 %, 791 MiB
2026/11/23 18:03:43.618, 0 %, 791 MiB
2026/11/23 18:03:44.618, 0 %, 791 MiB
2026/11/23 18:03:45.619, 0 %, 791 MiB
2026/11/23 18:03:46.619, 0 %, 983 MiB
2026/11/23 18:03:47.619, 98 %, 1079 MiB
2026/11/23 18:03:48.619, 7 %, 1427 MiB
2026/11/23 18:03:49.620, 9 %, 41155 MiB
2026/11/23 18:03:50.620, 0 %, 41673 MiB
2026/11/23 18:03:51.620, 25 %, 41679 MiB
2026/11/23 18:03:52.621, 21 %, 41679 MiB
2026/11/23 18:03:53.621, 6 %, 41679 MiB
2026/11/23 18:03:54.621, 8 %, 41679 MiB
2026/11/23 18:03:55.621, 21 %, 41679 MiB
2026/11/23 18:03:56.622, 11 %, 41679 MiB
2026/11/23 18:03:57.622, 2 %, 41679 MiB
2026/11/23 18:03:58.622, 0 %, 41679 MiB
2026/11/23 18:03:59.623, 41 %, 41679 MiB
2026/11/23 18:04:00.623, 42 %, 41679 MiB
2026/11/23 18:04:01.623, 41 %, 41679 MiB
2026/11/23 18:04:02.624, 40 %, 41679 MiB
2026/11/23 18:04:03.624, 40 %, 41679 MiB
2026/11/23 18:04:04.624, 8 %, 41679 MiB
2026/11/23 18:04:05.624, 29 %, 41679 MiB
2026/11/23 18:04:06.625, 41 %, 41679 MiB
2026/11/23 18:04:07.625, 41 %, 41679 MiB
2026/11/23 18:04:08.625, 42 %, 41679 MiB
2026/11/23 18:04:09.625, 41 %, 41679 MiB
2026/11/23 18:04:10.626, 42 %, 41679 MiB
2026/11/23 18:04:11.626, 40 %, 41679 MiB
2026/11/23 18:04:12.626, 40 %, 41679 MiB
2026/11/23 18:04:13.626, 41 %, 41679 MiB
2026/11/23 18:04:14.627, 41 %, 41679 MiB
2026/11/23 18:04:15.627, 40 %, 41679 MiB
2026/11/23 18:04:16.627, 41 %, 41679 MiB
2026/11/23 18:04:17.627, 41 %, 41679 MiB
2026/11/23 18:04:18.627, 40 %, 41679 MiB
2026/11/23 18:04:19.628, 23 %, 41679 MiB
2026/11/23 18:04:20.628, 24 %, 41679 MiB
2026/11/23 18:04:21.628, 40 %, 41679 MiB
2026/11/23 18:04:22.628, 23 %, 41679 MiB
2026/11/23 18:04:23.629, 7 %, 41679 MiB
2026/11/23 18:04:24.629, 40 %, 41679 MiB
2026/11/23 18:04:25.629, 39 %, 41679 MiB
2026/11/23 18:04:26.630, 40 %, 41679 MiB
2026/11/23 18:04:27.630, 41 %, 41679 MiB
2026/11/23 18:04:28.630, 41 %, 41679 MiB
2026/11/23 18:04:29.630, 40 %, 41679 MiB
2026/11/23 18:04:30.631, 42 %, 41679 MiB
2026/11/23 18:04:31.631, 41 %, 41679 MiB
2026/11/23 18:04:32.631, 40 %, 41679 MiB
2026/11/23 18:04:33.631, 41 %, 41679 MiB
2026/11/23 18:04:34.632, 41 %, 41679 MiB
2026/11/23 18:04:35.633, 39 %, 41679 MiB
2026/11/23 18:04:36.633, 42 %, 41679 MiB
2026/11/23 18:04:37.633, 40 %, 41679 MiB
2026/11/23 18:04:38.634, 41 %, 41679 MiB
2026/11/23 18:04:39.634, 41 %, 41679 MiB
2026/11/23 18:04:40.634, 40 %, 41679 MiB
2026/11/23 18:04:41.642, 17 %, 41679 MiB
2026/11/23 18:04:42.642, 27 %, 41679 MiB
2026/11/23 18:04:43.642, 35 %, 41679 MiB
2026/11/23 18:04:44.643, 41 %, 41679 MiB
2026/11/23 18:04:45.643, 40 %, 41679 MiB
2026/11/23 18:04:46.643, 31 %, 41679 MiB
2026/11/23 18:04:47.644, 27 %, 41679 MiB
2026/11/23 18:04:48.644, 27 %, 41679 MiB
2026/11/23 18:04:49.644, 27 %, 41679 MiB
2026/11/23 18:04:50.644, 29 %, 41679 MiB
2026/11/23 18:04:51.645, 13 %, 41679 MiB
2026/11/23 18:04:52.645, 24 %, 41679 MiB
2026/11/23 18:04:53.645, 16 %, 41679 MiB
2026/11/23 18:04:54.646, 31 %, 41679 MiB
2026/11/23 18:04:55.646, 40 %, 41679 MiB
2026/11/23 18:04:56.646, 40 %, 41679 MiB
2026/11/23 18:04:57.647, 41 %, 41679 MiB
2026/11/23 18:04:58.647, 41 %, 41679 MiB
2026/11/23 18:04:59.647, 42 %, 41679 MiB
2026/11/23 18:05:00.647, 42 %, 41679 MiB
2026/11/23 18:05:01.648, 41 %, 41679 MiB
2026/11/23 18:05:02.648, 40 %, 41679 MiB
2026/11/23 18:05:03.648, 41 %, 41679 MiB
2026/11/23 18:05:04.648, 41 %, 41679 MiB
2026/11/23 18:05:05.649, 42 %, 41679 MiB
2026/11/23 18:05:06.649, 40 %, 41679 MiB
2026/11/23 18:05:07.649, 40 %, 41679 MiB
2026/11/23 18:05:08.650, 40 %, 41679 MiB
2026/11/23 18:05:09.650, 40 %, 41679 MiB
2026/11/23 18:05:10.650, 40 %, 41679 MiB
2026/11/23 18:05:11.651, 40 %, 41679 MiB
2026/11/23 18:05:12.651, 42 %, 41679 MiB
2026/11/23 18:05:13.651, 40 %, 41679 MiB
2026/11/23 18:05:14.651, 1 %, 41679 MiB
2026/11/23 18:05:15.652, 36 %, 41679 MiB
2026/11/23 18:05:16.652, 20 %, 41679 MiB
2026/11/23 18:05:17.652, 51 %, 41679 MiB
2026/11/23 18:05:18.653, 45 %, 41679 MiB
2026/11/23 18:05:19.653, 44 %, 41679 MiB
2026/11/23 18:05:20.653, 35 %, 41679 MiB
2026/11/23 18:05:21.654, 42 %, 41679 MiB
2026/11/23 18:05:22.654, 52 %, 41679 MiB
2026/11/23 18:05:23.654, 43 %, 41679 MiB
2026/11/23 18:05:24.654, 43 %, 41679 MiB
2026/11/23 18:05:25.655, 48 %, 41679 MiB
2026/11/23 18:05:26.655, 44 %, 41679 MiB
2026/11/23 18:05:27.655, 51 %, 41679 MiB
2026/11/23 18:05:28.656, 48 %, 41679 MiB
2026/11/23 18:05:29.656, 44 %, 41679 MiB
2026/11/23 18:05:30.656, 50 %, 41679 MiB
2026/11/23 18:05:31.656, 44 %, 41679 MiB
2026/11/23 18:05:32.657, 42 %, 41679 MiB
2026/11/23 18:05:33.657, 49 %, 41679 MiB
2026/11/23 18:05:34.657, 45 %, 41679 MiB
2026/11/23 18:05:35.657, 49 %, 41679 MiB
2026/11/23 18:05:36.658, 44 %, 41679 MiB
2026/11/23 18:05:37.658, 42 %, 41679 MiB
2026/11/23 18:05:38.658, 52 %, 41679 MiB
2026/11/23 18:05:39.658, 44 %, 41679 MiB
2026/11/23 18:05:40.659, 30 %, 41679 MiB
2026/11/23 18:05:41.659, 31 %, 41679 MiB
2026/11/23 18:05:42.659, 44 %, 41679 MiB
2026/11/23 18:05:43.660, 48 %, 41679 MiB
2026/11/23 18:05:44.660, 45 %, 41679 MiB
2026/11/23 18:05:45.660, 41 %, 41679 MiB
2026/11/23 18:05:46.660, 50 %, 41679 MiB
2026/11/23 18:05:47.661, 43 %, 41679 MiB
2026/11/23 18:05:48.661, 34 %, 41679 MiB
2026/11/23 18:05:49.661, 46 %, 41679 MiB
2026/11/23 18:05:50.661, 43 %, 41679 MiB
2026/11/23 18:05:51.662, 50 %, 41679 MiB
2026/11/23 18:05:52.662, 45 %, 41679 MiB
2026/11/23 18:05:53.662, 43 %, 41679 MiB
2026/11/23 18:05:54.662, 46 %, 41679 MiB
2026/11/23 18:05:55.663, 44 %, 41679 MiB
2026/11/23 18:05:56.663, 43 %, 41679 MiB
2026/11/23 18:05:57.663, 46 %, 41679 MiB
2026/11/23 18:05:58.663, 45 %, 41679 MiB
2026/11/23 18:05:59.664, 49 %, 41679 MiB
2026/11/23 18:06:00.664, 47 %, 41679 MiB
2026/11/23 18:06:01.664, 36 %, 41679 MiB
2026/11/23 18:06:02.665, 31 %, 41679 MiB
2026/11/23 18:06:03.665, 28 %, 41679 MiB
2026/11/23 18:06:04.665, 27 %, 41679 MiB
2026/11/23 18:06:05.666, 43 %, 41679 MiB
2026/11/23 18:06:06.666, 29 %, 41679 MiB
2026/11/23 18:06:07.666, 43 %, 41679 MiB
2026/11/23 18:06:08.666, 36 %, 41679 MiB
2026/11/23 18:06:09.667, 50 %, 41679 MiB
2026/11/23 18:06:10.667, 45 %, 41679 MiB
2026/11/23 18:06:11.667, 41 %, 41679 MiB
2026/11/23 18:06:12.667, 44 %, 41679 MiB
2026/11/23 18:06:13.668, 41 %, 41679 MiB
2026/11/23 18:06:14.668, 48 %, 41679 MiB
2026/11/23 18:06:15.668, 42 %, 41679 MiB
2026/11/23 18:06:16.668, 49 %, 41679 MiB
2026/11/23 18:06:17.669, 45 %, 41679 MiB
2026/11/23 18:06:18.669, 43 %, 41679 MiB
2026/11/23 18:06:19.669, 46 %, 41679 MiB
2026/11/23 18:06:20.670, 43 %, 41679 MiB
2026/11/23 18:06:21.670, 42 %, 41679 MiB
2026/11/23 18:06:22.670, 43 %, 41679 MiB
2026/11/23 18:06:23.670, 49 %, 41679 MiB
2026/11/23 18:06:24.671, 38 %, 41679 MiB
2026/11/23 18:06:25.671, 41 %, 41679 MiB
2026/11/23 18:06:26.672, 49 %, 41679 MiB
2026/11/23 18:06:27.672, 45 %, 41679 MiB
2026/11/23 18:06:28.672, 43 %, 41679 MiB
2026/11/23 18:06:29.672, 52 %, 41679 MiB
2026/11/23 18:06:30.673, 45 %, 41679 MiB
2026/11/23 18:06:31.673, 41 %, 41679 MiB
2026/11/23 18:06:32.674, 0 %, 41679 MiB
2026/11/23 18:06:33.674, 74 %, 41679 MiB
2026/11/23 18:06:34.674, 76 %, 41679 MiB
2026/11/23 18:06:35.675, 78 %, 41679 MiB
2026/11/23 18:06:36.675, 80 %, 41679 MiB
2026/11/23 18:06:37.675, 79 %, 41679 MiB
2026/11/23 18:06:38.675, 81 %, 41679 MiB
2026/11/23 18:06:39.676, 77 %, 41679 MiB
2026/11/23 18:06:40.676, 80 %, 41679 MiB
2026/11/23 18:06:41.676, 75 %, 41679 MiB
2026/11/23 18:06:42.677, 76 %, 41679 MiB
2026/11/23 18:06:43.677, 77 %, 41679 MiB
2026/11/23 18:06:44.677, 80 %, 41679 MiB
2026/11/23 18:06:45.678, 80 %, 41679 MiB
2026/11/23 18:06:46.678, 80 %, 41679 MiB
2026/11/23 18:06:47.678, 82 %, 41679 MiB
2026/11/23 18:06:48.679, 83 %, 41679 MiB
2026/11/23 18:06:49.679, 74 %, 41679 MiB
2026/11/23 18:06:50.679, 77 %, 41679 MiB
2026/11/23 18:06:51.680, 63 %, 41679 MiB
2026/11/23 18:06:52.680, 80 %, 41679 MiB
2026/11/23 18:06:53.680, 64 %, 41679 MiB
2026/11/23 18:06:54.681, 82 %, 41679 MiB
2026/11/23 18:06:55.681, 83 %, 41679 MiB
2026/11/23 18:06:56.681, 84 %, 41679 MiB
2026/11/23 18:06:57.682, 75 %, 41679 MiB
2026/11/23 18:06:58.682, 76 %, 41679 MiB
2026/11/23 18:06:59.682, 79 %, 41679 MiB
2026/11/23 18:07:00.682, 79 %, 41679 MiB
2026/11/23 18:07:01.683, 82 %, 41679 MiB
2026/11/23 18:07:02.683, 82 %, 41679 MiB
2026/11/23 18:07:03.683, 82 %, 41679 MiB
2026/11/23 18:07:04.684, 85 %, 41679 MiB
2026/11/23 18:07:05.684, 75 %, 41679 MiB
2026/11/23 18:07:06.684, 77 %, 41679 MiB
2026/11/23 18:07:07.684, 77 %, 41679 MiB
2026/11/23 18:07:08.685, 79 %, 41679 MiB
2026/11/23 18:07:09.685, 79 %, 41679 MiB
2026/11/23 18:07:10.685, 82 %, 41679 MiB
2026/11/23 18:07:11.685, 83 %, 41679 MiB
2026/11/23 18:07:12.686, 77 %, 41679 MiB
2026/11/23 18:07:13.686, 76 %, 41679 MiB
2026/11/23 18:07:14.686, 74 %, 41679 MiB
2026/11/23 18:07:15.686, 79 %, 41679 MiB
2026/11/23 18:07:16.687, 79 %, 41679 MiB
2026/11/23 18:07:17.687, 81 %, 41679 MiB
2026/11/23 18:07:18.687, 82 %, 41679 MiB
2026/11/23 18:07:19.687, 84 %, 41679 MiB
2026/11/23 18:07:20.688, 82 %, 41679 MiB
2026/11/23 18:07:21.688, 75 %, 41679 MiB
2026/11/23 18:07:22.688, 78 %, 41679 MiB
2026/11/23 18:07:23.688, 79 %, 41679 MiB
2026/11/23 18:07:24.689, 77 %, 41679 MiB
2026/11/23 18:07:25.689, 82 %, 41679 MiB
2026/11/23 18:07:26.689, 82 %, 41679 MiB
2026/11/23 18:07:27.690, 82 %, 41679 MiB
2026/11/23 18:07:28.690, 84 %, 41679 MiB
2026/11/23 18:07:29.768, 74 %, 41679 MiB
2026/11/23 18:07:30.778, 79 %, 41679 MiB
2026/11/23 18:07:31.778, 79 %, 41679 MiB
2026/11/23 18:07:32.778, 80 %, 41679 MiB
2026/11/23 18:07:33.778, 82 %, 41679 MiB
2026/11/23 18:07:34.779, 82 %, 41679 MiB
2026/11/23 18:07:35.779, 82 %, 41679 MiB
2026/11/23 18:07:36.779, 85 %, 41679 MiB
2026/11/23 18:07:37.779, 75 %, 41679 MiB
2026/11/23 18:07:38.780, 76 %, 41679 MiB
2026/11/23 18:07:39.780, 79 %, 41679 MiB
2026/11/23 18:07:40.780, 79 %, 41679 MiB
2026/11/23 18:07:41.780, 80 %, 41679 MiB
2026/11/23 18:07:42.781, 82 %, 41679 MiB
2026/11/23 18:07:43.781, 82 %, 41679 MiB
2026/11/23 18:07:44.781, 32 %, 41679 MiB
2026/11/23 18:07:45.781, 60 %, 41679 MiB
2026/11/23 18:07:46.782, 66 %, 41679 MiB
2026/11/23 18:07:47.782, 65 %, 41679 MiB
2026/11/23 18:07:48.782, 70 %, 41679 MiB
2026/11/23 18:07:49.783, 65 %, 41679 MiB
2026/11/23 18:07:50.783, 80 %, 41679 MiB
2026/11/23 18:07:51.783, 80 %, 41679 MiB
2026/11/23 18:07:52.784, 83 %, 41679 MiB
2026/11/23 18:07:53.784, 84 %, 41679 MiB
2026/11/23 18:07:54.784, 74 %, 41679 MiB
2026/11/23 18:07:55.785, 74 %, 41679 MiB
2026/11/23 18:07:56.785, 78 %, 41679 MiB
2026/11/23 18:07:57.785, 80 %, 41679 MiB
2026/11/23 18:07:58.786, 81 %, 41679 MiB
2026/11/23 18:07:59.786, 82 %, 41679 MiB
2026/11/23 18:08:00.786, 80 %, 41679 MiB
2026/11/23 18:08:01.787, 83 %, 41679 MiB
2026/11/23 18:08:02.787, 74 %, 41679 MiB
2026/11/23 18:08:03.787, 77 %, 41679 MiB
2026/11/23 18:08:04.788, 78 %, 41679 MiB
2026/11/23 18:08:05.788, 81 %, 41679 MiB
2026/11/23 18:08:06.789, 80 %, 41679 MiB
2026/11/23 18:08:07.789, 83 %, 41679 MiB
2026/11/23 18:08:08.789, 80 %, 41679 MiB
2026/11/23 18:08:09.790, 81 %, 41679 MiB
2026/11/23 18:08:10.790, 75 %, 41679 MiB
2026/11/23 18:08:11.790, 76 %, 41679 MiB
2026/11/23 18:08:12.791, 76 %, 41679 MiB
2026/11/23 18:08:13.791, 80 %, 41679 MiB
2026/11/23 18:08:14.791, 78 %, 41679 MiB
2026/11/23 18:08:15.791, 82 %, 41679 MiB
2026/11/23 18:08:16.792, 82 %, 41679 MiB
2026/11/23 18:08:17.792, 85 %, 41679 MiB
2026/11/23 18:08:18.792, 76 %, 41679 MiB
2026/11/23 18:08:19.793, 76 %, 41679 MiB
2026/11/23 18:08:20.793, 78 %, 41679 MiB
2026/11/23 18:08:21.793, 79 %, 41679 MiB
2026/11/23 18:08:22.794, 80 %, 41679 MiB
2026/11/23 18:08:23.794, 82 %, 41679 MiB
2026/11/23 18:08:24.794, 82 %, 41679 MiB
2026/11/23 18:08:25.795, 81 %, 41679 MiB
2026/11/23 18:08:26.795, 73 %, 41679 MiB
2026/11/23 18:08:27.795, 75 %, 41679 MiB
2026/11/23 18:08:28.796, 77 %, 41679 MiB
2026/11/23 18:08:29.796, 81 %, 41679 MiB
2026/11/23 18:08:30.796, 78 %, 41679 MiB
2026/11/23 18:08:31.796, 81 %, 41679 MiB
2026/11/23 18:08:32.797, 82 %, 41679 MiB
2026/11/23 18:08:33.797, 85 %, 41679 MiB
2026/11/23 18:08:34.797, 76 %, 41679 MiB
2026/11/23 18:08:35.798, 76 %, 41679 MiB
2026/11/23 18:08:36.798, 79 %, 41679 MiB
2026/11/23 18:08:37.798, 80 %, 41679 MiB
2026/11/23 18:08:38.798, 82 %, 41679 MiB
2026/11/23 18:08:39.799, 82 %, 41679 MiB
2026/11/23 18:08:40.799, 85 %, 41679 MiB
2026/11/23 18:08:41.799, 82 %, 41679 MiB
2026/11/23 18:08:42.799, 76 %, 41679 MiB
2026/11/23 18:08:43.800, 76 %, 41679 MiB
2026/11/23 18:08:44.800, 79 %, 41679 MiB
2026/11/23 18:08:45.800, 80 %, 41679 MiB
2026/11/23 18:08:46.801, 82 %, 41679 MiB
2026/11/23 18:08:47.801, 82 %, 41679 MiB
2026/11/23 18:08:48.801, 82 %, 41679 MiB
2026/11/23 18:08:49.801, 83 %, 41679 MiB
2026/11/23 18:08:50.802, 75 %, 41679 MiB
2026/11/23 18:08:51.802, 76 %, 41679 MiB
2026/11/23 18:08:52.802, 79 %, 41679 MiB
2026/11/23 18:08:53.803, 73 %, 41679 MiB
2026/11/23 18:08:54.803, 80 %, 41679 MiB
2026/11/23 18:08:55.803, 82 %, 41679 MiB
2026/11/23 18:08:56.803, 82 %, 41679 MiB
2026/11/23 18:08:57.804, 83 %, 41679 MiB
2026/11/23 18:08:58.804, 75 %, 41679 MiB
2026/11/23 18:08:59.804, 78 %, 41679 MiB
2026/11/23 18:09:00.805, 79 %, 41679 MiB
2026/11/23 18:09:01.805, 82 %, 41679 MiB
2026/11/23 18:09:02.805, 82 %, 41679 MiB
2026/11/23 18:09:03.805, 82 %, 41679 MiB
2026/11/23 18:09:04.806, 83 %, 41679 MiB
2026/11/23 18:09:05.806, 85 %, 41679 MiB
2026/11/23 18:09:06.806, 63 %, 41679 MiB
2026/11/23 18:09:07.807, 76 %, 41679 MiB
2026/11/23 18:09:08.807, 78 %, 41679 MiB
2026/11/23 18:09:09.807, 79 %, 41679 MiB
2026/11/23 18:09:10.808, 80 %, 41679 MiB
2026/11/23 18:09:11.808, 82 %, 41679 MiB
2026/11/23 18:09:12.808, 82 %, 41679 MiB
2026/11/23 18:09:13.809, 85 %, 41679 MiB
2026/11/23 18:09:14.809, 73 %, 41679 MiB
2026/11/23 18:09:15.809, 76 %, 41679 MiB
2026/11/23 18:09:16.810, 66 %, 41679 MiB
2026/11/23 18:09:17.810, 77 %, 41679 MiB
2026/11/23 18:09:18.810, 82 %, 41679 MiB
2026/11/23 18:09:19.810, 82 %, 41679 MiB
2026/11/23 18:09:20.811, 82 %, 41679 MiB
2026/11/23 18:09:21.811, 82 %, 41679 MiB
2026/11/23 18:09:22.811, 76 %, 41679 MiB
2026/11/23 18:09:23.812, 76 %, 41679 MiB
2026/11/23 18:09:24.812, 79 %, 41679 MiB
2026/11/23 18:09:25.812, 79 %, 41679 MiB
2026/11/23 18:09:26.812, 82 %, 41679 MiB
2026/11/23 18:09:27.813, 82 %, 41679 MiB
2026/11/23 18:09:28.813, 84 %, 41679 MiB
2026/11/23 18:09:29.813, 82 %, 41679 MiB
2026/11/23 18:09:30.814, 75 %, 41679 MiB
2026/11/23 18:09:31.814, 76 %, 41679 MiB
2026/11/23 18:09:32.814, 79 %, 41679 MiB
2026/11/23 18:09:33.815, 79 %, 41679 MiB
2026/11/23 18:09:34.815, 79 %, 41679 MiB
2026/11/23 18:09:35.815, 82 %, 41679 MiB
2026/11/23 18:09:36.815, 84 %, 41679 MiB
2026/11/23 18:09:37.816, 84 %, 41679 MiB
2026/11/23 18:09:38.816, 73 %, 41679 MiB
2026/11/23 18:09:39.816, 78 %, 41679 MiB
2026/11/23 18:09:40.817, 79 %, 41679 MiB
2026/11/23 18:09:41.817, 79 %, 41679 MiB
2026/11/23 18:09:42.818, 81 %, 41679 MiB
2026/11/23 18:09:43.818, 82 %, 41679 MiB
2026/11/23 18:09:44.818, 82 %, 41679 MiB
2026/11/23 18:09:45.818, 83 %, 41679 MiB
2026/11/23 18:09:46.819, 76 %, 41679 MiB
2026/11/23 18:09:47.819, 76 %, 41679 MiB
2026/11/23 18:09:48.819, 79 %, 41679 MiB
2026/11/23 18:09:49.820, 79 %, 41679 MiB
2026/11/23 18:09:50.820, 79 %, 41679 MiB
2026/11/23 18:09:51.820, 81 %, 41679 MiB
2026/11/23 18:09:52.821, 85 %, 41679 MiB
2026/11/23 18:09:53.821, 81 %, 41679 MiB
2026/11/23 18:09:54.821, 61 %, 41679 MiB
2026/11/23 18:09:55.821, 61 %, 41679 MiB
2026/11/23 18:09:56.822, 42 %, 41679 MiB
2026/11/23 18:09:57.822, 0 %, 0 MiB
2026/11/23 18:09:58.822, 0 %, 0 MiB
2026/11/23 18:09:59.823, 0 %, 0 MiB
2026/11/23 18:10:00.823, 0 %, 0 MiB
2026/11/23 18:10:01.823, 0 %, 0 MiB
2026/11/23 18:10:02.824, 0 %, 0 MiB
2026/11/23 18:10:03.824, 0 %, 0 MiB
2026/11/23 18:10:04.824, 0 %, 0 MiB
2026/11/23 18:10:05.825, 0 %, 0 MiB
2026/11/23 18:10:06.825, 0 %, 0 MiB
2026/11/23 18:10:07.825, 0 %, 0 MiB
2026/11/23 18:10:08.826, 0 %, 0 MiB
2026/11/23 18:10:09.826, 0 %, 505 MiB
2026/11/23 18:10:10.828, 0 %, 865 MiB
2026/11/23 18:10:11.903, 1 %, 865 MiB
2026/11/23 18:10:12.903, 0 %, 791 MiB
2026/11/23 18:10:13.904, 0 %, 791 MiB
2026/11/23 18:10:14.904, 0 %, 791 MiB
2026/11/23 18:10:15.904, 6 %, 2809 MiB
2026/11/23 18:10:16.904, 9 %, 39715 MiB
2026/11/23 18:10:17.904, 16 %, 39841 MiB
2026/11/23 18:10:18.905, 0 %, 41717 MiB
2026/11/23 18:10:19.905, 19 %, 41717 MiB
2026/11/23 18:10:20.905, 15 %, 41717 MiB
2026/11/23 18:10:21.905, 29 %, 41717 MiB
2026/11/23 18:10:22.906, 22 %, 41717 MiB
2026/11/23 18:10:23.906, 18 %, 41717 MiB
2026/11/23 18:10:24.906, 19 %, 41717 MiB
2026/11/23 18:10:25.907, 18 %, 41717 MiB
2026/11/23 18:10:26.907, 24 %, 41717 MiB
2026/11/23 18:10:27.907, 19 %, 41717 MiB
2026/11/23 18:10:28.908, 7 %, 41717 MiB
2026/11/23 18:10:29.908, 25 %, 41717 MiB
2026/11/23 18:10:30.908, 30 %, 41717 MiB
2026/11/23 18:10:31.909, 0 %, 41717 MiB
2026/11/23 18:10:32.909, 29 %, 41717 MiB
2026/11/23 18:10:33.909, 40 %, 41717 MiB
2026/11/23 18:10:34.910, 45 %, 41717 MiB
2026/11/23 18:10:35.910, 43 %, 41717 MiB
2026/11/23 18:10:36.910, 41 %, 41717 MiB
2026/11/23 18:10:37.911, 38 %, 41717 MiB
2026/11/23 18:10:38.911, 39 %, 41717 MiB
2026/11/23 18:10:39.911, 38 %, 41717 MiB
2026/11/23 18:10:40.912, 43 %, 41717 MiB
2026/11/23 18:10:41.912, 43 %, 41717 MiB
2026/11/23 18:10:42.912, 44 %, 41717 MiB
2026/11/23 18:10:43.912, 43 %, 41717 MiB
2026/11/23 18:10:44.913, 43 %, 41717 MiB
2026/11/23 18:10:45.913, 43 %, 41717 MiB
2026/11/23 18:10:46.913, 40 %, 41717 MiB
2026/11/23 18:10:47.914, 22 %, 41723 MiB
2026/11/23 18:10:48.914, 24 %, 41723 MiB
2026/11/23 18:10:49.914, 11 %, 41723 MiB
2026/11/23 18:10:50.915, 8 %, 41723 MiB
2026/11/23 18:10:51.915, 17 %, 41723 MiB
2026/11/23 18:10:52.915, 16 %, 41723 MiB
2026/11/23 18:10:53.987, 29 %, 41723 MiB
2026/11/23 18:10:54.987, 18 %, 41723 MiB
2026/11/23 18:10:55.988, 29 %, 41723 MiB
2026/11/23 18:10:56.988, 22 %, 41723 MiB
2026/11/23 18:10:57.988, 7 %, 41723 MiB
2026/11/23 18:10:58.989, 29 %, 41723 MiB
2026/11/23 18:10:59.989, 41 %, 41723 MiB
2026/11/23 18:11:00.989, 42 %, 41723 MiB
2026/11/23 18:11:01.989, 45 %, 41723 MiB
2026/11/23 18:11:02.990, 37 %, 41723 MiB
2026/11/23 18:11:03.990, 44 %, 41723 MiB
2026/11/23 18:11:04.990, 39 %, 41723 MiB
2026/11/23 18:11:05.991, 46 %, 41723 MiB
2026/11/23 18:11:06.991, 40 %, 41723 MiB
2026/11/23 18:11:07.991, 45 %, 41723 MiB
2026/11/23 18:11:08.991, 26 %, 41723 MiB
2026/11/23 18:11:09.992, 34 %, 41723 MiB
2026/11/23 18:11:10.992, 38 %, 41723 MiB
2026/11/23 18:11:11.992, 41 %, 41723 MiB
2026/11/23 18:11:12.993, 42 %, 41723 MiB
2026/11/23 18:11:13.993, 38 %, 41723 MiB
2026/11/23 18:11:14.993, 39 %, 41723 MiB
2026/11/23 18:11:15.994, 44 %, 41723 MiB
2026/11/23 18:11:16.994, 28 %, 41723 MiB
2026/11/23 18:11:17.994, 22 %, 41723 MiB
2026/11/23 18:11:18.995, 18 %, 41723 MiB
2026/11/23 18:11:19.995, 22 %, 41723 MiB
2026/11/23 18:11:20.995, 7 %, 41723 MiB
2026/11/23 18:11:21.996, 24 %, 41723 MiB
2026/11/23 18:11:22.996, 30 %, 41723 MiB
2026/11/23 18:11:23.996, 32 %, 41723 MiB
2026/11/23 18:11:24.996, 43 %, 41723 MiB
2026/11/23 18:11:25.997, 43 %, 41723 MiB
2026/11/23 18:11:26.997, 41 %, 41723 MiB
2026/11/23 18:11:27.997, 42 %, 41723 MiB
2026/11/23 18:11:28.998, 42 %, 41723 MiB
2026/11/23 18:11:29.998, 45 %, 41723 MiB
2026/11/23 18:11:30.998, 42 %, 41723 MiB
2026/11/23 18:11:31.998, 37 %, 41723 MiB
2026/11/23 18:11:32.999, 42 %, 41723 MiB
2026/11/23 18:11:33.999, 48 %, 41723 MiB
2026/11/23 18:11:34.999, 43 %, 41723 MiB
2026/11/23 18:11:36.000, 44 %, 41723 MiB
2026/11/23 18:11:37.000, 48 %, 41723 MiB
2026/11/23 18:11:38.000, 45 %, 41723 MiB
2026/11/23 18:11:39.000, 43 %, 41723 MiB
2026/11/23 18:11:40.001, 39 %, 41723 MiB
2026/11/23 18:11:41.001, 43 %, 41723 MiB
2026/11/23 18:11:42.001, 0 %, 41723 MiB
2026/11/23 18:11:43.002, 46 %, 41723 MiB
2026/11/23 18:11:44.002, 45 %, 41723 MiB
2026/11/23 18:11:45.002, 32 %, 41723 MiB
2026/11/23 18:11:46.002, 38 %, 41723 MiB
2026/11/23 18:11:47.003, 40 %, 41723 MiB
2026/11/23 18:11:48.003, 44 %, 41723 MiB
2026/11/23 18:11:49.003, 40 %, 41723 MiB
2026/11/23 18:11:50.003, 50 %, 41723 MiB
2026/11/23 18:11:51.004, 47 %, 41723 MiB
2026/11/23 18:11:52.004, 46 %, 41723 MiB
2026/11/23 18:11:53.004, 59 %, 41723 MiB
2026/11/23 18:11:54.004, 47 %, 41723 MiB
2026/11/23 18:11:55.005, 43 %, 41723 MiB
2026/11/23 18:11:56.005, 38 %, 41723 MiB
2026/11/23 18:11:57.005, 52 %, 41723 MiB
2026/11/23 18:11:58.006, 46 %, 41723 MiB
2026/11/23 18:11:59.006, 44 %, 41723 MiB
2026/11/23 18:12:00.006, 57 %, 41723 MiB
2026/11/23 18:12:01.006, 40 %, 41723 MiB
2026/11/23 18:12:02.007, 47 %, 41723 MiB
2026/11/23 18:12:03.007, 45 %, 41723 MiB
2026/11/23 18:12:04.007, 47 %, 41723 MiB
2026/11/23 18:12:05.007, 47 %, 41723 MiB
2026/11/23 18:12:06.008, 45 %, 41723 MiB
2026/11/23 18:12:07.008, 35 %, 41723 MiB
2026/11/23 18:12:08.008, 36 %, 41723 MiB
2026/11/23 18:12:09.009, 52 %, 41723 MiB
2026/11/23 18:12:10.009, 48 %, 41723 MiB
2026/11/23 18:12:11.009, 41 %, 41723 MiB
2026/11/23 18:12:12.009, 44 %, 41723 MiB
2026/11/23 18:12:13.010, 51 %, 41723 MiB
2026/11/23 18:12:14.010, 46 %, 41723 MiB
2026/11/23 18:12:15.010, 41 %, 41723 MiB
2026/11/23 18:12:16.011, 58 %, 41723 MiB
2026/11/23 18:12:17.011, 48 %, 41723 MiB
2026/11/23 18:12:18.011, 47 %, 41723 MiB
2026/11/23 18:12:19.011, 54 %, 41723 MiB
2026/11/23 18:12:20.012, 49 %, 41723 MiB
2026/11/23 18:12:21.012, 45 %, 41723 MiB
2026/11/23 18:12:22.012, 38 %, 41723 MiB
2026/11/23 18:12:23.012, 48 %, 41723 MiB
2026/11/23 18:12:24.013, 48 %, 41723 MiB
2026/11/23 18:12:25.013, 47 %, 41723 MiB
2026/11/23 18:12:26.013, 56 %, 41723 MiB
2026/11/23 18:12:27.013, 50 %, 41723 MiB
2026/11/23 18:12:28.014, 45 %, 41723 MiB
2026/11/23 18:12:29.014, 44 %, 41723 MiB
2026/11/23 18:12:30.014, 29 %, 41723 MiB
2026/11/23 18:12:31.014, 36 %, 41723 MiB
2026/11/23 18:12:32.015, 46 %, 41723 MiB
2026/11/23 18:12:33.015, 46 %, 41723 MiB
2026/11/23 18:12:34.015, 45 %, 41723 MiB
2026/11/23 18:12:35.015, 57 %, 41723 MiB
2026/11/23 18:12:36.016, 46 %, 41723 MiB
2026/11/23 18:12:37.016, 46 %, 41723 MiB
2026/11/23 18:12:38.016, 44 %, 41723 MiB
2026/11/23 18:12:39.017, 51 %, 41723 MiB
2026/11/23 18:12:40.017, 46 %, 41723 MiB
2026/11/23 18:12:41.017, 42 %, 41723 MiB
2026/11/23 18:12:42.017, 59 %, 41723 MiB
2026/11/23 18:12:43.018, 48 %, 41723 MiB
2026/11/23 18:12:44.018, 42 %, 41723 MiB
2026/11/23 18:12:45.018, 59 %, 41723 MiB
2026/11/23 18:12:46.019, 47 %, 41723 MiB
2026/11/23 18:12:47.019, 45 %, 41723 MiB
2026/11/23 18:12:48.019, 40 %, 41723 MiB
2026/11/23 18:12:49.019, 59 %, 41723 MiB
2026/11/23 18:12:50.020, 47 %, 41723 MiB
2026/11/23 18:12:51.020, 43 %, 41723 MiB
2026/11/23 18:12:52.020, 48 %, 41723 MiB
2026/11/23 18:12:53.021, 42 %, 41723 MiB
2026/11/23 18:12:54.021, 0 %, 41723 MiB
2026/11/23 18:12:55.021, 47 %, 41723 MiB
2026/11/23 18:12:56.021, 79 %, 41723 MiB
2026/11/23 18:12:57.022, 78 %, 41723 MiB
2026/11/23 18:12:58.461, 78 %, 41723 MiB
2026/11/23 18:12:59.462, 78 %, 41723 MiB
2026/11/23 18:13:00.462, 76 %, 41723 MiB
2026/11/23 18:13:01.462, 78 %, 41723 MiB
2026/11/23 18:13:02.463, 78 %, 41723 MiB
2026/11/23 18:13:03.463, 82 %, 41723 MiB
2026/11/23 18:13:04.533, 78 %, 41723 MiB
2026/11/23 18:13:05.533, 82 %, 41723 MiB
2026/11/23 18:13:06.533, 81 %, 41723 MiB
2026/11/23 18:13:07.534, 79 %, 41723 MiB
2026/11/23 18:13:08.534, 78 %, 41723 MiB
2026/11/23 18:13:09.534, 78 %, 41723 MiB
2026/11/23 18:13:10.535, 89 %, 41723 MiB
2026/11/23 18:13:11.535, 78 %, 41723 MiB
2026/11/23 18:13:12.535, 83 %, 41723 MiB
2026/11/23 18:13:13.536, 79 %, 41723 MiB
2026/11/23 18:13:14.536, 77 %, 41723 MiB
2026/11/23 18:13:15.536, 89 %, 41723 MiB
2026/11/23 18:13:16.536, 78 %, 41723 MiB
2026/11/23 18:13:17.537, 78 %, 41723 MiB
2026/11/23 18:13:18.537, 78 %, 41723 MiB
2026/11/23 18:13:19.537, 89 %, 41723 MiB
2026/11/23 18:13:20.538, 78 %, 41723 MiB
2026/11/23 18:13:21.538, 89 %, 41723 MiB
2026/11/23 18:13:22.538, 88 %, 41723 MiB
2026/11/23 18:13:23.538, 75 %, 41723 MiB
2026/11/23 18:13:24.539, 80 %, 41723 MiB
2026/11/23 18:13:25.539, 81 %, 41723 MiB
2026/11/23 18:13:26.539, 69 %, 41723 MiB
2026/11/23 18:13:27.540, 81 %, 41723 MiB
2026/11/23 18:13:28.540, 87 %, 41723 MiB
2026/11/23 18:13:29.541, 78 %, 41723 MiB
2026/11/23 18:13:30.541, 37 %, 41723 MiB
2026/11/23 18:13:31.541, 77 %, 41723 MiB
2026/11/23 18:13:32.541, 77 %, 41723 MiB
2026/11/23 18:13:33.542, 78 %, 41723 MiB
2026/11/23 18:13:34.542, 76 %, 41723 MiB
2026/11/23 18:13:35.542, 78 %, 41723 MiB
2026/11/23 18:13:36.543, 76 %, 41723 MiB
2026/11/23 18:13:37.543, 76 %, 41723 MiB
2026/11/23 18:13:38.543, 87 %, 41723 MiB
2026/11/23 18:13:39.543, 80 %, 41723 MiB
2026/11/23 18:13:40.544, 76 %, 41723 MiB
2026/11/23 18:13:41.544, 88 %, 41723 MiB
2026/11/23 18:13:42.544, 54 %, 41723 MiB
2026/11/23 18:13:43.545, 84 %, 41723 MiB
2026/11/23 18:13:44.545, 79 %, 41723 MiB
2026/11/23 18:13:45.545, 76 %, 41723 MiB
2026/11/23 18:13:46.545, 84 %, 41723 MiB
2026/11/23 18:13:47.546, 77 %, 41723 MiB
2026/11/23 18:13:48.546, 85 %, 41723 MiB
2026/11/23 18:13:49.546, 50 %, 41723 MiB
2026/11/23 18:13:50.547, 80 %, 41723 MiB
2026/11/23 18:13:51.547, 79 %, 41723 MiB
2026/11/23 18:13:52.547, 88 %, 41723 MiB
2026/11/23 18:13:53.547, 88 %, 41723 MiB
2026/11/23 18:13:54.548, 76 %, 41723 MiB
2026/11/23 18:13:55.548, 76 %, 41723 MiB
2026/11/23 18:13:56.548, 78 %, 41723 MiB
2026/11/23 18:13:57.549, 86 %, 41723 MiB
2026/11/23 18:13:58.549, 87 %, 41723 MiB
2026/11/23 18:13:59.549, 86 %, 41723 MiB
2026/11/23 18:14:00.550, 77 %, 41723 MiB
2026/11/23 18:14:01.550, 74 %, 41723 MiB
2026/11/23 18:14:02.550, 77 %, 41723 MiB
2026/11/23 18:14:03.550, 70 %, 41723 MiB
2026/11/23 18:14:04.551, 78 %, 41723 MiB
2026/11/23 18:14:05.551, 78 %, 41723 MiB
2026/11/23 18:14:06.551, 78 %, 41723 MiB
2026/11/23 18:14:07.551, 83 %, 41723 MiB
2026/11/23 18:14:08.552, 78 %, 41723 MiB
2026/11/23 18:14:09.552, 83 %, 41723 MiB
2026/11/23 18:14:10.552, 89 %, 41723 MiB
2026/11/23 18:14:11.552, 77 %, 41723 MiB
2026/11/23 18:14:12.553, 78 %, 41723 MiB
2026/11/23 18:14:13.553, 78 %, 41723 MiB
2026/11/23 18:14:14.553, 78 %, 41723 MiB
2026/11/23 18:14:15.554, 29 %, 41723 MiB
2026/11/23 18:14:16.554, 78 %, 41723 MiB
2026/11/23 18:14:17.554, 78 %, 41723 MiB
2026/11/23 18:14:18.555, 78 %, 41723 MiB
2026/11/23 18:14:19.555, 87 %, 41723 MiB
2026/11/23 18:14:20.555, 78 %, 41723 MiB
2026/11/23 18:14:21.555, 89 %, 41723 MiB
2026/11/23 18:14:22.556, 43 %, 41723 MiB
2026/11/23 18:14:23.556, 89 %, 41723 MiB
2026/11/23 18:14:24.556, 77 %, 41723 MiB
2026/11/23 18:14:25.557, 89 %, 41723 MiB
2026/11/23 18:14:26.557, 78 %, 41723 MiB
2026/11/23 18:14:27.557, 79 %, 41723 MiB
2026/11/23 18:14:28.557, 74 %, 41723 MiB
2026/11/23 18:14:29.558, 84 %, 41723 MiB
2026/11/23 18:14:30.558, 87 %, 41723 MiB
2026/11/23 18:14:31.558, 74 %, 41723 MiB
2026/11/23 18:14:32.559, 87 %, 41723 MiB
2026/11/23 18:14:33.559, 78 %, 41723 MiB
2026/11/23 18:14:34.559, 77 %, 41723 MiB
2026/11/23 18:14:35.560, 78 %, 41723 MiB
2026/11/23 18:14:36.560, 78 %, 41723 MiB
2026/11/23 18:14:37.560, 77 %, 41723 MiB
2026/11/23 18:14:38.560, 81 %, 41723 MiB
2026/11/23 18:14:39.561, 81 %, 41723 MiB
2026/11/23 18:14:40.561, 42 %, 41723 MiB
2026/11/23 18:14:41.561, 84 %, 41723 MiB
2026/11/23 18:14:42.562, 84 %, 41723 MiB
2026/11/23 18:14:43.562, 84 %, 41723 MiB
2026/11/23 18:14:44.562, 78 %, 41723 MiB
2026/11/23 18:14:45.563, 78 %, 41723 MiB
2026/11/23 18:14:46.563, 77 %, 41723 MiB
2026/11/23 18:14:47.563, 89 %, 41723 MiB
2026/11/23 18:14:48.564, 56 %, 41723 MiB
2026/11/23 18:14:49.564, 77 %, 41723 MiB
2026/11/23 18:14:50.564, 78 %, 41723 MiB
2026/11/23 18:14:51.565, 88 %, 41723 MiB
2026/11/23 18:14:52.565, 77 %, 41723 MiB
2026/11/23 18:14:53.565, 89 %, 41723 MiB
2026/11/23 18:14:54.566, 89 %, 41723 MiB
2026/11/23 18:14:56.021, 89 %, 41723 MiB
2026/11/23 18:14:57.021, 75 %, 41723 MiB
2026/11/23 18:14:58.021, 88 %, 41723 MiB
2026/11/23 18:14:59.021, 77 %, 41723 MiB
2026/11/23 18:15:00.022, 74 %, 41723 MiB
2026/11/23 18:15:01.022, 86 %, 41723 MiB
2026/11/23 18:15:02.022, 79 %, 41723 MiB
2026/11/23 18:15:03.023, 75 %, 41723 MiB
2026/11/23 18:15:04.023, 73 %, 41723 MiB
2026/11/23 18:15:05.023, 74 %, 41723 MiB
2026/11/23 18:15:06.023, 78 %, 41723 MiB
2026/11/23 18:15:07.024, 78 %, 41723 MiB
2026/11/23 18:15:08.024, 77 %, 41723 MiB
2026/11/23 18:15:09.024, 56 %, 41723 MiB
2026/11/23 18:15:10.025, 79 %, 41723 MiB
2026/11/23 18:15:11.025, 82 %, 41723 MiB
2026/11/23 18:15:12.025, 80 %, 41723 MiB
2026/11/23 18:15:13.025, 76 %, 41723 MiB
2026/11/23 18:15:14.026, 77 %, 41723 MiB
2026/11/23 18:15:15.026, 76 %, 41723 MiB
2026/11/23 18:15:16.026, 76 %, 41723 MiB
2026/11/23 18:15:17.027, 86 %, 41723 MiB
2026/11/23 18:15:18.027, 89 %, 41723 MiB
2026/11/23 18:15:19.027, 76 %, 41723 MiB
2026/11/23 18:15:20.028, 81 %, 41723 MiB
2026/11/23 18:15:21.028, 79 %, 41723 MiB
2026/11/23 18:15:22.028, 76 %, 41723 MiB
2026/11/23 18:15:23.028, 88 %, 41723 MiB
2026/11/23 18:15:24.029, 78 %, 41723 MiB
2026/11/23 18:15:25.029, 77 %, 41723 MiB
2026/11/23 18:15:26.029, 76 %, 41723 MiB
2026/11/23 18:15:27.030, 76 %, 41723 MiB
2026/11/23 18:15:28.030, 86 %, 41723 MiB
2026/11/23 18:15:29.030, 88 %, 41723 MiB
2026/11/23 18:15:30.031, 77 %, 41723 MiB
2026/11/23 18:15:31.031, 86 %, 41723 MiB
2026/11/23 18:15:32.031, 82 %, 41723 MiB
2026/11/23 18:15:33.032, 86 %, 41723 MiB
2026/11/23 18:15:34.032, 72 %, 41723 MiB
2026/11/23 18:15:35.032, 86 %, 41723 MiB
2026/11/23 18:15:36.032, 75 %, 41723 MiB
2026/11/23 18:15:37.033, 74 %, 41723 MiB
2026/11/23 18:15:38.033, 77 %, 41723 MiB
2026/11/23 18:15:39.033, 54 %, 41723 MiB
2026/11/23 18:15:40.034, 76 %, 41723 MiB
2026/11/23 18:15:41.034, 77 %, 41723 MiB
2026/11/23 18:15:42.034, 78 %, 41723 MiB
2026/11/23 18:15:43.034, 81 %, 41723 MiB
2026/11/23 18:15:44.035, 80 %, 41723 MiB
2026/11/23 18:15:45.035, 76 %, 41723 MiB
2026/11/23 18:15:46.035, 76 %, 41723 MiB
2026/11/23 18:15:47.036, 76 %, 41723 MiB
2026/11/23 18:15:48.036, 77 %, 41723 MiB
2026/11/23 18:15:49.036, 76 %, 41723 MiB
2026/11/23 18:15:50.036, 76 %, 41723 MiB
2026/11/23 18:15:51.037, 75 %, 41723 MiB
2026/11/23 18:15:52.037, 76 %, 41723 MiB
2026/11/23 18:15:53.037, 85 %, 41723 MiB
2026/11/23 18:15:54.038, 89 %, 41723 MiB
2026/11/23 18:15:55.038, 79 %, 41723 MiB
2026/11/23 18:15:56.038, 80 %, 41723 MiB
2026/11/23 18:15:57.038, 78 %, 41723 MiB
2026/11/23 18:15:58.039, 88 %, 41723 MiB
2026/11/23 18:15:59.039, 89 %, 41723 MiB
2026/11/23 18:16:00.039, 83 %, 41723 MiB
2026/11/23 18:16:01.040, 90 %, 41723 MiB
2026/11/23 18:16:02.040, 87 %, 41723 MiB
2026/11/23 18:16:03.040, 89 %, 41723 MiB
2026/11/23 18:16:04.041, 74 %, 41723 MiB
2026/11/23 18:16:05.041, 87 %, 41723 MiB
2026/11/23 18:16:06.041, 87 %, 41723 MiB
2026/11/23 18:16:07.041, 77 %, 41723 MiB
2026/11/23 18:16:08.042, 79 %, 41723 MiB
2026/11/23 18:16:09.042, 77 %, 41723 MiB
2026/11/23 18:16:10.042, 72 %, 41723 MiB
2026/11/23 18:16:11.042, 77 %, 41723 MiB
2026/11/23 18:16:12.043, 77 %, 41723 MiB
2026/11/23 18:16:13.043, 77 %, 41723 MiB
2026/11/23 18:16:14.044, 80 %, 41723 MiB
2026/11/23 18:16:15.044, 77 %, 41723 MiB
2026/11/23 18:16:16.044, 80 %, 41723 MiB
2026/11/23 18:16:17.045, 80 %, 41723 MiB
2026/11/23 18:16:18.045, 88 %, 41723 MiB
2026/11/23 18:16:19.045, 80 %, 41723 MiB
2026/11/23 18:16:20.045, 49 %, 41723 MiB
2026/11/23 18:16:21.046, 78 %, 41723 MiB
2026/11/23 18:16:22.046, 78 %, 41723 MiB
2026/11/23 18:16:23.046, 78 %, 41723 MiB
2026/11/23 18:16:24.047, 84 %, 41723 MiB
2026/11/23 18:16:25.047, 78 %, 41723 MiB
2026/11/23 18:16:26.047, 78 %, 41723 MiB
2026/11/23 18:16:27.047, 78 %, 41723 MiB
2026/11/23 18:16:28.048, 86 %, 41723 MiB
2026/11/23 18:16:29.048, 89 %, 41723 MiB
2026/11/23 18:16:30.048, 48 %, 41723 MiB
2026/11/23 18:16:31.048, 83 %, 41723 MiB
2026/11/23 18:16:32.049, 77 %, 41723 MiB
2026/11/23 18:16:33.049, 89 %, 41723 MiB
2026/11/23 18:16:34.049, 87 %, 41723 MiB
2026/11/23 18:16:35.050, 75 %, 41723 MiB
2026/11/23 18:16:36.050, 74 %, 41723 MiB
2026/11/23 18:16:37.050, 87 %, 41723 MiB
2026/11/23 18:16:38.051, 75 %, 41723 MiB
2026/11/23 18:16:39.051, 74 %, 41723 MiB
2026/11/23 18:16:40.051, 77 %, 41723 MiB
2026/11/23 18:16:41.051, 77 %, 41723 MiB
2026/11/23 18:16:42.052, 74 %, 41723 MiB
2026/11/23 18:16:43.052, 76 %, 41723 MiB
2026/11/23 18:16:44.052, 78 %, 41723 MiB
2026/11/23 18:16:45.053, 78 %, 41723 MiB
2026/11/23 18:16:46.053, 77 %, 41723 MiB
2026/11/23 18:16:47.053, 81 %, 41723 MiB
2026/11/23 18:16:48.053, 78 %, 41723 MiB
2026/11/23 18:16:49.054, 70 %, 41723 MiB
2026/11/23 18:16:50.054, 76 %, 41723 MiB
2026/11/23 18:16:51.054, 77 %, 41723 MiB
2026/11/23 18:16:52.054, 69 %, 41723 MiB
2026/11/23 18:16:53.055, 83 %, 41723 MiB
2026/11/23 18:16:54.055, 88 %, 41723 MiB
2026/11/23 18:16:55.055, 85 %, 41723 MiB
2026/11/23 18:16:56.056, 84 %, 41723 MiB
2026/11/23 18:16:57.056, 57 %, 41723 MiB
2026/11/23 18:16:58.056, 86 %, 41723 MiB
2026/11/23 18:16:59.056, 88 %, 41723 MiB
2026/11/23 18:17:00.057, 88 %, 41723 MiB
2026/11/23 18:17:01.057, 88 %, 41723 MiB
2026/11/23 18:17:02.057, 78 %, 41723 MiB
2026/11/23 18:17:03.058, 89 %, 41723 MiB
2026/11/23 18:17:04.058, 76 %, 41723 MiB
2026/11/23 18:17:05.058, 76 %, 41723 MiB
2026/11/23 18:17:06.058, 52 %, 41723 MiB
2026/11/23 18:17:07.059, 75 %, 41723 MiB
2026/11/23 18:17:08.059, 67 %, 41723 MiB
2026/11/23 18:17:09.059, 87 %, 41723 MiB
2026/11/23 18:17:10.060, 86 %, 41723 MiB
2026/11/23 18:17:11.060, 87 %, 41723 MiB
2026/11/23 18:17:12.060, 78 %, 41723 MiB
2026/11/23 18:17:13.061, 78 %, 41723 MiB
2026/11/23 18:17:14.061, 72 %, 41723 MiB
2026/11/23 18:17:15.061, 78 %, 41723 MiB
2026/11/23 18:17:16.061, 78 %, 41723 MiB
2026/11/23 18:17:17.062, 79 %, 41723 MiB
2026/11/23 18:17:18.062, 78 %, 41723 MiB
2026/11/23 18:17:19.062, 87 %, 41723 MiB
2026/11/23 18:17:20.063, 89 %, 41723 MiB
2026/11/23 18:17:21.063, 70 %, 41723 MiB
2026/11/23 18:17:22.063, 78 %, 41723 MiB
2026/11/23 18:17:23.063, 78 %, 41723 MiB
2026/11/23 18:17:24.064, 78 %, 41723 MiB
2026/11/23 18:17:25.064, 78 %, 41723 MiB
2026/11/23 18:17:26.064, 89 %, 41723 MiB
2026/11/23 18:17:27.065, 86 %, 41723 MiB
2026/11/23 18:17:28.065, 88 %, 41723 MiB
2026/11/23 18:17:29.065, 58 %, 41723 MiB
2026/11/23 18:17:30.066, 90 %, 41723 MiB
2026/11/23 18:17:31.066, 89 %, 41723 MiB
2026/11/23 18:17:32.066, 89 %, 41723 MiB
2026/11/23 18:17:33.066, 88 %, 41723 MiB
2026/11/23 18:17:34.067, 77 %, 41723 MiB
2026/11/23 18:17:35.067, 89 %, 41723 MiB
2026/11/23 18:17:36.067, 80 %, 41723 MiB
2026/11/23 18:17:37.068, 83 %, 41723 MiB
2026/11/23 18:17:38.068, 72 %, 41723 MiB
2026/11/23 18:17:39.068, 80 %, 41723 MiB
2026/11/23 18:17:40.068, 57 %, 41723 MiB
2026/11/23 18:17:41.069, 77 %, 41723 MiB
2026/11/23 18:17:42.069, 77 %, 41723 MiB
2026/11/23 18:17:43.069, 78 %, 41723 MiB
2026/11/23 18:17:44.069, 77 %, 41723 MiB
2026/11/23 18:17:45.070, 77 %, 41723 MiB
2026/11/23 18:17:46.070, 78 %, 41723 MiB
2026/11/23 18:17:47.070, 78 %, 41723 MiB
2026/11/23 18:17:48.071, 78 %, 41723 MiB
2026/11/23 18:17:49.071, 83 %, 41723 MiB
2026/11/23 18:17:50.071, 46 %, 41723 MiB
2026/11/23 18:17:51.140, 76 %, 41723 MiB
2026/11/23 18:17:52.140, 87 %, 41723 MiB
2026/11/23 18:17:53.141, 76 %, 41723 MiB
2026/11/23 18:17:54.141, 76 %, 41723 MiB
2026/11/23 18:17:55.141, 81 %, 41723 MiB
2026/11/23 18:17:56.141, 85 %, 41723 MiB
2026/11/23 18:17:57.142, 84 %, 41723 MiB
2026/11/23 18:17:58.142, 76 %, 41723 MiB
2026/11/23 18:17:59.142, 83 %, 41723 MiB
2026/11/23 18:18:00.143, 82 %, 41723 MiB
2026/11/23 18:18:01.143, 76 %, 41723 MiB
2026/11/23 18:18:02.143, 76 %, 41723 MiB
2026/11/23 18:18:03.143, 88 %, 41723 MiB
2026/11/23 18:18:04.144, 78 %, 41723 MiB
2026/11/23 18:18:05.144, 76 %, 41723 MiB
2026/11/23 18:18:06.144, 88 %, 41723 MiB
2026/11/23 18:18:07.145, 76 %, 41723 MiB
2026/11/23 18:18:08.145, 77 %, 41723 MiB
2026/11/23 18:18:09.145, 88 %, 41723 MiB
2026/11/23 18:18:10.145, 86 %, 41723 MiB
2026/11/23 18:18:11.146, 86 %, 41723 MiB
2026/11/23 18:18:12.146, 87 %, 41723 MiB
2026/11/23 18:18:13.146, 79 %, 41723 MiB
2026/11/23 18:18:14.146, 74 %, 41723 MiB
2026/11/23 18:18:15.147, 75 %, 41723 MiB
2026/11/23 18:18:16.147, 74 %, 41723 MiB
2026/11/23 18:18:17.147, 76 %, 41723 MiB
2026/11/23 18:18:18.148, 76 %, 41723 MiB
2026/11/23 18:18:19.148, 77 %, 41723 MiB
2026/11/23 18:18:20.148, 76 %, 41723 MiB
2026/11/23 18:18:21.148, 78 %, 41723 MiB
2026/11/23 18:18:22.149, 76 %, 41723 MiB
2026/11/23 18:18:23.149, 83 %, 41723 MiB
2026/11/23 18:18:24.149, 76 %, 41723 MiB
2026/11/23 18:18:25.149, 82 %, 41723 MiB
2026/11/23 18:18:26.150, 76 %, 41723 MiB
2026/11/23 18:18:27.150, 76 %, 41723 MiB
2026/11/23 18:18:28.150, 22 %, 41723 MiB
2026/11/23 18:18:29.151, 88 %, 41723 MiB
2026/11/23 18:18:30.151, 81 %, 41723 MiB
2026/11/23 18:18:31.151, 77 %, 41723 MiB
2026/11/23 18:18:32.151, 88 %, 41723 MiB
2026/11/23 18:18:33.152, 80 %, 41723 MiB
2026/11/23 18:18:34.152, 85 %, 41723 MiB
2026/11/23 18:18:35.152, 81 %, 41723 MiB
2026/11/23 18:18:36.153, 76 %, 41723 MiB
2026/11/23 18:18:37.153, 88 %, 41723 MiB
2026/11/23 18:18:38.153, 88 %, 41723 MiB
2026/11/23 18:18:39.153, 76 %, 41723 MiB
2026/11/23 18:18:40.154, 87 %, 41723 MiB
2026/11/23 18:18:41.154, 88 %, 41723 MiB
2026/11/23 18:18:42.154, 86 %, 41723 MiB
2026/11/23 18:18:43.155, 79 %, 41723 MiB
2026/11/23 18:18:44.155, 86 %, 41723 MiB
2026/11/23 18:18:45.155, 86 %, 41723 MiB
2026/11/23 18:18:46.155, 72 %, 41723 MiB
2026/11/23 18:18:47.156, 72 %, 41723 MiB
2026/11/23 18:18:48.156, 34 %, 41723 MiB
2026/11/23 18:18:49.156, 76 %, 41723 MiB
2026/11/23 18:18:50.156, 75 %, 41723 MiB
2026/11/23 18:18:51.157, 77 %, 41723 MiB
2026/11/23 18:18:52.157, 57 %, 41723 MiB
2026/11/23 18:18:53.157, 76 %, 41723 MiB
2026/11/23 18:18:54.158, 76 %, 41723 MiB
2026/11/23 18:18:55.158, 74 %, 41723 MiB
2026/11/23 18:18:56.158, 81 %, 41723 MiB
2026/11/23 18:18:57.158, 77 %, 41723 MiB
2026/11/23 18:18:58.159, 33 %, 41723 MiB
2026/11/23 18:18:59.159, 76 %, 41723 MiB
2026/11/23 18:19:00.159, 76 %, 41723 MiB
2026/11/23 18:19:01.160, 84 %, 41723 MiB
2026/11/23 18:19:02.160, 76 %, 41723 MiB
2026/11/23 18:19:03.160, 66 %, 41723 MiB
2026/11/23 18:19:04.160, 78 %, 41723 MiB
2026/11/23 18:19:05.161, 75 %, 41723 MiB
2026/11/23 18:19:06.161, 88 %, 41723 MiB
2026/11/23 18:19:07.161, 76 %, 41723 MiB
2026/11/23 18:19:08.162, 76 %, 41723 MiB
2026/11/23 18:19:09.162, 76 %, 41723 MiB
2026/11/23 18:19:10.162, 29 %, 41723 MiB
2026/11/23 18:19:11.162, 88 %, 41723 MiB
2026/11/23 18:19:12.163, 80 %, 41723 MiB
2026/11/23 18:19:13.163, 88 %, 41723 MiB
2026/11/23 18:19:14.163, 88 %, 41723 MiB
2026/11/23 18:19:15.164, 86 %, 41723 MiB
2026/11/23 18:19:16.164, 87 %, 41723 MiB
2026/11/23 18:19:17.164, 76 %, 41723 MiB
2026/11/23 18:19:18.164, 87 %, 41723 MiB
2026/11/23 18:19:19.165, 73 %, 41723 MiB
2026/11/23 18:19:20.165, 73 %, 41723 MiB
2026/11/23 18:19:21.167, 77 %, 41723 MiB
2026/11/23 18:19:22.168, 78 %, 41723 MiB
2026/11/23 18:19:23.168, 77 %, 41723 MiB
2026/11/23 18:19:24.168, 79 %, 41723 MiB
2026/11/23 18:19:25.168, 77 %, 41723 MiB
2026/11/23 18:19:26.169, 78 %, 41723 MiB
2026/11/23 18:19:27.169, 78 %, 41723 MiB
2026/11/23 18:19:28.169, 79 %, 41723 MiB
2026/11/23 18:19:29.170, 78 %, 41723 MiB
2026/11/23 18:19:30.170, 78 %, 41723 MiB
2026/11/23 18:19:31.170, 77 %, 41723 MiB
2026/11/23 18:19:32.171, 77 %, 41723 MiB
2026/11/23 18:19:33.171, 79 %, 41723 MiB
2026/11/23 18:19:34.171, 69 %, 41723 MiB
2026/11/23 18:19:35.171, 84 %, 41723 MiB
2026/11/23 18:19:36.172, 83 %, 41723 MiB
2026/11/23 18:19:37.172, 76 %, 41723 MiB
2026/11/23 18:19:38.172, 81 %, 41723 MiB
2026/11/23 18:19:39.173, 76 %, 41723 MiB
2026/11/23 18:19:40.173, 88 %, 41723 MiB
2026/11/23 18:19:41.173, 89 %, 41723 MiB
2026/11/23 18:19:42.173, 82 %, 41723 MiB
2026/11/23 18:19:43.174, 89 %, 41723 MiB
2026/11/23 18:19:44.174, 86 %, 41723 MiB
2026/11/23 18:19:45.194, 82 %, 41723 MiB
2026/11/23 18:19:46.195, 74 %, 41723 MiB
2026/11/23 18:19:47.195, 86 %, 41723 MiB
2026/11/23 18:19:48.195, 86 %, 41723 MiB
2026/11/23 18:19:49.196, 73 %, 41723 MiB
2026/11/23 18:19:50.196, 86 %, 41723 MiB
2026/11/23 18:19:51.196, 72 %, 41723 MiB
2026/11/23 18:19:52.196, 55 %, 41723 MiB
2026/11/23 18:19:53.197, 77 %, 41723 MiB
2026/11/23 18:19:54.197, 77 %, 41723 MiB
2026/11/23 18:19:55.197, 78 %, 41723 MiB
2026/11/23 18:19:56.198, 49 %, 41723 MiB
2026/11/23 18:19:57.198, 76 %, 41723 MiB
2026/11/23 18:19:58.198, 76 %, 41723 MiB
2026/11/23 18:19:59.198, 77 %, 41723 MiB
2026/11/23 18:20:00.199, 77 %, 41723 MiB
2026/11/23 18:20:01.199, 76 %, 41723 MiB
2026/11/23 18:20:02.199, 77 %, 41723 MiB
2026/11/23 18:20:03.200, 88 %, 41723 MiB
2026/11/23 18:20:04.200, 87 %, 41723 MiB
2026/11/23 18:20:05.200, 49 %, 41723 MiB
2026/11/23 18:20:06.212, 78 %, 41723 MiB
2026/11/23 18:20:07.213, 77 %, 41723 MiB
2026/11/23 18:20:08.213, 78 %, 41723 MiB
2026/11/23 18:20:09.213, 89 %, 41723 MiB
2026/11/23 18:20:10.213, 68 %, 41723 MiB
2026/11/23 18:20:11.214, 88 %, 41723 MiB
2026/11/23 18:20:12.214, 76 %, 41723 MiB
2026/11/23 18:20:13.214, 77 %, 41723 MiB
2026/11/23 18:20:14.214, 77 %, 41723 MiB
2026/11/23 18:20:15.215, 88 %, 41723 MiB
2026/11/23 18:20:16.215, 76 %, 41723 MiB
2026/11/23 18:20:17.215, 86 %, 41723 MiB
2026/11/23 18:20:18.216, 73 %, 41723 MiB
2026/11/23 18:20:19.216, 86 %, 41723 MiB
2026/11/23 18:20:20.216, 78 %, 41723 MiB
2026/11/23 18:20:21.216, 79 %, 41723 MiB
2026/11/23 18:20:22.217, 73 %, 41723 MiB
2026/11/23 18:20:23.217, 68 %, 41723 MiB
2026/11/23 18:20:24.217, 72 %, 41723 MiB
2026/11/23 18:20:25.218, 77 %, 41723 MiB
2026/11/23 18:20:26.218, 77 %, 41723 MiB
2026/11/23 18:20:27.218, 63 %, 41723 MiB
2026/11/23 18:20:28.218, 81 %, 41723 MiB
2026/11/23 18:20:29.219, 76 %, 41723 MiB
2026/11/23 18:20:30.219, 76 %, 41723 MiB
2026/11/23 18:20:31.219, 81 %, 41723 MiB
2026/11/23 18:20:32.220, 76 %, 41723 MiB
2026/11/23 18:20:33.220, 87 %, 41723 MiB
2026/11/23 18:20:34.220, 78 %, 41723 MiB
2026/11/23 18:20:35.220, 88 %, 41723 MiB
2026/11/23 18:20:36.221, 76 %, 41723 MiB
2026/11/23 18:20:37.221, 89 %, 41723 MiB
2026/11/23 18:20:38.221, 88 %, 41723 MiB
2026/11/23 18:20:39.221, 78 %, 41723 MiB
2026/11/23 18:20:40.222, 89 %, 41723 MiB
2026/11/23 18:20:41.226, 89 %, 41723 MiB
2026/11/23 18:20:42.227, 77 %, 41723 MiB
2026/11/23 18:20:43.227, 78 %, 41723 MiB
2026/11/23 18:20:44.227, 78 %, 41723 MiB
2026/11/23 18:20:45.228, 89 %, 41723 MiB
2026/11/23 18:20:46.228, 76 %, 41723 MiB
2026/11/23 18:20:47.229, 77 %, 41723 MiB
2026/11/23 18:20:48.229, 59 %, 41723 MiB
2026/11/23 18:20:49.229, 76 %, 41723 MiB
2026/11/23 18:20:50.230, 49 %, 41723 MiB
2026/11/23 18:20:51.230, 74 %, 41723 MiB
2026/11/23 18:20:52.230, 57 %, 41723 MiB
2026/11/23 18:20:53.231, 86 %, 41723 MiB
2026/11/23 18:20:54.231, 75 %, 41723 MiB
2026/11/23 18:20:55.231, 77 %, 41723 MiB
2026/11/23 18:20:56.231, 76 %, 41723 MiB
2026/11/23 18:20:57.232, 78 %, 41723 MiB
2026/11/23 18:20:58.232, 77 %, 41723 MiB
2026/11/23 18:20:59.232, 57 %, 41723 MiB
2026/11/23 18:21:00.233, 79 %, 41723 MiB
2026/11/23 18:21:01.233, 77 %, 41723 MiB
2026/11/23 18:21:02.233, 78 %, 41723 MiB
2026/11/23 18:21:03.234, 78 %, 41723 MiB
2026/11/23 18:21:04.234, 82 %, 41723 MiB
2026/11/23 18:21:05.234, 78 %, 41723 MiB
2026/11/23 18:21:06.235, 78 %, 41723 MiB
2026/11/23 18:21:07.235, 82 %, 41723 MiB
2026/11/23 18:21:08.235, 74 %, 41723 MiB
2026/11/23 18:21:09.235, 85 %, 41723 MiB
2026/11/23 18:21:10.236, 89 %, 41723 MiB
2026/11/23 18:21:11.236, 89 %, 41723 MiB
2026/11/23 18:21:12.236, 78 %, 41723 MiB
2026/11/23 18:21:13.236, 89 %, 41723 MiB
2026/11/23 18:21:14.237, 81 %, 41723 MiB
2026/11/23 18:21:15.237, 89 %, 41723 MiB
2026/11/23 18:21:16.237, 89 %, 41723 MiB
2026/11/23 18:21:17.238, 82 %, 41723 MiB
2026/11/23 18:21:18.238, 88 %, 41723 MiB
2026/11/23 18:21:19.357, 81 %, 41723 MiB
2026/11/23 18:21:20.358, 70 %, 41723 MiB
2026/11/23 18:21:21.358, 87 %, 41723 MiB
2026/11/23 18:21:22.358, 71 %, 41723 MiB
2026/11/23 18:21:23.358, 84 %, 41723 MiB
2026/11/23 18:21:24.359, 74 %, 41723 MiB
2026/11/23 18:21:25.359, 81 %, 41723 MiB
2026/11/23 18:21:26.359, 76 %, 41723 MiB
2026/11/23 18:21:27.360, 77 %, 41723 MiB
2026/11/23 18:21:28.360, 66 %, 41723 MiB
2026/11/23 18:21:29.360, 76 %, 41723 MiB
2026/11/23 18:21:30.783, 76 %, 41723 MiB
2026/11/23 18:21:31.784, 83 %, 41723 MiB
2026/11/23 18:21:32.784, 77 %, 41723 MiB
2026/11/23 18:21:33.784, 76 %, 41723 MiB
2026/11/23 18:21:34.784, 77 %, 41723 MiB
2026/11/23 18:21:35.785, 76 %, 41723 MiB
2026/11/23 18:21:36.785, 80 %, 41723 MiB
2026/11/23 18:21:37.785, 76 %, 41723 MiB
2026/11/23 18:21:38.785, 88 %, 41723 MiB
2026/11/23 18:21:39.786, 76 %, 41723 MiB
2026/11/23 18:21:40.786, 76 %, 41723 MiB
2026/11/23 18:21:41.786, 72 %, 41723 MiB
2026/11/23 18:21:42.787, 88 %, 41723 MiB
2026/11/23 18:21:43.787, 86 %, 41723 MiB
2026/11/23 18:21:44.787, 76 %, 41723 MiB
2026/11/23 18:21:45.787, 76 %, 41723 MiB
2026/11/23 18:21:46.788, 77 %, 41723 MiB
2026/11/23 18:21:47.788, 88 %, 41723 MiB
2026/11/23 18:21:48.788, 73 %, 41723 MiB
2026/11/23 18:21:49.788, 77 %, 41723 MiB
2026/11/23 18:21:50.789, 76 %, 41723 MiB
2026/11/23 18:21:51.789, 75 %, 41723 MiB
2026/11/23 18:21:52.789, 80 %, 41723 MiB
2026/11/23 18:21:53.790, 77 %, 41723 MiB
2026/11/23 18:21:54.790, 62 %, 41723 MiB
2026/11/23 18:21:55.790, 83 %, 41723 MiB
2026/11/23 18:21:56.790, 78 %, 41723 MiB
2026/11/23 18:21:57.791, 53 %, 41723 MiB
2026/11/23 18:21:58.791, 78 %, 41723 MiB
2026/11/23 18:21:59.791, 75 %, 41723 MiB
2026/11/23 18:22:00.792, 77 %, 41723 MiB
2026/11/23 18:22:01.792, 78 %, 41723 MiB
2026/11/23 18:22:02.792, 81 %, 41723 MiB
2026/11/23 18:22:03.793, 83 %, 41723 MiB
2026/11/23 18:22:04.793, 56 %, 41723 MiB
2026/11/23 18:22:05.793, 78 %, 41723 MiB
2026/11/23 18:22:06.793, 78 %, 41723 MiB
2026/11/23 18:22:07.794, 26 %, 41723 MiB
2026/11/23 18:22:08.794, 77 %, 41723 MiB
2026/11/23 18:22:09.794, 77 %, 41723 MiB
2026/11/23 18:22:10.794, 78 %, 41723 MiB
2026/11/23 18:22:11.795, 89 %, 41723 MiB
2026/11/23 18:22:12.795, 80 %, 41723 MiB
2026/11/23 18:22:13.795, 78 %, 41723 MiB
2026/11/23 18:22:14.795, 81 %, 41723 MiB
2026/11/23 18:22:15.796, 89 %, 41723 MiB
2026/11/23 18:22:16.796, 78 %, 41723 MiB
2026/11/23 18:22:17.796, 81 %, 41723 MiB
2026/11/23 18:22:18.797, 85 %, 41723 MiB
2026/11/23 18:22:19.797, 80 %, 41723 MiB
2026/11/23 18:22:20.797, 78 %, 41723 MiB
2026/11/23 18:22:21.797, 89 %, 41723 MiB
2026/11/23 18:22:22.798, 78 %, 41723 MiB
2026/11/23 18:22:23.798, 81 %, 41723 MiB
2026/11/23 18:22:24.798, 74 %, 41723 MiB
2026/11/23 18:22:25.798, 82 %, 41723 MiB
2026/11/23 18:22:26.799, 87 %, 41723 MiB
2026/11/23 18:22:27.799, 75 %, 41723 MiB
2026/11/23 18:22:28.800, 75 %, 41723 MiB
2026/11/23 18:22:29.800, 78 %, 41723 MiB
2026/11/23 18:22:30.800, 78 %, 41723 MiB
2026/11/23 18:22:31.800, 75 %, 41723 MiB
2026/11/23 18:22:32.801, 78 %, 41723 MiB
2026/11/23 18:22:33.801, 79 %, 41723 MiB
2026/11/23 18:22:34.801, 78 %, 41723 MiB
2026/11/23 18:22:35.802, 78 %, 41723 MiB
2026/11/23 18:22:36.802, 80 %, 41723 MiB
2026/11/23 18:22:37.802, 79 %, 41723 MiB
2026/11/23 18:22:38.802, 77 %, 41723 MiB
2026/11/23 18:22:39.803, 85 %, 41723 MiB
2026/11/23 18:22:40.803, 78 %, 41723 MiB
2026/11/23 18:22:41.803, 77 %, 41723 MiB
2026/11/23 18:22:42.803, 89 %, 41723 MiB
2026/11/23 18:22:43.804, 78 %, 41723 MiB
2026/11/23 18:22:44.804, 89 %, 41723 MiB
2026/11/23 18:22:45.804, 87 %, 41723 MiB
2026/11/23 18:22:46.804, 89 %, 41723 MiB
2026/11/23 18:22:47.805, 83 %, 41723 MiB
2026/11/23 18:22:48.805, 29 %, 41723 MiB
2026/11/23 18:22:49.805, 78 %, 41723 MiB
2026/11/23 18:22:50.805, 89 %, 41723 MiB
2026/11/23 18:22:51.806, 88 %, 41723 MiB
2026/11/23 18:22:52.806, 77 %, 41723 MiB
2026/11/23 18:22:53.806, 88 %, 41723 MiB
2026/11/23 18:22:54.806, 83 %, 41723 MiB
2026/11/23 18:22:55.807, 84 %, 41723 MiB
2026/11/23 18:22:56.807, 78 %, 41723 MiB
2026/11/23 18:22:57.807, 75 %, 41723 MiB
2026/11/23 18:22:58.808, 87 %, 41723 MiB
2026/11/23 18:22:59.808, 87 %, 41723 MiB
2026/11/23 18:23:00.808, 75 %, 41723 MiB
2026/11/23 18:23:01.808, 78 %, 41723 MiB
2026/11/23 18:23:02.809, 78 %, 41723 MiB
2026/11/23 18:23:03.809, 78 %, 41723 MiB
2026/11/23 18:23:04.809, 78 %, 41723 MiB
2026/11/23 18:23:05.809, 78 %, 41723 MiB
2026/11/23 18:23:06.810, 78 %, 41723 MiB
2026/11/23 18:23:07.810, 77 %, 41723 MiB
2026/11/23 18:23:08.810, 78 %, 41723 MiB
2026/11/23 18:23:09.811, 78 %, 41723 MiB
2026/11/23 18:23:10.811, 79 %, 41723 MiB
2026/11/23 18:23:11.811, 78 %, 41723 MiB
2026/11/23 18:23:12.811, 89 %, 41723 MiB
2026/11/23 18:23:13.812, 82 %, 41723 MiB
2026/11/23 18:23:14.812, 84 %, 41723 MiB
2026/11/23 18:23:15.812, 78 %, 41723 MiB
2026/11/23 18:23:16.812, 87 %, 41723 MiB
2026/11/23 18:23:17.813, 89 %, 41723 MiB
2026/11/23 18:23:18.813, 89 %, 41723 MiB
2026/11/23 18:23:19.813, 78 %, 41723 MiB
2026/11/23 18:23:20.813, 89 %, 41723 MiB
2026/11/23 18:23:21.814, 77 %, 41723 MiB
2026/11/23 18:23:22.814, 78 %, 41723 MiB
2026/11/23 18:23:23.814, 77 %, 41723 MiB
2026/11/23 18:23:24.815, 86 %, 41723 MiB
2026/11/23 18:23:25.815, 89 %, 41723 MiB
2026/11/23 18:23:26.815, 87 %, 41723 MiB
2026/11/23 18:23:27.815, 87 %, 41723 MiB
2026/11/23 18:23:28.816, 75 %, 41723 MiB
2026/11/23 18:23:29.816, 87 %, 41723 MiB
2026/11/23 18:23:30.816, 74 %, 41723 MiB
2026/11/23 18:23:31.817, 80 %, 41723 MiB
2026/11/23 18:23:32.817, 78 %, 41723 MiB
2026/11/23 18:23:33.817, 78 %, 41723 MiB
2026/11/23 18:23:34.817, 77 %, 41723 MiB
2026/11/23 18:23:35.818, 76 %, 41723 MiB
2026/11/23 18:23:36.818, 78 %, 41723 MiB
2026/11/23 18:23:37.818, 78 %, 41723 MiB
2026/11/23 18:23:38.819, 79 %, 41723 MiB
2026/11/23 18:23:39.819, 78 %, 41723 MiB
2026/11/23 18:23:40.819, 78 %, 41723 MiB
2026/11/23 18:23:41.820, 78 %, 41723 MiB
2026/11/23 18:23:42.820, 79 %, 41723 MiB
2026/11/23 18:23:43.820, 78 %, 41723 MiB
2026/11/23 18:23:44.820, 87 %, 41723 MiB
2026/11/23 18:23:45.821, 79 %, 41723 MiB
2026/11/23 18:23:46.821, 89 %, 41723 MiB
2026/11/23 18:23:47.821, 78 %, 41723 MiB
2026/11/23 18:23:48.821, 49 %, 41723 MiB
2026/11/23 18:23:49.822, 81 %, 41723 MiB
2026/11/23 18:23:50.822, 78 %, 41723 MiB
2026/11/23 18:23:51.822, 89 %, 41723 MiB
2026/11/23 18:23:52.822, 78 %, 41723 MiB
2026/11/23 18:23:53.823, 82 %, 41723 MiB
2026/11/23 18:23:54.823, 89 %, 41723 MiB
2026/11/23 18:23:55.823, 57 %, 41723 MiB
2026/11/23 18:23:56.823, 85 %, 41723 MiB
2026/11/23 18:23:57.824, 77 %, 41723 MiB
2026/11/23 18:23:58.824, 81 %, 41723 MiB
2026/11/23 18:23:59.824, 70 %, 41723 MiB
2026/11/23 18:24:00.824, 74 %, 41723 MiB
2026/11/23 18:24:01.825, 87 %, 41723 MiB
2026/11/23 18:24:02.825, 82 %, 41723 MiB
2026/11/23 18:24:03.825, 84 %, 41723 MiB
2026/11/23 18:24:04.825, 46 %, 41723 MiB
2026/11/23 18:24:05.826, 74 %, 41723 MiB
2026/11/23 18:24:06.826, 76 %, 41723 MiB
2026/11/23 18:24:07.826, 78 %, 41723 MiB
2026/11/23 18:24:08.827, 40 %, 41723 MiB
2026/11/23 18:24:09.827, 77 %, 41723 MiB
2026/11/23 18:24:10.827, 78 %, 41723 MiB
2026/11/23 18:24:11.828, 77 %, 41723 MiB
2026/11/23 18:24:12.828, 76 %, 41723 MiB
2026/11/23 18:24:13.828, 76 %, 41723 MiB
2026/11/23 18:24:14.829, 88 %, 41723 MiB
2026/11/23 18:24:15.829, 83 %, 41723 MiB
2026/11/23 18:24:16.829, 77 %, 41723 MiB
2026/11/23 18:24:17.829, 88 %, 41723 MiB
2026/11/23 18:24:18.830, 76 %, 41723 MiB
2026/11/23 18:24:19.830, 82 %, 41723 MiB
2026/11/23 18:24:20.830, 88 %, 41723 MiB
2026/11/23 18:24:21.831, 88 %, 41723 MiB
2026/11/23 18:24:22.831, 76 %, 41723 MiB
2026/11/23 18:24:23.831, 88 %, 41723 MiB
2026/11/23 18:24:24.832, 70 %, 41723 MiB
2026/11/23 18:24:25.832, 77 %, 41723 MiB
2026/11/23 18:24:26.832, 76 %, 41723 MiB
2026/11/23 18:24:27.832, 88 %, 41723 MiB
2026/11/23 18:24:28.833, 85 %, 41723 MiB
2026/11/23 18:24:29.833, 88 %, 41723 MiB
2026/11/23 18:24:30.833, 77 %, 41723 MiB
2026/11/23 18:24:31.834, 86 %, 41723 MiB
2026/11/23 18:24:32.834, 87 %, 41723 MiB
2026/11/23 18:24:33.834, 86 %, 41723 MiB
2026/11/23 18:24:34.834, 75 %, 41723 MiB
2026/11/23 18:24:35.835, 70 %, 41723 MiB
2026/11/23 18:24:36.835, 73 %, 41723 MiB
2026/11/23 18:24:37.835, 77 %, 41723 MiB
2026/11/23 18:24:38.836, 76 %, 41723 MiB
2026/11/23 18:24:39.836, 62 %, 41723 MiB
2026/11/23 18:24:40.836, 78 %, 41723 MiB
2026/11/23 18:24:41.836, 70 %, 41723 MiB
2026/11/23 18:24:42.837, 79 %, 41723 MiB
2026/11/23 18:24:43.837, 77 %, 41723 MiB
2026/11/23 18:24:44.837, 78 %, 41723 MiB
2026/11/23 18:24:45.838, 84 %, 41723 MiB
2026/11/23 18:24:46.838, 83 %, 41723 MiB
2026/11/23 18:24:47.838, 87 %, 41723 MiB
2026/11/23 18:24:48.838, 89 %, 41723 MiB
2026/11/23 18:24:49.839, 82 %, 41723 MiB
2026/11/23 18:24:50.839, 78 %, 41723 MiB
2026/11/23 18:24:51.839, 78 %, 41723 MiB
2026/11/23 18:24:52.840, 89 %, 41723 MiB
2026/11/23 18:24:53.840, 82 %, 41723 MiB
2026/11/23 18:24:54.840, 80 %, 41723 MiB
2026/11/23 18:24:55.840, 90 %, 41723 MiB
2026/11/23 18:24:56.841, 89 %, 41723 MiB
2026/11/23 18:24:57.841, 62 %, 41723 MiB
2026/11/23 18:24:58.841, 85 %, 41723 MiB
2026/11/23 18:24:59.842, 79 %, 41723 MiB
2026/11/23 18:25:00.842, 85 %, 41723 MiB
2026/11/23 18:25:01.842, 76 %, 41723 MiB
2026/11/23 18:25:02.842, 87 %, 41723 MiB
2026/11/23 18:25:03.843, 88 %, 41723 MiB
2026/11/23 18:25:04.843, 77 %, 41723 MiB
2026/11/23 18:25:05.843, 87 %, 41723 MiB
2026/11/23 18:25:06.843, 87 %, 41723 MiB
2026/11/23 18:25:07.844, 72 %, 41723 MiB
2026/11/23 18:25:08.844, 73 %, 41723 MiB
2026/11/23 18:25:09.844, 78 %, 41723 MiB
2026/11/23 18:25:10.844, 78 %, 41723 MiB
2026/11/23 18:25:11.845, 77 %, 41723 MiB
2026/11/23 18:25:12.845, 77 %, 41723 MiB
2026/11/23 18:25:13.845, 79 %, 41723 MiB
2026/11/23 18:25:14.846, 78 %, 41723 MiB
2026/11/23 18:25:15.846, 78 %, 41723 MiB
2026/11/23 18:25:16.846, 78 %, 41723 MiB
2026/11/23 18:25:17.847, 89 %, 41723 MiB
2026/11/23 18:25:18.847, 88 %, 41723 MiB
2026/11/23 18:25:19.847, 77 %, 41723 MiB
2026/11/23 18:25:20.847, 78 %, 41723 MiB
2026/11/23 18:25:21.848, 89 %, 41723 MiB
2026/11/23 18:25:22.848, 78 %, 41723 MiB
2026/11/23 18:25:23.848, 89 %, 41723 MiB
2026/11/23 18:25:24.848, 81 %, 41723 MiB
2026/11/23 18:25:25.849, 77 %, 41723 MiB
2026/11/23 18:25:26.849, 78 %, 41723 MiB
2026/11/23 18:25:27.849, 87 %, 41723 MiB
2026/11/23 18:25:28.849, 79 %, 41723 MiB
2026/11/23 18:25:29.850, 69 %, 41723 MiB
2026/11/23 18:25:30.850, 87 %, 41723 MiB
2026/11/23 18:25:32.246, 78 %, 41723 MiB
2026/11/23 18:25:33.246, 83 %, 41723 MiB
2026/11/23 18:25:34.246, 75 %, 41723 MiB
2026/11/23 18:25:35.247, 87 %, 41723 MiB
2026/11/23 18:25:36.247, 79 %, 41723 MiB
2026/11/23 18:25:37.247, 87 %, 41723 MiB
2026/11/23 18:25:38.248, 78 %, 41723 MiB
2026/11/23 18:25:39.248, 76 %, 41723 MiB
2026/11/23 18:25:40.248, 78 %, 41723 MiB
2026/11/23 18:25:41.248, 78 %, 41723 MiB
2026/11/23 18:25:42.249, 78 %, 41723 MiB
2026/11/23 18:25:43.249, 78 %, 41723 MiB
2026/11/23 18:25:44.249, 78 %, 41723 MiB
2026/11/23 18:25:45.249, 78 %, 41723 MiB
2026/11/23 18:25:46.250, 83 %, 41723 MiB
2026/11/23 18:25:47.250, 81 %, 41723 MiB
2026/11/23 18:25:48.250, 78 %, 41723 MiB
2026/11/23 18:25:49.251, 89 %, 41723 MiB
2026/11/23 18:25:50.251, 86 %, 41723 MiB
2026/11/23 18:25:51.251, 84 %, 41723 MiB
2026/11/23 18:25:52.251, 82 %, 41723 MiB
2026/11/23 18:25:53.781, 77 %, 41723 MiB
2026/11/23 18:25:54.782, 77 %, 41723 MiB
2026/11/23 18:25:55.782, 89 %, 41723 MiB
2026/11/23 18:25:56.782, 76 %, 41723 MiB
2026/11/23 18:25:57.783, 77 %, 41723 MiB
2026/11/23 18:25:58.783, 77 %, 41723 MiB
2026/11/23 18:25:59.783, 77 %, 41723 MiB
2026/11/23 18:26:00.783, 88 %, 41723 MiB
2026/11/23 18:26:01.784, 77 %, 41723 MiB
2026/11/23 18:26:02.784, 87 %, 41723 MiB
2026/11/23 18:26:03.784, 88 %, 41723 MiB
2026/11/23 18:26:04.784, 77 %, 41723 MiB
2026/11/23 18:26:05.785, 74 %, 41723 MiB
2026/11/23 18:26:06.785, 16 %, 41723 MiB
2026/11/23 18:26:07.785, 61 %, 41723 MiB
2026/11/23 18:26:08.786, 58 %, 41723 MiB
2026/11/23 18:26:09.786, 38 %, 0 MiB
2026/11/23 18:26:10.858, 0 %, 0 MiB
```

### 5. The figures derived

`model/serving.py` reads this file: the `RESULT full-load` and `SUMMARY single` lines of sections 2 and 3, a line
that appears twice taken once, and the samples of section 4. It reads the proving times from the `RESULT prove`
lines of the records of M5 and M6, through `model/m5_proof.py`. Run on this file once it was written:

```
$ python3 -I model/serving.py
measured inputs: serving research/runs/serving-time.md; proving research/runs/M5-exit-test.md, research/runs/M6-exit-test.md
== serving GPT-2 124M at full load on one GPU (wall times, requests and tokens measured; the rest derived)
  16 + 16 tokens, max_num_seqs 256: 3 timed runs of 65,536 requests, 1,048,576 reply tokens each; wall time 27.045 to 28.277 s, mean 27.471 s
      4.1918e-04 GPU-seconds per reply (runs 4.1267e-04 to 4.3147e-04); 38,170 reply tokens and 2,385.6 replies per second
  16 + 16 tokens, max_num_seqs 1024: 3 timed runs of 65,536 requests, 1,048,576 reply tokens each; wall time 25.478 to 28.272 s, mean 27.318 s
      4.1684e-04 GPU-seconds per reply (runs 3.8876e-04 to 4.3140e-04); 38,384 reply tokens and 2,399.0 replies per second
  64 + 64 tokens, max_num_seqs 256: 3 timed runs of 16,384 requests, 1,048,576 reply tokens each; wall time 25.179 to 26.329 s, mean 25.650 s
      1.5656e-03 GPU-seconds per reply (runs 1.5368e-03 to 1.6070e-03); 40,880 reply tokens and 638.7 replies per second
  64 + 64 tokens, max_num_seqs 1024: 3 timed runs of 16,384 requests, 1,048,576 reply tokens each; wall time 23.070 to 23.183 s, mean 23.112 s
      1.4106e-03 GPU-seconds per reply (runs 1.4081e-03 to 1.4150e-03); 45,369 reply tokens and 708.9 replies per second
  512 + 512 tokens, max_num_seqs 256: 3 timed runs of 2,048 requests, 1,048,576 reply tokens each; wall time 64.002 to 65.265 s, mean 64.460 s
      3.1475e-02 GPU-seconds per reply (runs 3.1251e-02 to 3.1868e-02); 16,267 reply tokens and 31.8 replies per second
  512 + 512 tokens, max_num_seqs 1024: 3 timed runs of 8,192 requests, 4,194,304 reply tokens each; wall time 252.536 to 254.555 s, mean 253.643 s
      3.0962e-02 GPU-seconds per reply (runs 3.0827e-02 to 3.1074e-02); 16,536 reply tokens and 32.3 replies per second
== b, the GPU-seconds per served reply, and the multiple of serving cost: seconds of proving over b (derived)
  16 + 16 tokens: b = 4.1684e-04 s at max_num_seqs 1024, the faster of 256, 1024; 4.1801e-04 s over all 6 timed runs
      proved in 1048.124 s of proving (measured, research/runs/M5-exit-test.md): multiple 2.51 x 10^6 at the faster level, 2.51 x 10^6 over all runs
  64 + 64 tokens: b = 1.4106e-03 s at max_num_seqs 1024, the faster of 256, 1024; 1.4881e-03 s over all 6 timed runs
      proved in 1441.584 s of proving (measured, research/runs/M5-exit-test.md): multiple 1.02 x 10^6 at the faster level, 9.69 x 10^5 over all runs
  512 + 512 tokens: b = 3.0962e-02 s at max_num_seqs 1024, the faster of 256, 1024; 3.1219e-02 s over all 6 timed runs
      proved in 6358.076 s of proving (measured, research/runs/M6-exit-test.md): multiple 2.05 x 10^5 at the faster level, 2.04 x 10^5 over all runs
== one request served alone, a batch of one: not the yardstick, which serves at full load (mean of the runs measured; the rest derived)
  16 + 16 tokens: 0.0209 s at max_num_seqs 256 (5 runs); 0.0216 s at max_num_seqs 1024 (5 runs); mean 0.0212 s; proving over it 4.93 x 10^4
  64 + 64 tokens: 0.0700 s at max_num_seqs 256 (5 runs); 0.0710 s at max_num_seqs 1024 (5 runs); mean 0.0705 s; proving over it 2.04 x 10^4
  512 + 512 tokens: 0.6650 s at max_num_seqs 256 (5 runs); 0.5895 s at max_num_seqs 1024 (5 runs); mean 0.6273 s; proving over it 1.01 x 10^4
== ratios (derived)
  16 + 16 tokens: slowest over fastest timed run at max_num_seqs 1024: 1.110; b at 1024 over b at 256: 0.994; one request alone over b: 51.0
  64 + 64 tokens: slowest over fastest timed run at max_num_seqs 1024: 1.005; b at 1024 over b at 256: 0.901; one request alone over b: 50.0
  512 + 512 tokens: slowest over fastest timed run at max_num_seqs 1024: 1.008; b at 1024 over b at 256: 0.984; one request alone over b: 20.3
  64 + 64 tokens over 16 + 16: serving (b) 3.4 times, proving 1.38 times
  512 + 512 tokens over 16 + 16: serving (b) 74.3 times, proving 6.07 times
  512 + 512 tokens over 64 + 64: serving (b) 21.9 times, proving 4.41 times
== the GPU in the samples of nvidia-smi, one about every second (measured; counts and averages derived)
  1358 samples from 2026/11/23 18:03:30.612 to 2026/11/23 18:26:10.858; 1335 of them with GPU memory in use, in 2 stretches
  stretch 1, 2026/11/23 18:03:39.617 to 2026/11/23 18:09:56.822: 378 samples, utilisation 58.8 % on average, 90 % or more in 1, 70 % or more in 193, 0 % in 10; at most 41,679 MiB
  stretch 2, 2026/11/23 18:10:09.826 to 2026/11/23 18:26:08.786: 957 samples, utilisation 71.1 % on average, 90 % or more in 3, 70 % or more in 739, 0 % in 9; at most 41,723 MiB
  all stretches: utilisation 67.7 % on average, 90 % or more in 4 of 1335 samples. The stretches include loading the model, warming up and the requests served alone, not only the timed runs
```

What the figures say, each derived above:

- **The multiple of the full request is 2.05 x 10^5**: 6358.076 s of proving over 0.0310 GPU-seconds of serving
  one reply, both on an L40S. Over the mean of all six timed runs it is 2.04 x 10^5.
- **The shorter the request, the larger the multiple**: 1.02 x 10^6 for 64 + 64 tokens and 2.51 x 10^6 for
  16 + 16. From 16 + 16 tokens to 512 + 512, serving one reply takes 74.3 times as long and proving it 6.07
  times: the proof has
  costs that do not shrink with the request, among them the pass over the weight matrices and the hash of the
  weights file, which the check pays once per proof (`docs/02-designs.md`, "Design 2, measured").
- **The level of concurrency mattered little**: b at 1024 requests at once was 0.901 to 0.994 times b at 256.
  At that level the slowest of the three runs took 1.110 times the fastest for 16 + 16 tokens, and 1.005 and
  1.008 times for the other two.
- **Served alone**, a request of 512 + 512 tokens took 0.6273 s on average, 20.3 times the GPU-seconds of a reply
  at full load; proving over that is 1.01 x 10^4. That is a figure of latency, not of the yardstick.
- **The GPU was not saturated**: in the two stretches with a model loaded, 67.7 % utilisation on average, and
  90 % or more in 4 of 1,335 samples. What it waited for was not measured.

### 6. Tests

The tests of `model/serving.py`, on made-up lines and on this record, and the check that the two serving
scripts parse:

```
$ python3 -I tests/serving/test_serving.py
test_a_line_seen_twice_is_one_run (__main__.MadeUp.test_a_line_seen_twice_is_one_run) ... ok
test_a_request_with_no_proof_gets_no_multiple (__main__.MadeUp.test_a_request_with_no_proof_gets_no_multiple) ... ok
test_a_single_request_belongs_to_the_level_above_it (__main__.MadeUp.test_a_single_request_belongs_to_the_level_above_it) ... ok
test_b_is_the_faster_level_and_the_mean_of_all_runs (__main__.MadeUp.test_b_is_the_faster_level_and_the_mean_of_all_runs) ... ok
test_ratios (__main__.MadeUp.test_ratios) ... ok
test_samples_are_cut_into_stretches_with_a_model_loaded (__main__.MadeUp.test_samples_are_cut_into_stretches_with_a_model_loaded) ... ok
test_the_file_says_that_it_is_made_up (__main__.MadeUp.test_the_file_says_that_it_is_made_up) ... ok
test_the_multiples_use_the_recorded_proving_times (__main__.MadeUp.test_the_multiples_use_the_recorded_proving_times) ... ok
test_the_figures_of_the_record (__main__.Record.test_the_figures_of_the_record) ... ok
test_a_file_that_does_not_exist_and_a_bad_option (__main__.Refusals.test_a_file_that_does_not_exist_and_a_bad_option) ... ok
test_a_reply_of_the_wrong_length (__main__.Refusals.test_a_reply_of_the_wrong_length) ... ok
test_a_single_request_before_any_run (__main__.Refusals.test_a_single_request_before_any_run) ... ok
test_no_run_at_all (__main__.Refusals.test_no_run_at_all) ... ok
test_serve_gpt2_is_the_script_that_ran (__main__.Scripts.test_serve_gpt2_is_the_script_that_ran) ... ok
test_serve_gpt2_parses_its_options_without_vllm (__main__.Scripts.test_serve_gpt2_parses_its_options_without_vllm) ... ok
test_the_script_for_the_gpu_machine_parses (__main__.Scripts.test_the_script_for_the_gpu_machine_parses) ... ok

----------------------------------------------------------------------
Ran 16 tests in 0.170s

OK
```

### 7. Not done, and limits

- **The benchmark's card and set-up.** Not an H200 and not the benchmark's serving software or settings, which
  this repository does not record. The multiples here are of one L40S over one L40S and are not the benchmark's
  figure for GPT-2 124M; for scale, the benchmark's own serving rate of Llama 3.1 8B on one H200 is 11,876 reply
  tokens per second (`docs/00-question.md`), and GPT-2 124M was served here at 16,536 on an L40S.
- **The integer model was not served.** The float model was, in bfloat16. Its speed in vLLM is the usual
  measure of serving a model; how an integer GPT-2 would serve was not tried.
- **Serving was not tuned.** Two levels of concurrency, vLLM's defaults otherwise; FlashInfer was not installed;
  CUDA graphs reached batches of 512. The GPU was rarely at 90 % or more. A better set-up could serve faster and
  so make every multiple here larger.
- **The proving times are one proof each**, made on other machines with another driver; this machine
  proved nothing and the machines of the proofs served nothing.
- **What the proving time leaves out**: making the reply and the hints, on the CPU, and setting up the key. The
  yardstick's m includes generation; the reply here is made natively before the proof, and its time was not
  measured on the GPU machines.
- **The first attempt** failed on a version of transformers that pip chose; the fix was a pin installed by
  hand, and `scripts/serve-gpt2-gpu.sh`, which includes it, was not run as one file.
- The system of the container, the processor model, the limits of the container and the CPU load during the
  runs were not recorded. The time this record took was not measured, and what the rental cost is not
  recorded here.
