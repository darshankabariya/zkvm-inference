# M1 exit test: transcript

Recorded in the night of 21 to 22 Nov 2026. Milestone M1 of `plan/BUILD-PLAN.md` (the integer GPT-2).
**Result: passed.** The M1 stop rule (top-token agreement with the float model below 80 % on the prompt
set after two attempts) did not fire: the first attempt measured 79.91 %, the second 98.13 % (sections 5
and 6).

The exit test has three clauses. Where each is shown:

| Clause | Evidence |
|---|---|
| `SPEC-0003` written | section 3: the file exists, says "Draft" and has 12 sections |
| NumPy and native Rust forward passes agree bit for bit on 20 prompts | section 4: the two programs print the same digest of all logits of every prompt (53,774,990 logits) and of the residual stream after every half block; also for greedy replies and for one sequence of 1,024 tokens |
| Fidelity report produced | section 5 |

Nothing here involves a zkVM, a proof or a GPU. The figures are measurements of this project's programs
on one laptop.

| | |
|---|---|
| Machine | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64. Printed under "Machine" in section 3 |
| Rust | rustc 1.99.0 (b940084d7 2026-09-28), cargo 1.99.0 |
| Python | 3.14.7, in the environment `convert/.venv` made by uv 0.12.23 from `convert/uv.lock`: NumPy 2.5.5, PyTorch 2.15.0, transformers 5.24.0, safetensors 0.8.0, tokenizers 0.23.3 |
| Model | GPT-2 124M, Hugging Face repository `openai-community/gpt2` at revision `607a30d783dfa663caf39e06633721c8d4cfcd7e`; `model.safetensors` 548,105,171 bytes, SHA-256 `248dfc39...a707` (in full in sections 1 and 3). Released under OpenAI's "Modified MIT License" (https://github.com/openai/gpt-2/blob/9b63575ef42771a015060c964af2c3da4cf7c8ab/LICENSE). Not tracked |
| Guest toolchain | the `succinct` toolchain that SP1 6.10.0 installs, used only to check that `crates/model` compiles for `riscv64im-succinct-zkvm-elf` (section 2, step 7) |

How to read it:

- **Recorded at commit `f5b51f7`** (`f5b51f71f7cb4e3964eeb4822ba48aaf9d9ae71d`) of branch
  `m1-integer-gpt2-2026-11-21`, in a fresh clone of this repository, in the order of the sections, between
  23:56 on 21 Nov and 00:04 on 22 Nov 2026 local time. It replaces a first recording made at commit
  `5943b2d`, before the exit test printed its derived figures; every count, digest and percentage came
  out the same in both, and run times and memory differ as single runs do.
- **One block was recorded later:** the output of `python3 -I model/m1_products.py` in section 7, on
  22 Nov 2026 in another fresh clone, at commit `19eb664`
  (`19eb6640f338917d6b107bbd1f19de71ba1be394`). That commit added a part to the script: the largest
  values inside the forward pass, which SPEC-0003, section 9, had stated without a script. The script
  takes nothing from the runs recorded here: its inputs are constants written in it, `model/designs.py`
  and, for its one projection, the M0 transcript through `model/m0_sp1.py`. The lines it printed before
  are unchanged. Apart from that script, the commits after `f5b51f7` changed documents only: no other
  program or script that this file runs.
- **The same block was recorded once more,** on 22 Nov 2026 in a fresh clone, at commit `d17e808`
  (`d17e80863d049b2c7d0e49fd3c7a81ff4f63d037`) of branch `m2-plain-guest-2026-11-22`, in milestone M2.
  One figure in it changed, in the line on hashing the weights file: 1.62e+09 PGU, where the block
  recorded at `19eb664` had 1.63e+09. The script used to scale two figures that `model/m0_sp1.py` prints
  rounded to three digits; it now takes the per-byte rates of the M0 run unrounded, and 128,057,104
  bytes at 12.685 PGU per byte are 1.62 x 10^9 (`python3 -I model/m2_guest.py` prints the product as
  1.624e+09). Every other line of the block came out the same.
  That commit also changed `scripts/m1-exit-test.sh` in two places, neither of which changes what it
  measures: its commands now run with `pipefail`, and the first command of section 3 is now
  `grep -m1 '^Status: \*\*Draft\*\*' specs/SPEC-0003-integer-gpt2.md`, which fails if the line does not
  say Draft, where the command shown there only prints the line. The exit test was run again with these
  changes inside the test suite: `research/runs/M2-exit-test.md`, section 5.
- The clone had no downloaded files, no Python environment and no build output; what a command needed,
  the commands above it made. From outside the clone came the tools of `README.md`, "Set up" (Rust, uv,
  the SP1 toolchain), and the packages already in the caches of cargo and uv, so the times of the first
  runs do not include downloading crates or Python packages. The GPT-2 files were downloaded by the
  command shown.
- Commands are shown as run from the repository root. `<repo>` stands for the repository root and `~` for
  the home directory; that substitution was made with `sed` when the output was saved, and
  `scripts/m1-exit-test.sh` also makes it itself.
- Where a command is preceded by `/usr/bin/time -l`, two of the lines that tool prints are kept: the wall
  time (`real`, seconds) and the maximum resident set size in bytes, which is that of the largest single
  process the command started. Its other lines are left out.
- Output is complete unless the text above a block says how it was trimmed.
- **Grades** (defined in `README.md`). *Measured*: a figure that a command in this file printed about its
  own run: counts of positions, tokens, logits and agreeing positions, sizes in bytes, digests, wall
  times, memory. *Derived*: arithmetic on measured figures or on the specification. The percentages of
  the fidelity report are derived; the program that counts prints them and says so. Everything
  `model/m1_products.py` and `model/m1_runs.py` print beyond the values they copy is derived.
  *Projected*: a derived rate applied to something that was not run; there is one, the cost of hashing
  the weights file in section 7.
