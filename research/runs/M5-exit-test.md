# M5 exit test: transcript

Milestone M5 of `plan/BUILD-PLAN.md`: the first real proof. It has two parts. **Part A** is everything
that can be done before a GPU is rented, on one laptop and at no cost: the command that makes a proof, the
verifier, a real proof of a small synthetic model, the scripts for the GPU machine, and the check that the
stop rule of M5 asks for. It is recorded here, on 22 Nov 2026. **Part B**, a proof of a short request of
GPT-2 124M on a rented GPU machine, is not started; its section at the end says only that.

## Part A

Date: 22 Nov 2026. **Result of part A: passed**, as part A is worded below. The exit test of M5 in
`plan/BUILD-PLAN.md`, a proof of a short request verified with time and peak memory recorded, is completed
by part B and is **not** met by this file.

**What was proved is a synthetic model, on a CPU.** The proof of section 2 is of the checked guest on
`synth-c`, one of the three small models of `tests/fixtures/` whose weights are seeded random numbers, for
a request of 4 + 5 tokens, with SP1's CPU prover. It says nothing about GPT-2 124M, nothing about a GPU,
and nothing about how long either takes. These are measurements of this project's programs, not a
benchmark of SP1.

**No security claim is made.** `VERIFIED` means that SP1's verifier accepts the proof for the recorded
guest program and that the public values are the claim. A refusal shows that this change was refused. It
shows nothing about changes that were not tried. `specs/SPEC-0002-checked-matmul.md` is a draft that
nobody has reviewed, and the guest program is unaudited.

**The guest program is the one of milestone M3**: the file with the `PROGRAM` line of
`research/runs/M3-exit-test.md` (section 2). Nothing in it changed.

What part A asks for, and where it is shown:

| Asked for | Evidence |
|---|---|
| (1) The commands that make a proof and verify it exist, and the tests of the repository pass with them | `intgpt2-sp1 prove` and `intgpt2-verify`: section 2. `scripts/test-all.sh`: section 4 |
| (2) A real proof, not a mock, of the checked guest on a synthetic model, made with SP1's CPU prover on this machine, is accepted by the command of `crates/verifier`, with time, peak memory and proof size recorded | section 2, "The real proof" and "It is accepted by the verifier": a compressed proof of 1,272,695 bytes, made in 37.281 s of proving and 46.84 s of wall time for the command, with 7,354,384,384 bytes of peak resident memory and a peak memory footprint of 13,704,362,192 bytes; verified in 0.03 s. The first settings that were tried were enough, so no smaller ones were needed; they are one SP1 worker of each kind, and the proof ran under `scripts/m5-guard.sh` |
| (3) The verifier refuses, each for the expected reason, a changed claim (mode, model commitment, semantics id, prompt token, reply token), changed public values, a changed and a truncated proof, a proof of another program, and a run that did not exit with code 0 | section 2, "The verifier on changed claims ...": cases 2 to 6 (claim), 7 (public values), 8 (changed proof), 9 and 10 (truncated), 11 (another program), 12 (exit code 1). All are real proofs. Cases 13 to 15 are beyond the list: a core proof, a mock, and a caller who contradicts the request. `VERIFIER cases=15 faults=0`. Then the same as tests, with sweeps (the `REFUSALS` lines; "How to read it" below says of which sweeps the tests also require the reason), and the forged files of `crates/verifier/tests/forged.rs`, which need no prover |
| (4) The scripts that will run on the rented Linux GPU machine exist, are documented, and everything in them that can be tried on this machine was tried | section 2, the headings from "The scripts for the GPU machine" to the end. Documented in `README.md`, "Set up, M5", and `crates/README.md`, which say what was not tried |
| (5) The check of the card against section 2.8 of NVIDIA's driver licence and the reading of the rental provider's terms are recorded | `research/evidence/sp1-findings.md`, section H13; the commands behind it are in section 5 here |

What else part A was asked for, and where it is:

| Asked for | Evidence |
|---|---|
| `prove` refuses a guest that is not the recorded program, runs the native check of the hints first, and writes nothing if that check rejects | `crates/sp1/src/prove.rs` (`check_program`) and `crates/sp1/tests/prove.rs`, with SP1's mock prover: section 2, "the command prove with SP1's mock prover". A mock proof is no proof, and nothing about verification is tested with one, except that the verifier refuses it |
| The expected verifying-key hash and program hash in one tracked file, made by a command, checked by a test | `crates/verifier/program.txt`; section 2, `intgpt2-sp1 vkey ... IDENTICAL`; the test `the_program_file_of_the_verifier_is_what_this_build_gives` |
| What the verifier needs to build, and how long it takes | section 2, "Build": no SP1 SDK, no prover, no `protoc` and no Succinct toolchain; 20.21 s as cargo printed it, with the crates already downloaded |
| The model with the fewest cycles, counted with execute first | section 2, "Which synthetic model" |
| `crates/sp1` with `--features cuda` on this machine | section 2: it compiles, in a build from the unpacked bundle and without a build of the guest, and stops with SP1's panic when asked to prove, because SP1's launcher of the GPU server exists for x86-64 only |
| `model/m5_proof.py` | section 3; its tests on made-up lines, section 2 |
| Small corrections carried over | section 5, last part |

| | |
|---|---|
| Machine | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64. Printed under "Machine" in section 2 |
| Rust | rustc 1.99.0 (b940084d7 2026-09-28), cargo 1.99.0 |
| SP1 | release `v6.10.0`, commit `d83ed91f96701209613720708f36ffce0e98ed33`; `cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)`; crates `sp1-sdk` (features `profiling`, and `cuda` where said), `sp1-build`, `sp1-zkvm` and `sp1-verifier` 6.10.0 from crates.io |
| Guest program | 204,360 bytes, SHA-256 `8b2b9942...bf06`; verifying-key hash `0x0071c455...87fe` (both in full in section 2 and in `crates/verifier/program.txt`) |
| protoc | libprotoc 29.4, for `crates/sp1` and `spike/m0`; not for `crates/verifier` |
| Python | 3.14.7 for the scripts; the environment `convert/.venv` of milestone M1 for the set-up |
| Installed | nothing outside the clones beyond crates that cargo downloads into its own cache (`sp1-cuda` 6.10.0 is the one new crate) |

How to read it:

- **Recorded at three commits of branch `m5-first-proof-2026-11-22`, each in a fresh clone of this
  repository.** Sections 1, 2, 3 and 5 were recorded at commit `5711c32`
  (`5711c321d7e3502106e719c9028553b5d250f1e3`), sections 1 to 3 between 22 Nov 2026 20:22 local time and
  22 Nov 2026 20:34 local time, section 5 in the same clone between 22 Nov 2026 20:34 local time and
  22 Nov 2026 20:36 local time. That commit holds every program and script this file runs. Section 4 was
  recorded afterwards in a second fresh clone, at a later commit, which put these sections in their place
  and changed documents; section 4 shows that no program or script differs between the two. That split has a
  reason: `scripts/test-all.sh` runs `python3 -I model/m5_proof.py`, which reads this file. Section 6 is the
  output of that script on this file with section 4 in it. Section 8 was recorded on the same day, after a
  first verification of this part from clean checkouts, in a third fresh clone, at commit `5770fb8`
  (`5770fb8f9d81edf96c8addfd52f175fc144b6adf`); only documents were changed after that commit.
- Two earlier recordings of sections 1 to 3 and 5 were made, at commits `b5f771b` and `071a93e`, before
  changes to the programs and scripts: `prove` writes the proof file before it judges the proof and reads
  the memory of its child processes while they run; the scripts for the GPU machine overwrite no earlier
  file, start a GPU server beforehand on a second try, check its release, and verify against the model
  commitment the repository records; and the exit test leaves alone what it did not make. Nothing here is
  taken from those recordings.
- Each clone had no downloaded files, no Python environment and no build output; what a command needed,
  the commands above it made. From outside the clone came the tools of `README.md`, "Set up" (Rust, uv, the
  SP1 toolchain), and the packages already in the caches of cargo and uv, so the times of the first builds
  do not include downloading crates. The GPT-2 files were downloaded by the command shown.
- Commands are shown as run from the repository root. `<repo>` stands for the repository root and `~` for
  the home directory; the scripts make that substitution themselves.
- **A `RESULT prove` line** is printed by `intgpt2-sp1 prove` about one proof: the prover, the kind of
  proof, mode and size of the request, the bytes of its inputs; cycles and gas of SP1's executor on the same
  inputs if `--count` was given; then in seconds the building of SP1's client, the making of the key, the
  proving and the one verification by SP1's own client; the peak resident memory of the proving process as
  the system counts it, without any other process; the size of the proof file, that of the public values,
  and the hash of the program's verifying key. `RESULT prove-elf` is the same for another program. On this
  machine SP1's executor and prover run inside the proving process.
- **A `CASE` line** gives the number of a case and whether the command ended as expected: the last line it
  printed, shown above it, begins with the expected word, and the exit code is 0 for `VERIFIED` and 1 for
  `REFUSED`.
- **`REFUSALS` lines** are printed by `crates/verifier/tests/real.rs`: how many changed inputs of a kind
  were tried and how many were refused, with the reasons counted. The seed of a sample is in the line. The
  reasons in a line are what that run found. What the test requires is less for three of the six kinds, so a
  count of refusals is not everywhere a count of refusals for an expected reason. (This account was added on
  23 Nov 2026, after a second verification, from `crates/verifier/tests/real.rs`; no recorded block was
  changed.)

  | Line | What the test requires |
  |---|---|
  | changed claims | each is refused, and the reason is the field that was changed, for a token with its position |
  | changed public values | each is refused with `public-values` |
  | truncated or extended proof | each is refused with `file` |
  | changed proof: one bit | each is refused. No reason is required of any one of them, only that more than half as many as the places of the seeded sample are refused with `proof` |
  | changed statement | `tried` counts the places, 187. 8 of them are the digest that binds the others: it is made again after every change, so there the file comes out as it was and nothing is refused, and the line counts these 8 under `file`. At every other place the changed file is refused. Required are 8 refusals with `program`, 1 with `exit-code` and 32 with `public-values`; of the rest, the 138 with `proof`, no reason is required |
  | another encoding | each is refused, and those that read as the same proof with `file`. No reason is required of the rest |
- **Proofs differ from run to run.** The same command on the same inputs writes another proof file each
  time; its size and its public values were the same in every run of this file, its bytes were not.
- **The SHA-256 of the M0 guest's file depends on the folder of the checkout.** It stands in one line, the
  output of `prove-elf` in section 2: `program: 64912 bytes, sha256 8cc0bf35...`. That program is the trivial
  guest of milestone M0, the "other program" of the cases. `spike/m0` does nothing to keep the folder of the
  checkout out of the file, as `crates/guest` and `crates/sp1/build.rs` do for the guest of this project.
  Built from one commit in two folders, the file had the same size and differed in the table of symbols only,
  and the verifying key, which is what the verifier looks at, was the same (section 8). No case, no test and
  no other figure uses that digest. The digest of the guest of this project does not vary in this way: the
  exit test requires it to be the recorded one.
