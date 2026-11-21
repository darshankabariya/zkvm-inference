# 05. Open questions

What is assumed, unknown or unverified as of 20 Nov 2026. Each item says what would settle it. When one is
settled, move it to `research/log.md` with the result and update the documents that depended on it.

## Assumptions inside the estimates

| # | Assumption | Used in | What would settle it |
|---|---|---|---|
| Q1 | A nonlinear value takes 5 to 40 RISC-V instructions (requantise, table lookup, norm scaling, exp) | designs 2 and 3 | compile real loops and count |
| Q2 | One field multiply-accumulate of the check takes about 15 instructions at about 120-bit soundness | design 2 | compile the check loop for 64-bit and 32-bit targets and count |
| Q3 | Reading and hashing the hints costs about 1.5 x 10^10 cycles for the Llama request and 10^9 for GPT-2. Probably low: the hints are 2.15 x 10^9 and 1.96 x 10^8 values (8.6 GB and 0.78 GB), and 15 cycle-equivalents per value would give 3.2 x 10^10 and 2.9 x 10^9, adding 7 % and 15 % to the totals | design 2 | run a guest in an executor and read the counter |
| Q4 | Published rates on Ethereum blocks, CoreMark and fibonacci carry over to these loops | every multiple | prove a slice on a GPU |
| Q5 | A blocked loop order keeps the per-shard memory boundary cost at 3 to 12 % | design 1, SP1 | derive it properly, then measure |
| Q6 | The packed kernel's 8/3 storage and offset bookkeeping are negligible | design 1 | count them |
| Q7 | One GPU of the types the rates were published on equals one H200 | every multiple | a rate on an H200, or a published pair of rates for one prover on two GPU types |

## Soundness and statement

| # | Question | What would settle it |
|---|---|---|
| Q8 | Is the in-guest challenge for the check sound as specified (derived from a hash of the claimed outputs inside the guest)? What field size and how many repetitions for a stated security level? | a written argument, reviewed |
| Q9 | Can many tokens, and many requests, share one challenge and so one weight pass? | the same argument, extended |
| Q10 | What exactly does an accepted proof state, and what does it not (fidelity, privacy)? | `specs/SPEC-0001-claim.md` reviewed |
| Q11 | zkVM proofs are generally not zero-knowledge. Is hiding the weights in scope at all? | a decision in `plan/DECISIONS.md` |
| Q12 | How are per-layer or per-segment proofs joined into one statement about the whole request? | read each zkVM's aggregation interface |

## Facts about the zkVMs still missing

| # | Question |
|---|---|
| Q13 | Which code produces Airbender's self-reported 35 M cycles per second: the repository head (labelled V2) or the system described in the 13 Oct 2026 post? |
| Q14 | Why did an Ethereum Foundation run of an older Airbender version take about 40 times longer per block than the current self-reported figure? Version, guest, or set-up? |
| Q15 | What does OpenVM's 19.4 MHz single-GPU figure include (recursion, witness generation)? |
| Q16 | RISC Zero 3.1.0 has no published GPU rate. Is the 2025 third-party figure still representative? |
| Q17 | Jolt: cost per cycle, and whether a CUDA prover is planned. |
| Q18 | The licence of each GPU prover, read from the licence files themselves. |
| Q19 | Per-row cost of ZisK and Airbender for this instruction mix against their benchmark workloads. |

## Design questions

| # | Question |
|---|---|
| Q20 | Design 4: do tensors live in VM memory or in a separate committed store? The two anchors differ by a factor of 40. |
| Q21 | What is the smallest set of tensor operations that covers GPT-2, the Llama family and a mixture-of-experts model? |
| Q22 | Which integer scheme: reuse a published one or define one? What fidelity is acceptable? |
| Q23 | For a model too large for one guest, what is the cheapest way to bind the layers together? |

## Cross-checks not done

- No published measurement of machine learning inside a general-purpose zkVM was collected to compare with
  the instructions-per-MAC counts.
- The prior-art search was short (`03-prior-art.md`).
- Several figures in the evidence files were not re-checked by hand (`06-sources.md` lists which).
