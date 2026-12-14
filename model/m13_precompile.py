#!/usr/bin/env python3
"""Figures of milestone M13, "cost the inner-product precompile" (plan/BUILD-PLAN.md, "Milestone M13").

Run: python3 -I model/m13_precompile.py [RECORD]       every figure below, from the record of M13
     python3 -I model/m13_precompile.py --sp1 DIR      also count the key files of SP1 6.10.0 in DIR,
                                                       cargo's registry folder of the sp1-* crates

RECORD is research/runs/M13-exit-test.md by default. What is derived, in this order:

1. From SP1's source as read in research/evidence/sp1-findings.md, section H17 (the inputs below, each
   with its file and line): what one call of the 256-bit multiply-add costs in prover gas; how many
   shapes, so how many keys, the map of recursion keys has for the clusters of tables of SP1 6.10.0's
   core machine, and for a machine with one table more. With --sp1 it also counts the keys in the files
   the release ships and requires them to be that number.

2. The variant of step 3 (crates/check/src/wide.rs) beside the recorded programs of M12: cycles and
   prover gas of both models on 16 + 16 and 512 + 512 tokens, from the runs of scripts/m13-runs.sh (at commit cc8f146) in the
   record (sections `## Mode checked, MODEL-PROGRAM-SIZE: `, PROGRAM `recorded`, `selftest` or `uint256`).
   The recorded program's runs must give the cycles and the gas of the record of M12, which
   model/m12_stage2.py reads (one program, one request: the executor is deterministic); the variant's
   calls of the operation must be the multiply-accumulates of the check (its line CHECKED), one call each.
   What changed, by part of the run (the regions, grouped as model/m10_gemma3.py groups them).

3. What the loops of the check cost, two ways. (a) Derived from the instructions of one iteration of
   each loop, as model/guest_loops.py reads them from the programs (quoted in the record), with the
   columns and constraints of each instruction's table (ROW below): the rows of the instructions only,
   per multiply-accumulate. (b) Measured as a difference: the self-test runs the recorded loop once more
   beside the variant, so its prover gas less the variant's is what the loop's sums add to a run, the
   words of memory they read first in a shard included, and the comparisons of the self-test, which are
   per sum and not per term, beside it.

4. The projection for a dedicated inner-product table, in SP1's cost terms. The run without the
   instructions of the loop's sums: the recorded run's gas less (a), every row of memory kept, since a
   table reads the same operands. Then, per term, a row of the table: from a lower bound, the arithmetic
   of one term with both challenges in limbs of 8 bits and the operands' memory accesses (ARITH and
   ACCESS below), to an upper one, a row of SP1's own 256-bit table per term; and per call the ecall's
   row and the instructions that start it. Two shapes of call: one dot of K terms, and T dots against one
   vector that the call reads once (the vector's limbs and accesses shared by T terms). The ceiling: the
   sums cost nothing. The same method predicts the measured variant from (a) and the variant's own loops;
   its error is printed beside it. Proving time: the projected gas times the seconds per unit of gas of
   M12's full request of the same model on the third machine of M12 (model/m12_proofs.py reads them),
   and the multiple of serving cost with that machine's serving run; milestone M10 found that gas did
   not predict time across programs (sp1-findings.md, H16), so these are projections and nothing more.

Grades: the cycles and prover gas of the runs are measured; every other figure is derived, or projected
where it says so. Nothing was proved. No security claim. Gemma 3 270M is Google's model, released under
the Gemma Terms of Use (https://ai.google.dev/gemma/terms); scripts/m10-setup.sh downloads it, and
whoever runs that script is bound by them.
"""
import os
import re
import struct
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M13-exit-test.md")
M12_RECORD = os.path.join(ROOT, "research", "runs", "M12-exit-test.md")
M12_MACHINES = os.path.join(ROOT, "research", "runs", "M12-full-requests.md")
MODELS = {"gpt2": "GPT-2 124M", "gemma3": "Gemma 3 270M"}
SIZES = {"16x16": (16, 16), "512x512": (512, 512)}
PROGRAMS = ("recorded", "uint256", "selftest")


def load(name):
    sys.path.insert(0, HERE)
    try:
        return __import__(name)
    finally:
        sys.path.pop(0)


