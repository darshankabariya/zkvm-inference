#!/usr/bin/env bash
# Runs every test in the repository. Exits non-zero if any step fails.
#
#   scripts/test-all.sh           everything, including the exit test of M1 (the integer GPT-2 124M, the NumPy
#                                 and the Rust forward pass bit for bit on GPT-2 124M, and its fidelity report)
#                                 and those of M15, M17 and M19 (build B on GPT-2 124M: a slice, a block, the
#                                 full request on the CPU). Run it on a committed tree: the exit tests of M15,
#                                 M17 and M19 record the commit they ran at
#   scripts/test-all.sh --quick   skip what is large or needs downloaded files: the exit tests of M1, M15, M17
#                                 and M19, steps 10 to 13. Everything else runs on the synthetic models: the
#                                 crates of build B (steps 3 and 4: every check of the slice's verifier, its
#                                 tamper cases natively and in the guest, a block and a whole request of the
#                                 synthetic models of each template proved, verified natively and in the guest, at
#                                 pieces that cut domains across lookup arguments, and their tamper cases
#                                 refused); the kit of roadmap item 13 (scripts/m16-local.sh) and that of items
#                                 14 and 15 (scripts/m20-local.sh), in step 3; and the first design's crates, the
#                                 tamper cases of its guest and the tests of its verifiers that need no proof,
#                                 steps 6, 8 and 9. The first design's prover stays because build B's runs on a
#                                 rented card make SP1's smallest proof of its guest as the machine's control
#                                 (scripts/m20-gpu.sh, step 2).
#
# Since milestone M19 the exit test of a whole request of GPT-2 124M with build B is M19's (step 13), which proves
# M18's request of 16 + 16 tokens again at a piece that cuts the logits across lookup arguments, beside the full
# request. M18's record was made by scripts/m18-exit-test.sh at M18's commit (6e53dfc), and stays as history.
#
# Removed from main on 14 Dec 2026, with their steps (research/log.md, 14 Dec 2026): the spikes of M0 and M14
# (spike/) and the exit tests and runs of the first design's finished milestones, M0, M2 to M5, M7, M9, M10 and
# M12 to M14, and of M18. They are at commit cc8f146; their records stay under research/runs/.
#
# Not run by it: scripts/verify-release-b.sh on the proof published with a release, which it downloads
# (BUILDING.md, "Verify the published proofs"); step 9 runs its tests with a stand-in for the verifier.
#
# Prerequisites: BUILDING.md, "Set up" (Rust, Python 3, the SP1 toolchain 6.10.0, protoc, uv), then
#   scripts/m1-setup.sh --env-only   for --quick (the Python environment of convert/), or
#   scripts/m1-setup.sh              for everything (also downloads GPT-2 124M and converts it), and
#   scripts/m10-setup.sh             for everything (Gemma 3 270M, under its own terms: BUILDING.md).
# The script prints its own wall time at the end. The first run also compiles the SP1 SDK, twice: for
# crates/tensor-host and for crates/sp1. Run times of the suite as it was at earlier milestones:
# research/runs/M0-exit-test.md, section 6, M1-exit-test.md, section 8, M2-exit-test.md, section 5,
# M3-exit-test.md, section 5, M4-exit-test.md, section 4, and M5-exit-test.md, Part A, section 4.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

QUICK=0
[ "${1:-}" = "--quick" ] && QUICK=1

step() { printf '\n=== %s\n' "$*"; }

