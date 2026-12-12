#!/usr/bin/env bash
# Milestone M32 on one rented H200: one request of 512 + 512 tokens of each of build B's three models, GPT-2 124M,
# Gemma 3 270M and Llama 3.2 1B, proved with the card's passes (crates/tensor-card) by the whole request's prover of
# this commit, and SP1's compressed proof of the recorded program (crates/tensor-model-guest, M30's record) made on the
# card; GPT-2 124M's request proved again by M27's build (commit a7ec9be) on the same machine; and each model served
# on the same machine, once its proofs are made and the card is free, for the multiples. Nothing here was run on a
# card when it was written: scripts/m20-local.sh is what was run (BUILDING.md, "M32").
#
# Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama
# 3.2 1B is Meta's model, released under Meta's Llama 3.2 Community License Agreement with Meta's acceptable use
# policy. Whoever copies their files to a machine and runs this is bound by them.
#
# On the machine, as root, in the folder that scripts/m20-bundle.sh packed (m20-bundle, after `tar xf
# m20-bundle.tar`), with the folder of the inputs (below) beside it:
#
#   bash m32-gpu.sh --inputs DIR [--cpus N] [--piece K] [--foreground]
#
#   --inputs DIR  the files that are not this commit's: DIR/SHA256SUMS over all of them, in the format of sha256sum;
#                 m27-bundle.tar, the bundle of scripts/m20-bundle.sh made at commit a7ec9be; gemma3-int.bin and
#                 llama3-1b-int.bin, the integer weights files; laptop/NAME-16x16.proof and .claim for gpt2, gemma3
#                 and llama3, the CPU prover's proofs of the requests of 16 + 16 tokens at a piece of 2^22, made on
#                 the laptop (`tensor model-prove`); serve/gemma3/ and serve/llama3/, the files that vLLM loads, each
#                 folder with a SHA256SUMS of its own
#   --cpus N      the CPUs the provers run on (default 15, as scripts/m20-gpu.sh)
#   --piece K     lookup arguments of at most 2^K lookups (default 28)
#   --foreground  do not go to the background
#
# Without --foreground it starts itself again in the background with nohup and prints the name of its log,
# m32-gpu.log in the bundle's folder, whose last line is `M32 GPU DONE` or `M32 GPU STOPPED: ...`, however the
# script ends. After each step, and when it stops, it writes m32-results.tar beside the log: the folders results
# (scripts/m20-gpu.sh's, of this commit), results-m27 (the same of M27's build) and results-m32 (the rest). The
# file BUSY is in the bundle's folder while a step runs whose time or memory is measured, and only then: a watcher
# copies nothing while it is there. The machine never stops itself.
#
# The steps, in order; each stops the script if it fails, but for the serving, whose failure is printed and left:
#   1. the inputs' SHA-256s; then nvidia-smi sampled once a second into results-m32/gpu-samples.csv, until the end;
#   2. GPT-2 124M by this commit's scripts/m20-gpu.sh, unchanged: the card, SP1's set-up and the control, the build
#      for this card and this CPU, the card's check (the card's passes against the CPU prover on the synthetic models
#      of the three templates and on GPT-2's request of 16 + 16 tokens), the full request, SP1's compressed proof
#      and SP1's verifier here;
#   3. GPT-2 124M again with that build: `R` committed by `tensor model-root`, timed and saved beside the weights;
#      the request of 16 + 16 tokens proved here by the CPU prover and by the card's passes, each equal word for word
#      to the CPU prover's proof made on the laptop (the laptop's proofs of the other two models stand for this
#      machine's CPU prover only if this one is);
#   4. GPT-2 124M by M27's build: the second bundle's scripts/m20-gpu.sh, unchanged (it makes SP1's set-up, the
#      control, its build and its check again, in its own folder);
#   5. GPT-2 124M served: vLLM 0.11.0 set up in /root/venv, GPT-2 124M's files fetched at the revision of
#      research/runs/serving-time.md (no token), then scripts/serve-gpt2-dtype.py in float32 and in bfloat16;
#   6. Gemma 3 270M, then 7. Llama 3.2 1B, each with this commit's build and its own description: the files'
#      SHA-256s; `R` committed by `tensor model-root`, timed; the request of 16 + 16 tokens with the card's passes,
#      equal word for word to the laptop's proof, or the script stops before any time is taken; the full request
#      under /usr/bin/time -v; SP1's compressed proof on the card, tried again as step 2 tries it; SP1's verifier
#      here; then the model served (scripts/serve-gemma3.py, scripts/serve-llama3.py, bfloat16).
# Each step of a model writes results-m32/done-NAME once it has passed: a second run of this script on the machine
# makes again only what is not done. Every proof, timed or not, runs on the CPUs of step 2's list; the serving, as
# scripts/serve-gpt2-gpu.sh serves, on all of them. The serving is of requests of 512 + 512 tokens only, at the two
# levels of concurrency of research/runs/serving-time.md (max_num_seqs 256 and 1024), three timed runs each.
#
# Needs what scripts/m20-gpu.sh needs, and network access to PyPI and to the Hugging Face hub for the serving
# (GPT-2 124M's files only; the other two models' come in the inputs). No token of any kind is on the machine.
# Nothing of the rental is printed (D-014).
#
# No security claim: VERIFIED means that SP1's verifier accepts the proof for the program it names and that the
# public values are the claim, C and the SHA-256 of the model's description.
#
# For the tests of this script (tests/m20/test_m32.py): M32_TIME, another program than /usr/bin/time; M32_VENV,
# another folder than /root/venv; M32_SERVER and M32_SOCKET, another GPU server and socket than SP1's.
set -euo pipefail
BUNDLE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$BUNDLE"
TIMER="${M32_TIME:-/usr/bin/time}"
VENV="${M32_VENV:-/root/venv}"
M27_COMMIT=a7ec9be89108ee4592e7779df35803e23151b005
# GPT-2 124M's files for the serving: those of scripts/serve-gpt2-gpu.sh, at its revision.
GPT2_REVISION=607a30d783dfa663caf39e06633721c8d4cfcd7e

