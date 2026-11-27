# Roadmap

Updated 24 Nov 2026, twice, and 26 Nov 2026. This is a research project: each phase ends with a decision, and the backlog is
re-ordered whenever a result changes what matters.

## Phases

| Phase | Goal | State |
|---|---|---|
| 0. Collect | everything known is in the repository: baseline, designs, prior art, sources, draft specs | done, 20 Nov 2026 |
| 1. Choose | one direction, the first model, the first zkVM | done, 21 Nov 2026: design 2 on GPT-2 124M (`DECISIONS.md`, D-006), on SP1, confirmed at milestone M0 (D-007) |
| 2. Go public | the repository is safe and clear for strangers | open. On 26 Nov 2026 the owner set the order: first a second architecture (milestone M10), then the review and the README by stages (milestone M11), every box in `PUBLIC-RELEASE-CHECKLIST.md`; name and licence decided (`DECISIONS.md`, D-012 to D-015). Switching to public stays the owner's action |
| 3. Build | the first prover, milestones M0 to M6 | done, 23 Nov 2026. M0 passed on 21 Nov 2026, M1, M2, M3 and M4 on 22 Nov 2026, M5 on 23 Nov 2026: a proof of GPT-2 124M on the request of 16 + 16 tokens, and a second one on 64 + 64, made on a rented GPU and verified without one. M6 on 23 Nov 2026: the full request of 512 + 512 tokens, proved once in 6358.076 s on one rented L40S and verified without a GPU (measured); `BUILD-PLAN.md` |
| 4. Scale or stop | decide from measured cost: a larger model, a precompile (design 3), or stop | open. The serving time of GPT-2 124M was measured on 23 Nov 2026 on the card of the proofs: the full request's multiple is 2.05 x 10^5, one L40S over one L40S (derived; `../research/runs/serving-time.md`). On 24 Nov 2026 the owner chose to cut the cost of design 2 first, without a precompile: milestones M7 (a cheaper guest, in the executor) and M8 (the cheaper guest on a GPU, and why the GPU waits) in `BUILD-PLAN.md`; design 3 is set aside |

Phases 2 and 3 are independent. M0 to M4 and part A of M5 cost no money and are done. Part B of M5 and M6 are
done and were made on rented GPUs; what they cost is not recorded here.

## Backlog

### Now

- [x] M0: toolchain spike and the licence of the first zkVM's GPU prover (`BUILD-PLAN.md`). Passed on
      21 Nov 2026 (`../research/runs/M0-exit-test.md`).
- [x] Decide how hints and weights are bound, now that hashing with SHA-256 in SP1 is known to cost 3.72
      units of prover gas per cycle, against 1.07 for a plain summing loop (derived at M0; P-8, Q3). The
      checked guest of M3 uses SHA-256: 14.03 % of the cycles of a full request and 36.87 % of the prover
      gas the run reported, the gas of the hashes taken from the M0 rate (measured, derived and projected;
      the figures are beside P-8 in `DECISIONS.md`). Decided by the owner on 23 Nov 2026: SHA-256 stays,
      first a prover that works and optimisation later (`DECISIONS.md`, D-009).
- [x] Decide the repository name and licence (P-1, P-2). Decided by the owner on 26 Nov 2026: `zkvm-inference`,
      MIT OR Apache-2.0 (`DECISIONS.md`, D-012 and D-013).
