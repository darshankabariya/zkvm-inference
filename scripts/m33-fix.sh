#!/usr/bin/env bash
# Milestone M33 (research/soundness-terms-build-b.md, section 7; docs/07-stage4-build-b.md, section 16): build B's
# proof of a whole request with every challenge drawn from three words of the transcript a coordinate, and a proof of
# work of 16 bits before the lookups' challenges and before each opening's query positions, on the laptop's CPU.
#
#   scripts/m33-fix.sh BEFORE AFTER Q241
#   scripts/m33-fix.sh --q241 DIR        makes DIR, an export of this commit, Q241's tree
#
# BEFORE, AFTER and Q241 are three builds of `tensor` (crates/tensor-host):
# - BEFORE is commit 61a87bc's (main before M33: the program M30 recorded, which M32 proved on an H200), exported and
#   built apart from this checkout:
#     git archive 61a87bc | tar -x -C ../before && (cd ../before/crates/tensor-host && cargo build --release --locked)
# - AFTER is this checkout's (crates/tensor-host/target/release/tensor): a proof of work before the queries, and 203
#   queries;
# - Q241 is the other way to bring the queries' term to 2^-100 or less: this commit with 241 queries and no proof of
#   work before them, the draws and the lookups' proof of work kept, exported and built apart:
#     git archive HEAD | tar -x -C ../q241 && scripts/m33-fix.sh --q241 ../q241 \
#       && (cd ../q241/crates/tensor-host && cargo build --release --locked)
# The runs:
#   1. each build's guest program of a whole request (its size, SHA-256, key and SP1's set-up time), and the slice's
#      and the block's programs, which M33 leaves as they were;
#   2. GPT-2 124M's request of 16 + 16 tokens (tests/requests/gpt2-16x16.txt, M18's) at a piece of 2^22, in memory,
#      three times each, the three builds in turn, with the machine's swap-outs read around each; each proof's size
#      and, for AFTER and Q241, its proofs of work's nonces and the time of their search; then each build's guest on
#      its first proof, in SP1's executor with gas estimation on. That is the measurement of the two ways (the
#      prover's time, the guest's gas, the proof's size), and the stop rule: AFTER within 5 % of BEFORE in time and
#      in gas;
#   3. Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens (tests/requests/gemma3-16x16.txt,
#      tests/requests/llama3-1b-16x16.txt) at a piece of 2^22 with AFTER: proved and verified natively, the guest on
#      each stage after stage, and each model's tamper cases at that piece, natively and in the guest (GPT-2 124M's
#      are scripts/m19-exit-test.sh's);
#   4. the derived figures: model/m33_fix.py on this run's log.
#
# Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
# scripts/m10-setup.sh downloads it, and whoever runs that script is bound by them. Llama 3.2 1B is Meta's model,
# released under the Llama 3.2 Community License Agreement; scripts/m30-setup.sh downloads it from Meta's repository,
# and whoever runs that script is bound by it. Close other programs first: the machine's swap-outs are read around
# every timed run; model/m33_fix.py refuses a run of GPT-2 124M during which it swapped, and reports a swap during
# Gemma 3 270M's or Llama 3.2 1B's request, whose time is then no figure to compare.
# 0 GPU-hours; about three hours on the laptop, most of it the tamper cases. Output is scrubbed of this machine's
# paths and kept in out/m33/fix.log.
#
# No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were
# not tried. The CPU prover's times predict no GPU, and nothing here compares the speed of two systems: the three
# builds are this repository's, on one machine, in one run.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

# Q241's tree: 241 queries, and the three calls of the proof of work before the queries taken out (the verifier's,
# the CPU prover's and the card's). Each change must apply exactly once.
if [ "${1:-}" = "--q241" ]; then
  [ "$#" -eq 2 ] && [ -d "$2" ] || { echo "usage: scripts/m33-fix.sh --q241 DIR" >&2; exit 2; }
  python3 -I - "$2" <<'EOF'
