# Roadmap

**Last reviewed: 14 Dec 2026**, by decision D-027 of that day ([`DECISIONS.md`](DECISIONS.md)): the stages are
numbered anew. The inner-product precompile, stage 3 until that day, is dropped. Build B, the tensor proof that this
project's prover makes outside the zkVM and that a program in SP1 checks
([`../docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md)), is stage 3, done with milestones M33 and M34. Until
14 Dec 2026, build B was "stage 4, option B": the records, and the items and milestones under "Done" below, keep that
numbering. Stage 4 is the next goal, in four items, each with a measurable "done". The same day the maintainer took
D-026: build B states one conjectured bound, on a heuristic basis and with no written argument for its protocol as
composed ([`../SECURITY.md`](../SECURITY.md)). Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2
and Llama 3.1 Community License Agreements; whoever runs `scripts/m10-setup.sh` or `scripts/m30-setup.sh` is bound by
them. The reviews before this one are at the end of this file.

This is a research project. An item is here because of a measured result or an open question, and the order changes
when a result changes what matters. The section "Roadmap" of [`README.md`](../README.md) is a summary of this file and
changes in the same pull request.

## How it is kept

- The stages, below, and three lists: **Now** (stage 4, the goal being worked towards), **Next** (starts when the
  maintainer chooses) and **Later** (not scheduled).
- Every item has a goal, an exit test (what must be recorded for it to be done), a stop rule (when to stop and
  record instead) and a cap in GPU-hours. A cap is a limit, not an estimate; work that would pass it stops and asks
  for a new decision in [`DECISIONS.md`](DECISIONS.md). An item whose stop rule and cap are not set yet has a cap of
  0 GPU-hours until the maintainer sets them.
- An item is done when its result is in a record under [`research/runs/`](../research/runs/), in `docs/` or in
  `specs/`, and logged in [`research/log.md`](../research/log.md). A result that contradicts a document changes the
  document in the same pull request. An estimate has a script under `model/` behind it, or says "not estimated yet".
- Anyone can propose an item through an issue (the template "Milestone proposal"). A dropped item goes to "Dropped"
  with its date and reason.

## The stages

Numbered since 14 Dec 2026 (D-027). One request of 512 + 512 tokens proved alone; a multiple is GPU time to prove
over GPU time to serve.

| Stage | Where it stands |
|---|---|
| **1. The whole model as plain code** in the zkVM | Done, kept as the baseline. One full request of GPT-2 124M would take 46 to 69 hours to prove, 5,380,000x to 7,990,000x serving (projected; never proved) |
| **2. The matrix products checked** inside the zkVM: the first design, the release `v0.1.0` | Done for GPT-2 124M and Gemma 3 270M. From the first proof of the full request to the lowest multiple: GPT-2 124M 205,000x to 80,200x, Gemma 3 270M 120,000x to 111,000x (derived; one proof each, on different machines) |
| **3. The tensor proof** outside the zkVM, with SP1 checking it: build B | Done with milestones M33 and M34, for three models, each on one H200. GPT-2 124M, with the program recorded on 13 Dec 2026: 4,821x over the benchmark's serving time, which is asserted, and 4,895x over serving measured on the same machine in 32-bit floats (M34, [`../research/runs/M34-h200.md`](../research/runs/M34-h200.md)); from its first proof on one H200 to the newest, 35,186x to 4,821x over the benchmark's serving time (derived; one proof each, on different machines). Gemma 3 270M and Llama 3.2 1B, with the program before it: 6,195x and 12,665x over serving on the same machine, in bfloat16 (M32, [`../research/runs/M32-h200.md`](../research/runs/M32-h200.md)). Serving untuned; one proof each (derived) |
| **4. The next goal** | 1,000x for GPT-2 124M's full request; about 100 models through the general prover; a test environment (a proposal); larger models: "Now", below |

## Now: stage 4, the next goal

Four items (D-027); the release `v0.2.0`, which stood first here until 17 Dec 2026, is done (under "Done"). The order in
which they are worked on, and each one's stop rule and cap, are the maintainer's to set when it starts. A figure on the
way to a goal is a projection until a run measures it, and says so.

**4a. 1,000x for GPT-2 124M's full request.**
- *Goal:* GPT-2 124M's full request of 512 + 512 tokens proved for 1,000 times or less the benchmark's serving time
  for the card it is proved on. Now: 3,794 times on one H200, over the benchmark's serving time, which is asserted,
  for a reply of a session of five, its set-up with it (derived; one session, milestone M36, not through the
  benchmark's harness); through the harness, 5,364 times (M35); one request proved alone, 4,821 times (M34).
- *Done:* the Merkle trees and GPT-2 124M's witness moved from the CPUs to the card, the proof unchanged: 52.373 s a
  reply where the same machine took 72.969 s without them (M36, 17 Dec 2026;
  [`../docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md), section 17).
- *The ways in view:* several requests in one proof, whose multiple is then per request of a batch (read
  [`../research/evidence/benchmark-batching.md`](../research/evidence/benchmark-batching.md) first); what is
  left of the CPUs' work moved onto the GPU; SP1's step, now the largest part of a request, made cheaper, for which a precompile is one option and not a stage; and the
  conjectured bound of D-026 stated for each member of a batch.
- *Exit test:* a proof of GPT-2 124M's full request, alone or as one request of a batch, made on one rented card,
  verified on a laptop with the verifier of `main` and recorded under `research/runs/` with the machine's control,
  whose GPU time over the benchmark's serving time for that card is 1,000 times or less (derived by a script under
  `model/`); for a batch, that multiple per request of the batch beside the multiple of one request proved alone,
  and the bound stated for each member of the batch in D-026's terms.
- *Stop rule and cap:* set by the maintainer when the item starts.

**4b. About 100 models through the general prover.**
- *Goal:* about 100 models, the maintainer's goal, each proved by the one prover and the one guest program through a
  description of the model ([`../descriptions/README.md`](../descriptions/README.md)) and the operations of the library,
  an operation added to the library where a model needs one. Llama 3.1 8B first, on a rented CPU machine with no GPU,
  which the maintainer chose so that its float model loads whole and its full request's memory is measured (milestone
  M31, 16 and 17 Dec 2026: its fidelity 98.02 %; its request of 16 + 16 tokens proved, verified natively and in SP1's
  executor, its tamper cases refused on the laptop; its full request's memory counted against one H200;
  [`../research/runs/M31-llama3-8b.md`](../research/runs/M31-llama3-8b.md)); then the families of the most-used open
  models ([`../docs/08-model-coverage.md`](../docs/08-model-coverage.md)).
- *Exit test, for each model:* its description tracked; its integers written in a specification and its fidelity
  measured against its float model; its request of 16 + 16 tokens proved on a laptop, verified natively and in SP1's
  executor with the recorded program, and its tamper cases refused, each for its reason; its weights downloaded from
  its maker's repository only, and its maker's terms stated where it is named. For the item: a table of the models
  done, each with its record.
- *Stop rule and cap:* set by the maintainer when the item starts. For Llama 3.1 8B, item 23's stop rule for part 3 (its
  request of 16 + 16 tokens on the laptop's 24 GiB with the weights mapped) gave way to the maintainer's choice of a
  rented CPU machine with no GPU, M31's. There the request's proof peaked at 22,587 MB resident, its own pages at most
  14,678 MB (measured); the census's 73,369,514,752 bytes at the same length and piece are what the card's prover would
  hold. On the laptop the request's proof ran again inside the tamper cases' stage, at a peak of 15.73 GiB resident and
  a footprint of 13.34 GiB, with 6,435 MB swapped out (measured).

