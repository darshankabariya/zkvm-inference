# zkvm-inference

Research project. The question: **can a general-purpose zkVM prove language-model inference at a useful cost,
so that a new model or a new architecture needs no new prover?**

Status, 21 Nov 2026: research notes, a cost model, draft specifications, a build plan, and the first
milestone of the build. There is no prover code yet and nothing here has been run on a GPU. The first build
is decided: design 2 below, on GPT-2 124M, in SP1. Milestone M0, a toolchain spike, has passed: SP1 6.10.0 is
installed and its executor runs the spike programs in `spike/m0/` on a laptop (see "What has been run").
Every number carries a grade (see "How numbers are graded").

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
any zkVM, and none of them was run to produce the table above.

## What has been run

Milestone M0, 21 Nov 2026: SP1 6.10.0 (commit `d83ed91`), local executor only, on an Apple M4 Pro laptop.
Nothing was proved. Commands and output: [`research/runs/M0-exit-test.md`](research/runs/M0-exit-test.md).
These are measurements of this project's spike programs, not a benchmark of SP1.

| Question | Result | Grade |
|---|---|---|
| May SP1 and its GPU prover be used for research, and measurements published? | Yes: "MIT OR Apache-2.0", no clause on benchmarks (a reading of the texts, not legal advice). Open for the first proof: NVIDIA's driver licence limits GeForce drivers to hardware the user owns, outside data centres, and the plan assumes rented RTX 5090 cards ([`docs/05-open-questions.md`](docs/05-open-questions.md), Q18) | read from the licence files |
| Does a trivial guest run? | 1,112 cycles | measured |
| Reading 100 MB of input in the guest | 96 cycles at any size; summing it 4.00 cycles per byte; SHA-256 3.41 cycles per byte; sum and digest equal the native values | derived from the measured cycle counts; the equality is measured |
| The same in SP1's prover gas | 4.29 PGU per byte to sum, 12.69 PGU per byte to hash; the report leaves out a further 1.39 PGU-equivalent per byte of memory rows | derived from the measured gas; the last figure derived from SP1's column counts |
| Passing a hint | an honest hint is accepted, a wrong one makes the guest exit with code 1 | measured |
| One multiply-accumulate in the field 2^61 - 1 | 11 cycles for int8 x field with lazy reduction, 19 for the two products of a two-challenge check, 8.6 to 22 for field x field | measured as the difference between two runs; a spike on toy loops |
| Executor speed | 6.1 x 10^7 to 1.0 x 10^8 cycles per second with gas estimation on | measured, one run each; over the recorded runs of a case the wall time varied by 0.4 to 3.9 %, and by 16.0 % for the largest case |

What this means for the estimates is in [`docs/05-open-questions.md`](docs/05-open-questions.md), "What
milestone M0 measured". The estimates in the table above are unchanged.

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
model/           the cost model: model.py (baseline), designs.py (design estimates), kernels/ (RISC-V loops),
                 m0_sp1.py (figures derived from the M0 run)
spike/m0/        milestone M0: throwaway SP1 guest and host programs for the toolchain spike
scripts/         test-all.sh runs every test; m0-exit-test.sh is the M0 exit test; m0-extra-runs.sh
                 repeats its large runs and tries larger inputs; install-protoc.sh
research/        log of what was done, evidence files with quotes from each zkVM's sources, and runs/,
                 the transcripts of milestone exit tests
attachments/     local copies of fetched pages; not tracked (see attachments/README.md)
```

## Set up

The cost model needs only Python 3. The SP1 spike needs more; everything installs without `sudo`.

| Need | For | How |
|---|---|---|
| Python 3 | the cost model | any recent version; the scripts use only the standard library |
| Rust, with `rustup` | all Rust code | https://rustup.rs ; SP1 6.10.0 needs Rust 1.91.1 or newer |
| SP1 toolchain 6.10.0 | `spike/m0` | `curl -L https://sp1up.succinct.xyz \| bash`, then `sp1up --version v6.10.0` |
| `protoc` | building SP1's crates | `scripts/install-protoc.sh`, or any `protoc` on your `PATH` |

What the SP1 installer does, as read before running it (details in `research/evidence/sp1-findings.md`,
section H2): the first command puts the `sp1up` script in `~/.sp1/bin` and adds that folder to your shell
profile; `sp1up` downloads `cargo-prove` (49 MB on disk) and a Rust toolchain with the RISC-V target (1.0 GB,
linked into `rustup` as `succinct`). 1.3 GB under `~/.sp1` in all. Read the scripts yourself before piping
them into a shell. `scripts/install-protoc.sh` downloads `protoc` 29.4 (8.4 MB unpacked) from the protobuf
project's release page into `.tools/` inside this checkout and checks its SHA-256. The sizes were measured
on the development machine (`research/runs/M0-exit-test.md`, section 2); all but the first are as `du`
prints them, in powers of 1024.

No GPU, Docker or account is needed. Tested on arm64 macOS only.

## Run the tests

```
scripts/test-all.sh            # every test in the repository
scripts/test-all.sh --quick    # the same without the full-size M0 runs
scripts/m0-exit-test.sh        # the exit test of milestone M0 on its own
```

`test-all.sh` runs the three cost-model scripts, the kernel test in `model/kernels`, the field-arithmetic
unit tests and the host-side checks of `spike/m0` (guest results against native values at small sizes), and
then the M0 exit test at full size (100 MB of input, one million field products). A passing run ends with
`ALL TESTS PASSED`; the exit test alone ends with `M0 EXIT TEST PASSED`.

Measured on an Apple M4 Pro with 24 GB of memory (`research/runs/M0-exit-test.md`, section 6):

| Run of `scripts/test-all.sh` | Wall time | Largest process, resident memory |
|---|---|---|
| first run in a fresh clone; also compiles the SP1 SDK and leaves 1.6 GB of build output under `spike/m0` (as `du` prints it) | 89 s, and 104 s in a second clone | 7.49 GB (first clone only) |
| once built | 37 s | 8.33 GB |
| once built, `--quick` | 2 s | 0.82 GB |

The first runs had the crates already downloaded. In the full runs the largest process is the exit test's
100 MB hash-and-sum run. Its peak memory footprint, which also counts compressed pages, was 8.10 to
9.24 GB over nine recorded runs (section 8 of the same file).

## Reproduce the numbers

```
python3 -I model/model.py      # operation counts, cycles, per-zkVM multiples (docs/01)
python3 -I model/designs.py    # design 2 to 4 estimates and the GPT-2 sizing (docs/02)
python3 -I model/m0_sp1.py     # per-byte costs, memory rows and projections from the M0 run (docs/05)
```

`m0_sp1.py` takes its measured inputs from the recorded run, `research/runs/M0-exit-test.md`. To derive the
same figures from a run of your own: `scripts/m0-exit-test.sh > my-run.txt`, then
`python3 -I model/m0_sp1.py my-run.txt`. `scripts/m0-extra-runs.sh` makes the repeated and larger runs of
section 7 of that file; append its output to `my-run.txt` to get the ranges over them as well.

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
