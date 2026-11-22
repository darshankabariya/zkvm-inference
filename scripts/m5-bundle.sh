#!/usr/bin/env bash
# Packs what the rented GPU machine needs into one file, out/m5/m5-bundle.tar (ignored by git).
# Runs on the development machine and sends nothing anywhere.
#
#   scripts/m5-bundle.sh                 the request of 16 + 16 tokens
#   scripts/m5-bundle.sh 16x16 64x64     more than one request: 16x16, 64x64 or 512x512
#
# Prerequisites: README.md, "Set up", and scripts/m1-setup.sh (the integer weights file). Nothing may
# be uncommitted: the code in the bundle is what `git archive HEAD` gives.
# Run time: seconds once built; the request of 512 + 512 tokens takes longer (its hints are 782,698,496
# bytes, measured at milestone M3).
#
# What is in the tar, all under m5-bundle/ and with nothing about this machine or its user (owner,
# group and times are set to zero):
#   repo.tar            `git archive HEAD`: the tracked files, no history, no .git
#   commit.txt          the commit the archive was made from
#   intgpt2-guest       the guest program file, which must be the recorded one
#                       (crates/verifier/program.txt): the GPU machine builds no guest
#   gpt2-int.bin        the integer weights file of GPT-2 124M
#   requests/           for each request, and for the smallest proof, the request file and the hints
#   SHA256SUMS          the SHA-256 of each of these
# GPT-2's weights and the hints are never tracked; this file is for the person's own machines.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_m1_setup

W="$M1_WEIGHTS"
INT=target/release/intgpt2
GUEST=crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest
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
if [ ! -f "$GUEST" ]; then
  echo "missing: the guest program file. Build it with (cd crates/sp1 && cargo build --release)" >&2
  exit 1
fi
WANT="$(sed -n 's/^elf_sha256 //p' crates/verifier/program.txt)"
GOT="$(sha256_of "$GUEST")"
if [ "$GOT" != "$WANT" ]; then
  echo "refused: the guest program file has sha256 $GOT, recorded is $WANT" >&2
  exit 1
fi
[ -x "$INT" ] || cargo build --release

rm -rf "$DIR"
mkdir -p "$DIR/requests"
git archive --format=tar --prefix=zkvm-inference/ HEAD > "$DIR/repo.tar"
git rev-parse HEAD > "$DIR/commit.txt"
cp "$GUEST" "$DIR/intgpt2-guest"
cp "$W" "$DIR/gpt2-int.bin"

# The smallest proof: the checked guest on the synthetic model synth-c, as scripts/m5-exit-test.sh
# proves it on the CPU. Its weights file is in the repository.
"$INT" make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt \
  --id s0 --prompt 4 --new 5 > "$DIR/requests/smallest.txt"
"$INT" witness --weights tests/fixtures/synth-c.bin --request "$DIR/requests/smallest.txt" \
  --out "$DIR/requests/smallest.hints.bin" | grep '^hints '

for r in "${REQUESTS[@]}"; do
  n="${r%x*}"
  case "$r" in
    16x16) tokens=tests/prompts/prompts.tokens.txt; id=p01 ;;
    *) tokens=tests/prompts/long.tokens.txt; id=long1024 ;;
  esac
  request="$DIR/requests/$r.txt"
  "$INT" make-request --weights "$W" --tokens "$tokens" --id "$id" --prompt "$n" --new "$n" > "$request"
  if [ -f "tests/requests/gpt2-$r.txt" ] && ! cmp -s "$request" "tests/requests/gpt2-$r.txt"; then
    echo "refused: the request made from this weights file is not the tracked tests/requests/gpt2-$r.txt;" >&2
    echo "         this machine's weights file is not the recorded one" >&2
    exit 1
  fi
  "$INT" witness --weights "$W" --request "$request" --out "$DIR/requests/$r.hints.bin" | grep '^hints '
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
