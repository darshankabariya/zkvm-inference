#!/usr/bin/env bash
# Everything that milestone M12, part B, does on the rented GPU machine, in one script that needs
# nobody (plan/BUILD-PLAN.md, "Milestone M12", "Part B"): the set-up of two checkouts, the patched GPU
# server, every proof of the list, each verified here, the executor run that the laptop cannot make,
# the two serving runs, and one archive of the results, made again after every step.
#
# On the machine, in the folder that scripts/m12-bundle.sh packed (m12-bundle, after `tar xf` and
# `sha256sum -c SHA256SUMS`):
#
#   bash m12-gpu-all.sh [--cap-hours H] [--foreground] [--skip-serving] [--only-setup]
#                       [--released-only] [--skip-batch] [--skip-executor] [--skip-new-short]
#                       [--min-cpus N] [--gate-control S] [--gpt2-only]
#
#   --cap-hours H    start no proof that would not end within H hours of the start (default 6)
#   --foreground     do not go to the background
#   --skip-serving   leave the two serving runs out
#   --only-setup     stop after the set-up and the build of the patched server
#   --released-only  do not build the patched GPU server: every proof with SP1's released one
#   --skip-batch     leave the batches of eight requests out
#   --skip-executor  leave the executor run of two full requests out
#   --skip-new-short leave the proofs of the programs of M12 on 16 + 16 tokens out; the estimates for
#                    the cap are then made from the control's times
#   --min-cpus N     stop before the set-up if the container's quota is under N CPUs (the plan of M12
#                    asks for 32; the first machine of part B had 30.72, which this script only printed)
#   --gate-control S stop after the control of GPT-2 124M if it took more than S seconds: the machine
#                    is then not the one wanted, and nothing more is made on it
#   --gpt2-only      GPT-2 124M alone: every step of Gemma 3 270M is left out (its control, its proofs,
#                    the executor run, its serving run), and the bundle need not hold its weights file
#                    (scripts/m12-bundle.sh --gpt2-only); both guest programs are still built and checked
# Six of these were added for the machines after the exit test (research/runs/M12-full-requests.md):
# the full requests proved again on a machine that the control shows to be as fast as that of M9.
# --gpt2-only was added for one card's run of GPT-2 124M alone (research/runs/rtx-pro-6000-gpt2.md).
#
# Without --foreground it starts itself again in the background with nohup and prints the name of
# its log, m12-all.log in the bundle's folder. The last line of that log is `M12 ALL DONE: ...` or
# `M12 ALL STOPPED: ...`; a watcher ends on either. After every step it writes m12-results.tar
# beside the log (first under another name, then moved into place): the logs, the proofs, what the
# verifier said, the samples, the server's lines at level debug compressed with xz (with gzip where
# there is no xz), the file
# DONE.txt with one line for each step that ended, and proofs.txt, which names the proof file of
# each run with its size and SHA-256. The laptop copies that file while the machine
# goes on, and gives the machine back when the last line is there; the machine never stops itself.
#
# The list, cheapest information first. "R5" is the configuration of milestone M9's fastest run
# (SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true,
# SP1_WORKER_NUM_CORE_WORKERS=8), used for every proof, with SP1's log at level debug for the
# targets of research/evidence/sp1-findings.md, section H15.
#
#   setup      the M12 checkout (scripts/m5-gpu-setup.sh), the checkout of the baseline commit with
#              the guest programs of milestones M7 and M10, and the patched GPU server
#              (scripts/m12-gpu-server-build.sh, 45 minutes at most), the last two side by side
#   smallest   the smallest proof, of a synthetic model: does SP1's CUDA prover work here at all
#   control    item 4: the programs of M9 and M10 on 16 + 16 tokens, both models, the released server
#   new        the programs of M12 on 16 + 16 tokens, both models, the released server
#   patched    item 1: the same two with the patched server; and, for GPT-2 124M, once more with the
#              patched server told to take the permit first as the release does (the build without
#              the change), and once with 8 pinned buffers if the machine has 100 GB of memory
#   batch      item 2: eight requests of 16 + 16 tokens in one proof, both models, the better server
#   executor   two requests of 512 + 512 tokens of the second model in SP1's executor, for its
#              cycles and prover gas: the run that needs more memory than the laptop has
#   full       the full request of 512 + 512 tokens, both models, the better server
#   serving    both models with vLLM, by scripts/serve-gpt2-gpu.sh and scripts/serve-gemma3-gpu.sh
#
# "The better server" is the patched one if its two proofs of 16 + 16 tokens were made and verified
# and took less time together than the released server's two; otherwise the released one. One proof
# of each: the choice is a rule for going on, not a finding.
#
# The plan's stop rules, as this script keeps them: a proof that fails is made once more, and a
# second failure ends the list; a proof that the verifier refuses ends the list, unless it was made
# with the patched server, which is then dropped and the list goes on with the released one; a
# patched server that does not build is dropped the same way; a proof is started only if 1.3 times
# its estimate plus 5 minutes is left of the cap. The estimates are for these decisions only.
#
# Nothing here contacts the rental provider, and nothing of the rental is printed. Gemma 3 270M is
# Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms), which
# bind whoever copies its files to a machine and runs this.
set -euo pipefail
BUNDLE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$BUNDLE"

