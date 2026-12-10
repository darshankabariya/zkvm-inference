#!/usr/bin/env bash
# Exit test of milestone M19 (plan/ROADMAP.md, item 14; docs/07-stage4-build-b.md, section 12): GPT-2 124M's full
# request with build B on the laptop's CPU. The request tests/requests/gpt2-512x512.txt, a prompt of 512 tokens and
# the integer model's greedy reply of 512, with every operation of SPEC-0003, proved by the CPU prover of
# crates/tensor/model-prove with the request's cells and the products' outputs in files mapped into memory, and
# verified natively (crates/tensor/model) and as SP1's guest (crates/tensor-model-guest) in SP1's executor with gas
# estimation on. Beside it, M18's request of 16 + 16 tokens at a piece that cuts the logits across lookup
# arguments, and the tamper cases there. 0 GPU-hours. No SP1 proof is made: the exit test of items 14 and 15 without
# SP1's proof, as the note's section 12 has it for M19.
#
# Run from anywhere:   scripts/m19-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up" (SP1's toolchain 6.10.0 and protoc), and scripts/m1-setup.sh, which
#                      makes the integer weights file out/gpt2-int.bin. The proofs, claims and logs go to out/m19/,
#                      and the prover's mapped files (about 32 GB, removed once mapped, gone when it ends) to
#                      out/m19/store/; git ignores both.
# Run time and memory: RUN_TIME
#
# In order: the machine and the tools; the build and the tests of crates/tensor (the slice's, the block's and the
# whole model's prover and verifier, no SP1); the build of crates/tensor-host, which builds the three guest programs
# through its build.rs, and its tests; the three guest programs, each with its size, SHA-256 and verifying key; the
# whole model laid out at each number of positions; R of the whole weights file (since milestone M28 made by streaming
# and saved beside the weights file, where the requests read it); then:
#   1. the control: M15's slice at 1,024 positions, its data and its proof, as M15's exit test makes them, just
#      before the full request on the same machine;
#   2. the full request at lookup arguments of at most 2^FULL_PIECE lookups (the piece): the witness from the integer
#      model, its residual stream and logits equal to crates/model's and its reply to the request file's; the proof;
#      the claim; the verifier natively; the swap-outs of the machine before and after, and the prover's peak memory;
#   3. the full request's verifier as SP1's guest, stage after stage, exit code 0, public values the claim, C and the
#      model's sizes (since milestone M28, the SHA-256 of the model's description, descriptions/gpt2-124m.txt, which
#      the guest reads), and its gas;
#   4. M18's request (tests/requests/gpt2-16x16.txt) at a piece of 2^SMALL_PIECE, where the logits' lookups are cut
#      across arguments: the proof, the verifier natively and as SP1's guest;
#   5. the tamper cases at that piece, natively and in the guest, each refused with exit code 1, no public values,
#      and its message and file word for word;
#   6. the derived figures: model/m19_full.py on the RESULT lines of this run.
#
# No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were
# not tried. Output is scrubbed of this machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

WEIGHTS=out/gpt2-int.bin
FULL=tests/requests/gpt2-512x512.txt
SMALL=tests/requests/gpt2-16x16.txt
# The full request's piece: 2^25, the smallest that holds it, since its largest lookup has 2^25 leaves. At the plan's
# 2^26 the run of 8 Dec 2026 ended with the machine's swap-outs 8 pages above where they began, and the plan's remedy
# for swapping is a smaller piece (research/log.md, 8 Dec 2026).
FULL_PIECE=25
SMALL_PIECE=22
# The control, as scripts/m15-exit-test.sh makes it.
TOKENS=tests/prompts/long.tokens.txt
SEQUENCE=long1024
TENSOR="$ROOT/crates/tensor-host/target/release/tensor"
OUT=out/m19
STORE="$OUT/store"
if [ ! -f "$WEIGHTS" ]; then
  echo "missing: $WEIGHTS (run scripts/m1-setup.sh)" >&2
  exit 1
fi
mkdir -p "$OUT" "$STORE"

# On macOS, /usr/bin/time -l also prints the peak memory footprint, which counts compressed pages.
if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

# Everything printed is also kept in a log, which model/m19_full.py reads at the end.
LOG="$(mktemp "${TMPDIR:-/tmp}/m19-exit-test.XXXXXX")"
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
    printf 'RESULT swapouts run=%s when=%s pages=%s\n' "$1" "$2" "$(vm_stat | awk '/^Swapouts/ {gsub(/\./, "", $2); print $2}')" | out
  fi
}
# What the machine leaves free before the full request (macOS): pages free, inactive and speculative, and the swap
# in use, which the note's section 12 asks the record to read.
free_memory() {
  if [ "$(uname -s)" = "Darwin" ]; then
    printf 'RESULT free run=%s pages_free=%s pages_inactive=%s pages_speculative=%s swap_used="%s"\n' "$1" \
      "$(vm_stat | awk '/^Pages free/ {gsub(/\./, "", $3); print $3}')" \
      "$(vm_stat | awk '/^Pages inactive/ {gsub(/\./, "", $3); print $3}')" \
      "$(vm_stat | awk '/^Pages speculative/ {gsub(/\./, "", $3); print $3}')" \
      "$(sysctl -n vm.swapusage | sed -e 's/.*used = \([0-9.]*M\).*/\1/')" | out
  fi
}
# The request at a piece: its proof, its claim, and their check, then the guest stage after stage.
request() {
  local file="$1" piece="$2" t="$3" reply="$4" store="${5:-}"
  local name="$OUT/request-$t-$piece"
  swapouts "request$t" before
  timed "$TENSOR" model-prove "$WEIGHTS" "$file" "$piece" "$name.proof" "$name.claim" ${store:+"$store"}
  swapouts "request$t" after
  if ! grep -q "RESULT model_claim T=$t piece=$piece accepted=yes reply_equal_request=yes reply_tokens=$reply outputs_equal_crates_model=yes R=$R " "$LOG"; then
    echo "the proof of $file at a piece of 2^$piece is not accepted, or not for the R computed from the weights file" >&2
    exit 1
  fi
}

