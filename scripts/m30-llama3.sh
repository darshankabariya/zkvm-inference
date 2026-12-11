#!/usr/bin/env bash
# Milestone M30 (plan/ROADMAP.md, item 23, part 2; docs/07-stage4-build-b.md, section 16): Llama 3.2 1B through build
# B's general prover on the laptop's CPU, its R's values read from the mapped weights file, and GPT-2 124M against
# the build before it.
#
#   scripts/m30-llama3.sh BEFORE AFTER
#
# BEFORE and AFTER are two builds of `tensor` (crates/tensor-host). BEFORE is commit 72f5df1's, M28's, the build that
# M29's record names (out/m29/tensor-before, its SHA-256 in that record), exported and built apart from this checkout:
#
#   git archive 72f5df1 | tar -x -C ../before && (cd ../before/crates/tensor-host && cargo build --release --locked)
#
# AFTER is this checkout's (crates/tensor-host/target/release/tensor). The runs:
#   1. each build's whole-request guest program (its size, SHA-256, key and SP1's set-up time), and the slice's and
#      the block's programs, which M30 leaves as they were;
#   2. GPT-2 124M, as scripts/m29-gemma3.sh runs it: R of its weights file by streaming (AFTER), then M18's request of
#      16 + 16 tokens (tests/requests/gpt2-16x16.txt) at a piece of 2^22, in memory, three times each, the two builds
#      alternating, with the machine's swap-outs read around each; then each build's guest on its first proof, in
#      SP1's executor with gas estimation on: the stop rule, within 5 % of M28's build in time and in gas;
#   3. Llama 3.2 1B (its description descriptions/llama-3.2-1b.txt, its integer weights out/llama3-1b-int.bin from
#      scripts/m30-setup.sh), with AFTER only: laid out at each number of positions; R of its weights file by
#      streaming, saved beside it; its peak memory derived (model/m30_llama3.py --derive, on this log); the request of
#      16 + 16 tokens (tests/requests/llama3-1b-16x16.txt) at a piece of 2^22, R's values read from the mapped weights
#      file (the file is above 2^30 bytes), its witness held to crates/llama3's, proved and verified natively; the
#      guest on it, stage after stage, in SP1's executor with gas estimation on; the tamper cases at that piece,
#      natively and in the guest;
#   4. Gemma 3 270M's request of 16 + 16 tokens at 2^22 twice, R's values read from the mapped weights file and laid
#      out in memory (R_VALUES=file, R_VALUES=memory): the two proofs must be one file;
#   5. the derived figures: model/m30_llama3.py on this run's log.
# The full request of Llama 3.2 1B, 512 + 512 tokens, is not run: model/m30_llama3.py derives its peak memory, above
# what the laptop leaves free.
#
# Llama 3.2 1B is Meta's model, released under the Llama 3.2 Community License Agreement; scripts/m30-setup.sh
# downloads it from Meta's repository, and whoever runs that script is bound by it. Gemma 3 270M is Google's model,
# released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); scripts/m10-setup.sh downloads it, and
# whoever runs that script is bound by them. Close other programs first: the machine's swap-outs are read around
# every timed run, and model/m30_llama3.py refuses a run during which it swapped.
# 0 GPU-hours; about two and a half hours on the laptop, most of it the tamper cases. Output is scrubbed of this
# machine's paths and kept in out/m30/llama3.log.
#
# No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were
# not tried. The CPU prover's times predict no GPU, and nothing here compares the speed of two systems: the two
# builds are this repository's, on one machine, in one run.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

if [ "$#" -ne 2 ]; then
  echo "usage: scripts/m30-llama3.sh BEFORE AFTER" >&2
  exit 2
fi
BEFORE="$1"
AFTER="$2"
for b in "$BEFORE" "$AFTER"; do
  [ -x "$b" ] || { echo "not an executable: $b" >&2; exit 2; }
