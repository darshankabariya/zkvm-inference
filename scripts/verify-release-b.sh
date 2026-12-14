#!/usr/bin/env bash
# Verifies on this machine the proof that is to be published with build B's release (a draft: release/v0.2.0/):
# SP1's compressed proof that build B's guest verified a tensor proof of the full request of 512 + 512 tokens on
# GPT-2 124M (milestone M34, research/runs/M34-h200.md). No GPU, no weights, no tensor proof, no hints, no prover.
#
#   scripts/verify-release-b.sh [FOLDER]
#
# FOLDER, by default out/release-v0.2.0 (ignored by git), holds the proof file, or will: a file that is not there
# is downloaded from the release page with curl, which is the only thing here that uses the network. The proof is
# not tracked (plan/DECISIONS.md, D-016). A FOLDER that is not an absolute path is taken from the root of the
# repository, and its name must hold no space. RELEASE_URL, if set, is asked instead of the release page; for the
# tests, RELEASE_SUMS names another list of SHA-256 and B_VERIFY a stand-in for the verifier, which is then not
# built. Whatever is handed out is held to the SHA-256 of the list.
#
# A proof verifies only against the guest program that made it. The verifier of this checkout accepts the program
# that crates/tensor-model-verifier/program.txt names, so run this at the tag of the release if `main` has moved
# on: after a change to build B's guest the verifier answers REFUSED program, which says that the code changed and
# nothing about the proof. M34's proof is of the program that milestone M33 recorded on 13 Dec 2026 (each coordinate
# of a challenge drawn from three words of the transcript, proofs of work of 16 bits). Until 13 Dec 2026 this script
# verified M27's proof, of the program recorded on 9 Dec 2026, which the verifier of `main` has refused as another
# program's since 11 Dec 2026 (milestone M28: one program for every model, which reads the model's description in
# place of its nine sizes): that proof verifies at commit a7ec9be, with that commit's script.
#
# Prerequisites: Rust (https://rustup.rs), Python 3 and curl. Not the SP1 toolchain, not protoc, not GPT-2's
#                weights, and nothing that scripts/m1-setup.sh makes.
# Run time:      the build of the verifier, then seconds.
#
# What it does:
#   1. takes or downloads the file and holds it to the SHA-256 of release/v0.2.0/SHA256SUMS;
#   2. builds crates/tensor-model-verifier and verifies the proof against the tracked request
#      (tests/requests/gpt2-512x512.txt), the root R of the weights that the repository records
#      (research/runs/M27-h200.md, the line RESULT model_root, which `tensor model-root` printed from the weights
#      file whose SHA-256 the request names; GPT-2 124M's R has not changed since) and GPT-2 124M's description
#      (descriptions/gpt2-124m.txt): it must be VERIFIED, with exit code 0;
#   3. makes changed copies of the proof and of the request (tests/release/change.py) and verifies each, the proof
#      with another R and the proof with another model's description (descriptions/gemma-3-270m.txt): each must be
#      REFUSED for the expected reason, with exit code 1.
# VERIFIED means that SP1's verifier accepts the proof for the recorded program and that the public values are the
# claim, the request's root C and the SHA-256 of GPT-2 124M's description. A refusal shows that this change was
# refused, nothing about changes that were not tried. No security claim: build B's checks inside the guest are this
# repository's own design (docs/07-stage4-build-b.md), and nobody has audited them.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

RELEASE=v0.2.0
NAME=gpt2-124m-512x512-build-b.proof
BASE="${RELEASE_URL:-https://github.com/darshankabariya/zkvm-inference/releases/download/$RELEASE}"
SUMS="${RELEASE_SUMS:-release/$RELEASE/SHA256SUMS}"
REQUEST=tests/requests/gpt2-512x512.txt
DESCRIPTION=descriptions/gpt2-124m.txt
OTHER_DESCRIPTION=descriptions/gemma-3-270m.txt
D="${1:-out/release-$RELEASE}"
if [ "$#" -gt 1 ]; then echo "usage: scripts/verify-release-b.sh [FOLDER]" >&2; exit 2; fi
case "$D" in *" "*) echo "FOLDER must hold no space: $D" >&2; exit 2 ;; esac
mkdir -p "$D"
PROOF="$D/$NAME"

printf '\n## The proof file, in %s, against %s\n' "$D" "$SUMS" | scrub
sha="$(awk -v n="$NAME" '$2 == n { print $1 }' "$SUMS")"
[ "${#sha}" = 64 ] || { echo "$SUMS names no SHA-256 for $NAME" >&2; exit 1; }
if [ ! -f "$PROOF" ]; then
  echo "downloading $NAME from the release $RELEASE"
  if ! curl -fsSL --retry 3 -A "curl" -o "$PROOF.part" "$BASE/$NAME"; then
    echo "could not download $NAME from $BASE" >&2
    echo "Check the network, and that the release $RELEASE is on the repository's releases page. With the file" >&2
    echo "from another place, put it into $D and run this again: it is held to the SHA-256 of $SUMS." >&2
    rm -f "$PROOF.part"
    exit 1
  fi
  mv "$PROOF.part" "$PROOF"