- The `GUARD` line is printed by `scripts/m5-guard.sh`, which samples the resident memory about once a
  second; it is not a peak. The peaks are those of `RESULT prove` and of `/usr/bin/time -l`.
- **The lines about a GPU in the run of `scripts/m5-gpu-run.sh` are a stand-in's** (`Stand-in`, 1234 MiB,
  56 %): a small shell script in place of `nvidia-smi`. They are not a measurement, and
  `model/m5_proof.py` leaves them out.
- Where a command is preceded by `/usr/bin/time -l`, the lines that tool prints are cut down to the wall time
  (`real`, seconds), the maximum resident set size in bytes, which is that of the largest single process
  the command started, and where shown the peak memory footprint, which also counts compressed pages. GB
  means 10^9 bytes, except in the output of `du`, which counts in powers of 1024.
- Output is complete unless the text above a block says how it was trimmed.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in this file printed about its
  own run: times, memory, sizes, cycles, PGU, the outcome of a case, counts of refusals, digests.
  *Derived*: arithmetic on measured figures, done by `model/m5_proof.py`: rates and GB.
- Wall times and memory figures are single runs. **The peak resident memory of the same proof differs much
  from run to run**, and section 2 has it twice: 7,354,384,384 bytes in the first `RESULT prove` line and
  10,339,287,040 in that of `scripts/m5-gpu-run.sh`. The system compresses pages when memory is short, and
  compressed pages are not resident. The peak memory footprint, which counts them, is the steadier figure:
  13,704,362,192 bytes for the first of the two.

### 1. Set-up

A fresh clone, then the two set-up commands a newcomer needs before the exit test: `protoc` for building
SP1's crates, and the set-up of milestone M1, which makes the Python environment, downloads GPT-2 124M and
converts it into the integer weights file, which the bundle of section 2 contains. The SP1 toolchain was
already installed, as recorded in `research/runs/M0-exit-test.md`, section 2. The lines of `/usr/bin/time`
are cut down as described above.

```
$ git clone -q <the working copy of this repository> clean
$ cd clean
$ git checkout -q m5-first-proof-2026-11-22
$ git rev-parse HEAD
5711c321d7e3502106e719c9028553b5d250f1e3
$ git status --short | wc -l
       0
$ pwd | tr -d '\n' | wc -c
     129
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ /usr/bin/time -l scripts/m1-setup.sh

=== 1/3 Python environment convert/.venv (uv sync)
Using CPython 3.14.7 interpreter at: /opt/homebrew/opt/python@3.14/bin/python3.14
Creating virtual environment at: convert/.venv
   Building intgpt2 @ file://<repo>/convert
      Built intgpt2 @ file://<repo>/convert
Prepared 1 package in 473ms
Installed 39 packages in 564ms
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

M1 SET-UP DONE (wall time of this script: 66 s)
       65.73 real        10.01 user         6.30 sys
          2519859200  maximum resident set size
```


### 2. The exit test of part A

The output of `scripts/m5-exit-test.sh`, which makes every proof it needs and prints every command it runs.
The headings inside the block are the script's. The part under "Figures derived from the lines above" is in
section 3; the end of the output, with the time of the whole script, follows it there.

