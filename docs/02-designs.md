# 02. Four designs, and what each costs

Written 20 Nov 2026, updated 22 Nov 2026 after milestone M3, 23 Nov 2026 after milestones M5 and M6,
24 Nov 2026 with the time to serve GPT-2 124M, and 29 Nov 2026 with the costing of design 3 (milestone M13).
Design 1 is derived in `01-baseline.md`.
**The figures for designs 2 to 4 are rough estimates**, with one exception: design 2 was built for GPT-2
124M and run in SP1's executor on 22 Nov 2026 (milestone M3), so its cycle counts for that model are
measured; two short requests of it were proved on a GPU the same day (milestone M5), and the full request of
512 + 512 tokens on 23 Nov 2026 (milestone M6), once each ("Design 2, proved on a GPU" below); with the time
to serve GPT-2 124M, measured on the same model of card, that gives GPT-2 124M a multiple derived from measurements
("The multiple for GPT-2 124M" below). Everything else is printed by `python3 -I model/designs.py`. Three inputs of
design 2 that were guesses until then are now rates derived from the cycles measured on that guest: the
cycles of one multiply-accumulate of the check, of one hinted value, and of everything that is not a
matrix product.
For Llama 3.1 8B the first two are used as a projection and the third stays an assumption (the list is
at the end). Treat the Llama figures as the reason to run an experiment, not as its result.
Llama 3.1 8B is Meta's model, released under Meta's Llama 3.1 Community License Agreement; `scripts/m30-setup.sh`
downloads it from Meta's repository, and whoever runs that script is bound by it.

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
84.6 ps per tree-level element, 134.7 ps per committed element, 297.0 ps per lookup. They are used here only as
inputs to this repository's estimates, as the measured unit costs of a purpose-built GPU prover; nothing below is a
benchmark of tessera, which was not built for this workload:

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

### In short, with the figures

This part was the README's section "How it works: check the products, do not compute them" until 14 Dec 2026, when
the README was cut down to the current design, build B; it was moved here unchanged but for its links.

Almost all the work of a transformer is matrix products: 97.26 % of the cycles when GPT-2 124M ran as plain code
in the zkVM, on 16 + 16 tokens (cycles measured, share derived). Proving them one multiply-add at a time is what
makes a zkVM slow, so the program in the zkVM does not compute them. The host computes every product outside and
hands the results in as hints; the program checks each one and computes only the rest.

<p align="center">
  <img src="figures/how-a-reply-is-proved.svg" width="100%"
       alt="How one reply is proved. The untrusted host runs the integer model natively and writes down every matrix product as a hint. The guest program in SP1's zkVM requires the weights file to hash to the published commitment, hashes all hints and derives its challenges from that hash, checks every hinted product by a projection onto the challenges, and computes the rest. One proof of about 1.3 MB goes to a verifier on a laptop, which answers VERIFIED or REFUSED with the reason.">
</p>

<p align="center">
  <img src="figures/the-check.svg" width="100%"
       alt="Checking one matrix product instead of computing it. Computed: m times n multiply-adds for every token position. Checked: once per matrix v = r W, then per position r y = v x, which is m plus n multiply-accumulates. Every check is made twice, in the integers modulo 2^61 - 1. No security claim.">
</p>

The check is a variant of Freivalds' check (1977): mix the result with random numbers and compare it with the
same mix of the inputs, far cheaper than redoing the product. In Freivalds' check the verifier picks the random
numbers; here the program derives them from a hash of all the hints, and whether that keeps the original
guarantee is open, hence no security claim ([`SPEC-0002`](../specs/SPEC-0002-checked-matmul.md), a draft). SP1
itself is unchanged; the check is a library in the program. On 16 + 16 tokens, checking took 7.40 times fewer
cycles than computing (derived from measured runs). None of these ideas is new ([prior art](03-prior-art.md));
what this repository adds is a built and measured version on a general-purpose zkVM, for two real models.

**Build B** moves all of the model's work out of the zkVM. This project's prover, on a GPU machine, commits to
every value of the forward pass (Merkle trees), proves the matrix products with sumchecks and the rest with lookup
arguments and zero-checks. A program inside the unchanged zkVM verifies that tensor proof, and SP1 proves that run,
so the verifier on the laptop still checks one SP1 proof ([`07-stage4-build-b.md`](07-stage4-build-b.md)).
Whether the tensor proof is sound is part of the argument not yet written.

### The check, in detail

For `Y = X W^T` with `X` of T rows (tokens), the guest receives `Y` as a hint, derives a random vector `r`
from a hash, and checks `Y r = X (W^T r)`. The cost is one pass over the weights per proof, plus terms linear
in T, instead of T passes. Draft specification: `specs/SPEC-0002-checked-matmul.md`, which since milestone
M3 describes what was built for GPT-2 124M. It makes no security claim.

Cycles for one Llama 3.1 8B request (projected). The rates of the check, of the challenges and of the
hints are the ones derived from the cycles measured on the checked guest of GPT-2 124M, where one multiply-accumulate of the
check, taken with both of its two challenges, costs 18 to 20 cycles and one hinted value 15.13
(`python3 -I model/designs.py` prints them). The field arithmetic and the hash are the same code whatever
the model, so they carry over as a projection. The cost of a nonlinear value does not carry over and
stays an assumption: Llama's other operations differ (RMSNorm, SiLU, rotary embeddings, a gated MLP with
an elementwise product), and no integer scheme has been defined for it.

| Term | Cycles |
|---|---|
| Weight pass, once per proof | 1.43 x 10^11 |
| Per-token terms of the check | 5.0 x 10^10 |
| Attention products, checked the same way | 3.2 x 10^10 |
| Deriving the challenges | 1.0 x 10^9 |
| Reading and hashing the hints | 3.2 x 10^10 |
| Hashing the weights against the model commitment, once per proof | 2.6 x 10^10 |
| 5.5 x 10^9 nonlinear values as ordinary code, at 10 instructions each (assumed) | 5.5 x 10^10 |
| **Total** | **3.4 x 10^11** (against 3.7 x 10^13 for design 1) |

