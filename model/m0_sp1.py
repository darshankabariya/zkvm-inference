#!/usr/bin/env python3
"""Figures derived from the milestone M0 run of SP1's local executor.

Run: python3 -I model/m0_sp1.py [transcript]

The measured inputs (cycle counts, prover gas, wall times) are not typed in here. They are read
from the `RESULT` lines of a transcript of scripts/m0-exit-test.sh, by default the recorded one,
research/runs/M0-exit-test.md. Everything this script prints is therefore either a measured value
copied from that run or arithmetic on it, and is labelled as such.

Grades (README.md): "measured" lines repeat the run; "derived" lines are arithmetic on measured
values and on constants read from SP1's source; "projected" lines scale a measured rate to a
workload that has not been run. None of this is a benchmark of SP1: nothing was proved, and the
executor ran on a laptop.

Constants below were read in the SP1 repository at tag v6.10.0, commit d83ed91 (see
research/evidence/sp1-findings.md, section H).
"""

import importlib.util
import math
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_TRANSCRIPT = os.path.join(HERE, "..", "research", "runs", "M0-exit-test.md")

# crates/core/executor/src/artifacts/rv64im_costs.json (columns per row) and
# rv64im_complexity.json (constraints per row), SP1 v6.10.0.
COLS = {"MemoryGlobalInit": 30, "MemoryGlobalFinalize": 30, "Global": 241, "MemoryLocal": 20}
CONSTRAINTS = {"MemoryGlobalInit": 31, "MemoryGlobalFinalize": 31, "Global": 216, "MemoryLocal": 4}
# Reported gas = (3 * trace_area + complexity) / 10, then * 10 / 191
# (crates/core/executor/src/vm/gas.rs and report.rs).
GAS_DIVISOR = 191
# ELEMENT_THRESHOLD, the trace area at which a shard is cut (crates/core/executor/src/opts.rs).
SHARD_CELLS = (1 << 28) + (1 << 27)
WORD_BYTES = 8
SHA_BLOCK_BYTES = 64
TWO_HOURS_S = 2 * 3600

# Words first touched per multiply-accumulate in each spike loop: every operand is read once from
# a fresh input buffer (8 bytes per field element, 1 per int8, 4 per int32).
FRESH_WORDS = {
    "ff_each": 2.0, "ff_lazy": 2.0,
    "i8f_each": 1.0 + 1 / 8, "i8f_lazy": 1.0 + 1 / 8,
    "i32f_each": 1.0 + 4 / 8, "i32f_lazy": 1.0 + 4 / 8,
    "i8f2_lazy": 2.0 + 1 / 8,
}


def pgu(cells, constraints):
    """SP1's gas formula applied to a trace area and a constraint count."""
    return (3 * cells + constraints) / GAS_DIVISOR