import os, sys
root = sys.argv[1]
changes = [
    ("crates/tensor/verify/src/layout.rs", "pub const QUERIES: usize = 203;\n", "pub const QUERIES: usize = 241;\n"),
    ("crates/tensor/model/src/opening.rs", "    grind(t, rd, work);\n", "    let _ = (work, grind::<P>);\n"),
    ("crates/tensor/model-prove/src/commit.rs", '    grind(cx, &format!("open.{name}.work"));\n', ""),
    ("crates/tensor-card/src/engine.rs", '        grind(cx, &format!("open.{name}.work"));\n', ""),
]
for path, old, new in changes:
    p = os.path.join(root, path)
    with open(p) as f:
        text = f.read()
    if text.count(old) != 1:
        sys.exit(f"{path}: the line to change is not there exactly once")
    with open(p, "w") as f:
        f.write(text.replace(old, new))
    print(f"changed {path}")
EOF
  exit 0
fi

require_sp1_tools

if [ "$#" -ne 3 ]; then
  echo "usage: scripts/m33-fix.sh BEFORE AFTER Q241" >&2
  exit 2
fi
BEFORE="$1"
AFTER="$2"
Q241="$3"
for b in "$BEFORE" "$AFTER" "$Q241"; do
  [ -x "$b" ] || { echo "not an executable: $b" >&2; exit 2; }
done
GPT2=out/gpt2-int.bin
GPT2_SMALL=tests/requests/gpt2-16x16.txt
GEMMA=out/gemma3-int.bin
GEMMA_DESC=descriptions/gemma-3-270m.txt
GEMMA_SMALL=tests/requests/gemma3-16x16.txt
LLAMA=out/llama3-1b-int.bin
LLAMA_DESC=descriptions/llama-3.2-1b.txt
LLAMA_SMALL=tests/requests/llama3-1b-16x16.txt
SMALL_PIECE=22
OUT=out/m33
for f in "$GPT2" "$GEMMA" "$LLAMA"; do
  [ -f "$f" ] || { echo "missing: $f (scripts/m1-setup.sh, scripts/m10-setup.sh and scripts/m30-setup.sh 1b make them)" >&2; exit 1; }
done
mkdir -p "$OUT"
LOG="$OUT/fix.log"
: > "$LOG"

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi
out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
RUSAGE='^ +[0-9]+  (average|page|block|messages|signals|voluntary|involuntary|instructions|cycles)'
timed() { printf '$ %s\n' "$*" | out; ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out; }
# The run that the lines after it belong to, for model/m33_fix.py.
step() { printf 'RESULT m33_step build=%s step=%s\n' "$1" "$2" | out; }
name() {
  case "$1" in
    "$BEFORE") echo before ;;
    "$AFTER") echo after ;;
    *) echo q241 ;;
  esac
}
swapouts() {
  if [ "$(uname -s)" = "Darwin" ]; then
    printf 'RESULT swapouts run=%s when=%s pages=%s\n' "$1" "$2" "$(vm_stat | awk '/^Swapouts/ {gsub(/\./, "", $2); print $2}')" | out
  fi
}
sha() { if command -v sha256sum >/dev/null 2>&1; then sha256sum "$@"; else shasum -a 256 "$@"; fi; }
# A command of AFTER with a model's description named for it: described DESC COMMAND ...
described() {
  local desc="$1"
  shift
  printf '$ DESCRIPTION=%s %s\n' "$desc" "$*" | out
  env DESCRIPTION="$desc" "$@" 2>&1 | out
}
# A timed request of AFTER with the swap-outs around it: request DESC WEIGHTS FILE RUN
request() {
  local desc="$1" weights="$2" file="$3" run_name="$4"
  step after "$run_name"
  swapouts "$run_name" before
  printf '$ DESCRIPTION=%s %s model-prove %s %s %s %s %s\n' "$desc" "$AFTER" "$weights" "$file" "$SMALL_PIECE" \
    "$OUT/$run_name.proof" "$OUT/$run_name.claim" | out
  env DESCRIPTION="$desc" ${TIME[@]+"${TIME[@]}"} "$AFTER" model-prove "$weights" "$file" "$SMALL_PIECE" \
    "$OUT/$run_name.proof" "$OUT/$run_name.claim" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out
  swapouts "$run_name" after
}