Before milestone M3 this table had 2.5 x 10^11. Three things raised it. The multiply-accumulate was
guessed at 15 instructions and measures 18 to 20. The hints were guessed at 1.5 x 10^10 cycles. And the
formula now has two terms it lacked, because the guest that was built does both: it hashes the weights
file, and it derives its challenges. How the weights are bound was decided on 23 Nov 2026: SHA-256, as built
(`plan/DECISIONS.md`, D-009, which settled P-8); the term prices it, SHA-256 over one byte per weight.

| Rate used | Multiple, one request | Multiple when a large batch shares the weight pass and the weights hash |
|---|---|---|
| Airbender, 35.1 M cycles/s | 2.05 x 10^5 to 3.33 x 10^5 | 9.43 x 10^4 to 2.22 x 10^5 |
| OpenVM, 19.4 M | 3.72 x 10^5 to 6.02 x 10^5 | 1.71 x 10^5 to 4.01 x 10^5 |
| SP1, 7.83 M | 9.21 x 10^5 to 1.49 x 10^6 | 4.23 x 10^5 to 9.93 x 10^5 |

The ranges span 5 to 40 instructions per nonlinear value. With the 19.08 cycles per nonlinear value
derived from the run of GPT-2 124M put in that place, the first row would be 2.57 x 10^5 and 1.45 x 10^5 (projected; a
figure of another architecture, shown for scale). Summary: 2 x 10^5 to 3 x 10^5 at the best published
single-GPU rate read on 20 Nov 2026, against 2.45 x 10^7 for design 1 at the same rate (`01-baseline.md`), with no change to
any prover.

Design 2 also inherits every zkVM speed-up without further work.

## Design 3: one generic precompile for inner products

The figures of this section are the first estimate, for Llama 3.1 8B at published prover rates, made before
anything was proved. For GPT-2 124M and Gemma 3 270M, milestone M13 measured SP1's own 256-bit multiply-add in the
place of the sums and projected a dedicated table from the measured runs: "From design 2 to design 3" below.

If inner products cost nothing and the nonlinear values stay ordinary code:

| Instructions per nonlinear value | Airbender, 35.1 M | OpenVM, 19.4 M | SP1, 7.83 M |
|---|---|---|---|
| 5 | 1.8 x 10^4 | 3.3 x 10^4 | 8.2 x 10^4 |
| 10 | 3.6 x 10^4 | 6.6 x 10^4 | 1.6 x 10^5 |
| 40 | 1.5 x 10^5 | 2.6 x 10^5 | 6.5 x 10^5 |
| 19.08, the figure derived from the run of GPT-2 124M (projected) | 6.9 x 10^4 | 1.3 x 10^5 | 3.1 x 10^5 |

This is a lower bound for design 3, since the precompile itself is not free, and it leaves out the hints
and the hashing, which design 3 still pays. On GPT-2 124M, where design 2 was measured, the parts of a
full request that a free inner product would remove are the pass over the weight matrices, 10.63 % of the
cycles, the per-token sums, 14.43 %, and the two attention checks, 9.15 % and 7.82 %. Hashing the hints
and the weights is 14.03 %, and everything that is not a product 38.08 % (derived,
`python3 -I model/m3_checked.py`). Once the matmuls are checked rather than computed, the nonlinear values
and the hashing weigh as much as the check itself.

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
weight opening and the matmul argument added, "10^3 to 10^4 class" is the honest summary. For scale, the
benchmark measured one hand-built prover of this proof style at 1,317, on a different model (release v1.0).

What design 4 keeps that an operation-library prover does not: an operation with no precompile still works
as ordinary code. A new architecture is slower until its operation is added, never blocked.

### What M14 measured: verifying a tensor proof in the guest

Milestone M14 (7 Dec 2026, `../research/runs/M14-exit-test.md`) costed the other way to keep tensors outside the VM:
a proof of the tensor work made beside the zkVM, which the guest only verifies (build B of `../plan/DECISIONS.md`,
D-024). It measured the pieces of such a verifier in SP1's executor and added them up for a full request
(`python3 -I model/m14_verifier.py`). Nothing was proved and no tensor prover exists: the counts of claims and
openings are of a proof not yet built. The two opening costs use SP1's own parameters (asserted); no security level
is claimed for either.

| Verifying a full request in the guest, 512 + 512 tokens | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| Few queries (WHIR, SP1's `big_beautiful_whir_config`) | 8.70 x 10^6 PGU | 1.46 x 10^7 PGU | derived |
| Many queries (BaseFold, SP1's core parameters) | 1.83 x 10^7 PGU | 2.28 x 10^7 PGU | derived |
| Against the full request of M12 | 0.041 % and 0.085 % | 0.038 % and 0.060 % | derived |

These figures are under 3 x 10^8 PGU, the band in which D-024 points to build B, on two conditions:
- **Two openings a request.** The evaluation claims on each commitment are reduced to one opening. With one opening
  per claim, GPT-2 124M costs 4.92 x 10^9 to 9.80 x 10^9 PGU.
- **A commitment fixed once per model.** The guest checks a commitment of the weights fixed once per model. Hashing
  the weights file with SHA-256 for every request, as the check of D-009 does now, costs 1.80 x 10^9 PGU by itself
  (projected).

So a tensor store outside the VM costs the VM little to check. What the tensor proof costs to make is open
(`05-open-questions.md`, Q26). How the guest binds the model was decided in direction by D-025 and is written out
in `07-stage4-build-b.md`, section 5: the proof carries the root of the weights' tensor commitment, fixed once per
model. Open: the identifier's form and the script that computes the root (Q29).

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); whoever
runs `scripts/m10-setup.sh`, which downloads it, is bound by them.

## What a faster VM would do (projection)

A VM whose cycle costs 5 committed elements and 5 lookups at tessera's measured unit costs would take 2.16 ns
per cycle, 13 times faster than the best self-reported zkVM rate read on 20 Nov 2026 (`01-baseline.md`). Nothing like it exists. At that rate:

| Design | Multiple |
|---|---|
| 2, one request | 1.6 x 10^4 to 2.5 x 10^4 |
| 2, large batch | 7 x 10^3 to 1.7 x 10^4 |
| 3 (lower bound) | 1.4 x 10^3 to 1.1 x 10^4 |

## A small first target: GPT-2 124M

Same request shape (512 + 512 tokens). Design 2 was run for it: the cycles are measured, the GPU times
of the table are projections from published prover rates. It was also proved once, on one
NVIDIA L40S, at milestone M6; that measurement is in "Design 2, proved on a GPU" below and replaces no row,
because no row is for that card. The table gives GPU time and no money: until 27 Nov 2026 it also gave
dollars at a rental index per RTX 5090-hour, which were taken out (`../plan/DECISIONS.md`, D-014). The
published rates were reported on RTX 5090 cards. Whether such a card can be used as rented is open: NVIDIA's
driver licence limits GeForce drivers to hardware the user owns, outside data centres
(`05-open-questions.md`, Q18). No rental price of any card is recorded in this repository.

| Rate used | Design 1, estimate | Design 1, projected from its run on 16 + 16 tokens | Design 2, from its measured cycles |
|---|---|---|---|
| Airbender, 35.1 M | 4.5 GPU-hours | 6.8 GPU-hours | 10 GPU-minutes |
| OpenVM, 19.4 M | 8.1 GPU-hours | 12.3 GPU-hours | 19 GPU-minutes |
| SP1, 7.83 M | 20.1 GPU-hours | 30.5 GPU-hours | 47 GPU-minutes |

This table is not a benchmark of Airbender, OpenVM or SP1, and none of them was run to produce it. It
applies the rate each project reports for its own prover, on Ethereum blocks, to cycle counts of a
workload none of them was built for; whether those rates carry over is an assumption (the list at the
end). The three rates that were derived from proofs made here, on another card, are in "Design 2, proved on
a GPU" below.

**Design 2, measured.** Milestone M3 of the build ran the checked guest for the integer GPT-2 124M in
SP1's executor on 22 Nov 2026 (`../research/runs/M3-exit-test.md`; derived figures
`python3 -I model/m3_checked.py`). Nothing was proved at that milestone, and no security claim is made for
the check. The figures below are measurements of this project's guest program in SP1's executor; they are
not a benchmark of SP1.

