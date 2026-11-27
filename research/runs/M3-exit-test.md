# M3 exit test: transcript

Date: 22 Nov 2026. Milestone M3 of `plan/BUILD-PLAN.md` (the checked guest, design 2). **Result:
passed.** The stop rule of M3 did not fire: checked mode took 22,108,731,834 cycles for the request of
512 + 512 tokens (measured, section 4), against a limit of 2.6 x 10^11.

Changed on 27 Nov 2026, at milestone M11, on decision D-014 (`plan/DECISIONS.md`): in section 6, the nine lines of
`model/designs.py` that gave a rental cost in dollars beside a GPU time are shown as the script prints them now,
without it. Nothing else of this record was changed; the commits before that one hold the lines as they were.

Everything below ran in SP1's local executor on a laptop. Nothing was proved and no GPU was used. These
figures are measurements of this project's guest program; they are not a benchmark of SP1. **No security
claim is made for the check** that mode checked applies to its hints: `specs/SPEC-0002-checked-matmul.md`
is a draft that nobody has reviewed. What this file shows about the check is that honest hints pass and
that the changed hints of the tests are rejected.

**This is the third recording of this file.** The first was made at commits `2500e3c` and `bf9f831` and
is `git show f545b4f:research/runs/M3-exit-test.md`. A check of it, made from clean checkouts by
following its commands and not recorded in this repository, reported a prover gas that differed from
the recorded figure in its last digit for three requests, with every cycle count, region, opcode count
and digest the same. The cause was in the build of the guest: the program was not the same program in
every folder, and SP1's prover gas depends on the addresses its code lies at
(`research/evidence/sp1-findings.md`, section H10). The build was corrected in two steps, and the file
was recorded again after each:

- **First step**, commit `bbdcc00`. The compiler had written the path of the checkout into the program,
  and a longer path moved the code that lies after those strings. The build now has the compiler write
  fixed names. The second recording was made from that commit and is
  `git show 12d8518:research/runs/M3-exit-test.md`.
- **Second step**, commit `5a35ee1`. Built in a third folder, the program of the first step was still
  not the recorded one: the names of its symbols differed from folder to folder, and there what SP1
  loads differed too. The guest now reaches its three crates through links inside its workspace, which
  takes the folder out of those names, and the program is the same file in the three folders of this
  recording. This recording was made from that commit.

Section 8 runs the program as it was before the correction and as it was after the first step. What
differs between the three recordings:

| | First recording | Second recording | This recording | |
|---|---|---|---|---|
| Prover gas, 16 + 16 tokens, mode checked | 4,557,022,593 PGU | 4,557,022,592 PGU | 4,557,022,592 PGU | measured |
| Prover gas, 64 + 64 tokens, mode checked | 6,345,161,781 PGU | 6,345,161,780 PGU | 6,345,161,780 PGU | measured |
| Prover gas, 256 + 256 tokens, mode checked | 15,235,398,410 PGU | 15,235,398,410 PGU | 15,235,398,410 PGU | measured |
| Prover gas, 512 + 512 tokens, mode checked | 31,330,818,141 PGU | 31,330,818,140 PGU | 31,330,818,140 PGU | measured |
| Prover gas, 16 + 16 tokens, mode plain | 23,026,208,459 PGU | 23,026,208,459 PGU | 23,026,208,459 PGU | measured |
| The guest program | 205,496 bytes, with the path of its checkout in it | 204,536 bytes; another file in each of its two clones | 204,360 bytes; one file in its three folders | measured |

Every cycle count, region, opcode count, syscall count and digest is the same in the three recordings.
The code of the program is the same instructions at other addresses, which shows in the addresses of
the inner loops in section 4. Wall times and memory figures are new single runs and differ as single
runs do. Of the derived figures only those that take a wall time or a memory figure changed; the ratios
and shares that take the prover gas print the same digits (section 6).

The exit test has three clauses. Where each is shown:

| Clause | Evidence |
|---|---|
| Same request passes in checked mode | section 2, "Clause 1": the request of 16 + 16 tokens of the M2 exit test. The guest in mode checked exits with code 0, commits the claim it was given with mode 1, and commits the SHA-256 of the 804,112 logits that the native command prints, which is also the digest the plain guest committed at milestone M2 (`research/runs/M2-exit-test.md`, section 2); the script prints `IDENTICAL` and `ACCEPTED` |
| Cycle count recorded | section 2: the `RESULT` line, 3,260,186,740 cycles and 4,557,022,592 PGU, with the cycles per region (`REGION` lines) and per opcode |
| Measured instructions per field multiply and per other value replace the guesses in `model/designs.py` | section 3: 19.025, 18.020 and 26.551 cycles per multiply-accumulate of the check in its three parts and 19.52 cycles per other value on this request, and what `model/designs.py` prints when it reads those rates; section 6: the same for the request of 512 + 512 tokens, which is the run `model/designs.py` reads by default, and its full output |

What else the milestone was asked for, and where it is:

| Asked for | Evidence |
|---|---|
| Tests first: field arithmetic and challenge derivation against vectors made with Python integers; each check accepts honest values and rejects a changed one, natively | section 2, "Tests first, natively": the tests of `crates/check` and `crates/host` |
| The guest in mode checked on the synthetic models gives the digests of mode plain and of the native run; one wrong hinted value makes the guest fail | section 2, "Tests first, in the guest": the nine tests of `crates/sp1/tests/guest.rs` |
| The host command `witness`, and the order and encoding of the hints fixed in writing | section 2, "The witness"; `specs/SPEC-0002-checked-matmul.md`, section 8 |
| Total cycles and prover gas in mode checked beside mode plain | section 3, "the run"; section 4 has mode plain on the same request with the guest of this milestone; section 6 |
| Cycles of the pass over the weight matrices, of the per-token parts of the checks, of the attention checks, of hashing the hints, of deriving challenges, and of everything that is not a product | section 3, "where the cycles of the run go"; section 6 for the request of 512 + 512 tokens |
| Cycles per multiply-accumulate with numerator and denominator, per kind of operand; cycles per other value | section 3 |
| What binding by SHA-256 costs in cycles and in prover gas (decision P-8, not decided) | section 3, "what binding the weights and the hints by SHA-256 costs"; section 6 |
| The request of 512 + 512 tokens: an estimate first, then the run, going up in steps with the memory watched | section 3, "projected from this run"; section 4 |
| The inner loops of the guest, with the command that prints them | section 4, "The inner loops" |
| Bounds of every accumulation of the check | section 6, `python3 -I model/m3_bounds.py` |
| `scripts/test-all.sh` runs everything; how long it takes | section 5 |
| Asked for by the check of the first recording: the reported prover gas must come out the same in every clean checkout | sections 2, 5 and 8: three folders whose paths have different lengths build the same file of the guest program, and report the same cycles and PGU for the request that all three run; section 8 also has the program as it was built before the correction, and after its first step |

| | |
|---|---|
| Machine | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64. Printed under "Machine" in section 2 |
| Rust | rustc 1.99.0 (b940084d7 2026-09-28), cargo 1.99.0 |
| SP1 | release `v6.10.0`, commit `d83ed91f96701209613720708f36ffce0e98ed33`; `cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)`; crates `sp1-sdk` (with its feature `profiling`), `sp1-build` and `sp1-zkvm` 6.10.0 from crates.io |
| Guest compiler | the `succinct` toolchain, rustc 1.96.0-dev, target `riscv64im-succinct-zkvm-elf`; `opt-level = 3`, fat LTO, one codegen unit; dependencies as in `crates/guest/Cargo.lock` (`--locked`); `sha2` 0.10.9 patched for SP1's SHA-256 precompiles, also for `crates/check`; cargo's home and the repository root written under fixed names (`--remap-path-prefix`, `crates/sp1/build.rs`); `model`, `claim` and `check` reached through links inside the guest's workspace (`crates/guest/Cargo.toml`) |
| Guest program | 204,360 bytes, SHA-256 `8b2b9942...bf06` (in full in sections 2, 4, 5 and 8; `intgpt2-sp1 program` prints it). The same file in the three folders of this recording |
| protoc | libprotoc 29.4 |
| Python | 3.14.7 for the scripts under `model/`; the environment `convert/.venv` of milestone M1 for the set-up |
| Model | GPT-2 124M, Hugging Face repository `openai-community/gpt2` at revision `607a30d783dfa663caf39e06633721c8d4cfcd7e`, converted by `scripts/m1-setup.sh` into the integer weights file `out/gpt2-int.bin`: 128,057,104 bytes, SHA-256 `9143b1e2...500a` (in full in sections 1 and 2). Not tracked. Neither are the hints: they are results of the model's matrix products, written under `out/m3` |

How to read it:

- **Recorded at two commits of branch `m3-checked-guest-2026-11-22`, each in a fresh clone of this
  repository.** Sections 1 to 4 were recorded at commit `5a35ee1`
  (`5a35ee1d38b73f46e69086c31e957f98e01b1493`), in the order of the sections, between 07:17 and 07:31 on
  22 Nov 2026 local time. That commit holds every program and script this file runs. Sections 5 and 8
  were recorded afterwards in a second fresh clone, at the commit that added sections 1 to 4 of this
  file and changed documents; section 5 names it and shows that no program or script differs between
  the two. The split has a reason: `scripts/test-all.sh` runs `python3 -I model/designs.py` and
  `python3 -I model/m3_checked.py`, which read this file, so the suite could only be recorded once
  sections 1 to 4 existed. Section 6 is the output of the scripts under `model/` on this file with
  sections 5 and 8 in it.
- **The two clones lie in one folder, under names of different lengths, on purpose**: `clean`, whose
  path has 127 characters, and `another-place`, whose path has 135 (sections 1 and 5 print the lengths).
  Section 8 adds a third folder, whose path has 152. Before the correction the guest program built in
  two such folders was not the same program. A reader's folders will have other paths; apart from the
  second and third part of section 8, nothing in this file depends on them.
- Each clone had no downloaded files, no Python environment and no build output; what a command needed,
  the commands above it made. From outside the clone came the tools of `README.md`, "Set up" (Rust, uv,
  the SP1 toolchain), and the packages already in the caches of cargo and uv, so the times of the first
  runs do not include downloading crates or Python packages. The GPT-2 files were downloaded by the
  command shown.
- Commands are shown as run from the repository root. `<repo>` stands for the repository root and `~` for
  the home directory; that substitution was made with `sed` when the output was saved, and the scripts
  also make it themselves.
