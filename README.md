# zkvm-inference

Research project. The question: **can a general-purpose zkVM prove language-model inference at a useful cost,
so that a new model or a new architecture needs no new prover?**

Status, 24 Nov 2026: research notes, a cost model, draft specifications, a build plan, and the seven
milestones of the build plan, M0 to M6, all passed, and after them milestones M7 and M8. There is a command that makes a proof and a verifier for
it. What they have proved of GPT-2 is three requests on the integer GPT-2 124M, one proof of each, with SP1's
CUDA prover on a rented NVIDIA L40S, verified on a laptop: 16 prompt and 16 reply tokens, 64 of each, and the
full request of the yardstick, 512 + 512 tokens, in 6358.076 s of proving (measured, one run; milestone M6). A
cheaper program of the same integer model, that of milestone M7, was then proved on the same hardware: the full
request in 4673.533 s (measured, one run; milestone M8).
No security claim is made for anything here. The time to serve GPT-2 124M was measured after M6, with vLLM on
one L40S, the model of card of the proofs: proving the full request took 2.05 x 10^5 times the GPU-seconds of
serving one reply at full load, one L40S against one L40S, and with the program of M7 1.51 x 10^5 times (derived;
"Serving GPT-2 124M" and "Milestone M8" below). The first build is decided: design 2 below, on GPT-2 124M, in SP1.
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
on the full request and 0.852 times on 16 + 16 tokens (derived; "Milestone M8" below). Every number carries a grade (see "How numbers are graded").

## Why

Today's fastest proofs of inference are hand-built for one model family. A zkVM proves any program, so a
model would be "just a program": new architecture, same prover. The price is cost. This project measures
that price, finds where it comes from, and looks for the smallest change that makes it bearable.

