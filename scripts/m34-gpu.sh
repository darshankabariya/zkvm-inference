#!/usr/bin/env bash
# Milestone M34 on one rented H200: GPT-2 124M's request of 512 + 512 tokens proved with the card's passes
# (crates/tensor-card) by the whole request's prover of this commit, and SP1's compressed proof of the recorded program
# (crates/tensor-model-guest, M33's record) made on the card; then GPT-2 124M served on the same machine, once its
# proof is made and the card is free, in 32-bit floats the way of the inference-proofs benchmark, and in bfloat16 as
# milestone M32 served it if asked. It is M32's run (scripts/m32-gpu.sh) without M27's build, Gemma 3 270M and Llama
# 3.2 1B, with the serving in 32-bit floats; its defaults are what the maintainer chose on 13 Dec 2026 to spend less of
# the card's time: the card's check on GPT-2's tests alone, no serving in bfloat16, and no R or request of 16 + 16
# tokens apart. Nothing here was run on a card when it was written: scripts/m20-local.sh is what was run (BUILDING.md,
# "M34").
#
# On the machine, as root, in the folder that scripts/m20-bundle.sh packed (m20-bundle, after `tar xf
# m20-bundle.tar`):
#
#   bash m34-gpu.sh [--serve LIST] [--check KIND] [--extra --inputs DIR] [--cpus N] [--piece K] [--foreground]
#
#   --serve LIST  what is served once the proof is made: float32 (the default), bfloat16, bfloat16,float32 (both), or
#                 none
#   --check KIND  the card's check, step 4 of scripts/m20-gpu.sh: gpt2 (the default: GPT-2's tests alone, its --check
#                 gpt2) or all (every test of crates/tensor-card, as M32's run made it)
#   --extra       step 3 below, which needs --inputs
#   --inputs DIR  the files that are not this commit's: DIR/SHA256SUMS over all of them, in the format of sha256sum;
#                 for --extra, laptop/gpt2-16x16.proof and laptop/gpt2-16x16.claim, the CPU prover's proof of GPT-2
#                 124M's request of 16 + 16 tokens at a piece of 2^22, made on the laptop (`tensor model-prove`)
#   --cpus N      the CPUs the provers run on (default 15, as scripts/m20-gpu.sh)
#   --piece K     lookup arguments of at most 2^K lookups (default 28)
#   --foreground  do not go to the background
#
# Without --foreground it starts itself again in the background with nohup and prints the name of its log,
# m34-gpu.log in the bundle's folder, whose last line is `M34 GPU DONE` or `M34 GPU STOPPED: ...`, however the
# script ends. After each step, and when it stops, it writes m34-results.tar beside the log: the folders results
# (scripts/m20-gpu.sh's) and results-m34 (the rest). The file BUSY is in the bundle's folder while a step runs whose
# time or memory is measured, and only then: a watcher copies nothing while it is there. The machine never stops
# itself.
#
# The steps, in order; each stops the script if it fails, but for the serving, whose failure is printed and left:
#   1. the options (the line OPTIONS); the inputs' SHA-256s, if there are inputs; NVIDIA's driver, docker and NVIDIA's
#      container toolkit, as the machine has them; then nvidia-smi sampled once a second into
#      results-m34/gpu-samples.csv, until the end;
#   2. GPT-2 124M by this commit's scripts/m20-gpu.sh, with --check gpt2 unless --check all: the card, SP1's set-up
#      and the control, the build for this card and this CPU, the card's check, the full request, SP1's compressed
#      proof and SP1's verifier here;
#   3. with --extra, GPT-2 124M again with that build: `R` committed by `tensor model-root`, timed and saved beside the
#      weights; the request of 16 + 16 tokens proved here by the CPU prover and by the card's passes, each equal word
#      for word to the CPU prover's proof made on the laptop;
#   4. GPT-2 124M's files fetched at the revision of research/runs/serving-time.md (no token): with vLLM 0.11.0 in
#      /root/venv, as M32 set it up, when bfloat16 is served; else with huggingface_hub alone, at the version M32's
#      set-up had (0.36.2);
#   5. if bfloat16 is served: GPT-2 124M served by scripts/serve-gpt2-dtype.py, as M32 served it: requests of 512 +
#      512 tokens at the two levels of concurrency of research/runs/serving-time.md (max_num_seqs 256 and 1024), three
#      timed runs each;
#   6. if float32 is served: GPT-2 124M served in 32-bit floats the benchmark's way (its STANDARD.md, section 4.5):
#      vLLM 0.32.0 of the benchmark's image, pulled by its digest and run under docker, with the engine's defaults and
#      the four options that scripts/serve-ladder.py adds, which serves the benchmark's ladder of concurrency on
#      requests of 512 + 512 tokens; GPT-2 124M's files of step 4, copied into a folder of their own. The image is
#      built with CUDA 13.0, which needs NVIDIA's driver 580 or later: with an older driver the image's own switch to
#      the libraries of CUDA's forward compatibility that it holds is set (VLLM_ENABLE_CUDA_COMPATIBILITY=1, vLLM's
#      documented way for a data-centre card on the drivers 535 and 570), and the log says so. If the machine cannot
#      run the image (no docker, the image not pulled, or the engine not started), vLLM 0.32.0, the release of the
#      image's commit, is installed from PyPI in /root/venv32, with NVIDIA's package cuda-compat-13-0 where the driver
#      is older, and the ladder is served with it; the log says which way served it.
# Each step writes results-m34/done-NAME once it has passed: a second run of this script on the machine makes again
# only what is not done. Every proof, timed or not, runs on the CPUs of step 2's list; the serving, as
# scripts/serve-gpt2-gpu.sh serves, on all of them.
#
# Needs what scripts/m20-gpu.sh needs, and for the serving network access to PyPI, to the Hugging Face hub (GPT-2
# 124M's files only) and to Docker Hub (the image). No token of any kind is on the machine. Nothing of the rental is
# printed (D-014).
#
# No security claim: VERIFIED means that SP1's verifier accepts the proof for the program it names and that the
# public values are the claim, C and the SHA-256 of the model's description.
#
# For the tests of this script (tests/m20/test_m34.py): M34_TIME, another program than /usr/bin/time; M34_VENV and
# M34_VENV32, other folders than /root/venv and /root/venv32; M34_COMPAT, another folder of the forward-compatibility
# libraries than /usr/local/cuda-13.0/compat.
set -euo pipefail
BUNDLE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$BUNDLE"
TIMER="${M34_TIME:-/usr/bin/time}"
VENV="${M34_VENV:-/root/venv}"
VENV32="${M34_VENV32:-/root/venv32}"
COMPAT="${M34_COMPAT:-/usr/local/cuda-13.0/compat}"
# GPT-2 124M's files for the serving: those of scripts/serve-gpt2-gpu.sh, at its revision; huggingface_hub at the
# version vLLM 0.11.0 brought to M32's set-up, when vLLM 0.11.0 is not wanted.
GPT2_REVISION=607a30d783dfa663caf39e06633721c8d4cfcd7e
HUB=0.36.2
# The benchmark's engine (inference-proofs at commit b1522422, systems/ref-serve/Dockerfile): vLLM 0.32.0's image by
# its digest, and the commit it was built from, which is vLLM's tag v0.32.0.
IMAGE=vllm/vllm-openai@sha256:befccf0e7e4089aa23926bb6f887a85c0d46c2a99e6de5c5ffdf5cb7957c5b34
IMAGE_COMMIT=5df63a7203cdb9328d824a27b682e77c7b9928be
CONTAINER=m34-vllm

