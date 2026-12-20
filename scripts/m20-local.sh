#!/usr/bin/env bash
# The checks of roadmap items 14 and 15's kit (milestones M20 and M21) that run without a card or NVIDIA's compiler:
#   1. the host's build of the card's passes (crates/tensor-card: include/card/, ffi/host.cpp, and the field of
#      crates/tensor-gpu/include/zk/) against the CPU prover of crates/tensor/model-prove: every kind of domain's
#      terms (tests/relations.rs), and whole proofs word for word on the synthetic models and, where
#      out/gpt2-int.bin exists, on GPT-2's request of 16 + 16 tokens at a piece of 2^22 (tests/engine.rs);
#   2. the card's code, cuda/card.cu, through clang's syntax check for compute capabilities 8.9 and 9.0, on both its
#      sides (the card's and the host's), with warnings as errors, against crates/tensor-card/cuda/stub/ and
#      crates/tensor-gpu/cuda/stub/ in place of NVIDIA's headers: it finds what the language refuses, not what nvcc
#      or a card would do;
#   3. the tests of model/m20_card.py, model/m22_card.py, model/m23_card.py, model/m25_h200.py,
#      model/m26_card.py and model/m27_card.py on made-up records (tests/stage4/test_m20_card.py,
#      test_m22_card.py, test_m23_card.py, test_m25_h200.py, test_m26_card.py, test_m27_card.py), and of
#      model/m32_plan.py and model/m32_h200.py on M32's record and changed copies of it
#      (tests/stage4/test_m32_plan.py, test_m32_h200.py), and of model/m34_h200.py on M34's
#      (tests/stage4/test_m34_h200.py);
#   4. the rental's scripts (tests/m20/test_scripts.py): scripts/m20-gpu.sh rehearsed in a made-up bundle with
#      stand-ins for nvidia-smi, nvcc, cargo, taskset and the command `tensor`, to its last line and into the
#      figures, and stopped at each step; and the files of the bundle (scripts/m20-paths.sh) held to what the run
#      builds and reads; since M32 the same of scripts/m32-gpu.sh (tests/m20/test_m32.py), with stand-ins for
#      vLLM's environment too; since M34 the same of scripts/m34-gpu.sh and scripts/serve-ladder.py
#      (tests/m20/test_m34.py), with stand-ins for docker and for vLLM 0.32.0's server, which answers the ladder's
#      requests on a port of this machine; since M36 the first checks of scripts/m36-gpu.sh, the
#      pins it reads and the commands it names (tests/m20/test_m36.py), its steps on the card not rehearsed; since
#      M38 the same of scripts/m38-gpu.sh, with the test files and the tests it names (tests/m20/test_m38.py); since
#      M39 the same of scripts/m39-gpu.sh, with the lines it matches rendered from the code's own format strings and
#      its steps' functions run on a stand-in for the command `tensor` (tests/m20/test_m39.py); since
#      M40 the session's two orders, scripts/m40-session.sh, rehearsed with stand-ins whose lines are rendered from
#      crates/tensor-host/src/card.rs, and scripts/m40-peaks.py on made-up samples (tests/m20/test_m40.py); since
#      M41 the card's check of the batching's step, scripts/m41-card.sh, its lines rendered from card.rs and its
#      function run with a stand-in for the command `tensor` (tests/m20/test_m41.py); since M43 its run,
#      scripts/m43-gpu.sh, its functions scripts/m43-session.sh (the download of two files from local addresses, the
#      census and the session, with stand-ins whose lines are rendered from card.rs and memory.rs) and its bundle
#      (tests/m20/test_m43.py).
# What it cannot check: that nvcc builds card.cu, and that the kernels give the host's results on a card; the card's
# check, step 4 of scripts/m20-gpu.sh on the card, does that before any time is taken. The rehearsal of step 4
# shows that the script's steps follow one another, and nothing about a card.
#
#   scripts/m20-local.sh               all four parts (scripts/test-all.sh runs it so)
#   scripts/m20-local.sh --cargo       part 1 only
#   scripts/m20-local.sh --no-cargo    parts 2 to 4
# CI (.github/workflows/cpu-tests.yml) runs parts 2 to 4 with --no-cargo, and part 1's cargo test itself, in shards.
# Any other argument is refused.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

