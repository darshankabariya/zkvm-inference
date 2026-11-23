#!/usr/bin/env python3
"""Cost model for proving a Llama 3.1 8B forward pass inside a RISC-V zkVM.

Run: python3 -I model/model.py

Every input below is copied from a cited source and carries a grade
(measured, derived, projected, asserted). Everything printed is derived from
those inputs by the arithmetic in this file. The sources and their dates are
in docs/01-baseline.md and docs/06-sources.md.
"""

# --------------------------------------------------------------------------
# 1. Model shape. Source: config.json of the public mirror
#    unsloth/Meta-Llama-3.1-8B-Instruct, revision a2856192 (read 20 Nov 2026).
# --------------------------------------------------------------------------
D = 4096          # hidden size
F = 14336         # MLP intermediate size
H = 32            # attention heads
H_KV = 8          # key/value heads (grouped-query attention)
D_H = 128         # head dimension
LAYERS = 32
VOCAB = 128256
PARAMS_PUBLISHED = 8_030_261_248   # safetensors total on the mirror's API

# --------------------------------------------------------------------------
# 2. Yardstick. Source: inferenceproofs.ai/checks (Figures) and front page,
#    release v1.0, runs to 2026-11-16, read 20 Nov 2026.
# --------------------------------------------------------------------------
PROMPT_TOKENS = 512
REPLY_TOKENS = 512
SERVED_TOK_S_PER_H200 = 11_876     # measured by the benchmark, Llama 3.1 8B
SASH_MULTIPLE = 62_160             # measured by the benchmark
FLASHPROVE_MULTIPLE = 1_317        # measured by the benchmark (Llama 4 Maverick, another model)

# --------------------------------------------------------------------------
# 3. Instructions per multiply-accumulate (MAC). Measured here: static count
#    of the hot loop in rustc 1.99.0 output (kernels/*.s). Each entry is
#    (instructions per MAC, {opcode class: count per MAC}).
# --------------------------------------------------------------------------
KERNELS = {
    "plain loop (rv32im, rv64im)": (7 / 1, {"load_byte": 2, "mul": 1, "add": 1, "addi": 2, "branch": 1}),
    "unrolled by 8 (rv32im, rv64im)": (39 / 8, {"load_byte": 2, "mul": 1, "add": 1,
                                                "addi": 5 / 8, "branch": 2 / 8}),
    "packed 3 per word (rv64im only)": (39 / 24, {"load_word": 16 / 24, "mul": 8 / 24, "add": 8 / 24,
                                                  "addi": 3 / 24, "shift": 1 / 24, "and": 1 / 24,
                                                  "branch": 2 / 24}),
}
# Instructions for everything that is not a matmul inner loop (norms, requantise,
# rotary embedding, exp, SiLU, residual adds, loop set-up). ASSUMPTION, not
# measured: 40 instructions per elementwise value. docs/01-baseline.md section 2.3 shows
# the result is insensitive to it.
INSTR_PER_ELEMENTWISE = 40


def layer_counts(tokens: int) -> dict:
    """Operation counts for one decoder layer over `tokens` positions (causal, KV cache)."""
    linear = {
        "q_proj": D * D, "k_proj": D * H_KV * D_H, "v_proj": D * H_KV * D_H, "o_proj": D * D,
        "gate_proj": D * F, "up_proj": D * F, "down_proj": F * D,
    }
    weight_macs_per_token = sum(linear.values())
    pairs = tokens * (tokens + 1) // 2                 # (query, key) pairs with key <= query
    attn_macs = 2 * H * D_H * pairs                    # scores QK^T and the weighted sum of values
    elementwise_per_token = (
        2 * D + 2 * D + 2                              # two RMSNorms: squares, scaling, one rsqrt each
        + (3 * D + F)                                  # quantise the four distinct matmul inputs to int8
        + (2 * D + 2 * H_KV * D_H + 2 * F + D)         # rescale the seven matmul outputs
        + 2 * (D + H_KV * D_H)                         # rotary embedding on q and k
        + F + F                                        # SiLU and the gate*up product
        + 2 * D                                        # two residual additions
    )
    softmax = 2 * H * pairs                            # one exp and one normalisation per attention score
    return {
        "linear": linear,
        "weight_macs_per_token": weight_macs_per_token,
        "weight_macs": weight_macs_per_token * tokens,
        "attn_macs": attn_macs,
        "macs": weight_macs_per_token * tokens + attn_macs,
        "elementwise": elementwise_per_token * tokens + softmax,
        "weight_bytes": weight_macs_per_token,         # int8: one byte per weight
    }


