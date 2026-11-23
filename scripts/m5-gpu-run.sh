#!/usr/bin/env bash
# Makes the proofs of milestone M5, part B, on the rented GPU machine, after scripts/m5-gpu-setup.sh.
#
#   scripts/m5-gpu-run.sh                        the smallest proof, then the request of 16 + 16 tokens
#   scripts/m5-gpu-run.sh 64x64                  the smallest proof, then 64 + 64 (or 512x512)
#   scripts/m5-gpu-run.sh smallest               the smallest proof alone
#   options: --cap-hours H   stop everything after H hours (default 3; a whole number)
#            --foreground    do not go to the background (for use inside tmux)
#            --log           show SP1's progress log
#
# Without --foreground the script starts itself again in the background with nohup, so that it
# survives the end of the shell, and prints the name of its log file, which `tail -f` follows.
#
# What it does: first the smallest proof, the checked guest on the synthetic model synth-c (the
# request and hints are in the bundle), to see whether SP1's CUDA prover works on this machine at
# all. Then the request. Each proof is made with `intgpt2-sp1 prove --prover cuda --kind compressed`
# and verified on this machine with `intgpt2-verify`, against the model commitment that the
# repository records. SP1's client gives the GPU server it starts one second to open its socket; a
# proof that fails within two minutes of its start is therefore tried again, up to three times in
# all, with a server started beforehand (`warm` below). While a proof is made, every 5 seconds one
# line goes to a file beside the log: seconds since the start, GPU memory in use in MiB and GPU
# utilisation in percent as nvidia-smi gives them, and the resident memory in KiB of the GPU server
# and of the proving command as ps gives them. At the end it prints the RESULT line of every proof
# again, and one SAMPLES line each with the largest of these.
#
# The proofs, the output of each proof and the samples stay in out/m5 as gpu-REQUEST-TIME.*, with the
# UTC time of the start, so that a later run overwrites nothing; so does the log. Copy them off the
# machine before it is destroyed.
#
# Three runs are recorded, each on a rented GPU machine with one NVIDIA L40S, in the background: on
# 22 Nov 2026 (research/runs/M5-exit-test.md, part B) the smallest proof and the request of 16 + 16
# tokens, then the smallest proof again and the request of 64 + 64; on 23 Nov 2026, for milestone M6
# (research/runs/M6-exit-test.md), the smallest proof and the request of 512 + 512 tokens, with the
# default cap of 3 hours. They made each proof at the first try, so they did not use the second try,
# and they reached neither the time cap nor a refused proof; --log was not part of them. A proof that
# was copied off the machine is verified with scripts/m5-gpu-verify.sh.
#
# For trying the script on another machine: M5_PROVER=cpu makes the same run
# with SP1's CPU prover (with any nvidia-smi on PATH, or none; scripts/m5-exit-test.sh does it with a
# stand-in). For the tests of this script (tests/m5/test_scripts.py): M5_SAMPLE_SECONDS, the
# interval of the samples; M5_CAP_SECONDS, the cap in seconds; M5_RETRY_SECONDS, the two minutes;
# M5_OUT, another folder than out/m5; M5_SP1, M5_VERIFY and M5_SERVER, stand-ins for the two commands
# and for the GPU server, M5_SOCKET the socket of the last; M5_WEIGHTS, another weights file.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

PROVER="${M5_PROVER:-cuda}"
EVERY="${M5_SAMPLE_SECONDS:-5}"
CAP_HOURS=3
REQUEST=16x16
FOREGROUND=0
MORE=()
while [ "$#" -gt 0 ]; do
  case "$1" in
    --cap-hours) CAP_HOURS="${2:-}"; shift ;;
    --foreground) FOREGROUND=1 ;;
    --log) MORE+=(--log) ;;
    smallest|16x16|64x64|512x512) REQUEST="$1" ;;
    *) echo "unknown argument $1 (see the top of this script)" >&2; exit 2 ;;
  esac
  shift
done
case "$CAP_HOURS" in ''|*[!0-9]*|0) echo "--cap-hours: not a whole number of hours" >&2; exit 2 ;; esac

STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
SP1="${M5_SP1:-crates/sp1/target/release/intgpt2-sp1}"
VERIFY="${M5_VERIFY:-crates/verifier/target/release/intgpt2-verify}"
OUT="${M5_OUT:-out/m5}"
WEIGHTS="${M5_WEIGHTS:-out/gpt2-int.bin}"
SERVER="${M5_SERVER:-$HOME/.sp1/bin/sp1-gpu-server}"
SOCKET="${M5_SOCKET:-/tmp/sp1-cuda-0.sock}"          # crates/cuda/src/client.rs at SP1 6.10.0, for card 0
RETRY_S="${M5_RETRY_SECONDS:-120}"
REQUESTS="$OUT/requests"
mkdir -p "$OUT"
for f in "$SP1" "$VERIFY" "$REQUESTS/smallest.txt" "$REQUESTS/smallest.hints.bin"; do
  [ -e "$f" ] || { echo "missing: $f (scripts/m5-gpu-setup.sh makes it)" >&2; exit 1; }
done
if [ "$REQUEST" != smallest ]; then
  for f in "$WEIGHTS" "$REQUESTS/$REQUEST.txt" "$REQUESTS/$REQUEST.hints.bin"; do
    [ -e "$f" ] || { echo "missing: $f (it comes with the bundle: scripts/m5-bundle.sh $REQUEST)" >&2; exit 1; }
  done
fi
# Where m5-gpu-setup.sh put NVIDIA's runtime library, if the system had none.
export LD_LIBRARY_PATH="$ROOT/.tools/cuda-runtime-12.8.90${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

if [ "$FOREGROUND" = 0 ]; then
  LOG="$OUT/gpu-run-$REQUEST-$STAMP.log"
  nohup "$ROOT/scripts/m5-gpu-run.sh" "$REQUEST" --cap-hours "$CAP_HOURS" --foreground ${MORE[@]+"${MORE[@]}"} > "$LOG" 2>&1 < /dev/null &
  echo "started in the background, process $!; log: $LOG"
  echo "follow it with: tail -f $LOG"
  exit 0
fi

CAP_S="${M5_CAP_SECONDS:-$((CAP_HOURS * 3600))}"
CHILD=""
WARM=""
# The GPU server is a child of the proving command; if that one is stopped from outside, the server
# may stay. It is stopped here by name, so that no card is held after the script has ended.
stop_all() {
  if [ -n "$CHILD" ]; then kill "$CHILD" 2>/dev/null || true; fi
  if [ -n "$WARM" ]; then kill "$WARM" 2>/dev/null || true; fi
  if [ "$PROVER" = cuda ]; then pkill -x sp1-gpu-server 2>/dev/null || true; fi
}
trap stop_all EXIT
trap 'exit 130' INT TERM

now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
rss_of() { ps -o rss= -p "$1" 2>/dev/null | tr -d ' ' || true; }

# One sample: seconds, GPU memory MiB, GPU utilisation %, KiB of the server, KiB of the command.
sample() {  # seconds since the start of the proof
  local gpu server rss
  gpu="$(nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader,nounits 2>/dev/null | head -1 | tr -d ' ' || true)"
  server="$(pgrep -x sp1-gpu-server 2>/dev/null | head -1 || true)"
  rss=0
  [ -z "$server" ] || rss="$(rss_of "$server")"
  echo "$1,${gpu:-0,0},${rss:-0},$(rss_of "$CHILD")"
}

# Makes one proof. Returns the exit code of the proving command, or 124 when the time cap is reached.
prove() {  # name, weights, request, hints
  local name="$1" started code=0
  local log="$OUT/gpu-$name-$STAMP.prove.txt" samples="$OUT/gpu-$name-$STAMP.samples.csv"
  echo "start $(now): proof $name, prover $PROVER, compressed"
  echo "seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib" > "$samples"
  started=$SECONDS
  "$SP1" prove --weights "$2" --request "$3" --hints "$4" --proof "$OUT/gpu-$name-$STAMP.proof" \
    --prover "$PROVER" --kind compressed ${MORE[@]+"${MORE[@]}"} > "$log" 2>&1 &
  CHILD=$!
  while kill -0 "$CHILD" 2>/dev/null; do
    if [ "$SECONDS" -gt "$CAP_S" ]; then
      echo "CAP: $CAP_S s are over; stopping the proof $name"
      kill "$CHILD" 2>/dev/null || true
      code=124
      break
    fi
    sample "$((SECONDS - started))" >> "$samples"
    sleep "$EVERY"
  done
  if [ "$code" = 124 ]; then wait "$CHILD" 2>/dev/null || true; else wait "$CHILD" || code=$?; fi
  CHILD=""
  echo "end   $(now): proof $name, exit code $code, $((SECONDS - started)) s by the clock of this script"
  scrub < "$log"
  return "$code"
}

