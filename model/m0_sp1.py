#!/usr/bin/env python3
"""Figures derived from the milestone M0 run of SP1's local executor.

Run: python3 -I model/m0_sp1.py [transcript]

The measured inputs (cycle counts, prover gas, wall times, peak memory) are not typed in here.
They are read from a transcript of scripts/m0-exit-test.sh (at commit cc8f146), by default the recorded one,
research/runs/M0-exit-test.md, which also holds the output of scripts/m0-extra-runs.sh. Everything
this script prints is therefore either a value copied from that transcript or arithmetic on it,
and is labelled as such.

Grades (README.md):
- "measured" marks a value copied from the transcript: a figure that a command printed about its
  own run. That includes the three figures the `m0` command computes itself and prints in its
  RESULT lines: cycles_per_mac and gas_per_mac (the difference between its run over n products
  and its run over none, divided by n) and cycles_per_s (its cycle count over its own clock).
- "derived" marks arithmetic done here on measured values and on constants read from SP1's
  source: differences between two runs, per-byte and per-block rates, ranges, ratios.
- "projected" marks a derived rate scaled to a workload that has not been run.
None of this is a benchmark of SP1: nothing was proved, and the executor ran on a laptop.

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
GB = 1e9

# Words first touched per multiply-accumulate in each spike loop: every operand is read once from
# a fresh input buffer (8 bytes per field element, 1 per int8, 4 per int32).
FRESH_WORDS = {
    "ff_each": 2.0, "ff_lazy": 2.0,
    "i8f_each": 1.0 + 1 / 8, "i8f_lazy": 1.0 + 1 / 8,
    "i32f_each": 1.0 + 4 / 8, "i32f_lazy": 1.0 + 4 / 8,
    "i8f2_lazy": 2.0 + 1 / 8,
}
FIELD_LOOPS = ("ff_each", "ff_lazy", "i8f_each", "i8f_lazy", "i32f_each", "i32f_lazy", "i8f2_lazy")

RE_RESULT = re.compile(r"RESULT (io|field) (.*)")
# The two lines macOS's `/usr/bin/time -l` prints that the scripts keep, in bytes.
RE_MEMORY = re.compile(r"^\s*(\d+)\s+(maximum resident set size|peak memory footprint)\s*$")
RE_WORKERS = re.compile(r"SP1_WORKER_NUMBER_OF_GAS_EXECUTORS=(\d+)")
RE_MIX = re.compile(r"instructions per multiply-accumulate by opcode: (.*)")
# A transcript that shows the scripts being started, as research/runs/M0-exit-test.md does, says
# which script made each run.
RE_SCRIPT = re.compile(r"scripts/(?:test-all|m0-exit-test|m0-extra-runs)\.sh")
RESIDENT, FOOTPRINT = "maximum resident set size", "peak memory footprint"


def pgu(cells, constraints):
    """SP1's gas formula applied to a trace area and a constraint count."""
    return (3 * cells + constraints) / GAS_DIVISOR


def parse(path):
    """Transcript -> (io runs in the order they appear, field loops by name).

    An io run is the fields of its RESULT line, plus the memory lines printed after it and before
    the next command, plus `workers`: the number of gas workers its command line set, or None for
    SP1's default, plus `script`: the script of this repository whose start the transcript showed
    last, or None. A field loop is the fields of its RESULT line plus `mix`, the per-opcode line
    printed before it. The first occurrence of a field loop wins.
    """
    runs, field = [], {}
    command, current, mix, script = "", None, None, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("$ "):
                command, current = line, None
                started = RE_SCRIPT.search(line)
                if started:
                    script = started.group(0)
                continue
            m = RE_MEMORY.match(line)
            if m:
                if current is not None:
                    current.setdefault(m.group(2), int(m.group(1)))
                continue
            m = RE_MIX.search(line)
            if m:
                mix = {op: float(n) for op, n in (item.rsplit(" ", 1) for item in m.group(1).split(", "))}
                continue
            m = RE_RESULT.search(line)
            if not m:
                continue
            kv = dict(item.split("=", 1) for item in m.group(2).split())
            if m.group(1) == "io":
                workers = RE_WORKERS.search(command)
                kv["workers"] = int(workers.group(1)) if workers else None
                kv["script"] = script
                runs.append(kv)
                current = kv
            else:
                kv["mix"], mix = mix, None
                field.setdefault(kv["loop"], kv)
    return runs, field