| Request | Design 1, mode plain | Design 2, mode checked | Plain over checked |
|---|---|---|---|
| 16 + 16 tokens | 24,147,804,228 cycles, 23,056,097,599 PGU (measured, milestone M2) | 3,260,186,740 cycles, 4,557,022,592 PGU (measured) | 7.41 times the cycles, 5.06 times the PGU (derived) |
| 512 + 512 tokens | 8.60 x 10^11 cycles (projected from the run above; not run, it would take over two hours) | 22,108,731,834 cycles, 31,330,818,140 PGU (measured) | 38.9 times the cycles (derived from a projection and a measurement) |

The two modes are the same guest program with the same forward pass; they differ in how a matrix product
is obtained. On the short request the pass over the weight matrices, which design 2 pays once whatever the
length, is 72 % of its cycles, so the gain is small; on the full request it is 11 %. A cycle of design 2
is reported at more prover gas than one of design 1: 1.398 PGU on the short request and 1.417 on the
full one, against 0.955 (derived), so the gain in gas is smaller than the gain in cycles. What the
figures show about the difference: with the gas of its three SHA-256 hashes taken out at the rate of the
M0 run, the rest of the short checked run is at 0.983 PGU per cycle (projected,
`python3 -I model/m3_checked.py`). That the hashes, and the multiplications of the check, are what makes
a cycle dearer is an explanation that fits these figures. It was not measured: SP1 reports gas for a
whole run only.

Where the 22,108,731,834 cycles of the full request go (measured regions, shares derived):

| Part | Share |
|---|---|
| the pass over the weight matrices | 10.63 % |
| the per-token sums of the checks | 14.43 % |
| the scores check | 9.15 % |
| the mix check | 7.82 % |
| deriving the challenges | 0.51 % |
| copying the hints | 1.33 % |
| SHA-256 of the hints | 12.06 % |
| SHA-256 of the weights file, and loading it | 2.05 % |
| everything that is not a product: 19.08 cycles per nonlinear value | 38.08 % |
| SHA-256 of the logits, a test aid that a prover would drop | 3.94 % |

Before the run the estimate was 1.28 x 10^10 to 2.60 x 10^10 cycles, for 10 and 40 instructions per
nonlinear value. The run, without the test aid, is 2.12 x 10^10: inside that range, by parts that moved in
both directions. In prover gas the picture differs: hashing the hints and the weights is 14.03 % of the
cycles and 36.87 % of the reported gas (the gas of the hashes projected from the M0 run), which is why
how they are bound was an open decision (`plan/DECISIONS.md`, P-8). On 23 Nov 2026 SHA-256 was kept,
first a prover that works and optimisation later (D-009); these figures are the case for reopening it.

**Design 2, made cheaper (milestone M7, 24 Nov 2026).** The guest of M3 was changed in three steps, each
measured in SP1's executor on the requests of 16 + 16 and 512 + 512 tokens: the digest of the hints by SP1's
Poseidon2 precompile instead of SHA-256 (decision D-011, which these figures reopened), the guest's digest
of the logits by the same sponge, and the code outside the products tuned without changing an integer
(`../research/runs/M7-exit-test.md`; derived figures `python3 -I model/m7_guest.py`). Nothing was proved:

| Full request, 512 + 512 tokens | Cycles | Prover gas | Grade |
|---|---|---|---|
| the program of M3, proved at M6 | 22,108,731,834 | 31,330,818,140 PGU | measured |
| the hints by Poseidon2 | 20,746,999,757 | 23,956,494,510 PGU: 23.54 % less | measured; share derived |
| the hints by Keccak-256 instead, measured and set aside | 20,156,138,835 | 30,832,432,214 PGU: 1.59 % less | measured; share derived |
| then the logits by Poseidon2 | 20,046,518,233 | 22,470,606,623 PGU | measured |
| then the code outside the products tuned: the program of M7 | 18,836,985,890 | 21,618,071,690 PGU: 31.00 % less than M3 | measured; share derived |

In cycles the gain is 14.80 %; in prover gas, which is what a proof's cost was guessed to follow (Q4), 31.00 %
(derived). The digest of the hints costs about a quarter of the gas per byte that SHA-256 did (an estimate
across two runs: `python3 -I model/m7_guest.py`). Everything that is not a product is still the largest part
that is not a check: its regions are 36.63 % of the cycles of the full request in the program of M7, and the
softmax rows alone 12.23 % (derived).

