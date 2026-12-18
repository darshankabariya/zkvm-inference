#!/usr/bin/env python3
"""Milestone M38, before its rental: the GPU-hours of scripts/m38-gpu.sh on one H200, projected from the records of
the runs whose parts it repeats.

The run (scripts/m38-gpu.sh): the machine set up as milestone M36's was; the card's check on GPT-2's template (every
way of the engine, the setting N at 2 blocks and at 1, the witness with every block made again, the batching, the
classes, the rows, the trees and the relations); GPT-2 124M's request of 16 + 16 tokens three times with M36's switches
and three times with CARD_MEMORY=all; three sessions of milestone M35's five requests of 512 + 512 tokens, with M36's
switches, CARD_MEMORY=all and CARD_MEMORY=2; the results copied off and the machine deleted. Each part:

  1. the set-up: M36's, from its machine's creation to its first session (its MACHINE line and its first SAMPLES
     line), less its two checks (its CHECK lines), as research/runs/M36-h200.md gives them;
  2. the card's check: M36's checks of the trees and of the witness (the witness's ASSUMED longer, as it makes every
     block again), the short files' ASSUMED, and the engine's tests of GPT-2 as a number of runs of one way, each as
     long as one of M34's check of GPT-2's tests on an H200 (research/runs/M34-h200.md, its CHECK line, over its
     ways), times an ASSUMED factor: M38 runs five ways of the table's trees in its pieces of 2^6, which are slower
     on a card than the others (research/runs/M36-card.md, the engine's check cut short);
  3. GPT-2 124M's request of 16 + 16 tokens, six times: the H200's time in milestone M32 (research/runs/M32-h200.md,
     its line card_prove T=32 of the card), times the laptop's ratio of M37's layout to M33's on that request
     (research/runs/M37-layout.md, the medians of three runs, model/m37_layout.py), ASSUMED to hold on the card, plus
     an ASSUMED start of the command;
  4. three sessions: M36's session with the switches on (its line card_session), times an ASSUMED factor for M37's
     program (sessions 1 to 3) and one for the engine of M38 (sessions 2 and 3); the third session also makes each
     block that goes again, ASSUMED as many times as the engine made them on GPT-2's request of 16 + 16 tokens with 2
     blocks held (measured on the laptop's build: research/runs/M38-census.md, its line MAKINGS), each as long as
     M36's card made a block (its lines card_witness_part, the mean of the five requests);
  5. the results copied off and the machine deleted: M36's, from its line `M36 GPU DONE` to its MACHINE line's release.

Grades (README.md): the records' times are measured; every sum, mean and ratio here derived; the GPU-hours projected,
on the assumptions named (ASSUMED below), each given with its low and its high. Nothing here was run on the machine
the run will rent. No security claim.

Run: python3 -I model/m38_plan.py
"""
import importlib.util
import os
import re
import statistics
import sys
from datetime import datetime

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RUNS = os.path.join(ROOT, "research", "runs")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M37 = load("m37_layout")
M35 = load("m35_h200")
words, block, rows = M35.words, M35.block, M35.rows

# Each assumption: (taken, low, high).
ASSUMED = {
    # The witness's check with every block made again (tests/witness.rs) against M36's, which made each block once.
    "witness_check": (2.0, 1.5, 3.0),
    # The checks of the batching, the classes and the rows (tests/batching.rs, classes.rs, rows.rs), seconds: each
    # ran in under 2 s on the laptop.
    "short_checks_s": (30.0, 15.0, 60.0),
    # A run of one way of the engine's tests in M38's check against one in M34's: five ways of M38's in eight make the
    # table's trees in pieces of 2^6 on a card, whose calls took most of M36's first check (research/runs/M36-card.md).
    "way_factor": (1.0, 0.7, 1.6),
    # The start of `tensor card-prove` on the request of 16 + 16 tokens: the weights file, R's values and its saved
    # commitment read, the card's context made; seconds.
    "start_s": (10.0, 5.0, 20.0),
    # A session with M37's program against M36's with M33's: M37 lays the request out block by block (17 columns a
    # block at 512 + 512 tokens) and holds RMSNorm's quotient by form.
    "program": (1.0, 0.95, 1.15),
    # A session with the memory of M38 (CARD_MEMORY=all) against one with M36's switches: B's passes on the card
    # (the products' sumchecks, the batching in two passes, the request's columns made again where they are read).
    "engine": (1.0, 0.85, 1.3),
    # The makings again of a block that goes, a request: taken as the engine's on GPT-2's request of 16 + 16 tokens with
    # 2 blocks held (makings(), measured), to hold at 512 + 512 tokens, whose blocks are read by the same passes in the
    # same order; low and high: on the laptop's build (18 Dec 2026) a block was made again 6 to 8 times in every test
    # of the setting, the synthetic models' at pieces that cut domains across arguments and GPT-2 124M's at 2 blocks
    # and at 1; the high allows one pass more.
    "makings_a_block": (None, 6.0, 9.0),
}
WAYS_M34 = 2 + 3          # M34's check: GPT-2's request of 16 + 16 tokens in 2 ways, the synthetic models in 3
WAYS_M38 = 6 + 8          # M38's: 6 ways and 8 (tests/engine.rs: WAYS, BLOCKS)
SMALL_RUNS = 6            # scripts/m38-gpu.sh, step 5
SESSIONS, REQUESTS, BLOCKS_N = 3, 5, 2
N_LAYER = 12              # GPT-2 124M's blocks


