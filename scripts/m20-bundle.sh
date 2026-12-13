#!/usr/bin/env bash
# Packs what a rented GPU machine needs for roadmap items 14 and 15 (milestones M20 and M21) into one file,
# out/m20/m20-bundle.tar (ignored by git). Runs on the development machine and sends nothing anywhere.
#
#   scripts/m20-bundle.sh
#
# Prerequisites: those of scripts/m5-bundle.sh, whose bundle this one holds (scripts/m1-setup.sh, for the integer
# weights file of GPT-2 124M, and crates/sp1 built, for the two recorded guest program files); crates/tensor-host is
# built here, with its three guest programs. Nothing may be uncommitted: the code in the bundle is what `git archive
# HEAD` gives, and the guest programs are built from it. Before it packs, it runs scripts/m20-local.sh, the checks
# this machine can make of the code the card will build and of the files the bundle holds; then it rehearses the
# machine's build from the archive alone, offline, in out/m20/rehearsal/ (a few minutes: nothing is reused).
#
# A rented machine is someone else's disk, so the bundle holds what the run reads and nothing else of this
# repository (scripts/m20-paths.sh): no document, plan, record or log, and no code but what the card's run and SP1's
# smallest proof build.
#
# What is in the tar, all under m20-bundle/ and with nothing about this machine or its user (owner, group and
# times are set to zero):
#   m20-gpu.sh     the script the machine runs (scripts/m20-gpu.sh, also in repo.tar)
#   m32-gpu.sh     the script of milestone M32's run of three models (scripts/m32-gpu.sh, also in repo.tar)
#   m34-gpu.sh     the script of milestone M34's run of GPT-2 124M (scripts/m34-gpu.sh, also in repo.tar)
#   repo.tar       `git archive HEAD` of the paths M20_PATHS of scripts/m20-paths.sh, under zkvm-inference/
#   commit.txt     the commit the archive was made from
#   programs/      the three guest program files that crates/tensor-host's build makes from this commit:
#                  tensor-guest, tensor-full-guest and tensor-model-guest. The machine builds no guest program: SP1's
#                  build is told to skip it (SP1_SKIP_PROGRAM_BUILD) and reads these
#   programs.txt   a line `file NAME SHA256` for each, then the line `RESULT model_program` that `tensor
#                  model-program` prints here: the size, the SHA-256 and the verifying key's hash of the whole
#                  request's verifier, which the machine's build must print again
#   m5-bundle.tar  out/m5/m5-bundle.tar, made by scripts/m5-bundle.sh from the same commit, its repo.tar without the
#                  paths M20_M5_LEAVE_OUT of scripts/m20-paths.sh: SP1's set-up, the control, and the integer weights
#                  file of GPT-2 124M, which the run proves the request with
#   SHA256SUMS     the SHA-256 of each of these
# On the machine: tar xf m20-bundle.tar && cd m20-bundle && bash m20-gpu.sh
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
source "$(dirname "${BASH_SOURCE[0]}")/m20-paths.sh"
cd "$ROOT"

[ "$#" -eq 0 ] || { echo "usage: scripts/m20-bundle.sh" >&2; exit 2; }
if [ -n "$(git status --porcelain)" ]; then
  echo "refused: there are uncommitted changes, and the bundle is made from HEAD" >&2
  exit 1
fi

scripts/m20-local.sh

OUT="$ROOT/out/m20"
DIR="$OUT/m20-bundle"
rm -rf "$DIR"
mkdir -p "$DIR/programs"
git archive --format=tar --prefix=zkvm-inference/ HEAD -- "${M20_PATHS[@]}" > "$DIR/repo.tar"
git rev-parse HEAD > "$DIR/commit.txt"
cp scripts/m20-gpu.sh "$DIR/m20-gpu.sh"
cp scripts/m32-gpu.sh "$DIR/m32-gpu.sh"
cp scripts/m34-gpu.sh "$DIR/m34-gpu.sh"

# The three guest programs, as crates/tensor-host's build makes them from this commit (it builds them again when
# their code changed), and the line of the whole request's verifier without the time of SP1's set-up (`setup_s`,
# printed since milestone M28), which differs from one run to the next.
(cd crates/tensor-host && cargo build --release --locked)
for name in tensor-guest tensor-full-guest tensor-model-guest; do
  file="crates/$name/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/$name"
  cp "$file" "$DIR/programs/$name"
  echo "file $name $(sha256_of "$file")" >> "$DIR/programs.txt"
