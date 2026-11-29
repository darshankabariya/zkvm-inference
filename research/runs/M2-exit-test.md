# M2 exit test: transcript

Date: 22 Nov 2026. Milestone M2 of `plan/BUILD-PLAN.md` (the plain guest, design 1). **Result:
passed.** No stop rule of the build plan is specific to M2. Its general rule, that no local run may take
over two hours without a stated cost and a decision to run it, is why the request of 512 + 512 tokens was not run in this guest: the
run projects to 2.4 hours (section 3).

Changed on 27 Nov 2026, at milestone M11, on decision D-014 (`plan/DECISIONS.md`): the one line of
`model/m2_guest.py` that gave a rental cost in dollars beside a GPU time is shown as the script prints it now,
without it, and the note on that line in the last section says so. Nothing else of this record was changed.

Everything below ran in SP1's local executor on a laptop. Nothing was proved and no GPU was used. These
figures are measurements of this project's guest program; they are not a benchmark of SP1.

The exit test has three clauses. Where each is shown:

| Clause | Evidence |
|---|---|
| Guest output equals native output bit for bit on a 16 + 16 request | section 2, "Clause 1": the native command and the guest print the same SHA-256 of the 804,112 logits at the 16 positions that predict a reply token; the guest commits the claim it was given and accepts the reply; the script prints `IDENTICAL` and `ACCEPTED` |
| Cycle count recorded | section 2: the `RESULT` line, 24,147,804,228 cycles and 23,056,097,599 PGU, with the cycles per region (`REGION` lines) and per opcode |
| Instructions per multiply-add compared with the 4.9 to 7 in `docs/01` | section 3: 7.010 cycles per multiply-add in the products of an int8 matrix with activations, beside the 7.000, 4.875 and 1.625 of `docs/01-baseline.md`, with what differs |

What else the milestone was asked for, and where it is:

| Asked for | Evidence |
|---|---|
| Tests first: guest against native on the synthetic models; a wrong reply token makes the guest fail | section 2, "Tests first": the five tests of `crates/sp1/tests/guest.rs` |
| An estimate of cycles and time before the real run | section 2, "Estimate of the run"; `research/log.md` says when it was made |
| The executor's memory | sections 2 and 4: the lines `peak memory footprint`; section 6 lists them |
| Cycles inside the matrix products, per kind; the number of multiply-adds; instructions per multiply-add | section 3 |
| Where the other cycles go; cycles per nonlinear value (open question Q1) | section 3 |
| A projection of the request of 512 + 512 tokens beside the 5.67 x 10^11 of `model/designs.py` | section 3 |
| `scripts/test-all.sh` runs everything; how long it takes | section 5 |

| | |
|---|---|
| Machine | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64. Printed under "Machine" in section 2 |
| Rust | rustc 1.99.0 (b940084d7 2026-09-28), cargo 1.99.0 |
| SP1 | release `v6.10.0`, commit `d83ed91f96701209613720708f36ffce0e98ed33`; `cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)`; crates `sp1-sdk` (with its feature `profiling`), `sp1-build` and `sp1-zkvm` 6.10.0 from crates.io |
| Guest compiler | the `succinct` toolchain, rustc 1.96.0-dev, target `riscv64im-succinct-zkvm-elf`; `opt-level = 3`, fat LTO, one codegen unit; dependencies as in `crates/guest/Cargo.lock` (`--locked`); `sha2` 0.10.9 patched for SP1's SHA-256 precompiles |
| protoc | libprotoc 29.4 |
| Python | 3.14.7 for the scripts under `model/`; the environment `convert/.venv` of milestone M1 for the set-up |
| Model | GPT-2 124M, Hugging Face repository `openai-community/gpt2` at revision `607a30d783dfa663caf39e06633721c8d4cfcd7e`, converted by `scripts/m1-setup.sh` into the integer weights file `out/gpt2-int.bin`: 128,057,104 bytes, SHA-256 `9143b1e2...500a` (in full in sections 1 and 2). Not tracked |

How to read it:

- **Recorded at two commits of branch `m2-plain-guest-2026-11-22`, each in a fresh clone of this
  repository.** Sections 1 to 4 were recorded at commit `d17e808`
  (`d17e80863d049b2c7d0e49fd3c7a81ff4f63d037`), in the order of the sections, between 02:59 and 03:11 on
  22 Nov 2026 local time. That commit holds every program and script this file runs. Section 5 was
  recorded afterwards in a second fresh clone, at commit `da453ca`
  (`da453ca2d7a1302c478f7417ab0c46ac64f3e180`), between 03:16 and 03:26 the same night. That commit
  added sections 1 to 4 of this file and changed documents; section 5 shows that no program or script
  differs between the two. The split has a reason: `scripts/test-all.sh` runs
  `python3 -I model/m2_guest.py`, which reads this file, so the suite could only be recorded once
  sections 1 to 4 existed. Section 6 is the output of that script on this file with section 5 in it.
- Each clone had no downloaded files, no Python environment and no build output; what a command needed,
  the commands above it made. From outside the clone came the tools of `README.md`, "Set up" (Rust, uv,
  the SP1 toolchain), and the packages already in the caches of cargo and uv, so the times of the first
  runs do not include downloading crates or Python packages. The GPT-2 files were downloaded by the
  command shown.
- Commands are shown as run from the repository root. `<repo>` stands for the repository root and `~` for
  the home directory; that substitution was made with `sed` when the output was saved, and the scripts
  also make it themselves.
- **Cycles** are RISC-V instructions executed, `ecall` included: SP1's
  `ExecutionReport::total_instruction_count()`. **PGU** is SP1's prover gas, `ExecutionReport::gas()`.
  `research/runs/M0-exit-test.md`, section 5, shows what the gas leaves out.
- **Regions.** The `REGION` lines are the totals of SP1's cycle tracker for the regions the guest marks:
  cycles between the two markers of a region, and how often it was entered. `crates/README.md` lists what
  each region covers. `forward` contains the `product-` and `other-` regions.
- Where a command is preceded by `/usr/bin/time -l`, the lines that tool prints are cut down to the wall
  time (`real`, seconds) and the maximum resident set size in bytes, which is that of the largest single
  process the command started. For a run of the guest, the peak memory footprint is kept as well; it
  also counts compressed pages. GB means 10^9 bytes, except in the output of `du`, which counts in powers
  of 1024.
- Output is complete unless the text above a block says how it was trimmed.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in this file printed about its
  own run: cycle counts, PGU, the cycles and entries of a region, opcode and syscall counts, digests,
  the count of attention weights, sizes, wall times, memory. *Derived*: arithmetic on measured figures
  or on the dimensions of the model, done by `model/m2_guest.py`: every count of multiply-adds and of
  nonlinear values, every figure per multiply-add, per value or per byte, every share, the executor
  rates. *Projected*: a derived rate applied to a request that was not run: the request of 512 + 512
  tokens in section 3, and the gas of the weights hash, which takes a rate of the M0 run. *Estimate*:
  the figures of "Estimate of the run" in section 2, which were made before the run from guesses.
- Wall times and memory figures are single runs. The request of 16 + 16 tokens was run with gas
  estimation twice, in sections 2 and 5; section 6 says that cycles and PGU were the same.
