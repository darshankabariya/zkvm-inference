# M10 exit test: transcript

Date: 26 Nov 2026 (UTC). **Result: the exit test of M10 in `plan/BUILD-PLAN.md` is not met. Part A, on the laptop,
passed. Part B, on a rented GPU machine, is unfinished:** the second model was proved once, on the request of 16 + 16
tokens, and that proof verifies here; the proof of the full request of 512 + 512 tokens was started on the machine and
none of its files reached this Mac; the time to serve the model was not measured. Nothing below claims the full
request proved or a multiple of serving cost for the second model. The owner stopped the rentals on 26 Nov 2026 (UTC);
how part B is finished is the owner's decision ("Open, for the owner" below).

The second model is **Gemma 3 270M** (Google), as the integer model of `specs/SPEC-0004-integer-gemma3.md` (Draft), run
by a second guest program, 218,040 bytes, SHA-256 `186a2761...ff63`, verifying-key hash `0x00274bdb...f181`
(`crates/verifier-gemma3/program.txt`). The first program, of the integer GPT-2, is the file it was: 202,456 bytes,
SHA-256 `c6460347...4a5c`, key `0x007b46b3...73b5` (section 2). **No security claim**: SPEC-0002 and SPEC-0004 are
drafts, and a tamper case or a refusal that passes shows that this change was refused, nothing more.

## Part A, on the laptop: passed

Everything in this table is from section 2, one run of `scripts/m10-exit-test.sh` in a fresh clone; "derived" figures
are printed there by `model/m10_gemma3.py` and `model/m10_touched.py`.

| | Gemma 3 270M | Beside it, GPT-2 124M | Grade |
|---|---|---|---|
| The model's files | from a copy without an access form, at a pinned revision; the weights and `tokenizer.model` have the SHA-256 that Hugging Face publishes for Google's repository, and Google's `config.json`, made again, its git blob id (section 1) | | measured |
| Integer weights file; commitment | 273,120,524 bytes; `917470a3...43df` | 128,057,104 bytes | measured |
| Fidelity: the float model's top token, every position of the 20 prompts | 1,015 of 1,059, **95.85 %**; lowest prompt 85.19 % | 1,050 of 1,070, 98.13 % (`research/runs/M1-exit-test.md`) | counts measured, percentages derived. Each model has its own tokenizer, so the positions are not the same |
| NumPy against Rust, every logit and every half block: the 20 prompts, their greedy replies, one sequence of 1,024 tokens | identical | | measured |
| The float copy and the window of 512 positions against transformers, on 600 tokens | within 0.005 of its logits; a window one position shorter or longer is told apart | | measured (the test's bounds) |
| 16 + 16 tokens in SP1's executor, mode checked | 6,886,962,470 cycles; 9,429,216,220 PGU | 3,188,878,237; 4,347,023,801 (program of M7): 2.160 and 2.169 times | measured; ratios derived |
| 512 + 512 tokens in SP1's executor, mode checked | 30,433,454,400 cycles; 38,556,036,711 PGU | 18,836,985,890; 21,618,071,690: 1.616 and 1.784 times | measured; ratios derived. The stop rule was 4 times the cycles |
| Hinted values, 512 + 512 tokens | 318,279,680, the count SPEC-0004 gives | 195,674,624: 1.627 times | measured; derived |
| Tamper cases, 16 + 16 tokens, in the guest | 29 of 29 ended as expected: 27 refused, each with exit code 1, no public values and the expected message (3 by the commitment, 3 by the form of the hints, 17 by a check, 4 by the top-token rule), 2 accepted as they must be | | measured. Nothing about changes that were not tried |
| A sample of changed hints, natively | 56 of 56 rejected by the check of their place | | measured |
| A CPU proof of a synthetic model of this architecture | accepted by the second verifier, refused by the first for its program; 16 of 16 cases of the second verifier on changed proofs and claims ended as expected | | measured. It says nothing about Gemma and predicts no GPU |

**What the second architecture touched** (`python3 -I model/m10_touched.py`, from `git diff --numstat` against `main` at
the start of M10; section 2 has it whole for the recorded commit, section 11 for the commit of this file):

| Must not change (the plan) | What git counts |
|---|---|
| `crates/guest/`, `crates/claim/`, `crates/verifier/src/`, `crates/verifier/program.txt`, SPEC-0001 to SPEC-0003, GPT-2's recorded digests and requests | no file touched |
| SP1 | 17 dependencies pinned to `=6.10.0`, no line about them changed |
| `crates/check/src/` | **3 files, 154 lines added, none changed or removed** |
| `crates/model/src/` | 2 files, 53 lines added, none changed or removed |

So the claim under test, "a new model is a new program, not a new prover", holds for SP1, the claim, the verifier's
code and every existing line of the check, **and does not hold in its strict form for the check**: `crates/check`
counted the hints and sized its checks from the first model's configuration, and gained two generic functions that take
those sizes from the model (`hint_len_of`, `checked_with_shape`), with `Shape` in `crates/model`. The owner allowed the
addition during the session (`plan/DECISIONS.md`, D-015). The verifier is the same source, built a second time with the
second program's file.

## Part B, on a rented machine: one proof, verified; the rest unfinished

One rented machine with one NVIDIA L40S (49,140 MiB, ECC disabled; driver 615.71.09, CUDA 13.4), two AMD EPYC 7713, 256
logical CPUs, a container limited to **30.60 CPUs** (`cpu.max` `3060000 100000`) and 367,220,752,384 bytes of memory,
kernel 6.8.0-147 (section 4). The plan asked for at least 32 effective CPU cores: the machine was offered with 32, and
its container's limit is 30.60. It is another machine than any of M5 to M9. SP1 6.10.0, its prebuilt GPU server, and the
settings of M9's run R5 (`SP1_WORKER_VERIFY_INTERMEDIATES=false`, `SP1_WORKER_USE_FIXED_PK=true`,
`SP1_WORKER_NUM_CORE_WORKERS=8`).

| 16 + 16 tokens | Gemma 3 270M, here | GPT-2 124M, M9's run R5, another machine | Ratio | Grade |
|---|---|---|---|---|
| Proving | **1,387.265 s** | 426.886 s | 3.250 | measured, one proof each; ratio derived |
| Cycles; prover gas | 6,886,962,470; 9,429,216,220 PGU | 3,188,878,237; 4,347,023,801 PGU | 2.160; 2.169 | measured; derived |
| Shards of the execution | 1,873 | 594 | 3.153 | measured from the proofs' outputs; derived |
| The GPU server's permit: held; a core shard's, median; a normalize proof's, median | 99.2 % of the proving time; 0.445 s; 0.221 s | 98.8 %; 0.438 s; 0.202 s | | derived from measured lines (section 7; `research/runs/M9-exit-test.md`, section 5) |
| GPU, mean over the samples; samples at 0 % | 75.3 %; 6 of 277 | 74.2 %; 4.6 % | | measured; derived |
| The proof | 1,272,789 bytes; **`VERIFIED` on this Mac by the second verifier, ten changed cases refused, refused by the first verifier for its program** (section 8) | | | measured |

Two models, two programs, two machines, one proof each: no ratio in this table is of one thing changed. With that said:

- **The proof took 1.498 times what GPT-2's proving time and the ratio of prover gas give** (derived, section 10), and
  the time per shard on the card was nearly the same on the two machines. What grew was the number of shards: 3.153
  times as many for 2.169 times the gas.
- **Why, as far as it was read** (`research/evidence/sp1-findings.md`, section H16; section 9 here): SP1 ends a shard
  when its trace area reaches a threshold, and charges 502 elements of trace for every word of memory that a shard
  touches for the first time. The check's one pass over a weight matrix goes column by column; for the head matrix of
  this model, 262,144 rows, each step of that pass touches three words that are new to the shard. 990 of the 1,873
  shards hold about 3.03 million cycles where the longest hold 7.66 million, and the difference in trace per cycle is
  3.04 such words a step (derived). SP1's prover gas counts these rows on another cadence, so it did not show it. That
  the prebuilt server runs the code that was read is not established; the lengths fit. The pass is existing code of
  `crates/check`, which M10 does not change: it is a lead for a later milestone, not measured further here.
- **From this proof, the full request projects to 5,673 s by prover gas and 6,130 s by cycles** (projected,
  section 10). It was not measured.

**What happened to the rest of part B** (times in UTC, 26 Nov 2026; from the logs of section 5 and from commands of
the session, which the record says where it quotes them):

| When | What |
|---|---|
| 10:04:01 | the driver `scripts/m10-gpu-runs.sh` starts the run of 16 + 16 tokens; its proof ends at 10:27:55, verified on the machine |
| 10:28:11 | the hints of the full request made on the machine, held to the bundle's line; the run of 512 + 512 tokens starts |
| 10:28 to 10:31 | the files of the first proof copied to this Mac and checked (section 3) |
| 11:29:21 | the last reading of the machine by a command of the session, kept in no file: 4,869 shards of the full request started, the last from clock unit 195,130,947,649; by the cycles of section 2 and the clock per cycle of section 9 that is roughly three quarters of the execution (a rough estimate) |
| after 11:30 | this Mac went to sleep and woke at 19:47; nothing the session had running on it ran in between |
| about 14:58 | the machine was stopped by the timer that the session had set on it for five hours after its start, with its disk kept. Whether the proof of the full request had ended is not known |
| 19:49 | the machine was asked to start again; it did not, no card being free on its host |
| 19:58 to 20:22 | a second machine (the second and last rental the owner had allowed) was rented and reached; the route to it lost 10 to 25 % of the packets and one stream carried 26 kB/s (commands of the session), so the bundle did not arrive; by the owner's decision it was given back, nothing having run on it |
| 20:34 to 20:40 | a third machine, which the owner then allowed, was reached over the same kind of route (25 kB/s on one stream; about 1 MB/s over 64 streams at once, which would have done); the owner dropped the attempt for the day and it was given back, nothing having run on it |

The first machine is stopped with its disk; if it starts again, the files of the full request can be copied off and the
proof, if there is one, verified here.

## What the exit test asks, and where it stands

| Asked for (`plan/BUILD-PLAN.md`, "Milestone M10") | State | Evidence |
|---|---|---|
| Two architectures, each proved on its full request by the same SP1, the same `crates/check` and the same verifier code, each verified on the laptop | **not met**: the second architecture is proved on 16 + 16 tokens only | section 8 |
| For the new one: fidelity; cycles and gas | met | section 2 |
| For the new one: the proving times, beside GPT-2's | 16 + 16 tokens only | sections 5 to 10 |
| The serving time and the multiple, beside GPT-2's | **not measured** | `scripts/serve-gemma3.py` and `scripts/serve-gemma3-gpu.sh` were written and never run on a GPU |
| The tamper cases | met | section 2 |
| The table of what it touched | met | sections 2 and 11 |
| GPT-2's program and key unchanged; `scripts/test-all.sh --quick` passes in a fresh clone | met | sections 2 and 12 |
| Every proof verified on the laptop with the new program's key, the 10 changed cases refused | met for the one proof there is | section 8 |

**Stop rules.** Fidelity below 80 %: did not fire (95.85 % at the first attempt). The full request at more than four
times GPT-2's cycles: did not fire (1.616). A proof that fails twice on a machine: no proof failed. "If something needs
the owner's decision, stop that part": this is where part B stands.

## Open, for the owner

1. **How to finish part B.** (a) Wait for the stopped machine to start again and copy its files off: a few minutes
   of rental if the proof of the full request is there; then the serving run and nothing else is missing. (b) Another
   rental: both proofs and the serving run again on another machine, about three hours. (c) Record M10 as it stands
   and go on. On 26 Nov 2026 (UTC) the owner said the milestone is to be completed and will take it up the next day.
2. **The serving files.** The plan has the model's files for serving copied to the rented machine from the laptop. Over
   a route like the second machine's that is not practical (575 MB). The machine could fetch them itself from the copy
   without a form, with no token, and check them against the pinned SHA-256: allowed?
3. **The pass over the head matrix** (above, and H16): worth a milestone? It changes a function of `crates/check`, and
   with it both programs and their keys.
4. Two things for runs that take hours: this Mac must stay awake, or the machine must do everything by itself and keep
   its results reachable; and a machine's route should be tried with a small file before anything depends on it.

## How to read it

- **Part A was recorded at commit `f6b2edd` (`f6b2edd326cad4b8cee7f8c53c54df43ed9c71e4`) of branch
  `m10-second-architecture-2026-11-26`**, in fresh clones: section 1 in one with nothing downloaded, section 2 in
  another, as it says. After that commit, `model/m5_proof.py` got one more line in `--chunks` and names no record of
  GPT-2 for a file without a proof of GPT-2 (commit `002e3d9`, with a test); sections 9 and 10 were run with it.
  Documents and this file were written after that. No program, specification or test of the models changed after
  `f6b2edd`.
- **The files of the machine** are in the ignored `out/m10/gpu`; section 3 lists them with their SHA-256. The proofs and
  the outputs of the proving commands are not tracked. Nothing of the rental is recorded: no provider, no host, no
  address, no price.
- Lines beginning with `$` are commands, run from the root of the clone; what follows is their output, with this
  Mac's paths replaced (`<repo>`, `~`, `<the working copy of this repository>`).
- Grades as in `README.md`. A figure "derived" is printed by a script in a section below; a "rough estimate" is not.

## Transcript
### 1. The set-up in an empty clone: the model's files downloaded and held to their hashes, the weights file made

A clone of the recorded commit with nothing downloaded, no Python environment and no build output. `scripts/m10-setup.sh`
downloads the files of the copy without a token (the two variables that could hold one were unset for the command),
checks each against the size and SHA-256 pinned in the script, asks Hugging Face what it publishes for Google's
repository, makes Google's `config.json` again, checks the tracked token ids against the tokenizer, and converts.
The commitment it prints is the one that every later section uses.

```
$ git clone -q <the working copy of this repository> zkvm-inference && cd zkvm-inference && git checkout -q m10-second-architecture-2026-11-26
$ git rev-parse HEAD
f6b2edd326cad4b8cee7f8c53c54df43ed9c71e4
$ ls attachments
README.md
$ env -u HF_TOKEN -u HUGGING_FACE_HUB_TOKEN scripts/m10-setup.sh

=== 1/6 Python environment convert/.venv (uv sync)
Using CPython 3.14.7 interpreter at: /opt/homebrew/opt/python@3.14/bin/python3.14
Creating virtual environment at: convert/.venv
   Building intgpt2 @ file://<repo>/convert
      Built intgpt2 @ file://<repo>/convert
Prepared 1 package in 436ms
Installed 40 packages in 580ms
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
 + sentencepiece==0.2.3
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
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 tokenizers 0.23.3 sentencepiece 0.2.3

=== 2/6 Gemma 3 270M, from unsloth/gemma-3-270m at revision edcf1fe394ee1168e7c5538afd104cfb1f7947e6, into attachments/raw/gemma3
model.safetensors         536223056 bytes  sha256 abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5  (downloaded)
tokenizer.model             4689074 bytes  sha256 1299c11d7cf632ef3b4e11937501358ada021bbdf7c47638d13c0ee982f2e79c  (downloaded)
config.json                    1372 bytes  sha256 7944b2cf8a011545b92c9158afef2cb681b076cace2e78eab350ec604a50ad82  (downloaded)
tokenizer.json             33384568 bytes  sha256 4667f2089529e8e7657cfb6d1c19910ae71ff5f28aa7ab2ff2763330affad795  (downloaded)
tokenizer_config.json       1155346 bytes  sha256 1233befa02fc7be3a6504c5ad20161f2f2b64009d232c3f6ba39e52afaaa0f76  (downloaded)
added_tokens.json                35 bytes  sha256 50b2f405ba56a26d4913fd772089992252d7f942123cc0a034d96424221ba946  (downloaded)
special_tokens_map.json         662 bytes  sha256 2f7b0adf4fb469770bb1490e3e35df87b1dc578246c5e7e6fc76ecf33213a397  (downloaded)

=== 3/6 what Hugging Face publishes for google/gemma-3-270m at revision 9b0cfec892e2bc2afd938c98eabe4e4a7b1e0ca1
model.safetensors: published sha256 abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5; pinned here: the same
tokenizer.model: published sha256 1299c11d7cf632ef3b4e11937501358ada021bbdf7c47638d13c0ee982f2e79c; pinned here: the same
config.json: published git blob id 48bf8ed00bfb682ff0d4713914e9934c85caae4f; pinned here: the same

=== 4/6 Google's config.json, made again from the copy's, and the folder the float reference loads
config.json made again: 1352 bytes, git blob id 48bf8ed00bfb682ff0d4713914e9934c85caae4f, sha256 8983343e5bfbf8e336d222a522a1d781443491e9de2d081b8856f8fd26ab6046
IDENTICAL: it has the git blob id that Hugging Face publishes for Google's config.json

=== 5/6 the tracked token ids are what the model's tokenizer gives
ok: tests/prompts/gemma3.prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1059 tokens, shortest 47, longest 58. The same ids from the tokenizer.json given.
ok: convert/calibration/gemma3.calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 743 tokens, shortest 48, longest 74. The same ids from the tokenizer.json given.
ok: tests/prompts/gemma3.long.tokens.txt is the first 1024 tokens of the texts of tests/prompts/gemma3.prompts.tokens.txt

=== 6/6 conversion to the integer weights file out/gemma3-int.bin
wrote out/gemma3-int.bin: 273120524 bytes, semantics intgemma3-v1
model commitment (SHA-256 of the file): 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
calibration: 12 texts, 743 tokens
report: out/gemma3-convert-report.json
the commitment equals the one recorded in tests/expected/gemma3-int.digests.txt

=== what is on disk now (du counts in powers of 1024)
783M	convert/.venv
550M	attachments/raw/gemma3
 273120524 out/gemma3-int.bin

M10 SET-UP DONE (wall time of this script: 109 s)
```
### 2. Part A: the exit test `scripts/m10-exit-test.sh`

In a second clone of the same commit, in which `attachments/raw` was a link to the folder of the working copy where the
session had first downloaded the files, and `.tools/protoc-29.4` a copy of the working copy's: the same files as
section 1 downloaded, as the SHA-256 that both sections print show. `scripts/m10-setup.sh` had run there first and found
the files in place; its lines, without the list of Python packages:

```
$ scripts/m10-setup.sh | grep -E '^(===|python |model.safetensors |tokenizer.model |config.json|IDENTICAL|ok: |wrote |model commitment|calibration:|the commitment equals|M10 SET-UP DONE)'
=== 1/6 Python environment convert/.venv (uv sync)
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 tokenizers 0.23.3 sentencepiece 0.2.3
=== 2/6 Gemma 3 270M, from unsloth/gemma-3-270m at revision edcf1fe394ee1168e7c5538afd104cfb1f7947e6, into attachments/raw/gemma3
model.safetensors         536223056 bytes  sha256 abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5  (already there)
tokenizer.model             4689074 bytes  sha256 1299c11d7cf632ef3b4e11937501358ada021bbdf7c47638d13c0ee982f2e79c  (already there)
config.json                    1372 bytes  sha256 7944b2cf8a011545b92c9158afef2cb681b076cace2e78eab350ec604a50ad82  (already there)
=== 3/6 what Hugging Face publishes for google/gemma-3-270m at revision 9b0cfec892e2bc2afd938c98eabe4e4a7b1e0ca1
config.json: published git blob id 48bf8ed00bfb682ff0d4713914e9934c85caae4f; pinned here: the same
=== 4/6 Google's config.json, made again from the copy's, and the folder the float reference loads
config.json made again: 1352 bytes, git blob id 48bf8ed00bfb682ff0d4713914e9934c85caae4f, sha256 8983343e5bfbf8e336d222a522a1d781443491e9de2d081b8856f8fd26ab6046
IDENTICAL: it has the git blob id that Hugging Face publishes for Google's config.json
=== 5/6 the tracked token ids are what the model's tokenizer gives
ok: tests/prompts/gemma3.prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1059 tokens, shortest 47, longest 58. The same ids from the tokenizer.json given.
ok: convert/calibration/gemma3.calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 743 tokens, shortest 48, longest 74. The same ids from the tokenizer.json given.
ok: tests/prompts/gemma3.long.tokens.txt is the first 1024 tokens of the texts of tests/prompts/gemma3.prompts.tokens.txt
=== 6/6 conversion to the integer weights file out/gemma3-int.bin
wrote out/gemma3-int.bin: 273120524 bytes, semantics intgemma3-v1
model commitment (SHA-256 of the file): 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
calibration: 12 texts, 743 tokens
the commitment equals the one recorded in tests/expected/gemma3-int.digests.txt
=== what is on disk now (du counts in powers of 1024)
M10 SET-UP DONE (wall time of this script: 21 s)
```

