#!/usr/bin/env python3
"""Milestone M27 (roadmap item 20, its second part; docs/07-stage4-build-b.md, section 14): GPT-2 124M's full
request proved on a card with the witness's cells copied to their columns a run at a time and the witness's memory
asked of the system as zeros, beside milestone M26's exit test on a card of the same kind. The figures of the
records research/runs/M27-card.md, one L40S, and research/runs/M27-h200.md, one H200, on which GPT-2 124M was then
served as in milestones M25 and M26.

Run: python3 -I model/m27_card.py [RECORD]       RECORD: the record of a run (default: research/runs/M27-card.md)

What it checks and derives, with model/m26_card.py, whose checks of a record it runs:

1. The record's exit test, as model/m20_card.py checks one: the card's check passed before any time was taken; the
   proof is M20's byte for byte (its SHA-256), accepted natively; SP1's compressed proof VERIFIED on the card's
   machine and on the laptop. The build is for the machine's own CPU and a call of the trees' permutation took
   more than one state, as in M26.
2. The exit test's time and its multiple of serving, beside M26's exit test on a card of the same kind
   (research/runs/M26-card.md for the L40S, research/runs/M26-h200.md for the H200: another machine each), with the
   two machines' control, SP1's smallest compressed proof.
3. The witness and the proof part by part, M26's exit test and this one; the parts of the witness's cells in both,
   and the time of the cells outside their parts (the whole less its longest part), which is what this milestone
   changes.
4. What is still the CPUs' alone in the exit test.
5. On the H200, the serving run of the same machine: the multiple with both halves measured on one machine, beside
   the multiple over the benchmark's asserted serving time.
6. The item as a whole: this exit test beside the one the item started from on a card of the same kind (M23's for
   the L40S, M25's for the H200: another machine each, with the control).
7. The GPU-hours of item 20, of M26's records and M27's, against its ceiling of 3.

Grades: every time is measured; the sums, the ratios and the multiples derived; the benchmark's serving time for an
H200 asserted. No security claim. Nothing here compares the speed of two provers or of two systems. The time of a
part set beside M26's is of two machines with a card of the same model: the control stands beside it. A multiple on
the L40S divides by the serving time of M12's third machine, another machine. What was served on the H200 is the
float GPT-2 124M in bfloat16 with vLLM, untuned; what was proved is the integer GPT-2 124M of SPEC-0003. A multiple
is of one request proved alone, on 512 + 512 tokens. Only GPT-2 124M.
"""
import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M26 = load("m26_card")
RECORD = os.path.join(ROOT, "research", "runs", "M27-card.md")
# M26's exit test on a card of each kind, each on another machine.
BEFORE = {"L40S": (M26.RECORD, "M26"), "H200": (M26.H200_RECORD, "M26")}


def since_the_start(path):
    """The record's exit test beside the one item 20 started from on a card of the same kind."""
    M20, M25 = M26.M20, M26.M25
    f = M20.check(M20.parse(path), path)
    x, word = M20.figures(f), f["word"]
    start_path, start_name = M26.BEFORE[word]
    g = M20.check(M20.parse(start_path), start_path)
    gx = M20.figures(g)
    which = "the serving time of M12's third machine" if word == "L40S" else "the benchmark's serving time, asserted"
    if f["smallest"] is None or g["smallest"] is None:
        control = "NO CONTROL between the two machines"
    else:
        control = (f"the control, SP1's smallest compressed proof: {f['smallest']:.3f} s here and {g['smallest']:.3f} s "
                   f"there, {f['smallest'] / g['smallest']:.3f} times")
    print(f"== item 20 as a whole, on an {word}: {start_name}'s exit test, on another machine, {gx['request']:.3f} s and "
          f"{gx['sp1']:.3f} s, {gx['total']:.3f} s; this one {x['request']:.3f} s and {x['sp1']:.3f} s, "
          f"{x['total']:.3f} s, {x['total'] / gx['total']:.3f} of it; over {which}, {gx['multiple']:,.0f} times then "
          f"and {x['multiple']:,.0f} times now (measured; derived); {control}")
    if word == "H200":
        old = M20.B.SERVING_H200_BEFORE["gpt2"]
        print(f"   over the benchmark's serving time before 9 Dec 2026, {old:.6f} GPU-seconds a reply (its run of 4 Dec "
              f"2026, in bfloat16, replaced by its run of 9 Dec 2026, in 32-bit floats, {x['serving'] / old:.3f} times "
              f"it): {gx['total'] / old:,.0f} times then and {x['total'] / old:,.0f} times now (derived)")
        both = [any(n == M25.N for n, _ in M25.S.parse(q)[0]) for q in (start_path, path)]
        if all(both):
            b0, b1 = M25.served(start_path)[0], M25.served(path)[0]
            print(f"   each over the serving time measured on its own machine: {gx['total'] / b0:,.0f} times then "
                  f"({b0:.6f} GPU-seconds a reply) and {x['total'] / b1:,.0f} times now ({b1:.6f}) (derived)")


def main(argv):
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m27_card.py [RECORD]")
    path = argv[0] if argv else RECORD
    if not os.path.exists(path):
        print(f"== no record yet ({os.path.relpath(path, ROOT)})")
        return 0
    result = M26.report(path, before=BEFORE, name="M27", trees=False)
    since_the_start(path)
    M26.stop_rule(*result)
    M26.print_ledger()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
