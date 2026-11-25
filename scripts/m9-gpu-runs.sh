#!/usr/bin/env bash
# The runs of milestone M9, part B (plan/BUILD-PLAN.md, "Milestone M9"), on a rented GPU machine after
# scripts/m5-gpu-setup.sh: proofs of 16 + 16 tokens under the plan's configurations, one after the
# other, then the full request of 512 + 512 tokens once, with the configuration that the plan's rule
# picks. Each run is one of scripts/m5-gpu-run.sh with --log.
#
#   scripts/m9-gpu-runs.sh --machine N [--cap-hours H] [--only R1] [--no-full] [--foreground]
#
#   --machine N   the number of the rented machine of M9; the labels of its runs are mN-R1, mN-R2, ...
#   --cap-hours H the time left for all of it, a whole number of hours (default 4): a run is started only
#                 if the time left holds it, as below
#   --only R1     the run R1 alone, and no full request (machine 2 of the plan)
#   --no-full     no full request
#   --foreground  do not go to the background
#
# Without --foreground it starts itself again in the background with nohup, writes its log to
# out/m5/m9-runs-mN-TIME.log and prints that name. Each run's own log is out/m5/gpu-run-LABEL.log.
# The last line of the log is "M9 RUNS DONE: ..." or "M9 RUNS STOPPED: ...": a watcher ends on it.
#
# The configurations, each a proof of 16 + 16 tokens (the request of the bundle):
#   R1  SP1's defaults, every CPU of the container
#   R2  SP1's defaults, half of them (--cpus of scripts/m5-gpu-run.sh, with taskset)
#   R3  SP1's defaults, a quarter of them, at least 8
#   R4  every CPU, with SP1_WORKER_VERIFY_INTERMEDIATES=false and SP1_WORKER_USE_FIXED_PK=true: the
#       settings that the reading of the server shows to take work off the CPUs for each shard
#       (research/evidence/sp1-findings.md, section H15): no verification of every shard proof on the
#       CPU, and one proving key for all core shards instead of preprocessed traces made on the CPU and
#       committed on the GPU for each shard
#   R5  the fastest of R1 to R4 with SP1_WORKER_NUM_CORE_WORKERS=8 as well: the setting that lets more
#       shards be worked on at once, since a core worker waits for its shard's normalize proof (H15)
# "Every CPU of the container" is the smaller of the CPUs this script may run on and the quota of the
# container's cpu.max, rounded down. Every run raises the level of the GPU server's log to debug for the
# targets that section H15 names; the lines at level debug stay in the file of the proof's output.
#
# The full request: its hints are made here, before the first run, with the native witness command of
# crates/host, and the line that command prints about them ("hints values ... sha256 ...") must be a line
# of the record of milestone M7 (research/runs/M7-exit-test.md), and the file must have that SHA-256,
# before anything is proved with them. Then it is proved once with the configuration of the fastest run of
# 16 + 16 tokens if that run took at most 0.95 times the proving time of R1, and with R1's otherwise
# (the plan's rule). Fastest means the smallest `prove_s` of the RESULT lines. A run whose proof the
# verifier refused is recorded and left out of the choice (the plan's stop rule); a run that fails
# otherwise is made once more, and a second failure ends the runs. Inside each run scripts/m5-gpu-run.sh
# itself tries each of its proofs up to three times when one fails within two minutes, so two failed runs
# may be up to six proving commands, and for R1, whose runs make the smallest proof first, up to twelve.
#
# The time left: a run of 16 + 16 tokens starts only if at least 1.5 times the larger of 30 minutes and
# the slowest run so far is left; the full request only if 1.3 times what the fastest run of
# 16 + 16 tokens projects for it, plus 5 minutes, is left. The projection takes the ratio of the two
# proofs of milestone M8, 512 + 512 over 16 + 16 tokens, from the `prove_s` of their RESULT lines in
# research/runs/M8-exit-test.md; it is an estimate for this decision only, not a figure of the record.
#
# For the tests (tests/m5/test_scripts.py): M9_RUN, a stand-in for scripts/m5-gpu-run.sh; M9_OUT,
# another folder than out/m5; M9_WITNESS, a stand-in for the witness command, and M9_RECORD, another
# record than that of M7 to hold its hints to; M9_WEIGHTS, another weights file; M9_ALL_CPUS, the number
# of CPUs of the container instead of reading it; M9_CAP_SECONDS, the time left in seconds.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