CAP_HOURS=6
FOREGROUND=0
SERVING=1
ONLY_SETUP=0
RELEASED_ONLY=0
BATCH=1
EXECUTOR=1
NEW_SHORT=1
MIN_CPUS=0
GATE=""
GPT2_ONLY=0
ARGS=("$@")
while [ "$#" -gt 0 ]; do
  case "$1" in
    --cap-hours) CAP_HOURS="${2:-}"; shift ;;
    --foreground) FOREGROUND=1 ;;
    --skip-serving) SERVING=0 ;;
    --only-setup) ONLY_SETUP=1 ;;
    --released-only) RELEASED_ONLY=1 ;;
    --skip-batch) BATCH=0 ;;
    --skip-executor) EXECUTOR=0 ;;
    --skip-new-short) NEW_SHORT=0 ;;
    --min-cpus) MIN_CPUS="${2:-}"; shift ;;
    --gate-control) GATE="${2:-}"; shift ;;
    --gpt2-only) GPT2_ONLY=1 ;;
    *) echo "unknown argument $1 (see the top of this script)" >&2; exit 2 ;;
  esac
  shift
done
case "$CAP_HOURS" in ''|*[!0-9]*|0) echo "--cap-hours: a whole number of hours" >&2; exit 2 ;; esac
case "$MIN_CPUS" in ''|*[!0-9]*) echo "--min-cpus: a whole number of CPUs" >&2; exit 2 ;; esac
case "$GATE" in *[!0-9]*) echo "--gate-control: a whole number of seconds" >&2; exit 2 ;; esac

# The models of the list: both, or GPT-2 124M alone.
MODELS=(gpt2 gemma3)
[ "$GPT2_ONLY" = 0 ] || MODELS=(gpt2)

LOG="$BUNDLE/m12-all.log"
if [ "$FOREGROUND" = 0 ]; then
  nohup bash "$BUNDLE/m12-gpu-all.sh" ${ARGS[@]+"${ARGS[@]}"} --foreground > "$LOG" 2>&1 < /dev/null &
  echo "started in the background, process $!; log: $LOG"
  exit 0
fi

CAP_S="${M12_CAP_SECONDS:-$((CAP_HOURS * 3600))}"
NEW="$BUNDLE/work/zkvm-inference"            # the checkout of milestone M12
OLD="$BUNDLE/work/baseline/zkvm-inference"   # the checkout of the baseline commit
RES="$BUNDLE/results"
SERVER="$HOME/.sp1/bin/sp1-gpu-server"
export PATH="$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH"
mkdir -p "$RES" "$BUNDLE/work/baseline"
: > "$RES/DONE.txt"