- `python3 -I model/m2_guest.py` reads this file. It analyses the first execution with gas estimation,
  which is the one of section 2, so its output starts with the derived figures of section 3, line for
  line, down to the heading `== wall time and largest resident set of every command`, under which
  section 3 has only the one command that the exit test timed itself. From the heading
  `== every execution in the file` on, the output covers every run of this file, and that part is shown
  in section 6. If this file is replaced by a new run, every derived figure follows.

## 1. Set-up

A fresh clone, then the two set-up commands a newcomer needs before the exit test: `protoc` for building
SP1's crates, and the set-up of milestone M1, which makes the Python environment, downloads GPT-2 124M
and converts it into the integer weights file. The SP1 toolchain was already installed, as recorded in
`research/runs/M0-exit-test.md`, section 2. The lines of `/usr/bin/time` are cut down as described above.

```
$ git clone -q <the working copy of this repository> clean
$ cd clean
$ git rev-parse HEAD
d17e80863d049b2c7d0e49fd3c7a81ff4f63d037
$ git status --short | wc -l
       0
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ /usr/bin/time -l scripts/m1-setup.sh

=== 1/3 Python environment convert/.venv (uv sync)
Using CPython 3.14.7 interpreter at: /opt/homebrew/opt/python@3.14/bin/python3.14
Creating virtual environment at: convert/.venv
   Building intgpt2 @ file://<repo>/convert
      Built intgpt2 @ file://<repo>/convert
Prepared 1 package in 591ms
Installed 39 packages in 424ms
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

M1 SET-UP DONE (wall time of this script: 63 s)
       63.30 real         9.51 user         7.15 sys
          2501918720  maximum resident set size
```

- The clone is at commit `d17e808` with nothing changed (`git status --short` prints no line).
- The set-up is the one of milestone M1 and wrote the same weights file: 128,057,104 bytes, with the
  commitment recorded in `tests/expected/gpt2-int.digests.txt` (measured). It took 63.30 s, which includes
  downloading the 548,105,171 bytes of `model.safetensors` and so depends on the connection (measured,
  one run).
- Nothing was installed for this milestone outside the clone. Cargo fetched the crates of `crates/sp1`
  and `crates/guest` into its own cache; what they take on disk inside the clone is in section 4.

## 2. The exit test

`scripts/m2-exit-test.sh`, complete except for the lines of `/usr/bin/time`. It is the first run in the
clone, so it also compiles the native command and, for `crates/sp1`, the SP1 SDK and the guest.

```
$ /usr/bin/time -l scripts/m2-exit-test.sh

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
    Finished `release` profile [optimized] target(s) in 2.41s
$ (cd crates/sp1 && cargo build --release 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')
warning: intgpt2-sp1@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: intgpt2-sp1@0.1.0: intgpt2-guest built at 2026-11-22 03:01:50
    Finished `release` profile [optimized] target(s) in 1m 02s
$ wc -c < crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest
  142704

## Tests first: guest against native on the synthetic models, and the claims the guest must refuse
$ (cd crates/sp1 && cargo test --release 2>&1 | grep -E '^test [a-z_]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked')
test shortest_prompt_and_shortest_reply ... ok
test the_cycle_tracker_accounts_for_the_forward_pass ... ok
test claims_the_guest_must_refuse ... ok
test guest_equals_native_on_every_request_of_the_synthetic_models ... ok
test a_wrong_reply_token_makes_the_guest_fail ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.95s

## The request: 16 prompt tokens of the tracked prompt set, and the integer model's own greedy reply of 16
$ target/release/intgpt2 commit --weights out/gpt2-int.bin
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16 > out/m2/gpt2-16x16.txt
$ grep -v '^#' out/m2/gpt2-16x16.txt
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
prompt 464 26450 1364 262 7022 379 17577 11 290 40124 6204 379 262 6787 351 257
reply 1588 11 2330 6056 13 198 198 1 40 1101 7926 11 314 1101 7926 553
$ cmp out/m2/gpt2-16x16.txt tests/requests/gpt2-16x16.txt && echo 'IDENTICAL: the request made from this weights file is the tracked request'
IDENTICAL: the request made from this weights file is the tracked request

## Estimate of the run, made before the first run from the dimensions and the M0 rates
$ python3 -I model/m2_guest.py --estimate 16 16
== the request of 16 + 16 tokens: counts from the dimensions of GPT-2 124M (derived, model/designs.py)
   positions through the twelve blocks: 32; positions with the output head: 16; attention pairs per head and block: 528
   product 1, query-key-value matrix          679,477,248 multiply-adds   (int8 weight x activation of up to 14 bits)
   product 2, attention scores                  4,866,048 multiply-adds   (query x key, 12 bits each)
   product 3, attention weights x values        4,866,048 multiply-adds   (weight of up to 16 bits x value of 14 bits)
   product 4, attention projection            226,492,416 multiply-adds   (int8 weight x activation of up to 14 bits)
   product 5, first MLP matrix                905,969,664 multiply-adds   (int8 weight x activation of up to 14 bits)
   product 6, second MLP matrix               905,969,664 multiply-adds   (int8 weight x activation of up to 12 bits)
   product 7, output head                     617,558,016 multiply-adds   (int8 weight x activation of up to 14 bits)
   all seven: 3,345,199,104 multiply-adds = 3.345e+09
   nonlinear values, as model/designs.py counts them: 9,213,712 = 8,257,536 per position (258,048 each: LayerNorm at three values an entry, requantised product outputs, GELU, residual additions, quantised product inputs) + 152,064 per attention pair (two each: exponential and normalisation) + 804,112 logits
   not in that count: the embedding, the final LayerNorm and the arg-max comparisons
== estimate for the run of 16 + 16 tokens, made before it (estimate)
   products: 3.345e+09 multiply-adds x 7 instructions = 2.34e+10 cycles. The 7 is the inner loop of the linear products as read in the disassembly of the guest: lb, lw, mul, add, addi, addi, bne; the same count as the plain int8 loop of model/kernels
   hashing the weights file: 128,057,104 bytes x 3.406 cycles per byte (M0 run) = 4.36e+08 cycles
   nonlinear values: 9.214e+06 x 5 to 40 instructions (the guesses of model/designs.py) = 4.6e+07 to 3.7e+08 cycles
   together: 2.39e+10 to 2.42e+10 cycles
   executor time at the rates of the M0 run, 6.1e+07 to 1.0e+08 cycles per second with gas estimation: 3.9 to 6.6 minutes; the two-hour limit of plan/BUILD-PLAN.md is 4.4e+11 cycles at the slower rate
   the request of 512 + 512 tokens at the same 7 instructions: 8.15e+11 cycles for the products alone, 3.7 hours at the slower rate: over the limit, not to be run

## Clause 1: guest output equals native output bit for bit on the 16 + 16 request
$ target/release/intgpt2 request --weights out/gpt2-int.bin --request out/m2/gpt2-16x16.txt 2>&1 | tee out/m2/native.txt
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
request prompt 16 reply 16 logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb values 804112
reply is the greedy reply: yes
attention weights 76032 zero 2581
intgpt2 request: 32 positions, 14 threads, 0.48 s (weights file read before the clock started)
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m2/gpt2-16x16.txt 2>&1 | tee out/m2/guest.txt
guest: exit code 0, 218 bytes of public values
committed: mode 0 commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a semantics intgpt2-v1 prompt 16 tokens reply 16 tokens
committed: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: sha256 of the logits 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
native: attention weights 76032 zero 2581
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
REGION argmax cycles=11257688 calls=1
REGION commit cycles=1516 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=23656659749 calls=1
REGION hash-weights cycles=436195624 calls=1
REGION load-weights cycles=16346456 calls=1
REGION logits-digest cycles=27251081 calls=1
REGION other-after-1-attn cycles=30046346 calls=36
REGION other-after-2-scores cycles=3180102 calls=432
REGION other-after-3-mix cycles=10549560 calls=432
REGION other-after-4-proj cycles=24715893 calls=36
REGION other-after-5-fc cycles=65134474 calls=36
REGION other-after-6-mlp-proj cycles=24651083 calls=36
REGION other-after-7-head cycles=10454360 calls=1
REGION other-embedding cycles=2080772 calls=3
REGION product-1-attn cycles=4765192620 calls=36
REGION product-2-scores cycles=49677840 calls=432
REGION product-3-mix cycles=53285218 calls=432
REGION product-4-proj cycles=1588400556 calls=36
REGION product-5-fc cycles=6353588652 calls=36
REGION product-6-mlp-proj cycles=6344741292 calls=36
REGION product-7-head cycles=4330947411 calls=1
OPCODE ADDI 6775038821
OPCODE ADD 3393088800
OPCODE LW 3372088013
OPCODE BNE 3351464513
OPCODE MUL 3350708097
OPCODE LB 3335491584
OPCODE OR 103181001
OPCODE SRL 83700773
OPCODE AND 81649808
OPCODE SLL 71592370
OPCODE SD 56645709
OPCODE SW 30309627
OPCODE LD 26856116
OPCODE SRLW 16611022
OPCODE LWU 16410032
OPCODE BEQ 13200535
OPCODE BLTU 13176486
OPCODE BLT 10003284
OPCODE SRA 8993312
OPCODE LBU 6139479
OPCODE JAL 5433701
OPCODE BGE 4431301
OPCODE SUB 4287642
OPCODE ECALL 4106389
OPCODE LUI 3243653
OPCODE BGEU 3233820
OPCODE SB 3217200
OPCODE XOR 2105426
OPCODE ADDW 855302
OPCODE SLLW 401986
OPCODE AUIPC 44959
OPCODE JALR 44515
OPCODE SLTU 30211
OPCODE MULHU 8162
OPCODE DIV 6176
OPCODE DIVU 2233
OPCODE SUBW 1552
OPCODE REMU 615
OPCODE SLT 3
SYSCALL SHA_COMPRESS 2051155
SYSCALL SHA_EXTEND 2051155
RESULT execute mode=plain prompt=16 reply=16 weights_bytes=128057104 cycles=24147804228 gas=23056097599 wall_s=245.120 checks_passed=3
      245.79 real       471.11 user        10.54 sys
          4809539584  maximum resident set size
          5302571472  peak memory footprint
IDENTICAL: the digest of the logits the guest committed is the digest the native command printed: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
ACCEPTED: the guest ran to its end, so every reply token is the top token of the logits before it; the native command says the same
```

