#!/usr/bin/env bash
# Exit test of milestone M5, PART A (plan/BUILD-PLAN.md): everything about the first proof that can be
# done on this machine, at no cost, before a GPU is rented. Part B, a proof of a short request of
# GPT-2 124M, is made on the rented GPU machine with scripts/m5-gpu-run.sh.
#
# A real proof is made here, with SP1's CPU prover: of the checked guest on a small SYNTHETIC model
# with random weights. It says nothing about GPT-2 and does not predict a GPU. No security claim: a
# refusal below shows that this change was refused, and nothing about changes that were not tried.
#
# Run from anywhere:   scripts/m5-exit-test.sh
# Prerequisites:       BUILDING.md, "Set up" (Rust, the SP1 toolchain 6.10.0, protoc, uv), and
#                      scripts/m1-setup.sh (the integer weights file, for the bundle). Nothing may be
#                      uncommitted: the bundle is made from HEAD.
# Run time and memory: the script prints its own wall time at the end, and the memory of the proofs
#                      beside them; the recorded run is in research/runs/M5-exit-test.md. A proof is
#                      stopped if it takes more than 20 minutes or 17 GiB (scripts/m5-guard.sh).
#
# What it does, in order:
#   1. prints the machine and the tool versions;
#   2. builds the native command, crates/verifier, crates/sp1 and spike/m0 (whose trivial guest is the
#      "other program"), and requires the guest program to be the one of the record of milestone M3
#      and its verifying key to be the tracked one (crates/verifier/program.txt);
#   3. tests that need no proof: crates/verifier on forged files, the command prove with SP1's mock,
#      the scripts for the GPU machine on made-up input, model/m5_proof.py on made-up lines;
#   4. counts the cycles of the same small request on the three synthetic models, to choose the one
#      with the fewest;
#   5. makes the proofs with SP1's CPU prover: compressed and core of that request, compressed of a
#      run that stops with exit code 1, compressed of another program; and SP1's mock;
#   6. verifies them with intgpt2-verify: the honest one must be VERIFIED, and every changed claim,
#      changed public value, changed, truncated, foreign or failed proof must be REFUSED, for the
#      expected reason; then the same and sweeps over changed places as tests
#      (crates/verifier/tests/real.rs);
#   7. the scripts for the GPU machine as far as they run here: the bundle, the build from the
#      unpacked bundle with the cuda feature and without a build of the guest, and a whole run of
#      scripts/m5-gpu-run.sh with the CPU prover and a stand-in for nvidia-smi;
#   8. prints the figures model/m5_proof.py derives from the lines above.
# Anything that does not end as expected stops the script with a non-zero exit code. Output is
# scrubbed of this machine's paths so it can be saved. The proofs are in out/m5, ignored by git.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m1_setup
if [ -n "$(git status --porcelain)" ]; then
  echo "there are uncommitted changes; the bundle of step 7 is made from HEAD" >&2
  exit 1
fi

OUT=out/m5
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
VERIFY=crates/verifier/target/release/intgpt2-verify
REQUEST="$OUT/synth-c-4x5.txt"
HINTS="$OUT/hints-synth-c-4x5.bin"
WEIGHTS=tests/fixtures/synth-c.bin
OTHER=spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io
# One worker of each kind instead of SP1's two to eight, so that the proofs fit in memory beside
# everything else on a laptop (crates/prover/src/worker/config.rs at SP1 6.10.0).
ONE="env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1"
GUARD="scripts/m5-guard.sh 1200 17"
mkdir -p "$OUT"
# What this script made before. Anything else in out/m5, such as a proof copied back from the GPU
# machine (gpu-*), is left alone: this script writes no file of such a name there.
rm -rf "$OUT/changed" "$OUT/unpacked" "$OUT/stand-in" "$OUT/cpu-run"
rm -f "$OUT/synth-c.proof" "$OUT/synth-c-core.proof" "$OUT/stopped.proof" "$OUT/other-program.proof" "$OUT/mock.proof"

