#!/usr/bin/env bash
# The time to serve Llama 3.2 1B on one NVIDIA GPU with vLLM, the serving half of the multiple of
# docs/00-question.md for milestone M32. For a rented Linux x86-64 machine with an NVIDIA driver, run as
# root from a folder that holds this script, scripts/serve-llama3.py and a folder `llama3` with the
# model's files and a file SHA256SUMS over them:
#
# Llama 3.2 1B is Meta's model, released under Meta's Llama 3.2 Community License Agreement with Meta's
# acceptable use policy; whoever copies its files to a machine and runs this is bound by them.
#
#   bash serve-llama3-gpu.sh
#
# The method and the commands are those of scripts/serve-gemma3-gpu.sh, which measured Gemma 3 270M by
# those of scripts/serve-gpt2-gpu.sh (research/runs/serving-time.md). What differs:
#   - the model's files are Meta's, copied to the machine from the laptop: the weights, config.json and
#     tokenizer.json that scripts/m30-setup.sh downloaded and held to what Hugging Face publishes for
#     Meta's repository, and tokenizer_config.json, downloaded from the same repository at the same
#     revision for serving (without it the tokenizer of transformers 4.57 takes other beginning and end
#     tokens, with ids past the model's vocabulary); they are held here to the SHA256SUMS that came with
#     them, and no token of any kind is on the machine;
#   - the Python script is scripts/serve-llama3.py, whose prompts start with the model's
#     beginning-of-sequence token, and the requests are those of SIZES, 512 + 512 tokens by default;
#   - a virtual environment /root/venv that already holds vLLM $VLLM is used as it is.
# Needs network access to PyPI unless /root/venv is there. Writes into the folder: setup.log, run.log,
# serve-<max_num_seqs>.log for 256 and 1024, and gpu-samples.csv, one sample of nvidia-smi a second. The
# last line of run.log is "ALL DONE ..." whatever happened: a watcher ends on it. scripts/m32-gpu.sh
# serves the three models of milestone M32 by the same commands, in its own folders.
#
# VLLM names the version of vLLM, 0.11.0 by default, the version of the record of GPT-2 124M; with it
# transformers is pinned below 5, as there.
set -euo pipefail
cd "$(dirname "$0")"
D="$PWD/llama3"
VLLM="${VLLM:-0.11.0}"
SIZES="${SIZES:-512}"

{
  echo "start $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader
  nproc; grep MemTotal /proc/meminfo
  (cd "$D" && sha256sum -c SHA256SUMS)
  if /root/venv/bin/python -c "import sys, vllm; sys.exit(vllm.__version__ != '$VLLM')" 2>/dev/null; then
    echo "vLLM $VLLM is in /root/venv already: not installed again"
  else
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -q >/dev/null
    apt-get install -y -q --no-install-recommends python3 python3-venv python3-dev build-essential curl ca-certificates >/dev/null
    python3 -m venv /root/venv
    /root/venv/bin/pip install -q --upgrade pip
    /root/venv/bin/pip install -q "vllm==$VLLM"
    /root/venv/bin/pip install -q "transformers>=4.56,<5"
  fi
  /root/venv/bin/pip list 2>/dev/null | grep -iE '^(vllm|torch|transformers|tokenizers|triton|huggingface.hub) '
  echo "setup done $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} 2>&1 | tee -a setup.log

set +e
{
  echo "start $(date -u +%Y-%m-%dT%H:%M:%SZ)"; sha256sum "$D"/model.safetensors
  nvidia-smi --query-gpu=timestamp,utilization.gpu,memory.used --format=csv,noheader -l 1 > gpu-samples.csv &
  SMI=$!
  for S in 256 1024; do
    echo "=== max_num_seqs $S, $(date -u +%H:%M:%SZ)"
    HF_HUB_OFFLINE=1 TRANSFORMERS_OFFLINE=1 /root/venv/bin/python serve-llama3.py --model-dir "$D" --max-num-seqs "$S" \
      --sizes "$SIZES" --runs 3 > "serve-$S.log" 2>&1
    grep -E "^(VERSIONS|CONFIG|RESULT|SUMMARY|SERVE DONE)|Traceback|Error:" "serve-$S.log" | grep -v "Error retrieving safetensors"
  done
  kill $SMI
  echo "ALL DONE $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} 2>&1 | tee -a run.log