What the block shows, clause by clause:

- **Tests first.** Before the real model, the five tests of `crates/sp1/tests/guest.rs` ran the guest on
  the three synthetic models of `tests/fixtures/`: every request accepted with the digest of the logits
  equal to the native one; a prompt of one token and a reply of one token; a wrong reply token at the
  first, a middle and the last position refused; another commitment, a changed weight byte, another
  semantics identifier, mode checked, a token id outside the vocabulary, too many positions and bytes
  that are not a claim refused; and the regions of the cycle tracker accounting for the forward pass.
- **The request** is made from the weights file by the native command: the first 16 token ids of prompt
  `p01` and the integer model's own greedy reply of 16 tokens. It is byte for byte the tracked
  `tests/requests/gpt2-16x16.txt`.
- **The estimate** was made before the guest was first run on GPT-2: 2.39 x 10^10 to 2.42 x 10^10 cycles
  and 3.9 to 6.6 minutes. It is printed by a script, so it prints the same now.
- **Clause 1.** The native command, which runs the forward pass in one call on 14 threads with the output
  head at every position, prints the digest `83a80919...1ecb` for the 804,112 logits at the reply
  positions and says that the reply is the greedy reply. The guest, which makes three calls on one thread
  and evaluates the head only at those positions, exits with code 0, commits the claim it was given and
  commits the same digest. The script compares the two printed digests itself (`IDENTICAL`). The digest
  the guest commits is a test aid; it is not part of the claim of `specs/SPEC-0001-claim.md`.
- **Clause 2.** The `RESULT` line: 24,147,804,228 cycles and 23,056,097,599 PGU (measured). The guest
  run took 245.120 s by the program's own clock and 245.79 s for the whole command, with a largest
  resident set of 4,809,539,584 bytes and a peak memory footprint of 5,302,571,472 bytes (measured, one
  run).
- The opcode counts add up to the cycle count; `model/m2_guest.py` checks that before it prints
  anything. `SHA_COMPRESS` and `SHA_EXTEND` were each called 2,051,155 times: the hashing went through
  SP1's precompiles.
- The script's last two lines, `316.27 real` and the resident set, belong to the whole script, which
  took 316 s by its own count: 1m 02s of it was the first build of `crates/sp1`.

## 3. The derived figures of the exit test

The rest of the same output: what `model/m2_guest.py` derives from the lines of section 2. Clause 3 is
under the heading `== against the kernels of docs/01-baseline.md`.

