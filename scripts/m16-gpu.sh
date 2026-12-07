#!/usr/bin/env bash
# Roadmap item 13 on a rented GPU machine (plan/ROADMAP.md; D-025): the bench of crates/tensor-gpu built for the
# card, its check against the host's code, its times; and with --with-sp1, SP1's smallest compressed proof
# through the scripts of milestone M5 (Q28; the exit test asks for it on the H200). Nothing here was run on a
# card when it was written: scripts/m16-local.sh is what was run (BUILDING.md, "M16").
#
# On the machine, in the folder that scripts/m16-bundle.sh packed (m16-bundle, after `tar xf m16-bundle.tar`):
#
#   bash m16-gpu.sh [--with-sp1] [--cpus N] [--reps N] [--foreground]
#
#   --with-sp1    also SP1's smallest proof: scripts/m5-gpu-setup.sh and `scripts/m5-gpu-run.sh smallest` from
#                 the bundle of scripts/m5-bundle.sh inside this one (scripts/m16-bundle.sh --with-sp1)
#   --cpus N      the CPUs the bench and the proof run on, chosen as scripts/m5-gpu-run.sh chooses them, one of
#                 each core first (default 15, the number of the exit test); fewer allowed here stops the script
#   --reps N      the timed runs of each pass after one not counted (default 5)
#   --foreground  do not go to the background
#
# Without --foreground it starts itself again in the background with nohup and prints the name of its log,
# m16-gpu.log in the bundle's folder, whose last line is `M16 GPU DONE` or `M16 GPU STOPPED: ...`. After each
# step it writes m16-results.tar beside the log: the lines of `bench info`, `bench check` and `bench time`,
# the compiler's version and the bench's SHA-256, the CPUs, a query of nvidia-smi, and with --with-sp1 the
# logs of the set-up and the proof. The laptop copies that file; the record of the run is written from it
# (research/runs/, and model/m16_cards.py reads it). The machine never stops itself.
#
# Needs NVIDIA's driver and the CUDA toolkit, 12.8 or later, with nvcc and cuBLAS (an image of CUDA made for
# building has both); nothing of NVIDIA's is installed by this script. The card is refused as
# scripts/m5-gpu-setup.sh refuses one (--decide). It contacts no one; with --with-sp1 the set-up of M5
# downloads what its header lists. Nothing of the rental is printed (D-014).
set -euo pipefail
BUNDLE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$BUNDLE"

WITH_SP1=0
CPUS=15
REPS=5
FOREGROUND=0
ARGS=("$@")
while [ "$#" -gt 0 ]; do
  case "$1" in
    --with-sp1) WITH_SP1=1 ;;
    --cpus) CPUS="${2:-}"; shift ;;
    --reps) REPS="${2:-}"; shift ;;
    --foreground) FOREGROUND=1 ;;
    *) echo "usage: bash m16-gpu.sh [--with-sp1] [--cpus N] [--reps N] [--foreground]" >&2; exit 2 ;;
  esac
  shift
done
case "$CPUS$REPS" in *[!0-9]*|"") echo "--cpus and --reps take a whole number" >&2; exit 2 ;; esac

if [ "$FOREGROUND" = 0 ]; then
  nohup bash "$BUNDLE/m16-gpu.sh" "${ARGS[@]}" --foreground > "$BUNDLE/m16-gpu.log" 2>&1 < /dev/null &
  echo "started in the background; its log: $BUNDLE/m16-gpu.log"
  exit 0
fi

RES="$BUNDLE/results"
mkdir -p "$RES" "$BUNDLE/work"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
pack() {
  tar --sort=name --owner=0 --group=0 --numeric-owner --mtime='2026-01-01 00:00:00' -cf "$BUNDLE/m16-results.tar.part" \
    -C "$BUNDLE" results
  mv -f "$BUNDLE/m16-results.tar.part" "$BUNDLE/m16-results.tar"
}
stop() { echo "M16 GPU STOPPED: $* ($(now))"; pack; exit 1; }

echo "== $(now) the bundle"
sha256sum -c SHA256SUMS > "$RES/bundle-sums.txt" 2>&1 || stop "a file of the bundle has another SHA-256"
echo "commit: $(cat commit.txt)"
REPO="$BUNDLE/work/zkvm-inference"
[ -d "$REPO" ] || tar -xf repo.tar -C "$BUNDLE/work"
cd "$REPO"

echo "== $(now) the card"
command -v nvidia-smi > /dev/null || stop "no nvidia-smi: no NVIDIA driver here"
nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader > "$RES/query.txt"
nvidia-smi > "$RES/smi-box.txt"
scripts/m5-gpu-setup.sh --decide "$RES/query.txt" "$RES/smi-box.txt" | tee "$RES/decide.txt" || stop "this card is refused"
[ "$(wc -l < "$RES/query.txt")" -eq 1 ] || stop "more than one card: the bench uses one, and the record would not say which"
nvidia-smi --query-gpu=name,compute_cap,memory.total,driver_version,clocks.max.sm,clocks.max.mem,power.limit,pcie.link.gen.max,pcie.link.width.max \
  --format=csv > "$RES/card.txt"
cat "$RES/card.txt"
rm -f "$RES/smi-box.txt"            # its box has the machine's bus numbers; the query above has what the record needs
CAP="$(nvidia-smi --query-gpu=compute_cap --format=csv,noheader | tr -d ' .')"
case "$CAP" in 89|90) ;; *) stop "compute capability $CAP: the bench is built and checked for 8.9 (L40S) and 9.0 (H200)" ;; esac

