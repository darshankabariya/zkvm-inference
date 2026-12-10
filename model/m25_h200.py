#!/usr/bin/env python3
"""Milestone M25 (roadmap item 19; docs/07-stage4-build-b.md, section 13): GPT-2 124M served on one H200, and its
full request proved with build B on the same machine, so that the H200's multiple is a measured time over a measured
time. The figures of the record research/runs/M25-card.md.

Run: python3 -I model/m25_h200.py [RECORD]

What it checks and derives:

1. The card's run, as model/m20_card.py checks M21's: the card's check passed before any time was taken; the full
   request proved with the card's table on 15 CPUs, its proof M20's and M21's byte for byte (its SHA-256), accepted
   natively; SP1's compressed proof of the whole request's verifier made on the card and VERIFIED there and on the
   laptop; the guest's stages on the laptop.
2. The serving run on the same machine, after the proofs, by scripts/serve-gpt2-gpu.sh (the method of
   research/runs/serving-time.md, as on M12's third machine; model/serving.py reads its lines): every timed run
   served the tokens its line says; b, the GPU-seconds a served reply of 512 tokens at full load, is the mean of
   the timed runs at the faster of the two levels of concurrency (derived).
3. The multiple: the witness, the proof and SP1's compressed proof over b, both of this machine (derived). Beside
   it: the same time over the benchmark's serving time for an H200 (asserted, not reproduced), which M21's multiple
   divided by; b over that asserted time; M21's time and multiple, of another machine with an H200, with SP1's
   smallest proof on each (the control between the two machines).
4. B's stop rule (D-025) on the cards timed with the build of this record: this H200, and the L40S of
   research/runs/M22-card.md when that record is there.
5. The GPU-hours of items 16 to 19 against the cap of 4 (model/m22_card.py).

Grades: the times, the requests and the tokens are measured; b, the sums, the ratios and the multiples derived; the
benchmark's serving time asserted. No security claim. Nothing here compares the speed of two provers or of two
systems. What was served is the float GPT-2 124M in bfloat16 with vLLM, untuned; what was proved is the integer GPT-2
124M of SPEC-0003: the same architecture and size, other arithmetic. A multiple is of one request proved alone, on
512 + 512 tokens. Only GPT-2 124M.

The record holds what a record of model/m20_card.py holds (the MACHINE lines, `## Card 1: NVIDIA H200`, `## The
laptop`), then the serving run's lines under `## The serving run on the same machine`.
"""
import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M25-card.md")
L40S_RECORD = os.path.join(ROOT, "research", "runs", "M22-card.md")
N = 512                           # the reply's tokens, and the prompt's, of the yardstick's request


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M22 = load("m22_card")
M20 = M22.M20
S = load("serving")
GOAL, LINE, CPUS = M22.GOAL, M22.LINE, M22.CPUS


def served(path):
    """(b at the faster level, that level, b over every timed run, the timed runs, the levels, the slowest run
    over the fastest at the faster level) for replies of 512 tokens, from the record's lines RESULT full-load."""
    runs, _, samples = S.parse(path)
    S.check_runs(runs)
    if not any(n == N for n, _ in runs):
        sys.exit(f"{path}: no serving run of {N} + {N} tokens")
    for (n, level), rs in runs.items():
        if n == N and len(rs) < 3:
            sys.exit(f"{path}: fewer than three timed runs of {N} + {N} tokens at max_num_seqs {level}")
    best, level, mean_all, count, levels = S.serving_b(runs)[N]
    walls = [float(r["wall_s"]) for r in runs[(N, level)]]
    return best, level, mean_all, count, levels, max(walls) / min(walls), runs, samples


