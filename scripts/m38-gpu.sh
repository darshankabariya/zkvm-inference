#!/usr/bin/env bash
# Milestone M38 on a rented card: the card's engine holding a request's values at their class by form
# (CARD_MEMORY=all) and with N of GPT-2's blocks in the card's memory at once (CARD_MEMORY=N), held to milestone M36's
# engine word for word, then timed. Runs on the machine, in the folder m38-bundle that scripts/m38-bundle.sh packed:
#
#   bash m38-gpu.sh [--cpus N] [--blocks N] [--foreground]
#
# Without --foreground it goes to the background; its log is m38-gpu.log, whose last line is `M38 GPU DONE` or `M38 GPU
# STOPPED: ...`. After each step it writes m38-results.tar. The machine never stops itself. --blocks is the setting N
# of the third session (2 if not given).
#
# The steps, in order; each stops the script if it fails:
#   1. the bundle's SHA-256s; the card (scripts/m5-gpu-setup.sh --decide) and NVIDIA's compiler; the CPUs; then the
#      card's samples, one a second until the end, each with the machine's clock in seconds since 1970 (UTC): the
#      card's use and memory, then each process's memory on the card (results/samples.csv);
#   2. Rust, protoc and SP1's GPU server, at the versions and SHA-256s of scripts/m5-gpu-setup.sh;
#   3. the card's check, timed (its lines CHECK): crates/tensor-card's tests under the feature cuda on GPT-2's template
#      and the synthetic models, every one against the CPU's, and the command `tensor` built beside it for this CPU:
#      tests/engine.rs (GPT-2's request of 16 + 16 tokens and the synthetic models, every way of the engine, the
#      setting N at 2 blocks and at 1, word for word; the setting N's two refusals), tests/witness.rs (every part of
#      the witness, and every block made again, value for value), tests/batching.rs, tests/classes.rs, tests/rows.rs,
#      tests/trees.rs and tests/relations.rs. If any fails, no time is taken;
#   4. the command `tensor` with the card's passes; its line of `tensor model-program` must be the bundle's (the
#      program milestone M37 recorded); `tensor card-trees`: SP1's own constants on the card against SP1's own
#      permutation, and a tree of 2^24 leaves against the CPU's;
#   5. `tensor model-root`; then GPT-2 124M's request of 16 + 16 tokens (tests/requests/gpt2-16x16.txt) at a piece of
#      2^22, three times with milestone M36's switches and three times with CARD_MEMORY=all, in turn: every proof the
#      same bytes;
#   6. three sessions (`tensor card-session`) of milestone M35's five requests of 512 + 512 tokens at a piece of 2^28:
#      M36's switches (CARD_TREES=card CARD_WITNESS=card), the same with CARD_MEMORY=all, the same with CARD_MEMORY=N.
#      The first session's tensor proofs are the reference: each tensor proof of the others must have its request's
#      SHA-256 there. Every tensor proof is verified natively and its SP1 proof by SP1's verifier, in the session. The
#      first session's files (tensor proofs, claims, SP1 proofs) are kept in results/m36, with their SHA-256s.
# The switches: CARD_TREES, CARD_WITNESS and CARD_MEMORY (crates/tensor-host/src/card.rs). Nothing of the rental is
# printed (D-014). No security claim: equal bytes mean that the card gave the same proof of these requests in each
# setting, and nothing about others.
set -euo pipefail
BUNDLE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$BUNDLE"
CPUS=15 PIECE=28 SMALL_PIECE=22 BLOCKS=2 FOREGROUND=0
ARGS=("$@")
OK=1
while [ "$#" -gt 0 ]; do
  case "$1" in
    --cpus) CPUS="${2:-}"; [ "$#" -lt 2 ] || shift ;;
    --blocks) BLOCKS="${2:-}"; [ "$#" -lt 2 ] || shift ;;
    --foreground) FOREGROUND=1 ;;
    *) OK=0 ;;
  esac
  shift
done
[ "$OK" = 1 ] || { echo "usage: bash m38-gpu.sh [--cpus N] [--blocks N] [--foreground]" >&2; exit 2; }
case "$CPUS" in *[!0-9]*|"") echo "--cpus takes a whole number" >&2; exit 2 ;; esac
case "$BLOCKS" in *[!0-9]*|""|0) echo "--blocks takes a whole number from 1" >&2; exit 2 ;; esac
if [ "$FOREGROUND" = 0 ]; then
  nohup bash "$BUNDLE/m38-gpu.sh" ${ARGS[@]+"${ARGS[@]}"} --foreground > "$BUNDLE/m38-gpu.log" 2>&1 < /dev/null &
  echo "started in the background; its log: $BUNDLE/m38-gpu.log"
  exit 0
