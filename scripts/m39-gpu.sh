#!/usr/bin/env bash
# Milestone M39 on a rented card: the witness of Llama 3's form made by the card (CARD_WITNESS=card), its products by
# the card's int8 products (cuBLAS), held to the CPUs' witness cell for cell and to the CPUs' proof word for word, then
# timed, on Llama 3.2 1B. Llama 3.2 1B is Meta's model, released under Meta's Llama 3.2 Community License Agreement;
# whoever runs scripts/m30-setup.sh is bound by it. Its integer weights file is the laptop's (scripts/m30-setup.sh made
# it), in the bundle: nothing is downloaded from Hugging Face on the machine, and no token goes there. Runs on the
# machine, in the folder m39-bundle that scripts/m39-bundle.sh packed:
#
#   bash m39-gpu.sh [--cpus N] [--blocks N] [--foreground]
#
# Without --foreground it goes to the background; its log is m39-gpu.log, whose last line is `M39 GPU DONE` or `M39 GPU
# STOPPED: ...`. After each step it writes m39-results.tar. The machine never stops itself. --blocks is the setting N
# of steps 5 and 6 (2 if not given).
#
# The steps, in order; each stops the script if it fails:
#   1. the bundle's SHA-256s; the card (scripts/m5-gpu-setup.sh --decide), NVIDIA's compiler and cuBLAS; the disk's
#      free space (140 GiB at least, for step 3's mapped files); the CPUs; then the card's samples, one a second until
#      the end (results/samples.csv), as milestone M38's run takes them;
#   2. Rust, protoc and SP1's GPU server, at the versions and SHA-256s of scripts/m5-gpu-setup.sh;
#   3. the card's check, timed (its lines CHECK): crates/tensor-card's tests under the feature cuda, every one against
#      the CPU's, and the command `tensor` built beside it for this CPU: tests/gemm.rs (the int8 products by cuBLAS
#      against plain integer products, on every product shape of Llama 3.2 1B and Llama 3.1 8B, the operands at their
#      extremes); tests/witness.rs (every part of the witness of the synthetic models of GPT-2's template and of Llama
#      3's form, of GPT-2 124M's and of Llama 3.2 1B's requests of 16 + 16 tokens, and every block made again, value
#      for value; the refusals); tests/engine.rs (the synthetic models of Llama 3's form in every way of the engine,
#      the setting N at 2 blocks and at 1, word for word with the CPU prover's proof; the setting N's three refusals;
#      then Llama 3.2 1B's request of 16 + 16 tokens, `--ignored`, four ways, and the engine's own count of its
#      buffers on it, three ways, its lines BUFS_PEAK); then Llama 3.2 1B's request of 512 + 512 tokens,
#      every part of the card's witness against the CPUs', value for value (tests/witness.rs, `--ignored`). If any
#      fails, no time is taken;
#   4. the command `tensor` with the card's passes; its line of `tensor model-program` must be the bundle's (the
#      program milestone M37 recorded); `tensor card-trees`: SP1's own constants on the card against SP1's own
#      permutation, and a tree of 2^24 leaves against the CPU's;
#   5. with Llama 3.2 1B's description: `tensor model-root`; then its request of 16 + 16 tokens
#      (tests/requests/llama3-1b-16x16.txt) at a piece of 2^22, four ways, the trees on the card in each
#      (CARD_TREES=card): the CPUs' witness, the card's, the card's with CARD_MEMORY=all and with CARD_MEMORY=N: every
#      proof the same bytes;
#   6. its request of 512 + 512 tokens (tests/requests/llama3-1b-512x512.txt) at a piece of 2^28, three ways: the
#      CPUs' witness, the card's, the card's with CARD_MEMORY=N: the same bytes; each way's time of the witness (its
#      line WITNESS, from `card_prove`'s witness_s);
#   7. a session (`tensor card-session`) of that request with the card's witness and CARD_MEMORY=all: its tensor proof
#      the same bytes as step 6's, verified natively, and its SP1 proof made and checked in the session.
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
[ "$OK" = 1 ] || { echo "usage: bash m39-gpu.sh [--cpus N] [--blocks N] [--foreground]" >&2; exit 2; }
case "$CPUS" in *[!0-9]*|"") echo "--cpus takes a whole number" >&2; exit 2 ;; esac
case "$BLOCKS" in *[!0-9]*|""|0) echo "--blocks takes a whole number from 1" >&2; exit 2 ;; esac
if [ "$FOREGROUND" = 0 ]; then
  nohup bash "$BUNDLE/m39-gpu.sh" ${ARGS[@]+"${ARGS[@]}"} --foreground > "$BUNDLE/m39-gpu.log" 2>&1 < /dev/null &
  echo "started in the background; its log: $BUNDLE/m39-gpu.log"
  exit 0