def read(name):
    with open(os.path.join(RUNS, name), encoding="utf-8") as f:
        return f.read()


def makings():
    """The makings again of a block that goes on GPT-2's request of 16 + 16 tokens with 2 blocks held: the engine's own
    count in research/runs/M38-census.md (its line MAKINGS, the laptop's build), over the blocks that go."""
    m = re.findall(r"^MAKINGS .* with (\d+) blocks held: blocks \[([\d, ]+)\]", read("M38-census.md"), re.M)
    if len(m) != 1:
        fail("research/runs/M38-census.md: not one line MAKINGS of the setting N")
    n, blocks = int(m[0][0]), [int(x) for x in m[0][1].split(",")]
    if len(blocks) != N_LAYER or n != BLOCKS_N or blocks[: n - 1] != [1] * (n - 1):
        fail("research/runs/M38-census.md: the line MAKINGS is not GPT-2 124M's with 2 blocks held")
    going = blocks[n - 1:]
    return sum(b - 1 for b in going) / len(going), sum(b - 1 for b in going), len(going)


def when(s):
    return datetime.fromisoformat(s.replace("Z", "+00:00"))


def fail(msg):
    sys.exit(f"model/m38_plan.py: {msg}")


def m36():
    """M36's H200: (set-up s, trees' check s, witness's check s, session s, a block's making s, copy-off s)."""
    path = os.path.join(RUNS, "M36-h200.md")
    text = read("M36-h200.md")
    machine = [words(l) for l in block(path, text, "The machine") if l.startswith("MACHINE ")]
    if len(machine) != 1:
        fail("M36-h200.md: not one MACHINE line")
    created, released = when(machine[0]["created"]), when(machine[0]["released"])
    samples = [words(l) for l in block(path, text, "The card's memory") if l.startswith("SAMPLES ")]
    first = min(when(s["from"]) for s in samples)
    checks = {c["name"]: int(c["wall_s"]) for c in (words(l) for l in block(path, text, "The card's checks") if l.startswith("CHECK "))}
    if sorted(checks) != ["trees", "witness"]:
        fail(f"M36-h200.md: the checks are not the trees' and the witness's: {checks}")
    setup = (first - created).total_seconds() - checks["trees"] - checks["witness"]
    on = block(path, text, "The session with the switches on")
    session = rows(on, "card_session")
    if len(session) != 1:
        fail("M36-h200.md: not one session with the switches on")
    parts = [float(r["seconds"]) for r in rows(on, "card_witness_part") if re.fullmatch(r"block \d+", r["part"].strip('"'))]
    if len(parts) != REQUESTS * N_LAYER:
        fail(f"M36-h200.md: {len(parts)} blocks made in the session, not {REQUESTS * N_LAYER}")
    done = re.search(r"`M36 GPU DONE`, came at (\d\d):(\d\d):(\d\d) \(UTC\)", text)
    if not done:
        fail("M36-h200.md: no time of its line M36 GPU DONE")
    end = released.replace(hour=int(done[1]), minute=int(done[2]), second=int(done[3]))
    return setup, checks["trees"], checks["witness"], float(session[0]["seconds"]), statistics.mean(parts), (released - end).total_seconds()


def m34_check():
    """M34's check of GPT-2's tests alone on an H200, seconds."""
    got = set(re.findall(r"^CHECK exit=0 wall_s=(\d+) tests=gpt2$", read("M34-h200.md"), flags=re.M))
    if len(got) != 1:
        fail(f"M34-h200.md: not one check of GPT-2's tests: {got}")
    return int(got.pop())


def m32_small():
    """The H200's request of 16 + 16 tokens of GPT-2 124M with the card's passes in M32, seconds."""
    lines = read("M32-h200.md").splitlines()
    times = set()
    for i, l in enumerate(lines):
        if l.startswith("RESULT card_prove T=32 ") and 'card="NVIDIA H200"' in l and "table=card" in l:
            # GPT-2's is the request whose claim's outputs are held to crates/model's.
            claim = next((c for c in lines[i + 1:] if c.startswith("RESULT card_claim ")), "")
            if " outputs_equal_crates_model=yes " in claim:
                times.add(float(words(l)["request_s"]))
    if len(times) != 1:
        fail(f"M32-h200.md: not one time of GPT-2 124M's request of 16 + 16 tokens on the card: {sorted(times)}")
    return times.pop()


