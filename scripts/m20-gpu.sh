#!/usr/bin/env bash
# Milestones M20 and M21 (roadmap items 14 and 15; docs/07-stage4-build-b.md, section 12) on a rented GPU machine:
# GPT-2 124M's full request proved with build B, its passes on the card (crates/tensor-card) and the witness and the
# rest of the prover on 15 CPUs; then SP1's compressed proof of the whole request's verifier
# (crates/tensor-model-guest) made on the card with SP1's CUDA prover. The control, which sets this machine beside
# others, is SP1's smallest compressed proof, made through the scripts of milestone M5 as M16 made it. The laptop
# verifies SP1's proof again with SP1 6.10.0's verifier (`tensor card-sp1-verify`). Nothing here was run on a card
# when it was written: scripts/m20-local.sh is what was run (BUILDING.md, "M20").
#
# On the machine, in the folder that scripts/m20-bundle.sh packed (m20-bundle, after `tar xf m20-bundle.tar`):
#
#   bash m20-gpu.sh [--cpus N] [--piece K] [--time] [--trees] [--check gpt2] [--foreground]
#
#   --cpus N      the CPUs the prover and the proofs run on, chosen as scripts/m5-gpu-run.sh chooses them, one of
#                 each core first (default 15, the number of the exit test); fewer allowed here stops the script
#   --piece K     lookup arguments of at most 2^K lookups (default 28, the cards' piece: the note's section 12)
#   --time        after the six steps, step 7: where the card's time goes (roadmap item 16, milestone M22)
#   --trees       after the six steps, step 7 with one run: the Merkle trees made a state of the permutation at a
#                 time, as milestones M20 to M25 made them (milestone M26)
#   --check gpt2  step 4 with GPT-2's tests alone (milestone M34, a run that proves GPT-2 124M and no other model):
#                 GPT-2 124M's request of 16 + 16 tokens, the synthetic models of GPT-2's template and the terms of
#                 its kinds; not those of Gemma 3's and Llama 3's templates, nor `R` read from a mapped file, which
#                 GPT-2 124M's request does not take. Its CHECK line ends with tests=gpt2. Without it, every test
#                 of crates/tensor-card runs, as before
#   --foreground  do not go to the background
#
# Without --foreground it starts itself again in the background with nohup and prints the name of its log,
# m20-gpu.log in the bundle's folder, whose last line is `M20 GPU DONE` or `M20 GPU STOPPED: ...`, however the
# script ends. After each step, and when it stops, it writes m20-results.tar beside the log: what each step printed,
# the card and the CPUs, the program lines, the claim, the tensor proof and SP1's proof. The laptop copies that file;
# the record of the run is written from it (research/runs/, and model/m20_card.py reads it). The machine never stops
# itself.
#
# The steps, in order; each stops the script if it fails:
#   1. the bundle's SHA-256s; the card, refused as scripts/m5-gpu-setup.sh --decide refuses one, and one card only;
#      its compute capability (8.9 for an L40S, 9.0 for an H200); NVIDIA's compiler; the CPUs; the machine's memory
#      and free disk;
#   2. SP1's set-up and the control, through the bundle of scripts/m5-bundle.sh inside this one: scripts/m5-gpu-setup.sh
#      (Rust 1.99.0, protoc, SP1's GPU server of release 6.10.0 against its SHA-256, the two recorded programs built
#      and held to their program.txt), then `scripts/m5-gpu-run.sh smallest`, SP1's smallest compressed proof;
#   3. the build: the three guest program files of this bundle, held to their SHA-256 in programs.txt, put where SP1's
#      build reads them; crates/tensor-host with the features card and cuda, which builds crates/tensor-card's
#      cuda/card.cu with nvcc for this card, and since milestone M26 for this machine's own CPU (`-C
#      target-cpu=native`: SP1's field then has its packed form where the CPU has the vector instructions, and the
#      trees take several states of the permutation in one call; the BUILD line records the flags); and `tensor
#      model-program`, which must print the bundle's line, the time of SP1's set-up (`setup_s`) aside;
#   4. the card's check: crates/tensor-card's tests with the feature cuda, the proof made with the card's passes equal
#      word for word to the CPU prover's, on the synthetic models and on GPT-2's request of 16 + 16 tokens (with
#      --check gpt2, GPT-2's tests alone, each of which must have run and passed). If it fails, no time is taken. A
#      second run of this script on the machine, after a later step stopped, makes the set-up, the control and a
#      passed check again only if their results are missing (a passed check of GPT-2's tests alone stands only for
#      another run with --check gpt2);
#   5. the full request (tests/requests/gpt2-512x512.txt) at a piece of 2^K: `tensor card-prove` under
#      /usr/bin/time -v, its witness, R, the proof with the card's passes, the claim, the verifier natively;
#   6. SP1's compressed proof of the whole request's verifier on that proof: `tensor card-sp1-prove ... cuda`, tried
#      again with a GPU server started beforehand if it fails within two minutes, as scripts/m5-gpu-run.sh does
#      (research/evidence/sp1-findings.md, section H15); then `tensor card-sp1-verify`, SP1's verifier on this
#      machine's CPU, which the laptop runs again;
#   7. with --time, the full request proved three times more, each bound and timed as step 5: with the host laying
#      the domains' inputs out, as milestone M20 ran (`card-prove ... host`); the same with every function of the
#      card's table waiting for the card and timed (`host profile`); and step 5's own way, the card laying them
#      out, with every function timed (`card profile`). A run with `profile` is slower than one without: its times
#      say where the time goes. Each proof must be step 5's, byte for byte, or the script stops. With --trees,
#      one more run in place of those three: step 5's way with the trees made a state at a time
#      (`card-prove ... single`: a single state to a call), its proof held to step 5's in the same way.
#
# Needs NVIDIA's driver and the CUDA toolkit, 12.8 or later, with nvcc (an image of CUDA made for building has it);
# nothing of NVIDIA's is installed by this script. It contacts no one itself; the set-up of M5 downloads what its
# header lists, and cargo fetches the crates of the locked manifests from crates.io. Nothing of the rental is printed
# (D-014).
#
# No security claim: VERIFIED means that SP1's verifier accepts the proof for the program it names and that the
# public values are the claim, C and the model's sizes.
#
# For the tests of this script (tests/m20/test_scripts.py), which run it on any machine with stand-ins on PATH for
# nvidia-smi, nvcc, taskset, cargo, rustc and tar, and in its bundle for scripts/m5-gpu-setup.sh,
# scripts/m5-gpu-run.sh and the command `tensor`: M20_PROC, another folder than /proc, M20_SYS, another than /sys,
# M20_TIME, another program than /usr/bin/time, M20_SERVER and M20_SOCKET, another GPU server and socket than
# SP1's.
set -euo pipefail
BUNDLE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$BUNDLE"
PROC="${M20_PROC:-/proc}"
SYSFS="${M20_SYS:-/sys}"
TIMER="${M20_TIME:-/usr/bin/time}"

