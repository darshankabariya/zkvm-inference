# 05. Open questions

What is assumed, unknown or unverified as of 22 Nov 2026. Each item says what would settle it. When one is
settled, move it to `research/log.md` with the result and update the documents that depended on it.
Milestone M0 (21 Nov 2026) settled Q18 for SP1 and gave first measurements for Q2 and Q3; they are in
"What milestone M0 measured" below. The reading for Q18 also left one thing open for milestone M5, a limit
in NVIDIA's driver licence on GeForce cards; it is in the same place. Milestone M1 (22 Nov 2026) settled
the first half of Q22, which integer scheme, and measured that scheme's fidelity on GPT-2 124M; what level
of fidelity is acceptable stays open. Its results are in "What milestone M1 measured". Milestone M2
(22 Nov 2026) ran the whole integer forward pass as ordinary code in SP1's executor and gave first figures
for Q1 and for the instruction counts of `01-baseline.md`; it settled none of the questions below. Its
results are in "What milestone M2 measured" at the end.

## Assumptions inside the estimates

| # | Assumption | Used in | What would settle it |
|---|---|---|---|
| Q1 | A nonlinear value takes 5 to 40 RISC-V instructions (requantise, table lookup, norm scaling, exp) | designs 2 and 3 | compile real loops and count. A first figure, from the plain guest of milestone M2: 19.77 cycles per value on a request of 16 + 16 tokens (derived; see "What milestone M2 measured"). The checked guest of M3 is to measure it properly |
| Q2 | One field multiply-accumulate of the check takes about 15 instructions at about 120-bit soundness | design 2 | compile the check loop for 64-bit and 32-bit targets and count |
| Q3 | Reading and hashing the hints costs about 1.5 x 10^10 cycles for the Llama request and 10^9 for GPT-2. Probably low: the hints are 2.15 x 10^9 and 1.96 x 10^8 values (8.6 GB and 0.78 GB), and 15 cycle-equivalents per value would give 3.2 x 10^10 and 2.9 x 10^9, adding 7 % and 15 % to the totals | design 2 | run a guest in an executor and read the counter |
| Q4 | Published rates on Ethereum blocks, CoreMark and fibonacci carry over to these loops | every multiple | prove a slice on a GPU |
| Q5 | A blocked loop order keeps the per-shard memory boundary cost at 3 to 12 % | design 1, SP1 | derive it properly, then measure. Not settled by milestone M2: its guest uses the other order, and SP1's gas report does not count this cost per shard (see "What milestone M2 measured") |
| Q6 | The packed kernel's 8/3 storage and offset bookkeeping are negligible | design 1 | count them. For the integer GPT-2 the question comes earlier: the packed kernel does not fit its operands as written (see "What milestone M2 measured") |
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
spike figures. They do not replace the assumptions in `model/designs.py`. Milestone M3 is to do that;
milestone M2, the plain guest, gave a first figure for one of them and replaced none.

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
   1.6 x 10^9 PGU (124.3 MB was the size assumed at M0; the weights file built at M1 is 128.1 MB, see
   "What milestone M1 measured"), plus 1.1 x 10^9 and 1.7 x 10^8 PGU-equivalent of unreported initialise
   and finalise rows (all projected from the per-byte rates derived from the run). The whole design 2 estimate for GPT-2 is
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
| Q22 | Which integer scheme: reuse a published one or define one? **Settled at milestone M1** (22 Nov 2026): one was defined, `../specs/SPEC-0003-integer-gpt2.md`, because no published scheme that was read could be taken whole. What fidelity is acceptable, on which measure and on which text? **Open.** What was measured is in "What milestone M1 measured". |
| Q23 | For a model too large for one guest, what is the cheapest way to bind the layers together? |

## Cross-checks not done

- No published measurement of machine learning inside a general-purpose zkVM was collected to compare with
  the instructions-per-MAC counts. The project's own run of milestone M2 is the only cross-check so far
  (`01-baseline.md`, section 5).
- The prior-art search was short (`03-prior-art.md`).
- Several figures in the evidence files were not re-checked by hand (`06-sources.md` lists which).

## What milestone M1 measured (22 Nov 2026)

An integer version of GPT-2 124M, defined in `../specs/SPEC-0003-integer-gpt2.md` (Draft), on an Apple M4
Pro laptop. No zkVM was involved. Commands and output: `../research/runs/M1-exit-test.md`. Derived figures:
`python3 -I model/m1_runs.py` and `python3 -I model/m1_products.py`. Everything here is about this one
model and this project's own programs.

