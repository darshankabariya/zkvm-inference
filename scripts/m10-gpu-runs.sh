#!/usr/bin/env bash
# The runs of milestone M10, part B (plan/BUILD-PLAN.md, "Milestone M10"), on a rented GPU machine after
# scripts/m5-gpu-setup.sh, from a bundle of `scripts/m5-bundle.sh --model gemma3 16x16 512x512`: the guest
# of the integer Gemma 3 proved on the request of 16 + 16 tokens, then on the full request of 512 + 512,
# each once, with the configuration R5 of milestone M9. Each run is one of
# `scripts/m5-gpu-run.sh --model gemma3` with --log. Gemma 3 270M is Google's model, released under the Gemma
# Terms of Use (https://ai.google.dev/gemma/terms), which bind whoever runs this.
#
#   scripts/m10-gpu-runs.sh [--cap-hours H] [--only-short] [--foreground]
#
#   --cap-hours H   stop starting runs after H hours (default 4; a whole number)
#   --only-short    the request of 16 + 16 tokens only
#   --foreground    do not go to the background
#
# Without --foreground it starts itself again in the background with nohup, writes its log to
# out/m5/m10-runs-TIME.log and prints that name. Each run's own log is out/m5/gpu-run-LABEL.log. The last
# line of the log is "M10 RUNS DONE: ..." or "M10 RUNS STOPPED: ...": a watcher ends on it.
#
# The configuration, the one that milestone M9 found fastest on such a machine
# (research/runs/M9-exit-test.md, run R5): SP1_WORKER_VERIFY_INTERMEDIATES=false,
# SP1_WORKER_USE_FIXED_PK=true and SP1_WORKER_NUM_CORE_WORKERS=8, every CPU of the container, and the
# level of the GPU server's log raised to debug for the targets of research/evidence/sp1-findings.md,
# section H15; the lines at level debug stay in the file of the proof's output. The first setting turns
# off SP1's own check of each shard proof: the final proof is still verified, here and on the laptop.
#
# The full request: its hints are too large for the bundle (1,273,118,720 bytes). They are made here
# with the native witness command of crates/host, and the line that command prints about them ("hints
# values ... sha256 ...") must be the line of the bundle, requests/512x512.hints.line, which the laptop
# wrote when it made the bundle, and the file must have that SHA-256, before anything is proved with them.
#
# The plan's stop rule: a run that fails is made once more, and a second failure ends the runs ("a proof
# that fails twice on a machine: give it back"). A proof that the verifier refuses ends them at once.
# The full request starts only if 1.3 times what the proof of 16 + 16 tokens projects for it, plus 5
# minutes, is left of the cap. The projection multiplies that proof's time by the prover gas of the full
# request over that of 16 + 16 tokens, both measured in SP1's executor on the laptop and given here as
# M10_GAS_RATIO (default 4.089: 38,556,036,711 over 9,429,216,220); it is an estimate for this decision
# only, not a figure of the record.
#
# For the tests (tests/m5/test_scripts.py): M10_RUN, a stand-in for scripts/m5-gpu-run.sh; M10_OUT,
# another folder than out/m5; M10_WITNESS, a stand-in for the witness command; M10_WEIGHTS, another
# weights file; M10_CAP_SECONDS, the time left in seconds.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

CAP_HOURS=4
FULL=1
FOREGROUND=0
ARGS=("$@")
while [ "$#" -gt 0 ]; do
  case "$1" in
    --cap-hours) CAP_HOURS="${2:-}"; shift ;;
    --only-short) FULL=0 ;;
    --foreground) FOREGROUND=1 ;;
    *) echo "unknown argument $1 (see the top of this script)" >&2; exit 2 ;;
  esac
  shift
done
case "$CAP_HOURS" in ''|*[!0-9]*|0) echo "--cap-hours: not a whole number of hours" >&2; exit 2 ;; esac

RUN="${M10_RUN:-scripts/m5-gpu-run.sh}"
OUT="${M10_OUT:-out/m5}"
WITNESS="${M10_WITNESS:-target/release/intgpt2}"
WEIGHTS="${M10_WEIGHTS:-out/gemma3-int.bin}"
GAS_RATIO="${M10_GAS_RATIO:-4.089}"
# Where scripts/m5-gpu-setup.sh installed Rust, for the build of the witness command.
export PATH="$HOME/.cargo/bin:$PATH"
mkdir -p "$OUT"

if [ "$FOREGROUND" = 0 ]; then
  LOG="$OUT/m10-runs-$(date -u +%Y%m%dT%H%M%SZ).log"
  nohup "$ROOT/scripts/m10-gpu-runs.sh" ${ARGS[@]+"${ARGS[@]}"} --foreground > "$LOG" 2>&1 < /dev/null &
  echo "started in the background, process $!; log: $LOG"
  exit 0
fi

CAP_S="${M10_CAP_SECONDS:-$((CAP_HOURS * 3600))}"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
stop() { echo "M10 RUNS STOPPED: $* ($(now), $SECONDS s)"; exit 1; }
left() { echo "$((CAP_S - SECONDS))"; }

# SP1's log, raised to level debug for the targets of research/evidence/sp1-findings.md, section H15.
DEBUG_LOG="info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug"
R5=(--env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true --env SP1_WORKER_NUM_CORE_WORKERS=8)