CPUS=15
PIECE=28
SERVE=float32
CHECK=gpt2
EXTRA=0
INPUTS=""
FOREGROUND=0
ARGS=("$@")
USAGE="usage: bash m34-gpu.sh [--serve LIST] [--check KIND] [--extra --inputs DIR] [--cpus N] [--piece K] [--foreground]"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --serve) SERVE="${2:-}"; shift ;;
    --check) CHECK="${2:-}"; shift ;;
    --extra) EXTRA=1 ;;
    --inputs) INPUTS="${2:-}"; shift ;;
    --cpus) CPUS="${2:-}"; shift ;;
    --piece) PIECE="${2:-}"; shift ;;
    --foreground) FOREGROUND=1 ;;
    *) echo "$USAGE" >&2; exit 2 ;;
  esac
  shift
done
case "$CPUS$PIECE" in *[!0-9]*|"") echo "--cpus and --piece take a whole number" >&2; exit 2 ;; esac
case "$CHECK" in all|gpt2) ;; *) echo "--check takes gpt2 or all" >&2; exit 2 ;; esac
# What is served: in the order of the steps, bfloat16 before float32.
case "$SERVE" in
  float32) SERVED=(gpt2-float32) ;;
  bfloat16) SERVED=(gpt2-bfloat16) ;;
  bfloat16,float32|float32,bfloat16) SERVED=(gpt2-bfloat16 gpt2-float32) ;;
  none) SERVED=() ;;
  *) echo "--serve takes float32, bfloat16, bfloat16,float32 or none" >&2; exit 2 ;;