**4c. A test environment** (a proposal, for the maintainer to confirm).
- *Goal:* one container image, built from a public commit of this repository, that runs the whole test suite
  (`scripts/test-all.sh`) and the local checks of the benchmark adapter (item 6, done: the adapter is
  `systems/zkvm-inference` of the benchmark's repository), so that anyone can run every test the same way.
- *Exit test:* the image's recipe tracked; the image built from a named public commit, its digest recorded; inside
  it `scripts/test-all.sh` passes in full and the adapter's local checks pass, recorded under `research/runs/` with
  the commit, the digest and the time taken.
- *Stop rule and cap:* set by the maintainer if the proposal is confirmed.

**4d. Larger models.**
- *Goal:* Llama 3.1 8B's full request of 512 + 512 tokens proved across several GPUs; then mixture-of-experts models.
- *Exit test:* Llama 3.1 8B's full request proved across the GPUs of one rented machine, verified on a laptop and
  recorded with the machine's control and serving measured on the same machine; then, for a mixture-of-experts model,
  its description, its operations in the library and its request of 16 + 16 tokens, as in item 4b, and then its full
  request, as here.
- *Done on the way:* the request's columns laid out block by block, so that a prover can commit a block's columns
  before the later blocks exist and need not hold every block on the card at once (milestone M37, 18 Dec 2026; the
  program recorded again; [`../docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md), section 18); then a
  request held in less of the card's memory, the proof the same bytes: on GPT-2 124M's full request on one H200, the
  engine's peak 0.715 of M36's switches' with every value held at its class by form, and 0.537 with 2 of its 12
  blocks held at once, for a reply 1.092 and 1.150 times as long (milestone M38, 18 Dec 2026, one session each way;
  [`../docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md), sections 19 and 20).
- *Stop rule and cap:* set by the maintainer when the item starts. Its goal includes that of item 10 (Later), of
  which one layer per proof is one way.

## Next

**3. A third model architecture** ([`ADDING-A-MODEL.md`](../ADDING-A-MODEL.md)).
- *Goal:* show whether the two generic functions added to the check for the second model are enough for a third.
- *Exit test:* everything [`ADDING-A-MODEL.md`](../ADDING-A-MODEL.md) lists: a specification, the implementations
  agreeing bit for bit, a fidelity report, the tamper cases, both requests in the executor, the full request proved
  once and verified on a laptop, and the programs and keys of GPT-2 124M and Gemma 3 270M unchanged.
- *Stop rule:* if the model needs a change to an existing line of `crates/check` or `crates/model`, stop and record
  that as the finding before going on.
- *GPU-hours cap:* 4.
- *14 Dec 2026:* new models go through build B's descriptions and library since milestone M28, and a third
  architecture, Llama 3.2 1B, is proved through them (milestone M30); stage 4's item b carries that on (D-027).
  This item is about the first design's check.

**5. The soundness argument** ([`docs/05-open-questions.md`](../docs/05-open-questions.md), Q8 and Q9).
- *Goal:* a written argument for the challenge that the guest derives itself, for one request and for a batch
  ([`specs/SPEC-0002-checked-matmul.md`](../specs/SPEC-0002-checked-matmul.md), sections 9 and 10); and for build
  B's tensor proof, which its guest verifies ([`docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md)).
- *Exit test:* the argument in SPEC-0002, read by someone outside the project, with their comments recorded. Until
  then no security claim is made anywhere.
- *Stop rule:* if the argument fails for the field or the number of challenges as built, record it; changing the
  check is then a new decision, because it changes both programs.
- *GPU-hours cap:* 0.
- *13 Dec 2026, for build B:* the tensor proof's error terms were listed as M30's program runs it
  ([`../research/soundness-terms-build-b.md`](../research/soundness-terms-build-b.md)), on the formulas of the
  Ethereum Foundation's soundcalc, which are conjectured for this protocol, and milestone M33 made the changes that
  note's section 7 names, the program recorded again. The same day milestone M34 proved that program on one rented
  H200, GPT-2 124M's full request ([`../research/runs/M34-h200.md`](../research/runs/M34-h200.md)), and the draft
  release `v0.2.0` names that proof. A list of terms is no argument: the exit test above still stands, and no
  security claim is made.
- *14 Dec 2026:* the maintainer took D-026: build B states one conjectured bound, on a heuristic basis and
  with no written argument for its protocol as composed ([`../SECURITY.md`](../SECURITY.md)). It is not a
  security claim, and the exit test above still stands.

## Later

**7. The time to serve the integer models on a GPU.**
- *Goal:* the cost of the integer models themselves, so a multiple can also be stated against the model the proof
  is of, not only against vLLM serving the float model ([`research/runs/serving-time.md`](../research/runs/serving-time.md)).
- *Exit test:* the full request of both integer models run on one L40S with the same tokens as `crates/model`
  and `crates/gemma3`, its time recorded, the multiple derived by `model/serving.py`.
- *Stop rule:* if no GPU implementation gives the same tokens after 3 working days, record why and stop.
- *GPU-hours cap:* 2.

**8. Which property of a machine sets the proving time.**
- *Goal:* explain why the same programs took 0.921 to 1.328 times as long on different machines of one card
  (controls of M9, M10 and M12, [`research/runs/M12-full-requests.md`](../research/runs/M12-full-requests.md)).
- *Exit test:* one property (CPU model, quota, throttling, memory) that predicts the control's time on at least
  three machines, recorded with the control of each.
- *Stop rule:* after three machines without a property that predicts it, record the data and stop.
- *GPU-hours cap:* 3.

**10. Stage 4: larger models, one layer per proof** (Q23).
- *Goal:* a model of the size the question is asked for, such as Llama 3.1 8B, one layer per proof.
- *Exit test:* not set yet; it follows from item 9.
- *Stop rule and cap:* set when item 9 is done.
- *14 Dec 2026:* its goal is part of stage 4's item d (D-027); one layer per proof is one way to it.

**After item 20: options, not scheduled** (9 Dec 2026). The maintainer's to choose and order; each gets a goal,
an exit test, a stop rule and a cap when it is set. The figures are of the H200's exit test of item 20
([`research/runs/M27-h200.md`](../research/runs/M27-h200.md); `python3 -I model/m27_card.py
research/runs/M27-h200.md`), one run on one machine.
Since 14 Dec 2026 (D-027) SP1's step, several requests to one SP1 proof and the work left on the CPUs are
ways to stage 4's item a, and larger models are its item d; GPT-2 124M was served in 32-bit floats on the
machine of a proof in milestone M34.
- *SP1's step:* 39.2 % of the exit test's 66.433 s (derived), its largest single part. The guest's verifier takes
  159,705,017 PGU with the input rows (measured since M24, in the form of one tree a lookup argument at a piece of
  2^28; SP1's executor's estimate, not a proving time). A smaller step changes the guest program and its key: a new
  `program.txt`, the tamper cases again and a new proof.
- *Several requests to one SP1 proof:* one SP1 step for a batch. It changes what a multiple means ("per request of
  a batch"; read [`research/evidence/benchmark-batching.md`](../research/evidence/benchmark-batching.md) first) and
  the guest program.
- *The work left on the CPUs:* 19.368 s of the request's 40.422 s are the CPUs' alone: the Merkle trees, the
  witness's cells, the products' sumchecks and the forward pass (measured; the sum derived). The trees on the card
  need SP1's permutation written for the card, a second implementation of it.
- *Tuned serving on the H200:* the serving set-up was vLLM's defaults, and the GPU was 33.1 % in use on average over
  the serving run's samples (derived). A tuned set-up could serve faster, which would raise the multiple. In M32 the
  GPU was in use 39.2 %, 17.6 % and 49.2 % of the time while GPT-2 124M, Gemma 3 270M and Llama 3.2 1B were served,
  and Gemma 3 270M served more slowly than Llama 3.2 1B (derived; why was not looked into).
- *GPT-2 124M served in 32-bit floats on the machine of a proof:* M32's run stopped at an error of torch's compiler
  under vLLM 0.11.0, before any reply was timed; the benchmark's serving time in that precision stays asserted.
- *Larger models:* item 10.

Smaller items, not scheduled, each with its reason in the record named:
- Hash the weights file with Poseidon2 instead of SHA-256: 2.32 % of the cycles of GPT-2 124M's full request
  (derived, M7), but the commitment would no longer be what `shasum -a 256` prints (D-009, D-011). Changes both
  programs.
- More of the code outside the products: 36.95 % of the cycles of GPT-2 124M's full request and 31.72 % of
  Gemma 3 270M's at M12 (derived, `python3 -I model/m12_stage2.py`).
- A tuned serving set-up: the GPU was at 90 % or more in 4 of 1,335 samples of GPT-2 124M's serving run
  (measured), so the serving side of the multiple may be slow.
- Fewer steps to add a model: the second took 565 lines of specification, 1,693 of Python and 916 of model code
  beside its tests (`python3 -I model/m10_touched.py`).
- A second zkVM, to show that the guest library is portable.
- Zero knowledge: whether hiding the weights is in scope (P-6, Q11).
- Stage 1's loop as compiled (7 instructions per multiply-add) against the hand-unrolled loop of its first
  estimate ([`docs/01-baseline.md`](../docs/01-baseline.md), section 5).

## Dropped

**2. The inner-product precompile of Stage 3, in a fork of SP1** (dropped on 14 Dec 2026, D-027). Costed, not built:
63,800x and 80,500x at best (projected at milestone M13, if proving time follows prover gas). Build B, which needs
no fork, is done for three models, and a precompile stays one way to make SP1's step cheaper (stage 4, item a).
The item as it stood under "Later" until that day:

**2. The inner-product precompile of Stage 3, in a fork of SP1, in public: the fallback** (D-023, which amends D-020;
D-025). Moved from Next on 7 Dec 2026.
- *Goal:* the sums of the check as one table in SP1, and its measured gain on both full requests.
- *Exit test:* a fork of SP1 with the table; both guest programs built with it, every sum the same as in the
  programs of M12; the cycles and prover gas of both full requests in the fork's executor; then each full request
  proved once with the fork and verified with the fork's verifier, beside a control on the same machine. Every
  figure says it was made with the fork.
- *Stop rule:* stop before any GPU work if the fork's executor shows less than 1.15 times less prover gas on both
  full requests (the lower end of M13's projection, `python3 -I model/m13_precompile.py`), or if the fork does not
  pass its tests after 10.5 working days (the upper end of the estimate in
  [`docs/02-designs.md`](../docs/02-designs.md), "From design 2 to design 3").
- *GPU-hours cap:* 6 (the estimate is 3 to 4).
- *Reopen condition:* it resumes if build B stops: by B's stop rule (D-025), or by a stop rule of items 9 or 12 to
  15. Build A of Stage 4 (D-024), tensor tables inside SP1's proof, starts from this fork and is the fallback with
  it. Until then nothing of it is built.

## Done

### Done since 14 Dec 2026

**The release `v0.2.0`**, the last part of item 21, "Build B made ready to publish" (below), the maintainer's.
**Done, 15 Dec 2026:** the release [`v0.2.0`](https://github.com/darshankabariya/zkvm-inference/releases/tag/v0.2.0),
its tag at commit `cc176ff`, its asset milestone M34's proof of GPT-2 124M's full request
([`../research/runs/M34-h200.md`](../research/runs/M34-h200.md)). Its exit test was run on 17 Dec 2026 on the laptop,
in a fresh clone at the tag: `scripts/verify-release-b.sh` downloaded the proof, its SHA-256 the one of
[`release/v0.2.0/SHA256SUMS`](../release/v0.2.0/SHA256SUMS), and printed `BUILD B'S PROOF VERIFIED, 9 CHANGED CASES
REFUSED` ([`research/log.md`](../research/log.md), 17 Dec 2026). A refused case shows that this change was refused,
and nothing about changes that were not tried.
- *Exit test:* the release `v0.2.0` exists with the file of
  [`release/v0.2.0/SHA256SUMS`](../release/v0.2.0/SHA256SUMS); `scripts/verify-release-b.sh`, run in a fresh clone
  at the tag, downloads it and prints `BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED`.
- *Stop rule:* if the proof downloaded from the release does not verify at the tag, the release waits until it does.
  A change to build B's guest program before the release refuses this proof: stop, and ask for the GPU-hours of a
  new one.
- *GPU-hours cap:* 0. The proof exists: milestone M34's
  ([`../research/runs/M34-h200.md`](../research/runs/M34-h200.md)).

**6. A benchmark adapter.** Under "Later" until 17 Dec 2026. **Done, 16 Dec 2026:** the inference-proofs benchmark
merged the adapter, `systems/zkvm-inference` of its repository
(https://github.com/ai-verification-observatory/inference-proofs, pull requests #484 and #489, merged on 16 Dec 2026),
and ran three sessions of GPT-2 124M's full request through it on one H200 of its own, at this repository's commit
`cc176ff`: 66.39 s of GPU time to prove a reply, 4,809 times the benchmark's serving time (the benchmark's figures,
asserted: its `web/app/data/ip.json` at commit `353ee63c`, read 17 Dec 2026). Before it: a reading of whether the
benchmark could run build B
([`../research/evidence/benchmark-readiness-build-b.md`](../research/evidence/benchmark-readiness-build-b.md), 9 Dec
2026), and a session through the benchmark's harness with the adapter of a fork, milestone M35
([`../research/runs/M35-h200.md`](../research/runs/M35-h200.md)).
- *Goal:* the inference-proofs benchmark can run this prover.
- *Exit test:* first a list of what the adapter contract (RFC-0005, read at commit `dae2811`,
  [`research/evidence/benchmark-batching.md`](../research/evidence/benchmark-batching.md)) requires, each item
  marked met, feasible or open; then an adapter that runs one session of the benchmark on GPT-2 124M on one GPU,
  through the benchmark's public inclusion issue.
- *Stop rule:* if a requirement cannot be met without changing a guest program, list it and stop before building.
- *GPU-hours cap:* 4. Used by this repository: M35's run, 0.728 GPU-hours (derived); the benchmark's three
  sessions ran on its own machine.

### The items listed under "Now" until 14 Dec 2026

Moved here unchanged on 14 Dec 2026 (D-027), with the stage numbers of their dates: their Stage 3 is the precompile,
dropped that day, and their Stage 4, or build B of Stage 4, is stage 3 since. Two parts were not done that day: the
last of item 21, the release `v0.2.0`, done on 15 Dec 2026 (above), and part 3 of item 23, Llama 3.1 8B (milestone
M31), which is the first model of stage 4's item b (under "Now").

**1. Release `v0.1.0` and go public** (D-023, 29 Nov 2026). **Done, 30 Nov 2026:** the release
[`v0.1.0`](https://github.com/darshankabariya/zkvm-inference/releases/tag/v0.1.0), its tag at commit `160091d`; the
repository is public; the exit test is in [`research/log.md`](../research/log.md), 30 Nov 2026.
- *Goal:* strangers can read the work and verify its two proofs on their own machine.
- *Exit test:* the release `v0.1.0` exists with the two proof files of
  [`release/v0.1.0/SHA256SUMS`](../release/v0.1.0/SHA256SUMS) and the notice of
  [`release/v0.1.0/NOTES.md`](../release/v0.1.0/NOTES.md); `scripts/verify-release.sh`, run in a fresh clone at the
  tag, downloads both and prints `BOTH PROOFS VERIFIED`; the repository is public.
- *Stop rule:* if a proof downloaded from the release does not verify at the tag, the repository stays private
  until it does.
- *GPU-hours cap:* 0. The proofs exist ([`research/runs/M12-full-requests.md`](../research/runs/M12-full-requests.md)).

**11. The prover gas of verifying a tensor proof inside the guest, on the laptop** (D-024, 7 Dec 2026; milestone
M14). **Done, 7 Dec 2026:** under 3 x 10^8 PGU for GPT-2 124M's full request with both opening costs, the band in which
D-024 points to build B, on two conditions. The claims on each commitment must be reduced to one opening, and the
guest must check a commitment of the weights fixed once per model, not the SHA-256 of the weights file for every
request (each of the two alone goes over 10^9; Q29). Item 9's note takes both up. Record:
[`research/runs/M14-exit-test.md`](../research/runs/M14-exit-test.md).
- *Goal:* what it costs SP1's guest, in prover gas, to verify a proof of the tensor work made beside the zkVM
  (Merkle openings, sumcheck rounds, field operations, reading the proof), and from those unit costs the gas of
  verifying the whole of a full request of each model. It chooses how Stage 4 is built (D-024). It says nothing about
  the soundness of any scheme.
- *Exit test:* measured in SP1's executor with gas estimation on, each with its command, cycles and prover gas: a
  Merkle path of depth 20 and of depth 24, with SHA-256 and with Poseidon2, each through the precompile the
  repository already uses (D-009, D-011); one sumcheck round of degree 2 and of degree 3 with its transcript hashing,
  as plain guest code, over the field 2^61 - 1 of the check, over KoalaBear with its degree-4 extension and over
  Goldilocks with its degree-2 extension; an inner product of length 2^16 and of 2^20 against a vector of
  challenges, over the same fields; reading a proof of 1 MB and of 16 MB, with and without hashing it. Then, in a
  script under `model/`: the counts of claims, rounds and openings in the full request of each model, the gas of
  verifying it for two opening costs, that gas against the gas of the full request and in seconds at the rate of
  M12's third machine (projected), and the band of D-024 it falls in. The code in `spike/m14/` (at commit `cc8f146`), a
  workspace of its own; no existing crate changed; both programs and their keys unchanged. A record in `research/runs/`.
- *Stop rule:* over 10^9 PGU for GPT-2 124M's full request with both opening costs: record it and stop; Stage 4 is
  then build A (D-024). The unit costs not measured after 4 working days: record what was measured and stop. A
  measurement that needs a change to an existing crate or a new precompile: record that as the finding and stop.
- *GPU-hours cap:* 0.

**9. Stage 4, build B: how the tensor proof is built** (D-025;
[`docs/05-open-questions.md`](../docs/05-open-questions.md), Q20, Q25 to Q27 and Q29). Moved from Next on 7 Dec 2026 and
narrowed to build B: item 11 chose between builds A and B by D-024's rule. **Done, 7 Dec 2026:** the note is
[`docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md), its figures `python3 -I model/stage4_b.py`. Nothing is
built. Decided: the field, Goldilocks, with every value of both models committed as cells of 16 bits so that each
relation holds over the integers; the commitment, Reed-Solomon at rate 1/2, one for a request and one for the weights,
each with one opening; how each operation of both models is proved; the model commitment
([`SPEC-0001`](../specs/SPEC-0001-claim.md), section 10); and the first slice, milestone M15, with its exit test, tamper
cases and stop rules. The verifier in the guest comes to 5.43 x 10^7 PGU for GPT-2 124M and 7.12 x 10^7 for Gemma 3 270M
from M14's units (derived), under D-024's line. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); whoever runs `scripts/m10-setup.sh` is bound by them. The tensor prover's time is
projected, not measured: under 10,000 times serving if the prover reaches about 1.7 to 1.8 % of the L40S's peak rates
and 2.6 % of the H200's, over 20,000 times below about 0.8 to 0.9 % and 1.3 % (the integer lanes' rates taken from
NVIDIA's table of instruction throughput on 7 Dec 2026, after the item). No stop rule fired. Not decided: Q26 and Q30 to
Q33. Item 12 derived the verifier's gas again from its measured units and ran the estimate again with its prover's
counts; the figures as they now stand are under item 12.
- *Goal:* a design note that decides how build B is made, well enough that its first slice, item 12, can start when
  the note is merged; and a first cost per card, to learn early if B cannot fit. Builds A (tensor tables inside
  SP1's proof) and C (another zkVM's interface for calling an outside proof) stay short sections of it.
- *Exit test:* the note, `docs/07-stage4-build-b.md`, its numbers from a script under `model/` that takes its counts
  from `model/m14_verifier.py`. It settles:
  - the field: how every identity the proof claims stays exact over the integers (D-025, condition 3), with the bound
    of every value of both models derived by the script, and what the choice costs in the guest and on the card;
  - the commitment scheme and its parameters, how the claims on a commitment are combined before one opening, and how
    many commitments a request needs on each card;
  - how every operation of both models is proved, and what stays plain guest code on SP1 as released, with its gas;
  - the model commitment (Q29), and the claim of `SPEC-0001` as amended for build B;
  - the card rule: work that grows with the model runs on the card as exact 8-bit integer matrix products or as
    passes bound by memory speed, and the size of a piece follows the card's memory;
  - a first estimate of the tensor prover's time on each card (Q26), from datasheet rates and operation counts,
    projected, against 10,000 times serving;
  - B's first slice, exactly.

  It answers Q20, whether tensors live in the zkVM's memory or in a committed store outside it. Its input is item
  11's figure.
- *Stop rule:* if no field or scheme keeps the verifier under 3 x 10^8 PGU while staying exact over the integers,
  record it and stop. If the estimate puts build B over 20,000 times serving on both cards even at its best, record
  it and stop: the maintainer decides before item 12. If the cheaper answer leaves no general-purpose part, say so
  and stop there. After 5 working days, record what is decided and what is not, and stop.
- *GPU-hours cap:* 0 for the note.

**12. Build B's first slice** (D-025; milestone M15). **Done, 7 Dec 2026:** the record is
[`research/runs/M15-exit-test.md`](../research/runs/M15-exit-test.md), its figures `python3 -I model/m15_slice.py`
and `python3 -I model/stage4_b.py`. Product 5 of block 0 of GPT-2 124M with its rounding, clamp and GELU, on 16 and
1,024 positions, proved on the laptop by this project's CPU prover (`crates/tensor`) and verified natively and in
SP1's executor by a guest of its own (`crates/tensor-guest`); neither recorded program changed. The exit test
passed: the 14 tamper rows, 21 cases, each refused for its reason. A refused case shows that this change was
refused, and nothing about changes that were not tried. The guest measured 1.36 times what M14's unit costs gave
for the slice. One stop rule was met: a unit of the guest that M14 had measured, the multiply-add, was over twice
M14's, at 2.37 times. Why was found: the slice's verifier reduced every product where M14's inner product reduces
once. The fold was 3.54 times the two multiply-adds the note had priced it at, where it takes about six; M14
measured no fold, so the rule is not read on it. The prover's own counts replaced the assumed work a cell. The note
was corrected where the build showed it wrong (`research/log.md`, 7 Dec 2026). The same day two cheaper forms of the
guest's verifier were made and the exit test run again
([`research/runs/M15-q34-rerun.md`](../research/runs/M15-q34-rerun.md); Q34): the multiply-add is now 1.61 times
M14's, and no unit M14 measured is over twice M14's.

**Reviewed, 8 Dec 2026** (`research/log.md`; the exit test run a third time,
[`research/runs/M15-review-rerun.md`](../research/runs/M15-review-rerun.md)). The full request's gas derived again had
priced a lookup argument by its rounds. The slice's verifier pays for each instance of an argument at each layer, so the
gas depends on how many instances a full request's arguments have.

**Q35 built, 8 Dec 2026** ([`research/runs/M15-q35-rerun.md`](../research/runs/M15-q35-rerun.md); `research/log.md`).
The slice's lookup argument is one tree over its 25 sets of leaves, the tables told apart by a tag on the denominators,
and its batching computes the factors over the high variables of its point once for all its claims. The exit test, run
again, passed, with the 21 tamper cases refused. The guest's lookup stage measured 0.53 times what it did at both
sizes, its batching 0.82 times; the tree cost 1.18 times what the line of the 25 instances predicted for it, and the
table below prices a full request with the tree's own line (projected;
[`docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md), section 4):

| Form of a full request's lookup arguments | The verifier's gas, of D-024's line | The stop rule on the gas |
|---|---|---|
| One instance an argument: one tree, the form the slice's verifier runs since Q35 | 1.05 x 10^8 PGU for GPT-2 124M and 1.40 x 10^8 for Gemma 3 270M: 0.35 and 0.47 of the line | not met |
| The two forms the slice's code gave before Q35: every side padded, and with boxes | 0.57 and 1.20 of D-024's line for GPT-2 124M, 1.01 and 1.51 for Gemma 3 270M | met, for one model or both |

The maintainer decided the same day that item 14 builds the first form, and that D-024's line does not stop items 14
and 15: the gas is recorded with its form (`DECISIONS.md`, D-025). The estimate, at the serving run's share of the
card's peak rates, which is an assumption (projected), is in no form over 20,000 times serving on both cards (GPT-2
124M and Gemma 3 270M on the L40S, GPT-2 124M on the H200): 8,246, 7,359 and 11,118 times with one instance a lookup
argument; 13,934, 9,386 and 18,641 times with every side padded; and 9,351, 8,273 and 13,235 times with boxes: all under
20,000. Not decided: Q26, Q31, Q33, Q36, and what is left of Q34 and Q35.
- *Goal:* one matrix product and one lookup at GPT-2 124M's shapes, proved on a CPU by a prover of this project and
  verified in SP1's guest, with SP1 as released.
- *Exit test:* set exactly by item 9's note ([`docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md), section
  8). In outline: the proof made on the laptop; the guest verifies it in SP1's executor with gas estimation on; its
  prover gas beside what M14's unit costs give for the same counts; tamper cases, each refused for its reason; a
  record under `research/runs/`. No existing program or key changes.
- *Stop rule:* set by item 9's note, section 8.
- *GPU-hours cap:* 0.

**13. Timings on a card for Q26** (D-025; milestone M16). **Done, 8 Dec 2026:** the record is
[`research/runs/M16-cards.md`](../research/runs/M16-cards.md), its figures `python3 -I model/m16_cards.py`. On one
L40S and one H200, each machine rented with one card and the run bound to 15 CPUs, the bench's 29 checks passed and
every pass was timed; SP1's smallest compressed proof took 1.788 s on the L40S, 1.113 times that of M12's third
machine (the control), and 2.669 s on the H200 (Q28). From those times, GPT-2 124M's full request is projected at
1,117 times serving on the L40S and 2,760 times on the H200 with the lookup arguments of one instance each, and at
1,834 and 2,248 times on the L40S and 4,461 and 5,689 times on the H200 in the two forms the slice's code gave (every
side padded; with boxes). Since Q35, and over the benchmark's serving time of 9 Dec 2026, the script gives 1,114 and
2,037 times with one instance each, and up to 2,219 and
4,154 times in those forms, with SP1's part derived from the slice's stages after it. The work the bench does not
time, the witness's other operations and the lookups' bytes, stays at the serving run's share of the card's peak
rates, an assumption and not a bound. SP1's own part is about half of each total, most of it the verifier's gas, so
the verifier weighs as much as the passes. No full
request was proved. B's stop rule is not met. It used 0.576 GPU-hours (derived from the record: three machines, one
of them an L40S whose host went offline before its run). Its kit, built on 7 Dec 2026:
[`crates/tensor-gpu`](../crates/tensor-gpu/README.md) holds build B's passes for an NVIDIA card, each checked
bit for bit on the card against the host's code (`bench check`) before it is timed (`bench time`); the host's code is
held to the CPU prover of `crates/tensor` by `cargo test`, and the card's code passes clang's syntax check
(`scripts/m16-local.sh`). `scripts/m16-bundle.sh` and `scripts/m16-gpu.sh` make the run on a rented card, with SP1's
smallest proof through the scripts of M5 (`--with-sp1`); `model/m16_cards.py` makes the projection from the times.
Changed on 8 Dec 2026, after the review: the bundle holds only what the run reads
(`scripts/m16-paths.sh`: the bench's code and three scripts; with `--with-sp1` also what SP1's smallest proof
needs), and no document, plan or record of this repository; a run that fails ends with `M16 GPU STOPPED` as its
log's last line; and `tests/m16/test_scripts.py` rehearses the run on the laptop with stand-ins for the card's
tools, which shows that the script's steps follow one another and nothing about a card.
- *Goal:* the time, on a card, of the kernels that the tensor prover's time rests on, so that item 9's estimate is
  replaced by a projection from measurements. It can run beside item 12.
