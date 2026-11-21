#!/usr/bin/env bash
# Runs every test in the repository. Exits non-zero if any step fails.
#
#   scripts/test-all.sh           everything, including the full-size M0 runs and the M1 exit test
#   scripts/test-all.sh --quick   skip what is large or needs downloaded files: the full-size M0 runs
#                                 (100 MB input, one million products) and the M1 exit test (GPT-2 124M)
#
# Prerequisites: README.md, "Set up" (Rust, Python 3, the SP1 toolchain 6.10.0, protoc, uv), then
#   scripts/m1-setup.sh --env-only   for --quick (the Python environment of convert/), or
#   scripts/m1-setup.sh              for everything (also downloads GPT-2 124M and converts it).
# The script prints its own wall time at the end. The first run also compiles the SP1 SDK. Measured
# run times: research/runs/M1-exit-test.md, section 8; of the M0 part alone, with build size and peak
# memory: research/runs/M0-exit-test.md, section 6.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

QUICK=0
[ "${1:-}" = "--quick" ] && QUICK=1

step() { printf '\n=== %s\n' "$*"; }

step "1/9 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py)"
python3 -I model/model.py >/dev/null
python3 -I model/designs.py >/dev/null
python3 -I model/m0_sp1.py >/dev/null
python3 -I model/m1_products.py >/dev/null
python3 -I model/m1_runs.py >/dev/null
echo "ok"

step "2/9 packed kernel equals the plain loop (model/kernels)"
(cd model/kernels && cargo test --release)

require_sp1_tools
require_m1_env
[ "$QUICK" = 1 ] || require_m1_setup

step "3/9 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)"
(cd spike/m0 && cargo test --release -p m0-field)

step "4/9 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)"
(cd spike/m0 && cargo test --release -p m0-host)

step "5/9 integer GPT-2, NumPy: primitives against the test vectors, synthetic models against plain integers (convert/tests)"
"$M1_PYTHON" -I -m unittest discover -s convert/tests

step "6/9 integer GPT-2, Rust: the same vectors and synthetic models (crates/), first with overflow checks, then optimised"
cargo test
cargo test --release

step "7/9 crates/model has no floating point and compiles for SP1's guest target"
if grep -rnE '\bf(32|64)\b' crates/model/src; then
  echo "floating-point type in crates/model/src" >&2
  exit 1
fi
echo "no f32 or f64 in crates/model/src"
# As SP1's own build does (sp1-build 6.10.0, crates/build/src/command): the compiler of the
# 'succinct' toolchain, the target riscv64im-succinct-zkvm-elf, and these two code generation flags.
# This shows that the crate compiles for the guest. It does not run it there: that is milestone M2.
RUSTC="$(rustc +succinct --print sysroot)/bin/rustc" \
  CARGO_ENCODED_RUSTFLAGS="$(printf -- '-C\037passes=lower-atomic\037-C\037panic=abort')" \
  cargo build --release --target riscv64im-succinct-zkvm-elf -p intgpt2-model --target-dir target/guest-check
ls target/guest-check/riscv64im-succinct-zkvm-elf/release/libintgpt2_model.rlib

if [ "$QUICK" = 1 ]; then
  step "8/9 full-size M0 exit test: skipped (--quick)"
  step "9/9 M1 exit test on GPT-2 124M: skipped (--quick)"
else
  step "8/9 full-size M0 exit test (scripts/m0-exit-test.sh)"
  scripts/m0-exit-test.sh
  step "9/9 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)"
  scripts/m1-exit-test.sh
fi

printf '\nwall time of this script: %d s\n' "$SECONDS"
printf '\nALL TESTS PASSED\n'