step "1/13 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py, m12_stage2.py, m13_precompile.py, m14_verifier.py, m15_slice.py, m17_block.py, m18_model.py, m19_full.py, m24_guest.py, m28_general.py, m29_gemma3.py, m30_llama3.py, m31_llama3_8b.py, m20_card.py, m22_card.py, m23_card.py, m25_h200.py, m32_plan.py, m32_h200.py, m34_h200.py, m35_h200.py, m36_h200.py, m33_fix.py, m37_layout.py, m38_census.py, m38_plan.py, m38_h200.py, m39_int8.py, m39_census.py, m39_plan.py, m40_session.py, m41_batching.py, m43_plan.py, m43_h200.py, m44_instruct.py, m44_bound.py --check, soundness_b.py --check, soundness_bound_b.py --check, stage4_b.py, m16_cards.py, item14_plan.py, adapter_rehearsal.py, rtx_pro_6000.py, fidelity_gate.py --check, coverage.py --check, norm_ranges.py --check); the figures of README.md and INTEGRATION.md are those of the records (model/public.py --check), the four figures of README.md are what model/figures.py draws from them, and the figures of docs/07-stage4-build-b.md are those of model/stage4_b.py (--check)"
python3 -I model/model.py >/dev/null
python3 -I model/designs.py >/dev/null
python3 -I model/m0_sp1.py >/dev/null
python3 -I model/m1_products.py >/dev/null
python3 -I model/m1_runs.py >/dev/null
python3 -I model/m2_guest.py >/dev/null
python3 -I model/m2_guest.py --estimate 16 16 >/dev/null
python3 -I model/m3_bounds.py >/dev/null
python3 -I model/m3_checked.py >/dev/null
python3 -I model/m3_checked.py --project >/dev/null
python3 -I model/m4_tamper.py >/dev/null
python3 -I model/m4_tamper.py --control >/dev/null
python3 -I model/m5_proof.py >/dev/null
python3 -I model/serving.py >/dev/null
python3 -I model/m7_guest.py >/dev/null
python3 -I model/m10_gemma3.py >/dev/null
python3 -I model/m10_gemma3.py --runs >/dev/null
python3 -I model/m10_gemma3.py --tamper >/dev/null
python3 -I model/m10_touched.py >/dev/null
python3 -I model/m12_stage2.py >/dev/null
python3 -I model/m12_stage2.py --touched >/dev/null
python3 -I model/m12_stage2.py --proofs >/dev/null
python3 -I model/m13_precompile.py >/dev/null
python3 -I model/m14_verifier.py >/dev/null
python3 -I model/m15_slice.py >/dev/null
python3 -I model/m15_slice.py research/runs/M15-q34-rerun.md >/dev/null
python3 -I model/m15_slice.py research/runs/M15-review-rerun.md >/dev/null
python3 -I model/m15_slice.py research/runs/M15-q35-rerun.md >/dev/null
python3 -I model/m17_block.py >/dev/null
python3 -I model/m18_model.py >/dev/null
python3 -I model/m19_full.py >/dev/null
python3 -I model/m19_full.py research/runs/M24-guest.md >/dev/null
python3 -I model/m24_guest.py >/dev/null
python3 -I model/m19_full.py research/runs/M28-general.md >/dev/null
python3 -I model/m28_general.py >/dev/null
python3 -I model/m19_full.py research/runs/M29-general.md >/dev/null
python3 -I model/m29_gemma3.py >/dev/null
python3 -I model/m19_full.py research/runs/M30-general.md >/dev/null
python3 -I model/m19_full.py research/runs/M33-general.md >/dev/null
python3 -I model/m19_full.py research/runs/M37-general.md >/dev/null
python3 -I model/m30_llama3.py >/dev/null
python3 -I model/m31_llama3_8b.py >/dev/null
python3 -I model/m20_card.py >/dev/null
python3 -I model/m22_card.py >/dev/null
python3 -I model/m23_card.py >/dev/null
python3 -I model/m25_h200.py >/dev/null
python3 -I model/m26_card.py >/dev/null
python3 -I model/m26_card.py research/runs/M26-h200.md >/dev/null
python3 -I model/m27_card.py >/dev/null
python3 -I model/m27_card.py research/runs/M27-h200.md >/dev/null
python3 -I model/m32_plan.py >/dev/null
python3 -I model/m32_h200.py >/dev/null
python3 -I model/m34_h200.py >/dev/null
python3 -I model/m35_h200.py >/dev/null
python3 -I model/m36_h200.py >/dev/null
python3 -I model/m33_fix.py >/dev/null
python3 -I model/m37_layout.py >/dev/null
python3 -I model/m38_census.py >/dev/null
python3 -I model/m38_plan.py >/dev/null
python3 -I model/m38_h200.py >/dev/null
python3 -I model/m39_int8.py >/dev/null
python3 -I model/m39_census.py >/dev/null
python3 -I model/m39_plan.py >/dev/null
python3 -I model/m40_session.py >/dev/null
python3 -I model/m41_batching.py >/dev/null
python3 -I model/m43_plan.py >/dev/null
python3 -I model/m43_h200.py >/dev/null
python3 -I model/m44_instruct.py >/dev/null
python3 -I model/m44_bound.py --check >/dev/null
python3 -I model/soundness_b.py --check >/dev/null
python3 -I model/soundness_bound_b.py --check >/dev/null
python3 -I model/stage4_b.py --check >/dev/null
python3 -I model/item14_plan.py --check >/dev/null
python3 -I model/m16_cards.py >/dev/null
python3 -I model/adapter_rehearsal.py >/dev/null
python3 -I model/rtx_pro_6000.py >/dev/null
python3 -I model/fidelity_gate.py --check >/dev/null
python3 -I model/coverage.py --check >/dev/null
python3 -I model/norm_ranges.py --check >/dev/null
python3 -I model/public.py --check >/dev/null
python3 -I model/figures.py --check >/dev/null
echo "ok"