**On a GPU (milestone M8, 24 Nov 2026)** the program of M7 proved the full request in 4673.533 s and 16 + 16 tokens
in 893.255 s, on a machine with the same hardware as the proofs of M5 and M6, and after M8 the request of 64 + 64
tokens in 1204.220 s (measured, one proof each; `../research/runs/M8-exit-test.md` and
`../research/runs/M8-64x64.md`; ratios `python3 -I model/m5_proof.py --m8` and `python3 -I model/m5_proof.py
research/runs/M8-64x64.md --against research/runs/M5-exit-test.md`):

| Request | Proving, program of M3 | Proving, program of M7 | M7 over M3: proving | cycles | prover gas |
|---|---|---|---|---|---|
| 16 + 16 tokens | 1048.124 s | 893.255 s | 0.852 | 0.978 | 0.954 |
| 64 + 64 tokens, after M8 | 1441.584 s | 1204.220 s | 0.835 | 0.935 | 0.863 |
| 512 + 512 tokens | 6358.076 s | 4673.533 s | 0.735 | 0.852 | 0.690 |

Grades: proving times measured; cycles and gas measured in the records of M3 and M7, and for 64 + 64 tokens with
the program of M7 in the record of its proof; ratios derived. On the full request the proving time fell by less
than the gas and by more than the cycles; on the two shorter ones by more than both, from one proof of each. The
multiple of serving cost of the full request went from 2.05 x 10^5 to 1.51 x 10^5, and that of 64 + 64 tokens
from 1.02 x 10^6 to 8.54 x 10^5 (derived; `python3 -I model/serving.py --proofs research/runs/M8-exit-test.md`
and `--proofs research/runs/M8-64x64.md`). The GPU was still at 0 % in 24.3 % of the samples of the full
request, against 25.5 % with the program of M3, and in 38.4 % of those of 64 + 64 tokens, against 35.2 %; in the
seconds before those samples SP1's GPU server had been working on the CPUs, and what the GPU waited for is not
established (`../research/runs/M8-exit-test.md`, section 9, and `../research/runs/M8-64x64.md`, section 10).

**Feeding the GPU (milestone M9, 24 Nov 2026, UTC).** The same program, unchanged, proved 16 + 16 tokens in 510.109 s
with SP1's defaults on a rented machine with one L40S and a container of 40.96 CPUs, and in 960.820 s on a machine of
the kind of M8 (23.04 CPUs); on the first, with SP1's settings `SP1_WORKER_VERIFY_INTERMEDIATES=false`,
`SP1_WORKER_USE_FIXED_PK=true` and `SP1_WORKER_NUM_CORE_WORKERS=8`, in 426.886 s, and the full request with those in
**2484.701 s**, 0.532 times the proof of M8, a multiple of serving cost of **8.02 x 10^4** (measured, one proof each;
ratios and multiple derived by `python3 -I model/m5_proof.py --m9` and `python3 -I model/serving.py --proofs
research/runs/M9-exit-test.md`; `../research/runs/M9-exit-test.md`). SP1's GPU server, read in its source
(`../research/evidence/sp1-findings.md`, section H15), has one permit for the card; its lines at level debug show that
with SP1's defaults the GPU was idle mostly while no proof held it, and that eight core workers kept it held 99.5 % of
the proving of the full request (derived; section 9 of the record). The two machines differ in more than their CPUs,
and which difference made the first faster is not established.

**Design 1 on the same card, for comparison (projected, 24 Nov 2026).** Design 1 was not run on the full request
and not proved. Its cycles project to 8.599 x 10^11 from the run of milestone M2, and its prover gas to
8.211 x 10^11 PGU at the 0.9548 PGU per cycle of that run. At the cycles and the gas per second of proving of the
two proofs of the full request of M6 and M8 above, that is 166,619 to 247,300 s of proving, 46.3 to 68.7 hours on one L40S,
and a multiple of serving cost of 5.38 x 10^6 to 7.99 x 10^6 (projected; `python3 -I model/serving.py
--design1`). Design 2 took 26.2 to 38.9 times less proving time with the program of M3 and 35.7 to 52.9 times
less with the program of M7 (projected). The assumptions: design 1 proves at the cycles or the gas per second of
design 2 on the same card, which was not tried, and the PGU per cycle of the plain guest on the short request
holds on the full one.

| Full request on one L40S | Proving | Multiple of serving cost | Grade |
|---|---|---|---|
| Design 1, ordinary code | 166,619 to 247,300 s | 5.38 x 10^6 to 7.99 x 10^6 | projected |
| Design 2, program of M3 (M6) | 6358.076 s | 2.05 x 10^5 | measured; multiple derived |
| Design 2, program of M7 (M8) | 4673.533 s | 1.51 x 10^5 | measured; multiple derived |
| Design 2, program of M7, a better machine and SP1's settings (M9) | 2484.701 s | 8.02 x 10^4 | measured; multiple derived |

**Design 2, proved on a GPU.** Milestone M5, part B: on 22 Nov 2026 the checked guest of M3, unchanged, was
proved for the request of 16 + 16 tokens, and after it for the request of 64 + 64 tokens, on a rented GPU
machine with one NVIDIA L40S, with SP1 6.10.0's CUDA prover, as compressed proofs, SP1's constant-size kind
(`../research/runs/M5-exit-test.md`, part B; derived and projected figures `python3 -I model/m5_proof.py`).
Milestone M6: on 23 Nov 2026 the same program was proved in the same way for the full request of 512 + 512
tokens, on a rented machine of the same kind (`../research/runs/M6-exit-test.md`; derived figures
`python3 -I model/m5_proof.py --m6`). These are measurements of this project's programs, not a benchmark of
SP1 or of the card, and no security claim is made.

