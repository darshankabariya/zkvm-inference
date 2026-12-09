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
6. The GPU-hours of item 20, of M26's records and M27's, against its ceiling of 3.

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


def main(argv):
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m27_card.py [RECORD]")
    path = argv[0] if argv else RECORD
    if not os.path.exists(path):
        print(f"== no record yet ({os.path.relpath(path, ROOT)})")
        return 0
    M26.stop_rule(*M26.report(path, before=BEFORE, name="M27", trees=False))
    M26.print_ledger()
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
