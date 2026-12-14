#!/usr/bin/env bash
# Makes the proofs of milestone M5, part B, on the rented GPU machine, after scripts/m5-gpu-setup.sh.
#
#   scripts/m5-gpu-run.sh                        the smallest proof, then the request of 16 + 16 tokens
#   scripts/m5-gpu-run.sh 64x64                  the smallest proof, then 64 + 64 (or 512x512)
#   scripts/m5-gpu-run.sh smallest               the smallest proof alone
#   options: --cap-hours H   stop everything after H hours (default 3; a whole number)
#            --foreground    do not go to the background (for use inside tmux)
#            --log           show SP1's progress log
#   since milestone M9 (plan/BUILD-PLAN.md, "Milestone M9"):
#            --label NAME    the name of this run's configuration, printed in its RUN lines
#            --env NAME=VALUE  may be given more than once: a variable in the environment of the proving
#                            command and, because SP1's client starts the GPU server with its own
#                            environment, of the server (research/evidence/sp1-findings.md, section H15).
#                            NAME in capitals, VALUE without spaces. The server reads its settings from
#                            such variables (H15); RUST_LOG raises the level of its log
#            --cpus N        the proving command may run on N of the CPUs this script may run on, chosen
#                            one per core before a second CPU of the same core, with taskset; the GPU
#                            server and the executor it starts inherit that (H15). Default: every CPU
#            --skip-smallest no smallest proof first: for a run after one that made it on this machine
#   since milestone M10 (plan/BUILD-PLAN.md, "Milestone M10"):
#            --model NAME    gpt2 (the default) or gemma3: which model the bundle is of. It names the
#                            weights file (out/gemma3-int.bin), the verifier (the one built from
#                            crates/verifier-gemma3, which accepts the second guest program), the
#                            semantics identifier the verifier is told, the recorded commitment
#                            (tests/expected/gemma3-int.digests.txt) and the synthetic model of the
#                            smallest proof (gemma3-synth-c). Nothing else of a run differs
#   since milestone M12 (plan/BUILD-PLAN.md, "Milestone M12"):
#            NxPxR           a batch of N requests of P + R tokens in one proof, for example 8x16x16
#                            or 2x512x512, in place of the request: its request files are
#                            out/m5/requests/NxPxR.1.txt to NxPxR.N.txt, in the order of the batch, and
#                            its hints NxPxR.hints.bin, those of the requests one after the other. The
#                            proving command and the verifier are given every request file, in order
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
# utilisation in percent as nvidia-smi gives them, the resident memory in KiB of the GPU server
# and of the proving command as ps gives them, and since milestone M8 the use of the CPUs since the
# sample before: of the whole machine, in percent of all its CPUs, from the line `cpu` of /proc/stat
# (everything but idle and iowait over everything), and of the GPU server and of the proving command,
# in percent of one CPU, from the time each has run as /proc/PID/stat counts it (fields 14 and 15,
# user and system), over the time the machine's CPUs ran divided by their number. /proc and not ps:
# ps gives a process's CPU as an average over its whole life, and its time to the second. The first
# sample of a proof has no CPU columns, and a machine without /proc has none at all. Since milestone
# M9 five more columns: the time of the sample in seconds since 1970 (bash's EPOCHREALTIME), and from
# the container's /sys/fs/cgroup/cpu.stat (cgroup v2), since the sample before, the CPUs its processes
# used (usage_usec over the time between the two samples), the periods counted (nr_periods), those in
# which it was throttled (nr_throttled) and the seconds of throttling (throttled_usec); empty where the
# file or a counter is missing. At the end it prints, for every proof, its RUN line (the settings of the
# run: label, CPUs, the container's quota from cpu.max, every --env), its SAMPLES line with the largest
# of the samples, a CPU line and a CONTAINER line with averages, and its RESULT line again.
#
# Since milestone M9 the log also has, for each proof, an AFFINITY line with the CPUs that the proving
# command, the GPU server and the server's children (the executor of the guest) may run on, read from
# /proc/PID/status once each is seen, and a SERVER-ENV line with the value in the server's environment
# of each variable given with --env, read from /proc/PID/environ: no other variable of it is printed.
# The output of each proof is shown in the log without its lines at level debug, which stay in the
# file gpu-NAME-TIME.prove.txt; a line says how many were left out.
#
# The proofs, the output of each proof and the samples stay in out/m5 as gpu-REQUEST-TIME.*, with the
# UTC time of the start, so that a later run overwrites nothing; so does the log. Copy them off the
# machine before it is destroyed.
#
# Five runs are recorded, each on a rented GPU machine with one NVIDIA L40S, in the background: on
# 22 Nov 2026 (research/runs/M5-exit-test.md, part B) the smallest proof and the request of 16 + 16
# tokens, then the smallest proof again and the request of 64 + 64; on 23 Nov 2026, for milestone M6
# (research/runs/M6-exit-test.md), the smallest proof and the request of 512 + 512 tokens, with the
# default cap of 3 hours; and on 24 Nov 2026, for milestone M8 (research/runs/M8-exit-test.md), with
# the program of M7, --log and the CPU columns, the smallest proof and 16 + 16 tokens with --cap-hours 1,
# then the smallest proof and 512 + 512 with --cap-hours 2. They made each proof at the first try, so
# they did not use the second try, and they reached neither the time cap nor a refused proof; --log was
# part of the runs of M8 only. A proof that was copied off the machine was verified with
# scripts/m5-gpu-verify.sh, at commit cc8f146.
#
# For trying the script on another machine: M5_PROVER=cpu makes the same run
# with SP1's CPU prover (with any nvidia-smi on PATH, or none; scripts/m5-exit-test.sh, at commit cc8f146, did it
# with a stand-in). For the tests of this script (tests/m5/test_scripts.py): M5_SAMPLE_SECONDS, the
# interval of the samples; M5_CAP_SECONDS, the cap in seconds; M5_RETRY_SECONDS, the two minutes;
# M5_OUT, another folder than out/m5; M5_SP1, M5_VERIFY and M5_SERVER, stand-ins for the two commands
# and for the GPU server, M5_SOCKET the socket of the last; M5_WEIGHTS, another weights file; M5_PROC,
# another folder than /proc, with made-up files in its form; and since milestone M9 M5_CGROUP, another
# folder than /sys/fs/cgroup, M5_SYS, another folder than /sys, and M5_TASKSET and M5_PGREP, stand-ins
# for taskset and for pgrep, the last of which finds the GPU server and its children.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