# ---- SP1 6.10.0, as read (research/evidence/sp1-findings.md, sections C2, C5, H14, H16 and H17) --------
# Columns and constraints of one row of a table: sp1-core-executor-6.10.0/src/artifacts/rv64im_costs.json
# and rv64im_complexity.json, with the line of each in the two files.
ROW = {
    "Add": (33, 16),            # 58, 58
    "Addi": (30, 15),           # 84, 84
    "Addw": (36, 21),           # 77, 77
    "Sub": (33, 16),            # 5, 5
    "Subw": (32, 16),           # 96, 96
    "Mul": (82, 61),            # 107, 107
    "DivRem": (246, 348),       # 87, 87
    "Lt": (44, 42),             # 114, 114
    "Bitwise": (51, 20),        # 6, 6
    "ShiftLeft": (65, 69),      # 91, 91
    "ShiftRight": (69, 78),     # 59, 59
    "LoadByte": (47, 32),       # 75, 75
    "LoadHalf": (44, 33),       # 20, 20
    "LoadWord": (44, 33),       # 71, 71
    "LoadDouble": (39, 24),     # 122, 121
    "StoreByte": (50, 32),      # 63, 63
    "StoreHalf": (45, 27),      # 46, 46
    "StoreWord": (44, 27),      # 26, 26
    "StoreDouble": (39, 23),    # 37, 37
    "Branch": (45, 49),         # 111, 111
    "Jal": (31, 24),            # 42, 48
    "Jalr": (35, 26),           # 108, 109
    "UType": (31, 19),          # 53, 53
    "AluX0": (34, 17),          # 52, 52
    "SyscallInstrs": (65, 93),  # 3, 3
    "Uint256Ops": (477, 297),   # 43, 41
    "MemoryLocal": (20, 4),     # 92, 92
    "Global": (241, 216),       # 34, 34
}
GAS_NORMALIZATION = 191         # sp1-core-executor-6.10.0/src/report.rs, 17 and 74 to 80

# The table of each instruction as llvm-objdump names it (C1: sp1-core-executor's opcode map; the
# disassembler's pseudo-instructions are the base instructions they stand for).
CHIP_OF = {}
for chip, names in {
    "Add": "add", "Sub": "sub neg", "Addw": "addw addiw sext.w", "Subw": "subw negw", "Addi": "addi mv li",
    "AluX0": "nop", "Mul": "mul mulh mulhu mulhsu mulw", "DivRem": "div divu rem remu divw divuw remw remuw",
    "Bitwise": "and or xor andi ori xori not zext.b", "Lt": "slt sltu slti sltiu seqz snez sltz sgtz",
    "ShiftLeft": "sll slli sllw slliw", "ShiftRight": "srl srli sra srai srlw srliw sraw sraiw",
    "LoadByte": "lb lbu", "LoadHalf": "lh lhu", "LoadWord": "lw lwu", "LoadDouble": "ld",
    "StoreByte": "sb", "StoreHalf": "sh", "StoreWord": "sw", "StoreDouble": "sd",
    "Branch": "beq bne blt bge bltu bgeu beqz bnez blez bgez bltz bgtz", "Jal": "j jal call",
    "Jalr": "jalr jr ret", "UType": "lui auipc", "SyscallInstrs": "ecall",
}.items():
    for name in names.split():
        CHIP_OF[name] = chip
MULTIPLIES = {"mul", "mulh", "mulhu", "mulhsu", "mulw"}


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


def instructions_gas(ops):
    """The rows of these instructions, one each; the ecall's call of the 256-bit table adds that row."""
    total = 0.0
    for op in ops:
        if op not in CHIP_OF:
            raise SystemExit(f"no table known for the instruction {op!r}: add it to CHIP_OF")
        total += row_gas(CHIP_OF[op])
        if op == "ecall":
            total += row_gas("Uint256Ops")
    return total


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


# ---- the record of M13 ---------------------------------------------------------------------------------
RE_SECTION = re.compile(r"^## Mode checked, (gpt2|gemma3)-(recorded|selftest|uint256)-(16x16|512x512): ")
RE_RESULT = re.compile(r"^RESULT execute mode=checked prompt=(\d+) reply=(\d+) weights_bytes=\d+ hints_bytes=\d+ "
                       r"cycles=(\d+) gas=(\d+) wall_s=([0-9.]+) checks_passed=(\d+) requests=(\d+)$")
