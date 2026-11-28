#!/usr/bin/env bash
# Verifies on this machine every proof that scripts/m12-gpu-all.sh made on the rented GPU machine
# (milestone M12, part B), and shows that the verifier refuses changed copies of each. No GPU, no
# weights, no hints, no prover.
#
#   scripts/m12-verify.sh RESULTS --baseline FOLDER
#
# RESULTS is the folder in which the machine's archive, m12-results.tar, was unpacked: it holds
# results/proofs.txt, one line for each proof (the label of its run, the model, the request, the GPU
# server it was made with, the proof file, its size and SHA-256), and the proof files under work/.
# FOLDER is a checkout of the baseline commit, the last of main before milestone M12, in which the
# proofs of item 4, the control, are verified: they are proofs of the programs of milestones M9 and
# M10, which the verifiers of this checkout refuse for their program.
#
# Prerequisites: BUILDING.md, "Set up": Rust and Python 3. Not the SP1 toolchain and not protoc.
# Run time:      the builds of the verifiers, then seconds for each proof.
#
# For each line of proofs.txt, and every line must be gone through (the smallest proof, of a synthetic
# model, which only tries the prover on the machine, is held to its size and SHA-256 and not verified here):
#   1. the file has the size and the SHA-256 of its line;
#   2. a proof of one request of a program of M12: scripts/m5-gpu-verify.sh, which requires VERIFIED
#      against the commitment that the repository records and REFUSED for ten changed copies;
#   3. a proof of several requests (NxPxR, the tracked requests MODEL-PxR.txt and MODEL-PxR-p02.txt
#      and so on, in that order): VERIFIED with every request named in order, and REFUSED with the
#      first two exchanged (refused at a prompt token), with the last left out, with the first named
#      once more at the end, with the last reply token of the last request changed, with one bit of
#      the proof file changed, and by the other model's build of the verifier; the verifier must
#      print one line `accepted` for each request;
#   4. a proof of the control: scripts/m5-gpu-verify.sh of the baseline checkout, with its verifier,
#      and REFUSED for its program by the verifier of this checkout.
# A refusal shows that this change was refused, and nothing about changes that were not tried. No
# security claim. Anything that does not end as expected makes the script fail. The output is
# scrubbed of this machine's paths so that it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

BASELINE=69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
RESULTS="${1:-}"
[ "${2:-}" = "--baseline" ] && OLD="${3:-}" || OLD=""
if [ "$#" != 3 ] || [ ! -f "$RESULTS/results/proofs.txt" ] || [ ! -d "$OLD" ]; then
  echo "usage: scripts/m12-verify.sh RESULTS --baseline FOLDER   (see the top of this script)" >&2
  exit 2
fi
RESULTS="$(cd "$RESULTS" && pwd)"
OLD="$(cd "$OLD" && pwd)"
[ "$(git -C "$OLD" rev-parse HEAD)" = "$BASELINE" ] || { echo "MISMATCH: $OLD is not at the baseline commit $BASELINE" >&2; exit 1; }

OUT=out/m12/verify
mkdir -p "$OUT"
say() { printf '\n## %s\n' "$*" | scrub; }
run() { printf '$ %s\n' "$*" | scrub; bash -c "set -o pipefail; $*" 2>&1 | scrub; }
# The paths of the results and of the baseline checkout are of this machine too.
scrub2() { sed -e "s|$RESULTS|RESULTS|g" -e "s|$OLD|BASELINE|g" | scrub; }
CASES=0
refused() {  # expected word after REFUSED, then the command
  local want="$1" code=0
  shift
  printf '$ %s\n' "$*" | scrub2
  bash -c "$*" > "$OUT/case.txt" 2>&1 < /dev/null || code=$?
  tail -1 "$OUT/case.txt" | scrub2
  CASES=$((CASES + 1))
  if [ "$code" != 1 ] || ! tail -1 "$OUT/case.txt" | grep -q "^REFUSED $want"; then
    echo "MISMATCH: expected 'REFUSED $want' and exit code 1, got exit code $code"; exit 1
  fi
}

say "Machine, tools, commit; the builds of the two verifiers of this checkout"
case "$(uname -s)" in
  Darwin) run "sysctl -n machdep.cpu.brand_string" ;;
  *) run "nproc" ;;