done
crates/tensor-host/target/release/tensor model-program | grep '^RESULT model_program ' | sed -E 's/ setup_s=[0-9.]+//' \
  >> "$DIR/programs.txt"
cat "$DIR/programs.txt"

# The machine's build (step 3 of scripts/m20-gpu.sh), rehearsed from the archive alone, offline: cargo reads every
# manifest a build reaches and refuses one that declares a file the archive lacks, which the stand-ins of
# tests/m20/test_scripts.py cannot show (the build of M21's first run, 8 Dec 2026, stopped there). The host's build of
# the card's passes (the feature card-host) stands for the card's, which needs NVIDIA's compiler; crates/tensor-card's
# tests are built, not run (scripts/m20-local.sh runs them); the build must print the bundle's line of the whole
# request's verifier, as the machine's must. As there, cargo's target folders are the crates' own: SP1's build reads
# the guest program files from the target folder cargo gives each guest, which CARGO_TARGET_DIR would move.
REH="$OUT/rehearsal"
unset CARGO_TARGET_DIR CARGO_BUILD_TARGET_DIR
rm -rf "$REH"
mkdir -p "$REH"
tar -xf "$DIR/repo.tar" -C "$REH"
for name in tensor-guest tensor-full-guest tensor-model-guest; do
  dir="$REH/zkvm-inference/crates/$name/target/elf-compilation/riscv64im-succinct-zkvm-elf/release"
  mkdir -p "$dir"
  cp "$DIR/programs/$name" "$dir/$name"
done
( cd "$REH/zkvm-inference/crates/tensor-host" && SP1_SKIP_PROGRAM_BUILD=true \
    cargo build --release --locked --offline --features card-host ) > "$REH/build.txt" 2>&1 ||
  { tail -30 "$REH/build.txt" >&2; echo "refused: crates/tensor-host does not build from the archive alone" >&2; exit 1; }
( cd "$REH/zkvm-inference/crates/tensor-card" && \
    cargo test --release --locked --offline --no-run ) >> "$REH/build.txt" 2>&1 ||
  { tail -30 "$REH/build.txt" >&2; echo "refused: crates/tensor-card's tests do not build from the archive alone" >&2; exit 1; }
"$REH/zkvm-inference/crates/tensor-host/target/release/tensor" model-program | grep '^RESULT model_program ' |
  sed -E 's/ setup_s=[0-9.]+//' > "$REH/model-program.txt"
grep -qxF "$(cat "$REH/model-program.txt")" "$DIR/programs.txt" ||
  { echo "refused: the archive's build prints another line of the whole request's verifier than programs.txt" >&2; exit 1; }
echo "REHEARSED: crates/tensor-host and crates/tensor-card's tests build from the archive alone, offline, and the"
echo "  build prints the bundle's line of the whole request's verifier"

M5_BUNDLE_LEAVE_OUT="${M20_M5_LEAVE_OUT[*]}" scripts/m5-bundle.sh
[ "$(tar -xOf out/m5/m5-bundle.tar m5-bundle/commit.txt)" = "$(cat "$DIR/commit.txt")" ] ||
  { echo "out/m5/m5-bundle.tar is not of this commit" >&2; exit 1; }
cp out/m5/m5-bundle.tar "$DIR/m5-bundle.tar"

# SHA256SUMS in the format of sha256sum, then the tar, as scripts/m5-bundle.sh writes them.
python3 -I - "$DIR" "$OUT/m20-bundle.tar" <<'PY'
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
        tar.add(os.path.join(folder, name), arcname="m20-bundle/" + name, filter=plain)
    for m in tar.getmembers():
        print(f"  {m.size:>12d}  {m.name}")
PY
echo "commit $(cat "$DIR/commit.txt")"
echo "wrote $OUT/m20-bundle.tar: $(wc -c < "$OUT/m20-bundle.tar" | tr -d ' ') bytes," \
  "sha256 $(sha256_of "$OUT/m20-bundle.tar")"
echo "On the rented GPU machine: tar xf m20-bundle.tar && cd m20-bundle && bash m20-gpu.sh"