CPUS=15
PIECE=28
# The runs of step 7, each named by its options of `tensor card-prove` joined by dashes; none without --time or --trees.
RUNS=""
# The tests of step 4: all of crates/tensor-card's, or GPT-2's alone (--check gpt2).
CHECK=all
FOREGROUND=0
ARGS=("$@")
while [ "$#" -gt 0 ]; do
  case "$1" in
    --cpus) CPUS="${2:-}"; shift ;;
    --piece) PIECE="${2:-}"; shift ;;
    --time) RUNS="host host-profile card-profile" ;;
    --trees) RUNS="single" ;;
    --check) CHECK="${2:-}"; shift ;;
    --foreground) FOREGROUND=1 ;;
    *) echo "usage: bash m20-gpu.sh [--cpus N] [--piece K] [--time] [--trees] [--check gpt2] [--foreground]" >&2
       exit 2 ;;
  esac
  shift
done
case "$CPUS$PIECE" in *[!0-9]*|"") echo "--cpus and --piece take a whole number" >&2; exit 2 ;; esac
case "$CHECK" in all|gpt2) ;; *) echo "--check takes gpt2 (or all, the default)" >&2; exit 2 ;; esac

if [ "$FOREGROUND" = 0 ]; then
  nohup bash "$BUNDLE/m20-gpu.sh" "${ARGS[@]}" --foreground > "$BUNDLE/m20-gpu.log" 2>&1 < /dev/null &
  echo "started in the background; its log: $BUNDLE/m20-gpu.log"
  exit 0
