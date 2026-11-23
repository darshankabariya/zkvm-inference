#!/usr/bin/env bash
# The time to serve GPT-2 124M on one NVIDIA GPU with vLLM 0.11.0, the serving half of the multiple of
# docs/00-question.md. For a rented Linux x86-64 machine with an NVIDIA driver, run as root from a folder
# that holds this script and scripts/serve-gpt2.py:
#
#   bash serve-gpt2-gpu.sh
#
# Needs network access to PyPI and to the Hugging Face hub; no token of any kind. Writes into the folder:
# setup.log, run.log, serve-<max_num_seqs>.log for 256 and 1024, and gpu-samples.csv, one sample of
# nvidia-smi a second. Record: research/runs/serving-time.md; figures: python3 -I model/serving.py.
#
# This file puts together, in one, the commands that were run on 23 Nov 2026 in three steps (the record,
# section 2): the set-up of the first attempt; the pin of transformers below 5, without which vLLM 0.11.0
# fails to load GPT-2's tokenizer (it was installed in a separate command); and the run. It was not run as
# one file. What differs from those steps: the folder, which was /root/serve; the name of the Python
# script, which was serve.py there (the same bytes as scripts/serve-gpt2.py); the logs, which were
# setup-and-run.log and run.log; the revision of GPT-2, which is named here and was not there, where
# the download gave this one; the folder of the model, which is the fixed path that run.sh used and not the
# path the download returns, as in the set-up of the first attempt; the set-up's output, which no longer lists
# that folder (its lines MODEL_DIR and ls -la); and the list of packages printed, which adds tokenizers.
set -euo pipefail
cd "$(dirname "$0")"
D=/root/.cache/huggingface/hub/models--openai-community--gpt2/snapshots/607a30d783dfa663caf39e06633721c8d4cfcd7e

{
  echo "start $(date -u +%Y-%m-%dT%H:%M:%SZ)"
  nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader
  nproc; grep MemTotal /proc/meminfo
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -q >/dev/null
  apt-get install -y -q --no-install-recommends python3 python3-venv python3-dev build-essential curl ca-certificates >/dev/null
  python3 -m venv /root/venv
  /root/venv/bin/pip install -q --upgrade pip
  /root/venv/bin/pip install -q "vllm==0.11.0"
  /root/venv/bin/pip install -q "transformers>=4.56,<5"
  /root/venv/bin/pip list 2>/dev/null | grep -iE '^(vllm|torch|transformers|tokenizers|triton|huggingface.hub) '
  # GPT-2 124M at the revision of the record, safetensors and configuration only.
  /root/venv/bin/python -c "
from huggingface_hub import snapshot_download
print(snapshot_download('openai-community/gpt2', revision='607a30d783dfa663caf39e06633721c8d4cfcd7e', allow_patterns=['config.json','generation_config.json','model.safetensors','tokenizer.json','tokenizer_config.json','vocab.json','merges.txt']))"
  sha256sum "$D"/model.safetensors
  echo "setup done $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} 2>&1 | tee -a setup.log

set +e
{
  echo "start $(date -u +%Y-%m-%dT%H:%M:%SZ)"; sha256sum "$D"/model.safetensors
  nvidia-smi --query-gpu=timestamp,utilization.gpu,memory.used --format=csv,noheader -l 1 > gpu-samples.csv &
  SMI=$!
  for S in 256 1024; do
    echo "=== max_num_seqs $S, $(date -u +%H:%M:%SZ)"
    /root/venv/bin/python serve-gpt2.py --model-dir "$D" --max-num-seqs "$S" --runs 3 > "serve-$S.log" 2>&1
    grep -E "^(VERSIONS|RESULT|SUMMARY|SERVE DONE)|Traceback|Error:" "serve-$S.log" | grep -v "Error retrieving safetensors"
  done
  kill $SMI
  echo "ALL DONE $(date -u +%Y-%m-%dT%H:%M:%SZ)"
} 2>&1 | tee -a run.log
