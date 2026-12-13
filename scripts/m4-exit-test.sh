#!/usr/bin/env bash
# Exit test of milestone M4 (plan/BUILD-PLAN.md): tamper tests. In SP1's local executor, a changed
# weight, a changed prompt token, a changed reply token and a changed hint each make the guest in
# mode checked fail, on GPT-2 124M, and each for the reason it should: the script prints one line
# per case with the change, the expected reason, the reason found and pass or FAIL.
# Everything is SP1's local executor; nothing is proved and no GPU is used. No security claim: a
# case that passes shows that this change was refused, and nothing about changes that were not
# tried. specs/SPEC-0002-checked-matmul.md is a draft.
#
# Run from anywhere:   scripts/m4-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up" (Rust, the SP1 toolchain 6.10.0, protoc, uv), and
#                      scripts/m1-setup.sh (GPT-2 124M and the integer weights file).
# Run time and memory: about 13 minutes once built; the script prints its own wall time at the
#                      end and the peak memory of the guest runs beside them. The recorded run is
#                      in research/runs/M4-exit-test.md.
#
# What it does, in order:
#   1. prints the machine and the tool versions;
#   2. builds the native command (crates/host) and the SP1 side (crates/sp1, which compiles the
#      guest of crates/guest for RISC-V), and says whether the guest program is the one the
#      cycle counts of milestone M3 were recorded with;
#   3. tests first, natively, on the synthetic models: the order of the hints, the cases, and a
#      sweep (crates/host/tests/tamper.rs); then the same cases and a seeded sample of changed
#      hints in the guest (crates/sp1/tests/tamper.rs);
#   4. the wider sweep on the three synthetic models, natively: every hinted value of one request
#      changed in four ways, with the counts printed;
#   5. makes the request of 16 + 16 tokens from the weights file, as the M2 and M3 exit tests do;
#   6. the cases on GPT-2 124M natively, which takes seconds and names each reason, and a small
#      seeded sample of changed hints, natively;
#   7. the exit test proper: every case on GPT-2 124M in the guest, cheapest first;
#   8. counts the cases per clause of the exit test, compares the control with the record of its
#      program (milestone M3's, M7's or M12's: crates/verifier's program since M12 is in the record
#      of M12), and prints the figures model/m4_tamper.py derives from the lines above.
# A case that does not end as expected stops the script with a non-zero exit code. Output is
# scrubbed of this machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m1_setup

W="$M1_WEIGHTS"
PROMPTS=tests/prompts/prompts.tokens.txt
TRACKED=tests/requests/gpt2-16x16.txt
OUT=out/m4
REQUEST="$OUT/gpt2-16x16.txt"
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
mkdir -p "$OUT"

# On macOS, /usr/bin/time -l also prints the peak memory footprint, which counts compressed pages.
if [ "$(uname -s)" = "Darwin" ]; then TIME="/usr/bin/time -l "; else TIME=""; fi

# Everything printed is also kept in a log, which model/m4_tamper.py reads at the end.
LOG="$(mktemp "${TMPDIR:-/tmp}/m4-exit-test.XXXXXX")"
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
# Milestone M4 changed the host side only, and ran the program of milestone M3. Since milestone M7
# the test runs the recorded program, the one crates/verifier/program.txt names, whose runs are in
# research/runs/M12-exit-test.md.
run "$SP1 program | tee $OUT/program.txt"
bytes="$(sed -n 's/^elf_bytes //p' crates/verifier/program.txt)"
sha="$(sed -n 's/^elf_sha256 //p' crates/verifier/program.txt)"
if [ "$(cat "$OUT/program.txt")" = "PROGRAM bytes=$bytes sha256=$sha" ] \
   && grep -qxF "$(cat "$OUT/program.txt")" research/runs/M12-exit-test.md; then
  echo "IDENTICAL: the guest program is the recorded one (crates/verifier/program.txt), and its runs are in research/runs/M12-exit-test.md" | out
else
  echo "MISMATCH: the guest program is not the one of crates/verifier/program.txt, or the record of milestone M12 has no run of it" | out
  exit 1
fi

say "Tests first, natively, on the synthetic models: the order of the hints as SPEC-0002 writes it is the order of the forward pass; every hinted value changed in turn is rejected by the check of its own place; every tamper case ends for the expected reason"
run "cargo test --release -p intgpt2-host --test tamper 2>&1 | grep -E '^test [a-z_0-9]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'"