echo "M10 runs, $(now); time left $CAP_HOURS hours"
echo "machine: $(nproc 2>/dev/null || true) CPUs online; the quota of the container: $(cat /sys/fs/cgroup/cpu.max 2>/dev/null || echo none)"
lscpu 2>/dev/null | grep -E '^(Model name|Socket|Core|Thread|CPU\(s\)|NUMA node\(s\))' || true
grep -E '^(MemTotal|MemAvailable)' /proc/meminfo 2>/dev/null || true
echo "memory.max of the container: $(cat /sys/fs/cgroup/memory.max 2>/dev/null || echo none)"
df -Pk /dev/shm 2>/dev/null | tail -1 | awk '{ print "/dev/shm:", $2, "KiB" }' || true
echo "configuration: ${R5[*]}"
echo "SP1's log: RUST_LOG=$DEBUG_LOG"

# One run: label, request, cap in hours, then further options of scripts/m5-gpu-run.sh. Its log is
# $OUT/gpu-run-LABEL.log. Returns 0 if its proofs were made and verified, 3 if the verifier refused one.
one_run() {
  local label="$1" request="$2" cap="$3" log code=0
  shift 3
  log="$OUT/gpu-run-$label.log"
  echo "== $(now) run $label: $request ${*}"
  "$RUN" "$request" --model gemma3 --foreground --log --cap-hours "$cap" --label "$label" \
    --env "RUST_LOG=$DEBUG_LOG" "${R5[@]}" "$@" > "$log" 2>&1 || code=$?
  grep -E '^(RUN|AFFINITY|SERVER-ENV|SAMPLES|CPU|CONTAINER|RESULT prove|GPU RUN DONE|FAILED|CAP)' "$log" | sort -u || true
  if [ "$code" = 0 ] && grep -q '^GPU RUN DONE' "$log"; then
    echo "run $label: done ($(now))"
    return 0
  fi
  if grep -q '^REFUSED' "$log"; then
    echo "run $label: the verifier refused a proof ($(now))"
    return 3
  fi
  echo "run $label: failed, exit code $code ($(now))"
  return 1
}

# A run, made once more if it fails; the label of the run that made its proofs goes to DONE_LABEL.
DONE_LABEL=""
twice() {  # label, request, cap in hours, options
  local label="$1" code=0
  one_run "$@" || code=$?
  [ "$code" != 3 ] || stop "the verifier refused the proof of run $label"
  if [ "$code" = 1 ]; then
    echo "run $label: made once more"
    shift
    code=0
    one_run "$label-again" "$@" || code=$?
    [ "$code" != 3 ] || stop "the verifier refused the proof of run $label-again"
    [ "$code" = 0 ] || stop "run $label failed twice"
    label="$label-again"
  fi
  DONE_LABEL="$label"
}

# The proving time of a run's request, from the last RESULT line of its log with that prompt.
prove_s_of() {  # label, prompt
  grep "^RESULT prove .* prompt=$2 reply=$2 " "$OUT/gpu-run-$1.log" 2>/dev/null | tail -1 |
    sed -n 's/.* prove_s=\([0-9.]*\) .*/\1/p'
}

twice m10-16x16 16x16 1
SHORT="$DONE_LABEL"
T16="$(prove_s_of "$SHORT" 16)"
[ -n "$T16" ] || stop "no proving time in the log of run $SHORT"
echo "16 + 16 tokens: $T16 s of proving (run $SHORT)"

if [ "$FULL" = 1 ]; then
  echo "== $(now) the hints of 512 + 512 tokens"
  WANT_LINE="$(cat "$OUT/requests/512x512.hints.line" 2>/dev/null || true)"
  [ -n "$WANT_LINE" ] || stop "the bundle has no requests/512x512.hints.line"
  if [ -z "${M10_WITNESS:-}" ]; then
    cargo build --release --locked 2>&1 | grep -E '^(error|    Finished)' || true
  fi
  [ -x "$WITNESS" ] || stop "no witness command $WITNESS"
  "$WITNESS" witness --weights "$WEIGHTS" --request "$OUT/requests/512x512.txt" \
    --out "$OUT/requests/512x512.hints.bin" > "$OUT/m10-witness-512x512.txt" 2>&1 || stop "the witness command failed"
  cat "$OUT/m10-witness-512x512.txt"
  line="$(grep '^hints values ' "$OUT/m10-witness-512x512.txt" || true)"
  [ "$line" = "$WANT_LINE" ] || stop "the hints are not those the laptop made: $line"
  [ "$(sha256_of "$OUT/requests/512x512.hints.bin")" = "${line##* }" ] || stop "the file of the hints has another SHA-256"
  echo "IDENTICAL: the hints of 512 + 512 tokens made here are those of the bundle's line"

  PROJECTED="$(awk -v t="$T16" -v r="$GAS_RATIO" 'BEGIN { printf "%d", t * r + 0.5 }')"
  NEED="$(awk -v p="$PROJECTED" 'BEGIN { printf "%d", 1.3 * p + 300 + 0.5 }')"
  echo "the full request: $PROJECTED s projected ($T16 s times $GAS_RATIO); $NEED s needed, $(left) s left"
  [ "$(left)" -ge "$NEED" ] || stop "$(left) s left, less than the $NEED s the full request needs"
  CAP="$(( ($(left) + 3599) / 3600 ))"
  twice m10-full 512x512 "$CAP" --skip-smallest
  FULL_LABEL="$DONE_LABEL"
  T512="$(prove_s_of "$FULL_LABEL" 512)"
  echo "512 + 512 tokens: $T512 s of proving (run $FULL_LABEL)"
  echo "M10 RUNS DONE: 16 + 16 tokens in $T16 s and 512 + 512 tokens in $T512 s of proving ($(now), $SECONDS s)"
else
  echo "M10 RUNS DONE: 16 + 16 tokens in $T16 s of proving ($(now), $SECONDS s)"
fi
