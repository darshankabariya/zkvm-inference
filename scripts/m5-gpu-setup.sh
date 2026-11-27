#!/usr/bin/env bash
# Sets up the rented GPU machine for milestone M5, part B: a bare Ubuntu 22.04 or 24.04 container on
# x86-64, with root inside it and an NVIDIA driver. Run it there, from the unpacked bundle of
# scripts/m5-bundle.sh:
#
#   tar xf m5-bundle.tar && cd m5-bundle && sha256sum -c SHA256SUMS
#   tar xf repo.tar && cd zkvm-inference
#   scripts/m5-gpu-setup.sh ..                  the argument is the folder m5-bundle
#
# Three runs are recorded, each on such a machine with Ubuntu 24.04 and one NVIDIA L40S, and each ended
# with SET UP: on 22 Nov 2026 (research/runs/M5-exit-test.md, part B), on 23 Nov 2026 for milestone
# M6 (research/runs/M6-exit-test.md) and on 24 Nov 2026 for milestone M8 (research/runs/M8-exit-test.md). Not part of them: Ubuntu 22.04, another card, and a system that
# has rustup or libcudart.so.12 already (BUILDING.md, "Set up", M5).
#
# What it does, in order. It stops at the first thing that is not as it should be.
#   1. prints nvidia-smi, uname and lscpu;
#   2. decides whether this card may be used: refuses a card whose name contains GeForce or Titan
#      (section 2.8 of NVIDIA's driver licence; research/evidence/sp1-findings.md, sections H1 and
#      H13), a card with less than 24,000 MiB, and a driver whose CUDA version is below 12.8, the
#      version SP1's server was built with; and refuses a machine with less than 4 GiB of
#      /dev/shm, where SP1's executor on x86-64 Linux keeps the memory of the guest and its ring of
#      trace chunks (section H12). A container often has 64 MB there unless it was started with
#      another size; the 4 GiB are an estimate with room to spare, not a measurement;
#   3. installs the apt packages named below;
#   4. installs Rust 1.99.0 with rustup, whose installer it checks against a SHA-256, and protoc
#      with scripts/install-protoc.sh, which checks one too;
#   5. fetches SP1's GPU server of release 6.10.0 and checks it against the SHA-256 recorded at
#      milestone M0, so that the SDK does not download it unchecked at run time; and, if the system
#      has no libcudart.so.12, NVIDIA's package of that library (12.8.90) from PyPI, checked too;
#   6. puts the guest program file of the bundle where the build expects it, after checking its
#      SHA-256, and builds crates/sp1 with the feature cuda and SP1_SKIP_PROGRAM_BUILD=true, so
#      that neither the Succinct toolchain nor a build of the guest is needed; and crates/verifier;
#   7. requires the program line and the verifying key, computed here, to be the recorded ones.
# Since milestone M10 the command that proves holds two guest programs, so steps 6 and 7 do the same
# for the second, the guest of the integer Gemma 3 (intgemma3-guest in the bundle,
# crates/verifier-gemma3/program.txt, and the verifier built from crates/verifier-gemma3), and the
# weights file of the bundle is that of the model it was made for (scripts/m5-bundle.sh --model).
#
#   scripts/m5-gpu-setup.sh --decide QUERY SMI  only the decision about the card, on saved text:
#                                               QUERY is the output of the nvidia-smi query below,
#                                               SMI that of plain nvidia-smi
#   scripts/m5-gpu-setup.sh --decide-shm KIB    only the decision about /dev/shm, for that size
#                                               Both run anywhere; used by the tests.
#
# It downloads from: the Ubuntu mirrors of the container, static.rust-lang.org, crates.io and
# github.com (SP1's patched sha2, protoc, SP1's GPU server), files.pythonhosted.org. It sends
# nothing. It needs about 20 GB of disk (an estimate).
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