- *Exit test:* each timing with its command, on one L40S and on one H200, each with the prover bound to 15 CPUs: an
  exact 8-bit integer matrix product at the largest layer shapes of the two models, a commitment pass, a sumcheck
  pass, and SP1's smallest compressed proof on both cards: on the H200 for Q28, and on the L40S as the control,
  its time over the 1.606 s of M12's third machine, whose serving time the L40S's multiples divide by. The H200's
  multiple divides by a serving time that is asserted, and has no control. From them, by a script, the projected
  time of GPT-2 124M's full request on each card and its multiple of serving, with the control and the form of the
  lookup arguments it takes beside it.
- *Stop rule:* B's stop rule (D-025): if the timings project GPT-2 124M's full request at more than 20,000 times
  serving on every card timed, record it and stop; the work returns to item 2 and build A.
- *GPU-hours cap:* 2, set by the maintainer before the rental; 0.576 used. The stated cost, an estimate made before it:
  about 0.5 GPU-hours on each card, 1 in all, two machines of one card each with at least 15 CPUs, each with SP1's
  smallest proof. The L40S's was added on 8 Dec 2026, as the control: it brings the set-up of M5 to that card too, which
  the 0.5 GPU-hours stated for the H200 already held. The estimate rests on that set-up, 4 min 44 s on an L40S
  (measured, [`research/runs/M5-exit-test.md`](../research/runs/M5-exit-test.md), B1), and on the run of GPT-2 124M on
  an RTX PRO 6000, its set-up, smallest proof, control and full request, billed 0.347 GPU-hours (measured,
  [`research/runs/rtx-pro-6000-gpt2.md`](../research/runs/rtx-pro-6000-gpt2.md)); the bench's own build, check and times
  were not measured. A cap of 2 GPU-hours would leave room for one failed start on each card.