### Q22, first half: which scheme

A short look was made for a published integer-only scheme that could be taken as it is. The look took
about half an hour, which is an estimate of the time spent and was not measured. None of those read could:
each needs training or fine-tuning, or targets another kind of model, or is not defined exactly enough to
be implemented twice with the same integers (`../research/evidence/integer-schemes.md` says what was read
and what was not). The scheme was therefore defined here, from known parts: int8 matrices with one scale
per row, activations of up to 14 bits with one power-of-two scale per token, exact int32 matrix products,
requantisation by an integer multiplication and a shift, LayerNorm with an integer square root, and tables
for the exponential and for GELU. Two implementations of it, in NumPy and in Rust, print the same digest
of all logits of each of 20 prompts (53,774,990 logits), of the residual stream after every half block,
and of a sequence of 1,024 tokens (measured).

### Q22, second half: what fidelity was measured

The measure: both models read the same prompt, and a position agrees when the integer model's top token is
the float model's top token. The float model is the published GPT-2 124M in PyTorch, float32. The text is
20 prompts written for this repository, 1,070 tokens (`../tests/prompts/`). Secondary figures compare the
greedy replies of 16 tokens that each model writes on its own.

| | Attempt 1: every matrix int8 with one scale per row | Attempt 2: the scheme of SPEC-0003 | Grade |
|---|---|---|---|
| Positions with the same top token | 855 of 1,070 = 79.91 % | 1,050 of 1,070 = 98.13 % | counts measured, percentages derived |
| Lowest prompt | 34 of 53 = 64.15 % | 44 of 47 = 93.62 % | as above |
| Greedy replies identical | 1 of 20 | 15 of 20 | measured |
| Reply positions with the same token | 113 of 320 | 287 of 320 | measured |
| Matched leading tokens of the replies | 92 of 320 | 286 of 320 | measured |

The second attempt differs from the first in one thing: how the embedding matrix is stored. GPT-2 uses
that matrix twice, as the embedding and as the output head. An experiment on the calibration text, in
floating point with one kind of matrix at a time replaced by its int8 version, showed where the first
attempt lost: with only one kind of block matrix as int8, 749 to 754 of 761 positions kept their top
token; with only the embedding matrix as int8, 630 did; with its mean row removed and its columns
equalised first, 753 did (measured on the float64 copy of the model, not on the integer model; section 7
of the transcript). Attempt 2 stores it that way, and has 195 more agreeing positions than attempt 1,
18.22 percentage points (derived). The build plan's stop rule for M1, below 80 % after two attempts, did
not fire.

How far this figure goes, and how far it does not:

