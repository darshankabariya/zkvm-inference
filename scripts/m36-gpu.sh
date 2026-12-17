#!/usr/bin/env bash
# Milestone M36 on a rented card: SP1's Poseidon2 trees and GPT-2's witness made by the card (crates/tensor-card,
# trees and witness), held to the CPU's, then timed. Runs on the machine, in the folder m36-bundle that
# scripts/m36-bundle.sh packed:
#
#   bash m36-gpu.sh check [--cpus N] [--foreground]      the checks, then one full request with both switches on and off
#   bash m36-gpu.sh session [--cpus N] [--foreground]    the short checks, then a session of five requests with both
#                                                        switches on, and the same session with both off
#
# Without --foreground it goes to the background; its log is m36-gpu.log, whose last line is `M36 GPU DONE` or `M36 GPU
# STOPPED: ...`. After each step it writes m36-results.tar. The machine never stops itself.
#
# The steps, in order; each stops the script if it fails:
#   1. the bundle's SHA-256s; the card (scripts/m5-gpu-setup.sh --decide) and NVIDIA's compiler; the CPUs;
#   2. Rust, protoc and, for `session`, SP1's GPU server, at the versions and SHA-256s of scripts/m5-gpu-setup.sh;
#   3. `check`: cuda/card.cu through nvcc, for both cards' architectures;
#   4. the card's checks (crates/tensor-card's tests under the feature cuda): its permutation and trees against the
#      prover's, every part of the witness against the CPU's value for value, whole proofs against the CPU's word for
#      word. `check` runs every test, and the witness of 512 + 512 tokens (the whole proofs took more than 25 minutes on
#      one L40S, most of it in calls of a few leaves); `session` runs the trees' and the witness's, and step 6 holds the
#      five whole proofs;
#   5. the command `tensor` with the card's passes, built for this CPU; the line of `tensor model-program` must be the
#      bundle's; `tensor card-trees`: SP1's own constants on the card against SP1's own permutation, state for state, and
#      a tree of 2^24 leaves against the CPU's, both timed;
#   6. `check`: request 0 proved with both switches on, then off. `session`: `tensor model-root`, then `tensor
#      card-session` with the five requests, both switches on, then off. Each tensor proof must have the SHA-256 that
#      expected.txt names for its request (milestone M35's proofs, research/runs/M35-h200.md).
#   7. `session`: GPT-2 124M served in 32-bit floats by the benchmark's ladder, as milestone M34 served it
#      (scripts/m34-gpu.sh, its pins; scripts/serve-ladder.py). A failure here is printed and left.
# The switches: CARD_TREES and CARD_WITNESS (crates/tensor-host/src/card.rs). Nothing of the rental is printed (D-014).
# No security claim: equal bytes mean that the card gave the CPU's proof of these requests, and nothing about others.
set -euo pipefail
BUNDLE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$BUNDLE"
MODE="${1:-}"; [ "$#" -gt 0 ] && shift
CPUS=15 PIECE=28 FOREGROUND=0
ARGS=("$MODE" "$@")
while [ "$#" -gt 0 ]; do
  case "$1" in
    --cpus) CPUS="${2:-}"; shift ;;
    --foreground) FOREGROUND=1 ;;
    *) MODE="" ;;
  esac
  shift
done
case "$MODE" in check|session) ;; *) echo "usage: bash m36-gpu.sh check|session [--cpus N] [--foreground]" >&2; exit 2 ;; esac
case "$CPUS" in *[!0-9]*|"") echo "--cpus takes a whole number" >&2; exit 2 ;; esac
if [ "$FOREGROUND" = 0 ]; then
  nohup bash "$BUNDLE/m36-gpu.sh" "${ARGS[@]}" --foreground > "$BUNDLE/m36-gpu.log" 2>&1 < /dev/null &
  echo "started in the background; its log: $BUNDLE/m36-gpu.log"
  exit 0
fi