done
GPT2=out/gpt2-int.bin
GPT2_SMALL=tests/requests/gpt2-16x16.txt
LLAMA=out/llama3-1b-int.bin
LLAMA_DESC=descriptions/llama-3.2-1b.txt
LLAMA_SMALL=tests/requests/llama3-1b-16x16.txt
GEMMA=out/gemma3-int.bin
GEMMA_DESC=descriptions/gemma-3-270m.txt
GEMMA_SMALL=tests/requests/gemma3-16x16.txt
SMALL_PIECE=22
OUT=out/m30
for f in "$GPT2" "$LLAMA" "$GEMMA"; do
  [ -f "$f" ] || { echo "missing: $f (scripts/m1-setup.sh, scripts/m30-setup.sh 1b and scripts/m10-setup.sh make them)" >&2; exit 1; }
done
mkdir -p "$OUT"
LOG="$OUT/llama3.log"
: > "$LOG"

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi
out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
RUSAGE='^ +[0-9]+  (average|page|block|messages|signals|voluntary|involuntary|instructions|cycles)'
timed() { printf '$ %s\n' "$*" | out; ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out; }
# The run that the lines after it belong to, for model/m30_llama3.py.
step() { printf 'RESULT m30_step build=%s step=%s\n' "$1" "$2" | out; }
name() { if [ "$1" = "$BEFORE" ]; then echo before; else echo after; fi; }
swapouts() {
  if [ "$(uname -s)" = "Darwin" ]; then
    printf 'RESULT swapouts run=%s when=%s pages=%s\n' "$1" "$2" "$(vm_stat | awk '/^Swapouts/ {gsub(/\./, "", $2); print $2}')" | out
  fi
}
sha() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }
# What the machine leaves free (macOS): pages free, inactive and speculative, and the swap in use.
free_memory() {
  if [ "$(uname -s)" = "Darwin" ]; then
    printf 'RESULT free run=%s pages_free=%s pages_inactive=%s pages_speculative=%s swap_used="%s"\n' "$1" \
      "$(vm_stat | awk '/^Pages free/ {gsub(/\./, "", $3); print $3}')" \
      "$(vm_stat | awk '/^Pages inactive/ {gsub(/\./, "", $3); print $3}')" \
      "$(vm_stat | awk '/^Pages speculative/ {gsub(/\./, "", $3); print $3}')" \
      "$(sysctl -n vm.swapusage | sed -e 's/.*used = \([0-9.]*M\).*/\1/')" | out
  fi
}
# A command of AFTER with a model's description named for it: described DESC [VAR=VALUE ...] COMMAND ...
described() {
  local desc="$1"
  shift
  printf '$ DESCRIPTION=%s %s\n' "$desc" "$*" | out
  env DESCRIPTION="$desc" "$@" 2>&1 | out
}
# A timed request of AFTER, with the free memory and the swap-outs around it: request DESC WEIGHTS FILE RUN [VAR=VALUE]
request() {
  local desc="$1" weights="$2" file="$3" run_name="$4" var="${5:-}"
  step after "$run_name"
  free_memory "$run_name"
  swapouts "$run_name" before
  printf '$ %sDESCRIPTION=%s %s model-prove %s %s %s %s %s\n' "${var:+$var }" "$desc" "$AFTER" "$weights" "$file" \
    "$SMALL_PIECE" "$OUT/$run_name.proof" "$OUT/$run_name.claim" | out
  env ${var:+"$var"} DESCRIPTION="$desc" ${TIME[@]+"${TIME[@]}"} "$AFTER" model-prove "$weights" "$file" \
    "$SMALL_PIECE" "$OUT/$run_name.proof" "$OUT/$run_name.claim" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out
  swapouts "$run_name" after
}
guest() {
  local desc="$1" weights="$2" run_name="$3"
  step after "guest-$run_name"
  described "$desc" "$AFTER" model-guest "$weights" "$OUT/$run_name.claim" "$OUT/$run_name.proof"
}

say "Machine"
case "$(uname -s)" in
  Darwin)
    run sysctl -n machdep.cpu.brand_string
    run sysctl -n hw.ncpu
    run sysctl -n hw.memsize
    run sw_vers -productVersion
    run sysctl -n vm.pagesize
    ;;
  Linux)
    run nproc
    run grep MemTotal /proc/meminfo
    ;;