def report(path):
    rec = M20.parse(path)
    f = M20.check(rec, path)
    x = M20.figures(f)            # its multiple is over the asserted serving time, as M21's was
    word, p = f["word"], f["prove"]
    if word != "H200":
        sys.exit(f"{path}: item 19 is measured on an H200, not on the {word}")
    old_path = M20.RECORDS["H200"]
    m21 = M20.check(M20.parse(old_path), old_path)
    ox = M20.figures(m21)
    same = p["proof_sha256"] == m21["prove"]["proof_sha256"]
    best, level, mean_all, count, levels, spread, runs, samples = served(path)
    asserted = x["serving"]
    multiple = x["total"] / best
    c = rec["card"]
    print(f"== {os.path.relpath(path, ROOT)}: {c['smi']['name']}, {CPUS} CPUs ({c['cpus'].get('model', '?')}); the "
          f"card's check passed before any time was taken")
    print(f"   the full request (the lookups' inputs laid out on the {p['lay']}, {p['recounted']} domains counted "
          f"again on the CPUs): the witness {float(p['witness_s']):.3f} s, the proof {float(p['proof_s']):.3f} s, "
          f"SP1's compressed proof {x['sp1']:.3f} s: {x['total']:.3f} s (measured); the proof "
          f"{int(p['proof_bytes']):,d} bytes, {'the bytes of' if same else 'NOT the bytes of'} M21's proof (its "
          f"SHA-256), accepted natively, SP1's proof VERIFIED on the card's machine and on the laptop; the card's peak "
          f"{float(p['card_peak_MB']):,.0f} MB of {float(p['card_memory_MB']):,.0f} MB")
    print("   the witness (measured): " + "; ".join(f"{w['part']} {float(w['seconds']):.3f} s" for w in f["witness"]))
    print("   the proof by phase (measured): " + "; ".join(f"{q['phase']} {float(q['seconds']):.3f} s"
                                                         for q in f["phases"]))
    S.print_runs({k: v for k, v in runs.items() if k[0] == N})
    print(f"== b, the GPU-seconds a served reply of {N} tokens on this machine: {best:.6f} at max_num_seqs {level}, "
          f"the faster of {', '.join(str(v) for v in levels)} (derived: the mean of its timed runs, the slowest "
          f"{spread:.3f} times the fastest); {mean_all:.6f} over all {count} timed runs; the benchmark's time for an "
          f"H200 is {asserted:.6f} (asserted, not reproduced): this machine's b is {best / asserted:.3f} times it")
    print(f"-- the request on this H200, both halves measured on one machine: {x['total']:.3f} s over {best:.6f} "
          f"GPU-seconds of serving: {multiple:,.0f} times serving (derived), "
          f"{'within' if multiple <= GOAL else 'over'} the goal of {GOAL:,d}; over all {count} timed runs, "
          f"{x['total'] / mean_all:,.0f} times")
    print(f"   over the benchmark's serving time (asserted), as M21's multiple was taken: {x['multiple']:,.0f} times; "
          f"M21's run, on another machine with an H200: {ox['total']:.3f} s, {ox['multiple']:,.0f} times; this run's "
          f"time is {x['total'] / ox['total']:.3f} of M21's (derived; two machines)")
    if f["smallest"] is not None and m21["smallest"] is not None:
        print(f"   the control between the two machines: SP1's smallest compressed proof took {f['smallest']:.3f} s "
              f"here and {m21['smallest']:.3f} s on M21's machine, {f['smallest'] / m21['smallest']:.3f} times "
              f"(measured; derived). No control is needed between the two halves of this multiple: one machine")
    else:
        print("   NO CONTROL between this machine and M21's: no smallest proof on one of them")
    S.print_samples(samples)
    cards = {"H200": multiple}
    if os.path.exists(L40S_RECORD):
        g = M20.check(M20.parse(L40S_RECORD), L40S_RECORD)
        cards["L40S"] = M20.figures(g)["multiple"]
    print(f"== B's stop rule (D-025), GPT-2 124M over {LINE:,d} times serving on every card timed: "
          f"{'met' if all(m > LINE for m in cards.values()) else 'not met'} ("
          + ", ".join(f"the {w} {m:,.0f} times" for w, m in sorted(cards.items())) + ")")
    return multiple


def main(argv):
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m25_h200.py [RECORD]")
    path = argv[0] if argv else RECORD
    if argv and not os.path.exists(path):
        sys.exit(f"no record at {path}")
    if not os.path.exists(path):
        print(f"== no record yet ({os.path.relpath(path, ROOT)})")
        return 0
    report(path)
    M22.print_ledger(paths=[path])
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