RE_REGION = re.compile(r"^REGION (\S+) cycles=(\d+) calls=(\d+)$")
RE_SYSCALL = re.compile(r"^SYSCALL (\S+) (\d+)$")
RE_CHECKED = re.compile(r"^CHECKED hints=(\d+) challenges=(\d+) weight_pass=(\d+) linear_rows=(\d+) attention=(\d+)$")
RE_LOOPS_COMMAND = re.compile(r"^\$ python3 -I model/guest_loops\.py(?: (--m13))? ?(\S*)$")
RE_LOOPS_FUNCTION = re.compile(r"^   (?:mode checked|the variant of M13): .*\(([^()]*)\): (\d+) such loops?$")
RE_LOOP = re.compile(r"^ {6,}(\d+) instructions at ([0-9a-f]+) to ([0-9a-f]+): (.*)$")
RE_LOOPS_ANY = re.compile(r"^   \S.*: (?:\d+ such loops?|no function .*)$")


def parse(path):
    """{(model, program, size): run} and {(model, program): {function: [loop]}} of the record. A run:
    cycles, gas, its regions {name: (cycles, calls)}, its syscalls {name: count} and the counts of its
    line CHECKED. A loop: the instructions of one iteration, in order."""
    runs, loops, key, loops_key, function = {}, {}, None, None, None
    regions, syscalls, checked = {}, {}, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = RE_SECTION.match(line)
            if m:
                key, regions, syscalls, checked, loops_key = m.groups(), {}, {}, None, None
                continue
            m = RE_LOOPS_COMMAND.match(line)
            if m:
                variant, elf = m.groups()
                model = "gemma3" if "gemma3" in elf else "gpt2"
                loops_key, function, key = (model, "uint256" if variant else "recorded"), None, None
                loops.setdefault(loops_key, {})
                continue
            if loops_key is not None:
                m = RE_LOOPS_FUNCTION.match(line)
                if m:
                    function = m.group(1)
                    loops[loops_key].setdefault(function, [])
                    continue
                if RE_LOOPS_ANY.match(line):
                    function = None         # a function of mode plain, or one not in the program
                    continue
                m = RE_LOOP.match(line)
                if m and function is not None:
                    ops = [op.strip() for op in m.group(4).split(",")]
                    if len(ops) != int(m.group(1)):
                        raise SystemExit(f"{path}: a loop of {m.group(1)} instructions lists {len(ops)}")
                    loops[loops_key][function].append(ops)
                    continue
                if line.startswith("#") or line.startswith("$"):
                    loops_key = None
            if key is None:
                continue
            m = RE_REGION.match(line)
            if m:
                regions[m.group(1)] = (int(m.group(2)), int(m.group(3)))
                continue
            m = RE_SYSCALL.match(line)
            if m:
                syscalls[m.group(1)] = int(m.group(2))
                continue
            m = RE_CHECKED.match(line)
            if m:
                checked = dict(zip(("hints", "challenges", "weight_pass", "linear_rows", "attention"),
                                   map(int, m.groups())))
                continue
            m = RE_RESULT.match(line)
            if m:
                if checked is None:
                    raise SystemExit(f"{path}: the run {'-'.join(key)} has no line CHECKED before its RESULT")
                runs[key] = {"prompt": int(m.group(1)), "reply": int(m.group(2)), "cycles": int(m.group(3)),
                             "gas": int(m.group(4)), "checks": int(m.group(6)), "regions": regions,
                             "syscalls": syscalls, "checked": checked}
                key = None
    return runs, loops


def shape_of(model):
    """(layers, query heads, entries of a head) of the model, from the scripts that hold them."""
    if model == "gpt2":
        m1 = load("m1_products")
        return m1.L, m1.H, m1.D // m1.H
    m10 = load("m10_gemma3")
    return m10.L, m10.H, m10.D_HEAD


def macs(model, size, checked):
    """The multiply-accumulates of a request by kind: the pass over the weight matrices, the sums of the
    products with a weight matrix (linear rows), the steps of the running sum of the scores checks, and the
    other terms of the two attention checks (their sums). The running sum has one step for each entry of a
    key, so L * H * T * d_head steps a request (SPEC-0002, sections 4.2 and 5)."""
    layers, heads, d_head = shape_of(model)
    t = sum(SIZES[size])
    running = layers * heads * t * d_head
    return {"pass": checked["weight_pass"], "linear": checked["linear_rows"], "running": running,
            "attention": checked["attention"] - running}


