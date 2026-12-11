#!/usr/bin/env bash
# Milestone M28 (plan/ROADMAP.md, item 22; docs/07-stage4-build-b.md, section 15): R made by streaming at the sizes of
# larger models, on made-up weights files, since this laptop has no larger model's weights and downloads none. Two
# files of GPT-2's decoder, made by convert/intgpt2/scale.py with random values over a valid file's ranges (nothing
# in them resembles a model):
#   - 24 layers of width 2,048 and an MLP of 8,192: 1.31 x 10^9 values, R of 2^31 elements, as many as Llama 3.2 1B's
#     1.24 x 10^9 parameters would take if laid out the same way;
#   - 40 layers of width 4,096 and an MLP of 16,384: 8.26 x 10^9 values, R of 2^33 elements, as many as Llama 3.1
#     8B's 8.03 x 10^9 would.
# For each: `tensor model-root` with the file's description, its time and its peak memory, and the saved file. No
# request is proved on them: a request needs every operation of the model, and its prover still lays R's values out
# in memory (docs/07-stage4-build-b.md, section 15). 0 GPU-hours; about half an hour on the laptop, and 9.6 GB of
# files in out/m28/scale/, which git ignores (the script removes them at the end unless KEEP=1).
#
#   scripts/m28-root-scale.sh [TENSOR]
#
# TENSOR is a build of `tensor` (crates/tensor-host), this checkout's by default. Output is scrubbed of this
# machine's paths and kept in out/m28/scale.log; model/m28_general.py reads its RESULT lines (the record
# research/runs/M28-compare.md holds them).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

TENSOR="${1:-$ROOT/crates/tensor-host/target/release/tensor}"
[ -x "$TENSOR" ] || { echo "not an executable: $TENSOR" >&2; exit 2; }
PY="$ROOT/$M1_PYTHON"
OUT=out/m28/scale
mkdir -p "$OUT"
LOG="$ROOT/out/m28/scale.log"
: > "$LOG"

if [ "$(uname -s)" = "Darwin" ]; then TIME=(/usr/bin/time -l); else TIME=(); fi
out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
RUSAGE='^ +[0-9]+  (average|page|block|messages|signals|voluntary|involuntary|instructions|cycles)'
timed() { printf '$ %s\n' "$*" | out; ${TIME[@]+"${TIME[@]}"} "$@" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out; }
swapouts() {
  if [ "$(uname -s)" = "Darwin" ]; then
    printf 'RESULT swapouts run=%s when=%s pages=%s\n' "$1" "$2" "$(vm_stat | awk '/^Swapouts/ {gsub(/\./, "", $2); print $2}')" | out
  fi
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
if [ "$(uname -s)" = "Darwin" ]; then
  # What the machine leaves free: pages free, inactive and speculative, and the swap in use.
  printf 'RESULT free run=start pages_free=%s pages_inactive=%s pages_speculative=%s swap_used="%s"\n' \
    "$(vm_stat | awk '/^Pages free/ {gsub(/\./, "", $3); print $3}')" \
    "$(vm_stat | awk '/^Pages inactive/ {gsub(/\./, "", $3); print $3}')" \
    "$(vm_stat | awk '/^Pages speculative/ {gsub(/\./, "", $3); print $3}')" \
    "$(sysctl -n vm.swapusage | sed -e 's/.*used = \([0-9.]*M\).*/\1/')" | out
fi

# name, layers, width, heads, MLP
for spec in "scale31 24 2048 16 8192" "scale33 40 4096 32 16384"; do
  read -r name layers width heads mlp <<< "$spec"
  say "R by streaming of a made-up file of GPT-2's decoder: $layers layers, width $width, $heads heads, MLP $mlp"
  (cd convert && run "$PY" -I -m intgpt2.scale --layers "$layers" --width "$width" --heads "$heads" --mlp "$mlp" \
    "../$OUT/$name.bin")
  rm -f "$OUT/$name.bin.r"
  printf 'RESULT m28_step build=after step=%s\n' "$name" | out
  swapouts "$name" before
  timed env DESCRIPTION="$OUT/$name.txt" "$TENSOR" model-root "$OUT/$name.bin"
  swapouts "$name" after
  run wc -c "$OUT/$name.bin" "$OUT/$name.bin.r"
  [ "${KEEP:-0}" = 1 ] || rm -f "$OUT/$name.bin" "$OUT/$name.bin.r"
done

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
