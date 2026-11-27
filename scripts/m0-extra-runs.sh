#!/usr/bin/env bash
# Runs made beside the M0 exit test to see how the wall time and the peak memory of SP1's local
# executor vary: each 100 MB case of the exit test repeated, the largest case with one gas worker,
# and larger inputs. Its output is section 7 of research/runs/M0-exit-test.md, and
# model/m0_sp1.py reads the ranges from there. Not a test and not part of scripts/test-all.sh,
# though a mismatch between a guest and the native value still stops it with a non-zero exit code.
# Nothing is proved and no GPU is used.
#
# Run from anywhere:   scripts/m0-extra-runs.sh
# Prerequisites:       BUILDING.md, "Set up". Builds spike/m0 if that has not been done.
# Run time and memory: the script prints its own wall time at the end and the peak memory of each
#                      run beside it; the recorded figures are in research/runs/M0-exit-test.md,
#                      section 7.
#
# The memory lines come from /usr/bin/time -l, which only macOS has; elsewhere the RESULT lines
# still carry the wall time and the peak resident set size. Output is scrubbed of this machine's
# paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

BYTES=100000000   # 100 MB, the size of the exit test
REPEATS=5
M0="$ROOT/spike/m0/target/release/m0"

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

say() { printf '\n## %s\n' "$*"; }
# Prints the command, then the lines of its output that carry figures. The command is run under
# /usr/bin/time -l where that exists.
run_timed() {
  printf '$ %s\n' "$*" | scrub
  ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | grep -E 'RESULT|MISMATCH|maximum resident|peak memory footprint' | scrub
}

(cd spike/m0 && cargo build --release 2>&1) | grep -E '^(error|    Finished)' | scrub

say "Each 100 MB case of the exit test, $REPEATS more times, gas estimation on"
for mode in sum hash both; do
  for _ in $(seq "$REPEATS"); do run_timed "$M0" io "$mode" "$BYTES"; done
done

say "The same, gas estimation off"
for mode in sum hash both; do
  for _ in $(seq "$REPEATS"); do run_timed "$M0" io "$mode" "$BYTES" --no-gas; done
done

# SP1 6.10.0 reads these two variables in crates/prover/src/worker/prover/execute.rs; the default
# of each is 2 (crates/prover/src/worker/config.rs).
say "The largest case with one gas worker and a buffer of one, instead of SP1's default of two and two"
for _ in 1 2 3; do
  run_timed env SP1_WORKER_NUMBER_OF_GAS_EXECUTORS=1 SP1_WORKER_GAS_EXECUTOR_BUFFER_SIZE=1 "$M0" io both "$BYTES"
done

say "Larger inputs: sum 200 MB and 400 MB, read 400 MB and 800 MB (gas estimation on)"
run_timed "$M0" io sum 200000000
run_timed "$M0" io sum 400000000
run_timed "$M0" io read 400000000
run_timed "$M0" io read 800000000

printf '\nwall time of this script: %d s\n' "$SECONDS"
