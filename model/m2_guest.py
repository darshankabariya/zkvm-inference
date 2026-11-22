#!/usr/bin/env python3
"""Figures derived from a run of the plain guest (milestone M2): the integer GPT-2 of SPEC-0003
computed inside SP1's executor, every matrix product included (design 1).

Run: python3 -I model/m2_guest.py [file]            figures of a recorded run
     python3 -I model/m2_guest.py --estimate P R    the estimate for a request of P + R tokens,
                                                    as it was made before the run

Nothing measured is typed in here. The measured inputs are read from a file, by default the
recorded transcript research/runs/M2-exit-test.md; the file may also be the output of
scripts/m2-exit-test.sh alone, which calls this script on its own output. They are the lines that
crates/sp1 prints about one execution (RESULT, REGION, OPCODE, SYSCALL, "native: attention
weights") and the two memory lines of /usr/bin/time. "measured" marks a value copied from the
file; "derived" marks arithmetic done here; "projected" marks a rate of the run applied to a
request that was not run (grades: README.md).

Counts that follow from the dimensions of GPT-2 124M (multiply-adds per kind of matrix product,
nonlinear values) come from model/designs.py; the instruction counts of the int8 kernels from
model/model.py; the rates of the M0 run from model/m0_sp1.py. Each is imported, not copied.

This script reports the state at milestone M2. Where it sets the run beside the design 2 estimate
of model/designs.py, it uses the guesses that script held then (15 instructions per
multiply-accumulate of the check, 10^9 cycles for the hints, 5 to 40 per nonlinear value), which
model/designs.py keeps for this purpose. Milestone M3 replaced them by measured rates
(model/m3_checked.py). `recorded()` hands the figures of the recorded run to other scripts.

What it prints:
- the request: multiply-adds per kind of product and nonlinear values, from the dimensions;
- the estimate made before the run;
- cycles and prover gas of the run; cycles inside the matrix products, per kind and per
  multiply-add; the same for the whole run; the instruction mix;
- the comparison with the int8 kernels of docs/01-baseline.md, and what differs;
- where the other cycles go, and a first figure for open question Q1: the cycles outside
  products, hashing and loading over the number of nonlinear values;
- a projection of the request of 512 + 512 tokens, beside the estimate of model/designs.py;
- wall time, executor rate and memory.
"""

import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M2-exit-test.md")
GB = 1e9
TWO_HOURS_S = 2 * 3600
FULL = (512, 512)               # the request of the yardstick

# GPT-2 124M and SPEC-0003, section 3: what the operands of the products are.
D_HEAD = 64
VOCAB = 50257
A_D_BITS, A_F_BITS = 14, 12     # activations entering a matrix with 768 and with 3,072 inputs

# SP1's cost table for the one row of the guest's inner loop that model/model.py does not list: a
# 32-bit load. (columns, constraints) of "LoadWord" in rv64im_costs.json and rv64im_complexity.json
# under crates/core/executor/src/artifacts/ at commit d83ed91 (release 6.10.0).
SP1_LOAD_WORD = (44, 33)
SP1_GAS_DIVISOR = 191           # prover gas = (3 x cells + constraints) / 191 (model/model.py)

# The seven kinds of matrix product (SPEC-0003, section 7): region of the cycle tracker, name,
# and what one multiply-add multiplies.
PRODUCTS = [
    (1, "product-1-attn", "query-key-value matrix", "int8 weight x activation of up to 14 bits"),
    (2, "product-2-scores", "attention scores", "query x key, 12 bits each"),
    (3, "product-3-mix", "attention weights x values", "weight of up to 16 bits x value of 14 bits"),
    (4, "product-4-proj", "attention projection", "int8 weight x activation of up to 14 bits"),
    (5, "product-5-fc", "first MLP matrix", "int8 weight x activation of up to 14 bits"),
    (6, "product-6-mlp-proj", "second MLP matrix", "int8 weight x activation of up to 12 bits"),
    (7, "product-7-head", "output head", "int8 weight x activation of up to 14 bits"),
]
WEIGHT_PRODUCTS = (1, 4, 5, 6, 7)       # an int8 matrix times activations
# The stretches between two products, as the guest marks them, with what each holds
# (crates/model/src/forward.rs) and what its cost grows with: positions, attention pairs or logits.
OTHER = [
    ("other-embedding", "embedding, first LayerNorm, quantise", "positions"),
    ("other-after-1-attn", "requantise queries, keys and values; clamp", "positions"),
    ("other-after-2-scores", "requantise scores, exp table, normalise (softmax)", "pairs"),
    ("other-after-3-mix", "collect the heads; quantise the attention output", "positions"),
    ("other-after-4-proj", "requantise, residual add, LayerNorm, quantise", "positions"),
    ("other-after-5-fc", "requantise, GELU table, quantise", "positions"),
    ("other-after-6-mlp-proj", "requantise, residual add, next LayerNorm, quantise", "positions"),
    ("other-after-7-head", "requantise the logits", "logits"),
]
# Outside the forward pass.
HASH, LOAD, FORWARD, ARGMAX, DIGEST, COMMIT, EMPTY = (
    "hash-weights", "load-weights", "forward", "argmax", "logits-digest", "commit", "empty")

