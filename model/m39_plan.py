#!/usr/bin/env python3
"""Milestone M39, before its rental: the GPU-hours of scripts/m39-gpu.sh on one H200, projected from the records of
the runs whose parts it repeats.

The run (scripts/m39-gpu.sh): the machine set up as milestone M36's was, with Llama 3.2 1B's integer weights file
beside; the card's check of the witness of Llama 3's form (the int8 products, every part of the witness of the
synthetic models and of the requests of 16 + 16 tokens, the engine's ways on the synthetic models of Llama 3's form,
Llama 3.2 1B's request of 16 + 16 tokens against the CPU prover's proof, its request of 512 + 512 tokens cell for cell);
then Llama 3.2 1B's R committed, its request of 16 + 16 tokens four ways and of 512 + 512 tokens three ways, and a
session of the latter with CARD_MEMORY=all; the results copied off and the machine deleted. Each part:

  1. the set-up: M36's, as model/m38_plan.py takes it (research/runs/M36-h200.md), and the upload of Llama 3.2 1B's
     weights file, ASSUMED;
  2. the card's check: M36's check of the trees (measured), which holds the first build of the tests under the feature
     cuda, for that build and tests/gemm.rs; M36's check of the witness (measured) and the laptop's run of
     tests/witness.rs (research/runs/M39-laptop.md, its line LAPTOP witness, measured on the laptop) on the host's
     table and on the card's; the laptop's run of tests/engine.rs's tests of Llama 3's form (LAPTOP engine-llama3) on
     both tables; Llama 3.2 1B's request of 16 + 16 tokens in the engine on the card's table, in two tests (the
     proofs, four ways, and the engine's own count, three ways), each with R's commitment and a proof of the CPU prover
     (the laptop's in research/runs/M30-llama3.md), and seven of the card's (M32's on the H200, research/runs/M32-h200.md, its line
     card_prove T=32 of Llama 3.2 1B); its request of 512 + 512 tokens cell for cell, M32's time of the
     CPUs' witness on the H200 times an ASSUMED factor; each of the laptop's times times an ASSUMED factor of the
     machine's CPUs, and the card's table's times an ASSUMED factor of the card;
  3. Llama 3.2 1B's R committed by `tensor model-root`: M32's (measured);
  4. its request of 16 + 16 tokens four ways: M32's time on the H200, times an ASSUMED factor for M37's program, and an
     ASSUMED start of the command;
  5. its request of 512 + 512 tokens three ways: M32's command on the H200 with the CPUs' witness (its wall time); with
     the card's witness, less M32's witness and plus an ASSUMED time of the card's; with N blocks held, that times an
     ASSUMED factor;
  6. the session: the card's way of 5., M32's SP1 step of Llama 3.2 1B (its wall time) and an ASSUMED load of the
     session;
  7. the results copied off and the machine deleted: M36's, as model/m38_plan.py takes it.

Grades (README.md): the records' times are measured (the laptop's on the laptop, the others on an H200); every sum and
ratio here derived; the GPU-hours projected, on the assumptions named (ASSUMED below), each given with its low and its
high. Nothing here was run on the machine the run will rent. Llama 3.2 1B is Meta's model, released under Meta's Llama
3.2 Community License Agreement; whoever runs scripts/m30-setup.sh is bound by it. No security claim.

Run: python3 -I model/m39_plan.py
"""
import importlib.util
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RUNS = os.path.join(ROOT, "research", "runs")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, f"{name}.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M38 = load("m38_plan")
words = M38.words

# Each assumption: (taken, low, high).
ASSUMED = {
    # The upload of Llama 3.2 1B's integer weights file, 1.24 GB, beside M36's bundle; seconds.
    "upload_s": (120.0, 30.0, 600.0),
    # A run of the host's table or of the CPU prover on the H200 machine's 15 CPUs against the laptop's 14.
    "machine": (1.0, 0.6, 1.5),
    # The card's table's run of the same tests against the host's table on the laptop: the card's passes faster, the
    # CPU prover's proofs and witnesses that they are held to the same.
    "card_table": (0.5, 0.2, 1.0),
    # A request with M37's program against M32's with M30's, on the card.
    "program": (1.0, 0.95, 1.3),
    # The start of `tensor card-prove` on the request of 16 + 16 tokens: the weights file, R's values and its saved
    # commitment read, the card's context made; seconds.
    "start_s": (10.0, 5.0, 20.0),
    # Llama 3.2 1B's request of 512 + 512 tokens cell for cell (tests/witness.rs) against M32's time of the CPUs'
    # witness: the CPUs' witness in mapped files, the card's witness made twice (by value and by form), every cell
    # compared each time.
    "witness_512": (4.0, 2.0, 8.0),
    # The card's witness of Llama 3.2 1B's request of 512 + 512 tokens, its int8 products by cuBLAS; seconds.
    "card_witness_s": (15.0, 5.0, 60.0),
    # The request with 2 blocks held against every block held: the blocks that go made again where the passes read
    # them.
    "blocks_n": (1.3, 1.1, 2.0),
    # The session's load: the weights file, R's values and its saved commitment, SP1's client and key; seconds.
    "session_load_s": (30.0, 15.0, 90.0),
}
SMALL_WAYS = 4   # scripts/m39-gpu.sh, step 5 (step 6 takes three ways: the CPUs' witness, the card's, the setting N)
# tests/engine.rs's two tests of Llama 3.2 1B's request of 16 + 16 tokens, which step 3 runs on the card's table: the
# proofs' (4 ways) and the engine's count (3 ways), each beside one proof of the CPU prover.
SMALL_TESTS, SMALL_CARD_PROOFS = 2, 4 + 3
LLAMA_1B_SIZES = "sizes=16,2048,32,8,64,8192,128256,"


