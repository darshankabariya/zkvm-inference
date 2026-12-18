# The guest programs, as built

The ELF files of the three guest programs that the verifiers accept proofs of: the first design's `intgpt2-guest`
(GPT-2 124M) and `intgemma3-guest` (Gemma 3 270M, Google's model, released under the Gemma Terms of Use,
https://ai.google.dev/gemma/terms; whoever runs `scripts/m10-setup.sh` is bound by them), and, since 9 Dec 2026,
build B's `tensor-model-guest` (a whole request: GPT-2 124M's until 11 Dec 2026, since then of every model a
description names, `descriptions/`). Each is the file whose size and SHA-256 its verifier's `program.txt` records:

| File | Bytes | SHA-256 | Recorded in |
|---|---|---|---|
| `intgpt2-guest` | 206,464 | `7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae` | `crates/verifier/program.txt` |
| `intgemma3-guest` | 223,344 | `452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db` | `crates/verifier-gemma3/program.txt` |
| `tensor-model-guest` | 1,622,640 | `c3bb3e474eaded855d65387e0df68bb8ec6b4b42f1a8ec8f3986e292ce892325` | `crates/tensor-model-verifier/program.txt` |

**Why they are tracked.** `crates/sp1`, the command that proves, holds both programs: its build reads them with
SP1's `include_elf!` (`crates/sp1/src/lib.rs`). Building them needs SP1's toolchain (`sp1up`), and the build was
held to one program across folders of one machine only (`crates/README.md`, "The guest program and the folder of
the checkout"). With these two files, a machine without that toolchain builds the same command from a public
commit: for example a container built without network access after its downloads, as a benchmark builds the
programs it runs. `scripts/m5-gpu-setup.sh` has done the same since milestone M5 with the files of its bundle.

**How to use them.**

```
scripts/place-programs.sh            # checks both against program.txt, then copies each where the build reads it
SP1_SKIP_PROGRAM_BUILD=true cargo build --release --locked --manifest-path crates/sp1/Cargo.toml --features cuda
crates/sp1/target/release/intgpt2-sp1 program     # the line of the recorded program
```

`scripts/place-programs.sh --check` checks only; `tests/programs/test_programs.py` runs it, and refuses a changed
copy. A proof made with a program that is not the recorded one is refused by the verifier for its key
(`program`), whatever file was used.

**Build B's file** is checked by the script and not placed. `crates/tensor-host`, whose build reads it, reads two
more programs that are never recorded (the slice's and the block's, milestones M15 and M17), so it builds with SP1's
toolchain, or with the three files of a bundle of `scripts/m20-bundle.sh`, as the rented machines of milestones M20
to M27 did (`scripts/m20-gpu.sh`). The file is tracked so that the proofs of build B are tied to a file anyone can
read and hash: `crates/tensor-model-verifier/tests/record.rs` holds it to `program.txt` and to the program that
the last exit test of the whole request ran (milestone M33's), and `crates/tensor-host/tests/program.rs` holds the
build to both. The program was recorded again at milestones M28, M29, M30 and M33; a checkout of `72f5df1`, `65cc899`
or `61a87bc` has M28's, M29's or M30's. No SP1 proof was made of M28's or M29's program. M27's proof verifies at
`a7ec9be`, and M32's three proofs, of M30's program, at `61a87bc`; both are refused here as another program's. The
first SP1 proof of M33's program is M34's, of GPT-2 124M's full request on one H200 (13 Dec 2026,
`research/runs/M34-h200.md`), which the release `v0.2.0` names; M35's five proofs (15 Dec 2026,
`research/runs/M35-h200.md`) are of the same program and are not published.

**Where they come from.** The first two were built by `crates/sp1/build.rs` with SP1's toolchain 6.10.0 on the
development machine, from the sources of this repository, and copied here on 1 Dec 2026, unchanged. The third was
built by `crates/tensor-host/build.rs` in the same way for milestone M24, is the program that milestones M24 to M27
ran (their records' line `RESULT model_program`), and was copied here on 9 Dec 2026, unchanged. They hold no
weights, no hints and no proof, and no path of the machine that built them (`crates/sp1/tests/program.rs` requires
that of the first two; for the third, `crates/tensor-host/build.rs` writes the paths under fixed names, and the
file's strings were read on 9 Dec 2026).

**When a guest changes.** A new program comes with a new `program.txt` (`CLAUDE.md`, "The two guest programs" and "Build B's recorded program"),
and its file here is replaced in the same pull request; `tests/programs/test_programs.py` fails until it is.
