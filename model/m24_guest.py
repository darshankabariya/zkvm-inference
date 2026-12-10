#!/usr/bin/env python3
"""Milestone M24 (roadmap item 18; docs/07-stage4-build-b.md, section 13): a smaller step for SP1. The whole
request's verifier does less work in SP1's guest, with the proof's bytes unchanged: its prover gas beside M19's guest
on the same proofs, and SP1's compressed proof of its run on the cards. The figures of the record
research/runs/M24-guest.md (the exit test scripts/m19-exit-test.sh run again with the lighter guest, on the laptop),
with the cards' runs of research/runs/M22-card.md (one L40S) and research/runs/M25-card.md (one H200), which were
made with this guest.

Run: python3 -I model/m24_guest.py [RECORD]

What it checks and derives:

1. The exit test with the lighter guest, as model/m19_full.py checks M19's: the slice's and the block's guest
   programs are those of M15's and M17's records (their crates did not change); the full request at a piece of 2^25
   and M18's request at a piece of 2^22 proved, accepted natively and by the guest at every stage with exit code 0,
   the public values the claim, C and the sizes; the 47 tamper cases each refused natively and in the guest with exit
   code 1, no public values, and its file and message word for word.
2. The whole request's guest program: another file and another key than M19's.
3. The guest's prover gas on the laptop's two proofs, stage by stage, beside M19's guest on the proofs of M19's
   record: the same requests at the same pieces, and proofs of the same length with the same C. In all with the input
   rows SP1's report leaves out (derived, as model/m19_full.py adds them).
4. The guest's prover gas on the card's proof (a piece of 2^28; the proof is M20's byte for byte), from the laptop's
   section of the L40S's record, stage by stage beside M20's record: the figure with its form, one tree a lookup
   argument, and its piece, against M20's 247,129,191 PGU and D-024's line in that form.
5. SP1's compressed proof of the guest's run on each card, beside M20's and M21's with the controls (two machines
   each time): seconds, and prover gas a second of SP1's step (derived).
6. The trials of the record (lines TRIAL): the gas with each change taken out or a constant changed, measured on
   the laptop on M20's proof.

Grades: the gas and the times are measured; the sums, ratios and rates derived. No security claim: a refused tamper
case shows that this change was refused, and nothing about changes that were not tried. The gas is of SP1's executor:
it is no proving time, and a lower gas is set beside a proving time only where both were measured. Nothing here
compares the speed of two provers or of two systems. Only GPT-2 124M.
"""
import importlib.util
import os
import shlex
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..")
RECORD = os.path.join(ROOT, "research", "runs", "M24-guest.md")
CARDS = {"L40S": os.path.join(ROOT, "research", "runs", "M22-card.md"),
         "H200": os.path.join(ROOT, "research", "runs", "M25-card.md")}


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


M20 = load("m20_card")
M19, V = M20.M19, M20.V
KEYS = ((M19.FULL_T, M19.FULL_PIECE), (M19.SMALL_T, M19.SMALL_PIECE))


def stage_table(old, new, old_name, new_name):
    """Prints the gas of each stage in two runs of the guest; returns (old reported, new reported)."""
    if [g["stage"] for g in old] != [g["stage"] for g in new]:
        sys.exit("the two runs of the guest do not name the same stages")
    print(f"   | Stage | {old_name} | {new_name} | The second over the first |")
    print("   |---|---|---|---|")
    for a, b in zip(old, new):
        ga, gb = int(a["gas_of_stage"]), int(b["gas_of_stage"])
        print(f"   | {a['stage']} | {ga:,d} | {gb:,d} | {gb / ga:.3f} |")
    ta, tb = int(old[-1]["gas"]), int(new[-1]["gas"])
    print(f"   | every stage, as SP1 reports it | {ta:,d} | {tb:,d} | {tb / ta:.3f} |")
    return ta, tb


def trials(path):
    """[{what, gas, cycles}] of the record's lines `TRIAL what="..." cycles=N gas=N`."""
    out = []
    with open(path, encoding="utf-8") as f:
        for line in f:
            if line.startswith("TRIAL "):
                kv = dict(x.split("=", 1) for x in shlex.split(line)[1:])
                out.append({"what": kv["what"], "gas": int(kv["gas"]), "cycles": int(kv["cycles"])})
    return out