def fail(msg):
    sys.exit(f"model/m39_plan.py: {msg}")


def read(name):
    with open(os.path.join(RUNS, name), encoding="utf-8") as f:
        return f.read()


def elapsed(line):
    """GNU time's wall clock, `h:mm:ss` or `m:ss.ss`, in seconds."""
    m = re.search(r"Elapsed \(wall clock\) time \(h:mm:ss or m:ss\): ([\d:.]+)$", line)
    if not m:
        return None
    parts = [float(p) for p in m.group(1).split(":")]
    return sum(p * 60 ** (len(parts) - 1 - i) for i, p in enumerate(parts))


def after(lines, i, test):
    """The first line after line i for which test gives a value, and that value."""
    for line in lines[i + 1:]:
        v = test(line)
        if v is not None:
            return v
    return None


def m32():
    """M32's Llama 3.2 1B on the H200: (R's commitment s, 16 + 16 request_s, 512 + 512 wall s, its witness_s, SP1's
    step wall s)."""
    lines = read("M32-h200.md").splitlines()
    root = [i for i, l in enumerate(lines) if l.startswith("RESULT model_root ") and LLAMA_1B_SIZES in l]
    if len(root) != 1:
        fail(f"M32-h200.md: not one R's commitment of Llama 3.2 1B: {len(root)}")
    root_s = after(lines, root[0], elapsed)

    def proves(t):
        got = []
        for i, l in enumerate(lines):
            if l.startswith(f"RESULT card_prove T={t} ") and 'card="NVIDIA H200"' in l:
                claim = after(lines, i, lambda c: c if c.startswith("RESULT card_claim ") else None) or ""
                if " outputs_equal_crates_llama3=yes " in claim:
                    got.append(i)
        return got
    small, full = proves(32), proves(1024)
    if len(small) != 1 or len(full) != 1:
        fail(f"M32-h200.md: not one request of Llama 3.2 1B of each size: {len(small)} and {len(full)}")
    small_s = float(words(lines[small[0]])["request_s"])
    full_w = words(lines[full[0]])
    full_s = after(lines, full[0], elapsed)
    sp1 = next((i for i in range(full[0] + 1, len(lines)) if lines[i].startswith("RESULT card_sp1_prove ")), None)
    sp1_s = after(lines, sp1, elapsed) if sp1 is not None else None
    if None in (root_s, full_s, sp1_s):
        fail("M32-h200.md: a wall time of Llama 3.2 1B's commands is missing")
    return root_s, small_s, full_s, float(full_w["witness_s"]), sp1_s


def m30_laptop():
    """Llama 3.2 1B on the laptop (M30): R's commitment, commit_s (section 3), and the CPU prover's proof of its request
    of 16 + 16 tokens, request_s (section 4)."""
    text = read("M30-llama3.md")

    def section(head):
        sec = text.split(f"\n## {head}", 1)
        if len(sec) != 2:
            fail(f"M30-llama3.md: no section '{head}'")
        return sec[1].split("\n## ", 1)[0].splitlines()
    roots = [words(l) for l in section("3. Llama 3.2 1B: ") if l.startswith("RESULT model_root ")]
    got = [words(l) for l in section("4. Llama 3.2 1B's request of 16 + 16 tokens") if l.startswith("RESULT model_prove T=32 ")]
    if len(roots) != 1 or len(got) != 1:
        fail(f"M30-llama3.md: not one R's commitment and one proof of Llama 3.2 1B's request: {len(roots)}, {len(got)}")
    return float(roots[0]["commit_s"]), float(got[0]["request_s"])


