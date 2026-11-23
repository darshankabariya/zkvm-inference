#!/usr/bin/env python3
"""Rough cost estimates for the four designs in docs/02-designs.md.

Run: python3 -I model/designs.py [file]

These are estimates, not results, with one exception: design 2 on GPT-2 124M was run in an
executor at milestone M3, and its cycle counts are quoted here as measured. Inputs with a source
are cited in docs/06-sources.md. Baseline figures (design 1) come from model.py.

Three inputs of design 2 were guesses until milestone M3 and are now rates measured on the checked
guest of GPT-2 124M: the cycles of one multiply-accumulate of the check, the cycles of reading and
hashing the hints, and the cycles of everything that is not a matrix product, per nonlinear value.
Nothing measured is typed in here: the rates are read from the recorded run of the checked guest,
research/runs/M3-exit-test.md, through model/m3_checked.py. `file` names another run to take them
from (the output of scripts/m3-exit-test.sh, for example).

What that changes, and what it does not:
- GPT-2 124M: the design 2 figures are the run itself (measured) and the same run laid out with the
  formula below (derived).
- Llama 3.1 8B: the rates of the check and of the hints are the GPT-2 rates, used as a projection:
  the field arithmetic and the hash are the same code whatever the model. The cost per nonlinear
  value is NOT taken over: it stays the assumption of 5 to 40 instructions, because Llama's other
  operations differ (RMSNorm, SiLU, rotary embeddings, a gated MLP with an elementwise product) and
  no integer scheme has been defined for it. One extra line shows the GPT-2 figure in its place,
  labelled projected.
- The formula for design 2 has two terms it did not have before M3, because the guest that was
  built does both: hashing the weights file against the model commitment, and deriving the
  challenges. docs/02-designs.md says what that does to the figures.
"""

import importlib.util
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))

# ---- yardstick (measured by the inference-proofs benchmark, release v1.0) ----
SERVED_TOK_S_PER_H200 = 11_876          # Llama 3.1 8B
B = 512 / SERVED_TOK_S_PER_H200         # GPU-seconds per served reply

# ---- prover rates, cycles per second per GPU (docs/01-baseline.md section 3.4) ----
RATES = {
    "Airbender, 35.1 M/s (asserted, self-reported)": 35.1e6,
    "OpenVM, 19.4 M/s (asserted, vendor post)": 19.4e6,
    "SP1, 7.83 M/s (asserted, self-reported)": 7.83e6,
}
# Unit costs measured on one H100 by the tessera project (decision note of 9 Nov 2026).
TESSERA_PS = {"tree-level element": 84.6, "committed element": 134.7, "lookup": 297.0}
# PROJECTION: a VM whose cycle costs 5 committed elements and 5 lookups at those unit costs.
CEILING_RATE = 1 / ((5 * 134.7 + 5 * 297.0) * 1e-12)

# ---- ASSUMPTION (unmeasured): one nonlinear value of Llama 3.1 8B computed as ordinary RISC-V code.
# Until milestone M3 this was also the assumption for GPT-2 124M, which is why model/m2_guest.py,
# reporting what was estimated before the checked guest existed, reads it. ----
INSTR_PER_VALUE = (5, 10, 40)
RTX5090_USD_PER_HOUR = 0.602074         # ethproofs rental index, week of 16 Nov 2026 (asserted)

# ---- THE GUESSES BEFORE MILESTONE M3, replaced by measured rates (see `measured` below). They are
# kept for one purpose: model/m2_guest.py and model/m3_checked.py print what the estimate was
# before the checked guest was run. No estimate of this script uses them any more. ----
GUESS_INSTR_PER_FIELD_MAC = 15          # one multiply-accumulate of the random-projection check
GUESS_HINT_CYCLES_LLAMA = 1.5e10        # reading and hashing the claimed outputs, Llama request
GUESS_HINT_CYCLES_GPT2 = 1.0e9


