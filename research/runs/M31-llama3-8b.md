# Record of milestone M31: Llama 3.1 8B through build B's general prover, on a rented machine's CPUs

**State, 17 Dec 2026: done on a rented machine's CPUs, the tamper cases on the laptop. Nothing was run on a card.**
Milestone M31 is part 3 of roadmap item 23 and the first model of stage 4's item b
([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md), "Now", 4b; section 15 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). It takes Llama 3.1 8B through build B's general
prover with the program that milestone M33 recorded, unchanged: the integer model's fidelity to the float model; one
request of 16 + 16 tokens proved on the CPUs, verified natively and in SP1's executor, with its tamper cases; and the
memory that its full request of 512 + 512 tokens needs, counted phase by phase as the card's prover would hold it,
against the three limits of the machine the benchmark proves on: one H200, at least 200 GiB of host memory and at least
500 GiB of disk (asserted, the benchmark's standard). The maintainer chose a rented machine with 755 GiB of memory and
no GPU for it, instead of the laptop and its 24 GiB: so that the float model loads whole, 32 GB in float32, the tamper
cases run faster, and the full request's memory is measured rather than derived (its witness alone is 352 GB). The run
was made there, on its CPUs, but for the tamper cases of the request of 16 + 16 tokens: each of most of them makes a
whole proof again, which would have taken that machine about 23.5 hours more (projected), and they ran on the laptop
instead. This record holds what `scripts/m31-llama3-8b.sh` measured on both and what `model/m31_llama3_8b.py` derives
from it.

**Cost.** 12.47 hours of one rented machine, from its creation to its deletion (derived by `model/m31_llama3_8b.py`
from the two times, asserted). The machine had three NVIDIA L40 cards, which the run did not use: 0 GPU-hours of work,
37.4 GPU-hours if the rented cards are counted (derived). The tamper cases then ran on the laptop. No rental provider
is named here and no price is given (D-014).

Llama 3.1 8B and Llama 3.2 1B are Meta's models, released under Meta's Llama 3.1 and Llama 3.2 Community License
Agreements; whoever runs `scripts/m30-setup.sh` is bound by them. Llama 3.1 8B's files were downloaded from Meta's
repository by that script on the laptop, copied to the machine over SSH, and held there to what Hugging Face
publishes for the pinned revision (the transcript, section 1). No access token was on the machine. GPT-2 124M,
OpenAI's model, was downloaded there by `scripts/m1-setup.sh`, for the build's control.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure. **A refused tamper case shows that this change was refused, and nothing about changes that were
not tried.** The gas is of SP1's executor: it is no proving time. The CPU prover's times predict no GPU, and nothing
here compares the speed of two systems. The census counts the bytes that the card's prover would hold; nothing was
run on a card.

Every number below is graded:
- **measured**, with its command in the transcript below;
- **derived** by `model/m31_llama3_8b.py` from the RESULT lines of this record (the weights file's size from
  `SPEC-0005`'s layout, the shares and ratios, the gas with the input rows, the card's range, the host by
  `model/m32_plan.py`'s rule, the disk at 512 + 512 tokens from 128 + 128's, what one block holds), or by
  `convert/intgpt2/fidelity.py` (the percentages of fidelity);
- **asserted**: the limits of the benchmark's machine and an H200's memory, each with its source.

Words used below. **The census** is `tensor model-memory`'s count of the bytes that the card's prover holds in each
phase of a request (`crates/tensor-host/src/memory.rs`): the witness, the commitment, the lookup arguments, the
zero-checks, the boxes' values, the request's opening and `R`'s opening. It makes the request's witness and lays it
out as the card's prover does, and proves nothing. **The benchmark's machine** is the one on which the
inference-proofs benchmark runs every prover row, `prover-h200-hosted`: one H200 SXM, at least 200 GiB of host memory
and at least 500 GiB of disk (asserted: the benchmark's `STANDARD.md`, section 4.6, at commit `353ee63c` of
https://github.com/ai-verification-observatory/inference-proofs, read 17 Dec 2026). An H200 has 141 GB as NVIDIA
states it (asserted); the recorded program's prover saw 150,121 MB of it on M27's H200 (measured,
[`M27-h200.md`](M27-h200.md)). **Resident** is a process's peak resident memory with its children: the kernel's
high mark, and its own pages and the mapped files' pages sampled twice a second (`scripts/m31-measure.py`).
**`request_s`**, **`R`'s values from the file**, **prover gas**, **with the input rows**, **the form** and **the
piece** are as in M30's record ([`M30-llama3.md`](M30-llama3.md)). **A block** is one of the model's 32 decoder
blocks.

## What was found

**The integer model follows the float model as closely as Llama 3.2 1B's does, or more.** Llama 3.1 8B's weights
file, 8,038,383,436 bytes, is the size `SPEC-0005`'s layout gives for its description (measured; derived), made by
M30's converter unchanged. By `SPEC-0005`'s section 10:

| The integer model against the float model | Llama 3.1 8B | Llama 3.2 1B (M30) | Grade |
|---|---|---|---|
| Top-token agreement, teacher-forced, every position of the 20 prompts | 1,037 of 1,058, **98.02 %** | 1,025 of 1,058, 96.88 % | counts measured; percentages derived |
| The lowest prompt | p05, 47 of 50, 94.00 % | p05, 44 of 50, 88.00 % | the same |
| The first position of a prompt, one token of context | 20 of 20 | 20 of 20 | measured |
| Greedy replies of 16 tokens identical | 16 of 20 prompts, 80.00 % | 15 of 20, 75.00 % | counts measured; percentages derived |
| Reply positions holding the same token; matched leading tokens | 293 of 320, 91.56 %; 292 of 320, 91.25 % | 278 of 320, 86.88 %; 275 of 320, 85.94 % | the same |
| Values changed by a clamp, over every pass | 87: 84 of the activation's input, 3 of the residual stream | 16, all of the activation's input | measured |

**Its request of 16 + 16 tokens is proved, verified natively and accepted by the recorded program in SP1's executor; its
56 tamper cases are refused, natively and in the guest, on the laptop.** On the rented machine's CPUs, at a piece of
2^22, `R`'s values read from the mapped weights file (section "The request of 16 + 16 tokens" below):

| Llama 3.1 8B's request of 16 + 16 tokens | Figure | Grade |
|---|---|---|
| `R` by streaming at 2^33, in 479 columns, saved beside the weights file | committed in 2,289.3 s; 1,073,742,136 bytes saved | measured |
| The proof, on 184 threads | 4,309.1 s, of which the witness 24.5 s; `R`'s opening 2,357.9 s of it and the batching 1,041.4 s; 12,253,144 bytes | measured |
| Its peak memory on the CPUs | 22,587 MB resident, of which its own pages at most 14,678 MB and the rest the weights file's | measured; the parts sampled |
| Verified natively | in 0.488 s; its outputs `crates/llama3`'s | measured |
| The guest in SP1's executor, gas estimation on | exit code 0, its public values the claim, `C` and the description's SHA-256; 388,544,419 PGU reported, 405,546,424 with the input rows, in the form of one tree a lookup argument, at a piece of 2^22 | measured; with the input rows derived |
| The 56 tamper cases, natively and in the guest, on the laptop | 56 made in 22,146.8 s, all refused, each with exit code 1; the command, its honest proof first, 23,559.6 s; a peak of 15.73 GiB resident and a footprint of 13.34 GiB; 6,435 MB swapped out | measured |

The gas is SP1's executor's estimate, not a proving time. The times are of the rented machine's CPUs and predict no
GPU. A refused tamper case shows that this change was refused, and nothing about changes that were not tried.

**Its full request of 512 + 512 tokens does not fit the benchmark's machine: the card's memory and the host's are
both short, about twice over; the disk has room.** Counted by the census at a piece of 2^28, the cards' piece, with
nothing proved:

| Llama 3.1 8B's full request, 512 + 512 tokens, against the benchmark's machine | Needs | The machine | Grade |
|---|---|---|---|
| The card: the census's peak, at `R`'s opening | 235,639 MB, up to 256,324 MB with what the card's pool does not hold | one H200: 141 GB as NVIDIA states it, 150,121 MB as the program's prover saw it | measured; the top derived; the machine asserted |
| The card: the census's lowest phase, the boxes' values | 200,541 MB | the same | measured |
| The host: by `model/m32_plan.py`'s rule, the witness in mapped files as on the card's machine | 342.8 to 413.0 GiB | at least 200 GiB; held against 180 GiB, room left for the system | derived; the machine asserted, the margin assumed |
| The host: the census's own peak on this machine, the witness in mapped files; in memory | 348.9 GiB resident; 359.7 GiB | the same | measured |
| The disk: the witness's files, mapped at once | 351,922 MB, 327.8 GiB; with the weights file and the saved `R`, 336.2 GiB | at least 500 GiB | measured; the sum derived |

- **The card**: every phase needs more than one H200 holds, from 1.42 times 141 GB (the boxes' values) to 1.67 times
  at the peak, 1.82 times with the top of the range (derived). The census is the card's own count: on Llama 3.2 1B's
  full request, made again on this machine, it is the census M32 made on the laptop, to the byte, 81,150,804,256 bytes
  at its peak, which the H200's pool held in M32's run to within 1 MB (measured). What the pool does not hold, the
  card's context and the libraries' own memory, put `nvidia-smi`'s highest reading 8.8 % above the census during that
  request; carried to Llama 3.1 8B as the top of the range above (derived). Over M32's three models it was about the
  same bytes each time, +7,124 MB to +9,076 MB, not the same share: with those bytes the peak is 242,762 to 244,715 MB,
  inside the range (derived).
- **The host**: `model/m32_plan.py`'s rule, which M32's runs on an H200 held for Llama 3.2 1B, counts 8 bytes a cell
  and an output of the witness, resident in the mapped files' pages, with the weights file, the saved `R` and a rest
  measured on GPT-2 124M's full request (M27), kept or grown with the cells (derived by `model/m31_llama3_8b.py`).
  The census on this machine, where nothing was short, held 348.9 GiB resident with the witness in mapped files,
  inside that range, 1.94 times 180 GiB (measured; derived). Whether the kernel could give back the mapped files'
  pages on a machine of 200 GiB, and at what cost in time, was not measured.
- **The disk**: the witness's files took 8 bytes a cell and an output of the request, to the 0.1 MB that the reading
  gives, at 128 + 128 tokens as at 512 + 512: 351,922.1 MB at 512 + 512 (measured). The census with the witness in those
  files gave the same bytes in every phase as with it in memory (measured).
- **Where the peak is**: at `R`'s opening, for all three lengths measured: 73,370 MB at 16 + 16 tokens, 104,240 MB at
  128 + 128 and 235,639 MB at 512 + 512 (measured). `R`, the commitment of the weights, holds 64,273 MB of it at
  every length: its cells, 4 bytes an element of 8,032,092,115, held from the commitment to the end, and at its
  opening its 479 columns of 2^24 rows made from the weights file, as many bytes again (derived from the census).
- **What the peak holds** (described, not designed; section "The full request's memory" below): the request's
  columns, 168,108 MB, are 71 % of it, and one block of the 32 accounts for 3.07 % of the request's cells, 1.81 %
  being outside the blocks (derived from the layouts with 1, 2 and 32 blocks, which add up exactly). Held whatever
  the number of blocks in one phase: `R`'s cells, 32,128 MB; at `R`'s opening its columns and batching, 35,366 MB more;
  a lookup argument's tree and inputs at the piece of 2^28, 17,180 MB, which follow the piece.
- **The program is the recorded one**: `tensor model-program` printed 1,609,104 bytes, SHA-256 `cfcd7e44…6052`, the file
  `crates/tensor-model-verifier/program.txt` records (measured). Built from source on this machine, the guest was
  another file: 1,609,120 bytes, SHA-256 `881a9639…1ef5`, another key (measured). The build is held to one program
  across the folders of one machine only (`programs/README.md`); as the rented machines of milestones M20 to M27 did
  with the files of their bundle, the tracked file `programs/tensor-model-guest` was put where the build reads it and
  `tensor` built again with `SP1_SKIP_PROGRAM_BUILD=true` ("How it was run"). The slice's and the block's guests, never
  recorded programs, are this machine's builds. Nothing under `crates/tensor-model-guest`, `crates/tensor/model`,
  `crates/tensor/full` or `crates/tensor/verify` changed, and no prover code changed.

## The integer model's fidelity

Measured before any request was proved, by `SPEC-0005`'s section 10, as Llama 3.2 1B's was in M30: the float model's
top token, teacher-forced, at every position of the 20 prompts of `tests/prompts/prompts.json`, tokenised with Llama
3's tokenizer and each begun with the beginning-of-text token (`tests/prompts/llama3.prompts.tokens.txt`, the token
ids M30 tracked, checked again on this machine with the model's tokenizer). The float model is the published Llama
3.1 8B at the pinned revision, its bfloat16 weights widened to float32, run unchanged in PyTorch on this machine's
CPUs (`convert/intgpt2/llama3/floatref.py`, which loads the whole model, about 32 GB, and ran as it is; 354 s). The
integer model is `out/llama3-8b-int.bin`, run by the NumPy forward pass of `SPEC-0005` (`convert/intgpt2/fidelity.py`,
3,764 s on one core). Fidelity is reported, not required; these figures are over Llama 3's token sequences of the
texts, and are not the benchmark's figure. The output is in the transcript, section 3.

- **Where the 21 positions that differ are**: spread over 16 of the 20 prompts, one to three each; p03, p07, p13 and
  p15 agree at every position. The lowest prompts are p05 (94.00 %), p14 (95.92 %), p09 (96.08 %) and p11 (96.36 %);
  Llama 3.2 1B's were p05 (88.00 %), p14 (91.84 %) and p16 and p19 (94.44 %).
- **The clamps**: the activation's input was clamped 84 times and the residual stream 3 times over every pass, where
  Llama 3.2 1B's activation was clamped 16 times and its residual stream never. No query, key, value or logit was
  clamped. `SPEC-0005` takes the units of the residual stream and of the activations from the calibration text; a
  wider residual stream or a unit a block, which section 13 leaves open, was not tried: the integers are `SPEC-0005`'s
  as written.
- **The greedy replies** differ on four prompts: p06 from its 8th token, p09 from its 12th, p12 from its 6th and p16
  from its 14th (one later token the same again).
- **The program the proof uses, against the one measured.** The figures above are of the NumPy forward pass; the
  prover's witness is held to `crates/llama3`, the Rust integer model, and the two have been held to each other on
  synthetic models only. The stage `agree` set them side by side on the real model: `tensor model-request` wrote
  `crates/llama3`'s greedy reply of 16 tokens to each whole prompt (20 processes at once, 44 s), and on every prompt
  it has, against the float model's reply, the same number of tokens the same, of leading tokens and the same
  identity as NumPy's in the table (measured; `model/m31_llama3_8b.py` checks it prompt by prompt). On the 16 prompts
  whose replies are the float model's, the two integer models' replies are therefore the same token for token; on
  the other four only the counts are known to be the same, and no teacher-forced pass of `crates/llama3` was set
  beside NumPy's.

Beside it, Gemma 3 270M's figure of M10 was 95.85 %, on Gemma's own token sequences of the same texts: the figures
say how closely each integer model follows its own float model, and do not rank the models.

## The request of 16 + 16 tokens: `R`, the proof, the guest and the tamper cases

**The program and the control.** `tensor model-program` printed the recorded program before anything was proved
(measured; "What was found"). GPT-2 124M's `R` by streaming, the build's control, was M19's, `96361072…7777`,
committed in 39.9 s (measured).

**`R`.** Llama 3.1 8B's `R` by streaming at 2^33, in 479 columns, `b0ea893c…a73a`, was committed in 2,289.3 s at a
peak of 8,044 MB resident, of which the weights file's pages at most 7,319 MB and the command's own 3,648 MB
(sampled), and saved beside the weights file, 1,073,742,136 bytes (measured). The request and the tamper cases read
it back from that file, which `tensor` reads only for the weights file and the description it names by their
SHA-256, and only if its tree gives its root (`crates/tensor/model-prove/src/rstream.rs`, `load`).

**The proof.** The request of 16 + 16 tokens (`tests/requests/llama3-8b-16x16.txt`) at a piece of 2^22, `R`'s values
read from the mapped weights file: 4,309.1 s, of which the witness 24.5 s and the proof 4,284.6 s, on 184 threads
(measured). Two phases took most of the proof: `R`'s opening, 2,357.9 s (55 %), and the batching, 1,041.4 s (24 %)
(measured; the shares derived). The proof is 12,253,144 bytes, verified natively in 0.488 s; its reply is the
request file's and its outputs are `crates/llama3`'s (measured). Its peak was 22,587 MB resident, of which its own
pages at most 14,678 MB and the weights file's the rest (sampled). That is the CPU prover's memory, not the card's:
for the card's prover the census counts 73,370 MB at the same length and piece (measured).

**The guest.** In SP1's executor with gas estimation on, the guest accepted the proof stage after stage, with exit
code 0 and its public values the claim, `C` and the SHA-256 of `descriptions/llama-3.1-8b.txt`: 388,544,419 PGU
reported over every stage, 405,546,424 PGU with the input rows (measured; derived), in the form of one tree a lookup
argument, at a piece of 2^22. The gas is SP1's executor's estimate, not a proving time.

**The tamper cases.** `tensor model-tamper` makes the honest proof, then the 56 changed cases, and runs each natively
and in the guest; each case that changes the witness makes a whole proof again (`Maker::case`,
`crates/tensor/model-prove/src/tamper.rs`). On the machine the step was stopped after 9,375.6 s, past its honest proof
and before any case was printed (exit code -15, SIGTERM; measured): at Llama 3.2 1B's ratio of its cases to its proof on
the laptop, 19.75 (M33), the cases would have taken about 23.5 hours more there (projected), and the maintainer chose to
run them on the laptop. The stage `tamper` did so, at the same commit: the weights file and the `R` saved on the machine
were copied to the laptop, and before the cases the stage printed the recorded program, the weights file's SHA-256, the
one Llama 3.1 8B's `R` names, and the saved `R`'s size, the machine's (measured; `model/m31_llama3_8b.py` holds the
three). On the laptop the 56 cases were made in 22,146.8 s and all refused, natively and in the guest, each with exit
code 1 and for its reason, the panic's file and message word for word; the command, its honest proof first, took
23,559.6 s (6.5 hours, derived) at a peak of 15.73 GiB resident and a footprint of 13.34 GiB, with 6,435 MB swapped out
while it ran (measured). The laptop's times are of another machine and are not set beside the rented machine's. A
refused tamper case shows that this change was refused, and nothing about changes that were not tried.

## The full request's memory: the card, the host and the disk

The census, `tensor model-memory WEIGHTS REQUEST PIECE [STORE]`, at a piece of 2^28, the cards' piece, on Llama 3.1
8B's request files of 16 + 16, 128 + 128 and 512 + 512 tokens (`tests/requests/llama3-8b-*.txt`, made on this
machine by `tensor model-request`: the first tokens of `p01` and of `long1024` as the prompt, the integer model's
greedy reply, `crates/llama3`'s), with the witness in memory or in mapped files (the folder STORE); and on Llama 3.2
1B's full request (`tests/requests/llama3-1b-512x512.txt`), the census M32 made on the laptop before its run on an
H200. It counts what the card's prover would hold; the host's and the disk's figures are this machine's readings and
`model/m32_plan.py`'s rule.

Measured at v0.2.0 (cc176ff): the CPUs make the trees and the witness. M36, merged after these runs, can make both
on the card; 8B's card bytes that way are not measured. (M36's `CARD_TREES=card` makes the Merkle trees on the card
for every model, and `CARD_WITNESS=card` makes GPT-2 124M's witness there: Llama 3.1 8B's witness is made by the
CPUs either way.)

**The method, on Llama 3.2 1B.** Here, every phase is the census of M32 to the byte; its peak, 81,150,804,256 bytes
at the lookup arguments, is what the H200's pool held in M32's run, 81,151 MB (measured). `nvidia-smi`'s highest
reading during that request, 88,274 MB, was 8.8 % above it: the card's context and what the libraries keep outside
the pool (measured; derived). The census misses the pool by nothing and `nvidia-smi`'s reading by 8.8 %, less than
10 %; the 8.8 % is carried to Llama 3.1 8B as the top of its range. On this
machine the census of that request took 136,145 MB resident (measured), where M32's whole proof of it on the H200's
host took 135,539 MB.

**Llama 3.1 8B at 512 + 512 tokens, phase by phase.** Held from the commitment to the end: 200,272 MB, the request's
2,440 columns of 2^24 rows, 168,108 MB (2,375 of them of 4-byte words), `R`'s cells, 32,128 MB, the counts, 36 MB, and
the cells' tables of places, 1 MB (derived from the census's line). Each phase holds that and its own buffers:

| Phase | Its own buffers, beside what is held to the end | On the card (the census) | With what the pool does not hold | Times 141 GB | Grade |
|---|---|---|---|---|---|
| The witness | the cells, 164,765 MB, as they are made, with the counts, `R`'s cells and the inputs of the domains | 203,912 MB | 221,811 MB | 1.45 to 1.57 | measured; the rest derived |
| The commitment | the cells going as the columns come | 203,561 MB | 221,430 MB | 1.44 to 1.57 | the same |
| The lookup arguments | a tree of 2^28 leaves and its inputs: 17,180 MB | 217,452 MB | 236,541 MB | 1.54 to 1.68 | the same |
| The zero-checks | the largest domain's inputs and table, the logits': 8,592 MB | 208,864 MB | 227,199 MB | 1.48 to 1.61 | the same |
| The boxes' values | the largest box's table: 268 MB | 200,541 MB | 218,145 MB | 1.42 to 1.55 | the same |
| The request's opening | its batching and opening at 2^24 rows: 3,221 MB | 203,494 MB | 221,357 MB | 1.44 to 1.57 | the same |
| `R`'s opening, **the peak** | `R`'s 479 columns made from the weights file, 32,145 MB, and its batching and opening, 3,221 MB | **235,639 MB** | **256,324 MB** | **1.67 to 1.82** | the same |

Against 150,121 MB, what the program's prover saw of M27's H200, the peak is 1.57 to 1.71 times (derived). The census
made again with the witness in mapped files gave the same bytes in every phase (measured).

**The trend**, at a piece of 2^28 (measured):

| Tokens | The request's cells | The card's peak, at `R`'s opening | The lookup arguments' phase |
|---|---|---|---|
| 16 + 16 | 933,794,659 | 73,370 MB | 55,183 MB |
| 128 + 128 | 8,092,656,915 | 104,240 MB | 86,053 MB |
| 512 + 512 | 40,926,320,787 | 235,639 MB | 217,452 MB |

The request of 16 + 16 tokens at a piece of 2^22 peaks at the same 73,370 MB: at that length `R` alone is most of it.

**The host.** `model/m32_plan.py`'s rule: 8 bytes a cell and an output, 327.8 GiB; `R` laid out, nothing, its values
being read from the weights file; the weights file, 7.5 GiB; the saved `R`, 1.0 GiB; and the rest of GPT-2 124M's
peak on an H200 in M27, 6.6 GiB as it is or 76.8 GiB grown with the cells: **342.8 to 413.0 GiB**, 1.90 to 2.29 times
180 GiB (derived). This machine had room for all of it, and the census's own peak was 348.9 GiB resident with the
witness in mapped files, of which 335.2 GiB were the files' pages and 13.3 GiB its own, and 359.7 GiB with the
witness in memory, of which 348.1 GiB its own (measured). No proof was made of that request, so the prover's own
buffers on the host, beyond the census's, are not in these readings.

**The disk.** The witness's files, mapped at once and removed from the folder as soon as they are mapped: 64.5 GiB at
128 + 128 tokens and 327.8 GiB at 512 + 512, 8 bytes a cell and an output of the request each time; the disk's use
grew by as much (measured). With the weights file and the saved `R`, **336.2 GiB**, 67 % of 500 GiB (derived).

**What one block holds, and what does not shrink with the blocks** (described, not designed). Laid out with 1, 2 and 32
blocks (copies of the description that differ only in the number of blocks), the model's layout is one block's and 31
more, exactly, at every length (checked by `model/m31_llama3_8b.py`). At 512 + 512 tokens one block holds 1,255,797,744
of the request's 40,926,320,787 cells, 3.07 %, and what is outside the blocks 740,792,979, 1.81 %; of `R`'s
8,032,092,115 elements, one block holds 218,155,118, 2.72 %, and what is outside the blocks 1,051,128,339, 13.09 %,
nearly all of it the embedding and the head, which Llama 3.1 8B does not tie, 525,336,576 each (derived). If the
request's columns follow the cells, one block's are 5,158 MB of the 168,108 MB and what is outside the blocks 3,043 MB
(derived; assumed: the columns' bytes follow the cells'). Held whatever number of blocks a phase holds at once, with the
commitment as it is: `R`'s cells, 32,128 MB, from the commitment to the end, `R` being the commitment of every weight;
at `R`'s opening its columns and its batching, 35,366 MB more, 67,531 MB in all with the counts and the tables; and in
the lookup arguments' phase a tree and its inputs at the piece of 2^28, 17,180 MB, which follow the piece and not the
blocks.

## What was not measured, and what is left open

- **The full request was not proved**, on the CPUs or on a card: its memory is the census's count and this machine's
  readings of the census. Nothing here says how long it would take, and no figure of it is a proving time.
- **The host of 200 GiB**: the census's readings are of a machine that had room; whether a host of the benchmark's
  size could run it with the kernel giving back the mapped files' pages, and at what cost in time, was not measured.
- **One run of each**, on one machine; the census is deterministic, and its bytes were the same in memory and in
  files.
- **The tamper cases' time on the rented machine**: stopped there; the 23.5 hours are projected from Llama 3.2 1B's
  ratio on the laptop (M33), not measured. Their time on the laptop is of another machine and predicts nothing of the
  rented one.
- **No SP1 proof, and nothing on a card.** The guest ran in SP1's executor with gas estimation on.
- **The memory design** that the census's split feeds is the next step and is not here: this record describes what
  each phase holds and designs nothing.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository on the rented
  machine, or for the stage `tamper` on the laptop. What follows is their output; the script prints no path of either
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m31_llama3_8b.py` reads them. A line `RESULT m31_step stage=… step=…` says which stage and
  step the lines after it belong to; `RESULT linux_memory` is `scripts/m31-measure.py`'s reading of one command (its
  peak resident memory, its own and the mapped files' pages, swap, and for a census with a folder STORE the most of
  the folder's files mapped at once); `RESULT disk` and `RESULT free` the disk and the memory before and after. In
  the stage `tamper`, on macOS, `/usr/bin/time -l` gives the command's real time, its maximum resident set size and
  its peak memory footprint, and `RESULT swapouts` the system's count of pages swapped out before and after
  (`vm_stat`, pages of 16,384 bytes).
  `tests/stage4/test_m31_llama3_8b.py` holds the script to this record, and refuses changed copies of it.
- **The stages' logs** follow in the order of the run, each with its own "Machine" section: `census1b`, `convert`,
  `fidelity`, `census`, `disk`, `agree`, `prove` and `tamper`, the last the laptop's. The stage `fidelity` and the stage
  `census` ran at the same time from the moment the float reference was written, and `disk` beside the end of
  `fidelity`: the times of the census and of the integer model's pass are of a machine doing two things, on 184 CPUs
  (the container's quota).
- **The stage `agree`'s reading** is summed over its 20 processes, each of which counts the pages of the weights file
  it has read: its peak resident memory, about 151 GB, is twenty readings of one file of 8 GB held once by the
  kernel, and says nothing of what a request needs.
- **The swap.** The container had no swap (`memory.swap.max` 0): every reading of swap is 0, and no page was swapped
  out during any command (`pswpout_pages`). The laptop has swap, and the stage `tamper` reads it.

## How it was run

On one rented machine: an AMD EPYC 9684X with 96 cores and 192 threads in one socket, AVX-512, 1.1 GiB of L3 cache
in 12 parts, one NUMA node, a container quota of 184.32 CPUs; 755 GiB of memory, of which the container could use
725 GiB, and no swap; 1,500 GiB of local disk; Ubuntu 24.04.5 LTS, Linux 6.8.0. Its three cards were not used
(measured: the transcript's "Machine" sections and the container's limits).

Set up from a clone of commit `cc176ff` with the branch's new files: Rust 1.100.0
(rustup-init 1.29.0, checked by its SHA-256), SP1's toolchain v6.10.0 (`sp1up`; `cargo-prove sp1 (d83ed91)`), protoc
29.4 (`scripts/install-protoc.sh`), uv 0.12.23 and the environment of `convert/uv.lock` with the float extra (CPython
3.14.8, NumPy 2.5.5, torch 2.15.0, transformers 5.24.0), `tensor` built with `--locked`; GPT-2 124M from
`scripts/m1-setup.sh`. Llama 3.2 1B's integer weights file was copied from the laptop and held to its SHA-256
(`f028c253…0906`, M30's), and Llama 3.1 8B's nine files were copied and each held to the laptop's SHA-256 and to
what Hugging Face publishes (section 1).

**The guest's file.** `cargo build --release --locked` of `crates/tensor-host` built the whole request's guest as
1,609,120 bytes, SHA-256 `881a963915ce50405e24b717d4e39feb52a0ad5dd4799477cffc572dc0121ef5`, another key
(`0x00e66d4b…aa07`), where `programs/tensor-model-guest` is 1,609,104 bytes, `cfcd7e44…6052`; the slice's and the
block's guests were 248,368 bytes (`db7523ab…`) and 660,064 bytes (`4b2437ea…`), not the laptop's builds either. The
tracked file was copied to `crates/tensor-model-guest/target/elf-compilation/riscv64im-succinct-zkvm-elf/release/`,
and `tensor` built again with `SP1_SKIP_PROGRAM_BUILD=true` and `RUSTFLAGS="-C target-cpu=native"`; `tensor
model-program` then printed the recorded program (bytes, SHA-256 and key), which the stage `prove` checks again
before it proves anything.

**The stage `tamper`, on the laptop**: an Apple M4 Pro with 14 cores and 24 GiB of memory, macOS 15.6.1, on power and
kept awake (`caffeinate -ims`), at the same commit with the branch's files; the script was the machine's with the
stage added, and macOS's readings for it (its SHA-256 in the log). Its `tensor`, built on the laptop, printed the
recorded program before the cases. So that the cases are of the same file and the same `R` as the machine's proof,
Llama 3.1 8B's integer weights file and the `R` saved on the machine were copied to the laptop over SSH before the
machine was deleted, and each held to the machine's SHA-256 (`b46e9d13…5358` and `22328c21…d483`); the stage printed
the weights file's SHA-256 and the sizes of both again before the cases (measured).

The stages ran in this order (UTC), all but the last on the machine, each needing nothing of the laptop:

```sh
scripts/m31-llama3-8b.sh census1b    # 16 Dec 22:33 to 22:43, as soon as Llama 3.2 1B's file was there
scripts/m31-llama3-8b.sh convert     # 22:54 to 23:00, once Llama 3.1 8B's files were there
scripts/m31-llama3-8b.sh fidelity    # 23:00 to 17 Dec 00:09
scripts/m31-llama3-8b.sh census      # 16 Dec 23:06 to 23:41, from when the float reference was written
scripts/m31-llama3-8b.sh disk        # 23:43 to 00:10
scripts/m31-llama3-8b.sh agree       # 00:29 to 00:30, added to the script after the stages above had run
scripts/m31-llama3-8b.sh prove       # 17 Dec 05:54 to 10:22, after the maintainer's go on the fidelity's figure,
                                     # for which the machine waited from 00:30; its last step stopped (SIGTERM)