now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
left() { echo "$((CAP_S - SECONDS))"; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
done_line() { echo "$(now) $SECONDS $*" >> "$RES/DONE.txt"; echo "DONE $*"; }

# One archive of the results so far, replaced in one step so that a copy never reads half a file.
# The proofs and the logs; not the weights, the hints or the builds.
pack() {
  local dir tmp="$BUNDLE/m12-results.tar.part"
  cp "$LOG" "$RES/m12-all.log" 2>/dev/null || true
  for dir in "$NEW/out/m12/gpt2" "$NEW/out/m12/gemma3" "$OLD/out/m12/gpt2" "$OLD/out/m12/gemma3"; do
    [ -d "$dir" ] || continue
    # The server's lines at level debug are large: compressed once, the original kept for the tables.
    find "$dir" -maxdepth 1 -name 'gpu-*.prove.txt' -size +1M 2>/dev/null | while read -r f; do
      [ -f "$f.xz" ] || [ -f "$f.gz" ] || xz -T0 -3 -k "$f" 2>/dev/null || gzip -k "$f" 2>/dev/null || true
    done
  done
  ( cd "$BUNDLE" && find results work/zkvm-inference/out/m12 work/baseline/zkvm-inference/out/m12 \
      -type f \( -name '*.proof' -o -name '*.log' -o -name '*.txt' -o -name '*.csv' -o -name '*.xz' -o -name '*.gz' \
                 -o -name '*.line' -o -name '*.lines' \) ! -size +200M 2>/dev/null \
      | grep -v -e '/requests/' -e '/sp1-src/' -e '\.prove\.txt$' | sort > "$RES/files.txt" || true
    # The small outputs of proofs go in as they are; the large ones only as .xz.
    find work -type f -name 'gpu-*.prove.txt' ! -size +1M 2>/dev/null | sort >> "$RES/files.txt" || true
    tar -cf "$tmp" -T "$RES/files.txt" 2>/dev/null || true )
  mv -f "$tmp" "$BUNDLE/m12-results.tar"
  sha "$BUNDLE/m12-results.tar" > "$BUNDLE/m12-results.tar.sha256"
}
ENDED=0
stop() { ENDED=1; echo "M12 ALL STOPPED: $* ($(now), $SECONDS s)"; pack; echo "M12 ALL STOPPED: $* ($(now), $SECONDS s)"; exit 1; }
# The last line of the log is always one of the two that a watcher waits for, also when a command
# fails where nothing catches it.
trap 'code=$?; if [ "$ENDED" = 0 ]; then ENDED=1; pack || true; echo "M12 ALL STOPPED: the script ended with exit code $code ($(now), $SECONDS s)"; fi' EXIT

echo "M12 part B, $(now); the cap: $CAP_S s; the models: ${MODELS[*]}"
nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader || stop "no nvidia-smi"
echo "machine: $(nproc) CPUs online; the quota of the container: $(cat /sys/fs/cgroup/cpu.max 2>/dev/null || echo none)"
lscpu | grep -E '^(Model name|Socket|Core|Thread|CPU\(s\)|NUMA node\(s\))' || true
grep -E '^(MemTotal|MemAvailable)' /proc/meminfo || true
echo "memory.max of the container: $(cat /sys/fs/cgroup/memory.max 2>/dev/null || echo none)"
df -Pk /dev/shm | tail -1 | awk '{ print "/dev/shm:", $2, "KiB" }'
uname -srm
MEM_GB="$(awk '/^MemTotal/ { printf "%d", $2 / 1048576 }' /proc/meminfo 2>/dev/null || echo 0)"
# The CPUs that the container may use: its quota over its period, or every CPU where there is no quota.
QUOTA_CPUS="$(awk -v n="$(nproc)" '{ if ($1 == "max" || $2 + 0 == 0) printf "%.2f", n; else printf "%.2f", $1 / $2 }' /sys/fs/cgroup/cpu.max 2>/dev/null || nproc)"
echo "the container may use $QUOTA_CPUS CPUs; asked for: at least $MIN_CPUS"
awk -v q="$QUOTA_CPUS" -v m="$MIN_CPUS" 'BEGIN { exit !(q + 0 >= m + 0) }' || stop "the container's quota is $QUOTA_CPUS CPUs, under the $MIN_CPUS asked for"

# ---------------------------------------------------------------------------------------------
# Set-up
# ---------------------------------------------------------------------------------------------
echo "== $(now) set-up: the checkout of milestone M12"
sha256sum -c SHA256SUMS > "$RES/bundle-sums.txt" 2>&1 || stop "a file of the bundle has another SHA-256"
echo "the bundle's files have their SHA-256 ($(grep -c ': OK$' "$RES/bundle-sums.txt") files)"
for model in "${MODELS[@]}"; do
  [ -f "$model-int.bin" ] || stop "the bundle has no $model-int.bin (a bundle of GPT-2 124M alone needs --gpt2-only)"
done
[ -d "$NEW" ] || tar -xf repo.tar -C "$BUNDLE/work"
[ -d "$OLD" ] || tar -xf baseline.tar -C "$BUNDLE/work/baseline"
echo "commit of M12: $(cat commit.txt); baseline commit: $(cat baseline-commit.txt)"
( cd "$NEW" && scripts/m5-gpu-setup.sh "$BUNDLE" ) > "$RES/setup-new.log" 2>&1 || {
  tail -5 "$RES/setup-new.log"; stop "the set-up of the M12 checkout failed"; }
grep -E '^(PROGRAM|IDENTICAL|SET UP|sp1-gpu-server|rustc|cargo)' "$RES/setup-new.log" || true
cp "$SERVER" "$BUNDLE/sp1-gpu-server.released"
echo "the released GPU server: $(wc -c < "$SERVER") bytes, sha256 $(sha "$SERVER")"
done_line setup-new
pack

echo "== $(now) set-up: the baseline checkout and the patched GPU server, side by side"
# What the server's build needs, installed here and not by its script, which runs beside another
# script that uses apt-get: cmake, Go, clang with libclang, pkg-config, the headers of OpenSSL; and xz
# for the archive of the results.
export DEBIAN_FRONTEND=noninteractive
if [ "$RELEASED_ONLY" = 1 ]; then
  apt-get install -y -q --no-install-recommends xz-utils > "$RES/apt-server.log" 2>&1 || echo "NOTE: apt-get could not install xz"
  echo "the patched GPU server is not built: --released-only" > "$RES/server-build.log"
  false &
else
  apt-get install -y -q --no-install-recommends cmake golang-go clang libclang-dev pkg-config libssl-dev xz-utils \
    > "$RES/apt-server.log" 2>&1 || echo "NOTE: apt-get could not install every package the server's build needs"
  ( cd "$NEW" && M12_NO_APT=1 scripts/m12-gpu-server-build.sh --out "$BUNDLE/server" ) > "$RES/server-build.log" 2>&1 &
fi
BUILD=$!
# The baseline's own set-up, with the guest programs of M7 and M10 and the same weights files.
mkdir -p baseline-bundle
cp baseline-guests/intgpt2-guest baseline-guests/intgemma3-guest baseline-bundle/
for model in "${MODELS[@]}"; do ln -sf "$BUNDLE/$model-int.bin" baseline-bundle/; done
[ -d baseline-bundle/requests ] || cp -r requests baseline-bundle/requests
( cd "$OLD" && scripts/m5-gpu-setup.sh "$BUNDLE/baseline-bundle" ) > "$RES/setup-old.log" 2>&1 || {
  tail -5 "$RES/setup-old.log"; stop "the set-up of the baseline checkout failed"; }
grep -E '^(PROGRAM|IDENTICAL|SET UP)' "$RES/setup-old.log" || true
done_line setup-old
# The native commands of both checkouts, for the witness.
for tree in "$NEW" "$OLD"; do
  ( cd "$tree" && cargo build --release --locked 2>&1 | grep -E '^(error|    Finished)' ) || stop "the native build failed in $tree"
done

# The requests and the hints of every run, in a folder for each checkout and model, as
# scripts/m5-gpu-run.sh expects them (M5_OUT). The hints are made here, and the line that the
# witness prints about them must be the laptop's line of the bundle (hints.lines).
hints_line() {  # name in hints.lines, file with the witness's output
  local want got
  want="$(sed -n "s/^$1 //p" "$BUNDLE/hints.lines")"
  got="$(grep '^hints values ' "$2" || true)"
  [ -n "$want" ] && [ "$got" = "$want" ] || stop "the hints of $1 are not those the laptop made: $got"
}
prepare() {  # checkout, model
  local tree="$1" model="$2" out="$1/out/m12/$2" w="$1/out/$2-int.bin" int="$1/target/release/intgpt2" small i
  case "$model" in gpt2) small=synth-c ;; gemma3) small=gemma3-synth-c ;; esac
  mkdir -p "$out/requests"
  ( cd "$tree"
    "$int" make-request --weights "tests/fixtures/$small.bin" --tokens "tests/fixtures/$small.tokens.txt" \
      --id s0 --prompt 4 --new 5 > "$out/requests/smallest.txt"
    "$int" witness --weights "tests/fixtures/$small.bin" --request "$out/requests/smallest.txt" \
      --out "$out/requests/smallest.hints.bin" > /dev/null
    cp "tests/requests/$model-16x16.txt" "$out/requests/16x16.txt"
    "$int" witness --weights "$w" --request "$out/requests/16x16.txt" --out "$out/requests/16x16.hints.bin" \
      > "$out/witness-16x16.txt" 2>&1 )
  hints_line "$model-16x16" "$out/witness-16x16.txt"
  [ "$tree" = "$NEW" ] || return 0
  ( cd "$tree"
    cp "tests/requests/$model-512x512.txt" "$out/requests/512x512.txt"
    "$int" witness --weights "$w" --request "$out/requests/512x512.txt" --out "$out/requests/512x512.hints.bin" \
      > "$out/witness-512x512.txt" 2>&1
    cp "tests/requests/$model-16x16.txt" "$out/requests/8x16x16.1.txt"
    for i in 2 3 4 5 6 7 8; do cp "tests/requests/$model-16x16-p0$i.txt" "$out/requests/8x16x16.$i.txt"; done
    "$int" witness --weights "$w" $(for i in 1 2 3 4 5 6 7 8; do printf -- '--request %s ' "$out/requests/8x16x16.$i.txt"; done) \
      --out "$out/requests/8x16x16.hints.bin" > "$out/witness-8x16x16.txt" 2>&1 )
  hints_line "$model-512x512" "$out/witness-512x512.txt"
  hints_line "$model-8x16x16" "$out/witness-8x16x16.txt"
}
for model in "${MODELS[@]}"; do prepare "$OLD" "$model"; prepare "$NEW" "$model"; done
echo "IDENTICAL: the hints made here are those of the laptop's lines, for every run"
done_line hints

