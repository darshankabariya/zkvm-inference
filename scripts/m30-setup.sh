#!/usr/bin/env bash
# Set-up of milestones M30 and M31 (the integer Llama 3 of specs/SPEC-0005-integer-llama3.md): download from
# Meta's repository, token ids, conversion.
#
#   scripts/m30-setup.sh            Llama 3.2 1B (milestone M30)
#   scripts/m30-setup.sh 8b         Llama 3.1 8B (milestone M31)
#   ... --offline                   the same without step 2, which asks Hugging Face's public API a question
#
# 1. Download. The model's files, into attachments/raw/llama3-1b/ or attachments/raw/llama3-8b/ (ignored by git),
#    from Meta's repository on Hugging Face at the revision pinned below, `meta-llama/Llama-3.2-1B` or
#    `meta-llama/Llama-3.1-8B`. They are Meta's models, released under the Llama 3.2 Community License Agreement
#    and the Llama 3.1 Community License Agreement, each with Meta's acceptable use policy; whoever runs this script
#    downloads the model and is bound by them. Both files come with the weights. The repositories hand their files
#    out to a Hugging Face login whose request Meta has accepted (the form on the model's page, then
#    `convert/.venv/bin/hf auth login`): the script asks for them with the `hf` command of convert/.venv, which uses
#    that login, and never reads, prints or stores a token. Every file is held to what Hugging Face publishes for the
#    repository at that revision: the SHA-256 of each large file and the git blob id of each small one. If the
#    repository does not hand out its files, the script stops and downloads nothing else.
# 2. What Hugging Face publishes. One request to its public API, without a token, for the list of files of the
#    repository at that revision: the hashes must be the ones pinned here.
# 3. Token ids. Llama 3.2 1B and Llama 3.1 8B have one tokenizer, and one token file serves both
#    (convert/intgpt2/llama3/tokens.py): the tracked ids of the prompts, of their long sequence and of the
#    calibration text must be what the model's tokenizer.json gives for the tracked texts, the
#    beginning-of-sequence token first. A token file not tracked yet is written; one tracked is checked.
# 4. Conversion. convert/intgpt2/llama3/convert.py writes the integer weights file out/llama3-1b-int.bin or
#    out/llama3-8b-int.bin (ignored by git) with rotation tables for 1,024 positions, and prints its SHA-256, the
#    model commitment, and its report beside it.
#
# Needs: convert/.venv (scripts/m1-setup.sh, then scripts/m10-setup.sh's packages), python3, a network connection,
# and about 4 GB of disk for Llama 3.2 1B or 25 GB for Llama 3.1 8B. Nothing here needs sudo.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

MODEL=1b
OFFLINE=0
for arg in "$@"; do
  case "$arg" in
    1b|8b) MODEL="$arg" ;;
    --offline) OFFLINE=1 ;;
    *) echo "usage: scripts/m30-setup.sh [1b|8b] [--offline]" >&2; exit 2 ;;
  esac
done

# Each model's repository, revision and files: name, bytes, and what Hugging Face publishes for it at that revision,
# a SHA-256 for the files it stores as large files and a git blob id for the others (read 11 Dec 2026 from
# https://huggingface.co/api/models/<repository>?blobs=true; step 2 asks again).
if [ "$MODEL" = 1b ]; then
  REPO=meta-llama/Llama-3.2-1B
  REVISION=4e20de362430cd3b72f300e6b0f18e50e7166e08
  FILES="
LICENSE.txt 7712 blob 085b47c1575cb889b7024030e60b78f54f0b8c9e
USE_POLICY.md 6021 blob ac3c5f21b9779e3da0677d6d3c587778fe3a331e
config.json 843 blob 83b8b2aebb1a987b3802dae75fb9470234a3aaaf
tokenizer.json 9085657 blob 5cc5f00a5b203e90a27a3bd60d1ec393b07971e8
model.safetensors 2471645608 sha256 68a2e4be76fa709455a60272fba8e512c02d81c46e6c671cc9449e374fd6809a
"
  WEIGHTS_IN=model.safetensors