```
$ /usr/bin/time -l scripts/m5-exit-test.sh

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
$ grep -A1 -E '^name = "(sp1-sdk|sp1-cuda|sp1-verifier)"' crates/sp1/Cargo.lock | grep -v '^--'
name = "sp1-cuda"
version = "6.10.0"
name = "sp1-sdk"
version = "6.10.0"
name = "sp1-verifier"
version = "6.10.0"
$ grep -A1 -E '^name = "(sp1-verifier|sp1-hypercube)"' crates/verifier/Cargo.lock | grep -v '^--'
name = "sp1-hypercube"
version = "6.10.0"
name = "sp1-verifier"
version = "6.10.0"
$ grep -c '^name = ' crates/verifier/Cargo.lock crates/sp1/Cargo.lock
crates/verifier/Cargo.lock:210
crates/sp1/Cargo.lock:516
$ echo "of the packages of crates/verifier, SP1's SDK, prover and CUDA client, and protoc's: $(grep -cE '^name = .(sp1-sdk|sp1-prover|sp1-cuda|prost-build).$' crates/verifier/Cargo.lock)"
of the packages of crates/verifier, SP1's SDK, prover and CUDA client, and protoc's: 0

## Build: the native command; the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain; the SP1 side with the prover, which compiles the guest; the trivial guest of milestone M0, a second program
$ cargo build --release 2>&1 | tail -1
    Finished `release` profile [optimized] target(s) in 3.92s
$ /usr/bin/time -l env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'
    Finished `release` profile [optimized] target(s) in 20.21s
       20.23 real        89.24 user         7.47 sys
           700481536  maximum resident set size
$ (cd crates/sp1 && cargo build --release --locked 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')
warning: intgpt2-sp1@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: intgpt2-sp1@0.1.0: intgpt2-guest built at 2026-11-22 20:26:31
    Finished `release` profile [optimized] target(s) in 1m 27s
$ (cd spike/m0 && cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 1m 00s
$ crates/sp1/target/release/intgpt2-sp1 program | tee out/m5/program.txt
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
IDENTICAL: the guest program is the one of the record of milestone M3 (research/runs/M3-exit-test.md)
$ crates/sp1/target/release/intgpt2-sp1 vkey > out/m5/vkey.txt && cmp out/m5/vkey.txt crates/verifier/program.txt && grep -v '^#' out/m5/vkey.txt && echo 'IDENTICAL: the verifying key of this guest is the one the verifier has'
sp1 6.10.0
circuit v6.1.0
elf_bytes 204360
elf_sha256 8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
vkey_hash 38e22af0 45eb70a3 1750b968 1b6203f7 422160f6 15fac0ec 3e7f7bc9 6d8087fe
vkey_bytes32 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
IDENTICAL: the verifying key of this guest is the one the verifier has

## Tests that need no proof: the verifier on files that are no proofs and on forged ones, the comparison of claims, the reader of requests
$ (cd crates/verifier && cargo test --release 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* (passed|ignored)|FAILED|panicked at .*tests/')
test program::tests::bytes32_packs_31_bits_per_word ... ok
test program::tests::the_tracked_file_reads_back_as_it_is ... ok
test program::tests::a_damaged_file_is_refused ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_command_prints_the_program_it_accepts_proofs_of ... ok
test a_refusal_is_the_last_line_and_exit_code_1 ... ok
test a_command_that_cannot_start_exits_with_2_and_verifies_nothing ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
test a_change_in_each_field_is_refused_and_named ... ok
test another_length_is_refused_also_if_the_tokens_run_on ... ok
test the_claim_and_any_digest_are_accepted_and_the_digest_is_returned ... ok
test values_that_are_no_claim_are_refused ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test a_file_with_a_tee_signature_is_refused ... ok
test another_exit_code_is_refused ... ok
test another_kind_of_proof_is_refused ... ok
test another_program_is_refused ... ok
test another_number_of_recursion_public_values_is_refused ... ok
test another_version_is_refused ... ok
test bytes_that_are_no_proof_are_refused ... ok
test a_truncated_or_extended_file_is_refused ... ok
test a_forged_proof_with_everything_in_order_is_refused_by_sp1s_verifier ... ok
test public_values_that_the_proof_does_not_commit_to_are_refused ... ok
test another_encoding_of_the_same_values_is_refused ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.28s
test a_changed_claim_is_refused ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test a_changed_proof_is_refused ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test a_changed_statement_inside_the_proof_is_refused ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test a_core_proof_and_a_mock_proof_are_refused ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test a_proof_of_another_program_is_refused_for_that_and_for_nothing_else ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test a_run_that_stopped_is_refused_for_its_exit_code ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test a_truncated_or_extended_proof_is_refused ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test another_encoding_of_the_proof_is_refused ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test changed_public_values_are_refused ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test the_real_proof_is_accepted_for_its_claim ... ignored, needs the proofs made by scripts/m5-exit-test.sh
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test digests_and_modes ... ok
test both_readers_refuse_the_same_damage ... ok
test the_tracked_requests_read_the_same ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## Tests that need no proof: the command prove with SP1's mock prover (a mock proof is no proof), what it refuses to prove; the program file of the verifier is what this build gives
$ (cd crates/sp1 && cargo test --release --lib --test prove --test program 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at .*tests/')
test prove::tests::names_read_back ... ok
test prove::tests::the_status_of_a_process_is_read_from_its_three_lines ... ok
test prove::tests::only_the_recorded_program_is_proved_unless_asked_otherwise ... ok
test prove::tests::this_process_has_a_peak_and_it_is_in_bytes ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test the_guest_reaches_its_crates_through_links_inside_its_workspace ... ok
test the_guest_program_names_its_sources_the_fixed_way ... ok
test the_guest_workspace_repeats_the_package_keys_of_the_top_level_workspace ... ok
test the_program_line_names_the_program_this_crate_runs ... ok
test the_guest_program_holds_no_path_of_this_machine ... ok
test the_program_file_of_the_verifier_is_what_this_build_gives ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.87s
test a_request_about_other_weights_is_not_proved ... ok
test a_build_without_the_cuda_prover_says_so ... ok
test arguments_that_make_no_sense_are_refused ... ok
test hints_that_the_native_check_rejects_are_not_proved ... ok
test without_count_the_line_says_that_the_cycles_were_not_counted ... ok
test the_command_writes_a_proof_file_and_one_result_line ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.55s

## Tests of the scripts for the GPU machine and of model/m5_proof.py, on made-up input
$ python3 -I tests/m5/test_scripts.py -v 2>&1 | grep -vE '^$|^-----'
test_shared_memory (__main__.Decisions.test_shared_memory) ... ok
test_the_card_and_the_driver (__main__.Decisions.test_the_card_and_the_driver) ... ok
test_without_a_bundle_nothing_starts (__main__.Decisions.test_without_a_bundle_nothing_starts) ... ok
test_a_proof_that_fails_at_once_is_tried_again (__main__.GpuRun.test_a_proof_that_fails_at_once_is_tried_again) ... ok
test_a_proof_that_fails_late_is_not_tried_again (__main__.GpuRun.test_a_proof_that_fails_late_is_not_tried_again) ... ok
test_a_refused_proof_is_the_end (__main__.GpuRun.test_a_refused_proof_is_the_end) ... ok
test_a_second_run_overwrites_nothing (__main__.GpuRun.test_a_second_run_overwrites_nothing) ... ok
test_arguments (__main__.GpuRun.test_arguments) ... ok
test_in_the_background (__main__.GpuRun.test_in_the_background) ... ok
test_the_second_try_has_a_gpu_server_started_beforehand (__main__.GpuRun.test_the_second_try_has_a_gpu_server_started_beforehand) ... ok
test_the_smallest_proof_alone (__main__.GpuRun.test_the_smallest_proof_alone) ... ok
test_the_smallest_proof_comes_before_the_request (__main__.GpuRun.test_the_smallest_proof_comes_before_the_request) ... ok
test_the_time_cap (__main__.GpuRun.test_the_time_cap) ... ok
test_the_verifier_is_given_the_commitment_the_repository_records (__main__.GpuRun.test_the_verifier_is_given_the_commitment_the_repository_records) ... ok
test_three_failures_are_the_end (__main__.GpuRun.test_three_failures_are_the_end) ... ok
test_a_child_of_the_command_counts_and_is_stopped_too (__main__.Guard.test_a_child_of_the_command_counts_and_is_stopped_too) ... ok
test_memory (__main__.Guard.test_memory) ... ok
test_the_exit_code_and_the_output_are_the_commands (__main__.Guard.test_the_exit_code_and_the_output_are_the_commands) ... ok
test_time (__main__.Guard.test_time) ... ok
test_every_script_parses (__main__.Syntax.test_every_script_parses) ... ok
Ran 20 tests in 38.702s
OK
$ python3 -I tests/m5/test_m5_proof.py -v 2>&1 | grep -vE '^$|^-----'
test_a_cpu_proof_of_a_synthetic_model_gives_no_projection (__main__.Cpu.test_a_cpu_proof_of_a_synthetic_model_gives_no_projection) ... ok
test_a_file_without_a_proof_is_an_error (__main__.Cpu.test_a_file_without_a_proof_is_an_error) ... ok
test_samples_of_a_run_without_a_gpu_give_no_gpu_figure (__main__.Cpu.test_samples_of_a_run_without_a_gpu_give_no_gpu_figure) ... ok
test_timed_commands (__main__.Cpu.test_timed_commands) ... ok
test_a_mock_gives_no_figure (__main__.Gpu.test_a_mock_gives_no_figure) ... ok
test_a_proof_is_listed_once (__main__.Gpu.test_a_proof_is_listed_once) ... ok
test_memory_and_samples (__main__.Gpu.test_memory_and_samples) ... ok
test_the_file_says_that_it_is_made_up (__main__.Gpu.test_the_file_says_that_it_is_made_up) ... ok
test_the_projections (__main__.Gpu.test_the_projections) ... ok
test_the_rate_comes_from_the_recorded_cycles (__main__.Gpu.test_the_rate_comes_from_the_recorded_cycles) ... ok
Ran 10 tests in 0.108s
OK

## Which synthetic model: the same request, 4 prompt tokens of sequence s0 and the greedy reply of 5, on each of the three, run in SP1's executor
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-a.bin --tokens tests/fixtures/synth-a.tokens.txt --id s0 --prompt 4 --new 5 > out/m5/synth-a-4x5.txt
$ target/release/intgpt2 witness --weights tests/fixtures/synth-a.bin --request out/m5/synth-a-4x5.txt --out out/m5/hints-synth-a-4x5.bin 2>&1 | grep '^hints '
hints values 3380 bytes 13520 sha256 b5e9d9b780a7d7736828c1510340d39d3660c1df53245c3395021cca89b7db9a
$ crates/sp1/target/release/intgpt2-sp1 execute --weights tests/fixtures/synth-a.bin --request out/m5/synth-a-4x5.txt --mode checked --hints out/m5/hints-synth-a-4x5.bin 2>&1 | grep '^RESULT'
RESULT execute mode=checked prompt=4 reply=5 weights_bytes=168008 hints_bytes=13520 cycles=2114243 gas=4005365 wall_s=0.057 checks_passed=4
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-b.bin --tokens tests/fixtures/synth-b.tokens.txt --id s0 --prompt 4 --new 5 > out/m5/synth-b-4x5.txt
$ target/release/intgpt2 witness --weights tests/fixtures/synth-b.bin --request out/m5/synth-b-4x5.txt --out out/m5/hints-synth-b-4x5.bin 2>&1 | grep '^hints '
hints values 5613 bytes 22452 sha256 45ad102f41b604cf22e4e693ed10f1370be475325caf9985a9fc23df16df3b6d
$ crates/sp1/target/release/intgpt2-sp1 execute --weights tests/fixtures/synth-b.bin --request out/m5/synth-b-4x5.txt --mode checked --hints out/m5/hints-synth-b-4x5.bin 2>&1 | grep '^RESULT'
RESULT execute mode=checked prompt=4 reply=5 weights_bytes=177248 hints_bytes=22452 cycles=2748708 gas=4822325 wall_s=0.071 checks_passed=4
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m5/synth-c-4x5.txt
$ target/release/intgpt2 witness --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --out out/m5/hints-synth-c-4x5.bin 2>&1 | grep '^hints '
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
$ crates/sp1/target/release/intgpt2-sp1 execute --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --mode checked --hints out/m5/hints-synth-c-4x5.bin 2>&1 | grep '^RESULT'
RESULT execute mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=597503 gas=769888 wall_s=0.018 checks_passed=4
synth-c has the fewest cycles; it is the model of the proofs below
$ grep -v '^#' out/m5/synth-c-4x5.txt
commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
semantics intgpt2-v1
prompt 13 35 13 13
reply 29 29 29 29 29

## The real proof: the checked guest on synth-c, compressed, with SP1's CPU prover
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-synth-c-4x5.bin --proof out/m5/synth-c.proof --prover cpu --kind compressed --count 2>&1
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
the guest program is the recorded one (crates/verifier/program.txt)
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
native check of the hints, as the guest makes it:
seed e318e800d6ce3174035d4abf3e2d46b7f3f6bd5451883d7b8285f4aaf9991c61
checked logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
CHECKED hints=2036 challenges=260 weight_pass=2592 linear_rows=2708 attention=1224
executor: exit code 0, 126 bytes of public values, 597503 cycles, 769888 PGU, 0.018 s
proving: prover cpu, kind compressed, prompt 4 reply 5
proof file: 1272695 bytes, sha256 af9f7644eea08dce6315b150e7ff2b6f70d20e24c953bc963acc3e153fe0f2c8, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 126 bytes: 01000000d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d40a000000696e74677074322d7631040000000d000000230000000d0000000d000000050000001d0000001d0000001d0000001d0000001d0000005e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
committed: mode 1 commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
committed: sha256 of the logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
memory: peak resident memory of this process 7354384384 bytes; no other process is in this figure
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=597503 gas=769888 client_s=8.267 setup_s=0.662 prove_s=37.281 sp1_verify_s=0.027 peak_rss_bytes=7354384384 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
       46.84 real       327.16 user        71.24 sys
          7354384384  maximum resident set size
         13704362192  peak memory footprint
GUARD: not stopped, the command ended after 47 s; largest resident memory seen 6682192 KiB; limits 1200 s and 17 GiB

## It is accepted by the verifier, which has no weights, no hints and no prover
$ /usr/bin/time -l crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 2>&1
expected program: verifying key hash 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe, guest file of 204360 bytes with sha256 8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 af9f7644eea08dce6315b150e7ff2b6f70d20e24c953bc963acc3e153fe0f2c8
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: sha256 of the logits in the public values 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895 (a test aid)
VERIFIED
        0.03 real         0.03 user         0.00 sys
             8208384  maximum resident set size
             6947152  peak memory footprint

## The proofs that must be refused: a core proof of the same run; a run that stopped (one hinted value changed; exit code 1); another program (the trivial guest of milestone M0); SP1's mock
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-synth-c-4x5.bin --proof out/m5/synth-c-core.proof --prover cpu --kind core --count 2>&1 | grep -E '^(proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'
proving: prover cpu, kind core, prompt 4 reply 5
proof file: 2802413 bytes, sha256 b0a1b652baf23fa8e41c5bab70a4c40df653e7f834d9e45fae927708de04bbde, a core proof for SP1 circuit version v6.1.0
SP1's client: the proof verifies, with exit code 0
RESULT prove prover=cpu kind=core mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=597503 gas=769888 client_s=7.893 setup_s=0.648 prove_s=14.775 sp1_verify_s=0.064 peak_rss_bytes=11021598720 gpu_server_peak_rss_bytes=none proof_bytes=2802413 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
       23.78 real       164.92 user        37.72 sys
         11021598720  maximum resident set size
          9478974936  peak memory footprint
GUARD: not stopped, the command ended after 23 s; largest resident memory seen 10200592 KiB; limits 1200 s and 17 GiB
$ python3 -I -c "d = bytearray(open('out/m5/hints-synth-c-4x5.bin', 'rb').read()); d[0] ^= 1; open('out/m5/hints-changed.bin', 'wb').write(d)"
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-changed.bin --proof out/m5/stopped.proof --prover cpu --kind compressed --count --unchecked 2>&1
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
the guest program is the recorded one (crates/verifier/program.txt)
NOTE: --unchecked was given: the hints are not checked natively, and the run may stop
executor: exit code 1, 0 bytes of public values, 127449 cycles, 277388 PGU, 0.009 s
proving: prover cpu, kind compressed, prompt 4 reply 5
stderr: 
stderr: thread '<unnamed>' (1) panicked at check/src/checked.rs:167:13:
stderr: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 }
stderr: stack backtrace:
stderr: note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
stderr: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 }
proof file: 1272569 bytes, sha256 78cb052ad9e28e8c8122df5cf07b03dfb4a097f7dfc4e32e2bf84e93e69fbcbe, a compressed proof for SP1 circuit version v6.1.0
SP1's client: REFUSED: Unexpected exit code: 1
public values: 0 bytes: 
memory: peak resident memory of this process 10656792576 bytes; no other process is in this figure
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=127449 gas=277388 client_s=7.976 setup_s=0.737 prove_s=34.611 sp1_verify_s=0.000 peak_rss_bytes=10656792576 gpu_server_peak_rss_bytes=none proof_bytes=1272569 public_values_bytes=0 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
       43.90 real       309.60 user        66.05 sys
         10656792576  maximum resident set size
         13740046256  peak memory footprint
GUARD: not stopped, the command ended after 44 s; largest resident memory seen 10236928 KiB; limits 1200 s and 17 GiB
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove-elf --elf spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io --u32 0 --proof out/m5/other-program.proof --prover cpu --kind compressed 2>&1
program: 64912 bytes, sha256 8cc0bf3510c0dc618cccf42aaa18a9825de6cd27031af984e565cbb56695360b
proof file: 1272569 bytes, sha256 c26617b6ff23c6297eebe29f6098ed0a1e24c3c4a86cd8c895e9b1ff77d7daa7, a compressed proof for SP1 circuit version v6.1.0
SP1's client: the proof verifies, with exit code 0
public values: 0 bytes: 
memory: peak resident memory of this process 10983407616 bytes; no other process is in this figure
RESULT prove-elf prover=cpu kind=compressed client_s=8.034 setup_s=0.656 prove_s=32.327 sp1_verify_s=0.027 peak_rss_bytes=10983407616 gpu_server_peak_rss_bytes=none proof_bytes=1272569 public_values_bytes=0 vkey=0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174
       41.40 real       302.57 user        61.53 sys
         10983407616  maximum resident set size
         13661763600  peak memory footprint
GUARD: not stopped, the command ended after 42 s; largest resident memory seen 10245792 KiB; limits 1200 s and 17 GiB
$ crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-synth-c-4x5.bin --proof out/m5/mock.proof --prover mock 2>&1 | grep -E '^(SP1|proof file|RESULT)'
proof file: 701 bytes, sha256 c591287b2711bdae21c43643700155831416c0d91c0cf04e0a78b42af97b7aac, a compressed proof for SP1 circuit version v6.1.0
SP1's mock client accepts it, which says nothing: it accepts every mock. A mock proof is no proof
RESULT prove prover=mock kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.192 setup_s=0.634 prove_s=0.017 sp1_verify_s=0.000 peak_rss_bytes=636502016 gpu_server_peak_rss_bytes=none proof_bytes=701 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
$ python3 -I tests/m5/change.py out/m5
in out/m5/changed:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 13 to 14
  reply.txt: the request with reply token 4 changed from 29 to 30
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636347 of 1272695 changed
  half.proof: the first 636347 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on changed claims, changed public values, changed and truncated proofs, a proof of another program, a run that did not end with exit code 0, a proof of another kind, and a mock
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/changed/commitment.txt --commitment 01746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/changed/semantics.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/changed/prompt.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 13, expected 14
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/changed/reply.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED claim-reply: the proof is about another claim: reply token 4 is 29, expected 30
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/changed/public-values.proof --request out/m5/changed/reply.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/changed/flipped.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/changed/half.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/changed/short.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/other-program.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED program: the proof is about another program: verifying key hash 0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174
CASE 11 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/stopped.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED exit-code: the run that was proved ended with exit code 1, expected 0
CASE 12 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c-core.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED kind: a core proof, expected a compressed one
CASE 13 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/mock.proof --request out/m5/synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED shape: the proof holds 0 recursion public values, expected 187
CASE 14 pass: refused for the expected reason, exit code 1
$ crates/verifier/target/release/intgpt2-verify --proof out/m5/synth-c.proof --request out/m5/synth-c-4x5.txt --commitment 01746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4
REFUSED request: the request file names another model commitment than --commitment
CASE 15 pass: refused for the expected reason, exit code 1
VERIFIER cases=15 faults=0

## The same proofs as tests, with sweeps: every byte of the public values, a seeded sample of places of the proof, every field of the statement inside the proof
$ (cd crates/verifier && cargo test --release --test real -- --ignored --nocapture 2>&1 | grep -E '^REFUSALS|^test [a-z_0-9:]+ \.\.\.|^test result|FAILED|panicked at .*tests/')
test a_core_proof_and_a_mock_proof_are_refused ... ok
REFUSALS truncated or extended proof tried=27 refused=27
test a_truncated_or_extended_proof_is_refused ... ok
test a_run_that_stopped_is_refused_for_its_exit_code ... ok
test the_real_proof_is_accepted_for_its_claim ... ok
test a_proof_of_another_program_is_refused_for_that_and_for_nothing_else ... ok
REFUSALS changed public values tried=129 refused=129
test changed_public_values_are_refused ... ok
REFUSALS changed claims tried=16 refused=16
test a_changed_claim_is_refused ... ok
REFUSALS changed statement tried=187 reasons={"exit-code": 1, "file": 8, "program": 8, "proof": 138, "public-values": 32} (file: the places of the digest itself, where nothing changed)
test a_changed_statement_inside_the_proof_is_refused ... ok
REFUSALS another encoding tried=100 refused=100 of which 38 read as the same proof, reasons={"file": 38, "proof": 62}
test another_encoding_of_the_proof_is_refused ... ok
REFUSALS changed proof: one bit tried=440 refused=440 seed=20261122 reasons={"file": 16, "proof": 392, "public-values": 26, "version": 6}
test a_changed_proof_is_refused ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.15s

## The scripts for the GPU machine: the bundle, made from HEAD
$ scripts/m5-bundle.sh
intgpt2 witness: 9 positions, 14 threads, 0.00 s (weights file read before the clock started; writing out/m5/m5-bundle/requests/smallest.hints.bin included)
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
intgpt2 witness: 32 positions, 14 threads, 0.52 s (weights file read before the clock started; writing out/m5/m5-bundle/requests/16x16.hints.bin included)
hints values 3829264 bytes 15317056 sha256 2aff54fe8efbce23b15397144fe054c8534d7f5a63760d5181e85eabf4db8989
commit 5711c321d7e3502106e719c9028553b5d250f1e3
files in the bundle, with their sizes in bytes:
            41  m5-bundle/commit.txt
     128057104  m5-bundle/gpt2-int.bin
        204360  m5-bundle/intgpt2-guest
       4321280  m5-bundle/repo.tar
      15317056  m5-bundle/requests/16x16.hints.bin
           491  m5-bundle/requests/16x16.txt
          8144  m5-bundle/requests/smallest.hints.bin
           378  m5-bundle/requests/smallest.txt
           669  m5-bundle/SHA256SUMS
wrote out/m5/m5-bundle.tar: 147927040 bytes, sha256 4065fd42739ee8f731e0ab6b61513cca59f36509ee53a556bf86f776ff693eb9
On the rented GPU machine: tar xf m5-bundle.tar && cd m5-bundle && sha256sum -c SHA256SUMS &&
tar xf repo.tar && cd zkvm-inference && scripts/m5-gpu-setup.sh ..    (README.md, "Set up", M5)

## The bundle unpacked as on the GPU machine: the checksums, the repository without .git, and a build of crates/sp1 with the cuda feature from the guest file of the bundle, without a build of the guest (SP1_SKIP_PROGRAM_BUILD). On this machine the CUDA prover compiles and cannot run: SP1's launcher of the GPU server exists for x86-64 only
$ mkdir -p out/m5/unpacked && tar xf out/m5/m5-bundle.tar -C out/m5/unpacked && cd out/m5/unpacked/m5-bundle && shasum -a 256 -c SHA256SUMS && tar xf repo.tar && echo "entries named .git in the unpacked repository: $(ls -a zkvm-inference | grep -c '^\.git$')"
commit.txt: OK
gpt2-int.bin: OK
intgpt2-guest: OK
repo.tar: OK
requests/16x16.hints.bin: OK
requests/16x16.txt: OK
requests/smallest.hints.bin: OK
requests/smallest.txt: OK
entries named .git in the unpacked repository: 0
$ cd out/m5/unpacked/m5-bundle/zkvm-inference && G=crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release && mkdir -p $G && cp ../intgpt2-guest $G/ && cd crates/sp1 && SP1_SKIP_PROGRAM_BUILD=true cargo build --release --locked --features cuda 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)' | sed 's/ at 20.*due/ due/'
warning: intgpt2-sp1@0.1.0: Build skipped for intgpt2-guest due to SP1_SKIP_PROGRAM_BUILD flag
    Finished `release` profile [optimized] target(s) in 1m 31s
$ out/m5/unpacked/m5-bundle/zkvm-inference/crates/sp1/target/release/intgpt2-sp1 program | tee out/m5/program-unpacked.txt && cmp out/m5/program.txt out/m5/program-unpacked.txt && echo 'IDENTICAL: the program of the build from the bundle is the recorded one'
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
IDENTICAL: the program of the build from the bundle is the recorded one
$ out/m5/unpacked/m5-bundle/zkvm-inference/crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-synth-c-4x5.bin --proof out/m5/cuda.proof --prover cuda 2>&1 | grep -E '^(proving|Unsupported)' || true
proving: prover cuda, kind compressed, prompt 4 reply 5
Unsupported architecture for CUDA server: aarch64
$ crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-synth-c-4x5.bin --proof out/m5/cuda.proof --prover cuda 2>&1 | tail -1 || true
this build has no CUDA prover: build crates/sp1 with --features cuda, on x86-64 Linux

## The decisions of scripts/m5-gpu-setup.sh on made-up nvidia-smi output (tests/m5/test_scripts.py has more such cases)
$ echo 'NVIDIA L40S, 46068 MiB, 570.124.06' > out/m5/stand-in/query.txt; echo '| NVIDIA-SMI x  Driver Version: x  CUDA Version: 12.8 |' > out/m5/stand-in/smi.txt; scripts/m5-gpu-setup.sh --decide out/m5/stand-in/query.txt out/m5/stand-in/smi.txt || true
card: NVIDIA L40S, 46068 MiB, driver 570.124.06
CUDA version of the driver: 12.8
ACCEPTED: 1 card(s), none GeForce or Titan, CUDA 12.8
$ echo 'NVIDIA L40S, 46068 MiB, 560.35.05' > out/m5/stand-in/query.txt; echo '| NVIDIA-SMI x  Driver Version: x  CUDA Version: 12.6 |' > out/m5/stand-in/smi.txt; scripts/m5-gpu-setup.sh --decide out/m5/stand-in/query.txt out/m5/stand-in/smi.txt || true
card: NVIDIA L40S, 46068 MiB, driver 560.35.05
CUDA version of the driver: 12.6
REFUSED: CUDA 12.6 is below 12.8, with which SP1's GPU server was built
$ echo 'NVIDIA GeForce RTX 5090, 32607 MiB, 570.124.06' > out/m5/stand-in/query.txt; echo '| NVIDIA-SMI x  Driver Version: x  CUDA Version: 12.8 |' > out/m5/stand-in/smi.txt; scripts/m5-gpu-setup.sh --decide out/m5/stand-in/query.txt out/m5/stand-in/smi.txt || true
card: NVIDIA GeForce RTX 5090, 32607 MiB, driver 570.124.06
REFUSED: NVIDIA GeForce RTX 5090 is a GeForce or Titan card: section 2.8 of NVIDIA's driver licence
$ echo 'NVIDIA TITAN RTX, 24220 MiB, 570.124.06' > out/m5/stand-in/query.txt; echo '| NVIDIA-SMI x  Driver Version: x  CUDA Version: 12.8 |' > out/m5/stand-in/smi.txt; scripts/m5-gpu-setup.sh --decide out/m5/stand-in/query.txt out/m5/stand-in/smi.txt || true
card: NVIDIA TITAN RTX, 24220 MiB, driver 570.124.06
REFUSED: NVIDIA TITAN RTX is a GeForce or Titan card: section 2.8 of NVIDIA's driver licence
$ scripts/m5-gpu-setup.sh --decide-shm 65536 || true
REFUSED: /dev/shm has 65536 KiB, below 4194304: start the container with a larger one
         (docker run --shm-size=8g), or as root: mount -o remount,size=8g /dev/shm
$ scripts/m5-gpu-setup.sh out/m5/m5-bundle || true
refused: SP1's GPU server runs on x86-64 Linux only, this is Darwin on arm64

## A whole run of scripts/m5-gpu-run.sh on this machine: the smallest proof only, with the CPU prover and a stand-in for nvidia-smi (its figures of a GPU are made up: 1234 MiB, 56 %)
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 M5_PROVER=cpu M5_OUT=out/m5/cpu-run PATH=out/m5/stand-in:$PATH scripts/m5-gpu-run.sh smallest --foreground 2>&1 | grep -vE '^(public values|hints values|seed|checked|CHECKED|native check)'
request smallest, prover cpu, time cap 3 hours, a sample every 5 s
Stand-in, 24576 MiB, 0.0
Darwin 24.6.0 arm64
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
start 2026-11-22T15:03:40Z: proof smallest, prover cpu, compressed
end   2026-11-22T15:04:31Z: proof smallest, exit code 0, 51 s by the clock of this script
PROGRAM bytes=204360 sha256=8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06
the guest program is the recorded one (crates/verifier/program.txt)
proving: prover cpu, kind compressed, prompt 4 reply 5
proof file: 1272695 bytes, sha256 8298484339790e3823f66570bd3efbb8719caaa06ba4d91f3eff3a83a1bc4525, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
committed: mode 1 commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
committed: sha256 of the logits 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895
memory: peak resident memory of this process 10339287040 bytes; no other process is in this figure
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=7.800 setup_s=0.647 prove_s=37.616 sp1_verify_s=0.027 peak_rss_bytes=10339287040 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
verifying the proof smallest
expected program: verifying key hash 0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe, guest file of 204360 bytes with sha256 8b2b99428b89f5599028aa13aa7d7f61bd6586e0f0099d7485b552b88cb8bf06, SP1 6.10.0
expected claim: mode checked commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 semantics intgpt2-v1 prompt 4 tokens reply 5 tokens
proof file: 1272695 bytes, sha256 8298484339790e3823f66570bd3efbb8719caaa06ba4d91f3eff3a83a1bc4525
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 126 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 94 bytes, followed by a digest of 32 bytes
reported, not required: sha256 of the logits in the public values 5e88f50a40f32321b431f9b2acadda60003e32570aa6518580fa83505b149895 (a test aid)
VERIFIED

SAMPLES proof=smallest prover=cpu samples=10 gpu_mem_mib=1234 gpu_util_percent=56 gpu_server_rss_kib=0 prove_rss_kib=9772928
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=7.800 setup_s=0.647 prove_s=37.616 sp1_verify_s=0.027 peak_rss_bytes=10339287040 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
GPU RUN DONE: 1 proof(s) made and verified, 51 s
```


