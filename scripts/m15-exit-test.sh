#!/usr/bin/env bash
# Exit test of milestone M15 (plan/ROADMAP.md, item 12; docs/07-stage4-build-b.md, section 8): build B's first
# slice. Product 5 of block 0 of GPT-2 124M, its rounding, clamp and GELU, on 16 and 1,024 positions, proved by
# the CPU prover of crates/tensor and verified natively and as SP1's guest (crates/tensor-guest) in SP1's
# executor with gas estimation on. 0 GPU-hours. No SP1 proof is made: section 8 leaves it out.
#
# Run from anywhere:   scripts/m15-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up" (SP1's toolchain 6.10.0 and protoc), and scripts/m1-setup.sh, which
#                      makes the integer weights file out/gpt2-int.bin. The slice's data, proofs and logs go to
#                      out/m15/, which git ignores: they hold weights of GPT-2.
# Run time and memory: the script prints its own wall time at the end, and the prover's time and peak memory at
#                      each size. The figures of the recorded run are in research/runs/M15-exit-test.md; the
#                      first build of crates/tensor-host also compiles the SP1 SDK.
#
# In order: the machine and the tools; the build and the tests of crates/tensor (the prover and the verifier,
# no SP1); the build of crates/tensor-host, which builds the guest program through its build.rs, and its tests;
# the guest program, its size, SHA-256 and verifying key; R computed from the weights file (the note, section
# 5); then the steps of section 8:
#   1. at 16 and at 1,024 positions: the slice's data from the integer model's forward pass on a prompt of this
#      repository, checked against crates/model; the proof; the verifier natively; u equal to crates/model's;
#   2. the verifier as SP1's guest, stage after stage, with exit code 0 and public values R and C at the end;
#   3. its prover gas by stage, set beside the prediction by model/stage4_b.py (at the end, on this log);
#   4. the prover's own counts for one proof at each size (the feature `count`, a run of its own);
#   5. the tamper cases at 16 positions, natively and in the guest, each refused with exit code 1, no public
#      values, and its message and file word for word;
#   and the units of the guest, each from two runs, for the stop rule on units; then 6, the derived figures:
#   model/m15_slice.py and model/stage4_b.py on the RESULT lines of this run.
#
# No security claim: a refused tamper case shows that this change was refused, and nothing about changes that
# were not tried. Output is scrubbed of this machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools

WEIGHTS=out/gpt2-int.bin
TOKENS=tests/prompts/long.tokens.txt
SEQUENCE=long1024
TENSOR="$ROOT/crates/tensor-host/target/release/tensor"
OUT=out/m15
if [ ! -f "$WEIGHTS" ]; then
  echo "missing: $WEIGHTS (run scripts/m1-setup.sh)" >&2
  exit 1
fi
mkdir -p "$OUT"

# On macOS, /usr/bin/time -l also prints the peak memory footprint, which counts compressed pages.
if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi

# Everything printed is also kept in a log, which the scripts of model/ read at the end.
LOG="$(mktemp "${TMPDIR:-/tmp}/m15-exit-test.XXXXXX")"
trap 'rm -f "$LOG"' EXIT
out() { scrub | sed -e "s#$LOG#<log of this run>#g" | tee -a "$LOG"; }

say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
# The lines of /usr/bin/time other than the time and the peak memory are left out.
RUSAGE='^ +[0-9]+  (average|page|swaps|block|messages|signals|voluntary|involuntary|instructions|cycles)'
timed() { printf '$ %s\n' "$*" | out; ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out; }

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
FILES=(crates/tensor crates/tensor-guest crates/tensor-host model/m15_slice.py model/stage4_b.py
       scripts/m15-exit-test.sh)
printf '$ git status --porcelain -- %s\n' "${FILES[*]}" | out
DIRTY="$(git status --porcelain -- "${FILES[@]}")"
if [ -z "$DIRTY" ]; then
  printf '(no line: these files are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit)\n' "$DIRTY" | out
fi
if command -v sha256sum >/dev/null 2>&1; then run sha256sum "$WEIGHTS"; else run shasum -a 256 "$WEIGHTS"; fi

say "Build crates/tensor: the prover and the verifier, no SP1"
printf '$ (cd crates/tensor && cargo build --release --locked)\n' | out
(cd crates/tensor && cargo build --release --locked 2>&1) | grep -E '^(warning|error)|^    Finished' | out

say "Tests of crates/tensor: the field, the transcript, the tables, the layout; a proof of synthetic data" \
  "accepted and six changes to it refused; the slice file"
printf '$ (cd crates/tensor && cargo test --release --locked)\n' | out
(cd crates/tensor && cargo test --release --locked 2>&1) | grep -E '^test |^test result|panicked' | out

say "Build crates/tensor-host, and the guest program crates/tensor-guest through its build.rs"
printf '$ (cd crates/tensor-host && cargo build --release --locked)\n' | out
(cd crates/tensor-host && cargo build --release --locked 2>&1) | grep -E '^(warning|error)|^    Finished' | out

say "Tests of crates/tensor-host: the guest on a synthetic proof, accepted and refused; the units against the" \
  "native computation"
printf '$ (cd crates/tensor-host && cargo test --release --locked)\n' | out
(cd crates/tensor-host && cargo test --release --locked 2>&1) | grep -E '^test |^test result|panicked' | out

say "The guest program: a program of its own, with its own key"
run "$TENSOR" program

say "R from the weights file: the file checked by crates/model, the slice's arrays laid out as the id says, committed"
run "$TENSOR" root "$WEIGHTS"
R="$(grep -o 'RESULT root R=[0-9a-f]*' "$LOG" | tail -1 | cut -d= -f2)"

for LOG_T in 4 10; do
  T=$((1 << LOG_T))
  say "Step 1 at $T positions: the data from the integer model, the prover, the verifier natively"
  run "$TENSOR" data "$WEIGHTS" "$TOKENS" "$SEQUENCE" "$LOG_T" "$OUT/slice-$T.bin"
  timed "$TENSOR" prove "$OUT/slice-$T.bin" "$OUT/proof-$T.bin"
  if ! grep -q "RESULT prove T=$T .*R=$R " "$LOG"; then
    echo "the proof at $T positions is not for the R computed from the weights file" >&2
    exit 1
  fi

  say "Step 2 at $T positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on"
  run "$TENSOR" guest "$R" "$OUT/proof-$T.bin"

  say "Step 4 at $T positions: the prover's own counts for one proof (a run of its own, with the feature count)"
  printf '$ (cd crates/tensor && cargo run --release --locked --features count,stand-in --example counts -- %s)\n' \
    "$OUT/slice-$T.bin" | out
  (cd crates/tensor &&
    cargo run --release --locked --features count,stand-in --example counts -- "../../$OUT/slice-$T.bin" 2>&1) |
    grep -E '^RESULT|^(warning|error)|panicked' | out
done

say "Step 5: the tamper cases at 16 positions, natively and in the guest"
run "$TENSOR" tamper "$OUT/slice-16.bin"

say "The units of the guest: each a run without the measured thing and one with it"
run "$TENSOR" units

say "Step 3 and step 6: the derived figures, from the RESULT lines above"
run python3 -I model/m15_slice.py "$LOG"
run python3 -I model/stage4_b.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
printf '\nM15 EXIT TEST PASSED\n' | out
