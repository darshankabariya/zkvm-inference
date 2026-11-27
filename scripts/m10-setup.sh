#!/usr/bin/env bash
# Set-up of milestone M10 (the integer Gemma 3): Python environment, download, conversion.
#
#   scripts/m10-setup.sh              everything below
#   scripts/m10-setup.sh --offline    the same without step 3, which asks Hugging Face a question
#   M10_SOURCE=google or M10_SOURCE=copy, set before either: take the model's files from that source only
#
# 1. Environment. `uv` builds convert/.venv from convert/pyproject.toml and convert/uv.lock, as
#    scripts/m1-setup.sh does, with one more package: SentencePiece, which reads the model's own
#    tokenizer file.
# 2. Download. Gemma 3 270M, into attachments/raw/gemma3/ (ignored by git). The model is Google's,
#    `google/gemma-3-270m` on Hugging Face, released under the Gemma Terms of Use
#    (https://ai.google.dev/gemma/terms) with the Gemma Prohibited Use Policy
#    (https://ai.google.dev/gemma/prohibited_use_policy). Whoever runs this script downloads the model
#    and is bound by both; the terms apply to a copy "regardless of the source that you obtained it
#    from". Neither the model nor the integer weights file made from it is ever tracked. There are two
#    sources, both held to the same pinned revision of Google's repository:
#      a. Google's repository, where the files are behind a form. The script asks for them with the
#         `hf` command of convert/.venv, which uses the login of whoever runs it (accept the form on
#         the model's page, then `convert/.venv/bin/hf auth login`). The script never reads, prints
#         or stores a token. Every file is held to what Hugging Face publishes for that repository:
#         the SHA-256 of the three large files and the git blob id of the four small ones.
#      b. If Google's repository does not hand its files out (no login on this machine, or the form
#         not accepted for the login), a copy that has no form, `unsloth/gemma-3-270m`, at the
#         revision pinned below, without a token. This is the fallback that milestone M10 needed, on
#         the owner's decision of 26 Nov 2026, and the source of every record in this repository.
#         Two of its files are Google's byte for byte, the weights (model.safetensors) and the
#         tokenizer (tokenizer.model): the SHA-256 pinned for them are the ones published for
#         Google's repository. The other files of the copy are not Google's bytes and are used as
#         follows (research/evidence/gemma3-findings.md):
#           - config.json: Google's file is made from it again (step 4);
#           - tokenizer.json and the three small tokenizer files: read by the float reference only,
#             and held to the token ids that tokenizer.model gives (step 5).
#    A file SOURCE.txt beside the files says which source they came from, and a later run keeps to it
#    unless M10_SOURCE names the other. Source a was written at milestone M11 and has not handed out a
#    file to this project: on 27 Nov 2026 its access was still pending, so what was tried of it is the
#    refusal, a file that is not the published one, and the fallback (research/runs/M11-exit-test.md).
# 3. What Hugging Face publishes. One request to its public API, without a token, for the list of files
#    of `google/gemma-3-270m` at that revision: the SHA-256 of the three large files and the git blob
#    ids of the four small ones must be the ones pinned here.
# 4. Google's config.json. From source a it is the downloaded file. From source b it is made again:
#    the copy's file without its line "unsloth_fixed" and with the `transformers_version` that
#    Google's has. Either way it must have the git blob id that Hugging Face publishes for Google's
#    file (a git blob id is the SHA-1 of "blob", the length and the bytes), so it is Google's file
#    byte for byte. It goes to attachments/raw/gemma3/ref/, a folder with links to the other files,
#    which is what the float reference loads.
# 5. Token ids. The tracked token ids of the prompts and of the calibration text must be what
#    tokenizer.model gives for the tracked texts, with the beginning-of-sequence token first, and what
#    the downloaded tokenizer.json gives.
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
# Google's own files: name, bytes, and what Hugging Face publishes for each at that revision, a SHA-256
# for the files it stores as large files and a git blob id for the others (read 26 Nov 2026;
# research/evidence/gemma3-findings.md, section G1). Step 3 asks for them again.
GOOGLE_FILES="
model.safetensors 536223056 sha256 abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5
tokenizer.model 4689074 sha256 1299c11d7cf632ef3b4e11937501358ada021bbdf7c47638d13c0ee982f2e79c
tokenizer.json 33384570 sha256 7d4046bf0505a327dd5a0abbb427ecd4fc82f99c2ceaa170bc61ecde12809b0c
config.json 1352 blob 48bf8ed00bfb682ff0d4713914e9934c85caae4f
tokenizer_config.json 1155375 blob 550423832ceb5344d2910f2a099d79da8e850686
added_tokens.json 35 blob e17bde03d42feda32d1abfca6d3b598b9a020df7
special_tokens_map.json 662 blob 1a6193244714d3d78be48666cb02cdbfac62ad86
"
# The copy's files: name, bytes, SHA-256, as served on 26 Nov 2026. The first two are Google's files.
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
WANT="${M10_SOURCE:-auto}"
case "$WANT" in auto|google|copy) ;; *) echo "M10_SOURCE: google, copy, or unset" >&2; exit 2 ;; esac
# The command that asks Google's repository. M10_HF names a stand-in, for trying this script. scripts/env.sh
# tells the Hugging Face libraries to stay offline, for the tests; this one command must reach the hub, so
# it runs without those two variables.
HF="${M10_HF:-convert/.venv/bin/hf}"
hf_online() { env -u HF_HUB_OFFLINE -u TRANSFORMERS_OFFLINE "$HF" "$@"; }

