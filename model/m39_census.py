#!/usr/bin/env python3
"""Milestone M39: the census of the card's memory by form for Llama 3's form with the witness made by the card's table
(CARD_WITNESS=card), held to the engine's own count on Llama 3.2 1B's request of 16 + 16 tokens, every block held and 2
blocks held; then Llama 3.2 1B's and Llama 3.1 8B's requests of 512 + 512 tokens at a piece of 2^28 set beside an
H200's memory, every block held and fewer, with the process's own memory on the card and SP1's server beside it as
model/m38_census.py takes them from the records of M32 and M36; and Llama 3.1 8B's peak with every block held beside
M38's census of it, whose witness was the CPUs'.

It reads the log of scripts/m39-laptop.sh, which research/runs/M39-laptop.md holds: section 2's engine count (its
lines BUFS_PEAK, the way's name after the bytes, and LOG_E) and section 3's census (each `$ ... model-memory-form T R
PIECE SETTING` line followed by its lines RESULT form_*).

Grades (README.md): the engine's count is measured, on the laptop's host build of the card's passes; the census's
lines are derived, by `tensor model-memory-form` from the statement and a model's description; every sum and ratio here
is derived; the process's own memory and SP1's server are derived from measured records (M32's and M36's samples of
nvidia-smi on an H200), as model/m38_census.py says; an H200's 140,000 MiB and the line a tenth below it are assumed,
as there. A peak on a card that no card has run is projected. Llama 3.2 1B and Llama 3.1 8B are Meta's models,
released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; whoever runs scripts/m30-setup.sh is bound
by them. No security claim.

Run: python3 -I model/m39_census.py [LOG]      (LOG: research/runs/M39-laptop.md unless given)
"""
import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
DEFAULT_RECORD = os.path.join(ROOT, "research", "runs", "M39-laptop.md")
DESCRIPTIONS = {"descriptions/llama-3.2-1b.txt": "Llama 3.2 1B", "descriptions/llama-3.1-8b.txt": "Llama 3.1 8B"}


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


M38 = load("m38_census")
MARGIN, LIMIT, LINE = M38.MARGIN, M38.LIMIT, M38.LINE
M38_WAY, N_WAY = M38.M38_WAY, M38.N_WAY


def refuse(path, why):
    sys.exit(f"{path}: {why}")


def sections(path):
    """{section: [lines]} of the log's numbered sections (`## N. `), each to the next heading `## `."""
    out, sec = {}, None
    with open(path, encoding="utf-8") as f:
        for line in f:
            line = line.rstrip("\n")
            m = re.match(r"^## (\d+)\. ", line)
            if m:
                sec = int(m.group(1))
                out[sec] = []
            elif line.startswith("## "):
                sec = None
            elif sec is not None:
                out[sec].append(line)
    for k in (1, 2, 3):
        if k not in out:
            refuse(path, f"no section '## {k}.'")
    return out


def runs(path, lines):
    """[(model, T, R, piece, setting, census)] of section 3, in order."""
    out, cur = [], None
    for line in lines + ["$ end"]:
        if line.startswith("$ "):
            if cur is not None:
                c = M38.census(path, cur[5], f"section 3, {cur[0]} {cur[1]} {cur[4]}")
                w = c["census"]
                if (w["T"], w["R"], w["piece"], w["setting"]) != tuple(str(x) for x in cur[1:5]):
                    refuse(path, f"section 3: the census of {cur[0]} is not of its command's sizes and setting: {cur[1:5]}")
                out.append(cur[:5] + (c,))
            m = re.match(r"^\$ DESCRIPTION=(\S+) .*model-memory-form (\d+) (\d+) (\d+) (\S+)$", line)
            if m:
                model = DESCRIPTIONS.get(m.group(1))
                if model is None:
                    refuse(path, f"section 3: a description this script does not know: {m.group(1)}")
                if "CARD_WITNESS=card" not in line or "CARD_TREES=card" not in line:
                    refuse(path, f"section 3: a census without the card's witness and trees: {line}")
                cur = (model, int(m.group(2)), int(m.group(3)), int(m.group(4)), m.group(5), [])
            else:
                cur = None
        elif cur is not None:
            cur[5].append(line)
    return out


def count(path, lines):
    """The engine's own count (section 2): ({way: peak}, LOG_E)."""
    peaks = {}
    for l in lines:
        m = re.match(r"^BUFS_PEAK (\d+) (.+)$", l)
        if m:
            if m.group(2) in peaks:
                refuse(path, f"section 2: two counts of the way '{m.group(2)}'")
            peaks[m.group(2)] = int(m.group(1))
    log_e = [int(m.group(1)) for m in (re.match(r"^LOG_E (\d+)$", l) for l in lines) if m]
    if len(log_e) != 1:
        refuse(path, "section 2: not one line LOG_E")
    for way in (M38_WAY, N_WAY):
        if way not in peaks:
            refuse(path, f"section 2: no count of the way '{way}'")
    return peaks, log_e[0]


