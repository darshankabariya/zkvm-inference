"""Fidelity report: top-token agreement of the integer model with the float reference.

Run:  python -I -m intgpt2.fidelity --weights out/gpt2-int.bin \
          --prompts tests/prompts/prompts.tokens.txt --float out/float-ref.json

Primary figure. Every prompt is fed once to each model (teacher forcing: position t sees tokens 0..t of
the prompt). A position agrees when the arg-max of the integer logits equals the arg-max of the float
logits. Reported: agreeing positions, positions, and the same per prompt.

Secondary figures. Each model also writes its own greedy reply to every prompt. Reported: prompts whose
replies are identical, reply positions holding the same token, and matched leading tokens (the length of
the common beginning of the two replies).

The weights file may be one of SPEC-0003; since milestone M10, one of SPEC-0004 (the integer Gemma 3, with the
float reference of `gemma3/floatref.py`); or since milestone M30, one of SPEC-0005 (the integer Llama 3, with the
float reference of `llama3/floatref.py`): its magic says which forward pass runs (arch.py).

Counts are what this program measures. The percentages are computed from the counts here and are derived
figures (grades: README.md).
"""

import argparse
import json
import sys

from . import arch, forward, weights
from .tokens import read_token_file


def pct(a, b):
    return f"{100.0 * a / b:.2f} %"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--weights", required=True)
    ap.add_argument("--prompts", required=True)
    ap.add_argument("--float", required=True, dest="float_ref", help="output of intgpt2.floatref")
    ap.add_argument("--json", help="also write the figures to this file")
    ap.add_argument("--fail-below", type=float, metavar="PERCENT",
                    help="exit with code 3 if the top-token agreement is below this (the M1 stop rule uses 80)")
    args = ap.parse_args()

    with open(args.float_ref, encoding="utf-8") as f:
        ref = json.load(f)
    by_id = {p["id"]: p for p in ref["prompts"]}
    n_reply = ref["reply_tokens"]
    _, _, _, model = arch.load(args.weights)      # a file of SPEC-0003 or of SPEC-0004, by its magic

    rows = []
    for ident, ids in read_token_file(args.prompts):
        r = by_id[ident]
        if r["tokens"] != len(ids):
            raise SystemExit(f"{ident}: the float reference was made from another token file")
        model.reset()
        top = forward.argmax_lowest(model.extend(ids)).tolist()
        agree = sum(1 for a, b in zip(top, r["top"]) if a == b)
        reply = forward.greedy(model, ids, n_reply)
        same = sum(1 for a, b in zip(reply, r["greedy"]) if a == b)
        lead = 0
        while lead < n_reply and reply[lead] == r["greedy"][lead]:
            lead += 1
        rows.append({"id": ident, "positions": len(ids), "agree": agree, "first_position_agrees": top[0] == r["top"][0],
                     "reply_same": same, "reply_leading": lead, "reply_identical": reply == r["greedy"]})

    n = len(rows)
    positions = sum(r["positions"] for r in rows)
    agree = sum(r["agree"] for r in rows)
    print(f"model commitment: {weights.commitment(args.weights)}")
    print(f"float reference:  {ref['what']} (torch {ref['torch']}, transformers {ref['transformers']})")
    print()
    print("prompt  positions  agree  share      reply: same tokens  leading  identical")
    for r in rows:
        print(f"{r['id']:<7} {r['positions']:>9}  {r['agree']:>5}  {pct(r['agree'], r['positions']):>9}"
              f"  {r['reply_same']:>10} of {n_reply}  {r['reply_leading']:>7}  {'yes' if r['reply_identical'] else 'no'}")
    print()
    print(f"FIDELITY top-token agreement, teacher-forced, every position: {agree} of {positions} = "
          f"{pct(agree, positions)} (counts measured, percentage derived)")
    lowest = min(rows, key=lambda r: r["agree"] / r["positions"])
    print(f"FIDELITY lowest prompt: {lowest['id']}, {lowest['agree']} of {lowest['positions']} = "
          f"{pct(lowest['agree'], lowest['positions'])}")
    first = sum(1 for r in rows if r["first_position_agrees"])
    print(f"FIDELITY first position of a prompt (one token of context): {first} of {n} agree")
    ident = sum(1 for r in rows if r["reply_identical"])
    same = sum(r["reply_same"] for r in rows)
    lead = sum(r["reply_leading"] for r in rows)
    print(f"SECONDARY greedy replies of {n_reply} tokens: {ident} of {n} prompts identical = {pct(ident, n)}")
    print(f"SECONDARY greedy replies: {same} of {n * n_reply} reply positions hold the same token = "
          f"{pct(same, n * n_reply)}")
    print(f"SECONDARY greedy replies: {lead} of {n * n_reply} matched leading tokens = {pct(lead, n * n_reply)}")
    # How often the clamps of the scheme changed a value: a diagnostic of the calibrated formats.
    print("DIAGNOSTIC values changed by a clamp, over all teacher-forced passes and greedy replies: "
          + ", ".join(f"{k} {v}" for k, v in model.clamped.items()))
    if args.json:
        with open(args.json, "w", encoding="utf-8") as f:
            json.dump({"commitment": weights.commitment(args.weights), "positions": positions, "agree": agree,
                       "reply_tokens": n_reply, "clamped": model.clamped, "prompts": rows}, f, indent=1)
            f.write("\n")
    if args.fail_below is not None:
        below = 100.0 * agree < args.fail_below * positions
        print(f"THRESHOLD {args.fail_below:g} %: top-token agreement is {'BELOW' if below else 'not below'} it")
        if below:
            sys.exit(3)


if __name__ == "__main__":
    main()