**14. GPT-2 124M's full request with build B** (D-025; set by the maintainer on 8 Dec 2026). **Done, 8 Dec 2026**,
with milestone M20 ([`research/runs/M20-card.md`](../research/runs/M20-card.md), `python3 -I model/m20_card.py`).
- *Goal:* GPT-2 124M's full request of 512 + 512 tokens proved with build B, on a CPU and then with GPU kernels.
  Gemma 3 270M's follows when the maintainer says: nothing of it is built, rented for or measured in this item, and
  its program does not change.
- *Form:* the lookup arguments as one tree each, the form the slice's verifier runs since Q35. The proof names the
  piece of an argument: 2^28 lookups on the cards, as the note has it, and 2^26 on the laptop, which does not hold
  2^28 (derived).
- *Plan:* [`docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md), section 12, written on 8 Dec 2026, with its
  figures from `python3 -I model/item14_plan.py`: what is built, the memory, the order, the exit test, the stop rules
  and the GPU-hours.
- *Milestones:* M17, one block of GPT-2 124M on the laptop; M18, the whole model on the request of 16 + 16 tokens,
  with boxes, `R` of the whole weights file and the claim of build B; M19, the full request on the laptop's CPU; M20,
  the full request on one L40S with the prover's passes on the card and SP1's proof of the guest's run. Each has a
  record, a script, a log entry and a pull request.
- *Progress:* **M17 done, 8 Dec 2026** ([`research/runs/M17-block.md`](../research/runs/M17-block.md),
  `python3 -I model/m17_block.py`): block 0 of GPT-2 124M, every operation of a block, proved on the laptop's CPU at
  16 and 128 positions of `tests/requests/gpt2-512x512.txt` and verified natively and in SP1's executor by a guest of
  its own; its outputs are `crates/model`'s; 28 tamper cases refused, each for its reason, which shows that those
  changes were refused and nothing about others; no swap-out. Q36: the zero-checks, one a domain, measured 3.15 to
  3.55 times section 4's price, 67 to 71 % of it the values and relations at each zero-check's point, which the price
  leaves out. At 256 positions the laptop swapped: M19's prover must fit what the laptop leaves free. 0 GPU-hours.
  **M18 done, 8 Dec 2026** ([`research/runs/M18-model.md`](../research/runs/M18-model.md),
  `python3 -I model/m18_model.py`): GPT-2 124M's request of 16 + 16 tokens (`tests/requests/gpt2-16x16.txt`), every
  operation from the embedding to the arg-max, with boxes (Q32), `R` of the whole weights file (Q29) and build B's
  claim, proved on the laptop's CPU at pieces of 2^24 and 2^26 and verified natively and in SP1's executor by a guest
  of its own, whose public values begin with the claim; the residual stream and logits are `crates/model`'s and the
  reply the request file's; 45 tamper cases refused, each for its reason, which shows that those changes were refused
  and nothing about others; no swap-out; `crates/claim` unchanged. Found for M19: a lookup's leaves cover its domain's
  padded side, so at 512 + 512 tokens the logits' domain alone is over 2^28 leaves; M19 lays the leaves box by box or
  cuts a domain across arguments, and derives the plan's arguments and gas again (the note, section 12). 0 GPU-hours.
  **M19 done, 8 Dec 2026** ([`research/runs/M19-full.md`](../research/runs/M19-full.md),
  `python3 -I model/m19_full.py`): GPT-2 124M's full request of 512 + 512 tokens (`tests/requests/gpt2-512x512.txt`),
  every operation of `SPEC-0003`, proved on the laptop's CPU at a piece of 2^25 in 2,099.4 s (measured; 105.2 times
  the control, M15's slice at 1,024 positions proved just before) and verified natively and in SP1's executor by the
  guest, whose public values begin with build B's claim; the reply is the request file's; the request's cells held in
  files mapped into memory, 7.17 GB of footprint at its peak, no swap-out on the laptop restarted with its other
  programs closed. A domain whose lookups are more than a piece holds is cut across lookup arguments, one lookup whole
  in one (Q32): 180 arguments, 105 sumchecks of cut domains. 47 tamper cases refused on M18's request at a piece of
  2^22, each for its reason, which shows that those changes were refused and nothing about others. The verifier's
  gas: 3.51 x 10^8 PGU measured with the input rows, in one tree an argument and at 2^25 (D-024's line not applied,
  the maintainer's decision of 8 Dec 2026). The piece is 2^25, the smallest that holds a lookup of the logits whole,
  where the plan named 2^26 for the laptop: at 2^26 the machine swapped out 8 pages. 0 GPU-hours.
  **M20 done, 8 Dec 2026** ([`research/runs/M20-card.md`](../research/runs/M20-card.md),
  `python3 -I model/m20_card.py`): the same request proved with build B on one rented L40S at a piece of 2^28, the
  prover's passes on the card (`crates/tensor-card`, held to the CPU prover's proof word for word on the card before
  any time was taken) and the witness on 15 CPUs, in 395.376 s (measured); SP1's compressed proof of the guest's run,
  M19's guest program unchanged, made on the card in 43.179 s and VERIFIED on the laptop with SP1 6.10.0's verifier;
  the reply the request file's, the public values beginning with build B's claim. 16,575 times the serving time of
  M12's third machine, with the control, SP1's smallest compressed proof, at 0.999 times that machine's (derived):
  over the goal of 10,000 times and under B's line of 20,000. 66.1 % of the request's time was work on the CPUs, the
  witness and the laying out of the lookups' inputs among it. The verifier's gas: 247,129,191 PGU with the input
  rows, in one tree an argument at 2^28, 27 arguments (measured; derived). The tamper cases are M19's, of the same
  verifier and guest program. 0.972 GPU-hours on four machines, three of which never ran (derived). The H200 of
  item 15 was proved first, with the same code (milestone M21).
- *Exit test:* the reply equal to the one today's GPT-2 124M program proves (`tests/requests/gpt2-512x512.txt`); the
  guest's public values beginning with the claim of `SPEC-0001` as amended for build B (section 10), with the `R` that
  `tensor root` computes; the tensor proof accepted natively and in SP1's executor, and on a card SP1's proof of the
  guest's run verified on the laptop with SP1's released verifier; the tamper cases, each refused for its reason; each
  proving time beside a control on the same machine; on the laptop, no swap.
- *Stop rule:* B's (D-025): if GPT-2 124M's full request is over 20,000 times serving on every card timed, record it
  and stop. And the plan's: a reply that differs from today's (no card until the cause is found); a value the design
  does not allow; a laptop that cannot prove the full request without swapping even with pieces of 2^20; a card whose
  passes do not give the CPU prover's proof after one fix there. D-024's line on the verifier's gas does not stop this
  item: the gas is recorded with its form and piece.
- *GPU-hours cap:* 10 for items 14 and 15 together; 3.2 expected (projected, three attempts a card). A local run of up
  to 4 hours needs no further decision; the laptop's full request is projected at 17 minutes.

**15. Build B measured on the benchmark's card** (D-024, "Cards"; set by the maintainer on 8 Dec 2026). **Done, 8 Dec
2026**, with milestone M21 ([`research/runs/M21-card.md`](../research/runs/M21-card.md), `python3 -I model/m20_card.py`):
GPT-2 124M's full request proved with M20's code on one rented H200, the prover bound to 15 CPUs, in 444.427 s, and
SP1's compressed proof of the guest's run made on the card in 41.334 s and VERIFIED on the laptop (measured); 35,186
times the benchmark's serving time of a reply on an H200, which is asserted and has no control here (derived): over
B's line on this card, while B's stop rule is not met, the L40S of M20 being under it. The tensor proof is the L40S's,
byte for byte. 68.1 % of the request's time was work on the CPUs. 0.786 GPU-hours on three machines, 1.758 with
M20's (derived), of the cap of 10.
- *Goal:* GPT-2 124M's full request proved on one H200 with the prover bound to 15 CPUs, and its multiple of the
  serving time on that card. Gemma 3 270M's follows when the maintainer says.
- *Milestone:* M21 (item 14's plan, [`docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md), section 12).
- *Exit test:* item 14's, on that card.
- *Stop rule:* item 14's.
- *GPU-hours cap:* item 14's: 10 for the two together.