```
## Clauses 2 and 3: the cycle count, and the instructions per multiply-add against docs/01 (derived from the lines above)
$ python3 -I model/m2_guest.py <log of this run>
== the request of 16 + 16 tokens: counts from the dimensions of GPT-2 124M (derived, model/designs.py)
   positions through the twelve blocks: 32; positions with the output head: 16; attention pairs per head and block: 528
   product 1, query-key-value matrix          679,477,248 multiply-adds   (int8 weight x activation of up to 14 bits)
   product 2, attention scores                  4,866,048 multiply-adds   (query x key, 12 bits each)
   product 3, attention weights x values        4,866,048 multiply-adds   (weight of up to 16 bits x value of 14 bits)
   product 4, attention projection            226,492,416 multiply-adds   (int8 weight x activation of up to 14 bits)
   product 5, first MLP matrix                905,969,664 multiply-adds   (int8 weight x activation of up to 14 bits)
   product 6, second MLP matrix               905,969,664 multiply-adds   (int8 weight x activation of up to 12 bits)
   product 7, output head                     617,558,016 multiply-adds   (int8 weight x activation of up to 14 bits)
   all seven: 3,345,199,104 multiply-adds = 3.345e+09
   nonlinear values, as model/designs.py counts them: 9,213,712 = 8,257,536 per position (258,048 each: LayerNorm at three values an entry, requantised product outputs, GELU, residual additions, quantised product inputs) + 152,064 per attention pair (two each: exponential and normalisation) + 804,112 logits
   not in that count: the embedding, the final LayerNorm and the arg-max comparisons
== the run (measured): 24,147,804,228 cycles, 23,056,097,599 PGU; prompt 16, reply 16, weights file 128,057,104 bytes, 3 checks against the native forward pass passed
   PGU per cycle of the whole run: 0.955 (derived)
   hashing the weights file is 436,195,624 of those cycles (measured) and, at the 12.685 PGU per byte of the M0 run, 1.624e+09 PGU (projected): 1.8 % of the cycles and 7.0 % of the PGU. Without it: 0.904 PGU per cycle (derived)
   the estimate made before the run was 2.39e+10 to 2.42e+10 cycles and 3.9 to 6.6 minutes (estimate); the run is inside the range of cycles and its execute call took 4.1 minutes
== cycles inside the matrix products (measured: SP1's cycle tracker) and per multiply-add (derived)
   #  product                     calls          cycles   multiply-adds  cycles per multiply-add
   1  query-key-value matrix         36   4,765,192,620     679,477,248                    7.013
   2  attention scores              432      49,677,840       4,866,048                   10.209
   3  attention weights x values    432      53,285,218       4,866,048                   10.950
   4  attention projection           36   1,588,400,556     226,492,416                    7.013
   5  first MLP matrix               36   6,353,588,652     905,969,664                    7.013
   6  second MLP matrix              36   6,344,741,292     905,969,664                    7.003
   7  output head                     1   4,330,947,411     617,558,016                    7.013
   products with an int8 matrix (1, 4, 5, 6, 7) together: 23,382,870,531 cycles over 3,335,467,008 multiply-adds = 7.010 cycles per multiply-add
   the two attention products (2, 3) together: 102,963,058 cycles, 0.43 % of the run
   all seven: 23,485,833,589 cycles over 3,345,199,104 multiply-adds = 7.021 cycles per multiply-add; 97.26 % of the run
   the whole run: 24,147,804,228 cycles over 3,345,199,104 multiply-adds = 7.219 cycles per multiply-add
   each region includes the instructions between its two markers that are not the product: an empty region has 6 cycles (measured), so the 1009 product calls hold about 6,054 such cycles, 0.00003 % of the product cycles (derived)
   product 3 skips a weight that is zero: 2,581 of 76,032 attention weights were zero (measured, native run), so it executed 4,700,864 of its 4,866,048 multiply-adds = 96.61 %; per executed multiply-add 11.335 cycles (derived)
== instructions of the whole run by opcode (measured), per multiply-add of the request (derived)
   ADDI 2.025, ADD 1.014, LW 1.008, BNE 1.002, MUL 1.002, LB 0.997, OR 0.031, SRL 0.025, AND 0.024, SLL 0.021, SD 0.017, SW 0.009, LD 0.008
   13 opcodes shown; the others together 0.035; all 7.219
   MUL 3,350,708,097 = 1.0016 per multiply-add; LB 3,335,491,584 = 1.0000 per multiply-add of the products with an int8 matrix; LB + LW 2.005 per multiply-add
== against the kernels of docs/01-baseline.md, section 2.2 (static counts of model/kernels: int8 weights x int8 activations, inner loop only)
   docs/01: plain loop as compiled 7.000, hand-unrolled by 8 4.875, packed three per 64-bit word 1.625 instructions per multiply-add
   this run, products with an int8 matrix: 7.010 cycles per multiply-add (derived from the measured cycles), +0.010 against the plain loop, 1.44 times the unrolled one
   what differs: (1) operands. docs/01 multiplies two int8 values read with two lb; here the weight is an int8 read with lb and the activation has up to 14 bits (12 for product 6) and is held in a 32-bit word read with lw. (2) what is counted. docs/01 counts the inner loop of a kernel compiled on its own; this is every executed instruction of the product calls in the guest, with the work per row and per call. (3) the compiler. docs/01 is rustc 1.99.0 for riscv64imac-unknown-none-elf; the guest is built by the Succinct toolchain for riscv64im-succinct-zkvm-elf. The loop was not unrolled by hand in the guest, so the 4.875 has no measured counterpart here
   the packed kernel does not carry over as written: it keeps sums of offset products in a 21-bit field (below 2,097,152), and one offset product of an int8 weight and a 14-bit activation can reach 255 x 32,766 = 8,355,330 (derived); a packed layout for these operands was not looked for
== the inner loop in SP1's own cost table (derived: main-trace columns and constraints per row, prover gas = (3 x cells + constraints) / 191; the table at commit d83ed91)
   the guest's loop: lb, lw, mul, add, addi, addi, bne: 311 cells and 221 constraints per multiply-add = 6.042 PGU, 0.863 per instruction
   the plain int8 loop of docs/01: lb, lb, mul, addw, addi, addi, bne: 317 cells and 225 constraints per multiply-add = 6.157 PGU, 0.880 per instruction
   a 32-bit load is 44 columns and a byte load 47, so the wider activations do not make the row wider. The run without the weights hash reported 0.904 PGU per cycle (above); the table has no memory rows for words first touched in a chunk and no rows for the code outside the loop
== where the cycles of the run go (regions measured; shares and differences derived)
   the seven matrix products                                   23,485,833,589   97.259 %
   SHA-256 of the weights file                                    436,195,624    1.806 %   3.406 cycles per byte; the M0 rate, 3.406, projected 4.362e+08
   loading the weights file: validity rules, int32 arrays          16,346,456    0.068 %
   forward pass outside the products                              170,826,160    0.707 %
      embedding, first LayerNorm, quantise                          2,080,772    0.009 %   (entered 3 times)
      requantise queries, keys and values; clamp                   30,046,346    0.124 %   (entered 36 times)
      requantise scores, exp table, normalise (softmax)             3,180,102    0.013 %   (entered 432 times)
      collect the heads; quantise the attention output             10,549,560    0.044 %   (entered 432 times)
      requantise, residual add, LayerNorm, quantise                24,715,893    0.102 %   (entered 36 times)
      requantise, GELU table, quantise                             65,134,474    0.270 %   (entered 36 times)
      requantise, residual add, next LayerNorm, quantise           24,651,083    0.102 %   (entered 36 times)
      requantise the logits                                        10,454,360    0.043 %   (entered 1 times)
      between the markers of neighbouring regions                      13,570    0.000 %
   arg-max at the reply positions                                  11,257,688    0.047 %
   test aid: SHA-256 of the logits                                 27,251,081    0.113 %   8.472 cycles per byte
   committing the public values                                         1,516    0.000 %
   everything else: start-up, reading the input, exit                  92,114    0.000 %
   SHA-256 compressions: 2,051,155 (measured); the padded weights file and the padded logits are 2,051,151 blocks, which leaves 4 for the hash of the public values that every SP1 program makes at exit (derived)
== a first figure for open question Q1: cycles outside products, hashing and loading, per nonlinear value
   24,147,804,228 - 23,485,833,589 (products) - 436,195,624 (weights hash) - 27,251,081 (hash of the logits, a test aid) - 16,346,456 (loading) = 182,177,478 cycles
   over 9,213,712 nonlinear values (the count of model/designs.py, defined above) = 19.77 cycles per nonlinear value (derived)
   model/designs.py assumes 5, 10, 40 instructions per nonlinear value and is unchanged: this figure is from a request with 528 attention pairs per head, where the values per pair are 1.7 % of the count; at 512 + 512 tokens they are 34.3 %. Milestone M3 measures it for the checked guest
   stretches whose cost grows per position: 157,178,128 cycles over 8,257,536 values counted per position = 19.03 cycles per value (derived)
   stretches whose cost grows per attention pair: 3,180,102 cycles over 152,064 values counted per attention pair = 20.91 cycles per value (derived)
   stretches whose cost grows per logit: 21,712,048 cycles (with the arg-max) over 804,112 values counted per logit = 27.00 cycles per value (derived)
== the request of 512 + 512 tokens in the plain guest (projected from this run; not run)
   products: each kind at its measured cycles per multiply-add x its multiply-adds at 512 + 512 (1.164e+11 in all) = 8.506e+11 cycles
   forward pass outside the products: stretches that grow with the positions x 32, the softmax stretch x 993.9 (attention pairs), the logits x 32 = 8.526e+09 cycles; arg-max 3.602e+08
   weights hash 4.362e+08 and loading 1.635e+07, as measured: the same file
   total: 8.599e+11 cycles (projected), without the test aid; hashing the logits would add 8.72e+08
   model/designs.py estimates 5.67e+11 cycles for design 1 on this request: 4.875 instructions per multiply-add (the unrolled int8 kernel) and nothing else. The projection is 1.52 times that estimate; 98.9% of it is the products
   assumptions: the cycles per multiply-add of a kind do not depend on the length of the request; the share of attention weights that are zero stays what it was here; the softmax stretch grows with the attention pairs alone
   for design 2, where the products are checked and this part stays as it is: the forward pass outside the products and the arg-max project to 8.89e+09 cycles, 20.1 per nonlinear value of that request (441,115,136). In the design 2 estimate of model/designs.py that would give 1.72e+10 cycles, between its 1.28e+10 at 10 and 2.60e+10 at 40 instructions per value (projected; model/designs.py is unchanged, milestone M3 measures the checked guest)
   at SP1's published 7.83 M cycles per second per GPU (asserted; Ethereum blocks, not this workload): 30.5 GPU-hours (projected), beside 20.1 GPU-hours for the estimate
== wall time, executor rate and memory (measured, one run; rates and GB derived; 1 GB = 10^9 bytes)
   the execute call: 245.1 s for 24,147,804,228 cycles = 9.851e+07 cycles per second with gas estimation; the M0 runs had 6.10e+07 to 1.02e+08
   the projected 8.60e+11 cycles at this rate: 2.4 hours in the executor (projected); the limit for a local run is two hours, so the request of 512 + 512 tokens was not run
   largest resident set of the command: 4,809,539,584 bytes = 4.81 GB
   peak memory footprint of the command: 5,302,571,472 bytes = 5.30 GB
   wall time of the whole command, with the native reference and reading the files: 245.79 s
== wall time and largest resident set of every command shown under /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
    245.79 s  4,809,539,584 bytes =  4.81 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...

wall time of this script: 316 s

M2 EXIT TEST PASSED
      316.27 real       992.27 user        44.71 sys
          4809539584  maximum resident set size
```