RES="$BUNDLE/results"; REPO="$BUNDLE/zkvm-inference"
mkdir -p "$RES"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
pack() {
  cp -f "$BUNDLE/m36-gpu.log" "$RES/" 2> /dev/null || true
  tar --sort=name --owner=0 --group=0 --numeric-owner -cf "$BUNDLE/m36-results.tar.part" -C "$BUNDLE" results
  mv -f "$BUNDLE/m36-results.tar.part" "$BUNDLE/m36-results.tar"
}
ENDED=0
stop() { ENDED=1; echo "M36 GPU STOPPED: $* ($(now))"; pack || true; exit 1; }
ended() {
  local code=$?
  [ "$ENDED" = 0 ] || return 0
  ENDED=1
  pack || true
  echo "M36 GPU STOPPED: a command failed (exit code $code) in the step last named above ($(now))"
}
trap ended EXIT

echo "== $(now) 1. the bundle, the card, the CPUs ($MODE)"
sha256sum -c SHA256SUMS > "$RES/bundle-sums.txt" 2>&1 || stop "a file of the bundle has another SHA-256"
cp code.txt programs.txt expected.txt "$RES/"
cat code.txt
[ -d "$REPO" ] || tar -xf repo.tar
nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader > "$RES/query.txt"
nvidia-smi > "$BUNDLE/smi-box.txt"
(cd "$REPO" && bash scripts/m5-gpu-setup.sh --decide "$RES/query.txt" "$BUNDLE/smi-box.txt") | tee "$RES/decide.txt" || stop "this card is refused"
[ "$(wc -l < "$RES/query.txt")" -eq 1 ] || stop "more than one card"
CAP="$(nvidia-smi --query-gpu=compute_cap --format=csv,noheader | tr -d ' .')"
case "$CAP" in 89|90) ;; *) stop "compute capability '$CAP'" ;; esac
export PATH="$HOME/.cargo/bin:$HOME/.sp1/bin:$PATH:/usr/local/cuda/bin"
command -v nvcc > /dev/null || stop "no nvcc"
nvcc --version | tail -2 | tee "$RES/nvcc.txt"
LIST="$(taskset -cp $$ | sed 's/.*: *//' | tr ',' '\n' | awk -F- 'NF == 2 { for (i = $1; i <= $2; i++) print i; next } { print $1 }' | head -n "$CPUS" | paste -sd, -)"
[ "$(echo "$LIST" | tr ',' '\n' | wc -l)" -eq "$CPUS" ] || stop "$CPUS CPUs asked for, fewer allowed"
echo "CPUS n=$CPUS list=$LIST nproc=$(nproc) model=\"$(sed -n 's/^model name[[:space:]]*:[[:space:]]*//p' /proc/cpuinfo | head -1)\" memory_kib=$(awk '/^MemTotal:/ { print $2 }' /proc/meminfo)" | tee "$RES/cpus.txt"
nvidia-smi --query-gpu=timestamp,utilization.gpu,memory.used --format=csv,noheader,nounits -l 1 > "$RES/gpu-samples.csv" 2> /dev/null &
SAMPLER=$!
trap 'kill $SAMPLER 2> /dev/null || true; ended' EXIT
pack

echo "== $(now) 2. Rust, protoc$([ "$MODE" = session ] && echo ", SP1's GPU server")"
# The versions and the SHA-256s are those of scripts/m5-gpu-setup.sh, read from it.
eval "$(grep -E '^(RUST_VERSION|RUSTUP_VERSION|RUSTUP_SHA256|SERVER_RELEASE|SERVER_URL|SERVER_SHA256|CUDART_URL|CUDART_SHA256)=' "$REPO/scripts/m5-gpu-setup.sh")"
fetch() {  # url, sha256, destination
  curl -fsSL --retry 3 -o "$3" "$1"
  [ "$(sha "$3")" = "$2" ] || stop "another SHA-256 than recorded: $1"
}
export DEBIAN_FRONTEND=noninteractive
{ apt-get update -q && apt-get install -y -q --no-install-recommends build-essential ca-certificates curl procps python3 time unzip; } \
  > "$RES/apt.txt" 2>&1 || stop "apt-get failed"
