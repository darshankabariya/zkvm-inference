#!/usr/bin/env python3
"""Figures of milestone M13, "cost the inner-product precompile" (plan/BUILD-PLAN.md, "Milestone M13").

Run: python3 -I model/m13_precompile.py [RECORD]       everything below, from the record of M13
     python3 -I model/m13_precompile.py --sp1 DIR      also count the key files of SP1 6.10.0 in DIR,
                                                       cargo's registry folder of the sp1-* crates

What it derives, in this order.

1. From SP1's source as read in research/evidence/sp1-findings.md, section H17 (the inputs below, each
   with its file and line): what one call of the 256-bit multiply-add costs in prover gas; how many
   shapes, so how many keys, the map of recursion keys has for the clusters of tables of SP1 6.10.0's
   core machine, and for a machine with one table more. With --sp1 it also counts the keys in the files
   that the release ships, and requires them to be that number.

The figures of the variant and of the projection are added below in step 4 of M13.

Grades: every figure printed is derived, from SP1's source (asserted by SP1, read at release 6.10.0) or
from the measured runs of the records. Nothing here was run in SP1 or proved. No security claim.
"""
import os
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M13-exit-test.md")

# ---- SP1 6.10.0, as read (research/evidence/sp1-findings.md, sections C5, H14, H16 and H17) ----------
# Columns and constraints of one row of a table: sp1-core-executor-6.10.0/src/artifacts/rv64im_costs.json
# and rv64im_complexity.json (line numbers in H17).
ROW = {
    "Uint256Ops": (477, 297),        # costs line 43, complexity line 41
    "SyscallInstrs": (65, 93),       # line 3 of both
    "MemoryLocal": (20, 4),          # line 92 of both
    "Global": (241, 216),            # line 34 of both
}
GAS_NORMALIZATION = 191              # sp1-core-executor-6.10.0/src/report.rs, 17 and 74 to 80


def gas(cells, constraints):
    """PGU of rows with these totals: (3 * area + complexity) / 10, then * 10 / 191 (gas.rs, 95 to 98;
    report.rs, 74 to 80). Kept as a fraction here; SP1 rounds only the total of a run."""
    return (3 * cells + constraints) / GAS_NORMALIZATION


def row_gas(name, rows=1):
    cols, cons = ROW[name]
    return gas(rows * cols, rows * cons)


def call_gas():
    """One call of syscall_uint256_mul_with_carry: one row of Uint256Ops and the ecall's row of
    SyscallInstrs; a retained call adds no Global or SyscallCore row (H17)."""
    return row_gas("Uint256Ops") + row_gas("SyscallInstrs")


def first_touch_gas():
    """A word of memory that a shard meets for the first time: one MemoryLocal row, two Global rows."""
    return row_gas("MemoryLocal") + row_gas("Global", 2)


# The shapes of recursion programs (sp1-prover-6.10.0/src/shapes.rs, create_all_input_shapes, 702 to 740;
# normalize_program_parameter_space, 742 to 755; max_main_multiple_for_preprocessed_multiple, 697 to 700).
MAX_PROGRAM_SIZE = 1 << 22               # sp1-core-executor-6.10.0/src/program.rs, 28
CORE_LOG_STACKING_HEIGHT = 21            # sp1-prover-6.10.0/src/components.rs, 16
CORE_MAX_LOG_ROW_COUNT = 22              # same file, 17
ELEMENT_THRESHOLD = (1 << 28) + (1 << 27)  # sp1-core-executor-6.10.0/src/opts.rs, 12
PADDED_ELEMENT_THRESHOLD = ELEMENT_THRESHOLD + (1 << CORE_LOG_STACKING_HEIGHT)   # shapes.rs, 95 to 96
PREPROCESSED = {"program": 16, "range": 2, "byte": 7}   # ProgramPreprocessedCols, RangePreprocessedCols, BytePreprocessedCols
RANGE_ROWS, BYTE_ROWS = 1 << 17, 1 << 16
DEFAULT_ARITY = 4                        # shapes.rs, 71
# The clusters of tables of the core machine (sp1-core-machine-6.10.0/src/riscv/mod.rs, 569 to 594 and
# 717 to 787), without the feature mprotect: the core cluster with none, each one and all of its six
# extensions, one special cluster, one of the memory boundary, 22 of precompiles.
CORE_EXTENSIONS, PRECOMPILE_CLUSTERS = 6, 22


def clusters(extensions=CORE_EXTENSIONS, precompiles=PRECOMPILE_CLUSTERS):
    """The core cluster with no extension, with each one, with all (riscv/mod.rs, 743 to 746), the
    special cluster, the memory boundary, and the precompile clusters."""
    return 1 + extensions + 1 + 1 + 1 + precompiles