say "Machine"
case "$(uname -s)" in
  Darwin)
    run sysctl -n machdep.cpu.brand_string
    run sysctl -n hw.ncpu
    run sysctl -n hw.memsize
    run sw_vers -productVersion
    ;;
  Linux)
    run nproc
    run grep MemTotal /proc/meminfo
    ;;
esac
run uname -srm
run git rev-parse --short HEAD
FILES=(crates/tensor crates/tensor-model-guest crates/tensor-host crates/tensor-card descriptions model/m33_fix.py
       scripts/m33-fix.sh)
printf '$ git status --porcelain -- %s\n' "${FILES[*]}" | out
DIRTY="$(git status --porcelain -- "${FILES[@]}")"
if [ -z "$DIRTY" ]; then
  printf '(no line: these files are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit)\n' "$DIRTY" | out
fi
run sha "$BEFORE" "$AFTER" "$Q241" "$GPT2" "$GEMMA" "$LLAMA" "$GEMMA_DESC" "$LLAMA_DESC" "$GPT2_SMALL" "$GEMMA_SMALL" \
  "$LLAMA_SMALL"

say "1. Each build's guest program of a whole request, and the slice's and the block's programs"
for b in "$BEFORE" "$AFTER" "$Q241"; do
  step "$(name "$b")" program
  run "$b" model-program
done
step after programs
run "$AFTER" program
run "$AFTER" block-program

say "2. GPT-2 124M: M18's request of 16 + 16 tokens at a piece of 2^$SMALL_PIECE, in memory, three times each, the" \
  "three builds in turn; then each build's guest on its first proof"
for k in 1 2 3; do
  for b in "$BEFORE" "$AFTER" "$Q241"; do
    n="$(name "$b")"
    step "$n" "small$k"
    swapouts "$n-small$k" before
    timed "$b" model-prove "$GPT2" "$GPT2_SMALL" "$SMALL_PIECE" "$OUT/$n-32-$k.proof" "$OUT/$n-32-$k.claim"
    swapouts "$n-small$k" after
  done
done
run sha "$OUT"/before-32-*.proof "$OUT"/after-32-*.proof "$OUT"/q241-32-*.proof
for b in "$BEFORE" "$AFTER" "$Q241"; do
  n="$(name "$b")"
  step "$n" guest32
  run "$b" model-guest "$GPT2" "$OUT/$n-32-1.claim" "$OUT/$n-32-1.proof"
done

say "3. Gemma 3 270M and Llama 3.2 1B, each its request of 16 + 16 tokens at a piece of 2^$SMALL_PIECE with AFTER:" \
  "proved, verified natively, the guest on it stage after stage, and its tamper cases natively and in the guest"
for m in gemma llama; do
  if [ "$m" = gemma ]; then desc="$GEMMA_DESC" weights="$GEMMA" file="$GEMMA_SMALL"; else
    desc="$LLAMA_DESC" weights="$LLAMA" file="$LLAMA_SMALL"; fi
  request "$desc" "$weights" "$file" "$m-32-$SMALL_PIECE"
  step after "guest-$m-32-$SMALL_PIECE"
  described "$desc" "$AFTER" model-guest "$weights" "$OUT/$m-32-$SMALL_PIECE.claim" "$OUT/$m-32-$SMALL_PIECE.proof"
  step after "$m-tamper"
  described "$desc" "$AFTER" model-tamper "$weights" "$file" "$SMALL_PIECE"
done

say "The derived figures"
run python3 -I model/m33_fix.py "$LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
