#!/usr/bin/env bash
# Milestone M31 (plan/ROADMAP.md, item 4b; docs/07-stage4-build-b.md, section 15): Llama 3.1 8B through build B's
# general prover, on a rented CPU machine with much memory (Linux, x86-64), with the program M33 recorded.
#
#   scripts/m31-llama3-8b.sh STAGE [TENSOR]
#
# TENSOR is this checkout's build of crates/tensor-host (default crates/tensor-host/target/release/tensor). The
# stages, in the order of the run; each writes its own log, out/m31/STAGE.log:
#   convert   the machine's facts; scripts/m30-setup.sh 8b: Meta's files held to what Hugging Face publishes for
#             the pinned revision, the tracked token ids checked with the model's tokenizer, the conversion to
#             out/llama3-8b-int.bin (SPEC-0005), its size beside the derived 8,038,383,436 bytes;
#   fidelity  the float reference (convert/intgpt2/llama3/floatref.py: the published model in PyTorch, its
#             bfloat16 weights widened to float32) and the fidelity report (convert/intgpt2/fidelity.py), as
#             SPEC-0005, section 10, measures it;
#   agree     crates/llama3, the integer model that the prover's witness is held to, beside the NumPy model of the
#             fidelity: its greedy reply of 16 tokens to each of the 20 whole prompts (tensor model-request, one
#             process a prompt), printed beside the float model's reply of the stage fidelity, so that
#             model/m31_llama3_8b.py sets it against the float model as convert/intgpt2/fidelity.py set NumPy's;
#   census    Llama 3.1 8B laid out (tensor model-sizes), also with 1 and 2 blocks (copies of its description in
#             out/m31, not tracked), for what one block holds; its request files of 16 + 16 tokens (p01, as Llama
#             3.2 1B's), 128 + 128 and 512 + 512 (long1024); the census of the card's memory, phase by phase
#             (tensor model-memory, crates/tensor-host/src/memory.rs), at 16 + 16 tokens at pieces of 2^22 and 2^28,
#             at 128 + 128 at 2^28 with the witness in mapped files (their size on the disk measured), at 512 + 512 at
#             2^28 with the witness in memory if the machine has room for it (else in mapped files);
#   census1b  Llama 3.2 1B's census of its request of 512 + 512 tokens at 2^28 in mapped files, as
#             research/runs/M32-h200.md made it before its run on an H200, against which it is held
#             (model/m31_llama3_8b.py);
#   disk      the census of Llama 3.1 8B's request of 512 + 512 tokens at 2^28 again, its witness in mapped files, for
#             the disk they take (run when the census stage held that witness in memory);
#   prove     the guest programs (the whole request's must be the one crates/tensor-model-verifier/program.txt
#             records); GPT-2 124M's R by streaming, a control of this build; Llama 3.1 8B's R by streaming at 2^33,
#             saved beside its weights file; its request of 16 + 16 tokens at a piece of 2^22, R's values read from
#             the mapped weights file, its witness held to crates/llama3's, proved and verified natively; the guest
#             on it, stage after stage, in SP1's executor with gas estimation on; the tamper cases at that piece,
#             natively and in the guest.
#   tamper    the tamper cases alone (the last step of prove), on Linux or on macOS: the guest program as built,
#             the SHA-256 of the weights file and of the R saved beside it (copied from the machine that ran prove,
#             or made there by model-root), then tensor model-tamper. Each case that changes the witness makes a whole
#             proof again (crates/tensor/model-prove/src/tamper.rs, Maker::case): M31 stopped this step on the rented
#             machine and ran it here on the laptop.
# Every command that takes time or memory runs under scripts/m31-measure.py: its peak resident memory (the kernel's
# high mark), its anonymous and mapped files' pages sampled twice a second, the machine's swap-outs, and the disk
# used before and after (df). On macOS (the stage tamper only) under /usr/bin/time -l, with the pages free and the
# swap-outs before and after, as scripts/m30-llama3.sh reads them. model/m31_llama3_8b.py reads the logs.
#
# Needs: Linux (macOS for the stage tamper), convert/.venv with the float extra (scripts/m10-setup.sh's packages), Llama 3.1 8B's files in
# attachments/raw/llama3-8b (scripts/m30-setup.sh 8b downloads them, or they are copied there and checked by it),
# for the census Llama 3.2 1B's out/llama3-1b-int.bin, for the control GPT-2 124M's out/gpt2-int.bin, and for
# `prove` SP1's tools (BUILDING.md, "Set up"). Memory: the float reference holds the model in float32, about 32 GB;
# the census at 512 + 512 tokens holds the witness, about 40.9 billion cells of 8 bytes, in memory or on the disk.
#
# Llama 3.1 8B and Llama 3.2 1B are Meta's models, released under Meta's Llama 3.1 and Llama 3.2 Community License
# Agreements, each with Meta's acceptable use policy; scripts/m30-setup.sh downloads them from Meta's repositories,
# and whoever runs that script is bound by them. GPT-2 124M is OpenAI's model (scripts/m1-setup.sh). No GPU. Output
# is scrubbed of this machine's paths.
#
# No security claim: a refused tamper case shows that this change was refused, and nothing about changes that were
# not tried. The gas is SP1's executor's estimate, not a proving time; the CPU prover's times predict no GPU.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

