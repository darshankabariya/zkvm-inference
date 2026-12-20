#!/usr/bin/env bash
# Milestone M43 on a rented card: GPT-2 124M's and Llama 3.1 8B's sessions of five requests of 512 + 512 tokens on one
# H200, with R's copy made once a session (A) and each request's SP1 proof made beside the next request's tensor proof
# (B, CARD_SP1=overlap), every tensor proof and claim held to those milestone M42's run made of the same requests.
# GPT-2 124M's session holds every block; Llama 3.1 8B's the most blocks under the line with SP1's server beside
# (model/m43_plan.py, its line RUN8B), and where that session fails by itself, no proof differing (the card's memory,
# say), Llama 3.1 8B's session with A alone follows: every block held, SP1 after the tensor proofs. Llama 3.1 8B is
# Meta's model, released under Meta's Llama 3.1 Community License Agreement; whoever runs scripts/m30-setup.sh is bound
# by it. No token goes to the machine. Runs on the machine, in the folder m43-bundle that scripts/m43-bundle.sh packed:
#
#   bash m43-gpu.sh [--cpus N] [--wait MINUTES] [--foreground]
#
# Without --foreground it goes to the background; its log is m43-gpu.log, whose last line is `M43 GPU DONE` or `M43 GPU
# STOPPED: ...`. After each step it writes m43-results.tar. The machine never stops itself.
#
# The two models' integer weights files and the trees of their R that `tensor model-root` saved beside them on the
# laptop (Llama 3.1 8B's: milestone M31's, research/runs/M31-llama3-8b.md, which scripts/m30-setup.sh made from Meta's
# repository; GPT-2 124M's: those of M42's sessions of it) are not in the bundle: the machine downloads them while it
# builds, GPT-2 124M's first, from the addresses the operator writes into weights-gpt2/urls.txt and weights-8b/urls.txt
# (never in the bundle, never printed), each held to its SHA-256 in the bundle's weights-gpt2.sha256 and
# weights-8b.sha256 (scripts/m43-session.sh, m43_fetch).
#
# The steps, in order; each stops the script if it fails:
#   1. the bundle's SHA-256s; the card (scripts/m5-gpu-setup.sh --decide), NVIDIA's compiler and cuBLAS; the disk's
#      free space; the CPUs; then the samples, one a second until the end, of the card (results/m43-samples.csv, as
#      milestone M38's run takes them) and of the machine (results/m43-host.csv, as milestone M42's), on the CPU the
#      runs do not take;
#   2. Rust, protoc and SP1's GPU server, at the versions and SHA-256s of scripts/m5-gpu-setup.sh; the four files
#      downloaded beside this step and the next ones, each in 8 byte ranges at once, on the CPU the runs do not take;
#   3. the command `tensor` built for this card; its line of `tensor model-program` must be the bundle's (the program
#      milestone M37 recorded); `tensor card-trees`: SP1's own constants on the card against SP1's own permutation, and
#      a tree of 2^24 leaves against the CPU's;
#   4. Llama 3.1 8B's census at 512 + 512 tokens, at the setting of the bundle's plan.txt, with SP1's server beside the
#      next request's tensor proof: under the line, or a stop (m43_census);
#   5. GPT-2 124M's two files, waited for (--wait minutes, 30 if not given); its session (m43_session): milestone M35's
#      five requests of 512 + 512 tokens (the bundle's requests-gpt2/), every block held, CARD_SP1=overlap; each tensor
#      proof and claim held to those of M42's sessions of GPT-2 124M (the bundle's reference-gpt2.txt) as soon as it is
#      made, one that differs ending the session at once; R's copy made by the first request and given to the others;
#      each SP1 proof beside the next request's tensor proof on the clock; then request 0's SP1 proof verified again.
#      Its engine, 26,368 MB at its highest in M42's session of it, and SP1's server beside are far under the card's
#      memory: no census;
#   6. Llama 3.1 8B's two files, waited for (--wait minutes);
#   7. Llama 3.1 8B's session, as step 5's, of milestone M42's five requests (tests/requests/llama3-8b-512x512.txt and
#      its four windows, -w128 to -w512) at the setting, held to M42's (the bundle's reference.txt). Where it fails by
#      itself and no proof differed: the card freed (m43_card_free), then its session with A alone, every block held,
#      CARD_SP1=after, held to M42's the same way (M42 ran that order and setting on an H200: no census); then request 0's
#      SP1 proof of the session that ended verified again (`tensor card-sp1-verify`).
# The sessions are bound to the CPUs of the runs, under GNU time. The replies of the requests were made on the laptop
# (`tensor model-request`): no reply is made here. The switches: CARD_TREES, CARD_WITNESS, CARD_MEMORY, CARD_SP1 and
# DESCRIPTION (crates/tensor-host/src/card.rs). Nothing of the rental is printed (D-014). No security claim: equal bytes
# mean that the card gave the same proofs of these requests with A and B as without them, VERIFIED that SP1's verifier
# accepted the proof for the program and that its public values are the claim; nothing about other requests.
set -euo pipefail
BUNDLE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$BUNDLE"
CPUS=15 WAIT=30 FOREGROUND=0
NEED_GIB=100   # the build, the four files (10.3 GB, twice while their parts are joined) and the proofs, with room
PARTS=8        # the byte ranges of each file downloaded at once
# Milestone M31's Llama 3.1 8B (research/runs/M31-llama3-8b.md, its line RESULT model_root): the weights file's
# SHA-256, its R, and the SHA-256 of descriptions/llama-3.1-8b.txt.
W8_SHA=b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358
R8=b0ea893c58b3b73517b10d185cb02849cf8995072d5b0a70061dcd618c34a73a
D8_SHA=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
# GPT-2 124M (research/runs/M37-general.md): the weights file's SHA-256, its R, and the SHA-256 of
# descriptions/gpt2-124m.txt.
W2_SHA=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
R2=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777
D2_SHA=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
ARGS=("$@")
OK=1
while [ "$#" -gt 0 ]; do
  case "$1" in
    --cpus) CPUS="${2:-}"; [ "$#" -lt 2 ] || shift ;;
    --wait) WAIT="${2:-}"; [ "$#" -lt 2 ] || shift ;;
    --foreground) FOREGROUND=1 ;;
    *) OK=0 ;;
  esac
  shift