RE_RESULT = re.compile(r"^RESULT execute (.*)$")
RE_REGION = re.compile(r"^REGION (\S+) cycles=(\d+) calls=(\d+)$")
RE_OPCODE = re.compile(r"^OPCODE (\S+) (\d+)$")
RE_SYSCALL = re.compile(r"^SYSCALL (\S+) (\d+)$")
RE_ATTENTION = re.compile(r"^native: attention weights (\d+) zero (\d+)$")
RE_CHECKED = re.compile(r"^CHECKED (.*)$")       # mode checked (milestone M3): model/m3_checked.py reads it
RE_MEMORY = re.compile(r"^\s*(\d+)\s+(maximum resident set size|peak memory footprint)\s*$")
RE_REAL = re.compile(r"^\s*([0-9.]+) real\s")
RE_TIMED = re.compile(r"^\$ /usr/bin/time -l (.*)$")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def parse(path):
    """(executions, timed commands) of a file, each in order.

    One execution: the fields of its RESULT line, its regions, opcodes and syscalls, the attention
    line, and the memory and time lines that follow its RESULT line up to the next command.

    One timed command: a line `$ /usr/bin/time -l <command>` with the wall time and the maximum
    resident set size that /usr/bin/time printed for it. A timed command may contain another (the
    exit test inside the test suite); the inner one ends first, so the lines go to the innermost
    command that still lacks them."""
    runs, timed, open_timed = [], [], []
    pending = {"regions": {}, "opcodes": {}, "syscalls": {}}
    current = None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            if line.startswith("$ "):
                current = None
                m = RE_TIMED.match(line)
                if m:
                    open_timed.append({"command": m.group(1)})
                    timed.append(open_timed[-1])
                continue
            m = RE_REGION.match(line)
            if m:
                pending["regions"][m.group(1)] = (int(m.group(2)), int(m.group(3)))
                continue
            m = RE_OPCODE.match(line)
            if m:
                pending["opcodes"][m.group(1)] = int(m.group(2))
                continue
            m = RE_SYSCALL.match(line)
            if m:
                pending["syscalls"][m.group(1)] = int(m.group(2))
                continue
            m = RE_ATTENTION.match(line)
            if m:
                pending["attention"] = (int(m.group(1)), int(m.group(2)))
                continue
            m = RE_CHECKED.match(line)
            if m:
                pending["checked"] = {k: int(v) for k, v in (item.split("=", 1) for item in m.group(1).split())}
                continue
            m = RE_RESULT.match(line)
            if m:
                pending.update(dict(item.split("=", 1) for item in m.group(1).split()))
                runs.append(pending)
                current, pending = pending, {"regions": {}, "opcodes": {}, "syscalls": {}}
                continue
            m = RE_MEMORY.match(line)
            if m:
                if current is not None:
                    current.setdefault(m.group(2), int(m.group(1)))
                if m.group(2) == "maximum resident set size" and open_timed and "real" in open_timed[-1]:
                    open_timed.pop()["rss"] = int(m.group(1))
                continue
            m = RE_REAL.match(line)
            if m:
                if current is not None:
                    current.setdefault("real", float(m.group(1)))
                if open_timed and "real" not in open_timed[-1]:
                    open_timed[-1]["real"] = float(m.group(1))
    return runs, timed


def request(designs, prompt, reply):
    """The counts of a request, from model/designs.py."""
    g = designs.gpt2(prompt, reply)
    g["logits"] = reply * VOCAB
    return g