- Wall times and memory figures are single runs.
- `python3 -I model/m1_runs.py` reads this file: the timed commands, the two `FIDELITY` lines with counts
  and the two `total` lines. Its output is at the end of section 8. If this file is replaced by a new
  run, every derived figure follows.

## 1. Set-up

`scripts/install-protoc.sh` (milestone M0, for the SP1 parts of the test suite) was run first; it printed
`installed: .tools/protoc-29.4 (libprotoc 29.4)`.

The Python environment with NumPy only, which is all the quick tests need:

```
$ /usr/bin/time -l scripts/m1-setup.sh --env-only

=== 1/1 Python environment convert/.venv, NumPy only (uv sync)
Using CPython 3.14.7 interpreter at: /opt/homebrew/opt/python@3.14/bin/python3.14
Creating virtual environment at: convert/.venv
   Building intgpt2 @ file://<repo>/convert
      Built intgpt2 @ file://<repo>/convert
Prepared 1 package in 397ms
Installed 2 packages in 10ms
 + intgpt2==0.1.0 (from file://<repo>/convert)
 + numpy==2.5.5
python 3.14.7 numpy 2.5.5
 24M	convert/.venv
        1.37 real         0.29 user         0.14 sys
            46432256  maximum resident set size
```

After section 2, the full set-up: the packages of the float reference, the download, the conversion.

```
$ /usr/bin/time -l scripts/m1-setup.sh

=== 1/3 Python environment convert/.venv (uv sync)
Installed 37 packages in 321ms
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
 + jinja2==3.1.6
 + markdown-it-py==4.3.0
 + markupsafe==3.0.4
 + mdurl==0.1.2
 + mpmath==1.3.0
 + networkx==3.7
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

M1 SET-UP DONE (wall time of this script: 64 s)
       64.92 real        10.47 user         5.89 sys
          2511683584  maximum resident set size
```

What these lines say:

- **Installed, and where.** Everything went into `convert/.venv` inside the checkout: 2 packages with
  `--env-only` (24M as `du` prints it, in powers of 1024), then 37 more (780M). uv took the interpreter the
  machine already had, CPython 3.14.7; on a machine without Python 3.14 uv fetches one, which was not
  exercised here. uv keeps the package files it downloads in its own cache outside the checkout (the
  command `uv cache dir` names it); the size of that cache was not measured.
- **Downloaded.** Six files from Hugging Face, 531M on disk as `du` prints it, into the ignored
  `attachments/raw/gpt2/`: the weights as `model.safetensors`, a format that holds arrays only, never a
  pickle file; `config.json`; and four tokenizer files. No token was sent. The script compares each file
  with the size and SHA-256 written in it and stops on a difference.
- **Converted.** `out/gpt2-int.bin`, 128,057,104 bytes (measured). Its SHA-256, the model commitment, is
  `9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a`, the same as in the development
  checkout where `tests/expected/` was recorded. The layout of SPEC-0003 gives the same length (derived,
  section 7).
- The set-up took 64 s (measured, one run). That includes downloading the 548,105,171 bytes of
  `model.safetensors`, so it depends on the connection.

## 2. The quick tests

Run between the two set-up commands of section 1, so with NumPy as the only Python package and without
the GPT-2 files. It is the first run in the clone and also compiles the SP1 SDK for the M0 spike. Trimmed
to the step headings, the lines that report passed tests, cargo's `Finished` lines, the two lines of
step 7, and the last lines; cargo's compile lines and the tests' names are left out.

```
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/9 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py)
=== 2/9 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.40s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/9 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.37s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
=== 4/9 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 1m 00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.75s
=== 5/9 integer GPT-2, NumPy: primitives against the test vectors, synthetic models against plain integers (convert/tests)
Ran 21 tests in 3.188s
OK
=== 6/9 integer GPT-2, Rust: the same vectors and synthetic models (crates/), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 1.46s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.42s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
    Finished `release` profile [optimized] target(s) in 2.27s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/9 crates/model has no floating point and compiles for SP1's guest target
no f32 or f64 in crates/model/src
    Finished `release` profile [optimized] target(s) in 0.24s
target/guest-check/riscv64im-succinct-zkvm-elf/release/libintgpt2_model.rlib
=== 8/9 full-size M0 exit test: skipped (--quick)
=== 9/9 M1 exit test on GPT-2 124M: skipped (--quick)
wall time of this script: 78 s
ALL TESTS PASSED
       77.40 real       531.99 user        36.87 sys
          2133508096  maximum resident set size
```

Steps 5 to 7 are the tests of this milestone. Step 5: 21 Python tests. Step 6: the Rust tests, 6 of
`crates/host`, 5 and 6 of `crates/model`, once in a build with overflow checks (`cargo test`) and once
optimised. They compare both implementations with the test vectors of each primitive and, on three small
synthetic models, with every logit and every half block of the NumPy reference; the NumPy reference is in
turn compared with a second implementation in plain Python integers. Step 7: `crates/model` contains no
floating-point type and compiles for SP1's guest target with the compiler of the `succinct` toolchain.
That is a compilation only; the crate has not been run in a guest, which is milestone M2.

## 3. The exit test: machine, tools, clause 1, inputs

Sections 3 to 6 are one run of `scripts/m1-exit-test.sh`, in order and complete; its time and memory
lines are at the end of section 6.

