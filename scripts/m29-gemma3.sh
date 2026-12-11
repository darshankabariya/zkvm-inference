#!/usr/bin/env bash
# Milestone M29 (plan/ROADMAP.md, item 23, part 1; docs/07-stage4-build-b.md, section 15): Gemma 3 270M through build
# B's general prover on the laptop's CPU, and GPT-2 124M against the build before it.
#
#   scripts/m29-gemma3.sh BEFORE AFTER [full]
#
# BEFORE and AFTER are two builds of `tensor` (crates/tensor-host). BEFORE is commit 72f5df1's, M28's, the last before
# M29, exported and built apart from this checkout:
#
#   git archive 72f5df1 | tar -x -C ../before && (cd ../before/crates/tensor-host && cargo build --release --locked)
#
# AFTER is this checkout's (crates/tensor-host/target/release/tensor). The runs:
#   1. each build's whole-request guest program (its size, SHA-256, key and SP1's set-up time), and the slice's and
#      the block's programs, which M29 leaves as they were;
#   2. GPT-2 124M: R of its weights file by streaming (AFTER), then M18's request of 16 + 16 tokens
#      (tests/requests/gpt2-16x16.txt) at a piece of 2^22, in memory, three times each, the two builds alternating, with
#      the machine's swap-outs read around each; then each build's guest on its first proof, in SP1's executor with gas
#      estimation on: M29's stop rule, within 5 % of the build before in time and in gas;
#   3. Gemma 3 270M (its description descriptions/gemma-3-270m.txt, its integer weights out/gemma3-int.bin from
#      scripts/m10-setup.sh), with AFTER only: laid out at each number of positions; R of its weights file by streaming,
#      saved beside it; the request of 16 + 16 tokens (tests/requests/gemma3-16x16.txt) at a piece of 2^22, where the
#      logits' lookups are cut across arguments, its witness held to crates/gemma3's, proved and verified natively;
#      the guest on it, stage after stage, in SP1's executor with gas estimation on; the tamper cases at that piece,
#      natively and in the guest; and the same request at a piece of 2^27, the smallest that holds the full request
#      (its logits' lookups have 2^27 leaves), for the peak memory of the lookups at that piece;
#   4. with `full` only: Gemma 3 270M's full request of 512 + 512 tokens (tests/requests/gemma3-512x512.txt) at a
#      piece of 2^27, its cells and the products' outputs in mapped files, and the guest on it. model/m29_gemma3.py
#      derives its peak memory first (`python3 -I model/m29_gemma3.py --derive`); run it only where that fits.
#   5. the derived figures: model/m29_gemma3.py on this run's log.
#
# Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
# scripts/m10-setup.sh downloads it, and whoever runs that script is bound by them. Close other programs first: the
# machine's swap-outs are read around every timed run, and model/m29_gemma3.py refuses a run during which it swapped,
# except the request at 2^27, which it reads for its memory only.
# 0 GPU-hours; about an hour on the laptop, and with `full` about two more. Output is scrubbed of this machine's paths
# and kept in out/m29/gemma3.log (out/m29/full.log with `full`).
#
# No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were
# not tried. The CPU prover's times predict no GPU, and nothing here compares the speed of two systems: the two
# builds are this repository's, on one machine, in one run.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

if [ "$#" -lt 2 ] || [ "$#" -gt 3 ] || { [ "$#" -eq 3 ] && [ "$3" != full ]; }; then
  echo "usage: scripts/m29-gemma3.sh BEFORE AFTER [full]" >&2
  exit 2
fi
BEFORE="$1"
AFTER="$2"
FULL_RUN="${3:-}"
for b in "$BEFORE" "$AFTER"; do
  [ -x "$b" ] || { echo "not an executable: $b" >&2; exit 2; }
done
GPT2=out/gpt2-int.bin
GPT2_SMALL=tests/requests/gpt2-16x16.txt
GEMMA=out/gemma3-int.bin
GEMMA_DESC=descriptions/gemma-3-270m.txt
GEMMA_SMALL=tests/requests/gemma3-16x16.txt
GEMMA_FULL=tests/requests/gemma3-512x512.txt
SMALL_PIECE=22
# The smallest piece that holds Gemma 3 270M's full request: its logits' lookups, 2^18 rows of the vocabulary by 2^9
# of the reply, have 2^27 leaves each (`tensor model-sizes`, arguments_26=none at 1,024 positions).
FULL_PIECE=27
OUT=out/m29
STORE="$OUT/store"
for f in "$GPT2" "$GEMMA"; do
  [ -f "$f" ] || { echo "missing: $f (scripts/m1-setup.sh makes the first, scripts/m10-setup.sh the second)" >&2; exit 1; }
