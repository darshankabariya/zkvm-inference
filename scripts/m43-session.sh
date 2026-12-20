# Sourced by scripts/m43-gpu.sh, milestone M43's run on a rented card, and by tests/m20/test_m43.py, which rehearses
# these functions on the laptop with stand-ins for the command `tensor` and for the addresses of the files. Each
# function prints its lines; where what it checks does not hold, it prints the reason as its last line and returns 1
# (m43_session 2 where the session itself failed), and the caller stops. Llama 3.1 8B is Meta's model, released under
# Meta's Llama 3.1 Community License Agreement; whoever runs scripts/m30-setup.sh is bound by it. No security claim:
# equal bytes mean that the card gave the same proofs of these requests, and nothing about others.

# m43_fetch DIR SUMS SIZES PARTS: a model's two files, its integer weights file and the tree of its R saved beside it,
# into DIR from the addresses of DIR/urls.txt (a line a file, `NAME ADDRESS`; the operator writes it on the machine: it
# is never in the bundle, and no address is printed), both at once and without a token, each in PARTS byte ranges at
# once (one stream where the ranges do not come back whole: m43_get); each held to its SHA-256 in SUMS (a line a file,
# `SHA256  NAME`: the bundle's weights-8b.sha256 or weights-gpt2.sha256) before it takes its name, its size in SIZES
# (`BYTES NAME`, the bundle's weights-8b.bytes or weights-gpt2.bytes). Ends with DIR/FETCHED, or with DIR/NOT_FETCHED
# and the line `FETCH not_fetched why="..."`.
m43_fetch() {
  local dir="$1" sums="$2" sizes="$3" parts="$4" name url want got code k n t0 bytes
  local -a pids=() names=()
  rm -f "$dir/FETCHED" "$dir/NOT_FETCHED"
  t0="$(date +%s)"
  n="$(awk 'NF == 2' "$sums" | wc -l | tr -d ' ')"
  if [ ! -s "$dir/urls.txt" ] || [ "$(awk 'NF == 2' "$dir/urls.txt" | wc -l | tr -d ' ')" != "$n" ]; then
    m43_not_fetched "$dir" "urls.txt does not give an address for each of the $n files of $(basename "$sums")"
    return 1
  fi
  echo "FETCH from_unix=$t0 files=$n parts=$parts"
  while read -r name url; do
    [ -n "$name" ] || continue
    bytes="$(awk -v f="$name" '$2 == f { print $1 }' "$sizes")"
    if ! awk -v f="$name" '$2 == f { found = 1 } END { exit !found }' "$sums" || [ -z "$bytes" ]; then
      m43_not_fetched "$dir" "$name is not a file of $(basename "$sums") and $(basename "$sizes")"
      m43_end ${pids[@]+"${pids[@]}"}
      return 1
    fi
    m43_get "$url" "$dir/$name.part" "$bytes" "$parts" > /dev/null 2>&1 &
    pids+=("$!")
    names+=("$name")
  done < "$dir/urls.txt"
  for k in "${!pids[@]}"; do
    code=0
    wait "${pids[$k]}" || code=$?
    if [ "$code" != 0 ]; then
      m43_not_fetched "$dir" "${names[$k]} was not downloaded (exit code $code)"
      m43_end "${pids[@]}"
      return 1
    fi
  done
  for name in "${names[@]}"; do
    want="$(awk -v f="$name" '$2 == f { print $1 }' "$sums")"
    got="$(sha256sum "$dir/$name.part" | cut -d' ' -f1)"
    if [ "$got" != "$want" ]; then
      m43_not_fetched "$dir" "$name has another SHA-256 than $(basename "$sums") gives"
      return 1
    fi
    mv -f "$dir/$name.part" "$dir/$name"
    echo "FETCH file=$name bytes=$(wc -c < "$dir/$name" | tr -d ' ') sha256=$got same=yes"
  done
  echo "FETCH to_unix=$(date +%s) seconds=$(($(date +%s) - t0))"
  touch "$dir/FETCHED"
}
m43_not_fetched() { echo "FETCH not_fetched why=\"$2\" unix=$(date +%s)"; touch "$1/NOT_FETCHED"; }
# m43_get ADDRESS FILE BYTES PARTS: the file in PARTS byte ranges at once, each held to its range's size and joined;
# where a range does not come back whole (a server that sends the whole file, say), the file again in one stream.
m43_get() {
  local url="$1" out="$2" bytes="$3" n="$4" i ok=1
  local -a pids=()
  if [ "$n" -gt 1 ]; then
    for i in $(seq 0 $((n - 1))); do
      curl -fsSL --retry 5 --retry-delay 10 -r "$((i * bytes / n))-$(((i + 1) * bytes / n - 1))" -o "$out.$i" "$url" &
      pids+=("$!")
    done
    for i in "${pids[@]}"; do wait "$i" || ok=0; done
    for i in $(seq 0 $((n - 1))); do
      [ "$ok" = 1 ] && [ -f "$out.$i" ] && [ "$(wc -c < "$out.$i" | tr -d ' ')" = $(((i + 1) * bytes / n - i * bytes / n)) ] || ok=0
    done
    if [ "$ok" = 1 ]; then
      for i in $(seq 0 $((n - 1))); do cat "$out.$i"; done > "$out"
      rm -f "$out".[0-9]*
      return 0
    fi
    rm -f "$out".[0-9]*
  fi
  curl -fsSL --retry 5 --retry-delay 10 -o "$out" "$url"
}
m43_end() { local p; for p in "$@"; do kill "$p" 2> /dev/null || true; done; }

