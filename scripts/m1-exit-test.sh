#!/usr/bin/env bash
# Exit test of milestone M1 (plan/BUILD-PLAN.md): SPEC-0003 is written; the NumPy and the native
# Rust forward pass agree bit for bit on the 20 prompts; the fidelity report is produced.
#
# Run from anywhere:   scripts/m1-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up", and scripts/m1-setup.sh (environment, download, conversion).
# Run time:            the script prints its own wall time at the end; the recorded run is in
#                      research/runs/M1-exit-test.md.
#
# What it does, in order:
#   1. prints the machine and the tool versions;
#   2. checks that SPEC-0003 exists and is a draft;
#   3. checks the inputs: the downloaded files against their pinned hashes, the tracked token ids
#      against the tokenizer, the weights file and its commitment;
#   4. runs both implementations on the 20 prompts and compares every digest (all logits of every
#      position, and the residual stream after every half block), then the greedy replies, then
#      one sequence of 1,024 tokens;
#   5. makes the float reference (PyTorch) and prints the fidelity report;
#   6. measures the first attempt of this milestone again (the scheme with a plain head matrix);
#   7. runs the unit tests that need the downloaded files;
#   8. prints the figures model/m1_runs.py derives from the lines above.
# A difference between the two implementations, or a top-token agreement below the 80 % of the M1
# stop rule, stops the script with a non-zero exit code. Output is scrubbed of this machine's paths.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_m1_setup
command -v cargo >/dev/null 2>&1 || { echo "missing: cargo (install Rust with rustup)" >&2; exit 1; }

PY="$M1_PYTHON"
W="$M1_WEIGHTS"
PROMPTS=tests/prompts/prompts.tokens.txt
LONG=tests/prompts/long.tokens.txt
OUT=out/m1
INT=target/release/intgpt2
mkdir -p "$OUT"

# Everything printed is also kept in a log, which model/m1_runs.py reads at the end.
LOG="$(mktemp "${TMPDIR:-/tmp}/m1-exit-test.XXXXXX")"
trap 'rm -f "$LOG"' EXIT
# PyTorch prints one line about macOS on import, with a time and a process number; drop it.
out() { { grep -v 'Redirects are currently not supported in MacOs' || true; } | scrub | sed -e "s#$LOG#<log of this run>#g" | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
# Prints a command as it would be typed at the repository root, then runs it. With pipefail, so
# that a command that fails in front of a pipe (a build piped into tail) stops the script.
run() { printf '$ %s\n' "$*" | out; bash -c "set -o pipefail; $*" 2>&1 | out; }

say "Machine"
case "$(uname -s)" in
  Darwin)
    run "sysctl -n machdep.cpu.brand_string"   # processor
    run "sysctl -n hw.ncpu"                    # cores
    run "sysctl -n hw.memsize"                 # memory, bytes
    run "sw_vers -productVersion"              # macOS version
    ;;
  Linux)
    run "nproc"
    run "grep MemTotal /proc/meminfo"
    ;;
esac
run "uname -srm"

say "Tool versions"
run "rustc --version"
run "cargo --version"
run "uv --version"
run "$PY -I -c 'import sys, numpy, torch, transformers, safetensors, tokenizers; print(\"python\", sys.version.split()[0], \"numpy\", numpy.__version__, \"torch\", torch.__version__, \"transformers\", transformers.__version__, \"safetensors\", safetensors.__version__, \"tokenizers\", tokenizers.__version__)'"

say "Clause 1: SPEC-0003 is written"
# The Status line must say Draft: grep prints it and fails, stopping the script, if it does not.
run "grep -m1 '^Status: \*\*Draft\*\*' specs/SPEC-0003-integer-gpt2.md"
run "grep -c '^## ' specs/SPEC-0003-integer-gpt2.md"

say "Inputs: the download, the prompt set, the weights file"
run "(cd $GPT2_DIR && shasum -a 256 config.json merges.txt model.safetensors tokenizer.json tokenizer_config.json vocab.json)"
run "wc -c $GPT2_DIR/model.safetensors $W"
run "$PY -I -m intgpt2.tokens check --tokenizer $GPT2_DIR/tokenizer.json --text tests/prompts/prompts.json --out $PROMPTS --min-tokens 32"
run "$PY -I -m intgpt2.tokens check --tokenizer $GPT2_DIR/tokenizer.json --text convert/calibration/calibration.json --out convert/calibration/calibration.tokens.txt"
run "cargo build --release 2>&1 | tail -1"
run "$INT commit --weights $W"

