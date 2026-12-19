#!/usr/bin/env bash
# Milestone M40: the session's order (CARD_SP1, crates/tensor-host/src/card.rs) in the census by form of milestone M38.
# `tensor model-memory-form` (crates/tensor-host, src/memory.rs) counts what the card engine's buffers hold at once,
# phase by phase, from a model's description and the request's size alone (no witness, no weights), and since M40 its
# line `form_order` gives what they hold while SP1's server runs: the engine's peak with SP1's server beside (the pool
# keeps it), none with SP1's server after (the session gives the card back first).
#
#   scripts/m40-census.sh TENSOR
#
# TENSOR is this checkout's `tensor`, built with `(cd crates/tensor-host && cargo build --release --locked)`. The runs:
#   1. the four models' requests of 512 + 512 tokens at a piece of 2^28, every block held, each with CARD_SP1=beside
#      and CARD_SP1=after, with milestone M38's census's switches and exceptions' logs (scripts/m38-census.sh, its
#      section 3);
#   2. an order the command does not know, refused.
# The derived figures are model/m40_session.py's, on the record that holds this run's log.
#
# Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
# scripts/m10-setup.sh downloads it, and whoever runs that script is bound by them. Llama 3.2 1B and Llama 3.1 8B are
# Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; scripts/m30-setup.sh
# downloads them from Meta's repositories, and whoever runs that script is bound by them. Their descriptions alone are
# read here, not their weights.
# 0 GPU-hours; about a minute on the laptop. Output is scrubbed of this machine's paths and kept in out/m40/census.log.
#
# No security claim. The census is of the engine's buffers: what the card's table makes itself, the process's own and
# SP1's server are not in it (model/m40_session.py adds the last two from the records, as model/m38_census.py does).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

if [ "$#" -ne 1 ]; then
  echo "usage: scripts/m40-census.sh TENSOR" >&2
  exit 2
fi
TENSOR="$1"
[ -x "$TENSOR" ] || { echo "not an executable: $TENSOR" >&2; exit 2; }
OUT=out/m40
mkdir -p "$OUT"
LOG="$OUT/census.log"
: > "$LOG"
out() { scrub | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
part() { printf '\n### %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; "$@" 2>&1 | out; }
# The census of a model in an order: census DESC SWITCHES ORDER TOKENS REPLY PIECE SETTING [LOG_E]
census() {
  local desc="$1" switches="$2" order="$3" tokens="$4" reply="$5" piece="$6" setting="$7" log_e="${8:-}"
  local envs=("DESCRIPTION=$desc")
  [ -n "$switches" ] && read -r -a more <<<"$switches" && envs+=("${more[@]}")
  [ -n "$log_e" ] && envs+=("LOG_E=$log_e")
  envs+=("CARD_SP1=$order")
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
say "1. The census of the four models' requests of 512 + 512 tokens in each order"
for order in beside after; do
  part "GPT-2 124M, $order"
  census descriptions/gpt2-124m.txt "$ON" "$order" 1024 512 28 all 12
  part "Gemma 3 270M, $order"
  census descriptions/gemma-3-270m.txt "CARD_TREES=card" "$order" 1024 512 28 all
  part "Llama 3.2 1B, $order"
  census descriptions/llama-3.2-1b.txt "CARD_TREES=card" "$order" 1024 512 28 all
  part "Llama 3.1 8B, $order"
  census descriptions/llama-3.1-8b.txt "CARD_TREES=card" "$order" 1024 512 28 all
done

say "2. An order the command does not know"
printf '$ DESCRIPTION=descriptions/gpt2-124m.txt CARD_SP1=first %s model-memory-form 1024 512 28 all\n' "$TENSOR" | out
code=0
DESCRIPTION=descriptions/gpt2-124m.txt CARD_SP1=first "$TENSOR" model-memory-form 1024 512 28 all > "$OUT/refused.txt" 2>&1 || code=$?
out < "$OUT/refused.txt"
echo "exit=$code" | out
[ "$code" = 1 ] || { echo "the unknown order was not refused with exit code 1" >&2; exit 1; }
echo "M40 CENSUS DONE" | out
