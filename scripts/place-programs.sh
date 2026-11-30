#!/usr/bin/env bash
# The two guest programs of programs/ (programs/README.md): check each against its verifier's program.txt and
# put it where the build of crates/sp1 reads it, so that crates/sp1 builds with SP1_SKIP_PROGRAM_BUILD=true on a
# machine without SP1's toolchain.
#
#   scripts/place-programs.sh           check both files, then copy each to crates/<guest>/target/elf-compilation/...
#   scripts/place-programs.sh --check   check both files only; copy nothing
#
# A file is accepted when its size and SHA-256 are the elf_bytes and elf_sha256 lines of its program.txt
# (crates/verifier/program.txt, crates/verifier-gemma3/program.txt). Exits non-zero, with a line REFUSED, if
# either is not. Then, to build without the toolchain:
#
#   SP1_SKIP_PROGRAM_BUILD=true cargo build --release --locked --manifest-path crates/sp1/Cargo.toml --features cuda
#
# `intgpt2-sp1 program` then prints the line of the recorded program, and `intgpt2-sp1 vkey` the text of
# program.txt. Needs bash, sha256sum or shasum, and nothing else. PROGRAMS_ROOT names another checkout (tests).
set -euo pipefail
ROOT="${PROGRAMS_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)}"
CHECK_ONLY=0
case "${1:-}" in
  "") ;;
  --check) CHECK_ONLY=1 ;;
  *) echo "usage: scripts/place-programs.sh [--check]" >&2; exit 2 ;;
esac

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

# file in programs/, its program.txt, where the build of crates/sp1 reads it
PROGRAMS="
intgpt2-guest crates/verifier/program.txt crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest
intgemma3-guest crates/verifier-gemma3/program.txt crates/guest-gemma3/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgemma3-guest
"

refused=0
while read -r name record dest; do
  [ -n "$name" ] || continue
  file="$ROOT/programs/$name"
  want_bytes="$(sed -n 's/^elf_bytes //p' "$ROOT/$record")"
  want_sha="$(sed -n 's/^elf_sha256 //p' "$ROOT/$record")"
  if [ ! -f "$file" ]; then
    echo "REFUSED: programs/$name is not there"
    refused=1
    continue
  fi
  got_bytes="$(wc -c < "$file" | tr -d ' ')"
  got_sha="$(sha256_of "$file")"
  if [ "$got_bytes" != "$want_bytes" ] || [ "$got_sha" != "$want_sha" ]; then
    echo "REFUSED: programs/$name has $got_bytes bytes, SHA-256 $got_sha; $record records $want_bytes bytes, $want_sha"
    refused=1
    continue
  fi
  echo "ok: programs/$name is the program of $record: $got_bytes bytes, SHA-256 $got_sha"
  if [ "$CHECK_ONLY" = 0 ]; then
    mkdir -p "$ROOT/$(dirname "$dest")"
    cp "$file" "$ROOT/$dest"
    echo "placed: $dest"
  fi
done <<< "$PROGRAMS"
exit "$refused"
