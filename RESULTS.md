# Results in full

Every measured table of this project, milestone by milestone, with its grade and the record it comes from. The
short overview is [`README.md`](README.md), with the current figures; the stages are set out in
[`plan/ROADMAP.md`](plan/ROADMAP.md); set-up, tests and how to reproduce each number are in
[`BUILDING.md`](BUILDING.md). The work was done in numbered milestones, M0 to M38; the table at the end of this file
lists them with their dates and records, and says which stage each belongs to. Until 14 Dec 2026, build B was
"stage 4, option B" and the inner-product precompile stage 3: the sections below keep the numbering of their dates
(D-027). The exit tests and runs of the first design's finished milestones that they name, the spikes of `spike/` and
the patch of `patches/` were removed from `main` on 14 Dec 2026 and are at commit `cc8f146` (`research/log.md`, 14 Dec
2026); their records stay. Until 24 Nov 2026 these sections were part of `README.md`; they were moved here
unchanged, so records written before that date that cite `README.md`, "What has been run", mean the section of
that name below.

## Status

Status, 18 Dec 2026, after milestone M38: the card's engine can hold a request in less of the card's memory, with
the same proof and the recorded program unchanged ([`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md), sections
19 and 20). On one rented H200 M35's five requests of 512 + 512 tokens took 58.676 s a reply with every value held at
its class by form (`CARD_MEMORY=all`) and 61.753 s with 2 of GPT-2 124M's 12 blocks held at once (`CARD_MEMORY=2`),
where the same machine took 53.712 s with M36's switches alone; the engine's peak on the card was 26,368 MB and
19,795 MB, where it was 36,884 MB (measured; one session each way). Every tensor proof was the first session's, byte
for byte, and request 0's SP1 proof VERIFIED on the laptop. 1.188 GPU-hours on two machines, one after the other: the
first stopped after the card's check had passed, on the run script's reading of a test's line. No serving was run, so
no multiple is given, and the README's figures stay those of earlier programs. The status of 18 Dec 2026, after
milestone M37, follows unchanged.

Status, 18 Dec 2026, after milestone M37: build B's guest program is recorded again, on the laptop, 0 GPU-hours,
with the request's columns laid out block by block and RMSNorm's quotient held by form
([`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md), sections 1 and 18). A block's columns are now its own, so
a prover can commit them before the later blocks exist; today's prover still holds every block. GPT-2 124M's full
request takes 222 columns of 2^24 cells where it took 211, n unchanged; its exit test passed, the guest's gas 0.33 %
above M33's run in SP1's executor (derived; measured gas, not a proving time). Its request of 16 + 16 tokens, whose
15 parts take 15 columns where its cells took 4, took 75.718 s on the laptop's CPU where M33's build took 49.187 s
(medians of three). The tamper cases were refused (a refused case shows that this change was refused, and nothing
about changes that were not tried). No proof of the new program was made on a card: the README's figures stay those
of earlier programs, and M34's proof, the asset of the release `v0.2.0`, which the verifier of `main` now refuses as
another program's, verifies at the tag. The status of 17 Dec 2026, after milestone M31, follows unchanged.

Status, 17 Dec 2026, after milestone M31: Llama 3.1 8B went through the library with the program M33 recorded,
unchanged, on a rented machine's CPUs, no GPU, 0 GPU-hours. Its integers give the float model's top token at 98.02 % of
the positions (Llama 3.2 1B's: 96.88 %); its request of 16 + 16 tokens was proved, verified natively and in SP1's
executor, and its 56 tamper cases were refused on the laptop (a refused case shows that this change was refused, and
nothing about changes that were not tried). Its full request of 512 + 512 tokens does not fit the benchmark's machine:
the census counts 235,639 MB on the card at its peak, against an H200's 141 GB, and 342.8 to 413.0 GiB on the host by
`model/m32_plan.py`'s rule, against about 180 GiB; the disk has room (measured; derived). The README's table of models
is unchanged. The status of 17 Dec 2026, after milestone M36, follows unchanged.

Status, 17 Dec 2026, after milestone M36: the Merkle trees and GPT-2 124M's witness can be made on the card, the
tensor proof the same bytes and the recorded program unchanged. On one rented H200 M35's five requests took 52.373 s a
reply in one session, set-up included, where the same machine took 72.969 s without the two switches: 3,794 times the
benchmark's serving time, which is asserted, and 3,869 times serving on the same machine in 32-bit floats (derived;
one session each way, vLLM untuned, not run through the benchmark's harness). The README's row of GPT-2 124M stays
M35's, which was. The status of 15 Dec 2026 follows unchanged.

Status, 15 Dec 2026, after milestone M35: GPT-2 124M's session of five requests of 512 + 512 tokens, proved on one
rented H200 through the inference-proofs benchmark's harness with the program M33 recorded, took 74.054 s of proving a
reply, set-up included: 5,364 times the benchmark's serving time, which is asserted, and 5,581 times serving on the
same machine in 32-bit floats (derived; one session, vLLM untuned). The README's row of GPT-2 124M is this run's since;
the release `v0.2.0` carries M34's proof. Build B's stated soundness level is this conjectured bound: its basis is
heuristic, and no written argument yet covers its protocol as composed (D-029, the bound of D-026). The status of
14 Dec 2026 follows unchanged.

Status, 14 Dec 2026: the stages are numbered anew (`plan/DECISIONS.md`, D-027). The inner-product precompile, stage 3
until this day, is dropped: costed at milestone M13, never built. Build B is stage 3, done with milestones M33 and
M34: GPT-2 124M's full request proved on one H200 with the program M33 recorded in 4,821 times the benchmark's serving
time in 32-bit floats, which is asserted, and 4,895 times serving measured on the same machine in 32-bit floats; Gemma
3 270M's and Llama 3.2 1B's, with M30's program, in 6,195 and 12,665 times serving on the same machine in bfloat16
(M32); one proof each, vLLM untuned (derived). Stage 4 is the next goal: 1,000x for GPT-2 124M's full request, about
100 models through the general prover, a test environment (a proposal) and larger models (`plan/ROADMAP.md`, "Now").
The maintainer took D-026: build B states one conjectured bound, on a heuristic basis and with no written argument
for its protocol as composed (`SECURITY.md`). This is not a security claim. Nothing was proved or measured that day;
the material that only the first design's finished milestones used was moved off `main`, to commit `cc8f146`. The
status of 13 Dec 2026 after M34 follows unchanged.

Until 14 Dec 2026 the README's first table also gave the first design's proof with the lowest multiple of each
model, made on one NVIDIA L40S and divided by serving measured on an L40S; they are moved here (times and sizes
measured, one proof each; multiples and fidelity derived; the verify time is the first run of the newly built
verifier on the laptop):

| Model | Tokens (prompt + reply) | Proving time | Proved on | Proof size | Verify time (laptop, no GPU) | Cost vs serving | Fidelity | Record |
|---|---|---|---|---|---|---|---|---|
| GPT-2 124M (OpenAI), first design | 512 + 512 | **41.4 min** | NVIDIA L40S | 1.28 MB | 0.55 s | **80,200x** | 98.13 % | [GPT-2](research/runs/M9-exit-test.md) |
| Gemma 3 270M (Google), first design | 512 + 512 | **72.3 min** | NVIDIA L40S | 1.28 MB | 0.36 s | **111,000x** | 95.85 % | [Gemma 3](research/runs/M12-full-requests.md) |

With the first design, the lowest multiples are 8.0 times (GPT-2 124M) and 11.1 times (Gemma 3 270M) above the
upper end of the target of [`docs/00-question.md`](docs/00-question.md), 10,000x (derived). GPT-2 124M's, 80,200x,
is a proof of the program before the last changes, with its serving time measured on another machine; its newest
proof shows no gain (milestone M12, below).

The stages' figures, as the README's table of the stages gave them until 14 Dec 2026 and as
[`plan/ROADMAP.md`](plan/ROADMAP.md) gives them since, numbered anew (D-027). The blog's figure of the stages,
`docs/figures/stages.svg`, keeps the numbering before that day, where the precompile is stage 3 and build B stage 4.

| Stage | Its figures |
|---|---|
| 1. The whole model as plain code in the zkVM | GPT-2 124M's full request: 46 to 69 hours, 5,380,000x to 7,990,000x (projected; never proved) |
| 2. The matrix products checked inside the zkVM: the first design | from the first proof of the full request to the lowest multiple, GPT-2 124M 205,000x to 80,200x, Gemma 3 270M 120,000x to 111,000x (derived; one proof each, on different machines) |
| The inner-product precompile, dropped on 14 Dec 2026 | 63,800x and 80,500x at best (projected, if proving time follows prover gas; milestone M13) |
| 3. The tensor proof outside the zkVM: build B | GPT-2 124M on one H200, from its first proof to the newest, 35,186x to 4,821x over the benchmark's serving time, which is asserted (derived; one proof each, on different machines); Gemma 3 270M and Llama 3.2 1B, 6,195x and 12,665x over serving on the same machine, untuned (derived; one proof each) |

Status, 13 Dec 2026, after milestone M34: the program M33 recorded has proved GPT-2 124M's full request of 512 + 512
tokens on one rented H200, in 66.556 s with SP1's part, and GPT-2 124M was served on the same machine in 32-bit
floats, the way of the inference-proofs benchmark. The proof took 4,895 times that serving and 4,821 times the
benchmark's serving time, which is asserted (derived; one proof, vLLM untuned; the ladder's top rung did not run). It
is 0.984 times M32's run on another H200 through the controls' ratio (derived). The proof VERIFIED on the laptop with
the verifier of `main`; the draft release `v0.2.0` names it, and the README's row of GPT-2 124M with build B is this
proof since. Gemma 3 270M and Llama 3.2 1B were not proved with the new program: their figures stay M32's (milestone
M34, below). No security claim. The status of the same day after M33 follows unchanged.

Status, 13 Dec 2026, after milestone M33: each coordinate of a challenge of build B's whole request is now drawn from
three words of the transcript, and a proof of work of 16 bits stands before the lookups' challenges and before each
opening's queries: the changes that section 7 of `research/soundness-terms-build-b.md` names, after that note listed
the tensor proof's error terms on formulas that are conjectured for this protocol. The guest program is recorded
again. On the laptop, GPT-2 124M's request of 16 + 16 tokens took 0.9999 times the build before's time and its guest
1.0034 times the gas (derived), and the exit test of the whole request passed with the new program (milestone M33,
below). Nothing was proved on a card: M32's proofs, of M30's program, are refused by the verifier of `main` and verify
at commit `61a87bc`, and M32's multiples are of that program. No security claim. The status of 12 Dec 2026 after M32
follows unchanged.

Status, 12 Dec 2026, after milestone M32: build B has proved a full request of 512 + 512 tokens of each of its three
models on one rented H200, with the program M30 recorded, and each model was served on the same machine in bfloat16.
Over that serving, GPT-2 124M's proof took 4,900 times, Gemma 3 270M's 6,195 times and Llama 3.2 1B's 12,665 times
(derived; one proof each, one machine, vLLM untuned); GPT-2 124M's also took 4,787 times the benchmark's serving time,
which is asserted (milestone M32, below). Llama 3.2 1B's is above the goal of 10,000. Every proof VERIFIED on the
laptop. M32 ran before M31 (Llama 3.1 8B), which comes next. The status of the same day before M32 follows unchanged.

Status, 12 Dec 2026: on 9 Dec 2026 the inference-proofs benchmark replaced its serving time of GPT-2 124M on one H200,
the denominator of its multiple for that model. Its run of 4 Dec 2026 served the model in bfloat16 and gave 0.010218
GPU-seconds a reply; its run of 9 Dec 2026 serves it in 32-bit floats, the precision of its release, and gives 0.013806
(asserted, not reproduced here; `research/evidence/stage4-b-readings.md`, section 4). The new time is 1.351 times the
old (derived, `model/m27_card.py`). Since 12 Dec 2026 this file divides by it: every multiple over the benchmark's
serving time is lower by that factor and for no other reason, the newest proof's 4,812 times where the status of 9 Dec
2026 below gives 6,501; of the projections for the H200, none is now over 20,000 times in any form, where the one with
every side padded was. Nothing was proved again, and the multiples over serving measured on the same machine, in
bfloat16 as this repository serves, did not change. The records and `research/log.md` keep the figures of their dates.
The status of 11 Dec 2026 after M30 follows unchanged.

Status, 11 Dec 2026, after milestone M30: build B's general prover also proves Llama 3.2 1B, on the laptop's CPU,
through the rotated template in Llama 3's form, with integers of its own (`specs/SPEC-0005-integer-llama3.md`, a
draft), its prover reading `R`'s values from the mapped weights file; one guest program reads every model's
description. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community
License Agreements; `scripts/m30-setup.sh` downloads them, and whoever runs that script is bound by them. The integer
Llama 3.2 1B's top token is the float model's at 96.88 % of the prompts' positions; its request of 16 + 16 tokens took
208.236 s on the laptop, and GPT-2 124M stayed within 5 % of the build before (measured; the percentage and the ratios
derived). Its full request, like Gemma 3 270M's, is for a rented card, after the short request on the laptop, as
GPT-2 124M's was. Llama 3.1 8B comes next. The status of the same day after M29 follows unchanged.

Status, 11 Dec 2026, later: build B's general prover also proves Gemma 3 270M, on the laptop's CPU (milestone M29),
through a second template of its library, for the decoders whose queries and keys are rotated; one guest program
reads either model's description. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. Its request of 16 + 16 tokens took 95.575 s on the laptop, and GPT-2 124M stayed within 5 % of the build before
(measured; the ratios derived). Its full request was not run: its peak memory, derived at 15.9 GiB of footprint, did
not fit beside the laptop's other programs. The operations of Llama 3.2 1B and Llama 3.1 8B come next. The status of
the same day before M29 follows unchanged.

Status, 11 Dec 2026: build B's prover goes through a library of operations and reads a model's description; one guest
program proves every model a description names, and `R` is made by streaming and saved once per model (milestone
M28). GPT-2 124M is still the only model it proves, in 0.996 times the build before's CPU time on the laptop and with
1.001 times its guest's gas on the full request (derived); the operations of Gemma 3 270M, Llama 3.2 1B and Llama 3.1
8B come next. The verifier of this commit refuses the proof of 9 Dec 2026 as another program's; that proof verifies
at commit `a7ec9be`, where the tag `v0.2.0` belongs. The status of 9 Dec 2026 follows unchanged.

Status, 9 Dec 2026: since milestone M14, build B of Stage 4, a tensor proof made beside the zkVM that a guest program
in SP1 verifies, built for GPT-2 124M. Its newest proof of the full request, 512 + 512 tokens, took 66.433 s on one
rented H200 with SP1's part: 4,817 times the serving time measured on the same machine, with vLLM untuned, and 6,501
times the benchmark's serving time for an H200, which is asserted (derived; milestone M27, the table at the end of
this file). Its guest program is recorded (`crates/tensor-model-verifier/program.txt`). The status of 28 Nov 2026,
before build B, follows unchanged.