PROVER="${M5_PROVER:-cuda}"
EVERY="${M5_SAMPLE_SECONDS:-5}"
CAP_HOURS=3
REQUEST=16x16
FOREGROUND=0
MORE=()
LABEL=-
CPUS=all
SKIP_SMALLEST=0
MODEL=gpt2
SETTINGS=()
ARGS=("$@")
while [ "$#" -gt 0 ]; do
  case "$1" in
    --cap-hours) CAP_HOURS="${2:-}"; shift ;;
    --foreground) FOREGROUND=1 ;;
    --log) MORE+=(--log) ;;
    --label) LABEL="${2:-}"; shift ;;
    --env) SETTINGS+=("${2:-}"); shift ;;
    --cpus) CPUS="${2:-}"; shift ;;
    --skip-smallest) SKIP_SMALLEST=1 ;;
    --model) MODEL="${2:-}"; shift ;;
    smallest|16x16|64x64|512x512) REQUEST="$1" ;;
    [1-9]x[1-9]*x[1-9]*)
      [[ "$1" =~ ^[1-9][0-9]*x[1-9][0-9]*x[1-9][0-9]*$ ]] || { echo "a batch is NxPxR: $1" >&2; exit 2; }
      REQUEST="$1" ;;
    *) echo "unknown argument $1 (see the top of this script)" >&2; exit 2 ;;
  esac
  shift
