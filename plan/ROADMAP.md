# Roadmap

Updated 22 Nov 2026. This is a research project: each phase ends with a decision, and the backlog is
re-ordered whenever a result changes what matters.

## Phases

| Phase | Goal | State |
|---|---|---|
| 0. Collect | everything known is in the repository: baseline, designs, prior art, sources, draft specs | done, 20 Nov 2026 |
| 1. Choose | one direction, the first model, the first zkVM | done, 21 Nov 2026: design 2 on GPT-2 124M (`DECISIONS.md`, D-006), on SP1, confirmed at milestone M0 (D-007) |
| 2. Go public | the repository is safe and clear for strangers | open; every box in `PUBLIC-RELEASE-CHECKLIST.md`; target about 27 Nov 2026, owner's call |
| 3. Build | the first prover, milestones M0 to M6 | M0 passed on 21 Nov 2026, M1 and M2 on 22 Nov 2026; M3 is next; `BUILD-PLAN.md` |
| 4. Scale or stop | decide from measured cost: a larger model, a precompile (design 3), or stop | after M6 |

Phases 2 and 3 are independent. M0 to M4 cost no money. M5 and M6 need a stated GPU budget and a go-ahead.

## Backlog

### Now

- [x] M0: toolchain spike and the licence of the first zkVM's GPU prover (`BUILD-PLAN.md`). Passed on
      21 Nov 2026 (`../research/runs/M0-exit-test.md`).
- [ ] Decide how hints and weights are bound, now that hashing with SHA-256 in SP1 is known to cost 3.72
      units of prover gas per cycle, against 1.07 for a plain summing loop (derived at M0; P-8, Q3). A
      question of direction: for the research session.
- [ ] Decide the repository name and licence (P-1, P-2).
- [ ] Write out the soundness argument for the in-guest challenge (Q8, Q9) and have it read by someone else.

### Next

- [x] M1: integer model with a fidelity report (`BUILD-PLAN.md`). Passed on 22 Nov 2026
      (`../research/runs/M1-exit-test.md`).
- [ ] Decide what fidelity is acceptable, and on which measure and text (Q22). M1 measured top-token
      agreement on 20 short prompts; whether that is the measure to hold the model to is a question of
      direction, for the research session.
- [x] M2: the plain guest (`BUILD-PLAN.md`). Passed on 22 Nov 2026
      (`../research/runs/M2-exit-test.md`).
- [ ] M3 and M4: checked guest, tamper tests.
- [ ] Replace the guessed instruction counts in `model/designs.py` with measured ones; regrade the design 2
      figures in `docs/02-designs.md` from "rough estimate" to "derived". M2 gave a first figure for the
      values outside the products, from the plain guest; the replacement waits for M3.
- [ ] Decide whether design 1 stays the loop as compiled, now measured at 7 instructions per multiply-add,
      or gets the hand-unrolled loop that its estimate assumes (`../docs/01-baseline.md`, section 5). It
      only matters for the comparison of design 2 with design 1. A question of direction: for the
      research session.
- [ ] List what the inference-proofs benchmark requires of a system (`DIRECTIONS.md`, F).

### Later

- [ ] Before M5: check the GPU to rent against section 2.8 of NVIDIA's driver licence, which limits
      GeForce drivers to owned hardware outside data centres, and read the rental provider's terms
      (`ARCHITECTURE.md`, risk 5; Q18). If it changes the card, the cost figures change with it: a
      question of direction, for the research session.
- [ ] M5 and M6: a real proof, then the full request.
- [ ] Paper costing of one inner-product precompile through a zkVM's memory model (design 3).
- [ ] Design note on where tensors live for a tensor extension (design 4, Q20).
- [ ] A second zkVM, to show the guest library is portable.
- [ ] Llama 3.1 8B, one layer per proof.

## Rules for the backlog

- An item is done when its result is written into `docs/` or `specs/` and logged in `research/log.md`.
- A result that contradicts a document changes the document in the same pull request.
- Anything that spends money states the cost first.
