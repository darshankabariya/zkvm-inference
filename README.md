# zkvm-inference

Research project. The question: **can a general-purpose zkVM prove language-model inference at a useful cost,
so that a new model or a new architecture needs no new prover?**

Status, 21 Nov 2026: research notes, a cost model, draft specifications and a build plan. There is no prover
code yet and nothing here has been run on a GPU. The first build is decided: design 2 below, on GPT-2 124M. Every number carries a grade (see "How numbers are graded").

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
| 2. Guest checks each matmul with a random projection instead of computing it | none | about 10^5 | rough estimate, two unmeasured assumptions |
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
any zkVM, and none of them was run for this work.

## Repository map

```
README.md        this file
CLAUDE.md        rules for AI coding sessions in this repository
docs/            00 question and yardstick, 01 baseline, 02 designs, 03 prior art,
                 04 choice of zkVM, 05 open questions, 06 sources, FAQ, explainer.html;
                 docs/README.md is the research map: start there
specs/           draft specifications (what a proof states; the checked matmul)
plan/            roadmap, decisions, architecture and build plan of the first prover, earlier candidate
                 directions, prompts for the research and build sessions,
                 checklist before going public
model/           the cost model: model.py (baseline), designs.py (design estimates), kernels/ (RISC-V loops)
research/        log of what was done, and evidence files with quotes from each zkVM's sources
attachments/     local copies of fetched pages; not tracked (see attachments/README.md)
```

## Reproduce the numbers

```
python3 -I model/model.py      # operation counts, cycles, per-zkVM multiples (docs/01)
python3 -I model/designs.py    # design 2 to 4 estimates and the GPT-2 sizing (docs/02)
```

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
and the stele and tessera design documents. Full list with links and dates: [`docs/06-sources.md`](docs/06-sources.md).

## Licence

Not chosen yet. It will be set before the repository is made public (`plan/PUBLIC-RELEASE-CHECKLIST.md`).