def request_counts() -> dict:
    tokens = PROMPT_TOKENS + REPLY_TOKENS
    lay = layer_counts(tokens)
    head_macs = REPLY_TOKENS * D * VOCAB               # logits only where a reply token is checked
    return {
        "tokens": tokens,
        "layer": lay,
        "head_macs": head_macs,
        "macs": LAYERS * lay["macs"] + head_macs,
        "elementwise": LAYERS * lay["elementwise"] + REPLY_TOKENS * VOCAB,   # + argmax compares
    }


# --------------------------------------------------------------------------
# 4. Per-zkVM inputs for steps (c) and (d). Each rate is (label, cycles per
#    second per GPU, grade). Sources, quotes and dates: docs/01-baseline.md section 3.
#    "kernels" lists what the ISA allows: the packed kernel needs 64-bit words.
# --------------------------------------------------------------------------
PLAIN, UNROLLED, PACKED = list(KERNELS)
ZKVMS = [
    {
        "name": "ZKsync Airbender", "isa": "rv32im", "kernels": [PLAIN, UNROLLED],
        "rates": [
            ("ethproofs, 1x RTX 5090, Ethereum blocks, end to end, self-reported, 20 Nov 2026", 35.1e6, "asserted"),
            ("same data, marginal rate of a straight-line fit", 53.5e6, "derived"),
            ("vendor post, 1x H100, fibonacci, end to end with recursion, 24 Jun 2025", 8.5e6, "asserted"),
        ],
    },
    {
        "name": "OpenVM 2.x", "isa": "rv32im", "kernels": [PLAIN, UNROLLED],
        "rates": [
            ("vendor post, 1x RTX 5090, CoreMark, 2.0 beta, 15 Apr 2026", 19.4e6, "asserted"),
            ("project CI, 1x RTX PRO 4500, fibonacci, v2.1.0, app proof only", 7.22e6, "asserted"),
            ("project CI, 1x RTX PRO 4500, Ethereum block, v2.1.0, to one STARK", 5.68e6, "asserted"),
        ],
    },
    {
        "name": "SP1 6.x (Hypercube)", "isa": "rv64im", "kernels": [PLAIN, UNROLLED, PACKED],
        "rates": [
            ("ethproofs, 2x RTX 5090, Ethereum blocks, end to end, self-reported, 20 Nov 2026", 7.83e6, "asserted"),
            ("same data, marginal rate of a straight-line fit", 10.6e6, "derived"),
            ("vendor PR 2871, 1x RTX 4090, Ethereum block, core proof only, Jul 2026", 6.73e6, "asserted"),
        ],
    },
    {
        "name": "ZisK 1.4.0-alpha", "isa": "rv64ima", "kernels": [PLAIN, UNROLLED, PACKED],
        "rates": [
            ("ethproofs, 2x RTX 5090, Ethereum blocks, end to end, self-reported, 20 Nov 2026", 6.72e6, "asserted"),
            ("same data, marginal rate of a straight-line fit", 15.8e6, "derived"),
            ("Ethereum Foundation run, 1x L40S, v0.14.0, worst-case blocks, Dec 2025", 3.60e6, "measured by a third party"),
        ],
    },
    {
        "name": "RISC Zero 3.x", "isa": "rv32im", "kernels": [PLAIN, UNROLLED],
        "rates": [
            ("Ethereum Foundation run, 8x RTX 5090 (per GPU), v3.0.4, Dec 2025", 9.211e6 / 8, "measured by a third party"),
            ("Ethereum Foundation run, 1x L40S, v3.0.1, Aug to Sep 2025", 0.903e6, "measured by a third party"),
        ],
    },
]