scripts/m31-llama3-8b.sh tamper      # on the laptop, 17 Dec 10:44 to 17:17, added to the script for it
python3 -I model/m31_llama3_8b.py out/m31/{census1b,convert,fidelity,census,disk,agree,prove,tamper}.log
```

## Transcript

The logs of `scripts/m31-llama3-8b.sh`, one a stage, in the order of the run (`out/m31/census1b.log`,
`out/m31/convert.log`, `out/m31/fidelity.log`, `out/m31/census.log`, `out/m31/disk.log`, `out/m31/agree.log`,
`out/m31/prove.log`, `out/m31/tamper.log`), as they were written: by the rented machine, but the stage `tamper`, by the
laptop. Each ended with `M31 STAGE … DONE` but `prove`, whose last step, the tamper cases, was stopped on the machine
and run again by the stage `tamper` ("How it was run").

```

## Machine
$ uname -srm
Linux 6.8.0-138-generic x86_64
$ sh -c . /etc/os-release && echo "$PRETTY_NAME"
Ubuntu 24.04.5 LTS
$ nproc
192
$ sh -c lscpu | grep -E '^(Model name|Socket\(s\)|Core\(s\) per socket|Thread\(s\) per core|CPU\(s\)|NUMA node\(s\)|L3 cache):'
CPU(s):                                  192
Model name:                              AMD EPYC 9684X 96-Core Processor
Thread(s) per core:                      2
Core(s) per socket:                      96
Socket(s):                               1
L3 cache:                                1.1 GiB (12 instances)
NUMA node(s):                            1
$ sh -c grep -o -w 'avx512[a-z0-9_]*' /proc/cpuinfo | sort -u | tr '\n' ' '; echo
avx512_bf16 avx512_bitalg avx512_vbmi2 avx512_vnni avx512_vpopcntdq avx512bw avx512cd avx512dq avx512f avx512ifma avx512vbmi avx512vl 
$ sh -c grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo
MemTotal:       791853644 kB
MemAvailable:   768848156 kB
SwapTotal:      268435452 kB
SwapFree:       268356348 kB
$ sh -c for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.swap.max; do [ -r "$f" ] && echo "$f $(cat "$f")"; done; true
/sys/fs/cgroup/cpu.max 18432000 100000
/sys/fs/cgroup/memory.max 778422976512
/sys/fs/cgroup/memory.swap.max 0
$ sh -c df -B1 --output=fstype,size,used,avail . | tail -1
overlay 1610612736000 26815512576 1583797223424
$ git rev-parse --short HEAD
cc176ff
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 descriptions model/m31_llama3_8b.py scripts/m31-llama3-8b.sh scripts/m31-measure.py convert/intgpt2
?? scripts/m31-llama3-8b.sh
?? scripts/m31-measure.py
(these files differ from the commit; their SHA-256 below)
70ab1399a1d3d6daabfd872208a375788d8955c170b365d62aa1c3ed016ad041  scripts/m31-llama3-8b.sh
21ca5662a3aacf7a07c209c654b95b106f6b22c159284db39fb11492f220480b  scripts/m31-measure.py

## 6c. Llama 3.2 1B's census at 512 + 512 tokens at 2^28, its witness in mapped files, as research/runs/M32-h200.md made it before its run on an H200
$ sha out/llama3-1b-int.bin tests/requests/llama3-1b-512x512.txt descriptions/llama-3.2-1b.txt
f028c2530e9bf87070bbf712f735f8e43b95c08b9f74c86e6d544aca18ce0906  out/llama3-1b-int.bin
d4c06f74c048e10703666cde333255ae353f4d22cfc6268c39df894dfd25c0b9  tests/requests/llama3-1b-512x512.txt
4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866  descriptions/llama-3.2-1b.txt
RESULT m31_step stage=census1b step=census-1b-1024-28
RESULT free run=census-1b-1024-28 MemTotal_kB=791853644 MemAvailable_kB=768927564 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=census-1b-1024-28 when=before used_bytes=26815512576 avail_bytes=1583797223424
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-memory out/llama3-1b-int.bin tests/requests/llama3-1b-512x512.txt 28 out/m31/store-1b-1024
RESULT memory_phase T=1024 piece=28 phase=witness bytes=69051301296 MB=69051 pool_bytes=69051301296 pool_MB=69051
RESULT memory_phase T=1024 piece=28 phase=commitment bytes=67259335120 MB=67259 pool_bytes=67259335120 pool_MB=67259
RESULT memory_phase T=1024 piece=28 phase=arguments bytes=81150804256 MB=81151 pool_bytes=81150804256 pool_MB=81151 tree_log=28
RESULT memory_phase T=1024 piece=28 phase=zero_checks bytes=72563020096 MB=72563 pool_bytes=72563020096 pool_MB=72563 domain="logits"
RESULT memory_phase T=1024 piece=28 phase=box_values bytes=64239370560 MB=64239 pool_bytes=64239370560 pool_MB=64239
RESULT memory_phase T=1024 piece=28 phase=request_opening bytes=67192160576 MB=67192 pool_bytes=67192160576 pool_MB=67192
RESULT memory_phase T=1024 piece=28 phase=R_opening bytes=72158216512 MB=72158 pool_bytes=72158216512 pool_MB=72158
RESULT memory_census T=1024 piece=28 witness_s=510.932 census_s=26.382 store=mapped cells_elements=14206556563 outputs_elements=1137704960 cells_segments=8210 cells_segments_narrow=7152 cells_bytes=57087585392 request_log_n=34 request_h=24 request_columns=847 request_columns_narrow=815 request_columns_bytes=58988691456 r_segments=461 r_segments_narrow=461 r_cells_bytes=4946298200 r_log_n=31 r_h=24 r_columns=74 r_columns_narrow=74 r_columns_bytes=4966055936 counts_bytes=35667976 arguments=84 R_values=file file_bytes=1239057356 peak_rss_MB=136145.3
RESULT memory_peak T=1024 piece=28 bytes=81150804256 MB=81151 phase=arguments pool_bytes=81150804256 pool_MB=81151 pool_phase=arguments
RESULT linux_memory run=census-1b-1024-28 exit=0 wall_s=555.151 maxrss_MB=136145.3 peak_rss_MB=135770.7 peak_anon_MB=11772.4 peak_file_MB=124000.0 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=1080 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=census-1b-1024-28 when=after used_bytes=36573663232 avail_bytes=1574039072768
RESULT store run=census-1b-1024-28 bytes=0 files=0

wall time of this stage: 557 s
M31 STAGE census1b DONE


## Machine
$ uname -srm
Linux 6.8.0-138-generic x86_64
$ sh -c . /etc/os-release && echo "$PRETTY_NAME"
Ubuntu 24.04.5 LTS
$ nproc
192
$ sh -c lscpu | grep -E '^(Model name|Socket\(s\)|Core\(s\) per socket|Thread\(s\) per core|CPU\(s\)|NUMA node\(s\)|L3 cache):'
CPU(s):                                  192
Model name:                              AMD EPYC 9684X 96-Core Processor
Thread(s) per core:                      2
Core(s) per socket:                      96
Socket(s):                               1
L3 cache:                                1.1 GiB (12 instances)
NUMA node(s):                            1
$ sh -c grep -o -w 'avx512[a-z0-9_]*' /proc/cpuinfo | sort -u | tr '\n' ' '; echo
avx512_bf16 avx512_bitalg avx512_vbmi2 avx512_vnni avx512_vpopcntdq avx512bw avx512cd avx512dq avx512f avx512ifma avx512vbmi avx512vl 
$ sh -c grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo
MemTotal:       791853644 kB
MemAvailable:   770683288 kB
SwapTotal:      268435452 kB
SwapFree:       268356348 kB
$ sh -c for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.swap.max; do [ -r "$f" ] && echo "$f $(cat "$f")"; done; true
/sys/fs/cgroup/cpu.max 18432000 100000
/sys/fs/cgroup/memory.max 778422976512
/sys/fs/cgroup/memory.swap.max 0
$ sh -c df -B1 --output=fstype,size,used,avail . | tail -1
overlay 1610612736000 38581391360 1572031344640
$ git rev-parse --short HEAD
cc176ff
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 descriptions model/m31_llama3_8b.py scripts/m31-llama3-8b.sh scripts/m31-measure.py convert/intgpt2
?? scripts/m31-llama3-8b.sh
?? scripts/m31-measure.py
(these files differ from the commit; their SHA-256 below)
70ab1399a1d3d6daabfd872208a375788d8955c170b365d62aa1c3ed016ad041  scripts/m31-llama3-8b.sh
45544e7a57369d5345d19a2a492baa55f59f60e420ec77a7f162a7e62f26b126  scripts/m31-measure.py

## 1. Llama 3.1 8B's files held to what Hugging Face publishes for the pinned revision, the token ids, the conversion (scripts/m30-setup.sh 8b)
RESULT m31_step stage=convert step=convert
RESULT free run=convert MemTotal_kB=791853644 MemAvailable_kB=770681072 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=convert when=before used_bytes=38581391360 avail_bytes=1572031344640
$ scripts/m30-setup.sh 8b

=== 1/4 meta-llama/Llama-3.1-8B at revision d04e592bb4f6aa9cfee91e2e20afa771667e1d4b, into attachments/raw/llama3-8b
LICENSE                                  7627 bytes  blob a7c3ca16cee30425ed6ad841a809590f2bcbf290  (already there)
USE_POLICY.md                            4691 bytes  blob 81ebb55902285e8dd5804ccf423d17ffb2a622ee  (already there)
config.json                               826 bytes  blob cccf055d6f8f210387a248c91dc40e0c7a4bafab  (already there)
tokenizer.json                        9085658 bytes  blob f916e71031fa08f3c6ef1680a590c15b52d3cdd9  (already there)
model.safetensors.index.json            23950 bytes  blob 0fd8120f1c6acddc268ebc2583058efaf699a771  (already there)
model-00001-of-00004.safetensors   4976698672 bytes  sha256 f8b9704ab09cdeb097aa4a0a24bca96f906eec36bad63ab495bc21475058601b  (already there)
model-00002-of-00004.safetensors   4999802720 bytes  sha256 c28b25e7541751056ee126627e007f8d4288319733285e9f7b17b9ff6eb313f0  (already there)
model-00003-of-00004.safetensors   4915916176 bytes  sha256 d8e9504dd4e4a146d484c52a97584ec14dac92237c46b064934af67a85e7d383  (already there)
model-00004-of-00004.safetensors   1168138808 bytes  sha256 e4486f35c040f683f7d790354f66c169c109eb9fa0954a4a35d7c458a108405d  (already there)

=== 2/4 what Hugging Face publishes for meta-llama/Llama-3.1-8B at revision d04e592bb4f6aa9cfee91e2e20afa771667e1d4b
LICENSE: published git blob id a7c3ca16cee30425ed6ad841a809590f2bcbf290; pinned here: the same
USE_POLICY.md: published git blob id 81ebb55902285e8dd5804ccf423d17ffb2a622ee; pinned here: the same
config.json: published git blob id cccf055d6f8f210387a248c91dc40e0c7a4bafab; pinned here: the same
tokenizer.json: published git blob id f916e71031fa08f3c6ef1680a590c15b52d3cdd9; pinned here: the same
model.safetensors.index.json: published git blob id 0fd8120f1c6acddc268ebc2583058efaf699a771; pinned here: the same
model-00001-of-00004.safetensors: published sha256 f8b9704ab09cdeb097aa4a0a24bca96f906eec36bad63ab495bc21475058601b; pinned here: the same
model-00002-of-00004.safetensors: published sha256 c28b25e7541751056ee126627e007f8d4288319733285e9f7b17b9ff6eb313f0; pinned here: the same
model-00003-of-00004.safetensors: published sha256 d8e9504dd4e4a146d484c52a97584ec14dac92237c46b064934af67a85e7d383; pinned here: the same
model-00004-of-00004.safetensors: published sha256 e4486f35c040f683f7d790354f66c169c109eb9fa0954a4a35d7c458a108405d; pinned here: the same

=== 3/4 token ids of the tracked texts, with the model's tokenizer.json
ok: tests/prompts/llama3.prompts.tokens.txt holds the ids of the 20 texts of tests/prompts/prompts.json
ok: convert/calibration/llama3.calibration.tokens.txt holds the ids of the 12 texts of convert/calibration/calibration.json
ok: tests/prompts/llama3.long.tokens.txt is the first 1024 tokens of the texts of tests/prompts/llama3.prompts.tokens.txt

=== 4/4 conversion to out/llama3-8b-int.bin (SPEC-0005)
wrote out/llama3-8b-int.bin: 8038383436 bytes, semantics intllama3-v1
model commitment (SHA-256 of the file): b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358
calibration: 12 texts, 739 tokens
report: out/llama3-8b-int.report.json
done: out/llama3-8b-int.bin
RESULT linux_memory run=convert exit=0 wall_s=337.513 maxrss_MB=20849.1 peak_rss_MB=20436.2 peak_anon_MB=4348.1 peak_file_MB=16088.1 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=671 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=convert when=after used_bytes=46620024832 avail_bytes=1563992711168
$ sha out/llama3-8b-int.bin
b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358  out/llama3-8b-int.bin
RESULT weights_file bytes=8038383436 derived_bytes=8038383436 sha256=b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358

wall time of this stage: 348 s
M31 STAGE convert DONE


## Machine
$ uname -srm
Linux 6.8.0-138-generic x86_64
$ sh -c . /etc/os-release && echo "$PRETTY_NAME"
Ubuntu 24.04.5 LTS
$ nproc
192
$ sh -c lscpu | grep -E '^(Model name|Socket\(s\)|Core\(s\) per socket|Thread\(s\) per core|CPU\(s\)|NUMA node\(s\)|L3 cache):'
CPU(s):                                  192
Model name:                              AMD EPYC 9684X 96-Core Processor
Thread(s) per core:                      2
Core(s) per socket:                      96
Socket(s):                               1
L3 cache:                                1.1 GiB (12 instances)
NUMA node(s):                            1
$ sh -c grep -o -w 'avx512[a-z0-9_]*' /proc/cpuinfo | sort -u | tr '\n' ' '; echo
avx512_bf16 avx512_bitalg avx512_vbmi2 avx512_vnni avx512_vpopcntdq avx512bw avx512cd avx512dq avx512f avx512ifma avx512vbmi avx512vl 
$ sh -c grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo
MemTotal:       791853644 kB
MemAvailable:   769807636 kB
SwapTotal:      268435452 kB
SwapFree:       268356348 kB
$ sh -c for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.swap.max; do [ -r "$f" ] && echo "$f $(cat "$f")"; done; true
/sys/fs/cgroup/cpu.max 18432000 100000
/sys/fs/cgroup/memory.max 778422976512
/sys/fs/cgroup/memory.swap.max 0
$ sh -c df -B1 --output=fstype,size,used,avail . | tail -1
overlay 1610612736000 46620033024 1563992702976
$ git rev-parse --short HEAD
cc176ff
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 descriptions model/m31_llama3_8b.py scripts/m31-llama3-8b.sh scripts/m31-measure.py convert/intgpt2
?? scripts/m31-llama3-8b.sh
?? scripts/m31-measure.py
(these files differ from the commit; their SHA-256 below)
70ab1399a1d3d6daabfd872208a375788d8955c170b365d62aa1c3ed016ad041  scripts/m31-llama3-8b.sh
45544e7a57369d5345d19a2a492baa55f59f60e420ec77a7f162a7e62f26b126  scripts/m31-measure.py

## 2. The float reference: the published Llama 3.1 8B in PyTorch, its bfloat16 weights widened to float32
RESULT m31_step stage=fidelity step=floatref
RESULT free run=floatref MemTotal_kB=791853644 MemAvailable_kB=769804080 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=floatref when=before used_bytes=46620033024 avail_bytes=1563992702976
$ convert/.venv/bin/python -I -m intgpt2.llama3.floatref --model-dir attachments/raw/llama3-8b --prompts tests/prompts/llama3.prompts.tokens.txt --reply-tokens 16 --out out/m31/float-ref-8b.json
wrote out/m31/float-ref-8b.json: 20 prompts, 1058 positions, 16 greedy tokens each (torch 2.15.0+cu132, transformers 5.24.0)
RESULT linux_memory run=floatref exit=0 wall_s=354.194 maxrss_MB=48699.1 peak_rss_MB=39763.2 peak_anon_MB=34142.8 peak_file_MB=13306.3 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=701 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=floatref when=after used_bytes=46658703360 avail_bytes=1563954032640