# On macOS, /usr/bin/time -l also prints the peak memory footprint, which counts compressed pages.
if [ "$(uname -s)" = "Darwin" ]; then TIME="/usr/bin/time -l "; else TIME=""; fi

# Everything printed is also kept in a log, which model/m5_proof.py reads at the end.
LOG="$(mktemp "${TMPDIR:-/tmp}/m5-exit-test.XXXXXX")"
trap 'rm -f "$LOG"' EXIT
out() { scrub | sed -e "s#$LOG#<log of this run>#g" | tee -a "$LOG"; }
say() { printf '\n## %s\n' "$*" | out; }
# Prints a command as it would be typed at the repository root, then runs it.
run() { printf '$ %s\n' "$*" | out; bash -c "set -o pipefail; $*" 2>&1 | out; }
# The same, with only the lines of /usr/bin/time that are read later.
run_timed() {
  printf '$ %s\n' "$*" | out
  bash -c "set -o pipefail; $*" 2>&1 |
    { grep -vE '^ +[0-9]+ +(average|page|swaps|block|messages|signals|voluntary|involuntary|instructions|cycles)' || true; } | out
}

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
run "grep -A1 -E '^name = \"(sp1-sdk|sp1-cuda|sp1-verifier)\"' crates/sp1/Cargo.lock | grep -v '^--'"
run "grep -A1 -E '^name = \"(sp1-verifier|sp1-hypercube)\"' crates/verifier/Cargo.lock | grep -v '^--'"
run "grep -c '^name = ' crates/verifier/Cargo.lock crates/sp1/Cargo.lock"
run "echo \"of the packages of crates/verifier, SP1's SDK, prover and CUDA client, and protoc's: \$(grep -cE '^name = .(sp1-sdk|sp1-prover|sp1-cuda|prost-build).\$' crates/verifier/Cargo.lock)\""

say "Build: the native command; the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain; the SP1 side with the prover, which compiles the guest; the trivial guest of milestone M0, a second program"
run "cargo build --release 2>&1 | tail -1"
run_timed "${TIME}env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'"
run "(cd crates/sp1 && cargo build --release --locked 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')"
run "(cd spike/m0 && cargo build --release 2>&1 | grep -E '^(error|    Finished)')"
run "$SP1 program | tee $OUT/program.txt"
# Milestone M5 proved the program of milestone M3. Since milestone M7 the test proves the recorded
# program, the one crates/verifier/program.txt names, whose runs are in research/runs/M12-exit-test.md.
bytes="$(sed -n 's/^elf_bytes //p' crates/verifier/program.txt)"
sha="$(sed -n 's/^elf_sha256 //p' crates/verifier/program.txt)"
if [ "$(cat "$OUT/program.txt")" = "PROGRAM bytes=$bytes sha256=$sha" ] \
   && grep -qxF "$(cat "$OUT/program.txt")" research/runs/M12-exit-test.md; then
  echo "IDENTICAL: the guest program is the recorded one (crates/verifier/program.txt), and its runs are in research/runs/M12-exit-test.md" | out
else
  echo "MISMATCH: the guest program is not the one of crates/verifier/program.txt, or the record of milestone M12 has no run of it" | out
  exit 1
fi
run "$SP1 vkey > $OUT/vkey.txt && cmp $OUT/vkey.txt crates/verifier/program.txt && grep -v '^#' $OUT/vkey.txt && echo 'IDENTICAL: the verifying key of this guest is the one the verifier has'"

say "Tests that need no proof: the verifier on files that are no proofs and on forged ones, the comparison of claims, the reader of requests"
run "(cd crates/verifier && cargo test --release 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* (passed|ignored)|FAILED|panicked at .*tests/')"
say "Tests that need no proof: the command prove with SP1's mock prover (a mock proof is no proof), what it refuses to prove; the program file of the verifier is what this build gives"
run "(cd crates/sp1 && cargo test --release --lib --test prove --test program 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at .*tests/')"
say "Tests of the scripts for the GPU machine and of model/m5_proof.py, on made-up input"
run "python3 -I tests/m5/test_scripts.py -v 2>&1 | grep -vE '^\$|^-----'"
run "python3 -I tests/m5/test_m5_proof.py -v 2>&1 | grep -vE '^\$|^-----'"

