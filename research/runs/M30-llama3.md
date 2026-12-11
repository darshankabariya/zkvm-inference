# Record of milestone M30: Llama 3.2 1B through build B's general prover, and GPT-2 124M against the build before

**State, 11 Dec 2026: done on the laptop, except the full request of Llama 3.2 1B, which was not run (below).**
Milestone M30 is part 2 of roadmap item 23 ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); what was built and
decided is section 15 of [`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). Build B's general
prover now proves Llama 3.2 1B as well as GPT-2 124M and Gemma 3 270M: the rotated template of M29 takes a second
form, Llama 3's, which the description's semantics (`intllama3-v1`, the integers of
[`../../specs/SPEC-0005-integer-llama3.md`](../../specs/SPEC-0005-integer-llama3.md), a draft) chooses, and a request
reads `R`'s values from the mapped weights file. There is no prover, guest or verifier of Llama's own: one guest
program reads every model's description. This record holds the measurements made by `scripts/m30-llama3.sh`: the stop
rule's comparison of GPT-2 124M with the build before; Llama 3.2 1B's `R`, request, guest and tamper cases; and Gemma
3 270M's request with `R`'s values read from the file and laid out. It also holds the integer model's fidelity to the
float model, measured before the run. The exit test of the whole request, run again with the new program, is
[`M30-general.md`](M30-general.md).

0 GPU-hours. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community
License Agreements, each with Meta's acceptable use policy; `scripts/m30-setup.sh` downloads them from Meta's
repositories, and whoever runs that script is bound by them. Gemma 3 270M is Google's model, released under the Gemma
Terms of Use (https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is
bound by them. The run read the integer weights files `out/llama3-1b-int.bin` and `out/gemma3-int.bin`, which those
scripts make. Only Llama 3.2 1B was downloaded and run here; Llama 3.1 8B is the next part.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure. **A refused tamper case shows that this change was refused, and nothing about changes that were
not tried.** The gas is of SP1's executor: it is no proving time. The CPU prover's times predict no GPU, and nothing
here compares the speed of two systems: the two builds are this repository's, on one machine, in one run.

Every number below is graded:
- **measured**, with its command in the transcript below, or, for fidelity, in its own section;
- **derived** by `model/m30_llama3.py` from the RESULT lines of this record (the ratios, the gas with the input rows,
  the requests' peak memory), or by `convert/intgpt2/fidelity.py` (the percentages of fidelity).

Words used below. **Before** is the build of commit `72f5df1`, M28's, the one M29 compared with; **after** is this
milestone's build ("How to read it" below). **`request_s`** is the CPU prover's time of a request: its witness and its
proof, without `R`, which each request reads back from the file `tensor model-root` saved. **`R`'s values from the
file** means that the opening of `R` reads its values from the mapped weights file, 8 bytes each made from the file's
bytes, where **laid out** means that it first copies them into memory; the proof is the same bytes either way.
**Prover gas** (PGU) is SP1's estimate of the work its prover has for a run of the guest, from SP1's executor with gas
estimation on; **with the input rows** adds the rows SP1's report leaves out for the bytes the guest reads
(`model/m19_full.py`). **The form** of a lookup argument is how it is laid out for the verifier: here one tree an
argument. **The piece** is the largest number of lookups one argument holds. **Footprint** is the peak that macOS's
`time -l` reports as "peak memory footprint", the process's own pages; **resident** counts the mapped files' pages
too.

## What was found

**Llama 3.2 1B is proved by build B's general prover on the laptop's CPU**: a request of 16 + 16 tokens, its witness
the integers of build A's `crates/llama3`, proved with `R`'s values read from the mapped weights file, verified
natively and in SP1's executor, and its tamper cases refused.

| Llama 3.2 1B on the laptop's CPU | This run | Grade |
|---|---|---|
| Laid out (`tensor model-sizes`) | 326 domains, 181 products; the request's cells 271,473,763 at 32 positions (2^29, 17 columns of 2^24) and 14,206,556,563 at 1,024 (2^34, 847 columns); `R` 1,236,574,451 elements (2^31, 74 columns) | measured |
| `R` by streaming, saved beside the weights file | `29f8f978…be07`, of the file of SHA-256 `f028c253…0906` (1,239,057,356 bytes): committed in 92.67 s, 92.98 s the command; a peak of 4.54 GiB resident, 3.01 GiB footprint; saved, 1,073,742,136 bytes, in 0.30 s | measured |
| A request of 16 + 16 tokens at a piece of 2^22, `R`'s values from the mapped file, `request_s` | 208.236 s: the witness 3.561 s, the proof 204.675 s; `R` read back in 2.27 s, outside that time | measured |
| Its claim | accepted; the reply the request file's; the residual stream and the logits `crates/llama3`'s | measured |
| Its peak memory; the machine's swap-outs during it | 6.58 GiB footprint, 9.23 GiB resident; none | measured |
| Its proof; verified natively | 6,535,664 bytes; 0.168 s | measured |
| The guest on that proof, exit code 0 at every stage, public values the claim, `C` and the description's SHA-256 | 157,719,700 PGU reported, 140,828,487 cycles; 166,789,071 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^22 | measured; derived |
| The tamper cases at a piece of 2^22, `R`'s values from the mapped file, natively and in the guest | 53 made, 53 refused, each with exit code 1, no public values, and its message and file word for word | measured |
| The full request, 512 + 512 tokens at a piece of 2^26, its cells in mapped files | not run on the laptop, a full request being for a rented card: a peak on the laptop of 18.9 GiB footprint derived from GPT-2 124M's full request, 8.2 GiB from Llama's own short request, against 15.4 GiB the laptop left free; its cells' files 106 GiB | derived; the free memory measured |

**GPT-2 124M is unchanged, and the stop rule is met: it stays within 5 % of the build before, in time and in gas.**

| GPT-2 124M on the laptop's CPU | Before | After | After over before | Grade |
|---|---|---|---|---|
| A request of 16 + 16 tokens at a piece of 2^22, `request_s`, three runs | 44.760, 46.119, 45.560 s | 45.070, 45.702, 46.045 s | 1.0031 (the medians) | measured; the ratio derived |
| Its proof, each of the six runs | one file, 5,252,896 bytes, SHA-256 `8176da6a…` | the same file | | measured |
| The guest's prover gas on the first proof, SP1's report | 116,884,419 PGU | 116,753,996 PGU | 0.9989 | measured; the ratio derived |
| The same with the input rows | 124,173,749 PGU | 124,043,326 PGU | 0.9989 | derived |
| Peak footprint of a request | 5.88 GiB | 5.87 GiB | | measured |

- **The six proofs of GPT-2 are one file**, byte for byte, made by the two builds, and the file M29's six were: its
  statement, its transcript and its witness are those of the build before. Its 50 tamper cases, and the test that its
  statement is M28's digest for digest (`gpt2.rs`), passed in the exit test ([`M30-general.md`](M30-general.md)).
- **The gas moves in the claim's stage**, 101,409 PGU less, where the guest reads the description and chooses the
  template and the form, and in the zero-checks', 29,146 PGU less; every other stage is within 200 PGU of before.
  The program is another: 1,605,136 bytes where M28's had 937,064 and M29's 1,584,264.
- **The guest program**: 1,605,136 bytes, SHA-256 `9649134417595960bc97bd7bf4c325bb5b8a55b0fe60ff953bbc9a6d37c53e6c`,
  key `0x005cf6fa5374db562f76ebf7f6bb3ffdb4a528296a9265ab69ad7e6a99e1ce56`, the program
  `crates/tensor-model-verifier/program.txt` records. SP1's set-up of its key took 0.774 s on the laptop, with SP1's
  client that executes and verifies and does not prove (measured); the card's set-up, which a proof needs, was not
  run. The slice's and the block's programs are those of M15's and M17's records.

**`R`'s values from the mapped file: the same proof, less memory.** Gemma 3 270M's request of 16 + 16 tokens, its
weights file below 2^30 bytes, was proved twice in this run, `R`'s values read from the mapped file
(`R_VALUES=file`) and laid out in memory (`R_VALUES=memory`):

| Gemma 3 270M, 16 + 16 tokens at a piece of 2^22 | `R`'s values from the file | Laid out | Grade |
|---|---|---|---|
| `request_s` | 92.952 s | 91.452 s, and 0.480 s to lay them out | measured |
| Peak footprint; resident | 5.59 GiB; 7.29 GiB | 9.65 GiB; 11.40 GiB | measured |
| The proof | one file, 6,173,936 bytes, SHA-256 `fd21823f…` | the same file | measured |

`R` laid out takes its padded size, 2^29 values of 8 bytes, 4.00 GiB for Gemma 3 270M: the two footprints differ by
4.06 GiB (derived). Llama 3.2 1B's, 2^31 values, would take 16 GiB laid out (derived, `model/m28_general.py`); read
from the file, its request of 16 + 16 tokens peaked at 6.58 GiB.

**Llama 3.2 1B's tamper cases.** Llama 3's form has 53: the 34 of every model (the proof's 22, the claim's 9, the
description's 3) and 19 of the witness, a changed value at each of its places. All 53 are made on the request of 16 +
16 tokens, `R`'s values read from the mapped file, a change of a value of `R` kept over the file's values, which are
read only, and taken off after. Among
them: the semantics identifier in the claim (27), refused by name; an unbuilt operation in the description (34),
refused by name; the embedding (35), the token's multiplier (36), an RMSNorm (37), the norm's shift (38), a query
before its rotation (39), the rotation (40), the residual (45), the gated MLP (46), and the activation's table (51,
named `GELU` after the table's column), whose changed row in `R` is refused by the opening of `R`; each is refused by
the check that reads it (the transcript). A refused case shows that this change was refused, and nothing about
changes that were not tried.

**The full request was not run on the laptop.** `python3 -I model/m30_llama3.py --derive` derived its peak memory
before Llama's request was run, from GPT-2 124M's full request in M28's exit test: one lookup argument's tree at 2^26
4.00 GiB (counted), and GPT-2's rest, 3.69 GiB, grown with the cells by 4.031 times: **18.9 GiB of footprint**, 37.7
GiB resident with the mapped files' pages, more than the 15.4 GiB the laptop left free, inactive or speculative at the
start of this run (measured). From Llama's own request of 16 + 16 tokens, measured after, the rest does not grow with
the cells: 6.58 GiB less its cells and outputs in memory and its tree, a rest of 4.16 GiB, and with the tree at 2^26,
**8.2 GiB** (derived). The two derivations disagree, and the one that does not fit is the one made before; the
request was not run. It would write 106 GiB of cells' files on the disk (derived). A full request is proved on a
rented card, after the short request on the laptop, as GPT-2 124M's was, and none is run on the laptop's CPU (the
maintainer's decision of 12 Dec 2026): these figures are of the laptop only.

**The derivation of the short request was high.** Made before it was run, from Gemma 3 270M's request in M29: 13.8 GiB
of footprint with the cells in memory, 11.6 GiB with them mapped. Llama's request measured 6.58 GiB with its cells in
memory. Two assumptions did not hold. It counted Gemma's `R` laid out at 2.01 GiB, its values, where the padded
2^29 values take 4.00 GiB (above). And it grew the rest, 5.91 GiB, with the cells, by 1.793 times from Gemma's to Llama's: with
`R`'s values from the file in both, Llama's request took 0.99 GiB of footprint more than Gemma's, where their cells
and the products' outputs in memory differ by 0.93 GiB (derived), so that the rest stayed about the same.

**The swap-outs.** The machine swapped out nothing during the whole run: GPT-2's six requests, Llama's `R` and
request, and Gemma's two requests, each read before and after; the tamper cases' step is not timed.

**Fidelity** (below, measured before the run): the integer model's top token is the float model's at 1,025 of 1,058
positions of the 20 prompts, 96.88 %, the lowest prompt 88.00 %; its greedy replies of 16 tokens are the float
model's on 15 of 20 prompts.

## The integer model's fidelity, measured before the run

Build B proves the integers of `SPEC-0005` that build A's `crates/llama3` computes (each request's outputs are held to
them), so the integer model's fidelity is that of `SPEC-0005`. It was measured on 11 Dec 2026, before any module of
Llama 3's form was built, by `SPEC-0005`'s section 10: the float model's top token, teacher-forced, at every position
of the 20 prompts of `tests/prompts/prompts.json`, tokenised with Llama 3's tokenizer and each begun with the
beginning-of-text token (`tests/prompts/llama3.prompts.tokens.txt`). The float model is the published Llama 3.2 1B,
its bfloat16 weights widened to float32, run unchanged in PyTorch on the laptop's CPU. Fidelity is reported, not
required; these figures are over Llama 3's token sequences of the texts, and are not the benchmark's figure.

```
$ convert/.venv/bin/python -I -m intgpt2.llama3.floatref --model-dir attachments/raw/llama3-1b --prompts tests/prompts/llama3.prompts.tokens.txt --reply-tokens 16 --out out/m30/float-ref-1b.json
wrote out/m30/float-ref-1b.json: 20 prompts, 1058 positions, 16 greedy tokens each (torch 2.15.0, transformers 5.24.0)
$ convert/.venv/bin/python -I -m intgpt2.fidelity --weights out/llama3-1b-int.bin --prompts tests/prompts/llama3.prompts.tokens.txt --float out/m30/float-ref-1b.json --json out/m30/fidelity-1b.json
model commitment: f028c2530e9bf87070bbf712f735f8e43b95c08b9f74c86e6d544aca18ce0906
float reference:  published Llama 3 (llama3-1b), bfloat16 weights widened to float32, PyTorch on CPU (torch 2.15.0, transformers 5.24.0)

prompt  positions  agree  share      reply: same tokens  leading  identical
p01            52     51    98.08 %           9 of 16        9  no
p02            54     52    96.30 %          16 of 16       16  yes
p03            50     50   100.00 %          15 of 16       15  no
p04            55     55   100.00 %          16 of 16       16  yes
p05            50     44    88.00 %          10 of 16        7  no
p06            53     52    98.11 %          16 of 16       16  yes
p07            54     52    96.30 %          16 of 16       16  yes
p08            48     47    97.92 %           2 of 16        2  no
p09            51     51   100.00 %          16 of 16       16  yes
p10            51     51   100.00 %          16 of 16       16  yes
p11            55     54    98.18 %          16 of 16       16  yes
p12            53     53   100.00 %          16 of 16       16  yes
p13            50     49    98.00 %          16 of 16       16  yes
p14            49     45    91.84 %          16 of 16       16  yes
p15            56     54    96.43 %           2 of 16        2  no
p16            54     51    94.44 %          16 of 16       16  yes
p17            57     55    96.49 %          16 of 16       16  yes
p18            57     54    94.74 %          16 of 16       16  yes
p19            54     51    94.44 %          16 of 16       16  yes
p20            55     54    98.18 %          16 of 16       16  yes

FIDELITY top-token agreement, teacher-forced, every position: 1025 of 1058 = 96.88 % (counts measured, percentage derived)
FIDELITY lowest prompt: p05, 44 of 50 = 88.00 %
FIDELITY first position of a prompt (one token of context): 20 of 20 agree
SECONDARY greedy replies of 16 tokens: 15 of 20 prompts identical = 75.00 %
SECONDARY greedy replies: 278 of 320 reply positions hold the same token = 86.88 %
SECONDARY greedy replies: 275 of 320 matched leading tokens = 85.94 %
DIAGNOSTIC values changed by a clamp, over all teacher-forced passes and greedy replies: residual 0, query_in 0, key_in 0, query 0, key 0, value 0, silu_in 0, up 0, activation 16, logit 0
```

| Llama 3.2 1B, the integer model against the float model | This measure | Grade |
|---|---|---|
| Top-token agreement, teacher-forced, every position of the 20 prompts | 1,025 of 1,058, 96.88 % | counts measured; the percentage derived |
| The lowest prompt | p05, 44 of 50, 88.00 % | the same |
| The first position of a prompt, one token of context | 20 of 20 | measured |
| Greedy replies of 16 tokens identical | 15 of 20 prompts, 75.00 % | counts measured; the percentage derived |
| Reply positions holding the same token; matched leading tokens | 278 of 320, 86.88 %; 275 of 320, 85.94 % | the same |
| Values changed by a clamp, over every pass | 16, all of the activation's input | measured |

Beside Gemma 3 270M's, measured by build A in M10 on Gemma's own token sequences of the same texts
([`M10-exit-test.md`](M10-exit-test.md)): 1,015 of 1,059 positions, 95.85 %, the lowest prompt 85.19 %. The two models
and their tokenisations differ: the figures say how closely each integer model follows its own float model, and do not
rank the models.

## The context's bound, set again

M28 bounded a description's context below 2^17 (`Sizes::in_range`), which GPT-2's template keeps: its learned
positions are an array of the weights file, one row a position. Llama 3.2 1B's and Llama 3.1 8B's context is 131,072 =
2^17. In the rotated template the bound is below 2^30, as M29 set it, with its reason now written beside it
(`crates/tensor/model/src/rotary.rs`, `in_range`): without learned positions the context bounds only the positions a
request may have and the rotation's tables, which take `min(context, 2^10)` rows, so its bound is that of the
description's integers, nine digits. No line changed for it in M30. The transcript's `tensor model-sizes`, `tensor
model-root` and request read `descriptions/llama-3.2-1b.txt`, whose context is 131,072.

## What was not measured, and what is left open

- **Llama 3.2 1B's full request**, as above: its peak memory derived, not run.
- **No SP1 proof, and nothing on a card.** The guest ran in SP1's executor with gas estimation on; SP1's set-up of the
  program on a card, and its compressed proof, were not run. The card's passes have the kinds that changed, held to
  the CPU prover by `crates/tensor-card`'s tests on the laptop's build (`scripts/m20-local.sh`).
- **One run of each Llama and Gemma request**, three of each GPT-2 request of 16 + 16 tokens in each build, one of
  each `R`.
- **Llama 3.1 8B**: its weights were not downloaded or converted here; part 3 of item 23.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository. What follows
  is their output; the script prints no path of the laptop's (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m30_llama3.py` reads them. A line `RESULT m30_step build=… step=…` says which build and
  step the lines after it belong to; `RESULT swapouts` gives the machine's swap-outs before and after each timed run,
  and `RESULT free` what it left free. `tests/stage4/test_m30_llama3.py` holds the script to this record, and refuses
  changed copies of it.
- **The builds.** Before: `out/m29/tensor-before`, M29's build of commit `72f5df1`, the same file (its SHA-256
  `c20304a9…` is in [`M29-gemma3.md`](M29-gemma3.md)); its guest is M28's recorded program, which
  `model/m30_llama3.py` checks. After: this checkout's build at commit `a56f953`, whose guest is the program
  `crates/tensor-model-verifier/program.txt` records (committed in `6022340`).