### 3. The figures derived from the exit test, and the end of its output

```
## Figures derived from the lines above
$ python3 -I model/m5_proof.py <log of this run>
measured inputs: <log of this run>; cycles and PGU of GPT-2 124M: research/runs/M3-exit-test.md
== every proof of the file (times, bytes and memory measured; GB = 10^9 bytes, derived)
  1. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed
     proving 37.281 s; setting up the key 0.662 s; building SP1's client 8.267 s; one verification by SP1's client 0.027 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 7,354,384,384 bytes = 7.35 GB
     597,503 cycles and 769,888 PGU (measured, SP1's executor in the same command): 16,027 cycles and 20,651 PGU per second of proving (derived)
  2. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, core
     proving 14.775 s; setting up the key 0.648 s; building SP1's client 7.893 s; one verification by SP1's client 0.064 s
     proof 2,802,413 bytes; public values 126 bytes; peak resident memory of the proving process 11,021,598,720 bytes = 11.02 GB
     597,503 cycles and 769,888 PGU (measured, SP1's executor in the same command): 40,440 cycles and 52,107 PGU per second of proving (derived)
  3. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed, a run that stopped (no public values)
     proving 34.611 s; setting up the key 0.737 s; building SP1's client 7.976 s; one verification by SP1's client 0.000 s
     proof 1,272,569 bytes; public values 0 bytes; peak resident memory of the proving process 10,656,792,576 bytes = 10.66 GB
     127,449 cycles and 277,388 PGU (measured, SP1's executor in the same command): 3,682 cycles and 8,014 PGU per second of proving (derived)
  4. another program, prover cpu, compressed
     proving 32.327 s; setting up the key 0.656 s; building SP1's client 8.034 s; one verification by SP1's client 0.027 s
     proof 1,272,569 bytes; public values 0 bytes; peak resident memory of the proving process 10,983,407,616 bytes = 10.98 GB
     cycles not counted
  5. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover mock, compressed
     a mock: no proof, nothing is derived from its times
  6. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed
     proving 37.616 s; setting up the key 0.647 s; building SP1's client 7.800 s; one verification by SP1's client 0.027 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 10,339,287,040 bytes = 10.34 GB
     cycles not counted
== what the proofs made with SP1's CPU prover are
  They were made on the development machine's CPU, of a synthetic model with random weights or of a trivial program.
  They say nothing about GPT-2 and do not predict a GPU: no rate is projected from them.
== projections
  none: the file has no compressed proof of GPT-2 124M made with SP1's CUDA prover
== the largest samples while a proof was made (measured every few seconds; a peak between two samples is not seen; GB derived)
  smallest, prover cpu: no GPU took part, so the GPU columns of its samples are left out; the proving process 9,772,928 KiB; 10 samples
== wall time, largest resident set and, where shown, peak memory footprint of every command shown with /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
     20.23 s     700,481,536 bytes =  0.70 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
     46.84 s   7,354,384,384 bytes =  7.35 GB; footprint 13.70 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... nth-c.proof --prover cpu --kind compressed --count 2>&1
      0.03 s       8,208,384 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 5e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 2>&1
     23.78 s  11,021,598,720 bytes = 11.02 GB; footprint 9.48 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... f file|RESULT|GUARD)| real |maximum resident|footprint'
     43.90 s  10,656,792,576 bytes = 10.66 GB; footprint 13.74 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... --prover cpu --kind compressed --count --unchecked 2>&1
     41.40 s  10,983,407,616 bytes = 10.98 GB; footprint 13.66 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... other-program.proof --prover cpu --kind compressed 2>&1
```