fi

RES="$BUNDLE/results"; REPO="$BUNDLE/zkvm-inference"
mkdir -p "$RES"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
pack() {
  cp -f "$BUNDLE/m39-gpu.log" "$RES/" 2> /dev/null || true
  tar --sort=name --owner=0 --group=0 --numeric-owner -cf "$BUNDLE/m39-results.tar.part" -C "$BUNDLE" results
  mv -f "$BUNDLE/m39-results.tar.part" "$BUNDLE/m39-results.tar"
}
ENDED=0
stop() { ENDED=1; echo "M39 GPU STOPPED: $* ($(now))"; pack || true; exit 1; }
ended() {
  local code=$?
  [ "$ENDED" = 0 ] || return 0
  ENDED=1
  pack || true
  echo "M39 GPU STOPPED: a command failed (exit code $code) in the step last named above ($(now))"
}
trap ended EXIT

echo "== $(now) 1. the bundle, the card, cuBLAS, the CPUs"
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
# The card's int8 products are cuBLAS's (crates/tensor-card/build.rs links it from CUDA_HOME, /usr/local/cuda).
ls /usr/local/cuda/lib64/libcublas.so* /usr/local/cuda/include/cublas_v2.h > "$RES/cublas.txt" 2>&1 || stop "no cuBLAS in /usr/local/cuda"
cat "$RES/cublas.txt"
# Llama 3.2 1B's request of 512 + 512 tokens holds the CPUs' witness in mapped files under out/ in step 3: 106 GiB
# (research/runs/M30-llama3.md, derived), with the build, the weights and the proofs beside them.
FREE="$(df -BG --output=avail "$BUNDLE" | tail -1 | tr -dc '0-9')"
echo "DISK free_GiB=$FREE needed_GiB=140" | tee "$RES/disk.txt"
[ "$FREE" -ge 140 ] || stop "$FREE GiB free on the disk, 140 needed for the CPUs' witness of the full request in mapped files"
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
sampler >> "$RES/samples.csv" 2> /dev/null &
SAMPLER=$!
[ -z "$REST" ] || taskset -acp "$REST" "$SAMPLER" > /dev/null 2>&1 || true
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
mkdir -p out/m39
for f in gpt2-int.bin llama3-1b-int.bin; do [ -f "out/$f" ] || cp "$BUNDLE/$f" "out/$f"; done
export CARD_ARCH="sm_$CAP"
tests() {  # name, then cargo test's arguments; the tests that must have passed are given after by the caller (ran)
  local name="$1" code=0; shift
  if grep -qs "^CHECK name=$name exit=0 " "$RES/checks.txt"; then echo "the check $name passed in an earlier run of this script here"; return 0; fi
  SECONDS=0
  (cd crates/tensor-card && cargo test --release --locked --features cuda "$@") > "$RES/test-$name.txt" 2>&1 || code=$?
  grep -E '^(test |the card|the host|skipped|MAKINGS)' "$RES/test-$name.txt" | cut -c1-400 || true
  echo "CHECK name=$name exit=$code wall_s=$SECONDS passed=$(grep -cE '^test .* ok$' "$RES/test-$name.txt" || true)" | tee -a "$RES/checks.txt"
  pack
  [ "$code" = 0 ] || { grep -E 'panicked|is not the CPU|the CPU.s|differs|error' -A3 "$RES/test-$name.txt" | head -40 || true; stop "the card's check $name failed: no time is taken"; }
  grep -qE '^test .* ok$' "$RES/test-$name.txt" || stop "the card's check $name ran no test"
  ! grep -q '^skipped: ' "$RES/test-$name.txt" || stop "the card's check $name skipped a test: $(grep -m1 '^skipped: ' "$RES/test-$name.txt")"
}
ran() {  # name, then the tests that must have passed in its output (a test that must panic: `test NAME - should panic ... ok`)
  local name="$1" t; shift
  for t in "$@"; do grep -qxE "test $t( - should panic)? \.\.\. ok" "$RES/test-$name.txt" || stop "the card's check $name did not run $t"; done
}
seen() {  # name, then the starts of lines its tests print that must be in its output (each request's witness compared by form and not)
  local name="$1" l; shift
  for l in "$@"; do grep -qF "$l" "$RES/test-$name.txt" || stop "the card's check $name did not print '$l'"; done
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
tests gemm --test gemm
ran gemm the_pieces_products_are_the_plain_products_on_every_shape_of_llama3_1b_and_8b \
  the_pieces_products_are_the_plain_products_with_more_columns_than_a_card_takes_at_once a_value_its_pieces_do_not_hold_is_refused
tests witness --test witness -- --nocapture
ran witness every_part_is_the_cpus_on_the_synthetic_llama3_models every_part_is_the_cpus_on_llama3_1b_at_16_and_16 \
  a_wrong_reply_of_llama3_is_the_cpus_to_refuse gemma3s_witness_stays_the_cpus every_part_is_the_cpus_on_the_synthetic_models \
  every_part_is_the_cpus_on_gpt2_at_16_and_16
seen witness "the card's table: 16 + 16 tokens, by form false, " "the card's table: 16 + 16 tokens, by form true, "
tests engine --test engine -- --nocapture llama3 the_setting_n
ran engine the_tables_passes_give_the_cpus_proof_on_the_synthetic_llama3_models the_setting_n_refuses_the_rotated_template \
  the_setting_n_refuses_a_witness_the_table_did_not_make the_setting_n_refuses_a_witness_of_llama3_the_table_did_not_make
tests engine-1b --test engine -- --ignored --nocapture on_llama3_1b_at_16_and_16
ran engine-1b the_tables_passes_give_the_cpus_proof_on_llama3_1b_at_16_and_16 the_memory_of_m39_on_llama3_1b_at_16_and_16
tests witness-512 --test witness -- --ignored --nocapture on_llama3_1b_at_512_and_512
ran witness-512 every_part_is_the_cpus_on_llama3_1b_at_512_and_512
seen witness-512 "the card's table: 512 + 512 tokens, by form false, " "the card's table: 512 + 512 tokens, by form true, "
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

# A way's switches: cpu (the CPUs' witness), card (the card's), all (the card's, CARD_MEMORY=all) or n
# (the card's, CARD_MEMORY=$BLOCKS); the trees on the card in each.
switches() {
  export CARD_TREES=card
  case "$1" in
    cpu) export CARD_WITNESS=cpu CARD_MEMORY=off ;;
    card) export CARD_WITNESS=card CARD_MEMORY=off ;;
    all) export CARD_WITNESS=card CARD_MEMORY=all ;;
    n) export CARD_WITNESS=card CARD_MEMORY="$BLOCKS" ;;
  esac
}
# The witness's maker a way must have: the CPUs' for cpu, the card's for the others.
maker() { [ "$1" = cpu ] && echo cpu || echo table; }
export DESCRIPTION="$REPO/descriptions/llama-3.2-1b.txt"
WEIGHTS=out/llama3-1b-int.bin
sha256sum "$WEIGHTS" tests/requests/llama3-1b-16x16.txt tests/requests/llama3-1b-512x512.txt "$DESCRIPTION" | tee "$RES/files.txt"
# One request one way: name (small or full), way, piece, request file.
prove() {
  local size="$1" way="$2" piece="$3" request="$4" code=0 out
  switches "$way"
  out="out/m39/$size-$way"
  echo "PROVE size=$size way=$way card_memory=$CARD_MEMORY from_unix=$(date +%s.%N | cut -c1-14)" >> "$RES/proofs.txt"
  taskset -c "$LIST" /usr/bin/time -v "$TENSOR" card-prove "$WEIGHTS" "$request" "$piece" "$out.proof" "$out.claim" \
    > "$RES/$size-$way.txt" 2>&1 || code=$?
  echo "PROVE size=$size way=$way to_unix=$(date +%s.%N | cut -c1-14) exit=$code" >> "$RES/proofs.txt"
  grep -E '^RESULT card_(prove|memory|witness_by|claim) ' "$RES/$size-$way.txt" | cut -c1-400 || true
  pack
  [ "$code" = 0 ] || { tail -20 "$RES/$size-$way.txt"; stop "the request $size was not proved ($way, exit code $code)"; }
  grep -q "^RESULT card_witness_by .*made_by=$(maker "$way") refused=no" "$RES/$size-$way.txt" || stop "the witness of $size ($way) is not the $(maker "$way")'s"
  grep -q "^RESULT card_memory .*setting=$CARD_MEMORY " "$RES/$size-$way.txt" || stop "the request $size ($way) did not hold the setting $CARD_MEMORY"
  echo "WITNESS size=$size way=$way witness_s=$(sed -n 's/^RESULT card_prove .* witness_s=\([0-9.]*\) .*/\1/p' "$RES/$size-$way.txt") request_s=$(sed -n 's/^RESULT card_prove .* request_s=\([0-9.]*\) .*/\1/p' "$RES/$size-$way.txt")" | tee -a "$RES/proofs.txt"
  echo "PROOF size=$size way=$way sha256=$(sha "$out.proof") claim_sha256=$(sha "$out.claim")" | tee -a "$RES/proofs.txt"
}
same() {  # size: every proof of that size the same bytes
  [ "$(grep "^PROOF size=$1 " "$RES/proofs.txt" | sed 's/.* sha256=\([0-9a-f]*\) .*/\1/' | sort -u | wc -l | tr -d ' ')" = 1 ] || stop "the proofs of the request $1 are not the same bytes"
  echo "SAME size=$1 ways=$(grep -c "^PROOF size=$1 " "$RES/proofs.txt") sha256=$(grep -m1 "^PROOF size=$1 " "$RES/proofs.txt" | sed 's/.* sha256=\([0-9a-f]*\) .*/\1/')" | tee -a "$RES/proofs.txt"
}