# m43_census TENSOR SETTING RES PLAN D8_SHA: Llama 3.1 8B's census (`tensor model-memory-form`, from its description
# alone) at 512 + 512 tokens and a piece of 2^28, the card's trees and witness, at the setting, with SP1's server beside
# the next request's tensor proof (CARD_SP1=overlap): the engine's bytes beside SP1's server (its line form_order), SP1's
# server's highest sample and the tensor process's own beyond the engine's peak, as PLAN gives them (the bundle's
# plan.txt: the line RUN8B of model/m43_plan.py), must sum to at most the line PLAN gives. Run by $M43_WRAP (taskset on a
# rented card); the description is $DESCRIPTION's, which D8_SHA must be the SHA-256 of.
m43_census() {
  local tensor="$1" setting="$2" res="$3" plan="$4" d8="$5" f b sp1 own line need
  f="$res/m43-census-$setting.txt"
  sp1="$(m43_word "$plan" RUN8B sp1_server_bytes)"
  own="$(m43_word "$plan" RUN8B own_bytes)"
  line="$(m43_word "$plan" RUN8B line_bytes)"
  if [ -z "$sp1" ] || [ -z "$own" ] || [ -z "$line" ]; then
    echo "$(basename "$plan") has no line RUN8B with SP1's server's bytes, the process's own and the line"
    return 1
  fi
  if ! CARD_TREES=card CARD_WITNESS=card CARD_SP1=overlap ${M43_WRAP:-} "$tensor" model-memory-form 1024 512 28 "$setting" > "$f" 2>&1; then
    tail -5 "$f"
    echo "the census at the setting $setting failed"
    return 1
  fi
  if ! grep -q "^RESULT form_census .* setting=$setting .* description_sha256=$d8" "$f"; then
    echo "the census at the setting $setting is not of Llama 3.1 8B's description"
    return 1
  fi
  b="$(sed -n "s/^RESULT form_order .* setting=$setting sp1=overlap engine_tensor_phase_bytes=[0-9]* engine_beside_sp1_bytes=\([0-9]*\) .*/\1/p" "$f")"
  if [ -z "$b" ]; then
    echo "the census at the setting $setting gave no bytes beside SP1's server"
    return 1
  fi
  need=$((b + sp1 + own))
  echo "CENSUS tokens=1024 reply=512 piece=28 setting=$setting engine_beside_sp1_bytes=$b sp1_server_bytes=$sp1 own_bytes=$own need_bytes=$need line_bytes=$line fits=$([ "$need" -le "$line" ] && echo yes || echo no)"
  if [ "$need" -gt "$line" ]; then
    echo "the setting $setting is above the line with SP1's server beside"
    return 1
  fi
}
m43_word() { { grep "^$2 " "$1" || true; } | head -1 | tr ' ' '\n' | sed -n "s/^$3=//p"; }  # file, line's first word, field