def print_request(g, prompt, reply):
    print(f"== the request of {prompt} + {reply} tokens: counts from the dimensions of GPT-2 124M "
          f"(derived, model/designs.py)")
    print(f"   positions through the twelve blocks: {g['positions']}; positions with the output head: {reply}; "
          f"attention pairs per head and block: {g['pairs']:,d}")
    for num, _, name, what in PRODUCTS:
        print(f"   product {num}, {name:<27} {g['macs_by_product'][num]:>15,d} multiply-adds   ({what})")
    print(f"   all seven: {g['macs']:,d} multiply-adds = {g['macs']:.3e}")
    per_position = g["values_per_position"] * g["positions"]
    per_pair = g["values_per_pair"] * g["pairs"]
    print(f"   nonlinear values, as model/designs.py counts them: {g['values']:,d} = {per_position:,d} per position "
          f"({g['values_per_position']:,d} each: LayerNorm at three values an entry, requantised product "
          f"outputs, GELU, residual additions, quantised product inputs) + {per_pair:,d} per attention pair "
          f"(two each: exponential and normalisation) + {g['logits']:,d} logits")
    print("   not in that count: the embedding, the final LayerNorm and the arg-max comparisons")


def estimate_numbers(prompt, reply):
    """The estimate for a request: products at the instruction count of the plain loop, the weights
    hash at the M0 rate, the nonlinear values at the lowest and highest guess of model/designs.py."""
    designs, model, m0 = load("designs"), load("model"), load("m0_sp1")
    g = request(designs, prompt, reply)
    plain = model.KERNELS[model.PLAIN][0]
    rates = m0.recorded_rates()
    file_bytes = sum(load("m1_products").weights_file_bytes())
    products = plain * g["macs"]
    hashing = file_bytes * rates["hash_cycles_per_byte"]
    guesses = (designs.INSTR_PER_VALUE[0], designs.INSTR_PER_VALUE[-1])
    low_values, high_values = (v * g["values"] for v in guesses)
    low, high = products + hashing + low_values, products + hashing + high_values
    slow, fast = rates["executor_rate_low"], rates["executor_rate_high"]
    return {"g": g, "plain": plain, "file_bytes": file_bytes, "products": products, "hashing": hashing,
            "guesses": guesses, "values": (low_values, high_values), "cycles": (low, high),
            "rates": (slow, fast), "hash_rate": rates["hash_cycles_per_byte"],
            "minutes": (low / fast / 60, high / slow / 60)}


def estimate(prompt, reply):
    """What could be said before the run: the dimensions, the inner loop read in the guest's
    disassembly, the guesses of model/designs.py and the rates of the M0 run."""
    e = estimate_numbers(prompt, reply)
    g, plain = e["g"], e["plain"]
    print_request(g, prompt, reply)
    (low, high), (slow, fast) = e["cycles"], e["rates"]
    print(f"== estimate for the run of {prompt} + {reply} tokens, made before it (estimate)")
    print(f"   products: {g['macs']:.3e} multiply-adds x {plain:.0f} instructions = {e['products']:.2e} cycles. The 7 is the "
          f"inner loop of the linear products as read in the disassembly of the guest: lb, lw, mul, add, addi, "
          f"addi, bne; the same count as the plain int8 loop of model/kernels")
    print(f"   hashing the weights file: {e['file_bytes']:,d} bytes x {e['hash_rate']:.3f} cycles per byte "
          f"(M0 run) = {e['hashing']:.2e} cycles")
    print(f"   nonlinear values: {g['values']:.3e} x {e['guesses'][0]} to {e['guesses'][1]} "
          f"instructions (the guesses of model/designs.py) = {e['values'][0]:.1e} to {e['values'][1]:.1e} cycles")
    print(f"   together: {low:.2e} to {high:.2e} cycles")
    print(f"   executor time at the rates of the M0 run, {slow:.1e} to {fast:.1e} cycles per second with gas "
          f"estimation: {e['minutes'][0]:.1f} to {e['minutes'][1]:.1f} minutes; the two-hour limit of "
          f"plan/BUILD-PLAN.md is {TWO_HOURS_S * slow:.1e} cycles at the slower rate")
    full = request(load("designs"), *FULL)
    print(f"   the request of {FULL[0]} + {FULL[1]} tokens at the same {plain:.0f} instructions: "
          f"{plain * full['macs']:.2e} cycles for the products alone, {plain * full['macs'] / slow / 3600:.1f} hours "
          f"at the slower rate: over the limit, not to be run")