STAGE="${1:-}"
TENSOR="${2:-crates/tensor-host/target/release/tensor}"
case "$STAGE" in
  convert|fidelity|agree|census|census1b|disk|prove|tamper) ;;
  *) echo "usage: scripts/m31-llama3-8b.sh convert|fidelity|agree|census|census1b|disk|prove|tamper [TENSOR]" >&2; exit 2 ;;
esac
OS="$(uname -s)"
[ "$OS" = Linux ] || { [ "$OS" = Darwin ] && [ "$STAGE" = tamper ]; } ||
  { echo "scripts/m31-llama3-8b.sh runs on Linux (its memory readings read /proc); the stage tamper also on macOS" >&2; exit 2; }
DESC=descriptions/llama-3.1-8b.txt
WEIGHTS=out/llama3-8b-int.bin
WEIGHTS_DERIVED=8038383436              # SPEC-0005: the file's size for Llama 3.1 8B's configuration
SMALL=tests/requests/llama3-8b-16x16.txt
MIDDLE=tests/requests/llama3-8b-128x128.txt
FULL=tests/requests/llama3-8b-512x512.txt
PROMPTS=tests/prompts/llama3.prompts.tokens.txt
LONG=tests/prompts/llama3.long.tokens.txt
LLAMA1=out/llama3-1b-int.bin
LLAMA1_DESC=descriptions/llama-3.2-1b.txt
LLAMA1_FULL=tests/requests/llama3-1b-512x512.txt
GPT2=out/gpt2-int.bin
SMALL_PIECE=22
FULL_PIECE=28
OUT=out/m31
mkdir -p "$OUT"
LOG="$OUT/$STAGE.log"
: > "$LOG"

