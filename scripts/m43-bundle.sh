#!/usr/bin/env bash
# Packs what a rented card needs for milestone M43 (scripts/m43-gpu.sh) into out/m43/m43-bundle.tar, ignored by git.
# Sends nothing anywhere.
#
#   scripts/m43-bundle.sh M42PROOFS GPT2PROOFS GPT2REQUESTS
#       M42PROOFS: the file m42-proofs.txt of milestone M42's run on one H200; GPT2PROOFS: that run's m40-proofs.txt, the
#       proofs of its sessions of GPT-2 124M (scripts/m40-session.sh); GPT2REQUESTS: a folder of request-0.txt to
#       request-4.txt, milestone M35's five requests of GPT-2 124M, which those sessions proved
#   scripts/m43-bundle.sh --list        the SHA-256 of the list of the code's files, as code.txt gives it
#
# The code is the working folder's: the paths of scripts/m20-paths.sh, milestone M43's scripts, Llama 3.1 8B's
# description and the five requests of milestone M42's session, whether committed or not. code.txt names the commit the
# folder is at, whether the paths packed differ from it, and the SHA-256 of repo-files.txt, which lists every file
# packed with its SHA-256: `scripts/m43-bundle.sh --list` prints that SHA-256 for a later commit, and an equal one means
# that the commit holds the code that ran. The guest program files are those crates/tensor-host's build made, the whole
# request's held to programs/tensor-model-guest, byte for byte. plan.txt is the line RUN8B of model/m43_plan.py: the
# setting and the bytes the census is held to. reference.txt holds the SHA-256 of milestone M42's five tensor proofs and
# claims of Llama 3.1 8B (the lines PROOF size=full of M42PROOFS), which each proof of its session must equal;
# reference-gpt2.txt those of GPT-2 124M's five (the lines PROOF of GPT2PROOFS), and requests-gpt2/ its five requests.
#
# The two models' integer weights files (Llama 3.1 8B's milestone M31's) and the trees of their R saved beside them are
# not in the bundle: the machine downloads them from the addresses the operator writes on it (scripts/m43-gpu.sh, step
# 2), and the bundle holds their SHA-256s (weights-8b.sha256, weights-gpt2.sha256) and sizes (weights-8b.bytes,
# weights-gpt2.bytes), from the laptop's out/llama3-8b-int.bin, out/gpt2-int.bin and the files .r beside them, the
# weights those of the records and each tree's header that of the record's R. Llama 3.1 8B is Meta's model, released
# under Meta's Llama 3.1 Community License Agreement; whoever runs scripts/m30-setup.sh is bound by it. No token goes to
# the machine.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
source "$(dirname "${BASH_SOURCE[0]}")/m20-paths.sh"
cd "$ROOT"
W8_SHA=b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358   # M31's weights file
R8=b0ea893c58b3b73517b10d185cb02849cf8995072d5b0a70061dcd618c34a73a       # M31's R
W2_SHA=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a   # GPT-2 124M's weights file (M37-general.md)
R2=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777       # its R
REQUESTS=(tests/requests/llama3-8b-512x512.txt tests/requests/llama3-8b-512x512-w128.txt
  tests/requests/llama3-8b-512x512-w256.txt tests/requests/llama3-8b-512x512-w384.txt
  tests/requests/llama3-8b-512x512-w512.txt)
PATHS=("${M20_PATHS[@]}" scripts/m43-gpu.sh scripts/m43-session.sh scripts/m43-bundle.sh scripts/install-protoc.sh
  descriptions/llama-3.1-8b.txt descriptions/gpt2-124m.txt "${REQUESTS[@]}")
list() {  # the files packed: tracked ones and new ones that git does not ignore
  git ls-files --cached --others --exclude-standard -- "${PATHS[@]}" | LC_ALL=C sort -u |
    while IFS= read -r f; do  # a symbolic link by the path it holds
      if [ -L "$f" ]; then echo "$(readlink "$f" | shasum -a 256 | cut -d' ' -f1)  $f"
      elif [ -f "$f" ]; then echo "$(sha256_of "$f")  $f"; fi
    done
}
if [ "$#" = 1 ] && [ "$1" = --list ]; then list | shasum -a 256 | cut -d' ' -f1; exit 0; fi
case "$#:${1:-}" in
  3:-*) echo "usage: scripts/m43-bundle.sh M42PROOFS GPT2PROOFS GPT2REQUESTS | --list" >&2; exit 2 ;;
  3:*) ;;
  *) echo "usage: scripts/m43-bundle.sh M42PROOFS GPT2PROOFS GPT2REQUESTS | --list" >&2; exit 2 ;;
