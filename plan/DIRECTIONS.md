# Directions

**Status, 21 Nov 2026:** decided. Direction B (design 2) on GPT-2 124M is the first build (`DECISIONS.md`,
D-006). Directions A, E and G became its early milestones (`BUILD-PLAN.md`), and G's comparison is
`docs/04-zkvm-choice.md`. C, D and F remain open for later. The text below is kept as written, but for two
costs that were stated in dollars at a rental index and are stated in GPU time since 27 Nov 2026 (`DECISIONS.md`,
D-014).

Candidate directions after the collection phase. The plan is to choose **one** and take it to a result
(`ROADMAP.md`). Each entry says what it tests, the first step, what it costs, when it is done, and what
could sink it. Costs are estimates.

## A. Measure the baseline for real

- **Tests:** whether the derived design-1 figures hold. Today they rest on static instruction counts and on
  other people's rates.
- **First step:** a small integer forward pass (one transformer layer, then GPT-2 124M) as a guest program;
  read the cycle counter of one zkVM's executor. No GPU needed.
- **Then:** prove one slice on a rented GPU and compare cycles per second with the published rate.
- **Cost:** days of work; cycle counts cost nothing; a GPU slice is minutes to hours of one GPU
  (`docs/02-designs.md`, GPT-2 table).
- **Done when:** instructions per multiply-accumulate and cycles per second for this workload are measured on
  at least one zkVM, and `docs/01-baseline.md` is updated with the grade "measured".
- **Risk:** low. It produces a number either way.

## B. The checked-matmul guest library (design 2)

- **Tests:** whether "check, do not compute" delivers the estimated factor of 100 to 300 with no prover
  change.
- **First step:** implement the check of `specs/SPEC-0002-checked-matmul.md` for one weight matrix as guest
  code; count cycles per field multiply-accumulate; compare with the assumed 15.
- **Then:** one full layer with hints; then GPT-2 end to end.
- **Cost:** one to three weeks to a first end-to-end proof of a small model; under an hour of GPU time per
  GPT-2 reply.
- **Done when:** a verifier accepts a proof for a real small model and rejects a tampered weight, prompt and
  reply; the cost per reply is measured.
- **Risk:** the soundness argument for the in-guest challenge needs writing and review; hint handling and
  memory limits may cost more cycles than assumed.

## C. One inner-product precompile (design 3)

- **Tests:** what a single model-independent precompile buys over B, and what it costs through the VM's
  memory model.
- **First step:** on paper, cost one precompile call per zkVM from its documented mechanism (extension,
  syscall, delegation), including reads and writes of operands through VM memory.
- **Cost:** paper analysis in days; an implementation is a zkVM contribution of weeks and needs the
  maintainers' agreement to land.
- **Done when:** the per-element cost is derived for at least two zkVMs, or one prototype measures it.
- **Risk:** the estimates in `docs/02-designs.md` say the gain over B is only 3 to 5 times.

## D. A tensor extension with ordinary-code fallback (design 4)

- **Tests:** whether a small fixed set of tensor precompiles reaches 10^3 to 10^4 while keeping the fallback.
- **First step:** decide where tensors live (VM memory or a separate committed store) and derive the cost of
  each choice; the two anchors in `docs/02-designs.md` differ by a factor of 40.
- **Cost:** a design document first; an implementation is months.
- **Done when:** a written design with a derived cost per operation, reviewed against a hand-built prover's
  measured figures.
- **Risk:** the result may be an operation-library prover with a VM attached, and the VM part may add little.

## E. Integer model semantics and fidelity (needed by every direction)

- **Tests:** which integer version of a model to prove, and how close it stays to the original.
- **First step:** pick an existing public integer or quantised scheme rather than inventing one; measure
  top-token agreement with the original on the benchmark's prompts.
- **Done when:** one model has a documented integer forward pass with a fidelity figure.
- **Risk:** this is its own field; scope it to "good enough to be honest about", not to state of the art.

## F. Fit with the inference-proofs benchmark

- **Tests:** what a system must provide to be run by the benchmark (six checks: run, model, prompt, reply,
  verify without weights, fidelity) and whether a zkVM-based prover can meet them.
- **First step:** read the benchmark's adapter and submission documents and list the requirements.
- **Done when:** a requirements list exists, with each item marked met, feasible or open.
- **Note:** nothing about this fit has been checked yet.

## G. Choice of zkVM

- **Tests:** which zkVM to build on first.
- **Inputs already collected** (`docs/01-baseline.md` section 3): instruction set and word size, guest memory,
  unit-of-proof limits, memory-checking scheme, extension mechanism, published throughput.
- **Still to collect:** the licence of each GPU prover, how hints are passed, how proofs of separate
  segments are joined, and what a first-time user needs to install.
- **Done when:** a one-page comparison ends with a choice and its reasons in `DECISIONS.md`.

## How the directions depend on each other

```
E (integer model) ---> A (measure baseline) ---> B (checked matmul) ---> C (one precompile) ---> D (tensor extension)
G (choice of zkVM) --/                               \--> F (benchmark fit)
```

A and G are cheap and inform everything else. B is the direction that matches the thesis exactly: full
generality with no prover change.