# Starts a GPU server before the client does, for a machine on which the server needs more than the
# second the client gives it. The client starts one of its own all the same, connects to the socket
# at once, which is this one's, and works with it; its own stays idle and ends with it.
warm() {
  [ "$PROVER" = cuda ] || return 0
  rm -f "$SOCKET"
  CUDA_VISIBLE_DEVICES=0 "$SERVER" > "$OUT/gpu-server-$STAMP.txt" 2>&1 &
  WARM=$!
  local i
  for i in $(seq 60); do
    [ -S "$SOCKET" ] && break
    sleep 1
  done
  echo "a GPU server was started beforehand; its socket is $([ -S "$SOCKET" ] && echo there || echo missing) after $i s"
}
cool() {
  [ -n "$WARM" ] || return 0
  kill "$WARM" 2>/dev/null || true
  wait "$WARM" 2>/dev/null || true
  WARM=""
}

# A proof, with another try if it fails at once.
attempts() {  # name, weights, request, hints
  local attempt started
  for attempt in 1 2 3; do
    [ "$attempt" = 1 ] || warm
    started=$SECONDS
    if prove "$@"; then
      cool
      return 0
    fi
    cool
    echo "attempt $attempt of the proof $1 failed"
    [ "$SECONDS" -le "$CAP_S" ] || return 1
    [ "$((SECONDS - started))" -le "$RETRY_S" ] || return 1
  done
  return 1
}

# The model commitment that the repository records, which the verifier is given: not the one of the
# request file, which came with the bundle.
recorded_commitment() {  # name
  case "$1" in
    smallest) sed -n 's/^commitment //p' tests/fixtures/synth-c.greedy.txt ;;
    *) sed -n 's/^commitment //p' tests/expected/gpt2-int.digests.txt ;;
  esac
}

# Verifies a proof on this machine against public inputs.
verify() {  # name, request
  local name="$1" commitment
  commitment="$(recorded_commitment "$name")"
  echo "verifying the proof $name"
  "$VERIFY" --proof "$OUT/gpu-$name-$STAMP.proof" --request "$2" --commitment "$commitment" |
    tee "$OUT/gpu-$name-$STAMP.verify.txt"
  [ "$(tail -1 "$OUT/gpu-$name-$STAMP.verify.txt")" = VERIFIED ]
}

# The largest value of each column of a file of samples.
samples_line() {  # name
  awk -F, -v name="$1" -v prover="$PROVER" '
    NR > 1 { for (i = 2; i <= 5; i++) if ($i + 0 > max[i]) max[i] = $i + 0; n++ }
    END { printf "SAMPLES proof=%s prover=%s samples=%d gpu_mem_mib=%d gpu_util_percent=%d gpu_server_rss_kib=%d prove_rss_kib=%d\n",
          name, prover, n, max[2], max[3], max[4], max[5] }' "$OUT/gpu-$1-$STAMP.samples.csv"
}

echo "request $REQUEST, prover $PROVER, time cap $CAP_HOURS hours, a sample every $EVERY s"
if command -v nvidia-smi >/dev/null 2>&1; then
  nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader
fi
uname -srm
"$SP1" program

DONE=()
attempts smallest tests/fixtures/synth-c.bin "$REQUESTS/smallest.txt" "$REQUESTS/smallest.hints.bin" || {
  echo "FAILED: the smallest proof could not be made"
  exit 1
}
verify smallest "$REQUESTS/smallest.txt"
DONE+=(smallest)

if [ "$REQUEST" != smallest ]; then
  attempts "$REQUEST" "$WEIGHTS" "$REQUESTS/$REQUEST.txt" "$REQUESTS/$REQUEST.hints.bin" || {
    echo "FAILED: the proof of the request $REQUEST could not be made"
    exit 1
  }
  verify "$REQUEST" "$REQUESTS/$REQUEST.txt"
  DONE+=("$REQUEST")
fi

printf '\n'
for name in "${DONE[@]}"; do
  samples_line "$name"
  grep '^RESULT prove ' "$OUT/gpu-$name-$STAMP.prove.txt"
done
printf 'GPU RUN DONE: %d proof(s) made and verified, %d s\n' "${#DONE[@]}" "$SECONDS"
