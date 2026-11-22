#!/usr/bin/env python3
"""Rough cost estimates for the four designs in docs/02-designs.md.

Run: python3 -I model/designs.py

These are estimates, not results. They rest on assumptions that are marked
ASSUMPTION below and that nobody has measured yet. Inputs with a source are
cited in docs/06-sources.md. Baseline figures (design 1) come from model.py.
"""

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

# ---- ASSUMPTIONS (unmeasured) ----
INSTR_PER_FIELD_MAC = 15                # one multiply-accumulate of the random-projection check, ~120-bit field
INSTR_PER_VALUE = (5, 10, 40)           # one nonlinear value computed as ordinary RISC-V code
HINT_CYCLES_LLAMA = 1.5e10              # reading and hashing the claimed outputs, Llama request
HINT_CYCLES_GPT2 = 1.0e9
RTX5090_USD_PER_HOUR = 0.602074         # ethproofs rental index, week of 16 Nov 2026 (asserted)


def llama():
    d, f, h, hkv, dh, layers, vocab, t = 4096, 14336, 32, 8, 128, 32, 128256, 1024
    w_layer = 2 * d * d + 2 * d * hkv * dh + 3 * d * f
    pairs = t * (t + 1) // 2
    macs = layers * (t * w_layer + 2 * h * dh * pairs) + 512 * d * vocab
    per_tok = (2 * d + 2 * d + 2 + (3 * d + f) + (2 * d + 2 * hkv * dh + 2 * f + d)
               + 2 * (d + hkv * dh) + f + f + 2 * d)
    values = layers * (per_tok * t + 2 * h * pairs) + 512 * vocab
    c = INSTR_PER_FIELD_MAC
    weight_pass = (layers * w_layer + vocab * d) * c
    per_token = (layers * t * ((6 * d + f) + (2 * d + 2 * hkv * dh + 2 * f + d)) + 512 * (d + vocab)) * c
    attention = 2 * layers * h * (2 * t * dh + pairs) * c
    hinted = 32 * 1024 * 43008 + 512 * 128256 + 32 * 32 * (1024 * 1025 // 2) + 32 * 1024 * 32 * 128
    return {"macs": macs, "values": values, "weight_pass": weight_pass, "per_token": per_token,
            "attention": attention, "hints": HINT_CYCLES_LLAMA, "hinted": hinted}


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
    c = INSTR_PER_FIELD_MAC
    sum_io = (d + 3 * d) + (d + d) + (d + f) + (f + d)
    weight_pass = (layers * w_layer + vocab * d) * c
    per_token = (layers * t * sum_io + reply * (d + vocab)) * c
    attention = 2 * layers * h * (2 * t * dh + pairs) * c
    params = layers * w_layer + vocab * d + 1024 * d
    # Results of the matrix products: what the host hands to the guest in design 2.
    hinted = layers * t * (3 * d + d + f + d) + reply * vocab + layers * h * pairs + layers * t * h * dh
    return {"macs": macs, "values": values, "weight_pass": weight_pass, "per_token": per_token,
            "attention": attention, "hints": HINT_CYCLES_GPT2, "params": params, "hinted": hinted,
            "macs_by_product": macs_by_product, "positions": t, "pairs": pairs,
            "values_per_position": layers * per_tok, "values_per_pair": layers * 2 * h,
            "values_per_logit": 1}


def main():
    m = llama()
    print("== budget per multiply-accumulate (Llama 3.1 8B request, %.3e MACs)" % m["macs"])
    for target in (10_000, 1_000):
        print(f"  {target:>6,d}x: {target * B / m['macs'] * 1e12:.2f} ps of GPU time per MAC")
    for name, ps in TESSERA_PS.items():
        print(f"  one {name} per MAC ({ps} ps): {m['macs'] * ps * 1e-12 / B:.2e} x")
    print(f"  two lookups per MAC: {m['macs'] * 2 * TESSERA_PS['lookup'] * 1e-12 / B:.2e} x")

    print("== design 2, guest checks matmuls (Llama 3.1 8B), cycles per request")
    print("  weight pass %.3e | per-token terms %.3e | attention %.3e | hints %.1e | nonlinear values %.3e"
          % (m["weight_pass"], m["per_token"], m["attention"], m["hints"], m["values"]))
    rates = dict(RATES)
    rates["projected VM at 2.16 ns per cycle"] = CEILING_RATE
    for ipv in INSTR_PER_VALUE:
        one = m["weight_pass"] + m["per_token"] + m["attention"] + m["hints"] + ipv * m["values"]
        many = one - m["weight_pass"]
        for name, rate in rates.items():
            print(f"  {ipv:2d} instr/value | one request {one:.2e} cycles = {one / rate / B:.2e} x "
                  f"| weight pass shared by a large batch = {many / rate / B:.2e} x | {name}")

    print("== design 3, inner products free, nonlinear values still RISC-V code (Llama 3.1 8B)")
    for ipv in INSTR_PER_VALUE:
        for name, rate in rates.items():
            print(f"  {ipv:2d} instr/value: {ipv * m['values'] / rate / B:.2e} x | {name}")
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
    for name, rate in RATES.items():
        d1 = 4.875 * g["macs"]
        print(f"  {name}: design 1 {d1:.2e} cycles = {d1 / rate / 3600:.1f} GPU-h (${d1 / rate * usd:.2f})")
        for ipv in (10, 40):
            c = g["weight_pass"] + g["per_token"] + g["attention"] + g["hints"] + ipv * g["values"]
            print(f"      design 2, {ipv} instr/value: {c:.2e} cycles = {c / rate / 60:.0f} GPU-min (${c / rate * usd:.2f})")
    print("== hints: how many values the host hands to the guest (derived), and a second cost guess")
    for name, n, assumed in (("GPT-2 124M", g["hinted"], HINT_CYCLES_GPT2),
                     ("Llama 3.1 8B", m["hinted"], HINT_CYCLES_LLAMA)):
        print(f"  {name}: {n:.2e} hinted values = {n * 4 / 1e9:.2f} GB as int32; the totals above assume "
              f"{assumed:.1e} cycles for them; at 15 cycle-equivalents per value it would be {n * 15:.1e}")
    t = 1.6e5 * B
    print(f"== Llama 3.1 8B, design 2 at 1.6e5x: {t:,.0f} GPU-s = {t / 3600:.1f} GPU-h (${t * usd:.2f})")


if __name__ == "__main__":
    main()