```
$ /usr/bin/time -l scripts/m1-exit-test.sh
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
$ uv --version
uv 0.12.23 (Homebrew 2026-10-03 aarch64-apple-darwin)
$ convert/.venv/bin/python -I -c 'import sys, numpy, torch, transformers, safetensors, tokenizers; print("python", sys.version.split()[0], "numpy", numpy.__version__, "torch", torch.__version__, "transformers", transformers.__version__, "safetensors", safetensors.__version__, "tokenizers", tokenizers.__version__)'
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 safetensors 0.8.0 tokenizers 0.23.3

## Clause 1: SPEC-0003 is written
$ grep -m1 '^Status' specs/SPEC-0003-integer-gpt2.md
Status: **Draft**, 21 Nov 2026. Not reviewed. It makes no security claim.
$ grep -c '^## ' specs/SPEC-0003-integer-gpt2.md
12

## Inputs: the download, the prompt set, the weights file
$ (cd attachments/raw/gpt2 && shasum -a 256 config.json merges.txt model.safetensors tokenizer.json tokenizer_config.json vocab.json)
0daed7749b4f02b8f76240d5444551d7b08712dab4d0adb8239c56ba823bb7b4  config.json
1ce1664773c50f3e0cc8842619a93edc4624525b728b188a9e0be33b7726adc5  merges.txt
248dfc3911869ec493c76e65bf2fcf7f615828b0254c12b473182f0f81d3a707  model.safetensors
8414cab924d8b9b33013f0d221c5862f365ee9be39c5c2bfae8a5a9e970478a6  tokenizer.json
5e04eb606e3a1583530a42e36c2a6b6615c86f34fe77e44d9ddeb43ff940931f  tokenizer_config.json
196139668be63f3b5d6574427317ae82f612a97c5d1cdaf36ed2256dbf636783  vocab.json
$ wc -c attachments/raw/gpt2/model.safetensors out/gpt2-int.bin
 548105171 attachments/raw/gpt2/model.safetensors
 128057104 out/gpt2-int.bin
 676162275 total
$ convert/.venv/bin/python -I -m intgpt2.tokens check --tokenizer attachments/raw/gpt2/tokenizer.json --text tests/prompts/prompts.json --out tests/prompts/prompts.tokens.txt --min-tokens 32
ok: tests/prompts/prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1070 tokens, shortest 47, longest 78
$ convert/.venv/bin/python -I -m intgpt2.tokens check --tokenizer attachments/raw/gpt2/tokenizer.json --text convert/calibration/calibration.json --out convert/calibration/calibration.tokens.txt
ok: convert/calibration/calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 761 tokens, shortest 51, longest 87
$ cargo build --release 2>&1 | tail -1
    Finished `release` profile [optimized] target(s) in 0.01s
$ target/release/intgpt2 commit --weights out/gpt2-int.bin
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
```

The six SHA-256 values are those written in `scripts/m1-setup.sh`. The two `tokens check` lines say that
the tracked token ids are what GPT-2's tokenizer gives for the tracked texts: 20 prompts with 1,070
tokens, the shortest 47, and 12 calibration texts with 761 tokens.

## 4. Clause 2: NumPy and native Rust agree bit for bit