esac
serves() { case " ${SERVED[*]-} " in *" $1 "*) return 0 ;; *) return 1 ;; esac; }
if [ -n "$INPUTS" ]; then
  [ -d "$INPUTS" ] || { echo "--inputs names no folder" >&2; exit 2; }
  INPUTS="$(cd "$INPUTS" && pwd)"
fi
[ "$EXTRA" = 0 ] || [ -n "$INPUTS" ] || { echo "--extra needs --inputs" >&2; exit 2; }

if [ "$FOREGROUND" = 0 ]; then
  nohup bash "$BUNDLE/m34-gpu.sh" "${ARGS[@]}" --foreground > "$BUNDLE/m34-gpu.log" 2>&1 < /dev/null &
  echo "started in the background; its log: $BUNDLE/m34-gpu.log"
  exit 0
fi

RES="$BUNDLE/results-m34"
mkdir -p "$RES" "$BUNDLE/work"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
pack() {
  local have=(results-m34)
  [ -d "$BUNDLE/results" ] && have+=(results)
  tar --sort=name --owner=0 --group=0 --numeric-owner --mtime='2026-01-01 00:00:00' \
    -cf "$BUNDLE/m34-results.tar.part" -C "$BUNDLE" "${have[@]}"
  mv -f "$BUNDLE/m34-results.tar.part" "$BUNDLE/m34-results.tar"
}
SMI=""
quiet() { rm -f "$BUNDLE/BUSY"; }
# The log's last line is DONE or STOPPED, as in scripts/m20-gpu.sh.
ENDED=0
finish() {
  quiet
  if [ -n "$SMI" ]; then kill "$SMI" 2> /dev/null || true; SMI=""; fi
  if command -v docker > /dev/null 2>&1; then docker rm -f "$CONTAINER" > /dev/null 2>&1 || true; fi
  pack || true
}
stop() { ENDED=1; finish; echo "M34 GPU STOPPED: $* ($(now))"; exit 1; }
ended() {
  local code=$?
  [ "$ENDED" = 0 ] || return 0
  ENDED=1
  finish
  echo "M34 GPU STOPPED: a command failed (exit code $code) in the step last named above ($(now))"
}
trap ended EXIT
step() { echo "== $(now) $*"; echo "STEP $(now) $*" >> "$RES/steps.txt"; }
passed() { [ -e "$RES/done-$1" ]; }
pass() { echo "DONE $(now) $1" >> "$RES/steps.txt"; touch "$RES/done-$1"; pack; }
# A proof or a part of one whose time or memory is measured: bound to the CPUs of the list, under /usr/bin/time -v,
# with BUSY there while it runs.
timed() {  # output file, then the command
  local out=$1 code=0
  shift
  touch "$BUNDLE/BUSY"
  taskset -c "$LIST" "$TIMER" -v "$@" > "$out" 2>&1 || code=$?
  quiet
  return "$code"
}
# Two files the same, byte for byte, or the script stops.
same() {  # what, then pairs of files
  local what=$1 a b verdict=yes
  shift
  while [ "$#" -gt 1 ]; do
    a=$1 b=$2
    shift 2
    cmp -s "$a" "$b" || verdict=no
    echo "SAME what=\"$what\" file=$(basename "$a") sha256=$(sha "$a" 2> /dev/null || echo none) other=$(sha "$b" 2> /dev/null || echo none)" |
      tee -a "$RES/same.txt"
  done
  echo "SAME what=\"$what\" verdict=$verdict" | tee -a "$RES/same.txt"
  [ "$verdict" = yes ] || stop "$what: not the same bytes"
}