step "2/13 packed kernel equals the plain loop (model/kernels)"
(cd model/kernels && cargo test --release)

require_sp1_tools
require_m1_env
[ "$QUICK" = 1 ] || require_m1_setup
[ "$QUICK" = 1 ] || require_m10_setup

step "3/13 build B's first slice, milestone M15: its field, transcript, tables and layout, a proof of synthetic data accepted and changes to it refused, each check of its verifier made to fire, the slice file (crates/tensor, no SP1); milestone M17: a block of the synthetic models equal to crates/model's, proved and verified, a changed word at each place refused, its tamper cases natively (crates/tensor/full, crates/tensor/full-prove); milestone M18: a whole request of the synthetic models, its witness equal to crates/model's, proved and verified, a changed word at each place refused, its tamper cases natively (crates/tensor/model, crates/tensor/model-prove); milestone M19: the same at pieces that cut domains across lookup arguments, and the cells in mapped files with the batching streamed giving the proof made in memory; milestone M28: GPT-2's statement through the operation library the one before, digest for digest, the models' descriptions read or refused, R by streaming equal to R made in memory; milestone M29: a whole request of the Gemma-shaped synthetic models through the template of the rotated decoders, its witness equal to crates/gemma3's stage by stage, verified, a changed word at each new place refused, its 55 tamper cases natively; milestone M30: the same of the Llama-shaped synthetic models through Llama 3's form of that template, its witness equal to crates/llama3's, its 53 tamper cases natively, and R's values read from a mapped weights file giving the proof made with R laid out; milestone M33: every challenge drawn from three words a coordinate and a proof of work before the lookups' challenges and each opening's queries, the tamper cases 53, 58 and 56 natively; with the case of RMSNorm's second quotient in each form of the rotated template, 53, 59 and 57, and RMSNorm's row at a width of 4,096 (crates/tensor/model-prove/tests/second_quotient.rs); milestone M37: the request's columns laid out block by block, the layout's rule held on made-up segments, and the case of a column of the wrong part, 54, 60 and 58 natively; roadmap item 13's kit: the host's build of the bench's code against that prover, clang's syntax check of the card's code, the projection's tests on made-up records, the rental's scripts rehearsed with stand-ins (crates/tensor-gpu, scripts/m16-local.sh); roadmap items 14 and 15's kit: the host's build of the card's passes against the CPU prover (crates/tensor-card), clang's syntax check of the card's code, the figures' tests on made-up records, the rental's scripts rehearsed with stand-ins (scripts/m20-local.sh)"
(cd crates/tensor && cargo test --release --locked)
scripts/m16-local.sh
scripts/m20-local.sh

step "4/13 the guest of milestone M15 on a synthetic proof, accepted and refused, its tamper cases natively and in the guest, each for its reason, and its units against the native computation (crates/tensor-host, crates/tensor-guest); the guest of milestone M17 on a block of a synthetic model, accepted, and its tamper cases refused in it, each for its reason (crates/tensor-host, crates/tensor-full-guest); the guest of milestones M18 and M19 on a whole request of a synthetic model at a piece that cuts domains across lookup arguments, accepted, its public values the claim, C and the description's SHA-256 (milestone M28), and its tamper cases refused in it, each for its reason; since milestone M29 the same on the Gemma-shaped synthetic models, with the 55 cases of the rotated template, and since milestone M30 on the Llama-shaped ones, with the 53 cases of Llama 3's form; since milestone M33, with the proofs of work, 53, 58 and 56 cases; with the case of RMSNorm's second quotient, 53, 59 and 57; since milestone M37, with the case of a column of the wrong part, 54, 60 and 58 (crates/tensor-host, crates/tensor-model-guest)"
(cd crates/tensor-host && cargo test --release --locked)