```
## On disk, as du prints it (powers of 1024)
$ du -sh crates/verifier/target out/m5 | sed 's/ *\t/ /'
408M crates/verifier/target
309M out/m5

wall time of this script: 550 s

M5 EXIT TEST, PART A, PASSED
      550.64 real      3685.54 user       439.05 sys
         11021598720  maximum resident set size
```


### 4. The whole test suite

Recorded in a second fresh clone, at commit `4dab7ff`
(`4dab7ffa7175231bd3939907fac0bd6fafa488d5`), between 22 Nov 2026 20:37 and 22 Nov 2026 21:14 local time. The
clone lies beside the first under the name `another-place`, so the path of its folder is of another length;
the command with `wc -c` prints it. The command with `git diff` counts the lines of a list of the programs,
scripts and tests, documents left out, that differ from the commit of sections 1 to 3 and 5: none. The runs
are trimmed to the step headings, cargo's `Finished` lines, the lines that report passed tests, the scripts'
own last lines, a few lines of the exit tests (the runs of the guest with their time and memory, the clauses
of the M4 exit test, and of the exit test of part A of M5 the proofs, the cases and the sweeps), and the time
and memory lines of the suite itself, which stand last. Cargo's compile lines, the tests' names and the rest
of the output of the exit tests are left out; the exit tests are recorded in the transcripts of their
milestones and in section 2 of this file.

The quick tests first, as the first run in the clone, after `scripts/m1-setup.sh --env-only`, which makes the
Python environment with NumPy alone. This run compiles everything, the SP1 SDK twice: for `spike/m0` and for
`crates/sp1`.

```
$ git clone -q <the working copy of this repository> another-place
$ cd another-place
$ git checkout -q m5-first-proof-2026-11-22
$ git rev-parse HEAD
4dab7ffa7175231bd3939907fac0bd6fafa488d5
$ git diff --stat 5711c32 HEAD -- crates scripts model tests convert spike Cargo.toml Cargo.lock ':!*.md' | wc -l
       0
$ pwd | tr -d '\n' | wc -c
     137
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ scripts/m1-setup.sh --env-only 2>&1 | tail -1
 24M	convert/.venv
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/15 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py)
ok
=== 2/15 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.43s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/15 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.43s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
=== 4/15 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 1m 01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s
=== 5/15 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 4.030s
OK
=== 6/15 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.90s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.50s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.77s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
    Finished `release` profile [optimized] target(s) in 4.05s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.40s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.75s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/15 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
    Finished `release` profile [optimized] target(s) in 1.31s
=== 8/15 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 1m 28s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.94s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.89s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.53s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.98s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/15 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines (crates/verifier, tests/m5)
    Finished `release` profile [optimized] target(s) in 17.89s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.45s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.27s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Ran 20 tests in 40.831s
OK
Ran 10 tests in 0.100s
OK
=== 10/15 full-size M0 exit test: skipped (--quick)
=== 11/15 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/15 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/15 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/15 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/15 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
wall time of this script: 282 s
ALL TESTS PASSED
      282.65 real      1577.01 user        91.21 sys
          3408969728  maximum resident set size
```

The quick tests a second time, with everything built.

```
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/15 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py)
ok
=== 2/15 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/15 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/15 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.16s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.72s
=== 5/15 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 3.131s
OK
=== 6/15 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.45s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.22s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.72s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    Finished `release` profile [optimized] target(s) in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.35s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.67s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/15 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
    Finished `release` profile [optimized] target(s) in 0.00s
=== 8/15 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 0.17s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.84s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.45s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.86s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/15 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines (crates/verifier, tests/m5)
    Finished `release` profile [optimized] target(s) in 0.05s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Ran 20 tests in 42.739s
OK
Ran 10 tests in 0.104s
OK
=== 10/15 full-size M0 exit test: skipped (--quick)
=== 11/15 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/15 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/15 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/15 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/15 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
wall time of this script: 91 s
ALL TESTS PASSED
       90.52 real       101.58 user         6.71 sys
          2528395264  maximum resident set size
```

The set-up of the full run, which downloads GPT-2 124M and converts it, and then every test.