if ! command -v rustup > /dev/null; then
  fetch "https://static.rust-lang.org/rustup/archive/$RUSTUP_VERSION/x86_64-unknown-linux-gnu/rustup-init" "$RUSTUP_SHA256" "$BUNDLE/rustup-init"
  chmod +x "$BUNDLE/rustup-init"
  "$BUNDLE/rustup-init" -y --no-modify-path --profile minimal --default-toolchain "$RUST_VERSION" > "$RES/rustup.txt" 2>&1
fi
export RUSTUP_TOOLCHAIN="$RUST_VERSION"
rustc --version
(cd "$REPO" && bash scripts/install-protoc.sh)
export PROTOC="$REPO/.tools/protoc-29.4/bin/protoc"
if [ "$MODE" = session ]; then
  mkdir -p "$HOME/.sp1/bin" "$BUNDLE/cudart"
  if [ ! -x "$HOME/.sp1/bin/sp1-gpu-server" ]; then
    fetch "$SERVER_URL" "$SERVER_SHA256" "$BUNDLE/server.tar.gz"
    tar -xzf "$BUNDLE/server.tar.gz" -C "$HOME/.sp1/bin" sp1-gpu-server
    chmod +x "$HOME/.sp1/bin/sp1-gpu-server"
  fi
  if ! ldconfig -p | grep -q 'libcudart\.so\.12 '; then
    fetch "$CUDART_URL" "$CUDART_SHA256" "$BUNDLE/cudart.whl"
    unzip -q -o -j "$BUNDLE/cudart.whl" 'nvidia/cuda_runtime/lib/libcudart.so.12' -d "$BUNDLE/cudart"
    export LD_LIBRARY_PATH="$BUNDLE/cudart${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
  fi
  V="$(CUDA_VISIBLE_DEVICES=0 "$HOME/.sp1/bin/sp1-gpu-server" --version)"
  echo "sp1-gpu-server $V"
  [ "$V" = "$SERVER_RELEASE" ] || stop "SP1's GPU server is not release $SERVER_RELEASE"
fi
export LD_LIBRARY_PATH="${LD_LIBRARY_PATH:+$LD_LIBRARY_PATH:}/usr/local/cuda/lib64"

echo "== $(now) 3. cuda/card.cu through nvcc"
[ "$MODE" = check ] || echo "left to the builds of steps 4 and 5"
for arch in $([ "$MODE" = check ] && echo 89 90); do
  if grep -qs "sm_$arch built in" "$RES/nvcc.built"; then echo "cuda/card.cu built for sm_$arch in an earlier run of this script here"; continue; fi
  SECONDS=0
  nvcc -std=c++17 -O3 "-arch=sm_$arch" -c -o "$BUNDLE/card-early.o" -I"$REPO/crates/tensor-card/include" \
    -I"$REPO/crates/tensor-gpu/include" "$REPO/crates/tensor-card/cuda/card.cu" > "$RES/nvcc-$arch.txt" 2>&1 ||
    { tail -60 "$RES/nvcc-$arch.txt"; stop "nvcc did not build cuda/card.cu for sm_$arch"; }
  echo "NVCC card.cu sm_$arch built in ${SECONDS} s" | tee -a "$RES/nvcc.built"
done
pack

cd "$REPO"
mkdir -p out/m36
[ -f out/gpt2-int.bin ] || cp "$BUNDLE/gpt2-int.bin" out/gpt2-int.bin
export CARD_ARCH="sm_$CAP"
tests() {  # name, then cargo test's arguments
  local name="$1" code=0; shift
  if grep -qs "^CHECK name=$name exit=0 " "$RES/checks.txt"; then echo "the check $name passed in an earlier run of this script here"; return 0; fi
  SECONDS=0
  (cd crates/tensor-card && cargo test --release --locked --features cuda "$@") > "$RES/test-$name.txt" 2>&1 || code=$?
  grep -E '^(test |the card|NOT RUN)' "$RES/test-$name.txt" || true
  echo "CHECK name=$name exit=$code wall_s=$SECONDS passed=$(grep -cE '^test .* ok$' "$RES/test-$name.txt" || true)" | tee -a "$RES/checks.txt"
  pack
  [ "$code" = 0 ] || { grep -E 'panicked|is not the CPU|the CPU.s|error' -A3 "$RES/test-$name.txt" | head -40 || true; stop "the card's check $name failed: no time is taken"; }
  grep -qE '^test .* ok$' "$RES/test-$name.txt" || stop "the card's check $name ran no test"
}
echo "== $(now) the command tensor, for this CPU and sm_$CAP: built beside the checks"
for name in tensor-guest tensor-full-guest tensor-model-guest; do
  dir="crates/$name/target/elf-compilation/riscv64im-succinct-zkvm-elf/release"
  mkdir -p "$dir"
  cp "$BUNDLE/programs/$name" "$dir/$name"