MIN_CUDA=12.8
MIN_MEMORY_MIB=24000
MIN_SHM_KIB=$((4 * 1024 * 1024))
RUST_VERSION=1.99.0
RUSTUP_VERSION=1.29.0
RUSTUP_SHA256=4acc9acc76d5079515b46346a485974457b5a79893cfb01112423c89aeb5aa10
SERVER_RELEASE=6.10.0
SERVER_URL=https://github.com/succinctlabs/sp1/releases/download/v6.10.0/sp1_gpu_server_v6.10.0_x86_64.tar.gz
SERVER_SHA256=20ee4b96fa6e5a2ce8a9da523ee42b75c698658ae1d4366e57b52bdd642f1bdb
CUDART_URL=https://files.pythonhosted.org/packages/0d/9b/a997b638fcd068ad6e4d53b8551a7d30fe8b404d6f1804abf1df69838932/nvidia_cuda_runtime_cu12-12.8.90-py3-none-manylinux2014_x86_64.manylinux_2_17_x86_64.whl
CUDART_SHA256=adade8dcbd0edf427b7204d480d6066d33902cab2a4707dcfc48a2d0fd44ab90
APT_PACKAGES=(build-essential ca-certificates curl git procps python3 time tmux unzip)
# One line per card: name, memory, driver version.
QUERY=(nvidia-smi --query-gpu=name,memory.total,driver_version --format=csv,noheader)

# True if version $1 is at least version $2 (numbers with one dot).
at_least() {
  local a_major="${1%%.*}" a_minor="${1#*.}" b_major="${2%%.*}" b_minor="${2#*.}"
  [ "$a_major" -gt "$b_major" ] || { [ "$a_major" -eq "$b_major" ] && [ "$a_minor" -ge "$b_minor" ]; }
}

# Step 2. Reads the two texts and prints one line per card and one for the driver. Returns non-zero,
# with a line REFUSED and the reason, if the card or the driver may not be used.
decide() {  # file with the output of the query, file with the output of nvidia-smi
  local query="$1" smi="$2" cards=0 name memory driver cuda
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    name="$(printf '%s' "$line" | cut -d, -f1 | sed -e 's/^ *//' -e 's/ *$//')"
    memory="$(printf '%s' "$line" | cut -d, -f2 | tr -dc '0-9')"
    driver="$(printf '%s' "$line" | cut -d, -f3 | tr -d ' ')"
    if [ -z "$name" ] || [ -z "$memory" ] || [ -z "$driver" ]; then
      echo "REFUSED: cannot read this line of nvidia-smi: $line"
      return 1
    fi
    cards=$((cards + 1))
    echo "card: $name, $memory MiB, driver $driver"
    case "$(printf '%s' "$name" | tr '[:upper:]' '[:lower:]')" in
      *geforce*|*titan*)
        echo "REFUSED: $name is a GeForce or Titan card: section 2.8 of NVIDIA's driver licence"
        return 1 ;;
    esac
    if [ "$memory" -lt "$MIN_MEMORY_MIB" ]; then
      echo "REFUSED: $memory MiB of memory, below $MIN_MEMORY_MIB (SP1 asks for 24 GB or more)"
      return 1
    fi
  done < "$query"
  if [ "$cards" -eq 0 ]; then
    echo "REFUSED: nvidia-smi names no card"
    return 1
  fi
  # "CUDA Version: 12.8"; a word between the two, as some drivers may print, is allowed for.
  cuda="$(sed -n 's/.*CUDA [A-Z ]*Version: *\([0-9][0-9]*\.[0-9][0-9]*\).*/\1/p' "$smi" | head -1)"
  if [ -z "$cuda" ]; then
    echo "REFUSED: nvidia-smi names no CUDA version"
    return 1
  fi
  echo "CUDA version of the driver: $cuda"
  if ! at_least "$cuda" "$MIN_CUDA"; then
    echo "REFUSED: CUDA $cuda is below $MIN_CUDA, with which SP1's GPU server was built"
    return 1
  fi
  echo "ACCEPTED: $cards card(s), none GeForce or Titan, CUDA $cuda"
}

decide_shm() {  # size of /dev/shm in KiB
  if [ "$1" -lt "$MIN_SHM_KIB" ]; then
    echo "REFUSED: /dev/shm has $1 KiB, below $MIN_SHM_KIB: start the container with a larger one"
    echo "         (docker run --shm-size=8g), or as root: mount -o remount,size=8g /dev/shm"
    return 1
  fi
  echo "ACCEPTED: /dev/shm has $1 KiB"
}