done
case "$CAP_HOURS" in ''|*[!0-9]*|0) echo "--cap-hours: not a whole number of hours" >&2; exit 2 ;; esac
case "$LABEL" in ''|*[!A-Za-z0-9_-]*) echo "--label: letters, digits, _ and - only" >&2; exit 2 ;; esac
case "$CPUS" in all) ;; ''|*[!0-9]*|0) echo "--cpus: a whole number of CPUs, at least 1" >&2; exit 2 ;; esac
for s in ${SETTINGS[@]+"${SETTINGS[@]}"}; do
  if ! [[ "$s" =~ ^[A-Z][A-Z0-9_]*=[^[:space:]]*$ ]]; then
    echo "--env: NAME=VALUE, NAME in capitals, no spaces: $s" >&2; exit 2
  fi
done
if [ "$SKIP_SMALLEST" = 1 ] && [ "$REQUEST" = smallest ]; then
  echo "--skip-smallest: then there is no proof to make" >&2; exit 2
fi

# What the model names: its verifier, its weights file, the semantics identifier the verifier is told
# (none for the integer GPT-2, whose identifier is the verifier's default), the file with the recorded
# commitment, and the synthetic model of the smallest proof.
case "$MODEL" in
  gpt2) MODEL_VERIFY=crates/verifier/target/release/intgpt2-verify; MODEL_WEIGHTS=out/gpt2-int.bin
        SEMANTICS=(); RECORDED=tests/expected/gpt2-int.digests.txt; SMALL=synth-c ;;
  gemma3) MODEL_VERIFY=crates/verifier-gemma3/target/release/intgpt2-verify; MODEL_WEIGHTS=out/gemma3-int.bin
        SEMANTICS=(--semantics intgemma3-v1); RECORDED=tests/expected/gemma3-int.digests.txt; SMALL=gemma3-synth-c ;;
  *) echo "--model: gpt2 or gemma3" >&2; exit 2 ;;
esac
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
SP1="${M5_SP1:-crates/sp1/target/release/intgpt2-sp1}"
VERIFY="${M5_VERIFY:-$MODEL_VERIFY}"
OUT="${M5_OUT:-out/m5}"
WEIGHTS="${M5_WEIGHTS:-$MODEL_WEIGHTS}"
SERVER="${M5_SERVER:-$HOME/.sp1/bin/sp1-gpu-server}"
SOCKET="${M5_SOCKET:-/tmp/sp1-cuda-0.sock}"          # crates/cuda/src/client.rs at SP1 6.10.0, for card 0
PROC="${M5_PROC:-/proc}"
CGROUP="${M5_CGROUP:-/sys/fs/cgroup}"
SYSFS="${M5_SYS:-/sys}"
TASKSET="${M5_TASKSET:-taskset}"
PGREP="${M5_PGREP:-pgrep}"
RETRY_S="${M5_RETRY_SECONDS:-120}"
REQUESTS="$OUT/requests"
mkdir -p "$OUT"
for f in "$SP1" "$VERIFY" "$REQUESTS/smallest.txt" "$REQUESTS/smallest.hints.bin"; do
  [ -e "$f" ] || { echo "missing: $f (scripts/m5-gpu-setup.sh makes it)" >&2; exit 1; }
done
# The request files of what is proved, each after its --request: one for a request, and for a batch
# NxPxR its N files in order (milestone M12).
REQUEST_ARGS=()
case "$REQUEST" in
  smallest) ;;
  *x*x*)
    for i in $(seq "${REQUEST%%x*}"); do REQUEST_ARGS+=(--request "$REQUESTS/$REQUEST.$i.txt"); done ;;
  *) REQUEST_ARGS=(--request "$REQUESTS/$REQUEST.txt") ;;
esac
if [ "$REQUEST" != smallest ]; then
  for f in "$WEIGHTS" "$REQUESTS/$REQUEST.hints.bin" ${REQUEST_ARGS[@]+"${REQUEST_ARGS[@]}"}; do
    [ "$f" = --request ] && continue
    [ -e "$f" ] || { echo "missing: $f (it comes with the bundle: scripts/m5-bundle.sh $REQUEST)" >&2; exit 1; }
  done