PATCHED=0
if wait "$BUILD"; then
  if [ -x "$BUNDLE/server/sp1-gpu-server.patched" ]; then PATCHED=1; fi
fi
grep -E '^(nvcc|cmake|go|rustc|SP1 at|patch applied|sp1 |patch sha256|server |seconds|SERVER)' "$RES/server-build.log" || true
cp "$BUNDLE/server/build.txt" "$RES/server-build.txt" 2>/dev/null || true
if [ "$PATCHED" = 1 ]; then done_line server-built; else echo "the patched GPU server was not built: item 1's runs are left out"; done_line server-not-built; fi
pack
if [ "$ONLY_SETUP" = 1 ]; then ENDED=1; echo "M12 ALL DONE: the set-up only ($(now), $SECONDS s)"; exit 0; fi

# ---------------------------------------------------------------------------------------------
# The runs
# ---------------------------------------------------------------------------------------------
DEBUG_LOG="info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug"
R5=(--env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true --env SP1_WORKER_NUM_CORE_WORKERS=8)

# Puts one of the two GPU servers where SP1's client starts it.
use_server() {  # released | patched
  pkill -x sp1-gpu-server 2>/dev/null && sleep 2 || true
  cp -f "$BUNDLE/$( [ "$1" = patched ] && echo server/sp1-gpu-server.patched || echo sp1-gpu-server.released )" "$SERVER"
  chmod +x "$SERVER"
}

