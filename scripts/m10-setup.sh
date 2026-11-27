#!/usr/bin/env bash
# Set-up of milestone M10 (the integer Gemma 3): Python environment, download, conversion.
#
#   scripts/m10-setup.sh              everything below
#   scripts/m10-setup.sh --offline    the same without step 3, which asks Hugging Face a question
#
# 1. Environment. `uv` builds convert/.venv from convert/pyproject.toml and convert/uv.lock, as
#    scripts/m1-setup.sh does, with one more package: SentencePiece, which reads the model's own
#    tokenizer file.
# 2. Download. Gemma 3 270M, into attachments/raw/gemma3/ (ignored by git). The model is Google's,
#    `google/gemma-3-270m` on Hugging Face, where its files are behind a form. The files are taken from
#    a copy that is not, `unsloth/gemma-3-270m`, at the revision pinned below, and every file is checked
#    against the size and SHA-256 pinned here. Anonymous; no token is sent. Two of them are Google's
#    files byte for byte, the weights (model.safetensors) and the tokenizer (tokenizer.model): the
#    SHA-256 pinned for them are the ones that Hugging Face publishes for `google/gemma-3-270m` at
#    revision 9b0cfec892e2bc2afd938c98eabe4e4a7b1e0ca1 (step 3). The other files of the copy are not
#    Google's bytes and are used as follows (research/evidence/gemma3-findings.md):
#      - config.json: Google's file is made from it again (step 4);
#      - tokenizer.json and the three small tokenizer files: read by the float reference only, and
#        held to the token ids that tokenizer.model gives (step 5).
#    The model is released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms), which
#    apply to a copy "regardless of the source that you obtained it from"; neither it nor the integer
#    weights file made from it is ever tracked.
# 3. What Hugging Face publishes. One request to its public API, without a token, for the list of files
#    of `google/gemma-3-270m` at that revision: the SHA-256 of the two files and the git blob id of
#    config.json must be the ones pinned here.
# 4. Google's config.json, made again: the copy's file without its line "unsloth_fixed" and with the
#    `transformers_version` that Google's has. The result must have the git blob id that Hugging Face
#    publishes for Google's file (a git blob id is the SHA-1 of "blob", the length and the bytes), so
#    it is Google's file byte for byte. It goes to attachments/raw/gemma3/ref/, a folder with links to
#    the other files, which is what the float reference loads.
# 5. Token ids. The tracked token ids of the prompts and of the calibration text must be what
#    tokenizer.model gives for the tracked texts, with the beginning-of-sequence token first, and what
#    the copy's tokenizer.json gives.
# 6. Conversion. convert/intgpt2/gemma3/convert.py writes the integer weights file out/gemma3-int.bin
#    (ignored by git) and prints its SHA-256, the model commitment.
#
# Needs: uv, curl, python3, and about 1.5 GB of disk and a network connection. Sizes and times of a
# recorded run: research/runs/M10-exit-test.md. Nothing here needs sudo, and nothing is installed
# outside this checkout except uv's own cache.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

GOOGLE_REPO=google/gemma-3-270m
GOOGLE_REVISION=9b0cfec892e2bc2afd938c98eabe4e4a7b1e0ca1
GOOGLE_CONFIG_BLOB=48bf8ed00bfb682ff0d4713914e9934c85caae4f
GOOGLE_CONFIG_SHA256=8983343e5bfbf8e336d222a522a1d781443491e9de2d081b8856f8fd26ab6046
GOOGLE_TRANSFORMERS_VERSION=4.55.0.dev0
COPY_REPO=unsloth/gemma-3-270m
COPY_REVISION=edcf1fe394ee1168e7c5538afd104cfb1f7947e6
BASE="https://huggingface.co/$COPY_REPO/resolve/$COPY_REVISION"
# name, bytes, SHA-256: as served on 26 Nov 2026. The first two are Google's files.
FILES="
model.safetensors 536223056 abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5
tokenizer.model 4689074 1299c11d7cf632ef3b4e11937501358ada021bbdf7c47638d13c0ee982f2e79c
config.json 1372 7944b2cf8a011545b92c9158afef2cb681b076cace2e78eab350ec604a50ad82
tokenizer.json 33384568 4667f2089529e8e7657cfb6d1c19910ae71ff5f28aa7ab2ff2763330affad795
tokenizer_config.json 1155346 1233befa02fc7be3a6504c5ad20161f2f2b64009d232c3f6ba39e52afaaa0f76
added_tokens.json 35 50b2f405ba56a26d4913fd772089992252d7f942123cc0a034d96424221ba946
special_tokens_map.json 662 2f7b0adf4fb469770bb1490e3e35df87b1dc578246c5e7e6fc76ecf33213a397
"

