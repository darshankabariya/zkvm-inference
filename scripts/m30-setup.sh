#!/usr/bin/env bash
# Set-up of milestones M30, M31 and M44 (the integer Llama 3 of specs/SPEC-0005-integer-llama3.md): download,
# token ids, conversion.
#
#   scripts/m30-setup.sh               Llama 3.2 1B (milestone M30)
#   scripts/m30-setup.sh 8b            Llama 3.1 8B (milestone M31)
#   scripts/m30-setup.sh 8b-instruct   Llama 3.1 8B Instruct (milestone M44), from the copy a benchmark pins
#   ... --offline                      the same without step 2, which asks Hugging Face's public API a question
#
# 1. Download. The model's files, into attachments/raw/llama3-1b/, attachments/raw/llama3-8b/ or
#    attachments/raw/llama3-8b-instruct/ (ignored by git). They are Meta's models, released under the Llama 3.2
#    Community License Agreement and the Llama 3.1 Community License Agreement, each with Meta's acceptable use
#    policy; whoever runs this script downloads the model and is bound by them.
#    a. 1b and 8b: from Meta's repository on Hugging Face at the revision pinned below, `meta-llama/Llama-3.2-1B` or
#       `meta-llama/Llama-3.1-8B`. Both files come with the weights. The repositories hand their files out to a
#       Hugging Face login whose request Meta has accepted (the form on the model's page, then
#       `convert/.venv/bin/hf auth login`): the script asks for them with the `hf` command of convert/.venv, which
#       uses that login, and never reads, prints or stores a token. Every file is held to what Hugging Face
#       publishes for the repository at that revision: the SHA-256 of each large file and the git blob id of each
#       small one. If the repository does not hand out its files, the script stops and downloads nothing else.
#    b. 8b-instruct: from the copy that the inference-proofs benchmark pins for its rung of Llama 3.1 8B,
#       `unsloth/Llama-3.1-8B-Instruct` at the revision pinned below, which hands its files out without a login
#       (an exception to the rule of the repository's CLAUDE.md, which the maintainer approved on 21 Dec 2026). The
#       script fetches them with curl, in an empty environment whose home is an empty folder, so that no token and
#       no setting of the machine reaches the request, and it holds each of the ten files to the size and SHA-256
#       that the benchmark's workload `l1-l31-8b-p512-o512` lists (github.com/ai-verification-observatory/
#       inference-proofs at commit 195e539, 18 Dec 2026). Its four weight files and their index are, byte for byte,
#       those of Meta's `meta-llama/Llama-3.1-8B-Instruct` at revision 0e9e39f (Hugging Face's listing, 20 Dec 2026);
#       its configuration and tokenizer files are the copy's own.
# 2. What Hugging Face publishes. One request to its public API, without a token, for the list of files of the
#    repository at that revision: the hashes must be the ones pinned here. For a file pinned by its SHA-256 that
#    Hugging Face stores as a small file, which it lists by its git blob id (the copy's configuration and tokenizer
#    files), the downloaded file's git blob id must be the one listed.
# 3. Token ids. Llama 3.2 1B, Llama 3.1 8B and Llama 3.1 8B Instruct have one tokenizer, and one token file serves
#    all three (convert/intgpt2/llama3/tokens.py): the tracked ids of the prompts, of their long sequence and of the
#    calibration text must be what the model's tokenizer.json gives for the tracked texts, the
#    beginning-of-sequence token first. A token file not tracked yet is written; one tracked is checked.
# 4. Conversion. convert/intgpt2/llama3/convert.py writes the integer weights file out/llama3-1b-int.bin,
#    out/llama3-8b-int.bin or out/llama3-8b-instruct-int.bin (ignored by git) with rotation tables for 1,024
#    positions, and prints its SHA-256, the model commitment, and its report beside it.
#
# Needs: convert/.venv (scripts/m1-setup.sh, then scripts/m10-setup.sh's packages), python3, curl, a network
# connection, and about 4 GB of disk for Llama 3.2 1B or 25 GB for either Llama 3.1 8B. Nothing here needs sudo.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

MODEL=1b
OFFLINE=0
for arg in "$@"; do
  case "$arg" in
    1b|8b|8b-instruct) MODEL="$arg" ;;
    --offline) OFFLINE=1 ;;
    *) echo "usage: scripts/m30-setup.sh [1b|8b|8b-instruct] [--offline]" >&2; exit 2 ;;
  esac
done