def figures(path=DEFAULT_RECORD):
    sec = sections(path)
    peaks, log_e = count(path, sec[2])
    rs = runs(path, sec[3])
    small = {(r[4]): r[5] for r in rs if (r[0], r[1], r[2], r[3]) == ("Llama 3.2 1B", 32, 16, 22)}
    if set(small) != {"all", "2"}:
        refuse(path, f"section 3: Llama 3.2 1B's request of 16 + 16 tokens is not counted at all and at 2: {sorted(small)}")
    checks = []
    for setting, way in (("all", M38_WAY), ("2", N_WAY)):
        c = small[setting]
        if c["census"]["log_e"] != str(log_e) or c["census"]["log_e_from"] != "record":
            refuse(path, f"section 3: the census at {setting} does not take the count's exceptions' log {log_e}")
        ratio = c["peak"] / peaks[way]
        if abs(ratio - 1) > MARGIN:
            refuse(path, f"section 3: the census's peak at {setting} is {ratio:.4f} of the count's, outside {MARGIN:.0%}")
        checks.append((setting, c["peak"], peaks[way], ratio, c["phase"]))
    o = M38.others()
    full = {}
    for model, t, r, piece, setting, c in rs:
        if (t, r, piece) == (1024, 512, 28):
            if (model, setting) in full:
                refuse(path, f"section 3: two census of {model} at {setting}")
            full[(model, setting)] = c
    for model in DESCRIPTIONS.values():
        if (model, "all") not in full:
            refuse(path, f"section 3: no census of {model}'s request of 512 + 512 tokens with every block held")
    cards = {}
    for (model, setting), c in full.items():
        e = c["peak"]
        n = int(c["census"]["blocks"]) if setting == "all" else int(setting)
        cards[(model, setting)] = {"blocks": n, "engine": e, "ys": int(c["census"]["ys_bytes"]), "phase": c["phase"],
                                   "alone": e + o["process"], "beside": e + o["process"] + o["sp1"]}
    big = "Llama 3.1 8B"
    most = {}
    for way in ("alone", "beside"):
        for name, line in (("line", LINE), ("limit", LIMIT)):
            under = [v["blocks"] for (m, _), v in cards.items() if m == big and v[way] <= line]
            most[(way, name)] = max(under) if under else None
    m38 = M38.figures()
    before = m38["runs"]["Llama 3.1 8B, every block"]["peak"]
    return {"path": path, "checks": checks, "log_e": log_e, "others": o, "cards": cards, "most": most,
            "m38_8b": before, "every_8b": cards[(big, "all")]}


def gb(b):
    return f"{b / 1e9:,.1f} GB"


def report(f):
    o = f["others"]
    print("== 1. The census held to the engine's own count: Llama 3.2 1B, 16 + 16 tokens, a piece of 2^22, the trees and "
          f"the witness the table's, the exceptions' log {f['log_e']} (the census derived; the count measured on the "
          "laptop's host build)")
    for setting, cen, cnt, ratio, phase in f["checks"]:
        held = "every block held" if setting == "all" else f"{setting} blocks held"
        print(f"  {held}: census {cen:,d} B ({phase}), count {cnt:,d} B: {ratio:.5f} of it, within {MARGIN:.0%}")
    print("== 2. The requests of 512 + 512 tokens at a piece of 2^28 on an H200 (derived; the card's peaks projected): "
          f"the engine's peak, with the process's own {gb(o['process'])} ({o['process_of']}'s), and with SP1's server "
          f"beside, {gb(o['sp1'])} (M38's census, from M32's and M36's records); the line {gb(LINE)} and the limit "
          f"{gb(LIMIT)} (assumed)")
    for (model, setting), v in sorted(f["cards"].items(), key=lambda kv: (kv[0][0], -kv[1]["blocks"])):
        print(f"  {model}, {v['blocks']} blocks held{' (every block)' if setting == 'all' else ''}: the engine "
              f"{gb(v['engine'])} ({v['phase']}; the products' outputs on the card {gb(v['ys'])}); the card "
              f"{gb(v['alone'])} ({M38.where(v['alone'])}); with SP1's server beside {gb(v['beside'])} "
              f"({M38.where(v['beside'])})")
    m = f["most"]
    for way, what in (("alone", "SP1's server not beside"), ("beside", "SP1's server beside")):
        print(f"  Llama 3.1 8B, {what}: the most blocks held under the line {m[(way, 'line')]}, under the limit "
              f"{m[(way, 'limit')]} (of the settings counted)")
    e = f["every_8b"]
    print(f"== 3. Llama 3.1 8B with every block held: {gb(e['engine'])} with the card's witness against "
          f"{gb(f['m38_8b'])} with the CPUs' (M38's census): {gb(e['engine'] - f['m38_8b'])} more, the products' outputs "
          f"held on the card, {gb(e['ys'])} (derived)")


def main(argv):
    if len(argv) > 2:
        print(__doc__)
        return 2
    report(figures(argv[1] if len(argv) == 2 else DEFAULT_RECORD))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