fi
# The CPUs this script may run on (Cpus_allowed_list of its own status), one number per line.
allowed_cpus() {
  { sed -n 's/^Cpus_allowed_list:[[:space:]]*//p' "$PROC/self/status" 2>/dev/null || true; } | tr ',' '\n' |
    awk -F- 'NF == 2 { for (i = $1; i <= $2; i++) print i; next } NF == 1 && $1 != "" { print $1 }'
}
# N of them, as a list for taskset: first one CPU of each core (package and core from sysfs, in the
# order of the CPUs' numbers), then a second of each, and so on.
choose_cpus() {  # n
  local c t
  allowed_cpus | while read -r c; do
    t="$SYSFS/devices/system/cpu/cpu$c/topology"
    echo "$c $(cat "$t/physical_package_id" 2>/dev/null || echo 0)-$(cat "$t/core_id" 2>/dev/null || echo "c$c")"
  done | awk '{ print seen[$2]++, $1 }' | sort -n -k1,1 -k2,2 | head -n "$1" | awk '{ print $2 }' |
    sort -n | paste -sd, -
}
# The container's quota of CPUs from cgroup v2's cpu.max ("QUOTA PERIOD" in microseconds, or "max PERIOD").
cpu_quota() {
  awk 'NR == 1 && $1 == "max" { print "max"; exit } NR == 1 && $2 > 0 { printf "%.2f\n", $1 / $2; exit }' \
    "$CGROUP/cpu.max" 2>/dev/null | grep . || echo none
}
ALLOWED="$(allowed_cpus | wc -l | tr -d ' ')"
PIN=()
LIST=all
if [ "$CPUS" != all ]; then
  if [ "$ALLOWED" -eq 0 ]; then
    echo "--cpus: cannot read the CPUs this script may run on ($PROC/self/status)" >&2; exit 2
  fi
  if [ "$CPUS" -gt "$ALLOWED" ]; then
    echo "--cpus: $CPUS asked for, this script may run on $ALLOWED" >&2; exit 2
  fi
  command -v "$TASKSET" >/dev/null 2>&1 || { echo "--cpus: no $TASKSET here" >&2; exit 2; }
  LIST="$(choose_cpus "$CPUS")"
  PIN=("$TASKSET" -c "$LIST")
fi

# Where m5-gpu-setup.sh put NVIDIA's runtime library, if the system had none.
export LD_LIBRARY_PATH="$ROOT/.tools/cuda-runtime-12.8.90${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

if [ "$FOREGROUND" = 0 ]; then
  LOG="$OUT/gpu-run-$REQUEST-$STAMP.log"
  nohup "$ROOT/scripts/m5-gpu-run.sh" ${ARGS[@]+"${ARGS[@]}"} --foreground > "$LOG" 2>&1 < /dev/null &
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

# The CPU time of the whole machine from the line `cpu` of /proc/stat, in ticks summed over its CPUs:
# "TOTAL IDLE CPUS", idle counting idle and iowait. Nothing if there is no such file.
machine_ticks() {
  awk '$1 == "cpu" { for (i = 2; i <= NF; i++) total += $i; idle = $5 + $6 }
       $1 ~ /^cpu[0-9]+$/ { cpus++ }
       END { if (cpus) print total, idle, cpus }' "$PROC/stat" 2>/dev/null || true
}
# The CPU time of one process in ticks, user and system, from /proc/PID/stat; its second field, the
# name in brackets, may hold spaces, so the fields are counted from after its closing bracket.
process_ticks() {  # pid
  [ -n "$1" ] || return 0
  sed 's/^.*) //' "$PROC/$1/stat" 2>/dev/null | awk '{ print $12 + $13 }' || true
}
PREV_MACHINE=""
PREV_SERVER=""
PREV_CHILD=""
PREV_CGROUP=""
# The counters of the container from cgroup v2's cpu.stat and the time, in microseconds:
# "TIME USAGE PERIODS THROTTLED THROTTLED_USEC", a counter that the file lacks left empty as "-".
cgroup_counts() {  # time in microseconds
  [ -r "$CGROUP/cpu.stat" ] || return 0
  awk -v now="$1" '$1 == "usage_usec" { u = $2 } $1 == "nr_periods" { p = $2 } $1 == "nr_throttled" { t = $2 }
       $1 == "throttled_usec" { w = $2 }
       END { if (u != "") print now, u, (p == "" ? "-" : p), (t == "" ? "-" : t), (w == "" ? "-" : w) }' \
    "$CGROUP/cpu.stat" 2>/dev/null || true
}
# The columns of the container since the sample before: CPUs used, periods, throttled periods, seconds.
cgroup_columns() {  # now, before (each the output of cgroup_counts)
  [ -n "$1" ] && [ -n "$2" ] || { echo ",,,"; return 0; }
  awk -v a="$1" -v b="$2" 'BEGIN {
    split(a, x, " "); split(b, y, " "); dt = x[1] - y[1]
    cpus = (dt > 0 && x[2] >= y[2]) ? sprintf("%.2f", (x[2] - y[2]) / dt) : ""
    per = (x[3] != "-" && y[3] != "-" && x[3] >= y[3]) ? x[3] - y[3] : ""
    thr = (x[4] != "-" && y[4] != "-" && x[4] >= y[4]) ? x[4] - y[4] : ""
    sec = (x[5] != "-" && y[5] != "-" && x[5] >= y[5]) ? sprintf("%.3f", (x[5] - y[5]) / 1e6) : ""
    printf "%s,%s,%s,%s\n", cpus, per, thr, sec }'
}
# Percent from two counts of ticks and the ticks of one CPU between them; nothing without both.
percent() {  # now, before, ticks
  if [ -n "$1" ] && [ -n "$2" ] && [ "${3:-0}" -gt 0 ] && [ "$1" -ge "$2" ]; then
    awk -v a="$1" -v b="$2" -v t="$3" 'BEGIN { printf "%.1f", 100 * (a - b) / t }'
  fi
}