done
[ "$OK" = 1 ] || { echo "usage: bash m43-gpu.sh [--cpus N] [--wait MINUTES] [--foreground]" >&2; exit 2; }
case "$CPUS" in *[!0-9]*|""|0) echo "--cpus takes a whole number from 1" >&2; exit 2 ;; esac
case "$WAIT" in *[!0-9]*|"") echo "--wait takes a whole number of minutes" >&2; exit 2 ;; esac
if [ "$FOREGROUND" = 0 ]; then
  nohup bash "$BUNDLE/m43-gpu.sh" ${ARGS[@]+"${ARGS[@]}"} --foreground > "$BUNDLE/m43-gpu.log" 2>&1 < /dev/null &
  echo "started in the background; its log: $BUNDLE/m43-gpu.log"
  exit 0
fi

RES="$BUNDLE/results"; REPO="$BUNDLE/zkvm-inference"
TIME=/usr/bin/time PROC=/proc
mkdir -p "$RES"
now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
unix() { date +%s.%N | cut -c1-14; }
sha() { sha256sum "$1" | cut -d' ' -f1; }
pack() {
  cp -f "$BUNDLE/m43-gpu.log" "$RES/" 2> /dev/null || true
  tar --sort=name --owner=0 --group=0 --numeric-owner -cf "$BUNDLE/m43-results.tar.part" -C "$BUNDLE" results
  mv -f "$BUNDLE/m43-results.tar.part" "$BUNDLE/m43-results.tar"
}
ENDED=0
SAMPLERS="" FETCHER=""
kill_tree() { local c; for c in $(pgrep -P "$1" 2> /dev/null); do kill_tree "$c"; done; kill "$1" 2> /dev/null || true; }
quit() {  # the samplers and the downloads, if they still run
  [ -z "$SAMPLERS" ] || kill $SAMPLERS 2> /dev/null || true
  SAMPLERS=""
  [ -z "$FETCHER" ] || kill_tree "$FETCHER"
  FETCHER=""
}
stop() { ENDED=1; echo "M43 GPU STOPPED: $* ($(now))"; quit; pack || true; exit 1; }
ended() {
  local code=$?
  quit
  [ "$ENDED" = 0 ] || return 0
  ENDED=1
  pack || true
  echo "M43 GPU STOPPED: a command failed (exit code $code) in the step last named above ($(now))"
}
trap ended EXIT