```
## Clause 2: NumPy and native Rust agree bit for bit on the 20 prompts
$ convert/.venv/bin/python -I -m intgpt2.run digests --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --layers > out/m1/numpy-digests.txt
$ target/release/intgpt2 digests --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --layers > out/m1/rust-digests.txt
intgpt2 digests: 20 sequences, 1070 prompt positions, 14 threads, 1.74 s (weights file read before the clock started)
$ cmp out/m1/numpy-digests.txt out/m1/rust-digests.txt && echo 'IDENTICAL: every digest of the NumPy run equals that of the Rust run'
IDENTICAL: every digest of the NumPy run equals that of the Rust run
$ grep -c '^stage' out/m1/rust-digests.txt
500
$ grep -v '^stage' out/m1/rust-digests.txt
commitment 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
semantics intgpt2-v1
config n_layer=12 n_head=12 n_embd=768 n_ctx=1024 vocab=50257 d_mlp=3072
prompt p01 tokens 51 logits 362263155cca1fe1c6231e3710d14710e8731626350942f85c659e651c036703 top 3cbb35e1d8ce77852a4a4c18a61c71b7903a30d3c248fc12ee5d34574b6bd57b
prompt p02 tokens 54 logits b60e501fabb9462b3da71e63597cacea245c4b0ebd395bebea5bededa75dc831 top e6b2d79668d6ad0baf8d715419d9bf64ca93fe45220428d85e4292152d0aa20e
prompt p03 tokens 49 logits 8433d0b13c620c7da6fadf3fe9a842d8777d8d1dc17defb05fff5338bd394579 top 4679bc5f06bd52c99a7ac0dadb559583709c24fed606e3b4bd4de7695f6d7ebb
prompt p04 tokens 52 logits 36a7229322533fca2a8f6a2e5cf08b2e3a9f6f11fdcf8aea8a24ad3a2036dc80 top 4f4abe56300279e3a27854a83c2b92bbe47642718cb26790649b86823256632e
prompt p05 tokens 49 logits b4cbd9c45afcad177ec2dbd922a33e8edf95c367ba744210e72f46426e09f74d top a7c1971bbbf3d3a22fd027c67fee6594eb1e1a639211a9a7bdde8cd8515f8ca3
prompt p06 tokens 78 logits 8cb2c33a4a7490028b2ec6e012e3f1b004ff491c8e189200a6664f28f62da590 top a3b111b0b3e2e9d2f1d758fd03dc8112326267fcacf720bd1ac3a2c4f457799f
prompt p07 tokens 53 logits e0f0927b65fc3e7b6d2c8068ef48df0ba96bbe23ccff975080357c7a18ff261b top b9f38b947b9cbe69cfc2131a4b20720a7c9b33c6c56bd26e65ce95ed7f475e85
prompt p08 tokens 47 logits 517e35b7e36c62b9c8f581d27c4890b85a626d74308ed54f05d00963b90cb85a top 08321795ef01771672b2b7ed5c54616ab943f5c84ec759e62216cf2384536aee
prompt p09 tokens 51 logits b01adafe7796412ec7a4ac16c811d3b108a25f7931d77df92cad786f82ae605d top 317ef663e6ff99a1e53e46c0fc79a196003a52109643b858e3145fdbed405fbf
prompt p10 tokens 50 logits 29cf80044adbcd8d1376aff1c154fa34755363205f4756d4cd4e73c371a14f2a top d9570cac2c6fad32a3b2afbb50ce2ad53670681cecb005e14a20c78a2e86122f
prompt p11 tokens 55 logits be15901114fca96bad85f38a66c7d086886b8d6c4d4969eba2cbfc2ed096f6a3 top 55ed0cd66dcdc666434b7d8d9558ace6d9bca47a0cc0aed34b46f3324ad67523
prompt p12 tokens 52 logits d09b2034179ae5e11406d5262c35e0bd670af337def2f79704d6924625f990d7 top d7bb086a328988119c68f021aed165a6c8a099f1402ec2a8f4dd34b5d66385f7
prompt p13 tokens 50 logits 5693ad0e99f990302ae5bb63ea7aee5027373feecbf63cb638775b73e0143942 top 1f16cb5ec7536c753bfadd2c6edbac3718119d3b536532ea879858a0274b21a3
prompt p14 tokens 52 logits 4b88984e37b9850ca59fe8d9d25716bf225e871211bb233387ef65edeecc6bec top d5fdeb35c75315146be7ad3d8a60a399ce41cfbe79297e639a20ba229682eb0a
prompt p15 tokens 55 logits c82cd4e0a8fe8c8d9afc83dee36f0f0746174e4a68e37c92615f8295f20d78a2 top 94af4142317f04cffe6cd63e39897c1f44a5101b0d5dd59bc9c722d6a2084bed
prompt p16 tokens 53 logits ec743eb10df7ddf3fadd232b2875300de7d7d2bb6597f91e6cb53b6b876eb618 top 4b776858e62aa44c241fe876abb7d75e00cbd143e3801f7a3329e71378834ac2
prompt p17 tokens 56 logits b8fbe15d39e3672a45436860c82551ec301c98fa87461eb3ec17ab9142729620 top 545e5769b9cf2a1dab45034b3b5cc620f572b317aa557f083b52e7daf8b28290
prompt p18 tokens 56 logits 4e9d4f99e1665cee9c8c4e49d6762b780997b7ba6007a7d3f387897c0ae48465 top eededc0d8003094af91b23e762d762243de0afd021d5ed4c66b139510de53d4f
prompt p19 tokens 53 logits 5e7741a7732245fb6d031b25f9e3a95ceb748ca73078492c0c821ecee336be56 top 13fb10f95b203a1a6b2641538d9634da37aa4171368a798dad950ad7d63c282b
prompt p20 tokens 54 logits 14991614320d9e0b6c17be5a087987810725090dc092ed6a25047f854a6b9063 top df057a9bde439d667cfcd1000e725cdc8be108dc8b311ee7acfd51f3f34d686b
total sequences 20 positions 1070 logits 53774990

## The same for the greedy replies of 16 tokens
$ convert/.venv/bin/python -I -m intgpt2.run greedy --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --new 16 > out/m1/numpy-greedy.txt
$ target/release/intgpt2 greedy --weights out/gpt2-int.bin --tokens tests/prompts/prompts.tokens.txt --new 16 > out/m1/rust-greedy.txt
intgpt2 greedy: 20 sequences, 1070 prompt positions, 14 threads, 2.17 s (weights file read before the clock started)
$ cmp out/m1/numpy-greedy.txt out/m1/rust-greedy.txt && echo 'IDENTICAL: the greedy replies of the NumPy run equal those of the Rust run'
IDENTICAL: the greedy replies of the NumPy run equal those of the Rust run

## The same for one sequence of 1,024 tokens (the context length)
$ convert/.venv/bin/python -I -m intgpt2.run digests --weights out/gpt2-int.bin --tokens tests/prompts/long.tokens.txt --layers > out/m1/numpy-long.txt
$ target/release/intgpt2 digests --weights out/gpt2-int.bin --tokens tests/prompts/long.tokens.txt --layers > out/m1/rust-long.txt
intgpt2 digests: 1 sequences, 1024 prompt positions, 14 threads, 1.65 s (weights file read before the clock started)
$ cmp out/m1/numpy-long.txt out/m1/rust-long.txt && echo 'IDENTICAL: every digest of the NumPy run equals that of the Rust run'
IDENTICAL: every digest of the NumPy run equals that of the Rust run
$ grep -v '^stage' out/m1/rust-long.txt | tail -2
prompt long1024 tokens 1024 logits 3ec07b2b91cf5e410e1cfa4b3ff421c0dbc2ffd797d88db6ffe92bad0aceae07 top 1e98cd9e94a50c55f3280b60083049bc7557e9c28c507a9430403c900dd99135
total sequences 1 positions 1024 logits 51463168

## Against the digests recorded on the development machine (tests/expected/)
$ grep -v '^stage' out/m1/rust-digests.txt | cmp - tests/expected/gpt2-int.digests.txt && echo 'same weights file as recorded, same digests on the 20 prompts'
same weights file as recorded, same digests on the 20 prompts
$ grep -v '^stage' out/m1/rust-long.txt | cmp - tests/expected/gpt2-int.long.digests.txt && echo 'same digests on the 1,024-token sequence'
same digests on the 1,024-token sequence
$ cmp out/m1/rust-greedy.txt tests/expected/gpt2-int.greedy.txt && echo 'same greedy replies'
same greedy replies
```

What is compared. Each program prints, for every prompt, the SHA-256 of all its logits (one int32 for
each of the 50,257 token ids at every position, little-endian) and of its top tokens, and one digest of
the residual stream after the embedding and after each half block of each of the 12 blocks: 500 stage
lines for the 20 prompts. `cmp` finds the two outputs identical byte for byte, so every one of the
53,774,990 logits is the same in both, and so is every intermediate stage. The same holds for the greedy
replies of 16 tokens and for a sequence of 1,024 tokens (51,463,168 logits). The Rust program took 1.74 s
for the 20 prompts and 1.65 s for the 1,024-token sequence, logits at every position included, on 14
threads (measured by the program, one run each).