fi

RES="$BUNDLE/results"; REPO="$BUNDLE/zkvm-inference"
mkdir -p "$RES"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
pack() {
  cp -f "$BUNDLE/m38-gpu.log" "$RES/" 2> /dev/null || true
  tar --sort=name --owner=0 --group=0 --numeric-owner -cf "$BUNDLE/m38-results.tar.part" -C "$BUNDLE" results
  mv -f "$BUNDLE/m38-results.tar.part" "$BUNDLE/m38-results.tar"
}
ENDED=0
stop() { ENDED=1; echo "M38 GPU STOPPED: $* ($(now))"; pack || true; exit 1; }
ended() {
  local code=$?
  [ "$ENDED" = 0 ] || return 0
  ENDED=1
  pack || true
  echo "M38 GPU STOPPED: a command failed (exit code $code) in the step last named above ($(now))"
}
trap ended EXIT

echo "== $(now) 1. the bundle, the card, the CPUs"
sha256sum -c SHA256SUMS > "$RES/bundle-sums.txt" 2>&1 || stop "a file of the bundle has another SHA-256"
cp code.txt programs.txt "$RES/"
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
ALLOWED="$(taskset -cp $$ | sed 's/.*: *//' | tr ',' '\n' | awk -F- 'NF == 2 { for (i = $1; i <= $2; i++) print i; next } { print $1 }')"
LIST="$(echo "$ALLOWED" | head -n "$CPUS" | paste -sd, -)"
REST="$(echo "$ALLOWED" | tail -n +"$((CPUS + 1))" | paste -sd, -)"
[ "$(echo "$LIST" | tr ',' '\n' | wc -l)" -eq "$CPUS" ] || stop "$CPUS CPUs asked for, fewer allowed"
echo "CPUS n=$CPUS list=$LIST rest=${REST:-none} nproc=$(nproc) model=\"$(sed -n 's/^model name[[:space:]]*:[[:space:]]*//p' /proc/cpuinfo | head -1)\" memory_kib=$(awk '/^MemTotal:/ { print $2 }' /proc/meminfo)" | tee "$RES/cpus.txt"
# The samples: one a second on the whole second, on the CPUs the runs do not take where there are any. A line is
# `UNIX,USE_%,MEMORY_MIB,` then `PID,PROCESS,MIB` for each process on the card, separated by `;`.
sampler() {
  local next t g a
  next="$(date +%s)"
  while :; do
    next=$((next + 1))
    t="$(date +%s.%N | cut -c1-14)"
    g="$(nvidia-smi --query-gpu=utilization.gpu,memory.used --format=csv,noheader,nounits 2> /dev/null | tr -d ' ')"
    a="$(nvidia-smi --query-compute-apps=pid,process_name,used_memory --format=csv,noheader,nounits 2> /dev/null | tr -d ' ' | paste -sd';' -)"
    echo "$t,$g,$a"
    sleep "$(awk -v n="$next" -v t="$(date +%s.%N)" 'BEGIN { d = n - t; print (d > 0 ? d : 0) }')"
  done
}
echo "# UNIX,USE_%,MEMORY_MIB,PID,PROCESS,MIB;... (one a second; the machine's clock, seconds since 1970, UTC)" > "$RES/samples.csv"
if [ -n "$REST" ]; then
  sampler >> "$RES/samples.csv" 2> /dev/null &
  SAMPLER=$!
  taskset -acp "$REST" "$SAMPLER" > /dev/null 2>&1 || true
else
  sampler >> "$RES/samples.csv" 2> /dev/null &
  SAMPLER=$!
fi
trap 'kill $SAMPLER 2> /dev/null || true; ended' EXIT
pack

echo "== $(now) 2. Rust, protoc, SP1's GPU server"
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
export LD_LIBRARY_PATH="${LD_LIBRARY_PATH:+$LD_LIBRARY_PATH:}/usr/local/cuda/lib64"
pack

