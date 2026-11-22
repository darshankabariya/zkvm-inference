# 02. Four designs, and what each costs

Written 20 Nov 2026. Design 1 is derived in `01-baseline.md`. **The figures for designs 2 to 4 are rough
estimates.** They are printed by `python3 -I model/designs.py` and rest on assumptions that have not been
measured on the real workload (listed at the end, with the first spike measurements of 21 Nov 2026 beside
two of them, what the integer model of 22 Nov 2026 confirmed, and a first figure from the run of design 1
on GPT-2 of the same day). Treat them as the reason to run an experiment, not as its result.

## The designs

| Design | What the guest does | Change to the zkVM prover | What changes for a new model |
|---|---|---|---|
| 1 | Runs the forward pass as ordinary RISC-V code | none | the guest program |
| 2 | Takes each matmul result as a hint and checks it with a random projection; everything else is ordinary code | none | the guest program |
| 3 | As design 2, but inner products go to one generic precompile | one precompile, added once, independent of the model | the guest program |
| 4 | Calls a fixed set of tensor precompiles (matmul, table lookup, requantise, reduce); glue stays ordinary code | a handful of precompiles, added once | the guest program, as long as the model uses covered operations; an uncovered operation still runs as ordinary code, slower |

In every design a new model also changes the weight commitment and the program identity that the verifier
checks. None of those is prover code. Every design needs an integer version of the model, as the hand-built
provers do.

## Why design 1 cannot reach 1,000 to 10,000

The budget per multiply-accumulate is fixed by the target (derived):

| Target multiple | GPU time the prover may spend per MAC |
|---|---|
| 10,000 | 57 ps |
| 1,000 | 5.7 ps |

The tessera project measured the unit costs of its own GPU prover on one H100 (decision note of 9 Nov 2026):
84.6 ps per tree-level element, 134.7 ps per committed element, 297.0 ps per lookup. Taking those as the
measured unit costs of a purpose-built GPU prover:

| If the proof does this once per MAC | Multiple (derived) |
|---|---|
| one tree-level element | 1.5 x 10^4 |
| one committed element | 2.4 x 10^4 |
| one lookup | 5.2 x 10^4 |
| two lookups (reading the two operands) | 1.0 x 10^5 |

A proof that follows the instruction stream does far more than this per MAC (about 240 committed cells in
SP1). So no improvement to the VM brings design 1 into range: the cost is per MAC and there are 7.5 x 10^12
of them. The hand-built provers are in range because they do no per-MAC work at all.

## Design 2: check, do not compute

For `Y = X W^T` with `X` of T rows (tokens), the guest receives `Y` as a hint, derives a random vector `r`
from a hash, and checks `Y r = X (W^T r)`. The cost is one pass over the weights per proof, plus terms linear
in T, instead of T passes. Draft specification: `specs/SPEC-0002-checked-matmul.md`.

Cycles for one Llama 3.1 8B request (estimates):

| Term | Cycles |
|---|---|
| Weight pass, once per proof | 1.13 x 10^11 |
| Per-token terms of the check | 4.1 x 10^10 |
| Attention products, checked the same way | 2.4 x 10^10 |
| Reading and hashing the hints | 1.5 x 10^10 (assumed) |
| 5.5 x 10^9 nonlinear values as ordinary code, at 10 instructions each | 5.5 x 10^10 |
| **Total** | **2.5 x 10^11** (against 3.7 x 10^13 for design 1) |

| Rate used | Multiple, one request | Multiple when a large batch shares the weight pass |
|---|---|---|
| Airbender, 35.1 M cycles/s | 1.5 x 10^5 to 2.7 x 10^5 | 7 x 10^4 to 2.0 x 10^5 |
| OpenVM, 19.4 M | 2.6 x 10^5 to 4.9 x 10^5 | 1.3 x 10^5 to 3.6 x 10^5 |
| SP1, 7.83 M | 6.5 x 10^5 to 1.2 x 10^6 | 3.2 x 10^5 to 8.9 x 10^5 |

The ranges span 5 to 40 instructions per nonlinear value. Summary: about 10^5 at today's best published
single-GPU rate, a factor of 100 to 300 below design 1, with no change to any prover.

Design 2 also inherits every zkVM speed-up without further work.

## Design 3: one generic precompile for inner products

If inner products cost nothing and the nonlinear values stay ordinary code:

| Instructions per nonlinear value | Airbender, 35.1 M | OpenVM, 19.4 M | SP1, 7.83 M |
|---|---|---|---|
| 5 | 1.8 x 10^4 | 3.3 x 10^4 | 8.2 x 10^4 |
| 10 | 3.6 x 10^4 | 6.6 x 10^4 | 1.6 x 10^5 |
| 40 | 1.5 x 10^5 | 2.6 x 10^5 | 6.5 x 10^5 |

This is a lower bound for design 3, since the precompile itself is not free. Against design 2 it buys a
factor of 3 to 5: once the matmuls are checked rather than computed, the nonlinear values dominate both.