| | Figure | Grade |
|---|---|---|
| Proving, 16 + 16 tokens | 1048.124 s | measured, one proof |
| Cycles and prover gas of the request | 3,260,186,740 and 4,557,022,592 | measured in SP1's executor at M3 |
| Rate of that proof, with recursion | 3,110,497 cycles per second, 4,347,790 PGU per second | derived |
| 64 + 64 tokens at that rate | 1,459 s | projected |
| 512 + 512 tokens at that rate | 7,108 s by cycles, 7,206 s by PGU | projected |
| Peak GPU memory in use, over 205 samples | 27,535 MiB | measured; a peak between two samples is not seen |
| Proving, 64 + 64 tokens | 1441.584 s; 0.988 times the 1,459 s | measured, one proof; the ratio derived |
| Cycles and prover gas of that request | 4,536,845,609 and 6,345,161,780 | measured in SP1's executor at M3 |
| Rate of that proof, with recursion | 3,147,125 cycles per second, 4,401,521 PGU per second | derived |
| 512 + 512 tokens at that rate | 7,025 s by cycles, 7,118 s by PGU | projected |
| Peak GPU memory in use, over 281 samples | 27,407 MiB | measured; a peak between two samples is not seen |
| **Proving, 512 + 512 tokens** (M6) | **6358.076 s**, 106.0 minutes; 17.022 s more to set up the key | measured, one proof; the minutes derived |
| That over the projections above | 0.895 and 0.882 times those from 16 + 16 tokens, 0.905 and 0.893 times those from 64 + 64 (by cycles, by PGU) | derived |
| Cycles and prover gas of that request | 22,108,731,834 and 31,330,818,140 | measured in SP1's executor at M3 |
| Rate of that proof, with recursion | 3,477,268 cycles per second, 4,927,720 PGU per second | derived |
| Proof | 1,276,755 bytes, of which 4,186 bytes of public values | measured |
| Peak GPU memory in use, over 1241 samples | 27,249 MiB | measured; a peak between two samples is not seen |
| Peak resident memory: SP1's GPU server, the proving process | 32,282,886,144 and 2,487,296,000 bytes | measured; other processes of the machine were not read |

Beside these three, not in place of them, two other rates for SP1, each of something else. The 7.83 M cycles per second
per GPU of the table above is for RTX 5090 cards, Ethereum blocks and SP1 6.3.1 (asserted, self-reported to
ethproofs; `01-baseline.md`, section 3.4). On the model of card of these proofs, one L40S, the Ethereum
Foundation's run gives 2.37 M cycles per second, for SP1 5.2.3, the generation before, on worst-case
Ethereum blocks (measured by that third party, recomputed here; same place). Card, workload, release and the
machine around the card are not the same in any two of the three sources, so nothing can be said here about
how much each of them matters. In the three proofs made here the GPU was at 0 % in 75 of 205 samples, in 99
of 281 and in 317 of 1241 (measured), so what limited their rate is not known (Q4 in `05-open-questions.md`).

What the proof of the full request measured, and what it did not. It measured, once, on one rented L40S and
its host, the GPU-seconds to prove the request the yardstick is about, 512 prompt and 512 reply tokens with
greedy replies, for this project's integer GPT-2 124M: 6358.076 s of proving, recursion to one compressed
proof included; the set-up of the key and the native check of the hints before it are not in that figure
(measured). The proof took less than the rates of the two short proofs projected, by 0.882 to 0.905 times
(derived): proving grew less than in proportion to the cycles. With one run of each request it is not known
how much of that is the request and how much the run. It did not measure the other half of the yardstick,
the GPU-seconds to serve the same request; that was measured afterwards (next paragraph). Nor did it measure
what limited the rate, how the time varies from run to run, another card, or what the proof cost.

**The multiple for GPT-2 124M.** On 23 Nov 2026 the float GPT-2 124M of OpenAI's release, in bfloat16, was
served with vLLM 0.11.0 on a rented machine with one NVIDIA L40S, the model of card of the proofs: random
prompts, greedy replies of a fixed length, every request handed to the engine at once, three timed runs at each
of two levels of concurrency (`../research/runs/serving-time.md`; figures `python3 -I model/serving.py`).

| Request | GPU-seconds per served reply, at full load | Proving | Multiple |
|---|---|---|---|
| 16 + 16 tokens | 4.1684 x 10^-4 | 1048.124 s | 2.51 x 10^6 |
| 64 + 64 tokens | 1.4106 x 10^-3 | 1441.584 s | 1.02 x 10^6 |
| 512 + 512 tokens | 3.0962 x 10^-2 | 6358.076 s | **2.05 x 10^5** |

Grades: serving measured, three runs; proving measured, one proof each; per reply and multiples derived. It is
one L40S over one L40S, not the benchmark's H200, and the float model served against the integer model proved;
the proving time leaves out generation, which the yardstick counts in; and serving was not tuned: the GPU was
at 90 % utilisation or more in 4 of 1,335 samples taken while a model was loaded (samples measured, count derived), so a busier server
would raise every multiple. The shorter the request, the larger the multiple: from 16 + 16 tokens to 512 + 512,
serving one reply takes 74.3 times as long and proving it 6.07 times (derived), because the pass over the
weight matrices and the hash of the weights file are paid once per proof whatever its length.

For scale, and not as a check of anything: the projection of this document for design 2 on Llama 3.1 8B at the
fastest published zkVM rate is 2.05 x 10^5 to 3.33 x 10^5, and the figure for GPT-2 124M derived from measurements, with SP1 at
the rate of the proof above, is at its low end. GPT-2 124M is far smaller, so it proves in far fewer cycles; it
is also served faster, but by much less than its size suggests: 16,536 reply tokens per second here on an L40S,
against 11,876 for Llama 3.1 8B on an H200 (measured by the benchmark). Model, card and prover rate all differ
between the two figures.

**Design 1.** The estimate column prices 4.875 instructions per multiply-accumulate, the hand-unrolled int8
kernel of `01-baseline.md`, and nothing else: 5.67 x 10^11 cycles (estimate). Milestone M2 of the build ran
design 1 for the integer GPT-2 124M in SP1's executor on a request of 16 + 16 tokens, on 22 Nov 2026:
24,147,804,228 cycles (measured), 7.021 per multiply-accumulate inside the matrix products and 7.219 over
the whole run (derived). Projected to 512 + 512 tokens that is 8.60 x 10^11 cycles, 1.52 times the estimate,
or 30.5 GPU-hours at the SP1 rate of the table (projected, `python3 -I model/m2_guest.py`; the run
is `../research/runs/M2-exit-test.md`). The difference is the kernel: the guest runs the loop as the
compiler left it, 7 instructions, with activations of up to 14 bits in 32-bit words; the unrolled kernel
was not built (`01-baseline.md`, section 5). The request of 512 + 512 tokens was not run in design 1: at
the measured executor speed it would take over two hours.