def combinations():
    """Normalize shapes per cluster: preprocessed multiples 1..=max, main multiples 1..=max for each,
    and the two padding counts, each from 1 to ceil(2^21 / 2^22) = 1."""
    unit = 1 << CORE_LOG_STACKING_HEIGHT
    pre = (MAX_PROGRAM_SIZE * PREPROCESSED["program"] + RANGE_ROWS * PREPROCESSED["range"]
           + BYTE_ROWS * PREPROCESSED["byte"])
    max_pre = -(-pre // unit)
    padding = -(-(1 << CORE_LOG_STACKING_HEIGHT) // (1 << CORE_MAX_LOG_ROW_COUNT))
    total = 0
    for p in range(1, max_pre + 1):
        total += -(-(PADDED_ELEMENT_THRESHOLD - p * unit) // unit)
    return total * padding * padding, max_pre


def shapes(n_clusters):
    """Every normalize shape of every cluster, the compose shapes of arity 1 to 4, deferred, shrink."""
    per, _ = combinations()
    return per * n_clusters + DEFAULT_ARITY + 2


def read_key_map(path):
    """A map of recursion keys as sp1-prover 6.10.0 ships it, bincode of BTreeMap<[SP1Field; 8], usize>:
    a count of 8 bytes, then 40 bytes a key (8 field elements of 4 bytes, an index of 8). The count and
    whether the indices are 0 to count - 1, each once."""
    data = open(path, "rb").read()
    (n,) = struct.unpack_from("<Q", data, 0)
    if len(data) != 8 + 40 * n:
        raise SystemExit(f"{path}: {len(data)} bytes, not 8 + 40 * {n}")
    index = sorted(struct.unpack_from("<Q", data, 8 + 40 * i + 32)[0] for i in range(n))
    return len(data), n, index == list(range(n))


def read_verifier_keys(path):
    """sp1-verifier 6.10.0's vk-artifacts/verifier_vks.bin, bincode of VerifierRecursionVks: the root
    (8 field elements), the flag of key checks (one byte), the number of keys (8 bytes)."""
    data = open(path, "rb").read()
    if len(data) != 41:
        raise SystemExit(f"{path}: {len(data)} bytes, not 41")
    root = struct.unpack_from("<8I", data, 0)
    return root, data[32], struct.unpack_from("<Q", data, 33)[0]


def print_sp1(registry=None):
    print("== SP1 6.10.0, as read in its source (research/evidence/sp1-findings.md, section H17); derived")
    print(f"   one call of the 256-bit multiply-add: a row of Uint256Ops ({ROW['Uint256Ops'][0]} columns, "
          f"{ROW['Uint256Ops'][1]} constraints) and the ecall's row of SyscallInstrs ({ROW['SyscallInstrs'][0]}, "
          f"{ROW['SyscallInstrs'][1]}): {call_gas():.3f} PGU, before the instructions that write its operands")
    print(f"   a word of memory a shard meets for the first time: one row of MemoryLocal and two of Global, "
          f"{ROW['MemoryLocal'][0] + 2 * ROW['Global'][0]} elements, {first_touch_gas():.3f} PGU")
    per, max_pre = combinations()
    now = clusters()
    print(f"   recursion shapes: {per:,d} combinations of the normalize parameters ({max_pre} preprocessed "
          f"multiples) for each of {now} clusters of tables, and {DEFAULT_ARITY + 2} more: {shapes(now):,d}")
    more = clusters(CORE_EXTENSIONS + 1, PRECOMPILE_CLUSTERS + 1)
    print(f"   with one table more, retained in its shard and a precompile cluster of its own as the 256-bit "
          f"one is: {more} clusters, {shapes(more):,d} shapes, {shapes(more) - shapes(now):,d} more")
    if registry is None:
        return
    vk_map = os.path.join(registry, "sp1-prover-6.10.0", "src", "vk_map.bin")
    dummy = os.path.join(registry, "sp1-prover-6.10.0", "src", "vk_map_dummy.bin")
    verifier = os.path.join(registry, "sp1-verifier-6.10.0", "vk-artifacts", "verifier_vks.bin")
    for name, path in (("vk_map.bin", vk_map), ("vk_map_dummy.bin", dummy)):
        size, n, ok = read_key_map(path)
        print(f"   counted: sp1-prover-6.10.0/src/{name}, {size:,d} bytes, {n:,d} keys, their indices "
              f"{'0 to ' + format(n - 1, ',d') + ', each once' if ok else 'NOT a permutation'}")
    root, flag, n = read_verifier_keys(verifier)
    print(f"   counted: sp1-verifier-6.10.0/vk-artifacts/verifier_vks.bin, the root {' '.join('%08x' % r for r in root)}, "
          f"key checks {flag}, {n:,d} keys")
    _, in_map, _ = read_key_map(vk_map)
    if not (in_map == n == shapes(now)):
        raise SystemExit(f"the counts differ: map {in_map}, verifier {n}, shapes {shapes(now)}")
    print(f"   the release's map, the verifier's count and the shapes of the clusters agree: {n:,d}")


def main(argv):
    registry = None
    args = list(argv)
    if "--sp1" in args:
        i = args.index("--sp1")
        if i + 1 >= len(args):
            raise SystemExit("--sp1 needs the folder of cargo's registry that holds sp1-prover-6.10.0")
        registry = args[i + 1]
        del args[i:i + 2]
    print_sp1(registry)


if __name__ == "__main__":
    main(sys.argv[1:])