# m43_session TENSOR WEIGHTS SETTING OUT RES REFERENCE R REQUEST...: milestone M43's session (`tensor card-session`):
# the requests at a piece of 2^28 with the card's trees and witness, at the setting, in the order $M43_ORDER: overlap
# (if not given), each request's SP1 proof made beside the next request's tensor proof, or after, every SP1 proof after
# the tensor proofs; run by $M43_WRAP (taskset on a rented card) under $M43_TIME -v (GNU time) on the backend
# $M43_BACKEND (cuda if not given); its lines in RES/m43-$M43_NAME.txt (session if not given). Each request's tensor
# proof and claim are held to REFERENCE's (a line a request, `REFERENCE request=K proof_sha256=... claim_sha256=...`) as
# soon as the session prints their lines, every $M43_POLL seconds (5 if not given): one that differs ends the session at
# once. Then its lines: the set-up with R from the saved tree and equal to R; the requests in order; R's copy made by
# the first request and given to every later one (A); under overlap, each request's SP1 proof beside the next request's
# tensor proof on the session's clock (B); each SP1 proof's public values the claim; the witness the card's, at the
# setting; the end; the files' SHA-256s; and the session's highest resident memory (GNU time's). Returns 2 where the
# session itself failed and no proof differed (the caller may run another order), 1 for every other stop.
m43_session() {
  local tensor="$1" weights="$2" setting="$3" out="$4" res="$5" ref="$6" r8="$7"
  shift 7
  local order="${M43_ORDER:-overlap}" name="${M43_NAME:-session}"
  local f="$res/m43-$name.txt" n="$#" backend="${M43_BACKEND:-cuda}" pid code=0 seen=0 why="" alive k a b c d s rss sp1
  case "$order" in
    overlap) sp1="beside the next request" ;;
    after) sp1="after the tensor proofs" ;;
    *) echo "the order $order is neither overlap nor after"; return 1 ;;
  esac
  if [ "$(grep -c '^REFERENCE request=' "$ref" || true)" != "$n" ]; then
    echo "$(basename "$ref") does not hold a line for each of the $n requests"
    return 1
  fi
  mkdir -p "$out"
  echo "RUN name=$name from_unix=$(date +%s)" >> "$res/m43-runs.txt"
  CARD_TREES=card CARD_WITNESS=card CARD_MEMORY="$setting" CARD_SP1="$order" CUDA_VISIBLE_DEVICES=0 \
    ${M43_WRAP:-} "${M43_TIME:-/usr/bin/time}" -v "$tensor" card-session "$weights" 28 "$out" "$backend" "$@" > "$f" 2>&1 &
  pid=$!
  while :; do
    alive=yes
    kill -0 "$pid" 2> /dev/null || alive=no
    # A complete line card_claim ends with the claim's SHA-256, and its request's line card_prove came before it.
    while [ "$seen" -lt "$(grep -cE '^RESULT card_claim .* claim_sha256=[0-9a-f]{64}$' "$f" || true)" ]; do
      why="$(m43_same "$f" "$ref" "$seen")" || break 2
      echo "$why"
      why=""
      seen=$((seen + 1))
    done
    [ "$alive" = yes ] || break
    sleep "${M43_POLL:-5}"
  done
  if [ -n "$why" ]; then
    m43_kill_tree "$pid"
    wait "$pid" 2> /dev/null || true
    echo "RUN name=$name to_unix=$(date +%s) exit=ended" >> "$res/m43-runs.txt"
    echo "$why; the session was ended"
    return 1
  fi
  wait "$pid" || code=$?
  echo "RUN name=$name to_unix=$(date +%s) exit=$code" >> "$res/m43-runs.txt"
  grep -E '^RESULT card_(session|session_setup|session_request|r_copy) ' "$f" | cut -c1-400 || true
  if [ "$code" != 0 ]; then
    tail -20 "$f"
    echo "the session failed (exit code $code)"
    return 2
  fi
  m43_has "$f" 1 "^RESULT card_session_setup backend=$backend requests=$n piece=28 .* R_from=saved R=$r8 card_memory=$setting sp1=$order " ||
    { echo "the session did not start its $n requests with R from the saved tree and equal to the R given, at the setting $setting, SP1 $sp1"; return 1; }
  [ "$seen" = "$n" ] || { echo "the session made $seen of its $n requests' tensor proofs"; return 1; }
  [ "$(m43_fields "$f" card_session_request index)" = "$(seq 0 $((n - 1)) | paste -sd' ' -)" ] ||
    { echo "the session's requests are not 0 to $((n - 1)) in order"; return 1; }
  m43_has "$f" "$n" '^RESULT card_sp1_prove .* public_values_equal_claim_C_description=yes ' ||
    { echo "an SP1 proof of the session whose public values are not the claim"; return 1; }
  m43_has "$f" "$n" '^RESULT card_witness_by .*made_by=table refused=no' || { echo "a witness of the session is not the card's"; return 1; }
  m43_has "$f" "$n" "^RESULT card_memory .*setting=$setting " || { echo "the session did not hold the setting $setting"; return 1; }
  m43_has "$f" "$n" "^RESULT card_claim .* R=$r8 " || { echo "a claim of the session is not to the R given"; return 1; }
  # A: R's copy made once, by the first request, and given to every later one.
  if [ "$(m43_fields "$f" card_r_copy copy)" != "$(m43_list made given "$n")" ] ||
     [ "$(m43_fields "$f" card_r_copy copies_made)" != "$(m43_list 1 0 "$n")" ]; then
    echo "R's copy was not made once, by the first request, and given to the others: copy $(m43_fields "$f" card_r_copy copy)"
    return 1
  fi
  # B: request k's SP1 proof beside request k + 1's tensor proof, by the session's own times.
  for k in $(seq 0 $((n - 2))); do
    [ "$order" = overlap ] || break
    a="$(m43_at "$f" "$k" sp1_from_unix)"
    b="$(m43_at "$f" "$k" sp1_to_unix)"
    c="$(m43_at "$f" $((k + 1)) tensor_from_unix)"
    d="$(m43_at "$f" $((k + 1)) tensor_to_unix)"
    s="$(awk -v a="$a" -v b="$b" -v c="$c" -v d="$d" 'BEGIN { x = (b < d ? b : d) - (a > c ? a : c); printf "%.3f", x }')"
    echo "OVERLAP request=$k sp1_from_unix=$a sp1_to_unix=$b next_tensor_from_unix=$c next_tensor_to_unix=$d beside_s=$s"
    awk -v s="$s" 'BEGIN { exit !(s > 0) }' || { echo "request $k's SP1 proof was not made beside request $((k + 1))'s tensor proof"; return 1; }
  done
  m43_has "$f" 1 "^RESULT card_session backend=$backend requests=$n .* sp1=$order$" || { echo "the session did not end"; return 1; }
  for k in $(seq 0 $((n - 1))); do
    echo "PROOF size=full run=$name request=$k sha256=$(m43_sha "$out/$k.proof") claim_sha256=$(m43_sha "$out/$k.claim") sp1_sha256=$(m43_sha "$out/$k.sp1")"
  done
  rss="$(sed -n 's/^[[:space:]]*Maximum resident set size (kbytes): \([0-9]*\)$/\1/p' "$f")"
  [ -n "$rss" ] || { echo "GNU time gave no highest resident memory of the session"; return 1; }
  echo "HOSTPEAK run=$name max_rss_kib=$rss"
}

