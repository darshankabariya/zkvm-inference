#!/usr/bin/env bash
# Milestone M13, step 3 (plan/BUILD-PLAN.md, "Milestone M13"): the check with its sums through SP1's
# 256-bit multiply-add, `syscall_uint256_mul_with_carry` of SP1 6.10.0, measured in SP1's executor beside
# the recorded programs of milestone M12. Nothing is proved, and neither variant is ever a recorded
# program: both are builds of the guests with a feature (crates/check/src/wide.rs; the features
# sums-uint256 and sums-uint256-selftest of crates/guest and crates/guest-gemma3).
#
#   scripts/m13-runs.sh [gpt2|gemma3|both] [16x16] [512x512]
#
# In order:
#   1. builds crates/sp1 as the tree has it and prints the PROGRAM lines of the recorded programs;
#   2. builds it with both guests' feature sums-uint256-selftest, in which every sum of the check is made
#      by SP1's operation and by the loop of crates/check/src/field.rs and the two are required to be the
#      same integer, the guest stopping at the first that is not; runs the guests' tests on the synthetic
#      models with it; keeps a copy of the command in out/m13/variant;
#   3. the same with the feature sums-uint256: the sums by SP1's operation alone, the program measured;
#   4. builds the recorded programs again and requires their PROGRAM lines to be those of step 1 and of
#      crates/verifier/program.txt and crates/verifier-gemma3/program.txt, with the tests that hold them;
#   5. for each model and request: the hints (intgpt2 witness), then in SP1's executor, with gas, the
#      recorded program, the self-test and the variant, each on the same hints.
#
# Prerequisites: scripts/m1-setup.sh and scripts/m10-setup.sh (the two weights files), the SP1 toolchain.
# Run time on the development machine: about an hour for both models and both requests (most of it the
# requests of 512 + 512 tokens, three runs each); memory: as the runs of M12, up to about 20 GB for the
# full request of Gemma 3 270M. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
# (https://ai.google.dev/gemma/terms); scripts/m10-setup.sh downloads it, and whoever runs it is bound by them.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

OUT=out/m13
DIR="$OUT/variant"
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
SELFTEST="$DIR/intgpt2-sp1-selftest"
VARIANT="$DIR/intgpt2-sp1-sums-uint256"
mkdir -p "$DIR"

MODELS="gpt2 gemma3"
case "${1:-both}" in
  both) if [ "$#" -gt 0 ]; then shift; fi ;;
  gpt2|gemma3) MODELS="$1"; shift ;;
  *) echo "usage: scripts/m13-runs.sh [gpt2|gemma3|both] [16x16] [512x512]" >&2; exit 2 ;;
esac
SIZES="${*:-16x16 512x512}"
for s in $SIZES; do
  case "$s" in 16x16|512x512) ;; *) echo "unknown request size $s" >&2; exit 2 ;; esac
done

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi
say() { printf '\n## %s\n' "$*"; }
run() { printf '$ %s\n' "$*" | scrub; bash -c "set -o pipefail; $*" 2>&1 | scrub; }
run_timed() {
  local keep="$1"; shift
  printf '$ %s\n' "$*" | scrub
  ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | grep -E "$keep" | scrub
}
KEEP='RESULT|REGION|SYSCALL|MISMATCH|REJECTED|panic|check:|guest|committed:|^hints |CHECKED|ACCEPTED|maximum resident|peak memory footprint| real '
TESTS="--test guest --test tamper --test batch"
GEMMA_TESTS="both_modes each_guest every_tamper a_seeded the_inputs"

weights_of() {
  case "$1" in
    gpt2) require_m1_setup >&2; echo "$M1_WEIGHTS" ;;
    gemma3) echo "out/gemma3-int.bin" ;;
  esac
}

build() {   # build FEATURES: crates/sp1 with both guests built with FEATURES (empty: the recorded programs)
  run "(cd crates/sp1 && INTGPT2_GUEST_FEATURES=$1 INTGEMMA3_GUEST_FEATURES=$1 cargo build --release 2>&1 | grep -E '^(error|    Finished)')"
}