# One sample: seconds, GPU memory MiB, GPU utilisation %, KiB of the server, KiB of the command, and
# since the sample before: CPU % of the machine, of the server and of the command (see the top).
sample() {  # seconds since the start of the proof
  local gpu server rss machine busy="" server_cpu="" child_cpu="" s_ticks c_ticks now cg
  now="${EPOCHREALTIME/,/.}"
  cg="$(cgroup_counts "$(awk -v t="$now" 'BEGIN { printf "%.0f", t * 1e6 }')")"
  gpu="$(nvidia-smi --query-gpu=memory.used,utilization.gpu --format=csv,noheader,nounits 2>/dev/null | head -1 | tr -d ' ' || true)"
  server="$("$PGREP" -x sp1-gpu-server 2>/dev/null | head -1 || true)"
  rss=0
  [ -z "$server" ] || rss="$(rss_of "$server")"
  machine="$(machine_ticks)"
  s_ticks="$(process_ticks "$server")"
  c_ticks="$(process_ticks "$CHILD")"
  if [ -n "$machine" ] && [ -n "$PREV_MACHINE" ]; then
    set -- "$1" $machine $PREV_MACHINE
    # $2 total, $3 idle, $4 cpus now; $5 total, $6 idle before
    local all=$(($2 - $5)) per_cpu=$((($2 - $5) / $4))
    busy="$(percent "$((all - ($3 - $6)))" 0 "$all")"
    server_cpu="$(percent "$s_ticks" "$PREV_SERVER" "$per_cpu")"
    child_cpu="$(percent "$c_ticks" "$PREV_CHILD" "$per_cpu")"
  fi
  PREV_MACHINE="$machine"
  PREV_SERVER="$s_ticks"
  PREV_CHILD="$c_ticks"
  local container
  container="$(cgroup_columns "$cg" "$PREV_CGROUP")"
  PREV_CGROUP="$cg"
  echo "$1,${gpu:-0,0},${rss:-0},$(rss_of "$CHILD"),$busy,$server_cpu,$child_cpu,$now,$container"
}