OFFLINE=0
[ "${1:-}" = "--offline" ] && OFFLINE=1

step() { printf '\n=== %s\n' "$*"; }

command -v uv >/dev/null 2>&1 || { echo "missing: uv (https://docs.astral.sh/uv/getting-started/installation/)" >&2; exit 1; }

step "1/6 Python environment convert/.venv (uv sync)"
UV_NO_PROGRESS=1 uv sync --project convert --extra float --extra gemma3 --frozen 2>&1 | scrub
"$M1_PYTHON" -I -c 'import sys, numpy, torch, transformers, tokenizers, sentencepiece
print("python", sys.version.split()[0], "numpy", numpy.__version__, "torch", torch.__version__,
      "transformers", transformers.__version__, "tokenizers", tokenizers.__version__,
      "sentencepiece", sentencepiece.__version__)'

step "2/6 Gemma 3 270M, from $COPY_REPO at revision $COPY_REVISION, into $GEMMA3_DIR"
mkdir -p "$GEMMA3_DIR"
echo "$FILES" | while read -r name bytes sha; do
  [ -n "$name" ] || continue
  dst="$GEMMA3_DIR/$name"
  if [ -f "$dst" ] && [ "$(sha256_of "$dst")" = "$sha" ]; then
    how="already there"
  else
    curl -fsSL --retry 3 -A "curl" -o "$dst.part" "$BASE/$name"
    mv "$dst.part" "$dst"
    how="downloaded"
  fi
  got_sha="$(sha256_of "$dst")"
  got_bytes="$(wc -c < "$dst" | tr -d ' ')"
  if [ "$got_sha" != "$sha" ] || [ "$got_bytes" != "$bytes" ]; then
    echo "MISMATCH: $name has $got_bytes bytes, SHA-256 $got_sha; expected $bytes bytes, $sha" >&2
    exit 1
  fi
  printf '%-24s %10s bytes  sha256 %s  (%s)\n' "$name" "$got_bytes" "$got_sha" "$how"
done

step "3/6 what Hugging Face publishes for $GOOGLE_REPO at revision $GOOGLE_REVISION"
if [ "$OFFLINE" = 1 ]; then
  echo "skipped (--offline): the pinned SHA-256 of model.safetensors and tokenizer.model were not compared with the published ones in this run"
else
  TMP="$(mktemp -d)"
  trap 'rm -rf "$TMP"' EXIT
  curl -fsSL --retry 3 -A "curl" -o "$TMP/published.json" \
    "https://huggingface.co/api/models/$GOOGLE_REPO/revision/$GOOGLE_REVISION?blobs=true"
  python3 -I - "$TMP/published.json" "$GOOGLE_CONFIG_BLOB" $(echo "$FILES" | head -3 | awk 'NF { print $1 "=" $3 }') <<'PY'
import json, sys

with open(sys.argv[1], encoding="utf-8") as f:
    published = {s["rfilename"]: s for s in json.load(f)["siblings"]}
for pair in sys.argv[3:]:
    name, sha = pair.split("=")
    got = (published[name].get("lfs") or {}).get("sha256")
    print(f"{name}: published sha256 {got}; pinned here: " + ("the same" if got == sha else "ANOTHER"))
    if got != sha:
        sys.exit(f"MISMATCH: {name} is not the file that Hugging Face publishes for the model")