esac
run "uname -srm"
run "rustc --version"
run "git rev-parse HEAD"
run "git -C $OLD rev-parse HEAD" | scrub2
for v in crates/verifier crates/verifier-gemma3; do
  run "env -u PROTOC cargo build --release --locked --manifest-path $v/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'"
done
run "grep -v '^#' crates/verifier/program.txt crates/verifier-gemma3/program.txt"

say "The proofs of the machine's list"
scrub2 < "$RESULTS/results/proofs.txt"
PROOFS=0
TRIED=0
while read -r label model request server path size sha; do
  [ -n "$label" ] || continue
  proof="$RESULTS/$path"
  say "$label: $model, $request, the $server GPU server"
  [ -f "$proof" ] || { echo "MISMATCH: $path is not in the results"; exit 1; }
  got="$(wc -c < "$proof" | tr -d ' ') $(sha256_of "$proof")"
  [ "$got" = "$size $sha" ] || { echo "MISMATCH: $path is $got, the machine wrote $size $sha"; exit 1; }
  echo "the proof file has the size and the SHA-256 of its line: $size bytes, $sha"
  if [ "$request" = smallest ]; then
    # The proof that tries SP1's CUDA prover on the machine: of a synthetic model, with a request that
    # the machine made. It was verified there; it is no result, and it is not verified here.
    echo "the smallest proof, of a synthetic model: verified on the machine, not here"
    TRIED=$((TRIED + 1))
    continue
  fi
  case "$model" in
    gpt2) verify=crates/verifier/target/release/intgpt2-verify; other=crates/verifier-gemma3/target/release/intgpt2-verify
          sem="--semantics intgpt2-v1"; flag="" ;;
    gemma3) verify=crates/verifier-gemma3/target/release/intgpt2-verify; other=crates/verifier/target/release/intgpt2-verify
            sem="--semantics intgemma3-v1"; flag="--model gemma3 " ;;
    *) echo "MISMATCH: a model that this script does not know: $model"; exit 1 ;;
  esac
  commitment="$(sed -n 's/^commitment //p' "tests/expected/$model-int.digests.txt")"
  case "$path" in
    work/baseline/*)
      # Item 4, the control: a program of milestone M9 or M10, verified with the code of the baseline commit.
      [ -f "tests/requests/$model-$request.txt" ] || { echo "MISMATCH: no tracked request $model-$request"; exit 1; }
      printf '$ (cd BASELINE && scripts/m5-gpu-verify.sh %s%s)\n' "$flag" "RESULTS/$path"
      ( cd "$OLD" && M5_CHANGED="out/m12-verify-$label" scripts/m5-gpu-verify.sh ${flag:+--model gemma3} "$proof" ) > "$OUT/$label.txt" 2>&1 < /dev/null \
        || { scrub2 < "$OUT/$label.txt" | tail -30; echo "MISMATCH: the baseline checkout does not verify $label"; exit 1; }
      grep -E '^(VERIFIED|REFUSED|VERIFIER|M5 GPU PROOF|accepted|a further copy)' "$OUT/$label.txt" | scrub2
      grep -q '^M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED$' "$OUT/$label.txt" || { echo "MISMATCH: not the last line expected"; exit 1; }
      CASES=$((CASES + 10))
      refused "program" "$verify --proof $proof --request tests/requests/$model-$request.txt --commitment $commitment $sem"
      ;;
    *)
      if [[ "$request" =~ ^([1-9][0-9]*)x([1-9][0-9]*x[1-9][0-9]*)$ ]]; then
        n="${BASH_REMATCH[1]}"; one="${BASH_REMATCH[2]}"
        files=("tests/requests/$model-$one.txt")
        for i in $(seq 2 "$n"); do files+=("tests/requests/$model-$one-p$(printf '%02d' "$i").txt"); done
        for f in "${files[@]}"; do [ -f "$f" ] || { echo "MISMATCH: no tracked request $f"; exit 1; }; done
        all=""; for f in "${files[@]}"; do all="$all --request $f"; done
        printf '$ %s --proof %s%s --commitment %s %s\n' "$verify" "RESULTS/$path" "$all" "$commitment" "$sem" | scrub
        "$verify" --proof "$proof" $all --commitment "$commitment" $sem > "$OUT/$label.txt" 2>&1 < /dev/null \
          || { scrub2 < "$OUT/$label.txt" | tail -5; echo "MISMATCH: not VERIFIED"; exit 1; }
        scrub2 < "$OUT/$label.txt"
        [ "$(tail -1 "$OUT/$label.txt")" = VERIFIED ] || { echo "MISMATCH: not VERIFIED"; exit 1; }
        [ "$(grep -c '^accepted: request ' "$OUT/$label.txt")" = "$n" ] || { echo "MISMATCH: the verifier did not print $n accepted requests"; exit 1; }
        # The changed cases of a batch.
        last="${files[$((n - 1))]}"
        changed="$OUT/$label-last-changed.txt"
        python3 -I - "$last" > "$changed" <<'PY'
import sys
lines = open(sys.argv[1], encoding="ascii").read().splitlines()
out = []
for line in lines:
    if line.startswith("reply "):
        ids = line.split()[1:]
        ids[-1] = str(int(ids[-1]) + 1)
        line = "reply " + " ".join(ids)
    out.append(line)
print("\n".join(out))
PY
        python3 -I - "$proof" "$OUT/$label-flipped.proof" <<'PY'
import sys
data = bytearray(open(sys.argv[1], "rb").read())
data[len(data) // 2] ^= 1
open(sys.argv[2], "wb").write(bytes(data))
PY
        swapped="--request ${files[1]} --request ${files[0]}"; for f in "${files[@]:2}"; do swapped="$swapped --request $f"; done
        fewer=""; for f in "${files[@]:0:$((n - 1))}"; do fewer="$fewer --request $f"; done
        refused "claim-prompt" "$verify --proof $proof $swapped --commitment $commitment $sem"
        refused "claim-requests" "$verify --proof $proof$fewer --commitment $commitment $sem"
        refused "claim-requests" "$verify --proof $proof$all --request ${files[0]} --commitment $commitment $sem"
        refused "claim-reply" "$verify --proof $proof$fewer --request $changed --commitment $commitment $sem"
        refused "proof" "$verify --proof $OUT/$label-flipped.proof$all --commitment $commitment $sem"
        refused "program" "$other --proof $proof$all --commitment $commitment $sem"
        rm -f "$OUT/$label-flipped.proof"
      else
        [ -f "tests/requests/$model-$request.txt" ] || { echo "MISMATCH: no tracked request $model-$request"; exit 1; }
        printf '$ scripts/m5-gpu-verify.sh %s%s %s\n' "$flag" "RESULTS/$path" "tests/requests/$model-$request.txt"
        M5_CHANGED="$OUT/changed-$label" scripts/m5-gpu-verify.sh ${flag:+--model gemma3} "$proof" "tests/requests/$model-$request.txt" > "$OUT/$label.txt" 2>&1 < /dev/null \
          || { scrub2 < "$OUT/$label.txt" | tail -30; echo "MISMATCH: $label does not verify"; exit 1; }
        grep -E '^(VERIFIED|REFUSED|VERIFIER|M5 GPU PROOF|accepted|a further copy)' "$OUT/$label.txt" | scrub2
        grep -q '^M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED$' "$OUT/$label.txt" || { echo "MISMATCH: not the last line expected"; exit 1; }
        CASES=$((CASES + 10))
        rm -rf "$OUT/changed-$label"
      fi
      ;;
  esac
  PROOFS=$((PROOFS + 1))
done < "$RESULTS/results/proofs.txt"

[ "$PROOFS" -ge 1 ] || { echo "MISMATCH: the machine's list names no proof"; exit 1; }
LISTED="$(grep -c . "$RESULTS/results/proofs.txt")"
[ "$((PROOFS + TRIED))" = "$LISTED" ] || { echo "MISMATCH: $LISTED proofs in the machine's list, $((PROOFS + TRIED)) gone through"; exit 1; }
printf '\nM12 PROOFS VERIFIED: %d proofs of the machine, %d changed cases refused; %d smallest proofs of a synthetic model not verified here\n' "$PROOFS" "$CASES" "$TRIED"
