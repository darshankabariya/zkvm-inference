#!/usr/bin/env bash
# The checks of roadmap item 13's kit that run without a card or NVIDIA's compiler (crates/tensor-gpu):
#   1. the host's build of the code the card runs (include/zk/), against the CPU prover of crates/tensor
#      (tests/agree.rs): fields, SHA-256, the permutations, leaves and trees, the encoding, every round and
#      fold, and whole passes, bit for bit;
#   2. the card's code, cuda/bench.cu, through clang's syntax check for compute capabilities 8.9 and 9.0, on
#      both its sides (the card's and the host's), with warnings as errors, against cuda/stub/ in place of
#      NVIDIA's headers: it finds what the language refuses, not what nvcc or a card would do;
#   3. the tests of model/m16_cards.py on made-up records in the bench's line formats;
#   4. the scripts of the rental (tests/m16/test_scripts.py): scripts/m16-gpu.sh rehearsed in a made-up bundle
#      with stand-ins for nvidia-smi, nvcc, taskset and the bench, to its last line and into the projection, and
#      stopped at each step; and the files of the bundle (scripts/m16-paths.sh) held to what the run reads.
# What it cannot check: that nvcc builds the bench, and that the kernels give the host's results on a card;
# `bench check`, the first step of scripts/m16-gpu.sh on the card, does that. The rehearsal of step 4 shows
# that the script's steps follow one another, and nothing about a card.
#
#   scripts/m16-local.sh
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

echo "== 1. the host's code against the CPU prover (crates/tensor-gpu, cargo test)"
(cd crates/tensor-gpu && cargo test --release --locked 2>&1 | grep -E '^(test result|error|warning)' )

echo "== 2. the card's code, clang's syntax check"
command -v clang++ > /dev/null || { echo "no clang++ here: the syntax check needs it" >&2; exit 1; }
for arch in sm_89 sm_90; do
  for side in --cuda-device-only --cuda-host-only; do
    clang++ -x cuda "--cuda-gpu-arch=$arch" -nocudainc -nocudalib "$side" -fsyntax-only -std=c++17 \
      -Wall -Wextra -Werror -Icrates/tensor-gpu/cuda/stub -Icrates/tensor-gpu/include \
      crates/tensor-gpu/cuda/bench.cu
    echo "SYNTAX ok $arch $side"
  done
done

echo "== 3. the projection's tests (tests/stage4/test_m16_cards.py)"
python3 -I tests/stage4/test_m16_cards.py 2>&1 | tail -1

echo "== 4. the rental's scripts, rehearsed with stand-ins, and the bundle's files (tests/m16/test_scripts.py)"
python3 -I tests/m16/test_scripts.py 2>&1 | tail -1

echo "M16 LOCAL PASSED"
