#!/usr/bin/env bash
# Milestone M7 (plan/BUILD-PLAN.md, "Milestones M7 and M8"), change 1: the second candidate for the
# digest of the hints that decision D-011 asks M7 to measure beside SP1's Poseidon2, Keccak-256
# through SP1's Keccak precompile. Builds the variant of the guest with the feature hints-keccak
# (crates/guest/Cargo.toml; crates/sp1/build.rs reads INTGPT2_GUEST_FEATURES), keeps a copy of the
# command built with it under out/m7/keccak, builds the recorded program again and checks that its
# PROGRAM line is back, then runs the variant in SP1's executor on the requests of 16 + 16 and
# 512 + 512 tokens, as scripts/m7-runs.sh runs the recorded program. Everything but the digest of
# the hints is the program of the same commit, so the difference in gas between the two is the
# difference between the two digests. The variant is never the program of
# crates/verifier/program.txt, and nothing is proved. Its output is in research/runs/M7-exit-test.md.
#
# Run from anywhere:   scripts/m7-keccak.sh
# Prerequisites:       as scripts/m7-runs.sh, which must have run first at the same commit: the
#                      hints are read from out/m7.
# Run time and memory: two builds of crates/sp1 (about a minute each once its dependencies are
#                      built), then about 5 minutes of runs; memory as scripts/m7-runs.sh.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m1_setup

W="$M1_WEIGHTS"
OUT=out/m7
DIR="$OUT/keccak"
SP1=crates/sp1/target/release/intgpt2-sp1
mkdir -p "$DIR"
for size in 16x16 512x512; do
  [ -f "$OUT/hints-$size.bin" ] || { echo "missing: $OUT/hints-$size.bin (run scripts/m7-runs.sh first)" >&2; exit 1; }
done

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi
say() { printf '\n## %s\n' "$*"; }
run() { printf '$ %s\n' "$*" | scrub; bash -c "set -o pipefail; $*" 2>&1 | scrub; }
run_timed() {
  local keep="$1"; shift
  printf '$ %s\n' "$*" | scrub
  ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | grep -E "$keep" | scrub
}
KEEP='RESULT|REGION hash-hints|SYSCALL|MISMATCH|REJECTED|check:|guest|committed:|maximum resident|peak memory footprint| real '

START=$SECONDS
say "The recorded program of this commit, before"
run "(cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(error|    Finished)')"
run "$SP1 program | tee $DIR/recorded-before.txt"

say "The variant: the same guest with the feature hints-keccak, the digest of the hints by Keccak-256"
run "(cd crates/sp1 && INTGPT2_GUEST_FEATURES=hints-keccak cargo build --release 2>&1 | grep -E '^(error|    Finished)')"
run "cp $SP1 $DIR/intgpt2-sp1-keccak"
run "$DIR/intgpt2-sp1-keccak program"

say "The recorded program built again: its PROGRAM line must be the one before"
run "(cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(error|    Finished)')"
run "$SP1 program | tee $DIR/recorded-after.txt"
if cmp -s "$DIR/recorded-before.txt" "$DIR/recorded-after.txt"; then
  echo "IDENTICAL: the recorded program is built again"
else
  echo "MISMATCH: the recorded program did not come back" >&2
  exit 1
fi

for size in 16x16 512x512; do
  say "The variant, mode checked, request tests/requests/gpt2-$size.txt"
  run_timed "$KEEP" "$DIR/intgpt2-sp1-keccak" execute --weights "$W" --request "tests/requests/gpt2-$size.txt" --mode checked --hints "$OUT/hints-$size.bin"
done

printf '\nwall time of this script: %d s\n' "$((SECONDS - START))"
