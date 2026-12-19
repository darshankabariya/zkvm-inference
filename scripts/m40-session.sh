# Milestone M40 on a rented card: the session's two orders (CARD_SP1, crates/tensor-host/src/card.rs). Not run by
# itself: a rented run's script sources this file and calls
#
#   m40_sessions
#
# once it has built the command `tensor` with the card's passes and SP1's CUDA prover, written R's commitment beside
# the weights (`tensor model-root`) and started its samples of the card (scripts/m38-gpu.sh, steps 1 to 5, does all
# of it). The caller defines TENSOR (the command), RES (the folder of results), LIST (the CPUs of the runs, for
# taskset), PIECE (28 for the requests of 512 + 512 tokens), BUNDLE (a folder holding requests/request-0.txt to
# requests/request-4.txt, milestone M35's five) and SAMPLES (the samples' file, lines `UNIX,USE_%,MEMORY_MIB,` then
# `PID,PROCESS,MIB` for each process on the card, separated by `;`, as scripts/m38-gpu.sh writes them), and the
# functions stop, pack and sha of scripts/m38-gpu.sh; the current folder is the repository, with out/gpt2-int.bin.
# M40_TIME names another program than /usr/bin/time (tests/m20/test_m40.py rehearses the step with stand-ins).
#
# What it does, in order; each check stops the run if it fails:
#   1. a session of the five requests with CARD_SP1=beside (milestone M35's order: SP1's client and key first, then each
#      request's tensor proof and SP1's proof in turn), then one with CARD_SP1=after (every tensor proof first, the card
#      given back, then SP1's client, its key and the five SP1 proofs), each with milestone M38's memory
#      (CARD_TREES=card CARD_WITNESS=card CARD_MEMORY=all, or CARD_MEMORY=$M40_MEMORY if the caller sets it). Each
#      session's lines must hold: its order on `card_session_setup` and on `card_session_before_sp1` (the card given
#      back under after, not under beside), five `card_session_request` lines numbered 0 to 4, five SP1 proofs whose
#      public values are the claim, C and the description's SHA-256, each request's witness the card's, and under
#      after every `card_prove` before the first `card_sp1_prove`;
#   2. request for request, the two orders' tensor proofs, claims and SP1 public values the same bytes (the lines
#      PROOF); SP1's proofs' own bytes are compared and reported, not required;
#   3. request 0's SP1 proof of each order verified again by `tensor card-sp1-verify` (SP1's light client, no card);
#   4. the card's memory from the samples (scripts/m40-peaks.py): in each session and in each of its phases, the
#      card's highest, the tensor process's and SP1's server's own (the lines PEAK), and the card's memory just
#      before SP1's client starts, from the session's own line and from the samples (the lines BEFORE).
# Its lines go to $RES/m40-sessions.txt, $RES/m40-session-ORDER.txt, $RES/m40-proofs.txt, $RES/m40-verify-ORDER.txt
# and $RES/m40-peaks.txt; the five SP1 proofs and claims of each order to $RES/m40-ORDER/. Nothing of the rental is
# printed (D-014). No security claim: equal bytes mean that the card gave the same tensor proofs, claims and SP1
# public values of these requests in both orders, and nothing about others.

M40_ORDERS="beside after"

# The value of the field NAME on a line read from standard input (`NAME=VALUE`, fields separated by spaces).
m40_field() { tr ' ' '\n' | sed -n "s/^$1=//p" | head -1; }

# Request K's line KIND (its K+1-th) of the session ORDER: kind, order, k.
m40_line() { { grep "^RESULT $1 " "$RES/m40-session-$2.txt" || true; } | sed -n "$(($3 + 1))p"; }