- **A first attempt.** The script's first run, a few minutes before this one, stopped at its first request: the
  build before reads its default description, GPT-2 124M's, from the folder it was built in, an export of `72f5df1`
  that a restart of the laptop had removed. The export was made again in the same place (`git archive 72f5df1 | tar
  -x`), the build itself unchanged, and the script run again from its start; this record is that second run's.
- **The scripts.** `scripts/m30-llama3.sh` and `model/m30_llama3.py` ran as committed in `a56f953`. After the run,
  the line of each one's header that names the note's section was corrected (15, not 16); `model/m30_llama3.py`'s
  section 4 was given two lines, the differences of footprint quoted above; and its program after is held to the one
  M30's exit test ran ([`M30-general.md`](M30-general.md)), which `program.txt` records, where it was held to
  `program.txt` itself. The transcript's last section is the reading script's output as it was then; the figures at
  the end of this record are its output on this record.
- **The derivation.** Section 3's `python3 -I model/m30_llama3.py --derive` printed the peaks derived before Llama's
  request was run, from GPT-2's and Gemma's measured requests. The figures at the end are the same script on the
  whole record, which adds a derivation from Llama's own request (below, "What was found").

## How it was run

On the laptop, an Apple M4 Pro with 14 cores and 24 GiB, on power, awake (`caffeinate -i`), with its other programs
closed: the swap-outs were read around every timed run, and the free memory before each.