Then the exit test, whole. It was run twice in this clone. The first run, at commit `94f3b5f`, passed with the same
counts, cycles and prover gas, and printed two paths of this Mac (of its own log, by `model/m10_gemma3.py`, and of the
working copy's `protoc`); commit `f6b2edd` names a file as it was given, the clone got its own `protoc`, and this is the
second run. Between the two, `model/m10_gemma3.py --calibration` and its step here were added.

```
$ git rev-parse HEAD
f6b2edd326cad4b8cee7f8c53c54df43ed9c71e4
$ git status --short | wc -l
       0
$ scripts/m10-exit-test.sh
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
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ cargo --version
cargo 1.100.0 (3acc79c0c 2026-11-05)
$ cargo prove --version
cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)
$ rustc +succinct --version
rustc 1.96.0-dev
$ <repo>/.tools/protoc-29.4/bin/protoc --version
libprotoc 29.4
$ convert/.venv/bin/python -I -c 'import sys, numpy, torch, transformers, tokenizers, sentencepiece; print("python", sys.version.split()[0], "numpy", numpy.__version__, "torch", torch.__version__, "transformers", transformers.__version__, "tokenizers", tokenizers.__version__, "sentencepiece", sentencepiece.__version__)'
python 3.14.7 numpy 2.5.5 torch 2.15.0 transformers 5.24.0 tokenizers 0.23.3 sentencepiece 0.2.3
$ grep -A1 -E '^name = "(sp1-sdk|sp1-zkvm|sp1-verifier)"' crates/sp1/Cargo.lock crates/guest-gemma3/Cargo.lock crates/verifier-gemma3/Cargo.lock | grep version | sort | uniq -c
   1 crates/guest-gemma3/Cargo.lock-version = "6.10.0"
   2 crates/sp1/Cargo.lock-version = "6.10.0"
   1 crates/verifier-gemma3/Cargo.lock-version = "6.10.0"

## SPEC-0004 is written, and says Draft
$ grep -m1 '^Status: \*\*Draft\*\*' specs/SPEC-0004-integer-gemma3.md
Status: **Draft**, 26 Nov 2026. Not reviewed. It makes no security claim.
$ grep -c '^## ' specs/SPEC-0004-integer-gemma3.md
13

## Inputs: the model's files, the weights file, the tracked token ids
$ (cd attachments/raw/gemma3 && shasum -a 256 model.safetensors tokenizer.model ref/config.json tokenizer.json)
abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5  model.safetensors
1299c11d7cf632ef3b4e11937501358ada021bbdf7c47638d13c0ee982f2e79c  tokenizer.model
8983343e5bfbf8e336d222a522a1d781443491e9de2d081b8856f8fd26ab6046  ref/config.json
4667f2089529e8e7657cfb6d1c19910ae71ff5f28aa7ab2ff2763330affad795  tokenizer.json
$ grep -c -E '^(model.safetensors|tokenizer.model|config.json|tokenizer.json) ' scripts/m10-setup.sh
4
IDENTICAL: the four files have the SHA-256 that scripts/m10-setup.sh pins; the first two are those Hugging Face publishes for google/gemma-3-270m, and config.json is Google's, made again (research/evidence/gemma3-findings.md, G1)
$ wc -c attachments/raw/gemma3/model.safetensors out/gemma3-int.bin
 536223056 attachments/raw/gemma3/model.safetensors
 273120524 out/gemma3-int.bin
 809343580 total
$ convert/.venv/bin/python -I -m intgpt2.gemma3.tokens check --tokenizer-model attachments/raw/gemma3/tokenizer.model --tokenizer-json attachments/raw/gemma3/tokenizer.json --text tests/prompts/prompts.json --out tests/prompts/gemma3.prompts.tokens.txt --min-tokens 32
ok: tests/prompts/gemma3.prompts.tokens.txt holds the token ids of tests/prompts/prompts.json: 20 texts, 1059 tokens, shortest 47, longest 58. The same ids from the tokenizer.json given.
$ convert/.venv/bin/python -I -m intgpt2.gemma3.tokens check --tokenizer-model attachments/raw/gemma3/tokenizer.model --tokenizer-json attachments/raw/gemma3/tokenizer.json --text convert/calibration/calibration.json --out convert/calibration/gemma3.calibration.tokens.txt
ok: convert/calibration/gemma3.calibration.tokens.txt holds the token ids of convert/calibration/calibration.json: 12 texts, 743 tokens, shortest 48, longest 74. The same ids from the tokenizer.json given.
$ convert/.venv/bin/python -I -m intgpt2.gemma3.tokens long --tokens tests/prompts/gemma3.prompts.tokens.txt --out tests/prompts/gemma3.long.tokens.txt --check
ok: tests/prompts/gemma3.long.tokens.txt is the first 1024 tokens of the texts of tests/prompts/gemma3.prompts.tokens.txt

## Build: the native command, the SP1 side, which compiles both guests for RISC-V, and the two verifiers, which are one source
$ cargo build --release 2>&1 | tail -1
    Finished `release` profile [optimized] target(s) in 0.01s
$ (cd crates/sp1 && cargo build --release --locked 2>&1 | grep -E '^(warning: intgpt2-sp1|error|    Finished)')
warning: intgpt2-sp1@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: intgpt2-sp1@0.1.0: intgpt2-guest built at 2026-11-26 15:40:24
warning: intgpt2-sp1@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: intgpt2-sp1@0.1.0: intgemma3-guest built at 2026-11-26 15:40:34
    Finished `release` profile [optimized] target(s) in 0.55s
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.13s
$ env -u PROTOC cargo build --release --locked --manifest-path crates/verifier-gemma3/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)'
    Finished `release` profile [optimized] target(s) in 0.05s
$ target/release/intgpt2 commit --weights out/gemma3-int.bin
917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df

## The two guest programs. The first, of the integer GPT-2, must still be the recorded one
$ crates/sp1/target/release/intgpt2-sp1 program | tee out/m10/program-gpt2.txt
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the guest program of the integer GPT-2 is the recorded one (crates/verifier/program.txt), and its runs are in research/runs/M7-exit-test.md
$ crates/sp1/target/release/intgpt2-sp1 vkey > out/m10/vkey-gpt2.txt && cmp out/m10/vkey-gpt2.txt crates/verifier/program.txt && echo 'IDENTICAL: its verifying key is the one the first verifier has'
IDENTICAL: its verifying key is the one the first verifier has
$ git diff --stat a8e8ad0 HEAD -- crates/guest crates/claim crates/verifier/src crates/verifier/program.txt | tail -1; echo "(no line above: nothing under crates/guest, crates/claim, crates/verifier/src or its program.txt changed since milestone M10 started)"
(no line above: nothing under crates/guest, crates/claim, crates/verifier/src or its program.txt changed since milestone M10 started)

## The second, of the integer Gemma 3
$ crates/sp1/target/release/intgpt2-sp1 program --arch gemma3 | tee out/m10/program-gemma3.txt
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
$ crates/sp1/target/release/intgpt2-sp1 vkey --arch gemma3 > out/m10/vkey-gemma3.txt && cmp out/m10/vkey-gemma3.txt crates/verifier-gemma3/program.txt && grep -v '^#' out/m10/vkey-gemma3.txt && echo 'IDENTICAL: its verifying key is the one the second verifier has'
sp1 6.10.0
circuit v6.1.0
elf_bytes 218040
elf_sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
vkey_hash 13a5eda9 6851aa27 301b9923 1c30db7d 30fe2e60 07d42c80 0993e28f 303ef181
vkey_bytes32 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
IDENTICAL: its verifying key is the one the second verifier has
$ crates/verifier-gemma3/target/release/intgpt2-verify program | cmp - crates/verifier-gemma3/program.txt && crates/verifier/target/release/intgpt2-verify program | cmp - crates/verifier/program.txt && echo 'each verifier has its own program file built in'
each verifier has its own program file built in
$ for f in lib main program request; do cmp crates/verifier/src/$f.rs crates/verifier-gemma3/src/$f.rs && readlink crates/verifier-gemma3/src/$f.rs; done
../../verifier/src/lib.rs
../../verifier/src/main.rs
../../verifier/src/program.rs
../../verifier/src/request.rs

## Tests of the second architecture that need no download: the Rust forward pass against the vectors and the synthetic models of the NumPy reference; the host commands, the witness against the hints of the NumPy forward pass, the order of the hints written from SPEC-0004 against the forward pass, a sweep over every hint and the tamper cases, natively; the hint count that crates/check takes from a model's sizes
$ cargo test --release -p intgemma3-model 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test invalid_weights_files_are_rejected ... ok
test bad_input_is_rejected ... ok
test rotation ... ok
test greedy_equals_repeated_full_passes ... ok
test weights_inside_a_window_and_hidden_values ... ok
test rms_norm ... ok
test the_products_are_those_the_shape_states ... ok
test the_tracked_greedy_replies ... ok
test a_position_does_not_depend_on_later_tokens ... ok
test every_logit_and_every_stage_equals_the_numpy_reference ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
$ cargo test --release -p intgpt2-host --test gemma3 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at'
test the_order_has_the_number_of_hints_of_gemma_3_270m ... ok
test the_magic_names_the_architecture ... ok
test the_native_check_refuses_the_claims_of_the_other_architecture ... ok
test the_order_written_out_from_the_specification_is_the_order_of_the_forward_pass ... ok
test make_request_writes_the_recorded_greedy_reply ... ok
test digests_and_greedy_replies_equal_the_numpy_reference ... ok
test every_tamper_case_ends_natively_as_expected ... ok
test the_witness_writes_the_hints_of_the_numpy_reference ... ok
test every_changed_hint_is_rejected_by_the_check_of_its_place ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.03s
$ cargo test --release -p intgpt2-check --lib 2>&1 | grep -E 'shape_tests|^test result: .* [1-9][0-9]* passed|FAILED'
test request::shape_tests::the_count_of_another_shape ... ok
test request::shape_tests::the_count_from_the_shape_of_the_integer_gpt2_is_the_count_of_its_config ... ok
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The same in Python: the NumPy reference against plain integers, the window, the check a second time in Python, the tracked fixtures and vectors
$ convert/.venv/bin/python -I -m unittest discover -s convert/tests -p 'test_gemma3.py' 2>&1 | tail -3
Ran 21 tests in 12.975s

OK

## In the guest, on the synthetic models: the first program is still the recorded one; the second is built like the first; both modes equal the native forward pass; each guest refuses the claims of the other; the 29 tamper cases and a seeded sample of changed hints
$ (cd crates/sp1 && cargo test --release --test gemma3 --test program 2>&1 | grep -E '^test [a-z_0-9:]+ \.\.\.|^test result: .* [1-9][0-9]* passed|FAILED|panicked at')
test the_second_verifier_is_the_first_one_with_another_program_file ... ok
test the_second_program_is_another_program_with_its_own_file ... ok
test the_inputs_say_which_program_runs ... ok
test the_program_of_the_integer_gpt2_is_still_the_recorded_one ... ok
test the_second_guest_is_built_like_the_first ... ok
test each_guest_refuses_the_claims_and_files_of_the_other ... ok
test the_program_file_of_the_second_verifier_is_what_this_build_gives ... ok
test both_modes_equal_the_native_forward_pass_on_the_synthetic_models ... ok
test every_tamper_case_ends_as_expected_on_the_synthetic_models ... ok
test a_seeded_sample_of_changed_hints_stops_the_guest_at_the_check_of_its_place ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.60s
test the_guest_reaches_its_crates_through_links_inside_its_workspace ... ok
test the_guest_workspace_repeats_the_package_keys_of_the_top_level_workspace ... ok
test the_guest_program_names_its_sources_the_fixed_way ... ok
test the_program_line_names_the_program_this_crate_runs ... ok
test the_guest_program_holds_no_path_of_this_machine ... ok
test the_program_file_of_the_verifier_is_what_this_build_gives ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s

## Three implementations agree bit for bit on the real model: the 20 prompts, every stage
$ convert/.venv/bin/python -I -m intgpt2.run digests --weights out/gemma3-int.bin --tokens tests/prompts/gemma3.prompts.tokens.txt --layers > out/m10/numpy-digests.txt
$ target/release/intgpt2 digests --weights out/gemma3-int.bin --tokens tests/prompts/gemma3.prompts.tokens.txt --layers > out/m10/rust-digests.txt
intgpt2 digests: 20 sequences, 1059 prompt positions, 14 threads, 4.48 s (weights file read before the clock started)
$ cmp out/m10/numpy-digests.txt out/m10/rust-digests.txt && echo 'IDENTICAL: every digest of the NumPy run equals that of the Rust run'
IDENTICAL: every digest of the NumPy run equals that of the Rust run
$ grep -c '^stage' out/m10/rust-digests.txt
740
$ grep -v '^stage' out/m10/rust-digests.txt | sed -n '1,4p;$p'
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
prompt p01 tokens 52 logits 499675bc1981e841e652ce7d42b381295f73cf1dddccb88e7bc924f6abbcafbd top 2083c863a12042e4da14331064bd626a314b63fa4617850d47440b81fc0630b3
total sequences 20 positions 1059 logits 277610496

## The same for the greedy replies of 16 tokens
$ convert/.venv/bin/python -I -m intgpt2.run greedy --weights out/gemma3-int.bin --tokens tests/prompts/gemma3.prompts.tokens.txt --new 16 > out/m10/numpy-greedy.txt
$ target/release/intgpt2 greedy --weights out/gemma3-int.bin --tokens tests/prompts/gemma3.prompts.tokens.txt --new 16 > out/m10/rust-greedy.txt
intgpt2 greedy: 20 sequences, 1059 prompt positions, 14 threads, 3.09 s (weights file read before the clock started)
$ cmp out/m10/numpy-greedy.txt out/m10/rust-greedy.txt && echo 'IDENTICAL: the greedy replies of the NumPy run equal those of the Rust run'
IDENTICAL: the greedy replies of the NumPy run equal those of the Rust run

## The same for one sequence of 1,024 tokens, twice the window of a local block
$ convert/.venv/bin/python -I -m intgpt2.run digests --weights out/gemma3-int.bin --tokens tests/prompts/gemma3.long.tokens.txt --layers > out/m10/numpy-long.txt
$ target/release/intgpt2 digests --weights out/gemma3-int.bin --tokens tests/prompts/gemma3.long.tokens.txt --layers > out/m10/rust-long.txt
intgpt2 digests: 1 sequences, 1024 prompt positions, 14 threads, 4.24 s (weights file read before the clock started)
$ cmp out/m10/numpy-long.txt out/m10/rust-long.txt && echo 'IDENTICAL: every digest of the NumPy run equals that of the Rust run'
IDENTICAL: every digest of the NumPy run equals that of the Rust run
$ grep -v '^stage' out/m10/rust-long.txt | tail -2
prompt long1024 tokens 1024 logits 572b9c850303c6ece436703990bc486683519d57f1cd737db13d9787d8638364 top 36f362e1b06f4daf1d931d433e7765e1a9fdb673d7513b4cb4f81716b24098f7
total sequences 1 positions 1024 logits 268435456

## Against the digests recorded on the development machine (tests/expected/)
$ grep -v '^stage' out/m10/rust-digests.txt | cmp - tests/expected/gemma3-int.digests.txt && echo 'same weights file as recorded, same digests on the 20 prompts'
same weights file as recorded, same digests on the 20 prompts
$ grep -v '^stage' out/m10/rust-long.txt | cmp - tests/expected/gemma3-int.long.digests.txt && echo 'same digests on the 1,024-token sequence'
same digests on the 1,024-token sequence
$ cmp out/m10/rust-greedy.txt tests/expected/gemma3-int.greedy.txt && echo 'same greedy replies'
same greedy replies

## The float copy of the converter and the window of the local blocks, against transformers; the token ids against the model's tokenizer
$ convert/.venv/bin/python -I -m unittest discover -s convert/tests_download -p 'test_gemma3.py' 2>&1 | grep -v 'Redirects are currently' | tail -3
Ran 8 tests in 15.096s

OK

## Fidelity: top-token agreement with the float model, teacher-forced, every position of the 20 prompts
$ convert/.venv/bin/python -I -m intgpt2.gemma3.floatref --model-dir attachments/raw/gemma3/ref --prompts tests/prompts/gemma3.prompts.tokens.txt --reply-tokens 16 --out out/m10/float-ref.json 2>&1 | grep -v 'Redirects are currently'
wrote out/m10/float-ref.json: 20 prompts, 1059 positions, 16 greedy tokens each (torch 2.15.0, transformers 5.24.0)
$ convert/.venv/bin/python -I -m intgpt2.fidelity --weights out/gemma3-int.bin --prompts tests/prompts/gemma3.prompts.tokens.txt --float out/m10/float-ref.json --json out/m10/fidelity.json --fail-below 80
model commitment: 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
float reference:  published Gemma 3 270M, bfloat16 weights widened to float32, PyTorch on CPU (torch 2.15.0, transformers 5.24.0)

prompt  positions  agree  share      reply: same tokens  leading  identical
p01            52     49    94.23 %          16 of 16       16  yes
p02            53     52    98.11 %          16 of 16       16  yes
p03            50     49    98.00 %          16 of 16       16  yes
p04            51     49    96.08 %          12 of 16       12  no
p05            50     49    98.00 %          16 of 16       16  yes
p06            58     57    98.28 %           8 of 16        8  no
p07            54     52    96.30 %          16 of 16       16  yes
p08            47     45    95.74 %          16 of 16       16  yes
p09            50     50   100.00 %          16 of 16       16  yes
p10            51     47    92.16 %           3 of 16        3  no
p11            55     53    96.36 %          16 of 16       16  yes
p12            53     53   100.00 %          16 of 16       16  yes
p13            51     49    96.08 %          16 of 16       16  yes
p14            53     52    98.11 %          13 of 16       12  no
p15            55     51    92.73 %          12 of 16        0  no
p16            54     46    85.19 %           0 of 16        0  no
p17            56     55    98.21 %           5 of 16        5  no
p18            57     57   100.00 %           2 of 16        2  no
p19            54     53    98.15 %          16 of 16       16  yes
p20            55     47    85.45 %          16 of 16       16  yes

FIDELITY top-token agreement, teacher-forced, every position: 1015 of 1059 = 95.85 % (counts measured, percentage derived)
FIDELITY lowest prompt: p16, 46 of 54 = 85.19 %
FIDELITY first position of a prompt (one token of context): 20 of 20 agree
SECONDARY greedy replies of 16 tokens: 12 of 20 prompts identical = 60.00 %
SECONDARY greedy replies: 247 of 320 reply positions hold the same token = 77.19 %
SECONDARY greedy replies: 234 of 320 matched leading tokens = 73.12 %
DIAGNOSTIC values changed by a clamp, over all teacher-forced passes and greedy replies: residual 0, norm_in 0, query 0, key 0, value 0, gelu_in 0, up 0, activation 9, logit 0
THRESHOLD 80 %: top-token agreement is not below it

## The requests: 16 prompt tokens of the first prompt and 512 of the long sequence, each with the integer model's own greedy reply
$ target/release/intgpt2 make-request --weights out/gemma3-int.bin --tokens tests/prompts/gemma3.prompts.tokens.txt --id p01 --prompt 16 --new 16 > out/m10/gemma3-16x16.txt
$ grep -v '^#' out/m10/gemma3-16x16.txt
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
prompt 2 818 40916 2378 506 9884 657 38306 236764 532 63338 15032 657 506 9459 607
reply 496 14819 580 1116 3392 236761 108 236913 236777 236858 236757 1771 531 506 7642 2130
$ target/release/intgpt2 make-request --weights out/gemma3-int.bin --tokens tests/prompts/gemma3.long.tokens.txt --id long1024 --prompt 512 --new 512 > out/m10/gemma3-512x512.txt
$ cmp out/m10/gemma3-16x16.txt tests/requests/gemma3-16x16.txt && cmp out/m10/gemma3-512x512.txt tests/requests/gemma3-512x512.txt && echo 'IDENTICAL: the requests made from this weights file are the tracked requests'
IDENTICAL: the requests made from this weights file are the tracked requests

## 16 + 16 tokens: the witness, then the guest in mode checked in SP1's executor
$ target/release/intgpt2 witness --weights out/gemma3-int.bin --request out/m10/gemma3-16x16.txt --out out/m10/hints-16x16.bin 2>&1
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 16 reply 16 logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225 values 4194304
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
reply is the greedy reply: yes
intgpt2 witness: 32 positions, 14 threads, 1.10 s (weights file read before the clock started; writing out/m10/hints-16x16.bin included)
$ target/release/intgpt2 request --weights out/gemma3-int.bin --request out/m10/gemma3-16x16.txt 2>&1
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 16 reply 16 logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225 values 4194304
reply is the greedy reply: yes
attention weights 38016 zero 1197
intgpt2 request: 32 positions, 14 threads, 1.03 s (weights file read before the clock started)
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gemma3-int.bin --request out/m10/gemma3-16x16.txt --mode checked --hints out/m10/hints-16x16.bin 2>&1
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
native check of the hints, as the guest makes it:
hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
seed 84a132b31e35d5d222f6b4b3bf2070c47d5d09233d534a173285567cfd8050db
checked logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
CHECKED hints=8803456 challenges=407296 weight_pass=268042240 linear_rows=10692608 attention=2435328
guest: exit code 0, 220 bytes of public values
guest standard error: hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
native: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
native: sha256 of the logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
native: attention weights 38016 zero 1197
check: public values are the claim as given: 188 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 16 tokens
check: digest of the logits equals native: e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c; the native logits have the sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
check: the logits of the native run with hinted products are those of the native run: sha256 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
REGION argmax cycles=50331553 calls=1
REGION challenges-1-attn cycles=10761131 calls=18
REGION challenges-2-scores cycles=920352 calls=72
REGION challenges-3-mix cycles=7194661 calls=72
REGION challenges-4-proj cycles=4487468 calls=18
REGION challenges-5-fc cycles=28686083 calls=18
REGION challenges-6-mlp-proj cycles=4487250 calls=18
REGION challenges-7-head cycles=101974365 calls=1
REGION commit cycles=1527 calls=1
REGION derive-seed cycles=3964 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=5796686413 calls=1
REGION hash-hints cycles=58689943 calls=1
REGION hash-weights cycles=930317919 calls=1
REGION load-weights cycles=22822025 calls=1
REGION logits-digest cycles=27962257 calls=1
REGION other-after-1-attn cycles=49424780 calls=54
REGION other-after-2-scores cycles=1349393 calls=216
REGION other-after-3-mix cycles=16879090 calls=216
REGION other-after-4-proj cycles=37529497 calls=54
REGION other-after-5-fc cycles=69969211 calls=54
REGION other-after-6-mlp-proj cycles=41077765 calls=54
REGION other-after-7-head cycles=54526717 calls=1
REGION other-embedding cycles=1226830 calls=3
REGION product-1-attn cycles=371438283 calls=54
REGION product-2-scores cycles=42275619 calls=216
REGION product-3-mix cycles=30582010 calls=216
REGION product-4-proj cycles=247340714 calls=54
REGION product-5-fc cycles=978449949 calls=54
REGION product-6-mlp-proj cycles=482956437 calls=54
REGION product-7-head cycles=3371650161 calls=1
REGION take-1-attn cycles=1329642 calls=54
REGION take-2-scores cycles=69120 calls=216
REGION take-3-mix cycles=896832 calls=216
REGION take-4-proj cycles=555498 calls=54
REGION take-5-fc cycles=3541482 calls=54
REGION take-6-mlp-proj cycles=555498 calls=54
REGION take-7-head cycles=6291503 calls=1
REGION weight-pass-1-attn cycles=336746350 calls=18
REGION weight-pass-4-proj cycles=225004950 calls=18
REGION weight-pass-5-fc cycles=897079090 calls=18
REGION weight-pass-6-mlp-proj cycles=450004059 calls=18
REGION weight-pass-7-head cycles=3187701413 calls=1
OPCODE ADD 1988086097
OPCODE ADDI 736812188
OPCODE LD 617019413
OPCODE MUL 579996118
OPCODE SLTU 564703931
OPCODE MULHSU 562340352
OPCODE BLTU 295472838
OPCODE LB 268062720
OPCODE OR 235298673
OPCODE AND 201356876
OPCODE SRL 187263382
OPCODE SD 145330728
OPCODE SLL 129820473
OPCODE SW 64480146
OPCODE LW 57552777
OPCODE SRLW 50401498
OPCODE LWU 39027824
OPCODE BNE 28387881
OPCODE SRA 23224864
OPCODE BLT 20404398
OPCODE BEQ 19350917
OPCODE ECALL 11113150
OPCODE BGE 10565917
OPCODE JAL 9974929
OPCODE ADDW 9175793
OPCODE LUI 7576633
OPCODE SUB 6464342
OPCODE LBU 5083249
OPCODE SB 4278027
OPCODE XOR 4019745
OPCODE JALR 1693307
OPCODE BGEU 1534742
OPCODE AUIPC 865420
OPCODE MULHU 205414
OPCODE DIV 7504
OPCODE DIVU 6849
OPCODE SUBW 2320
OPCODE REMU 487
OPCODE SH 437
OPCODE SLLW 109
OPCODE LH 2
SYSCALL POSEIDON2 2166296
SYSCALL SHA_COMPRESS 4471165
SYSCALL SHA_EXTEND 4471165
RESULT execute mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=6886962470 gas=9429216220 wall_s=62.770 checks_passed=5
       67.08 real       134.72 user         2.81 sys
          9644523520  maximum resident set size
          9535086080  peak memory footprint

## 512 + 512 tokens, the full request: the witness, then the guest in mode checked in SP1's executor
$ /usr/bin/time -l target/release/intgpt2 witness --weights out/gemma3-int.bin --request out/m10/gemma3-512x512.txt --out out/m10/hints-512x512.bin 2>&1
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 512 reply 512 logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97 values 134217728
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 14 threads, 6.37 s (weights file read before the clock started; writing out/m10/hints-512x512.bin included)
        6.40 real        15.31 user         0.52 sys
          3117744128  maximum resident set size
          2878540464  peak memory footprint
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execute --weights out/gemma3-int.bin --request out/m10/gemma3-512x512.txt --mode checked --hints out/m10/hints-512x512.bin 2>&1
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
native check of the hints, as the guest makes it:
hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
seed 97ae5d677df1f1bb4c0cd14877478ec06fcdd0d7328a9d3b42a7f7125379183f
checked logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
CHECKED hints=318279680 challenges=478720 weight_pass=268042240 linear_rows=342163456 attention=151068672
guest: exit code 0, 4188 bytes of public values
guest standard error: hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
native: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
native: sha256 of the logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
native: attention weights 37785600 zero 17593766
check: public values are the claim as given: 4156 bytes, then a digest of 32 bytes
check: reply accepted by the guest is the native greedy reply: 512 tokens
check: digest of the logits equals native: 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a; the native logits have the sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
check: digest of the hints of the guest (SP1's Poseidon2) equals the native one: 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
check: the logits of the native run with hinted products are those of the native run: sha256 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
REGION argmax cycles=1610613375 calls=1
REGION challenges-1-attn cycles=10761342 calls=18
REGION challenges-2-scores cycles=28705369 calls=72
REGION challenges-3-mix cycles=7195162 calls=72
REGION challenges-4-proj cycles=4487555 calls=18
REGION challenges-5-fc cycles=28686364 calls=18
REGION challenges-6-mlp-proj cycles=4487532 calls=18
REGION challenges-7-head cycles=101974365 calls=1
REGION commit cycles=15043 calls=1
REGION derive-seed cycles=43308 calls=1
REGION empty cycles=6 calls=1
REGION forward cycles=24852831091 calls=1
REGION hash-hints cycles=2121864769 calls=1
REGION hash-weights cycles=930317919 calls=1
REGION load-weights cycles=22822025 calls=1
REGION logits-digest cycles=894785083 calls=1
REGION other-after-1-attn cycles=1600100730 calls=54
REGION other-after-2-scores cycles=943224290 calls=216
REGION other-after-3-mix cycles=538694528 calls=216
REGION other-after-4-proj cycles=1185686276 calls=54
REGION other-after-5-fc cycles=2227794321 calls=54
REGION other-after-6-mlp-proj cycles=1301240387 calls=54
REGION other-after-7-head cycles=1744839247 calls=1
REGION other-embedding cycles=38911161 calls=3
REGION product-1-attn cycles=1113052010 calls=54
REGION product-2-scores cycles=2059915867 calls=216
REGION product-3-mix cycles=1409548680 calls=216
REGION product-4-proj cycles=800394636 calls=54
REGION product-5-fc cycles=2611435278 calls=54
REGION product-6-mlp-proj cycles=1365132637 calls=54
REGION product-7-head cycles=5912851086 calls=1
REGION take-1-attn cycles=42469866 calls=54
REGION take-2-scores cycles=56690496 calls=216
REGION take-3-mix cycles=28323648 calls=216
REGION take-4-proj cycles=17697258 calls=54
REGION take-5-fc cycles=113248746 calls=54
REGION take-6-mlp-proj cycles=17697258 calls=54
REGION take-7-head cycles=201326639 calls=1
REGION weight-pass-1-attn cycles=336746618 calls=18
REGION weight-pass-4-proj cycles=225004897 calls=18
REGION weight-pass-5-fc cycles=897079370 calls=18
REGION weight-pass-6-mlp-proj cycles=450004297 calls=18
REGION weight-pass-7-head cycles=3187701394 calls=1
OPCODE ADD 5902081167
OPCODE ADDI 5383244976
OPCODE MUL 2144364513
OPCODE LD 2030470263
OPCODE LW 2011897296
OPCODE SLTU 1568052951
OPCODE MULHSU 1522548736
OPCODE SW 1015290706
OPCODE SRA 795950336
OPCODE BLTU 739320615
OPCODE SD 713015286
OPCODE BNE 706840573
OPCODE BLT 681622766
OPCODE AND 657758951
OPCODE BEQ 627812080
OPCODE OR 569937299
OPCODE SLL 532542006
OPCODE SRLW 490634982
OPCODE SRL 422896183
OPCODE JAL 340866856
OPCODE BGE 338099196
OPCODE ADDW 269222641
OPCODE LB 268697600
OPCODE SUB 216433591
OPCODE LUI 212111350
OPCODE XOR 128032684
OPCODE ECALL 84434764
OPCODE LWU 39887896
OPCODE SB 5155291
OPCODE LBU 5090409
OPCODE BGEU 3402083
OPCODE JALR 3306743
OPCODE AUIPC 1675634
OPCODE MULHU 272029
OPCODE DIV 240128
OPCODE DIVU 168049
OPCODE SUBW 74240
OPCODE SLLW 605
OPCODE REMU 487
OPCODE SH 437
OPCODE LH 2
SYSCALL POSEIDON2 75416238
SYSCALL SHA_COMPRESS 4507001
SYSCALL SHA_EXTEND 4507001
RESULT execute mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=30433454400 gas=38556036711 wall_s=240.450 checks_passed=5
      312.71 real       637.76 user        20.14 sys
         13171589120  maximum resident set size
         19678837376  peak memory footprint

## The tamper cases on the request of 16 + 16 tokens, natively
$ crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gemma3-int.bin --request out/m10/gemma3-16x16.txt --native 2>&1
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 16 reply 16
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
NATIVE 01 pass weight-first-byte | change: the first byte of the weights file (offset 0 of 273120524) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim
NATIVE 02 pass weight-middle-byte | change: the byte in the middle of the weights file (offset 136560262 of 273120524) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim
NATIVE 03 pass weight-last-byte | change: the last byte of the weights file (offset 273120523 of 273120524) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim
NATIVE 04 pass hints-one-byte-short | change: the last byte of the hints left out: 35213823 bytes | expected: hints: not a whole number of 32-bit values | native: hints: not a whole number of 32-bit values
NATIVE 05 pass hints-one-value-short | change: the last hinted value left out: 8803455 values | expected: length of the hints: 8803455 values where the request implies 8803456 | native: length of the hints: 8803455 values where the request implies 8803456
NATIVE 06 pass hints-one-value-long | change: one value more, a zero, after the last: 8803457 values | expected: length of the hints: 8803457 values where the request implies 8803456 | native: length of the hints: 8803457 values where the request implies 8803456
NATIVE 07 pass hint-first-value | change: the first hinted value (hint 0: product 1 (query, key and value), block 0, head 0, position 0, entry 0) plus 1 | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0
NATIVE 08 pass hint-absorbed | change: hint 11521 (product 1 (query, key and value), block 0, head 0, position 7, entry 769) plus 1, a change that the requantisation rounds away: the operands of every product, the residual stream and every logit stay as they were, so nothing but the check can notice it | expected: check: product 1 (query, key and value), block 0, head 0, position 7 | native: check: product 1 (query, key and value), block 0, head 0, position 7
NATIVE 09 pass hints-neighbours-exchanged | change: hints 768 and 769 exchanged, two neighbours among the results of one position (product 1 (query, key and value), block 0, head 0, position 0, entry 768) | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0
NATIVE 10 pass hints-far-apart-exchanged | change: hints 2 and 8803453 exchanged (product 1 (query, key and value), block 0, head 0, position 0, entry 2; and product 6 (second MLP matrix), block 17, head 0, position 31, entry 637): the first of the two is the first check to fail | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0
NATIVE 11 pass prompt-first-token-old-hints | change: prompt token 0 changed from 2 to 3; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0
NATIVE 12 pass hint-product-1 | change: hint 122056 (product 1 (query, key and value), block 1, head 0, position 1, entry 1000) plus 1 | expected: check: product 1 (query, key and value), block 1, head 0, position 1 | native: check: product 1 (query, key and value), block 1, head 0, position 1
NATIVE 13 pass hint-product-2 | change: hint 509047 (product 2 (scores), block 4, head 2, position 3, entry 1) minus 1 | expected: check: product 2 (scores), block 4, head 2, position 3 | native: check: product 2 (scores), block 4, head 2, position 3
NATIVE 14 pass hint-product-3 | change: hint 861464 (product 3 (mix), block 7, head 0, position 6, entry 128) plus 1 | expected: check: product 3 (mix), block 7, head 0, position 6 | native: check: product 3 (mix), block 7, head 0, position 6
NATIVE 15 pass hint-product-4 | change: hint 1239260 (product 4 (projection), block 10, head 0, position 8, entry 60) minus 1 | expected: check: product 4 (projection), block 10, head 0, position 8 | native: check: product 4 (projection), block 10, head 0, position 8
NATIVE 16 pass hint-product-5 | change: hint 1651391 (product 5 (first MLP matrix), block 13, head 0, position 11, entry 4095) plus 1 | expected: check: product 5 (first MLP matrix), block 13, head 0, position 11 | native: check: product 5 (first MLP matrix), block 13, head 0, position 11
NATIVE 17 pass hint-product-6 | change: hint 2030565 (product 6 (second MLP matrix), block 16, head 0, position 13, entry 5) minus 1 | expected: check: product 6 (second MLP matrix), block 16, head 0, position 13 | native: check: product 6 (second MLP matrix), block 16, head 0, position 13
NATIVE 18 pass prompt-last-token-old-hints | change: prompt token 15 (the last) changed from 607 to 608; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 15 | native: check: product 1 (query, key and value), block 0, head 0, position 15
NATIVE 19 pass reply-first-token-old-hints | change: reply token 0 (the first; it is the input of position 16) changed from 496 to 497; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 16 | native: check: product 1 (query, key and value), block 0, head 0, position 16
NATIVE 20 pass reply-middle-token-old-hints | change: reply token 8 (the middle; it is the input of position 24) changed from 236777 to 236778; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 24 | native: check: product 1 (query, key and value), block 0, head 0, position 24
NATIVE 21 pass hint-product-7 | change: hint 6692224 (product 7 (output head), block 18, head 0, position 23, entry 131072) with its top bit flipped | expected: check: product 7 (output head), block 18, head 0, position 23 | native: check: product 7 (output head), block 18, head 0, position 23
NATIVE 22 pass reply-last-token-old-hints | change: reply token 15 (the last; it is the input of position 31) changed from 2130 to 2131; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 31 | native: check: product 1 (query, key and value), block 0, head 0, position 31
NATIVE 23 pass hint-last-value | change: the last hinted value (hint 8803455: product 6 (second MLP matrix), block 17, head 0, position 31, entry 639) minus 1 | expected: check: product 6 (second MLP matrix), block 17, head 0, position 31 | native: check: product 6 (second MLP matrix), block 17, head 0, position 31
NATIVE 24 pass prompt-token-hints-made-again | change: prompt token 15 changed from 607 to 608; the hints made again by the witness for the changed prompt and the old reply. The greedy reply to the changed prompt has token 2560 where the old reply has 496, at reply token 0 | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it
NATIVE 25 pass reply-first-token-hints-made-again | change: reply token 0 (the first) changed from 496 to 497; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it
NATIVE 26 pass reply-middle-token-hints-made-again | change: reply token 8 (the middle) changed from 236777 to 236778; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 8 is not the top token of the logits before it | native: top-token rule: reply token 8 is not the top token of the logits before it
NATIVE 27 pass reply-last-token-hints-made-again | change: reply token 15 (the last) changed from 2130 to 2131; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 15 is not the top token of the logits before it | native: top-token rule: reply token 15 is not the top token of the logits before it
NATIVE 28 pass another-model-with-its-own-commitment | change: the byte at offset 273120523 of the weights file has its lowest bit flipped, the commitment of the claim is the SHA-256 of the changed file, and the hints are made again: a request about another model, whose greedy reply to this prompt is the same reply. Not a rejection: this shows what the guest cannot refuse | expected: accepted | native: accepted
NATIVE 29 pass control | change: nothing changed: the honest request under the same harness | expected: accepted | native: accepted
NATIVE cases=29 passed=29 failed=0
intgpt2-sp1 tamper --native: 29 cases natively, 67.41 s (making the cases included)

## The same cases through the guest
$ /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tamper --weights out/gemma3-int.bin --request out/m10/gemma3-16x16.txt 2>&1 | tee out/m10/tamper.txt
request prompt 16 reply 16 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
tamper cases: 29 of 29, each run natively and in the guest in mode checked, with gas estimation on
CASE 01 pass weight-first-byte | change: the first byte of the weights file (offset 0 of 273120524) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:359:5: the SHA-256 of the weights file is not the model commitment | cycles=930323555 gas=3464599138 wall_s=13.1
CASE 02 pass weight-middle-byte | change: the byte in the middle of the weights file (offset 136560262 of 273120524) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:359:5: the SHA-256 of the weights file is not the model commitment | cycles=930323555 gas=3464599138 wall_s=13.0
CASE 03 pass weight-last-byte | change: the last byte of the weights file (offset 273120523 of 273120524) has its lowest bit flipped; claim and hints as they were | expected: commitment: the SHA-256 of the weights file is not the commitment of the claim | native: commitment: the SHA-256 of the weights file is not the commitment of the claim | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:359:5: the SHA-256 of the weights file is not the model commitment | cycles=930323555 gas=3464599138 wall_s=13.0
CASE 04 pass hints-one-byte-short | change: the last byte of the hints left out: 35213823 bytes | expected: hints: not a whole number of 32-bit values | native: hints: not a whole number of 32-bit values | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:328:5: the hints are not a whole number of aligned 32-bit values | cycles=953145854 gas=3498384868 wall_s=13.3
CASE 05 pass hints-one-value-short | change: the last hinted value left out: 8803455 values | expected: length of the hints: 8803455 values where the request implies 8803456 | native: length of the hints: 8803455 values where the request implies 8803456 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:403:14: the hints do not have the length the request implies: Length { expected: Some(8803456), found: 8803455 } | cycles=1011843439 gas=3615474244 wall_s=15.5
CASE 06 pass hints-one-value-long | change: one value more, a zero, after the last: 8803457 values | expected: length of the hints: 8803457 values where the request implies 8803456 | native: length of the hints: 8803457 values where the request implies 8803456 | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:403:14: the hints do not have the length the request implies: Length { expected: Some(8803456), found: 8803457 } | cycles=1011843409 gas=3615474241 wall_s=15.6
CASE 07 pass hint-first-value | change: the first hinted value (hint 0: product 1 (query, key and value), block 0, head 0, position 0, entry 0) plus 1 | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=1031800868 gas=3635120469 wall_s=15.9
CASE 08 pass hint-absorbed | change: hint 11521 (product 1 (query, key and value), block 0, head 0, position 7, entry 769) plus 1, a change that the requantisation rounds away: the operands of every product, the residual stream and every logit stay as they were, so nothing but the check can notice it | expected: check: product 1 (query, key and value), block 0, head 0, position 7 | native: check: product 1 (query, key and value), block 0, head 0, position 7 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 7 } | cycles=1032075472 gas=3635368603 wall_s=15.9
CASE 09 pass hints-neighbours-exchanged | change: hints 768 and 769 exchanged, two neighbours among the results of one position (product 1 (query, key and value), block 0, head 0, position 0, entry 768) | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=1031800868 gas=3635120469 wall_s=15.9
CASE 10 pass hints-far-apart-exchanged | change: hints 2 and 8803453 exchanged (product 1 (query, key and value), block 0, head 0, position 0, entry 2; and product 6 (second MLP matrix), block 17, head 0, position 31, entry 637): the first of the two is the first check to fail | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=1031800868 gas=3635120469 wall_s=15.9
CASE 11 pass prompt-first-token-old-hints | change: prompt token 0 changed from 2 to 3; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 0 | native: check: product 1 (query, key and value), block 0, head 0, position 0 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 0 } | cycles=1031800868 gas=3635120469 wall_s=15.9
CASE 12 pass hint-product-1 | change: hint 122056 (product 1 (query, key and value), block 1, head 0, position 1, entry 1000) plus 1 | expected: check: product 1 (query, key and value), block 1, head 0, position 1 | native: check: product 1 (query, key and value), block 1, head 0, position 1 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 1, head: 0, position: 1 } | cycles=1151356973 gas=3752439645 wall_s=16.1
CASE 13 pass hint-product-2 | change: hint 509047 (product 2 (scores), block 4, head 2, position 3, entry 1) minus 1 | expected: check: product 2 (scores), block 4, head 2, position 3 | native: check: product 2 (scores), block 4, head 2, position 3 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Scores, block: 4, head: 2, position: 3 } | cycles=1513090932 gas=4104290139 wall_s=20.7
CASE 14 pass hint-product-3 | change: hint 861464 (product 3 (mix), block 7, head 0, position 6, entry 128) plus 1 | expected: check: product 3 (mix), block 7, head 0, position 6 | native: check: product 3 (mix), block 7, head 0, position 6 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Mix, block: 7, head: 0, position: 6 } | cycles=1870779732 gas=4453389847 wall_s=24.9
CASE 15 pass hint-product-4 | change: hint 1239260 (product 4 (projection), block 10, head 0, position 8, entry 60) minus 1 | expected: check: product 4 (projection), block 10, head 0, position 8 | native: check: product 4 (projection), block 10, head 0, position 8 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Proj, block: 10, head: 0, position: 8 } | cycles=2244398999 gas=4816805836 wall_s=25.0
CASE 16 pass hint-product-5 | change: hint 1651391 (product 5 (first MLP matrix), block 13, head 0, position 11, entry 4095) plus 1 | expected: check: product 5 (first MLP matrix), block 13, head 0, position 11 | native: check: product 5 (first MLP matrix), block 13, head 0, position 11 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Fc, block: 13, head: 0, position: 11 } | cycles=2656638499 gas=5219136146 wall_s=28.2
CASE 17 pass hint-product-6 | change: hint 2030565 (product 6 (second MLP matrix), block 16, head 0, position 13, entry 5) minus 1 | expected: check: product 6 (second MLP matrix), block 16, head 0, position 13 | native: check: product 6 (second MLP matrix), block 16, head 0, position 13 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: MlpProj, block: 16, head: 0, position: 13 } | cycles=3043187691 gas=5594848960 wall_s=29.8
CASE 18 pass prompt-last-token-old-hints | change: prompt token 15 (the last) changed from 607 to 608; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 15 | native: check: product 1 (query, key and value), block 0, head 0, position 15 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 15 } | cycles=3163948735 gas=5712399948 wall_s=31.1
CASE 19 pass reply-first-token-old-hints | change: reply token 0 (the first; it is the input of position 16) changed from 496 to 497; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 16 | native: check: product 1 (query, key and value), block 0, head 0, position 16 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 16 } | cycles=3163987960 gas=5712435392 wall_s=31.0
CASE 20 pass reply-middle-token-old-hints | change: reply token 8 (the middle; it is the input of position 24) changed from 236777 to 236778; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 24 | native: check: product 1 (query, key and value), block 0, head 0, position 24 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 24 } | cycles=3164301798 gas=5712718974 wall_s=31.0
CASE 21 pass hint-product-7 | change: hint 6692224 (product 7 (output head), block 18, head 0, position 23, entry 131072) with its top bit flipped | expected: check: product 7 (output head), block 18, head 0, position 23 | native: check: product 7 (output head), block 18, head 0, position 23 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Head, block: 18, head: 0, position: 23 } | cycles=6707887818 gas=9254289719 wall_s=60.5
CASE 22 pass reply-last-token-old-hints | change: reply token 15 (the last; it is the input of position 31) changed from 2130 to 2131; the hints as they were | expected: check: product 1 (query, key and value), block 0, head 0, position 31 | native: check: product 1 (query, key and value), block 0, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: Attn, block: 0, head: 0, position: 31 } | cycles=6795609045 gas=9343346589 wall_s=61.9
CASE 23 pass hint-last-value | change: the last hinted value (hint 8803455: product 6 (second MLP matrix), block 17, head 0, position 31, entry 639) minus 1 | expected: check: product 6 (second MLP matrix), block 17, head 0, position 31 | native: check: product 6 (second MLP matrix), block 17, head 0, position 31 | guest: exit code 1, 0 bytes of public values, panic at check/src/checked.rs:167:13: mode checked rejects: Check { kind: MlpProj, block: 17, head: 0, position: 31 } | cycles=6808494342 gas=9361321442 wall_s=63.0
CASE 24 pass prompt-token-hints-made-again | change: prompt token 15 changed from 607 to 608; the hints made again by the witness for the changed prompt and the old reply. The greedy reply to the changed prompt has token 2560 where the old reply has 496, at reply token 0 | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:280:9: a reply token is not the top token of the logits before it | cycles=6811675708 gas=9363435064 wall_s=61.7
CASE 25 pass reply-first-token-hints-made-again | change: reply token 0 (the first) changed from 496 to 497; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 0 is not the top token of the logits before it | native: top-token rule: reply token 0 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:280:9: a reply token is not the top token of the logits before it | cycles=6811675973 gas=9363434404 wall_s=61.7
CASE 26 pass reply-middle-token-hints-made-again | change: reply token 8 (the middle) changed from 236777 to 236778; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 8 is not the top token of the logits before it | native: top-token rule: reply token 8 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:280:9: a reply token is not the top token of the logits before it | cycles=6836841951 gas=9380058164 wall_s=62.6
CASE 27 pass reply-last-token-hints-made-again | change: reply token 15 (the last) changed from 2130 to 2131; the hints made again by the witness for the changed reply | expected: top-token rule: reply token 15 is not the top token of the logits before it | native: top-token rule: reply token 15 is not the top token of the logits before it | guest: exit code 1, 0 bytes of public values, panic at src/main.rs:280:9: a reply token is not the top token of the logits before it | cycles=6858861600 gas=9394602723 wall_s=62.5
CASE 28 pass another-model-with-its-own-commitment | change: the byte at offset 273120523 of the weights file has its lowest bit flipped, the commitment of the claim is the SHA-256 of the changed file, and the hints are made again: a request about another model, whose greedy reply to this prompt is the same reply. Not a rejection: this shows what the guest cannot refuse | expected: accepted | native: accepted | guest: exit code 0, 220 bytes of public values, no panic | cycles=6886962470 gas=9429216220 wall_s=63.6
CASE 29 pass control | change: nothing changed: the honest request under the same harness | expected: accepted | native: accepted | guest: exit code 0, 220 bytes of public values, no panic | cycles=6886962470 gas=9429216220 wall_s=64.0
TAMPER cases=29 passed=29 failed=0 guest_wall_s=962.2
     1055.83 real      2032.75 user        63.03 sys
         10394320896  maximum resident set size
          9116835784  peak memory footprint
cases named hint-product-[1-7]: 7 passed
cases named weight-: 3 passed
cases named prompt-: 3 passed
cases named reply-: 6 passed

## A seeded sample of changed hints, natively: each must be rejected by the check of its place
$ crates/sp1/target/release/intgpt2-sp1 sweep --weights out/gemma3-int.bin --request out/m10/gemma3-16x16.txt --per-kind 2 2>&1
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 16 reply 16
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
sweep: 14 of 8803456 hinted values, each changed in 4 ways, one value changed at a time; a sample of 2 of each kind of product; seed 20261122
SWEEP change=plus-one tried=14 rejected_by_the_expected_check=14
SWEEP change=minus-one tried=14 rejected_by_the_expected_check=14
SWEEP change=one-bit-flipped tried=14 rejected_by_the_expected_check=14
SWEEP change=another-word tried=14 rejected_by_the_expected_check=14
SWEEP tried per kind of product: product_1=8 product_2=8 product_3=8 product_4=8 product_5=8 product_6=8 product_7=8
SWEEP total tried=56 rejected_by_the_expected_check=56 otherwise=0
intgpt2-sp1 sweep: 56 native checks, 1 thread, 145.57 s

## A proof with SP1's CPU prover: which synthetic model. The same request, 4 prompt tokens of sequence s0 and the greedy reply of 5, on each of the three, in SP1's executor
$ target/release/intgpt2 make-request --weights tests/fixtures/gemma3-synth-a.bin --tokens tests/fixtures/gemma3-synth-a.tokens.txt --id s0 --prompt 4 --new 5 > out/m10/proofs/gemma3-synth-a-4x5.txt
$ target/release/intgpt2 witness --weights tests/fixtures/gemma3-synth-a.bin --request out/m10/proofs/gemma3-synth-a-4x5.txt --out out/m10/proofs/hints-gemma3-synth-a-4x5.bin 2>&1 | grep '^hints '
hints values 4046 bytes 16184 sha256 d38f711d431ed6ce81becbe81fc18d511321a5e3ea102d7cccc663932c052fa0
$ crates/sp1/target/release/intgpt2-sp1 execute --weights tests/fixtures/gemma3-synth-a.bin --request out/m10/proofs/gemma3-synth-a-4x5.txt --mode checked --hints out/m10/proofs/hints-gemma3-synth-a-4x5.bin 2>&1 | grep '^RESULT'
RESULT execute mode=checked prompt=4 reply=5 weights_bytes=167268 hints_bytes=16184 cycles=2327776 gas=4103981 wall_s=0.049 checks_passed=5
$ target/release/intgpt2 make-request --weights tests/fixtures/gemma3-synth-b.bin --tokens tests/fixtures/gemma3-synth-b.tokens.txt --id s0 --prompt 4 --new 5 > out/m10/proofs/gemma3-synth-b-4x5.txt
$ target/release/intgpt2 witness --weights tests/fixtures/gemma3-synth-b.bin --request out/m10/proofs/gemma3-synth-b-4x5.txt --out out/m10/proofs/hints-gemma3-synth-b-4x5.bin 2>&1 | grep '^hints '
hints values 5316 bytes 21264 sha256 412d985f5661c11a46b1b543b3257af1b64be225fed8ad33aeb92f10c20c3687
$ crates/sp1/target/release/intgpt2-sp1 execute --weights tests/fixtures/gemma3-synth-b.bin --request out/m10/proofs/gemma3-synth-b-4x5.txt --mode checked --hints out/m10/proofs/hints-gemma3-synth-b-4x5.bin 2>&1 | grep '^RESULT'
RESULT execute mode=checked prompt=4 reply=5 weights_bytes=170760 hints_bytes=21264 cycles=2719005 gas=4551266 wall_s=0.056 checks_passed=5
$ target/release/intgpt2 make-request --weights tests/fixtures/gemma3-synth-c.bin --tokens tests/fixtures/gemma3-synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m10/proofs/gemma3-synth-c-4x5.txt
$ target/release/intgpt2 witness --weights tests/fixtures/gemma3-synth-c.bin --request out/m10/proofs/gemma3-synth-c-4x5.txt --out out/m10/proofs/hints-gemma3-synth-c-4x5.bin 2>&1 | grep '^hints '
hints values 2720 bytes 10880 sha256 3ecf24d491f5a5bd8c1a99f01b016785d363aec85552ccaa0375c920200876b3
$ crates/sp1/target/release/intgpt2-sp1 execute --weights tests/fixtures/gemma3-synth-c.bin --request out/m10/proofs/gemma3-synth-c-4x5.txt --mode checked --hints out/m10/proofs/hints-gemma3-synth-c-4x5.bin 2>&1 | grep '^RESULT'
RESULT execute mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=820929 gas=937091 wall_s=0.019 checks_passed=5
$ grep -v '^#' out/m10/proofs/synth-c-4x5.txt
commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad
semantics intgemma3-v1
prompt 11 0 30 17
reply 0 0 0 0 0

## The real proof: the second guest in mode checked on gemma3-synth-c, compressed, with SP1's CPU prover
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/gemma3-synth-c.bin --request out/m10/proofs/synth-c-4x5.txt --hints out/m10/proofs/hints-gemma3-synth-c-4x5.bin --proof out/m10/proofs/synth-c.proof --prover cpu --kind compressed --count 2>&1
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
the guest program is the recorded one (crates/verifier-gemma3/program.txt)
hints values 2720 bytes 10880 sha256 3ecf24d491f5a5bd8c1a99f01b016785d363aec85552ccaa0375c920200876b3
native check of the hints, as the guest makes it:
hints digest dd39533096b1455e6df3d767d77919348fd9191190593e62a3a6e137d9931873
seed c10584243e80c932d3c23f54d409c53a3fe12b6ab403260754c5dc4951368ebb
checked logits 67042dfda5683aead81b6055d19c4dba238341f9dd82f49c0e7cc0c19c5f10d1
CHECKED hints=2720 challenges=352 weight_pass=2680 linear_rows=3022 attention=2448
executor: exit code 0, 128 bytes of public values, 820929 cycles, 937091 PGU, 0.019 s
proving: prover cpu, kind compressed, prompt 4 reply 5
stderr: hints digest dd39533096b1455e6df3d767d77919348fd9191190593e62a3a6e137d9931873
proof file: 1272697 bytes, sha256 aba71b0a3f428d63d58dcc7a591810d1344ae81ff8da46e020ffaef3868c215e, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 128 bytes: 0100000054c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad0c000000696e7467656d6d61332d7631040000000b000000000000001e000000110000000500000000000000000000000000000000000000000000000e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078
committed: mode 1 commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad semantics intgemma3-v1 prompt 4 tokens reply 5 tokens
committed: digest of the logits 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078
memory: peak resident memory of this process 10017521664 bytes; no other process is in this figure
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=820929 gas=937091 client_s=7.772 setup_s=0.633 prove_s=36.074 sp1_verify_s=0.027 peak_rss_bytes=10017521664 gpu_server_peak_rss_bytes=none proof_bytes=1272697 public_values_bytes=128 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
       44.98 real       340.72 user        71.55 sys
         10017521664  maximum resident set size
         13296187600  peak memory footprint
GUARD: not stopped, the command ended after 46 s; largest resident memory seen 8832400 KiB; limits 1200 s and 17 GiB

## It is accepted by the second verifier, which is the verifier's code built with the second program's file
$ /usr/bin/time -l crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/synth-c.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1 2>&1
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad semantics intgemma3-v1 prompt 4 tokens reply 5 tokens
proof file: 1272697 bytes, sha256 aba71b0a3f428d63d58dcc7a591810d1344ae81ff8da46e020ffaef3868c215e
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 128 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 96 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078 (a test aid)
VERIFIED
        0.03 real         0.03 user         0.01 sys
             8175616  maximum resident set size
             6947176  peak memory footprint

## It is refused by the first verifier, for its program
$ crates/verifier/target/release/intgpt2-verify --proof out/m10/proofs/synth-c.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1 2>&1 | tail -1 || true
REFUSED program: the proof is about another program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181

## A proof of the first guest, on the synthetic model synth-c of the integer GPT-2, the same kind of request: accepted by the first verifier, and one of the proofs the second must refuse
$ target/release/intgpt2 make-request --weights tests/fixtures/synth-c.bin --tokens tests/fixtures/synth-c.tokens.txt --id s0 --prompt 4 --new 5 > out/m10/proofs/gpt2-synth-c-4x5.txt
$ target/release/intgpt2 witness --weights tests/fixtures/synth-c.bin --request out/m10/proofs/gpt2-synth-c-4x5.txt --out out/m10/proofs/hints-gpt2-synth-c-4x5.bin 2>&1 | grep '^hints '
hints values 2036 bytes 8144 sha256 218e0b28d20edb0dc917772e30256b0aa57ee435fd83e296257bbf2366b2e84a
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/synth-c.bin --request out/m10/proofs/gpt2-synth-c-4x5.txt --hints out/m10/proofs/hints-gpt2-synth-c-4x5.bin --proof out/m10/proofs/first-program.proof --prover cpu --kind compressed 2>&1 | grep -E '^(the guest program|proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'
the guest program is the recorded one (crates/verifier/program.txt)
proving: prover cpu, kind compressed, prompt 4 reply 5
proof file: 1272695 bytes, sha256 99d024f11e5acfb44f8229175c45a92742c1ff0b61ef84284a955690d935bcfa, a compressed proof for SP1 circuit version v6.1.0
SP1's client: the proof verifies, with exit code 0
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5944 hints_bytes=8144 cycles=not-counted gas=not-counted client_s=7.919 setup_s=0.655 prove_s=36.354 sp1_verify_s=0.027 peak_rss_bytes=12836438016 gpu_server_peak_rss_bytes=none proof_bytes=1272695 public_values_bytes=126 vkey=0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
       45.27 real       351.99 user        69.39 sys
         12836438016  maximum resident set size
         12915734688  peak memory footprint
GUARD: not stopped, the command ended after 46 s; largest resident memory seen 11588336 KiB; limits 1200 s and 17 GiB
$ crates/verifier/target/release/intgpt2-verify --proof out/m10/proofs/first-program.proof --request out/m10/proofs/gpt2-synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 2>&1 | tail -1
VERIFIED

## The other proofs that the second verifier must refuse: a core proof of the same run; a run that stopped (one hinted value changed; exit code 1); a proof of a program that is neither guest, the trivial guest of milestone M0; SP1's mock, which is no proof
$ (cd spike/m0 && cargo build --release 2>&1 | grep -E '^(error|    Finished)')
    Finished `release` profile [optimized] target(s) in 0.71s
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove-elf --elf spike/m0/guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/m0-guest-io --u32 0 --proof out/m10/proofs/other-program.proof --prover cpu --kind compressed 2>&1 | grep -E '^(proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'
proof file: 1272569 bytes, sha256 ecfe39459cad0e59c08a901e23ef8fbbd43a1da26fc90b5caf17b378f25113ec, a compressed proof for SP1 circuit version v6.1.0
SP1's client: the proof verifies, with exit code 0
RESULT prove-elf prover=cpu kind=compressed client_s=8.020 setup_s=0.666 prove_s=32.199 sp1_verify_s=0.027 peak_rss_bytes=12557762560 gpu_server_peak_rss_bytes=none proof_bytes=1272569 public_values_bytes=0 vkey=0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174
       41.21 real       323.85 user        59.55 sys
         12557762560  maximum resident set size
         13194802928  peak memory footprint
GUARD: not stopped, the command ended after 42 s; largest resident memory seen 10983344 KiB; limits 1200 s and 17 GiB
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/gemma3-synth-c.bin --request out/m10/proofs/synth-c-4x5.txt --hints out/m10/proofs/hints-gemma3-synth-c-4x5.bin --proof out/m10/proofs/synth-c-core.proof --prover cpu --kind core --count 2>&1 | grep -E '^(proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'
proving: prover cpu, kind core, prompt 4 reply 5
proof file: 2926085 bytes, sha256 d7c040282f5abdca9eba763f63da831d2427ae2bfbe6eefcbdfe192ba192dc35, a core proof for SP1 circuit version v6.1.0
SP1's client: the proof verifies, with exit code 0
RESULT prove prover=cpu kind=core mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=820929 gas=937091 client_s=8.004 setup_s=0.679 prove_s=15.782 sp1_verify_s=0.068 peak_rss_bytes=12503597056 gpu_server_peak_rss_bytes=none proof_bytes=2926085 public_values_bytes=128 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
       24.86 real       185.01 user        41.52 sys
         12503597056  maximum resident set size
          9193041608  peak memory footprint
GUARD: not stopped, the command ended after 25 s; largest resident memory seen 11174224 KiB; limits 1200 s and 17 GiB
$ python3 -I -c "d = bytearray(open('out/m10/proofs/hints-gemma3-synth-c-4x5.bin', 'rb').read()); d[0] ^= 1; open('out/m10/proofs/hints-changed.bin', 'wb').write(d)"
$ env SP1_WORKER_NUM_CORE_WORKERS=1 SP1_WORKER_NUM_RECURSION_PROVER_WORKERS=1 SP1_WORKER_NUM_RECURSION_EXECUTOR_WORKERS=1 SP1_WORKER_NUM_PREPARE_REDUCE_WORKERS=1 SP1_WORKER_NUM_SPLICING_WORKERS=1 SP1_WORKER_NUM_SETUP_WORKERS=1 scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/gemma3-synth-c.bin --request out/m10/proofs/synth-c-4x5.txt --hints out/m10/proofs/hints-changed.bin --proof out/m10/proofs/stopped.proof --prover cpu --kind compressed --count --unchecked 2>&1 | grep -E '^(NOTE|executor|proving|SP1|proof file|RESULT|GUARD)| real |maximum resident|footprint'
NOTE: --unchecked was given: the hints are not checked natively, and the run may stop
executor: exit code 1, 0 bytes of public values, 132234 cycles, 222353 PGU, 0.009 s
proving: prover cpu, kind compressed, prompt 4 reply 5
proof file: 1272569 bytes, sha256 213f03ecdcf34b7c6b1a613801fe802a23ffee2fcee6e13ba837bfe90e6e2474, a compressed proof for SP1 circuit version v6.1.0
SP1's client: REFUSED: Unexpected exit code: 1
RESULT prove prover=cpu kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=132234 gas=222353 client_s=7.984 setup_s=0.666 prove_s=33.746 sp1_verify_s=0.000 peak_rss_bytes=12870008832 gpu_server_peak_rss_bytes=none proof_bytes=1272569 public_values_bytes=0 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
       42.91 real       328.76 user        67.26 sys
         12870008832  maximum resident set size
         13088847936  peak memory footprint
GUARD: not stopped, the command ended after 43 s; largest resident memory seen 11685664 KiB; limits 1200 s and 17 GiB
$ crates/sp1/target/release/intgpt2-sp1 prove --weights tests/fixtures/gemma3-synth-c.bin --request out/m10/proofs/synth-c-4x5.txt --hints out/m10/proofs/hints-gemma3-synth-c-4x5.bin --proof out/m10/proofs/mock.proof --prover mock 2>&1 | grep -E '^(SP1|proof file|RESULT)'
proof file: 703 bytes, sha256 237fd273366e5eab75d2605b7ff79af1a57a0015716087ece92010f1c37c3b4e, a mock of a compressed proof, which is no proof, for SP1 circuit version v6.1.0
SP1's mock client accepts it, which says nothing: it accepts every mock. A mock proof is no proof
RESULT prove prover=mock kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=not-counted gas=not-counted client_s=0.183 setup_s=0.654 prove_s=0.022 sp1_verify_s=0.000 peak_rss_bytes=645218304 gpu_server_peak_rss_bytes=none proof_bytes=703 public_values_bytes=128 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
$ python3 -I tests/m5/change.py out/m10/proofs
in out/m10/proofs/changed:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 11 to 12
  reply.txt: the request with reply token 4 changed from 0 to 1
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636348 of 1272697 changed
  half.proof: the first 636348 bytes of the proof file
  short.proof: the proof file without its last byte

## The second verifier on changed claims, changed public values, changed and truncated proofs, a proof of another program and one of the first guest, a run that did not end with exit code 0, a proof of another kind, and a mock
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/synth-c.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/synth-c.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1 --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/synth-c.proof --request out/m10/proofs/changed/commitment.txt --commitment 04c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/synth-c.proof --request out/m10/proofs/changed/semantics.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/synth-c.proof --request out/m10/proofs/changed/prompt.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 11, expected 12
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/synth-c.proof --request out/m10/proofs/changed/reply.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED claim-reply: the proof is about another claim: reply token 4 is 0, expected 1
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/changed/public-values.proof --request out/m10/proofs/changed/reply.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/changed/flipped.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/changed/half.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/changed/short.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/other-program.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED program: the proof is about another program: verifying key hash 0x006546d5b6036287116325efcb9a5bcd2b143a6d384834bb72d82ac530b20174
CASE 11 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/first-program.proof --request out/m10/proofs/gpt2-synth-c-4x5.txt --commitment d1746cf45f7bc55e4facb84f45323ebcf0dfe666a4449f7faff7a51b2661e1d4 --semantics intgpt2-v1
REFUSED program: the proof is about another program: verifying key hash 0x007b46b32debee84d48e2642f29d452132462ef8f89b5af7241da51cacc873b5
CASE 12 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/stopped.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED exit-code: the run that was proved ended with exit code 1, expected 0
CASE 13 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/synth-c-core.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED kind: a core proof, expected a compressed one
CASE 14 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/mock.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED shape: the proof holds 0 recursion public values, expected 187
CASE 15 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/proofs/synth-c.proof --request out/m10/proofs/synth-c-4x5.txt --commitment 04c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1
REFUSED request: the request file names another model commitment than --commitment
CASE 16 pass: refused for the expected reason, exit code 1
VERIFIER cases=16 faults=0

## The same proofs as tests of the second verifier, with the sweeps of the first one's tests: every byte of the public values, a seeded sample of places of the proof, every field of the statement inside the proof
$ (cd crates/verifier-gemma3 && INTGPT2_PROOFS=<repo>/out/m10/proofs cargo test --release --test real -- --ignored --nocapture 2>&1 | grep -E '^REFUSALS|^test [a-z_0-9:]+ \.\.\.|^test result|FAILED|panicked at .*tests/')
test a_core_proof_and_a_mock_proof_are_refused ... ok
REFUSALS truncated or extended proof tried=27 refused=27
test a_truncated_or_extended_proof_is_refused ... ok
test the_real_proof_is_accepted_for_its_claim ... ok
test a_run_that_stopped_is_refused_for_its_exit_code ... ok
test a_proof_of_another_program_is_refused_for_that_and_for_nothing_else ... ok
REFUSALS changed public values tried=131 refused=131
test changed_public_values_are_refused ... ok
REFUSALS changed claims tried=16 refused=16
test a_changed_claim_is_refused ... ok
REFUSALS changed statement tried=187 reasons={"exit-code": 1, "file": 8, "program": 8, "proof": 138, "public-values": 32} (file: the places of the digest itself, where nothing changed)
test a_changed_statement_inside_the_proof_is_refused ... ok
REFUSALS another encoding tried=100 refused=100 of which 38 read as the same proof, reasons={"file": 38, "proof": 62}
test another_encoding_of_the_proof_is_refused ... ok
REFUSALS changed proof: one bit tried=440 refused=440 seed=20261122 reasons={"file": 20, "proof": 389, "public-values": 25, "version": 6}
test a_changed_proof_is_refused ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.38s

## Derived figures: from the specification
$ python3 -I model/m10_gemma3.py
== Gemma 3 270M (SPEC-0004, section 3): L = 18, H = 4, G = 1, d_head = 256, d = 640, V = 262,144, F = 2,048, W = 512; d_att = 1,024, R1 = 1,536
== bounds of the activations: A(640) = 16383, A(1024) = 16383, A(2048) = 8191, QK = 2047 for d_head = 256
== the seven matrix products, request of 16 + 16 tokens (derived)
   #  product                              results per request   bound of a result   share of 2^31 - 1
   1  query, key and value matrix                     884,736       1,342,095,360    62.5 %   (640 x 128 x 16383)
   2  scores, every earlier position                   38,016       1,072,693,504    50.0 %   (256 x 2047 x 2047)
   3  mix (weights times values)                      589,824       1,073,676,288    50.0 %   (2^16 x 16383)
   4  attention projection                            368,640       2,147,352,576   100.0 %   (1024 x 128 x 16383)
   5  the two first MLP matrices                    2,359,296       1,342,095,360    62.5 %   (640 x 128 x 16383)
   6  second MLP matrix                               368,640       2,147,221,504   100.0 %   (2048 x 128 x 8191)
   7  output head, reply positions only             4,194,304       1,342,095,360    62.5 %   (640 x 128 x 16383)
   all results of one request, the hints of mode checked: 8,803,456 = 8.80e+06 values, 35,213,824 bytes; the formula of section 7.3 gives the same: yes
   multiply-accumulates if every product is computed instead: 5.912e+09, 1.848e+08 per position
   of the scores, in the 15 local blocks, hinted and checked and not used, the positions before a window of 512: 0, 0.00 % of the hints
== the seven matrix products, request of 512 + 512 tokens (derived)
   #  product                              results per request   bound of a result   share of 2^31 - 1
   1  query, key and value matrix                  28,311,552       1,342,095,360    62.5 %   (640 x 128 x 16383)
   2  scores, every earlier position               37,785,600       1,072,693,504    50.0 %   (256 x 2047 x 2047)
   3  mix (weights times values)                   18,874,368       1,073,676,288    50.0 %   (2^16 x 16383)
   4  attention projection                         11,796,480       2,147,352,576   100.0 %   (1024 x 128 x 16383)
   5  the two first MLP matrices                   75,497,472       1,342,095,360    62.5 %   (640 x 128 x 16383)
   6  second MLP matrix                            11,796,480       2,147,221,504   100.0 %   (2048 x 128 x 8191)
   7  output head, reply positions only           134,217,728       1,342,095,360    62.5 %   (640 x 128 x 16383)
   all results of one request, the hints of mode checked: 318,279,680 = 3.18e+08 values, 1,273,118,720 bytes; the formula of section 7.3 gives the same: yes
   multiply-accumulates if every product is computed instead: 2.079e+11, 2.030e+08 per position
   against the 195,674,624 hinted values of GPT-2 124M for the same request (model/designs.py): 1.627 times
   of the scores, in the 15 local blocks, hinted and checked and not used, the positions before a window of 512: 7,879,680, 2.48 % of the hints
== the weights file (SPEC-0004, section 5.2), from its layout (derived)
   header 64 bytes + int32 arrays 5,078,220 bytes + int8 matrices 268,042,240 bytes = 273,120,524 bytes = 273.1 MB; 1,024 positions of rotation tables are 2,097,152 of the bytes
   against the 128,057,104 bytes of GPT-2 124M's (model/m1_products.py): 2.133 times; the head matrix alone is 167,772,160 bytes, 61.4 % of the file
== the largest values inside the forward pass, for every valid weights file and every input (SPEC-0004, section 9; derived)
   limits used (SPEC-0004, sections 3 and 5): an RMSNorm of at most 2,048 values, each within RN_MAX = 2^26 - 1; eps <= 2^31 - 1; an int32 within 2^31; a rotation table entry within 2^20; EMB_M and EMB_C within 2^24 - 1; a GELU input within 2^24; the second factor within UP_MAX = 2^24 - 1
   'plus rounding': with the term 2^(s-1) that rshr adds before it divides
   the bounds of the seven products are within 2^31 - 1 for every valid header (n_embd and d_head up to 2,048, d_att up to 4,096, d_mlp up to 16,384): yes
   section   value                                                       largest magnitude   that is      because
   4.2       HEAD_W[k][j] * EMB_M[k] * EMB_C[j], plus rounding   2,341,871,801,937,690,752   below 2^62   128 x (2^24 - 1)^2 is below 2^55; rounding adds at most 2^61
   4.3       sum_j x[j]^2                                        9,223,371,761,976,870,912   below 2^63   at most 2,048 terms, each at most (2^26 - 1)^2
   4.3       ms                                                      4,503,601,640,636,416   below 2^53   at most the largest x[j]^2 plus eps, an int32; at least 1
   4.3       ms * 2^(2h)                                         4,611,686,018,427,387,903   below 2^62   the choice of h, which is between 4 and 30; at least 2^60, so s is at least 2^30 and inv at most 2^32
   4.3       x[j] * inv, plus rounding                             288,230,380,446,679,040   below 2^59   x[j] is within 2^26, inv at most 2^32; the shift 38 - h is between 8 and 34
   4.3       m[j]                                                              771,751,937   below 2^30   ms > x[j]^2 / n, so x[j]^2 / ms < n: at most 2^24 x sqrt(2,048) + 1
   4.3       m[j] * G[j], plus rounding                          1,657,324,665,020,350,464   below 2^61   G[j] is an int32
   4.3       o[j]                                                        1,580,547,966,976   below 2^41   that product shifted by 20
   4.6       an entry of Rot, plus the rounding of 4.7, step 4   5,620,492,339,253,346,304   below 2^63   two products of an o[j] and a table entry within 2^20; rounding adds at most 2^61
   4.7, 4.9  x[t][j] + rshr(y[j], 12)                                          452,984,832   below 2^29   a residual value plus an o[j] shifted by 12
   4.9       Gelu(g[i]) * up[i], plus rounding                      36,028,794,871,482,368   below 2^55   a GELU value is an int32 or at most 2^30; up[i] is within 2^24
   4.4       hid[i], plus rounding                                       8,796,629,368,832   below 2^44   that product shifted by 12; rounding adds at most 2^29
   every one of the 12 is below 2^63, so it fits a signed 64-bit integer: yes
   the steps that are those of SPEC-0003 (Quantise, the linear layer, the scores, the attention weights, GELU) have its bounds: python3 -I model/m1_products.py

## What the converter saw on the calibration text when scripts/m10-setup.sh made the weights file of this checkout (SPEC-0004, section 8)
$ python3 -I model/m10_gemma3.py --calibration
== the largest magnitudes that the converter's float copy saw on the calibration text, 12 texts and 743 tokens (measured; the weights file of this report has the SHA-256 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df)
   the residual stream                             104,162.4 in block 15; the smallest of the blocks' largest values 23.4
   queries before their norm                           618.8 in block 1; the smallest of the blocks' largest values 11.4
   keys before their norm                              199.0 in block 0; the smallest of the blocks' largest values 5.0
   the output of product 4, before its norm            282.0 in block 0; the smallest of the blocks' largest values 4.7
   the output of product 6, before its norm             71.6 in block 0; the smallest of the blocks' largest values 2.0
   queries after norm and rotation                      62.0 in block 1; the smallest of the blocks' largest values 10.4
   keys after norm and rotation                         96.6 in block 11; the smallest of the blocks' largest values 21.3
   values                                              131.2 in block 1; the smallest of the blocks' largest values 3.3
   the residual stream is kept in units of 2^-8 within RES_MAX = 2^26 - 1, which holds magnitudes up to 262,144: 2.52 times the largest seen (derived)
   the format of SPEC-0003, units of 2^-10 within 2^24 - 1, holds magnitudes up to 16,384: less than the largest seen here (derived)

## Derived figures: from the runs above, beside GPT-2 124M with the program of milestone M7
$ python3 -I model/m10_gemma3.py --runs <log of this run>
== the checked guest of the integer Gemma 3 in SP1's executor (<log of this run>), beside GPT-2 124M with the program of milestone M7 (research/runs/M7-exit-test.md)
   request                           Gemma 3 270M         GPT-2 124M    ratio
    16 + 16     cycles (measured)      6,886,962,470      3,188,878,237    2.160  (ratio derived)
    16 + 16     PGU (measured)      9,429,216,220      4,347,023,801    2.169  (ratio derived)
                hinted values           8,803,456                              (measured; the specification gives 8,803,456)
   512 + 512    cycles (measured)     30,433,454,400     18,836,985,890    1.616  (ratio derived)
   512 + 512    PGU (measured)     38,556,036,711     21,618,071,690    1.784  (ratio derived)
                hinted values         318,279,680                              (measured; the specification gives 318,279,680)
== the stop rule of M10: the full request at more than 4 times the cycles of GPT-2's program of M7, 75,347,943,560
   30,433,454,400 cycles (measured) is 1.616 times (derived): the rule does not fire
== where the cycles of 16 + 16 tokens go (regions measured, sums and shares derived)
   hashing the weights file (SHA-256)              930,317,919   13.5 %
   loading the weights file                         22,822,025    0.3 %
   the digest of the hints (Poseidon2)              58,689,943    0.9 %
   the one pass over every weight matrix         5,096,535,862   74.0 %
   deriving the challenges                         158,511,310    2.3 %
   taking the hinted values                         13,239,575    0.2 %
   the sums of the checks                          256,406,426    3.7 %
   everything between the products                 271,983,283    3.9 %
   arg-max at the reply positions                   50,331,553    0.7 %
   the digest of the logits (a test aid)            27,962,257    0.4 %
   everything else of the run                          162,317    0.0 %
   of all of it, the output head with its arg-max and digest, 262,144 logits at each of 16 positions: 3,504,470,688, 50.9 %; without the pass over its matrix 19,798,080 cycles per reply position
   paid once per request whatever its length (hashing and loading the weights, the passes over the matrices): 6,049,675,806, 87.8 %
== where the cycles of 512 + 512 tokens go (regions measured, sums and shares derived)
   hashing the weights file (SHA-256)              930,317,919    3.1 %
   loading the weights file                         22,822,025    0.1 %
   the digest of the hints (Poseidon2)           2,121,864,769    7.0 %
   the one pass over every weight matrix         5,096,536,576   16.7 %
   deriving the challenges                         186,297,689    0.6 %
   taking the hinted values                        477,453,911    1.6 %
   the sums of the checks                        9,512,042,018   31.3 %
   everything between the products               9,580,490,940   31.5 %
   arg-max at the reply positions                1,610,613,375    5.3 %
   the digest of the logits (a test aid)           894,785,083    2.9 %
   everything else of the run                          230,095    0.0 %
   of all of it, the output head with its arg-max and digest, 262,144 logits at each of 512 positions: 10,163,088,791, 33.4 %; without the pass over its matrix 13,623,804 cycles per reply position
   paid once per request whatever its length (hashing and loading the weights, the passes over the matrices): 6,049,676,520, 19.9 %

## Derived figures: the tamper cases
$ python3 -I model/m10_gemma3.py --tamper <log of this run>
== the tamper cases of the integer Gemma 3 in <log of this run>
   A case that passes shows that this change was refused. It shows nothing about changes that were
   not tried, and no security claim follows from any count here.
   cases in the guest (measured): 29; ended as expected: 29; did not: 0
   expected to be refused: 27; expected to be accepted: 2 (another-model-with-its-own-commitment, control)
   the refused cases, by the requirement of the guest that the case expects to refuse (counted here):
       3  the SHA-256 of the weights file is the commitment of the claim
       1  the hints are a whole number of 32-bit values
       2  the hints have the number of values the request implies
      17  every hinted product passes its check
          of them a check of product 1 to 7: 10, 1, 1, 1, 1, 2, 1
       4  every reply token is the top token of the logits before it
   every refused case that passed: exit code 1, 0 bytes of public values, and a panic with the expected message (read from the lines)
   a changed weight stops the guest after 930,323,555 cycles, 13.51 % of the control (derived): after the hash of the weights file
   the top-token rule stops it after 6,811,675,708 to 6,858,861,600 cycles, 98.91 % to 99.59 % of the control (derived): after every check has passed
   all 29 guest runs together: 94,303,745,007 cycles, 13.69 times the control (derived); 962.2 s of executor time (the sum the command printed)
   the control, 6,886,962,470 cycles and 9,429,216,220 PGU, against the run of the same request in the same file, 6,886,962,470 and 9,429,216,220 (both measured): the same
   the same cases run natively (measured): 29; ended as expected: 29; did not: 0
   a native sweep (measured): 14 of 8,803,456 hinted values, 4 ways each, seed 20261122: 56 changed sets of hints tried, 56 rejected by the expected check, 0 otherwise

## What the second architecture touched
$ git rev-parse HEAD
f6b2edd326cad4b8cee7f8c53c54df43ed9c71e4
$ python3 -I model/m10_touched.py
== what milestone M10 touched: git diff --numstat a8e8ad0 f6b2edd (derived)
   131 files; 13,759 lines added, 284 lines removed
   area                               new files  changed  deleted  lines added  lines removed
   specification                              1        0        0          564              0
   converter and Python references           13        6        0        1,669             24
   model: the first one                       1        1        0           53              0
   model: the second one                      6        0        0          916              0
   guest: the first program                   0        0        0            0              0
   guest: the second program                  7        0        0        1,424              0
   claim                                      0        0        0            0              0
   check                                      0        3        0          154              0
   verifier: its code                         0        0        0            0              0
   verifier: its lockfile                     0        1        0            8              0
   verifier: the second build                13        0        0        2,327              0
   tests and their data                      42        6        0        3,884              5   (3 binary)
   prover, host side                          1       12        0          632            140
   scripts                                    5        7        0        1,029             88
   cost model                                 2        2        0          865             27
   documents and records                      1        1        0          234              0
== the paths that must not change (plan/BUILD-PLAN.md, "What must not change")
   crates/check/src/                    3 file(s), +154 -0: checked.rs changed +50 -0, lib.rs changed +5 -0, request.rs changed +99 -0
                                        the check: field, challenges, the three checks, Checked; no line that was there before was changed or removed
   crates/verifier/src/                 no file touched                      the verifier's code
   crates/verifier/program.txt          no file touched                      the program of the integer GPT-2 that the verifier accepts
   crates/guest/                        no file touched                      the guest of the integer GPT-2
   crates/claim/                        no file touched                      the claim of SPEC-0001 as bytes
   crates/model/src/                    2 file(s), +53 -0: lib.rs changed +7 -0, shape.rs new +46 -0
                                        the integer GPT-2; no line that was there before was changed or removed
   specs/SPEC-0001-claim.md             no file touched                      the claim
   specs/SPEC-0002-checked-matmul.md    no file touched                      the check's specification
   specs/SPEC-0003-integer-gpt2.md      no file touched                      the integer GPT-2's specification
   tests/expected/gpt2-int              no file touched                      the recorded digests of GPT-2 124M
   tests/requests/gpt2-                 no file touched                      the recorded requests of GPT-2 124M
== SP1: no file of SP1 is in this repository; what names its release
   17 dependencies on SP1's crates in crates/*/Cargo.toml at f6b2edd, pinned to: =6.10.0
   lines about them changed in the manifests that were there before M10: 0

wall time of this script: 2086 s

M10 EXIT TEST, PART A, PASSED
```
### 3. Part B: the files of the rented machine, as far as they were copied off

The same clone as section 2. Into the ignored `out/m10/gpu` went what was copied off the rented machine before the
session lost touch with it (summary, "What happened to part B"): the output of `scripts/m5-gpu-setup.sh`, the log of
the run of 16 + 16 tokens, and for the smallest proof and the proof of 16 + 16 tokens the proof file, the table of
samples, the text output of the proving command (compressed with `xz` on the machine, at the lowest priority, for
the copy) and of the verifying command. `sums.txt` was made on the machine, before the copy, over the ten files of the
two proofs and the log. Three files are not in it: `m5-gpu-setup.txt`; `card-and-limits.txt`, one reading of
`nvidia-smi` and of the container's limits by a command of the session at 10:20:01Z, while the proof of 16 + 16 tokens
was made; and `reading-20261126T102835Z.txt`, what one command of the session printed at 10:28:35Z from the logs on
the machine. Only the SHA-256 printed here, on this Mac, covers those three. The log of `scripts/m10-gpu-runs.sh` itself
and every file of the full request stayed on the machine.

```
$ git rev-parse HEAD
f6b2edd326cad4b8cee7f8c53c54df43ed9c71e4
$ git status --short | wc -l
       0
$ ls out/m10/gpu
card-and-limits.txt
gpu-16x16-20261126T100401Z.proof
gpu-16x16-20261126T100401Z.prove.txt
gpu-16x16-20261126T100401Z.prove.txt.xz
gpu-16x16-20261126T100401Z.samples.csv
gpu-16x16-20261126T100401Z.verify.txt
gpu-run-m10-16x16.log
gpu-smallest-20261126T100401Z.proof
gpu-smallest-20261126T100401Z.prove.txt
gpu-smallest-20261126T100401Z.prove.txt.xz
gpu-smallest-20261126T100401Z.samples.csv
gpu-smallest-20261126T100401Z.verify.txt
m5-gpu-setup.txt
reading-20261126T102835Z.txt
sums.txt
$ (cd out/m10/gpu && shasum -a 256 -c sums.txt)
gpu-smallest-20261126T100401Z.proof: OK
gpu-smallest-20261126T100401Z.prove.txt: OK
gpu-smallest-20261126T100401Z.prove.txt.xz: OK
gpu-smallest-20261126T100401Z.samples.csv: OK
gpu-smallest-20261126T100401Z.verify.txt: OK
gpu-16x16-20261126T100401Z.proof: OK
gpu-16x16-20261126T100401Z.prove.txt: OK
gpu-16x16-20261126T100401Z.prove.txt.xz: OK
gpu-16x16-20261126T100401Z.samples.csv: OK
gpu-16x16-20261126T100401Z.verify.txt: OK
gpu-run-m10-16x16.log: OK
$ (cd out/m10/gpu && for f in *.prove.txt.xz; do xz -dkc $f | cmp - ${f%.xz} && echo "$f unpacks to ${f%.xz}"; done)
gpu-16x16-20261126T100401Z.prove.txt.xz unpacks to gpu-16x16-20261126T100401Z.prove.txt
gpu-smallest-20261126T100401Z.prove.txt.xz unpacks to gpu-smallest-20261126T100401Z.prove.txt
$ (cd out/m10/gpu && shasum -a 256 card-and-limits.txt m5-gpu-setup.txt reading-20261126T102835Z.txt sums.txt && wc -c *.proof *.prove.txt *.prove.txt.xz)
3a4c2d0e20d81fc0d299a85ad66fc3c5cca144df96570cf22e0e249f70d361ef  card-and-limits.txt
03674e32b34652d55e7c5ee170052d32ef33f562ffe63374360bd4f189822c16  m5-gpu-setup.txt
01f1b95bc6cc4eaf4d17324acbb8183810c24faa2c3f18ee45288b06503ed23d  reading-20261126T102835Z.txt
21d252dbc1c453461348b1b569b1ed4d0e74a91d2d9024191619bb58e842ba1e  sums.txt
 1272789 gpu-16x16-20261126T100401Z.proof
 1272697 gpu-smallest-20261126T100401Z.proof
 57871264 gpu-16x16-20261126T100401Z.prove.txt
   65017 gpu-smallest-20261126T100401Z.prove.txt
 1301008 gpu-16x16-20261126T100401Z.prove.txt.xz
    5148 gpu-smallest-20261126T100401Z.prove.txt.xz
 61787923 total
```
### 4. The machine and its set-up

`scripts/m5-gpu-setup.sh` on the machine, from the bundle that `scripts/m5-bundle.sh --model gemma3 16x16 512x512` made
at commit `befb9a3` (the scripts for the machine and the crates did not change between that commit and the recorded
one: `git diff --stat befb9a3 f6b2edd -- crates Cargo.toml Cargo.lock scripts/m5-gpu-run.sh scripts/m5-gpu-setup.sh
scripts/m10-gpu-runs.sh` prints nothing). Both guest programs came with the bundle; the machine computed each
program's key and found the recorded ones.

```
$ grep -E '^(20|===|\| NVIDIA-SMI|Linux|Architecture|CPU\(s\):|Model name|Thread|Core|Socket|NUMA|MemTotal|disk|system|card|CUDA|ACCEPTED|rustc|installed|libcudart|sp1-gpu-server|warning|    Finished|PROGRAM|IDENTICAL|SET UP|SETUP EXIT)' out/m10/gpu/m5-gpu-setup.txt
=== 1/7 the machine
| NVIDIA-SMI 615.71.09              KMD Version: 615.71.09     CUDA UMD Version: 13.4     |
Linux 6.8.0-147-generic x86_64
Architecture:                            x86_64
CPU(s):                                  256
Model name:                              AMD EPYC 7713 64-Core Processor
Thread(s) per core:                      2
Core(s) per socket:                      64
Socket(s):                               2
MemTotal:       1056579572 kB
disk free in this folder: 100G
system: Ubuntu 24.04.5 LTS
=== 2/7 may this card be used?
card: NVIDIA L40S, 49140 MiB, driver 615.71.09
CUDA version of the driver: 13.4
ACCEPTED: 1 card(s), none GeForce or Titan, CUDA 13.4
ACCEPTED: /dev/shm has 65011712 KiB
=== 3/7 apt packages: build-essential ca-certificates curl git procps python3 time tmux unzip
=== 4/7 Rust 1.99.0 and protoc
rustc 1.99.0 (b940084d7 2026-09-28)
installed: .tools/protoc-29.4 (libprotoc 29.4)
=== 5/7 SP1's GPU server and the CUDA runtime
libcudart.so.12: NVIDIA's package 12.8.90, in .tools/cuda-runtime-12.8.90, with its licence
sp1-gpu-server --version: 6.10.0
=== 6/7 the guest program file of the bundle, and the build
warning: intgpt2-sp1@0.1.0: Build skipped for intgpt2-guest at 2026-11-26 10:01:42 due to SP1_SKIP_PROGRAM_BUILD flag
warning: intgpt2-sp1@0.1.0: Build skipped for intgemma3-guest at 2026-11-26 10:01:42 due to SP1_SKIP_PROGRAM_BUILD flag
    Finished `release` profile [optimized] target(s) in 2m 14s
    Finished `release` profile [optimized] target(s) in 17.23s
    Finished `release` profile [optimized] target(s) in 17.59s
=== 7/7 the program of this build, and its verifying key as computed here
PROGRAM bytes=202456 sha256=c64603471a2f996f8e8e6346e4a3ed94b9b4cde67b4e90ee42d1547705494a5c
IDENTICAL: the program and its verifying key, computed on this machine, are the recorded ones
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
IDENTICAL: the second program and its verifying key, computed on this machine, are the recorded ones
SET UP. Next: scripts/m5-gpu-run.sh
SETUP EXIT 0
$ cat out/m10/gpu/card-and-limits.txt
2026-11-26T10:20:01Z
name, memory.total [MiB], ecc.mode.current, clocks.max.sm [MHz], clocks.max.memory [MHz], pcie.link.gen.max, pcie.link.gen.current, pcie.link.width.max, pcie.link.width.current, power.limit [W], power.max_limit [W], driver_version
NVIDIA L40S, 49140 MiB, Disabled, 2520 MHz, 9001 MHz, 4, 4, 16, 16, 350.00 W, 350.00 W, 615.71.09
6.8.0-147-generic
3060000 100000
367220752384
```
### 5. The run of 16 + 16 tokens, and the one reading of the driver's log

The log of `scripts/m5-gpu-run.sh --model gemma3` for the run that `scripts/m10-gpu-runs.sh` labelled `m10-16x16`: the
smallest proof first, then the request. Then the reading of 10:28:35Z: the lines of that log again, and after them
the last lines of the driver's own log at that moment, which show the hints of the full request made on the
machine and held to the bundle's line, the driver's estimate for its decision, and the start of the run `m10-full`.
Nothing later of that log was copied. Then the output of the verifier on the machine for the two proofs.

```
$ cat out/m10/gpu/gpu-run-m10-16x16.log
request 16x16, prover cuda, time cap 1 hours, a sample every 5 s
configuration m10-16x16: CPUs all (all), 255 CPUs this script may run on, the container's quota 30.60 CPUs
NVIDIA L40S, 49140 MiB, 615.71.09
Linux 6.8.0-147-generic x86_64
model gemma3
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
RUN proof=smallest label=m10-16x16 cpus=all cpu_list=all cpus_allowed=255 cpu_quota=30.60 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
start 2026-11-26T10:04:01Z: proof smallest, prover cuda, compressed
AFFINITY proof=smallest prove=0-254 gpu_server=0-254
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
end   2026-11-26T10:04:21Z: proof smallest, exit code 0, 20 s by the clock of this script
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
the guest program is the recorded one (crates/verifier-gemma3/program.txt)
hints values 2720 bytes 10880 sha256 3ecf24d491f5a5bd8c1a99f01b016785d363aec85552ccaa0375c920200876b3
native check of the hints, as the guest makes it:
hints digest dd39533096b1455e6df3d767d77919348fd9191190593e62a3a6e137d9931873
seed c10584243e80c932d3c23f54d409c53a3fe12b6ab403260754c5dc4951368ebb
checked logits 67042dfda5683aead81b6055d19c4dba238341f9dd82f49c0e7cc0c19c5f10d1
CHECKED hints=2720 challenges=352 weight_pass=2680 linear_rows=3022 attention=2448
proving: prover cuda, kind compressed, prompt 4 reply 5
[2m2026-11-26T10:04:01.653753Z[0m [32m INFO[0m initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
[2m2026-11-26T10:04:02.062490Z[0m [33m WARN[0m [2msp1_gpu_server::server[0m[2m:[0m Failed to remove orphaned socket: No such file or directory (os error 2)
[2m2026-11-26T10:04:02.062691Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Server listening @ /tmp/sp1-cuda-0.sock
[2m2026-11-26T10:04:02.115936Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Connection accepted
[2m2026-11-26T10:04:18.815122Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Running setup
[2m2026-11-26T10:04:18.863459Z[0m [32m INFO[0m starting proof generation [3mmode[0m[2m=[0mCompressed
[2m2026-11-26T10:04:18.863761Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Proving with mode: Compressed
[2m2026-11-26T10:04:19.270995Z[0m [32m INFO[0m [1mProveShard[0m[1m{[0m[3mproof_id[0m[2m=[0mproof_01m8bn0a1few18b9tbtz2xsh5a [3mtask_id[0m[2m=[0mlocal_worker_01m8bn0adee0rtykxr3nxxxwnj[1m}[0m[2m:[0m [2msp1_prover::worker::prover::core[0m[2m:[0m Initializing fixed PK cache
[2m2026-11-26T10:04:20.856236Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Destroying key
proof file: 1272697 bytes, sha256 f986c4541f2862cfd1991cc9f503d962c5db4561409f62f4f66058b9a29dba16, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 128 bytes: 0100000054c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad0c000000696e7467656d6d61332d7631040000000b000000000000001e000000110000000500000000000000000000000000000000000000000000000e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078
committed: mode 1 commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad semantics intgemma3-v1 prompt 4 tokens reply 5 tokens
committed: digest of the logits 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078
memory: peak resident memory of this process 39776256 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 12516839424 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=not-counted gas=not-counted client_s=0.853 setup_s=16.747 prove_s=1.917 sp1_verify_s=0.074 peak_rss_bytes=39776256 gpu_server_peak_rss_bytes=12516839424 proof_bytes=1272697 public_values_bytes=128 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
(157 lines at level debug left out here; they are in out/m5/gpu-smallest-20261126T100401Z.prove.txt)
verifying the proof smallest
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad semantics intgemma3-v1 prompt 4 tokens reply 5 tokens
proof file: 1272697 bytes, sha256 f986c4541f2862cfd1991cc9f503d962c5db4561409f62f4f66058b9a29dba16
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 128 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 96 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078 (a test aid)
VERIFIED
RUN proof=16x16 label=m10-16x16 cpus=all cpu_list=all cpus_allowed=255 cpu_quota=30.60 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
start 2026-11-26T10:04:21Z: proof 16x16, prover cuda, compressed
AFFINITY proof=16x16 prove=0-254 gpu_server=0-254
SERVER-ENV proof=16x16 
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-254
end   2026-11-26T10:27:55Z: proof 16x16, exit code 0, 1414 s by the clock of this script
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
the guest program is the recorded one (crates/verifier-gemma3/program.txt)
hints values 8803456 bytes 35213824 sha256 20618a4d5f8ce6aacdebe4d52f8b5d2fe2072e4ff8b145ff1cee3d68fe16e93a
native check of the hints, as the guest makes it:
hints digest 5947ed1f8cfb6014e8869f7459bc6d3820ab1a1b2709f57b5fb77b5b2070596d
seed 84a132b31e35d5d222f6b4b3bf2070c47d5d09233d534a173285567cfd8050db
checked logits 0594e7b11437f1c6e00567c3a978a4105d22a29ba07044b415d42a598c516225
CHECKED hints=8803456 challenges=407296 weight_pass=268042240 linear_rows=10692608 attention=2435328
proving: prover cuda, kind compressed, prompt 16 reply 16
[2m2026-11-26T10:04:26.406418Z[0m [32m INFO[0m initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
[2m2026-11-26T10:04:26.801709Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Server listening @ /tmp/sp1-cuda-0.sock
[2m2026-11-26T10:04:26.869169Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Connection accepted
[2m2026-11-26T10:04:44.450682Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Running setup
[2m2026-11-26T10:04:44.500146Z[0m [32m INFO[0m starting proof generation [3mmode[0m[2m=[0mCompressed
[2m2026-11-26T10:04:46.232562Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Proving with mode: Compressed
[2m2026-11-26T10:04:55.440680Z[0m [32m INFO[0m [1mProveShard[0m[1m{[0m[3mproof_id[0m[2m=[0mproof_01m8bn14rrfg88y64t0knkstm3 [3mtask_id[0m[2m=[0mlocal_worker_01m8bn1b6xfd0s99a84ph19ngp[1m}[0m[2m:[0m [2msp1_prover::worker::prover::core[0m[2m:[0m Initializing fixed PK cache
[2m2026-11-26T10:27:51.827252Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Destroying key
[2m2026-11-26T10:27:51.831149Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Connection disconnected
proof file: 1272789 bytes, sha256 b4a3c300c207e768ff51f12e486ed80f039128c511c0b32c4855a935cf4fbe51, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 220 bytes: 01000000917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df0c000000696e7467656d6d61332d7631100000000200000032030000d49f00004a090000fa0100009c26000091020000a2950000dc9c0300140200006af70000b83a000091020000fa010000f32400005f02000010000000f0010000e3390000440200005c040000400d0000d99c03006c000000719d0300e99c03003a9d0300d59c0300eb06000013020000fa010000da1d000052080000e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
committed: digest of the logits e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c
memory: peak resident memory of this process 926584832 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 30567550976 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=not-counted gas=not-counted client_s=0.827 setup_s=17.631 prove_s=1387.265 sp1_verify_s=0.061 peak_rss_bytes=926584832 gpu_server_peak_rss_bytes=30567550976 proof_bytes=1272789 public_values_bytes=220 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
(132003 lines at level debug left out here; they are in out/m5/gpu-16x16-20261126T100401Z.prove.txt)
verifying the proof 16x16
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
proof file: 1272789 bytes, sha256 b4a3c300c207e768ff51f12e486ed80f039128c511c0b32c4855a935cf4fbe51
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 220 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 188 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c (a test aid)
VERIFIED

RUN proof=smallest label=m10-16x16 cpus=all cpu_list=all cpus_allowed=255 cpu_quota=30.60 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=smallest prover=cuda samples=4 gpu_mem_mib=3577 gpu_util_percent=2 gpu_server_rss_kib=11303064 prove_rss_kib=39616
CPU proof=smallest samples=3 mean_cpu_busy_percent=1.7 mean_gpu_server_cpu_percent=72.7 mean_prove_cpu_percent=2.2
CONTAINER proof=smallest samples=3 mean_cpus=1.10 periods=154 throttled_periods=0 throttled_s=0.000
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=not-counted gas=not-counted client_s=0.853 setup_s=16.747 prove_s=1.917 sp1_verify_s=0.074 peak_rss_bytes=39776256 gpu_server_peak_rss_bytes=12516839424 proof_bytes=1272697 public_values_bytes=128 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
RUN proof=16x16 label=m10-16x16 cpus=all cpu_list=all cpus_allowed=255 cpu_quota=30.60 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=277 gpu_mem_mib=27319 gpu_util_percent=100 gpu_server_rss_kib=28111380 prove_rss_kib=607136
CPU proof=16x16 samples=276 mean_cpu_busy_percent=6.3 mean_gpu_server_cpu_percent=1243.6 mean_prove_cpu_percent=0.4
CONTAINER proof=16x16 samples=276 mean_cpus=12.46 periods=14086 throttled_periods=234 throttled_s=50.079
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=not-counted gas=not-counted client_s=0.827 setup_s=17.631 prove_s=1387.265 sp1_verify_s=0.061 peak_rss_bytes=926584832 gpu_server_peak_rss_bytes=30567550976 proof_bytes=1272789 public_values_bytes=220 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
GPU RUN DONE: 2 proof(s) made and verified, 1434 s
$ cat out/m10/gpu/reading-20261126T102835Z.txt
10:28:35Z
end   2026-11-26T10:04:21Z: proof smallest, exit code 0, 20 s by the clock of this script
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=not-counted gas=not-counted client_s=0.853 setup_s=16.747 prove_s=1.917 sp1_verify_s=0.074 peak_rss_bytes=39776256 gpu_server_peak_rss_bytes=12516839424 proof_bytes=1272697 public_values_bytes=128 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
VERIFIED
end   2026-11-26T10:27:55Z: proof 16x16, exit code 0, 1414 s by the clock of this script
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=not-counted gas=not-counted client_s=0.827 setup_s=17.631 prove_s=1387.265 sp1_verify_s=0.061 peak_rss_bytes=926584832 gpu_server_peak_rss_bytes=30567550976 proof_bytes=1272789 public_values_bytes=220 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
VERIFIED
SAMPLES proof=smallest prover=cuda samples=4 gpu_mem_mib=3577 gpu_util_percent=2 gpu_server_rss_kib=11303064 prove_rss_kib=39616
CPU proof=smallest samples=3 mean_cpu_busy_percent=1.7 mean_gpu_server_cpu_percent=72.7 mean_prove_cpu_percent=2.2
CONTAINER proof=smallest samples=3 mean_cpus=1.10 periods=154 throttled_periods=0 throttled_s=0.000
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=not-counted gas=not-counted client_s=0.853 setup_s=16.747 prove_s=1.917 sp1_verify_s=0.074 peak_rss_bytes=39776256 gpu_server_peak_rss_bytes=12516839424 proof_bytes=1272697 public_values_bytes=128 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
SAMPLES proof=16x16 prover=cuda samples=277 gpu_mem_mib=27319 gpu_util_percent=100 gpu_server_rss_kib=28111380 prove_rss_kib=607136
CPU proof=16x16 samples=276 mean_cpu_busy_percent=6.3 mean_gpu_server_cpu_percent=1243.6 mean_prove_cpu_percent=0.4
CONTAINER proof=16x16 samples=276 mean_cpus=12.46 periods=14086 throttled_periods=234 throttled_s=50.079
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=not-counted gas=not-counted client_s=0.827 setup_s=17.631 prove_s=1387.265 sp1_verify_s=0.061 peak_rss_bytes=926584832 gpu_server_peak_rss_bytes=30567550976 proof_bytes=1272789 public_values_bytes=220 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 30 threads, 8.02 s (weights file read before the clock started; writing out/m5/requests/512x512.hints.bin included)
IDENTICAL: the hints of 512 + 512 tokens made here are those of the bundle's line
the full request: 5673 s projected (1387.265 s times 4.089); 7675 s needed, 12950 s left
== 2026-11-26T10:28:11Z run m10-full: 512x512 --skip-smallest
$ cat out/m10/gpu/gpu-16x16-20261126T100401Z.verify.txt
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
proof file: 1272789 bytes, sha256 b4a3c300c207e768ff51f12e486ed80f039128c511c0b32c4855a935cf4fbe51
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 220 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 188 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c (a test aid)
VERIFIED
$ cat out/m10/gpu/gpu-smallest-20261126T100401Z.verify.txt
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 54c20f5d8c16668e1df734e36ed25d1dd7dc067e93c96e08579ee2cb30d1f1ad semantics intgemma3-v1 prompt 4 tokens reply 5 tokens
proof file: 1272697 bytes, sha256 f986c4541f2862cfd1991cc9f503d962c5db4561409f62f4f66058b9a29dba16
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 128 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 96 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078 (a test aid)
VERIFIED
```
### 6. The samples

Both tables of samples, whole.

```
$ cat out/m10/gpu/gpu-16x16-20261126T100401Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,13246,0,0,73540,,,,1795687461.762635,,,,
5,445,3,229952,607012,1.6,,89.6,1795687466.867835,1.50,52,0,0.000
10,489,0,6601740,607012,1.6,100.2,0.0,1795687471.973588,1.02,51,0,0.000
16,495,0,10354908,607136,1.9,100.2,0.0,1795687477.086341,1.03,51,0,0.000
21,4889,6,11420408,607136,2.1,120.0,0.0,1795687482.197091,1.22,51,0,0.000
26,10203,0,12690720,306344,1.8,113.1,14.5,1795687487.308059,1.31,51,0,0.000
31,10203,0,13406400,306344,1.9,76.4,0.0,1795687492.416318,1.23,51,0,0.000
36,25459,90,21094844,306344,7.6,1547.0,0.0,1795687497.527784,15.42,51,10,3.048
41,25461,12,21593224,306344,6.8,1388.4,0.0,1795687502.637397,13.96,51,4,1.019
46,25461,83,20606856,306344,6.5,1331.8,0.0,1795687507.738462,13.26,51,0,0.000
51,25461,95,20743404,306344,6.6,1356.0,0.0,1795687512.837869,13.87,51,0,0.000
56,25461,84,20812356,306344,7.0,1455.9,0.0,1795687517.950790,14.42,51,1,0.049
62,25461,49,20821980,306344,7.2,1448.5,0.0,1795687523.061135,14.64,51,1,0.379
67,25461,87,20256256,306344,7.3,1542.0,0.0,1795687528.157538,15.46,51,0,0.000
72,25461,85,21312260,306344,6.2,1257.1,0.0,1795687533.261151,12.35,51,0,0.000
77,25461,100,19975216,306344,7.2,1459.6,0.0,1795687538.369885,14.89,52,1,0.090
82,25461,32,20987204,306344,6.8,1461.8,0.0,1795687543.487687,14.45,51,0,0.000
87,25463,40,20988000,306344,6.2,1278.2,0.0,1795687548.589192,12.93,51,0,0.000
92,25463,44,21060608,306344,6.7,1401.4,0.0,1795687553.690190,13.71,51,0,0.000
97,25463,31,20848620,306344,6.9,1380.0,0.0,1795687558.791690,14.01,51,0,0.000
102,25463,96,20526220,306344,6.1,1318.9,0.0,1795687563.895408,13.25,51,0,0.000
107,25463,65,20900672,306344,6.8,1398.6,0.0,1795687568.997120,14.10,51,0,0.000
113,25463,91,20417888,306344,7.0,1469.7,0.0,1795687574.100210,14.65,51,2,0.065
118,25463,60,20793900,306344,6.5,1389.4,0.0,1795687579.205858,13.90,51,0,0.000
123,25463,82,20927076,306344,6.6,1381.1,0.0,1795687584.304868,13.90,51,0,0.000
128,25463,71,20462556,306344,6.9,1446.3,0.0,1795687589.407579,14.43,51,0,0.000
133,25463,94,21432304,306344,6.8,1348.8,0.0,1795687594.512472,13.58,51,1,0.059
138,25463,61,21139632,306344,6.9,1406.1,0.0,1795687599.618245,13.99,51,0,0.000
143,25463,47,20413216,306344,6.0,1230.8,0.0,1795687604.722576,12.37,51,0,0.000
148,25463,63,20090932,306344,6.8,1450.9,0.0,1795687609.827212,14.38,51,0,0.000
153,25463,83,20415696,306344,6.6,1368.2,0.0,1795687614.928238,13.90,51,3,0.630
159,25463,89,21075188,306344,6.6,1352.3,0.0,1795687620.035876,13.29,51,0,0.000
164,25463,96,21586400,306344,6.5,1365.0,0.0,1795687625.135788,13.89,51,1,0.076
169,25463,87,21644816,306344,6.8,1314.3,0.0,1795687630.251879,12.86,51,1,0.439
174,25463,83,21406464,306344,7.0,1442.0,0.0,1795687635.356894,14.77,51,0,0.000
179,25463,81,21180708,306344,7.0,1491.2,0.0,1795687640.467456,14.80,52,1,0.010
184,25463,27,20728276,306344,6.2,1254.8,0.0,1795687645.566853,12.67,51,0,0.000
189,25463,97,21158528,306344,7.3,1534.2,0.0,1795687650.671702,15.20,51,1,0.306
194,25463,83,20392940,306344,6.4,1342.2,0.0,1795687655.772854,13.58,51,1,0.056
199,25463,93,20087420,306344,6.9,1469.4,0.0,1795687660.875568,14.71,51,0,0.000
204,25463,100,20365620,306344,7.2,1420.6,0.0,1795687665.974870,14.20,51,2,0.046
210,25463,95,20596348,306344,7.0,1469.2,0.0,1795687671.081093,14.49,51,0,0.000
215,25463,16,21167820,306344,7.0,1397.8,0.0,1795687676.183420,14.07,51,1,0.094
220,25463,95,21000448,306344,6.6,1365.8,0.0,1795687681.282947,13.58,51,1,0.001
225,25463,81,21380488,306344,6.9,1438.9,0.0,1795687686.386629,14.61,51,0,0.000
230,25463,92,21303764,306344,6.6,1306.9,0.0,1795687691.488530,13.08,51,0,0.000
235,25463,69,20803460,306344,6.4,1332.2,0.0,1795687696.593108,13.41,51,2,0.107
240,25463,84,20061940,306344,7.0,1387.6,0.0,1795687701.695384,13.75,51,0,0.000
245,25463,73,20596412,306344,7.1,1471.7,0.0,1795687706.794806,14.75,51,3,0.147
250,25463,84,20634576,306344,6.8,1415.3,0.0,1795687711.897802,14.23,51,1,0.001
255,25463,35,21066868,306344,6.4,1333.5,0.0,1795687717.000173,13.43,51,0,0.000
261,25463,89,20177824,306344,7.2,1481.1,0.0,1795687722.094465,14.87,51,2,0.113
266,25463,25,20477804,306344,7.1,1468.8,0.0,1795687727.196667,14.68,51,1,0.015
271,25463,98,20904088,306344,6.3,1310.4,0.0,1795687732.294488,12.91,51,1,0.175
276,25463,99,20373360,306344,6.9,1435.6,0.0,1795687737.394522,14.31,51,1,0.057
281,25463,95,21064860,306344,7.0,1408.1,0.0,1795687742.493638,14.09,51,1,0.092
286,25463,33,20868800,306344,6.8,1403.9,0.0,1795687747.595529,14.26,51,0,0.000
291,25463,61,21091584,306344,6.5,1375.6,0.0,1795687752.696012,13.63,51,0,0.000
296,25463,93,20167288,306344,6.8,1420.2,0.0,1795687757.794903,14.48,51,0,0.000
301,25463,91,20682268,306344,6.8,1394.7,0.0,1795687762.908581,13.95,51,0,0.000
307,25463,94,20747392,306344,7.0,1430.5,0.0,1795687768.011132,14.04,51,0,0.000
312,25463,86,20881916,306344,7.0,1428.5,0.0,1795687773.114257,14.48,51,0,0.000
317,25463,82,20885096,306344,6.6,1309.6,0.0,1795687778.217135,13.24,51,1,0.190
322,25463,13,21151068,306344,6.6,1390.0,0.0,1795687783.327120,13.81,51,1,0.003
327,25463,83,21092120,306344,6.4,1314.9,0.0,1795687788.430066,13.24,51,0,0.000
332,25463,72,21079888,306344,6.5,1254.1,0.0,1795687793.537119,12.82,51,1,0.474
337,25463,97,20253196,306344,6.6,1317.5,0.0,1795687798.630122,13.10,51,0,0.000
342,25463,84,21766744,306344,7.0,1443.8,0.0,1795687803.730399,14.66,51,0,0.000
347,25463,81,22420756,306344,6.5,1342.2,0.0,1795687808.833634,13.53,51,1,0.035
352,25463,97,20914944,306344,6.9,1403.5,0.0,1795687813.935308,13.89,51,0,0.000
358,25815,100,24579172,306344,7.1,1485.1,0.0,1795687819.037386,14.87,51,1,0.002
363,27319,58,25656164,306344,7.7,1621.9,0.0,1795687824.138536,16.40,51,5,1.469
368,27319,84,25836480,306344,8.1,1757.8,0.0,1795687829.237789,17.54,51,3,0.676
373,27319,31,24413004,306344,8.2,1754.6,0.0,1795687834.342751,17.44,51,4,0.869
378,27319,96,26246556,306344,8.0,1721.4,0.0,1795687839.437772,17.39,51,7,1.954
383,27319,85,23359660,306344,8.7,1921.2,0.0,1795687844.535376,19.07,51,7,1.186
388,27319,54,26186744,306344,7.5,1505.9,0.0,1795687849.638611,15.14,51,1,0.226
393,27319,94,23480556,306344,8.9,1917.3,0.0,1795687854.735826,19.28,51,3,0.694
398,27319,0,28111380,306344,8.7,1916.9,0.0,1795687859.836406,19.11,51,8,1.089
403,27319,85,25968036,306344,7.2,1521.4,0.0,1795687864.931257,15.28,51,3,1.101
409,27319,52,24215744,306344,8.8,1776.8,0.0,1795687870.027723,17.70,51,5,1.586
414,27319,68,24770684,306344,8.9,1883.1,0.0,1795687875.126626,18.94,51,2,0.335
419,27319,83,24533660,306344,8.2,1781.7,0.0,1795687880.230383,17.73,51,4,0.689
424,27319,98,26577112,306344,8.1,1669.7,0.0,1795687885.323877,16.58,51,5,0.657
429,27319,84,25927684,306344,8.9,1982.4,0.0,1795687890.415111,19.76,51,6,1.874
434,27319,93,25289228,306344,7.6,1621.8,0.0,1795687895.531068,16.23,51,2,0.429
439,27319,95,24231164,306344,8.4,1806.3,0.0,1795687900.624060,18.36,51,1,0.558
444,27319,23,26201072,306344,8.3,1691.0,0.0,1795687905.722718,16.64,51,0,0.000
449,27319,100,24569228,306344,8.8,1906.3,0.0,1795687910.831393,19.03,51,1,0.670
454,27319,32,25402116,306344,7.7,1640.3,0.0,1795687915.933230,16.57,51,4,1.974
460,27319,83,23867916,306344,8.7,1759.1,0.0,1795687921.055135,17.68,51,6,1.998
465,27319,85,25010872,306344,9.3,1921.4,0.0,1795687926.154838,19.28,51,5,1.061
470,27319,100,25381888,306344,8.6,1916.3,0.0,1795687931.258444,18.99,51,3,1.054
475,27319,93,25357984,306344,7.3,1536.0,0.0,1795687936.360476,15.37,51,5,1.764
480,27319,93,25498472,306344,8.4,1776.2,0.0,1795687941.457704,17.91,51,7,1.962
485,27319,25,24996144,306344,8.8,1918.7,0.0,1795687946.557364,19.27,51,1,0.334
490,27319,100,26584184,306344,7.7,1680.4,0.0,1795687951.666161,16.76,52,2,1.040
495,27319,80,23956708,306344,8.2,1737.7,0.0,1795687956.768138,17.13,51,3,0.172
500,27319,96,27658652,306344,8.9,1867.0,0.0,1795687961.858725,18.99,50,5,1.638
505,27319,84,27139768,306344,7.1,1462.3,0.0,1795687966.976664,14.42,52,3,0.532
511,27319,7,24447148,306344,8.8,1873.2,0.0,1795687972.070560,18.72,51,4,1.517
516,27319,91,24911852,306344,8.4,1781.7,0.2,1795687977.167771,18.01,51,8,1.442
521,27319,78,26797568,306344,7.6,1633.6,0.0,1795687982.276365,16.19,51,2,0.214
526,27319,82,24708992,306344,8.5,1844.0,0.0,1795687987.373277,18.61,51,3,0.349
531,27319,91,26351912,306344,7.8,1657.5,0.0,1795687992.476639,16.59,51,4,0.182
536,27319,96,25647800,306344,9.0,1855.6,0.0,1795687997.592103,18.51,51,2,0.234
541,27319,92,25426688,306344,8.5,1874.6,0.0,1795688002.692922,18.56,51,2,0.065
546,27319,88,26038408,306344,7.8,1634.4,0.0,1795688007.784899,16.54,51,3,0.680
551,27319,85,25861088,306344,8.0,1731.6,0.0,1795688012.886528,17.21,51,5,0.529
556,27319,94,22562192,306344,7.9,1668.4,0.0,1795688017.984656,16.79,51,4,0.319
562,27319,100,26618636,306344,8.9,1956.9,0.0,1795688023.087229,19.49,51,5,1.639
567,27319,75,25092888,306344,7.5,1536.2,0.0,1795688028.193412,15.14,51,0,0.000
572,27319,50,24348364,306344,9.3,1996.1,0.0,1795688033.296508,19.99,51,11,2.581
577,27319,100,24807868,306344,6.9,1442.4,0.0,1795688038.390864,14.59,51,1,0.363
582,27319,30,23590444,306344,8.0,1745.8,0.0,1795688043.492252,17.35,51,2,0.397
587,27319,91,23473324,306344,8.1,1731.2,0.0,1795688048.588529,17.43,51,3,0.105
592,27319,89,21830364,306344,7.8,1661.4,0.0,1795688053.692117,16.81,51,2,0.396
597,27319,94,22608236,306344,5.5,1097.5,0.0,1795688058.804595,11.03,51,1,0.114
602,27319,33,18508312,306344,5.1,956.4,0.0,1795688063.905241,9.59,51,0,0.000
607,27319,75,22261936,306344,8.8,1867.8,0.0,1795688068.998899,18.67,51,5,1.005
613,27319,70,24333556,306344,6.5,1332.3,0.0,1795688074.103665,13.29,51,0,0.000
618,27319,61,18832076,306344,5.8,1117.5,0.0,1795688079.200174,11.18,51,2,0.182
623,27319,38,19152244,306344,6.1,1221.2,0.0,1795688084.302311,12.26,51,0,0.000
628,27319,98,19916952,306344,5.6,1128.8,0.0,1795688089.405286,11.29,51,0,0.000
633,27319,100,20420520,306344,5.9,1136.9,0.0,1795688094.508394,11.28,51,0,0.000
638,27319,55,20539676,306344,5.6,1058.0,0.0,1795688099.610531,10.76,51,0,0.000
643,27319,97,18447448,306344,5.5,1017.1,0.0,1795688104.707250,10.10,51,0,0.000
648,27319,99,19754456,306344,6.4,1262.7,0.0,1795688109.801101,12.80,51,0,0.000
653,27319,92,20276436,306344,6.1,1172.5,0.0,1795688114.909672,11.68,51,0,0.000
659,27319,99,19834408,306344,5.4,1060.5,0.0,1795688120.006830,10.66,51,0,0.000
664,27319,96,19358872,306344,5.7,1125.4,0.0,1795688125.112402,11.15,51,0,0.000
669,27319,99,19333096,306344,5.6,1102.7,0.0,1795688130.243672,11.15,51,0,0.000
674,27319,84,19976440,306344,5.7,1138.7,0.0,1795688135.351864,11.38,51,0,0.000
679,27319,65,19877600,306344,5.7,1096.7,0.0,1795688140.451917,10.96,51,0,0.000
684,27319,88,19320852,306344,6.0,1177.4,0.0,1795688145.556074,11.81,51,0,0.000
689,27319,78,19508016,306344,6.2,1167.2,0.0,1795688150.652469,11.51,51,0,0.000
694,27319,98,20202040,306344,5.7,1107.3,0.0,1795688155.760624,11.16,51,0,0.000
699,27319,81,19516356,306344,5.5,1070.1,0.0,1795688160.860742,10.77,51,0,0.000
704,27319,88,19770356,306344,6.1,1153.6,0.0,1795688165.961290,11.57,51,0,0.000
710,27319,100,20282728,306344,11.7,1160.2,0.0,1795688171.072450,11.35,52,0,0.000
715,27319,80,19120328,306344,5.4,1052.3,0.0,1795688176.167851,10.51,51,0,0.000
720,27319,86,18824760,306344,5.8,1183.9,0.0,1795688181.269360,12.05,51,0,0.000
725,27319,49,19787372,306344,6.2,1149.3,0.0,1795688186.368855,11.47,51,1,0.017
730,27319,80,19960016,306344,5.8,1104.5,0.0,1795688191.464590,11.07,50,0,0.000
735,27319,94,19724180,306344,5.9,1143.2,0.0,1795688196.564489,11.48,51,0,0.000
740,27319,31,20763440,306344,5.7,1166.4,0.0,1795688201.665857,11.65,51,0,0.000
745,27319,37,19452616,306344,5.2,1000.6,0.0,1795688206.763820,9.96,51,0,0.000
750,27319,100,19206440,306344,5.8,1119.6,0.0,1795688211.865329,11.30,52,0,0.000
755,27319,95,19565304,306344,5.7,1148.7,0.0,1795688216.971161,11.26,51,0,0.000
761,27319,94,18741524,306344,6.0,1132.4,0.0,1795688222.071035,11.57,51,0,0.000
766,27319,97,19702068,306344,6.1,1145.0,0.0,1795688227.171135,11.45,51,0,0.000
771,27319,97,20655000,306344,5.9,1207.3,0.0,1795688232.272299,11.94,51,0,0.000
776,27319,82,19786092,306344,5.2,994.1,0.0,1795688237.373894,10.07,51,0,0.000
781,27319,91,19728128,306344,5.6,1101.8,0.0,1795688242.472450,11.07,51,0,0.000
786,27319,93,19656232,306344,5.5,1130.1,0.0,1795688247.581889,11.27,51,0,0.000
791,27319,86,19931728,306344,5.5,1081.3,0.0,1795688252.686298,10.67,51,0,0.000
796,27319,87,19621704,306344,5.5,1095.7,0.0,1795688257.788307,11.10,51,0,0.000
801,27319,48,20078548,306344,6.4,1210.2,0.0,1795688262.885863,12.16,51,0,0.000
806,27319,100,19367860,306344,5.6,1148.9,0.0,1795688267.990439,11.29,51,0,0.000
812,27319,100,20444172,306344,5.7,1154.4,0.0,1795688273.092115,11.75,51,0,0.000
817,27319,89,19494320,306344,5.4,1021.0,0.0,1795688278.188507,10.05,51,0,0.000
822,27319,98,19298948,306344,5.7,1156.3,0.0,1795688283.290422,11.67,51,0,0.000
827,27319,18,20303360,306344,5.8,1135.9,0.0,1795688288.399064,11.43,51,0,0.000
832,27319,98,19783180,306344,5.5,1051.1,0.0,1795688293.507493,10.47,51,0,0.000
837,27319,34,20207252,306344,5.9,1115.5,0.0,1795688298.610073,11.11,51,0,0.000
842,27319,73,20013024,306344,6.2,1122.0,0.0,1795688303.713406,11.32,51,0,0.000
847,27319,81,19086084,306344,5.8,1157.8,0.0,1795688308.815697,11.64,51,0,0.000
852,27319,94,20109552,306344,6.1,1209.8,0.0,1795688313.921634,12.13,51,0,0.000
858,27319,84,20308956,306344,5.4,1007.7,0.0,1795688319.024939,10.05,51,0,0.000
863,27319,26,19593560,306344,5.8,1111.8,0.0,1795688324.127352,11.12,51,0,0.000
868,27319,99,19390876,306344,5.6,1127.1,0.0,1795688329.226175,11.30,51,0,0.000
873,27319,97,19428948,306344,5.7,1147.5,0.0,1795688334.325147,11.30,51,0,0.000
878,27319,93,19749604,306344,5.7,1083.9,0.0,1795688339.435521,11.03,51,0,0.000
883,27319,34,21039348,306344,6.3,1147.2,0.0,1795688344.535293,11.36,51,0,0.000
888,27319,82,19879248,306344,4.9,939.2,0.0,1795688349.633432,9.56,51,0,0.000
893,27319,37,19105912,306344,5.4,1078.6,0.0,1795688354.747357,10.78,51,0,0.000
898,27319,91,19117468,306344,5.4,1095.5,0.0,1795688359.847241,10.99,51,0,0.000
903,27319,11,19139392,306344,5.3,1038.5,0.0,1795688364.950631,10.39,51,0,0.000
909,27319,97,20319448,306344,5.9,1156.4,0.0,1795688370.049305,11.59,51,0,0.000
914,27319,99,20158220,306344,5.3,1058.4,0.0,1795688375.160917,10.47,51,0,0.000
919,27319,97,20022876,306344,5.5,1021.6,0.0,1795688380.276289,10.27,52,0,0.000
924,27319,88,18996616,306344,6.0,1145.0,0.0,1795688385.376563,11.39,51,0,0.000
929,27319,98,19491668,306344,5.3,1059.8,0.0,1795688390.489239,10.73,51,0,0.000
934,27319,53,19568568,306344,5.5,1069.9,0.0,1795688395.590535,10.72,51,0,0.000
939,27319,91,19322348,306344,5.8,1134.8,0.0,1795688400.694512,11.12,51,0,0.000
944,27319,97,20011480,306344,6.0,1130.7,0.0,1795688405.792509,11.41,51,0,0.000
949,27319,95,19381972,306344,5.2,1008.4,0.0,1795688410.887730,10.32,51,0,0.000
955,27319,71,20047456,306344,6.0,1184.5,0.0,1795688416.008435,11.55,51,0,0.000
960,27319,93,20218004,306344,5.7,1014.1,0.0,1795688421.112344,10.37,51,0,0.000
965,27319,26,19256668,306344,5.6,1073.9,0.0,1795688426.215875,10.52,51,0,0.000
970,27319,97,19295220,306344,5.7,1139.9,0.0,1795688431.319830,11.72,51,0,0.000
975,27319,35,20101116,306344,5.8,1103.3,0.0,1795688436.428115,11.03,51,0,0.000
980,27319,67,20428844,306344,5.4,1044.8,0.0,1795688441.527381,10.32,51,0,0.000
985,27319,80,19976548,306344,5.0,993.9,0.0,1795688446.636418,10.02,51,0,0.000
990,27319,93,19391276,306344,5.5,1065.4,0.0,1795688451.745370,10.57,51,0,0.000
995,27319,100,19137908,306344,6.3,1154.2,0.0,1795688456.842794,11.73,51,0,0.000
1000,27319,100,20439800,306344,6.2,1154.8,0.0,1795688461.944138,11.38,51,0,0.000
1006,27319,98,20151636,306344,6.2,1079.2,0.0,1795688467.047669,10.95,51,0,0.000
1011,27319,75,20213744,306344,5.7,1136.1,0.0,1795688472.155496,11.12,51,0,0.000
1016,27319,100,18994436,306344,5.2,982.5,0.0,1795688477.260415,10.09,51,0,0.000
1021,27319,99,19777156,306344,6.1,1150.9,0.0,1795688482.359915,11.46,51,0,0.000
1026,27319,100,21390164,306344,5.9,1090.4,0.0,1795688487.461436,10.71,51,0,0.000
1031,27319,71,19607052,306344,4.9,920.6,0.0,1795688492.564513,9.36,51,0,0.000
1036,27319,100,18964576,306344,6.0,1153.9,0.0,1795688497.666581,11.65,52,0,0.000
1041,27319,100,19904100,306344,6.3,1166.0,0.0,1795688502.782306,11.58,51,0,0.000
1046,27319,73,19855316,306344,5.7,1026.7,0.0,1795688507.878373,10.20,51,0,0.000
1051,27319,100,19980464,306344,5.7,1136.9,0.0,1795688512.974118,11.61,51,0,0.000
1057,27319,36,19944884,306344,5.6,1036.3,0.0,1795688518.072531,10.27,51,0,0.000
1062,27319,20,19740960,306344,5.4,1063.5,0.0,1795688523.175449,10.62,51,0,0.000
1067,27319,75,19999140,306344,5.4,1066.8,0.0,1795688528.283846,10.74,51,0,0.000
1072,27319,72,19205876,306344,5.5,1016.9,0.0,1795688533.389040,10.24,51,0,0.000
1077,27319,44,19899404,306344,5.4,1050.7,0.0,1795688538.492760,10.48,51,0,0.000
1082,27319,94,20109916,306344,6.1,1125.9,0.0,1795688543.588798,11.27,51,0,0.000
1087,27319,75,20040208,306344,6.0,1091.6,0.0,1795688548.689405,10.98,51,0,0.000
1092,27319,84,20328636,306344,5.7,1149.4,0.0,1795688553.794238,11.26,51,0,0.000
1097,27319,79,20209044,306344,5.7,1071.5,0.0,1795688558.893809,10.73,51,0,0.000
1102,27319,82,19389016,306344,5.7,1063.2,0.0,1795688563.993274,10.70,51,0,0.000
1108,27319,95,19531324,306344,5.7,1096.7,0.0,1795688569.092725,11.05,51,0,0.000
1113,27319,94,20338088,306344,5.8,1104.1,0.0,1795688574.201183,11.12,51,0,0.000
1118,27319,83,19930580,306344,5.6,1083.7,0.0,1795688579.316249,10.89,51,0,0.000
1123,27319,92,20854004,306344,6.2,1171.1,0.0,1795688584.429228,11.58,51,0,0.000
1128,27319,90,20360104,306344,5.9,1116.5,0.0,1795688589.526346,11.18,51,0,0.000
1133,27319,79,19968760,306344,5.6,1077.0,0.0,1795688594.628724,10.89,51,0,0.000
1138,27319,34,19702368,306344,5.5,1134.4,0.0,1795688599.731115,11.38,51,0,0.000
1143,27319,90,19612272,306344,5.5,1024.8,0.0,1795688604.832393,10.22,51,0,0.000
1148,27319,83,19652196,306344,5.6,1113.1,0.0,1795688609.940812,11.04,51,0,0.000
1154,27319,85,20977368,306344,5.8,1163.9,0.0,1795688615.049042,11.75,51,0,0.000
1159,27319,83,19376524,306344,4.9,940.9,0.0,1795688620.156459,9.20,51,0,0.000
1164,27319,95,19451304,306344,6.5,1154.6,0.0,1795688625.260299,11.77,51,0,0.000
1169,27319,22,20437976,306344,5.8,1063.8,0.0,1795688630.356383,10.62,51,0,0.000
1174,27319,81,19739576,306344,5.5,1099.0,0.0,1795688635.455464,11.01,51,0,0.000
1179,27319,94,19648376,306344,5.6,1041.7,0.0,1795688640.559234,10.40,51,0,0.000
1184,27319,28,19213600,306344,5.6,1099.0,0.0,1795688645.666297,11.02,52,0,0.000
1189,27319,99,18815652,306344,5.2,1024.6,0.0,1795688650.763481,10.30,50,0,0.000
1194,27319,79,20737544,306344,5.8,1176.1,0.2,1795688655.866771,11.54,52,0,0.000
1199,27319,33,19229424,306344,5.0,935.5,0.0,1795688660.976538,9.57,51,0,0.000
1205,27319,94,19792040,306344,6.0,1115.9,0.0,1795688666.089364,11.18,51,0,0.000
1210,27319,94,20941972,306344,5.8,1127.5,0.0,1795688671.195925,11.30,51,0,0.000
1215,27319,90,19860568,306344,5.2,972.9,0.2,1795688676.298374,9.54,51,0,0.000
1220,27319,94,20305740,306344,5.7,1132.8,0.0,1795688681.398734,11.43,51,0,0.000
1225,27319,99,19589360,306344,5.3,999.4,0.0,1795688686.497935,10.09,51,0,0.000
1230,27319,94,19602452,306344,5.6,1095.7,0.0,1795688691.608306,10.91,51,0,0.000
1235,27319,85,20533184,306344,5.8,1120.6,0.0,1795688696.714782,11.29,51,0,0.000
1240,27319,70,20425624,306344,5.4,996.1,0.0,1795688701.823648,9.97,51,0,0.000
1245,27319,85,19103644,306344,6.1,1126.5,0.0,1795688706.932489,11.22,51,0,0.000
1251,27319,87,19364528,306344,6.1,1167.3,0.0,1795688712.032723,11.77,51,0,0.000
1256,27319,94,20019412,306344,5.9,1167.8,0.0,1795688717.154232,11.47,51,0,0.000
1261,27319,88,20028264,306344,5.7,1048.9,0.0,1795688722.259513,10.69,51,0,0.000
1266,27319,99,20158828,306344,5.4,1087.8,0.0,1795688727.364507,10.65,51,0,0.000
1271,27319,90,19341496,306344,5.4,1038.7,0.0,1795688732.464103,10.54,51,0,0.000
1276,27319,61,19884812,306344,5.7,1064.9,0.0,1795688737.571431,10.74,52,0,0.000
1281,27319,52,19568424,306344,5.4,1082.1,0.0,1795688742.673454,10.94,51,0,0.000
1286,27319,89,19027012,306344,5.8,1024.5,0.0,1795688747.788142,10.22,51,0,0.000
1291,27319,82,19539980,306344,6.6,1233.0,0.0,1795688752.893100,12.35,51,0,0.000
1296,27319,100,19973088,306344,5.5,1004.7,0.0,1795688757.995643,9.88,51,0,0.000
1302,27319,61,19656084,306344,5.5,1069.9,0.0,1795688763.090287,10.87,51,0,0.000
1307,27319,89,19596552,306344,6.0,1153.6,0.0,1795688768.192913,11.64,51,0,0.000
1312,27319,67,19075188,306344,5.5,1077.0,0.0,1795688773.298655,10.76,51,0,0.000
1317,27319,83,18910756,306344,5.5,1037.3,0.0,1795688778.402348,10.45,51,0,0.000
1322,27319,97,20026872,306344,5.8,1162.4,0.0,1795688783.512567,11.63,51,0,0.000
1327,27319,99,20179900,306344,6.1,1107.8,0.0,1795688788.614357,10.86,51,0,0.000
1332,27319,43,19251068,306344,5.8,1013.3,0.0,1795688793.723227,10.63,51,1,0.004
1337,27319,87,20004712,306344,5.4,1080.2,0.0,1795688798.834190,10.78,51,0,0.000
1342,27319,86,21186140,306344,5.9,1131.2,0.0,1795688803.940491,11.28,51,0,0.000
1348,27319,100,21166292,306344,5.5,1053.0,0.0,1795688809.050443,10.27,51,0,0.000
1353,27319,39,21292092,306344,6.3,1268.3,0.0,1795688814.147942,12.64,51,0,0.000
1358,27319,82,23432664,306344,6.5,1343.0,0.0,1795688819.242727,13.74,51,1,0.308
1363,27319,100,26813088,306344,7.1,1446.2,0.0,1795688824.341819,14.30,51,1,0.001
1368,27319,76,20819812,306344,6.2,1168.5,0.0,1795688829.442148,11.64,51,1,0.067
1373,27319,88,17453328,306344,4.5,636.9,0.0,1795688834.538070,6.54,51,0,0.000
1378,27319,38,16980152,306344,3.4,552.5,0.0,1795688839.636464,5.55,51,0,0.000
1383,27319,23,16611708,306344,3.8,549.5,0.0,1795688844.759357,5.56,51,0,0.000
1388,27319,98,16225416,306344,3.4,516.7,0.0,1795688849.888009,5.17,52,0,0.000
1393,27319,94,15944472,306344,3.5,580.4,0.0,1795688854.998715,5.80,51,0,0.000
1399,27319,60,15680404,306344,3.6,565.4,0.0,1795688860.102163,5.67,51,0,0.000
1404,27319,39,15117156,306344,3.4,523.2,0.0,1795688865.204881,5.28,51,0,0.000
1409,27319,37,14490128,306344,3.3,394.3,0.0,1795688870.304062,3.97,51,0,0.000
$ cat out/m10/gpu/gpu-smallest-20261126T100401Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,17168,,,,1795687441.255071,,,,
5,485,0,6391352,39492,1.9,,6.7,1795687446.332191,1.06,51,0,0.000
10,493,0,8873116,39492,1.5,100.2,0.0,1795687451.462201,1.03,51,0,0.000
15,3577,2,11303064,39616,1.7,118.0,0.0,1795687456.571696,1.21,52,0,0.000
```
### 7. The permit of the GPU server while the proof of 16 + 16 tokens was made

From the server's lines at level debug in the proof's output (`research/evidence/sp1-findings.md`, section H15).

```
$ python3 -I model/m5_proof.py --permits out/m10/gpu/gpu-16x16-20261126T100401Z.prove.txt
== the GPU permit of SP1's server while each proof was made, from its lines at level debug (research/evidence/sp1-findings.md, section H15; times measured, sums and shares derived)
  The server has one permit; a proof holds it from before its shard's traces are on the card until the shard is proved. `Proving shard` is printed once the traces are on the card.
  gpu-16x16-20261126T100401Z: 1,385.595 s from `Proving with mode` to `Destroying key`; 4,508 permits released in it, held 1,374.5 s in all (99.2 %), free 11.1 s
    no two permits overlapped; the shortest time from a release to the next taking 0.032 ms
    a core shard, with the fixed key: 1,931 permits, held 851.9 s; before its `Proving shard` 41.2 s of it (4.8 %, over the 1,931 with such a line)
    a normalize proof: 1,931 permits, held 433.6 s; before its `Proving shard` 163.1 s of it (37.6 %, over the 1,931 with such a line)
    a compress proof: 644 permits, held 88.9 s; before its `Proving shard` 6.9 s of it (7.8 %, over the 644 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 211.2 s in all, median 0.031 s, largest 0.193 s
    the permit free: 0.8 s before the first permit; 0.5 s of the 2.0 s after the last core shard's permit, when only recursion proofs were left; 9.8 s between
    the 1,873 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 5,838.0 s in all, median 3.037 s; core permit held 827.6 s in all, median 0.445 s; between the two permits 3,208.1 s in all, median 1.739 s; normalize permit held 421.7 s in all, median 0.221 s; 7.43 tasks in flight on average
    samples inside that time: 272, with the GPU at 0 % in 3; at those moments the permit was held, before its `Proving shard` in 0; held, after its `Proving shard` in 1; free in 2
```
### 8. The proof of 16 + 16 tokens verified here, and what the verifier refuses

`scripts/m5-gpu-verify.sh --model gemma3`: the verifier built from `crates/verifier-gemma3`, no weights, no hints, no
GPU. Then the first verifier on the same proof, which must refuse it for its program, and the second verifier on
the smallest proof that the machine made, of the synthetic model `gemma3-synth-c`, against the request of section 2.
A refusal shows that this change was refused, and nothing about changes that were not tried.

```
$ scripts/m5-gpu-verify.sh --model gemma3 out/m10/gpu/gpu-16x16-20261126T100401Z.proof

## Machine and tool versions
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ uname -srm
Darwin 24.6.0 arm64
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ python3 --version
Python 3.14.7

## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
$ /usr/bin/time -l env -u PROTOC cargo build --release --locked --manifest-path crates/verifier-gemma3/Cargo.toml 2>&1 | grep -E '^(warning|error|    Finished)| real |maximum resident'
    Finished `release` profile [optimized] target(s) in 0.29s
        0.32 real         0.03 user         0.06 sys
            58048512  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request tests/requests/gemma3-16x16.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 16 tokens reply 16 tokens
proof file: 1272789 bytes, sha256 b4a3c300c207e768ff51f12e486ed80f039128c511c0b32c4855a935cf4fbe51
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 220 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 188 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values e6257d1cb4949b422521616a653315468c33da5a66796e129cf3bc641ed00d1c (a test aid)
VERIFIED
        0.41 real         0.06 user         0.01 sys
             8257536  maximum resident set size
             7012760  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m10/gpu/gpu-16x16-20261126T100401Z.proof tests/requests/gemma3-16x16.txt out/m5/gpu-changed
in out/m5/gpu-changed:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 2 to 3
  reply.txt: the request with reply token 15 changed from 2130 to 2131
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 636394 of 1272789 changed
  half.proof: the first 636394 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request tests/requests/gemma3-16x16.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request tests/requests/gemma3-16x16.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request out/m5/gpu-changed/commitment.txt --commitment 017470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request out/m5/gpu-changed/semantics.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request out/m5/gpu-changed/prompt.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 2, expected 3
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request out/m5/gpu-changed/reply.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-reply: the proof is about another claim: reply token 15 is 2130, expected 2131
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m5/gpu-changed/public-values.proof --request out/m5/gpu-changed/reply.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m5/gpu-changed/flipped.proof --request tests/requests/gemma3-16x16.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m5/gpu-changed/half.proof --request tests/requests/gemma3-16x16.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m5/gpu-changed/short.proof --request tests/requests/gemma3-16x16.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request tests/requests/gemma3-16x16.txt --commitment 017470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ crates/verifier/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request tests/requests/gemma3-16x16.txt --commitment $(sed -n 's/^commitment //p' tests/expected/gemma3-int.digests.txt) --semantics intgemma3-v1 | tail -1
REFUSED program: the proof is about another program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-smallest-20261126T100401Z.proof --request out/m10/proofs/synth-c-4x5.txt --commitment $(sed -n 's/^commitment //p' tests/fixtures/gemma3-synth-c.greedy.txt) --semantics intgemma3-v1 | tail -3
check: the public values are the expected claim, 96 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078 (a test aid)
VERIFIED
```
### 9. The shards of the proof, beside those of GPT-2's proof of the same request at milestone M9

`model/m5_proof.py --chunks` on the output of the proof of section 3 and on that of run R5 of milestone M9, which is
not tracked either; its SHA-256 is the one that M9's record lists. What SP1's source says ends a shard, and the three
constants used here: `research/evidence/sp1-findings.md`, section H16. Run at commit `002e3d9`.

```
$ shasum -a 256 out/m9/gpu-m1/gpu-16x16-20261124T214125Z.prove.txt && grep -c 'a4f4afbf00db6815b66f8b93a335250755e323526c3e25ae67908cc949327fee  out/m9/gpu-m1/gpu-16x16-20261124T214125Z.prove.txt' research/runs/M9-exit-test.md
a4f4afbf00db6815b66f8b93a335250755e323526c3e25ae67908cc949327fee  out/m9/gpu-m1/gpu-16x16-20261124T214125Z.prove.txt
1
$ python3 -I model/m5_proof.py --chunks out/m10/gpu/gpu-16x16-20261126T100401Z.prove.txt out/m9/gpu-m1/gpu-16x16-20261124T214125Z.prove.txt
== the shards of each proof's execution, from the lines `tracing chunk at clk range` of its output (ranges measured; counts, means and shares derived). A band is 2 million units of SP1's clock wide; bands with fewer than 1 % of the shards are left out
  gpu-16x16-20261126T100401Z: Gemma 3 270M, 16 + 16 tokens: 1,873 shards over 57,940,666,160 units of the clock, one after the other without a gap; the shortest 738,304, the longest 64,518,720
    6,886,962,470 cycles (the record of milestone M10): 8.413 units of the clock per cycle
      6 to 8   million:    30 shards,   0.4 % of the clock, mean length 7,713,033; 916,789 cycles a shard,  439.2 elements of trace per cycle if cut for its area
     18 to 20  million:   112 shards,   3.6 % of the clock, mean length 18,769,801; 2,231,022 cycles a shard,  180.5 elements of trace per cycle if cut for its area
     22 to 24  million:   325 shards,  13.2 % of the clock, mean length 23,498,395; 2,793,074 cycles a shard,  144.2 elements of trace per cycle if cut for its area
     24 to 26  million:   990 shards,  43.6 % of the clock, mean length 25,522,795; 3,033,699 cycles a shard,  132.7 elements of trace per cycle if cut for its area
     26 to 28  million:    22 shards,   1.0 % of the clock, mean length 27,450,639; 3,262,847 cycles a shard,  123.4 elements of trace per cycle if cut for its area
     44 to 46  million:    19 shards,   1.5 % of the clock, mean length 44,949,266; 5,342,774 cycles a shard,   75.4 elements of trace per cycle if cut for its area
     56 to 58  million:    24 shards,   2.4 % of the clock, mean length 57,116,641; 6,789,017 cycles a shard,   59.3 elements of trace per cycle if cut for its area
     58 to 60  million:    77 shards,   7.9 % of the clock, mean length 59,108,789; 7,025,808 cycles a shard,   57.3 elements of trace per cycle if cut for its area
     60 to 62  million:    22 shards,   2.3 % of the clock, mean length 60,755,210; 7,221,506 cycles a shard,   55.8 elements of trace per cycle if cut for its area
     62 to 64  million:   116 shards,  12.7 % of the clock, mean length 63,593,321; 7,558,850 cycles a shard,   53.3 elements of trace per cycle if cut for its area
     64 to 66  million:    69 shards,   7.7 % of the clock, mean length 64,438,056; 7,659,257 cycles a shard,   52.6 elements of trace per cycle if cut for its area
  gpu-16x16-20261124T214125Z: GPT-2 124M, 16 + 16 tokens: 594 shards over 26,772,578,024 units of the clock, one after the other without a gap; the shortest 2,526,024, the longest 64,533,160
    3,188,878,237 cycles (the record of milestone M7, step 3e): 8.396 units of the clock per cycle
     18 to 20  million:    52 shards,   3.6 % of the clock, mean length 18,771,813; 2,235,908 cycles a shard,  180.1 elements of trace per cycle if cut for its area
     22 to 24  million:   154 shards,  13.5 % of the clock, mean length 23,506,677; 2,799,877 cycles a shard,  143.8 elements of trace per cycle if cut for its area
     44 to 46  million:     6 shards,   1.0 % of the clock, mean length 45,081,084; 5,369,602 cycles a shard,   75.0 elements of trace per cycle if cut for its area
     50 to 52  million:    58 shards,  11.2 % of the clock, mean length 51,777,287; 6,167,186 cycles a shard,   65.3 elements of trace per cycle if cut for its area
     52 to 54  million:    22 shards,   4.4 % of the clock, mean length 53,203,837; 6,337,102 cycles a shard,   63.5 elements of trace per cycle if cut for its area
     54 to 56  million:    27 shards,   5.6 % of the clock, mean length 55,475,112; 6,607,633 cycles a shard,   60.9 elements of trace per cycle if cut for its area
     56 to 58  million:    33 shards,   7.0 % of the clock, mean length 56,624,305; 6,744,513 cycles a shard,   59.7 elements of trace per cycle if cut for its area
     58 to 60  million:    24 shards,   5.3 % of the clock, mean length 58,784,576; 7,001,823 cycles a shard,   57.5 elements of trace per cycle if cut for its area
     60 to 62  million:    24 shards,   5.5 % of the clock, mean length 60,951,505; 7,259,926 cycles a shard,   55.5 elements of trace per cycle if cut for its area
     62 to 64  million:    59 shards,  14.1 % of the clock, mean length 63,835,010; 7,603,380 cycles a shard,   53.0 elements of trace per cycle if cut for its area
     64 to 66  million:   106 shards,  25.5 % of the clock, mean length 64,343,102; 7,663,898 cycles a shard,   52.5 elements of trace per cycle if cut for its area
  gpu-16x16-20261126T100401Z against gpu-16x16-20261124T214125Z: 1,873 shards against 594, 3.153 times, for 2.160 times the cycles and 2.169 times the PGU
  gpu-16x16-20261126T100401Z: the commonest band, 24 to 26 million, holds 132.7 elements per cycle, the band of its longest shards 52.6: 80.2 more per cycle
    one step of the pass over a weight matrix is 19.01 cycles (5,096,535,862 cycles of the regions `weight-pass-*` over 268,042,240 weights, the record of milestone M10): 1,524 more elements a step
    SP1 charges 502 elements for a word of memory first touched in a shard (one row of MemoryLocal at 20, two of Global at 241; asserted from its source, sp1-findings.md, H16): that is 3.04 such words a step
```
### 10. The figures derived

`model/m5_proof.py --m10` reads this file: the `RESULT prove` lines of sections 2 and 5, the tables of samples of
section 6, and for the cycles and the prover gas of the second program its runs of section 2. The proofs made with SP1's
CPU prover are those of part A, of synthetic models and of a trivial program. Run at commit `002e3d9`.

```
$ python3 -I model/m5_proof.py --m10
measured inputs: research/runs/M10-exit-test.md; cycles and PGU of Gemma 3 270M: research/runs/M10-exit-test.md, as the line of each proof says
== every proof of the file (times, bytes and memory measured; GB = 10^9 bytes, derived)
  1. a synthetic model (5,668 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed
     proving 36.074 s; setting up the key 0.633 s; building SP1's client 7.772 s; one verification by SP1's client 0.027 s
     proof 1,272,697 bytes; public values 128 bytes; peak resident memory of the proving process 10,017,521,664 bytes = 10.02 GB
     820,929 cycles and 937,091 PGU (measured, SP1's executor in the same command): 22,757 cycles and 25,977 PGU per second of proving (derived)
  2. a synthetic model (5,944 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed
     proving 36.354 s; setting up the key 0.655 s; building SP1's client 7.919 s; one verification by SP1's client 0.027 s
     proof 1,272,695 bytes; public values 126 bytes; peak resident memory of the proving process 12,836,438,016 bytes = 12.84 GB
     cycles not counted
  3. another program, prover cpu, compressed
     proving 32.199 s; setting up the key 0.666 s; building SP1's client 8.020 s; one verification by SP1's client 0.027 s
     proof 1,272,569 bytes; public values 0 bytes; peak resident memory of the proving process 12,557,762,560 bytes = 12.56 GB
     cycles not counted
  4. a synthetic model (5,668 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, core
     proving 15.782 s; setting up the key 0.679 s; building SP1's client 8.004 s; one verification by SP1's client 0.068 s
     proof 2,926,085 bytes; public values 128 bytes; peak resident memory of the proving process 12,503,597,056 bytes = 12.50 GB
     820,929 cycles and 937,091 PGU (measured, SP1's executor in the same command): 52,017 cycles and 59,377 PGU per second of proving (derived)
  5. a synthetic model (5,668 bytes of weights), 4 + 5 tokens, mode checked, prover cpu, compressed, a run that stopped (no public values)
     proving 33.746 s; setting up the key 0.666 s; building SP1's client 7.984 s; one verification by SP1's client 0.000 s
     proof 1,272,569 bytes; public values 0 bytes; peak resident memory of the proving process 12,870,008,832 bytes = 12.87 GB
     132,234 cycles and 222,353 PGU (measured, SP1's executor in the same command): 3,919 cycles and 6,589 PGU per second of proving (derived)
  6. a synthetic model (5,668 bytes of weights), 4 + 5 tokens, mode checked, prover mock, compressed
     a mock: no proof, nothing is derived from its times
  7. a synthetic model (5,668 bytes of weights), 4 + 5 tokens, mode checked, prover cuda, compressed
     proving 1.917 s; setting up the key 16.747 s; building SP1's client 0.853 s; one verification by SP1's client 0.074 s
     proof 1,272,697 bytes; public values 128 bytes; peak resident memory of the proving process 39,776,256 bytes = 0.04 GB
     peak resident memory of the GPU server, another process: 12,516,839,424 bytes = 12.52 GB
     cycles not counted
  8. Gemma 3 270M, 16 + 16 tokens, mode checked, prover cuda, compressed
     proving 1387.265 s; setting up the key 17.631 s; building SP1's client 0.827 s; one verification by SP1's client 0.061 s
     proof 1,272,789 bytes; public values 220 bytes; peak resident memory of the proving process 926,584,832 bytes = 0.93 GB
     peak resident memory of the GPU server, another process: 30,567,550,976 bytes = 30.57 GB
     6,886,962,470 cycles and 9,429,216,220 PGU (measured, the record of milestone M10): 4,964,417 cycles and 6,796,983 PGU per second of proving (derived)
== what the proofs made with SP1's CPU prover are
  They were made on the development machine's CPU, of a synthetic model with random weights or of a trivial program.
  They say nothing about GPT-2 and do not predict a GPU: no rate is projected from them.
== projections from the proof of 16 + 16 tokens: 1387.265 s of proving (measured), 6,886,962,470 cycles and 9,429,216,220 PGU (measured, the record of milestone M10)
  4,964,417 cycles per second and 6,796,983 PGU per second (derived)
  The rate of one proof, applied to the recorded cycles and PGU of another request. The fixed part of a proof is inside the rate, and proving need not grow in proportion to either.
  512 + 512 tokens, 30,433,454,400 cycles and 38,556,036,711 PGU (measured in the record of milestone M10): 6,130 s by cycles, 5,673 s by PGU, that is 102.2 and 94.5 minutes (projected)
== the largest samples while a proof was made (measured every few seconds; a peak between two samples is not seen; GB derived)
  smallest: GPU memory in use 3,577 MiB; GPU server 11,303,064 KiB = 11.57 GB of resident memory; 4 samples
  16x16: GPU memory in use 27,319 MiB; GPU server 28,111,380 KiB = 28.79 GB of resident memory; 277 samples
== tables of samples: how busy the GPU was, as nvidia-smi gave it at each sample, over the whole command, the set-up of the key included
  gpu-16x16-20261126T100401Z: 277 samples over 1,409 s; GPU utilisation 0 % in 6 of them and 90 % or more in 113 (measured), 75.3 % on average over the samples (derived); largest GPU memory in use 27,319 MiB (measured)
    CPU, samples with the GPU at 0 %: 5 of the 276 that have CPU columns; the machine 3.2 % busy on average, of all its CPUs; SP1's GPU server 461.4 % and the proving command 2.9 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 158 of the 276 that have CPU columns; the machine 6.3 % busy on average, of all its CPUs; SP1's GPU server 1258.0 % and the proving command 0.6 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 113 of the 276 that have CPU columns; the machine 6.4 % busy on average, of all its CPUs; SP1's GPU server 1269.3 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-smallest-20261126T100401Z: 4 samples over 15 s; GPU utilisation 0 % in 3 of them and 90 % or more in 0 (measured), 0.5 % on average over the samples (derived); largest GPU memory in use 3,577 MiB (measured)
    CPU, samples with the GPU at 0 %: 2 of the 3 that have CPU columns; the machine 1.7 % busy on average, of all its CPUs; SP1's GPU server 100.2 % and the proving command 3.4 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 1 of the 3 that have CPU columns; the machine 1.7 % busy on average, of all its CPUs; SP1's GPU server 118.0 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: none
== every proof of Gemma 3 270M with the configuration of its run (its RUN line; proving times, samples and counters measured; averages, shares and ratios derived). One proof of each configuration: a ratio between two of them is of two runs, not of two configurations
  m10-16x16, 16 + 16 tokens: every CPU; the container's quota 30.60 CPUs; SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8; SP1's log raised by RUST_LOG
     proving 1,387.265 s, 1.000 times the first proof of this request on machine m10 (m10-16x16); 277 samples: the GPU 75.3 % on average, at 0 % in 6 of them (2.2 %); CPUs used on average: the container 12.46, the GPU server 12.48; throttled in 234 of 14,086 periods (1.7 %)
  As a table:
  | Run | Tokens | CPUs | Settings | Proving, s | Over the first on its machine | GPU, mean % | Samples at 0 %, % | Container CPUs, mean | GPU server CPUs, mean | Periods throttled |
  |---|---|---|---|---|---|---|---|---|---|---|
  | m10-16x16 | 16 + 16 | all | SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8 | 1,387.265 | 1.000 | 75.3 | 2.2 | 12.46 | 12.48 | 1.7 % |
== each proof beside the proof of the request of the same size of the other model, with the same settings, in research/runs/M9-exit-test.md (proving times, cycles and PGU measured; ratios and rates derived). Two models, two programs, two machines and one proof each: no ratio here is of one thing changed
  16 + 16 tokens, SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8:
     Gemma 3 270M, run m10-16x16: 1,387.265 s of proving; GPT-2 124M, run m1-R5: 426.886 s; the first over the second 3.250
     cycles 6,886,962,470 against 3,188,878,237, 2.160 times; PGU 9,429,216,220 against 4,347,023,801, 2.169 times (the record of milestone M10; the record of milestone M7, step 3e)
     per second of proving: 4,964,417 cycles and 6,796,983 PGU against 7,470,093 and 10,183,102: 0.665 and 0.667 times
     the proving time of GPT-2 124M times the ratio of PGU would be 926 s; the proof took 1.498 times that
== SP1's own lines while each proof was made (the option --log; level info), with the seconds since the line before (times measured, differences derived)
  Between two of these lines SP1 prints nothing at this level.
  smallest: 9 lines over 19.202 s
         0.000  initializing cuda prover
         0.409  Failed to remove orphaned socket: No such file or directory (os error 2)
         0.000  Server listening @ /tmp/sp1-cuda-0.sock
         0.053  Connection accepted
        16.699  Running setup
         0.048  starting proof generation mode=Compressed
         0.000  Proving with mode: Compressed
         0.407  ProveShard{proof_id=proof_01m8bn0a1few18b9tbtz2xsh5a task_id=local_worker_01m8bn0adee0rtykxr3nxxxwnj}: sp1_prover::worker::prover::core: Initializing fixed PK cache
         1.585  Destroying key
  16x16: 9 lines over 1,405.425 s
         0.000  initializing cuda prover
         0.395  Server listening @ /tmp/sp1-cuda-0.sock
         0.067  Connection accepted
        17.582  Running setup
         0.049  starting proof generation mode=Compressed
         1.732  Proving with mode: Compressed
         9.208  ProveShard{proof_id=proof_01m8bn14rrfg88y64t0knkstm3 task_id=local_worker_01m8bn1b6xfd0s99a84ph19ngp}: sp1_prover::worker::prover::core: Initializing fixed PK cache
      1376.387  Destroying key
         0.004  Connection disconnected
== wall time, largest resident set and, where shown, peak memory footprint of every command shown with /usr/bin/time -l (measured; GB = 10^9 bytes, derived)
     67.08 s   9,644,523,520 bytes =  9.64 GB; footprint 9.54 GB  /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execu ... txt --mode checked --hints out/m10/hints-16x16.bin 2>&1
      6.40 s   3,117,744,128 bytes =  3.12 GB; footprint 2.88 GB  /usr/bin/time -l target/release/intgpt2 witness --weights ou ... gemma3-512x512.txt --out out/m10/hints-512x512.bin 2>&1
    312.71 s  13,171,589,120 bytes = 13.17 GB; footprint 19.68 GB  /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 execu ... t --mode checked --hints out/m10/hints-512x512.bin 2>&1
   1055.83 s  10,394,320,896 bytes = 10.39 GB; footprint 9.12 GB  /usr/bin/time -l crates/sp1/target/release/intgpt2-sp1 tampe ...  out/m10/gemma3-16x16.txt 2>&1 | tee out/m10/tamper.txt
     44.98 s  10,017,521,664 bytes = 10.02 GB; footprint 13.30 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... nth-c.proof --prover cpu --kind compressed --count 2>&1
      0.03 s       8,175,616 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier-gemma3/target/release/intgp ... e93c96e08579ee2cb30d1f1ad --semantics intgemma3-v1 2>&1
     45.27 s  12,836,438,016 bytes = 12.84 GB; footprint 12.92 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... f file|RESULT|GUARD)| real |maximum resident|footprint'
     41.21 s  12,557,762,560 bytes = 12.56 GB; footprint 13.19 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... f file|RESULT|GUARD)| real |maximum resident|footprint'
     24.86 s  12,503,597,056 bytes = 12.50 GB; footprint 9.19 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... f file|RESULT|GUARD)| real |maximum resident|footprint'
     42.91 s  12,870,008,832 bytes = 12.87 GB; footprint 13.09 GB  env scripts/m5-guard.sh 1200 17 /usr/bin/time -l crates/sp1/ ... f file|RESULT|GUARD)| real |maximum resident|footprint'
      0.32 s      58,048,512 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.41 s       8,257,536 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier-gemma3/target/release/intgp ... 3df --semantics intgemma3-v1 2>&1 && echo 'exit code 0'
```

### 11. What the second architecture touched, at the commit that holds this file's first version

The table of section 2 again, at commit `c997fa9`: the documents and this record are in it.

```
$ git rev-parse HEAD
c997fa9913e1895aa0b604161d25c74cf56314ea
$ python3 -I model/m10_touched.py
== what milestone M10 touched: git diff --numstat a8e8ad0 c997fa9 (derived)
   144 files; 16,343 lines added, 310 lines removed
   area                               new files  changed  deleted  lines added  lines removed
   specification                              1        0        0          564              0
   converter and Python references           13        7        0        1,693             24
   model: the first one                       1        1        0           53              0
   model: the second one                      6        0        0          916              0
   guest: the first program                   0        0        0            0              0
   guest: the second program                  7        0        0        1,424              0
   claim                                      0        0        0            0              0
   check                                      0        3        0          154              0
   verifier: its code                         0        0        0            0              0
   verifier: its lockfile                     0        1        0            8              0
   verifier: the second build                13        0        0        2,327              0
   tests and their data                      42        7        0        3,909              5   (3 binary)
   prover, host side                          1       12        0          632            140
   scripts                                    5        7        0        1,029             88
   cost model                                 2        2        0          875             27
   documents and records                      2       11        0        2,759             26
== the paths that must not change (plan/BUILD-PLAN.md, "What must not change")
   crates/check/src/                    3 file(s), +154 -0: checked.rs changed +50 -0, lib.rs changed +5 -0, request.rs changed +99 -0
                                        the check: field, challenges, the three checks, Checked; no line that was there before was changed or removed
   crates/verifier/src/                 no file touched                      the verifier's code
   crates/verifier/program.txt          no file touched                      the program of the integer GPT-2 that the verifier accepts
   crates/guest/                        no file touched                      the guest of the integer GPT-2
   crates/claim/                        no file touched                      the claim of SPEC-0001 as bytes
   crates/model/src/                    2 file(s), +53 -0: lib.rs changed +7 -0, shape.rs new +46 -0
                                        the integer GPT-2; no line that was there before was changed or removed
   specs/SPEC-0001-claim.md             no file touched                      the claim
   specs/SPEC-0002-checked-matmul.md    no file touched                      the check's specification
   specs/SPEC-0003-integer-gpt2.md      no file touched                      the integer GPT-2's specification
   tests/expected/gpt2-int              no file touched                      the recorded digests of GPT-2 124M
   tests/requests/gpt2-                 no file touched                      the recorded requests of GPT-2 124M
== SP1: no file of SP1 is in this repository; what names its release
   17 dependencies on SP1's crates in crates/*/Cargo.toml at c997fa9, pinned to: =6.10.0
   lines about them changed in the manifests that were there before M10: 0
```

### 12. Tests

`scripts/test-all.sh --quick`, once, in the clone of section 2 at commit `c997fa9`, after everything above: the lines
that name a step, the totals of the test commands, and the time and memory of the whole. The full suite, which runs
every exit test, was not run.

```
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/17 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py)
ok
=== 2/17 packed kernel equals the plain loop (model/kernels)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/17 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/17 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
=== 5/17 integer GPT-2 and integer Gemma 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 47 tests in 15.861s
OK
=== 6/17 integer GPT-2 and integer Gemma 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, claim, check, host), first with overflow checks, then optimised
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.47s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.11s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.44s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.71s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.49s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.40s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.89s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.47s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/17 crates/model, crates/gemma3 and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src, crates/gemma3/src and crates/check/src
=== 8/17 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.83s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.78s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.50s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.52s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.92s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.59s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/17 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.31s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.25s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Ran 83 tests in 135.768s
OK
Ran 64 tests in 2.342s
OK
Ran 22 tests in 0.430s
OK
=== 10/17 full-size M0 exit test: skipped (--quick)
=== 11/17 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/17 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/17 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/17 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/17 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
=== 16/17 M7 exit test, GPT-2 124M in the guest with the program of M7: skipped (--quick)
=== 17/17 M10 exit test, part A, the integer Gemma 3 270M: skipped (--quick)
wall time of this script: 260 s
ALL TESTS PASSED
      260.29 real       260.73 user        30.66 sys
          2528854016  maximum resident set size
```

### 13. Not done

- The proof of the full request is not on record, and the serving time is not measured (the summary).
- No proof of GPT-2 124M was made on the machine of part B.
- The two verifier agents that the plan asks for did not read this record: the milestone is unfinished.
- The full test suite was not run for the record.