# One run: label, checkout, model, request, server, then further options of scripts/m5-gpu-run.sh.
# Its log is OUT/gpu-run-LABEL.log, OUT the folder of its checkout and model. Returns 0 if its proof
# was made and verified, 3 if the verifier refused it, 1 otherwise.
one_run() {
  local label="$1" tree="$2" model="$3" request="$4" server="$5" out log code=0 cap proof
  shift 5
  out="$tree/out/m12/$model"
  log="$out/gpu-run-$label.log"
  cap="$(( ($(left) + 3599) / 3600 ))"
  [ "$cap" -ge 1 ] || cap=1
  use_server "$server"
  echo "== $(now) run $label: $model $request, the $server GPU server (sha256 $(sha "$SERVER")) ${*}"
  ( cd "$tree" && M5_OUT="out/m12/$model" scripts/m5-gpu-run.sh "$request" --model "$model" --foreground --log \
      --cap-hours "$cap" --label "$label" --env "RUST_LOG=$DEBUG_LOG" "${R5[@]}" "$@" ) > "$log" 2>&1 || code=$?
  grep -E '^(RUN|AFFINITY|SERVER-ENV|SAMPLES|CPU|CONTAINER|RESULT prove|GPU RUN DONE|FAILED|CAP|REFUSED|VERIFIED)' "$log" | sort -u || true
  if [ "$code" = 0 ] && grep -q '^GPU RUN DONE' "$log"; then
    # Which file is the proof of this run: the newest proof of that request in the folder.
    proof="$(ls -t "$out"/gpu-"$request"-*.proof 2>/dev/null | head -1)"
    [ -z "$proof" ] || echo "$label $model $request $server ${proof#"$BUNDLE"/} $(wc -c < "$proof" | tr -d ' ') $(sha "$proof")" >> "$RES/proofs.txt"
    return 0
  fi
  if grep -q '^REFUSED' "$log"; then return 3; fi
  echo "run $label: failed, exit code $code"
  return 1
}