say "Which synthetic model: the same request, 4 prompt tokens of sequence s0 and the greedy reply of 5, on each of the three, run in SP1's executor"
for m in synth-a synth-b synth-c; do
  run "$INT make-request --weights tests/fixtures/$m.bin --tokens tests/fixtures/$m.tokens.txt --id s0 --prompt 4 --new 5 > $OUT/$m-4x5.txt"
  run "$INT witness --weights tests/fixtures/$m.bin --request $OUT/$m-4x5.txt --out $OUT/hints-$m-4x5.bin 2>&1 | grep '^hints '"
  run "$SP1 execute --weights tests/fixtures/$m.bin --request $OUT/$m-4x5.txt --mode checked --hints $OUT/hints-$m-4x5.bin 2>&1 | grep '^RESULT'"
done
echo "synth-c has the fewest cycles; it is the model of the proofs below" | out
run "grep -v '^#' $REQUEST"

say "The real proof: the checked guest on synth-c, compressed, with SP1's CPU prover"
run_timed "$ONE $GUARD ${TIME}$SP1 prove --weights $WEIGHTS --request $REQUEST --hints $HINTS --proof $OUT/synth-c.proof --prover cpu --kind compressed --count 2>&1"
say "It is accepted by the verifier, which has no weights, no hints and no prover"
# The commitment the caller trusts is the one the repository records for synth-c, not the request's own.
COMMITMENT="$(sed -n 's/^commitment //p' tests/fixtures/synth-c.greedy.txt)"
run_timed "${TIME}$VERIFY --proof $OUT/synth-c.proof --request $REQUEST --commitment $COMMITMENT 2>&1"

say "The proofs that must be refused: a core proof of the same run; a run that stopped (one hinted value changed; exit code 1); another program (the trivial guest of milestone M0); SP1's mock"
run_timed "$ONE $GUARD ${TIME}$SP1 prove --weights $WEIGHTS --request $REQUEST --hints $HINTS --proof $OUT/synth-c-core.proof --prover cpu --kind core --count 2>&1 | grep -E '^(proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'"
run "python3 -I -c \"d = bytearray(open('$HINTS', 'rb').read()); d[0] ^= 1; open('$OUT/hints-changed.bin', 'wb').write(d)\""
run_timed "$ONE $GUARD ${TIME}$SP1 prove --weights $WEIGHTS --request $REQUEST --hints $OUT/hints-changed.bin --proof $OUT/stopped.proof --prover cpu --kind compressed --count --unchecked 2>&1"
run_timed "$ONE $GUARD ${TIME}$SP1 prove-elf --elf $OTHER --u32 0 --proof $OUT/other-program.proof --prover cpu --kind compressed 2>&1"
run "$SP1 prove --weights $WEIGHTS --request $REQUEST --hints $HINTS --proof $OUT/mock.proof --prover mock 2>&1 | grep -E '^(SP1|proof file|RESULT)'"
run "python3 -I tests/m5/change.py $OUT"