echo "== $(now) 1. the bundle, the card, cuBLAS, the disk, the CPUs, the samples"
sha256sum -c SHA256SUMS > "$RES/m43-bundle-sums.txt" 2>&1 || stop "a file of the bundle has another SHA-256"
cp code.txt programs.txt plan.txt reference.txt reference-gpt2.txt "$RES/"
cat code.txt
[ -d "$REPO" ] || tar -xf repo.tar
nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader > "$RES/query.txt"
nvidia-smi > "$BUNDLE/smi-box.txt"
(cd "$REPO" && bash scripts/m5-gpu-setup.sh --decide "$RES/query.txt" "$BUNDLE/smi-box.txt") | tee "$RES/decide.txt" || stop "this card is refused"
[ "$(wc -l < "$RES/query.txt")" -eq 1 ] || stop "more than one card"
CAP="$(nvidia-smi --query-gpu=compute_cap --format=csv,noheader | tr -d ' .')"
case "$CAP" in 89|90) ;; *) stop "compute capability '$CAP'" ;; esac
export PATH="$HOME/.cargo/bin:$HOME/.sp1/bin:$PATH:/usr/local/cuda/bin"
command -v nvcc > /dev/null || stop "no nvcc"
nvcc --version | tail -2 | tee "$RES/nvcc.txt"
# The card's int8 products are cuBLAS's (crates/tensor-card/build.rs links it from CUDA_HOME, /usr/local/cuda).
ls /usr/local/cuda/lib64/libcublas.so* /usr/local/cuda/include/cublas_v2.h > "$RES/cublas.txt" 2>&1 || stop "no cuBLAS in /usr/local/cuda"
FREE="$(df -BG --output=avail "$BUNDLE" | tail -1 | tr -dc '0-9')"
echo "DISK free_GiB=$FREE needed_GiB=$NEED_GIB" | tee "$RES/disk.txt"
[ "$FREE" -ge "$NEED_GIB" ] || stop "$FREE GiB free on the disk, $NEED_GIB needed"
ALLOWED="$(taskset -cp $$ | sed 's/.*: *//' | tr ',' '\n' | awk -F- 'NF == 2 { for (i = $1; i <= $2; i++) print i; next } { print $1 }')"
LIST="$(echo "$ALLOWED" | head -n "$CPUS" | paste -sd, -)"
REST="$(echo "$ALLOWED" | tail -n +"$((CPUS + 1))" | paste -sd, -)"
[ "$(echo "$LIST" | tr ',' '\n' | wc -l)" -eq "$CPUS" ] || stop "$CPUS CPUs asked for, fewer allowed"
echo "CPUS n=$CPUS list=$LIST rest=${REST:-none} nproc=$(nproc) model=\"$(sed -n 's/^model name[[:space:]]*:[[:space:]]*//p' "$PROC/cpuinfo" | head -1)\" memory_kib=$(awk '/^MemTotal:/ { print $2 }' "$PROC/meminfo")" | tee "$RES/cpus.txt"
# The card's samples, as scripts/m38-gpu.sh takes them: one a second on the whole second, a line `UNIX,USE_%,MEMORY_MIB,`
# then `PID,PROCESS,MIB` for each process on the card, separated by `;`.
card_sampler() {
  local next t g a
  next="$(date +%s)"
  while :; do
    next=$((next + 1))
    t="$(unix)"
    g="$(nvidia-smi --query-gpu=utilization.gpu,memory.used --format=csv,noheader,nounits 2> /dev/null | tr -d ' ')"
    a="$(nvidia-smi --query-compute-apps=pid,process_name,used_memory --format=csv,noheader,nounits 2> /dev/null | tr -d ' ' | paste -sd';' -)"
    echo "$t,$g,$a"
    sleep "$(awk -v n="$next" -v t="$(date +%s.%N)" 'BEGIN { d = n - t; print (d > 0 ? d : 0) }')"
  done
}
# The machine's samples, one a second: `UNIX,BUSY,ALL,USED_MIB,TENSOR_RSS_MIB,SP1_RSS_MIB`: the CPUs' busy time and
# whole time since boot (/proc/stat, in ticks: the use between two samples is the ratio of their differences), the
# memory in use (MemTotal less MemAvailable), and the resident memory of every process named tensor and of every one
# named sp1-gpu-server.
host_sampler() {
  local next t c m r s
  next="$(date +%s)"
  while :; do
    next=$((next + 1))
    t="$(unix)"
    c="$(awk '$1 == "cpu" { b = $2 + $3 + $4 + $7 + $8 + $9; print b "," b + $5 + $6; exit }' "$PROC/stat")"
    m="$(awk '/^MemTotal:/ { a = $2 } /^MemAvailable:/ { v = $2 } END { printf "%d", (a - v) / 1024 }' "$PROC/meminfo")"
    r="$(ps -C tensor -o rss= 2> /dev/null | awk '{ s += $1 } END { printf "%d", s / 1024 }')"
    s="$(ps -C sp1-gpu-server -o rss= 2> /dev/null | awk '{ s += $1 } END { printf "%d", s / 1024 }')"
    echo "$t,$c,$m,$r,$s"
    sleep "$(awk -v n="$next" -v t="$(date +%s.%N)" 'BEGIN { d = n - t; print (d > 0 ? d : 0) }')"
  done
}
echo "# UNIX,USE_%,MEMORY_MIB,PID,PROCESS,MIB;... (one a second; the machine's clock, seconds since 1970, UTC)" > "$RES/m43-samples.csv"
echo "# UNIX,BUSY,ALL,USED_MIB,TENSOR_RSS_MIB,SP1_RSS_MIB (one a second; BUSY and ALL in ticks since boot)" > "$RES/m43-host.csv"
card_sampler >> "$RES/m43-samples.csv" 2> /dev/null &
SAMPLERS="$!"
host_sampler >> "$RES/m43-host.csv" 2> /dev/null &
SAMPLERS="$SAMPLERS $!"
for p in $SAMPLERS; do [ -z "$REST" ] || taskset -acp "$REST" "$p" > /dev/null 2>&1 || true; done
pack