MACHINE=""
CAP_HOURS=4
ONLY=""
FULL=1
FOREGROUND=0
ARGS=("$@")
while [ "$#" -gt 0 ]; do
  case "$1" in
    --machine) MACHINE="${2:-}"; shift ;;
    --cap-hours) CAP_HOURS="${2:-}"; shift ;;
    --only) ONLY="${2:-}"; shift ;;
    --no-full) FULL=0 ;;
    --foreground) FOREGROUND=1 ;;
    *) echo "unknown argument $1 (see the top of this script)" >&2; exit 2 ;;
  esac
  shift
done
case "$MACHINE" in ''|*[!0-9]*) echo "--machine: a number" >&2; exit 2 ;; esac
case "$CAP_HOURS" in ''|*[!0-9]*|0) echo "--cap-hours: not a whole number of hours" >&2; exit 2 ;; esac
case "$ONLY" in ''|R1) ;; *) echo "--only: R1 is the only one" >&2; exit 2 ;; esac
[ -z "$ONLY" ] || FULL=0

RUN="${M9_RUN:-scripts/m5-gpu-run.sh}"
OUT="${M9_OUT:-out/m5}"
WITNESS="${M9_WITNESS:-target/release/intgpt2}"
RECORD="${M9_RECORD:-research/runs/M7-exit-test.md}"
# Where scripts/m5-gpu-setup.sh installed Rust, for the build of the witness command.
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$OUT"

if [ "$FOREGROUND" = 0 ]; then
  LOG="$OUT/m9-runs-m$MACHINE-$(date -u +%Y%m%dT%H%M%SZ).log"
  nohup "$ROOT/scripts/m9-gpu-runs.sh" ${ARGS[@]+"${ARGS[@]}"} --foreground > "$LOG" 2>&1 < /dev/null &
  echo "started in the background, process $!; log: $LOG"
  exit 0
fi

CAP_S="${M9_CAP_SECONDS:-$((CAP_HOURS * 3600))}"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
stop() { echo "M9 RUNS STOPPED: $* ($(now), $SECONDS s)"; exit 1; }
left() { echo "$((CAP_S - SECONDS))"; }

# SP1's log, raised to level debug for the targets of research/evidence/sp1-findings.md, section H15.
DEBUG_LOG="info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug"

# Every CPU of the container: the CPUs this script may run on and the quota of cpu.max, the smaller.
all_cpus() {
  if [ -n "${M9_ALL_CPUS:-}" ]; then echo "$M9_ALL_CPUS"; return; fi
  local allowed quota
  allowed="$(sed -n 's/^Cpus_allowed_list:[[:space:]]*//p' /proc/self/status | tr ',' '\n' |
    awk -F- 'NF == 2 { n += $2 - $1 + 1; next } NF == 1 && $1 != "" { n++ } END { print n + 0 }')"
  quota="$(awk 'NR == 1 && $1 != "max" && $2 > 0 { print int($1 / $2) }' /sys/fs/cgroup/cpu.max 2>/dev/null || true)"
  if [ -n "$quota" ] && [ "$quota" -lt "$allowed" ]; then echo "$quota"; else echo "$allowed"; fi
}

echo "M9 runs on machine $MACHINE, $(now); time left $CAP_HOURS hours"
echo "machine: $(nproc 2>/dev/null || true) CPUs online; the quota of the container: $(cat /sys/fs/cgroup/cpu.max 2>/dev/null || echo none)"
lscpu 2>/dev/null | grep -E '^(Model name|Socket|Core|Thread|CPU\(s\)|NUMA node\(s\))' || true
grep -E '^(MemTotal|MemAvailable)' /proc/meminfo 2>/dev/null || true
echo "memory.max of the container: $(cat /sys/fs/cgroup/memory.max 2>/dev/null || echo none)"
df -Pk /dev/shm 2>/dev/null | tail -1 | awk '{ print "/dev/shm:", $2, "KiB" }' || true
ALL="$(all_cpus)"
HALF="$((ALL / 2))"
QUARTER="$((ALL / 4))"
[ "$QUARTER" -ge 8 ] || QUARTER=8
echo "every CPU of the container: $ALL; half: $HALF; a quarter, at least 8: $QUARTER"
echo "SP1's log: RUST_LOG=$DEBUG_LOG"