- It is one model, 20 short English prompts and 1,070 positions. No confidence interval was computed.
- It is not the fidelity figure of the inference-proofs benchmark. That one counts the 512 reply positions
  of the original's greedy reply to the benchmark's own prompts
  (https://inferenceproofs.ai/checks, read 21 Nov 2026); this one counts every position of prompts written
  here. The 86 %, 92 % and 96 to 98 % that `../plan/BUILD-PLAN.md` quotes from the benchmark are for other
  models and were not read again for this milestone; they must not be set beside the 98.13 % as if they
  were the same quantity.
- The 80 % is a working threshold of the build plan, not a level anyone has argued for.
- Only top tokens were compared. How far the two probability distributions are apart was not measured,
  nor replies longer than 16 tokens.
- The converter fixes the number formats of queries, keys and values from 761 tokens of calibration text.
  On the 20 prompts no query, key, value or residual value hit a clamp (measured); other texts were not
  examined.

### What the scheme means for the estimates

- **The hinted products are the ones assumed.** SPEC-0003, section 7, lists seven kinds of matrix
  product. For a request of 512 + 512 tokens they have 195,674,624 results, the count
  `model/designs.py` already used (derived, `model/m1_products.py`). Every result fits int32 for any
  weights file: the largest bounds are 1,610,514,432 for the products with a weight matrix, and
  1,073,217,600 and 1,073,676,288 for the two attention products, against 2^31 - 1 = 2,147,483,647.
  `model/designs.py` is unchanged.
- **The operands are wider than the draft of the check assumed.** `../specs/SPEC-0002-checked-matmul.md`
  was written with int8 activations in mind. The scheme uses activations of up to 14 bits, queries and
  keys of 12 bits, values of 14 bits and attention weights of 16 bits. The check works in a 61-bit field,
  where that makes no difference to what it compares; whether it changes the instruction count of the
  check's loops is for milestone M3.
- **The weights file is 3.0 % larger than assumed:** 128,057,104 bytes (measured) against 124.3 MB,
  because it also holds multipliers, biases, LayerNorm parameters, the position table and the two tables
  as int32. Hashing it in the guest projects to 4.36 x 10^8 cycles and 1.62 x 10^9 PGU at the rates
  derived from the M0 run, against 4.23 x 10^8 and 1.58 x 10^9 for the assumed size (projected,
  `model/m1_products.py`).
- **Nothing was learnt about Q1 at M1.** How many instructions the values outside the products cost
  (LayerNorm, requantisation, the tables, the softmax) was left to milestones M2 and M3; the first figure
  is in "What milestone M2 measured". The scheme divides three times
  per token in each LayerNorm (mean, variance, one reciprocal) and once per head and row of attention; an
  integer square root per LayerNorm aside, everything else is shifts, multiplications, comparisons and
  table lookups.

### Still open under Q22

- What level of fidelity is acceptable, and on which measure: this one, the benchmark's, or a distance
  between distributions.
- The same measurement on a longer and public text, and with replies of the benchmark's length.
- Whether a scheme with one scale per row can be kept for the embedding matrix of other models, or
  whether the equalisation found here is specific to GPT-2.
- Whether the converter writes the same file on another machine. It uses floating point; the forward pass
  does not (SPEC-0003, section 8).

## What milestone M2 measured (22 Nov 2026)

The plain guest: an SP1 program that reads a prompt, a reply and the integer weights file of GPT-2 124M,
checks the file against its SHA-256, computes the whole forward pass of
`../specs/SPEC-0003-integer-gpt2.md` itself, every matrix product included (design 1), and requires each
reply token to be the top token of the logits before it. SP1 6.10.0 (commit `d83ed91`), local executor on
an Apple M4 Pro laptop, nothing proved. Commands and output: `../research/runs/M2-exit-test.md`. Derived
and projected figures: `python3 -I model/m2_guest.py`. The request has 16 prompt tokens of the prompt set
and the integer model's own greedy reply of 16 tokens. These are measurements of this project's guest
program, not a benchmark of SP1.

| Question | Result | Grade |
|---|---|---|
| Does the guest compute what the native code computes? | Yes. The SHA-256 of the 804,112 logits at the 16 positions that predict a reply token is the same in the guest and in the native Rust command, and the guest accepts the reply. On three small synthetic models the same holds for every request of the tests, and the guest stops on a wrong reply token, another commitment, a changed weight byte and the other bad inputs listed in `../crates/README.md` | measured |
| How many cycles? | 24,147,804,228 for the request of 16 + 16 tokens; 23,056,097,599 PGU | measured |
| Where do they go? | 97.26 % inside the seven kinds of matrix product, 1.81 % hashing the weights file, 0.07 % loading it, 0.71 % in the forward pass outside the products, 0.05 % in the arg-max and 0.11 % in a digest of the logits that only the test needs | cycles measured with SP1's cycle tracker, shares derived |
| Instructions per multiply-add | 7.010 in the products of an int8 matrix with activations, 10.209 and 10.950 in the two attention products, 7.021 over all products, 7.219 over the whole run. Against the int8 kernels of `01-baseline.md`: 7.000 as compiled, 4.875 unrolled by hand, with other operands (`01-baseline.md`, section 5) | derived from measured cycles and from counts that follow from the dimensions |
| Was the estimate made before the run right? | It was 2.39 x 10^10 to 2.42 x 10^10 cycles; the run is inside that range | estimate against measurement |
| What would a request of 512 + 512 tokens take in this guest? | 8.60 x 10^11 cycles, 1.52 times the 5.67 x 10^11 that `model/designs.py` estimates for design 1 with the unrolled int8 kernel. Not run: over two hours in the executor | projected from the run |

### Q1: a first figure

`model/designs.py` counts 9,213,712 nonlinear values for this request: per position and block, two
LayerNorms at three values an entry, the requantised outputs of four matrix products, GELU, two residual
additions and four quantised product inputs; two values per attention score; one per logit. It does not
count the embedding, the last LayerNorm or the arg-max. The cycles of the run outside the matrix products,
outside both hashes and outside the loading of the weights are 182,177,478 (derived from the measured
regions), which is **19.77 cycles per nonlinear value** (derived). The assumption is 5 to 40, and
`model/designs.py` is unchanged.

What that figure is and is not:

- It is the code of `crates/model` as written for milestone M1, compiled at `opt-level = 3`. Nothing was
  tuned for the guest. The largest part is the MLP's requantisation, GELU table and quantisation, 0.27 %
  of the run.
- It comes from a short request. Of the values counted, 1.7 % belong to attention pairs here, and 34.3 %
  would in a request of 512 + 512 tokens (derived). Split by what the cost grows with, the run gives
  19.03 cycles per value for the part that grows with the positions, 20.91 for the softmax, which grows
  with the attention pairs, and 27.00 for the logits with their arg-max (derived). Scaled that way to
  512 + 512 tokens, the part outside the products is 20.1 cycles per nonlinear value, and the design 2
  estimate for GPT-2 would be 1.72 x 10^10 cycles, between its 1.28 x 10^10 and 2.60 x 10^10 (projected;
  `model/designs.py` is unchanged).
- It is cycles. What the same code costs in prover gas was not separated: SP1's cycle tracker reports
  cycles only.
- Design 2 changes this part too: the checked guest also reads and checks hints. Milestone M3 measures it.

### The instruction counts of `01-baseline.md`

The products of an int8 matrix with activations took 7.010 cycles per multiply-add (derived). The inner
loop is the plain loop of `01-baseline.md`, `lb, lw, mul, add, addi, addi, bne`, with one byte load
replaced by a 32-bit load, because the activations of the integer GPT-2 have up to 14 bits. The compiler
did not unroll it. The hand-unrolled kernel, 4.875, was not built into the guest, so the lower end of the
"4.9 to 7" range has no measured counterpart. Details and what differs: `01-baseline.md`, section 5.

The two attention products are dearer per multiply-add, 10.209 for the scores and 10.950 for the weighted
sum of the values, and small: together 0.43 % of the run (derived). The second skips attention weights that are
zero; 2,581 of 76,032 were (measured in the native run), so it executed 96.61 % of its multiply-adds
(derived).

### Q5 and Q6: touched, not settled

- **Q5.** The guest computes a matrix product position by position: for each position it sweeps the whole
  matrix. That is the order `01-baseline.md`, section 3.3, calls unblocked, the one that should pay the
  memory boundary cost on every shard. The run cannot say what that costs. SP1's gas report counts the
  rows of first-touched memory per chunk of 2^27 memory entries, not per proving shard
  (`../research/evidence/sp1-findings.md`, section H4), and nothing was proved. What the run gives is the
  reported gas: 0.955 PGU per cycle, and 0.904 without the hash of the weights taken at the M0 rate
  (derived). SP1's cost table alone prices the inner loop at 0.863 PGU per instruction (derived). A
  blocked order was not built.
- **Q6.** The packed kernel of `01-baseline.md` keeps sums of offset products in 21-bit fields. With
  activations of 14 bits one offset product can reach 8,355,330, more than a field holds (derived), so the
  kernel does not carry over to the integer GPT-2 as written. Whether a packed layout exists for these
  operands, and what its bookkeeping would cost, was not looked into.

### Other things the run showed

- **Hashing the weights costs what M0 projected, in cycles:** 436,195,624 cycles for 128,057,104 bytes,
  3.406 per byte (measured; the per-byte figure derived), against a projection of 4.36 x 10^8. In prover
  gas it is a larger share: 1.62 x 10^9 PGU at the M0 rate, 7.0 % of the run's reported gas against 1.8 %
  of its cycles (projected and derived). Decision P-8, how weights and hints are bound, is still open.
- **Loading the weights file** (the validity rules, and decoding 4.5 MB of int32 arrays) took 16,346,456
  cycles (measured).
- **The cycle tracker works for this:** with the feature `profiling` of `sp1-sdk`, the executor reports
  cycles per marked region. A pair of markers costs 6 cycles (measured).
- **Executor speed and memory:** see `../research/runs/M2-exit-test.md`, section 4, and
  `04-zkvm-choice.md`.

### Not done

- Nothing was proved. Cycle counts and gas come from the executor.
- One request, 32 positions. The projection to 512 + 512 tokens assumes that the cycles per multiply-add
  of each kind of product do not depend on the length of the request.
- The guest was not tuned: no unrolled or blocked loop, no cheaper hash.
- Mode checked (design 2) is not built; the guest refuses it.