case "${1:-}" in
  --decide)
    [ "$#" -eq 3 ] || { echo "usage: scripts/m5-gpu-setup.sh --decide QUERY SMI" >&2; exit 2; }
    decide "$2" "$3"
    exit ;;
  --decide-shm)
    [ "$#" -eq 2 ] || { echo "usage: scripts/m5-gpu-setup.sh --decide-shm KIB" >&2; exit 2; }
    decide_shm "$2"
    exit ;;
esac

step() { printf '\n=== %s\n' "$*"; }
# Downloads a file and checks its SHA-256.
fetch() {  # url, sha256, destination
  curl -fsSL --retry 3 -o "$3" "$1"
  local got
  got="$(sha256_of "$3")"
  if [ "$got" != "$2" ]; then
    rm -f "$3"
    echo "checksum mismatch for $1: got $got, expected $2" >&2
    exit 1
  fi
}

BUNDLE="${1:-}"
if [ -z "$BUNDLE" ] || [ ! -f "$BUNDLE/intgpt2-guest" ] || [ ! -f "$BUNDLE/intgemma3-guest" ]; then
  echo "usage: scripts/m5-gpu-setup.sh FOLDER   (the unpacked m5-bundle, which holds intgpt2-guest and intgemma3-guest)" >&2
  exit 2
fi
BUNDLE="$(cd "$BUNDLE" && pwd)"
if [ "$(uname -s)-$(uname -m)" != "Linux-x86_64" ]; then
  echo "refused: SP1's GPU server runs on x86-64 Linux only, this is $(uname -s) on $(uname -m)" >&2
  exit 1
fi

step "1/7 the machine"
nvidia-smi
uname -srm
lscpu | grep -E '^(Architecture|CPU\(s\)|Model name|Thread|Core|Socket)'
grep -E '^(MemTotal|MemAvailable)' /proc/meminfo
df -h "$ROOT" | tail -1 | awk '{print "disk free in this folder:", $4}'
( . /etc/os-release
  echo "system: $PRETTY_NAME"
  case "$ID-$VERSION_ID" in
    ubuntu-22.04|ubuntu-24.04) ;;
    *) echo "NOTE: this script was written for Ubuntu 22.04 and 24.04" ;;
  esac )

step "2/7 may this card be used?"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
"${QUERY[@]}" > "$TMP/query.txt"
nvidia-smi > "$TMP/smi.txt"
decide "$TMP/query.txt" "$TMP/smi.txt"
decide_shm "$(df -Pk /dev/shm | tail -1 | awk '{print $2}')"

step "3/7 apt packages: ${APT_PACKAGES[*]}"
export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -y -q --no-install-recommends "${APT_PACKAGES[@]}"

step "4/7 Rust $RUST_VERSION and protoc"
export PATH="$HOME/.cargo/bin:$PATH"
if ! command -v rustup >/dev/null 2>&1; then
  fetch "https://static.rust-lang.org/rustup/archive/$RUSTUP_VERSION/x86_64-unknown-linux-gnu/rustup-init" \
    "$RUSTUP_SHA256" "$TMP/rustup-init"
  chmod +x "$TMP/rustup-init"
  "$TMP/rustup-init" -y --no-modify-path --profile minimal --default-toolchain "$RUST_VERSION"
else
  rustup toolchain install "$RUST_VERSION" --profile minimal
fi
export RUSTUP_TOOLCHAIN="$RUST_VERSION"
rustc --version
scripts/install-protoc.sh
export PROTOC="$ROOT/.tools/protoc-29.4/bin/protoc"

step "5/7 SP1's GPU server and the CUDA runtime"
mkdir -p "$HOME/.sp1/bin" .tools/cuda-runtime-12.8.90
if [ ! -x "$HOME/.sp1/bin/sp1-gpu-server" ]; then
  fetch "$SERVER_URL" "$SERVER_SHA256" "$TMP/server.tar.gz"
  tar -xzf "$TMP/server.tar.gz" -C "$HOME/.sp1/bin" sp1-gpu-server
  chmod +x "$HOME/.sp1/bin/sp1-gpu-server"
