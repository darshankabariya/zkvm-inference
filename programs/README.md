# The two guest programs, as built

The ELF files of the two guest programs that the verifiers accept proofs of: `intgpt2-guest` (GPT-2 124M) and
`intgemma3-guest` (Gemma 3 270M). Each is the file whose size and SHA-256 its verifier's `program.txt` records:

| File | Bytes | SHA-256 | Recorded in |
|---|---|---|---|
| `intgpt2-guest` | 206,464 | `7a0edb4884947c4f130abf306d0d6824838587b7113274ca730d7afe5b2b08ae` | `crates/verifier/program.txt` |
| `intgemma3-guest` | 223,344 | `452ebb60747c0d6c26af8822b7df122c86e9073560834ae8d6f6898621e420db` | `crates/verifier-gemma3/program.txt` |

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

**Where they come from.** Built by `crates/sp1/build.rs` with SP1's toolchain 6.10.0 on the development machine,
from the sources of this repository, and copied here on 1 Dec 2026, unchanged. They hold no weights, no hints and
no proof, and no path of the machine that built them (`crates/sp1/tests/program.rs` requires that of the built
file).

**When a guest changes.** A new program comes with a new `program.txt` (`CLAUDE.md`, "The two guest programs"),
and its file here is replaced in the same pull request; `tests/programs/test_programs.py` fails until it is.