The same in tables. Every figure is in the block above.

| The request of 16 + 16 tokens | | Grade |
|---|---|---|
| Cycles | 24,147,804,228 | measured |
| Prover gas | 23,056,097,599 PGU; 0.955 per cycle | measured; the ratio derived |
| Multiply-adds of the seven kinds of matrix product | 3,345,199,104 | derived from the dimensions |
| Cycles inside the matrix products | 23,485,833,589, 97.26 % of the run | measured; the share derived |
| Cycles per multiply-add: products of an int8 matrix with activations | 7.010 | derived |
| Cycles per multiply-add: all seven kinds | 7.021 | derived |
| Cycles per multiply-add: the whole run | 7.219 | derived |
| Nonlinear values, as `model/designs.py` counts them | 9,213,712 | derived from the dimensions |
| Cycles outside products, hashing and loading, per nonlinear value | 19.77 | derived |

| Kind of product | Cycles (measured) | Multiply-adds (derived) | Cycles per multiply-add (derived) |
|---|---|---|---|
| 1. query-key-value matrix | 4,765,192,620 | 679,477,248 | 7.013 |
| 2. attention scores | 49,677,840 | 4,866,048 | 10.209 |
| 3. attention weights times values | 53,285,218 | 4,866,048 | 10.950; 11.335 per executed multiply-add, because 2,581 of the 76,032 attention weights were zero and are skipped |
| 4. attention projection | 1,588,400,556 | 226,492,416 | 7.013 |
| 5. first MLP matrix | 6,353,588,652 | 905,969,664 | 7.013 |
| 6. second MLP matrix | 6,344,741,292 | 905,969,664 | 7.003 |
| 7. output head | 4,330,947,411 | 617,558,016 | 7.013 |

| Where the cycles go | Cycles (measured) | Share (derived) |
|---|---|---|
| the seven kinds of matrix product | 23,485,833,589 | 97.259 % |
| SHA-256 of the weights file | 436,195,624 | 1.806 % |
| loading the weights file | 16,346,456 | 0.068 % |
| forward pass outside the products | 170,826,160 (derived: the region `forward` minus the products) | 0.707 % |
| arg-max at the reply positions | 11,257,688 | 0.047 % |
| SHA-256 of the logits, a test aid | 27,251,081 | 0.113 % |
| committing the public values | 1,516 | 0.000 % |
| start-up, reading the input, exit | 92,114 (derived: what is left) | 0.000 % |

**Clause 3: against `docs/01-baseline.md`.** That document counts the inner loops of three int8 kernels in
compiler output: 7.000 instructions per multiply-accumulate for the plain loop as compiled, 4.875 for a
loop unrolled by hand, 1.625 for a packed kernel. The guest took 7.010 cycles per multiply-add in the
products of an int8 matrix with activations (derived). Its inner loop is the plain loop with one byte
load replaced by a 32-bit load: `lb, lw, mul, add, addi, addi, bne`; the opcode counts of the whole run
per multiply-add are ADDI 2.025, ADD 1.014, LW 1.008, BNE 1.002, MUL 1.002 and LB 0.997 (derived). The
two figures do not measure the same thing, and neither is presented as the other:

| | `docs/01-baseline.md` | This run |
|---|---|---|
| Operands | int8 weight x int8 activation | int8 weight x activation of up to 14 bits (12 for one matrix), held in a 32-bit word |
| What is counted | the inner loop of a kernel compiled on its own, counted in assembly | every executed instruction of the product calls, with the work per row and per call |
| Compiler and target | rustc 1.99.0, `riscv64imac-unknown-none-elf` | the Succinct toolchain, rustc 1.96.0-dev, `riscv64im-succinct-zkvm-elf` |
| Unrolled by hand | one of the three kernels, 4.875 | not built: no measured counterpart |
| Packed | one of the three kernels, 1.625 | does not carry over as written: one offset product can reach 8,355,330, above the 2,097,152 of a 21-bit field (derived) |

**The request of 512 + 512 tokens** was not run. Projected from this run it is 8.60 x 10^11 cycles (the
block prints 8.599e+11), 1.52 times the 5.67 x 10^11 that `model/designs.py` estimates for design 1 with
the unrolled int8 kernel, and 2.4 hours in the executor at the rate of this run (projected).

## 4. More runs: shorter requests, and gas estimation off

Not part of the exit test. `scripts/m2-extra-runs.sh` runs two shorter requests, to see whether the
executor's memory depends on the length of a run, and the request of the exit test once more with gas
estimation off. It prints the lines that carry figures.