cd "$REPO"
mkdir -p out/m38
[ -f out/gpt2-int.bin ] || cp "$BUNDLE/gpt2-int.bin" out/gpt2-int.bin
export CARD_ARCH="sm_$CAP"
tests() {  # name, then cargo test's arguments; the tests that must have passed are given after `--` by the caller
  local name="$1" code=0; shift
  if grep -qs "^CHECK name=$name exit=0 " "$RES/checks.txt"; then echo "the check $name passed in an earlier run of this script here"; return 0; fi
  SECONDS=0
  (cd crates/tensor-card && cargo test --release --locked --features cuda "$@") > "$RES/test-$name.txt" 2>&1 || code=$?
  grep -E '^(test |the card|NOT RUN|MAKINGS)' "$RES/test-$name.txt" | cut -c1-400 || true
  echo "CHECK name=$name exit=$code wall_s=$SECONDS passed=$(grep -cE '^test .* ok$' "$RES/test-$name.txt" || true)" | tee -a "$RES/checks.txt"
  pack
  [ "$code" = 0 ] || { grep -E 'panicked|is not the CPU|the CPU.s|differs|error' -A3 "$RES/test-$name.txt" | head -40 || true; stop "the card's check $name failed: no time is taken"; }
  grep -qE '^test .* ok$' "$RES/test-$name.txt" || stop "the card's check $name ran no test"
}
ran() {  # name, then the tests that must have passed in its output (a test that must panic: `test NAME - should panic ... ok`)
  local name="$1" t; shift
  for t in "$@"; do grep -qxE "test $t( - should panic)? \.\.\. ok" "$RES/test-$name.txt" || stop "the card's check $name did not run $t"; done
}
echo "== $(now) 3. the card's check, and the command tensor for this CPU and sm_$CAP built beside it"
for name in tensor-guest tensor-full-guest tensor-model-guest; do
  dir="crates/$name/target/elf-compilation/riscv64im-succinct-zkvm-elf/release"
  mkdir -p "$dir"
  cp "$BUNDLE/programs/$name" "$dir/$name"
done
(cd crates/tensor-host && SP1_SKIP_PROGRAM_BUILD=true RUSTFLAGS="-C target-cpu=native" \
  cargo build --release --locked --features card,cuda) > "$RES/cargo-build.txt" 2>&1 &
BUILD=$!
CHECK_FROM="$(date +%s)"
tests trees --test trees
tests rows --test rows
tests classes --test classes
tests batching --test batching -- --nocapture
tests witness --test witness -- --nocapture
ran witness every_part_is_the_cpus_on_the_synthetic_models every_part_is_the_cpus_on_gpt2_at_16_and_16
tests relations --test relations
tests engine --test engine -- --nocapture on_gpt2_at_16_and_16 on_the_synthetic_models the_setting_n
ran engine the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16 the_tables_passes_give_the_cpus_proof_on_the_synthetic_models \
  the_setting_n_refuses_the_rotated_template the_setting_n_refuses_a_witness_the_table_did_not_make
echo "CHECKED wall_s=$(($(date +%s) - CHECK_FROM)) from_unix=$CHECK_FROM to_unix=$(date +%s)" | tee -a "$RES/checks.txt"

echo "== $(now) 4. the command tensor and SP1's permutation on the card"
wait "$BUILD" || { tail -40 "$RES/cargo-build.txt"; stop "crates/tensor-host did not build"; }
TENSOR="$REPO/crates/tensor-host/target/release/tensor"
echo "BUILD sm_$CAP tensor_sha256=$(sha "$TENSOR") rustflags=\"-C target-cpu=native\"" | tee "$RES/build.txt"
"$TENSOR" model-program | tee "$RES/model-program.txt"
grep -qxF "$(grep '^RESULT model_program ' "$RES/model-program.txt" | sed -E 's/ setup_s=[0-9.]+//')" "$BUNDLE/programs.txt" ||
  stop "the whole request's program is not the bundle's"
taskset -c "$LIST" "$TENSOR" card-trees 24 24 > "$RES/card-trees.txt" 2>&1 || { tail -5 "$RES/card-trees.txt"; stop "SP1's permutation or a tree on the card is not the CPU's"; }
grep '^RESULT' "$RES/card-trees.txt"
pack