fi

RES="$BUNDLE/results"
mkdir -p "$RES" "$BUNDLE/work"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
pack() {
  tar --sort=name --owner=0 --group=0 --numeric-owner --mtime='2026-01-01 00:00:00' \
    -cf "$BUNDLE/m20-results.tar.part" -C "$BUNDLE" results
  mv -f "$BUNDLE/m20-results.tar.part" "$BUNDLE/m20-results.tar"
}
# The log's last line is DONE or STOPPED. ENDED is 1 once one of them is printed; a command that fails elsewhere
# ends the script under `set -e`, and the trap then prints STOPPED and packs what there is.
ENDED=0
stop() { ENDED=1; echo "M20 GPU STOPPED: $* ($(now))"; pack || true; exit 1; }
ended() {
  local code=$?
  [ "$ENDED" = 0 ] || return 0
  ENDED=1
  pack || true
  echo "M20 GPU STOPPED: a command failed (exit code $code) in the step last named above ($(now))"
}
trap ended EXIT

echo "== $(now) the bundle"
sha256sum -c SHA256SUMS > "$RES/bundle-sums.txt" 2>&1 || stop "a file of the bundle has another SHA-256"
echo "commit: $(cat commit.txt)"
cp commit.txt programs.txt "$RES/"
REPO="$BUNDLE/work/zkvm-inference"
[ -d "$REPO" ] || tar -xf repo.tar -C "$BUNDLE/work"

echo "== $(now) the card"
command -v nvidia-smi > /dev/null || stop "no nvidia-smi: no NVIDIA driver here"
nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader > "$RES/query.txt"
nvidia-smi > "$RES/smi-box.txt"
(cd "$REPO" && scripts/m5-gpu-setup.sh --decide "$RES/query.txt" "$RES/smi-box.txt") | tee "$RES/decide.txt" ||
  stop "this card is refused"
[ "$(wc -l < "$RES/query.txt")" -eq 1 ] ||
  stop "more than one card: the prover uses one, and the record would not say which"
FIELDS=name,compute_cap,memory.total,driver_version,clocks.max.sm,clocks.max.mem,power.limit
FIELDS="$FIELDS,pcie.link.gen.max,pcie.link.width.max"
nvidia-smi "--query-gpu=$FIELDS" --format=csv > "$RES/card.txt" 2>&1 ||
  echo "NOTE: nvidia-smi did not answer the query of $FIELDS"
cat "$RES/card.txt"
rm -f "$RES/smi-box.txt"            # its box has the machine's bus numbers; the query above has what the record needs
CAP="$(nvidia-smi --query-gpu=compute_cap --format=csv,noheader | tr -d ' .')" ||
  stop "nvidia-smi did not give the card's compute capability"
case "$CAP" in
  89|90) ;;
  *) stop "compute capability '$CAP': the card's passes are built and checked for 8.9 (L40S) and 9.0 (H200)" ;;
