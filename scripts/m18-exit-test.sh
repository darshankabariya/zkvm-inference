#!/usr/bin/env bash
# Exit test of milestone M18 (plan/ROADMAP.md, item 14; docs/07-stage4-build-b.md, section 12): a whole request of
# GPT-2 124M with build B. The request tests/requests/gpt2-16x16.txt, a prompt of 16 tokens and the integer model's
# greedy reply of 16, with every operation of SPEC-0003 from the embedding to the arg-max (the 12 blocks, the final
# LayerNorm, the head), proved by the CPU prover of crates/tensor/model-prove and verified natively
# (crates/tensor/model) and as SP1's guest (crates/tensor-model-guest) in SP1's executor with gas estimation on.
# 0 GPU-hours. No SP1 proof is made.
#
# Since milestone M19 this script gives its record only at M18's commit (6e53dfc): M19's tamper cases need a domain
# cut across lookup arguments, which a piece of 2^24 does not cut at 16 + 16 tokens, and scripts/m19-exit-test.sh
# proves this request again at a piece of 2^22, beside the full request (research/log.md, 8 Dec 2026).
#
# Run from anywhere:   scripts/m18-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up" (SP1's toolchain 6.10.0 and protoc), and scripts/m1-setup.sh, which
#                      makes the integer weights file out/gpt2-int.bin. The proofs, claims and logs go to out/m18/,
#                      which git ignores.
# Run time and memory: about 20 minutes once built, on the laptop of the record (research/runs/M18-model.md: 1,202 s),
#                      most of it the tamper cases' proofs and guest runs (747 s); the prover's peak resident memory
#                      there was 8.21 GB, at a piece of 2^26.
#
# In order: the machine and the tools; the build and the tests of crates/tensor (the slice's, the block's and the
# whole model's prover and verifier, no SP1); the build of crates/tensor-host, which builds the three guest programs
# through its build.rs, and its tests; the three guest programs, each with its size, SHA-256 and verifying key; the
# whole model laid out at each number of positions; R of the whole weights file; then:
#   1. the control: M15's slice at 1,024 positions, its data and its proof, as M15's exit test makes them, just
#      before the request's proofs on the same machine;
#   2. at lookup arguments of at most 2^24 and of at most 2^26 lookups (the piece): the witness from the integer
#      model, its residual stream and logits equal to crates/model's and its reply to the request file's; R; the
#      proof; the claim; the verifier natively; the swap-outs of the machine before and after;
#   3. at each piece: the verifier as SP1's guest, stage after stage, exit code 0, public values the claim, C and the
#      model's sizes;
#   4. the tamper cases at the piece of 2^24, natively and in the guest, each refused with exit code 1, no public
#      values, and its message and file word for word;
#   5. the derived figures: model/m18_model.py on the RESULT lines of this run.
#
# No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were
# not tried. Output is scrubbed of this machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

WEIGHTS=out/gpt2-int.bin
REQUEST=tests/requests/gpt2-16x16.txt
PIECES=(24 26)
TAMPER_PIECE=24
# The control, as scripts/m15-exit-test.sh makes it.
TOKENS=tests/prompts/long.tokens.txt
SEQUENCE=long1024
TENSOR="$ROOT/crates/tensor-host/target/release/tensor"
OUT=out/m18
if [ ! -f "$WEIGHTS" ]; then
  echo "missing: $WEIGHTS (run scripts/m1-setup.sh)" >&2
  exit 1
fi
mkdir -p "$OUT"

# On macOS, /usr/bin/time -l also prints the peak memory footprint, which counts compressed pages.
if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

# Everything printed is also kept in a log, which model/m18_model.py reads at the end.
LOG="$(mktemp "${TMPDIR:-/tmp}/m18-exit-test.XXXXXX")"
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
FILES=(crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-model-guest crates/tensor-host
       model/m18_model.py scripts/m18-exit-test.sh)
printf '$ git status --porcelain -- %s\n' "${FILES[*]}" | out
DIRTY="$(git status --porcelain -- "${FILES[@]}")"
if [ -z "$DIRTY" ]; then
  printf '(no line: these files are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit)\n' "$DIRTY" | out
fi
if command -v sha256sum >/dev/null 2>&1; then run sha256sum "$WEIGHTS" "$REQUEST"; else run shasum -a 256 "$WEIGHTS" "$REQUEST"; fi

say "Build crates/tensor: the slice's, the block's and the whole model's prover and verifier, no SP1"
printf '$ (cd crates/tensor && cargo build --release --locked)\n' | out
(cd crates/tensor && cargo build --release --locked 2>&1) | grep -E '^(warning|error)|^    Finished' | out

say "Tests of crates/tensor: the slice's; the block's; the whole model's on synth-a and synth-b, its witness equal to" \
  "crates/model's, verified, a changed word at each place refused, and the tamper cases refused natively"
printf '$ (cd crates/tensor && cargo test --release --locked)\n' | out
(cd crates/tensor && cargo test --release --locked 2>&1) | grep -E '^test |^test result|panicked' | out

say "Build crates/tensor-host, and the guest programs crates/tensor-guest, crates/tensor-full-guest and" \
  "crates/tensor-model-guest through its build.rs"
printf '$ (cd crates/tensor-host && cargo build --release --locked)\n' | out
(cd crates/tensor-host && cargo build --release --locked 2>&1) | grep -E '^(warning|error)|^    Finished' | out

say "Tests of crates/tensor-host: the slice's guest (M15); the block's guest (M17); the whole model's guest on" \
  "synth-b, accepted, and each tamper case refused in it for its reason"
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

for PIECE in "${PIECES[@]}"; do
  say "Step 2 at a piece of 2^$PIECE: the witness from the integer model, R, the proof, the claim, the verifier natively"
  swapouts "piece$PIECE" before
  timed "$TENSOR" model-prove "$WEIGHTS" "$REQUEST" "$PIECE" "$OUT/request-$PIECE.proof" "$OUT/request-$PIECE.claim"
  swapouts "piece$PIECE" after
  if ! grep -q "RESULT model_claim T=32 piece=$PIECE accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=$R " "$LOG"; then
    echo "the proof at a piece of 2^$PIECE is not accepted, or not for the R computed from the weights file" >&2
    exit 1
  fi

  say "Step 3 at a piece of 2^$PIECE: the verifier as SP1's guest, stage after stage, in SP1's executor with gas" \
    "estimation on"
  run "$TENSOR" model-guest "$WEIGHTS" "$OUT/request-$PIECE.claim" "$OUT/request-$PIECE.proof"
done

say "Step 4: the tamper cases at a piece of 2^$TAMPER_PIECE, natively and in the guest"
run "$TENSOR" model-tamper "$WEIGHTS" "$REQUEST" "$TAMPER_PIECE"

say "Step 5: the derived figures, from the RESULT lines above"
run python3 -I model/m18_model.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