# A way's switches: m36 (M36's), all, or n (CARD_MEMORY=$BLOCKS).
switches() {
  export CARD_TREES=card CARD_WITNESS=card
  case "$1" in m36) export CARD_MEMORY=off ;; all) export CARD_MEMORY=all ;; n) export CARD_MEMORY="$BLOCKS" ;; esac
}
echo "== $(now) 5. R's commitment, then GPT-2 124M's request of 16 + 16 tokens, three times each way"
taskset -c "$LIST" "$TENSOR" model-root out/gpt2-int.bin | tee "$RES/model-root.txt"
for i in 1 2 3; do
  for way in m36 all; do
    switches $way
    code=0
    out="out/m38/small-$way-$i"
    echo "SMALL way=$way run=$i from_unix=$(date +%s.%N | cut -c1-14)" >> "$RES/small.txt"
    taskset -c "$LIST" /usr/bin/time -v "$TENSOR" card-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt "$SMALL_PIECE" \
      "$out.proof" "$out.claim" > "$RES/small-$way-$i.txt" 2>&1 || code=$?
    echo "SMALL way=$way run=$i to_unix=$(date +%s.%N | cut -c1-14) exit=$code" >> "$RES/small.txt"
    grep -E '^RESULT card_(prove|memory) ' "$RES/small-$way-$i.txt" | cut -c1-400 || true
    pack
    [ "$code" = 0 ] || { tail -20 "$RES/small-$way-$i.txt"; stop "the request of 16 + 16 tokens was not proved ($way, run $i, exit code $code)"; }
    grep -q '^RESULT card_witness_by .*made_by=table refused=no' "$RES/small-$way-$i.txt" || stop "the witness is not the card's ($way, run $i)"
    echo "SMALLPROOF way=$way run=$i sha256=$(sha "$out.proof")" | tee -a "$RES/small.txt"
  done
done
[ "$(grep '^SMALLPROOF ' "$RES/small.txt" | sed 's/.*sha256=//' | sort -u | wc -l)" = 1 ] || stop "the six proofs of the request of 16 + 16 tokens are not the same bytes"

echo "== $(now) 6. three sessions of five requests: M36's switches, CARD_MEMORY=all, CARD_MEMORY=$BLOCKS"
for way in m36 all n; do
  switches $way
  mkdir -p "out/m38/$way" "$RES/$way"
  code=0
  echo "SESSION way=$way card_memory=$CARD_MEMORY from_unix=$(date +%s.%N | cut -c1-14)" >> "$RES/sessions.txt"
  CUDA_VISIBLE_DEVICES=0 taskset -c "$LIST" /usr/bin/time -v "$TENSOR" card-session out/gpt2-int.bin "$PIECE" "out/m38/$way" cuda \
    "$BUNDLE"/requests/request-{0,1,2,3,4}.txt > "$RES/session-$way.txt" 2>&1 || code=$?
  echo "SESSION way=$way card_memory=$CARD_MEMORY to_unix=$(date +%s.%N | cut -c1-14) exit=$code" >> "$RES/sessions.txt"
  grep -E '^RESULT card_(session|session_setup|session_request|witness_by|memory) ' "$RES/session-$way.txt" | cut -c1-400 || true
  cp -f "out/m38/$way"/*.sp1 "out/m38/$way"/*.claim "$RES/$way/" 2> /dev/null || true
  [ "$way" != m36 ] || cp -f "out/m38/$way"/*.proof "$RES/$way/" 2> /dev/null || true
  pack
  [ "$code" = 0 ] || { tail -20 "$RES/session-$way.txt"; stop "the session $way failed (exit code $code)"; }
  [ "$(grep -c '^RESULT card_witness_by .*made_by=table refused=no' "$RES/session-$way.txt")" = 5 ] || stop "a witness of the session $way is not the card's"
  [ "$(grep -c "^RESULT card_memory .*setting=$CARD_MEMORY " "$RES/session-$way.txt")" = 5 ] || stop "the session $way did not hold the setting $CARD_MEMORY"
  for k in 0 1 2 3 4; do
    got="$(sha "out/m38/$way/$k.proof")"
    if [ "$way" = m36 ]; then
      echo "PROOF way=$way request=$k sha256=$got sp1_sha256=$(sha "out/m38/$way/$k.sp1") claim_sha256=$(sha "out/m38/$way/$k.claim")" | tee -a "$RES/proofs.txt"
    else
      want="$(awk -v k="$k" '$1 == "PROOF" && $2 == "way=m36" && $3 == "request=" k { sub("sha256=", "", $4); print $4 }' "$RES/proofs.txt")"
      echo "PROOF way=$way request=$k sha256=$got reference=$want same=$([ "$got" = "$want" ] && echo yes || echo no)" | tee -a "$RES/proofs.txt"
      [ "$got" = "$want" ] || stop "request $k's tensor proof of the session $way is not the first session's"
    fi
  done
  pack
done
pack
ENDED=1
echo "M38 GPU DONE ($(now))"
pack