esac
export PATH="$HOME/.sp1/bin:$PATH:/usr/local/cuda/bin"
command -v nvcc > /dev/null || stop "no nvcc: the card's passes need NVIDIA's compiler (an image of CUDA made for building)"
nvcc --version | tail -2 | tee "$RES/nvcc.txt"
# The card's code through nvcc now, with the flags of crates/tensor-card/build.rs, before the set-up of M5 takes its
# minutes: it has never been built by nvcc before this run (scripts/m20-local.sh checks its syntax with clang). The
# build below compiles it again.
SECONDS=0
nvcc -std=c++17 -O3 "-arch=sm_$CAP" -c -o "$BUNDLE/work/card-early.o" -I"$REPO/crates/tensor-card/include" \
  -I"$REPO/crates/tensor-gpu/include" "$REPO/crates/tensor-card/cuda/card.cu" > "$RES/nvcc-early.txt" 2>&1 ||
  { tail -40 "$RES/nvcc-early.txt"; stop "nvcc did not build the card's code, crates/tensor-card/cuda/card.cu"; }
echo "NVCC card.cu sm_$CAP built in ${SECONDS} s" | tee -a "$RES/nvcc.txt"
rm -f "$BUNDLE/work/card-early.o"

echo "== $(now) the CPUs and the memory"
# As scripts/m5-gpu-run.sh: the CPUs of Cpus_allowed_list, one of each core first.
allowed_cpus() {
  sed -n 's/^Cpus_allowed_list:[[:space:]]*//p' "$PROC/self/status" | tr ',' '\n' |
    awk -F- 'NF == 2 { for (i = $1; i <= $2; i++) print i; next } NF == 1 && $1 != "" { print $1 }'
}
choose_cpus() {  # n
  local c t
  allowed_cpus | while read -r c; do
    t="$SYSFS/devices/system/cpu/cpu$c/topology"
    echo "$c $(cat "$t/physical_package_id" 2>/dev/null || echo 0)-$(cat "$t/core_id" 2>/dev/null || echo "c$c")"
  done | awk '{ print seen[$2]++, $1 }' | sort -n -k1,1 -k2,2 | head -n "$1" | awk '{ print $2 }' |
    sort -n | paste -sd, -
}
ALLOWED="$(allowed_cpus | wc -l | tr -d ' ')" || stop "the CPUs this script may run on could not be read"
[ "$ALLOWED" -ge "$CPUS" ] || stop "$CPUS CPUs asked for, this script may run on $ALLOWED"
command -v taskset > /dev/null || stop "no taskset here"
LIST="$(choose_cpus "$CPUS")" || stop "the CPUs could not be chosen"
CPU_MODEL="$(sed -n 's/^model name[[:space:]]*:[[:space:]]*//p' "$PROC/cpuinfo" 2> /dev/null | head -1 || true)"
MEM_KIB="$(awk '/^MemTotal:/ { print $2 }' "$PROC/meminfo" 2> /dev/null || echo 0)"
echo "CPUS n=$CPUS list=$LIST allowed=$ALLOWED model=\"$CPU_MODEL\" memory_kib=$MEM_KIB" | tee "$RES/cpus.txt"
# The request's cells and the products' outputs are about 32 GB in memory, the rest of the prover's about 11 more
# (M19's run at 2^26 on the laptop, research/runs/M19-full.md): 60 GiB, an estimate with room. The builds' folders
# take about 20 GB of disk (M16's machines): 40 GiB, also an estimate.
[ "${MEM_KIB:-0}" -ge $((60 * 1024 * 1024)) ] || stop "the machine has $((MEM_KIB / 1048576)) GiB of memory; the run wants 60"
FREE_KIB="$(df -Pk "$BUNDLE" | awk 'NR == 2 { print $4 }')"
echo "DISK free_kib=$FREE_KIB" | tee -a "$RES/cpus.txt"
[ "${FREE_KIB:-0}" -ge $((40 * 1024 * 1024)) ] || stop "$((FREE_KIB / 1048576)) GiB of disk free where the run wants 40"
pack

echo "== $(now) SP1's set-up and the control: SP1's smallest compressed proof, through the scripts of milestone M5"
M5="$BUNDLE/work/m5"
mkdir -p "$M5"
[ -d "$M5/m5-bundle" ] || tar -xf "$BUNDLE/m5-bundle.tar" -C "$M5"
( cd "$M5/m5-bundle" && sha256sum -c SHA256SUMS > "$RES/m5-bundle-sums.txt" 2>&1 ) ||
  stop "a file of the M5 bundle has another SHA-256"
