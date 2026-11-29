# Roadmap

**Last reviewed: 29 Nov 2026**, after milestone M13, the costing of Stage 3's precompile (`DECISIONS.md`, D-019):
SP1's own 256-bit multiply-add was measured in place of the check's sums, and a dedicated inner-product table was
projected; by the owner's decision no table is built for now (`DECISIONS.md`, D-020). Before that, on 28 Nov 2026, milestone M12 (Stage 2
complete): its four items are done and measured, on the laptop (part A) and on one rented machine (part B), and
both full requests were proved again on a faster machine with SP1's released GPU server. By the owner's decision
the release and going public follow M12 (`DECISIONS.md`, D-017); whether they wait for Stage 3 is pending (P-10).
This is a research project: an item is here because of a measured result or an open question, and the order
changes when a result changes what matters. `README.md` carries a summary of this file; this file is the roadmap.

## How this roadmap is kept

- **One source.** This file is the roadmap. The copy in `README.md` is a summary of it with a link, and the two
  are changed in the same pull request.
- **Every stage has the same parts**: one line of goal; a state (done, in progress, planned or research); its
  result so far; its items as checkboxes.
- **Every item says three things**: what it is, why (the measured result or the question behind it), and what
  would move it up or down. Each open item is marked **now**, **next** or **later**, so re-ordering is a
  one-word edit.
- **It is reviewed after every measured result.** Each milestone's pull request updates it, and the date at
  the top says when it was last reviewed.
- **Items move.** A result may move an item to another stage, or turn a planned item into research. The item
  keeps its line, and the move is noted on it.
- **Nothing is deleted.** A finished item stays ticked in its stage. A dropped item goes to "Dropped, and why"
  at the end, with the date.
- **Anyone can propose an item** once the repository is public, through an issue labelled `roadmap`. The owner
  decides whether it enters; the issue is linked from the item.
- **An estimate has a script under `model/` behind it, or it says "not estimated yet".**
- An item is done when its result is written into a record under `research/runs/`, or into `docs/` or
  `specs/`, and logged in `research/log.md`. A result that contradicts a document changes the document in the
  same pull request. Anything that spends money states the cost first and needs the owner's go-ahead.

