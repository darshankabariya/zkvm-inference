#!/usr/bin/env bash
# Milestone M38: the card's memory by form, before any card runs it. `tensor model-memory-form` (crates/tensor-host,
# src/memory.rs) counts what the card engine's buffers hold at once under the memory of M38 (crates/tensor-card,
# `Memory`), phase by phase, from a model's description and the request's size alone: no witness, no weights.
#
#   scripts/m38-census.sh TENSOR
#
# TENSOR is this checkout's `tensor`, built with `(cd crates/tensor-host && cargo build --release --locked)`. The runs:
#   1. the census of GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22, setting `all`, with the trees and the
#      witness made by the card's table (CARD_TREES=card CARD_WITNESS=card), and its exceptions' log, 8, from
#      research/runs/M37-layout.md;
#   2. the engine's own count of its buffers on that request, M36's way and M38's (every block held, and 2 blocks held
#      since M38's second part), on the host's build of the card's passes: crates/tensor-card's ignored test
#      `the_memory_of_m38_on_gpt2_at_16_and_16`, run alone, as the counter is the process's (it reads
#      out/gpt2-int.bin, which scripts/m1-setup.sh makes);
#   3. the census of the four models' requests of 512 + 512 tokens at a piece of 2^28, the piece of M32's to M36's
#      requests on a card: every block held; GPT-2 124M's also with two blocks held; Llama 3.1 8B's also with 31 to 24,
#      22, 20 and 16 blocks held. A number of blocks is the engine's setting N (M38's second part), which makes the
#      other blocks again where they are read; the card makes GPT-2's blocks again only, so Llama 3.1 8B's figures with
#      fewer blocks are projected. GPT-2 124M's exceptions' log is its record's, 12 (research/runs/M37-general.md); the
#      other models have none at 512 + 512 tokens, and the census takes the most a proof may name, 2^20;
#   4. the census of GPT-2 124M's request of 16 + 16 tokens as in 1., with 2 blocks held (M38's second part), for the
#      engine's own count of that way in 2.
# The derived figures are model/m38_census.py's, on the record that holds this run's log.
#
# Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
# scripts/m10-setup.sh downloads it, and whoever runs that script is bound by them. Llama 3.2 1B and Llama 3.1 8B are
# Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; scripts/m30-setup.sh
# downloads them from Meta's repositories, and whoever runs that script is bound by them. Their descriptions alone are
# read here, not their weights.
# 0 GPU-hours; about ten minutes on the laptop, most of it the engine's count. Output is scrubbed of this machine's
# paths and kept in out/m38/census.log.
#
# No security claim. The census is of the engine's buffers: what the card's table makes itself (its encoder's scratch
# memory), the process's own and SP1's server are not in it (model/m38_census.py adds the last two from the records).
# Run model/m38_census.py on this run's log for the derived figures: python3 -I model/m38_census.py out/m38/census.log
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

if [ "$#" -ne 1 ]; then
  echo "usage: scripts/m38-census.sh TENSOR" >&2
  exit 2
fi
TENSOR="$1"
[ -x "$TENSOR" ] || { echo "not an executable: $TENSOR" >&2; exit 2; }
[ -f out/gpt2-int.bin ] || { echo "missing: out/gpt2-int.bin (scripts/m1-setup.sh makes it)" >&2; exit 1; }
OUT=out/m38
mkdir -p "$OUT"
LOG="$OUT/census.log"
: > "$LOG"
out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
part() { printf '\n### %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
# The census of a model: census DESC SWITCHES TOKENS REPLY PIECE SETTING [LOG_E]
census() {
  local desc="$1" switches="$2" tokens="$3" reply="$4" piece="$5" setting="$6" log_e="${7:-}"
  local envs=("DESCRIPTION=$desc")
  [ -n "$switches" ] && read -r -a more <<<"$switches" && envs+=("${more[@]}")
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

ON="CARD_TREES=card CARD_WITNESS=card"
say "1. The census of GPT-2 124M's request of 16 + 16 tokens"
census descriptions/gpt2-124m.txt "$ON" 32 16 22 all 8

say "2. The engine's own count on that request"
printf '$ (cd crates/tensor-card && cargo test --release --locked --test engine -- --ignored --exact the_memory_of_m38_on_gpt2_at_16_and_16 --nocapture)\n' | out
(cd crates/tensor-card && cargo test --release --locked --test engine -- --ignored --exact the_memory_of_m38_on_gpt2_at_16_and_16 --nocapture 2>&1) \
  | { grep -E '^(BUFS_PEAK|BUFS_SCOPE|R_COPY|MAKINGS|test result:|test the_memory)' || true; } | out

say "3. The census of the four models' requests of 512 + 512 tokens"
part "GPT-2 124M, every block"
census descriptions/gpt2-124m.txt "$ON" 1024 512 28 all 12
part "GPT-2 124M, two blocks"
census descriptions/gpt2-124m.txt "$ON" 1024 512 28 2 12
part "Gemma 3 270M, every block"
census descriptions/gemma-3-270m.txt "CARD_TREES=card" 1024 512 28 all
part "Llama 3.2 1B, every block"
census descriptions/llama-3.2-1b.txt "CARD_TREES=card" 1024 512 28 all
part "Llama 3.1 8B, every block"
census descriptions/llama-3.1-8b.txt "CARD_TREES=card" 1024 512 28 all
for n in 31 30 29 28 27 26 25 24 22 20 16; do
  part "Llama 3.1 8B, $n blocks"
  census descriptions/llama-3.1-8b.txt "CARD_TREES=card" 1024 512 28 "$n"
done
say "4. The census of GPT-2 124M's request of 16 + 16 tokens, 2 blocks held"
census descriptions/gpt2-124m.txt "$ON" 32 16 22 2 8
echo "M38 CENSUS DONE" | out