The last block compares this run with files recorded earlier on the same machine. It shows that another
conversion gave the same weights file, and the same integers from it. It does not show that another
machine would write the same file (SPEC-0003, section 8).

## 5. Clause 3: the fidelity report

```
## Clause 3: the fidelity report
$ convert/.venv/bin/python -I -m intgpt2.floatref --model-dir attachments/raw/gpt2 --prompts tests/prompts/prompts.tokens.txt --reply-tokens 16 --out out/m1/float-ref.json
wrote out/m1/float-ref.json: 20 prompts, 1070 positions, 16 greedy tokens each (torch 2.15.0, transformers 5.24.0)
$ convert/.venv/bin/python -I -m intgpt2.fidelity --weights out/gpt2-int.bin --prompts tests/prompts/prompts.tokens.txt --float out/m1/float-ref.json --json out/m1/fidelity.json --fail-below 80
model commitment: 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
float reference:  published GPT-2 124M, float32, PyTorch on CPU (torch 2.15.0, transformers 5.24.0)

prompt  positions  agree  share      reply: same tokens  leading  identical
p01            51     51   100.00 %          16 of 16       16  yes
p02            54     52    96.30 %          16 of 16       16  yes
p03            49     49   100.00 %          16 of 16       16  yes
p04            52     51    98.08 %          16 of 16       16  yes
p05            49     48    97.96 %          16 of 16       16  yes
p06            78     76    97.44 %          16 of 16       16  yes
p07            53     53   100.00 %          16 of 16       16  yes
p08            47     44    93.62 %          15 of 16       15  no
p09            51     50    98.04 %          16 of 16       16  yes
p10            50     50   100.00 %           3 of 16        3  no
p11            55     54    98.18 %          16 of 16       16  yes
p12            52     52   100.00 %           9 of 16        9  no
p13            50     49    98.00 %          16 of 16       16  yes
p14            52     51    98.08 %          16 of 16       16  yes
p15            55     53    96.36 %          16 of 16       16  yes
p16            53     53   100.00 %          15 of 16       14  no
p17            56     55    98.21 %          16 of 16       16  yes
p18            56     56   100.00 %          16 of 16       16  yes
p19            53     52    98.11 %           5 of 16        5  no
p20            54     51    94.44 %          16 of 16       16  yes

FIDELITY top-token agreement, teacher-forced, every position: 1050 of 1070 = 98.13 % (counts measured, percentage derived)
FIDELITY lowest prompt: p08, 44 of 47 = 93.62 %
FIDELITY first position of a prompt (one token of context): 19 of 20 agree
SECONDARY greedy replies of 16 tokens: 15 of 20 prompts identical = 75.00 %
SECONDARY greedy replies: 287 of 320 reply positions hold the same token = 89.69 %
SECONDARY greedy replies: 286 of 320 matched leading tokens = 89.38 %
DIAGNOSTIC values changed by a clamp, over all teacher-forced passes and greedy replies: residual 0, query 0, key 0, value 0, gelu_in 0, activation 11, logit 0
THRESHOLD 80 %: top-token agreement is not below it
```

- **Primary figure: 1,050 of 1,070 positions agree, 98.13 %** (counts measured, percentage derived).
  Every prompt is fed once to each model; a position agrees when the top token of the integer model is
  the top token of the float model. Per prompt the share is between 93.62 % and 100 %.
- **Secondary figures**, from the two models' own greedy replies of 16 tokens: 15 of 20 replies identical;
  287 of 320 reply positions hold the same token; 286 of 320 matched leading tokens. A greedy reply that
  takes a different token once is then fed a different text, so it rarely returns to the other reply.
- The diagnostic line counts values changed by a clamp of the scheme during all of this: no residual
  value, query, key, value or GELU input was clamped. Eleven activations were, in the last step of
  `Quantise`, where rounding can lift the largest entry of a row one above the bound.
- The float reference is the published model in PyTorch, float32, on this machine's CPU. Its logits can
  differ in the last bits on another machine, and with them, rarely, a top token.
- This is not the fidelity figure of the inference-proofs benchmark: other prompts, every position
  instead of reply positions, a much shorter text (SPEC-0003, section 10).

## 6. The first attempt, measured again

The first complete scheme stored the embedding matrix, which is also the output head, like every other
matrix: int8 with one scale per row. It was measured on 21 Nov 2026, before the second attempt existed,
with the same result as below; that first run was not kept. The converter keeps the variant behind
`--head plain` so that the figure can be measured again, and this is that measurement.