```
$ scripts/m1-setup.sh 2>&1 | tail -1
M1 SET-UP DONE (wall time of this script: 65 s)
$ /usr/bin/time -l scripts/test-all.sh
=== 1/15 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py)
ok
=== 2/15 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/15 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/15 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.15s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.78s
=== 5/15 integer GPT-2, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 26 tests in 3.076s
OK
=== 6/15 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, claim, check, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.34s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.62s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.67s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    Finished `release` profile [optimized] target(s) in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.28s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.39s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.50s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/15 crates/model and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src and crates/check/src
    Finished `release` profile [optimized] target(s) in 0.00s
=== 8/15 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 0.15s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.77s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.46s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.83s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/15 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines (crates/verifier, tests/m5)
    Finished `release` profile [optimized] target(s) in 0.05s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Ran 20 tests in 38.520s
OK
Ran 10 tests in 0.098s
OK
=== 10/15 full-size M0 exit test (scripts/m0-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.15s
wall time of this script: 36 s
M0 EXIT TEST PASSED
=== 11/15 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)
ok: tests/prompts/prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1070 tokens, shortest 47, longest 78
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
    Finished `release` profile [optimized] target(s) in 0.01s
Ran 5 tests in 2.301s
OK
wall time of this script: 118 s
M1 EXIT TEST PASSED
=== 12/15 M2 exit test, GPT-2 124M in the guest, mode plain (scripts/m2-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.01s
    Finished `release` profile [optimized] target(s) in 0.34s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.86s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.84s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.41s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.79s
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m2/gpt2-16x16.txt 2>&1 | tee out/m2/guest.txt
      248.98 real       475.34 user         8.75 sys
          5128060928  maximum resident set size
          4837904704  peak memory footprint
wall time of this script: 270 s
M2 EXIT TEST PASSED
=== 13/15 M3 exit test, GPT-2 124M in the guest, mode checked (scripts/m3-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.00s
    Finished `release` profile [optimized] target(s) in 0.16s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.40s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.90s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.47s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.82s
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m3/gpt2-16x16.txt --mode checked --hints out/m3/hints-16x16.bin 2>&1 | tee out/m3/guest.txt
       37.60 real        66.62 user         1.67 sys
          5944557568  maximum resident set size
          5652910976  peak memory footprint
wall time of this script: 66 s
M3 EXIT TEST PASSED
=== 14/15 M4 exit test, the tamper cases on GPT-2 124M in the guest (scripts/m4-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.01s
    Finished `release` profile [optimized] target(s) in 0.16s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.71s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.81s
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gpt2-int.bin --request out/m4/gpt2-16x16.txt 2>&1 | tee out/m4/tamper.txt
TAMPER cases=29 passed=29 failed=0 guest_wall_s=663.5
      677.61 real      1147.20 user        38.59 sys
          6878511104  maximum resident set size
          5311927576  peak memory footprint
CLAUSE holds: a changed weight makes the guest fail: 3 of 3 cases refused for the expected reason
CLAUSE holds: a changed prompt token makes the guest fail: 3 of 3 cases refused for the expected reason
CLAUSE holds: a changed reply token makes the guest fail: 6 of 6 cases refused for the expected reason
CLAUSE holds: a changed hint makes the guest fail: 15 of 15 cases refused for the expected reason
wall time of this script: 755 s
M4 EXIT TEST PASSED
=== 15/15 M5 exit test, part A, real proofs with SP1's CPU prover and the bundle for the GPU machine (scripts/m5-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.03s
    Finished `release` profile [optimized] target(s) in 0.18s
    Finished `release` profile [optimized] target(s) in 0.44s
    Finished `release` profile [optimized] target(s) in 0.37s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.48s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 0 passed; 0 failed; 10 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.98s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.46s
Ran 20 tests in 41.864s
OK
Ran 10 tests in 0.098s
OK
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-synth-c-4x5.bin --proof out/m5/synth-c.proof --prover cpu --kind compressed --count 2>&1
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=597503 gas=769888 client_s=8.095 setup_s=0.656 prove_s=37.568 sp1_verify_s=0.027 peak_rss_bytes=8188428288 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
       46.93 real       327.67 user        71.38 sys
          8188428288  maximum resident set size
         13666662320  peak memory footprint
VERIFIED
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-synth-c-4x5.bin --proof out/m5/synth-c-core.proof --prover cpu --kind core --count 2>&1 | grep -E '^(proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'
RESULT prove prover=cpu kind=core mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=597503 gas=769888 client_s=8.171 setup_s=0.678 prove_s=15.400 sp1_verify_s=0.064 peak_rss_bytes=10752458752 gpu_server_peak_rss_bytes=none proof_bytes=2802413 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
       24.77 real       169.84 user        38.18 sys
         10752458752  maximum resident set size
          9872567720  peak memory footprint
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m5/synth-c-4x5.txt --hints out/m5/hints-changed.bin --proof out/m5/stopped.proof --prover cpu --kind compressed --count --unchecked 2>&1
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=127449 gas=277388 client_s=8.258 setup_s=0.706 prove_s=36.452 sp1_verify_s=0.000 peak_rss_bytes=10569285632 gpu_server_peak_rss_bytes=none proof_bytes=1272569 public_values_bytes=0 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
       46.00 real       328.35 user        68.02 sys
         10569285632  maximum resident set size
         13729396584  peak memory footprint
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove-elf --elf spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io --u32 0 --proof out/m5/other-program.proof --prover cpu --kind compressed 2>&1
RESULT prove-elf prover=cpu kind=compressed client_s=8.346 setup_s=0.686 prove_s=33.955 sp1_verify_s=0.027 peak_rss_bytes=10840227840 gpu_server_peak_rss_bytes=none proof_bytes=1272569 public_values_bytes=0 vkey=0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174
       43.40 real       317.17 user        61.93 sys
         10840227840  maximum resident set size
         13667268600  peak memory footprint
RESULT prove prover=mock kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=0.192 setup_s=0.672 prove_s=0.017 sp1_verify_s=0.000 peak_rss_bytes=636649472 gpu_server_peak_rss_bytes=none proof_bytes=701 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
VERIFIED
VERIFIER cases=15 faults=0
REFUSALS truncated or extended proof tried=27 refused=27
REFUSALS changed public values tried=129 refused=129
REFUSALS changed claims tried=16 refused=16
REFUSALS changed statement tried=187 reasons={"exit-code": 1, "file": 8, "program": 8, "proof": 138, "public-values": 32} (file: the places of the digest itself, where nothing changed)
REFUSALS another encoding tried=100 refused=100 of which 37 read as the same proof, reasons={"file": 37, "proof": 63}
REFUSALS changed proof: one bit tried=440 refused=440 seed=20261122 reasons={"file": 16, "proof": 392, "public-values": 26, "version": 6}
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.21s
    Finished `release` profile [optimized] target(s) in 1m 35s
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=7.966 setup_s=0.675 prove_s=37.646 sp1_verify_s=0.027 peak_rss_bytes=10455875584 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
VERIFIED
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=7.966 setup_s=0.675 prove_s=37.646 sp1_verify_s=0.027 peak_rss_bytes=10455875584 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x0071c455e117adc28cba85cb41b6203f78442c1ec57eb03b1f3fbde4ed8087fe
wall time of this script: 373 s
M5 EXIT TEST, PART A, PASSED
wall time of this script: 1707 s
ALL TESTS PASSED
     1706.71 real      4421.37 user       435.53 sys
         10840227840  maximum resident set size
```

What the clone holds afterwards, as `du` prints it (powers of 1024), and the state of the tree.

```
$ du -sh crates/sp1/target crates/verifier/target crates/guest/target target spike/m0 out/m5
1.6G	crates/sp1/target
408M	crates/verifier/target
189M	crates/guest/target
162M	target
1.6G	spike/m0
309M	out/m5
$ git status --short | wc -l
       0
```

### 5. What was read for the stop rule and for the scripts

Recorded in the clone of section 1 after the exit test. None of the downloaded files was run.

The released archive of SP1's GPU server, for `research/evidence/sp1-findings.md`, section H12: its SHA-256
is the one recorded at milestone M0; the libraries the binary needs; the newest version of glibc it asks
for; and how often the string of the L40S's compute capability occurs in it.

```
$ mkdir -p attachments/raw/m5-sources
$ curl -fsSL -o attachments/raw/m5-sources/server.tar.gz https://github.com/succinctlabs/sp1/releases/download/v6.10.0/sp1_gpu_server_v6.10.0_x86_64.tar.gz
$ shasum -a 256 attachments/raw/m5-sources/server.tar.gz | cut -d' ' -f1
20ee4b96fa6e5a2ce8a9da523ee42b75c698658ae1d4366e57b52bdd642f1bdb
$ tar -xzf attachments/raw/m5-sources/server.tar.gz -C attachments/raw/m5-sources && ls attachments/raw/m5-sources
server.tar.gz
sp1-gpu-server
$ $(rustc +succinct --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/llvm-objdump -p attachments/raw/m5-sources/sp1-gpu-server | grep NEEDED
  NEEDED       libcudart.so.12
  NEEDED       libstdc++.so.6
  NEEDED       libgcc_s.so.1
  NEEDED       libm.so.6
  NEEDED       libc.so.6
  NEEDED       ld-linux-x86-64.so.2
$ $(rustc +succinct --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/llvm-objdump -p attachments/raw/m5-sources/sp1-gpu-server | grep -oE 'GLIBC_2\.[0-9]+' | sort -t. -k2 -n -u | tail -1
GLIBC_2.34
$ strings -a attachments/raw/m5-sources/sp1-gpu-server | grep -o 'sm_89' | wc -l
     112
```


That the crates cargo downloads have the sources that were read at the tag (`diff -rq` prints nothing when
two folders are the same), and the size of the file with the Merkle root of the keys of SP1's recursion programs that is
compiled into the verifier. The clone prints git's notice about a detached head, which is left out.

```
$ git clone -q --depth 1 --branch v6.10.0 https://github.com/succinctlabs/sp1 attachments/raw/sp1-src/sp1-v6.10.0 2>&1 | grep -v '^Note\|^You\|^state\|^changes\|^do so\|^If you\|^  git\|^Or undo\|^Turn off\|^$'; git -C attachments/raw/sp1-src/sp1-v6.10.0 rev-parse HEAD
d83ed91f96701209613720708f36ffce0e98ed33
$ for c in verifier sdk; do diff -rq ${CARGO_HOME:-$HOME/.cargo}/registry/src/*/sp1-$c-6.10.0/src attachments/raw/sp1-src/sp1-v6.10.0/crates/$c/src && echo "sp1-$c 6.10.0 from crates.io: the same src as the tag"; done
sp1-verifier 6.10.0 from crates.io: the same src as the tag
sp1-sdk 6.10.0 from crates.io: the same src as the tag
$ stat -f '%z bytes' attachments/raw/sp1-src/sp1-v6.10.0/crates/verifier/vk-artifacts/verifier_vks.bin
41 bytes
```


NVIDIA's pages, for section H13: the header and the row of the table of compute capabilities that holds the
L40S, each cell cut to 60 characters; the product page; the driver licence, whose text has the length and
the version line it had at milestone M0 (`research/runs/M0-exit-test.md`, section 1: 43980); and the Linux
driver versions of CUDA 12.8 in the release notes.