The stages are those of `README.md`. The numbered milestones (M0 to M13) are how the work was done; they are
named here and in the records, with the plan of each in `BUILD-PLAN.md`. Of the two models named below, GPT-2 124M
was released by OpenAI under its Modified MIT License, and Gemma 3 270M is Google's model, released under the
Gemma Terms of Use (https://ai.google.dev/gemma/terms) with the Gemma Prohibited Use Policy;
`scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by both.

## Stage 1: the whole model as ordinary code in the zkVM

**Goal:** the baseline: what a general-purpose zkVM costs when the model is just a program. **State: done**,
and kept as the baseline. **Result:** measured on 16 + 16 tokens; the full request is projected at
5.38 x 10^6 to 7.99 x 10^6 times serving (`python3 -I model/serving.py --design1`).

- [x] The toolchain spike: SP1 installs and runs on the development machine, and its licence and that of its
      GPU prover allow research use and publishing measurements (M0, 21 Nov 2026).
      `../research/runs/M0-exit-test.md`.
- [x] The integer GPT-2 124M run as ordinary code inside SP1's executor, 16 + 16 tokens (M2, 22 Nov 2026):
      24,147,804,228 cycles, 97.26 % of them in the matrix products (measured; share derived).
      `../research/runs/M2-exit-test.md`.
- [x] The full request projected from that run and from the rates of the proofs of stage 2: 46 to 69 hours of
      proving on one L40S (projected; never run on that request, never proved).
- [ ] **later.** Decide whether stage 1 stays the loop as compiled, 7 instructions per multiply-add read in
      the guest's disassembly, or gets the hand-unrolled loop that its first estimate assumed
      (`../docs/01-baseline.md`, section 5). *Why:* it only matters for the comparison of stage 2 with stage 1.
      *Moves up if:* a published comparison of the stages needs a tighter baseline.

## Stage 2: check the matrix products, keep the GPU busy, and more

**Goal:** the largest cut that changes nothing in the zkVM: the guest checks every matrix product by a random
projection instead of computing it. **State: done for two models; its last items were milestone M12, done on
28 Nov 2026, before the release (`DECISIONS.md`, D-017).** **Result:** the lowest multiple of each model on the full request is 8.02 x 10^4 times serving for GPT-2 124M
(M9, the program before M12, served on another machine than its proof) and 1.11 x 10^5 for Gemma 3 270M (the
program of M12, proved and served on one machine with SP1 as released); `README.md` leads with these
(`DECISIONS.md`, D-018). The programs of M12 were proved on two machines (derived; one proof each): on the
machine of the exit test, with a patched build of SP1's GPU server, which is not SP1's code and showed no gain
(the zkVM, its proof system and its verifier are SP1's own), 9.93 x 10^4 and 1.27 x 10^5; and on a faster
machine with SP1's released GPU server, 9.32 x 10^4 and 1.11 x 10^5. By the programs before M12 proved again
on a short request, the first of those machines took 1.328 and 1.191 times as long as the machines of M9 and
M10, and the second 0.992 and 0.921 times. At that ratio the full request of Gemma 3 270M takes 0.896 times
the time of M10's and that of GPT-2 124M 1.000 times M9's (projected, one pair of runs each): no gain in
proving time is shown for GPT-2 124M's full request, and its newest multiple is above M9's because the faster
machine also serves faster (`../research/runs/M12-exit-test.md`, `../research/runs/M12-full-requests.md`).

Done:

- [x] An integer GPT-2 124M with two implementations that agree bit for bit, and its fidelity: the float
      model's top token at 98.13 % of 1,070 positions (M1, 22 Nov 2026). `../research/runs/M1-exit-test.md`.
- [x] The check of every product, Freivalds' check, as a library in the guest: 7.40 times fewer cycles than the
      same program computing the products, on 16 + 16 tokens; the full request runs in the executor (M3,
      22 Nov 2026). `../research/runs/M3-exit-test.md`.
- [x] The guessed instruction counts of `model/designs.py` replaced by rates derived from the measured cycles
      of the checked guest (M3): 18 to 20 cycles per multiply-accumulate of the check, 19.08 per other value.
- [x] Tamper tests: each of 27 changed inputs refused for its reason (M4, 22 Nov 2026). No security claim
      follows. `../research/runs/M4-exit-test.md`.
- [x] A command that proves and a verifier; the first proofs of GPT-2 124M, of 16 + 16 and 64 + 64 tokens (M5,
      22 and 23 Nov 2026); the full request in 6,358.076 s, 2.05 x 10^5 times serving (M6, 23 Nov 2026).
      `../research/runs/M5-exit-test.md`, `../research/runs/M6-exit-test.md`.
- [x] The time to serve GPT-2 124M on the same model of card, so that the multiple can be stated (23 Nov 2026).
      `../research/runs/serving-time.md`.
- [x] How hints and weights are bound: SHA-256 kept at first (`DECISIONS.md`, D-009), then the hints by SP1's
      Poseidon2 (D-011); a failed check stays a panic, exit code 1 (D-010).
- [x] A cheaper guest: the hints and the logits digest hashed with Poseidon2, the code outside the products
      tuned: 31.00 % less prover gas on the full request (M7, 24 Nov 2026), proved in 4,673.533 s,
      1.51 x 10^5 (M8, 24 Nov 2026). `../research/runs/M7-exit-test.md`, `../research/runs/M8-exit-test.md`.
- [x] The GPU fed: SP1's GPU server read in its source, a machine with more CPUs, SP1's own settings and eight
      core workers: the full request in 2,484.701 s, 8.02 x 10^4 (M9, 24 Nov 2026 UTC). With SP1's defaults the GPU
      was idle mostly while the server's one permit was free. `../research/runs/M9-exit-test.md`.
- [x] A second architecture, Gemma 3 270M, by the same SP1 and the same verifier code: the full request in
      5,254.337 s, 1.20 x 10^5 (M10, 26 Nov 2026). The check gained two generic functions; no existing line of
      it changed. `../research/runs/M10-exit-test.md`.
- [x] **M12 (item 1), done 28 Nov 2026: no gain measured.** The patch of SP1's GPU server that its source suggests: wait for a shard's host traces before
      taking the card's permit, so that another proof can use the card meanwhile
      (`../research/evidence/sp1-findings.md`, section H15). *Why:* with eight core workers the permit is held
      98.8 to 99.5 % of the proving time, but the GPU's mean utilisation was 74 to 76 % in the samples; how much
      of the time inside the permit the card computes is not established. *Moves up if:* a run with the
      server's timings shows the permit held while the card waits. *Moves down if:* it needs a build of SP1
      from source that cannot be kept in step with releases. It changes SP1, so it changes what "unmodified
      zkVM" means for the rows that use it; say so there.
      *State, 28 Nov 2026 (M12, part A):* made ready and not run. The patch is a tracked file,
      `../patches/sp1-gpu-server-v6.10.0-permit.patch`; it applies to SP1's source at the release commit, and its
      two added functions compile and behave on their own. It was not built: the laptop has no CUDA, and
      part B, which builds it on the rented machine and measures it, is not done.
      *Result, 28 Nov 2026 (M12, part B):* built on the rented machine in 354 s and measured on 16 + 16 tokens,
      both models: 0.996 times the time of the released server (derived from four proofs, one of each), with
      the permit held 98.2 to 99.0 % of the time by either. A difference of 0.4 % between one run of each shows
      nothing. Eight pinned buffers for the core prover took 1.029 times the patched build's own time. The
      machine's script went on with the patched build, so the batches and the full requests of M12 are proofs
      made with it, and the documents say so beside them. Whether to keep the patch is the owner's decision.
- [x] **M12 (item 2), done 28 Nov 2026.** Several requests in one proof. *Why:* the pass over the weight matrices, hashing the weights
      file and the fixed cost of a proof are paid once per proof, and from 16 + 16 to 512 + 512 tokens proving
      grew 6.07 times where serving grew 74.3 times (derived, GPT-2 124M). SPEC-0002, section 10, says how the
      challenges would be shared; it was not built. *Moves up if:* a use needs many short requests. *Needs:*
      a change to the claim (SPEC-0001) and so to both programs.
      *State, 28 Nov 2026 (M12, part A):* built for both models and measured in SP1's executor, not yet proved on
      a GPU. A batch of eight requests of 16 + 16 tokens costs 5.13 times less prover gas per request than one
      alone for GPT-2 124M and 5.11 times less for Gemma 3 270M; two full requests of GPT-2 124M in one run
      1.11 times less each (derived from measured runs, `python3 -I ../model/m12_stage2.py`). The claim has a
      version field and the verifier takes one request file for each request. The inference-proofs documents do
      not require one proof per request and do not say outright that one proof may cover several
      (`../research/evidence/benchmark-batching.md`). `../research/runs/M12-exit-test.md`.
      *Result, 28 Nov 2026 (M12, part B):* proved for both models: eight requests of 16 + 16 tokens in one proof
      took 109.928 s per request for GPT-2 124M and 246.809 s for Gemma 3 270M, 4.883 and 4.708 times cheaper
      than one such request proved alone on the same machine (derived, each of two proofs, all four made with
      the patched GPU server of item 1). Two full requests
      of Gemma 3 270M in one run take 1.12 times less prover gas each in the executor; no batch of full requests
      was proved. Not built: anything that decides which requests go into a proof.
- [x] **M12 (item 3), done 28 Nov 2026** (moved from later on 28 Nov 2026, the owner's decision, D-017). Rework the check's
      pass over the head matrix, in an order that reuses memory within a shard. *Why:* for Gemma 3 270M's
      262,144 rows it touches new memory words in every shard, and the proofs took 1.498 and 1.186 times
      GPT-2's time scaled by prover gas (derived; `../research/evidence/sp1-findings.md`, section H16). It
      changes both programs and their keys, and its gain is not measured.
      *State, 28 Nov 2026 (M12, part A):* built: the pass over every weight matrix, not the head's alone, goes
      block after block of 1,024 rows. Every value it computes is the value of the old order, on every weight
      matrix of both models (measured). In the executor one request costs 1.0 to 5.7 % fewer cycles and 0.8 to
      3.1 % less prover gas than before (derived). What it was made for, fewer shards in a proof of Gemma 3 270M,
      the executor does not report: part B measures it. `../research/runs/M12-exit-test.md`.
      *Result, 28 Nov 2026 (M12, part B):* on one machine, 16 + 16 tokens, the program of M12, which holds
      items 2 and 3 together, against the program before: Gemma 3 270M's proof was cut into 1,230 shards where
      it had 1,873 and took 0.705 times the time; GPT-2 124M's into 559 where it had 594, 0.953 times the time
      (derived, each of two proofs; no program with item 3 alone was proved). With the programs of M12
      the two models take the same seconds per unit of prover gas on that machine.
- [x] **M12 (item 4), done 28 Nov 2026**, as the programs of M9 and M10 proved again on M12's machine. One proof of GPT-2
      124M on the kind of machine of Gemma's proofs. *Why:* the two models were
      proved on different machines, so how much of the 2.115 between the two full requests is the machine is
      not known. Needs a rented GPU: a stated cost and a go-ahead first.
      *State, 28 Nov 2026 (M12, part A):* not done; it is part B. The baseline commit, built in a fresh clone,
      gives the programs of M9 and M10 byte for byte, and the script that proves them on the machine is written.
      *Result, 28 Nov 2026 (M12, part B):* the programs of M9 and M10 proved 16 + 16 tokens on M12's machine in
      567.112 s and 1,652.159 s, 1.328 and 1.191 times their times at M9 and M10 (derived, one proof on each
      machine). With both models on one machine and the programs of M12, Gemma 3 270M's full request took 1.767
      times GPT-2 124M's time for 1.780 times the prover gas: the 2.115 between the proofs of M10 and M9 was the
      machine and the pass that item 3 changed, as far as one pair of proofs shows.
      *After the exit test, 28 Nov 2026:* the same on a third machine, with SP1's released GPU server: 423.634 s
      and 1,278.247 s for the programs before M12, 0.992 and 0.921 times their times at M9 and M10, and Gemma
      3 270M's full request in 1.760 times GPT-2 124M's time for 1.780 times the prover gas
      (`../research/runs/M12-full-requests.md`).

Open:

- [ ] **later** (moved from next on 28 Nov 2026, D-017: left out of M12, because once requests are batched the
      hash is paid once per batch and would save about one or two percent of a full request, estimate). The
      weights file hashed with Poseidon2 instead of SHA-256. *Why:* hashing the weights is
      2.32 % of the cycles of GPT-2's full request (derived, M7) and more of its prover gas, and it grows with
      the model: Gemma 3 270M's file is 2.133 times as large. *Against it:* the commitment would no longer be
      what `shasum -a 256` prints (D-009, D-011). The owner's decision; it changes both programs.
- [ ] **later.** Find out which property of a rented machine sets the proving time. *Why:* the control of M12
      showed its machine proving the same programs 1.328 and 1.191 times as slowly as those of M9 and M10, a
      second machine 1.052 times (GPT-2 124M) and a third 0.992 and 0.921 times. The containers had quotas of
      30.72, 53.76 and 40.96 CPUs, M9's 40.96 and M10's 30.60, so the quota alone does not explain it; the
      first machine's container was held back by its quota in 708 of 5,813 periods of the control of GPT-2
      124M, the third's in 24 of 4,318, M9's in 31 of 4,367 (measured). Not established: the cause. Since
      28 Nov 2026 the machine's script can prove the control first and stop on a slow machine
      (`scripts/m12-gpu-all.sh --gate-control`), which is how the third machine was found. A faster machine
      also serves faster, so it does not lower a multiple by itself. *Moves up if:* a proving time matters more
      than the next stage. Needs a rented GPU: a stated cost and a go-ahead first.
- [ ] **later.** Serve the models with a tuned set-up, or find out what serving waited for. *Why:* the GPU was
      at 90 % utilisation or more in 4 of 1,335 samples of GPT-2's serving run (measured, count derived), so the
      serving side of the multiple may be slow, which makes the multiple look better than it is. Needs a GPU.
- [ ] **later.** More of the code outside the products. *Why:* after M7 it is still the largest part of
      GPT-2's full request, 36.63 % of the cycles (derived). *Moves up if:* stage 3 is delayed.
      Measured again at M12 with the new programs: 36.95 % of the cycles of GPT-2 124M's full request and
      31.72 % of Gemma 3 270M's, whose code between the products was never tuned and takes 1.38 times as many
      cycles per position, for a model of other sizes (derived, `python3 -I ../model/m12_stage2.py`).

## Stage 3: an inner-product precompile, and better compatibility with different models

**Goal:** one operation added to the zkVM, once, for the sums that the check still does instruction by
instruction; and a shorter path from a model to its guest program. **State: costed, not built (milestone M13,
29 Nov 2026).** **Result:** SP1's own 256-bit multiply-add in place of the sums took 0.856 and 0.847 times the
cycles but 1.110 and 1.087 times the prover gas of the full requests of GPT-2 124M and Gemma 3 270M (measured in
SP1's executor); a dedicated table projects to 1.17 to 1.46 and 1.15 to 1.38 times less prover gas, 6.38 x 10^4 to
7.95 x 10^4 and 8.05 x 10^4 to 9.68 x 10^4 times serving at the rates of the machine of the newest proofs, and at
most about 1.62 and 1.51 times less gas if the sums cost nothing and every row of memory stays (projected, `python3 -I
../model/m13_precompile.py`; `../research/runs/M13-exit-test.md`). The rough estimate for Llama 3.1 8B in
`../docs/02-designs.md` is not re-based.

- [x] **M13, done 29 Nov 2026** (moved from next on 29 Nov 2026, the owner's decision, D-019). Cost one
      inner-product precompile through SP1's memory model, and measure the path that SP1 as released allows, its
      256-bit multiply-add, in the executor (`BUILD-PLAN.md`, "Milestone M13"). *Why:* the sums and the pass were
      37.24 % and 11.64 % of the cycles of GPT-2 124M's full request and 31.74 % and 15.70 % of Gemma 3 270M's
      (`python3 -I ../model/m12_stage2.py`). *Result:* above. In gas the ceiling is lower than in cycles (1.62
      against 1.96, 1.51 against 1.90) because the loops cost 0.900 and 0.904 PGU a cycle, below the run's 1.150
      and 1.273. SP1's source, read for it (`../research/evidence/sp1-findings.md`, H17), corrected three points of
      the plan's reading: the 256-bit call's events stay in their shard, so it pays no extra row when an
      instruction next touches its words; the verifier of compressed proofs reads its root from
      `vk-artifacts/verifier_vks.bin`; and not every table has a user twin, which only SP1's mode `mprotect`
      needs. Beside the plan: SP1 counts a fixed number of rows for each call of a table.
- [ ] **later** (was next, if the owner decided to; not now, the owner's decision of 29 Nov 2026, D-020). Build the
      table, in a fork of SP1. *Moves up if:* the rest of a run shrinks so that the sums are a larger share of it, or
      SP1 offers a way to add a table without a fork. *Depended on:* the owner (D-019), with M13's
      projection and the planning session's bar of 1.3 times less prover gas on the full request of one model: met
      at the projection's lower bound for both models (1.46 and 1.38), still for GPT-2 124M (1.35) and not for Gemma
      3 270M (1.28) if a table paid the gas that the method leaves unexplained in the variant, and not at the upper
      bound (1.17 and 1.15). *What it
      takes:* a fork of SP1's executor, core machine, map of recursion keys (185,862 keys in the release, counted)
      and verifier; about 6.5 to 10.5 days on the laptop and 3 to 4 GPU-hours (estimates,
      `../docs/02-designs.md`, "From design 2 to design 3"). Proofs made with it verify only with the fork's
      verifier, and every figure made with it says so.
- [ ] **next.** A third architecture, of another family. *Why:* two models show that the check's interface had
      the first model's sizes built in; a third shows whether the two functions added for the second are
      enough (`../ADDING-A-MODEL.md`).
- [ ] **later.** Fewer steps and less code to add a model: a model described once, from which the sizes of the
      specification, the converter and the guest's shapes follow. *Why:* the second model took 565 lines of
      specification, 1,693 of Python and 916 of model code beside its tests
      (`python3 -I model/m10_touched.py`). *Moves up if:* the third model repeats most of the second's.
- [ ] **with each model.** `../ADDING-A-MODEL.md` kept current.

## Stage 4: a tensor unit, with the weights outside the VM

**Goal:** a small fixed set of tensor operations beside the zkVM, with matrix multiplication over weights kept
in committed memory outside the VM, and ordinary code as glue and fallback. **State: research.** **Result: not
estimated yet.** `../docs/02-designs.md` calls its own figure for this stage ("10^3 to 10^4 class") the least
certain of all.

- [ ] **next.** The design note on where tensors live (`../docs/05-open-questions.md`, Q20). *Why:* the two
      answers, in the zkVM's memory or outside it, differ by about 40 times in the estimate, and decide whether
      this is still a general-purpose zkVM.
- [ ] **later.** Larger models, such as Llama 3.1 8B with one layer per proof. *Why:* the question is asked for
      models of that size; everything measured so far is on models of 124 and 270 million parameters.
- [ ] **later.** Further items as the research finds them.

## Across the stages

- [ ] **now.** Write out the soundness argument for the challenge that the guest derives itself, and have it
      read by someone else (`../docs/05-open-questions.md`, Q8 and Q9). *Why:* no security claim can be made
      before it; SPEC-0002, section 9, is a sketch.
- [ ] **next.** Decide what fidelity is acceptable, on which measure and which text (Q22). *Why:* the integer
      models agree with their float models' top token at 98.13 % and 95.85 % of the positions of 20 short
      prompts; whether that is the measure to hold a model to is open.
- [ ] **next.** A listing on the inference-proofs benchmark, through its public inclusion issue; first list
      what the benchmark requires of a system (`DIRECTIONS.md`, F). *Why:* the yardstick is that benchmark's,
      and the multiples here are of one L40S over one L40S, not its figure.
- [ ] **later.** A second zkVM, to show that the guest library is portable.
- [ ] **later.** Zero knowledge: whether hiding the weights is in scope (`DECISIONS.md`, P-6).
- [ ] **after M12** (moved from now on 28 Nov 2026, D-017; M11 is done up to what only the owner does). Going
      public (M11): every box of `PUBLIC-RELEASE-CHECKLIST.md`, the README by stages, the guides, the licence.
      The release `v0.1.0` carries the newest proof of each model, by the programs of M12 with SP1 as released
      (`../research/runs/M12-full-requests.md`). What only the owner does: merge, the release `v0.1.0` with the two proofs, the
      switch to public, the description and topics, issues, and the decision on history.
- [x] The repository's name and licence (`DECISIONS.md`, D-012 and D-013, 26 Nov 2026).
- [x] Whether times measured on a rented machine may be published, and whether a rental index may stay
      (`DECISIONS.md`, D-014, 26 Nov 2026): the times stay, with no provider named; the index and every figure
      computed from it were taken out at M11.
- [x] The card to rent checked against NVIDIA's driver licence, and the rental provider's terms read, before
      anything was rented (22 Nov 2026; `../research/evidence/sp1-findings.md`, section H13).

## Dropped, and why

Nothing yet.

## The phases before this roadmap was kept by stage

Until 27 Nov 2026 this file listed phases and a backlog. Every item of that backlog is above, in its stage.

| Phase | Goal | State |
|---|---|---|
| 0. Collect | everything known is in the repository: baseline, designs, prior art, sources, draft specs | done, 20 Nov 2026 |
| 1. Choose | one direction, the first model, the first zkVM | done, 21 Nov 2026: design 2 on GPT-2 124M, on SP1 (`DECISIONS.md`, D-006 and D-007) |
| 2. Go public | the repository is safe and clear for strangers | M11; switching to public is the owner's action |
| 3. Build | the first prover, milestones M0 to M6 | done, 23 Nov 2026 (`BUILD-PLAN.md`) |
| 4. Scale or stop | decide from measured cost what comes next | open: on 24 Nov 2026 the owner chose to cut the cost of stage 2 first (M7 to M9), and on 26 Nov 2026 a second architecture before going public (M10) |
