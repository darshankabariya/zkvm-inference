#!/usr/bin/env bash
# Packs what the rented GPU machine needs for milestone M12, part B, into one file,
# out/m12/m12-bundle.tar (ignored by git). Runs on the development machine and sends nothing anywhere.
#
#   scripts/m12-bundle.sh --baseline FOLDER [--gpt2-only]
#
#   FOLDER       a checkout of the baseline commit, the last commit of `main` before M12, in which
#                `(cd crates/sp1 && cargo build --release)` was run: its two guest program files are the
#                programs of milestones M7 and M10, which the control of M12 proves again (item 4)
#   --gpt2-only  a bundle for GPT-2 124M alone (scripts/m12-gpu-all.sh --gpt2-only): no weights file,
#                hints line or prover gas of Gemma 3 270M, and scripts/m10-setup.sh is not needed. Both
#                models' guest program files are still in it: the machine's build needs both.
#
# Prerequisites: BUILDING.md, "Set up", scripts/m1-setup.sh and scripts/m10-setup.sh (both integer
# weights files), crates/sp1 built here, and scripts/m12-runs.sh run for both models (its outputs
# out/m12/runs-gpt2.txt and out/m12/runs-gemma3.txt hold the prover gas the machine's script estimates
# with); with --gpt2-only, those of GPT-2 124M alone. Nothing may be uncommitted: the code in the
# bundle is what `git archive HEAD` gives.
#
# What is in the tar, all under m12-bundle/ and with nothing about this machine or its user (owner,
# group and times are set to zero):
#   m12-gpu-all.sh        the script the machine runs (scripts/m12-gpu-all.sh, also in repo.tar)
#   repo.tar, commit.txt  `git archive HEAD` and its commit: the code of milestone M12
#   baseline.tar, baseline-commit.txt
#                         `git archive` of the baseline commit, and that commit
#   intgpt2-guest, intgemma3-guest
#                         the guest program files of M12, which must be the recorded ones
#                         (crates/verifier/program.txt, crates/verifier-gemma3/program.txt)
#   baseline-guests/      the two guest program files of the baseline, which must be the ones its own
#                         program.txt files record
#   gpt2-int.bin, gemma3-int.bin
#                         the integer weights files of both models (with --gpt2-only, the first alone)
#   requests/             the request and the hints of the smallest proof (a synthetic model)
#   hints.lines           for every run of the machine's list, the line that the witness command
#                         prints about its hints here: the machine makes the hints again and holds
#                         them to these lines
#   gas.lines             the prover gas of each run, measured in SP1's executor here: the machine's
#                         script estimates a proof's time from it before it starts one
#   SHA256SUMS            the SHA-256 of each of these
# The weights and the hints are never tracked; this file is for the rented GPU machine. Gemma 3 270M is
# Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms): the bundle
# holds its integer weights file, a modification of the model's weights, for the machine that the one
# who runs this uses, and for no one else.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

BASELINE=69d6616ee1dc97ba6e3f56a92dd45eb7362d6438
OLD=""
MODELS=(gpt2 gemma3)
while [ "$#" -gt 0 ]; do
  case "$1" in
    --baseline) OLD="${2:-}"; shift ;;
    --gpt2-only) MODELS=(gpt2) ;;
    *) OLD=""; break ;;
  esac
  shift
done
if [ -z "$OLD" ] || [ ! -d "$OLD/crates" ]; then
  echo "usage: scripts/m12-bundle.sh --baseline FOLDER [--gpt2-only]   (a checkout of $BASELINE with crates/sp1 built)" >&2
  exit 2
fi
OLD="$(cd "$OLD" && pwd)"
require_m1_setup
[ "${#MODELS[@]}" = 1 ] || require_m10_setup

INT=target/release/intgpt2
ELF=target/elf-compilation/riscv64im-succinct-zkvm-elf/release
OUT=out/m12
DIR="$OUT/m12-bundle"

if [ -n "$(git status --porcelain)" ]; then
  echo "refused: there are uncommitted changes, and the bundle is made from HEAD" >&2
  exit 1
fi
[ "$(git -C "$OLD" rev-parse HEAD)" = "$BASELINE" ] || { echo "refused: $OLD is not at the baseline commit $BASELINE" >&2; exit 1; }
# Every guest program file against the program.txt of its own commit.
check() {  # file, text of the program.txt that records it
  [ -f "$1" ] || { echo "missing: the guest program file $1 ((cd crates/sp1 && cargo build --release) builds it)" >&2; exit 1; }
  local want got
  want="$(sed -n 's/^elf_sha256 //p' <<< "$2")"
  got="$(sha256_of "$1")"
  [ "$got" = "$want" ] || { echo "refused: $1 has sha256 $got, recorded is $want" >&2; exit 1; }
}
check "crates/guest/$ELF/intgpt2-guest" "$(cat crates/verifier/program.txt)"
check "crates/guest-gemma3/$ELF/intgemma3-guest" "$(cat crates/verifier-gemma3/program.txt)"
check "$OLD/crates/guest/$ELF/intgpt2-guest" "$(git show "$BASELINE:crates/verifier/program.txt")"
check "$OLD/crates/guest-gemma3/$ELF/intgemma3-guest" "$(git show "$BASELINE:crates/verifier-gemma3/program.txt")"
[ -x "$INT" ] || cargo build --release