## 3. The integer model's fidelity (SPEC-0005, section 10)
RESULT m31_step stage=fidelity step=fidelity
RESULT free run=fidelity MemTotal_kB=791853644 MemAvailable_kB=770837680 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=fidelity when=before used_bytes=46658703360 avail_bytes=1563954032640
$ convert/.venv/bin/python -I -m intgpt2.fidelity --weights out/llama3-8b-int.bin --prompts tests/prompts/llama3.prompts.tokens.txt --float out/m31/float-ref-8b.json --json out/m31/fidelity-8b.json
model commitment: b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358
float reference:  published Llama 3 (llama3-8b), bfloat16 weights widened to float32, PyTorch on CPU (torch 2.15.0+cu132, transformers 5.24.0)

prompt  positions  agree  share      reply: same tokens  leading  identical
p01            52     51    98.08 %          16 of 16       16  yes
p02            54     53    98.15 %          16 of 16       16  yes
p03            50     50   100.00 %          16 of 16       16  yes
p04            55     54    98.18 %          16 of 16       16  yes
p05            50     47    94.00 %          16 of 16       16  yes
p06            53     52    98.11 %           7 of 16        7  no
p07            54     54   100.00 %          16 of 16       16  yes
p08            48     47    97.92 %          16 of 16       16  yes
p09            51     49    96.08 %          11 of 16       11  no
p10            51     50    98.04 %          16 of 16       16  yes
p11            55     53    96.36 %          16 of 16       16  yes
p12            53     52    98.11 %           5 of 16        5  no
p13            50     50   100.00 %          16 of 16       16  yes
p14            49     47    95.92 %          16 of 16       16  yes
p15            56     56   100.00 %          16 of 16       16  yes
p16            54     53    98.15 %          14 of 16       13  no
p17            57     56    98.25 %          16 of 16       16  yes
p18            57     56    98.25 %          16 of 16       16  yes
p19            54     53    98.15 %          16 of 16       16  yes
p20            55     54    98.18 %          16 of 16       16  yes

FIDELITY top-token agreement, teacher-forced, every position: 1037 of 1058 = 98.02 % (counts measured, percentage derived)
FIDELITY lowest prompt: p05, 47 of 50 = 94.00 %
FIDELITY first position of a prompt (one token of context): 20 of 20 agree
SECONDARY greedy replies of 16 tokens: 16 of 20 prompts identical = 80.00 %
SECONDARY greedy replies: 293 of 320 reply positions hold the same token = 91.56 %
SECONDARY greedy replies: 292 of 320 matched leading tokens = 91.25 %
DIAGNOSTIC values changed by a clamp, over all teacher-forced passes and greedy replies: residual 3, query_in 0, key_in 0, query 0, key 0, value 0, silu_in 0, up 0, activation 84, logit 0
RESULT linux_memory run=fidelity exit=0 wall_s=3763.705 maxrss_MB=37827.4 peak_rss_MB=37803.1 peak_anon_MB=30247.9 peak_file_MB=7566.5 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=7483 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=fidelity when=after used_bytes=398581051392 avail_bytes=1212031684608

wall time of this stage: 4118 s
M31 STAGE fidelity DONE


## Machine
$ uname -srm
Linux 6.8.0-138-generic x86_64
$ sh -c . /etc/os-release && echo "$PRETTY_NAME"
Ubuntu 24.04.5 LTS
$ nproc
192
$ sh -c lscpu | grep -E '^(Model name|Socket\(s\)|Core\(s\) per socket|Thread\(s\) per core|CPU\(s\)|NUMA node\(s\)|L3 cache):'
CPU(s):                                  192
Model name:                              AMD EPYC 9684X 96-Core Processor
Thread(s) per core:                      2
Core(s) per socket:                      96
Socket(s):                               1
L3 cache:                                1.1 GiB (12 instances)
NUMA node(s):                            1
$ sh -c grep -o -w 'avx512[a-z0-9_]*' /proc/cpuinfo | sort -u | tr '\n' ' '; echo
avx512_bf16 avx512_bitalg avx512_vbmi2 avx512_vnni avx512_vpopcntdq avx512bw avx512cd avx512dq avx512f avx512ifma avx512vbmi avx512vl 
$ sh -c grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo
MemTotal:       791853644 kB
MemAvailable:   768418948 kB
SwapTotal:      268435452 kB
SwapFree:       268356348 kB
$ sh -c for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.swap.max; do [ -r "$f" ] && echo "$f $(cat "$f")"; done; true
/sys/fs/cgroup/cpu.max 18432000 100000
/sys/fs/cgroup/memory.max 778422976512
/sys/fs/cgroup/memory.swap.max 0
$ sh -c df -B1 --output=fstype,size,used,avail . | tail -1
overlay 1610612736000 46658744320 1563953991680
$ git rev-parse --short HEAD
cc176ff
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 descriptions model/m31_llama3_8b.py scripts/m31-llama3-8b.sh scripts/m31-measure.py convert/intgpt2
?? scripts/m31-llama3-8b.sh
?? scripts/m31-measure.py
(these files differ from the commit; their SHA-256 below)
70ab1399a1d3d6daabfd872208a375788d8955c170b365d62aa1c3ed016ad041  scripts/m31-llama3-8b.sh
45544e7a57369d5345d19a2a492baa55f59f60e420ec77a7f162a7e62f26b126  scripts/m31-measure.py

## 4. Llama 3.1 8B laid out at each number of positions; then with 1 and 2 blocks (copies of its description in out/m31, not tracked), for what one block holds
RESULT m31_step stage=census step=sizes
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-sizes
RESULT model_layout T=2 domains=646 products=357 leaves=60798247 largest_domain_leaves=1310720 arguments_24=4 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=57932768 request_log_n=26 request_columns=4 r_used=8032092115 r_log_n=33 r_columns=479
RESULT model_layout T=4 domains=646 products=357 leaves=121708873 largest_domain_leaves=2621440 arguments_24=8 arguments_26=2 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=115706157 request_log_n=27 request_columns=7 r_used=8032092115 r_log_n=33 r_columns=479
RESULT model_layout T=8 domains=646 products=357 leaves=243874189 largest_domain_leaves=5242880 arguments_24=17 arguments_26=4 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=231531463 request_log_n=28 request_columns=14 r_used=8032092115 r_log_n=33 r_columns=479
RESULT model_layout T=16 domains=646 products=357 leaves=489581077 largest_domain_leaves=10485760 arguments_24=33 arguments_26=8 arguments_28=2 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=464226555 request_log_n=29 request_columns=28 r_used=8032092115 r_log_n=33 r_columns=479
RESULT model_layout T=32 domains=646 products=357 leaves=986499877 largest_domain_leaves=20971520 arguments_24=67 arguments_26=17 arguments_28=4 cut_sumchecks_24=33 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=933794659 request_log_n=30 request_columns=56 r_used=8032092115 r_log_n=33 r_columns=479
RESULT model_layout T=64 domains=646 products=357 leaves=2002357573 largest_domain_leaves=41943040 arguments_24=132 arguments_26=33 arguments_28=8 cut_sumchecks_24=66 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=1889642547 request_log_n=31 request_columns=113 r_used=8032092115 r_log_n=33 r_columns=479
RESULT model_layout T=128 domains=646 products=357 leaves=4122153349 largest_domain_leaves=83886080 arguments_24=294 arguments_26=67 arguments_28=17 cut_sumchecks_24=132 cut_sumchecks_26=33 cut_sumchecks_28=0 request_used=3868185043 request_log_n=32 request_columns=231 r_used=8032092115 r_log_n=33 r_columns=479
RESULT model_layout T=256 domains=646 products=357 leaves=8714066437 largest_domain_leaves=167772160 arguments_24=621 arguments_26=164 arguments_28=33 cut_sumchecks_24=361 cut_sumchecks_26=66 cut_sumchecks_28=0 request_used=8092656915 request_log_n=33 request_columns=483 r_used=8032092115 r_log_n=33 r_columns=479
RESULT model_layout T=512 domains=646 products=357 leaves=19307178757 largest_domain_leaves=335544320 arguments_24=none arguments_26=358 arguments_28=99 cut_sumchecks_24=none cut_sumchecks_26=164 cut_sumchecks_28=33 request_used=17611148179 request_log_n=35 request_columns=1050 r_used=8032092115 r_log_n=33 r_columns=479
RESULT model_layout T=1024 domains=646 products=357 leaves=46130547973 largest_domain_leaves=671088640 arguments_24=none arguments_26=781 arguments_28=196 cut_sumchecks_24=none cut_sumchecks_26=521 cut_sumchecks_28=98 request_used=40926320787 request_log_n=36 request_columns=2440 r_used=8032092115 r_log_n=33 r_columns=479
$ DESCRIPTION=out/m31/llama-3.1-8b-1-blocks.txt crates/tensor-host/target/release/tensor model-sizes
RESULT model_layout T=2 domains=26 products=16 leaves=3320527 largest_domain_leaves=1310720 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=3402280 request_log_n=22 request_columns=1 r_used=1269283457 r_log_n=31 r_columns=76
RESULT model_layout T=4 domains=26 products=16 leaves=6644561 largest_domain_leaves=2621440 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=6608973 request_log_n=23 request_columns=1 r_used=1269283457 r_log_n=31 r_columns=76
RESULT model_layout T=8 domains=26 products=16 leaves=13303381 largest_domain_leaves=5242880 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=13031063 request_log_n=24 request_columns=1 r_used=1269283457 r_log_n=31 r_columns=76
RESULT model_layout T=16 domains=26 products=16 leaves=26664029 largest_domain_leaves=10485760 arguments_24=2 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=25907883 request_log_n=25 request_columns=2 r_used=1269283457 r_log_n=31 r_columns=76
RESULT model_layout T=32 domains=26 products=16 leaves=53557357 largest_domain_leaves=20971520 arguments_24=5 arguments_26=1 arguments_28=1 cut_sumchecks_24=2 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=51792083 request_log_n=26 request_columns=4 r_used=1269283457 r_log_n=31 r_columns=76
RESULT model_layout T=64 domains=26 products=16 leaves=108032141 largest_domain_leaves=41943040 arguments_24=8 arguments_26=2 arguments_28=1 cut_sumchecks_24=4 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=104082723 request_log_n=27 request_columns=7 r_used=1269283457 r_log_n=31 r_columns=76
RESULT model_layout T=128 domains=26 products=16 leaves=219734221 largest_domain_leaves=83886080 arguments_24=15 arguments_26=5 arguments_28=1 cut_sumchecks_24=8 cut_sumchecks_26=2 cut_sumchecks_28=0 request_used=210752963 request_log_n=28 request_columns=13 r_used=1269283457 r_log_n=31 r_columns=76
RESULT model_layout T=256 domains=26 products=16 leaves=454148429 largest_domain_leaves=167772160 arguments_24=32 arguments_26=9 arguments_28=2 cut_sumchecks_24=20 cut_sumchecks_26=4 cut_sumchecks_28=0 request_used=432449283 request_log_n=29 request_columns=26 r_used=1269283457 r_log_n=31 r_columns=76
RESULT model_layout T=512 domains=26 products=16 leaves=967017037 largest_domain_leaves=335544320 arguments_24=none arguments_26=17 arguments_28=6 cut_sumchecks_24=none cut_sumchecks_26=9 cut_sumchecks_28=2 request_used=909265283 request_log_n=30 request_columns=55 r_used=1269283457 r_log_n=31 r_columns=76
RESULT model_layout T=1024 domains=26 products=16 leaves=2168915021 largest_domain_leaves=671088640 arguments_24=none arguments_26=37 arguments_28=10 cut_sumchecks_24=none cut_sumchecks_26=25 cut_sumchecks_28=5 request_used=1996590723 request_log_n=31 request_columns=120 r_used=1269283457 r_log_n=31 r_columns=76
$ DESCRIPTION=out/m31/llama-3.1-8b-2-blocks.txt crates/tensor-host/target/release/tensor model-sizes
RESULT model_layout T=2 domains=46 products=27 leaves=5174647 largest_domain_leaves=1310720 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=5161328 request_log_n=23 request_columns=1 r_used=1487438575 r_log_n=31 r_columns=89
RESULT model_layout T=4 domains=46 products=27 leaves=10356313 largest_domain_leaves=2621440 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=10128237 request_log_n=24 request_columns=1 r_used=1487438575 r_log_n=31 r_columns=89
RESULT model_layout T=8 domains=46 products=27 leaves=20741149 largest_domain_leaves=5242880 arguments_24=2 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=20079463 request_log_n=25 request_columns=2 r_used=1487438575 r_log_n=31 r_columns=89
RESULT model_layout T=16 domains=46 products=27 leaves=41596837 largest_domain_leaves=10485760 arguments_24=3 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=40047195 request_log_n=26 request_columns=3 r_used=1487438575 r_log_n=31 r_columns=89
RESULT model_layout T=32 domains=46 products=27 leaves=83652277 largest_domain_leaves=20971520 arguments_24=7 arguments_26=2 arguments_28=1 cut_sumchecks_24=3 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=80243779 request_log_n=27 request_columns=5 r_used=1487438575 r_log_n=31 r_columns=89
RESULT model_layout T=64 domains=46 products=27 leaves=169139413 largest_domain_leaves=41943040 arguments_24=12 arguments_26=3 arguments_28=1 cut_sumchecks_24=6 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=161681427 request_log_n=28 request_columns=10 r_used=1487438575 r_log_n=31 r_columns=89
RESULT model_layout T=128 domains=46 products=27 leaves=345618709 largest_domain_leaves=83886080 arguments_24=24 arguments_26=7 arguments_28=2 cut_sumchecks_24=12 cut_sumchecks_26=3 cut_sumchecks_28=0 request_used=328734643 request_log_n=29 request_columns=20 r_used=1487438575 r_log_n=31 r_columns=89
RESULT model_layout T=256 domains=46 products=27 leaves=720597397 largest_domain_leaves=167772160 arguments_24=51 arguments_26=14 arguments_28=3 cut_sumchecks_24=31 cut_sumchecks_26=6 cut_sumchecks_28=0 request_used=679552755 request_log_n=30 request_columns=41 r_used=1487438575 r_log_n=31 r_columns=89
RESULT model_layout T=512 domains=46 products=27 leaves=1558635157 largest_domain_leaves=335544320 arguments_24=none arguments_26=28 arguments_28=9 cut_sumchecks_24=none cut_sumchecks_26=14 cut_sumchecks_28=3 request_used=1448035699 request_log_n=31 request_columns=87 r_used=1487438575 r_log_n=31 r_columns=89
RESULT model_layout T=1024 domains=46 products=27 leaves=3587032213 largest_domain_leaves=671088640 arguments_24=none arguments_26=61 arguments_28=16 cut_sumchecks_24=none cut_sumchecks_26=41 cut_sumchecks_28=8 request_used=3252388467 request_log_n=32 request_columns=194 r_used=1487438575 r_log_n=31 r_columns=89