[ "$(cat "$M5/m5-bundle/commit.txt")" = "$(cat commit.txt)" ] || stop "the M5 bundle is not of this bundle's commit"
[ -d "$M5/m5-bundle/zkvm-inference" ] || tar -xf "$M5/m5-bundle/repo.tar" -C "$M5/m5-bundle"
M5_REPO="$M5/m5-bundle/zkvm-inference"
# A second run of this script on the same machine, after a later step stopped, makes neither again.
if grep -qs '^SET UP' "$RES/sp1-setup.log" && grep -qs '^GPU RUN DONE' "$RES/sp1-smallest.log"; then
  echo "SP1's set-up and the control were made by an earlier run of this script on this machine: not made again"
else
  ( cd "$M5_REPO" && scripts/m5-gpu-setup.sh .. ) > "$RES/sp1-setup.log" 2>&1 ||
    { tail -5 "$RES/sp1-setup.log"; stop "the set-up of M5 failed"; }
  pack
  code=0
  ( cd "$M5_REPO" && scripts/m5-gpu-run.sh smallest --foreground --cpus "$CPUS" --label control ) \
    > "$RES/sp1-smallest.log" 2>&1 ||
    code=$?
  pack
  [ "$code" = 0 ] && grep -q '^GPU RUN DONE' "$RES/sp1-smallest.log" ||
    stop "the smallest proof was not made and verified (exit code $code)"
fi
grep -E '^(PROGRAM|IDENTICAL|SET UP|sp1-gpu-server|rustc)' "$RES/sp1-setup.log" || true
grep -E '^(RUN|AFFINITY|RESULT prove|GPU RUN DONE|FAILED|REFUSED|VERIFIED)' "$RES/sp1-smallest.log" | sort -u || true

# What M5's set-up left: Rust in ~/.cargo, protoc under its .tools/, SP1's GPU server in ~/.sp1/bin, and, where the
# system has none, NVIDIA's libcudart.so.12 under its .tools/.
if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
if [ -x "$M5_REPO/.tools/protoc-29.4/bin/protoc" ]; then export PROTOC="$M5_REPO/.tools/protoc-29.4/bin/protoc"; fi
if [ -d "$M5_REPO/.tools/cuda-runtime-12.8.90" ]; then
  export LD_LIBRARY_PATH="$M5_REPO/.tools/cuda-runtime-12.8.90${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
export LD_LIBRARY_PATH="${LD_LIBRARY_PATH:+$LD_LIBRARY_PATH:}/usr/local/cuda/lib64"

echo "== $(now) the build: the guest programs of the bundle, crates/tensor-host with the card's passes for sm_$CAP"
cd "$REPO"
mkdir -p out/m20
cp "$M5/m5-bundle/gpt2-int.bin" out/gpt2-int.bin
for name in tensor-guest tensor-full-guest tensor-model-guest; do
  want="$(awk -v n="$name" '$1 == "file" && $2 == n { print $3 }' "$BUNDLE/programs.txt")"
  [ -n "$want" ] && [ "$(sha "$BUNDLE/programs/$name")" = "$want" ] || stop "the program file $name is not the one of programs.txt"
  dir="crates/$name/target/elf-compilation/riscv64im-succinct-zkvm-elf/release"
  mkdir -p "$dir"
  cp "$BUNDLE/programs/$name" "$dir/$name"
done
{ cargo --version; rustc --version; } | tee "$RES/build.txt"
SECONDS=0
# For this machine's own CPU (milestone M26). The guests are not built here (SP1_SKIP_PROGRAM_BUILD): their files
# are the bundle's, held to programs.txt above and to the line of `tensor model-program` below.
FLAGS="-C target-cpu=native"
( cd crates/tensor-host && SP1_SKIP_PROGRAM_BUILD=true CARD_ARCH="sm_$CAP" RUSTFLAGS="$FLAGS" \
    cargo build --release --locked --features card,cuda ) > "$RES/cargo-build.txt" 2>&1 ||
  { tail -30 "$RES/cargo-build.txt"; stop "crates/tensor-host did not build with the card's passes"; }
