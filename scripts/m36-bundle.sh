#!/usr/bin/env bash
# Packs what a rented card needs for milestone M36 (scripts/m36-gpu.sh) into out/m36/m36-bundle.tar, ignored by git.
# Sends nothing anywhere.
#
#   scripts/m36-bundle.sh REQUESTS      REQUESTS: a folder of request-0.txt to request-4.txt and expected.txt, whose
#                                       lines `proof K SHA256` name each request's tensor proof
#
# The code is the working folder's, the paths of scripts/m20-paths.sh and this milestone's scripts, whether committed or
# not. code.txt names the commit the folder is at, whether the paths packed differ from it, and the SHA-256 of
# repo-files.txt, which lists every file packed with its SHA-256: `scripts/m36-bundle.sh --list` prints that SHA-256 for a
# later commit, and an equal one means that the commit holds the code that ran. The guest program files are those
# crates/tensor-host's build made, the whole request's held to programs/tensor-model-guest, byte for byte.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
source "$(dirname "${BASH_SOURCE[0]}")/m20-paths.sh"
cd "$ROOT"
PATHS=("${M20_PATHS[@]}" scripts/m36-gpu.sh scripts/m36-bundle.sh scripts/install-protoc.sh)
list() {  # the files packed: tracked ones and new ones that git does not ignore
  git ls-files --cached --others --exclude-standard -- "${PATHS[@]}" | LC_ALL=C sort -u |
    while IFS= read -r f; do  # a symbolic link by the path it holds
      if [ -L "$f" ]; then echo "$(readlink "$f" | shasum -a 256 | cut -d' ' -f1)  $f"
      elif [ -f "$f" ]; then echo "$(sha256_of "$f")  $f"; fi
    done
}
if [ "${1:-}" = --list ]; then list | shasum -a 256 | cut -d' ' -f1; exit 0; fi
REQ="${1:?usage: scripts/m36-bundle.sh REQUESTS}"
OUT="$ROOT/out/m36"; DIR="$OUT/m36-bundle"
rm -rf "$DIR"; mkdir -p "$DIR/programs" "$DIR/requests"
list > "$DIR/repo-files.txt"
sed -E 's/^[0-9a-f]{64}  //' "$DIR/repo-files.txt" > "$OUT/files.txt"
python3 -I - "$OUT/files.txt" "$DIR/repo.tar" <<'PY'
import os, sys, tarfile
def plain(i):
    i.uid = i.gid = 0; i.uname = i.gname = ""; i.mtime = 0; i.mode = 0o755 if i.mode & 0o100 else 0o644
    return i
with tarfile.open(sys.argv[2], "w", format=tarfile.GNU_FORMAT, dereference=False) as tar:
    for f in open(sys.argv[1], encoding="utf-8").read().splitlines():
        tar.add(f, arcname="zkvm-inference/" + f, filter=plain, recursive=False)
PY
CHANGED="$(git status --porcelain -- "${PATHS[@]}" | wc -l | tr -d ' ')"
echo "CODE commit=$(git rev-parse HEAD) paths_changed_since=$CHANGED files=$(wc -l < "$DIR/repo-files.txt" | tr -d ' ') files_sha256=$(sha256_of "$DIR/repo-files.txt")" | tee "$DIR/code.txt"
for name in tensor-guest tensor-full-guest tensor-model-guest; do
  cp "crates/$name/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/$name" "$DIR/programs/$name"
done
cmp "$DIR/programs/tensor-model-guest" programs/tensor-model-guest
crates/tensor-host/target/release/tensor model-program | grep '^RESULT model_program ' | sed -E 's/ setup_s=[0-9.]+//' | tee "$DIR/programs.txt"
cp out/gpt2-int.bin "$DIR/"
cp "$REQ"/request-{0,1,2,3,4}.txt "$DIR/requests/"
cp "$REQ/expected.txt" "$DIR/"
cp scripts/m36-gpu.sh "$DIR/"
(cd "$DIR" && find . -type f ! -name SHA256SUMS | sed 's#^\./##' | LC_ALL=C sort | while IFS= read -r f; do echo "$(shasum -a 256 "$f" | cut -d' ' -f1)  $f"; done > "$OUT/sums" && mv "$OUT/sums" SHA256SUMS)
COPYFILE_DISABLE=1 tar -cf "$OUT/m36-bundle.tar" -C "$OUT" --uid 0 --gid 0 --uname '' --gname '' m36-bundle
echo "wrote out/m36/m36-bundle.tar: $(wc -c < "$OUT/m36-bundle.tar" | tr -d ' ') bytes, sha256 $(sha256_of "$OUT/m36-bundle.tar")"
