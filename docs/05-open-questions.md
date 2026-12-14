# 05. Open questions

What is assumed, unknown or unverified as of 24 Nov 2026. Each item says what would settle it. When one is
settled, move it to `research/log.md` with the result and update the documents that depended on it. The Llama
request is Llama 3.1 8B's, Meta's model, released under Meta's Llama 3.1 Community License Agreement;
`scripts/m30-setup.sh` downloads it from Meta's repository, and whoever runs that script is bound by it.
Milestone M0 (21 Nov 2026) settled Q18 for SP1 and gave first measurements for Q2 and Q3; they are in
"What milestone M0 measured" below. The reading for Q18 also left one thing open for milestone M5, a limit
in NVIDIA's driver licence on GeForce cards; it is in the same place. Milestone M1 (22 Nov 2026) settled
the first half of Q22, which integer scheme, and measured that scheme's fidelity on GPT-2 124M; what level
of fidelity is acceptable stays open. Its results are in "What milestone M1 measured". Milestone M2
(22 Nov 2026) ran the whole integer forward pass as ordinary code in SP1's executor and gave first figures
for Q1 and for the instruction counts of `01-baseline.md`; it settled none of the questions below. Its
results are in "What milestone M2 measured". Milestone M3 (22 Nov 2026) built the check of design 2 and
ran it inside the same guest, up to a request of 512 + 512 tokens. It measured Q1, the 64-bit side of Q2
and Q3 for GPT-2 124M in SP1's executor, and `model/designs.py` now reads those rates instead of guesses.
It settled nothing about Q8 and Q9: no security claim is made for the check. Its results are in "What
milestone M3 measured". Milestone M4 (22 Nov 2026) ran tamper tests on that guest: in each of the 27
cases tried, with a changed weight, prompt token, reply token or hint, the guest stopped for the reason
the change implies (measured), which shows nothing about changes that were not tried. The milestone
settled none of the questions below either, and it raised one, Q24, on the exit code of a failed check.
Its results are in "What milestone M4 showed". Part A of milestone M5 (22 Nov 2026) made the first proofs,
of a synthetic model with SP1's CPU prover, and a verifier that accepts one and refuses the changed ones
that were tried; and it made the check of the card and of the rental provider's terms that Q18 left open,
as a reading of texts. It settled none of the other questions. Its results are in "What part A of milestone
M5 showed". Part B of milestone M5 (recorded 23 Nov 2026) proved that guest on GPT-2 124M, on two short
requests, with SP1's GPU prover on a rented card, and gave Q4 two rates; it settled none of the questions
either. Its results are in "What part B of milestone M5 showed". On 23 Nov 2026 Q24 was settled by
decision D-010, and the binding of Q3 by D-009. Milestone M6 (23 Nov 2026) proved the full request of
512 + 512 tokens in the same way and gave Q4 a third rate; it settled none of the questions either. Its
results are in "What milestone M6 showed". On 23 Nov 2026, after M6, the time to serve GPT-2 124M was measured
on the same model of card, which gives that model a multiple of serving cost; it settled none of the questions
either. Its results are in "What the serving run showed" at the end.

## Assumptions inside the estimates

| # | Assumption | Used in | What would settle it |
|---|---|---|---|
| Q1 | A nonlinear value takes 5 to 40 RISC-V instructions (requantise, table lookup, norm scaling, exp) | designs 2 and 3 | compile real loops and count. **Measured for GPT-2 124M** at milestone M3: 19.08 cycles per value in the checked guest on a request of 512 + 512 tokens, 19.52 on 16 + 16 (derived from measured cycles; see "What milestone M3 measured"). Untuned code. Open for Llama 3.1 8B, whose other operations differ: the estimates keep 5 to 40 there |
| Q2 | One field multiply-accumulate of the check takes about 15 instructions at about 120-bit soundness | design 2 | compile the check loop for 64-bit and 32-bit targets and count. **Measured on the 64-bit side** at milestone M3, for the field 2^61 - 1 with two challenge vectors: 18.02 to 19.86 cycles for an integer times a pair of field elements, in the three parts of the check of GPT-2 124M (derived from measured cycles). No statement about soundness comes with it (Q8). The 32-bit side is open |
| Q3 | Reading and hashing the hints costs about 1.5 x 10^10 cycles for the Llama request and 10^9 for GPT-2 | design 2 | run a guest in an executor and read the counter. **Measured for GPT-2 124M** at milestone M3: 15.13 cycles per hinted value, 3.406 per byte of SHA-256 and 1.50 to copy the value, which is 2.96 x 10^9 cycles for the 1.96 x 10^8 values of a full request (derived from measured cycles) and projects to 3.25 x 10^10 for Llama. In prover gas the hashing weighs far more. How weights and hints are bound was decided on 23 Nov 2026: by SHA-256, as built (`../plan/DECISIONS.md`, D-009, which settled P-8) |
| Q4 | Published rates on Ethereum blocks, CoreMark and fibonacci carry over to these loops | every multiple | prove a slice on a GPU. **Three proofs were made**, at part B of milestone M5 and at milestone M6: 3,110,497 cycles per second of proving for the checked guest of GPT-2 124M on one L40S, 16 + 16 tokens, 3,147,125 on 64 + 64, and 3,477,268 on the full request of 512 + 512 (derived). They do not settle the question: the published rates are for other cards and workloads, and what limited these was not measured ("What part B of milestone M5 showed", "What milestone M6 showed"). Open: the same request on a card of a published rate, or a published rate on this card and release |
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
| Q24 | Which exit code should a failed check of the guest end with: that of a panic, 1, as built, or the one SP1 uses for a prover's bad input, 3? Does anything a verifier accepts depend on it? | a decision. **Settled** on 23 Nov 2026: exit code 1, as built (`../plan/DECISIONS.md`, D-010, which settled P-9). Read at milestone M4: a verifier that accepts only exit code 0, which is what SP1's does unless asked otherwise, accepts the same proofs either way (see "What milestone M4 showed") |

## Facts about the zkVMs still missing