guest_tests() {   # guest_tests FEATURES: the guests' tests on the synthetic models, with that build
  run "(cd crates/sp1 && INTGPT2_GUEST_FEATURES=$1 INTGEMMA3_GUEST_FEATURES=$1 cargo test --release --no-fail-fast $TESTS 2>&1 | grep -E '^test result|^test .*FAILED|panicked')"
  run "(cd crates/sp1 && INTGPT2_GUEST_FEATURES=$1 INTGEMMA3_GUEST_FEATURES=$1 cargo test --release --no-fail-fast --test gemma3 -- $GEMMA_TESTS 2>&1 | grep -E '^test result|^test .*FAILED|panicked')"
}

START=$SECONDS
cargo build --release 2>&1 | grep -E '^(error|    Finished)' | scrub

say "1. The recorded programs of this tree, before"
build ""
run "$SP1 program | tee $DIR/recorded-gpt2-before.txt"
run "$SP1 program --arch gemma3 | tee $DIR/recorded-gemma3-before.txt"
run "git rev-parse HEAD"
run "git status --short | head -20"

say "2. The self-test: both guests with the feature sums-uint256-selftest, every sum by SP1's 256-bit multiply-add and by the loop, required equal"
build sums-uint256-selftest
run "cp $SP1 $SELFTEST"
run "$SELFTEST program"
run "$SELFTEST program --arch gemma3"
say "2. The self-test on the synthetic models: the tests of the guests, in SP1's executor"
guest_tests sums-uint256-selftest

say "3. The variant: both guests with the feature sums-uint256, every sum by SP1's 256-bit multiply-add"
build sums-uint256
run "cp $SP1 $VARIANT"
run "cp crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest $DIR/intgpt2-guest-sums-uint256"
run "cp crates/guest-gemma3/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgemma3-guest $DIR/intgemma3-guest-sums-uint256"
run "shasum -a 256 $DIR/intgpt2-guest-sums-uint256 $DIR/intgemma3-guest-sums-uint256"
run "$VARIANT program"
run "$VARIANT program --arch gemma3"
say "3. The variant on the synthetic models: the tests of the guests, in SP1's executor"
guest_tests sums-uint256

say "4. The recorded programs built again: their PROGRAM lines must be those of step 1 and of the program.txt files"
build ""
run "$SP1 program | tee $DIR/recorded-gpt2-after.txt"
run "$SP1 program --arch gemma3 | tee $DIR/recorded-gemma3-after.txt"
for arch in gpt2 gemma3; do
  if ! cmp -s "$DIR/recorded-$arch-before.txt" "$DIR/recorded-$arch-after.txt"; then
    echo "MISMATCH: the recorded program of $arch did not come back" >&2
    exit 1
  fi
done
want_gpt2="$(sed -n 's/^elf_sha256 //p' crates/verifier/program.txt)"
want_gemma3="$(sed -n 's/^elf_sha256 //p' crates/verifier-gemma3/program.txt)"
grep -q "sha256=$want_gpt2\$" "$DIR/recorded-gpt2-after.txt" || { echo "MISMATCH: crates/verifier/program.txt" >&2; exit 1; }
grep -q "sha256=$want_gemma3\$" "$DIR/recorded-gemma3-after.txt" || { echo "MISMATCH: crates/verifier-gemma3/program.txt" >&2; exit 1; }
echo "IDENTICAL: both recorded programs are built again, and they are the programs of the program.txt files"
run "(cd crates/sp1 && cargo test --release --test program --test gemma3 2>&1 | grep -E '^test result|^test .*FAILED|panicked')"

for model in $MODELS; do
  W="$(weights_of "$model")"
  [ -f "$W" ] || { echo "$W is missing: run scripts/m1-setup.sh or scripts/m10-setup.sh" >&2; exit 1; }
  for size in $SIZES; do
    R="tests/requests/$model-$size.txt"
    H="$OUT/hints-$model-$size.bin"
    say "5. The hints of $model, $size: $R"
    run "$INT witness --weights $W --request $R --out $H"
    for what in recorded selftest uint256; do
      case "$what" in
        recorded) BIN="$SP1" ;;
        selftest) BIN="$SELFTEST" ;;
        uint256) BIN="$VARIANT" ;;
      esac
      say "Mode checked, $model-$what-$size: $R"
      run_timed "$KEEP" "$BIN" execute --weights "$W" --request "$R" --mode checked --hints "$H"
    done
  done
done

printf '\nwall time of this script: %d s\n' "$((SECONDS - START))"
