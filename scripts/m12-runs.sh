#!/usr/bin/env bash
# Runs of milestone M12, part A (plan/BUILD-PLAN.md, "Milestone M12"): the checked guests of both
# models in SP1's local executor, with the programs of M12, on what M12 measures:
#
#   one       the tracked request alone, as a batch of one: 16 + 16 and 512 + 512 tokens
#   batch8    eight requests of 16 + 16 tokens in one run (tests/requests/MODEL-16x16.txt and
#             MODEL-16x16-p02.txt to -p08.txt)
#   batch2    two requests of 512 + 512 tokens in one run (MODEL-512x512.txt and MODEL-512x512-b.txt)
#
# For each run: the witness, the native check of the hints, which also compares the two orders of
# the pass over every weight matrix (its line PASS-ORDERS; item 3), and the guest, with its cycles,
# its prover gas, the regions of the cycle tracker and the PROGRAM line of the guest that ran. The
# outputs are in research/runs/M12-exit-test.md, and model/m12_stage2.py reads them there. Not a
# test and not part of scripts/test-all.sh, though a difference between the guest and the native
# forward pass, or a failed check, stops it with a non-zero exit code. Nothing is proved and no GPU
# is used.
#
# Run from anywhere:   scripts/m12-runs.sh                    both models, every run
#                      scripts/m12-runs.sh gpt2               one model
#                      scripts/m12-runs.sh gemma3 one batch8  one model, some of the runs
# Prerequisites:       BUILDING.md, "Set up", scripts/m1-setup.sh and scripts/m10-setup.sh (Gemma 3
#                      270M, under its own terms: BUILDING.md). Builds crates/host and crates/sp1 if
#                      that has not been done.
# Run time and memory: the record has both for each run. The run of two requests of 512 + 512
#                      tokens of the second model needs more memory than the development machine
#                      has; given `batch2` for that model on such a machine, the script says so and
#                      goes on unless M12_FORCE=1 is set.
#
# The memory lines come from /usr/bin/time -l, which only macOS has. Output is scrubbed of this
# machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

OUT=out/m12
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
mkdir -p "$OUT"

MODELS="gpt2 gemma3"
case "${1:-both}" in
  both) ;;
  gpt2|gemma3) MODELS="$1"; shift ;;
  *) echo "usage: scripts/m12-runs.sh [gpt2|gemma3|both] [one] [batch8] [batch2]" >&2; exit 2 ;;
esac
[ "${1:-}" = "both" ] && shift
WHAT="${*:-one batch8 batch2}"
for w in $WHAT; do
  case "$w" in one|batch8|batch2) ;; *) echo "unknown run $w" >&2; exit 2 ;; esac
done

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

say() { printf '\n## %s\n' "$*"; }
run() { printf '$ %s\n' "$*" | scrub; bash -c "set -o pipefail; $*" 2>&1 | scrub; }
run_timed() {
  local keep="$1"; shift
  printf '$ %s\n' "$*" | scrub
  ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | grep -E "$keep" | scrub
}
KEEP='RESULT|REGION|SYSCALL|MISMATCH|REJECTED|check:|guest|committed:|native|^hints |^seed |^checked |CHECKED|PASS-ORDERS|ACCEPTED|maximum resident|peak memory footprint| real '

weights_of() {
  case "$1" in
    gpt2) require_m1_setup >&2; echo "$M1_WEIGHTS" ;;
    gemma3) echo "out/gemma3-int.bin" ;;
  esac
}

# The --request options of a run: one tracked request, or the requests of a batch in their order.
requests_of() {
  local model="$1" what="$2" size="$3" out=""
  case "$what" in
    one) out="--request tests/requests/$model-$size.txt" ;;
    batch8)
      out="--request tests/requests/$model-16x16.txt"
      for i in 02 03 04 05 06 07 08; do out="$out --request tests/requests/$model-16x16-p$i.txt"; done ;;
    batch2) out="--request tests/requests/$model-512x512.txt --request tests/requests/$model-512x512-b.txt" ;;
  esac
  echo "$out"
}

START=$SECONDS
cargo build --release 2>&1 | grep -E '^(error|    Finished)' | scrub
(cd crates/sp1 && cargo build --release 2>&1) | grep -E '^(error|    Finished)' | scrub

say "The guest programs of these runs: the size and SHA-256 of each file, which do not depend on the folder of the checkout"
run "$SP1 program"
run "$SP1 program --arch gemma3"
run "git rev-parse HEAD"
run "git status --short | head -20"

for model in $MODELS; do
  W="$(weights_of "$model")"
  [ -f "$W" ] || { echo "$W is missing: run scripts/m1-setup.sh or scripts/m10-setup.sh" >&2; exit 1; }
  for what in $WHAT; do
    case "$what" in
      one) sizes="16x16 512x512" ;;
      batch8) sizes="16x16" ;;
      batch2) sizes="512x512" ;;
    esac
    for size in $sizes; do
      name="$model-$what-$size"
      if [ "$name" = "gemma3-batch2-512x512" ] && [ "$(uname -s)" = "Darwin" ] && [ "${M12_FORCE:-0}" != 1 ]; then
        say "NOT RUN HERE: $name. Two requests of 512 + 512 tokens of the second model in SP1's executor need more memory than this machine has; one alone has a peak memory footprint of about 20 GB of its 24. M12_FORCE=1 tries it"
        continue
      fi
      requests="$(requests_of "$model" "$what" "$size")"
      hints="$OUT/hints-$name.bin"
      say "Mode checked, $name: $(echo "$requests" | sed 's/--request //g')"
      run "$INT witness --weights $W $requests --out $hints 2>&1"
      # shellcheck disable=SC2086
      run_timed "$KEEP" "$SP1" check --weights "$W" $requests --hints "$hints"
      # shellcheck disable=SC2086
      run_timed "$KEEP" "$SP1" execute --weights "$W" $requests --mode checked --hints "$hints"
    done
  done
done

printf '\nwall time of this script: %d s\n' "$((SECONDS - START))"
