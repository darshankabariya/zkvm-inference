# crates/tensor-gpu: the bench of roadmap item 13

Build B's prover passes for an NVIDIA card, so that the times its estimate rests on (Q26) can be measured on one L40S
and one H200 (`plan/ROADMAP.md`, item 13; D-025). It is a bench, not a prover: each pass runs on synthetic input, is
checked bit for bit against the host's code, and is timed at the size of a full request's column. It ran once on one
L40S and once on one H200, on 7 Dec 2026 (milestone M16,
[`research/runs/M16-cards.md`](../../research/runs/M16-cards.md)): on each card the 29 checks of `bench check` passed
before `bench time` took its times.

## What is here

| Path | What it holds |
|---|---|
| `include/zk/` | the code that both the card and the host compile: the Goldilocks field and its extension of degree 2 (`field.cuh`), SHA-256 over rows of elements (`sha256.cuh`), the two permutations (`perm.cuh`), leaves and tree nodes (`merkle.cuh`), the encoding (`encode.cuh`), the rounds and folds of the sumchecks (`rounds.cuh`), and whole passes on the host (`host_ref.hpp`) |
| `ffi/host.cpp`, `build.rs`, `src/lib.rs` | the host's build of `include/zk/`, with a C interface, compiled by the crate `cc` |
| `tests/agree.rs` | the host's code against the CPU prover of `crates/tensor`, bit for bit |
| `cuda/bench.cu` | the kernels, and the program `bench` with three modes: `info`, `check`, `time` |
| `cuda/stub/` | declarations of the CUDA and cuBLAS names `bench.cu` uses, for clang's syntax check without NVIDIA's headers; written for this repository, never linked or run |

## How it is checked

1. `cargo test --release` here: the host's code (`include/zk/`, through `ffi/host.cpp`) gives what the CPU prover
   gives, for every function the kernels call and for whole passes: the field's operations, SHA-256 (with three
   vectors of FIPS 180-4), the stand-in permutation of the prover's tests, leaves and trees, the encoding at seven
   heights, the folds and the table of the equality polynomial, a round and a whole lookup argument, the
   zero-check of the first slice, the batching, and an opening with its trees.
2. clang's syntax check of `cuda/bench.cu` for compute capabilities 8.9 and 9.0, on the card's side and the host's,
   with warnings as errors (`scripts/m16-local.sh`). It finds what the language refuses, not what nvcc or a card
   does.
3. `bench check` on the card, the first step of `scripts/m16-gpu.sh`: each kernel against the host's code at small
   sizes, and the 8-bit product exact against integer sums on sampled entries, with operands that take its sums past
   2^24, where a float of 32 bits would lose low bits, and with a product taken in two pieces. A card on which it
   fails gives no times. Field arithmetic is exact, so the order in which a card adds its terms does not change a
   result.
4. `tests/m16/test_scripts.py`, which `scripts/m16-local.sh` runs: `scripts/m16-gpu.sh` rehearsed in a made-up
   bundle with stand-ins for nvidia-smi, nvcc, taskset and the bench, to its last line and into
   `model/m16_cards.py`, and stopped at each step. It shows that the script's steps follow one another, and nothing
   about a card.

Steps 1, 2 and 4 run on a laptop; step 3 needs a card.

## What `bench time` times

The median and the least of 5 runs after one not counted, each with CUDA's events: the rates of single operations
(each thread four independent chains, in registers); a copy through memory; the encoding of a column of 2^24 into
2^25 (Möbius transform, then the number-theoretic transform); one block of SHA-256 over 2^25 rows of eight
codewords, the last block of rows of 210 columns, the leaves and the tree; the zero-check of the first slice on 2^24
points, with the conversion of its committed values and the table of the equality polynomial; a lookup argument of
2^24 leaves; the batching over 2^24 elements; the combination of 8 columns and an opening of a codeword of 2^25 with
its trees; values cut into cells; and the 8-bit product (cuBLAS, 32-bit sums, in pieces of at most 65,536 columns
because of a known issue in NVIDIA's release notes of CUDA 13.0 Update 2) at the layer shapes of GPT-2 124M and
Gemma 3 270M on 1,024 positions, its operands large so that the entries it checks pass 2^24 where k allows. Every
round's sums are copied back to the host before the next challenge, as a prover's transcript needs.
`model/m16_cards.py` turns the times into the projected time of a full request.

## What goes to a rented machine, and the control

`scripts/m16-bundle.sh` packs the files the run reads and nothing else of this repository (`scripts/m16-paths.sh`):
`include/`, `cuda/bench.cu`, `scripts/m16-gpu.sh`, the script that decides about the card with the file it sources, and
the licences. With `--with-sp1` it adds the bundle of milestone M5 for SP1's smallest compressed proof, made without the
documents, the plan, the records, the scripts under `model/` and the crates of build B. That proof is Q28 on the H200.
On the L40S it is the control: its time over the 1.606 s of M12's third machine, whose serving time the L40S's multiples
divide by, is printed beside them. The H200's multiple divides by a serving time that is asserted, and has no control. A
run ends with `M16 GPU DONE` or `M16 GPU STOPPED: ...` as the last line of its log, with the results packed either way.

## What it is not

- Not tuned. The kernels are written to be read and checked; a time is what this code takes.
- Not SP1's Poseidon2. The permutation `Shape` has its rounds, layers and S-box
  (`research/evidence/sp1-findings.md`, H21) with constants of its own; no constant of SP1's permutation is in this
  repository. Its general diagonal costs at least what SP1's does.
- Not a transcript. The challenges come from SplitMix64 on a counter, the same on the card and the host.
- No security claim, of the passes or of anything they would prove.

Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms); the
bench uses only its layer shapes, and whoever runs `scripts/m10-setup.sh` is bound by those terms.

## Build and run

On a laptop: `scripts/m16-local.sh`. On a card, from the bundle of `scripts/m16-bundle.sh`: `bash m16-gpu.sh`
(`BUILDING.md`, "M16"). By hand, with the CUDA toolkit 12.8 or later:

```
nvcc -O3 -std=c++17 -arch=sm_89 -Iinclude cuda/bench.cu -lcublas -o bench    # sm_90 for an H200
./bench check && ./bench time
```

The crate depends on `cc` 1.11.3 (with `find-msvc-tools` 0.1.15 and `shlex` 2.0.1), all under MIT OR Apache-2.0,
read on 7 Dec 2026, and as a test on `crates/tensor`. It is its own workspace.