## 5. Llama 3.1 8B's request files: 16 + 16 tokens (p01, as Llama 3.2 1B's), 128 + 128 and 512 + 512 (long1024)
RESULT m31_step stage=census step=request-small
$ crates/tensor-host/target/release/tensor model-request out/llama3-8b-int.bin tests/prompts/llama3.prompts.tokens.txt p01 16 16 > out/m31/small.request.txt
RESULT linux_memory run=request-small exit=0 wall_s=21.303 maxrss_MB=8057.2 peak_rss_MB=7554.4 peak_anon_MB=21.4 peak_file_MB=7533.1 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=42 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
WRITTEN tests/requests/llama3-8b-16x16.txt
$ sha tests/requests/llama3-8b-16x16.txt
50450cb1f5618d28365dc98d07666062e8c3e5aca3d5d50cc8861d4fbbfeb227  tests/requests/llama3-8b-16x16.txt
RESULT m31_step stage=census step=request-middle
$ crates/tensor-host/target/release/tensor model-request out/llama3-8b-int.bin tests/prompts/llama3.long.tokens.txt long1024 128 128 > out/m31/middle.request.txt
RESULT linux_memory run=request-middle exit=0 wall_s=138.527 maxrss_MB=8116.2 peak_rss_MB=7711.2 peak_anon_MB=80.8 peak_file_MB=7631.9 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=273 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
WRITTEN tests/requests/llama3-8b-128x128.txt
$ sha tests/requests/llama3-8b-128x128.txt
5529b8554036e482aac6d31257b19fcd09280ba73a7a50027b89b61f7e46bba3  tests/requests/llama3-8b-128x128.txt
RESULT m31_step stage=census step=request-full
$ crates/tensor-host/target/release/tensor model-request out/llama3-8b-int.bin tests/prompts/llama3.long.tokens.txt long1024 512 512 > out/m31/full.request.txt
RESULT linux_memory run=request-full exit=0 wall_s=552.115 maxrss_MB=8092.5 peak_rss_MB=7887.8 peak_anon_MB=283.2 peak_file_MB=7663.1 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=1088 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
WRITTEN tests/requests/llama3-8b-512x512.txt
$ sha tests/requests/llama3-8b-512x512.txt
e49df2bd855442ed4356342cc50d167fc44a4d8874ebbb3db9d5a02f20a7ca4d  tests/requests/llama3-8b-512x512.txt

## 6. The census of the card's memory, phase by phase (tensor model-memory)
RESULT m31_step stage=census step=census-8b-32-22
RESULT free run=census-8b-32-22 MemTotal_kB=791853644 MemAvailable_kB=741216632 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=census-8b-32-22 when=before used_bytes=46658826240 avail_bytes=1563953909760
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-memory out/llama3-8b-int.bin tests/requests/llama3-8b-16x16.txt 22
RESULT memory_phase T=32 piece=22 phase=witness bytes=36153200592 MB=36153 pool_bytes=36153200592 pool_MB=36153
RESULT memory_phase T=32 piece=22 phase=commitment bytes=41291625792 MB=41292 pool_bytes=41291625792 pool_MB=41292
RESULT memory_phase T=32 piece=22 phase=arguments bytes=38271578848 MB=38272 pool_bytes=38271578848 pool_MB=38272 tree_log=22
RESULT memory_phase T=32 piece=22 phase=zero_checks bytes=38273677696 MB=38274 pool_bytes=38273677696 pool_MB=38274 domain="logits"
RESULT memory_phase T=32 piece=22 phase=box_values bytes=38019920640 MB=38020 pool_bytes=38019920640 pool_MB=38020
RESULT memory_phase T=32 piece=22 phase=request_opening bytes=41224368896 MB=41224 pool_bytes=41224368896 pool_MB=41224
RESULT memory_phase T=32 piece=22 phase=R_opening bytes=73369514752 MB=73370 pool_bytes=73369514752 pool_MB=73370
RESULT memory_census T=32 piece=22 witness_s=24.124 census_s=91.682 store=memory cells_elements=933794659 outputs_elements=63242240 cells_segments=18504 cells_segments_narrow=16389 cells_bytes=3768325712 request_log_n=30 request_h=24 request_columns=56 request_columns_narrow=25 request_columns_bytes=5838471168 r_segments=1341 r_segments_narrow=1341 r_cells_bytes=32128369240 r_log_n=33 r_h=24 r_columns=479 r_columns_narrow=479 r_columns_bytes=32145145856 counts_bytes=35667976 arguments=263 R_values=file file_bytes=8038383436 peak_rss_MB=17917.8
RESULT memory_peak T=32 piece=22 bytes=73369514752 MB=73370 phase=R_opening pool_bytes=73369514752 pool_MB=73370 pool_phase=R_opening
RESULT linux_memory run=census-8b-32-22 exit=0 wall_s=121.200 maxrss_MB=17917.8 peak_rss_MB=17960.9 peak_anon_MB=9915.7 peak_file_MB=8045.2 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=236 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=census-8b-32-22 when=after used_bytes=46658826240 avail_bytes=1563953909760
RESULT m31_step stage=census step=census-8b-32-28
RESULT free run=census-8b-32-28 MemTotal_kB=791853644 MemAvailable_kB=741132536 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=census-8b-32-28 when=before used_bytes=46658826240 avail_bytes=1563953909760
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-memory out/llama3-8b-int.bin tests/requests/llama3-8b-16x16.txt 28
RESULT memory_phase T=32 piece=28 phase=witness bytes=36153200592 MB=36153 pool_bytes=36153200592 pool_MB=36153
RESULT memory_phase T=32 piece=28 phase=commitment bytes=41291625792 MB=41292 pool_bytes=41291625792 pool_MB=41292
RESULT memory_phase T=32 piece=28 phase=arguments bytes=55183012576 MB=55183 pool_bytes=55183012576 pool_MB=55183 tree_log=28
RESULT memory_phase T=32 piece=28 phase=zero_checks bytes=38273677696 MB=38274 pool_bytes=38273677696 pool_MB=38274 domain="logits"
RESULT memory_phase T=32 piece=28 phase=box_values bytes=38019920640 MB=38020 pool_bytes=38019920640 pool_MB=38020
RESULT memory_phase T=32 piece=28 phase=request_opening bytes=41224368896 MB=41224 pool_bytes=41224368896 pool_MB=41224
RESULT memory_phase T=32 piece=28 phase=R_opening bytes=73369514752 MB=73370 pool_bytes=73369514752 pool_MB=73370
RESULT memory_census T=32 piece=28 witness_s=24.473 census_s=90.755 store=memory cells_elements=933794659 outputs_elements=63242240 cells_segments=18504 cells_segments_narrow=16389 cells_bytes=3768325712 request_log_n=30 request_h=24 request_columns=56 request_columns_narrow=25 request_columns_bytes=5838471168 r_segments=1341 r_segments_narrow=1341 r_cells_bytes=32128369240 r_log_n=33 r_h=24 r_columns=479 r_columns_narrow=479 r_columns_bytes=32145145856 counts_bytes=35667976 arguments=4 R_values=file file_bytes=8038383436 peak_rss_MB=17898.1
RESULT memory_peak T=32 piece=28 bytes=73369514752 MB=73370 phase=R_opening pool_bytes=73369514752 pool_MB=73370 pool_phase=R_opening
RESULT linux_memory run=census-8b-32-28 exit=0 wall_s=120.719 maxrss_MB=17898.1 peak_rss_MB=17937.1 peak_anon_MB=9892.0 peak_file_MB=8045.3 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=235 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=census-8b-32-28 when=after used_bytes=46658834432 avail_bytes=1563953901568
RESULT m31_step stage=census step=census-8b-256-28
RESULT free run=census-8b-256-28 MemTotal_kB=791853644 MemAvailable_kB=741290300 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=census-8b-256-28 when=before used_bytes=46658834432 avail_bytes=1563953901568
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-memory out/llama3-8b-int.bin tests/requests/llama3-8b-128x128.txt 28 out/m31/store-8b-256
RESULT memory_phase T=256 piece=28 phase=witness bytes=66547176944 MB=66547 pool_bytes=66547176944 pool_MB=66547
RESULT memory_phase T=256 piece=28 phase=commitment bytes=72161703232 MB=72162 pool_bytes=72161703232 pool_MB=72162
RESULT memory_phase T=256 piece=28 phase=arguments bytes=86053090016 MB=86053 pool_bytes=86053090016 pool_MB=86053 tree_log=28
RESULT memory_phase T=256 piece=28 phase=zero_checks bytes=71022814976 MB=71023 pool_bytes=71022814976 pool_MB=71023 domain="logits"
RESULT memory_phase T=256 piece=28 phase=box_values bytes=69007438592 MB=69007 pool_bytes=69007438592 pool_MB=69007
RESULT memory_phase T=256 piece=28 phase=request_opening bytes=72094446336 MB=72094 pool_bytes=72094446336 pool_MB=72094
RESULT memory_phase T=256 piece=28 phase=R_opening bytes=104239592192 MB=104240 pool_bytes=104239592192 pool_MB=104240
RESULT memory_census T=256 piece=28 witness_s=295.860 census_s=134.037 store=mapped cells_elements=8092656915 outputs_elements=564658176 cells_segments=18504 cells_segments_narrow=16377 cells_bytes=32635563760 request_log_n=33 request_h=24 request_columns=483 request_columns_narrow=419 request_columns_bytes=36708548608 r_segments=1341 r_segments_narrow=1341 r_cells_bytes=32128369240 r_log_n=33 r_h=24 r_columns=479 r_columns_narrow=479 r_columns_bytes=32145145856 counts_bytes=35667976 arguments=33 R_values=file file_bytes=8038383436 peak_rss_MB=82172.2
RESULT memory_peak T=256 piece=28 bytes=104239592192 MB=104240 phase=R_opening pool_bytes=104239592192 pool_MB=104240 pool_phase=R_opening
RESULT linux_memory run=census-8b-256-28 exit=0 wall_s=444.190 maxrss_MB=82172.2 peak_rss_MB=81837.3 peak_anon_MB=4535.4 peak_file_MB=77303.7 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=838 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9 peak_store_MB=69258.5 peak_disk_MB=69258.5
RESULT disk run=census-8b-256-28 when=after used_bytes=46658834432 avail_bytes=1563953901568
RESULT store run=census-8b-256-28 bytes=0 files=0
RESULT full_witness where=memory need_bytes=410881889608 mem_available_bytes=759146176512 cells=40926320787
RESULT m31_step stage=census step=census-8b-1024-28
RESULT free run=census-8b-1024-28 MemTotal_kB=791853644 MemAvailable_kB=741362184 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=census-8b-1024-28 when=before used_bytes=46658842624 avail_bytes=1563953893376
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-memory out/llama3-8b-int.bin tests/requests/llama3-8b-512x512.txt 28
RESULT memory_phase T=1024 piece=28 phase=witness bytes=203911603888 MB=203912 pool_bytes=203911603888 pool_MB=203912
RESULT memory_phase T=1024 piece=28 phase=commitment bytes=203560859344 MB=203561 pool_bytes=203560859344 pool_MB=203561
RESULT memory_phase T=1024 piece=28 phase=arguments bytes=217452246048 MB=217452 pool_bytes=217452246048 pool_MB=217452 tree_log=28
RESULT memory_phase T=1024 piece=28 phase=zero_checks bytes=208864461888 MB=208864 pool_bytes=208864461888 pool_MB=208864 domain="logits"
RESULT memory_phase T=1024 piece=28 phase=box_values bytes=200540812352 MB=200541 pool_bytes=200540812352 pool_MB=200541
RESULT memory_phase T=1024 piece=28 phase=request_opening bytes=203493602368 MB=203494 pool_bytes=203493602368 pool_MB=203494
RESULT memory_phase T=1024 piece=28 phase=R_opening bytes=235638748224 MB=235639 pool_bytes=235638748224 pool_MB=235639
RESULT memory_census T=1024 piece=28 witness_s=609.160 census_s=80.549 store=memory cells_elements=40926320787 outputs_elements=3063939072 cells_segments=18514 cells_segments_narrow=16383 cells_bytes=164765459056 request_log_n=36 request_h=24 request_columns=2440 request_columns_narrow=2375 request_columns_bytes=168107704320 r_segments=1341 r_segments_narrow=1341 r_cells_bytes=32128369240 r_log_n=33 r_h=24 r_columns=479 r_columns_narrow=479 r_columns_bytes=32145145856 counts_bytes=35667976 arguments=196 R_values=file file_bytes=8038383436 peak_rss_MB=386263.6
RESULT memory_peak T=1024 piece=28 bytes=235638748224 MB=235639 phase=R_opening pool_bytes=235638748224 pool_MB=235639 pool_phase=R_opening
RESULT linux_memory run=census-8b-1024-28 exit=0 wall_s=720.827 maxrss_MB=386263.6 peak_rss_MB=381844.5 peak_anon_MB=373799.4 peak_file_MB=8045.5 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=1401 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=census-8b-1024-28 when=after used_bytes=46658842624 avail_bytes=1563953893376

wall time of this stage: 2119 s
M31 STAGE census DONE


## Machine
$ uname -srm
Linux 6.8.0-138-generic x86_64
$ sh -c . /etc/os-release && echo "$PRETTY_NAME"
Ubuntu 24.04.5 LTS
$ nproc
192
$ sh -c lscpu | grep -E '^(Model name|Socket\(s\)|Core\(s\) per socket|Thread\(s\) per core|CPU\(s\)|NUMA node\(s\)|L3 cache):'
CPU(s):                                  192
Model name:                              AMD EPYC 9684X 96-Core Processor
Thread(s) per core:                      2
Core(s) per socket:                      96
Socket(s):                               1
L3 cache:                                1.1 GiB (12 instances)
NUMA node(s):                            1
$ sh -c grep -o -w 'avx512[a-z0-9_]*' /proc/cpuinfo | sort -u | tr '\n' ' '; echo
avx512_bf16 avx512_bitalg avx512_vbmi2 avx512_vnni avx512_vpopcntdq avx512bw avx512cd avx512dq avx512f avx512ifma avx512vbmi avx512vl 
$ sh -c grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo
MemTotal:       791853644 kB
MemAvailable:   741281520 kB
SwapTotal:      268435452 kB
SwapFree:       268356348 kB
$ sh -c for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.swap.max; do [ -r "$f" ] && echo "$f $(cat "$f")"; done; true
/sys/fs/cgroup/cpu.max 18432000 100000
/sys/fs/cgroup/memory.max 778422976512
/sys/fs/cgroup/memory.swap.max 0
$ sh -c df -B1 --output=fstype,size,used,avail . | tail -1
overlay 1610612736000 46658859008 1563953876992
$ git rev-parse --short HEAD
cc176ff
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 descriptions model/m31_llama3_8b.py scripts/m31-llama3-8b.sh scripts/m31-measure.py convert/intgpt2
?? scripts/m31-llama3-8b.sh
?? scripts/m31-measure.py
(these files differ from the commit; their SHA-256 below)
70ab1399a1d3d6daabfd872208a375788d8955c170b365d62aa1c3ed016ad041  scripts/m31-llama3-8b.sh
45544e7a57369d5345d19a2a492baa55f59f60e420ec77a7f162a7e62f26b126  scripts/m31-measure.py

## 6b. The census of Llama 3.1 8B's request of 512 + 512 tokens at 2^28, its witness in mapped files: the disk they take
RESULT m31_step stage=disk step=census-8b-1024-28-mapped
RESULT free run=census-8b-1024-28-mapped MemTotal_kB=791853644 MemAvailable_kB=741276232 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=census-8b-1024-28-mapped when=before used_bytes=46658859008 avail_bytes=1563953876992
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-memory out/llama3-8b-int.bin tests/requests/llama3-8b-512x512.txt 28 out/m31/store-8b-1024
RESULT memory_phase T=1024 piece=28 phase=witness bytes=203911603888 MB=203912 pool_bytes=203911603888 pool_MB=203912
RESULT memory_phase T=1024 piece=28 phase=commitment bytes=203560859344 MB=203561 pool_bytes=203560859344 pool_MB=203561
RESULT memory_phase T=1024 piece=28 phase=arguments bytes=217452246048 MB=217452 pool_bytes=217452246048 pool_MB=217452 tree_log=28
RESULT memory_phase T=1024 piece=28 phase=zero_checks bytes=208864461888 MB=208864 pool_bytes=208864461888 pool_MB=208864 domain="logits"
RESULT memory_phase T=1024 piece=28 phase=box_values bytes=200540812352 MB=200541 pool_bytes=200540812352 pool_MB=200541
RESULT memory_phase T=1024 piece=28 phase=request_opening bytes=203493602368 MB=203494 pool_bytes=203493602368 pool_MB=203494
RESULT memory_phase T=1024 piece=28 phase=R_opening bytes=235638748224 MB=235639 pool_bytes=235638748224 pool_MB=235639
RESULT memory_census T=1024 piece=28 witness_s=1456.429 census_s=83.104 store=mapped cells_elements=40926320787 outputs_elements=3063939072 cells_segments=18514 cells_segments_narrow=16383 cells_bytes=164765459056 request_log_n=36 request_h=24 request_columns=2440 request_columns_narrow=2375 request_columns_bytes=168107704320 r_segments=1341 r_segments_narrow=1341 r_cells_bytes=32128369240 r_log_n=33 r_h=24 r_columns=479 r_columns_narrow=479 r_columns_bytes=32145145856 counts_bytes=35667976 arguments=196 R_values=file file_bytes=8038383436 peak_rss_MB=374610.3
RESULT memory_peak T=1024 piece=28 bytes=235638748224 MB=235639 phase=R_opening pool_bytes=235638748224 pool_MB=235639 pool_phase=R_opening
RESULT linux_memory run=census-8b-1024-28-mapped exit=0 wall_s=1591.260 maxrss_MB=374610.3 peak_rss_MB=374264.1 peak_anon_MB=14298.7 peak_file_MB=359967.1 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=3012 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9 peak_store_MB=351922.1 peak_disk_MB=351922.2
RESULT disk run=census-8b-1024-28-mapped when=after used_bytes=46658879488 avail_bytes=1563953856512
RESULT store run=census-8b-1024-28-mapped bytes=0 files=0