def laptop():
    """This milestone's laptop runs (research/runs/M39-laptop.md, its lines LAPTOP): name -> wall s."""
    path = os.path.join(RUNS, "M39-laptop.md")
    if not os.path.exists(path):
        fail("research/runs/M39-laptop.md: no record of the laptop's runs (scripts/m39-laptop.sh)")
    got = {}
    for l in read("M39-laptop.md").splitlines():
        if l.startswith("LAPTOP name="):
            w = words(l)
            if w["exit"] != "0" or w["failed"] != "0":
                fail(f"M39-laptop.md: the run {w['name']} did not pass")
            if w["name"] in got:
                fail(f"M39-laptop.md: two runs {w['name']}")
            got[w["name"]] = float(w["wall_s"])
    want = {"gemm", "witness", "engine-llama3", "engine-1b", "memory-1b"}
    if set(got) != want:
        fail(f"M39-laptop.md: the runs are not {sorted(want)}: {sorted(got)}")
    return got


def plan():
    """[(part, (taken, low, high) seconds, whence)] in the run's order."""
    a = ASSUMED
    setup, trees, witness, _session, _making, copy = M38.m36()
    root_s, small_s, full_s, full_witness_s, sp1_s = m32()
    cpu_root, cpu_small = m30_laptop()
    lap = laptop()
    tri = lambda f: tuple(f(i) for i in range(3))               # noqa: E731
    both = lambda i: a["machine"][i] + a["card_table"][i]       # noqa: E731
    check = tri(lambda i: trees + witness + lap["witness"] * both(i) + lap["engine-llama3"] * both(i)
                + SMALL_TESTS * (cpu_root + cpu_small) * a["machine"][i]
                + SMALL_CARD_PROOFS * (small_s * a["program"][i] + a["start_s"][i])
                + full_witness_s * a["witness_512"][i])
    card_full = tri(lambda i: (full_s - full_witness_s) * a["program"][i] + a["card_witness_s"][i])
    small = tri(lambda i: SMALL_WAYS * (small_s * a["program"][i] + a["start_s"][i]))
    full = tri(lambda i: full_s * a["program"][i] + card_full[i] + card_full[i] * a["blocks_n"][i])
    session = tri(lambda i: card_full[i] + sp1_s + a["session_load_s"][i])
    return [
        ("set-up: the machine, the upload, Rust, SP1's server, the build", tri(lambda i: setup + a["upload_s"][i]),
         f"M36's {setup / 60:.2f} min, measured, + ASSUMED upload of the weights"),
        ("the card's check, Llama 3's form", check,
         f"M36's trees {trees} s and witness {witness} s (measured); the laptop's witness {lap['witness']:.0f} s and "
         f"engine {lap['engine-llama3']:.0f} s (measured on the laptop) x ASSUMED machine + card_table; {SMALL_TESTS} x the "
         f"CPU prover's R {cpu_root:.3f} s and proof {cpu_small:.3f} s (M30, laptop) x ASSUMED machine; {SMALL_CARD_PROOFS} x M32's {small_s:.3f} s x "
         f"ASSUMED program "
         f"+ ASSUMED start; M32's CPUs' witness {full_witness_s:.3f} s x ASSUMED witness_512"),
        ("Llama 3.2 1B's R committed", (root_s,) * 3, f"M32's {root_s:.2f} s, measured"),
        ("its request of 16 + 16 tokens, four ways", small,
         f"{SMALL_WAYS} x M32's {small_s:.3f} s on the H200 x ASSUMED program + ASSUMED start"),
        ("its request of 512 + 512 tokens, three ways", full,
         f"M32's {full_s:.2f} s with the CPUs' witness x ASSUMED program; less its witness {full_witness_s:.3f} s plus "
         f"ASSUMED card_witness_s; the same x ASSUMED blocks_n"),
        ("a session of it at all", session, f"the card's way, M32's SP1 step {sp1_s:.2f} s (measured) and ASSUMED load"),
        ("the results copied off, the machine deleted", (copy,) * 3, f"M36's {copy:.0f} s, measured"),
    ]


def main(argv):
    if len(argv) > 1:
        print(__doc__)
        return 2
    parts = plan()
    print("== The GPU-hours of milestone M39's run on one H200 (scripts/m39-gpu.sh), projected")
    for name, (t, lo, hi), why in parts:
        print(f"{t / 60:6.1f} min ({lo / 60:.1f} to {hi / 60:.1f})  {name}  ({why})")
    total = [sum(p[1][i] for p in parts) for i in range(3)]
    stop = [parts[0][1][i] + parts[1][1][i] + parts[-1][1][i] for i in range(3)]
    print(f"TOTAL {total[0] / 3600:.2f} GPU-hours ({total[1] / 3600:.2f} to {total[2] / 3600:.2f}), projected: "
          f"{total[0] / 60:.0f} min ({total[1] / 60:.0f} to {total[2] / 60:.0f})")
    print(f"A STOP at the card's check: {stop[0] / 3600:.2f} GPU-hours ({stop[1] / 3600:.2f} to {stop[2] / 3600:.2f}), "
          "projected")
    print("ASSUMED: " + "; ".join(f"{k} {v[0]:g} ({v[1]:g} to {v[2]:g})" for k, v in ASSUMED.items()))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