echo "== $(now) 2. Rust, protoc, SP1's GPU server; the two models' files downloaded beside"
# The versions and the SHA-256s are those of scripts/m5-gpu-setup.sh, read from it.
eval "$(grep -E '^(RUST_VERSION|RUSTUP_VERSION|RUSTUP_SHA256|SERVER_RELEASE|SERVER_URL|SERVER_SHA256|CUDART_URL|CUDART_SHA256)=' "$REPO/scripts/m5-gpu-setup.sh")"
get() {  # url, sha256, destination
  curl -fsSL --retry 3 -o "$3" "$1"
  [ "$(sha "$3")" = "$2" ] || stop "another SHA-256 than recorded: $1"
}
export DEBIAN_FRONTEND=noninteractive
{ apt-get update -q && apt-get install -y -q --no-install-recommends build-essential ca-certificates curl procps python3 time unzip; } \
  > "$RES/apt.txt" 2>&1 || stop "apt-get failed"
source "$REPO/scripts/m43-session.sh"
mkdir -p "$BUNDLE/weights-gpt2" "$BUNDLE/weights-8b"
# The downloads, GPT-2 124M's first, on the CPU the runs do not take; a folder whose download ends without its last line
# says NOT_FETCHED.
( [ -z "$REST" ] || taskset -cp "$REST" "$BASHPID" > /dev/null 2>&1 || true
  trap 'for d in weights-gpt2 weights-8b; do
          [ -f "$BUNDLE/$d/FETCHED" ] || [ -f "$BUNDLE/$d/NOT_FETCHED" ] ||
            { echo "FETCH not_fetched why=\"$d: it ended before its last step\" unix=$(date +%s)"; touch "$BUNDLE/$d/NOT_FETCHED"; }
        done' EXIT
  m43_fetch "$BUNDLE/weights-gpt2" "$BUNDLE/weights-gpt2.sha256" "$BUNDLE/weights-gpt2.bytes" "$PARTS" || true
  m43_fetch "$BUNDLE/weights-8b" "$BUNDLE/weights-8b.sha256" "$BUNDLE/weights-8b.bytes" "$PARTS" ) >> "$RES/m43-fetch.txt" 2>&1 &