echo "== $(now) the CPUs"
# As scripts/m5-gpu-run.sh: the CPUs of Cpus_allowed_list, one of each core first.
allowed_cpus() {
  sed -n 's/^Cpus_allowed_list:[[:space:]]*//p' /proc/self/status | tr ',' '\n' |
    awk -F- 'NF == 2 { for (i = $1; i <= $2; i++) print i; next } NF == 1 && $1 != "" { print $1 }'
}
choose_cpus() {  # n
  local c t
  allowed_cpus | while read -r c; do
    t="/sys/devices/system/cpu/cpu$c/topology"
    echo "$c $(cat "$t/physical_package_id" 2>/dev/null || echo 0)-$(cat "$t/core_id" 2>/dev/null || echo "c$c")"
  done | awk '{ print seen[$2]++, $1 }' | sort -n -k1,1 -k2,2 | head -n "$1" | awk '{ print $2 }' |
    sort -n | paste -sd, -
}
ALLOWED="$(allowed_cpus | wc -l | tr -d ' ')"
[ "$ALLOWED" -ge "$CPUS" ] || stop "$CPUS CPUs asked for, this script may run on $ALLOWED"
command -v taskset > /dev/null || stop "no taskset here"
LIST="$(choose_cpus "$CPUS")"
echo "CPUS n=$CPUS list=$LIST allowed=$ALLOWED model=\"$(sed -n 's/^model name[[:space:]]*:[[:space:]]*//p' /proc/cpuinfo | head -1)\"" \
  | tee "$RES/cpus.txt"

echo "== $(now) the build"
command -v nvcc > /dev/null || stop "no nvcc: an image with the CUDA toolkit is needed (this script installs none)"
nvcc --version | tail -2 | tee "$RES/build.txt"
mkdir -p out/m16
BUILD=(nvcc -O3 -std=c++17 "-arch=sm_$CAP" -Icrates/tensor-gpu/include crates/tensor-gpu/cuda/bench.cu -lcublas
       -o out/m16/bench)
echo "BUILD ${BUILD[*]}" | tee -a "$RES/build.txt"
SECONDS=0
"${BUILD[@]}" > "$RES/nvcc.txt" 2>&1 || { tail -20 "$RES/nvcc.txt"; stop "the bench did not build"; }
echo "BENCH sha256=$(sha out/m16/bench) bytes=$(wc -c < out/m16/bench | tr -d ' ') build_s=$SECONDS" | tee -a "$RES/build.txt"
pack

echo "== $(now) bench info, check"
taskset -c "$LIST" out/m16/bench info > "$RES/info.txt" 2>&1 || { cat "$RES/info.txt"; stop "bench info failed: no card the bench can use"; }
cat "$RES/info.txt"
code=0
taskset -c "$LIST" out/m16/bench check > "$RES/check.txt" 2>&1 || code=$?
grep -E '^CHECKS ' "$RES/check.txt" || true
pack
[ "$code" = 0 ] || { grep -E 'FAIL|error' "$RES/check.txt" | head -20; stop "the bench's check did not pass (exit code $code): no times are taken"; }

echo "== $(now) bench time"
SECONDS=0
code=0
taskset -c "$LIST" out/m16/bench time --reps "$REPS" > "$RES/time.txt" 2>&1 || code=$?
echo "TIME exit=$code wall_s=$SECONDS" | tee -a "$RES/time.txt"
echo "RESULT lines: $(grep -c '^RESULT ' "$RES/time.txt" || true)"
pack
[ "$code" = 0 ] || stop "bench time ended with exit code $code"

if [ "$WITH_SP1" = 1 ]; then
  echo "== $(now) SP1's smallest compressed proof (Q28), through the scripts of milestone M5"
  [ -f "$BUNDLE/m5-bundle.tar" ] || stop "--with-sp1 needs the bundle of scripts/m16-bundle.sh --with-sp1"
  M5="$BUNDLE/work/m5"
  mkdir -p "$M5"
  [ -d "$M5/m5-bundle" ] || tar -xf "$BUNDLE/m5-bundle.tar" -C "$M5"
  ( cd "$M5/m5-bundle" && sha256sum -c SHA256SUMS > "$RES/m5-bundle-sums.txt" 2>&1 ) || stop "a file of the M5 bundle has another SHA-256"
  [ -d "$M5/m5-bundle/zkvm-inference" ] || tar -xf "$M5/m5-bundle/repo.tar" -C "$M5/m5-bundle"
  ( cd "$M5/m5-bundle/zkvm-inference" && scripts/m5-gpu-setup.sh .. ) > "$RES/sp1-setup.log" 2>&1 || {
    tail -5 "$RES/sp1-setup.log"; stop "the set-up of M5 failed"; }
  grep -E '^(PROGRAM|IDENTICAL|SET UP|sp1-gpu-server|rustc)' "$RES/sp1-setup.log" || true
  pack
  code=0
  ( cd "$M5/m5-bundle/zkvm-inference" && scripts/m5-gpu-run.sh smallest --foreground --cpus "$CPUS" --label q28 ) \
    > "$RES/sp1-smallest.log" 2>&1 || code=$?
  grep -E '^(RUN|AFFINITY|RESULT prove|GPU RUN DONE|FAILED|REFUSED|VERIFIED)' "$RES/sp1-smallest.log" | sort -u || true
  pack
  [ "$code" = 0 ] && grep -q '^GPU RUN DONE' "$RES/sp1-smallest.log" || stop "the smallest proof was not made and verified (exit code $code)"
fi

echo "M16 GPU DONE ($(now))"
pack