fi
got="$(sha256_of "$PROOF")"
if [ "$got" != "$sha" ]; then
  echo "MISMATCH: $PROOF has SHA-256 $got; the release's file has $sha" | scrub >&2
  exit 1
fi
printf '%s  %s  (%s bytes) OK\n' "$sha" "$NAME" "$(wc -c < "$PROOF" | tr -d ' ')"

# The root of the weights that the caller trusts: the one the repository records, not one the prover sent.
R="$(sed -n 's/^RESULT model_root R=\([0-9a-f]\{64\}\) .*/\1/p' research/runs/M27-h200.md)"
[ "${#R}" = 64 ] || { echo "research/runs/M27-h200.md records no R" >&2; exit 1; }
OTHER_R="$( [ "${R:0:1}" = 0 ] && echo 1 || echo 0 )${R:1}"

VERIFY="${B_VERIFY:-crates/tensor-model-verifier/target/release/tensor-model-verify}"
if [ -z "${B_VERIFY:-}" ]; then
  printf '\n## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain\n'
  env -u PROTOC cargo build --release --locked --manifest-path crates/tensor-model-verifier/Cargo.toml 2>&1 |
    { grep -E '^(warning|error)|Finished' || true; }
  [ -x "$VERIFY" ] || { echo "the verifier was not built: $VERIFY" >&2; exit 1; }
fi

printf "\n## The proof, verified against the tracked request, the recorded R and GPT-2 124M's description\n"
printf '$ %s --proof %s --request %s --root %s --description %s\n' "$VERIFY" "$PROOF" "$REQUEST" "$R" "$DESCRIPTION" |
  scrub
# Its whole output; whether it ended as it should is the first case below.
"$VERIFY" --proof "$PROOF" --request "$REQUEST" --root "$R" --description "$DESCRIPTION" 2>&1 | scrub || true

C="$D/changed-b"
printf '\n## The changed copies, each with one thing changed\n'
python3 -I tests/release/change.py "$PROOF" "$REQUEST" "$DESCRIPTION" "$C" | scrub

# One case: the command as typed, the last line of its output, and whether it ended as expected.
CASES=0
FAULTS=0
case_() {  # expected last line starts with this (two reasons stand with | between them), arguments
  local want="$1" last code=0 alt ok=0
  shift
  printf '$ %s %s\n' "$VERIFY" "$*" | scrub
  "$VERIFY" "$@" > "$C/case.txt" 2>&1 || code=$?
  last="$(tail -1 "$C/case.txt")"
  echo "$last" | scrub
  CASES=$((CASES + 1))
  if [ "$want" = VERIFIED ]; then
    [ "$code:$last" = "0:VERIFIED" ] && ok=1
  elif [ "$code" = 1 ]; then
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
printf "\n## The verifier on the proof, on another R, on another model's description, on changed claims, on changed public values, on a changed and two truncated proofs\n"
case_ "VERIFIED" --proof "$PROOF" --request "$REQUEST" --root "$R" --description "$DESCRIPTION"
case_ "REFUSED claim-root:" --proof "$PROOF" --request "$REQUEST" --root "$OTHER_R" --description "$DESCRIPTION"
case_ "REFUSED description:" --proof "$PROOF" --request "$REQUEST" --root "$R" --description "$OTHER_DESCRIPTION"
case_ "REFUSED claim-semantics:" --proof "$PROOF" --request "$C/semantics.txt" --root "$R" --description "$DESCRIPTION"
case_ "REFUSED claim-prompt:" --proof "$PROOF" --request "$C/prompt.txt" --root "$R" --description "$DESCRIPTION"
case_ "REFUSED claim-reply:" --proof "$PROOF" --request "$C/reply.txt" --root "$R" --description "$DESCRIPTION"
case_ "REFUSED public-values:" --proof "$C/description.proof" --request "$REQUEST" --root "$R" --description "$DESCRIPTION"
# One bit of the middle byte of the file is changed. Mostly that byte is a number inside the proof, and SP1's
# verifier rejects the proof; where it is part of the encoding, the file no longer decodes and is refused as no
# proof file. Then one bit of a later byte is changed, one byte after the other, until SP1's verifier rejects a
# copy (as scripts/m5-gpu-verify.sh did, at commit cc8f146); a copy that is accepted fails the script. Not counted as another case.
case_ "REFUSED proof:|REFUSED file: not a proof file: the bytes are not the encoding" --proof "$C/flipped.proof" --request "$REQUEST" --root "$R" --description "$DESCRIPTION"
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
    "$VERIFY" --proof "$C/flipped-more.proof" --request "$REQUEST" --root "$R" --description "$DESCRIPTION" > "$C/case.txt" 2>&1 || code=$?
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
case_ "REFUSED file:" --proof "$C/half.proof" --request "$REQUEST" --root "$R" --description "$DESCRIPTION"
case_ "REFUSED file:" --proof "$C/short.proof" --request "$REQUEST" --root "$R" --description "$DESCRIPTION"
echo "VERIFIER cases=$CASES faults=$FAULTS"
[ "$FAULTS" = 0 ] && [ "$CASES" = 10 ] || { echo "MISMATCH: a case did not end as expected"; exit 1; }
printf "\nBUILD B'S PROOF VERIFIED, %d CHANGED CASES REFUSED\n" "$((CASES - 1))"