esac
M42="$1" GPT2="$2" REQ2="$3"
[ -f "$M42" ] || { echo "no $M42" >&2; exit 1; }
[ -f "$GPT2" ] || { echo "no $GPT2" >&2; exit 1; }
for f in "${REQUESTS[@]}"; do
  [ -f "$f" ] || { echo "no $f" >&2; exit 1; }
  grep -qx "commitment $W8_SHA" "$f" || { echo "$f is not a request to M31's weights file" >&2; exit 1; }
done
for k in 0 1 2 3 4; do
  [ -f "$REQ2/request-$k.txt" ] || { echo "no $REQ2/request-$k.txt" >&2; exit 1; }
  grep -qx "commitment $W2_SHA" "$REQ2/request-$k.txt" || { echo "$REQ2/request-$k.txt is not a request to GPT-2 124M's weights file" >&2; exit 1; }
done
for f in out/llama3-8b-int.bin out/llama3-8b-int.bin.r out/gpt2-int.bin out/gpt2-int.bin.r crates/tensor-host/target/release/tensor; do
  [ -f "$f" ] || { echo "no $f: scripts/m1-setup.sh, scripts/m30-setup.sh, tensor model-root and the build of crates/tensor-host make it" >&2; exit 1; }
done
OUT="$ROOT/out/m43"; DIR="$OUT/m43-bundle"
rm -rf "$DIR"; mkdir -p "$DIR/programs" "$DIR/requests-gpt2"
# M42's five tensor proofs and claims, the reference: a line a request, in the session's order.
awk '$1 == "PROOF" && $2 == "size=full" { for (i = 3; i <= NF; i++) { split($i, kv, "="); v[kv[1]] = kv[2] }
       if (v["sha256"] !~ /^[0-9a-f]{64}$/ || v["claim_sha256"] !~ /^[0-9a-f]{64}$/) exit 1
       print "REFERENCE request=" v["request"] " proof_sha256=" v["sha256"] " claim_sha256=" v["claim_sha256"] " of=M42" }' "$M42" > "$DIR/reference.txt"
[ "$(awk '{ print $2 }' "$DIR/reference.txt" | paste -sd' ' -)" = "request=0 request=1 request=2 request=3 request=4" ] ||
  { echo "$M42 does not give M42's five full proofs, requests 0 to 4 in order" >&2; exit 1; }
# The five tensor proofs and claims of M42's sessions of GPT-2 124M, the reference of its session.
awk '$1 == "PROOF" && $2 ~ /^request=/ { for (i = 2; i <= NF; i++) { split($i, kv, "="); v[kv[1]] = kv[2] }
       if (v["sha256"] !~ /^[0-9a-f]{64}$/ || v["claim_sha256"] !~ /^[0-9a-f]{64}$/) exit 1
       print "REFERENCE request=" v["request"] " proof_sha256=" v["sha256"] " claim_sha256=" v["claim_sha256"] " of=M42" }' "$GPT2" > "$DIR/reference-gpt2.txt"
[ "$(awk '{ print $2 }' "$DIR/reference-gpt2.txt" | paste -sd' ' -)" = "request=0 request=1 request=2 request=3 request=4" ] ||
  { echo "$GPT2 does not give the five proofs of GPT-2 124M, requests 0 to 4 in order" >&2; exit 1; }
