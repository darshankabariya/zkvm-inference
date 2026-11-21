#!/usr/bin/env bash
# Puts the Protocol Buffers compiler, protoc 29.4, under .tools/ in this checkout. SP1's crates
# need protoc when they are built (SP1's install page lists it as a requirement). Skip this script
# if protoc is already on your PATH or PROTOC is set.
#
# What it does: downloads one zip (2 to 4 MB) from the protobuf project's release page on GitHub,
# checks its SHA-256 against the value recorded below on 21 Nov 2026, and unpacks it into
# .tools/protoc-29.4 (8 MB: bin/protoc and the standard .proto files). Nothing is installed
# outside this checkout, and .tools/ is ignored by git. protoc is BSD-3-Clause licensed.
# Version 29.4 is the one SP1's own release workflow uses at v6.10.0.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION=29.4

case "$(uname -s)-$(uname -m)" in
  Darwin-arm64)  ASSET=osx-aarch_64;   SHA=249c2811e9a82b06a8a23a1a8c11e6016fbafd3dbf5a461580d20376f67b865e ;;
  Darwin-x86_64) ASSET=osx-x86_64;     SHA=f550077df727a3316a9ddefb75d5f006c2844f1b8d2a5d7a2e72cec22ca71c88 ;;
  Linux-x86_64)  ASSET=linux-x86_64;   SHA=3074ee900792fa7bf06ab56bd14af83048016cac08abf2a2ae34aaa571a9c110 ;;
  Linux-aarch64) ASSET=linux-aarch_64; SHA=c219a9213a8fa26bc9f644e36e7d756a5b8a7c8a629b60f9d0d1248e59d2fa31 ;;
  *) echo "no protoc build recorded for $(uname -s) $(uname -m); install protobuf yourself" >&2; exit 1 ;;
esac

DEST="$ROOT/.tools/protoc-$VERSION"
if [ -x "$DEST/bin/protoc" ]; then
  echo "already present: .tools/protoc-$VERSION ($("$DEST/bin/protoc" --version))"
  exit 0
fi

ZIP="$ROOT/.tools/protoc-$VERSION-$ASSET.zip"
mkdir -p "$ROOT/.tools"
curl -fsSL -o "$ZIP" \
  "https://github.com/protocolbuffers/protobuf/releases/download/v$VERSION/protoc-$VERSION-$ASSET.zip"

if command -v sha256sum >/dev/null 2>&1; then GOT="$(sha256sum "$ZIP" | cut -d' ' -f1)"
else GOT="$(shasum -a 256 "$ZIP" | cut -d' ' -f1)"; fi
if [ "$GOT" != "$SHA" ]; then
  echo "checksum mismatch for $(basename "$ZIP"): got $GOT, expected $SHA" >&2
  rm -f "$ZIP"
  exit 1
fi

mkdir -p "$DEST"
unzip -q -o "$ZIP" -d "$DEST"
rm -f "$ZIP"
echo "installed: .tools/protoc-$VERSION ($("$DEST/bin/protoc" --version))"
