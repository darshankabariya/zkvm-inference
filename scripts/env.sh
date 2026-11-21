# Sourced by the other scripts in this folder. Finds the tools the SP1 spike needs and says what is
# missing. Changes nothing outside the process that sources it.

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# sp1up installs cargo-prove into ~/.sp1/bin and adds that folder to the shell profile. Add it here
# too, so the scripts also work in a shell that has not read the profile.
if [ -d "$HOME/.sp1/bin" ]; then
  case ":$PATH:" in
    *":$HOME/.sp1/bin:"*) ;;
    *) PATH="$HOME/.sp1/bin:$PATH" ;;
  esac
fi

# SP1's crates need the Protocol Buffers compiler at build time. Use PROTOC if set, then protoc on
# PATH, then the copy scripts/install-protoc.sh puts under .tools/.
if [ -z "${PROTOC:-}" ] && ! command -v protoc >/dev/null 2>&1; then
  if [ -x "$ROOT/.tools/protoc-29.4/bin/protoc" ]; then
    export PROTOC="$ROOT/.tools/protoc-29.4/bin/protoc"
  fi
fi

export PATH

require_sp1_tools() {
  local missing=0
  command -v cargo >/dev/null 2>&1 || { echo "missing: cargo (install Rust with rustup)" >&2; missing=1; }
  cargo prove --version >/dev/null 2>&1 || {
    echo "missing: cargo prove (see README.md, 'Set up': sp1up --version v6.10.0)" >&2; missing=1; }
  rustup toolchain list 2>/dev/null | grep -q '^succinct' || {
    echo "missing: the 'succinct' Rust toolchain (installed by sp1up)" >&2; missing=1; }
  if [ -z "${PROTOC:-}" ] && ! command -v protoc >/dev/null 2>&1; then
    echo "missing: protoc (run scripts/install-protoc.sh, or install protobuf yourself)" >&2; missing=1
  fi
  return $missing
}

# Remove this machine's paths from output that may be saved into a tracked file.
scrub() {
  sed -e "s#$ROOT#<repo>#g" -e "s#$HOME#~#g"
}