wall time of this stage: 1592 s
M31 STAGE disk DONE


## Machine
$ uname -srm
Linux 6.8.0-138-generic x86_64
$ sh -c . /etc/os-release && echo "$PRETTY_NAME"
Ubuntu 24.04.5 LTS
$ nproc
192
$ sh -c lscpu | grep -E '^(Model name|Socket\(s\)|Core\(s\) per socket|Thread\(s\) per core|CPU\(s\)|NUMA node\(s\)|L3 cache):'
CPU(s):                                  192
Model name:                              AMD EPYC 9684X 96-Core Processor
Thread(s) per core:                      2
Core(s) per socket:                      96
Socket(s):                               1
L3 cache:                                1.1 GiB (12 instances)
NUMA node(s):                            1
$ sh -c grep -o -w 'avx512[a-z0-9_]*' /proc/cpuinfo | sort -u | tr '\n' ' '; echo
avx512_bf16 avx512_bitalg avx512_vbmi2 avx512_vnni avx512_vpopcntdq avx512bw avx512cd avx512dq avx512f avx512ifma avx512vbmi avx512vl 
$ sh -c grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo
MemTotal:       791853644 kB
MemAvailable:   770677540 kB
SwapTotal:      268435452 kB
SwapFree:       268356348 kB
$ sh -c for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.swap.max; do [ -r "$f" ] && echo "$f $(cat "$f")"; done; true
/sys/fs/cgroup/cpu.max 18432000 100000
/sys/fs/cgroup/memory.max 778422976512
/sys/fs/cgroup/memory.swap.max 0
$ sh -c df -B1 --output=fstype,size,used,avail . | tail -1
overlay 1610612736000 46658887680 1563953848320
$ git rev-parse --short HEAD
cc176ff
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 descriptions model/m31_llama3_8b.py scripts/m31-llama3-8b.sh scripts/m31-measure.py convert/intgpt2
?? scripts/m31-llama3-8b.sh
?? scripts/m31-measure.py
(these files differ from the commit; their SHA-256 below)
5784ca51cbe17dc314003b0c305ffefebed5057ce2eb933c32da3206baeec401  scripts/m31-llama3-8b.sh
45544e7a57369d5345d19a2a492baa55f59f60e420ec77a7f162a7e62f26b126  scripts/m31-measure.py

## 3b. crates/llama3 (tensor model-request) beside the NumPy model of the fidelity: the greedy reply of 16 tokens to each whole prompt, and the float model's of section 2
RESULT m31_step stage=agree step=agree
RESULT free run=agree MemTotal_kB=791853644 MemAvailable_kB=770674104 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=agree when=before used_bytes=46658891776 avail_bytes=1563953844224
$ bash -c pids=(); while read -r id n rest; do "$1" model-request "$2" "$3" "$id" "$n" 16 > "$4/$id.request.txt" 2> "$4/$id.err" & pids+=("$!"); done < "$4/prompts.txt"; bad=0; for p in "${pids[@]}"; do wait "$p" || bad=1; done; exit "$bad" agree crates/tensor-host/target/release/tensor out/llama3-8b-int.bin tests/prompts/llama3.prompts.tokens.txt out/m31/agree
RESULT linux_memory run=agree exit=0 wall_s=43.634 maxrss_MB=8072.5 peak_rss_MB=151672.2 peak_anon_MB=824.1 peak_file_MB=151155.9 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=78 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=agree when=after used_bytes=46658977792 avail_bytes=1563953758208
RESULT agree id=p01 prompt_tokens=52 rust="5602 279 13218 1421 16490 1139 279 6138 13 578 7160 574 16448 11 323 279" float="5602 279 13218 1421 16490 1139 279 6138 13 578 7160 574 16448 11 323 279"
RESULT agree id=p02 prompt_tokens=54 rust="62915 369 220 508 4520 13 26982 11 58212 323 48094 279 9861 38427 323 75294" float="62915 369 220 508 4520 13 26982 11 58212 323 48094 279 9861 38427 323 75294"
RESULT agree id=p03 prompt_tokens=50 rust="6678 311 279 502 14497 11 902 374 922 264 14929 3201 13 578 2362 14497" float="6678 311 279 502 14497 11 902 374 922 264 14929 3201 13 578 2362 14497"
RESULT agree id=p04 prompt_tokens=55 rust="16127 13 3277 279 8957 23874 389 264 3544 274 782 4084 11 279 13587 5900" float="16127 13 3277 279 8957 23874 389 264 3544 274 782 4084 11 279 13587 5900"
RESULT agree id=p05 prompt_tokens=50 rust="482 1364 35595 482 330 9336 11 358 649 1193 6227 430 358 574 7556 311" float="482 1364 35595 482 330 9336 11 358 649 1193 6227 430 358 574 7556 311"
RESULT agree id=p06 prompt_tokens=53 rust="2860 611 2479 20706 340 128001 128000 1129 220 16 13 15 198 128001 128000 1129" float="2860 611 2479 20706 340 128001 128000 16 198 128001 128000 1129 220 16 13 15"
RESULT agree id=p07 prompt_tokens=54 rust="264 24653 13 578 1160 374 1317 11 719 433 753 539 4686 13 2684 527" float="264 24653 13 578 1160 374 1317 11 719 433 753 539 4686 13 2684 527"
RESULT agree id=p08 prompt_tokens=48 rust="8223 11 433 1053 387 1790 810 17125 369 603 13 358 3987 499 690 2980" float="8223 11 433 1053 387 1790 810 17125 369 603 13 358 3987 499 690 2980"
RESULT agree id=p09 prompt_tokens=51 rust="24463 1139 279 3805 13 1115 374 3249 11012 527 2663 279 1054 75 29222 315" float="24463 1139 279 3805 13 1115 374 3249 11012 527 2663 24190 627 2169 1821 527"
RESULT agree id=p10 prompt_tokens=51 rust="24875 13 578 6424 14264 9257 11 323 279 42870 5918 7060 15316 13 2030 279" float="24875 13 578 6424 14264 9257 11 323 279 42870 5918 7060 15316 13 2030 279"
RESULT agree id=p11 prompt_tokens=55 rust="2846 1633 18949 449 433 627 40 11021 420 73418 1403 4038 4227 323 617 1511" float="2846 1633 18949 449 433 627 40 11021 420 73418 1403 4038 4227 323 617 1511"
RESULT agree id=p12 prompt_tokens=53 rust="2274 13 128001 128000 1129 2185 5831 916 14 7819 1137 24042 30 2484 307 28" float="2274 13 128001 128000 1129 29 791 9282 690 387 9235 323 10107 304 279 10411"
RESULT agree id=p13 prompt_tokens=50 rust="220 605 13 578 37500 706 220 2166 41776 323 6944 311 4430 1124 18813 4315" float="220 605 13 578 37500 706 220 2166 41776 323 6944 311 4430 1124 18813 4315"
RESULT agree id=p14 prompt_tokens=49 rust="2586 627 791 7160 374 709 11 279 1938 374 502 345 1820 1917 374 8748" float="2586 627 791 7160 374 709 11 279 1938 374 502 345 1820 1917 374 8748"
RESULT agree id=p15 prompt_tokens=56 rust="5052 279 1948 28745 13 15166 3116 25 5052 279 1203 7090 323 279 6134 13" float="5052 279 1948 28745 13 15166 3116 25 5052 279 1203 7090 323 279 6134 13"
RESULT agree id=p16 prompt_tokens=54 rust="72154 1523 279 5916 1074 11 4018 4871 11 323 14219 264 6689 1139 279 1948" float="72154 1523 279 5916 1074 11 4018 4871 11 323 14219 264 6689 3347 279 63300"
RESULT agree id=p17 prompt_tokens=57 rust="279 7160 743 927 279 24405 13 578 3805 574 7155 323 279 13180 574 2867" float="279 7160 743 927 279 24405 13 578 3805 574 7155 323 279 13180 574 2867"
RESULT agree id=p18 prompt_tokens=57 rust="279 6875 753 59357 13 128001 128000 1129 1230 10306 18 14 1761 1761 1761 1761" float="279 6875 753 59357 13 128001 128000 1129 1230 10306 18 14 1761 1761 1761 1761"
RESULT agree id=p19 prompt_tokens=54 rust="1023 6302 304 279 6138 13 3277 279 18266 374 3221 279 35174 11 433 374" float="1023 6302 304 279 6138 13 3277 279 18266 374 3221 279 35174 11 433 374"
RESULT agree id=p20 prompt_tokens=55 rust="1917 1053 842 13 2030 832 3814 11 439 568 45519 279 32249 11 568 6755" float="1917 1053 842 13 2030 832 3814 11 439 568 45519 279 32249 11 568 6755"

wall time of this stage: 44 s
M31 STAGE agree DONE


## Machine
$ uname -srm
Linux 6.8.0-138-generic x86_64
$ sh -c . /etc/os-release && echo "$PRETTY_NAME"
Ubuntu 24.04.5 LTS
$ nproc
192
$ sh -c lscpu | grep -E '^(Model name|Socket\(s\)|Core\(s\) per socket|Thread\(s\) per core|CPU\(s\)|NUMA node\(s\)|L3 cache):'
CPU(s):                                  192
Model name:                              AMD EPYC 9684X 96-Core Processor
Thread(s) per core:                      2
Core(s) per socket:                      96
Socket(s):                               1
L3 cache:                                1.1 GiB (12 instances)
NUMA node(s):                            1
$ sh -c grep -o -w 'avx512[a-z0-9_]*' /proc/cpuinfo | sort -u | tr '\n' ' '; echo
avx512_bf16 avx512_bitalg avx512_vbmi2 avx512_vnni avx512_vpopcntdq avx512bw avx512cd avx512dq avx512f avx512ifma avx512vbmi avx512vl 
$ sh -c grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo
MemTotal:       791853644 kB
MemAvailable:   770752604 kB
SwapTotal:      268435452 kB
SwapFree:       268356348 kB
$ sh -c for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.swap.max; do [ -r "$f" ] && echo "$f $(cat "$f")"; done; true
/sys/fs/cgroup/cpu.max 18432000 100000
/sys/fs/cgroup/memory.max 778422976512
/sys/fs/cgroup/memory.swap.max 0
$ sh -c df -B1 --output=fstype,size,used,avail . | tail -1
overlay 1610612736000 46658994176 1563953741824
$ git rev-parse --short HEAD
cc176ff
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 descriptions model/m31_llama3_8b.py scripts/m31-llama3-8b.sh scripts/m31-measure.py convert/intgpt2
?? scripts/m31-llama3-8b.sh
?? scripts/m31-measure.py
(these files differ from the commit; their SHA-256 below)
5784ca51cbe17dc314003b0c305ffefebed5057ce2eb933c32da3206baeec401  scripts/m31-llama3-8b.sh
45544e7a57369d5345d19a2a492baa55f59f60e420ec77a7f162a7e62f26b126  scripts/m31-measure.py

## 7. The guest programs as built: the whole request's, which must be the recorded one, the slice's and the block's
RESULT m31_step stage=prove step=program
$ crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=1609104 sha256=cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052 vkey=0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3 setup_s=0.686
PROGRAM the recorded one: bytes=1609104 sha256=cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052 vkey=0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3
$ crates/tensor-host/target/release/tensor program
RESULT program bytes=248368 sha256=db7523ab1f3fa66ef77549b137298d1fcda9e462682abb8f4d3a16f68f7ee52b vkey=0x00bea23d29ea11ced525414ecea3e09f00dfe27be2e1bc309ebd8f1e3ce80a9f
$ crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=4b2437ea7a14644ae6c93914f4060daa1bf4d511488805b156be4163f239b9ac vkey=0x00a2af79341de6e1299b4fc538bc033d9ca1d4ec16879fe2cf380b4fac99619b

## 8. GPT-2 124M's R by streaming: a control of this build, which must give M19's R
RESULT m31_step stage=prove step=gpt2-root
RESULT free run=gpt2-root MemTotal_kB=791853644 MemAvailable_kB=770427892 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=gpt2-root when=before used_bytes=46658994176 avail_bytes=1563953741824
$ crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 log_n=27 columns=8 streamed=yes commit_s=39.889 peak_rss_MB=3505.6 save_s=0.324 saved_bytes=1073742136 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 sizes=12,768,12,6,3072,50257,1024,22528,14
RESULT linux_memory run=gpt2-root exit=0 wall_s=40.655 maxrss_MB=3505.6 peak_rss_MB=3653.4 peak_anon_MB=3647.8 peak_file_MB=9.5 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=80 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=gpt2-root when=after used_bytes=47732740096 avail_bytes=1562879995904

## 9. Llama 3.1 8B: R by streaming at 2^33, saved beside its weights file
RESULT m31_step stage=prove step=llama8b-root
RESULT free run=llama8b-root MemTotal_kB=791853644 MemAvailable_kB=770295468 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=llama8b-root when=before used_bytes=47732748288 avail_bytes=1562879987712
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-root out/llama3-8b-int.bin
RESULT model_root R=b0ea893c58b3b73517b10d185cb02849cf8995072d5b0a70061dcd618c34a73a sha256=b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358 file_bytes=8038383436 log_n=33 columns=479 streamed=yes commit_s=2289.260 peak_rss_MB=8043.7 save_s=0.324 saved_bytes=1073742136 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d sizes=32,4096,32,8,128,14336,128256,131072,22528,15,0
RESULT linux_memory run=llama8b-root exit=0 wall_s=2290.084 maxrss_MB=8043.7 peak_rss_MB=7322.4 peak_anon_MB=3648.5 peak_file_MB=7319.1 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=4505 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=llama8b-root when=after used_bytes=48806498304 avail_bytes=1561806237696
RESULT saved_R bytes=1073742136

