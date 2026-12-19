#!/usr/bin/env bash
# Milestone M41: the card's check of the fix of the batching's step that makes the claims' tables (crates/tensor-card,
# `claim_tables` and include/card/batching.cuh), for a rental that runs for something else. That rental's script
# sources this file, then calls the function once its command `tensor` is built for the card:
#
#   source scripts/m41-card.sh
#   m41_card_check TENSOR WEIGHTS PIECE OUT RES REQUEST...
#
# TENSOR: the command `tensor` of crates/tensor-host built with the features card and cuda; WEIGHTS: GPT-2 124M's
# integer weights file; PIECE: the trees' piece, 28 as in milestone M38's sessions; OUT: a folder for the proofs; RES:
# the run's folder of results, which gets the sessions' output and the check's lines (m41-check.txt); REQUEST...: the
# five requests of 512 + 512 tokens of milestone M35's session (the bundles' requests/request-0.txt to request-4.txt).
# M41_WRAP, if set, is put before each run of TENSOR (for example `taskset -c 0-31`).
#
# It runs two sessions of the five requests (`tensor card-session WEIGHTS PIECE OUT/WAY cuda REQUEST...`), as M38's
# first two sessions did: the trees and the witness the card's (CARD_TREES=card, CARD_WITNESS=card), SP1's proof of
# each request beside (CARD_SP1=beside), the cells held as milestone M36 held them (CARD_MEMORY=off), then by form
# (CARD_MEMORY=all). For each session it reads the line of the setting (card_session_setup), each request's setting
# (card_memory) and its proof (card_session_request), each request's batching (card_phase, phase "batching") and, at
# all, each request's step (card_host, "batching: the claims' tables"), and the session's time (card_session); it
# checks that the two sessions' tensor proofs are the same bytes, request for request. It prints, and keeps in
# RES/m41-check.txt:
#   M41CHECK way=off requests=5 batching_s=SUM batching_a_request_s=MEAN step_a_request_s=- session_s=S setup_s=T
#   M41CHECK way=all requests=5 batching_s=SUM batching_a_request_s=MEAN step_a_request_s=MEAN session_s=S setup_s=T
#   M41CHECK proofs_same=yes requests=5
#   M41CHECK goal=met|not_met all_a_request_s=MEAN off_a_request_s=MEAN
# and returns 0 once every line was there and the proofs are the same, whether the goal was met or not (the record
# says which: the batching a request at all no slower than at off); otherwise 1, after a line `M41CHECK STOPPED: why`.
# Every line it matches is one that crates/tensor-host/src/card.rs prints, rendered from its format strings by
# tests/m20/test_m41.py, which also runs the function with a stand-in for TENSOR.
#
# Its time on one H200 is projected by model/m41_batching.py from M38's two sessions (research/runs/M38-h200.md); its
# GPU-hours are the rental's. No security claim: equal bytes mean that the card gave the same proof of these requests
# at the two settings, and nothing about other requests.

# m41_card_check TENSOR WEIGHTS PIECE OUT RES REQUEST...
m41_card_check() {
  if [ "$#" -lt 6 ]; then
    echo "M41CHECK STOPPED: usage: m41_card_check TENSOR WEIGHTS PIECE OUT RES REQUEST..."
    return 1
  fi
  local tensor="$1" weights="$2" piece="$3" out="$4" res="$5"
  shift 5
  local n="$#" way log code k got want line
  local -a wrap=()
  [ -n "${M41_WRAP:-}" ] && read -r -a wrap <<< "$M41_WRAP"
  mkdir -p "$out" "$res" || { echo "M41CHECK STOPPED: no folder $out or $res"; return 1; }
  : > "$res/m41-check.txt"
  for way in off all; do
    log="$res/m41-session-$way.txt"
    mkdir -p "$out/$way"
    code=0
    ( export CARD_TREES=card CARD_WITNESS=card CARD_MEMORY="$way" CARD_SP1=beside
      exec ${wrap[@]+"${wrap[@]}"} "$tensor" card-session "$weights" "$piece" "$out/$way" cuda "$@" ) > "$log" 2>&1 || code=$?
    if [ "$code" != 0 ]; then
      tail -20 "$log"
      echo "M41CHECK STOPPED: the session at $way failed (exit code $code)" | tee -a "$res/m41-check.txt"
      return 1
    fi
    if ! _m41_session "$log" "$way" "$piece" "$n" >> "$res/m41-check.txt"; then
      tail -1 "$res/m41-check.txt"
      return 1
    fi
    tail -1 "$res/m41-check.txt"
  done
  for k in $(seq 0 $((n - 1))); do
    got="$(_m41_proof "$res/m41-session-all.txt" "$k")"
    want="$(_m41_proof "$res/m41-session-off.txt" "$k")"
    if [ -z "$got" ] || [ -z "$want" ] || [ ! -f "$got" ] || [ ! -f "$want" ]; then
      echo "M41CHECK STOPPED: request $k's tensor proof is not where its session's line says" | tee -a "$res/m41-check.txt"
      return 1
    fi
    if [ "$(_m41_sha "$got")" != "$(_m41_sha "$want")" ]; then
      echo "M41CHECK STOPPED: request $k's tensor proof at all is not the one at off" | tee -a "$res/m41-check.txt"
      return 1
    fi
  done
  echo "M41CHECK proofs_same=yes requests=$n" | tee -a "$res/m41-check.txt"
  line="$(awk '$1 == "M41CHECK" && $2 == "way=off" { sub("batching_a_request_s=", "", $5); o = $5 }
               $1 == "M41CHECK" && $2 == "way=all" { sub("batching_a_request_s=", "", $5); a = $5 }
               END { printf "goal=%s all_a_request_s=%s off_a_request_s=%s", (a + 0 <= o + 0 ? "met" : "not_met"), a, o }' \
          "$res/m41-check.txt")"
  echo "M41CHECK $line" | tee -a "$res/m41-check.txt"
  return 0
}

