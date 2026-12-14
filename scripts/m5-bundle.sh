#!/usr/bin/env bash
# Packs what the rented GPU machine needs into one file, out/m5/m5-bundle.tar (ignored by git).
# Runs on the development machine and sends nothing anywhere.
#
#   scripts/m5-bundle.sh                 the request of 16 + 16 tokens
#   scripts/m5-bundle.sh 16x16 64x64     more than one request: 16x16, 64x64 or 512x512
#   scripts/m5-bundle.sh --model gemma3 16x16 512x512
#                                        since milestone M10: the same for the integer Gemma 3
#                                        (scripts/m10-setup.sh first). --model gpt2 is the default.
#                                        Gemma 3 270M is Google's model, released under the Gemma Terms
#                                        of Use (https://ai.google.dev/gemma/terms): the bundle then holds
#                                        its integer weights file, a modification of the model's weights,
#                                        for the machine that the one who runs this uses, and for no one else
#
# Prerequisites: BUILDING.md, "Set up", and scripts/m1-setup.sh (the integer weights file). Nothing may
# be uncommitted: the code in the bundle is what `git archive HEAD` gives.
# M5_BUNDLE_LEAVE_OUT, if set, is a list of tracked paths, separated by spaces, that repo.tar leaves out
# (scripts/m16-bundle.sh sets it, from scripts/m16-paths.sh). Without it the archive is the whole tree, as it
# was for every recorded run.
# Run time: seconds once built; the request of 512 + 512 tokens takes longer (its hints are 782,698,496
# bytes, measured at milestone M3).
#
# What is in the tar, all under m5-bundle/ and with nothing about this machine or its user (owner,
# group and times are set to zero):
#   repo.tar            `git archive HEAD`: the tracked files, no history, no .git
#   commit.txt          the commit the archive was made from
#   intgpt2-guest       the guest program file, which must be the recorded one
#                       (crates/verifier/program.txt): the GPU machine builds no guest
#   intgemma3-guest     since milestone M10: the guest program file of the integer Gemma 3, which must
#                       be the one of crates/verifier-gemma3/program.txt. Both are in every bundle: the
#                       command that proves is built with both
#   gpt2-int.bin        the integer weights file of GPT-2 124M; with --model gemma3, gemma3-int.bin,
#                       that of Gemma 3 270M, in its place
#   requests/           for each request, and for the smallest proof, the request file and the hints.
#                       With --model gemma3 the hints of 512x512 are left out, 1,273,118,720 bytes:
#                       the bundle has the line that the witness command printed about them
#                       (512x512.hints.line), and the machine makes them again and holds them to it
#   SHA256SUMS          the SHA-256 of each of these
# The weights and the hints are never tracked; this file is for the rented GPU machine.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

MODEL=gpt2
if [ "${1:-}" = "--model" ]; then
  MODEL="${2:-}"
  shift 2
fi
# What names the model: its weights file, the token files its requests are made from, the synthetic
# model of the smallest proof, and the prefix of its tracked requests.
case "$MODEL" in
  gpt2)
    require_m1_setup
    W="$M1_WEIGHTS"; PROMPTS=tests/prompts/prompts.tokens.txt; LONG=tests/prompts/long.tokens.txt
    SMALL=synth-c ;;
  gemma3)
    require_m10_setup
    W="$M10_WEIGHTS"; PROMPTS=tests/prompts/gemma3.prompts.tokens.txt; LONG=tests/prompts/gemma3.long.tokens.txt
    SMALL=gemma3-synth-c ;;
  *) echo "unknown model $MODEL: gpt2 or gemma3" >&2; exit 2 ;;
esac
INT=target/release/intgpt2
GUEST=crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest
GUEST2=crates/guest-gemma3/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgemma3-guest
OUT=out/m5
DIR="$OUT/m5-bundle"

REQUESTS=("$@")
[ "${#REQUESTS[@]}" -gt 0 ] || REQUESTS=(16x16)
for r in "${REQUESTS[@]}"; do
  case "$r" in
    16x16|64x64|512x512) ;;
    *) echo "unknown request $r: 16x16, 64x64 or 512x512" >&2; exit 2 ;;
  esac
done

if [ -n "$(git status --porcelain)" ]; then
  echo "refused: there are uncommitted changes, and the bundle is made from HEAD" >&2
  exit 1
fi
for pair in "$GUEST crates/verifier/program.txt" "$GUEST2 crates/verifier-gemma3/program.txt"; do
  set -- $pair
  if [ ! -f "$1" ]; then
    echo "missing: the guest program file $1. Build it with (cd crates/sp1 && cargo build --release)" >&2
    exit 1
  fi
  WANT="$(sed -n 's/^elf_sha256 //p' "$2")"
  GOT="$(sha256_of "$1")"
  if [ "$GOT" != "$WANT" ]; then
    echo "refused: the guest program file $1 has sha256 $GOT, recorded in $2 is $WANT" >&2
    exit 1
  fi
done
[ -x "$INT" ] || cargo build --release

