#!/usr/bin/env bash
# Exit test of milestone M17 (plan/ROADMAP.md, item 14; docs/07-stage4-build-b.md, section 12): one block of
# GPT-2 124M with build B. Block 0, on the first 16 and the first 128 tokens of the request
# tests/requests/gpt2-512x512.txt, with every operation of SPEC-0003 that a block has, proved by the CPU prover of
# crates/tensor/full-prove and verified natively (crates/tensor/full) and as SP1's guest (crates/tensor-full-guest)
# in SP1's executor with gas estimation on. 0 GPU-hours. No SP1 proof is made.
#
# Run from anywhere:   scripts/m17-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up" (SP1's toolchain 6.10.0 and protoc), and scripts/m1-setup.sh, which
#                      makes the integer weights file out/gpt2-int.bin. The proofs and logs go to out/m17/, which
#                      git ignores.
# Run time and memory: about 4 minutes once built, on the laptop of the record (research/runs/M17-block.md); the
#                      prover's peak at 128 positions is 8.4 GB resident. 128 positions is the largest this prover
#                      (which holds the whole proof at once) proves on that laptop with no swap-out; the record says
#                      why.
#
# In order: the machine and the tools; the build and the tests of crates/tensor (the slice's and the block's
# prover and verifier, no SP1); the build of crates/tensor-host, which builds both guest programs through its
# build.rs, and its tests (the slice's guest as M15 recorded it, and the block's guest on synthetic data); the
# two guest programs, each with its size, SHA-256 and verifying key; the block laid out at each number of
# positions; R of block 0 from the weights file; then:
#   1. at 16 and at 128 positions: the witness from the integer model's forward pass, its outputs equal to
#      crates/model's; R; the proof; the verifier natively; the swap-outs of the machine before and after;
#   2. the verifier as SP1's guest, stage after stage, exit code 0, public values the sizes, R and C;
#   3. the tamper cases at 16 positions, natively and in the guest, each refused with exit code 1, no public
#      values, and its message and file word for word;
#   4. the derived figures: model/m17_block.py on the RESULT lines of this run (the gas of the zero-checks
#      beside the price of section 4).
#
# No security claim: a refused tamper case shows that this change was refused, and nothing about changes that
# were not tried. Output is scrubbed of this machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

WEIGHTS=out/gpt2-int.bin
REQUEST=tests/requests/gpt2-512x512.txt
BLOCK=0
TENSOR="$ROOT/crates/tensor-host/target/release/tensor"
OUT=out/m17
if [ ! -f "$WEIGHTS" ]; then
  echo "missing: $WEIGHTS (run scripts/m1-setup.sh)" >&2
  exit 1
fi
mkdir -p "$OUT"

# On macOS, /usr/bin/time -l also prints the peak memory footprint, which counts compressed pages.
if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

# Everything printed is also kept in a log, which model/m17_block.py reads at the end.
LOG="$(mktemp "${TMPDIR:-/tmp}/m17-exit-test.XXXXXX")"
trap 'rm -f "$LOG"' EXIT
out() { scrub | sed -e "s#$LOG#<log of this run>#g" | tee -a "$LOG"; }

say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
# The lines of /usr/bin/time other than the time, the peak memory and the process's swaps are left out.
RUSAGE='^ +[0-9]+  (average|page|block|messages|signals|voluntary|involuntary|instructions|cycles)'
timed() { printf '$ %s\n' "$*" | out; ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out; }
# The machine's pages swapped out since it started (macOS; none elsewhere).
swapouts() {
  if [ "$(uname -s)" = "Darwin" ]; then
    printf 'RESULT swapouts T=%s when=%s pages=%s\n' "$1" "$2" "$(vm_stat | awk '/^Swapouts/ {gsub(/\./, "", $2); print $2}')" | out
  fi
}