| # | Question |
|---|---|
| Q13 | Which code produces Airbender's self-reported 35 M cycles per second: the repository head (labelled V2) or the system described in the 13 Oct 2026 post? |
| Q14 | Why did an Ethereum Foundation run of an older Airbender version take about 40 times longer per block than the current self-reported figure? Version, guest, or set-up? |
| Q15 | What does OpenVM's 19.4 MHz single-GPU figure include (recursion, witness generation)? |
| Q16 | RISC Zero 3.1.0 has no published GPU rate. Is the 2025 third-party figure still representative? |
| Q17 | Jolt: cost per cycle, and whether a CUDA prover is planned. |
| Q18 | The licence of each GPU prover, read from the licence files themselves. **Settled for SP1** (21 Nov 2026): "MIT OR Apache-2.0" for SP1 and its GPU prover; research use and publishing measurements are allowed. Open for the other five. Whether NVIDIA's driver licence allows the rented GeForce cards that the estimates assume (its section 2.8; see "What milestone M0 measured") was not settled and is avoided instead: part B of milestone M5 was made on an NVIDIA L40S, a data-centre card, and the section is read as not reaching it (22 Nov 2026, `../research/evidence/sp1-findings.md`, section H13; a reading, not legal advice). |
| Q19 | Per-row cost of ZisK and Airbender for this instruction mix against their benchmark workloads. |
| Q28 | How long does SP1 take to make a compressed proof of the smallest program, on each card? The smallest program here is the checked guest of GPT-2 124M on a synthetic model of 5,944 bytes, 4 + 5 tokens. **Measured**, one proof each, the proving step alone (the set-up of the program's keys is once per program and not in it), with SP1's released GPU server: 1.275 s and 1.606 s on two L40S machines (`../research/runs/M12-full-requests.md`, machines 2 and 3), 2.585 s on one RTX PRO 6000 Blackwell Server Edition (`../research/runs/rtx-pro-6000-gpt2.md`). On an H200, **measured** in milestone M16, 7 Dec 2026 (UTC): 2.669 s, one proof; and 1.788 s on that milestone's L40S, 1.113 times machine 3's, the control of its projection (`../research/runs/M16-cards.md`). Added on 7 Dec 2026 (`../plan/DECISIONS.md`, D-024). With the design of roadmap item 9, SP1's own part of a request of build B is projected at 7.85 s for GPT-2 124M on an L40S, the smallest proof and the verifier's gas at M12's rate (`07-stage4-build-b.md`, section 4). With the verifier's gas derived again from the first slice's units and stages, after Q35, it depends on the form of the lookup arguments: 13.73 s with one instance an argument, and 21.12 to 42.96 s in the forms the slice's code gave before Q35 (projected). On an H200, with M16's smallest proof, it is 14.79 s with one instance an argument and 22.18 to 44.02 s in those two forms, where 10,000 times serving is 138.1 s (projected; `python3 -I model/m16_cards.py`). |

## What milestone M0 measured (21 Nov 2026)

SP1 6.10.0 (commit `d83ed91`), local executor on an Apple M4 Pro laptop, nothing proved. Commands and output:
`../research/runs/M0-exit-test.md`. Derived and projected figures: `python3 -I model/m0_sp1.py`. These are
spike figures. They did not replace the assumptions in `model/designs.py`. Milestone M3 did that, with the
real check ("What milestone M3 measured"); milestone M2, the plain guest, gave a first figure for one of
them and replaced none. Where the paragraphs below say that `model/designs.py` is unchanged, they
describe the script as it was on 21 Nov 2026.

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
case the published SP1 rate behind the GPT-2 figures of `02-designs.md` no longer applies as it stands (nor
did the rental price that those figures used until 27 Nov 2026). No rental price of another card is recorded in this repository, and the measured SP1
rates on one were then for the previous generation, SP1 5.2.3 on an L40S (`01-baseline.md`, section 3.4).
Part B of M5 added two for SP1 6.10.0 and this project's guest (Q4).

Since then (22 Nov 2026): the first way was taken. The card chosen for part B of M5 is an NVIDIA L40S, and
it was checked against section 2.8, and the rental provider's terms were read, before anything was rented:
`../research/evidence/sp1-findings.md`, section H13, with what was not established. No rental price of
such a card is recorded here (`../plan/DECISIONS.md`, D-014). The estimates used a rental index of the RTX 5090,
read from ethproofs, until 27 Nov 2026, when the index and every figure computed from it were taken out (D-014).

Since part B (22 Nov 2026): on the machine that was rented, the driver reported "NVIDIA L40S" and the driver
version 570.211.01, and the set-up script read that and went on (`../research/runs/M5-exit-test.md`, part
B). Which driver package that is and under which terms it was installed is not known, as before. The
proving time measured there is now in this repository; the question of the clause on benchmarks is open.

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

Still open under Q2: the 32-bit side was not measured. The figure for the real check, with its real
operand layout, was derived from the cycles measured at milestone M3 and is in "What milestone M3
measured": 19.02 cycles for an int8 weight with a pair of challenges, the 19.00 of this spike's
two-challenge loop.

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
hash run, makes up most of the 218 cycles (the assembly was not read). The cost in the real guest was
derived from the cycles measured at milestone M3: 3.406 cycles per byte of hints, the rate of this spike
("What milestone M3 measured"). Whether prover gas predicts GPU time on this workload is Q4.

## Design questions

| # | Question |
|---|---|
| Q20 | Design 4: do tensors live in VM memory or in a separate committed store? The two anchors differ by a factor of 40. **Answered for build B, 7 Dec 2026** (`07-stage4-build-b.md`, section 2; nothing built): in a committed store outside the zkVM. The cells of a request are one commitment made beside the zkVM, and the weights another, made once per model; the guest holds no tensor and verifies a proof that opens both. |
| Q21 | What is the smallest set of tensor operations that covers GPT-2, the Llama family and a mixture-of-experts model? |
| Q22 | Which integer scheme: reuse a published one or define one? **Settled at milestone M1** (22 Nov 2026): one was defined, `../specs/SPEC-0003-integer-gpt2.md`, because no published scheme that was read could be taken whole. What fidelity is acceptable, on which measure and on which text? **Open.** What was measured is in "What milestone M1 measured". On the inference-proofs benchmark's own measure and texts, the integer GPT-2 124M passes its fidelity check, with the benchmark's grade "Mostly met" (roadmap item 4, 9 Dec 2026: `../research/runs/fidelity-gate.md`). |
| Q23 | For a model too large for one guest, what is the cheapest way to bind the layers together? |
| Q25 | What prover gas does SP1's guest spend to verify a proof of the tensor work of a full request, its matrix products and lookups, made beside the zkVM? Roadmap item 11 measures the unit costs in SP1's executor and derives the gas of a full request of each model; its figure chooses how Stage 4 is built (`../plan/DECISIONS.md`, D-024). **Answered for the band, 7 Dec 2026 (milestone M14, `../research/runs/M14-exit-test.md`):** under 3 x 10^8 PGU for both models with both opening costs, the band in which D-024 points to build B (derived; the figures are in `../RESULTS.md` and in `02-designs.md`, "Design 4"). **On two conditions:** the claims on each commitment are reduced to one opening, since one opening per claim goes over 10^9; and the guest checks a commitment of the weights fixed once per model, since hashing the weights file with SHA-256 for every request, as D-009's check does now, goes over 10^9 by itself (projected). **Left open:** the counts are of a tensor proof not yet built; the openings were counted from SP1's parameters, not run in the guest; no security level is claimed for any parameter set; which commitment (Q27); how fast a prover (Q26). **With the design of roadmap item 9, 7 Dec 2026** (`07-stage4-build-b.md`, section 4; `python3 -I model/stage4_b.py`): 5.43 x 10^7 PGU for GPT-2 124M and 7.12 x 10^7 for Gemma 3 270M (derived from M14's unit costs; Gemma 3 270M is Google's model, released under the Gemma Terms of Use, https://ai.google.dev/gemma/terms, and whoever runs `scripts/m10-setup.sh` is bound by them), about three times M14's larger figures and still under 3 x 10^8, with every change the script tries. The design has about 16 committed cells a product result where M14 took 4, zero-checks M14 did not count, and 203 queries. The openings are still counted and not run in the guest; the first slice (milestone M15) measures them. **Derived again from the first slice, 7 Dec 2026** (milestone M15, `../research/runs/M15-exit-test.md`; `07-stage4-build-b.md`, section 4): the slice's guest ran both openings and measured 1.36 times its prediction at both sizes. A full request is derived with its measured units, the openings counted as built, and each item but the lookup arguments multiplied by what its stage measured over its price. The largest change in the openings is the fold, which costs 3.54 times the price the note first gave it. **After Q34, 7 Dec 2026** (`../research/runs/M15-q34-rerun.md`): the units are those of the slice's verifier in its two cheaper forms. **Priced again, 8 Dec 2026** (`07-stage4-build-b.md`, section 4; `../research/log.md`): the lookup arguments are counted as the slice's verifier runs one. It reads and combines values for each instance at each layer, so the answer depends on how many instances a full request's arguments have (projected). **After Q35, 8 Dec 2026** (`../research/runs/M15-q35-rerun.md`): the slice's verifier runs its lookup argument as one tree, one instance, whose stage measured 6,646 PGU a layer and 69,882 PGU fixed (derived from its two sizes). With one instance an argument, the gas is 1.05 x 10^8 PGU for GPT-2 124M and 1.40 x 10^8 for Gemma 3 270M, under 3 x 10^8; the work of a full request's many segments at the leaves of its trees is priced by an assumption. In the two forms the slice's code gave before Q35, every side padded and with boxes, it is 0.57 and 1.20 of D-024's line for GPT-2 124M, 1.01 and 1.51 for Gemma 3 270M. **So the band holds in the form the slice's verifier runs** (projected); roadmap item 14 builds that form for a full request and measures its gas. On 8 Dec 2026 the maintainer decided that D-024's line does not stop roadmap items 14 and 15: the gas is recorded with its form (`../plan/DECISIONS.md`, D-025). The figures given here before that date priced a lookup argument by its rounds, times the 3.25 of the slice's stage, and are replaced; so are those given before Q35 the same day, which priced one instance an argument with the line of the slice's 25 instances. **Measured on a full request, 8 Dec 2026** (milestones M20 and M24, `../research/runs/M20-card.md`, `../research/runs/M24-guest.md`; SP1's executor, the input rows derived): on the card's proof of GPT-2 124M's full request, one tree a lookup argument at a piece of 2^28, the whole request's verifier took 247,129,191 PGU with the guest of M19 and takes 159,705,017 PGU with the lighter guest of M24, which changes neither the proof nor what is checked. |
| Q26 | How fast does a tensor prover run on the two integer models, on a CPU and on a GPU? **A first estimate, 7 Dec 2026** (`07-stage4-build-b.md`, section 7; projected, nothing measured, no tensor prover exists): from the counts of the design, assumed work a cell and NVIDIA's rates (the datasheets' for memory and the tensor cores; for the integer lanes, since the same day, NVIDIA's table of instruction throughput times each card's multiprocessors and clock, each kind of instruction at its own rate), build B is under 10,000 times serving if its prover reaches about 1.7 to 1.8 % of the L40S's peak rates and 2.6 % of the H200's, and over 20,000 times below about 0.8 to 0.9 % and 1.3 %. At the share the serving run reached of its own rate, the multiples are 6,988 (GPT-2 124M, L40S), 6,273 (Gemma 3 270M, L40S) and 10,759 (GPT-2 124M, H200). On the H200 the integer lanes are 79 % of the time at the peak rates. The shares are assumptions, not bounds. **Open:** the share a prover of this kind reaches, which only timings on a card answer; the work a cell, which the first slice measures on a CPU; the instructions a Goldilocks multiplication and SHA-256 take on a card, which the script assumes; Gemma 3 270M on an H200, for which no serving time is known here. **Run again with the first slice's counts, 7 Dec 2026** (milestone M15; `07-stage4-build-b.md`, section 7; projected): the CPU prover's own counts a unit of work replace the assumed work a cell. The zero-checks take 33.26 multiplications in the extension a cell where 16 were assumed; the batching and the openings do work in the extension that was not counted; SP1's own part grows with the verifier's gas derived again (Q25). Build B is then under 10,000 times serving if its prover reaches 1.98 % of the L40S's peak rates for GPT-2 124M, 2.13 % for Gemma 3 270M, and 2.73 % of the H200's, and over 20,000 times below 0.96 %, 1.04 % and 1.29 %. At the serving run's share of the card's peak rates, which is an assumption and not a bound, the multiples are 8,246, 7,359 and 11,118 times with one instance a lookup argument (Q25, Q35); 13,934, 9,386 and 18,641 times with every side padded; and 9,351, 8,273 and 13,235 times with boxes: all under 20,000. These take SP1's own part from the units and stages of the slice's verifier after Q35, and the prover's counts from the exit test run after Q35 (`../research/runs/M15-q35-rerun.md`), in which the lookup argument is one tree and makes more products a leaf than the 25 instances did (at 14 threads; the run before it, `../research/runs/M15-review-rerun.md`, showed that the counts no longer depend on the threads). The lookup arguments are 44.9 % of the time at the L40S's peak rates. **On a CPU, measured:** the slice's prover took 2.56 s a request at 16 positions and 21.78 s at 1,024 on an Apple M4 Pro laptop, with a peak resident memory of 2.61 GB and 5.89 GB and a peak footprint, which counts compressed pages, of 1.73 GB and 9.54 GB (`../research/runs/M15-exit-test.md`); it predicts no GPU. **Still open:** the share a prover reaches on a card (roadmap item 13); the instructions a unit takes there; the bytes moved, which a CPU does not count. **Timed on two cards, milestone M16, 7 Dec 2026 (UTC)** (`../research/runs/M16-cards.md`; `python3 -I model/m16_cards.py`): the bench of build B's passes, checked bit for bit on each card first, timed each pass on one L40S and one H200. Each unit time measured there, times the full request's counts, with the work the bench does not time (the witness's other operations and the lookups' bytes) still at the serving run's share, which is an assumption and not a bound, puts GPT-2 124M's tensor proof at 15.57 s on the L40S and 13.33 s on the H200, and its multiple of serving at 1,117 and 2,760 times with one instance a lookup argument, 1,834 and 4,461 times with every side padded, and 2,248 and 5,689 times with boxes; Gemma 3 270M's on the L40S at 1,047, 1,681 and 1,985 times (projected; one run on each card, on synthetic input; the L40S's control 1.113, the H200 none). Since Q35, and over the benchmark's serving time of 9 Dec 2026, the script gives 1,114 and 2,037 times, 1,811 and 3,258 times, and 2,219 and 4,154 times for GPT-2 124M, and 1,046, 1,659 and 1,960 times for Gemma 3 270M, with SP1's part derived from the slice's stages after it. **Open after it:** a whole request on a card (roadmap item 14); the work not timed; any other card. **Measured on one L40S, 8 Dec 2026** (milestone M20, `../research/runs/M20-card.md`; measured, one run): this project's prover of build B proved GPT-2 124M's full request with its passes on the card and its witness on 15 CPUs, 16,575 times the serving time of M12's third machine with SP1's part (derived; the control, SP1's smallest compressed proof, at 0.999 times that machine's): over the goal and under B's line. 66.1 % of the request's time was work on the CPUs, the witness and the laying out of the lookups' inputs among it; the card's own time was not taken apart from what waits for it, so the share of the card's peak rates the passes reach is still not measured. **Measured on one H200, 8 Dec 2026** (milestone M21, `../research/runs/M21-card.md`; measured, one run): the same prover, 35,186 times the benchmark's serving time of a reply on an H200 (derived; that serving time asserted, no control), 68.1 % of the request's time on the CPUs. **Split on one L40S, 8 Dec 2026** (milestone M22, `../research/runs/M22-card.md`; measured, one run of each way, the split derived): with every function of the card's table timed, the card worked for 16.520 s of the 397.317 s of M20's way (4.2 %) and the CPUs for 373.587 s (94.0 %); the zero-checks' time was the CPUs laying each domain's inputs out. With the inputs read on the card the same request took 79.454 s, the same proof byte for byte, of which 57.250 s are still the CPUs'. **The exit test with the inputs read on the card, 8 Dec 2026** (milestone M23, `../research/runs/M23-card.md`; measured, one run): the request in 77.656 s and SP1's part in 29.369 s, 4,045 times the serving time of M12's third machine (derived; the control 1.024), within the goal; on the same machine M20's way took 394.475 s. **Served and proved on one H200, 8 Dec 2026** (milestone M25, `../research/runs/M25-card.md`; measured, one proof and one serving run): 111.614 s with SP1's part over 0.013407 GPU-seconds a served reply on the same machine, 8,325 times (derived); over the benchmark's serving time, asserted, 8,085 times; the serving set-up untuned, the card not filled by it. **The CPUs' work made shorter, 9 Dec 2026** (milestones M26 and M27, `../research/runs/M26-card.md`, `M26-h200.md`, `M27-card.md`, `M27-h200.md`; measured, one proof on each machine, and one more on M26's with the trees a state at a time): with the Merkle trees made 16 states of SP1's permutation a call and the witness's cells copied a run at a time, the same proof byte for byte, the request took 37.421 s on one L40S and SP1's part 30.107 s, 2,552 times the serving time of M12's third machine (derived; the control between this machine and M23's 0.953); on one H200 40.422 s and 26.011 s, 4,817 times the serving time measured on the same machine and 4,812 times the benchmark's, asserted, its run of 9 Dec 2026 (derived; the serving set-up untuned, the card not filled by it; over the benchmark's run of 4 Dec 2026, which it replaced, 6,501 times). **Open:** SP1's step, now the largest single part; the Merkle trees and the witness's cells on a card; a serving set-up that fills the card. |
| Q27 | Which commitment to the weights and the activations suits both the prover on the card and the verifier in the guest? **Chosen for build B, 7 Dec 2026** (`07-stage4-build-b.md`, section 2; not built): Reed-Solomon over Goldilocks at rate 1/2, in columns of 2^24 cells, one Merkle tree over the rows, rows hashed with SHA-256 and the tree with SP1's Poseidon2, every claim on a commitment combined into one opening by folding. Chosen for the card: the verifier's gas is under D-024's line with every variant tried. **Open:** whether WHIR replaces the opening; the arity of the fold; no security level is claimed for any parameter. |
| Q29 | In build B, how does the guest bind the model? The recorded programs hash the whole weights file with SHA-256 in the guest for every request (`../plan/DECISIONS.md`, D-009): 1.80 x 10^9 PGU a request for GPT-2 124M (projected at M0's rate, `python3 -I model/m14_verifier.py`), over the band of D-024 by itself. A commitment fixed once per model, such as the root of the weights' tensor commitment published beside the SHA-256 of D-009, costs only its opening, but changes the claim of SPEC-0001. Raised by milestone M14 (`../research/runs/M14-exit-test.md`). **Direction, 7 Dec 2026** (`../plan/DECISIONS.md`, D-025, condition 2; nothing built): the guest hashes no weights for a request. The proof carries `R`, the root of the weights' tensor commitment, fixed once per model. The SHA-256 of the weights file, `H`, the commitment of D-009, stays published, so that anyone can check a weights file against it outside the proof, with a standard tool and at no prover gas. For each model the three of `H`, `R` and the commitment scheme with its version are published, with a script in this repository that recomputes `R` from the weights file. The claim of `SPEC-0001` changes when build B lands: its model commitment becomes `R`, and that `R` and `H` are of one file is checked outside the proof, by recomputing `R`. Roadmap item 9's note writes that change; the recorded programs keep D-009 until then. **Written out, 7 Dec 2026** (`../specs/SPEC-0001-claim.md`, section 10, "for build B"; `07-stage4-build-b.md`, section 5; not built): a claim of build B has a new version of the encoding and `R` as its model commitment; `H` and the identifier of the commitment are published with `R`, and the program fixes the identifier. **Open:** the identifier's exact form, and the script that computes `R`. **Planned, 8 Dec 2026** (roadmap item 14, milestone M18; `07-stage4-build-b.md`, section 12): every array of the weights file laid out in one order and committed; the string of `id`; `tensor root` computing `R` of the whole file; the claim of section 10 written in the tensor workspace, with `crates/claim` unchanged. **Built, 8 Dec 2026** (milestone M18, `../research/runs/M18-model.md`; not yet for a full request): every array of the weights file laid out in `SPEC-0003`'s order, each value once, its sides cut into boxes, and committed in `R` (124,663,300 elements, 2^27 with the padding); `tensor model-root` computes `R` from the file after `crates/model` has checked it; the identifier is the string of `Sizes::id` in `crates/tensor/model/src/gpt2.rs`, which names the commitment's parameters and the layout; build B's claim of section 10 is written in `crates/tensor/model/src/claim.rs`, `crates/claim` unchanged, and a test holds its bytes to `crates/claim`'s, field by field. The guest of M18 hashes no weights. **Open:** publishing `H`, `R` and the identifier for each model, which is the maintainer's. |
| Q30 | Build B: which extension of Goldilocks do the challenges come from? The note takes degree 2, the one M14 measured in the guest. Two of the systems read use degree 3 with the same field. Which the soundness argument needs is not known; degree 3 was not measured in the guest and is not costed on the card (`07-stage4-build-b.md`, section 1). |
| Q31 | Build B: can the cells be cut to the weights file at hand, and is 16 bits the right width of a cell? The counts of the note allow every valid file, with shifts from 1 to 62; a real file's shifts leave most values narrower, so a layout fixed with `R` could commit fewer cells. Not counted. **The first slice, 7 Dec 2026** (milestone M15), did not cut its cells to the file: its layout allows every valid file, and committed 55,735,333 cells at 1,024 positions. Its data show how narrow one product of the real file is: `FC_K` is 45 and the activations' shifts are 6 to 8 (`../research/runs/M15-exit-test.md`). The cells a layout cut to them would save were not counted. |
| Q32 | Build B: tensors whose sides are not powers of two are cut into boxes by the binary digits of each side. That saves the card up to 1.7 times the cells for GPT-2 124M against padding (derived) and costs the verifier more evaluation claims. The first slice pads; whether the full requests use boxes is decided when they are built. **Planned, 8 Dec 2026** (roadmap item 14, milestone M18; `07-stage4-build-b.md`, section 12): boxes, as section 3 decided. **Built, 8 Dec 2026** (milestone M18, `../research/runs/M18-model.md`): every side of GPT-2 124M that is not a power of two (`n_embd` 768, `d_mlp` 3,072, the vocabulary of 50,257) is cut into boxes by its binary digits; a committed column holds only its boxes, and each zero-check is taken over its domain's boxes. A lookup's leaves in its argument's tree still cover every index of its domain's padded side, a leaf (0, 1) outside the boxes: at 512 + 512 tokens that makes 5,291,232,453 leaves (derived, `tensor model-sizes`), where `model/stage4_b.py` counts 3,262,477,312 lookups, and puts the logits' 335,544,320 leaves over the 2^28 an argument takes. **Open:** whether M19 lays a lookup's leaves box by box or cuts a domain across arguments. **Decided, 8 Dec 2026** (milestone M19, [`../research/runs/M19-full.md`](../research/runs/M19-full.md)): a domain whose lookups are more than a piece holds is cut across lookup arguments, one lookup whole in one; each further argument has one more sumcheck, which gives the values of the inputs its lookups read. Every layout that held before holds still. The leaves stay padded, 1.62 times the lookups section 3 counts; laying them box by box is left open (16 % of the full request's proof was its lookup phases on the laptop). |
| Q33 | Build B: how large is the table of exceptions on real requests? A clamp that saturates and a branch of GELU outside its table each look one value up in a small committed table. The note allows 2^20 rows a lookup argument; how many a real request needs was not counted. **The first slice, 7 Dec 2026** (milestone M15): on product 5 of block 0 of GPT-2 124M and this repository's prompt `long1024`, at 16 and at 1,024 positions, no value reached the clamp, and one value was above GELU's table, so the table of exceptions had one row. That is one product of one block on one prompt; a full request was not counted. |
| Q34 | Build B's guest: how much do two cheaper forms of the slice's verifier save? A wide sum for a row's combination, reduced once, as M14's inner product does; and one update of SHA-256 for a whole row, in place of one each 8 bytes. In the first slice the multiply-add measured 2.37 times M14's, and the leaf of a short row up to 5.39 times its price (`07-stage4-build-b.md`, section 8). **Measured, 7 Dec 2026** (both forms made in the slice's verifier and M15's exit test run again, `../research/runs/M15-q34-rerun.md`): the multiply-add 55.2 PGU, from 81.4, 1.61 times M14's; the leaf of a row of 256 elements 28,980.5, from 42,687.9, 1.11 times its price. The leaves of rows of one and four elements hardly change (5.37 and 2.51 times their price): such a row is one block of SHA-256 either way. The slice's guest measured 1.001 and 1.000 times what it did, since its rows are short and most of an opening's gas is its Merkle paths; a full request's rows hold 210 and 327 elements, so the two forms count there (Q25 gives its gas derived again). What is left of the multiply-add's gap to M14's unit fits the way the two were measured: its run reads two more words of input an element for the first time, 20.3 of its 20.9 PGU (derived, not measured apart, `python3 -I model/m15_slice.py`; `../research/evidence/sp1-findings.md`, H16). **Still open:** a fold with fewer reductions, not tried. |
| Q35 | Build B: can the lookup argument's instances be fewer, or combined earlier? The slice had 25. Its verifier read and combined values for each instance at each layer, which made the stage 3.20 to 3.83 times its prediction in the guest. On a card, at the peak rates, the lookup arguments were 43.0 % of the prover's time (`07-stage4-build-b.md`, sections 7 and 8). **What rested on it, 8 Dec 2026** (`07-stage4-build-b.md`, section 4; projected): the slice's lookup stage cost 1,987 PGU an instance-layer (derived from its two sizes). With one instance an argument, a full request's verifier was under D-024's line, and over it for one model or both in the slice's two forms. The same question held, more weakly, for the evaluation claims: the slice's verifier multiplied over the high variables of its point once a claim. **Since M16, 7 Dec 2026 (UTC)** (`../research/runs/M16-cards.md`; projected): with the passes timed on two cards, SP1's own part is about half of GPT-2 124M's projected total in the first form, so the verifier's gas moves the multiple as much as the tensor passes. **Built in the slice, 8 Dec 2026** (`../research/runs/M15-q35-rerun.md`; `07-stage4-build-b.md`, sections 4 and 8): the slice's lookup argument is one tree over its 25 sets of leaves, each a segment at a place that is a multiple of its length, with the tables told apart by a tag on the denominators; its batching computes the factors over the high variables of its point once for all its claims. M15's exit test, run again, passed. The guest's lookup stage measured 0.53 times what it did at both sizes, and 1.18 times what the line of the 25 instances predicted for one tree, because that line spread over the instances the work each layer does once; its batching measured 0.82 times (measured; ratios derived). Priced with the tree's own line, a full request's verifier is under D-024's line in that form (Q25); in the two forms the slice's code gave before Q35 it is 0.57 and 1.20 of D-024's line for GPT-2 124M, 1.01 and 1.51 for Gemma 3 270M (projected). Roadmap item 14 builds the tree's form. With the tree's prover counts the lookup arguments are 44.9 % of the time at the L40S's peak rates. **Still open:** a prover that skips the leaves left over, whose lookup argument made 1.30 times the multiplications in the extension at 1,024 positions; the work of a full request's thousands of segments at the leaves, priced by an assumption; a tamper case of a lookup into one table paid by a row of another, which no case tried. |
| Q36 | Build B: how are the zero-checks of a full request combined? The slice has one zero-check over all its relations, of degree 5, and measured 0.43 to 0.48 of its prediction. Section 4 counts one a domain, of degree 6, for the full requests; their norms and softmax were not built. Open until a slice with them. **Planned, 8 Dec 2026** (roadmap item 14, milestone M17; `07-stage4-build-b.md`, section 12): one zero-check a domain, of degree 6, its relations joined by the powers of one challenge, as section 4 counts them; its gas measured beside section 4's price. **Measured for one block, 8 Dec 2026** (milestone M17, [`../research/runs/M17-block.md`](../research/runs/M17-block.md); `python3 -I model/m17_block.py`): built so for block 0 of GPT-2 124M, 18 domains of degrees 2 to 6, each zero-check joining its relations and the two terms of each of its lookups. In SP1's executor they measured 3.55 times section 4's price at 16 positions and 3.15 times at 128 (section 4 counts 131 and 164 rounds of degree 6 a block, priced at M15's unit). The rounds themselves, 182 and 233 at their own degrees, cost 1.03 times that price; the rest, about two thirds of the measured gas, is reading each domain's values at the point into the transcript and evaluating its relations and lookups there, which section 4's price leaves out (derived, by difference). If a full request's zero-checks cost 3.15 times their price, its verifier's gas would be 1.16 times the figure derived again (projected, with one tree a lookup argument; the same amount is added in the slice's two earlier forms). That is not applied to the note's figures: the ratio falls as the positions grow, and milestone M19 measures a full request's gas. **Measured for the full request, 8 Dec 2026** (milestone M19, [`../research/runs/M19-full.md`](../research/runs/M19-full.md); `python3 -I model/m19_full.py`): at 512 + 512 tokens and a piece of 2^25 the guest's zero-checks, with the 105 sumchecks of cut domains, measured 75,835,983 PGU, 4.37 times section 4's price of the request's zero-checks (6,733 rounds of degree 6 at M15's unit; derived), against M17's 3.55 and 3.15 for one block. |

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
  where that makes no difference to what it compares. It made no difference to the loops either: the
  check built at milestone M3 holds every operand in a 32-bit word and sums results and operands with one
  loop of 18 instructions (`python3 -I model/guest_loops.py`). `SPEC-0002` was rewritten for these operands.
- **The weights file is 3.0 % larger than assumed:** 128,057,104 bytes (measured) against 124.3 MB,
  because it also holds multipliers, biases, LayerNorm parameters, the position table and the two tables
  as int32. Hashing it in the guest projects to 4.36 x 10^8 cycles and 1.62 x 10^9 PGU at the rates
  derived from the M0 run, against 4.23 x 10^8 and 1.58 x 10^9 for the assumed size (projected,
  `model/m1_products.py`).
- **Nothing was learnt about Q1 at M1.** How many instructions the values outside the products cost
  (LayerNorm, requantisation, the tables, the softmax) was left to milestones M2 and M3; the first figure
  is in "What milestone M2 measured" and the measured one in "What milestone M3 measured". The scheme divides three times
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
- Design 2 changes this part too: the checked guest also reads and checks hints. Milestone M3 measured it:
  19.52 cycles per nonlinear value on the same request in the checked guest, and 19.08 on the request of
  512 + 512 tokens (derived; "What milestone M3 measured").

### The instruction counts of `01-baseline.md`

The products of an int8 matrix with activations took 7.010 cycles per multiply-add (derived). The inner
loop is the plain loop of `01-baseline.md`, `lb, lw, mul, add, addi, addi, bne`, with one byte load
replaced by a 32-bit load, because the activations of the integer GPT-2 have up to 14 bits. The compiler
did not unroll it. (`python3 -I model/guest_loops.py` prints the loop from the guest's disassembly; the
command was added at milestone M3 and its output is recorded in `../research/runs/M3-exit-test.md`,
section 4.) The hand-unrolled kernel, 4.875, was not built into the guest, so the lower end of the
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
  of its cycles (projected and derived). Decision P-8, how weights and hints are bound, was open then; D-009
  settled it on 23 Nov 2026 and keeps SHA-256.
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
- Mode checked (design 2) was not built at this milestone and the guest refused it. Milestone M3 built it.

## What milestone M3 measured (22 Nov 2026)

The checked guest: the SP1 program of milestone M2 in a second mode, in which it computes no matrix
product. The host computes every product natively and hands the results over as hints; the guest hashes
all hints, derives its challenges from that digest, the model commitment, the semantics identifier, the
prompt and the reply, and checks every hinted product by a random projection in the field 2^61 - 1 with
two challenge vectors. Everything else it computes itself. What was built is written down in
`../specs/SPEC-0002-checked-matmul.md` (Draft). SP1 6.10.0 (commit `d83ed91`), local executor on an Apple
M4 Pro laptop, nothing proved. Commands and output: `../research/runs/M3-exit-test.md`. Derived and
projected figures: `python3 -I model/m3_checked.py`. These are measurements of this project's guest
program, not a benchmark of SP1.

**None of this is a security claim.** The runs show that honest hints pass and that the changed hints of
the tests are rejected. Whether a wrong hint can pass, and how often, is Q8 and Q9, which this milestone
did not touch.

| Question | Result | Grade |
|---|---|---|
| Does the request of M2 pass in mode checked? | Yes. The guest takes 3,829,264 hinted results for the request of 16 + 16 tokens and commits the SHA-256 of the logits that the native code and the plain guest give. On three small synthetic models the same holds for every request of the tests, and one wrong hinted value in any kind of product makes the guest stop | measured |
| How many cycles? | 3,260,186,740 for 16 + 16 tokens, 4,557,022,592 PGU. The plain guest of M2 on the same request: 24,147,804,228 cycles, 7.41 times more, and 5.06 times more PGU. Like with like, the guest of M3 in mode plain: 24,116,716,849 cycles, 7.40 times more | measured; ratios derived |
| Does the request of the yardstick run? | Yes: 512 + 512 tokens, 195,674,624 hinted values in 782,698,496 bytes, 22,108,731,834 cycles, 31,330,818,140 PGU. Design 1 on that request is projected at 8.60 x 10^11 cycles, 38.9 times more | measured; the comparison derived from a projection |
| Was the estimate right? | `model/designs.py` had 1.28 x 10^10 to 2.60 x 10^10 cycles; the run without its test digest is 2.12 x 10^10. The stop rule of the build plan is 2.6 x 10^11 | estimate against measurement |

### Q2: the multiply-accumulate of the check

One multiply-accumulate is one term of one sum of a check taken with both challenge vectors: an integer
times two field elements, each product added to its own sum. It is the unit the estimates count. Half of
each figure is one field multiplication with its addition.

| Part of the check | Operand | Request of 16 + 16 | Request of 512 + 512 |
|---|---|---|---|
| the pass over a weight matrix, once per matrix | int8 weight | 19.025 | 19.025 |
| the per-token sums of the products with a weight matrix | 32-bit word: a hinted result, or an activation of up to 14 bits | 18.020 | 18.017 |
| the scores check | 32-bit word | 33.394 | 21.427 |
| the mix check | 32-bit word | 19.707 | 18.299 |
| the two attention checks together | | 26.551 | 19.863 |

All figures are cycles per multiply-accumulate, derived from the measured cycles of the regions and from
counts that follow from the dimensions, which the native run of the check also counts as it goes.

- **The guess was 15.** The loops are plain Rust as the compiler left it: 19 instructions for an int8
  weight with a pair of challenges and 18 for a 32-bit word with a pair
  (`python3 -I model/guest_loops.py` prints them from the disassembly of the guest). Products are added
  into a 128-bit integer and reduced once per sum. Nothing was unrolled or tuned.
- **Results and operands cost the same.** A hinted int32 result and a 14-bit activation are both held in
  32-bit words and go through one loop, so there is one figure for the two.
- **The scores check is dearer on short requests.** It keeps a running sum that is reduced at every step,
  50 instructions per entry for the pair, and on a request of 32 positions 88.6 % of the terms of an
  attention check are per position, not per attention pair (derived); on a long request the pairs
  dominate.
- **The spike was right.** M0 measured 19.00 cycles for an int8 with two field elements on a toy loop.
- Not measured: a 32-bit instruction set; one 127-bit field instead of two 61-bit challenges; any tuned
  loop.

`model/designs.py` now takes 19.02, 18.02 and 19.86 for its three terms, the rates of the full request.

### Q1: the values outside the products

Every cycle of the run that is not in a check, a hash or the loading of the weights, over the nonlinear
values `model/designs.py` counts: 19.52 cycles per value on the request of 16 + 16 tokens, 19.08 on
512 + 512 (derived). The plain guest gave 19.77 on the short request. It is the same code, untuned.

On the full request, split by what the cost grows with: 18.57 cycles per value for the part that grows
with the positions (58.3 % of it), 18.64 for the softmax, which grows with the attention pairs (33.5 %),
and 27.00 per logit with the arg-max (8.3 %) (derived). M2 had projected 20.1 cycles per value for this
request from the plain guest.

This is now the largest part of design 2 on GPT-2: 38.08 % of the cycles of the full request. For another
architecture the figure is not known; `model/designs.py` keeps 5 to 40 for Llama 3.1 8B and shows 19.08
beside it as a projection.

### Q3 and decision P-8: the hints, and what binding by SHA-256 costs

- **Reading** the hints costs no cycles, as M0 found: they are one buffer of the input, and the guest looks
  at it as 32-bit integers where it lies.
- **Hashing** them with SHA-256 through SP1's precompile: 3.406 cycles per byte, the rate of the M0 spike
  (derived from measured cycles). For the full request that is 2,666,067,920 cycles (measured), 12.06 % of
  the run.
- **Copying** each value into the output of its product: 1.50 cycles per value (derived).
- Together 15.13 cycles per hinted value, 2.96 x 10^9 for a full request, where the guess was 10^9.
- **Deriving the challenges** costs 389.4 cycles per pair: one SHA-256 of one block gives four entries.
  It is 0.51 % of the full request.
- **In prover gas the binding weighs far more than in cycles.** Hashing the hints and the weights file is
  14.03 % of the cycles of the full request and, with the gas of SHA-256 taken from the M0 run, 36.87 % of
  the gas the run reported; on the short request 14.98 % and 39.91 % (cycles measured, shares derived, gas
  projected). SP1 reports gas for a whole run only, so the gas of the hashes was not measured in this
  guest. The whole run reported 1.417 PGU per cycle on the full request, against 0.955 for the plain
  guest (derived).
- Decision P-8, how weights and hints are bound, was not made at this milestone. SHA-256 was the working
  choice, and D-009 kept it on 23 Nov 2026; the figures are beside P-8 in `../plan/DECISIONS.md`.

Still open under Q3: another hash; hashing 32-bit words; the first-touch memory rows of the hints, which
SP1's report counts per chunk of memory and the cycle count does not show; and Q4, whether prover gas
predicts GPU time on this workload.

### Executor: speed and memory with large hints

| Request, mode checked | Cycles | Hints | Wall time of the execute call | Peak memory footprint |
|---|---|---|---|---|
| 16 + 16 | 3,260,186,740 | 15,317,056 bytes | 37.1 s | 5.69 GB |
| 64 + 64 | 4,536,845,609 | 64,807,168 bytes | 48.2 s | 6.10 GB |
| 256 + 256 | 10,819,522,496 | 315,851,776 bytes | 108.7 s | 11.21 GB |
| 512 + 512 | 22,108,731,834 | 782,698,496 bytes | 222.6 s | 11.98 GB |

Measured, one run each, with gas estimation on; the times in seconds and the GB as
`python3 -I model/m3_checked.py` prints them. The executor ran at 8.80 x 10^7 to 9.96 x 10^7 cycles per
second (derived). The memory grew with the request, on a machine with 24 GB. The input of the full request, weights and hints, is 0.91 GB, 5.3 % of
the 2^34 bytes a guest of SP1 6.10.0 has for its input by default (derived; the limit as read in the
source, `../research/evidence/sp1-findings.md`, section H9).

### Not done

- Nothing was proved. Cycle counts and gas come from the executor.
- No security argument: `SPEC-0002`, section 9, is a sketch. No tamper test on GPT-2 124M at this
  milestone; the wrong hints it tried are on small synthetic models. (Milestone M4 ran the tamper
  tests on GPT-2 124M: the next section.)
- One model, two requests analysed in full, one run each.
- Nothing was tuned: no unrolled loop, no cheaper hash, no cheaper running sum, no change to the code
  outside the products.
- Design 1 was not run on the full request, so the factor of 38.9 between the designs compares a
  projection with a measurement. On the short request both were run with the same program: 24,116,716,849
  cycles in mode plain and 3,260,186,740 in mode checked (measured).
- A batch of requests sharing one pass over the weights was not built. (Built at milestone M12, 28 Nov 2026:
  `../specs/SPEC-0002-checked-matmul.md`, section 10; measured in the executor and, for batches of eight short
  requests, proved on a GPU in `../research/runs/M12-exit-test.md`. The argument for challenges shared by several requests is still not
  written: Q9.)

## What milestone M4 showed (22 Nov 2026)

Tamper tests. The checked guest of milestone M3, unchanged, was run in SP1's executor on GPT-2 124M
with the request of 16 + 16 tokens, each time with one thing changed: a weight, a prompt token, a reply
token or a hint. The question was whether the guest stops, and whether it stops for the reason it
should. SP1 6.10.0 (commit `d83ed91`), local executor on an Apple M4 Pro laptop, nothing proved. Commands
and output: `../research/runs/M4-exit-test.md`. Derived figures: `python3 -I model/m4_tamper.py`. The
cases are listed in `../crates/README.md`, "Tamper tests". These are tests of this project's guest
program, not a benchmark of SP1.

**None of this is a security claim.** A case that passes shows that this change was refused. It shows
nothing about changes that were not tried, and nothing about a prover who chooses a wrong value with
care: that is Q8 and Q9, which this milestone did not touch. Nothing was proved, so no proof was shown
to be rejected either: these are runs of a guest in an executor.

| Question | Result | Grade |
|---|---|---|
| Does a changed weight make the guest fail? | Yes, in each of 3 cases: one bit flipped in the first, the middle and the last byte of the weights file, the claim as it was. The SHA-256 of the file is no longer the commitment, and the guest stops there: after 436,201,320 cycles, 13.38 % of an accepted run, before it loads the file, reads a hint or makes a check | measured; the share derived |
| Does a changed prompt token make it fail? | Yes, in each of 3 cases. With the hints as they were (first and last prompt token): the first check that reads the token's position fails, product 1 of block 0. With hints made again honestly for the changed prompt and the old reply: every check passes and the top-token rule stops the guest, because the model's greedy reply to the changed prompt differs from the old reply at its first token | measured |
| Does a changed reply token make it fail? | Yes, in each of 6 cases: the first, the middle and the last reply token, each with the old hints (the first check of the position that reads the token fails) and with hints made again (the top-token rule stops the guest). The last reply token is read by no position that predicts a reply token; the rule refuses it all the same, and with the old hints so does the check of the last position, which the guest processes although the statement does not need it | measured |
| Does a changed hint make it fail? | Yes, in each of 15 cases: one value of each of the seven kinds of product, at places spread over the blocks, heads and positions; the first and the last hinted value; two neighbours exchanged, and two values far apart; the hints one value short, one value long and one byte short. For a changed value the guest names the check that failed, and it is the check of that value's own product, block, head and position | measured |
| Can a wrong hint go unnoticed by everything but the check? | Yes, and the check notices it. One hinted value was changed by one in a way that the requantisation after it rounds away: the operands of every product, the residual stream after every half block and every logit are what they were, so a guest that took its products from the hints without checking them would compute the same reply. The check of that product rejected it | measured: the comparison natively (`downstream` in `crates/host/src/tamper.rs`), the rejection in the guest |
| Does the guest say why it stopped? | Yes. Every one of the 27 refused cases ended with exit code 1, the code of a panic, committed no public values, and wrote a panic message that names the requirement: the commitment, the count of the hints, the check with its product, block, head and position, or the top-token rule. A case passes only if all of that is as expected, so a guest that stopped for another reason would not pass | measured |
| Does the honest request still pass under the same harness? | Yes: the control ran to its end in 3,260,186,740 cycles and 4,557,022,592 PGU, the figures of milestone M3 for this request, and committed the claim and the digest of the native logits. The guest program is the file of the record of M3 | measured |
| What does the guest not refuse? | A claim about another model. With one weight changed **and the commitment of the claim set to the hash of the changed file**, and hints made again, every requirement is met: the guest accepted, with the other commitment in its public values. It cannot do otherwise, because it does not know which model was meant. Whoever compares the commitment with the published one must refuse it: the verifier of milestones M5 and M6. Likewise a changed prompt to which the model gives the same reply is a true claim and passes, with the changed prompt in the public values (seen on two of the synthetic models, which write one token whatever they read) | measured |
| How wide was the search for a wrong hint that passes? | On three small synthetic models, every hinted value of one request was changed in four ways, one value at a time: 44,116 changed sets of hints in all, and the native check rejected each with the check of the value's own place. On GPT-2 124M a seeded sample of two values of each kind of product, 56 changed sets, natively. A seeded sample of 96 changed values per synthetic model went through the guest. None passed. The native check and the guest are one crate compiled twice, which is why the native sweep says something about the guest; it is not a run of the guest | measured; the total derived |

### Q24: the exit code of a failed check, read at M4 and decided since (D-010)

Every requirement of the guest fails with a panic, which SP1 reports as exit code 1. SP1 has another
code, 3, with which it halts a guest that reads past its input, and its source says what should use it:
"Patches should call this on any hint check that would otherwise panic, so a malicious prover cannot
forge a "panicked" proof by feeding wrong hints." (SP1 6.10.0, `crates/zkvm/lib/src/lib.rs`, lines 28
to 30, at commit `d83ed91`). What was read around it, in the same source, not run:

- A run that ends with a non-zero exit code can be proved. SP1's verifier accepts exit code 0 unless
  the caller asks for another code and the build has a feature called `experimental`.
- So a verifier for this project must accept exit code 0 and nothing else, and must not be built with
  that feature. That holds whichever code a failed check ends with.
- A run of this guest that stopped has committed nothing. A proof of it would name no commitment, no
  prompt and no reply. And the prover chooses the hints, so it can make the guest stop on a true claim.
  Nobody should read a failed run as "the reply is not the model's reply".
- For a verifier that accepts only 0, the choice between 1 and 3 therefore changes nothing. It would
  matter to someone who gave a meaning to a proof with code 1, and this design has no such reader.

Whether the guest should follow SP1's convention all the same was a pending decision
(`../plan/DECISIONS.md`, P-9). It would change the guest program, so the runs of M3 would be recorded
again. On 23 Nov 2026 exit code 1 was kept (D-010).
The full reading is in `../research/evidence/sp1-findings.md`, section H11.

### What SP1's executor tells the host about a guest that stops

- The message of a panic arrives on the guest's standard error, with the source file and line that
  raised it. SP1 hands the host the last 2 KiB of that stream; the messages of this guest are far
  shorter.
- **The exit code is reported only with gas estimation on.** Without it SP1 6.10.0 returns a report
  whose exit code is 0 whatever the guest did (read in the source; measured: the same wrong hint gave
  exit code 1 with gas estimation on and 0 with it off). The tamper tests therefore run with gas
  estimation on. One earlier record printed an exit code for a run without gas estimation
  (`../research/runs/M2-exit-test.md`, section 4, "exit code 0"): that zero said nothing, and what
  showed that the guest ran to its end is the comparison of its public values in the same output. The
  command no longer prints an exit code for such a run.
- A guest that stops has committed whatever it wrote before; this one writes its public values last.

### Not done

- Nothing was proved, so nothing is known about what a proof of a failed run looks like in practice or
  about how a verifier rejects one. Everything about proofs and verifiers above was read, not run.
- No security argument: Q8 and Q9 are where they were. The changes tried are small steps and values
  from a seeded generator that knows nothing of the challenges.
- One request, of 16 + 16 tokens. The request of 512 + 512 tokens was not tampered with; its checks are
  the same code on more positions.
- One changed thing per case, apart from the claim about another model. Combinations were not tried in
  the guest; natively, the order of the requirements was checked for a few pairs
  (`crates/host/tests/tamper.rs`).
- Not every requirement of the guest was run on GPT-2 124M. The cases there reach the commitment, the
  count of the hints, the checks at the places the cases name, and the top-token rule. The claim itself
  was not tampered with beyond tokens and the commitment: another semantics identifier, bytes that are
  not a claim and a token id outside the vocabulary are refused on a synthetic model, with their
  messages (`crates/sp1/tests/tamper.rs`), and so is a weights file that is not valid; none of these
  was run on GPT-2 124M.
- The exit code of a failed check was not changed (Q24).

## What part A of milestone M5 showed (22 Nov 2026)

The first proofs, without a GPU: the checked guest of milestone M3, unchanged, proved with SP1's CPU prover
on a small synthetic model with random weights, and a verifier that needs no weights, no hints and no
prover. SP1 6.10.0 (commit `d83ed91`) on an Apple M4 Pro laptop. Commands and output:
`../research/runs/M5-exit-test.md`, part A. Derived figures: `python3 -I model/m5_proof.py`. These are
measurements of this project's programs, not a benchmark of SP1.

**None of this is a security claim, and none of it is about GPT-2 or a GPU.** A proof that was refused shows
that this change was refused. The time and memory of a CPU proof of 597,503 cycles say nothing about a GPU
proof of GPT-2.

| Question | Result | Grade |
|---|---|---|
| Does SP1 prove this guest? | Yes, on the request of 4 + 5 tokens of `synth-c`, the one of the three synthetic models with the fewest cycles (597,503; `synth-a` 2,114,243, `synth-b` 2,748,708). Compressed: 37.281 s of proving, 1,272,695 bytes. Core: 14.775 s, 2,802,413 bytes | measured, one run each |
| How much memory? | A peak memory footprint of 13.70 GB for the compressed proof, with one SP1 worker of each kind. The peak resident memory, which leaves out compressed pages, was 7.35 GB, and 10.34 GB in another run of the same proof | measured; the GB derived |
| What does the verifier check? | That a compressed proof is about the recorded guest program (the hash of its verifying key), that the run ended with exit code 0, that the public values are those the proof commits to, that SP1's verifier accepts the proof, and that the public values are exactly the claim the caller expects, followed by the 32-byte digest of the logits, which is reported and not required. 0.03 s | measured; what SP1's verifier does was read in its source (`../research/evidence/sp1-findings.md`, section H12) |
| What did it refuse? | Each of 14 changed cases for the expected reason: five changed claims, changed public values, a changed and two truncated proofs, another program, a run that stopped with exit code 1, a core proof, a mock, and a caller who contradicts the request. And sweeps over the honest proof: 16 changed claims, 129 changed public values, 440 places with one bit changed, 27 truncated or extended files, and all 187 values of the statement inside the proof changed one at a time with the digest that binds them made again (8 of those places are that digest itself and change nothing). Every change was refused; of which of them the tests also require the reason is in the transcript, "How to read it" | measured |
| Can a run that stopped be proved? | Yes. With one changed hint the guest stops with exit code 1 and commits nothing; SP1 makes a proof of that run, and its client, its verifier crate and the verifier of this project refuse it. Milestone M4 could only read this | measured |
| Has the program an identity now? | Yes: the hash of its verifying key, `0x0071c455...87fe`, in full in `../crates/verifier/program.txt`, computed by SP1's client from the guest file of the record of M3 and held to it by a test. It was computed on one machine | measured |
| May the card of part B be used as rented? | It is an NVIDIA L40S, and section 2.8 of NVIDIA's driver licence is read as not reaching it; the rental provider's terms were read (Q18; `../research/evidence/sp1-findings.md`, section H13). Open there: what a driver on a rented host is licensed as, and whether a clause on benchmarks reaches a published proving time | read, not legal advice |

What it says about the open questions: nothing about Q8 and Q9, the security of the check; nothing yet
about Q4, whether published rates carry over, which needs the GPU (part B, the next section). P-8 and P-9 were
still pending then, and part A used the working choices: SHA-256, and exit code 1 for a failed check, which
D-009 and D-010 kept on 23 Nov 2026. The verifier accepts exit code 0
and no other, so Q24 changes nothing for it.

### Not done

- No proof of GPT-2, nothing on a GPU. That is part B of milestone M5, made since: the next section.
- One proof of each kind on one machine. How the CPU prover's time and memory grow was not measured.
- No proof that is meant to pass and should not was attempted.
- The verifier was not read by a second person, and it rests on SP1's.

## What part B of milestone M5 showed (made 22 Nov 2026, recorded 23 Nov 2026)

The first proof of GPT-2 124M: the checked guest of milestone M3, unchanged, on the request of 16 + 16
tokens of milestones M2 to M4, proved with SP1 6.10.0's CUDA prover on a rented GPU machine with one NVIDIA
L40S, and verified on the laptop. And, in a second run the same day, the request of 64 + 64 tokens of milestone
M3, the last two rows of the table. Commands, logs and output: `../research/runs/M5-exit-test.md`, part B.
Derived and projected figures: `python3 -I model/m5_proof.py`. These are measurements of this project's
programs, not a benchmark of SP1 or of the card.

**None of this is a security claim.** A proof that was accepted shows that SP1's verifier accepts it for the
recorded program and that its public values are the claim. A proof that was refused shows that this change
was refused. One proof of each of two short requests says nothing about 512 + 512 tokens beyond the
projections; that request was proved since, at milestone M6 ("What milestone M6 showed").

| Question | Result | Grade |
|---|---|---|
| Can the GPU prover prove the checked guest of GPT-2 124M? | Yes: a compressed proof of 1,272,787 bytes. Proving took 1048.124 s, setting up the key 19.284 s, building SP1's client 1.227 s; the first attempt succeeded, for this proof and for the small synthetic one before it (3.214 s of proving, 20.088 s for the key; in the second run 6.171 s and 39.318 s) | measured, one run each |
| Does the verifier accept it without weights or hints? | Yes, on the GPU machine and on the laptop, against the model commitment the repository records: 0.33 s in the first run of the newly built command, 0.03 s in the next | measured |
| What does it refuse of that proof? | Each of 10 changed cases for the expected reason: five changed claims (mode, commitment, semantics identifier, prompt token, reply token), changed public values, one changed bit of the proof, two truncated proofs, and a caller who contradicts the request. Not the sweeps of part A, which were made on the synthetic proof | measured |
| How much memory? | GPU memory in use at most 27,535 MiB over 205 samples, one about every 5 s; SP1's GPU server a peak resident memory of 24,663,805,952 bytes; the proving process 453,980,160. Other processes of the machine were not read | measured; a peak between two samples is not seen |
| What rate is it? | 3,110,497 cycles and 4,347,790 PGU per second of proving, from the cycles and gas of the same request in SP1's executor (M3). Recursion to the compressed proof is included | derived |
| What does it say about 512 + 512 tokens? | 7,108 s by cycles and 7,206 s by PGU at that rate; 64 + 64 tokens 1,459 s. Proving need not grow in proportion to either. (512 + 512 tokens proved since, at M6: "What milestone M6 showed") | projected |
| What did the request of 64 + 64 tokens take? | A compressed proof of 1,273,171 bytes in 1441.584 s of proving and 20.610 s for the key, at the first attempt; GPU memory in use at most 27,407 MiB over 281 samples, SP1's GPU server 25,245,364,224 bytes, the proving process 553,431,040. The verifier accepts it on the laptop and refuses the same 10 changed cases of it for the expected reason | measured, one run |
| What does that say beside the first? | 3,147,125 cycles and 4,401,521 PGU per second; 0.988 times the 1,459 s projected from 16 + 16 tokens. At its rate 512 + 512 tokens are 7,025 s by cycles and 7,118 s by PGU. Two requests, one run each: how much of the difference is the request and how much the run is not known | derived; the last two projected |

**Q4, whether a published rate carries over: not settled, and the rates of two proofs on one model of card do
not settle it.** What can be put beside them:

| Rate, cycles per second | Card | Workload | SP1 | Grade |
|---|---|---|---|---|
| 3,110,497 | 1 NVIDIA L40S, rented | this project's checked guest, 16 + 16 tokens, recursion included | 6.10.0 | derived |
| 3,147,125 | 1 NVIDIA L40S, rented | the same, 64 + 64 tokens | 6.10.0 | derived |
| 7.83 M per GPU | 2 RTX 5090 | Ethereum blocks | 6.3.1 | asserted (ethproofs), `01-baseline.md`, section 3.4 |
| 2.37 M | 1 NVIDIA L40S | 516 worst-case Ethereum blocks | 5.2.3, the generation before | measured by a third party, recomputed here; same place |

Those of this project and any other, and the other two, differ in at least two of card, workload and release,
so no conclusion is drawn from a pair of them. And in these proofs the GPU was not busy all the time: over the
205 samples of the first `nvidia-smi` gave 0 % utilisation in 75 and 90 % or more in 32, 36.8 % on average, over
the 281 of the second 0 % in 99 and 90 % or more in 35, 36.5 % on average (samples measured, averages derived).
What the proving waited for was not measured. SP1's documentation, about the
proving rate in gas for its own clusters, says "~2 million PGU/s ... per GPU node" for the RTX 4090 and 5090
(`01-baseline.md`, section 3.4; asserted, version not stated): another card again, and figures of 4,347,790
and 4,401,521 for this one (derived) neither confirm nor contradict it.

### Not done

- The request of 512 + 512 tokens was not proved. That is milestone M6, the next section.
- One proof of each of the two requests, so how the time of one varies from run to run is not known. The
  small synthetic proof was made twice, with 3.214 s and 6.171 s of proving (measured).
- What limited the proving rate, the total memory of the machine, the use of `/dev/shm` and the time of the
  stages inside proving were not measured.
- The cause of any difference between the rates above.
- No proof that should not pass was attempted.

## What milestone M6 showed (23 Nov 2026)

The full request of the yardstick, 512 prompt and 512 reply tokens with a greedy reply, on GPT-2 124M: the
checked guest of milestone M3, unchanged, proved with SP1 6.10.0's CUDA prover on a rented GPU machine with one
NVIDIA L40S, a machine whose set-up log prints the same card, driver, system and processors as that of part B,
and verified on the laptop. Commands, logs and output: `../research/runs/M6-exit-test.md`. Derived figures:
`python3 -I model/m5_proof.py --m6`. These are measurements of this project's programs, not a benchmark of SP1
or of the card.

**None of this is a security claim.** An accepted proof shows that SP1's verifier accepts it for the recorded
program and that its public values are the claim; a refused one shows that this change was refused.

| Question | Result | Grade |
|---|---|---|
| Can the GPU prover prove the full request? | Yes: a compressed proof of 1,276,755 bytes, 4,186 of them public values. Proving took 6358.076 s, setting up the key 17.022 s, building SP1's client 0.993 s; the first attempt succeeded, for this proof and for the small synthetic one before it (2.792 s of proving, 17.060 s for the key) | measured, one run |
| Does the verifier accept it without weights or hints? | Yes, on the GPU machine and on the laptop, against the model commitment the repository records and the tracked request `tests/requests/gpt2-512x512.txt`: 0.51 s in the first run of the newly built command, 0.03 s in the next. The digest of the logits in its public values is the one the guest gave for this request in SP1's executor at M3 | measured |
| What does it refuse of that proof? | Each of the same 10 changed cases for the expected reason: five changed claims (mode, commitment, semantics identifier, prompt token 0, reply token 511), changed public values, one changed bit of the proof, two truncated proofs, and a caller who contradicts the request | measured |
| How much memory? | GPU memory in use at most 27,249 MiB over 1241 samples, one about every 5 s; SP1's GPU server a peak resident memory of 32,282,886,144 bytes; the proving process 2,487,296,000. Other processes of the machine were not read | measured; a peak between two samples is not seen |
| What rate is it? | 3,477,268 cycles and 4,927,720 PGU per second of proving, from the cycles and gas of the same request in SP1's executor (M3); recursion to the compressed proof is included | derived |
| Against the projections | 0.895 times the 7,108 s that the proof of 16 + 16 tokens projects by cycles and 0.882 times its 7,206 s by PGU; 0.905 and 0.893 times the 7,025 s and 7,118 s of the proof of 64 + 64 tokens. Proving grew less than in proportion to the cycles; with one run per request, how much of that is the request and how much the run is not known | derived; the projections projected |
| Was the GPU busy all the time? | No: 0 % utilisation in 317 of the 1241 samples, 90 % or more in 228, 45.4 % on average over the samples | samples measured, average derived |

**Q4: still not settled.** The rate of the full request joins the two of part B: three rates of one program on
one model of card, against published rates of other cards, workloads or releases. The GPU was at 0 % in 317 of
the 1241 samples here too (measured), and what the proving waited for was not measured.

**The yardstick for GPT-2 124M.** Its proving side is measured once: 6358.076 s of one L40S. Its serving side,
the GPU-seconds to serve the same request, was not measured at this milestone, and the machine was given back,
so no cost-versus-serving multiple for GPT-2 124M was stated then. It was measured afterwards: "What the serving
run showed", below.

### Not done

- One proof of the full request. How its time varies from run to run is not known; the small synthetic proof,
  made three times on such machines, took 3.214 s, 6.171 s and 2.792 s of proving (measured).
- What limited the proving rate, the total memory of the machine, the use of `/dev/shm`, the limits of the
  container and the time of the stages inside proving were not measured or not recorded.
- The serving time of GPT-2 124M, so the multiple of the yardstick for it. Measured afterwards, on another
  machine with the same model of card ("What the serving run showed").
- Another card, another driver, another release of SP1; SP1's `--log`.
- The sweeps of part A of M5 were not made on this proof, and no proof that should not pass was attempted.

## What the serving run showed (23 Nov 2026, recorded 24 Nov 2026)

The other half of the yardstick for GPT-2 124M: the float GPT-2 124M of OpenAI's release, in bfloat16, served
with vLLM 0.11.0 on a rented machine with one NVIDIA L40S, the model of card of the proofs of M5 and M6, at full
load: random prompts of n tokens and greedy replies of exactly n tokens, for n = 16, 64 and 512, every request
handed to the engine at once, three timed runs at each of two levels of concurrency. Commands, logs and output:
`../research/runs/serving-time.md`. Derived figures: `python3 -I model/serving.py`.

| Question | Result | Grade |
|---|---|---|
| How long does serving one reply take, at full load? | 4.1684 x 10^-4, 1.4106 x 10^-3 and 3.0962 x 10^-2 GPU-seconds for 16 + 16, 64 + 64 and 512 + 512 tokens: 38,384, 45,369 and 16,536 reply tokens per second, the mean of three runs at the faster of the two levels | wall times measured; the rest derived |
| What is the multiple of each proof? | 2.51 x 10^6, 1.02 x 10^6 and **2.05 x 10^5** for the full request: the proving times of M5 and M6 over those figures. Over all six serving runs: 2.51 x 10^6, 9.69 x 10^5 and 2.04 x 10^5 | derived; proving measured, one proof each |
| How much do the runs vary? | At the faster level the slowest of three runs took 1.110, 1.005 and 1.008 times the fastest; b at the level 1024 was 0.901 to 0.994 times b at 256 | derived |
| One request served alone? | 0.0212, 0.0705 and 0.6273 s on average; proving over these is 4.93 x 10^4, 2.04 x 10^4 and 1.01 x 10^4. A figure of latency, not of the yardstick | measured runs, means derived |
| Was the GPU busy? | Not fully: 67.7 % utilisation on average over the 1,335 samples taken while a model was loaded, which include loading, warming up and the requests served alone; 90 % or more in 4 of them | samples measured, average derived |

What it says, and what it does not:

- **The multiple is of one L40S over one L40S**, not the benchmark's figure, which serves on an H200; no
  conversion is applied (Q7 stays open).
- **Different arithmetic on the two sides**: the float model was served, the integer model of
  `../specs/SPEC-0003-integer-gpt2.md` was proved. Serving an integer GPT-2 was not tried.
- **The proving time leaves out generation**, which the yardstick counts in: the reply and the hints were made
  before the proof.
- **The serving set-up was not tuned.** vLLM's defaults apart from the record's settings; no FlashInfer; CUDA
  graphs for batches of up to 512 requests; the GPU rarely at 90 % or more. A busier server would lower the
  serving time and raise every multiple here; by how much was not measured.
- **The short requests have the largest multiples** because a proof has costs paid once whatever the length:
  from 16 + 16 tokens to 512 + 512, serving one reply takes 74.3 times as long and proving it 6.07 times
  (derived).

### Not done

- The benchmark's card, software and settings for serving; an H200.
- A tuned server, or a measure of what the serving waited for.
- Repeated proofs, so how the proving side of the multiple varies is not known.
- What the rental cost is not recorded here.

## What milestone M7 showed (24 Nov 2026)

A cheaper guest, measured in SP1's executor: the digest of the hints by SP1's Poseidon2 (decision D-011), the
guest's digest of the logits by the same sponge, and the code outside the products tuned without changing an
integer. Each change was its own program, measured on the requests of 16 + 16 and 512 + 512 tokens. Commands
and output: `../research/runs/M7-exit-test.md`. Derived figures: `python3 -I model/m7_guest.py`. Nothing was
proved.

| Question | Result | Grade |
|---|---|---|
| Q3: what does binding the hints cost, by hash? | On the full request, against SHA-256 over the same hints, Poseidon2 took 23.54 % less prover gas and Keccak-256 1.59 % less; Keccak-256 took the fewest cycles, 0.912 per byte of hints, against 1.667 for Poseidon2 and 3.406 for SHA-256 | gas and cycles measured; shares and rates derived |
| Did D-011's condition hold? | Yes: at least 10 % less gas was asked for, and 23.54 % less follows from the gas measured with each hash. The hints and the digest of the logits stay on Poseidon2; the model commitment, the seed and the challenges stay SHA-256 | derived |
| What did all three changes give? | 18,836,985,890 cycles and 21,618,071,690 PGU on the full request, 14.80 % and 31.00 % below the program of M3; 4.61 % less gas on 16 + 16, where the SHA-256 of the weights file weighs most | measured; shares derived |
| Q4: does prover gas predict proving time on a GPU? | Still open. The program of M7 has 31.00 % less gas and 14.80 % fewer cycles than the program that M5 and M6 proved, so a proof of it on the same card tells the two predictors apart better than the three proofs of one program did. That is milestone M8 | open |

What it says, and what it does not:

- **Cycles and gas moved apart.** Keccak-256 took fewer cycles than Poseidon2 and far more gas, and the
  tuning of step 3 saved 6.03 % of the cycles of the full request and 3.79 % of its gas (derived). In SP1's
  gas a precompile is priced by the rows of its chip and a cycle by its kind of instruction
  (`../research/evidence/sp1-findings.md`, section H14), so which of the two to minimise depends on which one
  the proving time follows: Q4.
- **The code outside the products is the next cost.** In the program of M7 its regions are 36.63 % of the
  cycles of the full request, against 36.45 % in the program of M3, because the other changes took cycles
  away elsewhere too; the softmax rows alone are 12.23 % (derived). The tuning stopped by the plan's
  rule, when the next region would have saved under 1 % of the cycles; more would take a change of method,
  not of loops.
- **No security claim.** The hash of the hints changed, and the sketch of `../specs/SPEC-0002-checked-matmul.md`,
  section 9, now has to be read with SP1's Poseidon2 sponge in it; nothing here analyses that sponge.

## What milestone M8 showed (24 Nov 2026)

The program of M7 proved on a rented NVIDIA L40S, on a machine with the same hardware as the proofs of M5 and M6,
once on the request of 16 + 16 tokens and once on the full request, with the CPU use and the container's CPU quota
recorded beside the GPU samples. Commands and output: `../research/runs/M8-exit-test.md`. Derived figures:
`python3 -I model/m5_proof.py --m8` and `python3 -I model/serving.py --proofs research/runs/M8-exit-test.md`.
After M8 the program of M7 proved the request of 64 + 64 tokens once too: `../research/runs/M8-64x64.md`, derived
by `python3 -I model/m5_proof.py research/runs/M8-64x64.md --against research/runs/M5-exit-test.md` and `python3 -I
model/serving.py --proofs research/runs/M8-64x64.md`.

| Question | Result | Grade |
|---|---|---|
| Q4: does prover gas predict proving time on a GPU? | Better than cycles between the two programs, not exactly, and within the program of M7 not always. Against the program of M3, the program of M7 proved the full request in 0.735 times the time, with 0.690 times the gas and 0.852 times the cycles; 16 + 16 tokens in 0.852 times, with 0.954 and 0.978; and, after M8, 64 + 64 tokens in 0.835 times, with 0.863 and 0.935. Within the program of M7, the full request took 1.052 times what the proof of 16 + 16 projects for it by gas and 0.886 times by cycles; for 64 + 64 tokens that proof projects 1,126 s by gas and 1,188 s by cycles, and the proof took 1204.220 s, nearer the projection by cycles. One proof of each request and program (`../research/runs/M8-64x64.md`) | proving times measured; projections projected; ratios derived |
| What does the multiple of serving cost become? | 1.51 x 10^5 for the full request, from 2.05 x 10^5; 2.14 x 10^6 for 16 + 16 tokens, from 2.51 x 10^6; after M8, 8.54 x 10^5 for 64 + 64 tokens, from 1.02 x 10^6; one L40S over one L40S. At M9, on a better machine with SP1's settings, 8.02 x 10^4 for the full request (`../research/runs/M9-exit-test.md`) | derived |
| What does the GPU wait for? | Not answered. The GPU was at 0 % in 24.3 % of the samples of the full request. In the seconds before those samples SP1's GPU server had been working on the CPUs about as much as before the samples with the GPU busy, and the client was idle; whether the GPU waited for that work, for copies between memory and card or for something else, the samples cannot tell. Over the readings of the container's counters during the proof, from 180 s to 4,681 s after its start, the container reached its CPU quota in 11.2 % of its periods; whether that held the GPU back, the readings, a minute apart, cannot show. SP1 prints nothing during the proof at the level info, and the server's source is not in cargo's registry. **Answered in part at M9** (`../research/runs/M9-exit-test.md`, section 9): the server, read in its source in SP1's repository (`../research/evidence/sp1-findings.md`, section H15), has one permit for the card, and its lines at level debug show that with SP1's defaults the GPU was idle mostly while no proof held it, every core worker being on a step on the CPU; with eight core workers the permit was held 98.8 % of the proving of 16 + 16 tokens and 99.5 % of the full request. How much of the time inside the permit the card computed is not established | samples measured; shares derived; the rest not established |

What it says, and what it does not:

- **The cheaper guest gave a cheaper proof, in one proof of each.** The program of M7, with 31.00 % less gas,
  proved the full request in 0.735 times the time of the program of M3, on the same hardware, and the multiple of
  serving cost fell with it. How much of a ratio of two single proofs is the program and how much the run is not
  established; the container of part B of M5 had the same CPU quota as that of M8, as the record of that run
  gives it, and that of M6 was not recorded.
- **The GPU still waits about as often.** The share of samples with the GPU idle hardly changed (24.3 % against
  25.5 %). Finding what the GPU waits for needs the GPU server's source or a finer log than SP1's level info, and
  is not part of M8. Milestone M9 read the source and raised the log: see the row above.
- **No security claim.** Nothing about the check or the digests changed at M8; the proofs are of the program of M7.

## What milestone M13 measured (29 Nov 2026)

The cost of an inner-product precompile in SP1, without building one. SP1 6.10.0's source was read
(`../research/evidence/sp1-findings.md`, section H17), and the check's sums were run through SP1's 256-bit
multiply-add in a variant of both programs that is never the recorded program, in SP1's executor. Commands and
output: `../research/runs/M13-exit-test.md`. Derived figures: `python3 -I model/m13_precompile.py`. Nothing was
proved; no security claim.

| Question | Result | Grade |
|---|---|---|
| Q2: what does one multiply-accumulate of the check cost? | In prover gas, as well as in cycles: the loop's 18 instructions (17.5 in the pass) cost 16.267 PGU (15.880 in the pass) by the tables of their rows. Through SP1's 256-bit multiply-add, one call a term with both challenges in two lanes of 128 bits, a term takes 11 instructions and 17.3 to 17.4 PGU in the pass and the sums of the products with a weight matrix, and 11.4 to 14.2 instructions and 17.5 to 19.6 PGU in the attention checks: fewer cycles, more gas. A dedicated table would cost from 2.277 PGU a term (the arithmetic in limbs of 8 bits and three reads of a word with its bytes, an estimate) to 9.047 (a row as wide as the 256-bit table), and the cost of its call shared by its terms | derived from the programs' disassembly and SP1's tables; the variant's runs measured |
| Beside Q2: what does SP1 charge for the memory such a loop reads? | A word read the first time in a shard costs 10.168 PGU (one row of `MemoryLocal`, two of `Global`), for an instruction and for a call whose events stay in its shard alike; a deferred call's words are counted again when an instruction next touches them in the sharding, though not in the gas model (H17). For the gas model the "shard" is a chunk of 2^27 memory entries (`sp1-core-executor`, `src/opts.rs`, 23 to 35). The variant's arrays of challenges, four words a pair where the loop reads two, and its 20 memory accesses a call against the loop's 3 a term, are the likely reason it costs 5.3 % and 5.2 % more gas on the full requests than the instructions alone predict, half and more of its change in gas (a reading, not measured) | read; derived |

- **Q2 for the 32-bit side** is still open: SP1's guest set is 64-bit, and no 32-bit zkVM was tried.
- **A new question:** whether to build the dedicated table in a fork of SP1. Decided on 29 Nov 2026: after the
  release, in public (`../plan/DECISIONS.md`, D-020 and D-023; `../research/runs/M13-exit-test.md`). Since
  7 Dec 2026 it waits as the fallback behind build B of Stage 4 (D-025; `../plan/ROADMAP.md`, "Later", item 2).
  Since 14 Dec 2026 it is dropped, and build B is stage 3 (D-027; `../plan/ROADMAP.md`, "Dropped").