blob = published["config.json"]["blobId"]
print(f"config.json: published git blob id {blob}; pinned here: " + ("the same" if blob == sys.argv[2] else "ANOTHER"))
if blob != sys.argv[2]:
    sys.exit("MISMATCH: the published config.json is not the one this script makes again")
PY
fi

step "4/6 Google's config.json, made again from the copy's, and the folder the float reference loads"
REF="$GEMMA3_DIR/ref"
mkdir -p "$REF"
python3 -I - "$GEMMA3_DIR/config.json" "$REF/config.json" "$GOOGLE_TRANSFORMERS_VERSION" "$GOOGLE_CONFIG_BLOB" <<'PY'
import hashlib, re, sys

src, dst, version, want = sys.argv[1:]
text = open(src, encoding="utf-8").read()
line = '  "unsloth_fixed": true,\n'
if text.count(line) != 1:
    sys.exit("MISMATCH: the copy's config.json has no line \"unsloth_fixed\"")
text, n = re.subn(r'"transformers_version": "[^"]*"', f'"transformers_version": "{version}"', text.replace(line, ""))
if n != 1:
    sys.exit("MISMATCH: the copy's config.json has no transformers_version")
data = text.encode("utf-8")
blob = hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()
print(f"config.json made again: {len(data)} bytes, git blob id {blob}, sha256 {hashlib.sha256(data).hexdigest()}")
if blob != want:
    sys.exit(f"MISMATCH: the git blob id published for Google's config.json is {want}")
print("IDENTICAL: it has the git blob id that Hugging Face publishes for Google's config.json")
with open(dst, "wb") as f:
    f.write(data)
PY
[ "$(sha256_of "$REF/config.json")" = "$GOOGLE_CONFIG_SHA256" ] || { echo "MISMATCH: $REF/config.json" >&2; exit 1; }
for name in model.safetensors tokenizer.model tokenizer.json tokenizer_config.json added_tokens.json special_tokens_map.json; do
  ln -sf "../$name" "$REF/$name"
done

step "5/6 the tracked token ids are what the model's tokenizer gives"
for pair in "tests/prompts/prompts.json tests/prompts/gemma3.prompts.tokens.txt" \
            "convert/calibration/calibration.json convert/calibration/gemma3.calibration.tokens.txt"; do
  set -- $pair
  "$M1_PYTHON" -I -m intgpt2.gemma3.tokens check --tokenizer-model "$GEMMA3_DIR/tokenizer.model" \
    --tokenizer-json "$GEMMA3_DIR/tokenizer.json" --text "$1" --out "$2"
done
"$M1_PYTHON" -I -m intgpt2.gemma3.tokens long --tokens tests/prompts/gemma3.prompts.tokens.txt \
  --out tests/prompts/gemma3.long.tokens.txt --check

step "6/6 conversion to the integer weights file $M10_WEIGHTS"
mkdir -p out
"$M1_PYTHON" -I -m intgpt2.gemma3.convert --model "$GEMMA3_DIR/model.safetensors" --config "$REF/config.json" \
  --calibration convert/calibration/gemma3.calibration.tokens.txt --out "$M10_WEIGHTS" --report out/gemma3-convert-report.json

recorded="$(sed -n 's/^commitment //p' tests/expected/gemma3-int.digests.txt)"
if [ "$(sha256_of "$M10_WEIGHTS")" = "$recorded" ]; then
  echo "the commitment equals the one recorded in tests/expected/gemma3-int.digests.txt"
else
  echo "NOTE: the commitment differs from the one recorded in tests/expected/gemma3-int.digests.txt ($recorded)."
  echo "      The converter uses floating point (SPEC-0004, section 8); the tests then compare the two"
  echo "      implementations on this file, and skip the comparison with the recorded digests."
fi

step "what is on disk now (du counts in powers of 1024)"
du -sh convert/.venv "$GEMMA3_DIR"
wc -c "$M10_WEIGHTS"

printf '\nM10 SET-UP DONE (wall time of this script: %d s)\n' "$SECONDS"