def report(path):
    rec, old = M19.parse(path), M19.parse(M19.DEFAULT_RECORD)
    M19.check(rec, path)
    M19.check(old, M19.DEFAULT_RECORD)
    new_p, old_p = rec["model_program"][-1], old["model_program"][-1]
    if new_p == old_p:
        sys.exit(f"{path}: the whole request's guest program is M19's: nothing changed")
    made = int(rec["tamper_total"][-1]["made"])
    print(f"== {os.path.relpath(path, ROOT)}: the exit test of the whole request with the lighter guest, on the "
          f"laptop: both requests accepted natively and by the guest at every stage with exit code 0, the public "
          f"values the claim, C and the sizes; {made} tamper cases, each refused natively and in the guest with exit "
          f"code 1, no public values, and its file and message word for word (a refused case shows that this change "
          f"was refused, and nothing about changes that were not tried); the slice's and the block's guest programs "
          f"are those of M15's and M17's records")
    print(f"   the whole request's guest program: {new_p[0]:,d} bytes, SHA-256 {new_p[1]}, verifying key {new_p[2]}; "
          f"M19's: {old_p[0]:,d} bytes, SHA-256 {old_p[1]}, verifying key {old_p[2]}")
    for key in KEYS:
        t, piece = key
        for k in ("proof_bytes",):
            if rec["mprove"][key][k] != old["mprove"][key][k]:
                sys.exit(f"{path}: the proof of {t} positions is not of the length of M19's")
        if rec["claim"][key]["C"] != old["claim"][key]["C"]:
            sys.exit(f"{path}: the request of {t} positions has another C than in M19's record")
        print(f"== the guest's prover gas on the laptop's proof of {t // 2} + {t // 2} tokens at a piece of "
              f"2^{piece} (measured, SP1's executor with gas estimation on; the proof has the length and the C of "
              f"M19's record):")
        stage_table(old["guest"][key], rec["guest"][key], "M19's guest", "This guest")
        (ra, ta), (rb, tb) = M19.guest_total(old, key), M19.guest_total(rec, key)
        print(f"   with the input rows SP1's report leaves out (derived): {ta:,.0f} PGU and {tb:,.0f} PGU, "
              f"{tb / ta:.3f}; the cycles {int(old['guest'][key][-1]['cycles']):,d} and "
              f"{int(rec['guest'][key][-1]['cycles']):,d}")
    rate = {}
    for word, card_path in CARDS.items():
        if not os.path.exists(card_path):
            print(f"== no record of the {word} yet ({os.path.relpath(card_path, ROOT)})")
            continue
        f = M20.check(M20.parse(card_path), card_path)
        ref_path = M20.RECORDS[word]
        ref = M20.check(M20.parse(ref_path), ref_path)
        if f["verify"]["vkey"] != new_p[2]:
            sys.exit(f"{card_path}: SP1's proof on the {word} is not of this guest program (its verifying key)")
        if f["prove"]["proof_sha256"] != ref["prove"]["proof_sha256"]:
            sys.exit(f"{card_path}: the tensor proof is not the one of {os.path.relpath(ref_path, ROOT)}")
        piece = int(f["prove"]["piece"])
        print(f"== the guest's prover gas on the {word}'s proof, a piece of 2^{piece}, the proof of "
              f"{os.path.relpath(ref_path, ROOT)} byte for byte (measured on the laptop):")
        stage_table(ref["stages"], f["stages"], "M19's guest", "This guest")
        (ra, ta), (rb, tb) = ref["gas"], f["gas"]
        print(f"   with the input rows SP1's report leaves out (derived): {ta:,.0f} PGU with M19's guest and "
              f"{tb:,.0f} PGU with this one, {tb / ta:.3f} of it, in the form of {M20.FORM}, at a piece of "
              f"2^{piece}: {tb / V.BANDS[0]:.2f} of D-024's line ({V.sci(V.BANDS[0])} PGU) in this form and at this "
              f"piece, where M19's guest was at {ta / V.BANDS[0]:.2f}")
        sa, sb = float(ref["sp1"]["prove_s"]), float(f["sp1"]["prove_s"])
        ca = f"{ref['smallest']:.3f} s" if ref["smallest"] is not None else "none"
        cb = f"{f['smallest']:.3f} s" if f["smallest"] is not None else "none"
        if ref["smallest"] is not None and f["smallest"] is not None:
            cb += f", {f['smallest'] / ref['smallest']:.3f} times"
        print(f"   the reported gas is {ra - rb:,.0f} PGU less with this guest; this guest's stage of the lookup arguments "
              f"is {int(f['stages'][2]['gas_of_stage']):,d} PGU (derived; measured)")
        print(f"   SP1's compressed proof of the guest's run on the {word} (measured, one proof each, two machines): "
              f"{sa:.3f} s with M19's guest ({os.path.basename(ref_path)}) and {sb:.3f} s with this one, "
              f"{sb / sa:.3f} of it; SP1's smallest proof on the two machines, the control: {ca} and {cb}; the "
              f"reported gas a second of SP1's step: {ra / sa:,.0f} PGU and {rb / sb:,.0f} PGU (derived)")
        rate[word] = (sa, sb)
    ts = trials(path)
    if ts:
        base = ts[0]
        print("== the trials on the laptop (measured: `tensor model-guest` on M20's proof, the last stage's line; "
              "each is a build of the guest with what its name says):")
        for t in ts:
            print(f"   {t['what']}: {t['gas']:,d} PGU reported, {t['cycles']:,d} cycles; {t['gas'] / base['gas']:.3f} "
                  f"of the first")
    return rate


def main(argv):
    if len(argv) > 1 or any(a.startswith("-") for a in argv):
        sys.exit("usage: python3 -I model/m24_guest.py [RECORD]")
    path = argv[0] if argv else RECORD
    if not os.path.exists(path):
        print(f"== no record yet ({os.path.relpath(path, ROOT)})")
        return 0
    report(path)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