step "the options and the inputs"
echo "OPTIONS serve=$SERVE check=$CHECK extra=$EXTRA inputs=$([ -n "$INPUTS" ] && echo yes || echo none) cpus=$CPUS piece=$PIECE" |
  tee "$RES/options.txt"
if [ -n "$INPUTS" ]; then
  ( cd "$INPUTS" && sha256sum -c SHA256SUMS ) > "$RES/inputs-sums.txt" 2>&1 ||
    { grep -v ': OK$' "$RES/inputs-sums.txt" | head -5; stop "a file of the inputs has another SHA-256"; }
  if [ "$EXTRA" = 1 ]; then
    for f in laptop/gpt2-16x16.proof laptop/gpt2-16x16.claim; do
      grep -q "  $f\$" "$INPUTS/SHA256SUMS" || stop "the inputs have no $f"
    done
  fi
  echo "inputs: $(grep -c '' "$INPUTS/SHA256SUMS") files, every one as its SHA256SUMS says"
fi
# What the serving in 32-bit floats will meet (step 6): the driver, docker and NVIDIA's container toolkit.
DRIVER="$(nvidia-smi --query-gpu=driver_version --format=csv,noheader | head -1 | tr -d ' ')"
{
  echo "DRIVER version=$DRIVER"
  echo "DOCKER $( (docker --version 2> /dev/null || echo none) | head -1)"
  echo "TOOLKIT $( (nvidia-ctk --version 2> /dev/null || echo none) | head -1)"
} | tee "$RES/machine-serving.txt"
nvidia-smi --query-gpu=timestamp,utilization.gpu,memory.used --format=csv,noheader -l 1 >> "$RES/gpu-samples.csv" &
SMI=$!
pack

if passed gpt2-main; then
  echo "GPT-2 124M by this commit's scripts/m20-gpu.sh was done by an earlier run: not made again"
else
  step "GPT-2 124M, this commit's build: scripts/m20-gpu.sh"
  MAIN=(--foreground --cpus "$CPUS" --piece "$PIECE")
  [ "$CHECK" = all ] || MAIN+=(--check gpt2)
  echo "m20-gpu.sh ${MAIN[*]}"
  code=0
  touch "$BUNDLE/BUSY"
  bash "$BUNDLE/m20-gpu.sh" "${MAIN[@]}" > "$RES/m20-main.log" 2>&1 || code=$?
  quiet
  grep -E '^(== |CPUS|BUILD|CHECK|RESULT card_|M20 GPU)|Elapsed|Maximum resident' "$RES/m20-main.log" || true
  [ "$code" = 0 ] && [ "$(tail -1 "$RES/m20-main.log" | cut -c1-12)" = "M20 GPU DONE" ] ||
    stop "scripts/m20-gpu.sh did not end with M20 GPU DONE (exit code $code)"
  pass gpt2-main
fi

# What scripts/m20-gpu.sh left and set up for itself, set up again here: its build, its list of CPUs, Rust, SP1's GPU
# server and NVIDIA's runtime.
REPO="$BUNDLE/work/zkvm-inference"
TENSOR="$REPO/crates/tensor-host/target/release/tensor"
M5_REPO="$BUNDLE/work/m5/m5-bundle/zkvm-inference"
export PATH="$HOME/.sp1/bin:$PATH:/usr/local/cuda/bin"
if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
if [ -d "$M5_REPO/.tools/cuda-runtime-12.8.90" ]; then
  export LD_LIBRARY_PATH="$M5_REPO/.tools/cuda-runtime-12.8.90${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