def classify(loops):
    """({kind: gas of its instructions per multiply-accumulate}, {kind: instructions per multiply-accumulate})
    of one program, from its innermost loops. A loop's terms are its calls of the 256-bit operation, or else
    its multiplies over four: one term with both challenges is two 64 x 64 -> 128-bit products, a mul and a
    mulh-like instruction each; a loop whose multiplies are not a multiple of four is bookkeeping around
    the sums (addresses, blocks) and is left out. Of the rest: the pass is the loop that reads bytes with
    the most terms an iteration (two rows a step in the recorded program; once a block and column the
    compiler leaves a loop with one, which runs a 512th as often); the running sum of the scores check is
    the loop that reduces, the instructions `srai` and `neg` of field::reduce; the other loops are sums,
    of the products with a weight matrix in the function of those, of the attention checks elsewhere (the
    mean of their loops)."""
    found = {"pass": [], "running": [], "linear": [], "attention": []}
    for function, function_loops in loops.items():
        for ops in function_loops:
            calls = ops.count("ecall")
            multiplies = sum(op in MULTIPLIES for op in ops)
            if calls:
                terms = calls
            elif multiplies and multiplies % 4 == 0:
                terms = multiplies // 4
            else:
                continue
            entry = (instructions_gas(ops) / terms, len(ops) / terms, terms)
            if "lb" in ops or "lbu" in ops:
                found["pass"].append(entry)
            elif "srai" in ops and "neg" in ops:
                found["running"].append(entry)
            elif function.endswith("linear"):
                found["linear"].append(entry)
            else:
                found["attention"].append(entry)
    if found["pass"]:
        most = max(t for _, _, t in found["pass"])
        found["pass"] = [e for e in found["pass"] if e[2] == most]
    if not found["attention"]:
        found["attention"] = found["linear"]
    missing = [kind for kind, f in found.items() if not f]
    if missing:
        raise SystemExit(f"no loop found for: {missing}")
    gas_of = {kind: sum(e[0] for e in f) / len(f) for kind, f in found.items()}
    length = {kind: sum(e[1] for e in f) / len(f) for kind, f in found.items()}
    return gas_of, length


# ---- the dedicated table: a row per term, its columns counted -------------------------------------------
# A term: x, a 32-bit word (a byte in the pass), times (r0, r1), two field elements below 2^61, each
# product added to its own sum of at most 128 bits (SPEC-0002, section 7). The lower bound, the arithmetic
# alone, in limbs of 8 bits as SP1's 256-bit table has them: a product of two limbs of 16 bits reaches 2^32,
# past SP1's field KoalaBear (modulus 2^31 - 2^24 + 1), where a product of two of 8 bits, and a sum of a few
# such, stays inside it. The operands' limbs are the bytes of their reads (below); the two new sums in 16
# limbs each, a carry for each limb of the two sums, and two flags (a real row, the first term of a dot);
# constraints: one for each limb of the two sums, the first-row rule for each, two booleans.
ARITH = {"sums": 32, "carries": 32, "flags": 2}
ARITH_CONSTRAINTS = 32 + 32 + 2
# Reading one word with its bytes: the columns of a memory access with the bytes of its value
# (MemoryAccessColsU8: MemoryAccessCols, 9, and U16toU8Operation, the 4 low bytes, the high bytes being
# expressions; sp1-core-machine-6.10.0/src/memory/consistency/columns.rs, 29 to 43, and
# src/operations/u16_operation.rs, 16 to 18) and of its address (4, as an instruction's AddressOperation;
# C3); constraints per access, an estimate: 6.
ACCESS_COLUMNS, ACCESS_CONSTRAINTS = 17, 6
# A call: the ecall's row, and the instructions that start it (the code and four pointers into registers,
# as the 256-bit call takes them) and step to the next (two), each at the cost of an addi: an estimate.
# SP1 counts a fixed number of rows for each call of a table (sp1-findings.md, H17), so a call takes a
# fixed number K of terms and a longer dot is several calls: the call's cost is shared by K terms.
CALL_INSTRUCTIONS = 7
TERMS_PER_CALL = (8, 16, 64)


