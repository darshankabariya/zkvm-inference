#!/usr/bin/env bash
# The exit test of milestone M12, part A, on the development machine (plan/BUILD-PLAN.md, "Milestone
# M12", "Part A"): the two changes to the guest programs, the pass over a weight matrix block after
# block (item 3) and several requests in one proof (item 2), on both architectures. No GPU and no
# money. Its output is in research/runs/M12-exit-test.md.
#
#   scripts/m12-exit-test.sh            everything below
#   scripts/m12-exit-test.sh --no-runs  without step 4, the executor runs of scripts/m12-runs.sh
#
# What it does, in order. It stops at the first thing that is not as it should be.
#   1. the machine, the tool versions, the commit; both guest programs must be the recorded ones
#      (crates/verifier/program.txt, crates/verifier-gemma3/program.txt), with their verifying keys;
#   2. the tests of M12: the pass in both orders (crates/check, crates/host), the claim of a batch
#      (crates/claim), the seed of a batch against the Python oracle, batches natively and in the guest
#      on the six synthetic models with their tamper cases, the verifier's comparison of a batch, and
#      the Python oracle on a batch;
#   3. the tamper cases on the real models, in the guest: those of one request (29 for each model, the
#      cases of milestone M4) and those of a batch of eight requests of 16 + 16 tokens (8 for each);
#   4. scripts/m12-runs.sh: each model alone and in batches in SP1's executor, with the comparison of
#      the two orders of the pass on every weight matrix of each model (the lines PASS-ORDERS);
#   5. real proofs with SP1's CPU prover, of a batch of two requests on a synthetic model of each
#      architecture, each accepted by its own build of the verifier, which prints both requests; then
#      what each verifier must refuse of it: the requests exchanged, one left out, one repeated, one
#      token changed, and the proof of the other program; and a proof of one request on the same model,
#      accepted as a batch of one;
#   6. the proofs of milestones M9 and M10 (out/m12/earlier-proofs, under the names
#      gpt2-124m-512x512.proof and gemma3-270m-512x512.proof, if they are there; until part B they lay in
#      out/release-v0.1.0, which now holds the proofs of M12): refused by the verifiers of this checkout
#      for their program. That they still verify with the code of the baseline commit is shown in a
#      fresh clone of that commit (the record, "The proofs of M9 and M10");
#   7. the derived figures: model/m12_stage2.py on the runs of step 4, and model/m3_bounds.py.
#
# A CPU proof of a synthetic model says nothing about GPT-2 124M or Gemma 3 270M and predicts no GPU.
# No security claim: a case that passes shows that this change was refused, and nothing about changes
# that were not tried. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
# (https://ai.google.dev/gemma/terms); scripts/m10-setup.sh downloads it, and whoever runs that is
# bound by them.
#
# Prerequisites: BUILDING.md, "Set up"; scripts/m1-setup.sh and scripts/m10-setup.sh.
# Run time and memory: the record has both. Each CPU proof runs under scripts/m5-guard.sh (20 minutes,
# 17 GiB), with one SP1 worker of each kind.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"
require_sp1_tools
require_m1_setup
require_m10_setup