```
$ scripts/m2-extra-runs.sh
    Finished `release` profile [optimized] target(s) in 0.03s
    Finished `release` profile [optimized] target(s) in 0.48s

## Shorter requests, gas estimation on: 1 + 1 and 4 + 4 tokens of prompt p01, each with the model's own greedy reply
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 1 --new 1 > out/m2/gpt2-1x1.txt
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m2/gpt2-1x1.txt
guest: exit code 0, 98 bytes of public values
check: public values are the claim as given: 66 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 1 tokens
check: sha256 of the logits equals native: 6c59eb279083bb1a3e34c66a3fbdc2919e030a506f96083702bd20a75ec2d43f
RESULT execute mode=plain prompt=1 reply=1 weights_bytes=128057104 cycles=1928693396 gas=3194843749 wall_s=25.288 checks_passed=3
       25.72 real        43.84 user         1.63 sys
          5131370496  maximum resident set size
          4850913576  peak memory footprint
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 4 --new 4 > out/m2/gpt2-4x4.txt
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m2/gpt2-4x4.txt
guest: exit code 0, 122 bytes of public values
check: public values are the claim as given: 90 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 4 tokens
check: sha256 of the logits equals native: e4810f2e485151f6e77313591f62e5748f0f51e0d7a1b4d4c2d6d740148b8f2c
RESULT execute mode=plain prompt=4 reply=4 weights_bytes=128057104 cycles=6358752199 gas=7247156180 wall_s=70.761 checks_passed=3
       70.99 real       129.28 user         3.04 sys
          5137301504  maximum resident set size
          4858892512  peak memory footprint

## The request of the exit test with gas estimation off (bare executor; no cycle count is reported in this mode)
$ target/release/intgpt2 make-request --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --id p01 --prompt 16 --new 16 > out/m2/gpt2-16x16.txt
$ crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m2/gpt2-16x16.txt --no-gas
guest: exit code 0, 218 bytes of public values
check: public values are the claim as given: 186 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: sha256 of the logits equals native: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
RESULT execute mode=plain prompt=16 reply=16 weights_bytes=128057104 gas=off wall_s=235.146 checks_passed=3
      235.42 real       235.15 user         0.40 sys
           859455488  maximum resident set size
           685016120  peak memory footprint

wall time of this script: 334 s
```

- **Memory does not grow with the length of the run.** With gas estimation on, the peak memory footprint
  was 4,850,913,576 bytes for 1,928,693,396 cycles, 4,858,892,512 bytes for 6,358,752,199 cycles and
  5,302,571,472 bytes for the 24,147,804,228 cycles of section 2 (measured, one run each). The M0
  transcript had left open whether the footprint levels off on long runs; over this range it does.
- **Gas estimation off** leaves the wall time almost where it was, 235.146 s against 245.120 s, and
  takes far less memory: a peak footprint of 685,016,120 bytes (measured, one run). A run without gas
  estimation reports no cycle count.
- The digests of the logits of the two shorter requests were compared with the native ones by the
  command itself (`check:` lines).

What the build of this milestone takes on disk in the clone, after the runs above, and the guest's ELF:

```
$ du -sh crates/sp1/target crates/guest/target target out/m2
1.4G	crates/sp1/target
188M	crates/guest/target
 20M	target
 20K	out/m2
$ ls -l crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest | awk '{print $5, "bytes"}'
142704 bytes
$ shasum -a 256 crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest | cut -d' ' -f1
3bf7373f8114f9af753d9eda9e0f1eba34978c701db0497a393da3f169c229e6
```

`du` counts in powers of 1024. `crates/sp1/target` is the SP1 SDK compiled for the host, `crates/guest/target`
the guest compiled for RISC-V, `target` the native crates. All three are ignored by git.

## 5. The whole test suite: run times, memory, disk

Recorded in a second fresh clone, at commit `da453ca` (`da453ca2d7a1302c478f7417ab0c46ac64f3e180`). That commit differs from
`d17e808`, where sections 1 to 4 were recorded, in documents only: the first block counts the changed
files that are not Markdown files and prints 0. The runs are trimmed to the step headings, cargo's
`Finished` lines, the lines that report passed tests, the scripts' own last lines, the guest run of the
M2 exit test with its time and memory lines, and the two lines of `/usr/bin/time` for the whole run.
Cargo's compile lines, the tests' names and the output of the M0 and M1 exit tests are left out; those
two are recorded in `research/runs/M0-exit-test.md` and `research/runs/M1-exit-test.md`. One run of the M0
exit test is kept, its hash-and-sum over 100 MB, because it is the largest process of the suite.

The quick tests first, as the first run in the clone, after `scripts/m1-setup.sh --env-only`, which makes
the Python environment with NumPy alone. This run compiles everything, the SP1 SDK twice: for `spike/m0`
and for `crates/sp1`.

```
$ git clone -q <the working copy of this repository> clean
$ cd clean
$ git rev-parse HEAD
da453ca2d7a1302c478f7417ab0c46ac64f3e180
$ git diff --name-only d17e808 HEAD | grep -c -v '\.md$'
0
$ git status --short | wc -l
       0
$ scripts/install-protoc.sh
installed: .tools/protoc-29.4 (libprotoc 29.4)
$ scripts/m1-setup.sh --env-only
python 3.14.7 numpy 2.5.5
 24M	convert/.venv
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/11 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py)
ok
=== 2/11 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.29s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/11 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.36s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
=== 4/11 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 58.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.80s
=== 5/11 integer GPT-2, NumPy: primitives against the test vectors, synthetic models against plain integers (convert/tests)
Ran 21 tests in 3.145s
OK
=== 6/11 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding and the native reference of a request (crates/model, claim, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.52s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.46s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
    Finished `release` profile [optimized] target(s) in 2.90s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/11 crates/model has no floating point and compiles for SP1's guest target
no f32 or f64 in crates/model/src
    Finished `release` profile [optimized] target(s) in 0.23s
=== 8/11 the guest in SP1's executor equals the native forward pass on the synthetic models; claims it must refuse (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 57.95s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.95s
=== 9/11 full-size M0 exit test: skipped (--quick)
=== 10/11 M1 exit test on GPT-2 124M: skipped (--quick)
=== 11/11 M2 exit test, GPT-2 124M in the guest: skipped (--quick)
wall time of this script: 135 s
ALL TESTS PASSED
      135.51 real      1089.89 user        73.52 sys
          2141143040  maximum resident set size
```

Then the full set-up (its last lines are shown; it is the set-up of section 1) and the whole suite. Step
9 is the M0 exit test, step 10 the M1 exit test, step 11 the M2 exit test.

```
$ scripts/m1-setup.sh
the commitment equals the one recorded in tests/expected/gpt2-int.digests.txt

=== what is on disk now (du counts in powers of 1024)
780M	convert/.venv
532M	attachments/raw/gpt2
 128057104 out/gpt2-int.bin
uv keeps the packages it downloaded in its own cache, outside this checkout (uv cache dir).

M1 SET-UP DONE (wall time of this script: 63 s)
$ /usr/bin/time -l scripts/test-all.sh
=== 1/11 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py)
ok
=== 2/11 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/11 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.11s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/11 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.43s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
=== 5/11 integer GPT-2, NumPy: primitives against the test vectors, synthetic models against plain integers (convert/tests)
Ran 21 tests in 2.300s
OK
=== 6/11 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding and the native reference of a request (crates/model, claim, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.17s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    Finished `release` profile [optimized] target(s) in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/11 crates/model has no floating point and compiles for SP1's guest target
no f32 or f64 in crates/model/src
    Finished `release` profile [optimized] target(s) in 0.00s
=== 8/11 the guest in SP1's executor equals the native forward pass on the synthetic models; claims it must refuse (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 0.32s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.89s
=== 9/11 full-size M0 exit test (scripts/m0-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.15s
$ <repo>/spike/m0/target/release/m0 io both 100000000
RESULT io mode=both bytes=100000000 cycles=740627505 gas=1691151270 wall_s=9.023 cycles_per_s=8.209e7 peak_rss_mb=5677 checks_passed=3
          5676564480  maximum resident set size
          9854525072  peak memory footprint
wall time of this script: 38 s
M0 EXIT TEST PASSED
=== 10/11 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.04s
Ran 5 tests in 2.305s
OK
wall time of this script: 119 s
M1 EXIT TEST PASSED
=== 11/11 M2 exit test, GPT-2 124M in the guest (scripts/m2-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.00s
    Finished `release` profile [optimized] target(s) in 0.48s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.92s
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-int.bin --request out/m2/gpt2-16x16.txt 2>&1 | tee out/m2/guest.txt
RESULT execute mode=plain prompt=16 reply=16 weights_bytes=128057104 cycles=24147804228 gas=23056097599 wall_s=244.695 checks_passed=3
      245.37 real       471.14 user        10.75 sys
          4738596864  maximum resident set size
          5122527600  peak memory footprint
IDENTICAL: the digest of the logits the guest committed is the digest the native command printed: 83a809197a1aa9b53b0a779e10504750336afa8109b75e56a03f1a4c33fd1ecb
ACCEPTED: the guest ran to its end, so every reply token is the top token of the logits before it; the native command says the same
wall time of this script: 249 s
M2 EXIT TEST PASSED
wall time of this script: 412 s
ALL TESTS PASSED
      412.44 real       665.89 user        31.75 sys
          5676564480  maximum resident set size
```

