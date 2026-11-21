# 05. Open questions

What is assumed, unknown or unverified as of 21 Nov 2026. Each item says what would settle it. When one is
settled, move it to `research/log.md` with the result and update the documents that depended on it.
Milestone M0 (21 Nov 2026) settled Q18 for SP1 and gave first measurements for Q2 and Q3; they are in
"What milestone M0 measured" below. The reading for Q18 also left one thing open for milestone M5, a limit
in NVIDIA's driver licence on GeForce cards; it is in the same place.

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
| Q18 | The licence of each GPU prover, read from the licence files themselves. **Settled for SP1** (21 Nov 2026): "MIT OR Apache-2.0" for SP1 and its GPU prover; research use and publishing measurements are allowed. Open for the other five. Also open, for milestone M5: whether NVIDIA's driver licence allows the rented GeForce cards that the estimates assume (its section 2.8; see "What milestone M0 measured"). |
| Q19 | Per-row cost of ZisK and Airbender for this instruction mix against their benchmark workloads. |

## What milestone M0 measured (21 Nov 2026)

SP1 6.10.0 (commit `d83ed91`), local executor on an Apple M4 Pro laptop, nothing proved. Commands and output:
`../research/runs/M0-exit-test.md`. Derived and projected figures: `python3 -I model/m0_sp1.py`. These are
spike figures. They do not replace the assumptions in `model/designs.py`; milestones M2 and M3 do that.

### Q18, for SP1: settled

SP1 and its GPU prover are licensed "MIT OR Apache-2.0": the root licence files, the `license` field of the
workspace and of all 19 GPU prover crates, and the prebuilt `sp1-gpu-server` binary that the SDK downloads,
which ships without any other terms. Research use is allowed and no clause concerns benchmarks or the
publication of results. This is a reading of the texts, not legal advice. The CUDA runtime and driver that
the prover needs are NVIDIA's, under NVIDIA's licences. Neither mentions benchmarks, but the driver licence
has a limit that is open: the next paragraphs. Quotes and paths:
`../research/evidence/sp1-findings.md`, section H1. The licences of the other five GPU provers are unread.

**Open under Q18, for milestone M5: NVIDIA's driver licence and rented GeForce cards.** Section 2.8 of
that licence (text marked "v. February 25, 2025", fetched 21 Nov 2026) says: "You agree that GeForce or
Titan SOFTWARE: (i) is licensed for use only on GeForce or Titan hardware products you own, and (ii) is not
licensed for datacenter deployment." Its section 1.1 allows deploying the driver "on infrastructure you own
or lease", subject to the other terms. The plan prices the first proofs on rented RTX 5090 cards
(`../plan/ARCHITECTURE.md`, "Size and cost"), and the RTX 5090 is a GeForce product. A rented card is not
owned by the one who rents it, and a rental host may count as a data centre, so section 2.8 may not license
a GeForce driver for that set-up. Not established: whether section 2.8 reaches the driver on a rented Linux
host, who is bound there, and what counts as "datacenter deployment". The licence defines none of these.
It may also depend on where the host's driver came from: NVIDIA's CUDA licence, which has no clause like
section 2.8, says it applies to the driver delivered with the CUDA toolkit as well. The first reading at
M0 looked only for what the licence grants and for the word "benchmark", and missed this section; an
audit found it. This too is a reading of the text, not legal advice.

What would settle it: before any GPU is rented at M5, the choice of card is checked against section 2.8,
and the rental provider's terms are read. Either a card outside the GeForce line is chosen (SP1's
documentation names the A100 and the H100 among its examples of supported cards, and section 2.8 names
only GeForce and Titan), or someone qualified confirms that the planned set-up is licensed. In the first
case the rental price and the published SP1 rate behind the GPT-2 figures of `02-designs.md` no longer
apply as they stand. No rental price was collected for another card, and the measured SP1 rates on one
are for the previous generation, SP1 5.2.3 on an L40S (`01-baseline.md`, section 3.4).

### Q2: a first figure for the 64-bit side

One multiply-accumulate is `acc = acc + x[i] * y[i]` modulo p = 2^61 - 1. Each loop ran over one million
products in the guest, and its cost is the cycle count of that run minus the cycle count of the same program
over no products. Field elements are `u64` values below p, read from an input buffer.

| What is multiplied | Where the reduction happens | Cycles per product (measured) |
|---|---|---|
| field x field | product and accumulator reduced to [0, p) at every step | 22.00 |
| field x field | products added into a `u128`, reduced once per 32 products | 8.59 |
| int8 weight x field | int8 mapped into the field, then as the first row | 24.00 |
| int8 weight x field | products added into an `i128`, reduced once at the end | 11.00 |
| int32 hint x field | int32 mapped into the field, then as the first row | 24.00 |
| int32 hint x field | products added into an `i128`, reduced once at the end | 11.00 |
| int8 weight x two field elements (two challenge vectors, one pass) | two `i128` accumulators, reduced at the end | 19.00 |