TENSOR="$REPO/crates/tensor-host/target/release/tensor"
echo "BUILD sm_$CAP build_s=$SECONDS tensor_sha256=$(sha "$TENSOR") rustflags=\"$FLAGS\"" | tee -a "$RES/build.txt"
"$TENSOR" model-program | tee "$RES/model-program.txt"
grep -qxF "$(grep '^RESULT model_program ' "$RES/model-program.txt" | sed -E 's/ setup_s=[0-9.]+//')" \
    "$BUNDLE/programs.txt" ||
  stop "the whole model's program built here is not the one of programs.txt"
pack

# GPT-2's tests of crates/tensor-card (--check gpt2): each must run and pass.
GPT2_TESTS=(the_tables_passes_give_the_cpus_proof_on_gpt2_at_16_and_16
            the_tables_passes_give_the_cpus_proof_on_the_synthetic_models
            every_kind_of_gpt2_and_of_the_synthetic_models_gives_the_rusts_terms)
# A check of every test passed earlier stands for either; one of GPT-2's alone only for another of GPT-2's alone.
checked() {
  if [ "$CHECK" = all ]; then grep -qsE '^CHECK exit=0 wall_s=[0-9]+$' "$RES/check.txt"
  else grep -qs '^CHECK exit=0 ' "$RES/check.txt"; fi
}
if [ "$CHECK" = all ]; then
  echo "== $(now) the card's check: its passes against the CPU prover, word for word"
else
  echo "== $(now) the card's check: its passes against the CPU prover, word for word, on GPT-2's tests alone"
fi
if checked; then
  echo "the check passed in an earlier run of this script on this machine: not made again"
else
  SECONDS=0
  code=0
  if [ "$CHECK" = all ]; then
    ( cd crates/tensor-card && CARD_ARCH="sm_$CAP" cargo test --release --locked --features cuda ) \
      > "$RES/check.txt" 2>&1 || code=$?
  else
    ( cd crates/tensor-card && CARD_ARCH="sm_$CAP" cargo test --release --locked --features cuda -- \
        on_gpt2_at_16_and_16 on_the_synthetic_models every_kind_of_gpt2 ) > "$RES/check.txt" 2>&1 || code=$?
    if [ "$code" = 0 ]; then
      for t in "${GPT2_TESTS[@]}"; do
        grep -qxF "test $t ... ok" "$RES/check.txt" || { echo "NOT RUN: $t" >> "$RES/check.txt"; code=99; }
      done
    fi
  fi
  grep -E '^(test |test result|NOT RUN)' "$RES/check.txt" || true
  if [ "$CHECK" = all ]; then
    echo "CHECK exit=$code wall_s=$SECONDS" | tee -a "$RES/check.txt"
  else
    echo "CHECK exit=$code wall_s=$SECONDS tests=gpt2" | tee -a "$RES/check.txt"
  fi
  pack
  [ "$code" != 99 ] || stop "the check on GPT-2's tests alone did not run each of them: no time is taken"
  [ "$code" = 0 ] || {
    grep -E 'panicked|differs|error' "$RES/check.txt" | head -20 || true
    stop "the card's passes did not give the CPU prover's proof (exit code $code): no time is taken"
  }
fi

echo "== $(now) the full request at a piece of 2^$PIECE, the card's passes, $CPUS CPUs"
code=0
taskset -c "$LIST" "$TIMER" -v "$TENSOR" card-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt "$PIECE" \
  out/m20/full.proof out/m20/full.claim > "$RES/full.txt" 2>&1 || code=$?