```
## The first attempt of this milestone, measured again: head matrix stored plainly
$ convert/.venv/bin/python -I -m intgpt2.convert --model attachments/raw/gpt2/model.safetensors --config attachments/raw/gpt2/config.json --calibration convert/calibration/calibration.tokens.txt --out out/m1/gpt2-int-plain-head.bin --report out/m1/convert-report-plain-head.json --head plain
wrote out/m1/gpt2-int-plain-head.bin: 128057104 bytes, semantics intgpt2-v1, head matrix plain
model commitment (SHA-256 of the file): b60cb6e5ed8ee21f278fa9a5ff3f72c1f9fbc08d9a34f25d7072c55df1b94477
calibration: 12 texts, 761 tokens
report: out/m1/convert-report-plain-head.json
$ convert/.venv/bin/python -I -m intgpt2.fidelity --weights out/m1/gpt2-int-plain-head.bin --prompts tests/prompts/prompts.tokens.txt --float out/m1/float-ref.json | grep -E '^(FIDELITY|SECONDARY|model)'
model commitment: b60cb6e5ed8ee21f278fa9a5ff3f72c1f9fbc08d9a34f25d7072c55df1b94477
FIDELITY top-token agreement, teacher-forced, every position: 855 of 1070 = 79.91 % (counts measured, percentage derived)
FIDELITY lowest prompt: p07, 34 of 53 = 64.15 %
FIDELITY first position of a prompt (one token of context): 18 of 20 agree
SECONDARY greedy replies of 16 tokens: 1 of 20 prompts identical = 5.00 %
SECONDARY greedy replies: 113 of 320 reply positions hold the same token = 35.31 %
SECONDARY greedy replies: 92 of 320 matched leading tokens = 28.75 %

## Unit tests that need the downloaded files
$ convert/.venv/bin/python -I -m unittest discover -s convert/tests_download 2>&1 | tail -3
Ran 5 tests in 2.290s

OK

## Derived figures, computed from the lines above
$ python3 -I model/m1_runs.py <log of this run>
== top-token agreement with the float reference, teacher-forced, every position of the prompt set (sections: research/runs/M1-exit-test.md)
  attempt 1 (section 6), head matrix with one scale per row: 855 of 1070 (measured) = 79.91 % (derived); 215 positions differ = 20.09 %; below the 80 % of the stop rule
  attempt 2 (section 5), the scheme of SPEC-0003: 1050 of 1070 (measured) = 98.13 % (derived); 20 positions differ = 1.87 %; not below the 80 % of the stop rule
  attempt 2 over attempt 1: 195 more positions agree = 18.22 percentage points (derived)
  stop rule of M1 (below 80 % after two attempts): does not fire
  attempt 2, greedy replies of 16 tokens identical to the float model's: 15 of 20 (measured)
  attempt 1, greedy replies of 16 tokens identical to the float model's: 1 of 20 (measured)
== logits on which the NumPy and the Rust implementation were compared (from the 'total' lines)
  20 sequence(s), 1070 positions: 53,774,990 logits (measured)
  1 sequence(s), 1024 positions: 51,463,168 logits (measured)
  together: 105,238,158 logits (derived)

wall time of this script: 119 s

M1 EXIT TEST PASSED
      119.25 real       133.78 user        14.29 sys
          3167191040  maximum resident set size
```

**Attempt 1: 855 of 1,070 = 79.91 %**, below the 80 % of the stop rule. **Attempt 2: 1,050 of 1,070 =
98.13 %** (section 5). Both attempts use the same forward pass and file format; they differ only in what
the converter writes for the head matrix, the last LayerNorm, the embedding multipliers and the position
table (SPEC-0003, section 8). The derived block restates this: attempt 2 has 195 more agreeing positions,
18.22 percentage points, and the stop rule does not fire.

The script ends with the five unit tests that need the downloaded files. It took 119 s; the largest
process it started had a resident set of 3,167,191,040 bytes.

## 7. A development measurement, and derived figures

Why the head matrix was changed between the attempts. This experiment is floating point only: the
float64 copy of GPT-2 with one kind of matrix at a time replaced by what its int8 version stands for,
compared with the unchanged copy, on the calibration text. Its figures are not fidelity figures of the
integer model and are not on the prompt set.

```
$ /usr/bin/time -l convert/.venv/bin/python -I -m intgpt2.ablate --model attachments/raw/gpt2/model.safetensors --config attachments/raw/gpt2/config.json --tokens convert/calibration/calibration.tokens.txt
float64 model with int8 matrices, against the unchanged float64 model: 12 texts, 761 positions
positions with the same top token | matrices stored as int8
   754 of 761 =  99.08 % | only the query-key-value matrices
   752 of 761 =  98.82 % | only the attention projections
   749 of 761 =  98.42 % | only the first MLP matrices
   754 of 761 =  99.08 % | only the second MLP matrices
   630 of 761 =  82.79 % | only the embedding matrix (also the output head), one scale per row
   753 of 761 =  98.95 % | only the embedding matrix, mean row removed and columns equalised
   633 of 761 =  83.18 % | all five kinds, embedding matrix with one scale per row (attempt 1)
   743 of 761 =  97.63 % | all five kinds, embedding matrix equalised (attempt 2)
       16.64 real        14.72 user         5.54 sys
          2814656512  maximum resident set size
```

With one kind of block matrix as int8, 749 to 754 of the 761 positions keep their top token. With only the
embedding matrix as int8, one scale per row, 630 do; with its mean row removed and its columns equalised,
753 do.