done
(cd crates/tensor-host && SP1_SKIP_PROGRAM_BUILD=true RUSTFLAGS="-C target-cpu=native" \
  cargo build --release --locked --features card,cuda) > "$RES/cargo-build.txt" 2>&1 &
BUILD=$!
echo "== $(now) 4. the card's checks"
tests trees --test trees
tests witness --test witness -- --nocapture
if [ "$MODE" = check ]; then
  tests witness-512 --test witness -- --ignored --nocapture
  tests relations --test relations
  tests engine --test engine
fi

echo "== $(now) 5. the command tensor and SP1's permutation on the card"
wait "$BUILD" || { tail -40 "$RES/cargo-build.txt"; stop "crates/tensor-host did not build"; }
TENSOR="$REPO/crates/tensor-host/target/release/tensor"
echo "BUILD sm_$CAP tensor_sha256=$(sha "$TENSOR") rustflags=\"-C target-cpu=native\"" | tee "$RES/build.txt"
"$TENSOR" model-program | tee "$RES/model-program.txt"
grep -qxF "$(grep '^RESULT model_program ' "$RES/model-program.txt" | sed -E 's/ setup_s=[0-9.]+//')" "$BUNDLE/programs.txt" ||
  stop "the whole request's program is not the bundle's"
taskset -c "$LIST" "$TENSOR" card-trees 24 24 > "$RES/card-trees.txt" 2>&1 || { tail -5 "$RES/card-trees.txt"; stop "SP1's permutation or a tree on the card is not the CPU's"; }
grep '^RESULT' "$RES/card-trees.txt"
pack