step() { printf '\n=== %s\n' "$*"; }

command -v uv >/dev/null 2>&1 || { echo "missing: uv (https://docs.astral.sh/uv/getting-started/installation/)" >&2; exit 1; }

step "1/6 Python environment convert/.venv (uv sync)"
UV_NO_PROGRESS=1 uv sync --project convert --extra float --extra gemma3 --frozen 2>&1 | scrub
"$M1_PYTHON" -I -c 'import sys, numpy, torch, transformers, tokenizers, sentencepiece
print("python", sys.version.split()[0], "numpy", numpy.__version__, "torch", torch.__version__,
      "transformers", transformers.__version__, "tokenizers", tokenizers.__version__,
      "sentencepiece", sentencepiece.__version__)'

step "2/6 Gemma 3 270M, into $GEMMA3_DIR"
mkdir -p "$GEMMA3_DIR"
# The git blob id of a file: the SHA-1 of "blob", the length and the bytes.
blob_of() {
  python3 -I -c 'import hashlib, sys
data = open(sys.argv[1], "rb").read()
print(hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest())' "$1"
}
# What a file of Google's repository must be: its size, and the SHA-256 or the git blob id published.
google_ok() {
  [ -f "$1" ] && [ "$(wc -c < "$1" | tr -d ' ')" = "$2" ] || return 1
  if [ "$3" = sha256 ]; then [ "$(sha256_of "$1")" = "$4" ]; else [ "$(blob_of "$1")" = "$4" ]; fi
}
google_complete() {
  echo "$GOOGLE_FILES" | {
    while read -r name bytes kind id; do
      [ -n "$name" ] || continue
      google_ok "$GEMMA3_DIR/$name" "$bytes" "$kind" "$id" || exit 1
    done
  }
}
# Which source. A folder that an earlier run filled says so itself. Otherwise Google's repository is
# asked for its smallest file, and its answer decides.
SOURCE="$WANT"
if [ "$SOURCE" = auto ] && [ -f "$GEMMA3_DIR/SOURCE.txt" ]; then
  SOURCE="$(sed -n '1s/ .*//p' "$GEMMA3_DIR/SOURCE.txt")"
  case "$SOURCE" in
    google|copy) echo "the files of an earlier run are from the source \"$SOURCE\" ($GEMMA3_DIR/SOURCE.txt)" ;;
    *) SOURCE=auto ;;
  esac