The quick tests once more, with everything built:

```
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/11 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py)
ok
=== 2/11 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.03s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/11 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.10s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/11 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.41s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.77s
=== 5/11 integer GPT-2, NumPy: primitives against the test vectors, synthetic models against plain integers (convert/tests)
Ran 21 tests in 2.304s
OK
=== 6/11 integer GPT-2, Rust: the same vectors and synthetic models, the claim encoding and the native reference of a request (crates/model, claim, host), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.54s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
    Finished `release` profile [optimized] target(s) in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/11 crates/model has no floating point and compiles for SP1's guest target
no f32 or f64 in crates/model/src
    Finished `release` profile [optimized] target(s) in 0.00s
=== 8/11 the guest in SP1's executor equals the native forward pass on the synthetic models; claims it must refuse (crates/sp1, crates/guest)
    Finished `release` profile [optimized] target(s) in 0.32s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.88s
=== 9/11 full-size M0 exit test: skipped (--quick)
=== 10/11 M1 exit test on GPT-2 124M: skipped (--quick)
=== 11/11 M2 exit test, GPT-2 124M in the guest: skipped (--quick)
wall time of this script: 7 s
ALL TESTS PASSED
        7.26 real         9.60 user         1.30 sys
           771145728  maximum resident set size
```

What is on disk in the clone afterwards, the guest's ELF, and one line of `model/m1_products.py`:

```
$ du -sh crates/sp1/target crates/guest/target target spike/m0/target convert/.venv attachments/raw/gpt2 out
1.4G	crates/sp1/target
188M	crates/guest/target
 91M	target
1.4G	spike/m0/target
815M	convert/.venv
532M	attachments/raw/gpt2
244M	out
$ ls -l crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest | awk '{print $5, "bytes"}'
142704 bytes
$ strings crates/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/intgpt2-guest | grep -c "$PWD"
4
$ python3 -I model/m1_products.py | grep 'hashing it'
   hashing it with SHA-256 in the guest, at the per-byte rates derived from the M0 run: 4.36e+08 cycles and 1.62e+09 PGU (projected), against 4.23e+08 and 1.58e+09 for the assumed size (model/m0_sp1.py)
$ git status --short | wc -l
       0
```

- **Run times** (measured, one run each). The quick tests as the first run in a fresh clone: 135.51 s, in
  which cargo reports 58.00 s and 57.95 s for the two builds that hold the SP1 SDK (steps 4 and 8). The
  whole suite, once built: 412.44 s, in which the M0 exit test printed 38 s for itself, the M1 exit test
  119 s and the M2 exit test 249 s. The quick tests once built: 7.26 s.
- **`--quick` skips** steps 9 to 11: the full-size M0 runs, and the M1 and M2 exit tests, which need the
  GPT-2 download. It keeps every test on the synthetic models, the guest's included (step 8).
- **Memory.** The largest resident set of a single process was 2,141,143,040 bytes in the first quick
  run, 5,676,564,480 bytes in the whole suite and 771,145,728 bytes in the quick run once built
  (measured). In the whole suite that process is the M0 exit test's hash-and-sum over 100 MB, shown in
  the block with the same figure; its peak memory footprint here was 9,854,525,072 bytes, more than in
  any run of `research/runs/M0-exit-test.md`, whose largest was 9,238,830,280 bytes. The guest run of the
  M2 exit test had 4,738,596,864 bytes resident and a peak memory footprint of 5,122,527,600 bytes.
- **The request of 16 + 16 tokens a second time.** Inside the suite the guest run reported the same
  24,147,804,228 cycles and 23,056,097,599 PGU as in section 2, and took 244.695 s against 245.120 s
  (measured).
- **Disk** (`du`, powers of 1024). This milestone adds `crates/sp1/target`, 1.4G, and
  `crates/guest/target`, 188M, to a checkout that has run everything; `spike/m0/target`, the build of
  milestone M0, is 1.4G as well. All are ignored by git. Nothing was installed outside the clone for
  this milestone; cargo keeps the crates it fetched in its own cache, whose size was not measured.
- **The guest's ELF** is 142,704 bytes in this clone and holds four strings with the path of the clone
  (`strings` and `grep -c` above; the path is replaced by `<repo>` in what is shown). A guest built in
  another folder therefore differs. That did not change a cycle count in any recorded run.
- The last command of the block shows the line of `model/m1_products.py` whose PGU figure was corrected
  in this milestone (1.62e+09, where the M1 recording had 1.63e+09; `research/log.md`).
- `git status --short` prints no line at the end: the runs change no tracked file.

## 6. Every run of this file, and the timed commands

The part of the output of `python3 -I model/m2_guest.py` that covers more than the run of section 2: every
execution of the guest in this file, in order, and every command shown under `/usr/bin/time -l`. It is the
script run on this file itself, so it was added after section 5 and then checked again in a fresh clone
of the commit that holds it (`research/log.md`).

```
$ python3 -I model/m2_guest.py | sed -n '/^== every execution in the file/,$p'
== every execution in the file, in order (measured; rates and GB derived): 5
   16 + 16 tokens, gas estimation on : 24,147,804,228 cycles, 23,056,097,599 PGU,   245.1 s, 9.85e+07 cycles/s, 4.81 GB resident, 5.30 GB footprint
    1 + 1  tokens, gas estimation on :  1,928,693,396 cycles,  3,194,843,749 PGU,    25.3 s, 7.63e+07 cycles/s, 5.13 GB resident, 4.85 GB footprint
    4 + 4  tokens, gas estimation on :  6,358,752,199 cycles,  7,247,156,180 PGU,    70.8 s, 8.99e+07 cycles/s, 5.14 GB resident, 4.86 GB footprint
   16 + 16 tokens, gas estimation off: no cycle count,                               235.1 s, 1.03e+08 cycles/s taking the cycle count of the run with gas estimation, 0.86 GB resident, 0.69 GB footprint
   16 + 16 tokens, gas estimation on : 24,147,804,228 cycles, 23,056,097,599 PGU,   244.7 s, 9.87e+07 cycles/s, 4.74 GB resident, 5.12 GB footprint
   the 2 executions of 16 + 16 tokens with gas estimation: cycles and PGU the same in each
   peak memory footprint over the 4 executions with gas estimation that have one: 4.85 to 5.30 GB, for runs of 1.9e+09 to 2.4e+10 cycles
== wall time and largest resident set of every command shown under /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
     63.30 s  2,501,918,720 bytes =  2.50 GB  scripts/m1-setup.sh
    316.27 s  4,809,539,584 bytes =  4.81 GB  scripts/m2-exit-test.sh
    245.79 s  4,809,539,584 bytes =  4.81 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
    135.51 s  2,141,143,040 bytes =  2.14 GB  scripts/test-all.sh --quick
    412.44 s  5,676,564,480 bytes =  5.68 GB  scripts/test-all.sh
    245.37 s  4,738,596,864 bytes =  4.74 GB  crates/sp1/target/release/intgpt2-sp1 execute --weights out/gpt2-in...
      7.26 s    771,145,728 bytes =  0.77 GB  scripts/test-all.sh --quick
```