rm -rf "$DIR"
mkdir -p "$DIR/requests" "$DIR/baseline-guests"
git archive --format=tar --prefix=zkvm-inference/ HEAD > "$DIR/repo.tar"
git rev-parse HEAD > "$DIR/commit.txt"
git archive --format=tar --prefix=zkvm-inference/ "$BASELINE" > "$DIR/baseline.tar"
echo "$BASELINE" > "$DIR/baseline-commit.txt"
cp scripts/m12-gpu-all.sh "$DIR/m12-gpu-all.sh"
cp "crates/guest/$ELF/intgpt2-guest" "crates/guest-gemma3/$ELF/intgemma3-guest" "$DIR/"
cp "$OLD/crates/guest/$ELF/intgpt2-guest" "$OLD/crates/guest-gemma3/$ELF/intgemma3-guest" "$DIR/baseline-guests/"
cp "$M1_WEIGHTS" "$DIR/gpt2-int.bin"
[ "${#MODELS[@]}" = 1 ] || cp "$M10_WEIGHTS" "$DIR/gemma3-int.bin"

"$INT" make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt \
  --id s0 --prompt 4 --new 5 > "$DIR/requests/smallest.txt"
"$INT" witness --weights tests/fixtures/synth-c.bin --request "$DIR/requests/smallest.txt" \
  --out "$DIR/requests/smallest.hints.bin" | grep '^hints '

# The line of the witness about the hints of every run, and the prover gas of each from the
# executor runs of scripts/m12-runs.sh.
: > "$DIR/hints.lines"
: > "$DIR/gas.lines"
TMP="$OUT/bundle-hints.bin"
for model in "${MODELS[@]}"; do
  [ "$model" = gpt2 ] && W="$M1_WEIGHTS" || W="$M10_WEIGHTS"
  batch="--request tests/requests/$model-16x16.txt"
  for i in 02 03 04 05 06 07 08; do batch="$batch --request tests/requests/$model-16x16-p$i.txt"; done
  for run in "16x16|--request tests/requests/$model-16x16.txt" "512x512|--request tests/requests/$model-512x512.txt" "8x16x16|$batch"; do
    name="${run%%|*}"
    # shellcheck disable=SC2086
    line="$("$INT" witness --weights "$W" ${run#*|} --out "$TMP" | grep '^hints values ')"
    echo "$model-$name $line" | tee -a "$DIR/hints.lines"
  done
  runs="$OUT/runs-$model.txt"
  [ -f "$runs" ] || { echo "missing: $runs (scripts/m12-runs.sh $model writes it: > $runs)" >&2; exit 1; }
  for pair in "16x16|prompt=16 reply=16 .* requests=1" "512x512|prompt=512 reply=512 .* requests=1" "8x16x16|prompt=128 reply=128 .* requests=8"; do
    gas="$(grep "^RESULT execute mode=checked ${pair#*|}\$" "$runs" | tail -1 | sed -n 's/.* gas=\([0-9]*\) .*/\1/p')"
    [ -n "$gas" ] || { echo "no prover gas of $model ${pair%%|*} in $runs" >&2; exit 1; }
    echo "$model-${pair%%|*} $gas" | tee -a "$DIR/gas.lines"
  done
done
rm -f "$TMP"

python3 -I - "$DIR" "$OUT/m12-bundle.tar" <<'PY'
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
    info.mode = 0o755 if info.name.endswith(".sh") else 0o644
    info.pax_headers = {}
    return info


with tarfile.open(out, "w", format=tarfile.USTAR_FORMAT) as tar:
    for name in names + ["SHA256SUMS"]:
        tar.add(os.path.join(folder, name), arcname="m12-bundle/" + name, filter=plain)
with tarfile.open(out) as tar:
    print("files in the bundle, with their sizes in bytes:")
    for m in tar.getmembers():
        assert m.isreg() and (m.uid, m.gid, m.uname, m.gname, m.mtime) == (0, 0, "", "", 0), m
        print(f"  {m.size:>12d}  {m.name}")
PY
echo "commit $(cat "$DIR/commit.txt"), baseline $BASELINE"
echo "wrote $OUT/m12-bundle.tar: $(wc -c < "$OUT/m12-bundle.tar" | tr -d ' ') bytes, sha256 $(sha256_of "$OUT/m12-bundle.tar")"
echo "models: ${MODELS[*]}"
echo "On the rented GPU machine: tar xf m12-bundle.tar && cd m12-bundle && bash m12-gpu-all.sh$( [ "${#MODELS[@]}" = 1 ] && echo ' --gpt2-only' )"