grep -E '^RESULT card_(prove|claim)|Elapsed|Maximum resident' "$RES/full.txt" || true
cp -f out/m20/full.claim out/m20/full.proof "$RES/" 2> /dev/null || true
pack
[ "$code" = 0 ] || { tail -20 "$RES/full.txt"; stop "the full request was not proved (exit code $code)"; }

echo "== $(now) SP1's compressed proof of the whole request's verifier, on the card"
SERVER="${M20_SERVER:-$HOME/.sp1/bin/sp1-gpu-server}"
SOCKET="${M20_SOCKET:-/tmp/sp1-cuda-0.sock}"   # crates/cuda/src/client.rs at SP1 6.10.0, for card 0 (scripts/m5-gpu-run.sh)
WARM=""
warm() {
  rm -f "$SOCKET"
  env CUDA_VISIBLE_DEVICES=0 taskset -c "$LIST" "$SERVER" > "$RES/gpu-server.txt" 2>&1 &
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
  kill "$WARM" 2> /dev/null || true
  wait "$WARM" 2> /dev/null || true
  WARM=""
}
done_sp1=0
for attempt in 1 2 3; do
  [ "$attempt" = 1 ] || warm
  started=$SECONDS
  code=0
  CUDA_VISIBLE_DEVICES=0 taskset -c "$LIST" "$TIMER" -v "$TENSOR" card-sp1-prove out/gpt2-int.bin out/m20/full.claim \
    out/m20/full.proof out/m20/full.sp1 cuda > "$RES/sp1-full-$attempt.txt" 2>&1 || code=$?
  cool
  grep -E '^RESULT card_sp1|Elapsed|Maximum resident' "$RES/sp1-full-$attempt.txt" || true
  if [ "$code" = 0 ]; then done_sp1=1; break; fi
  echo "attempt $attempt of SP1's proof failed (exit code $code)"
  [ "$((SECONDS - started))" -le 120 ] || break
done
cp -f out/m20/full.sp1 "$RES/" 2> /dev/null || true
pack
[ "$done_sp1" = 1 ] || stop "SP1's compressed proof of the whole request's verifier was not made"

echo "== $(now) SP1's verifier on this machine's CPU"
code=0
"$TENSOR" card-sp1-verify out/gpt2-int.bin out/m20/full.claim out/m20/full.proof out/m20/full.sp1 \
  > "$RES/sp1-verify.txt" 2>&1 || code=$?
grep -E '^RESULT card_sp1_verify' "$RES/sp1-verify.txt" || true
pack
[ "$code" = 0 ] && grep -q '^RESULT card_sp1_verify .*verdict=VERIFIED' "$RES/sp1-verify.txt" ||
  stop "SP1's verifier did not accept the proof here (exit code $code)"

if [ -n "$RUNS" ]; then
  echo "== $(now) the full request proved again, each proof held to the exit test's: $RUNS"
  for run in $RUNS; do
    code=0
    # The run's name is its options: `host`, `host profile`, `card profile`, `single`.
    # shellcheck disable=SC2086
    taskset -c "$LIST" "$TIMER" -v "$TENSOR" card-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt "$PIECE" \
      "out/m20/time-$run.proof" "out/m20/time-$run.claim" ${run//-/ } > "$RES/time-$run.txt" 2>&1 || code=$?
    grep -E '^RESULT card_prove|Elapsed|Maximum resident' "$RES/time-$run.txt" || true
    pack
    [ "$code" = 0 ] || { tail -20 "$RES/time-$run.txt"; stop "the full request was not proved in the run $run (exit code $code)"; }
    if cmp -s "out/m20/time-$run.proof" out/m20/full.proof; then same=yes; else same=no; fi
    echo "TIMES run=$run same_bytes_as_full=$same" | tee -a "$RES/times.txt"
    rm -f "out/m20/time-$run.proof" "out/m20/time-$run.claim"
    pack
    [ "$same" = yes ] || stop "the proof of the run $run is not the full request's, byte for byte"
  done
fi

pack
ENDED=1
echo "M20 GPU DONE ($(now))"