say "Machine"
case "$(uname -s)" in
  Darwin)
    run sysctl -n machdep.cpu.brand_string   # processor
    run sysctl -n hw.ncpu                    # cores
    run sysctl -n hw.memsize                 # memory, bytes
    run sw_vers -productVersion              # macOS version
    run sysctl -n vm.pagesize                # bytes of a page, for the swap-outs and the free memory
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
FILES=(crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-model-guest crates/tensor-host
       descriptions/gpt2-124m.txt model/m19_full.py scripts/m19-exit-test.sh)
printf '$ git status --porcelain -- %s\n' "${FILES[*]}" | out
DIRTY="$(git status --porcelain -- "${FILES[@]}")"
if [ -z "$DIRTY" ]; then
  printf '(no line: these files are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit)\n' "$DIRTY" | out
fi
if command -v sha256sum >/dev/null 2>&1; then run sha256sum "$WEIGHTS" "$FULL" "$SMALL"; else run shasum -a 256 "$WEIGHTS" "$FULL" "$SMALL"; fi

say "Build crates/tensor: the slice's, the block's and the whole model's prover and verifier, no SP1"
printf '$ (cd crates/tensor && cargo build --release --locked)\n' | out
(cd crates/tensor && cargo build --release --locked 2>&1) | grep -E '^(warning|error)|^    Finished' | out

say "Tests of crates/tensor: the slice's; the block's; the whole model's on synth-a and synth-b, its witness equal to" \
  "crates/model's, verified at the smallest piece, which cuts domains across arguments, and at the piece of the" \
  "tables' sides, a changed word at each place refused, the tamper cases refused natively, and the mapped store and" \
  "the streamed batching giving the proof made in memory"
printf '$ (cd crates/tensor && cargo test --release --locked)\n' | out
(cd crates/tensor && cargo test --release --locked 2>&1) | grep -E '^test |^test result|panicked' | out

say "Build crates/tensor-host, and the guest programs crates/tensor-guest, crates/tensor-full-guest and" \
  "crates/tensor-model-guest through its build.rs"
printf '$ (cd crates/tensor-host && cargo build --release --locked)\n' | out
(cd crates/tensor-host && cargo build --release --locked 2>&1) | grep -E '^(warning|error)|^    Finished' | out

say "Tests of crates/tensor-host: the slice's guest (M15); the block's guest (M17); the whole model's guest on" \
  "synth-b at its smallest piece, accepted, and each tamper case refused in it for its reason"
printf '$ (cd crates/tensor-host && cargo test --release --locked)\n' | out
(cd crates/tensor-host && cargo test --release --locked 2>&1) | grep -E '^test |^test result|panicked' | out

say "The guest programs: the slice's, as M15's record after Q35 has it; the block's, as M17's record has it; and the" \
  "whole model's, a program of its own with its own key"
run "$TENSOR" program
run "$TENSOR" block-program
run "$TENSOR" model-program

say "GPT-2 124M laid out at each number of positions, half of them the reply, without a witness"
run "$TENSOR" model-sizes

say "R of the whole weights file: the file checked by crates/model, every array laid out, committed"
timed "$TENSOR" model-root "$WEIGHTS"
R="$(grep -o "RESULT model_root R=[0-9a-f]*" "$LOG" | tail -1 | cut -d= -f2)"

say "Step 1, the control: M15's slice at 1,024 positions, its data and its proof"
run "$TENSOR" data "$WEIGHTS" "$TOKENS" "$SEQUENCE" 10 "$OUT/slice-1024.bin"
swapouts control before
timed "$TENSOR" prove "$OUT/slice-1024.bin" "$OUT/slice-proof-1024.bin"
swapouts control after

say "Step 2, the full request at a piece of 2^$FULL_PIECE: the witness from the integer model, R, the proof, the" \
  "claim, the verifier natively; the cells and the products' outputs in files of $STORE, mapped into memory"
free_memory request1024
request "$FULL" "$FULL_PIECE" 1024 512 "$STORE"

say "Step 3, the full request's verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on"
run "$TENSOR" model-guest "$WEIGHTS" "$OUT/request-1024-$FULL_PIECE.claim" "$OUT/request-1024-$FULL_PIECE.proof"

say "Step 4, M18's request at a piece of 2^$SMALL_PIECE, where the logits' lookups are cut across arguments: the" \
  "proof, the verifier natively and as SP1's guest"
request "$SMALL" "$SMALL_PIECE" 32 16
run "$TENSOR" model-guest "$WEIGHTS" "$OUT/request-32-$SMALL_PIECE.claim" "$OUT/request-32-$SMALL_PIECE.proof"

say "Step 5: the tamper cases at a piece of 2^$SMALL_PIECE, natively and in the guest"
run "$TENSOR" model-tamper "$WEIGHTS" "$SMALL" "$SMALL_PIECE"

say "Step 6: the derived figures, from the RESULT lines above"
run python3 -I model/m19_full.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