esac
run uname -srm
run git rev-parse --short HEAD
FILES=(crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 crates/gemma3 descriptions
       model/m30_llama3.py scripts/m30-llama3.sh)
printf '$ git status --porcelain -- %s\n' "${FILES[*]}" | out
DIRTY="$(git status --porcelain -- "${FILES[@]}")"
if [ -z "$DIRTY" ]; then
  printf '(no line: these files are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit)\n' "$DIRTY" | out
fi
run sha "$BEFORE" "$AFTER" "$GPT2" "$LLAMA" "$GEMMA" "$LLAMA_DESC" "$GEMMA_DESC" "$GPT2_SMALL" "$LLAMA_SMALL" "$GEMMA_SMALL"
free_memory start

say "1. Each build's guest program of a whole request, and the slice's and the block's programs"
for b in "$BEFORE" "$AFTER"; do
  step "$(name "$b")" program
  run "$b" model-program
done
step after programs
run "$AFTER" program
run "$AFTER" block-program

say "2. GPT-2 124M: R by streaming, saved beside its weights file; then M18's request of 16 + 16 tokens at a piece" \
  "of 2^$SMALL_PIECE, in memory, three times each, alternating; then each build's guest on its first proof"
step after gpt2-root
timed "$AFTER" model-root "$GPT2"
for k in 1 2 3; do
  for b in "$BEFORE" "$AFTER"; do
    n="$(name "$b")"
    step "$n" "small$k"
    swapouts "$n-small$k" before
    timed "$b" model-prove "$GPT2" "$GPT2_SMALL" "$SMALL_PIECE" "$OUT/$n-32-$k.proof" "$OUT/$n-32-$k.claim"
    swapouts "$n-small$k" after
  done
done
run sha "$OUT"/before-32-*.proof "$OUT"/after-32-*.proof
for b in "$BEFORE" "$AFTER"; do
  n="$(name "$b")"
  step "$n" guest32
  run "$b" model-guest "$GPT2" "$OUT/$n-32-1.claim" "$OUT/$n-32-1.proof"
done

say "3. Llama 3.2 1B: laid out at each number of positions; R by streaming, saved beside its weights file; its peak" \
  "memory derived"
step after llama-sizes
described "$LLAMA_DESC" "$AFTER" model-sizes
step after llama-root
free_memory llama-root
swapouts llama-root before
printf '$ DESCRIPTION=%s %s model-root %s\n' "$LLAMA_DESC" "$AFTER" "$LLAMA" | out
DESCRIPTION="$LLAMA_DESC" ${TIME[@]+"${TIME[@]}"} "$AFTER" model-root "$LLAMA" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out
swapouts llama-root after
run python3 -I model/m30_llama3.py --derive "$LOG"

say "4. Llama 3.2 1B's request of 16 + 16 tokens at a piece of 2^$SMALL_PIECE, R's values read from the mapped" \
  "weights file: proved, verified natively, and its guest in SP1's executor"
request "$LLAMA_DESC" "$LLAMA" "$LLAMA_SMALL" "llama-32-$SMALL_PIECE"
guest "$LLAMA_DESC" "$LLAMA" "llama-32-$SMALL_PIECE"

say "5. Llama 3.2 1B's tamper cases at a piece of 2^$SMALL_PIECE, natively and in the guest"
step after llama-tamper
free_memory llama-tamper
described "$LLAMA_DESC" "$AFTER" model-tamper "$LLAMA" "$LLAMA_SMALL" "$SMALL_PIECE"

say "6. Gemma 3 270M's request of 16 + 16 tokens at 2^$SMALL_PIECE, R's values read from the mapped weights file and" \
  "laid out in memory: one proof"
for way in file memory; do
  request "$GEMMA_DESC" "$GEMMA" "$GEMMA_SMALL" "gemma-32-$SMALL_PIECE-$way" "R_VALUES=$way"
done
run sha "$OUT/gemma-32-$SMALL_PIECE-file.proof" "$OUT/gemma-32-$SMALL_PIECE-memory.proof"

say "The derived figures"
run python3 -I model/m30_llama3.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