- **`PROGRAM` lines** are printed by `intgpt2-sp1 program` about the guest program that the command was
  built with: the size and the SHA-256 of its ELF file (`crates/README.md`, "The guest program and the
  folder of the checkout"). Cycle counts and PGU are figures of that program. A checkout that prints
  another line has built another program, and its figures may differ.
- **Cycles** are RISC-V instructions executed, `ecall` included: SP1's
  `ExecutionReport::total_instruction_count()`. **PGU** is SP1's prover gas, `ExecutionReport::gas()`.
  `research/runs/M0-exit-test.md`, section 5, shows what the gas leaves out.
- **Regions.** The `REGION` lines are the totals of SP1's cycle tracker for the regions the guest marks:
  cycles between the two markers of a region, and how often it was entered. `crates/README.md` lists what
  each region covers. `forward` contains the `product-` and `other-` regions; in mode checked a
  `product-` region contains the `take-`, `challenges-` and `weight-pass-` regions of the same product.
- **`CHECKED` lines** are printed by the native run of the check, which `intgpt2-sp1` makes on the same
  hints before it starts the guest: the hints it took, the pairs of challenges it derived and the
  multiply-accumulates it made, counted as it went.
- **One multiply-accumulate of the check** is one term of one sum of a check taken with both of its two
  challenge vectors: an integer times two field elements (`specs/SPEC-0002-checked-matmul.md`,
  section 5). One field multiplication with its addition is half of every figure per multiply-accumulate.
- Where a command is preceded by `/usr/bin/time -l`, the lines that tool prints are cut down to the wall
  time (`real`, seconds) and the maximum resident set size in bytes, which is that of the largest single
  process the command started. For a run of the guest, the peak memory footprint is kept as well; it
  also counts compressed pages. `scripts/m3-extra-runs.sh` runs each guest under that tool itself and
  prints the same three lines after it. GB means 10^9 bytes, except in the output of `du`, which counts
  in powers of 1024.
- Output is complete unless the text above a block says how it was trimmed.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in this file printed about its
  own run: cycle counts, PGU, the cycles and entries of a region, opcode and syscall counts, the counts
  of the `CHECKED` lines, digests, sizes, wall times, memory. *Derived*: arithmetic on measured figures
  or on the dimensions of the model, done by `model/m3_checked.py`, `model/designs.py` or
  `model/m3_bounds.py`: every count of multiply-accumulates and of nonlinear values, every figure per
  multiply-accumulate, per value or per byte, every share, the executor rates, the bounds. *Projected*:
  a rate applied to something that was not run or not measured: the request of 512 + 512 tokens as
  projected in section 3 before it was run, the prover gas of the hashes, which takes a rate of the M0
  run, design 1 on 512 + 512 tokens, which takes the M2 run, and every figure for Llama 3.1 8B.
  *Estimate*: the range that `model/designs.py` held before this milestone.
- Wall times and memory figures are single runs. The request of 16 + 16 tokens was run in mode checked
  twice, in sections 2 and 5, in the two clones; section 6 says whether cycles and PGU were the same.
- `python3 -I model/m3_checked.py` reads this file. It analyses the first execution in mode checked,
  which is the one of section 2, so its output starts with the derived figures of section 3; from the
  projection on, it also covers the runs of sections 4 and 5, and that part is shown in section 6. If
  this file is replaced by a new run, every derived figure follows.

## 1. Set-up

A fresh clone, then the two set-up commands a newcomer needs before the exit test: `protoc` for building
SP1's crates, and the set-up of milestone M1, which makes the Python environment, downloads GPT-2 124M
and converts it into the integer weights file. The SP1 toolchain was already installed, as recorded in
`research/runs/M0-exit-test.md`, section 2. The lines of `/usr/bin/time` are cut down as described above.
The command after `git status` prints the number of characters in the path of the clone.

```
$ git clone -q <the working copy of this repository> clean
$ cd clean
$ git checkout -q m3-checked-guest-2026-11-22
$ git rev-parse HEAD
5a35ee1d38b73f46e69086c31e957f98e01b1493
$ git status --short | wc -l
       0
$ pwd | tr -d '\n' | wc -c
     127
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ /usr/bin/time -l scripts/m1-setup.sh

=== 1/3 Python environment convert/.venv (uv sync)
Using CPython 3.14.7 interpreter at: /opt/homebrew/opt/python@3.14/bin/python3.14
Creating virtual environment at: convert/.venv
   Building intgpt2 @ file://<repo>/convert
      Built intgpt2 @ file://<repo>/convert
Prepared 1 package in 408ms
Installed 39 packages in 330ms
 + annotated-doc==0.0.7
 + annotated-types==0.8.0
 + anyio==4.16.0
 + click==8.5.1
 + filelock==4.2.12
 + fsspec==2026.9.0
 + h11==0.16.0
 + hf-xet==1.8.0
 + httpcore2==2.16.2
 + httpx2==2.16.2
 + huggingface-hub==2.4.0
 + idna==3.20
 + intgpt2==0.1.0 (from file://<repo>/convert)
 + jinja2==3.1.6
 + markdown-it-py==4.3.0
 + markupsafe==3.0.4
 + mdurl==0.1.2
 + mpmath==1.3.0
 + networkx==3.7
 + numpy==2.5.5
 + packaging==26.3
 + pydantic==2.14.4
 + pydantic-core==2.50.5
 + pygments==2.21.0
 + pyyaml==6.0.4
 + regex==2026.11.19
 + rich==15.0.0
 + safetensors==0.8.0
 + setuptools==84.2.1
 + shellingham==1.5.4
 + sympy==1.14.0
 + tokenizers==0.23.3
 + torch==2.15.0
 + tqdm==4.70.1
 + transformers==5.24.0
 + truststore==0.10.5
 + typer==0.29.2
 + typing-extensions==4.16.0
 + typing-inspection==0.4.5
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 safetensors 0.8.0 tokenizers 0.23.3

=== 2/3 GPT-2 124M, openai-community/gpt2 at revision 607a30d783dfa663caf39e06633721c8d4cfcd7e, into attachments/raw/gpt2
config.json                   665 bytes  sha256 0daed7749b4f02b8f76240d5444551d7b08712dab4d0adb8239c56ba823bb7b4  (downloaded)
merges.txt                 456318 bytes  sha256 1ce1664773c50f3e0cc8842619a93edc4624525b728b188a9e0be33b7726adc5  (downloaded)
model.safetensors       548105171 bytes  sha256 248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  (downloaded)
tokenizer.json            1355256 bytes  sha256 8414cab924d8b9b33013f0d221c5862f365ee9be39c5c2bfae8a5a9e970478a6  (downloaded)
tokenizer_config.json          26 bytes  sha256 5e04eb606e3a1583530a42e36c2a6b6615c86f34fe77e44d9ddeb43ff940931f  (downloaded)
vocab.json                1042301 bytes  sha256 196139668be63f3b5d6574427317ae82f612a97c5d1cdaf36ed2256dbf636783  (downloaded)

=== 3/3 conversion to the integer weights file out/gpt2-int.bin
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
wrote out/gpt2-int.bin: 128057104 bytes, semantics intgpt2-v1, head matrix equalised
model commitment (SHA-256 of the file): 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
calibration: 12 texts, 761 tokens
report: out/convert-report.json
the commitment equals the one recorded in tests/expected/gpt2-int.digests.txt

=== what is on disk now (du counts in powers of 1024)
780M	convert/.venv
531M	attachments/raw/gpt2
 128057104 out/gpt2-int.bin
uv keeps the packages it downloaded in its own cache, outside this checkout (uv cache dir).

M1 SET-UP DONE (wall time of this script: 62 s)
       61.81 real         9.70 user         6.68 sys
          2530246656  maximum resident set size
```

- The clone is at commit `5a35ee1` with nothing changed (`git status --short` prints no line). The path
  of its folder has 127 characters.
- The set-up is the one of milestone M1 and wrote the same weights file: 128,057,104 bytes, with the
  commitment recorded in `tests/expected/gpt2-int.digests.txt` (measured). It took 61.81 s, which includes
  downloading the 548,105,171 bytes of `model.safetensors` and so depends on the connection (measured,
  one run).
- Nothing was installed for this milestone outside the clone.

## 2. The exit test

`scripts/m3-exit-test.sh`, complete except for the lines of `/usr/bin/time` and for the part that is
section 3. It is the first run in the clone, so it also compiles the native command and, for
`crates/sp1`, the SP1 SDK and the guest.

```
$ /usr/bin/time -l scripts/m3-exit-test.sh

## Machine
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ sysctl -n hw.ncpu
14
$ sysctl -n hw.memsize
25769803776
$ sw_vers -productVersion
15.6.1
$ uname -srm
Darwin 24.6.0 arm64

## Tool versions
$ rustc --version
rustc 1.99.0 (b940084d7 2026-09-28)
$ cargo --version
cargo 1.99.0 (5f94df478 2026-08-27)
$ cargo prove --version
cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)
$ rustc +succinct --version
rustc 1.96.0-dev
$ <repo>/.tools/protoc-29.4/bin/protoc --version
libprotoc 29.4
$ python3 --version
Python 3.14.7
$ grep -A1 -E '^name = "(sp1-sdk|sp1-build)"' crates/sp1/Cargo.lock | grep -v '^--'
name = "sp1-build"
version = "6.10.0"
name = "sp1-sdk"
version = "6.10.0"
$ grep -A2 -E '^name = "(sp1-zkvm|sha2)"' crates/guest/Cargo.lock | grep -v '^--'
name = "sha2"
version = "0.10.9"
source = "git+https://github.com/sp1-patches/RustCrypto-hashes?tag=patch-sha2-0.10.9-sp1-6.10.0#e48b656ebc806117554bb33c2f8687e4637e37ff"
name = "sp1-zkvm"
version = "6.10.0"
source = "registry+https://github.com/rust-lang/crates.io-index"

## Build: the native command, then the SP1 side, which compiles the guest for RISC-V
$ cargo build --release 2>&1 | tail -1
    Finished `release` profile [optimized] target(s) in 2.55s
$ (cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')
warning: intgpt2-sp1@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: intgpt2-sp1@0.1.0: intgpt2-guest built at 2026-11-22 07:18:50
    Finished `release` profile [optimized] target(s) in 58.71s
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06

## Tests first, natively: field arithmetic, the seed and the challenges against vectors made with Python integers; each check accepts the product and rejects a changed value; mode checked on the synthetic models
$ cargo test --release -p intgpt2-check 2>&1 | grep -E '^test [a-z_:]+ \.\.\.|^test [a-z_:]+ - should panic \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test request::tests::the_calls_cover_every_position_once ... ok
test field::tests::the_largest_sums_do_not_overflow ... ok
test request::tests::the_number_of_hints_does_not_depend_on_the_cut ... ok
test field::tests::reduce_equals_the_remainder ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test hints_must_all_be_used_and_must_not_run_out ... ok
test hints_of_another_request_of_the_same_shape_are_rejected ... ok
test the_failure_names_the_product_and_the_position ... ok
test the_guest_setting_panics_at_the_first_failure - should panic ... ok
test hints_of_another_length_are_rejected_before_anything_is_checked ... ok
test hints_are_the_ones_of_the_numpy_reference ... ok
test honest_hints_pass_and_give_the_logits_of_the_plain_forward_pass ... ok
test every_changed_hint_is_rejected ... ok
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.39s
test a_check_with_no_challenge_would_accept_anything ... ok
test labels_ignore_what_a_product_does_not_have ... ok
test reduce_equals_python ... ok
test mix_check_equals_python_accepts_the_product_and_rejects_a_changed_value ... ok
test dot_equals_python ... ok
test the_seed_depends_on_every_input ... ok
test linear_check_equals_python_accepts_the_product_and_rejects_a_changed_value ... ok
test seed_equals_python ... ok
test scores_check_equals_python_accepts_the_product_and_rejects_a_changed_value ... ok
test challenges_equal_python ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
$ cargo test --release -p intgpt2-host --test checked 2>&1 | grep -E '^test [a-z_]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test the_native_check_rejects_what_the_guest_must_reject ... ok
test the_witness_writes_the_hints_of_the_numpy_reference ... ok
test the_witness_and_check_commands ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s

## Tests first, in the guest: both modes against native on the synthetic models; one wrong hinted value makes the guest fail; the guest program holds no path of this machine
$ (cd crates/sp1 && cargo test --release 2>&1 | grep -E '^test [a-z_]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at')
test shortest_prompt_and_shortest_reply ... ok
test the_cycle_tracker_accounts_for_the_forward_pass ... ok
test the_cycle_tracker_accounts_for_mode_checked ... ok
test hints_the_guest_must_refuse ... ok
test claims_the_guest_must_refuse ... ok
test a_wrong_reply_token_makes_the_guest_fail ... ok
test guest_equals_native_on_every_request_of_the_synthetic_models ... ok
test mode_checked_gives_the_digests_of_mode_plain_and_of_the_native_run ... ok
test one_wrong_hinted_value_makes_the_guest_fail ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.56s
test the_guest_reaches_its_crates_through_links_inside_its_workspace ... ok
test the_guest_workspace_repeats_the_package_keys_of_the_top_level_workspace ... ok
test the_guest_program_names_its_sources_the_fixed_way ... ok
test the_program_line_names_the_program_this_crate_runs ... ok
test the_guest_program_holds_no_path_of_this_machine ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The request: 16 prompt tokens of the tracked prompt set, and the integer model's own greedy reply of 16 (the request of the M2 exit test)
$ target/release/intgpt2 commit --weights out/gpt2-int.bin
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16 > out/m3/gpt2-16x16.txt
$ grep -v '^#' out/m3/gpt2-16x16.txt
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
prompt 464 26450 1364 262 7022 379 17577 11 290 40124 6204 379 262 6787 351 257
reply 1588 11 2330 6056 13 198 198 1 40 1101 7926 11 314 1101 7926 553
$ cmp out/m3/gpt2-16x16.txt tests/requests/gpt2-16x16.txt && echo 'IDENTICAL: the request made from this weights file is the tracked request'
IDENTICAL: the request made from this weights file is the tracked request

## The witness: the native run that writes the hints, and the check of them run natively
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request out/m3/gpt2-16x16.txt --out out/m3/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m3/hints-16x16.bin included)
$ wc -c < out/m3/hints-16x16.bin
 15317056
$ target/release/intgpt2 check --weights out/gpt2-int.bin --request out/m3/gpt2-16x16.txt --hints out/m3/hints-16x16.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
seed 134f37d28b3953af0c0d3d619560549bf8239cd5487ce91ef2676b222b6699a1
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply
intgpt2 check: 32 positions, 1 thread, 0.89 s (weights file read before the clock started; reading out/m3/hints-16x16.bin included)

## Clause 1: the same request passes in mode checked
$ target/release/intgpt2 request --weights out/gpt2-int.bin --request out/m3/gpt2-16x16.txt 2>&1 | tee out/m3/native.txt
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
reply is the greedy reply: yes
attention weights 76032 zero 2581
intgpt2 request: 32 positions, 14 threads, 0.48 s (weights file read before the clock started)
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m3/gpt2-16x16.txt --mode checked --hints out/m3/hints-16x16.bin 2>&1 | tee out/m3/guest.txt
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
native check of the hints, as the guest makes it:
seed 134f37d28b3953af0c0d3d619560549bf8239cd5487ce91ef2676b222b6699a1
checked logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
CHECKED hints=3829264 challenges=147025 weight_pass=123532032 linear_rows=5534992 attention=1331712
guest: exit code 0, 218 bytes of public values
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
check: sha256 of the logits of the native run with hinted products equals both: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=11257689 calls=1
REGION challenges-1-attn cycles=10758933 calls=12
REGION challenges-2-scores cycles=1841512 calls=144
REGION challenges-3-mix cycles=3634756 calls=144
REGION challenges-4-proj cycles=3589084 calls=12
REGION challenges-5-fc cycles=14344263 calls=12
REGION challenges-6-mlp-proj cycles=3589155 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=1516 calls=1
REGION derive-seed cycles=3941 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=2716743135 calls=1
REGION hash-hints cycles=52174890 calls=1
REGION hash-weights cycles=436195654 calls=1
REGION load-weights cycles=16349300 calls=1
REGION logits-digest cycles=27251036 calls=1
REGION other-after-1-attn cycles=29117080 calls=36
REGION other-after-2-scores cycles=3150070 calls=432
REGION other-after-3-mix cycles=10259536 calls=432
REGION other-after-4-proj cycles=24704538 calls=36
REGION other-after-5-fc cycles=63955540 calls=36
REGION other-after-6-mlp-proj cycles=24645179 calls=36
REGION other-after-7-head cycles=10454246 calls=1
REGION other-embedding cycles=2056003 calls=3
REGION product-1-attn cycles=437224698 calls=36
REGION product-2-scores cycles=24211297 calls=432
REGION product-3-mix cycles=17218438 calls=432
REGION product-4-proj cycles=149593648 calls=36
REGION product-5-fc cycles=581040706 calls=36
REGION product-6-mlp-proj cycles=570258039 calls=36
REGION product-7-head cycles=768840539 calls=1
REGION take-1-attn cycles=1328796 calls=36
REGION take-2-scores cycles=134352 calls=432
REGION take-3-mix cycles=461376 calls=432
REGION take-4-proj cycles=444060 calls=36
REGION take-5-fc cycles=1771164 calls=36
REGION take-6-mlp-proj cycles=444060 calls=36
REGION take-7-head cycles=1206215 calls=1
REGION weight-pass-1-attn cycles=403876377 calls=12
REGION weight-pass-4-proj cycles=134916708 calls=12
REGION weight-pass-5-fc cycles=538356235 calls=12
REGION weight-pass-6-mlp-proj cycles=539655780 calls=12
REGION weight-pass-7-head cycles=733386547 calls=1
OPCODE ADD 931448785
OPCODE ADDI 341943068
OPCODE LD 292732150
OPCODE MUL 266336702
OPCODE SLTU 261913963
OPCODE MULHSU 260797472
OPCODE BLTU 140492686
OPCODE LB 123556608
OPCODE OR 121405494
OPCODE AND 100057091
OPCODE SRL 98088172
OPCODE SD 74459435
OPCODE SLL 69258498
OPCODE SW 24650731
OPCODE LW 24277897
OPCODE LWU 20089088
OPCODE SRLW 19701946
OPCODE BNE 17171133
OPCODE BEQ 11480403
OPCODE SRA 9744448
OPCODE BLT 9708372
OPCODE LBU 6141569
OPCODE JAL 5517320
OPCODE SUB 5265370
OPCODE SB 4761714
OPCODE ECALL 4734881
OPCODE BGE 4726214
OPCODE LUI 3589820
OPCODE XOR 2110290
OPCODE BGEU 1638575
OPCODE ADDW 855302
OPCODE JALR 672123
OPCODE SLLW 402002
OPCODE AUIPC 368262
OPCODE MULHU 77808
OPCODE DIV 6176
OPCODE DIVU 1702
OPCODE SUBW 1552
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL SHA_COMPRESS 2364003
SYSCALL SHA_EXTEND 2364003
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3260186740 gas=4557022592 wall_s=37.057 checks_passed=4
       37.97 real        67.19 user         1.83 sys
          5979013120  maximum resident set size
          5690741680  peak memory footprint
IDENTICAL: the digest of the logits the guest committed in mode checked is the digest the native command printed: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
ACCEPTED: the guest ran to its end in mode checked: the hints have the length the request implies, every check passed, every hint was used, and every reply token is the top token of the logits before it

(the derived figures follow here in the output; they are section 3)

wall time of this script: 114 s

M3 EXIT TEST PASSED
      114.30 real       617.08 user        36.77 sys
          5979013120  maximum resident set size
```

What the block shows:

- **The guest program.** The `PROGRAM` line after the build: a file of 204,360 bytes with the SHA-256
  `8b2b9942...bf06`. Section 5 prints the same line in the second clone, whose folder has a longer
  path, and section 8 in a third folder.
- **Tests first, natively.** Before anything ran in the executor: the tests of `crates/check` (4 unit
  tests, 8 on the synthetic models, 10 against the vectors) and the 3 tests of `crates/host` for mode
  checked. They cover reduction modulo 2^61 - 1, the seed and entries of challenge vectors against
  `tests/vectors/check.txt`, which was written with Python integers and hashlib; each of the three checks
  giving the sums of those vectors, accepting the product and rejecting every changed value tried; the
  Rust witness writing the hints of the NumPy forward pass; honest hints passing on the three synthetic
  models with the logits of the plain forward pass; every hint of one request per model changed by one
  and rejected; and hints of another length or of another request rejected.
- **Tests first, in the guest.** The nine tests of `crates/sp1/tests/guest.rs`: the five of milestone M2
  for mode plain, and four for mode checked. In mode checked the guest gives, on all twelve requests of
  the synthetic models, the digest of the logits that mode plain and the native run give; one wrong
  hinted value, placed in turn in each kind of product, makes it stop with a non-zero exit code and
  commit nothing; it refuses hints that are missing, too few, too many, not a whole number of values or
  those of another request; and its regions and SHA-256 calls are the ones the dimensions give. Then
  the five tests of `crates/sp1/tests/program.rs`, which run nothing in the executor: the guest program
  holds neither the repository root nor the home directory, cargo's home or rustup's home as a string;
  it names the sources of this repository's crates by their place in the guest's workspace and those
  of the registry crates under a fixed name; the three links of `crates/guest` are there; the guest's
  workspace repeats the package keys of the top-level one; and the `PROGRAM` line has its form.
- **The request** is the one of the M2 exit test, made again from the weights file: byte for byte the
  tracked `tests/requests/gpt2-16x16.txt`.
- **The witness.** `intgpt2 witness` wrote 3,829,264 hinted values, 15,317,056 bytes, and `intgpt2 check`,
  the native run of what the guest does with them, accepted them.
- **Clause 1.** The guest in mode checked exits with code 0 and commits the claim it was given, with
  mode 1, followed by the digest `83a80919...1ecb`. That is the digest the native command prints for the
  804,112 logits of the request, the digest of the native run with hinted products, and the digest that
  the plain guest committed at milestone M2. The guest computed none of the seven kinds of matrix
  product: it took 3,829,264 results from the hints and checked them. The digest the guest commits is a
  test aid; it is not part of the claim of `specs/SPEC-0001-claim.md`.
- **Clause 2.** The `RESULT` line: 3,260,186,740 cycles and 4,557,022,592 PGU (measured). The guest run
  took 37.057 s by the program's own clock and 37.97 s for the whole command, with a largest resident
  set of 5,979,013,120 bytes and a peak memory footprint of 5,690,741,680 bytes (measured, one run).
- The opcode counts add up to the cycle count; `model/m3_checked.py` checks that before it prints
  anything. `SHA_COMPRESS` and `SHA_EXTEND` were each called 2,364,003 times: the hashing of the weights,
  of the hints and of the logits, and the derivation of the challenges, went through SP1's precompiles.
- The script's last two lines, `114.30 real` and the resident set, belong to the whole script, which
  took 114 s by its own count; the first build of `crates/sp1` printed 58.71 s for itself.

## 3. The derived figures of the exit test

The rest of the same output: what `model/m3_checked.py` derives from the lines of section 2, and the
rates `model/designs.py` prints when it is given this run. Clause 3 is under the headings
`== cycles per multiply-accumulate of the check`, `== cycles outside checks, hashing and loading` and
`## Clause 3`.

```
## Clauses 2 and 3: the cycle count; cycles per multiply-accumulate of the check and per other value (derived from the lines above)
$ python3 -I model/m3_checked.py <log of this run>
== the request of 16 + 16 tokens in mode checked: counts from the dimensions of GPT-2 124M (derived, model/designs.py)
   positions: 32; positions with the output head: 16; attention pairs per head and block: 528
   hinted values, the results of every matrix product: 3,829,264 = 15,317,056 bytes as int32
   pairs of challenges: 147,025
   multiply-accumulates of the check, each one term of a sum taken with both challenges:
     the pass over the weight matrices, once per matrix:     123,532,032   (rows x inputs of every int8 matrix: an int8 weight x two field elements)
     the per-token sums of products 1, 4, 5, 6, 7:             5,534,992   (per position and matrix one term per result and one per input: a 32-bit word x two field elements)
     the two attention checks:                                 1,331,712   (per head and check 2 x positions x 64 + pairs)
     together: 130,398,736, against 3,345,199,104 integer multiply-adds for computing the products (design 1): 25.7 times fewer
   the native run of the check counted the same hints, challenges and multiply-accumulates as it made them (measured: the CHECKED line; this script stops if they differ)
   nonlinear values, as model/designs.py counts them: 9,213,712
== the run (measured): 3,260,186,740 cycles, 4,557,022,592 PGU; prompt 16, reply 16, weights file 128,057,104 bytes, hints 15,317,056 bytes, 4 checks against the native forward pass passed
   PGU per cycle of the whole run: 1.398 (derived)
   mode plain on the same request, the guest of milestone M2 (measured, research/runs/M2-exit-test.md): 24,147,804,228 cycles, 23,056,097,599 PGU, 0.955 PGU per cycle
   plain over checked: 7.41 times the cycles, 5.06 times the PGU (derived). A cycle of mode checked costs more gas: more of its instructions are multiplications and SHA-256 rows
== where the cycles of the run go (regions measured; shares, sums and differences derived)
   the checks of the matrix products (the seven product regions)   2,548,387,365   78.167 %
      the pass over the weight matrices, once per matrix        2,350,191,647   72.088 %
      the per-token sums of products 1, 4, 5, 6, 7                 99,738,764    3.059 %
      the attention checks: scores                                 22,235,433    0.682 %
      the attention checks: mix                                    13,122,306    0.403 %
      deriving the challenge vectors                               57,309,192    1.758 %
      copying the hinted values into the outputs                    5,790,023    0.178 %
   SHA-256 of the hints                                            52,174,890    1.600 %   3.406 cycles per byte
   SHA-256 of the weights file                                    436,195,654   13.379 %   3.406 cycles per byte
   loading the weights file: validity rules, int32 arrays          16,349,300    0.501 %
   forward pass outside the products                              168,355,770    5.164 %
      embedding, first LayerNorm, quantise                          2,056,003    0.063 %   (entered 3 times)
      requantise queries, keys and values; clamp                   29,117,080    0.893 %   (entered 36 times)
      requantise scores, exp table, normalise (softmax)             3,150,070    0.097 %   (entered 432 times)
      collect the heads; quantise the attention output             10,259,536    0.315 %   (entered 432 times)
      requantise, residual add, LayerNorm, quantise                24,704,538    0.758 %   (entered 36 times)
      requantise, GELU table, quantise                             63,955,540    1.962 %   (entered 36 times)
      requantise, residual add, next LayerNorm, quantise           24,645,179    0.756 %   (entered 36 times)
      requantise the logits                                        10,454,246    0.321 %   (entered 1 times)
      between the markers of neighbouring regions                      13,578    0.000 %
   arg-max at the reply positions                                  11,257,689    0.345 %
   test aid: SHA-256 of the logits                                 27,251,036    0.836 %
   the seed of the challenges                                           3,941    0.000 %
   committing the public values                                         1,516    0.000 %
   everything else: start-up, reading the input, exit                 209,579    0.006 %
   each region includes the instructions between its two markers that are not its work: an empty region has 6 cycles (measured), and the product regions with their parts were entered 2,404 times, about 14,424 such cycles (derived)
== cycles per multiply-accumulate of the check (derived: measured cycles over counts from the dimensions)
   one multiply-accumulate is one term of a sum with both challenges: an integer times two field elements. One field multiplication with its addition is half of each figure
   the pass over the weight matrices (int8 weight x field): 2,350,191,647 cycles (the weight-pass regions) over 123,532,032 = 19.025
      #  matrix                    weight pass, cycles  multiply-accumulates    each    per-token sums, cycles  multiply-accumulates    each
      1  query-key-value matrix            403,876,377            21,233,664  19.021                21,260,592             1,179,648  18.023
      4  attention projection              134,916,708             7,077,888  19.062                10,643,796               589,824  18.046
      5  first MLP matrix                  538,356,235            28,311,552  19.015                26,569,044             1,474,560  18.018
      6  second MLP matrix                 539,655,780            28,311,552  19.061                26,569,044             1,474,560  18.018
      7  output head                       733,386,547            38,597,376  19.001                14,696,288               816,400  18.001
   the per-token sums (32-bit word x field: a hinted result, or an activation of up to 14 bits; both are held in 32-bit words and summed by one loop, so there is one figure for the two): 99,738,764 cycles (the product regions 1, 4, 5, 6, 7 less their weight pass, challenges and copying) over 5,534,992 = 18.020
   the scores check: 22,235,433 cycles (the region product-2-scores less its challenges and copying) over 665,856 = 33.394; the mix check: 13,122,306 over 665,856 = 19.707; the two together 26.551
   of the multiply-accumulates of an attention check, 88.6 % are per position (64 per position twice) and the rest per attention pair; the running sum of the scores check is reduced at every step, which the other sums are not
   all sums of the checks: 2,485,288,150 cycles over 130,398,736 multiply-accumulates = 19.059; with the challenges and the copying of the hints, the seven product regions: 19.543
   model/designs.py assumed 15 instructions per multiply-accumulate before this milestone; the M0 spike measured 19 for an int8 with two field elements on a toy loop
   deriving the challenges: 57,309,192 cycles over 147,025 pairs = 389.8 per pair; one SHA-256 of a 40-byte message gives four entries of one of the two vectors, so four pairs take two such hashes
   copying the hints: 5,790,023 cycles over 3,829,264 values = 1.512 per value
== cycles outside checks, hashing and loading, per nonlinear value (open question Q1)
   3,260,186,740 - 2,548,387,365 (the product regions: checks, challenges, copying) - 436,195,654 (weights hash) - 52,174,890 (hash of the hints) - 27,251,036 (hash of the logits, a test aid) - 16,349,300 (loading) = 179,828,495 cycles
   over 9,213,712 nonlinear values (the count of model/designs.py) = 19.52 cycles per nonlinear value (derived)
   the plain guest of milestone M2 gave 19.77 on the same request: the same source, compiled a second time for another implementation of the products
   stretches whose cost grows per position: 154,737,876 cycles over 8,257,536 values counted per position = 18.74 cycles per value (derived)
   stretches whose cost grows per attention pair: 3,150,070 cycles over 152,064 values counted per attention pair = 20.72 cycles per value (derived)
   stretches whose cost grows per logit: 21,711,935 cycles (with the arg-max) over 804,112 values counted per logit = 27.00 cycles per value (derived)
   model/designs.py assumed 5 to 40 instructions per nonlinear value before this milestone
== what binding the weights and the hints by SHA-256 costs (decision P-8 is pending: this is the working choice, measured, not a decision)
   hashed                               bytes  cycles (measured)    share  PGU (projected)    share
   the hints                       15,317,056         52,174,890    1.60%        1.943e+08    4.26%
   the weights file               128,057,104        436,195,654   13.38%        1.624e+09   35.65%
   the logits (test aid)            3,216,448         27,251,036    0.84%        4.080e+07    0.90%
   hints and weights together: 488,370,544 cycles, 14.98 % of the run (measured, share derived), and 1.819e+09 PGU, 39.91 % of the PGU the run reported (projected: the 12.685 PGU per byte of SHA-256 derived from the M0 run; SP1 reports gas for a whole run only)
   SHA-256 in this guest: 3.406 cycles per byte of hints, as the M0 run gave (3.406); SHA_COMPRESS calls of the run: 2,364,003 (measured)
   the rest of the run, without the three hashes: 0.983 PGU per cycle (derived from the reported gas and the projected gas of the hashes)
== against the guesses model/designs.py held before this milestone, for this request (estimate): 3.05e+09 to 3.32e+09 cycles, with no term for hashing the weights or for the challenges; the run without the test aid is 3,232,935,704 cycles, 1.06 and 0.97 times those
== the request of 512 + 512 tokens in mode checked, projected from this run of 16 + 16 (projected)
   the pass over the weight matrices           2,350,191,647   10.28 %
   the per-token sums of the checks            3,191,640,448   13.96 %
   the attention checks                        5,015,171,063   21.94 %
   deriving the challenges                       112,990,222    0.49 %
   hashing the hints                           2,666,126,437   11.66 %
   copying the hints                             295,869,016    1.29 %
   hashing and loading the weights               452,544,954    1.98 %
   forward pass outside the products           8,417,561,067   36.82 %
   arg-max                                       360,246,048    1.58 %
   start-up, seed, commit, exit                      215,036    0.00 %
   total: 2.286e+10 cycles without the test aid; hashing the logits would add 8.72e+08: 2.373e+10 as the guest runs
   assumptions: the cycles per multiply-accumulate, per hinted value and per challenge do not depend on the length of the request; each stretch outside the products grows with the positions, the attention pairs or the logits alone
   executor time at the rate of this run, 8.80e+07 cycles per second: 270 s = 4.5 minutes; the two-hour limit of plan/BUILD-PLAN.md is 6.3e+11 cycles at that rate
   stop rule of M3: 2.6e+11 cycles; the projection is 0.091 times that
== the request of 512 + 512 tokens: the size of its input against the limits of a guest
   128,057,104 bytes of weights and 782,698,496 bytes of hints, 0.91 GB. A guest of SP1 6.10.0 has 17,179,869,184 bytes for its input by default (2^34) inside 137,438,953,472 bytes of memory (2^37): the input is 5.3 % of that region (derived; the limits as read in crates/zkvm/entrypoint/build.rs at commit d83ed91)
   the executor's memory on the host is not projected: it is measured run by run, below
== every execution in the file, in order (measured; rates and GB derived; 1 GB = 10^9 bytes): 1
    16 + 16  tokens, mode checked, gas estimation on :  3,260,186,740 cycles,  4,557,022,592 PGU,    37.1 s, 8.80e+07 cycles/s, 5.98 GB resident, 5.69 GB footprint
== wall time and largest resident set of every command shown under /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
     37.97 s  5,979,013,120 bytes =  5.98 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...

## Clause 3: what model/designs.py prints when it reads its rates from this run
$ python3 -I model/designs.py <log of this run> | sed -n '/^== rates measured/,/^== design 2/p'
== rates measured on the checked guest of GPT-2 124M (milestone M3), which replace the guesses
  from the run of 16 + 16 tokens in the run file named on the command line (measured cycles of SP1's cycle tracker over counts that follow from the dimensions: derived, python3 -I model/m3_checked.py)
  one multiply-accumulate of the check, both challenges: 19.02 cycles in the pass over a weight matrix, 18.02 in the per-token sums, 26.55 in the attention checks; the guess was 15
  one hinted value: 15.14 cycles (3.406 per byte of SHA-256 over 4 bytes, and 1.51 to copy it); one pair of challenges: 390 cycles
  everything that is not a product, per nonlinear value of GPT-2 124M: 19.52 cycles; the guess was 5 to 40
== design 2, guest checks matmuls (Llama 3.1 8B), cycles per request (projected: the GPT-2 rates of the check and of the hints; the cost per nonlinear value is an assumption)
```

The figures of this block, and what they are:

| Figure | Value | Grade |
|---|---|---|
| Cycles and prover gas of the run, mode checked | 3,260,186,740 cycles, 4,557,022,592 PGU | measured |
| The same request in mode plain, milestone M2 | 24,147,804,228 cycles, 23,056,097,599 PGU: 7.41 times the cycles and 5.06 times the PGU | measured; the ratios derived |
| The pass over the weight matrices | 2,350,191,647 cycles, 72.088 % of the run; 19.025 per multiply-accumulate (123,532,032 of them) | cycles measured, the rest derived |
| The per-token sums of products 1, 4, 5, 6, 7 | 99,738,764 cycles; 18.020 per multiply-accumulate (5,534,992) | derived from measured regions |
| The two attention checks | 22,235,433 and 13,122,306 cycles; 33.394 and 19.707 per multiply-accumulate, 26.551 together (1,331,712) | derived from measured regions |
| Deriving the challenges | 57,309,192 cycles; 389.8 per pair (147,025 pairs) | measured; per pair derived |
| Copying the hints | 5,790,023 cycles; 1.512 per value | measured; per value derived |
| SHA-256 of the hints | 52,174,890 cycles; 3.406 per byte | measured; per byte derived |
| SHA-256 of the weights file | 436,195,654 cycles, 13.379 % of the run | measured; share derived |
| Everything outside checks, hashing and loading | 179,828,495 cycles; 19.52 per nonlinear value (9,213,712) | derived |
| Binding by SHA-256, hints and weights | 14.98 % of the cycles; 1.819 x 10^9 PGU, 39.91 % of the reported gas | cycles measured, share derived; gas projected from the M0 rate |

- **One multiply-accumulate** here is an integer times the two field elements of a pair of challenges.
  The pass over a weight matrix multiplies an int8 weight; the per-token sums multiply a 32-bit word,
  which holds a hinted result or an activation of at most 14 bits. Results and activations go through
  one loop, so the run gives one figure for the two kinds of operand, not two.
- **Per other value.** 19.52 cycles is every cycle that is not in a product region, a hash or the
  loading of the weights, over the nonlinear values that `model/designs.py` counts. The plain guest of M2
  gave 19.77 on the same request (derived there). It is the same source code; the forward pass is
  compiled once for each implementation of the products, and the two copies differ slightly.
- **The projection of the full request** from this run is 2.286 x 10^10 cycles without the test aid and
  2.373 x 10^10 as the guest runs, 270 s in the executor at the rate of this run (projected). The script
  that prints it was written after the request of 512 + 512 tokens had first been run during
  development; before that first run the same estimate was made by hand from the same rates, about
  2.2 x 10^10 cycles and four minutes (an estimate; no command recorded it). Section 6 sets the
  projection beside the run.
- **Clause 3.** The last block is `model/designs.py` reading its rates from this run instead of from its
  former guesses: 19.02, 18.02 and 26.55 cycles per multiply-accumulate where it assumed 15; 15.14 cycles
  per hinted value where it assumed a total of 10^9; 19.52 cycles per other value where it assumed 5 to
  40. By default the script reads the run with the most positions in this file, the request of
  512 + 512 tokens; section 6 has that output in full.

## 4. More runs: up to 512 + 512 tokens in mode checked; mode plain with this guest; the inner loops

`scripts/m3-extra-runs.sh`, in the same clone directly after section 2, then four commands about what is
on disk and about the guest program. The script first prints the `PROGRAM` line of the guest it runs,
which is the one of section 2. It goes up in steps, 64 + 64, 256 + 256 and 512 + 512 tokens, so that the memory of the
executor could be seen before the next step. For the two shorter requests it prints the lines of a run
that carry figures; for the request of 512 + 512 tokens every line but the first three, which repeat the
commitment, the semantics identifier and the configuration. Output of the script is otherwise complete.

```
$ scripts/m3-extra-runs.sh
    Finished `release` profile [optimized] target(s) in 0.01s
    Finished `release` profile [optimized] target(s) in 0.15s

## The guest program of these runs: the size and SHA-256 of its file, which do not depend on the folder of the checkout
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06

## Mode checked on longer requests, going up in steps: 64 + 64, 256 + 256, then 512 + 512 tokens of the 1,024-token sequence, each with the model's own greedy reply
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/long.tokens.txt --id long1024 --prompt 64 --new 64 > out/m3/gpt2-64x64.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request out/m3/gpt2-64x64.txt --out out/m3/hints-64x64.bin 2>&1 | grep -E '^hints |greedy'
hints values 16201792 bytes 64807168 sha256 e2c17f04ff32d8689844ff34bbaf329bb2e8d2e72843169e561321bccc66ecf4
reply is the greedy reply: yes
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m3/gpt2-64x64.txt --mode checked --hints out/m3/hints-64x64.bin
hints values 16201792 bytes 64807168 sha256 e2c17f04ff32d8689844ff34bbaf329bb2e8d2e72843169e561321bccc66ecf4
CHECKED hints=16201792 challenges=160849 weight_pass=123532032 linear_rows=22139968 attention=7096320
guest: exit code 0, 602 bytes of public values
check: public values are the claim as given: 570 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 64 tokens
check: sha256 of the logits equals native: 183d47e11f72935c9f5eff190e7fe67ca5fb4caa18a4e6d09907d05263f00d63
check: sha256 of the logits of the native run with hinted products equals both: 183d47e11f72935c9f5eff190e7fe67ca5fb4caa18a4e6d09907d05263f00d63
RESULT execute mode=checked prompt=64 reply=64 weights_bytes=128057104 hints_bytes=64807168 cycles=4536845609 gas=6345161780 wall_s=48.171 checks_passed=4
       49.24 real        94.06 user         2.33 sys
          6521896960  maximum resident set size
          6097818856  peak memory footprint
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/long.tokens.txt --id long1024 --prompt 256 --new 256 > out/m3/gpt2-256x256.txt
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request out/m3/gpt2-256x256.txt --out out/m3/hints-256x256.bin 2>&1 | grep -E '^hints |greedy'
hints values 78962944 bytes 315851776 sha256 8cc44b9e5b436e2a9e827220e9734cce411f00edb903c58e618906908140549f
reply is the greedy reply: yes
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m3/gpt2-256x256.txt --mode checked --hints out/m3/hints-256x256.bin
hints values 78962944 bytes 315851776 sha256 8cc44b9e5b436e2a9e827220e9734cce411f00edb903c58e618906908140549f
CHECKED hints=78962944 challenges=216145 weight_pass=123532032 linear_rows=88559872 attention=56696832
guest: exit code 0, 2138 bytes of public values
check: public values are the claim as given: 2106 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 256 tokens
check: sha256 of the logits equals native: 3bee7b8dbdd6c0ec222112bfa0f101e537a47ec2e85fd45cf1b29801967bd43d
check: sha256 of the logits of the native run with hinted products equals both: 3bee7b8dbdd6c0ec222112bfa0f101e537a47ec2e85fd45cf1b29801967bd43d
RESULT execute mode=checked prompt=256 reply=256 weights_bytes=128057104 hints_bytes=315851776 cycles=10819522496 gas=15235398410 wall_s=108.655 checks_passed=4
      111.40 real       226.83 user         7.02 sys
          6942294016  maximum resident set size
         11209417416  peak memory footprint
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/long.tokens.txt --id long1024 --prompt 512 --new 512 > out/m3/gpt2-512x512.txt
$ cmp out/m3/gpt2-512x512.txt tests/requests/gpt2-512x512.txt && echo 'IDENTICAL: the request made from this weights file is the tracked request'
IDENTICAL: the request made from this weights file is the tracked request
$ target/release/intgpt2 witness --weights out/gpt2-int.bin --request out/m3/gpt2-512x512.txt --out out/m3/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 512 reply 512 logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43 values 25731584
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 3.20 s (weights file read before the clock started; writing out/m3/hints-512x512.bin included)
$ target/release/intgpt2 check --weights out/gpt2-int.bin --request out/m3/gpt2-512x512.txt --hints out/m3/hints-512x512.bin 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
seed 92be2c12fa779e663e6b6a3d4a15fd640ab52722d3dad793b812dd2d404d1341
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply
intgpt2 check: 1024 positions, 1 thread, 4.49 s (weights file read before the clock started; reading out/m3/hints-512x512.bin included)
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m3/gpt2-512x512.txt --mode checked --hints out/m3/hints-512x512.bin
hints values 195674624 bytes 782698496 sha256 9077e77a43862369984ae4b06fc95ee904218d5a9619121f5b4f7990c6cae3ea
native check of the hints, as the guest makes it:
seed 92be2c12fa779e663e6b6a3d4a15fd640ab52722d3dad793b812dd2d404d1341
checked logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
CHECKED hints=195674624 challenges=289873 weight_pass=123532032 linear_rows=177119744 attention=188891136
guest: exit code 0, 4186 bytes of public values
committed: mode 1 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 512 tokens reply 512 tokens
committed: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: sha256 of the logits fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
native: attention weights 75571200 zero 38404921
check: public values are the claim as given: 4154 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: sha256 of the logits equals native: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
check: sha256 of the logits of the native run with hinted products equals both: fd1ede6021dc555d3d9311d1689708d8968dc0433fa49fe97be538eb86f55c43
REGION argmax cycles=360244973 calls=1
REGION challenges-1-attn cycles=10759201 calls=12
REGION challenges-2-scores cycles=57409512 calls=144
REGION challenges-3-mix cycles=3634064 calls=144
REGION challenges-4-proj cycles=3589169 calls=12
REGION challenges-5-fc cycles=14344281 calls=12
REGION challenges-6-mlp-proj cycles=3589196 calls=12
REGION challenges-7-head cycles=19551489 calls=1
REGION commit cycles=15032 calls=1
REGION derive-seed cycles=41549 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=17757583200 calls=1
REGION hash-hints cycles=2666067920 calls=1
REGION hash-weights cycles=436195654 calls=1
REGION load-weights cycles=16349300 calls=1
REGION logits-digest cycles=872001056 calls=1
REGION other-after-1-attn cycles=909397678 calls=36
REGION other-after-2-scores cycles=2817517722 calls=432
REGION other-after-3-mix cycles=327494987 calls=432
REGION other-after-4-proj cycles=784699226 calls=36
REGION other-after-5-fc cycles=2035262514 calls=36
REGION other-after-6-mlp-proj cycles=783528961 calls=36
REGION other-after-7-head cycles=334520309 calls=1
REGION other-embedding cycles=65404359 calls=3
REGION product-1-attn cycles=1137334963 calls=36
REGION product-2-scores cycles=2194464330 calls=432
REGION product-3-mix cycles=1746049283 calls=432
REGION product-4-proj cycles=493155049 calls=36
REGION product-5-fc cycles=1459424993 calls=36
REGION product-6-mlp-proj cycles=1407502078 calls=36
REGION product-7-head cycles=1261813170 calls=1
REGION take-1-attn cycles=42469020 calls=36
REGION take-2-scores cycles=113377104 calls=432
REGION take-3-mix cycles=14174784 calls=432
REGION take-4-proj cycles=14157468 calls=36
REGION take-5-fc cycles=56624796 calls=36
REGION take-6-mlp-proj cycles=14157468 calls=36
REGION take-7-head cycles=38597423 calls=1
REGION weight-pass-1-attn cycles=403876422 calls=12
REGION weight-pass-4-proj cycles=134916680 calls=12
REGION weight-pass-5-fc cycles=538356248 calls=12
REGION weight-pass-6-mlp-proj cycles=539655746 calls=12
REGION weight-pass-7-head cycles=733386514 calls=1
OPCODE ADD 4036644876
OPCODE ADDI 3657094052
OPCODE LD 1635973316
OPCODE MUL 1301532936
OPCODE LW 1125052401
OPCODE SLTU 1001768571
OPCODE MULHSU 979085824
OPCODE OR 834928555
OPCODE SD 820925608
OPCODE SRL 728817363
OPCODE AND 707933386
OPCODE BNE 698053750
OPCODE SLL 647808872
OPCODE BLTU 520464849
OPCODE BEQ 501386069
OPCODE SRA 454051328
OPCODE SW 420499155
OPCODE BLT 383804468
OPCODE JAL 303868615
OPCODE SUB 230313593
OPCODE BGE 224375141
OPCODE SRLW 135486946
OPCODE LWU 130200352
OPCODE LB 124318464
OPCODE SB 105990850
OPCODE LUI 102122178
OPCODE BGEU 98839546
OPCODE XOR 66599465
OPCODE LBU 56008104
OPCODE ECALL 31974581
OPCODE ADDW 25783270
OPCODE SLLW 12863010
OPCODE JALR 2461285
OPCODE AUIPC 1273481
OPCODE DIV 197632
OPCODE MULHU 152354
OPCODE SUBW 49664
OPCODE DIVU 26006
OPCODE REMU 1047
OPCODE SH 869
OPCODE LH 2
SYSCALL SHA_COMPRESS 15983853
SYSCALL SHA_EXTEND 15983853
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=128057104 hints_bytes=782698496 cycles=22108731834 gas=31330818140 wall_s=222.627 checks_passed=4
      228.16 real       467.06 user        14.21 sys
          8431075328  maximum resident set size
         11981120752  peak memory footprint

## The request of the exit test in mode plain with the guest of this milestone: the same program as the checked runs
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16 > out/m3/gpt2-16x16.txt
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m3/gpt2-16x16.txt --mode plain
guest: exit code 0, 218 bytes of public values
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
RESULT execute mode=plain prompt=16 reply=16 weights_bytes=128057104 cycles=24116716849 gas=23026208459 wall_s=246.445 checks_passed=3
      246.70 real       474.10 user         7.30 sys
          5132615680  maximum resident set size
          4845752568  peak memory footprint

## The inner loops of the products and of their checks in the guest program, read from its disassembly
$ python3 -I model/guest_loops.py
== innermost loops that multiply, in the guest program (static counts read from its disassembly)
   mode plain: products 1, 4, 5, 6, 7 (intgpt2_model::Direct::linear): 1 such loop
       7 instructions at 780128a4 to 780128bc: lb, lw, mul, add, addi, addi, bne
   mode plain: product 2 (intgpt2_model::Direct::scores): 1 such loop
       7 instructions at 7801a454 to 7801a46c: lw, lw, mul, add, addi, addi, bne
   mode plain: product 3 (intgpt2_model::Direct::mix): 1 such loop
       8 instructions at 7801a330 to 7801a34c: lw, lw, mul, add, sw, addi, addi, bne
   mode checked: the check of products 1, 4, 5, 6, 7 (intgpt2_check::Checked::linear): 3 such loops
      19 instructions at 78012234 to 7801227c: lb, ld, ld, mulhsu, add, addi, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, add, addi, bltu
      18 instructions at 780124b8 to 780124fc: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 78012518 to 7801255c: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the scores check (intgpt2_check::checks::Scores::row): 3 such loops
      50 instructions at 78017b0c to 78017bd0: lw, ld, mulhsu, mul, ld, add, sltu, add, slli, srli, or, and, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, mulhsu, mul, add, sltu, add, and, slli, srli, or, and, srai, add, add, add, and, srli, add, sltu, neg, and, add, sd, sd, addi, addi, bne
      18 instructions at 78017c04 to 78017c48: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 78017c74 to 78017cb8: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the mix check, per value (intgpt2_check::checks::Mix::value): 1 such loop
      18 instructions at 780177c4 to 78017808: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
   mode checked: the mix check, per position (intgpt2_check::checks::Mix::row): 2 such loops
      18 instructions at 780175a4 to 780175e8: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne
      18 instructions at 78017618 to 7801765c: lw, ld, ld, mulhsu, add, mul, add, sltu, add, mulhsu, mul, add, sltu, add, add, addi, addi, bne

## What is on disk under out/m3 (du counts in powers of 1024)
$ du -sh out/m3
1.1G	out/m3
$ ls -l out/m3/hints-512x512.bin | awk '{print $5, "bytes"}'
782698496 bytes

wall time of this script: 653 s
```

```
$ du -sh crates/sp1/target crates/guest/target target out/m3
1.5G	crates/sp1/target
189M	crates/guest/target
 26M	target
1.1G	out/m3
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
$ strings -a crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest | grep '\.rs' | grep -v '^library/' | sort
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/embedded-alloc-0.6.0/src/tlsf.rs
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-zkvm-6.10.0/src/allocators/embedded.rs
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-zkvm-6.10.0/src/lib.rs
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-zkvm-6.10.0/src/syscalls/halt.rs
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-zkvm-6.10.0/src/syscalls/io.rs
check/src/challenge.rs
check/src/checked.rs
check/src/checks.rs
check/src/request.rs
model/src/forward.rs
model/src/prim.rs
model/src/product.rs
model/src/weights.rs
src/main.rs
$ git status --short | wc -l
       0
```

- **The request of 512 + 512 tokens passes in mode checked.** Its prompt is the first 512 token ids of
  `tests/prompts/long.tokens.txt`, this repository's own prompts one after the other, and its reply is
  the integer model's own greedy reply of 512 tokens; it is byte for byte the tracked
  `tests/requests/gpt2-512x512.txt`. The guest took 195,674,624 hinted values, 782,698,496 bytes, exited
  with code 0 and committed the digest `fd1ede60...5c43` of the 25,731,584 logits, which is the digest of
  the native forward pass and of the native run with hinted products.
- **22,108,731,834 cycles and 31,330,818,140 PGU** (measured), in 222.627 s by the program's own clock,
  with a largest resident set of 8,431,075,328 bytes and a peak memory footprint of 11,981,120,752 bytes
  (measured, one run). The stop rule of M3 is 2.6 x 10^11 cycles.
- **Memory by step** (measured, one run each): the peak memory footprint was 5,690,741,680 bytes for
  16 + 16 tokens (section 2), 6,097,818,856 for 64 + 64, 11,209,417,416 for 256 + 256 and 11,981,120,752
  for 512 + 512, on a machine with 24 GB. It grew with the size of the request.
- **Mode plain with the guest of this milestone**, on the request of the exit test: 24,116,716,849
  cycles and 23,026,208,459 PGU (measured), against 24,147,804,228 and 23,056,097,599 for the guest of
  milestone M2. The program changed between the two milestones, so the counts differ a little; the digest
  of the logits is the same. This is the like-with-like comparison: one program, one request, two modes.
- **The inner loops**, as `model/guest_loops.py` reads them in the disassembly of the guest that made
  these runs. Mode plain: 7 instructions per multiply-add, `lb, lw, mul, add, addi, addi, bne`, the loop
  that milestone M2 measured at 7.010 cycles. Mode checked: 19 instructions for an int8 weight with a
  pair of challenges, 18 for a 32-bit word with a pair, and 50 for one entry of the running sum of the
  scores check, which is reduced at every step. The compiler unrolled none of them.
- **Disk.** After these runs the clone holds 1.5G of build output under `crates/sp1`, 189M under
  `crates/guest`, 26M under `target` and 1.1G under `out/m3`, most of it the hints, as `du` prints them.
- **The guest program** is the one of section 2: the same `PROGRAM` line before the runs and after
  them. The last command but one lists every name of a source file that the program holds, apart from
  those of the Rust standard library, which the toolchain writes as `library/...`: the files of this
  repository's crates by their place in the guest's workspace, `model/...`, `check/...` and the
  guest's own `src/main.rs`, and those of the registry crates under the fixed name `cargo-home`. No
  path of the clone or of the home directory is among them; the test of section 2 checks that for the
  whole file.

## 5. The whole test suite: run times, memory, disk

Recorded in a second fresh clone, at commit `e8ce7f8` (`e8ce7f8617195c6a3288fd285c4ab8074d853b57`), between
07:33 and 07:45 on 22 Nov 2026 local time. The clone lies beside the first under the name
`another-place`, so the path of its folder has 135 characters where that of the first has 127; the
command after `git status` prints the number. That commit differs from `5a35ee1`, where sections 1 to 4
were recorded, in documents only: the first block counts the changed files that are neither Markdown
nor HTML files and prints 0. The runs are trimmed to the step headings, cargo's `Finished` lines, the
lines that report passed tests, the scripts' own last lines, the guest runs of the M2 and M3 exit tests
with their time and memory lines, and the two lines of `/usr/bin/time` for the whole run. Cargo's
compile lines, the tests' names and the rest of the output of the four exit tests are left out; the exit
tests are recorded in `research/runs/M0-exit-test.md`, `research/runs/M1-exit-test.md`,
`research/runs/M2-exit-test.md` and section 2 of this file. Two runs of the M0 exit test are kept, its
hash-and-sum over 100 MB with and without gas estimation, because the first is the largest process of
the suite.

The quick tests first, as the first run in the clone, after `scripts/m1-setup.sh --env-only`, which makes
the Python environment with NumPy alone. This run compiles everything, the SP1 SDK twice: for `spike/m0`
and for `crates/sp1`.

```
$ cd ..
$ git clone -q <the working copy of this repository> another-place
$ cd another-place
$ git checkout -q m3-checked-guest-2026-11-22
$ git rev-parse HEAD
e8ce7f8617195c6a3288fd285c4ab8074d853b57
$ git diff --name-only 5a35ee1 HEAD | grep -c -v -E '\.(md|html)$'
0
$ git status --short | wc -l
       0
$ pwd | tr -d '\n' | wc -c
     135
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ scripts/m1-setup.sh --env-only
python 3.14.7 numpy 2.5.5
 24M	convert/.venv
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/12 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py)
ok
=== 2/12 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.19s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/12 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.37s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
=== 4/12 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 56.86s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.76s
=== 5/12 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 4.192s
OK
=== 6/12 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness (crates/model, claim, check, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.61s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.46s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.41s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
    Finished `release` profile [optimized] target(s) in 3.16s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.38s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
=== 7/12 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
    Finished `release` profile [optimized] target(s) in 1.27s
=== 8/12 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the guest program holds no path of this machine; its inner loops can be read (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 57.75s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.65s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/12 full-size M0 exit test: skipped (--quick)
=== 10/12 M1 exit test on GPT-2 124M: skipped (--quick)
=== 11/12 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 12/12 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
wall time of this script: 147 s
ALL TESTS PASSED
      146.43 real      1142.20 user        74.72 sys
          2139897856  maximum resident set size
```

Then the full set-up (its last lines are shown; it is the set-up of section 1) and the whole suite. Step
9 is the M0 exit test, step 10 the M1 exit test, step 11 the M2 exit test, step 12 the M3 exit test.

```
$ scripts/m1-setup.sh
the commitment equals the one recorded in tests/expected/gpt2-int.digests.txt

=== what is on disk now (du counts in powers of 1024)
780M	convert/.venv
531M	attachments/raw/gpt2
 128057104 out/gpt2-int.bin
uv keeps the packages it downloaded in its own cache, outside this checkout (uv cache dir).

M1 SET-UP DONE (wall time of this script: 62 s)
$ /usr/bin/time -l scripts/test-all.sh
=== 1/12 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py)
ok
=== 2/12 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/12 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/12 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.33s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.73s
=== 5/12 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 3.108s
OK
=== 6/12 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness (crates/model, claim, check, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.42s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    Finished `release` profile [optimized] target(s) in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.35s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/12 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
    Finished `release` profile [optimized] target(s) in 0.00s
=== 8/12 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the guest program holds no path of this machine; its inner loops can be read (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 0.33s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.51s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/12 full-size M0 exit test (scripts/m0-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.15s
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=8.072 cycles_per_s=9.175e7 peak_rss_mb=7150 checks_passed=3
          7149600768  maximum resident set size
          8836438976  peak memory footprint
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.467 peak_rss_mb=654 checks_passed=3
           654114816  maximum resident set size
           539886480  peak memory footprint
wall time of this script: 36 s
M0 EXIT TEST PASSED
=== 10/12 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)
ok: tests/prompts/prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1070 tokens, shortest 47, longest 78
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
    Finished `release` profile [optimized] target(s) in 0.04s
Ran 5 tests in 2.280s
OK
wall time of this script: 118 s
M1 EXIT TEST PASSED
=== 11/12 M2 exit test, GPT-2 124M in the guest, mode plain (scripts/m2-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.00s
    Finished `release` profile [optimized] target(s) in 0.52s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.58s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m2/gpt2-16x16.txt 2>&1 | tee out/m2/guest.txt
RESULT execute mode=plain prompt=16 reply=16 weights_bytes=128057104 cycles=24116716849 gas=23026208459 wall_s=244.994 checks_passed=3
      245.62 real       471.13 user         7.56 sys
          5132484608  maximum resident set size
          4847784280  peak memory footprint
wall time of this script: 251 s
M2 EXIT TEST PASSED
=== 12/12 M3 exit test, GPT-2 124M in the guest, mode checked (scripts/m3-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.01s
    Finished `release` profile [optimized] target(s) in 0.15s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.40s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.50s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m3/gpt2-16x16.txt --mode checked --hints out/m3/hints-16x16.bin 2>&1 | tee out/m3/guest.txt
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3260186740 gas=4557022592 wall_s=36.800 checks_passed=4
       37.73 real        66.72 user         1.58 sys
          5960679424  maximum resident set size
          5674439504  peak memory footprint
wall time of this script: 49 s
M3 EXIT TEST PASSED
wall time of this script: 471 s
ALL TESTS PASSED
      471.00 real       768.58 user        31.12 sys
          7149600768  maximum resident set size
```

The quick tests once more, with everything built, and what the clone holds afterwards:

```
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/12 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py)
ok
=== 2/12 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/12 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/12 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.34s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s
=== 5/12 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 3.125s
OK
=== 6/12 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness (crates/model, claim, check, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.43s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    Finished `release` profile [optimized] target(s) in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.36s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/12 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
    Finished `release` profile [optimized] target(s) in 0.01s
=== 8/12 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the guest program holds no path of this machine; its inner loops can be read (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 0.15s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.51s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/12 full-size M0 exit test: skipped (--quick)
=== 10/12 M1 exit test on GPT-2 124M: skipped (--quick)
=== 11/12 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 12/12 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
wall time of this script: 16 s
ALL TESTS PASSED
       16.06 real        23.80 user         1.98 sys
           932806656  maximum resident set size
$ du -sh crates/sp1/target crates/guest/target target spike/m0/target convert/.venv attachments/raw/gpt2 out
1.5G	crates/sp1/target
189M	crates/guest/target
142M	target
1.4G	spike/m0/target
815M	convert/.venv
531M	attachments/raw/gpt2
259M	out
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
$ strings -a crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest | grep '\.rs' | grep -v '^library/' | sort
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/embedded-alloc-0.6.0/src/tlsf.rs
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-zkvm-6.10.0/src/allocators/embedded.rs
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-zkvm-6.10.0/src/lib.rs
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-zkvm-6.10.0/src/syscalls/halt.rs
cargo-home/registry/src/index.crates.io-1949cf8c6b5b557f/sp1-zkvm-6.10.0/src/syscalls/io.rs
check/src/challenge.rs
check/src/checked.rs
check/src/checks.rs
check/src/request.rs
model/src/forward.rs
model/src/prim.rs
model/src/product.rs
model/src/weights.rs
src/main.rs
$ git status --short | wc -l
       0
```

- **Run times** (measured, one run each). The quick tests as the first run in a fresh clone: 146.43 s, in
  which cargo reports 56.86 s and 57.75 s for the two builds that hold the SP1 SDK (steps 4 and 8). The
  whole suite, once built: 471.00 s, in which the M0 exit test printed 36 s for itself, the M1 exit test
  118 s, the M2 exit test 251 s and the M3 exit test 49 s. The quick tests once built: 16.06 s.
- **`--quick` skips** steps 9 to 12: the full-size M0 runs, and the M1, M2 and M3 exit tests, which need
  the GPT-2 download. It keeps every test on the synthetic models: the check natively, in Rust and in
  Python, and the guest in both modes with the tests of the guest program (step 8).
- **Memory.** The largest resident set of a single process was 2,139,897,856 bytes in the first quick
  run, 7,149,600,768 bytes in the whole suite and 932,806,656 bytes in the quick run once built
  (measured). In the whole suite that process is the M0 exit test's hash-and-sum over 100 MB, shown in
  the block with the same figure; its peak memory footprint here was 8,836,438,976 bytes. The guest run of
  the M3 exit test had 5,960,679,424 bytes resident and a peak memory footprint of 5,674,439,504 bytes,
  the guest run of the M2 exit test 5,132,484,608 and 4,847,784,280.
- **The guest program is the one of the first clone.** The `PROGRAM` line of this clone is the line of
  sections 2 and 4, the same size and the same SHA-256 of the file, in a folder whose path is longer.
  The list of source names is the list of section 4.
- **The request of 16 + 16 tokens in mode checked a second time, in this second folder.** Inside the
  suite the guest run reported the same 3,260,186,740 cycles and 4,557,022,592 PGU as in section 2, and
  took 36.800 s against 37.057 s (measured).
- **The M2 exit test now runs the guest of this milestone.** In mode plain it reported 24,116,716,849
  cycles and 23,026,208,459 PGU here, as in section 4, where the record of milestone M2 has
  24,147,804,228 and 23,056,097,599 for the guest of that milestone: the program changed between the
  milestones (the figures measured; the two runs of this file agree with each other). The digest of the
  logits is the same in all of them.
- **Disk** (`du`, powers of 1024). A checkout that has run the suite holds 1.5G under `crates/sp1/target`,
  189M under `crates/guest/target`, 142M under `target` and 1.4G under `spike/m0/target`, all ignored by
  git. `out` is 259M here; with the hints of `scripts/m3-extra-runs.sh` it grows by 1.1G (section 4).
  Nothing was installed outside the clone for this milestone; cargo keeps the crates it fetched in its
  own cache, whose size was not measured.
- `git status --short` prints no line at the end: the runs change no tracked file.

## 6. The figures of all runs, the estimates of `model/designs.py`, and the bounds

Four commands, run on this file with sections 5 and 8 in it, at the commit that adds this section. They
need only Python 3, so they give the same output in any checkout of that commit.

The run of section 2 beside mode plain, now with the two plain runs of this file:

```
$ python3 -I model/m3_checked.py | sed -n '/^== the run (measured)/,/^== where the cycles/p'
== the run (measured): 3,260,186,740 cycles, 4,557,022,592 PGU; prompt 16, reply 16, weights file 128,057,104 bytes, hints 15,317,056 bytes, 4 checks against the native forward pass passed
   PGU per cycle of the whole run: 1.398 (derived)
   mode plain on the same request, the guest of milestone M2 (measured, research/runs/M2-exit-test.md): 24,147,804,228 cycles, 23,056,097,599 PGU, 0.955 PGU per cycle
   plain over checked: 7.41 times the cycles, 5.06 times the PGU (derived). A cycle of mode checked costs more gas: more of its instructions are multiplications and SHA-256 rows
   mode plain on the same request with the guest of this milestone, same program as the checked run (measured, in this file): 24,116,716,849 cycles, 23,026,208,459 PGU; plain over checked 7.40 times the cycles, 5.05 times the PGU (derived)
   mode plain on the same request with the guest of this milestone, same program as the checked run (measured, in this file): 24,116,716,849 cycles, 23,026,208,459 PGU; plain over checked 7.40 times the cycles, 5.05 times the PGU (derived)
== where the cycles of the run go (regions measured; shares, sums and differences derived)
```

The request of 512 + 512 tokens as run, every execution of this file, and the timed commands:

```
$ python3 -I model/m3_checked.py | sed -n '/^== the request of 512 + 512 tokens in mode checked, as run/,$p'
== the request of 512 + 512 tokens in mode checked, as run (measured; the rest derived)
   22,108,731,834 cycles, 31,330,818,140 PGU, 1.417 PGU per cycle; the execute call took 222.6 s, 9.931e+07 cycles per second
   without the test aid: 21,236,730,778 cycles; the projection from 16 + 16 tokens was 2.286e+10, 1.077 times the run
   stop rule of M3: 2.6e+11 cycles; the run is 0.085 times that. The rule does not fire
   the estimate model/designs.py held before this milestone: 1.28e+10 to 2.60e+10 cycles, with no term for hashing the weights or for the challenges; the run without the test aid is inside that range
   design 1 on the same request: 8.599e+11 cycles, projected from the plain guest's run of 16 + 16 tokens (model/m2_guest.py; not run: over two hours). Design 1 projected over design 2 measured: 38.9 times the cycles, 40.5 without the test aid (derived)
   part                                                   cycles    share   rate
   the pass over the weight matrices               2,350,191,610   10.63%   19.025 per multiply-accumulate
   the per-token sums of products 1, 4, 5, 6, 7    3,191,199,132   14.43%   18.017 per multiply-accumulate
   the scores check                                2,023,677,714    9.15%   21.427 per multiply-accumulate
   the mix check                                   1,728,240,435    7.82%   18.299 per multiply-accumulate
   deriving the challenges                           112,876,912    0.51%   389.4 per pair
   copying the hints                                 293,558,063    1.33%   1.500 per value
   SHA-256 of the hints                            2,666,067,920   12.06%   3.406 per byte
   SHA-256 of the weights file, and loading it       452,544,954    2.05%   
   everything that is not a product                8,418,374,038   38.08%   19.08 per nonlinear value (441,115,136 of them)
   test aid: SHA-256 of the logits                   872,001,056    3.94%   
   the two attention checks together: 19.863 cycles per multiply-accumulate; one hinted value, hashed and copied: 15.125 cycles
   everything that is not a product, by what it grows with:
     per position: 4,905,787,725 cycles, 58.3 % of it, over 264,241,152 values counted per position = 18.57 cycles per value
     per attention pair: 2,817,517,722 cycles, 33.5 % of it, over 151,142,400 values counted per attention pair = 18.64 cycles per value
     per logit: 694,765,282 cycles, 8.3 % of it, over 25,731,584 values counted per logit = 27.00 cycles per value
   binding by SHA-256 on this request: hints and weights are 910,755,600 bytes; hashing them is 3,102,263,574 cycles, 14.03 % of the run (measured, share derived), and 1.155e+10 PGU at the 12.685 PGU per byte of the M0 run, 36.87 % of the PGU the run reported (projected)
== every execution in the file, in order (measured; rates and GB derived; 1 GB = 10^9 bytes): 7
    16 + 16  tokens, mode checked, gas estimation on :  3,260,186,740 cycles,  4,557,022,592 PGU,    37.1 s, 8.80e+07 cycles/s, 5.98 GB resident, 5.69 GB footprint
    64 + 64  tokens, mode checked, gas estimation on :  4,536,845,609 cycles,  6,345,161,780 PGU,    48.2 s, 9.42e+07 cycles/s, 6.52 GB resident, 6.10 GB footprint
   256 + 256 tokens, mode checked, gas estimation on : 10,819,522,496 cycles, 15,235,398,410 PGU,   108.7 s, 9.96e+07 cycles/s, 6.94 GB resident, 11.21 GB footprint
   512 + 512 tokens, mode checked, gas estimation on : 22,108,731,834 cycles, 31,330,818,140 PGU,   222.6 s, 9.93e+07 cycles/s, 8.43 GB resident, 11.98 GB footprint
    16 + 16  tokens, mode plain  , gas estimation on : 24,116,716,849 cycles, 23,026,208,459 PGU,   246.4 s, 9.79e+07 cycles/s, 5.13 GB resident, 4.85 GB footprint
    16 + 16  tokens, mode plain  , gas estimation on : 24,116,716,849 cycles, 23,026,208,459 PGU,   245.0 s, 9.84e+07 cycles/s, 5.13 GB resident, 4.85 GB footprint
    16 + 16  tokens, mode checked, gas estimation on :  3,260,186,740 cycles,  4,557,022,592 PGU,    36.8 s, 8.86e+07 cycles/s, 5.96 GB resident, 5.67 GB footprint
   the 2 executions of 16 + 16 tokens in mode checked with gas estimation: cycles and PGU the same in each
   the 2 executions of 16 + 16 tokens in mode plain with gas estimation: cycles and PGU the same in each
   peak memory footprint of the runs in mode checked against the size of their hints: 15 MB of hints, 5.67 GB; 15 MB of hints, 5.69 GB; 65 MB of hints, 6.10 GB; 316 MB of hints, 11.21 GB; 783 MB of hints, 11.98 GB
== wall time and largest resident set of every command shown under /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
     61.81 s  2,530,246,656 bytes =  2.53 GB  scripts/m1-setup.sh
    114.30 s  5,979,013,120 bytes =  5.98 GB  scripts/m3-exit-test.sh
     37.97 s  5,979,013,120 bytes =  5.98 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
    146.43 s  2,139,897,856 bytes =  2.14 GB  scripts/test-all.sh --quick
    471.00 s  7,149,600,768 bytes =  7.15 GB  scripts/test-all.sh
    245.62 s  5,132,484,608 bytes =  5.13 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
     37.73 s  5,960,679,424 bytes =  5.96 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
     16.06 s    932,806,656 bytes =  0.93 GB  scripts/test-all.sh --quick
```

- **The full request, part by part.** The parts add up to its 22,108,731,834 cycles; the script stops if
  they do not. Everything that is not a product is the largest part, 38.08 %, at 19.08 cycles per
  nonlinear value. The checks are four parts of 10.63 %, 14.43 %, 9.15 % and 7.82 %. Hashing the hints is
  12.06 %.
- **Rates on the full request**: 19.025 cycles per multiply-accumulate in the pass over the weight
  matrices, 18.017 in the per-token sums, 19.863 in the attention checks (21.427 for the scores, 18.299
  for the mix), 15.125 per hinted value, 389.4 per pair of challenges (derived). These are the rates
  `model/designs.py` reads.
- **The projection against the run.** From the request of 16 + 16 tokens the full request was projected
  at 2.286 x 10^10 cycles without the test aid; the run has 21,236,730,778, so the projection was 1.077
  times the run (derived). Most of the difference is the attention checks, which cost less per
  multiply-accumulate on a long request.
- **Design 1 against design 2 on the full request**: 38.9 times the cycles, from a projection of design 1
  and a measurement of design 2 (derived). On the request of 16 + 16 tokens, where both were measured
  with one program: 24,116,716,849 cycles against 3,260,186,740, 7.40 times, and 5.05 times the PGU
  (derived; the first block).
- **Cycles and PGU are the same** in the two runs of the request of 16 + 16 tokens in each mode. The two
  runs of a mode were made in the two clones, whose folders have paths of different lengths: mode
  checked in sections 2 and 5, mode plain in sections 4 and 5. The first recording of this file had
  this line too: its two clones happened to give the same figures, and the difference showed in another
  checkout (the check named at the top of this file). So this line alone does not show that the gas is
  the same in every folder. Section 8 has the rest: the two clones and a third folder build one file of
  the guest, and the program built before the correction gives two figures in folders of the lengths
  of the two clones.
- **Memory.** The peak memory footprint of the runs in mode checked goes from 5.67 GB to 11.98 GB with
  the size of the hints.
- The last block lists each timed command once. The guest runs of the M2 and M3 exit tests appear inside
  the whole suite of section 5, and the M3 one also inside the exit test of section 2.

What `model/designs.py` prints when it reads its rates from this file, which is what the documents quote:

```
$ python3 -I model/designs.py
== budget per multiply-accumulate (Llama 3.1 8B request, 7.553e+12 MACs)
  10,000x: 57.08 ps of GPU time per MAC
   1,000x: 5.71 ps of GPU time per MAC
  one tree-level element per MAC (84.6 ps): 1.48e+04 x
  one committed element per MAC (134.7 ps): 2.36e+04 x
  one lookup per MAC (297.0 ps): 5.20e+04 x
  two lookups per MAC: 1.04e+05 x
== rates measured on the checked guest of GPT-2 124M (milestone M3), which replace the guesses
  from the run of 512 + 512 tokens in research/runs/M3-exit-test.md (measured cycles of SP1's cycle tracker over counts that follow from the dimensions: derived, python3 -I model/m3_checked.py)
  one multiply-accumulate of the check, both challenges: 19.02 cycles in the pass over a weight matrix, 18.02 in the per-token sums, 19.86 in the attention checks; the guess was 15
  one hinted value: 15.13 cycles (3.406 per byte of SHA-256 over 4 bytes, and 1.50 to copy it); one pair of challenges: 389 cycles
  everything that is not a product, per nonlinear value of GPT-2 124M: 19.08 cycles; the guess was 5 to 40
== design 2, guest checks matmuls (Llama 3.1 8B), cycles per request (projected: the GPT-2 rates of the check and of the hints; the cost per nonlinear value is an assumption)
  weight pass 1.428e+11 | per-token terms 4.959e+10 | attention 3.201e+10 | challenges 1.0e+09 | hints 3.2e+10 | weights hash 2.6e+10 | nonlinear values 5.503e+09
   5 instr/value | one request 3.11e+11 cycles = 2.05e+05 x | weight pass and weights hash shared by a large batch = 9.43e+04 x | Airbender, 35.1 M/s (asserted, self-reported)
   5 instr/value | one request 3.11e+11 cycles = 3.72e+05 x | weight pass and weights hash shared by a large batch = 1.71e+05 x | OpenVM, 19.4 M/s (asserted, vendor post)
   5 instr/value | one request 3.11e+11 cycles = 9.21e+05 x | weight pass and weights hash shared by a large batch = 4.23e+05 x | SP1, 7.83 M/s (asserted, self-reported)
   5 instr/value | one request 3.11e+11 cycles = 1.56e+04 x | weight pass and weights hash shared by a large batch = 7.14e+03 x | projected VM at 2.16 ns per cycle
  10 instr/value | one request 3.38e+11 cycles = 2.24e+05 x | weight pass and weights hash shared by a large batch = 1.12e+05 x | Airbender, 35.1 M/s (asserted, self-reported)
  10 instr/value | one request 3.38e+11 cycles = 4.05e+05 x | weight pass and weights hash shared by a large batch = 2.03e+05 x | OpenVM, 19.4 M/s (asserted, vendor post)
  10 instr/value | one request 3.38e+11 cycles = 1.00e+06 x | weight pass and weights hash shared by a large batch = 5.04e+05 x | SP1, 7.83 M/s (asserted, self-reported)
  10 instr/value | one request 3.38e+11 cycles = 1.69e+04 x | weight pass and weights hash shared by a large batch = 8.52e+03 x | projected VM at 2.16 ns per cycle
  40 instr/value | one request 5.04e+11 cycles = 3.33e+05 x | weight pass and weights hash shared by a large batch = 2.22e+05 x | Airbender, 35.1 M/s (asserted, self-reported)
  40 instr/value | one request 5.04e+11 cycles = 6.02e+05 x | weight pass and weights hash shared by a large batch = 4.01e+05 x | OpenVM, 19.4 M/s (asserted, vendor post)
  40 instr/value | one request 5.04e+11 cycles = 1.49e+06 x | weight pass and weights hash shared by a large batch = 9.93e+05 x | SP1, 7.83 M/s (asserted, self-reported)
  40 instr/value | one request 5.04e+11 cycles = 2.52e+04 x | weight pass and weights hash shared by a large batch = 1.68e+04 x | projected VM at 2.16 ns per cycle
  19.08 cycles/value, the GPT-2 figure | one request 3.88e+11 cycles = 2.57e+05 x | weight pass and weights hash shared by a large batch = 1.45e+05 x | Airbender, 35.1 M/s (asserted, self-reported)
  19.08 cycles/value, the GPT-2 figure | one request 3.88e+11 cycles = 4.64e+05 x | weight pass and weights hash shared by a large batch = 2.63e+05 x | OpenVM, 19.4 M/s (asserted, vendor post)
  19.08 cycles/value, the GPT-2 figure | one request 3.88e+11 cycles = 1.15e+06 x | weight pass and weights hash shared by a large batch = 6.52e+05 x | SP1, 7.83 M/s (asserted, self-reported)
  19.08 cycles/value, the GPT-2 figure | one request 3.88e+11 cycles = 1.94e+04 x | weight pass and weights hash shared by a large batch = 1.10e+04 x | projected VM at 2.16 ns per cycle
== design 3, inner products free, nonlinear values still RISC-V code (Llama 3.1 8B)
   5 instr/value: 1.82e+04 x | Airbender, 35.1 M/s (asserted, self-reported)
   5 instr/value: 3.29e+04 x | OpenVM, 19.4 M/s (asserted, vendor post)
   5 instr/value: 8.15e+04 x | SP1, 7.83 M/s (asserted, self-reported)
   5 instr/value: 1.38e+03 x | projected VM at 2.16 ns per cycle
  10 instr/value: 3.64e+04 x | Airbender, 35.1 M/s (asserted, self-reported)
  10 instr/value: 6.58e+04 x | OpenVM, 19.4 M/s (asserted, vendor post)
  10 instr/value: 1.63e+05 x | SP1, 7.83 M/s (asserted, self-reported)
  10 instr/value: 2.75e+03 x | projected VM at 2.16 ns per cycle
  40 instr/value: 1.45e+05 x | Airbender, 35.1 M/s (asserted, self-reported)
  40 instr/value: 2.63e+05 x | OpenVM, 19.4 M/s (asserted, vendor post)
  40 instr/value: 6.52e+05 x | SP1, 7.83 M/s (asserted, self-reported)
  40 instr/value: 1.10e+04 x | projected VM at 2.16 ns per cycle
  19.08 cycles/value, the GPT-2 figure (projected): 6.94e+04 x | Airbender, 35.1 M/s (asserted, self-reported)
  19.08 cycles/value, the GPT-2 figure (projected): 1.26e+05 x | OpenVM, 19.4 M/s (asserted, vendor post)
  19.08 cycles/value, the GPT-2 figure (projected): 3.11e+05 x | SP1, 7.83 M/s (asserted, self-reported)
  19.08 cycles/value, the GPT-2 figure (projected): 5.26e+03 x | projected VM at 2.16 ns per cycle
  target  1,000x at 35.1 M/s: 0.28 cycles per nonlinear value
  target  1,000x at 53.5 M/s (marginal): 0.42 cycles per nonlinear value
  target  2,000x at 35.1 M/s: 0.55 cycles per nonlinear value
  target  2,000x at 53.5 M/s (marginal): 0.84 cycles per nonlinear value
  target 10,000x at 35.1 M/s: 2.75 cycles per nonlinear value
  target 10,000x at 53.5 M/s (marginal): 4.19 cycles per nonlinear value
== design 4, two anchors for the nonlinear values only (Llama 3.1 8B); the matmul precompile is extra
  2 committed elements + 3 lookups per value at tessera's measured unit costs: 6.4 GPU-s = 1.48e+02 x
  each value read and written through VM memory, 9 cells per access at SP1's 2.60 ns per cell: 258 GPU-s = 5.98e+03 x
== GPT-2 124M at 512 + 512 tokens (parameters 1.2432e+08, MACs 1.164e+11, nonlinear values 4.411e+08)
  design 1, estimate: 5.67e+11 cycles (4.875 instructions per multiply-add, the hand-unrolled int8 loop); projected from the plain guest of milestone M2: 8.60e+11 cycles (python3 -I model/m2_guest.py)
  design 2 at the measured rates, in cycles: weight pass 2.350e+09 | per-token sums 3.191e+09 | attention checks 3.752e+09 | challenges 1.129e+08 | hints 2.960e+09 | weights hash 4.525e+08 | nonlinear values 8.418e+09 | total 2.124e+10 (derived)
  design 2, the run itself: 22,108,731,834 cycles and 31,330,818,140 PGU for 512 + 512 tokens in SP1's executor (measured), of which 872,001,056 cycles hash the logits, a test aid that a prover would drop: 21,236,730,778 without it (derived). The formula gives 1.0000 times that
  design 1 projected over design 2 measured: 38.9 times the cycles; over the estimate of design 1: 25.7 (derived)
  GPU time at each published rate (projected; design 2 from the measured cycles)
  Airbender, 35.1 M/s (asserted, self-reported): design 1 5.67e+11 cycles = 4.5 GPU-h; from the M2 run 8.60e+11 cycles = 6.8 GPU-h
      design 2: 2.21e+10 cycles = 10 GPU-min
  OpenVM, 19.4 M/s (asserted, vendor post): design 1 5.67e+11 cycles = 8.1 GPU-h; from the M2 run 8.60e+11 cycles = 12.3 GPU-h
      design 2: 2.21e+10 cycles = 19 GPU-min
  SP1, 7.83 M/s (asserted, self-reported): design 1 5.67e+11 cycles = 20.1 GPU-h; from the M2 run 8.60e+11 cycles = 30.5 GPU-h
      design 2: 2.21e+10 cycles = 47 GPU-min
== hints: how many values the host hands to the guest (derived), and what they cost in the guest
  GPT-2 124M: 1.96e+08 hinted values = 0.78 GB as int32; at 15.13 cycles per value 2.96e+09 cycles (derived from the measured rates); the guess before milestone M3 was 1.0e+09
  Llama 3.1 8B: 2.15e+09 hinted values = 8.59 GB as int32; at 15.13 cycles per value 3.25e+10 cycles (projected); the guess before milestone M3 was 1.5e+10
== Llama 3.1 8B, design 2 at 10 cycles per nonlinear value and 35.1 M cycles per second: 2.24e+05 x = 9,643 GPU-s = 2.7 GPU-h (projected)
== Llama 3.1 8B, design 2 at 19.08 cycles per nonlinear value and 35.1 M cycles per second: 2.57e+05 x = 11,067 GPU-s = 3.1 GPU-h (projected)
```

- The second block of this output is clause 3 of the exit test in its final form: the rates of the run
  of 512 + 512 tokens in place of the guesses.
- **GPT-2 124M.** The line `design 2 at the measured rates` lays the run out with the formula; its total
  is the run without the test aid, to four decimals. The GPU times and prices are projections from
  published prover rates and a rental index; nothing was proved, and no GPU was used.
- **Llama 3.1 8B.** Every figure is a projection: the rates of the check, of the challenges and of the
  hints are those of the GPT-2 guest, the weights are priced as one byte each at the rate of the hash,
  and the cost per nonlinear value is the assumed 5, 10 or 40 instructions, with one more line at the
  19.08 cycles that GPT-2 measured. No integer version of that model exists here and none of it was run.
- These are estimates for a workload the zkVMs named in the output were not built for; they are not a
  benchmark of any of them.

The bounds of the sums inside the check (`specs/SPEC-0002-checked-matmul.md`, section 7):

```
$ python3 -I model/m3_bounds.py
== the field: p = 2^61 - 1 = 2,305,843,009,213,693,951; a signed 128-bit integer holds magnitudes below 2^127
   largest model a weights file may describe (SPEC-0003, section 5.1): a weight matrix of up to 16,777,216 rows (the vocabulary) and 16,384 inputs, 65,536 positions, 4,096 entries per head (one head)
== the largest magnitude of each accumulation of crates/check (derived)
   sum                                                   any file  GPT-2 124M   where
   pass over a weight matrix: sum_i W[i][j] * r[i]     below 2^92  below 2^84   field::dot_column
   weight product, hinted side: sum_i Y[i] * r[i]     below 2^116 below 2^108   field::dot in checks::Linear::row
   weight product, operand side: sum_j X[j] * v[j]    below 2^106  below 2^87   field::dot in checks::Linear::row
   scores, running sum: u[c] + K[i][c] * r[i]          below 2^93  below 2^73   checks::Scores::row
   scores, hinted side: sum_{j<=i} S[i][j] * r[j]     below 2^108 below 2^101   field::dot in checks::Scores::row
   scores, operand side: sum_c Q[i][c] * u[c]         below 2^104  below 2^79   field::dot in checks::Scores::row
   mix, per position: z[j] = sum_c V[j][c] * r[c]     below 2^104  below 2^81   field::dot in checks::Mix::value
   mix, hinted side: sum_c O[i][c] * r[c]             below 2^104  below 2^97   field::dot in checks::Mix::row
   mix, operand side: sum_{j<=i} P[i][j] * z[j]       below 2^108  below 2^77   field::dot in checks::Mix::row
   difference of the two sides of a check             below 2^117 below 2^109   field::agree
   all 10 are below 2^127; the largest is below 2^117, 10 bits to spare
   the mix weights of a row are not negative and sum to at most 2^16, so for GPT-2 124M the operand side of the mix is bounded by that sum, not by the number of positions
== reduction to a field element (field::reduce), for any signed 128-bit integer x
   x = lo + 2^61 * mid + 2^122 * top with lo, mid below 2^61 and -32 <= top <= 31; lo + mid + (p + top) is at most 6,917,529,027,641,081,884, below 2^63, so it fits an unsigned 64-bit integer
   folded once more it is at most p + 2, below 2 p: one conditional subtraction gives a value below p
== why equality in the field is equality of integers, for one result
   a hinted result is a 32-bit word, at most 2^31 in magnitude; the product it stands for is at most 2^31 - 1 (SPEC-0003, section 7); they differ by at most 4,294,967,295, below 2^32, which is below p: a difference that is not zero is not zero in the field
== a challenge entry: 61 bits of a hash
   a 61-bit string takes 2^61 values and the field has p = 2^61 - 1 elements: the one string that is not a field element, p itself, is mapped to 0, so 0 is drawn with probability 2 / 2^61 and every other element with 1 / 2^61, if the hash output is uniform (an assumption about SHA-256, not a result)
   log2(p) = 61.000000
```

## 7. Not done, and limits

- Nothing was proved, and no GPU was used. Cycles and PGU are what SP1's executor reports.
- **No security claim.** The check is specified as built in `specs/SPEC-0002-checked-matmul.md`, a draft
  whose section 9 is a sketch. This file shows that honest hints pass and that the changed hints of the
  tests are rejected. It shows nothing about hints chosen to pass, and the wrong hints tried are on small
  synthetic models; the tamper tests on GPT-2 124M are milestone M4.
- One model, two requests analysed in full, one machine; wall times and memory are single runs.
- Design 1 was not run on the request of 512 + 512 tokens. Its figure is the projection of milestone M2.
- Nothing was tuned: the loops of the check are as the compiler left them, the running sum of the scores
  check is reduced at every step, the code outside the products is that of milestone M1, and weights and
  hints are hashed with SHA-256.
- SP1's cycle tracker reports cycles, not gas. The PGU of the hashes is a projection from the rate of the
  M0 run, and how the rest of the PGU divides between the checks and the other code was not measured.
- The reported PGU counts memory rows per chunk of the gas estimator, not per proving shard
  (`research/evidence/sp1-findings.md`, section H4), and leaves out the initialise and finalise rows of
  memory (`research/runs/M0-exit-test.md`, section 5): for a guest that reads 0.91 GB of input that is a
  cost the report does not show. It is not the cost of a proof.
- The guest program is the same file in the three folders of this file (sections 2, 5 and 8). Nothing
  was tried on another machine, another operating system or another build of the toolchain; SP1's
  Docker build was not used, and no verification key was computed. The prover gas is reproduced by the
  commands of this file as far as that goes.
- A failed check stops the guest with a panic, exit code 1. Whether it should use the exit code that SP1
  gives to a prover's bad input was not looked into (`specs/SPEC-0002-checked-matmul.md`, section 14).
- The public values still hold a digest of the logits that only the tests need: 3.94 % of the cycles of
  the full request.
- Decision P-8, how weights and hints are bound, is not made. SHA-256 is the working choice.

## 8. The guest program and the folder of the checkout: before and after the correction

Recorded in the second clone directly after section 5, at the same commit, between 07:45 and 07:50 on
22 Nov 2026 local time. This section is the test of the cause that the top of this file names. The
commands are run from the second clone, `another-place`; `../clean` is the first clone, of sections 1 to
4, which was still in place beside it.

### The corrected program in three folders

The two clones, the first clone first:

```
$ ../clean/crates/sp1/target/release/intgpt2-sp1 program; crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
```

- **One line twice**: the same size and the same SHA-256 of the file, in folders whose paths have 127
  and 135 characters.

A third folder, with a longer path. A clone of this clone is made there, at the same commit, and the
guest built in it. Then the request of 16 + 16 tokens is run in mode checked, on the weights file and
the hints of this clone. Of the run only the cycles and the gas are printed, and not as a `RESULT`
line: `model/m3_checked.py`, which reads this file, counts every `RESULT` line as a run with its lines
of `/usr/bin/time`, which this run does not have.

```
$ source scripts/env.sh
HERE="$PWD"
git clone -q . ../third-folder-of-another-length && cd ../third-folder-of-another-length
echo "== ../third-folder-of-another-length, at commit $(git rev-parse --short HEAD): the path of this folder has $(pwd | tr -d "\n" | wc -c | tr -d " ") characters"
(cd crates/sp1 && cargo build --release 2>&1 | grep -E "^(error|    Finished)")
crates/sp1/target/release/intgpt2-sp1 program
RUN="$(crates/sp1/target/release/intgpt2-sp1 execute --weights "$HERE/out/gpt2-int.bin" --request tests/requests/gpt2-16x16.txt --mode checked --hints "$HERE/out/m3/hints-16x16.bin" | sed -n "s/^RESULT execute \(mode=checked prompt=16 reply=16\) .*\(cycles=[0-9]* gas=[0-9]*\).*/\1 \2/p")"
echo "the program built in this folder: $RUN"
== ../third-folder-of-another-length, at commit e8ce7f8: the path of this folder has 152 characters
    Finished `release` profile [optimized] target(s) in 1m 00s
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
the program built in this folder: mode=checked prompt=16 reply=16 cycles=3260186740 gas=4557022592
```

- **The same line a third time**, in a folder whose path has 152 characters, and the cycles and the
  prover gas that sections 2 and 5 have for this request: 3,260,186,740 and 4,557,022,592 PGU (measured).

### The program as it was built before the correction

Two more clones are made from this one, in folders whose paths have the lengths of the two clones of
this file, and checked out at commit `f545b4f`, the last commit of the first recording. In each the
guest is built, and the same request is run in the same way.

```
$ source scripts/env.sh
HERE="$PWD"
ELF=crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest
GAS=""
for name in older older-program; do
  git clone -q . ../$name && git -C ../$name checkout -q f545b4f && cd ../$name
  echo "== ../$name, at commit $(git rev-parse --short HEAD): the path of this folder has $(pwd | tr -d "\n" | wc -c | tr -d " ") characters"
  (cd crates/sp1 && cargo build --release 2>&1 | grep -E "^(error|    Finished)")
  echo "guest program: $(wc -c < $ELF | tr -d " ") bytes; strings in it that hold the path of this folder: $(strings -a $ELF | grep -c "$PWD")"
  RUN="$(crates/sp1/target/release/intgpt2-sp1 execute --weights "$HERE/out/gpt2-int.bin" --request tests/requests/gpt2-16x16.txt --mode checked --hints "$HERE/out/m3/hints-16x16.bin" | sed -n "s/^RESULT execute \(mode=checked prompt=16 reply=16\) .*\(cycles=[0-9]* gas=[0-9]*\).*/\1 \2/p")"
  echo "the program built in this folder: $RUN"
  GAS="$GAS ${RUN##*gas=}"
  cd "$HERE"
done
set -- $GAS
echo "== prover gas of the program built in ../older less that of the program built in ../older-program (derived): $(($1 - $2))"
== ../older, at commit f545b4f: the path of this folder has 127 characters
    Finished `release` profile [optimized] target(s) in 58.74s
guest program: 205496 bytes; strings in it that hold the path of this folder: 8
the program built in this folder: mode=checked prompt=16 reply=16 cycles=3260186740 gas=4557022593
== ../older-program, at commit f545b4f: the path of this folder has 135 characters
    Finished `release` profile [optimized] target(s) in 59.54s
guest program: 205544 bytes; strings in it that hold the path of this folder: 8
the program built in this folder: mode=checked prompt=16 reply=16 cycles=3260186740 gas=4557022592
== prover gas of the program built in ../older less that of the program built in ../older-program (derived): 1
```

- **Before the correction the prover gas depended on the folder.** Built in a folder whose path has 127
  characters, the program was 205,496 bytes and reported 4,557,022,593 PGU; built in a folder whose path
  has 135 characters, it was 205,544 bytes and reported 4,557,022,592 PGU (measured). Each held the path
  of its folder in 8 strings. The cycles were the same, 3,260,186,740. The last line of the block is the
  difference of the two gas figures (derived).
- **Since the correction it does not, in these folders.** The clones of sections 2 and 5 lie in folders
  of the same two lengths; they and the third folder build one file and report one figure (measured).
  The first of the two older programs has the size of the program of the first recording of this file,
  205,496 bytes, and reports the prover gas that recording had for this request.
- **This block and the next are the parts of this file whose figures depend on the folder they are run
  in**; that is what they show. In folders with other paths, or on a machine whose cargo home has
  another path, the older programs may report other figures, or one figure twice.
- **Why.** SP1 counts a row of its table `StateBump` for an instruction that is not a branch or a jump
  when execution runs on from it into the next 2^16 bytes of code, and the strings with the paths lie
  in front of the code, so their length decides which instruction that is (read in the source at
  `d83ed91`; `research/evidence/sp1-findings.md`, section H10). How many such rows a run has is not in
  SP1's report: the explanation is what the source says and what this block agrees with, not a count.

### The program after the first step of the correction

The first step, commit `bbdcc00`, had the compiler write fixed names in place of the paths, and nothing
more. The second recording of this file was made from it. Its `intgpt2-sp1 program` printed three
figures: the size and the SHA-256 of the file, and `loaded_sha256`, a SHA-256 of what SP1's executor
loads from the file, the entry point and the load segments. The first two commands below take from the
history of this repository what the second recording has about its two clones, which lay in folders
with the names of the two clones of this file: their `PROGRAM` lines, and the hashes that the names of
their symbols carry for each crate of this repository in the guest. Then the third folder is checked
out at that commit, the guest is built there once more, and the same two things are printed for it.
`llvm-nm`, which lists the symbols of a program, is part of the `succinct` Rust toolchain.

```
$ source scripts/env.sh
echo "== the two clones of the second recording: their PROGRAM lines, and the hashes in the names of their symbols"
git show 12d8518:research/runs/M3-exit-test.md | grep "^PROGRAM" | sort -u
git show 12d8518:research/runs/M3-exit-test.md | grep "^Cs[0-9A-Za-z]*_13intgpt2"
cd ../third-folder-of-another-length && git checkout -q bbdcc00
echo "== ../third-folder-of-another-length, now at commit $(git rev-parse --short HEAD): the same two things"
(cd crates/sp1 && cargo build --release 2>&1 | grep -E "^(error|    Finished)")
crates/sp1/target/release/intgpt2-sp1 program
NM="$(ls "$(rustc +succinct --print sysroot)"/lib/rustlib/*/bin/llvm-nm)"
"$NM" crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest | grep -o "Cs[0-9A-Za-z]*_13intgpt2_[a-z]*" | sort -u | tr "\n" " "; echo
== the two clones of the second recording: their PROGRAM lines, and the hashes in the names of their symbols
PROGRAM file_bytes=204536 file_sha256=0e3b80818ef5e1fa785ccdb5a4e2de7d0cdaa615924c5a9e6ce0683a45ec294e loaded_sha256=10f6914c0a107511eecd4bc63a22be7fcba1cc7f1ec9e4118e97710da96afe1b
PROGRAM file_bytes=204536 file_sha256=5b8475813d5154175f54afa3d278b63e95e2a979822acbeb5d445af2237ae168 loaded_sha256=10f6914c0a107511eecd4bc63a22be7fcba1cc7f1ec9e4118e97710da96afe1b
Cs4xOKF8aqIk5_13intgpt2_check Csib7WKYZqxPH_13intgpt2_claim Csk4eJWuVWUfW_13intgpt2_model CskhxAbd1CBrH_13intgpt2_guest 
Cs6dNrEgFsbKQ_13intgpt2_check CshhLXZTLWldx_13intgpt2_model CsiaAd5QdwQNx_13intgpt2_guest CsjXzDdc5Stma_13intgpt2_claim 
== ../third-folder-of-another-length, now at commit bbdcc00: the same two things
    Finished `release` profile [optimized] target(s) in 5.52s
PROGRAM file_bytes=204520 file_sha256=767730090fbd7499c80876ec136d6bf5b86d8fa089a226be35cf7ba431d74b41 loaded_sha256=7f5a2a55bd1237948a3962e710a96fb2b99af7f4e8a23c73bfdb4e2ddd80e227
Cs4qUOJOqEDKb_13intgpt2_check Cs7H2cCwuKGGP_13intgpt2_claim Cs981GoV7dE98_13intgpt2_model CsyyOtI1D54b_13intgpt2_guest 
```

- **Three folders, three files.** After the first step the SHA-256 of the file still differed from
  folder to folder. What the executor loads was the same in the two clones of the second recording,
  and it is another in the third folder, where the file is also shorter: 204,520 bytes against 204,536.
  So the first step did not make the program the same in every folder.
- **What differed: the names of the symbols.** Cargo hands the compiler a hash for each crate, the
  compiler writes it into the names, and for `model`, `claim` and `check`, which lay outside the
  guest's workspace, and for the guest, which depends on them, the hash is another in each of the
  three folders. The names are not loaded. But a hash is written with as many characters as it needs,
  and in the third folder the one of the guest needs one fewer: `yyOtI1D54b`, where the two clones
  have `khxAbd1CBrH` and `iaAd5QdwQNx`. The table of names is shorter there. What that does to a
  loaded byte was found by comparing two files during the correction, and no command of this file
  shows it: the ELF header holds the offset of the section table, which follows the names, and the
  header lies inside the first load segment.
- **The second step**, commit `5a35ee1`: `crates/guest` reaches the three crates through links inside
  its own folder, so that they lie inside its workspace (`crates/README.md`, "The guest program and
  the folder of the checkout"). The hashes then do not depend on the folder, and neither does any byte
  of the file: the first part of this section.
- **What this section does not show:** that the program is the same on another machine, with another
  operating system or another build of the toolchain. That was not tried.

## 9. Notes added at milestone M4 (22 Nov 2026)

Nothing above was changed. These notes say where the record above no longer matches what the repository
does or says now.

- **Two lines of `python3 -I model/m3_checked.py` are worded differently now.** Sections 3 and 6 show the
  output of the script as it was when they were recorded. Two things in it were corrected at milestone
  M4, after the verification of this milestone, and no figure changed:
  - the line that starts `plain over checked:` ended with "A cycle of mode checked costs more gas: more
    of its instructions are multiplications and SHA-256 rows". That stated a cause that was not
    measured: SP1 reports gas for a whole run only. The line now says that a cycle of mode checked is
    reported at more gas, that why was not measured, and that what the file shows is the figure for the
    rest of the run without its hashes, 0.983 PGU per cycle, which the script prints further down
    (projected);
  - the line `mode plain on the same request with the guest of this milestone` was printed twice in
    section 6, once for each of the two plain runs in this file. It is printed once now and says that
    two runs gave the same counts.
  The block as the script prints it now is recorded in `research/runs/M4-exit-test.md`, section 5.
  `scripts/m3-exit-test.sh` and `scripts/test-all.sh` call the script, so a run of either today prints
  the new wording.
- **The tamper tests on GPT-2 124M exist.** Section 7 says they are milestone M4. Their record is
  `research/runs/M4-exit-test.md`. The guest program did not change for them: the exit test of M4
  prints the `PROGRAM` line of this file and stops if it is another, and its control ran the request of
  section 2 again with the same cycles and the same prover gas.
- **The section table of the guest program is printed by a command now.**
  `research/evidence/sp1-findings.md`, section H10, says that the read-only data of the program lies
  before its code and that the code crosses one boundary of 2^16 bytes; this file has no command that
  shows either. `python3 -I model/guest_loops.py --sections` prints the table and the count; its output
  for this program is in `research/runs/M4-exit-test.md`, section 5.