# SP1 publishes its own cost table: main-trace columns and constraints per row
# (crates/core/executor/src/artifacts/rv64im_costs.json and rv64im_complexity.json
# at commit 0cd151a), and prover gas = (3 * cells + constraints) / 191.
SP1_COLS = {"LoadByte": 47, "LoadDouble": 39, "Mul": 82, "Add": 33, "Addw": 36, "Addi": 30,
            "Branch": 45, "ShiftRight": 69, "Bitwise": 51}
SP1_CONSTRAINTS = {"LoadByte": 32, "LoadDouble": 24, "Mul": 61, "Add": 16, "Addw": 21, "Addi": 15,
                   "Branch": 49, "ShiftRight": 78, "Bitwise": 20}
# Rows per MAC of each kernel as SP1 chips, read off the emitted rv64 assembly.
SP1_ROWS = {
    PLAIN: {"LoadByte": 2, "Mul": 1, "Addw": 1, "Addi": 2, "Branch": 1},
    UNROLLED: {"LoadByte": 2, "Mul": 1, "Add": 7 / 8, "Addw": 1 / 8, "Addi": 5 / 8, "Branch": 2 / 8},
    PACKED: {"LoadDouble": 16 / 24, "Mul": 8 / 24, "Add": 8 / 24, "ShiftRight": 1 / 24, "Bitwise": 1 / 24,
             "Addi": 3 / 24, "Branch": 2 / 24},
}
# Column classes of the SP1 rows used by the unrolled kernel (struct fields at 0cd151a):
# state = CPUState (6); registers = RTypeReader (22) or ITypeReader (19);
# data memory = MemoryAccessCols (9) + AddressOperation (4) + byte selection (8) + loaded word (4);
# width = MulOperation (45) + result word (4) + selectors (5); the rest is result words and compare logic.
SP1_CLASSES = {
    "LoadByte": {"state": 6, "registers": 19, "data memory": 22},
    "Mul": {"state": 6, "registers": 22, "multiplier width": 54},
    "Add": {"state": 6, "registers": 22, "other": 5},
    "Addw": {"state": 6, "registers": 22, "other": 8},
    "Addi": {"state": 6, "registers": 19, "other": 5},
    "Branch": {"state": 6, "registers": 19, "other": 20},
}

# Other per-instruction widths used in the note (cells per row).
OPENVM_COLS = {"lb": 36, "mul": 31, "add": 36, "addi": 36, "bne": 26}            # main columns, df4e8c5c
ZISK_COST = {"lb_input": 171, "lb_ram": 153, "ld_input": 91, "mul": 159, "add": 83,
             "bne": 117, "srli": 117, "and": 117}                                 # ziskemu cost units, 8fb64a9
AIRBENDER_COLS = {"lb": 50 + 30 + 88, "lw": 31 + 30 + 80, "mul": 52 + 26 + 104,
                  "add": 31 + 26 + 72, "branch": 39 + 26 + 88}                    # witness+memory+stage 2, 0decdcd
RISC0_COLS = 315                                                                   # every row, 5e1be36

NATIVE_EXEC_HZ = 3.8e9   # OpenVM's stated ahead-of-time execution speed (asserted, 29 Jan 2026)


def fmt(x: float) -> str:
    return f"{x:,.0f}" if abs(x) < 1e7 else f"{x:.3e}"


def cycles(kernel: str, macs: float, elementwise: float) -> float:
    return KERNELS[kernel][0] * macs + INSTR_PER_ELEMENTWISE * elementwise


