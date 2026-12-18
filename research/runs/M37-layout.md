# Record of milestone M37: the request laid out block by block, and RMSNorm's quotient held by form

**State, 18 Dec 2026: done on the laptop. Nothing was run on a card.** Milestone M37 serves items 4b and 4d of
stage 4 ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md)). It records build B's guest program of a whole request
again with two changes ([`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md), sections 1 and 18):
RMSNorm's second quotient held below its form's bound, 2^52 in Gemma 3's form and 2^48 in Llama 3's, and GPT-2's
width below 2^13 (commit `ba88b62`); and the request's columns laid out block by block, with the exceptions and the
counts of the tables' rows last (`crates/tensor/model/src/layout.rs`). This record runs the three builds side by
side: the layouts of the four descriptions; GPT-2 124M's request of 16 + 16 tokens three times with each build, the
builds taking turns; Gemma 3 270M's and Llama 3.2 1B's requests once with each build; each verified natively and in
SP1's executor; and the two rotated models' tamper cases with M37's build. The exit test of the whole request with
the new program is [`M37-general.md`](M37-general.md).

0 GPU-hours. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements, each with Meta's acceptable use policy; `scripts/m30-setup.sh` downloads them from Meta's repositories,
and whoever runs that script is bound by them. The run read the integer weights files `out/gemma3-int.bin` and
`out/llama3-1b-int.bin`, which those scripts make. Llama 3.1 8B's description alone was read, for its layout; its
weights were not.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure, and no parameter is claimed to give any level of security. **A refused tamper case shows that
this change was refused, and nothing about changes that were not tried.** The gas is of SP1's executor: it is no
proving time. The CPU prover's times predict no GPU, and nothing here compares the speed of two systems: the three
builds are this repository's, on one machine, in one run.

Every number below is graded:
- **measured**, with its command in the transcript below;
- **derived** by `model/m37_layout.py` from the RESULT lines of this record (the medians, the changes, the gas with
  the input rows), or by `tensor model-sizes` from a description (the layouts: no request is run for them);
- **projected**: the gas the layout's added columns would cost at the rate a column of the request's opening cost in
  M33's exit test (`model/m37_layout.py`, section 3).

Words used below. **Before** is the build of commit `580aee0`, `main` before M37, whose guest is the program M33
recorded (the one M34's proof, the asset of `v0.2.0`, is of); **G1** is the build of commit `ba88b62`, RMSNorm's
quotient held by form alone, never recorded; **after** is this milestone's build, whose guest is the program
`crates/tensor-model-verifier/program.txt` records. **A column** of the request's commitment holds 2^24 cells, or,
in a request of fewer cells, the power of two that holds them all; **a part** is the embedding's columns, one block's,
the head's, or the last part's, which holds the exceptions and the counts of the tables' rows; **n** is the bits of
the request's vector, those of a column's height and of the number of columns. **`request_s`** is the CPU prover's
time of a request: its witness and its proof, without `R`, which each request reads back from the file `tensor
model-root` saved. **Prover gas** (PGU) is SP1's estimate of the work its prover has for a run of the guest, from
SP1's executor with gas estimation on; **with the input rows** adds the rows SP1's report leaves out for the bytes
the guest reads (`model/m19_full.py`). **The piece** is the largest number of lookups one argument holds.

## What was found

**Laid out block by block, the request takes 6 to 18 more columns at 512 + 512 tokens, with the same n; the guest's
gas rises by less than 1 % at 16 + 16 tokens, more than projected; and a short request takes longer to prove.**

The request's layout, before and after, from each model's description (`tensor model-sizes`; one row of exceptions;
derived, no request run):

| The request's columns of 2^24 cells, and n | Blocks; parts after | 16 + 16 tokens, before | After | 512 + 512 tokens, before | After |
|---|---|---|---|---|---|
| GPT-2 124M | 12; 15 | 4, n = 26 | 15, n = 28 | 211, n = 32 | 222, n = 32 |
| Gemma 3 270M | 18; 21 | 10, n = 28 | 23, n = 29 | 335, n = 33 | 353, n = 33 |
| Llama 3.2 1B | 16; 19 | 17, n = 29 | 20, n = 29 | 847, n = 34 | 860, n = 34 |
| Llama 3.1 8B | 32; 35 | 56, n = 30 | 68, n = 31 | 2,440, n = 36 | 2,446, n = 36 |

- **Every other count of the statement is before's**, for the four descriptions at 2 to 1,024 positions: the domains,
  the products, the leaves, the arguments and the cut domains' sumchecks at each piece, the request's elements, and
  `R`'s elements, n and columns (derived; `model/m37_layout.py` checks each). G1's layout was not run: G1 changes no
  line of the layout's code, and after's counts, which include G1's change, are before's.
- **At 512 + 512 tokens**, at each number of exceptions a proof may name, 2^0 to 2^20, after's n and height are
  those of the census of [`../soundness-terms-build-b.md`](../soundness-terms-build-b.md) (section 10), and its
  columns those of its census at M37's code (section 12): 222, 353 and 860 columns at every number (derived). The
  soundness terms read the request's layout through n and the height alone.
- **A part takes whole columns.** At 512 + 512 tokens the layout adds fewer columns than the request has parts. At
  16 + 16 tokens each part's cells fill less than a column: GPT-2 124M's 15 parts take 15 columns, where the
  request's cells took 4.

GPT-2 124M's request of 16 + 16 tokens (M18's) at a piece of 2^22, three times with each build, the builds in turn,
no swap-out during any of the nine; each accepted on M19's `R` with its reply and `crates/model`'s outputs:

| GPT-2 124M, 16 + 16 tokens at 2^22 | Before | G1 | After | Grade |
|---|---|---|---|---|
| `request_s`, three runs | 47.154, 53.235, 49.187 s | 47.225, 52.563, 48.695 s | 75.289, 77.177, 75.718 s | measured |
| Their median | 49.187 s | 48.695 s | 75.718 s | derived |
| The medians of three of the prover's phases: the request's commitment; the batching; the request's opening | 11.339; 4.035; 9.477 s | 11.102; 4.002; 9.486 s | 24.136; 5.523; 21.973 s | derived |
| The proof, the three of a build one file, verified natively | 5,252,920 bytes, the file of M33's run ([`M33-fix.md`](M33-fix.md)) | the same file, with the same `C` | 5,288,744 bytes, another file, with another `C` | measured |
| The guest on it, SP1's report | 117,154,829 PGU | 117,154,773 PGU | 118,307,446 PGU | measured |
| The guest with the input rows | 124,444,192 PGU | 124,444,136 PGU | 125,646,513 PGU | derived |

Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens at 2^22, once with each build, no swap-out during any of
the six; each accepted on the `R` of its record (M29's, M30's), `R` read from its saved file, its reply the request
file's and its outputs `crates/gemma3`'s or `crates/llama3`'s, verified natively, and the guest on it accepted stage
after stage, exit code 0, its public values the claim, `C` and the description's SHA-256:

| 16 + 16 tokens at 2^22, one run each | Before | G1 | After | Grade |
|---|---|---|---|---|
| Gemma 3 270M: `request_s` | 95.437 s | 94.069 s | 125.105 s | measured |
| Its proof | 6,173,960 bytes | the same file | 6,216,232 bytes, another file | measured |
| The guest, SP1's report (with the input rows) | 198,418,069 PGU (206,985,676) | 198,420,170 PGU (206,987,777) | 199,786,380 PGU (208,412,636) | measured (derived) |
| Llama 3.2 1B: `request_s` | 214.753 s | 217.835 s | 224.728 s | measured |
| Its proof | 6,535,688 bytes | 6,535,688 bytes, another file | 6,545,432 bytes, another file | measured |
| The guest, SP1's report (with the input rows) | 158,703,173 PGU (167,772,577) | 158,703,519 PGU (167,772,923) | 158,969,287 PGU (168,052,211) | measured (derived) |

The layout's gas, against its projection: the guest's gas a column of the request's opening in M33's exit test,
53,502 PGU (GPT-2 124M's stage "opening of the request", 12,801,327 PGU at 4 columns and 23,876,159 at 211; derived),
times the columns the layout adds:

| The guest's gas, after less G1, SP1's report | GPT-2 124M | Gemma 3 270M | Llama 3.2 1B | Grade |
|---|---|---|---|---|
| 16 + 16 tokens: the columns added | 11 | 13 | 3 | derived |
| The change | +1,152,673 PGU (+0.98 %) | +1,366,210 PGU (+0.69 %) | +265,768 PGU (+0.17 %) | derived |
| Of it, the request's opening; the batching | +933,891; +216,236 | +869,537; +488,196 | +45,010; +214,075 | derived |
| Projected for the columns added | +588,518 | +695,521 | +160,505 | projected |
| 512 + 512 tokens: the columns added; projected | 11; +0.59 M | 18; +0.96 M | 13; +0.70 M | derived; projected |
| 512 + 512 tokens, M37's exit test less M33's, one run each ([`M37-general.md`](M37-general.md)) | +783,798 PGU (+0.33 %): the request's opening +471,910, the batching +309,451 | not run | not run | derived |

- **The projection fell short** where it was measured: it priced the request's opening at M33's rate and nothing
  else. The batching's part grew too. The verifier makes the factors of each segment's offset over the bits it
  shares with the offset before it (`eq_high`, `crates/tensor/verify/src/tables.rs`); a part that starts on a column
  of its own puts its longest segment after the shortest segment of the part before, and consecutive offsets share
  fewer bits. At 16 + 16 tokens the opening's part alone was above the projection for GPT-2 124M and Gemma 3 270M and
  below it for Llama 3.2 1B.
- **G1's gas**: G1 less before is −56 PGU for GPT-2 124M, +2,101 for Gemma 3 270M and +346 for Llama 3.2 1B (derived).
  G1's proofs of GPT-2 124M's and Gemma 3 270M's requests are before's files, byte for byte; Llama 3.2 1B's is
  another, its RMSNorm's quotient held below 2^48.
- **The time.** With after, GPT-2 124M's request of 16 + 16 tokens took 75.718 s where it took 48.695 s with G1
  (medians of three): the request's commitment took 24.136 s where it took 11.102 s, and its opening 21.973 s where
  9.486 s, over 15 columns where 4. Gemma 3 270M's took 125.105 s where 94.069 s, over 23 columns where 10; Llama
  3.2 1B's 224.728 s where 217.835 s, over 20 where 17 (one run each). At 512 + 512 tokens the exit tests measured
  2,087.838 s with M37's program and 2,037.425 s with M33's, one run each, days apart, the control 20.069 s and
  21.640 s ([`M37-general.md`](M37-general.md), [`M33-general.md`](M33-general.md)).
- **The programs** (measured): before's is M33's (1,609,104 bytes, SHA-256 `cfcd7e44…6052`, key
  `0x0010a84d…f3d3`), after's the one `program.txt` records (1,622,640 bytes, `c3bb3e47…2325`, key
  `0x00b544c0…941a`), G1's a third (1,609,224 bytes, `e3ffd003…b03e`), never recorded; the slice's and the block's
  programs are as M15's and M17's records have them.
- **The tamper cases** with after, at 2^22, natively and in the guest, each with exit code 1, no public values, and
  its message and file word for word: 59 of Gemma 3 270M's 60 cases made and refused, in 2,841.9 s: every case but the
  window's, which a request shorter than the window lacks; and Llama 3.2 1B's 58, made and refused in 4,780.1 s
  (measured). The new case, a column of the wrong part (the first column of block 1's `n1 rows` laid in block 0's
  part, and block 0's in block 1's), was refused in both by the request's batching, `model/src/verify.rs:280`:
  "batching of the request: the claims do not match the committed value"; G1's case, RMSNorm's second quotient, in
  both by the lookup argument, `model/src/verify.rs:319`. A refused case shows that this change was refused, and
  nothing about changes that were not tried. GPT-2 124M's 54 cases are run by the exit test
  ([`M37-general.md`](M37-general.md)).

## What was not measured, and what is left open

- **No proof of M37's program on a card, and no SP1 proof.** The guest ran in SP1's executor with gas estimation on.
  A full request with M37's program on a card needs a GPU: a stated cost in GPU-hours and the maintainer's decision.
  M34's proof is of M33's program, which the verifier of `main` now refuses as another program's; it verifies at the
  tag `v0.2.0` ([`M37-general.md`](M37-general.md)).
- **The memory the layout is for.** The prover still holds every block in memory; no prover that drops a block's
  columns and makes them again was written, and none was measured.
- **The card's passes** were not run on a card: `crates/tensor-card`'s tests hold the laptop's build of them to the
  CPU prover, word for word (`scripts/m20-local.sh`).
- **Gemma 3 270M's and Llama 3.2 1B's full requests** were not run with M37's program: their layouts at 512 + 512
  tokens are derived, and their gas there projected. Llama 3.1 8B's description alone was read.
- **One run** of each of Gemma 3 270M's and Llama 3.2 1B's requests: their times are one run's.
- **The swap-outs** are counts of pages as `vm_stat` gives them, of the page size the transcript gives.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository. What follows
  is their output; the script prints no path of the laptop's (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m37_layout.py` reads them. A line `RESULT m37_step build=… step=…` says which build and step
  the lines after it belong to; `RESULT swapouts` gives the machine's swap-outs before and after each timed run.
  `tests/stage4/test_m37_layout.py` holds the script to this record, and refuses changed copies of it.
- **The builds.** Before: `out/m37/tensor-before` (its SHA-256 `f3920f2a…` in the transcript), built in an export of
  commit `580aee0`, whose crates are that commit's; its guest is M33's recorded program, which `model/m37_layout.py`
  checks against [`M33-general.md`](M33-general.md), and its proofs of GPT-2 124M's request are the file of M33's run
  ([`M33-fix.md`](M33-fix.md), its build after), byte for byte, which it checks too. G1: `out/m37/tensor-g1`
  (`c89a4bb7…`), built in an export of commit `ba88b62`. After: this checkout's build (`69936d1f…`), at commit
  `ba88b62` with M37's changes, not yet committed when it ran: the transcript's `git status` lists the files, which
  the commit of this record carries. The exports were compared with their commits file by file after the builds.
- **The laptop's other programs were open** during the run, where the script's header asks to close them; no timed
  run swapped. A build's three runs of GPT-2 124M spread over a few seconds, the machine's doing: the medians are
  compared.
- **The scripts.** `scripts/m37-layout.sh` ran as this record's commit has it. `model/m37_layout.py` was changed while
  the run went on, before its last step ran it: its check of the census at 512 + 512 tokens now holds the columns to
  the soundness note's section 12 as well, and its section 4 prints each build's gas with the input rows. The
  transcript's last section is the reading script's output as it was then; the figures at the end of this record are
  its output on this record.

## How it was run

On the laptop, an Apple M4 Pro with 14 cores and 24 GiB, on power, awake (`caffeinate -dimsu`), its other programs
open. The builds before and G1 were made in exports under `out/m37/`, which git ignores; they can be made again so:

```sh
mkdir -p out/m37/before-src && git archive 580aee0 | tar -x -C out/m37/before-src
(cd out/m37/before-src/crates/tensor-host && cargo build --release --locked)
cp out/m37/before-src/crates/tensor-host/target/release/tensor out/m37/tensor-before
mkdir -p out/m37/g1-src && git archive ba88b62 | tar -x -C out/m37/g1-src
(cd out/m37/g1-src/crates/tensor-host && cargo build --release --locked)
cp out/m37/g1-src/crates/tensor-host/target/release/tensor out/m37/tensor-g1
(cd crates/tensor-host && cargo build --release --locked)                                  # after
scripts/m37-layout.sh out/m37/tensor-before out/m37/tensor-g1 crates/tensor-host/target/release/tensor   # 9,721 s
python3 -I model/m37_layout.py
```

## Transcript

The whole output of `scripts/m37-layout.sh out/m37/tensor-before out/m37/tensor-g1
crates/tensor-host/target/release/tensor`, run once on the development machine in 9,721 s (18 Dec 2026, 01:43 to
04:25 UTC, its log's first and last write); it ended with exit code 0.

```

## Machine
$ sysctl -n machdep.cpu.brand_string
Apple M4 Pro
$ sysctl -n hw.ncpu
14
$ sysctl -n hw.memsize
25769803776
$ sysctl -n vm.pagesize
16384
$ sw_vers -productVersion
15.6.1
$ uname -srm
Darwin 24.6.0 arm64
$ git rev-parse --short HEAD
ba88b62
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/tensor-card descriptions model/m37_layout.py scripts/m37-layout.sh
 M crates/tensor-host/src/model.rs
 M crates/tensor-host/tests/gemma3.rs
 M crates/tensor-host/tests/llama3.rs
 M crates/tensor-host/tests/model.rs
 M crates/tensor/model-prove/src/prover.rs
 M crates/tensor/model-prove/src/tamper.rs
 M crates/tensor/model-prove/tests/gemma3.rs
 M crates/tensor/model-prove/tests/llama3.rs
 M crates/tensor/model-prove/tests/model.rs
 M crates/tensor/model/src/circuit.rs
 M crates/tensor/model/src/gpt2.rs
 M crates/tensor/model/src/lib.rs
 M crates/tensor/model/src/ops/mod.rs
 M crates/tensor/model/src/rotary.rs
?? crates/tensor/model/src/layout.rs
?? model/m37_layout.py
?? scripts/m37-layout.sh
(these files differ from the commit)
$ sha out/m37/tensor-before out/m37/tensor-g1 crates/tensor-host/target/release/tensor out/gpt2-int.bin out/gemma3-int.bin out/llama3-1b-int.bin descriptions/gpt2-124m.txt descriptions/gemma-3-270m.txt descriptions/llama-3.2-1b.txt descriptions/llama-3.1-8b.txt tests/requests/gpt2-16x16.txt tests/requests/gemma3-16x16.txt tests/requests/llama3-1b-16x16.txt
f3920f2af9d5381bff9a21c970e9eb79fd9aebeaa182b354c7a21ae4286fa1e7  out/m37/tensor-before
c89a4bb7b3ee03b177a736a5a8b3242a51826f813995aebbf5cff772b41f164a  out/m37/tensor-g1
69936d1f6cea7d5178e03cb9783cbb72e012066ce22a24801c6bb83c5b958821  crates/tensor-host/target/release/tensor
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df  out/gemma3-int.bin
f028c2530e9bf87070bbf712f735f8e43b95c08b9f74c86e6d544aca18ce0906  out/llama3-1b-int.bin
0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426  descriptions/gpt2-124m.txt
fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7  descriptions/gemma-3-270m.txt
4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866  descriptions/llama-3.2-1b.txt
236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d  descriptions/llama-3.1-8b.txt
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt
3d65f7b55f74d7f8af6c03eb249d557670b55e7a6caf038081c7451c27234db7  tests/requests/gemma3-16x16.txt
7ff614b72348cce2e2e9db9e9f08885ab6ebc71c94726d4a8331d98b42f04d26  tests/requests/llama3-1b-16x16.txt

## 1. Each build's guest program of a whole request, and the slice's and the block's programs
RESULT m37_step build=before step=program
$ out/m37/tensor-before model-program
RESULT model_program bytes=1609104 sha256=cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052 vkey=0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3 setup_s=0.767
RESULT m37_step build=g1 step=program
$ out/m37/tensor-g1 model-program
RESULT model_program bytes=1609224 sha256=e3ffd003644e9a0f03b8113f793c67e9632d2138e0fe428fa9791d3dc157b03e vkey=0x00153f08c3e7be23d3d5d79fd25f8ca92a026c6ca8bed1844e2079c89abc75fb setup_s=0.761
RESULT m37_step build=after step=program
$ crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=1622640 sha256=c3bb3e474eaded855d65387e0df68bb8ec6b4b42f1a8ec8f3986e292ce892325 vkey=0x00b544c08ef6f5e192b995fe71e2c638ddaae50e5786c5ba4d1358f18c2f941a setup_s=0.766
RESULT m37_step build=after step=programs
$ crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9

## 2. The request's layout, before and after, for each model a description names, at 2 to 1,024 positions; then after's at 512 + 512 tokens at each number of exceptions a proof may name, 2^0 to 2^20
RESULT m37_step build=before step=sizes-gpt2
$ DESCRIPTION=descriptions/gpt2-124m.txt out/m37/tensor-before model-sizes
RESULT model_layout T=2 domains=198 products=102 leaves=4840363 largest_domain_leaves=655360 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=3939486 request_log_n=22 request_columns=1 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=4 domains=198 products=102 leaves=9702033 largest_domain_leaves=1310720 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=7706377 request_log_n=23 request_columns=1 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=8 domains=198 products=102 leaves=19489885 largest_domain_leaves=2621440 arguments_24=2 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=15279327 request_log_n=24 request_columns=1 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=16 domains=198 products=102 leaves=39323637 largest_domain_leaves=5242880 arguments_24=3 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=30572107 request_log_n=25 request_columns=2 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=32 domains=198 products=102 leaves=80023333 largest_domain_leaves=10485760 arguments_24=5 arguments_26=2 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=61745187 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=64 domains=198 products=102 leaves=165551493 largest_domain_leaves=20971520 arguments_24=14 arguments_26=3 arguments_28=1 cut_sumchecks_24=1 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=126441427 request_log_n=27 request_columns=8 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=128 domains=198 products=102 leaves=353122885 largest_domain_leaves=41943040 arguments_24=27 arguments_26=6 arguments_28=2 cut_sumchecks_24=2 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=265234227 request_log_n=28 request_columns=16 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=256 domains=198 products=102 leaves=794325957 largest_domain_leaves=83886080 arguments_24=66 arguments_26=14 arguments_28=3 cut_sumchecks_24=16 cut_sumchecks_26=1 cut_sumchecks_28=0 request_used=580421107 request_log_n=30 request_columns=35 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=512 domains=198 products=102 leaves=1940973253 largest_domain_leaves=167772160 arguments_24=132 arguments_26=39 arguments_28=8 cut_sumchecks_24=69 cut_sumchecks_26=2 cut_sumchecks_28=0 request_used=1361199987 request_log_n=31 request_columns=82 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232453 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378227 request_log_n=32 request_columns=211 r_used=124663300 r_log_n=27 r_columns=8
RESULT m37_step build=after step=sizes-gpt2
$ DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes
RESULT model_layout T=2 domains=198 products=102 leaves=4840363 largest_domain_leaves=655360 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=3939486 request_log_n=26 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=22 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_layout T=4 domains=198 products=102 leaves=9702033 largest_domain_leaves=1310720 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=7706377 request_log_n=27 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=23 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_layout T=8 domains=198 products=102 leaves=19489885 largest_domain_leaves=2621440 arguments_24=2 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=15279327 request_log_n=28 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_layout T=16 domains=198 products=102 leaves=39323637 largest_domain_leaves=5242880 arguments_24=3 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=30572107 request_log_n=28 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_layout T=32 domains=198 products=102 leaves=80023333 largest_domain_leaves=10485760 arguments_24=5 arguments_26=2 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=61745187 request_log_n=28 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_layout T=64 domains=198 products=102 leaves=165551493 largest_domain_leaves=20971520 arguments_24=14 arguments_26=3 arguments_28=1 cut_sumchecks_24=1 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=126441427 request_log_n=28 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_layout T=128 domains=198 products=102 leaves=353122885 largest_domain_leaves=41943040 arguments_24=27 arguments_26=6 arguments_28=2 cut_sumchecks_24=2 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=265234227 request_log_n=29 request_columns=28 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_layout T=256 domains=198 products=102 leaves=794325957 largest_domain_leaves=83886080 arguments_24=66 arguments_26=14 arguments_28=3 cut_sumchecks_24=16 cut_sumchecks_26=1 cut_sumchecks_28=0 request_used=580421107 request_log_n=30 request_columns=42 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_layout T=512 domains=198 products=102 leaves=1940973253 largest_domain_leaves=167772160 arguments_24=132 arguments_26=39 arguments_28=8 cut_sumchecks_24=69 cut_sumchecks_26=2 cut_sumchecks_28=0 request_used=1361199987 request_log_n=31 request_columns=94 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232453 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378227 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT m37_step build=before step=sizes-gemma
$ DESCRIPTION=descriptions/gemma-3-270m.txt out/m37/tensor-before model-sizes
RESULT model_layout T=2 domains=438 products=203 leaves=10454409 largest_domain_leaves=2621440 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=9591204 request_log_n=24 request_columns=1 r_used=269311811 r_log_n=29 r_columns=17
RESULT model_layout T=4 domains=438 products=203 leaves=20916715 largest_domain_leaves=5242880 arguments_24=2 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=19004665 request_log_n=25 request_columns=2 r_used=269311811 r_log_n=29 r_columns=17
RESULT model_layout T=8 domains=438 products=203 leaves=41865519 largest_domain_leaves=10485760 arguments_24=3 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=37851171 request_log_n=26 request_columns=3 r_used=269311811 r_log_n=29 r_columns=17
RESULT model_layout T=16 domains=438 products=203 leaves=83859895 largest_domain_leaves=20971520 arguments_24=6 arguments_26=2 arguments_28=1 cut_sumchecks_24=1 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=75617623 request_log_n=27 request_columns=5 r_used=269311811 r_log_n=29 r_columns=17
RESULT model_layout T=32 domains=438 products=203 leaves=168235719 largest_domain_leaves=41943040 arguments_24=11 arguments_26=3 arguments_28=1 cut_sumchecks_24=2 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=151444287 request_log_n=28 request_columns=10 r_used=269311811 r_log_n=29 r_columns=17
RESULT model_layout T=64 domains=438 products=203 leaves=338535655 largest_domain_leaves=83886080 arguments_24=24 arguments_26=6 arguments_28=2 cut_sumchecks_24=4 cut_sumchecks_26=1 cut_sumchecks_28=0 request_used=304272655 request_log_n=29 request_columns=19 r_used=269311811 r_log_n=29 r_columns=17
RESULT model_layout T=128 domains=438 products=203 leaves=685328679 largest_domain_leaves=167772160 arguments_24=47 arguments_26=11 arguments_28=3 cut_sumchecks_24=9 cut_sumchecks_26=2 cut_sumchecks_28=0 request_used=614629551 request_log_n=30 request_columns=37 r_used=269311811 r_log_n=29 r_columns=17
RESULT model_layout T=256 domains=438 products=203 leaves=1403687335 largest_domain_leaves=335544320 arguments_24=none arguments_26=24 arguments_28=7 cut_sumchecks_24=none cut_sumchecks_26=4 cut_sumchecks_28=1 request_used=1254143983 request_log_n=31 request_columns=75 r_used=269311811 r_log_n=29 r_columns=17
RESULT model_layout T=512 domains=438 products=203 leaves=2939495079 largest_domain_leaves=671088640 arguments_24=none arguments_26=48 arguments_28=12 cut_sumchecks_24=none cut_sumchecks_26=9 cut_sumchecks_28=2 request_used=2608375407 request_log_n=32 request_columns=156 r_used=269311811 r_log_n=29 r_columns=17
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472295 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617648495 request_log_n=33 request_columns=335 r_used=269311811 r_log_n=29 r_columns=17
RESULT m37_step build=after step=sizes-gemma
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes
RESULT model_layout T=2 domains=438 products=203 leaves=10454409 largest_domain_leaves=2621440 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=9591204 request_log_n=29 request_columns=21 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_layout T=4 domains=438 products=203 leaves=20916715 largest_domain_leaves=5242880 arguments_24=2 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=19004665 request_log_n=29 request_columns=21 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_layout T=8 domains=438 products=203 leaves=41865519 largest_domain_leaves=10485760 arguments_24=3 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=37851171 request_log_n=29 request_columns=21 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_layout T=16 domains=438 products=203 leaves=83859895 largest_domain_leaves=20971520 arguments_24=6 arguments_26=2 arguments_28=1 cut_sumchecks_24=1 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=75617623 request_log_n=29 request_columns=22 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_layout T=32 domains=438 products=203 leaves=168235719 largest_domain_leaves=41943040 arguments_24=11 arguments_26=3 arguments_28=1 cut_sumchecks_24=2 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=151444287 request_log_n=29 request_columns=23 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_layout T=64 domains=438 products=203 leaves=338535655 largest_domain_leaves=83886080 arguments_24=24 arguments_26=6 arguments_28=2 cut_sumchecks_24=4 cut_sumchecks_26=1 cut_sumchecks_28=0 request_used=304272655 request_log_n=29 request_columns=26 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_layout T=128 domains=438 products=203 leaves=685328679 largest_domain_leaves=167772160 arguments_24=47 arguments_26=11 arguments_28=3 cut_sumchecks_24=9 cut_sumchecks_26=2 cut_sumchecks_28=0 request_used=614629551 request_log_n=30 request_columns=49 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_layout T=256 domains=438 products=203 leaves=1403687335 largest_domain_leaves=335544320 arguments_24=none arguments_26=24 arguments_28=7 cut_sumchecks_24=none cut_sumchecks_26=4 cut_sumchecks_28=1 request_used=1254143983 request_log_n=31 request_columns=95 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_layout T=512 domains=438 products=203 leaves=2939495079 largest_domain_leaves=671088640 arguments_24=none arguments_26=48 arguments_28=12 cut_sumchecks_24=none cut_sumchecks_26=9 cut_sumchecks_28=2 request_used=2608375407 request_log_n=32 request_columns=169 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472295 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617648495 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT m37_step build=before step=sizes-llama
$ DESCRIPTION=descriptions/llama-3.2-1b.txt out/m37/tensor-before model-sizes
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
RESULT m37_step build=after step=sizes-llama
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes
RESULT model_layout T=2 domains=326 products=181 leaves=16243367 largest_domain_leaves=1310720 arguments_24=1 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=16844640 request_log_n=29 request_columns=19 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_layout T=4 domains=326 products=181 leaves=32542921 largest_domain_leaves=2621440 arguments_24=2 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=33511213 request_log_n=29 request_columns=19 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_layout T=8 domains=326 products=181 leaves=65314061 largest_domain_leaves=5242880 arguments_24=5 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=66983623 request_log_n=29 request_columns=19 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_layout T=16 domains=326 products=181 leaves=131544469 largest_domain_leaves=10485760 arguments_24=9 arguments_26=3 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=134450683 request_log_n=29 request_columns=19 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_layout T=32 domains=326 products=181 leaves=266757797 largest_domain_leaves=20971520 arguments_24=18 arguments_26=5 arguments_28=1 cut_sumchecks_24=1 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=271473763 request_log_n=29 request_columns=20 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_layout T=64 domains=326 products=181 leaves=548194501 largest_domain_leaves=41943040 arguments_24=36 arguments_26=9 arguments_28=3 cut_sumchecks_24=18 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=553875763 request_log_n=30 request_columns=37 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_layout T=128 domains=326 products=181 leaves=1155108101 largest_domain_leaves=83886080 arguments_24=87 arguments_26=19 arguments_28=5 cut_sumchecks_24=36 cut_sumchecks_26=1 cut_sumchecks_28=0 request_used=1152103123 request_log_n=31 request_columns=72 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_layout T=256 domains=326 products=181 leaves=2545096069 largest_domain_leaves=167772160 arguments_24=187 arguments_26=52 arguments_28=12 cut_sumchecks_24=89 cut_sumchecks_26=18 cut_sumchecks_28=0 request_used=2482251283 request_log_n=32 request_columns=157 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_layout T=512 domains=326 products=181 leaves=6029715077 largest_domain_leaves=335544320 arguments_24=none arguments_26=103 arguments_28=34 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=5677321363 request_log_n=33 request_columns=343 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525381 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206556563 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT m37_step build=before step=sizes-llama8
$ DESCRIPTION=descriptions/llama-3.1-8b.txt out/m37/tensor-before model-sizes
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
RESULT m37_step build=after step=sizes-llama8
$ DESCRIPTION=descriptions/llama-3.1-8b.txt crates/tensor-host/target/release/tensor model-sizes
RESULT model_layout T=2 domains=646 products=357 leaves=60798247 largest_domain_leaves=1310720 arguments_24=4 arguments_26=1 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=57932768 request_log_n=30 request_columns=35 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_layout T=4 domains=646 products=357 leaves=121708873 largest_domain_leaves=2621440 arguments_24=8 arguments_26=2 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=115706157 request_log_n=30 request_columns=35 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_layout T=8 domains=646 products=357 leaves=243874189 largest_domain_leaves=5242880 arguments_24=17 arguments_26=4 arguments_28=1 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=231531463 request_log_n=30 request_columns=35 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_layout T=16 domains=646 products=357 leaves=489581077 largest_domain_leaves=10485760 arguments_24=33 arguments_26=8 arguments_28=2 cut_sumchecks_24=0 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=464226555 request_log_n=30 request_columns=35 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_layout T=32 domains=646 products=357 leaves=986499877 largest_domain_leaves=20971520 arguments_24=67 arguments_26=17 arguments_28=4 cut_sumchecks_24=33 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=933794659 request_log_n=31 request_columns=68 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_layout T=64 domains=646 products=357 leaves=2002357573 largest_domain_leaves=41943040 arguments_24=132 arguments_26=33 arguments_28=8 cut_sumchecks_24=66 cut_sumchecks_26=0 cut_sumchecks_28=0 request_used=1889642547 request_log_n=32 request_columns=133 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_layout T=128 domains=646 products=357 leaves=4122153349 largest_domain_leaves=83886080 arguments_24=294 arguments_26=67 arguments_28=17 cut_sumchecks_24=132 cut_sumchecks_26=33 cut_sumchecks_28=0 request_used=3868185043 request_log_n=33 request_columns=264 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_layout T=256 domains=646 products=357 leaves=8714066437 largest_domain_leaves=167772160 arguments_24=621 arguments_26=164 arguments_28=33 cut_sumchecks_24=361 cut_sumchecks_26=66 cut_sumchecks_28=0 request_used=8092656915 request_log_n=33 request_columns=493 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_layout T=512 domains=646 products=357 leaves=19307178757 largest_domain_leaves=335544320 arguments_24=none arguments_26=358 arguments_28=99 cut_sumchecks_24=none cut_sumchecks_26=164 cut_sumchecks_28=33 request_used=17611148179 request_log_n=35 request_columns=1080 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT model_layout T=1024 domains=646 products=357 leaves=46130547973 largest_domain_leaves=671088640 arguments_24=none arguments_26=781 arguments_28=196 cut_sumchecks_24=none cut_sumchecks_26=521 cut_sumchecks_28=98 request_used=40926320787 request_log_n=36 request_columns=2446 r_used=8032092115 r_log_n=33 r_columns=479 log_e=0 request_h=24 request_parts=35 description_sha256=236127e3323b7cf8bd61a15349c01ebbf6c182a7d42c8838537310eae6d6cf6d
RESULT m37_step build=after step=census-gpt2
$ LOG_E=0 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232453 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378227 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=0 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=1 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232457 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378232 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=1 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=2 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232465 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378242 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=2 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=3 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232481 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378262 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=3 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=4 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232513 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378302 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=4 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=5 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232577 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378382 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=5 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=6 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232705 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378542 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=6 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=7 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232961 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524378862 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=7 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=8 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291233473 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524379502 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=9 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291234497 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524380782 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=9 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=10 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291236545 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524383342 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=10 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=11 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291240641 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524388462 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=11 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=12 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291248833 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524398702 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=12 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=13 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291265217 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524419182 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=13 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=14 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291297985 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524460142 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=14 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=15 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291363521 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524542062 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=15 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=16 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291494593 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3524705902 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=16 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=17 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5291756737 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3525033582 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=17 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=18 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5292281025 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3525688942 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=18 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=19 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5293329601 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3526999662 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=19 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
$ LOG_E=20 DESCRIPTION=descriptions/gpt2-124m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=198 products=102 leaves=5295426753 largest_domain_leaves=335544320 arguments_24=none arguments_26=102 arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=52 cut_sumchecks_28=1 request_used=3529621102 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=20 request_h=24 request_parts=15 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT m37_step build=after step=census-gemma
$ LOG_E=0 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472295 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617648495 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=0 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=1 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472299 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617648500 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=1 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=2 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472307 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617648510 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=2 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=3 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472323 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617648530 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=3 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=4 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472355 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617648570 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=4 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=5 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472419 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617648650 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=5 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=6 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472547 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617648810 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=6 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=7 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407472803 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617649130 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=7 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=8 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407473315 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617649770 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=8 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=9 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407474339 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617651050 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=9 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=10 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407476387 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617653610 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=10 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=11 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407480483 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617658730 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=11 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=12 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407488675 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617668970 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=12 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=13 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407505059 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617689450 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=13 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=14 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407537827 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617730410 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=14 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=15 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407603363 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617812330 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=15 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=16 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407734435 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5617976170 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=16 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=17 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6407996579 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5618303850 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=17 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=18 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6408520867 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5618959210 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=18 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=19 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6409569443 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5620269930 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=19 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
$ LOG_E=20 DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=438 products=203 leaves=6411666595 largest_domain_leaves=1342177280 arguments_24=none arguments_26=none arguments_28=27 cut_sumchecks_24=none cut_sumchecks_26=none cut_sumchecks_28=4 request_used=5622891370 request_log_n=33 request_columns=353 r_used=269311811 r_log_n=29 r_columns=17 log_e=20 request_h=24 request_parts=21 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT m37_step build=after step=census-llama
$ LOG_E=0 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525381 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206556563 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=0 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=1 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525385 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206556568 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=1 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=2 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525393 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206556578 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=2 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=3 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525409 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206556598 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=3 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=4 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525441 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206556638 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=4 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=5 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525505 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206556718 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=5 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=6 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525633 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206556878 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=6 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=7 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817525889 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206557198 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=7 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=8 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817526401 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206557838 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=8 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=9 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817527425 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206559118 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=9 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=10 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817529473 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206561678 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=10 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=11 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817533569 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206566798 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=11 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=12 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817541761 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206577038 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=12 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=13 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817558145 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206597518 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=13 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=14 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817590913 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206638478 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=14 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=15 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817656449 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206720398 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=15 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=16 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15817787521 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14206884238 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=16 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=17 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15818049665 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14207211918 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=17 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=18 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15818573953 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14207867278 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=18 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=19 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15819622529 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14209177998 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=19 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ LOG_E=20 DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-sizes | grep " T=1024 "
RESULT model_layout T=1024 domains=326 products=181 leaves=15821719681 largest_domain_leaves=671088640 arguments_24=none arguments_26=267 arguments_28=84 cut_sumchecks_24=none cut_sumchecks_26=169 cut_sumchecks_28=34 request_used=14211799438 request_log_n=34 request_columns=860 r_used=1236574451 r_log_n=31 r_columns=74 log_e=20 request_h=24 request_parts=19 description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866

## 3. GPT-2 124M: M18's request of 16 + 16 tokens at a piece of 2^22, in memory, three times each, the three builds in turn; then each build's guest on its first proof
RESULT m37_step build=before step=small1
RESULT swapouts run=before-small1 when=before pages=67410722
$ out/m37/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m37/before-32-1.proof out/m37/before-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.040
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.061
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.073
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.796
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.086
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.010
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.010
RESULT model_phase T=32 piece=22 phase="products" seconds=0.729
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.035
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.009
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.285
RESULT model_work T=32 piece=22 nonces=lookups.work:89015,open.request.work:52882,open.weights.work:69672 search_s=0.015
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.271 witness_s=1.179 commit_R_s=0.464 proof_s=45.975 request_s=47.154 verify_native_s=0.132 proof_bytes=5252920 peak_rss_MB=7804.2 peak_rss_after_witness_MB=2530.7 peak_rss_after_R_MB=3621.3 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.31 real       346.98 user       184.25 sys
          7804207104  maximum resident set size
                   0  swaps
          6391896160  peak memory footprint
RESULT swapouts run=before-small1 when=after pages=67410722
RESULT m37_step build=g1 step=small1
RESULT swapouts run=g1-small1 when=before pages=67410722
$ out/m37/tensor-g1 model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m37/g1-32-1.proof out/m37/g1-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.037
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.064
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.082
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.686
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.071
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.971
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.979
RESULT model_phase T=32 piece=22 phase="products" seconds=0.727
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.002
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.857
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.735
RESULT model_work T=32 piece=22 nonces=lookups.work:89015,open.request.work:52882,open.weights.work:69672 search_s=0.015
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.234 witness_s=1.189 commit_R_s=0.447 proof_s=46.036 request_s=47.225 verify_native_s=0.133 proof_bytes=5252920 peak_rss_MB=7794.6 peak_rss_after_witness_MB=2551.0 peak_rss_after_R_MB=3641.6 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.33 real       348.94 user       186.13 sys
          7794573312  maximum resident set size
                   0  swaps
          6289971248  peak memory footprint
RESULT swapouts run=g1-small1 when=after pages=67410722
RESULT m37_step build=after step=small1
RESULT swapouts run=after-small1 when=before pages=67410722
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m37/after-32-1.proof out/m37/after-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.038
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.061
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.093
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=24.136
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.091
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.055
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.119
RESULT model_phase T=32 piece=22 phase="products" seconds=0.740
RESULT model_phase T=32 piece=22 phase="batching" seconds=5.676
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=21.785
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.478
RESULT model_work T=32 piece=22 nonces=lookups.work:12317,open.request.work:164661,open.weights.work:196565 search_s=0.024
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.237 witness_s=1.198 commit_R_s=0.442 proof_s=74.091 request_s=75.289 verify_native_s=0.128 proof_bytes=5288744 peak_rss_MB=7838.0 peak_rss_after_witness_MB=2548.9 peak_rss_after_R_MB=3639.5 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=28 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=6df4b8263972812c1a3e61588449732807c90e6450d27e6a60c8765bbf65f525 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       76.39 real       492.33 user       347.77 sys
          7837990912  maximum resident set size
                   0  swaps
          6288431224  peak memory footprint
RESULT swapouts run=after-small1 when=after pages=67410722
RESULT m37_step build=before step=small2
RESULT swapouts run=before-small2 when=before pages=67410722
$ out/m37/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m37/before-32-2.proof out/m37/before-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.068
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.094
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=11.735
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.164
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.207
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.339
RESULT model_phase T=32 piece=22 phase="products" seconds=0.821
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.217
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=10.803
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=15.734
RESULT model_work T=32 piece=22 nonces=lookups.work:89015,open.request.work:52882,open.weights.work:69672 search_s=0.019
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.242 witness_s=1.207 commit_R_s=0.455 proof_s=52.028 request_s=53.235 verify_native_s=0.154 proof_bytes=5252920 peak_rss_MB=7805.3 peak_rss_after_witness_MB=2536.7 peak_rss_after_R_MB=3627.3 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       54.38 real       402.36 user       204.20 sys
          7805255680  maximum resident set size
                   0  swaps
          6288218208  peak memory footprint
RESULT swapouts run=before-small2 when=after pages=67410722
RESULT m37_step build=g1 step=small2
RESULT swapouts run=g1-small2 when=before pages=67410722
$ out/m37/tensor-g1 model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m37/g1-32-2.proof out/m37/g1-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.040
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.063
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.157
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=12.599
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.179
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.201
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.400
RESULT model_phase T=32 piece=22 phase="products" seconds=0.809
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.100
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=10.228
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=14.771
RESULT model_work T=32 piece=22 nonces=lookups.work:89015,open.request.work:52882,open.weights.work:69672 search_s=0.018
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.232 witness_s=1.268 commit_R_s=0.453 proof_s=51.295 request_s=52.563 verify_native_s=0.141 proof_bytes=5252920 peak_rss_MB=7824.6 peak_rss_after_witness_MB=2509.0 peak_rss_after_R_MB=3599.6 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       53.69 real       402.83 user       199.62 sys
          7824588800  maximum resident set size
                   0  swaps
          6307534920  peak memory footprint
RESULT swapouts run=g1-small2 when=after pages=67410722
RESULT m37_step build=after step=small2
RESULT swapouts run=after-small2 when=before pages=67410722
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m37/after-32-2.proof out/m37/after-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.038
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.054
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.061
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=25.121
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.134
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.084
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.138
RESULT model_phase T=32 piece=22 phase="products" seconds=0.750
RESULT model_phase T=32 piece=22 phase="batching" seconds=5.523
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=22.089
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=14.168
RESULT model_work T=32 piece=22 nonces=lookups.work:12317,open.request.work:164661,open.weights.work:196565 search_s=0.028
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.228 witness_s=1.161 commit_R_s=0.436 proof_s=76.016 request_s=77.177 verify_native_s=0.127 proof_bytes=5288744 peak_rss_MB=7802.4 peak_rss_after_witness_MB=2465.7 peak_rss_after_R_MB=3556.3 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=28 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=6df4b8263972812c1a3e61588449732807c90e6450d27e6a60c8765bbf65f525 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       78.26 real       511.44 user       355.84 sys
          7802404864  maximum resident set size
                   0  swaps
          6330325040  peak memory footprint
RESULT swapouts run=after-small2 when=after pages=67410722
RESULT m37_step build=before step=small3
RESULT swapouts run=before-small3 when=before pages=67410722
$ out/m37/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m37/before-32-3.proof out/m37/before-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.058
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.047
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=11.339
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.105
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.023
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.293
RESULT model_phase T=32 piece=22 phase="products" seconds=0.752
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.960
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.477
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=14.078
RESULT model_work T=32 piece=22 nonces=lookups.work:89015,open.request.work:52882,open.weights.work:69672 search_s=0.017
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.229 witness_s=1.151 commit_R_s=0.434 proof_s=48.035 request_s=49.187 verify_native_s=0.132 proof_bytes=5252920 peak_rss_MB=7700.7 peak_rss_after_witness_MB=2420.3 peak_rss_after_R_MB=3510.9 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       50.27 real       370.02 user       190.10 sys
          7700660224  maximum resident set size
                   0  swaps
          6212081640  peak memory footprint
RESULT swapouts run=before-small3 when=after pages=67410722
RESULT m37_step build=g1 step=small3
RESULT swapouts run=g1-small3 when=before pages=67410722
$ out/m37/tensor-g1 model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m37/g1-32-3.proof out/m37/g1-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.038
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.053
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.095
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=11.102
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.096
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.019
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.115
RESULT model_phase T=32 piece=22 phase="products" seconds=0.768
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.960
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.486
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.949
RESULT model_work T=32 piece=22 nonces=lookups.work:89015,open.request.work:52882,open.weights.work:69672 search_s=0.018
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.227 witness_s=1.193 commit_R_s=0.430 proof_s=47.502 request_s=48.695 verify_native_s=0.131 proof_bytes=5252920 peak_rss_MB=7781.7 peak_rss_after_witness_MB=2518.4 peak_rss_after_R_MB=3609.0 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       49.77 real       366.98 user       189.09 sys
          7781711872  maximum resident set size
                   0  swaps
          6269212744  peak memory footprint
RESULT swapouts run=g1-small3 when=after pages=67410722
RESULT m37_step build=after step=small3
RESULT swapouts run=after-small3 when=before pages=67410722
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m37/after-32-3.proof out/m37/after-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.062
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.080
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=24.074
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.108
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.007
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.126
RESULT model_phase T=32 piece=22 phase="products" seconds=0.748
RESULT model_phase T=32 piece=22 phase="batching" seconds=5.512
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=21.973
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.971
RESULT model_work T=32 piece=22 nonces=lookups.work:12317,open.request.work:164661,open.weights.work:196565 search_s=0.027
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.227 witness_s=1.188 commit_R_s=0.427 proof_s=74.529 request_s=75.718 verify_native_s=0.127 proof_bytes=5288744 peak_rss_MB=7801.1 peak_rss_after_witness_MB=2541.7 peak_rss_after_R_MB=3632.3 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=28 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=6df4b8263972812c1a3e61588449732807c90e6450d27e6a60c8765bbf65f525 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       76.78 real       497.47 user       352.81 sys
          7801077760  maximum resident set size
                   0  swaps
          6282860616  peak memory footprint
RESULT swapouts run=after-small3 when=after pages=67410722
$ sha out/m37/before-32-1.proof out/m37/before-32-2.proof out/m37/before-32-3.proof out/m37/g1-32-1.proof out/m37/g1-32-2.proof out/m37/g1-32-3.proof out/m37/after-32-1.proof out/m37/after-32-2.proof out/m37/after-32-3.proof
09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce  out/m37/before-32-1.proof
09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce  out/m37/before-32-2.proof
09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce  out/m37/before-32-3.proof
09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce  out/m37/g1-32-1.proof
09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce  out/m37/g1-32-2.proof
09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce  out/m37/g1-32-3.proof
f2869c3bca12753641784a399dd5d1f9f2f47d2ca82fae1a5bc410cc85cb9e81  out/m37/after-32-1.proof
f2869c3bca12753641784a399dd5d1f9f2f47d2ca82fae1a5bc410cc85cb9e81  out/m37/after-32-2.proof
f2869c3bca12753641784a399dd5d1f9f2f47d2ca82fae1a5bc410cc85cb9e81  out/m37/after-32-3.proof
RESULT m37_step build=before step=guest32
$ out/m37/tensor-before model-guest out/gpt2-int.bin out/m37/before-32-1.claim out/m37/before-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13135336 gas=16624918 gas_of_stage=16621707 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27289609 gas=30846965 gas_of_stage=14222047 poseidon2=24524 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55384349 gas=62688884 gas_of_stage=31841919 poseidon2=46050 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57951485 gas=65542596 gas_of_stage=2853712 poseidon2=49779 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81584580 gas=91093211 gas_of_stage=25550615 poseidon2=49939 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92664202 gas=103894538 gas_of_stage=12801327 poseidon2=121315 sha_compress=426 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=104013879 gas=117154829 gas_of_stage=13260291 poseidon2=192691 sha_compress=1242 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT m37_step build=g1 step=guest32
$ out/m37/tensor-g1 model-guest out/gpt2-int.bin out/m37/g1-32-1.claim out/m37/g1-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13135337 gas=16624920 gas_of_stage=16621709 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27289610 gas=30846966 gas_of_stage=14222046 poseidon2=24524 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55384330 gas=62688873 gas_of_stage=31841907 poseidon2=46050 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57951393 gas=65542541 gas_of_stage=2853668 poseidon2=49779 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81584488 gas=91093156 gas_of_stage=25550615 poseidon2=49939 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92664110 gas=103894482 gas_of_stage=12801326 poseidon2=121315 sha_compress=426 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=104013787 gas=117154773 gas_of_stage=13260291 poseidon2=192691 sha_compress=1242 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT m37_step build=after step=guest32
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m37/after-32-1.claim out/m37/after-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13138763 gas=16627822 gas_of_stage=16624611 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27293036 gas=30849869 gas_of_stage=14222047 poseidon2=24524 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55387763 gas=62691772 gas_of_stage=31841903 poseidon2=46050 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57954826 gas=65545440 gas_of_stage=2853668 poseidon2=49779 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81930440 gas=91312291 gas_of_stage=25766851 poseidon2=49945 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=93562992 gas=105047508 gas_of_stage=13735217 poseidon2=121321 sha_compress=1238 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=104912668 gas=118307446 gas_of_stage=13259938 poseidon2=192697 sha_compress=2054 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200006df4b8263972812c1a3e61588449732807c90e6450d27e6a60c8765bbf65f5250f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## 4. Gemma 3 270M and Llama 3.2 1B, each its request of 16 + 16 tokens at a piece of 2^22, once with each build: proved, verified natively, and the guest on it stage after stage
RESULT m37_step build=before step=gemma-32-22
RESULT swapouts run=before-gemma-32-22 when=before pages=67410722
$ DESCRIPTION=descriptions/gemma-3-270m.txt out/m37/tensor-before model-prove out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22 out/m37/before-gemma-32-22.proof out/m37/before-gemma-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/gemma3" seconds=0.064
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.211
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.299
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.004
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=18.670
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=3.041
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=6.159
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=13.992
RESULT model_phase T=32 piece=22 phase="products" seconds=1.641
RESULT model_phase T=32 piece=22 phase="batching" seconds=9.703
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=15.844
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=23.788
RESULT model_work T=32 piece=22 nonces=lookups.work:19162,open.request.work:42160,open.weights.work:29043 search_s=0.007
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=151444287 outputs_elements=14295040 R_values_s=0.531 witness_s=2.581 commit_R_s=0.740 proof_s=92.857 request_s=95.437 verify_native_s=0.166 proof_bytes=6173960 peak_rss_MB=8098.4 peak_rss_after_witness_MB=8098.4 peak_rss_after_R_MB=8098.4 R_from=saved R_values=memory description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_sizes T=32 piece=22 domains=438 products=203 arguments=47 cut_sumchecks=9 zero_values=21947 cut_values=18 cut_values_every_input=216 leaves=168236227 request_used=151444922 request_log_n=28 request_columns=10 r_used=269311811 r_log_n=29 r_columns=17 log_e=7 exceptions=65 rows_used_range=131071 rows_used_gelu=8213 rows_used_small=59 rows_used_exp=10295
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_gemma3=yes R=55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24 C=b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24 claim_bytes=196 claim_sha256=c3610c2cdbe62807fa0c1bc3f73c0a1ea55a60857c76317e3cd952241b1a124b
       97.49 real       649.23 user       400.81 sys
          8098447360  maximum resident set size
                   0  swaps
         10882262256  peak memory footprint
RESULT swapouts run=before-gemma-32-22 when=after pages=67410722
RESULT m37_step build=before step=guest-gemma-32-22
$ DESCRIPTION=descriptions/gemma-3-270m.txt out/m37/tensor-before model-guest out/gemma3-int.bin out/m37/before-gemma-32-22.claim out/m37/before-gemma-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=25347603 gas=32214907 gas_of_stage=32211696 poseidon2=15 sha_compress=25 public_values_bytes=0 wall_s=0.4
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=54456396 gas=62490852 gas_of_stage=30275945 poseidon2=48070 sha_compress=25 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=109264658 gas=124719156 gas_of_stage=62228304 poseidon2=87175 sha_compress=25 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=112676682 gas=128495063 gas_of_stage=3775907 poseidon2=92724 sha_compress=25 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=151850876 gas=171433615 gas_of_stage=42938552 poseidon2=92897 sha_compress=25 public_values_bytes=0 wall_s=2.4
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=163225908 gas=184720688 gas_of_stage=13287073 poseidon2=164273 sha_compress=837 public_values_bytes=0 wall_s=2.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=174786267 gas=198418069 gas_of_stage=13697381 poseidon2=235649 sha_compress=2059 public_values_bytes=260 wall_s=2.9
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7 public_values=030000000200000055d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f240c000000696e7467656d6d61332d763101000000100000000200000032030000d49f00004a090000fa0100009c26000091020000a2950000dc9c0300140200006af70000b83a000091020000fa010000f32400005f02000010000000f0010000e3390000440200005c040000400d0000d99c03006c000000719d0300e99c03003a9d0300d59c0300eb06000013020000fa010000da1d000052080000b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT m37_step build=g1 step=gemma-32-22
RESULT swapouts run=g1-gemma-32-22 when=before pages=67410722
$ DESCRIPTION=descriptions/gemma-3-270m.txt out/m37/tensor-g1 model-prove out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22 out/m37/g1-gemma-32-22.proof out/m37/g1-gemma-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/gemma3" seconds=0.065
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.188
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.276
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.003
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=18.586
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=3.050
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=6.032
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=13.773
RESULT model_phase T=32 piece=22 phase="products" seconds=1.464
RESULT model_phase T=32 piece=22 phase="batching" seconds=9.494
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=15.367
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=23.749
RESULT model_work T=32 piece=22 nonces=lookups.work:19162,open.request.work:42160,open.weights.work:29043 search_s=0.014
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=151444287 outputs_elements=14295040 R_values_s=0.507 witness_s=2.534 commit_R_s=0.711 proof_s=91.535 request_s=94.069 verify_native_s=0.167 proof_bytes=6173960 peak_rss_MB=8893.2 peak_rss_after_witness_MB=7985.7 peak_rss_after_R_MB=8142.6 R_from=saved R_values=memory description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_sizes T=32 piece=22 domains=438 products=203 arguments=47 cut_sumchecks=9 zero_values=21947 cut_values=18 cut_values_every_input=216 leaves=168236227 request_used=151444922 request_log_n=28 request_columns=10 r_used=269311811 r_log_n=29 r_columns=17 log_e=7 exceptions=65 rows_used_range=131071 rows_used_gelu=8213 rows_used_small=59 rows_used_exp=10295
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_gemma3=yes R=55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24 C=b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24 claim_bytes=196 claim_sha256=c3610c2cdbe62807fa0c1bc3f73c0a1ea55a60857c76317e3cd952241b1a124b
       96.08 real       641.85 user       395.49 sys
          8893169664  maximum resident set size
                   0  swaps
         10701808856  peak memory footprint
RESULT swapouts run=g1-gemma-32-22 when=after pages=67410722
RESULT m37_step build=g1 step=guest-gemma-32-22
$ DESCRIPTION=descriptions/gemma-3-270m.txt out/m37/tensor-g1 model-guest out/gemma3-int.bin out/m37/g1-gemma-32-22.claim out/m37/g1-gemma-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=25348983 gas=32215954 gas_of_stage=32212743 poseidon2=15 sha_compress=25 public_values_bytes=0 wall_s=0.4
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=54458541 gas=62492488 gas_of_stage=30276534 poseidon2=48070 sha_compress=25 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=109267478 gas=124721334 gas_of_stage=62228846 poseidon2=87175 sha_compress=25 public_values_bytes=0 wall_s=1.7
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=112679375 gas=128497163 gas_of_stage=3775829 poseidon2=92724 sha_compress=25 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=151853569 gas=171435715 gas_of_stage=42938552 poseidon2=92897 sha_compress=25 public_values_bytes=0 wall_s=2.4
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=163228601 gas=184722789 gas_of_stage=13287074 poseidon2=164273 sha_compress=837 public_values_bytes=0 wall_s=2.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=174788960 gas=198420170 gas_of_stage=13697381 poseidon2=235649 sha_compress=2059 public_values_bytes=260 wall_s=2.9
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7 public_values=030000000200000055d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f240c000000696e7467656d6d61332d763101000000100000000200000032030000d49f00004a090000fa0100009c26000091020000a2950000dc9c0300140200006af70000b83a000091020000fa010000f32400005f02000010000000f0010000e3390000440200005c040000400d0000d99c03006c000000719d0300e99c03003a9d0300d59c0300eb06000013020000fa010000da1d000052080000b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT m37_step build=after step=gemma-32-22
RESULT swapouts run=after-gemma-32-22 when=before pages=67410722
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-prove out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22 out/m37/after-gemma-32-22.proof out/m37/after-gemma-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/gemma3" seconds=0.061
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.198
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.273
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.004
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=33.309
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=3.029
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=6.068
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=13.825
RESULT model_phase T=32 piece=22 phase="products" seconds=1.481
RESULT model_phase T=32 piece=22 phase="batching" seconds=11.450
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=30.279
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=23.105
RESULT model_work T=32 piece=22 nonces=lookups.work:32782,open.request.work:32704,open.weights.work:43450 search_s=0.008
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=151444287 outputs_elements=14295040 R_values_s=0.504 witness_s=2.537 commit_R_s=0.699 proof_s=122.568 request_s=125.105 verify_native_s=0.159 proof_bytes=6216232 peak_rss_MB=9002.0 peak_rss_after_witness_MB=8083.0 peak_rss_after_R_MB=8239.9 R_from=saved R_values=memory description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_sizes T=32 piece=22 domains=438 products=203 arguments=47 cut_sumchecks=9 zero_values=21947 cut_values=18 cut_values_every_input=216 leaves=168236227 request_used=151444922 request_log_n=29 request_columns=23 r_used=269311811 r_log_n=29 r_columns=17 log_e=7 exceptions=65 rows_used_range=131071 rows_used_gelu=8213 rows_used_small=59 rows_used_exp=10295
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_gemma3=yes R=55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24 C=8f0d2b5ed7d31d783b63be7030ca3a3c658ee50c15cbd52f20232b66aba2ba71 claim_bytes=196 claim_sha256=c3610c2cdbe62807fa0c1bc3f73c0a1ea55a60857c76317e3cd952241b1a124b
      127.09 real       789.66 user       583.73 sys
          9002024960  maximum resident set size
                   0  swaps
         10785154288  peak memory footprint
RESULT swapouts run=after-gemma-32-22 when=after pages=67410722
RESULT m37_step build=after step=guest-gemma-32-22
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-guest out/gemma3-int.bin out/m37/after-gemma-32-22.claim out/m37/after-gemma-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=25359792 gas=32223411 gas_of_stage=32220200 poseidon2=15 sha_compress=25 public_values_bytes=0 wall_s=0.4
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=54469350 gas=62499858 gas_of_stage=30276447 poseidon2=48070 sha_compress=25 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=109278275 gas=124728711 gas_of_stage=62228853 poseidon2=87175 sha_compress=25 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=112690172 gas=128504540 gas_of_stage=3775829 poseidon2=92724 sha_compress=25 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=152616619 gas=171931288 gas_of_stage=43426748 poseidon2=92900 sha_compress=25 public_values_bytes=0 wall_s=2.4
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=164445170 gas=186087899 gas_of_stage=14156611 poseidon2=164276 sha_compress=1649 public_values_bytes=0 wall_s=2.7
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=176006440 gas=199786380 gas_of_stage=13698481 poseidon2=235652 sha_compress=2871 public_values_bytes=260 wall_s=2.9
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7 public_values=030000000200000055d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f240c000000696e7467656d6d61332d763101000000100000000200000032030000d49f00004a090000fa0100009c26000091020000a2950000dc9c0300140200006af70000b83a000091020000fa010000f32400005f02000010000000f0010000e3390000440200005c040000400d0000d99c03006c000000719d0300e99c03003a9d0300d59c0300eb06000013020000fa010000da1d0000520800008f0d2b5ed7d31d783b63be7030ca3a3c658ee50c15cbd52f20232b66aba2ba71fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT m37_step build=before step=llama-32-22
RESULT swapouts run=before-llama-32-22 when=before pages=67410722
$ DESCRIPTION=descriptions/llama-3.2-1b.txt out/m37/tensor-before model-prove out/llama3-1b-int.bin tests/requests/llama3-1b-16x16.txt 22 out/m37/before-llama-32-22.proof out/m37/before-llama-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/llama3" seconds=0.239
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.336
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.881
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=25.960
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=3.769
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=8.785
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=18.206
RESULT model_phase T=32 piece=22 phase="products" seconds=5.247
RESULT model_phase T=32 piece=22 phase="batching" seconds=34.503
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=24.187
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=90.623
RESULT model_work T=32 piece=22 nonces=lookups.work:6925,open.request.work:82246,open.weights.work:82792 search_s=0.014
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=271473763 outputs_elements=19300352 R_values_s=0.002 witness_s=3.460 commit_R_s=2.358 proof_s=211.293 request_s=214.753 verify_native_s=0.170 proof_bytes=6535688 peak_rss_MB=9764.5 peak_rss_after_witness_MB=4333.1 peak_rss_after_R_MB=5608.3 R_from=saved R_values=file description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_sizes T=32 piece=22 domains=326 products=181 arguments=71 cut_sumchecks=36 zero_values=12493 cut_values=760 cut_values_every_input=2408 leaves=266757921 request_used=271473918 request_log_n=29 request_columns=17 r_used=1236574451 r_log_n=31 r_columns=74 log_e=5 exceptions=25 rows_used_range=131071 rows_used_gelu=8186 rows_used_small=41 rows_used_exp=15718
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_llama3=yes R=29f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be07 C=82386519cb9efc55605eaa2d9dfbfa5d0ea40b4392c2e42f2823c75f1c2ec82d claim_bytes=196 claim_sha256=eed7622da62c392837e683eed2276d38354cfafda82ed0164b6d99124322e55c
      221.36 real      1346.73 user       970.31 sys
          9764454400  maximum resident set size
                   0  swaps
          7179574856  peak memory footprint
RESULT swapouts run=before-llama-32-22 when=after pages=67410722
RESULT m37_step build=before step=guest-llama-32-22
$ DESCRIPTION=descriptions/llama-3.2-1b.txt out/m37/tensor-before model-guest out/llama3-1b-int.bin out/m37/before-llama-32-22.claim out/m37/before-llama-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=16222935 gas=20456978 gas_of_stage=20453767 poseidon2=15 sha_compress=23 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=48887352 gas=52666204 gas_of_stage=32209226 poseidon2=61278 sha_compress=23 public_values_bytes=0 wall_s=0.8
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=90340818 gas=98792507 gas_of_stage=46126303 poseidon2=95307 sha_compress=23 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=93421282 gas=102189358 gas_of_stage=3396851 poseidon2=100668 sha_compress=23 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=117464690 gas=128338610 gas_of_stage=26149252 poseidon2=100850 sha_compress=23 public_values_bytes=0 wall_s=1.9
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=129023434 gas=142032313 gas_of_stage=13693703 poseidon2=172226 sha_compress=1241 public_values_bytes=0 wall_s=2.1
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=141981650 gas=158703173 gas_of_stage=16670860 poseidon2=243602 sha_compress=5305 public_values_bytes=260 wall_s=2.4
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866 public_values=030000000200000029f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be070c000000696e746c6c616d61332d7631010000001000000000f4010017030000aacd00007308000017010000a233000008020000459a00000b000000430100004c520100843a0000080200001701000039360000c10100001000000035040000c92e000007bc00000b0000004328000017010000120c00000d00000042020000f81b00003e02000060040000921c000037010000dd2700000b00000082386519cb9efc55605eaa2d9dfbfa5d0ea40b4392c2e42f2823c75f1c2ec82d4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT m37_step build=g1 step=llama-32-22
RESULT swapouts run=g1-llama-32-22 when=before pages=67410722
$ DESCRIPTION=descriptions/llama-3.2-1b.txt out/m37/tensor-g1 model-prove out/llama3-1b-int.bin tests/requests/llama3-1b-16x16.txt 22 out/m37/g1-llama-32-22.proof out/m37/g1-llama-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/llama3" seconds=0.336
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.324
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.885
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=25.986
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=4.017
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=9.266
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=19.208
RESULT model_phase T=32 piece=22 phase="products" seconds=5.526
RESULT model_phase T=32 piece=22 phase="batching" seconds=35.298
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=24.243
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=90.723
RESULT model_work T=32 piece=22 nonces=lookups.work:3422,open.request.work:49088,open.weights.work:67257 search_s=0.010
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=271473763 outputs_elements=19300352 R_values_s=0.002 witness_s=3.548 commit_R_s=2.357 proof_s=214.287 request_s=217.835 verify_native_s=0.174 proof_bytes=6535688 peak_rss_MB=9086.8 peak_rss_after_witness_MB=4338.5 peak_rss_after_R_MB=5613.7 R_from=saved R_values=file description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_sizes T=32 piece=22 domains=326 products=181 arguments=71 cut_sumchecks=36 zero_values=12493 cut_values=760 cut_values_every_input=2408 leaves=266757921 request_used=271473918 request_log_n=29 request_columns=17 r_used=1236574451 r_log_n=31 r_columns=74 log_e=5 exceptions=25 rows_used_range=131071 rows_used_gelu=8186 rows_used_small=41 rows_used_exp=15718
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_llama3=yes R=29f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be07 C=02cad9240e5c2a57a156bd5b3496b73c600a8265d7aa527329a6122813478d01 claim_bytes=196 claim_sha256=eed7622da62c392837e683eed2276d38354cfafda82ed0164b6d99124322e55c
      222.68 real      1373.32 user       975.33 sys
          9086844928  maximum resident set size
                   0  swaps
          7388536224  peak memory footprint
RESULT swapouts run=g1-llama-32-22 when=after pages=67410722
RESULT m37_step build=g1 step=guest-llama-32-22
$ DESCRIPTION=descriptions/llama-3.2-1b.txt out/m37/tensor-g1 model-guest out/llama3-1b-int.bin out/m37/g1-llama-32-22.claim out/m37/g1-llama-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=16223684 gas=20457564 gas_of_stage=20454353 poseidon2=15 sha_compress=23 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=48888398 gas=52667012 gas_of_stage=32209448 poseidon2=61278 sha_compress=23 public_values_bytes=0 wall_s=0.8
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=90341046 gas=98792844 gas_of_stage=46125832 poseidon2=95307 sha_compress=23 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=93421397 gas=102189625 gas_of_stage=3396781 poseidon2=100668 sha_compress=23 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=117464805 gas=128338878 gas_of_stage=26149253 poseidon2=100850 sha_compress=23 public_values_bytes=0 wall_s=1.9
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=129023638 gas=142032984 gas_of_stage=13694106 poseidon2=172226 sha_compress=1241 public_values_bytes=0 wall_s=2.1
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=141981571 gas=158703519 gas_of_stage=16670535 poseidon2=243602 sha_compress=5305 public_values_bytes=260 wall_s=2.4
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866 public_values=030000000200000029f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be070c000000696e746c6c616d61332d7631010000001000000000f4010017030000aacd00007308000017010000a233000008020000459a00000b000000430100004c520100843a0000080200001701000039360000c10100001000000035040000c92e000007bc00000b0000004328000017010000120c00000d00000042020000f81b00003e02000060040000921c000037010000dd2700000b00000002cad9240e5c2a57a156bd5b3496b73c600a8265d7aa527329a6122813478d014bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT m37_step build=after step=llama-32-22
RESULT swapouts run=after-llama-32-22 when=before pages=67410722
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-prove out/llama3-1b-int.bin tests/requests/llama3-1b-16x16.txt 22 out/m37/after-llama-32-22.proof out/m37/after-llama-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/llama3" seconds=0.232
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.320
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.881
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=29.871
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=3.974
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=9.207
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=19.136
RESULT model_phase T=32 piece=22 phase="products" seconds=5.473
RESULT model_phase T=32 piece=22 phase="batching" seconds=35.425
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=27.582
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=90.614
RESULT model_work T=32 piece=22 nonces=lookups.work:38288,open.request.work:19288,open.weights.work:40052 search_s=0.008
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=271473763 outputs_elements=19300352 R_values_s=0.002 witness_s=3.436 commit_R_s=2.359 proof_s=221.293 request_s=224.728 verify_native_s=0.160 proof_bytes=6545432 peak_rss_MB=9658.8 peak_rss_after_witness_MB=4335.1 peak_rss_after_R_MB=5610.4 R_from=saved R_values=file description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_sizes T=32 piece=22 domains=326 products=181 arguments=71 cut_sumchecks=36 zero_values=12493 cut_values=760 cut_values_every_input=2408 leaves=266757921 request_used=271473918 request_log_n=29 request_columns=20 r_used=1236574451 r_log_n=31 r_columns=74 log_e=5 exceptions=25 rows_used_range=131071 rows_used_gelu=8186 rows_used_small=41 rows_used_exp=15718
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_llama3=yes R=29f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be07 C=6f8f0976f6b9cf1201ae5b55481c06093a47f270ab5ccf6b3b2efb2ffaf83140 claim_bytes=196 claim_sha256=eed7622da62c392837e683eed2276d38354cfafda82ed0164b6d99124322e55c
      229.53 real      1407.54 user      1015.98 sys
          9658826752  maximum resident set size
                   0  swaps
          7407754776  peak memory footprint
RESULT swapouts run=after-llama-32-22 when=after pages=67410722
RESULT m37_step build=after step=guest-llama-32-22
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-guest out/llama3-1b-int.bin out/m37/after-llama-32-22.claim out/m37/after-llama-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=16233399 gas=20464079 gas_of_stage=20460868 poseidon2=15 sha_compress=23 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=48898113 gas=52673441 gas_of_stage=32209362 poseidon2=61278 sha_compress=23 public_values_bytes=0 wall_s=0.8
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=90350736 gas=98799223 gas_of_stage=46125782 poseidon2=95307 sha_compress=23 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=93431087 gas=102196003 gas_of_stage=3396780 poseidon2=100668 sha_compress=23 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=117834929 gas=128559331 gas_of_stage=26363328 poseidon2=100850 sha_compress=23 public_values_bytes=0 wall_s=1.9
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=129432499 gas=142298447 gas_of_stage=13739116 poseidon2=172226 sha_compress=1241 public_values_bytes=0 wall_s=2.1
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=142390604 gas=158969287 gas_of_stage=16670840 poseidon2=243602 sha_compress=5305 public_values_bytes=260 wall_s=2.4
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866 public_values=030000000200000029f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be070c000000696e746c6c616d61332d7631010000001000000000f4010017030000aacd00007308000017010000a233000008020000459a00000b000000430100004c520100843a0000080200001701000039360000c10100001000000035040000c92e000007bc00000b0000004328000017010000120c00000d00000042020000f81b00003e02000060040000921c000037010000dd2700000b0000006f8f0976f6b9cf1201ae5b55481c06093a47f270ab5ccf6b3b2efb2ffaf831404bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
$ sha out/m37/after-gemma-32-22.proof out/m37/before-gemma-32-22.proof out/m37/g1-gemma-32-22.proof out/m37/after-llama-32-22.proof out/m37/before-llama-32-22.proof out/m37/g1-llama-32-22.proof
ea664dd786299936e8b4c5b6e6df2363818cc29194503f45bb07cd833da78e4a  out/m37/after-gemma-32-22.proof
56fb622b93c9b484b7e8e889bbc3422bee9349d4f7da5578fec9ee1ee6eae19b  out/m37/before-gemma-32-22.proof
56fb622b93c9b484b7e8e889bbc3422bee9349d4f7da5578fec9ee1ee6eae19b  out/m37/g1-gemma-32-22.proof
1b6b78c55abf95b64391ac57c141593d33cc25c02561e83c4b1d7b9262534fbd  out/m37/after-llama-32-22.proof
016279768588d71cf743fb08155857e7a3e674ae8fa180f0f40d4ce78afaf7e0  out/m37/before-llama-32-22.proof
e77424650c3a21cd8a92da58b5c8a0124170959c03a774bf59887fec238a22aa  out/m37/g1-llama-32-22.proof

## 5. After's tamper cases on Gemma 3 270M's and Llama 3.2 1B's requests at a piece of 2^22, natively and in the guest
RESULT m37_step build=after step=gemma-tamper
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-tamper out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22
RESULT model_tamper made=59 cases_s=2841.9
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:505:5" message="proof reader: the proof's version is not 7" expected="proof reader: the proof's version is not 7" native="proof reader: the proof's version is not 7" gas=65518 witness="" change="the proof's version is 6, that of M28 to M32"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:508:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=65666 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:509:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=65622 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:301:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=34727971 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:510:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=65798 witness="" change="202 queries"
RESULT model_tamper case=6 name="lookups' work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=39089394 witness="" change="the nonce of the proof of work before the lookups' challenges + 1"
RESULT model_tamper case=7 name="request's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of the request: the proof of work before its queries does not hold" expected="opening of the request: the proof of work before its queries does not hold" native="opening of the request: the proof of work before its queries does not hold" gas=171977716 witness="" change="the nonce of the proof of work before the request's queries + 1"
RESULT model_tamper case=8 name="R's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of R: the proof of work before its queries does not hold" expected="opening of R: the proof of work before its queries does not hold" native="opening of R: the proof of work before its queries does not hold" gas=186131381 witness="" change="the nonce of the proof of work before R's queries + 1"
RESULT model_tamper case=9 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:130:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=39091004 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=10 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=39092190 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=11 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=39092944 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=12 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=39099303 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=13 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=57805898 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=14 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=62502589 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=15 name="zero round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=123569065 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=16 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=123836528 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=17 name="cut round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=124097302 witness="" change="a round of a cut domain's sumcheck at a further argument's point (logits) + 1"
RESULT model_tamper case=18 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=124162806 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (logits) + 1"
RESULT model_tamper case=19 name="product round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=128304646 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=20 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:438:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=128325192 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=21 name="batch round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=146387009 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=22 name="row" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=171998935 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=23 name="R's path" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=186150371 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=24 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=199785007 witness="" change="a word after the proof"
RESULT model_tamper case=25 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=199784381 witness="" change="the proof's last word removed"
RESULT model_tamper case=26 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=39089394 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=27 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=63633 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=28 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=63673 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=29 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=65330 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=30 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the semantics identifier is not intgemma3-v1" expected="the claim: the semantics identifier is not intgemma3-v1" native="the claim: the semantics identifier is not intgemma3-v1" gas=65817 witness="" change="the semantics identifier intgemma3-v2"
RESULT model_tamper case=31 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=66816 witness="" change="the request twice in one claim"
RESULT model_tamper case=32 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=66059 witness="" change="the prompt's first token removed"
RESULT model_tamper case=33 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=65959 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=34 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=39089394 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=35 name="description" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=39089601 witness="" change="the model's name in the description with a letter more"
RESULT model_tamper case=36 name="described sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=37070537 witness="" change="a layer fewer in the description (one more for a model of one)"
RESULT model_tamper case=37 name="unbuilt operation" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:499:86" message="the description: this program does not prove LayerNorm" expected="the description: this program does not prove LayerNorm" native="the description: this program does not prove LayerNorm" gas=51152 witness="" change="LayerNorm for RMSNorm in the description"
RESULT model_tamper case=38 name="embedding" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=62789775 witness="relation 1 of embed is not zero at index 0; relation 0 of n1 is not zero at index 0; relation 10 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=39 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=124909981 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=40 name="RMSNorm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=63110969 witness="relation 5 of n1 is not zero at index 0" change="the first RMSNorm's output of block 0 + 1 at index 0"
RESULT model_tamper case=41 name="norm's shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55586495 witness="relation 3 of n1 rows is not zero at index 0; relation 3 of n1 is not zero at index 0; lookup 11 of n1 at index 0: 3 is not below 2^1; relation 3 of n1 is not zero at index 1; lookup 11 of n1 at index 1: 2 is not below 2^1; relation 3 of n1 is not zero at index 2; lookup 11 of n1 at index 2: 3 is not below 2^1; relation 3 of n1 is not zero at index 3" change="the shift of row 0 of block 0's first RMSNorm's Quantise 14 -> 15, its row of the small table and its limit following it"
RESULT model_tamper case=42 name="RMSNorm's second quotient" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55586495 witness="relation 6 of n1 rows is not zero at index 0; lookup 9 of n1 rows at index 0: 102 is not below 2^4" change="the quotient of row 0 of block 0's first RMSNorm 69708 -> 28823037608529996, (ss + p) div n, and its remainder 386 -> 387: n q2 + rem2 = ss in the field, the row's later cells as they were"
RESULT model_tamper case=43 name="query norm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=63312719 witness="relation 7 of q is not zero at index 0; relation 0 of q rot is not zero at index 0" change="the norm of block 0's first query + 1 at its first entry"
RESULT model_tamper case=44 name="rotation" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=63651928 witness="relation 2 of q rot is not zero at index 0" change="block 0's rotated query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=45 name="weight" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64296597 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=46 name="later" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64296593 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=47 name="product output" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=125106824 witness="" change="the values' product of block 0 (SPEC-0004's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=48 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55586495 witness="lookup 3 of v at index 0: 131068 is not below 2^16" change="a cell of block 0's values' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=49 name="residual" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64745941 witness="relation 8 of r1 is not zero at index 0; relation 0 of n3 is not zero at index 0; relation 10 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=50 name="post norm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64745937 witness="relation 4 of r1 is not zero at index 0; relation 0 of r1 rows is not zero at index 0" change="the square of the norm's input after block 0's attention + 1 at its first element"
RESULT model_tamper case=51 name="gated" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=65508562 witness="relation 12 of mlp is not zero at index 1" change="the gated MLP's output of block 0 + 1 at index 1"
RESULT model_tamper case=52 name="gate's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55586495 witness="relation 9 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (7438, 18446744069414573182) is not a row of Gelu" change="GELU's value of the gate + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=53 name="last block" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=122846163 witness="relation 8 of r2 is not zero at index 0" change="the residual after block 17's MLP + 1 at its first element"
RESULT model_tamper case=54 name="logit" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=123569071 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=55 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55586495 witness="lookup 9 of logits at index 3932161: 281474976645110 is not below 2^16; lookup 9 of logits at index 3932267: 281474976645110 is not below 2^16; lookup 9 of logits at index 3932268: 281474976645108 is not below 2^16; lookup 9 of logits at index 3932269: 281474976645112 is not below 2^16; lookup 9 of logits at index 3932270: 281474976645113 is not below 2^16; lookup 9 of logits at index 3932271: 281474976645115 is not below 2^16; lookup 9 of logits at index 3932272: 281474976645116 is not below 2^16; lookup 9 of logits at index 3932273: 281474976645117 is not below 2^16" change="the last reply token 2130 -> 2131 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=56 name="GELU" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=186219178 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=57 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55586495 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=58 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55586495 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper case=59 name="wrong part" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:280:5" message="batching of the request: the claims do not match the committed value" expected="batching of the request: the claims do not match the committed value" native="batching of the request: the claims do not match the committed value" gas=169249201 witness="" change="the first column of block 1's n1 rows (2^5 cells) laid in block 0's part, at the place of block 0's, and block 0's in block 1's part"
RESULT model_tamper made=59 refused=59
RESULT m37_step build=after step=llama-tamper
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-tamper out/llama3-1b-int.bin tests/requests/llama3-1b-16x16.txt 22
RESULT model_tamper made=58 cases_s=4780.1 R_values=file
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:505:5" message="proof reader: the proof's version is not 7" expected="proof reader: the proof's version is not 7" native="proof reader: the proof's version is not 7" gas=62422 witness="" change="the proof's version is 6, that of M28 to M32"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:508:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=62570 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:509:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=62526 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:301:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=21959014 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:510:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=62702 witness="" change="202 queries"
RESULT model_tamper case=6 name="lookups' work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=23902106 witness="" change="the nonce of the proof of work before the lookups' challenges + 1"
RESULT model_tamper case=7 name="request's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of the request: the proof of work before its queries does not hold" expected="opening of the request: the proof of work before its queries does not hold" native="opening of the request: the proof of work before its queries does not hold" gas=128604162 witness="" change="the nonce of the proof of work before the request's queries + 1"
RESULT model_tamper case=8 name="R's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of R: the proof of work before its queries does not hold" expected="opening of R: the proof of work before its queries does not hold" native="opening of R: the proof of work before its queries does not hold" gas=142385314 witness="" change="the nonce of the proof of work before R's queries + 1"
RESULT model_tamper case=9 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:130:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=23903707 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=10 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=23904912 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=11 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=23905585 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=12 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=23912026 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=13 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=49995900 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=14 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=52676131 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=15 name="zero round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=97845181 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=16 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=98127533 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=17 name="cut round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=56415548 witness="" change="a round of a cut domain's sumcheck at a further argument's point (mlp) + 1"
RESULT model_tamper case=18 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=56524232 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (mlp) + 1"
RESULT model_tamper case=19 name="product round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=101996544 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=20 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:438:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=102024687 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=21 name="batch round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=112702702 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=22 name="row" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=128623422 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=23 name="R's path" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=142416255 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=24 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=158967852 witness="" change="a word after the proof"
RESULT model_tamper case=25 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=158967238 witness="" change="the proof's last word removed"
RESULT model_tamper case=26 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=23902106 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=27 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=60584 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=28 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=60674 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=29 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=62234 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=30 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the semantics identifier is not intllama3-v1" expected="the claim: the semantics identifier is not intllama3-v1" native="the claim: the semantics identifier is not intllama3-v1" gas=62824 witness="" change="the semantics identifier intllama3-v2"
RESULT model_tamper case=31 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=63720 witness="" change="the request twice in one claim"
RESULT model_tamper case=32 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=62963 witness="" change="the prompt's first token removed"
RESULT model_tamper case=33 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=62863 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=34 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=23902106 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=35 name="description" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=23902135 witness="" change="the model's name in the description with a letter more"
RESULT model_tamper case=36 name="described sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=22229633 witness="" change="a layer fewer in the description (one more for a model of one)"
RESULT model_tamper case=37 name="unbuilt operation" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:499:86" message="the description: this program does not prove LayerNorm" expected="the description: this program does not prove LayerNorm" native="the description: this program does not prove LayerNorm" gas=49397 witness="" change="LayerNorm for RMSNorm in the description"
RESULT model_tamper case=38 name="embedding" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=52870226 witness="relation 1 of embed is not zero at index 0; relation 0 of n1 is not zero at index 0; relation 3 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=39 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=98961573 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=40 name="RMSNorm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53161954 witness="relation 5 of n1 is not zero at index 2" change="the first RMSNorm's output of block 0 + 1 at index 2"
RESULT model_tamper case=41 name="norm's shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48850062 witness="relation 3 of n1 rows is not zero at index 0; relation 3 of n1 is not zero at index 0; relation 3 of n1 is not zero at index 1; relation 3 of n1 is not zero at index 2; lookup 11 of n1 at index 2: 109 is not below 2^6; relation 3 of n1 is not zero at index 3; relation 3 of n1 is not zero at index 4; relation 3 of n1 is not zero at index 5" change="the shift of row 0 of block 0's first RMSNorm's Quantise 9 -> 10, its row of the small table and its limit following it"
RESULT model_tamper case=42 name="RMSNorm's second quotient" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48850062 witness="relation 6 of n1 rows is not zero at index 0; lookup 9 of n1 rows at index 0: 31 is not below 2^0" change="the quotient of row 0 of block 0's first RMSNorm 390824 -> 9007199253034664, (ss + p) div n, and its remainder 301 -> 302: n q2 + rem2 = ss in the field, the row's later cells as they were"
RESULT model_tamper case=43 name="query" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53342064 witness="relation 2 of q is not zero at index 0; relation 0 of q rot is not zero at index 0" change="block 0's query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=44 name="rotation" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53473532 witness="relation 2 of q rot is not zero at index 0" change="block 0's rotated query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=45 name="weight" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53953709 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=46 name="later" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53953702 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=47 name="product output" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=99130837 witness="" change="the values' product of block 0 (SPEC-0005's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=48 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48850062 witness="lookup 2 of v at index 0: 70220 is not below 2^16" change="a cell of block 0's values' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=49 name="residual" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=54429912 witness="relation 1 of r1 is not zero at index 0; relation 0 of n3 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=50 name="gated" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=54954779 witness="relation 12 of mlp is not zero at index 300" change="the gated MLP's output of block 0 + 1 at index 300"
RESULT model_tamper case=51 name="gate's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48850062 witness="relation 9 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (16368, 18446744069414583814) is not a row of Gelu" change="GELU's value of the gate + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=52 name="last block" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=97396725 witness="relation 1 of r2 is not zero at index 0" change="the residual after block 15's MLP + 1 at its first element"
RESULT model_tamper case=53 name="logit" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=97845189 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=54 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48850062 witness="lookup 9 of logits at index 1966091: 281474976645110 is not below 2^16; lookup 9 of logits at index 1966093: 281474976645112 is not below 2^16; lookup 9 of logits at index 1966105: 281474976645117 is not below 2^16; lookup 9 of logits at index 1966106: 281474976645114 is not below 2^16; lookup 9 of logits at index 1966278: 281474976645119 is not below 2^16; lookup 9 of logits at index 1966344: 281474976645117 is not below 2^16; lookup 9 of logits at index 1966359: 281474976645118 is not below 2^16; lookup 9 of logits at index 1966384: 281474976645113 is not below 2^16" change="the last reply token 11 -> 12 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=55 name="GELU" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=142416700 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=56 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48850062 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=57 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48850062 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper case=58 name="wrong part" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:280:5" message="batching of the request: the claims do not match the committed value" expected="batching of the request: the claims do not match the committed value" native="batching of the request: the claims do not match the committed value" gas=126881386 witness="" change="the first column of block 1's n1 rows (2^5 cells) laid in block 0's part, at the place of block 0's, and block 0's in block 1's part"
RESULT model_tamper made=58 refused=58

## The derived figures
$ python3 -I model/m37_layout.py out/m37/layout.log
M37: the request laid out block by block, with RMSNorm's quotient held by form (out/m37/layout.log)
== 1. the guest programs (measured)
   before (M33's): 1,609,104 bytes, SHA-256 cfcd7e44…6052, key 0x0010a84d…f3d3; SP1's set-up 0.767 s
   g1     (RMSNorm's quotient held by form alone, never recorded): 1,609,224 bytes, SHA-256 e3ffd003…b03e, key 0x00153f08…75fb; SP1's set-up 0.761 s
   after  (M37's, program.txt's): 1,622,640 bytes, SHA-256 c3bb3e47…2325, key 0x00b544c0…941a; SP1's set-up 0.766 s
   the slice's be8ee448… and the block's a7a751ce…: as M15's and M17's records have them
== 2. the request's layout (`tensor model-sizes`, derived from each description; one row of exceptions); every other count of the statement the same before and after, at 2 to 1,024 positions
   GPT-2 124M: 16 + 16 tokens 4 columns, n = 26 -> 15, n = 28; 512 + 512 tokens 211 columns, n = 32 -> 222, n = 32; 12 blocks
   Gemma 3 270M: 16 + 16 tokens 10 columns, n = 28 -> 23, n = 29; 512 + 512 tokens 335 columns, n = 33 -> 353, n = 33; 18 blocks
   Llama 3.2 1B: 16 + 16 tokens 17 columns, n = 29 -> 20, n = 29; 512 + 512 tokens 847 columns, n = 34 -> 860, n = 34; 16 blocks
   Llama 3.1 8B: 16 + 16 tokens 56 columns, n = 30 -> 68, n = 31; 512 + 512 tokens 2,440 columns, n = 36 -> 2,446, n = 36; 32 blocks
   at 512 + 512 tokens and 2^0 to 2^20 exceptions (after): gpt2 n = 32, height 2^24, 222 to 222 columns; gemma n = 33, height 2^24, 353 to 353 columns; llama n = 34, height 2^24, 860 to 860 columns; n and the height those of the soundness note's census at each number, and the columns too those of its census at M37's code
== 3. the guest's gas a column of the request's opening (derived): M33's exit test, GPT-2 124M's stage 'opening of the request', 12,801,327 PGU at 4 columns (16 + 16 tokens) and 23,876,159 at 211 (512 + 512): 53,502 PGU a column
   the layout's projected change at 512 + 512 tokens, that rate times the columns it adds (projected): GPT-2 124M +11 columns, +0.59 M PGU; Gemma 3 270M +18 columns, +0.96 M PGU; Llama 3.2 1B +13 columns, +0.70 M PGU; Llama 3.1 8B +6 columns, +0.32 M PGU
== 4. 16 + 16 tokens at 2^22: the guest's gas of each build (measured; the changes derived; the projection projected)
   GPT-2 124M: before 117,154,829, G1 117,154,773, after 118,307,446 PGU reported; with the input rows 124,444,192, 124,444,136, 125,646,513
      G1 less before -56; after less G1 +1,152,673 PGU (+0.98%), of it the opening of the request +933,891 and the batching +216,236; projected for +11 columns +588,518
   Gemma 3 270M: before 198,418,069, G1 198,420,170, after 199,786,380 PGU reported; with the input rows 206,985,676, 206,987,777, 208,412,636
      G1 less before +2,101; after less G1 +1,366,210 PGU (+0.69%), of it the opening of the request +869,537 and the batching +488,196; projected for +13 columns +695,521
   Llama 3.2 1B: before 158,703,173, G1 158,703,519, after 158,969,287 PGU reported; with the input rows 167,772,577, 167,772,923, 168,052,211
      G1 less before +346; after less G1 +265,768 PGU (+0.17%), of it the opening of the request +45,010 and the batching +214,075; projected for +3 columns +160,505
== 5. GPT-2 124M's request of 16 + 16 tokens at 2^22, three times each build (measured; the medians derived)
   before: request_s 47.154, 53.235, 49.187 s, median 49.187 s; of the phases, the medians commitment of the request 11.339 s, batching 4.035 s, opening of the request 9.477 s; the proof 5,252,920 bytes, SHA-256 09cd887f21a57368…
   g1    : request_s 47.225, 52.563, 48.695 s, median 48.695 s; of the phases, the medians commitment of the request 11.102 s, batching 4.002 s, opening of the request 9.486 s; the proof 5,252,920 bytes, SHA-256 09cd887f21a57368…
   after : request_s 75.289, 77.177, 75.718 s, median 75.718 s; of the phases, the medians commitment of the request 24.136 s, batching 5.523 s, opening of the request 21.973 s; the proof 5,288,744 bytes, SHA-256 f2869c3bca127536…
   no swap-out during a request; the three proofs of a build one file; BEFORE's the file of M33's run; G1's the same file and C; AFTER's another file, and another C: the request's root, its vector laid out otherwise
   Gemma 3 270M: before request_s 95.437 s, the proof 6,173,960 bytes; g1 request_s 94.069 s, the proof 6,173,960 bytes; after request_s 125.105 s, the proof 6,216,232 bytes; G1's proof the same file as before's
   Llama 3.2 1B: before request_s 214.753 s, the proof 6,535,688 bytes; g1 request_s 217.835 s, the proof 6,535,688 bytes; after request_s 224.728 s, the proof 6,545,432 bytes; G1's proof another file than before's
== 6. GPT-2 124M in this milestone's exit test against M33's (research/runs/M37-general.md and M33-general.md; measured, the changes derived, the projection projected); one run each, on the laptop
   512 + 512 tokens at 2^25: 211 -> 222 columns; the guest 240,764,367 -> 241,548,165 PGU reported, +783,798 (+0.33%; projected +588,518 for the columns); by stage: claim +2,905, lookup arguments +100, zero-checks -961, products -45, batching +309,451, opening of the request +471,910, opening of R +438; request_s 2037.425 -> 2087.838 s
   16 + 16 tokens at 2^22: 4 -> 15 columns; the guest 117,154,829 -> 118,307,446 PGU reported, +1,152,617 (+0.98%; projected +588,518 for the columns); by stage: claim +2,904, zero-checks -16, products -44, batching +216,236, opening of the request +933,890, opening of R -353; request_s 47.251 -> 75.144 s
== 7. AFTER's tamper cases at 2^22, natively and in the guest (measured)
   Gemma 3 270M: 59 made in 2841.9 s and refused, each with exit code 1, no public values and its message word for word; 'wrong part' in model/src/verify.rs:280:5: 'batching of the request: the claims do not match the committed value'
   Llama 3.2 1B: 58 made in 4780.1 s and refused, each with exit code 1, no public values and its message word for word; 'wrong part' in model/src/verify.rs:280:5: 'batching of the request: the claims do not match the committed value'
   a refused case shows that this change was refused, and nothing about changes that were not tried

wall time of this script: 9721 s
```

## The figures

The output of `python3 -I model/m37_layout.py` on this record, at the commit that recorded it.

```
M37: the request laid out block by block, with RMSNorm's quotient held by form (research/runs/M37-layout.md)
== 1. the guest programs (measured)
   before (M33's): 1,609,104 bytes, SHA-256 cfcd7e44…6052, key 0x0010a84d…f3d3; SP1's set-up 0.767 s
   g1     (RMSNorm's quotient held by form alone, never recorded): 1,609,224 bytes, SHA-256 e3ffd003…b03e, key 0x00153f08…75fb; SP1's set-up 0.761 s
   after  (M37's, program.txt's): 1,622,640 bytes, SHA-256 c3bb3e47…2325, key 0x00b544c0…941a; SP1's set-up 0.766 s
   the slice's be8ee448… and the block's a7a751ce…: as M15's and M17's records have them
== 2. the request's layout (`tensor model-sizes`, derived from each description; one row of exceptions); every other count of the statement the same before and after, at 2 to 1,024 positions
   GPT-2 124M: 16 + 16 tokens 4 columns, n = 26 -> 15, n = 28; 512 + 512 tokens 211 columns, n = 32 -> 222, n = 32; 12 blocks
   Gemma 3 270M: 16 + 16 tokens 10 columns, n = 28 -> 23, n = 29; 512 + 512 tokens 335 columns, n = 33 -> 353, n = 33; 18 blocks
   Llama 3.2 1B: 16 + 16 tokens 17 columns, n = 29 -> 20, n = 29; 512 + 512 tokens 847 columns, n = 34 -> 860, n = 34; 16 blocks
   Llama 3.1 8B: 16 + 16 tokens 56 columns, n = 30 -> 68, n = 31; 512 + 512 tokens 2,440 columns, n = 36 -> 2,446, n = 36; 32 blocks
   at 512 + 512 tokens and 2^0 to 2^20 exceptions (after): gpt2 n = 32, height 2^24, 222 to 222 columns; gemma n = 33, height 2^24, 353 to 353 columns; llama n = 34, height 2^24, 860 to 860 columns; n and the height those of the soundness note's census at each number, and the columns too those of its census at M37's code
== 3. the guest's gas a column of the request's opening (derived): M33's exit test, GPT-2 124M's stage 'opening of the request', 12,801,327 PGU at 4 columns (16 + 16 tokens) and 23,876,159 at 211 (512 + 512): 53,502 PGU a column
   the layout's projected change at 512 + 512 tokens, that rate times the columns it adds (projected): GPT-2 124M +11 columns, +0.59 M PGU; Gemma 3 270M +18 columns, +0.96 M PGU; Llama 3.2 1B +13 columns, +0.70 M PGU; Llama 3.1 8B +6 columns, +0.32 M PGU
== 4. 16 + 16 tokens at 2^22: the guest's gas of each build (measured; the changes derived; the projection projected)
   GPT-2 124M: before 117,154,829, G1 117,154,773, after 118,307,446 PGU reported; with the input rows 124,444,192, 124,444,136, 125,646,513
      G1 less before -56; after less G1 +1,152,673 PGU (+0.98%), of it the opening of the request +933,891 and the batching +216,236; projected for +11 columns +588,518
   Gemma 3 270M: before 198,418,069, G1 198,420,170, after 199,786,380 PGU reported; with the input rows 206,985,676, 206,987,777, 208,412,636
      G1 less before +2,101; after less G1 +1,366,210 PGU (+0.69%), of it the opening of the request +869,537 and the batching +488,196; projected for +13 columns +695,521
   Llama 3.2 1B: before 158,703,173, G1 158,703,519, after 158,969,287 PGU reported; with the input rows 167,772,577, 167,772,923, 168,052,211
      G1 less before +346; after less G1 +265,768 PGU (+0.17%), of it the opening of the request +45,010 and the batching +214,075; projected for +3 columns +160,505
== 5. GPT-2 124M's request of 16 + 16 tokens at 2^22, three times each build (measured; the medians derived)
   before: request_s 47.154, 53.235, 49.187 s, median 49.187 s; of the phases, the medians commitment of the request 11.339 s, batching 4.035 s, opening of the request 9.477 s; the proof 5,252,920 bytes, SHA-256 09cd887f21a57368…
   g1    : request_s 47.225, 52.563, 48.695 s, median 48.695 s; of the phases, the medians commitment of the request 11.102 s, batching 4.002 s, opening of the request 9.486 s; the proof 5,252,920 bytes, SHA-256 09cd887f21a57368…
   after : request_s 75.289, 77.177, 75.718 s, median 75.718 s; of the phases, the medians commitment of the request 24.136 s, batching 5.523 s, opening of the request 21.973 s; the proof 5,288,744 bytes, SHA-256 f2869c3bca127536…
   no swap-out during a request; the three proofs of a build one file; BEFORE's the file of M33's run; G1's the same file and C; AFTER's another file, and another C: the request's root, its vector laid out otherwise
   Gemma 3 270M: before request_s 95.437 s, the proof 6,173,960 bytes; g1 request_s 94.069 s, the proof 6,173,960 bytes; after request_s 125.105 s, the proof 6,216,232 bytes; G1's proof the same file as before's
   Llama 3.2 1B: before request_s 214.753 s, the proof 6,535,688 bytes; g1 request_s 217.835 s, the proof 6,535,688 bytes; after request_s 224.728 s, the proof 6,545,432 bytes; G1's proof another file than before's
== 6. GPT-2 124M in this milestone's exit test against M33's (research/runs/M37-general.md and M33-general.md; measured, the changes derived, the projection projected); one run each, on the laptop
   512 + 512 tokens at 2^25: 211 -> 222 columns; the guest 240,764,367 -> 241,548,165 PGU reported, +783,798 (+0.33%; projected +588,518 for the columns); by stage: claim +2,905, lookup arguments +100, zero-checks -961, products -45, batching +309,451, opening of the request +471,910, opening of R +438; request_s 2037.425 -> 2087.838 s
   16 + 16 tokens at 2^22: 4 -> 15 columns; the guest 117,154,829 -> 118,307,446 PGU reported, +1,152,617 (+0.98%; projected +588,518 for the columns); by stage: claim +2,904, zero-checks -16, products -44, batching +216,236, opening of the request +933,890, opening of R -353; request_s 47.251 -> 75.144 s
== 7. AFTER's tamper cases at 2^22, natively and in the guest (measured)
   Gemma 3 270M: 59 made in 2841.9 s and refused, each with exit code 1, no public values and its message word for word; 'wrong part' in model/src/verify.rs:280:5: 'batching of the request: the claims do not match the committed value'
   Llama 3.2 1B: 58 made in 4780.1 s and refused, each with exit code 1, no public values and its message word for word; 'wrong part' in model/src/verify.rs:280:5: 'batching of the request: the claims do not match the committed value'
   a refused case shows that this change was refused, and nothing about changes that were not tried
```
