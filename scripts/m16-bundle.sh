#!/usr/bin/env bash
# Packs what a rented GPU machine needs for roadmap item 13 into one file, out/m16/m16-bundle.tar (ignored by
# git). Runs on the development machine and sends nothing anywhere.
#
#   scripts/m16-bundle.sh              the bench alone
#   scripts/m16-bundle.sh --with-sp1   and the bundle of scripts/m5-bundle.sh, for SP1's smallest compressed proof
#                                      on the card: Q28 on the H200, and on the L40S the control that sets the
#                                      rented machine beside M12's third machine (model/m16_cards.py). That
#                                      bundle holds the integer weights file of GPT-2 124M and the two guest
#                                      program files, so its prerequisites are those of scripts/m5-bundle.sh
#                                      (scripts/m1-setup.sh, crates/sp1 built)
#
# Nothing may be uncommitted: the code in the bundle is what `git archive HEAD` gives. Before it packs, it runs
# scripts/m16-local.sh, the checks this machine can make of the code the card will build and of the files the
# bundle holds.
#
# A rented machine is someone else's disk, so the bundle holds what the run reads and nothing else of this
# repository (scripts/m16-paths.sh): no document, plan, record or log, and no code but the bench's and, with
# --with-sp1, that of SP1's smallest proof.
#
# What is in the tar, all under m16-bundle/ and with nothing about this machine or its user (owner, group and
# times are set to zero):
#   m16-gpu.sh        the script the machine runs (scripts/m16-gpu.sh, also in repo.tar)
#   repo.tar          `git archive HEAD` of the paths M16_BENCH_PATHS of scripts/m16-paths.sh, under
#                     zkvm-inference/
#   commit.txt        the commit the archive was made from
#   m5-bundle.tar     with --with-sp1: out/m5/m5-bundle.tar, made by scripts/m5-bundle.sh from the same commit,
#                     its repo.tar without the paths M16_M5_LEAVE_OUT of scripts/m16-paths.sh
#   SHA256SUMS        the SHA-256 of each of these
# On the machine: tar xf m16-bundle.tar && cd m16-bundle && bash m16-gpu.sh [--with-sp1]
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
source "$(dirname "${BASH_SOURCE[0]}")/m16-paths.sh"
cd "$ROOT"

WITH_SP1=0
case "${1:-}" in
  "") ;;
  --with-sp1) WITH_SP1=1 ;;
  *) echo "usage: scripts/m16-bundle.sh [--with-sp1]" >&2; exit 2 ;;
esac
if [ -n "$(git status --porcelain)" ]; then
  echo "refused: there are uncommitted changes, and the bundle is made from HEAD" >&2
  exit 1
fi

scripts/m16-local.sh

OUT="$ROOT/out/m16"
DIR="$OUT/m16-bundle"
rm -rf "$DIR"
mkdir -p "$DIR"
git archive --format=tar --prefix=zkvm-inference/ HEAD -- "${M16_BENCH_PATHS[@]}" > "$DIR/repo.tar"
git rev-parse HEAD > "$DIR/commit.txt"
cp scripts/m16-gpu.sh "$DIR/m16-gpu.sh"
if [ "$WITH_SP1" = 1 ]; then
  M5_BUNDLE_LEAVE_OUT="${M16_M5_LEAVE_OUT[*]}" scripts/m5-bundle.sh
  [ "$(tar -xOf out/m5/m5-bundle.tar m5-bundle/commit.txt)" = "$(cat "$DIR/commit.txt")" ] ||
    { echo "out/m5/m5-bundle.tar is not of this commit" >&2; exit 1; }
  cp out/m5/m5-bundle.tar "$DIR/m5-bundle.tar"
fi

# SHA256SUMS in the format of sha256sum, then the tar, as scripts/m5-bundle.sh writes them.
python3 -I - "$DIR" "$OUT/m16-bundle.tar" <<'PY'
import hashlib, os, sys, tarfile

folder, out = sys.argv[1:]
names = sorted(os.path.relpath(os.path.join(at, f), folder) for at, _, files in os.walk(folder) for f in files)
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
        tar.add(os.path.join(folder, name), arcname="m16-bundle/" + name, filter=plain)
    for m in tar.getmembers():
        print(f"  {m.size:>12d}  {m.name}")
PY
echo "commit $(cat "$DIR/commit.txt")"
echo "wrote $OUT/m16-bundle.tar: $(wc -c < "$OUT/m16-bundle.tar" | tr -d ' ') bytes," \
  "sha256 $(sha256_of "$OUT/m16-bundle.tar")"
echo "On the rented GPU machine: tar xf m16-bundle.tar && cd m16-bundle &&" \
  "bash m16-gpu.sh$([ "$WITH_SP1" = 1 ] && echo ' --with-sp1')"
