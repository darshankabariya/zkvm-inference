#!/usr/bin/env bash
# Exit test of milestone M3 (plan/BUILD-PLAN.md): the checked guest (design 2). The request of
# 16 + 16 tokens of milestone M2 passes in mode checked: the guest computes no matrix product,
# takes every product from the hints and checks it. Its cycle count is recorded, and the measured
# cycles per multiply-accumulate of the check and per other value are printed; they are the rates
# that model/designs.py reads in place of its guesses.
# Everything is SP1's local executor; nothing is proved and no GPU is used. No security claim is
# made for the check: specs/SPEC-0002-checked-matmul.md is a draft.
#
# Run from anywhere:   scripts/m3-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up" (Rust, the SP1 toolchain 6.10.0, protoc, uv), and
#                      scripts/m1-setup.sh (GPT-2 124M and the integer weights file).
# Run time and memory: the script prints its own wall time at the end and the peak memory of the
#                      guest run beside it. The recorded run is in research/runs/M3-exit-test.md.
#
# What it does, in order:
#   1. prints the machine and the tool versions;
#   2. builds the native command (crates/host) and the SP1 side (crates/sp1, which compiles the
#      guest of crates/guest for RISC-V), and prints which guest program that gave;
#   3. tests first: the check against the vectors made with Python integers and on the synthetic
#      models, natively (crates/check, crates/host); then the guest in both modes on the
#      synthetic models, with a wrong hinted value and the other inputs it must refuse, and the
#      guest program itself, which must hold no path of this machine (crates/sp1);
#   4. makes the request from the weights file, as the M2 exit test does, and compares it with the
#      tracked request;
#   5. the witness: the native run that writes the hints; then the check of them run natively;
#   6. runs the native reference for the request, then the guest in mode checked in SP1's
#      executor, and compares what the guest commits with the native values;
#   7. prints the figures model/m3_checked.py derives from the lines above, and the lines of
#      model/designs.py that those rates give.
# A difference between the guest and the native forward pass, or a check that fails, stops the
# script with a non-zero exit code. Output is scrubbed of this machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m1_setup

W="$M1_WEIGHTS"
PROMPTS=tests/prompts/prompts.tokens.txt
TRACKED=tests/requests/gpt2-16x16.txt
OUT=out/m3
REQUEST="$OUT/gpt2-16x16.txt"
HINTS="$OUT/hints-16x16.bin"
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
mkdir -p "$OUT"

# On macOS, /usr/bin/time -l also prints the peak memory footprint, which counts compressed pages.
if [ "$(uname -s)" = "Darwin" ]; then TIME="/usr/bin/time -l "; else TIME=""; fi