def table_term(shape, t=1):
    """(lower, upper) PGU of the table's rows per term. Shape "dot": one dot of K terms a call, each term
    reading x and r0, r1. Shape "shared": T dots against one vector that the call reads once, so the
    vector's limbs and its two accesses are shared by T terms."""
    cols = sum(ARITH.values()) + 3 * ACCESS_COLUMNS
    cons = ARITH_CONSTRAINTS + 3 * ACCESS_CONSTRAINTS
    if shape == "shared":
        shared_cols = 2 * ACCESS_COLUMNS
        cols -= shared_cols * (1 - 1 / t)
        cons -= 2 * ACCESS_CONSTRAINTS * (1 - 1 / t)
    return gas(cols, cons), row_gas("Uint256Ops")


def call_overhead():
    return row_gas("SyscallInstrs") + CALL_INSTRUCTIONS * row_gas("Addi")


def machine3():
    """{model: (seconds per PGU, GPU-seconds per served reply, seconds)} of the full request of M12 on its
    third machine, the proof's own gas from the record of M12's part A (model/m12_stage2.py)."""
    m12p, m12 = load("m12_proofs"), load("m12_stage2")
    runs12, _ = m12.parse(M12_RECORD)
    out = {}
    for model, name in MODELS.items():
        full = m12p.full_requests(M12_MACHINES).get(name)
        if full is None:
            continue
        gas12 = runs12[(model, "one", "512x512")]["gas"]
        out[model] = (full["prove_s"] / gas12, full["b"], full["prove_s"])
    return out


def sci(x):
    """A multiple as the documents write it: 9.32 x 10^4 (model/serving.py)."""
    return load("serving").sci(x)


def ratio(a, b):
    return a / b if b else float("nan")