How many cycles the nonlinear values may take at a given target (derived):

| Target | Cycles available per nonlinear value (35.1 M to 53.5 M cycles/s) |
|---|---|
| 1,000 | 0.28 to 0.42 |
| 2,000 | 0.55 to 0.84 |
| 10,000 | 2.8 to 4.2 |

So at 1,000 to 2,000 no nonlinear value can be ordinary code. At 10,000 the budget is a few cycles per value,
close to but below what hand-tuned code needs.

## Design 4: tensor precompiles

Two anchors for the nonlinear values alone (derived; the matmul precompile comes on top):

| Anchor | GPU-seconds per request | Multiple |
|---|---|---|
| 2 committed elements and 3 lookups per value at tessera's measured unit costs | 6.4 | 1.5 x 10^2 |
| Each value read and written through VM memory, 9 cells per access at SP1's 2.6 ns per cell | 258 | 6 x 10^3 |

The gap between the two is the design question for this route: whether tensors live in the VM's memory, where
every element pays the VM's memory check, or in a separate tensor store that the VM only refers to. With the
weight opening and the matmul argument added, "10^3 to 10^4 class" is the honest summary. For scale, one
hand-built prover of this proof style is measured at 1,317 on a different model.

What design 4 keeps that an operation-library prover does not: an operation with no precompile still works
as ordinary code. A new architecture is slower until its operation is added, never blocked.

## What a faster VM would do (projection)

A VM whose cycle costs 5 committed elements and 5 lookups at tessera's measured unit costs would take 2.16 ns
per cycle, 13 times faster than the best self-reported rate today. Nothing like it exists. At that rate:

| Design | Multiple |
|---|---|
| 2, one request | 1.1 x 10^4 to 2.1 x 10^4 |
| 2, large batch | 5 x 10^3 to 1.5 x 10^4 |
| 3 (lower bound) | 1.4 x 10^3 to 1.1 x 10^4 |

## A small first target: GPT-2 124M

Same request shape (512 + 512 tokens). Estimates; rental price US$0.60 per RTX 5090-hour (ethproofs index,
week of 16 Nov 2026, asserted). The dollar figures assume that an RTX 5090 can be used as rented. That is
open: NVIDIA's driver licence limits GeForce drivers to hardware the user owns, outside data centres
(`05-open-questions.md`, Q18). No price was collected for another card.

| Rate used | Design 1 | Design 2 |
|---|---|---|
| Airbender, 35.1 M | 4.5 GPU-hours ($2.70) | 6 to 12 GPU-minutes ($0.06 to $0.12) |
| OpenVM, 19.4 M | 8.1 GPU-hours ($4.89) | 11 to 22 GPU-minutes ($0.11 to $0.22) |
| SP1, 7.83 M | 20 GPU-hours ($12.12) | 27 to 55 GPU-minutes ($0.27 to $0.56) |

The design 1 column prices 4.875 instructions per multiply-accumulate, the hand-unrolled int8 kernel of
`01-baseline.md`, and nothing else: 5.67 x 10^11 cycles (estimate). Milestone M2 of the build ran design 1
for the integer GPT-2 124M in SP1's executor on a request of 16 + 16 tokens, on 22 Nov 2026:
24,147,804,228 cycles (measured), 7.021 per multiply-accumulate inside the matrix products and 7.219 over
the whole run (derived). Projected to 512 + 512 tokens that is 8.60 x 10^11 cycles, 1.52 times the estimate,
or 30.5 GPU-hours ($18.37) at the SP1 rate of the table (projected, `python3 -I model/m2_guest.py`; the run
is `../research/runs/M2-exit-test.md`). The difference is the kernel: the guest runs the loop as the
compiler left it, 7 instructions, with activations of up to 14 bits in 32-bit words; the unrolled kernel
was not built (`01-baseline.md`, section 5). The table and `model/designs.py` are unchanged: the run
measures another kernel on other operands than the estimate assumes. The request of 512 + 512 tokens was
not run in design 1: at the measured executor speed it would take over two hours.

For Llama 3.1 8B, design 2 at a multiple of 1.6 x 10^5 is about 1.9 GPU-hours per reply ($1.15), with one
layer per proof because most of these zkVMs cannot hold the whole model.

Compute is therefore not the obstacle. Engineering is: an integer version of the model with a fidelity
check, the guest library, fitting each zkVM's memory and proof-size limits, a verifier package, negative
tests, and a written security argument. The first of these exists since 22 Nov 2026, for GPT-2 124M
(`../specs/SPEC-0003-integer-gpt2.md`, a draft). Of the second, a guest that computes the whole forward
pass itself (design 1) exists since the same day and gives the native integers bit for bit in SP1's
executor; the part that makes it design 2, the check of a matrix product, does not exist. Nor do the
others.

## Why integers

All four designs prove an integer version of the model.

