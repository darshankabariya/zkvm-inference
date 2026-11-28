#!/usr/bin/env bash
# Verifies on this machine a proof that was made on the rented GPU machine (milestone M5, part B), and
# shows that the verifier refuses changed copies of it. No GPU, no weights, no hints, no prover.
#
#   scripts/m5-gpu-verify.sh PROOF [REQUEST]
#   scripts/m5-gpu-verify.sh --model gemma3 PROOF [REQUEST]     since milestone M10: a proof of the
#       guest of the integer Gemma 3, verified by the verifier built from crates/verifier-gemma3 (the
#       verifier's sources with that guest's program file), against the commitment of
#       tests/expected/gemma3-int.digests.txt; REQUEST is tests/requests/gemma3-16x16.txt by default
#
# PROOF is a proof file of scripts/m5-gpu-run.sh (out/m5/gpu-16x16-TIME.proof there), REQUEST the
# request it is of, by default the tracked tests/requests/gpt2-16x16.txt. A proof is not tracked; the
# sizes and SHA-256 of the recorded ones are in research/runs/M5-exit-test.md, part B, and for the
# request of 512 + 512 tokens (tests/requests/gpt2-512x512.txt) in research/runs/M6-exit-test.md; those
# of milestone M8, of the program of M7, in research/runs/M8-exit-test.md, section 1. The
# request of 64 + 64 tokens is tracked since the proof made after milestone M8
# (tests/requests/gpt2-64x64.txt); section B9 of the first has the command that makes it.
#
# Prerequisites: BUILDING.md, "Set up": Rust and Python 3. Not the SP1 toolchain, not protoc, and nothing
#                that scripts/m1-setup.sh makes (making the request of 64 + 64 tokens needs that).
# Run time:      the build of crates/verifier, then seconds (research/runs/M5-exit-test.md, part B).
#
# What it does:
#   1. prints the machine and the tool versions, and builds crates/verifier;
#   2. verifies the proof against the request and the model commitment that the repository records
#      (tests/expected/gpt2-int.digests.txt): it must be VERIFIED, with exit code 0;
#   3. makes changed copies of the proof and of the request in out/m5/gpu-changed
#      (tests/m5/change.py) and verifies each: it must be REFUSED for the expected reason, with exit
#      code 1. A refusal shows that this change was refused, and nothing about changes that were not
#      tried. No security claim.
# Anything that does not end as expected makes the script fail. The output is scrubbed of this
# machine's paths so that it can be saved. For the tests (tests/m5/test_scripts.py): M5_VERIFY, a
# stand-in for the verifier, which is then not built; M5_CHANGED, another folder for the copies.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

MODEL=gpt2
if [ "${1:-}" = "--model" ]; then
  MODEL="${2:-}"
  shift 2 || true
fi
# What the model names: the folder of its verifier, the file with its recorded commitment, its
# semantics identifier, and the request of 16 + 16 tokens. For the integer GPT-2 the verifier is told no
# identifier where it was told none before milestone M10: its own is the verifier's default.
case "$MODEL" in
  gpt2) VERIFIER=crates/verifier; RECORDED=tests/expected/gpt2-int.digests.txt; SEMANTICS_ID=intgpt2-v1; SEM=() ;;
  gemma3) VERIFIER=crates/verifier-gemma3; RECORDED=tests/expected/gemma3-int.digests.txt
          SEMANTICS_ID=intgemma3-v1; SEM=(--semantics intgemma3-v1) ;;
  *) echo "--model: gpt2 or gemma3" >&2; exit 2 ;;
esac
PROOF="${1:-}"
REQUEST="${2:-tests/requests/$MODEL-16x16.txt}"
if [ "$#" -lt 1 ] || [ "$#" -gt 2 ] || [ ! -f "$PROOF" ] || [ ! -f "$REQUEST" ]; then
  echo "usage: scripts/m5-gpu-verify.sh [--model gemma3] PROOF [REQUEST]   (two files that exist)" >&2
  exit 2