say "Machine"
case "$(uname -s)" in
  Darwin)
    run sysctl -n machdep.cpu.brand_string   # processor
    run sysctl -n hw.ncpu                    # cores
    run sysctl -n hw.memsize                 # memory, bytes
    run sw_vers -productVersion              # macOS version
    run sysctl -n vm.pagesize                # bytes of a page, for the swap-outs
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
FILES=(crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-host model/m17_block.py
       scripts/m17-exit-test.sh)
printf '$ git status --porcelain -- %s\n' "${FILES[*]}" | out
DIRTY="$(git status --porcelain -- "${FILES[@]}")"
if [ -z "$DIRTY" ]; then
  printf '(no line: these files are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit)\n' "$DIRTY" | out
fi
if command -v sha256sum >/dev/null 2>&1; then run sha256sum "$WEIGHTS" "$REQUEST"; else run shasum -a 256 "$WEIGHTS" "$REQUEST"; fi

say "Build crates/tensor: the slice's and the block's prover and verifier, no SP1"
printf '$ (cd crates/tensor && cargo build --release --locked)\n' | out
(cd crates/tensor && cargo build --release --locked 2>&1) | grep -E '^(warning|error)|^    Finished' | out

say "Tests of crates/tensor: the slice's; the block's on synth-a and synth-b, its outputs equal to crates/model's," \
  "verified, a changed word at each place refused, and the tamper cases refused natively"
printf '$ (cd crates/tensor && cargo test --release --locked)\n' | out
(cd crates/tensor && cargo test --release --locked 2>&1) | grep -E '^test |^test result|panicked' | out

say "Build crates/tensor-host, and the guest programs crates/tensor-guest and crates/tensor-full-guest through its build.rs"
printf '$ (cd crates/tensor-host && cargo build --release --locked)\n' | out
(cd crates/tensor-host && cargo build --release --locked 2>&1) | grep -E '^(warning|error)|^    Finished' | out

say "Tests of crates/tensor-host: the slice's guest (M15); the block's guest on synth-b, accepted, and each tamper" \
  "case refused in it for its reason"
printf '$ (cd crates/tensor-host && cargo test --release --locked)\n' | out
(cd crates/tensor-host && cargo test --release --locked 2>&1) | grep -E '^test |^test result|panicked' | out

say "The guest programs: the slice's, as M15's record after Q35 has it, and the block's, a program of its own with its own key"
run "$TENSOR" program
run "$TENSOR" block-program

say "The block laid out at each number of positions, without a witness"
run "$TENSOR" block-sizes

say "R of block $BLOCK from the weights file: the file checked by crates/model, the block's arrays laid out, committed"
run "$TENSOR" block-root "$WEIGHTS" "$BLOCK"
R="$(grep -o "RESULT block_root block=$BLOCK R=[0-9a-f]*" "$LOG" | tail -1 | cut -d= -f3)"

for LOG_T in 4 7; do
  T=$((1 << LOG_T))
  say "Step 1 at $T positions: the witness from the integer model, R, the proof, the verifier natively"
  swapouts "$T" before
  timed "$TENSOR" block-prove "$WEIGHTS" "$REQUEST" "$BLOCK" "$LOG_T" "$OUT/block$BLOCK-$T.proof"
  swapouts "$T" after
  if ! grep -q "RESULT block_claim T=$T accepted=yes outputs_equal_crates_model=yes R=$R " "$LOG"; then
    echo "the proof at $T positions is not accepted, or not for the R computed from the weights file" >&2
    exit 1
  fi

  say "Step 2 at $T positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on"
  run "$TENSOR" block-guest "$WEIGHTS" "$R" "$OUT/block$BLOCK-$T.proof"
done

say "Step 3: the tamper cases at 16 positions, natively and in the guest"
run "$TENSOR" block-tamper "$WEIGHTS" "$REQUEST" "$BLOCK" 4

say "Step 4: the derived figures, from the RESULT lines above"
run python3 -I model/m17_block.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