**16. Where the card's time goes** (D-025; set by the maintainer on 8 Dec 2026; milestone M22). **Done, 8 Dec
2026** ([`research/runs/M22-card.md`](../research/runs/M22-card.md), `python3 -I model/m22_card.py`): on one rented
L40S, with every function of the card's table timed, M20's way took 397.317 s, of which the card's work 16.520 s
(4.2 %), the moving of data 7.143 s and the host's work 373.587 s (94.0 %) (measured; the split derived). The
zero-checks' 116.275 s were the CPUs laying each domain's inputs out from the committed cells (99.952 s) and the
boxes' values (7.211 s). With the inputs read on the card the same request took 79.454 s, the proof the same bytes,
which are M20's. No timer changed a byte. The first machine stopped at the card's check before any time was taken;
the card's table now takes one caller at a time. 0.875 GPU-hours on two machines (derived), of the cap of 4.
- *Goal:* each phase of build B's proof of GPT-2 124M's full request split into the card's work, the host's work and
  the waits, kernel by kernel where it matters, without a change to the proof's bytes; and the cause of the
  zero-checks' time found, and fixed where it can be. M20 timed each phase as a whole: the zero-checks took 115.810 s
  on the L40S and longer on the H200 of M21 (measured), so the card's speed likely does not set their time.
- *Exit test:* a record under `research/runs/` that splits each phase into the card's work, the host's work and the
  waits, measured on one L40S with the prover bound to 15 CPUs, the card's passes held to the CPU prover's proof word
  for word before any time is taken; it names the cause of the zero-checks' time. The passes are read and timed on
  the laptop first, with the host's build of `crates/tensor-card`.
- *Stop rule:* a timer that changes the proof's bytes is taken out. B's stop rule (D-025) stands.
- *GPU-hours cap:* 4 for items 16 to 19 together.

**17. The work on the CPUs moved onto the card, the largest first** (D-025; set by the maintainer on 8 Dec 2026;
milestone M23). **Done, 8 Dec 2026** ([`research/runs/M23-card.md`](../research/runs/M23-card.md), whose run is the
one of `M22-card.md`; `python3 -I model/m23_card.py`): M20's exit test passed again on one rented L40S with the
lookups' inputs read on the card, the tables' rows counted there and the commitment's columns made there. The
request took 77.656 s and SP1's compressed proof 29.369 s (measured): 107.025 s, 4,045 times the serving time of
M12's third machine (derived), with the control at 1.024, where M20's run was 438.555 s and 16,575 times with its
control at 0.999. On the same machine M20's way took 394.475 s. The proof is the CPU prover's word for word, and
M20's file byte for byte. Not moved: the Merkle trees, the witness's cells, the forward pass and the products'
sumchecks, 55.647 s of the request's 77.656 s between them (the parts measured; the trees inside the commitment and
the openings); they are open, and what comes next is the maintainer's to set.
- *Goal:* the parts of a request that M20 ran on the CPUs, two thirds of its time, made on the card: first the uses
  of the tables' rows and the inputs of the lookup arguments' leaves, then the trees, the columns and the rest of
  the witness. The target is under 10,000 times serving on the L40S.
- *Exit test:* M20's exit test again on one L40S: the reply the request file's, the public values beginning with
  build B's claim, the tensor proof accepted natively and in SP1's executor, SP1's proof of the guest's run made on
  the card and verified on the laptop, the control beside the time, and the multiple beside M20's. The proof stays
  the CPU prover's, word for word: `crates/tensor-card/tests/engine.rs`, `scripts/m20-local.sh`, and step 4 of
  `scripts/m20-gpu.sh` on the card before any time is taken.
- *Stop rule:* B's (D-025). A part moved to the card whose proof is not the CPU prover's after one fix there stays
  on the CPUs, and the record says so.
- *GPU-hours cap:* 4 for items 16 to 19 together.

**18. A smaller step for SP1** (D-025; set by the maintainer on 8 Dec 2026; milestone M24). **Done, 8 Dec 2026**
([`research/runs/M24-guest.md`](../research/runs/M24-guest.md), `python3 -I model/m24_guest.py`): a lighter verifier,
with the proof's bytes and what is checked unchanged. On the card's proof, in the form of one tree a lookup argument
at a piece of 2^28, SP1's executor reports 150,963,988 PGU where M19's guest gave 238,388,162 (measured); with the
input rows 159,705,017 PGU against 247,129,191, 0.646 of it (derived). SP1's compressed proof of the guest's run
took 29.369 s on the L40S of M22's record, where M20's took 43.179 s on another machine (measured; the controls
1.645 s and 1.604 s). `scripts/m19-exit-test.sh` passed again with the new guest program; its 47 tamper cases were
each refused for its reason, which shows that these changes were refused and nothing about changes that were not
tried. Neither recorded program changed. Fewer lookup arguments, the other way named below, was not taken: it would
change the statement and the proof, for a stage that is 19,852,327 PGU of the reported gas.
- *Goal:* less prover gas for the whole request's verifier in the guest, so that SP1's proof of the guest's run
  takes less of the request: fewer lookup arguments (27 at M20, where item 14's plan had 14), or a lighter verifier.
- *Exit test:* the gas measured in SP1's executor on the laptop, with the form of the lookup arguments and the
  piece, beside the 247,129,191 PGU of M20; `scripts/m19-exit-test.sh` run again with the changed verifier and guest
  program, its record written, the tamper cases each refused for its reason; SP1's proof of the changed guest's run
  timed on the card, in item 17's run or after it. Neither recorded program changes.
- *Stop rule:* a change that would need a change under `crates/guest`, `crates/guest-gemma3`, `crates/model`,
  `crates/gemma3`, `crates/claim` or `crates/check`: stop and ask. A form that does not lower the gas is recorded
  and not kept.
- *GPU-hours cap:* 4 for items 16 to 19 together.

**19. Serving measured on an H200** (D-024, "Cards"; set by the maintainer on 8 Dec 2026; milestone M25). **Done,
8 Dec 2026** ([`research/runs/M25-card.md`](../research/runs/M25-card.md), `python3 -I model/m25_h200.py`): on one
rented H200, the full request proved with the build of items 17 and 18, the prover bound to 15 CPUs, in 83.821 s,
and SP1's compressed proof of the guest's run made on the card in 27.793 s and VERIFIED on the laptop (measured);
then GPT-2 124M served on the same card as `research/runs/serving-time.md` served it, 0.013407 GPU-seconds a reply
(derived from the timed runs). The multiple is 8,325 times serving, both halves measured on one machine (derived).
Over the benchmark's serving time, asserted, it is 8,085 times; M21's run was at 35,186. The serving set-up is
untuned and did not fill the card. The tensor proof is M20's, byte for byte. 0.634 GPU-hours (derived); 1.509 for
items 16 to 19 together, of the cap of 4.
- *Goal:* the H200's multiple with a serving time measured on the same machine and a control, where M21's divides
  by the benchmark's serving time, which is asserted.
- *Exit test:* GPT-2 124M served on one rented H200 as [`research/runs/serving-time.md`](../research/runs/serving-time.md)
  served it on M12's third machine, its time derived by `model/serving.py`; on the same machine, the full request
  proved with the build of items 17 and 18, the prover bound to 15 CPUs, with SP1's proof of the guest's run
  verified on the laptop; the multiple derived from the two.
- *Stop rule:* B's (D-025). If the serving run cannot be made as the record made it, record why; the H200's
  multiple then stays over the asserted serving time.
- *GPU-hours cap:* 4 for items 16 to 19 together.

**20. The CPUs' work on a full request made shorter** (D-025, the note of 9 Dec 2026; set by the maintainer on
9 Dec 2026; milestones M26 and M27). **Done, 9 Dec 2026** ([`research/runs/M26-card.md`](../research/runs/M26-card.md),
[`M26-h200.md`](../research/runs/M26-h200.md), [`M27-card.md`](../research/runs/M27-card.md),
[`M27-h200.md`](../research/runs/M27-h200.md); `python3 -I model/m26_card.py`, `python3 -I model/m27_card.py`):
the Merkle trees made with SP1's permutation applied to 16 states a call (M26), and the witness's cells copied to
their columns a run at a time, their memory taken as zeros (M27). On one rented L40S the request took 37.421 s and
SP1's step 30.107 s: 67.528 s, 2,552 times the serving time of M12's third machine (derived; M23's run, on another
machine, 107.025 s and 4,045 times, the control 0.953). On one rented H200 the request took 40.422 s and SP1's step
26.011 s: 66.433 s, 4,817 times the serving time measured on the same machine, 0.013791 GPU-seconds a reply, and
4,812 times the benchmark's, asserted (derived; M25's run, on another machine, 111.614 s, 8,325 and 8,085 times,
the control 1.034). The serving set-up is untuned and did not fill the card. The tensor proof is M20's, byte for
byte, and no guest program changed. The products' sumchecks were not changed. 1.948 GPU-hours (derived), of the
ceiling of 3.
- *Goal:* less of the request's time on the machine's CPUs: the Merkle trees, the witness's cells with the forward
  pass, and the products' sumchecks, which M23 left there.
- *Exit test:* GPT-2 124M's full request proved on one rented L40S and on one rented H200, the prover bound to 15
  CPUs, the proof M20's file byte for byte, SP1's proof of the guest's run verified on the laptop; on the H200,
  serving measured on the same machine; each part's time beside M23's and M25's with the control.