export LD_LIBRARY_PATH="${LD_LIBRARY_PATH:+$LD_LIBRARY_PATH:}/usr/local/cuda/lib64"
LIST="$(sed -n 's/^CPUS n=[0-9]* list=\([0-9,]*\) .*/\1/p' "$BUNDLE/results/cpus.txt")"
[ -n "$LIST" ] || stop "scripts/m20-gpu.sh left no list of CPUs"
[ -x "$TENSOR" ] || stop "scripts/m20-gpu.sh left no build of tensor"
echo "CPUS list=$LIST tensor_sha256=$(sha "$TENSOR")" | tee "$RES/cpus.txt"
cd "$REPO"
mkdir -p out/m34

if [ "$EXTRA" = 0 ]; then
  echo "GPT-2 124M's R and request of 16 + 16 tokens apart: not made (no --extra)"
elif passed gpt2-extra; then
  echo "GPT-2 124M's R and request of 16 + 16 tokens were done by an earlier run: not made again"
else
  step "GPT-2 124M: R committed by tensor model-root, timed"
  export DESCRIPTION="$REPO/descriptions/gpt2-124m.txt"
  sha256sum out/gpt2-int.bin tests/requests/gpt2-16x16.txt tests/requests/gpt2-512x512.txt "$DESCRIPTION" |
    tee "$RES/gpt2-files.txt"
  timed "$RES/gpt2-root.txt" "$TENSOR" model-root out/gpt2-int.bin ||
    { tail -5 "$RES/gpt2-root.txt"; stop "GPT-2 124M: R was not committed"; }
  grep -E '^RESULT model_root|Elapsed|Maximum resident' "$RES/gpt2-root.txt" || true
  step "GPT-2 124M: the request of 16 + 16 tokens by the CPU prover here, against the laptop's"
  code=0
  timed "$RES/gpt2-16-cpu.txt" "$TENSOR" model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 \
    out/m34/gpt2-16.cpu.proof out/m34/gpt2-16.cpu.claim || code=$?
  grep -E '^RESULT model_(prove|claim)' "$RES/gpt2-16-cpu.txt" | cut -c1-400 || true
  [ "$code" = 0 ] || { tail -5 "$RES/gpt2-16-cpu.txt"; stop "GPT-2 124M: the CPU prover did not prove the request of 16 + 16 tokens"; }
  same "gpt2: the CPU prover's proof of 16 + 16 tokens here and the laptop's" \
    out/m34/gpt2-16.cpu.proof "$INPUTS/laptop/gpt2-16x16.proof" out/m34/gpt2-16.cpu.claim "$INPUTS/laptop/gpt2-16x16.claim"
  step "GPT-2 124M: the request of 16 + 16 tokens with the card's passes, against the laptop's"
  code=0
  "$TENSOR" card-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m34/gpt2-16.card.proof \
    out/m34/gpt2-16.card.claim > "$RES/gpt2-16-card.txt" 2>&1 || code=$?
  grep -E '^RESULT card_(prove|claim)' "$RES/gpt2-16-card.txt" | cut -c1-400 || true
  [ "$code" = 0 ] || { tail -5 "$RES/gpt2-16-card.txt"; stop "gpt2: the request of 16 + 16 tokens was not proved with the card's passes"; }
  same "gpt2: the card's proof of 16 + 16 tokens and the CPU prover's made on the laptop" \
    out/m34/gpt2-16.card.proof "$INPUTS/laptop/gpt2-16x16.proof" \
    out/m34/gpt2-16.card.claim "$INPUTS/laptop/gpt2-16x16.claim"
  unset DESCRIPTION
  pass gpt2-extra
fi

