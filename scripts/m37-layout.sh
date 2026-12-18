#!/usr/bin/env bash
# Milestone M37 (docs/07-stage4-build-b.md, section 18): build B's request laid out block by block, with RMSNorm's
# quotient held by form, on the laptop's CPU, against the program before.
#
#   scripts/m37-layout.sh BEFORE G1 AFTER
#
# BEFORE, G1 and AFTER are three builds of `tensor` (crates/tensor-host), each with its own guest program:
# - BEFORE is commit 580aee0's (main before M37: the program M33 recorded, which M34 proved on an H200 and the release
#   v0.2.0 names), exported and built apart from this checkout:
#     mkdir -p out/m37/before-src && git archive 580aee0 | tar -x -C out/m37/before-src
#     (cd out/m37/before-src/crates/tensor-host && cargo build --release --locked)
# - G1 is commit ba88b62's, the first of M37's two changes alone (RMSNorm's quotient held by form; the request laid
#   out as before), exported and built the same way;
# - AFTER is this checkout's (crates/tensor-host/target/release/tensor): both changes, the request laid out block by
#   block (crates/tensor/model/src/layout.rs).
# The runs:
#   1. each build's guest program of a whole request (its size, SHA-256, key and SP1's set-up time), and AFTER's
#      slice's and block's programs, which M37 leaves as they were;
#   2. the request's layout, BEFORE's and AFTER's, for each model a description names (GPT-2 124M, Gemma 3 270M,
#      Llama 3.2 1B, Llama 3.1 8B) at 2 to 1,024 positions, half of them the reply (`tensor model-sizes`; G1 lays the
#      request out as BEFORE); then AFTER's at 512 + 512 tokens at each number of exceptions a proof may name, 2^0 to
#      2^20, for the three models of the soundness notes (research/soundness-terms-build-b.md, section 12);
#   3. GPT-2 124M's request of 16 + 16 tokens (tests/requests/gpt2-16x16.txt, M18's) at a piece of 2^22, in memory,
#      three times each, the three builds in turn, with the machine's swap-outs read around each; then each build's
#      guest on its first proof, in SP1's executor with gas estimation on;
#   4. Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens (tests/requests/gemma3-16x16.txt,
#      tests/requests/llama3-1b-16x16.txt) at a piece of 2^22, once with each build, the swap-outs read around each,
#      and each build's guest on its proof;
#   5. AFTER's tamper cases on Gemma 3 270M's and Llama 3.2 1B's requests at 2^22, natively and in the guest
#      (GPT-2 124M's are scripts/m19-exit-test.sh's);
#   6. the derived figures: model/m37_layout.py on this run's log.
#
# Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
# scripts/m10-setup.sh downloads it, and whoever runs that script is bound by them. Llama 3.2 1B and Llama 3.1 8B are
# Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; scripts/m30-setup.sh
# downloads them from Meta's repositories, and whoever runs that script is bound by them. Llama 3.1 8B's description
# alone is read here (its layout), not its weights. Close other programs first: the machine's swap-outs are read
# around every timed run; model/m37_layout.py refuses a run of GPT-2 124M during which it swapped, and reports a swap
# during Gemma 3 270M's or Llama 3.2 1B's request, whose time is then no figure to compare.
# 0 GPU-hours; about two and a half hours on the laptop, most of it the tamper cases. Output is scrubbed of this
# machine's paths and kept in out/m37/layout.log.
#
# No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were
# not tried. The gas is of SP1's executor, no proving time. The CPU prover's times predict no GPU, and nothing here
# compares the speed of two systems: the three builds are this repository's, on one machine, in one run.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

if [ "$#" -ne 3 ]; then
  echo "usage: scripts/m37-layout.sh BEFORE G1 AFTER" >&2
  exit 2
fi
BEFORE="$1"
G1="$2"
AFTER="$3"
for b in "$BEFORE" "$G1" "$AFTER"; do
  [ -x "$b" ] || { echo "not an executable: $b" >&2; exit 2; }