- *Stop rule:* B's (D-025). A change whose proof is not the CPU prover's is taken out; a change that would need a
  guest program or a recorded program to change stops the item.
- *GPU-hours cap:* 3, a ceiling and not a budget.

**4. The benchmark's fidelity gate** (set by the maintainer on 9 Dec 2026). **Done, 9 Dec 2026**, for GPT-2 124M
alone: the record is [`research/runs/fidelity-gate.md`](../research/runs/fidelity-gate.md), and the definition as read is in
[`research/evidence/benchmark-fidelity-gate.md`](../research/evidence/benchmark-fidelity-gate.md). The integer GPT-2
124M passes the benchmark's fidelity check: its 15 replies match the reference for 238.7 of 512 leading tokens on
average, above the bar of 34.4 with p = 1/4096, and the benchmark's petal for them is "Mostly met" (derived, each
figure the one the benchmark published). The laptop's replies are those proved on the benchmark's H200 on 4 Dec
2026, token for token. Gemma 3 270M has no rung in the benchmark, so nothing to be measured against.
- *Goal:* know whether the two integer models pass the fidelity check of the inference-proofs benchmark, a gate
  on the matched prefix of a reply, on its own measure and its own texts. That check has not been read and cited
  in this repository yet; the fidelity figures here (98.13 % and 95.85 %) are of another measure.
- *Exit test:* the gate's definition read and cited with commit and date in `research/evidence/`; both integer
  models measured against it on the laptop; the result, pass or fail, in a record, by a script.
- *Stop rule:* if the definition is not public, or needs the benchmark's private data, record that and stop.
- *GPU-hours cap:* 0. Used: 0.

**21. Build B made ready to publish** (set by the maintainer on 9 Dec 2026). Six parts, each its own pull request,
done in the repository on 9 Dec 2026 ([`research/log.md`](../research/log.md)): a review of the whole request's
verifier ([`research/review-2026-12-09-verifier.md`](../research/review-2026-12-09-verifier.md)); the repository's
hygiene and a flaky test; the benchmark's fidelity check (item 4); build B's guest program recorded
([`programs/tensor-model-guest`](../programs/tensor-model-guest)) with a verifier of its own,
`crates/tensor-model-verifier`, which compares the claim, `C` and GPT-2 124M's nine sizes, and a draft of the
release `v0.2.0` with `scripts/verify-release-b.sh`; the public documents; and a reading of whether the benchmark
could run build B ([`research/evidence/benchmark-readiness-build-b.md`](../research/evidence/benchmark-readiness-build-b.md)).
Left, and the maintainer's: the release and the public repository.
- *Goal:* a stranger can read build B's results and verify its proof of GPT-2 124M's full request on a laptop.
- *Exit test:* the release `v0.2.0` exists with the file of
  [`release/v0.2.0/SHA256SUMS`](../release/v0.2.0/SHA256SUMS); `scripts/verify-release-b.sh`, run in a fresh clone
  at the tag, downloads it and prints `BUILD B'S PROOF VERIFIED, 8 CHANGED CASES REFUSED`; the public repository
  holds build B's code, records and documents.
- *Stop rule:* if the proof downloaded from the release does not verify at the tag, nothing of build B goes public
  until it does. A change to build B's guest program before the release refuses this proof: stop, and ask for the
  GPU-hours of a new one.
- *GPU-hours cap:* 0. The proof exists ([`research/runs/M27-h200.md`](../research/runs/M27-h200.md)).

**22. One prover for many models: an operation library and a model's description** (set by the maintainer on 11
Dec 2026, the first stage of a plan of theirs for build B; milestone M28). **Done, 11 Dec 2026, on the laptop**
([`research/runs/M28-compare.md`](../research/runs/M28-compare.md),
[`research/runs/M28-general.md`](../research/runs/M28-general.md)): GPT-2 124M through the library and its description
took 0.996 times the build before's CPU time on both requests, and its guest 1.001 to 1.002 times the prover gas
(derived; the stop rule met); every check passed, and the 50 tamper cases, three of them the description's, were each
refused for its reason. One guest program for every model is recorded (937,064 bytes, SHA-256 `88571c9b…`). `R` by
streaming gave GPT-2 124M's root, `96361072…7777`, in 15.79 s with a peak of 3.50 GiB resident where in memory it took
4.82 GiB, and on a made-up file of 2^33 elements, the size Llama 3.1 8B needs at least, 631.76 s with the command's own
memory at 3.04 GiB at its peak (measured). The descriptions of Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B are written;
the guest refuses them by the operations they lack, which are item 23's. Which models the library is to cover was read
first: of the 200 most-downloaded text-generation repositories of the Hugging Face Hub (30 days to 10 Dec 2026), library
v1, thirteen operations, covers 82 of the 97 dense ones (84.5 %) and 57.3 % of all the downloads, by their configs
([`docs/08-model-coverage.md`](../docs/08-model-coverage.md)).
- *Goal:* build B's prover adaptable to the most-used open-weight models, so that a new model is a description and
  not new code; GPT-2 124M exactly as good.
- *Exit test:* the operations GPT-2 124M uses, each a module of the library with its cells, relations and tables, its
  prover's part, its part in the guest's verifier and its tamper cases; a model's description, one file read by the
  host, the prover and the guest, made from the model's `config.json`, its SHA-256 in the transcript beside `R`;
  the descriptions of GPT-2 124M, Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B; one guest program for every model,
  recorded with its key; `R` made by streaming and saved once per model, GPT-2 124M's the same root as before; every
  existing check and tamper case passing; the CPU prover's time and the guest's prover gas within 5 % of the build
  before, measured before and after on the same requests on the laptop.
- *Stop rule:* GPT-2 124M slower than that: stop and report.
- *GPU-hours cap:* 0. Used: 0.

