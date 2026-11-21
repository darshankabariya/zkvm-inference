# 04. Which zkVM first, and why SP1 is proposed

Written 21 Nov 2026. A reasoned proposal, not a measurement. Every fact in the table is taken from
`01-baseline.md` section 3 and the evidence files; the judgement is ours. The choice is confirmed or replaced
at milestone M0 of `plan/BUILD-PLAN.md`.

## Short answer

SP1 is proposed because it has the least friction for design 2, not because it is the fastest. It is the
only one of the six that is 64-bit, can address a whole model, has no stated limit on the length of one
execution, publishes its own cost model, and has a CUDA prover. One thing is unchecked: the licence of its
GPU prover.

## What design 2 needs from a zkVM

| Need | Why it matters for design 2 |
|---|---|
| 64-bit registers | The check multiplies by random numbers in a 61-bit field. On a 64-bit machine that is a few instructions per product; on a 32-bit machine several times more. |
| Enough guest memory | GPT-2's weights are 124 MB, and every matmul result arrives as a hint. Larger models need far more. |
| A long single execution | Design 2 on GPT-2 is estimated at 1.3 x 10^10 to 2.6 x 10^10 cycles for one reply. |
| Cost visible without a GPU | The first five milestones measure cycles on a laptop. A published cost model turns cycles into expected proving cost. |
| A GPU prover | The yardstick is GPU time. |
| An accelerated hash | The guest hashes the weights and all hints. |

## The six, against those needs

| | Registers | Guest memory | Length of one execution | Cost model published | GPU prover | Published speed, cycles/s per GPU |
|---|---|---|---|---|---|---|
| **SP1 6.x** | 64-bit | 48-bit addresses; holds 8 GB by address space | shards chain; no cap found (its hosted network caps a request at 10^12 gas) | yes: columns and constraints per instruction, "prover gas" | yes, CUDA | 7.8 M (self-reported) |
| ZisK 1.4 | 64-bit | RAM 512 MB, input under 2 GB | 2^36 steps (6.9 x 10^10) | yes: cost units per operation | yes | 6.7 M (self-reported); 3.6 M measured by a third party on an older version |
| OpenVM 2.1 | 32-bit (a 64-bit line is unreleased) | 512 MB | segments chain | cell counts in benchmark output | yes | 19.4 M (vendor post, older beta) |
| RISC Zero 3.1 | 32-bit | about 3 GB | segments chain | cycles only; every row costs the same | yes | about 1.1 M (measured by a third party, 2025) |
| Airbender | 32-bit | 32-bit addresses; program data only in ROM | about 2^30 cycles per run | not found | yes | 35 M (self-reported) |
| Jolt | 64-bit | 64-bit addresses | one proof of at most 2^31 cycles, no continuation | not collected | none (no CUDA code) | none |

## Reading the table

- **Jolt is out for now**: no CUDA prover, and one reply would need 6 to 12 separate proofs with nothing to
  join them.
- **Airbender is the fastest on its own figures but the hardest fit**: 32-bit, one run holds about a tenth of
  what one GPT-2 reply needs under design 2, and it does not load initialised program data. Which code
  produces its published rate is also unclear (`05-open-questions.md`, Q13).
- **RISC Zero is the slowest by a wide margin** on third-party figures, and 32-bit.
- **OpenVM is the best home for design 3**, because an extension can be added without forking it. For
  design 2 its 32-bit registers make the check dearer, and 512 MB is enough for GPT-2 but not for a large
  model. Its 64-bit line would change this when released.
- **ZisK is the real alternative to SP1.** It is 64-bit, has a GPU prover and a cost model, and targets 128
  bits. Its limits are tighter: 512 MB of RAM and 2^36 steps are fine for GPT-2 and would force a split for
  anything much larger.
- **SP1** meets every need. Its published speed is mid-table, so it is not the choice that gives the lowest
  multiple.

## What would change the choice

1. SP1's GPU prover licence does not allow research use or published measurements. Then ZisK.
2. Milestone M0 shows reading 100 MB of input or passing hints is impractical in SP1. Then ZisK.
3. The plan moves to design 3. Then OpenVM, once its 64-bit line is released.
4. A second zkVM is wanted to show the guest library is portable. Then ZisK, for the same word size.

## What is not known

- The licence terms (above).
- Whether the published speeds carry over to this workload on any of the six (Q4).
- Host memory needed to prove shards of this size on SP1.
- How much the 32-bit penalty for the check really is. It was reasoned, not measured (Q2).