done
mkdir -p "$OUT" "$STORE"
if [ "$FULL_RUN" = full ]; then LOG="$OUT/full.log"; else LOG="$OUT/gemma3.log"; fi
: > "$LOG"

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi
out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
RUSAGE='^ +[0-9]+  (average|page|block|messages|signals|voluntary|involuntary|instructions|cycles)'
timed() { printf '$ %s\n' "$*" | out; ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out; }
# The run that the lines after it belong to, for model/m29_gemma3.py.
step() { printf 'RESULT m29_step build=%s step=%s\n' "$1" "$2" | out; }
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
# A command of AFTER on Gemma 3 270M: its description named for the command.
gemma() { DESCRIPTION="$GEMMA_DESC" "$@"; }
# A timed request of Gemma 3 270M, with the swap-outs around it.
gemma_request() {
  local file="$1" piece="$2" run_name="$3" store="${4:-}"
  step after "$run_name"
  free_memory "$run_name"
  swapouts "$run_name" before
  printf '$ DESCRIPTION=%s %s model-prove %s %s %s %s %s %s\n' "$GEMMA_DESC" "$AFTER" "$GEMMA" "$file" "$piece" \
    "$OUT/$run_name.proof" "$OUT/$run_name.claim" "$store" | out
  DESCRIPTION="$GEMMA_DESC" ${TIME[@]+"${TIME[@]}"} "$AFTER" model-prove "$GEMMA" "$file" "$piece" \
    "$OUT/$run_name.proof" "$OUT/$run_name.claim" ${store:+"$store"} 2>&1 | { grep -Ev "$RUSAGE" || true; } | out
  swapouts "$run_name" after
}
gemma_guest() {
  local run_name="$1"
  step after "guest-$run_name"
  printf '$ DESCRIPTION=%s %s model-guest %s %s %s\n' "$GEMMA_DESC" "$AFTER" "$GEMMA" "$OUT/$run_name.claim" \
    "$OUT/$run_name.proof" | out
  gemma "$AFTER" model-guest "$GEMMA" "$OUT/$run_name.claim" "$OUT/$run_name.proof" 2>&1 | out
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
FILES=(crates/tensor crates/tensor-model-guest crates/tensor-host crates/gemma3 descriptions model/m29_gemma3.py
       scripts/m29-gemma3.sh)
printf '$ git status --porcelain -- %s\n' "${FILES[*]}" | out
DIRTY="$(git status --porcelain -- "${FILES[@]}")"
if [ -z "$DIRTY" ]; then
  printf '(no line: these files are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit)\n' "$DIRTY" | out
fi
run sha "$BEFORE" "$AFTER" "$GPT2" "$GEMMA" "$GEMMA_DESC" "$GPT2_SMALL" "$GEMMA_SMALL" "$GEMMA_FULL"
free_memory start

if [ "$FULL_RUN" != full ]; then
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

  say "3. Gemma 3 270M: laid out at each number of positions; R by streaming, saved beside its weights file"
  step after gemma-sizes
  printf '$ DESCRIPTION=%s %s model-sizes\n' "$GEMMA_DESC" "$AFTER" | out
  gemma "$AFTER" model-sizes 2>&1 | out
  step after gemma-root
  free_memory gemma-root
  swapouts gemma-root before
  printf '$ DESCRIPTION=%s %s model-root %s\n' "$GEMMA_DESC" "$AFTER" "$GEMMA" | out
  DESCRIPTION="$GEMMA_DESC" ${TIME[@]+"${TIME[@]}"} "$AFTER" model-root "$GEMMA" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out
  swapouts gemma-root after

  say "4. Gemma 3 270M's request of 16 + 16 tokens at a piece of 2^$SMALL_PIECE: proved, verified natively, and its" \
    "guest in SP1's executor"
  gemma_request "$GEMMA_SMALL" "$SMALL_PIECE" "gemma-32-$SMALL_PIECE"
  gemma_guest "gemma-32-$SMALL_PIECE"

  say "5. Gemma 3 270M's tamper cases at a piece of 2^$SMALL_PIECE, natively and in the guest"
  step after gemma-tamper
  printf '$ DESCRIPTION=%s %s model-tamper %s %s %s\n' "$GEMMA_DESC" "$AFTER" "$GEMMA" "$GEMMA_SMALL" "$SMALL_PIECE" | out
  gemma "$AFTER" model-tamper "$GEMMA" "$GEMMA_SMALL" "$SMALL_PIECE" 2>&1 | out

  say "6. The same request at a piece of 2^$FULL_PIECE, the full request's: the lookups' peak memory at that piece"
  gemma_request "$GEMMA_SMALL" "$FULL_PIECE" "gemma-32-$FULL_PIECE"
else
  say "Gemma 3 270M's full request of 512 + 512 tokens at a piece of 2^$FULL_PIECE, its cells and the products'" \
    "outputs in files of $STORE, mapped into memory; then its guest"
  run python3 -I model/m29_gemma3.py --derive
  gemma_request "$GEMMA_FULL" "$FULL_PIECE" "gemma-1024-$FULL_PIECE" "$STORE"
  gemma_guest "gemma-1024-$FULL_PIECE"
fi

say "The derived figures"
run python3 -I model/m29_gemma3.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