```
$ curl -fsSL -A 'Mozilla/5.0' -o attachments/raw/m5-sources/cuda-gpus.html https://developer.nvidia.com/cuda/gpus
$ python3 -I -c "import re, html; s = open('attachments/raw/m5-sources/cuda-gpus.html', encoding='utf-8').read(); t = lambda x: re.sub(r'\s+', ' ', html.unescape(re.sub('<[^>]+>', ' ', x))).strip(); print(*[t(x) for x in re.findall(r'<th[^>]*>(.*?)</th>', s, re.S)][:4], sep=' | '); i = s.index('L40S'); print(*[t(x)[:60] for x in re.findall(r'<td[^>]*>(.*?)</td>', s[s.rindex('<tr', 0, i):s.index('</tr>', i)], re.S)], sep=' | ')"
Compute Capability | Data Center | Workstation/Consumer | Jetson
8.9 | NVIDIA L4 NVIDIA L40 NVIDIA L40S | NVIDIA RTX 6000 Ada NVIDIA RTX 5000 Ada NVIDIA RTX 4500 Ada  | 
$ curl -fsSL -A 'Mozilla/5.0' -o attachments/raw/m5-sources/l40s.html https://www.nvidia.com/en-us/data-center/l40s/
$ python3 -I research/evidence/scripts/htmltext.py attachments/raw/m5-sources/l40s.html attachments/raw/m5-sources/l40s.txt
attachments/raw/m5-sources/l40s.txt 22887
$ grep -o -E 'NVIDIA Ada Lovelace architecture|48GB GDDR6 with ECC' attachments/raw/m5-sources/l40s.txt | sort | uniq -c; echo "GeForce or Titan: $(grep -o -i -E 'geforce|titan' attachments/raw/m5-sources/l40s.txt | wc -l)"
   1 48GB GDDR6 with ECC
   1 NVIDIA Ada Lovelace architecture
GeForce or Titan:        0
$ curl -fsSL -o attachments/raw/m5-sources/nvidia-driver-licence.html https://www.nvidia.com/en-us/drivers/nvidia-license/
$ python3 -I research/evidence/scripts/htmltext.py attachments/raw/m5-sources/nvidia-driver-licence.html attachments/raw/m5-sources/nvidia-driver-licence.txt
attachments/raw/m5-sources/nvidia-driver-licence.txt 43980
$ grep -o -E '\(v\. [A-Za-z]+ [0-9]+, [0-9]+\)' attachments/raw/m5-sources/nvidia-driver-licence.txt; grep -o -E 'c\. Deploy[^.]*lease' attachments/raw/m5-sources/nvidia-driver-licence.txt; grep -o -E '2\.8 [^.]*\.' attachments/raw/m5-sources/nvidia-driver-licence.txt; grep -o -i -E 'geforce or titan|datacenter' attachments/raw/m5-sources/nvidia-driver-licence.txt | sort | uniq -c
(v. February 25, 2025)
c. Deploy, for your own use, the SOFTWARE on infrastructure you own or lease
2.8 You agree that GeForce or Titan SOFTWARE: (i) is licensed for use only on GeForce or Titan hardware products you own, and (ii) is not licensed for datacenter deployment.
   1 datacenter
   2 GeForce or Titan
$ curl -fsSL -A 'Mozilla/5.0' -o attachments/raw/m5-sources/cuda-release-notes.html https://docs.nvidia.com/cuda/cuda-toolkit-release-notes/index.html
$ python3 -I research/evidence/scripts/htmltext.py attachments/raw/m5-sources/cuda-release-notes.html attachments/raw/m5-sources/cuda-release-notes.txt
attachments/raw/m5-sources/cuda-release-notes.txt 105860
$ grep -o -E 'CUDA 12\.8 (Update 1|GA) >=[0-9.]+ ' attachments/raw/m5-sources/cuda-release-notes.txt | sort -u
CUDA 12.8 GA >=570.26 
CUDA 12.8 Update 1 >=570.124.06 
```


The installers that `scripts/m5-gpu-setup.sh` fetches, against the digests written in it; and the size on
disk, as `du` prints it, of the one crate that this milestone added to cargo's cache.

```
$ curl -fsSL -o attachments/raw/m5-sources/rustup-init https://static.rust-lang.org/rustup/archive/1.29.0/x86_64-unknown-linux-gnu/rustup-init && shasum -a 256 attachments/raw/m5-sources/rustup-init | cut -d' ' -f1
4acc9acc76d5079515b46346a485974457b5a79893cfb01112423c89aeb5aa10
$ curl -fsSL -o attachments/raw/m5-sources/cudart.whl https://files.pythonhosted.org/packages/0d/9b/a997b638fcd068ad6e4d53b8551a7d30fe8b404d6f1804abf1df69838932/nvidia_cuda_runtime_cu12-12.8.90-py3-none-manylinux2014_x86_64.manylinux_2_17_x86_64.whl && shasum -a 256 attachments/raw/m5-sources/cudart.whl | cut -d' ' -f1 && unzip -l attachments/raw/m5-sources/cudart.whl | grep -E 'libcudart|License' | awk '{print $1, $4}'
adade8dcbd0edf427b7204d480d6066d33902cab2a4707dcfc48a2d0fd44ab90
728800 nvidia/cuda_runtime/lib/libcudart.so.12
59262 nvidia_cuda_runtime_cu12-12.8.90.dist-info/License.txt
$ grep -E '^(RUSTUP|SERVER|CUDART)_SHA256=' scripts/m5-gpu-setup.sh
RUSTUP_SHA256=4acc9acc76d5079515b46346a485974457b5a79893cfb01112423c89aeb5aa10
SERVER_SHA256=20ee4b96fa6e5a2ce8a9da523ee42b75c698658ae1d4366e57b52bdd642f1bdb
CUDART_SHA256=adade8dcbd0edf427b7204d480d6066d33902cab2a4707dcfc48a2d0fd44ab90
$ du -sh ${CARGO_HOME:-$HOME/.cargo}/registry/src/*/sp1-cuda-6.10.0 | cut -f1
196K
```


The rental provider's terms of use. `terms.txt` is the text that `research/evidence/scripts/htmltext.py`
makes of the page's HTML (section 8). The copy was made on 22 Nov 2026 outside the build session, which
fetched nothing from the provider, and was put in the ignored folder before these commands; how it was made
is not recorded here. It is not tracked, and these commands cannot be repeated from a clone without such a
copy: the terms restrict automated access, so no script of this repository fetches them. The one occurrence
of "NVIDIA" is in the banner of the website above the agreement. (Corrected on 22 Nov 2026: this paragraph
said that the copy was saved by hand, which nothing supported.)

```
$ shasum -a 256 attachments/raw/m5-sources/terms.txt | cut -d' ' -f1; wc -c < attachments/raw/m5-sources/terms.txt
27e1d55a8a1945053df89529a13e87daaf276169762224b72e2be9e431858fcb
   50881
$ grep -o -E 'Version Date: [A-Za-z]+ [0-9]+, [0-9]+' attachments/raw/m5-sources/terms.txt
Version Date: September 1, 2026
$ for w in geforce titan driver nvidia benchmark 'cryptocurrency mining'; do echo "$w: $(grep -o -i "$w" attachments/raw/m5-sources/terms.txt | wc -l | tr -d ' ')"; done
geforce: 0
titan: 0
driver: 0
nvidia: 1
benchmark: 3
cryptocurrency mining: 2
$ grep -o -E 'NVIDIA.{30}' attachments/raw/m5-sources/terms.txt
NVIDIA GB200s are now available. Ren
```


The small corrections carried over, checked by command: the two derived figures that no script printed are
printed now (`docs/02-designs.md`, 5.5 x 10^10; `docs/01-baseline.md`, 1.1 x 10^13 to 3.5 x 10^13). The
ratio of 7.40, quoted beside 7.41 where the plain guest of M2 is compared with the checked guest of M3, is
printed by `python3 -I model/m3_checked.py`.

```
$ python3 -I model/designs.py | grep 'at 10 instructions each'
  the nonlinear values at 10 instructions each (assumed): 5.5e+10 cycles; total with them 3.4e+11
$ python3 -I model/model.py | grep -oE 'SP1 (unrolled|packed).*the MACs of the request: .*'
SP1 unrolled by 8 (rv32im, rv64im)      239.4 cells/MAC,  49.1 cells/row, 4.615 gas/MAC, 0.947 gas/row | the MACs of the request: 3.5e+13 gas
SP1 packed 3 per word (rv64im only)      76.8 cells/MAC,  47.3 cells/row, 1.478 gas/MAC, 0.909 gas/row | the MACs of the request: 1.1e+13 gas
$ python3 -I model/m3_checked.py | grep -oE 'plain over checked 7.40 times the cycles'
plain over checked 7.40 times the cycles
```

### 6. The figures of all runs

The output of `python3 -I model/m5_proof.py` on this file with section 4 in it. The proofs of section 2 come
first, then those of the exit test inside the suite of section 4. The script cuts the long commands of the
last part in the middle and leaves out the settings of SP1's workers in front of them.