out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
# The run that the lines after it belong to, for model/m31_llama3_8b.py.
step() { printf 'RESULT m31_step stage=%s step=%s\n' "$STAGE" "$1" | out; }
sha() { sha256sum "$@"; }
bytes_of() { stat -c %s "$1"; }
# The disk of the checkout: used and free bytes (df).
disk() { printf 'RESULT disk run=%s when=%s %s\n' "$1" "$2" "$(df -B1 --output=used,avail "$ROOT" | tail -1 | awk '{print "used_bytes=" $1 " avail_bytes=" $2}')" | out; }
# What the machine has free (/proc/meminfo), in kB.
free_memory() {
  printf 'RESULT free run=%s %s\n' "$1" "$(awk '/^(MemTotal|MemAvailable|SwapTotal|SwapFree):/ {printf "%s_kB=%s ", $1, $2}' /proc/meminfo | tr -d ':' | sed 's/ $//')" | out
}
# measured NAME [VAR=VALUE ...] COMMAND ...: the command under scripts/m31-measure.py, with the disk and the free
# memory before it and the disk after it.
measured() {
  local name="$1"
  shift
  free_memory "$name"
  disk "$name" before
  printf '$ %s\n' "$*" | out
  python3 -I scripts/m31-measure.py "$name" env "$@" 2>&1 | out
  disk "$name" after
}
if [ "$OS" = Darwin ]; then
  # macOS, for the stage tamper: the readings of scripts/m30-llama3.sh (vm_stat, vm.swapusage, /usr/bin/time -l).
  RUSAGE='^ +[0-9]+  (average|page|block|messages|signals|voluntary|involuntary|instructions|cycles)'
  sha() { shasum -a 256 "$@"; }
  bytes_of() { stat -f %z "$1"; }
  disk() { printf 'RESULT disk run=%s when=%s %s\n' "$1" "$2" "$(df -k "$ROOT" | tail -1 | awk '{print "used_bytes=" $3 * 1024 " avail_bytes=" $4 * 1024}')" | out; }
  free_memory() {
    printf 'RESULT free run=%s pages_free=%s pages_inactive=%s pages_speculative=%s swap_used="%s"\n' "$1" \
      "$(vm_stat | awk '/^Pages free/ {gsub(/\./, "", $3); print $3}')" \
      "$(vm_stat | awk '/^Pages inactive/ {gsub(/\./, "", $3); print $3}')" \
      "$(vm_stat | awk '/^Pages speculative/ {gsub(/\./, "", $3); print $3}')" \
      "$(sysctl -n vm.swapusage | sed -e 's/.*used = \([0-9.]*M\).*/\1/')" | out
  }
  swapouts() { printf 'RESULT swapouts run=%s when=%s pages=%s\n' "$1" "$2" "$(vm_stat | awk '/^Swapouts/ {gsub(/\./, "", $2); print $2}')" | out; }
  measured() {
    local name="$1"
    shift
    free_memory "$name"
    disk "$name" before
    swapouts "$name" before
    printf '$ %s\n' "$*" | out
    /usr/bin/time -l env "$@" 2>&1 | { grep -Ev "$RUSAGE" || true; } | out
    swapouts "$name" after
    disk "$name" after
  }
fi
# A command of TENSOR with a model's description named for it: described DESC COMMAND ...
described() {
  local desc="$1"
  shift
  printf '$ DESCRIPTION=%s %s\n' "$desc" "$*" | out
  env DESCRIPTION="$desc" "$@" 2>&1 | out
}

census() {  # census NAME DESC WEIGHTS REQUEST PIECE [STORE]
  local name="$1" desc="$2" weights="$3" request="$4" piece="$5" store="${6:-}"
  step "census-$name"
  if [ -n "$store" ]; then
    rm -rf "$store"
    mkdir -p "$store"
    measured "census-$name" DESCRIPTION="$desc" "$TENSOR" model-memory "$weights" "$request" "$piece" "$store"
    printf 'RESULT store run=census-%s bytes=%s files=%s\n' "$name" "$(du -sb "$store" | cut -f1)" \
      "$(find "$store" -type f | wc -l)" | out
    rm -rf "$store"
  else
    measured "census-$name" DESCRIPTION="$desc" "$TENSOR" model-memory "$weights" "$request" "$piece"
  fi
}

say "Machine"
run uname -srm
if [ "$OS" = Darwin ]; then
  run sw_vers -productVersion
  run sysctl -n machdep.cpu.brand_string hw.physicalcpu hw.logicalcpu hw.memsize
  run sysctl -n vm.swapusage
  run sh -c "df -k . | tail -1"
