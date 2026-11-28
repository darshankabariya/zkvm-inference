#!/usr/bin/env bash
# Builds SP1's GPU server of release 6.10.0 with this repository's patch, on the rented GPU machine,
# for milestone M12, item 1 (plan/BUILD-PLAN.md, "Milestone M12"; research/evidence/sp1-findings.md,
# section H15). The patch is patches/sp1-gpu-server-v6.10.0-permit.patch: a shard waits for its host
# traces before it asks for the GPU permit, and the number of pinned buffers of the core prover is a
# setting. Nothing else of SP1 is changed, and the zkVM, its proof system and its verifier are SP1's.
#
#   scripts/m12-gpu-server-build.sh [--out FOLDER] [--minutes N] [--also-unpatched]
#
#   --out FOLDER       where the built server goes (default: out/m12/server)
#   --minutes N        give up after N minutes (default 45, the plan's limit)
#   --also-unpatched   also build the same source without the patch, as sp1-gpu-server.rebuilt, so
#                      that the build can be told from the patch. Not in the default: it is a second
#                      link of the same crates, a few minutes more
#
# What it does, in order, stopping at the first thing that is not as it should be:
#   1. installs with apt-get, if it runs as root and M12_NO_APT is not 1 (scripts/m12-gpu-all.sh sets
#      it, having installed them itself), cmake, Go, clang with libclang, pkg-config and the headers
#      of OpenSSL; then requires nvcc (the CUDA compiler: the machine's image must have the
#      CUDA toolkit, 12.8 or newer, which this script does not install), cmake, a C++ compiler, git,
#      cargo (scripts/m5-gpu-setup.sh installs Rust) and Go;
#   2. clones SP1 at tag v6.10.0, shallow, from https://github.com/succinctlabs/sp1 , and requires the
#      commit to be d83ed91f96701209613720708f36ffce0e98ed33;
#   3. applies the patch with `git apply`, after `git apply --check`;
#   4. builds the package sp1-gpu-server as SP1's release workflow does (`cargo build --release --bin
#      sp1-gpu-server`, .github/workflows/release.yml at that commit), with the Rust toolchain that
#      SP1's rust-toolchain file names: `stable`, which is whatever is current on the day. The release
#      was built with the `stable` of its own day, so this is not a rebuild of the release's binary;
#   5. copies the binary to FOLDER/sp1-gpu-server.patched, prints its size and SHA-256 and what
#      `--version` answers, and writes FOLDER/build.txt with the commit, the patch's SHA-256, the
#      versions of rustc, nvcc and cmake, and the seconds the build took.
# It prints one last line: `SERVER BUILT: ...` or `SERVER NOT BUILT: ...`, and exits 0 or 1.
#
# It downloads from github.com (SP1 and its git dependencies), crates.io and static.rust-lang.org (the
# toolchain rustup fetches for `stable`), and proxy.golang.org if SP1's build asks for Go modules. It
# sends nothing. Not run on the development machine, which has no CUDA; what was tried there: the
# patch applies to the source at that commit, and its two added functions compile and behave on their
# own (research/runs/M12-exit-test.md).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

OUT=out/m12/server
MINUTES=45
ALSO_UNPATCHED=0
while [ "$#" -gt 0 ]; do
  case "$1" in
    --out) OUT="${2:-}"; shift ;;
    --minutes) MINUTES="${2:-}"; shift ;;
    --also-unpatched) ALSO_UNPATCHED=1 ;;
    *) echo "unknown argument $1 (see the top of this script)" >&2; exit 2 ;;
  esac
  shift
done
case "$MINUTES" in ''|*[!0-9]*|0) echo "--minutes: a whole number of minutes" >&2; exit 2 ;; esac

TAG=v6.10.0
COMMIT=d83ed91f96701209613720708f36ffce0e98ed33
PATCH="$ROOT/patches/sp1-gpu-server-v6.10.0-permit.patch"
export PATH="$HOME/.cargo/bin:/usr/local/cuda/bin:$PATH"
[ -x "$ROOT/.tools/protoc-29.4/bin/protoc" ] && export PROTOC="$ROOT/.tools/protoc-29.4/bin/protoc"
mkdir -p "$OUT"
OUT="$(cd "$OUT" && pwd)"
WORK="$OUT/sp1-src"
START=$SECONDS
not_built() { echo "SERVER NOT BUILT: $* ($((SECONDS - START)) s)"; exit 1; }