PARTS=all
case "$#:${1:-}" in
  0:) ;;
  1:--cargo) PARTS=cargo ;;
  1:--no-cargo) PARTS=rest ;;
  *) echo "usage: scripts/m20-local.sh [--cargo | --no-cargo]" >&2; exit 2 ;;
esac

if [ "$PARTS" != rest ]; then
  echo "== 1. the host's passes against the CPU prover (crates/tensor-card, cargo test)"
  (cd crates/tensor-card && cargo test --release --locked 2>&1 | grep -E '^(test result|error|warning)')
fi
if [ "$PARTS" = cargo ]; then
  echo "M20 LOCAL PART 1 PASSED"
  exit 0
fi

echo "== 2. the card's code, clang's syntax check"
command -v clang++ > /dev/null || { echo "no clang++ here: the syntax check needs it" >&2; exit 1; }
for arch in sm_89 sm_90; do
  for side in --cuda-device-only --cuda-host-only; do
    clang++ -x cuda "--cuda-gpu-arch=$arch" -nocudainc -nocudalib "$side" -fsyntax-only -std=c++17 \
      -Wall -Wextra -Werror -Icrates/tensor-card/cuda/stub -Icrates/tensor-gpu/cuda/stub \
      -Icrates/tensor-card/include -Icrates/tensor-gpu/include crates/tensor-card/cuda/card.cu
    echo "SYNTAX ok $arch $side"
  done
done

echo "== 3. the figures' tests (tests/stage4/test_m20_card.py, test_m22_card.py, test_m23_card.py, test_m25_h200.py, test_m26_card.py, test_m27_card.py, test_m32_plan.py, test_m32_h200.py, test_m34_h200.py)"
python3 -I tests/stage4/test_m20_card.py 2>&1 | tail -1
python3 -I tests/stage4/test_m22_card.py 2>&1 | tail -1
python3 -I tests/stage4/test_m23_card.py 2>&1 | tail -1
python3 -I tests/stage4/test_m25_h200.py 2>&1 | tail -1
python3 -I tests/stage4/test_m26_card.py 2>&1 | tail -1
python3 -I tests/stage4/test_m27_card.py 2>&1 | tail -1
python3 -I tests/stage4/test_m32_plan.py 2>&1 | tail -1
python3 -I tests/stage4/test_m32_h200.py 2>&1 | tail -1
python3 -I tests/stage4/test_m34_h200.py 2>&1 | tail -1

echo "== 4. the rental's scripts, rehearsed with stand-ins, and the bundle's files (tests/m20/test_scripts.py, test_m32.py, test_m34.py, test_m36.py, test_m38.py, test_m39.py, test_m40.py, test_m41.py, test_m43.py)"
python3 -I tests/m20/test_scripts.py 2>&1 | tail -1
python3 -I tests/m20/test_m32.py 2>&1 | tail -1
python3 -I tests/m20/test_m34.py 2>&1 | tail -1
python3 -I tests/m20/test_m36.py 2>&1 | tail -1
python3 -I tests/m20/test_m38.py 2>&1 | tail -1
python3 -I tests/m20/test_m39.py 2>&1 | tail -1
python3 -I tests/m20/test_m40.py 2>&1 | tail -1
python3 -I tests/m20/test_m41.py 2>&1 | tail -1
python3 -I tests/m20/test_m43.py 2>&1 | tail -1

if [ "$PARTS" = rest ]; then echo "M20 LOCAL PARTS 2 TO 4 PASSED"; else echo "M20 LOCAL PASSED"; fi
