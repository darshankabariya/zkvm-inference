#!/usr/bin/env bash
# Set-up of milestone M1 (the integer GPT-2): Python environment, download, conversion.
#
#   scripts/m1-setup.sh             everything below
#   scripts/m1-setup.sh --env-only  step 1 only; enough for scripts/test-all.sh --quick
#
# 1. Environment. `uv` builds convert/.venv from convert/pyproject.toml and convert/uv.lock:
#    NumPy for the integer reference, and PyTorch, transformers and safetensors for the float
#    reference. convert/.python-version asks for Python 3.14; uv fetches that interpreter itself if
#    the machine has none. With --env-only just NumPy is installed.
# 2. Download. GPT-2 124M from Hugging Face, repository openai-community/gpt2 at the revision
#    pinned below, into attachments/raw/gpt2/ (ignored by git): model.safetensors, config.json and
#    the tokenizer files. Anonymous; no token is sent. Every file is checked against the SHA-256
#    pinned here, and a file that is already there with the right hash is not fetched again.
#    The weights are released under OpenAI's "Modified MIT License"
#    (https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE); they are never tracked.
# 3. Conversion. convert/intgpt2/convert.py writes the integer weights file out/gpt2-int.bin
#    (ignored by git) and prints its SHA-256, the model commitment.
#
# Needs: uv (https://docs.astral.sh/uv/), curl, and for step 2 about 0.6 GB of disk and a network
# connection. Sizes and times of a recorded run: research/runs/M1-exit-test.md, section 1.
# Nothing here needs sudo, and nothing is installed outside this checkout except uv's own cache.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

REVISION=607a30d783dfa663caf39e06633721c8d4cfcd7e
BASE="https://huggingface.co/openai-community/gpt2/resolve/$REVISION"
# name, bytes, SHA-256: as served on 21 Nov 2026
FILES="
config.json 665 0daed7749b4f02b8f76240d5444551d7b08712dab4d0adb8239c56ba823bb7b4
merges.txt 456318 1ce1664773c50f3e0cc8842619a93edc4624525b728b188a9e0be33b7726adc5
model.safetensors 548105171 248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707
tokenizer.json 1355256 8414cab924d8b9b33013f0d221c5862f365ee9be39c5c2bfae8a5a9e970478a6
tokenizer_config.json 26 5e04eb606e3a1583530a42e36c2a6b6615c86f34fe77e44d9ddeb43ff940931f
vocab.json 1042301 196139668be63f3b5d6574427317ae82f612a97c5d1cdaf36ed2256dbf636783
"

ENV_ONLY=0
[ "${1:-}" = "--env-only" ] && ENV_ONLY=1

step() { printf '\n=== %s\n' "$*"; }

command -v uv >/dev/null 2>&1 || { echo "missing: uv (https://docs.astral.sh/uv/getting-started/installation/)" >&2; exit 1; }

if [ "$ENV_ONLY" = 1 ]; then
  step "1/1 Python environment convert/.venv, NumPy only (uv sync)"
  # --inexact: leave the packages of the float reference in place if an earlier run installed them
  UV_NO_PROGRESS=1 uv sync --project convert --frozen --inexact 2>&1 | scrub
  "$M1_PYTHON" -I -c 'import sys, numpy; print("python", sys.version.split()[0], "numpy", numpy.__version__)'
  du -sh convert/.venv
  exit 0
fi

step "1/3 Python environment convert/.venv (uv sync)"
# --inexact: leave in place what scripts/m10-setup.sh installed (SentencePiece), so that the two set-ups can run
# in either order; without it this step removed that package and a test of the second architecture failed
# (found at milestone M11, research/runs/M11-exit-test.md)
UV_NO_PROGRESS=1 uv sync --project convert --extra float --frozen --inexact 2>&1 | scrub
"$M1_PYTHON" -I -c 'import sys, numpy, torch, transformers, safetensors, tokenizers
print("python", sys.version.split()[0], "numpy", numpy.__version__, "torch", torch.__version__,
      "transformers", transformers.__version__, "safetensors", safetensors.__version__,
      "tokenizers", tokenizers.__version__)'

step "2/3 GPT-2 124M, openai-community/gpt2 at revision $REVISION, into $GPT2_DIR"
mkdir -p "$GPT2_DIR"
echo "$FILES" | while read -r name bytes sha; do
  [ -n "$name" ] || continue
  dst="$GPT2_DIR/$name"
  if [ -f "$dst" ] && [ "$(sha256_of "$dst")" = "$sha" ]; then
    how="already there"
  else
    curl -fsSL --retry 3 -A "curl" -o "$dst.part" "$BASE/$name"
    mv "$dst.part" "$dst"
    how="downloaded"
  fi
  got_sha="$(sha256_of "$dst")"
  got_bytes="$(wc -c < "$dst" | tr -d ' ')"
  if [ "$got_sha" != "$sha" ] || [ "$got_bytes" != "$bytes" ]; then
    echo "MISMATCH: $name has $got_bytes bytes, SHA-256 $got_sha; expected $bytes bytes, $sha" >&2
    exit 1
  fi
  printf '%-22s %10s bytes  sha256 %s  (%s)\n' "$name" "$got_bytes" "$got_sha" "$how"
done

step "3/3 conversion to the integer weights file $M1_WEIGHTS"
# The tracked token ids must be what GPT-2's tokenizer gives for the tracked texts.
"$M1_PYTHON" -I -m intgpt2.tokens check --tokenizer "$GPT2_DIR/tokenizer.json" \
  --text convert/calibration/calibration.json --out convert/calibration/calibration.tokens.txt
mkdir -p out
"$M1_PYTHON" -I -m intgpt2.convert --model "$GPT2_DIR/model.safetensors" --config "$GPT2_DIR/config.json" \
  --calibration convert/calibration/calibration.tokens.txt --out "$M1_WEIGHTS" --report out/convert-report.json

recorded="$(sed -n 's/^commitment //p' tests/expected/gpt2-int.digests.txt)"
if [ "$(sha256_of "$M1_WEIGHTS")" = "$recorded" ]; then
  echo "the commitment equals the one recorded in tests/expected/gpt2-int.digests.txt"
else
  echo "NOTE: the commitment differs from the one recorded in tests/expected/gpt2-int.digests.txt ($recorded)."
  echo "      The converter uses floating point (BUILDING.md, 'Set up'); the tests then compare the two"
  echo "      implementations on this file, and skip the comparison with the recorded digests."
fi

step "what is on disk now (du counts in powers of 1024)"
du -sh convert/.venv "$GPT2_DIR"
wc -c "$M1_WEIGHTS"
echo "uv keeps the packages it downloaded in its own cache, outside this checkout (uv cache dir)."

printf '\nM1 SET-UP DONE (wall time of this script: %d s)\n' "$SECONDS"
