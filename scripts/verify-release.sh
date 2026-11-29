#!/usr/bin/env bash
# Verifies on this machine the two proofs that are published with a release of this repository: the full
# request of 512 + 512 tokens on GPT-2 124M and on Gemma 3 270M. No GPU, no weights, no hints, no prover.
#
#   scripts/verify-release.sh [FOLDER]
#
# FOLDER, by default out/release-v0.1.0 (ignored by git), holds the two proof files, or will: a file that
# is not there is downloaded from the release page with curl, which is the only thing here that uses the
# network. The proofs are not tracked (plan/DECISIONS.md, D-016). A FOLDER that is not an absolute path is
# taken from the root of the repository, and its name must hold no space. RELEASE_URL, if set, is asked
# instead of the release page (the tests set it to a folder of this machine); whatever it hands out is
# held to the same SHA-256.
#
# A proof verifies only against the guest program that made it. The verifiers of this checkout accept the
# programs that crates/verifier/program.txt and crates/verifier-gemma3/program.txt name, so run this at
# the tag of the release (`git checkout v0.1.0`) if `main` has moved on: after a change to a program its
# verifier answers REFUSED program, which says that the code changed and nothing about the proof.
#
# Prerequisites: Rust (https://rustup.rs), Python 3, curl, and a git that keeps symbolic links. Not the
#                SP1 toolchain, not protoc, and nothing that scripts/m1-setup.sh or scripts/m10-setup.sh
#                makes.
# Run time:      the build of the two verifiers, then seconds (research/runs/M12-full-requests.md).
#
# What it does:
#   1. takes or downloads the two files and holds each to the SHA-256 of release/v0.1.0/SHA256SUMS;
#   2. runs scripts/m5-gpu-verify.sh on each, with the request and the model commitment that the
#      repository records: it builds the model's verifier, requires VERIFIED, then makes ten changed
#      copies of the proof and of the request and requires each to be REFUSED for the expected reason.
# VERIFIED means that SP1's verifier accepts the proof for the recorded program and that the public values
# are the claim. A refusal shows that this change was refused, nothing about changes that were not tried.
# No security claim: the specification of the check is a draft that nobody else has reviewed.
#
# The second proof is of a run of an integer version of Gemma 3 270M, Google's model, released under the
# Gemma Terms of Use (https://ai.google.dev/gemma/terms). The proof holds no weight of it; the notice that
# goes with it is in release/v0.1.0/NOTES.md.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

RELEASE=v0.1.0
BASE="${RELEASE_URL:-https://github.com/darshankabariya/zkvm-inference/releases/download/$RELEASE}"
SUMS="release/$RELEASE/SHA256SUMS"
D="${1:-out/release-$RELEASE}"
if [ "$#" -gt 1 ]; then echo "usage: scripts/verify-release.sh [FOLDER]" >&2; exit 2; fi
case "$D" in *" "*) echo "FOLDER must hold no space: $D" >&2; exit 2 ;; esac
mkdir -p "$D"

printf '\n## The two proof files, in %s, against %s\n' "$D" "$SUMS" | scrub
while read -r sha name; do
  [ -n "$name" ] || continue
  if [ ! -f "$D/$name" ]; then
    echo "downloading $name from the release $RELEASE"
    if ! curl -fsSL --retry 3 -A "curl" -o "$D/$name.part" "$BASE/$name"; then
      echo "could not download $name from $BASE" >&2
      echo "Check the network, and that the release $RELEASE is on the repository's releases page. With the file" >&2
      echo "from another place, put it into $D and run this again: it is held to the SHA-256 of $SUMS." >&2
      exit 1
    fi
    mv "$D/$name.part" "$D/$name"
  fi
  got="$(sha256_of "$D/$name")"
  if [ "$got" != "$sha" ]; then
    echo "MISMATCH: $D/$name has SHA-256 $got; the release's file has $sha" | scrub >&2
    exit 1
  fi
  printf '%s  %s  (%s bytes) OK\n' "$sha" "$name" "$(wc -c < "$D/$name" | tr -d ' ')"
done < "$SUMS"

printf '\n# GPT-2 124M, the full request of 512 + 512 tokens\n'
M5_CHANGED="$D/changed-gpt2" scripts/m5-gpu-verify.sh "$D/gpt2-124m-512x512.proof" tests/requests/gpt2-512x512.txt

printf '\n# Gemma 3 270M, the full request of 512 + 512 tokens\n'
M5_CHANGED="$D/changed-gemma3" scripts/m5-gpu-verify.sh --model gemma3 "$D/gemma3-270m-512x512.proof" tests/requests/gemma3-512x512.txt

printf '\nBOTH PROOFS VERIFIED, 10 CHANGED CASES REFUSED FOR EACH\n'