held() {  # request's number, proof
  local want got
  want="$(awk -v k="$1" '$1 == "proof" && $2 == k { print $3 }' "$BUNDLE/expected.txt")"
  got="$(sha "$2")"
  echo "PROOF request=$1 sha256=$got expected=$want same=$([ "$got" = "$want" ] && echo yes || echo no)" | tee -a "$RES/proofs.txt"
  [ "$got" = "$want" ] || stop "request $1's tensor proof is not milestone M35's"
}
serving() {  # milestone M34's: the files at its revision, vLLM 0.32.0's image by its digest, scripts/serve-ladder.py
  local rev image files="$BUNDLE/gpt2-files" compat=() f code=0
  rev="$(sed -n 's/^GPT2_REVISION=//p' scripts/m34-gpu.sh)"; image="$(sed -n 's/^IMAGE=//p' scripts/m34-gpu.sh)"
  [ -n "$rev" ] && [ -n "$image" ] && command -v docker > /dev/null || return 1
  pkill -x sp1-gpu-server 2> /dev/null || true
  mkdir -p "$files"
  for f in config.json generation_config.json model.safetensors tokenizer.json tokenizer_config.json vocab.json merges.txt; do
    curl -fsSL --retry 3 -o "$files/$f" "https://huggingface.co/openai-community/gpt2/resolve/$rev/$f" || return 1
  done
  [ "$(cut -d, -f3 "$RES/query.txt" | tr -d ' ' | cut -d. -f1)" -ge 580 ] || compat=(-e VLLM_ENABLE_CUDA_COMPATIBILITY=1)
  {
    echo "SERVE name=gpt2-float32 card_before=\"$(nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader)\" compat=${#compat[@]}"
    sha256sum "$files"/* scripts/serve-ladder.py
    docker pull -q "$image" && docker image inspect "$image" --format '{{range .Config.Env}}{{println .}}{{end}}' | grep -E '^VLLM_BUILD_COMMIT='
  } > "$RES/serve.txt" 2>&1 || return 1
  timeout 900 python3 -I scripts/serve-ladder.py --model-dir /models --dtype float32 --log "$RES/engine.log" \
    --stop "docker stop -t 60 m36-vllm" -- docker run --rm --name m36-vllm --gpus all --ipc=host --network host \
    ${compat[@]+"${compat[@]}"} -v "$files:/models:ro" "$image" /models > "$RES/serve-ladder.log" 2>&1 || code=$?
  docker rm -f m36-vllm > /dev/null 2>&1 || true
  grep -E '^(PROMPTS|ENGINE|SPAN|LADDER)' "$RES/serve-ladder.log" | cut -c1-600 | tee -a "$RES/serve.txt"
  return "$code"
}
switches() { if [ "$1" = on ]; then export CARD_TREES=card CARD_WITNESS=card; else export CARD_TREES=cpu CARD_WITNESS=cpu; fi; }
if [ "$MODE" = check ]; then
  echo "== $(now) 6. request 0, both switches on, then off"
  for way in on off; do
    switches $way
    code=0
    taskset -c "$LIST" /usr/bin/time -v "$TENSOR" card-prove out/gpt2-int.bin "$BUNDLE/requests/request-0.txt" "$PIECE" \
      "out/m36/$way.proof" "out/m36/$way.claim" > "$RES/prove-$way.txt" 2>&1 || code=$?
    grep -E '^RESULT card_(prove|claim|trees|witness_by)|Maximum resident' "$RES/prove-$way.txt" | cut -c1-420 || true
    pack
    [ "$code" = 0 ] || { tail -20 "$RES/prove-$way.txt"; stop "request 0 was not proved with the switches $way (exit code $code)"; }
    [ "$way" = off ] || grep -q '^RESULT card_witness_by .*made_by=table refused=no' "$RES/prove-$way.txt" || stop "the witness is not the card's"
    held 0 "out/m36/$way.proof"
  done
else
  echo "== $(now) 6. a session of five requests, both switches on, then off"
  taskset -c "$LIST" "$TENSOR" model-root out/gpt2-int.bin | tee "$RES/model-root.txt"
  for way in on off; do
    switches $way
    mkdir -p "out/m36/$way"
    code=0
    CUDA_VISIBLE_DEVICES=0 taskset -c "$LIST" /usr/bin/time -v "$TENSOR" card-session out/gpt2-int.bin "$PIECE" "out/m36/$way" cuda \
      "$BUNDLE"/requests/request-{0,1,2,3,4}.txt > "$RES/session-$way.txt" 2>&1 || code=$?
    grep -E '^RESULT card_(session|session_setup|session_request|witness_by) ' "$RES/session-$way.txt" | cut -c1-260 || true
    mkdir -p "$RES/$way"
    cp -f "out/m36/$way"/*.sp1 "out/m36/$way"/*.claim "$RES/$way/" 2> /dev/null || true
    pack
    [ "$code" = 0 ] || { tail -20 "$RES/session-$way.txt"; stop "the session with the switches $way failed (exit code $code)"; }
    [ "$way" = off ] || [ "$(grep -c '^RESULT card_witness_by .*made_by=table refused=no' "$RES/session-$way.txt")" = 5 ] || stop "a witness is not the card's"
    for k in 0 1 2 3 4; do held $k "out/m36/$way/$k.proof"; done
  done
  echo "== $(now) 7. GPT-2 124M served on this machine in 32-bit floats, as milestone M34 served it"
  serving || echo "SERVING ended before the ladder's top (results/serve.txt; vLLM 0.32.0 takes at most 1,024 prompts a request)"
fi
pack
ENDED=1
echo "M36 GPU DONE ($(now))"
pack