def main(argv):
    registry = None
    args = list(argv)
    if "--sp1" in args:
        i = args.index("--sp1")
        if i + 1 >= len(args):
            raise SystemExit("--sp1 needs the folder of cargo's registry that holds sp1-prover-6.10.0")
        registry = args[i + 1]
        del args[i:i + 2]
    record = args[0] if args else DEFAULT_RECORD
    print_sp1(registry)
    if not os.path.exists(record):
        return
    runs, loops = parse(record)
    if not runs:
        return
    m12, m10 = load("m12_stage2"), load("m10_gemma3")
    runs12, _ = m12.parse(M12_RECORD)

    print("== the variant of M13 in SP1's executor beside the recorded programs of M12 (cycles and prover gas "
          "measured, one run each; ratios derived)")
    print(f"   {'model':<13} {'request':<8} {'program':<26} {'cycles':>16} {'prover gas':>16} "
          f"{'cycles x':>9} {'gas x':>7}")
    names = {"recorded": "recorded (M12)", "uint256": "256-bit multiply-add", "selftest": "self-test (both)"}
    for model in MODELS:
        for size in SIZES:
            rec = runs.get((model, "recorded", size))
            if rec is None:
                continue
            old = runs12.get((model, "one", size))
            if old is None or (old["cycles"], old["gas"]) != (rec["cycles"], rec["gas"]):
                raise SystemExit(f"{model} {size}: the recorded program's run is not the run of the record of M12")
            for program in PROGRAMS:
                run = runs.get((model, program, size))
                if run is None:
                    continue
                print(f"   {MODELS[model]:<13} {size:<8} {names[program]:<26} {run['cycles']:>16,d} {run['gas']:>16,d} "
                      f"{ratio(run['cycles'], rec['cycles']):>9.3f} {ratio(run['gas'], rec['gas']):>7.3f}")
    print("   the recorded program's runs give the cycles and the prover gas of the record of M12, run for run")

    print("== where the cycles of the variant go, beside the recorded program (regions measured, grouped as "
          "model/m10_gemma3.py groups them; differences derived)")
    for model in MODELS:
        for size in SIZES:
            rec, var = runs.get((model, "recorded", size)), runs.get((model, "uint256", size))
            if rec is None or var is None:
                continue
            k = macs(model, size, var["checked"])
            total = sum(k.values())
            calls = var["syscalls"].get("UINT256_MUL_CARRY", 0)
            print(f"-- {MODELS[model]}, {size}: {total:,d} multiply-accumulates of the check (its line CHECKED), "
                  f"{calls:,d} calls of the 256-bit operation"
                  f"{'' if calls == total else ' : NOT ONE A TERM'}")
            if calls != total:
                raise SystemExit(f"{model} {size}: {calls} calls for {total} multiply-accumulates")
            g_rec, g_var = dict(m10.groups(rec["regions"])), dict(m10.groups(var["regions"]))
            for part in g_rec:
                a, b = g_rec[part], g_var[part]
                if a or b:
                    print(f"   {part:<42} {a:>16,d} {b:>16,d} {ratio(b, a):>7.3f}")
            sums_rec = g_rec["the one pass over every weight matrix"] + g_rec["the sums of the checks"]
            sums_var = g_var["the one pass over every weight matrix"] + g_var["the sums of the checks"]
            print(f"   the pass and the sums: {sums_rec / total:.3f} cycles a multiply-accumulate in the recorded "
                  f"program, {sums_var / total:.3f} in the variant")
            dg = var["gas"] - rec["gas"]
            print(f"   prover gas: {dg:+,d} PGU, {dg / total:+.3f} a multiply-accumulate, against the run's "
                  f"{rec['gas'] / rec['cycles']:.3f} PGU a cycle on average")

    print("== what the loops of the check cost a multiply-accumulate (derived)")
    per_program = {}
    for (model, program), found in sorted(loops.items()):
        per, length = classify(found)
        per_program[model, program] = per
        print(f"   {MODELS[model]}, {'the recorded program' if program == 'recorded' else 'the variant'}: from the "
              f"instructions of one iteration and their tables, PGU (instructions) a multiply-accumulate: the pass "
              f"{per['pass']:.3f} ({length['pass']:g}), a sum of a product with a weight matrix {per['linear']:.3f} "
              f"({length['linear']:g}), of an attention check {per['attention']:.3f} ({length['attention']:g}), "
              f"a step of the running sum {per['running']:.3f} ({length['running']:g})"
              + ("" if program == "recorded" else
                 f"; of a sum of a product with a weight matrix, the call's two rows {call_gas():.3f} and the other "
                 f"instructions {per['linear'] - call_gas():.3f}"))
    for model in MODELS:
        for size in SIZES:
            var, test = runs.get((model, "uint256", size)), runs.get((model, "selftest", size))
            if var is None or test is None:
                continue
            k = macs(model, size, var["checked"])
            total = sum(k.values())
            print(f"   {MODELS[model]}, {size}: the self-test's gas less the variant's, the loop's sums once "
                  f"more with the memory they read first and the comparisons: {(test['gas'] - var['gas']) / total:.3f} "
                  f"PGU a multiply-accumulate; cycles {(test['cycles'] - var['cycles']) / total:.3f}")

    shown = machine3()
    print("== the projection for a dedicated inner-product table (derived from the measured runs; projected)")
    lo_dot, hi = table_term("dot")
    print(f"   a row a term, lower bound: the arithmetic of one term with both challenges in limbs of 8 bits "
          f"({sum(ARITH.values())} columns, {ARITH_CONSTRAINTS} constraints) and three reads of a word with its "
          f"bytes ({ACCESS_COLUMNS} columns, {ACCESS_CONSTRAINTS} constraints each, an estimate): {lo_dot:.3f} PGU")
    print(f"   a row a term, upper bound: a row of SP1's 256-bit table, {ROW['Uint256Ops'][0]} columns and "
          f"{ROW['Uint256Ops'][1]} constraints: {hi:.3f} PGU")
    print(f"   a call: the ecall's row and {CALL_INSTRUCTIONS} instructions at the cost of an addi (an estimate): "
          f"{call_overhead():.3f} PGU; SP1 counts a fixed number of rows a call, so a call takes a fixed number "
          f"K of terms: " + ", ".join(f"{call_overhead() / k:.3f} PGU a term for K = {k}" for k in TERMS_PER_CALL))
    for t in (8, 64):
        lo_sh, _ = table_term("shared", t)
        print(f"   {t} dots against one vector read once: the vector's limbs and accesses shared, lower bound "
              f"{lo_sh:.3f} PGU a term")
    k_lo, k_hi = max(TERMS_PER_CALL), min(TERMS_PER_CALL)
    print(f"   the range below: from the lower bound with K = {k_lo} to the upper bound with K = {k_hi}")
    print("   assumptions: every row of memory of the recorded run stays (a table reads the same operands); a "
          "term is the only work of the table; the shapes of the shards do not change the gas per row")
    results = {}
    for model in MODELS:
        for size in SIZES:
            rec = runs.get((model, "recorded", size))
            var = runs.get((model, "uint256", size))
            if rec is None or var is None or (model, "recorded") not in per_program:
                continue
            k = macs(model, size, rec["checked"])
            total = sum(k.values())
            per = per_program[model, "recorded"]
            instr = sum(k[kind] * per[kind] for kind in k)
            # The table takes the terms; the running sum keeps its reduction at every step as instructions:
            # of its loop, only what a term of a sum costs goes.
            replaced = k["pass"] * per["pass"] + k["linear"] * per["linear"] + k["attention"] * per["attention"] \
                + k["running"] * per["attention"]
            base = rec["gas"] - replaced
            ceiling = rec["gas"] - instr
            g = dict(m10.groups(rec["regions"]))
            c_sums = g["the one pass over every weight matrix"] + g["the sums of the checks"]
            print(f"-- {MODELS[model]}, {size}")
            print(f"   the recorded run: {rec['gas']:,d} PGU; the instructions of the pass and the sums "
                  f"{instr:,.0f} PGU, {100 * instr / rec['gas']:.1f} %; of them a table would take {replaced:,.0f}")
            unexplained = 0.0
            if (model, "uint256") in per_program:
                pv = per_program[model, "uint256"]
                predicted = ceiling + sum(k[kind] * pv[kind] for kind in k)
                unexplained = var["gas"] - predicted
                print(f"   the same method for the measured variant: {predicted:,.0f} PGU predicted, "
                      f"{var['gas']:,d} measured, {ratio(var['gas'], predicted):.3f} times the prediction; of the "
                      f"change against the recorded run it explains {predicted - rec['gas']:+,.0f} of "
                      f"{var['gas'] - rec['gas']:+,d} PGU, "
                      f"{100 * (predicted - rec['gas']) / (var['gas'] - rec['gas']):.0f} %")
            lo_shared, _ = table_term("shared", 64)
            rows = {"ceiling": ceiling,
                    "lower": base + total * (lo_dot + call_overhead() / k_lo),
                    "lower, with the variant's unexplained gas": base + total * (lo_dot + call_overhead() / k_lo)
                    + unexplained,
                    "shared": base + total * (lo_shared + call_overhead() / k_lo),
                    "upper": base + total * (hi + call_overhead() / k_hi)}
            print(f"   the dedicated table: {rows['upper']:,.0f} PGU at the upper bound, {rows['lower']:,.0f} at the "
                  f"lower: {ratio(rec['gas'], rows['upper']):.2f} to {ratio(rec['gas'], rows['lower']):.2f} times less "
                  f"prover gas than the recorded run; with 64 dots against one vector read once, "
                  f"{rows['shared']:,.0f}, {ratio(rec['gas'], rows['shared']):.2f} times; if a table paid as much gas "
                  f"as the method leaves unexplained in the variant, the lower bound would be "
                  f"{ratio(rec['gas'], rows['lower, with the variant' + chr(39) + 's unexplained gas']):.2f} times; "
                  f"the ceiling, sums that cost nothing and every row of memory kept: {rows['ceiling']:,.0f} PGU, "
                  f"{ratio(rec['gas'], rows['ceiling']):.2f} times")
            print(f"   in cycles, the ceiling: the pass and the sums are {100 * c_sums / rec['cycles']:.2f} % of the "
                  f"run, {ratio(rec['cycles'], rec['cycles'] - c_sums):.2f} times fewer cycles without them; their "
                  f"instructions cost {instr / c_sums:.3f} PGU a cycle, the run {rec['gas'] / rec['cycles']:.3f}")
            results[model, size] = (rec["gas"], rows)
            if size == "512x512" and model in shown:
                s_per, b, measured = shown[model]
                print(f"   proving time at the third machine of M12's {s_per * 1e9:.3f} s per 10^9 PGU (its full "
                      f"request {measured:,.3f} s, measured): {rows['lower'] * s_per:,.0f} to "
                      f"{rows['upper'] * s_per:,.0f} s, the ceiling {rows['ceiling'] * s_per:,.0f} s; multiples of "
                      f"serving cost with that machine's serving run, {sci(rows['lower'] * s_per / b)} to "
                      f"{sci(rows['upper'] * s_per / b)}, the ceiling {sci(rows['ceiling'] * s_per / b)}, against "
                      f"{sci(measured / b)} measured (projected; prover gas did not predict time across programs "
                      f"at M10, H16)")
    return results


if __name__ == "__main__":
    main(sys.argv[1:])