For Llama 3.1 8B, design 2 at 10 cycles per nonlinear value and Airbender's rate is a multiple of
2.24 x 10^5, about 2.7 GPU-hours per reply; at the 19.08 cycles per nonlinear value derived from
the run of GPT-2, 2.57 x 10^5
and 3.1 GPU-hours (projected). That is with one layer per proof, because most of these zkVMs cannot
hold the whole model.

Compute is therefore not the obstacle. Engineering is: an integer version of the model with a fidelity
check, the guest library, fitting each zkVM's memory and proof-size limits, a verifier package, negative
tests, and a written security argument. The first of these exists since 22 Nov 2026, for GPT-2 124M
(`../specs/SPEC-0003-integer-gpt2.md`, a draft). The second exists since the same day in a first form: a
guest that either computes the whole forward pass itself (design 1) or takes every matrix product as a
hint and checks it (design 2), and in both modes gives the native integers bit for bit in SP1's executor.
Negative tests exist since the same day for the guest in the executor: on GPT-2 124M, in each of the 27
cases tried, with a changed weight, prompt token, reply token or hint, it stopped for the reason the
change implies (measured; `05-open-questions.md`, "What milestone M4 showed"). Since milestone M5
there is a verifier package, with negative tests on real proofs: of a small synthetic model, made on a
CPU, and of GPT-2 124M on two short requests and, at milestone M6, on the full request, made on a GPU; what was
changed there was refused too (measured; "What part A of milestone M5 showed", "What part B of milestone M5
showed" and "What milestone M6 showed"). Limits on the size of one proof were not reached for this model: the
largest run proved is the full request of 512 + 512 tokens, 22,108,731,834 cycles, with a proof of 1,276,755
bytes (measured). The security argument for the check is a sketch. The
negative tests show that the changes they made were refused, nothing more.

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
precompile. The integer model, the hints, the challenge derivation, the check logic and the tests are unchanged.
Until milestone M13 this section listed what would change as reasoning: a zkVM with the precompile, written and
either accepted upstream or run as a fork (in SP1 a precompile is compiled into the machine and changes its keys);
field arithmetic rather than int8 products, because the check multiplies by random numbers of 61 bits; and a
security statement that depends on the new circuit. Milestone M13 (29 Nov 2026) read SP1's source for it, measured
the one path that SP1 as released allows, and projected the rest (`../research/runs/M13-exit-test.md`;
`python3 -I model/m13_precompile.py`). Nothing was built in SP1 and nothing was proved.

### What M13 measured and projected

| The full request of 512 + 512 tokens | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| The program of M12: cycles; prover gas | 18,647,821,305; 21,435,735,219 PGU | 29,966,891,601; 38,160,813,209 PGU | measured, at M12 and again at M13 |
| The pass over the weight matrices and the sums of the checks | 48.87 % of the cycles | 47.44 % | derived from the regions |
| The instructions of those loops, by the tables of their rows | 38.3 % of the prover gas | 33.7 % | derived from the disassembly |
| **SP1's 256-bit multiply-add in place of the sums** (the variant, `crates/check/src/wide.rs`) | **0.856 times the cycles, 1.110 times the prover gas** | **0.847 and 1.087 times** | measured in SP1's executor; ratios derived |
| **A dedicated inner-product table, projected** | **1.17 to 1.46 times less prover gas** | **1.15 to 1.38 times less** | projected |
| The ceiling: sums that cost nothing | 1.62 times less gas if every row of memory stays (projected); 1.96 times fewer cycles (derived) | 1.51 and 1.90 times | as said |
| The lower bound if a table also paid the gas that the method leaves unexplained in the variant (below) | 1.35 times less | 1.28 times less | projected |
| Proving time at the rate of M12's third machine, where the full request took 2,466.357 s and 4,340.115 s | 1,689 to 2,103 s | 3,148 to 3,785 s | projected |
| Multiple of serving cost with that machine's serving runs, against 9.32 x 10^4 and 1.11 x 10^5 measured | 6.38 x 10^4 to 7.95 x 10^4 | 8.05 x 10^4 to 9.68 x 10^4 | projected |

On 16 + 16 tokens the variant takes 0.723 and 0.721 times the cycles and 1.059 times the prover gas of each program
of M12, and the projection is 1.24 to 1.72 and 1.23 to 1.71 times less gas (measured; projected; the record has
every figure).

- **Why SP1's own operation costs more prover gas, not less.** It cuts the instructions of a term from 18 to 11
  (17.5 to 11 in the pass), but each call is a row of SP1's table `Uint256Ops`, 477 columns and 297 constraints, and
  the `ecall`'s row: 10.555 PGU before the instructions around it. The loop's 18 instructions cost 16.267 PGU by the
  tables of their rows; the variant's 11, with the call's two rows, cost 17.3 to 17.4 PGU in the pass and in the sums of
  the products with a weight matrix (derived from the disassembly). Cycles fall and gas rises: proving time follows
  gas.
- **The method.** From the recorded run, take away the rows of the instructions of the pass and of the sums (each
  loop's instructions, read from the program, times the cost of its table's row), keep every row of memory, since a
  table reads the same operands, and add a row of the table for each term and the cost of a call shared by its
  terms. A row of the table lies between 2.277 PGU, the arithmetic of one term with both challenges in limbs of 8
  bits, as SP1's 256-bit table has them (66 columns, 66 constraints; limbs of 16 bits would overflow SP1's field of
  31 bits), with its three reads of a word and its bytes (17 columns and, an estimate, 6 constraints each), and
  9.047 PGU, a row as wide as SP1's 256-bit table. SP1 counts a fixed number of rows for each call of a table, so a
  call takes a fixed number of terms: the range runs from the lower bound with 64 terms a call to the upper with 8.
  Sixty-four dots against one vector read once lower the lower bound a little more: 1.49 and 1.40 times.
- **How far the method can be trusted.** Given the variant's own loops, it predicts the variant's measured gas
  within 1.0 % and 1.1 % on the short requests and 5.3 % and 5.2 % on the full ones, but of the variant's change
  against the recorded run it explains 83 % and 81 % on the short requests and only 50 % and 38 % on the full ones.
  The likely rest, a reading and not a measurement: the variant reads its challenges as four words a pair where the
  loop reads two, and a call reads or writes 20 words where the loop's term reads 3, while SP1's gas model counts a
  word again in each chunk of 2^27 memory entries it meets it in (`sp1-core-executor`, `src/opts.rs`, 23 to 35:
  the "shard" of the gas model); both would be the variant's own, not a table's. If a table paid as much again, the
  lower bound would be 1.35 and 1.28 times.