```sh
scripts/m30-setup.sh 1b                                                                  # once, before; see BUILDING.md
scripts/m30-llama3.sh out/m29/tensor-before crates/tensor-host/target/release/tensor   # 5,046 s, about 84 minutes
python3 -I model/m30_llama3.py
```

An untimed trial of Llama's `R` and request, the same commands with the laptop's other programs open, ran before the
record, to see that the request runs; its figures are not used, and its output is not kept.

## Transcript

The whole output of `scripts/m30-llama3.sh out/m29/tensor-before crates/tensor-host/target/release/tensor`, run once
on the development machine in 5,046 s (21:32 to 22:57, its log's first and last write); it ended with exit code 0.

```

## Machine
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ sysctl -n hw.ncpu
14
$ sysctl -n hw.memsize
25769803776
$ sw_vers -productVersion
15.6.1
$ sysctl -n vm.pagesize
16384
$ uname -srm
Darwin 24.6.0 arm64
$ git rev-parse --short HEAD
a56f953
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/llama3 crates/gemma3 descriptions model/m30_llama3.py scripts/m30-llama3.sh
(no line: these files are those of the commit)
$ sha out/m29/tensor-before crates/tensor-host/target/release/tensor out/gpt2-int.bin out/llama3-1b-int.bin out/gemma3-int.bin descriptions/llama-3.2-1b.txt descriptions/gemma-3-270m.txt tests/requests/gpt2-16x16.txt tests/requests/llama3-1b-16x16.txt tests/requests/gemma3-16x16.txt
c20304a9f568ecb724e1d29ba0ff28a940e981056344ebc7325469a4b8be22c9  out/m29/tensor-before
112388b522d8905891023cbb05fd9accbb37539c1dd6f38977d6ad802a91acd0  crates/tensor-host/target/release/tensor
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
f028c2530e9bf87070bbf712f735f8e43b95c08b9f74c86e6d544aca18ce0906  out/llama3-1b-int.bin
917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df  out/gemma3-int.bin
4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866  descriptions/llama-3.2-1b.txt
fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7  descriptions/gemma-3-270m.txt
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt
7ff614b72348cce2e2e9db9e9f08885ab6ebc71c94726d4a8331d98b42f04d26  tests/requests/llama3-1b-16x16.txt
3d65f7b55f74d7f8af6c03eb249d557670b55e7a6caf038081c7451c27234db7  tests/requests/gemma3-16x16.txt
RESULT free run=start pages_free=448352 pages_inactive=449795 pages_speculative=113001 swap_used="0.00M"

## 1. Each build's guest program of a whole request, and the slice's and the block's programs
RESULT m30_step build=before step=program
$ out/m29/tensor-before model-program
RESULT model_program bytes=937064 sha256=88571c9b50184449a2343a86eea24091c418c3a2037c95b14d956814ea051c27 vkey=0x007f253637661f71c84dd0827bde2c58a41cc76c5ab833c9d40e5b3f4f80b217 setup_s=0.703
RESULT m30_step build=after step=program
$ crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=1605136 sha256=9649134417595960bc97bd7bf4c325bb5b8a55b0fe60ff953bbc9a6d37c53e6c vkey=0x005cf6fa5374db562f76ebf7f6bb3ffdb4a528296a9265ab69ad7e6a99e1ce56 setup_s=0.774
RESULT m30_step build=after step=programs
$ crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9

## 2. GPT-2 124M: R by streaming, saved beside its weights file; then M18's request of 16 + 16 tokens at a piece of 2^22, in memory, three times each, alternating; then each build's guest on its first proof
RESULT m30_step build=after step=gpt2-root
$ crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 log_n=27 columns=8 streamed=yes commit_s=15.404 peak_rss_MB=3763.8 save_s=0.215 saved_bytes=1073742136 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 sizes=12,768,12,6,3072,50257,1024,22528,14
       15.63 real       131.94 user        49.59 sys
          3763765248  maximum resident set size
                   0  swaps
          3232304200  peak memory footprint
RESULT m30_step build=before step=small1
RESULT swapouts run=before-small1 when=before pages=0
$ out/m29/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m30/before-32-1.proof out/m30/before-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.038
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.054
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.044
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.269
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.039
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.837
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.830
RESULT model_phase T=32 piece=22 phase="products" seconds=0.633
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.821
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.393
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=12.793
RESULT model_argument T=32 piece=22 index=0 domains=15 lookups=197 sides=no leaves_used=3121233 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=3 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=5 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=7 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=9 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=11 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=13 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=15 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=17 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=19 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=21 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=23 domains=5 lookups=92 sides=no leaves_used=3244832 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=1 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=0 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=1 lookups=6 sides=yes leaves_used=2278784 log_n=22
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.212 witness_s=1.139 commit_R_s=0.373 proof_s=43.621 request_s=44.760 verify_native_s=0.134 proof_bytes=5252896 peak_rss_MB=7820.0 peak_rss_after_witness_MB=2562.4 peak_rss_after_R_MB=3653.0 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       45.75 real       346.58 user       160.59 sys
          7819952128  maximum resident set size
                   0  swaps
          6287775816  peak memory footprint
RESULT swapouts run=before-small1 when=after pages=0
RESULT m30_step build=after step=small1
RESULT swapouts run=after-small1 when=before pages=0
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m30/after-32-1.proof out/m30/after-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.037
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.063
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.032
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.426
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.035
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.798
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.815
RESULT model_phase T=32 piece=22 phase="products" seconds=0.664
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.782
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.739
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=12.671
RESULT model_argument T=32 piece=22 index=0 domains=15 lookups=197 sides=no leaves_used=3121233 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=3 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=5 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=7 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=9 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=11 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=13 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=15 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=17 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=19 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=21 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=23 domains=5 lookups=92 sides=no leaves_used=3244832 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=1 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=0 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=1 lookups=6 sides=yes leaves_used=2278784 log_n=22
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.207 witness_s=1.134 commit_R_s=0.369 proof_s=43.936 request_s=45.070 verify_native_s=0.133 proof_bytes=5252896 peak_rss_MB=7687.5 peak_rss_after_witness_MB=2426.2 peak_rss_after_R_MB=3516.9 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       46.04 real       353.69 user       159.61 sys
          7687487488  maximum resident set size
                   0  swaps
          6196959232  peak memory footprint
RESULT swapouts run=after-small1 when=after pages=0
RESULT m30_step build=before step=small2
RESULT swapouts run=before-small2 when=before pages=0
$ out/m29/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m30/before-32-2.proof out/m30/before-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.054
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.033
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.646
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.038
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.906
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.898
RESULT model_phase T=32 piece=22 phase="products" seconds=0.660
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.880
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.812
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.143
RESULT model_argument T=32 piece=22 index=0 domains=15 lookups=197 sides=no leaves_used=3121233 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=3 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=5 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=7 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=9 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=11 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=13 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=15 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=17 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=19 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=21 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=23 domains=5 lookups=92 sides=no leaves_used=3244832 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=1 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=0 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=1 lookups=6 sides=yes leaves_used=2278784 log_n=22
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.209 witness_s=1.128 commit_R_s=0.373 proof_s=44.991 request_s=46.119 verify_native_s=0.132 proof_bytes=5252896 peak_rss_MB=7794.3 peak_rss_after_witness_MB=2547.9 peak_rss_after_R_MB=3638.6 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       47.10 real       357.42 user       166.56 sys
          7794262016  maximum resident set size
                   0  swaps
          6318282776  peak memory footprint
RESULT swapouts run=before-small2 when=after pages=0
RESULT m30_step build=after step=small2
RESULT swapouts run=after-small2 when=before pages=0
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m30/after-32-2.proof out/m30/after-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.038
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.067
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.042
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.716
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.053
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.876
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.869
RESULT model_phase T=32 piece=22 phase="products" seconds=0.679
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.877
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.479
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=12.995
RESULT model_argument T=32 piece=22 index=0 domains=15 lookups=197 sides=no leaves_used=3121233 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=3 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=5 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=7 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=9 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=11 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=13 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=15 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=17 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=19 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=21 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=23 domains=5 lookups=92 sides=no leaves_used=3244832 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=1 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=0 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=1 lookups=6 sides=yes leaves_used=2278784 log_n=22
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.211 witness_s=1.151 commit_R_s=0.372 proof_s=44.551 request_s=45.702 verify_native_s=0.132 proof_bytes=5252896 peak_rss_MB=7734.1 peak_rss_after_witness_MB=2421.2 peak_rss_after_R_MB=3511.8 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       46.68 real       356.39 user       163.45 sys
          7734099968  maximum resident set size
                   0  swaps
          6173546472  peak memory footprint
RESULT swapouts run=after-small2 when=after pages=0
RESULT m30_step build=before step=small3
RESULT swapouts run=before-small3 when=before pages=0
$ out/m29/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m30/before-32-3.proof out/m30/before-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.037
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.059
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.053
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.600
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.036
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.829
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.819
RESULT model_phase T=32 piece=22 phase="products" seconds=0.630
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.777
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.744
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=12.965
RESULT model_argument T=32 piece=22 index=0 domains=15 lookups=197 sides=no leaves_used=3121233 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=3 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=5 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=7 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=9 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=11 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=13 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=15 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=17 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=19 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=21 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=23 domains=5 lookups=92 sides=no leaves_used=3244832 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=1 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=0 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=1 lookups=6 sides=yes leaves_used=2278784 log_n=22
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.210 witness_s=1.153 commit_R_s=0.370 proof_s=44.407 request_s=45.560 verify_native_s=0.132 proof_bytes=5252896 peak_rss_MB=7773.6 peak_rss_after_witness_MB=2520.6 peak_rss_after_R_MB=3611.2 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       46.54 real       348.27 user       160.84 sys
          7773569024  maximum resident set size
                   0  swaps
          6269769752  peak memory footprint
RESULT swapouts run=before-small3 when=after pages=0
RESULT m30_step build=after step=small3
RESULT swapouts run=after-small3 when=before pages=0
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m30/after-32-3.proof out/m30/after-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.047
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.091
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.075
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.891
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.077
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.948
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.856
RESULT model_phase T=32 piece=22 phase="products" seconds=0.671
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.840
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.716
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=12.823
RESULT model_argument T=32 piece=22 index=0 domains=15 lookups=197 sides=no leaves_used=3121233 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=3 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=5 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=7 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=9 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=11 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=13 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=15 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=17 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=19 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=21 domains=7 lookups=108 sides=no leaves_used=4064640 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=9 lookups=114 sides=no leaves_used=1678224 log_n=21
RESULT model_argument T=32 piece=22 index=23 domains=5 lookups=92 sides=no leaves_used=3244832 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=1 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=0 lookups=4 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=1 lookups=6 sides=yes leaves_used=2278784 log_n=22
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.211 witness_s=1.217 commit_R_s=0.370 proof_s=44.828 request_s=46.045 verify_native_s=0.132 proof_bytes=5252896 peak_rss_MB=7817.3 peak_rss_after_witness_MB=2521.0 peak_rss_after_R_MB=3611.6 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       47.03 real       354.59 user       159.65 sys
          7817314304  maximum resident set size
                   0  swaps
          6306027568  peak memory footprint
RESULT swapouts run=after-small3 when=after pages=0
$ sha out/m30/before-32-1.proof out/m30/before-32-2.proof out/m30/before-32-3.proof out/m30/after-32-1.proof out/m30/after-32-2.proof out/m30/after-32-3.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m30/before-32-1.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m30/before-32-2.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m30/before-32-3.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m30/after-32-1.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m30/after-32-2.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m30/after-32-3.proof
RESULT m30_step build=before step=guest32
$ out/m29/tensor-before model-guest out/gpt2-int.bin out/m30/before-32-1.claim out/m30/before-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1163 gas=3209 gas_of_stage=3209 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13278990 gas=16726319 gas_of_stage=16723110 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27103014 gas=30665943 gas_of_stage=13939624 poseidon2=24522 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55107428 gas=62432242 gas_of_stage=31766299 poseidon2=46048 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57626973 gas=65245445 gas_of_stage=2813203 poseidon2=49777 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81257602 gas=90796087 gas_of_stage=25550642 poseidon2=49937 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92357754 gas=103610579 gas_of_stage=12814492 poseidon2=121311 sha_compress=426 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=103728337 gas=116884419 gas_of_stage=13273840 poseidon2=192685 sha_compress=1242 public_values_bytes=258 wall_s=1.9
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT m30_step build=after step=guest32
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m30/after-32-1.claim out/m30/after-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13135336 gas=16624912 gas_of_stage=16621701 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=26956437 gas=30564350 gas_of_stage=13939438 poseidon2=24522 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=54924967 gas=62301503 gas_of_stage=31737153 poseidon2=46048 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57444727 gas=65114825 gas_of_stage=2813322 poseidon2=49777 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81075356 gas=90665663 gas_of_stage=25550838 poseidon2=49937 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92175508 gas=103480155 gas_of_stage=12814492 poseidon2=121311 sha_compress=426 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=103546094 gas=116753996 gas_of_stage=13273841 poseidon2=192685 sha_compress=1242 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## 3. Llama 3.2 1B: laid out at each number of positions; R by streaming, saved beside its weights file; its peak memory derived
RESULT m30_step build=after step=llama-sizes
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes
RESULT model_layout T=2 domains=326 products=181 leaves=16243367 largest_domain_leaves=1310720 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=16844640 request_log_n=25 request_columns=2 r_used=1236574451 r_log_n=31 r_columns=74
RESULT model_layout T=4 domains=326 products=181 leaves=32542921 largest_domain_leaves=2621440 arguments_24=2 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=33511213 request_log_n=25 request_columns=2 r_used=1236574451 r_log_n=31 r_columns=74
RESULT model_layout T=8 domains=326 products=181 leaves=65314061 largest_domain_leaves=5242880 arguments_24=5 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=66983623 request_log_n=26 request_columns=4 r_used=1236574451 r_log_n=31 r_columns=74
RESULT model_layout T=16 domains=326 products=181 leaves=131544469 largest_domain_leaves=10485760 arguments_24=9 arguments_26=3 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=134450683 request_log_n=28 request_columns=9 r_used=1236574451 r_log_n=31 r_columns=74
RESULT model_layout T=32 domains=326 products=181 leaves=266757797 largest_domain_leaves=20971520 arguments_24=18 arguments_26=5 arguments_28=1 cut_sumchecks_24=1 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=271473763 request_log_n=29 request_columns=17 r_used=1236574451 r_log_n=31 r_columns=74
RESULT model_layout T=64 domains=326 products=181 leaves=548194501 largest_domain_leaves=41943040 arguments_24=36 arguments_26=9 arguments_28=3 cut_sumchecks_24=18 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=553875763 request_log_n=30 request_columns=34 r_used=1236574451 r_log_n=31 r_columns=74
RESULT model_layout T=128 domains=326 products=181 leaves=1155108101 largest_domain_leaves=83886080 arguments_24=87 arguments_26=19 arguments_28=5 cut_sumchecks_24=36 cut_sumchecks_26=1 cut_sumchecks_28=0 request_used=1152103123 request_log_n=31 request_columns=69 r_used=1236574451 r_log_n=31 r_columns=74
RESULT model_layout T=256 domains=326 products=181 leaves=2545096069 largest_domain_leaves=167772160 arguments_24=187 arguments_26=52 arguments_28=12 cut_sumchecks_24=89 cut_sumchecks_26=18 cut_sumchecks_28=0 request_used=2482251283 request_log_n=32 request_columns=148 r_used=1236574451 r_log_n=31 r_columns=74
RESULT model_layout T=512 domains=326 products=181 leaves=6029715077 largest_domain_leaves=335544320 arguments_24=none arguments_26=103 arguments_28=34 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=5677321363 request_log_n=33 request_columns=339 r_used=1236574451 r_log_n=31 r_columns=74
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525381 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206556563 request_log_n=34 request_columns=847 r_used=1236574451 r_log_n=31 r_columns=74
RESULT m30_step build=after step=llama-root
RESULT free run=llama-root pages_free=488707 pages_inactive=523594 pages_speculative=26226 swap_used="0.00M"
RESULT swapouts run=llama-root when=before pages=0
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-root out/llama3-1b-int.bin
RESULT model_root R=29f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be07 sha256=f028c2530e9bf87070bbf712f735f8e43b95c08b9f74c86e6d544aca18ce0906 file_bytes=1239057356 log_n=31 columns=74 streamed=yes commit_s=92.665 peak_rss_MB=4873.8 save_s=0.299 saved_bytes=1073742136 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866 sizes=16,2048,32,8,64,8192,128256,131072,22528,15,1
       92.98 real       538.54 user       449.82 sys
          4873797632  maximum resident set size
                   0  swaps
          3231829880  peak memory footprint
RESULT swapouts run=llama-root when=after pages=0
$ python3 -I model/m30_llama3.py --derive out/m30/llama3.log
Llama 3.2 1B's peak memory, derived before it is run
   16 + 16 tokens at 2^22, R's values from the mapped file: from Gemma 3 270M's at 2^22 (M29, measured): 10.15 GiB footprint, of which R's values laid out 2.01 GiB, the cells and outputs 1.23 GiB, R's saved tree 1.00 GiB (counted); the rest 5.91 GiB, taken to grow with the cells, 271,473,763 over 151,444,287 (1.793 times)
     derived: 13.8 GiB footprint with the cells in memory; 11.6 GiB with them in mapped files, 15.0 GiB resident with the weights file's and the cells' pages
   512 + 512 tokens at 2^26, its cells mapped: from GPT-2 124M's full request (M28's exit test, measured): the rest 3.69 GiB, taken to grow with the cells, 14,206,556,563 over 3,524,378,227 (4.031 times); one argument's tree 4.00 GiB (counted)
     derived, high: 18.9 GiB footprint, 37.7 GiB resident with the mapped files' pages; its cells' files 106 GiB on the disk
   the machine left 15.4 GiB free, inactive or speculative at the start of the run (measured): the request of 16 + 16 tokens with its cells mapped fits, in memory fits; the full request does NOT fit derived high

## 4. Llama 3.2 1B's request of 16 + 16 tokens at a piece of 2^22, R's values read from the mapped weights file: proved, verified natively, and its guest in SP1's executor
RESULT m30_step build=after step=llama-32-22
RESULT free run=llama-32-22 pages_free=436557 pages_inactive=454940 pages_speculative=94715 swap_used="0.00M"
RESULT swapouts run=llama-32-22 when=before pages=0
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-prove out/llama3-1b-int.bin tests/requests/llama3-1b-16x16.txt 22 out/m30/llama-32-22.proof out/m30/llama-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/llama3" seconds=0.235
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.336
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.988
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=24.881
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=4.005
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=9.098
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=18.496
RESULT model_phase T=32 piece=22 phase="products" seconds=4.910
RESULT model_phase T=32 piece=22 phase="batching" seconds=34.257
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=23.097
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=85.920
RESULT model_argument T=32 piece=22 index=0 domains=14 lookups=131 sides=no leaves_used=3747977 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=5 lookups=76 sides=no leaves_used=2360576 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=3 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=5 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=7 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=9 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=11 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=13 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=15 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=17 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=19 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=21 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=23 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=27 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=28 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=29 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=30 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=31 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=32 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=33 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=34 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=35 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=36 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=37 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=38 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=39 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=40 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=41 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=42 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=43 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=44 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=45 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=46 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=47 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=48 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=49 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=50 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=51 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=52 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=53 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=54 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=55 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=56 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=57 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=58 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=59 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=60 domains=12 lookups=114 sides=no leaves_used=4064584 log_n=22
RESULT model_argument T=32 piece=22 index=61 domains=7 lookups=101 sides=no leaves_used=2830592 log_n=22
RESULT model_argument T=32 piece=22 index=62 domains=1 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=63 domains=0 lookups=16 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=64 domains=4 lookups=71 sides=no leaves_used=2032352 log_n=21
RESULT model_argument T=32 piece=22 index=65 domains=1 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=66 domains=0 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=67 domains=0 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=68 domains=0 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=69 domains=0 lookups=2 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=70 domains=1 lookups=4 sides=yes leaves_used=196896 log_n=18
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=271473763 outputs_elements=19300352 R_values_s=0.000 witness_s=3.561 commit_R_s=2.273 proof_s=204.675 request_s=208.236 verify_native_s=0.168 proof_bytes=6535664 peak_rss_MB=9908.4 peak_rss_after_witness_MB=4354.0 peak_rss_after_R_MB=5629.3 R_from=saved R_values=file description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_sizes T=32 piece=22 domains=326 products=181 arguments=71 cut_sumchecks=36 zero_values=12493 cut_values=760 cut_values_every_input=2408 leaves=266757921 request_used=271473918 request_log_n=29 request_columns=17 r_used=1236574451 r_log_n=31 r_columns=74 log_e=5 exceptions=25 rows_used_range=131071 rows_used_gelu=8186 rows_used_small=41 rows_used_exp=15718
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_llama3=yes R=29f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be07 C=82386519cb9efc55605eaa2d9dfbfa5d0ea40b4392c2e42f2823c75f1c2ec82d claim_bytes=196 claim_sha256=eed7622da62c392837e683eed2276d38354cfafda82ed0164b6d99124322e55c
      212.91 real      1287.79 user       833.54 sys
          9908371456  maximum resident set size
                   0  swaps
          7066541544  peak memory footprint
RESULT swapouts run=llama-32-22 when=after pages=0
RESULT m30_step build=after step=guest-llama-32-22
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-guest out/llama3-1b-int.bin out/m30/llama-32-22.claim out/m30/llama-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=16222935 gas=20456986 gas_of_stage=20453775 poseidon2=15 sha_compress=23 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=47996818 gas=51909025 gas_of_stage=31452039 poseidon2=61276 sha_compress=23 public_values_bytes=0 wall_s=0.8
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=89224441 gas=97846593 gas_of_stage=45937568 poseidon2=95305 sha_compress=23 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=92229856 gas=101179437 gas_of_stage=3332844 poseidon2=100666 sha_compress=23 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=116270490 gas=127328586 gas_of_stage=26149149 poseidon2=100848 sha_compress=23 public_values_bytes=0 wall_s=1.9
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=127849063 gas=141035054 gas_of_stage=13706468 poseidon2=172222 sha_compress=1241 public_values_bytes=0 wall_s=2.2
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=140828487 gas=157719700 gas_of_stage=16684646 poseidon2=243596 sha_compress=5305 public_values_bytes=260 wall_s=2.5
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866 public_values=030000000200000029f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be070c000000696e746c6c616d61332d7631010000001000000000f4010017030000aacd00007308000017010000a233000008020000459a00000b000000430100004c520100843a0000080200001701000039360000c10100001000000035040000c92e000007bc00000b0000004328000017010000120c00000d00000042020000f81b00003e02000060040000921c000037010000dd2700000b00000082386519cb9efc55605eaa2d9dfbfa5d0ea40b4392c2e42f2823c75f1c2ec82d4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866

## 5. Llama 3.2 1B's tamper cases at a piece of 2^22, natively and in the guest
RESULT m30_step build=after step=llama-tamper
RESULT free run=llama-tamper pages_free=526028 pages_inactive=467109 pages_speculative=5314 swap_used="0.00M"
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-tamper out/llama3-1b-int.bin tests/requests/llama3-1b-16x16.txt 22
RESULT model_tamper made=53 cases_s=3972.8 R_values=file
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:497:5" message="proof reader: the proof's version is not 6" expected="proof reader: the proof's version is not 6" native="proof reader: the proof's version is not 6" gas=62422 witness="" change="the proof's version is 5, that of M19 to M27"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:500:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=62433 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=62505 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:298:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=21953430 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:502:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=62671 witness="" change="202 queries"
RESULT model_tamper case=6 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:123:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=23893285 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=7 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:137:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=23894463 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=8 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=23895039 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=9 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:137:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=23901290 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=10 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:333:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=49231599 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=11 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:333:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=51911691 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=12 name="zero round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=96896444 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=13 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:399:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=97177997 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=14 name="cut round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=55639035 witness="" change="a round of a cut domain's sumcheck at a further argument's point (mlp) + 1"
RESULT model_tamper case=15 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:399:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=55746993 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (mlp) + 1"
RESULT model_tamper case=16 name="product round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=100981181 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=17 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:430:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=101008892 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=18 name="batch round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=111472427 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=19 name="row" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=127389996 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=20 name="R's path" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=141151809 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=21 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=157718271 witness="" change="a word after the proof"
RESULT model_tamper case=22 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=157717653 witness="" change="the proof's last word removed"
RESULT model_tamper case=23 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=23895039 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=24 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:493:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=60563 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=25 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:493:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=60653 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=26 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:493:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=62213 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=27 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:511:25" message="the claim: the semantics identifier is not intllama3-v1" expected="the claim: the semantics identifier is not intllama3-v1" native="the claim: the semantics identifier is not intllama3-v1" gas=62803 witness="" change="the semantics identifier intllama3-v2"
RESULT model_tamper case=28 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:511:25" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=63699 witness="" change="the request twice in one claim"
RESULT model_tamper case=29 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:511:25" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=62942 witness="" change="the prompt's first token removed"
RESULT model_tamper case=30 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:511:25" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=62842 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=31 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=23895039 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=32 name="description" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=23895067 witness="" change="the model's name in the description with a letter more"
RESULT model_tamper case=33 name="described sizes" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=22223153 witness="" change="a layer fewer in the description (one more for a model of one)"
RESULT model_tamper case=34 name="unbuilt operation" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:491:86" message="the description: this program does not prove LayerNorm" expected="the description: this program does not prove LayerNorm" native="the description: this program does not prove LayerNorm" gas=49383 witness="" change="LayerNorm for RMSNorm in the description"
RESULT model_tamper case=35 name="embedding" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=52103386 witness="relation 1 of embed is not zero at index 0; relation 0 of n1 is not zero at index 0; relation 3 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=36 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=98008275 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=37 name="RMSNorm" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=52394139 witness="relation 5 of n1 is not zero at index 2" change="the first RMSNorm's output of block 0 + 1 at index 2"
RESULT model_tamper case=38 name="norm's shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:311:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48091638 witness="relation 3 of n1 rows is not zero at index 0; relation 3 of n1 is not zero at index 0; relation 3 of n1 is not zero at index 1; relation 3 of n1 is not zero at index 2; lookup 11 of n1 at index 2: 109 is not below 2^6; relation 3 of n1 is not zero at index 3; relation 3 of n1 is not zero at index 4; relation 3 of n1 is not zero at index 5" change="the shift of row 0 of block 0's first RMSNorm's Quantise 9 -> 10, its row of the small table and its limit following it"
RESULT model_tamper case=39 name="query" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=52573486 witness="relation 2 of q is not zero at index 0; relation 0 of q rot is not zero at index 0" change="block 0's query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=40 name="rotation" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=52704076 witness="relation 2 of q rot is not zero at index 0" change="block 0's rotated query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=41 name="weight" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53181544 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=42 name="later" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53181545 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=43 name="product output" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=98176047 witness="" change="the values' product of block 0 (SPEC-0005's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=44 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:311:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48091638 witness="lookup 2 of v at index 0: 70220 is not below 2^16" change="a cell of block 0's values' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=45 name="residual" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53655791 witness="relation 1 of r1 is not zero at index 0; relation 0 of n3 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=46 name="gated" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=54179046 witness="relation 12 of mlp is not zero at index 300" change="the gated MLP's output of block 0 + 1 at index 300"
RESULT model_tamper case=47 name="gate's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:311:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48091638 witness="relation 9 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (16368, 18446744069414583814) is not a row of Gelu" change="GELU's value of the gate + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=48 name="last block" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=96449656 witness="relation 1 of r2 is not zero at index 0" change="the residual after block 15's MLP + 1 at its first element"
RESULT model_tamper case=49 name="logit" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=96896433 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=50 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:311:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48091638 witness="lookup 9 of logits at index 1966091: 281474976645110 is not below 2^16; lookup 9 of logits at index 1966093: 281474976645112 is not below 2^16; lookup 9 of logits at index 1966105: 281474976645117 is not below 2^16; lookup 9 of logits at index 1966106: 281474976645114 is not below 2^16; lookup 9 of logits at index 1966278: 281474976645119 is not below 2^16; lookup 9 of logits at index 1966344: 281474976645117 is not below 2^16; lookup 9 of logits at index 1966359: 281474976645118 is not below 2^16; lookup 9 of logits at index 1966384: 281474976645113 is not below 2^16" change="the last reply token 11 -> 12 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=51 name="GELU" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=141234979 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=52 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:311:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48091638 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=53 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:311:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48091638 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper made=53 refused=53

## 6. Gemma 3 270M's request of 16 + 16 tokens at 2^22, R's values read from the mapped weights file and laid out in memory: one proof
RESULT m30_step build=after step=gemma-32-22-file
RESULT free run=gemma-32-22-file pages_free=555548 pages_inactive=465151 pages_speculative=21502 swap_used="0.00M"
RESULT swapouts run=gemma-32-22-file when=before pages=0
$ R_VALUES=file DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-prove out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22 out/m30/gemma-32-22-file.proof out/m30/gemma-32-22-file.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/gemma3" seconds=0.060
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.206
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.218
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.003
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=17.225
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=2.977
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=5.895
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=13.232
RESULT model_phase T=32 piece=22 phase="products" seconds=1.975
RESULT model_phase T=32 piece=22 phase="batching" seconds=10.176
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=15.497
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=23.477
RESULT model_argument T=32 piece=22 index=0 domains=22 lookups=335 sides=no leaves_used=4031434 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=3 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=5 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=7 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=9 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=11 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=13 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=15 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=17 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=19 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=21 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=23 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=27 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=28 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=29 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=30 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=31 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=32 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=33 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=34 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=35 domains=6 lookups=151 sides=no leaves_used=3573344 log_n=22
RESULT model_argument T=32 piece=22 index=36 domains=1 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=37 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=38 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=39 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=40 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=41 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=42 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=43 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=44 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=45 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=46 domains=1 lookups=4 sides=yes leaves_used=180992 log_n=18
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=151444287 outputs_elements=14295040 R_values_s=0.000 witness_s=2.489 commit_R_s=0.691 proof_s=90.463 request_s=92.952 verify_native_s=0.166 proof_bytes=6173936 peak_rss_MB=7822.8 peak_rss_after_witness_MB=2319.6 peak_rss_after_R_MB=3586.7 R_from=saved R_values=file description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_sizes T=32 piece=22 domains=438 products=203 arguments=47 cut_sumchecks=9 zero_values=21947 cut_values=18 cut_values_every_input=216 leaves=168236227 request_used=151444922 request_log_n=28 request_columns=10 r_used=269311811 r_log_n=29 r_columns=17 log_e=7 exceptions=65 rows_used_range=131071 rows_used_gelu=8213 rows_used_small=59 rows_used_exp=10295
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_gemma3=yes R=55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24 C=b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24 claim_bytes=196 claim_sha256=c3610c2cdbe62807fa0c1bc3f73c0a1ea55a60857c76317e3cd952241b1a124b
       94.72 real       639.03 user       367.47 sys
          7822819328  maximum resident set size
                   0  swaps
          6006249568  peak memory footprint
RESULT swapouts run=gemma-32-22-file when=after pages=0
RESULT m30_step build=after step=gemma-32-22-memory
RESULT free run=gemma-32-22-memory pages_free=473340 pages_inactive=532318 pages_speculative=25720 swap_used="0.00M"
RESULT swapouts run=gemma-32-22-memory when=before pages=0
$ R_VALUES=memory DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-prove out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22 out/m30/gemma-32-22-memory.proof out/m30/gemma-32-22-memory.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/gemma3" seconds=0.064
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.206
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.250
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.003
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=17.175
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=3.055
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=6.026
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=13.353
RESULT model_phase T=32 piece=22 phase="products" seconds=1.307
RESULT model_phase T=32 piece=22 phase="batching" seconds=9.488
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=15.369
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=23.143
RESULT model_argument T=32 piece=22 index=0 domains=22 lookups=335 sides=no leaves_used=4031434 log_n=22
RESULT model_argument T=32 piece=22 index=1 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=2 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=3 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=4 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=5 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=6 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=7 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=8 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=9 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=10 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=11 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=12 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=13 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=14 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=15 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=16 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=17 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=18 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=19 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=20 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=21 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=22 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=23 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=24 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=25 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=26 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=27 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=28 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=29 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=30 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=31 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=32 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=33 domains=6 lookups=151 sides=no leaves_used=3868800 log_n=22
RESULT model_argument T=32 piece=22 index=34 domains=18 lookups=272 sides=no leaves_used=3112841 log_n=22
RESULT model_argument T=32 piece=22 index=35 domains=6 lookups=151 sides=no leaves_used=3573344 log_n=22
RESULT model_argument T=32 piece=22 index=36 domains=1 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=37 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=38 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=39 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=40 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=41 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=42 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=43 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=44 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=45 domains=0 lookups=1 sides=no leaves_used=4194304 log_n=22
RESULT model_argument T=32 piece=22 index=46 domains=1 lookups=4 sides=yes leaves_used=180992 log_n=18
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=151444287 outputs_elements=14295040 R_values_s=0.480 witness_s=2.525 commit_R_s=0.615 proof_s=88.927 request_s=91.452 verify_native_s=0.165 proof_bytes=6173936 peak_rss_MB=12244.6 peak_rss_after_witness_MB=8167.8 peak_rss_after_R_MB=8324.7 R_from=saved R_values=memory description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_sizes T=32 piece=22 domains=438 products=203 arguments=47 cut_sumchecks=9 zero_values=21947 cut_values=18 cut_values_every_input=216 leaves=168236227 request_used=151444922 request_log_n=28 request_columns=10 r_used=269311811 r_log_n=29 r_columns=17 log_e=7 exceptions=65 rows_used_range=131071 rows_used_gelu=8213 rows_used_small=59 rows_used_exp=10295
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_gemma3=yes R=55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24 C=b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24 claim_bytes=196 claim_sha256=c3610c2cdbe62807fa0c1bc3f73c0a1ea55a60857c76317e3cd952241b1a124b
       93.29 real       623.10 user       365.52 sys
         12244582400  maximum resident set size
                   0  swaps
         10365740176  peak memory footprint
RESULT swapouts run=gemma-32-22-memory when=after pages=0
$ sha out/m30/gemma-32-22-file.proof out/m30/gemma-32-22-memory.proof
fd21823f3464bdfc03cf79f98e0252e382ed3e9117fb21bf4aaf57c02d17dba6  out/m30/gemma-32-22-file.proof
fd21823f3464bdfc03cf79f98e0252e382ed3e9117fb21bf4aaf57c02d17dba6  out/m30/gemma-32-22-memory.proof

## The derived figures
$ python3 -I model/m30_llama3.py out/m30/llama3.log
M30: Llama 3.2 1B through build B's general prover, and GPT-2 124M against the build before (out/m30/llama3.log)
== 1. the guest programs (measured)
   whole request, before (M28's): 937,064 bytes, SHA-256 88571c9b…, key 0x007f2536…; SP1's set-up 0.703 s
   whole request, after (program.txt): 1,605,136 bytes, SHA-256 9649134417595960bc97bd7bf4c325bb5b8a55b0fe60ff953bbc9a6d37c53e6c, key 0x005cf6fa5374db562f76ebf7f6bb3ffdb4a528296a9265ab69ad7e6a99e1ce56; SP1's set-up 0.774 s on the laptop
   the slice's be8ee448… and the block's a7a751ce…: as M15's and M17's records have them
== 2. GPT-2 124M against the build before (measured; the ratios derived)
   R by streaming: 96361072…, M19's; 15.40 s
   before: 16 + 16 tokens at 2^22, request_s 44.760, 46.119, 45.560 s; peak footprint 5.88 GiB
   after : 16 + 16 tokens at 2^22, request_s 45.070, 45.702, 46.045 s; peak footprint 5.87 GiB
   the six proofs: one file, SHA-256 8176da6adc362718…, 5,252,896 bytes; C 8972b75e…; no swap-out during a request
   time, 16 + 16 tokens (median of 3): 45.560 s before, 45.702 s after: 1.0031
   gas, 16 + 16 tokens, SP1's report: 116,884,419 PGU before, 116,753,996 PGU after: 0.9989
   gas, 16 + 16 tokens, with the input rows: 124,173,749 PGU before, 124,043,326 PGU after: 0.9989
   the stop rule is met: GPT-2 124M stays within 5 % of M28
== 3. Llama 3.2 1B (measured; the gas with the input rows derived)
   laid out at 32 positions: 326 domains, 181 products, the request's cells 271,473,763 (2^29, 17 columns), R 1,236,574,451 (2^31, 74 columns); lookup arguments at 2^24, 2^26, 2^28: 18, 5, 1
   laid out at 1,024 positions: 326 domains, 181 products, the request's cells 14,206,556,563 (2^34, 847 columns), R 1,236,574,451 (2^31, 74 columns); lookup arguments at 2^24, 2^26, 2^28: none, 267, 84
   R by streaming: 29f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be07: 1,239,057,356 bytes of weights, 2^31 in 74 columns, committed in 92.67 s (92.98 s the command); peak 4.54 GiB resident, 3.01 GiB footprint; saved, 1,073,742,136 bytes
   16 + 16 tokens at 2^22, R's values from the mapped file: request_s 208.236 s (the witness 3.561 s, the proof 204.675 s; R read back in 2.27 s), verified natively in 0.168 s; the proof 6,535,664 bytes; peak 6.58 GiB footprint, 9.23 GiB resident; C 82386519…
   the guest on it (lookup arguments in the form of one tree an argument, a piece of 2^22), stage by stage, exit code 0, public values the claim, C and the description's SHA-256:
     read                             3,211 PGU          1,166 cycles
     claim                       20,453,775 PGU     16,222,935 cycles
     lookup arguments            31,452,039 PGU     47,996,818 cycles
     zero-checks                 45,937,568 PGU     89,224,441 cycles
     products                     3,332,844 PGU     92,229,856 cycles
     batching                    26,149,149 PGU    116,270,490 cycles
     opening of the request      13,706,468 PGU    127,849,063 cycles
     opening of R                16,684,646 PGU    140,828,487 cycles
     every stage, reported 157,719,700 PGU; with the input rows 166,789,071 PGU (derived)
   the tamper cases at 2^22, R's values from the mapped file: 53 made in 3972.8 s, 53 refused, natively and in the guest, each with exit code 1 (a refused case shows that this change was refused, and nothing about changes that were not tried)
== 4. R's values from the mapped file against R laid out in memory, on Gemma 3 270M (measured)
   file  : 16 + 16 tokens at 2^22, request_s 92.952 s; peak 5.59 GiB footprint, 7.29 GiB resident
   memory: 16 + 16 tokens at 2^22, request_s 91.452 s; peak 9.65 GiB footprint, 11.40 GiB resident
   the two proofs: one file, SHA-256 fd21823f3464bdfc…
Llama 3.2 1B's peak memory, derived before it is run
   16 + 16 tokens at 2^22, R's values from the mapped file: from Gemma 3 270M's at 2^22 (M29, measured): 10.15 GiB footprint, of which R's values laid out 2.01 GiB, the cells and outputs 1.23 GiB, R's saved tree 1.00 GiB (counted); the rest 5.91 GiB, taken to grow with the cells, 271,473,763 over 151,444,287 (1.793 times)
     derived: 13.8 GiB footprint with the cells in memory; 11.6 GiB with them in mapped files, 15.0 GiB resident with the weights file's and the cells' pages
   512 + 512 tokens at 2^26, its cells mapped: from GPT-2 124M's full request (M28's exit test, measured): the rest 3.69 GiB, taken to grow with the cells, 14,206,556,563 over 3,524,378,227 (4.031 times); one argument's tree 4.00 GiB (counted)
     derived, high: 18.9 GiB footprint, 37.7 GiB resident with the mapped files' pages; its cells' files 106 GiB on the disk
   the same from the 1B's request of 16 + 16 tokens at 2^22 (measured above): 6.58 GiB footprint, less its cells and outputs in memory 2.17 GiB and one argument's tree 0.25 GiB (counted): the rest 4.16 GiB, taken not to grow with the cells
     derived, low: 8.2 GiB footprint with one argument's tree at 2^26
   the machine left 15.4 GiB free, inactive or speculative at the start of the run (measured): the request of 16 + 16 tokens with its cells mapped fits, in memory fits; the full request does NOT fit derived high, fits derived low

wall time of this script: 5046 s
```

## The figures

The output of `python3 -I model/m30_llama3.py` on this record, at the commit that recorded it.

```
M30: Llama 3.2 1B through build B's general prover, and GPT-2 124M against the build before (research/runs/M30-llama3.md)
== 1. the guest programs (measured)
   whole request, before (M28's): 937,064 bytes, SHA-256 88571c9b…, key 0x007f2536…; SP1's set-up 0.703 s
   whole request, after (M30's exit test's): 1,605,136 bytes, SHA-256 9649134417595960bc97bd7bf4c325bb5b8a55b0fe60ff953bbc9a6d37c53e6c, key 0x005cf6fa5374db562f76ebf7f6bb3ffdb4a528296a9265ab69ad7e6a99e1ce56; SP1's set-up 0.774 s on the laptop
   the slice's be8ee448… and the block's a7a751ce…: as M15's and M17's records have them
== 2. GPT-2 124M against the build before (measured; the ratios derived)
   R by streaming: 96361072…, M19's; 15.40 s
   before: 16 + 16 tokens at 2^22, request_s 44.760, 46.119, 45.560 s; peak footprint 5.88 GiB
   after : 16 + 16 tokens at 2^22, request_s 45.070, 45.702, 46.045 s; peak footprint 5.87 GiB
   the six proofs: one file, SHA-256 8176da6adc362718…, 5,252,896 bytes; C 8972b75e…; no swap-out during a request
   time, 16 + 16 tokens (median of 3): 45.560 s before, 45.702 s after: 1.0031
   gas, 16 + 16 tokens, SP1's report: 116,884,419 PGU before, 116,753,996 PGU after: 0.9989
   gas, 16 + 16 tokens, with the input rows: 124,173,749 PGU before, 124,043,326 PGU after: 0.9989
   the stop rule is met: GPT-2 124M stays within 5 % of M28
== 3. Llama 3.2 1B (measured; the gas with the input rows derived)
   laid out at 32 positions: 326 domains, 181 products, the request's cells 271,473,763 (2^29, 17 columns), R 1,236,574,451 (2^31, 74 columns); lookup arguments at 2^24, 2^26, 2^28: 18, 5, 1
   laid out at 1,024 positions: 326 domains, 181 products, the request's cells 14,206,556,563 (2^34, 847 columns), R 1,236,574,451 (2^31, 74 columns); lookup arguments at 2^24, 2^26, 2^28: none, 267, 84
   R by streaming: 29f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be07: 1,239,057,356 bytes of weights, 2^31 in 74 columns, committed in 92.67 s (92.98 s the command); peak 4.54 GiB resident, 3.01 GiB footprint; saved, 1,073,742,136 bytes
   16 + 16 tokens at 2^22, R's values from the mapped file: request_s 208.236 s (the witness 3.561 s, the proof 204.675 s; R read back in 2.27 s), verified natively in 0.168 s; the proof 6,535,664 bytes; peak 6.58 GiB footprint, 9.23 GiB resident; C 82386519…
   the guest on it (lookup arguments in the form of one tree an argument, a piece of 2^22), stage by stage, exit code 0, public values the claim, C and the description's SHA-256:
     read                             3,211 PGU          1,166 cycles
     claim                       20,453,775 PGU     16,222,935 cycles
     lookup arguments            31,452,039 PGU     47,996,818 cycles
     zero-checks                 45,937,568 PGU     89,224,441 cycles
     products                     3,332,844 PGU     92,229,856 cycles
     batching                    26,149,149 PGU    116,270,490 cycles
     opening of the request      13,706,468 PGU    127,849,063 cycles
     opening of R                16,684,646 PGU    140,828,487 cycles
     every stage, reported 157,719,700 PGU; with the input rows 166,789,071 PGU (derived)
   the tamper cases at 2^22, R's values from the mapped file: 53 made in 3972.8 s, 53 refused, natively and in the guest, each with exit code 1 (a refused case shows that this change was refused, and nothing about changes that were not tried)
== 4. R's values from the mapped file against R laid out in memory, on Gemma 3 270M (measured)
   file  : 16 + 16 tokens at 2^22, request_s 92.952 s; peak 5.59 GiB footprint, 7.29 GiB resident
   memory: 16 + 16 tokens at 2^22, request_s 91.452 s; peak 9.65 GiB footprint, 11.40 GiB resident
   the two proofs: one file, SHA-256 fd21823f3464bdfc…
   laid out less from the file: 4.06 GiB of footprint; R's values laid out at their padded size, 2^29 of 8 bytes: 4.00 GiB (derived)
   Llama 3.2 1B's request less Gemma 3 270M's, both with R's values from the file: 0.99 GiB of footprint; their cells and the products' outputs in memory, 8 bytes each: 0.93 GiB (derived)
Llama 3.2 1B's peak memory, derived before it is run
   16 + 16 tokens at 2^22, R's values from the mapped file: from Gemma 3 270M's at 2^22 (M29, measured): 10.15 GiB footprint, of which R's values laid out 2.01 GiB, the cells and outputs 1.23 GiB, R's saved tree 1.00 GiB (counted); the rest 5.91 GiB, taken to grow with the cells, 271,473,763 over 151,444,287 (1.793 times)
     derived: 13.8 GiB footprint with the cells in memory; 11.6 GiB with them in mapped files, 15.0 GiB resident with the weights file's and the cells' pages
   512 + 512 tokens at 2^26, its cells mapped: from GPT-2 124M's full request (M28's exit test, measured): the rest 3.69 GiB, taken to grow with the cells, 14,206,556,563 over 3,524,378,227 (4.031 times); one argument's tree 4.00 GiB (counted)
     derived, high: 18.9 GiB footprint, 37.7 GiB resident with the mapped files' pages; its cells' files 106 GiB on the disk
   the same from the 1B's request of 16 + 16 tokens at 2^22 (measured above): 6.58 GiB footprint, less its cells and outputs in memory 2.17 GiB and one argument's tree 0.25 GiB (counted): the rest 4.16 GiB, taken not to grow with the cells
     derived, low: 8.2 GiB footprint with one argument's tree at 2^26
   the machine left 15.4 GiB free, inactive or speculative at the start of the run (measured): the request of 16 + 16 tokens with its cells mapped fits, in memory fits; the full request does NOT fit derived high, fits derived low
```
