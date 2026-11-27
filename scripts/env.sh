# Sourced by the other scripts in this folder. Finds the tools the SP1 spike and the integer GPT-2 need
# and says what is missing. Changes nothing outside the process that sources it.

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
    echo "missing: cargo prove (see BUILDING.md, 'Set up': sp1up --version v6.10.0)" >&2; missing=1; }
  rustup toolchain list 2>/dev/null | grep -q '^succinct' || {
    echo "missing: the 'succinct' Rust toolchain (installed by sp1up)" >&2; missing=1; }
  if [ -z "${PROTOC:-}" ] && ! command -v protoc >/dev/null 2>&1; then
    echo "missing: protoc (run scripts/install-protoc.sh, or install protobuf yourself)" >&2; missing=1
  fi
  return $missing
}

# ---- milestone M1: the integer GPT-2 ----
# The scripts run the interpreter of the project-local environment directly, in isolated mode (-I),
# so nothing is resolved or fetched while a test runs. The Hugging Face libraries are told to stay
# offline and to send no telemetry. All paths below are relative to the repository root; the
# scripts change into it first.
M1_PYTHON="convert/.venv/bin/python"
GPT2_DIR="attachments/raw/gpt2"
M1_WEIGHTS="out/gpt2-int.bin"
export HF_HUB_OFFLINE=1 TRANSFORMERS_OFFLINE=1 HF_HUB_DISABLE_TELEMETRY=1

require_m1_env() {
  [ -x "$ROOT/$M1_PYTHON" ] && return 0
  echo "missing: the Python environment of convert/ (scripts/m1-setup.sh --env-only makes it;" >&2
  echo "         scripts/m1-setup.sh also downloads GPT-2 124M and converts it)" >&2
  return 1
}

require_m1_setup() {
  require_m1_env || return 1
  if [ ! -f "$ROOT/$GPT2_DIR/model.safetensors" ] || [ ! -f "$ROOT/$M1_WEIGHTS" ]; then
    echo "missing: the GPT-2 124M download or the converted weights file (run scripts/m1-setup.sh)" >&2
    return 1
  fi
}

# ---- milestone M10: the integer Gemma 3 ----
# The same environment of convert/ with one more package (scripts/m10-setup.sh), the model's files
# in the ignored attachments/raw/gemma3, and the converted weights file under the ignored out/.
GEMMA3_DIR="attachments/raw/gemma3"
M10_WEIGHTS="out/gemma3-int.bin"

require_m10_setup() {
  require_m1_env || return 1
  if [ ! -f "$ROOT/$GEMMA3_DIR/model.safetensors" ] || [ ! -f "$ROOT/$M10_WEIGHTS" ]; then
    echo "missing: the Gemma 3 270M download or the converted weights file (run scripts/m10-setup.sh)" >&2
    return 1
  fi
}

# SHA-256 of a file, with whichever tool the system has.
sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1; else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

# Remove this machine's paths from output that may be saved into a tracked file.
scrub() {
  sed -e "s#$ROOT#<repo>#g" -e "s#$HOME#~#g"
}