# Each model's repository, revision and files: name, bytes, and what Hugging Face publishes for it at that revision,
# a SHA-256 for the files it stores as large files and a git blob id for the others (read 11 Dec 2026 from
# https://huggingface.co/api/models/<repository>?blobs=true; step 2 asks again). The copy's ten files are pinned by
# the SHA-256 and size that the benchmark's workload lists, its small files too.
COPY=0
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
elif [ "$MODEL" = 8b ]; then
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
else
  REPO=unsloth/Llama-3.1-8B-Instruct
  REVISION=4699cc75b550f9c6f3173fb80f4703b62d946aa5
  FILES="
config.json 896 sha256 ad98082c6bc4ea7078915219241814762be259de16d6ca5f170ba02820b3928b
generation_config.json 239 sha256 6d4f979915331212d7672c68b22a4ddad9e21ed8126cf2bd1ea6b2b88f595c1c
special_tokens_map.json 454 sha256 94e708c3f5e64acf85bbe5ad01467a1248faadb73e83b41793087ecced586e8f
tokenizer.json 17209920 sha256 6b9e4e7fb171f92fd137b777cc2714bf87d11576700a1dcd7a399e7bbe39537b
tokenizer_config.json 55492 sha256 671ecdff1a4241f7d3e0ad21d347ada7d90f673810906727c124972e3ce03465
model.safetensors.index.json 23950 sha256 146776fce3f6db1103aa6f249e65ee5544c5923ce6f971b092eee79aa6e5d37b
model-00001-of-00004.safetensors 4976698672 sha256 2b1879f356aed350030bb40eb45ad362c89d9891096f79a3ab323d3ba5607668
model-00002-of-00004.safetensors 4999802720 sha256 09d433f650646834a83c580877bd60c6d1f88f7755305c12576b5c7058f9af15
model-00003-of-00004.safetensors 4915916176 sha256 fc1cdddd6bfa91128d6e94ee73d0ce62bfcdb7af29e978ddcab30c66ae9ea7fa
model-00004-of-00004.safetensors 1168138808 sha256 92ecfe1a2414458b4821ac8c13cf8cb70aed66b5eea8dc5ad9eeb4ff309d6d7b
"
  WEIGHTS_IN=model.safetensors.index.json
  COPY=1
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
elif [ "$COPY" = 1 ]; then
  # The copy, without a login: curl in an empty environment, its home an empty folder (no token, no .curlrc, no
  # .netrc of this machine's), each file written beside its place and moved there once whole.
  NOHOME="$(mktemp -d)"
  echo "$FILES" | while read -r name bytes kind id; do
    [ -n "$name" ] || continue
    file_ok "$DIR/$name" "$bytes" "$kind" "$id" && continue
    env -i PATH=/usr/bin:/bin HOME="$NOHOME" curl -q -fsSL --retry 5 -A "curl" -o "$DIR/$name.part" \
      "https://huggingface.co/$REPO/resolve/$REVISION/$name"
    mv "$DIR/$name.part" "$DIR/$name"
  done
  rmdir "$NOHOME"
  how="downloaded"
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
if [ "$COPY" = 1 ]; then
  echo "copy $REPO $REVISION, pinned by the inference-proofs benchmark's workload l1-l31-8b-p512-o512" > "$DIR/SOURCE.txt"
else
  echo "meta $REPO $REVISION" > "$DIR/SOURCE.txt"
fi

step "2/4 what Hugging Face publishes for $REPO at revision $REVISION"
if [ "$OFFLINE" = 1 ]; then
  echo "skipped (--offline): the pinned hashes were not compared with the published ones in this run"
else
  TMP="$(mktemp -d)"
  trap 'rm -rf "$TMP"' EXIT
  curl -fsSL --retry 3 -A "curl" -o "$TMP/published.json" \
    "https://huggingface.co/api/models/$REPO/revision/$REVISION?blobs=true"
  # shellcheck disable=SC2046
  python3 -I - "$TMP/published.json" "$DIR" $(echo "$FILES" | awk 'NF { print $1 "=" $3 "=" $4 }') <<'PY'
import hashlib, json, os, sys

with open(sys.argv[1], encoding="utf-8") as f:
    published = {s["rfilename"]: s for s in json.load(f)["siblings"]}
for triple in sys.argv[3:]:
    name, kind, pinned = triple.split("=")
    lfs = published[name].get("lfs")
    if kind == "sha256" and not lfs:
        # A small file pinned by its SHA-256 (step 1 held it): Hugging Face lists its git blob id instead.
        with open(os.path.join(sys.argv[2], name), "rb") as f:
            data = f.read()
        got, what = published[name]["blobId"], "git blob id"
        pinned = hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()
        print(f"{name}: published {what} {got}; the file held to its pinned SHA-256: "
              + ("the same" if got == pinned else "ANOTHER"))
    else:
        if kind == "sha256":
            got, what = (lfs or {}).get("sha256"), "sha256"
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
