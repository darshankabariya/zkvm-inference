# M10 exit test: transcript

Date: the proofs and the serving run were made on 26 Nov 2026 (UTC) on one rented GPU machine; recorded on 26 and 27 Nov
2026. **Result: the exit test of M10 in `plan/BUILD-PLAN.md` is met.** A second architecture, Gemma 3 270M, was proved
on the request of 16 + 16 tokens and on the full request of 512 + 512 tokens, once each, by the same SP1 6.10.0, the same
`crates/check` and the same verifier code as GPT-2 124M; both proofs verify on this Mac with the second program's key,
and the ten changed cases are refused for each (section 8). GPT-2's program and key are unchanged. A first version of
this file, at commit `c997fa9`, recorded the milestone as unfinished: the files of the full request had not yet been
copied off the machine ("How part B went" below).

The second model is **Gemma 3 270M** (Google), as the integer model of `specs/SPEC-0004-integer-gemma3.md` (Draft), run
by a second guest program, 218,040 bytes, SHA-256 `186a2761...ff63`, verifying-key hash `0x00274bdb...f181`
(`crates/verifier-gemma3/program.txt`). The first program, of the integer GPT-2, is the file it was: 202,456 bytes,
SHA-256 `c6460347...4a5c`, key `0x007b46b3...73b5` (section 2). **No security claim**: SPEC-0002 and SPEC-0004 are
drafts, and a tamper case or a refusal that passes shows that this change was refused, nothing more. These are
measurements of this project's programs, not a benchmark of SP1, of the card or of a machine.

| The full request, 512 + 512 tokens | Gemma 3 270M | GPT-2 124M | The first over the second | Grade |
|---|---|---|---|---|
| Proving, one NVIDIA L40S, the settings of M9's run R5 | **5,254.337 s** | 2,484.701 s (M9, another machine) | 2.115 | measured, one proof each; ratio derived |
| Cycles; prover gas, in SP1's executor | 30,433,454,400; 38,556,036,711 PGU | 18,836,985,890; 21,618,071,690 PGU | 1.616; 1.784 | measured; derived |
| Serving one reply at full load, vLLM on one L40S (b) | 4.3907 x 10^-2 GPU-seconds | 3.0962 x 10^-2 (`research/runs/serving-time.md`, another machine) | 1.418 | derived from measured runs |
| **Multiple of serving cost**, proving over b | **1.20 x 10^5** | 8.02 x 10^4 | 1.491 | derived |
| The proof | 1,276,757 bytes, `VERIFIED` here, ten changed cases refused | 1,276,755 bytes | | measured |

Each model was served as its float model in bfloat16 and proved as its integer model. The two columns differ in the
model, the program and the machines, with one proof and one serving run each: no ratio in this table is of one thing
changed.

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
| The scripts that prove and verify (`scripts/m5-bundle.sh`, `m5-gpu-setup.sh`, `m5-gpu-run.sh`, `m5-gpu-verify.sh`), which the plan lets change "for arguments that name a model" | changed: they take the model's name, and the bundle and the set-up carry and check both guest files. Their tests in `tests/m5` pass; the exit test of M5 was not run again |
| Not on the plan's list, the host side of the prover (`crates/host`, `crates/sp1`) | 1 new file and 12 changed, 632 lines added and 140 removed: the commands take a weights file of either architecture and choose the program by it |

So the claim under test, "a new model is a new program, not a new prover", holds for SP1, the claim, the verifier's
code and every existing line of the check, **and does not hold in its strict form for the check**: `crates/check`
counted the hints and sized its checks from the first model's configuration, and gained two generic functions that take
those sizes from the model (`hint_len_of`, `checked_with_shape`), with `Shape` in `crates/model`. The owner allowed the
addition during the session (`plan/DECISIONS.md`, D-015). The verifier is the same source, built a second time with the
second program's file.

## Part B, on a rented machine

One rented machine with one NVIDIA L40S (49,140 MiB, ECC disabled; driver 615.71.09, CUDA 13.4), two AMD EPYC 7713, 256
logical CPUs as `lscpu` counts them (255 of them for the container's processes), a container limited to **30.60 CPUs** (`cpu.max` `3060000 100000`) and 367,220,752,384 bytes of memory,
kernel 6.8.0-147 (section 4). The plan asked for at least 32 effective CPU cores: the machine was offered with 32, and
its container's limit is 30.60. It is another machine than any of M5 to M9. SP1 6.10.0, its prebuilt GPU server, and the
settings of M9's run R5 (`SP1_WORKER_VERIFY_INTERMEDIATES=false`, `SP1_WORKER_USE_FIXED_PK=true`,
`SP1_WORKER_NUM_CORE_WORKERS=8`). Both proofs were made at the first try. For the proof of 16 + 16 tokens the line
`SERVER-ENV`, which reads those settings out of the server's own environment, is empty (section 5): the settings were
given to its proving command (its `RUN` line), and the server's lines show them at work, 1,931 core shards proved
"with the fixed key" and 7.43 tasks in flight on average (section 7).

| | 16 + 16 tokens | 512 + 512 tokens | Grade |
|---|---|---|---|
| Proving | **1,387.265 s** | **5,254.337 s**, 87.6 minutes | measured, one proof each; the minutes derived |
| Beside GPT-2 124M at M9 with the same settings (426.886 s; 2,484.701 s) | 3.250 times | 2.115 times | derived |
| Cycles and prover gas beside GPT-2's | 2.160 and 2.169 times | 1.616 and 1.784 times | derived |
| Over GPT-2's proving time times the ratio of prover gas | 1.498 | 1.186 | derived |
| Shards of the execution, beside GPT-2's | 1,873 against 594, 3.153 times | 6,858 against 3,548, 1.933 times | measured from the proofs' outputs; derived |
| The GPU server's permit held; a core shard's permit, median; a normalize proof's | 99.2 %; 0.445 s; 0.221 s | 99.2 %; 0.450 s; 0.226 s | derived from measured lines (section 7). GPT-2 at M9: 0.438 s and 0.202 s; 0.432 s and 0.195 s |
| GPU, mean over the samples; samples at 0 % | 75.3 %; 6 of 277 | 74.0 %; 31 of 1,053 | measured; derived |
| CPUs the container used, mean; periods throttled | 12.46; 1.7 % | 12.13; 1.2 % | measured; derived |
| Largest GPU memory in use; peak resident memory of the GPU server | 27,319 MiB; 30.57 GB | 27,319 MiB; 46.90 GB | measured; GB derived |
| The proof | 1,272,789 bytes | 1,276,757 bytes | measured |
| On this Mac | `VERIFIED`, ten changed cases refused; the first verifier refuses it for its program | the same | measured (section 8) |
| What the proof of 16 + 16 tokens projected for the full request | | 6,130 s by cycles, 5,673 s by prover gas: it took 0.857 and 0.926 times these | projected; derived |
| Multiple of serving cost | 1.68 x 10^6 | **1.20 x 10^5** | derived |

**Serving** (section 9; `python3 -I model/serving.py --m10`, section 10): vLLM 0.11.0 with torch 2.8.0 and transformers
4.57.6, on the same machine, the model's files copied to it from this Mac and held to their SHA-256, no token on the
machine. Requests of N + N tokens, greedy, at full load, three timed runs at each of two levels of `max_num_seqs`.

| Request | b, GPU-seconds per reply at the faster level | Reply tokens per second there | One request alone | Grade |
|---|---|---|---|---|
| 16 + 16 | 8.2777 x 10^-4 (at 256) | 19,329 | 0.036 s | derived from measured runs |
| 512 + 512 | 4.3907 x 10^-2 (at 256) | 11,661 | 1.24 s | as above |

What the two proofs show beside GPT-2's, with the warning that the model, the program and the machine all differ:

- **Prover gas did not predict the proving time across the two programs.** The proofs took 1.498 and 1.186 times what
  GPT-2's proving time and the ratio of gas give, while the time per shard on the card was close on the two machines
  (the medians in the table: 0.445 s and 0.450 s against 0.438 s and 0.432 s for a core shard's permit, 0.221 s and
  0.226 s against 0.202 s and 0.195 s for a normalize proof's). What grew was the number of shards.
- **Why, as far as it was read** (`research/evidence/sp1-findings.md`, section H16; section 7 here): SP1 ends a shard
  when its trace area reaches a threshold, and charges 502 elements of trace (asserted from SP1's source, H16) for
  every word of memory that a shard touches for the first time. The check's one pass over a weight matrix goes column by column; for the head matrix of
  this model, 262,144 rows, each step of that pass touches three words that are new to the shard. The commonest shards hold
  3.03 million cycles in the proof of 16 + 16 tokens and 2.93 million in that of the full request, where the longest
  hold 7.66 and 7.40 million, and the difference in trace per cycle is 3.04 and 3.15 such words a step (derived). The pass is paid once per request, so it weighs most on the
  short request. SP1's prover gas counts these rows on another cadence. That the prebuilt server runs the code that
  was read is not established; the lengths fit. The pass is existing code of `crates/check`, which M10 does not
  change: it is a lead for a later milestone.
- **The serving side is slower too**: 1.418 times GPT-2's GPU-seconds per reply, on another machine, with the same
  version of vLLM; the model has 268,098,176 parameters and a vocabulary of 262,144
  (`research/evidence/gemma3-findings.md`, section G2).

**How part B went** (times in UTC, 26 Nov 2026, from the logs of section 5 and from the session). It took three
tries to get the files off the machine, and cost more machine time than the work needed:

| When | What |
|---|---|
| 10:04:01 | the driver starts the run of 16 + 16 tokens; its proof ends at 10:27:55, verified on the machine |
| 10:28:11 | the hints of the full request made on the machine and held to the bundle's line; the run of 512 + 512 tokens starts |
| 10:28 to 10:31 | the files of the first proof copied to this Mac and checked |
| after 11:30 | this Mac went to sleep and woke at 19:47; nothing the session had running on it ran in between |
| 11:57:45 | the proof of the full request ends on the machine, verified there (its log) |
| about 14:58 | the machine, idle since then, was stopped by the timer that the session had set on it, with its disk kept |
| 19:49 | the machine could not be started again, no card being free on its host; two other machines were rented one after the other, each reached over a route that lost 10 to 25 % of the packets, and each was given back with nothing run on it |
| 21:31 | the first machine started again; the files of the full request were copied to this Mac, checked, and the proof verified here at 21:34 |
| 21:45 to 22:23 | the serving run, on that machine |
| after 22:23 | this Mac lost its network connection; a script of the session then reported the machine given back when it was not, and the machine stood idle until its timer stopped it again |
| 27 Nov, 04:05 | the machine started once more for two minutes: the serving run's files copied and checked; the machine given back. No instance is left |

Not made: a proof of GPT-2 124M on this machine, which would have told the machine's part in the ratios from the
model's.

## What the exit test asks, and where it is shown

| Asked for (`plan/BUILD-PLAN.md`, "Milestone M10") | Evidence |
|---|---|
| Two architectures, each proved on its full request by the same SP1, the same `crates/check` and the same verifier code, each verified on the laptop | GPT-2 124M: `research/runs/M9-exit-test.md`. Gemma 3 270M: sections 5 and 8. The same SP1 and verifier code, and the check with two functions added: "What the second architecture touched" above |
| For the new one: fidelity; cycles and gas | section 2 |
| The proving times, the serving time and the multiple, beside GPT-2's | the tables above; sections 5, 9 and 10 |
| The tamper cases | section 2 |
| The table of what it touched | sections 2 and 11 |
| GPT-2's program and key unchanged; `scripts/test-all.sh --quick` passes in a fresh clone | sections 2 and 12 (the clone of section 2, after its builds), and section 13 (a verifier's clone) |
| Every proof verified on the laptop with the new program's key, the 10 changed cases refused | section 8 |
| Beside: two verifiers, and the rounds of fixes their reports asked for | section 13 |

**Stop rules.** Fidelity below 80 %: did not fire (95.85 % at the first attempt). The full request at more than four
times GPT-2's cycles: did not fire (1.616). A proof that fails twice on a machine: no proof failed. No change to SP1
and no build of it from source.

**Where the session left the plan**, each with the owner's word in `plan/DECISIONS.md`, D-015: the model's files
from a copy without an access form, held to the published hashes; two functions added to `crates/check`; the second
model in a crate of its own and symbolic links for the second guest and the second build of the verifier; and
machines beyond the two rentals the plan allowed, none of which made a proof.

## Open, for the owner

1. **The pass over the head matrix** (above, and H16): worth a milestone? It would change a function of `crates/check`,
   and with it both programs and their keys. Its gain was not measured.
2. **A proof of GPT-2 124M on the machine of part B** was not made, so how much of 2.115 is the machine is not known;
   the time per shard suggests little.
3. Two rules for runs that take hours, from how part B went: the laptop must stay awake and connected, or the machine
   must do every step by itself and keep its results reachable; and a machine that has finished must not be left to
   stop itself with the only copy of the results.

## How to read it

- **Part A was recorded at commit `f6b2edd` (`f6b2edd326cad4b8cee7f8c53c54df43ed9c71e4`) of branch
  `m10-second-architecture-2026-11-26`**, in fresh clones: section 1 in one with nothing downloaded, section 2 in
  another, as it says. After that commit only `model/m5_proof.py` changed among the scripts: one more line in `--chunks`,
  no record of GPT-2 named for a file without a proof of GPT-2 (commit `002e3d9`), and a proof's output without the
  server's last line (commit `c516f4e`); sections 3 to 10 were run at `c516f4e`. No program of the models changed
  after `f6b2edd`. After the verifiers (section 13), one test was added to `convert/tests_download/test_gemma3.py`
  and words were changed in SPEC-0004 and in documents.
- **The files of the machine** are in the ignored `out/m10/gpu` and `out/m10/serve-gpu`; sections 3 and 9 list them with
  their SHA-256. The proofs and the outputs of the proving commands are not tracked. Nothing of the rental is recorded:
  no provider, no host, no address, no price.
- Lines beginning with `$` are commands, run from the root of the clone; what follows is their output, with this
  Mac's paths replaced (`<repo>`, `~`, `<the working copy of this repository>`).
- Grades as in `README.md`. A figure "derived" is printed by a script in a section below.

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

### 3. Part B: the files of the rented machine

The same clone as section 2, later, at commit `c516f4e`. Into the ignored `out/m10/gpu` went what was copied off
the rented machine: the output of `scripts/m5-gpu-setup.sh`, the log of `scripts/m10-gpu-runs.sh`, the output of the
witness command that made the hints of the full request there, the log of each run of `scripts/m5-gpu-run.sh`, and for
each proof the proof file, its table of samples, the text output of the proving command (compressed with `xz` on the
machine, at the lowest priority, for the copy) and of the verifying command. The files came in two parts (summary,
"How part B went"): those of the smallest proof and of the proof of 16 + 16 tokens while the full request was being
proved, with `sums.txt`; those of the full request the same night, after the machine had been stopped and started
again, with `sums-full.txt`. Each list was made on the machine before its copy. Two files are in neither:
`m5-gpu-setup.txt`, and `card-and-limits.txt`, one reading of `nvidia-smi` and of the container's limits by a command of
the session at 10:20:01Z, while the proof of 16 + 16 tokens was made. Only the SHA-256 printed here covers those two.

```
$ git rev-parse HEAD
c516f4e65c7496f71676de44b9cf23b64b564795
$ git status --short | wc -l
       0
$ ls out/m10/gpu
card-and-limits.txt
gpu-16x16-20261126T100401Z.proof
gpu-16x16-20261126T100401Z.prove.txt
gpu-16x16-20261126T100401Z.prove.txt.xz
gpu-16x16-20261126T100401Z.samples.csv
gpu-16x16-20261126T100401Z.verify.txt
gpu-512x512-20261126T102811Z.proof
gpu-512x512-20261126T102811Z.prove.txt
gpu-512x512-20261126T102811Z.prove.txt.xz
gpu-512x512-20261126T102811Z.samples.csv
gpu-512x512-20261126T102811Z.verify.txt
gpu-run-m10-16x16.log
gpu-run-m10-full.log
gpu-smallest-20261126T100401Z.proof
gpu-smallest-20261126T100401Z.prove.txt
gpu-smallest-20261126T100401Z.prove.txt.xz
gpu-smallest-20261126T100401Z.samples.csv
gpu-smallest-20261126T100401Z.verify.txt
m10-runs.log
m10-witness-512x512.txt
m5-gpu-setup.txt
sums-full.txt
sums.txt
$ (cd out/m10/gpu && shasum -a 256 -c sums.txt && shasum -a 256 -c sums-full.txt)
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
gpu-512x512-20261126T102811Z.proof: OK
gpu-512x512-20261126T102811Z.prove.txt: OK
gpu-512x512-20261126T102811Z.prove.txt.xz: OK
gpu-512x512-20261126T102811Z.samples.csv: OK
gpu-512x512-20261126T102811Z.verify.txt: OK
gpu-run-m10-full.log: OK
m10-witness-512x512.txt: OK
m10-runs.log: OK
$ (cd out/m10/gpu && for f in *.prove.txt.xz; do xz -dkc $f | cmp - ${f%.xz} && echo "$f unpacks to ${f%.xz}"; done)
gpu-16x16-20261126T100401Z.prove.txt.xz unpacks to gpu-16x16-20261126T100401Z.prove.txt
gpu-512x512-20261126T102811Z.prove.txt.xz unpacks to gpu-512x512-20261126T102811Z.prove.txt
gpu-smallest-20261126T100401Z.prove.txt.xz unpacks to gpu-smallest-20261126T100401Z.prove.txt
$ (cd out/m10/gpu && shasum -a 256 card-and-limits.txt m5-gpu-setup.txt sums.txt sums-full.txt && wc -c *.proof *.prove.txt *.prove.txt.xz)
3a4c2d0e20d81fc0d299a85ad66fc3c5cca144df96570cf22e0e249f70d361ef  card-and-limits.txt
03674e32b34652d55e7c5ee170052d32ef33f562ffe63374360bd4f189822c16  m5-gpu-setup.txt
21d252dbc1c453461348b1b569b1ed4d0e74a91d2d9024191619bb58e842ba1e  sums.txt
5d54191d80000a4c3076249c6d6a4e0b2d883ca2db9d2e73c84262523e18247b  sums-full.txt
 1272789 gpu-16x16-20261126T100401Z.proof
 1276757 gpu-512x512-20261126T102811Z.proof
 1272697 gpu-smallest-20261126T100401Z.proof
 57871264 gpu-16x16-20261126T100401Z.prove.txt
 211919329 gpu-512x512-20261126T102811Z.prove.txt
   65017 gpu-smallest-20261126T100401Z.prove.txt
 1301008 gpu-16x16-20261126T100401Z.prove.txt.xz
 4974408 gpu-512x512-20261126T102811Z.prove.txt.xz
    5148 gpu-smallest-20261126T100401Z.prove.txt.xz
 279958417 total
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

### 5. The runs

The log of the driver `scripts/m10-gpu-runs.sh`; the output of the witness command for the full request, whose line
about the hints the driver held to the bundle's; the log of `scripts/m5-gpu-run.sh --model gemma3` for each of the two
runs, `m10-16x16` (the smallest proof first, then the request) and `m10-full`; and the output of the verifier on the
machine for the three proofs.

```
$ cat out/m10/gpu/m10-runs.log
M10 runs, 2026-11-26T10:04:01Z; time left 4 hours
machine: 255 CPUs online; the quota of the container: 3060000 100000
CPU(s):                                  256
Model name:                              AMD EPYC 7713 64-Core Processor
Thread(s) per core:                      2
Core(s) per socket:                      64
Socket(s):                               2
CPU(s) scaling MHz:                      47%
NUMA node(s):                            2
MemTotal:       1056579572 kB
MemAvailable:   980854064 kB
memory.max of the container: 367220752384
/dev/shm: 65011712 KiB
configuration: --env SP1_WORKER_VERIFY_INTERMEDIATES=false --env SP1_WORKER_USE_FIXED_PK=true --env SP1_WORKER_NUM_CORE_WORKERS=8
SP1's log: RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug
== 2026-11-26T10:04:01Z run m10-16x16: 16x16 
AFFINITY proof=16x16 gpu_server_children: sp1-native-runn=0-254
AFFINITY proof=16x16 prove=0-254 gpu_server=0-254
AFFINITY proof=smallest prove=0-254 gpu_server=0-254
CONTAINER proof=16x16 samples=276 mean_cpus=12.46 periods=14086 throttled_periods=234 throttled_s=50.079
CONTAINER proof=smallest samples=3 mean_cpus=1.10 periods=154 throttled_periods=0 throttled_s=0.000
CPU proof=16x16 samples=276 mean_cpu_busy_percent=6.3 mean_gpu_server_cpu_percent=1243.6 mean_prove_cpu_percent=0.4
CPU proof=smallest samples=3 mean_cpu_busy_percent=1.7 mean_gpu_server_cpu_percent=72.7 mean_prove_cpu_percent=2.2
GPU RUN DONE: 2 proof(s) made and verified, 1434 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=16 reply=16 weights_bytes=273120524 hints_bytes=35213824 cycles=not-counted gas=not-counted client_s=0.827 setup_s=17.631 prove_s=1387.265 sp1_verify_s=0.061 peak_rss_bytes=926584832 gpu_server_peak_rss_bytes=30567550976 proof_bytes=1272789 public_values_bytes=220 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
RESULT prove prover=cuda kind=compressed mode=checked prompt=4 reply=5 weights_bytes=5668 hints_bytes=10880 cycles=not-counted gas=not-counted client_s=0.853 setup_s=16.747 prove_s=1.917 sp1_verify_s=0.074 peak_rss_bytes=39776256 gpu_server_peak_rss_bytes=12516839424 proof_bytes=1272697 public_values_bytes=128 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
RUN proof=16x16 label=m10-16x16 cpus=all cpu_list=all cpus_allowed=255 cpu_quota=30.60 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
RUN proof=smallest label=m10-16x16 cpus=all cpu_list=all cpus_allowed=255 cpu_quota=30.60 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=16x16 prover=cuda samples=277 gpu_mem_mib=27319 gpu_util_percent=100 gpu_server_rss_kib=28111380 prove_rss_kib=607136
SAMPLES proof=smallest prover=cuda samples=4 gpu_mem_mib=3577 gpu_util_percent=2 gpu_server_rss_kib=11303064 prove_rss_kib=39616
SERVER-ENV proof=16x16 
SERVER-ENV proof=smallest RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
run m10-16x16: done (2026-11-26T10:27:55Z)
16 + 16 tokens: 1387.265 s of proving (run m10-16x16)
== 2026-11-26T10:27:55Z the hints of 512 + 512 tokens
    Finished `release` profile [optimized] target(s) in 5.81s
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 512 reply 512 logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97 values 134217728
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 30 threads, 8.02 s (weights file read before the clock started; writing out/m5/requests/512x512.hints.bin included)
IDENTICAL: the hints of 512 + 512 tokens made here are those of the bundle's line
the full request: 5673 s projected (1387.265 s times 4.089); 7675 s needed, 12950 s left
== 2026-11-26T10:28:11Z run m10-full: 512x512 --skip-smallest
AFFINITY proof=512x512 gpu_server_children: sp1-native-runn=0-254
AFFINITY proof=512x512 prove=0-254 gpu_server=0-254
CONTAINER proof=512x512 samples=1052 mean_cpus=12.13 periods=53677 throttled_periods=623 throttled_s=103.166
CPU proof=512x512 samples=1052 mean_cpu_busy_percent=5.9 mean_gpu_server_cpu_percent=1207.4 mean_prove_cpu_percent=1.9
GPU RUN DONE: 1 proof(s) made and verified, 5374 s
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=not-counted gas=not-counted client_s=0.834 setup_s=17.637 prove_s=5254.337 sp1_verify_s=0.058 peak_rss_bytes=3435700224 gpu_server_peak_rss_bytes=46898794496 proof_bytes=1276757 public_values_bytes=4188 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
RUN proof=512x512 label=m10-full cpus=all cpu_list=all cpus_allowed=255 cpu_quota=30.60 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=512x512 prover=cuda samples=1053 gpu_mem_mib=27319 gpu_util_percent=100 gpu_server_rss_kib=44196124 prove_rss_kib=3340700
SERVER-ENV proof=512x512 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
run m10-full: done (2026-11-26T11:57:45Z)
512 + 512 tokens: 5254.337 s of proving (run m10-full)
M10 RUNS DONE: 16 + 16 tokens in 1387.265 s and 512 + 512 tokens in 5254.337 s of proving (2026-11-26T11:57:45Z, 6824 s)
$ cat out/m10/gpu/m10-witness-512x512.txt
commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df
semantics intgemma3-v1
config n_layer=18 n_head=4 n_kv_head=1 d_head=256 n_embd=640 n_ctx=1024 vocab=262144 d_mlp=2048 window=512
request prompt 512 reply 512 logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97 values 134217728
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
reply is the greedy reply: yes
intgpt2 witness: 1024 positions, 30 threads, 8.02 s (weights file read before the clock started; writing out/m5/requests/512x512.hints.bin included)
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
$ cat out/m10/gpu/gpu-run-m10-full.log
request 512x512, prover cuda, time cap 4 hours, a sample every 5 s
configuration m10-full: CPUs all (all), 255 CPUs this script may run on, the container's quota 30.60 CPUs
NVIDIA L40S, 49140 MiB, 615.71.09
Linux 6.8.0-147-generic x86_64
model gemma3
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
RUN proof=512x512 label=m10-full cpus=all cpu_list=all cpus_allowed=255 cpu_quota=30.60 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
start 2026-11-26T10:28:11Z: proof 512x512, prover cuda, compressed
AFFINITY proof=512x512 prove=0-254 gpu_server=0-254
SERVER-ENV proof=512x512 RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug SP1_WORKER_NUM_CORE_WORKERS=8 SP1_WORKER_USE_FIXED_PK=true SP1_WORKER_VERIFY_INTERMEDIATES=false
AFFINITY proof=512x512 gpu_server_children: sp1-native-runn=0-254
end   2026-11-26T11:57:43Z: proof 512x512, exit code 0, 5372 s by the clock of this script
PROGRAM bytes=218040 sha256=186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63
the guest program is the recorded one (crates/verifier-gemma3/program.txt)
hints values 318279680 bytes 1273118720 sha256 649d654a580510c8c03424f96a8d5e82cbc0372c49e6c70eaf4b3dd80039697b
native check of the hints, as the guest makes it:
hints digest 02c6d6610bfa6c6a3a70917d92010c0140c21831ccac0b486f2d0570ad351628
seed 97ae5d677df1f1bb4c0cd14877478ec06fcdd0d7328a9d3b42a7f7125379183f
checked logits 775a6e1af9455a2e25c99ca6812ce77ed86c805431071a9353ebb55b541f3e97
CHECKED hints=318279680 challenges=478720 weight_pass=268042240 linear_rows=342163456 attention=151068672
proving: prover cuda, kind compressed, prompt 512 reply 512
[2m2026-11-26T10:29:47.109604Z[0m [32m INFO[0m initializing cuda prover
Running sp1-gpu-server 6.10.0 with device 0
[2m2026-11-26T10:29:47.522935Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Server listening @ /tmp/sp1-cuda-0.sock
[2m2026-11-26T10:29:47.585574Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Connection accepted
[2m2026-11-26T10:30:05.110287Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Running setup
[2m2026-11-26T10:30:05.222561Z[0m [32m INFO[0m starting proof generation [3mmode[0m[2m=[0mCompressed
[2m2026-11-26T10:30:13.084427Z[0m [32m INFO[0m [2msp1_gpu_server::server[0m[2m:[0m Proving with mode: Compressed
[2m2026-11-26T10:30:38.140394Z[0m [32m INFO[0m [1mProveShard[0m[1m{[0m[3mproof_id[0m[2m=[0mproof_01m8bpfqtwf11bbjcz4ag0cn3c [3mtask_id[0m[2m=[0mlocal_worker_01m8bpgdf6fjrsv930tqxe1jn4[1m}[0m[2m:[0m [2msp1_prover::worker::prover::core[0m[2m:[0m Initializing fixed PK cache
proof file: 1276757 bytes, sha256 47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8, a compressed proof for SP1 circuit version v6.1.0
check: the public values are the claim and the digest of the native logits
SP1's client: the proof verifies, with exit code 0
public values: 4188 bytes: 01000000917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df0c000000696e7467656d6d61332d7631000200000200000032030000d49f00004a090000fa0100009c26000091020000a2950000dc9c0300140200006af70000b83a000091020000fa010000f32400005f020000f00100002b0e000082210000110200006b2b0000eb060000151d0000100200005c040000f6050000d99c0300410a00001d040000e7590000823400001805000045040000c7020000690500002704000091020000fa010000acd10000dc9c03004803000020040000fa010000ba470000241a00008e03000039150000180500009c1a0000350800005a44000014020000e50700006a050000fa0100002b4a0000dc9c03007cf6000084040000c19e0000140200000e070000e9d800006b0400009807000089230000d99c03004d6a0000f0010000b7430300110200005e11000010020000f00100009709000095080000dc9c030072040000fa010000be3e0000dc9c030014020000680f000043040000967400003d0200000b0e0000d6100000d99c0300ca1000004d0a000010020000f001000040f100001102000015070000dc9c030072040000f0010000d5e10000110200004f250000dc9c030014020000320300001c14000098390000596200004402000087260000b123000013020000230c0000fa010000cf080000312e0000130200009b2400003d020000fa0100005c07000011020000fa0100001b040000d99c030022880000f703000080e00000fa010000400f0000ee060000f90800009804000058020000840400001102000025040000dd3100001d040000e3af0000d99c0300cf2b010044020000fa010000c8340000760a000011020000fa0100009a2200001b030000d4050000df02000013020000e89c030003790000930e0000ea330000ac020000a117000025040000751e0000bb020000760300006b3c030013020000d8080000d99c0300d20b0000fa010000751e0000525b000044020000f0010000980700006b3c030091020000fa01000027040000dc2b0000dc9c03000a060000ba09000011020000fa01000094b10100060e0000fa010000dc2b0000310300001613000097030000de0a0000dc9c030042030000fa010000037900000c8100000e0d000048030000fa0100003597000081070000f71d0000e79c0300ca3c000063020000fe15000013020000df190000fa010000ed480000261d00007d1200001f490100d99c03006f020000e99c0300d706000042030000320800009804000092030000a62f0000dc9c0300071800001805000042060000c7020000c1130000490b0000d99c03006f020000e99c03001d040000fa010000d83300001002000011040000f605000020040000fa01000022140000dd720000dc9c0300140200001c0500005802000034020000e4020000a2040000fe150000e79c03000f0800002e110000e19c0300861d0000c10500006b0000008c000000ca2f0000ed330000fa010000810a000011020000f00100009e0600001102000051130000dc9c03008d0200006f16000000030000fa0100009e060000330200003a1e00002a7400006b0000008c00000048020000c7020000a30b0000f39c03006b000000900000000c080000c79c0300e39c03006b0000008c000000451a000042020000c79c0300e39c03006b0000008c000000ac0600000e06000010020000a30b0000f39c03006b00000090000000451a0000fb0c00000e0600006b0000008c0000000c08000045d3000013020000de0c00003d020000fa0100002f6c00000a1f0000f39c0300f001000090200000dc9c03005609000039500000623f0000dc9c0300f001000098070000da100000d0920000dc9c030084040000a3db0000dc9c03003532000010020000f00100009b18000059350000dc9c0300f00100008e3700005f020000e3620000825d0000dc9c0300f0010000930400000e2c000039160000dc9c0300321b0000cd870000dc9c03000f1b0000b4ea0000dc9c0300f00100005b10000011020000fa010000245d0000dc9c030014020000bb790000962f00008d020000cbf70100dc9c030034020000ee0300005016000013020000770a0000230d0000fa010000d3240000ab050000af32000025040000b31f00002d0f000044020000e7520100d99c03001c2200003305000010020000ff030000c31c0000d503000079070000fa01000015080000140200004a0f0000bd0d000090060000a50d000010020000fa010000b1230000d99c030065060000fa0100007d170000a20b0000164f00008c070000190c0000a4e201006a0500008e0300003c070000dc0a000010020000f001000079060000c80a00006c6b0100d99c03009d020000ef1a0000e906000010020000901a0000ca660000bb020000fa0100004a0a00001402000015070000bb020000fa0100004f240000d99c030070280000fa010000da0a000011020000b8680000dc9c030085030000ba090000d704000084040000160e0000613300006b04000040260000dc9c0300140200006a020000f0010000ac020000e49c03002a17000085030000d4150000ee0900000e0700007d1d0000ee050000fa010000acd100001c140000de2d0000bb0200004f250000d99c0300899800001fec0000b7700000a3db0000df6e0000fa010000421500000a0600006718000014020000b30500003957000068030000fa0100007d0800002b91000058020000fa010000c0140000b80e00004a09000071130000d99c030020320100511d0000fa0100004f25000093200000dc9c03001402000085030000040e000027040000c03d00005f02000077600000dc9c03000066000014020000e99c03008c290000a0020000b31701008404000000020000ee050000e2110000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000d99c030034020000df020000f2030000a3060000710200003d020000f0010000a0050000de030000dc9c03001402000034020000df020000f2030000a30600003f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
committed: mode 1 commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
committed: digest of the logits 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a
memory: peak resident memory of this process 3435700224 bytes; no other process is in this figure
memory: child process sp1-gpu-server: peak resident memory 46898794496 bytes, not included above
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=not-counted gas=not-counted client_s=0.834 setup_s=17.637 prove_s=5254.337 sp1_verify_s=0.058 peak_rss_bytes=3435700224 gpu_server_peak_rss_bytes=46898794496 proof_bytes=1276757 public_values_bytes=4188 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
(483618 lines at level debug left out here; they are in out/m5/gpu-512x512-20261126T102811Z.prove.txt)
verifying the proof 512x512
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
proof file: 1276757 bytes, sha256 47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4188 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4156 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
VERIFIED

RUN proof=512x512 label=m10-full cpus=all cpu_list=all cpus_allowed=255 cpu_quota=30.60 env=RUST_LOG=info,sp1_hypercube::prover::permits=debug,sp1_gpu_jagged_tracegen=debug,sp1_gpu_shard_prover=debug,sp1_prover::worker=debug env=SP1_WORKER_VERIFY_INTERMEDIATES=false env=SP1_WORKER_USE_FIXED_PK=true env=SP1_WORKER_NUM_CORE_WORKERS=8
SAMPLES proof=512x512 prover=cuda samples=1053 gpu_mem_mib=27319 gpu_util_percent=100 gpu_server_rss_kib=44196124 prove_rss_kib=3340700
CPU proof=512x512 samples=1052 mean_cpu_busy_percent=5.9 mean_gpu_server_cpu_percent=1207.4 mean_prove_cpu_percent=1.9
CONTAINER proof=512x512 samples=1052 mean_cpus=12.13 periods=53677 throttled_periods=623 throttled_s=103.166
RESULT prove prover=cuda kind=compressed mode=checked prompt=512 reply=512 weights_bytes=273120524 hints_bytes=1273118720 cycles=not-counted gas=not-counted client_s=0.834 setup_s=17.637 prove_s=5254.337 sp1_verify_s=0.058 peak_rss_bytes=3435700224 gpu_server_peak_rss_bytes=46898794496 proof_bytes=1276757 public_values_bytes=4188 vkey=0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
GPU RUN DONE: 1 proof(s) made and verified, 5374 s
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
$ cat out/m10/gpu/gpu-512x512-20261126T102811Z.verify.txt
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
proof file: 1276757 bytes, sha256 47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4188 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4156 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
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

Every table of samples, whole.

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
$ cat out/m10/gpu/gpu-512x512-20261126T102811Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,71304,,,,1795688891.266301,,,,
5,0,0,0,2765652,1.6,,100.2,1795688896.348892,1.03,51,0,0.000
10,0,0,0,2765652,1.7,,100.0,1795688901.435483,1.02,51,0,0.000
15,0,0,0,2765652,2.0,,100.4,1795688906.527636,1.02,51,0,0.000
20,0,0,0,2765652,1.5,,100.0,1795688911.623145,1.02,51,0,0.000
25,0,0,0,2765652,1.8,,100.2,1795688916.718475,1.04,51,0,0.000
30,0,0,0,2765652,1.5,,100.0,1795688921.811946,1.02,51,0,0.000
35,0,0,0,2765652,1.8,,100.4,1795688926.906354,1.02,51,0,0.000
40,0,0,0,2765652,1.7,,100.0,1795688931.997029,1.02,51,0,0.000
46,0,0,0,2765652,2.2,,100.2,1795688937.084073,1.02,51,0,0.000
51,0,0,0,2765652,1.7,,100.2,1795688942.168070,1.02,51,0,0.000
56,0,0,0,2765652,1.6,,100.2,1795688947.252872,1.02,50,0,0.000
61,0,0,0,2765652,1.7,,100.4,1795688952.376410,1.02,52,0,0.000
66,0,0,0,2805096,1.9,,100.2,1795688957.473490,1.58,51,0,0.000
71,0,0,0,3318572,1.9,,100.0,1795688962.574290,1.28,51,0,0.000
76,0,0,0,3318572,1.6,,100.0,1795688967.672181,1.03,51,0,0.000
81,0,0,0,3318572,1.6,,100.2,1795688972.774503,1.03,51,0,0.000
86,0,0,0,3318572,1.5,,100.2,1795688977.866301,1.02,50,0,0.000
91,0,0,0,3318572,1.8,,100.0,1795688982.951460,1.03,51,0,0.000
97,477,2,602172,1830316,1.3,,80.7,1795688988.041800,1.06,51,0,0.000
102,489,0,6603648,1830316,1.7,100.4,0.0,1795688993.174106,1.04,52,0,0.000
107,495,0,10514220,1830440,2.5,100.2,0.0,1795688998.274144,1.03,51,0,0.000
112,4921,0,11760704,1830440,2.3,118.4,0.0,1795689003.383791,1.22,51,0,0.000
117,10235,0,12640900,3340700,1.7,60.4,59.8,1795689008.491823,1.22,51,0,0.000
122,10235,0,15029744,320692,1.6,100.2,8.2,1795689013.604393,1.12,51,0,0.000
127,10235,0,16628008,320692,1.7,108.0,0.2,1795689018.713611,1.12,51,0,0.000
132,10235,0,18228924,320692,1.6,100.2,0.0,1795689023.824923,1.04,51,0,0.000
137,10235,0,19232512,320692,1.9,93.5,0.0,1795689028.926804,1.19,51,0,0.000
143,10235,0,19232528,320692,1.7,51.8,0.0,1795689034.052802,1.57,51,0,0.000
148,25491,99,29005968,320692,7.6,1475.6,0.0,1795689039.160080,15.15,51,10,3.981
153,25493,46,27691908,320692,5.1,1028.7,0.0,1795689044.301889,10.00,52,0,0.000
158,25493,97,26460936,320692,6.6,1384.5,0.0,1795689049.404104,14.05,51,3,0.379
163,25493,58,26739972,320692,7.3,1440.1,0.0,1795689054.501505,14.33,51,0,0.000
168,25493,99,26105444,320692,7.0,1384.8,0.0,1795689059.604081,13.71,51,0,0.000
173,25493,97,26657508,320692,6.4,1354.7,0.0,1795689064.699801,13.76,51,0,0.000
178,25493,84,26452152,320692,6.6,1353.4,0.0,1795689069.796736,13.43,51,1,0.194
183,25493,94,26997592,320692,9.0,1541.3,0.0,1795689074.910766,15.51,51,1,0.129
189,25493,82,26833704,320692,6.3,1283.3,0.0,1795689080.009458,12.98,51,0,0.000
194,25493,83,27112356,320692,6.6,1436.5,0.0,1795689085.119202,14.31,51,2,0.089
199,25493,83,27259732,320692,6.5,1413.0,0.0,1795689090.223783,13.91,51,1,0.112
204,25493,78,27698688,320692,5.6,1219.1,0.0,1795689095.325421,12.45,51,0,0.000
209,25493,85,25361996,320692,5.7,1220.6,0.0,1795689100.431543,12.33,51,1,0.161
214,25493,7,27336024,320692,6.6,1448.1,0.0,1795689105.543387,14.23,51,2,0.515
219,25493,68,27871484,320692,6.8,1486.1,0.0,1795689110.639946,15.04,51,2,0.522
224,25495,83,27374492,320692,6.0,1286.6,0.0,1795689115.746686,12.64,51,0,0.000
229,25495,80,26823752,320692,6.2,1390.4,0.0,1795689120.848289,13.95,51,0,0.000
234,25495,51,26382244,320692,5.8,1269.7,0.0,1795689125.947635,12.85,51,0,0.000
240,25495,91,26978488,320692,6.1,1313.0,0.0,1795689131.049715,13.31,51,0,0.000
245,25495,75,26959972,320692,6.6,1409.8,0.0,1795689136.150066,13.93,51,1,0.004
250,25495,91,26392552,320692,5.8,1304.9,0.0,1795689141.249360,13.08,51,0,0.000
255,25495,70,27028840,320692,6.4,1389.8,0.0,1795689146.353111,13.97,51,0,0.000
260,25495,91,27332360,320692,6.1,1332.8,0.0,1795689151.451820,13.44,51,0,0.000
265,25495,84,28169100,320692,6.0,1257.3,0.0,1795689156.551408,12.54,51,1,0.139
270,25495,81,26121688,320692,6.0,1318.5,0.0,1795689161.657281,13.25,51,0,0.000
275,25495,40,26623388,320692,6.0,1293.7,0.0,1795689166.759040,12.98,51,1,0.003
280,25495,79,26923540,320692,6.4,1441.7,0.0,1795689171.864831,14.38,51,0,0.000
285,25495,80,26605744,320692,6.2,1269.2,0.0,1795689176.965346,12.78,51,1,0.003
291,25495,46,27099348,320692,6.6,1483.1,0.0,1795689182.064047,14.85,51,0,0.000
296,25495,70,26802612,320692,5.8,1273.9,0.0,1795689187.167471,12.69,52,0,0.000
301,25495,35,27397864,320692,6.3,1401.6,0.0,1795689192.264935,13.81,50,0,0.000
306,25495,80,27128128,320692,6.2,1389.0,0.0,1795689197.366513,13.97,52,1,0.042
311,25495,44,27434920,320692,6.0,1268.8,0.0,1795689202.461557,12.75,50,0,0.000
316,25495,92,26397624,320692,6.3,1353.4,0.0,1795689207.557459,13.72,51,1,0.005
321,25495,97,27010076,320692,6.7,1466.6,0.0,1795689212.662289,14.68,51,1,0.004
326,25495,94,27362912,320692,6.5,1449.1,0.0,1795689217.761228,14.53,51,0,0.000
331,25495,82,26711032,320692,5.9,1218.4,0.0,1795689222.873391,12.23,52,1,0.026
336,25495,9,27228024,320692,6.5,1425.0,0.0,1795689227.986487,14.08,51,1,0.021
342,25495,95,26551264,320692,6.0,1312.4,0.0,1795689233.083188,13.09,51,0,0.000
347,25495,24,27095608,320692,5.6,1215.5,0.0,1795689238.179108,12.40,51,0,0.000
352,25495,83,26634844,320692,6.7,1466.6,0.0,1795689243.277802,14.57,51,0,0.000
357,25495,10,27109644,320692,6.6,1462.0,0.0,1795689248.380754,14.73,51,1,0.039
362,25495,79,26065036,320692,6.0,1333.0,0.0,1795689253.485884,13.09,51,0,0.000
367,25495,82,27209468,320692,5.7,1296.5,0.0,1795689258.581338,13.30,51,2,0.138
372,25495,81,27198104,320692,6.1,1306.9,0.0,1795689263.685639,12.92,51,1,0.110
377,25495,47,27308276,320692,6.6,1381.9,0.0,1795689268.786293,13.91,51,1,0.035
382,25495,69,27400140,320692,6.3,1367.8,0.0,1795689273.884532,13.52,51,0,0.000
387,25495,67,25888052,320692,6.4,1370.3,0.0,1795689278.981858,13.88,51,0,0.000
393,25495,49,26519568,320692,6.9,1457.8,0.0,1795689284.081211,14.57,51,0,0.000
398,25495,99,26708960,320692,6.3,1450.6,0.0,1795689289.193647,14.70,51,0,0.000
403,25495,76,27228000,320692,6.5,1433.0,0.0,1795689294.299406,14.29,51,0,0.000
408,25495,94,26984320,320692,6.2,1352.1,0.0,1795689299.401599,13.42,51,0,0.000
413,25495,84,27177004,320692,6.1,1309.1,0.0,1795689304.498173,13.25,51,0,0.000
418,25495,76,27060916,320692,6.3,1409.0,0.0,1795689309.596040,13.98,51,0,0.000
423,25495,76,26755388,320692,6.4,1370.1,0.0,1795689314.704562,13.80,51,0,0.000
428,25495,75,26914676,320692,7.1,1547.3,0.0,1795689319.800303,15.51,51,0,0.000
433,25495,48,27379948,320692,6.0,1330.7,0.0,1795689324.896592,13.23,51,0,0.000
438,25495,95,27215092,320692,6.3,1383.7,0.0,1795689329.990617,13.95,51,0,0.000
444,25495,36,27114332,320692,6.7,1443.3,0.0,1795689335.090122,14.24,51,0,0.000
449,25495,79,27529784,320692,6.0,1258.2,0.0,1795689340.186883,13.74,51,0,0.000
454,25495,97,27019760,320692,5.5,1227.7,0.0,1795689345.295450,12.33,51,0,0.000
459,25495,74,26293324,320692,6.9,1424.0,0.0,1795689350.395074,14.55,51,0,0.000
464,25495,91,28805180,320692,6.5,1408.1,0.0,1795689355.493699,14.01,51,1,0.010
469,25495,37,30630764,320692,6.2,1334.4,0.0,1795689360.591325,13.72,51,0,0.000
474,25495,73,27214600,320692,5.6,1151.9,0.0,1795689365.689174,11.70,51,0,0.000
479,25495,91,28152072,320692,6.3,1355.4,0.0,1795689370.785241,13.79,51,1,0.330
484,25495,86,27966240,320692,6.0,1231.6,0.0,1795689375.887711,12.60,51,1,0.401
489,25495,50,26389984,320692,6.1,1340.6,0.0,1795689380.985694,13.43,51,1,0.008
495,25495,84,29576584,320692,7.0,1494.3,0.0,1795689386.084078,14.96,51,0,0.000
500,25495,77,28573700,320692,5.2,1072.3,0.0,1795689391.185445,11.22,51,0,0.000
505,25495,79,26837356,320692,5.8,1216.6,0.0,1795689396.285740,12.33,51,1,0.106
510,25495,80,28040700,320692,6.6,1496.3,0.0,1795689401.410107,15.17,51,1,0.642
515,25495,21,29492784,320692,5.7,1190.8,0.2,1795689406.521154,11.76,51,2,0.038
520,25495,49,26557784,320692,5.3,1081.5,0.0,1795689411.648128,11.33,51,0,0.000
525,25495,93,25942628,320692,6.6,1442.9,0.0,1795689416.742873,14.69,51,0,0.000
530,25495,83,29845284,320692,6.6,1368.8,0.0,1795689421.843371,13.96,51,0,0.000
535,25495,89,26773736,320692,5.2,1093.7,0.0,1795689426.939260,10.84,51,0,0.000
541,25495,79,29055616,320692,6.5,1415.1,0.0,1795689432.039185,14.46,51,0,0.000
546,25495,60,27195052,320692,5.1,1118.7,0.0,1795689437.146660,11.49,51,0,0.000
551,25495,92,26705796,320692,6.4,1358.3,0.0,1795689442.250906,13.61,51,0,0.000
556,25495,97,30652888,320692,6.7,1476.0,0.0,1795689447.348589,14.93,51,3,0.111
561,25495,47,27872804,320692,4.5,900.2,0.0,1795689452.443850,9.35,51,0,0.000
566,25495,20,27502584,320692,6.9,1472.9,0.0,1795689457.541898,14.91,51,0,0.000
571,25495,91,28740932,320692,6.6,1398.4,0.0,1795689462.648125,14.12,51,0,0.000
576,25495,92,29848828,320692,5.8,1259.2,0.0,1795689467.750390,12.79,51,1,0.050
581,25495,100,26181428,320692,5.7,1199.4,0.0,1795689472.866479,12.21,52,0,0.000
586,25495,81,27838336,320692,6.6,1413.1,0.0,1795689477.976492,14.42,51,1,0.012
592,25495,100,26571220,320692,5.1,1064.8,0.0,1795689483.085505,10.73,51,0,0.000
597,25495,79,28736440,320692,6.9,1597.6,0.0,1795689488.184428,16.03,51,2,0.312
602,25495,26,28957624,320692,5.2,980.4,0.0,1795689493.289175,9.97,51,0,0.000
607,25495,84,27053784,320692,6.1,1296.9,0.0,1795689498.393198,13.20,51,2,0.156
612,25495,52,27250400,320692,6.6,1410.0,0.0,1795689503.495316,14.16,51,0,0.000
617,25495,80,28837364,320692,6.0,1359.4,0.0,1795689508.599613,13.95,51,0,0.000
622,25495,81,28489196,320692,5.6,1201.8,0.0,1795689513.710740,12.13,51,0,0.000
627,25495,80,26723548,320692,5.6,1186.5,0.0,1795689518.812686,12.03,51,0,0.000
632,25495,100,28364248,320692,7.1,1554.5,0.0,1795689523.913257,15.41,51,0,0.000
638,25495,66,29507708,320692,4.9,1015.9,0.0,1795689529.013331,10.45,51,0,0.000
643,25495,17,27446764,320692,5.9,1259.7,0.0,1795689534.119637,13.00,51,0,0.000
648,25495,85,29161604,320692,6.8,1500.0,0.0,1795689539.225544,15.13,51,0,0.000
653,25495,88,28300636,320692,4.7,1054.8,0.0,1795689544.322223,10.77,51,0,0.000
658,25495,97,27307744,320692,6.4,1439.5,0.0,1795689549.421695,14.55,51,0,0.000
663,25495,80,29678868,320692,5.4,1158.5,0.0,1795689554.527498,11.65,51,0,0.000
668,25495,100,26918564,320692,5.7,1185.7,0.0,1795689559.627698,12.25,51,1,0.056
673,25495,68,28034564,320692,6.6,1438.5,0.0,1795689564.723226,14.64,51,1,0.325
678,25495,75,28488120,320692,5.6,1187.2,0.0,1795689569.821672,11.96,51,0,0.000
683,25495,35,26523804,320692,5.7,1260.6,0.0,1795689574.918056,12.75,51,0,0.000
689,25495,84,29507068,320692,6.7,1480.2,0.0,1795689580.024636,15.04,51,1,0.021
694,25495,54,28168840,320692,4.9,1018.9,0.0,1795689585.122805,10.34,51,0,0.000
699,25495,96,25952444,320692,6.3,1356.3,0.0,1795689590.221065,13.78,51,0,0.000
704,25495,99,27111132,320692,6.8,1461.7,0.0,1795689595.325583,14.77,51,1,0.004
709,25495,19,30518744,320692,6.1,1237.6,0.0,1795689600.420507,12.30,51,0,0.000
714,25495,44,26633868,320692,4.9,1010.8,0.0,1795689605.526932,10.31,51,1,0.290
719,25495,86,28349708,320692,6.4,1431.4,0.0,1795689610.626691,14.85,51,2,0.324
724,25495,96,27615336,320692,5.7,1190.2,0.0,1795689615.730177,12.03,51,0,0.000
729,25495,78,28495824,320692,6.0,1392.5,0.0,1795689620.833432,14.08,51,0,0.000
734,25495,50,29108976,320692,5.2,1074.5,0.0,1795689625.931942,10.85,51,0,0.000
740,25495,58,26936264,320692,5.5,1181.7,0.0,1795689631.032120,11.98,51,1,0.101
745,25495,83,27347980,320692,6.8,1447.6,0.0,1795689636.135329,14.82,51,0,0.000
750,25495,67,29521880,320692,5.5,1222.2,0.0,1795689641.246312,12.47,51,1,0.144
755,25495,100,27237700,320692,6.2,1356.8,0.0,1795689646.347748,13.44,51,1,0.181
760,25495,99,29266384,320692,6.1,1298.8,0.0,1795689651.459193,13.25,51,1,0.011
765,25495,61,27450216,320692,5.5,1137.5,0.0,1795689656.554782,11.75,51,0,0.000
770,25495,100,25794296,320692,5.7,1263.3,0.0,1795689661.662617,12.76,51,0,0.000
775,25495,95,29141232,320692,6.5,1429.3,0.0,1795689666.774187,14.35,52,0,0.000
780,25495,67,28361920,320692,5.2,1097.2,0.0,1795689671.867734,11.08,51,0,0.000
785,25495,100,28229984,320692,6.3,1362.1,0.0,1795689676.968153,13.82,51,0,0.000
791,25495,76,28319028,320692,5.9,1310.8,0.0,1795689682.067563,13.07,51,0,0.000
796,25495,70,27669712,320692,5.8,1208.2,0.0,1795689687.162408,12.66,50,1,0.004
801,25495,34,28485600,320692,6.0,1301.0,0.0,1795689692.269839,13.10,52,1,0.018
806,25495,100,28680840,320692,6.5,1365.7,0.0,1795689697.373838,13.58,51,0,0.000
811,25495,31,26174212,320692,5.5,1133.0,0.0,1795689702.465405,11.73,50,1,0.010
816,25495,98,27044696,320692,6.6,1457.8,0.0,1795689707.563579,14.93,51,1,0.017
821,25495,47,30350684,320692,6.3,1370.3,0.0,1795689712.661836,13.82,51,0,0.000
826,25495,46,27695300,320692,5.5,1166.8,0.0,1795689717.758509,11.65,51,1,0.037
831,25495,57,29055644,320692,6.3,1360.1,0.0,1795689722.858548,13.97,51,0,0.000
836,25495,34,27343556,320692,5.6,1208.4,0.0,1795689727.958837,12.06,51,0,0.000
842,25495,86,26008228,320692,6.0,1312.9,0.0,1795689733.055317,13.60,51,2,0.713
847,25495,82,30049820,320692,6.3,1340.3,0.0,1795689738.168484,13.60,52,0,0.000
852,25495,98,27350920,320692,5.3,1112.4,0.0,1795689743.287912,11.13,51,0,0.000
857,25495,99,29503548,320692,7.0,1530.9,0.0,1795689748.382890,15.40,51,0,0.000
862,25495,100,27467588,320692,5.1,1097.1,0.0,1795689753.478519,11.36,51,0,0.000
867,25495,97,25339140,320692,5.8,1264.6,0.0,1795689758.575206,12.70,51,0,0.000
872,25495,58,29008256,320692,7.3,1592.9,0.0,1795689763.681912,16.20,51,2,0.421
877,25495,60,29953536,320692,5.1,1058.3,0.0,1795689768.798154,10.56,51,0,0.000
882,25495,35,26754504,320692,5.6,1234.1,0.0,1795689773.894139,12.55,51,0,0.000
887,25495,100,28232372,320692,6.7,1451.1,0.0,1795689778.992211,14.46,51,2,0.001
893,25495,82,27574664,320692,5.7,1221.0,0.0,1795689784.085593,12.35,51,0,0.000
898,25495,95,28168652,320692,6.0,1347.8,0.0,1795689789.192827,13.53,51,0,0.000
903,25591,83,29456312,320692,6.0,1334.2,0.0,1795689794.300257,13.22,51,0,0.000
908,27255,94,29008812,320692,6.5,1437.9,0.0,1795689799.394303,14.38,51,1,0.010
913,27255,30,30286872,320692,6.1,1306.9,0.0,1795689804.502605,13.17,51,0,0.000
918,27255,90,29924648,320692,6.8,1464.0,0.0,1795689809.600534,14.56,51,1,0.094
923,27255,59,30729508,320692,7.2,1681.9,0.0,1795689814.698515,16.91,51,3,0.457
928,27255,14,25926696,320692,6.2,1390.0,0.0,1795689819.809616,13.82,51,0,0.000
933,27255,77,28825616,320692,5.2,1129.5,0.0,1795689824.903643,11.37,51,1,0.123
938,27255,96,33935540,320692,6.8,1558.3,0.0,1795689829.998144,15.36,51,2,1.125
944,27255,100,29410996,320692,7.1,1556.7,0.0,1795689835.093441,15.66,51,4,0.771
949,27255,27,26665380,320692,6.3,1364.0,0.0,1795689840.196046,13.87,51,0,0.000
954,27319,99,31624968,320692,8.4,1807.1,0.0,1795689845.307940,17.98,51,4,0.742
959,27319,97,29823200,320692,6.4,1420.3,0.0,1795689850.410024,14.22,51,1,0.020
964,27319,79,28515100,320692,4.9,1028.8,0.0,1795689855.505452,10.36,51,0,0.000
969,27319,81,30315824,320692,7.3,1669.0,0.0,1795689860.617172,16.68,51,2,0.250
974,27319,100,31227064,320692,6.2,1367.0,0.0,1795689865.723399,13.46,51,0,0.000
979,27319,25,27865604,320692,6.7,1460.5,0.0,1795689870.821037,14.82,51,2,0.056
984,27319,98,24404824,320692,6.7,1403.1,0.0,1795689875.932717,14.09,51,2,0.232
990,27319,100,30604788,320692,4.9,991.8,0.0,1795689881.036140,9.79,51,0,0.000
995,27319,97,31053232,320692,7.9,1839.7,0.0,1795689886.143845,18.41,51,2,0.479
1000,27319,84,30397216,320692,7.1,1598.8,0.0,1795689891.242489,16.03,51,0,0.000
1005,27319,64,30067176,320692,5.7,1152.8,0.0,1795689896.344354,11.52,51,0,0.000
1010,27319,94,29417072,320692,7.1,1621.4,0.0,1795689901.443890,16.04,51,2,0.800
1015,27319,13,29239316,320692,7.5,1657.0,0.0,1795689906.538476,16.60,51,0,0.000
1020,27319,78,28895556,320692,7.1,1572.3,0.0,1795689911.635701,15.94,51,1,0.012
1025,27319,80,32681788,320692,6.3,1314.7,0.0,1795689916.736334,12.96,51,0,0.000
1030,27319,40,29113296,320692,7.1,1607.7,0.0,1795689921.830746,16.28,51,1,0.494
1035,27319,86,27817596,320692,6.7,1469.9,0.0,1795689926.929275,14.75,51,2,0.042
1041,27319,98,31005168,320692,6.5,1414.3,0.0,1795689932.031821,13.94,51,1,0.066
1046,27319,75,28658016,320692,6.2,1424.2,0.0,1795689937.128792,14.44,51,0,0.000
1051,27319,82,30778644,320692,7.4,1617.6,0.0,1795689942.236640,15.84,51,1,0.170
1056,27319,95,26800860,320692,5.7,1211.2,0.0,1795689947.332314,12.46,51,0,0.000
1061,27319,82,28615688,320692,7.0,1215.5,0.0,1795689952.439797,12.14,51,1,0.306
1066,27319,78,30549700,320692,10.0,2021.2,0.0,1795689957.551290,20.01,51,4,0.461
1071,27319,34,29845308,320692,6.8,1313.0,0.0,1795689962.649429,13.26,51,0,0.000
1076,27319,100,28527812,320692,6.9,1251.1,0.0,1795689967.742240,12.60,51,0,0.000
1081,27319,82,28003228,320692,13.4,1735.0,0.0,1795689972.846354,17.28,51,3,0.765
1086,27319,93,30985516,320692,20.0,1819.8,0.0,1795689977.950317,17.95,51,3,0.823
1092,27319,28,29248192,320692,17.0,1048.6,0.0,1795689983.042341,10.66,51,0,0.000
1097,27319,88,27832404,320692,14.6,1831.8,0.0,1795689988.147937,18.41,51,2,0.471
1102,27319,98,29091752,320692,7.7,1621.0,0.0,1795689993.248034,16.05,51,2,0.115
1107,27319,100,27408864,320692,5.9,1211.6,0.0,1795689998.344115,12.44,51,1,0.058
1112,27319,79,28691308,320692,6.4,1283.9,0.0,1795690003.446292,12.63,51,1,0.507
1117,27319,83,32453344,320692,8.2,1715.9,0.0,1795690008.547638,17.18,51,5,0.660
1122,27319,78,29618016,320692,13.6,939.3,0.0,1795690013.641191,9.34,51,1,0.005
1127,27319,97,27039616,320692,20.0,1716.1,0.0,1795690018.737907,17.36,51,4,1.034
1132,27319,34,30056380,320692,18.9,1487.6,0.0,1795690023.836202,14.92,51,3,0.146
1137,27319,92,30683824,320692,19.1,1524.1,0.0,1795690028.942674,15.23,51,1,0.005
1143,27319,35,29101176,320692,11.2,1593.3,0.0,1795690034.051725,16.06,51,1,0.020
1148,27319,91,27236692,320692,10.1,1536.7,0.0,1795690039.148359,15.40,51,0,0.000
1153,27319,91,30186444,320692,7.0,1453.7,0.0,1795690044.246075,14.36,51,2,0.073
1158,27319,100,29267280,320692,6.9,1432.2,0.0,1795690049.361598,14.39,51,0,0.000
1163,27319,81,28389924,320692,7.6,1564.4,0.0,1795690054.461084,15.75,51,0,0.000
1168,27319,76,29337120,320692,7.0,1480.4,0.0,1795690059.563799,14.68,51,1,0.235
1173,27319,72,28143832,320692,6.3,1319.3,0.0,1795690064.658666,13.14,51,0,0.000
1178,27319,78,27311632,320692,6.0,944.6,0.0,1795690069.794153,9.68,52,0,0.000
1183,27319,28,32311432,320692,9.3,1891.2,0.0,1795690074.890730,18.96,51,7,1.916
1189,27319,100,29090876,320692,7.5,1703.9,0.0,1795690080.006061,16.93,51,4,0.339
1194,27319,97,29060640,320692,6.1,1358.3,0.0,1795690085.106557,13.67,51,1,0.010
1199,27319,83,30834288,320692,6.8,1504.9,0.0,1795690090.205436,14.94,51,2,0.356
1204,27319,91,27422256,320692,7.0,1493.3,0.0,1795690095.303395,14.97,51,1,0.204
1209,27319,77,31117772,320692,7.3,1702.0,0.0,1795690100.409358,17.13,51,6,0.922
1214,27319,100,30390928,320692,5.9,1294.9,0.0,1795690105.510535,12.80,51,0,0.000
1219,27319,61,28439364,320692,7.2,1609.6,0.0,1795690110.612889,15.94,51,1,0.286
1224,27319,84,29649940,320692,6.9,1528.7,0.0,1795690115.720081,15.55,51,0,0.000
1229,27319,72,27043356,320692,5.1,1128.5,0.0,1795690120.819411,11.35,51,0,0.000
1234,27319,98,28565964,320692,6.1,1329.1,0.0,1795690125.913635,13.23,51,2,0.405
1240,27319,95,31733208,320692,7.6,1639.6,0.0,1795690131.017308,16.51,51,1,0.125
1245,27319,83,31240220,320692,6.8,1491.4,0.0,1795690136.132527,14.63,51,3,1.125
1250,27319,73,29921956,320692,7.1,1602.0,0.0,1795690141.237439,16.15,51,3,0.225
1255,27319,95,30368596,320692,6.7,1466.4,0.0,1795690146.334750,14.67,51,0,0.000
1260,27319,83,29358628,320692,7.3,1659.3,0.0,1795690151.432428,16.46,51,2,0.452
1265,27319,66,30044364,320692,6.6,1461.1,0.0,1795690156.537149,14.78,51,1,0.010
1270,27319,80,26888684,320692,6.0,1260.1,0.0,1795690161.634276,12.74,51,0,0.000
1275,27319,99,28098676,320692,7.5,1685.3,0.0,1795690166.740705,16.91,51,4,0.664
1280,27319,72,31631112,320692,6.3,1332.6,0.0,1795690171.846889,13.29,51,2,0.219
1285,27319,81,27641216,320692,6.3,1376.8,0.2,1795690176.943755,13.81,51,1,0.171
1291,27319,92,28743708,320692,7.7,1722.2,0.0,1795690182.047359,17.19,51,1,0.454
1296,27319,62,28151340,320692,5.6,1250.7,0.0,1795690187.151629,12.45,51,0,0.000
1301,27319,75,29630228,320692,5.2,1087.0,0.0,1795690192.249619,10.92,51,2,0.469
1306,27319,99,29427144,320692,7.9,1802.9,0.0,1795690197.348346,17.94,51,7,1.397
1311,27319,93,29736968,320692,7.5,1658.9,0.0,1795690202.447466,16.57,51,1,0.416
1316,27319,85,29249780,320692,6.8,1413.7,0.0,1795690207.552723,14.23,51,0,0.000
1321,27319,96,31381840,320692,8.1,1742.2,0.0,1795690212.662919,17.31,51,2,0.330
1326,27319,90,27840728,320692,6.9,1500.4,0.0,1795690217.766295,15.24,52,1,0.006
1331,27319,95,29444092,320692,7.2,1666.4,0.0,1795690222.866309,16.60,50,3,0.523
1336,27319,39,31620116,320692,5.6,1199.4,0.0,1795690227.966365,11.88,52,1,0.025
1342,27319,74,28561808,320692,6.8,1498.0,0.0,1795690233.061915,15.15,50,1,0.145
1347,27319,92,27841256,320692,6.7,1535.4,0.0,1795690238.157235,15.41,51,1,0.162
1352,27319,23,27084368,320692,5.7,1169.2,0.0,1795690243.257608,11.62,51,0,0.000
1357,27319,91,28732096,320692,6.7,1436.7,0.0,1795690248.360759,14.25,51,2,0.135
1362,27319,74,29259624,320692,7.4,1705.5,0.0,1795690253.458709,16.99,51,2,0.220
1367,27319,41,30796984,320692,6.9,1564.6,0.0,1795690258.559336,15.69,51,3,0.279
1372,27319,57,30961160,320692,6.4,1431.6,0.0,1795690263.657903,14.41,51,1,0.040
1377,27319,82,30651648,320692,6.8,1511.6,0.0,1795690268.760257,15.24,51,2,0.120
1382,27319,23,28963204,320692,7.2,1606.1,0.0,1795690273.861382,16.12,51,1,0.058
1387,27319,47,28845148,320692,6.7,1512.7,0.0,1795690278.972295,14.96,52,0,0.000
1393,27319,97,30967832,320692,5.8,1196.9,0.0,1795690284.073367,12.04,51,2,0.642
1398,27319,28,27962624,320692,7.0,1589.4,0.0,1795690289.173240,15.83,51,4,0.756
1403,27319,43,30268452,320692,6.6,1547.5,0.0,1795690294.269108,15.67,51,0,0.000
1408,27319,74,31239808,320692,6.6,1456.2,0.0,1795690299.373825,14.43,51,1,0.001
1413,27319,80,26983604,320692,6.3,1414.7,0.0,1795690304.469878,14.18,51,0,0.000
1418,27319,87,27033452,320692,5.3,1134.0,0.0,1795690309.569455,11.52,51,0,0.000
1423,27319,52,33416268,320692,6.9,1555.3,0.0,1795690314.675408,15.16,51,3,1.170
1428,27319,100,29997628,320692,7.3,1590.4,0.0,1795690319.796039,16.23,51,4,1.373
1433,27319,63,29178672,320692,6.9,1538.9,0.0,1795690324.895093,15.37,51,3,0.049
1438,27319,95,32091080,320692,7.5,1723.6,0.0,1795690329.995530,17.33,51,1,0.000
1444,27319,93,29261624,320692,6.5,1474.3,0.0,1795690335.099150,14.67,51,0,0.000
1449,27319,81,27797140,320692,5.6,1271.2,0.0,1795690340.206031,12.81,51,0,0.000
1454,27319,93,29326944,320692,7.3,1650.2,0.0,1795690345.317797,16.16,51,2,0.523
1459,27319,97,30073864,320692,6.3,1425.9,0.0,1795690350.421882,14.49,51,2,0.104
1464,27319,37,28958672,320692,6.7,1453.2,0.0,1795690355.526436,14.64,51,1,0.097
1469,27319,83,25644144,320692,6.2,1337.9,0.0,1795690360.626225,13.18,51,4,1.935
1474,27319,63,31428040,320692,5.6,1242.4,0.0,1795690365.729504,12.32,51,0,0.000
1479,27319,93,30340352,320692,7.6,1701.4,0.0,1795690370.823492,17.33,51,1,0.056
1484,27319,89,29560620,320692,7.3,1640.2,0.0,1795690375.924844,16.47,51,1,0.067
1490,27319,96,28773220,320692,6.4,1485.5,0.0,1795690381.031053,14.72,51,3,0.264
1495,27319,100,30152320,320692,7.2,1617.1,0.0,1795690386.121347,15.97,51,1,0.174
1500,27319,24,28857952,320692,6.6,1340.5,0.0,1795690391.222005,13.75,51,2,0.151
1505,27319,35,27119052,320692,7.1,1603.1,0.0,1795690396.321424,16.04,51,2,0.108
1510,27319,37,31331192,320692,6.2,1419.3,0.0,1795690401.413873,14.06,51,0,0.000
1515,27319,94,29461048,320692,6.9,1494.3,0.0,1795690406.508569,14.77,51,2,0.319
1520,27319,64,28970820,320692,5.8,1248.8,0.0,1795690411.604464,12.69,51,0,0.000
1525,27319,88,27337536,320692,6.4,1491.2,0.0,1795690416.698636,15.05,51,1,0.296
1530,27319,75,28639668,320692,7.1,1602.0,0.0,1795690421.803335,15.92,51,1,0.228
1535,27319,83,30355396,320692,6.5,1447.5,0.0,1795690426.902416,14.42,51,0,0.000
1540,27319,85,27155512,320692,6.4,1411.0,0.0,1795690431.999423,14.12,51,1,0.274
1546,27319,88,29942812,320692,5.9,1298.0,0.0,1795690437.097874,12.94,51,0,0.000
1551,27319,39,28692332,320692,7.4,1714.3,0.0,1795690442.198110,17.41,51,2,0.090
1556,27319,98,28712352,320692,7.0,1568.4,0.0,1795690447.304086,15.68,51,0,0.000
1561,27319,98,30173688,320692,6.0,1358.7,0.0,1795690452.408602,13.33,51,1,0.072
1566,27319,87,30340932,320692,7.2,1587.2,0.0,1795690457.504884,16.08,51,1,0.269
1571,27319,44,29872604,320692,7.6,1637.7,0.0,1795690462.600153,16.36,51,0,0.000
1576,27319,61,28623684,320692,6.6,1446.1,0.0,1795690467.692468,14.24,51,1,0.011
1581,27319,78,28876476,320692,5.8,1301.0,0.0,1795690472.783317,13.19,51,0,0.000
1586,27319,57,25888956,320692,6.8,1529.1,0.2,1795690477.890941,15.28,51,1,0.492
1591,27319,96,27770048,320692,6.4,1444.8,0.0,1795690482.992321,14.59,51,1,0.076
1597,27319,81,27864548,320692,5.9,1309.2,0.0,1795690488.087938,13.15,51,1,0.055
1602,27319,22,29789956,320692,6.3,1360.7,0.0,1795690493.182817,13.56,51,1,0.138
1607,27319,65,30625180,320692,7.8,1708.3,0.0,1795690498.278841,16.94,51,5,1.710
1612,27319,78,31343764,320692,6.4,1362.3,0.0,1795690503.378044,13.78,51,3,0.363
1617,27319,26,28695820,320692,6.7,1531.0,0.0,1795690508.482110,15.29,51,3,0.184
1622,27319,76,28705644,320692,7.3,1661.5,0.0,1795690513.581112,16.67,51,3,0.644
1627,27319,40,31564228,320692,7.1,1584.7,0.0,1795690518.688449,15.54,51,0,0.031
1632,27319,93,27971820,320692,5.7,1228.1,0.0,1795690523.784484,12.42,51,1,0.067
1637,27319,61,29875852,320692,7.0,1591.6,0.0,1795690528.883151,16.08,51,2,0.141
1642,27319,78,29568360,320692,6.9,1530.5,0.0,1795690533.985371,15.33,51,0,0.000
1648,27319,83,29171788,320692,6.4,1321.4,0.0,1795690539.085786,12.99,51,1,0.214
1653,27319,100,30824416,320692,7.3,1691.0,0.0,1795690544.187920,16.98,51,3,0.796
1658,27319,18,27226416,320692,5.8,1264.4,0.0,1795690549.286656,12.73,51,0,0.000
1663,27319,86,27901960,320692,4.8,1048.4,0.0,1795690554.387295,10.59,51,0,0.000
1668,27319,81,31994168,320692,8.4,1959.1,0.0,1795690559.499364,19.56,51,9,1.711
1673,27319,35,29638304,320692,6.7,1445.4,0.0,1795690564.612552,14.38,51,1,0.123
1678,27319,45,27752228,320692,6.4,1387.0,0.0,1795690569.701696,13.94,51,0,0.000
1683,27319,86,29687828,320692,8.0,1741.7,0.0,1795690574.805244,17.20,51,4,1.412
1688,27319,92,27516624,320692,6.8,1459.5,0.0,1795690579.903858,14.89,51,1,0.255
1693,27319,98,31836692,320692,6.5,1420.2,0.0,1795690584.998941,14.17,51,2,0.316
1699,27319,80,29123920,320692,6.9,1559.8,0.0,1795690590.099450,15.63,51,1,0.267
1704,27319,97,28320984,320692,6.7,1505.9,0.0,1795690595.216713,15.10,51,1,0.045
1709,27319,72,30418356,320692,6.5,1422.8,0.0,1795690600.321551,13.94,51,0,0.000
1714,27319,90,24260460,320692,5.2,1115.1,0.0,1795690605.418551,11.50,51,0,0.000
1719,27319,38,29289752,320692,5.1,1051.4,0.0,1795690610.530455,10.29,51,1,0.164
1724,27319,80,29413536,320692,7.7,1684.7,0.0,1795690615.638826,16.89,51,2,0.131
1729,27319,82,31363292,320692,7.5,1653.0,0.0,1795690620.751555,16.72,51,3,0.826
1734,27319,96,27997768,320692,6.9,1532.5,0.0,1795690625.860699,15.34,51,2,0.198
1739,27319,100,30383340,320692,7.6,1723.4,0.0,1795690630.966992,17.14,52,1,0.159
1745,27319,95,30030648,320692,6.3,1442.2,0.0,1795690636.069291,14.48,51,0,0.000
1750,27319,96,29549856,320692,6.4,1444.4,0.0,1795690641.177357,14.23,51,0,0.000
1755,27319,16,29558348,320692,6.3,1378.6,0.0,1795690646.275366,14.03,51,0,0.000
1760,27319,10,29819112,320692,8.1,1798.2,0.0,1795690651.386142,18.00,51,3,1.183
1765,27319,100,29731104,320692,6.1,1371.2,0.0,1795690656.493424,13.48,51,1,0.012
1770,27319,80,29302176,320692,6.3,1412.0,0.0,1795690661.595053,14.36,51,1,0.320
1775,27319,23,30970600,320692,6.4,1465.2,0.0,1795690666.695040,14.67,51,0,0.000
1780,27319,34,30269580,320692,6.5,1402.6,0.0,1795690671.794460,13.89,51,0,0.000
1785,27319,32,27640284,320692,6.1,1368.6,0.0,1795690676.889393,13.82,51,1,0.446
1790,27319,45,32401644,320692,6.8,1507.3,0.0,1795690681.989653,14.77,51,4,0.814
1796,27319,77,27602108,320692,6.9,1559.4,0.0,1795690687.087348,15.92,51,5,1.183
1801,27319,92,28585988,320692,6.6,1458.3,0.0,1795690692.189538,14.60,51,0,0.000
1806,27319,100,29189480,320692,7.0,1577.4,0.0,1795690697.293269,15.48,51,1,0.002
1811,27319,45,30945968,320692,6.6,1471.9,0.0,1795690702.393911,14.79,51,2,0.176
1816,27319,97,29759192,320692,7.1,1634.8,0.0,1795690707.492464,16.56,51,1,0.156
1821,27319,82,29243976,320692,6.1,1356.4,0.0,1795690712.587524,13.56,51,0,0.000
1826,27319,19,30529464,320692,6.3,1393.9,0.0,1795690717.683454,13.77,51,1,0.002
1831,27319,67,27529532,320692,6.8,1441.9,0.0,1795690722.778268,14.31,51,1,0.250
1836,27319,68,29742096,320692,6.4,1432.8,0.0,1795690727.872036,14.54,51,0,0.000
1841,27319,88,26783044,320692,5.4,1127.8,0.0,1795690732.971326,11.32,51,0,0.000
1847,27319,93,32110432,320692,6.7,1480.0,0.0,1795690738.086421,14.65,51,1,0.524
1852,27319,95,29328168,320692,6.8,1535.4,0.0,1795690743.183877,15.56,51,3,0.297
1857,27319,84,30112652,320692,7.6,1745.1,0.0,1795690748.285512,17.11,51,4,1.205
1862,27319,99,33931452,320692,6.6,1438.4,0.0,1795690753.396452,14.47,51,7,1.915
1867,27319,37,30461072,320692,5.7,1276.0,0.0,1795690758.510811,13.00,51,4,0.631
1872,27319,77,27846316,320692,8.0,1785.5,0.0,1795690763.608980,17.96,51,2,0.050
1877,27319,86,29340736,320692,6.5,1418.1,0.0,1795690768.719496,14.00,51,2,0.226
1882,27319,48,29861016,320692,6.5,1465.8,0.0,1795690773.812363,14.86,51,1,0.003
1887,27319,84,27118412,320692,6.5,1480.0,0.0,1795690778.921393,14.83,51,0,0.000
1893,27319,39,30703428,320692,6.8,1544.1,0.0,1795690784.031244,15.31,51,3,0.896
1898,27319,79,27787932,320692,6.4,1446.9,0.0,1795690789.138432,14.55,51,1,0.004
1903,27319,92,25091828,320692,4.8,971.4,0.0,1795690794.241658,9.81,51,0,0.000
1908,27319,76,36312740,320692,6.9,1472.0,0.2,1795690799.351540,14.53,52,3,1.103
1913,27319,81,28333800,320692,7.0,1536.7,0.0,1795690804.466793,15.53,51,5,0.357
1918,27319,100,28582240,320692,7.7,1719.6,0.0,1795690809.567147,17.26,51,2,0.244
1923,27319,96,31699544,320692,6.3,1429.5,0.0,1795690814.670695,14.26,51,4,0.875
1928,27319,85,29859584,320692,7.0,1592.1,0.0,1795690819.768655,15.96,51,1,0.073
1933,27319,75,29560256,320692,6.2,1371.9,0.0,1795690824.863031,13.50,50,0,0.000
1938,27319,94,32346568,320692,6.1,1367.5,0.0,1795690829.967008,13.67,52,2,0.354
1944,27319,72,29260608,320692,6.8,1502.6,0.0,1795690835.059133,15.23,50,2,0.247
1949,27319,89,28021560,320692,6.5,1433.8,0.0,1795690840.156466,14.37,51,0,0.000
1954,27319,79,28200608,320692,5.9,1316.1,0.0,1795690845.264149,12.97,51,1,0.143
1959,27319,46,25765596,320692,4.8,1001.8,0.0,1795690850.364744,10.05,52,0,0.000
1964,27319,25,33055920,320692,7.5,1603.3,0.0,1795690855.464451,15.87,50,4,0.232
1969,27319,95,29072204,320692,6.5,1374.1,0.0,1795690860.556594,14.04,51,3,1.333
1974,27319,52,30498784,320692,7.5,1735.8,0.0,1795690865.656672,17.32,51,5,1.454
1979,27319,0,33228704,320692,5.4,1155.6,0.0,1795690870.761614,11.36,51,1,0.007
1984,27319,51,29054332,320692,7.5,1710.0,0.0,1795690875.861843,17.06,51,2,0.054
1989,27319,100,28691048,320692,6.8,1553.4,0.0,1795690880.956883,15.67,51,0,0.000
1995,27319,90,27567472,320692,5.9,1281.3,0.0,1795690886.059536,12.79,51,0,0.000
2000,27319,98,28172948,320692,5.5,1237.1,0.0,1795690891.160602,12.46,51,1,0.028
2005,27319,95,28171472,320692,6.9,1560.8,0.0,1795690896.261210,15.57,51,1,0.043
2010,27319,30,30416684,320692,5.8,1278.5,0.0,1795690901.359301,12.92,51,2,0.204
2015,27319,91,27808188,320692,5.9,1283.7,0.0,1795690906.456410,12.86,51,1,0.170
2020,27319,92,29615340,320692,7.0,1474.7,0.0,1795690911.562192,14.73,51,1,0.254
2025,27319,24,26057656,320692,5.9,1254.6,0.0,1795690916.662702,12.47,51,0,0.000
2030,27319,27,30398796,320692,6.7,1484.7,0.0,1795690921.764024,14.83,51,2,0.303
2035,27319,35,27262404,320692,6.4,1437.3,0.0,1795690926.861787,14.45,51,0,0.000
2040,27319,45,29460480,320692,5.5,1152.7,0.0,1795690931.969666,11.58,52,1,0.000
2046,27319,81,26840880,320692,6.5,1468.6,0.0,1795690937.067065,14.78,51,1,0.014
2051,27319,100,31743428,320692,7.6,1699.2,0.0,1795690942.170329,16.94,51,2,0.092
2056,27319,79,29701888,320692,6.4,1361.6,0.0,1795690947.276263,13.65,51,0,0.000
2061,27319,99,26180488,320692,5.4,1147.2,0.0,1795690952.378605,11.51,51,0,0.000
2066,27319,86,29574356,320692,7.0,1583.7,0.0,1795690957.481318,15.52,51,1,0.011
2071,27319,77,29990960,320692,6.3,1420.6,0.0,1795690962.585630,14.28,51,1,0.090
2076,27319,98,28395248,320692,5.6,1272.5,0.0,1795690967.690280,12.77,51,2,0.706
2081,27319,100,29010496,320692,5.7,1256.1,0.0,1795690972.790012,12.75,51,0,0.000
2086,27319,87,28288872,320692,7.1,1571.1,0.0,1795690977.895155,15.59,51,1,0.285
2091,27319,42,26235236,320692,4.7,915.3,0.0,1795690982.994921,9.16,51,0,0.000
2097,27319,96,29625132,320692,7.8,1763.7,0.0,1795690988.090732,17.50,51,3,0.359
2102,27319,100,29830928,320692,5.1,1071.5,0.0,1795690993.188275,10.97,51,1,0.036
2107,27319,93,29930300,320692,7.7,1765.2,0.0,1795690998.293334,17.66,51,2,0.950
2112,27319,89,27583492,320692,5.3,1183.1,0.0,1795691003.402857,11.85,51,0,0.000
2117,27319,58,29581020,320692,7.0,1563.7,0.0,1795691008.503649,15.44,51,0,0.000
2122,27319,79,28394488,320692,6.0,1318.5,0.0,1795691013.599358,13.38,51,1,0.034
2127,27319,95,29670288,320692,6.6,1470.0,0.0,1795691018.700426,14.74,51,0,0.000
2132,27319,26,29433028,320692,6.3,1401.4,0.0,1795691023.811926,14.03,51,0,0.000
2137,27319,97,29057636,320692,6.3,1400.6,0.0,1795691028.925923,13.85,51,1,0.287
2143,27319,81,30528184,320692,5.1,1078.8,0.0,1795691034.026421,10.83,51,0,0.000
2148,27319,52,30097124,320692,7.7,1781.1,0.0,1795691039.128395,17.71,51,2,0.076
2153,27319,94,25830580,320692,5.6,1186.6,0.0,1795691044.227676,11.90,51,0,0.000
2158,27319,26,30644532,320692,6.0,1293.7,0.0,1795691049.328006,12.92,51,0,0.000
2163,27319,76,30150732,320692,7.0,1518.3,0.0,1795691054.430166,15.36,51,0,0.000
2168,27319,65,29922188,320692,7.1,1575.2,0.0,1795691059.531949,15.77,51,3,0.360
2173,27319,74,28613216,320692,6.3,1371.1,0.0,1795691064.633346,13.75,51,0,0.000
2178,27319,58,28894116,320692,5.6,1223.9,0.0,1795691069.743316,12.01,51,0,0.000
2183,27319,81,26334064,320692,6.2,1372.5,0.0,1795691074.846751,13.81,51,1,0.015
2188,27319,90,30532432,320692,5.8,1248.3,0.0,1795691079.956456,12.63,51,1,0.104
2194,27319,81,28443536,320692,6.5,1351.1,0.0,1795691085.050192,13.38,51,1,0.200
2199,27319,80,30479200,320692,7.0,1501.2,0.0,1795691090.148319,15.16,51,2,0.182
2204,27319,78,27926868,320692,6.6,1450.7,0.0,1795691095.251418,14.50,51,0,0.000
2209,27319,33,27703276,320692,5.5,1183.1,0.0,1795691100.345233,11.81,51,0,0.000
2214,27319,94,27974836,320692,6.8,1478.6,0.0,1795691105.442277,14.86,51,0,0.000
2219,27319,79,30984716,320692,6.8,1525.9,0.0,1795691110.541270,15.12,51,0,0.000
2224,27319,60,29209984,320692,6.1,1386.6,0.0,1795691115.646349,13.84,51,2,0.209
2229,27319,5,29129280,320692,5.3,1191.4,0.0,1795691120.741142,12.08,51,0,0.000
2234,27319,88,27524556,320692,6.5,1383.7,0.0,1795691125.835869,13.70,51,2,0.199
2239,27319,83,29942568,320692,7.1,1631.2,0.0,1795691130.938597,16.51,51,1,0.014
2245,27319,16,30053400,320692,5.2,1137.3,0.0,1795691136.040170,11.29,51,1,0.264
2250,27319,93,27671764,320692,7.2,1611.2,0.0,1795691141.140767,16.09,51,0,0.000
2255,27319,38,29314108,320692,5.9,1271.1,0.0,1795691146.240382,12.77,51,0,0.000
2260,27319,90,31296488,320692,6.3,1464.4,0.0,1795691151.344371,14.57,51,0,0.000
2265,27319,68,27957732,320692,6.9,1538.7,0.0,1795691156.436948,15.48,51,0,0.000
2270,27319,82,29200360,320692,5.0,1011.0,0.0,1795691161.541338,10.07,51,0,0.000
2275,27319,80,28336624,320692,6.9,1534.7,0.0,1795691166.638282,15.37,51,1,0.056
2280,27319,63,30439764,320692,6.2,1366.8,0.0,1795691171.751024,13.69,51,2,0.292
2285,27319,95,30093504,320692,6.6,1501.6,0.0,1795691176.853328,14.95,51,0,0.000
2290,27319,89,27275124,320692,5.4,1189.4,0.0,1795691181.956513,11.85,51,0,0.000
2296,27319,80,30271296,320692,6.3,1419.4,0.0,1795691187.057214,14.32,51,1,0.018
2301,27319,84,31091908,320692,5.8,1295.3,0.0,1795691192.158103,12.99,51,0,0.000
2306,27319,76,28610772,320692,7.0,1539.7,0.0,1795691197.254540,15.27,51,2,0.047
2311,27319,80,27955640,320692,6.4,1369.2,0.0,1795691202.351919,13.84,51,0,0.000
2316,27319,51,28324912,320692,5.7,1307.3,0.0,1795691207.453524,12.97,51,0,0.000
2321,27319,82,25025128,320692,5.0,1052.9,0.0,1795691212.551631,10.71,51,0,0.000
2326,27319,75,30947700,320692,6.1,1329.7,0.0,1795691217.661290,13.12,51,0,0.000
2331,27319,91,29020468,320692,6.2,1353.6,0.0,1795691222.752679,13.53,51,1,0.052
2336,27319,40,29522276,320692,12.8,1628.5,0.0,1795691227.855675,16.32,51,2,0.734
2341,27319,83,27083964,320692,6.6,1377.0,0.0,1795691232.952817,13.94,51,1,0.226
2347,27319,6,30454780,320692,6.3,1361.3,0.0,1795691238.056804,13.34,51,0,0.000
2352,27319,100,30204372,320692,5.7,1254.8,0.0,1795691243.152778,12.68,51,0,0.000
2357,27319,89,28380388,320692,6.9,1589.0,0.0,1795691248.247262,16.07,51,1,0.072
2362,27319,26,30354196,320692,6.2,1320.0,0.0,1795691253.354770,13.18,51,1,0.007
2367,27319,80,27202772,320692,5.5,1157.8,0.0,1795691258.454455,11.42,51,1,0.003
2372,27319,74,27027360,320692,5.7,1239.2,0.0,1795691263.556095,12.58,51,1,0.234
2377,27319,54,30271248,320692,6.8,1458.2,0.0,1795691268.668794,14.55,52,0,0.000
2382,27319,90,30678768,320692,6.4,1405.7,0.0,1795691273.768917,14.05,51,1,0.090
2387,27319,63,28037880,320692,6.8,1497.2,0.0,1795691278.867609,14.99,51,0,0.000
2392,27319,68,28701048,320692,6.4,1405.7,0.0,1795691283.963496,14.11,50,1,0.297
2398,27319,20,31514372,320692,6.1,1142.2,0.0,1795691289.074340,11.19,52,2,0.457
2403,27319,100,29505188,320692,8.2,1603.3,0.0,1795691294.170502,16.28,51,3,0.456
2408,27319,99,28007696,320692,7.8,1458.9,0.0,1795691299.274737,14.46,51,0,0.000
2413,27319,76,31020716,320692,6.1,1204.1,0.0,1795691304.373805,12.03,51,0,0.000
2418,27319,79,28512716,320692,8.7,1353.6,0.0,1795691309.477783,13.48,51,1,0.375
2423,27319,81,28233180,320692,18.5,1592.7,0.0,1795691314.573362,16.14,51,4,0.387
2428,27319,46,29959972,320692,19.1,1580.2,0.0,1795691319.678476,15.74,51,3,0.672
2433,27319,43,28389932,320692,15.5,1164.5,0.0,1795691324.769569,11.65,51,1,0.039
2438,27319,82,26686224,320692,5.8,1211.0,0.0,1795691329.869304,12.22,51,0,0.000
2443,27319,96,30319012,320692,7.1,1462.2,0.0,1795691334.965259,14.53,50,1,0.184
2449,27319,81,29583360,320692,7.4,1574.7,0.0,1795691340.053088,15.86,51,2,0.437
2454,27319,91,30306088,320692,7.8,1674.1,0.0,1795691345.153221,16.62,51,2,0.138
2459,27319,81,27384900,320692,8.5,1181.1,0.0,1795691350.261223,11.95,51,1,0.010
2464,27319,85,29414656,320692,19.0,1558.5,0.0,1795691355.358259,15.64,51,3,1.047
2469,27319,98,30888916,320692,18.9,1507.6,0.0,1795691360.461840,14.98,51,0,0.000
2474,27319,91,26480188,320692,17.9,1185.7,0.0,1795691365.562384,11.92,51,0,0.000
2479,27319,77,29982144,320692,19.6,1708.0,0.0,1795691370.662131,17.32,51,6,0.404
2484,27319,27,28598880,320692,7.6,1340.7,0.0,1795691375.765604,13.30,51,0,0.000
2489,27319,81,27079960,320692,9.6,987.6,0.0,1795691380.872533,9.87,52,0,0.000
2494,27319,23,31600960,320692,9.5,1452.4,0.0,1795691385.974802,14.29,51,1,0.062
2500,27319,93,29024752,320692,7.4,1570.5,0.0,1795691391.077454,15.91,51,0,0.000
2505,27319,94,27898012,320692,6.5,1380.0,0.0,1795691396.177184,13.87,51,2,0.067
2510,27319,83,29886520,320692,7.7,1616.1,0.0,1795691401.278749,16.26,51,0,0.000
2515,27319,88,31454092,320692,6.9,1321.5,0.0,1795691406.376125,13.05,51,1,0.003
2520,27319,31,29031880,320692,8.4,1670.7,0.0,1795691411.467293,16.85,51,2,0.409
2525,27319,42,30343864,320692,5.7,998.8,0.0,1795691416.563670,9.91,50,0,0.000
2530,27319,71,29380328,320692,7.7,1510.2,0.0,1795691421.661437,15.23,51,3,1.107
2535,27319,15,28394024,320692,7.3,1535.4,0.0,1795691426.765009,15.02,51,3,0.112
2540,27319,100,27509732,320692,6.4,1238.3,0.0,1795691431.858119,12.46,51,0,0.000
2545,27319,79,28838192,320692,6.8,1509.6,0.0,1795691436.955344,15.41,51,4,0.812
2551,27319,81,25135272,320692,6.3,1293.3,0.0,1795691442.056373,12.95,51,0,0.000
2556,27319,84,30520408,320692,5.5,1209.8,0.0,1795691447.164305,11.90,51,1,0.586
2561,27319,88,29393392,320692,7.7,1685.5,0.0,1795691452.262704,16.98,51,3,0.878
2566,27319,95,28546652,320692,7.1,1578.7,0.0,1795691457.360849,15.50,51,0,0.000
2571,27319,79,26297324,320692,6.8,1378.4,0.0,1795691462.456106,14.11,51,1,0.015
2576,27319,38,31338240,320692,6.2,1277.6,0.0,1795691467.564490,12.60,51,0,0.000
2581,27319,97,30277520,320692,6.4,1438.0,0.0,1795691472.667345,14.54,52,1,0.179
2586,27319,18,26911716,320692,7.2,1497.2,0.0,1795691477.772732,14.94,51,0,0.000
2591,27319,83,30320732,320692,6.2,1336.1,0.0,1795691482.873286,13.29,51,1,0.002
2596,27319,26,27473268,320692,5.6,1241.3,0.0,1795691487.970705,12.54,51,0,0.000
2602,27319,83,26740340,320692,5.1,1122.6,0.0,1795691493.076096,11.16,51,0,0.000
2607,27319,82,28963232,320692,6.6,1476.0,0.0,1795691498.174423,14.84,51,1,0.002
2612,27319,87,32175040,320692,6.4,1441.0,0.0,1795691503.278663,14.14,51,2,0.595
2617,27319,48,28234856,320692,6.4,1373.3,0.0,1795691508.380542,14.01,51,1,0.094
2622,27319,54,28801460,320692,7.3,1588.4,0.0,1795691513.485136,15.90,51,0,0.000
2627,27319,92,31163372,320692,6.7,1442.4,0.0,1795691518.597942,14.42,51,2,0.042
2632,27319,90,29652400,320692,6.6,1446.5,0.0,1795691523.702436,14.49,51,1,0.102
2637,27319,45,25019512,320692,5.5,1210.6,0.0,1795691528.809299,12.12,51,1,0.121
2642,27319,30,30204440,320692,6.8,1545.8,0.0,1795691533.908600,15.40,51,1,0.038
2648,27319,84,30015448,320692,5.3,1184.3,0.0,1795691539.006242,11.72,51,0,0.000
2653,27319,79,29603684,320692,7.0,1541.5,0.0,1795691544.102616,15.49,51,1,0.321
2658,27319,100,29016108,320692,6.5,1396.7,0.0,1795691549.195882,14.07,51,0,0.000
2663,27319,44,28698544,320692,6.2,1304.5,0.0,1795691554.301222,13.03,51,0,0.000
2668,27319,89,25896908,320692,6.0,1349.5,0.0,1795691559.398423,13.54,51,0,0.000
2673,27319,73,30868584,320692,5.7,1247.7,0.0,1795691564.500747,12.28,51,1,0.001
2678,27319,98,28829608,320692,7.2,1591.4,0.0,1795691569.596716,15.80,51,2,0.008
2683,27319,64,28569996,320692,6.4,1378.0,0.0,1795691574.698927,13.97,51,0,0.000
2688,27319,47,30054416,320692,6.5,1448.5,0.0,1795691579.794645,14.64,51,2,0.070
2693,27319,89,28986092,320692,6.1,1313.9,0.0,1795691584.899719,13.01,51,0,0.000
2699,27319,98,27891812,320692,6.9,1473.5,0.0,1795691590.002526,14.86,51,0,0.000
2704,27319,70,28802320,320692,6.9,1480.9,0.0,1795691595.100923,14.62,51,0,0.000
2709,27319,91,29327224,320692,6.5,1367.1,0.0,1795691600.193754,13.86,51,3,0.119
2714,27319,92,29024984,320692,6.1,1305.3,0.0,1795691605.291134,12.93,51,0,0.000
2719,27319,85,26207956,320692,5.5,1257.0,0.0,1795691610.385800,12.60,51,0,0.000
2724,27319,81,29441188,320692,5.5,1184.1,0.0,1795691615.485020,11.92,51,0,0.000
2729,27319,92,29881252,320692,6.4,1373.7,0.0,1795691620.578649,13.79,51,1,0.208
2734,27319,88,27327956,320692,7.2,1628.5,0.0,1795691625.675033,16.33,51,1,0.278
2739,27319,82,29474540,320692,7.1,1604.1,0.0,1795691630.779528,16.01,51,1,0.013
2744,27319,55,29014436,320692,5.0,1073.9,0.0,1795691635.883599,10.70,51,0,0.000
2749,27319,98,29243252,320692,7.2,1657.6,0.0,1795691640.984196,16.35,51,3,1.020
2755,27319,16,30183136,320692,6.9,1601.4,0.0,1795691646.079280,16.30,51,1,0.055
2760,27319,23,29510524,320692,5.5,1188.6,0.2,1795691651.176770,11.89,51,1,0.000
2765,27319,93,28784224,320692,6.3,1400.2,0.0,1795691656.276910,13.84,51,1,0.007
2770,27319,96,28839256,320692,6.5,1445.9,0.0,1795691661.371477,14.63,51,2,0.233
2775,27319,99,26510308,320692,6.9,1507.5,0.0,1795691666.467279,14.99,51,2,0.122
2780,27319,98,29081160,320692,6.2,1337.9,0.0,1795691671.576301,13.30,51,1,0.276
2785,27319,79,27119204,320692,5.3,1133.6,0.0,1795691676.674397,11.57,51,0,0.000
2790,27319,89,32236688,320692,6.7,1517.6,0.0,1795691681.780520,15.12,51,3,0.546
2795,27319,75,29152272,320692,5.8,1296.1,0.0,1795691686.892726,12.87,51,0,0.000
2800,27319,93,27736048,320692,6.9,1553.4,0.0,1795691691.997381,15.67,51,0,0.000
2806,27319,100,29669556,320692,6.7,1427.5,0.0,1795691697.099882,14.25,51,1,0.341
2811,27319,81,29157296,320692,6.2,1375.8,0.0,1795691702.193801,13.69,51,0,0.000
2816,27319,100,29985560,320692,6.3,1354.0,0.0,1795691707.294519,13.32,51,1,0.259
2821,27319,59,26436100,320692,6.3,1395.1,0.0,1795691712.399783,14.23,51,1,0.005
2826,27319,24,29656792,320692,6.5,1446.2,0.0,1795691717.495180,14.42,51,0,0.000
2831,27319,75,30238872,320692,5.7,1237.1,0.0,1795691722.596861,12.49,51,0,0.000
2836,27319,80,26373356,320692,4.7,967.2,0.0,1795691727.694941,9.68,51,0,0.000
2841,27319,78,28435104,320692,7.2,1524.9,0.0,1795691732.799783,15.30,51,1,0.254
2846,27319,94,30657316,320692,7.6,1750.9,0.0,1795691737.902051,17.35,51,2,0.630
2852,27319,75,29977080,320692,6.0,1328.5,0.0,1795691743.000450,13.41,51,0,0.000
2857,27319,95,27858688,320692,6.0,1323.5,0.0,1795691748.104498,13.34,51,2,0.250
2862,27319,71,31158608,320692,7.0,1592.9,0.0,1795691753.206254,15.77,51,0,0.000
2867,27319,84,29700748,320692,5.5,1226.9,0.0,1795691758.309033,12.41,51,0,0.000
2872,27319,84,27513684,320692,6.5,1472.7,0.0,1795691763.410383,14.50,51,2,0.294
2877,27319,46,30133940,320692,6.7,1408.6,0.2,1795691768.510570,14.33,51,0,0.000
2882,27319,84,28641296,320692,6.4,1447.2,0.0,1795691773.608272,14.44,51,0,0.000
2887,27319,97,28584160,320692,7.0,1515.7,0.0,1795691778.705540,15.00,51,2,0.112
2892,27319,93,27770888,320692,5.7,1211.8,0.0,1795691783.800546,12.18,51,0,0.000
2897,27319,94,27345324,320692,5.0,1038.3,0.0,1795691788.900890,10.56,51,1,0.111
2903,27319,78,30436644,320692,6.5,1429.7,0.0,1795691794.000679,14.13,51,1,0.003
2908,27319,99,29705656,320692,7.0,1566.5,0.0,1795691799.101420,15.86,51,1,0.095
2913,27319,9,29476916,320692,6.3,1360.3,0.0,1795691804.212241,13.42,51,2,0.110
2918,27319,79,27764612,320692,6.8,1520.6,0.0,1795691809.308636,15.42,51,0,0.000
2923,27319,87,30336148,320692,5.7,1266.6,0.0,1795691814.410267,12.50,51,0,0.000
2928,27319,98,30140796,320692,6.4,1439.3,0.0,1795691819.503414,14.54,51,1,0.013
2933,27319,100,27338528,320692,6.7,1521.2,0.0,1795691824.610448,15.26,51,1,0.615
2938,27319,22,29966008,320692,5.3,1173.9,0.0,1795691829.715671,11.71,51,0,0.000
2943,27319,99,28253932,320692,5.9,1342.4,0.0,1795691834.808745,13.46,51,1,0.088
2948,27319,99,28220756,320692,6.7,1477.8,0.0,1795691839.913642,14.82,51,1,0.315
2954,27319,42,27793116,320692,5.0,1061.7,0.0,1795691845.029391,10.27,51,0,0.000
2959,27319,63,31374784,320692,6.6,1461.8,0.0,1795691850.125431,14.87,51,1,0.011
2964,27319,98,29356688,320692,6.8,1530.1,0.0,1795691855.225230,15.33,51,3,0.535
2969,27319,97,28538132,320692,6.7,1502.6,0.0,1795691860.320419,14.97,51,0,0.000
2974,27319,84,28955144,320692,4.4,936.7,0.0,1795691865.422700,9.39,51,0,0.000
2979,27319,74,27029860,320692,7.3,1700.2,0.0,1795691870.521795,17.08,51,7,0.485
2984,27319,82,30879324,320692,7.5,1618.1,0.0,1795691875.619727,15.90,51,3,0.215
2989,27319,86,29396512,320692,5.5,1215.1,0.0,1795691880.716937,12.27,51,0,0.000
2994,27319,100,30055772,320692,7.0,1578.8,0.0,1795691885.815709,15.84,51,2,0.088
2999,27319,97,28890424,320692,5.6,1212.2,0.0,1795691890.922311,12.33,51,0,0.000
3005,27319,96,28216792,320692,7.5,1648.3,0.0,1795691896.025928,16.40,51,0,0.000
3010,27319,47,27855796,320692,6.2,1366.8,0.0,1795691901.125403,13.81,51,0,0.000
3015,27319,88,26158108,320692,4.6,1002.9,0.0,1795691906.225445,9.99,51,0,0.000
3020,27319,88,31219488,320692,6.5,1386.3,0.0,1795691911.333886,13.85,51,1,0.151
3025,27319,78,29830548,320692,6.6,1498.6,0.0,1795691916.443595,15.04,51,1,0.359
3030,27319,9,28691804,320692,6.3,1353.4,0.0,1795691921.539478,13.48,51,0,0.000
3035,27319,100,24637492,320692,6.0,1385.7,0.0,1795691926.638657,14.06,51,0,0.000
3040,27319,79,24867052,320692,4.0,804.7,0.0,1795691931.755886,8.02,51,0,0.000
3045,27319,82,24237032,320692,4.2,819.4,0.0,1795691936.857590,8.22,51,0,0.000
3050,27319,99,24250344,320692,4.2,797.3,0.0,1795691941.975190,7.96,52,0,0.000
3056,27319,91,24070164,320692,4.2,776.8,0.0,1795691947.083528,7.75,51,0,0.000
3061,27319,81,24261156,320692,4.1,794.5,0.0,1795691952.179534,7.99,51,0,0.000
3066,27319,79,24470600,320692,4.1,877.5,0.0,1795691957.285473,8.63,51,0,0.000
3071,27319,98,24556716,320692,3.9,775.9,0.0,1795691962.391624,7.86,51,0,0.000
3076,27319,98,24275752,320692,3.8,822.2,0.0,1795691967.498233,8.32,51,0,0.000
3081,27319,83,24229476,320692,3.9,756.5,0.0,1795691972.613081,7.57,51,0,0.000
3086,27319,81,24602560,320692,4.1,812.7,0.0,1795691977.716824,7.93,51,0,0.000
3091,27319,30,24624480,320692,3.9,704.1,0.0,1795691982.827079,7.23,51,0,0.000
3096,27319,92,24225280,320692,3.8,811.0,0.0,1795691987.928848,8.04,51,0,0.000
3102,27319,25,23935924,320692,3.8,736.3,0.0,1795691993.034911,7.50,51,0,0.000
3107,27319,92,23711572,320692,3.8,760.5,0.0,1795691998.130806,7.61,51,0,0.000
3112,27319,81,23697396,320692,3.8,736.7,0.0,1795692003.236795,7.36,51,0,0.000
3117,27319,67,23662168,320692,3.5,684.9,0.0,1795692008.338540,6.81,51,0,0.000
3122,27319,92,23904608,320692,3.8,724.3,0.0,1795692013.446719,7.32,51,0,0.000
3127,27319,83,24141188,320692,4.0,723.8,0.0,1795692018.551924,7.21,51,0,0.000
3132,27319,81,23734260,320692,3.6,703.9,0.0,1795692023.650733,7.10,51,0,0.000
3137,27319,88,23843828,320692,3.6,705.5,0.0,1795692028.757536,7.07,51,0,0.000
3142,27319,86,24277352,320692,3.8,745.1,0.0,1795692033.864197,7.46,52,0,0.000
3147,27319,37,23838788,320692,3.4,652.8,0.0,1795692038.970789,6.53,51,0,0.000
3153,27319,98,23964732,320692,3.6,748.6,0.0,1795692044.075258,7.49,51,0,0.000
3158,27319,86,23680180,320692,3.3,647.2,0.0,1795692049.182039,6.35,51,0,0.000
3163,27319,100,23865012,320692,3.9,695.7,0.0,1795692054.283650,7.09,51,0,0.000
3168,27319,88,23164876,320692,3.4,682.1,0.0,1795692059.384044,6.87,51,0,0.000
3173,27319,87,23593008,320692,3.3,693.7,0.0,1795692064.489265,6.91,51,0,0.000
3178,27319,98,23410720,320692,3.8,742.4,0.0,1795692069.591866,7.46,51,0,0.000
3183,27319,89,23981124,320692,3.8,769.4,0.0,1795692074.699174,7.74,51,0,0.000
3188,27319,46,24074996,320692,3.2,641.1,0.0,1795692079.804807,6.36,51,0,0.000
3193,27319,91,23886704,320692,3.8,753.9,0.0,1795692084.902283,7.60,51,0,0.000
3199,27319,89,23538244,320692,3.9,706.1,0.0,1795692090.016512,7.08,51,0,0.000
3204,27319,98,23754344,320692,3.8,705.9,0.0,1795692095.111598,7.10,51,0,0.000
3209,27319,98,23980340,320692,3.8,683.1,0.0,1795692100.213205,6.73,51,0,0.000
3214,27319,73,24141852,320692,3.3,690.0,0.0,1795692105.315373,7.02,51,0,0.000
3219,27319,78,24035220,320692,3.7,693.5,0.0,1795692110.420220,6.76,51,0,0.000
3224,27319,98,23610456,320692,3.5,669.2,0.0,1795692115.520496,6.90,51,0,0.000
3229,27319,57,23648724,320692,3.4,678.4,0.0,1795692120.632372,6.67,51,0,0.000
3234,27319,76,23773768,320692,4.0,742.8,0.0,1795692125.733404,7.59,51,0,0.000
3239,27319,87,24193612,320692,3.8,686.7,0.0,1795692130.837826,6.87,51,0,0.000
3244,27319,98,27576892,320692,5.7,1252.5,0.0,1795692135.946835,12.49,51,0,0.000
3250,27319,63,30179728,320692,6.1,1346.2,0.0,1795692141.047600,13.25,51,0,0.000
3255,27319,67,26602332,320692,6.5,1427.0,0.0,1795692146.140299,14.60,51,1,0.053
3260,27319,57,26889892,320692,6.3,1402.6,0.0,1795692151.236006,14.10,51,0,0.000
3265,27319,89,25893988,320692,4.7,1027.6,0.0,1795692156.341735,10.14,51,0,0.000
3270,27319,98,26741200,320692,5.5,1131.8,0.0,1795692161.443910,11.34,51,0,0.000
3275,27319,99,25687072,320692,5.0,1043.8,0.0,1795692166.539944,10.49,51,0,0.000
3280,27319,95,25840076,320692,5.3,1101.2,0.0,1795692171.644031,10.91,51,1,0.018
3285,27319,90,26836588,320692,5.0,1064.6,0.0,1795692176.749569,10.62,51,0,0.000
3290,27319,92,25194880,320692,4.6,980.8,0.0,1795692181.848057,9.88,51,0,0.000
3295,27319,100,25533840,320692,5.3,1146.4,0.0,1795692186.952248,11.56,51,0,0.000
3301,27319,80,25997600,320692,5.3,1125.9,0.0,1795692192.053021,11.37,51,0,0.000
3306,27319,93,26379424,320692,4.9,1028.7,0.0,1795692197.154597,10.26,51,0,0.000
3311,27319,50,26060176,320692,5.1,1073.9,0.0,1795692202.257676,10.77,51,0,0.000
3316,27319,52,25835756,320692,4.8,1013.0,0.0,1795692207.350750,10.15,51,0,0.000
3321,27319,95,25848348,320692,5.1,1089.2,0.0,1795692212.453030,10.77,51,0,0.000
3326,27319,33,25952476,320692,4.7,1065.2,0.0,1795692217.551729,10.74,51,0,0.000
3331,27319,35,26094752,320692,5.1,1100.4,0.0,1795692222.649053,10.90,51,0,0.000
3336,27319,98,26046140,320692,5.2,1070.3,0.0,1795692227.750182,10.86,51,0,0.000
3341,27319,74,26836576,320692,5.1,1047.7,0.0,1795692232.856570,10.48,51,0,0.000
3346,27319,82,26135804,320692,5.1,1083.1,0.0,1795692237.952341,10.79,51,0,0.000
3352,27319,89,24967068,320692,4.7,976.2,0.0,1795692243.051436,9.63,51,0,0.000
3357,27319,89,26318716,320692,5.5,1131.8,0.0,1795692248.155898,11.35,51,0,0.000
3362,27319,87,26066608,320692,4.5,930.5,0.0,1795692253.255018,9.43,51,0,0.000
3367,27319,95,25936600,320692,5.2,1157.2,0.0,1795692258.359063,11.63,51,0,0.000
3372,27319,78,25827292,320692,4.9,1006.3,0.0,1795692263.460025,10.09,51,0,0.000
3377,27319,75,26807988,320692,5.4,1098.2,0.0,1795692268.556283,10.89,51,0,0.000
3382,27319,98,25993332,320692,4.7,1021.2,0.0,1795692273.654620,10.18,51,0,0.000
3387,27319,100,25610816,320692,4.9,1037.6,0.0,1795692278.761879,10.45,51,0,0.000
3392,27319,96,26010204,320692,5.3,1104.3,0.0,1795692283.866889,11.06,52,0,0.000
3397,27319,39,25271940,320692,4.9,1052.3,0.2,1795692288.969522,10.50,51,0,0.000
3403,27319,99,26286856,320692,4.9,1009.0,0.0,1795692294.074545,10.26,51,0,0.000
3408,27319,73,26493856,320692,5.1,1012.8,0.0,1795692299.181882,10.00,51,0,0.000
3413,27319,92,26459972,320692,5.2,1012.0,0.0,1795692304.283435,10.18,51,0,0.000
3418,27319,87,25968716,320692,5.1,1063.7,0.0,1795692309.390248,10.75,51,0,0.000
3423,27319,82,25824608,320692,4.8,1045.7,0.0,1795692314.496327,10.37,51,0,0.000
3428,27319,96,25461616,320692,4.9,1045.9,0.0,1795692319.611660,10.50,51,0,0.000
3433,27319,44,26173816,320692,5.5,1114.9,0.0,1795692324.715712,11.18,51,0,0.000
3438,27319,85,26285636,320692,5.0,1098.6,0.0,1795692329.814939,10.89,51,0,0.000
3443,27319,46,25253532,320692,4.3,942.6,0.0,1795692334.915514,9.59,51,0,0.000
3449,27319,45,25266716,320692,5.1,1058.9,0.0,1795692340.010311,10.63,51,0,0.000
3454,27319,94,27049580,320692,5.2,1117.5,0.0,1795692345.112379,11.10,51,0,0.000
3459,27319,91,25951236,320692,4.8,1014.7,0.0,1795692350.210946,10.04,51,0,0.000
3464,27319,95,25741596,320692,5.0,1048.0,0.0,1795692355.314363,10.74,51,0,0.000
3469,27319,57,26740032,320692,5.0,1083.9,0.0,1795692360.421432,10.82,51,0,0.000
3474,27319,88,25829432,320692,4.9,1044.8,0.0,1795692365.521343,10.43,51,0,0.000
3479,27319,80,26078960,320692,5.0,1082.5,0.0,1795692370.623246,10.84,51,0,0.000
3484,27319,46,26427716,320692,5.1,1035.2,0.0,1795692375.721815,10.36,51,0,0.000
3489,27319,81,25546540,320692,4.5,959.5,0.0,1795692380.821876,9.61,51,0,0.000
3494,27319,98,25681508,320692,5.2,1111.2,0.0,1795692385.930504,11.15,51,0,0.000
3500,27319,65,25565188,320692,4.3,935.3,0.0,1795692391.041459,9.31,51,0,0.000
3505,27319,98,25894836,320692,5.1,1121.7,0.0,1795692396.138628,11.15,51,0,0.000
3510,27319,99,24876796,320692,4.9,1023.7,0.0,1795692401.238898,10.40,51,0,0.000
3515,27319,92,25527452,320692,4.9,1050.6,0.0,1795692406.341486,10.53,51,0,0.000
3520,27319,80,26731496,320692,5.4,1120.3,0.0,1795692411.444873,11.16,51,0,0.000
3525,27319,32,26194344,320692,5.1,1052.1,0.0,1795692416.535096,10.33,51,0,0.000
3530,27319,90,26878332,320692,4.8,997.4,0.0,1795692421.636506,10.16,51,0,0.000
3535,27319,36,25476936,320692,4.9,1056.3,0.0,1795692426.738587,10.32,51,0,0.000
3540,27319,38,25865528,320692,4.6,1018.3,0.0,1795692431.842092,10.48,51,0,0.000
3545,27319,92,25295840,320692,4.8,999.2,0.0,1795692436.940642,9.95,51,0,0.000
3551,27319,40,26616952,320692,5.6,1184.3,0.0,1795692442.045394,11.84,51,0,0.000
3556,27319,88,25453084,320692,5.1,1076.2,0.0,1795692447.147311,10.89,51,0,0.000
3561,27319,84,26478820,320692,5.1,1086.2,0.0,1795692452.250221,10.66,51,0,0.000
3566,27319,32,25910352,320692,4.5,963.7,0.0,1795692457.356256,9.78,51,0,0.000
3571,27319,99,25556220,320692,5.3,1143.0,0.0,1795692462.456573,11.30,51,0,0.000
3576,27319,99,25343332,320692,5.0,1102.0,0.0,1795692467.556809,11.21,51,0,0.000
3581,27319,89,26435764,320692,5.2,1059.2,0.0,1795692472.660657,10.61,51,0,0.000
3586,27319,94,26068040,320692,5.0,1050.1,0.0,1795692477.769850,10.44,52,0,0.000
3591,27319,57,26078072,320692,5.2,1073.1,0.0,1795692482.870567,10.72,51,0,0.000
3596,27319,98,25263580,320692,4.4,975.9,0.0,1795692487.975229,9.84,51,0,0.000
3602,27319,98,25590288,320692,5.2,1091.2,0.0,1795692493.083872,10.84,51,0,0.000
3607,27319,55,26428060,320692,5.0,1033.1,0.0,1795692498.195330,10.50,51,0,0.000
3612,27319,87,25608028,320692,5.3,1083.3,0.0,1795692503.297057,10.82,51,0,0.000
3617,27319,49,25867672,320692,4.8,1066.0,0.0,1795692508.398290,10.64,51,0,0.000
3622,27319,81,25454620,320692,5.2,1099.0,0.0,1795692513.501064,11.02,51,0,0.000
3627,27319,82,25835308,320692,5.1,1009.4,0.0,1795692518.603684,10.02,51,0,0.000
3632,27319,92,26307680,320692,5.0,1042.5,0.0,1795692523.706901,10.55,51,0,0.000
3637,27319,98,25918476,320692,4.7,1027.1,0.0,1795692528.815636,10.15,51,0,0.000
3642,27319,29,26138936,320692,5.4,1095.5,0.0,1795692533.912407,11.01,51,0,0.000
3648,27319,32,26201748,320692,4.8,1027.1,0.0,1795692539.015897,10.36,51,0,0.000
3653,27319,96,25561596,320692,4.8,1050.3,0.0,1795692544.114247,10.46,51,0,0.000
3658,27319,91,26537792,320692,4.8,992.9,0.0,1795692549.216938,10.03,51,0,0.000
3663,27319,82,25667136,320692,5.1,1037.9,0.0,1795692554.321109,10.16,51,0,0.000
3668,27319,95,26295960,320692,5.0,1100.8,0.0,1795692559.424507,11.24,51,0,0.000
3673,27319,85,26394344,320692,5.1,1087.0,0.0,1795692564.528461,10.77,51,0,0.000
3678,27319,87,26390152,320692,4.8,1053.8,0.0,1795692569.624769,10.60,51,0,0.000
3683,27319,37,26066948,320692,4.6,996.5,0.0,1795692574.723569,9.94,51,0,0.000
3688,27319,73,26034984,320692,5.0,1031.2,0.0,1795692579.826549,10.42,51,0,0.000
3693,27319,98,25057068,320692,4.7,1013.0,0.0,1795692584.929548,10.06,51,0,0.000
3699,27319,83,26325356,320692,5.7,1188.4,0.0,1795692590.027899,11.87,51,0,0.000
3704,27319,79,27060656,320692,5.0,993.5,0.0,1795692595.128411,9.95,51,0,0.000
3709,27319,50,26196264,320692,4.9,1003.5,0.0,1795692600.225259,10.19,51,0,0.000
3714,27319,98,25278976,320692,4.9,1048.0,0.0,1795692605.327602,10.23,51,0,0.000
3719,27319,98,25599256,320692,5.1,1068.0,0.0,1795692610.431013,10.91,51,0,0.000
3724,27319,100,26183812,320692,5.3,1136.5,0.0,1795692615.539134,11.38,51,0,0.000
3729,27319,90,26307880,320692,4.6,1001.6,0.0,1795692620.644210,9.89,51,0,0.000
3734,27319,22,25476724,320692,4.9,988.8,0.0,1795692625.745871,9.98,51,0,0.000
3739,27319,88,26273556,320692,5.7,1170.1,0.0,1795692630.855614,11.69,51,0,0.000
3744,27319,67,27010496,320692,4.4,929.7,0.0,1795692635.971656,9.19,52,0,0.000
3750,27319,81,25475228,320692,4.9,1078.8,0.0,1795692641.072406,11.04,51,0,0.000
3755,27319,84,25361428,320692,5.2,1061.7,0.0,1795692646.178485,10.33,51,0,0.000
3760,27319,43,26198268,320692,4.8,1019.6,0.0,1795692651.278938,10.37,51,0,0.000
3765,27319,95,26455484,320692,5.2,1021.8,0.0,1795692656.374806,10.25,51,0,0.000
3770,27319,83,26854960,320692,4.9,1020.8,0.0,1795692661.478402,10.20,51,0,0.000
3775,27319,59,25449812,320692,4.9,1022.2,0.0,1795692666.580734,10.26,51,0,0.000
3780,27319,100,25075224,320692,4.9,1059.0,0.0,1795692671.686334,10.56,51,0,0.000
3785,27319,89,24402832,320692,4.7,966.5,0.0,1795692676.789558,9.77,51,0,0.000
3790,27319,75,25618264,320692,5.3,1152.5,0.0,1795692681.902344,11.57,51,0,0.000
3796,27319,97,27386920,320692,5.2,1089.8,0.0,1795692687.003127,10.82,51,0,0.000
3801,27319,90,26070944,320692,4.5,879.4,0.0,1795692692.106475,8.74,51,0,0.000
3806,27319,41,25368148,320692,4.7,1022.2,0.0,1795692697.207587,10.23,51,0,0.000
3811,27319,82,25250536,320692,4.8,1055.0,0.0,1795692702.304660,10.49,51,0,0.000
3816,27319,84,26222564,320692,5.4,1151.5,0.0,1795692707.403046,11.61,51,0,0.000
3821,27319,35,26843192,320692,5.3,1102.4,0.0,1795692712.500646,11.05,51,0,0.000
3826,27319,75,25452644,320692,5.0,1038.4,0.0,1795692717.598315,10.31,51,0,0.000
3831,27319,43,26138396,320692,5.0,1023.1,0.0,1795692722.699541,10.42,51,0,0.000
3836,27319,93,25891092,320692,5.2,1063.5,0.0,1795692727.801266,10.62,51,0,0.000
3841,27319,69,25048840,320692,4.7,971.9,0.0,1795692732.898057,9.79,51,0,0.000
3846,27319,95,25849052,320692,5.3,1184.8,0.0,1795692737.994446,11.86,51,0,0.000
3852,27319,36,25947404,320692,4.8,1004.3,0.0,1795692743.090599,10.08,51,0,0.000
3857,27319,26,27099032,320692,5.6,1141.6,0.0,1795692748.193775,11.42,51,0,0.000
3862,27319,24,25922612,320692,4.6,980.4,0.0,1795692753.296331,9.80,51,0,0.000
3867,27319,90,25608236,320692,4.9,1049.9,0.0,1795692758.400648,10.42,51,0,0.000
3872,27319,89,26091588,320692,5.5,1121.0,0.0,1795692763.499262,11.29,51,0,0.000
3877,27319,87,26553504,320692,5.1,1102.2,0.0,1795692768.604030,10.97,51,0,0.000
3882,27319,95,26411500,320692,4.6,923.3,0.0,1795692773.711371,9.24,51,0,0.000
3887,27319,94,24947244,320692,5.1,1082.7,0.0,1795692778.819276,10.69,51,0,0.000
3892,27319,79,26222332,320692,5.1,1066.3,0.0,1795692783.929812,10.88,51,0,0.000
3898,27319,81,26028388,320692,4.9,986.7,0.0,1795692789.035045,9.91,51,0,0.000
3903,27319,92,27275656,320692,4.7,1004.1,0.0,1795692794.140380,9.87,51,0,0.000
3908,27319,100,25398728,320692,5.0,1003.7,0.0,1795692799.244731,10.14,51,0,0.000
3913,27319,80,25522984,320692,4.9,1024.8,0.0,1795692804.347121,10.37,51,0,0.000
3918,27319,100,25961332,320692,4.7,1010.8,0.0,1795692809.447329,10.10,51,0,0.000
3923,27319,81,26644244,320692,5.0,1086.4,0.0,1795692814.553883,10.82,51,0,0.000
3928,27319,77,26995352,320692,5.2,1055.6,0.0,1795692819.652430,10.38,51,0,0.000
3933,27319,85,25544172,320692,4.7,983.5,0.0,1795692824.751707,10.10,51,0,0.000
3938,27319,19,25379736,320692,4.9,1030.8,0.0,1795692829.856333,10.09,51,0,0.000
3943,27319,95,27379436,320692,5.3,1139.5,0.0,1795692834.958471,11.44,51,0,0.000
3949,27319,78,25465208,320692,4.1,820.0,0.0,1795692840.064323,8.26,51,0,0.000
3954,27319,77,25292860,320692,5.1,1108.4,0.0,1795692845.164441,11.19,51,0,0.000
3959,27319,90,26250944,320692,5.4,1179.8,0.0,1795692850.263249,11.82,51,0,0.000
3964,27319,94,27664240,320692,4.7,1014.1,0.0,1795692855.364418,10.02,51,0,0.000
3969,27319,70,26464284,320692,4.4,932.2,0.0,1795692860.465830,9.41,52,0,0.000
3974,27319,92,25463316,320692,5.1,1075.0,0.0,1795692865.567147,10.82,51,0,0.000
3979,27319,90,25726448,320692,5.2,1113.2,0.2,1795692870.665810,11.15,51,0,0.000
3984,27319,80,26160128,320692,5.0,1080.2,0.0,1795692875.776911,10.72,51,0,0.000
3989,27319,85,25873788,320692,4.7,1004.7,0.0,1795692880.875137,10.03,51,0,0.000
3994,27319,81,26063292,320692,5.0,1058.7,0.0,1795692885.989368,10.64,51,0,0.000
4000,27319,100,26508288,320692,5.2,1148.4,0.0,1795692891.088402,11.60,51,0,0.000
4005,27319,65,25781532,320692,5.0,1075.3,0.0,1795692896.199730,10.75,51,0,0.000
4010,27319,86,26314136,320692,5.3,1116.3,0.0,1795692901.304635,11.16,51,0,0.000
4015,27319,22,26457768,320692,5.5,1110.0,0.0,1795692906.409505,10.76,51,0,0.000
4020,27319,93,27087068,320692,4.7,1060.0,0.0,1795692911.515329,10.93,51,0,0.000
4025,27319,83,25992320,320692,5.1,1103.3,0.0,1795692916.621732,11.02,51,0,0.000
4030,27319,36,25574324,320692,5.2,1113.4,0.0,1795692921.720528,11.14,51,0,0.000
4035,27319,100,26274180,320692,5.1,1110.2,0.0,1795692926.822382,11.18,51,0,0.000
4040,27319,98,25981500,320692,5.0,1085.3,0.0,1795692931.926092,10.76,51,0,0.000
4046,27319,94,26101216,320692,5.5,1159.8,0.0,1795692937.033465,11.72,51,0,0.000
4051,27319,98,26279792,320692,5.1,1064.7,0.0,1795692942.139718,10.47,51,0,0.000
4056,27319,72,26401704,320692,5.3,1133.2,0.0,1795692947.244097,11.53,51,0,0.000
4061,27319,88,26825740,320692,5.4,1168.6,0.0,1795692952.343202,11.50,51,0,0.000
4066,27319,89,26284724,320692,5.0,1043.5,0.0,1795692957.450165,10.50,51,0,0.000
4071,27319,97,25711452,320692,5.2,1143.4,0.0,1795692962.550438,11.59,51,0,0.000
4076,27319,84,26575860,320692,5.3,1168.8,0.0,1795692967.649386,11.65,51,0,0.000
4081,27319,44,26001936,320692,5.1,1039.1,0.0,1795692972.750244,10.27,51,0,0.000
4086,27319,100,27126556,320692,5.5,1170.5,0.0,1795692977.847882,11.71,51,0,0.000
4091,27319,98,26885836,320692,4.9,1038.3,0.0,1795692982.944194,10.54,51,0,0.000
4097,27319,74,25631248,320692,5.2,1118.1,0.0,1795692988.043918,10.90,51,0,0.000
4102,27319,91,26113568,320692,5.7,1146.5,0.0,1795692993.149784,11.78,51,0,0.000
4107,27319,76,27109680,320692,5.3,1100.4,0.0,1795692998.253322,10.99,51,0,0.000
4112,27319,91,26349564,320692,5.0,1055.3,0.0,1795693003.351304,10.55,51,0,0.000
4117,27319,91,26692536,320692,4.9,1030.5,0.0,1795693008.474562,10.32,52,0,0.000
4122,27319,80,25965928,320692,5.4,1116.7,0.0,1795693013.581710,10.92,51,0,0.000
4127,27319,89,26215712,320692,5.2,1092.7,0.0,1795693018.680826,11.19,51,0,0.000
4132,27319,84,27072000,320692,5.2,1128.5,0.0,1795693023.784913,11.12,51,0,0.000
4137,27319,100,26484352,320692,4.7,1014.3,0.0,1795693028.884494,10.18,51,0,0.000
4142,27319,100,25603224,320692,5.2,1115.1,0.0,1795693033.988519,11.40,51,0,0.000
4148,27319,59,27256068,320692,5.2,1102.2,0.0,1795693039.104057,10.86,51,0,0.000
4153,27319,86,26321312,320692,4.8,978.6,0.0,1795693044.203236,9.86,51,0,0.000
4158,27319,98,24382024,320692,4.7,980.2,0.0,1795693049.303366,9.86,51,0,0.000
4163,27319,86,26445848,320692,5.8,1232.0,0.0,1795693054.408450,12.38,51,0,0.000
4168,27319,87,26920100,320692,5.3,1088.4,0.0,1795693059.509604,10.72,51,0,0.000
4173,27319,74,26896656,320692,4.7,1025.1,0.0,1795693064.609387,10.19,51,0,0.000
4178,27319,86,26016604,320692,5.2,1090.6,0.0,1795693069.706217,10.98,51,0,0.000
4183,27319,76,26475416,320692,5.5,1162.0,0.0,1795693074.808652,11.72,51,0,0.000
4188,27319,96,26870944,320692,5.6,1077.6,0.0,1795693079.911617,10.69,51,0,0.000
4194,27319,57,26282360,320692,4.6,994.9,0.0,1795693085.011244,10.11,51,0,0.000
4199,27319,83,25762696,320692,5.6,1224.0,0.0,1795693090.110692,12.28,51,0,0.000
4204,27319,84,26370468,320692,5.0,1077.8,0.0,1795693095.213170,10.62,51,0,0.000
4209,27319,42,26573792,320692,5.1,1089.4,0.0,1795693100.317817,11.02,51,0,0.000
4214,27319,99,26117152,320692,4.9,1004.9,0.0,1795693105.419717,10.07,51,0,0.000
4219,27319,92,26015860,320692,5.3,1128.5,0.0,1795693110.523111,11.07,51,0,0.000
4224,27319,87,26485432,320692,5.4,1100.0,0.0,1795693115.619914,11.10,51,0,0.000
4229,27319,24,26508668,320692,5.2,1101.4,0.0,1795693120.723030,10.97,51,0,0.000
4234,27319,85,25636756,320692,5.3,1093.5,0.0,1795693125.822696,11.12,51,0,0.000
4239,27319,36,26396936,320692,5.0,1074.7,0.0,1795693130.924936,10.55,51,0,0.000
4245,27319,72,26209428,320692,5.0,1041.5,0.0,1795693136.024295,10.63,51,0,0.000
4250,27319,80,26613832,320692,5.0,1043.2,0.0,1795693141.122277,10.46,51,0,0.000
4255,27319,93,25203836,320692,5.1,1059.7,0.0,1795693146.222623,10.62,51,0,0.000
4260,27319,80,26833964,320692,5.7,1188.6,0.0,1795693151.325239,11.81,51,0,0.000
4265,27319,82,27008012,320692,5.2,1068.2,0.0,1795693156.426255,10.74,51,0,0.000
4270,27319,82,26040616,320692,5.1,1094.9,0.0,1795693161.524719,10.93,51,0,0.000
4275,27319,42,26301312,320692,5.4,1141.1,0.0,1795693166.623915,11.44,51,0,0.000
4280,27319,96,26893176,320692,5.3,1131.4,0.0,1795693171.722284,11.26,51,0,0.000
4285,27319,97,26838448,320692,4.9,1062.1,0.0,1795693176.828720,10.66,51,0,0.000
4290,27319,89,25120372,320692,4.7,1009.6,0.0,1795693181.930431,10.13,51,0,0.000
4296,27319,89,25703036,320692,5.6,1158.9,0.0,1795693187.034340,11.62,51,0,0.000
4301,27319,99,26444760,320692,5.0,1076.5,0.0,1795693192.137285,10.81,51,0,0.000
4306,27319,86,27234388,320692,5.6,1196.5,0.0,1795693197.243045,11.71,51,0,0.000
4311,27319,100,26423880,320692,5.0,1026.7,0.0,1795693202.339408,10.41,51,0,0.000
4316,27319,99,25670980,320692,5.3,1087.8,0.0,1795693207.441397,10.89,51,0,0.000
4321,27319,99,26305532,320692,5.7,1207.5,0.0,1795693212.548791,12.18,51,0,0.000
4326,27319,46,26448720,320692,5.2,1099.2,0.0,1795693217.657201,11.01,51,0,0.000
4331,27319,92,24816428,320692,4.8,947.6,0.0,1795693222.757400,9.49,51,0,0.000
4336,27319,96,26656956,320692,5.6,1191.9,0.0,1795693227.864424,11.93,51,0,0.000
4341,27319,60,26687136,320692,4.7,1034.0,0.0,1795693232.970368,10.18,52,0,0.000
4347,27319,100,26690344,320692,4.8,1088.0,0.0,1795693238.069405,11.06,51,0,0.000
4352,27319,80,26396736,320692,5.1,1068.8,0.0,1795693243.174428,10.49,51,0,0.000
4357,27319,100,26027936,320692,5.2,1099.0,0.0,1795693248.275321,11.18,51,0,0.000
4362,27319,78,26245320,320692,5.4,1111.2,0.0,1795693253.379519,11.06,51,0,0.000
4367,27319,97,26331712,320692,5.0,1098.4,0.0,1795693258.483888,11.04,51,0,0.000
4372,27319,32,26214408,320692,5.1,1065.2,0.0,1795693263.589663,10.62,51,0,0.000
4377,27319,87,26966780,320692,4.9,1079.4,0.0,1795693268.691526,10.60,51,0,0.000
4382,27319,92,25598796,320692,5.1,1104.1,0.0,1795693273.790617,11.10,51,0,0.000
4387,27319,92,26977988,320692,5.2,1127.1,0.0,1795693278.922560,11.34,51,0,0.000
4393,27319,78,26148020,320692,4.8,1027.1,0.0,1795693284.021735,10.28,51,0,0.000
4398,27319,91,25913684,320692,5.3,1080.9,0.0,1795693289.123630,10.92,51,0,0.000
4403,27319,99,26554472,320692,5.3,1112.4,0.0,1795693294.228600,11.02,51,0,0.000
4408,27319,77,26724228,320692,4.9,1059.1,0.0,1795693299.325611,10.72,51,0,0.000
4413,27319,80,26582500,320692,5.2,1114.1,0.0,1795693304.419824,11.18,51,0,0.000
4418,27319,74,26034804,320692,4.7,1013.6,0.0,1795693309.522616,10.15,51,0,0.000
4423,27319,84,26017256,320692,5.3,1152.0,0.0,1795693314.625105,11.40,51,0,0.000
4428,27319,73,26330828,320692,4.7,1007.9,0.0,1795693319.736129,10.19,51,0,0.000
4433,27319,68,25328264,320692,5.4,1144.6,0.0,1795693324.838263,11.45,51,0,0.000
4438,27319,100,26024552,320692,5.6,1147.0,0.0,1795693329.938611,11.46,51,0,0.000
4444,27319,100,26810524,320692,5.1,1137.7,0.0,1795693335.039754,11.22,51,0,0.000
4449,27319,97,26534640,320692,5.4,1092.7,0.0,1795693340.146309,11.05,51,1,0.011
4454,27319,46,26549612,320692,5.3,1137.3,0.0,1795693345.243607,11.21,51,0,0.000
4459,27319,97,25660488,320692,4.8,1007.5,0.0,1795693350.340109,10.34,51,0,0.000
4464,27319,81,26017380,320692,5.4,1188.2,0.0,1795693355.448434,11.59,51,0,0.000
4469,27319,78,25629376,320692,4.8,964.7,0.0,1795693360.553536,9.86,51,0,0.000
4474,27319,84,26401800,320692,5.6,1193.3,0.0,1795693365.660683,12.00,51,0,0.000
4479,27319,100,26635980,320692,5.1,1119.4,0.0,1795693370.767535,11.07,52,0,0.000
4484,27319,99,26447100,320692,5.0,1089.4,0.0,1795693375.868546,10.89,51,0,0.000
4489,27319,30,26078912,320692,4.9,1055.8,0.0,1795693380.974265,10.61,51,0,0.000
4495,27319,97,25912456,320692,5.3,1135.2,0.0,1795693386.077656,11.40,51,0,0.000
4500,27319,52,26942708,320692,5.4,1194.9,0.0,1795693391.181196,11.96,51,0,0.000
4505,27319,93,26862580,320692,4.5,959.3,0.0,1795693396.281468,9.48,51,0,0.000
4510,27319,97,26369796,320692,5.7,1202.6,0.0,1795693401.383324,12.02,51,1,0.023
4515,27319,89,28112604,320692,5.9,1256.6,0.0,1795693406.479528,12.59,51,0,0.000
4520,27319,74,28707356,320692,5.6,1264.8,0.0,1795693411.585768,12.70,51,0,0.000
4525,27319,50,28814656,320692,6.1,1315.5,0.0,1795693416.679204,13.16,51,0,0.000
4530,27319,100,27440640,320692,5.8,1297.4,0.0,1795693421.780733,13.08,51,0,0.000
4535,27319,96,27795396,320692,5.9,1323.7,0.0,1795693426.885784,13.04,51,0,0.000
4540,27319,81,27620788,320692,6.3,1319.1,0.0,1795693431.991479,13.38,51,0,0.000
4546,27319,97,28694060,320692,6.1,1379.0,0.0,1795693437.097929,13.75,51,0,0.000
4551,27319,80,28027356,320692,5.8,1261.7,0.0,1795693442.200140,12.49,51,0,0.000
4556,27319,89,27224396,320692,5.6,1235.2,0.0,1795693447.299429,12.37,51,1,0.009
4561,27319,80,28440476,320692,6.1,1372.3,0.0,1795693452.401460,13.62,51,0,0.000
4566,27319,58,28600076,320692,5.8,1301.4,0.0,1795693457.498506,13.06,51,0,0.000
4571,27319,85,27736004,320692,5.8,1239.3,0.0,1795693462.600084,12.61,51,0,0.000
4576,27319,83,27928044,320692,6.1,1313.0,0.0,1795693467.701675,13.13,51,0,0.000
4581,27319,82,27355628,320692,5.9,1281.7,0.0,1795693472.802176,12.84,51,0,0.000
4586,27319,98,28113908,320692,6.3,1399.2,0.0,1795693477.905550,14.00,51,0,0.000
4592,27319,96,26006472,320692,5.7,1212.6,0.0,1795693483.003419,11.97,51,0,0.000
4597,27319,83,28650260,320692,6.3,1392.7,0.2,1795693488.103483,14.07,51,0,0.000
4602,27319,64,28882720,320692,5.3,1132.6,0.0,1795693493.199426,10.98,51,0,0.000
4607,27319,82,28103208,320692,6.3,1401.8,0.0,1795693498.302805,14.40,51,0,0.000
4612,27319,98,27117200,320692,6.0,1213.2,0.0,1795693503.400189,12.12,51,0,0.000
4617,27319,92,26648884,320692,6.0,1362.5,0.0,1795693508.502311,13.63,51,1,0.027
4622,27319,68,28652784,320692,6.7,1453.5,0.0,1795693513.604588,14.59,51,0,0.000
4627,27319,53,28648128,320692,5.6,1238.9,0.0,1795693518.706723,12.34,51,0,0.000
4632,27319,56,27925568,320692,5.9,1282.9,0.0,1795693523.807845,12.78,51,0,0.000
4637,27319,82,27078256,320692,6.3,1329.1,0.0,1795693528.904701,13.39,51,0,0.000
4643,27319,96,27792676,320692,6.2,1375.4,0.0,1795693534.011024,13.73,51,0,0.000
4648,27319,82,28256316,320692,6.3,1324.9,0.0,1795693539.115137,13.20,51,0,0.000
4653,27319,91,27383716,320692,5.6,1248.8,0.0,1795693544.224321,12.55,51,0,0.000
4658,27319,89,27876176,320692,6.3,1390.8,0.0,1795693549.338384,13.93,51,0,0.000
4663,27319,12,27814044,320692,5.9,1291.7,0.0,1795693554.440304,12.69,51,0,0.000
4668,27319,25,27577756,320692,6.4,1330.1,0.0,1795693559.535945,13.56,51,0,0.000
4673,27319,98,26438232,320692,5.7,1258.6,0.0,1795693564.663193,12.61,51,0,0.000
4678,27319,83,27982756,320692,6.5,1421.2,0.0,1795693569.769913,14.01,52,0,0.000
4683,27319,66,28043664,320692,5.9,1208.1,0.0,1795693574.868498,12.14,51,0,0.000
4688,27319,81,28274744,320692,5.9,1318.3,0.0,1795693579.968448,13.23,51,0,0.000
4694,27319,100,28258836,320692,5.5,1258.0,0.0,1795693585.076438,12.61,51,0,0.000
4699,27319,95,27713232,320692,6.4,1419.8,0.0,1795693590.174111,14.22,51,0,0.000
4704,27319,61,28111416,320692,5.9,1299.8,0.0,1795693595.273400,12.74,51,0,0.000
4709,27319,94,28275824,320692,6.1,1393.7,0.0,1795693600.374303,14.10,51,1,0.029
4714,27319,56,27821076,320692,5.7,1235.9,0.0,1795693605.475060,12.37,51,0,0.000
4719,27319,77,28840416,320692,6.4,1382.9,0.0,1795693610.581749,13.95,51,1,0.143
4724,27319,89,27939400,320692,5.6,1214.9,0.0,1795693615.681838,12.05,51,1,0.190
4729,27319,92,27870680,320692,6.3,1390.0,0.0,1795693620.783441,13.88,51,0,0.000
4734,27319,80,27048332,320692,6.0,1295.7,0.0,1795693625.885536,13.14,51,0,0.000
4739,27319,90,27103648,320692,6.4,1405.5,0.0,1795693630.987392,14.09,51,0,0.000
4745,27319,100,27060004,320692,6.1,1355.1,0.0,1795693636.110728,13.57,51,0,0.000
4750,27319,95,28635692,320692,6.2,1367.5,0.0,1795693641.217247,13.66,51,1,0.128
4755,27319,99,30352584,320692,6.4,1343.5,0.0,1795693646.327221,13.44,51,0,0.000
4760,27319,54,29363080,320692,6.4,1434.6,0.0,1795693651.429914,14.03,51,2,0.421
4765,27319,90,28381628,320692,5.8,1300.6,0.0,1795693656.526443,13.21,51,0,0.000
4770,27319,88,29160076,320692,6.2,1344.9,0.0,1795693661.621363,13.34,51,0,0.000
4775,27319,79,28338784,320692,5.6,1219.8,0.0,1795693666.713411,12.35,51,0,0.000
4780,27319,19,29062428,320692,6.3,1402.8,0.0,1795693671.812020,14.11,51,0,0.000
4785,27319,81,28557484,320692,5.7,1283.7,0.0,1795693676.910230,12.61,51,0,0.000
4791,27319,36,29731780,320692,6.9,1442.3,0.0,1795693682.009267,14.71,51,0,0.000
4796,27319,93,27581136,320692,5.6,1139.7,0.0,1795693687.111339,11.20,51,0,0.000
4801,27319,84,28594172,320692,6.4,1405.9,0.0,1795693692.209608,14.20,51,1,0.090
4806,27319,89,29451164,320692,6.3,1346.1,0.0,1795693697.312535,13.50,51,1,0.006
4811,27319,87,29712436,320692,6.1,1290.4,0.0,1795693702.422370,12.69,51,1,0.044
4816,27319,83,29732092,320692,6.3,1374.3,0.0,1795693707.518930,13.89,51,0,0.000
4821,27319,19,28851604,320692,5.9,1293.1,0.0,1795693712.617404,13.01,51,0,0.000
4826,27319,55,28062060,320692,6.3,1357.4,0.0,1795693717.719749,13.46,51,0,0.000
4831,27319,95,28733116,320692,5.7,1271.5,0.0,1795693722.822882,12.84,51,2,0.499
4836,27319,22,27745740,320692,5.0,1122.4,0.0,1795693727.918664,11.29,51,0,0.000
4842,27319,98,28149736,320692,6.3,1367.8,0.0,1795693733.019199,13.72,51,1,0.280
4847,27319,78,29621928,320692,6.5,1419.6,0.0,1795693738.122781,14.00,51,0,0.000
4852,27319,81,29709836,320692,5.7,1187.6,0.0,1795693743.216299,11.97,51,0,0.000
4857,27319,89,27979736,320692,5.4,1138.0,0.0,1795693748.320550,11.59,51,0,0.000
4862,27319,83,28334512,320692,5.7,1228.7,0.0,1795693753.433482,12.26,51,0,0.000
4867,27319,90,29223164,320692,6.3,1395.9,0.0,1795693758.534298,14.00,51,1,0.004
4872,27319,84,29171940,320692,5.6,1261.3,0.0,1795693763.644040,12.69,51,1,0.024
4877,27319,35,27469600,320692,5.5,1197.4,0.0,1795693768.737871,11.98,51,0,0.000
4882,27319,93,30028352,320692,6.3,1381.1,0.0,1795693773.833300,13.86,51,0,0.000
4887,27319,82,30160140,320692,6.2,1365.4,0.0,1795693778.929172,13.64,51,0,0.000
4893,27319,72,28994996,320692,5.0,1082.7,0.0,1795693784.026647,10.73,51,0,0.000
4898,27319,89,28463000,320692,6.7,1450.7,0.0,1795693789.127900,14.76,51,1,0.266
4903,27319,92,27840604,320692,5.8,1271.1,0.0,1795693794.229140,12.70,51,0,0.000
4908,27319,81,29410860,320692,6.4,1362.7,0.0,1795693799.326920,13.66,51,0,0.000
4913,27319,92,30032792,320692,6.1,1331.6,0.0,1795693804.435539,13.40,51,0,0.000
4918,27319,85,27572304,320692,5.7,1197.2,0.0,1795693809.539107,12.12,51,0,0.000
4923,27319,82,26170628,320692,6.5,1452.3,0.0,1795693814.637067,14.97,51,0,0.000
4928,27319,100,29674940,320692,6.5,1400.8,0.0,1795693819.744218,14.11,51,1,0.077
4933,27319,71,27595508,320692,5.1,1090.4,0.0,1795693824.843431,11.07,51,0,0.000
4938,27319,94,27862312,320692,6.3,1394.3,0.2,1795693829.963356,14.14,51,1,0.424
4944,27319,100,29717096,320692,6.1,1284.1,0.0,1795693835.064839,12.72,51,0,0.000
4949,27319,49,26911344,320692,5.2,1153.8,0.0,1795693840.174839,11.77,52,1,0.287
4954,27319,98,28774936,320692,7.0,1488.4,0.0,1795693845.277395,15.22,51,2,0.530
4959,27319,80,29416116,320692,4.8,966.2,0.0,1795693850.377762,9.81,51,0,0.000
4964,27319,68,27291372,320692,6.6,1405.3,0.0,1795693855.480109,14.36,51,1,0.144
4969,27319,83,28291664,320692,5.8,1195.1,0.0,1795693860.582402,11.94,51,0,0.000
4974,27319,57,28247392,320692,6.0,1283.7,0.0,1795693865.681626,13.08,51,1,0.010
4979,27319,100,28914640,320692,6.6,1396.5,0.0,1795693870.776181,14.20,51,1,0.021
4984,27319,61,29011076,320692,5.6,1186.4,0.0,1795693875.879803,11.99,51,0,0.000
4989,27319,85,28581016,320692,5.8,1248.3,0.0,1795693880.985442,12.71,51,0,0.000
4995,27319,93,28242468,320692,5.9,1252.5,0.0,1795693886.083915,12.80,51,0,0.000
5000,27319,80,26618524,320692,5.7,1230.1,0.0,1795693891.188384,12.31,51,1,0.017
5005,27319,49,29558524,320692,6.6,1477.0,0.0,1795693896.290502,14.98,51,2,0.092
5010,27319,96,29819264,320692,5.0,1029.6,0.0,1795693901.400653,10.49,51,0,0.000
5015,27319,53,27663940,320692,6.0,1262.3,0.0,1795693906.504020,12.84,51,0,0.000
5020,27319,95,28322716,320692,6.5,1437.7,0.0,1795693911.603666,14.25,51,1,0.266
5025,27319,21,28851688,320692,5.8,1280.6,0.0,1795693916.702652,13.24,51,0,0.000
5030,27319,100,28880516,320692,5.9,1236.7,0.0,1795693921.799789,12.45,51,0,0.000
5035,27319,85,28136488,320692,6.4,1314.5,0.0,1795693926.898903,13.57,51,0,0.000
5041,27319,32,29373120,320692,6.4,1367.6,0.0,1795693932.004185,13.70,51,0,0.000
5046,27319,82,26481408,320692,5.5,1175.4,0.0,1795693937.093452,11.95,51,0,0.000
5051,27319,100,29446740,320692,6.5,1408.4,0.0,1795693942.191492,14.17,51,0,0.000
5056,27319,81,29053932,320692,5.7,1184.9,0.0,1795693947.293189,12.17,51,0,0.000
5061,27319,75,27377352,320692,5.4,1191.9,0.0,1795693952.393505,11.96,51,0,0.000
5066,27319,84,28602620,320692,7.0,1522.8,0.0,1795693957.493742,15.29,51,0,0.000
5071,27319,78,29970160,320692,5.4,1029.9,0.0,1795693962.590073,10.77,51,0,0.000
5076,27319,77,25853000,320692,5.6,1240.9,0.0,1795693967.693221,12.55,51,1,0.140
5081,27319,83,29259092,320692,6.8,1435.9,0.0,1795693972.793596,15.14,51,0,0.000
5086,27319,97,31405476,320692,6.4,1313.5,0.0,1795693977.899252,13.62,51,1,0.011
5092,27319,79,34347692,320692,5.7,1245.0,0.0,1795693983.005084,12.34,51,4,1.058
5097,27319,78,32505192,320692,9.6,1042.5,0.0,1795693988.099781,10.53,51,1,0.101
5102,27319,78,32038512,320692,3.3,504.9,0.0,1795693993.202037,5.07,51,0,0.000
5107,27319,0,31860308,320692,1.9,197.1,0.0,1795693998.307745,2.01,51,0,0.000
5112,27319,0,29549356,320692,1.2,100.2,0.0,1795694003.414533,1.03,51,0,0.000
5117,27319,90,32516932,320692,3.3,599.2,0.0,1795694008.526651,5.99,51,0,0.000
5122,27319,99,34554800,320692,3.9,721.5,0.0,1795694013.637763,7.19,51,0,0.000
5127,27319,93,36698024,320692,3.9,758.2,0.0,1795694018.748616,7.57,51,0,0.000
5132,27319,99,38498620,320692,3.6,704.1,0.0,1795694023.851250,7.06,51,0,0.000
5137,27319,37,40476912,320692,3.5,681.7,0.0,1795694028.959081,6.84,51,0,0.000
5143,27319,96,42411624,320692,3.8,716.1,0.0,1795694034.059717,7.13,51,0,0.000
5148,27319,86,44196124,320692,3.9,723.7,0.0,1795694039.164398,7.34,52,0,0.000
5153,27319,73,33389144,320692,3.5,712.3,0.0,1795694044.274198,7.22,51,0,0.000
5158,27319,20,31854932,320692,2.9,520.4,0.0,1795694049.517739,5.17,52,0,0.000
5163,27319,39,31382820,320692,3.1,558.6,0.0,1795694054.622282,5.59,51,0,0.000
5168,27319,31,31366388,320692,3.1,573.1,0.0,1795694059.727751,5.78,51,0,0.000
5173,27319,100,31022864,320692,3.2,546.3,0.0,1795694064.837479,5.49,51,0,0.000
5178,27319,89,30696656,320692,3.5,571.6,0.2,1795694069.961175,5.62,51,0,0.000
5184,27319,86,30456008,320692,3.0,544.0,0.0,1795694075.079598,5.53,52,0,0.000
5189,27319,94,30310844,320692,3.0,604.9,0.0,1795694080.179799,6.09,51,0,0.000
5194,27319,85,30019856,320692,2.8,543.1,0.0,1795694085.296628,5.39,51,0,0.000
5199,27319,40,29694300,320692,2.8,530.6,0.0,1795694090.396255,5.35,51,0,0.000
5204,27319,89,29641384,320692,3.1,578.2,0.0,1795694095.491062,5.65,51,0,0.000
5209,27319,96,29237648,320692,2.8,515.3,0.0,1795694100.592857,5.16,51,0,0.000
5214,27319,88,28886736,320692,3.4,501.0,0.0,1795694105.701946,5.19,51,0,0.000
5219,27319,14,28681004,320692,2.9,539.6,0.0,1795694110.802893,5.37,51,0,0.000
5224,27319,99,28540616,320692,3.0,550.4,0.0,1795694115.919662,5.58,51,0,0.000
5230,27319,88,28160088,320692,2.7,524.5,0.0,1795694121.027710,5.25,51,0,0.000
5235,27319,87,28181288,320692,3.0,567.6,0.0,1795694126.131546,5.66,51,0,0.000
5240,27319,79,27719464,320692,2.8,516.3,0.0,1795694131.233668,5.15,51,0,0.000
5245,27319,88,27397636,320692,3.0,549.1,0.0,1795694136.339420,5.58,51,0,0.000
5250,27319,84,27361528,320692,3.2,573.1,0.0,1795694141.447827,5.70,51,0,0.000
5255,27319,55,27095896,320692,3.9,599.2,0.0,1795694146.552859,6.03,51,0,0.000
5260,27319,99,26887044,320692,3.0,562.9,0.0,1795694151.653491,5.65,51,0,0.000
5265,27319,96,26459132,320692,3.1,538.9,0.0,1795694156.759937,5.34,51,0,0.000
5270,27319,53,26182520,320692,2.9,518.9,0.0,1795694161.862453,5.24,51,0,0.000
5275,27319,87,25737232,320692,2.9,516.3,0.0,1795694166.959324,5.15,51,0,0.000
5281,27319,99,25523520,320692,3.1,576.4,0.0,1795694172.052299,5.83,51,0,0.000
5286,27319,99,25381120,320692,2.9,564.3,0.0,1795694177.160151,5.65,51,0,0.000
5291,27319,68,25158872,320692,3.2,535.4,0.0,1795694182.262204,5.30,51,0,0.000
5296,27319,41,24846352,320692,3.3,546.7,0.0,1795694187.364519,5.55,51,0,0.000
5301,27319,90,24454988,320692,3.0,554.9,0.0,1795694192.470625,5.56,52,0,0.000
5306,27319,88,24314496,320692,3.0,564.7,0.0,1795694197.574824,5.68,51,0,0.000
5311,27319,96,24061112,320692,3.1,526.3,0.0,1795694202.682801,5.29,51,0,0.000
5316,27319,90,23761216,320692,3.2,553.7,0.0,1795694207.792296,5.47,51,0,0.000
5321,27319,86,23497532,320692,3.1,552.5,0.0,1795694212.901102,5.61,51,0,0.000
5327,27319,93,23417844,320692,3.0,528.4,0.0,1795694218.005196,5.30,51,0,0.000
5332,27319,73,23047896,320692,3.3,560.2,0.0,1795694223.115475,5.59,51,0,0.000
5337,27319,80,22715280,320692,3.3,537.2,0.0,1795694228.218922,5.39,51,0,0.000
5342,27319,55,22402476,320692,3.4,532.5,0.0,1795694233.334922,5.35,51,0,0.000
5347,27319,99,22485464,320692,2.8,561.4,0.0,1795694238.443580,5.61,51,0,0.000
5352,27319,89,22175588,320692,2.9,535.9,0.0,1795694243.554194,5.31,51,0,0.000
5357,27319,95,21626784,320692,3.0,503.9,0.0,1795694248.657848,5.13,51,0,0.000
5362,27319,86,20504516,320692,3.1,623.3,0.0,1795694253.760519,6.30,51,0,0.000
5367,27319,82,19126280,320692,1.9,338.7,0.0,1795694258.868791,3.41,52,0,0.000
$ cat out/m10/gpu/gpu-smallest-20261126T100401Z.samples.csv
seconds,gpu_mem_mib,gpu_util_percent,gpu_server_rss_kib,prove_rss_kib,cpu_busy_percent,gpu_server_cpu_percent,prove_cpu_percent,time_unix,container_cpus,periods,throttled_periods,throttled_s
0,0,0,0,17168,,,,1795687441.255071,,,,
5,485,0,6391352,39492,1.9,,6.7,1795687446.332191,1.06,51,0,0.000
10,493,0,8873116,39492,1.5,100.2,0.0,1795687451.462201,1.03,51,0,0.000
15,3577,2,11303064,39616,1.7,118.0,0.0,1795687456.571696,1.21,52,0,0.000
```

### 7. The permit of the GPU server while each proof was made, and the shards of each proof

From the server's lines at level debug in each proof's output (`research/evidence/sp1-findings.md`, section H15). The
output of the proof of the full request has no line `Destroying key`, the server's last; the proof ended as it should
(its `RESULT` line, section 5). Its window is therefore taken to end with the release of its last permit, as the
script says.

```
$ python3 -I model/m5_proof.py --permits out/m10/gpu/gpu-16x16-20261126T100401Z.prove.txt out/m10/gpu/gpu-512x512-20261126T102811Z.prove.txt 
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
  gpu-512x512-20261126T102811Z: no line `Destroying key` in this output; the end is taken as the release of the last permit
  gpu-512x512-20261126T102811Z: 5,246.108 s from `Proving with mode` to `Destroying key`; 16,860 permits released in it, held 5,203.3 s in all (99.2 %), free 42.8 s
    no two permits overlapped; the shortest time from a release to the next taking 0.028 ms
    a core shard, with the fixed key: 7,225 permits, held 3,208.0 s; before its `Proving shard` 183.9 s of it (5.7 %, over the 7,225 with such a line)
    a normalize proof: 7,225 permits, held 1,651.2 s; before its `Proving shard` 635.5 s of it (38.5 %, over the 7,225 with such a line)
    a compress proof: 2,408 permits, held 344.1 s; before its `Proving shard` 37.4 s of it (10.9 %, over the 2,408 with such a line)
    the set-up of a key: 2 permits, held 0.0 s; before its `Proving shard` 0.0 s of it (0.0 %, over the 0 with such a line)
    from taking a permit to its `Proving shard`: 856.9 s in all, median 0.036 s, largest 0.331 s
    the permit free: 4.0 s before the first permit; 0.2 s of the 1.4 s after the last core shard's permit, when only recursion proofs were left; 38.7 s between
    the 6,858 tasks of a core shard with both permits, each from its `tracing chunk at clk range`: before the core permit 22,220.6 s in all, median 3.202 s; core permit held 3,051.1 s in all, median 0.450 s; between the two permits 11,484.2 s in all, median 1.682 s; normalize permit held 1,572.8 s in all, median 0.226 s; 7.31 tasks in flight on average
    samples inside that time: 1029, with the GPU at 0 % in 8; at those moments the permit was held, before its `Proving shard` in 1; held, after its `Proving shard` in 0; free in 7
```

The shards: `model/m5_proof.py --chunks` on the output of each proof and on that of GPT-2's proof of the same request
at milestone M9 (runs R5 and `m1-full`), which are not tracked either; their SHA-256 are those that M9's record
lists. What SP1's source says ends a shard, and the three constants used here: `research/evidence/sp1-findings.md`,
section H16.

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
$ shasum -a 256 out/m9/gpu-m1/gpu-512x512-20261124T214847Z.prove.txt && grep -c '8691e204acedbb1e7c48ea00740cc81eead3063592122ad516dd1f79cfee457c  out/m9/gpu-m1/gpu-512x512-20261124T214847Z.prove.txt' research/runs/M9-exit-test.md
8691e204acedbb1e7c48ea00740cc81eead3063592122ad516dd1f79cfee457c  out/m9/gpu-m1/gpu-512x512-20261124T214847Z.prove.txt
1
$ python3 -I model/m5_proof.py --chunks out/m10/gpu/gpu-512x512-20261126T102811Z.prove.txt out/m9/gpu-m1/gpu-512x512-20261124T214847Z.prove.txt
== the shards of each proof's execution, from the lines `tracing chunk at clk range` of its output (ranges measured; counts, means and shares derived). A band is 2 million units of SP1's clock wide; bands with fewer than 1 % of the shards are left out
  gpu-512x512-20261126T102811Z: Gemma 3 270M, 512 + 512 tokens: 6,858 shards over 265,082,934,784 units of the clock, one after the other without a gap; the shortest 351,272, the longest 64,518,720
    30,433,454,400 cycles (the record of milestone M10): 8.710 units of the clock per cycle
      8 to 10  million:   300 shards,   1.0 % of the clock, mean length 8,603,457; 987,740 cycles a shard,  407.7 elements of trace per cycle if cut for its area
     14 to 16  million:   165 shards,   1.0 % of the clock, mean length 15,437,921; 1,772,386 cycles a shard,  227.2 elements of trace per cycle if cut for its area
     18 to 20  million:   301 shards,   2.2 % of the clock, mean length 18,978,189; 2,178,834 cycles a shard,  184.8 elements of trace per cycle if cut for its area
     22 to 24  million:   360 shards,   3.2 % of the clock, mean length 23,442,763; 2,691,400 cycles a shard,  149.6 elements of trace per cycle if cut for its area
     24 to 26  million: 1,017 shards,   9.8 % of the clock, mean length 25,507,667; 2,928,466 cycles a shard,  137.5 elements of trace per cycle if cut for its area
     26 to 28  million:   733 shards,   7.6 % of the clock, mean length 27,475,361; 3,154,372 cycles a shard,  127.6 elements of trace per cycle if cut for its area
     34 to 36  million:    93 shards,   1.2 % of the clock, mean length 35,194,186; 4,040,549 cycles a shard,   99.7 elements of trace per cycle if cut for its area
     40 to 42  million:   380 shards,   6.0 % of the clock, mean length 41,765,562; 4,794,991 cycles a shard,   84.0 elements of trace per cycle if cut for its area
     42 to 44  million:   112 shards,   1.8 % of the clock, mean length 42,669,780; 4,898,802 cycles a shard,   82.2 elements of trace per cycle if cut for its area
     44 to 46  million:   107 shards,   1.8 % of the clock, mean length 45,048,721; 5,171,922 cycles a shard,   77.9 elements of trace per cycle if cut for its area
     48 to 50  million:    96 shards,   1.8 % of the clock, mean length 49,249,208; 5,654,168 cycles a shard,   71.2 elements of trace per cycle if cut for its area
     50 to 52  million:   147 shards,   2.8 % of the clock, mean length 50,831,436; 5,835,820 cycles a shard,   69.0 elements of trace per cycle if cut for its area
     52 to 54  million:   580 shards,  11.5 % of the clock, mean length 52,521,267; 6,029,825 cycles a shard,   66.8 elements of trace per cycle if cut for its area
     54 to 56  million:   258 shards,   5.4 % of the clock, mean length 55,177,365; 6,334,764 cycles a shard,   63.6 elements of trace per cycle if cut for its area
     56 to 58  million:   598 shards,  12.8 % of the clock, mean length 56,884,870; 6,530,798 cycles a shard,   61.7 elements of trace per cycle if cut for its area
     58 to 60  million:   836 shards,  18.5 % of the clock, mean length 58,751,173; 6,745,063 cycles a shard,   59.7 elements of trace per cycle if cut for its area
     60 to 62  million:   107 shards,   2.4 % of the clock, mean length 60,199,807; 6,911,377 cycles a shard,   58.3 elements of trace per cycle if cut for its area
     62 to 64  million:   103 shards,   2.5 % of the clock, mean length 63,630,610; 7,305,258 cycles a shard,   55.1 elements of trace per cycle if cut for its area
     64 to 66  million:    70 shards,   1.7 % of the clock, mean length 64,439,277; 7,398,099 cycles a shard,   54.4 elements of trace per cycle if cut for its area
  gpu-512x512-20261124T214847Z: GPT-2 124M, 512 + 512 tokens: 3,548 shards over 161,243,046,160 units of the clock, one after the other without a gap; the shortest 31,784, the longest 64,533,152
    18,836,985,890 cycles (the record of milestone M7, step 3e): 8.560 units of the clock per cycle
      8 to 10  million:    98 shards,   0.5 % of the clock, mean length 8,711,570; 1,017,717 cycles a shard,  395.6 elements of trace per cycle if cut for its area
     14 to 16  million:    55 shards,   0.5 % of the clock, mean length 15,163,545; 1,771,459 cycles a shard,  227.3 elements of trace per cycle if cut for its area
     18 to 20  million:   149 shards,   1.8 % of the clock, mean length 18,986,800; 2,218,106 cycles a shard,  181.5 elements of trace per cycle if cut for its area
     22 to 24  million:   175 shards,   2.5 % of the clock, mean length 23,414,016; 2,735,309 cycles a shard,  147.2 elements of trace per cycle if cut for its area
     26 to 28  million:    51 shards,   0.9 % of the clock, mean length 27,018,019; 3,156,341 cycles a shard,  127.6 elements of trace per cycle if cut for its area
     28 to 30  million:    45 shards,   0.8 % of the clock, mean length 29,014,692; 3,389,599 cycles a shard,  118.8 elements of trace per cycle if cut for its area
     30 to 32  million:    36 shards,   0.7 % of the clock, mean length 30,803,017; 3,598,518 cycles a shard,  111.9 elements of trace per cycle if cut for its area
     32 to 34  million:    48 shards,   1.0 % of the clock, mean length 32,984,938; 3,853,418 cycles a shard,  104.5 elements of trace per cycle if cut for its area
     34 to 36  million:    46 shards,   1.0 % of the clock, mean length 35,016,824; 4,090,790 cycles a shard,   98.4 elements of trace per cycle if cut for its area
     36 to 38  million:    56 shards,   1.3 % of the clock, mean length 36,958,191; 4,317,587 cycles a shard,   93.3 elements of trace per cycle if cut for its area
     38 to 40  million:    52 shards,   1.3 % of the clock, mean length 39,095,943; 4,567,327 cycles a shard,   88.2 elements of trace per cycle if cut for its area
     40 to 42  million:    58 shards,   1.5 % of the clock, mean length 41,099,263; 4,801,362 cycles a shard,   83.9 elements of trace per cycle if cut for its area
     42 to 44  million:    82 shards,   2.2 % of the clock, mean length 42,879,787; 5,009,369 cycles a shard,   80.4 elements of trace per cycle if cut for its area
     44 to 46  million:   105 shards,   2.9 % of the clock, mean length 44,846,849; 5,239,168 cycles a shard,   76.9 elements of trace per cycle if cut for its area
     46 to 48  million:   156 shards,   4.5 % of the clock, mean length 46,495,377; 5,431,755 cycles a shard,   74.1 elements of trace per cycle if cut for its area
     48 to 50  million:   173 shards,   5.2 % of the clock, mean length 48,636,456; 5,681,884 cycles a shard,   70.9 elements of trace per cycle if cut for its area
     50 to 52  million:   273 shards,   8.7 % of the clock, mean length 51,246,415; 5,986,788 cycles a shard,   67.3 elements of trace per cycle if cut for its area
     52 to 54  million:   696 shards,  22.8 % of the clock, mean length 52,893,549; 6,179,212 cycles a shard,   65.2 elements of trace per cycle if cut for its area
     54 to 56  million:   144 shards,   4.9 % of the clock, mean length 54,787,075; 6,400,421 cycles a shard,   62.9 elements of trace per cycle if cut for its area
     56 to 58  million:   113 shards,   4.0 % of the clock, mean length 57,170,830; 6,678,900 cycles a shard,   60.3 elements of trace per cycle if cut for its area
     58 to 60  million:   352 shards,  12.8 % of the clock, mean length 58,806,209; 6,869,950 cycles a shard,   58.6 elements of trace per cycle if cut for its area
     60 to 62  million:   274 shards,  10.4 % of the clock, mean length 60,988,622; 7,124,908 cycles a shard,   56.5 elements of trace per cycle if cut for its area
     62 to 64  million:    62 shards,   2.5 % of the clock, mean length 63,810,432; 7,454,562 cycles a shard,   54.0 elements of trace per cycle if cut for its area
     64 to 66  million:   104 shards,   4.2 % of the clock, mean length 64,345,556; 7,517,077 cycles a shard,   53.6 elements of trace per cycle if cut for its area
  gpu-512x512-20261126T102811Z against gpu-512x512-20261124T214847Z: 6,858 shards against 3,548, 1.933 times, for 1.616 times the cycles and 1.784 times the PGU
  gpu-512x512-20261126T102811Z: the commonest band, 24 to 26 million, holds 137.5 elements per cycle, the band of its longest shards 54.4: 83.1 more per cycle
    one step of the pass over a weight matrix is 19.01 cycles (5,096,535,862 cycles of the regions `weight-pass-*` over 268,042,240 weights, the record of milestone M10): 1,579 more elements a step
    SP1 charges 502 elements for a word of memory first touched in a shard (one row of MemoryLocal at 20, two of Global at 241; asserted from its source, sp1-findings.md, H16): that is 3.15 such words a step
```

### 8. The two proofs verified here, and what the verifier refuses

`scripts/m5-gpu-verify.sh --model gemma3` for each proof: the verifier built from `crates/verifier-gemma3`, no weights,
no hints, no GPU. Then the first verifier on each, which must refuse it for its program, and the second verifier on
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
    Finished `release` profile [optimized] target(s) in 0.23s
        0.25 real         0.03 user         0.04 sys
            56262656  maximum resident set size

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
        0.47 real         0.05 user         0.02 sys
             8257536  maximum resident set size
             7029096  peak memory footprint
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
$ M5_CHANGED=out/m10/gpu-changed-512x512 scripts/m5-gpu-verify.sh --model gemma3 out/m10/gpu/gpu-512x512-20261126T102811Z.proof tests/requests/gemma3-512x512.txt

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
    Finished `release` profile [optimized] target(s) in 0.04s
        0.06 real         0.03 user         0.02 sys
            56098816  maximum resident set size

## The proof made on the GPU machine, verified here against the recorded model commitment
$ /usr/bin/time -l crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-512x512-20261126T102811Z.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 2>&1 && echo 'exit code 0'
expected program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181, guest file of 218040 bytes with sha256 186a2761088478185817a846cc39c687b6b23c17bfcc4ddb66506af92a96ff63, SP1 6.10.0
expected claim: mode checked commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df semantics intgemma3-v1 prompt 512 tokens reply 512 tokens
proof file: 1276757 bytes, sha256 47e5e4e01c070e2e2271a72d464a335289c452d81c0957b0caaa5b75e52d54c8
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4188 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values are the expected claim, 4156 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 3f0fde64b808ca4f77b41a73ed10786e9799db620eecab5652feb64f3cc97d1a (a test aid)
VERIFIED
        0.17 real         0.04 user         0.01 sys
             8126464  maximum resident set size
             6865256  peak memory footprint
exit code 0

## The changed copies, each with one thing changed
$ python3 -I tests/m5/change.py out/m10/gpu/gpu-512x512-20261126T102811Z.proof tests/requests/gemma3-512x512.txt out/m10/gpu-changed-512x512
in out/m10/gpu-changed-512x512:
  commitment.txt: the request with the first digit of the commitment changed
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 2 to 3
  reply.txt: the request with reply token 511 changed from 1699 to 1700
  public-values.proof: the proof file with the last reply token changed in its public values, as in reply.txt
  flipped.proof: the proof file with one bit of byte 638378 of 1276757 changed
  half.proof: the first 638378 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on changed claims, changed public values, a changed and two truncated proofs, and a caller who contradicts the request
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-512x512-20261126T102811Z.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 --mode checked
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-512x512-20261126T102811Z.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1 --mode plain
REFUSED claim-mode: the proof is about another claim: mode checked, expected plain
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-512x512-20261126T102811Z.proof --request out/m10/gpu-changed-512x512/commitment.txt --commitment 017470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-commitment: the proof is about another claim: another model commitment
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-512x512-20261126T102811Z.proof --request out/m10/gpu-changed-512x512/semantics.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgpt2-v2
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-512x512-20261126T102811Z.proof --request out/m10/gpu-changed-512x512/prompt.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 2, expected 3
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-512x512-20261126T102811Z.proof --request out/m10/gpu-changed-512x512/reply.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED claim-reply: the proof is about another claim: reply token 511 is 1699, expected 1700
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu-changed-512x512/public-values.proof --request out/m10/gpu-changed-512x512/reply.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu-changed-512x512/flipped.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu-changed-512x512/half.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu-changed-512x512/short.proof --request tests/requests/gemma3-512x512.txt --commitment 917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-512x512-20261126T102811Z.proof --request tests/requests/gemma3-512x512.txt --commitment 017470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df --semantics intgemma3-v1
REFUSED request: the request file names another model commitment than --commitment
CASE 11 pass: refused for the expected reason, exit code 1
VERIFIER cases=11 faults=0

M5 GPU PROOF VERIFIED, 10 CHANGED CASES REFUSED
$ crates/verifier/target/release/intgpt2-verify --proof out/m10/gpu/gpu-512x512-20261126T102811Z.proof --request tests/requests/gemma3-512x512.txt --commitment $(sed -n 's/^commitment //p' tests/expected/gemma3-int.digests.txt) --semantics intgemma3-v1 | tail -1
REFUSED program: the proof is about another program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
$ crates/verifier/target/release/intgpt2-verify --proof out/m10/gpu/gpu-16x16-20261126T100401Z.proof --request tests/requests/gemma3-16x16.txt --commitment $(sed -n 's/^commitment //p' tests/expected/gemma3-int.digests.txt) --semantics intgemma3-v1 | tail -1
REFUSED program: the proof is about another program: verifying key hash 0x00274bdb53a146a89d80dcc919c30db7d61fc5cc01f50b2004c9f147b03ef181
$ crates/verifier-gemma3/target/release/intgpt2-verify --proof out/m10/gpu/gpu-smallest-20261126T100401Z.proof --request out/m10/proofs/synth-c-4x5.txt --commitment $(sed -n 's/^commitment //p' tests/fixtures/gemma3-synth-c.greedy.txt) --semantics intgemma3-v1 | tail -3
check: the public values are the expected claim, 96 bytes, followed by a digest of 32 bytes
reported, not required: the digest of the logits in the public values 0e82c278dc454c7240480207d36ea9130f67a84251459d4eaf2c4928be359078 (a test aid)
VERIFIED
```

### 9. The serving run

`scripts/serve-gemma3-gpu.sh` on the same machine, the night of the proofs: the model's files copied to it from this
Mac (no token on the machine) and held there to their `SHA256SUMS`, vLLM 0.11.0 with `transformers` below 5 as for
GPT-2 124M (`research/runs/serving-time.md`), `scripts/serve-gemma3.py` at two levels of `max_num_seqs`. The folder
`out/m10/serve-gpu` holds what the script left; `sums.txt` was made on the machine before the copy. Then the samples of
`nvidia-smi`, one a second, whole.

```
$ ls out/m10/serve-gpu
gpu-samples.csv
nohup.out
run.log
serve-1024.log
serve-256.log
setup.log
sums.txt
$ (cd out/m10/serve-gpu && shasum -a 256 -c sums.txt)
setup.log: OK
run.log: OK
serve-256.log: OK
serve-1024.log: OK
gpu-samples.csv: OK
nohup.out: OK
$ cat out/m10/serve-gpu/setup.log
start 2026-11-26T21:45:35Z
NVIDIA L40S, 49140 MiB, 615.71.09
255
MemTotal:       1056579572 kB
config.json: OK
model.safetensors: OK
tokenizer.model: OK
tokenizer.json: OK
tokenizer_config.json: OK
special_tokens_map.json: OK
added_tokens.json: OK
debconf: delaying package configuration, since apt-utils is not installed
huggingface_hub                          0.36.2
tokenizers                               0.22.2
torch                                    2.8.0
transformers                             4.57.6
triton                                   3.4.0
vllm                                     0.11.0
setup done 2026-11-26T21:51:43Z
$ cat out/m10/serve-gpu/run.log
start 2026-11-26T21:51:43Z
abb58eb73aece5163624090d5383c59cbcdb9e9539ec84cb864f74386c4b21d5  /root/serve/gemma3/model.safetensors
=== max_num_seqs 256, 21:51:44Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
CONFIG vocab_size=262144 bos_token_id=2 model_type=gemma3_text
RESULT full-load n=16 max_num_seqs=256 run=1 requests=65536 reply_tokens=1048576 wall_s=55.709 reply_tokens_per_s=18822.3 gpu_s_per_reply=8.5006e-04
RESULT full-load n=16 max_num_seqs=256 run=2 requests=65536 reply_tokens=1048576 wall_s=52.689 reply_tokens_per_s=19901.1 gpu_s_per_reply=8.0398e-04
RESULT full-load n=16 max_num_seqs=256 run=3 requests=65536 reply_tokens=1048576 wall_s=54.348 reply_tokens_per_s=19293.8 gpu_s_per_reply=8.2928e-04
SUMMARY full-load n=16 max_num_seqs=256 runs=3 requests=65536 mean_wall_s=54.249 min_wall_s=52.689 max_wall_s=55.709 mean_gpu_s_per_reply=8.2777e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0362 min_wall_s=0.0346 max_wall_s=0.0409
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=90.727 reply_tokens_per_s=11557.5 gpu_s_per_reply=4.4300e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=89.335 reply_tokens_per_s=11737.5 gpu_s_per_reply=4.3621e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=89.705 reply_tokens_per_s=11689.1 gpu_s_per_reply=4.3801e-02
SUMMARY full-load n=512 max_num_seqs=256 runs=3 requests=2048 mean_wall_s=89.922 min_wall_s=89.335 max_wall_s=90.727 mean_gpu_s_per_reply=4.3907e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.2411 min_wall_s=1.2288 max_wall_s=1.2495
SERVE DONE
=== max_num_seqs 1024, 22:00:10Z
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
CONFIG vocab_size=262144 bos_token_id=2 model_type=gemma3_text
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=56.706 reply_tokens_per_s=18491.3 gpu_s_per_reply=8.6527e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=56.335 reply_tokens_per_s=18613.1 gpu_s_per_reply=8.5961e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=52.774 reply_tokens_per_s=19869.3 gpu_s_per_reply=8.0526e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=55.272 min_wall_s=52.774 max_wall_s=56.706 mean_gpu_s_per_reply=8.4338e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0357 min_wall_s=0.0350 max_wall_s=0.0378
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=382.819 reply_tokens_per_s=10956.4 gpu_s_per_reply=4.6731e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=381.186 reply_tokens_per_s=11003.3 gpu_s_per_reply=4.6531e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=382.424 reply_tokens_per_s=10967.7 gpu_s_per_reply=4.6683e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=382.143 min_wall_s=381.186 max_wall_s=382.819 mean_gpu_s_per_reply=4.6648e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.2385 min_wall_s=1.2290 max_wall_s=1.2527
SERVE DONE
ALL DONE 2026-11-26T22:23:25Z
$ grep -hE '^(VERSIONS|MODEL|CONFIG|RESULT|SUMMARY|SERVE DONE)' out/m10/serve-gpu/serve-256.log out/m10/serve-gpu/serve-1024.log
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
MODEL /root/serve/gemma3
CONFIG vocab_size=262144 bos_token_id=2 model_type=gemma3_text
RESULT full-load n=16 max_num_seqs=256 run=1 requests=65536 reply_tokens=1048576 wall_s=55.709 reply_tokens_per_s=18822.3 gpu_s_per_reply=8.5006e-04
RESULT full-load n=16 max_num_seqs=256 run=2 requests=65536 reply_tokens=1048576 wall_s=52.689 reply_tokens_per_s=19901.1 gpu_s_per_reply=8.0398e-04
RESULT full-load n=16 max_num_seqs=256 run=3 requests=65536 reply_tokens=1048576 wall_s=54.348 reply_tokens_per_s=19293.8 gpu_s_per_reply=8.2928e-04
SUMMARY full-load n=16 max_num_seqs=256 runs=3 requests=65536 mean_wall_s=54.249 min_wall_s=52.689 max_wall_s=55.709 mean_gpu_s_per_reply=8.2777e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0362 min_wall_s=0.0346 max_wall_s=0.0409
RESULT full-load n=512 max_num_seqs=256 run=1 requests=2048 reply_tokens=1048576 wall_s=90.727 reply_tokens_per_s=11557.5 gpu_s_per_reply=4.4300e-02
RESULT full-load n=512 max_num_seqs=256 run=2 requests=2048 reply_tokens=1048576 wall_s=89.335 reply_tokens_per_s=11737.5 gpu_s_per_reply=4.3621e-02
RESULT full-load n=512 max_num_seqs=256 run=3 requests=2048 reply_tokens=1048576 wall_s=89.705 reply_tokens_per_s=11689.1 gpu_s_per_reply=4.3801e-02
SUMMARY full-load n=512 max_num_seqs=256 runs=3 requests=2048 mean_wall_s=89.922 min_wall_s=89.335 max_wall_s=90.727 mean_gpu_s_per_reply=4.3907e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.2411 min_wall_s=1.2288 max_wall_s=1.2495
SERVE DONE
VERSIONS python=3.12.3 vllm=0.11.0 torch=2.8.0+cu128 cuda=12.8
MODEL /root/serve/gemma3
CONFIG vocab_size=262144 bos_token_id=2 model_type=gemma3_text
RESULT full-load n=16 max_num_seqs=1024 run=1 requests=65536 reply_tokens=1048576 wall_s=56.706 reply_tokens_per_s=18491.3 gpu_s_per_reply=8.6527e-04
RESULT full-load n=16 max_num_seqs=1024 run=2 requests=65536 reply_tokens=1048576 wall_s=56.335 reply_tokens_per_s=18613.1 gpu_s_per_reply=8.5961e-04
RESULT full-load n=16 max_num_seqs=1024 run=3 requests=65536 reply_tokens=1048576 wall_s=52.774 reply_tokens_per_s=19869.3 gpu_s_per_reply=8.0526e-04
SUMMARY full-load n=16 max_num_seqs=1024 runs=3 requests=65536 mean_wall_s=55.272 min_wall_s=52.774 max_wall_s=56.706 mean_gpu_s_per_reply=8.4338e-04
SUMMARY single n=16 runs=5 mean_wall_s=0.0357 min_wall_s=0.0350 max_wall_s=0.0378
RESULT full-load n=512 max_num_seqs=1024 run=1 requests=8192 reply_tokens=4194304 wall_s=382.819 reply_tokens_per_s=10956.4 gpu_s_per_reply=4.6731e-02
RESULT full-load n=512 max_num_seqs=1024 run=2 requests=8192 reply_tokens=4194304 wall_s=381.186 reply_tokens_per_s=11003.3 gpu_s_per_reply=4.6531e-02
RESULT full-load n=512 max_num_seqs=1024 run=3 requests=8192 reply_tokens=4194304 wall_s=382.424 reply_tokens_per_s=10967.7 gpu_s_per_reply=4.6683e-02
SUMMARY full-load n=512 max_num_seqs=1024 runs=3 requests=8192 mean_wall_s=382.143 min_wall_s=381.186 max_wall_s=382.819 mean_gpu_s_per_reply=4.6648e-02
SUMMARY single n=512 runs=5 mean_wall_s=1.2385 min_wall_s=1.2290 max_wall_s=1.2527
SERVE DONE
$ cat out/m10/serve-gpu/gpu-samples.csv
2026/11/26 21:51:44.331, 0 %, 0 MiB
2026/11/26 21:51:45.336, 0 %, 0 MiB
2026/11/26 21:51:46.337, 0 %, 0 MiB
2026/11/26 21:51:47.337, 0 %, 0 MiB
2026/11/26 21:51:48.338, 0 %, 0 MiB
2026/11/26 21:51:49.338, 0 %, 0 MiB
2026/11/26 21:51:50.338, 0 %, 0 MiB
2026/11/26 21:51:51.339, 0 %, 0 MiB
2026/11/26 21:51:52.339, 0 %, 0 MiB
2026/11/26 21:51:53.339, 0 %, 0 MiB
2026/11/26 21:51:54.340, 0 %, 0 MiB
2026/11/26 21:51:55.340, 0 %, 0 MiB
2026/11/26 21:51:56.340, 0 %, 0 MiB
2026/11/26 21:51:57.341, 0 %, 0 MiB
2026/11/26 21:51:58.341, 0 %, 0 MiB
2026/11/26 21:51:59.342, 0 %, 1 MiB
2026/11/26 21:52:00.346, 0 %, 529 MiB
2026/11/26 21:52:01.347, 0 %, 1103 MiB
2026/11/26 21:52:02.347, 0 %, 1103 MiB
2026/11/26 21:52:03.348, 0 %, 1103 MiB
2026/11/26 21:52:04.348, 0 %, 1103 MiB
2026/11/26 21:52:05.348, 0 %, 1103 MiB
2026/11/26 21:52:06.349, 0 %, 1103 MiB
2026/11/26 21:52:07.349, 0 %, 1103 MiB
2026/11/26 21:52:08.350, 0 %, 1103 MiB
2026/11/26 21:52:09.350, 0 %, 1103 MiB
2026/11/26 21:52:10.351, 0 %, 1103 MiB
2026/11/26 21:52:11.351, 0 %, 1103 MiB
2026/11/26 21:52:12.351, 0 %, 1103 MiB
2026/11/26 21:52:13.352, 0 %, 1103 MiB
2026/11/26 21:52:14.352, 0 %, 1103 MiB
2026/11/26 21:52:15.352, 0 %, 1103 MiB
2026/11/26 21:52:16.353, 0 %, 1103 MiB
2026/11/26 21:52:17.353, 0 %, 1103 MiB
2026/11/26 21:52:18.354, 0 %, 1103 MiB
2026/11/26 21:52:19.354, 0 %, 1103 MiB
2026/11/26 21:52:20.354, 0 %, 1105 MiB
2026/11/26 21:52:21.355, 0 %, 1105 MiB
2026/11/26 21:52:22.355, 0 %, 1105 MiB
2026/11/26 21:52:23.356, 98 %, 1463 MiB
2026/11/26 21:52:24.356, 98 %, 1463 MiB
2026/11/26 21:52:25.357, 98 %, 1463 MiB
2026/11/26 21:52:26.357, 98 %, 1463 MiB
2026/11/26 21:52:27.358, 96 %, 1463 MiB
2026/11/26 21:52:28.358, 98 %, 1463 MiB
2026/11/26 21:52:29.359, 97 %, 1463 MiB
2026/11/26 21:52:30.359, 18 %, 3897 MiB
2026/11/26 21:52:31.360, 12 %, 1141 MiB
2026/11/26 21:52:32.360, 8 %, 41973 MiB
2026/11/26 21:52:33.360, 5 %, 42127 MiB
2026/11/26 21:52:34.361, 0 %, 44633 MiB
2026/11/26 21:52:35.361, 0 %, 44633 MiB
2026/11/26 21:52:36.362, 0 %, 44633 MiB
2026/11/26 21:52:37.362, 0 %, 44633 MiB
2026/11/26 21:52:38.362, 17 %, 44637 MiB
2026/11/26 21:52:39.363, 22 %, 44637 MiB
2026/11/26 21:52:40.363, 16 %, 44637 MiB
2026/11/26 21:52:41.364, 19 %, 44637 MiB
2026/11/26 21:52:42.364, 14 %, 44637 MiB
2026/11/26 21:52:43.364, 6 %, 44637 MiB
2026/11/26 21:52:44.365, 0 %, 44637 MiB
2026/11/26 21:52:45.365, 3 %, 44637 MiB
2026/11/26 21:52:46.366, 0 %, 44637 MiB
2026/11/26 21:52:47.366, 30 %, 44637 MiB
2026/11/26 21:52:48.366, 29 %, 44637 MiB
2026/11/26 21:52:49.367, 29 %, 44637 MiB
2026/11/26 21:52:50.367, 30 %, 44637 MiB
2026/11/26 21:52:51.368, 33 %, 44637 MiB
2026/11/26 21:52:52.368, 34 %, 44637 MiB
2026/11/26 21:52:53.369, 29 %, 44637 MiB
2026/11/26 21:52:54.369, 28 %, 44637 MiB
2026/11/26 21:52:55.371, 26 %, 44637 MiB
2026/11/26 21:52:56.371, 30 %, 44637 MiB
2026/11/26 21:52:57.372, 28 %, 44637 MiB
2026/11/26 21:52:58.372, 27 %, 44637 MiB
2026/11/26 21:52:59.372, 32 %, 44637 MiB
2026/11/26 21:53:00.373, 32 %, 44637 MiB
2026/11/26 21:53:01.373, 29 %, 44637 MiB
2026/11/26 21:53:02.373, 28 %, 44637 MiB
2026/11/26 21:53:03.374, 31 %, 44637 MiB
2026/11/26 21:53:04.374, 33 %, 44637 MiB
2026/11/26 21:53:05.375, 0 %, 44637 MiB
2026/11/26 21:53:06.375, 26 %, 44637 MiB
2026/11/26 21:53:07.375, 27 %, 44637 MiB
2026/11/26 21:53:08.376, 28 %, 44637 MiB
2026/11/26 21:53:09.376, 29 %, 44637 MiB
2026/11/26 21:53:10.377, 29 %, 44637 MiB
2026/11/26 21:53:11.377, 28 %, 44637 MiB
2026/11/26 21:53:12.377, 26 %, 44637 MiB
2026/11/26 21:53:13.378, 31 %, 44637 MiB
2026/11/26 21:53:14.378, 29 %, 44637 MiB
2026/11/26 21:53:15.379, 26 %, 44637 MiB
2026/11/26 21:53:16.379, 32 %, 44637 MiB
2026/11/26 21:53:17.379, 33 %, 44637 MiB
2026/11/26 21:53:18.380, 33 %, 44637 MiB
2026/11/26 21:53:19.380, 33 %, 44637 MiB
2026/11/26 21:53:20.381, 34 %, 44637 MiB
2026/11/26 21:53:21.381, 33 %, 44637 MiB
2026/11/26 21:53:22.381, 31 %, 44637 MiB
2026/11/26 21:53:23.382, 31 %, 44637 MiB
2026/11/26 21:53:24.382, 29 %, 44637 MiB
2026/11/26 21:53:25.383, 27 %, 44637 MiB
2026/11/26 21:53:26.383, 29 %, 44637 MiB
2026/11/26 21:53:27.384, 29 %, 44637 MiB
2026/11/26 21:53:28.384, 32 %, 44637 MiB
2026/11/26 21:53:29.384, 33 %, 44637 MiB
2026/11/26 21:53:30.385, 33 %, 44637 MiB
2026/11/26 21:53:31.385, 30 %, 44637 MiB
2026/11/26 21:53:32.385, 30 %, 44637 MiB
2026/11/26 21:53:33.386, 34 %, 44637 MiB
2026/11/26 21:53:34.386, 13 %, 44637 MiB
2026/11/26 21:53:35.386, 11 %, 44637 MiB
2026/11/26 21:53:36.387, 16 %, 44637 MiB
2026/11/26 21:53:37.387, 20 %, 44637 MiB
2026/11/26 21:53:38.388, 4 %, 44637 MiB
2026/11/26 21:53:39.388, 19 %, 44637 MiB
2026/11/26 21:53:40.388, 26 %, 44637 MiB
2026/11/26 21:53:41.389, 30 %, 44637 MiB
2026/11/26 21:53:42.389, 0 %, 44637 MiB
2026/11/26 21:53:43.390, 29 %, 44637 MiB
2026/11/26 21:53:44.390, 33 %, 44637 MiB
2026/11/26 21:53:45.390, 30 %, 44637 MiB
2026/11/26 21:53:46.391, 6 %, 44637 MiB
2026/11/26 21:53:47.391, 28 %, 44637 MiB
2026/11/26 21:53:48.392, 34 %, 44637 MiB
2026/11/26 21:53:49.392, 30 %, 44637 MiB
2026/11/26 21:53:50.392, 33 %, 44637 MiB
2026/11/26 21:53:51.393, 30 %, 44637 MiB
2026/11/26 21:53:52.393, 32 %, 44637 MiB
2026/11/26 21:53:53.393, 34 %, 44637 MiB
2026/11/26 21:53:54.394, 31 %, 44637 MiB
2026/11/26 21:53:55.394, 34 %, 44637 MiB
2026/11/26 21:53:56.395, 29 %, 44637 MiB
2026/11/26 21:53:57.395, 30 %, 44637 MiB
2026/11/26 21:53:58.396, 35 %, 44637 MiB
2026/11/26 21:53:59.396, 3 %, 44637 MiB
2026/11/26 21:54:00.396, 35 %, 44637 MiB
2026/11/26 21:54:01.397, 29 %, 44637 MiB
2026/11/26 21:54:02.397, 32 %, 44637 MiB
2026/11/26 21:54:03.398, 34 %, 44637 MiB
2026/11/26 21:54:04.398, 35 %, 44637 MiB
2026/11/26 21:54:05.399, 29 %, 44637 MiB
2026/11/26 21:54:06.399, 31 %, 44637 MiB
2026/11/26 21:54:07.399, 28 %, 44637 MiB
2026/11/26 21:54:08.400, 28 %, 44637 MiB
2026/11/26 21:54:09.400, 34 %, 44637 MiB
2026/11/26 21:54:10.400, 30 %, 44637 MiB
2026/11/26 21:54:11.401, 29 %, 44637 MiB
2026/11/26 21:54:12.401, 27 %, 44637 MiB
2026/11/26 21:54:13.401, 26 %, 44637 MiB
2026/11/26 21:54:14.402, 12 %, 44637 MiB
2026/11/26 21:54:15.402, 31 %, 44637 MiB
2026/11/26 21:54:16.403, 32 %, 44637 MiB
2026/11/26 21:54:17.403, 32 %, 44637 MiB
2026/11/26 21:54:18.403, 32 %, 44637 MiB
2026/11/26 21:54:19.404, 28 %, 44637 MiB
2026/11/26 21:54:20.404, 32 %, 44637 MiB
2026/11/26 21:54:21.405, 24 %, 44637 MiB
2026/11/26 21:54:22.405, 26 %, 44637 MiB
2026/11/26 21:54:23.406, 30 %, 44637 MiB
2026/11/26 21:54:24.406, 26 %, 44637 MiB
2026/11/26 21:54:25.406, 29 %, 44637 MiB
2026/11/26 21:54:26.407, 3 %, 44637 MiB
2026/11/26 21:54:27.407, 17 %, 44637 MiB
2026/11/26 21:54:28.408, 23 %, 44637 MiB
2026/11/26 21:54:29.408, 21 %, 44637 MiB
2026/11/26 21:54:30.408, 23 %, 44637 MiB
2026/11/26 21:54:31.409, 10 %, 44637 MiB
2026/11/26 21:54:32.409, 0 %, 44637 MiB
2026/11/26 21:54:33.410, 12 %, 44637 MiB
2026/11/26 21:54:34.410, 30 %, 44637 MiB
2026/11/26 21:54:35.410, 33 %, 44637 MiB
2026/11/26 21:54:36.411, 29 %, 44637 MiB
2026/11/26 21:54:37.411, 28 %, 44637 MiB
2026/11/26 21:54:38.411, 31 %, 44637 MiB
2026/11/26 21:54:39.412, 31 %, 44637 MiB
2026/11/26 21:54:40.412, 32 %, 44637 MiB
2026/11/26 21:54:41.413, 28 %, 44637 MiB
2026/11/26 21:54:42.413, 29 %, 44637 MiB
2026/11/26 21:54:43.414, 32 %, 44637 MiB
2026/11/26 21:54:44.414, 29 %, 44637 MiB
2026/11/26 21:54:45.414, 29 %, 44637 MiB
2026/11/26 21:54:46.415, 32 %, 44637 MiB
2026/11/26 21:54:47.415, 32 %, 44637 MiB
2026/11/26 21:54:48.416, 30 %, 44637 MiB
2026/11/26 21:54:49.416, 29 %, 44637 MiB
2026/11/26 21:54:50.416, 27 %, 44637 MiB
2026/11/26 21:54:51.417, 29 %, 44637 MiB
2026/11/26 21:54:52.417, 30 %, 44637 MiB
2026/11/26 21:54:53.418, 29 %, 44637 MiB
2026/11/26 21:54:54.418, 33 %, 44637 MiB
2026/11/26 21:54:55.419, 29 %, 44637 MiB
2026/11/26 21:54:56.420, 29 %, 44637 MiB
2026/11/26 21:54:57.420, 30 %, 44637 MiB
2026/11/26 21:54:58.421, 29 %, 44637 MiB
2026/11/26 21:54:59.421, 22 %, 44637 MiB
2026/11/26 21:55:00.421, 29 %, 44637 MiB
2026/11/26 21:55:01.422, 28 %, 44637 MiB
2026/11/26 21:55:02.424, 29 %, 44637 MiB
2026/11/26 21:55:03.425, 29 %, 44637 MiB
2026/11/26 21:55:04.425, 29 %, 44637 MiB
2026/11/26 21:55:05.426, 34 %, 44637 MiB
2026/11/26 21:55:06.426, 32 %, 44637 MiB
2026/11/26 21:55:07.426, 16 %, 44637 MiB
2026/11/26 21:55:08.427, 32 %, 44637 MiB
2026/11/26 21:55:09.427, 29 %, 44637 MiB
2026/11/26 21:55:10.428, 31 %, 44637 MiB
2026/11/26 21:55:11.428, 32 %, 44637 MiB
2026/11/26 21:55:12.429, 23 %, 44637 MiB
2026/11/26 21:55:13.429, 24 %, 44637 MiB
2026/11/26 21:55:14.430, 28 %, 44637 MiB
2026/11/26 21:55:15.430, 27 %, 44637 MiB
2026/11/26 21:55:16.430, 33 %, 44637 MiB
2026/11/26 21:55:17.430, 33 %, 44637 MiB
2026/11/26 21:55:18.431, 29 %, 44637 MiB
2026/11/26 21:55:19.431, 29 %, 44637 MiB
2026/11/26 21:55:20.432, 32 %, 44637 MiB
2026/11/26 21:55:21.432, 71 %, 44637 MiB
2026/11/26 21:55:22.432, 68 %, 44637 MiB
2026/11/26 21:55:23.433, 68 %, 44637 MiB
2026/11/26 21:55:24.433, 62 %, 44637 MiB
2026/11/26 21:55:25.434, 65 %, 44637 MiB
2026/11/26 21:55:26.434, 66 %, 44637 MiB
2026/11/26 21:55:27.435, 64 %, 44637 MiB
2026/11/26 21:55:28.435, 62 %, 44637 MiB
2026/11/26 21:55:29.436, 68 %, 44637 MiB
2026/11/26 21:55:30.436, 64 %, 44637 MiB
2026/11/26 21:55:31.436, 64 %, 44637 MiB
2026/11/26 21:55:32.437, 64 %, 44637 MiB
2026/11/26 21:55:33.437, 81 %, 44637 MiB
2026/11/26 21:55:34.438, 66 %, 44637 MiB
2026/11/26 21:55:35.438, 62 %, 44637 MiB
2026/11/26 21:55:36.438, 62 %, 44637 MiB
2026/11/26 21:55:37.439, 62 %, 44637 MiB
2026/11/26 21:55:38.439, 62 %, 44637 MiB
2026/11/26 21:55:39.440, 67 %, 44637 MiB
2026/11/26 21:55:40.440, 62 %, 44637 MiB
2026/11/26 21:55:41.441, 68 %, 44637 MiB
2026/11/26 21:55:42.441, 61 %, 44637 MiB
2026/11/26 21:55:43.442, 58 %, 44637 MiB
2026/11/26 21:55:44.442, 64 %, 44637 MiB
2026/11/26 21:55:45.442, 62 %, 44637 MiB
2026/11/26 21:55:46.443, 61 %, 44637 MiB
2026/11/26 21:55:47.443, 61 %, 44637 MiB
2026/11/26 21:55:48.444, 64 %, 44637 MiB
2026/11/26 21:55:49.444, 57 %, 44637 MiB
2026/11/26 21:55:50.445, 49 %, 44637 MiB
2026/11/26 21:55:51.445, 46 %, 44637 MiB
2026/11/26 21:55:52.445, 61 %, 44637 MiB
2026/11/26 21:55:53.446, 62 %, 44637 MiB
2026/11/26 21:55:54.446, 59 %, 44637 MiB
2026/11/26 21:55:55.448, 61 %, 44637 MiB
2026/11/26 21:55:56.448, 62 %, 44637 MiB
2026/11/26 21:55:57.448, 53 %, 44637 MiB
2026/11/26 21:55:58.449, 52 %, 44637 MiB
2026/11/26 21:55:59.449, 63 %, 44637 MiB
2026/11/26 21:56:00.449, 61 %, 44637 MiB
2026/11/26 21:56:01.450, 61 %, 44637 MiB
2026/11/26 21:56:02.450, 61 %, 44637 MiB
2026/11/26 21:56:03.451, 61 %, 44637 MiB
2026/11/26 21:56:04.451, 60 %, 44637 MiB
2026/11/26 21:56:05.452, 62 %, 44637 MiB
2026/11/26 21:56:06.452, 62 %, 44637 MiB
2026/11/26 21:56:07.452, 77 %, 44637 MiB
2026/11/26 21:56:08.453, 53 %, 44637 MiB
2026/11/26 21:56:09.453, 61 %, 44637 MiB
2026/11/26 21:56:10.454, 62 %, 44637 MiB
2026/11/26 21:56:11.454, 69 %, 44637 MiB
2026/11/26 21:56:12.455, 64 %, 44637 MiB
2026/11/26 21:56:13.455, 64 %, 44637 MiB
2026/11/26 21:56:14.455, 61 %, 44637 MiB
2026/11/26 21:56:15.456, 68 %, 44637 MiB
2026/11/26 21:56:16.456, 62 %, 44637 MiB
2026/11/26 21:56:17.456, 64 %, 44637 MiB
2026/11/26 21:56:18.457, 75 %, 44637 MiB
2026/11/26 21:56:19.457, 64 %, 44637 MiB
2026/11/26 21:56:20.458, 62 %, 44637 MiB
2026/11/26 21:56:21.458, 62 %, 44637 MiB
2026/11/26 21:56:22.458, 62 %, 44637 MiB
2026/11/26 21:56:23.459, 66 %, 44637 MiB
2026/11/26 21:56:24.459, 63 %, 44637 MiB
2026/11/26 21:56:25.460, 61 %, 44637 MiB
2026/11/26 21:56:26.460, 61 %, 44637 MiB
2026/11/26 21:56:27.460, 65 %, 44637 MiB
2026/11/26 21:56:28.461, 63 %, 44637 MiB
2026/11/26 21:56:29.461, 69 %, 44637 MiB
2026/11/26 21:56:30.462, 63 %, 44637 MiB
2026/11/26 21:56:31.462, 63 %, 44637 MiB
2026/11/26 21:56:32.463, 65 %, 44637 MiB
2026/11/26 21:56:33.463, 65 %, 44637 MiB
2026/11/26 21:56:34.463, 62 %, 44637 MiB
2026/11/26 21:56:35.464, 62 %, 44637 MiB
2026/11/26 21:56:36.464, 67 %, 44637 MiB
2026/11/26 21:56:37.465, 62 %, 44637 MiB
2026/11/26 21:56:38.465, 60 %, 44637 MiB
2026/11/26 21:56:39.466, 62 %, 44637 MiB
2026/11/26 21:56:40.466, 62 %, 44637 MiB
2026/11/26 21:56:41.466, 70 %, 44637 MiB
2026/11/26 21:56:42.467, 61 %, 44637 MiB
2026/11/26 21:56:43.467, 65 %, 44637 MiB
2026/11/26 21:56:44.467, 63 %, 44637 MiB
2026/11/26 21:56:45.468, 65 %, 44637 MiB
2026/11/26 21:56:46.468, 64 %, 44637 MiB
2026/11/26 21:56:47.469, 59 %, 44637 MiB
2026/11/26 21:56:48.469, 59 %, 44637 MiB
2026/11/26 21:56:49.469, 67 %, 44637 MiB
2026/11/26 21:56:50.470, 66 %, 44637 MiB
2026/11/26 21:56:51.470, 67 %, 44637 MiB
2026/11/26 21:56:52.471, 67 %, 44637 MiB
2026/11/26 21:56:53.472, 63 %, 44637 MiB
2026/11/26 21:56:54.472, 64 %, 44637 MiB
2026/11/26 21:56:55.473, 55 %, 44637 MiB
2026/11/26 21:56:56.473, 61 %, 44637 MiB
2026/11/26 21:56:57.473, 61 %, 44637 MiB
2026/11/26 21:56:58.474, 65 %, 44637 MiB
2026/11/26 21:56:59.474, 64 %, 44637 MiB
2026/11/26 21:57:00.475, 66 %, 44637 MiB
2026/11/26 21:57:01.475, 62 %, 44637 MiB
2026/11/26 21:57:02.476, 63 %, 44637 MiB
2026/11/26 21:57:03.476, 44 %, 44637 MiB
2026/11/26 21:57:04.476, 63 %, 44637 MiB
2026/11/26 21:57:05.477, 62 %, 44637 MiB
2026/11/26 21:57:06.477, 63 %, 44637 MiB
2026/11/26 21:57:07.477, 64 %, 44637 MiB
2026/11/26 21:57:08.478, 62 %, 44637 MiB
2026/11/26 21:57:09.478, 62 %, 44637 MiB
2026/11/26 21:57:10.479, 62 %, 44637 MiB
2026/11/26 21:57:11.479, 61 %, 44637 MiB
2026/11/26 21:57:12.480, 63 %, 44637 MiB
2026/11/26 21:57:13.480, 67 %, 44637 MiB
2026/11/26 21:57:14.480, 61 %, 44637 MiB
2026/11/26 21:57:15.481, 71 %, 44637 MiB
2026/11/26 21:57:16.481, 61 %, 44637 MiB
2026/11/26 21:57:17.481, 62 %, 44637 MiB
2026/11/26 21:57:18.482, 62 %, 44637 MiB
2026/11/26 21:57:19.482, 61 %, 44637 MiB
2026/11/26 21:57:20.483, 63 %, 44637 MiB
2026/11/26 21:57:21.483, 52 %, 44637 MiB
2026/11/26 21:57:22.483, 45 %, 44637 MiB
2026/11/26 21:57:23.484, 62 %, 44637 MiB
2026/11/26 21:57:24.484, 61 %, 44637 MiB
2026/11/26 21:57:25.485, 61 %, 44637 MiB
2026/11/26 21:57:26.485, 75 %, 44637 MiB
2026/11/26 21:57:27.485, 61 %, 44637 MiB
2026/11/26 21:57:28.486, 52 %, 44637 MiB
2026/11/26 21:57:29.486, 50 %, 44637 MiB
2026/11/26 21:57:30.487, 64 %, 44637 MiB
2026/11/26 21:57:31.487, 62 %, 44637 MiB
2026/11/26 21:57:32.487, 64 %, 44637 MiB
2026/11/26 21:57:33.488, 61 %, 44637 MiB
2026/11/26 21:57:34.488, 62 %, 44637 MiB
2026/11/26 21:57:35.488, 66 %, 44637 MiB
2026/11/26 21:57:36.489, 62 %, 44637 MiB
2026/11/26 21:57:37.490, 69 %, 44637 MiB
2026/11/26 21:57:38.490, 64 %, 44637 MiB
2026/11/26 21:57:39.491, 62 %, 44637 MiB
2026/11/26 21:57:40.491, 61 %, 44637 MiB
2026/11/26 21:57:41.491, 63 %, 44637 MiB
2026/11/26 21:57:42.492, 65 %, 44637 MiB
2026/11/26 21:57:43.492, 61 %, 44637 MiB
2026/11/26 21:57:44.493, 62 %, 44637 MiB
2026/11/26 21:57:45.493, 61 %, 44637 MiB
2026/11/26 21:57:46.493, 65 %, 44637 MiB
2026/11/26 21:57:47.494, 63 %, 44637 MiB
2026/11/26 21:57:48.494, 71 %, 44637 MiB
2026/11/26 21:57:49.495, 63 %, 44637 MiB
2026/11/26 21:57:50.495, 61 %, 44637 MiB
2026/11/26 21:57:51.495, 63 %, 44637 MiB
2026/11/26 21:57:52.496, 63 %, 44637 MiB
2026/11/26 21:57:53.496, 59 %, 44637 MiB
2026/11/26 21:57:54.497, 57 %, 44637 MiB
2026/11/26 21:57:55.497, 62 %, 44637 MiB
2026/11/26 21:57:56.498, 52 %, 44637 MiB
2026/11/26 21:57:57.498, 50 %, 44637 MiB
2026/11/26 21:57:58.499, 61 %, 44637 MiB
2026/11/26 21:57:59.499, 62 %, 44637 MiB
2026/11/26 21:58:00.499, 62 %, 44637 MiB
2026/11/26 21:58:01.500, 62 %, 44637 MiB
2026/11/26 21:58:02.500, 55 %, 44637 MiB
2026/11/26 21:58:03.500, 65 %, 44637 MiB
2026/11/26 21:58:04.501, 62 %, 44637 MiB
2026/11/26 21:58:05.501, 63 %, 44637 MiB
2026/11/26 21:58:06.502, 67 %, 44637 MiB
2026/11/26 21:58:07.502, 65 %, 44637 MiB
2026/11/26 21:58:08.502, 60 %, 44637 MiB
2026/11/26 21:58:09.503, 62 %, 44637 MiB
2026/11/26 21:58:10.503, 71 %, 44637 MiB
2026/11/26 21:58:11.504, 62 %, 44637 MiB
2026/11/26 21:58:12.504, 58 %, 44637 MiB
2026/11/26 21:58:13.504, 63 %, 44637 MiB
2026/11/26 21:58:14.505, 62 %, 44637 MiB
2026/11/26 21:58:15.505, 62 %, 44637 MiB
2026/11/26 21:58:16.506, 62 %, 44637 MiB
2026/11/26 21:58:17.506, 62 %, 44637 MiB
2026/11/26 21:58:18.506, 62 %, 44637 MiB
2026/11/26 21:58:19.507, 54 %, 44637 MiB
2026/11/26 21:58:20.508, 61 %, 44637 MiB
2026/11/26 21:58:21.508, 68 %, 44637 MiB
2026/11/26 21:58:22.508, 63 %, 44637 MiB
2026/11/26 21:58:23.509, 62 %, 44637 MiB
2026/11/26 21:58:24.509, 56 %, 44637 MiB
2026/11/26 21:58:25.512, 60 %, 44637 MiB
2026/11/26 21:58:26.512, 62 %, 44637 MiB
2026/11/26 21:58:27.512, 57 %, 44637 MiB
2026/11/26 21:58:28.513, 62 %, 44637 MiB
2026/11/26 21:58:29.513, 62 %, 44637 MiB
2026/11/26 21:58:30.514, 59 %, 44637 MiB
2026/11/26 21:58:31.514, 63 %, 44637 MiB
2026/11/26 21:58:32.514, 67 %, 44637 MiB
2026/11/26 21:58:33.515, 68 %, 44637 MiB
2026/11/26 21:58:34.515, 63 %, 44637 MiB
2026/11/26 21:58:35.516, 65 %, 44637 MiB
2026/11/26 21:58:36.516, 62 %, 44637 MiB
2026/11/26 21:58:37.516, 62 %, 44637 MiB
2026/11/26 21:58:38.516, 62 %, 44637 MiB
2026/11/26 21:58:39.517, 62 %, 44637 MiB
2026/11/26 21:58:40.517, 63 %, 44637 MiB
2026/11/26 21:58:41.518, 62 %, 44637 MiB
2026/11/26 21:58:42.518, 62 %, 44637 MiB
2026/11/26 21:58:43.518, 65 %, 44637 MiB
2026/11/26 21:58:44.519, 66 %, 44637 MiB
2026/11/26 21:58:45.519, 65 %, 44637 MiB
2026/11/26 21:58:46.520, 63 %, 44637 MiB
2026/11/26 21:58:47.520, 62 %, 44637 MiB
2026/11/26 21:58:48.520, 63 %, 44637 MiB
2026/11/26 21:58:49.521, 62 %, 44637 MiB
2026/11/26 21:58:50.521, 61 %, 44637 MiB
2026/11/26 21:58:51.522, 62 %, 44637 MiB
2026/11/26 21:58:52.522, 45 %, 44637 MiB
2026/11/26 21:58:53.522, 42 %, 44637 MiB
2026/11/26 21:58:54.523, 51 %, 44637 MiB
2026/11/26 21:58:55.523, 64 %, 44637 MiB
2026/11/26 21:58:56.524, 63 %, 44637 MiB
2026/11/26 21:58:57.524, 61 %, 44637 MiB
2026/11/26 21:58:58.524, 63 %, 44637 MiB
2026/11/26 21:58:59.525, 61 %, 44637 MiB
2026/11/26 21:59:00.525, 63 %, 44637 MiB
2026/11/26 21:59:01.526, 49 %, 44637 MiB
2026/11/26 21:59:02.526, 54 %, 44637 MiB
2026/11/26 21:59:03.526, 65 %, 44637 MiB
2026/11/26 21:59:04.527, 61 %, 44637 MiB
2026/11/26 21:59:05.527, 65 %, 44637 MiB
2026/11/26 21:59:06.528, 63 %, 44637 MiB
2026/11/26 21:59:07.528, 64 %, 44637 MiB
2026/11/26 21:59:08.528, 62 %, 44637 MiB
2026/11/26 21:59:09.529, 64 %, 44637 MiB
2026/11/26 21:59:10.529, 50 %, 44637 MiB
2026/11/26 21:59:11.530, 56 %, 44637 MiB
2026/11/26 21:59:12.530, 63 %, 44637 MiB
2026/11/26 21:59:13.531, 57 %, 44637 MiB
2026/11/26 21:59:14.531, 61 %, 44637 MiB
2026/11/26 21:59:15.531, 61 %, 44637 MiB
2026/11/26 21:59:16.532, 66 %, 44637 MiB
2026/11/26 21:59:17.532, 61 %, 44637 MiB
2026/11/26 21:59:18.533, 60 %, 44637 MiB
2026/11/26 21:59:19.533, 53 %, 44637 MiB
2026/11/26 21:59:20.533, 62 %, 44637 MiB
2026/11/26 21:59:21.534, 62 %, 44637 MiB
2026/11/26 21:59:22.534, 61 %, 44637 MiB
2026/11/26 21:59:23.534, 62 %, 44637 MiB
2026/11/26 21:59:24.535, 60 %, 44637 MiB
2026/11/26 21:59:25.536, 61 %, 44637 MiB
2026/11/26 21:59:26.536, 62 %, 44637 MiB
2026/11/26 21:59:27.537, 65 %, 44637 MiB
2026/11/26 21:59:28.537, 64 %, 44637 MiB
2026/11/26 21:59:29.537, 74 %, 44637 MiB
2026/11/26 21:59:30.538, 62 %, 44637 MiB
2026/11/26 21:59:31.538, 63 %, 44637 MiB
2026/11/26 21:59:32.538, 61 %, 44637 MiB
2026/11/26 21:59:33.539, 65 %, 44637 MiB
2026/11/26 21:59:34.539, 62 %, 44637 MiB
2026/11/26 21:59:35.540, 62 %, 44637 MiB
2026/11/26 21:59:36.540, 62 %, 44637 MiB
2026/11/26 21:59:37.541, 66 %, 44637 MiB
2026/11/26 21:59:38.541, 64 %, 44637 MiB
2026/11/26 21:59:39.541, 52 %, 44637 MiB
2026/11/26 21:59:40.542, 72 %, 44637 MiB
2026/11/26 21:59:41.542, 62 %, 44637 MiB
2026/11/26 21:59:42.543, 57 %, 44637 MiB
2026/11/26 21:59:43.543, 60 %, 44637 MiB
2026/11/26 21:59:44.544, 67 %, 44637 MiB
2026/11/26 21:59:45.544, 63 %, 44637 MiB
2026/11/26 21:59:46.544, 58 %, 44637 MiB
2026/11/26 21:59:47.545, 54 %, 44637 MiB
2026/11/26 21:59:48.545, 62 %, 44637 MiB
2026/11/26 21:59:49.546, 61 %, 44637 MiB
2026/11/26 21:59:50.546, 62 %, 44637 MiB
2026/11/26 21:59:51.546, 74 %, 44637 MiB
2026/11/26 21:59:52.547, 62 %, 44637 MiB
2026/11/26 21:59:53.547, 58 %, 44637 MiB
2026/11/26 21:59:54.548, 62 %, 44637 MiB
2026/11/26 21:59:55.548, 62 %, 44637 MiB
2026/11/26 21:59:56.548, 64 %, 44637 MiB
2026/11/26 21:59:57.549, 61 %, 44637 MiB
2026/11/26 21:59:58.549, 62 %, 44637 MiB
2026/11/26 21:59:59.550, 67 %, 44637 MiB
2026/11/26 22:00:00.550, 61 %, 44637 MiB
2026/11/26 22:00:01.551, 59 %, 44637 MiB
2026/11/26 22:00:02.551, 49 %, 44637 MiB
2026/11/26 22:00:03.551, 64 %, 44637 MiB
2026/11/26 22:00:04.552, 63 %, 44637 MiB
2026/11/26 22:00:05.552, 66 %, 44637 MiB
2026/11/26 22:00:06.553, 64 %, 44637 MiB
2026/11/26 22:00:07.553, 66 %, 44637 MiB
2026/11/26 22:00:08.554, 65 %, 44637 MiB
2026/11/26 22:00:09.554, 100 %, 0 MiB
2026/11/26 22:00:10.555, 0 %, 0 MiB
2026/11/26 22:00:11.555, 0 %, 0 MiB
2026/11/26 22:00:12.555, 0 %, 0 MiB
2026/11/26 22:00:13.556, 0 %, 0 MiB
2026/11/26 22:00:14.556, 0 %, 0 MiB
2026/11/26 22:00:15.556, 0 %, 0 MiB
2026/11/26 22:00:16.557, 0 %, 0 MiB
2026/11/26 22:00:17.557, 0 %, 0 MiB
2026/11/26 22:00:18.557, 0 %, 0 MiB
2026/11/26 22:00:19.558, 0 %, 3 MiB
2026/11/26 22:00:20.590, 0 %, 529 MiB
2026/11/26 22:00:21.590, 0 %, 1103 MiB
2026/11/26 22:00:22.590, 0 %, 1103 MiB
2026/11/26 22:00:23.591, 0 %, 1103 MiB
2026/11/26 22:00:24.591, 0 %, 1103 MiB
2026/11/26 22:00:25.592, 0 %, 1103 MiB
2026/11/26 22:00:26.593, 0 %, 1103 MiB
2026/11/26 22:00:27.593, 0 %, 1103 MiB
2026/11/26 22:00:28.593, 43 %, 11063 MiB
2026/11/26 22:00:29.594, 48 %, 1139 MiB
2026/11/26 22:00:30.594, 0 %, 34607 MiB
2026/11/26 22:00:31.594, 5 %, 34771 MiB
2026/11/26 22:00:32.595, 13 %, 34905 MiB
2026/11/26 22:00:33.595, 0 %, 44705 MiB
2026/11/26 22:00:34.596, 0 %, 44705 MiB
2026/11/26 22:00:35.596, 0 %, 44705 MiB
2026/11/26 22:00:36.596, 0 %, 44705 MiB
2026/11/26 22:00:37.597, 26 %, 44709 MiB
2026/11/26 22:00:38.597, 21 %, 44709 MiB
2026/11/26 22:00:39.598, 16 %, 44709 MiB
2026/11/26 22:00:40.598, 16 %, 44709 MiB
2026/11/26 22:00:41.599, 26 %, 44709 MiB
2026/11/26 22:00:42.599, 20 %, 44709 MiB
2026/11/26 22:00:43.601, 9 %, 44709 MiB
2026/11/26 22:00:44.601, 13 %, 44709 MiB
2026/11/26 22:00:45.601, 5 %, 44709 MiB
2026/11/26 22:00:46.602, 0 %, 44709 MiB
2026/11/26 22:00:47.602, 0 %, 44709 MiB
2026/11/26 22:00:48.603, 14 %, 44709 MiB
2026/11/26 22:00:49.603, 34 %, 44709 MiB
2026/11/26 22:00:50.603, 5 %, 44709 MiB
2026/11/26 22:00:51.604, 30 %, 44709 MiB
2026/11/26 22:00:52.604, 31 %, 44709 MiB
2026/11/26 22:00:53.604, 25 %, 44709 MiB
2026/11/26 22:00:54.605, 25 %, 44709 MiB
2026/11/26 22:00:55.605, 0 %, 44709 MiB
2026/11/26 22:00:56.606, 28 %, 44709 MiB
2026/11/26 22:00:57.606, 25 %, 44709 MiB
2026/11/26 22:00:58.607, 24 %, 44709 MiB
2026/11/26 22:00:59.607, 27 %, 44709 MiB
2026/11/26 22:01:00.608, 22 %, 44709 MiB
2026/11/26 22:01:01.608, 32 %, 44709 MiB
2026/11/26 22:01:02.609, 22 %, 44709 MiB
2026/11/26 22:01:03.609, 23 %, 44709 MiB
2026/11/26 22:01:04.609, 31 %, 44709 MiB
2026/11/26 22:01:05.610, 29 %, 44709 MiB
2026/11/26 22:01:06.610, 23 %, 44709 MiB
2026/11/26 22:01:07.611, 28 %, 44709 MiB
2026/11/26 22:01:08.611, 18 %, 44709 MiB
2026/11/26 22:01:09.612, 25 %, 44709 MiB
2026/11/26 22:01:10.612, 26 %, 44709 MiB
2026/11/26 22:01:11.612, 31 %, 44709 MiB
2026/11/26 22:01:12.613, 35 %, 44709 MiB
2026/11/26 22:01:13.613, 33 %, 44709 MiB
2026/11/26 22:01:14.613, 22 %, 44709 MiB
2026/11/26 22:01:15.614, 33 %, 44709 MiB
2026/11/26 22:01:16.614, 18 %, 44709 MiB
2026/11/26 22:01:17.615, 0 %, 44709 MiB
2026/11/26 22:01:18.615, 29 %, 44709 MiB
2026/11/26 22:01:19.615, 26 %, 44709 MiB
2026/11/26 22:01:20.616, 23 %, 44709 MiB
2026/11/26 22:01:21.616, 31 %, 44709 MiB
2026/11/26 22:01:22.617, 11 %, 44709 MiB
2026/11/26 22:01:23.618, 13 %, 44709 MiB
2026/11/26 22:01:24.618, 14 %, 44709 MiB
2026/11/26 22:01:25.618, 25 %, 44709 MiB
2026/11/26 22:01:26.619, 18 %, 44709 MiB
2026/11/26 22:01:27.619, 31 %, 44709 MiB
2026/11/26 22:01:28.621, 18 %, 44709 MiB
2026/11/26 22:01:29.621, 31 %, 44709 MiB
2026/11/26 22:01:30.621, 25 %, 44709 MiB
2026/11/26 22:01:31.622, 37 %, 44709 MiB
2026/11/26 22:01:32.622, 21 %, 44709 MiB
2026/11/26 22:01:33.623, 30 %, 44709 MiB
2026/11/26 22:01:34.623, 18 %, 44709 MiB
2026/11/26 22:01:35.623, 15 %, 44709 MiB
2026/11/26 22:01:36.624, 18 %, 44709 MiB
2026/11/26 22:01:37.624, 14 %, 44709 MiB
2026/11/26 22:01:38.624, 21 %, 44709 MiB
2026/11/26 22:01:39.625, 12 %, 44709 MiB
2026/11/26 22:01:40.625, 16 %, 44709 MiB
2026/11/26 22:01:41.626, 20 %, 44709 MiB
2026/11/26 22:01:42.626, 3 %, 44709 MiB
2026/11/26 22:01:43.626, 22 %, 44709 MiB
2026/11/26 22:01:44.627, 11 %, 44709 MiB
2026/11/26 22:01:45.627, 21 %, 44709 MiB
2026/11/26 22:01:46.628, 0 %, 44709 MiB
2026/11/26 22:01:47.628, 0 %, 44709 MiB
2026/11/26 22:01:48.629, 23 %, 44709 MiB
2026/11/26 22:01:49.629, 38 %, 44709 MiB
2026/11/26 22:01:50.629, 0 %, 44709 MiB
2026/11/26 22:01:51.630, 22 %, 44709 MiB
2026/11/26 22:01:52.630, 11 %, 44709 MiB
2026/11/26 22:01:53.630, 32 %, 44709 MiB
2026/11/26 22:01:54.631, 25 %, 44709 MiB
2026/11/26 22:01:55.631, 16 %, 44709 MiB
2026/11/26 22:01:56.632, 28 %, 44709 MiB
2026/11/26 22:01:57.632, 21 %, 44709 MiB
2026/11/26 22:01:58.632, 31 %, 44709 MiB
2026/11/26 22:01:59.633, 24 %, 44709 MiB
2026/11/26 22:02:00.633, 3 %, 44709 MiB
2026/11/26 22:02:01.634, 28 %, 44709 MiB
2026/11/26 22:02:02.634, 22 %, 44709 MiB
2026/11/26 22:02:03.634, 16 %, 44709 MiB
2026/11/26 22:02:04.635, 24 %, 44709 MiB
2026/11/26 22:02:05.635, 30 %, 44709 MiB
2026/11/26 22:02:06.635, 20 %, 44709 MiB
2026/11/26 22:02:07.636, 34 %, 44709 MiB
2026/11/26 22:02:08.636, 35 %, 44709 MiB
2026/11/26 22:02:09.636, 32 %, 44709 MiB
2026/11/26 22:02:10.637, 32 %, 44709 MiB
2026/11/26 22:02:11.637, 24 %, 44709 MiB
2026/11/26 22:02:12.638, 19 %, 44709 MiB
2026/11/26 22:02:13.638, 21 %, 44709 MiB
2026/11/26 22:02:14.639, 24 %, 44709 MiB
2026/11/26 22:02:15.639, 3 %, 44709 MiB
2026/11/26 22:02:16.639, 24 %, 44709 MiB
2026/11/26 22:02:17.640, 23 %, 44709 MiB
2026/11/26 22:02:18.640, 22 %, 44709 MiB
2026/11/26 22:02:19.640, 28 %, 44709 MiB
2026/11/26 22:02:20.641, 29 %, 44709 MiB
2026/11/26 22:02:21.641, 27 %, 44709 MiB
2026/11/26 22:02:22.642, 14 %, 44709 MiB
2026/11/26 22:02:23.642, 14 %, 44709 MiB
2026/11/26 22:02:24.642, 31 %, 44709 MiB
2026/11/26 22:02:25.643, 24 %, 44709 MiB
2026/11/26 22:02:26.644, 36 %, 44709 MiB
2026/11/26 22:02:27.644, 31 %, 44709 MiB
2026/11/26 22:02:28.645, 35 %, 44709 MiB
2026/11/26 22:02:29.645, 28 %, 44709 MiB
2026/11/26 22:02:30.648, 25 %, 44709 MiB
2026/11/26 22:02:31.649, 22 %, 44709 MiB
2026/11/26 22:02:32.649, 22 %, 44709 MiB
2026/11/26 22:02:33.650, 11 %, 44709 MiB
2026/11/26 22:02:34.650, 11 %, 44709 MiB
2026/11/26 22:02:35.651, 11 %, 44709 MiB
2026/11/26 22:02:36.651, 15 %, 44709 MiB
2026/11/26 22:02:37.652, 28 %, 44709 MiB
2026/11/26 22:02:38.652, 22 %, 44709 MiB
2026/11/26 22:02:39.652, 28 %, 44709 MiB
2026/11/26 22:02:40.653, 21 %, 44709 MiB
2026/11/26 22:02:41.653, 29 %, 44709 MiB
2026/11/26 22:02:42.654, 32 %, 44709 MiB
2026/11/26 22:02:43.654, 26 %, 44709 MiB
2026/11/26 22:02:44.654, 38 %, 44709 MiB
2026/11/26 22:02:45.655, 26 %, 44709 MiB
2026/11/26 22:02:46.655, 24 %, 44709 MiB
2026/11/26 22:02:47.656, 0 %, 44709 MiB
2026/11/26 22:02:48.656, 31 %, 44709 MiB
2026/11/26 22:02:49.656, 29 %, 44709 MiB
2026/11/26 22:02:50.657, 32 %, 44709 MiB
2026/11/26 22:02:51.657, 25 %, 44709 MiB
2026/11/26 22:02:52.658, 26 %, 44709 MiB
2026/11/26 22:02:53.658, 28 %, 44709 MiB
2026/11/26 22:02:54.658, 29 %, 44709 MiB
2026/11/26 22:02:55.659, 33 %, 44709 MiB
2026/11/26 22:02:56.660, 37 %, 44709 MiB
2026/11/26 22:02:57.660, 26 %, 44709 MiB
2026/11/26 22:02:58.661, 28 %, 44709 MiB
2026/11/26 22:02:59.661, 39 %, 44709 MiB
2026/11/26 22:03:00.661, 23 %, 44709 MiB
2026/11/26 22:03:01.662, 25 %, 44709 MiB
2026/11/26 22:03:02.662, 23 %, 44709 MiB
2026/11/26 22:03:03.663, 18 %, 44709 MiB
2026/11/26 22:03:04.663, 30 %, 44709 MiB
2026/11/26 22:03:05.663, 27 %, 44709 MiB
2026/11/26 22:03:06.664, 30 %, 44709 MiB
2026/11/26 22:03:07.664, 27 %, 44709 MiB
2026/11/26 22:03:08.665, 27 %, 44709 MiB
2026/11/26 22:03:09.665, 25 %, 44709 MiB
2026/11/26 22:03:10.666, 24 %, 44709 MiB
2026/11/26 22:03:11.666, 28 %, 44709 MiB
2026/11/26 22:03:12.666, 24 %, 44709 MiB
2026/11/26 22:03:13.667, 25 %, 44709 MiB
2026/11/26 22:03:14.667, 38 %, 44709 MiB
2026/11/26 22:03:15.668, 24 %, 44709 MiB
2026/11/26 22:03:16.668, 27 %, 44709 MiB
2026/11/26 22:03:17.669, 30 %, 44709 MiB
2026/11/26 22:03:18.669, 28 %, 44709 MiB
2026/11/26 22:03:19.669, 29 %, 44709 MiB
2026/11/26 22:03:20.670, 22 %, 44709 MiB
2026/11/26 22:03:21.670, 25 %, 44709 MiB
2026/11/26 22:03:22.671, 29 %, 44709 MiB
2026/11/26 22:03:23.671, 55 %, 44709 MiB
2026/11/26 22:03:24.671, 0 %, 44709 MiB
2026/11/26 22:03:25.672, 79 %, 44709 MiB
2026/11/26 22:03:26.672, 78 %, 44709 MiB
2026/11/26 22:03:27.672, 58 %, 44709 MiB
2026/11/26 22:03:28.673, 73 %, 44709 MiB
2026/11/26 22:03:29.673, 72 %, 44709 MiB
2026/11/26 22:03:30.674, 72 %, 44709 MiB
2026/11/26 22:03:31.674, 72 %, 44709 MiB
2026/11/26 22:03:32.675, 62 %, 44709 MiB
2026/11/26 22:03:33.675, 71 %, 44709 MiB
2026/11/26 22:03:34.675, 72 %, 44709 MiB
2026/11/26 22:03:35.676, 72 %, 44709 MiB
2026/11/26 22:03:36.676, 53 %, 44709 MiB
2026/11/26 22:03:37.677, 50 %, 44709 MiB
2026/11/26 22:03:38.677, 71 %, 44709 MiB
2026/11/26 22:03:39.677, 65 %, 44709 MiB
2026/11/26 22:03:40.678, 53 %, 44709 MiB
2026/11/26 22:03:41.678, 66 %, 44709 MiB
2026/11/26 22:03:42.679, 58 %, 44709 MiB
2026/11/26 22:03:43.679, 72 %, 44709 MiB
2026/11/26 22:03:44.679, 72 %, 44709 MiB
2026/11/26 22:03:45.680, 54 %, 44709 MiB
2026/11/26 22:03:46.680, 64 %, 44709 MiB
2026/11/26 22:03:47.681, 71 %, 44709 MiB
2026/11/26 22:03:48.681, 60 %, 44709 MiB
2026/11/26 22:03:49.682, 66 %, 44709 MiB
2026/11/26 22:03:50.682, 72 %, 44709 MiB
2026/11/26 22:03:51.682, 54 %, 44709 MiB
2026/11/26 22:03:52.683, 49 %, 44709 MiB
2026/11/26 22:03:53.683, 36 %, 44709 MiB
2026/11/26 22:03:54.684, 54 %, 44709 MiB
2026/11/26 22:03:55.684, 69 %, 44709 MiB
2026/11/26 22:03:56.684, 66 %, 44709 MiB
2026/11/26 22:03:57.685, 72 %, 44709 MiB
2026/11/26 22:03:58.685, 67 %, 44709 MiB
2026/11/26 22:03:59.686, 55 %, 44709 MiB
2026/11/26 22:04:00.686, 69 %, 44709 MiB
2026/11/26 22:04:01.687, 71 %, 44709 MiB
2026/11/26 22:04:02.687, 68 %, 44709 MiB
2026/11/26 22:04:03.687, 70 %, 44709 MiB
2026/11/26 22:04:04.688, 71 %, 44709 MiB
2026/11/26 22:04:05.688, 55 %, 44709 MiB
2026/11/26 22:04:06.689, 62 %, 44709 MiB
2026/11/26 22:04:07.689, 72 %, 44709 MiB
2026/11/26 22:04:08.689, 69 %, 44709 MiB
2026/11/26 22:04:09.690, 77 %, 44709 MiB
2026/11/26 22:04:10.690, 60 %, 44709 MiB
2026/11/26 22:04:11.691, 58 %, 44709 MiB
2026/11/26 22:04:12.691, 69 %, 44709 MiB
2026/11/26 22:04:13.691, 79 %, 44709 MiB
2026/11/26 22:04:14.692, 74 %, 44709 MiB
2026/11/26 22:04:15.692, 71 %, 44709 MiB
2026/11/26 22:04:16.693, 11 %, 44709 MiB
2026/11/26 22:04:17.693, 23 %, 44709 MiB
2026/11/26 22:04:18.693, 25 %, 44709 MiB
2026/11/26 22:04:19.694, 31 %, 44709 MiB
2026/11/26 22:04:20.694, 72 %, 44709 MiB
2026/11/26 22:04:21.694, 40 %, 44709 MiB
2026/11/26 22:04:22.695, 15 %, 44709 MiB
2026/11/26 22:04:23.695, 13 %, 44709 MiB
2026/11/26 22:04:24.696, 64 %, 44709 MiB
2026/11/26 22:04:25.696, 53 %, 44709 MiB
2026/11/26 22:04:26.697, 50 %, 44709 MiB
2026/11/26 22:04:27.697, 33 %, 44709 MiB
2026/11/26 22:04:28.697, 0 %, 44709 MiB
2026/11/26 22:04:29.698, 0 %, 44709 MiB
2026/11/26 22:04:30.698, 14 %, 44709 MiB
2026/11/26 22:04:31.699, 41 %, 44709 MiB
2026/11/26 22:04:32.699, 71 %, 44709 MiB
2026/11/26 22:04:33.699, 54 %, 44709 MiB
2026/11/26 22:04:34.700, 72 %, 44709 MiB
2026/11/26 22:04:35.700, 53 %, 44709 MiB
2026/11/26 22:04:36.701, 70 %, 44709 MiB
2026/11/26 22:04:37.701, 66 %, 44709 MiB
2026/11/26 22:04:38.701, 54 %, 44709 MiB
2026/11/26 22:04:39.702, 65 %, 44709 MiB
2026/11/26 22:04:40.702, 72 %, 44709 MiB
2026/11/26 22:04:41.703, 69 %, 44709 MiB
2026/11/26 22:04:42.703, 55 %, 44709 MiB
2026/11/26 22:04:43.703, 63 %, 44709 MiB
2026/11/26 22:04:44.704, 67 %, 44709 MiB
2026/11/26 22:04:45.704, 54 %, 44709 MiB
2026/11/26 22:04:46.705, 65 %, 44709 MiB
2026/11/26 22:04:47.705, 69 %, 44709 MiB
2026/11/26 22:04:48.705, 54 %, 44709 MiB
2026/11/26 22:04:49.706, 70 %, 44709 MiB
2026/11/26 22:04:50.706, 56 %, 44709 MiB
2026/11/26 22:04:51.707, 71 %, 44709 MiB
2026/11/26 22:04:52.707, 69 %, 44709 MiB
2026/11/26 22:04:53.707, 66 %, 44709 MiB
2026/11/26 22:04:54.708, 68 %, 44709 MiB
2026/11/26 22:04:55.708, 56 %, 44709 MiB
2026/11/26 22:04:56.709, 57 %, 44709 MiB
2026/11/26 22:04:57.709, 67 %, 44709 MiB
2026/11/26 22:04:58.710, 67 %, 44709 MiB
2026/11/26 22:04:59.710, 68 %, 44709 MiB
2026/11/26 22:05:00.710, 74 %, 44709 MiB
2026/11/26 22:05:01.711, 64 %, 44709 MiB
2026/11/26 22:05:02.711, 61 %, 44709 MiB
2026/11/26 22:05:03.712, 63 %, 44709 MiB
2026/11/26 22:05:04.712, 70 %, 44709 MiB
2026/11/26 22:05:05.712, 61 %, 44709 MiB
2026/11/26 22:05:06.713, 53 %, 44709 MiB
2026/11/26 22:05:07.713, 71 %, 44709 MiB
2026/11/26 22:05:08.714, 72 %, 44709 MiB
2026/11/26 22:05:09.714, 71 %, 44709 MiB
2026/11/26 22:05:10.714, 60 %, 44709 MiB
2026/11/26 22:05:11.715, 58 %, 44709 MiB
2026/11/26 22:05:12.717, 53 %, 44709 MiB
2026/11/26 22:05:13.717, 54 %, 44709 MiB
2026/11/26 22:05:14.718, 65 %, 44709 MiB
2026/11/26 22:05:15.718, 65 %, 44709 MiB
2026/11/26 22:05:16.718, 72 %, 44709 MiB
2026/11/26 22:05:17.719, 67 %, 44709 MiB
2026/11/26 22:05:18.719, 59 %, 44709 MiB
2026/11/26 22:05:19.719, 71 %, 44709 MiB
2026/11/26 22:05:20.720, 71 %, 44709 MiB
2026/11/26 22:05:21.720, 69 %, 44709 MiB
2026/11/26 22:05:22.721, 66 %, 44709 MiB
2026/11/26 22:05:23.721, 62 %, 44709 MiB
2026/11/26 22:05:24.721, 54 %, 44709 MiB
2026/11/26 22:05:25.724, 54 %, 44709 MiB
2026/11/26 22:05:26.725, 64 %, 44709 MiB
2026/11/26 22:05:27.725, 71 %, 44709 MiB
2026/11/26 22:05:28.726, 61 %, 44709 MiB
2026/11/26 22:05:29.726, 66 %, 44709 MiB
2026/11/26 22:05:30.726, 71 %, 44709 MiB
2026/11/26 22:05:31.727, 71 %, 44709 MiB
2026/11/26 22:05:32.727, 54 %, 44709 MiB
2026/11/26 22:05:33.727, 70 %, 44709 MiB
2026/11/26 22:05:34.728, 71 %, 44709 MiB
2026/11/26 22:05:35.728, 59 %, 44709 MiB
2026/11/26 22:05:36.728, 54 %, 44709 MiB
2026/11/26 22:05:37.729, 66 %, 44709 MiB
2026/11/26 22:05:38.729, 58 %, 44709 MiB
2026/11/26 22:05:39.730, 71 %, 44709 MiB
2026/11/26 22:05:40.730, 71 %, 44709 MiB
2026/11/26 22:05:41.730, 63 %, 44709 MiB
2026/11/26 22:05:42.731, 54 %, 44709 MiB
2026/11/26 22:05:43.731, 54 %, 44709 MiB
2026/11/26 22:05:44.732, 65 %, 44709 MiB
2026/11/26 22:05:45.732, 53 %, 44709 MiB
2026/11/26 22:05:46.733, 67 %, 44709 MiB
2026/11/26 22:05:47.733, 67 %, 44709 MiB
2026/11/26 22:05:48.733, 66 %, 44709 MiB
2026/11/26 22:05:49.734, 65 %, 44709 MiB
2026/11/26 22:05:50.734, 70 %, 44709 MiB
2026/11/26 22:05:51.735, 68 %, 44709 MiB
2026/11/26 22:05:52.735, 62 %, 44709 MiB
2026/11/26 22:05:53.735, 61 %, 44709 MiB
2026/11/26 22:05:54.736, 53 %, 44709 MiB
2026/11/26 22:05:55.738, 55 %, 44709 MiB
2026/11/26 22:05:56.738, 71 %, 44709 MiB
2026/11/26 22:05:57.739, 71 %, 44709 MiB
2026/11/26 22:05:58.739, 69 %, 44709 MiB
2026/11/26 22:05:59.739, 61 %, 44709 MiB
2026/11/26 22:06:00.740, 55 %, 44709 MiB
2026/11/26 22:06:01.740, 70 %, 44709 MiB
2026/11/26 22:06:02.740, 70 %, 44709 MiB
2026/11/26 22:06:03.741, 70 %, 44709 MiB
2026/11/26 22:06:04.741, 53 %, 44709 MiB
2026/11/26 22:06:05.742, 53 %, 44709 MiB
2026/11/26 22:06:06.742, 29 %, 44709 MiB
2026/11/26 22:06:07.742, 34 %, 44709 MiB
2026/11/26 22:06:08.743, 26 %, 44709 MiB
2026/11/26 22:06:09.743, 21 %, 44709 MiB
2026/11/26 22:06:10.744, 29 %, 44709 MiB
2026/11/26 22:06:11.744, 23 %, 44709 MiB
2026/11/26 22:06:12.744, 21 %, 44709 MiB
2026/11/26 22:06:13.745, 28 %, 44709 MiB
2026/11/26 22:06:14.745, 28 %, 44709 MiB
2026/11/26 22:06:15.746, 28 %, 44709 MiB
2026/11/26 22:06:16.746, 28 %, 44709 MiB
2026/11/26 22:06:17.746, 71 %, 44709 MiB
2026/11/26 22:06:18.747, 71 %, 44709 MiB
2026/11/26 22:06:19.747, 71 %, 44709 MiB
2026/11/26 22:06:20.748, 71 %, 44709 MiB
2026/11/26 22:06:21.748, 69 %, 44709 MiB
2026/11/26 22:06:22.748, 56 %, 44709 MiB
2026/11/26 22:06:23.749, 69 %, 44709 MiB
2026/11/26 22:06:24.749, 71 %, 44709 MiB
2026/11/26 22:06:25.749, 63 %, 44709 MiB
2026/11/26 22:06:26.750, 57 %, 44709 MiB
2026/11/26 22:06:27.750, 70 %, 44709 MiB
2026/11/26 22:06:28.750, 71 %, 44709 MiB
2026/11/26 22:06:29.751, 70 %, 44709 MiB
2026/11/26 22:06:30.751, 71 %, 44709 MiB
2026/11/26 22:06:31.752, 54 %, 44709 MiB
2026/11/26 22:06:32.752, 70 %, 44709 MiB
2026/11/26 22:06:33.752, 65 %, 44709 MiB
2026/11/26 22:06:34.753, 77 %, 44709 MiB
2026/11/26 22:06:35.753, 61 %, 44709 MiB
2026/11/26 22:06:36.754, 66 %, 44709 MiB
2026/11/26 22:06:37.754, 3 %, 44709 MiB
2026/11/26 22:06:38.754, 76 %, 44709 MiB
2026/11/26 22:06:39.755, 66 %, 44709 MiB
2026/11/26 22:06:40.755, 67 %, 44709 MiB
2026/11/26 22:06:41.756, 66 %, 44709 MiB
2026/11/26 22:06:42.756, 71 %, 44709 MiB
2026/11/26 22:06:43.757, 65 %, 44709 MiB
2026/11/26 22:06:44.757, 64 %, 44709 MiB
2026/11/26 22:06:45.757, 32 %, 44709 MiB
2026/11/26 22:06:46.758, 9 %, 44709 MiB
2026/11/26 22:06:47.758, 6 %, 44709 MiB
2026/11/26 22:06:48.758, 35 %, 44709 MiB
2026/11/26 22:06:49.759, 53 %, 44709 MiB
2026/11/26 22:06:50.759, 63 %, 44709 MiB
2026/11/26 22:06:51.760, 70 %, 44709 MiB
2026/11/26 22:06:52.760, 67 %, 44709 MiB
2026/11/26 22:06:53.761, 60 %, 44709 MiB
2026/11/26 22:06:54.761, 54 %, 44709 MiB
2026/11/26 22:06:55.761, 65 %, 44709 MiB
2026/11/26 22:06:56.762, 70 %, 44709 MiB
2026/11/26 22:06:57.762, 71 %, 44709 MiB
2026/11/26 22:06:58.762, 57 %, 44709 MiB
2026/11/26 22:06:59.763, 53 %, 44709 MiB
2026/11/26 22:07:00.763, 71 %, 44709 MiB
2026/11/26 22:07:01.764, 70 %, 44709 MiB
2026/11/26 22:07:02.764, 71 %, 44709 MiB
2026/11/26 22:07:03.764, 71 %, 44709 MiB
2026/11/26 22:07:04.765, 71 %, 44709 MiB
2026/11/26 22:07:05.765, 71 %, 44709 MiB
2026/11/26 22:07:06.767, 71 %, 44709 MiB
2026/11/26 22:07:07.767, 71 %, 44709 MiB
2026/11/26 22:07:08.768, 71 %, 44709 MiB
2026/11/26 22:07:09.768, 71 %, 44709 MiB
2026/11/26 22:07:10.769, 58 %, 44709 MiB
2026/11/26 22:07:11.769, 54 %, 44709 MiB
2026/11/26 22:07:12.770, 0 %, 44709 MiB
2026/11/26 22:07:13.770, 0 %, 44709 MiB
2026/11/26 22:07:14.770, 16 %, 44709 MiB
2026/11/26 22:07:15.771, 54 %, 44709 MiB
2026/11/26 22:07:16.771, 66 %, 44709 MiB
2026/11/26 22:07:17.772, 18 %, 44709 MiB
2026/11/26 22:07:18.772, 23 %, 44709 MiB
2026/11/26 22:07:19.772, 37 %, 44709 MiB
2026/11/26 22:07:20.773, 54 %, 44709 MiB
2026/11/26 22:07:21.773, 59 %, 44709 MiB
2026/11/26 22:07:22.773, 66 %, 44709 MiB
2026/11/26 22:07:23.774, 66 %, 44709 MiB
2026/11/26 22:07:24.774, 67 %, 44709 MiB
2026/11/26 22:07:25.775, 64 %, 44709 MiB
2026/11/26 22:07:26.775, 67 %, 44709 MiB
2026/11/26 22:07:27.775, 72 %, 44709 MiB
2026/11/26 22:07:28.776, 62 %, 44709 MiB
2026/11/26 22:07:29.776, 61 %, 44709 MiB
2026/11/26 22:07:30.777, 71 %, 44709 MiB
2026/11/26 22:07:31.777, 55 %, 44709 MiB
2026/11/26 22:07:32.777, 66 %, 44709 MiB
2026/11/26 22:07:33.778, 57 %, 44709 MiB
2026/11/26 22:07:34.778, 71 %, 44709 MiB
2026/11/26 22:07:35.778, 58 %, 44709 MiB
2026/11/26 22:07:36.779, 72 %, 44709 MiB
2026/11/26 22:07:37.779, 57 %, 44709 MiB
2026/11/26 22:07:38.779, 70 %, 44709 MiB
2026/11/26 22:07:39.780, 58 %, 44709 MiB
2026/11/26 22:07:40.780, 67 %, 44709 MiB
2026/11/26 22:07:41.781, 71 %, 44709 MiB
2026/11/26 22:07:42.781, 53 %, 44709 MiB
2026/11/26 22:07:43.782, 62 %, 44709 MiB
2026/11/26 22:07:44.782, 67 %, 44709 MiB
2026/11/26 22:07:45.783, 71 %, 44709 MiB
2026/11/26 22:07:46.783, 63 %, 44709 MiB
2026/11/26 22:07:47.784, 56 %, 44709 MiB
2026/11/26 22:07:48.784, 71 %, 44709 MiB
2026/11/26 22:07:49.784, 71 %, 44709 MiB
2026/11/26 22:07:50.785, 55 %, 44709 MiB
2026/11/26 22:07:51.789, 54 %, 44709 MiB
2026/11/26 22:07:52.789, 68 %, 44709 MiB
2026/11/26 22:07:53.790, 72 %, 44709 MiB
2026/11/26 22:07:54.790, 71 %, 44709 MiB
2026/11/26 22:07:55.790, 70 %, 44709 MiB
2026/11/26 22:07:56.791, 71 %, 44709 MiB
2026/11/26 22:07:57.791, 71 %, 44709 MiB
2026/11/26 22:07:58.791, 65 %, 44709 MiB
2026/11/26 22:07:59.792, 62 %, 44709 MiB
2026/11/26 22:08:00.792, 54 %, 44709 MiB
2026/11/26 22:08:01.793, 54 %, 44709 MiB
2026/11/26 22:08:02.793, 67 %, 44709 MiB
2026/11/26 22:08:03.793, 68 %, 44709 MiB
2026/11/26 22:08:04.794, 71 %, 44709 MiB
2026/11/26 22:08:05.794, 17 %, 44709 MiB
2026/11/26 22:08:06.794, 15 %, 44709 MiB
2026/11/26 22:08:07.795, 0 %, 44709 MiB
2026/11/26 22:08:08.795, 33 %, 44709 MiB
2026/11/26 22:08:09.796, 42 %, 44709 MiB
2026/11/26 22:08:10.796, 63 %, 44709 MiB
2026/11/26 22:08:11.796, 74 %, 44709 MiB
2026/11/26 22:08:12.797, 78 %, 44709 MiB
2026/11/26 22:08:13.798, 65 %, 44709 MiB
2026/11/26 22:08:14.798, 76 %, 44709 MiB
2026/11/26 22:08:15.798, 75 %, 44709 MiB
2026/11/26 22:08:16.799, 66 %, 44709 MiB
2026/11/26 22:08:17.799, 66 %, 44709 MiB
2026/11/26 22:08:18.800, 66 %, 44709 MiB
2026/11/26 22:08:19.800, 53 %, 44709 MiB
2026/11/26 22:08:20.801, 70 %, 44709 MiB
2026/11/26 22:08:21.801, 71 %, 44709 MiB
2026/11/26 22:08:22.801, 65 %, 44709 MiB
2026/11/26 22:08:23.801, 71 %, 44709 MiB
2026/11/26 22:08:24.802, 54 %, 44709 MiB
2026/11/26 22:08:25.802, 71 %, 44709 MiB
2026/11/26 22:08:26.803, 56 %, 44709 MiB
2026/11/26 22:08:27.803, 72 %, 44709 MiB
2026/11/26 22:08:28.804, 53 %, 44709 MiB
2026/11/26 22:08:29.804, 35 %, 44709 MiB
2026/11/26 22:08:30.804, 24 %, 44709 MiB
2026/11/26 22:08:31.805, 53 %, 44709 MiB
2026/11/26 22:08:32.805, 53 %, 44709 MiB
2026/11/26 22:08:33.806, 67 %, 44709 MiB
2026/11/26 22:08:34.806, 70 %, 44709 MiB
2026/11/26 22:08:35.806, 63 %, 44709 MiB
2026/11/26 22:08:36.807, 71 %, 44709 MiB
2026/11/26 22:08:37.807, 54 %, 44709 MiB
2026/11/26 22:08:38.808, 71 %, 44709 MiB
2026/11/26 22:08:39.808, 62 %, 44709 MiB
2026/11/26 22:08:40.808, 68 %, 44709 MiB
2026/11/26 22:08:41.809, 70 %, 44709 MiB
2026/11/26 22:08:42.809, 68 %, 44709 MiB
2026/11/26 22:08:43.810, 69 %, 44709 MiB
2026/11/26 22:08:44.810, 54 %, 44709 MiB
2026/11/26 22:08:45.810, 66 %, 44709 MiB
2026/11/26 22:08:46.811, 71 %, 44709 MiB
2026/11/26 22:08:47.811, 71 %, 44709 MiB
2026/11/26 22:08:48.812, 67 %, 44709 MiB
2026/11/26 22:08:49.812, 71 %, 44709 MiB
2026/11/26 22:08:50.812, 62 %, 44709 MiB
2026/11/26 22:08:51.813, 54 %, 44709 MiB
2026/11/26 22:08:52.813, 57 %, 44709 MiB
2026/11/26 22:08:53.814, 67 %, 44709 MiB
2026/11/26 22:08:54.814, 71 %, 44709 MiB
2026/11/26 22:08:55.815, 71 %, 44709 MiB
2026/11/26 22:08:56.815, 71 %, 44709 MiB
2026/11/26 22:08:57.815, 61 %, 44709 MiB
2026/11/26 22:08:58.816, 66 %, 44709 MiB
2026/11/26 22:08:59.816, 24 %, 44709 MiB
2026/11/26 22:09:00.817, 77 %, 44709 MiB
2026/11/26 22:09:01.817, 66 %, 44709 MiB
2026/11/26 22:09:02.817, 75 %, 44709 MiB
2026/11/26 22:09:03.818, 67 %, 44709 MiB
2026/11/26 22:09:04.818, 61 %, 44709 MiB
2026/11/26 22:09:05.819, 35 %, 44709 MiB
2026/11/26 22:09:06.819, 53 %, 44709 MiB
2026/11/26 22:09:07.820, 53 %, 44709 MiB
2026/11/26 22:09:08.820, 64 %, 44709 MiB
2026/11/26 22:09:09.820, 71 %, 44709 MiB
2026/11/26 22:09:10.821, 66 %, 44709 MiB
2026/11/26 22:09:11.821, 60 %, 44709 MiB
2026/11/26 22:09:12.821, 55 %, 44709 MiB
2026/11/26 22:09:13.822, 71 %, 44709 MiB
2026/11/26 22:09:14.825, 60 %, 44709 MiB
2026/11/26 22:09:15.825, 62 %, 44709 MiB
2026/11/26 22:09:16.826, 71 %, 44709 MiB
2026/11/26 22:09:17.826, 65 %, 44709 MiB
2026/11/26 22:09:18.827, 59 %, 44709 MiB
2026/11/26 22:09:19.827, 46 %, 44709 MiB
2026/11/26 22:09:20.828, 24 %, 44709 MiB
2026/11/26 22:09:21.828, 53 %, 44709 MiB
2026/11/26 22:09:22.828, 70 %, 44709 MiB
2026/11/26 22:09:23.829, 60 %, 44709 MiB
2026/11/26 22:09:24.829, 70 %, 44709 MiB
2026/11/26 22:09:25.830, 61 %, 44709 MiB
2026/11/26 22:09:26.830, 66 %, 44709 MiB
2026/11/26 22:09:27.830, 71 %, 44709 MiB
2026/11/26 22:09:28.831, 66 %, 44709 MiB
2026/11/26 22:09:29.831, 58 %, 44709 MiB
2026/11/26 22:09:30.832, 59 %, 44709 MiB
2026/11/26 22:09:31.832, 68 %, 44709 MiB
2026/11/26 22:09:32.832, 71 %, 44709 MiB
2026/11/26 22:09:33.833, 59 %, 44709 MiB
2026/11/26 22:09:34.833, 64 %, 44709 MiB
2026/11/26 22:09:35.834, 71 %, 44709 MiB
2026/11/26 22:09:36.834, 72 %, 44709 MiB
2026/11/26 22:09:37.834, 59 %, 44709 MiB
2026/11/26 22:09:38.835, 54 %, 44709 MiB
2026/11/26 22:09:39.835, 72 %, 44709 MiB
2026/11/26 22:09:40.836, 72 %, 44709 MiB
2026/11/26 22:09:41.836, 57 %, 44709 MiB
2026/11/26 22:09:42.836, 68 %, 44709 MiB
2026/11/26 22:09:43.837, 71 %, 44709 MiB
2026/11/26 22:09:44.837, 63 %, 44709 MiB
2026/11/26 22:09:45.839, 68 %, 44709 MiB
2026/11/26 22:09:46.839, 66 %, 44709 MiB
2026/11/26 22:09:47.840, 68 %, 44709 MiB
2026/11/26 22:09:48.840, 75 %, 44709 MiB
2026/11/26 22:09:49.840, 66 %, 44709 MiB
2026/11/26 22:09:50.841, 67 %, 44709 MiB
2026/11/26 22:09:51.841, 62 %, 44709 MiB
2026/11/26 22:09:52.841, 63 %, 44709 MiB
2026/11/26 22:09:53.842, 64 %, 44709 MiB
2026/11/26 22:09:54.842, 71 %, 44709 MiB
2026/11/26 22:09:55.842, 72 %, 44709 MiB
2026/11/26 22:09:56.843, 65 %, 44709 MiB
2026/11/26 22:09:57.843, 54 %, 44709 MiB
2026/11/26 22:09:58.844, 53 %, 44709 MiB
2026/11/26 22:09:59.844, 61 %, 44709 MiB
2026/11/26 22:10:00.844, 70 %, 44709 MiB
2026/11/26 22:10:01.845, 46 %, 44709 MiB
2026/11/26 22:10:02.845, 33 %, 44709 MiB
2026/11/26 22:10:03.846, 60 %, 44709 MiB
2026/11/26 22:10:04.846, 53 %, 44709 MiB
2026/11/26 22:10:05.847, 61 %, 44709 MiB
2026/11/26 22:10:06.847, 71 %, 44709 MiB
2026/11/26 22:10:07.848, 69 %, 44709 MiB
2026/11/26 22:10:08.848, 53 %, 44709 MiB
2026/11/26 22:10:09.848, 67 %, 44709 MiB
2026/11/26 22:10:10.849, 71 %, 44709 MiB
2026/11/26 22:10:11.849, 65 %, 44709 MiB
2026/11/26 22:10:12.849, 62 %, 44709 MiB
2026/11/26 22:10:13.850, 71 %, 44709 MiB
2026/11/26 22:10:14.850, 54 %, 44709 MiB
2026/11/26 22:10:15.851, 71 %, 44709 MiB
2026/11/26 22:10:16.853, 54 %, 44709 MiB
2026/11/26 22:10:17.854, 26 %, 44709 MiB
2026/11/26 22:10:18.854, 39 %, 44709 MiB
2026/11/26 22:10:19.855, 54 %, 44709 MiB
2026/11/26 22:10:20.855, 70 %, 44709 MiB
2026/11/26 22:10:21.855, 54 %, 44709 MiB
2026/11/26 22:10:22.856, 65 %, 44709 MiB
2026/11/26 22:10:23.856, 71 %, 44709 MiB
2026/11/26 22:10:24.857, 67 %, 44709 MiB
2026/11/26 22:10:25.857, 54 %, 44709 MiB
2026/11/26 22:10:26.858, 68 %, 44709 MiB
2026/11/26 22:10:27.858, 55 %, 44709 MiB
2026/11/26 22:10:28.858, 69 %, 44709 MiB
2026/11/26 22:10:29.859, 71 %, 44709 MiB
2026/11/26 22:10:30.859, 63 %, 44709 MiB
2026/11/26 22:10:31.860, 75 %, 44709 MiB
2026/11/26 22:10:32.860, 64 %, 44709 MiB
2026/11/26 22:10:33.860, 45 %, 44709 MiB
2026/11/26 22:10:34.861, 41 %, 44709 MiB
2026/11/26 22:10:35.861, 79 %, 44709 MiB
2026/11/26 22:10:36.862, 55 %, 44709 MiB
2026/11/26 22:10:37.862, 64 %, 44709 MiB
2026/11/26 22:10:38.862, 69 %, 44709 MiB
2026/11/26 22:10:39.863, 72 %, 44709 MiB
2026/11/26 22:10:40.863, 71 %, 44709 MiB
2026/11/26 22:10:41.864, 68 %, 44709 MiB
2026/11/26 22:10:42.864, 69 %, 44709 MiB
2026/11/26 22:10:43.865, 68 %, 44709 MiB
2026/11/26 22:10:44.865, 71 %, 44709 MiB
2026/11/26 22:10:45.865, 72 %, 44709 MiB
2026/11/26 22:10:46.866, 67 %, 44709 MiB
2026/11/26 22:10:47.868, 66 %, 44709 MiB
2026/11/26 22:10:48.869, 18 %, 44709 MiB
2026/11/26 22:10:49.869, 69 %, 44709 MiB
2026/11/26 22:10:50.869, 31 %, 44709 MiB
2026/11/26 22:10:51.870, 12 %, 44709 MiB
2026/11/26 22:10:52.870, 53 %, 44709 MiB
2026/11/26 22:10:53.871, 52 %, 44709 MiB
2026/11/26 22:10:54.871, 32 %, 44709 MiB
2026/11/26 22:10:55.872, 0 %, 44709 MiB
2026/11/26 22:10:56.872, 14 %, 44709 MiB
2026/11/26 22:10:57.872, 30 %, 44709 MiB
2026/11/26 22:10:58.873, 73 %, 44709 MiB
2026/11/26 22:10:59.873, 71 %, 44709 MiB
2026/11/26 22:11:00.873, 72 %, 44709 MiB
2026/11/26 22:11:01.874, 72 %, 44709 MiB
2026/11/26 22:11:02.874, 72 %, 44709 MiB
2026/11/26 22:11:03.875, 72 %, 44709 MiB
2026/11/26 22:11:04.875, 69 %, 44709 MiB
2026/11/26 22:11:05.876, 73 %, 44709 MiB
2026/11/26 22:11:06.876, 72 %, 44709 MiB
2026/11/26 22:11:07.877, 60 %, 44709 MiB
2026/11/26 22:11:08.877, 73 %, 44709 MiB
2026/11/26 22:11:09.877, 54 %, 44709 MiB
2026/11/26 22:11:10.878, 65 %, 44709 MiB
2026/11/26 22:11:11.878, 73 %, 44709 MiB
2026/11/26 22:11:12.878, 54 %, 44709 MiB
2026/11/26 22:11:13.879, 60 %, 44709 MiB
2026/11/26 22:11:14.879, 72 %, 44709 MiB
2026/11/26 22:11:15.880, 71 %, 44709 MiB
2026/11/26 22:11:16.880, 54 %, 44709 MiB
2026/11/26 22:11:17.880, 73 %, 44709 MiB
2026/11/26 22:11:18.881, 65 %, 44709 MiB
2026/11/26 22:11:19.881, 67 %, 44709 MiB
2026/11/26 22:11:20.882, 34 %, 44709 MiB
2026/11/26 22:11:21.882, 63 %, 44709 MiB
2026/11/26 22:11:22.883, 69 %, 44709 MiB
2026/11/26 22:11:23.883, 69 %, 44709 MiB
2026/11/26 22:11:24.883, 72 %, 44709 MiB
2026/11/26 22:11:25.886, 71 %, 44709 MiB
2026/11/26 22:11:26.886, 70 %, 44709 MiB
2026/11/26 22:11:27.886, 14 %, 44709 MiB
2026/11/26 22:11:28.887, 3 %, 44709 MiB
2026/11/26 22:11:29.887, 71 %, 44709 MiB
2026/11/26 22:11:30.888, 71 %, 44709 MiB
2026/11/26 22:11:31.889, 57 %, 44709 MiB
2026/11/26 22:11:32.889, 56 %, 44709 MiB
2026/11/26 22:11:33.890, 69 %, 44709 MiB
2026/11/26 22:11:34.890, 69 %, 44709 MiB
2026/11/26 22:11:35.891, 67 %, 44709 MiB
2026/11/26 22:11:36.891, 70 %, 44709 MiB
2026/11/26 22:11:37.891, 53 %, 44709 MiB
2026/11/26 22:11:38.892, 54 %, 44709 MiB
2026/11/26 22:11:39.892, 53 %, 44709 MiB
2026/11/26 22:11:40.893, 53 %, 44709 MiB
2026/11/26 22:11:41.893, 53 %, 44709 MiB
2026/11/26 22:11:42.893, 53 %, 44709 MiB
2026/11/26 22:11:43.894, 67 %, 44709 MiB
2026/11/26 22:11:44.894, 71 %, 44709 MiB
2026/11/26 22:11:45.895, 67 %, 44709 MiB
2026/11/26 22:11:46.895, 71 %, 44709 MiB
2026/11/26 22:11:47.895, 71 %, 44709 MiB
2026/11/26 22:11:48.896, 72 %, 44709 MiB
2026/11/26 22:11:49.896, 67 %, 44709 MiB
2026/11/26 22:11:50.897, 16 %, 44709 MiB
2026/11/26 22:11:51.897, 53 %, 44709 MiB
2026/11/26 22:11:52.897, 53 %, 44709 MiB
2026/11/26 22:11:53.898, 37 %, 44709 MiB
2026/11/26 22:11:54.898, 24 %, 44709 MiB
2026/11/26 22:11:55.901, 0 %, 44709 MiB
2026/11/26 22:11:56.902, 6 %, 44709 MiB
2026/11/26 22:11:57.902, 21 %, 44709 MiB
2026/11/26 22:11:58.902, 44 %, 44709 MiB
2026/11/26 22:11:59.903, 54 %, 44709 MiB
2026/11/26 22:12:00.903, 66 %, 44709 MiB
2026/11/26 22:12:01.904, 71 %, 44709 MiB
2026/11/26 22:12:02.904, 54 %, 44709 MiB
2026/11/26 22:12:03.905, 64 %, 44709 MiB
2026/11/26 22:12:04.905, 59 %, 44709 MiB
2026/11/26 22:12:05.905, 71 %, 44709 MiB
2026/11/26 22:12:06.906, 54 %, 44709 MiB
2026/11/26 22:12:07.906, 71 %, 44709 MiB
2026/11/26 22:12:08.907, 64 %, 44709 MiB
2026/11/26 22:12:09.907, 24 %, 44709 MiB
2026/11/26 22:12:10.907, 66 %, 44709 MiB
2026/11/26 22:12:11.908, 67 %, 44709 MiB
2026/11/26 22:12:12.908, 76 %, 44709 MiB
2026/11/26 22:12:13.909, 63 %, 44709 MiB
2026/11/26 22:12:14.909, 32 %, 44709 MiB
2026/11/26 22:12:15.909, 73 %, 44709 MiB
2026/11/26 22:12:16.910, 53 %, 44709 MiB
2026/11/26 22:12:17.910, 68 %, 44709 MiB
2026/11/26 22:12:18.911, 72 %, 44709 MiB
2026/11/26 22:12:19.911, 60 %, 44709 MiB
2026/11/26 22:12:20.912, 55 %, 44709 MiB
2026/11/26 22:12:21.912, 59 %, 44709 MiB
2026/11/26 22:12:22.912, 69 %, 44709 MiB
2026/11/26 22:12:23.913, 53 %, 44709 MiB
2026/11/26 22:12:24.913, 62 %, 44709 MiB
2026/11/26 22:12:25.913, 72 %, 44709 MiB
2026/11/26 22:12:26.914, 71 %, 44709 MiB
2026/11/26 22:12:27.914, 70 %, 44709 MiB
2026/11/26 22:12:28.914, 56 %, 44709 MiB
2026/11/26 22:12:29.915, 53 %, 44709 MiB
2026/11/26 22:12:30.915, 72 %, 44709 MiB
2026/11/26 22:12:31.915, 71 %, 44709 MiB
2026/11/26 22:12:32.916, 71 %, 44709 MiB
2026/11/26 22:12:33.916, 72 %, 44709 MiB
2026/11/26 22:12:34.917, 71 %, 44709 MiB
2026/11/26 22:12:35.917, 65 %, 44709 MiB
2026/11/26 22:12:36.918, 58 %, 44709 MiB
2026/11/26 22:12:37.918, 62 %, 44709 MiB
2026/11/26 22:12:38.918, 71 %, 44709 MiB
2026/11/26 22:12:39.919, 67 %, 44709 MiB
2026/11/26 22:12:40.919, 65 %, 44709 MiB
2026/11/26 22:12:41.919, 71 %, 44709 MiB
2026/11/26 22:12:42.920, 72 %, 44709 MiB
2026/11/26 22:12:43.920, 72 %, 44709 MiB
2026/11/26 22:12:44.920, 71 %, 44709 MiB
2026/11/26 22:12:45.921, 70 %, 44709 MiB
2026/11/26 22:12:46.921, 72 %, 44709 MiB
2026/11/26 22:12:47.922, 69 %, 44709 MiB
2026/11/26 22:12:48.922, 70 %, 44709 MiB
2026/11/26 22:12:49.923, 54 %, 44709 MiB
2026/11/26 22:12:50.923, 57 %, 44709 MiB
2026/11/26 22:12:51.923, 66 %, 44709 MiB
2026/11/26 22:12:52.924, 60 %, 44709 MiB
2026/11/26 22:12:53.924, 54 %, 44709 MiB
2026/11/26 22:12:54.925, 66 %, 44709 MiB
2026/11/26 22:12:55.925, 71 %, 44709 MiB
2026/11/26 22:12:56.925, 67 %, 44709 MiB
2026/11/26 22:12:57.926, 66 %, 44709 MiB
2026/11/26 22:12:58.927, 66 %, 44709 MiB
2026/11/26 22:12:59.927, 77 %, 44709 MiB
2026/11/26 22:13:00.928, 16 %, 44709 MiB
2026/11/26 22:13:01.928, 62 %, 44709 MiB
2026/11/26 22:13:02.928, 67 %, 44709 MiB
2026/11/26 22:13:03.929, 66 %, 44709 MiB
2026/11/26 22:13:04.929, 72 %, 44709 MiB
2026/11/26 22:13:05.930, 53 %, 44709 MiB
2026/11/26 22:13:06.930, 70 %, 44709 MiB
2026/11/26 22:13:07.930, 53 %, 44709 MiB
2026/11/26 22:13:08.931, 71 %, 44709 MiB
2026/11/26 22:13:09.931, 53 %, 44709 MiB
2026/11/26 22:13:10.931, 52 %, 44709 MiB
2026/11/26 22:13:11.932, 70 %, 44709 MiB
2026/11/26 22:13:12.932, 70 %, 44709 MiB
2026/11/26 22:13:13.932, 60 %, 44709 MiB
2026/11/26 22:13:14.933, 55 %, 44709 MiB
2026/11/26 22:13:15.933, 53 %, 44709 MiB
2026/11/26 22:13:16.933, 69 %, 44709 MiB
2026/11/26 22:13:17.934, 71 %, 44709 MiB
2026/11/26 22:13:18.934, 64 %, 44709 MiB
2026/11/26 22:13:19.934, 54 %, 44709 MiB
2026/11/26 22:13:20.936, 0 %, 44709 MiB
2026/11/26 22:13:21.937, 54 %, 44709 MiB
2026/11/26 22:13:22.937, 67 %, 44709 MiB
2026/11/26 22:13:23.937, 58 %, 44709 MiB
2026/11/26 22:13:24.938, 72 %, 44709 MiB
2026/11/26 22:13:25.938, 72 %, 44709 MiB
2026/11/26 22:13:26.938, 72 %, 44709 MiB
2026/11/26 22:13:27.939, 71 %, 44709 MiB
2026/11/26 22:13:28.939, 58 %, 44709 MiB
2026/11/26 22:13:29.939, 63 %, 44709 MiB
2026/11/26 22:13:30.940, 72 %, 44709 MiB
2026/11/26 22:13:31.940, 71 %, 44709 MiB
2026/11/26 22:13:32.940, 62 %, 44709 MiB
2026/11/26 22:13:33.941, 58 %, 44709 MiB
2026/11/26 22:13:34.941, 57 %, 44709 MiB
2026/11/26 22:13:35.941, 55 %, 44709 MiB
2026/11/26 22:13:36.942, 55 %, 44709 MiB
2026/11/26 22:13:37.942, 54 %, 44709 MiB
2026/11/26 22:13:38.943, 62 %, 44709 MiB
2026/11/26 22:13:39.943, 38 %, 44709 MiB
2026/11/26 22:13:40.943, 29 %, 44709 MiB
2026/11/26 22:13:41.944, 22 %, 44709 MiB
2026/11/26 22:13:42.944, 25 %, 44709 MiB
2026/11/26 22:13:43.944, 25 %, 44709 MiB
2026/11/26 22:13:44.945, 79 %, 44709 MiB
2026/11/26 22:13:45.945, 69 %, 44709 MiB
2026/11/26 22:13:46.946, 67 %, 44709 MiB
2026/11/26 22:13:47.946, 74 %, 44709 MiB
2026/11/26 22:13:48.946, 66 %, 44709 MiB
2026/11/26 22:13:49.947, 68 %, 44709 MiB
2026/11/26 22:13:50.947, 72 %, 44709 MiB
2026/11/26 22:13:51.947, 67 %, 44709 MiB
2026/11/26 22:13:52.948, 64 %, 44709 MiB
2026/11/26 22:13:53.948, 66 %, 44709 MiB
2026/11/26 22:13:54.949, 67 %, 44709 MiB
2026/11/26 22:13:55.949, 72 %, 44709 MiB
2026/11/26 22:13:56.950, 54 %, 44709 MiB
2026/11/26 22:13:57.950, 72 %, 44709 MiB
2026/11/26 22:13:58.951, 72 %, 44709 MiB
2026/11/26 22:13:59.951, 54 %, 44709 MiB
2026/11/26 22:14:00.951, 72 %, 44709 MiB
2026/11/26 22:14:01.952, 57 %, 44709 MiB
2026/11/26 22:14:02.952, 73 %, 44709 MiB
2026/11/26 22:14:03.952, 71 %, 44709 MiB
2026/11/26 22:14:04.953, 53 %, 44709 MiB
2026/11/26 22:14:05.953, 72 %, 44709 MiB
2026/11/26 22:14:06.953, 54 %, 44709 MiB
2026/11/26 22:14:07.954, 72 %, 44709 MiB
2026/11/26 22:14:08.954, 53 %, 44709 MiB
2026/11/26 22:14:09.954, 73 %, 44709 MiB
2026/11/26 22:14:10.955, 53 %, 44709 MiB
2026/11/26 22:14:11.955, 39 %, 44709 MiB
2026/11/26 22:14:12.955, 13 %, 44709 MiB
2026/11/26 22:14:13.956, 30 %, 44709 MiB
2026/11/26 22:14:14.956, 53 %, 44709 MiB
2026/11/26 22:14:15.956, 64 %, 44709 MiB
2026/11/26 22:14:16.957, 71 %, 44709 MiB
2026/11/26 22:14:17.958, 69 %, 44709 MiB
2026/11/26 22:14:18.958, 54 %, 44709 MiB
2026/11/26 22:14:19.958, 47 %, 44709 MiB
2026/11/26 22:14:20.959, 17 %, 44709 MiB
2026/11/26 22:14:21.959, 3 %, 44709 MiB
2026/11/26 22:14:22.959, 7 %, 44709 MiB
2026/11/26 22:14:23.960, 7 %, 44709 MiB
2026/11/26 22:14:24.960, 1 %, 44709 MiB
2026/11/26 22:14:25.963, 11 %, 44709 MiB
2026/11/26 22:14:26.964, 12 %, 44709 MiB
2026/11/26 22:14:27.964, 45 %, 44709 MiB
2026/11/26 22:14:28.964, 44 %, 44709 MiB
2026/11/26 22:14:29.965, 51 %, 44709 MiB
2026/11/26 22:14:30.965, 55 %, 44709 MiB
2026/11/26 22:14:31.966, 67 %, 44709 MiB
2026/11/26 22:14:32.966, 73 %, 44709 MiB
2026/11/26 22:14:33.966, 67 %, 44709 MiB
2026/11/26 22:14:34.967, 65 %, 44709 MiB
2026/11/26 22:14:35.967, 69 %, 44709 MiB
2026/11/26 22:14:36.967, 40 %, 44709 MiB
2026/11/26 22:14:37.968, 68 %, 44709 MiB
2026/11/26 22:14:38.968, 74 %, 44709 MiB
2026/11/26 22:14:39.968, 73 %, 44709 MiB
2026/11/26 22:14:40.969, 73 %, 44709 MiB
2026/11/26 22:14:41.969, 65 %, 44709 MiB
2026/11/26 22:14:42.970, 57 %, 44709 MiB
2026/11/26 22:14:43.970, 53 %, 44709 MiB
2026/11/26 22:14:44.970, 58 %, 44709 MiB
2026/11/26 22:14:45.971, 64 %, 44709 MiB
2026/11/26 22:14:46.971, 53 %, 44709 MiB
2026/11/26 22:14:47.972, 71 %, 44709 MiB
2026/11/26 22:14:48.972, 72 %, 44709 MiB
2026/11/26 22:14:49.972, 66 %, 44709 MiB
2026/11/26 22:14:50.973, 54 %, 44709 MiB
2026/11/26 22:14:51.973, 67 %, 44709 MiB
2026/11/26 22:14:52.973, 73 %, 44709 MiB
2026/11/26 22:14:53.974, 54 %, 44709 MiB
2026/11/26 22:14:54.974, 73 %, 44709 MiB
2026/11/26 22:14:55.975, 61 %, 44709 MiB
2026/11/26 22:14:56.975, 72 %, 44709 MiB
2026/11/26 22:14:57.975, 56 %, 44709 MiB
2026/11/26 22:14:58.976, 70 %, 44709 MiB
2026/11/26 22:14:59.976, 71 %, 44709 MiB
2026/11/26 22:15:00.976, 65 %, 44709 MiB
2026/11/26 22:15:01.977, 53 %, 44709 MiB
2026/11/26 22:15:02.977, 62 %, 44709 MiB
2026/11/26 22:15:03.978, 72 %, 44709 MiB
2026/11/26 22:15:04.978, 53 %, 44709 MiB
2026/11/26 22:15:05.978, 12 %, 44709 MiB
2026/11/26 22:15:06.979, 53 %, 44709 MiB
2026/11/26 22:15:07.979, 15 %, 44709 MiB
2026/11/26 22:15:08.980, 70 %, 44709 MiB
2026/11/26 22:15:09.980, 69 %, 44709 MiB
2026/11/26 22:15:10.980, 61 %, 44709 MiB
2026/11/26 22:15:11.981, 70 %, 44709 MiB
2026/11/26 22:15:12.981, 54 %, 44709 MiB
2026/11/26 22:15:13.981, 63 %, 44709 MiB
2026/11/26 22:15:14.982, 54 %, 44709 MiB
2026/11/26 22:15:15.982, 70 %, 44709 MiB
2026/11/26 22:15:16.983, 70 %, 44709 MiB
2026/11/26 22:15:17.983, 64 %, 44709 MiB
2026/11/26 22:15:18.984, 75 %, 44709 MiB
2026/11/26 22:15:19.984, 66 %, 44709 MiB
2026/11/26 22:15:20.984, 77 %, 44709 MiB
2026/11/26 22:15:21.985, 67 %, 44709 MiB
2026/11/26 22:15:22.985, 65 %, 44709 MiB
2026/11/26 22:15:23.986, 70 %, 44709 MiB
2026/11/26 22:15:24.986, 60 %, 44709 MiB
2026/11/26 22:15:25.986, 73 %, 44709 MiB
2026/11/26 22:15:26.987, 52 %, 44709 MiB
2026/11/26 22:15:27.987, 71 %, 44709 MiB
2026/11/26 22:15:28.987, 64 %, 44709 MiB
2026/11/26 22:15:29.988, 53 %, 44709 MiB
2026/11/26 22:15:30.988, 70 %, 44709 MiB
2026/11/26 22:15:31.988, 47 %, 44709 MiB
2026/11/26 22:15:32.989, 31 %, 44709 MiB
2026/11/26 22:15:33.989, 54 %, 44709 MiB
2026/11/26 22:15:34.990, 68 %, 44709 MiB
2026/11/26 22:15:35.990, 71 %, 44709 MiB
2026/11/26 22:15:36.990, 53 %, 44709 MiB
2026/11/26 22:15:37.991, 71 %, 44709 MiB
2026/11/26 22:15:38.991, 70 %, 44709 MiB
2026/11/26 22:15:39.992, 59 %, 44709 MiB
2026/11/26 22:15:40.992, 71 %, 44709 MiB
2026/11/26 22:15:41.992, 53 %, 44709 MiB
2026/11/26 22:15:42.993, 71 %, 44709 MiB
2026/11/26 22:15:43.993, 53 %, 44709 MiB
2026/11/26 22:15:44.994, 71 %, 44709 MiB
2026/11/26 22:15:45.994, 53 %, 44709 MiB
2026/11/26 22:15:46.994, 63 %, 44709 MiB
2026/11/26 22:15:47.995, 69 %, 44709 MiB
2026/11/26 22:15:48.995, 53 %, 44709 MiB
2026/11/26 22:15:49.996, 30 %, 44709 MiB
2026/11/26 22:15:50.996, 32 %, 44709 MiB
2026/11/26 22:15:51.996, 54 %, 44709 MiB
2026/11/26 22:15:52.997, 54 %, 44709 MiB
2026/11/26 22:15:53.997, 69 %, 44709 MiB
2026/11/26 22:15:54.998, 70 %, 44709 MiB
2026/11/26 22:15:55.998, 63 %, 44709 MiB
2026/11/26 22:15:56.998, 58 %, 44709 MiB
2026/11/26 22:15:57.999, 70 %, 44709 MiB
2026/11/26 22:15:58.999, 71 %, 44709 MiB
2026/11/26 22:16:00.000, 71 %, 44709 MiB
2026/11/26 22:16:01.000, 71 %, 44709 MiB
2026/11/26 22:16:02.000, 69 %, 44709 MiB
2026/11/26 22:16:03.001, 59 %, 44709 MiB
2026/11/26 22:16:04.001, 54 %, 44709 MiB
2026/11/26 22:16:05.001, 66 %, 44709 MiB
2026/11/26 22:16:06.002, 65 %, 44709 MiB
2026/11/26 22:16:07.002, 78 %, 44709 MiB
2026/11/26 22:16:08.003, 66 %, 44709 MiB
2026/11/26 22:16:09.003, 76 %, 44709 MiB
2026/11/26 22:16:10.003, 65 %, 44709 MiB
2026/11/26 22:16:11.004, 65 %, 44709 MiB
2026/11/26 22:16:12.004, 74 %, 44709 MiB
2026/11/26 22:16:13.005, 55 %, 44709 MiB
2026/11/26 22:16:14.005, 71 %, 44709 MiB
2026/11/26 22:16:15.005, 43 %, 44709 MiB
2026/11/26 22:16:16.006, 53 %, 44709 MiB
2026/11/26 22:16:17.006, 63 %, 44709 MiB
2026/11/26 22:16:18.006, 71 %, 44709 MiB
2026/11/26 22:16:19.007, 71 %, 44709 MiB
2026/11/26 22:16:20.007, 66 %, 44709 MiB
2026/11/26 22:16:21.008, 53 %, 44709 MiB
2026/11/26 22:16:22.008, 67 %, 44709 MiB
2026/11/26 22:16:23.008, 70 %, 44709 MiB
2026/11/26 22:16:24.009, 53 %, 44709 MiB
2026/11/26 22:16:25.009, 70 %, 44709 MiB
2026/11/26 22:16:26.010, 69 %, 44709 MiB
2026/11/26 22:16:27.010, 53 %, 44709 MiB
2026/11/26 22:16:28.010, 71 %, 44709 MiB
2026/11/26 22:16:29.011, 53 %, 44709 MiB
2026/11/26 22:16:30.011, 28 %, 44709 MiB
2026/11/26 22:16:31.011, 53 %, 44709 MiB
2026/11/26 22:16:32.012, 71 %, 44709 MiB
2026/11/26 22:16:33.012, 53 %, 44709 MiB
2026/11/26 22:16:34.013, 71 %, 44709 MiB
2026/11/26 22:16:35.013, 54 %, 44709 MiB
2026/11/26 22:16:36.013, 71 %, 44709 MiB
2026/11/26 22:16:37.014, 53 %, 44709 MiB
2026/11/26 22:16:38.014, 71 %, 44709 MiB
2026/11/26 22:16:39.015, 55 %, 44709 MiB
2026/11/26 22:16:40.015, 70 %, 44709 MiB
2026/11/26 22:16:41.015, 53 %, 44709 MiB
2026/11/26 22:16:42.016, 69 %, 44709 MiB
2026/11/26 22:16:43.016, 70 %, 44709 MiB
2026/11/26 22:16:44.017, 54 %, 44709 MiB
2026/11/26 22:16:45.017, 71 %, 44709 MiB
2026/11/26 22:16:46.018, 58 %, 44709 MiB
2026/11/26 22:16:47.018, 72 %, 44709 MiB
2026/11/26 22:16:48.018, 71 %, 44709 MiB
2026/11/26 22:16:49.019, 29 %, 44709 MiB
2026/11/26 22:16:50.019, 52 %, 44709 MiB
2026/11/26 22:16:51.020, 54 %, 44709 MiB
2026/11/26 22:16:52.020, 54 %, 44709 MiB
2026/11/26 22:16:53.020, 41 %, 44709 MiB
2026/11/26 22:16:54.021, 62 %, 44709 MiB
2026/11/26 22:16:55.021, 38 %, 44709 MiB
2026/11/26 22:16:56.022, 60 %, 44709 MiB
2026/11/26 22:16:57.022, 63 %, 44709 MiB
2026/11/26 22:16:58.022, 76 %, 44709 MiB
2026/11/26 22:16:59.023, 72 %, 44709 MiB
2026/11/26 22:17:00.023, 67 %, 44709 MiB
2026/11/26 22:17:01.023, 64 %, 44709 MiB
2026/11/26 22:17:02.024, 65 %, 44709 MiB
2026/11/26 22:17:03.024, 59 %, 44709 MiB
2026/11/26 22:17:04.025, 6 %, 44709 MiB
2026/11/26 22:17:05.025, 53 %, 44709 MiB
2026/11/26 22:17:06.026, 59 %, 44709 MiB
2026/11/26 22:17:07.026, 61 %, 44709 MiB
2026/11/26 22:17:08.026, 59 %, 44709 MiB
2026/11/26 22:17:09.027, 70 %, 44709 MiB
2026/11/26 22:17:10.027, 66 %, 44709 MiB
2026/11/26 22:17:11.028, 69 %, 44709 MiB
2026/11/26 22:17:12.028, 68 %, 44709 MiB
2026/11/26 22:17:13.028, 53 %, 44709 MiB
2026/11/26 22:17:14.029, 59 %, 44709 MiB
2026/11/26 22:17:15.029, 61 %, 44709 MiB
2026/11/26 22:17:16.030, 69 %, 44709 MiB
2026/11/26 22:17:17.030, 71 %, 44709 MiB
2026/11/26 22:17:18.030, 70 %, 44709 MiB
2026/11/26 22:17:19.031, 69 %, 44709 MiB
2026/11/26 22:17:20.031, 70 %, 44709 MiB
2026/11/26 22:17:21.031, 63 %, 44709 MiB
2026/11/26 22:17:22.032, 54 %, 44709 MiB
2026/11/26 22:17:23.032, 66 %, 44709 MiB
2026/11/26 22:17:24.032, 71 %, 44709 MiB
2026/11/26 22:17:25.033, 71 %, 44709 MiB
2026/11/26 22:17:26.033, 66 %, 44709 MiB
2026/11/26 22:17:27.034, 73 %, 44709 MiB
2026/11/26 22:17:28.034, 71 %, 44709 MiB
2026/11/26 22:17:29.034, 59 %, 44709 MiB
2026/11/26 22:17:30.035, 54 %, 44709 MiB
2026/11/26 22:17:31.035, 64 %, 44709 MiB
2026/11/26 22:17:32.036, 66 %, 44709 MiB
2026/11/26 22:17:33.036, 72 %, 44709 MiB
2026/11/26 22:17:34.036, 54 %, 44709 MiB
2026/11/26 22:17:35.037, 72 %, 44709 MiB
2026/11/26 22:17:36.037, 72 %, 44709 MiB
2026/11/26 22:17:37.038, 54 %, 44709 MiB
2026/11/26 22:17:38.038, 71 %, 44709 MiB
2026/11/26 22:17:39.038, 72 %, 44709 MiB
2026/11/26 22:17:40.039, 70 %, 44709 MiB
2026/11/26 22:17:41.039, 65 %, 44709 MiB
2026/11/26 22:17:42.039, 68 %, 44709 MiB
2026/11/26 22:17:43.040, 68 %, 44709 MiB
2026/11/26 22:17:44.040, 75 %, 44709 MiB
2026/11/26 22:17:45.041, 68 %, 44709 MiB
2026/11/26 22:17:46.041, 24 %, 44709 MiB
2026/11/26 22:17:47.041, 71 %, 44709 MiB
2026/11/26 22:17:48.042, 70 %, 44709 MiB
2026/11/26 22:17:49.043, 73 %, 44709 MiB
2026/11/26 22:17:50.043, 55 %, 44709 MiB
2026/11/26 22:17:51.044, 64 %, 44709 MiB
2026/11/26 22:17:52.044, 62 %, 44709 MiB
2026/11/26 22:17:53.045, 55 %, 44709 MiB
2026/11/26 22:17:54.045, 63 %, 44709 MiB
2026/11/26 22:17:55.046, 59 %, 44709 MiB
2026/11/26 22:17:56.046, 59 %, 44709 MiB
2026/11/26 22:17:57.047, 59 %, 44709 MiB
2026/11/26 22:17:58.047, 72 %, 44709 MiB
2026/11/26 22:17:59.047, 71 %, 44709 MiB
2026/11/26 22:18:00.048, 71 %, 44709 MiB
2026/11/26 22:18:01.048, 71 %, 44709 MiB
2026/11/26 22:18:02.048, 71 %, 44709 MiB
2026/11/26 22:18:03.049, 60 %, 44709 MiB
2026/11/26 22:18:04.049, 56 %, 44709 MiB
2026/11/26 22:18:05.049, 65 %, 44709 MiB
2026/11/26 22:18:06.050, 70 %, 44709 MiB
2026/11/26 22:18:07.050, 71 %, 44709 MiB
2026/11/26 22:18:08.051, 56 %, 44709 MiB
2026/11/26 22:18:09.051, 66 %, 44709 MiB
2026/11/26 22:18:10.051, 69 %, 44709 MiB
2026/11/26 22:18:11.052, 54 %, 44709 MiB
2026/11/26 22:18:12.052, 70 %, 44709 MiB
2026/11/26 22:18:13.053, 69 %, 44709 MiB
2026/11/26 22:18:14.053, 58 %, 44709 MiB
2026/11/26 22:18:15.053, 58 %, 44709 MiB
2026/11/26 22:18:16.054, 66 %, 44709 MiB
2026/11/26 22:18:17.054, 71 %, 44709 MiB
2026/11/26 22:18:18.054, 67 %, 44709 MiB
2026/11/26 22:18:19.055, 54 %, 44709 MiB
2026/11/26 22:18:20.055, 71 %, 44709 MiB
2026/11/26 22:18:21.055, 71 %, 44709 MiB
2026/11/26 22:18:22.056, 54 %, 44709 MiB
2026/11/26 22:18:23.056, 66 %, 44709 MiB
2026/11/26 22:18:24.057, 54 %, 44709 MiB
2026/11/26 22:18:25.057, 70 %, 44709 MiB
2026/11/26 22:18:26.057, 67 %, 44709 MiB
2026/11/26 22:18:27.058, 61 %, 44709 MiB
2026/11/26 22:18:28.058, 58 %, 44709 MiB
2026/11/26 22:18:29.058, 70 %, 44709 MiB
2026/11/26 22:18:30.059, 65 %, 44709 MiB
2026/11/26 22:18:31.059, 50 %, 44709 MiB
2026/11/26 22:18:32.060, 65 %, 44709 MiB
2026/11/26 22:18:33.060, 66 %, 44709 MiB
2026/11/26 22:18:34.061, 61 %, 44709 MiB
2026/11/26 22:18:35.061, 75 %, 44709 MiB
2026/11/26 22:18:36.061, 74 %, 44709 MiB
2026/11/26 22:18:37.062, 66 %, 44709 MiB
2026/11/26 22:18:38.062, 53 %, 44709 MiB
2026/11/26 22:18:39.062, 71 %, 44709 MiB
2026/11/26 22:18:40.063, 68 %, 44709 MiB
2026/11/26 22:18:41.063, 71 %, 44709 MiB
2026/11/26 22:18:42.064, 70 %, 44709 MiB
2026/11/26 22:18:43.064, 53 %, 44709 MiB
2026/11/26 22:18:44.064, 57 %, 44709 MiB
2026/11/26 22:18:45.065, 67 %, 44709 MiB
2026/11/26 22:18:46.065, 71 %, 44709 MiB
2026/11/26 22:18:47.066, 71 %, 44709 MiB
2026/11/26 22:18:48.066, 71 %, 44709 MiB
2026/11/26 22:18:49.066, 71 %, 44709 MiB
2026/11/26 22:18:50.067, 71 %, 44709 MiB
2026/11/26 22:18:51.067, 60 %, 44709 MiB
2026/11/26 22:18:52.068, 54 %, 44709 MiB
2026/11/26 22:18:53.068, 58 %, 44709 MiB
2026/11/26 22:18:54.068, 54 %, 44709 MiB
2026/11/26 22:18:55.069, 67 %, 44709 MiB
2026/11/26 22:18:56.069, 1 %, 44709 MiB
2026/11/26 22:18:57.070, 0 %, 44709 MiB
2026/11/26 22:18:58.070, 5 %, 44709 MiB
2026/11/26 22:18:59.070, 45 %, 44709 MiB
2026/11/26 22:19:00.071, 44 %, 44709 MiB
2026/11/26 22:19:01.071, 34 %, 44709 MiB
2026/11/26 22:19:02.072, 26 %, 44709 MiB
2026/11/26 22:19:03.072, 10 %, 44709 MiB
2026/11/26 22:19:04.072, 5 %, 44709 MiB
2026/11/26 22:19:05.073, 0 %, 44709 MiB
2026/11/26 22:19:06.073, 20 %, 44709 MiB
2026/11/26 22:19:07.074, 42 %, 44709 MiB
2026/11/26 22:19:08.074, 41 %, 44709 MiB
2026/11/26 22:19:09.074, 54 %, 44709 MiB
2026/11/26 22:19:10.075, 54 %, 44709 MiB
2026/11/26 22:19:11.075, 70 %, 44709 MiB
2026/11/26 22:19:12.076, 70 %, 44709 MiB
2026/11/26 22:19:13.076, 62 %, 44709 MiB
2026/11/26 22:19:14.076, 56 %, 44709 MiB
2026/11/26 22:19:15.077, 69 %, 44709 MiB
2026/11/26 22:19:16.077, 71 %, 44709 MiB
2026/11/26 22:19:17.078, 54 %, 44709 MiB
2026/11/26 22:19:18.078, 66 %, 44709 MiB
2026/11/26 22:19:19.078, 19 %, 44709 MiB
2026/11/26 22:19:20.079, 66 %, 44709 MiB
2026/11/26 22:19:21.079, 66 %, 44709 MiB
2026/11/26 22:19:22.079, 61 %, 44709 MiB
2026/11/26 22:19:23.080, 66 %, 44709 MiB
2026/11/26 22:19:24.080, 71 %, 44709 MiB
2026/11/26 22:19:25.081, 66 %, 44709 MiB
2026/11/26 22:19:26.081, 73 %, 44709 MiB
2026/11/26 22:19:27.081, 67 %, 44709 MiB
2026/11/26 22:19:28.082, 72 %, 44709 MiB
2026/11/26 22:19:29.082, 56 %, 44709 MiB
2026/11/26 22:19:30.083, 72 %, 44709 MiB
2026/11/26 22:19:31.083, 54 %, 44709 MiB
2026/11/26 22:19:32.083, 53 %, 44709 MiB
2026/11/26 22:19:33.084, 70 %, 44709 MiB
2026/11/26 22:19:34.084, 70 %, 44709 MiB
2026/11/26 22:19:35.085, 65 %, 44709 MiB
2026/11/26 22:19:36.085, 54 %, 44709 MiB
2026/11/26 22:19:37.086, 57 %, 44709 MiB
2026/11/26 22:19:38.086, 71 %, 44709 MiB
2026/11/26 22:19:39.086, 71 %, 44709 MiB
2026/11/26 22:19:40.087, 53 %, 44709 MiB
2026/11/26 22:19:41.087, 55 %, 44709 MiB
2026/11/26 22:19:42.087, 68 %, 44709 MiB
2026/11/26 22:19:43.088, 71 %, 44709 MiB
2026/11/26 22:19:44.089, 72 %, 44709 MiB
2026/11/26 22:19:45.089, 60 %, 44709 MiB
2026/11/26 22:19:46.090, 66 %, 44709 MiB
2026/11/26 22:19:47.090, 71 %, 44709 MiB
2026/11/26 22:19:48.090, 72 %, 44709 MiB
2026/11/26 22:19:49.091, 71 %, 44709 MiB
2026/11/26 22:19:50.091, 71 %, 44709 MiB
2026/11/26 22:19:51.092, 60 %, 44709 MiB
2026/11/26 22:19:52.092, 63 %, 44709 MiB
2026/11/26 22:19:53.093, 71 %, 44709 MiB
2026/11/26 22:19:54.093, 69 %, 44709 MiB
2026/11/26 22:19:55.093, 72 %, 44709 MiB
2026/11/26 22:19:56.094, 72 %, 44709 MiB
2026/11/26 22:19:57.094, 70 %, 44709 MiB
2026/11/26 22:19:58.094, 32 %, 44709 MiB
2026/11/26 22:19:59.095, 38 %, 44709 MiB
2026/11/26 22:20:00.095, 54 %, 44709 MiB
2026/11/26 22:20:01.096, 54 %, 44709 MiB
2026/11/26 22:20:02.096, 54 %, 44709 MiB
2026/11/26 22:20:03.096, 67 %, 44709 MiB
2026/11/26 22:20:04.097, 72 %, 44709 MiB
2026/11/26 22:20:05.097, 71 %, 44709 MiB
2026/11/26 22:20:06.098, 80 %, 44709 MiB
2026/11/26 22:20:07.098, 79 %, 44709 MiB
2026/11/26 22:20:08.098, 66 %, 44709 MiB
2026/11/26 22:20:09.099, 77 %, 44709 MiB
2026/11/26 22:20:10.099, 66 %, 44709 MiB
2026/11/26 22:20:11.100, 66 %, 44709 MiB
2026/11/26 22:20:12.100, 68 %, 44709 MiB
2026/11/26 22:20:13.100, 66 %, 44709 MiB
2026/11/26 22:20:14.101, 70 %, 44709 MiB
2026/11/26 22:20:15.101, 71 %, 44709 MiB
2026/11/26 22:20:16.102, 61 %, 44709 MiB
2026/11/26 22:20:17.102, 68 %, 44709 MiB
2026/11/26 22:20:18.102, 67 %, 44709 MiB
2026/11/26 22:20:19.103, 54 %, 44709 MiB
2026/11/26 22:20:20.103, 71 %, 44709 MiB
2026/11/26 22:20:21.104, 53 %, 44709 MiB
2026/11/26 22:20:22.104, 67 %, 44709 MiB
2026/11/26 22:20:23.104, 72 %, 44709 MiB
2026/11/26 22:20:24.105, 56 %, 44709 MiB
2026/11/26 22:20:25.105, 71 %, 44709 MiB
2026/11/26 22:20:26.106, 55 %, 44709 MiB
2026/11/26 22:20:27.106, 52 %, 44709 MiB
2026/11/26 22:20:28.106, 66 %, 44709 MiB
2026/11/26 22:20:29.107, 54 %, 44709 MiB
2026/11/26 22:20:30.107, 70 %, 44709 MiB
2026/11/26 22:20:31.107, 71 %, 44709 MiB
2026/11/26 22:20:32.108, 71 %, 44709 MiB
2026/11/26 22:20:33.108, 61 %, 44709 MiB
2026/11/26 22:20:34.109, 66 %, 44709 MiB
2026/11/26 22:20:35.109, 71 %, 44709 MiB
2026/11/26 22:20:36.109, 67 %, 44709 MiB
2026/11/26 22:20:37.110, 54 %, 44709 MiB
2026/11/26 22:20:38.110, 67 %, 44709 MiB
2026/11/26 22:20:39.110, 71 %, 44709 MiB
2026/11/26 22:20:40.111, 71 %, 44709 MiB
2026/11/26 22:20:41.111, 71 %, 44709 MiB
2026/11/26 22:20:42.111, 71 %, 44709 MiB
2026/11/26 22:20:43.112, 71 %, 44709 MiB
2026/11/26 22:20:44.112, 68 %, 44709 MiB
2026/11/26 22:20:45.114, 54 %, 44709 MiB
2026/11/26 22:20:46.114, 54 %, 44709 MiB
2026/11/26 22:20:47.114, 56 %, 44709 MiB
2026/11/26 22:20:48.115, 61 %, 44709 MiB
2026/11/26 22:20:49.115, 58 %, 44709 MiB
2026/11/26 22:20:50.116, 57 %, 44709 MiB
2026/11/26 22:20:51.116, 55 %, 44709 MiB
2026/11/26 22:20:52.116, 67 %, 44709 MiB
2026/11/26 22:20:53.117, 70 %, 44709 MiB
2026/11/26 22:20:54.117, 65 %, 44709 MiB
2026/11/26 22:20:55.118, 65 %, 44709 MiB
2026/11/26 22:20:56.118, 30 %, 44709 MiB
2026/11/26 22:20:57.119, 66 %, 44709 MiB
2026/11/26 22:20:58.119, 76 %, 44709 MiB
2026/11/26 22:20:59.119, 67 %, 44709 MiB
2026/11/26 22:21:00.120, 67 %, 44709 MiB
2026/11/26 22:21:01.120, 74 %, 44709 MiB
2026/11/26 22:21:02.124, 73 %, 44709 MiB
2026/11/26 22:21:03.125, 72 %, 44709 MiB
2026/11/26 22:21:04.125, 66 %, 44709 MiB
2026/11/26 22:21:05.125, 53 %, 44709 MiB
2026/11/26 22:21:06.126, 34 %, 44709 MiB
2026/11/26 22:21:07.126, 38 %, 44709 MiB
2026/11/26 22:21:08.126, 63 %, 44709 MiB
2026/11/26 22:21:09.127, 57 %, 44709 MiB
2026/11/26 22:21:10.127, 64 %, 44709 MiB
2026/11/26 22:21:11.128, 68 %, 44709 MiB
2026/11/26 22:21:12.128, 62 %, 44709 MiB
2026/11/26 22:21:13.128, 71 %, 44709 MiB
2026/11/26 22:21:14.129, 65 %, 44709 MiB
2026/11/26 22:21:15.129, 68 %, 44709 MiB
2026/11/26 22:21:16.130, 70 %, 44709 MiB
2026/11/26 22:21:17.130, 71 %, 44709 MiB
2026/11/26 22:21:18.130, 60 %, 44709 MiB
2026/11/26 22:21:19.131, 71 %, 44709 MiB
2026/11/26 22:21:20.131, 55 %, 44709 MiB
2026/11/26 22:21:21.131, 63 %, 44709 MiB
2026/11/26 22:21:22.132, 67 %, 44709 MiB
2026/11/26 22:21:23.132, 70 %, 44709 MiB
2026/11/26 22:21:24.132, 54 %, 44709 MiB
2026/11/26 22:21:25.133, 71 %, 44709 MiB
2026/11/26 22:21:26.133, 71 %, 44709 MiB
2026/11/26 22:21:27.134, 54 %, 44709 MiB
2026/11/26 22:21:28.134, 71 %, 44709 MiB
2026/11/26 22:21:29.134, 69 %, 44709 MiB
2026/11/26 22:21:30.135, 53 %, 44709 MiB
2026/11/26 22:21:31.135, 49 %, 44709 MiB
2026/11/26 22:21:32.136, 30 %, 44709 MiB
2026/11/26 22:21:33.136, 21 %, 44709 MiB
2026/11/26 22:21:34.136, 9 %, 44709 MiB
2026/11/26 22:21:35.137, 7 %, 44709 MiB
2026/11/26 22:21:36.137, 3 %, 44709 MiB
2026/11/26 22:21:37.137, 0 %, 44709 MiB
2026/11/26 22:21:38.138, 6 %, 44709 MiB
2026/11/26 22:21:39.138, 20 %, 44709 MiB
2026/11/26 22:21:40.139, 35 %, 44709 MiB
2026/11/26 22:21:41.141, 14 %, 44709 MiB
2026/11/26 22:21:42.142, 77 %, 44709 MiB
2026/11/26 22:21:43.142, 65 %, 44709 MiB
2026/11/26 22:21:44.143, 66 %, 44709 MiB
2026/11/26 22:21:45.143, 67 %, 44709 MiB
2026/11/26 22:21:46.144, 66 %, 44709 MiB
2026/11/26 22:21:47.144, 75 %, 44709 MiB
2026/11/26 22:21:48.145, 67 %, 44709 MiB
2026/11/26 22:21:49.145, 67 %, 44709 MiB
2026/11/26 22:21:50.145, 72 %, 44709 MiB
2026/11/26 22:21:51.146, 70 %, 44709 MiB
2026/11/26 22:21:52.146, 56 %, 44709 MiB
2026/11/26 22:21:53.147, 71 %, 44709 MiB
2026/11/26 22:21:54.147, 55 %, 44709 MiB
2026/11/26 22:21:55.147, 59 %, 44709 MiB
2026/11/26 22:21:56.148, 28 %, 44709 MiB
2026/11/26 22:21:57.148, 53 %, 44709 MiB
2026/11/26 22:21:58.149, 71 %, 44709 MiB
2026/11/26 22:21:59.149, 59 %, 44709 MiB
2026/11/26 22:22:00.149, 71 %, 44709 MiB
2026/11/26 22:22:01.150, 72 %, 44709 MiB
2026/11/26 22:22:02.150, 53 %, 44709 MiB
2026/11/26 22:22:03.151, 71 %, 44709 MiB
2026/11/26 22:22:04.151, 70 %, 44709 MiB
2026/11/26 22:22:05.152, 62 %, 44709 MiB
2026/11/26 22:22:06.152, 72 %, 44709 MiB
2026/11/26 22:22:07.152, 54 %, 44709 MiB
2026/11/26 22:22:08.153, 71 %, 44709 MiB
2026/11/26 22:22:09.153, 55 %, 44709 MiB
2026/11/26 22:22:10.153, 72 %, 44709 MiB
2026/11/26 22:22:11.154, 54 %, 44709 MiB
2026/11/26 22:22:12.154, 48 %, 44709 MiB
2026/11/26 22:22:13.155, 18 %, 44709 MiB
2026/11/26 22:22:14.155, 52 %, 44709 MiB
2026/11/26 22:22:15.156, 64 %, 44709 MiB
2026/11/26 22:22:16.156, 70 %, 44709 MiB
2026/11/26 22:22:17.156, 54 %, 44709 MiB
2026/11/26 22:22:18.157, 69 %, 44709 MiB
2026/11/26 22:22:19.157, 71 %, 44709 MiB
2026/11/26 22:22:20.158, 61 %, 44709 MiB
2026/11/26 22:22:21.158, 61 %, 44709 MiB
2026/11/26 22:22:22.158, 71 %, 44709 MiB
2026/11/26 22:22:23.159, 71 %, 44709 MiB
2026/11/26 22:22:24.159, 58 %, 44709 MiB
2026/11/26 22:22:25.160, 57 %, 44709 MiB
2026/11/26 22:22:26.160, 72 %, 44709 MiB
2026/11/26 22:22:27.160, 71 %, 44709 MiB
2026/11/26 22:22:28.161, 65 %, 44709 MiB
2026/11/26 22:22:29.161, 66 %, 44709 MiB
2026/11/26 22:22:30.161, 10 %, 44709 MiB
2026/11/26 22:22:31.162, 69 %, 44709 MiB
2026/11/26 22:22:32.162, 67 %, 44709 MiB
2026/11/26 22:22:33.163, 67 %, 44709 MiB
2026/11/26 22:22:34.163, 69 %, 44709 MiB
2026/11/26 22:22:35.163, 71 %, 44709 MiB
2026/11/26 22:22:36.164, 44 %, 44709 MiB
2026/11/26 22:22:37.164, 61 %, 44709 MiB
2026/11/26 22:22:38.164, 53 %, 44709 MiB
2026/11/26 22:22:39.165, 54 %, 44709 MiB
2026/11/26 22:22:40.165, 64 %, 44709 MiB
2026/11/26 22:22:41.166, 71 %, 44709 MiB
2026/11/26 22:22:42.166, 70 %, 44709 MiB
2026/11/26 22:22:43.167, 70 %, 44709 MiB
2026/11/26 22:22:44.167, 58 %, 44709 MiB
2026/11/26 22:22:45.167, 53 %, 44709 MiB
2026/11/26 22:22:46.168, 72 %, 44709 MiB
2026/11/26 22:22:47.168, 72 %, 44709 MiB
2026/11/26 22:22:48.169, 48 %, 44709 MiB
2026/11/26 22:22:49.169, 53 %, 44709 MiB
2026/11/26 22:22:50.169, 71 %, 44709 MiB
2026/11/26 22:22:51.170, 66 %, 44709 MiB
2026/11/26 22:22:52.170, 71 %, 44709 MiB
2026/11/26 22:22:53.171, 71 %, 44709 MiB
2026/11/26 22:22:54.171, 53 %, 44709 MiB
2026/11/26 22:22:55.171, 69 %, 44709 MiB
2026/11/26 22:22:56.172, 71 %, 44709 MiB
2026/11/26 22:22:57.172, 71 %, 44709 MiB
2026/11/26 22:22:58.173, 60 %, 44709 MiB
2026/11/26 22:22:59.173, 68 %, 44709 MiB
2026/11/26 22:23:00.173, 71 %, 44709 MiB
2026/11/26 22:23:01.174, 59 %, 44709 MiB
2026/11/26 22:23:02.174, 71 %, 44709 MiB
2026/11/26 22:23:03.175, 71 %, 44709 MiB
2026/11/26 22:23:04.175, 55 %, 44709 MiB
2026/11/26 22:23:05.175, 72 %, 44709 MiB
2026/11/26 22:23:06.176, 54 %, 44709 MiB
2026/11/26 22:23:07.176, 37 %, 44709 MiB
2026/11/26 22:23:08.177, 22 %, 44709 MiB
2026/11/26 22:23:09.177, 46 %, 44709 MiB
2026/11/26 22:23:10.177, 57 %, 44709 MiB
2026/11/26 22:23:11.178, 66 %, 44709 MiB
2026/11/26 22:23:12.181, 67 %, 44709 MiB
2026/11/26 22:23:13.181, 57 %, 44709 MiB
2026/11/26 22:23:14.182, 56 %, 44709 MiB
2026/11/26 22:23:15.182, 70 %, 44709 MiB
2026/11/26 22:23:16.183, 68 %, 44709 MiB
2026/11/26 22:23:17.183, 57 %, 44709 MiB
2026/11/26 22:23:18.183, 66 %, 44709 MiB
2026/11/26 22:23:19.184, 65 %, 44709 MiB
2026/11/26 22:23:20.187, 66 %, 44709 MiB
2026/11/26 22:23:21.187, 65 %, 44709 MiB
2026/11/26 22:23:22.187, 65 %, 44709 MiB
2026/11/26 22:23:23.188, 65 %, 44709 MiB
2026/11/26 22:23:24.188, 52 %, 0 MiB
2026/11/26 22:23:25.189, 39 %, 0 MiB
```

### 10. The figures derived

`model/m5_proof.py --m10` and `model/serving.py --m10` read this file: the `RESULT prove` lines of sections 2 and 5,
the tables of samples of section 6, the serving lines and samples of section 9, and for the cycles and the prover gas
of the second program its runs of section 2. The proofs made with SP1's CPU prover are those of part A, of synthetic
models and of a trivial program. For GPT-2 124M they read `research/runs/M9-exit-test.md` and
`research/runs/serving-time.md`.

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
  7. Gemma 3 270M, 16 + 16 tokens, mode checked, prover cuda, compressed
     proving 1387.265 s; setting up the key 17.631 s; building SP1's client 0.827 s; one verification by SP1's client 0.061 s
     proof 1,272,789 bytes; public values 220 bytes; peak resident memory of the proving process 926,584,832 bytes = 0.93 GB
     peak resident memory of the GPU server, another process: 30,567,550,976 bytes = 30.57 GB
     6,886,962,470 cycles and 9,429,216,220 PGU (measured, the record of milestone M10): 4,964,417 cycles and 6,796,983 PGU per second of proving (derived)
  8. a synthetic model (5,668 bytes of weights), 4 + 5 tokens, mode checked, prover cuda, compressed
     proving 1.917 s; setting up the key 16.747 s; building SP1's client 0.853 s; one verification by SP1's client 0.074 s
     proof 1,272,697 bytes; public values 128 bytes; peak resident memory of the proving process 39,776,256 bytes = 0.04 GB
     peak resident memory of the GPU server, another process: 12,516,839,424 bytes = 12.52 GB
     cycles not counted
  9. Gemma 3 270M, 512 + 512 tokens, mode checked, prover cuda, compressed
     proving 5254.337 s; setting up the key 17.637 s; building SP1's client 0.834 s; one verification by SP1's client 0.058 s
     proof 1,276,757 bytes; public values 4,188 bytes; peak resident memory of the proving process 3,435,700,224 bytes = 3.44 GB
     peak resident memory of the GPU server, another process: 46,898,794,496 bytes = 46.90 GB
     30,433,454,400 cycles and 38,556,036,711 PGU (measured, the record of milestone M10): 5,792,064 cycles and 7,337,945 PGU per second of proving (derived)
== what the proofs made with SP1's CPU prover are
  They were made on the development machine's CPU, of a synthetic model with random weights or of a trivial program.
  They say nothing about GPT-2 and do not predict a GPU: no rate is projected from them.
== projections from the proof of 16 + 16 tokens: 1387.265 s of proving (measured), 6,886,962,470 cycles and 9,429,216,220 PGU (measured, the record of milestone M10)
  4,964,417 cycles per second and 6,796,983 PGU per second (derived)
  The rate of one proof, applied to the recorded cycles and PGU of another request. The fixed part of a proof is inside the rate, and proving need not grow in proportion to either.
  512 + 512 tokens, 30,433,454,400 cycles and 38,556,036,711 PGU (measured in the record of milestone M10): 6,130 s by cycles, 5,673 s by PGU, that is 102.2 and 94.5 minutes (projected)
    proved in 5,254.337 s (measured): 0.857 times the projection by cycles, 0.926 times the one by PGU (derived)
== the proof of 512 + 512 tokens, the full request, beside what the proofs of smaller requests project for it
  proved in 5,254.337 s of proving (measured), that is 87.6 minutes (derived)
  from the proof of 16 + 16 tokens, 1,387.265 s: 6,130 s by cycles and 5,673 s by PGU, as projected above; the proof took 0.857 and 0.926 times these (derived)
== the largest samples while a proof was made (measured every few seconds; a peak between two samples is not seen; GB derived)
  16x16: GPU memory in use 27,319 MiB; GPU server 28,111,380 KiB = 28.79 GB of resident memory; 277 samples
  smallest: GPU memory in use 3,577 MiB; GPU server 11,303,064 KiB = 11.57 GB of resident memory; 4 samples
  512x512: GPU memory in use 27,319 MiB; GPU server 44,196,124 KiB = 45.26 GB of resident memory; 1053 samples
== tables of samples: how busy the GPU was, as nvidia-smi gave it at each sample, over the whole command, the set-up of the key included
  gpu-16x16-20261126T100401Z: 277 samples over 1,409 s; GPU utilisation 0 % in 6 of them and 90 % or more in 113 (measured), 75.3 % on average over the samples (derived); largest GPU memory in use 27,319 MiB (measured)
    CPU, samples with the GPU at 0 %: 5 of the 276 that have CPU columns; the machine 3.2 % busy on average, of all its CPUs; SP1's GPU server 461.4 % and the proving command 2.9 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 158 of the 276 that have CPU columns; the machine 6.3 % busy on average, of all its CPUs; SP1's GPU server 1258.0 % and the proving command 0.6 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 113 of the 276 that have CPU columns; the machine 6.4 % busy on average, of all its CPUs; SP1's GPU server 1269.3 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-512x512-20261126T102811Z: 1053 samples over 5,367 s; GPU utilisation 0 % in 31 of them and 90 % or more in 355 (measured), 74.0 % on average over the samples (derived); largest GPU memory in use 27,319 MiB (measured)
    CPU, samples with the GPU at 0 %: 30 of the 1052 that have CPU columns; the machine 1.9 % busy on average, of all its CPUs; SP1's GPU server 190.5 % and the proving command 62.4 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 667 of the 1052 that have CPU columns; the machine 6.0 % busy on average, of all its CPUs; SP1's GPU server 1237.0 % and the proving command 0.1 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: 355 of the 1052 that have CPU columns; the machine 6.0 % busy on average, of all its CPUs; SP1's GPU server 1251.0 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
  gpu-smallest-20261126T100401Z: 4 samples over 15 s; GPU utilisation 0 % in 3 of them and 90 % or more in 0 (measured), 0.5 % on average over the samples (derived); largest GPU memory in use 3,577 MiB (measured)
    CPU, samples with the GPU at 0 %: 2 of the 3 that have CPU columns; the machine 1.7 % busy on average, of all its CPUs; SP1's GPU server 100.2 % and the proving command 3.4 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 1 to 89 %: 1 of the 3 that have CPU columns; the machine 1.7 % busy on average, of all its CPUs; SP1's GPU server 118.0 % and the proving command 0.0 % of one CPU on average (samples measured, averages derived)
    CPU, samples with the GPU at 90 % or more: none
== every proof of Gemma 3 270M with the configuration of its run (its RUN line; proving times, samples and counters measured; averages, shares and ratios derived). One proof of each configuration: a ratio between two of them is of two runs, not of two configurations
  m10-16x16, 16 + 16 tokens: every CPU; the container's quota 30.60 CPUs; SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8; SP1's log raised by RUST_LOG
     proving 1,387.265 s, 1.000 times the first proof of this request on machine m10 (m10-16x16); 277 samples: the GPU 75.3 % on average, at 0 % in 6 of them (2.2 %); CPUs used on average: the container 12.46, the GPU server 12.48; throttled in 234 of 14,086 periods (1.7 %)
  m10-full, 512 + 512 tokens: every CPU; the container's quota 30.60 CPUs; SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8; SP1's log raised by RUST_LOG
     proving 5,254.337 s, 1.000 times the first proof of this request on machine m10 (m10-full); 1053 samples: the GPU 74.0 % on average, at 0 % in 31 of them (2.9 %); CPUs used on average: the container 12.13, the GPU server 12.30; throttled in 623 of 53,677 periods (1.2 %)
  As a table:
  | Run | Tokens | CPUs | Settings | Proving, s | Over the first on its machine | GPU, mean % | Samples at 0 %, % | Container CPUs, mean | GPU server CPUs, mean | Periods throttled |
  |---|---|---|---|---|---|---|---|---|---|---|
  | m10-16x16 | 16 + 16 | all | SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8 | 1,387.265 | 1.000 | 75.3 | 2.2 | 12.46 | 12.48 | 1.7 % |
  | m10-full | 512 + 512 | all | SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8 | 5,254.337 | 1.000 | 74.0 | 2.9 | 12.13 | 12.30 | 1.2 % |
== each proof beside the proof of the request of the same size of the other model, with the same settings, in research/runs/M9-exit-test.md (proving times, cycles and PGU measured; ratios and rates derived). Two models, two programs, two machines and one proof each: no ratio here is of one thing changed
  16 + 16 tokens, SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8:
     Gemma 3 270M, run m10-16x16: 1,387.265 s of proving; GPT-2 124M, run m1-R5: 426.886 s; the first over the second 3.250
     cycles 6,886,962,470 against 3,188,878,237, 2.160 times; PGU 9,429,216,220 against 4,347,023,801, 2.169 times (the record of milestone M10; the record of milestone M7, step 3e)
     per second of proving: 4,964,417 cycles and 6,796,983 PGU against 7,470,093 and 10,183,102: 0.665 and 0.667 times
     the proving time of GPT-2 124M times the ratio of PGU would be 926 s; the proof took 1.498 times that
  512 + 512 tokens, SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8:
     Gemma 3 270M, run m10-full: 5,254.337 s of proving; GPT-2 124M, run m1-full: 2,484.701 s; the first over the second 2.115
     cycles 30,433,454,400 against 18,836,985,890, 1.616 times; PGU 38,556,036,711 against 21,618,071,690, 1.784 times (the record of milestone M10; the record of milestone M7, step 3e)
     per second of proving: 5,792,064 cycles and 7,337,945 PGU against 7,581,188 and 8,700,472: 0.764 and 0.843 times
     the proving time of GPT-2 124M times the ratio of PGU would be 4,431 s; the proof took 1.186 times that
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
  512x512: 7 lines over 51.031 s
         0.000  initializing cuda prover
         0.413  Server listening @ /tmp/sp1-cuda-0.sock
         0.063  Connection accepted
        17.525  Running setup
         0.112  starting proof generation mode=Compressed
         7.862  Proving with mode: Compressed
        25.056  ProveShard{proof_id=proof_01m8bpfqtwf11bbjcz4ag0cn3c task_id=local_worker_01m8bpgdf6fjrsv930tqxe1jn4}: sp1_prover::worker::prover::core: Initializing fixed PK cache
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
      0.25 s      56,262,656 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.47 s       8,257,536 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier-gemma3/target/release/intgp ... 3df --semantics intgemma3-v1 2>&1 && echo 'exit code 0'
      0.06 s      56,098,816 bytes =  0.06 GB  /usr/bin/time -l env -u PROTOC cargo build --release --locke ... '^(warning|error|    Finished)| real |maximum resident'
      0.17 s       8,126,464 bytes =  0.01 GB; footprint 0.01 GB  /usr/bin/time -l crates/verifier-gemma3/target/release/intgp ... 3df --semantics intgemma3-v1 2>&1 && echo 'exit code 0'
$ python3 -I model/serving.py --m10
measured inputs: serving research/runs/M10-exit-test.md; proving research/runs/M10-exit-test.md
== serving Gemma 3 270M at full load on one GPU (wall times, requests and tokens measured; the rest derived)
  16 + 16 tokens, max_num_seqs 256: 3 timed runs of 65,536 requests, 1,048,576 reply tokens each; wall time 52.689 to 55.709 s, mean 54.249 s
      8.2777e-04 GPU-seconds per reply (runs 8.0397e-04 to 8.5005e-04); 19,329 reply tokens and 1,208.1 replies per second
  16 + 16 tokens, max_num_seqs 1024: 3 timed runs of 65,536 requests, 1,048,576 reply tokens each; wall time 52.774 to 56.706 s, mean 55.272 s
      8.4338e-04 GPU-seconds per reply (runs 8.0527e-04 to 8.6526e-04); 18,971 reply tokens and 1,185.7 replies per second
  512 + 512 tokens, max_num_seqs 256: 3 timed runs of 2,048 requests, 1,048,576 reply tokens each; wall time 89.335 to 90.727 s, mean 89.922 s
      4.3907e-02 GPU-seconds per reply (runs 4.3621e-02 to 4.4300e-02); 11,661 reply tokens and 22.8 replies per second
  512 + 512 tokens, max_num_seqs 1024: 3 timed runs of 8,192 requests, 4,194,304 reply tokens each; wall time 381.186 to 382.819 s, mean 382.143 s
      4.6648e-02 GPU-seconds per reply (runs 4.6531e-02 to 4.6731e-02); 10,976 reply tokens and 21.4 replies per second
== b, the GPU-seconds per served reply, and the multiple of serving cost: seconds of proving over b (derived)
  16 + 16 tokens: b = 8.2777e-04 s at max_num_seqs 256, the faster of 256, 1024; 8.3557e-04 s over all 6 timed runs
      proved in 1387.265 s of proving (measured, research/runs/M10-exit-test.md): multiple 1.68 x 10^6 at the faster level, 1.66 x 10^6 over all runs
  512 + 512 tokens: b = 4.3907e-02 s at max_num_seqs 256, the faster of 256, 1024; 4.5278e-02 s over all 6 timed runs
      proved in 5254.337 s of proving (measured, research/runs/M10-exit-test.md): multiple 1.20 x 10^5 at the faster level, 1.16 x 10^5 over all runs
== one request served alone, a batch of one: not the yardstick, which serves at full load (mean of the runs measured; the rest derived)
  16 + 16 tokens: 0.0362 s at max_num_seqs 256 (5 runs); 0.0357 s at max_num_seqs 1024 (5 runs); mean 0.0360 s; proving over it 3.86 x 10^4
  512 + 512 tokens: 1.2411 s at max_num_seqs 256 (5 runs); 1.2385 s at max_num_seqs 1024 (5 runs); mean 1.2398 s; proving over it 4.24 x 10^3
== ratios (derived)
  16 + 16 tokens: slowest over fastest timed run at max_num_seqs 256: 1.057; b at 256 over b at 1024: 0.981; one request alone over b: 43.4
  512 + 512 tokens: slowest over fastest timed run at max_num_seqs 256: 1.016; b at 256 over b at 1024: 0.941; one request alone over b: 28.2
  512 + 512 tokens over 16 + 16: serving (b) 53.0 times, proving 3.79 times
== the GPU in the samples of nvidia-smi, one about every second (measured; counts and averages derived)
  1901 samples from 2026/11/26 21:51:44.331 to 2026/11/26 22:23:25.189; 1874 of them with GPU memory in use, in 2 stretches
  stretch 1, 2026/11/26 21:51:59.342 to 2026/11/26 22:00:08.554: 490 samples, utilisation 46.8 % on average, 90 % or more in 7, 70 % or more in 19, 0 % in 33; at most 44,637 MiB
  stretch 2, 2026/11/26 22:00:19.558 to 2026/11/26 22:23:23.188: 1384 samples, utilisation 54.8 % on average, 90 % or more in 0, 70 % or more in 396, 0 % in 34; at most 44,709 MiB
  all stretches: utilisation 52.7 % on average, 90 % or more in 7 of 1874 samples. The stretches include loading the model, warming up and the requests served alone, not only the timed runs
== the full request of 512 + 512 tokens, beside GPT-2 124M (times measured; multiples and ratios derived)
                        served, b         proved       multiple
  Gemma 3 270M       4.3907e-02 s    5,254.337 s    1.20 x 10^5
  GPT-2 124M         3.0962e-02 s    2,484.701 s    8.02 x 10^4
  the first over            1.418          2.115          1.491
  GPT-2 124M: served as in research/runs/serving-time.md, proved in the run m1-full of research/runs/M9-exit-test.md, with the same settings of SP1 as the proof of Gemma 3 270M (SP1_WORKER_VERIFY_INTERMEDIATES=false, SP1_WORKER_USE_FIXED_PK=true, SP1_WORKER_NUM_CORE_WORKERS=8)
  Each model was served with vLLM in bfloat16 on one L40S and proved, as its integer model, on one L40S: four rented machines of one kind, one run of each. The float model is served and the integer model proved.
```

### 11. What the second architecture touched, with the documents and the record

The table of section 2 again, at commit `6f8ead3`, the last before this section was added: the documents and this
record are in it.

```
$ git rev-parse HEAD
6f8ead3f0b917462dc4b7362dc5b5c9107d9a09e
$ python3 -I model/m10_touched.py
== what milestone M10 touched: git diff --numstat a8e8ad0 6f8ead3 (derived)
   147 files; 19,853 lines added, 315 lines removed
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
   cost model                                 2        2        0          880             27
   documents and records                      2       14        0        6,264             31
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
   17 dependencies on SP1's crates in crates/*/Cargo.toml at 6f8ead3, pinned to: =6.10.0
   lines about them changed in the manifests that were there before M10: 0
```

### 12. Tests

`scripts/test-all.sh --quick`, once, in the clone of section 2 at commit `6f8ead3`, after everything above: the lines
that name a step, the totals of the test commands, and the time and memory of the whole. The full suite, which runs
every exit test, was not run; the exit test of part A is section 2.

```
$ /usr/bin/time -l scripts/test-all.sh --quick
=== 1/17 cost model scripts run (model/model.py, designs.py, m0_sp1.py, m1_products.py, m1_runs.py, m2_guest.py, m3_bounds.py, m3_checked.py, m4_tamper.py, m5_proof.py, serving.py, m7_guest.py, m10_gemma3.py, m10_touched.py)
ok
=== 2/17 packed kernel equals the plain loop (model/kernels)
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 3/17 field arithmetic modulo 2^61 - 1 equals 128-bit remainders (spike/m0/field)
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 4/17 guest results equal native values at small sizes: hash, sum, hint, field (spike/m0/host)
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.74s
=== 5/17 integer GPT-2 and integer Gemma 3, Python: primitives against the test vectors, synthetic models against plain integers; the check of the matrix products a second time in Python, on the synthetic models (convert/tests)
Ran 47 tests in 15.847s
OK
=== 6/17 integer GPT-2 and integer Gemma 3, Rust: the same vectors and synthetic models, the claim encoding, the native reference of a request, the check of the matrix products and the witness, and the native side of the tamper cases with a sweep over every hint of a request (crates/model, gemma3, claim, check, host), first with overflow checks, then optimised
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 4.48s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.54s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.15s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.45s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.71s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.47s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.32s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.05s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 8.89s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 9.46s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
=== 7/17 crates/model, crates/gemma3 and crates/check have no floating point and compile for SP1's guest target
no f32 or f64 in crates/model/src, crates/gemma3/src and crates/check/src
=== 8/17 the guest in SP1's executor, in mode plain and in mode checked, equals the native forward pass on the synthetic models; claims and hints it must refuse; the tamper cases, each refused for its reason; the guest program holds no path of this machine and is the one the verifier accepts proofs of; its inner loops can be read; the command prove with SP1's mock prover (crates/sp1, crates/guest)
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.83s
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.75s
test result: ok. 9 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.42s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.49s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.94s
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 10.46s
ok: model/guest_loops.py reads the guest's disassembly
=== 9/17 the verifier on files that are no proofs and on forged ones, and its comparison of claims; the scripts of milestone M5 on made-up input; model/m5_proof.py on made-up lines; model/serving.py on made-up lines and the serving scripts (crates/verifier, tests/m5, tests/serving)
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.35s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.34s
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
Ran 83 tests in 135.906s
OK
Ran 64 tests in 2.636s
OK
Ran 22 tests in 0.434s
OK
=== 10/17 full-size M0 exit test: skipped (--quick)
=== 11/17 M1 exit test on GPT-2 124M: skipped (--quick)
=== 12/17 M2 exit test, GPT-2 124M in the guest, mode plain: skipped (--quick)
=== 13/17 M3 exit test, GPT-2 124M in the guest, mode checked: skipped (--quick)
=== 14/17 M4 exit test, the tamper cases on GPT-2 124M in the guest: skipped (--quick)
=== 15/17 M5 exit test, part A, real proofs with SP1's CPU prover: skipped (--quick)
=== 16/17 M7 exit test, GPT-2 124M in the guest with the program of M7: skipped (--quick)
=== 17/17 M10 exit test, part A, the integer Gemma 3 270M: skipped (--quick)
wall time of this script: 218 s
ALL TESTS PASSED
      218.51 real       156.08 user        18.16 sys
          2528657408  maximum resident set size
```

### 13. The verifiers, and the round of fixes

Two verifier agents that had not built the milestone read it at commit `149f1fd`, each in a clone of its own, and
changed nothing: one checked the numbers and the proofs, the other what is said of the model and of what the milestone
changed, and the repository's rules. One round, on the owner's word.

**What they found to hold.** The first: both guest programs build to their recorded files, and nothing under
`crates/guest`, `crates/claim`, `crates/verifier/src` or its `program.txt` differs from `main`; both proofs verify in
its clone, the ten changed cases refused for each, and the first verifier refuses the proof of the full request for
its program; every file of the machine has the SHA-256 of its list; the output of every figures script is the one
this record quotes, and every figure of the summary, of `RESULTS.md`, `README.md`, `CLAUDE.md`, the plan's status, the
log, `docs/00-question.md` and H16 is in a script's output or a measured line, but for the points below;
`scripts/test-all.sh --quick` passes in its clone in 346 s; nothing of the rental is in the added lines. The second:
the tensors, parameters, configuration values and hashes of the model's files are as `gemma3-findings.md` and SPEC-0004
state them; the sections of SPEC-0004 on RMSNorm, the rotation, the window and the first token say what the code does;
no existing line of `crates/check/src` or `crates/model/src` changed and no SP1 version; the second guest does the
first one's steps in the same order with the same messages; `Layout::gemma3` is written from SPEC-0004 and the formula
of its section 7.3 gives 8,803,456 and 318,279,680; no security claim, credential, rental detail or file of the model
is tracked; the twelve quotations of the Gemma terms are word for word in the saved pages.

**What they asked for, and what was done** (commit after this section):

| Asked | Done |
|---|---|
| The integer model itself is nowhere compared with the float model past the window, though SPEC-0004, section 11, says so | a test added to `convert/tests_download/test_gemma3.py`, and run (below): 243 of 256 positions past the window agree by top token, 114 of 256 with the window taken out (measured) |
| The summary's shard sizes, given once for both proofs | both pairs given |
| The settings of the proof of 16 + 16 tokens: its `SERVER-ENV` line is empty | said in the summary, with what shows the settings at work |
| "Nearly the same time per shard" fits a core shard's permit better than a normalize proof's | the medians are named where it is said (here, `RESULTS.md`, the log) |
| Rows for the proving scripts and the host side in the table of what was touched | added |
| 502 elements without a grade; 87.6 minutes graded measured; 256 against 255 CPUs; which clone ran the quick suite; the heading of section 11; the row that named this section before it existed | corrected |
| H16: a ratio no script prints, counts added up in prose | the ratio taken out, the counts given as the script prints them |
| `README.md`: "nothing else in the prover changed"; "only GPT-2 124M was run"; 8.02 x 10^4 without its model; SPEC-0004 missing from "Read more" | corrected |
| `crates/README.md`, `CLAUDE.md`: what `crates/model` gained is not generic | said as it is |
| `gemma3-findings.md`: a difference of 7.1 x 10^-5 that no test prints | replaced by the test's bound |
| `docs/06-sources.md` has nothing of M10 | a section added |
| SPEC-0004, section 8: 50 digits where `tables.py` has 60; `CLAUDE.md`: the downloaded files are GPT-2's and Gemma's | corrected |

Not done: a doc comment in `crates/model/src/shape.rs` names `Checked::with_shape`, which is the free function
`with_shape` (a change under `crates/model` needs the program tests run, and the comment misleads nobody who reads the
next line); the header comments of `crates/verifier-gemma3/program.txt`, which the command `vkey` writes, name the
first program's command. Both are left for a later change of those files.

The added test, run in the working copy:

```
$ convert/.venv/bin/python -I -m unittest discover -s convert/tests_download -p 'test_gemma3.py' 2>&1 | grep -v 'Redirects are currently' | tail -6
.......WINDOW integer model against transformers, same top token: positions 256 to 511: 238 of 256; positions 512 to 767: 243 of 256; the same positions with no window: 114 of 256
..
----------------------------------------------------------------------
Ran 9 tests in 57.897s

OK
```