done
GPT2=out/gpt2-int.bin
GPT2_DESC=descriptions/gpt2-124m.txt
GPT2_SMALL=tests/requests/gpt2-16x16.txt
GEMMA=out/gemma3-int.bin
GEMMA_DESC=descriptions/gemma-3-270m.txt
GEMMA_SMALL=tests/requests/gemma3-16x16.txt
LLAMA=out/llama3-1b-int.bin
LLAMA_DESC=descriptions/llama-3.2-1b.txt
LLAMA_SMALL=tests/requests/llama3-1b-16x16.txt
LLAMA8_DESC=descriptions/llama-3.1-8b.txt
SMALL_PIECE=22
MAX_LOG_E=20
OUT=out/m37
for f in "$GPT2" "$GEMMA" "$LLAMA"; do
  [ -f "$f" ] || { echo "missing: $f (scripts/m1-setup.sh, scripts/m10-setup.sh and scripts/m30-setup.sh 1b make them)" >&2; exit 1; }
done
mkdir -p "$OUT"
LOG="$OUT/layout.log"
: > "$LOG"

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi
out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
RUSAGE='^ +[0-9]+  (average|page|block|messages|signals|voluntary|involuntary|instructions|cycles)'
# The run that the lines after it belong to, for model/m37_layout.py.
step() { printf 'RESULT m37_step build=%s step=%s\n' "$1" "$2" | out; }
name() {
  case "$1" in
    "$BEFORE") echo before ;;
    "$G1") echo g1 ;;
    *) echo after ;;
  esac
}
swapouts() {
  if [ "$(uname -s)" = "Darwin" ]; then
    printf 'RESULT swapouts run=%s when=%s pages=%s\n' "$1" "$2" "$(vm_stat | awk '/^Swapouts/ {gsub(/\./, "", $2); print $2}')" | out
  fi
}
sha() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }
# A command with a model's description named for it: described DESC COMMAND ...
described() {
  local desc="$1"
  shift
  printf '$ DESCRIPTION=%s %s\n' "$desc" "$*" | out
  env DESCRIPTION="$desc" "$@" 2>&1 | out
}
# A timed request with the swap-outs around it: request BUILD DESC WEIGHTS FILE RUN
request() {
  local b="$1" desc="$2" weights="$3" file="$4" run_name="$5"
  step "$(name "$b")" "$run_name"
  swapouts "$(name "$b")-$run_name" before
  printf '$ DESCRIPTION=%s %s model-prove %s %s %s %s %s\n' "$desc" "$b" "$weights" "$file" "$SMALL_PIECE" \
    "$OUT/$(name "$b")-$run_name.proof" "$OUT/$(name "$b")-$run_name.claim" | out
  env DESCRIPTION="$desc" ${TIME[@]+"${TIME[@]}"} "$b" model-prove "$weights" "$file" "$SMALL_PIECE" \
    "$OUT/$(name "$b")-$run_name.proof" "$OUT/$(name "$b")-$run_name.claim" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out
  swapouts "$(name "$b")-$run_name" after
}

say "Machine"
case "$(uname -s)" in
  Darwin)
    run sysctl -n machdep.cpu.brand_string
    run sysctl -n hw.ncpu
    run sysctl -n hw.memsize
    run sysctl -n vm.pagesize
    run sw_vers -productVersion
    ;;
  Linux)
    run nproc
    run grep MemTotal /proc/meminfo
    ;;
esac
run uname -srm
run git rev-parse --short HEAD
FILES=(crates/tensor crates/tensor-model-guest crates/tensor-host crates/tensor-card descriptions model/m37_layout.py
       scripts/m37-layout.sh)
printf '$ git status --porcelain -- %s\n' "${FILES[*]}" | out
DIRTY="$(git status --porcelain -- "${FILES[@]}")"
if [ -z "$DIRTY" ]; then
  printf '(no line: these files are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit)\n' "$DIRTY" | out
fi
run sha "$BEFORE" "$G1" "$AFTER" "$GPT2" "$GEMMA" "$LLAMA" "$GPT2_DESC" "$GEMMA_DESC" "$LLAMA_DESC" "$LLAMA8_DESC" \
  "$GPT2_SMALL" "$GEMMA_SMALL" "$LLAMA_SMALL"

say "1. Each build's guest program of a whole request, and the slice's and the block's programs"
for b in "$BEFORE" "$G1" "$AFTER"; do
  step "$(name "$b")" program
  run "$b" model-program
done
step after programs
run "$AFTER" program
run "$AFTER" block-program

say "2. The request's layout, before and after, for each model a description names, at 2 to 1,024 positions; then" \
  "after's at 512 + 512 tokens at each number of exceptions a proof may name, 2^0 to 2^$MAX_LOG_E"