def parse(path):
    """RESULT lines of a transcript -> (io runs, field loops). First occurrence of a key wins."""
    io, field = {}, {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            m = re.search(r"RESULT (io|field) (.*)", line)
            if not m:
                continue
            kv = dict(item.split("=", 1) for item in m.group(2).split())
            if m.group(1) == "io":
                key = (kv["mode"], int(kv["bytes"]), kv.get("gas") != "off")
                io.setdefault(key, kv)
            else:
                field.setdefault(kv["loop"], kv)
    return io, field


def load_designs():
    spec = importlib.util.spec_from_file_location("designs", os.path.join(HERE, "designs.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_TRANSCRIPT
    io, field = parse(path)
    size = 100_000_000
    need = [(m, size, True) for m in ("read", "sum", "hash", "both")] + [("none", 0, True)]
    missing = [k for k in need if k not in io]
    if missing or not field:
        sys.exit(f"transcript {path} lacks RESULT lines for {missing or 'the field loops'}")

    def run(mode, gas=True, nbytes=size):
        return io[(mode, nbytes, gas)]

    base = run("none", nbytes=0)
    base_cycles, base_gas = int(base["cycles"]), int(base["gas"])
    words = math.ceil(size / WORD_BYTES)
    blocks = math.ceil((size + 9) / SHA_BLOCK_BYTES)

    print(f"== 100 MB input ({size:,d} bytes = {words:,d} words), SP1 6.10.0 executor")
    print(f"  start-up only (measured): {base_cycles:,d} cycles, {base_gas:,d} PGU")
    per_byte = {}
    for mode, label in (("read", "read only"), ("sum", "read and sum"), ("hash", "read and SHA-256"),
                        ("both", "read, sum and SHA-256")):
        r = run(mode)
        cycles, gas = int(r["cycles"]), int(r["gas"])
        per_byte[mode] = ((cycles - base_cycles) / size, (gas - base_gas) / size)
        print(f"  {label}: {cycles:,d} cycles, {gas:,d} PGU, {float(r['wall_s']):.2f} s, "
              f"peak resident memory {int(r['peak_rss_mb']):,d} MB (measured)")
        if mode == "read":
            print(f"      reading costs {cycles - base_cycles} cycles and {gas - base_gas} PGU at any size: "
                  f"one HINT_LEN and one HINT_READ syscall (derived: difference from start-up)")
        else:
            print(f"      above start-up: {per_byte[mode][0]:.3f} cycles and {per_byte[mode][1]:.3f} PGU per byte "
                  f"({per_byte[mode][1] / per_byte[mode][0]:.2f} PGU per cycle) (derived)")
    hash_cycles = int(run("hash")["cycles"]) - int(run("read")["cycles"])
    hash_gas = int(run("hash")["gas"]) - int(run("read")["gas"])
    print(f"  SHA-256: {blocks:,d} blocks; {hash_cycles / blocks:.1f} cycles and {hash_gas / blocks:.1f} PGU "
          f"per 64-byte block (derived)")

    print("== memory rows that the reported gas leaves out (derived)")
    row_cells = COLS["MemoryGlobalInit"] + COLS["Global"]            # the same for finalize
    row_cons = CONSTRAINTS["MemoryGlobalInit"] + CONSTRAINTS["Global"]
    cells = 2 * words * row_cells
    cons = 2 * words * row_cons
    left_out = pgu(cells, cons)
    print(f"  per input word: 1 initialise row and 1 finalise row of {COLS['MemoryGlobalInit']} columns, "
          f"each with 1 Global row of {COLS['Global']} columns = {2 * row_cells} cells, "
          f"{2 * row_cons} constraints, {pgu(2 * row_cells, 2 * row_cons):.2f} PGU by SP1's formula")
    print(f"  100 MB: {2 * words:,d} memory rows and {2 * words:,d} Global rows = {cells:.3e} cells "
          f"= {cells / SHARD_CELLS:.1f} shards of {SHARD_CELLS:,d} cells = {left_out:.3e} PGU-equivalent")
    for mode in ("read", "sum", "hash", "both"):
        gas = int(run(mode)["gas"])
        print(f"      against the reported gas of '{mode}' ({gas:,d} PGU): {left_out / gas:.3g} times, "
              f"so the full figure would be {gas + left_out:.3e} PGU-equivalent")
    local_cells = COLS["MemoryLocal"] + 2 * COLS["Global"]
    local_cons = CONSTRAINTS["MemoryLocal"] + 2 * CONSTRAINTS["Global"]
    local_pgu = pgu(local_cells, local_cons)
    print(f"  already in the reported gas: {local_cells} cells = {local_pgu:.2f} PGU per word first touched "
          f"in a shard (1 MemoryLocal row and 2 Global rows)")

    print("== executor throughput on this machine (derived from the measured runs)")
    rates = {}
    for mode in ("sum", "hash", "both"):
        cycles = int(run(mode)["cycles"])
        on = cycles / float(run(mode)["wall_s"])
        off = cycles / float(run(mode, gas=False)["wall_s"])
        rates[mode] = (on, off)
        print(f"  {mode}: {on:.2e} cycles/s with gas estimation, {off:.2e} cycles/s without")
    slow = min(on for on, _ in rates.values())
    print(f"  slowest rate with gas estimation: {slow:.2e} cycles/s; a two-hour run at that rate is "
          f"{slow * TWO_HOURS_S:.1e} cycles")
    d = load_designs()
    g = d.gpt2()
    fixed = g["weight_pass"] + g["per_token"] + g["attention"] + g["hints"]
    for label, cycles in (("design 2, GPT-2, 10 instr/value (estimate)", fixed + 10 * g["values"]),
                          ("design 2, GPT-2, 40 instr/value (estimate)", fixed + 40 * g["values"]),
                          ("design 1, GPT-2, full request (estimate)", 4.875 * g["macs"])):
        print(f"      {label}: {cycles:.2e} cycles -> {cycles / slow / 60:.0f} minutes in the executor (projected)")

    print("== Q3: reading and hashing inputs, projected from the measured per-byte rates")
    hash_c, hash_g = per_byte["hash"]
    word_left_out = pgu(2 * row_cells, 2 * row_cons)
    n_gpt2 = 12 * 1024 * (2304 + 768 + 3072 + 768) + 512 * 50257 + 12 * 12 * (1024 * 1025 // 2) + 12 * 1024 * 12 * 64
    n_llama = 32 * 1024 * 43008 + 512 * 128256 + 32 * 32 * (1024 * 1025 // 2) + 32 * 1024 * 32 * 128
    binding = {}
    for name, nbytes, assumed in (("GPT-2 hints, int32", 4 * n_gpt2, d.HINT_CYCLES_GPT2),
                                  ("GPT-2 weights, int8", g["params"], None),
                                  ("Llama 3.1 8B hints, int32", 4 * n_llama, d.HINT_CYCLES_LLAMA)):
        cycles, gas = nbytes * hash_c, nbytes * hash_g
        extra = math.ceil(nbytes / WORD_BYTES) * word_left_out
        binding[name] = gas + extra
        note = f"; designs.py assumes {assumed:.1e} cycles" if assumed else ""
        print(f"  {name}: {nbytes / 1e9:.3f} GB -> {cycles:.2e} cycles, {gas:.2e} PGU to read and hash, "
              f"plus {extra:.2e} PGU-equivalent of initialise and finalise rows{note}")
    # ASSUMPTION: every cycle that is not hashing costs 1 PGU. The loops measured in this run cost
    # 0.9 to 1.1 PGU per cycle; the real mix of design 2 has not been measured.
    hints, weights = binding["GPT-2 hints, int32"], binding["GPT-2 weights, int8"]
    for ipv in (10, 40):
        other = g["weight_pass"] + g["per_token"] + g["attention"] + ipv * g["values"]
        total = other * 1.0 + hints + weights
        print(f"  GPT-2 design 2 at {ipv} instr/value, if every other cycle costs 1 PGU (assumption): "
              f"{total:.2e} PGU-equivalent, of which hints {hints / total:.0%} and weights {weights / total:.0%} "
              f"(projected); in the cycle estimate the hints are {d.HINT_CYCLES_GPT2 / (other + d.HINT_CYCLES_GPT2):.0%}")

    print("== Q2: one multiply-accumulate in the field 2^61 - 1, one million products")
    for name in ("ff_each", "ff_lazy", "i8f_each", "i8f_lazy", "i32f_each", "i32f_lazy", "i8f2_lazy"):
        f = field[name]
        gas_mac = float(f["gas_per_mac"])
        net = gas_mac - FRESH_WORDS[name] * local_pgu
        print(f"  {name}: {float(f['cycles_per_mac']):.2f} cycles (measured), {gas_mac:.2f} PGU (measured), "
              f"of which {FRESH_WORDS[name]:.3f} fresh words x {local_pgu:.2f} PGU are first-touch memory rows; "
              f"{net:.2f} PGU without them (derived)")
    two = float(field["i8f2_lazy"]["cycles_per_mac"])
    print(f"  designs.py assumes {d.INSTR_PER_FIELD_MAC} instructions per multiply-accumulate of the check; "
          f"the spike's two-challenge loop takes {two:.1f}")
    assumed = d.INSTR_PER_FIELD_MAC
    for ipv in (10, 40):
        products = g["weight_pass"] + g["per_token"] + g["attention"]
        now = products + g["hints"] + ipv * g["values"]
        then = products * two / assumed + g["hints"] + ipv * g["values"]
        print(f"      sensitivity, GPT-2 design 2 at {ipv} instr/value: {now:.2e} cycles at {assumed}, "
              f"{then:.2e} at {two:.0f} (projected; designs.py is unchanged)")


if __name__ == "__main__":
    main()