# The CPUs a process may run on, from its status; and, once each is seen, a line for the proving
# command, the GPU server and the server's children.
affinity_of() {  # pid
  sed -n 's/^Cpus_allowed_list:[[:space:]]*//p' "$PROC/$1/status" 2>/dev/null || true
}
SHOWN_SERVER=""
SHOWN_CHILDREN=""
show_processes() {  # name of the proof
  local server kids k list="" names="" s
  server="$("$PGREP" -x sp1-gpu-server 2>/dev/null | head -1 || true)"
  if [ -z "$SHOWN_SERVER" ] && [ -n "$server" ]; then
    SHOWN_SERVER=1
    echo "AFFINITY proof=$1 prove=$(affinity_of "$CHILD") gpu_server=$(affinity_of "$server")"
    for s in ${SETTINGS[@]+"${SETTINGS[@]}"}; do names="$names|${s%%=*}"; done
    if [ -n "$names" ]; then
      echo "SERVER-ENV proof=$1 $( (tr '\0' '\n' < "$PROC/$server/environ") 2>/dev/null |
        grep -E "^(${names#|})=" | sort | paste -sd' ' - )"
    fi
  fi
  if [ -z "$SHOWN_CHILDREN" ] && [ -n "$server" ]; then
    kids="$("$PGREP" -P "$server" 2>/dev/null || true)"
    if [ -n "$kids" ]; then
      SHOWN_CHILDREN=1
      for k in $kids; do list="$list $(cat "$PROC/$k/comm" 2>/dev/null || echo "?")=$(affinity_of "$k")"; done
      echo "AFFINITY proof=$1 gpu_server_children:$list"
    fi
  fi
}

# The settings of a run, for one proof.
run_line() {  # name of the proof
  local s line="RUN proof=$1 label=$LABEL cpus=$CPUS cpu_list=$LIST cpus_allowed=$ALLOWED cpu_quota=$(cpu_quota)"
  for s in ${SETTINGS[@]+"${SETTINGS[@]}"}; do line="$line env=$s"; done
  echo "$line"
}

# The output of a proof for the log, without the lines at level debug, which stay in the file.
show_output() {  # file
  awk '{ plain = $0; gsub(/\033\[[0-9;]*m/, "", plain) }
       plain ~ /^[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9:.]+Z +DEBUG / { n++; next }
       { print }
       END { if (n) printf "(%d lines at level debug left out here; they are in %s)\n", n, FILENAME }' "$1" | scrub
}

# Makes one proof. Returns the exit code of the proving command, or 124 when the time cap is reached.
# The request: one file, or for a batch (milestone M12) the word `batch`, which stands for the files
# of REQUEST_ARGS.
prove() {  # name, weights, request, hints
  local name="$1" started code=0
  local log="$OUT/gpu-$name-$STAMP.prove.txt" samples="$OUT/gpu-$name-$STAMP.samples.csv"
  run_line "$name"
  echo "start $(now): proof $name, prover $PROVER, compressed"
  echo "seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s" > "$samples"
  PREV_MACHINE=""
  PREV_SERVER=""
  PREV_CHILD=""
  PREV_CGROUP=""
  SHOWN_SERVER=""
  SHOWN_CHILDREN=""
  started=$SECONDS
  local requests=(--request "$3")
  [ "$3" = batch ] && requests=("${REQUEST_ARGS[@]}")
  env ${SETTINGS[@]+"${SETTINGS[@]}"} ${PIN[@]+"${PIN[@]}"} \
    "$SP1" prove --weights "$2" "${requests[@]}" --hints "$4" --proof "$OUT/gpu-$name-$STAMP.proof" \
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
    show_processes "$name"
    sleep "$EVERY"
  done
  if [ "$code" = 124 ]; then wait "$CHILD" 2>/dev/null || true; else wait "$CHILD" || code=$?; fi
  CHILD=""
  echo "end   $(now): proof $name, exit code $code, $((SECONDS - started)) s by the clock of this script"
  show_output "$log"
  return "$code"
}

# Starts a GPU server before the client does, for a machine on which the server needs more than the
# second the client gives it. The client starts one of its own all the same, connects to the socket
# at once, which is this one's, and works with it; its own stays idle and ends with it.
warm() {
  [ "$PROVER" = cuda ] || return 0
  rm -f "$SOCKET"
  env CUDA_VISIBLE_DEVICES=0 ${SETTINGS[@]+"${SETTINGS[@]}"} ${PIN[@]+"${PIN[@]}"} "$SERVER" \
    > "$OUT/gpu-server-$STAMP.txt" 2>&1 &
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
    smallest) sed -n 's/^commitment //p' "tests/fixtures/$SMALL.greedy.txt" ;;
    *) sed -n 's/^commitment //p' "$RECORDED" ;;
  esac
}

