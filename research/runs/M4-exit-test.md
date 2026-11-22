# M4 exit test: transcript

Date: 22 Nov 2026. Milestone M4 of `plan/BUILD-PLAN.md` (tamper tests). **Result: passed.** No stop rule
of the plan applies to this milestone.

Everything below ran in SP1's local executor on a laptop. Nothing was proved and no GPU was used. These
are tests of this project's guest program; they are not a benchmark of SP1. **No security claim is
made.** A tamper case that passes shows that this change was refused. It shows nothing about changes
that were not tried, and nothing about a prover who chooses a wrong value with care:
`specs/SPEC-0002-checked-matmul.md` is a draft that nobody has reviewed.

**The guest program is the one of milestone M3.** This milestone changed the host side only. The exit
test prints the `PROGRAM` line of the guest it built and stops unless that line is in the record of M3
(section 2), and its control runs the request of M3 again and executes the same cycles (section 3).

What a tamper case is. From a request that the guest accepts in mode checked, the request of 16 + 16
tokens of the M2 and M3 exit tests, one thing is changed: a weight, a prompt token, a reply token or a
hint. The case says what must happen: which requirement of the guest is no longer met. It passes only
if all of this holds:

1. the native run of the guest's steps refuses the changed inputs for the expected reason;
2. the guest ends with exit code 1, the code of a panic;
3. the guest commits no public values;
4. the guest's panic is raised in the expected source file and carries the expected message, word for
   word: for a failed check that names the product, the block, the head and the position.

A case that must be accepted passes only if the guest ends with exit code 0 and commits the claim it was
given and the digest of the logits that the native forward pass computes. The cases are made by
`Base::cases` in `crates/host/src/tamper.rs` and listed in `crates/README.md`, "Tamper tests".

The exit test has four clauses. Where each is shown:

