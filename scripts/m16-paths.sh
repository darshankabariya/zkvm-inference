# Sourced by scripts/m16-bundle.sh, and read by tests/m16/test_scripts.py: which tracked files go to a rented
# machine for roadmap item 13. A rented machine is someone else's disk, so a bundle holds what its run reads and
# nothing else of this repository.

# The bench's run (scripts/m16-gpu.sh): the script, the decision about the card (scripts/m5-gpu-setup.sh
# --decide, with the file it sources), the code that nvcc builds, and the licences that code is under.
M16_BENCH_PATHS=(
  scripts/m16-gpu.sh
  scripts/m5-gpu-setup.sh
  scripts/env.sh
  crates/tensor-gpu/include
  crates/tensor-gpu/cuda/bench.cu
  LICENSE-APACHE
  LICENSE-MIT
  NOTICE
)

# With --with-sp1 the bundle of scripts/m5-bundle.sh is made without these (M5_BUNDLE_LEAVE_OUT): no step of
# scripts/m5-gpu-setup.sh or of `scripts/m5-gpu-run.sh smallest` reads them. What stays is what SP1's smallest
# proof needs: the crates of the two recorded programs with their prover and verifiers, scripts/, tests/ with
# its fixtures, programs/, patches/, convert/ and the licences.
M16_M5_LEAVE_OUT=(
  docs plan research specs model spike release attachments .github
  crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-model-guest crates/tensor-host
  crates/tensor-gpu crates/README.md
  tests/stage4 tests/m14 tests/m16 tests/fidelity tests/README.md
  scripts/m14-exit-test.sh scripts/m15-exit-test.sh scripts/m16-bundle.sh scripts/m16-gpu.sh scripts/m16-local.sh
  scripts/m16-paths.sh scripts/m17-exit-test.sh scripts/m18-exit-test.sh scripts/m19-exit-test.sh
  crates/tensor-card tests/m20
  scripts/m20-bundle.sh scripts/m20-gpu.sh scripts/m20-local.sh scripts/m20-paths.sh
  scripts/test-all.sh scripts/fidelity-gate.py
  crates/tensor-model-verifier programs/tensor-model-guest scripts/verify-release-b.sh tests/release
  README.md RESULTS.md BUILDING.md INTEGRATION.md ADDING-A-MODEL.md CONTRIBUTING.md SECURITY.md CHANGELOG.md
  CLAUDE.md
)