# What SP1's build needs beside what scripts/m5-gpu-setup.sh installed: cmake for the CUDA code
# (sp1-gpu/crates/sys/build.rs), libclang for the bindings, and Go for the gnark library that the
# server links (crates/recursion/gnark-ffi/build.rs; the release workflow installs Go too).
if command -v apt-get >/dev/null 2>&1 && [ "$(id -u)" = 0 ] && [ "${M12_NO_APT:-0}" != 1 ]; then
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -q >/dev/null 2>&1 || true
  apt-get install -y -q --no-install-recommends cmake golang-go clang libclang-dev pkg-config libssl-dev \
    >/dev/null 2>&1 || echo "NOTE: apt-get could not install every package; the checks below decide"
fi
for tool in nvcc cmake c++ git cargo go; do
  command -v "$tool" >/dev/null 2>&1 || not_built "no $tool on this machine"
done
echo "nvcc: $(nvcc --version | tail -1)"
echo "cmake: $(cmake --version | head -1)"
echo "go: $(go version)"
echo "rustc before SP1's toolchain file is read: $(rustc --version)"

rm -rf "$WORK"
git clone --quiet --depth 1 --branch "$TAG" https://github.com/succinctlabs/sp1.git "$WORK" 2>&1 | tail -2 \
  || not_built "the clone of SP1 at $TAG failed"
GOT="$(git -C "$WORK" rev-parse HEAD)"
[ "$GOT" = "$COMMIT" ] || not_built "tag $TAG is commit $GOT, expected $COMMIT"
echo "SP1 at $TAG, commit $GOT"

build() {  # name of the binary's copy
  local left=$(( MINUTES * 60 - (SECONDS - START) ))
  [ "$left" -gt 60 ] || return 124
  ( cd "$WORK" && timeout "$left" cargo build --release --bin sp1-gpu-server 2>&1 ) \
    | grep -E '^(error|warning: unused|    Finished|   Compiling sp1-gpu)' | tail -40
  local code="${PIPESTATUS[0]}"
  [ "$code" = 0 ] || return "$code"
  cp "$WORK/target/release/sp1-gpu-server" "$OUT/$1"
}

if [ "$ALSO_UNPATCHED" = 1 ]; then
  build sp1-gpu-server.rebuilt || not_built "the build of the unpatched source failed or ran out of its $MINUTES minutes"
  echo "the unpatched source built: $(wc -c < "$OUT/sp1-gpu-server.rebuilt") bytes, sha256 $(sha256_of "$OUT/sp1-gpu-server.rebuilt"), after $((SECONDS - START)) s"
fi

git -C "$WORK" apply --check "$PATCH" || not_built "the patch does not apply to SP1 at $COMMIT"
git -C "$WORK" apply "$PATCH"
echo "patch applied: $(git -C "$WORK" diff --stat | tail -1)"
build sp1-gpu-server.patched || not_built "the build of the patched source failed or ran out of its $MINUTES minutes"

BIN="$OUT/sp1-gpu-server.patched"
VERSION="$(CUDA_VISIBLE_DEVICES=0 "$BIN" --version 2>&1 | tail -1 || true)"
{
  echo "sp1 $TAG $GOT"
  echo "patch sha256 $(sha256_of "$PATCH")"
  echo "rustc $(cd "$WORK" && rustc --version)"
  echo "nvcc $(nvcc --version | tail -1)"
  echo "cmake $(cmake --version | head -1)"
  echo "server bytes $(wc -c < "$BIN" | tr -d ' ') sha256 $(sha256_of "$BIN")"
  echo "server --version: $VERSION"
  echo "seconds $((SECONDS - START))"
} | tee "$OUT/build.txt"
echo "SERVER BUILT: $BIN ($((SECONDS - START)) s)"