FETCHER="$!"
if ! command -v rustup > /dev/null; then
  get "https://static.rust-lang.org/rustup/archive/$RUSTUP_VERSION/x86_64-unknown-linux-gnu/rustup-init" "$RUSTUP_SHA256" "$BUNDLE/rustup-init"
  chmod +x "$BUNDLE/rustup-init"
  "$BUNDLE/rustup-init" -y --no-modify-path --profile minimal --default-toolchain "$RUST_VERSION" > "$RES/rustup.txt" 2>&1
fi
export RUSTUP_TOOLCHAIN="$RUST_VERSION"
rustc --version
(cd "$REPO" && bash scripts/install-protoc.sh)
export PROTOC="$REPO/.tools/protoc-29.4/bin/protoc"
mkdir -p "$HOME/.sp1/bin" "$BUNDLE/cudart"
if [ ! -x "$HOME/.sp1/bin/sp1-gpu-server" ]; then
  get "$SERVER_URL" "$SERVER_SHA256" "$BUNDLE/server.tar.gz"
  tar -xzf "$BUNDLE/server.tar.gz" -C "$HOME/.sp1/bin" sp1-gpu-server
  chmod +x "$HOME/.sp1/bin/sp1-gpu-server"
fi
if ! ldconfig -p | grep -q 'libcudart\.so\.12 '; then
  get "$CUDART_URL" "$CUDART_SHA256" "$BUNDLE/cudart.whl"
  unzip -q -o -j "$BUNDLE/cudart.whl" 'nvidia/cuda_runtime/lib/libcudart.so.12' -d "$BUNDLE/cudart"
  export LD_LIBRARY_PATH="$BUNDLE/cudart${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
fi
V="$(CUDA_VISIBLE_DEVICES=0 "$HOME/.sp1/bin/sp1-gpu-server" --version)"
echo "sp1-gpu-server $V"
[ "$V" = "$SERVER_RELEASE" ] || stop "SP1's GPU server is not release $SERVER_RELEASE"
export LD_LIBRARY_PATH="${LD_LIBRARY_PATH:+$LD_LIBRARY_PATH:}/usr/local/cuda/lib64"
pack

echo "== $(now) 3. the command tensor for this CPU and sm_$CAP, the program, SP1's permutation on the card"
cd "$REPO"
export CARD_ARCH="sm_$CAP"
for name in tensor-guest tensor-full-guest tensor-model-guest; do
  dir="crates/$name/target/elf-compilation/riscv64im-succinct-zkvm-elf/release"
  mkdir -p "$dir"
  cp "$BUNDLE/programs/$name" "$dir/$name"
done
SECONDS=0
(cd crates/tensor-host && SP1_SKIP_PROGRAM_BUILD=true RUSTFLAGS="-C target-cpu=native" \
  cargo build --release --locked --features card,cuda) > "$RES/cargo-build.txt" 2>&1 || { tail -40 "$RES/cargo-build.txt"; stop "crates/tensor-host did not build"; }
TENSOR="$REPO/crates/tensor-host/target/release/tensor"
echo "BUILD sm_$CAP tensor_sha256=$(sha "$TENSOR") rustflags=\"-C target-cpu=native\" wall_s=$SECONDS" | tee "$RES/build.txt"
"$TENSOR" model-program | tee "$RES/model-program.txt"
grep -qxF "$(grep '^RESULT model_program ' "$RES/model-program.txt" | sed -E 's/ setup_s=[0-9.]+//')" "$BUNDLE/programs.txt" ||
  stop "the whole request's program is not the bundle's"
taskset -c "$LIST" "$TENSOR" card-trees 24 24 > "$RES/card-trees.txt" 2>&1 || { tail -5 "$RES/card-trees.txt"; stop "SP1's permutation or a tree on the card is not the CPU's"; }
grep '^RESULT' "$RES/card-trees.txt"
pack

