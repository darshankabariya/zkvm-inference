# Record of milestone M28: GPT-2 124M through the operation library and its description, against the build before

**State, 11 Dec 2026: done, on the laptop.** Milestone M28 is roadmap item 22
([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); what was built is section 15 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). Its stop rule: every existing check and tamper
case passes, and the CPU prover's time and the guest's prover gas stay within 5 % of the build before, on this
laptop, measured before and after on the same requests. This record holds the measurements of that rule, made by
`scripts/m28-compare.sh` with the two builds taking turns, and of `R` made by streaming at larger sizes, made by
`scripts/m28-root-scale.sh` on made-up weights files. The exit test of the whole request, run again with the new
guest program, is [`M28-general.md`](M28-general.md).

0 GPU-hours. Only GPT-2 124M's weights; the larger files are made up, random values over a valid file's ranges, and
resemble no model. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements. Of the three, only their configuration files were read, for their descriptions; no weights of theirs.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure. The CPU prover's times predict no GPU, and nothing here compares the speed of two systems: the two
builds are this repository's, on one machine, in one run.

Every number below is graded:
- **measured**, with its command in the transcripts below;
- **derived** by `model/m28_general.py` from the RESULT lines of this record (the ratios, the time a column, the
  parameters counted from the descriptions).

Words used below. **Before** is the build of commit `a7ec9be`, the last before M28, built in a worktree of its own;
**after** is this milestone's build, at commit `fe06c04` for the comparison ("The builds" below). **`request_s`** is the CPU prover's time
of a request: its witness and its proof, without `R`, as since M19; before makes `R` in memory for every request,
after reads it from the file `tensor model-root` saved. **Prover gas** (PGU) is SP1's estimate of the work its
prover has for a run of the guest, from SP1's executor with gas estimation on; **with the input rows** adds the rows
SP1's report leaves out for the bytes the guest reads (`model/m19_full.py`).

## What was found

**The stop rule is met: GPT-2 124M stays within 5 % of the build before, in time and in gas.**

| GPT-2 124M on the laptop's CPU | Before | After | After over before | Grade |
|---|---|---|---|---|
| A request of 16 + 16 tokens at a piece of 2^22, `request_s`, three runs | 47.181, 46.709, 46.374 s | 47.038, 46.434, 46.505 s | 0.996 (the medians) | measured; the ratio derived |
| The full request, 512 + 512 tokens at a piece of 2^25, its cells in mapped files, `request_s` | 2,065.066 s | 2,056.266 s | 0.996 | measured; the ratio derived |
| Its witness and its proof | 365.407 s and 1,699.658 s | 372.495 s and 1,683.770 s | | measured |
| The prover's peak memory in the full request | 11.88 GiB | 11.77 GiB | | measured |
| The guest's prover gas on the request of 16 + 16 tokens, SP1's report | 116,661,851 PGU | 116,884,419 PGU | 1.002 | measured; the ratio derived |
| The same with the input rows | 123,950,269 PGU | 124,173,749 PGU | 1.002 | derived |
| The guest's prover gas on the full request's proof, SP1's report | 238,039,465 PGU | 238,288,559 PGU | 1.001 | measured; the ratio derived |
| The same with the input rows (one tree a lookup argument, a piece of 2^25) | 251,418,499 PGU | 251,668,505 PGU | 1.001 | derived |
| The control, M15's slice at 1,024 positions, the same code in both builds, just before each full request | 19.013 s | 19.490 s | 1.025 | measured; the ratio derived |

- **The two builds differ by less than the machine moved.** The control took 2.5 % longer before the second full
  request than before the first; the requests took 0.4 % less in the build after.
- **The gas grows by 0.1 % to 0.2 %, all of it in the claim's stage** (stage by stage in the figures at the end): the
  guest reads the description, 729 bytes, and hashes it, 12 more blocks of SHA-256 (`sha_compress` 8 and 20), and the
  transcript takes its SHA-256. Every other stage is within 5,500 PGU of before.
- **The same `R`, the same `C`, proofs of the same size.** Both builds made `R`
  `96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777`, M19's and M27's. Each request's `C` is the same
  in both builds (`8972b75e…` on 16 + 16 tokens, `733e0561…` on the full request), and so is its proof's size
  (5,252,896 and 9,638,768 bytes); the proofs' bytes differ, since the transcript takes the proof's version and the
  description's SHA-256.
- **`R`:**

| `R` of GPT-2 124M's weights file, 2^27 elements | Before: in memory | After: by streaming | Grade |
|---|---|---|---|
| Committed | 15.46 s | 15.79 s | measured |
| Peak resident memory; peak footprint | 4.82 GiB; 4.13 GiB | 3.50 GiB; 3.01 GiB | measured |
| Saved, once per model | | 1,073,742,136 bytes in 0.29 s | measured |
| In each request, outside its time | made again: 15.43 to 15.63 s | read back from the saved file: 0.37 to 0.45 s | measured |

- **The guest programs**: before, M24's, as M24 to M27 recorded it (857,296 bytes, SHA-256 `aecc1086…`); after,
  937,064 bytes, SHA-256 `88571c9b50184449a2343a86eea24091c418c3a2037c95b14d956814ea051c27`, key
  `0x007f253637661f71c84dd0827bde2c58a41cc76c5ab833c9d40e5b3f4f80b217`, the program
  `crates/tensor-model-verifier/program.txt` records. SP1's set-up of its key took 0.688 s on the laptop, with SP1's
  client that executes and verifies and does not prove (measured); the card's set-up, which a proof needs, was not
  run here.

