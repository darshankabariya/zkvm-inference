#!/usr/bin/env bash
# Exit test of milestone M10, part A (plan/BUILD-PLAN.md, "Milestone M10"): a second architecture, the
# integer Gemma 3 of specs/SPEC-0004-integer-gemma3.md, on the laptop. Nothing here needs a GPU or costs
# money; part B, the proofs on a rented GPU machine, is scripts/m10-gpu-runs.sh. Gemma 3 270M is Google's
# model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms), which bind whoever runs
# scripts/m10-setup.sh and this.
#
# Prerequisites: BUILDING.md, "Set up" (Rust, uv, the SP1 toolchain 6.10.0, protoc), and
#                scripts/m10-setup.sh (the Python environment, the download of Gemma 3 270M, the
#                conversion). Nothing may be uncommitted: the table of step 9 is made from HEAD.
# Run time:      about three quarters of an hour on the recorded machine, most of it the tamper cases;
#                the full request needs about 20 GB of memory for a few minutes
#                (research/runs/M10-exit-test.md).
#
# What it does, in the order of the plan's part A. It stops at the first thing that is not as it should be.
#   1. the machine and the tools; SPEC-0004 says Draft; the model's files have the pinned SHA-256;
#   2. the two guest programs: that of the integer GPT-2 must be the recorded one
#      (crates/verifier/program.txt) and a program of the record of milestone M12, and the second must be
#      the one of crates/verifier-gemma3/program.txt; the tests of crates/sp1 that hold this;
#   3. three implementations: the NumPy reference and the Rust command print the same digests for the
#      20 prompts, for their greedy replies and for one sequence of 1,024 tokens, which is longer than
#      the window of a local block; the Python tests hold the NumPy reference to plain integers on the
#      synthetic models, and the float copy and the window to transformers;
#   4. fidelity: top-token agreement with the float model, with the stop rule at 80 %;
#   5. the guest in mode checked in SP1's executor on the requests of 16 + 16 and 512 + 512 tokens, with
#      its PROGRAM line, cycles, prover gas and REGION lines; the stop rule at four times the cycles of
#      GPT-2's program of M7;
#   6. the tamper cases on the request of 16 + 16 tokens, natively and through the guest;
#   7. a proof of the second guest on a synthetic model with SP1's CPU prover, accepted by the second
#      verifier and refused by the first; the proofs and files the second verifier must refuse;
#   8. the figures that model/m10_gemma3.py derives from the specification, from the converter's report
#      and from the lines above;
#   9. what the second architecture touched: model/m10_touched.py.
# No security claim: a tamper case or a refusal that passes shows that this change was refused, and
# nothing about changes that were not tried. A CPU proof of a synthetic model says nothing about Gemma
# and predicts no GPU.
#
# Everything printed is also kept in a log, which the scripts of step 8 read. Output is scrubbed of this
# machine's paths so that it can be saved.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m10_setup
if [ -n "$(git status --porcelain)" ]; then
  echo "there are uncommitted changes; the table of what was touched is made from HEAD" >&2
  exit 1
fi