fi
if [ "$SOURCE" = auto ] || [ "$SOURCE" = google ]; then
  if google_complete; then
    SOURCE=google
  else
    PROBE="$(mktemp -d)"
    if hf_online download "$GOOGLE_REPO" config.json --revision "$GOOGLE_REVISION" --local-dir "$PROBE" > "$PROBE.txt" 2>&1; then
      rm -rf "$PROBE" "$PROBE.txt"
      SOURCE=google
    else
      echo "$GOOGLE_REPO did not hand out its files to this machine. What the hf command said:"
      { grep -m1 -i '^error' "$PROBE.txt" || tail -1 "$PROBE.txt"; } | sed 's/^/    /'
      rm -rf "$PROBE" "$PROBE.txt"
      echo "For Google's repository, its form must be accepted on the model's page and this machine logged in"
      echo "(convert/.venv/bin/hf auth login)."
      if [ "$SOURCE" = google ]; then echo "M10_SOURCE=google: stopping here." >&2; exit 1; fi
      echo "Taking the copy that has no form, $COPY_REPO, held to the same hashes."
      echo "The Gemma Terms of Use bind whoever runs this all the same."
      SOURCE=copy
    fi
  fi
fi
if [ "$SOURCE" = google ]; then
  echo "source: $GOOGLE_REPO at revision $GOOGLE_REVISION, with the login of whoever runs this"
  if google_complete; then
    how="already there"
  else
    # shellcheck disable=SC2046
    hf_online download "$GOOGLE_REPO" $(echo "$GOOGLE_FILES" | awk 'NF { print $1 }') \
      --revision "$GOOGLE_REVISION" --local-dir "$GEMMA3_DIR" >/dev/null
    how="downloaded"
  fi
  echo "$GOOGLE_FILES" | while read -r name bytes kind id; do
    [ -n "$name" ] || continue
    if ! google_ok "$GEMMA3_DIR/$name" "$bytes" "$kind" "$id"; then
      echo "MISMATCH: $name is not the file that Hugging Face publishes for $GOOGLE_REPO ($bytes bytes, $kind $id)" >&2
      exit 1
    fi
    printf '%-24s %10s bytes  %s %s  (%s)\n' "$name" "$bytes" "$kind" "$id" "$how"
  done
  echo "google $GOOGLE_REPO $GOOGLE_REVISION" > "$GEMMA3_DIR/SOURCE.txt"
else
  echo "source: the copy $COPY_REPO at revision $COPY_REVISION, without a token"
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
  echo "copy $COPY_REPO $COPY_REVISION" > "$GEMMA3_DIR/SOURCE.txt"
fi

step "3/6 what Hugging Face publishes for $GOOGLE_REPO at revision $GOOGLE_REVISION"
if [ "$OFFLINE" = 1 ]; then
  echo "skipped (--offline): the pinned SHA-256 of model.safetensors and tokenizer.model were not compared with the published ones in this run"
else
  TMP="$(mktemp -d)"
  trap 'rm -rf "$TMP"' EXIT
  curl -fsSL --retry 3 -A "curl" -o "$TMP/published.json" \
    "https://huggingface.co/api/models/$GOOGLE_REPO/revision/$GOOGLE_REVISION?blobs=true"
  # shellcheck disable=SC2046
  python3 -I - "$TMP/published.json" $(echo "$GOOGLE_FILES" | awk 'NF { print $1 "=" $3 "=" $4 }') <<'PY'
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

step "4/6 Google's config.json, and the folder the float reference loads"
REF="$GEMMA3_DIR/ref"
mkdir -p "$REF"
if [ "$SOURCE" = google ]; then
  cp "$GEMMA3_DIR/config.json" "$REF/config.json"
  echo "config.json: the downloaded file, git blob id $(blob_of "$REF/config.json"), sha256 $(sha256_of "$REF/config.json")"
else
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
fi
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