fi
VERIFY="${M5_VERIFY:-$VERIFIER/target/release/intgpt2-verify}"
C="${M5_CHANGED:-out/m5/gpu-changed}"
mkdir -p "$C"
# On macOS, /usr/bin/time -l also prints the memory of the command.
if [ "$(uname -s)" = "Darwin" ]; then TIME="/usr/bin/time -l "; else TIME=""; fi

say() { printf '\n## %s\n' "$*" | scrub; }
# Prints a command as it would be typed at the repository root, then runs it. Of what /usr/bin/time
# prints, only the wall time and the two lines on memory are kept.
run() {
  printf '$ %s\n' "$*" | scrub
  bash -c "set -o pipefail; $*" 2>&1 |
    { grep -vE '^ +[0-9]+ +(average|page|swaps|block|messages|signals|voluntary|involuntary|instructions|cycles)' || true; } | scrub
}

say "Machine and tool versions"
case "$(uname -s)" in
  Darwin) run "sysctl -n machdep.cpu.brand_string" ;;
  *) run "nproc" ;;
esac
run "uname -srm"
run "rustc --version"
run "python3 --version"

if [ -z "${M5_VERIFY:-}" ]; then
  say "Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain"
  run "${TIME}env -u PROTOC cargo build --release --locked --manifest-path $VERIFIER/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'"
fi

# The commitment the caller trusts is the one the repository records, not the one of the request file.
COMMITMENT="$(sed -n 's/^commitment //p' "$RECORDED")"
S="${SEM[*]+${SEM[*]} }"
say "The proof made on the GPU machine, verified here against the recorded model commitment"
run "${TIME}$VERIFY --proof $PROOF --request $REQUEST --commitment $COMMITMENT ${S}2>&1 && echo 'exit code 0'"

say "The changed copies, each with one thing changed"
run "python3 -I tests/m5/change.py $PROOF $REQUEST $C"

# One case: the command as typed, the last line of its output, and whether it ended as expected.
CASES=0
FAULTS=0
case_() {  # expected last line starts with this, arguments of intgpt2-verify
  local want="$1" last code=0
  shift
  printf '$ %s %s\n' "$VERIFY" "$*" | scrub
  "$VERIFY" "$@" > "$C/case.txt" 2>&1 || code=$?
  last="$(tail -1 "$C/case.txt")"
  echo "$last" | scrub
  CASES=$((CASES + 1))
  local alt ok=0
  if [ "$want" = VERIFIED ]; then
    [ "$code:$last" = "0:VERIFIED" ] && ok=1
  elif [ "$code" = 1 ]; then
    # Where two reasons are expected, they stand with `|` between them.
    while IFS= read -r alt; do
      case "$last" in "$alt"*) ok=1 ;; esac
    done <<< "${want//|/$'\n'}"
  fi
  case "$ok:$want" in
    1:VERIFIED) echo "CASE $CASES pass: accepted, exit code 0" ;;
    1:*) echo "CASE $CASES pass: refused for the expected reason, exit code 1" ;;
    *) echo "CASE $CASES FAIL: expected '$want', exit code $code"; FAULTS=$((FAULTS + 1)) ;;
  esac
}
OTHER_COMMITMENT="$(sed -n 's/^commitment //p' "$C/commitment.txt")"
say "The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request"
E=(${SEM[@]+"${SEM[@]}"})
case_ "VERIFIED" --proof "$PROOF" --request "$REQUEST" --commitment "$COMMITMENT" --semantics "$SEMANTICS_ID" --mode checked
case_ "REFUSED claim-mode:" --proof "$PROOF" --request "$REQUEST" --commitment "$COMMITMENT" ${E[@]+"${E[@]}"} --mode plain
case_ "REFUSED claim-commitment:" --proof "$PROOF" --request "$C/commitment.txt" --commitment "$OTHER_COMMITMENT" ${E[@]+"${E[@]}"}
case_ "REFUSED claim-semantics:" --proof "$PROOF" --request "$C/semantics.txt" --commitment "$COMMITMENT" --semantics intgpt2-v2
case_ "REFUSED claim-prompt:" --proof "$PROOF" --request "$C/prompt.txt" --commitment "$COMMITMENT" ${E[@]+"${E[@]}"}
case_ "REFUSED claim-reply:" --proof "$PROOF" --request "$C/reply.txt" --commitment "$COMMITMENT" ${E[@]+"${E[@]}"}
case_ "REFUSED public-values:" --proof "$C/public-values.proof" --request "$C/reply.txt" --commitment "$COMMITMENT" ${E[@]+"${E[@]}"}
# One bit of the middle byte of the file is changed. Mostly that byte is a number inside the proof, and
# SP1's verifier rejects the proof; where it is part of the encoding, a length or the tag of a variant,
# the file no longer decodes and is refused as no proof file (first seen at milestone M12: one of eight
# proofs of 16 + 16 tokens).
case_ "REFUSED proof:|REFUSED file: not a proof file: the bytes are not the encoding" --proof "$C/flipped.proof" --request "$REQUEST" --commitment "$COMMITMENT" ${E[@]+"${E[@]}"}
# Where that copy did not decode, no changed proof has reached SP1's verifier yet. A further copy is made
# with one bit of a later byte changed, one byte after the other, until SP1's verifier rejects one (a copy
# refused before it reaches SP1's verifier, as no proof file or for its public values, leads to the next
# byte). A copy that is accepted fails the script. This belongs to the case above and is not counted as
# another.
if tail -1 "$C/case.txt" | grep -q '^REFUSED file: not a proof file: the bytes are not the encoding'; then
  reached=0
  for k in $(seq 1 64); do
    python3 -I - "$PROOF" "$C/flipped-more.proof" "$k" <<'PY'