# One case: the command as typed, the last two lines of its output, and whether it ended as expected.
CASES=0
FAULTS=0
case_() {  # expected last line starts with this, arguments of intgpt2-verify
  local want="$1" last code=0
  shift
  printf '$ %s %s\n' "$VERIFY" "$*" | out
  "$VERIFY" "$@" > "$OUT/case.txt" 2>&1 || code=$?
  last="$(tail -1 "$OUT/case.txt")"
  echo "$last" | out
  CASES=$((CASES + 1))
  case "$want:$code:$last" in
    VERIFIED:0:VERIFIED) echo "CASE $CASES pass: accepted, exit code 0" | out ;;
    REFUSED*:1:"$want"*) echo "CASE $CASES pass: refused for the expected reason, exit code 1" | out ;;
    *) echo "CASE $CASES FAIL: expected '$want', exit code $code" | out; FAULTS=$((FAULTS + 1)) ;;
  esac
}
OTHER_COMMITMENT="$(sed -n 's/^commitment //p' "$OUT/changed/commitment.txt")"
P="$OUT/synth-c.proof"
C="$OUT/changed"
say "The verifier on changed claims, changed public values, changed and truncated proofs, a proof of another program, a run that did not end with exit code 0, a proof of another kind, and a mock"
case_ "VERIFIED" --proof "$P" --request "$REQUEST" --commitment "$COMMITMENT" --semantics intgpt2-v1 --mode checked
case_ "REFUSED claim-mode:" --proof "$P" --request "$REQUEST" --commitment "$COMMITMENT" --mode plain
case_ "REFUSED claim-commitment:" --proof "$P" --request "$C/commitment.txt" --commitment "$OTHER_COMMITMENT"
case_ "REFUSED claim-semantics:" --proof "$P" --request "$C/semantics.txt" --commitment "$COMMITMENT" --semantics intgpt2-v2
case_ "REFUSED claim-prompt:" --proof "$P" --request "$C/prompt.txt" --commitment "$COMMITMENT"
case_ "REFUSED claim-reply:" --proof "$P" --request "$C/reply.txt" --commitment "$COMMITMENT"
case_ "REFUSED public-values:" --proof "$C/public-values.proof" --request "$C/reply.txt" --commitment "$COMMITMENT"
case_ "REFUSED proof:" --proof "$C/flipped.proof" --request "$REQUEST" --commitment "$COMMITMENT"
case_ "REFUSED file:" --proof "$C/half.proof" --request "$REQUEST" --commitment "$COMMITMENT"
case_ "REFUSED file:" --proof "$C/short.proof" --request "$REQUEST" --commitment "$COMMITMENT"
case_ "REFUSED program:" --proof "$OUT/other-program.proof" --request "$REQUEST" --commitment "$COMMITMENT"
case_ "REFUSED exit-code:" --proof "$OUT/stopped.proof" --request "$REQUEST" --commitment "$COMMITMENT"
case_ "REFUSED kind:" --proof "$OUT/synth-c-core.proof" --request "$REQUEST" --commitment "$COMMITMENT"
case_ "REFUSED shape:" --proof "$OUT/mock.proof" --request "$REQUEST" --commitment "$COMMITMENT"
case_ "REFUSED request:" --proof "$P" --request "$REQUEST" --commitment "$OTHER_COMMITMENT"
echo "VERIFIER cases=$CASES faults=$FAULTS" | out
[ "$FAULTS" = 0 ] && [ "$CASES" = 15 ] || { echo "MISMATCH: a case did not end as expected" | out; exit 1; }

say "The same proofs as tests, with sweeps: every byte of the public values, a seeded sample of places of the proof, every field of the statement inside the proof"
run "(cd crates/verifier && cargo test --release --test real -- --ignored --nocapture 2>&1 | grep -E '^REFUSALS|^test [a-z_0-9:]+ \.\.\.|^test result|FAILED|panicked at .*tests/')"