echo "== $(now) 4. Llama 3.1 8B's census at 512 + 512 tokens with SP1's server beside the next request"
export DESCRIPTION="$REPO/descriptions/llama-3.1-8b.txt"
[ "$(sha "$DESCRIPTION")" = "$D8_SHA" ] || stop "descriptions/llama-3.1-8b.txt is not the description M31 proved with"
SETTING="$(m43_word "$BUNDLE/plan.txt" RUN8B setting)"
case "$SETTING" in all|[1-9]|[1-9][0-9]) ;; *) stop "plan.txt names no setting" ;; esac
M43_WRAP="taskset -c $LIST" m43_census "$TENSOR" "$SETTING" "$RES" "$BUNDLE/plan.txt" "$D8_SHA" | tee -a "$RES/m43-census.txt" ||
  stop "$(tail -1 "$RES/m43-census.txt")"
pack

# fetched DIR MODEL: the folder's two files, waited for at most --wait minutes from now; WAITED, the seconds waited.
fetched() {
  local dir="$1" model="$2" waited=0
  until [ -f "$dir/FETCHED" ]; do
    [ ! -f "$dir/NOT_FETCHED" ] || stop "$model's files were not downloaded: $(grep '^FETCH not_fetched ' "$RES/m43-fetch.txt" | tail -1 | sed 's/^FETCH not_fetched //')"
    [ "$waited" -lt $((WAIT * 60)) ] || stop "$model's files were not there in $WAIT min"
    [ $((waited % 300)) != 0 ] || echo "WAIT model=\"$model\" waited_s=$waited ($(now))"
    sleep 15
    waited=$((waited + 15))
  done
  WAITED="$waited"
}
# run NAME SETTING ORDER WEIGHTS R REFERENCE REQUEST...: m43_session into out/m43/NAME, its lines in $RES/m43-NAME.txt and
# $RES/m43-proofs.txt, its files (the tensor proofs, 21 MB each in M42's session of Llama 3.1 8B, the claims, the SP1
# proofs) kept in $RES/m43-NAME/; returns m43_session's code.
run() {
  local name="$1" setting="$2" order="$3" weights="$4" r="$5" ref="$6" code=0
  shift 6
  mkdir -p "out/m43/$name" "$RES/m43-$name"
  M43_NAME="$name" M43_ORDER="$order" M43_WRAP="taskset -c $LIST" M43_TIME="$TIME" \
    m43_session "$TENSOR" "$weights" "$setting" "out/m43/$name" "$RES" "$ref" "$r" "$@" | tee -a "$RES/m43-proofs.txt" || code=$?
  cp -f "out/m43/$name"/*.proof "out/m43/$name"/*.claim "out/m43/$name"/*.sp1 "$RES/m43-$name/" 2> /dev/null || true
  pack
  return "$code"
}
# verify NAME WEIGHTS: request 0's SP1 proof of the session NAME verified again, with $DESCRIPTION's description.
verify() {
  local name="$1" weights="$2" f="$RES/m43-verify-$1.txt"
  taskset -c "$LIST" "$TENSOR" card-sp1-verify "$weights" "out/m43/$name/0.claim" "out/m43/$name/0.proof" "out/m43/$name/0.sp1" \
    > "$f" 2>&1 || { tail -5 "$f"; stop "request 0's SP1 proof of the session $name was not verified"; }
  grep -q '^RESULT card_sp1_verify .* verdict=VERIFIED public_values_equal_claim_C_description=yes$' "$f" ||
    stop "request 0's SP1 proof of the session $name: not VERIFIED with its public values"
  grep '^RESULT card_sp1_verify ' "$f" | cut -c1-400
  pack
}

echo "== $(now) 5. GPT-2 124M's session: five requests of 512 + 512 tokens, CARD_SP1=overlap, every block held"
W2=out/gpt2-int.bin
fetched "$BUNDLE/weights-gpt2" "GPT-2 124M"
mkdir -p out
mv -f "$BUNDLE/weights-gpt2/gpt2-int.bin" "$W2"
mv -f "$BUNDLE/weights-gpt2/gpt2-int.bin.r" "$W2.r"
echo "WEIGHTSGPT2 ok sha256=$W2_SHA r_file_sha256=$(sha "$W2.r") waited_s=$WAITED unix=$(unix)" | tee -a "$RES/m43-weights.txt"
export DESCRIPTION="$REPO/descriptions/gpt2-124m.txt"
[ "$(sha "$DESCRIPTION")" = "$D2_SHA" ] || stop "descriptions/gpt2-124m.txt is not GPT-2 124M's description"
GPT2_REQUESTS=("$BUNDLE"/requests-gpt2/request-0.txt "$BUNDLE"/requests-gpt2/request-1.txt "$BUNDLE"/requests-gpt2/request-2.txt
  "$BUNDLE"/requests-gpt2/request-3.txt "$BUNDLE"/requests-gpt2/request-4.txt)
for r in "${GPT2_REQUESTS[@]}"; do grep -qx "commitment $W2_SHA" "$r" || stop "$r is not a request to GPT-2 124M's weights"; done
run session-gpt2 all overlap "$W2" "$R2" "$BUNDLE/reference-gpt2.txt" "${GPT2_REQUESTS[@]}" || stop "$(tail -1 "$RES/m43-proofs.txt")"
verify session-gpt2 "$W2"

echo "== $(now) 6. Llama 3.1 8B's weights file and saved R, M31's"
W8=out/llama3-8b-int.bin
fetched "$BUNDLE/weights-8b" "Llama 3.1 8B"
FETCHER=""
grep '^FETCH ' "$RES/m43-fetch.txt"
mv -f "$BUNDLE/weights-8b/llama3-8b-int.bin" "$W8"
mv -f "$BUNDLE/weights-8b/llama3-8b-int.bin.r" "$W8.r"
echo "WEIGHTS8B ok sha256=$W8_SHA r_file_sha256=$(sha "$W8.r") waited_s=$WAITED unix=$(unix)" | tee -a "$RES/m43-weights.txt"
pack

REQUESTS=(tests/requests/llama3-8b-512x512.txt tests/requests/llama3-8b-512x512-w128.txt tests/requests/llama3-8b-512x512-w256.txt
  tests/requests/llama3-8b-512x512-w384.txt tests/requests/llama3-8b-512x512-w512.txt)
echo "== $(now) 7. Llama 3.1 8B's session: five requests of 512 + 512 tokens, CARD_SP1=overlap, the setting $SETTING"
export DESCRIPTION="$REPO/descriptions/llama-3.1-8b.txt"
for r in "${REQUESTS[@]}"; do grep -qx "commitment $W8_SHA" "$r" || stop "$r is not a request to M31's weights"; done
# The card as the census counted it: no process of GPT-2 124M's session left on it (SP1's server, say).
m43_card_free | tee -a "$RES/m43-card-free.txt" || stop "$(tail -1 "$RES/m43-card-free.txt")"
code=0
run session "$SETTING" overlap "$W8" "$R8" "$BUNDLE/reference.txt" "${REQUESTS[@]}" || code=$?
NAME8=session
if [ "$code" = 2 ]; then
  # The session failed by itself and no proof differed (the card's memory, say): A alone, every block held, SP1 after.
  echo "FALLBACK from=session why=\"$(tail -1 "$RES/m43-proofs.txt")\" ($(now))" | tee -a "$RES/m43-fallback.txt"
  m43_card_free | tee -a "$RES/m43-fallback.txt" || stop "$(tail -1 "$RES/m43-fallback.txt")"
  echo "== $(now) 7b. Llama 3.1 8B's session with A alone: CARD_SP1=after, every block held"
  NAME8=session-after
  run session-after all after "$W8" "$R8" "$BUNDLE/reference.txt" "${REQUESTS[@]}" || stop "$(tail -1 "$RES/m43-proofs.txt")"
elif [ "$code" != 0 ]; then
  stop "$(tail -1 "$RES/m43-proofs.txt")"
fi
verify "$NAME8" "$W8"
ENDED=1
echo "M43 GPU DONE ($(now))"
quit
pack
