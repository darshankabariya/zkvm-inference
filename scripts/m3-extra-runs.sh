#!/usr/bin/env bash
# Runs made beside the M3 exit test: the checked guest (design 2) on longer requests, up to the
# request of the yardstick, 512 prompt and 512 reply tokens, going up in steps so that the memory
# of SP1's local executor can be watched before the next step; then the request of the exit test
# in mode plain with the guest of this milestone, so that the two modes are compared on one
# program; then the inner loops of the guest as the compiler left them. Its output is in
# research/runs/M3-exit-test.md, and model/m3_checked.py reads the runs from there. Not a test and
# not part of scripts/test-all.sh, though a difference between the guest and the native forward
# pass, or a failed check, still stops it with a non-zero exit code. Nothing is proved and no GPU
# is used.
#
# Run from anywhere:   scripts/m3-extra-runs.sh
# Prerequisites:       README.md, "Set up", and scripts/m1-setup.sh. Builds crates/host and
#                      crates/sp1 if that has not been done.
# Run time and memory: the script prints its own wall time at the end and the peak memory of each
#                      run beside it; the recorded figures are in research/runs/M3-exit-test.md,
#                      section 4. Read them before running this on a machine with less memory than
#                      the one of that record. The hints of the requests are written under out/m3;
#                      those of the largest request are 782,698,496 bytes (python3 -I
#                      model/m3_checked.py prints the count).
#
# The request of 512 + 512 tokens is made from tests/prompts/long.tokens.txt, the token ids of
# this repository's own prompts one after the other: its first 512 tokens are the prompt, and the
# reply is the integer model's own greedy reply of 512 tokens. The script says whether the request
# it makes is the tracked tests/requests/gpt2-512x512.txt.
#
# The memory lines come from /usr/bin/time -l, which only macOS has. Output is scrubbed of this
# machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m1_setup

W="$M1_WEIGHTS"
LONG=tests/prompts/long.tokens.txt
PROMPTS=tests/prompts/prompts.tokens.txt
TRACKED=tests/requests/gpt2-512x512.txt
OUT=out/m3
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
mkdir -p "$OUT"

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

say() { printf '\n## %s\n' "$*"; }
# Prints a command as it would be typed at the repository root, then runs it and prints the lines
# of its output that match the pattern. The command is run under /usr/bin/time -l where that
# exists.
run_timed() {
  local keep="$1"; shift
  printf '$ %s\n' "$*" | scrub
  ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | grep -E "$keep" | scrub
}
# Prints a command, then runs it through a shell and prints all of its output.
run() { printf '$ %s\n' "$*" | scrub; bash -c "set -o pipefail; $*" 2>&1 | scrub; }
SHORT='RESULT|MISMATCH|REJECTED|check:|guest:|^hints |CHECKED|maximum resident|peak memory footprint| real '
ALL='RESULT|REGION|OPCODE|SYSCALL|MISMATCH|REJECTED|check:|guest:|committed:|native|^hints |^seed |^checked |CHECKED|maximum resident|peak memory footprint| real '

cargo build --release 2>&1 | grep -E '^(error|    Finished)' | scrub
(cd crates/sp1 && cargo build --release 2>&1) | grep -E '^(error|    Finished)' | scrub

say "The guest program of these runs: its file, and the SHA-256 of what SP1's executor loads from it, which does not depend on the folder of the checkout"
run "$SP1 program"

say "Mode checked on longer requests, going up in steps: 64 + 64, 256 + 256, then 512 + 512 tokens of the 1,024-token sequence, each with the model's own greedy reply"
for n in 64 256 512; do
  request="$OUT/gpt2-${n}x${n}.txt"
  hints="$OUT/hints-${n}x${n}.bin"
  run "$INT make-request --weights $W --tokens $LONG --id long1024 --prompt $n --new $n > $request"
  if [ "$n" = 512 ]; then
    if cmp -s "$request" "$TRACKED"; then
      run "cmp $request $TRACKED && echo 'IDENTICAL: the request made from this weights file is the tracked request'"
    else
      echo "NOTE: this weights file is not the recorded one, so the request differs from $TRACKED."
      echo "      The run goes on with the request made here."
    fi
    run "$INT witness --weights $W --request $request --out $hints 2>&1"
    run "$INT check --weights $W --request $request --hints $hints 2>&1"
    run_timed "$ALL" "$SP1" execute --weights "$W" --request "$request" --mode checked --hints "$hints"
  else
    run "$INT witness --weights $W --request $request --out $hints 2>&1 | grep -E '^hints |greedy'"
    run_timed "$SHORT" "$SP1" execute --weights "$W" --request "$request" --mode checked --hints "$hints"
  fi
done

say "The request of the exit test in mode plain with the guest of this milestone: the same program as the checked runs"
request="$OUT/gpt2-16x16.txt"
run "$INT make-request --weights $W --tokens $PROMPTS --id p01 --prompt 16 --new 16 > $request"
run_timed "$SHORT" "$SP1" execute --weights "$W" --request "$request" --mode plain

say "The inner loops of the products and of their checks in the guest program, read from its disassembly"
run "python3 -I model/guest_loops.py"

say "What is on disk under out/m3 (du counts in powers of 1024)"
run "du -sh $OUT"
run "ls -l $OUT/hints-512x512.bin | awk '{print \$5, \"bytes\"}'"

printf '\nwall time of this script: %d s\n' "$SECONDS"