- [x] M10: a second architecture, Gemma 3 270M (the owner's choice), proved with the same prover (`BUILD-PLAN.md`).
      Passed, 26 Nov 2026: the full request in 5,254.337 s on one L40S, 1.20 x 10^5 times its serving cost
      (`../research/runs/M10-exit-test.md`).
- [ ] M11: going public, after M10 (`BUILD-PLAN.md`; updated on 27 Nov 2026 with what M10 found).
- [ ] Write out the soundness argument for the in-guest challenge (Q8, Q9) and have it read by someone else.

### Next

- [x] M1: integer model with a fidelity report (`BUILD-PLAN.md`). Passed on 22 Nov 2026
      (`../research/runs/M1-exit-test.md`).
- [ ] Decide what fidelity is acceptable, and on which measure and text (Q22). M1 measured top-token
      agreement on 20 short prompts; whether that is the measure to hold the model to is a question of
      direction, for the research session.
- [x] M2: the plain guest (`BUILD-PLAN.md`). Passed on 22 Nov 2026
      (`../research/runs/M2-exit-test.md`).
- [x] M3: the checked guest (`BUILD-PLAN.md`). Passed on 22 Nov 2026
      (`../research/runs/M3-exit-test.md`).
- [x] M4: tamper tests on GPT-2 124M (`BUILD-PLAN.md`). Passed on 22 Nov 2026
      (`../research/runs/M4-exit-test.md`).
- [x] Decide which exit code a failed check of the guest ends with: a panic, exit code 1, as built, or
      SP1's code 3 for a prover's bad input (P-9). What SP1's source says, and what a verifier must
      require of the exit code either way, was read at M4 (`../research/evidence/sp1-findings.md`,
      section H11). Decided on 23 Nov 2026: exit code 1 stays (`DECISIONS.md`, D-010).
- [x] Replace the guessed instruction counts in `model/designs.py` with measured ones; regrade the design 2
      figures in `docs/02-designs.md`. Done at M3 for GPT-2 124M: the cycles per multiply-accumulate of
      the check, per hinted value and per other value are derived from the measured cycles of the checked
      guest, and the cycles of design 2 on a full request are measured. For Llama 3.1 8B the figures are
      projected, with the cost per other value still assumed (`../docs/02-designs.md`).
- [ ] Decide whether the code outside the matrix products is worth tuning: it is now the largest part
      of design 2 on GPT-2, 38.08 % of the cycles of a full request (derived, M3). A question of
      direction: for the research session.
- [ ] Decide whether design 1 stays the loop as compiled, 7 instructions per multiply-add read in the
      guest's disassembly and 7.010 cycles derived from the measured run,
      or gets the hand-unrolled loop that its estimate assumes (`../docs/01-baseline.md`, section 5). It
      only matters for the comparison of design 2 with design 1. A question of direction: for the
      research session.
- [ ] List what the inference-proofs benchmark requires of a system (`DIRECTIONS.md`, F).

### Later

- [x] Before M5: check the GPU to rent against section 2.8 of NVIDIA's driver licence, which limits
      GeForce drivers to owned hardware outside data centres, and read the rental provider's terms
      (`ARCHITECTURE.md`, risk 5; Q18). Done on 22 Nov 2026 for an NVIDIA L40S
      (`../research/evidence/sp1-findings.md`, section H13); not an approval to rent. The cost figures
      still assume another card: a question of direction, for the research session.
- [x] M5, part A: the command that proves, the verifier, a real proof of a synthetic model on the CPU, the
      scripts for the GPU machine (`../research/runs/M5-exit-test.md`). Done on 22 Nov 2026.
- [ ] Decide whether a proving time measured on the rented machine may be published, in view of the
      provider's clause on benchmarks (section H13 of the SP1 findings). For the owner. Part B's figures are
      in this repository since 23 Nov 2026, so the decision comes before the repository goes public.
- [ ] Decide whether the rental index behind the money figures stays, in view of the provider's clause on
      prices: ethproofs makes it from that provider's offers (the same section). For the owner, before the
      repository goes public.
- [x] M5, part B: a proof of GPT-2 124M on the request of 16 + 16 tokens, on a rented GPU, and after it one on
      the request of 64 + 64 (`../research/runs/M5-exit-test.md`). Recorded on 23 Nov 2026.
- [x] M6: the full request of 512 + 512 tokens. Projected at 7,108 s of proving by cycles and 7,206 s by
      prover gas from the proof of 16 + 16 tokens, and at 7,025 s and 7,118 s from that of 64 + 64
      (projected); proved on 23 Nov 2026 in 6358.076 s (measured), 0.882 to 0.905 times those (derived)
      (`../research/runs/M6-exit-test.md`).
- [x] Measure the time to serve GPT-2 124M on the request of 512 + 512 tokens, on the card of the proofs or
      on the benchmark's, so that its cost-versus-serving multiple can be stated. Done on 23 Nov 2026 on the
      card of the proofs, after a stated cost and the owner's go-ahead: 0.0310 GPU-seconds per reply at full
      load with vLLM, so a multiple of 2.05 x 10^5 for the full request, and 1.02 x 10^6 and 2.51 x 10^6 for
      the two short ones (derived; `../research/runs/serving-time.md`).
- [ ] Serve GPT-2 124M with a tuned set-up, or find out what the serving waited for: the GPU was at 90 %
      utilisation or more in 4 of 1,335 samples (samples measured, count derived), so the serving side of the multiple may be slow.
      Needs a GPU.
- [ ] Find out what limits the proving rate on a GPU machine: at part B of M5 the GPU was at 0 % in 75 of
      205 samples of one proof and in 99 of 281 of the other, and at M6 in 317 of 1241 (measured); at M8 in
      24.3 % of the samples of the full request, at 46.4 % utilisation on average (derived). Planned on
      25 Nov 2026 as milestone M9 (`BUILD-PLAN.md`): SP1's GPU server read in its source, then a better machine
      and SP1's settings tried on 16 + 16 tokens, and the best configuration on the full request; at most
      US$10.
- [x] M7: a cheaper guest in the executor: the hints, and the logits digest, hashed with Poseidon2
      (`DECISIONS.md`, D-011), and the code outside the products tuned (`BUILD-PLAN.md`). $0. Done 24 Nov 2026:
      31.00 % less prover gas and 14.80 % fewer cycles on the full request than the program of M3 (derived;
      `../research/runs/M7-exit-test.md`).
- [x] M8: the M7 program proved on a GPU, 16 + 16 and 512 + 512 tokens only, with the CPU and GPU sampled to
      find out what the proving waits for (`BUILD-PLAN.md`). Done 24 Nov 2026: the full request in 4673.533 s of
      proving, 0.735 times the program of M3, and a multiple of serving cost of 1.51 x 10^5 (measured and derived;
      `../research/runs/M8-exit-test.md`); what the GPU waits for is not established. Later GPU work was to go to
      another provider; on 25 Nov 2026 the owner kept the provider of M5 to M8, through a second account, so
      its terms of H13 still apply (M9).
- [x] M9: feed the GPU: a better machine and SP1's settings, after reading SP1's GPU server in its source
      (`BUILD-PLAN.md`). Done 25 Nov 2026: the full request in 2484.701 s of proving, 0.532 times M8, and a multiple
      of serving cost of 8.02 x 10^4, on another machine with eight core workers (measured and derived; one proof
      each; `../research/runs/M9-exit-test.md`); with SP1's defaults the GPU was idle mostly while the server's one
      permit was free.
- [ ] Decide whether to rework the check's pass over the head matrix: for Gemma 3 270M's 262,144 rows it touches
      new memory words in every shard, and the proofs took 1.498 and 1.186 times GPT-2's time scaled by prover gas
      (derived; `../research/evidence/sp1-findings.md`, H16). It changes both programs and their keys, and its gain
      is not measured. For the owner, after going public.
- [ ] One proof of GPT-2 124M on the kind of machine of M10's proofs, to separate the machine from the model in the
      2.115 between the two full requests (M10's record, "Open, for the owner"). Needs a GPU.
- [ ] Paper costing of one inner-product precompile through a zkVM's memory model (design 3). Set aside on
      24 Nov 2026 by the owner, after M7 and M8.
- [ ] Design note on where tensors live for a tensor extension (design 4, Q20).
- [ ] A second zkVM, to show the guest library is portable.
- [ ] Llama 3.1 8B, one layer per proof.

## Rules for the backlog

- An item is done when its result is written into `docs/` or `specs/` and logged in `research/log.md`.
- A result that contradicts a document changes the document in the same pull request.
- Anything that spends money states the cost first.