**23. The operations of Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B** (set by the maintainer on 11 Dec 2026, the
second stage of their plan for build B: stage 2a on the laptop, in three parts, milestones M29, M30 and M31; stage 2b
on one rented H200, the maintainer's to set). **Part 1, Gemma 3 270M (M29): done, 11 Dec 2026, on the laptop**
([`research/runs/M29-gemma3.md`](../research/runs/M29-gemma3.md),
[`research/runs/M29-general.md`](../research/runs/M29-general.md)): a second template of the library, for the
decoders whose queries and keys are rotated, with `SPEC-0004`'s integers; its request of 16 + 16 tokens proved in
95.575 s, verified natively and in SP1's executor for 197,613,735 PGU (measured), 54 tamper cases refused, the 55th, the
window's, made only on a request longer than the window; GPT-2 124M within 5 % of the build before, its proofs the
same bytes. The full request was not run: its derived peak, 15.9 GiB of footprint, fits the laptop only with its
other programs closed. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. **Part 2, Llama 3.2 1B (M30): done, 11 Dec 2026, on the laptop**
([`research/runs/M30-llama3.md`](../research/runs/M30-llama3.md),
[`research/runs/M30-general.md`](../research/runs/M30-general.md)): `SPEC-0005`'s integers, a draft, with their
converter and forward passes, the integer model's top token the float model's at 96.88 % of the prompts' positions;
the rotated template in Llama 3's form; `R`'s values read from the mapped weights file, the proof the same bytes; the
context's bound the one M29 set, below 2^30, with its reason. Its request of 16 + 16 tokens proved in 208.236 s,
verified natively and in SP1's executor for 157,719,700 PGU (measured), 53 tamper cases refused; GPT-2 124M within 5 %
of the build before, its proofs the same bytes. The full request is for a rented card, after the short request on
the laptop, as GPT-2 124M's was; it was not run on the laptop's CPU. Llama 3.2 1B and Llama 3.1 8B are Meta's models,
released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements. **Stage 2b, the three models on one
H200 (M32): done, 12 Dec 2026**, set by the maintainer that day to run before part 3
([`research/runs/M32-h200.md`](../research/runs/M32-h200.md)): a full request of 512 + 512 tokens of each of the three
models proved with M30's recorded program, the card's passes and SP1's compressed proof on the card, each card's
proof of 16 + 16 tokens the laptop's CPU prover's before any time was taken; then each model served on the same
machine in bfloat16, and GPT-2 124M proved again with M27's build. The multiples over that serving: 4,900, 6,195 and
12,665 times (derived; one proof each, vLLM untuned); GPT-2 124M's 4,787 times the benchmark's serving time
(asserted). Serving GPT-2 124M in 32-bit floats stopped at an error of torch's compiler under vLLM 0.11.0, so the
benchmark's run in that precision is not reproduced. Its exit test: each proof VERIFIED on the laptop by the
verifier of this commit with the model's description, M27's proof refused as another program's and VERIFIED at
`a7ec9be`, each model's multiple over serving on the same machine, the GPU-hours from the machines' lines
(`python3 -I model/m32_h200.py`). Its stop rules, a model that does not fit the card and a card's short proof that is
not the laptop's, did not fire.
- *Goal:* the three models of `descriptions/` proved through the library, each by its description and the
  operations it needs, built as modules, with no prover, guest or verifier of its own; GPT-2 124M as it is.
- *Exit test, each part:* the model's operations as modules of the library, each with its kinds of relation
  (evaluated by the verifier, the CPU prover and the card's passes, held to the CPU prover on the laptop's build), its
  witness, its tamper cases and its slot in a template; the witness equal to the integer model's forward pass on
  synthetic models and on the model, verified natively, a changed word at each new place refused; GPT-2 124M's
  statement digest for digest, its 50 tamper cases, and its guest's gas and CPU time on 16 + 16 tokens within 5 % of
  M28's; the program recorded again and the exit test of the whole request run with it; on the model, `R` by
  streaming, and a CPU proof of 16 + 16 tokens with its time, peak memory and gas, verified natively and in SP1's
  executor, its tamper cases refused; the full request where its derived peak fits. For the Llamas first: an integer
  specification (`SPEC-0005`, a draft), its converter and the implementations that must agree, and their fidelity
  measured; the weights read through the mapped file in a request; the context's bound set again.
- *Stop rule:* GPT-2 124M slower than that: stop and report. For Llama 3.1 8B: if its short proof does not fit the
  laptop's 24 GiB with the weights mapped, stop and report what it needs; a rented CPU machine is the maintainer's to
  decide, with a stated cost.
- *GPU-hours cap:* 0 for stage 2a; 3 for stage 2b, proposed with the estimate of `model/m32_plan.py` (2.30,
  projected) and accepted by the maintainer on 12 Dec 2026. Used: 0, and 1.885 for stage 2b (derived).

### Milestones M0 to M38


The plans of these milestones are in git (`git show eec4ad1:plan/BUILD-PLAN.md`); see
[`BUILD-PLAN.md`](BUILD-PLAN.md). Results are in [`RESULTS.md`](../RESULTS.md).

| Milestone | Goal | Pull request | Record |
|---|---|---|---|
| M0 | SP1 installs and runs; its licences read; hints and 100 MB of input work | #2 | [`M0-exit-test.md`](../research/runs/M0-exit-test.md) |
| M1 | The integer GPT-2 124M, bit for bit in NumPy and Rust; fidelity 98.13 % | #3 | [`M1-exit-test.md`](../research/runs/M1-exit-test.md) |
| M2 | Stage 1: the plain guest, 16 + 16 tokens in SP1's executor | #4 | [`M2-exit-test.md`](../research/runs/M2-exit-test.md) |
| M3 | Stage 2: the checked guest; the full request executed | #5 | [`M3-exit-test.md`](../research/runs/M3-exit-test.md) |
| M4 | Tamper tests | #6 | [`M4-exit-test.md`](../research/runs/M4-exit-test.md) |
| M5 | The prover command and the verifier; the first proofs on a GPU | #7 | [`M5-exit-test.md`](../research/runs/M5-exit-test.md) |
| M6 | The full request of 512 + 512 tokens proved | #8 | [`M6-exit-test.md`](../research/runs/M6-exit-test.md) |
| – | The time to serve GPT-2 124M, and the multiple of each proof | #9 | [`serving-time.md`](../research/runs/serving-time.md) |
| M7 | A cheaper guest (Poseidon2 digests, tuned code), in the executor | #10, #11 | [`M7-exit-test.md`](../research/runs/M7-exit-test.md) |
| M8 | The program of M7 proved on a GPU; after it, 64 + 64 tokens | #12, #13, #15 | [`M8-exit-test.md`](../research/runs/M8-exit-test.md), [`M8-64x64.md`](../research/runs/M8-64x64.md) |
| M9 | Feed the GPU: SP1's GPU server read, configurations measured | #16, #17 | [`M9-exit-test.md`](../research/runs/M9-exit-test.md) |
| M10 | A second architecture, Gemma 3 270M | #18, #20, #21 | [`M10-exit-test.md`](../research/runs/M10-exit-test.md) |
| M11 | Ready for strangers: README by stages, guides, licence | #22, #23 | [`M11-exit-test.md`](../research/runs/M11-exit-test.md) |
| M12 | Stage 2 complete: the pass in blocks, batches, both models on one machine | #24, #25 | [`M12-exit-test.md`](../research/runs/M12-exit-test.md), [`M12-full-requests.md`](../research/runs/M12-full-requests.md) |
| M13 | Stage 3 costed: SP1's 256-bit multiply-add measured, a table projected | #26, #27 | [`M13-exit-test.md`](../research/runs/M13-exit-test.md) |
| M14 | Stage 4's laptop test: the prover gas of verifying a tensor proof in the guest (item 11, D-024) | in a private copy (D-024) | [`M14-exit-test.md`](../research/runs/M14-exit-test.md) |
| M15 | Build B's first slice: one product of GPT-2 124M to GELU, proved on a CPU, verified in SP1's guest (item 12, D-025) | in a private copy | [`M15-exit-test.md`](../research/runs/M15-exit-test.md) |
| M16 | Build B's passes timed on one L40S and one H200, and the full request projected from them (item 13, D-025) | in a private copy | [`M16-cards.md`](../research/runs/M16-cards.md) |
| M17 | One block of GPT-2 124M with build B, proved on a CPU and verified in SP1's guest; the zero-checks measured (item 14, Q36) | in a private copy | [`M17-block.md`](../research/runs/M17-block.md) |
| M18 | A whole request of GPT-2 124M with build B, 16 + 16 tokens, with boxes, `R` of the whole file and build B's claim, proved on a CPU and verified in SP1's guest (item 14, Q29, Q32) | in a private copy | [`M18-model.md`](../research/runs/M18-model.md) |
| M19 | GPT-2 124M's full request of 512 + 512 tokens with build B, proved on a CPU and verified in SP1's guest; a domain cut across lookup arguments, the cells in mapped files (item 14, Q32, Q36) | in a private copy | [`M19-full.md`](../research/runs/M19-full.md) |
| M20 | GPT-2 124M's full request with build B on one L40S, the prover's passes on the card and SP1's proof of the guest's run made on the card (item 14) | in a private copy | [`M20-card.md`](../research/runs/M20-card.md) |
| M21 | GPT-2 124M's full request with build B on one H200, with M20's code, the prover bound to 15 CPUs (item 15) | in a private copy | [`M21-card.md`](../research/runs/M21-card.md) |
| M22 | Where the card's time goes: each function of the card's table timed on one L40S, in M20's way and with the lookups' inputs read on the card (item 16) | in a private copy | [`M22-card.md`](../research/runs/M22-card.md) |
| M23 | The CPUs' work moved onto the card, the largest first: M20's exit test again on one L40S with the lookups' inputs read on the card (item 17) | in a private copy | [`M23-card.md`](../research/runs/M23-card.md) |
| M24 | A lighter verifier of the whole request in SP1's guest, the proof unchanged; the whole request's exit test again with the new guest program (item 18) | in a private copy | [`M24-guest.md`](../research/runs/M24-guest.md) |
| M25 | Serving measured on one H200, and GPT-2 124M's full request proved on the same machine with the build of M22 to M24 (item 19) | in a private copy | [`M25-card.md`](../research/runs/M25-card.md) |
| M26 | The Merkle trees made many states of SP1's permutation to a call, and the witness's products by `crates/model`'s rows: the full request proved on one L40S and on one H200, each also with the trees a state at a time (item 20) | in a private copy | [`M26-card.md`](../research/runs/M26-card.md), [`M26-h200.md`](../research/runs/M26-h200.md) |
| M28 | One prover for many models: an operation library, a model's description, one guest program for every model, `R` made by streaming and saved; GPT-2 124M through them, its time and gas within 5 % of before (item 22) | the pull request of branch `general-prover-2026-12-11` | [`M28-general.md`](../research/runs/M28-general.md), [`M28-compare.md`](../research/runs/M28-compare.md) |
| M29 | Gemma 3 270M through the library: its operations as modules of a second template, one guest program for both models; its request of 16 + 16 tokens proved on the laptop's CPU, verified natively and in SP1's executor; GPT-2 124M within 5 % of before (item 23, part 1) | the pull request of branch `gemma3-general-2026-12-11` | [`M29-gemma3.md`](../research/runs/M29-gemma3.md), [`M29-general.md`](../research/runs/M29-general.md) |
| M30 | Llama 3.2 1B through the library: `SPEC-0005`'s integers and their fidelity; the rotated template in Llama 3's form, `R`'s values read from the mapped weights file, one guest program for every model; its request of 16 + 16 tokens proved on the laptop's CPU, verified natively and in SP1's executor; GPT-2 124M within 5 % of before (item 23, part 2) | the pull request of branch `llama3-1b-2026-12-11` | [`M30-llama3.md`](../research/runs/M30-llama3.md), [`M30-general.md`](../research/runs/M30-general.md) |
| M31 | Llama 3.1 8B through the library on a rented CPU machine with no GPU, the maintainer's choice: its weights file and its fidelity (`SPEC-0005`); its request of 16 + 16 tokens proved, verified natively and in SP1's executor, its tamper cases refused on the laptop with M33's recorded program; the census of its full request's memory, phase by phase, against the benchmark's machine (item 4b) | the pull request of branch `llama3-8b-2026-12-17` | [`M31-llama3-8b.md`](../research/runs/M31-llama3-8b.md) |
| M32 | Three models on one rented H200, before M31: the full request of GPT-2 124M, Gemma 3 270M and Llama 3.2 1B proved with M30's recorded program and the card's passes, each model served on the same machine; GPT-2 124M again with M27's build (item 23, stage 2b) | the pull request of branch `h200-three-models-2026-12-12` | [`M32-h200.md`](../research/runs/M32-h200.md) |
| M33 | Every challenge of the whole request from three words a coordinate, and proofs of work of 16 bits before the lookups' challenges and each opening's queries, the program recorded again; on the laptop, GPT-2 124M within 5 % of before, the way of 241 queries measured and not kept; Gemma 3 270M's and Llama 3.2 1B's requests and tamper cases (item 5, build B) | the pull request of branch `grinding-2026-12-13` | [`M33-fix.md`](../research/runs/M33-fix.md), [`M33-general.md`](../research/runs/M33-general.md) |
| M34 | GPT-2 124M alone on one rented H200 with M33's program: its full request proved with the card's passes, verified, served on the same machine in 32-bit floats the benchmark's way; the draft release `v0.2.0` names the proof (item 5, build B) | the pull request of branch `h200-gpt2-2026-12-13` | [`M34-h200.md`](../research/runs/M34-h200.md) |
| M35 | GPT-2 124M's session of five requests on one rented H200 through the inference-proofs benchmark's harness, with M33's program, `tensor card-session`, the replies written in parallel and a build for x86-64-v4; GPT-2 124M served on the same machine in 32-bit floats (stage 4, item a) | the pull request of branch `release-v020-2026-12-15` | [`M35-h200.md`](../research/runs/M35-h200.md) |
| M36 | The Merkle trees and GPT-2 124M's witness on the card, behind two switches, the tensor proof the same bytes: the checks on one L40S; M35's five requests in a session on one H200 with the switches on, then off, and GPT-2 124M served on that machine in 32-bit floats (stage 4, item a) | the pull request of branch `speed-s5-s7-2026-12-17` | [`M36-h200.md`](../research/runs/M36-h200.md), [`M36-card.md`](../research/runs/M36-card.md) |
| M37 | The request's columns laid out block by block, the exceptions and the counts last, and RMSNorm's quotient held by form, the program recorded again: on the laptop, GPT-2 124M's exit test, and GPT-2 124M's, Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens with M33's build, the quotient's alone and M37's, each verified natively and in SP1's executor; the tamper cases with a column of the wrong part (stage 4, items b and d) | the pull request of branch `guest-block-major-2026-12-18` | [`M37-general.md`](../research/runs/M37-general.md), [`M37-layout.md`](../research/runs/M37-layout.md) |
| M38 | The card's memory by form, and N of GPT-2 124M's blocks held at once, the others made again by the card, behind the switch `CARD_MEMORY`, the tensor proof the same bytes: the census on the laptop; on one rented H200 the card's check, GPT-2 124M's request of 16 + 16 tokens and three sessions of M35's five requests, with M36's switches, every block held and 2 blocks (stage 4, item d) | the pull requests of branches `engine-memory-2026-12-18` and `engine-memory-blocks-2026-12-18` | [`M38-h200.md`](../research/runs/M38-h200.md), [`M38-census.md`](../research/runs/M38-census.md) |
| M27 | The witness's cells copied to their columns a run at a time, their memory taken as zeros: the full request proved on one L40S and on one H200, with serving measured on the H200's machine (item 20) | in a private copy | [`M27-card.md`](../research/runs/M27-card.md), [`M27-h200.md`](../research/runs/M27-h200.md) |

Also: #1 split research from planning; #14 the README made a short overview; #28 the README written for strangers
(D-021, D-022); #29 the clean-up before going public; #30 the last edits before the release. Before the milestones: the baseline, designs and prior art were collected (20 Nov 2026) and one
direction was chosen, design 2 on GPT-2 124M, on SP1 (21 Nov 2026, D-006 and D-007).

## The reviews before 14 Dec 2026

Moved here unchanged on 14 Dec 2026, from the top of this file.

**Reviewed 13 Dec 2026**, after milestone M34, which the maintainer set that day after M33: on one rented H200,
GPT-2 124M's full request of 512 + 512 tokens proved with the program M33 recorded and the card's passes, 66.556 s
with SP1's part, the first proof of that program on a GPU, then GPT-2 124M served on the same machine in 32-bit
floats, the benchmark's way: 4,895 times that serving, and 4,821 times the benchmark's serving time, which is
asserted (derived; one proof, serving untuned; the ladder's top rung, 2,048 requests at once, did not run, since
vLLM's server takes at most 1,024 prompts a request). Beside M32's run on another H200, 0.984 times its time through
the controls' ratio (derived). The proof VERIFIED on the laptop with the verifier of `main`, and the draft release
`v0.2.0` names it; 0.549 GPU-hours of the cap of 2 ([`../research/runs/M34-h200.md`](../research/runs/M34-h200.md)).
Gemma 3 270M and Llama 3.2 1B were not proved with the new program. Next, as before: part 3 of item 23, Llama 3.1
8B; then items 3 and 5. Before that, the same day, after milestone M33, which the maintainer set before release
v0.2.0: build
B's whole request draws each coordinate of a challenge from three words of the transcript and has proofs of work of 16
bits before the lookups' challenges and before each opening's queries, the changes that section 7 of
[`../research/soundness-terms-build-b.md`](../research/soundness-terms-build-b.md) names; the guest program is
recorded again. On the laptop, GPT-2 124M took 0.9999 times the build before's time and 1.0034 times its guest's gas
(derived), and the exit test of the whole request passed; 0 GPU-hours. Nothing was proved on a card with the new
program. Next, as before: part 3 of item 23, Llama 3.1 8B; then items 3 and 5. Before that, on 12 Dec 2026, after
stage 2b of item 23 (milestone M32), which the maintainer set that day to run
before part 3 (milestone M31): on one rented H200, a full request of 512 + 512 tokens of GPT-2 124M, Gemma 3 270M and
Llama 3.2 1B proved with the program M30 recorded and the card's passes, each model served on the same machine in
bfloat16: 66.088 s, 121.051 s and 204.320 s with SP1's part, 4,900, 6,195 and 12,665 times that serving (derived; one
proof each, serving untuned); GPT-2 124M 4,787 times the benchmark's serving time, which is asserted. Every proof
VERIFIED on the laptop; each card's peak was the census made on the laptop before the run; 1.885 GPU-hours of the cap
of 3. Llama 3.2 1B's multiple is above the goal of 10,000. Next: part 3 of item 23, Llama 3.1 8B; then, as before,
items 3 and 5. Before that, on 11 Dec 2026, after part 2 of item 23 (milestone M30): Llama 3.2 1B through build B's
general prover
on the laptop's CPU, with integers of its own (`SPEC-0005`, a draft) whose fidelity was measured first, 96.88 %
top-token agreement with the float model; the rotated template in Llama 3's form, `R`'s values read from the mapped
weights file, one guest program for every model. Its request of 16 + 16 tokens was proved in 208.236 s and verified,
natively and in SP1's executor; GPT-2 124M stayed within the stop rule, in 1.0031 times the build before's time, its
proofs the same bytes (derived). Its full request, like Gemma 3 270M's, is for a rented card, after the short request
on the laptop. Next: part 3 of item 23, Llama 3.1 8B; then, as before, items 3 and 5.
Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements; `scripts/m30-setup.sh` downloads them, and whoever runs that script is bound by them. Before that, the same
day, part 1 of item 23 (milestone M29), set by the maintainer that day in three
parts as the second stage of their plan for build B: Gemma 3 270M through build B's general prover on the laptop's
CPU, its operations as modules of the library, one guest program for both models. Its request of 16 + 16 tokens was
proved and verified, natively and in SP1's executor; GPT-2 124M stayed within the stop rule, in 0.973 times the build
before's time, its proofs the same bytes (derived). Its full request was not run: its peak memory, derived at 15.9 GiB
of footprint, did not fit beside the laptop's other programs. Next: parts 2 and 3 of item 23, Llama 3.2 1B and Llama
3.1 8B; then, as before, items 3 and 5. Before that, the same day, item 22 (milestone M28), set by the maintainer as
the first stage of a plan of theirs for build B: its prover goes through a library of operations and reads a model's description, one
guest program proves every model a description names, and `R` is made by streaming and saved once per model. GPT-2
124M is within the stop rule, in 0.996 times the build before's CPU time and with 1.001 to 1.002 times its guest's gas
(derived), and still the only model proved. Next: item 23, the operations of Gemma 3 270M, Llama 3.2 1B and Llama 3.1
8B, the maintainer's to set; then, as before, items 3 and 5. The tag `v0.2.0` belongs at commit `a7ec9be`, where its
proof's program is recorded. Before that, on 9 Dec 2026, after item 20, item 21 was put in Now: build B made ready to
publish, set by the maintainer that day. Its parts are in the repository: a review of the whole request's verifier, the
benchmark's fidelity check (item 4), build B's guest program recorded with a verifier of its own and a draft of the
release `v0.2.0`, the public documents, and a note on whether the benchmark could run build B. The release and the
public repository are the maintainer's. Next, as before: items 3 and 5. In Later, not scheduled and the maintainer's to
choose and order: the options after item 20 (SP1's step, several requests to one SP1 proof, the work left on the CPUs,
tuned serving, Gemma 3 270M with build B) and larger models (item 10). Before that, the same day, item 20 was done
(milestones M26 and M27): the CPUs' work on GPT-2 124M's full request made shorter, the proof M20's file byte for byte.
On one rented L40S the request with SP1's part took 67.528 s, 2,552 times the serving time of M12's third machine,
another machine (derived; M23's run was at 4,045, the control between the two machines 0.953). On one rented H200 it
took 66.433 s, 4,817 times the serving time measured on the same machine and 4,812 times the benchmark's, which is
asserted (derived; M25's run was at 8,325 and 8,085; until 12 Dec 2026 this file divided by the benchmark's serving time
of 4 Dec 2026, in bfloat16, which its run of 9 Dec 2026, in 32-bit floats, replaced, and gave 6,501 and 10,923:
`../RESULTS.md`, the status of 12 Dec 2026). B's stop rule is not met. 1.948 GPU-hours were used, of the
item's ceiling of 3. Before that, on 8 Dec 2026, item 19 was done (milestone M25), the last of the four items the
maintainer set that evening: on one rented H200, GPT-2 124M's full request took 111.614 s with SP1's part and a served
reply 0.013407 GPU-seconds on the same machine, 8,325 times serving (derived), both halves measured; over the
benchmark's serving time, which is asserted, 8,085 times. With M23's 4,045 times on the L40S, B's stop rule is not met.
1.509 GPU-hours were used for the four items, of the cap of 4. Before that, the same day, item 18 was done (milestone
M24): the whole request's verifier takes 159,705,017 PGU in SP1's guest with the input rows, in the form of one tree a
lookup argument at a piece of 2^28, where it took 247,129,191 (derived), and SP1's proof of its run 29.369 s on one L40S
where M20's took 43.179 s on another (measured). Before that, the same day, item 17 was done (milestone M23): with the
lookups' inputs read on the card, GPT-2 124M's full request took 107.025 s on one rented L40S with SP1's part, 4,045
times serving (derived; the control 1.024), within the goal of 10,000 times, where M20's run was at 16,575; the Merkle
trees and the witness's cells stay on the CPUs. Before that, the same day, item 16 was done (milestone M22): on one
rented L40S, in M20's way, the card worked for 4.2 % of the request's time and the CPUs for 94.0 %, and the zero-checks'
time was the CPUs laying the lookups' inputs out; read on the card, the same request took 79.454 s where M20's way took
397.317 s, the proof the same bytes. Before that, the same day, the maintainer set items 16 to 19, which moved into Now:
build B's proof of GPT-2 124M's full request made faster on the card, in four steps, each a milestone from M22 on: where
the card's time goes (16), the work on the CPUs moved onto the card (17), a smaller step for SP1 (18), and serving
measured on an H200 (19); GPT-2 124M only, a cap of 4 GPU-hours for the four together, a ceiling and not a budget
(`DECISIONS.md`, D-025). Before that, the same day, items 14 and 15 were done (milestones M20 and M21): GPT-2 124M's
full request was proved with build B on one rented L40S and on one rented H200, the prover's passes on the card, and
SP1's proof of the guest's run made on each card was verified on the laptop: 16,575 times serving on the L40S and 35,186
times on the H200, whose serving time is asserted (derived), over the goal of 10,000 times on both; B's stop rule is not
met, the L40S being under its line of 20,000. Two thirds of each request's time was work on the CPUs. Before that, the
same day, Q35 was built in the slice (item 12): its lookup argument is one tree where it was 25 instances, M15's exit
test passed again, and in that form a full request's verifier gas is projected under D-024's line for both models. The
maintainer then set items 14 and 15, which move into Now: GPT-2 124M only, nothing of Gemma 3 270M built, rented for or
measured until the maintainer says; item 14 builds the tree's form; D-024's line does not stop them, and the gas is
recorded with its form; a cap of 10 GPU-hours for the two together (`DECISIONS.md`, D-025). Before that, the same day,
item 13 was run (milestone M16): build B's passes were timed on one L40S and one H200, and the projection from those
times put GPT-2 124M's full request at 1,117 and 2,760 times serving with the lookup arguments of one instance each, a
form no code had built then, and at up to 2,248 and 5,689 times in the forms the slice's code gave (projected); B's stop
rule is not met. It used 0.576 GPU-hours of a cap of 2 (derived). Before that, the same day, a review of items 11 to 13
as built (`research/log.md`, 8 Dec 2026) found that the full request's gas derived again had priced a lookup argument by
its rounds, where the slice's verifier pays for each instance at each layer: whether that gas stayed under D-024's line
then rested on Q35 (item 12). It also changed item 13's kit: the bundle holds only what the run reads, the run has a
control, and its script is rehearsed on the laptop. Before that, 7 Dec 2026, the kit of item 13 was built: the bench of
build B's passes for a card, checked on the laptop against the CPU prover, the scripts that run it on a rented card, and
the script that turns its times into the projection. Nothing was run on a card; the cap of GPU-hours is the
maintainer's. Earlier that day the two cheaper forms of the slice's verifier (Q34) were made and M15's exit test run
again. Earlier the same day item 12, build B's first slice, was done (milestone M15): its exit test passed, and one of
its stop rules, on the units of the guest, was met and its cause found; item 13 comes next. Earlier the same day item 9,
the design note of build B, was done. Earlier the same day, decision D-025: build B of Stage 4 comes first. Item 9 came
into Now, narrowed to build B; items 12 to 15, new, are B's steps; item 2, Stage 3, moved to Later as the fallback.
Before that, the same day, decision D-024: a test on the laptop, item 11, comes first and chooses how Stage 4 is built;
it was done that day (milestone M14). Before that, 29 Nov 2026, after milestone M13 and decision D-023: the release
`v0.1.0` and going public come first, without the precompile of Stage 3.
