# Roadmap

Updated 20 Nov 2026. This is a research project: each phase ends with a decision, and the backlog is
re-ordered whenever a result changes what matters.

## Phases

| Phase | Goal | Ends when |
|---|---|---|
| 0. Collect | everything known is in the repository: baseline, designs, prior art, sources, draft specs | this first commit |
| 1. Choose | one direction from `docs/04-directions.md` is chosen, with the zkVM and the first model | decisions P-3, P-4, P-5 in `DECISIONS.md` are made |
| 2. Go public | the repository is safe and clear for strangers | every box in `PUBLIC-RELEASE-CHECKLIST.md` is ticked; target about 27 Nov 2026, owner's call |
| 3. First measurement | the assumed instruction counts are replaced by counted ones, with no GPU | Q1, Q2, Q3 of `docs/05-open-questions.md` are settled |
| 4. First proof | a real small model proved end to end on one zkVM, with tamper tests | a verifier accepts the honest proof and rejects a changed weight, prompt and reply |
| 5. Scale or stop | decide from the measured cost whether to go to a larger model, a precompile, or stop | a written verdict |

Phases 1 and 2 can run in either order. Nothing in phase 3 costs money. Phase 4 needs a stated GPU budget and
a go-ahead before any rental.

## Backlog

### Now

- [ ] Decide the repository name and licence (P-1, P-2).
- [ ] Read the licence file of each zkVM's GPU prover (Q18).
- [ ] One-page zkVM comparison ending in a choice (direction G).
- [ ] Count instructions for real nonlinear loops and for the check's field arithmetic (Q1, Q2).
- [ ] Write out the soundness argument for the in-guest challenge (Q8) and have it read by someone else.

### Next

- [ ] Pick the integer scheme and measure fidelity for the first model (direction E).
- [ ] A guest program for one layer with the checked matmul; read the cycle counter (direction B).
- [ ] List what the inference-proofs benchmark requires of a system (direction F).
- [ ] Update `docs/02-designs.md` with counted figures; regrade them from "rough estimate" to "derived".

### Later

- [ ] GPT-2 124M end to end on one zkVM, with tamper tests and a cost per reply.
- [ ] Paper costing of one inner-product precompile through each zkVM's memory model (direction C).
- [ ] Design note on where tensors live for a tensor extension (direction D, Q20).
- [ ] A second zkVM, to show the guest library is portable.
- [ ] Llama 3.1 8B, one layer per proof.

## Rules for the backlog

- An item is done when its result is written into `docs/` or `specs/` and logged in `research/log.md`.
- A result that contradicts a document changes the document in the same pull request.
- Anything that spends money states the cost first.