## 10. Llama 3.1 8B's request of 16 + 16 tokens at a piece of 2^22, R's values read from the mapped weights file: proved, verified natively, and its guest in SP1's executor
RESULT m31_step stage=prove step=llama8b-32-22
RESULT free run=llama8b-32-22 MemTotal_kB=791853644 MemAvailable_kB=770316164 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=llama8b-32-22 when=before used_bytes=48806498304 avail_bytes=1561806237696
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-prove out/llama3-8b-int.bin tests/requests/llama3-8b-16x16.txt 22 out/m31/llama8b-32-22.proof out/m31/llama8b-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/llama3" seconds=2.267
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=1.623
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=20.565
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.008
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=274.616
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=40.446
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=102.221
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=110.143
RESULT model_phase T=32 piece=22 phase="products" seconds=68.879
RESULT model_phase T=32 piece=22 phase="batching" seconds=1041.433
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=288.938
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=2357.872
RESULT model_work T=32 piece=22 nonces=lookups.work:20164,open.request.work:20203,open.weights.work:7799 search_s=0.006
RESULT model_argument T=32 piece=22 index=0 domains=4 lookups=63 sides=no leaves_used=3671105 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=10 lookups=68 sides=no leaves_used=3353672 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=4 lookups=58 sides=no leaves_used=2360576 log_n=22
RESULT model_argument T=32 piece=22 index=3 domains=1 lookups=18 sides=no leaves_used=2359296 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=5 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=7 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=9 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=11 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=13 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=15 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=17 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=19 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=21 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=23 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=27 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=28 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=29 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=30 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=31 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=32 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=33 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=34 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=35 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=36 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=37 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=38 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=39 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=40 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=41 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=42 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=43 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=44 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=45 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=46 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=47 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=48 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=49 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=50 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=51 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=52 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=53 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=54 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=55 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=56 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=57 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=58 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=59 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=60 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=61 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=62 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=63 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=64 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=65 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=66 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=67 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=68 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=69 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=70 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=71 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=72 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=73 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=74 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=75 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=76 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=77 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=78 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=79 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=80 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=81 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=82 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=83 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=84 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=85 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=86 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=87 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=88 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=89 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=90 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=91 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=92 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=93 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=94 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=95 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=96 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=97 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=98 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=99 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=100 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=101 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=102 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=103 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=104 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=105 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=106 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=107 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=108 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=109 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=110 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=111 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=112 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=113 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=114 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=115 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=116 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=117 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=118 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=119 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=120 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=121 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=122 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=123 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=124 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=125 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=126 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=127 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=128 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=129 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=130 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=131 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=132 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=133 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=134 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=135 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=136 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=137 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=138 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=139 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=140 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=141 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=142 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=143 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=144 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=145 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=146 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=147 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=148 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=149 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=150 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=151 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=152 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=153 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=154 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=155 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=156 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=157 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=158 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=159 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=160 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=161 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=162 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=163 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=164 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=165 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=166 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=167 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=168 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=169 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=170 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=171 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=172 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=173 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=174 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=175 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=176 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=177 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=178 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=179 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=180 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=181 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=182 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=183 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=184 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=185 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=186 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=187 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=188 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=189 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=190 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=191 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=192 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=193 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=194 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=195 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=196 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=197 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=198 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=199 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=200 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=201 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=202 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=203 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=204 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=205 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=206 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=207 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=208 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=209 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=210 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=211 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=212 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=213 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=214 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=215 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=216 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=217 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=218 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=219 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=220 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=221 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=222 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=223 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=224 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=225 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=226 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=227 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=228 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=229 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=230 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=231 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=232 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=233 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=234 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=235 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=236 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=237 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=238 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=239 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=240 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=241 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=242 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=243 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=244 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=245 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=246 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=247 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=248 domains=3 lookups=53 sides=no leaves_used=2884864 log_n=22
RESULT model_argument T=32 piece=22 index=249 domains=3 lookups=27 sides=no leaves_used=3407904 log_n=22
RESULT model_argument T=32 piece=22 index=250 domains=10 lookups=73 sides=no leaves_used=3353832 log_n=22
RESULT model_argument T=32 piece=22 index=251 domains=3 lookups=62 sides=no leaves_used=3671104 log_n=22
RESULT model_argument T=32 piece=22 index=252 domains=1 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=253 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=254 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=255 domains=0 lookups=8 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=256 domains=4 lookups=71 sides=no leaves_used=4063968 log_n=22
RESULT model_argument T=32 piece=22 index=257 domains=1 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=258 domains=0 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=259 domains=0 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=260 domains=0 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=261 domains=0 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=262 domains=1 lookups=4 sides=yes leaves_used=196776 log_n=18
RESULT model_prove T=32 P=16 R=16 piece=22 threads=184 store=memory cells_elements=933794659 outputs_elements=63242240 R_values_s=0.001 witness_s=24.486 commit_R_s=5.127 proof_s=4284.622 request_s=4309.108 verify_native_s=0.488 proof_bytes=12253144 peak_rss_MB=22587.4 peak_rss_after_witness_MB=17876.8 peak_rss_after_R_MB=18714.6 R_from=saved R_values=file description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_sizes T=32 piece=22 domains=646 products=357 arguments=263 cut_sumchecks=132 zero_values=27277 cut_values=4632 cut_values_every_input=18280 leaves=986499905 request_used=933794694 request_log_n=30 request_columns=56 r_used=8032092115 r_log_n=33 r_columns=479 log_e=3 exceptions=5 rows_used_range=131071 rows_used_gelu=14426 rows_used_small=48 rows_used_exp=14860
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_llama3=yes R=b0ea893c58b3b73517b10d185cb02849cf8995072d5b0a70061dcd618c34a73a C=ebd3ea7a5a139502889e3472ba999d27cb17f06b898cd43d91bff74582099603 claim_bytes=196 claim_sha256=221400953dd0e7974a9cd3afaa9f67869cb2d748a18802105d11b0543fb0767b
RESULT linux_memory run=llama8b-32-22 exit=0 wall_s=4320.458 maxrss_MB=22587.4 peak_rss_MB=22723.5 peak_anon_MB=14677.5 peak_file_MB=8045.9 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=8475 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=llama8b-32-22 when=after used_bytes=48818814976 avail_bytes=1561793921024
$ sha out/m31/llama8b-32-22.proof out/m31/llama8b-32-22.claim
154f5da3f086d30dcee89880188f9c1a11ee4255db63e8313650d7967ba32df6  out/m31/llama8b-32-22.proof
221400953dd0e7974a9cd3afaa9f67869cb2d748a18802105d11b0543fb0767b  out/m31/llama8b-32-22.claim
RESULT m31_step stage=prove step=guest-llama8b-32-22
RESULT free run=guest-llama8b-32-22 MemTotal_kB=791853644 MemAvailable_kB=771049116 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=guest-llama8b-32-22 when=before used_bytes=48818814976 avail_bytes=1561793921024
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-guest out/llama3-8b-int.bin out/m31/llama8b-32-22.claim out/m31/llama8b-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=36485337 gas=45360780 gas_of_stage=45357569 poseidon2=15 sha_compress=23 public_values_bytes=0 wall_s=1.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=146397836 gas=152267031 gas_of_stage=106906251 poseidon2=217417 sha_compress=23 public_values_bytes=0 wall_s=4.7
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=242158777 gas=258935802 gas_of_stage=106668771 poseidon2=298603 sha_compress=23 public_values_bytes=0 wall_s=7.5
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=249204570 gas=268928425 gas_of_stage=9992623 poseidon2=310117 sha_compress=23 public_values_bytes=0 wall_s=7.8
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=309693589 gas=334439961 gas_of_stage=65511536 poseidon2=310308 sha_compress=23 public_values_bytes=0 wall_s=9.5
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=322223001 gas=350226378 gas_of_stage=15786417 poseidon2=381684 sha_compress=3271 public_values_bytes=0 wall_s=9.8
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=345409452 gas=388544419 gas_of_stage=38318041 poseidon2=453060 sha_compress=28041 public_values_bytes=260 wall_s=11.2
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d public_values=0300000002000000b0ea893c58b3b73517b10d185cb02849cf8995072d5b0a70061dcd618c34a73a0c000000696e746c6c616d61332d7631010000001000000000f4010017030000aacd00007308000017010000a233000008020000459a00000b000000430100004c520100843a0000080200001701000039360000c101000010000000350400003e1800008501000017010000df2400001d2500000b0000004328000017010000f81b0000dd2700009f03000017010000120c00000d00000042020000ebd3ea7a5a139502889e3472ba999d27cb17f06b898cd43d91bff74582099603236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT linux_memory run=guest-llama8b-32-22 exit=0 wall_s=52.273 maxrss_MB=1683.3 peak_rss_MB=1573.3 peak_anon_MB=186.3 peak_file_MB=19.8 peak_shmem_MB=1380.3 peak_swap_MB=0.0 samples=103 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9
RESULT disk run=guest-llama8b-32-22 when=after used_bytes=48821846016 avail_bytes=1561790889984

## 11. Llama 3.1 8B's tamper cases at a piece of 2^22, natively and in the guest
RESULT m31_step stage=prove step=llama8b-tamper
RESULT free run=llama8b-tamper MemTotal_kB=791853644 MemAvailable_kB=770320424 SwapTotal_kB=268435452 SwapFree_kB=268356348
RESULT disk run=llama8b-tamper when=before used_bytes=48821846016 avail_bytes=1561790889984
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-tamper out/llama3-8b-int.bin tests/requests/llama3-8b-16x16.txt 22
RESULT linux_memory run=llama8b-tamper exit=-15 wall_s=9375.602 maxrss_MB=23288.1 peak_rss_MB=23337.2 peak_anon_MB=15290.5 peak_file_MB=8046.7 peak_shmem_MB=0.0 peak_swap_MB=0.0 samples=18392 pswpout_pages=0 swap_total_MB=274877.9 swap_free_MB=274796.9


## Machine
$ uname -srm
Darwin 24.6.0 arm64
$ sw_vers -productVersion
15.6.1
$ sysctl -n machdep.cpu.brand_string hw.physicalcpu hw.logicalcpu hw.memsize
Apple M4 Pro
14
14
25769803776
$ sysctl -n vm.swapusage
total = 6144.00M  used = 4631.19M  free = 1512.81M  (encrypted)
$ sh -c df -k . | tail -1
/dev/disk3s5   971350180 656993144 251400756    73% 10864233 2514007560    0%   /System/Volumes/Data
$ git rev-parse --short HEAD
cc176ff
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 descriptions model/m31_llama3_8b.py scripts/m31-llama3-8b.sh scripts/m31-measure.py convert/intgpt2
 M convert/intgpt2/llama3/floatref.py
 M descriptions/README.md
?? model/m31_llama3_8b.py
?? scripts/m31-llama3-8b.sh
?? scripts/m31-measure.py
(these files differ from the commit; their SHA-256 below)
6b36186099357211132db16fd970fd62a09aed1707f8b19dfc88cdf49a370389  convert/intgpt2/llama3/floatref.py
45d1c70272629ebd381ecfffc4122e68d90bc63971c2271c93f33df5d5b97da2  descriptions/README.md
6bcaca17cc574320a159469c118b1d3b62cfeb3a8b51b6b0d70f6e5b2e9a0574  model/m31_llama3_8b.py
e6904d26bf6cb5f7647f3c61e29c397ee4f82d06ee4622bb1145d85585ff3190  scripts/m31-llama3-8b.sh
45544e7a57369d5345d19a2a492baa55f59f60e420ec77a7f162a7e62f26b126  scripts/m31-measure.py