RUNS=1
[ "${1:-}" = "--no-runs" ] && RUNS=0
OUT=out/m12
P="$OUT/proofs"
INT=target/release/intgpt2
SP1=crates/sp1/target/release/intgpt2-sp1
V1=crates/verifier/target/release/intgpt2-verify
V2=crates/verifier-gemma3/target/release/intgpt2-verify
PY="$M1_PYTHON"
ONE="env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1"
GUARD="scripts/m5-guard.sh 1200 17"
mkdir -p "$P"
rm -f "$P"/*.proof "$P"/*.txt "$P"/*.bin

if [ "$(uname -s)" = "Darwin" ]; then TIME="/usr/bin/time -l "; else TIME=""; fi
say() { printf '\n## %s\n' "$*"; }
run() { printf '$ %s\n' "$*" | scrub; bash -c "set -o pipefail; $*" 2>&1 | scrub; }
run_timed() {
  printf '$ %s\n' "$*" | scrub
  bash -c "set -o pipefail; $*" 2>&1 |
    { grep -vE '^ +[0-9]+ +(average|page|swaps|block|messages|signals|voluntary|involuntary|instructions|cycles)' || true; } | scrub
}
# A command that must fail: its output is shown, and the script stops if it succeeds.
refused() {
  printf '$ %s\n' "$*" | scrub
  if bash -c "set -o pipefail; $*" > "$OUT/refused.txt" 2>&1; then
    scrub < "$OUT/refused.txt"; echo "MISMATCH: the command above was expected to fail"; exit 1
  fi
  grep -E '^(REFUSED|VERIFIED)' "$OUT/refused.txt" | scrub
  grep -q "^REFUSED $EXPECT" "$OUT/refused.txt" || { echo "MISMATCH: expected REFUSED $EXPECT"; exit 1; }
}
TESTS="grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'"
START=$SECONDS

say "1. Machine, tools, commit"
case "$(uname -s)" in
  Darwin) run "sysctl -n machdep.cpu.brand_string"; run "sysctl -n hw.ncpu"; run "sysctl -n hw.memsize"; run "sw_vers -productVersion" ;;
  Linux) run "nproc"; run "grep MemTotal /proc/meminfo" ;;
esac
run "uname -srm"
run "rustc --version"
run "cargo prove --version"
run "rustc +succinct --version"
run "git rev-parse HEAD"
run "git status --short | head -20"

say "Build, and the two guest programs, which must be the recorded ones, with their verifying keys"
run "cargo build --release 2>&1 | grep -E '^(error|    Finished)'"
run "(cd crates/sp1 && cargo build --release 2>&1) | grep -E '^(error|    Finished)'"
run "(cd crates/verifier && cargo build --release --locked 2>&1) | grep -E '^(error|    Finished)'"
run "(cd crates/verifier-gemma3 && cargo build --release --locked 2>&1) | grep -E '^(error|    Finished)'"
run "$SP1 program"
run "$SP1 program --arch gemma3"
run "$SP1 vkey > $OUT/vkey-gpt2.txt && cmp $OUT/vkey-gpt2.txt crates/verifier/program.txt && grep -v '^#' $OUT/vkey-gpt2.txt && echo 'IDENTICAL: the first program and its verifying key are the recorded ones'"
run "$SP1 vkey --arch gemma3 > $OUT/vkey-gemma3.txt && cmp $OUT/vkey-gemma3.txt crates/verifier-gemma3/program.txt && grep -v '^#' $OUT/vkey-gemma3.txt && echo 'IDENTICAL: the second program and its verifying key are the recorded ones'"
run "python3 -I model/guest_loops.py | sed -n '/mode checked: the check of products/,/mode checked: the scores check/p'"

say "2. The tests of M12. Item 3: the pass over a weight matrix block after block gives the values of the pass column after column"
run "cargo test --release -p intgpt2-check --lib 2>&1 | $TESTS"
run "cargo test --release -p intgpt2-host --test pass_orders 2>&1 | $TESTS"
say "Item 2: the claim of a batch; the seed of a batch against the Python oracle; batches natively on the six synthetic models"
run "cargo test --release -p intgpt2-claim 2>&1 | $TESTS"
run "cargo test --release -p intgpt2-check --test vectors 2>&1 | $TESTS"
run "cargo test --release -p intgpt2-host --test batch 2>&1 | $TESTS"
say "Batches in the guest, in SP1's executor, on the six synthetic models: both modes, a batch against its requests alone, the tamper cases of a batch, a claim of the old encoding"
run "(cd crates/sp1 && cargo test --release --test batch 2>&1) | $TESTS"
say "The verifier's comparison of a batch, in both builds; the Python oracle on a batch"
run "(cd crates/verifier && cargo test --release --test compare 2>&1) | $TESTS"
run "(cd crates/verifier-gemma3 && cargo test --release --test compare 2>&1) | $TESTS"
run "$PY -I -m unittest discover -s convert/tests -p 'test_check.py' 2>&1 | tail -4"

BATCH8() {  # model
  local out="--request tests/requests/$1-16x16.txt" i
  for i in 02 03 04 05 06 07 08; do out="$out --request tests/requests/$1-16x16-p$i.txt"; done
  echo "$out"
}
say "3. The tamper cases on the real models, in the guest. One request of 16 + 16 tokens: the 29 cases of milestone M4, each model"
run_timed "${TIME}$SP1 tamper --weights $M1_WEIGHTS --request tests/requests/gpt2-16x16.txt 2>&1 | grep -E '^(CASE|TAMPER|request|hints)| real |footprint'"
run_timed "${TIME}$SP1 tamper --weights $M10_WEIGHTS --request tests/requests/gemma3-16x16.txt 2>&1 | grep -E '^(CASE|TAMPER|request|hints)| real |footprint'"
say "A batch of eight requests of 16 + 16 tokens: the 8 cases of a batch, each model"
run_timed "${TIME}$SP1 tamper --weights $M1_WEIGHTS $(BATCH8 gpt2) 2>&1 | grep -E '^(CASE|TAMPER|batch|hints)| real |footprint'"
run_timed "${TIME}$SP1 tamper --weights $M10_WEIGHTS $(BATCH8 gemma3) 2>&1 | grep -E '^(CASE|TAMPER|batch|hints)| real |footprint'"

if [ "$RUNS" = 1 ]; then
  say "4. scripts/m12-runs.sh: each model alone and in batches, in SP1's executor"
  scripts/m12-runs.sh | tee "$OUT/runs-all.txt"
else
  say "4. scripts/m12-runs.sh: not run (--no-runs)"
fi

say "5. Real proofs with SP1's CPU prover: a batch of two requests on a synthetic model of each architecture"
for pair in "synth-c|$V1|$V2|intgpt2-v1" "gemma3-synth-c|$V2|$V1|intgemma3-v1"; do
  IFS='|' read -r model verify other semantics <<< "$pair"
  W="tests/fixtures/$model.bin"
  A="$P/$model-a.txt"; B="$P/$model-b.txt"; H="$P/$model-batch.hints.bin"; PROOF="$P/$model-batch.proof"
  SEM="--semantics $semantics"
  say "$model: the two requests, the hints of the batch, the proof"
  run "$INT make-request --weights $W --tokens tests/fixtures/$model.tokens.txt --id s0 --prompt 4 --new 5 > $A && $INT make-request --weights $W --tokens tests/fixtures/$model.tokens.txt --id s2 --prompt 4 --new 5 > $B && grep -h -E '^(prompt|reply)' $A $B"
  run "$INT witness --weights $W --request $A --request $B --out $H 2>&1 | grep -E '^(request|hints|every)'"
  run_timed "$ONE $GUARD ${TIME}$SP1 prove --weights $W --request $A --request $B --hints $H --proof $PROOF --prover cpu --kind compressed --count 2>&1 | grep -E '^(PROGRAM|the guest program|proving|executor|SP1|proof file|check|committed|RESULT|GUARD|MISMATCH|REJECTED)| real |maximum resident|footprint'"
  C="$(sed -n 's/^commitment //p' "$A")"
  say "$model: accepted by its own build of the verifier, which prints both requests"
  run "$verify --proof $PROOF --request $A --request $B --commitment $C $SEM"
  [ "$(bash -c "$verify --proof $PROOF --request $A --request $B --commitment $C $SEM" | tail -1)" = VERIFIED ] || { echo "MISMATCH: not VERIFIED"; exit 1; }
  say "$model: what the verifier must refuse of this proof. The requests exchanged; one left out; one repeated; one token changed; and, by the other build, the program"
  sed -e 's/^\(reply .*\) \([0-9]*\)$/\1 0/' "$B" > "$P/$model-b-changed.txt"
  cmp -s "$B" "$P/$model-b-changed.txt" && sed -e 's/^\(reply .*\) \([0-9]*\)$/\1 1/' "$B" > "$P/$model-b-changed.txt"
  EXPECT="claim-" refused "$verify --proof $PROOF --request $B --request $A --commitment $C $SEM"
  EXPECT="claim-requests" refused "$verify --proof $PROOF --request $A --commitment $C $SEM"
  EXPECT="claim-requests" refused "$verify --proof $PROOF --request $A --request $B --request $A --commitment $C $SEM"
  EXPECT="claim-reply" refused "$verify --proof $PROOF --request $A --request $P/$model-b-changed.txt --commitment $C $SEM"
  EXPECT="program" refused "$other --proof $PROOF --request $A --request $B --commitment $C $SEM"
  say "$model: one request, proved alone: a batch of one, accepted; and refused where a batch of two is expected"
  run "$INT witness --weights $W --request $A --out $P/$model-one.hints.bin 2>&1 | grep -E '^(hints|reply)'"
  run_timed "$ONE $GUARD ${TIME}$SP1 prove --weights $W --request $A --hints $P/$model-one.hints.bin --proof $P/$model-one.proof --prover cpu --kind compressed --count 2>&1 | grep -E '^(proving|executor|SP1|proof file|check|RESULT|GUARD|MISMATCH|REJECTED)| real |maximum resident|footprint'"
  run "$verify --proof $P/$model-one.proof --request $A --commitment $C $SEM | tail -3"
  EXPECT="claim-requests" refused "$verify --proof $P/$model-one.proof --request $A --request $B --commitment $C $SEM"
done

say "6. The proofs of milestones M9 and M10: refused by the verifiers of this checkout, for their program"
OLD=out/m12/earlier-proofs
if [ -f "$OLD/gpt2-124m-512x512.proof" ] && [ -f "$OLD/gemma3-270m-512x512.proof" ]; then
  run "shasum -a 256 $OLD/gpt2-124m-512x512.proof $OLD/gemma3-270m-512x512.proof"
  C1="$(sed -n 's/^commitment //p' tests/requests/gpt2-512x512.txt)"
  C2="$(sed -n 's/^commitment //p' tests/requests/gemma3-512x512.txt)"
  EXPECT="program" refused "$V1 --proof $OLD/gpt2-124m-512x512.proof --request tests/requests/gpt2-512x512.txt --commitment $C1"
  EXPECT="program" refused "$V2 --proof $OLD/gemma3-270m-512x512.proof --request tests/requests/gemma3-512x512.txt --commitment $C2 --semantics intgemma3-v1"
else
  echo "the two proofs are not in $OLD on this machine: not tried"
fi

say "7. Derived figures"
if [ "$RUNS" = 1 ]; then run "python3 -I model/m12_stage2.py $OUT/runs-all.txt"; fi
run "python3 -I model/m3_bounds.py | sed -n 1,16p"

printf '\nM12 EXIT TEST, PART A: PASSED\nwall time of this script: %d s\n' "$((SECONDS - START))"
