# Decisions

Newest last. A decision records what was chosen, why, and what would reopen it.

## Made

### D-001. Start with research notes, not code (20 Nov 2026)

The repository begins with the baseline, the designs, prior art, sources and draft specifications. Prover
code comes after a direction is chosen. Why: the cost estimates differ by orders of magnitude between
designs, and the cheap measurements that separate them need no prover code. Reopen if: never; this describes
the starting point.

### D-002. Public-bound from the first commit (20 Nov 2026)

The repository starts private and is meant to become public within about a week. Because history is kept,
every commit must already be publishable. Third-party pages, papers and data are cited, not copied; local
copies stay in the ignored `attachments/raw/`. Why: copyright, size, and no clean-up of history later.
Reopen if: the repository is to stay private for good.

### D-003. Every number carries a grade and a source (20 Nov 2026)

Measured, derived, projected or asserted, with a link and a date or commit, or a script in `model/`. Why: the
subject invites confident numbers that turn out to compare different things. Reopen if: never.

### D-004. The yardstick is the inference-proofs "cost vs serving" multiple (20 Nov 2026)

Why: it is public, precisely defined, and already carries measured figures for hand-built provers. Limit: it
is per H200 and no zkVM has a published rate on one. Reopen if: a better public yardstick appears.

### D-005. Estimates about other systems are not benchmarks of them (20 Nov 2026)

The baseline prices a workload the zkVMs were not designed for, from their published rates. Documents say so
wherever a figure could be read as a ranking. Why: fairness, and accuracy.

### D-006. First build: design 2 on GPT-2 124M (21 Nov 2026)

The first prover uses design 2 (the guest checks each matmul by random projection) on GPT-2 124M. Why: no
prover change, so it matches the thesis; the model is small and released under OpenAI's Modified MIT License; estimated compute is
under a dollar per reply. Architecture in `plan/ARCHITECTURE.md`, milestones in `plan/BUILD-PLAN.md`.
Reopen if: a stop rule in the build plan fires. This settles P-3 and P-5.

## Pending

| Id | Decision | Options | Needed by |
|---|---|---|---|
| P-1 | Repository name | `zkvm-inference` is a working name | before going public |
| P-2 | Licence | Apache-2.0, MIT, or dual | before going public |
| P-4 | First zkVM | SP1 proposed; confirmed or replaced at milestone M0 after its GPU prover licence is read | milestone M0 |
| P-6 | Is hiding the weights in scope? | no (first version), later, or required | before any security statement |
| P-7 | Integer scheme | reuse a published one or define one | milestone M1 |