# A run, made once more if it fails. The label of the run that made its proof goes to DONE_LABEL.
# With `soft` as the first word a second failure or a refusal is returned, not the end of the list.
DONE_LABEL=""
twice() {
  local soft=0 code=0 label
  if [ "$1" = soft ]; then soft=1; shift; fi
  label="$1"
  one_run "$@" || code=$?
  if [ "$code" = 1 ]; then
    echo "run $label: made once more"
    shift
    code=0
    one_run "$label-again" "$@" || code=$?
    label="$label-again"
  fi
  if [ "$code" != 0 ]; then
    [ "$soft" = 1 ] && return "$code"
    [ "$code" = 3 ] && stop "the verifier refused the proof of run $label"
    stop "run $label failed twice"
  fi
  DONE_LABEL="$label"
  done_line "run $label"
  pack
}

# The proving time of a run, from the last RESULT line of its log.
prove_s() {  # checkout, model, label
  grep '^RESULT prove ' "$1/out/m12/$2/gpu-run-$3.log" 2>/dev/null | tail -1 | sed -n 's/.* prove_s=\([0-9.]*\) .*/\1/p'
}
# Starts a proof only if 1.3 times its estimate plus 5 minutes is left.
enough() {  # what, estimate in seconds
  local need
  need="$(awk -v e="$2" 'BEGIN { printf "%d", 1.3 * e + 300 + 0.5 }')"
  echo "$1: $2 s estimated, $need s needed, $(left) s left"
  [ "$(left)" -ge "$need" ]
}

echo "== $(now) the smallest proof"
twice m12-smallest "$NEW" gpt2 smallest released

echo "== $(now) the control (item 4): the programs of M9 and M10, the released server"
twice control-gpt2 "$OLD" gpt2 16x16 released --skip-smallest
C_GPT2="$(prove_s "$OLD" gpt2 "$DONE_LABEL")"
if [ -n "$GATE" ]; then
  echo "GATE: the control of GPT-2 124M took $C_GPT2 s; the gate is $GATE s"
  awk -v t="$C_GPT2" -v g="$GATE" 'BEGIN { exit !(t + 0 <= g + 0) }' \
    || stop "the control of GPT-2 124M took $C_GPT2 s, more than the $GATE s of the gate: nothing more is made on this machine"
fi
C_GEMMA=""; N_GEMMA=""
if [ "$GPT2_ONLY" = 0 ]; then
  twice control-gemma3 "$OLD" gemma3 16x16 released --skip-smallest
  C_GEMMA="$(prove_s "$OLD" gemma3 "$DONE_LABEL")"
else
  echo "the control of Gemma 3 270M: left out (--gpt2-only)"; done_line "skipped control-gemma3"
fi
echo "CONTROL prove_s gpt2=$C_GPT2 gemma3=${C_GEMMA:-none}"

echo "== $(now) the programs of M12 on 16 + 16 tokens, the released server"
if [ "$NEW_SHORT" = 1 ]; then
  twice new-gpt2 "$NEW" gpt2 16x16 released --skip-smallest
  N_GPT2="$(prove_s "$NEW" gpt2 "$DONE_LABEL")"
  if [ "$GPT2_ONLY" = 0 ]; then
    twice new-gemma3 "$NEW" gemma3 16x16 released --skip-smallest
    N_GEMMA="$(prove_s "$NEW" gemma3 "$DONE_LABEL")"
  fi
  echo "NEW prove_s gpt2=$N_GPT2 gemma3=${N_GEMMA:-none}"
else
  # Not proved here: the control's times stand in, for the estimates of the cap only.
  N_GPT2="$C_GPT2"; N_GEMMA="$C_GEMMA"
  echo "left out (--skip-new-short); for the estimates: the control's times, gpt2=$N_GPT2 gemma3=${N_GEMMA:-none}"
  done_line "skipped new-gpt2 new-gemma3"
fi

