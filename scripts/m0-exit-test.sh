#!/usr/bin/env bash
# Exit test of milestone M0 (plan/BUILD-PLAN.md): SP1 installs and runs on this machine, a trivial
# guest executes with a cycle count, 100 MB of input is read, summed and hashed in the guest, a
# hint is passed and checked, and the field multiply-accumulate spike runs. Everything is SP1's
# local executor; nothing is proved and no GPU is used.
#
# Run from anywhere:   scripts/m0-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up".
# Run time and memory: the script prints its own wall time at the end, and the peak memory of each
#                      100 MB run beside it. The figures of the recorded run, and of a first run
#                      that also compiles the SP1 SDK, are in research/runs/M0-exit-test.md.
#
# Every guest result is checked against a value computed natively; a mismatch stops the script
# with a non-zero exit code. Output is scrubbed of this machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

BYTES=100000000   # 100 MB
PRODUCTS=1000000  # one million multiply-accumulates
M0="$ROOT/spike/m0/target/release/m0"

# On macOS, /usr/bin/time -l also prints the peak memory footprint, which counts compressed pages.
if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

# Everything printed is also kept in a log, which model/m0_sp1.py reads at the end to derive
# per-byte costs and projections from this run's own RESULT lines.
LOG="$(mktemp "${TMPDIR:-/tmp}/m0-exit-test.XXXXXX")"
trap 'rm -f "$LOG"' EXIT
out() { scrub | sed -e "s#$LOG#<log of this run>#g" | tee -a "$LOG"; }

say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
run_timed() {
  printf '$ %s\n' "$*" | out
  ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | grep -E 'RESULT|MISMATCH|check:|syscalls:|opcodes:|maximum resident|peak memory footprint' | out
}

say "Machine"
case "$(uname -s)" in
  Darwin)
    run sysctl -n machdep.cpu.brand_string   # processor
    run sysctl -n hw.ncpu                    # cores
    run sysctl -n hw.memsize                 # memory, bytes
    run sw_vers -productVersion              # macOS version
    ;;
  Linux)
    run nproc                                # cores
    run grep MemTotal /proc/meminfo          # memory
    ;;
esac
run uname -srm

say "Tool versions"
run rustc --version
run cargo --version
run cargo prove --version
run rustc +succinct --version
if [ -n "${PROTOC:-}" ]; then run "$PROTOC" --version; else run protoc --version; fi
run python3 --version

say "Build host and guests"
printf '$ (cd spike/m0 && cargo build --release)\n' | out
(cd spike/m0 && cargo build --release 2>&1) | grep -E '^(warning: m0-host|error|    Finished)' | out

say "Trivial guest: start-up only"
run "$M0" io none 0

say "100 MB input: read only, read and sum, read and hash, read, sum and hash (gas estimation on)"
for mode in read sum hash both; do run_timed "$M0" io "$mode" "$BYTES"; done

say "The same with gas estimation off (bare executor; no cycle count is reported in this mode)"
for mode in read sum hash both; do run_timed "$M0" io "$mode" "$BYTES" --no-gas; done

say "Hint: an honest hint is accepted, a wrong one is rejected"
run "$M0" hint
run "$M0" hint --bad

say "Field 2^61 - 1: cycles per multiply-accumulate over $PRODUCTS products"
run "$M0" field "$PRODUCTS"

say "Derived figures, computed from the RESULT lines above"
run python3 -I model/m0_sp1.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
printf '\nM0 EXIT TEST PASSED\n' | out
