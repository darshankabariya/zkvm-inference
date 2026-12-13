#!/usr/bin/env bash
# Exit test of milestone M7 (plan/BUILD-PLAN.md, "Milestones M7 and M8"): a cheaper guest, measured
# in SP1's executor. With the program of M7, the one crates/verifier/program.txt names:
#   1. the requests tests/requests/gpt2-16x16.txt and gpt2-512x512.txt give the recorded replies in
#      mode checked with every check passing, and the logits are bit for bit those of the record of
#      milestone M3: the SHA-256 of the native logits is the one research/runs/M3-exit-test.md
#      records for the request, and the guest's digest of its logits is the native one;
#   2. mode plain still agrees with the native forward pass on 16 + 16;
#   3. the table of cycles and prover gas for M3 and after each change of M7, from the record
#      (python3 -I model/m7_guest.py), if the record exists.
# The other clauses of the exit test are other scripts, which scripts/test-all.sh runs beside this
# one: the tamper cases of M4 on 16 + 16 (scripts/m4-exit-test.sh) and the CPU proof of synth-c
# with the new key (scripts/m5-exit-test.sh). Everything is SP1's local executor; nothing is proved
# here and no GPU is used. No security claim: specs/SPEC-0002-checked-matmul.md is a draft.
#
# Run from anywhere:   scripts/m7-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up" (Rust, the SP1 toolchain 6.10.0, protoc, uv), and
#                      scripts/m1-setup.sh (GPT-2 124M and the integer weights file).
# Run time and memory: about 10 minutes once built, most of it the request of 512 + 512 tokens and
#                      mode plain; that request took a peak memory footprint of about 12.4 GB in the
#                      runs of research/runs/M7-exit-test.md. The script prints its own wall time.
# Output is scrubbed of this machine's paths so it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m1_setup

W="$M1_WEIGHTS"
OUT=out/m7/exit
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
M3=research/runs/M3-exit-test.md
mkdir -p "$OUT"
if [ "$(uname -s)" = "Darwin" ]; then TIME="/usr/bin/time -l "; else TIME=""; fi

LOG="$(mktemp "${TMPDIR:-/tmp}/m7-exit-test.XXXXXX")"
trap 'rm -f "$LOG"' EXIT
out() { scrub | sed -e "s#$LOG#<log of this run>#g" | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; bash -c "set -o pipefail; $*" 2>&1 | out; }
fail() { echo "MISMATCH: $*" | out; exit 1; }

say "Machine"
run "uname -mrs; sysctl -n machdep.cpu.brand_string hw.memsize 2>/dev/null || true"
say "Tool versions"
run "rustc --version; cargo --version; cargo prove --version; rustc +succinct --version"

say "Build: the native command, then the SP1 side, which compiles the guest for RISC-V; the guest program must be the one crates/verifier/program.txt names"
run "cargo build --release 2>&1 | tail -1"
run "(cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')"
run "$SP1 program | tee $OUT/program.txt"
bytes="$(sed -n 's/^elf_bytes //p' crates/verifier/program.txt)"
sha="$(sed -n 's/^elf_sha256 //p' crates/verifier/program.txt)"
[ "$(cat "$OUT/program.txt")" = "PROGRAM bytes=$bytes sha256=$sha" ] \
  || fail "the guest program is not the one of crates/verifier/program.txt"
echo "IDENTICAL: the guest program is the one of crates/verifier/program.txt, whose key the verifier has" | out
# The file pairs the guest's file with the hash of its verifying key; model/m5_proof.py reads the pair from here.
run "grep -v '^#' crates/verifier/program.txt"

for size in 16x16 512x512; do
  request="tests/requests/gpt2-$size.txt"
  hints="$OUT/hints-$size.bin"
  p="${size%x*}"
  say "Clause 1, request $request in mode checked: the native reference, the witness, then the guest"
  run "$INT request --weights $W --request $request 2>&1 | tee $OUT/native-$size.txt"
  run "$INT witness --weights $W --request $request --out $hints 2>&1 | grep -E '^hints |greedy'"
  run "$TIME$SP1 execute --weights $W --request $request --mode checked --hints $hints 2>&1 | grep -E 'RESULT|REGION|SYSCALL|MISMATCH|REJECTED|check:|guest|committed:|native|^hints |^seed |CHECKED|maximum resident|peak memory footprint| real ' | tee $OUT/guest-$size.txt"
  recorded="$(sed -n "s/^request prompt $p reply $p logits \([0-9a-f]*\) values .*/\1/p" "$M3" | head -1)"
  native="$(sed -n 's/^request .* logits \([0-9a-f]*\) values .*/\1/p' "$OUT/native-$size.txt")"
  sp1_sha256="$(sed -n 's/^native: sha256 of the logits //p' "$OUT/guest-$size.txt")"
  guest="$(sed -n 's/^committed: digest of the logits //p' "$OUT/guest-$size.txt")"
  sp1_digest="$(sed -n 's/^native: digest of the logits //p' "$OUT/guest-$size.txt")"
  [ -n "$recorded" ] || fail "$M3 records no digest of the logits of $p + $p tokens"
  [ "$native" = "$recorded" ] || fail "the native logits have the sha256 $native, the record of M3 $recorded"
  [ "$sp1_sha256" = "$recorded" ] || fail "crates/sp1's native logits have the sha256 $sp1_sha256"
  [ -n "$guest" ] && [ "$guest" = "$sp1_digest" ] || fail "the guest's digest of the logits $guest, native $sp1_digest"
  grep -q '^reply is the greedy reply: yes$' "$OUT/native-$size.txt" || fail "the reply is not the greedy reply"
  grep -q '^guest: exit code 0,' "$OUT/guest-$size.txt" || fail "the guest did not end with exit code 0"
  grep -q '^committed: mode 1 ' "$OUT/guest-$size.txt" || fail "the guest did not commit mode checked"
  grep -q '^RESULT execute mode=checked .* checks_passed=5 requests=1$' "$OUT/guest-$size.txt" || fail "not every check passed"
  echo "IDENTICAL: the native logits have the SHA-256 that the record of milestone M3 has for this request, $recorded, and the guest's digest of its logits is the native one, $guest" | out
  echo "ACCEPTED: the guest ran to its end in mode checked: the hints have the length the request implies, their digest is the native one, every check passed, every hint was used, and every reply token is the top token of the logits before it" | out
done

say "Clause 2: mode plain on 16 + 16 still agrees with the native forward pass"
run "$TIME$SP1 execute --weights $W --request tests/requests/gpt2-16x16.txt 2>&1 | grep -E 'RESULT|MISMATCH|check:|guest|committed:|native|maximum resident|peak memory footprint| real ' | tee $OUT/plain-16x16.txt"
grep -q '^RESULT execute mode=plain .* checks_passed=3 requests=1$' "$OUT/plain-16x16.txt" || fail "mode plain does not agree with native"
grep -q '^guest: exit code 0,' "$OUT/plain-16x16.txt" || fail "mode plain did not end with exit code 0"
echo "IDENTICAL: in mode plain the guest commits the native digest of the logits, and accepts the greedy reply" | out

say "Clause 3: cycles and prover gas of M3 and after each change, from the record"
if [ -f research/runs/M7-exit-test.md ]; then
  run "python3 -I model/m7_guest.py"
else
  echo "NOTE: research/runs/M7-exit-test.md does not exist yet; the table is derived from it once it does" | out
fi

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
printf '\nM7 EXIT TEST PASSED\n' | out