# Everything printed is also kept in a log, which model/m3_checked.py reads at the end.
LOG="$(mktemp "${TMPDIR:-/tmp}/m3-exit-test.XXXXXX")"
trap 'rm -f "$LOG"' EXIT
out() { scrub | sed -e "s#$LOG#<log of this run>#g" | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
# Prints a command as it would be typed at the repository root, then runs it.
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
run "cargo prove --version"
run "rustc +succinct --version"
if [ -n "${PROTOC:-}" ]; then run "$PROTOC --version"; else run "protoc --version"; fi
run "python3 --version"
run "grep -A1 -E '^name = \"(sp1-sdk|sp1-build)\"' crates/sp1/Cargo.lock | grep -v '^--'"
run "grep -A2 -E '^name = \"(sp1-zkvm|sha2)\"' crates/guest/Cargo.lock | grep -v '^--'"

say "Build: the native command, then the SP1 side, which compiles the guest for RISC-V"
run "cargo build --release 2>&1 | tail -1"
run "(cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')"
# The guest program that was built: the size and SHA-256 of its file. It is built to be the same
# file in every folder the repository is checked out in (crates/sp1/build.rs,
# crates/guest/Cargo.toml); cycle counts and prover gas are figures of that program.
run "$SP1 program"

say "Tests first, natively: field arithmetic, the seed and the challenges against vectors made with Python integers; each check accepts the product and rejects a changed value; mode checked on the synthetic models"
run "cargo test --release -p intgpt2-check 2>&1 | grep -E '^test [a-z_:]+ \.\.\.|^test [a-z_:]+ - should panic \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'"
run "cargo test --release -p intgpt2-host --test checked 2>&1 | grep -E '^test [a-z_]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'"

say "Tests first, in the guest: both modes against native on the synthetic models; one wrong hinted value makes the guest fail; the guest program holds no path of this machine"
run "(cd crates/sp1 && cargo test --release 2>&1 | grep -E '^test [a-z_]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at')"

say "The request: 16 prompt tokens of the tracked prompt set, and the integer model's own greedy reply of 16 (the request of the M2 exit test)"
run "$INT commit --weights $W"
run "$INT make-request --weights $W --tokens $PROMPTS --id p01 --prompt 16 --new 16 > $REQUEST"
run "grep -v '^#' $REQUEST"
if cmp -s "$REQUEST" "$TRACKED"; then
  run "cmp $REQUEST $TRACKED && echo 'IDENTICAL: the request made from this weights file is the tracked request'"
else
  echo "NOTE: this weights file is not the recorded one (the converter uses floating point and gave" | out
  echo "      other integers on this machine), so the request differs from $TRACKED." | out
  echo "      The test goes on with the request made here." | out
fi

say "The witness: the native run that writes the hints, and the check of them run natively"
run "$INT witness --weights $W --request $REQUEST --out $HINTS 2>&1"
run "wc -c < $HINTS"
run "$SP1 check --weights $W --request $REQUEST --hints $HINTS 2>&1"

say "Clause 1: the same request passes in mode checked"
run "$INT request --weights $W --request $REQUEST 2>&1 | tee $OUT/native.txt"
run "$TIME$SP1 execute --weights $W --request $REQUEST --mode checked --hints $HINTS 2>&1 | tee $OUT/guest.txt"
# Since milestone M7 the guest commits SP1's Poseidon2 digest of the logits, which only crates/sp1
# computes natively; the native command names the logits by their SHA-256. So: the guest's digest
# must be the one crates/sp1 computes from the native logits, and the SHA-256 of those logits must
# be the one the native command printed. Five checks since M7: the digest of the hints is one.
native_digest="$(sed -n 's/^request .* logits \([0-9a-f]*\) values .*/\1/p' "$OUT/native.txt")"
sp1_sha256="$(sed -n 's/^native: sha256 of the logits //p' "$OUT/guest.txt")"
guest_digest="$(sed -n 's/^committed: digest of the logits //p' "$OUT/guest.txt")"
sp1_digest="$(sed -n 's/^native: digest of the logits //p' "$OUT/guest.txt")"
if [ -n "$native_digest" ] && [ "$native_digest" = "$sp1_sha256" ] \
   && [ -n "$guest_digest" ] && [ "$guest_digest" = "$sp1_digest" ] \
   && grep -q '^reply is the greedy reply: yes$' "$OUT/native.txt" \
   && grep -q '^guest: exit code 0,' "$OUT/guest.txt" \
   && grep -q '^committed: mode 1 ' "$OUT/guest.txt" \
   && grep -q '^RESULT execute mode=checked .* checks_passed=5 requests=1$' "$OUT/guest.txt"; then
  echo "IDENTICAL: the digest of the logits the guest committed in mode checked is the one of the native logits, $guest_digest, whose SHA-256 is the one the native command printed: $native_digest" | out
  echo "ACCEPTED: the guest ran to its end in mode checked: the hints have the length the request implies, every check passed, every hint was used, and every reply token is the top token of the logits before it" | out
else
  echo "MISMATCH: native '$native_digest' and '$sp1_sha256', guest '$guest_digest' and '$sp1_digest'" | out
  exit 1
fi

say "Clauses 2 and 3: the cycle count; cycles per multiply-accumulate of the check and per other value (derived from the lines above)"
run "python3 -I model/m3_checked.py $LOG"

say "Clause 3: what model/designs.py prints when it reads its rates from this run"
run "python3 -I model/designs.py $LOG | sed -n '/^== rates measured/,/^== design 2/p'"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
printf '\nM3 EXIT TEST PASSED\n' | out