W="$M10_WEIGHTS"
G="$GEMMA3_DIR"
PROMPTS=tests/prompts/gemma3.prompts.tokens.txt
LONG=tests/prompts/gemma3.long.tokens.txt
OUT=out/m10
P="$OUT/proofs"
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
VERIFY=crates/verifier-gemma3/target/release/intgpt2-verify
FIRST=crates/verifier/target/release/intgpt2-verify
PY="$M1_PYTHON"
OTHER=spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io
ONE="env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1"
GUARD="scripts/m5-guard.sh 1200 17"
mkdir -p "$OUT" "$P"
rm -rf "$P/changed"
rm -f "$P"/*.proof

if [ "$(uname -s)" = "Darwin" ]; then TIME="/usr/bin/time -l "; else TIME=""; fi

LOG="$(mktemp "${TMPDIR:-/tmp}/m10-exit-test.XXXXXX")"
trap 'rm -f "$LOG"' EXIT
out() { scrub | sed -e "s#$LOG#<log of this run>#g" | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
run() { printf '$ %s\n' "$*" | out; bash -c "set -o pipefail; $*" 2>&1 | out; }
# Of what /usr/bin/time prints, only the wall time and the two lines on memory are kept.
run_timed() {
  printf '$ %s\n' "$*" | out
  bash -c "set -o pipefail; $*" 2>&1 |
    { grep -vE '^ +[0-9]+ +(average|page|swaps|block|messages|signals|voluntary|involuntary|instructions|cycles)' || true; } | out
}
# What is kept of the output of cargo test: a line per test, the totals, and any failure.
TESTS="grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'"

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
run "$PY -I -c 'import sys, numpy, torch, transformers, tokenizers, sentencepiece; print(\"python\", sys.version.split()[0], \"numpy\", numpy.__version__, \"torch\", torch.__version__, \"transformers\", transformers.__version__, \"tokenizers\", tokenizers.__version__, \"sentencepiece\", sentencepiece.__version__)'"
run "grep -A1 -E '^name = \"(sp1-sdk|sp1-zkvm|sp1-verifier)\"' crates/sp1/Cargo.lock crates/guest-gemma3/Cargo.lock crates/verifier-gemma3/Cargo.lock | grep version | sort | uniq -c"

say "SPEC-0004 is written, and says Draft"
run "grep -m1 '^Status: \*\*Draft\*\*' specs/SPEC-0004-integer-gemma3.md"
run "grep -c '^## ' specs/SPEC-0004-integer-gemma3.md"

say "Inputs: the model's files, the weights file, the tracked token ids"
run "(cd $G && shasum -a 256 model.safetensors tokenizer.model ref/config.json tokenizer.json)"
run "grep -c -E '^(model.safetensors|tokenizer.model|config.json|tokenizer.json) ' scripts/m10-setup.sh"
for name in model.safetensors tokenizer.model tokenizer.json; do
  grep -q -E "^$name [0-9]+ (sha256 )?$(sha256_of "$G/$name")\$" scripts/m10-setup.sh ||
    { echo "MISMATCH: $G/$name is not the file that scripts/m10-setup.sh pins" | out; exit 1; }
done
grep -q "^GOOGLE_CONFIG_SHA256=$(sha256_of "$G/ref/config.json")\$" scripts/m10-setup.sh ||
  { echo "MISMATCH: $G/ref/config.json is not the file that scripts/m10-setup.sh makes" | out; exit 1; }
echo "IDENTICAL: the four files have the SHA-256 that scripts/m10-setup.sh pins; the first two are those Hugging Face publishes for google/gemma-3-270m, and config.json is Google's, made again (research/evidence/gemma3-findings.md, G1)" | out
run "wc -c $G/model.safetensors $W"
run "$PY -I -m intgpt2.gemma3.tokens check --tokenizer-model $G/tokenizer.model --tokenizer-json $G/tokenizer.json --text tests/prompts/prompts.json --out $PROMPTS --min-tokens 32"
run "$PY -I -m intgpt2.gemma3.tokens check --tokenizer-model $G/tokenizer.model --tokenizer-json $G/tokenizer.json --text convert/calibration/calibration.json --out convert/calibration/gemma3.calibration.tokens.txt"
run "$PY -I -m intgpt2.gemma3.tokens long --tokens $PROMPTS --out $LONG --check"

say "Build: the native command, the SP1 side, which compiles both guests for RISC-V, and the two verifiers, which are one source"
run "cargo build --release 2>&1 | tail -1"
run "(cd crates/sp1 && cargo build --release --locked 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')"
run "env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'"
run "env -u PROTOC cargo build --release --locked --manifest-path crates/verifier-gemma3/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'"
run "$INT commit --weights $W"

say "The two guest programs. The first, of the integer GPT-2, must still be the recorded one"
run "$SP1 program | tee $OUT/program-gpt2.txt"
bytes="$(sed -n 's/^elf_bytes //p' crates/verifier/program.txt)"
sha="$(sed -n 's/^elf_sha256 //p' crates/verifier/program.txt)"
if [ "$(cat "$OUT/program-gpt2.txt")" = "PROGRAM bytes=$bytes sha256=$sha" ] \
   && grep -qxF "$(cat "$OUT/program-gpt2.txt")" research/runs/M12-exit-test.md; then
  echo "IDENTICAL: the guest program of the integer GPT-2 is the recorded one (crates/verifier/program.txt), and its runs are in research/runs/M12-exit-test.md" | out
else
  echo "MISMATCH: the guest program of the integer GPT-2 is not the one of crates/verifier/program.txt, or the record of milestone M12 has no run of it" | out
  exit 1
fi
run "$SP1 vkey > $OUT/vkey-gpt2.txt && cmp $OUT/vkey-gpt2.txt crates/verifier/program.txt && echo 'IDENTICAL: its verifying key is the one the first verifier has'"
run "git diff --stat $(python3 -I -c 'import re; print(re.search(r"^BASE = \"([0-9a-f]+)\"", open("model/m10_touched.py").read(), re.M).group(1))') HEAD -- crates/guest crates/claim crates/verifier/src crates/verifier/program.txt ':(exclude)crates/guest/Cargo.toml' ':(exclude)crates/claim/Cargo.toml' | tail -1; echo \"(no line above: nothing under crates/guest, crates/claim, crates/verifier/src or its program.txt changed since milestone M10 started, but for the licence field that milestone M11 added to the two manifests left out here; the lines above show that the program is the same file)\""
say "The second, of the integer Gemma 3"
run "$SP1 program --arch gemma3 | tee $OUT/program-gemma3.txt"
bytes="$(sed -n 's/^elf_bytes //p' crates/verifier-gemma3/program.txt)"
sha="$(sed -n 's/^elf_sha256 //p' crates/verifier-gemma3/program.txt)"
[ "$(cat "$OUT/program-gemma3.txt")" = "PROGRAM bytes=$bytes sha256=$sha" ] ||
  { echo "MISMATCH: the second guest program is not the one of crates/verifier-gemma3/program.txt" | out; exit 1; }
run "$SP1 vkey --arch gemma3 > $OUT/vkey-gemma3.txt && cmp $OUT/vkey-gemma3.txt crates/verifier-gemma3/program.txt && grep -v '^#' $OUT/vkey-gemma3.txt && echo 'IDENTICAL: its verifying key is the one the second verifier has'"
run "$VERIFY program | cmp - crates/verifier-gemma3/program.txt && $FIRST program | cmp - crates/verifier/program.txt && echo 'each verifier has its own program file built in'"
run "for f in lib main program request; do cmp crates/verifier/src/\$f.rs crates/verifier-gemma3/src/\$f.rs && readlink crates/verifier-gemma3/src/\$f.rs; done"

say "Tests of the second architecture that need no download: the Rust forward pass against the vectors and the synthetic models of the NumPy reference; the host commands, the witness against the hints of the NumPy forward pass, the order of the hints written from SPEC-0004 against the forward pass, a sweep over every hint and the tamper cases, natively; the hint count that crates/check takes from a model's sizes"
run "cargo test --release -p intgemma3-model 2>&1 | $TESTS"
run "cargo test --release -p intgpt2-host --test gemma3 2>&1 | $TESTS"
run "cargo test --release -p intgpt2-check --lib 2>&1 | grep -E 'shape_tests|^test result: .* [1-9][0-9]* passed|FAILED'"
say "The same in Python: the NumPy reference against plain integers, the window, the check a second time in Python, the tracked fixtures and vectors"
run "$PY -I -m unittest discover -s convert/tests -p 'test_gemma3.py' 2>&1 | tail -3"
say "In the guest, on the synthetic models: the first program is still the recorded one; the second is built like the first; both modes equal the native forward pass; each guest refuses the claims of the other; the 29 tamper cases and a seeded sample of changed hints"
run "(cd crates/sp1 && cargo test --release --test gemma3 --test program 2>&1 | $TESTS)"

say "Three implementations agree bit for bit on the real model: the 20 prompts, every stage"
run "$PY -I -m intgpt2.run digests --weights $W --tokens $PROMPTS --layers > $OUT/numpy-digests.txt"
run "$INT digests --weights $W --tokens $PROMPTS --layers > $OUT/rust-digests.txt"
run "cmp $OUT/numpy-digests.txt $OUT/rust-digests.txt && echo 'IDENTICAL: every digest of the NumPy run equals that of the Rust run'"
run "grep -c '^stage' $OUT/rust-digests.txt"
run "grep -v '^stage' $OUT/rust-digests.txt | sed -n '1,4p;\$p'"
say "The same for the greedy replies of 16 tokens"
run "$PY -I -m intgpt2.run greedy --weights $W --tokens $PROMPTS --new 16 > $OUT/numpy-greedy.txt"
run "$INT greedy --weights $W --tokens $PROMPTS --new 16 > $OUT/rust-greedy.txt"
run "cmp $OUT/numpy-greedy.txt $OUT/rust-greedy.txt && echo 'IDENTICAL: the greedy replies of the NumPy run equal those of the Rust run'"
say "The same for one sequence of 1,024 tokens, twice the window of a local block"
run "$PY -I -m intgpt2.run digests --weights $W --tokens $LONG --layers > $OUT/numpy-long.txt"
run "$INT digests --weights $W --tokens $LONG --layers > $OUT/rust-long.txt"
run "cmp $OUT/numpy-long.txt $OUT/rust-long.txt && echo 'IDENTICAL: every digest of the NumPy run equals that of the Rust run'"
run "grep -v '^stage' $OUT/rust-long.txt | tail -2"
say "Against the digests recorded on the development machine (tests/expected/)"
if [ "$(sha256_of "$W")" = "$(sed -n 's/^commitment //p' tests/expected/gemma3-int.digests.txt)" ]; then
  run "grep -v '^stage' $OUT/rust-digests.txt | cmp - tests/expected/gemma3-int.digests.txt && echo 'same weights file as recorded, same digests on the 20 prompts'"
  run "grep -v '^stage' $OUT/rust-long.txt | cmp - tests/expected/gemma3-int.long.digests.txt && echo 'same digests on the 1,024-token sequence'"
  run "cmp $OUT/rust-greedy.txt tests/expected/gemma3-int.greedy.txt && echo 'same greedy replies'"
else
  echo "NOTE: this machine's converter wrote another weights file than the recorded one (SPEC-0004, section 8); the recorded digests are not compared" | out
fi

say "The float copy of the converter and the window of the local blocks, against transformers; the token ids against the model's tokenizer"
run "$PY -I -m unittest discover -s convert/tests_download -p 'test_gemma3.py' 2>&1 | grep -v 'Redirects are currently' | tail -3"

say "Fidelity: top-token agreement with the float model, teacher-forced, every position of the 20 prompts"
run "$PY -I -m intgpt2.gemma3.floatref --model-dir $G/ref --prompts $PROMPTS --reply-tokens 16 --out $OUT/float-ref.json 2>&1 | grep -v 'Redirects are currently'"
run "$PY -I -m intgpt2.fidelity --weights $W --prompts $PROMPTS --float $OUT/float-ref.json --json $OUT/fidelity.json --fail-below 80"

say "The requests: 16 prompt tokens of the first prompt and 512 of the long sequence, each with the integer model's own greedy reply"
run "$INT make-request --weights $W --tokens $PROMPTS --id p01 --prompt 16 --new 16 > $OUT/gemma3-16x16.txt"
run "grep -v '^#' $OUT/gemma3-16x16.txt"
run "$INT make-request --weights $W --tokens $LONG --id long1024 --prompt 512 --new 512 > $OUT/gemma3-512x512.txt"
if [ "$(sha256_of "$W")" = "$(sed -n 's/^commitment //p' tests/expected/gemma3-int.digests.txt)" ]; then
  run "cmp $OUT/gemma3-16x16.txt tests/requests/gemma3-16x16.txt && cmp $OUT/gemma3-512x512.txt tests/requests/gemma3-512x512.txt && echo 'IDENTICAL: the requests made from this weights file are the tracked requests'"
fi

say "16 + 16 tokens: the witness, then the guest in mode checked in SP1's executor"
run "$INT witness --weights $W --request $OUT/gemma3-16x16.txt --out $OUT/hints-16x16.bin 2>&1"
run "$INT request --weights $W --request $OUT/gemma3-16x16.txt 2>&1"
run_timed "$TIME$SP1 execute --weights $W --request $OUT/gemma3-16x16.txt --mode checked --hints $OUT/hints-16x16.bin 2>&1"

say "512 + 512 tokens, the full request: the witness, then the guest in mode checked in SP1's executor"
run_timed "$TIME$INT witness --weights $W --request $OUT/gemma3-512x512.txt --out $OUT/hints-512x512.bin 2>&1"
run_timed "$TIME$SP1 execute --weights $W --request $OUT/gemma3-512x512.txt --mode checked --hints $OUT/hints-512x512.bin 2>&1"
rm -f "$OUT/hints-512x512.bin"

say "The tamper cases on the request of 16 + 16 tokens, natively"
run "$SP1 tamper --weights $W --request $OUT/gemma3-16x16.txt --native 2>&1"
say "The same cases through the guest"
run_timed "$TIME$SP1 tamper --weights $W --request $OUT/gemma3-16x16.txt 2>&1 | tee $OUT/tamper.txt"
grep -qE '^TAMPER cases=29 passed=29 failed=0 ' "$OUT/tamper.txt" ||
  { echo "MISMATCH: a tamper case did not end as expected" | out; exit 1; }
for kind in "hint-product-[1-7]" "weight-" "prompt-" "reply-"; do
  n="$(grep -cE "^CASE [0-9]+ pass $kind" "$OUT/tamper.txt" || true)"
  echo "cases named $kind: $n passed" | out
  [ "$n" -ge 3 ] || { echo "MISMATCH: too few cases of this kind" | out; exit 1; }
done
say "A seeded sample of changed hints, natively: each must be rejected by the check of its place"
run "$SP1 sweep --weights $W --request $OUT/gemma3-16x16.txt --per-kind 2 2>&1"

say "A proof with SP1's CPU prover: which synthetic model. The same request, 4 prompt tokens of sequence s0 and the greedy reply of 5, on each of the three, in SP1's executor"
for m in gemma3-synth-a gemma3-synth-b gemma3-synth-c; do
  run "$INT make-request --weights tests/fixtures/$m.bin --tokens tests/fixtures/$m.tokens.txt --id s0 --prompt 4 --new 5 > $P/$m-4x5.txt"
  run "$INT witness --weights tests/fixtures/$m.bin --request $P/$m-4x5.txt --out $P/hints-$m-4x5.bin 2>&1 | grep '^hints '"
  run "$SP1 execute --weights tests/fixtures/$m.bin --request $P/$m-4x5.txt --mode checked --hints $P/hints-$m-4x5.bin 2>&1 | grep '^RESULT'"
done
# The files have the names that the tests of the verifier read (crates/verifier/tests/real.rs).
SW=tests/fixtures/gemma3-synth-c.bin
REQUEST="$P/synth-c-4x5.txt"
HINTS="$P/hints-gemma3-synth-c-4x5.bin"
cp "$P/gemma3-synth-c-4x5.txt" "$REQUEST"
run "grep -v '^#' $REQUEST"
say "The real proof: the second guest in mode checked on gemma3-synth-c, compressed, with SP1's CPU prover"
run_timed "$ONE $GUARD ${TIME}$SP1 prove --weights $SW --request $REQUEST --hints $HINTS --proof $P/synth-c.proof --prover cpu --kind compressed --count 2>&1"
COMMITMENT="$(sed -n 's/^commitment //p' tests/fixtures/gemma3-synth-c.greedy.txt)"
say "It is accepted by the second verifier, which is the verifier's code built with the second program's file"
run_timed "${TIME}$VERIFY --proof $P/synth-c.proof --request $REQUEST --commitment $COMMITMENT --semantics intgemma3-v1 2>&1"
say "It is refused by the first verifier, for its program"
run "$FIRST --proof $P/synth-c.proof --request $REQUEST --commitment $COMMITMENT --semantics intgemma3-v1 2>&1 | tail -1 || true"
say "A proof of the first guest, on the synthetic model synth-c of the integer GPT-2, the same kind of request: accepted by the first verifier, and one of the proofs the second must refuse"
GPT2_COMMITMENT="$(sed -n 's/^commitment //p' tests/fixtures/synth-c.greedy.txt)"
run "$INT make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s0 --prompt 4 --new 5 > $P/gpt2-synth-c-4x5.txt"
run "$INT witness --weights tests/fixtures/synth-c.bin --request $P/gpt2-synth-c-4x5.txt --out $P/hints-gpt2-synth-c-4x5.bin 2>&1 | grep '^hints '"
run_timed "$ONE $GUARD ${TIME}$SP1 prove --weights tests/fixtures/synth-c.bin --request $P/gpt2-synth-c-4x5.txt --hints $P/hints-gpt2-synth-c-4x5.bin --proof $P/first-program.proof --prover cpu --kind compressed 2>&1 | grep -E '^(the guest program|proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'"
run "$FIRST --proof $P/first-program.proof --request $P/gpt2-synth-c-4x5.txt --commitment $GPT2_COMMITMENT 2>&1 | tail -1"

say "The other proofs that the second verifier must refuse: a core proof of the same run; a run that stopped (one hinted value changed; exit code 1); a proof of a program that is neither guest, the trivial guest of milestone M0; SP1's mock, which is no proof"
run "(cd spike/m0 && cargo build --release 2>&1 | grep -E '^(error|    Finished)')"
run_timed "$ONE $GUARD ${TIME}$SP1 prove-elf --elf $OTHER --u32 0 --proof $P/other-program.proof --prover cpu --kind compressed 2>&1 | grep -E '^(proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'"
run_timed "$ONE $GUARD ${TIME}$SP1 prove --weights $SW --request $REQUEST --hints $HINTS --proof $P/synth-c-core.proof --prover cpu --kind core --count 2>&1 | grep -E '^(proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'"
run "python3 -I -c \"d = bytearray(open('$HINTS', 'rb').read()); d[0] ^= 1; open('$P/hints-changed.bin', 'wb').write(d)\""
run_timed "$ONE $GUARD ${TIME}$SP1 prove --weights $SW --request $REQUEST --hints $P/hints-changed.bin --proof $P/stopped.proof --prover cpu --kind compressed --count --unchecked 2>&1 | grep -E '^(NOTE|executor|proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'"
run "$SP1 prove --weights $SW --request $REQUEST --hints $HINTS --proof $P/mock.proof --prover mock 2>&1 | grep -E '^(SP1|proof file|RESULT)'"
run "python3 -I tests/m5/change.py $P"

CASES=0
FAULTS=0
case_() {  # expected last line starts with this, arguments of intgpt2-verify
  local want="$1" last code=0
  shift
  printf '$ %s %s\n' "$VERIFY" "$*" | out
  "$VERIFY" "$@" > "$P/case.txt" 2>&1 || code=$?
  last="$(tail -1 "$P/case.txt")"
  echo "$last" | out
  CASES=$((CASES + 1))
  case "$want:$code:$last" in
    VERIFIED:0:VERIFIED) echo "CASE $CASES pass: accepted, exit code 0" | out ;;
    REFUSED*:1:"$want"*) echo "CASE $CASES pass: refused for the expected reason, exit code 1" | out ;;
    *) echo "CASE $CASES FAIL: expected '$want', exit code $code" | out; FAULTS=$((FAULTS + 1)) ;;
  esac
}
OTHER_COMMITMENT="$(sed -n 's/^commitment //p' "$P/changed/commitment.txt")"
PR="$P/synth-c.proof"
C="$P/changed"
S=(--semantics intgemma3-v1)
say "The second verifier on changed claims, changed public values, changed and truncated proofs, a proof of another program and one of the first guest, a run that did not end with exit code 0, a proof of another kind, and a mock"
case_ "VERIFIED" --proof "$PR" --request "$REQUEST" --commitment "$COMMITMENT" "${S[@]}" --mode checked
case_ "REFUSED claim-mode:" --proof "$PR" --request "$REQUEST" --commitment "$COMMITMENT" "${S[@]}" --mode plain
case_ "REFUSED claim-commitment:" --proof "$PR" --request "$C/commitment.txt" --commitment "$OTHER_COMMITMENT" "${S[@]}"
case_ "REFUSED claim-semantics:" --proof "$PR" --request "$C/semantics.txt" --commitment "$COMMITMENT" --semantics intgpt2-v2
case_ "REFUSED claim-prompt:" --proof "$PR" --request "$C/prompt.txt" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED claim-reply:" --proof "$PR" --request "$C/reply.txt" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED public-values:" --proof "$C/public-values.proof" --request "$C/reply.txt" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED proof:" --proof "$C/flipped.proof" --request "$REQUEST" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED file:" --proof "$C/half.proof" --request "$REQUEST" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED file:" --proof "$C/short.proof" --request "$REQUEST" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED program:" --proof "$P/other-program.proof" --request "$REQUEST" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED program:" --proof "$P/first-program.proof" --request "$P/gpt2-synth-c-4x5.txt" --commitment "$GPT2_COMMITMENT" --semantics intgpt2-v1
case_ "REFUSED exit-code:" --proof "$P/stopped.proof" --request "$REQUEST" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED kind:" --proof "$P/synth-c-core.proof" --request "$REQUEST" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED shape:" --proof "$P/mock.proof" --request "$REQUEST" --commitment "$COMMITMENT" "${S[@]}"
case_ "REFUSED request:" --proof "$PR" --request "$REQUEST" --commitment "$OTHER_COMMITMENT" "${S[@]}"
echo "VERIFIER cases=$CASES faults=$FAULTS" | out
[ "$FAULTS" = 0 ] && [ "$CASES" = 16 ] || { echo "MISMATCH: a case did not end as expected" | out; exit 1; }

say "The same proofs as tests of the second verifier, with the sweeps of the first one's tests: every byte of the public values, a seeded sample of places of the proof, every field of the statement inside the proof"
run "(cd crates/verifier-gemma3 && INTGPT2_PROOFS=$ROOT/$P cargo test --release --test real -- --ignored --nocapture 2>&1 | grep -E '^REFUSALS|^test [a-z_0-9:]+ \.\.\.|^test result|FAILED|panicked at .*tests/')"

say "Derived figures: from the specification"
run "python3 -I model/m10_gemma3.py"
say "What the converter saw on the calibration text when scripts/m10-setup.sh made the weights file of this checkout (SPEC-0004, section 8)"
run "python3 -I model/m10_gemma3.py --calibration"
say "Derived figures: from the runs above, beside GPT-2 124M with the program of milestone M7"
run "python3 -I model/m10_gemma3.py --runs $LOG"
say "Derived figures: the tamper cases"
run "python3 -I model/m10_gemma3.py --tamper $LOG"

say "What the second architecture touched"
run "git rev-parse HEAD"
run "python3 -I model/m10_touched.py"

printf '\nwall time of this script: %d s\n' "$SECONDS" | out
printf '\nM10 EXIT TEST, PART A, PASSED\n' | out