# The serving in bfloat16: vLLM 0.11.0 once, with transformers below 5, as scripts/serve-gpt2-gpu.sh sets it up, and
# scripts/serve-gpt2-dtype.py at the two levels, as milestone M32 served.
serve_setup() {
  if [ -e "$RES/done-serve-setup" ]; then return 0; fi
  step "the serving's set-up: vLLM 0.11.0 in $VENV, GPT-2 124M's files at revision $GPT2_REVISION (no token)"
  local code=0
  # Each command of the set-up joined to the next by &&: inside a list whose status is tested, `set -e` stops nothing.
  {
    nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader &&
      if "$VENV/bin/python" -c "import sys, vllm; sys.exit(vllm.__version__ != '0.11.0')" 2> /dev/null; then
        echo "vLLM 0.11.0 is in $VENV already: not installed again"
      else
        export DEBIAN_FRONTEND=noninteractive &&
          apt-get update -q > /dev/null &&
          apt-get install -y -q --no-install-recommends python3 python3-venv python3-dev build-essential curl \
            ca-certificates > /dev/null &&
          python3 -m venv "$VENV" &&
          "$VENV/bin/pip" install -q --upgrade pip &&
          "$VENV/bin/pip" install -q "vllm==0.11.0" &&
          "$VENV/bin/pip" install -q "transformers>=4.56,<5"
      fi &&
      { "$VENV/bin/pip" list 2> /dev/null | grep -iE '^(vllm|torch|transformers|tokenizers|triton|huggingface.hub) '; } &&
      "$VENV/bin/python" -c "
from huggingface_hub import snapshot_download
print('GPT2_DIR', snapshot_download('openai-community/gpt2', revision='$GPT2_REVISION', allow_patterns=['config.json','generation_config.json','model.safetensors','tokenizer.json','tokenizer_config.json','vocab.json','merges.txt']))"
  } > "$RES/serve-setup.log" 2>&1 || code=$?
  grep -E '^(vllm|torch|transformers|tokenizers|triton|huggingface)' "$RES/serve-setup.log" || true
  if [ "$code" = 0 ]; then pass serve-setup; else echo "SERVING the set-up failed (exit code $code)"; tail -5 "$RES/serve-setup.log"; fi
}
# GPT-2 124M's files alone, when nothing is served in bfloat16: huggingface_hub at M32's version, no vLLM.
files_setup() {
  if [ -e "$RES/done-files-setup" ]; then return 0; fi
  step "GPT-2 124M's files at revision $GPT2_REVISION (no token), by huggingface_hub $HUB in $VENV"
  local code=0
  {
    if "$VENV/bin/python" -c "import sys, huggingface_hub as h; sys.exit(h.__version__ != '$HUB')" 2> /dev/null; then
      echo "huggingface_hub $HUB is in $VENV already: not installed again"
    else
      export DEBIAN_FRONTEND=noninteractive &&
        apt-get update -q > /dev/null &&
        apt-get install -y -q --no-install-recommends python3 python3-venv ca-certificates > /dev/null &&
        python3 -m venv "$VENV" &&
        "$VENV/bin/pip" install -q --upgrade pip &&
        "$VENV/bin/pip" install -q "huggingface_hub==$HUB"
    fi &&
      { "$VENV/bin/pip" list 2> /dev/null | grep -iE '^huggingface.hub '; } &&
      "$VENV/bin/python" -c "
from huggingface_hub import snapshot_download
print('GPT2_DIR', snapshot_download('openai-community/gpt2', revision='$GPT2_REVISION', allow_patterns=['config.json','generation_config.json','model.safetensors','tokenizer.json','tokenizer_config.json','vocab.json','merges.txt']))"
  } > "$RES/files-setup.log" 2>&1 || code=$?
  grep -E '^huggingface' "$RES/files-setup.log" || true
  if [ "$code" = 0 ]; then pass files-setup; else echo "SERVING the files' set-up failed (exit code $code)"; tail -5 "$RES/files-setup.log"; fi
}
serve() {  # name program folder [options]
  local name=$1 program=$2 folder=$3 s code
  shift 3
  if passed "serve-$name"; then echo "$name was served by an earlier run: not served again"; return 0; fi
  [ -e "$RES/done-serve-setup" ] || { echo "SERVING $name not served: no set-up"; return 0; }
  step "$name served: $program, requests of 512 + 512 tokens"
  pkill -f sp1-gpu-server 2> /dev/null || true
  echo "SERVE name=$name card_before=\"$(nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader)\"" |
    tee -a "$RES/serve-$name.txt"
  sha256sum "$folder/model.safetensors" "$REPO/scripts/$program" | tee -a "$RES/serve-$name.txt"
  for s in 256 1024; do
    echo "=== max_num_seqs $s, $(date -u +%H:%M:%SZ)" | tee -a "$RES/serve-$name.txt"
    code=0
    touch "$BUNDLE/BUSY"
    HF_HUB_OFFLINE=1 TRANSFORMERS_OFFLINE=1 "$VENV/bin/python" "$REPO/scripts/$program" --model-dir "$folder" \
      --max-num-seqs "$s" --sizes 512 --runs 3 "$@" > "$RES/serve-$name-$s.log" 2>&1 || code=$?
    quiet
    grep -E "^(VERSIONS|CONFIG|DTYPE|RESULT|SUMMARY|SERVE DONE)|Traceback|Error:" "$RES/serve-$name-$s.log" |
      grep -v "Error retrieving safetensors" | tee -a "$RES/serve-$name.txt" || true
    echo "SERVE name=$name max_num_seqs=$s exit=$code" | tee -a "$RES/serve-$name.txt"
    pack
    [ "$code" = 0 ] || { echo "SERVING $name failed at max_num_seqs $s"; return 0; }
  done
  pass "serve-$name"
}