**`R` by streaming at larger sizes** (`scripts/m28-root-scale.sh`, at commit `546f04b`, on made-up files of GPT-2's
decoder, random values over a valid file's ranges, which resemble no model):

| `R` by streaming | GPT-2 124M | Made up: 24 layers of width 2,048, an MLP of 8,192 | Made up: 40 layers of width 4,096, an MLP of 16,384 | Grade |
|---|---|---|---|---|
| The weights file | 128,057,104 bytes | 1,324,185,680 bytes | 8,290,729,296 bytes | measured |
| `R`'s elements; its columns of 2^24 | 2^27; 8 | 2^31; 79 | 2^33; 493 | measured |
| Committed | 15.79 s | 103.47 s | 631.76 s | measured |
| A column | 1.97 s | 1.31 s | 1.28 s | derived |
| Peak footprint: the command's own memory | 3.01 GiB | 3.02 GiB | 3.04 GiB | measured |
| Peak resident memory, the mapped file's pages counted | 3.50 GiB | 4.63 GiB | 11.13 GiB | measured |
| Saved, the tree without its leaves | 1,073,742,136 bytes | 1,073,742,136 bytes | 1,073,742,136 bytes | measured |

- **The commitment's own memory does not grow with the model**: 3.01 to 3.04 GiB from 2^27 to 2^33 elements, since
  a larger model has more columns of 2^24, not longer ones. The resident memory adds the mapped file's pages, which
  the system takes back without swapping; the machine swapped out nothing during either. The time grows with the
  columns, about 1.3 s a column on the larger files.
- **The saved file is the same size at every size**: the tree without its leaves, over the codeword's 2^25 rows.
- **The models described, by their parameters** (derived from `descriptions/`): Gemma 3 270M 268,098,176, so at
  least 2^28 elements of `R`; Llama 3.2 1B 1,235,814,400, at least 2^31; Llama 3.1 8B 8,030,261,248, at least 2^33.
  How many elements a model's `R` has is set when its layout is built: these powers are lower bounds, and the two
  made-up files are of the two larger.
- **A request on such a model** would still lay `R`'s values out in memory, 8 bytes each: 16 GiB at 2^31 and 64 GiB
  at 2^33 (derived). No request was proved on the made-up files.

## What was not measured, and what is left open

- **One run of each full request**, three of each request of 16 + 16 tokens, one of each `R`; the two builds took
  turns in one run, with the control between them.
- **No other model was proved.** The descriptions of Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B are refused by the
  guest, by the operations they lack (`crates/tensor/model`'s tests); the larger files of `R` are made up, and no
  request was proved on them: a request needs every operation of a model, and its prover still lays `R`'s values out
  in memory (`docs/07-stage4-build-b.md`, section 15).
- **Nothing ran on a card.** The card's passes (`crates/tensor-card`) are held to the CPU prover by their tests on the
  laptop's build (`scripts/m20-local.sh`); SP1's set-up and proof of the new program on a card are the next stage's
  to measure.
- **The guest's memory** under SP1's bump allocator was not measured; the runs ended.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository. What follows
  is their output, scrubbed of the laptop's paths (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m28_general.py` reads them. A line `RESULT m28_step build=… step=…` says which build and
  step the lines after it belong to; `RESULT swapouts` gives the machine's swap-outs before and after each timed run,
  and `RESULT free` what it left free.
- **The builds.** Before: `out/baseline/tensor`, built from commit `a7ec9be` in a worktree of its own
  (`(cd crates/tensor-host && cargo build --release --locked)`), named by its SHA-256 in the transcript; its guest is
  M24's recorded program, which `model/m28_general.py` checks. After: this checkout's build at commit `fe06c04`, the
  commit of the library, the description, the guest and `R` by streaming.
- **The scripts.** The comparison ran at commit `fe06c04` with `scripts/m28-compare.sh` as committed next, in
  `dd62ee9` (the swap-outs read around every run were added before the run and committed after it). The
  transcript's last section is `model/m28_general.py`'s output as it was then: its section 4 printed only its
  heading. The script was then made to print the gas stage by stage, and the figures at the end of this record are
  its output on this record at the commit that recorded it.
- **One change to the transcripts.** The comparison's script printed the saved file's size with `ls -l`, whose line
  names the file's owner: in that line the owner's name is replaced by `<user>`, as `scrub` replaces the laptop's
  paths. Both scripts now print the sizes with `wc -c`, as the transcript of `R` at larger sizes shows.

## How it was run

On the laptop, an Apple M4 Pro with 14 cores and 24 GiB, on power, with other programs closed: a first run was
stopped during the build before's full request, since the machine had swapped while other programs were open, and
was made again from the start; this record is the second run. Then, after the exit test of
[`M28-general.md`](M28-general.md), `scripts/m28-root-scale.sh` on the same laptop, twice. Its first run, at commit
`dd62ee9`, gave the same roots, but its command then read the whole weights file into memory after the commitment,
only to print the file's length and the model's sizes, which made the peak footprint at 2^33 9.27 GB where the
commitment holds about 3 GB. `tensor model-root` now reads them through the file's mapping (commit `546f04b`), and
this record holds the second run, at that commit.

```sh
scripts/m28-compare.sh out/baseline/tensor crates/tensor-host/target/release/tensor   # 4,603 s
scripts/m28-root-scale.sh                                                                # 743 s
python3 -I model/m28_general.py
```

## Transcript of the comparison

The whole output of `scripts/m28-compare.sh out/baseline/tensor crates/tensor-host/target/release/tensor`, run once on the development
machine in 4,603 s; it ended with exit code 0.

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
$ uname -srm
Darwin 24.6.0 arm64
$ git rev-parse --short HEAD
fe06c04
$ sha out/baseline/tensor crates/tensor-host/target/release/tensor out/gpt2-int.bin tests/requests/gpt2-512x512.txt tests/requests/gpt2-16x16.txt
3f287190cdf95011902ea9393cb59a688f4d8bb0f2270e0693e0cacd39616a58  out/baseline/tensor
79f0ada7eebe71138f8016e5025ae091bb5e3257adf1892b650dcb34c590094d  crates/tensor-host/target/release/tensor
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
18380e9e73a344ae8572c406fce2d38adb3527f89af78b5558793e2b38d64753  tests/requests/gpt2-512x512.txt
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt
RESULT free run=start pages_free=693249 pages_inactive=253573 pages_speculative=147169 swap_used="678.50M"

## 1. Each build's guest program of a whole request
RESULT m28_step build=before step=program
$ out/baseline/tensor model-program
RESULT model_program bytes=857296 sha256=aecc1086a667e3088b4ff5167c41d982f763d36e299352426662c3e70c391371 vkey=0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6
RESULT m28_step build=after step=program
$ crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=937064 sha256=88571c9b50184449a2343a86eea24091c418c3a2037c95b14d956814ea051c27 vkey=0x007f253637661f71c84dd0827bde2c58a41cc76c5ab833c9d40e5b3f4f80b217 setup_s=0.688

## 2. R of the whole weights file: in memory before, by streaming after (saved beside the weights file)
RESULT m28_step build=before step=root
RESULT swapouts run=root-before when=before pages=1846837
$ out/baseline/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 elements=134217728 log_n=27 columns=8 values_s=0.203 commit_s=15.460 peak_rss_MB=5173.5 sizes=12,768,12,6,3072,50257,1024,22528,14
       15.91 real       131.51 user        58.05 sys
          5173526528  maximum resident set size
                   0  swaps
          4437069856  peak memory footprint
RESULT swapouts run=root-before when=after pages=1846837
RESULT m28_step build=after step=root
RESULT swapouts run=root-after when=before pages=1846837
$ crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 log_n=27 columns=8 streamed=yes commit_s=15.789 peak_rss_MB=3763.2 save_s=0.289 saved_bytes=1073742136 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 sizes=12,768,12,6,3072,50257,1024,22528,14
       16.10 real       132.60 user        56.20 sys
          3763208192  maximum resident set size
                   0  swaps
          3231927344  peak memory footprint
RESULT swapouts run=root-after when=after pages=1846837
$ ls -l out/gpt2-int.bin.r
-rw-r--r--@ 1 <user>  staff  1073742136 11 Dec 01:56 out/gpt2-int.bin.r

## 3. M18's request of 16 + 16 tokens at a piece of 2^22, in memory, three times each, alternating
RESULT m28_step build=before step=small1
RESULT swapouts run=before-small1 when=before pages=1846837
$ out/baseline/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m28/before-32-1.proof out/m28/before-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.040
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.051
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.059
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.654
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.068
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.953
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.988
RESULT model_phase T=32 piece=22 phase="products" seconds=0.679
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.878
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.135
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.667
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.205 witness_s=1.153 commit_R_s=15.493 proof_s=46.028 request_s=47.181 verify_native_s=0.131 proof_bytes=5252896 peak_rss_MB=7797.8 peak_rss_after_witness_MB=2547.0 peak_rss_after_R_MB=6037.3
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       63.28 real       478.71 user       247.75 sys
          7797784576  maximum resident set size
                   0  swaps
          6174414896  peak memory footprint
RESULT swapouts run=before-small1 when=after pages=1846837
RESULT m28_step build=after step=small1
RESULT swapouts run=after-small1 when=before pages=1846837
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m28/after-32-1.proof out/m28/after-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.059
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.112
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.813
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.053
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.961
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.980
RESULT model_phase T=32 piece=22 phase="products" seconds=0.675
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.893
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.103
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.341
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.212 witness_s=1.213 commit_R_s=0.370 proof_s=45.825 request_s=47.038 verify_native_s=0.131 proof_bytes=5252896 peak_rss_MB=7847.1 peak_rss_after_witness_MB=2615.3 peak_rss_after_R_MB=3705.9 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.02 real       351.56 user       184.76 sys
          7847116800  maximum resident set size
                   0  swaps
          6290217008  peak memory footprint
RESULT swapouts run=after-small1 when=after pages=1846837
RESULT m28_step build=before step=small2
RESULT swapouts run=before-small2 when=before pages=1846837
$ out/baseline/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m28/before-32-2.proof out/m28/before-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.037
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.064
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.036
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.827
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.059
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.941
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.971
RESULT model_phase T=32 piece=22 phase="products" seconds=0.681
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.881
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.648
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.556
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.208 witness_s=1.139 commit_R_s=15.634 proof_s=45.570 request_s=46.709 verify_native_s=0.131 proof_bytes=5252896 peak_rss_MB=7831.2 peak_rss_after_witness_MB=2561.1 peak_rss_after_R_MB=6051.5
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       62.94 real       485.08 user       238.97 sys
          7831207936  maximum resident set size
                   0  swaps
          6186440752  peak memory footprint
RESULT swapouts run=before-small2 when=after pages=1846837
RESULT m28_step build=after step=small2
RESULT swapouts run=after-small2 when=before pages=1846837
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m28/after-32-2.proof out/m28/after-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.053
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.063
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.752
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.055
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.947
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.943
RESULT model_phase T=32 piece=22 phase="products" seconds=0.663
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.878
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.556
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.477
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.209 witness_s=1.157 commit_R_s=0.368 proof_s=45.276 request_s=46.434 verify_native_s=0.132 proof_bytes=5252896 peak_rss_MB=7789.4 peak_rss_after_witness_MB=2574.8 peak_rss_after_R_MB=3665.5 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       47.41 real       349.44 user       181.57 sys
          7789363200  maximum resident set size
                   0  swaps
          6208296960  peak memory footprint
RESULT swapouts run=after-small2 when=after pages=1846837
RESULT m28_step build=before step=small3
RESULT swapouts run=before-small3 when=before pages=1846837
$ out/baseline/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m28/before-32-3.proof out/m28/before-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.042
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.060
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.042
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.701
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.043
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.937
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.921
RESULT model_phase T=32 piece=22 phase="products" seconds=0.680
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.845
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.618
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.476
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.207 witness_s=1.146 commit_R_s=15.537 proof_s=45.228 request_s=46.374 verify_native_s=0.131 proof_bytes=5252896 peak_rss_MB=7784.9 peak_rss_after_witness_MB=2605.7 peak_rss_after_R_MB=6096.0
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       62.51 real       479.65 user       239.57 sys
          7784939520  maximum resident set size
                   0  swaps
          6108944408  peak memory footprint
RESULT swapouts run=before-small3 when=after pages=1846837
RESULT m28_step build=after step=small3
RESULT swapouts run=after-small3 when=before pages=1846837
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m28/after-32-3.proof out/m28/after-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.052
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.048
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.656
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.050
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.915
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.966
RESULT model_phase T=32 piece=22 phase="products" seconds=0.659
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.881
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.051
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.179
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.206 witness_s=1.142 commit_R_s=0.375 proof_s=45.363 request_s=46.505 verify_native_s=0.132 proof_bytes=5252896 peak_rss_MB=7794.4 peak_rss_after_witness_MB=2566.2 peak_rss_after_R_MB=3656.9 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       47.49 real       347.47 user       183.90 sys
          7794360320  maximum resident set size
                   0  swaps
          6297360432  peak memory footprint
RESULT swapouts run=after-small3 when=after pages=1846837
$ sha out/m28/before-32-1.proof out/m28/before-32-2.proof out/m28/before-32-3.proof out/m28/after-32-1.proof out/m28/after-32-2.proof out/m28/after-32-3.proof
1d9da395234276ef1c41a9622edbf6348576e09ca7ffc17593705eb8b6cf4959  out/m28/before-32-1.proof
1d9da395234276ef1c41a9622edbf6348576e09ca7ffc17593705eb8b6cf4959  out/m28/before-32-2.proof
1d9da395234276ef1c41a9622edbf6348576e09ca7ffc17593705eb8b6cf4959  out/m28/before-32-3.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m28/after-32-1.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m28/after-32-2.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m28/after-32-3.proof
RESULT m28_step build=before step=guest32
$ out/baseline/tensor model-guest out/gpt2-int.bin out/m28/before-32-1.claim out/m28/before-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1321 gas=4111 gas_of_stage=4111 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13184819 gas=16502916 gas_of_stage=16498805 poseidon2=13 sha_compress=8 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27008843 gas=30442979 gas_of_stage=13940063 poseidon2=24520 sha_compress=8 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55009001 gas=62206290 gas_of_stage=31763311 poseidon2=46046 sha_compress=8 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57528051 gas=65019142 gas_of_stage=2812852 poseidon2=49775 sha_compress=8 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81158680 gas=90569784 gas_of_stage=25550642 poseidon2=49935 sha_compress=8 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92262553 gas=103387746 gas_of_stage=12817962 poseidon2=121309 sha_compress=414 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=103633446 gas=116661851 gas_of_stage=13274105 poseidon2=192683 sha_compress=1230 public_values_bytes=298 wall_s=1.8
RESULT model_guest public_values_bytes=298 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000
RESULT m28_step build=after step=guest32
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m28/after-32-1.claim out/m28/after-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1163 gas=3209 gas_of_stage=3209 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13278990 gas=16726319 gas_of_stage=16723110 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27103014 gas=30665943 gas_of_stage=13939624 poseidon2=24522 sha_compress=20 public_values_bytes=0 wall_s=0.4
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55107428 gas=62432242 gas_of_stage=31766299 poseidon2=46048 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57626973 gas=65245445 gas_of_stage=2813203 poseidon2=49777 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81257602 gas=90796087 gas_of_stage=25550642 poseidon2=49937 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92357754 gas=103610579 gas_of_stage=12814492 poseidon2=121311 sha_compress=426 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=103728337 gas=116884419 gas_of_stage=13273840 poseidon2=192685 sha_compress=1242 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## 4. The full request at a piece of 2^25, its cells in mapped files of out/m28/store, each after the control
$ crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 10 out/m28/slice-1024.bin
RESULT data T=1024 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=fa1233dbb520dfcb0eb9da4e2b5630a45c87c6faff08d322a95e65019a02a2e2 u_checked=yes
RESULT m28_step build=before step=control
RESULT swapouts run=control-before when=before pages=1846837
$ out/baseline/tensor prove out/m28/slice-1024.bin out/m28/slice-proof-before.bin
RESULT phase T=1024 phase="commitment of the request" seconds=10.616
RESULT phase T=1024 phase="lookup argument" seconds=1.936
RESULT phase T=1024 phase="zero-check" seconds=0.964
RESULT phase T=1024 phase="matrix product" seconds=0.001
RESULT phase T=1024 phase="batching" seconds=0.410
RESULT phase T=1024 phase="opening of the request" seconds=3.148
RESULT phase T=1024 phase="opening of R" seconds=1.650
RESULT prove T=1024 threads=14 commit_R_s=3.568 witness_s=0.263 proof_s=18.750 request_s=19.013 verify_native_s=0.093 proof_bytes=4082824 peak_rss_MB=10811.8 peak_rss_after_R_MB=1393.9 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       22.70 real       239.83 user        40.07 sys
         10811768832  maximum resident set size
                   0  swaps
          9567412456  peak memory footprint
RESULT swapouts run=control-before when=after pages=1846837
RESULT m28_step build=before step=full
RESULT free run=full-before pages_free=603680 pages_inactive=324708 pages_speculative=130789 swap_used="678.50M"
RESULT swapouts run=full-before when=before pages=1846837
$ out/baseline/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt 25 out/m28/before-1024.proof out/m28/before-1024.claim out/m28/store
RESULT model_witness T=1024 piece=25 part="the forward pass of crates/model" seconds=0.794
RESULT model_witness T=1024 piece=25 part="the cells and the products' outputs" seconds=294.626
RESULT model_witness T=1024 piece=25 part="the uses of the tables' rows" seconds=69.972
RESULT model_witness T=1024 piece=25 part="the table of exceptions" seconds=0.007
RESULT model_phase T=1024 piece=25 phase="commitment of the request" seconds=292.589
RESULT model_phase T=1024 piece=25 phase="the trees' leaves" seconds=103.842
RESULT model_phase T=1024 piece=25 phase="lookup arguments" seconds=164.947
RESULT model_phase T=1024 piece=25 phase="zero-checks" seconds=418.557
RESULT model_phase T=1024 piece=25 phase="products" seconds=5.150
RESULT model_phase T=1024 piece=25 phase="batching" seconds=373.335
RESULT model_phase T=1024 piece=25 phase="opening of the request" seconds=327.043
RESULT model_phase T=1024 piece=25 phase="opening of R" seconds=14.187
RESULT model_argument T=1024 piece=25 index=0 domains=4 lookups=67 sides=no leaves_used=29399041 log_n=25
RESULT model_argument T=1024 piece=25 index=1 domains=4 lookups=25 sides=no leaves_used=25165840 log_n=25
RESULT model_argument T=1024 piece=25 index=2 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=3 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=4 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=5 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=6 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=7 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=8 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=9 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=10 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=11 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=12 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=13 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=14 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=15 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=16 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=17 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=18 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=19 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=20 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=21 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=22 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=23 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=24 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=25 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=26 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=27 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=28 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=29 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=30 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=31 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=32 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=33 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=34 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=35 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=36 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=37 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=38 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=39 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=40 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=41 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=42 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=43 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=44 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=45 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=46 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=47 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=48 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=49 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=50 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=51 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=52 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=53 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=54 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=55 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=56 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=57 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=58 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=59 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=60 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=61 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=62 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=63 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=64 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=65 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=66 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=67 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=68 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=69 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=70 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=71 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=72 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=73 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=74 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=75 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=76 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=77 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=78 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=79 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=80 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=81 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=82 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=83 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=84 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=85 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=86 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=87 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=88 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=89 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=90 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=91 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=92 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=93 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=94 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=95 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=96 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=97 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=98 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=99 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=100 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=101 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=102 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=103 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=104 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=105 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=106 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=107 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=108 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=109 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=110 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=111 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=112 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=113 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=114 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=115 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=116 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=117 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=118 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=119 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=120 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=121 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=122 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=123 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=124 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=125 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=126 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=127 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=128 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=129 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=130 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=131 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=132 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=133 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=134 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=135 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=136 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=137 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=138 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=139 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=140 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=141 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=142 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=143 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=144 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=145 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=146 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=147 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=148 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=149 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=150 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=151 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=152 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=153 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=154 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=155 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=156 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=157 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=158 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=159 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=160 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=161 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=162 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=163 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=164 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=165 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=166 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=167 domains=3 lookups=58 sides=no leaves_used=27288576 log_n=25
RESULT model_argument T=1024 piece=25 index=168 domains=1 lookups=18 sides=no leaves_used=9437184 log_n=24
RESULT model_argument T=1024 piece=25 index=169 domains=1 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=170 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=171 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=172 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=173 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=174 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=175 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=176 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=177 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=178 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=179 domains=1 lookups=4 sides=yes leaves_used=200832 log_n=18
RESULT model_prove T=1024 P=512 R=512 piece=25 threads=14 store=mapped cells_elements=3524378227 outputs_elements=396886528 R_values_s=0.209 witness_s=365.407 commit_R_s=15.425 proof_s=1699.658 request_s=2065.066 verify_native_s=0.255 proof_bytes=9638768 peak_rss_MB=12170.2 peak_rss_after_witness_MB=9332.6 peak_rss_after_R_MB=9332.6
RESULT model_sizes T=1024 piece=25 domains=198 products=102 arguments=180 cut_sumchecks=105 zero_values=12014 cut_values=2963 cut_values_every_input=16983 leaves=5291248833 request_used=3524398702 request_log_n=32 request_columns=211 r_used=124663300 r_log_n=27 r_columns=8 log_e=12 exceptions=3793 rows_used_range=131071 rows_used_gelu=14010 rows_used_small=42 rows_used_exp=22528
RESULT model_claim T=1024 piece=25 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
     2081.25 real      8872.92 user      4519.71 sys
         12170231808  maximum resident set size
                   0  swaps
          7057585264  peak memory footprint
RESULT swapouts run=full-before when=after pages=1846837
RESULT m28_step build=before step=guest1024
$ out/baseline/tensor model-guest out/gpt2-int.bin out/m28/before-1024.claim out/m28/before-1024.proof
RESULT model_guest T=1024 stop=0 stage="read" exit=0 cycles=1321 gas=4111 gas_of_stage=4111 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=1024 stop=1 stage="claim" exit=0 cycles=17613265 gas=21331883 gas_of_stage=21327772 poseidon2=261 sha_compress=8 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=1024 stop=2 stage="lookup arguments" exit=0 cycles=104813987 gas=105410101 gas_of_stage=84078218 poseidon2=184026 sha_compress=8 public_values_bytes=0 wall_s=2.0
RESULT model_guest T=1024 stop=3 stage="zero-checks" exit=0 cycles=153340747 gas=160480943 gas_of_stage=55070842 poseidon2=225367 sha_compress=8 public_values_bytes=0 wall_s=2.7
RESULT model_guest T=1024 stop=4 stage="products" exit=0 cycles=157391060 gas=164840694 gas_of_stage=4359751 poseidon2=229321 sha_compress=8 public_values_bytes=0 wall_s=2.7
RESULT model_guest T=1024 stop=5 stage="batching" exit=0 cycles=190275221 gas=200824754 gas_of_stage=35984060 poseidon2=229499 sha_compress=8 public_values_bytes=0 wall_s=3.2
RESULT model_guest T=1024 stop=6 stage="opening of the request" exit=0 cycles=206640369 gas=224714367 gas_of_stage=23889613 poseidon2=300873 sha_compress=10970 public_values_bytes=0 wall_s=3.6
RESULT model_guest T=1024 stop=7 stage="opening of R" exit=0 cycles=218025903 gas=238039465 gas_of_stage=13325098 poseidon2=372247 sha_compress=11848 public_values_bytes=4266 wall_s=3.8
RESULT model_guest public_values_bytes=4266 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000000020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f0c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000
RESULT m28_step build=after step=control
RESULT swapouts run=control-after when=before pages=1846837
$ crates/tensor-host/target/release/tensor prove out/m28/slice-1024.bin out/m28/slice-proof-after.bin
RESULT phase T=1024 phase="commitment of the request" seconds=10.721
RESULT phase T=1024 phase="lookup argument" seconds=2.042
RESULT phase T=1024 phase="zero-check" seconds=1.005
RESULT phase T=1024 phase="matrix product" seconds=0.002
RESULT phase T=1024 phase="batching" seconds=0.415
RESULT phase T=1024 phase="opening of the request" seconds=3.311
RESULT phase T=1024 phase="opening of R" seconds=1.693
RESULT prove T=1024 threads=14 commit_R_s=3.675 witness_s=0.280 proof_s=19.209 request_s=19.490 verify_native_s=0.092 proof_bytes=4082824 peak_rss_MB=10870.5 peak_rss_after_R_MB=1394.0 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       23.29 real       244.36 user        39.79 sys
         10870489088  maximum resident set size
                   0  swaps
          9566757048  peak memory footprint
RESULT swapouts run=control-after when=after pages=1846837
RESULT m28_step build=after step=full
RESULT free run=full-after pages_free=693343 pages_inactive=311458 pages_speculative=23626 swap_used="654.50M"
RESULT swapouts run=full-after when=before pages=1846837
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt 25 out/m28/after-1024.proof out/m28/after-1024.claim out/m28/store
RESULT model_witness T=1024 piece=25 part="the forward pass of crates/model" seconds=0.848
RESULT model_witness T=1024 piece=25 part="the cells and the products' outputs" seconds=301.653
RESULT model_witness T=1024 piece=25 part="the uses of the tables' rows" seconds=69.977
RESULT model_witness T=1024 piece=25 part="the table of exceptions" seconds=0.008
RESULT model_phase T=1024 piece=25 phase="commitment of the request" seconds=297.084
RESULT model_phase T=1024 piece=25 phase="the trees' leaves" seconds=101.771
RESULT model_phase T=1024 piece=25 phase="lookup arguments" seconds=148.532
RESULT model_phase T=1024 piece=25 phase="zero-checks" seconds=417.883
RESULT model_phase T=1024 piece=25 phase="products" seconds=5.086
RESULT model_phase T=1024 piece=25 phase="batching" seconds=371.620
RESULT model_phase T=1024 piece=25 phase="opening of the request" seconds=327.446
RESULT model_phase T=1024 piece=25 phase="opening of R" seconds=14.339
RESULT model_argument T=1024 piece=25 index=0 domains=4 lookups=67 sides=no leaves_used=29399041 log_n=25
RESULT model_argument T=1024 piece=25 index=1 domains=4 lookups=25 sides=no leaves_used=25165840 log_n=25
RESULT model_argument T=1024 piece=25 index=2 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=3 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=4 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=5 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=6 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=7 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=8 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=9 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=10 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=11 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=12 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=13 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=14 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=15 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=16 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=17 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=18 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=19 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=20 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=21 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=22 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=23 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=24 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=25 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=26 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=27 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=28 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=29 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=30 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=31 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=32 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=33 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=34 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=35 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=36 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=37 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=38 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=39 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=40 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=41 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=42 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=43 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=44 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=45 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=46 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=47 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=48 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=49 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=50 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=51 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=52 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=53 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=54 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=55 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=56 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=57 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=58 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=59 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=60 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=61 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=62 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=63 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=64 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=65 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=66 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=67 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=68 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=69 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=70 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=71 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=72 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=73 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=74 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=75 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=76 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=77 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=78 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=79 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=80 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=81 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=82 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=83 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=84 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=85 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=86 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=87 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=88 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=89 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=90 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=91 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=92 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=93 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=94 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=95 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=96 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=97 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=98 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=99 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=100 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=101 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=102 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=103 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=104 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=105 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=106 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=107 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=108 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=109 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=110 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=111 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=112 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=113 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=114 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=115 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=116 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=117 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=118 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=119 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=120 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=121 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=122 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=123 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=124 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=125 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=126 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=127 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=128 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=129 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=130 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=131 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=132 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=133 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=134 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=135 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=136 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=137 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=138 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=139 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=140 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=141 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=142 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=143 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=144 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=145 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=146 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=147 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=148 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=149 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=150 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=151 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=152 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=153 domains=3 lookups=58 sides=no leaves_used=27308032 log_n=25
RESULT model_argument T=1024 piece=25 index=154 domains=2 lookups=26 sides=no leaves_used=27262976 log_n=25
RESULT model_argument T=1024 piece=25 index=155 domains=3 lookups=17 sides=no leaves_used=16777232 log_n=25
RESULT model_argument T=1024 piece=25 index=156 domains=1 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=157 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=158 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=159 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=160 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=161 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=162 domains=0 lookups=2 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=163 domains=5 lookups=73 sides=no leaves_used=19099648 log_n=25
RESULT model_argument T=1024 piece=25 index=164 domains=1 lookups=18 sides=no leaves_used=18874368 log_n=25
RESULT model_argument T=1024 piece=25 index=165 domains=1 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=166 domains=0 lookups=8 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=167 domains=3 lookups=58 sides=no leaves_used=27288576 log_n=25
RESULT model_argument T=1024 piece=25 index=168 domains=1 lookups=18 sides=no leaves_used=9437184 log_n=24
RESULT model_argument T=1024 piece=25 index=169 domains=1 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=170 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=171 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=172 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=173 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=174 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=175 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=176 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=177 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=178 domains=0 lookups=1 sides=no leaves_used=33554432 log_n=25
RESULT model_argument T=1024 piece=25 index=179 domains=1 lookups=4 sides=yes leaves_used=200832 log_n=18
RESULT model_prove T=1024 P=512 R=512 piece=25 threads=14 store=mapped cells_elements=3524378227 outputs_elements=396886528 R_values_s=0.234 witness_s=372.495 commit_R_s=0.446 proof_s=1683.770 request_s=2056.266 verify_native_s=0.256 proof_bytes=9638768 peak_rss_MB=12055.8 peak_rss_after_witness_MB=9493.2 peak_rss_after_R_MB=9493.2 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=1024 piece=25 domains=198 products=102 arguments=180 cut_sumchecks=105 zero_values=12014 cut_values=2963 cut_values_every_input=16983 leaves=5291248833 request_used=3524398702 request_log_n=32 request_columns=211 r_used=124663300 r_log_n=27 r_columns=8 log_e=12 exceptions=3793 rows_used_range=131071 rows_used_gelu=14010 rows_used_small=42 rows_used_exp=22528
RESULT model_claim T=1024 piece=25 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
     2057.47 real      8802.38 user      4478.46 sys
         12055773184  maximum resident set size
                   0  swaps
          7107622048  peak memory footprint
RESULT swapouts run=full-after when=after pages=1846837
RESULT m28_step build=after step=guest1024
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m28/after-1024.claim out/m28/after-1024.proof
RESULT model_guest T=1024 stop=0 stage="read" exit=0 cycles=1163 gas=3209 gas_of_stage=3209 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=1024 stop=1 stage="claim" exit=0 cycles=17732553 gas=21577889 gas_of_stage=21574680 poseidon2=263 sha_compress=20 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=1024 stop=2 stage="lookup arguments" exit=0 cycles=104933275 gas=105655344 gas_of_stage=84077455 poseidon2=184028 sha_compress=20 public_values_bytes=0 wall_s=1.9
RESULT model_guest T=1024 stop=3 stage="zero-checks" exit=0 cycles=153468017 gas=160731648 gas_of_stage=55076304 poseidon2=225369 sha_compress=20 public_values_bytes=0 wall_s=2.7
RESULT model_guest T=1024 stop=4 stage="products" exit=0 cycles=157518825 gas=165091749 gas_of_stage=4360101 poseidon2=229323 sha_compress=20 public_values_bytes=0 wall_s=2.7
RESULT model_guest T=1024 stop=5 stage="batching" exit=0 cycles=190402986 gas=201076124 gas_of_stage=35984375 poseidon2=229501 sha_compress=20 public_values_bytes=0 wall_s=3.2
RESULT model_guest T=1024 stop=6 stage="opening of the request" exit=0 cycles=206766906 gas=224965595 gas_of_stage=23889471 poseidon2=300875 sha_compress=10982 public_values_bytes=0 wall_s=3.5
RESULT model_guest T=1024 stop=7 stage="opening of R" exit=0 cycles=218150127 gas=238288559 gas_of_stage=13322964 poseidon2=372249 sha_compress=11860 public_values_bytes=4226 wall_s=3.8
RESULT model_guest public_values_bytes=4226 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000000020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## 5. The derived figures
$ python3 -I model/m28_general.py --compare out/m28/compare.log
M28: GPT-2 124M through the operation library and its description, against the build before (out/m28/compare.log)
== 1. the guest programs of a whole request (measured)
   before: 857,296 bytes, SHA-256 aecc1086…, key 0x000e8c89… (M24 to M27's)
   after:  937,064 bytes, SHA-256 88571c9b…, key 0x007f2536… (program.txt); SP1's set-up of it 0.688 s on the laptop
== 2. R of the whole weights file (measured)
   the same root from both: 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777
   before, in memory: committed in 15.46 s; peak 4.82 GiB resident, 4.13 GiB footprint; made again for every request
   after, by streaming: committed in 15.79 s; peak 3.50 GiB resident, 3.01 GiB footprint; saved in 0.29 s, 1,073,742,136 bytes, read back by each request
   in a request: R made in 15.43 to 15.63 s before, read back in 0.37 to 0.45 s after (measured; outside the request's time, as since M19)
== 3. the CPU prover's time of a request, the witness and the proof (measured)
   before: 16 + 16 tokens at 2^22: 47.181, 46.709, 46.374 s; 512 + 512 tokens at 2^25: 2065.066 s (the witness 365.407 s, the proof 1699.658 s), peak 11.88 GiB
   after : 16 + 16 tokens at 2^22: 47.038, 46.434, 46.505 s; 512 + 512 tokens at 2^25: 2056.266 s (the witness 372.495 s, the proof 1683.770 s), peak 11.77 GiB
   the control just before each full request: 19.013 s before, 19.490 s after: 1.025 times (the same code in both builds: how much the machine moved)
   swap-outs during the requests: none; around R and the controls: control-after 0 pages, control-before 0 pages, root-after 0 pages, root-before 0 pages
== 4. the guest's prover gas on each build's proof (measured; with the input rows, derived)
== 5. after over before (derived); the stop rule: at most 1.05
   time, 16 + 16 tokens (median of 3): 46.709 s before, 46.505 s after: 0.9956
   time, 512 + 512 tokens: 2,065.066 s before, 2,056.266 s after: 0.9957
   gas, 16 + 16 tokens, SP1's report: 116,661,851 PGU before, 116,884,419 PGU after: 1.0019
   gas, 16 + 16 tokens, with the input rows: 123,950,269 PGU before, 124,173,749 PGU after: 1.0018
   gas, 512 + 512 tokens, SP1's report: 238,039,465 PGU before, 238,288,559 PGU after: 1.0010
   gas, 512 + 512 tokens, with the input rows: 251,418,499 PGU before, 251,668,505 PGU after: 1.0010
   the stop rule is met: GPT-2 124M stays within 5 %

wall time of this script: 4603 s
```

## Transcript of R at larger sizes

The whole output of `scripts/m28-root-scale.sh`, run once on the development machine after the exit test of
[`M28-general.md`](M28-general.md), in 743 s; it ended with exit code 0.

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
$ uname -srm
Darwin 24.6.0 arm64
$ git rev-parse --short HEAD
546f04b
RESULT free run=start pages_free=747109 pages_inactive=262617 pages_speculative=95398 swap_used="622.50M"

## R by streaming of a made-up file of GPT-2's decoder: 24 layers, width 2048, 16 heads, MLP 8192
$ <repo>/convert/.venv/bin/python -I -m intgpt2.scale --layers 24 --width 2048 --heads 16 --mlp 8192 ../out/m28/scale/scale31.bin
RESULT scale_file bytes=1324185680 values=1314210820 layers=24 width=2048 heads=16 mlp=8192 description=../out/m28/scale/scale31.txt
RESULT m28_step build=after step=scale31
RESULT swapouts run=scale31 when=before pages=1846837
$ env DESCRIPTION=out/m28/scale/scale31.txt <repo>/crates/tensor-host/target/release/tensor model-root out/m28/scale/scale31.bin
RESULT model_root R=c331eb004c26c5052fdeb251fb12bb7717b9d202c14ab37431925378f40eb505 sha256=9e500f13714425db0d54849881ffed324b288a81059f504def3a60e8f96c6dab file_bytes=1324185680 log_n=31 columns=79 streamed=yes commit_s=103.471 peak_rss_MB=4968.7 save_s=0.278 saved_bytes=1073742136 description_sha256=068497ebcf5cea840bf5c9fda9e2cff9dd5b57e7c72e00391459e8e6ef18c390 sizes=24,2048,16,7,8192,50257,1024,22528,14
      103.76 real       562.13 user       560.56 sys
          4968710144  maximum resident set size
                   0  swaps
          3241889704  peak memory footprint
RESULT swapouts run=scale31 when=after pages=1846837
$ wc -c out/m28/scale/scale31.bin out/m28/scale/scale31.bin.r
 1324185680 out/m28/scale/scale31.bin
 1073742136 out/m28/scale/scale31.bin.r
 2397927816 total

## R by streaming of a made-up file of GPT-2's decoder: 40 layers, width 4096, 32 heads, MLP 16384
$ <repo>/convert/.venv/bin/python -I -m intgpt2.scale --layers 40 --width 4096 --heads 32 --mlp 16384 ../out/m28/scale/scale33.bin
RESULT scale_file bytes=8290729296 values=8266869572 layers=40 width=4096 heads=32 mlp=16384 description=../out/m28/scale/scale33.txt
RESULT m28_step build=after step=scale33
RESULT swapouts run=scale33 when=before pages=1846837
$ env DESCRIPTION=out/m28/scale/scale33.txt <repo>/crates/tensor-host/target/release/tensor model-root out/m28/scale/scale33.bin
RESULT model_root R=d517af585091e777a7451c5a68f2a75e94114327a5f3b3202c5f5a791c45b338 sha256=eb0e7c03b18285648efcdebf97810f92f1435128ae24e1861b02618669952bf0 file_bytes=8290729296 log_n=33 columns=493 streamed=yes commit_s=631.758 peak_rss_MB=11954.5 save_s=0.654 saved_bytes=1073742136 description_sha256=6a86504444236666d31172f6ae541080695338a870492b94d2bad15edb715912 sizes=40,4096,32,7,16384,50257,1024,22528,14
      632.44 real      3094.58 user      3589.29 sys
         11954470912  maximum resident set size
                   0  swaps
          3264521000  peak memory footprint
RESULT swapouts run=scale33 when=after pages=1846837
$ wc -c out/m28/scale/scale33.bin out/m28/scale/scale33.bin.r
 8290729296 out/m28/scale/scale33.bin
 1073742136 out/m28/scale/scale33.bin.r
 9364471432 total

wall time of this script: 743 s
```

## The figures

The output of `python3 -I model/m28_general.py` on this record, at the commit that recorded it:

```
$ python3 -I model/m28_general.py
M28: GPT-2 124M through the operation library and its description, against the build before (research/runs/M28-compare.md)
== 1. the guest programs of a whole request (measured)
   before: 857,296 bytes, SHA-256 aecc1086…, key 0x000e8c89… (M24 to M27's)
   after:  937,064 bytes, SHA-256 88571c9b…, key 0x007f2536… (program.txt); SP1's set-up of it 0.688 s on the laptop
== 2. R of the whole weights file (measured)
   the same root from both: 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777
   before, in memory: committed in 15.46 s; peak 4.82 GiB resident, 4.13 GiB footprint; made again for every request
   after, by streaming: committed in 15.79 s; peak 3.50 GiB resident, 3.01 GiB footprint; saved in 0.29 s, 1,073,742,136 bytes, read back by each request
   in a request: R made in 15.43 to 15.63 s before, read back in 0.37 to 0.45 s after (measured; outside the request's time, as since M19)
== 3. the CPU prover's time of a request, the witness and the proof (measured)
   before: 16 + 16 tokens at 2^22: 47.181, 46.709, 46.374 s; 512 + 512 tokens at 2^25: 2065.066 s (the witness 365.407 s, the proof 1699.658 s), peak 11.88 GiB
   after : 16 + 16 tokens at 2^22: 47.038, 46.434, 46.505 s; 512 + 512 tokens at 2^25: 2056.266 s (the witness 372.495 s, the proof 1683.770 s), peak 11.77 GiB
   the control just before each full request: 19.013 s before, 19.490 s after: 1.025 times (the same code in both builds: how much the machine moved)
   swap-outs during the requests: none; around R and the controls: control-after 0 pages, control-before 0 pages, root-after 0 pages, root-before 0 pages, scale31 0 pages, scale33 0 pages
== 4. the guest's prover gas on each build's proof, PGU, stage by stage (measured; with the input rows, derived)
   16 + 16 tokens:        before         after
     read                             4,111         3,209
     claim                       16,498,805    16,723,110
     lookup arguments            13,940,063    13,939,624
     zero-checks                 31,763,311    31,766,299
     products                     2,812,852     2,813,203
     batching                    25,550,642    25,550,642
     opening of the request      12,817,962    12,814,492
     opening of R                13,274,105    13,273,840
     every stage, reported      116,661,851   116,884,419
     with the input rows        123,950,269   124,173,749
   512 + 512 tokens:        before         after
     read                             4,111         3,209
     claim                       21,327,772    21,574,680
     lookup arguments            84,078,218    84,077,455
     zero-checks                 55,070,842    55,076,304
     products                     4,359,751     4,360,101
     batching                    35,984,060    35,984,375
     opening of the request      23,889,613    23,889,471
     opening of R                13,325,098    13,322,964
     every stage, reported      238,039,465   238,288,559
     with the input rows        251,418,499   251,668,505
== 5. after over before (derived); the stop rule: at most 1.05
   time, 16 + 16 tokens (median of 3): 46.709 s before, 46.505 s after: 0.9956
   time, 512 + 512 tokens: 2,065.066 s before, 2,056.266 s after: 0.9957
   gas, 16 + 16 tokens, SP1's report: 116,661,851 PGU before, 116,884,419 PGU after: 1.0019
   gas, 16 + 16 tokens, with the input rows: 123,950,269 PGU before, 124,173,749 PGU after: 1.0018
   gas, 512 + 512 tokens, SP1's report: 238,039,465 PGU before, 238,288,559 PGU after: 1.0010
   gas, 512 + 512 tokens, with the input rows: 251,418,499 PGU before, 251,668,505 PGU after: 1.0010
   the stop rule is met: GPT-2 124M stays within 5 %
== 6. R by streaming at larger sizes, on made-up files of GPT-2's decoder (measured; per column, derived)
   GPT-2 124M      : 2^27 elements,    8 columns of 2^24, file    128,057,104 bytes: committed in    15.79 s, 1.97 s a column (1.00 times GPT-2's); peak 3.50 GiB resident, 3.01 GiB footprint; saved 1,073,742,136 bytes
   made up, 2^31   : 2^31 elements,   79 columns of 2^24, file  1,324,185,680 bytes: committed in   103.47 s, 1.31 s a column (0.66 times GPT-2's); peak 4.63 GiB resident, 3.02 GiB footprint; saved 1,073,742,136 bytes
   made up, 2^33   : 2^33 elements,  493 columns of 2^24, file  8,290,729,296 bytes: committed in   631.76 s, 1.28 s a column (0.65 times GPT-2's); peak 11.13 GiB resident, 3.04 GiB footprint; saved 1,073,742,136 bytes
   resident memory counts the mapped file's pages, which the system takes back without swapping; the footprint is the command's own memory
   in a request, the prover still lays R's values out in memory, 8 bytes each (derived): 1 GiB at 2^27, 16 GiB at 2^31, 64 GiB at 2^33
   the models described in descriptions/, their parameters from the description (derived), and the smallest power of two that holds them, a lower bound on their R's elements:
   gemma-3-270m :    268,098,176 parameters, at least 2^28 elements
   llama-3.2-1b :  1,235,814,400 parameters, at least 2^31 elements
   llama-3.1-8b :  8,030,261,248 parameters, at least 2^33 elements
```
