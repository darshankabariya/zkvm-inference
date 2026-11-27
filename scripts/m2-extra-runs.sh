#!/usr/bin/env bash
# Runs made beside the M2 exit test to see how the peak memory and the speed of SP1's local
# executor depend on the length of a run of the plain guest: requests of 1 + 1 and of 4 + 4 tokens
# with gas estimation on, and the 16 + 16 request of the exit test with gas estimation off (the
# bare executor, which reports no cycle count). Its output is section 4 of
# research/runs/M2-exit-test.md, and model/m2_guest.py lists the runs from there. Not a test and
# not part of scripts/test-all.sh, though a difference between the guest and the native forward
# pass still stops it with a non-zero exit code. Nothing is proved and no GPU is used.
#
# Run from anywhere:   scripts/m2-extra-runs.sh
# Prerequisites:       BUILDING.md, "Set up", and scripts/m1-setup.sh. Builds crates/host and
#                      crates/sp1 if that has not been done.
# Run time and memory: the script prints its own wall time at the end and the peak memory of each
#                      run beside it; the recorded figures are in research/runs/M2-exit-test.md,
#                      section 4.
#
# The memory lines come from /usr/bin/time -l, which only macOS has. Output is scrubbed of this
# machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m1_setup

W="$M1_WEIGHTS"
PROMPTS=tests/prompts/prompts.tokens.txt
OUT=out/m2
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
mkdir -p "$OUT"

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

say() { printf '\n## %s\n' "$*"; }
# Prints the command, then the lines of its output that carry figures. The command is run under
# /usr/bin/time -l where that exists.
run_timed() {
  printf '$ %s\n' "$*" | scrub
  ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 \
    | grep -E 'RESULT|MISMATCH|check:|guest:|maximum resident|peak memory footprint| real ' | scrub
}

cargo build --release 2>&1 | grep -E '^(error|    Finished)' | scrub
(cd crates/sp1 && cargo build --release 2>&1) | grep -E '^(error|    Finished)' | scrub

say "Shorter requests, gas estimation on: 1 + 1 and 4 + 4 tokens of prompt p01, each with the model's own greedy reply"
for n in 1 4; do
  request="$OUT/gpt2-${n}x${n}.txt"
  printf '$ %s\n' "$INT make-request --weights $W --tokens $PROMPTS --id p01 --prompt $n --new $n > $request"
  "$INT" make-request --weights "$W" --tokens "$PROMPTS" --id p01 --prompt "$n" --new "$n" > "$request"
  run_timed "$SP1" execute --weights "$W" --request "$request"
done

say "The request of the exit test with gas estimation off (bare executor; no cycle count is reported in this mode)"
request="$OUT/gpt2-16x16.txt"
printf '$ %s\n' "$INT make-request --weights $W --tokens $PROMPTS --id p01 --prompt 16 --new 16 > $request"
"$INT" make-request --weights "$W" --tokens "$PROMPTS" --id p01 --prompt 16 --new 16 > "$request"
run_timed "$SP1" execute --weights "$W" --request "$request" --no-gas

printf '\nwall time of this script: %d s\n' "$SECONDS"