# The hints of the full request, made here and held to the record of milestone M7.
if [ "$FULL" = 1 ]; then
  echo "== $(now) the hints of 512 + 512 tokens"
  if [ -z "${M9_WITNESS:-}" ]; then
    cargo build --release --locked 2>&1 | grep -E '^(error|    Finished)' || true
  fi
  [ -x "$WITNESS" ] || stop "no witness command $WITNESS"
  mkdir -p "$OUT/requests"
  cp tests/requests/gpt2-512x512.txt "$OUT/requests/512x512.txt"
  "$WITNESS" witness --weights "${M9_WEIGHTS:-out/gpt2-int.bin}" --request "$OUT/requests/512x512.txt" \
    --out "$OUT/requests/512x512.hints.bin" > "$OUT/m9-witness-512x512.txt" 2>&1 || stop "the witness command failed"
  cat "$OUT/m9-witness-512x512.txt"
  line="$(grep '^hints values ' "$OUT/m9-witness-512x512.txt" || true)"
  [ -n "$line" ] || stop "the witness command printed no line about the hints"
  grep -qxF "$line" "$RECORD" || stop "the hints are not those of the record of M7: $line"
  [ "$(sha256_of "$OUT/requests/512x512.hints.bin")" = "${line##* }" ] || stop "the file of the hints has another SHA-256"
  echo "IDENTICAL: the hints of 512 + 512 tokens made here are those of research/runs/M7-exit-test.md"
fi

# One run: label, request, cap in hours, then the options of scripts/m5-gpu-run.sh. Its log is
# $OUT/gpu-run-LABEL.log. Returns 0 if its proofs were made and verified, 3 if the verifier refused one.
one_run() {
  local label="$1" request="$2" cap="$3" log code=0
  shift 3
  log="$OUT/gpu-run-$label.log"
  echo "== $(now) run $label: $request ${*}"
  "$RUN" "$request" --foreground --log --cap-hours "$cap" --label "$label" --env "RUST_LOG=$DEBUG_LOG" "$@" \
    > "$log" 2>&1 || code=$?
  grep -E '^(RUN|AFFINITY|SERVER-ENV|SAMPLES|CPU|CONTAINER|RESULT prove|GPU RUN DONE|FAILED|CAP)' "$log" | sort -u || true
  if [ "$code" = 0 ] && grep -q '^GPU RUN DONE' "$log"; then
    echo "run $label: done ($(now))"
    return 0
  fi
  if grep -q '^REFUSED' "$log"; then
    echo "run $label: the verifier refused a proof; this configuration is dropped ($(now))"
    return 3
  fi
  echo "run $label: failed, exit code $code ($(now))"
  return 1
}

# The proving time of a run's request, from the last RESULT line of its log with that prompt.
prove_s_of() {  # label, prompt
  grep "^RESULT prove .* prompt=$2 reply=$2 " "$OUT/gpu-run-$1.log" 2>/dev/null | tail -1 |
    sed -n 's/.* prove_s=\([0-9.]*\) .*/\1/p'
}
elapsed_of() {  # label: the seconds of its run, from its last line
  sed -n 's/^GPU RUN DONE: .*, \([0-9]*\) s$/\1/p' "$OUT/gpu-run-$1.log" 2>/dev/null | tail -1
}