else
  REPO=meta-llama/Llama-3.1-8B
  REVISION=d04e592bb4f6aa9cfee91e2e20afa771667e1d4b
  FILES="
LICENSE 7627 blob a7c3ca16cee30425ed6ad841a809590f2bcbf290
USE_POLICY.md 4691 blob 81ebb55902285e8dd5804ccf423d17ffb2a622ee
config.json 826 blob cccf055d6f8f210387a248c91dc40e0c7a4bafab
tokenizer.json 9085658 blob f916e71031fa08f3c6ef1680a590c15b52d3cdd9
model.safetensors.index.json 23950 blob 0fd8120f1c6acddc268ebc2583058efaf699a771
model-00001-of-00004.safetensors 4976698672 sha256 f8b9704ab09cdeb097aa4a0a24bca96f906eec36bad63ab495bc21475058601b
model-00002-of-00004.safetensors 4999802720 sha256 c28b25e7541751056ee126627e007f8d4288319733285e9f7b17b9ff6eb313f0
model-00003-of-00004.safetensors 4915916176 sha256 d8e9504dd4e4a146d484c52a97584ec14dac92237c46b064934af67a85e7d383
model-00004-of-00004.safetensors 1168138808 sha256 e4486f35c040f683f7d790354f66c169c109eb9fa0954a4a35d7c458a108405d
"
  WEIGHTS_IN=model.safetensors.index.json
fi
DIR="attachments/raw/llama3-$MODEL"
OUT_WEIGHTS="out/llama3-$MODEL-int.bin"
PROMPTS=tests/prompts/llama3.prompts.tokens.txt
LONG=tests/prompts/llama3.long.tokens.txt
CALIBRATION=convert/calibration/llama3.calibration.tokens.txt

# The command that asks Meta's repository. M30_HF names a stand-in, for trying this script. scripts/env.sh tells the
# Hugging Face libraries to stay offline, for the tests; this one command must reach the hub, so it runs without
# those two variables.
HF="${M30_HF:-convert/.venv/bin/hf}"
hf_online() { env -u HF_HUB_OFFLINE -u TRANSFORMERS_OFFLINE "$HF" "$@"; }

step() { printf '\n=== %s\n' "$*"; }

# The git blob id of a file: the SHA-1 of "blob", the length and the bytes.
blob_of() {
  python3 -I -c 'import hashlib, sys
data = open(sys.argv[1], "rb").read()
print(hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest())' "$1"
}
# What a file of the repository must be: its size, and the SHA-256 or the git blob id published.
file_ok() {
  [ -f "$1" ] && [ "$(wc -c < "$1" | tr -d ' ')" = "$2" ] || return 1
  if [ "$3" = sha256 ]; then [ "$(sha256_of "$1")" = "$4" ]; else [ "$(blob_of "$1")" = "$4" ]; fi
}
complete() {
  echo "$FILES" | {
    while read -r name bytes kind id; do
      [ -n "$name" ] || continue
      file_ok "$DIR/$name" "$bytes" "$kind" "$id" || exit 1
    done
  }
}

step "1/4 $REPO at revision $REVISION, into $DIR"
require_m1_env
mkdir -p "$DIR"
if complete; then
  how="already there"
else
  PROBE="$(mktemp -d)"
  if ! hf_online download "$REPO" config.json --revision "$REVISION" --local-dir "$PROBE" > "$PROBE.txt" 2>&1; then
    echo "$REPO did not hand out its files to this machine. What the hf command said:"
    { grep -m1 -i '^error' "$PROBE.txt" || tail -1 "$PROBE.txt"; } | sed 's/^/    /'
    rm -rf "$PROBE" "$PROBE.txt"
    echo "Meta's form must be accepted on the model's page for this machine's login (convert/.venv/bin/hf auth login)." >&2
    exit 1
  fi
  rm -rf "$PROBE" "$PROBE.txt"
  # shellcheck disable=SC2046
  hf_online download "$REPO" $(echo "$FILES" | awk 'NF { print $1 }') --revision "$REVISION" --local-dir "$DIR" >/dev/null
  how="downloaded"
