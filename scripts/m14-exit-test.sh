#!/usr/bin/env bash
# Exit test of milestone M14 (plan/ROADMAP.md, item 11): the prover gas of the parts of a verifier of a
# tensor-style proof, measured in SP1's executor with gas estimation on, and the gas of verifying a whole
# request derived from them by model/m14_verifier.py. Nothing is proved and no GPU is used.
#
# Run from anywhere:   scripts/m14-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up" (SP1's toolchain 6.10.0 and protoc). No model, no weights file
#                      and no hints: the guest's input is made in the host from a fixed seed.
# Run time and memory: the script prints its own wall time at the end, and the peak memory of the
#                      measurements beside them. The figures of the recorded run are in
#                      research/runs/M14-exit-test.md; the first build of spike/m14 also compiles the SP1 SDK.
#
# In order: the machine and the tools; the build of spike/m14, its own workspace, the guest built by
# host/build.rs; its tests: the three fields against remainders and the schoolbook, the transcripts and the
# Merkle paths, every mode of the guest against the native computation at small sizes, a changed path or
# round refused with exit code 1; the size and SHA-256 of the guest program; the 44 measurements of
# `m14 all`, each a run without the measured thing and one with it, the guest's output checked against the
# native computation (a difference prints MISMATCH and stops the script); then model/m14_verifier.py on the
# RESULT lines of this run.
#
# Output is scrubbed of this machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

M14="$ROOT/spike/m14/target/release/m14"

# On macOS, /usr/bin/time -l also prints the peak memory footprint, which counts compressed pages.
if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

# Everything printed is also kept in a log, which model/m14_verifier.py reads at the end.
LOG="$(mktemp "${TMPDIR:-/tmp}/m14-exit-test.XXXXXX")"
trap 'rm -f "$LOG"' EXIT
out() { scrub | sed -e "s#$LOG#<log of this run>#g" | tee -a "$LOG"; }

say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
# The lines of /usr/bin/time -l other than the peak memory are left out.
RUSAGE='^ +[0-9]+  (average|page|swaps|block|messages|signals|voluntary|involuntary|instructions|cycles)'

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
run python3 --version
run git rev-parse --short HEAD
printf '$ git status --porcelain -- spike/m14 model/m14_verifier.py scripts/m14-exit-test.sh\n' | out
DIRTY="$(git status --porcelain -- spike/m14 model/m14_verifier.py scripts/m14-exit-test.sh)"
if [ -z "$DIRTY" ]; then
  printf '(no line: spike/m14, model/m14_verifier.py and this script are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit)\n' "$DIRTY" | out
fi

say "Build spike/m14: the host, and the guest through host/build.rs"
printf '$ (cd spike/m14 && cargo build --release --locked)\n' | out
(cd spike/m14 && cargo build --release --locked 2>&1) | grep -E '^(warning|error)|^    Finished' | out

say "Tests of spike/m14: the fields, the transcripts and the paths natively; every mode of the guest against the native computation; a changed path or round refused"
printf '$ (cd spike/m14 && cargo test --release --locked)\n' | out
(cd spike/m14 && cargo test --release --locked 2>&1) | grep -E '^test |^test result|panicked' | out

say "The guest program"
run "$M14" program

say "The measurements: each a run without the measured thing and one with it, in SP1's executor with gas estimation on"
printf '$ m14 all\n' | out
${TIME[@]+"${TIME[@]}"} "$M14" all 2>&1 | { grep -Ev "$RUSAGE" || true; } | out
if grep -q MISMATCH "$LOG"; then
  echo "a measurement differs from the native computation" >&2
  exit 1
fi

say "Derived figures, from the RESULT lines above"
run python3 -I model/m14_verifier.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
printf '\nM14 EXIT TEST PASSED\n' | out