say "Clause 2: NumPy and native Rust agree bit for bit on the 20 prompts"
run "$PY -I -m intgpt2.run digests --weights $W --tokens $PROMPTS --layers > $OUT/numpy-digests.txt"
run "$INT digests --weights $W --tokens $PROMPTS --layers > $OUT/rust-digests.txt"
run "cmp $OUT/numpy-digests.txt $OUT/rust-digests.txt && echo 'IDENTICAL: every digest of the NumPy run equals that of the Rust run'"
run "grep -c '^stage' $OUT/rust-digests.txt"
run "grep -v '^stage' $OUT/rust-digests.txt"

say "The same for the greedy replies of 16 tokens"
run "$PY -I -m intgpt2.run greedy --weights $W --tokens $PROMPTS --new 16 > $OUT/numpy-greedy.txt"
run "$INT greedy --weights $W --tokens $PROMPTS --new 16 > $OUT/rust-greedy.txt"
run "cmp $OUT/numpy-greedy.txt $OUT/rust-greedy.txt && echo 'IDENTICAL: the greedy replies of the NumPy run equal those of the Rust run'"

say "The same for one sequence of 1,024 tokens (the context length)"
run "$PY -I -m intgpt2.run digests --weights $W --tokens $LONG --layers > $OUT/numpy-long.txt"
run "$INT digests --weights $W --tokens $LONG --layers > $OUT/rust-long.txt"
run "cmp $OUT/numpy-long.txt $OUT/rust-long.txt && echo 'IDENTICAL: every digest of the NumPy run equals that of the Rust run'"
run "grep -v '^stage' $OUT/rust-long.txt | tail -2"

say "Against the digests recorded on the development machine (tests/expected/)"
if [ "$(sha256_of "$W")" = "$(sed -n 's/^commitment //p' tests/expected/gpt2-int.digests.txt)" ]; then
  run "grep -v '^stage' $OUT/rust-digests.txt | cmp - tests/expected/gpt2-int.digests.txt && echo 'same weights file as recorded, same digests on the 20 prompts'"
  run "grep -v '^stage' $OUT/rust-long.txt | cmp - tests/expected/gpt2-int.long.digests.txt && echo 'same digests on the 1,024-token sequence'"
  run "cmp $OUT/rust-greedy.txt tests/expected/gpt2-int.greedy.txt && echo 'same greedy replies'"
else
  echo "NOTE: this weights file is not the recorded one (the converter uses floating point and gave" | out
  echo "      other integers on this machine). Comparison with the recorded digests skipped." | out
fi

say "Clause 3: the fidelity report"
run "$PY -I -m intgpt2.floatref --model-dir $GPT2_DIR --prompts $PROMPTS --reply-tokens 16 --out $OUT/float-ref.json"
run "$PY -I -m intgpt2.fidelity --weights $W --prompts $PROMPTS --float $OUT/float-ref.json --json $OUT/fidelity.json --fail-below 80"

say "The first attempt of this milestone, measured again: head matrix stored plainly"
run "$PY -I -m intgpt2.convert --model $GPT2_DIR/model.safetensors --config $GPT2_DIR/config.json --calibration convert/calibration/calibration.tokens.txt --out $OUT/gpt2-int-plain-head.bin --report $OUT/convert-report-plain-head.json --head plain"
run "$PY -I -m intgpt2.fidelity --weights $OUT/gpt2-int-plain-head.bin --prompts $PROMPTS --float $OUT/float-ref.json | grep -E '^(FIDELITY|SECONDARY|model)'"

say "Unit tests that need the downloaded files"
run "$PY -I -m unittest discover -s convert/tests_download 2>&1 | tail -3"

say "Derived figures, computed from the lines above"
run "python3 -I model/m1_runs.py $LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
printf '\nM1 EXIT TEST PASSED\n' | out
