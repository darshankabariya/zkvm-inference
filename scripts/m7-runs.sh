#!/usr/bin/env bash
# Runs of milestone M7 (plan/BUILD-PLAN.md, "Milestones M7 and M8"): the checked guest (design 2) in
# SP1's local executor on the two requests M7 measures every change of the guest on, 16 + 16 and
# 512 + 512 tokens of GPT-2 124M (tests/requests/gpt2-16x16.txt and gpt2-512x512.txt), with the
# cycles, the prover gas, the regions of the cycle tracker and the PROGRAM line of the guest that
# ran. M7 runs it once on the program of milestone M3 and once after each of its changes; the
# outputs are in research/runs/M7-exit-test.md, and model/m7_guest.py reads them there. Not a test
# and not part of scripts/test-all.sh, though a difference between the guest and the native forward
# pass, or a failed check, still stops it with a non-zero exit code. Nothing is proved and no GPU is
# used.
#
# Run from anywhere:   scripts/m7-runs.sh            both requests, the short one first
#                      scripts/m7-runs.sh 16x16      one of them
#                      scripts/m7-runs.sh 64x64      the request of 64 + 64 tokens, which milestone M5 proved
#                                                    with the program of M3; run after milestone M8 for the
#                                                    proof of that request with the program of M7
#                                                    (research/runs/M8-64x64.md)
# Prerequisites:       BUILDING.md, "Set up", and scripts/m1-setup.sh. Builds crates/host and
#                      crates/sp1 if that has not been done.
# Run time and memory: about 5 minutes once built; the request of 512 + 512 tokens took 222.6 s
#                      and a peak memory footprint of 11.98 GB at milestone M3
#                      (research/runs/M3-exit-test.md, section 4). The hints are written under
#                      out/m7: 782,698,496 bytes for the larger request.
#
# The memory lines come from /usr/bin/time -l, which only macOS has. Output is scrubbed of this
# machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m1_setup

W="$M1_WEIGHTS"
OUT=out/m7
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
mkdir -p "$OUT"

case "${1:-both}" in
  both) SIZES="16x16 512x512" ;;
  16x16|64x64|512x512) SIZES="$1" ;;
  *) echo "usage: scripts/m7-runs.sh [16x16|64x64|512x512]" >&2; exit 2 ;;
esac

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

say() { printf '\n## %s\n' "$*"; }
# Prints a command as it would be typed at the repository root, then runs it through a shell and
# prints all of its output.
run() { printf '$ %s\n' "$*" | scrub; bash -c "set -o pipefail; $*" 2>&1 | scrub; }
# Prints a command, then runs it under /usr/bin/time -l where that exists and prints the lines of
# its output that match the pattern.
run_timed() {
  local keep="$1"; shift
  printf '$ %s\n' "$*" | scrub
  ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | grep -E "$keep" | scrub
}
KEEP='RESULT|REGION|OPCODE|SYSCALL|MISMATCH|REJECTED|check:|guest|committed:|native|^hints |^seed |^checked |CHECKED|maximum resident|peak memory footprint| real '

START=$SECONDS
cargo build --release 2>&1 | grep -E '^(error|    Finished)' | scrub
(cd crates/sp1 && cargo build --release 2>&1) | grep -E '^(error|    Finished)' | scrub

say "The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout"
run "$SP1 program"
run "git rev-parse HEAD"
run "git status --short | head -20"

for size in $SIZES; do
  request="tests/requests/gpt2-$size.txt"
  hints="$OUT/hints-$size.bin"
  say "Mode checked, request $request"
  run "$INT witness --weights $W --request $request --out $hints 2>&1"
  run_timed "$KEEP" "$SP1" execute --weights "$W" --request "$request" --mode checked --hints "$hints"
done

printf '\nwall time of this script: %d s\n' "$((SECONDS - START))"