import sys
data = bytearray(open(sys.argv[1], "rb").read())
data[len(data) // 2 + int(sys.argv[3])] ^= 1
open(sys.argv[2], "wb").write(bytes(data))
PY
    code=0
    "$VERIFY" --proof "$C/flipped-more.proof" --request "$REQUEST" --commitment "$COMMITMENT" ${E[@]+"${E[@]}"} > "$C/case.txt" 2>&1 || code=$?
    last="$(tail -1 "$C/case.txt")"
    case "$code:$last" in
      1:"REFUSED proof:"*)
        echo "a further copy, with one bit of the byte $k after the middle changed, decodes, and SP1's verifier rejects it:"
        echo "$last" | scrub
        reached=1; break ;;
      1:"REFUSED "*) ;;
      *) echo "$last" | scrub
         echo "CASE $CASES FAIL: a copy of the proof with one bit of the byte $k after the middle changed was not refused, exit code $code"
         reached=2; break ;;
    esac
  done
  [ "$reached" != 0 ] || echo "CASE $CASES FAIL: no changed copy of the proof reached SP1's verifier"
  [ "$reached" = 1 ] || FAULTS=$((FAULTS + 1))
fi
case_ "REFUSED file:" --proof "$C/half.proof" --request "$REQUEST" --commitment "$COMMITMENT" ${E[@]+"${E[@]}"}
case_ "REFUSED file:" --proof "$C/short.proof" --request "$REQUEST" --commitment "$COMMITMENT" ${E[@]+"${E[@]}"}
case_ "REFUSED request:" --proof "$PROOF" --request "$REQUEST" --commitment "$OTHER_COMMITMENT" ${E[@]+"${E[@]}"}
echo "VERIFIER cases=$CASES faults=$FAULTS"
[ "$FAULTS" = 0 ] && [ "$CASES" = 11 ] || { echo "MISMATCH: a case did not end as expected"; exit 1; }
printf '\nM5 GPU PROOF VERIFIED, %d CHANGED CASES REFUSED\n' "$((CASES - 1))"