Status, 28 Nov 2026: research notes, a cost model, draft specifications, a build plan, and the seven
milestones of the build plan, M0 to M6, all passed, and after them milestones M7, M8 and M9. There is a command that makes a proof and a verifier for
it. What they have proved of GPT-2 is three requests on the integer GPT-2 124M, one proof of each with each program,
machine and configuration, with SP1's CUDA prover on rented NVIDIA L40S cards, verified on a laptop: 16 prompt and 16
reply tokens, 64 of each, and the
full request of the yardstick, 512 + 512 tokens, in 6358.076 s of proving (measured, one run; milestone M6). A
cheaper program of the same integer model, that of milestone M7, was then proved on the same hardware: the full
request in 4673.533 s (measured, one run; milestone M8), and on another rented machine with SP1's own settings changed
in 2484.701 s (measured, one run; milestone M9).
No security claim is made for anything here. The time to serve GPT-2 124M was measured after M6, with vLLM on
one L40S, the model of card of the proofs: proving the full request took 2.05 x 10^5 times the GPU-seconds of
serving one reply at full load, one L40S against one L40S, with the program of M7 1.51 x 10^5 times, and with that
program on the machine and settings of M9 8.02 x 10^4 times (derived; "Serving GPT-2 124M", "Milestone M8" and
"Milestone M9" below). The first build is decided: design 2 below, on GPT-2 124M, in SP1.
Milestone M0, a toolchain spike, has passed: SP1 6.10.0 is installed and its executor runs the spike
programs in `spike/m0/` on a laptop. Milestone M1 has passed: an integer version of GPT-2 124M exists, with
two implementations that agree bit for bit and a measured fidelity. Milestone M2 has passed: a guest
program computes that integer forward pass as ordinary code inside SP1's executor (design 1) and gives
the native integers bit for bit on a short request. Milestone M3 has passed: the same guest in a second
mode computes no matrix product, takes each one as a hint and checks it by a random projection
(design 2), and gives the same integers, on the short request and on a full one of 512 + 512 tokens.
Milestone M4 has passed: on the short request, that guest was given a changed weight, prompt token, reply
token or hint, and in each of the 27 cases tried it stopped and said which of its requirements failed
(measured). That shows nothing about changes that were not tried. In these milestones cycles are counted
and nothing is proved. Milestone M5 has passed. Its part A proved the checked guest on a small synthetic
model with SP1's CPU prover; that says nothing about GPT-2 and predicts no GPU. Its part B is the proof of
GPT-2 124M on 16 + 16 tokens: 1048.124 s of proving on one NVIDIA L40S, a proof of 1,272,787 bytes, accepted
by a verifier without weights, which refused the changed proofs and claims that were tried (measured; see
"What has been run"). The proof of 64 + 64 tokens was made after it, in 1441.584 s of proving (measured).
That is one proof of each of two requests, and no security claim follows from them. Milestone M6 has passed:
the same program proved the full request of 512 + 512 tokens on a rented machine of the same kind, in 6358.076 s
of proving, a proof of 1,276,755 bytes, accepted by the verifier on the laptop, which refused the same changed
proofs and claims (measured). That took 0.882 to 0.905 times what the two short proofs projected (derived). It is
one proof, of one request, made once, on one machine, a compressed proof; no security claim follows from it
either. Milestone M7 has passed: a cheaper program, measured in SP1's executor, takes 31.00 % less prover gas and
14.80 % fewer cycles than that program on the full request, with the same replies and logits (derived; "Milestone
M7" below). Milestone M8 has passed: that program, proved on the same hardware, took 0.735 times the proving time
on the full request and 0.852 times on 16 + 16 tokens (derived; "Milestone M8" below). Milestone M9 has passed: on a
machine with more CPUs for its container and with eight of SP1's core workers, the same program proved the full request
in 0.532 times the proving time of M8 (derived, one proof each; "Milestone M9" below). Milestone M10 has passed: a
second architecture, Gemma 3 270M, was proved as a second program by the same SP1 and the same verifier code, its full
request in 5254.337 s on one L40S, 1.20 x 10^5 times its serving cost (measured; derived; "Milestone M10" below).
Milestone M11, 27 Nov 2026, made the repository ready to be public and measured one thing: verifying the two
proofs of the full request in a fresh clone ("Milestone M11" below). Milestone M12, 28 Nov 2026, changed both
programs (the check's pass over a weight matrix in blocks of rows, and several requests in one proof) and proved
them on one rented machine, with a patched build of SP1's GPU server: the full request in 3185.269 s for GPT-2
124M and 5627.036 s for Gemma 3 270M, 9.93 x 10^4 and 1.27 x 10^5 times their serving cost on that machine, which
proved the programs before M12 1.328 and 1.191 times as slowly as the machines of M9 and M10 had (measured;
derived; "Milestone M12" below). After it, on the same day, both full requests were proved again with SP1's
released GPU server on a faster machine, which proved the programs before M12 in 0.992 and 0.921 times the
time of the machines of M9 and M10: 2466.357 s and 4340.115 s, 9.32 x 10^4 and 1.11 x 10^5 times their
serving cost on that machine (measured; derived). The lowest multiple of GPT-2 124M remains M9's 8.02 x 10^4,
of the program before M12 and with a serving run made on another machine than its proof, which `README.md`
leads with beside Gemma 3 270M's 1.11 x 10^5 (`plan/DECISIONS.md`, D-018). Every number
carries a grade (see
[`README.md`](README.md), "How numbers are graded, and how to report an error").

## What is known so far

For Llama 3.1 8B. Details and derivations: [`docs/01-baseline.md`](docs/01-baseline.md) and
[`docs/02-designs.md`](docs/02-designs.md).

| Design | Change to the zkVM prover | Multiple of serving cost | Grade |
|---|---|---|---|
| 1. Forward pass as ordinary RISC-V code | none | 2 x 10^7 to 10^9 | derived from published prover rates |
| 2. Guest checks each matmul with a random projection instead of computing it | none | 2 x 10^5 to 3 x 10^5 at the fastest published prover rate, which its vendor reports of its own system (asserted); 9 x 10^5 to 1.5 x 10^6 at SP1's published rate, also self-reported | projected: the check and the hints at rates derived from cycles measured on GPT-2 124M (milestone M3), the other values at an assumed 5 to 40 instructions each |
| 3. Design 2 plus one inner-product precompile | one, added once | 2 x 10^4 to 1.5 x 10^5 | rough estimate |
| 4. A fixed set of tensor precompiles | a handful, added once | 10^3 to 10^4 class | least certain |

- Design 1 cannot be optimised into the 1,000 to 10,000 range: at 10,000 the prover may spend 57 ps of GPU
  time per multiply-accumulate, and one committed field element already costs more than that in a measured
  GPU prover.
- Design 2 is the one that keeps full generality with no prover change. The technique is a guest library.
- "A million times" is the usual figure for proving against *running the same program natively*. Against
  batched GPU serving, running the forward pass as a scalar instruction stream is itself about 2 x 10^5 times
  dearer before any proof.
- The ideas are not new ([`docs/03-prior-art.md`](docs/03-prior-art.md)). What we did not find is a built and
  measured implementation of designs 2 or 3 on a general-purpose GPU zkVM for a real language model.

The zkVM figures are estimates for a workload these systems were not built for. They are not a benchmark of
any zkVM, and none of them was run to produce the table above. The table is for Llama 3.1 8B. Designs 1
and 2 have since been run on a much smaller model, GPT-2 124M, in an executor and without proving
(milestones M2 and M3 below), and design 2 has been proved on it three times, once on each of two short
requests (milestone M5, part B) and once on the full request of 512 + 512 tokens (milestone M6). The run of design 1 checks one input of the first row, the instructions per
multiply-add, and leaves the row as it is. The run of design 2 replaced the guessed cost of the check and
of the hints in the second row, which was "about 10^5" before; the cost of the other values of Llama is
still assumed. The proofs change no row: they are on another model and another card than the rows. With the time to
serve GPT-2 124M, measured afterwards on the card of the proofs, they give that model a multiple of its own:
2.05 x 10^5 for the full request (derived, "Serving GPT-2 124M" below). That is one figure, for one small
model, on one card, with SP1's prover, and it stays out of the table.

## What has been run

Milestone M0, 21 Nov 2026: SP1 6.10.0 (commit `d83ed91`), local executor only, on an Apple M4 Pro laptop.
Nothing was proved. Commands and output: [`research/runs/M0-exit-test.md`](research/runs/M0-exit-test.md).
These are measurements of this project's spike programs, not a benchmark of SP1.

| Question | Result | Grade |
|---|---|---|
| May SP1 and its GPU prover be used for research, and measurements published? | Yes: "MIT OR Apache-2.0", no clause on benchmarks (a reading of the texts, not legal advice). Open for the first proof: NVIDIA's driver licence limits GeForce drivers to hardware the user owns, outside data centres, and the plan assumes rented RTX 5090 cards ([`docs/05-open-questions.md`](docs/05-open-questions.md), Q18) | read from the licence files |
| Does a trivial guest run? | 1,112 cycles | measured |
| Reading 100 MB of input in the guest | 96 cycles at any size; summing it 4.00 cycles per byte; SHA-256 3.41 cycles per byte; sum and digest equal the native values | derived from the measured cycle counts; the equality is measured |
| The same in SP1's prover gas | 4.29 PGU per byte to sum, 12.69 PGU per byte to hash; the report leaves out a further 1.39 PGU-equivalent per byte of memory rows | derived from the measured gas; the last figure derived from SP1's column counts |
| Passing a hint | an honest hint is accepted, a wrong one makes the guest exit with code 1 | measured |
| One multiply-accumulate in the field 2^61 - 1 | 11 cycles for int8 x field with lazy reduction, 19 for the two products of a two-challenge check, 8.6 to 22 for field x field | measured as the difference between two runs; a spike on toy loops |
| Executor speed | 6.1 x 10^7 to 1.0 x 10^8 cycles per second with gas estimation on | measured, one run each; over the recorded runs of a case the wall time varied by 0.4 to 3.9 %, and by 16.0 % for the largest case |

What this means for the estimates is in [`docs/05-open-questions.md`](docs/05-open-questions.md), "What
milestone M0 measured". The estimates in the table above are unchanged.

Milestone M1, 22 Nov 2026: the integer GPT-2 124M of
[`specs/SPEC-0003-integer-gpt2.md`](specs/SPEC-0003-integer-gpt2.md) (Draft), on the same laptop. No zkVM
is involved yet. Commands and output: [`research/runs/M1-exit-test.md`](research/runs/M1-exit-test.md).
The prompt set is 20 short prompts written for this repository, 1,070 tokens.

| Question | Result | Grade |
|---|---|---|
| Do two implementations of the integer forward pass give the same integers? | Yes. NumPy and Rust print the same digest of all logits of each of the 20 prompts, 53,774,990 logits, and of the residual stream after every half block; also on one sequence of 1,024 tokens | measured |
| How often does the integer model choose the float model's top token? | At 1,050 of 1,070 positions, 98.13 %, when both read the same prompt. Per prompt, 93.62 % to 100 % | counts measured, percentages derived |
| Do the two models write the same greedy reply of 16 tokens? | For 15 of the 20 prompts; 287 of the 320 reply positions hold the same token | measured |
| What did a first attempt give, with every matrix stored as int8 with one scale per row? | 855 of 1,070 positions, 79.91 %, below the 80 % at which the build plan would have stopped after a second failure. The loss was in the embedding matrix, which is also the output head | counts measured, percentage derived |
| Are the matrix products the ones the estimates assumed? | Yes: seven kinds, every result within int32, 195,674,624 results for a request of 512 + 512 tokens, the count `model/designs.py` used | derived |
| How large is the integer weights file? | 128,057,104 bytes, 3.0 % more than the 124.3 MB assumed | measured; the comparison derived |
| How fast is the native forward pass? | 1.65 s for 1,024 tokens with logits at every position, in Rust on 14 threads | measured, one run |

These are measurements of this project's own programs. The fidelity figure is not the one of the
inference-proofs benchmark, which uses other prompts and counts reply positions only. Which level of
fidelity is acceptable is open ([`docs/05-open-questions.md`](docs/05-open-questions.md), Q22).

Milestone M2, 22 Nov 2026: the plain guest. An SP1 program reads a prompt, a reply and the integer
weights file, checks the file against its SHA-256, computes the whole forward pass of the integer GPT-2
124M itself, every matrix product included (design 1), and requires each reply token to be the top token
of the logits before it. SP1 6.10.0, local executor only, on the same laptop; nothing was proved. The
request is 16 prompt tokens of the prompt set and the integer model's own greedy reply of 16 tokens.
Commands and output: [`research/runs/M2-exit-test.md`](research/runs/M2-exit-test.md). Derived figures:
`python3 -I model/m2_guest.py`.

| Question | Result | Grade |
|---|---|---|
| Does the guest compute what the native code computes? | Yes. The SHA-256 of the 804,112 logits at the 16 positions that predict a reply token is the same in the guest and in the native command, and the guest accepts the reply. On small synthetic models the guest also stops on a wrong reply token, another commitment or a changed weight byte | measured |
| How many cycles for 16 + 16 tokens? | 24,147,804,228; SP1 reports 23,056,097,599 units of prover gas | measured |
| Where do the cycles go? | 97.26 % in the matrix products, 1.81 % hashing the weights file, 0.71 % in the rest of the forward pass | cycles measured with SP1's cycle tracker, shares derived |
| Instructions per multiply-add | 7.010 in the products of an int8 matrix with activations; 7.219 over the whole run. The estimates took 4.875 to 7.000 from compiled int8 loops; the guest runs the loop as compiled, with activations of up to 14 bits ([`docs/01-baseline.md`](docs/01-baseline.md), section 5) | derived from measured cycles and from counts that follow from the dimensions |
| What do the values outside the products cost? | 19.77 cycles per nonlinear value, a first figure for an assumption of 5 to 40 | derived |
| What would 512 + 512 tokens take in this guest? | 8.60 x 10^11 cycles, 1.52 times the estimate of 5.67 x 10^11, which assumed a hand-unrolled loop. Not run: it would take over two hours in the executor | projected from the run |
| How long did the run take, and how much memory? | 245.1 s in the executor, with a peak memory footprint of 5.30 GB; that is 9.85 x 10^7 cycles per second | time and memory measured, one run; the rate derived |

These are measurements of this project's guest program, not a benchmark of SP1. Design 1 is the baseline
that design 2 is measured against.

Milestone M3, 22 Nov 2026: the checked guest. The same SP1 program in mode checked computes no matrix
product. The host computes every product natively and hands the results to the guest as hints; the guest
hashes all hints, derives its challenges from that digest and the claim, and checks every hinted product
by a random projection in the field 2^61 - 1 with two challenge vectors (Freivalds' check); everything
else it computes itself, as in mode plain. SP1 6.10.0, local executor only, on the same laptop; nothing
was proved. Commands and output: [`research/runs/M3-exit-test.md`](research/runs/M3-exit-test.md). Derived
figures: `python3 -I model/m3_checked.py`. What was built is written down in
[`specs/SPEC-0002-checked-matmul.md`](specs/SPEC-0002-checked-matmul.md), a draft: **no security claim is
made for the check**. The runs show that honest hints pass and that the changed hints of the tests are
rejected, nothing more.

| Question | Result | Grade |
|---|---|---|
| Does the request of M2 pass in mode checked? | Yes. On 16 + 16 tokens the guest takes 3,829,264 hinted results, checks them, and commits the SHA-256 of the logits that the native code and the plain guest give. On small synthetic models one wrong hinted value in any kind of product makes it stop | measured |
| How many cycles for 16 + 16 tokens? | 3,260,186,740, and 4,557,022,592 PGU, against 24,147,804,228 cycles and 23,056,097,599 PGU for the plain guest of M2: 7.41 times fewer cycles, 5.06 times less gas. Like with like, the guest of M3 in mode plain took 24,116,716,849 cycles: 7.40 times fewer | measured; ratios derived |
| Does the full request run? | Yes: 512 + 512 tokens, 195,674,624 hinted values, 22,108,731,834 cycles and 31,330,818,140 PGU, in 222.6 s in the executor with a peak memory footprint of 11.98 GB. Design 1 projects to 8.60 x 10^11 cycles for it, 38.9 times more | measured; the comparison derived from a projection |
| What does one multiply-accumulate of the check cost? | 19.02 cycles in the pass over a weight matrix, 18.02 in the per-token sums, 19.86 in the attention checks, each for an integer times the two field elements of a pair of challenges. The guess was 15 | derived from measured cycles and from counts that follow from the dimensions |
| What do the values outside the products cost? | 19.08 cycles per nonlinear value on the full request, 19.52 on the short one. The guess was 5 to 40 | derived |
| Where do the cycles of the full request go? | 38.08 % in everything that is not a product; 14.43 % in the per-token sums of the checks, 10.63 % in the pass over the weight matrices, 9.15 % and 7.82 % in the two attention checks; 12.06 % hashing the hints, 2.05 % hashing and loading the weights; 3.94 % in a digest of the logits that only the tests need | cycles measured with SP1's cycle tracker, shares derived |
| What does binding weights and hints by SHA-256 cost? | 14.03 % of the cycles of the full request, and 36.87 % of its reported prover gas if the gas of SHA-256 is taken from the M0 run. Decided on 23 Nov 2026, after this milestone: they stay bound by SHA-256 ([`plan/DECISIONS.md`](plan/DECISIONS.md), D-009, which settled P-8) | cycles measured, share derived; the gas projected |
| Was the estimate right? | For GPT-2 it was 1.28 x 10^10 to 2.60 x 10^10 cycles; the run without the test digest is 2.12 x 10^10. The stop rule of the build plan, 2.6 x 10^11, did not fire | estimate against measurement |
| Do the figures come out the same in another checkout? | The cycles did from the start. The prover gas did not: SP1 counts rows that depend on the addresses of the code, and the guest held the path of its checkout, which moved the code. Built that way in two folders, the program reported 4,557,022,593 and 4,557,022,592 PGU for the request of 16 + 16 tokens. The build now keeps the folder out of the program, out of its strings and out of the names of its symbols: three folders with paths of different lengths build one file and report the same gas. Another machine was not tried | measured (`research/runs/M3-exit-test.md`, sections 2, 5 and 8) |

These are measurements of this project's guest program, not a benchmark of SP1. The like-with-like
comparison of the two designs is on one program and one request: the guest of M3 in mode plain took
24,116,716,849 cycles for the 16 + 16 request (measured). On the full request design 1 was not run, so
the factor of 38.9 compares a projection with a measurement.

Milestone M4, 22 Nov 2026: tamper tests. The checked guest of M3, unchanged, was run on the request of
16 + 16 tokens with one thing changed at a time, to see whether it stops and whether it stops for the
reason it should. SP1 6.10.0, local executor only, on the same laptop; nothing was proved. Commands and
output: [`research/runs/M4-exit-test.md`](research/runs/M4-exit-test.md). Derived figures:
`python3 -I model/m4_tamper.py`. **No security claim follows from these tests**: a case that passes
shows that this change was refused, and nothing about changes that were not tried.

| Question | Result | Grade |
|---|---|---|
| Does a changed weight make the guest fail? | Yes, in 3 cases of 3. One flipped bit in the weights file and the SHA-256 of the file is no longer the commitment of the claim: the guest stops after 436,201,320 cycles, 13.38 % of an accepted run, before it loads the file or makes a check | measured; the share derived |
| Does a changed prompt token, or a changed reply token? | Yes, in 3 cases of 3 and 6 of 6: the first and the last prompt token; the first, the middle and the last reply token. With the hints as they were, the first check that reads the token's position fails. With hints made again honestly for the changed claim, every check passes and the rule that each reply token is the top token of the logits before it stops the guest | measured |
| Does a changed hint? | Yes, in 15 cases of 15: one value of each of the seven kinds of matrix product, the first and the last hinted value, values exchanged, the hints too short or too long by one value. One of them is a change that every later computation rounds away, so that only the check can notice it; the check does | measured |
| Does the guest say why? | Yes. Each of the 27 refused cases ends with exit code 1 and no public values, and its panic names the requirement that failed, for a check with its product, block, head and position. A case passes only if all of this is as expected | measured |
| Does the honest request pass under the same harness? | Yes, with the 3,260,186,740 cycles and 4,557,022,592 PGU of milestone M3. The guest program is the same file | measured |
| What can the guest not refuse? | A claim about another model: one weight changed and the commitment of the claim changed with it. Every requirement is met and the guest accepts, with the other commitment in its public values. Refusing that is the part of the verifier, which compares the commitment with the published one; it was built later, at part A of milestone M5 | measured |
| How many wrong hints were tried beyond the cases? | Natively, every hinted value of one request on each of three small synthetic models, in four ways each: 44,116 changed sets of hints, each rejected by the check of the changed value's own place. A seeded sample went through the guest, and a seeded sample of 56 on GPT-2 124M natively. The native check is the guest's check compiled for the host; it is not a run of the guest | measured; the total derived |
| Which exit code should a failed check end with? | Exit code 1, the guest's panic, as built: decided on 23 Nov 2026, after this milestone ([`plan/DECISIONS.md`](plan/DECISIONS.md), D-010, which settled P-9). SP1 has a code for a prover's bad input, 3, and a comment in its source on what should use it. A verifier that accepts only exit code 0 accepts the same proofs either way ([`research/evidence/sp1-findings.md`](research/evidence/sp1-findings.md), section H11) | read in SP1's source at `d83ed91`; the decision recorded |

These are tests of this project's guest program in an executor, not of a proof and not of SP1. One
thing they found about SP1's executor is worth knowing when reading older records: it reports the exit
code of a guest only with gas estimation on, and says 0 without it whatever the guest did (measured;
`research/evidence/sp1-findings.md`, section H11).

Milestone M5, part A, 22 Nov 2026: what can be done about the first proof before a GPU is rented. The
command `intgpt2-sp1 prove` proves the guest of M3, unchanged, in mode checked; `intgpt2-verify`
(`crates/verifier`) verifies the proof against public inputs only: no weights, no hints, no prover. SP1
6.10.0, its CPU prover, on the same laptop, at no cost. **What was proved is a run on `synth-c`, a small
synthetic model with random weights: 4 prompt and 5 reply tokens. It says nothing about GPT-2 and does not
predict a GPU, and no security claim follows from it.** Commands and output:
[`research/runs/M5-exit-test.md`](research/runs/M5-exit-test.md). Derived figures:
`python3 -I model/m5_proof.py`.

| Question | Result | Grade |
|---|---|---|
| Can the guest be proved? | Yes: a compressed proof, SP1's constant-size kind, of 597,503 cycles, with SP1's CPU prover. Proving took 37.281 s, the whole command 46.84 s, with a peak memory footprint of 13.70 GB, which counts compressed pages, and one SP1 worker of each kind. The peak resident memory was 7.35 GB, and 10.34 GB in another run of the same proof | times and bytes measured, one run each; the GB derived |
| How large is the proof, and how long does verifying take? | 1,272,695 bytes; the command of the verifier took 0.03 s and 8,208,384 bytes of memory | measured |
| Does the verifier accept it? | Yes, for the claim it was made for: the verifying key is that of the recorded guest program, the exit code is 0, the public values are the claim followed by a digest, and SP1's verifier accepts the proof | measured |
| What does it refuse? | In each of the 14 cases tried, for the expected reason: a claim with another mode, model commitment, semantics identifier, prompt token or reply token; changed public values; a proof with one bit changed, the first half of one, one without its last byte; a proof of another program; a proof of a run that stopped with exit code 1; a core proof; SP1's mock; and a caller who contradicts the request. Sweeps over one proof beside them: 16 changed claims, 129 changed public values, 440 places with one bit changed, 27 truncated or extended files, all refused | measured |
| What does it need to build? | SP1's crate `sp1-verifier` and what lies below it; no SP1 SDK, no `protoc`, no Succinct toolchain | read in the lockfile, measured by building it without `protoc`; the Succinct toolchain was installed on the machine and not used |
| What was prepared for the GPU machine? | Scripts that pack the code and the data, set the machine up and make the proof. In part A they were tried as far as a laptop goes: the bundle end to end, a build of the prover with the CUDA feature from the bundle, the decisions on a card and a driver on made-up `nvidia-smi` output, and a whole run with the CPU prover and a stand-in for `nvidia-smi`. On the GPU machine they ran in part B | measured |
| May the chosen card be used as rented? | The card is an NVIDIA L40S, a data-centre card by NVIDIA's own table. Section 2.8 of NVIDIA's driver licence, which names GeForce and Titan, is read as not reaching it; the rental provider's terms were read. A reading of texts, not legal advice and not an approval; what was not established is in [`research/evidence/sp1-findings.md`](research/evidence/sp1-findings.md), section H13 | read |

Milestone M5, part B, recorded 23 Nov 2026: **the first proof of GPT-2 124M by this project.** On a rented
GPU machine with one NVIDIA L40S, on 22 Nov 2026, the scripts above set the machine up and made two
compressed proofs of the checked guest of M3, unchanged, with SP1's CUDA prover (6.10.0): the small synthetic
one of part A, and the request of 16 + 16 tokens of milestones M2 to M4 on GPT-2 124M. That is the proof the exit
test of M5 is about. In a second run the same day the same script made the synthetic proof again and a proof of
the request of 64 + 64 tokens of milestone M3; the last two rows are about that one. The proofs were copied
off and verified on the laptop. Commands, logs and output:
[`research/runs/M5-exit-test.md`](research/runs/M5-exit-test.md), part B. Derived figures:
`python3 -I model/m5_proof.py`. These are measurements of this project's programs, not a benchmark of SP1 or of
the card, and **no security claim follows from them.** One proof of each of two short requests says nothing
about 512 + 512 tokens beyond the projections below; that request was proved since, at milestone M6 (the next
table).

| Question | Result | Grade |
|---|---|---|
| Is there a proof, and does the verifier accept it? | Yes: one compressed proof for the recorded guest program and the recorded model commitment, accepted by `intgpt2-verify` on the GPU machine and on the laptop, which has no GPU and for this needs no weights, no hints and no prover | measured |
| How long did it take? | 1048.124 s of proving, 19.284 s to set up the key, 1.227 s to build SP1's client, 0.133 s for the one verification by SP1's client; 1071 s for the command by the clock of the script. The synthetic proof before it: 3.214 s of proving, 20.088 s for the key; in the second run it took 6.171 s and 39.318 s | measured, one run each |
| How much memory? | GPU memory in use at most 27,535 MiB over 205 samples, one about every 5 s (a peak between two samples is not seen); peak resident memory of SP1's GPU server 24,663,805,952 bytes, of the proving process 453,980,160 bytes. Other processes of the machine, and with them its total, were not measured | measured |
| How large is the proof, and how long does verifying take? | 1,272,787 bytes. On the laptop 0.33 s in the first run of the newly built command and 0.03 s in the next, with 8,404,992 and 8,142,848 bytes of memory | measured, one run each |
| What does the verifier refuse? | In each of 10 changed cases, for the expected reason: a claim with another mode, model commitment, semantics identifier, prompt token or reply token; changed public values; a proof with one bit changed, the first half of one, one without its last byte; a caller who contradicts the request. Nothing is shown about changes that were not tried | measured |
| What rate is that? | 3,110,497 cycles and 4,347,790 units of SP1's prover gas per second of proving, recursion to one constant-size proof included, from the cycles and gas of the same run in SP1's executor at milestone M3 | derived |
| What would a longer request take at that rate? | 64 + 64 tokens 1,459 s (proved since: the last two rows); 512 + 512 tokens 7,108 s by cycles and 7,206 s by gas (proved since, at M6: 6358.076 s, the next table). Proving need not grow in proportion to either | projected |
| Was the GPU busy all the time? | No: in 75 of the 205 samples `nvidia-smi` gave 0 % utilisation, in 32 at least 90 %, and 36.8 % on average. So the rate is one of this machine, GPU and host together; what limited it was not measured | samples measured, average derived |
| Did the scripts work there? | Yes, at the first try: the set-up ended with `SET UP`, the program and its verifying key computed there are the recorded ones, and each proof was made at its first attempt, in both runs | measured |
| What did the request of 64 + 64 tokens take? | 1441.584 s of proving, 20.610 s to set up the key; a proof of 1,273,171 bytes; GPU memory in use at most 27,407 MiB over 281 samples; peak resident memory of SP1's GPU server 25,245,364,224 bytes, of the proving process 553,431,040 bytes. `intgpt2-verify` accepts it on the laptop against the recorded model commitment and the request made here, in 0.41 s in the first run of the newly built command and 0.03 s in the next, and refuses the same 10 changed cases of it for the expected reason | measured, one run |
| What does it say beside the first? | 3,147,125 cycles and 4,401,521 units of gas per second of proving; it took 0.988 times the 1,459 s that the first one projects. At its rate 512 + 512 tokens project to 7,025 s by cycles and 7,118 s by gas (proved since, at M6) | derived; the last two projected |

Milestone M6, 23 Nov 2026: **the full request of the yardstick, 512 + 512 tokens, on GPT-2 124M, proved.** On a
rented GPU machine with one NVIDIA L40S, whose set-up log prints the card, driver, system and processors of the
machine of part B, the scripts of M5, unchanged, set the machine up and made two compressed proofs of the
checked guest of M3, unchanged, with SP1's CUDA prover (6.10.0): the small synthetic one, and the request of
`tests/requests/gpt2-512x512.txt`, the first 512 tokens of the 1,024-token sequence of the prompt set and the
model's greedy reply of 512 tokens. The proof was copied off and verified on the laptop. Commands, logs and
output: [`research/runs/M6-exit-test.md`](research/runs/M6-exit-test.md). Derived figures:
`python3 -I model/m5_proof.py --m6`. **What was measured is one compressed proof, of one request, made in one
run on one machine.** These are measurements of this project's programs, not a benchmark of SP1 or of the
card, and **no security claim follows from them.**

| Question | Result | Grade |
|---|---|---|
| Is there a proof, and does the verifier accept it? | Yes: one compressed proof for the recorded guest program and the recorded model commitment, 1,276,755 bytes, accepted by `intgpt2-verify` on the GPU machine and on the laptop: 0.51 s in the first run of the newly built command, 0.03 s in the next | measured |
| How long did it take? | 6358.076 s of proving, 106.0 minutes; 17.022 s to set up the key, 0.993 s to build SP1's client, 0.128 s for the one verification by SP1's client; 6389 s for the command by the clock of the script. The synthetic proof before it: 2.792 s of proving, 17.060 s for the key | measured, one run each; the minutes derived |
| How does it compare with the projections? | 0.895 times the 7,108 s that the proof of 16 + 16 tokens projected by cycles and 0.882 times its 7,206 s by gas; 0.905 and 0.893 times the 7,025 s and 7,118 s of the proof of 64 + 64 tokens. That is 3,477,268 cycles and 4,927,720 units of gas per second of proving | derived; the projections projected |
| How much memory? | GPU memory in use at most 27,249 MiB over 1241 samples, one about every 5 s (a peak between two samples is not seen); peak resident memory of SP1's GPU server 32,282,886,144 bytes, of the proving process 2,487,296,000 bytes. Other processes of the machine, and with them its total, were not measured | measured |
| What does the verifier refuse? | The same 10 changed cases as for the two short proofs, each for the expected reason: a claim with another mode, model commitment, semantics identifier, prompt token or reply token; changed public values; a proof with one bit changed, the first half of one, one without its last byte; a caller who contradicts the request. Nothing is shown about changes that were not tried | measured |
| Was the GPU busy all the time? | No: in 317 of the 1241 samples `nvidia-smi` gave 0 % utilisation, in 228 at least 90 %, and 45.4 % on average. What limited the rate was not measured | samples measured, average derived |
| What does it say about the cost against serving? | Nothing at M6: the time to serve the request was not measured then. It was measured afterwards on the same model of card, and the multiple of this proof is 2.05 x 10^5 ("Serving GPT-2 124M" below). The multiples at the top of this file are for Llama 3.1 8B and stay projections | not measured at M6; derived since |
| Did the scripts work there? | Yes, at the first try: the set-up ended with `SET UP`, the program and its verifying key computed there are the recorded ones, and each proof was made at its first attempt | measured |

Serving GPT-2 124M, 23 Nov 2026: the other half of the yardstick for the three requests that were proved. The
float GPT-2 124M of OpenAI's release, in bfloat16, served with vLLM 0.11.0 on a rented machine with one NVIDIA
L40S, the model of card of the proofs: random prompts of n tokens, greedy replies of exactly n tokens, every
request handed to the engine at once, three timed runs at each of two levels of concurrency. Commands, logs and
output: [`research/runs/serving-time.md`](research/runs/serving-time.md). Derived figures:
`python3 -I model/serving.py`. **The multiple is of one L40S over one L40S**, not the benchmark's figure, which
serves on an H200; and what was served is the float model, what was proved the integer one.

| Request | GPU-seconds per served reply, at full load | Reply tokens served per second | Proving (M5, M6) | Multiple | Grade |
|---|---|---|---|---|---|
| 16 + 16 tokens | 4.1684 x 10^-4 s | 38,384 | 1048.124 s | 2.51 x 10^6 | serving measured, three runs; proving measured, one proof; the rest derived |
| 64 + 64 tokens | 1.4106 x 10^-3 s | 45,369 | 1441.584 s | 1.02 x 10^6 | the same |
| 512 + 512 tokens | 3.0962 x 10^-2 s | 16,536 | 6358.076 s | **2.05 x 10^5** | the same |

- The proving time is SP1's prover alone: the reply, the hints and the key were made before it. The yardstick
  counts generation in.
- Serving was not tuned, and the GPU was at 90 % utilisation or more in 4 of 1,335 samples taken while a model
  was loaded (samples measured, count derived). A server that kept the card busier would make every multiple larger.
- The fixed costs of a proof weigh most on a short request: from 16 + 16 tokens to 512 + 512, serving one reply
  takes 74.3 times as long and proving it 6.07 times (derived).
- Design 1, the forward pass as ordinary code, was neither run on the full request nor proved. On the same card,
  at the rates of the proofs of the full request, it projects to 166,619 to 247,300 s of proving and a multiple of
  5.38 x 10^6 to 7.99 x 10^6 (projected; `python3 -I model/serving.py --design1`, which prints its assumptions).

Milestone M7, 24 Nov 2026: **a cheaper guest, measured in SP1's executor.** The guest of M3 was changed in
three steps, each its own program, measured on the requests of 16 + 16 and 512 + 512 tokens: the digest of the
hints by SP1's Poseidon2 precompile instead of SHA-256 (decision D-011), the guest's digest of the logits by the
same sponge, and the code outside the products tuned without changing an integer. Nothing was proved; the
proofs above are of the program of M3, which the verifier of M7 refuses for its key. Commands and output:
[`research/runs/M7-exit-test.md`](research/runs/M7-exit-test.md). Derived figures: `python3 -I model/m7_guest.py`.

| Full request, 512 + 512 tokens | Program of M3 | Program of M7 | Grade |
|---|---|---|---|
| Cycles in SP1's executor | 22,108,731,834 | 18,836,985,890: 14.80 % fewer | measured; share derived |
| Prover gas | 31,330,818,140 PGU | 21,618,071,690 PGU: 31.00 % less | measured; share derived |
| Of which the digest of the hints by Poseidon2 instead of SHA-256 | | 23.54 % less gas on its own; Keccak-256 instead would have given 1.59 % | derived |
| Request of 16 + 16 tokens | 4,557,022,592 PGU | 4,347,023,801 PGU: 4.61 % less | measured; share derived |

The logits are bit for bit those of the records: the native logits of both requests keep their SHA-256, and the
guest's digest of its logits is the native one. Milestone M8 proved this program on a GPU: below.

Milestone M8, 24 Nov 2026: **the program of M7 on a GPU.** The cheaper program was proved with SP1's CUDA prover
on a rented NVIDIA L40S, on a machine with the same hardware as the proofs of M5 and M6, once on 16 + 16 tokens and
once on the full request, and each proof was verified on the laptop against the key of M7, with the same ten
changed cases refused. Commands and output: [`research/runs/M8-exit-test.md`](research/runs/M8-exit-test.md).
Derived figures: `python3 -I model/m5_proof.py --m8` and `python3 -I model/serving.py --proofs
research/runs/M8-exit-test.md`.

| | 16 + 16 tokens | 512 + 512 tokens | Grade |
|---|---|---|---|
| Proving, program of M3 (M5, M6) | 1048.124 s | 6358.076 s | measured, one proof each |
| Proving, program of M7 (M8) | 893.255 s | 4673.533 s | measured, one proof each |
| M7 over M3: proving, cycles, prover gas | 0.852, 0.978, 0.954 | 0.735, 0.852, 0.690 | derived |
| Multiple of serving cost, program of M7 | 2.14 x 10^6 | **1.51 x 10^5** | derived |
| Peak resident memory of SP1's GPU server | 24,851,451,904 bytes | 32,620,949,504 bytes | measured |
| Samples with the GPU at 0 % | 58 of 178 | 222 of 915 | measured |

- In the samples of the full request with the GPU at 0 %, SP1's GPU server had still been working on the CPUs:
  1,168.6 % of one CPU on average in the seconds before them, against 1,226.0 % before the samples with the GPU at
  90 % or more (derived). Over the readings of the container's counters during the full request, the only proof
  with such readings, the container reached its quota of CPU time in 11.2 % of its periods (derived). What the GPU waited for is not
  established: SP1 prints nothing during the proof at the level the runs logged.
- One proof of each request and program, on one machine; no security claim.

After M8, 24 Nov 2026: **the program of M7 on 64 + 64 tokens.** The same day, the request
of 64 + 64 tokens that milestone M5 proved with the program of M3 was proved with the program of M7 too, once, on a
machine of the same kind, and the proof was verified on the laptop against the key of M7, with the same ten changed
cases refused. Commands and output: [`research/runs/M8-64x64.md`](research/runs/M8-64x64.md). Derived figures:
`python3 -I model/m5_proof.py research/runs/M8-64x64.md --against research/runs/M5-exit-test.md` and `python3 -I
model/serving.py --proofs research/runs/M8-64x64.md`.

| 64 + 64 tokens | Program of M3 (M5) | Program of M7 | Grade |
|---|---|---|---|
| Proving | 1441.584 s | 1204.220 s | measured, one proof each |
| M7 over M3: proving, cycles, prover gas | | 0.835, 0.935, 0.863 | derived |
| Multiple of serving cost | 1.02 x 10^6 | 8.54 x 10^5 | derived |
| Samples with the GPU at 0 % | 99 of 281 | 91 of 237 | measured |

As on 16 + 16 tokens, the proving time fell by more than the cycles and the gas; the GPU was at 0 % in a larger share
of the samples than with the program of M3, 38.4 % against 35.2 % (derived), and what it waited for is not
established. One proof of each request and program; no security claim.

Milestone M9, 24 Nov 2026 (UTC): **feed the GPU.** SP1's GPU server was read in its source
([`research/evidence/sp1-findings.md`](research/evidence/sp1-findings.md), section H15), and the program of M7 was
proved under the configurations of the plan on two rented machines with one NVIDIA L40S each: machine 1, a Xeon Gold
6438M host with a container of 40.96 CPUs, and machine 2, the kind of machine of M5 to M8 (a Xeon Platinum 8558 host,
23.04 CPUs). Every proof was verified on the laptop against the key of M7, with the same ten changed cases refused for
each proof of GPT-2 124M. Commands and output: [`research/runs/M9-exit-test.md`](research/runs/M9-exit-test.md).
Derived figures: `python3 -I model/m5_proof.py --m9`, `python3 -I model/m5_proof.py --permits` on the files of the
machines, and `python3 -I model/serving.py --proofs research/runs/M9-exit-test.md`.

| 16 + 16 tokens | Proving | Over R1 of its machine | GPU, mean | Samples at 0 % | Permit of the GPU server free | Grade |
|---|---|---|---|---|---|---|
| Machine 2, SP1's defaults (M8's kind of machine) | 960.820 s | 1.000 | 39.3 % | 40.5 % | 368.3 s | measured; shares and ratios derived |
| Machine 1, SP1's defaults (R1) | 510.109 s | 1.000 | 57.9 % | 19.4 % | 70.1 s | as above |
| Machine 1, 20 CPUs (R2) | 544.724 s | 1.068 | 67.0 % | 11.8 % | 103.3 s | as above |
| Machine 1, 10 CPUs (R3) | 680.151 s | 1.333 | 42.7 % | 38.7 % | 204.7 s | as above |
| Machine 1, no verification of each shard, one fixed key (R4) | 498.207 s | 0.977 | 67.7 % | 9.9 % | 64.1 s | as above |
| Machine 1, R4 and eight core workers (R5) | **426.886 s** | 0.837 | 74.2 % | 4.6 % | 5.1 s | as above |

| 512 + 512 tokens | Proving | Over M8's 4673.533 s | GPU, mean | Samples at 0 % | Permit free | Multiple of serving cost |
|---|---|---|---|---|---|---|
| Machine 1, the configuration of R5 | **2484.701 s** | 0.532 | 75.7 % | 2.6 % | 12.3 s of 2481.9 s | **8.02 x 10^4**, from 1.51 x 10^5 |

The full request's row: proving and samples measured; the ratio, shares and multiple derived; one proof, on another
machine than M8's and with other settings. The multiple is of one L40S over one L40S, as in
`research/runs/serving-time.md`.

- **What the GPU waited for**, as far as the source and the server's lines at level debug show it: the server has one
  permit for the card; with SP1's defaults the GPU was idle mostly while no proof held it, that is while each of the four
  core workers was on a step on the CPU (making a shard's record and traces, verifying a shard proof, running a
  normalize program). With eight core workers the permit was held 98.8 % of the proving time of 16 + 16 tokens
  (derived). How much of the time inside the permit the card computed is not established.
- **The machines differ in more than their CPUs**: the quota of the container, the kernel, the driver and the ECC of the
  card. Machine 1 took 0.531 times as long as machine 2 with the same defaults (one proof each), but which difference
  did it is not established; per shard, machine 2 was slower both on the CPU and holding the permit.
- One proof of each configuration: every ratio above is of two runs. No security claim.

Milestone M10, 26 Nov 2026 (UTC): **a second architecture.** The claim under test was the README's first line at the time, a
new model is a new program and not a new prover. Gemma 3 270M (Google's model, released under the Gemma Terms of
Use, https://ai.google.dev/gemma/terms, with the Gemma Prohibited Use Policy; `scripts/m10-setup.sh` downloads it, and
whoever runs that script is bound by both) was
written as an integer model ([`specs/SPEC-0004-integer-gemma3.md`](specs/SPEC-0004-integer-gemma3.md), Draft) and run
by a second guest program with its own key, and proved with the same SP1 6.10.0, the same `crates/check` and the same
verifier code as GPT-2 124M, whose program is unchanged: 16 + 16 tokens and the full request of 512 + 512 tokens, once
each, on one rented NVIDIA L40S, both verified on the laptop with the ten changed cases refused. Commands and output:
[`research/runs/M10-exit-test.md`](research/runs/M10-exit-test.md). Derived figures: `python3 -I model/m10_gemma3.py`
(with `--runs`, `--tamper`, `--calibration`), `python3 -I model/m10_touched.py`, `python3 -I model/m5_proof.py --m10`
(and `--permits`, `--chunks` on the files of the machine), `python3 -I model/serving.py --m10`.

| | Gemma 3 270M | GPT-2 124M | Grade |
|---|---|---|---|
| Integer weights file | 273,120,524 bytes | 128,057,104 bytes | measured |
| Fidelity: the float model's top token, every position of the 20 prompts | 1,015 of 1,059, **95.85 %** | 1,050 of 1,070, 98.13 % | counts measured, percentages derived; each model has its own tokenizer, so the positions differ |
| Checked guest, 16 + 16 tokens, SP1's executor | 6,886,962,470 cycles; 9,429,216,220 PGU | 3,188,878,237; 4,347,023,801 (program of M7) | measured; 2.160 and 2.169 times, derived |
| Checked guest, 512 + 512 tokens, SP1's executor | 30,433,454,400 cycles; 38,556,036,711 PGU | 18,836,985,890; 21,618,071,690 | measured; 1.616 and 1.784 times, derived |
| Tamper cases, 16 + 16 tokens | 29 of 29 ended as expected, 27 of them refusals | 29 of 29 (M4) | measured; nothing about changes that were not tried |
| Proof of 16 + 16 tokens, one L40S, the settings of M9's run R5 | 1,387.265 s | 426.886 s (M9, another machine) | measured, one proof each; 3.250 times, derived |
| **Proof of 512 + 512 tokens**, the same | **5,254.337 s**, a proof of 1,276,757 bytes | 2,484.701 s (M9) | measured, one proof each; 2.115 times, derived |
| Shards of the two proofs' executions | 1,873; 6,858 | 594; 3,548 | measured from the proofs' outputs; 3.153 and 1.933 times, derived |
| Serving one reply of 512 + 512 tokens at full load, vLLM 0.11.0 on one L40S | 4.3907 x 10^-2 GPU-seconds | 3.0962 x 10^-2 (another machine) | derived from measured runs; 1.418 times |
| **Multiple of serving cost**, the full request | **1.20 x 10^5** | 8.02 x 10^4 | derived; 1.491 times |

- **What the second architecture touched** (derived from `git diff --numstat`): nothing under `crates/guest`,
  `crates/claim`, `crates/verifier/src` or SP1's versions; `crates/check/src` gained 154 lines in three files and
  `crates/model/src` 53 in two, with no existing line changed. The check took the sizes of the products from the
  first model's configuration, so it gained two functions that take them from the model: the claim holds for SP1,
  the claim format and the verifier's code, and not in its strict form for the check.
- **Prover gas did not predict the proving time across the two programs**: the proofs took 1.498 and 1.186 times
  GPT-2's proving time scaled by the ratio of gas (derived), with more shards and a time per shard on the card
  close to GPT-2's (the medians are in the record's table). SP1 charges every word of memory a shard touches for the first time, and the check's pass over the head matrix
  of 262,144 rows, column by column, touches three new words at every step (`research/evidence/sp1-findings.md`,
  section H16; 3.04 and 3.15 words a step derived from the shards' lengths). Not established beyond that; the pass was
  not changed.
- Two models, two programs, other machines, one proof and one serving run each: no ratio above is of one thing
  changed. The float model is served and the integer model proved. No security claim.

Milestone M11, 27 Nov 2026: **going public.** Nothing was rented and nothing was proved. The two proofs of the
full request, GPT-2 124M's of milestone M9 and Gemma 3 270M's of milestone M10, were prepared as assets of the
release `v0.1.0` (`plan/DECISIONS.md`, D-016) and verified in a fresh clone on the laptop with
`scripts/verify-release.sh`. Commands and output: [`research/runs/M11-exit-test.md`](research/runs/M11-exit-test.md).
Derived figures: `python3 -I model/public.py`.

| In a fresh clone, on an Apple M4 Pro laptop | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| The proof file | 1,276,755 bytes, SHA-256 `bbc4fb70...9b35` | 1,276,757 bytes, SHA-256 `47e5e4e0...54c8` | measured |
| Building the verifier, the Rust crates already downloaded | 22.19 s | 17.94 s | measured, one run |
| Verifying the proof, the first run of the newly built command | 0.55 s | 0.38 s | measured, one run |
| Changed copies of the proof and of the request | 10 of 10 refused, each for its reason | 10 of 10 refused, each for its reason | measured; nothing about changes that were not tried |
| The whole script, both models | 42.50 s | | measured, one run |
| Proving, in GPU-hours of one L40S | 0.69 | 1.46 | derived from the one proof of each |

No security claim: `VERIFIED` means that SP1's verifier accepts the proof for the recorded program and that the
public values are the claim. Since milestone M12 the files prepared for the release are two proofs of the programs of M12
(below: those made with SP1's released GPU server, after the exit test); the table above is of the proofs of M9 and M10, which verify with the code of commit `69d6616`.

Milestone M12, 28 Nov 2026: **Stage 2 complete.** Two changes to both guest programs, measured in SP1's executor
on the laptop (part A) and then proved on one rented machine with one NVIDIA L40S (part B). The check's one pass
over a weight matrix reads it block after block of rows instead of column after column (the plan's item 3), and
one run of a guest, so one proof, may hold several requests on one model (item 2). Both programs are new files
with new keys; the proofs of M9 and M10 verify with the code of the commit before M12 (`69d6616`), which a fresh
clone showed. Part B also proved the programs before M12 again on its machine (item 4, the control) and tried a
patched build of SP1's GPU server (item 1). Commands and output:
[`research/runs/M12-exit-test.md`](research/runs/M12-exit-test.md). Derived figures:
`python3 -I model/m12_stage2.py`, and with `--proofs` those of part B. The tables of part A come first.

| One request, SP1's executor | GPT-2 124M, 16 + 16 | GPT-2 124M, 512 + 512 | Gemma 3 270M, 16 + 16 | Gemma 3 270M, 512 + 512 | Grade |
|---|---|---|---|---|---|
| Cycles, programs of M12 | 3,008,618,984 | 18,647,821,305 | 6,493,188,096 | 29,966,891,601 | measured, one run each |
| Cycles, programs before (M7, M10) | 3,188,878,237 | 18,836,985,890 | 6,886,962,470 | 30,433,454,400 | measured |
| Change | -5.65 % | -1.00 % | -5.72 % | -1.53 % | derived |
| Prover gas, programs of M12 (PGU) | 4,223,989,121 | 21,435,735,219 | 9,133,693,194 | 38,160,813,209 | measured, one run each |
| Prover gas, programs before | 4,347,023,801 | 21,618,071,690 | 9,429,216,220 | 38,556,036,711 | measured |
| Change | -2.83 % | -0.84 % | -3.13 % | -1.03 % | derived |

The new pass gives the values of the old one on every weight matrix of both models, 49 of GPT-2 124M and 73 of
Gemma 3 270M, with the challenges of each recorded run (measured: the lines `PASS-ORDERS`, none differing). Its
inner loop has 35 instructions for two steps where the old one had 19 for one (read in the guest's disassembly).
What the new order does to the number of shards of a proof, which is what it was made for
(`research/evidence/sp1-findings.md`, section H16), the executor does not report: part B, below, measured it.

| Several requests in one run, SP1's executor | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| Eight requests of 16 + 16 tokens: cycles; prover gas | 5,304,891,025; 6,593,252,486 PGU | 11,226,390,825; 14,308,624,935 PGU | measured, one run each |
| The same, per request | 663,111,378 cycles; 824,156,561 PGU | 1,403,298,853 cycles; 1,788,578,117 PGU | derived |
| Against one such request alone | 4.537 times fewer cycles, 5.125 times less gas | 4.627 times fewer cycles, 5.107 times less gas | derived |
| Two requests of 512 + 512 tokens: cycles; prover gas | 34,558,620,423; 38,746,818,382 PGU | 54,087,233,910; 68,027,953,745 PGU (run on the rented machine: the laptop has not the memory) | measured, one run each |
| The same, per request, against one alone | 1.079 times fewer cycles, 1.106 times less gas | 1.108 times fewer cycles, 1.122 times less gas | derived |
| The part of a run that does not grow with its requests, 16 + 16 tokens | 2,680,580,121 cycles, 89.1 % of one request alone | 5,817,016,278 cycles, 89.6 % | derived from the two runs of that size |
| The same, 512 + 512 tokens | 2,737,022,187 cycles, 14.7 % | 5,846,549,292 cycles, 19.5 % | derived |

- That part is the hash and the loading of the weights file, the one pass over every weight matrix and the
  challenge vectors: the regions of the cycle tracker that a run enters once add up to nearly the same figures
  (2,680,064,912 and 5,816,744,796 cycles, measured regions, summed).
- A batch of eight short requests is 5.1 times cheaper per request in prover gas for both models; by the same
  split a batch without end would be 12.5 and 12.4 times cheaper (derived, an extrapolation of two measured runs).
  On the full request the gain is small, because there the part paid once is 14.7 % of GPT-2 124M's cycles and
  19.5 % of Gemma 3 270M's.
- Where the cycles of one full request go (measured regions): the models' own code between the products is
  36.95 % of GPT-2 124M's cycles and 31.72 % of Gemma 3 270M's, the sums of the checks 37.24 % and 31.74 %, the
  pass over the weight matrices 11.64 % and 15.70 %. GPT-2's code between the products was tuned at M7 and
  Gemma's was not; per position Gemma's takes 1.38 times as many cycles, for a model of other sizes, which is
  not a comparison of one thing changed. Nothing was changed for this.
- These are cycles and prover gas in SP1's executor, not proving times; M10 found that prover gas does not
  predict the proving time across programs. No multiple of serving cost follows from them. No security claim:
  SPEC-0002 is a draft, and that its sketch carries over to challenges shared by several requests has not been
  argued.

**Part B, on one rented machine**, 28 Nov 2026: one NVIDIA L40S, Intel Xeon Gold 6430, a quota of 30.72 CPUs for
the container, SP1 6.10.0 with the settings of M9's configuration R5. One proof of each row, each verified on
the machine and again on the laptop (12 proofs, 114 changed cases refused; `scripts/m12-verify.sh`). **The
batches and the full requests were made with a patched build of SP1's GPU server**
(`patches/sp1-gpu-server-v6.10.0-permit.patch`), which is not SP1's code and which Succinct Labs has not
reviewed; the zkVM, its proof system and its verifier are SP1's own.

| On one machine | Program | GPU server | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|---|---|
| 16 + 16 tokens, the control | before M12 | released | 567.112 s, 594 shards | 1,652.159 s, 1,873 shards | times measured; shards counted from SP1's lines, here and below |
| That machine over the machines of M9 and M10, same program, request and settings | | | 1.328 times as long | 1.191 times as long | derived, one proof on each |
| 16 + 16 tokens | M12 | released | 540.375 s, 559 shards | 1,165.405 s, 1,230 shards | measured |
| Against the control | | | 0.953 times the time, 0.941 times the shards | 0.705 times the time, 0.657 times the shards | derived |
| 16 + 16 tokens | M12 | patched | 536.780 s | 1,162.088 s | measured |
| The patched server against the released one | | | 0.993 times | 0.997 times; both models together 0.996 times | derived |
| Eight requests of 16 + 16 tokens in one proof | M12 | patched | 879.427 s, 939 shards | 1,974.469 s, 2,143 shards | measured |
| Per request of that batch | | | 109.928 s | 246.809 s | derived |
| Against one such request alone, with the same server | | | 4.883 times cheaper | 4.708 times cheaper | derived |
| The full request, 512 + 512 tokens | M12 | patched | 3,185.269 s, 3,507 shards, 1,276,763 bytes | 5,627.036 s, 6,205 shards, 1,276,765 bytes | measured |
| Served on that machine, GPU-seconds per reply at full load | | | 3.2064 x 10^-2 | 4.4360 x 10^-2 | derived from the serving runs |
| Multiple of serving cost, one request proved alone | | | 9.93 x 10^4 | 1.27 x 10^5 | derived |
| The same at M9 and M10, other machines, the programs before | | | 2,484.701 s, 3,548 shards, 8.02 x 10^4 | 5,254.337 s, 6,858 shards, 1.20 x 10^5 | measured; multiples derived |
| That earlier proof at the control's machine ratio | | | 3,301 s | 6,258 s | projected, from one pair of runs |
| The proof of M12 over that projection | | | 0.965 times | 0.899 times | derived from a projection |

- **The programs of M12, which hold items 2 and 3 together, did what H16 suggested of item 3** (no program
  with item 3 alone was proved): Gemma 3 270M's proof of the short request was cut into
  0.657 times the shards and took 0.705 times the time, for 0.969 times the prover gas. With the programs of
  M12 the two models take the same seconds per 10^9 PGU on this machine, 127.930 and 127.594, where the programs
  before took 130.460 and 175.217. On the full request Gemma 3 270M took 1.767 times GPT-2 124M's time for
  1.780 times the prover gas; at M9 and M10, on two machines, it was 2.115 times for 1.784 times.
- **Item 1, the patched GPU server, showed no gain**: 0.996 times the time over both models, with the permit
  held 98.2 % to 99.0 % of the time by either server. A difference of 0.4 % between one run of each shows
  nothing either way. With eight pinned buffers for the core prover the patched build took 1.029 times its own
  time. The machine's script went on with the patched server because its sum was the smaller.
- **Item 2, the batch**: per request 4.883 and 4.708 times cheaper than one alone, a little under the 5.125 and
  5.107 times of the prover gas.
- **The multiples are higher than at M9 and M10** (1.238 and 1.060 times) although the programs are cheaper:
  by the control the machine proved 1.328 and 1.191 times as slowly as the machines of the earlier proofs, and
  it served only 1.036 and 1.010 times as slowly as the machines of the earlier serving runs. Why it proved
  more slowly is not established: its container's quota of 30.72 CPUs lies between M9's 40.96 and M10's 30.60,
  and the quota held its processes back in far more periods (the record, "Item 4"). The full request was not proved on this machine with the programs before, so
  what M12 did to the full request was known here only as the projection of the table. The proofs made after
  the exit test, below, did not bear it out for GPT-2 124M: 1.000 times at that machine's control ratio, where
  this table projects 0.965 times.
- One proof of each run: every ratio is of two proofs. No security claim.

**After the exit test, the full requests again: SP1's released GPU server, a faster machine**, 28 Nov 2026.
The programs of M12, unchanged, on a third rented machine with one NVIDIA L40S: two Intel Xeon Gold 6438M, a
quota of 40.96 CPUs for the container, the settings of R5. A second machine before it proved the control of
GPT-2 124M in 448.967 s, 1.052 times the time of M9's machine, and was given back there, as the gate of the
machine's script said. Commands and output:
[`research/runs/M12-full-requests.md`](research/runs/M12-full-requests.md); derived figures:
`python3 -I model/m12_stage2.py --proofs research/runs/M12-full-requests.md`. Each proof was verified on the
machine and again on the laptop (the second machine's one proof with 11 changed cases refused, the third's
four with 42).

| On the third machine, SP1's released GPU server | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| 16 + 16 tokens, the control: the programs before M12 | 423.634 s, 594 shards | 1,278.247 s, 1,873 shards | times measured; shards counted from SP1's lines |
| That machine over the machines of M9 and M10, same program, request and settings | 0.992 times | 0.921 times | derived, one proof on each |
| That machine over the machine of the exit test | 0.747 times | 0.774 times | derived, one proof on each |
| The full request, 512 + 512 tokens, the programs of M12 | 2,466.357 s, 3,507 shards, 1,276,763 bytes | 4,340.115 s, 6,205 shards, 1,276,765 bytes | measured |
| Seconds per 10^9 PGU | 115.058 | 113.732 | derived |
| Over the proof of M9 or M10 | 0.993 times | 0.826 times | derived, two machines |
| Over that earlier proof at the control's machine ratio | 1.000 times | 0.896 times | derived from a projection of one pair of runs |
| Served on that machine, GPU-seconds per reply at full load | 2.6460 x 10^-2 | 3.9085 x 10^-2 | derived from the serving runs |
| Multiple of serving cost, one request proved alone | 9.32 x 10^4 | 1.11 x 10^5 | derived |
| That multiple over the one of M9 or M10 | 1.162 times | 0.928 times | derived |

- **Gemma 3 270M's full request is proved faster than at M10 by more than the machine explains**, and its
  multiple is lower than M10's 1.20 x 10^5 (two machines, each multiple with its own machine's serving run).
- **GPT-2 124M's full request shows no gain in proving time from the programs of M12**: 1.000 times M9's at
  the control's ratio, where the short request on the machine of the exit test had shown 0.953 times. One pair
  of runs on each machine cannot say whether that is the request or the machines.
- **GPT-2 124M's multiple is higher than M9's 8.02 x 10^4** because this machine served a reply in 0.855 times
  the GPU-seconds of the serving run that M9's multiple was derived with, which was made on another machine
  than M9's proof. So the lowest multiple of GPT-2 124M is still M9's, and `README.md` leads with it.
- **The two models prove at nearly one rate per unit of prover gas** on this machine: Gemma 3 270M took 1.760
  times GPT-2 124M's time for 1.780 times the prover gas and 1.769 times the shards.
- **Not a comparison of the two GPU servers**: these proofs took 0.774 and 0.771 times the time of the exit
  test's full requests, made with the patched server, and the controls 0.747 and 0.774 times: the machines
  differ by as much.
- **The release's files are these two proofs.** `scripts/verify-release.sh` in a fresh clone on an Apple M4 Pro
  laptop took 39.51 s, of which 19.86 s and 17.23 s built the two verifiers and 0.36 s and 0.36 s verified the
  two proofs (measured, one run), with 10 of 10 changed copies refused for each. With the two proofs of the
  exit test it had taken 39.69 s (`research/runs/M12-exit-test.md`, section 16).
- One proof of each run: every ratio is of two proofs. No security claim.

**Milestone M13, the cost of an inner-product precompile in SP1** (stage 3), 29 Nov 2026, on the development
machine and at no cost; nothing was proved and nothing was built in SP1. SP1 6.10.0's source was read for what a
new table takes (`research/evidence/sp1-findings.md`, section H17), and the check's sums were run through SP1's
existing 256-bit multiply-add, which multiplies and adds with no modulus, in a variant of both programs that is never
the recorded program (`crates/check/src/wide.rs`, the feature `sums-uint256`). Commands and output:
[`research/runs/M13-exit-test.md`](research/runs/M13-exit-test.md); derived figures:
`python3 -I model/m13_precompile.py`.

| SP1's executor, one run each | GPT-2 124M, 16 + 16 | GPT-2 124M, 512 + 512 | Gemma 3 270M, 16 + 16 | Gemma 3 270M, 512 + 512 | Grade |
|---|---|---|---|---|---|
| Cycles, programs of M12 (the same as in M12's record) | 3,008,618,984 | 18,647,821,305 | 6,493,188,096 | 29,966,891,601 | measured |
| Cycles, the variant with the 256-bit multiply-add | 2,175,143,776 | 15,965,024,688 | 4,681,510,764 | 25,367,561,087 | measured |
| Over the programs of M12 | 0.723 times | 0.856 times | 0.721 times | 0.847 times | derived |
| Prover gas, programs of M12 (PGU) | 4,223,989,121 | 21,435,735,219 | 9,133,693,194 | 38,160,813,209 | measured |
| Prover gas, the variant (PGU) | 4,471,917,109 | 23,801,167,813 | 9,670,087,275 | 41,485,868,718 | measured |
| Over the programs of M12 | 1.059 times | 1.110 times | 1.059 times | 1.087 times | derived |
| Calls of the operation | 130,398,736 | 489,542,912 | 281,170,176 | 761,274,368 | measured: one for each multiply-accumulate of the check |

- **Every sum the same.** A third build, the self-test, makes every sum both ways and stops at the first that
  differs, the sums of the positions and the steps of the running sum compared as integers and the pass over a
  weight matrix as the field elements it gives; it ran to the end on all four requests and accepted them (measured).
  Natively every test of the check passes with the variant in its place, and the pass's integers are the loop's.
- **Fewer cycles, more prover gas.** A call is one row of SP1's 256-bit table, 477 columns and 297 constraints, and
  the `ecall`'s row: 10.555 PGU, and with the 10 instructions around it 17.3 to 17.4 PGU a term in the pass and the
  sums of the products with a weight matrix, against 16.267 PGU for the loop's 18 instructions of a term (derived
  from the tables and the programs' disassembly).
- **A dedicated table, projected** from these runs (every row of memory kept, a row of the table per term between
  the arithmetic in limbs of 8 bits with its reads and a row as wide as SP1's 256-bit table, a fixed number of
  terms a call): on the full request 1.17 to 1.46 times less prover gas for GPT-2 124M and 1.15 to 1.38 times less
  for Gemma 3 270M; 1,689 to 2,103 s and 3,148 to 3,785 s of proving at the rate of M12's third machine, where
  those proofs took 2,466.357 s and 4,340.115 s; multiples of serving cost of 6.38 x 10^4 to 7.95 x 10^4 and
  8.05 x 10^4 to 9.68 x 10^4 with that machine's serving runs (projected). If the sums cost nothing: 1.62 and 1.51
  times less gas with every row of memory kept (projected), 1.96 and 1.90 times fewer cycles (derived). The same
  method predicts the variant's measured gas within 1.0 % to 5.3 %, but explains only 50 % and 38 % of its change on
  the full requests (83 % and 81 % on the short); if a table paid the rest as well, the lower bound would be 1.35
  and 1.28 times. Prover gas did not predict proving time across programs at M10.
- **What building it takes**: a fork of SP1, its executor, its core machine, its map of recursion keys (185,862
  today, counted in the release's file) and its verifier's root; about 6.5 to 10.5 days on the laptop and 3 to 4
  GPU-hours (estimates; `docs/02-designs.md`, "From design 2 to design 3"). Proofs made with it verify only with
  the fork's verifier. It was decided on 29 Nov 2026 not to build it before the release (`plan/DECISIONS.md`,
  D-020, amended by D-023), and on 7 Dec 2026 that it waits as the fallback behind build B of stage 4 (D-025); the
  README states the best case of this projection only.
- No security claim; the variant's figures are of SP1's executor, not proofs.

The benchmark adapter, rehearsed, 2 Dec 2026 (UTC): item 6 of `plan/ROADMAP.md`, not a milestone. The adapter for
the inference-proofs benchmark, a draft in a fork (https://github.com/darshankabariya/inference-proofs/pull/1,
commit `25f6e5a7`), ran on one rented NVIDIA H200: the steps of its Dockerfile natively, then its subcommands on
the full request of GPT-2 124M, with the prover bound to 15 CPUs as the benchmark's hosted jobs bind it. Outside
the benchmark's harness and image. Record: [`research/runs/adapter-rehearsal.md`](research/runs/adapter-rehearsal.md);
GPU-hours: `python3 -I model/adapter_rehearsal.py`.

| Question | Result | Grade |
|---|---|---|
| Does the full request go through the adapter? | Yes: `setup`, `commit`, `prove`, `verify` (`accept`, with no GPU) and `perturb`, each at the first try | measured, one run |
| How long did `prove` take? | 2,680.421 s, of which 2,653.367 s in SP1's prover; the proof has 1,276,763 bytes. One machine, set beside no other's | measured, one run |
| How long did `verify` take? | 0.217 s, on the CPU, opening nothing of the model | measured, one run |
| Is it what the development laptop gives? | The same reply at all 512 positions, and the same commitments of W and W' | measured, one run each |
| Would it run in the benchmark's runner as it stands? | No, twice: SP1's executor used up to 3.34 GiB of `/dev/shm`, where the runner leaves Docker's 64 MB; and SP1 runs its native executor from `temp_dir()`, which the runner mounts `noexec` (`research/evidence/sp1-findings.md`, H18) | measured; the mounts read in a container with the runner's flags |
| GPU-hours | 1.051 for the run; 1.603 for item 6 in all, 40 % of its cap of 4 | billed hours measured; the rest derived |

GPT-2 124M on one NVIDIA RTX PRO 6000 Blackwell Server Edition, 3 Dec 2026 (UTC): not a milestone. The question was
whether this card proves GPT-2 124M's full request faster than the L40S of machine 3 of M12, with the same script,
programs, settings and released GPU server, and a gate set before the rental: the control of 16 + 16 tokens had to
take at most 368 s, machine 3's 423.634 s over 1.15. It took 457.089 s, and the run stopped there: no full request
and no serving run, so no multiple of serving cost on this card. Record:
[`research/runs/rtx-pro-6000-gpt2.md`](research/runs/rtx-pro-6000-gpt2.md); figures: `python3 -I model/rtx_pro_6000.py`.

| Question | Result | Grade |
|---|---|---|
| Does SP1 6.10.0's released GPU server run on compute capability 12.0? | Yes: the smallest proof and the control made and verified on the machine; the control verified on the laptop, with its changed copies refused | measured |
| The control on this machine against machine 3 | 457.089 s against 423.634 s: machine 3's time over this machine's 0.927 | measured, one proof each; ratio derived |
| Where the time went | the GPU permit for the core shards 218.8 s against 267.3 s (1.222), for the normalize proofs 190.5 s against 124.7 s (0.655); the container held back by its quota of 34.56 CPUs in 627 of 4,717 periods, machine 3's of 40.96 in 24 of 4,318 | measured; ratios derived |
| What if every part gained what the core shards gained, and none more | the control 347 s, the full request 2,019 s | projected |
| GPU-hours | 0.347 billed | measured |

One machine of each card: machines with one card differed by up to 1.33 times on the control, and these two differ in
CPUs, quota, driver and kernel as well. The run places this machine, not the card.

The benchmark's fidelity check, 9 Dec 2026, on the development machine and at no cost: item 4 of `plan/ROADMAP.md`,
not a milestone. The integer GPT-2 124M's greedy replies to the inference-proofs benchmark's 15 prompts of its GPT-2
rung, made on the laptop, scored as the benchmark's RFC-0018 scores a row (FI-3 to FI-6, and the petal's FM-1 to
FM-7), against the benchmark's own reference replies and controls at its commit `bf33f043`. Definition:
[`research/evidence/benchmark-fidelity-gate.md`](research/evidence/benchmark-fidelity-gate.md); record:
[`research/runs/fidelity-gate.md`](research/runs/fidelity-gate.md); figures: `python3 -I model/fidelity_gate.py`.

| Question | Result | Grade |
|---|---|---|
| Does the integer GPT-2 124M pass the benchmark's fidelity check? | Yes: FIDELITY held. A mean matched prefix of 238.7 of 512 tokens, above the bar (the copy with every fourth block dropped, 34.4) with p = 1/4096 | the counts measured; the rest derived |
| The benchmark's Fidelity petal for these replies | "Mostly met": shown above `T_upper` (37.1, p = 1/2048), not above `T_green` (275.0, p = 0.71) | derived |
| Are they the replies the benchmark's sessions proved on its H200 on 4 Dec 2026? | Yes, token for token, 15 of 15; every figure the benchmark published for that row is the one derived here | measured; the benchmark's figures asserted |
| The time of the 15 replies on the laptop | 51.97 s; 0 GPU-hours | measured, one run |
| Gemma 3 270M | Not measured: the benchmark has no rung for it, so no prompts, reference or bar | - |

**Milestone M14, the prover gas of verifying a tensor-style proof in SP1's guest** (stage 4, roadmap item 11,
decision D-024), 7 Dec 2026, on the development machine and at no cost; nothing was proved and no tensor prover exists.
The pieces of a verifier of a proof made beside the zkVM (build B of D-024) were measured in SP1 6.10.0's executor,
each as two runs with and without it, in a guest of its own (`spike/m14/`); a script adds them up for a full request
of each model, for two opening costs whose parameters are SP1's own (asserted, from its source). Commands and output:
[`research/runs/M14-exit-test.md`](research/runs/M14-exit-test.md); derived figures:
`python3 -I model/m14_verifier.py`.

| Unit costs in SP1's executor | Prover gas | Grade |
|---|---|---|
| A Merkle path of Poseidon2, depth 20 and 24; a level | 2,244.9 and 2,634.8 PGU; 97.48 PGU, one call of the precompile | measured runs; difference derived |
| A Merkle path of SHA-256, depth 20 and 24; a level | 45,485.6 and 54,493.3 PGU; 2,251.92 PGU, two compressions | the same |
| A sumcheck round with a transcript of Poseidon2, degree 2 and 3: 2^61 - 1; KoalaBear^4; Goldilocks^2 | 276.3 and 368.4; 767.6 and 1,160.9; 624.1 and 944.0 PGU | the same |
| The same with a transcript of SHA-256 | 2,543.4 and 2,657.4; 2,878.1 and 3,274.6; 2,727.7 and 3,039.5 PGU | the same |
| An inner product against challenges, its table included, 2^20 elements: the three fields | 58.708, 194.369 and 158.541 PGU an element | the same |
| A proof read, 16 MB: read; each word touched; hashed with Poseidon2 as words; with SHA-256 | 0.000; 1.628; 2.317; 12.685 PGU a byte; and 1.387 a byte that SP1's report leaves out (M0) | the same; the last derived |

| Verifying the full request in the guest, 512 + 512 tokens | GPT-2 124M | Gemma 3 270M | Grade |
|---|---|---|---|
| Few queries (WHIR, SP1's `big_beautiful_whir_config`) | 8.70 x 10^6 PGU, 0.041 % of the full request of M12 | 1.46 x 10^7 PGU, 0.038 % | derived |
| Many queries (BaseFold, SP1's core parameters) | 1.83 x 10^7 PGU, 0.085 % | 2.28 x 10^7 PGU, 0.060 % | derived |
| At the rate of M12's full request on its third machine | 1.00 s and 2.10 s | 1.66 s and 2.59 s | projected, if proving time follows prover gas |
| D-024's band | under 3 x 10^8 PGU with both | under 3 x 10^8 PGU with both | derived |

- **Assumptions.** Every evaluation claim on a commitment is reduced to one opening, so a request has two, one of the
  weights and one of its tensors; the counts of claims, lookups and rounds are of a proof this project has not built
  (the record lists them). No security level is claimed for either parameter set.
- **What decides it.** With one opening per evaluation claim the same verifier costs 4.92 x 10^9 and 9.80 x 10^9 PGU
  for GPT-2 124M, over 10^9. And the recorded programs check the model commitment of D-009 by hashing the weights
  file with SHA-256 in the guest: kept as it is, 1.80 x 10^9 PGU a request for GPT-2 124M and 3.84 x 10^9 for
  Gemma 3 270M (projected), over 10^9 by itself. Build B stays in the lower band only with a commitment fixed once
  per model. D-025 decided that direction and the note's section 5 writes it out; the identifier and the script
  are open (`docs/05-open-questions.md`, Q29).
- **What does not move it:** trees and transcript of SHA-256 (at most 1.84 x 10^8 PGU), the other two fields, a
  request's tensors 1 or 16 times its hints, the tables evaluated in the guest.
- The seconds are of the verifier's gas alone; SP1's compressed proof of the smallest program took 1.606 s on the
  same machine (Q28). No tensor proof was made or verified. No security claim.

**Milestone M15, build B's first slice** (stage 4, roadmap item 12, decision D-025), 7 Dec 2026, on the development
machine and at no cost: 0 GPU-hours, nothing proved with SP1. Product 5 of block 0 of GPT-2 124M with its rounding,
clamp and GELU ([`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md), section 8), on 16 and 1,024 positions of
this repository's prompt `long1024`, proved by this project's CPU prover (`crates/tensor`) and verified natively and
in SP1 6.10.0's executor by a guest program of its own (`crates/tensor-guest`). Neither recorded program changed.
Commands and output: [`research/runs/M15-exit-test.md`](research/runs/M15-exit-test.md); derived figures:
`python3 -I model/m15_slice.py` and `python3 -I model/stage4_b.py`. The exit test passed.

| The slice, on an Apple M4 Pro laptop | 16 positions | 1,024 positions | Grade |
|---|---|---|---|
| Cells of the request, as built; lookups | 1,016,053; 950,292 | 55,735,333; 60,818,436 | measured |
| The proof | 3,466,520 bytes | 4,100,680 bytes | measured |
| The CPU prover, a request (the witness and the proof), 14 threads | 2.56 s | 21.78 s | measured |
| `R` committed, once a model | 3.69 s | 3.67 s | measured |
| Peak resident memory; peak footprint, which counts compressed pages | 2.61 GB; 1.73 GB | 5.89 GB; 9.54 GB | measured |
| The guest's prover gas, with the proof's input rows that SP1's report leaves out | 2.73 x 10^7 PGU | 3.19 x 10^7 PGU | measured; the rows left out derived |
| Against M14's unit costs for the same counts, 2.01 x 10^7 and 2.35 x 10^7 | 1.36 times | 1.36 times | derived |
| Tamper cases, 14 rows: refused natively and in the guest, each for its reason | 21 of 21 | | measured |

| Units of the guest | Measured | M14's unit, or the note's price from M14's units | Grade |
|---|---|---|---|
| A sumcheck round of degree 2; 3; 5; 6 | 776.7; 1,112.7; 2,163.9; 2,576.6 PGU | 624.1; 944.0; 1,583.8; 1,903.7 | measured runs; difference derived |
| A Merkle path of Poseidon2, depth 20; 24 | 2,908.7; 3,417.3 PGU | 2,244.9; 2,634.8 | the same |
| A multiply-add, an element of the extension by one of the base field | 81.4 PGU, 2.37 times | 34.3 | the same |
| A fold of a pair of the extension | 242.6 PGU, 3.54 times | 68.6, the note's first price: M14 measured no fold | the same |
| The leaf of a row of 1; 4; 256 elements | 1,347.1; 1,461.9; 42,687.9 PGU | 249.8; 554.2; 26,127.5 | the same |

- **One stop rule was met in M15:** a unit of the guest over twice M14's, the multiply-add, at 2.37 times. Why: this
  verifier reduced each product where M14's inner product reduces once at its end. The fold is 3.54 times the two
  multiply-adds the note had priced it at, where it takes about six reduced products; M14 measured no fold, so the
  rule is not read on it. The leaves of short rows cost a whole block of SHA-256. The guest was not changed in
  M15; two cheaper forms were made after it (Q34, below), and after them no unit M14 measured is over twice M14's.
- **After Q34, the same day** ([`research/runs/M15-q34-rerun.md`](research/runs/M15-q34-rerun.md)): the slice's
  verifier sums a row's combination once and hashes a row with one update of SHA-256, and the exit test, run again,
  passed with the same proofs, `R` and tamper cases. The multiply-add measured 55.2 PGU, 1.61 times M14's, and the
  leaf of a row of 256 elements 28,980.5 PGU (measured). The slice's guest measured 1.001 and 1.000 times what it
  did, since its rows hold one or four elements. A full request's rows hold hundreds, and the figures below are
  derived with these units.
- **After a review, 8 Dec 2026** ([`research/runs/M15-review-rerun.md`](research/runs/M15-review-rerun.md)): the
  prover's parallel sums are joined with no zero to start from, so its count of additions in the extension no
  longer depends on its threads; it fell by at most 1.6 x 10^-4 of itself, and every other count, the guest's gas
  and the proofs are as they were (measured; the exit test run a third time). Two tests were added: every check
  of the slice's verifier made to fire on synthetic data, and the 21 tamper cases natively and in the guest.
- **After Q35, 8 Dec 2026** ([`research/runs/M15-q35-rerun.md`](research/runs/M15-q35-rerun.md)): the slice's lookup
  argument is one tree of fractions over every lookup and every row of the four tables, where it was 25, the tables
  told apart by a tag on the denominators, and the batching computes the factors over the high variables of its
  point once for all its claims. The exit test, run again, passed: the 21 tamper cases were refused, the nine that
  change a lookup or a count now at the tree's root, with one message for every table. The guest's lookup stage
  measured 443,351 and 604,668 PGU at 16 and 1,024 positions, 0.53 times what it did after Q34, and 1.18 times what
  the line of the 25 instances predicted for one tree; its batching measured 0.82 times; the whole guest 0.983 and
  0.981 times (measured; ratios derived). The prover's lookup argument makes 1.30 times the multiplications in the
  extension at 1,024 positions: it computes the tree's padding, and its table of the equality polynomial spans each
  layer.
- **The full request's verifier gas, derived again** from the slice's units and stages, depends on how the lookup
  arguments are run (projected; the note's section 4). With one instance an argument, the form the slice's verifier
  runs since Q35, priced with the tree's measured line, 6,646 PGU a layer, the gas is 1.05 x 10^8 PGU for GPT-2 124M
  and 1.40 x 10^8 for Gemma 3 270M, under 3 x 10^8 (D-024); a full request's segments at the leaves of its trees are
  priced by an assumption. In the two forms the slice's code gave before Q35, every side padded and with boxes, it is
  0.57 and 1.20 of D-024's line for GPT-2 124M, 1.01 and 1.51 for Gemma 3 270M. M15's record gave 1.34 x 10^8 and
  1.83 x 10^8 PGU, and the record after Q34 1.20 x 10^8 and 1.64 x 10^8, with a lookup argument priced by its
  rounds: those figures are replaced. Before Q35 the same day, with one instance an argument priced by the line of
  the 25 instances, they were 1.06 x 10^8 and 1.40 x 10^8 PGU, and the multiples 7,987, 7,118 and 14,102 times: those
  figures are replaced. The maintainer decided on 8 Dec 2026 that D-024's line does not stop roadmap items 14 and
  15; the gas is recorded with its form.
- **The prover's own counts replace the assumed work a cell** in the estimate of the note's section 7. For example,
  a zero-check takes 33.26 multiplications in the extension a cell, where 16 were assumed. Run again (projected;
  the cards' rates asserted; the prover's counts of the run after Q35), build B meets 10,000 times serving if its
  prover reaches 1.98 % of the L40S's peak rates for GPT-2 124M, 2.13 % for Gemma 3 270M, and 2.73 % of the H200's.
  At the serving run's share of the L40S's peak rates, which is an assumption and not a bound, the multiples of
  serving are 8,246, 7,359 and 11,118 times with one instance a lookup argument; 13,934, 9,386 and 18,641 times with
  every side padded; and 9,351, 8,273 and 13,235 times with boxes: all under 20,000 on both cards (GPT-2 124M and Gemma
  3 270M on the L40S, GPT-2 124M on the H200; one request proved alone, on 512 + 512 tokens).
- The CPU prover's times are a first data point and predict no GPU. No SP1 proof of the guest was made. The slice's
  `id` and `R` are a test program's. Gemma 3 270M is Google's model, under the Gemma Terms of Use
  (https://ai.google.dev/gemma/terms), which bind whoever runs `scripts/m10-setup.sh`; this milestone used none of
  its weights. No security claim: a refused tamper case shows that this change was refused, and nothing about
  changes that were not tried.

**Milestone M16, build B's passes timed on two cards** (stage 4, roadmap item 13, decision D-025), 7 Dec 2026 (UTC), on
one rented NVIDIA L40S and one rented NVIDIA H200, each machine with one card and the run bound to 15 CPUs: 0.576
GPU-hours, with a third machine whose host went offline before its run (derived; the cap was 2). The bench of
`crates/tensor-gpu` passed its 29 checks on each card before its times were taken, and SP1's smallest compressed proof
was made and verified on each machine. Commands and output: [`research/runs/M16-cards.md`](research/runs/M16-cards.md);
derived and projected figures: `python3 -I model/m16_cards.py`. The exit test passed.

| | One L40S | One H200 | Grade |
|---|---|---|---|
| `bench check`: each kernel against the host's code, the 8-bit product against integer sums | 29 of 29 passed | 29 of 29 passed | measured |
| The 8-bit product at GPT-2 124M's layer shapes on 1,024 positions, the lowest rate, exact | 98.30 x 10^12 multiply-accumulates a second | 103.00 x 10^12 | measured |
| SP1's smallest compressed proof | 1.788 s; 1.113 times M12's third machine (the control) | 2.669 s (Q28); no control | measured; the ratio derived |
| GPT-2 124M's full request, lookup arguments of one instance each: the tensor proof; in all, with SP1's part | 15.57 s; 29.48 s | 13.33 s; 28.12 s | projected |
| Its multiple of serving: one instance each; every side padded; with boxes | 1,114; 1,811; 2,219 times | 2,037; 3,258; 4,154 times | projected |
| Gemma 3 270M's, in the same three forms | 1,046; 1,659; 1,960 times | not projected: no serving time of it | projected |

- **What the projection takes.** Each unit time measured on the card, times the full request's count of that unit
  (derived by `model/stage4_b.py`). The work the bench does not time, the witness's other operations and the lookups'
  bytes, is taken at the serving run's share of the card's peak rates, which is an assumption and not a bound: 5.750
  s of the L40S's 15.57 s and 6.394 s of the H200's 13.33 s for GPT-2 124M. A multiple is of one request proved
  alone, on 512 + 512 tokens: the L40S's over the serving time of M12's third machine (measured), the H200's over the
  benchmark's (asserted).
- **SP1's own part is about half of each total**, most of it the verifier's gas at M12's rate (projected, with one
  instance a lookup argument). In the two forms the slice's code gave before Q35 it is 21.30 and 43.14 s on the L40S,
  beside a tensor proof of 15.57 s, so the verifier's gas weighs on the multiple as much as the passes. The table gives
  `model/m16_cards.py`'s figures since Q35; M16's record gives 1,117 and 2,760 times for GPT-2 124M, from the gas
  derived before it.
- **B's stop rule (D-025), over 20,000 times serving on every card timed, is not met.** No full request of build B was
  proved: the times are of a bench on synthetic input, one run on each card, and predict no other card. The two cards
  were on two machines, and nothing here sets one beside the other. No security claim.

**Milestone M17, one block of GPT-2 124M with build B** (stage 4, roadmap item 14, decision D-025), 8 Dec 2026, on the
laptop: block 0 of GPT-2 124M, with every operation of `SPEC-0003` that a block has, on the first 16 and the first 128
tokens of this repository's request, proved by this project's CPU prover (`crates/tensor/full-prove`) and verified
natively and in SP1's executor by a guest of its own (`crates/tensor-full-guest`); neither recorded program changed,
nor the slice's guest. 0 GPU-hours. Commands and output:
[`research/runs/M17-block.md`](research/runs/M17-block.md); derived figures: `python3 -I model/m17_block.py`. The exit
test passed: at both sizes the block's outputs are the integer model's, the proof is accepted natively and in the
guest, and the machine swapped out no page; the 28 tamper cases were refused, each for its reason.

| | 16 positions | 128 positions | Grade |
|---|---|---|---|
| The proof on the laptop's CPU, 14 threads; `R` of the block committed once, apart | 6.52 s; 7.51 s | 18.00 s; 7.52 s | measured |
| The prover's peak memory, resident; footprint | 5.79 GB; 4.51 GB | 8.38 GB; 8.17 GB | measured |
| The proof | 3,944,784 bytes | 4,275,712 bytes | measured |
| The guest's prover gas, as SP1 reports it | 27,648,108 PGU | 29,682,925 PGU | measured |
| The same with the input rows SP1's report leaves out | 3.31 x 10^7 PGU | 3.56 x 10^7 PGU | derived |
| The zero-checks in the guest, one a domain (Q36) | 1,198,321 PGU | 1,331,027 PGU | measured |
| Their price in section 4 of `docs/07-stage4-build-b.md`; measured over it | 337,749 PGU; 3.55 | 422,831 PGU; 3.15 | derived |

- **The zero-checks (Q36).** Their rounds cost what section 4 prices (1.03 times, at both sizes; a round of degree 4
  projected). The rest, 71 % and 67 % of the measured gas, is the work at each zero-check's end: reading the domain's
  values at the point and evaluating its relations and lookups there, which section 4's price leaves out. It is about
  the same at both sizes, so the ratio falls as the positions grow. A full request's is measured by M19; the note's
  figures are not changed by it ([`research/log.md`](research/log.md), 8 Dec 2026).
- **The largest size on the laptop is 128 positions.** At 256, run once outside the exit test, the proof was
  accepted, but the prover's footprint peaked at 11.48 GB and the machine swapped out 1.22 GB: this prover holds the
  whole proof at once, and the laptop's other programs left it less than section 12 of the note takes for it. The
  full request's prover (M19) holds only what each phase needs.
- **The tamper cases** change the proof, the claim's `R`, and the witness of the attention weights, the causal mask,
  the residual, a product's output, LayerNorm, Quantise's shift, `GELU` and its lookup, a range, an exception and a
  table's count; a refused case shows that this change was refused, and nothing about changes that were not tried.
  The CPU prover's times predict no GPU. No security claim.

**Milestone M18, a whole request of GPT-2 124M with build B** (stage 4, roadmap item 14, decision D-025), 8 Dec 2026, on
the laptop: GPT-2 124M's request `tests/requests/gpt2-16x16.txt`, a prompt of 16 tokens and the integer model's reply of
16, with every operation of `SPEC-0003` from the embedding to the arg-max, proved by this project's CPU prover
(`crates/tensor/model-prove`) and verified natively and in SP1's executor by a guest of its own
(`crates/tensor-model-guest`), whose public values begin with build B's claim (`SPEC-0001`, section 10). The sides that
are not powers of two are cut into boxes (Q32), and `R` commits the whole weights file (Q29). Neither recorded program
changed, nor the slice's or the block's guest, nor `crates/claim`. 0 GPU-hours. Commands and output:
[`research/runs/M18-model.md`](research/runs/M18-model.md); derived figures: `python3 -I model/m18_model.py`. The exit
test passed: at both pieces the witness's residual stream and logits are the integer model's at every position, the
reply is the request file's, the proof is accepted natively and in the guest for the `R` computed from the weights
file, and the machine swapped out no page; the 45 tamper cases were refused, each for its reason.

| | Lookup arguments of at most 2^24 | Of at most 2^26 | Grade |
|---|---|---|---|
| Lookup arguments, each one tree (Q35's form) | 5 | 2 | derived |
| The request on the laptop's CPU, 14 threads: the witness and the proof; `R` committed once, apart | 47.45 s; 15.61 s | 48.20 s; 15.43 s | measured |
| The control, M15's slice at 1,024 positions proved just before: 21.055 s; the request over it | 2.25 | 2.29 | derived |
| The prover's peak memory, resident; footprint | 7.96 GB; 6.20 GB | 8.21 GB; 8.05 GB | measured |
| The proof | 4,921,728 bytes | 4,867,296 bytes | measured |
| The guest's prover gas, as SP1 reports it | 172,878,284 PGU | 171,680,689 PGU | measured |
| The same with the input rows SP1's report leaves out | 1.80 x 10^8 PGU | 1.78 x 10^8 PGU | derived |
| Of it, the stage "claim": reading the claim and building GPT-2's statement | 48,318,533 PGU, 27 % | 48,318,533 PGU, 27 % | measured; derived |

- **The guest's gas is of this request of 16 + 16 tokens**, in the form of one tree a lookup argument, at these pieces;
  a full request's is measured by M19. A quarter of it is building GPT-2's statement in the guest, 198 domains and 102
  products, which takes 2.1 to 2.5 ms natively.
- **What M19 must change.** A lookup's leaves in its argument's tree cover every index of its domain's padded side,
  inside its boxes or not. At 512 + 512 tokens that makes 5,291,232,453 leaves, where section 3 of
  [`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md) counts 3,262,477,312 lookups, and the logits' domain alone
  has 335,544,320, over the 2^28 an argument takes (derived, `tensor model-sizes`). So M19 lays a lookup's leaves box
  by box or cuts a domain across arguments, and derives the plan's arguments and gas again from the statement it
  proves (the note, section 12).
- **The tamper cases** change the proof's words at each stage, the claim's fields, and the witness of the embedding,
  a token's multiplier, the attention weights, the causal mask, the residual, a product's output, LayerNorm,
  Quantise's shift, `GELU` and its lookup, a range, the last block, a logit and the reply, and `GELU`'s values, an
  exception and a table's count; a refused case shows that this change was refused, and nothing about changes that
  were not tried. The CPU prover's times predict no GPU. No security claim.

**Milestone M19, GPT-2 124M's full request with build B** (stage 4, roadmap item 14, decision D-025), 8 Dec 2026, on
the laptop: GPT-2 124M's full request `tests/requests/gpt2-512x512.txt`, a prompt of 512 tokens and the integer model's
reply of 512, with every operation of `SPEC-0003` from the embedding to the arg-max, proved by this project's CPU prover
(`crates/tensor/model-prove`) and verified natively and in SP1's executor by the guest of M18 as M19 changed it
(`crates/tensor-model-guest`), whose public values begin with build B's claim. A domain whose lookups are more than a
piece holds is cut across lookup arguments (Q32), and the prover holds the request's cells and the products' outputs in
files mapped into memory. Neither recorded program changed, nor the slice's or the block's guest, nor `crates/claim`.
0 GPU-hours. Commands and output: [`research/runs/M19-full.md`](research/runs/M19-full.md); derived figures:
`python3 -I model/m19_full.py`. The exit test passed: the witness's residual stream and logits are the integer
model's at every position, the reply is the request file's, the proof is accepted natively and in the guest for the
`R` computed from the weights file, and the machine swapped out no page, on the laptop restarted with its other
programs closed; M18's request, proved again at a piece of 2^22 where the logits' lookups are cut across arguments, is
accepted too, and the 47 tamper cases there were refused, each for its reason.

| | The full request, 512 + 512 tokens, a piece of 2^25 | Grade |
|---|---|---|
| Lookup arguments, each one tree (Q35's form); sumchecks of cut domains | 180; 105 | derived |
| The request on the laptop's CPU, 14 threads: the witness and the proof; `R` committed once, apart | 459.5 s and 1,639.9 s, 2,099.4 s in all; 15.66 s | measured |
| The control, M15's slice at 1,024 positions proved just before: 19.952 s; the request over it | 105.2 | derived |
| The prover's peak memory: footprint; resident, with the mapped files' pages | 7.17 GB; 11.74 GB | measured |
| The mapped files on disk while it runs | 31.4 GB | derived |
| The machine's swap-outs over the run | none | measured |
| The proof | 9,638,768 bytes | measured |
| The guest's prover gas, as SP1 reports it | 337,498,032 PGU | measured |
| The same with the input rows SP1's report leaves out | 3.51 x 10^8 PGU, 1.17 of D-024's line in this form and at this piece | derived |
| Of it, the stage "claim": reading the claim and building GPT-2's statement | 61,244,369 PGU, 17 % | measured; derived |

- **The guest's gas is of the full request in the form of one tree a lookup argument, at a piece of 2^25**, the
  smallest that holds a lookup of the logits whole; it is 1.99 times the plan's projection at that piece (derived).
  The cards prove at 2^28, with 27 arguments. As the maintainer decided on 8 Dec 2026, D-024's line does not stop
  items 14 and 15: the gas is recorded with its form and its piece.
- **The phases.** The request took 1.57 times the plan's projection at this piece (derived): the commitment, the
  lookup arguments and the opening of `R` less than projected, the zero-checks, the batching and the products 5.61
  to 24.40 times, and the witness 20.65 times. Here the phases read the request's values from the mapped files, more
  than the laptop's memory; how much of their time is the disk's was not measured.
- **The leaves stay padded.** A lookup's leaves cover its domain's padded side: 5,291,232,453 leaves where section 3
  of [`docs/07-stage4-build-b.md`](docs/07-stage4-build-b.md) counts 3,262,477,312 lookups, 1.62 times (derived). The
  lookup phases took 16 % of the proof; if their time were in proportion to the leaves, which is an assumption, leaves
  laid box by box would take 6 % of the proof less (derived). Laying them so is left open.
- **The tamper cases** are M18's 45 and two on a cut domain's further sumcheck, on M18's request at a piece of 2^22; a
  refused case shows that this change was refused, and nothing about changes that were not tried. The CPU prover's
  times predict no GPU. No security claim.

**Milestone M20, GPT-2 124M's full request with build B on one L40S** (stage 4, roadmap item 14, decision D-025), 8 Dec
2026 (UTC), on one rented NVIDIA L40S, the run bound to 15 CPUs: GPT-2 124M's full request
`tests/requests/gpt2-512x512.txt` proved with build B at a piece of 2^28, the prover's passes on the card
(`crates/tensor-card`) and the witness and the rest on the CPUs; then SP1's compressed proof of the whole request's
verifier, M19's guest program unchanged, made on the same card and verified on the laptop with SP1 6.10.0's verifier.
Neither recorded program changed, nor any guest program, nor `crates/claim`. 0.972 GPU-hours on four machines, three of
which never ran (derived; the cap is 10 for items 14 and 15 together). Commands and output:
[`research/runs/M20-card.md`](research/runs/M20-card.md); derived figures: `python3 -I model/m20_card.py`. The exit
test passed on the card: before any time was taken the card's check gave the CPU prover's proof word for word; the
reply is the request file's and the witness's outputs are `crates/model`'s; the guest's public values begin with build
B's claim; the tensor proof was accepted natively and by the guest in SP1's executor, and SP1's compressed proof made on
the card was VERIFIED on the laptop. The tamper cases are M19's, of the same verifier and guest program; none was tried
on this card's proof.

| | One L40S: the full request, 512 + 512 tokens, a piece of 2^28 | Grade |
|---|---|---|
| Lookup arguments, each one tree (Q35's form); sumchecks of cut domains | 27; 1 | derived |
| The request: the witness, on the CPUs; the proof, the card's passes with the host's work inside them | 130.007 s and 265.368 s, 395.376 s in all | measured |
| Of it, work on the CPUs: the witness and the host's work inside the card's passes | 66.1 % | derived |
| SP1's compressed proof of the guest's run, on the card | 43.179 s | measured |
| The control: SP1's smallest compressed proof here, and on M12's third machine | 1.604 s and 1.606 s, 0.999 times | measured; derived |
| The request with SP1's part; over the serving time of M12's third machine, 0.026460 GPU-seconds | 438.555 s; 16,575 times | derived |
| The proof; SP1's compressed proof | 6,295,904 bytes; 1,276,835 bytes | measured |
| The card's peak memory | 32,883 MB of 47,676 MB | measured |
| The guest's prover gas: as SP1 reports it; with the input rows it leaves out | 238,388,162 PGU; 247,129,191 PGU, 0.82 of D-024's line in this form and at this piece | measured; derived |

- **The multiple is of one request proved alone, on 512 + 512 tokens**, over the serving time measured on another
  machine with an L40S, M12's third, with the control beside it. It is over the goal of 10,000 times and under B's
  line of 20,000 times: B's stop rule (D-025), which reads the line on every card timed, is not met.
- **Two thirds of the time on the CPUs.** The witness, and inside the card's passes the laying out of the inputs each
  lookup argument's leaves read, ran on the CPUs; how much of it a card would take was not measured. The card's own
  time was not taken apart from what waits for it.
- **Beside M16's projection** for an L40S in the same form, 1,114 times serving (projected): the request here took 25.4
  times its tensor proof, and the multiple is 14.9 times it, on a machine whose control took 0.897 times M16's L40S's
  (derived). M16 timed the card's passes alone, on synthetic input, and put the witness and the work it did not time on
  the card at the serving run's share of the card's peak rates; here that work ran on the CPUs, so this run does not
  test that assumption.
- **The verifier's gas at the cards' piece** is 2.35 times the plan's projection there (derived), with 27 lookup
  arguments where the plan counted 14 (M19 found why). As the maintainer decided on 8 Dec 2026, D-024's line does not
  stop items 14 and 15. One run; the card's times predict no other card. No security claim.

**Milestone M21, GPT-2 124M's full request with build B on one H200** (stage 4, roadmap item 15, decision D-025), 8 Dec
2026 (UTC), on one rented NVIDIA H200, the run bound to 15 CPUs, with M20's code and bundle: the same request at a piece
of 2^28, the prover's passes on the card and the witness and the rest on the CPUs; then SP1's compressed proof of the
whole request's verifier made on the same card and verified on the laptop with SP1 6.10.0's verifier. It ran before
M20's L40S, which could not be had first. 0.786 GPU-hours on three machines, 1.758 with M20's four (derived; the cap is
10 for items 14 and 15 together). Commands and output: [`research/runs/M21-card.md`](research/runs/M21-card.md);
derived figures: `python3 -I model/m20_card.py`. The exit test passed on the card, as on the L40S; the tensor proof
is the L40S's file, byte for byte.

| | One H200: the full request, 512 + 512 tokens, a piece of 2^28 | Grade |
|---|---|---|
| The request: the witness, on the CPUs; the proof, the card's passes with the host's work inside them | 149.642 s and 294.785 s, 444.427 s in all | measured |
| Of it, work on the CPUs: the witness and the host's work inside the card's passes | 68.1 % | derived |
| SP1's compressed proof of the guest's run, on the card | 41.334 s | measured |
| The control: SP1's smallest compressed proof here, and on M16's H200 | 1.653 s and 2.669 s, 0.619 times | measured; derived |
| The request with SP1's part; over the benchmark's serving time of a reply on an H200, 0.013806 GPU-seconds | 485.761 s; 35,186 times | derived; the serving time asserted |
| The card's peak memory | 32,883 MB of 150,121 MB | measured |
| The guest's prover gas with the input rows (one tree a lookup argument, at 2^28) | 247,129,191 PGU, M20's, since the proof is the same | derived |

- **The multiple is of one request proved alone, on 512 + 512 tokens**, over the benchmark's serving time on an H200,
  which is asserted and has no control here: no serving run of this project was made on an H200. It is over the goal
  and over B's line on this card. B's stop rule (D-025) reads the line on every card timed, and the L40S of M20 is
  under it: the rule is not met.
- **Two thirds of the time on the CPUs**, as on the L40S: the witness and the laying out of the lookups' inputs. Most
  of the request's time is the CPUs', so the card sets only part of it. One run; no security claim.

**Milestone M22, where the card's time goes** (stage 4, roadmap item 16, decision D-025), 8 Dec 2026 (UTC), on one
rented NVIDIA L40S, the runs bound to 15 CPUs: GPT-2 124M's full request proved with build B at a piece of 2^28 four
times on one machine, in M20's way and with the lookups' inputs read on the card, each with and without a timer on
every function of the card's table. The four proofs are one file, byte for byte, and it is M20's. 0.875 GPU-hours on
two machines, the first stopped at the card's check (derived; the cap is 4 for items 16 to 19 together). Commands and
output: [`research/runs/M22-card.md`](research/runs/M22-card.md); derived figures: `python3 -I model/m22_card.py`.

| One L40S, the full request, each phase | M20's way: seconds | Of them the card's work | Moving | The host's work | The card's way: seconds | Grade |
|---|---|---|---|---|---|---|
| The witness | 129.192 | 0.000 | 0.000 | 129.192 | 30.778 | measured; the split derived |
| Commitment of the request | 30.480 | 1.585 | 1.792 | 27.103 | 13.701 | measured; the split derived |
| The trees' leaves | 92.506 | 0.545 | 1.960 | 90.001 | 0.786 | measured; the split derived |
| Lookup arguments | 5.952 | 5.695 | 0.198 | 0.059 | 6.147 | measured; the split derived |
| Zero-checks | 116.275 | 3.800 | 2.609 | 109.866 | 5.088 | measured; the split derived |
| Products | 4.575 | 0.000 | 0.000 | 4.575 | 4.598 | measured |
| Batching | 3.934 | 3.258 | 0.082 | 0.594 | 3.978 | measured; the split derived |
| The two openings | 14.336 | 1.637 | 0.502 | 12.197 | 14.309 | measured; the split derived |
| The witness and the proof | 397.317 | 16.520, 4.2 % | 7.143, 1.8 % | 373.587, 94.0 % | 79.454 | measured; the split derived |

- **The card worked for 4.2 % of M20's way.** The zero-checks' time was the CPUs laying each domain's inputs out
  from the committed cells (99.952 s) and computing the boxes' values (7.211 s); the trees' leaves and the uses of
  the tables' rows were two more passes of the CPUs over the same inputs.
- **Read on the card, the same request took 79.454 s** in the profiled run, of which 57.250 s are still the CPUs'
  (derived): the witness's cells, the Merkle trees, the products' sumchecks. Both columns are profiled runs, each
  function waited to its end; the request's times without the profile are M23's.
- **The first machine stopped at the card's check**, before any time was taken: the card's table now takes one
  caller at a time, and the check's tests take turns on a card. The cause was not isolated on a card. One run of each
  way; no security claim.

**Milestone M23, the CPUs' work moved onto the card** (stage 4, roadmap item 17, decision D-025), 8 Dec 2026 (UTC),
on one rented NVIDIA L40S, the run bound to 15 CPUs: M20's exit test again, with the lookups' inputs read on the card
from the cells it holds, the uses of the tables' rows counted there, and the commitment's columns made there; then
the same request in M20's way on the same machine. The proof is the CPU prover's word for word, and M20's file byte
for byte. The run is M22's (its GPU-hours are counted there). Commands and output:
[`research/runs/M23-card.md`](research/runs/M23-card.md) and [`research/runs/M22-card.md`](research/runs/M22-card.md);
derived figures: `python3 -I model/m23_card.py`.

| | M20, another machine with an L40S | M23 | Grade |
|---|---|---|---|
| The request: the witness and the proof | 130.007 s and 265.368 s, 395.376 s in all | 30.836 s and 46.820 s, 77.656 s in all | measured |
| The same request in M20's way on M23's machine | | 394.475 s; the card's way is 0.197 of it | measured; derived |
| SP1's compressed proof of the guest's run, on the card (M19's guest there, M24's here) | 43.179 s | 29.369 s | measured |
| The control: SP1's smallest compressed proof over that of M12's third machine | 0.999 | 1.024 | derived |
| The request with SP1's part; over the serving time of M12's third machine, 0.026460 GPU-seconds | 438.555 s; 16,575 times | 107.025 s; 4,045 times | derived |
| The card's peak memory | 32,883 MB of 47,676 MB | 33,417 MB of 47,676 MB | measured |

- **The multiple is of one request proved alone, on 512 + 512 tokens**, over the serving time measured on M12's
  third machine, another machine with an L40S; the two controls are beside it. It is within the goal of 10,000
  times; B's stop rule (D-025) is not met.
- **Four parts lost 316.819 s on the one machine** (derived): the zero-checks, the uses of the tables' rows, the
  trees' leaves and the commitment. **Still on the CPUs:** the Merkle trees (22.923 s), the witness's cells and the
  products' outputs (23.263 s), the forward pass (4.846 s), the products' sumchecks (4.615 s). One run of each way;
  no security claim.

**Milestone M24, a lighter verifier of the whole request in SP1's guest** (stage 4, roadmap item 18, decision
D-025), 8 Dec 2026 (UTC), on the laptop, with SP1's step timed on M22's rented L40S: the whole request's verifier
does less work in the guest, and neither the proof's bytes nor what is checked changes. `scripts/m19-exit-test.sh`
passed again with the new guest program. Commands and output:
[`research/runs/M24-guest.md`](research/runs/M24-guest.md); derived figures: `python3 -I model/m24_guest.py`.

| The whole request's verifier in SP1's guest, on the card's proof (one tree a lookup argument, a piece of 2^28) | M19's guest | M24's guest | Grade |
|---|---|---|---|
| The prover gas SP1's executor reports | 238,388,162 PGU | 150,963,988 PGU | measured |
| With the input rows | 247,129,191 PGU | 159,705,017 PGU, 0.646 of it | derived |
| Over D-024's line, in this form and at this piece | 0.82 | 0.53 | derived |
| SP1's compressed proof of the guest's run on one L40S (two machines; the controls 1.604 s and 1.645 s) | 43.179 s | 29.369 s, 0.680 of it | measured |
| On the laptop's proof at a piece of 2^25, with the input rows | 350,877,066 PGU | 251,418,499 PGU | derived |

- **Four changes, none to what is checked**: SP1's bump allocator; the batching keeps the last 8 points it
  expanded; the public inputs read from one table of the point; the boxes of columns of one shape made once. With
  one taken out the reported gas is 190,778,784, 170,022,514, 159,508,291 and 161,386,225 PGU (measured).
- **The 47 tamper cases** were each refused natively and in the guest for its reason, which shows that these
  changes were refused, and nothing about changes that were not tried. The whole request's guest program is a new
  one; the slice's, the block's and both recorded programs are unchanged.
- **The gas is of SP1's executor**, not a proving time; SP1's step was timed once, on another machine than M20's.
  The bump allocator never frees: the guest's memory was enough for these requests, and was not measured. No
  security claim.

**Milestone M25, serving measured on one H200, and the full request proved on the same machine** (stage 4, roadmap
item 19, decision D-025), 8 Dec 2026 (UTC), on one rented NVIDIA H200, the proof's run bound to 15 CPUs: GPT-2
124M's full request proved with the build of M22 to M24, SP1's compressed proof of the guest's run made on the card
and verified on the laptop, then GPT-2 124M served on the same card with vLLM 0.11.0, untuned, by the method of
`research/runs/serving-time.md`. 0.634 GPU-hours on one machine, 1.509 for items 16 to 19 together (derived; the cap
is 4). Commands and output: [`research/runs/M25-card.md`](research/runs/M25-card.md); derived figures:
`python3 -I model/m25_h200.py`.

| | M21, another machine with an H200 | M25 | Grade |
|---|---|---|---|
| The request: the witness and the proof | 149.642 s and 294.785 s, 444.427 s in all | 34.833 s and 48.987 s, 83.821 s in all | measured |
| SP1's compressed proof of the guest's run, on the card (M19's guest there, M24's here) | 41.334 s | 27.793 s | measured |
| The request with SP1's part | 485.761 s | 111.614 s | derived |
| The control between the two machines: SP1's smallest compressed proof | 1.653 s | 1.557 s, 0.942 times | measured; derived |
| The serving time of a reply of 512 tokens on this machine, at full load | not measured | 0.013407 GPU-seconds | derived from measured runs |
| The request over the serving time measured on the same machine | no such figure | 8,325 times | derived |
| The request over the benchmark's serving time of a reply on an H200, 0.013806 GPU-seconds | 35,186 times | 8,085 times | derived; the serving time asserted |

- **The H200's multiple, both halves measured on one machine: 8,325 times**, of one request proved alone, on
  512 + 512 tokens: within the goal of 10,000 times. Over the benchmark's serving time, which is asserted and was
  not reproduced, the same time is 8,085 times: this machine served a reply in 0.971 times the benchmark's time.
- **The serving time is of this set-up, not of the best one can do**: untuned vLLM, with the card at 32.9 %
  utilisation on average while a model was loaded. A faster serving set-up would give a larger multiple for the same
  proof.
- **The tensor proof is M20's and M21's file, byte for byte.** B's stop rule (D-025) is not met: 8,325 times on the
  H200 and 4,045 times on the L40S with this build. One proof, one serving run; no security claim.

**Milestone M26, the Merkle trees and the witness's products faster on the CPUs** (stage 4, roadmap item 20,
decision D-025), 8 and 9 Dec 2026 (UTC), on one rented NVIDIA L40S and one rented NVIDIA H200, each run bound to 15
CPUs: GPT-2 124M's full request proved with the trees made 16 states of SP1's permutation a call and the witness's
products through `crates/model`'s 32-bit rows, in a build for the machine's own CPU; then once more on the same
machine with the trees a state at a time, the proof the same bytes. 0.329 and 0.664 GPU-hours (derived; the item's
ceiling is 3). Commands and output: [`research/runs/M26-card.md`](research/runs/M26-card.md),
[`research/runs/M26-h200.md`](research/runs/M26-h200.md); derived figures: `python3 -I model/m26_card.py`, and the
same with the H200's record.

| | One L40S | One H200 | Grade |
|---|---|---|---|
| The request: the witness and the proof | 24.531 s and 28.483 s, 53.014 s in all | 27.170 s and 27.344 s, 54.515 s in all | measured |
| SP1's compressed proof of the guest's run, on the card | 28.420 s | 25.934 s | measured |
| The request with SP1's part | 81.434 s | 80.449 s | derived |
| The exit test before, on another machine with the same card (M23, M25), and the control between the two | 107.025 s; 0.969 times | 111.614 s; 1.014 times | derived; measured |
| The Merkle trees a state at a time and 16 states a call, on this machine | 15.431 s and 5.120 s | 17.184 s and 6.507 s | measured |
| The witness's cells, and the longest of their parts | 20.174 s; 6.257 s | 19.762 s; 6.225 s | measured |
| Over the serving time of M12's third machine, another machine with an L40S | 3,078 times | | derived |
| Over the serving time measured on the same machine, 0.013483 GPU-seconds a reply | | 5,967 times | derived |
| Over the benchmark's serving time of a reply on an H200, 0.013806 GPU-seconds | | 5,827 times | derived; the serving time asserted |

- **The trees took about a third of their time on each machine**, in runs of one machine with the same proof's
  bytes. The other parts are set beside M23's and M25's runs, which are of other machines: the controls stand in the
  table.
- **The cells lost little, and their parts showed why**: 13.917 s of the L40S's 20.174 s were outside the
  parts (derived), before they start and after the last ends. Milestone M27 takes that up.
- **The tensor proof is M20's and M21's file, byte for byte**, and no guest program changed. The H200's serving
  set-up is untuned and did not fill the card. B's stop rule (D-025) is not met. One proof of each kind on each
  machine; no security claim.

**Milestone M27, the witness's cells copied a run at a time** (stage 4, roadmap item 20, decision D-025), 9 Dec
2026 (UTC), on one rented NVIDIA L40S and one rented NVIDIA H200, each run bound to 15 CPUs: GPT-2 124M's full
request proved with M26's build and two changes to the witness: its memory taken from the system as zeros, and a
column's values kept while their places follow one another, then copied a run at a time. 0.307 and 0.648 GPU-hours;
1.948 for item 20 together (derived; the ceiling is 3). Commands and output:
[`research/runs/M27-card.md`](research/runs/M27-card.md), [`research/runs/M27-h200.md`](research/runs/M27-h200.md);
derived figures: `python3 -I model/m27_card.py`, and the same with the H200's record.

| | One L40S | One H200 | Grade |
|---|---|---|---|
| The request: the witness and the proof | 8.816 s and 28.605 s, 37.421 s in all | 12.718 s and 27.705 s, 40.422 s in all | measured |
| SP1's compressed proof of the guest's run, on the card | 30.107 s | 26.011 s | measured |
| The request with SP1's part | 67.528 s | 66.433 s | derived |
| M26's exit test, on another machine with the same card, and the control between the two | 81.434 s; 0.983 times | 80.449 s; 1.020 times | derived; measured |
| Where item 20 started, on another machine with the same card (M23, M25), and the control | 107.025 s; 0.953 times | 111.614 s; 1.034 times | derived; measured |
| The witness's cells, and the longest of their parts | 4.403 s; 4.059 s | 5.153 s; 4.796 s | measured |
| Over the serving time of M12's third machine, another machine with an L40S | 2,552 times | | derived |
| The serving time of a reply of 512 tokens on this machine, at full load | | 0.013791 GPU-seconds | derived from measured runs |
| Over the serving time measured on the same machine | | 4,817 times | derived |
| Over the benchmark's serving time of a reply on an H200, 0.013806 GPU-seconds | | 4,812 times | derived; the serving time asserted |

- **The L40S's multiple: 2,552 times** the serving time of M12's third machine, another machine, of one request
  proved alone, on 512 + 512 tokens. **The H200's, both halves measured on one machine: 4,817 times**; over the
  benchmark's serving time, which is asserted and was not reproduced, 4,812 times (6,501 over its serving time of 4 Dec
  2026, which it replaced on 9 Dec: the status of 12 Dec 2026). The H200's serving set-up is untuned and did not fill
  the card (33.1 % utilisation on average while a model was loaded): a faster serving set-up would give a larger
  multiple for the same proof.
- **The cells took 4.403 s and 5.153 s where M26's took 20.174 s and 19.762 s**; every other part took what it took
  in M26's runs, within four hundredths.
- **SP1's step is now the largest single part**: 44.6 % of the L40S's exit test and 39.2 % of the H200's (derived).
- **The tensor proof is M20's and M21's file, byte for byte**, and no guest program changed. B's stop rule (D-025)
  is not met. One proof on each machine, one serving run; no security claim.

**Milestone M28, one prover for many models** (stage 4, roadmap item 22), 11 Dec 2026, on the laptop, 0 GPU-hours:
build B's prover through a library of operations, one module an operation, and a model's description, one text file
a model that the host, the prover and the guest read, whose SHA-256 the transcript takes beside `R` and the guest
commits as its third public value; one guest program for every model a description names; `R` made by streaming and
saved once per model. Only GPT-2 124M is proved: the descriptions of Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B are
written, and the guest refuses them by the operations they lack. Commands and output:
[`research/runs/M28-compare.md`](research/runs/M28-compare.md) (the stop rule, and `R` at larger sizes) and
[`research/runs/M28-general.md`](research/runs/M28-general.md) (the exit test of the whole request, again); derived
figures: `python3 -I model/m28_general.py`, and `python3 -I model/m19_full.py research/runs/M28-general.md`.

| GPT-2 124M on the laptop's CPU, the two builds taking turns in one run | Before (`a7ec9be`) | After | After over before | Grade |
|---|---|---|---|---|
| A request of 16 + 16 tokens at a piece of 2^22, the median of three runs | 46.709 s | 46.505 s | 0.996 | measured; the ratio derived |
| The full request, 512 + 512 tokens at a piece of 2^25, its cells in mapped files | 2,065.066 s | 2,056.266 s | 0.996 | measured; the ratio derived |
| The guest's prover gas on the full request's proof, with the input rows (one tree a lookup argument, a piece of 2^25) | 251,418,499 PGU | 251,668,505 PGU | 1.001 | derived |
| The same on the request of 16 + 16 tokens | 123,950,269 PGU | 124,173,749 PGU | 1.002 | derived |
| `R`, made; its peak resident memory | in memory, in each request: 15.46 s; 4.82 GiB | by streaming, once: 15.79 s; 3.50 GiB | | measured |
| `R` in a request, outside its time | made again, 15.43 to 15.63 s | read from its saved file, 0.37 to 0.45 s | | measured |
| The guest program; SP1's set-up of its key on the laptop | 857,296 bytes | 937,064 bytes; 0.688 s | | measured |

| `R` by streaming, on made-up files of GPT-2's decoder (no model's weights) | 2^31 elements, 79 columns | 2^33 elements, 493 columns | Grade |
|---|---|---|---|
| Committed | 103.47 s | 631.76 s | measured |
| The command's own memory at its peak (GPT-2 124M's: 3.01 GiB) | 3.02 GiB | 3.04 GiB | measured |
| Resident memory at its peak, the mapped file's pages counted | 4.63 GiB | 11.13 GiB | measured |
| `R`'s values, which a request's prover still lays out in memory | 16 GiB | 64 GiB | derived |

- **The stop rule is met.** The control, M15's slice, the same code in both builds, moved by 1.025 times between the
  two full requests, more than the builds differ. The guest's gas grows by 0.1 % to 0.2 %, in the claim's stage: it
  reads and hashes the description.
- **Library v1** is thirteen operations; GPT-2 124M's eight are built, in seven modules, and its statement through
  them is the one before, digest for digest. By their configs, library v1 covers 82 of the 97 dense models among the
  200 most-downloaded text-generation repositories of the Hugging Face Hub (84.5 %), 57.3 % of all their downloads
  (derived; [`docs/08-model-coverage.md`](docs/08-model-coverage.md)).
- **The exit test of the whole request passed again** with the new program: every test of `crates/tensor` and
  `crates/tensor-host`, and the 50 tamper cases, three of them the description's, each refused natively and in the
  guest for its reason, which shows that these changes were refused, and nothing about changes that were not tried.
  Its full request took 2,020.1 s, 102.0 times the control (measured; the multiple derived), and its guest 251,668,505
  PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^25 (derived).
- **The verifier of `main` refuses M27's proof** as another program's; it verifies at commit `a7ec9be`, where the
  tag `v0.2.0` belongs. One run of each full request; nothing ran on a card; no security claim.

**Milestone M29, Gemma 3 270M through the library** (stage 4, roadmap item 23, part 1), 11 Dec 2026, on the laptop,
0 GPU-hours: a second template of build B's library, for the decoders whose queries and keys are rotated, with
`SPEC-0004`'s integers (`intgemma3-v1`), which the description's semantics chooses; three modules more (RMSNorm with
its gain plus one, the rotation with two bases, the gated MLP with GELU's tanh form), and in the others the forms only
GPT-2's were built in (grouped keys and values, a head's size apart from the width, no learned positions, no biases,
the scaled embedding, the sliding window, the norms after each half block); eight kinds of relation more, evaluated
by the verifier, the CPU prover and the card's passes. One guest program, recorded again, reads either model's
description. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. Commands and output: [`research/runs/M29-gemma3.md`](research/runs/M29-gemma3.md) (Gemma 3 270M, and the stop
rule) and [`research/runs/M29-general.md`](research/runs/M29-general.md) (the exit test of the whole request, again);
derived figures: `python3 -I model/m29_gemma3.py`, and `python3 -I model/m19_full.py research/runs/M29-general.md`.

| Gemma 3 270M on the laptop's CPU | This run | Grade |
|---|---|---|
| `R` by streaming, 2^29 elements in 17 columns, saved beside the weights file | 26.87 s; a peak of 3.64 GiB resident, 3.01 GiB footprint | measured |
| A request of 16 + 16 tokens at a piece of 2^22: the witness and the proof | 2.605 s and 92.970 s, 95.575 s in all; no swap-out | measured |
| Its peak memory | 10.15 GiB footprint, 6.38 GiB resident | measured |
| Its proof; verified natively | 6,173,936 bytes; 0.160 s | measured |
| The guest on that proof, exit code 0 | 197,613,735 PGU reported; 206,181,308 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^22 | measured; derived |
| The tamper cases at 2^22, natively and in the guest | 54 made, 54 refused, each for its reason | measured |
| The full request, 512 + 512 tokens at a piece of 2^27 | not run: a peak of 15.9 GiB footprint, 23.3 GiB resident with the mapped files' pages, against 12.8 GiB the laptop left free | derived; the free memory measured |

| GPT-2 124M on the laptop's CPU, the two builds taking turns in one run | Before (`72f5df1`) | After | After over before | Grade |
|---|---|---|---|---|
| A request of 16 + 16 tokens at a piece of 2^22, the median of three runs | 48.926 s | 47.585 s | 0.973 | measured; the ratio derived |
| The guest's prover gas on its proof, SP1's report | 116,884,419 PGU | 116,736,285 PGU | 0.9987 | measured; the ratio derived |
| The guest program; SP1's set-up of its key on the laptop | 937,064 bytes | 1,584,264 bytes; 1.283 s | | measured |

- **GPT-2 124M is unchanged**: the two builds made one proof file, byte for byte, six times; the stop rule, within
  5 % of the build before in time and in gas, is met.
- **The exit test of the whole request passed again** with the program recorded again: every test of
  `crates/tensor` and `crates/tensor-host`, and GPT-2's 50 tamper cases, each refused natively and in the guest for
  its reason, which shows that these changes were refused, and nothing about changes that were not tried. Its full
  request took 2,004.4 s, 106.1 times the control, with no swap-out (measured; the multiple derived), and its guest
  251,470,044 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^25 (derived). It
  passed on its third run: the record's script refused the two before, the machine having swapped while the laptop's
  other programs were open.
- **54 of Gemma's 55 tamper cases are made on 16 + 16 tokens**: the window's case needs a request longer than the
  window, 512 positions; the synthetic models make and refuse all 55 in the tests. A refused case shows that this
  change was refused, and nothing about changes that were not tried.
- **The full request was not run.** It fits the laptop's 24 GiB only with the other programs closed; the request of
  16 + 16 tokens at its piece, 2^27, measured 15.64 GiB of footprint, and the machine swapped during it.
- **Fidelity is build A's**, since build B proves the same integers: 95.85 % top-token agreement with the float model
  ([`research/runs/M10-exit-test.md`](research/runs/M10-exit-test.md)). Nothing ran on a card; no security claim.

**Milestone M30, Llama 3.2 1B through the library** (stage 4, roadmap item 23, part 2), 11 Dec 2026, on the laptop,
0 GPU-hours: `SPEC-0005`'s integers (`intllama3-v1`, a draft) with their converter and forward passes, whose fidelity
was measured first; the rotated template of M29 in a second form, Llama 3's, which the description's semantics
chooses: the queries and keys rotated with no norm before them, one pair of rotation tables, no window, no norm after
a half block, SiLU in the activation's table, an embedding tied or not; three kinds of relation given Llama 3's
constants. A request reads `R`'s values from the mapped weights file, the proof the same bytes as with `R` laid out.
One guest program, recorded again, reads every model's description. Llama 3.2 1B and Llama 3.1 8B are Meta's models,
released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; `scripts/m30-setup.sh` downloads them, and
whoever runs that script is bound by them. Commands and output:
[`research/runs/M30-llama3.md`](research/runs/M30-llama3.md) (Llama 3.2 1B, the fidelity, and the stop rule) and
[`research/runs/M30-general.md`](research/runs/M30-general.md) (the exit test of the whole request, again); derived
figures: `python3 -I model/m30_llama3.py`, and `python3 -I model/m19_full.py research/runs/M30-general.md`.

| Llama 3.2 1B on the laptop's CPU | This run | Grade |
|---|---|---|
| Top-token agreement with the float model, teacher-forced, every position of the 20 prompts | 1,025 of 1,058, 96.88 %; the lowest prompt 88.00 % | counts measured; percentages derived |
| Greedy replies of 16 tokens the float model's | 15 of 20 prompts | measured |
| `R` by streaming, 2^31 elements in 74 columns, saved beside the weights file | 92.67 s; a peak of 4.54 GiB resident, 3.01 GiB footprint | measured |
| A request of 16 + 16 tokens at a piece of 2^22, `R`'s values from the mapped file: the witness and the proof | 3.561 s and 204.675 s, 208.236 s in all; no swap-out | measured |
| Its peak memory | 6.58 GiB footprint, 9.23 GiB resident | measured |
| Its proof; verified natively | 6,535,664 bytes; 0.168 s | measured |
| The guest on that proof, exit code 0 | 157,719,700 PGU reported; 166,789,071 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^22 | measured; derived |
| The tamper cases at 2^22, natively and in the guest | 53 made, 53 refused, each for its reason | measured |
| The full request, 512 + 512 tokens | not run: a full request is for a rented card, after the short request on the laptop, as GPT-2 124M's was | not run |

| On the laptop's CPU, the two builds taking turns in one run | Before (`72f5df1`) | After | After over before | Grade |
|---|---|---|---|---|
| GPT-2 124M, a request of 16 + 16 tokens at a piece of 2^22, the median of three runs | 45.560 s | 45.702 s | 1.0031 | measured; the ratio derived |
| GPT-2 124M, the guest's prover gas on its proof, SP1's report | 116,884,419 PGU | 116,753,996 PGU | 0.9989 | measured; the ratio derived |
| The guest program; SP1's set-up of its key on the laptop | 937,064 bytes | 1,605,136 bytes; 0.774 s | | measured |

| Gemma 3 270M, 16 + 16 tokens at a piece of 2^22, this build | `R`'s values from the mapped file | `R` laid out in memory | Grade |
|---|---|---|---|
| `request_s` | 92.952 s | 91.452 s | measured |
| Peak footprint | 5.59 GiB | 9.65 GiB | measured |
| The proof | one file | the same file | measured |

- **GPT-2 124M is unchanged**: the two builds made one proof file, byte for byte, six times, M29's file; the stop
  rule, within 5 % of the build before in time and in gas, is met.
- **The exit test of the whole request passed again** with the program recorded again: every test of
  `crates/tensor` and `crates/tensor-host`, and GPT-2's 50 tamper cases, each refused natively and in the guest for
  its reason, which shows that these changes were refused, and nothing about changes that were not tried. Its full
  request took 1,983.7 s, 101.5 times the control, with no swap-out (measured; the multiple derived), and its guest
  251,483,696 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^25 (derived). It
  passed on its second run: the first stopped at a test of `crates/tensor-host` that did not compile, fixed before.
- **All 53 of Llama's tamper cases are made on 16 + 16 tokens**, with `R`'s values read from the mapped file, a change
  of a value of `R` kept over the file's values, which are read only, and taken off after. A refused case shows that
  this change was refused, and nothing about changes that were not tried.
- **The full request is for a rented card**, after this short request on the laptop, as GPT-2 124M's was; it was not
  run on the laptop's CPU.
- Nothing ran on a card; no security claim.

**Milestone M31, Llama 3.1 8B on a rented CPU machine** (stage 4, item 4b), 16 and 17 Dec 2026 (UTC), on one rented
machine's CPUs with 755 GiB of memory, no GPU used, 0 GPU-hours, which the maintainer chose so that the float model
loads whole and the full request's memory is measured; the tamper cases on the laptop. Llama 3.1 8B through the
library with the program M33 recorded, unchanged. Its weights file was made by M30's converter and its fidelity
measured first; `crates/llama3`'s greedy replies were set beside the NumPy model's; its request of 16 + 16 tokens was
proved on the CPUs, verified natively and in SP1's executor, and its 56 tamper cases refused on the
laptop; and the memory of its full request of 512 + 512 tokens was counted by the census, phase by phase, against
the benchmark's machine, with nothing proved. Llama 3.1 8B is Meta's model, released under
Meta's Llama 3.1 Community License Agreement; `scripts/m30-setup.sh` downloads it, and whoever runs that script is
bound by it. Commands and output: [`research/runs/M31-llama3-8b.md`](research/runs/M31-llama3-8b.md); derived figures:
`python3 -I model/m31_llama3_8b.py`.

| Llama 3.1 8B on a rented machine's CPUs | This run | Grade |
|---|---|---|
| Its integer weights file | 8,038,383,436 bytes, the size `SPEC-0005` gives | measured; derived |
| Top-token agreement with the float model, teacher-forced, every position of the 20 prompts | 1,037 of 1,058, 98.02 %; the lowest prompt 94.00 % (Llama 3.2 1B: 96.88 % and 88.00 %) | counts measured; percentages derived |
| Greedy replies of 16 tokens the float model's | 16 of 20 prompts; `crates/llama3`'s the NumPy model's match on every prompt | measured |
| Values changed by a clamp, over every pass | 84 of the activation's input, 3 of the residual stream | measured |
| Its request of 16 + 16 tokens at a piece of 2^22: `R` by streaming at 2^33, saved | committed in 2,289.3 s; 1,073,742,136 bytes | measured |
| Its proof on 184 threads, `R`'s values read from the mapped weights file | 4,309.1 s; 12,253,144 bytes; 22,587 MB resident at its peak, its own pages at most 14,678 MB | measured |
| Verified natively; the guest in SP1's executor | 0.488 s; exit code 0, 405,546,424 PGU with the input rows (388,544,419 reported), in the form of one tree a lookup argument, at 2^22 | measured; with the input rows derived |
| Its 56 tamper cases, natively and in the guest, on the laptop | 56 made in 22,146.8 s, all refused, each with exit code 1; the command, its honest proof first, 23,559.6 s, at a peak of 15.73 GiB resident | measured |
| The full request, 512 + 512 tokens, on one card: the census's peak, at `R`'s opening | 235,639 MB, up to 256,324 MB with what the card's pool does not hold, against an H200's 141 GB | measured; the top derived |
| Its host: by `model/m32_plan.py`'s rule; the census's own peak, the witness in mapped files | 342.8 to 413.0 GiB; 348.9 GiB, against about 180 GiB | derived; measured |
| Its disk: the witness's files | 327.8 GiB, against 500 GiB | measured |

- **The program is the one M33 recorded**: nothing under the guest's or the prover's folders changed. The guest built
  from source on this Linux machine was another file (1,609,120 bytes); the tracked file was used, as in M34, and
  `tensor model-program` printed the recorded program.
- **The full request does not fit one H200**: the card's memory is short 1.67 to 1.82 times at its peak, and the host's
  about twice; the disk has room. Most of the peak is the request's columns (168,108 MB); one block of 32 holds 3.07 %
  of the request's cells, and 67,531 MB at `R`'s opening do not depend on the number of blocks held. The census's
  method was held to M32's run on Llama 3.2 1B: the same bytes, phase for phase, and `nvidia-smi` read 8.8 % above it.
- **The request of 16 + 16 tokens on the CPUs is not the card's count**: its proof peaked at 22,587 MB resident,
  where the census counts 73,370 MB for the card's prover at the same length and piece. `R`'s opening took 55 % of
  its time and the batching 24 %. The times are of the rented machine's CPUs and predict no GPU; the gas is SP1's
  executor's estimate, not a proving time.
- **The tamper cases ran on the laptop**: each case that changes the witness makes a whole proof again, which would have
  taken about 23.5 hours more on the machine (projected from Llama 3.2 1B's ratio, M33), so the maintainer had that step
  stopped and the cases run on the laptop, with the machine's weights file and saved `R`, each held to its SHA-256.
  There the 56 cases were made in 22,146.8 s and all refused, natively and in the guest, each for its reason; the
  command, its honest proof first, took 6.5 hours at a peak of 15.73 GiB resident (measured; the laptop's times are of
  another machine). A refused case shows that this change was refused, and nothing about changes that were not tried.
- Nothing ran on a card; no security claim.

**Milestone M32, three models on one H200** (stage 4, roadmap item 23, stage 2b), 12 Dec 2026 (UTC), on one rented
NVIDIA H200, the proofs' runs bound to 15 CPUs, run before milestone M31: one request of 512 + 512 tokens of GPT-2
124M, Gemma 3 270M and Llama 3.2 1B, proved with the card's passes and the program M30 recorded, SP1's compressed
proof of the guest's run made on the card; then each model served on the same machine, in bfloat16; and GPT-2 124M's
request proved a second time there with M27's build (commit `a7ec9be`). 1.885 GPU-hours for three machines, the first
two given back before any step (derived; the cap was 3). Commands and output:
[`research/runs/M32-h200.md`](research/runs/M32-h200.md); derived figures: `python3 -I model/m32_h200.py`, and before
the run `python3 -I model/m32_plan.py`.

| One request of 512 + 512 tokens, proved alone, on one H200 | GPT-2 124M | Gemma 3 270M | Llama 3.2 1B | Grade |
|---|---|---|---|---|
| The witness and the proof | 12.667 s and 27.488 s, 40.155 s in all | 31.302 s and 46.402 s, 77.703 s in all | 75.432 s and 86.567 s, 161.999 s in all | measured |
| SP1's compressed proof of the guest's run, on the card | 25.933 s | 43.348 s | 42.321 s | measured |
| The request with SP1's part | 66.088 s | 121.051 s | 204.320 s | derived |
| A reply of 512 tokens served on the same machine, in bfloat16, at full load | 0.013486 GPU-seconds | 0.019542 GPU-seconds | 0.016132 GPU-seconds | derived from measured runs |
| Over the serving time measured on the same machine | 4,900 times | 6,195 times | 12,665 times | derived |
| Over the benchmark's serving time of a reply on an H200, 0.013806 GPU-seconds | 4,787 times | | | derived; the serving time asserted |
| The card's peak; the census made on the laptop before the run | 33,417 MB; 33,418 MB | 48,093 MB; 48,094 MB | 81,151 MB; 81,151 MB | measured; derived |
| SP1's proof; its verify call on the laptop | 1,276,795 bytes; 0.028 s | 1,276,797 bytes; 0.037 s | 1,276,797 bytes; 0.027 s | measured |
| The guest's prover gas on the laptop, one tree a lookup argument at a piece of 2^28 | 151,031,479 | 245,843,337 | 244,704,695 | measured |

| GPT-2 124M on the same request | This commit's build | M27's build, the same machine | M27's exit test, another H200 | Grade |
|---|---|---|---|---|
| The request with SP1's part | 66.088 s | 66.844 s | 66.433 s | derived from measured times |
| The control: SP1's smallest compressed proof | 1.549 s | 1.600 s | 1.610 s | measured |

- **The multiples are over serving in bfloat16, measured on the same machine.** GPT-2 124M was also to be served in
  32-bit floats; that run stopped before any reply was timed, at an error of torch's compiler under vLLM 0.11.0, and
  the benchmark's run in 32-bit floats is not reproduced here. The multiples of Gemma 3 270M and Llama 3.2 1B divide
  by this machine's serving time only. Serving is vLLM's defaults, untuned: the GPU was in use 39.2 %, 17.6 % and
  49.2 % of the time on average while the three were served (derived), and a tuned set-up could serve faster, which
  would raise the multiples. Gemma 3 270M served more slowly than Llama 3.2 1B; why was not looked into.
- **Llama 3.2 1B's multiple, 12,665 times, is above the goal of 10,000.** Its request took 3.092 times GPT-2 124M's
  in all, and its reply 1.196 times as long to serve (derived).
- **GPT-2 124M: 4,900 times here, and 4,787 times the benchmark's serving time**, beside M27's 4,817 and 4,812 on
  another H200; the control between the two machines is 0.962 and the request in all 0.995 (derived). M27's build took
  66.844 s on this machine, this commit's 0.989 times that (one run each); its tensor proof is M27's file of 9 Dec 2026,
  byte for byte. The README's row stays M27's proof.
- **The census held**: each card's peak was the laptop's census to within 1 MB. Gemma 3 270M's peak on the host,
  65,795 MB, was 1,669 MB above the range derived before the run; Llama 3.2 1B's, 135,539 MB, inside its range.
- **Each card's proof of 16 + 16 tokens was the laptop's CPU prover's, byte for byte**, before any time was taken, and
  the card's check passed. Every compressed proof VERIFIED on the machine and on the laptop; M27's proof VERIFIED at
  `a7ec9be` and was refused by this commit's verifier as another program's. Not in the request's time: `R`, committed
  once a model (18.817 s, 30.431 s and 105.327 s here), and SP1's set-up of the key (measured).
- **What is proved is the integer model**, whose top token is the float model's at 98.13 %, 95.85 % and 96.88 % of the
  prompts' positions. One proof of each model; the tamper cases are those of the records of M29 and M30 and of
  `research/runs/M30-general.md`, on requests of 16 + 16 tokens, and none was tried on these proofs; a refused case
  shows that this change was refused, and nothing about changes that were not tried. SP1's GPU server was not patched.
  No security claim.

**Milestone M33, every challenge from three words and proofs of work of 16 bits** (stage 4, roadmap item 5 for build
B), 13 Dec 2026, on the laptop's CPU, 0 GPU-hours: each coordinate of a challenge of the whole request drawn from three
words of the transcript, where it was two, and a proof of work of 16 bits before the lookups' challenges and before
each opening's queries, in the verifier, the CPU prover and the card's passes; the guest program recorded again. The
other way for the queries, 241 queries, was measured beside it and not kept. Commands and output:
[`research/runs/M33-fix.md`](research/runs/M33-fix.md) and the exit test
[`research/runs/M33-general.md`](research/runs/M33-general.md); derived figures: `python3 -I model/m33_fix.py` and
`python3 -I model/m19_full.py research/runs/M33-general.md`.

| GPT-2 124M, 16 + 16 tokens at 2^22, three times each, the builds in turn | M30's build | M33's build | 241 queries, not kept | Grade |
|---|---|---|---|---|
| `request_s`, the median of three | 46.943 s | 46.936 s | 46.504 s | derived from measured times |
| The proof | 5,252,896 bytes, M30's file | 5,252,920 bytes | 6,045,736 bytes | measured |
| The guest's gas, SP1's report | 116,753,996 PGU | 117,154,829 PGU | 122,026,342 PGU | measured |
| Over M30's build: time, the proof's size, gas | | 0.9999, 1.0000, 1.0034 | 0.9906, 1.1509, 1.0452 | derived |

| With M33's program, on the laptop's CPU | GPT-2 124M | Gemma 3 270M | Llama 3.2 1B | Grade |
|---|---|---|---|---|
| A request of 16 + 16 tokens at 2^22, proved | 46.936 s, the median of three | 93.557 s, the machine swapping during it: no time to compare | 205.148 s | measured |
| Its verifier in SP1's executor, exit code 0 at every stage | 117,154,829 PGU | 198,418,069 PGU | 158,703,173 PGU | measured |
| The tamper cases, natively and in the guest | 53 of 53 refused (the exit test) | 57 of 57 refused | 56 of 56 refused | measured |
| The full request of 512 + 512 tokens at 2^25 | 2,037.4 s, 94.2 times the control; its verifier 240,764,367 PGU in SP1's executor, one tree a lookup argument at a piece of 2^25 (the exit test) | not run | not run | measured; the multiple derived |

- **The stop rule is met**: M33's build stays within 5 % of M30's in time and in the guest's gas. The proofs of work
  cost less than 241 queries in the proof's size and the guest's gas; 241 queries took 0.432 s less of the median
  time (derived). A proof's three searches took 0.016 to 0.017 s (measured).
- **The program**: 1,609,104 bytes, SHA-256 `cfcd7e44…6052`, key `0x0010a84d…f3d3`, the proof's version 7. The
  verifier of `main` refuses M30's proofs, M32's among them, which verify at commit `61a87bc`.
- **Not shown**: no proof of M33's program on a card, which needs a GPU and the maintainer's decision; no bound is
  stated here, and the terms behind the change are conjectured. A refused case shows that this change was refused,
  and nothing about changes that were not tried. No security claim.

**Milestone M34, GPT-2 124M on one H200 with M33's program** (stage 4, roadmap item 5 for build B), 13 Dec 2026
(UTC), on one rented NVIDIA H200, the proofs' runs bound to 15 CPUs: one request of 512 + 512 tokens of GPT-2 124M
proved with the card's passes and the program M33 recorded, the first proof of that program on a GPU, SP1's compressed
proof of the guest's run made on the card; then GPT-2 124M served on the same machine in 32-bit floats, the way of the
inference-proofs benchmark (vLLM 0.32.0 from its image, the engine's defaults and four options, its ladder of
concurrency). The maintainer chose GPT-2 124M alone, and the card's check on GPT-2's tests alone. 0.549 GPU-hours for
one machine (derived; the cap was 2, and 0.81 were projected). Commands and output:
[`research/runs/M34-h200.md`](research/runs/M34-h200.md); derived figures: `python3 -I model/m34_h200.py`, and before
the run `python3 -I model/m32_plan.py --m34`.

| One request of 512 + 512 tokens of GPT-2 124M, proved alone, on one H200 | M33's program | Grade |
|---|---|---|
| The witness and the proof | 12.515 s and 26.993 s, 39.508 s in all | measured |
| SP1's compressed proof of the guest's run, on the card | 27.048 s | measured |
| The request with SP1's part | 66.556 s | derived |
| A reply of 512 tokens served on the same machine in 32-bit floats, the benchmark's ladder, at full load (512 requests at once) | 0.013596 GPU-seconds | derived from measured runs |
| Over the serving time measured on the same machine | 4,895 times | derived |
| Over the benchmark's serving time of a reply on an H200 in 32-bit floats, 0.013806 GPU-seconds | 4,821 times | derived; the serving time asserted |
| The card's peak; the host's peak, resident | 33,417 MB; 38,289 MB | measured |
| SP1's proof; its verify call on the machine and on the laptop | 1,276,795 bytes; 0.045 s and 0.026 s | measured |
| The guest's prover gas on the laptop, one tree a lookup argument at a piece of 2^28 | 151,637,942 | measured |

| GPT-2 124M beside M32's run on another H200 | M34 | M32 | M34 over M32 | And over the controls' ratio | Grade |
|---|---|---|---|---|---|
| The control: SP1's smallest compressed proof | 1.586 s | 1.549 s | 1.024 | | measured; the ratio derived |
| The witness | 12.515 s | 12.667 s | 0.988 | 0.965 | measured; the ratios derived |
| The proof | 26.993 s | 27.488 s | 0.982 | 0.959 | measured; the ratios derived |
| SP1's compressed proof | 27.048 s | 25.933 s | 1.043 | 1.019 | measured; the ratios derived |
| The request with SP1's part | 66.556 s | 66.088 s | 1.007 | 0.984 | derived |

- **4,895 times serving on the same machine, both in 32-bit floats, and 4,821 times the benchmark's serving time**,
  which is asserted (derived); the serving time measured here is 0.985 times the benchmark's. One proof, made once: no
  spread is known. vLLM 0.32.0 ran from the benchmark's image, pulled by its digest, and resolved `torch.float32`,
  with the engine's defaults and the standard's four options, nothing tuned, and one switch added for the machine's
  driver (570.211.01, CUDA 12.8; the image's CUDA is 13.0.2): `VLLM_ENABLE_CUDA_COMPATIBILITY=1`. In M32, GPT-2 124M
  could not be served in 32-bit floats under vLLM 0.11.0.
- **The ladder's top rung did not run.** The engine had room for 1,809.17 requests of 1,024 tokens at once, so the
  top was 2,048; the batch of 2,048 was refused at once, HTTP 400: vLLM 0.32.0 takes at most 1,024 prompts in one
  completions request, and `scripts/serve-ladder.py` sends each batch as one, as the benchmark's adapter does. The
  rate rose to 73.55 replies a second at 512 requests at once and was 73.32 at 1,024 (0.997 of it): b is the
  standard's rule applied to the rungs 1 to 1,024, its full load below the last rung that ran. What 2,048 at once
  would give was not measured.
- **Within 5 % of M32's run**: 0.984 times its time in all over the controls' ratio (derived). The two runs proved two
  programs: M33's guest takes 1.004 times the gas of M30's on the laptop, and its tensor proof has 24 bytes more, the
  three nonces of its proofs of work; the claim is M32's, byte for byte.
- **VERIFIED** on the machine by SP1's verifier, and on the laptop by the verifier of `main` with GPT-2 124M's
  description, and by `scripts/verify-release-b.sh`, which refused its nine changed copies each for its reason
  (`research/log.md`, 13 Dec 2026). The claim was accepted, its reply the integer model's, token for token. The draft
  release `v0.2.0` names this proof, and the README's row of GPT-2 124M with build B is this proof since.
- **Not run**: the card's check ran GPT-2's three tests alone (415 s), the maintainer's choice; the tests of Gemma 3's
  and Llama 3's shapes and of the mapped file ran on the laptop with the host's build of the passes. Gemma 3 270M and
  Llama 3.2 1B were not proved with M33's program, and their figures stay M32's. No tamper case was tried on this
  proof: those of M33's program ran on the laptop (53 of 53 for GPT-2 124M, the exit test of M33); a refused case
  shows that this change was refused, and nothing about changes that were not tried. SP1's GPU server was not patched.
  No security claim.

**Milestone M35, a session of five requests through the benchmark's harness** (stage 4, item a), 15 Dec 2026
(UTC), on one rented NVIDIA H200 with 16 CPUs: five requests of 512 + 512 tokens of GPT-2 124M proved with the program
M33 recorded, the way the inference-proofs benchmark runs a session: its harness, its job inside the image, built on
the machine with its build command, and the adapter of a fork of its repository (`systems/zkvm-inference` at commit
`d5d8de30`, pinned at this repository's commit `9cde090`), which writes the five replies at once and proves the five in
one `tensor card-session`, with `tensor` built for x86-64-v4 since the CPU has AVX-512; then GPT-2 124M served on the
same machine in 32-bit floats by the benchmark's ladder, as in M34. A rehearsal: the benchmark has not counted it.
0.728 GPU-hours for one machine (derived; the cap was 1, and 0.7 to 0.9 were projected). Commands and output:
[`research/runs/M35-h200.md`](research/runs/M35-h200.md); derived figures: `python3 -I model/m35_h200.py`.

| A session of five requests of 512 + 512 tokens of GPT-2 124M, on one H200 | M33's program | Grade |
|---|---|---|
| The prove call, the harness's clock; of it, the five replies written at once | 387.977 s; 17.705 s | measured |
| Proving a reply: the call less the replies, over five | 74.054 s | derived |
| Once a session: the weights, `R` read back, SP1's client and key (the key 12.215 s) | 14.874 s | measured |
| A request: the witness, the tensor proof, SP1's compressed proof, the means of five | 13.581 s, 28.340 s, 27.789 s | measured; the means derived |
| A reply of 512 tokens served on the same machine in 32-bit floats, the benchmark's ladder, at full load (512 requests at once) | 0.013269 GPU-seconds | derived from measured runs |
| Over the serving time measured on the same machine | 5,581 times | derived |
| Over the benchmark's serving time of a reply on an H200 in 32-bit floats, 0.013806 GPU-seconds | 5,364 times | derived; the serving time asserted |
| Request 0's tensor proof, the x86-64-v3 build and the x86-64-v4 build, on the same machine | 31.480 s and 27.850 s, the same proof | measured |
| The card's peak in the session; SP1's proof | 61,849 MiB; 1,276,795 bytes | measured |

- **5,364 times the benchmark's serving time**, which is asserted, and 5,581 times serving measured on the same
  machine (derived). A reply's time holds the session's set-up once and the adapter's work between requests (1.739 s
  in all); M34's 66.556 s is of one request proved alone, without them, on another machine with 15 CPUs. One session,
  made once: no spread is known. The ladder ran rungs 1 to 1,024; the batch of 2,048 was refused, HTTP 400, as in M34.
- **The adapter's phases sum to the prove call** within 0.1 % (the standard asks 1 %), and the five proofs were
  released 70.0 to 71.9 s apart.
- **VERIFIED** five times inside the image with no GPU and no network, and on the laptop with `tensor-model-verify`
  built from `9cde090`. The benchmark's controls were refused: C1 (reply token 200 changed), C2 (prompt token 100
  changed), C3 (a proof against the root of W', one weight changed), and P1's three proofs made with W' against the
  honest root, on the laptop. The replies are those of the adapter's test run of 14 Dec 2026, byte for byte. A refused
  case shows that this change was refused, and nothing about changes that were not tried.
- **Not run**: the benchmark's P1 trials on the verifier's side of the harness, which refuses a host with a GPU; they
  were verified on the laptop instead. No tamper case of the program was tried on these proofs. The machine has 16
  CPUs where the benchmark's profile asks 23. No guest program changed. No security claim beyond D-029's sentence.

**Milestone M36, the trees and the witness on the card** (stage 4, item a), 16 and 17 Dec 2026 (UTC): the Merkle trees
of the commitments, with SP1's permutation (`CARD_TREES=card`), and GPT-2 124M's witness, a block at a time
(`CARD_WITNESS=card`), moved from the machine's CPUs to the card. One rented NVIDIA H200 with 16 CPUs proved M35's five
requests of 512 + 512 tokens in one `tensor card-session` with both switches on, then in another with both off, with
the program M33 recorded, and then served GPT-2 124M in 32-bit floats by the benchmark's ladder, as in M34. One rented
L40S ran the card's checks before it. 1.894 GPU-hours, 0.507 on the H200 and 1.387 on the L40S (derived; the caps were
1.5 and 3). Commands and output: [`research/runs/M36-h200.md`](research/runs/M36-h200.md),
[`research/runs/M36-card.md`](research/runs/M36-card.md); derived figures: `python3 -I model/m36_h200.py`.

| A session of five requests of 512 + 512 tokens of GPT-2 124M, on one H200 | Switches on | Switches off | Grade |
|---|---|---|---|
| The session, set-up included | 261.866 s | 364.847 s | measured |
| A reply: the session over five | 52.373 s | 72.969 s | derived |
| A request: the witness, the mean of five | 2.356 s | 13.480 s | derived from the measured |
| A request: the tensor proof, the mean of five | 19.599 s | 27.700 s | derived from the measured |
| Of it, the trees | 0.717 s | 8.215 s | derived from the measured |
| A request: SP1's compressed proof, the mean of five | 26.987 s | 27.981 s | derived from the measured |
| Over the benchmark's serving time of a reply on an H200 in 32-bit floats, 0.013806 GPU-seconds | 3,794 times | 5,286 times | derived; the serving time asserted |
| Over serving measured on the same machine in 32-bit floats, 0.013538 GPU-seconds | 3,869 times | 5,390 times | derived |

- **The control**: M35's session, on another machine with the same CPU model, took 73.575 s a reply; this machine's
  with the switches off took 0.992 times that (derived). One session each way: no spread is known.
- **Not M35's figure**: M35's 74.054 s and 5,364 times are of the benchmark's prove call, which M36 did not run.
- **The proofs**: the ten tensor proofs are M35's five, twice, byte for byte, and so are the two the L40S made of
  request 0 (25.979 s with the switches on, 40.495 s off, without SP1's step; measured). The ten SP1 proofs were
  VERIFIED on the laptop, and four changed cases of one of them refused. A refused case shows that this change was
  refused, and nothing about changes that were not tried.
- **Not run**: Gemma 3 270M and Llama 3.2 1B on a card with the trees' switch, whose proofs were held on the laptop
  at 16 + 16 tokens; their witness stays on the CPUs. One of the five tests of whole proofs did not finish on the L40S
  before its time was up; it passed on the laptop's build. No guest program changed. No security claim beyond D-029's
  sentence.

**Milestone M37, the request laid out block by block** (stage 4, items b and d), 18 Dec 2026, on the laptop's CPU,
0 GPU-hours: the request's columns laid out a part at a time, the embedding's, one part a block of the model, the
head's, and last the exceptions and the counts of the tables' rows, each part from a column boundary
(`crates/tensor/model/src/layout.rs`); with RMSNorm's quotient held by form (the commit before it), the guest program
recorded again. Commands and output: [`research/runs/M37-layout.md`](research/runs/M37-layout.md), M33's build, the
quotient's change alone and M37's side by side, and the exit test
[`research/runs/M37-general.md`](research/runs/M37-general.md); derived figures: `python3 -I model/m37_layout.py`
and `python3 -I model/m19_full.py research/runs/M37-general.md`. Gemma 3 270M is Google's model, released under the
Gemma Terms of Use (https://ai.google.dev/gemma/terms); Llama 3.2 1B and Llama 3.1 8B are Meta's models, released
under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; whoever runs `scripts/m10-setup.sh` or
`scripts/m30-setup.sh` is bound by them.

| The request's columns of 2^24 cells, and n (`tensor model-sizes`) | 16 + 16 tokens, M33's program | M37's | 512 + 512 tokens, M33's program | M37's | Grade |
|---|---|---|---|---|---|
| GPT-2 124M | 4, n = 26 | 15, n = 28 | 211, n = 32 | 222, n = 32 | derived |
| Gemma 3 270M | 10, n = 28 | 23, n = 29 | 335, n = 33 | 353, n = 33 | derived |
| Llama 3.2 1B | 17, n = 29 | 20, n = 29 | 847, n = 34 | 860, n = 34 | derived |
| Llama 3.1 8B | 56, n = 30 | 68, n = 31 | 2,440, n = 36 | 2,446, n = 36 | derived |

| On the laptop's CPU, 16 + 16 tokens at 2^22; M33's build in brackets | GPT-2 124M | Gemma 3 270M | Llama 3.2 1B | Grade |
|---|---|---|---|---|
| The request proved | 75.718 s, the median of three (49.187 s) | 125.105 s (95.437 s) | 224.728 s (214.753 s) | measured; the medians derived |
| Its verifier in SP1's executor, exit code 0 at every stage | 118,307,446 PGU (117,154,829) | 199,786,380 PGU (198,418,069) | 158,969,287 PGU (158,703,173) | measured |
| The layout's gas: M37's build less the quotient's change alone; projected | +1,152,673 PGU, +0.98 %; +588,518 | +1,366,210 PGU, +0.69 %; +695,521 | +265,768 PGU, +0.17 %; +160,505 | derived; projected |
| The tamper cases, natively and in the guest | 54 of 54 refused (the exit test) | 59 refused: all 60 but the window's, which a request shorter than the window lacks | 58 of 58 refused | measured |

| GPT-2 124M's full request of 512 + 512 tokens at 2^25, the exit tests | M33's program | M37's | Grade |
|---|---|---|---|
| The request proved | 2,037.4 s, 94.2 times the control | 2,087.8 s, 104.0 times the control | measured; the multiple derived |
| Its verifier in SP1's executor, one tree a lookup argument at a piece of 2^25 | 240,764,367 PGU | 241,548,165 PGU: +783,798, +0.33 %, where +0.59 M was projected | measured; the change derived; projected |

- **What the layout is for**: a block's columns are now its own, whole columns, and the exceptions and the counts,
  known only at the end, come last. A prover can commit a block's columns before the later blocks exist, so it may
  hold some blocks on the card and make the others again for the opening, with the same proof. Today's prover still
  holds every block: the memory this would save is not measured.
- **What stays**: `R`'s layout and root, every relation and the transcript's steps; GPT-2 124M's statement but the
  request's layout, digest for digest; at 512 + 512 tokens, n for the four descriptions, and the soundness terms of
  `research/soundness-terms-build-b.md`, term for term (its section 12; derived). The request's root `C` is another,
  and so are the challenges drawn after the transcript takes it.
- **The gas, over its projection**: the projection priced each column added at a column of the request's opening in
  M33's exit test, 53,502 PGU (derived). The batching's part grew too: from one part to the next, the segments'
  offsets share fewer bits. The guest's gas, SP1's executor's estimate, is not a proving time.
- **The time**: each part starts a column of its own, so at 16 + 16 tokens GPT-2 124M's request is committed and
  opened over 15 columns where its cells filled 4; at 512 + 512 tokens the layout adds 6 to 18 columns, to 211 to
  2,440.
- **The program**: 1,622,640 bytes, SHA-256 `c3bb3e47…2325`, key `0x00b544c0…941a`, the proof's version 7. The
  verifier of `main` refuses M34's proof, the asset of `v0.2.0`, as another program's; at the tag `v0.2.0`, with the
  tag's script, it is VERIFIED (measured on the laptop, 18 Dec 2026).
- **Not shown**: no proof of M37's program on a card, which needs a GPU and the maintainer's decision; Gemma 3 270M's
  and Llama 3.2 1B's full requests were not run with it. A refused case shows that this change was refused, and
  nothing about changes that were not tried. No security claim beyond D-029's sentence.

**Milestone M38, the card's memory by form and N blocks held** (stage 4, item d), 18 Dec 2026 (UTC): the card's engine
holds each value of a request at its class by form, and `R` as its int8 entries and a side table (`CARD_MEMORY=all`),
and can hold N of GPT-2 124M's blocks at once, the card making each other block again where a pass reads it
(`CARD_MEMORY=N`); the tensor proof and the recorded program unchanged. On the laptop, its census beside the engine's
own count ([`research/runs/M38-census.md`](research/runs/M38-census.md)); on one rented H200, the card's check,
GPT-2 124M's request of 16 + 16 tokens three times each way and three sessions of M35's five requests
([`research/runs/M38-h200.md`](research/runs/M38-h200.md)). Derived figures: `python3 -I model/m38_census.py` and
`python3 -I model/m38_h200.py`.

| GPT-2 124M on one H200, a session of five requests of 512 + 512 tokens | M36's switches | Every block held | 2 blocks held | Grade |
|---|---|---|---|---|
| A reply: the session, its set-up with it, over five | 53.712 s | 58.676 s | 61.753 s | derived from measured sessions |
| A reply, over M36's switches' | 1 | 1.092 | 1.150 | derived |
| A request's tensor proof, the mean of five | 22.446 s | 27.925 s | 30.586 s | derived |
| The engine's peak on the card, its own count of its buffers | 36,884 MB | 26,368 MB | 19,795 MB | measured |
| The engine's peak, over M36's switches' | 1 | 0.715 | 0.537 | derived |
| The census's peak of the engine, before the run, over the measured | | 1.000 | 1.081 | derived |
| The card's highest sample in the session, every process on it | 65,233 MiB | 53,951 MiB | 48,451 MiB | measured |

- **The proofs**: the five tensor proofs of the second and of the third session are the first session's, byte for
  byte, and the six proofs of the request of 16 + 16 tokens, three with M36's switches and three with every block
  held, are the CPU prover's proof of that request in M37's record; request 0's SP1 proof VERIFIED on the laptop.
  Equal bytes say nothing about other requests.
- **SP1's server's own memory** on the card while it proves GPT-2 124M's guest: 27.5 to 28.1 GB at its highest in
  each of the 15 SP1 proofs (measured); the census had taken 28.6 GB, 1.018 of the highest (derived).
- **The blocks made again**: with 2 blocks held, 87 makings again for the 11 blocks that go, in each request, at
  512 + 512 tokens as at 16 + 16 (measured).
- **The request of 16 + 16 tokens**: medians of three, 6.287 s with M36's switches and 12.044 s with every block held
  (derived), the engine's peak 6,238 MB and 3,694 MB (measured).
- **The machines**: 1.188 GPU-hours, 0.469 for the first, which stopped after the card's check had passed, on the run
  script's reading of a test's line, and 0.718 for the second (derived); the card's check took 1,266 s and 1,258 s
  (measured).
- **Not shown**: one session each way, so no spread is known; no serving on the machine, so no multiple; M36's
  switches here run M37's program, on another machine than M36's, with no control between them; no other model's
  request ran with these settings on a card, and the setting N takes GPT-2's template only. No security claim
  beyond D-029's sentence.

## The milestones, and the stage each belongs to

`README.md` presents the work as four stages. The milestones are how it was done.

| Milestone | Stage | Date | What it showed | Record |
|---|---|---|---|---|
| M0 | before stage 1 | 21 Nov 2026 | SP1 installs and runs; its licence read (MIT or Apache-2.0); a guest reads 100 MB of input | [M0](research/runs/M0-exit-test.md) |
| M1 | 2 | 22 Nov 2026 | an integer GPT-2 124M; NumPy and Rust give the same integers bit for bit | [M1](research/runs/M1-exit-test.md) |
| M2 | 1 | 22 Nov 2026 | the whole model as plain code in the zkVM (design 1): 24,147,804,228 cycles for 16 + 16 tokens | [M2](research/runs/M2-exit-test.md) |
| M3 | 2 | 22 Nov 2026 | check, do not compute (design 2): 3,260,186,740 cycles for 16 + 16 tokens; the full request runs | [M3](research/runs/M3-exit-test.md) |
| M4 | 2 | 22 Nov 2026 | tamper tests: each change tried is refused, for its reason | [M4](research/runs/M4-exit-test.md) |
| M5 | 2 | 22 and 23 Nov 2026 | a prover command and a verifier; the first proofs of GPT-2, of 16 + 16 and 64 + 64 tokens | [M5](research/runs/M5-exit-test.md) |
| M6 | 2 | 23 Nov 2026 | the full request proved, in 6,358.076 s | [M6](research/runs/M6-exit-test.md) |
| Serving | 2 | 23 Nov 2026 | the time to serve GPT-2 124M on the same model of card, so the multiple can be stated | [serving](research/runs/serving-time.md) |
| M7 | 2 | 24 Nov 2026 | a cheaper program: the digests by SP1's Poseidon2, the code outside the products tuned | [M7](research/runs/M7-exit-test.md) |
| M8 | 2 | 24 Nov 2026 | the cheaper program proved: the full request in 4,673.533 s | [M8](research/runs/M8-exit-test.md) |
| After M8 | 2 | 24 Nov 2026 | the cheaper program on 64 + 64 tokens: 1,204.220 s, 0.835 times the proof of the program of M3 | [64 + 64](research/runs/M8-64x64.md) |
| M9 | 2 | 24 Nov 2026 (UTC) | feeding the GPU: SP1's GPU server read in its source; the full request in 2,484.701 s on a better machine with SP1's settings, 0.532 times M8 (one proof each) | [M9](research/runs/M9-exit-test.md) |
| M10 | 2 | 26 Nov 2026 | a second architecture, Gemma 3 270M, as a second program for the same prover: its full request proved in 5,254.337 s, 1.20 x 10^5 times its serving cost; the check gained two functions; nothing in SP1, the claim or the verifier's code changed | [M10](research/runs/M10-exit-test.md) |
| M11 | all | 27 Nov 2026 | going public: the README by stages, the guides, the licence, the two proofs of the full request verified in a fresh clone | [M11](research/runs/M11-exit-test.md) |
| M12 | 2 | 28 Nov 2026 | both programs changed: the check's pass over a weight matrix block after block, and several requests in one proof; proved on one machine with a control: Gemma 3 270M's short request in 0.705 times the time, a request of a batch of eight 4.7 to 4.9 times cheaper, no gain from a patched GPU server; the full requests in 3,185.269 s and 5,627.036 s on a slower machine, 9.93 x 10^4 and 1.27 x 10^5 times serving | [M12](research/runs/M12-exit-test.md) |
| After M12 | 2 | 28 Nov 2026 | the full requests of the programs of M12 again, with SP1's released GPU server on a faster machine: 2,466.357 s and 4,340.115 s, 9.32 x 10^4 and 1.11 x 10^5 times serving; the proofs of the release | [full requests](research/runs/M12-full-requests.md) |
| M13 | 3 | 29 Nov 2026 | the cost of an inner-product precompile: SP1's source read; the check's sums through SP1's 256-bit multiply-add, 0.856 and 0.847 times the cycles and 1.110 and 1.087 times the prover gas of the full requests; a dedicated table projected at 1.17 to 1.46 and 1.15 to 1.38 times less gas; not built | [M13](research/runs/M13-exit-test.md) |
| Adapter rehearsal | 2 | 2 Dec 2026 (UTC) | item 6 rehearsed: the full request of GPT-2 124M through the benchmark's adapter (a draft in a fork) on one rented H200, outside the benchmark's harness: proved in 2,680.421 s with the prover on 15 CPUs, `accept` on a CPU in 0.217 s; two things its runner would stop, `/dev/shm` and a `noexec` `/tmp` | [rehearsal](research/runs/adapter-rehearsal.md) |
| RTX PRO 6000 | 2 | 3 Dec 2026 (UTC) | GPT-2 124M's control on one RTX PRO 6000 Blackwell Server Edition: SP1's released GPU server runs on compute capability 12.0; 457.089 s against machine 3's 423.634 s, so the gate stopped the run before the full request | [RTX PRO 6000](research/runs/rtx-pro-6000-gpt2.md) |
| M14 | 4 | 7 Dec 2026 | the prover gas of verifying a tensor-style proof in SP1's guest: its pieces measured in the executor, the whole verifier derived for a full request at 8.70 x 10^6 to 1.83 x 10^7 PGU for GPT-2 124M and 1.46 x 10^7 to 2.28 x 10^7 for Gemma 3 270M, under 3 x 10^8 (D-024), if its openings are batched and the model commitment is fixed once per model; nothing proved | [M14](research/runs/M14-exit-test.md) |
| M15 | 4 | 7 Dec 2026 | build B's first slice: one matrix product of GPT-2 124M to the output of GELU, proved on the laptop by this project's CPU prover in 21.78 s at 1,024 positions, verified in SP1's executor by a guest of its own for 3.19 x 10^7 PGU, 1.36 times M14's prediction; 21 tamper cases refused, which shows those changes were refused and nothing about others; the full request's verifier gas derived again at 1.05 x 10^8 PGU for GPT-2 124M and 1.40 x 10^8 for Gemma 3 270M with one instance a lookup argument, the form the slice's verifier runs since Q35, and over 3 x 10^8 for one model or both in the forms the slice's code gave before it (projected) | [M15](research/runs/M15-exit-test.md), [after Q34](research/runs/M15-q34-rerun.md), [after the review](research/runs/M15-review-rerun.md), [after Q35](research/runs/M15-q35-rerun.md) |
| M16 | 4 | 7 Dec 2026 (UTC) | build B's passes timed on one rented L40S and one rented H200, each checked on the card first; from them GPT-2 124M's full request projected at 1,117 and 2,760 times serving with one instance a lookup argument, and up to 2,248 and 5,689 times in the forms the slice's code gave (since Q35, and over the benchmark's serving time of 9 Dec 2026, 1,114 and 2,037 times, and up to 2,219 and 4,154); SP1's smallest proof 1.788 s (the control, 1.113 times M12's third machine) and 2.669 s; no full request proved; 0.576 GPU-hours | [M16](research/runs/M16-cards.md) |
| M17 | 4 | 8 Dec 2026 | one block of GPT-2 124M with build B, every operation of a block, proved on the laptop's CPU at 16 and 128 positions in 6.52 s and 18.00 s, verified natively and in SP1's executor by a guest of its own for 3.31 x 10^7 and 3.56 x 10^7 PGU; 28 tamper cases refused; the zero-checks 3.55 and 3.15 times section 4's price (Q36) | [M17](research/runs/M17-block.md) |
| M18 | 4 | 8 Dec 2026 | a whole request of GPT-2 124M with build B, 16 + 16 tokens from the embedding to the arg-max, with boxes, `R` of the whole weights file and build B's claim, proved on the laptop's CPU in 47.45 s at a piece of 2^24 (2.25 times M15's slice proved beside it), verified natively and in SP1's executor by a guest of its own for 1.80 x 10^8 PGU; 45 tamper cases refused | [M18](research/runs/M18-model.md) |
| M19 | 4 | 8 Dec 2026 | GPT-2 124M's full request of 512 + 512 tokens with build B, from the embedding to the arg-max, proved on the laptop's CPU in 2,099.4 s at a piece of 2^25 (105.2 times M15's slice proved beside it), its cells in files mapped into memory, with no swap-out; verified natively and in SP1's executor by a guest of its own for 3.51 x 10^8 PGU, in one tree a lookup argument at that piece; a domain cut across lookup arguments (Q32); 47 tamper cases refused | [M19](research/runs/M19-full.md) |
| M20 | 4 | 8 Dec 2026 (UTC) | GPT-2 124M's full request of 512 + 512 tokens with build B on one rented L40S, the prover's passes on the card and the witness on 15 CPUs, in 395.376 s, and SP1's compressed proof of the guest's run made on the card in 43.179 s and verified on the laptop: 16,575 times serving, over the goal of 10,000 and under B's line of 20,000; 66.1 % of the request's time on the CPUs | [M20](research/runs/M20-card.md) |
| M21 | 4 | 8 Dec 2026 (UTC) | GPT-2 124M's full request with build B on one rented H200, as M20 on the L40S: 444.427 s, and SP1's compressed proof made on the card in 41.334 s and verified on the laptop; 35,186 times the benchmark's serving time of a reply on an H200 (asserted, no control), over B's line on this card, while B's stop rule is not met, the L40S being under it; the same tensor proof as the L40S's, byte for byte | [M21](research/runs/M21-card.md) |
| M22 | 4 | 8 Dec 2026 (UTC) | Where the card's time goes, on one rented L40S: in M20's way the card worked for 16.520 s of 397.317 s (4.2 %) and the CPUs for 94.0 %; the zero-checks' 116.275 s were the CPUs laying the lookups' inputs out (99.952 s); with the inputs read on the card the same request took 79.454 s, the proof the same bytes | [M22](research/runs/M22-card.md) |
| M23 | 4 | 8 Dec 2026 (UTC) | The CPUs' work moved onto the card, M20's exit test again on one rented L40S: the request in 77.656 s and SP1's compressed proof in 29.369 s, 4,045 times the serving time of M12's third machine (the control 1.024), where M20 was at 16,575 times (0.999); on the one machine 0.197 of M20's way; the proof M20's file byte for byte | [M23](research/runs/M23-card.md) |
| M24 | 4 | 8 Dec 2026 (UTC) | A lighter verifier of the whole request in SP1's guest: 159,705,017 PGU with the input rows on the card's proof (one tree a lookup argument, a piece of 2^28), where M19's guest took 247,129,191; SP1's compressed proof of its run in 29.369 s on one L40S, where M20's took 43.179 s on another; the exit test of the whole request passed again, its 47 tamper cases each refused for its reason | [M24](research/runs/M24-guest.md) |
| M25 | 4 | 8 Dec 2026 (UTC) | Serving measured on one rented H200 and the full request proved on the same machine with the build of M22 to M24: 111.614 s with SP1's part over 0.013407 GPU-seconds a served reply, 8,325 times, both halves measured on one machine; 8,085 times over the benchmark's serving time, which is asserted; M21's run was at 35,186 times | [M25](research/runs/M25-card.md) |
| M26 | 4 | 8 and 9 Dec 2026 (UTC) | The Merkle trees made 16 states of SP1's permutation a call and the witness's products by `crates/model`'s rows, the proof M20's file byte for byte: the full request with SP1's part in 81.434 s on one rented L40S, 3,078 times the serving time of M12's third machine, and in 80.449 s on one rented H200, 5,967 times the serving time measured on the same machine and 5,827 times the benchmark's, which is asserted; the trees about a third of their time on each machine | [M26](research/runs/M26-card.md), [the H200](research/runs/M26-h200.md) |
| M27 | 4 | 9 Dec 2026 (UTC) | The witness's cells copied to their columns a run at a time, the proof M20's file byte for byte: the full request with SP1's part in 67.528 s on one rented L40S, 2,552 times the serving time of M12's third machine, and in 66.433 s on one rented H200, 4,817 times the serving time measured on the same machine and 4,812 times the benchmark's, which is asserted | [M27](research/runs/M27-card.md), [the H200](research/runs/M27-h200.md) |
| Fidelity check | all | 9 Dec 2026 | item 4: the integer GPT-2 124M passes the benchmark's fidelity check on its 15 prompts, a mean matched prefix of 238.7 of 512 above the bar of 34.4, and the benchmark's petal is "Mostly met"; the laptop's replies are those proved on the benchmark's H200, token for token. Gemma 3 270M has no rung | [fidelity check](research/runs/fidelity-gate.md) |
| M28 | 4 | 11 Dec 2026 | One prover for many models: a library of operations, a model's description, one guest program for every model a description names, `R` made by streaming and saved once per model. GPT-2 124M in 0.996 times the build before's CPU time on both requests and with 1.001 to 1.002 times its guest's gas, on the laptop (derived); `R` of 2^33 elements made by streaming on a made-up file in 631.76 s, with the command's own memory at 3.04 GiB at its peak (measured) | [M28](research/runs/M28-general.md), [the comparison](research/runs/M28-compare.md) |
| M29 | 4 | 11 Dec 2026 | Gemma 3 270M through the library: a second template, for the decoders whose queries and keys are rotated, its operations as modules, one guest program for both models. Its request of 16 + 16 tokens proved on the laptop's CPU in 95.575 s and verified natively and in SP1's executor for 197,613,735 PGU (measured); 54 tamper cases refused; GPT-2 124M in 0.973 times the build before's time, its proofs the same bytes (derived); the full request not run, its derived peak of 15.9 GiB not fitting beside the laptop's other programs | [M29](research/runs/M29-gemma3.md), [the exit test](research/runs/M29-general.md) |
| M30 | 4 | 11 Dec 2026 | Llama 3.2 1B through the library: `SPEC-0005`'s integers, their fidelity measured (96.88 % top-token agreement); the rotated template in Llama 3's form, `R`'s values read from the mapped weights file, one guest program for every model. Its request of 16 + 16 tokens proved on the laptop's CPU in 208.236 s and verified natively and in SP1's executor for 157,719,700 PGU (measured); 53 tamper cases refused; GPT-2 124M in 1.0031 times the build before's time, its proofs the same bytes (derived); the full request for a rented card, after the short request on the laptop | [M30](research/runs/M30-llama3.md), [the exit test](research/runs/M30-general.md) |
| M31 | 4 | 16 and 17 Dec 2026 (UTC) | Llama 3.1 8B through the library on a rented machine's CPUs, no GPU, the maintainer's choice, the tamper cases on the laptop: its fidelity (98.02 % top-token agreement); its request of 16 + 16 tokens proved, verified natively and in SP1's executor, its tamper cases refused with M33's recorded program; the census of its full request against the benchmark's machine: 235,639 MB on the card at its peak, against an H200's 141 GB | [M31](research/runs/M31-llama3-8b.md) |
| M32 | 4 | 12 Dec 2026 (UTC) | Three models on one rented H200 with M30's recorded program, run before M31: the full request of GPT-2 124M, Gemma 3 270M and Llama 3.2 1B in 66.088 s, 121.051 s and 204.320 s with SP1's part, 4,900, 6,195 and 12,665 times serving each model on the same machine in bfloat16; GPT-2 124M 4,787 times the benchmark's asserted serving time; each card's peak the laptop's census; every proof verified | [M32](research/runs/M32-h200.md) |
| M33 | 4 | 13 Dec 2026 | Every challenge of the whole request from three words a coordinate, and proofs of work of 16 bits before the lookups' challenges and each opening's queries, the program recorded again: GPT-2 124M in 0.9999 times the build before's time and 1.0034 times its guest's gas on the laptop, where 241 queries took 1.1509 times the proof's size and 1.0452 times the gas (derived); Gemma 3 270M's and Llama 3.2 1B's requests proved and verified and their tamper cases refused; the exit test passed | [M33](research/runs/M33-fix.md), [the exit test](research/runs/M33-general.md) |
| M34 | 4 | 13 Dec 2026 (UTC) | GPT-2 124M alone on one rented H200 with M33's recorded program: its full request in 66.556 s with SP1's part, 4,895 times serving it on the same machine in 32-bit floats the benchmark's way and 4,821 times the benchmark's asserted serving time (derived; one proof, the ladder's top rung not run); 0.984 times M32's run through the controls' ratio; VERIFIED on the laptop, and the draft release `v0.2.0` names the proof; 0.549 GPU-hours | [M34](research/runs/M34-h200.md) |
| M35 | 4 | 15 Dec 2026 (UTC) | GPT-2 124M's session of five requests on one rented H200 through the inference-proofs benchmark's harness and an adapter on a fork, with M33's program: 74.054 s of proving a reply, set-up included, 5,364 times the benchmark's asserted serving time and 5,581 times serving on the same machine in 32-bit floats (derived; one session); the x86-64-v3 and x86-64-v4 builds gave one tensor proof; VERIFIED, the controls refused; 0.728 GPU-hours | [M35](research/runs/M35-h200.md) |
| M36 | 4 | 16 and 17 Dec 2026 (UTC) | The Merkle trees and GPT-2 124M's witness on the card, the tensor proofs M35's byte for byte: M35's five requests in one session on one rented H200 in 52.373 s a reply, 72.969 s without the two switches on the same machine; 3,794 times the benchmark's asserted serving time and 3,869 times serving on the same machine in 32-bit floats (derived; one session each way, not through the benchmark's harness); VERIFIED on the laptop; 1.894 GPU-hours with the L40S's checks | [M36](research/runs/M36-h200.md), [the L40S](research/runs/M36-card.md) |
| M37 | 4 | 18 Dec 2026 | The request's columns laid out block by block, the exceptions and the counts last, with RMSNorm's quotient held by form, the program recorded again: GPT-2 124M's full request in 222 columns where it took 211, n unchanged, its guest's gas 0.33 % above M33's run (derived); at 16 + 16 tokens the guests of GPT-2 124M, Gemma 3 270M and Llama 3.2 1B 0.98 %, 0.69 % and 0.17 % above the quotient's change alone, and GPT-2 124M's request proved in 75.718 s where M33's build took 49.187 s (medians of three); the tamper cases refused; the exit test passed; M34's proof refused by the verifier of `main` and VERIFIED at the tag | [M37](research/runs/M37-layout.md), [the exit test](research/runs/M37-general.md) |
| M38 | 4 | 18 Dec 2026 (UTC) | The card's memory by form, and N of GPT-2 124M's blocks held, behind the switch `CARD_MEMORY`, the tensor proofs the same bytes: on one rented H200 M35's five requests in a session took 58.676 s a reply with every block held and 61.753 s with 2 blocks, 53.712 s with M36's switches on the same machine, for an engine's peak of 26,368 MB and 19,795 MB where it was 36,884 MB (measured; one session each way); VERIFIED on the laptop; 1.188 GPU-hours on two machines | [M38](research/runs/M38-h200.md), [the census](research/runs/M38-census.md) |

Stage 4 has twenty-four milestones: on the laptop M14, a costing made before anything of it was built, M15, the first
slice of build B, built and verified, M17, one block of GPT-2 124M with build B, M18, a whole request of 16 + 16
tokens with build B, M19, GPT-2 124M's full request with build B, and M24, a lighter verifier of that request in
SP1's guest; on two rented cards M16, build B's passes
timed; on one rented L40S M20 and on one rented H200 M21, GPT-2 124M's full request with build B, its prover's
passes on the card; and on one rented L40S M22, where that request's time goes, and M23, the largest of the CPUs'
work moved onto the card; on one rented H200 M25, that request proved and GPT-2 124M served on one machine; and on
one rented L40S and one rented H200 each, M26 and M27, the work that request leaves to the CPUs made shorter; and on
the laptop M28, one prover for many models: a library of operations, a model's description and one guest program
for every model, M29, Gemma 3 270M through that library, and M30, Llama 3.2 1B through it; and on one rented H200
M32, the full requests of the three models with one program, each model served on the same machine; and on the laptop
M33, every challenge drawn from three words a coordinate, with proofs of work of 16 bits; and on one rented H200
M34, GPT-2 124M's full request with that program, served on the same machine in 32-bit floats, and M35, a session of
five such requests through the benchmark's harness; and on one rented L40S and one rented H200 M36, the Merkle trees
and GPT-2 124M's witness moved onto the card; and on a rented machine's CPUs M31, Llama 3.1 8B through the library;
and on the laptop M37, the request's columns laid out block by block, the program recorded again; and on one rented
H200 M38, a request held in less of the card's memory, the proof the same bytes
([`plan/ROADMAP.md`](plan/ROADMAP.md)).