- **The main assumption** is that the table's rows are the only thing that changes: the memory rows of the run, the
  shapes of its shards and the time per unit of gas stay. Milestone M10 found that gas did not predict proving time
  across two programs (`../research/evidence/sp1-findings.md`, H16), so the times and multiples are projections and
  nothing more; only a proof made with the table would measure them.
- **Why the ceiling in gas is lower than in cycles.** The loops of the check cost 0.900 and 0.904 PGU a cycle,
  below the 1.150 and 1.273 PGU a cycle of the whole run (derived). What stays is dearer per cycle: the hash of the
  weights by SHA-256, the reads of memory, the models' own code between the products. With every row of memory kept,
  a precompile for the sums takes a full request to at most about 1.62 and 1.51 times less gas than M12's programs
  (projected); "everything between the products" is 36.95 % and 31.72 % of the cycles and stays as it is
  (`python3 -I model/m12_stage2.py`).
- The estimate for Llama 3.1 8B under "Design 3" above, at published prover rates, is not re-based; for the two
  models proved here these figures replace it.

### What a fork of SP1 takes

Read in SP1 6.10.0's source (`../research/evidence/sp1-findings.md`, section H17); nothing of it was built. A
dedicated inner-product table would be a new precompile of SP1's core machine. SP1's own guide to adding one
(`crates/core/machine/src/syscall/precompiles/README.md`) is not the code of 6.10.0, so the list below is taken from
the files that name the 256-bit table, the nearest existing operation.

| Part | What changes | Where in SP1 6.10.0 |
|---|---|---|
| The guest's call | a system call and its code | `sp1-zkvm`: `src/syscalls/`, a file like `uint256_ops.rs`, and the code in `mod.rs` |
| The executor | the code (`SyscallCode`: the variant, `from_u32`, its table, the words and pages it touches), the event, the handler in both executors, the table's identifier and rows per call, the preset that keeps its events in their shard | `sp1-core-executor`: `src/syscall_code.rs`, `src/events/precompiles/`, `src/vm/syscall.rs` and `src/minimal/ecall.rs`, `src/air.rs`, `src/retain.rs`, `src/opts.rs` |
| The cost model | the table's columns and constraints, which the gas model and the sharding read; SP1's tests hold the files to the machine | `src/artifacts/rv64im_costs.json`, `rv64im_complexity.json` (and the file of mode `mprotect`) |
| The table | its columns, its trace, its constraints: the arithmetic of a term in limbs, the memory accesses of its operands, the accumulation from one row to the next, the receipt of the call | `sp1-core-machine`: a folder under `src/syscall/precompiles/` |
| The machine | the table in `RiscvAir`, in the list of `machine()`, among the extensions of the core cluster and as a cluster of its own, in `get_chips_and_costs` | `src/riscv/mod.rs` |
| The recursion keys | the map of keys for the shapes the new machine has (185,862 today; 197,478 with one retained table more, derived), at least for the shapes the proofs use, as SP1's `vk_gen` and `test_build_vk_map` build it | `sp1-prover`: `src/vk_map.bin`, `src/shapes.rs`, `src/recursion.rs` |
| The verifier | the root of that map and its number of keys | `sp1-verifier`: `vk-artifacts/verifier_vks.bin` (and `src/lib.rs`, the same root for Groth16 and PLONK) |
| The GPU prover | nothing of its own: a table without a trace generator on the card is traced on the CPU and copied, and every table's constraints run in generic kernels; the server is built from the fork's source on the rented machine, as M12 built its patched one | `sp1-gpu/crates/tracegen/src/lib.rs`, `src/riscv/mod.rs`; `sp1-gpu/crates/zerocheck/src/prover.rs` |

Two features of SP1 6.10.0 shape the table. **A call has a fixed number of rows** (`src/air.rs`, 471 to 480,
read by the gas model and the sharding), so a call takes a fixed number of terms and a dot longer than that is
several calls, unless the fork also changes how SP1 counts the rows of a call; the projection above assumes the
first, with 8 to 64 terms a call. **A table's events stay in their shard only if it is one of the retained
presets**; otherwise each call pays a row of SP1's `Global` table, and in the sharding the words it touches are
counted again when an instruction touches them next (H17), which a table this busy should avoid.

What this repository changes: `crates/check/src/field.rs` (or a module beside it, as `wide.rs` is) calls the
operation; every workspace that names SP1 points at the fork (`crates/guest`, `crates/guest-gemma3`, `crates/sp1`,
`crates/verifier`, `crates/verifier-gemma3`); both programs and their keys change, and so do every proof and record
made after; `crates/verifier` verifies only proofs of the fork, and the release of SP1 as published verifies none of
them. The README's sentence that the project "changes nothing in" SP1's zkVM, proof system and verifier would no
longer hold for those proofs, and each figure made with the fork says so beside it.

What a reviewer must read: the table's constraints, which carry the soundness of every sum of the check. No review
of SP1 can have covered a table that SP1 does not have, and SP1's security model asks users for "the official release's circuits, verification
keys, and verifier configuration" (`../research/evidence/sp1-findings.md`, G).

### What building it would take: an estimate

Guesses, as the times of `../plan/BUILD-PLAN.md` are, for one person working with an AI coding assistant; each part
says what it depends on. Nothing of it was tried.