The yardstick is the "cost vs serving" multiple of the public inference-proofs benchmark
(https://inferenceproofs.ai/checks): GPU-seconds to prove one reply (512 prompt and 512 reply tokens, greedy)
over GPU-seconds to serve it.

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

## Repository map

```
README.md        this file
CLAUDE.md        rules for AI coding sessions in this repository
docs/            00 question and yardstick, 01 baseline, 02 designs, 03 prior art,
                 04 choice of zkVM, 05 open questions, 06 sources, FAQ, explainer.html;
                 docs/README.md is the research map: start there
specs/           draft specifications (what a proof states; the checked matmul; the integer GPT-2)
plan/            roadmap, decisions, architecture and build plan of the first prover, earlier candidate
                 directions, prompts for the research and build sessions,
                 checklist before going public
model/           the cost model: model.py (baseline), designs.py (design estimates), kernels/ (RISC-V loops),
                 m0_sp1.py (figures derived from the M0 run), m1_products.py (matrix products, weights
                 file and largest values of the integer GPT-2), m1_runs.py (figures derived from the M1
                 run), m2_guest.py (figures derived from the M2 run of the plain guest), m3_checked.py
                 (figures derived from the M3 runs of the checked guest; designs.py reads its rates
                 from there), m3_bounds.py (bounds of the sums inside the check), guest_loops.py (the
                 inner loops of the built guest, and where its code lies), m4_tamper.py (figures
                 derived from the tamper cases of M4), m5_proof.py (figures derived from proofs), serving.py
                 (the time to serve GPT-2 124M, and the multiple of serving cost of each proof), m7_guest.py
                 (cycles and prover gas of every step of M7)
convert/         milestone M1, Python: converter from the published GPT-2 weights to the integer weights
                 file, NumPy reference of the integer forward pass, float reference, fidelity report;
                 since M3 also the check of the matrix products a second time in Python, as a test oracle
crates/          Rust (see crates/README.md). Milestone M1: model (the integer forward pass, no_std) and
                 host (native command). Milestone M2: claim (what a run is about, as bytes), guest (the
                 SP1 program, mode plain) and sp1 (runs the guest in SP1's executor). Milestone M3: check
                 (the check of the matrix products: field, challenges, hints) and mode checked of the
                 guest. Milestone M4: the tamper cases, in host and sp1; the guest is unchanged.
                 Milestone M5: the command prove, in sp1, and verifier (verifies a proof; no weights).
                 Part B of M5 changed no program, only what one line about a mock says;
                 milestone M6 changed no program, only one doc comment in host. Milestone M7: a new
                 program (the digests by SP1's Poseidon2, in check and sp1; the code outside the
                 products tuned, in model); the native commands check, tamper and sweep moved from
                 host to sp1.
                 Cargo.toml and Cargo.lock at the top level are the workspace of model, claim,
                 check and host; guest, sp1 and verifier are workspaces of their own
tests/           data for the tests of the integer GPT-2 and of the check: the prompt set, test vectors,
                 small synthetic models, recorded digests (since M7 also vectors/digests.txt, the digests
                 of the hints that crates/sp1 writes), the requests of the M2, M3 and M4 runs; and
                 m5/, the tests of the scripts of M5, and serving/, those of model/serving.py (see
                 tests/README.md)
spike/m0/        milestone M0: throwaway SP1 guest and host programs for the toolchain spike
scripts/         test-all.sh runs every test; m0-exit-test.sh, m1-exit-test.sh, m2-exit-test.sh,
                 m3-exit-test.sh, m4-exit-test.sh, m5-exit-test.sh (part A of M5) and m7-exit-test.sh are
                 the exit tests of the milestones; m7-runs.sh and m7-keccak.sh made the runs of M7;
                 m1-setup.sh makes the Python environment, downloads GPT-2 and converts
                 it; m0-extra-runs.sh, m2-extra-runs.sh and m3-extra-runs.sh make further runs beside an
                 exit test; m5-guard.sh runs a command with a limit on time and memory; m5-bundle.sh,
                 m5-gpu-setup.sh and m5-gpu-run.sh are for the rented GPU machine, and m5-gpu-verify.sh
                 verifies here a proof that was made there (part B of M5 and M6); serve-gpt2.py and
                 serve-gpt2-gpu.sh measure the time to serve GPT-2 124M on a GPU machine; install-protoc.sh
research/        log of what was done, evidence files with quotes from primary sources, and runs/,
                 the transcripts of milestone exit tests and of the serving run
attachments/     local copies of fetched pages and the downloaded GPT-2 files; not tracked (see
                 attachments/README.md)
out/             what the converter and the exit tests write, the integer weights file, the hints of mode
                 checked, the proofs and the bundle for the GPU machine included; not tracked. The tamper
                 tests write no changed weights or hints to disk: they make them in memory
```

## Set up

The cost model needs only Python 3. The SP1 spike and the integer GPT-2 need more; everything installs
without `sudo`.

| Need | For | How |
|---|---|---|
| Python 3 | the cost model | any recent version; the scripts use only the standard library |
| Rust, with `rustup` | all Rust code | https://rustup.rs ; SP1 6.10.0 needs Rust 1.91.1 or newer |
| SP1 toolchain 6.10.0 | `spike/m0`; the guest of `crates/guest` and `crates/sp1`, which runs and proves it. Not for `crates/verifier` | `curl -L https://sp1up.succinct.xyz \| bash`, then `sp1up --version v6.10.0` |
| `protoc` | building SP1's crates, for `spike/m0` and for `crates/sp1` | `scripts/install-protoc.sh`, or any `protoc` on your `PATH` |
| `uv` | the Python environment of `convert/` | https://docs.astral.sh/uv/getting-started/installation/ |
| Python environment, GPT-2 124M, the integer weights file | the integer GPT-2 | `scripts/m1-setup.sh`; with `--env-only` it makes the environment with NumPy alone, which is enough for `scripts/test-all.sh --quick` |

What the SP1 installer does, as read before running it (details in `research/evidence/sp1-findings.md`,
section H2): the first command puts the `sp1up` script in `~/.sp1/bin` and adds that folder to your shell
profile, which a shell that does not read the profile will not see: the scripts of this repository add
the folder themselves (`scripts/env.sh`), and for commands typed by hand in such a shell
`source scripts/env.sh` does the same; `sp1up` downloads `cargo-prove` (49 MB on disk) and a Rust toolchain with the RISC-V target (1.0 GB,
linked into `rustup` as `succinct`). 1.3 GB under `~/.sp1` in all. Read the scripts yourself before piping
them into a shell. `scripts/install-protoc.sh` downloads `protoc` 29.4 (8.4 MB unpacked) from the protobuf
project's release page into `.tools/` inside this checkout and checks its SHA-256. The sizes were measured
on the development machine (`research/runs/M0-exit-test.md`, section 2); all but the first are as `du`
prints them, in powers of 1024.

What `scripts/m1-setup.sh` does (it says so at its top; read it first). It has `uv` build `convert/.venv`
from `convert/uv.lock`: NumPy, and for the float reference PyTorch, transformers and safetensors, 780M in
all as `du` prints it. It downloads GPT-2 124M from Hugging Face (`openai-community/gpt2`, at a pinned
revision) into the ignored `attachments/raw/gpt2/`: `model.safetensors`, 548,105,171 bytes, `config.json`
and the tokenizer files, anonymously, each checked against a SHA-256 written in the script. Then it
converts the weights into `out/gpt2-int.bin`, 128,057,104 bytes, also ignored. In the recorded run it took
64 s, download included (`research/runs/M1-exit-test.md`, section 1; all measured there). `uv` keeps the
packages it downloads in its own cache outside the checkout.

GPT-2 is released by OpenAI under its "Modified MIT License"
(https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE). What this
repository tracks of it, and what it does not:

| | |
|---|---|
| Not tracked | GPT-2's weights; its vocabulary files; the integer weights file the converter makes from the weights; the output of the float reference; the hints of mode checked, which are the results of the model's matrix products; the proofs of GPT-2 124M of milestones M5 and M6 and the files of the GPU machine, which are kept outside git |
| Tracked: SHA-256 digests | of the downloaded files (`scripts/m1-setup.sh`); of the integer weights file, and of the converted model's logits and top tokens on the 20 prompts and on the 1,024-token sequence (`tests/expected/`, and the transcripts); of its logits on the request of the M2 exit test (`research/runs/M2-exit-test.md`); of its logits and of its hints on the requests of milestone M3, with the seeds derived from them (`research/runs/M3-exit-test.md`); of its hints on the request of milestone M4 (`research/runs/M4-exit-test.md`); of the proofs of milestone M5, of the hints they were made with and of the logits (`research/runs/M5-exit-test.md`, part B); of the proof of milestone M6, of the other files of its run, of its hints, of its logits and of the bundle it was made from (`research/runs/M6-exit-test.md`) |
| Tracked: reply token ids | the greedy replies of 16 tokens that the converted GPT-2 124M wrote to the 20 prompts, as token ids (`tests/expected/gpt2-int.greedy.txt`), its greedy reply of 16 tokens to the first 16 tokens of the first prompt (`tests/requests/gpt2-16x16.txt`), and its greedy reply of 512 tokens to the first 512 tokens of the 1,024-token sequence (`tests/requests/gpt2-512x512.txt`). The transcript of milestone M5, part B, has the 16 + 16 request a second time, as the public values of the proof in hexadecimal, and in the same way the request of 64 + 64 tokens: the first 64 tokens of the 1,024-token sequence and the model's greedy reply of 64 tokens to them, which no request file here has. The transcript of milestone M6 has the request of 512 + 512 tokens a second time, as the public values of its proof in hexadecimal. This is content created with GPT-2 |
| Tracked: token ids of this repository's own text | what GPT-2's tokenizer gives for the prompts and the calibration text, both written here (`tests/prompts/`, `convert/calibration/`, and the prompts of the two files in `tests/requests/`) |
| Tracked: counts | what the transcripts report about runs of the model, such as the agreeing positions of the fidelity report (`research/runs/M1-exit-test.md`) and the cycle counts of the guest and the number of attention weights that were zero (`research/runs/M2-exit-test.md`, `research/runs/M3-exit-test.md`) |
| Tracked: single token ids of the model | in the transcript of the tamper tests, the token the converted GPT-2 124M would write first to a prompt with one changed token, and the changed token ids themselves (`research/runs/M4-exit-test.md`). The first is content created with GPT-2, like the replies above |

The converter uses floating point, so another machine may write a weights file that differs from the
recorded one in a few integers; the tests then still compare the two implementations on that file
(`specs/SPEC-0003-integer-gpt2.md`, section 8).

No GPU, Docker or account is needed. Tested on arm64 macOS only; on Linux the PyTorch package is much
larger, which was not tried.

### Set up, M5

**On this machine** nothing more is needed for part A. To make a small proof and verify it by hand, after
the builds of `scripts/m5-exit-test.sh`:

```
mkdir -p out/m5
target/release/intgpt2 make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m5/synth-c-4x5.txt
target/release/intgpt2 witness --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --out out/m5/hints-synth-c-4x5.bin
export SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1
export SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1
scripts/m5-guard.sh 1200 17 crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-synth-c-4x5.bin --proof out/m5/synth-c.proof
crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
```

The variables give SP1 one worker of each kind, as in the recorded run, to keep the memory down; what SP1's
defaults take was not recorded. `scripts/m5-guard.sh` stops a command past a time (here 1,200 s) or a size of
resident memory (here 17 GiB).

**For the rented GPU machine** (part B; renting one needs the owner's go-ahead with a stated cost first) there
are three scripts. None of them contacts a provider; renting the machine, copying the files to it and
destroying it afterwards is not done by them. They ran there on 22 Nov 2026, as
`research/runs/M5-exit-test.md`, part B, records: the set-up, then a run of the smallest proof and the request
of 16 + 16 tokens, and a run of the smallest proof and the request of 64 + 64 tokens; and on 23 Nov 2026, as
`research/runs/M6-exit-test.md` records, the set-up and a run of the smallest proof and the request of
512 + 512 tokens; and on 24 Nov 2026, as `research/runs/M8-exit-test.md` records, with the program of M7, the
set-up and two runs with `--log`: the smallest proof and 16 + 16 tokens, then the smallest proof and 512 + 512.
The last column says what was not tried there.

| Script | What it does | Needs | What was not tried |
|---|---|---|---|
| `scripts/m5-bundle.sh [16x16] [64x64] [512x512]`, here | packs `git archive HEAD`, the integer weights file, the guest program file, the requests with their hints and a `SHA256SUMS` into `out/m5/m5-bundle.tar`; no `.git`, no owner names, nothing secret. The weights file and the hints are derived from GPT-2 and are not published: the bundle is for the machine the owner rents | `scripts/m1-setup.sh`, a build of `crates/sp1`, no uncommitted changes | nothing: for the runs on the GPU machine it packed the requests of 16 + 16 and 64 + 64 tokens, and for that of M6 the request of 512 + 512 tokens alone (a tar of 915,578,880 bytes, made again from its commit with the same SHA-256; `research/runs/M6-exit-test.md`); here all three at once (a tar of 995,532,800 bytes in 10.53 s, checksums OK; measured, part B, section B6) |
| `scripts/m5-gpu-setup.sh FOLDER`, on the machine, from the unpacked bundle | prints `nvidia-smi`, `uname` and `lscpu`; refuses a GeForce or Titan card, less than 24,000 MiB, a CUDA version below 12.8, or less than 4 GiB of `/dev/shm` (start the container with a larger one: `--shm-size`); installs apt packages, Rust 1.99.0 and `protoc`; fetches SP1's GPU server and, if missing, NVIDIA's CUDA runtime library, each checked by SHA-256; builds `crates/sp1` with the feature `cuda` around the guest file of the bundle, and `crates/verifier`; requires the program and its verifying key, computed there, to be the recorded ones | Ubuntu 22.04 or 24.04 on x86-64, root inside the container, an NVIDIA driver, network, about 20 GB of disk (an estimate) | Ubuntu 22.04; another card than an L40S, of which the decisions were tried on made-up `nvidia-smi` output; a system with `rustup` or `libcudart.so.12` already there |
| `scripts/m5-gpu-run.sh [16x16 or 64x64 or 512x512 or smallest] [--cap-hours H] [--foreground] [--log]`, on the machine | goes to the background with `nohup`; makes the smallest proof (the checked guest on `synth-c`), then the proof of the request, with SP1's CUDA prover; a proof that fails within two minutes is tried again, up to three times in all, with a GPU server started beforehand; verifies each with `intgpt2-verify` on the same machine, against the model commitment the repository records; stops everything after H hours (3 by default); samples GPU memory and the resident memory of the GPU server every 5 seconds into a file; ends with a `SAMPLES` and a `RESULT prove` line for each proof. Its files carry the time of the start, so a later run overwrites none | `scripts/m5-gpu-setup.sh` | with the CUDA prover: a second try with a GPU server started beforehand, because each proof was made at the first; the time cap, a refused proof and `--log`. The request of 512 + 512 tokens ran there at M6, inside the cap of 3 hours. The second try, the cap and a refused proof were tried here with stand-ins (`tests/m5/test_scripts.py`) |

```
# here
scripts/m5-bundle.sh
# on the rented GPU machine, with m5-bundle.tar copied to it
tar xf m5-bundle.tar && cd m5-bundle && sha256sum -c SHA256SUMS
tar xf repo.tar && cd zkvm-inference
scripts/m5-gpu-setup.sh .. 2>&1 | tee ../m5-gpu-setup.txt
scripts/m5-gpu-run.sh                  # prints the name of its log; follow it with tail -f
# copy out/m5/gpu-* and m5-gpu-setup.txt off the machine before it is destroyed
# here, with a proof that was copied off (needs Rust and Python 3 only)
scripts/m5-gpu-verify.sh out/m5/gpu/gpu-16x16-TIME.proof
python3 -I model/m5_proof.py out/m5/gpu/gpu-run-16x16-TIME.log out/m5/gpu/gpu-16x16-TIME.samples.csv
```

The last two commands need the files of a run on a GPU machine, which are not tracked: the recorded proof of
16 + 16 tokens has 1,272,787 bytes and the SHA-256 `f344aeb4...d8bf`, the one of 64 + 64 tokens 1,273,171
bytes and `deb1b758...296c` (both in full in `research/runs/M5-exit-test.md`, part B), the one of 512 + 512
tokens of milestone M6 1,276,755 bytes and `00c8c139...8aa6` (in full, with the other nine files of that run,
in `research/runs/M6-exit-test.md`), and they are kept outside git. To verify the second, its request has to be made first and given as second argument; section B9
there has the commands. The logs and the tables of samples of the two runs are in the transcript, so
`python3 -I model/m5_proof.py` without arguments derives the same figures.

## Run the tests

```
scripts/test-all.sh            # every test in the repository
scripts/test-all.sh --quick    # the same without the full-size M0 runs and without the M1, M2, M3, M4, M5 and M7 exit tests
scripts/m0-exit-test.sh        # the exit test of milestone M0 on its own
scripts/m1-exit-test.sh        # the exit test of milestone M1 on its own
scripts/m2-exit-test.sh        # the exit test of milestone M2 on its own
scripts/m3-exit-test.sh        # the exit test of milestone M3 on its own
scripts/m4-exit-test.sh        # the exit test of milestone M4 on its own
scripts/m5-exit-test.sh        # the exit test of part A of milestone M5 on its own; nothing may be uncommitted
scripts/m7-exit-test.sh        # the exit test of milestone M7 on its own: both requests with the program of M7, and mode plain
scripts/m5-gpu-verify.sh PROOF # part B of milestone M5: verifies a proof made on a GPU machine, and refuses changed copies
M5_CHANGED=out/m6/gpu-changed scripts/m5-gpu-verify.sh out/m6/gpu/gpu-512x512-20261123T111732Z.proof tests/requests/gpt2-512x512.txt
                               # the exit test of milestone M6, on this machine: the proof of 512 + 512 tokens
```

Since milestone M7 the verifier is that of the program of M7, and it refuses the proofs of M5 and M6, which are of
the program of M3, for their key (`REFUSED program`; `research/runs/M7-exit-test.md`, section 4). The proofs of
M8 are of the program of M7 and verify with it (`research/runs/M8-exit-test.md`, section 6). Their exit tests
pass at the commits of their records, not on the branch of M7; `--quick` of `scripts/test-all.sh` also skips
the exit test of M7.

From a clean checkout, with the tools of "Set up" installed, the exit test of part A of M5 needs three
commands: `scripts/install-protoc.sh` (unless `protoc` is on your `PATH`), `scripts/m1-setup.sh` and
`scripts/m5-exit-test.sh`. The M4, M3 and M2 exit tests need the same first two and
`scripts/m4-exit-test.sh`, `scripts/m3-exit-test.sh` or `scripts/m2-exit-test.sh`.
`scripts/m3-extra-runs.sh` makes the longer runs of milestone M3, up to the request of 512 + 512 tokens;
it is not a test and takes about 11 minutes and 12 GB of memory (measured: 653 s, and a peak memory
footprint of 11.98 GB for its largest run; `research/runs/M3-exit-test.md`, section 4).

`test-all.sh` runs the cost-model scripts, the kernel test in `model/kernels`, the field-arithmetic unit
tests and the host-side checks of `spike/m0` (guest results against native values at small sizes); then the
tests of the integer GPT-2 that need no download: the NumPy reference and the Rust crates against test
vectors for each primitive and against three small synthetic models, on every logit, the encoding of a
claim and the native reference of a request, the check of the matrix products against vectors made with
Python integers and on the synthetic models, in Rust and a second time in Python, the native side of
the tamper cases with a sweep over every hint of a request on each synthetic model, and a check that
`crates/model` and `crates/check` have no floating point and compile for SP1's guest target; then the
guest in SP1's executor, in mode plain and in mode checked, against the native forward pass on the
synthetic models, with the claims and the hints it must refuse, the tamper cases, each refused for
its reason, a check that the guest program holds no path of the machine it was built on and is the one
the verifier accepts proofs of, and the command that proves, with SP1's mock prover; then the verifier on
files that are no proofs and on forged ones, and the scripts and the model script of M5 on made-up input;
then the M0 exit test at full size (100 MB of input, one million field products), the M1 exit test on
GPT-2 124M, the M2 exit test, which runs GPT-2 124M inside the guest in mode plain, the M3 exit test,
which runs it in mode checked, the M4 exit test, which runs the tamper cases on it, and the exit test of
part A of M5, which makes real proofs of a synthetic model and the bundle for the GPU machine. A passing
run ends with `ALL TESTS PASSED`; the exit tests alone end with `M0 EXIT TEST PASSED`, `M1 EXIT TEST
PASSED`, `M2 EXIT TEST PASSED`, `M3 EXIT TEST PASSED`, `M4 EXIT TEST PASSED` and `M5 EXIT TEST, PART A,
PASSED`.

`--quick` needs `scripts/m1-setup.sh --env-only` first; the full run, `m1-exit-test.sh`,
`m2-exit-test.sh`, `m3-exit-test.sh`, `m4-exit-test.sh` and `m5-exit-test.sh` need `scripts/m1-setup.sh`.
The full run and `m5-exit-test.sh` also need a tree without uncommitted changes. The M1 exit test compares
the two implementations on the 20 prompts, on greedy replies and on a sequence of 1,024 tokens, makes the
float reference in PyTorch, prints the fidelity report, and measures the first attempt of the milestone
again. The M2 exit test runs the
guest's tests on the synthetic models, makes the request of 16 + 16 tokens from the weights file, runs
the native reference and then the guest in SP1's executor, compares the two, and prints the figures
derived from the run. The guest run is the slow part: 245.79 s in the recorded run, with a peak memory
footprint of 5.30 GB (measured, one run; `research/runs/M2-exit-test.md`, section 2). The M3 exit test
runs the tests of the check natively and in the guest, makes the same request, writes its hints with the
native witness, runs the check natively and then the guest in mode checked, compares what the guest
commits with the native values, and prints the figures derived from the run. Its guest run took 37.97 s
in the recorded run, with a peak memory footprint of 5.69 GB (measured, one run;
`research/runs/M3-exit-test.md`, section 2). The M4 exit test runs the tamper tests on the synthetic
models, natively and in the guest, sweeps every hint of a request on each of them natively, makes the
same request of 16 + 16 tokens, runs the 29 tamper cases on it natively, which takes seconds, and then
in the guest, cheapest first, and prints one line per case and the figures derived from them. The
command that runs the 29 cases in the guest is the slow part: 670.36 s in the recorded run, with a peak
memory footprint of 5.57 GB (measured, one run; `research/runs/M4-exit-test.md`, section 2; the GB
derived, `python3 -I model/m4_tamper.py`). Each of them is made with SP1's gas estimation on, because the
executor reports the exit code of a guest only then. The exit test of part A of M5 builds the verifier, the
prover and the trivial guest of M0, runs the tests that need no proof, makes three real compressed proofs and
one core proof with SP1's CPU prover, one at a time under `scripts/m5-guard.sh`, runs the verifier on 15 cases
and its tests on real proofs, and tries the scripts for the GPU machine: the bundle, a build of the prover from
it, and a whole run, with another proof, with the CPU prover and a stand-in for `nvidia-smi`. The four timed
commands that prove took 23.78 to 46.84 s in the recorded run (measured; `research/runs/M5-exit-test.md`, part
A, section 2).

`scripts/m5-gpu-verify.sh PROOF` is part B of M5 as far as this machine goes. It needs a proof that was
copied off a GPU machine, so `test-all.sh` does not run it; step 9 runs it with a stand-in for the verifier.
It builds `crates/verifier`, which took 19.63 s in the recorded run, and verifies the proof and 10 changed
cases, which takes seconds (measured; `research/runs/M5-exit-test.md`, part B, section B4).

The exit test of milestone M6 on this machine is the same script on the proof of 512 + 512 tokens: it must
print `VERIFIED` and refuse the 10 changed cases, ending with `M5 GPU PROOF VERIFIED, 10 CHANGED CASES
REFUSED`. From a clean checkout it needs Rust and Python 3, and the ten files of the GPU machine copied into
`out/m6/gpu`, which are not tracked: their names and SHA-256 are in `research/runs/M6-exit-test.md`, section
1, and the commands that verify the proof in its section 5. `M5_CHANGED` puts the changed copies in
`out/m6/gpu-changed`. The build of the verifier took 21.83 s in the recorded run, the rest seconds (measured,
section 5 there). Then
`python3 -I model/m5_proof.py --m6` prints the figures derived from the record. The proof itself cannot be
made again without a rented GPU machine and the owner's go-ahead ("Set up, M5").

The exit test of milestone M8 on this machine is the same script on each of its two proofs, with the files of
the GPU machine in `out/m8/gpu` (their names and SHA-256: `research/runs/M8-exit-test.md`, section 1; the
commands: its section 6). Then `python3 -I model/m5_proof.py --m8` and `python3 -I model/serving.py --proofs
research/runs/M8-exit-test.md` print the figures derived from the record.

Measured on an Apple M4 Pro with 24 GB of memory, in fresh clones, one run each
(`research/runs/M5-exit-test.md`, part A, sections 2, 4 and 6; the memory figures in GB are derived,
`python3 -I model/m5_proof.py`). Part B of M5 added tests to `--quick`; with them it took 196.69 s in a clone
of which a part had been built before (measured; part B, section B6). The rows of `--quick` below are those of
part A:

| Run | Wall time | Largest process, resident memory |
|---|---|---|
| `scripts/test-all.sh --quick`, first run in a fresh clone; also compiles the SP1 SDK, twice | 282.65 s | 3.41 GB |
| `scripts/test-all.sh --quick`, once built | 90.52 s | 2.53 GB |
| `scripts/m5-exit-test.sh`, first run in a fresh clone; also compiles the SP1 SDK three times: for `crates/sp1`, for `spike/m0`, and with the feature `cuda` from the unpacked bundle | 550.64 s | 11.02 GB |
| `scripts/m4-exit-test.sh`, first run in a fresh clone, as recorded at milestone M4 (`research/runs/M4-exit-test.md`, section 2); also compiles the SP1 SDK for `crates/sp1` | 814.34 s | 6.79 GB |
| `scripts/test-all.sh`, once built; inside it the M0 exit test printed 36 s for itself, the M1 exit test 118 s, the M2 exit test 270 s, the M3 exit test 66 s, the M4 exit test 755 s and the exit test of part A of M5 373 s | 1706.71 s | 10.84 GB |
| `scripts/test-all.sh`, at milestone M6, in a fresh clone in which the set-up and the builds of `research/runs/M6-exit-test.md`, sections 5 and 6, had run first; inside it the M0 exit test printed 36 s, the M1 exit test 118 s, the M2 exit test 267 s, the M3 exit test 66 s, the M4 exit test 757 s and the exit test of part A of M5 374 s | 1838.18 s | 10.73 GB |
| `scripts/m3-extra-runs.sh`, once built, as recorded at milestone M3 (`research/runs/M3-exit-test.md`, section 4); its largest run is the request of 512 + 512 tokens in mode checked | 653 s | 8.43 GB, with a peak memory footprint of 11.98 GB |

`--quick` skips the last six steps of the suite: the full-size M0 runs and the M1, M2, M3, M4 and M5 exit
tests. It takes 90.52 s once built where it took 45.43 s at milestone M4 and 16.06 s at milestone M3 (all
measured): the tests of the scripts of M5 wait for stand-ins of a proof on purpose, and one of them takes more
than 1 GiB of memory on purpose, to see it stopped. The first runs had the crates and Python packages already
downloaded. In the full run the largest process by resident memory is a command of the M5 exit test that
makes a proof, 10.84 GB; the command that runs the 29 tamper cases had 6.88 GB. The peak memory footprints,
which also count compressed pages, were 4.84 GB for the plain run of the M2 exit test, 5.65 GB for the
checked run of the M3 exit test, 5.31 GB for the tamper cases of the M4 exit test, and 13.67 GB for the
compressed proof of the M5 exit test. These are single runs: the same guest run differed by several percent
between recordings (5.30 GB and 5.12 GB for the M2 run at milestone M2), and the resident memory of the same
proof by more (7.35 GB and 10.34 GB in section 2 of that file), because the system compresses pages. A
checkout that has run the suite holds 1.6G of build output under `crates/sp1`, 408M under `crates/verifier`,
189M under `crates/guest`, 162M under `target` and 1.6G under `spike/m0`, and 309M under `out/m5`, as `du`
prints them (section 4 of that file); `scripts/m3-extra-runs.sh` adds 1.1G of hints under `out/m3`
(measured at milestone M3). The run times of the suite as it was at milestones M0 to M4 are in their
transcripts. Since milestone M3 the M2 exit test runs the guest of M3 in mode plain, which takes
24,116,716,849 cycles for its request where the guest of M2 took 24,147,804,228 (both measured). Since
milestone M4 the M2 and M3 exit tests also run the tamper tests on the synthetic models, and since milestone
M5 the tests of the command that proves, as part of the tests of `crates/sp1`.

## Reproduce the numbers

```
python3 -I model/model.py      # operation counts, cycles, per-zkVM multiples (docs/01)
python3 -I model/designs.py    # design 2 to 4 estimates and the GPT-2 sizing (docs/02)
python3 -I model/m0_sp1.py     # per-byte costs, memory rows and projections from the M0 run (docs/05)
python3 -I model/m1_products.py  # products, weights file, largest values of the integer GPT-2 (SPEC-0003)
python3 -I model/m1_runs.py    # percentages, run times and memory from the M1 run (docs/05)
python3 -I model/m2_guest.py   # cycles per multiply-add, where the cycles go, the projection, from the M2 run (docs/01, docs/05)
python3 -I model/m3_checked.py # cycles per multiply-accumulate of the check and per other value, where the cycles go, from the M3 runs (docs/02, docs/05)
python3 -I model/m3_bounds.py  # the bounds of the sums inside the check (SPEC-0002, section 7)
python3 -I model/m4_tamper.py  # the tamper cases of M4: counts, how far the guest ran before it stopped, the sweeps (docs/05)
python3 -I model/m5_proof.py   # the proofs of M5: times, memory, rates; projections from the GPU proofs of GPT-2 (docs/02, docs/05)
python3 -I model/m5_proof.py --m6  # the proof of 512 + 512 tokens of M6 beside what the proofs of M5 project for it (docs/01, docs/02, docs/05)
python3 -I model/m5_proof.py --m8  # the proofs of the program of M7 beside those of M3, the CPU samples, SP1's lines, the throttling (docs/01, docs/02, docs/05)
python3 -I model/serving.py    # the time to serve GPT-2 124M, and proving over serving for each proof (docs/01, docs/02, docs/05)
python3 -I model/serving.py --proofs research/runs/M8-exit-test.md  # the same for the proofs of M8 (docs/01, docs/02, docs/05)
python3 -I model/guest_loops.py  # the inner loops of the guest, read from its disassembly; needs the guest built
```

`m1_runs.py` takes its inputs from the recorded run, `research/runs/M1-exit-test.md`; the M1 exit test also
calls it on its own output, so a run of `scripts/m1-exit-test.sh` ends with the figures derived from that
run. To measure the fidelity yourself: `scripts/m1-setup.sh`, then `scripts/m1-exit-test.sh`.

`m2_guest.py` works the same way with `research/runs/M2-exit-test.md` and `scripts/m2-exit-test.sh`. Its
counts of multiply-adds and of nonlinear values come from `model/designs.py`, and
`python3 -I model/m2_guest.py --estimate 16 16` prints the estimate that was made before the guest was
first run on GPT-2. To measure the cycles yourself: `scripts/m1-setup.sh`, then `scripts/m2-exit-test.sh`.

`m3_checked.py` works the same way with `research/runs/M3-exit-test.md` and `scripts/m3-exit-test.sh`, and
`python3 -I model/m3_checked.py --project` prints the request of 512 + 512 tokens as projected from the
run of 16 + 16. `designs.py` no longer holds guesses for the cost of the check, of the hints and of the
other values of GPT-2: it reads the measured rates from the same recorded run, through `m3_checked.py`,
and `python3 -I model/designs.py FILE` takes them from another run instead. To measure them yourself:
`scripts/m1-setup.sh`, then `scripts/m3-exit-test.sh`, and `scripts/m3-extra-runs.sh` for the full
request.

Cycle counts and prover gas are figures of one guest program, and the prover gas depends on the
addresses its code lies at. Both scripts print a `PROGRAM` line (`crates/sp1/target/release/intgpt2-sp1
program` prints it on its own): the size and the SHA-256 of the file of the guest that was built. If
the line is the one of the record, 204,360 bytes and `8b2b9942...bf06`, in full in
`research/runs/M3-exit-test.md`, section 2, the checkout runs the recorded program. The line was the
same in the three folders of the record, whose paths have different lengths, and so were the cycles
and the gas (measured). No other machine was tried (`crates/README.md`, "The guest program and the
folder of the checkout").

`m4_tamper.py` works the same way with `research/runs/M4-exit-test.md` and `scripts/m4-exit-test.sh`,
and `python3 -I model/m4_tamper.py --control` compares the control of the tamper cases with the run of
milestone M3 on the same request. To run the tamper cases yourself: `scripts/m1-setup.sh`, then
`scripts/m4-exit-test.sh`; `intgpt2-sp1 tamper --only NAME` runs single cases (`crates/README.md`,
"Tamper tests").

`m5_proof.py` works the same way with `research/runs/M5-exit-test.md` and `scripts/m5-exit-test.sh`, and
reads the log of `scripts/m5-gpu-run.sh` and its tables of samples as well. From the CPU proofs of a
synthetic model it projects nothing; from each request of GPT-2 124M proved on the GPU in part B it projects
the larger ones of 64 + 64 and 512 + 512 tokens. With `--m6` it reads `research/runs/M6-exit-test.md` instead,
with the proofs of GPT-2 124M of part B of M5 as the starting points of the projections, and puts the measured
proof of 512 + 512 tokens beside them; `--bases FILE` does the same with any file. Without either option it
prints what the record of M5 quotes. To make the CPU proofs yourself: `scripts/m1-setup.sh`, then
`scripts/m5-exit-test.sh`. The GPU proofs need a machine as in "Set up, M5".

`serving.py` reads the recorded serving run, `research/runs/serving-time.md`, and the proving times from the
records of M5 and M6; it takes the log of a run of your own as its argument. To serve GPT-2 124M yourself you
need a Linux machine with an NVIDIA GPU: copy `scripts/serve-gpt2.py` and `scripts/serve-gpt2-gpu.sh` there and
run the second (it says what it needs).

`m0_sp1.py` takes its measured inputs from the recorded run, `research/runs/M0-exit-test.md`. To derive the
same figures from a run of your own: `scripts/m0-exit-test.sh > my-run.txt`, then
`python3 -I model/m0_sp1.py my-run.txt`. `scripts/m0-extra-runs.sh` makes the repeated and larger runs of
section 7 of that file; append its output to `my-run.txt` to get the ranges over them as well.

The instruction counts come from compiled RISC-V loops in `model/kernels/`. To rebuild the assembly (Rust
with the `rust-src` component):

```
cd model/kernels
RUSTC_BOOTSTRAP=1 cargo rustc --lib --release --target riscv64imac-unknown-none-elf -Zbuild-std=core -- --emit asm
cargo test --release           # checks the packed kernel against the plain loop on the host
```

## How numbers are graded

- **measured**: a run with a public method, by a named party, or a count read from source code or compiler
  output at a named commit.
- **derived**: computed here from cited inputs; the arithmetic is in `model/`.
- **projected**: an estimate of something that does not exist yet.
- **asserted**: a project reporting on its own system, including self-reported leaderboard entries.

A derived number is never presented as measured. Vendor figures stay "asserted" until reproduced.

## Where this is going

To understand the research, start at [`docs/README.md`](docs/README.md). To see what is being built and in
what order, read [`plan/ARCHITECTURE.md`](plan/ARCHITECTURE.md) and [`plan/BUILD-PLAN.md`](plan/BUILD-PLAN.md).
[`plan/ROADMAP.md`](plan/ROADMAP.md) has the phases.

## Credit

This work rests on public material from many projects: the inference-proofs benchmark, the zkVM teams (SP1,
OpenVM, RISC Zero, ZisK, ZKsync Airbender, Jolt), the Ethereum Foundation's zkEVM benchmark runs, ethproofs,
the stele and tessera design documents, OpenAI's GPT-2 as hosted by Hugging Face, and the published work
on integer-only inference that the integer scheme draws on. Full list with links and dates: [`docs/06-sources.md`](docs/06-sources.md).

## Licence

Not chosen yet. It will be set before the repository is made public (`plan/PUBLIC-RELEASE-CHECKLIST.md`).