def m37_ratio():
    """The laptop's medians of GPT-2 124M's request of 16 + 16 tokens, M33's layout (G1) and M37's, seconds."""
    g = M37.check_gpt2(M37.parse([M37.DEFAULT_RECORD]))
    med = {b: statistics.median(float(x[0]["request_s"]) for x in g["small"][b]) for b in ("g1", "after")}
    return med["g1"], med["after"]


def plan():
    """[(part, (taken, low, high) seconds, whence)] in the run's order."""
    a = ASSUMED
    setup, trees, witness, session, making, copy = m36()
    m34, small, (lay_before, lay_after) = m34_check(), m32_small(), m37_ratio()
    per_way = m34 / WAYS_M34
    ratio = lay_after / lay_before
    again, _, _ = makings()
    a = {**a, "makings_a_block": (again,) + a["makings_a_block"][1:]}
    pick = lambda k: a[k]                                       # noqa: E731
    tri = lambda f: tuple(f(i) for i in range(3))               # noqa: E731
    going = N_LAYER - BLOCKS_N + 1
    check = tri(lambda i: trees + witness * pick("witness_check")[i] + pick("short_checks_s")[i]
                + WAYS_M38 * per_way * pick("way_factor")[i])
    smalls = tri(lambda i: SMALL_RUNS * (small * ratio + pick("start_s")[i]))
    sessions = tri(lambda i: session * pick("program")[i] * (1 + 2 * pick("engine")[i])
                   + REQUESTS * going * pick("makings_a_block")[i] * making)
    return [
        ("set-up: the machine, the upload, Rust, SP1's server, the build, model-root", (setup,) * 3,
         f"M36's {setup / 60:.2f} min, measured"),
        ("the card's check, GPT-2's template", check,
         f"M36's trees {trees} s and witness {witness} s (measured, the witness's x ASSUMED), the short files "
         f"ASSUMED, the engine {WAYS_M38} runs of a way at M34's {m34} s over {WAYS_M34} ({per_way:.0f} s, derived) "
         f"x ASSUMED way_factor"),
        ("GPT-2 124M's request of 16 + 16 tokens, six times", smalls,
         f"M32's {small:.3f} s on the H200 x the laptop's {lay_after:.3f} / {lay_before:.3f} s ({ratio:.3f}, "
         f"derived; ASSUMED on the card) + ASSUMED start"),
        ("three sessions of five requests: M36's switches, all, 2 blocks", sessions,
         f"M36's session {session:.3f} s x ASSUMED program, the two of M38 x ASSUMED engine; {going} blocks that go "
         f"x {again:.3f} makings again a block (measured at 16 + 16 tokens; ASSUMED at 512 + 512) x {making:.3f} s a "
         f"block (M36's mean, derived) x {REQUESTS}"),
        ("the results copied off, the machine deleted", (copy,) * 3, f"M36's {copy:.0f} s, measured"),
    ]


def main(argv):
    if len(argv) > 1:
        print(__doc__)
        return 2
    parts = plan()
    print("== The GPU-hours of milestone M38's run on one H200 (scripts/m38-gpu.sh), projected")
    for name, (t, lo, hi), why in parts:
        print(f"{t / 60:6.1f} min ({lo / 60:.1f} to {hi / 60:.1f})  {name}  ({why})")
    total = [sum(p[1][i] for p in parts) for i in range(3)]
    stop = [parts[0][1][i] + parts[1][1][i] + parts[-1][1][i] for i in range(3)]
    print(f"TOTAL {total[0] / 3600:.2f} GPU-hours ({total[1] / 3600:.2f} to {total[2] / 3600:.2f}), projected: "
          f"{total[0] / 60:.0f} min ({total[1] / 60:.0f} to {total[2] / 60:.0f})")
    print(f"A STOP at the card's check: {stop[0] / 3600:.2f} GPU-hours ({stop[1] / 3600:.2f} to {stop[2] / 3600:.2f}), "
          "projected")
    again, made, going = makings()
    taken = {k: (again,) + v[1:] if v[0] is None else v for k, v in ASSUMED.items()}
    print(f"MAKINGS at 16 + 16 tokens, 2 blocks held: {made} again for {going} blocks that go (measured)")
    print("ASSUMED: " + "; ".join(f"{k} {v[0]:g} ({v[1]:g} to {v[2]:g})" for k, v in taken.items()))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