say "The scripts for the GPU machine: the bundle, made from HEAD"
run "scripts/m5-bundle.sh"
say "The bundle unpacked as on the GPU machine: the checksums, the repository without .git, and a build of crates/sp1 with the cuda feature from the guest files of the bundle (two since milestone M10: the command holds the guest of the integer Gemma 3 as well), without a build of a guest (SP1_SKIP_PROGRAM_BUILD). On this machine the CUDA prover compiles and cannot run: SP1's launcher of the GPU server exists for x86-64 only"
run "mkdir -p $OUT/unpacked && tar xf $OUT/m5-bundle.tar -C $OUT/unpacked && cd $OUT/unpacked/m5-bundle && shasum -a 256 -c SHA256SUMS && tar xf repo.tar && echo \"entries named .git in the unpacked repository: \$(ls -a zkvm-inference | grep -c '^\.git\$')\""
run "cd $OUT/unpacked/m5-bundle/zkvm-inference && G=crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release && mkdir -p \$G && cp ../intgpt2-guest \$G/ && G2=crates/guest-gemma3/target/elf-compilation/riscv64im-succinct-zkvm-elf/release && mkdir -p \$G2 && cp ../intgemma3-guest \$G2/ && cd crates/sp1 && SP1_SKIP_PROGRAM_BUILD=true cargo build --release --locked --features cuda 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)' | sed 's/ at 20.*due/ due/'"
run "$OUT/unpacked/m5-bundle/zkvm-inference/crates/sp1/target/release/intgpt2-sp1 program | tee $OUT/program-unpacked.txt && cmp $OUT/program.txt $OUT/program-unpacked.txt && echo 'IDENTICAL: the program of the build from the bundle is the recorded one'"
if [ "$(uname -m)" != x86_64 ]; then
  run "$OUT/unpacked/m5-bundle/zkvm-inference/crates/sp1/target/release/intgpt2-sp1 prove --weights $WEIGHTS --request $REQUEST --hints $HINTS --proof $OUT/cuda.proof --prover cuda 2>&1 | grep -E '^(proving|Unsupported)' || true"
fi
run "$SP1 prove --weights $WEIGHTS --request $REQUEST --hints $HINTS --proof $OUT/cuda.proof --prover cuda 2>&1 | tail -1 || true"
rm -rf "$OUT/unpacked"
say "The decisions of scripts/m5-gpu-setup.sh on made-up nvidia-smi output (tests/m5/test_scripts.py has more such cases)"
mkdir -p "$OUT/stand-in"
for c in "NVIDIA L40S, 46068 MiB, 570.124.06=12.8" "NVIDIA L40S, 46068 MiB, 560.35.05=12.6" "NVIDIA GeForce RTX 5090, 32607 MiB, 570.124.06=12.8" "NVIDIA TITAN RTX, 24220 MiB, 570.124.06=12.8"; do
  run "echo '${c%=*}' > $OUT/stand-in/query.txt; echo '| NVIDIA-SMI x  Driver Version: x  CUDA Version: ${c#*=} |' > $OUT/stand-in/smi.txt; scripts/m5-gpu-setup.sh --decide $OUT/stand-in/query.txt $OUT/stand-in/smi.txt || true"
done
run "scripts/m5-gpu-setup.sh --decide-shm 65536 || true"
run "scripts/m5-gpu-setup.sh $OUT/m5-bundle || true"
say "A whole run of scripts/m5-gpu-run.sh on this machine: the smallest proof only, with the CPU prover and a stand-in for nvidia-smi (its figures of a GPU are made up: 1234 MiB, 56 %)"
mkdir -p "$OUT/cpu-run"
cp -r "$OUT/m5-bundle/requests" "$OUT/cpu-run/requests"
printf '#!/bin/sh\n# A stand-in for a test: no card.\ncase "$*" in *memory.used*) echo "1234, 56" ;; *) echo "Stand-in, 24576 MiB, 0.0" ;; esac\n' > "$OUT/stand-in/nvidia-smi"
chmod +x "$OUT/stand-in/nvidia-smi"
run "$ONE M5_PROVER=cpu M5_OUT=$OUT/cpu-run PATH=$OUT/stand-in:\$PATH scripts/m5-gpu-run.sh smallest --foreground 2>&1 | grep -vE '^(public values|hints values|seed|checked|CHECKED|native check)'"

say "Figures derived from the lines above"
run "python3 -I model/m5_proof.py $LOG"

say "On disk, as du prints it (powers of 1024)"
run "du -sh crates/verifier/target $OUT | sed 's/ *\t/ /'"
printf '\nwall time of this script: %d s\n' "$SECONDS" | out
printf '\nM5 EXIT TEST, PART A, PASSED\n' | out