else
run sh -c '. /etc/os-release && echo "$PRETTY_NAME"'
run nproc
run sh -c "lscpu | grep -E '^(Model name|Socket\(s\)|Core\(s\) per socket|Thread\(s\) per core|CPU\(s\)|NUMA node\(s\)|L3 cache):'"
run sh -c "grep -o -w 'avx512[a-z0-9_]*' /proc/cpuinfo | sort -u | tr '\n' ' '; echo"
run sh -c "grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo"
run sh -c 'for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.swap.max; do [ -r "$f" ] && echo "$f $(cat "$f")"; done; true'
run sh -c "df -B1 --output=fstype,size,used,avail . | tail -1"
fi
run git rev-parse --short HEAD
FILES=(crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 descriptions model/m31_llama3_8b.py
       scripts/m31-llama3-8b.sh scripts/m31-measure.py convert/intgpt2)
printf '$ git status --porcelain -- %s\n' "${FILES[*]}" | out
DIRTY="$(git status --porcelain -- "${FILES[@]}")"
if [ -z "$DIRTY" ]; then
  printf '(no line: these files are those of the commit)\n' | out
else
  printf '%s\n(these files differ from the commit; their SHA-256 below)\n' "$DIRTY" | out
  git status --porcelain -- "${FILES[@]}" | awk '{print $2}' | while read -r f; do
    if [ -f "$f" ]; then sha "$f"; else find "$f" -type f -print0 | sort -z | xargs -0 sha256sum; fi
  done | out
fi

case "$STAGE" in
convert)
  say "1. Llama 3.1 8B's files held to what Hugging Face publishes for the pinned revision, the token ids, the" \
    "conversion (scripts/m30-setup.sh 8b)"
  step convert
  measured convert scripts/m30-setup.sh 8b
  run sha "$WEIGHTS"
  printf 'RESULT weights_file bytes=%s derived_bytes=%s sha256=%s\n' "$(bytes_of "$WEIGHTS")" "$WEIGHTS_DERIVED" \
    "$(sha256_of "$WEIGHTS")" | out
  ;;

fidelity)
  [ -f "$WEIGHTS" ] || { echo "missing: $WEIGHTS (run the stage convert first)" >&2; exit 1; }
  say "2. The float reference: the published Llama 3.1 8B in PyTorch, its bfloat16 weights widened to float32"
  step floatref
  measured floatref "$M1_PYTHON" -I -m intgpt2.llama3.floatref --model-dir attachments/raw/llama3-8b \
    --prompts "$PROMPTS" --reply-tokens 16 --out "$OUT/float-ref-8b.json"
  say "3. The integer model's fidelity (SPEC-0005, section 10)"
  step fidelity
  measured fidelity "$M1_PYTHON" -I -m intgpt2.fidelity --weights "$WEIGHTS" --prompts "$PROMPTS" \
    --float "$OUT/float-ref-8b.json" --json "$OUT/fidelity-8b.json"
  ;;

agree)
  for f in "$WEIGHTS" "$TENSOR" "$OUT/float-ref-8b.json"; do
    [ -e "$f" ] || { echo "missing: $f (run the stages convert and fidelity first)" >&2; exit 1; }
  done
  say "3b. crates/llama3 (tensor model-request) beside the NumPy model of the fidelity: the greedy reply of 16 tokens" \
    "to each whole prompt, and the float model's of section 2"
  step agree
  rm -rf "$OUT/agree"
  mkdir -p "$OUT/agree"
  # The prompts' ids, lengths and the float model's replies, from the float reference.
  python3 -I -c 'import json, sys