def main() -> None:
    params = LAYERS * layer_counts(1)["weight_macs_per_token"] + 2 * VOCAB * D + (2 * LAYERS + 1) * D
    assert params == PARAMS_PUBLISHED, params
    req = request_counts()
    lay = req["layer"]
    b = REPLY_TOKENS / SERVED_TOK_S_PER_H200

    print("== (a) operation count, one layer, 1,024 tokens")
    for k, v in lay["linear"].items():
        print(f"  {k:10s} {v:>12,d} MACs per token")
    print(f"  weight MACs per token and layer     {lay['weight_macs_per_token']:,d}")
    print(f"  weight MACs, 1,024 tokens           {fmt(lay['weight_macs'])}")
    print(f"  attention MACs, 1,024 tokens        {fmt(lay['attn_macs'])} "
          f"({100 * lay['attn_macs'] / lay['macs']:.2f} % of the layer)")
    print(f"  MACs, one layer                     {fmt(lay['macs'])}")
    print(f"  elementwise values, one layer       {fmt(lay['elementwise'])} "
          f"(1 per {lay['macs'] / lay['elementwise']:,.0f} MACs)")
    print(f"  weight bytes read per token         {lay['weight_bytes']:,d}")
    print(f"  parameters (check)                  {params:,d}")
    print("== whole request (512 + 512)")
    print(f"  MACs, 32 layers                     {fmt(LAYERS * lay['macs'])}")
    print(f"  MACs, output head at 512 positions  {fmt(req['head_macs'])}")
    print(f"  MACs, request                       {fmt(req['macs'])}")
    print("== yardstick")
    print(f"  b = 512 / {SERVED_TOK_S_PER_H200:,d} = {b:.5f} GPU-seconds per served reply")
    print(f"  served MACs per second per H200     {fmt(req['macs'] / b)}")
    print(f"  served seconds per MAC              {b / req['macs']:.3e}")

    print("== (b) cycles")
    for name, (ipm, _mix) in KERNELS.items():
        other_layer = INSTR_PER_ELEMENTWISE * lay["elementwise"]
        cyc_layer = cycles(name, lay["macs"], lay["elementwise"])
        cyc_req = cycles(name, req["macs"], req["elementwise"])
        print(f"  {name:34s} {ipm:5.3f} instr/MAC | layer {cyc_layer:.3e} "
              f"(non-matmul {100 * other_layer / cyc_layer:.2f} %) | request {cyc_req:.3e}")

    print("== (c) cells per MAC where the project publishes row widths")
    for k in KERNELS:
        cells = sum(SP1_COLS[c] * n for c, n in SP1_ROWS[k].items())
        cons = sum(SP1_CONSTRAINTS[c] * n for c, n in SP1_ROWS[k].items())
        rows = sum(SP1_ROWS[k].values())
        print(f"  SP1 {k:34s} {cells:6.1f} cells/MAC, {cells / rows:5.1f} cells/row, "
              f"{(3 * cells + cons) / 191:5.3f} gas/MAC, {(3 * cells + cons) / 191 / rows:5.3f} gas/row | "
              f"the MACs of the request: {(3 * cells + cons) / 191 * req['macs']:.1e} gas")
    cls = {}
    for chip, n in SP1_ROWS[UNROLLED].items():
        for name, w in SP1_CLASSES[chip].items():
            cls[name] = cls.get(name, 0) + w * n
    tot = sum(cls.values())
    print("  SP1 unrolled kernel, cells per MAC by class: " +
          ", ".join(f"{k} {v:.1f} ({100 * v / tot:.0f} %)" for k, v in sorted(cls.items(), key=lambda kv: -kv[1])) +
          f" | total {tot:.1f}")
    ov = 2 * OPENVM_COLS["lb"] + OPENVM_COLS["mul"] + OPENVM_COLS["add"] + 5 / 8 * OPENVM_COLS["addi"] + 2 / 8 * OPENVM_COLS["bne"]
    print(f"  OpenVM unrolled: {ov:.1f} main cells/MAC, {ov / KERNELS[UNROLLED][0]:.1f} per instruction "
          f"(fibonacci CI run: 480,120,794 / 12,000,265 = {480120794 / 12000265:.1f})")
    r0 = RISC0_COLS * KERNELS[UNROLLED][0]
    print(f"  RISC Zero unrolled: {r0:.0f} cells/MAC ({RISC0_COLS} per row, every row)")
    ab = 2 * AIRBENDER_COLS["lb"] + AIRBENDER_COLS["mul"] + AIRBENDER_COLS["add"] * (1 + 5 / 8) + 2 / 8 * AIRBENDER_COLS["branch"]
    print(f"  Airbender unrolled: {ab:.0f} cells/MAC, {ab / KERNELS[UNROLLED][0]:.0f} per row "
          f"(add row {AIRBENDER_COLS['add']}, branch row {AIRBENDER_COLS['branch']})")
    zu = ZISK_COST["lb_input"] + ZISK_COST["lb_ram"] + ZISK_COST["mul"] + ZISK_COST["add"] * (1 + 5 / 8) + 2 / 8 * ZISK_COST["bne"]
    zp = (16 * ZISK_COST["ld_input"] + 8 * ZISK_COST["mul"] + 11 * ZISK_COST["add"] + ZISK_COST["srli"]
          + ZISK_COST["and"] + 2 * ZISK_COST["bne"]) / 24
    print(f"  ZisK cost units per MAC: unrolled {zu:.0f} ({zu / KERNELS[UNROLLED][0]:.0f} per step), "
          f"packed {zp:.0f} ({zp / KERNELS[PACKED][0]:.0f} per step)")

    print("== memory boundary cost per weight byte, when every shard or segment sees fresh weights")
    sp1_word = 20 + 2 * 241
    print(f"  SP1: {sp1_word} cells per 8-byte word per shard = {sp1_word / 8:.2f} per byte "
          f"(+{100 * sp1_word / 8 / 239.4:.0f} % on the unrolled kernel; packed stores 3 weights per word: "
          f"+{100 * sp1_word / 3 / 76.8:.0f} %)")
    print(f"  OpenVM: 708 cells per 8-byte leaf per segment = {708 / 8:.1f} per byte (+{100 * 708 / 8 / ov:.0f} %)")
    r0_rows = (322 + 13) / 1024
    print(f"  RISC Zero: 322 + 13 rows per 1 KiB page per segment = {r0_rows:.3f} rows per byte "
          f"(+{100 * r0_rows / KERNELS[UNROLLED][0]:.1f} %)")

    print("== (d) prove time and multiple")
    print(f"  {'zkVM':20s} {'kernel':32s} {'rate M/s':>8s} {'layer GPU-h':>11s} {'request GPU-s':>13s} "
          f"{'GPU-days':>8s} {'multiple':>9s}  rate basis (grade)")
    for z in ZKVMS:
        for k in z["kernels"]:
            if k == PLAIN:
                continue
            for label, rate, grade in z["rates"]:
                t_layer = cycles(k, lay["macs"], lay["elementwise"]) / rate
                t_req = cycles(k, req["macs"], req["elementwise"]) / rate
                print(f"  {z['name']:20s} {k:32s} {rate / 1e6:8.2f} {t_layer / 3600:11.1f} {t_req:13.3e} "
                      f"{t_req / 86400:8.1f} {t_req / b:9.2e}  {label} ({grade})")
    print("  Jolt: no entry. No CUDA prover in the repository; one proof holds at most 2^31 rows.")

    print("== the same multiple as two factors (OpenVM figures, both asserted by the vendor)")
    cyc = cycles(UNROLLED, req["macs"], req["elementwise"])
    t_exec = cyc / NATIVE_EXEC_HZ
    print(f"  execute only: {cyc:.3e} instructions / {NATIVE_EXEC_HZ:.1e} per s = {t_exec:,.0f} CPU-seconds "
          f"= {t_exec / b:.2e} x the served reply")
    print(f"  prove over execute: {NATIVE_EXEC_HZ:.1e} / 19.4e6 = {NATIVE_EXEC_HZ / 19.4e6:.0f}")
    print(f"  product: {t_exec / b * NATIVE_EXEC_HZ / 19.4e6:.2e}")

    print("== against the hand-built provers (measured by the benchmark)")
    print(f"  SASH {SASH_MULTIPLE:,d}x (same model); FlashProve {FLASHPROVE_MULTIPLE:,d}x (Llama 4 Maverick, another model)")
    print(f"  MACs per value: {lay['macs'] / lay['elementwise']:,.0f} (this note's count); "
          f"{lay['weight_macs_per_token'] / (7 * D + 4 * H_KV * D_H + 4 * F):,.0f} (stele's N_act = "
          f"{7 * D + 4 * H_KV * D_H + 4 * F:,d} per token and layer)")


if __name__ == "__main__":
    main()