for m in gpt2 gemma llama llama8; do
  case "$m" in
    gpt2) desc="$GPT2_DESC" ;;
    gemma) desc="$GEMMA_DESC" ;;
    llama) desc="$LLAMA_DESC" ;;
    *) desc="$LLAMA8_DESC" ;;
  esac
  for b in "$BEFORE" "$AFTER"; do
    step "$(name "$b")" "sizes-$m"
    described "$desc" "$b" model-sizes
  done
done
for m in gpt2 gemma llama; do
  case "$m" in
    gpt2) desc="$GPT2_DESC" ;;
    gemma) desc="$GEMMA_DESC" ;;
    *) desc="$LLAMA_DESC" ;;
  esac
  step after "census-$m"
  for e in $(seq 0 "$MAX_LOG_E"); do
    printf '$ LOG_E=%s DESCRIPTION=%s %s model-sizes | grep " T=1024 "\n' "$e" "$desc" "$AFTER" | out
    env LOG_E="$e" DESCRIPTION="$desc" "$AFTER" model-sizes 2>&1 | grep ' T=1024 ' | out
  done
done

say "3. GPT-2 124M: M18's request of 16 + 16 tokens at a piece of 2^$SMALL_PIECE, in memory, three times each, the" \
  "three builds in turn; then each build's guest on its first proof"
for k in 1 2 3; do
  for b in "$BEFORE" "$G1" "$AFTER"; do
    n="$(name "$b")"
    step "$n" "small$k"
    swapouts "$n-small$k" before
    printf '$ %s model-prove %s %s %s %s %s\n' "$b" "$GPT2" "$GPT2_SMALL" "$SMALL_PIECE" "$OUT/$n-32-$k.proof" \
      "$OUT/$n-32-$k.claim" | out
    ${TIME[@]+"${TIME[@]}"} "$b" model-prove "$GPT2" "$GPT2_SMALL" "$SMALL_PIECE" "$OUT/$n-32-$k.proof" \
      "$OUT/$n-32-$k.claim" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out
    swapouts "$n-small$k" after
  done
done
run sha "$OUT"/before-32-*.proof "$OUT"/g1-32-*.proof "$OUT"/after-32-*.proof
for b in "$BEFORE" "$G1" "$AFTER"; do
  n="$(name "$b")"
  step "$n" guest32
  run "$b" model-guest "$GPT2" "$OUT/$n-32-1.claim" "$OUT/$n-32-1.proof"
done

say "4. Gemma 3 270M and Llama 3.2 1B, each its request of 16 + 16 tokens at a piece of 2^$SMALL_PIECE, once with" \
  "each build: proved, verified natively, and the guest on it stage after stage"
for m in gemma llama; do
  if [ "$m" = gemma ]; then desc="$GEMMA_DESC" weights="$GEMMA" file="$GEMMA_SMALL"; else
    desc="$LLAMA_DESC" weights="$LLAMA" file="$LLAMA_SMALL"; fi
  for b in "$BEFORE" "$G1" "$AFTER"; do
    n="$(name "$b")"
    request "$b" "$desc" "$weights" "$file" "$m-32-$SMALL_PIECE"
    step "$n" "guest-$m-32-$SMALL_PIECE"
    described "$desc" "$b" model-guest "$weights" "$OUT/$n-$m-32-$SMALL_PIECE.claim" "$OUT/$n-$m-32-$SMALL_PIECE.proof"
  done
done
run sha "$OUT"/*-gemma-32-"$SMALL_PIECE".proof "$OUT"/*-llama-32-"$SMALL_PIECE".proof

say "5. After's tamper cases on Gemma 3 270M's and Llama 3.2 1B's requests at a piece of 2^$SMALL_PIECE, natively" \
  "and in the guest"
for m in gemma llama; do
  if [ "$m" = gemma ]; then desc="$GEMMA_DESC" weights="$GEMMA" file="$GEMMA_SMALL"; else
    desc="$LLAMA_DESC" weights="$LLAMA" file="$LLAMA_SMALL"; fi
  step after "$m-tamper"
  described "$desc" "$AFTER" model-tamper "$weights" "$file" "$SMALL_PIECE"
done

say "The derived figures"
run python3 -I model/m37_layout.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