| Part | Days (estimate) | What it depends on |
|---|---|---|
| A fork of SP1 at tag `v6.10.0` that this repository's workspaces build against (cargo's `[patch]` to the fork's crates), the SDK built from its source | 0.5 to 1 | SP1's workspace building from source on the laptop, where this repository builds its crates from cargo's registry today |
| The call, its code, its handlers in both executors and its cost entries; the check calling it behind a feature, as `crates/check/src/wide.rs` calls the 256-bit operation | 1 | nothing new: the executor then measures the gas of the table's rows before any constraint exists, as M13 measured the 256-bit path |
| The table: its columns, trace and constraints, a fixed number of terms a call, and its tests with SP1's CPU prover on small programs | 2 to 4 | the design of the constraints (the limbs, the sums carried from row to row, the operands' accesses): the least predictable part |
| The machine: the table in `RiscvAir`, its clusters, SP1's tests that hold the cost files to the machine | 0.5 | |
| The map of recursion keys for the shapes the proofs use; the verifier's file with its root and count; `crates/verifier` against the fork; CPU proofs of a synthetic model of each architecture, verified | 1.5 to 3 | how long a key takes to build, which SP1's source does not say; whether the recursion programs of the new clusters fit SP1's fixed recursion shape (`sp1-prover`, `src/shapes.rs`, 943 tells what to run if not) |
| This repository: both programs and keys, the tests, the records and the documents | 1 | |
| **On the laptop, in all** | **6.5 to 10.5** | the plan of M13 estimated 4 to 8 days |

Then one rented L40S: SP1's GPU server built from the fork's source there, as M12 built its patched one in 354 s, a
control, and both full requests proved and served: about 3 to 4 GPU-hours (an estimate, from the projected times
above and the 3.34 hours that M12's third machine took for a control of each model, both full requests and both
serving runs, `../research/runs/M12-full-requests.md`). Each run of hours needs a stated cost in GPU-hours and a
decision first, as every rental of this project has.

## Against the provers on the benchmark

The benchmark's release v1.0 (runs to 16 Nov 2026) lists two hand-built systems, both measured by it: 62,160 on
Llama 3.1 8B, and 1,317 on Llama 4 Maverick, a different and larger model. The rows below are this repository's
estimates and measurements, not a comparison with those systems.

| | Multiple | Note |
|---|---|---|
| Design 2 | 2.05 x 10^5 to 3.33 x 10^5 at the fastest published zkVM rate | projected from rates measured on GPT-2 124M, with an assumed cost per nonlinear value; an estimate for Llama 3.1 8B |
| Design 2 on GPT-2 124M, proved and served | 2.05 x 10^5 | the full request, one proof with SP1 on one L40S over serving with vLLM on one L40S (derived from measurements); another model and card than the benchmark's, so not its figure ("The multiple for GPT-2 124M") |
| Design 3 | 1.8 x 10^4 to 1.5 x 10^5 at the same rate | rough estimate and a lower bound, for Llama 3.1 8B |
| Design 3 on GPT-2 124M and Gemma 3 270M, projected from their measured proofs | 6.38 x 10^4 to 7.95 x 10^4, and 8.05 x 10^4 to 9.68 x 10^4 | projected by `python3 -I model/m13_precompile.py` for a table that was not built, at the rates of the machine of the newest proofs ("From design 2 to design 3"); another model and card than the benchmark's, so not its figure |
| Design 4 | 10^3 to 10^4 class | least certain |

Neither design 2 nor design 3 is a cheaper way to prove one fixed model. What they offer is one prover for any
model. Any public statement should say that in those words.

## Assumptions behind the estimates

Three rows were guesses until milestone M3 and are now rates derived from the cycles measured on the
checked guest of GPT-2 124M
(`../research/runs/M3-exit-test.md`; `python3 -I model/m3_checked.py`). `model/designs.py` reads them from
that record. One multiply-accumulate of the check is one term of one of its sums taken with both
challenges: an integer times two field elements.

| Input | Value used | Status |
|---|---|---|
| Cycles per multiply-accumulate of the check, field 2^61 - 1, two challenges | 19.02 in the pass over a weight matrix, 18.02 in the per-token sums, 19.86 in the attention checks | derived from the cycles measured on GPT-2 124M at 512 + 512 tokens; the guess was 15. For Llama a projection. The loops are as the compiler left them: 19 and 18 instructions (`python3 -I model/guest_loops.py`). On a 32-bit instruction set the figure would be higher; not measured |
| Cycles per nonlinear value, GPT-2 124M | 19.08 | derived the same way: every measured cycle outside the checks, the hashing and the loading of the weights, over the nonlinear values `model/designs.py` counts; 19.52 on the request of 16 + 16 tokens. The guess was 5 to 40. Untuned code |
| Instructions per nonlinear value, Llama 3.1 8B | 5, 10, 40 | still an assumption: another architecture, no integer scheme. The GPT-2 figure is shown beside it as a projection |
| Cycles per hinted value | 15.13: SHA-256 at 3.406 cycles per byte over 4 bytes, and 1.50 to copy the value | derived from the cycles measured on GPT-2 124M; the guesses were 10^9 cycles for all hints of GPT-2 and 1.5 x 10^10 for Llama, against 2.96 x 10^9 at that rate for GPT-2 (derived) and 3.25 x 10^10 projected. In SP1's prover gas the same hashing costs 3.72 PGU per cycle, against 1.07 for a plain summing loop (derived at M0; `05-open-questions.md`, Q3) |
| Hashing the weights, deriving the challenges | 3.406 cycles per byte; 389 cycles per pair of challenges | derived from the cycles measured on GPT-2 124M; new terms of the formula since M3 |
| Published prover rates carry over to these loops | yes | still an assumption. Two short requests were proved on a rented GPU on 22 Nov 2026 and the full request on 23 Nov 2026 ("Design 2, proved on a GPU"): their rates are of another card, so they neither confirm nor correct this. A full request on one of the cards of the published rates would |
| A large batch can share one weight pass | yes | built at milestone M12 (28 Nov 2026), measured in SP1's executor for batches of 8 short requests and of 2 full ones, and proved on a GPU for batches of 8 short requests of both models (`../research/runs/M12-exit-test.md`; `python3 -I model/m12_stage2.py`, and with `--proofs`); the argument for a shared challenge is still not written (`05-open-questions.md`, Q9), and no security claim is made |
| The check does what it is meant to | not established | `../specs/SPEC-0002-checked-matmul.md`, section 9, is a sketch; no security claim is made |
| Which products are hinted, and how many values that is | the four matrices of each block, the attention scores, the attention weights times values, and the head on reply positions: 1.96 x 10^8 values for GPT-2 | confirmed for GPT-2 by the integer scheme of 22 Nov 2026: `../specs/SPEC-0003-integer-gpt2.md`, section 7, has this list, 195,674,624 values, each within int32 (derived, `model/m1_products.py`), and the checked guest of M3 took exactly that many. The operands are wider than int8: activations up to 14 bits |