def load(name):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, name + ".py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def measured(path=None):
    """The rates of the checked guest (milestone M3), from a recorded run: see
    model/m3_checked.py, `recorded_rates`, for what each is and which run it is taken from."""
    return load("m3_checked").recorded_rates(path)


def llama():
    """Counts for Llama 3.1 8B at 512 + 512 tokens. One multiply-accumulate of the check is one
    term of one of its sums, taken with both challenges."""
    d, f, h, hkv, dh, layers, vocab, t = 4096, 14336, 32, 8, 128, 32, 128256, 1024
    w_layer = 2 * d * d + 2 * d * hkv * dh + 3 * d * f
    pairs = t * (t + 1) // 2
    macs = layers * (t * w_layer + 2 * h * dh * pairs) + 512 * d * vocab
    per_tok = (2 * d + 2 * d + 2 + (3 * d + f) + (2 * d + 2 * hkv * dh + 2 * f + d)
               + 2 * (d + hkv * dh) + f + f + 2 * d)
    values = layers * (per_tok * t + 2 * h * pairs) + 512 * vocab
    weight_pass_macs = layers * w_layer + vocab * d
    per_token_macs = layers * t * ((6 * d + f) + (2 * d + 2 * hkv * dh + 2 * f + d)) + 512 * (d + vocab)
    attention_macs = 2 * layers * h * (2 * t * dh + pairs)
    hinted = 32 * 1024 * 43008 + 512 * 128256 + 32 * 32 * (1024 * 1025 // 2) + 32 * 1024 * 32 * 128
    # One pair of challenges per row of each weight matrix (the seven of a block have 43,008 rows
    # together), per position for the scores of a head and per entry of a head for its mix.
    challenge_pairs = layers * 43008 + vocab + layers * h * (t + dh)
    return {"macs": macs, "values": values, "weight_pass_macs": weight_pass_macs,
            "per_token_macs": per_token_macs, "attention_macs": attention_macs, "hinted": hinted,
            "challenge_pairs": challenge_pairs, "weights_bytes": weight_pass_macs}


def gpt2(prompt=512, reply=512):
    """GPT-2 124M for a request of `prompt` + `reply` tokens: every position goes through the twelve
    blocks, and the output head is evaluated at the `reply` positions that predict a reply token.
    The defaults are the request of the yardstick. Other scripts under model/ import this function,
    so that each count is written down once."""
    d, f, layers, vocab, h, dh = 768, 3072, 12, 50257, 12, 64
    t = prompt + reply
    w_layer = d * 3 * d + d * d + d * f + f * d
    pairs = t * (t + 1) // 2
    macs = t * layers * w_layer + 2 * layers * h * dh * pairs + reply * d * vocab
    # Multiply-accumulates of each of the seven kinds of matrix product (SPEC-0003, section 7).
    macs_by_product = {
        1: layers * t * d * 3 * d, 2: layers * h * dh * pairs, 3: layers * h * dh * pairs,
        4: layers * t * d * d, 5: layers * t * d * f, 6: layers * t * f * d, 7: reply * d * vocab,
    }
    assert sum(macs_by_product.values()) == macs
    # Values that are not a matmul inner loop, per token and block: two LayerNorms at three values
    # an entry, the outputs of the four matrix products requantised, GELU, two residual additions,
    # and the four inputs of matrix products quantised. Then two values per attention score (the
    # exponential and the normalisation) and one per logit.
    per_tok = 2 * d * 3 + 3 * d + d + f + f + d + 2 * d + (d + d + d + f)
    values = layers * (per_tok * t + 2 * h * pairs) + reply * vocab
    params = layers * w_layer + vocab * d + 1024 * d
    # Results of the matrix products: what the host hands to the guest in design 2.
    hinted = layers * t * (3 * d + d + f + d) + reply * vocab + layers * h * pairs + layers * t * h * dh
    # The check of design 2 (SPEC-0002, section 5), in multiply-accumulates, each taken with both
    # challenges. The pass over each weight matrix, once per matrix: rows x inputs.
    weight_macs_by_product = {1: layers * 3 * d * d, 4: layers * d * d, 5: layers * f * d, 6: layers * d * f,
                              7: vocab * d}
    # Per position and matrix: one term per result and one per input.
    per_token_macs_by_product = {1: layers * t * (3 * d + d), 4: layers * t * (d + d), 5: layers * t * (f + d),
                                 6: layers * t * (d + f), 7: reply * (vocab + d)}
    # Per head: the scores check and the mix check each take 2 * t * dh + pairs.
    attention_macs = 2 * layers * h * (2 * t * dh + pairs)
    # One pair of challenges per row of each weight matrix, per position for the scores of a head
    # and per entry of a head for its mix.
    challenge_pairs = layers * (3 * d + d + f + d) + vocab + layers * h * (t + dh)
    return {"macs": macs, "values": values, "params": params, "hinted": hinted,
            "macs_by_product": macs_by_product, "positions": t, "pairs": pairs,
            "values_per_position": layers * per_tok, "values_per_pair": layers * 2 * h,
            "values_per_logit": 1, "logits": reply * vocab,
            "weight_pass_macs": sum(weight_macs_by_product.values()),
            "weight_macs_by_product": weight_macs_by_product,
            "per_token_macs": sum(per_token_macs_by_product.values()),
            "per_token_macs_by_product": per_token_macs_by_product,
            "attention_macs": attention_macs, "challenge_pairs": challenge_pairs,
            "weights_bytes": layers * w_layer + vocab * d}


def guesses_gpt2(prompt=512, reply=512):
    """The design 2 estimate for GPT-2 124M as it stood before milestone M3: every multiply-
    accumulate of the check at GUESS_INSTR_PER_FIELD_MAC, the hints at GUESS_HINT_CYCLES_GPT2, no
    term for hashing the weights or for the challenges. Cycles of the parts that do not depend on
    the cost per nonlinear value."""
    g, c = gpt2(prompt, reply), GUESS_INSTR_PER_FIELD_MAC
    return {"weight_pass": g["weight_pass_macs"] * c, "per_token": g["per_token_macs"] * c,
            "attention": g["attention_macs"] * c, "hints": GUESS_HINT_CYCLES_GPT2}


def design2(counts, rates, per_value, weights_cycles=None):
    """Cycles of design 2 for a model with these counts, part by part, at the measured rates of the
    check, of the challenges and of the hints, and at `per_value` cycles per nonlinear value.
    `weights_cycles`: hashing and loading the weights file, if it was measured for this model;
    otherwise the file is priced as one int8 per weight at the rate of the hash."""
    parts = {
        "weight pass": counts["weight_pass_macs"] * rates["weight_pass"],
        "per-token sums": counts["per_token_macs"] * rates["linear_rows"],
        "attention checks": counts["attention_macs"] * rates["attention"],
        "challenges": counts["challenge_pairs"] * rates["challenge_pair"],
        "hints": counts["hinted"] * rates["hint_value"],
        "weights hash": (counts["weights_bytes"] * rates["hash_byte"] if weights_cycles is None
                         else weights_cycles),
        "nonlinear values": counts["values"] * per_value,
    }
    parts["total"] = sum(parts.values())
    return parts


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else None
    r = measured(path)
    m = llama()
    print("== budget per multiply-accumulate (Llama 3.1 8B request, %.3e MACs)" % m["macs"])
    for target in (10_000, 1_000):
        print(f"  {target:>6,d}x: {target * B / m['macs'] * 1e12:.2f} ps of GPU time per MAC")
    for name, ps in TESSERA_PS.items():
        print(f"  one {name} per MAC ({ps} ps): {m['macs'] * ps * 1e-12 / B:.2e} x")
    print(f"  two lookups per MAC: {m['macs'] * 2 * TESSERA_PS['lookup'] * 1e-12 / B:.2e} x")

    print("== rates measured on the checked guest of GPT-2 124M (milestone M3), which replace the guesses")
    print(f"  from the run of {r['prompt']} + {r['reply']} tokens in {r['source']} (measured cycles of SP1's cycle "
          f"tracker over counts that follow from the dimensions: derived, python3 -I model/m3_checked.py)")
    print(f"  one multiply-accumulate of the check, both challenges: {r['weight_pass']:.2f} cycles in the pass over a "
          f"weight matrix, {r['linear_rows']:.2f} in the per-token sums, {r['attention']:.2f} in the attention "
          f"checks; the guess was {GUESS_INSTR_PER_FIELD_MAC}")
    print(f"  one hinted value: {r['hint_value']:.2f} cycles ({r['hash_byte']:.3f} per byte of SHA-256 over 4 bytes, "
          f"and {r['take_value']:.2f} to copy it); one pair of challenges: {r['challenge_pair']:.0f} cycles")
    print(f"  everything that is not a product, per nonlinear value of GPT-2 124M: {r['per_value']:.2f} cycles; "
          f"the guess was {INSTR_PER_VALUE[0]} to {INSTR_PER_VALUE[-1]}")

    print("== design 2, guest checks matmuls (Llama 3.1 8B), cycles per request (projected: the GPT-2 rates of the "
          "check and of the hints; the cost per nonlinear value is an assumption)")
    base = design2(m, r, 0)
    print("  weight pass %.3e | per-token terms %.3e | attention %.3e | challenges %.1e | hints %.1e | "
          "weights hash %.1e | nonlinear values %.3e"
          % (base["weight pass"], base["per-token sums"], base["attention checks"], base["challenges"],
             base["hints"], base["weights hash"], m["values"]))
    print("  the nonlinear values at %d instructions each (assumed): %.1e cycles; total with them %.1e"
          % (INSTR_PER_VALUE[1], design2(m, r, INSTR_PER_VALUE[1])["nonlinear values"],
             design2(m, r, INSTR_PER_VALUE[1])["total"]))
    rates = dict(RATES)
    rates["projected VM at 2.16 ns per cycle"] = CEILING_RATE
    cases = [(f"{ipv:2d} instr/value", ipv) for ipv in INSTR_PER_VALUE]
    cases.append((f"{r['per_value']:.2f} cycles/value, the GPT-2 figure", r["per_value"]))
    for label, ipv in cases:
        one = design2(m, r, ipv)["total"]
        # A large batch shares what is paid once per proof: the pass over the weights and their hash.
        many = one - base["weight pass"] - base["weights hash"]
        for name, rate in rates.items():
            print(f"  {label} | one request {one:.2e} cycles = {one / rate / B:.2e} x "
                  f"| weight pass and weights hash shared by a large batch = {many / rate / B:.2e} x | {name}")

    print("== design 3, inner products free, nonlinear values still RISC-V code (Llama 3.1 8B)")
    for ipv in INSTR_PER_VALUE:
        for name, rate in rates.items():
            print(f"  {ipv:2d} instr/value: {ipv * m['values'] / rate / B:.2e} x | {name}")
    for name, rate in rates.items():
        print(f"  {r['per_value']:.2f} cycles/value, the GPT-2 figure (projected): "
              f"{r['per_value'] * m['values'] / rate / B:.2e} x | {name}")
    for target in (1_000, 2_000, 10_000):
        for name, rate in (("35.1 M/s", 35.1e6), ("53.5 M/s (marginal)", 53.5e6)):
            print(f"  target {target:>6,d}x at {name}: {target * B * rate / m['values']:.2f} cycles per nonlinear value")

    print("== design 4, two anchors for the nonlinear values only (Llama 3.1 8B); the matmul precompile is extra")
    low = m["values"] * (2 * TESSERA_PS["committed element"] + 3 * TESSERA_PS["lookup"]) * 1e-12
    print(f"  2 committed elements + 3 lookups per value at tessera's measured unit costs: {low:.1f} GPU-s = {low / B:.2e} x")
    sp1_s_per_cell = 1 / (7.83e6 * 49.1)          # docs/01-baseline.md section 4.2
    high = m["values"] * 2 * 9 * sp1_s_per_cell   # one read and one write through VM memory, 9 columns each (SP1)
    print(f"  each value read and written through VM memory, 9 cells per access at SP1's {sp1_s_per_cell * 1e9:.2f} ns per cell: "
          f"{high:.0f} GPU-s = {high / B:.2e} x")

    g = gpt2()
    print("== GPT-2 124M at 512 + 512 tokens (parameters %.4e, MACs %.3e, nonlinear values %.3e)"
          % (g["params"], g["macs"], g["values"]))
    usd = RTX5090_USD_PER_HOUR / 3600
    d1 = 4.875 * g["macs"]
    d1_run = r["design1_projected"]
    d2 = design2(g, r, r["per_value"], r["weights_cycles"])
    print(f"  design 1, estimate: {d1:.2e} cycles (4.875 instructions per multiply-add, the hand-unrolled int8 loop); "
          f"projected from the plain guest of milestone M2: {d1_run:.2e} cycles (python3 -I model/m2_guest.py)")
    print("  design 2 at the measured rates, in cycles: " + " | ".join(
        f"{name} {value:.3e}" for name, value in d2.items() if name != "total") + f" | total {d2['total']:.3e} (derived)")
    full = r.get("full_request")
    if full:
        print(f"  design 2, the run itself: {full['cycles']:,d} cycles and {full['gas']:,d} PGU for 512 + 512 tokens "
              f"in SP1's executor (measured), of which {full['test_aid']:,d} cycles hash the logits, a test aid that "
              f"a prover would drop: {full['cycles'] - full['test_aid']:,d} without it (derived). The formula gives "
              f"{d2['total'] / (full['cycles'] - full['test_aid']):.4f} times that")
        d2_cycles, d2_grade = full["cycles"], "measured cycles"
        print(f"  design 1 projected over design 2 measured: {d1_run / d2_cycles:.1f} times the cycles; over the "
              f"estimate of design 1: {d1 / d2_cycles:.1f} (derived)")
    else:
        d2_cycles, d2_grade = d2["total"], "projected cycles: the request of 512 + 512 tokens is not in the run file"
    print(f"  GPU time and rental cost at each published rate, at ${RTX5090_USD_PER_HOUR} per RTX 5090-hour "
          f"(projected; design 2 from the {d2_grade})")
    for name, rate in RATES.items():
        print(f"  {name}: design 1 {d1:.2e} cycles = {d1 / rate / 3600:.1f} GPU-h (${d1 / rate * usd:.2f}); "
              f"from the M2 run {d1_run:.2e} cycles = {d1_run / rate / 3600:.1f} GPU-h (${d1_run / rate * usd:.2f})")
        print(f"      design 2: {d2_cycles:.2e} cycles = {d2_cycles / rate / 60:.0f} GPU-min (${d2_cycles / rate * usd:.2f})")
    print("== hints: how many values the host hands to the guest (derived), and what they cost in the guest")
    for name, n, guess, grade in (("GPT-2 124M", g["hinted"], GUESS_HINT_CYCLES_GPT2, "derived from the measured rates"),
                                  ("Llama 3.1 8B", m["hinted"], GUESS_HINT_CYCLES_LLAMA, "projected")):
        print(f"  {name}: {n:.2e} hinted values = {n * 4 / 1e9:.2f} GB as int32; at {r['hint_value']:.2f} cycles per "
              f"value {n * r['hint_value']:.2e} cycles ({grade}); the guess before milestone M3 was {guess:.1e}")
    for ipv in (INSTR_PER_VALUE[1], r["per_value"]):
        one = design2(m, r, ipv)["total"]
        rate = RATES["Airbender, 35.1 M/s (asserted, self-reported)"]
        t = one / rate
        print(f"== Llama 3.1 8B, design 2 at {ipv:.4g} cycles per nonlinear value and 35.1 M cycles per second: "
              f"{one / rate / B:.2e} x = {t:,.0f} GPU-s = {t / 3600:.1f} GPU-h (${t * usd:.2f}) (projected)")


if __name__ == "__main__":
    main()