step "5/13 integer GPT-2, integer Gemma 3 and integer Llama 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models; the models' descriptions written again byte for byte, and a made-up file of GPT-2's decoder valid (convert/tests)"
"$M1_PYTHON" -I -m unittest discover -s convert/tests

step "6/13 integer GPT-2, integer Gemma 3 and integer Llama 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, llama3, claim, check, host), first with overflow checks, then optimised; the check again with its sums through a 256-bit multiply-add, the variant of milestone M13"
cargo test
cargo test --release
# Milestone M13: the check with its sums through a 256-bit multiply-add (crates/check/src/wide.rs, never a
# recorded program), natively: the same tests, and with the self-test every sum compared with the loop's.
cargo test -p intgpt2-check --features sums-uint256
cargo test -p intgpt2-check --features sums-uint256-selftest

step "7/13 crates/model, crates/gemma3, crates/llama3 and crates/check have no floating point; all but crates/llama3, which no guest reads, compile for SP1's guest target"
if grep -rnE '\bf(32|64)\b' crates/model/src crates/gemma3/src crates/llama3/src crates/check/src; then
  echo "floating-point type in crates/model/src, crates/gemma3/src, crates/llama3/src or crates/check/src" >&2
  exit 1
fi
echo "no f32 or f64 in crates/model/src, crates/gemma3/src, crates/llama3/src and crates/check/src"
# As SP1's own build does (sp1-build 6.10.0, crates/build/src/command): the compiler of the
# 'succinct' toolchain, the target riscv64im-succinct-zkvm-elf, and these two code generation flags.
# This shows that the three crates compile for the guest on their own. Step 8 runs them there.
RUSTC="$(rustc +succinct --print sysroot)/bin/rustc" \
  CARGO_ENCODED_RUSTFLAGS="$(printf -- '-C\037passes=lower-atomic\037-C\037panic=abort')" \
  cargo build --release --target riscv64im-succinct-zkvm-elf -p intgpt2-model -p intgemma3-model -p intgpt2-check --target-dir target/guest-check
RUSTC="$(rustc +succinct --print sysroot)/bin/rustc" \
  CARGO_ENCODED_RUSTFLAGS="$(printf -- '-C\037passes=lower-atomic\037-C\037panic=abort')" \
  cargo build --release --target riscv64im-succinct-zkvm-elf -p intgpt2-check --features sums-uint256-selftest --target-dir target/guest-check-m13
ls target/guest-check/riscv64im-succinct-zkvm-elf/release/libintgpt2_model.rlib \
   target/guest-check/riscv64im-succinct-zkvm-elf/release/libintgemma3_model.rlib \
   target/guest-check/riscv64im-succinct-zkvm-elf/release/libintgpt2_check.rlib

step "8/13 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)"
(cd crates/sp1 && cargo test --release)
python3 -I model/guest_loops.py >/dev/null
echo "ok: model/guest_loops.py reads the guest's disassembly"

