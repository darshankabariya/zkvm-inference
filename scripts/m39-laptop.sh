#!/usr/bin/env bash
# Milestone M39 on the laptop: the witness of Llama 3's form made by the card's table (CARD_WITNESS=card), held to the
# CPU's on the host's build of the card's passes (crates/tensor-card), each test file timed; the engine's own count of
# its buffers on Llama 3.2 1B's request of 16 + 16 tokens; then the census of the card's memory by form for Llama 3's
# form with the card's witness (`tensor model-memory-form`). No card runs here: the host's build gives the card's
# integers, its products being a loop of 32-bit sums where a card's are cuBLAS's int8 products.
#
#   scripts/m39-laptop.sh TENSOR
#
# TENSOR is this checkout's `tensor`, built with `(cd crates/tensor-host && cargo build --release --locked)`, with or
# without `--features card-host` (the census is not behind it). The runs:
#   1. the bound of the card's int8 products' sums (model/m39_int8.py, derived);
#   2. crates/tensor-card's tests on the host's table, each run timed (its line LAPTOP): tests/gemm.rs (the products cut
#      into pieces of 7 bits against plain integer products on every product shape of Llama 3.2 1B and Llama 3.1 8B);
#      tests/witness.rs (every part of the witness of the synthetic models of GPT-2's template and of Llama 3's form,
#      and of GPT-2 124M's and Llama 3.2 1B's requests of 16 + 16 tokens, value for value, every block made again; the
#      refusals); tests/engine.rs's tests of Llama 3's form and of the setting N (the synthetic models of Llama 3's form
#      in every way of the engine, word for word with the CPU prover's proof; the setting N's three refusals); then,
#      `--ignored`, Llama 3.2 1B's request of 16 + 16 tokens at a piece of 2^22 in four ways of the engine, word for
#      word with the CPU prover's proof; and the engine's own count of its buffers on that request, M36's way, every
#      block held and 2 blocks held, run by itself, as its counter is the process's (it prints the request's exceptions'
#      log);
#   3. the census of Llama 3.2 1B's request of 16 + 16 tokens at a piece of 2^22 with the card's trees and witness,
#      every block held and 2 blocks held, with the exceptions' log of 2. (LOG_E), for the engine's own count; then of
#      Llama 3.2 1B's and Llama 3.1 8B's requests of 512 + 512 tokens at a piece of 2^28, every block held and with
#      fewer blocks held (1B: 8 and 2; 8B: 31 down to 2), the exceptions' log at the most a proof may name, as M38's
#      census took it for the rotated models.
# The derived figures are model/m39_int8.py's and model/m39_census.py's, which holds the census to the engine's own
# count and sets each model's peak beside an H200's memory; the GPU-hours of the card's run, scripts/m39-gpu.sh, are
# model/m39_plan.py's, which reads this run's lines LAPTOP from its record (research/runs/M39-laptop.md).
#
# Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
# Agreements; scripts/m30-setup.sh downloads them from Meta's repositories, and whoever runs that script is bound by
# them. Llama 3.2 1B's integer weights file (out/llama3-1b-int.bin, which scripts/m30-setup.sh makes) is read here;
# Llama 3.1 8B's description alone. 0 GPU-hours; about forty minutes on the laptop, most of it the proofs of Llama 3.2
# 1B's request of 16 + 16 tokens. Output is scrubbed of this machine's paths and kept in out/m39/laptop.log.
#
# No security claim. Equal proofs mean that the host's build gave the CPU prover's proof of these requests in each way,
# and nothing about others.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

if [ "$#" -ne 1 ]; then
  echo "usage: scripts/m39-laptop.sh TENSOR" >&2
  exit 2
fi
TENSOR="$1"
[ -x "$TENSOR" ] || { echo "not an executable: $TENSOR" >&2; exit 2; }
for f in out/gpt2-int.bin out/llama3-1b-int.bin; do
  [ -f "$f" ] || { echo "missing: $f (scripts/m1-setup.sh and scripts/m30-setup.sh make them)" >&2; exit 1; }
done
OUT=out/m39
mkdir -p "$OUT"
LOG="$OUT/laptop.log"
: > "$LOG"
out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
# A test run of crates/tensor-card, timed: name, then cargo test's arguments.
tests() {
  local name="$1" code=0 from
  shift
  printf '$ (cd crates/tensor-card && cargo test --release --locked %s)\n' "$*" | out
  from="$(date +%s)"
  (cd crates/tensor-card && cargo test --release --locked "$@" 2>&1) > "$OUT/test-$name.txt" || code=$?
  grep -E '^(test |the host|the card|skipped|MAKINGS|BUFS_PEAK|LOG_E|running [0-9]+ test)' "$OUT/test-$name.txt" | cut -c1-400 | out
  echo "LAPTOP name=$name exit=$code wall_s=$(($(date +%s) - from)) passed=$(grep -cE '^test .* ok$' "$OUT/test-$name.txt" || true) failed=$(grep -cE '^test .* FAILED$' "$OUT/test-$name.txt" || true)" | out
  [ "$code" = 0 ] || { grep -E 'panicked' -A3 "$OUT/test-$name.txt" | head -20 | out; exit 1; }
}
# The census of a model: census DESC TOKENS REPLY PIECE SETTING [LOG_E] (TOKENS the request's, the reply's among them)
census() {
  local desc="$1" tokens="$2" reply="$3" piece="$4" setting="$5" log_e="${6:-}"
  local envs=("DESCRIPTION=$desc" CARD_TREES=card CARD_WITNESS=card)
  [ -n "$log_e" ] && envs+=("LOG_E=$log_e")
  printf '$ %s %s model-memory-form %s %s %s %s\n' "${envs[*]}" "$TENSOR" "$tokens" "$reply" "$piece" "$setting" | out
  env "${envs[@]}" "$TENSOR" model-memory-form "$tokens" "$reply" "$piece" "$setting" 2>&1 | out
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
run shasum -a 256 out/llama3-1b-int.bin descriptions/llama-3.2-1b.txt descriptions/llama-3.1-8b.txt tests/requests/llama3-1b-16x16.txt

say "1. The bound of the card's int8 products' sums"
run python3 -I model/m39_int8.py

say "2. crates/tensor-card's tests on the host's table"
tests gemm --test gemm
tests witness --test witness -- --nocapture
tests engine-llama3 --test engine -- --nocapture llama3 the_setting_n
tests engine-1b --test engine -- --ignored --exact the_tables_passes_give_the_cpus_proof_on_llama3_1b_at_16_and_16 --nocapture
tests memory-1b --test engine -- --ignored --exact the_memory_of_m39_on_llama3_1b_at_16_and_16 --nocapture

say "3. The census of the card's memory by form, Llama 3's form with the card's witness"
LOG_E_1B="$(sed -n 's/^LOG_E \([0-9]*\)$/\1/p' "$OUT/test-memory-1b.txt")"
[ -n "$LOG_E_1B" ] || { echo "no line LOG_E in the engine's count" | out; exit 1; }
census descriptions/llama-3.2-1b.txt 32 16 22 all "$LOG_E_1B"
census descriptions/llama-3.2-1b.txt 32 16 22 2 "$LOG_E_1B"
for setting in all 8 2; do census descriptions/llama-3.2-1b.txt 1024 512 28 "$setting"; done
for setting in all 31 28 25 22 20 19 18 17 16 12 8 2; do census descriptions/llama-3.1-8b.txt 1024 512 28 "$setting"; done
echo "M39 LAPTOP DONE" | out