rm -rf "$DIR"
mkdir -p "$DIR/requests"
LEFT_OUT=()
for path in ${M5_BUNDLE_LEAVE_OUT:-}; do
  [ -n "$(git ls-files -- "$path")" ] || { echo "M5_BUNDLE_LEAVE_OUT: $path is no tracked path" >&2; exit 1; }
  LEFT_OUT+=(":(exclude)$path")
done
git archive --format=tar --prefix=zkvm-inference/ HEAD -- . ${LEFT_OUT[@]+"${LEFT_OUT[@]}"} > "$DIR/repo.tar"
[ "${#LEFT_OUT[@]}" -eq 0 ] || echo "repo.tar leaves out: ${M5_BUNDLE_LEAVE_OUT}"
git rev-parse HEAD > "$DIR/commit.txt"
cp "$GUEST" "$DIR/intgpt2-guest"
cp "$GUEST2" "$DIR/intgemma3-guest"
cp "$W" "$DIR/$MODEL-int.bin"

# The smallest proof: the checked guest on the synthetic model synth-c (gemma3-synth-c for the integer
# Gemma 3), as scripts/m5-exit-test.sh (at commit cc8f146) proved it on the CPU. Its weights file is in the repository.
"$INT" make-request --weights "tests/fixtures/$SMALL.bin" --tokens "tests/fixtures/$SMALL.tokens.txt" \
  --id s0 --prompt 4 --new 5 > "$DIR/requests/smallest.txt"
"$INT" witness --weights "tests/fixtures/$SMALL.bin" --request "$DIR/requests/smallest.txt" \
  --out "$DIR/requests/smallest.hints.bin" | grep '^hints '

for r in "${REQUESTS[@]}"; do
  n="${r%x*}"
  case "$r" in
    16x16) tokens="$PROMPTS"; id=p01 ;;
    *) tokens="$LONG"; id=long1024 ;;
  esac
  request="$DIR/requests/$r.txt"
  "$INT" make-request --weights "$W" --tokens "$tokens" --id "$id" --prompt "$n" --new "$n" > "$request"
  if [ -f "tests/requests/$MODEL-$r.txt" ] && ! cmp -s "$request" "tests/requests/$MODEL-$r.txt"; then
    echo "refused: the request made from this weights file is not the tracked tests/requests/$MODEL-$r.txt;" >&2
    echo "         this machine's weights file is not the recorded one" >&2
    exit 1
  fi
  if [ "$MODEL" = gemma3 ] && [ "$r" = 512x512 ]; then
    # Too large to carry: the line about them goes into the bundle, and the machine makes them again.
    "$INT" witness --weights "$W" --request "$request" --out "$OUT/gemma3-512x512.hints.bin" |
      grep '^hints ' | tee "$DIR/requests/$r.hints.line"
    rm -f "$OUT/gemma3-512x512.hints.bin"
  else
    "$INT" witness --weights "$W" --request "$request" --out "$DIR/requests/$r.hints.bin" | grep '^hints '
  fi
done

# SHA256SUMS in the format of sha256sum, then the tar. Python writes it, because the tar programs of
# macOS and Linux differ in how they leave out owners and extended attributes.
python3 -I - "$DIR" "$OUT/m5-bundle.tar" <<'PY'
import hashlib, os, sys, tarfile

folder, out = sys.argv[1:]
names = []
for at, _, files in os.walk(folder):
    names += [os.path.relpath(os.path.join(at, f), folder) for f in files]
names.sort()
assert not any(n.startswith(".") or "/." in n for n in names), names
with open(os.path.join(folder, "SHA256SUMS"), "w", encoding="ascii") as sums:
    for name in names:
        digest = hashlib.sha256()
        with open(os.path.join(folder, name), "rb") as f:
            while block := f.read(1 << 20):
                digest.update(block)
        sums.write(f"{digest.hexdigest()}  {name}\n")


def plain(info):
    info.uid = info.gid = 0
    info.uname = info.gname = ""
    info.mtime = 0
    info.mode = 0o644
    info.pax_headers = {}
    return info


with tarfile.open(out, "w", format=tarfile.USTAR_FORMAT) as tar:
    for name in names + ["SHA256SUMS"]:
        tar.add(os.path.join(folder, name), arcname="m5-bundle/" + name, filter=plain)
PY
echo "commit $(cat "$DIR/commit.txt")"
echo "files in the bundle, with their sizes in bytes:"
python3 -I - "$OUT/m5-bundle.tar" <<'PY'
import sys, tarfile

with tarfile.open(sys.argv[1]) as tar:
    for m in tar.getmembers():
        assert m.isreg() and (m.uid, m.gid, m.uname, m.gname, m.mtime) == (0, 0, "", "", 0), m
        print(f"  {m.size:>12d}  {m.name}")
PY
echo "wrote $OUT/m5-bundle.tar: $(wc -c < "$OUT/m5-bundle.tar" | tr -d ' ') bytes, sha256 $(sha256_of "$OUT/m5-bundle.tar")"
echo "On the rented GPU machine: tar xf m5-bundle.tar && cd m5-bundle && sha256sum -c SHA256SUMS &&"
echo "tar xf repo.tar && cd zkvm-inference && scripts/m5-gpu-setup.sh ..    (README.md, \"Set up\", M5)"
