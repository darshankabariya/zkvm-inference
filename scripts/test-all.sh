#!/usr/bin/env bash
# Runs every test in the repository. Exits non-zero if any step fails.
#
#   scripts/test-all.sh           everything, including the full-size M0 exit test
#   scripts/test-all.sh --quick   skip the full-size M0 runs (100 MB input, one million products)
#
# Prerequisites: README.md, "Set up" (Rust, Python 3, the SP1 toolchain 6.10.0, protoc).
# Run time on an Apple M4 Pro: about 45 seconds once built, about 5 seconds with --quick. The first
# run also compiles the SP1 SDK (a few minutes, about 1.6 GB of build output under spike/m0).
# Peak memory about 9 GB in the full-size M0 run; under 1 GB with --quick.
set -euo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/env.sh"
cd "$ROOT"

QUICK=0
[ "${1:-}" = "--quick" ] && QUICK=1

step() { printf '\n=== %s\n' "$*"; }

step "1/5 cost model scripts run (model/model.py, model/designs.py, model/m0_sp1.py)"
python3 -I model/model.py >/dev/null
python3 -I model/designs.py >/dev/null
python3 -I model/m0_sp1.py >/dev/null
echo "ok"

step "2/5 packed kernel equals the plain loop (model/kernels)"
(cd model/kernels && cargo test --release)

require_sp1_tools

step "3/5 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)"
(cd spike/m0 && cargo test --release -p m0-field)

step "4/5 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)"
(cd spike/m0 && cargo test --release -p m0-host)

if [ "$QUICK" = 1 ]; then
  step "5/5 full-size M0 exit test: skipped (--quick)"
else
  step "5/5 full-size M0 exit test (scripts/m0-exit-test.sh)"
  scripts/m0-exit-test.sh
fi

printf '\nALL TESTS PASSED\n'