BETTER=released
BETTER_OPTS=()
P_GPT2=""; P_GEMMA=""
if [ "$PATCHED" = 1 ]; then
  echo "== $(now) the patched server (item 1): the same two proofs"
  if twice soft patched-gpt2 "$NEW" gpt2 16x16 patched --skip-smallest; then
    P_GPT2="$(prove_s "$NEW" gpt2 "$DONE_LABEL")"
    if [ "$GPT2_ONLY" = 0 ] && twice soft patched-gemma3 "$NEW" gemma3 16x16 patched --skip-smallest; then
      P_GEMMA="$(prove_s "$NEW" gemma3 "$DONE_LABEL")"
    fi
  fi
  # With --gpt2-only the choice is made on GPT-2 124M's proof alone (an empty time counts as 0 below).
  if [ -n "$P_GPT2" ] && { [ "$GPT2_ONLY" = 1 ] || [ -n "$P_GEMMA" ]; }; then
    echo "PATCHED prove_s gpt2=$P_GPT2 gemma3=${P_GEMMA:-none}"
    # The build without the change, and more pinned buffers: information, on GPT-2 124M only.
    twice soft patched-off-gpt2 "$NEW" gpt2 16x16 patched --skip-smallest \
      --env SP1_GPU_PERMIT_AFTER_HOST_TRACES=0 || echo "the run with the permit first failed: left out"
    if [ "$MEM_GB" -ge 100 ]; then
      twice soft patched-8-gpt2 "$NEW" gpt2 16x16 patched --skip-smallest \
        --env SP1_GPU_CORE_PINNED_BUFFERS=8 || echo "the run with 8 pinned buffers failed: left out"
    else
      echo "8 pinned buffers not tried: the machine has $MEM_GB GB of memory, fewer than 100"
    fi
    if awk -v a="$P_GPT2" -v b="$P_GEMMA" -v c="$N_GPT2" -v d="$N_GEMMA" 'BEGIN { exit !(a + b < c + d) }'; then
      BETTER=patched
    fi
  else
    echo "the patched server made no two verified proofs: dropped, the list goes on with the released one"
    done_line patched-dropped
  fi
fi
echo "BETTER server: $BETTER (16 + 16 tokens, ${MODELS[*]}: released $N_GPT2 + ${N_GEMMA:-none} s, patched ${P_GPT2:-none} + ${P_GEMMA:-none} s)"
done_line "better $BETTER"
pack

# With the patched server a later proof that fails twice or is refused is made with the released one.
best() {  # label, checkout, model, request, options
  local label="$1" tree="$2" model="$3" request="$4"
  shift 4
  if [ "$BETTER" = patched ]; then
    if twice soft "$label" "$tree" "$model" "$request" patched "$@"; then return 0; fi
    echo "run $label with the patched server did not give a verified proof: made with the released one"
    BETTER=released
    done_line "better released, after $label"
    label="$label-released"
  fi
  twice "$label" "$tree" "$model" "$request" released "$@"
}

echo "== $(now) a batch of eight requests of 16 + 16 tokens in one proof (item 2), the $BETTER server"
# Estimates, for the cap only: the proof of one request scaled by the laptop's prover gas (gas.lines).
gas() { sed -n "s/^$1 //p" "$BUNDLE/gas.lines"; }
scaled() { awk -v t="$1" -v a="$2" -v b="$3" 'BEGIN { printf "%d", t * a / b + 0.5 }'; }
for model in "${MODELS[@]}"; do
  [ "$BATCH" = 1 ] || { echo "batch of 8, $model: left out (--skip-batch)"; done_line "skipped batch8-$model"; continue; }
  [ "$model" = gpt2 ] && t="$N_GPT2" || t="$N_GEMMA"
  if enough "batch of 8, $model" "$(scaled "$t" "$(gas "$model-8x16x16")" "$(gas "$model-16x16")")"; then
    best "batch8-$model" "$NEW" "$model" 8x16x16 --skip-smallest
  else
    echo "batch of 8, $model: not started, the cap is too near"; done_line "skipped batch8-$model"
  fi
done

echo "== $(now) the executor: two requests of 512 + 512 tokens of the second model"
if [ "$EXECUTOR" = 0 ] || [ "$GPT2_ONLY" = 1 ]; then
  echo "left out ($( [ "$EXECUTOR" = 0 ] && echo --skip-executor || echo --gpt2-only ))"; done_line "skipped executor-gemma3-2x512x512"