LABELS=()                  # runs that made and verified their proofs
SLOWEST=1800
declare -A OPTIONS         # label -> options of scripts/m5-gpu-run.sh
run_16() {  # label, then options
  local label="$1" code
  shift
  if [ "$(left)" -lt "$((SLOWEST * 3 / 2))" ]; then
    stop "$(left) s left, less than 1.5 times $SLOWEST s for run $label"
  fi
  local first="--skip-smallest"
  [ "${#LABELS[@]}" -gt 0 ] || first=""
  code=0
  one_run "$label" 16x16 1 $first "$@" || code=$?
  if [ "$code" = 1 ]; then
    echo "run $label: made once more"
    code=0
    one_run "$label-again" 16x16 1 $first "$@" || code=$?
    [ "$code" != 1 ] || stop "run $label failed twice"
    label="$label-again"
  fi
  if [ "$code" = 0 ]; then
    LABELS+=("$label")
    OPTIONS[$label]="$*"
    local t
    t="$(elapsed_of "$label")"
    [ -z "$t" ] || [ "$t" -le "$SLOWEST" ] || SLOWEST="$t"
  fi
}

M="m$MACHINE"
run_16 "$M-R1"
[ "${#LABELS[@]}" -gt 0 ] || stop "R1 made no proof"
R1="${LABELS[0]}"
if [ -z "$ONLY" ]; then
  run_16 "$M-R2" --cpus "$HALF"
  run_16 "$M-R3" --cpus "$QUARTER"
  run_16 "$M-R4" --env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true
fi

fastest() {  # the label of the run with the smallest prove_s of 16 + 16 tokens
  local label best="" best_s=""
  for label in "${LABELS[@]}"; do
    local t
    t="$(prove_s_of "$label" 16)"
    [ -n "$t" ] || continue
    if [ -z "$best_s" ] || awk -v a="$t" -v b="$best_s" 'BEGIN { exit !(a < b) }'; then best="$label"; best_s="$t"; fi
  done
  echo "$best"
}

if [ -z "$ONLY" ]; then
  BASE="$(fastest)"
  echo "the fastest of R1 to R4: $BASE, $(prove_s_of "$BASE" 16) s of proving"
  # shellcheck disable=SC2086
  run_16 "$M-R5" ${OPTIONS[$BASE]} --env SP1_WORKER_NUM_CORE_WORKERS=8
fi

echo "== $(now) the runs of 16 + 16 tokens, by proving time (RESULT lines)"
for label in "${LABELS[@]}"; do echo "  $label: $(prove_s_of "$label" 16) s; options: ${OPTIONS[$label]:-none}"; done

if [ "$FULL" = 1 ]; then
  BEST="$(fastest)"
  T1="$(prove_s_of "$R1" 16)"
  TB="$(prove_s_of "$BEST" 16)"
  CHOSEN="$R1"
  if awk -v b="$TB" -v r="$T1" 'BEGIN { exit !(b <= 0.95 * r) }'; then CHOSEN="$BEST"; fi
  echo "the fastest run: $BEST, $TB s; R1: $T1 s; the full request is proved with the configuration of $CHOSEN"
  RATIO="$(awk '/^RESULT prove .* prompt=16 reply=16 / { sub(/.* prove_s=/, ""); sub(/ .*/, ""); a = $0 }
               /^RESULT prove .* prompt=512 reply=512 / { sub(/.* prove_s=/, ""); sub(/ .*/, ""); b = $0 }
               END { if (a > 0 && b > 0) printf "%.4f", b / a }' research/runs/M8-exit-test.md)"
  [ -n "$RATIO" ] || stop "no ratio of the proofs of M8"
  NEED="$(awk -v t="$(prove_s_of "$CHOSEN" 16)" -v r="$RATIO" 'BEGIN { printf "%d", 1.3 * t * r + 300 }')"
  echo "the full request is estimated at $RATIO times that run's proving time; with the margin $NEED s are needed, $(left) s are left"
  [ "$(left)" -ge "$NEED" ] || stop "too little time left for the full request"
  CAP_FULL="$(( (NEED + 3599) / 3600 ))"
  [ "$CAP_FULL" -ge 2 ] || CAP_FULL=2
  # shellcheck disable=SC2086
  code=0
  one_run "$M-full" 512x512 "$CAP_FULL" --skip-smallest ${OPTIONS[$CHOSEN]:-} || code=$?
  [ "$code" = 0 ] || stop "the full request was not proved (code $code)"
fi

echo "M9 RUNS DONE: ${#LABELS[@]} run(s) of 16 + 16 tokens$([ "$FULL" = 1 ] && echo " and the full request") ($(now), $SECONDS s)"