| Clause | Evidence |
|---|---|
| A changed weight makes the guest fail | section 2, cases 1 to 3: one flipped bit in the first, the middle and the last byte of the weights file, the claim as it was. Each ends with exit code 1, no public values and the panic `the SHA-256 of the weights file is not the model commitment`, after 436,201,320 cycles. Section 3: `CLAUSE holds`, 3 of 3 |
| A changed prompt token makes the guest fail | section 2, cases 11, 18 and 24: the first and the last prompt token with the hints as they were (the check of product 1, block 0, at the token's position fails), and the last prompt token with hints made again for the changed prompt (the top-token rule fails). Section 3: 3 of 3 |
| A changed reply token makes the guest fail | section 2, cases 19, 20, 22 and 25 to 27: the first, the middle and the last reply token, each with the hints as they were and with hints made again. Section 3: 6 of 6 |
| A changed hint makes the guest fail | section 2, cases 4 to 10, 12 to 17, 21 and 23: the hints one byte short, one value short and one value long; the first and the last hinted value; one value of each of the seven kinds of product; two neighbours exchanged and two values far apart; and one change that every later computation rounds away. Section 3: 15 of 15 |

What else the milestone was asked for, and where it is:

| Asked for | Evidence |
|---|---|
| The honest request passes under the same harness | section 2, case 29, `control`: exit code 0, 218 bytes of public values, 3,260,186,740 cycles and 4,557,022,592 PGU. Section 3 compares those two figures with the record of milestone M3: `IDENTICAL` |
| What the changed-weight case does not show | section 2, case 28: one weight changed and the commitment of the claim set to the SHA-256 of the changed file, hints made again. The guest accepts, as it must: this is a claim about another model, and only whoever compares the commitment with the published one can refuse it |
| A change by one that leaves every later integer as it was, which only the check can catch | section 2, case 8, `hint-absorbed`. The comparison that finds it is `downstream` in `crates/host/src/tamper.rs`; the test `an_absorbed_change_leaves_every_later_value_as_it_was` (section 2, the native tests) asserts it on the synthetic models, and `Base::absorbed` makes the same comparison on GPT-2 124M when it builds the case |
| Each test requires the reason, not only a non-zero exit code | every `CASE` line of section 2 has the expected reason, the reason the native run found, and the guest's exit code, public values and panic; a case with any of them otherwise prints `FAIL` and a `FAULT`. The test `a_stop_for_another_reason_does_not_pass` (section 2, the tests in the guest) holds the harness to it |
| A failed run commits no public values | every refused case of section 2: `0 bytes of public values` |
| A wider sweep on a synthetic model, natively, and a smaller sample through the guest | section 2, "The wider sweep": every hinted value of one request on each of the three synthetic models, in four ways; the test `a_seeded_sample_of_changed_hints_stops_the_guest_at_the_check_of_its_place` sends 96 changed values per model through the guest (section 5 prints the constant and the seed) |
| What SP1's source says a hint check should end with, and what follows for the exit code | not a run: `research/evidence/sp1-findings.md`, section H11, with the comment quoted; `specs/SPEC-0002-checked-matmul.md`, section 14. The guest was not changed. Section 2 shows what the guest does today: exit code 1 in every refused case; the test `a_guest_without_its_hints_is_halted_by_sp1_with_exit_code_3` shows the one way it ends with code 3 |
| `scripts/test-all.sh` runs everything; how long each part takes now | section 4 |
| Blocks recorded again because a correction changed a line that a script prints; checks for the corrections carried over from the verification of M3 | section 5 |

| | |
|---|---|
| Machine | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64. Printed under "Machine" in section 2 |
| Rust | rustc 1.99.0 (b940084d7 2026-09-28), cargo 1.99.0 |
| SP1 | release `v6.10.0`, commit `d83ed91f96701209613720708f36ffce0e98ed33`; `cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)`; crates `sp1-sdk` (with its feature `profiling`), `sp1-build` and `sp1-zkvm` 6.10.0 from crates.io |
| Guest compiler | the `succinct` toolchain, rustc 1.96.0-dev, target `riscv64im-succinct-zkvm-elf`; built as at milestone M3 (`research/runs/M3-exit-test.md`) |
| Guest program | 204,360 bytes, SHA-256 `8b2b9942...bf06` (in full in sections 2 and 4; `intgpt2-sp1 program` prints it). The file of the record of milestone M3, and the same file in the two folders of this recording |
| protoc | libprotoc 29.4 |
| Python | 3.14.7 for the scripts under `model/`; the environment `convert/.venv` of milestone M1 for the set-up |
| Model | GPT-2 124M, Hugging Face repository `openai-community/gpt2` at revision `607a30d783dfa663caf39e06633721c8d4cfcd7e`, converted by `scripts/m1-setup.sh` into the integer weights file `out/gpt2-int.bin`: 128,057,104 bytes, SHA-256 `9143b1e2...500a` (in full in sections 1 and 2). Not tracked. Neither are its hints or any changed copy of them: the tamper cases make their inputs in memory |

How to read it:

- **Recorded at two commits of branch `m4-tamper-tests-2026-11-22`, each in a fresh clone of this
  repository.** Sections 1, 2, 3 and 5 were recorded at commit `fd0884a`
  (`fd0884a1186ba95a91856967bd671ae7bfb57aa7`), in that order, between 10:05 and 10:27 on 22 Nov 2026
  local time. That commit holds every program and script this file runs. Section 4 was recorded
  afterwards in a second fresh clone, at commit `fa60333`, which added sections 1, 2, 3 and 5 of this
  file and changed documents; section 4 shows that no program or script differs between the two.
  The split has a reason: `scripts/test-all.sh` runs `python3 -I model/m4_tamper.py`, which reads this
  file, so the suite could only be recorded once the exit test was in it. Section 6 is the output of
  that script on this file with section 4 in it.
- The two clones lie in one folder under names of different lengths, `clean` and `another-place`, as
  at milestone M3: the `PROGRAM` line and the prover gas must not depend on the folder.
- Each clone had no downloaded files, no Python environment and no build output; what a command needed,
  the commands above it made. From outside the clone came the tools of `README.md`, "Set up" (Rust, uv,
  the SP1 toolchain), and the packages already in the caches of cargo and uv, so the times of the first
  runs do not include downloading crates or Python packages. The GPT-2 files were downloaded by the
  command shown.
- Commands are shown as run from the repository root. `<repo>` stands for the repository root and `~` for
  the home directory; that substitution was made with `sed` when the output was saved, and the scripts
  also make it themselves.
- **A `CASE` line** is printed by `intgpt2-sp1 tamper` about one case: its number, `pass` or `FAIL`, its
  name, then five fields separated by ` | `. `change`: what was changed, in words, with the places of
  this request. `expected`: the requirement of the guest that must refuse it, or `accepted`. `native`:
  what the native run of the guest's steps found. `guest`: the exit code SP1's executor reported, the
  number of bytes of public values, and the panic the guest wrote to its standard error, with the
  source file, line and column that raised it. Last, the cycles the guest executed before it ended,
  SP1's prover gas for them, and the wall time of the execute call in seconds. A hint is named by its
  index in the order of `SPEC-0002`, section 8, and by its place: kind of product, block, head,
  position, and which entry of that position's results it is. The output head is reported as block 12,
  the number of blocks, which is how the forward pass numbers it.
- **A `NATIVE` line** is the same case run natively by `intgpt2 tamper`: no guest, no SP1.
- **`SWEEP` lines** are printed by `intgpt2 sweep`, natively: changed sets of hints tried, one value
  changed in each, and how many the native check rejected with the check of the changed value's own
  product, block, head and position.
- **Cycles** are RISC-V instructions executed, `ecall` included: SP1's
  `ExecutionReport::total_instruction_count()`. **PGU** is SP1's prover gas, `ExecutionReport::gas()`.
  Every guest run of the tamper cases was made with gas estimation on: SP1 6.10.0 reports the exit code
  of a guest only then (`research/evidence/sp1-findings.md`, section H11; section 5 has a run without).
- Where a command is preceded by `/usr/bin/time -l`, the lines that tool prints are cut down to the wall
  time (`real`, seconds) and the maximum resident set size in bytes, which is that of the largest single
  process the command started. For a command that is one run of `intgpt2-sp1`, the peak memory
  footprint is kept as well; it also counts compressed pages. GB means 10^9 bytes, except in the output
  of `du`, which counts in powers of 1024.
- Output is complete unless the text above a block says how it was trimmed.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in this file printed about its
  own run: the outcome of a case, cycle counts, PGU, the counts of the `SWEEP`, `NATIVE` and `TAMPER`
  lines, digests, sizes, wall times, memory. *Derived*: arithmetic on measured figures, done by
  `model/m4_tamper.py`: shares of the control's cycles, totals over cases or sweeps, rates, GB.
- Wall times and memory figures are single runs. Cycle counts and PGU do not depend on the machine's
  load: the cases of section 2 were run a second time inside the suite of section 4, in the other
  clone, and a block there compares their outcomes, cycles and PGU with those of section 2.

## 1. Set-up

A fresh clone, then the two set-up commands a newcomer needs before the exit test: `protoc` for building
SP1's crates, and the set-up of milestone M1, which makes the Python environment, downloads GPT-2 124M
and converts it into the integer weights file. The SP1 toolchain was already installed, as recorded in
`research/runs/M0-exit-test.md`, section 2. The lines of `/usr/bin/time` are cut down as described above.
The command after `git status` prints the number of characters in the path of the clone.

```
$ git clone -q <the working copy of this repository> clean
$ cd clean
$ git checkout -q m4-tamper-tests-2026-11-22
$ git rev-parse HEAD
fd0884a1186ba95a91856967bd671ae7bfb57aa7
$ git status --short | wc -l
       0
$ pwd | tr -d '\n' | wc -c
     128
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ /usr/bin/time -l scripts/m1-setup.sh

=== 1/3 Python environment convert/.venv (uv sync)
Using CPython 3.14.7 interpreter at: /opt/homebrew/opt/python@3.14/bin/python3.14
Creating virtual environment at: convert/.venv
   Building intgpt2 @ file://<repo>/convert
      Built intgpt2 @ file://<repo>/convert
Prepared 1 package in 469ms
Installed 39 packages in 546ms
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
       62.83 real         9.19 user         6.42 sys
          2505752576  maximum resident set size
```

- The clone is at commit `fd0884a` with nothing changed (`git status --short` prints no line).
- The set-up is the one of milestone M1 and wrote the same weights file: 128,057,104 bytes, with the
  commitment recorded in `tests/expected/gpt2-int.digests.txt` (measured). It took 62.83 s, which
  includes downloading the 548,105,171 bytes of `model.safetensors` and so depends on the connection
  (measured, one run).
- Nothing was installed for this milestone outside the clone.

## 2. The exit test

`scripts/m4-exit-test.sh`, complete except for the lines of `/usr/bin/time` and for the part that is
section 3. It is the first run in the clone, so it also compiles the native command and, for
`crates/sp1`, the SP1 SDK and the guest.

```
$ /usr/bin/time -l scripts/m4-exit-test.sh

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
    Finished `release` profile [optimized] target(s) in 3.31s
$ (cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')
warning: intgpt2-sp1@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: intgpt2-sp1@0.1.0: intgpt2-guest built at 2026-11-22 10:08:37
    Finished `release` profile [optimized] target(s) in 1m 01s
$ crates/sp1/target/release/intgpt2-sp1 program | tee out/m4/program.txt
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
IDENTICAL: the guest program is the one of the record of milestone M3 (research/runs/M3-exit-test.md)

## Tests first, natively, on the synthetic models: the order of the hints as SPEC-0002 writes it is the order of the forward pass; every hinted value changed in turn is rejected by the check of its own place; every tamper case ends for the expected reason
$ cargo test --release -p intgpt2-host --test tamper 2>&1 | grep -E '^test [a-z_0-9]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test the_order_has_the_number_of_hints_of_gpt2 ... ok
test the_sample_is_made_again_from_its_seed ... ok
test a_sweep_notices_a_value_that_is_not_changed ... ok
test the_cases_need_a_request_the_native_check_accepts ... ok
test the_order_written_out_from_the_specification_is_the_order_of_the_forward_pass ... ok
test every_hint_has_one_place_and_every_place_one_hint ... ok
test the_native_run_names_the_first_requirement_that_fails ... ok
test an_absorbed_change_leaves_every_later_value_as_it_was ... ok
test every_tamper_case_ends_natively_as_expected ... ok
test the_tamper_and_sweep_commands ... ok
test every_changed_hint_is_rejected_by_the_check_of_its_place ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.70s

## Tests first, in the guest, on the synthetic models: every tamper case stops the guest for the expected reason, with exit code 1 and no public values; a seeded sample of changed hints; what a stop for another reason looks like to the harness; exit code 3; no exit code without gas estimation
$ (cd crates/sp1 && cargo test --release --test tamper 2>&1 | grep -E '^test [a-z_0-9]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at')
test a_panic_is_read_from_the_standard_error_of_the_guest ... ok
test a_guest_without_its_hints_is_halted_by_sp1_with_exit_code_3 ... ok
test without_gas_estimation_sp1_reports_no_exit_code ... ok
test a_stop_for_another_reason_does_not_pass ... ok
test every_refusal_of_a_claim_says_why ... ok
test every_tamper_case_ends_as_expected_on_the_synthetic_models ... ok
test a_seeded_sample_of_changed_hints_stops_the_guest_at_the_check_of_its_place ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.88s

## The wider sweep, natively: on each synthetic model, every hinted value of one request (a prompt of 4 tokens and the greedy reply of 5) changed in four ways, one value at a time. The native check and the guest share crates/check; this is not a run of the guest
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-a.bin --tokens tests/fixtures/synth-a.tokens.txt --id s0 --prompt 4 --new 5 > out/m4/synth-a-s0.txt
$ target/release/intgpt2 sweep --weights tests/fixtures/synth-a.bin --request out/m4/synth-a-s0.txt --all 2>&1
commitment 3fdbf9af5f2526e313d1a0b8fa7e3f101ffa912c6bfcd99186b7f62d77f4cf6f
semantics intgpt2-v1
config n_layer=2 n_head=2 n_embd=16 n_ctx=24 vocab=64 d_mlp=64
request prompt 4 reply 5
hints values 3380 bytes 13520 sha256 b5e9d9b780a7d7736828c1510340d39d3660c1df53245c3395021cca89b7db9a
sweep: 3380 of 3380 hinted values, each changed in 4 ways, one value changed at a time; all; seed 20261122
SWEEP change=plus-one tried=3380 rejected_by_the_expected_check=3380
SWEEP change=minus-one tried=3380 rejected_by_the_expected_check=3380
SWEEP change=one-bit-flipped tried=3380 rejected_by_the_expected_check=3380
SWEEP change=another-word tried=3380 rejected_by_the_expected_check=3380
SWEEP tried per kind of product: product_1=3456 product_2=720 product_3=1152 product_4=1152 product_5=4608 product_6=1152 product_7=1280
SWEEP total tried=13520 rejected_by_the_expected_check=13520 otherwise=0
intgpt2 sweep: 13520 native checks, 1 thread, 4.91 s
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-b.bin --tokens tests/fixtures/synth-b.tokens.txt --id s0 --prompt 4 --new 5 > out/m4/synth-b-s0.txt
$ target/release/intgpt2 sweep --weights tests/fixtures/synth-b.bin --request out/m4/synth-b-s0.txt --all 2>&1
commitment 7818ee6fe4880542cd687642f51f1bf5fa4928d1703b15a0e6c844b22de0676f
semantics intgpt2-v1
config n_layer=3 n_head=3 n_embd=24 n_ctx=20 vocab=48 d_mlp=40
request prompt 4 reply 5
hints values 5613 bytes 22452 sha256 45ad102f41b604cf22e4e693ed10f1370be475325caf9985a9fc23df16df3b6d
sweep: 5613 of 5613 hinted values, each changed in 4 ways, one value changed at a time; all; seed 20261122
SWEEP change=plus-one tried=5613 rejected_by_the_expected_check=5613
SWEEP change=minus-one tried=5613 rejected_by_the_expected_check=5613
SWEEP change=one-bit-flipped tried=5613 rejected_by_the_expected_check=5613
SWEEP change=another-word tried=5613 rejected_by_the_expected_check=5613
SWEEP tried per kind of product: product_1=7776 product_2=1620 product_3=2592 product_4=2592 product_5=4320 product_6=2592 product_7=960
SWEEP total tried=22452 rejected_by_the_expected_check=22452 otherwise=0
intgpt2 sweep: 22452 native checks, 1 thread, 9.61 s
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m4/synth-c-s0.txt
$ target/release/intgpt2 sweep --weights tests/fixtures/synth-c.bin --request out/m4/synth-c-s0.txt --all 2>&1
commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
semantics intgpt2-v1
config n_layer=2 n_head=2 n_embd=12 n_ctx=16 vocab=40 d_mlp=20
request prompt 4 reply 5
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
sweep: 2036 of 2036 hinted values, each changed in 4 ways, one value changed at a time; all; seed 20261122
SWEEP change=plus-one tried=2036 rejected_by_the_expected_check=2036
SWEEP change=minus-one tried=2036 rejected_by_the_expected_check=2036
SWEEP change=one-bit-flipped tried=2036 rejected_by_the_expected_check=2036
SWEEP change=another-word tried=2036 rejected_by_the_expected_check=2036
SWEEP tried per kind of product: product_1=2592 product_2=720 product_3=864 product_4=864 product_5=1440 product_6=864 product_7=800
SWEEP total tried=8144 rejected_by_the_expected_check=8144 otherwise=0
intgpt2 sweep: 8144 native checks, 1 thread, 0.46 s

## The request on GPT-2 124M: 16 prompt tokens of the tracked prompt set, and the integer model's own greedy reply of 16 (the request of the M2 and M3 exit tests)
$ target/release/intgpt2 commit --weights out/gpt2-int.bin
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16 > out/m4/gpt2-16x16.txt
$ grep -v '^#' out/m4/gpt2-16x16.txt
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
prompt 464 26450 1364 262 7022 379 17577 11 290 40124 6204 379 262 6787 351 257
reply 1588 11 2330 6056 13 198 198 1 40 1101 7926 11 314 1101 7926 553
$ cmp out/m4/gpt2-16x16.txt tests/requests/gpt2-16x16.txt && echo 'IDENTICAL: the request made from this weights file is the tracked request'
IDENTICAL: the request made from this weights file is the tracked request

## The cases on GPT-2 124M, natively: the steps of the guest run as native code on the changed inputs, with the first requirement that fails. Seconds, before any guest run
$ target/release/intgpt2 tamper --weights out/gpt2-int.bin --request out/m4/gpt2-16x16.txt 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
NATIVE 01 pass weight-first-byte | change: the first byte of the weights file (offset 0 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim
NATIVE 02 pass weight-middle-byte | change: the byte in the middle of the weights file (offset 64028552 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim
NATIVE 03 pass weight-last-byte | change: the last byte of the weights file (offset 128057103 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim
NATIVE 04 pass hints-one-byte-short | change: the last byte of the hints left out: 15317055 bytes | expected: hints: not a whole number of 32-bit values | native: hints: not a whole number of 32-bit values
NATIVE 05 pass hints-one-value-short | change: the last hinted value left out: 3829263 values | expected: length of the hints: 3829263 values where the request implies 3829264 | native: length of the hints: 3829263 values where the request implies 3829264
NATIVE 06 pass hints-one-value-long | change: one value more, a zero, after the last: 3829265 values | expected: length of the hints: 3829265 values where the request implies 3829264 | native: length of the hints: 3829265 values where the request implies 3829264
NATIVE 07 pass hint-first-value | change: the first hinted value (hint 0: product 1 (query, key and value), block 0, head 0, position 0, entry 0) plus 1 | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0
NATIVE 08 pass hint-absorbed | change: hint 17281 (product 1 (query, key and value), block 0, head 0, position 7, entry 1153) plus 1, a change that the requantisation rounds away: the operands of every product, the residual stream and every logit stay as they were, so nothing but the check can notice it | expected: check: product 1 (query, key and value), block 0, head 0, position 7 | native: check: product 1 (query, key and value), block 0, head 0, position 7
NATIVE 09 pass hints-neighbours-exchanged | change: hints 1152 and 1153 exchanged, two neighbours among the results of one position (product 1 (query, key and value), block 0, head 0, position 0, entry 1152) | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0
NATIVE 10 pass hints-far-apart-exchanged | change: hints 2 and 3829261 exchanged (product 1 (query, key and value), block 0, head 0, position 0, entry 2; and product 6 (second MLP matrix), block 11, head 0, position 31, entry 765): the first of the two is the first check to fail | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0
NATIVE 11 pass prompt-first-token-old-hints | change: prompt token 0 changed from 464 to 465; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0
NATIVE 12 pass hint-product-1 | change: hint 119944 (product 1 (query, key and value), block 1, head 0, position 1, entry 1000) plus 1 | expected: check: product 1 (query, key and value), block 1, head 0, position 1 | native: check: product 1 (query, key and value), block 1, head 0, position 1
NATIVE 13 pass hint-product-2 | change: hint 392047 (product 2 (scores), block 3, head 7, position 3, entry 1) minus 1 | expected: check: product 2 (scores), block 3, head 7, position 3 | native: check: product 2 (scores), block 3, head 7, position 3
NATIVE 14 pass hint-product-3 | change: hint 620456 (product 3 (mix), block 5, head 2, position 6, entry 32) plus 1 | expected: check: product 3 (mix), block 5, head 2, position 6 | native: check: product 3 (mix), block 5, head 2, position 6
NATIVE 15 pass hint-product-4 | change: hint 870844 (product 4 (projection), block 7, head 0, position 8, entry 700) minus 1 | expected: check: product 4 (projection), block 7, head 0, position 8 | native: check: product 4 (projection), block 7, head 0, position 8
NATIVE 16 pass hint-product-5 | change: hint 1145663 (product 5 (first MLP matrix), block 9, head 0, position 11, entry 3071) plus 1 | expected: check: product 5 (first MLP matrix), block 9, head 0, position 11 | native: check: product 5 (first MLP matrix), block 9, head 0, position 11
NATIVE 17 pass hint-product-6 | change: hint 1398149 (product 6 (second MLP matrix), block 11, head 0, position 13, entry 5) minus 1 | expected: check: product 6 (second MLP matrix), block 11, head 0, position 13 | native: check: product 6 (second MLP matrix), block 11, head 0, position 13
NATIVE 18 pass prompt-last-token-old-hints | change: prompt token 15 (the last) changed from 257 to 258; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 15 | native: check: product 1 (query, key and value), block 0, head 0, position 15
NATIVE 19 pass reply-first-token-old-hints | change: reply token 0 (the first; it is the input of position 16) changed from 1588 to 1589; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 16 | native: check: product 1 (query, key and value), block 0, head 0, position 16
NATIVE 20 pass reply-middle-token-old-hints | change: reply token 8 (the middle; it is the input of position 24) changed from 40 to 41; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 24 | native: check: product 1 (query, key and value), block 0, head 0, position 24
NATIVE 21 pass hint-product-7 | change: hint 3355568 (product 7 (output head), block 12, head 0, position 23, entry 25128) with its top bit flipped | expected: check: product 7 (output head), block 12, head 0, position 23 | native: check: product 7 (output head), block 12, head 0, position 23
NATIVE 22 pass reply-last-token-old-hints | change: reply token 15 (the last; it is the input of position 31) changed from 553 to 554; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 31 | native: check: product 1 (query, key and value), block 0, head 0, position 31
NATIVE 23 pass hint-last-value | change: the last hinted value (hint 3829263: product 6 (second MLP matrix), block 11, head 0, position 31, entry 767) minus 1 | expected: check: product 6 (second MLP matrix), block 11, head 0, position 31 | native: check: product 6 (second MLP matrix), block 11, head 0, position 31
NATIVE 24 pass prompt-token-hints-made-again | change: prompt token 15 changed from 257 to 258; the hints made again by the witness for the changed prompt and the old reply. The greedy reply to the changed prompt has token 13 where the old reply has 1588, at reply token 0 | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it
NATIVE 25 pass reply-first-token-hints-made-again | change: reply token 0 (the first) changed from 1588 to 1589; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it
NATIVE 26 pass reply-middle-token-hints-made-again | change: reply token 8 (the middle) changed from 40 to 41; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 8 is not the top token of the logits before it | native: top-token rule: reply token 8 is not the top token of the logits before it
NATIVE 27 pass reply-last-token-hints-made-again | change: reply token 15 (the last) changed from 553 to 554; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 15 is not the top token of the logits before it | native: top-token rule: reply token 15 is not the top token of the logits before it
NATIVE 28 pass another-model-with-its-own-commitment | change: the byte at offset 128057103 of the weights file has its lowest bit flipped, the commitment of the claim is the SHA-256 of the changed file, and the hints are made again: a request about another model, whose greedy reply to this prompt is the same reply. Not a rejection: this shows what the guest cannot refuse | expected: accepted | native: accepted
NATIVE 29 pass control | change: nothing changed: the honest request under the same harness | expected: accepted | native: accepted
NATIVE cases=29 passed=29 failed=0
intgpt2 tamper: 29 cases natively, 13.14 s (making the cases included)

## A seeded sample of changed hints on GPT-2 124M, natively: two hinted values of each of the seven kinds of product, each changed in four ways
$ target/release/intgpt2 sweep --weights out/gpt2-int.bin --request out/m4/gpt2-16x16.txt --per-kind 2 2>&1
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
sweep: 14 of 3829264 hinted values, each changed in 4 ways, one value changed at a time; a sample of 2 of each kind of product; seed 20261122
SWEEP change=plus-one tried=14 rejected_by_the_expected_check=14
SWEEP change=minus-one tried=14 rejected_by_the_expected_check=14
SWEEP change=one-bit-flipped tried=14 rejected_by_the_expected_check=14
SWEEP change=another-word tried=14 rejected_by_the_expected_check=14
SWEEP tried per kind of product: product_1=8 product_2=8 product_3=8 product_4=8 product_5=8 product_6=8 product_7=8
SWEEP total tried=56 rejected_by_the_expected_check=56 otherwise=0
intgpt2 sweep: 56 native checks, 1 thread, 24.05 s

## The exit test: every case on GPT-2 124M in the guest, in mode checked, cheapest first
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int.bin --request out/m4/gpt2-16x16.txt 2>&1 | tee out/m4/tamper.txt
request prompt 16 reply 16 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
tamper cases: 29 of 29, each run natively and in the guest in mode checked, with gas estimation on
CASE 01 pass weight-first-byte | change: the first byte of the weights file (offset 0 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:322:5: the SHA-256 of the weights file is not the model commitment | cycles=436201320 gas=1624441145 wall_s=9.2
CASE 02 pass weight-middle-byte | change: the byte in the middle of the weights file (offset 64028552 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:322:5: the SHA-256 of the weights file is not the model commitment | cycles=436201320 gas=1624441145 wall_s=9.1
CASE 03 pass weight-last-byte | change: the last byte of the weights file (offset 128057103 of 128057104) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:322:5: the SHA-256 of the weights file is not the model commitment | cycles=436201320 gas=1624441145 wall_s=9.2
CASE 04 pass hints-one-byte-short | change: the last byte of the hints left out: 15317055 bytes | expected: hints: not a whole number of 32-bit values | native: hints: not a whole number of 32-bit values | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:291:5: the hints are not a whole number of aligned 32-bit values | cycles=504729983 gas=1845806987 wall_s=10.7
CASE 05 pass hints-one-value-short | change: the last hinted value left out: 3829263 values | expected: length of the hints: 3829263 values where the request implies 3829264 | native: length of the hints: 3829263 values where the request implies 3829264 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:363:14: the hints do not have the length the request implies: Length { expected: Some(3829264), found: 3829263 } | cycles=504733094 gas=1845809930 wall_s=10.7
CASE 06 pass hints-one-value-long | change: one value more, a zero, after the last: 3829265 values | expected: length of the hints: 3829265 values where the request implies 3829264 | native: length of the hints: 3829265 values where the request implies 3829264 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:363:14: the hints do not have the length the request implies: Length { expected: Some(3829264), found: 3829265 } | cycles=504732817 gas=1845809665 wall_s=10.7
CASE 07 pass hint-first-value | change: the first hinted value (hint 0: product 1 (query, key and value), block 0, head 0, position 0, entry 0) plus 1 | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=540360558 gas=1880891112 wall_s=10.7
CASE 08 pass hint-absorbed | change: hint 17281 (product 1 (query, key and value), block 0, head 0, position 7, entry 1153) plus 1, a change that the requantisation rounds away: the operands of every product, the residual stream and every logit stay as they were, so nothing but the check can notice it | expected: check: product 1 (query, key and value), block 0, head 0, position 7 | native: check: product 1 (query, key and value), block 0, head 0, position 7 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 7 } | cycles=540748058 gas=1881241273 wall_s=10.7
CASE 09 pass hints-neighbours-exchanged | change: hints 1152 and 1153 exchanged, two neighbours among the results of one position (product 1 (query, key and value), block 0, head 0, position 0, entry 1152) | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=540360558 gas=1880891112 wall_s=10.7
CASE 10 pass hints-far-apart-exchanged | change: hints 2 and 3829261 exchanged (product 1 (query, key and value), block 0, head 0, position 0, entry 2; and product 6 (second MLP matrix), block 11, head 0, position 31, entry 765): the first of the two is the first check to fail | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=540360558 gas=1880891112 wall_s=10.7
CASE 11 pass prompt-first-token-old-hints | change: prompt token 0 changed from 464 to 465; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=540360556 gas=1880891111 wall_s=10.7
CASE 12 pass hint-product-1 | change: hint 119944 (product 1 (query, key and value), block 1, head 0, position 1, entry 1000) plus 1 | expected: check: product 1 (query, key and value), block 1, head 0, position 1 | native: check: product 1 (query, key and value), block 1, head 0, position 1 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 1, head: 0, position: 1 } | cycles=689192779 gas=2025549257 wall_s=12.9
CASE 13 pass hint-product-2 | change: hint 392047 (product 2 (scores), block 3, head 7, position 3, entry 1) minus 1 | expected: check: product 2 (scores), block 3, head 7, position 3 | native: check: product 2 (scores), block 3, head 7, position 3 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Scores, block: 3, head: 7, position: 3 } | cycles=989885256 gas=2316757190 wall_s=18.1
CASE 14 pass hint-product-3 | change: hint 620456 (product 3 (mix), block 5, head 2, position 6, entry 32) plus 1 | expected: check: product 3 (mix), block 5, head 2, position 6 | native: check: product 3 (mix), block 5, head 2, position 6 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Mix, block: 5, head: 2, position: 6 } | cycles=1286646322 gas=2604862775 wall_s=21.5
CASE 15 pass hint-product-4 | change: hint 870844 (product 4 (projection), block 7, head 0, position 8, entry 700) minus 1 | expected: check: product 4 (projection), block 7, head 0, position 8 | native: check: product 4 (projection), block 7, head 0, position 8 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Proj, block: 7, head: 0, position: 8 } | cycles=1597767575 gas=2906437292 wall_s=21.9
CASE 16 pass hint-product-5 | change: hint 1145663 (product 5 (first MLP matrix), block 9, head 0, position 11, entry 3071) plus 1 | expected: check: product 5 (first MLP matrix), block 9, head 0, position 11 | native: check: product 5 (first MLP matrix), block 9, head 0, position 11 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Fc, block: 9, head: 0, position: 11 } | cycles=1943375140 gas=3241314976 wall_s=27.8
CASE 17 pass hint-product-6 | change: hint 1398149 (product 6 (second MLP matrix), block 11, head 0, position 13, entry 5) minus 1 | expected: check: product 6 (second MLP matrix), block 11, head 0, position 13 | native: check: product 6 (second MLP matrix), block 11, head 0, position 13 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: MlpProj, block: 11, head: 0, position: 13 } | cycles=2289851393 gas=3577162344 wall_s=28.2
CASE 18 pass prompt-last-token-old-hints | change: prompt token 15 (the last) changed from 257 to 258; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 15 | native: check: product 1 (query, key and value), block 0, head 0, position 15 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 15 } | cycles=2291300612 gas=3578696704 wall_s=28.2
CASE 19 pass reply-first-token-old-hints | change: reply token 0 (the first; it is the input of position 16) changed from 1588 to 1589; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 16 | native: check: product 1 (query, key and value), block 0, head 0, position 16 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 16 } | cycles=2291355947 gas=3578746712 wall_s=28.2
CASE 20 pass reply-middle-token-old-hints | change: reply token 8 (the middle; it is the input of position 24) changed from 40 to 41; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 24 | native: check: product 1 (query, key and value), block 0, head 0, position 24 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 24 } | cycles=2291798813 gas=3579146899 wall_s=28.4
CASE 21 pass hint-product-7 | change: hint 3355568 (product 7 (output head), block 12, head 0, position 23, entry 25128) with its top bit flipped | expected: check: product 7 (output head), block 12, head 0, position 23 | native: check: product 7 (output head), block 12, head 0, position 23 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Head, block: 12, head: 0, position: 23 } | cycles=3195431438 gas=4466104890 wall_s=35.9
CASE 22 pass reply-last-token-old-hints | change: reply token 15 (the last; it is the input of position 31) changed from 553 to 554; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 31 | native: check: product 1 (query, key and value), block 0, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 31 } | cycles=3212442187 gas=4483473415 wall_s=36.1
CASE 23 pass hint-last-value | change: the last hinted value (hint 3829263: product 6 (second MLP matrix), block 11, head 0, position 31, entry 767) minus 1 | expected: check: product 6 (second MLP matrix), block 11, head 0, position 31 | native: check: product 6 (second MLP matrix), block 11, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: MlpProj, block: 11, head: 0, position: 31 } | cycles=3221463316 gas=4496367116 wall_s=35.8
CASE 24 pass prompt-token-hints-made-again | change: prompt token 15 changed from 257 to 258; the hints made again by the witness for the changed prompt and the old reply. The greedy reply to the changed prompt has token 13 where the old reply has 1588, at reply token 0 | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:266:9: a reply token is not the top token of the logits before it | cycles=3222181234 gas=4496913249 wall_s=36.3
CASE 25 pass reply-first-token-hints-made-again | change: reply token 0 (the first) changed from 1588 to 1589; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:266:9: a reply token is not the top token of the logits before it | cycles=3222181206 gas=4496912836 wall_s=36.2
CASE 26 pass reply-middle-token-hints-made-again | change: reply token 8 (the middle) changed from 40 to 41; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 8 is not the top token of the logits before it | native: top-token rule: reply token 8 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:266:9: a reply token is not the top token of the logits before it | cycles=3227810016 gas=4501141075 wall_s=36.4
CASE 27 pass reply-last-token-hints-made-again | change: reply token 15 (the last) changed from 553 to 554; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 15 is not the top token of the logits before it | native: top-token rule: reply token 15 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:266:9: a reply token is not the top token of the logits before it | cycles=3232735145 gas=4504839353 wall_s=36.5
CASE 28 pass another-model-with-its-own-commitment | change: the byte at offset 128057103 of the weights file has its lowest bit flipped, the commitment of the claim is the SHA-256 of the changed file, and the hints are made again: a request about another model, whose greedy reply to this prompt is the same reply. Not a rejection: this shows what the guest cannot refuse | expected: accepted | native: accepted | guest: exit code 0, 218 bytes of public values, no panic | cycles=3260186740 gas=4557022592 wall_s=37.4
CASE 29 pass control | change: nothing changed: the honest request under the same harness | expected: accepted | native: accepted | guest: exit code 0, 218 bytes of public values, no panic | cycles=3260186740 gas=4557022592 wall_s=37.7
TAMPER cases=29 passed=29 failed=0 guest_wall_s=656.5
      670.36 real      1134.17 user        38.73 sys
          6785990656  maximum resident set size
          5573612992  peak memory footprint
```

- **The guest program.** The clone built the guest from source and `intgpt2-sp1 program` prints
  204,360 bytes and SHA-256 `8b2b9942...bf06`. The script found that line in the record of milestone
  M3: this milestone changed no byte of the program (measured).
- **Tests first.** The 11 native tests and the 7 tests in the guest pass; each name says what the test
  holds. Two of them hold the tests themselves to account: `a_sweep_notices_a_value_that_is_not_changed`
  feeds the sweep a set of hints that the check accepts and requires the sweep to say so, and
  `a_stop_for_another_reason_does_not_pass` holds one stopped run against reasons it did not stop for
  (another position, another product, another block, the commitment, the count of the hints, the
  top-token rule) and requires the harness to refuse each.
- **The wider sweep, natively.** One request on each synthetic model, a prompt of 4 tokens and its
  greedy reply of 5: 3,380, 5,613 and 2,036 hinted values, every one changed in four ways, one value at
  a time. That is 13,520, 22,452 and 8,144 changed sets of hints, and the native check rejected every
  one with the check of the changed value's own product, block, head and position; none was accepted
  and none was rejected for another reason (measured). The line `tried per kind of product` shows that
  every kind was reached. The native check is `crates/check`, the crate the guest runs, compiled for
  the host. This is not a run of the guest.
- **The request** made from the weights file of this clone is the tracked request (`IDENTICAL`).
- **The cases, natively.** 29 of 29 end as expected, in 13.14 s with the making of the cases
  (measured, one run). Making them includes the searches: the hinted value whose change is rounded
  away, the changed prompt token to which the model gives another reply, and the changed weight that
  leaves the reply as it was.
- **A sample on GPT-2 124M, natively.** Two hinted values of each of the seven kinds of product, chosen
  by a generator from the seed 20261122: 14 values, 56 changed sets of hints, each rejected by the
  expected check, in 24.05 s (measured, one run).
- **The cases in the guest: 29 of 29 pass** (the line `TAMPER`). Reading them in the order they ran:
  - Cases 1 to 3, a changed weight. Whichever byte is changed, the guest stops at the same place, after
    436,201,320 cycles: it has hashed the weights file and found another digest than the commitment. It
    has not loaded the file, read a hint or made a check.
  - Cases 4 to 6, the hints as a whole. The guest stops after it has hashed the hints, 504,729,983 to
    504,733,094 cycles in, with the message for a count of bytes that is not a whole number of values
    (case 4) or for another number of values than the request implies, which the message gives: 3,829,264
    expected, 3,829,263 or 3,829,265 found.
  - Cases 7 to 11 stop at the first product of the forward pass, product 1 of block 0, and the guest
    names the position: position 0 for the first hinted value, for the two exchanges, whose earlier
    value lies there, and for the changed first prompt token; position 7 for case 8.
  - Case 8, `hint-absorbed`, is the change that only the check can notice: hint 17,281, one of the
    results of product 1 for position 7, plus 1. The requantisation that follows rounds it away, and
    the operands of every product, the residual stream and every logit are what they were with the
    honest hints. The check of that product at that position rejects it.
  - Cases 12 to 17, one value of each of products 1 to 6, at places in blocks 1, 3, 5, 7, 9 and 11:
    the guest names the kind of product, the block, the head and the position of each, and they are
    the ones of the changed value. The cycles rise from case to case because the guest gets further
    before it reaches the changed value.
  - Cases 18 to 20, a changed last prompt token and a changed first and middle reply token with the
    hints as they were: the check of product 1 of block 0 fails at the position the token is the input
    of, positions 15, 16 and 24.
  - Case 21, product 7: a logit before requantisation with its top bit flipped, a value far outside
    anything the model produces. The check of the output head rejects it at its position. The head is
    reported as block 12.
  - Case 22, the last reply token with the hints as they were. The token is the input of position 31,
    which predicts nothing. The guest processes that position all the same, and its first check fails.
  - Case 23, the last hinted value: the last check of the run fails.
  - Cases 24 to 27, hints made again by the witness for the changed claim. Every check passes, because
    the hints are the true products of the changed request, and the guest stops at the rule that each
    reply token is the top token of the logits before it. In case 24 the model's greedy reply to the
    changed prompt starts with token 13 where the old reply has 1588. In case 27 the changed token is
    the last reply token: no position reads it to predict a reply token, and the rule refuses it
    because the logits before it still point to the old token. The guest's message does not say which
    reply token failed; the native run does, and the case requires it: 0, 0, 8 and 15.
  - Case 28 is not a rejection. The last byte of the weights file has one bit flipped, the claim names
    the SHA-256 of the changed file as its commitment, and the hints are made again. Every requirement
    of the guest is met, and it accepts, as it must: 218 bytes of public values, which hold the claim
    with the other commitment. The guest cannot know which model was meant. Whoever checks a proof
    must compare the commitment with the published one.
  - Case 29, the control: nothing changed. Exit code 0, 218 bytes of public values, 3,260,186,740
    cycles and 4,557,022,592 PGU.
- **Every refused case** ended with exit code 1, 0 bytes of public values, and a panic raised in
  `src/main.rs` of the guest or, for a failed check, in `check/src/checked.rs`, with the message the
  case expects (measured: the 27 lines).
- **Time and memory.** `intgpt2-sp1 tamper` took 670.36 s, of which the 29 execute calls are 656.5 s
  (the sum the command prints); its maximum resident set size was 6,785,990,656 bytes and its peak
  memory footprint 5,573,612,992 bytes (measured, one run). The whole script took 814.34 s as the first
  run in the clone, which includes compiling the SP1 SDK for `crates/sp1` and the guest (1m 01s for
  that build, as cargo printed).

## 3. The clauses, the control and the derived figures of the exit test

The rest of the same output: the script counts the cases per clause, compares the control with the
record of milestone M3, and calls `model/m4_tamper.py` on the lines of section 2.

```
## The clauses of the exit test, counted from the lines above
CLAUSE holds: a changed weight makes the guest fail: 3 of 3 cases refused for the expected reason
CLAUSE holds: a changed prompt token makes the guest fail: 3 of 3 cases refused for the expected reason
CLAUSE holds: a changed reply token makes the guest fail: 6 of 6 cases refused for the expected reason
CLAUSE holds: a changed hint makes the guest fail: 15 of 15 cases refused for the expected reason
ACCEPTED, as it must be: control
ACCEPTED, as it must be: another-model-with-its-own-commitment

## The control against the record of milestone M3: the same program on the same request must execute the same cycles
$ python3 -I model/m4_tamper.py --control <log of this run>
control of this run:        cycles=3260186740 gas=4557022592 (measured)
record of milestone M3:     cycles=3260186740 gas=4557022592 (measured, research/runs/M3-exit-test.md, section 2)
IDENTICAL: the control executed the cycles and reported the prover gas of the run of milestone M3 on the same request

## Figures derived from the lines above
$ python3 -I model/m4_tamper.py <log of this run>
== figures of the tamper tests in <log of this run>
   A case that passes shows that this change was refused. It shows nothing about changes that were
   not tried, and no security claim follows from any count here.
   guest program: 204,360 bytes, SHA-256 8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06 (measured; one PROGRAM line in the file)
== the cases in the guest (measured: the lines CASE and TAMPER of intgpt2-sp1 tamper)
   cases: 29; ended as expected: 29; did not: 0
   expected to be refused: 27; expected to be accepted: 2 (another-model-with-its-own-commitment, control)
   the refused cases, by the requirement of the guest that the case expects to refuse (counted here):
       3  the SHA-256 of the weights file is the commitment of the claim
       1  the hints are a whole number of 32-bit values
       2  the hints have the number of values the request implies
      17  every hinted product passes its check
          10  of them a check of product 1
           1  of them a check of product 2
           1  of them a check of product 3
           1  of them a check of product 4
           1  of them a check of product 5
           2  of them a check of product 6
           1  of them a check of product 7
       4  every reply token is the top token of the logits before it
   every refused case that passed: exit code 1, 0 bytes of public values, and a panic with the expected message (read from the lines)
   by what was changed (the first word of the case name): weight 3, hint 15, prompt 3, reply 6, another 1, control 1
== how far the guest ran before it ended (cycles and PGU measured; shares of the control derived)
   case                                             cycles  % of control            PGU  wall s
   weight-first-byte                           436,201,320        13.38%  1,624,441,145     9.2
   weight-middle-byte                          436,201,320        13.38%  1,624,441,145     9.1
   weight-last-byte                            436,201,320        13.38%  1,624,441,145     9.2
   hints-one-byte-short                        504,729,983        15.48%  1,845,806,987    10.7
   hints-one-value-short                       504,733,094        15.48%  1,845,809,930    10.7
   hints-one-value-long                        504,732,817        15.48%  1,845,809,665    10.7
   hint-first-value                            540,360,558        16.57%  1,880,891,112    10.7
   hint-absorbed                               540,748,058        16.59%  1,881,241,273    10.7
   hints-neighbours-exchanged                  540,360,558        16.57%  1,880,891,112    10.7
   hints-far-apart-exchanged                   540,360,558        16.57%  1,880,891,112    10.7
   prompt-first-token-old-hints                540,360,556        16.57%  1,880,891,111    10.7
   hint-product-1                              689,192,779        21.14%  2,025,549,257    12.9
   hint-product-2                              989,885,256        30.36%  2,316,757,190    18.1
   hint-product-3                            1,286,646,322        39.47%  2,604,862,775    21.5
   hint-product-4                            1,597,767,575        49.01%  2,906,437,292    21.9
   hint-product-5                            1,943,375,140        59.61%  3,241,314,976    27.8
   hint-product-6                            2,289,851,393        70.24%  3,577,162,344    28.2
   prompt-last-token-old-hints               2,291,300,612        70.28%  3,578,696,704    28.2
   reply-first-token-old-hints               2,291,355,947        70.28%  3,578,746,712    28.2
   reply-middle-token-old-hints              2,291,798,813        70.30%  3,579,146,899    28.4
   hint-product-7                            3,195,431,438        98.01%  4,466,104,890    35.9
   reply-last-token-old-hints                3,212,442,187        98.54%  4,483,473,415    36.1
   hint-last-value                           3,221,463,316        98.81%  4,496,367,116    35.8
   prompt-token-hints-made-again             3,222,181,234        98.83%  4,496,913,249    36.3
   reply-first-token-hints-made-again        3,222,181,206        98.83%  4,496,912,836    36.2
   reply-middle-token-hints-made-again       3,227,810,016        99.01%  4,501,141,075    36.4
   reply-last-token-hints-made-again         3,232,735,145        99.16%  4,504,839,353    36.5
   another-model-with-its-own-commitment     3,260,186,740       100.00%  4,557,022,592    37.4
   control                                   3,260,186,740       100.00%  4,557,022,592    37.7
   a changed weight stops the guest after 436,201,320 cycles, 13.38 % of the control: after the hash of the weights file, before the file is loaded, a hint is read or a check is made
   the top-token rule stops the guest after 3,222,181,206 to 3,232,735,145 cycles, 98.83 % to 99.16 % of the control: after every check has passed
   all 29 guest runs together: 50,250,782,001 cycles, 15.41 times the control (derived); 656.5 s of executor time (the sum the command printed), 7.65e+07 cycles per second (derived)
== the control against the record of milestone M3 (both measured)
   control: 3,260,186,740 cycles, 4,557,022,592 PGU; milestone M3, the same request in mode checked: 3,260,186,740 cycles, 4,557,022,592 PGU: the same
== the same cases run natively (measured: the lines NATIVE of intgpt2 tamper)
   cases: 29; ended as expected: 29; did not: 0
== the native sweeps (measured: the lines SWEEP of intgpt2 sweep; the sums derived)
   model with 2 blocks, 2 heads, width 16, vocabulary 64: 3,380 of 3,380 hinted values, 4 ways each, seed 20261122: 13,520 changed sets of hints tried, 13,520 rejected by the expected check, 0 otherwise
   model with 3 blocks, 3 heads, width 24, vocabulary 48: 5,613 of 5,613 hinted values, 4 ways each, seed 20261122: 22,452 changed sets of hints tried, 22,452 rejected by the expected check, 0 otherwise
   model with 2 blocks, 2 heads, width 12, vocabulary 40: 2,036 of 2,036 hinted values, 4 ways each, seed 20261122: 8,144 changed sets of hints tried, 8,144 rejected by the expected check, 0 otherwise
   model with 12 blocks, 12 heads, width 768, vocabulary 50257: 14 of 3,829,264 hinted values, 4 ways each, seed 20261122: 56 changed sets of hints tried, 56 rejected by the expected check, 0 otherwise
   sweeps over every hinted value of a request: 3; hinted values 11,029; tried 44,116; rejected by the expected check 44,116; otherwise 0
   sweeps over a seeded sample: 1; hinted values 14; tried 56; rejected by the expected check 56; otherwise 0
== wall time and largest resident set of every command shown under /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
    670.36 s  6,785,990,656 bytes =  6.79 GB  crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int...
   peak memory footprint 5,573,612,992 bytes =  5.57 GB  crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int...

wall time of this script: 814 s

M4 EXIT TEST PASSED
      814.34 real      1747.07 user        73.01 sys
          6785990656  maximum resident set size
```

- **The four clauses hold**: 3, 3, 6 and 15 cases, each refused for the expected reason, 27 in all,
  and the two cases that must be accepted were accepted (measured: counted by the script from the
  lines of section 2).
- **The control is the run of milestone M3.** 3,260,186,740 cycles and 4,557,022,592 PGU, the figures
  that `research/runs/M3-exit-test.md` records for this request in mode checked (measured in both
  records; the script compares them and prints `IDENTICAL`).
- **How far the guest ran before it stopped** (the table in the block; cycles measured, shares
  derived). A changed weight stops it after 13.38 % of the cycles of the control; a wrong count of
  hints after 15.48 %; a changed value in the first product after 16.57 %; the top-token rule after
  98.83 % to 99.16 %, when every check has passed. The cases are ordered by this, which is why the
  cheap ones come first.
- All 29 guest runs together executed 50,250,782,001 cycles, 15.41 times the control (derived).

## 4. The whole test suite: run times, memory, disk

Recorded in a second fresh clone, at commit `fa60333` (`fa60333ec0cf0847a3e0f45a89620c1e5b52fa9c`), between
10:29 and 10:57 on 22 Nov 2026 local time. The clone lies beside the first under the name
`another-place`, so the path of its folder has 136 characters where that of the first has 128; the
command after `git status` prints the number. That commit differs from `fd0884a`, where sections 1, 2, 3
and 5 were recorded, in documents only: the first block counts the changed files that are neither
Markdown nor HTML files and prints 0. The runs are trimmed to the step headings, cargo's `Finished`
lines, the lines that report passed tests, the scripts' own last lines, a few lines of the exit tests
(the guest runs of the M2 and M3 exit tests, the clauses of the M4 exit test, and the hash-and-sum run of
the M0 exit test, which is the largest process of the suite), and the time and memory lines. Cargo's
compile lines, the tests' names and the rest of the output of the five exit tests are left out; the exit
tests are recorded in `research/runs/M0-exit-test.md`, `research/runs/M1-exit-test.md`,
`research/runs/M2-exit-test.md`, `research/runs/M3-exit-test.md` and section 2 of this file.

The quick tests first, as the first run in the clone, after `scripts/m1-setup.sh --env-only`, which makes
the Python environment with NumPy alone. This run compiles everything, the SP1 SDK twice: for `spike/m0`
and for `crates/sp1`.

```
$ cd ..
$ git clone -q <the working copy of this repository> another-place
$ cd another-place
$ git checkout -q m4-tamper-tests-2026-11-22
$ git rev-parse HEAD
fa60333ec0cf0847a3e0f45a89620c1e5b52fa9c
$ git diff --name-only fd0884a HEAD | grep -c -v -E '\.(md|html)$'
0
$ git status --short | wc -l
       0
$ pwd | tr -d '\n' | wc -c
     136
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ scripts/m1-setup.sh --env-only
=== 1/1 Python environment convert/.venv, NumPy only (uv sync)
python 3.14.7 numpy 2.5.5
 24M	convert/.venv
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/13 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py)
ok
=== 2/13 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.18s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/13 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.36s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
=== 4/13 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 1m 02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s
=== 5/13 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 4.031s
OK
=== 6/13 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.91s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.51s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.47s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.78s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
    Finished `release` profile [optimized] target(s) in 4.05s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.40s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.78s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/13 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
    Finished `release` profile [optimized] target(s) in 1.32s
=== 8/13 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine; its inner loops can be read (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 1m 01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.07s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.04s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/13 full-size M0 exit test: skipped (--quick)
=== 10/13 M1 exit test on GPT-2 124M: skipped (--quick)
=== 11/13 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 12/13 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 13/13 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
wall time of this script: 190 s
ALL TESTS PASSED
      189.74 real      1186.72 user        78.48 sys
          2034696192  maximum resident set size
```

The quick tests once more, with everything built:

```
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/13 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py)
ok
=== 2/13 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/13 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.10s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/13 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.42s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.71s
=== 5/13 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 3.161s
OK
=== 6/13 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.54s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.78s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
    Finished `release` profile [optimized] target(s) in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.40s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.36s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.84s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/13 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
    Finished `release` profile [optimized] target(s) in 0.01s
=== 8/13 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine; its inner loops can be read (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 0.32s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.90s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.94s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/13 full-size M0 exit test: skipped (--quick)
=== 10/13 M1 exit test on GPT-2 124M: skipped (--quick)
=== 11/13 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 12/13 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 13/13 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
wall time of this script: 45 s
ALL TESTS PASSED
       45.43 real        71.01 user         3.96 sys
           851001344  maximum resident set size
```

Then the full set-up (its last lines are shown; it is the set-up of section 1) and the whole suite. Step
9 is the M0 exit test, step 10 the M1 exit test, step 11 the M2 exit test, step 12 the M3 exit test and
step 13 the M4 exit test.

```
$ scripts/m1-setup.sh
=== 1/3 Python environment convert/.venv (uv sync)
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 safetensors 0.8.0 tokenizers 0.23.3
=== 2/3 GPT-2 124M, openai-community/gpt2 at revision 607a30d783dfa663caf39e06633721c8d4cfcd7e, into attachments/raw/gpt2
=== 3/3 conversion to the integer weights file out/gpt2-int.bin
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
the commitment equals the one recorded in tests/expected/gpt2-int.digests.txt
=== what is on disk now (du counts in powers of 1024)
780M	convert/.venv
531M	attachments/raw/gpt2
M1 SET-UP DONE (wall time of this script: 61 s)
$ /usr/bin/time -l scripts/test-all.sh
=== 1/13 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py)
ok
=== 2/13 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/13 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.09s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/13 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.41s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.71s
=== 5/13 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 3.128s
OK
=== 6/13 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.46s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.26s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.75s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    Finished `release` profile [optimized] target(s) in 0.01s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.35s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.71s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/13 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
    Finished `release` profile [optimized] target(s) in 0.00s
=== 8/13 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine; its inner loops can be read (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 0.31s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.88s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.74s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/13 full-size M0 exit test (scripts/m0-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.15s
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=8.732 cycles_per_s=8.482e7 peak_rss_mb=6416 checks_passed=3
          6416285696  maximum resident set size
$ <repo>/spike/m0/target/release/m0 io both 100000000 --no-gas
RESULT io mode=both bytes=100000000 gas=off wall_s=5.516 peak_rss_mb=654 checks_passed=3
           654426112  maximum resident set size
wall time of this script: 37 s
M0 EXIT TEST PASSED
=== 10/13 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 safetensors 0.8.0 tokenizers 0.23.3
ok: tests/prompts/prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1070 tokens, shortest 47, longest 78
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
    Finished `release` profile [optimized] target(s) in 0.04s
IDENTICAL: every digest of the NumPy run equals that of the Rust run
IDENTICAL: the greedy replies of the NumPy run equal those of the Rust run
IDENTICAL: every digest of the NumPy run equals that of the Rust run
Ran 5 tests in 2.409s
OK
wall time of this script: 120 s
M1 EXIT TEST PASSED
=== 11/13 M2 exit test, GPT-2 124M in the guest, mode plain (scripts/m2-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.00s
    Finished `release` profile [optimized] target(s) in 0.48s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.82s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.94s
IDENTICAL: the request made from this weights file is the tracked request
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m2/gpt2-16x16.txt 2>&1 | tee out/m2/guest.txt
RESULT execute mode=plain prompt=16 reply=16 weights_bytes=128057104 cycles=24116716849 gas=23026208459 wall_s=250.200 checks_passed=3
      250.82 real       478.85 user        12.08 sys
          5146492928  maximum resident set size
          4863758608  peak memory footprint
IDENTICAL: the digest of the logits the guest committed is the digest the native command printed: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
ACCEPTED: the guest ran to its end, so every reply token is the top token of the logits before it; the native command says the same
wall time of this script: 270 s
M2 EXIT TEST PASSED
=== 12/13 M3 exit test, GPT-2 124M in the guest, mode checked (scripts/m3-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.04s
    Finished `release` profile [optimized] target(s) in 0.50s
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.46s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.13s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.04s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.21s
IDENTICAL: the request made from this weights file is the tracked request
ACCEPTED: every product of the request was taken from the hints and passed its check, every hint was used, and the reply is the greedy reply
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m3/gpt2-16x16.txt --mode checked --hints out/m3/hints-16x16.bin 2>&1 | tee out/m3/guest.txt
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=128057104 hints_bytes=15317056 cycles=3260186740 gas=4557022592 wall_s=37.695 checks_passed=4
       38.66 real        67.30 user         2.43 sys
          5532631040  maximum resident set size
          5747889024  peak memory footprint
IDENTICAL: the digest of the logits the guest committed in mode checked is the digest the native command printed: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
ACCEPTED: the guest ran to its end in mode checked: the hints have the length the request implies, every check passed, every hint was used, and every reply token is the top token of the logits before it
wall time of this script: 65 s
M3 EXIT TEST PASSED
=== 13/13 M4 exit test, the tamper cases on GPT-2 124M in the guest (scripts/m4-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.03s
    Finished `release` profile [optimized] target(s) in 0.47s
$ crates/sp1/target/release/intgpt2-sp1 program | tee out/m4/program.txt
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
IDENTICAL: the guest program is the one of the record of milestone M3 (research/runs/M3-exit-test.md)
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.73s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.89s
SWEEP total tried=13520 rejected_by_the_expected_check=13520 otherwise=0
SWEEP total tried=22452 rejected_by_the_expected_check=22452 otherwise=0
SWEEP total tried=8144 rejected_by_the_expected_check=8144 otherwise=0
IDENTICAL: the request made from this weights file is the tracked request
NATIVE cases=29 passed=29 failed=0
SWEEP total tried=56 rejected_by_the_expected_check=56 otherwise=0
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int.bin --request out/m4/gpt2-16x16.txt 2>&1 | tee out/m4/tamper.txt
      676.76 real      1145.48 user        44.59 sys
          6459588608  maximum resident set size
          5808559600  peak memory footprint
CLAUSE holds: a changed weight makes the guest fail: 3 of 3 cases refused for the expected reason
CLAUSE holds: a changed prompt token makes the guest fail: 3 of 3 cases refused for the expected reason
CLAUSE holds: a changed reply token makes the guest fail: 6 of 6 cases refused for the expected reason
CLAUSE holds: a changed hint makes the guest fail: 15 of 15 cases refused for the expected reason
ACCEPTED, as it must be: control
ACCEPTED, as it must be: another-model-with-its-own-commitment
IDENTICAL: the control executed the cycles and reported the prover gas of the run of milestone M3 on the same request
wall time of this script: 755 s
M4 EXIT TEST PASSED
wall time of this script: 1295 s
ALL TESTS PASSED
     1294.56 real      2098.60 user        93.18 sys
          6459588608  maximum resident set size
```

The 29 tamper cases ran a second time inside this suite, in this clone. Their `CASE` lines are left out
above. The block below takes, from the output that the exit test keeps in `out/m4/tamper.txt`, the
number, the outcome and the name of each case and its cycles and prover gas, takes the same from the
`CASE` lines of section 2 of this file, and compares the two:

```
$ grep -oE '^CASE [0-9]+ (pass|FAIL) [a-z0-9-]+|cycles=[0-9]+ gas=[0-9]+' out/m4/tamper.txt | paste - - > out/m4/cases-of-the-suite.txt; wc -l < out/m4/cases-of-the-suite.txt
      29
$ sed -n '/^## 2\. The exit test/,/^## 3\. /p' research/runs/M4-exit-test.md | grep -oE '^CASE [0-9]+ (pass|FAIL) [a-z0-9-]+|cycles=[0-9]+ gas=[0-9]+' | paste - - > out/m4/cases-of-section-2.txt; wc -l < out/m4/cases-of-section-2.txt
      29
$ cmp out/m4/cases-of-the-suite.txt out/m4/cases-of-section-2.txt && echo 'IDENTICAL: the cases of the run inside the suite have the outcome, the cycles and the prover gas of the cases of section 2'
IDENTICAL: the cases of the run inside the suite have the outcome, the cycles and the prover gas of the cases of section 2
$ tail -2 out/m4/cases-of-the-suite.txt
CASE 28 pass another-model-with-its-own-commitment	cycles=3260186740 gas=4557022592
CASE 29 pass control	cycles=3260186740 gas=4557022592
```

What the clone holds afterwards (`du` counts in powers of 1024), and the guest program it built:

```
$ du -sh crates/sp1/target crates/guest/target target spike/m0 out/m4 out
1.5G	crates/sp1/target
189M	crates/guest/target
162M	target
1.6G	spike/m0
 44K	out/m4
259M	out
$ crates/sp1/target/release/intgpt2-sp1 program
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
$ git status --short | wc -l
       0
```

- **The suite passes** in the second clone: `ALL TESTS PASSED` for the two quick runs and for the full
  run, with `M0 EXIT TEST PASSED` to `M4 EXIT TEST PASSED` inside the full run.
- **Run times** (measured, one run each). The quick tests took 189.74 s as the first run in a fresh
  clone, which compiles everything, and 45.43 s once built. The whole suite took 1294.56 s once built;
  inside it the M0 exit test printed 37 s for itself, the M1 exit test 120 s, the M2 exit test 270 s,
  the M3 exit test 65 s and the M4 exit test 755 s. The M4 exit test as the first run in a fresh clone
  took 814.34 s (section 2).
- **What the tamper tests add to the quick tests**: the native tests of `crates/host/tests/tamper.rs`,
  which step 6 runs twice, with overflow checks and optimised (in the second quick run the two lines
  `11 passed` that end in 5.78s and 9.84s), and the tests in the guest of `crates/sp1/tests/tamper.rs`
  in step 8 (the line `7 passed`, 12.94s). At milestone M3 the quick tests took 16.06 s once built
  (`research/runs/M3-exit-test.md`, section 5).
- **`--quick` skips** steps 9 to 13: the full-size M0 runs, and the M1, M2, M3 and M4 exit tests, which
  need the downloaded model. The tamper cases on the synthetic models are not skipped.
- **Memory.** The largest process of the full run by resident memory is now the command that runs the
  tamper cases, 6,459,588,608 bytes; the hash-and-sum run of the M0 exit test, the largest at milestone
  M3, had 6,416,285,696 bytes here. The peak memory footprints of the three guest commands were
  4,863,758,608 bytes for the plain run of the M2 exit test, 5,747,889,024 for the checked run of the M3
  exit test and 5,808,559,600 for the 29 runs of the M4 exit test (measured, one run each; section 6
  gives them in GB).
- **The tamper cases came out the same a second time.** In this clone, whose folder has another path,
  each of the 29 cases has the outcome, the cycles and the prover gas it has in section 2 (measured:
  `cmp` finds no difference). Wall times differ as single runs do: 676.76 s here for the command,
  670.36 s in section 2.
- **The guest program** of this clone is the file of the first clone and of the record of milestone M3:
  the same `PROGRAM` line, printed by the M3 and M4 exit tests inside the suite and once more at the end.
- **Disk.** After the suite the clone holds 1.5G of build output under `crates/sp1`, 189M under
  `crates/guest`, 162M under `target` and 1.6G under `spike/m0`; `out` holds 259M, of which the tamper
  tests wrote 44K: they keep no changed weights and no hints on disk (measured, as `du` prints them).
- The clone has no changed tracked file after the suite (`git status --short` prints no line).

## 5. Blocks recorded again, and checks for the corrections carried over from the verification of M3

Recorded in the first clone, at commit `fd0884a`, after the exit test and before section 4. It stands
after section 4 because `scripts/test-all.sh` names the section of the suite by that number.

**The lines of `model/m3_checked.py` that were reworded.** The script stated as a fact why a cycle of
mode checked costs more gas, and it printed the line on mode plain with the guest of milestone M3 once
for each of the two plain runs in the record of M3. Both are corrected (`research/log.md`, entry on
milestone M4). The block of `research/runs/M3-exit-test.md`, section 6, as the script prints it now:

```
$ python3 -I model/m3_checked.py | sed -n '/^== the run (measured)/,/^== where the cycles/p'
== the run (measured): 3,260,186,740 cycles, 4,557,022,592 PGU; prompt 16, reply 16, weights file 128,057,104 bytes, hints 15,317,056 bytes, 4 checks against the native forward pass passed
   PGU per cycle of the whole run: 1.398 (derived)
   mode plain on the same request, the guest of milestone M2 (measured, research/runs/M2-exit-test.md): 24,147,804,228 cycles, 23,056,097,599 PGU, 0.955 PGU per cycle
   plain over checked: 7.41 times the cycles, 5.06 times the PGU (derived). A cycle of mode checked is reported at more gas than one of mode plain (the two figures above). Why was not measured: SP1 reports gas for a whole run only. What this file shows is the figure for the rest of the run without its hashes, under the cost of binding below; that SHA-256 rows and multiplications are the cause is an explanation that fits it, not a measurement
   mode plain on the same request with the guest of this milestone, same program as the checked run (measured, 2 runs in this file, the same counts in each): 24,116,716,849 cycles, 23,026,208,459 PGU; plain over checked 7.40 times the cycles, 5.05 times the PGU (derived)
== where the cycles of the run go (regions measured; shares, sums and differences derived)
```

No figure of the block changed; the two reworded lines are the fourth and the fifth.

**Where the code of the guest program lies.** `research/evidence/sp1-findings.md`, section H10, says
that the read-only data of the program lies before its code and that the code crosses one boundary of
2^16 bytes, which is why SP1's prover gas once depended on the folder of the checkout. No recorded
command showed either. The script reads the section table with the `llvm-objdump` of the Succinct Rust
toolchain:

```
$ python3 -I model/guest_loops.py --sections
== the sections of the guest program (llvm-objdump -h; sizes and addresses in hexadecimal)
   1 .rodata           00003f78 0000000078000190 DATA
   2 .eh_frame         00000e0c 0000000078004108 DATA
   3 .text             0001758c 0000000078005f14 TEXT
   4 .data             00000008 000000007801e4a0 DATA
   5 .bss              00008408 000000007801e4a8 BSS
   6 .comment          000000a4 0000000000000000
   7 .riscv.attributes 0000002a 0000000000000000
   8 .symtab           0000b310 0000000000000000
   9 .shstrtab         00000059 0000000000000000
   10 .strtab           0000a2a4 0000000000000000
   read-only data: 16,248 bytes from 0x78000190; code: 95,628 bytes from 0x78005f14 to 0x7801d4a0 (read from the table; the end derived)
   the read-only data lies before the code
   multiples of 2^16 inside the code: 1 (0x78010000) (derived)
```

**A run without gas estimation, as the command prints it now.** `intgpt2-sp1 execute --no-gas` printed
`guest: exit code 0` at milestone M2 (`research/runs/M2-exit-test.md`, section 4). SP1 6.10.0 reports no
exit code without gas estimation: the report holds 0 whatever the guest did. The command says so now.
The request of 16 + 16 tokens in mode plain, with the guest of milestone M3:

```
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m4/gpt2-16x16.txt --no-gas
guest: exit code not reported (gas estimation is off), 218 bytes of public values
committed: mode 0 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
RESULT execute mode=plain prompt=16 reply=16 weights_bytes=128057104 gas=off wall_s=237.514 checks_passed=3
      237.77 real       236.84 user         0.99 sys
           860815360  maximum resident set size
           686294072  peak memory footprint
```

The command prints no exit code for this run. What shows that the guest ran to its end is the three
`check:` lines: its public values are the claim it was given and the digest of the native logits. The
run took 237.77 s, with a maximum resident set size of 860,815,360 bytes and a peak memory footprint of
686,294,072 bytes (measured, one run). No cycle count is reported without gas estimation; the cycles of
this request in mode plain with this guest are in `research/runs/M3-exit-test.md`, section 4.

**The comment in `spike/m0/field/src/lib.rs` that was reworded.** The file has the same number of
lines, and the exit test of M0 must print the cycles and the gas it printed before. Every `RESULT` line
of a run of it today, with its times, rates and memory figures removed, is compared with the `RESULT`
lines of the record of M0, treated the same way:

```
$ scripts/m0-exit-test.sh > out/m4/m0-exit-test.txt 2>&1; tail -1 out/m4/m0-exit-test.txt
M0 EXIT TEST PASSED
$ grep '^RESULT' out/m4/m0-exit-test.txt | sed -E 's/ (wall_s|peak_rss_mb|cycles_per_s)=[0-9.e+-]+//g' | sort -u > out/m4/m0-now.txt; wc -l < out/m4/m0-now.txt
      18
$ grep '^RESULT' research/runs/M0-exit-test.md | sed -E 's/ (wall_s|peak_rss_mb|cycles_per_s)=[0-9.e+-]+//g' | sort -u > out/m4/m0-recorded.txt; wc -l < out/m4/m0-recorded.txt
      22
$ comm -23 out/m4/m0-now.txt out/m4/m0-recorded.txt | wc -l
       0
$ cat out/m4/m0-now.txt
RESULT field loop=ff_each n=1000000 cycles_n=22001464 cycles_0=1457 cycles_per_mac=22.000 gas_n=40993177 gas_0=3553 gas_per_mac=40.990
RESULT field loop=ff_lazy n=1000000 cycles_n=8595258 cycles_0=1499 cycles_per_mac=8.594 gas_n=28287007 gas_0=3588 gas_per_mac=28.283
RESULT field loop=i32f_each n=1000000 cycles_n=24001464 cycles_0=1456 cycles_per_mac=24.000 gas_n=37066485 gas_0=3552 gas_per_mac=37.063
RESULT field loop=i32f_lazy n=1000000 cycles_n=11001480 cycles_0=1473 cycles_per_mac=11.000 gas_n=24851788 gas_0=3567 gas_per_mac=24.848
RESULT field loop=i8f_each n=1000000 cycles_n=24001465 cycles_0=1457 cycles_per_mac=24.000 gas_n=33295543 gas_0=3553 gas_per_mac=33.292
RESULT field loop=i8f_lazy n=1000000 cycles_n=11001489 cycles_0=1475 cycles_per_mac=11.000 gas_n=21080851 gas_0=3568 gas_per_mac=21.077
RESULT field loop=i8f2_lazy n=1000000 cycles_n=19001582 cycles_0=1560 cycles_per_mac=19.000 gas_n=38468393 gas_0=3635 gas_per_mac=38.465
RESULT hint honest=false exit_code=1 cycles=3966
RESULT hint honest=true exit_code=0 cycles=1522
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 checks_passed=3
RESULT io mode=both bytes=100000000 gas=off checks_passed=3
RESULT io mode=hash bytes=100000000 cycles=340627428 gas=1268524322 checks_passed=2
RESULT io mode=hash bytes=100000000 gas=off checks_passed=2
RESULT io mode=none bytes=0 cycles=1112 gas=3191 checks_passed=0
RESULT io mode=read bytes=100000000 cycles=1208 gas=3267 checks_passed=1
RESULT io mode=read bytes=100000000 gas=off checks_passed=1
RESULT io mode=sum bytes=100000000 cycles=400001273 gas=429193487 checks_passed=2
RESULT io mode=sum bytes=100000000 gas=off checks_passed=2
```

The run of today has 18 different `RESULT` lines and the record of M0 has 22: the four it has more are
runs at other sizes, made by `scripts/m0-extra-runs.sh`. `comm -23` prints the lines of the first file
that the second does not have, and there are none. So every cycle count and every gas figure that the
exit test of M0 prints today is in the record of 21 Nov 2026 (measured). The last command shows the 18
lines.

**The sample that goes through the guest, and the seed.** The test of section 2 that sends changed
hints through the guest prints nothing but its name. The size of its sample and the seed are constants
of the code:

```
$ grep -n 'const PER_MODEL\|pub const SWEEP_SEED' crates/sp1/tests/tamper.rs crates/host/src/tamper.rs
crates/sp1/tests/tamper.rs:94:    const PER_MODEL: usize = 96;
crates/host/src/tamper.rs:1130:pub const SWEEP_SEED: u64 = 20261122;
```

**What is on disk** in the first clone after the runs above (`du` counts in powers of 1024):

```
$ du -sh crates/sp1/target crates/guest/target target spike/m0 out/m4
1.4G	crates/sp1/target
189M	crates/guest/target
 23M	target
1.6G	spike/m0
 64K	out/m4
```

## 6. The figures of all runs

`python3 -I model/m4_tamper.py`, run on this file with section 4 in it, at the commit that adds this
section. It needs only Python 3, so it gives the same output in any checkout of that commit. The figures
of the cases are those of section 2, which the script takes as the run it analyses; the last part lists
every command of this file that was run under `/usr/bin/time -l`.

```
$ python3 -I model/m4_tamper.py
== figures of the tamper tests in research/runs/M4-exit-test.md
   A case that passes shows that this change was refused. It shows nothing about changes that were
   not tried, and no security claim follows from any count here.
   guest program: 204,360 bytes, SHA-256 8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06 (measured; 4 PROGRAM lines in the file, all the same)
== the cases in the guest (measured: the lines CASE and TAMPER of intgpt2-sp1 tamper)
   cases: 29; ended as expected: 29; did not: 0
   expected to be refused: 27; expected to be accepted: 2 (another-model-with-its-own-commitment, control)
   the refused cases, by the requirement of the guest that the case expects to refuse (counted here):
       3  the SHA-256 of the weights file is the commitment of the claim
       1  the hints are a whole number of 32-bit values
       2  the hints have the number of values the request implies
      17  every hinted product passes its check
          10  of them a check of product 1
           1  of them a check of product 2
           1  of them a check of product 3
           1  of them a check of product 4
           1  of them a check of product 5
           2  of them a check of product 6
           1  of them a check of product 7
       4  every reply token is the top token of the logits before it
   every refused case that passed: exit code 1, 0 bytes of public values, and a panic with the expected message (read from the lines)
   by what was changed (the first word of the case name): weight 3, hint 15, prompt 3, reply 6, another 1, control 1
== how far the guest ran before it ended (cycles and PGU measured; shares of the control derived)
   case                                             cycles  % of control            PGU  wall s
   weight-first-byte                           436,201,320        13.38%  1,624,441,145     9.2
   weight-middle-byte                          436,201,320        13.38%  1,624,441,145     9.1
   weight-last-byte                            436,201,320        13.38%  1,624,441,145     9.2
   hints-one-byte-short                        504,729,983        15.48%  1,845,806,987    10.7
   hints-one-value-short                       504,733,094        15.48%  1,845,809,930    10.7
   hints-one-value-long                        504,732,817        15.48%  1,845,809,665    10.7
   hint-first-value                            540,360,558        16.57%  1,880,891,112    10.7
   hint-absorbed                               540,748,058        16.59%  1,881,241,273    10.7
   hints-neighbours-exchanged                  540,360,558        16.57%  1,880,891,112    10.7
   hints-far-apart-exchanged                   540,360,558        16.57%  1,880,891,112    10.7
   prompt-first-token-old-hints                540,360,556        16.57%  1,880,891,111    10.7
   hint-product-1                              689,192,779        21.14%  2,025,549,257    12.9
   hint-product-2                              989,885,256        30.36%  2,316,757,190    18.1
   hint-product-3                            1,286,646,322        39.47%  2,604,862,775    21.5
   hint-product-4                            1,597,767,575        49.01%  2,906,437,292    21.9
   hint-product-5                            1,943,375,140        59.61%  3,241,314,976    27.8
   hint-product-6                            2,289,851,393        70.24%  3,577,162,344    28.2
   prompt-last-token-old-hints               2,291,300,612        70.28%  3,578,696,704    28.2
   reply-first-token-old-hints               2,291,355,947        70.28%  3,578,746,712    28.2
   reply-middle-token-old-hints              2,291,798,813        70.30%  3,579,146,899    28.4
   hint-product-7                            3,195,431,438        98.01%  4,466,104,890    35.9
   reply-last-token-old-hints                3,212,442,187        98.54%  4,483,473,415    36.1
   hint-last-value                           3,221,463,316        98.81%  4,496,367,116    35.8
   prompt-token-hints-made-again             3,222,181,234        98.83%  4,496,913,249    36.3
   reply-first-token-hints-made-again        3,222,181,206        98.83%  4,496,912,836    36.2
   reply-middle-token-hints-made-again       3,227,810,016        99.01%  4,501,141,075    36.4
   reply-last-token-hints-made-again         3,232,735,145        99.16%  4,504,839,353    36.5
   another-model-with-its-own-commitment     3,260,186,740       100.00%  4,557,022,592    37.4
   control                                   3,260,186,740       100.00%  4,557,022,592    37.7
   a changed weight stops the guest after 436,201,320 cycles, 13.38 % of the control: after the hash of the weights file, before the file is loaded, a hint is read or a check is made
   the top-token rule stops the guest after 3,222,181,206 to 3,232,735,145 cycles, 98.83 % to 99.16 % of the control: after every check has passed
   all 29 guest runs together: 50,250,782,001 cycles, 15.41 times the control (derived); 656.5 s of executor time (the sum the command printed), 7.65e+07 cycles per second (derived)
== the control against the record of milestone M3 (both measured)
   control: 3,260,186,740 cycles, 4,557,022,592 PGU; milestone M3, the same request in mode checked: 3,260,186,740 cycles, 4,557,022,592 PGU: the same
== the same cases run natively (measured: the lines NATIVE of intgpt2 tamper)
   cases: 29; ended as expected: 29; did not: 0
   cases: 29; ended as expected: 29; did not: 0
== the native sweeps (measured: the lines SWEEP of intgpt2 sweep; the sums derived)
   model with 2 blocks, 2 heads, width 16, vocabulary 64: 3,380 of 3,380 hinted values, 4 ways each, seed 20261122: 13,520 changed sets of hints tried, 13,520 rejected by the expected check, 0 otherwise
   model with 3 blocks, 3 heads, width 24, vocabulary 48: 5,613 of 5,613 hinted values, 4 ways each, seed 20261122: 22,452 changed sets of hints tried, 22,452 rejected by the expected check, 0 otherwise
   model with 2 blocks, 2 heads, width 12, vocabulary 40: 2,036 of 2,036 hinted values, 4 ways each, seed 20261122: 8,144 changed sets of hints tried, 8,144 rejected by the expected check, 0 otherwise
   model with 12 blocks, 12 heads, width 768, vocabulary 50257: 14 of 3,829,264 hinted values, 4 ways each, seed 20261122: 56 changed sets of hints tried, 56 rejected by the expected check, 0 otherwise
   sweeps over every hinted value of a request: 3; hinted values 11,029; tried 44,116; rejected by the expected check 44,116; otherwise 0
   sweeps over a seeded sample: 1; hinted values 14; tried 56; rejected by the expected check 56; otherwise 0
== wall time and largest resident set of every command shown under /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
     62.83 s  2,505,752,576 bytes =  2.51 GB  scripts/m1-setup.sh
    814.34 s  6,785,990,656 bytes =  6.79 GB  scripts/m4-exit-test.sh
    670.36 s  6,785,990,656 bytes =  6.79 GB  crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int...
    189.74 s  2,034,696,192 bytes =  2.03 GB  scripts/test-all.sh --quick
     45.43 s    851,001,344 bytes =  0.85 GB  scripts/test-all.sh --quick
   1294.56 s  6,459,588,608 bytes =  6.46 GB  scripts/test-all.sh
    250.82 s  5,146,492,928 bytes =  5.15 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
     38.66 s  5,532,631,040 bytes =  5.53 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
    676.76 s  6,459,588,608 bytes =  6.46 GB  crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int...
    237.77 s    860,815,360 bytes =  0.86 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
   peak memory footprint 5,573,612,992 bytes =  5.57 GB  crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int...
   peak memory footprint 4,863,758,608 bytes =  4.86 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
   peak memory footprint 5,747,889,024 bytes =  5.75 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
   peak memory footprint 5,808,559,600 bytes =  5.81 GB  crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int...
   peak memory footprint   686,294,072 bytes =  0.69 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
```

- The script analyses the cases of section 2 and finds one run of them in this file: the cases that ran
  inside the suite of section 4 are not shown there line by line, and the block at the end of section 4
  compares them with these.
- The lines under "the same cases run natively" are two: the native run of section 2 and the one inside
  the suite.
- The last part gives every wall time and memory figure of this file in one place, with the GB that the
  documents quote (derived: bytes over 10^9). The commands stand in the order of this file and their
  names are cut short: the three `execute` lines are the plain run of the M2 exit test and the checked
  run of the M3 exit test inside the suite of section 4, and the run without gas estimation of
  section 5; the two `tamper` lines are section 2 and the suite.

## 7. Not done, and limits

- Nothing was proved. These are runs of a guest in SP1's local executor. No proof of a failed run was
  made, and nothing was verified or rejected by a verifier.
- No security claim. The changes tried are single values moved by one, single bits, values exchanged,
  and 32-bit words from a seeded generator that knows nothing of the challenges. That each was rejected
  says nothing about a value chosen to pass the check.
- One request on GPT-2 124M, of 16 + 16 tokens, and one run of each case in this section and one in
  section 4. The request of 512 + 512 tokens was not tampered with.
- One change per case, apart from case 28, which changes a weight and the commitment together.
- The sweep over every hinted value is on three small synthetic models and native. On GPT-2 124M the
  native sample is 14 values. Through the guest go the 29 cases and, on the synthetic models, the
  sample of the test.
- The guest's message for the top-token rule does not say which reply token failed. The native run
  does, and the cases require the native index.
- Two requirements of the guest are reached by no case, because no input reaches them: hints left over
  after the forward pass, and a product asked for out of order (`specs/SPEC-0002-checked-matmul.md`,
  section 8).
- The exit code of a failed check was not changed: it is a panic, exit code 1
  (`plan/DECISIONS.md`, P-9, pending).
- One machine, arm64 macOS. Whether another machine builds the same guest program was not tried
  (`research/runs/M3-exit-test.md`, section 8).