step "9/13 the verifier on files that are no proofs and on forged ones, and its comparison of claims; build B's verifier, the same, with its comparison of the model's description; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/m12_proofs.py on a made-up record; model/m13_precompile.py, model/m14_verifier.py and model/m15_slice.py on a made-up record and on their records; model/stage4_b.py, its bounds, gadgets, counts and estimate; model/m28_general.py, model/m29_gemma3.py, model/m30_llama3.py, model/m31_llama3_8b.py, model/m33_fix.py, model/m35_h200.py, model/m37_layout.py, model/m38_census.py, model/m38_h200.py, model/m41_batching.py, model/m44_instruct.py and model/m44_bound.py on changed copies of their records; model/serving.py on made-up lines and the serving scripts; model/fidelity_gate.py on rows made up here and on its record; the tracked guest programs against program.txt (crates/verifier, tests/m5, tests/m13, tests/m14, tests/stage4, tests/serving, tests/fidelity, tests/programs)"
(cd crates/verifier && cargo test --release)
# The second verifier (milestone M10) is the same sources, by symbolic links, built with the program
# file of the second guest: the same tests must pass in it.
(cd crates/verifier-gemma3 && cargo test --release)
# Build B's verifier (9 Dec 2026): SP1's proof of the whole request's guest, whose public values it compares with the
# claim, C and the SHA-256 of GPT-2 124M's description (until milestone M28, its nine sizes). Its test of milestone
# M27's proof, refused here as another program's and opened by M27's program, runs with -- --ignored where the proof is.
(cd crates/tensor-model-verifier && cargo test --release)
python3 -I tests/m5/test_scripts.py
python3 -I tests/m5/test_m5_proof.py
python3 -I tests/m5/test_m12_proofs.py
python3 -I tests/m13/test_m13_precompile.py
python3 -I tests/m14/test_m14_verifier.py
python3 -I tests/stage4/test_stage4_b.py
python3 -I tests/stage4/test_m15_slice.py
python3 -I tests/stage4/test_m17_block.py
python3 -I tests/stage4/test_m18_model.py
python3 -I tests/stage4/test_m19_full.py
python3 -I tests/stage4/test_m24_guest.py
python3 -I tests/stage4/test_m28_general.py
python3 -I tests/stage4/test_m29_gemma3.py
python3 -I tests/stage4/test_m30_llama3.py
python3 -I tests/stage4/test_m31_llama3_8b.py
python3 -I tests/stage4/test_m33_fix.py
python3 -I tests/stage4/test_m37_layout.py
python3 -I tests/stage4/test_m38_census.py
python3 -I tests/stage4/test_m39_int8.py
python3 -I tests/stage4/test_m39_census.py
python3 -I tests/stage4/test_m35_h200.py
python3 -I tests/stage4/test_m36_h200.py
python3 -I tests/stage4/test_m38_h200.py
python3 -I tests/stage4/test_m40_session.py
python3 -I tests/stage4/test_m44.py
python3 -I tests/stage4/test_m41_batching.py
python3 -I tests/stage4/test_item14_plan.py
python3 -I tests/serving/test_serving.py
python3 -I tests/fidelity/test_fidelity_gate.py
python3 -I tests/programs/test_programs.py
python3 -I tests/release/test_verify_release_b.py

if [ "$QUICK" = 1 ]; then
  step "10/13 M1 exit test on GPT-2 124M: skipped (--quick)"
  step "11/13 M15 exit test, build B's first slice on GPT-2 124M's product 5: skipped (--quick)"
  step "12/13 M17 exit test, one block of GPT-2 124M with build B: skipped (--quick)"
  step "13/13 M19 exit test, GPT-2 124M's full request with build B on the CPU: skipped (--quick)"
else
  step "10/13 M1 exit test on GPT-2 124M: the NumPy and the Rust forward pass bit for bit, the fidelity report (scripts/m1-exit-test.sh)"
  scripts/m1-exit-test.sh
  step "11/13 M15 exit test: build B's first slice, product 5 of GPT-2 124M proved on the CPU and verified natively and in SP1's guest, its tamper cases and units (scripts/m15-exit-test.sh)"
  scripts/m15-exit-test.sh
  step "12/13 M17 exit test: one block of GPT-2 124M with build B, at 16 and 128 positions, proved on the CPU and verified natively and in SP1's guest, its tamper cases, the zero-checks' gas beside section 4's price (scripts/m17-exit-test.sh)"
  scripts/m17-exit-test.sh
  step "13/13 M19 exit test: GPT-2 124M's full request with build B, 512 + 512 tokens, proved on the CPU with its cells in mapped files and verified natively and in SP1's guest, the peak footprint and the swap-outs; the request of 16 + 16 tokens at a piece that cuts the logits, and its tamper cases; beside the control of M15's slice at 1,024 positions (scripts/m19-exit-test.sh)"
  scripts/m19-exit-test.sh
fi

printf '\nwall time of this script: %d s\n' "$SECONDS"
printf '\nALL TESTS PASSED\n'