fi
echo "$FILES" | while read -r name bytes kind id; do
  [ -n "$name" ] || continue
  if ! file_ok "$DIR/$name" "$bytes" "$kind" "$id"; then
    echo "MISMATCH: $name is not the file that Hugging Face publishes for $REPO ($bytes bytes, $kind $id)" >&2
    exit 1
  fi
  printf '%-34s %10s bytes  %s %s  (%s)\n' "$name" "$bytes" "$kind" "$id" "$how"
done
echo "meta $REPO $REVISION" > "$DIR/SOURCE.txt"

step "2/4 what Hugging Face publishes for $REPO at revision $REVISION"
if [ "$OFFLINE" = 1 ]; then
  echo "skipped (--offline): the pinned hashes were not compared with the published ones in this run"
else
  TMP="$(mktemp -d)"
  trap 'rm -rf "$TMP"' EXIT
  curl -fsSL --retry 3 -A "curl" -o "$TMP/published.json" \
    "https://huggingface.co/api/models/$REPO/revision/$REVISION?blobs=true"
  # shellcheck disable=SC2046
  python3 -I - "$TMP/published.json" $(echo "$FILES" | awk 'NF { print $1 "=" $3 "=" $4 }') <<'PY'
import json, sys

with open(sys.argv[1], encoding="utf-8") as f:
    published = {s["rfilename"]: s for s in json.load(f)["siblings"]}
for triple in sys.argv[2:]:
    name, kind, pinned = triple.split("=")
    if kind == "sha256":
        got, what = (published[name].get("lfs") or {}).get("sha256"), "sha256"
    else:
        got, what = published[name]["blobId"], "git blob id"
    print(f"{name}: published {what} {got}; pinned here: " + ("the same" if got == pinned else "ANOTHER"))
    if got != pinned:
        sys.exit(f"MISMATCH: {name} is not the file that Hugging Face publishes for the model")
PY
fi

step "3/4 token ids of the tracked texts, with the model's tokenizer.json"
tokens() {
  local text="$1" out="$2"
  if [ -f "$out" ] && git ls-files --error-unmatch "$out" >/dev/null 2>&1; then
    "$M1_PYTHON" -I -m intgpt2.llama3.tokens check --tokenizer-json "$DIR/tokenizer.json" --config "$DIR/config.json" \
      --text "$text" --out "$out"
  else
    "$M1_PYTHON" -I -m intgpt2.llama3.tokens encode --tokenizer-json "$DIR/tokenizer.json" --config "$DIR/config.json" \
      --text "$text" --out "$out"
  fi
}
tokens tests/prompts/prompts.json "$PROMPTS"
tokens convert/calibration/calibration.json "$CALIBRATION"
if [ -f "$LONG" ] && git ls-files --error-unmatch "$LONG" >/dev/null 2>&1; then
  "$M1_PYTHON" -I -m intgpt2.llama3.tokens long --tokens "$PROMPTS" --out "$LONG" --check
else
  "$M1_PYTHON" -I -m intgpt2.llama3.tokens long --tokens "$PROMPTS" --out "$LONG"
fi

step "4/4 conversion to $OUT_WEIGHTS (SPEC-0005)"
mkdir -p out
"$M1_PYTHON" -I -m intgpt2.llama3.convert --model "$DIR/$WEIGHTS_IN" --config "$DIR/config.json" \
  --calibration "$CALIBRATION" --n-ctx 1024 --out "$OUT_WEIGHTS" --report "${OUT_WEIGHTS%.bin}.report.json" 2>&1 | scrub
echo "done: $OUT_WEIGHTS"