The matrix products, the weights file and the largest values inside the forward pass, from the
specification. This block was recorded at commit `d17e808`, later than the rest of this file (see "How to
read it"). Down to the line `== the largest values inside the forward pass` it is the block recorded at
`f5b51f7`, except for one figure, the PGU of hashing the weights file, which was 1.63e+09 there; from
that line on it is the part added at `19eb664`, unchanged.

```
$ python3 -I model/m1_products.py
== bounds of the activations (SPEC-0003, section 3): A(768) = 16383, A(3072) = 4095, QK = 4095 for d_head = 64
== the seven matrix products for GPT-2 124M, request of 512 + 512 tokens (derived)
   #  product                              results per request   bound of a result   share of 2^31 - 1
   1  query-key-value matrix                       28,311,552       1,610,514,432    75.0 %   (768 x 128 x 16383)
   2  scores                                       75,571,200       1,073,217,600    50.0 %   (64 x 4095 x 4095)
   3  mix (weights times values)                    9,437,184       1,073,676,288    50.0 %   (2^16 x 16383)
   4  attention projection                          9,437,184       1,610,514,432    75.0 %   (768 x 128 x 16383)
   5  first MLP matrix                             37,748,736       1,610,514,432    75.0 %   (768 x 128 x 16383)
   6  second MLP matrix                             9,437,184       1,610,219,520    75.0 %   (3072 x 128 x 4095)
   7  output head, reply positions only            25,731,584       1,610,514,432    75.0 %   (768 x 128 x 16383)
   all results of one request: 195,674,624 = 1.96e+08 values, 0.78 GB as int32
   the count in model/designs.py: 195,674,624; the same: yes
   multiply-accumulates if every product is computed instead: 1.164e+11
== the weights file (SPEC-0003, section 5.2), from its layout (derived)
   header 64 bytes + int32 arrays 4,525,008 bytes + int8 matrices 123,532,032 bytes = 128,057,104 bytes = 128.1 MB
   the estimates assumed 124,318,464 bytes = 124.3 MB (one byte per parameter of the matrices and the position table); the file is +3.0 %
   hashing it with SHA-256 in the guest, at the per-byte rates derived from the M0 run: 4.36e+08 cycles and 1.62e+09 PGU (projected), against 4.23e+08 and 1.58e+09 for the assumed size (model/m0_sp1.py)
== the largest values inside the forward pass, for every valid weights file and every input (SPEC-0003, section 9; derived)
   limits used (SPEC-0003, sections 3 and 5): n_embd <= 4,096, n_ctx <= 65,536, d_mlp <= 16,384, ln_eps <= 2^31 - 1; the shifts K, SCORE_K and EMB_K <= 62; an int8 within 128, an int32 within 2^31; EMB_M and EMB_C within 2^24 - 1; an EXP entry within 2^30; a residual value within RES_MAX = 2^24 - 1
   'plus rounding': with the term 2^(s-1) that rshr adds before it divides
   the bounds of the seven products are within 2^31 - 1 for every valid header (n_embd and d_head up to 4,096, d_mlp up to 16,384): yes
   section   value                                                       largest magnitude   that is      because
   4.2       HEAD_W[k][j] * EMB_M[k] * EMB_C[j], plus rounding   2,341,871,801,937,690,752   below 2^62   128 x (2^24 - 1)^2 is below 2^55; rounding adds at most 2^61
   4.2       rshr(...) + WPE[t][j]                                  18,014,398,509,482,048   below 2^55   the shift EMB_K is at least 1; WPE[t][j] is an int32
   4.3       sum_j x[j] + floor(d / 2)                                      68,719,474,688   below 2^36   at most 4,096 values within RES_MAX
   4.3       c[j]                                                               33,554,430   below 2^25   x[j] and mean are both within RES_MAX
   4.3       sum_j c[j]^2                                        4,611,685,468,671,590,400   below 2^62   at most 4,096 terms, each below 2^50
   4.3       var                                                     1,125,901,920,108,547   below 2^51   at most the largest c[j]^2 plus ln_eps; at least 1, as ln_eps is
   4.3       var * 2^(2h)                                        4,611,686,018,427,383,808   below 2^62   the choice of h, which is between 5 and 30; at least 2^60, so s is at least 2^30 and inv at most 2^32
   4.3       c[j] * inv, plus rounding                             144,119,577,532,432,384   below 2^58   inv is at most 2^32; the shift 48 - h is between 18 and 43
   4.3       n[j]                                                                1,048,577   below 2^21   var > c[j]^2 / d, so c[j]^2 / var < d: at most 2^14 x sqrt(4,096) + 1
   4.3       n[j] * G[j], plus rounding                              2,251,801,961,169,024   below 2^52   G[j] is an int32; rounding adds 2^7
   4.3       o[j]                                                        8,798,248,894,464   below 2^44   that product shifted by 8, plus B[j], an int32
   4.4       o[j], plus rounding                                         8,798,785,765,376   below 2^44   the largest input is a LayerNorm output; rounding adds at most 2^29
   4.5, 4.9  Y[i] * M[i], plus rounding                          6,917,529,025,493,598,208   below 2^63   Y[i] is within 2^31 - 1 (section 7), M[i] is an int32; rounding adds at most 2^61
   4.5       out[i]                                              2,305,843,010,287,435,776   below 2^62   the shift K - s is at least 1; B[i] is an int32
   4.6, 4.8  x[t][j] + r[j]                                      2,305,843,010,304,212,991   below 2^62   a residual value plus an out[i]
   4.6       S[j] * SCORE_M[h], plus rounding                    6,917,529,025,493,598,208   below 2^63   S[j] is within 2^31 - 1 (section 7), SCORE_M[h] is an int32; rounding adds at most 2^61
   4.6       zmax - z[j]                                         4,611,686,016,279,904,256   below 2^62   the magnitude of z[j] is below 2^61, because SCORE_K is at least 1
   4.6       sum_j e[j]                                                 70,368,744,177,664   2^46         at most 65,536 positions, each at most 2^30; at least 2^30, since the largest z gives EXP[0], so inv is at most 2^32
   4.6       e[j] * inv                                          4,611,686,018,427,387,904   2^62         e[j] is at most 2^30 and inv at most 2^32
   4.7       g * 2^6                                                         1,073,741,824   2^30         g is within GELU_IN_MAX = 2^24
   every one of the 20 is below 2^63, so it fits a signed 64-bit integer: yes
```

- The list of products, and so the number of values a prover hands to the guest, is the one
  `model/designs.py` assumed: 195,674,624 values for a request of 512 + 512 tokens. `model/designs.py` is
  unchanged.
- The weights file is 128,057,104 bytes, 3.0 % more than the 124.3 MB the estimates assumed: it also holds
  multipliers, biases, LayerNorm parameters, the position table as int32 and the two tables. The M0
  projection for hashing the weights in the guest moves with it, from 4.23 x 10^8 to 4.36 x 10^8 cycles
  (projected).
- The last part is the table of SPEC-0003, section 9: for every valid weights file and every input, the
  largest magnitude of 20 values inside the forward pass, each computed from the constants and validity
  rules of the specification. All are below 2^63, so each fits a signed 64-bit integer (derived). The
  script also evaluates the bounds of the seven products for every header the specification allows and
  finds none above 2^31 - 1 (derived). Nothing in this part is measured, and nothing in it is specific
  to GPT-2 124M.

## 8. The whole test suite: run times, memory, disk

`scripts/test-all.sh` after the set-up, trimmed as in section 2. Step 8 is the M0 exit test, whose own
output is in `research/runs/M0-exit-test.md` and is left out here except for its last two lines.

```
$ /usr/bin/time -l scripts/test-all.sh
=== 1/9 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py)
=== 2/9 packed kernel equals the plain loop (model/kernels)
    Finished `release` profile [optimized] target(s) in 0.00s
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/9 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
    Finished `release` profile [optimized] target(s) in 0.09s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/9 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
    Finished `release` profile [optimized] target(s) in 0.41s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.70s
=== 5/9 integer GPT-2, NumPy: primitives against the test vectors, synthetic models against plain integers (convert/tests)
Ran 21 tests in 2.300s
OK
=== 6/9 integer GPT-2, Rust: the same vectors and synthetic models (crates/), first with overflow checks, then optimised
    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.20s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
    Finished `release` profile [optimized] target(s) in 0.01s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/9 crates/model has no floating point and compiles for SP1's guest target
no f32 or f64 in crates/model/src
    Finished `release` profile [optimized] target(s) in 0.00s
target/guest-check/riscv64im-succinct-zkvm-elf/release/libintgpt2_model.rlib
=== 8/9 full-size M0 exit test (scripts/m0-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.15s
wall time of this script: 37 s
M0 EXIT TEST PASSED
=== 9/9 M1 exit test on GPT-2 124M (scripts/m1-exit-test.sh)
    Finished `release` profile [optimized] target(s) in 0.04s
Ran 5 tests in 2.301s
OK
wall time of this script: 116 s
M1 EXIT TEST PASSED
wall time of this script: 159 s
ALL TESTS PASSED
      158.20 real       184.95 user        18.61 sys
          6514573312  maximum resident set size
```

And once more with `--quick`, everything being built (the last lines):

```
$ /usr/bin/time -l scripts/test-all.sh --quick
wall time of this script: 5 s
ALL TESTS PASSED
        5.23 real         5.78 user         0.76 sys
           802881536  maximum resident set size
```

Disk, after all of the above (`du -sh`, powers of 1024):

```
$ du -sh convert/.venv attachments/raw/gpt2 out target spike/m0/target spike/m0/guest/target .tools
815M	convert/.venv
531M	attachments/raw/gpt2
244M	out
 79M	target
1.4G	spike/m0/target
188M	spike/m0/guest/target
8.4M	.tools
```

`convert/.venv` grew from the 780M of section 1 to 815M; Python writes compiled files into it when a
package is first imported. `out` holds the weights file twice (the second is the first attempt's)
and the outputs of the exit test. `target` is the build output of `crates/`; the three folders below it
belong to milestone M0. All of these are ignored by git: after everything, `git status --short` in the
clone printed nothing.

Every timed command of this file with its wall time and memory, and the figures derived from sections 4
to 6:

```
$ python3 -I model/m1_runs.py
== wall time and largest resident set of every timed command (measured; GB = 10^9 bytes, derived)
     1.37 s     46,432,256 bytes = 0.05 GB  scripts/m1-setup.sh --env-only
    64.92 s  2,511,683,584 bytes = 2.51 GB  scripts/m1-setup.sh
    77.40 s  2,133,508,096 bytes = 2.13 GB  scripts/test-all.sh --quick
   119.25 s  3,167,191,040 bytes = 3.17 GB  scripts/m1-exit-test.sh
    16.64 s  2,814,656,512 bytes = 2.81 GB  convert/.venv/bin/python -I -m intgpt2.ablate --model att...
   158.20 s  6,514,573,312 bytes = 6.51 GB  scripts/test-all.sh
     5.23 s    802,881,536 bytes = 0.80 GB  scripts/test-all.sh --quick
== top-token agreement with the float reference, teacher-forced, every position of the prompt set (sections: research/runs/M1-exit-test.md)
  attempt 1 (section 6), head matrix with one scale per row: 855 of 1070 (measured) = 79.91 % (derived); 215 positions differ = 20.09 %; below the 80 % of the stop rule
  attempt 2 (section 5), the scheme of SPEC-0003: 1050 of 1070 (measured) = 98.13 % (derived); 20 positions differ = 1.87 %; not below the 80 % of the stop rule
  attempt 2 over attempt 1: 195 more positions agree = 18.22 percentage points (derived)
  stop rule of M1 (below 80 % after two attempts): does not fire
  attempt 2, greedy replies of 16 tokens identical to the float model's: 15 of 20 (measured)
  attempt 1, greedy replies of 16 tokens identical to the float model's: 1 of 20 (measured)
== logits on which the NumPy and the Rust implementation were compared (from the 'total' lines)
  20 sequence(s), 1070 positions: 53,774,990 logits (measured)
  1 sequence(s), 1024 positions: 51,463,168 logits (measured)
  together: 105,238,158 logits (derived)
```

## 9. Not done, and limits

- One machine, arm64 macOS. No other platform was tried, so nothing here shows that the converter writes
  the same file elsewhere; the integer forward pass itself has no platform-dependent step.
- The prompt set is 20 short prompts in English, written for this repository. 1,070 positions give a
  coarse figure; no confidence interval was computed and no public text or benchmark prompt was used.
- Fidelity was measured as top-token agreement only. Distances between the two distributions, longer
  replies and perplexity on a corpus were not measured.
- The calibration text is 761 tokens. Texts whose queries, keys or values exceed twice what it showed are
  clamped; that did not happen on the prompt set and was not looked for elsewhere.
- `crates/model` was compiled for the guest target but not run in a guest.
- Run times are single runs on a machine that was doing other work.