## 12. Llama 3.1 8B's tamper cases at a piece of 2^22, natively and in the guest, by themselves: the guest program as built, the weights file and its saved R, then the cases
RESULT m31_step stage=tamper step=program
$ crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=1609104 sha256=cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052 vkey=0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3 setup_s=0.793
PROGRAM the recorded one: bytes=1609104 sha256=cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052 vkey=0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3
RESULT m31_step stage=tamper step=weights
$ sha out/llama3-8b-int.bin out/llama3-8b-int.bin.r tests/requests/llama3-8b-16x16.txt
b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358  out/llama3-8b-int.bin
22328c214a939bd38a2b292fb331d1e1bbababbde47deee4ad8437eb6658d483  out/llama3-8b-int.bin.r
50450cb1f5618d28365dc98d07666062e8c3e5aca3d5d50cc8861d4fbbfeb227  tests/requests/llama3-8b-16x16.txt
RESULT weights_file bytes=8038383436 saved_R_bytes=1073742136
RESULT m31_step stage=tamper step=llama8b-tamper
RESULT free run=llama8b-tamper pages_free=3505 pages_inactive=374746 pages_speculative=4805 swap_used="4631.19M"
RESULT disk run=llama8b-tamper when=before used_bytes=672762060800 avail_bytes=257433292800
RESULT swapouts run=llama8b-tamper when=before pages=67017944
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-tamper out/llama3-8b-int.bin tests/requests/llama3-8b-16x16.txt 22
RESULT model_tamper made=56 cases_s=22146.8 R_values=file
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:505:5" message="proof reader: the proof's version is not 7" expected="proof reader: the proof's version is not 7" native="proof reader: the proof's version is not 7" gas=62683 witness="" change="the proof's version is 6, that of M28 to M32"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:508:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=62831 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:509:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=62787 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:301:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=48319175 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:510:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=62963 witness="" change="202 queries"
RESULT model_tamper case=6 name="lookups' work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=52038101 witness="" change="the nonce of the proof of work before the lookups' challenges + 1"
RESULT model_tamper case=7 name="request's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of the request: the proof of work before its queries does not hold" expected="opening of the request: the proof of work before its queries does not hold" native="opening of the request: the proof of work before its queries does not hold" gas=334508614 witness="" change="the nonce of the proof of work before the request's queries + 1"
RESULT model_tamper case=8 name="R's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of R: the proof of work before its queries does not hold" expected="opening of R: the proof of work before its queries does not hold" native="opening of R: the proof of work before its queries does not hold" gas=350687674 witness="" change="the nonce of the proof of work before R's queries + 1"
RESULT model_tamper case=9 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:130:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=52039703 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=10 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=52040899 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=11 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=52041590 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=12 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=52048012 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=13 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=147020723 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=14 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=152269717 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=15 name="zero round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=257984714 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=16 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=258267067 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=17 name="cut round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=156345078 witness="" change="a round of a cut domain's sumcheck at a further argument's point (mlp) + 1"
RESULT model_tamper case=18 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=156470015 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (mlp) + 1"
RESULT model_tamper case=19 name="product round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=268698536 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=20 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:438:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=268742869 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=21 name="batch round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=294230470 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=22 name="row" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=334536272 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=23 name="R's path" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=350805823 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=24 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=388542991 witness="" change="a word after the proof"
RESULT model_tamper case=25 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=388542355 witness="" change="the proof's last word removed"
RESULT model_tamper case=26 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=52038101 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=27 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=60845 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=28 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=60935 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=29 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=62495 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=30 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the semantics identifier is not intllama3-v1" expected="the claim: the semantics identifier is not intllama3-v1" native="the claim: the semantics identifier is not intllama3-v1" gas=63085 witness="" change="the semantics identifier intllama3-v2"
RESULT model_tamper case=31 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=63981 witness="" change="the request twice in one claim"
RESULT model_tamper case=32 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=63224 witness="" change="the prompt's first token removed"
RESULT model_tamper case=33 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=63124 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=34 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=52038101 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=35 name="description" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=52037947 witness="" change="the model's name in the description with a letter more"
RESULT model_tamper case=36 name="described sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=50501964 witness="" change="a layer fewer in the description (one more for a model of one)"
RESULT model_tamper case=37 name="unbuilt operation" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:499:86" message="the description: this program does not prove LayerNorm" expected="the description: this program does not prove LayerNorm" native="the description: this program does not prove LayerNorm" gas=49357 witness="" change="LayerNorm for RMSNorm in the description"
RESULT model_tamper case=38 name="embedding" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=152649519 witness="relation 1 of embed is not zero at index 0; relation 0 of n1 is not zero at index 0; relation 3 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=39 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=259127776 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=40 name="RMSNorm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=152945796 witness="relation 5 of n1 is not zero at index 1" change="the first RMSNorm's output of block 0 + 1 at index 1"
RESULT model_tamper case=41 name="norm's shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=144868082 witness="relation 3 of n1 rows is not zero at index 0; relation 3 of n1 is not zero at index 0; relation 3 of n1 is not zero at index 1; lookup 11 of n1 at index 1: 24 is not below 2^4; relation 3 of n1 is not zero at index 2; relation 3 of n1 is not zero at index 3; relation 3 of n1 is not zero at index 4; relation 3 of n1 is not zero at index 5" change="the shift of row 0 of block 0's first RMSNorm's Quantise 11 -> 12, its row of the small table and its limit following it"
RESULT model_tamper case=42 name="query" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=153132037 witness="relation 2 of q is not zero at index 0; relation 0 of q rot is not zero at index 0" change="block 0's query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=43 name="rotation" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=153267393 witness="relation 2 of q rot is not zero at index 0" change="block 0's rotated query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=44 name="weight" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=153763444 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=45 name="later" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=153763443 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=46 name="product output" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=259299435 witness="" change="the values' product of block 0 (SPEC-0005's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=47 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=144868082 witness="lookup 2 of v at index 0: 84512 is not below 2^16" change="a cell of block 0's values' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=48 name="residual" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=154244077 witness="relation 1 of r1 is not zero at index 0; relation 0 of n3 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=49 name="gated" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=154781080 witness="relation 12 of mlp is not zero at index 491" change="the gated MLP's output of block 0 + 1 at index 491"
RESULT model_tamper case=50 name="gate's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=144868082 witness="relation 9 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (16387, 97) is not a row of Gelu" change="GELU's value of the gate + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=51 name="last block" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=257526032 witness="relation 1 of r2 is not zero at index 0" change="the residual after block 31's MLP + 1 at its first element"
RESULT model_tamper case=52 name="logit" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=257984739 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=53 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=144868082 witness="lookup 9 of logits at index 1966080: 281474976645116 is not below 2^16; lookup 9 of logits at index 1966081: 281474976645117 is not below 2^16; lookup 9 of logits at index 1966082: 281474976645117 is not below 2^16; lookup 9 of logits at index 1966084: 281474976645119 is not below 2^16; lookup 9 of logits at index 1966085: 281474976645117 is not below 2^16; lookup 9 of logits at index 1966086: 281474976645118 is not below 2^16; lookup 9 of logits at index 1966087: 281474976645118 is not below 2^16; lookup 9 of logits at index 1966088: 281474976645118 is not below 2^16" change="the last reply token 578 -> 579 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=54 name="GELU" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=350805584 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=55 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=144868082 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=56 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=144868082 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper made=56 refused=56
    23559.58 real    126541.55 user    105166.08 sys
         16888397824  maximum resident set size
                   0  swaps
         14322550352  peak memory footprint
RESULT swapouts run=llama8b-tamper when=after pages=67410722
RESULT disk run=llama8b-tamper when=after used_bytes=668325244928 avail_bytes=266164129792

wall time of this stage: 23577 s
M31 STAGE tamper DONE

```

## The figures

The output of `python3 -I model/m31_llama3_8b.py` on this record.

```
Milestone M31: Llama 3.1 8B through build B's general prover, on a rented CPU machine (logs: research/runs/M31-llama3-8b.md)

== The machine (measured)
  $ uname -srm
      Linux 6.8.0-138-generic x86_64
  $ sh -c . /etc/os-release && echo "$PRETTY_NAME"
      Ubuntu 24.04.5 LTS
  $ nproc
      192
  $ sh -c lscpu | grep -E '^(Model name|Socket\(s\)|Core\(s\) per socket|Thread\(s\) per core|
      CPU(s):                                  192
      Model name:                              AMD EPYC 9684X 96-Core Processor
      Thread(s) per core:                      2
      Core(s) per socket:                      96
      Socket(s):                               1
      L3 cache:                                1.1 GiB (12 instances)
      NUMA node(s):                            1
  $ sh -c grep -o -w 'avx512[a-z0-9_]*' /proc/cpuinfo | sort -u | tr '\n' ' '; echo
      avx512_bf16 avx512_bitalg avx512_vbmi2 avx512_vnni avx512_vpopcntdq avx512bw avx512cd avx512dq avx512f avx512ifma avx512vbmi avx512vl 
  $ sh -c grep -E '^(MemTotal|MemAvailable|SwapTotal|SwapFree):' /proc/meminfo
      MemTotal:       791853644 kB
      MemAvailable:   768848156 kB
      SwapTotal:      268435452 kB
      SwapFree:       268356348 kB
  $ sh -c for f in /sys/fs/cgroup/cpu.max /sys/fs/cgroup/memory.max /sys/fs/cgroup/memory.swap
      /sys/fs/cgroup/cpu.max 18432000 100000
      /sys/fs/cgroup/memory.max 778422976512
      /sys/fs/cgroup/memory.swap.max 0
  $ sh -c df -B1 --output=fstype,size,used,avail . | tail -1
      overlay 1610612736000 26815512576 1583797223424

== 1. The weights file: 8,038,383,436 bytes (measured), the size SPEC-0005's section 5.2 gives for descriptions/llama-3.1-8b.txt with 1,024 positions, 8,038,383,436 (derived): the same; SHA-256 b46e9d13cc8dc66e05455e63c6d197a9964fab38610dbf7f31b3b8f62e6f5358
   Llama 3.2 1B's by the same layout, descriptions/llama-3.2-1b.txt with 1,024 positions: 1,239,057,356 bytes (derived), the size of M30's file (measured there)

== 2. Fidelity, SPEC-0005's section 10 (counts measured; percentages derived by convert/intgpt2/fidelity.py), beside Llama 3.2 1B's (research/runs/M30-llama3.md)
  top-token agreement, teacher-forced, every position 8B: 1,037 of 1,058, 98.02 %  1B: 1,025 of 1,058, 96.88 %
  the lowest prompt                          8B: p05, 47 of 50, 94.00 %   1B: p05, 44 of 50, 88.00 %
  the first position of a prompt             8B: 20 of 20                 1B: 20 of 20
  greedy replies of 16 tokens identical      8B: 16 of 20, 80.00 %        1B: 15 of 20, 75.00 %
  reply positions holding the same token     8B: 293 of 320, 91.56 %      1B: 278 of 320, 86.88 %
  matched leading tokens                     8B: 292 of 320, 91.25 %      1B: 275 of 320, 85.94 %
  values changed by a clamp, 8B: residual 3, query_in 0, key_in 0, query 0, key 0, value 0, silu_in 0, up 0, activation 84, logit 0
  values changed by a clamp, 1B: residual 0, query_in 0, key_in 0, query 0, key 0, value 0, silu_in 0, up 0, activation 16, logit 0
  the five lowest prompts, 8B: p05 94.00 %, p14 95.92 %, p09 96.08 %, p11 96.36 %, p08 97.92 %
  crates/llama3 (tensor model-request), the integer model the proof's witness is held to, its greedy replies to the same prompts (measured): 16 of 20 identical to the float model's, 293 of 320 tokens the same, 292 leading; on every prompt the counts of convert/intgpt2/llama3/forward.py's above, so the same reply token for token on the 16 prompts where both are the float model's, and the same counts on the other 4

== 3. The program: tensor model-program printed 1,609,104 bytes, SHA-256 cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052, key 0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3: the one program.txt records (measured)
   GPT-2 124M's R by streaming, the build's control: 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777, M19's; committed in 39.89 s, peak resident 3,506 MB (measured)

== 4. Llama 3.1 8B's R by streaming, saved beside its weights file (measured): R = b0ea893c58b3b73517b10d185cb02849cf8995072d5b0a70061dcd618c34a73a; 2^33 in 479 columns; committed in 2289.26 s (2290.08 s the command); peak resident 8,044 MB (7.49 GiB), of which the mapped file's pages at most 7,319 MB and its own 3,648 MB (sampled); saved 1,073,742,136 bytes

== 5. Its request of 16 + 16 tokens at a piece of 2^22, R's values from the mapped file (measured): request_s 4309.108 s (the witness 24.486 s, the proof 4284.622 s; R read back in 5.13 s), verified natively in 0.488 s; the proof 12,253,144 bytes; peak resident 22,587 MB (21.04 GiB), its own pages at most 14,678 MB (sampled); 184 threads; outputs equal to crates/llama3's: yes
   the proof's phases (measured; each one's share of their sum, 4,284.5 s, derived): commitment of the request 274.6 s (6%); the trees' leaves 40.4 s (1%); lookup arguments 102.2 s (2%); zero-checks 110.1 s (3%); products 68.9 s (2%); batching 1,041.4 s (24%); opening of the request 288.9 s (7%); opening of R 2,357.9 s (55%)
   the guest on it, in SP1's executor (lookup arguments in the form of one tree an argument, a piece of 2^22), stage by stage, exit code 0, public values the claim, C and the description's SHA-256:
     read                                  3,211 PGU          1,166 cycles
     claim                            45,357,569 PGU     36,485,337 cycles
     lookup arguments                106,906,251 PGU    146,397,836 cycles
     zero-checks                     106,668,771 PGU    242,158,777 cycles
     products                          9,992,623 PGU    249,204,570 cycles
     batching                         65,511,536 PGU    309,693,589 cycles
     opening of the request           15,786,417 PGU    322,223,001 cycles
     opening of R                     38,318,041 PGU    345,409,452 cycles
     every stage, reported 388,544,419 PGU; with the input rows 405,546,424 PGU (derived)

== 6. The tamper cases at 2^22, R's values from the mapped file. On the rented machine the step was stopped after 9,375.6 s (exit -15, SIGTERM; peak resident 23,288 MB, measured): each case that changes the witness makes a whole proof again. Llama 3.2 1B's cases took 19.75 times its request's proof on the laptop (M33: 3,982.9 s and 201.716 s, measured); at that ratio this proof's 4,284.6 s gives 84,600 s of cases on the machine, 23.5 hours, after its honest proof (projected). On the laptop (the stage tamper, macOS; the program printed cfcd7e44…, the recorded one; the machine's weights file, its SHA-256 the one R names, and the R saved there): 56 made in 22,146.8 s, 56 refused, natively and in the guest, each with exit code 1 (measured; a refused case shows that this change was refused, and nothing about changes that were not tried); the command 23,559.6 s (6.5 hours, derived), its honest proof first; peak 15.73 GiB resident, 13.34 GiB footprint; 6,435 MB swapped out by the laptop while it ran (measured; the laptop's times are of another machine)

== 7. The census's method, on Llama 3.2 1B's full request of 512 + 512 tokens at 2^28
   here: 81,150,804,256 bytes at its peak, every phase the census M32 made on the laptop, to the byte (measured); the H200's pool in M32's run: 81151 MB (measured)
   nvidia-smi's highest reading during that request on the H200: 88,274 MB, 8.8% above the census (measured; derived): what the pool does not hold, carried to Llama 3.1 8B as the top of a range
   nvidia-smi's highest reading over the census, M32's three full requests: GPT-2 124M +8,988 MB, Gemma 3 270M +9,076 MB, Llama 3.2 1B +7,124 MB (derived): about the same bytes for each model, not the same share

== 8. Llama 3.1 8B's full request of 512 + 512 tokens at 2^28: the card's bytes by phase (the census, measured; the top of each range derived), against one H200: 150,121 MB as the program saw it on M27's H200, 141 GB as NVIDIA states it
  phase                  bytes on the card, MB  times 150,121 MB    times 141 GB
  witness             203,912 to    221,811 MB   1.36 to 1.48    1.45 to 1.57
  commitment          203,561 to    221,430 MB   1.36 to 1.48    1.44 to 1.57
  arguments           217,452 to    236,541 MB   1.45 to 1.58    1.54 to 1.68
  zero_checks         208,864 to    227,199 MB   1.39 to 1.51    1.48 to 1.61
  box_values          200,541 to    218,145 MB   1.34 to 1.45    1.42 to 1.55
  request_opening     203,494 to    221,357 MB   1.36 to 1.47    1.44 to 1.57
  R_opening           235,639 to    256,324 MB   1.57 to 1.71    1.67 to 1.82
  (with nvidia-smi's excess of M32's three models in bytes in place of Llama 3.2 1B's share: 242,762 to 244,715 MB at the peak, inside the range)
  peak: 235,639 to 256,324 MB at the phase R_opening, 1.57 to 1.71 times the card as the program saw it, 1.67 to 1.82 times 141 GB; its lowest phase 200,541 MB (box_values); the table's own pool at its peak 235,639 MB
  the trend, at a piece of 2^28 (measured): the request's cells, the card's peak and its phase, R's opening, the arguments' phase
      16 + 16   tokens:    933,794,659 cells     73,370 MB at R_opening  R_opening    73,370 MB  arguments    55,183 MB
     128 + 128  tokens:  8,092,656,915 cells    104,240 MB at R_opening  R_opening   104,240 MB  arguments    86,053 MB
     512 + 512  tokens: 40,926,320,787 cells    235,639 MB at R_opening  R_opening   235,639 MB  arguments   217,452 MB
    16 + 16 tokens at 2^22: 73,370 MB at R_opening
  the census again with the witness in mapped files: the same bytes in every phase (measured); the witness made in 1,456.4 s there
  the request's cells 40,926,320,787, outputs 3,063,939,072; columns 2440 at 2^24 (2375 of 4-byte words); R's 479; 196 lookup arguments; the witness made in 609.2 s, the census in 80.5 s, store memory (measured)

== 9. The host at 512 + 512 tokens (derived by model/m32_plan.py's rule, the rest calibrated on GPT-2 124M's 39668.8 MB measured on an H200), against the benchmark's machine's 200 GiB less 10%, 180 GiB
  cells and outputs 327.8 GiB, R laid out 0.0 GiB, the weights file 7.5 GiB, the saved R 1.0 GiB, the rest 6.6 to 76.8 GiB: 342.8 to 413.0 GiB, 1.90 to 2.29 times 180 GiB
  the census's own peak, the witness in memory: 359.7 GiB resident, 2.00 times 180 GiB; its own pages at most 348.1 GiB, mapped files' pages at most 7.5 GiB (measured on this machine, which had room for them; no proof was made)
  the census's own peak, the witness in mapped files: 348.9 GiB resident, 1.94 times 180 GiB; its own pages at most 13.3 GiB, mapped files' pages at most 335.2 GiB (measured on this machine, which had room for them; no proof was made)

== 10. The disk at 512 + 512 tokens, against the benchmark's machine's 500 GiB
  128 + 128 tokens: the witness's files 64.5 GiB mapped at most, the disk grew by 64.5 GiB at most (measured): 1.0000 times 8 bytes a cell and an output
  512 + 512 tokens: the witness's files 327.8 GiB (derived from 128 + 128's)
  512 + 512 tokens: the witness's files 327.8 GiB mapped at most, the disk grew by 327.8 GiB at most (measured)
  with the weights file and the saved R (8.5 GiB): 336.2 GiB, 67% of 500 GiB

== 11. What the peak holds (derived from the census; describes, does not design)
  held from the commitment to the end: 200,272 MB = the request's columns 168,108 + R's cells 32,128 + the counts 36 + the tables of places 1
  arguments           217,452 MB = that +    17,180 MB: a lookup argument's tree, 2^28 leaves, and its inputs
  zero_checks         208,864 MB = that +     8,592 MB: the largest domain's inputs and table, logits
  box_values          200,541 MB = that +       268 MB: the largest box's table
  request_opening     203,494 MB = that +     3,221 MB: the request's batching and opening
  R_opening           235,639 MB = that +    35,366 MB: R's columns made from the file, its batching and opening
  witness             203,912 MB; commitment 203,561 MB (the cells going as the columns come)
  the embedding and the head, untied: 525,336,576 elements each, 1,050,673,152 of R's 1,051,128,339 outside the blocks (derived from the description)
  one block of 32 at 1,024 positions (laid out with 1 and 2 blocks, derived): 1,255,797,744 of the request's 40,926,320,787 cells (3.07%); outside the blocks 740,792,979 (1.81%); R: 218,155,118 a block (2.72%), 1,051,128,339 outside (13.09%)
  the request's columns, 168,108 MB: 5,158 MB a block and 3,043 MB outside the blocks, if their bytes follow the cells (assumed)
  what does not depend on the number of blocks a phase holds: R's cells 32,128 MB, held from the commitment to the end (R covers every weight), the counts 36 MB and the tables of places 1 MB: 32,165 MB in every phase after the witness; at R's opening also R's columns, 32,145 MB, and its batching, 3,221 MB: 67,531 MB at that phase; a lookup argument's tree and inputs at the piece of 2^28, 17,180 MB, which follow the piece and not the blocks

== 12. The rented machine: created 16 Dec 2026 22:12:43, deleted 17 Dec 2026 10:40:38 UTC (asserted: the times of the commands that made and deleted it): 12.47 hours (derived); it had 3 NVIDIA L40 cards, unused: 0 GPU-hours of work, 37.4 if the rented cards are counted (derived)
```