for p in json.load(open(sys.argv[1]))["prompts"]:
    print(p["id"], p["tokens"], " ".join(map(str, p["greedy"])))' "$OUT/float-ref-8b.json" > "$OUT/agree/prompts.txt"
  [ "$(wc -l < "$OUT/agree/prompts.txt")" -eq 20 ] || { echo "the float reference has not 20 prompts" >&2; exit 1; }
  # One process a prompt, all at once, under one reading of the memory.
  each='pids=(); while read -r id n rest; do "$1" model-request "$2" "$3" "$id" "$n" 16 > "$4/$id.request.txt" 2> "$4/$id.err" & pids+=("$!"); done < "$4/prompts.txt"; bad=0; for p in "${pids[@]}"; do wait "$p" || bad=1; done; exit "$bad"'
  measured agree bash -c "$each" agree "$TENSOR" "$WEIGHTS" "$PROMPTS" "$OUT/agree"
  while read -r id n float; do
    rust="$(awk '$1 == "reply" {$1 = ""; sub(/^ /, ""); print}' "$OUT/agree/$id.request.txt")"
    [ -n "$rust" ] || { echo "no reply for $id" | out; exit 1; }
    printf 'RESULT agree id=%s prompt_tokens=%s rust="%s" float="%s"\n' "$id" "$n" "$rust" "$float" | out
  done < "$OUT/agree/prompts.txt"
  ;;

census)
  [ -f "$WEIGHTS" ] || { echo "missing: $WEIGHTS (run the stage convert first)" >&2; exit 1; }
  [ -e "$TENSOR" ] || { echo "missing: $TENSOR" >&2; exit 1; }
  say "4. Llama 3.1 8B laid out at each number of positions; then with 1 and 2 blocks (copies of its description" \
    "in out/m31, not tracked), for what one block holds"
  step sizes
  described "$DESC" "$TENSOR" model-sizes
  for blocks in 1 2; do
    copy="$OUT/llama-3.1-8b-$blocks-blocks.txt"
    sed "s/^layers 32\$/layers $blocks/" "$DESC" > "$copy"
    grep -qx "layers $blocks" "$copy" || { echo "the copy of $DESC does not have $blocks blocks" >&2; exit 1; }
    described "$copy" "$TENSOR" model-sizes
  done

  say "5. Llama 3.1 8B's request files: 16 + 16 tokens (p01, as Llama 3.2 1B's), 128 + 128 and 512 + 512 (long1024)"
  # Each request file is made here; one that exists already must be the same bytes, one that does not is written.
  request_file() {
    local file="$1" tokens="$2" id="$3" prompt="$4" new="$5" name="$6"
    step "request-$name"
    printf '$ %s model-request %s %s %s %s %s > %s\n' "$TENSOR" "$WEIGHTS" "$tokens" "$id" "$prompt" "$new" \
      "$OUT/$name.request.txt" | out
    python3 -I scripts/m31-measure.py "request-$name" "$TENSOR" model-request "$WEIGHTS" "$tokens" "$id" "$prompt" \
      "$new" > "$OUT/$name.request.txt" 2> "$OUT/request-$name.err" || { out < "$OUT/request-$name.err"; exit 1; }
    out < "$OUT/request-$name.err"
    if [ -f "$file" ]; then
      cmp -s "$file" "$OUT/$name.request.txt" || { printf 'DIFFERENT %s\n' "$file" | out; exit 1; }
      printf 'SAME %s\n' "$file" | out
    else
      cp "$OUT/$name.request.txt" "$file"
      printf 'WRITTEN %s\n' "$file" | out
    fi
    run sha "$file"
  }
  request_file "$SMALL" "$PROMPTS" p01 16 16 small
  request_file "$MIDDLE" "$LONG" long1024 128 128 middle
  request_file "$FULL" "$LONG" long1024 512 512 full

  say "6. The census of the card's memory, phase by phase (tensor model-memory)"
  census 8b-32-22 "$DESC" "$WEIGHTS" "$SMALL" "$SMALL_PIECE"
  census 8b-32-28 "$DESC" "$WEIGHTS" "$SMALL" "$FULL_PIECE"
  census 8b-256-28 "$DESC" "$WEIGHTS" "$MIDDLE" "$FULL_PIECE" "$OUT/store-8b-256"
  # The witness of 512 + 512 tokens in memory if the machine has room for it: its cells at 8 bytes each, as
  # tensor model-sizes counts them, the products' outputs and the rest taken as 15 % more, and 32 GiB beside
  # (assumed, not measured); else in mapped files, if the disk has room for them.
  cells="$(DESCRIPTION="$DESC" "$TENSOR" model-sizes | awk '/^RESULT model_layout T=1024 / {for (i = 1; i <= NF; i++) if ($i ~ /^request_used=/) {sub(/request_used=/, "", $i); print $i}}')"
  need=$(( cells * 8 * 115 / 100 + 32 * 1024 * 1024 * 1024 ))
  avail=$(( $(awk '/^MemAvailable:/ {print $2}' /proc/meminfo) * 1024 ))
  disk_free="$(df -B1 --output=avail "$ROOT" | tail -1 | tr -d ' ')"
  if [ "$avail" -gt "$need" ]; then
    printf 'RESULT full_witness where=memory need_bytes=%s mem_available_bytes=%s cells=%s\n' "$need" "$avail" "$cells" | out
    census 8b-1024-28 "$DESC" "$WEIGHTS" "$FULL" "$FULL_PIECE"
  elif [ "$disk_free" -gt "$need" ]; then
    printf 'RESULT full_witness where=mapped need_bytes=%s mem_available_bytes=%s disk_avail_bytes=%s cells=%s\n' \
      "$need" "$avail" "$disk_free" "$cells" | out
    census 8b-1024-28 "$DESC" "$WEIGHTS" "$FULL" "$FULL_PIECE" "$OUT/store-8b-1024"
  else
    printf 'RESULT full_witness where=none need_bytes=%s mem_available_bytes=%s disk_avail_bytes=%s cells=%s\n' \
      "$need" "$avail" "$disk_free" "$cells" | out
    echo "neither the memory nor the disk has room for the witness of 512 + 512 tokens" >&2
    exit 1
  fi
  ;;