The 11 cycles of the lazy int8 loop are `lb, ld, mul, mulh, add, add, add, sltu` and the loop's
`addi, addi, bne`. Every guest result equalled a native computation with 128-bit remainders.

What this says about the assumption of 15 instructions:

- The check as planned uses two challenge vectors, so one multiply-accumulate of the check is two field
  products. Measured that way it is 19 cycles, not 15. Used in place of 15, it would raise the GPT-2 design 2
  estimate from 1.28 x 10^10 to 1.47 x 10^10 cycles at 10 instructions per other value, and from
  2.60 x 10^10 to 2.79 x 10^10 at 40 (projected; `model/designs.py` is unchanged).
- The loops are plain Rust, compiled at `opt-level = 3`, and nothing was tuned. The compiler did not unroll
  the int8 and int32 loops: 3 of the 11 cycles, and 4 of the 19, are the loop's own `addi` and `bne`. The
  field x field loop, which it did unroll, spends 0.09 of its 8.59 cycles on them, so most of that
  overhead can go. So 15 for the pair looks reachable with a tuned loop (a projection, not a measurement),
  while reducing at every step costs 24 per product, 2 x 24.00 = 48.00 for the pair. (The counts of `addi`
  and `bne` and the 48 are derived from the run's per-opcode lines and printed by `model/m0_sp1.py`.)
- Cycles are not cost. In SP1 the multiplier row is the widest in the loop, and a product whose operands are
  read for the first time also pays 10.17 PGU per 8-byte word (derived). The lazy int8 loop is 21.08 PGU per
  product as measured here and 9.64 PGU without those first-touch rows (derived).

Still open under Q2: the 32-bit side was not measured, and the figure for the real check, with its real
operand layout, is for milestone M3.

### Q3: what the 100 MB run says

| Step, 100,000,000 bytes | Cycles | Reported PGU | Grade |
|---|---|---|---|
| read into guest memory | 96 | 76 | derived: the read-only run minus the start-up run, both measured |
| read and sum the bytes | 4.000 per byte | 4.292 per byte | derived from the measured run |
| read and SHA-256, through SP1's precompiles | 3.406 per byte (218.0 per 64-byte block) | 12.685 per byte (811.9 per block) | derived from the measured run |
| initialise and finalise rows of the input words | 0 | not reported; 1.387 per byte by SP1's formula (11.10 per 8-byte word) | derived from SP1's column counts |

Three things follow.

1. **Reading is one syscall pair and costs no cycles**, at 100 MB and at 800 MB alike. The cost of input is
   in memory rows: 542 trace cells per 8-byte word that SP1's gas report does not count, and 502 more per
   word, which it does count, when the guest first touches the word in a shard.
2. **In cycles the earlier guess was low by the factor already suspected.** Hashing the 0.78 GB of GPT-2
   hints at the derived rate of 3.406 cycles per byte is 2.67 x 10^9 cycles (projected), against the 10^9
   assumed and close to the "second guess" of 2.9 x 10^9. For the Llama request it is 2.92 x 10^10 against
   1.5 x 10^10. With 2.67 x 10^9 in place of 10^9, the GPT-2 design 2 estimate would rise by 13 %, from
   1.28 x 10^10 to 1.44 x 10^10 cycles, at 10 instructions per other value, and by 6 %, from
   2.60 x 10^10 to 2.77 x 10^10, at 40 (projected; `model/designs.py` is unchanged).
3. **In prover gas it is far larger.** A SHA-256 block is 218 cycles but 812 PGU, because the precompile's
   rows are wide. Hashing the GPT-2 hints is 9.9 x 10^9 PGU and hashing the 124 MB of weights is
   1.6 x 10^9 PGU, plus 1.1 x 10^9 and 1.7 x 10^8 PGU-equivalent of unreported initialise and finalise rows
   (all projected from the per-byte rates derived from the run). The whole design 2 estimate for GPT-2 is
   1.3 x 10^10 to 2.6 x 10^10 cycles. If every other cycle costs 1 PGU, which is an assumption (the loops
   of this run cost 0.87 to 1.07 PGU per cycle, derived, the field loops counted without their first-touch
   memory rows), binding the hints by SHA-256 would be 29 to 45 % of the total in gas terms, against the
   4 to 8 % that the cycle estimate gives it (projected).

Still open under Q3: whether a cheaper hash exists for this job in SP1 (only SHA-256 was measured), whether
the hints can be hashed as 32-bit words without the byte swapping that, going by the opcode counts of the
hash run, makes up most of the 218 cycles (the assembly was not read), and the measured cost in the real
guest, which is for milestone M3. Whether prover gas predicts GPU time on this workload is Q4.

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