m40_session() {  # order
  local order="$1" code=0 f
  mkdir -p "out/m40/$order" "$RES/m40-$order"
  echo "SESSION way=$order card_sp1=$order card_memory=$CARD_MEMORY from_unix=$(date +%s.%N | cut -c1-14)" >> "$RES/m40-sessions.txt"
  CARD_SP1="$order" CUDA_VISIBLE_DEVICES=0 taskset -c "$LIST" "${M40_TIME:-/usr/bin/time}" -v "$TENSOR" card-session out/gpt2-int.bin \
    "$PIECE" "out/m40/$order" cuda "$BUNDLE"/requests/request-{0,1,2,3,4}.txt > "$RES/m40-session-$order.txt" 2>&1 || code=$?
  echo "SESSION way=$order card_sp1=$order card_memory=$CARD_MEMORY to_unix=$(date +%s.%N | cut -c1-14) exit=$code" >> "$RES/m40-sessions.txt"
  grep -E '^RESULT card_(session|session_setup|session_before_sp1|session_request|sp1_client) ' "$RES/m40-session-$order.txt" | cut -c1-400 || true
  cp -f "out/m40/$order"/*.sp1 "out/m40/$order"/*.claim "$RES/m40-$order/" 2> /dev/null || true
  pack
  [ "$code" = 0 ] || { tail -20 "$RES/m40-session-$order.txt"; stop "the session $order failed (exit code $code)"; }
  f="$RES/m40-session-$order.txt"
  [ "$(grep -c "^RESULT card_session_setup .* sp1=$order " "$f")" = 1 ] || stop "the session $order did not say its order"
  if [ "$order" = after ]; then
    [ "$(grep -c '^RESULT card_session_before_sp1 sp1=after .* given_back=yes ' "$f")" = 1 ] || stop "the session after did not give the card back"
    [ "$(awk '/^RESULT card_prove / { p = NR } /^RESULT card_sp1_prove / && !s { s = NR } END { print (p && s && p < s) ? "yes" : "no" }' "$f")" = yes ] ||
      stop "the session after made an SP1 proof before its last tensor proof"
  else
    [ "$(grep -c "^RESULT card_session_before_sp1 sp1=$order .* given_back=no " "$f")" = 1 ] || stop "the session $order gave the card back"
  fi
  [ "$({ grep '^RESULT card_session_request ' "$f" || true; } | m40_index)" = "0 1 2 3 4" ] || stop "the session $order's requests are not 0 to 4 in order"
  [ "$(grep -c '^RESULT card_sp1_prove .* public_values_equal_claim_C_description=yes ' "$f")" = 5 ] || stop "an SP1 proof of the session $order whose public values are not the claim"
  [ "$(grep -c '^RESULT card_witness_by .*made_by=table refused=no' "$f")" = 5 ] || stop "a witness of the session $order is not the card's"
  [ "$(grep -c "^RESULT card_memory .*setting=$CARD_MEMORY " "$f")" = 5 ] || stop "the session $order did not hold the setting $CARD_MEMORY"
}

# The indices of the request lines on standard input, on one line.
m40_index() { while read -r l; do echo "$l" | m40_field index; done | paste -sd' ' -; }

m40_sessions() {
  local order k p c v s1 s2 line
  for v in TENSOR RES LIST PIECE BUNDLE SAMPLES; do
    [ -n "${!v:-}" ] || { echo "m40_sessions: $v is not set" >&2; return 2; }
  done
  for v in stop pack sha; do
    declare -F "$v" > /dev/null || { echo "m40_sessions: the function $v is not defined" >&2; return 2; }
  done
  export CARD_TREES=card CARD_WITNESS=card CARD_MEMORY="${M40_MEMORY:-all}"
  for order in $M40_ORDERS; do
    m40_session "$order"
  done
  for k in 0 1 2 3 4; do
    p="$(sha "out/m40/beside/$k.proof")"
    c="$(sha "out/m40/beside/$k.claim")"
    v="$(m40_line card_sp1_prove beside "$k" | m40_field public_values_sha256)"
    s1="$(sha "out/m40/beside/$k.sp1")"
    s2="$(sha "out/m40/after/$k.sp1")"
    line="PROOF request=$k sha256=$p claim_sha256=$c public_values_sha256=$v"
    line="$line proof_same=$([ "$(sha "out/m40/after/$k.proof")" = "$p" ] && echo yes || echo no)"
    line="$line claim_same=$([ "$(sha "out/m40/after/$k.claim")" = "$c" ] && echo yes || echo no)"
    line="$line public_values_same=$([ -n "$v" ] && [ "$(m40_line card_sp1_prove after "$k" | m40_field public_values_sha256)" = "$v" ] && echo yes || echo no)"
    line="$line sp1_beside_sha256=$s1 sp1_after_sha256=$s2 sp1_same=$([ "$s1" = "$s2" ] && echo yes || echo no)"
    echo "$line" | tee -a "$RES/m40-proofs.txt"
    case "$line" in
      *" proof_same=yes claim_same=yes public_values_same=yes "*) ;;
      *) stop "request $k: the two orders did not give the same tensor proof, claim and SP1 public values" ;;
    esac
  done
  pack
  for order in $M40_ORDERS; do
    taskset -c "$LIST" "$TENSOR" card-sp1-verify out/gpt2-int.bin "out/m40/$order/0.claim" "out/m40/$order/0.proof" \
      "out/m40/$order/0.sp1" > "$RES/m40-verify-$order.txt" 2>&1 || { tail -5 "$RES/m40-verify-$order.txt"; stop "request 0's SP1 proof of the session $order was not verified"; }
    grep -q '^RESULT card_sp1_verify .* verdict=VERIFIED public_values_equal_claim_C_description=yes$' "$RES/m40-verify-$order.txt" ||
      stop "request 0's SP1 proof of the session $order: not VERIFIED with its public values"
    grep '^RESULT card_sp1_verify ' "$RES/m40-verify-$order.txt" | cut -c1-400
  done
  python3 -I scripts/m40-peaks.py "$SAMPLES" "$RES/m40-sessions.txt" "$RES/m40-session-beside.txt" "$RES/m40-session-after.txt" \
    > "$RES/m40-peaks.txt" 2>&1 || { cat "$RES/m40-peaks.txt"; stop "the samples of the two sessions could not be read"; }
  cat "$RES/m40-peaks.txt"
  pack
  echo "M40 SESSIONS DONE"
}