def case(r):
    """What distinguishes one io run from another: mode, input bytes, gas estimation, gas workers."""
    return (r["mode"], int(r["bytes"]), r.get("gas") != "off", r["workers"])


def describe(key):
    mode, nbytes, gas, workers = key
    text = f"{mode}, {nbytes:,d} bytes, gas estimation {'on' if gas else 'off'}"
    if workers is not None:
        text += f", {workers} gas worker{'' if workers == 1 else 's'}"
    return text


def resident(r):
    """Peak resident set size in bytes: the line of /usr/bin/time if there is one, else the RESULT line."""
    return r.get(RESIDENT, int(r["peak_rss_mb"]) * 10**6)


def load_designs():
    spec = importlib.util.spec_from_file_location("designs", os.path.join(HERE, "designs.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def recorded_rates(path=DEFAULT_TRANSCRIPT):
    """Unrounded rates from a transcript, for the other scripts under model/ to import, so that none
    of them scales a figure this script printed rounded: the cycles and the PGU per byte of SHA-256
    in the guest (the 100 MB hash run minus the start-up run, as main() derives them), and the
    lowest and highest executor rate with gas estimation over the sum, hash and both runs (each
    run's own cycles_per_s). The first run of a case is the one used, as in main()."""
    runs, _ = parse(path)
    io = {}
    for r in runs:
        io.setdefault(case(r), r)
    size = 100_000_000
    base, hashed = io[("none", 0, True, None)], io[("hash", size, True, None)]
    on_rates = [float(io[(mode, size, True, None)]["cycles_per_s"]) for mode in ("sum", "hash", "both")]
    return {
        "hash_cycles_per_byte": (int(hashed["cycles"]) - int(base["cycles"])) / size,
        "hash_gas_per_byte": (int(hashed["gas"]) - int(base["gas"])) / size,
        "executor_rate_low": min(on_rates),
        "executor_rate_high": max(on_rates),
    }


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_TRANSCRIPT
    runs, field = parse(path)
    io = {}
    for r in runs:
        io.setdefault(case(r), r)       # the first run of a case is the one the figures below use
    size = 100_000_000
    need = [(m, size, True, None) for m in ("read", "sum", "hash", "both")] + [("none", 0, True, None)]
    missing = [k for k in need if k not in io]
    if missing or not field:
        sys.exit(f"transcript {path} lacks RESULT lines for {missing or 'the field loops'}")

    def run(mode, gas=True, nbytes=size):
        return io[(mode, nbytes, gas, None)]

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
    word_left_out = pgu(2 * row_cells, 2 * row_cons)
    print(f"  per input word: 1 initialise row and 1 finalise row of {COLS['MemoryGlobalInit']} columns, "
          f"each with 1 Global row of {COLS['Global']} columns = {2 * row_cells} cells, "
          f"{2 * row_cons} constraints, {word_left_out:.2f} PGU by SP1's formula "
          f"({word_left_out / WORD_BYTES:.3f} per byte)")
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

    print("== executor throughput on this machine, one run each")
    rates = {}
    for mode in ("sum", "hash", "both"):
        on = float(run(mode)["cycles_per_s"])
        off = int(run(mode)["cycles"]) / float(run(mode, gas=False)["wall_s"])
        rates[mode] = (on, off)
        print(f"  {mode}: {on:.2e} cycles/s with gas estimation (measured: the run's own cycles_per_s); "
              f"{off:.2e} without (derived: the same cycle count over the wall time of the run without)")
    on_rates = [on for on, _ in rates.values()]
    off_rates = [off for _, off in rates.values()]
    slow = min(on_rates)
    print(f"  range: {slow:.1e} to {max(on_rates):.1e} cycles/s with gas estimation (measured), "
          f"{min(off_rates):.1e} to {max(off_rates):.1e} without (derived)")
    print(f"  slowest rate with gas estimation: {slow:.2e} cycles/s; a two-hour run at that rate is "
          f"{slow * TWO_HOURS_S:.1e} cycles (derived)")
    # The design 2 estimate as it stood at this milestone: model/designs.py keeps the guesses it
    # held then (15 instructions per multiply-accumulate of the check, 10^9 cycles for the hints),
    # which milestone M3 replaced by measured rates.
    d = load_designs()
    g = d.gpt2()
    guess = d.guesses_gpt2()
    g["hints"] = guess["hints"]
    products = guess["weight_pass"] + guess["per_token"] + guess["attention"]
    fixed = products + g["hints"]
    for label, cycles in (("design 2, GPT-2, 10 instr/value (estimate)", fixed + 10 * g["values"]),
                          ("design 2, GPT-2, 40 instr/value (estimate)", fixed + 40 * g["values"]),
                          ("design 1, GPT-2, full request (estimate)", 4.875 * g["macs"])):
        print(f"      {label}: {cycles:.2e} cycles -> {cycles / slow / 60:.0f} minutes in the executor (projected)")

    # PGU per cycle of the loops in this run, the field loops without their first-touch memory rows.
    net = {name: float(field[name]["gas_per_mac"]) - FRESH_WORDS[name] * local_pgu for name in FIELD_LOOPS}
    ratio = {name: net[name] / float(field[name]["cycles_per_mac"]) for name in FIELD_LOOPS}
    sum_ratio = per_byte["sum"][1] / per_byte["sum"][0]

    print("== Q3: reading and hashing inputs, projected from the per-byte rates derived above")
    hash_c, hash_g = per_byte["hash"]
    n_gpt2, n_llama = g["hinted"], d.llama()["hinted"]      # one definition, in model/designs.py
    binding, hash_cycles_of = {}, {}
    for name, nbytes, assumed in (("GPT-2 hints, int32", 4 * n_gpt2, d.GUESS_HINT_CYCLES_GPT2),
                                  ("GPT-2 weights, int8", g["params"], None),
                                  ("Llama 3.1 8B hints, int32", 4 * n_llama, d.GUESS_HINT_CYCLES_LLAMA)):
        cycles, gas = nbytes * hash_c, nbytes * hash_g
        extra = math.ceil(nbytes / WORD_BYTES) * word_left_out
        binding[name], hash_cycles_of[name] = gas + extra, cycles
        note = f"; designs.py assumed {assumed:.1e} cycles at this milestone" if assumed else ""
        print(f"  {name}: {nbytes / 1e9:.3f} GB -> {cycles:.2e} cycles, {gas:.2e} PGU to read and hash, "
              f"plus {extra:.2e} PGU-equivalent of initialise and finalise rows{note}")
    hint_cycles = hash_cycles_of["GPT-2 hints, int32"]
    for ipv in (10, 40):
        other = products + ipv * g["values"]
        now, then = other + d.GUESS_HINT_CYCLES_GPT2, other + hint_cycles
        print(f"  GPT-2 design 2 at {ipv} instr/value, with the hints at {hint_cycles:.2e} cycles instead of the "
              f"{d.GUESS_HINT_CYCLES_GPT2:.1e} assumed: {now:.2e} -> {then:.2e} cycles, {then / now - 1:+.0%} "
              f"(projected; designs.py was unchanged at this milestone)")
    # ASSUMPTION: every cycle that is not hashing costs 1 PGU. The next line prints what the loops
    # of this run cost; the real mix of design 2 has not been measured.
    all_ratios = [sum_ratio] + list(ratio.values())
    print(f"  PGU per cycle of the loops in this run (derived): sum loop {sum_ratio:.2f}; field loops without "
          f"their first-touch memory rows {min(ratio.values()):.2f} to {max(ratio.values()):.2f}; "
          f"all together {min(all_ratios):.2f} to {max(all_ratios):.2f}")
    hints, weights = binding["GPT-2 hints, int32"], binding["GPT-2 weights, int8"]
    for ipv in (10, 40):
        other = products + ipv * g["values"]
        total = other * 1.0 + hints + weights
        print(f"  GPT-2 design 2 at {ipv} instr/value, if every other cycle costs 1 PGU (assumption): "
              f"{total:.2e} PGU-equivalent, of which hints {hints / total:.0%} and weights {weights / total:.0%} "
              f"(projected); in the cycle estimate the hints are {d.GUESS_HINT_CYCLES_GPT2 / (other + d.GUESS_HINT_CYCLES_GPT2):.0%}")

    print("== Q2: one multiply-accumulate in the field 2^61 - 1, one million products")
    shares = []
    for name in FIELD_LOOPS:
        f = field[name]
        share = 1 - net[name] / float(f["gas_per_mac"])
        shares.append(share)
        print(f"  {name}: {float(f['cycles_per_mac']):.2f} cycles (measured), {float(f['gas_per_mac']):.2f} PGU "
              f"(measured), of which {FRESH_WORDS[name]:.3f} fresh words x {local_pgu:.2f} PGU are first-touch "
              f"memory rows ({share:.0%}); {net[name]:.2f} PGU without them, {ratio[name]:.2f} per cycle (derived)")
    print(f"  first-touch memory rows are {min(shares):.0%} to {max(shares):.0%} of the reported PGU of these loops "
          f"(derived)")
    two = float(field["i8f2_lazy"]["cycles_per_mac"])
    each = float(field["i8f_each"]["cycles_per_mac"])
    print(f"  the pair of products a two-challenge check needs: {two:.2f} cycles in the lazy loop i8f2_lazy "
          f"(measured); reduced at every step it would be 2 x {each:.2f} = {2 * each:.2f} (derived)")
    own = []
    for name in ("i8f_lazy", "i32f_lazy", "i8f2_lazy", "ff_lazy"):
        mix = field[name]["mix"]
        if mix:
            own.append(f"{name} {mix.get('ADDI', 0) + mix.get('BNE', 0):.2f} of "
                       f"{float(field[name]['cycles_per_mac']):.2f} cycles")
    if own:
        print(f"  the loop's own ADDI and BNE, summed from the per-opcode lines (derived): {', '.join(own)}")
    print(f"  designs.py assumed {d.GUESS_INSTR_PER_FIELD_MAC} instructions per multiply-accumulate of the check at this milestone; "
          f"the spike's two-challenge loop takes {two:.1f}")
    assumed = d.GUESS_INSTR_PER_FIELD_MAC
    for ipv in (10, 40):
        now = products + g["hints"] + ipv * g["values"]
        then = products * two / assumed + g["hints"] + ipv * g["values"]
        print(f"      sensitivity, GPT-2 design 2 at {ipv} instr/value: {now:.2e} cycles at {assumed}, "
              f"{then:.2e} at {two:.0f} (projected; designs.py was unchanged at this milestone)")

    print("== wall time and peak memory of every io run in this transcript (measured; 1 GB = 10^9 bytes)")
    groups = {}
    for r in runs:
        groups.setdefault(case(r), []).append(r)
        line = f"  {describe(case(r))}: {r['wall_s']} s, {resident(r) / GB:.2f} GB resident"
        if FOOTPRINT in r:
            line += f", {r[FOOTPRINT] / GB:.2f} GB footprint"
        print(line)

    print("== cases run more than once in this transcript: range over the runs (derived)")
    spreads = []
    for key, rs in groups.items():
        if len(rs) < 2:
            continue
        walls = [float(r["wall_s"]) for r in rs]
        spreads.append((max(walls) / min(walls) - 1, key))
        line = (f"  {describe(key)}: {len(rs)} runs, wall {min(walls):.3f} to {max(walls):.3f} s "
                f"(slowest {max(walls) / min(walls) - 1:.1%} above fastest)")
        if all(FOOTPRINT in r for r in rs):
            fps = [r[FOOTPRINT] for r in rs]
            line += f", footprint {min(fps) / GB:.2f} to {max(fps) / GB:.2f} GB"
        else:
            res = [resident(r) for r in rs]
            line += f", resident {min(res) / GB:.2f} to {max(res) / GB:.2f} GB"
        if key[2]:      # gas estimation on: the runs report cycles and PGU
            rate = [float(r["cycles_per_s"]) for r in rs]
            line += f", {min(rate):.2e} to {max(rate):.2e} cycles/s"
            counts = {(r["cycles"], r["gas"]) for r in rs}
            line += "; cycles and PGU the same in every run" if len(counts) == 1 else "; CYCLES OR PGU DIFFER"
            default = io.get(key[:3] + (None,))
            if key[3] is not None and default is not None and counts == {(default["cycles"], default["gas"])}:
                line += ", and the same as with SP1's default gas workers"
        print(line)
    if spreads:
        worst, key = max(spreads, key=lambda spread: spread[0])
        print(f"  largest spread in wall time: {worst:.1%} ({describe(key)})")
        rest = [spread for spread, k in spreads if k != key and min(float(r["wall_s"]) for r in groups[k]) >= 1]
        if rest:
            print(f"  spread in wall time of the other cases that take over a second: "
                  f"{min(rest):.1%} to {max(rest):.1%}")
        by_script = {}
        for r in groups[key]:
            by_script.setdefault(r["script"], []).append(r)
        if None not in by_script and len(by_script) > 1:
            print("  the case with the largest spread, by the script that made the run:")
            for name, rs in by_script.items():
                walls = [float(r["wall_s"]) for r in rs]
                line = f"      {name}: {len(rs)} run{'' if len(rs) == 1 else 's'}, wall {min(walls):.3f} to {max(walls):.3f} s"
                if all(FOOTPRINT in r for r in rs):
                    fps = [r[FOOTPRINT] for r in rs]
                    line += f", footprint {min(fps) / GB:.2f} to {max(fps) / GB:.2f} GB"
                print(line)
    else:
        print("  no case was run more than once")
    with_fp = [r for r in runs if FOOTPRINT in r]
    if with_fp:
        top = max(with_fp, key=lambda r: r[FOOTPRINT])
        print(f"  largest footprint of any run: {top[FOOTPRINT] / GB:.2f} GB ({describe(case(top))})")
        at_size = [r for r in with_fp if int(r["bytes"]) == size and r["workers"] is None]
        top = max(at_size, key=lambda r: r[FOOTPRINT])
        print(f"  largest footprint of a {size:,d}-byte run with SP1's default gas workers: "
              f"{top[FOOTPRINT] / GB:.2f} GB ({describe(case(top))})")
        off = [r for r in with_fp if r.get("gas") == "off"]
        if off:
            print(f"  with gas estimation off, over {len(off)} runs: resident "
                  f"{min(map(resident, off)) / GB:.2f} to {max(map(resident, off)) / GB:.2f} GB, footprint "
                  f"{min(r[FOOTPRINT] for r in off) / GB:.2f} to {max(r[FOOTPRINT] for r in off) / GB:.2f} GB")

        print("== peak memory footprint against input size, gas estimation on, first run of each case (derived)")
        for mode in ("read", "sum"):
            sizes = sorted(k[1] for k in groups if k[0] == mode and k[2] and k[3] is None and FOOTPRINT in io[k])
            parts = []
            for nbytes in sizes:
                fp = io[(mode, nbytes, True, None)][FOOTPRINT]
                times = f", {fp / nbytes:.1f} times the input" if mode == "read" else ""
                parts.append(f"{nbytes / 1e6:.0f} MB -> {fp / GB:.2f} GB{times}")
            print(f"  {mode}: {'; '.join(parts)}")


if __name__ == "__main__":
    main()