census1b)
  for f in "$LLAMA1" "$LLAMA1_FULL" "$TENSOR"; do [ -e "$f" ] || { echo "missing: $f" >&2; exit 1; }; done
  say "6c. Llama 3.2 1B's census at 512 + 512 tokens at 2^$FULL_PIECE, its witness in mapped files, as" \
    "research/runs/M32-h200.md made it before its run on an H200"
  run sha "$LLAMA1" "$LLAMA1_FULL" "$LLAMA1_DESC"
  census 1b-1024-28 "$LLAMA1_DESC" "$LLAMA1" "$LLAMA1_FULL" "$FULL_PIECE" "$OUT/store-1b-1024"
  ;;

disk)
  for f in "$WEIGHTS" "$FULL" "$TENSOR"; do [ -e "$f" ] || { echo "missing: $f" >&2; exit 1; }; done
  say "6b. The census of Llama 3.1 8B's request of 512 + 512 tokens at 2^$FULL_PIECE, its witness in mapped files:" \
    "the disk they take"
  census 8b-1024-28-mapped "$DESC" "$WEIGHTS" "$FULL" "$FULL_PIECE" "$OUT/store-8b-1024"
  ;;

prove)
  for f in "$WEIGHTS" "$SMALL" "$GPT2" "$TENSOR"; do [ -e "$f" ] || { echo "missing: $f" >&2; exit 1; }; done
  require_sp1_tools
  say "7. The guest programs as built: the whole request's, which must be the recorded one, the slice's and the block's"
  step program
  printf '$ %s model-program\n' "$TENSOR" | out
  "$TENSOR" model-program 2>&1 | out
  want="$(awk '$1 == "elf_bytes" {b = $2} $1 == "elf_sha256" {s = $2} $1 == "vkey_bytes32" {v = $2}
    END {print "bytes=" b " sha256=" s " vkey=" v}' crates/tensor-model-verifier/program.txt)"
  grep -q "^RESULT model_program $want " "$LOG" ||
    { echo "the whole request's program built here is not the one of crates/tensor-model-verifier/program.txt ($want)" | out; exit 1; }
  printf 'PROGRAM the recorded one: %s\n' "$want" | out
  run "$TENSOR" program
  run "$TENSOR" block-program

  say "8. GPT-2 124M's R by streaming: a control of this build, which must give M19's R"
  step gpt2-root
  measured gpt2-root "$TENSOR" model-root "$GPT2"

  say "9. Llama 3.1 8B: R by streaming at 2^33, saved beside its weights file"
  step llama8b-root
  measured llama8b-root DESCRIPTION="$DESC" "$TENSOR" model-root "$WEIGHTS"
  printf 'RESULT saved_R bytes=%s\n' "$(bytes_of "$WEIGHTS.r")" | out

  say "10. Llama 3.1 8B's request of 16 + 16 tokens at a piece of 2^$SMALL_PIECE, R's values read from the mapped" \
    "weights file: proved, verified natively, and its guest in SP1's executor"
  step "llama8b-32-$SMALL_PIECE"
  measured "llama8b-32-$SMALL_PIECE" DESCRIPTION="$DESC" "$TENSOR" model-prove "$WEIGHTS" "$SMALL" "$SMALL_PIECE" \
    "$OUT/llama8b-32-$SMALL_PIECE.proof" "$OUT/llama8b-32-$SMALL_PIECE.claim"
  run sha "$OUT/llama8b-32-$SMALL_PIECE.proof" "$OUT/llama8b-32-$SMALL_PIECE.claim"
  step "guest-llama8b-32-$SMALL_PIECE"
  measured "guest-llama8b-32-$SMALL_PIECE" DESCRIPTION="$DESC" "$TENSOR" model-guest "$WEIGHTS" \
    "$OUT/llama8b-32-$SMALL_PIECE.claim" "$OUT/llama8b-32-$SMALL_PIECE.proof"

  say "11. Llama 3.1 8B's tamper cases at a piece of 2^$SMALL_PIECE, natively and in the guest"
  step llama8b-tamper
  measured llama8b-tamper DESCRIPTION="$DESC" "$TENSOR" model-tamper "$WEIGHTS" "$SMALL" "$SMALL_PIECE"
  ;;