echo "== $(now) 5. R's commitment, then Llama 3.2 1B's request of 16 + 16 tokens four ways"
taskset -c "$LIST" "$TENSOR" model-root "$WEIGHTS" | tee "$RES/model-root.txt"
for way in cpu card all n; do prove small "$way" "$SMALL_PIECE" tests/requests/llama3-1b-16x16.txt; done
same small

echo "== $(now) 6. Llama 3.2 1B's request of 512 + 512 tokens three ways"
for way in cpu card n; do prove full "$way" "$PIECE" tests/requests/llama3-1b-512x512.txt; done
same full

echo "== $(now) 7. a session of that request with the card's witness and CARD_MEMORY=all"
switches all
mkdir -p out/m39/session "$RES/session"
code=0
echo "SESSION card_memory=$CARD_MEMORY from_unix=$(date +%s.%N | cut -c1-14)" >> "$RES/sessions.txt"
CUDA_VISIBLE_DEVICES=0 taskset -c "$LIST" /usr/bin/time -v "$TENSOR" card-session "$WEIGHTS" "$PIECE" out/m39/session cuda \
  tests/requests/llama3-1b-512x512.txt > "$RES/session.txt" 2>&1 || code=$?
echo "SESSION card_memory=$CARD_MEMORY to_unix=$(date +%s.%N | cut -c1-14) exit=$code" >> "$RES/sessions.txt"
grep -E '^RESULT card_(session|session_setup|session_request|witness_by|memory|sp1_prove) ' "$RES/session.txt" | cut -c1-400 || true
cp -f out/m39/session/*.sp1 out/m39/session/*.claim "$RES/session/" 2> /dev/null || true
pack
[ "$code" = 0 ] || { tail -20 "$RES/session.txt"; stop "the session failed (exit code $code)"; }
[ "$(grep -c '^RESULT card_session_request ' "$RES/session.txt")" = 1 ] || stop "the session did not prove its request"
grep -q '^RESULT card_witness_by .*made_by=table refused=no' "$RES/session.txt" || stop "the session's witness is not the card's"
grep -q '^RESULT card_memory .*setting=all ' "$RES/session.txt" || stop "the session did not hold the setting all"
got="$(sha out/m39/session/0.proof)"
want="$(grep -m1 '^PROOF size=full ' "$RES/proofs.txt" | sed 's/.* sha256=\([0-9a-f]*\) .*/\1/')"
echo "PROOF size=session way=all sha256=$got reference=$want same=$([ "$got" = "$want" ] && echo yes || echo no)" | tee -a "$RES/proofs.txt"
[ "$got" = "$want" ] || stop "the session's tensor proof is not step 6's"
pack
ENDED=1
echo "M39 GPU DONE ($(now))"
pack