cp "$REQ2"/request-{0,1,2,3,4}.txt "$DIR/requests-gpt2/"
python3 -I model/m43_plan.py | grep '^RUN8B ' > "$DIR/plan.txt" || { echo "model/m43_plan.py printed no line RUN8B" >&2; exit 1; }
[ "$(wc -l < "$DIR/plan.txt" | tr -d ' ')" = 1 ] || { echo "model/m43_plan.py printed more than one line RUN8B" >&2; exit 1; }
list > "$DIR/repo-files.txt"
sed -E 's/^[0-9a-f]{64}  //' "$DIR/repo-files.txt" > "$OUT/files.txt"
python3 -I - "$OUT/files.txt" "$DIR/repo.tar" <<'PY'
import sys, tarfile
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
cp scripts/m43-gpu.sh "$DIR/"
# Llama 3.1 8B's two files, downloaded by the machine: their SHA-256s and sizes, the weights M31's.
W="$(sha256_of out/llama3-8b-int.bin)"
[ "$W" = "$W8_SHA" ] || { echo "out/llama3-8b-int.bin is not M31's weights file (SHA-256 $W)" >&2; exit 1; }
# The saved tree's header (crates/tensor/model-prove/src/rstream.rs, save): its magic, then the SHA-256 of the weights
# file and of the description it was saved for, then its root, R, as SP1's eight words in little-endian bytes.
python3 -I - out/llama3-8b-int.bin.r "$W8_SHA" "$(sha256_of descriptions/llama-3.1-8b.txt)" "$R8" <<'PY'
import sys
path, w, d, r = sys.argv[1:]
with open(path, "rb") as f:
    h = f.read(104)
if h[:8] != b"zkvmR\x00\x01\x00" or (h[8:40].hex(), h[40:72].hex(), h[72:104].hex()) != (w, d, r):
    sys.exit(f"{path}: not the tree of M31's R, saved for its weights file and Llama 3.1 8B's description")
PY
printf '%s  llama3-8b-int.bin\n%s  llama3-8b-int.bin.r\n' "$W" "$(sha256_of out/llama3-8b-int.bin.r)" > "$DIR/weights-8b.sha256"
printf '%s llama3-8b-int.bin\n%s llama3-8b-int.bin.r\n' "$(wc -c < out/llama3-8b-int.bin | tr -d ' ')" \
  "$(wc -c < out/llama3-8b-int.bin.r | tr -d ' ')" > "$DIR/weights-8b.bytes"
# GPT-2 124M's two files, the same way: the weights M37's record's, the tree's header that of its R.
W="$(sha256_of out/gpt2-int.bin)"
[ "$W" = "$W2_SHA" ] || { echo "out/gpt2-int.bin is not GPT-2 124M's weights file of the records (SHA-256 $W)" >&2; exit 1; }
python3 -I - out/gpt2-int.bin.r "$W2_SHA" "$(sha256_of descriptions/gpt2-124m.txt)" "$R2" <<'PY'
import sys
path, w, d, r = sys.argv[1:]
with open(path, "rb") as f:
    h = f.read(104)
if h[:8] != b"zkvmR\x00\x01\x00" or (h[8:40].hex(), h[40:72].hex(), h[72:104].hex()) != (w, d, r):
    sys.exit(f"{path}: not the tree of GPT-2 124M's R, saved for its weights file and its description")
PY
printf '%s  gpt2-int.bin\n%s  gpt2-int.bin.r\n' "$W" "$(sha256_of out/gpt2-int.bin.r)" > "$DIR/weights-gpt2.sha256"
printf '%s gpt2-int.bin\n%s gpt2-int.bin.r\n' "$(wc -c < out/gpt2-int.bin | tr -d ' ')" \
  "$(wc -c < out/gpt2-int.bin.r | tr -d ' ')" > "$DIR/weights-gpt2.bytes"
(cd "$DIR" && find . -type f ! -name SHA256SUMS | sed 's#^\./##' | LC_ALL=C sort | while IFS= read -r f; do echo "$(shasum -a 256 "$f" | cut -d' ' -f1)  $f"; done > "$OUT/sums" && mv "$OUT/sums" SHA256SUMS)
COPYFILE_DISABLE=1 tar -cf "$OUT/m43-bundle.tar" -C "$OUT" --uid 0 --gid 0 --uname '' --gname '' m43-bundle
echo "wrote out/m43/m43-bundle.tar: $(wc -c < "$OUT/m43-bundle.tar" | tr -d ' ') bytes, sha256 $(sha256_of "$OUT/m43-bundle.tar")"
for m in 8b gpt2; do
  while read -r s f; do
    echo "WEIGHTS model=$m file=out/$f bytes=$(wc -c < "out/$f" | tr -d ' ') sha256=$s (downloaded by the machine to weights-$m/$f)"
  done < "$DIR/weights-$m.sha256"
done
