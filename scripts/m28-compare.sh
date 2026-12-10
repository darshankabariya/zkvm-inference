#!/usr/bin/env bash
# Milestone M28's stop rule (plan/ROADMAP.md, item 22; docs/07-stage4-build-b.md, section 15): GPT-2 124M proved
# through the operation library and its description must stay within 5 % of the build before them, on this laptop,
# measured before and after on the same requests: the CPU prover's time (the witness and the proof, `request_s`)
# and the gas of SP1's guest that verifies the proof. Beside them, R of the whole weights file, made in memory
# before and by streaming after: the same root, and the time and peak memory of each.
#
#   scripts/m28-compare.sh BEFORE AFTER
#
# BEFORE and AFTER are two builds of `tensor` (crates/tensor-host). BEFORE is commit a7ec9be's, the last before M28,
# built in a worktree of its own:
#
#   git worktree add ../before a7ec9be && (cd ../before/crates/tensor-host && cargo build --release --locked)
#
# AFTER is this checkout's (crates/tensor-host/target/release/tensor). The runs, alternating between the two:
#   1. each build's whole-request guest program (its SHA-256 and key);
#   2. R of the whole weights file: BEFORE lays every array out in memory and commits it; AFTER commits it by
#      streaming and saves it beside the weights file (out/gpt2-int.bin.r), where its requests read it;
#   3. M18's request of 16 + 16 tokens (tests/requests/gpt2-16x16.txt) at a piece of 2^22, in memory, three times
#      each, alternating, then each build's guest on its first proof, stage after stage, in SP1's executor with gas
#      estimation on;
#   4. the full request of 512 + 512 tokens (tests/requests/gpt2-512x512.txt) at a piece of 2^25, its cells and the
#      products' outputs in mapped files, once each, each just after the control (M15's slice at 1,024 positions,
#      the same code in both builds) and with the machine's swap-outs read around it; then each build's guest on
#      it.
# BEFORE commits R for each request, outside the request's time (`commit_R_s`; `request_s` is the witness and the
# proof, as since M19). The machine's swap-outs are read around every timed run, and what it leaves free at the start
# and before each full request: close other programs first, since model/m28_general.py refuses a request during
# which the machine swapped. 0 GPU-hours; about an hour and a half on the laptop. model/m28_general.py reads the RESULT
# lines (the record research/runs/M28-compare.md holds them). Output is scrubbed of this machine's paths and kept in
# out/m28/compare.log.
#
# No security claim. The CPU prover's times predict no GPU, and nothing here compares the speed of two systems: the
# two builds are this repository's, on one machine, in one run.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

if [ "$#" -ne 2 ]; then echo "usage: scripts/m28-compare.sh BEFORE AFTER" >&2; exit 2; fi
BEFORE="$1"
AFTER="$2"
for b in "$BEFORE" "$AFTER"; do
  [ -x "$b" ] || { echo "not an executable: $b" >&2; exit 2; }
done
WEIGHTS=out/gpt2-int.bin
FULL=tests/requests/gpt2-512x512.txt
SMALL=tests/requests/gpt2-16x16.txt
FULL_PIECE=25
SMALL_PIECE=22
TOKENS=tests/prompts/long.tokens.txt
SEQUENCE=long1024
OUT=out/m28
STORE="$OUT/store"
if [ ! -f "$WEIGHTS" ]; then
  echo "missing: $WEIGHTS (run scripts/m1-setup.sh)" >&2
  exit 1
fi
mkdir -p "$OUT" "$STORE"
LOG="$OUT/compare.log"
: > "$LOG"

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi
out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
RUSAGE='^ +[0-9]+  (average|page|block|messages|signals|voluntary|involuntary|instructions|cycles)'
timed() { printf '$ %s\n' "$*" | out; ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out; }
# The run that the lines after it belong to, for model/m28_general.py.
step() { printf 'RESULT m28_step build=%s step=%s\n' "$1" "$2" | out; }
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

say "Machine"
case "$(uname -s)" in
  Darwin)
    run sysctl -n machdep.cpu.brand_string
    run sysctl -n hw.ncpu
    run sysctl -n hw.memsize
    run sw_vers -productVersion
    ;;
  Linux)
    run nproc
    run grep MemTotal /proc/meminfo
    ;;
esac
run uname -srm
run git rev-parse --short HEAD
run sha "$BEFORE" "$AFTER" "$WEIGHTS" "$FULL" "$SMALL"
free_memory start

say "1. Each build's guest program of a whole request"
for b in "$BEFORE" "$AFTER"; do
  step "$(name "$b")" program
  run "$b" model-program
done

say "2. R of the whole weights file: in memory before, by streaming after (saved beside the weights file)"
rm -f "$WEIGHTS.r"
for b in "$BEFORE" "$AFTER"; do
  step "$(name "$b")" root
  swapouts "root-$(name "$b")" before
  timed "$b" model-root "$WEIGHTS"
  swapouts "root-$(name "$b")" after
done
run ls -l "$WEIGHTS.r"

say "3. M18's request of 16 + 16 tokens at a piece of 2^$SMALL_PIECE, in memory, three times each, alternating"
for k in 1 2 3; do
  for b in "$BEFORE" "$AFTER"; do
    n="$(name "$b")"
    step "$n" "small$k"
    swapouts "$n-small$k" before
    timed "$b" model-prove "$WEIGHTS" "$SMALL" "$SMALL_PIECE" "$OUT/$n-32-$k.proof" "$OUT/$n-32-$k.claim"
    swapouts "$n-small$k" after
  done
done
run sha "$OUT"/before-32-*.proof "$OUT"/after-32-*.proof
for b in "$BEFORE" "$AFTER"; do
  n="$(name "$b")"
  step "$n" guest32
  run "$b" model-guest "$WEIGHTS" "$OUT/$n-32-1.claim" "$OUT/$n-32-1.proof"
done

say "4. The full request at a piece of 2^$FULL_PIECE, its cells in mapped files of $STORE, each after the control"
run "$AFTER" data "$WEIGHTS" "$TOKENS" "$SEQUENCE" 10 "$OUT/slice-1024.bin"
for b in "$BEFORE" "$AFTER"; do
  n="$(name "$b")"
  step "$n" control
  swapouts "control-$n" before
  timed "$b" prove "$OUT/slice-1024.bin" "$OUT/slice-proof-$n.bin"
  swapouts "control-$n" after
  step "$n" full
  free_memory "full-$n"
  swapouts "full-$n" before
  timed "$b" model-prove "$WEIGHTS" "$FULL" "$FULL_PIECE" "$OUT/$n-1024.proof" "$OUT/$n-1024.claim" "$STORE"
  swapouts "full-$n" after
  step "$n" guest1024
  run "$b" model-guest "$WEIGHTS" "$OUT/$n-1024.claim" "$OUT/$n-1024.proof"
done

say "5. The derived figures"
run python3 -I model/m28_general.py --compare "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