# Verifies a proof on this machine against public inputs.
verify() {  # name, request
  local name="$1" commitment
  commitment="$(recorded_commitment "$name")"
  echo "verifying the proof $name"
  local requests=(--request "$2")
  [ "$2" = batch ] && requests=("${REQUEST_ARGS[@]}")
  "$VERIFY" --proof "$OUT/gpu-$name-$STAMP.proof" "${requests[@]}" --commitment "$commitment" \
    ${SEMANTICS[@]+"${SEMANTICS[@]}"} | tee "$OUT/gpu-$name-$STAMP.verify.txt"
  [ "$(tail -1 "$OUT/gpu-$name-$STAMP.verify.txt")" = VERIFIED ]
}

# The largest value of each column of a file of samples; and the CPU columns, which since milestone M8
# are there, on average, in the line CPU, over the samples that have them.
samples_line() {  # name
  awk -F, -v name="$1" -v prover="$PROVER" '
    NR > 1 { for (i = 2; i <= 5; i++) if ($i + 0 > max[i]) max[i] = $i + 0; n++
             if ($6 != "") { k++; for (i = 6; i <= 8; i++) sum[i] += $i }
             if ($10 != "") { c++; cpus += $10 }
             if ($11 != "" && $12 != "") { per += $11; thr += $12; sec += $13 } }
    END { printf "SAMPLES proof=%s prover=%s samples=%d gpu_mem_mib=%d gpu_util_percent=%d gpu_server_rss_kib=%d prove_rss_kib=%d\n",
          name, prover, n, max[2], max[3], max[4], max[5]
          if (k) printf "CPU proof=%s samples=%d mean_cpu_busy_percent=%.1f mean_gpu_server_cpu_percent=%.1f mean_prove_cpu_percent=%.1f\n",
                        name, k, sum[6] / k, sum[7] / k, sum[8] / k
          if (c) printf "CONTAINER proof=%s samples=%d mean_cpus=%.2f periods=%d throttled_periods=%d throttled_s=%.3f\n",
                        name, c, cpus / c, per, thr, sec }' "$OUT/gpu-$1-$STAMP.samples.csv"
}

echo "request $REQUEST, prover $PROVER, time cap $CAP_HOURS hours, a sample every $EVERY s"
echo "configuration $LABEL: CPUs $CPUS ($LIST), $ALLOWED CPUs this script may run on, the container's quota $(cpu_quota) CPUs"
if command -v nvidia-smi >/dev/null 2>&1; then
  nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader
fi
uname -srm
if [ "$MODEL" = gpt2 ]; then "$SP1" program; else echo "model $MODEL"; "$SP1" program --arch "$MODEL"; fi

DONE=()
if [ "$SKIP_SMALLEST" = 0 ]; then
  attempts smallest "tests/fixtures/$SMALL.bin" "$REQUESTS/smallest.txt" "$REQUESTS/smallest.hints.bin" || {
    echo "FAILED: the smallest proof could not be made"
    exit 1
  }
  verify smallest "$REQUESTS/smallest.txt"
  DONE+=(smallest)
fi

if [ "$REQUEST" != smallest ]; then
  ONE="$REQUESTS/$REQUEST.txt"
  case "$REQUEST" in *x*x*) ONE=batch ;; esac
  attempts "$REQUEST" "$WEIGHTS" "$ONE" "$REQUESTS/$REQUEST.hints.bin" || {
    echo "FAILED: the proof of the request $REQUEST could not be made"
    exit 1
  }
  verify "$REQUEST" "$ONE"
  DONE+=("$REQUEST")
fi

printf '\n'
for name in "${DONE[@]}"; do
  run_line "$name"
  samples_line "$name"
  grep '^RESULT prove ' "$OUT/gpu-$name-$STAMP.prove.txt"
done
printf 'GPU RUN DONE: %d proof(s) made and verified, %d s\n' "${#DONE[@]}" "$SECONDS"