CPUS=15
PIECE=28
INPUTS=""
FOREGROUND=0
ARGS=("$@")
while [ "$#" -gt 0 ]; do
  case "$1" in
    --inputs) INPUTS="${2:-}"; shift ;;
    --cpus) CPUS="${2:-}"; shift ;;
    --piece) PIECE="${2:-}"; shift ;;
    --foreground) FOREGROUND=1 ;;
    *) echo "usage: bash m32-gpu.sh --inputs DIR [--cpus N] [--piece K] [--foreground]" >&2; exit 2 ;;
  esac
  shift
done
case "$CPUS$PIECE" in *[!0-9]*|"") echo "--cpus and --piece take a whole number" >&2; exit 2 ;; esac
[ -n "$INPUTS" ] && [ -d "$INPUTS" ] || { echo "--inputs names no folder" >&2; exit 2; }
INPUTS="$(cd "$INPUTS" && pwd)"

if [ "$FOREGROUND" = 0 ]; then
  nohup bash "$BUNDLE/m32-gpu.sh" "${ARGS[@]}" --foreground > "$BUNDLE/m32-gpu.log" 2>&1 < /dev/null &
  echo "started in the background; its log: $BUNDLE/m32-gpu.log"
  exit 0
fi

RES="$BUNDLE/results-m32"
W27="$BUNDLE/work/m27"
mkdir -p "$RES" "$BUNDLE/work"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
pack() {
  rm -rf "$BUNDLE/results-m27"
  if [ -d "$W27/m20-bundle/results" ]; then cp -r "$W27/m20-bundle/results" "$BUNDLE/results-m27"; fi
  local have=(results-m32)
  [ -d "$BUNDLE/results" ] && have+=(results)
  [ -d "$BUNDLE/results-m27" ] && have+=(results-m27)
  tar --sort=name --owner=0 --group=0 --numeric-owner --mtime='2026-01-01 00:00:00' \
    -cf "$BUNDLE/m32-results.tar.part" -C "$BUNDLE" "${have[@]}"
  mv -f "$BUNDLE/m32-results.tar.part" "$BUNDLE/m32-results.tar"
}
SMI=""
quiet() { rm -f "$BUNDLE/BUSY"; }
# The log's last line is DONE or STOPPED, as in scripts/m20-gpu.sh.
ENDED=0
finish() {
  quiet
  if [ -n "$SMI" ]; then kill "$SMI" 2> /dev/null || true; SMI=""; fi
  pack || true
}
stop() { ENDED=1; finish; echo "M32 GPU STOPPED: $* ($(now))"; exit 1; }
ended() {
  local code=$?
  [ "$ENDED" = 0 ] || return 0
  ENDED=1
  finish
  echo "M32 GPU STOPPED: a command failed (exit code $code) in the step last named above ($(now))"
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

step "the inputs: their SHA-256s"
( cd "$INPUTS" && sha256sum -c SHA256SUMS ) > "$RES/inputs-sums.txt" 2>&1 ||
  { grep -v ': OK$' "$RES/inputs-sums.txt" | head -5; stop "a file of the inputs has another SHA-256"; }
for f in m27-bundle.tar gemma3-int.bin llama3-1b-int.bin laptop/gpt2-16x16.proof laptop/gemma3-16x16.proof \
    laptop/llama3-16x16.proof serve/gemma3/SHA256SUMS serve/llama3/SHA256SUMS; do
  grep -q "  $f\$" "$INPUTS/SHA256SUMS" || stop "the inputs have no $f"
done
echo "inputs: $(grep -c '' "$INPUTS/SHA256SUMS") files, every one as its SHA256SUMS says"
nvidia-smi --query-gpu=timestamp,utilization.gpu,memory.used --format=csv,noheader -l 1 >> "$RES/gpu-samples.csv" &
SMI=$!
pack

if passed gpt2-main; then
  echo "GPT-2 124M by this commit's scripts/m20-gpu.sh was done by an earlier run: not made again"
else
  step "GPT-2 124M, this commit's build: scripts/m20-gpu.sh"
  code=0
  touch "$BUNDLE/BUSY"
  bash "$BUNDLE/m20-gpu.sh" --foreground --cpus "$CPUS" --piece "$PIECE" > "$RES/m20-main.log" 2>&1 || code=$?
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
mkdir -p out/m32

# SP1's compressed proof of the whole request's verifier, tried again as scripts/m20-gpu.sh tries it.
SERVER="${M32_SERVER:-$HOME/.sp1/bin/sp1-gpu-server}"
SOCKET="${M32_SOCKET:-/tmp/sp1-cuda-0.sock}"
WARM=""
warm() {
  rm -f "$SOCKET"
  env CUDA_VISIBLE_DEVICES=0 taskset -c "$LIST" "$SERVER" > "$RES/gpu-server.txt" 2>&1 &
  WARM=$!
  local i
  for i in $(seq 60); do
    [ -S "$SOCKET" ] && break
    sleep 1
  done
  echo "a GPU server was started beforehand; its socket is $([ -S "$SOCKET" ] && echo there || echo missing) after $i s"
}
cool() {
  [ -n "$WARM" ] || return 0
  kill "$WARM" 2> /dev/null || true
  wait "$WARM" 2> /dev/null || true
  WARM=""
}
sp1() {  # name weights
  local name=$1 weights=$2 attempt started code
  for attempt in 1 2 3; do
    [ "$attempt" = 1 ] || warm
    started=$SECONDS
    code=0
    timed "$RES/$name-sp1-$attempt.txt" env CUDA_VISIBLE_DEVICES=0 "$TENSOR" card-sp1-prove "$weights" \
      "out/m32/$name-full.claim" "out/m32/$name-full.proof" "out/m32/$name-full.sp1" cuda || code=$?
    cool
    grep -E '^RESULT card_sp1|Elapsed|Maximum resident' "$RES/$name-sp1-$attempt.txt" || true
    if [ "$code" = 0 ]; then
      cp -f "out/m32/$name-full.sp1" "$RES/"
      pack
      return 0
    fi
    echo "attempt $attempt of SP1's proof failed (exit code $code)"
    [ "$((SECONDS - started))" -le 120 ] || break
  done
  pack
  stop "$name: SP1's compressed proof of the whole request's verifier was not made"
}
verify() {  # name weights
  local name=$1 weights=$2 code=0
  "$TENSOR" card-sp1-verify "$weights" "out/m32/$name-full.claim" "out/m32/$name-full.proof" "out/m32/$name-full.sp1" \
    > "$RES/$name-sp1-verify.txt" 2>&1 || code=$?
  grep -E '^RESULT card_sp1_verify' "$RES/$name-sp1-verify.txt" || true
  [ "$code" = 0 ] && grep -q '^RESULT card_sp1_verify .*verdict=VERIFIED' "$RES/$name-sp1-verify.txt" ||
    stop "$name: SP1's verifier did not accept the proof here (exit code $code)"
}
root() {  # name weights
  timed "$RES/$1-root.txt" "$TENSOR" model-root "$2" || { tail -5 "$RES/$1-root.txt"; stop "$1: R was not committed"; }
  grep -E '^RESULT model_root|Elapsed|Maximum resident' "$RES/$1-root.txt" || true
}
# The request of 16 + 16 tokens with the card's passes, against the laptop's proof by the CPU prover.
card16() {  # name weights request
  local name=$1 weights=$2 request=$3 code=0
  "$TENSOR" card-prove "$weights" "$request" 22 "out/m32/$name-16.card.proof" "out/m32/$name-16.card.claim" \
    > "$RES/$name-16-card.txt" 2>&1 || code=$?
  grep -E '^RESULT card_(prove|claim)' "$RES/$name-16-card.txt" | cut -c1-400 || true
  [ "$code" = 0 ] || { tail -5 "$RES/$name-16-card.txt"; stop "$name: the request of 16 + 16 tokens was not proved with the card's passes"; }
  same "$name: the card's proof of 16 + 16 tokens and the CPU prover's made on the laptop" \
    "out/m32/$name-16.card.proof" "$INPUTS/laptop/$name-16x16.proof" \
    "out/m32/$name-16.card.claim" "$INPUTS/laptop/$name-16x16.claim"
}
full() {  # name weights request
  local name=$1 weights=$2 request=$3 code=0
  timed "$RES/$name-full.txt" "$TENSOR" card-prove "$weights" "$request" "$PIECE" "out/m32/$name-full.proof" \
    "out/m32/$name-full.claim" || code=$?
  grep -E '^RESULT card_(prove|claim)|Elapsed|Maximum resident' "$RES/$name-full.txt" | cut -c1-600 || true
  cp -f "out/m32/$name-full.claim" "out/m32/$name-full.proof" "$RES/" 2> /dev/null || true
  pack
  [ "$code" = 0 ] || { tail -20 "$RES/$name-full.txt"; stop "$name: the full request was not proved (exit code $code)"; }
}

if passed gpt2-extra; then
  echo "GPT-2 124M's R and request of 16 + 16 tokens were done by an earlier run: not made again"
else
  step "GPT-2 124M: R committed by tensor model-root, timed"
  export DESCRIPTION="$REPO/descriptions/gpt2-124m.txt"
  sha256sum out/gpt2-int.bin tests/requests/gpt2-16x16.txt tests/requests/gpt2-512x512.txt "$DESCRIPTION" |
    tee "$RES/gpt2-files.txt"
  root gpt2 out/gpt2-int.bin
  step "GPT-2 124M: the request of 16 + 16 tokens by the CPU prover here, against the laptop's"
  code=0
  timed "$RES/gpt2-16-cpu.txt" "$TENSOR" model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 \
    out/m32/gpt2-16.cpu.proof out/m32/gpt2-16.cpu.claim || code=$?
  grep -E '^RESULT model_(prove|claim)' "$RES/gpt2-16-cpu.txt" | cut -c1-400 || true
  [ "$code" = 0 ] || { tail -5 "$RES/gpt2-16-cpu.txt"; stop "GPT-2 124M: the CPU prover did not prove the request of 16 + 16 tokens"; }
  same "gpt2: the CPU prover's proof of 16 + 16 tokens here and the laptop's" \
    out/m32/gpt2-16.cpu.proof "$INPUTS/laptop/gpt2-16x16.proof" out/m32/gpt2-16.cpu.claim "$INPUTS/laptop/gpt2-16x16.claim"
  step "GPT-2 124M: the request of 16 + 16 tokens with the card's passes, against the laptop's"
  card16 gpt2 out/gpt2-int.bin tests/requests/gpt2-16x16.txt
  unset DESCRIPTION
  pass gpt2-extra
fi

if passed gpt2-m27; then
  echo "GPT-2 124M by M27's build was done by an earlier run: not made again"
else
  step "GPT-2 124M, M27's build (commit $M27_COMMIT): its scripts/m20-gpu.sh"
  mkdir -p "$W27"
  [ -d "$W27/m20-bundle" ] || tar -xf "$INPUTS/m27-bundle.tar" -C "$W27"
  [ "$(cat "$W27/m20-bundle/commit.txt")" = "$M27_COMMIT" ] || stop "the second bundle is not of M27's commit"
  code=0
  touch "$BUNDLE/BUSY"
  bash "$W27/m20-bundle/m20-gpu.sh" --foreground --cpus "$CPUS" --piece "$PIECE" > "$RES/m20-m27.log" 2>&1 || code=$?
  quiet
  grep -E '^(== |CPUS|BUILD|CHECK|RESULT card_|M20 GPU)|Elapsed|Maximum resident' "$RES/m20-m27.log" || true
  [ "$code" = 0 ] && [ "$(tail -1 "$RES/m20-m27.log" | cut -c1-12)" = "M20 GPU DONE" ] ||
    stop "M27's scripts/m20-gpu.sh did not end with M20 GPU DONE (exit code $code)"
  pass gpt2-m27
fi

# The serving: vLLM 0.11.0 once, with transformers below 5, as scripts/serve-gpt2-gpu.sh sets it up.
SERVED=""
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
# A model served at the two levels of concurrency, requests of 512 + 512 tokens, after SP1's GPU server is gone.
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
  SERVED="$SERVED $name"
  pass "serve-$name"
}