if serves gpt2-bfloat16; then
  serve_setup
  GPT2_DIR="$(sed -n 's/^GPT2_DIR //p' "$RES/serve-setup.log" 2> /dev/null | tail -1)"
elif serves gpt2-float32; then
  files_setup
  GPT2_DIR="$(sed -n 's/^GPT2_DIR //p' "$RES/files-setup.log" 2> /dev/null | tail -1)"
else
  GPT2_DIR=""
fi
if serves gpt2-bfloat16 && [ -n "$GPT2_DIR" ]; then
  serve gpt2-bfloat16 serve-gpt2-dtype.py "$GPT2_DIR" --dtype bfloat16
fi

# The serving in 32-bit floats, the benchmark's way: the ladder of scripts/serve-ladder.py on vLLM 0.32.0, from the
# benchmark's image if the machine runs it, else from PyPI.
COMPAT_ON=0
case "$DRIVER" in [0-9]*) [ "${DRIVER%%.*}" -ge 580 ] || COMPAT_ON=1 ;; esac
ladder() {  # way, then the engine's command (its model's folder last)
  local way=$1 code=0 stopper=""
  shift
  [ "$way" = image ] && stopper="docker stop -t 60 $CONTAINER"
  echo "=== the ladder, vLLM 0.32.0 by the $way, $(date -u +%H:%M:%SZ)" | tee -a "$RES/serve-gpt2-float32.txt"
  touch "$BUNDLE/BUSY"
  python3 -I "$REPO/scripts/serve-ladder.py" --model-dir "${*: -1}" --dtype float32 --log "$RES/engine-$way.log" \
    --stop "$stopper" -- "$@" > "$RES/serve-gpt2-float32-$way.log" 2>&1 || code=$?
  quiet
  grep -E '^(PROMPTS|ENGINE|SPAN|LADDER)' "$RES/serve-gpt2-float32-$way.log" | cut -c1-600 | tee -a "$RES/serve-gpt2-float32.txt" || true
  echo "SERVE name=gpt2-float32 way=$way exit=$code" | tee -a "$RES/serve-gpt2-float32.txt"
  pack
  return "$code"
}
image_ready() {
  step "gpt2-float32: the benchmark's image of vLLM 0.32.0, pulled by its digest"
  local code=0
  {
    docker pull "$IMAGE" &&
      docker image inspect "$IMAGE" --format 'IMAGE id={{.Id}} digests={{json .RepoDigests}}' &&
      docker image inspect "$IMAGE" --format '{{range .Config.Env}}{{println .}}{{end}}' |
        grep -E '^(VLLM_BUILD_COMMIT|VLLM_IMAGE_TAG|CUDA_VERSION|VLLM_ENABLE_CUDA_COMPATIBILITY)='
  } > "$RES/image.txt" 2>&1 || code=$?
  grep -E '^(IMAGE|VLLM_|CUDA_)' "$RES/image.txt" || true
  [ "$code" = 0 ] && grep -qx "VLLM_BUILD_COMMIT=$IMAGE_COMMIT" "$RES/image.txt" ||
    { echo "SERVING gpt2-float32: the image was not pulled, or is not of vLLM's commit $IMAGE_COMMIT"; tail -3 "$RES/image.txt"; return 1; }
}
venv32_ready() {
  step "gpt2-float32: vLLM 0.32.0, the release of the image's commit, installed from PyPI in $VENV32"
  local code=0
  {
    if "$VENV32/bin/python" -c "import sys, vllm; sys.exit(vllm.__version__ != '0.32.0')" 2> /dev/null; then
      echo "vLLM 0.32.0 is in $VENV32 already: not installed again"
    else
      python3 -m venv "$VENV32" &&
        "$VENV32/bin/pip" install -q --upgrade pip &&
        "$VENV32/bin/pip" install -q "vllm==0.32.0"
    fi &&
      if [ "$COMPAT_ON" = 1 ] && [ ! -d "$COMPAT" ]; then
        export DEBIAN_FRONTEND=noninteractive && apt-get update -q > /dev/null &&
          apt-get install -y -q --no-install-recommends cuda-compat-13-0 > /dev/null
      fi &&
      { "$VENV32/bin/pip" list 2> /dev/null | grep -iE '^(vllm|torch|transformers|triton) '; }
  } > "$RES/venv32.log" 2>&1 || code=$?
  grep -E '^(vllm|torch|transformers|triton) ' "$RES/venv32.log" || true
  [ "$code" = 0 ] || { echo "SERVING gpt2-float32: vLLM 0.32.0 was not installed (exit code $code)"; tail -3 "$RES/venv32.log"; return 1; }
}
float32() {
  if passed serve-gpt2-float32; then echo "gpt2-float32 was served by an earlier run: not served again"; return 0; fi
  [ -n "$GPT2_DIR" ] || { echo "SERVING gpt2-float32 not served: no files of GPT-2 124M"; return 0; }
  step "gpt2-float32 served the benchmark's way: the ladder of scripts/serve-ladder.py, requests of 512 + 512 tokens"
  pkill -f sp1-gpu-server 2> /dev/null || true
  local files="$BUNDLE/work/gpt2-files" code=3 way=image
  rm -rf "$files"
  mkdir -p "$files"
  cp -L "$GPT2_DIR"/* "$files"/
  {
    echo "SERVE name=gpt2-float32 card_before=\"$(nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader)\""
    sha256sum "$files"/* "$REPO/scripts/serve-ladder.py"
    echo "DRIVER version=$DRIVER compat=$COMPAT_ON"
  } | tee -a "$RES/serve-gpt2-float32.txt"
  if command -v docker > /dev/null 2>&1 && image_ready; then
    docker rm -f "$CONTAINER" > /dev/null 2>&1 || true
    code=0
    if [ "$COMPAT_ON" = 1 ]; then
      ladder image docker run --rm --name "$CONTAINER" --gpus all --ipc=host --network host \
        -e VLLM_ENABLE_CUDA_COMPATIBILITY=1 -v "$files:/models:ro" "$IMAGE" /models || code=$?
    else
      ladder image docker run --rm --name "$CONTAINER" --gpus all --ipc=host --network host \
        -v "$files:/models:ro" "$IMAGE" /models || code=$?
    fi
  else
    echo "SERVING gpt2-float32: the machine cannot run the image (docker: $(command -v docker || echo none))"
  fi
  if [ "$code" = 3 ]; then
    way=venv
    if venv32_ready; then
      code=0
      if [ "$COMPAT_ON" = 1 ]; then
        ladder venv env VLLM_ENABLE_CUDA_COMPATIBILITY=1 "VLLM_CUDA_COMPATIBILITY_PATH=$COMPAT" "$VENV32/bin/vllm" \
          serve "$files" || code=$?
      else
        ladder venv "$VENV32/bin/vllm" serve "$files" || code=$?
      fi
    fi
  fi
  if [ "$code" = 0 ]; then
    echo "SERVED gpt2-float32 way=$way" | tee -a "$RES/serve-gpt2-float32.txt"
    pass serve-gpt2-float32
  else
    echo "SERVING gpt2-float32 failed (way $way, exit code $code)"
  fi
}
if serves gpt2-float32; then float32; fi

step "the end"
for name in ${SERVED[@]+"${SERVED[@]}"}; do
  passed "serve-$name" || echo "SERVING $name: not served"
done
ENDED=1
finish
echo "M34 GPU DONE ($(now))"