```
$ python3 -I model/m5_proof.py
measured inputs: research/runs/M5-exit-test.md; cycles and PGU of GPT-2 124M: research/runs/M3-exit-test.md
== every proof of the file (times, bytes and memory measured; GB = 10^9 bytes, derived)
  1. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed
     proving 37.281 s; setting up the key 0.662 s; building SP1's client 8.267 s; one verification by SP1's client 0.027 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 7,354,384,384 bytes = 7.35 GB
     597,503 cycles and 769,888 PGU (measured, SP1's executor in the same command): 16,027 cycles and 20,651 PGU per second of proving (derived)
  2. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, core
     proving 14.775 s; setting up the key 0.648 s; building SP1's client 7.893 s; one verification by SP1's client 0.064 s
     proof 2,802,413 bytes; public values 126 bytes; peak resident memory of the proving process 11,021,598,720 bytes = 11.02 GB
     597,503 cycles and 769,888 PGU (measured, SP1's executor in the same command): 40,440 cycles and 52,107 PGU per second of proving (derived)
  3. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed, a run that stopped (no public values)
     proving 34.611 s; setting up the key 0.737 s; building SP1's client 7.976 s; one verification by SP1's client 0.000 s
     proof 1,272,569 bytes; public values 0 bytes; peak resident memory of the proving process 10,656,792,576 bytes = 10.66 GB
     127,449 cycles and 277,388 PGU (measured, SP1's executor in the same command): 3,682 cycles and 8,014 PGU per second of proving (derived)
  4. another program, prover cpu, compressed
     proving 32.327 s; setting up the key 0.656 s; building SP1's client 8.034 s; one verification by SP1's client 0.027 s
     proof 1,272,569 bytes; public values 0 bytes; peak resident memory of the proving process 10,983,407,616 bytes = 10.98 GB
     cycles not counted
  5. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover mock, compressed
     a mock: no proof, nothing is derived from its times
  6. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed
     proving 37.616 s; setting up the key 0.647 s; building SP1's client 7.800 s; one verification by SP1's client 0.027 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 10,339,287,040 bytes = 10.34 GB
     cycles not counted
  7. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed
     proving 37.568 s; setting up the key 0.656 s; building SP1's client 8.095 s; one verification by SP1's client 0.027 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 8,188,428,288 bytes = 8.19 GB
     597,503 cycles and 769,888 PGU (measured, SP1's executor in the same command): 15,905 cycles and 20,493 PGU per second of proving (derived)
  8. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, core
     proving 15.400 s; setting up the key 0.678 s; building SP1's client 8.171 s; one verification by SP1's client 0.064 s
     proof 2,802,413 bytes; public values 126 bytes; peak resident memory of the proving process 10,752,458,752 bytes = 10.75 GB
     597,503 cycles and 769,888 PGU (measured, SP1's executor in the same command): 38,799 cycles and 49,993 PGU per second of proving (derived)
  9. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed, a run that stopped (no public values)
     proving 36.452 s; setting up the key 0.706 s; building SP1's client 8.258 s; one verification by SP1's client 0.000 s
     proof 1,272,569 bytes; public values 0 bytes; peak resident memory of the proving process 10,569,285,632 bytes = 10.57 GB
     127,449 cycles and 277,388 PGU (measured, SP1's executor in the same command): 3,496 cycles and 7,610 PGU per second of proving (derived)
  10. another program, prover cpu, compressed
     proving 33.955 s; setting up the key 0.686 s; building SP1's client 8.346 s; one verification by SP1's client 0.027 s
     proof 1,272,569 bytes; public values 0 bytes; peak resident memory of the proving process 10,840,227,840 bytes = 10.84 GB
     cycles not counted
  11. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover mock, compressed
     a mock: no proof, nothing is derived from its times
  12. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed
     proving 37.646 s; setting up the key 0.675 s; building SP1's client 7.966 s; one verification by SP1's client 0.027 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 10,455,875,584 bytes = 10.46 GB
     cycles not counted
== what the proofs made with SP1's CPU prover are
  They were made on the development machine's CPU, of a synthetic model with random weights or of a trivial program.
  They say nothing about GPT-2 and do not predict a GPU: no rate is projected from them.
== projections
  none: the file has no compressed proof of GPT-2 124M made with SP1's CUDA prover
== the largest samples while a proof was made (measured every few seconds; a peak between two samples is not seen; GB derived)
  smallest, prover cpu: no GPU took part, so the GPU columns of its samples are left out; the proving process 9,772,928 KiB; 10 samples
== wall time, largest resident set and, where shown, peak memory footprint of every command shown with /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
     65.73 s   2,519,859,200 bytes =  2.52 GB  /usr/bin/time -l scripts/m1-setup.sh
    550.64 s  11,021,598,720 bytes = 11.02 GB  /usr/bin/time -l scripts/m5-exit-test.sh
     20.23 s     700,481,536 bytes =  0.70 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
     46.84 s   7,354,384,384 bytes =  7.35 GB; footprint 13.70 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... nth-c.proof --prover cpu --kind compressed --count 2>&1
      0.03 s       8,208,384 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier/target/release/intgpt2-veri ... 5e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 2>&1
     23.78 s  11,021,598,720 bytes = 11.02 GB; footprint 9.48 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... f file|RESULT|GUARD)| real |maximum resident|footprint'
     43.90 s  10,656,792,576 bytes = 10.66 GB; footprint 13.74 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... --prover cpu --kind compressed --count --unchecked 2>&1
     41.40 s  10,983,407,616 bytes = 10.98 GB; footprint 13.66 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... other-program.proof --prover cpu --kind compressed 2>&1
    282.65 s   3,408,969,728 bytes =  3.41 GB  /usr/bin/time -l scripts/test-all.sh --quick
     90.52 s   2,528,395,264 bytes =  2.53 GB  /usr/bin/time -l scripts/test-all.sh --quick
   1706.71 s  10,840,227,840 bytes = 10.84 GB  /usr/bin/time -l scripts/test-all.sh
    248.98 s   5,128,060,928 bytes =  5.13 GB; footprint 4.84 GB  /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execu ... quest out/m2/gpt2-16x16.txt 2>&1 | tee out/m2/guest.txt
     37.60 s   5,944,557,568 bytes =  5.94 GB; footprint 5.65 GB  /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execu ... ints out/m3/hints-16x16.bin 2>&1 | tee out/m3/guest.txt
    677.61 s   6,878,511,104 bytes =  6.88 GB; footprint 5.31 GB  /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tampe ... uest out/m4/gpt2-16x16.txt 2>&1 | tee out/m4/tamper.txt
     46.93 s   8,188,428,288 bytes =  8.19 GB; footprint 13.67 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... nth-c.proof --prover cpu --kind compressed --count 2>&1
     24.77 s  10,752,458,752 bytes = 10.75 GB; footprint 9.87 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... f file|RESULT|GUARD)| real |maximum resident|footprint'
     46.00 s  10,569,285,632 bytes = 10.57 GB; footprint 13.73 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... --prover cpu --kind compressed --count --unchecked 2>&1
     43.40 s  10,840,227,840 bytes = 10.84 GB; footprint 13.67 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... other-program.proof --prover cpu --kind compressed 2>&1
```


### 7. Not done, and limits

- **No proof of GPT-2 124M, and nothing on a GPU.** The exit test of M5 is completed by part B.
- The proof is of one small request on one synthetic model, on one machine. How the time or the memory of
  SP1's CPU prover grows was not measured, and the memory with SP1's default numbers of workers was not
  recorded.
- The CUDA prover was compiled and not run. `scripts/m5-gpu-setup.sh` was run only as far as its decisions
  and its refusal on this machine: no apt package, no Rust installer, no GPU server and no CUDA library was
  installed or run. `scripts/m5-gpu-run.sh` was run in full with the CPU prover and a stand-in for
  `nvidia-smi`, for the smallest proof only. Whether SP1's native executor has room in the shared memory
  of a rented container is a reading of its source.
- The verifying key of the guest was computed on one machine. The scripts compute it again on the GPU
  machine and stop if it differs; that was not tried.
- No wrong but accepted proof was looked for beyond the changes listed. The forged files of the tests hold
  SP1's dummy with zeros for a proof; a forgery made with care was not attempted, and nothing here says how
  hard one would be.
- The verifier rests on SP1's verifier, and the command on a proof file of SP1's SDK; another release of
  SP1 may write other files.
- The time this part took was not measured.

### 8. Added after the first verification: the file of the M0 guest in two folders; the copy of the terms

Independent verifiers, working from clean checkouts, found one digest of section 2 that another checkout does
not reproduce and a statement on the copy of the provider's terms that nothing supported. This section has
what was run for the corrections; `research/log.md` has the account. No program and no script was changed
and no proof was made again.

A fresh clone, `protoc`, and the command with the prover, which sections 1 and 2 also build. The commands
were run in bash after `source scripts/env.sh` (`README.md`, "Set up"), and that again after
`scripts/install-protoc.sh`, so that the build finds `protoc`. Recorded from 22 Nov 2026 23:11 local time
until 23:12; nothing is trimmed but what the commands themselves leave out. The commit and the time at which
the guest was built are of this run.

```
$ git rev-parse HEAD
5770fb8f9d81edf96c8addfd52f175fc144b6adf
$ git status --short | wc -l | tr -d ' '
0
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ (cd crates/sp1 && cargo build --release --locked 2>&1 | grep -E '^(warning: intgpt2-sp1|error)|^    Finished' | sed 's/ in .*//')
warning: intgpt2-sp1@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: intgpt2-sp1@0.1.0: intgpt2-guest built at 2026-11-22 23:11:58
    Finished `release` profile [optimized] target(s)
```


The guests of `spike/m0` built in two folders whose paths differ, by the command of the SP1 toolchain that
builds a program. Printed: the sizes of the two files; how many digests they have (2: they differ); whether
they are the same when their symbol tables are taken out; the verifying key of each, as `prove-elf` prints it
with SP1's mock prover, which makes no proof and is used for the key alone; and how many proofs of the M0 guest
in this file, in sections 2 and 4, have that key (made in two other folders).

```
$ for d in one another-one; do git clone -q . out/m5/folders/$d && (cd out/m5/folders/$d/spike/m0/guest && cargo prove build 2>&1 | grep -oE 'Finished .release. profile'); done
Finished `release` profile
Finished `release` profile
$ for d in one another-one; do wc -c < out/m5/folders/$d/spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io | tr -d ' '; done
64912
64912
$ shasum -a 256 out/m5/folders/*/spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io | cut -d' ' -f1 | sort -u | wc -l | tr -d ' '
2
$ for d in one another-one; do $(rustc +succinct --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/llvm-objcopy --strip-all out/m5/folders/$d/spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io out/m5/folders/$d.stripped; done; cmp out/m5/folders/one.stripped out/m5/folders/another-one.stripped && echo 'IDENTICAL: without their symbol tables the two files are the same'
IDENTICAL: without their symbol tables the two files are the same
$ for d in one another-one; do crates/sp1/target/release/intgpt2-sp1 prove-elf --elf out/m5/folders/$d/spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io --u32 0 --proof out/m5/folders/$d.mock --prover mock 2>&1 | grep -o 'vkey=.*'; done
vkey=0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174
vkey=0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174
$ grep -c '^RESULT prove-elf prover=cpu .* vkey=0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174$' research/runs/M5-exit-test.md
2
$ strings -a out/m5/folders/one/spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io > out/m5/folders/one.strings; echo "names of source files under cargo's home: $(grep -c "^${CARGO_HOME:-$HOME/.cargo}/registry" out/m5/folders/one.strings), under the checkout: $(grep -c out/m5/folders out/m5/folders/one.strings)"
names of source files under cargo's home: 5, under the checkout: 0
$ rm -rf out/m5/folders
```

The names of source files under cargo's home are in the program, for the messages of panics, as they were in
the guest of this project before milestone M3 was corrected (`research/evidence/sp1-findings.md`, section
H10). So on a machine with another home directory the key of the M0 guest may be another one as well; that
was not tried. Case 11 of the verifier would then print another hash.


The copy of the terms. `terms.html` is the page and `terms.txt` the text that was read; both were put in the
ignored folder before these commands, neither is tracked, and the commands cannot be repeated from a clone
without them.

```
$ python3 -I research/evidence/scripts/htmltext.py attachments/raw/m5-sources/terms.html attachments/raw/m5-sources/terms-again.txt && cmp attachments/raw/m5-sources/terms-again.txt attachments/raw/m5-sources/terms.txt && echo 'IDENTICAL: terms.txt is the text that htmltext.py makes of terms.html'
attachments/raw/m5-sources/terms-again.txt 50703
IDENTICAL: terms.txt is the text that htmltext.py makes of terms.html
$ shasum -a 256 attachments/raw/m5-sources/terms.txt | cut -d' ' -f1
27e1d55a8a1945053df89529a13e87daaf276169762224b72e2be9e431858fcb
```

## Part B

To be recorded on the GPU machine.
