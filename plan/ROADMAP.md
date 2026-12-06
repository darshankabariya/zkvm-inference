# Roadmap

**Last reviewed: 7 Dec 2026**, with decision D-024: a test on the laptop, item 11, comes first and chooses how Stage 4
is built; item 9 moves to Next. Item 11 was done the same day (milestone M14). Before that, 29 Nov 2026, after
milestone M13 and decision D-023: the release `v0.1.0` and going public come first, without the precompile of Stage 3;
the precompile work follows, in public.

This is a research project. An item is here because of a measured result or an open question, and the order changes
when a result changes what matters. The "Next" column of the table of stages in [`README.md`](../README.md) is a
summary of this file and changes in the same pull request.

## How it is kept

- Three lists: **Now** (being done), **Next** (starts when Now is done) and **Later** (not scheduled).
- Every item has a goal, an exit test (what must be recorded for it to be done), a stop rule (when to stop and
  record instead) and a cap in GPU-hours. A cap is a limit, not an estimate; work that would pass it stops and asks
  for a new decision in [`DECISIONS.md`](DECISIONS.md).
- An item is done when its result is in a record under [`research/runs/`](../research/runs/), in `docs/` or in
  `specs/`, and logged in [`research/log.md`](../research/log.md). A result that contradicts a document changes the
  document in the same pull request. An estimate has a script under `model/` behind it, or says "not estimated yet".
- Anyone can propose an item through an issue (the template "Milestone proposal"). A dropped item goes to "Dropped"
  with its date and reason.

## Now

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
  M12's third machine (projected), and the band of D-024 it falls in. The code in `spike/m14/`, a workspace of its
  own; no existing crate changed; both programs and their keys unchanged. A record in `research/runs/`.
- *Stop rule:* over 10^9 PGU for GPT-2 124M's full request with both opening costs: record it and stop; Stage 4 is
  then build A (D-024). The unit costs not measured after 4 working days: record what was measured and stop. A
  measurement that needs a change to an existing crate or a new precompile: record that as the finding and stop.
- *GPU-hours cap:* 0.

## Next

**2. The inner-product precompile of Stage 3, in a fork of SP1, in public** (D-023, which amends D-020).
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

**9. Stage 4: how the tensor work is proved** (D-024; [`docs/05-open-questions.md`](../docs/05-open-questions.md),
Q20, Q25 to Q27 and Q29). Moved from Later on 7 Dec 2026, to run beside item 2.
- *Goal:* a design note that compares three builds of Stage 4 and names the one Stage 4 starts with: A, tensor
  tables inside SP1's proof; B, a tensor proof beside the zkVM that the guest verifies; C, another zkVM's interface
  for calling an outside proof, read from its documentation.
- *Exit test:* the note, with, for each build, a cost per operation per card from a script under `model/`, and what
  it keeps of a general-purpose zkVM. It applies one rule to B: work that grows with the model runs on the card as
  8-bit matrix products or as passes bound by memory speed, and the size of a piece follows the card's memory. It
  says how B handles an operation its proof does not cover. It answers Q20, whether tensors live in the zkVM's memory
  or in a committed store outside it (the two anchors of [`docs/02-designs.md`](../docs/02-designs.md) differ by
  about 40 times). Its input is item 11's figure.
- *Stop rule:* if the cheaper answer leaves no general-purpose part, say so and stop there.
- *GPU-hours cap:* 0 for the note.

**3. A third model architecture** ([`ADDING-A-MODEL.md`](../ADDING-A-MODEL.md)).
- *Goal:* show whether the two generic functions added to the check for the second model are enough for a third.
- *Exit test:* everything [`ADDING-A-MODEL.md`](../ADDING-A-MODEL.md) lists: a specification, the implementations
  agreeing bit for bit, a fidelity report, the tamper cases, both requests in the executor, the full request proved
  once and verified on a laptop, and the programs and keys of GPT-2 124M and Gemma 3 270M unchanged.
- *Stop rule:* if the model needs a change to an existing line of `crates/check` or `crates/model`, stop and record
  that as the finding before going on.
- *GPU-hours cap:* 4.

**4. The benchmark's fidelity gate.**
- *Goal:* know whether the two integer models pass the fidelity check of the inference-proofs benchmark, a gate
  on the matched prefix of a reply, on its own measure and its own texts. That check has not been read and cited
  in this repository yet; the fidelity figures here (98.13 % and 95.85 %) are of another measure.
- *Exit test:* the gate's definition read and cited with commit and date in `research/evidence/`; both integer
  models measured against it on the laptop; the result, pass or fail, in a record, by a script.
- *Stop rule:* if the definition is not public, or needs the benchmark's private data, record that and stop.
- *GPU-hours cap:* 0.

**5. The soundness argument** ([`docs/05-open-questions.md`](../docs/05-open-questions.md), Q8 and Q9).
- *Goal:* a written argument for the challenge that the guest derives itself, for one request and for a batch
  ([`specs/SPEC-0002-checked-matmul.md`](../specs/SPEC-0002-checked-matmul.md), sections 9 and 10).
- *Exit test:* the argument in SPEC-0002, read by someone outside the project, with their comments recorded. Until
  then no security claim is made anywhere.
- *Stop rule:* if the argument fails for the field or the number of challenges as built, record it; changing the
  check is then a new decision, because it changes both programs.
- *GPU-hours cap:* 0.

## Later

**6. A benchmark adapter.**
- *Goal:* the inference-proofs benchmark can run this prover.
- *Exit test:* first a list of what the adapter contract (RFC-0005, read at commit `dae2811`,
  [`research/evidence/benchmark-batching.md`](../research/evidence/benchmark-batching.md)) requires, each item
  marked met, feasible or open; then an adapter that runs one session of the benchmark on GPT-2 124M on one GPU,
  through the benchmark's public inclusion issue.
- *Stop rule:* if a requirement cannot be met without changing a guest program, list it and stop before building.
- *GPU-hours cap:* 4.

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

Nothing yet.

## Done: milestones M0 to M14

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

Also: #1 split research from planning; #14 the README made a short overview; #28 the README written for strangers
(D-021, D-022); #29 the clean-up before going public; #30 the last edits before the release. Before the milestones: the baseline, designs and prior art were collected (20 Nov 2026) and one
direction was chosen, design 2 on GPT-2 124M, on SP1 (21 Nov 2026, D-006 and D-007).