elif [ "$(left)" -ge 1800 ]; then
  ( cd "$NEW"
    cp tests/requests/gemma3-512x512.txt out/m12/gemma3/requests/2x512x512.1.txt
    cp tests/requests/gemma3-512x512-b.txt out/m12/gemma3/requests/2x512x512.2.txt
    R="--request out/m12/gemma3/requests/2x512x512.1.txt --request out/m12/gemma3/requests/2x512x512.2.txt"
    # shellcheck disable=SC2086
    target/release/intgpt2 witness --weights out/gemma3-int.bin $R --out out/m12/gemma3/requests/2x512x512.hints.bin
    # shellcheck disable=SC2086
    /usr/bin/time -v crates/sp1/target/release/intgpt2-sp1 execute --weights out/gemma3-int.bin $R \
      --mode checked --hints out/m12/gemma3/requests/2x512x512.hints.bin
    rm -f out/m12/gemma3/requests/2x512x512.hints.bin ) > "$NEW/out/m12/gemma3/executor-2x512x512.txt" 2>&1 \
    && done_line executor-gemma3-2x512x512 || { echo "the executor run failed"; done_line "failed executor-gemma3-2x512x512"; }
  grep -E '^(hints |RESULT|PROGRAM|CHECKED)|Maximum resident|Elapsed' "$NEW/out/m12/gemma3/executor-2x512x512.txt" || true
else
  echo "not started: the cap is too near"; done_line "skipped executor-gemma3-2x512x512"
fi
pack

echo "== $(now) the full request of 512 + 512 tokens, the $BETTER server"
for model in "${MODELS[@]}"; do
  [ "$model" = gpt2 ] && t="$N_GPT2" || t="$N_GEMMA"
  if enough "full request, $model" "$(scaled "$t" "$(gas "$model-512x512")" "$(gas "$model-16x16")")"; then
    best "full-$model" "$NEW" "$model" 512x512 --skip-smallest
  else
    echo "full request, $model: not started, the cap is too near"; done_line "skipped full-$model"
  fi
done

# ---------------------------------------------------------------------------------------------
# Serving
# ---------------------------------------------------------------------------------------------
if [ "$SERVING" = 1 ]; then
  echo "== $(now) serving with vLLM: ${MODELS[*]}"
  pkill -x sp1-gpu-server 2>/dev/null || true
  mkdir -p "$BUNDLE/serve-gpt2" "$BUNDLE/serve-gemma3"
  cp "$NEW/scripts/serve-gpt2-gpu.sh" "$NEW/scripts/serve-gpt2.py" "$BUNDLE/serve-gpt2/"
  ( cd "$BUNDLE/serve-gpt2" && timeout 2400 bash serve-gpt2-gpu.sh ) > "$RES/serve-gpt2.log" 2>&1 || echo "the serving run of GPT-2 124M ended with an error"
  mkdir -p "$RES/serve-gpt2" && cp "$BUNDLE"/serve-gpt2/*.log "$BUNDLE"/serve-gpt2/*.csv "$RES/serve-gpt2/" 2>/dev/null || true
  grep -E '^(RESULT|SUMMARY|ALL DONE)' "$RES/serve-gpt2.log" | tail -12 || true
  done_line serve-gpt2
  pack
  # The second model's files are copied here from the laptop while the proofs are made: the folder
  # serve-gemma3/gemma3 with SHA256SUMS. No token of any kind is on this machine.
  if [ "$GPT2_ONLY" = 1 ]; then
    echo "the serving run of Gemma 3 270M: left out (--gpt2-only)"
    done_line "skipped serve-gemma3"
  elif [ -f "$BUNDLE/serve-gemma3/gemma3/SHA256SUMS" ]; then
    cp "$NEW/scripts/serve-gemma3-gpu.sh" "$NEW/scripts/serve-gemma3.py" "$BUNDLE/serve-gemma3/"
    ( cd "$BUNDLE/serve-gemma3" && timeout 2400 bash serve-gemma3-gpu.sh ) > "$RES/serve-gemma3.log" 2>&1 || echo "the serving run of Gemma 3 270M ended with an error"
    mkdir -p "$RES/serve-gemma3" && cp "$BUNDLE"/serve-gemma3/*.log "$BUNDLE"/serve-gemma3/*.csv "$RES/serve-gemma3/" 2>/dev/null || true
    grep -E '^(RESULT|SUMMARY|ALL DONE)' "$RES/serve-gemma3.log" | tail -12 || true
    done_line serve-gemma3
  else
    echo "the files of Gemma 3 270M are not here (serve-gemma3/gemma3): its serving run is left out"
    done_line "skipped serve-gemma3"
  fi
fi

echo "== $(now) what was done"
cat "$RES/DONE.txt"
pack
ENDED=1
echo "M12 ALL DONE: $(grep -c ' run ' "$RES/DONE.txt") runs ended with a verified proof ($(now), $SECONDS s)"