fi
if ldconfig -p | grep -q 'libcudart\.so\.12 '; then
  echo "libcudart.so.12: found on the system"
else
  fetch "$CUDART_URL" "$CUDART_SHA256" "$TMP/cudart.whl"
  unzip -q -o -j "$TMP/cudart.whl" 'nvidia/cuda_runtime/lib/libcudart.so.12' \
    'nvidia_cuda_runtime_cu12-12.8.90.dist-info/License.txt' -d .tools/cuda-runtime-12.8.90
  echo "libcudart.so.12: NVIDIA's package 12.8.90, in .tools/cuda-runtime-12.8.90, with its licence"
fi
export LD_LIBRARY_PATH="$ROOT/.tools/cuda-runtime-12.8.90${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# The server must load and be the release the SDK asks for: the SDK would replace another one.
SERVER_VERSION="$(CUDA_VISIBLE_DEVICES=0 "$HOME/.sp1/bin/sp1-gpu-server" --version)"
echo "sp1-gpu-server --version: $SERVER_VERSION"
[ "$SERVER_VERSION" = "$SERVER_RELEASE" ] || { echo "refused: not release $SERVER_RELEASE" >&2; exit 1; }

step "6/7 the guest program file of the bundle, and the build"
GUEST=crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest
WANT="$(sed -n 's/^elf_sha256 //p' crates/verifier/program.txt)"
GOT="$(sha256_of "$BUNDLE/intgpt2-guest")"
if [ "$GOT" != "$WANT" ]; then
  echo "refused: the guest program file of the bundle has sha256 $GOT, recorded is $WANT" >&2
  exit 1
fi
mkdir -p "$(dirname "$GUEST")"
cp "$BUNDLE/intgpt2-guest" "$GUEST"
# The second guest program, of the integer Gemma 3 (milestone M10), in the same way.
GUEST2=crates/guest-gemma3/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgemma3-guest
WANT2="$(sed -n 's/^elf_sha256 //p' crates/verifier-gemma3/program.txt)"
GOT="$(sha256_of "$BUNDLE/intgemma3-guest")"
if [ "$GOT" != "$WANT2" ]; then
  echo "refused: the second guest program file of the bundle has sha256 $GOT, recorded is $WANT2" >&2
  exit 1
fi
mkdir -p "$(dirname "$GUEST2")"
cp "$BUNDLE/intgemma3-guest" "$GUEST2"
export SP1_SKIP_PROGRAM_BUILD=true
(cd crates/sp1 && cargo build --release --locked --features cuda 2>&1 | grep -E '^(warning: intgpt2|error|    Finished)')
(cd crates/verifier && cargo build --release --locked 2>&1 | grep -E '^(warning|error|    Finished)')
(cd crates/verifier-gemma3 && cargo build --release --locked 2>&1 | grep -E '^(warning|error|    Finished)')

step "7/7 the program of this build, and its verifying key as computed here"
SP1=crates/sp1/target/release/intgpt2-sp1
"$SP1" program
"$SP1" program | grep -q " sha256=$WANT\$" || { echo "MISMATCH: not the recorded program" >&2; exit 1; }
"$SP1" vkey > "$TMP/program.txt"
cmp "$TMP/program.txt" crates/verifier/program.txt
echo "IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones"
"$SP1" program --arch gemma3
"$SP1" program --arch gemma3 | grep -q " sha256=$WANT2\$" || { echo "MISMATCH: not the recorded second program" >&2; exit 1; }
"$SP1" vkey --arch gemma3 > "$TMP/program2.txt"
cmp "$TMP/program2.txt" crates/verifier-gemma3/program.txt
echo "IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones"
mkdir -p out/m5
cp -r "$BUNDLE/requests" out/m5/
# The weights file of the model the bundle was made for.
for name in gpt2-int.bin gemma3-int.bin; do
  if [ -f "$BUNDLE/$name" ]; then cp "$BUNDLE/$name" "out/$name"; echo "weights file: out/$name"; fi
done
printf '\nSET UP. Next: scripts/m5-gpu-run.sh\n'