# m43_card_free: the card without a process, waited for at most $M43_FREE_S seconds (60 if not given) after SP1's
# server and the command tensor are ended (a session that failed by itself may leave SP1's server holding the card's
# memory).
m43_card_free() {
  local waited=0 most="${M43_FREE_S:-60}"
  pkill -x sp1-gpu-server 2> /dev/null || true
  pkill -x tensor 2> /dev/null || true
  until [ "$({ nvidia-smi --query-compute-apps=pid --format=csv,noheader 2> /dev/null || true; } | grep -cE '^[[:space:]]*[0-9]+' || true)" = 0 ]; do
    [ "$waited" -lt "$most" ] || { echo "the card still holds a process after $most s"; return 1; }
    sleep 2
    waited=$((waited + 2))
  done
  echo "CARD free waited_s=$waited"
}

# m43_same FILE REFERENCE K: request K's tensor proof and claim, from the session's lines card_prove and card_claim
# (the K-th of each, counted from 0), against the reference's (milestone M42's run made both references: Llama 3.1 8B's
# by its session, GPT-2 124M's by its sessions of scripts/m40-session.sh).
m43_same() {
  local f="$1" ref="$2" k="$3" p c wp wc
  p="$(grep '^RESULT card_prove ' "$f" | sed -n "$((k + 1))p" | tr ' ' '\n' | sed -n 's/^proof_sha256=//p')"
  c="$(grep -E '^RESULT card_claim .* claim_sha256=[0-9a-f]{64}$' "$f" | sed -n "$((k + 1))p" | tr ' ' '\n' | sed -n 's/^claim_sha256=//p')"
  wp="$(m43_word "$ref" "REFERENCE request=$k" proof_sha256)"
  wc="$(m43_word "$ref" "REFERENCE request=$k" claim_sha256)"
  if [ -z "$p" ] || [ "$p" != "$wp" ]; then
    echo "request $k's tensor proof is not milestone M42's (its SHA-256 ${p:-not printed}, M42's $wp)"
    return 1
  fi
  if [ "$c" != "$wc" ]; then
    echo "request $k's claim is not milestone M42's (its SHA-256 ${c:-not printed}, M42's $wc)"
    return 1
  fi
  echo "SAME request=$k proof_sha256=$p claim_sha256=$c reference=M42"
}
m43_has() { [ "$(grep -cE "$3" "$1" || true)" = "$2" ]; }  # file, count, pattern: exactly that many lines
m43_fields() { { grep "^RESULT $2 " "$1" || true; } | tr ' ' '\n' | sed -n "s/^$3=//p" | paste -sd' ' -; }  # file, line, field
m43_at() { { grep "^RESULT card_session_request index=$2 " "$1" || true; } | tr ' ' '\n' | sed -n "s/^$3=//p"; }  # file, index, field
m43_list() { { echo "$1"; [ "$3" -lt 2 ] || for _ in $(seq 2 "$3"); do echo "$2"; done; } | paste -sd' ' -; }  # first, rest, n
m43_sha() { if [ -f "$1" ]; then sha256sum "$1" | cut -d' ' -f1; else echo none; fi; }
m43_kill_tree() { local c; for c in $(pgrep -P "$1" 2> /dev/null); do m43_kill_tree "$c"; done; kill "$1" 2> /dev/null || true; }