def report(path):
    every, timed = parse(path)
    runs = [r for r in every if r.get("gas") != "off"]
    if not runs:
        sys.exit(f"{path}: no RESULT line of an execution with gas estimation on")
    run = runs[0]                   # the first execution with gas estimation is the one analysed
    prompt, reply = int(run["prompt"]), int(run["reply"])
    regions, opcodes = run["regions"], run["opcodes"]
    cycles, gas = int(run["cycles"]), int(run["gas"])
    designs, model, m0 = load("designs"), load("model"), load("m0_sp1")
    g = request(designs, prompt, reply)
    print_request(g, prompt, reply)
    if sum(opcodes.values()) != cycles:
        sys.exit("the opcode lines do not add up to the cycle count")
    missing = [name for _, name, _, _ in PRODUCTS if name not in regions]
    if missing:
        sys.exit(f"{path}: no REGION line for {missing} (the host needs the feature profiling of sp1-sdk)")

    print(f"== the run (measured): {cycles:,d} cycles, {gas:,d} PGU; prompt {prompt}, reply {reply}, weights file "
          f"{int(run['weights_bytes']):,d} bytes, {run['checks_passed']} checks against the native forward pass passed")
    print(f"   PGU per cycle of the whole run: {gas / cycles:.3f} (derived)")
    m0_rates = m0.recorded_rates()
    hash_gas = int(run["weights_bytes"]) * m0_rates["hash_gas_per_byte"]
    hash_cycles = regions[HASH][0]
    print(f"   hashing the weights file is {hash_cycles:,d} of those cycles (measured) and, at the "
          f"{m0_rates['hash_gas_per_byte']:.3f} PGU per byte of the M0 run, {hash_gas:.3e} PGU (projected): "
          f"{100.0 * hash_cycles / cycles:.1f} % of the cycles and {100.0 * hash_gas / gas:.1f} % of the PGU. "
          f"Without it: {(gas - hash_gas) / (cycles - hash_cycles):.3f} PGU per cycle (derived)")
    e = estimate_numbers(prompt, reply)
    inside = "inside" if e["cycles"][0] <= cycles <= e["cycles"][1] else "outside"
    print(f"   the estimate made before the run was {e['cycles'][0]:.2e} to {e['cycles'][1]:.2e} cycles and "
          f"{e['minutes'][0]:.1f} to {e['minutes'][1]:.1f} minutes (estimate); the run is {inside} the range of "
          f"cycles and its execute call took {float(run['wall_s']) / 60:.1f} minutes")

    # ---- the matrix products ----
    empty_cycles, _ = regions[EMPTY]
    print("== cycles inside the matrix products (measured: SP1's cycle tracker) and per multiply-add (derived)")
    print(f"   {'#':>1}  {'product':<27} {'calls':>5} {'cycles':>15} {'multiply-adds':>15} {'cycles per multiply-add':>24}")
    in_products, product_calls, weight_cycles, weight_macs = 0, 0, 0, 0
    per_mac = {}
    for num, name, label, _ in PRODUCTS:
        c, calls = regions[name]
        macs = g["macs_by_product"][num]
        per_mac[num] = c / macs
        in_products += c
        product_calls += calls
        if num in WEIGHT_PRODUCTS:
            weight_cycles += c
            weight_macs += macs
        print(f"   {num}  {label:<27} {calls:>5} {c:>15,d} {macs:>15,d} {c / macs:>24.3f}")
    print(f"   products with an int8 matrix (1, 4, 5, 6, 7) together: {weight_cycles:,d} cycles over {weight_macs:,d} "
          f"multiply-adds = {weight_cycles / weight_macs:.3f} cycles per multiply-add")
    attention_cycles = regions["product-2-scores"][0] + regions["product-3-mix"][0]
    print(f"   the two attention products (2, 3) together: {attention_cycles:,d} cycles, "
          f"{100.0 * attention_cycles / cycles:.2f} % of the run")
    print(f"   all seven: {in_products:,d} cycles over {g['macs']:,d} multiply-adds = {in_products / g['macs']:.3f} "
          f"cycles per multiply-add; {100.0 * in_products / cycles:.2f} % of the run")
    print(f"   the whole run: {cycles:,d} cycles over {g['macs']:,d} multiply-adds = {cycles / g['macs']:.3f} "
          f"cycles per multiply-add")
    print(f"   each region includes the instructions between its two markers that are not the product: an empty "
          f"region has {empty_cycles} cycles (measured), so the {product_calls} product calls hold about "
          f"{product_calls * empty_cycles:,d} such cycles, {100.0 * product_calls * empty_cycles / in_products:.5f} % "
          f"of the product cycles (derived)")
    if "attention" in run:
        weights, zeros = run["attention"]
        nominal = g["macs_by_product"][3]
        if weights * D_HEAD != nominal:
            sys.exit("the attention weights of the run are not the pairs of the request")
        executed = (weights - zeros) * D_HEAD
        c, _ = regions["product-3-mix"]
        print(f"   product 3 skips a weight that is zero: {zeros:,d} of {weights:,d} attention weights were zero "
              f"(measured, native run), so it executed {executed:,d} of its {nominal:,d} multiply-adds = "
              f"{100.0 * executed / nominal:.2f} %; per executed multiply-add {c / executed:.3f} cycles (derived)")

    # ---- instruction mix ----
    print("== instructions of the whole run by opcode (measured), per multiply-add of the request (derived)")
    shown = [(op, n) for op, n in sorted(opcodes.items(), key=lambda kv: -kv[1]) if n / g["macs"] >= 0.005]
    print("   " + ", ".join(f"{op} {n / g['macs']:.3f}" for op, n in shown))
    rest = cycles - sum(n for _, n in shown)
    print(f"   {len(shown)} opcodes shown; the others together {rest / g['macs']:.3f}; all {cycles / g['macs']:.3f}")
    loads = opcodes.get("LB", 0) + opcodes.get("LW", 0)
    print(f"   MUL {opcodes.get('MUL', 0):,d} = {opcodes.get('MUL', 0) / g['macs']:.4f} per multiply-add; "
          f"LB {opcodes.get('LB', 0):,d} = {opcodes.get('LB', 0) / weight_macs:.4f} per multiply-add of the "
          f"products with an int8 matrix; LB + LW {loads / g['macs']:.3f} per multiply-add")

    # ---- comparison with docs/01 ----
    plain, unrolled, packed = (model.KERNELS[k][0] for k in (model.PLAIN, model.UNROLLED, model.PACKED))
    print("== against the kernels of docs/01-baseline.md, section 2.2 (static counts of model/kernels: int8 weights "
          "x int8 activations, inner loop only)")
    print(f"   docs/01: plain loop as compiled {plain:.3f}, hand-unrolled by 8 {unrolled:.3f}, packed three per "
          f"64-bit word {packed:.3f} instructions per multiply-add")
    measured = weight_cycles / weight_macs
    print(f"   this run, products with an int8 matrix: {measured:.3f} cycles per multiply-add (derived from the "
          f"measured cycles), {measured - plain:+.3f} against the plain loop, {measured / unrolled:.2f} times the "
          f"unrolled one")
    print("   what differs: (1) operands. docs/01 multiplies two int8 values read with two lb; here the weight is "
          f"an int8 read with lb and the activation has up to {A_D_BITS} bits ({A_F_BITS} for product 6) and is "
          "held in a 32-bit word read with lw. (2) what is counted. docs/01 counts the inner loop of a kernel "
          "compiled on its own; this is every executed instruction of the product calls in the guest, with the "
          "work per row and per call. (3) the compiler. docs/01 is rustc 1.99.0 for riscv64imac-unknown-none-elf; "
          "the guest is built by the Succinct toolchain for riscv64im-succinct-zkvm-elf. The loop was not "
          "unrolled by hand in the guest, so the 4.875 has no measured counterpart here")
    a_max, w_off = (1 << A_D_BITS) - 1, 255
    offset_product = w_off * 2 * a_max
    field_bits = load_kernel_field_bits()
    print(f"   the packed kernel does not carry over as written: it keeps sums of offset products in a "
          f"{field_bits}-bit field (below {1 << field_bits:,d}), and one offset product of an int8 weight and a "
          f"{A_D_BITS}-bit activation can reach {w_off} x {2 * a_max:,d} = {offset_product:,d} (derived); a packed "
          f"layout for these operands was not looked for")

    # ---- the inner loop in SP1's cost table ----
    cols, cons = dict(model.SP1_COLS), dict(model.SP1_CONSTRAINTS)
    cols["LoadWord"], cons["LoadWord"] = SP1_LOAD_WORD
    loops = (("the guest's loop: lb, lw, mul, add, addi, addi, bne",
              {"LoadByte": 1, "LoadWord": 1, "Mul": 1, "Add": 1, "Addi": 2, "Branch": 1}),
             ("the plain int8 loop of docs/01: lb, lb, mul, addw, addi, addi, bne", model.SP1_ROWS[model.PLAIN]))
    print("== the inner loop in SP1's own cost table (derived: main-trace columns and constraints per row, "
          f"prover gas = (3 x cells + constraints) / {SP1_GAS_DIVISOR}; the table at commit d83ed91)")
    for label, rows in loops:
        n = sum(rows.values())
        cells = sum(cols[k] * v for k, v in rows.items())
        constraints = sum(cons[k] * v for k, v in rows.items())
        pgu = (3 * cells + constraints) / SP1_GAS_DIVISOR
        print(f"   {label}: {cells:.0f} cells and {constraints:.0f} constraints per multiply-add = {pgu:.3f} PGU, "
              f"{pgu / n:.3f} per instruction")
    print(f"   a 32-bit load is {SP1_LOAD_WORD[0]} columns and a byte load {cols['LoadByte']}, so the wider "
          f"activations do not make the row wider. The run without the weights hash reported "
          f"{(gas - hash_gas) / (cycles - hash_cycles):.3f} PGU per cycle (above); the table has no memory rows "
          f"for words first touched in a chunk and no rows for the code outside the loop")

    # ---- the other cycles ----
    hash_c, load_c = regions[HASH][0], regions[LOAD][0]
    digest_c, argmax_c, commit_c = regions[DIGEST][0], regions[ARGMAX][0], regions[COMMIT][0]
    forward_c = regions[FORWARD][0]
    other_regions = sum(regions[name][0] for name, _, _ in OTHER if name in regions)
    between = forward_c - in_products - other_regions
    startup = cycles - forward_c - hash_c - load_c - digest_c - argmax_c - commit_c
    weights_bytes = int(run["weights_bytes"])
    print("== where the cycles of the run go (regions measured; shares and differences derived)")

    def line(label, c, note=""):
        print(f"   {label:<58} {c:>15,d}  {100.0 * c / cycles:7.3f} %{note}")

    line("the seven matrix products", in_products)
    rates = m0.recorded_rates()
    line("SHA-256 of the weights file", hash_c,
         f"   {hash_c / weights_bytes:.3f} cycles per byte; the M0 rate, {rates['hash_cycles_per_byte']:.3f}, "
         f"projected {weights_bytes * rates['hash_cycles_per_byte']:.3e}")
    line("loading the weights file: validity rules, int32 arrays", load_c)
    line("forward pass outside the products", other_regions + between)
    for name, what, _ in OTHER:
        if name in regions:
            c, calls = regions[name]
            print(f"      {what:<55} {c:>15,d}  {100.0 * c / cycles:7.3f} %   (entered {calls} times)")
    print(f"      {'between the markers of neighbouring regions':<55} {between:>15,d}  "
          f"{100.0 * between / cycles:7.3f} %")
    line("arg-max at the reply positions", argmax_c)
    line("test aid: SHA-256 of the logits", digest_c, f"   {digest_c / (4 * g['logits']):.3f} cycles per byte")
    line("committing the public values", commit_c)
    line("everything else: start-up, reading the input, exit", startup)
    sha = run["syscalls"].get("SHA_COMPRESS")
    if sha is not None:
        blocks = lambda n: (n + 9 + 63) // 64
        expected = blocks(weights_bytes) + blocks(4 * g["logits"])
        print(f"   SHA-256 compressions: {sha:,d} (measured); the padded weights file and the padded logits are "
              f"{expected:,d} blocks, which leaves {sha - expected} for the hash of the public values that every "
              f"SP1 program makes at exit (derived)")

    # ---- Q1 ----
    outside = cycles - in_products - hash_c - load_c - digest_c
    print("== a first figure for open question Q1: cycles outside products, hashing and loading, per nonlinear value")
    print(f"   {cycles:,d} - {in_products:,d} (products) - {hash_c:,d} (weights hash) - {digest_c:,d} (hash of the "
          f"logits, a test aid) - {load_c:,d} (loading) = {outside:,d} cycles")
    print(f"   over {g['values']:,d} nonlinear values (the count of model/designs.py, defined above) = "
          f"{outside / g['values']:.2f} cycles per nonlinear value (derived)")
    print(f"   model/designs.py assumed {', '.join(str(v) for v in designs.INSTR_PER_VALUE)} instructions per "
          f"nonlinear value at milestone M2, which left it unchanged: this figure is from a request with {g['pairs']:,d} attention pairs "
          f"per head, where the values per pair are {100.0 * g['values_per_pair'] * g['pairs'] / g['values']:.1f} % "
          f"of the count; at {FULL[0]} + {FULL[1]} tokens they are "
          f"{100.0 * request(designs, *FULL)['values_per_pair'] * request(designs, *FULL)['pairs'] / request(designs, *FULL)['values']:.1f} %. "
          f"Milestone M3 measured it for the checked guest (model/m3_checked.py)")
    drivers = {"positions": g["values_per_position"] * g["positions"],
               "pairs": g["values_per_pair"] * g["pairs"], "logits": g["logits"]}
    for driver, label in (("positions", "per position"), ("pairs", "per attention pair"), ("logits", "per logit")):
        c = sum(regions[name][0] for name, _, d in OTHER if d == driver and name in regions)
        extra = argmax_c if driver == "logits" else 0
        note = " (with the arg-max)" if extra else ""
        print(f"   stretches whose cost grows {label}: {c + extra:,d} cycles{note} over {drivers[driver]:,d} values "
              f"counted {label} = {(c + extra) / drivers[driver]:.2f} cycles per value (derived)")

    # ---- projection ----
    full = request(designs, *FULL)
    scale = {"positions": full["positions"] / g["positions"], "pairs": full["pairs"] / g["pairs"],
             "logits": full["logits"] / g["logits"]}
    p_products = sum(per_mac[num] * full["macs_by_product"][num] for num, _, _, _ in PRODUCTS)
    p_other = sum(regions[name][0] * scale[d] for name, _, d in OTHER if name in regions)
    p_other += between * scale["positions"]
    p_argmax, p_digest = argmax_c * scale["logits"], digest_c * scale["logits"]
    p_total = p_products + p_other + p_argmax + hash_c + load_c + commit_c + startup
    estimate_d1 = model.KERNELS[model.UNROLLED][0] * full["macs"]
    print(f"== the request of {FULL[0]} + {FULL[1]} tokens in the plain guest (projected from this run; not run)")
    print(f"   products: each kind at its measured cycles per multiply-add x its multiply-adds at "
          f"{FULL[0]} + {FULL[1]} ({full['macs']:.3e} in all) = {p_products:.3e} cycles")
    print(f"   forward pass outside the products: stretches that grow with the positions x "
          f"{scale['positions']:.0f}, the softmax stretch x {scale['pairs']:.1f} (attention pairs), the logits x "
          f"{scale['logits']:.0f} = {p_other:.3e} cycles; arg-max {p_argmax:.3e}")
    print(f"   weights hash {hash_c:.3e} and loading {load_c:.3e}, as measured: the same file")
    print(f"   total: {p_total:.3e} cycles (projected), without the test aid; hashing the logits would add "
          f"{p_digest:.2e}")
    print(f"   model/designs.py estimates {estimate_d1:.2e} cycles for design 1 on this request: "
          f"{model.KERNELS[model.UNROLLED][0]:.3f} instructions per multiply-add (the unrolled int8 kernel) and "
          f"nothing else. The projection is {p_total / estimate_d1:.2f} times that estimate; "
          f"{p_products / p_total:.1%} of it is the products")
    print("   assumptions: the cycles per multiply-add of a kind do not depend on the length of the request; "
          "the share of attention weights that are zero stays what it was here; the softmax stretch grows with "
          "the attention pairs alone")
    p_outside = p_other + p_argmax
    fixed = sum(designs.guesses_gpt2(*FULL).values())
    cases = [fixed + v * full["values"] for v in designs.INSTR_PER_VALUE[1:]]
    print(f"   for design 2, where the products are checked and this part stays as it is: the forward pass "
          f"outside the products and the arg-max project to {p_outside:.2e} cycles, {p_outside / full['values']:.1f} "
          f"per nonlinear value of that request ({full['values']:,d}). In the design 2 estimate that "
          f"model/designs.py held at milestone M2 that would give {fixed + p_outside:.2e} cycles, between its {cases[0]:.2e} at "
          f"{designs.INSTR_PER_VALUE[1]} and {cases[1]:.2e} at {designs.INSTR_PER_VALUE[2]} instructions per value "
          f"(projected at milestone M2; milestone M3 measured the checked guest: model/m3_checked.py)")
    sp1_rate = designs.RATES["SP1, 7.83 M/s (asserted, self-reported)"]
    usd = designs.RTX5090_USD_PER_HOUR
    print(f"   at SP1's published 7.83 M cycles per second per GPU (asserted; Ethereum blocks, not this "
          f"workload): {p_total / sp1_rate / 3600:.1f} GPU-hours, ${p_total / sp1_rate / 3600 * usd:.2f} at "
          f"${usd} per RTX 5090-hour (projected), beside {estimate_d1 / sp1_rate / 3600:.1f} GPU-hours and "
          f"${estimate_d1 / sp1_rate / 3600 * usd:.2f} for the estimate")

    # ---- wall time and memory ----
    wall = float(run["wall_s"])
    print("== wall time, executor rate and memory (measured, one run; rates and GB derived; 1 GB = 10^9 bytes)")
    print(f"   the execute call: {wall:.1f} s for {cycles:,d} cycles = {cycles / wall:.3e} cycles per second with gas "
          f"estimation; the M0 runs had {rates['executor_rate_low']:.2e} to {rates['executor_rate_high']:.2e}")
    hours = p_total / (cycles / wall) / 3600
    print(f"   the projected {p_total:.2e} cycles at this rate: {hours:.1f} hours in the executor (projected); "
          f"the limit for a local run is two hours, so the request of {FULL[0]} + {FULL[1]} tokens was not run")
    for key, label in (("maximum resident set size", "largest resident set"),
                       ("peak memory footprint", "peak memory footprint")):
        if key in run:
            print(f"   {label} of the command: {run[key]:,d} bytes = {run[key] / GB:.2f} GB")
    if "real" in run:
        print(f"   wall time of the whole command, with the native reference and reading the files: {run['real']:.2f} s")
    if len(every) > 1:
        print(f"== every execution in the file, in order (measured; rates and GB derived): {len(every)}")
        counts = {}
        for r in every:
            key = (int(r["prompt"]), int(r["reply"]))
            on = r.get("gas") != "off"
            text = f"   {key[0]:>2} + {key[1]:<2} tokens, gas estimation {'on ' if on else 'off'}: "
            w = float(r["wall_s"])
            if on:
                c, g_ = int(r["cycles"]), int(r["gas"])
                counts.setdefault(key, set()).add((c, g_))
                text += f"{c:>14,d} cycles, {g_:>14,d} PGU, {w:7.1f} s, {c / w:.2e} cycles/s"
            else:
                text += f"{'no cycle count':>14}, {w:35.1f} s"
                if key in counts and len(counts[key]) == 1:
                    c = next(iter(counts[key]))[0]
                    text += f", {c / w:.2e} cycles/s taking the cycle count of the run with gas estimation"
            for label_key, label in (("maximum resident set size", "resident"), ("peak memory footprint", "footprint")):
                if label_key in r:
                    text += f", {r[label_key] / GB:.2f} GB {label}"
            print(text)
        for key, seen in sorted(counts.items()):
            n = sum(1 for r in runs if (int(r["prompt"]), int(r["reply"])) == key)
            if n > 1:
                print(f"   the {n} executions of {key[0]} + {key[1]} tokens with gas estimation: cycles and PGU "
                      f"{'the same in each' if len(seen) == 1 else 'DIFFER'}")
        feet = [r["peak memory footprint"] for r in runs if "peak memory footprint" in r]
        if feet:
            print(f"   peak memory footprint over the {len(feet)} executions with gas estimation that have one: "
                  f"{min(feet) / GB:.2f} to {max(feet) / GB:.2f} GB, for runs of "
                  f"{min(int(r['cycles']) for r in runs):.1e} to {max(int(r['cycles']) for r in runs):.1e} cycles")


    if timed:
        print("== wall time and largest resident set of every command shown under /usr/bin/time -l "
              "(measured; GB = 10^9 bytes, derived)")
        for t in timed:
            if "real" not in t or "rss" not in t:
                sys.exit(f"{path}: no time or memory line after: {t['command']}")
            command = t["command"] if len(t["command"]) <= 70 else t["command"][:67] + "..."
            print(f"  {t['real']:8.2f} s  {t['rss']:>13,d} bytes = {t['rss'] / GB:5.2f} GB  {command}")
    return {"prompt": prompt, "reply": reply, "cycles": cycles, "gas": gas, "regions": regions,
            "outside_per_value": outside / g["values"], "full_request_projected": p_total,
            "executor_rate": cycles / wall}


def recorded(path=DEFAULT_TRANSCRIPT):
    """The figures of the recorded run of the plain guest, for other scripts: cycles and prover gas
    of the request (measured), its regions, the cycles outside the products per nonlinear value
    (derived), the projection of the request of 512 + 512 tokens and the executor's rate."""
    import contextlib
    import io
    with contextlib.redirect_stdout(io.StringIO()):
        return report(path)


def load_kernel_field_bits():
    """The width of a field of the packed kernel: PACK_SHIFT in model/kernels/src/lib.rs."""
    with open(os.path.join(HERE, "kernels", "src", "lib.rs"), encoding="utf-8") as f:
        m = re.search(r"pub const PACK_SHIFT: u32 = (\d+);", f.read())
    if not m:
        sys.exit("model/kernels/src/lib.rs no longer defines PACK_SHIFT")
    return int(m.group(1))


def main():
    args = sys.argv[1:]
    if args and args[0] == "--estimate":
        if len(args) != 3:
            sys.exit("usage: m2_guest.py --estimate PROMPT REPLY")
        estimate(int(args[1]), int(args[2]))
        return
    report(args[0] if args else DEFAULT_TRANSCRIPT)


if __name__ == "__main__":
    main()