- The request of 16 + 16 tokens was executed with gas estimation twice, in two clones. Cycles and PGU
  were the same; the wall time was 245.1 s and 244.7 s; the peak memory footprint 5.30 GB and 5.12 GB.
- Over the four executions with gas estimation the peak memory footprint was 4.85 to 5.30 GB, for runs
  of 1.9 x 10^9 to 2.4 x 10^10 cycles.
- The rate without gas estimation, 1.03 x 10^8 cycles per second, is derived: the cycle count of a run
  with gas estimation over the wall time of the run without. A run without gas estimation reports no
  cycle count.
- The last block lists each timed command once. The guest run appears twice, inside the exit test of
  section 2 and inside the whole suite of section 5, and the script it belongs to is listed above it.

## 7. Not done, and limits

- Nothing was proved, and no GPU was used. Cycles and PGU are what SP1's executor reports.
- One request, 32 positions, one machine; wall times and memory are single runs.
- The request of 512 + 512 tokens was not run in mode plain. Its figure is a projection that assumes that
  the cycles per multiply-add of each kind of product do not depend on the length of the request.
- The guest was not tuned: the inner loop is as the compiler left it, a matrix is swept once per position,
  and the weights are hashed with SHA-256. No unrolled, blocked or packed variant was built.
- SP1's cycle tracker reports cycles, not gas. How the PGU of the run divides between the products and
  the rest was not measured.
- The reported PGU counts memory rows per chunk of the gas estimator, not per proving shard
  (`research/evidence/sp1-findings.md`, section H4), and leaves out the initialise and finalise rows of
  memory (`research/runs/M0-exit-test.md`, section 5). It is not the cost of a proof.
- The guest's ELF is not built reproducibly: it holds the paths of the checkout it was built in
  (section 5).
- Mode checked (design 2) is not built. The guest refuses it; a test in `crates/sp1/tests/guest.rs`
  checks that it does.

## Notes added at milestone M3 (22 Nov 2026)

Nothing above was changed. These notes say where the record above no longer matches what the repository
does or says now.

- **Mode checked is built.** The last item of section 7 was true on the day of this record. Milestone M3
  built mode checked; its record is `research/runs/M3-exit-test.md`.
- **Three lines of `python3 -I model/m2_guest.py` are worded differently now.** Sections 3 and 6 show the
  output of the script as it was at commit `d17e808`. Since milestone M3, `model/designs.py` no longer
  holds guesses for design 2 but rates measured on the checked guest, and it keeps the guesses of this
  milestone only so that this script can still print them. The script's figures are the same; three of
  its lines changed their words:
  - the line that starts `model/designs.py assumes 5, 10, 40 instructions per nonlinear value and is
    unchanged` now starts `model/designs.py assumed 5, 10, 40 instructions per nonlinear value at
    milestone M2, which left it unchanged`, and ends with `Milestone M3 measured it for the checked
    guest (model/m3_checked.py)`;
  - the line `for design 2, where the products are checked ...` now says `In the design 2 estimate that
    model/designs.py held at milestone M2` and ends with `(projected at milestone M2; milestone M3
    measured the checked guest: model/m3_checked.py)`;
  - the line with the rental cost changed its rounding. (Since 27 Nov 2026 the script prints no cost in
    money and no dollar figure, and the line above is shown as it prints it now: milestone M11, decision D-014 of
    `plan/DECISIONS.md`.)
- **The inner loop was read without a recorded command.** Sections 2 and 3 quote the loop
  `lb, lw, mul, add, addi, addi, bne` "as read in the disassembly of the guest"; no command in this file
  prints it. Since milestone M3, `python3 -I model/guest_loops.py` prints the inner loops of the built
  guest, and its output for the guest of M3, whose mode plain has this loop, is recorded in
  `research/runs/M3-exit-test.md`, section 4. What this file does show for the guest of M2 is the
  opcode counts of the run per multiply-add (section 3).
- **Memory of the executor.** Section 6 lists a peak memory footprint of 4.85 and 4.86 GB for the two
  short requests and of 5.30 and 5.12 GB for the two runs of 16 + 16 tokens. These are single runs, and
  the two runs of the same request differ by several percent, so they neither show nor exclude a small
  growth with the length of a run. Documents that said "stayed at 5.30 GB" or "does not grow" were
  reworded at milestone M3.
- **`scripts/m2-exit-test.sh` now runs the guest of milestone M3.** The guest program changed at M3, when
  it got its second mode, and its mode plain takes 24,116,716,849 cycles and 23,026,208,459 PGU for the
  request of this file, where the guest of M2 recorded above took 24,147,804,228 and 23,056,097,599
  (measured; `research/runs/M3-exit-test.md`, sections 4 and 5). The digest of the logits is the same.
  Running the exit test or `scripts/m2-extra-runs.sh` today therefore prints other cycle counts than this
  file holds; `python3 -I model/m2_guest.py` reads this file and prints the figures of the guest of M2.
- **The guest no longer holds the path of its checkout.** The guest of this file did (section 5), and
  so did the guest of M3 at first. The prover gas turned out to depend on it: the same request reported
  a figure one unit apart in two checkouts. Since the correction of milestone M3 the guest is built
  to be the same file in every folder (`crates/README.md`, "The guest program and the folder of the
  checkout"; `research/runs/M3-exit-test.md`, section 8). The figures of this file are those of
  the guest of M2 as it was built in the clones of this file; whether its gas would have come out one
  unit apart in another folder was not tried.

## Notes added at milestone M4 (22 Nov 2026)

Nothing above was changed.

- **The exit code printed for the run without gas estimation said nothing.** Section 4 shows
  `guest: exit code 0, 218 bytes of public values` for the run with `--no-gas`. SP1 6.10.0 fills the
  exit code of its report in the executor that estimates gas; without gas estimation the report holds 0
  whatever the guest did (read in SP1's source and measured at milestone M4:
  `research/evidence/sp1-findings.md`, section H11). What shows that the guest of that run ran to its
  end is the three `check:` lines after it, which compare its public values with the native values.
  The other runs of this file were made with gas estimation on, and their exit codes are what the
  executor reported. Since milestone M4, `intgpt2-sp1 execute --no-gas` prints `guest: exit code not
  reported (gas estimation is off)` instead. The run as the command prints it now, with the guest of
  milestone M3, is recorded in `research/runs/M4-exit-test.md`, section 5.