serve_setup
GPT2_DIR="$(sed -n 's/^GPT2_DIR //p' "$RES/serve-setup.log" 2> /dev/null | tail -1)"
if [ -n "$GPT2_DIR" ]; then
  serve gpt2-float32 serve-gpt2-dtype.py "$GPT2_DIR" --dtype float32
  serve gpt2-bfloat16 serve-gpt2-dtype.py "$GPT2_DIR" --dtype bfloat16
fi

# Gemma 3 270M and Llama 3.2 1B, each with its description: R, the check, the full request, SP1, the verifier.
model() {  # name weights-file request-16 request-512 description serving-program
  local name=$1 weights="out/$2" q16=$3 q512=$4 description=$5 program=$6
  export DESCRIPTION="$REPO/$description"
  if passed "$name"; then
    echo "$name's proofs were made by an earlier run: not made again"
  else
    step "$name: the files' SHA-256s"
    # A GPU server that SP1's proof of the model before left running is stopped: nothing else runs while a proof does.
    echo "SP1 GPU servers left: $( (pgrep -f sp1-gpu-server || true) | wc -l | tr -d ' ')"
    pkill -f sp1-gpu-server 2> /dev/null || true
    [ -e "$weights" ] || cp "$INPUTS/$2" "$weights"
    sha256sum "$weights" "$q16" "$q512" "$DESCRIPTION" | tee "$RES/$name-files.txt"
    step "$name: R committed by tensor model-root, timed"
    root "$name" "$weights"
    step "$name: the request of 16 + 16 tokens with the card's passes, against the laptop's"
    card16 "$name" "$weights" "$q16"
    step "$name: the full request at a piece of 2^$PIECE, the card's passes, $CPUS CPUs"
    full "$name" "$weights" "$q512"
    step "$name: SP1's compressed proof of the whole request's verifier, on the card"
    sp1 "$name" "$weights"
    step "$name: SP1's verifier on this machine's CPU"
    verify "$name" "$weights"
    pass "$name"
  fi
  unset DESCRIPTION
  serve "$name" "$program" "$INPUTS/serve/$name"
}
model gemma3 gemma3-int.bin tests/requests/gemma3-16x16.txt tests/requests/gemma3-512x512.txt \
  descriptions/gemma-3-270m.txt serve-gemma3.py
model llama3 llama3-1b-int.bin tests/requests/llama3-1b-16x16.txt tests/requests/llama3-1b-512x512.txt \
  descriptions/llama-3.2-1b.txt serve-llama3.py

step "the end"
for name in gpt2-float32 gpt2-bfloat16 gemma3 llama3; do
  passed "serve-$name" || echo "SERVING $name: not served"
done
ENDED=1
finish
echo "M32 GPU DONE ($(now))"