# _m41_session LOG WAY PIECE N: the session's lines; one line M41CHECK way=..., or M41CHECK STOPPED: ... and 1.
_m41_session() {
  local log="$1" way="$2" piece="$3" n="$4" count
  count="$(grep -cE "^RESULT card_session_setup backend=cuda requests=$n piece=$piece .* card_memory=$way sp1=beside " "$log" || true)"
  [ "$count" = 1 ] || { echo "M41CHECK STOPPED: the session at $way did not start $n requests at the setting $way"; return 1; }
  count="$(grep -cE "^RESULT card_memory T=1024 piece=$piece setting=$way " "$log" || true)"
  [ "$count" = "$n" ] || { echo "M41CHECK STOPPED: the session at $way held another setting, or not $n requests"; return 1; }
  count="$(grep -cE "^RESULT card_session_request index=[0-9]+ .* proof=[^ ]+ " "$log" || true)"
  [ "$count" = "$n" ] || { echo "M41CHECK STOPPED: the session at $way did not prove $n requests"; return 1; }
  count="$(grep -cE "^RESULT card_phase T=1024 piece=$piece phase=\"batching\" seconds=[0-9.]+$" "$log" || true)"
  [ "$count" = "$n" ] || { echo "M41CHECK STOPPED: the session at $way did not give $n requests' batching"; return 1; }
  count="$(grep -cE "^RESULT card_host T=1024 piece=$piece part=\"batching: the claims' tables\" seconds=[0-9.]+$" "$log" || true)"
  if [ "$way" = all ]; then
    [ "$count" = "$n" ] || { echo "M41CHECK STOPPED: the session at all did not give $n requests' step"; return 1; }
  else
    [ "$count" = 0 ] || { echo "M41CHECK STOPPED: the session at off made the claims' tables"; return 1; }
  fi
  count="$(grep -cE "^RESULT card_session backend=cuda requests=$n setup_s=[0-9.]+ seconds=[0-9.]+ sp1=beside$" "$log" || true)"
  [ "$count" = 1 ] || { echo "M41CHECK STOPPED: the session at $way did not end"; return 1; }
  awk -v way="$way" -v n="$n" '
    /^RESULT card_phase T=1024 / && /phase="batching"/ { sub("seconds=", "", $NF); b += $NF }
    /^RESULT card_host T=1024 / && /part="batching: the claims. tables"/ { sub("seconds=", "", $NF); s += $NF; ns++ }
    /^RESULT card_session backend=/ { for (i = 1; i <= NF; i++) { if ($i ~ /^seconds=/) { t = substr($i, 9) } if ($i ~ /^setup_s=/) { u = substr($i, 9) } } }
    END { printf "M41CHECK way=%s requests=%d batching_s=%.3f batching_a_request_s=%.3f step_a_request_s=%s session_s=%s setup_s=%s\n",
                 way, n, b, b / n, (ns ? sprintf("%.3f", s / ns) : "-"), t, u }' "$log"
}

# _m41_proof LOG K: the path of request K's tensor proof, as the session's line gives it.
_m41_proof() {
  awk -v k="$2" '$1 == "RESULT" && $2 == "card_session_request" && $3 == "index=" k {
    for (i = 4; i <= NF; i++) if ($i ~ /^proof=/) { print substr($i, 7); exit } }' "$1"
}

_m41_sha() {
  if command -v sha256sum > /dev/null; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}