- None of the six zkVMs proves floating-point instructions natively. Where floats are supported they are
  emulated in software; RISC Zero's documentation gives 60 to 140 cycles per basic floating-point operation.
- The check of design 2 needs exact arithmetic. Floating-point rounding depends on the order of additions, so
  an honest result would fail it. A June 2026 paper on training verification gives the same reason for
  sampling entries instead (`03-prior-art.md`).

The cost is fidelity: the integer model's replies differ somewhat from the original's. That difference is
measured and reported, not hidden. For GPT-2 124M it was measured on 22 Nov 2026: the integer model has
the float model's top token at 1,050 of 1,070 positions of 20 short prompts, 98.13 % (counts measured,
percentage derived). A first version, with every matrix as int8 with one scale per row, had 79.91 %. What
the figure covers and what it does not: `05-open-questions.md`, "What milestone M1 measured".

## From design 2 to design 3

Design 3 is design 2 with one routine replaced: the inner product written as a loop becomes a call to a
precompile. The integer model, the hints, the challenge derivation, the check logic, the verifier and the
tests are unchanged. Three things do change:

1. A zkVM with the precompile is needed: written, and either accepted upstream or run as a fork. In SP1 a
   precompile is compiled into the machine and changes its verifying key. OpenVM's extension mechanism adds
   one without a fork, but OpenVM is 32-bit today, which makes the check's arithmetic dearer.
2. The precompile must do field arithmetic, not only int8 products, because the check multiplies by random
   numbers of about 120 bits. That is closer to the modular-arithmetic precompiles zkVMs already ship. This
   is reasoning, not something checked against any zkVM's code.
3. The security statement then also depends on the new circuit.

Design 2 measures what share of its cycles are inner products. A small share means the precompile buys
little; a large share is the evidence a proposal to a zkVM team would need.

## Against the provers on the benchmark

The benchmark lists two hand-built systems, both measured by it: 62,160 on Llama 3.1 8B, and 1,317 on Llama 4
Maverick, a different and larger model.

| | Multiple | Note |
|---|---|---|
| Design 2 | 1.5 x 10^5 to 2.7 x 10^5 at the fastest published zkVM rate | rough estimate; a few times above the measured figure for the same model |
| Design 3 | 1.8 x 10^4 to 1.5 x 10^5 at the same rate | rough estimate and a lower bound; overlaps that figure |
| Design 4 | 10^3 to 10^4 class | least certain |

Neither design 2 nor design 3 is a cheaper way to prove one fixed model. What they offer is one prover for any
model. Any public statement should say that in those words.

## Assumptions behind the estimates

| Assumption | Value used | How to replace it with a measurement |
|---|---|---|
| Instructions per field multiply-accumulate in the check, at about 120-bit soundness | 15 | compile the check loop for RISC-V and count, as in `model/kernels/`. A first spike in SP1's executor measured 11 cycles for one int8 x field product in the field 2^61 - 1 and 19 for the two products the planned two-challenge check needs (`05-open-questions.md`, "What milestone M0 measured"); the value used here is unchanged until M3 |
| Instructions per nonlinear value | 5, 10, 40 | compile real requantise, table-lookup and norm loops and count. A first figure from the run of design 1 on GPT-2 (milestone M2, 16 + 16 tokens): 19.77 cycles per nonlinear value, taking every cycle outside the matrix products, the hashing and the loading of the weights (derived; `05-open-questions.md`, "What milestone M2 measured"). Projected to 512 + 512 tokens, each part of the forward pass scaled by what it grows with, the same cycles are 20.1 per nonlinear value, and in the design 2 estimate for GPT-2 that gives 1.72 x 10^10 cycles, between the 1.28 x 10^10 and 2.60 x 10^10 of the cases 10 and 40 (projected). The values used here are unchanged until M3 measures the checked guest |
| Cost of reading and hashing hints | 1.5 x 10^10 cycles for the Llama request, 10^9 for GPT-2; probably low by 2 to 3 times (`05-open-questions.md`, Q3) | run a guest in a zkVM executor and read its cycle counter. The M0 spike gave 3.41 cycles per byte for SHA-256 in SP1 (derived from a measured run), which projects to 2.9 x 10^10 and 2.7 x 10^9 cycles, and found that in SP1's prover gas the same hashing costs 3.72 PGU per cycle, against 1.07 for a plain summing loop (derived; same section of `05`); the values used here are unchanged until M3 |
| Published prover rates carry over to these loops | yes | prove a slice on a rented GPU |
| A large batch can share one weight pass | yes | write out the soundness argument for a shared challenge |
| Which products are hinted, and how many values that is | the four matrices of each block, the attention scores, the attention weights times values, and the head on reply positions: 1.96 x 10^8 values for GPT-2 | confirmed for GPT-2 by the integer scheme of 22 Nov 2026: `../specs/SPEC-0003-integer-gpt2.md`, section 7, has this list, 195,674,624 values, each within int32 (derived, `model/m1_products.py`). The operands are wider than int8: activations up to 14 bits |
