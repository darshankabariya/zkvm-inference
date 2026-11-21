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

### D-007. First zkVM: SP1 (21 Nov 2026)

The first prover is built on SP1, at release 6.10.0 (commit `d83ed91`) until a milestone needs a newer one.
This settles P-4. Why: the reasons of `docs/04-zkvm-choice.md` (64-bit registers, address space for a whole
model, no stated limit on one execution, a published cost model, a CUDA prover), and milestone M0 passed
with nothing that argues for a switch. The evidence:

- Licence: SP1 and its GPU prover, including the prebuilt `sp1-gpu-server` binary, are "MIT OR Apache-2.0".
  Research use and publishing measurements are allowed; no clause concerns benchmarks. A reading of the
  texts, not legal advice (`research/evidence/sp1-findings.md`, section H1).
- It installs without `sudo` and its executor runs on the development machine, an arm64 Mac.
- A guest read 100 MB of input in 96 cycles, summed it and hashed it; the sum and the SHA-256 digest
  equalled the native values. A hint was passed, checked and, when wrong, rejected.
- The executor runs 6.1 x 10^7 to 1.0 x 10^8 cycles per second with gas estimation, so the cycle counts
  that milestones M2 to M4 need take minutes, not hours.

All measured on 21 Nov 2026 in SP1's local executor, except the 96 cycles, which is derived as the
difference between two measured runs; nothing was proved (`research/runs/M0-exit-test.md`).
Not covered by this decision: that SP1's GPU prover handles this workload. That is milestone M5.
Also not covered: which GPU the prover may be rented on. NVIDIA's driver licence, which the proving host
needs, limits GeForce drivers to hardware the user owns and excludes data-centre deployment (its section
2.8), and the plan assumes rented RTX 5090 cards. To be checked before M5 (`plan/ARCHITECTURE.md`, risk 5;
`research/evidence/sp1-findings.md`, section H1).
Reopen if: proving at M5 fails for a reason specific to SP1, or the plan moves to design 3
(`docs/04-zkvm-choice.md`, "What would change the choice"). ZisK remains the alternative.

## Pending

| Id | Decision | Options | Needed by |
|---|---|---|---|
| P-1 | Repository name | `zkvm-inference` is a working name | before going public |
| P-2 | Licence | Apache-2.0, MIT, or dual | before going public |
| P-6 | Is hiding the weights in scope? | no (first version), later, or required | before any security statement |
| P-7 | Integer scheme | reuse a published one or define one | milestone M1 |
| P-8 | How the hints and weights are bound | SHA-256 as drafted, another hash SP1 accelerates, or hashing 32-bit words without byte swapping; raised by M0, where SHA-256 cost 3.4 cycles but 12.7 PGU per byte (derived from a measured run; `docs/05-open-questions.md`, Q3) | milestone M3 |