say "Tests first, in the guest, on the synthetic models: every tamper case stops the guest for the expected reason, with exit code 1 and no public values; a seeded sample of changed hints; what a stop for another reason looks like to the harness; exit code 3; no exit code without gas estimation"
run "(cd crates/sp1 && cargo test --release --test tamper 2>&1 | grep -E '^test [a-z_0-9]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at')"

say "The wider sweep, natively: on each synthetic model, every hinted value of one request (a prompt of 4 tokens and the greedy reply of 5) changed in four ways, one value at a time. The native check and the guest share crates/check; this is not a run of the guest"
for m in synth-a synth-b synth-c; do
  run "$INT make-request --weights tests/fixtures/$m.bin --tokens tests/fixtures/$m.tokens.txt --id s0 --prompt 4 --new 5 > $OUT/$m-s0.txt"
  run "$SP1 sweep --weights tests/fixtures/$m.bin --request $OUT/$m-s0.txt --all 2>&1"
done

say "The request on GPT-2 124M: 16 prompt tokens of the tracked prompt set, and the integer model's own greedy reply of 16 (the request of the M2 and M3 exit tests)"
run "$INT commit --weights $W"
run "$INT make-request --weights $W --tokens $PROMPTS --id p01 --prompt 16 --new 16 > $REQUEST"
run "grep -v '^#' $REQUEST"
if cmp -s "$REQUEST" "$TRACKED"; then
  run "cmp $REQUEST $TRACKED && echo 'IDENTICAL: the request made from this weights file is the tracked request'"
  SAME_REQUEST=1
else
  echo "NOTE: this weights file is not the recorded one (the converter uses floating point and gave" | out
  echo "      other integers on this machine), so the request differs from $TRACKED." | out
  echo "      The test goes on with the request made here." | out
  SAME_REQUEST=0
fi

say "The cases on GPT-2 124M, natively: the steps of the guest run as native code on the changed inputs, with the first requirement that fails. Seconds, before any guest run"
run "$SP1 tamper --weights $W --request $REQUEST --native 2>&1"

say "A seeded sample of changed hints on GPT-2 124M, natively: two hinted values of each of the seven kinds of product, each changed in four ways"
run "$SP1 sweep --weights $W --request $REQUEST --per-kind 2 2>&1"

say "The exit test: every case on GPT-2 124M in the guest, in mode checked, cheapest first"
run "$TIME$SP1 tamper --weights $W --request $REQUEST 2>&1 | tee $OUT/tamper.txt"

say "The clauses of the exit test, counted from the lines above"
# A clause holds if every case of its group passed, and the group has the cases it should.
clause() {  # name of the clause, pattern of the case names, number of cases expected
  local passed failed
  passed="$(grep -cE "^CASE [0-9]+ pass $2 " "$OUT/tamper.txt" || true)"
  failed="$(grep -cE "^CASE [0-9]+ FAIL $2 " "$OUT/tamper.txt" || true)"
  if [ "$passed" = "$3" ] && [ "$failed" = 0 ]; then
    echo "CLAUSE holds: $1: $passed of $3 cases refused for the expected reason" | out
  else
    echo "CLAUSE FAILS: $1: $passed passed, $failed failed, $3 expected" | out
    CLAUSES_OK=0
  fi
}
CLAUSES_OK=1
clause "a changed weight makes the guest fail" "weight-[a-z-]+" 3
clause "a changed prompt token makes the guest fail" "prompt-[a-z-]+" 3
clause "a changed reply token makes the guest fail" "reply-[a-z-]+" 6
clause "a changed hint makes the guest fail" "hints?-[a-z0-9-]+" 15
for name in control another-model-with-its-own-commitment; do
  if grep -qE "^CASE [0-9]+ pass $name .* \| guest: exit code 0, " "$OUT/tamper.txt"; then
    echo "ACCEPTED, as it must be: $name" | out
  else
    echo "MISMATCH: $name did not end with exit code 0" | out
    CLAUSES_OK=0
  fi
done
if ! grep -qE '^TAMPER cases=29 passed=29 failed=0 ' "$OUT/tamper.txt"; then
  echo "MISMATCH: not 29 cases, all passed" | out
  CLAUSES_OK=0
fi
[ "$CLAUSES_OK" = 1 ] || exit 1

say "The control against the record of the program: the same program on the same request must execute the same cycles"
if [ "$SAME_REQUEST" = 1 ]; then
  run "python3 -I model/m4_tamper.py --control $LOG"
else
  echo "NOTE: skipped, because the request is not the recorded one." | out
fi

say "Figures derived from the lines above"
run "python3 -I model/m4_tamper.py $LOG"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
printf '\nM4 EXIT TEST PASSED\n' | out