tamper)
  for f in "$WEIGHTS" "$WEIGHTS.r" "$SMALL" "$TENSOR"; do [ -e "$f" ] || { echo "missing: $f" >&2; exit 1; }; done
  say "12. Llama 3.1 8B's tamper cases at a piece of 2^$SMALL_PIECE, natively and in the guest, by themselves: the guest program as built, the weights file and its saved R, then the cases"
  step program
  printf '$ %s model-program\n' "$TENSOR" | out
  "$TENSOR" model-program 2>&1 | out
  want="$(awk '$1 == "elf_bytes" {b = $2} $1 == "elf_sha256" {s = $2} $1 == "vkey_bytes32" {v = $2}
    END {print "bytes=" b " sha256=" s " vkey=" v}' crates/tensor-model-verifier/program.txt)"
  grep -q "^RESULT model_program $want " "$LOG" ||
    { echo "the whole request's program built here is not the one of crates/tensor-model-verifier/program.txt ($want)" | out; exit 1; }
  printf 'PROGRAM the recorded one: %s\n' "$want" | out
  step weights
  run sha "$WEIGHTS" "$WEIGHTS.r" "$SMALL"
  printf 'RESULT weights_file bytes=%s saved_R_bytes=%s\n' "$(bytes_of "$WEIGHTS")" "$(bytes_of "$WEIGHTS.r")" | out
  step llama8b-tamper
  measured llama8b-tamper DESCRIPTION="$DESC" "$TENSOR" model-tamper "$WEIGHTS" "$SMALL" "$SMALL_PIECE"
  ;;
esac

printf '\nwall time of this stage: %d s\nM31 STAGE %s DONE\n' "$SECONDS" "$STAGE" | out
