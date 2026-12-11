# Record of milestone M29: Gemma 3 270M through build B's general prover, and GPT-2 124M against the build before

**State, 11 Dec 2026: done on the laptop, except the full request of Gemma 3 270M, which was not run (below).**
Milestone M29 is part 1 of roadmap item 23 ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); what was built and
decided is section 15 of [`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). Build B's general
prover now proves Gemma 3 270M as well as GPT-2 124M: the operations Gemma 3 needs are modules of the library, in a
second template, of the decoders whose queries and keys are rotated, which the description's semantics
(`intgemma3-v1`, `SPEC-0004`'s integers) chooses. There is no prover, guest or verifier of Gemma's own: one guest
program reads either model's description. This record holds the measurements, made by `scripts/m29-gemma3.sh`: the
stop rule's comparison of GPT-2 124M with the build before, and Gemma 3 270M's `R`, request, guest and tamper cases.
The exit test of the whole request, run again with the new program, is [`M29-general.md`](M29-general.md).

0 GPU-hours. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. The run read its integer weights file, `out/gemma3-int.bin`, which that script makes.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure. **A refused tamper case shows that this change was refused, and nothing about changes that were
not tried.** The gas is of SP1's executor: it is no proving time. The CPU prover's times predict no GPU, and nothing
here compares the speed of two systems: the two builds are this repository's, on one machine, in one run.

Every number below is graded:
- **measured**, with its command in the transcript below;
- **derived** by `model/m29_gemma3.py` from the RESULT lines of this record (the ratios, the gas with the input rows,
  the full request's peak memory).

Words used below. **Before** is the build of commit `72f5df1`, M28's, the last before M29, built apart from this
checkout; **after** is this milestone's build ("How to read it" below). **`request_s`** is the CPU prover's time of a
request: its witness and its proof, without `R`, which each request reads back from the file `tensor model-root`
saved. **Prover gas** (PGU) is SP1's estimate of the work its prover has for a run of the guest, from SP1's executor
with gas estimation on; **with the input rows** adds the rows SP1's report leaves out for the bytes the guest reads
(`model/m19_full.py`). **The form** of a lookup argument is how it is laid out for the verifier: here one tree an
argument. **The piece** is the largest number of lookups one argument holds.

## What was found

**Gemma 3 270M is proved by build B's general prover on the laptop's CPU**: a request of 16 + 16 tokens, its witness
the integers of build A's `crates/gemma3`, proved, verified natively and in SP1's executor, and its tamper cases
refused.

| Gemma 3 270M on the laptop's CPU | This run | Grade |
|---|---|---|
| Laid out (`tensor model-sizes`) | 438 domains, 203 products; the request's cells 151,444,287 at 32 positions (2^28, 10 columns of 2^24) and 5,617,648,495 at 1,024 (2^33, 335 columns); `R` 269,311,811 elements (2^29, 17 columns) | measured |
| `R` by streaming, saved beside the weights file | `55d65e0a…5f24`, of the file of SHA-256 `917470a3…43df` (273,120,524 bytes): committed in 26.87 s, 27.55 s the command; a peak of 3.64 GiB resident, 3.01 GiB footprint; saved, 1,073,742,136 bytes, in 0.67 s | measured |
| A request of 16 + 16 tokens at a piece of 2^22, `request_s` | 95.575 s: the witness 2.605 s, the proof 92.970 s | measured |
| Its claim | accepted; the reply the request file's; the residual stream and the logits `crates/gemma3`'s | measured |
| Its peak memory; the machine's swap-outs during it | 10.15 GiB footprint, 6.38 GiB resident; none | measured |
| Its proof; verified natively | 6,173,936 bytes; 0.160 s | measured |
| The guest on that proof, exit code 0 at every stage, public values the claim, `C` and the description's SHA-256 | 197,613,735 PGU reported, 173,850,462 cycles; 206,181,308 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^22 | measured; derived |
| The tamper cases at a piece of 2^22, natively and in the guest | 54 made, 54 refused, each with exit code 1, no public values, and its message and file word for word | measured |
| The same request at a piece of 2^27, for the lookups' memory at the full request's piece | 15.64 GiB footprint, 7.60 GiB resident; its proof 5,444,080 bytes; the machine swapped during it (below) | measured |
| The full request, 512 + 512 tokens at a piece of 2^27, its cells in mapped files | not run: a peak of 15.9 GiB footprint, 23.3 GiB resident with the mapped files' pages, against 12.8 GiB the laptop left free | derived; the free memory measured |

**GPT-2 124M is unchanged, and the stop rule is met: it stays within 5 % of the build before, in time and in gas.**

| GPT-2 124M on the laptop's CPU | Before | After | After over before | Grade |
|---|---|---|---|---|
| A request of 16 + 16 tokens at a piece of 2^22, `request_s`, three runs | 52.218, 48.926, 47.550 s | 48.810, 47.585, 47.296 s | 0.973 (the medians) | measured; the ratio derived |
| Its proof, each of the six runs | one file, 5,252,896 bytes, SHA-256 `8176da6a…` | the same file | | measured |
| The guest's prover gas on the first proof, SP1's report | 116,884,419 PGU | 116,736,285 PGU | 0.9987 | measured; the ratio derived |
| The same with the input rows | 124,173,749 PGU | 124,025,615 PGU | 0.9988 | derived |
| Peak footprint of a request | 6.22 GiB | 6.01 GiB | | measured |

- **The six proofs of GPT-2 are one file**, byte for byte, made by the two builds: its statement, its transcript and
  its witness are those of the build before. Its 50 tamper cases, and the test that its statement is M28's digest for
  digest (`gpt2.rs`), passed in the exit test ([`M29-general.md`](M29-general.md)).
- **The gas moves in the claim's stage**, 106,834 PGU less, where the guest reads the description and chooses the
  template; every other stage is within 22,000 PGU of before (stage by stage in the figures at the end). The program
  is another: 1,584,264 bytes where it had 937,064, the second template's code.
- **Beside M28's record of its build after** (another run on the same laptop, [`M28-compare.md`](M28-compare.md)):
  46.505 s and 116,884,419 PGU; this run's build after over it, 1.023 and 0.9987 (derived).
- **The guest program**: 1,584,264 bytes, SHA-256 `820f66f220b2e8094e8c4c1fec96a0be58e1df81a42a5222ce8206d3893b9a8a`,
  key `0x00a589ebc7a35d5a689d021a7c8a906001c81715f90b419ec859cff818c71b7a`, the program
  `crates/tensor-model-verifier/program.txt` records. SP1's set-up of its key took 1.283 s on the laptop, with SP1's
  client that executes and verifies and does not prove (measured); the card's set-up, which a proof needs, was not
  run. The slice's and the block's programs are those of M15's and M17's records.

**Gemma 3 270M's tamper cases.** The rotated template has 55: the 34 of every model (the proof's 22, the claim's 9,
the description's 3) and 21 of the witness, a changed value at each module of the library. The request of 16 + 16
tokens makes 54 of them: the window's case changes an attention weight before a local block's window, and Gemma 3
270M's window, 512 positions, is longer than the request. The 55, the window's case included, are made on the
synthetic models of Gemma's shape, whose window is shorter than their requests, and refused natively
(`crates/tensor/model-prove/tests/gemma3.rs`) and in the guest (`crates/tensor-host/tests/gemma3.rs`), each for its
reason. Among the 54: the semantics identifier `intgemma3-v2` in the claim (27), refused by name; LayerNorm for
RMSNorm in the description (34), refused by name, "the description: this program does not prove LayerNorm"; the
embedding (35), the token's multiplier (36), an RMSNorm (37), the norm's shift (38), the query norm (39), the rotation
(40), and the rest of the witness's modules, each refused by the check that reads it (the transcript).

**The full request was not run.** `python3 -I model/m29_gemma3.py --derive` derives its peak memory before it is run,
from GPT-2 124M's full request in M28's exit test and Gemma's layout and short requests (measured), with its
assumptions written in the script's `derive_full`: `R`'s values 2.01 GiB, one lookup argument's tree at 2^27 8.00 GiB
counted (5.74 GiB from the two short requests' footprints), the rest 5.88 GiB, GPT-2's rest grown with the cells by
1.594 times: **15.9 GiB of footprint, 23.3 GiB resident** with the mapped files' pages. The laptop has 24 GiB and left
12.8 GiB free, inactive or speculative at the start of this run, with its other programs open (measured). The short
request at 2^27 already swapped with 15.64 GiB of footprint. The full request fits the laptop only with its other
programs closed; it is left for a run made so (`scripts/m29-gemma3.sh BEFORE AFTER full`, about two hours more), and
its figure here is derived, not measured.

**The swap-outs.** The machine swapped out nothing during GPT-2's six requests, Gemma's `R` and Gemma's request at
2^22. During the request at 2^27 it swapped 50,136 pages, 0.77 GiB: that run's time (89.154 s) is not a figure to
compare, and its footprint, which counts the pages swapped out, stands. The tamper cases' step is not timed.

**Fidelity is build A's.** Build B proves the integers of `SPEC-0004` that build A's `crates/gemma3` computes (each
request's outputs are held to them), so the integer model's fidelity to the float model is the one build A measured
([`M10-exit-test.md`](M10-exit-test.md)): the float model's top token at 1,015 of 1,059 positions of the 20 prompts,
95.85 %, the lowest prompt 85.19 %; the greedy replies of 16 tokens, 234 of 320 matched leading tokens, 73.12 % (counts
measured, percentages derived there). It was not measured again.

## What was not measured, and what is left open

- **Gemma 3 270M's full request**, as above: derived, not run.
- **No SP1 proof, and nothing on a card.** The guest ran in SP1's executor with gas estimation on; SP1's set-up of the
  program on a card, and its compressed proof, were not run. The card's passes have the new kinds, held to the CPU
  prover by `crates/tensor-card`'s tests on the laptop's build (`scripts/m20-local.sh`).
- **One run of each Gemma request**, three of each GPT-2 request of 16 + 16 tokens in each build, one of each `R`.
- **The guest's memory** under SP1's bump allocator was not measured; the runs ended.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository. What follows
  is their output, scrubbed of the laptop's paths (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m29_gemma3.py` reads them. A line `RESULT m29_step build=… step=…` says which build and
  step the lines after it belong to; `RESULT swapouts` gives the machine's swap-outs before and after each timed run,
  and `RESULT free` what it left free. `tests/stage4/test_m29_gemma3.py` holds the script to this record, and refuses
  changed copies of it.
- **The builds.** Before: `out/m29/tensor-before`, built from commit `72f5df1` exported apart from this checkout
  (`git archive 72f5df1 | tar -x`, then `(cd crates/tensor-host && cargo build --release --locked)` there), named by
  its SHA-256 in the transcript; its guest is M28's recorded program, which `model/m29_gemma3.py` checks. After: this
  checkout's build, of the files committed next in `8d7e88c`; the transcript's `git status` lists them as they stood
  before that commit, on `72f5df1`.
- **The scripts.** `scripts/m29-gemma3.sh` and `model/m29_gemma3.py` were committed after the run. The script ran as
  committed but for one line of its header, made after it: the reading script refuses a run during which the machine
  swapped, except the request at 2^27, read for its memory. The transcript's last section is `model/m29_gemma3.py`'s
  output as it was then: it stopped at that swap. It was then made to read that run for its memory only, and to
  expect 54 tamper cases on this request, the window's case left out by name; the figures at the end of this record
  are its output on this record.

## How it was run

On the laptop, an Apple M4 Pro with 14 cores and 24 GiB, on power, awake (`caffeinate -i`), with other programs open:
the swap-outs were read around every timed run.

```sh
scripts/m29-gemma3.sh out/m29/tensor-before crates/tensor-host/target/release/tensor   # about 44 minutes
python3 -I model/m29_gemma3.py
```

## Transcript

The whole output of `scripts/m29-gemma3.sh out/m29/tensor-before crates/tensor-host/target/release/tensor`, run once
on the development machine in about 44 minutes (16:14 to 16:58, its log's first and last write); the script ended with
exit code 1, from `model/m29_gemma3.py`'s refusal at its end.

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
72f5df1
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/gemma3 descriptions model/m29_gemma3.py scripts/m29-gemma3.sh
 M crates/tensor-host/Cargo.lock
 M crates/tensor-host/Cargo.toml
 M crates/tensor-host/src/model.rs
 M crates/tensor/Cargo.lock
 M crates/tensor/model-prove/Cargo.toml
 M crates/tensor/model-prove/src/lib.rs
 M crates/tensor/model-prove/src/ops/attention.rs
 M crates/tensor/model-prove/src/ops/embedding.rs
 M crates/tensor/model-prove/src/ops/head.rs
 M crates/tensor/model-prove/src/ops/linear.rs
 M crates/tensor/model-prove/src/ops/mod.rs
 M crates/tensor/model-prove/src/ops/residual.rs
 M crates/tensor/model-prove/src/prover.rs
 M crates/tensor/model-prove/src/rstream.rs
 M crates/tensor/model-prove/src/tamper.rs
 M crates/tensor/model-prove/src/witness.rs
 M crates/tensor/model-prove/tests/rstream.rs
 M crates/tensor/model/src/circuit.rs
 M crates/tensor/model/src/desc.rs
 M crates/tensor/model/src/kinds.rs
 M crates/tensor/model/src/lib.rs
 M crates/tensor/model/src/ops/attention.rs
 M crates/tensor/model/src/ops/embedding.rs
 M crates/tensor/model/src/ops/head.rs
 M crates/tensor/model/src/ops/linear.rs
 M crates/tensor/model/src/ops/mod.rs
 M crates/tensor/model/src/ops/residual.rs
 M crates/tensor/model/src/pubs.rs
 M crates/tensor/model/src/verify.rs
?? crates/tensor-host/tests/gemma3.rs
?? crates/tensor/model-prove/src/ops/gated.rs
?? crates/tensor/model-prove/src/ops/rmsnorm.rs
?? crates/tensor/model-prove/src/ops/rotation.rs
?? crates/tensor/model-prove/src/rotary.rs
?? crates/tensor/model-prove/tests/gemma3.rs
?? crates/tensor/model/src/ops/gated.rs
?? crates/tensor/model/src/ops/rmsnorm.rs
?? crates/tensor/model/src/ops/rotation.rs
?? crates/tensor/model/src/rotary.rs
?? model/m29_gemma3.py
?? scripts/m29-gemma3.sh
(these files differ from the commit)
$ sha out/m29/tensor-before crates/tensor-host/target/release/tensor out/gpt2-int.bin out/gemma3-int.bin descriptions/gemma-3-270m.txt tests/requests/gpt2-16x16.txt tests/requests/gemma3-16x16.txt tests/requests/gemma3-512x512.txt
c20304a9f568ecb724e1d29ba0ff28a940e981056344ebc7325469a4b8be22c9  out/m29/tensor-before
04127d89f778604a05f990e3b70e7d8eda63c71b08592761707581f075a7b7d7  crates/tensor-host/target/release/tensor
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df  out/gemma3-int.bin
fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7  descriptions/gemma-3-270m.txt
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt
3d65f7b55f74d7f8af6c03eb249d557670b55e7a6caf038081c7451c27234db7  tests/requests/gemma3-16x16.txt
d110a60660a2ee96a6fbbb71a9914cb9150ab37c11097fc4e90f3b3b5df0af2d  tests/requests/gemma3-512x512.txt
RESULT free run=start pages_free=367000 pages_inactive=429546 pages_speculative=39340 swap_used="5869.69M"

## 1. Each build's guest program of a whole request, and the slice's and the block's programs
RESULT m29_step build=before step=program
$ out/m29/tensor-before model-program
RESULT model_program bytes=937064 sha256=88571c9b50184449a2343a86eea24091c418c3a2037c95b14d956814ea051c27 vkey=0x007f253637661f71c84dd0827bde2c58a41cc76c5ab833c9d40e5b3f4f80b217 setup_s=1.091
RESULT m29_step build=after step=program
$ crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=1584264 sha256=820f66f220b2e8094e8c4c1fec96a0be58e1df81a42a5222ce8206d3893b9a8a vkey=0x00a589ebc7a35d5a689d021a7c8a906001c81715f90b419ec859cff818c71b7a setup_s=1.283
RESULT m29_step build=after step=programs
$ crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9

## 2. GPT-2 124M: R by streaming, saved beside its weights file; then M18's request of 16 + 16 tokens at a piece of 2^22, in memory, three times each, alternating; then each build's guest on its first proof
RESULT m29_step build=after step=gpt2-root
$ crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 log_n=27 columns=8 streamed=yes commit_s=15.822 peak_rss_MB=3764.0 save_s=0.249 saved_bytes=1073742136 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 sizes=12,768,12,6,3072,50257,1024,22528,14
       16.08 real       125.28 user        54.05 sys
          3763961856  maximum resident set size
                   0  swaps
          3232599136  peak memory footprint
RESULT m29_step build=before step=small1
RESULT swapouts run=before-small1 when=before pages=2473945
$ out/m29/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m29/before-32-1.proof out/m29/before-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.042
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.069
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.085
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=11.516
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.140
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.417
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.262
RESULT model_phase T=32 piece=22 phase="products" seconds=0.937
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.754
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=10.461
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=14.504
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.247 witness_s=1.198 commit_R_s=0.738 proof_s=51.019 request_s=52.218 verify_native_s=0.137 proof_bytes=5252896 peak_rss_MB=5273.1 peak_rss_after_witness_MB=2554.7 peak_rss_after_R_MB=3645.4 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       53.68 real       326.96 user       179.64 sys
          5273092096  maximum resident set size
                   0  swaps
          6683793096  peak memory footprint
RESULT swapouts run=before-small1 when=after pages=2473945
RESULT m29_step build=after step=small1
RESULT swapouts run=after-small1 when=before pages=2473945
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m29/after-32-1.proof out/m29/after-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.040
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.062
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.086
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.940
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.117
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.075
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.068
RESULT model_phase T=32 piece=22 phase="products" seconds=0.693
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.404
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.395
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.904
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.223 witness_s=1.190 commit_R_s=0.450 proof_s=47.619 request_s=48.810 verify_native_s=0.134 proof_bytes=5252896 peak_rss_MB=7257.4 peak_rss_after_witness_MB=2529.0 peak_rss_after_R_MB=3619.6 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       49.95 real       340.00 user       198.36 sys
          7257407488  maximum resident set size
                   0  swaps
          6449944216  peak memory footprint
RESULT swapouts run=after-small1 when=after pages=2473945
RESULT m29_step build=before step=small2
RESULT swapouts run=before-small2 when=before pages=2473945
$ out/m29/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m29/before-32-2.proof out/m29/before-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.042
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.064
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.120
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=11.228
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.064
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.068
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.072
RESULT model_phase T=32 piece=22 phase="products" seconds=0.718
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.258
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.374
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.905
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.223 witness_s=1.228 commit_R_s=0.457 proof_s=47.699 request_s=48.926 verify_native_s=0.134 proof_bytes=5252896 peak_rss_MB=7524.1 peak_rss_after_witness_MB=2539.0 peak_rss_after_R_MB=3629.6 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       50.05 real       356.68 user       193.53 sys
          7524106240  maximum resident set size
                   0  swaps
          6324656152  peak memory footprint
RESULT swapouts run=before-small2 when=after pages=2473945
RESULT m29_step build=after step=small2
RESULT swapouts run=after-small2 when=before pages=2473945
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m29/after-32-2.proof out/m29/after-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.067
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.066
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.790
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.069
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.999
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.996
RESULT model_phase T=32 piece=22 phase="products" seconds=0.702
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.130
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.120
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.590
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.240 witness_s=1.175 commit_R_s=0.448 proof_s=46.410 request_s=47.585 verify_native_s=0.128 proof_bytes=5252896 peak_rss_MB=7404.9 peak_rss_after_witness_MB=2546.2 peak_rss_after_R_MB=3636.8 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.71 real       345.96 user       190.61 sys
          7404863488  maximum resident set size
                   0  swaps
          6409115696  peak memory footprint
RESULT swapouts run=after-small2 when=after pages=2473945
RESULT m29_step build=before step=small3
RESULT swapouts run=before-small3 when=before pages=2473945
$ out/m29/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m29/before-32-3.proof out/m29/before-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.041
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.063
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.072
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.909
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.077
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.022
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.050
RESULT model_phase T=32 piece=22 phase="products" seconds=0.713
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.184
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.128
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.273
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.235 witness_s=1.179 commit_R_s=0.448 proof_s=46.370 request_s=47.550 verify_native_s=0.135 proof_bytes=5252896 peak_rss_MB=7250.7 peak_rss_after_witness_MB=2518.3 peak_rss_after_R_MB=3608.9 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.67 real       348.73 user       186.40 sys
          7250673664  maximum resident set size
                   0  swaps
          6399596592  peak memory footprint
RESULT swapouts run=before-small3 when=after pages=2473945
RESULT m29_step build=after step=small3
RESULT swapouts run=after-small3 when=before pages=2473945
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m29/after-32-3.proof out/m29/after-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.040
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.068
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.071
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.610
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.074
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.982
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.985
RESULT model_phase T=32 piece=22 phase="products" seconds=0.695
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.147
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.849
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.747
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.236 witness_s=1.182 commit_R_s=0.450 proof_s=46.114 request_s=47.296 verify_native_s=0.128 proof_bytes=5252896 peak_rss_MB=7154.0 peak_rss_after_witness_MB=2552.1 peak_rss_after_R_MB=3642.7 R_from=saved description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.44 real       345.90 user       185.02 sys
          7153958912  maximum resident set size
                   0  swaps
          6445520920  peak memory footprint
RESULT swapouts run=after-small3 when=after pages=2473945
$ sha out/m29/before-32-1.proof out/m29/before-32-2.proof out/m29/before-32-3.proof out/m29/after-32-1.proof out/m29/after-32-2.proof out/m29/after-32-3.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m29/before-32-1.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m29/before-32-2.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m29/before-32-3.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m29/after-32-1.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m29/after-32-2.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m29/after-32-3.proof
RESULT m29_step build=before step=guest32
$ out/m29/tensor-before model-guest out/gpt2-int.bin out/m29/before-32-1.claim out/m29/before-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1163 gas=3209 gas_of_stage=3209 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13278990 gas=16726319 gas_of_stage=16723110 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27103014 gas=30665943 gas_of_stage=13939624 poseidon2=24522 sha_compress=20 public_values_bytes=0 wall_s=0.4
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55107428 gas=62432242 gas_of_stage=31766299 poseidon2=46048 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57626973 gas=65245445 gas_of_stage=2813203 poseidon2=49777 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81257602 gas=90796087 gas_of_stage=25550642 poseidon2=49937 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92357754 gas=103610579 gas_of_stage=12814492 poseidon2=121311 sha_compress=426 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=103728337 gas=116884419 gas_of_stage=13273840 poseidon2=192685 sha_compress=1242 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT m29_step build=after step=guest32
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m29/after-32-1.claim out/m29/after-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1165 gas=3210 gas_of_stage=3210 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13133453 gas=16619486 gas_of_stage=16616276 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=26927053 gas=30537219 gas_of_stage=13917733 poseidon2=24522 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=54912431 gas=62286267 gas_of_stage=31749048 poseidon2=46048 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57432042 gas=65099497 gas_of_stage=2813230 poseidon2=49777 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81062671 gas=90647953 gas_of_stage=25548456 poseidon2=49937 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92162823 gas=103462446 gas_of_stage=12814493 poseidon2=121311 sha_compress=426 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=103533408 gas=116736285 gas_of_stage=13273839 poseidon2=192685 sha_compress=1242 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## 3. Gemma 3 270M: laid out at each number of positions; R by streaming, saved beside its weights file
RESULT m29_step build=after step=gemma-sizes
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-sizes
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
RESULT m29_step build=after step=gemma-root
RESULT free run=gemma-root pages_free=391095 pages_inactive=336055 pages_speculative=6852 swap_used="3309.12M"
RESULT swapouts run=gemma-root when=before pages=2473945
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-root out/gemma3-int.bin
RESULT model_root R=55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24 sha256=917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df file_bytes=273120524 log_n=29 columns=17 streamed=yes commit_s=26.871 peak_rss_MB=3909.9 save_s=0.669 saved_bytes=1073742136 description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7 sizes=18,640,4,1,256,2048,262144,32768,22528,14,512,128991
       27.55 real       181.99 user       121.61 sys
          3909910528  maximum resident set size
                   0  swaps
          3233483920  peak memory footprint
RESULT swapouts run=gemma-root when=after pages=2473945

## 4. Gemma 3 270M's request of 16 + 16 tokens at a piece of 2^22: proved, verified natively, and its guest in SP1's executor
RESULT m29_step build=after step=gemma-32-22
RESULT free run=gemma-32-22 pages_free=298215 pages_inactive=355575 pages_speculative=74233 swap_used="3293.12M"
RESULT swapouts run=gemma-32-22 when=before pages=2473945
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-prove out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22 out/m29/gemma-32-22.proof out/m29/gemma-32-22.claim 
RESULT model_witness T=32 piece=22 part="the forward pass of crates/gemma3" seconds=0.065
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.217
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.316
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.004
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=18.084
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=3.020
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=6.009
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=13.582
RESULT model_phase T=32 piece=22 phase="products" seconds=1.353
RESULT model_phase T=32 piece=22 phase="batching" seconds=10.142
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=16.355
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=24.382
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=151444287 outputs_elements=14295040 R_values_s=0.606 witness_s=2.605 commit_R_s=0.762 proof_s=92.970 request_s=95.575 verify_native_s=0.160 proof_bytes=6173936 peak_rss_MB=6854.4 peak_rss_after_witness_MB=6854.4 peak_rss_after_R_MB=6854.4 R_from=saved description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_sizes T=32 piece=22 domains=438 products=203 arguments=47 cut_sumchecks=9 zero_values=21947 cut_values=18 cut_values_every_input=216 leaves=168236227 request_used=151444922 request_log_n=28 request_columns=10 r_used=269311811 r_log_n=29 r_columns=17 log_e=7 exceptions=65 rows_used_range=131071 rows_used_gelu=8213 rows_used_small=59 rows_used_exp=10295
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_gemma3=yes R=55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24 C=b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24 claim_bytes=196 claim_sha256=c3610c2cdbe62807fa0c1bc3f73c0a1ea55a60857c76317e3cd952241b1a124b
       97.74 real       622.27 user       407.05 sys
          6854443008  maximum resident set size
                   0  swaps
         10900595880  peak memory footprint
RESULT swapouts run=gemma-32-22 when=after pages=2473945
RESULT m29_step build=after step=guest-gemma-32-22
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-guest out/gemma3-int.bin out/m29/gemma-32-22.claim out/m29/gemma-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1165 gas=3210 gas_of_stage=3210 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=25339326 gas=32199351 gas_of_stage=32196141 poseidon2=15 sha_compress=25 public_values_bytes=0 wall_s=0.4
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=53765265 gas=61902380 gas_of_stage=29703029 poseidon2=48068 sha_compress=25 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=108364447 gas=123952833 gas_of_stage=62050453 poseidon2=87173 sha_compress=25 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=111701562 gas=127664940 gas_of_stage=3712107 poseidon2=92722 sha_compress=25 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=150873114 gas=170601568 gas_of_stage=42936628 poseidon2=92895 sha_compress=25 public_values_bytes=0 wall_s=2.4
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=162269033 gas=183902448 gas_of_stage=13300880 poseidon2=164269 sha_compress=837 public_values_bytes=0 wall_s=2.7
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=173850462 gas=197613735 gas_of_stage=13711287 poseidon2=235643 sha_compress=2059 public_values_bytes=260 wall_s=2.9
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7 public_values=030000000200000055d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f240c000000696e7467656d6d61332d763101000000100000000200000032030000d49f00004a090000fa0100009c26000091020000a2950000dc9c0300140200006af70000b83a000091020000fa010000f32400005f02000010000000f0010000e3390000440200005c040000400d0000d99c03006c000000719d0300e99c03003a9d0300d59c0300eb06000013020000fa010000da1d000052080000b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7

## 5. Gemma 3 270M's tamper cases at a piece of 2^22, natively and in the guest
RESULT m29_step build=after step=gemma-tamper
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-tamper out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22
RESULT model_tamper made=54 cases_s=1903.1
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:495:5" message="proof reader: the proof's version is not 6" expected="proof reader: the proof's version is not 6" native="proof reader: the proof's version is not 6" gas=65463 witness="" change="the proof's version is 5, that of M19 to M27"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:498:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=65484 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:499:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=65556 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:296:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=34703364 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:500:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=65728 witness="" change="202 queries"
RESULT model_tamper case=6 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:121:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=39048970 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=7 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:135:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=39050135 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=8 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=39050757 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=9 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:135:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=39056964 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=10 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:331:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=57257471 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=11 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:331:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=61905253 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=12 name="zero round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=122800977 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=13 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:397:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=123067655 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=14 name="cut round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=123327663 witness="" change="a round of a cut domain's sumcheck at a further argument's point (logits) + 1"
RESULT model_tamper case=15 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:397:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=123392465 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (logits) + 1"
RESULT model_tamper case=16 name="product round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=127466352 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=17 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:428:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=127486558 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=18 name="batch round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=145112650 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=19 name="row" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=170656767 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=20 name="R's path" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=183963855 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=21 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=197612359 witness="" change="a word after the proof"
RESULT model_tamper case=22 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=197611729 witness="" change="the proof's last word removed"
RESULT model_tamper case=23 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=39050757 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=24 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:491:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=63557 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=25 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:491:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=63597 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=26 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:491:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=65254 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=27 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:506:25" message="the claim: the semantics identifier is not intgemma3-v1" expected="the claim: the semantics identifier is not intgemma3-v1" native="the claim: the semantics identifier is not intgemma3-v1" gas=65738 witness="" change="the semantics identifier intgemma3-v2"
RESULT model_tamper case=28 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:506:25" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=66841 witness="" change="the request twice in one claim"
RESULT model_tamper case=29 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:506:25" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=66024 witness="" change="the prompt's first token removed"
RESULT model_tamper case=30 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:506:25" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=65871 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=31 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=39050757 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=32 name="description" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=39050964 witness="" change="the model's name in the description with a letter more"
RESULT model_tamper case=33 name="described sizes" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=37033671 witness="" change="a layer fewer in the description (one more for a model of one)"
RESULT model_tamper case=34 name="unbuilt operation" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:489:86" message="the description: this program does not prove LayerNorm" expected="the description: this program does not prove LayerNorm" native="the description: this program does not prove LayerNorm" gas=51069 witness="" change="LayerNorm for RMSNorm in the description"
RESULT model_tamper case=35 name="embedding" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=62186685 witness="relation 1 of embed is not zero at index 0; relation 0 of n1 is not zero at index 0; relation 10 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=36 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=124133471 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=37 name="RMSNorm" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=62507024 witness="relation 5 of n1 is not zero at index 0" change="the first RMSNorm's output of block 0 + 1 at index 0"
RESULT model_tamper case=38 name="norm's shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:309:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55050460 witness="relation 3 of n1 rows is not zero at index 0; relation 3 of n1 is not zero at index 0; lookup 11 of n1 at index 0: 3 is not below 2^1; relation 3 of n1 is not zero at index 1; lookup 11 of n1 at index 1: 2 is not below 2^1; relation 3 of n1 is not zero at index 2; lookup 11 of n1 at index 2: 3 is not below 2^1; relation 3 of n1 is not zero at index 3" change="the shift of row 0 of block 0's first RMSNorm's Quantise 14 -> 15, its row of the small table and its limit following it"
RESULT model_tamper case=39 name="query norm" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=62708192 witness="relation 7 of q is not zero at index 0; relation 0 of q rot is not zero at index 0" change="the norm of block 0's first query + 1 at its first entry"
RESULT model_tamper case=40 name="rotation" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=63046363 witness="relation 2 of q rot is not zero at index 0" change="block 0's rotated query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=41 name="weight" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=63688603 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=42 name="later" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=63688603 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=43 name="product output" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=124328868 witness="" change="the values' product of block 0 (SPEC-0004's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=44 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:309:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55050460 witness="lookup 3 of v at index 0: 131068 is not below 2^16" change="a cell of block 0's values' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=45 name="residual" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64136518 witness="relation 8 of r1 is not zero at index 0; relation 0 of n3 is not zero at index 0; relation 10 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=46 name="post norm" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64136511 witness="relation 4 of r1 is not zero at index 0; relation 0 of r1 rows is not zero at index 0" change="the square of the norm's input after block 0's attention + 1 at its first element"
RESULT model_tamper case=47 name="gated" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64897515 witness="relation 12 of mlp is not zero at index 1" change="the gated MLP's output of block 0 + 1 at index 1"
RESULT model_tamper case=48 name="gate's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:309:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55050460 witness="relation 9 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (7438, 18446744069414573182) is not a row of Gelu" change="GELU's value of the gate + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=49 name="last block" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=122079726 witness="relation 8 of r2 is not zero at index 0" change="the residual after block 17's MLP + 1 at its first element"
RESULT model_tamper case=50 name="logit" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=122800964 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=51 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:309:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55050460 witness="lookup 9 of logits at index 3932161: 281474976645110 is not below 2^16; lookup 9 of logits at index 3932267: 281474976645110 is not below 2^16; lookup 9 of logits at index 3932268: 281474976645108 is not below 2^16; lookup 9 of logits at index 3932269: 281474976645112 is not below 2^16; lookup 9 of logits at index 3932270: 281474976645113 is not below 2^16; lookup 9 of logits at index 3932271: 281474976645115 is not below 2^16; lookup 9 of logits at index 3932272: 281474976645116 is not below 2^16; lookup 9 of logits at index 3932273: 281474976645117 is not below 2^16" change="the last reply token 2130 -> 2131 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=52 name="GELU" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=183964826 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=53 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:309:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55050460 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=54 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:309:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55050460 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper made=54 refused=54

## 6. The same request at a piece of 2^27, the full request's: the lookups' peak memory at that piece
RESULT m29_step build=after step=gemma-32-27
RESULT free run=gemma-32-27 pages_free=466619 pages_inactive=312742 pages_speculative=5199 swap_used="3480.06M"
RESULT swapouts run=gemma-32-27 when=before pages=2541213
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-prove out/gemma3-int.bin tests/requests/gemma3-16x16.txt 27 out/m29/gemma-32-27.proof out/m29/gemma-32-27.claim 
RESULT model_witness T=32 piece=27 part="the forward pass of crates/gemma3" seconds=0.062
RESULT model_witness T=32 piece=27 part="the cells and the products' outputs" seconds=0.214
RESULT model_witness T=32 piece=27 part="the uses of the tables' rows" seconds=2.369
RESULT model_witness T=32 piece=27 part="the table of exceptions" seconds=0.004
RESULT model_phase T=32 piece=27 phase="commitment of the request" seconds=18.006
RESULT model_phase T=32 piece=27 phase="the trees' leaves" seconds=3.050
RESULT model_phase T=32 piece=27 phase="lookup arguments" seconds=6.570
RESULT model_phase T=32 piece=27 phase="zero-checks" seconds=7.751
RESULT model_phase T=32 piece=27 phase="products" seconds=1.601
RESULT model_phase T=32 piece=27 phase="batching" seconds=9.433
RESULT model_phase T=32 piece=27 phase="opening of the request" seconds=15.810
RESULT model_phase T=32 piece=27 phase="opening of R" seconds=24.240
RESULT model_argument T=32 piece=27 index=0 domains=436 lookups=7677 sides=no leaves_used=126292675 log_n=27
RESULT model_argument T=32 piece=27 index=1 domains=2 lookups=14 sides=yes leaves_used=42124032 log_n=26
RESULT model_prove T=32 P=16 R=16 piece=27 threads=14 store=memory cells_elements=151444287 outputs_elements=14295040 R_values_s=0.544 witness_s=2.651 commit_R_s=0.807 proof_s=86.503 request_s=89.154 verify_native_s=0.140 proof_bytes=5444080 peak_rss_MB=8158.9 peak_rss_after_witness_MB=8120.4 peak_rss_after_R_MB=8158.9 R_from=saved description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_sizes T=32 piece=27 domains=438 products=203 arguments=2 cut_sumchecks=0 zero_values=21947 cut_values=0 cut_values_every_input=0 leaves=168236227 request_used=151444922 request_log_n=28 request_columns=10 r_used=269311811 r_log_n=29 r_columns=17 log_e=7 exceptions=65 rows_used_range=131071 rows_used_gelu=8213 rows_used_small=59 rows_used_exp=10295
RESULT model_claim T=32 piece=27 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_gemma3=yes R=55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24 C=b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24 claim_bytes=196 claim_sha256=c3610c2cdbe62807fa0c1bc3f73c0a1ea55a60857c76317e3cd952241b1a124b
       91.37 real       522.62 user       380.82 sys
          8158904320  maximum resident set size
                   0  swaps
         16794022608  peak memory footprint
RESULT swapouts run=gemma-32-27 when=after pages=2591349

## The derived figures
$ python3 -I model/m29_gemma3.py out/m29/gemma3.log
m29_gemma3: the machine swapped during the run gemma-32-27: 50,136 pages
```

## The figures

The output of `python3 -I model/m29_gemma3.py` on this record, at the commit that recorded it.

```
M29: Gemma 3 270M through build B's general prover, and GPT-2 124M against the build before (research/runs/M29-gemma3.md)
== 1. the guest programs (measured)
   whole request, before (M28's): 937,064 bytes, SHA-256 88571c9b…, key 0x007f2536…; SP1's set-up 1.091 s
   whole request, after (program.txt): 1,584,264 bytes, SHA-256 820f66f220b2e8094e8c4c1fec96a0be58e1df81a42a5222ce8206d3893b9a8a, key 0x00a589ebc7a35d5a689d021a7c8a906001c81715f90b419ec859cff818c71b7a; SP1's set-up 1.283 s on the laptop
   the slice's be8ee448… and the block's a7a751ce…: as M15's and M17's records have them
== 2. GPT-2 124M against the build before (measured; the ratios derived)
   R by streaming: 96361072…, M19's; 15.82 s, peak 3.51 GiB resident, 3.01 GiB footprint
   before: 16 + 16 tokens at 2^22, request_s 52.218, 48.926, 47.550 s; peak footprint 6.22 GiB
   after : 16 + 16 tokens at 2^22, request_s 48.810, 47.585, 47.296 s; peak footprint 6.01 GiB
   the six proofs: one file, SHA-256 8176da6adc362718…, 5,252,896 bytes; C 8972b75e…; no swap-out during a request
   the guest's prover gas on each build's first proof, PGU, stage by stage (measured; with the input rows, derived):
                                     before         after  after - before
     read                             3,209         3,210              +1
     claim                       16,723,110    16,616,276        -106,834
     lookup arguments            13,939,624    13,917,733         -21,891
     zero-checks                 31,766,299    31,749,048         -17,251
     products                     2,813,203     2,813,230             +27
     batching                    25,550,642    25,548,456          -2,186
     opening of the request      12,814,492    12,814,493              +1
     opening of R                13,273,840    13,273,839              -1
     every stage, reported      116,884,419   116,736,285
     with the input rows        124,173,749   124,025,615
   time, 16 + 16 tokens (median of 3): 48.926 s before, 47.585 s after: 0.9726
   gas, 16 + 16 tokens, SP1's report: 116,884,419 PGU before, 116,736,285 PGU after: 0.9987
   gas, 16 + 16 tokens, with the input rows: 124,173,749 PGU before, 124,025,615 PGU after: 0.9988
   beside M28's record of its build after (another run, the same machine): 46.505 s and 116,884,419 PGU; this run's after over it 1.0232 and 0.9987
   the stop rule is met: GPT-2 124M stays within 5 % of the build before
== 3. Gemma 3 270M (measured; the gas with the input rows derived)
   laid out at 32 positions: 438 domains, 203 products, the request's cells 151,444,287 (2^28, 10 columns), R 269,311,811 (2^29, 17 columns); lookup arguments at 2^24, 2^26, 2^28: 11, 3, 1
   laid out at 1,024 positions: 438 domains, 203 products, the request's cells 5,617,648,495 (2^33, 335 columns), R 269,311,811 (2^29, 17 columns); lookup arguments at 2^24, 2^26, 2^28: none, none, 27
   R by streaming: 55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24: 273,120,524 bytes of weights, 2^29 in 17 columns, committed in 26.87 s (27.55 s the command); peak 3.64 GiB resident, 3.01 GiB footprint; saved, 1,073,742,136 bytes
   16 + 16 tokens at 2^22: request_s 95.575 s (the witness 2.605 s, the proof 92.970 s; R read back in 0.76 s), verified natively in 0.160 s; the proof 6,173,936 bytes; peak 10.15 GiB footprint, 6.38 GiB resident; C b5e5de3d…
   16 + 16 tokens at 2^27: request_s 89.154 s (the witness 2.651 s, the proof 86.503 s; R read back in 0.81 s), verified natively in 0.140 s; the proof 5,444,080 bytes; peak 15.64 GiB footprint, 7.60 GiB resident; C b5e5de3d…; the machine swapped during it, 50,136 pages (0.77 GiB): its time is not a figure to compare, its footprint counts the pages swapped out
   the guest on the proof at 2^22 (lookup arguments in the form of one tree an argument, a piece of 2^22), stage by stage, exit code 0, public values the claim, C and the description's SHA-256:
     read                             3,210 PGU          1,165 cycles
     claim                       32,196,141 PGU     25,339,326 cycles
     lookup arguments            29,703,029 PGU     53,765,265 cycles
     zero-checks                 62,050,453 PGU    108,364,447 cycles
     products                     3,712,107 PGU    111,701,562 cycles
     batching                    42,936,628 PGU    150,873,114 cycles
     opening of the request      13,300,880 PGU    162,269,033 cycles
     opening of R                13,711,287 PGU    173,850,462 cycles
     every stage, reported 197,613,735 PGU; with the input rows 206,181,308 PGU (derived)
   the tamper cases at 2^22: 54 made, 54 refused, natively and in the guest, each with exit code 1; the window's case, the 55th, is made only on a request longer than the window of 512 positions (a refused case shows that this change was refused, and nothing about changes that were not tried)
Gemma 3 270M's full request, 512 + 512 tokens at a piece of 2^27, its cells in mapped files: its peak memory, derived before it is run
   from GPT-2 124M's full request at 2^25 (M28's exit test, measured): 6.62 GiB footprint, 11.29 GiB resident; its cells 3,524,378,227
     R's values 0.93 GiB, one argument's tree 2.00 GiB (counted), the rest 3.69 GiB; the mapped files' pages in use 4.67 GiB
   Gemma 3 270M's cells 5,617,648,495 (`tensor model-sizes`, measured): 1.594 times GPT-2's
     R's values 2.01 GiB; one argument's tree at 2^27 8.00 GiB counted, 5.74 GiB from the short request at 2^27 and 2^22 (their footprints 15.64 and 10.15 GiB); the rest 5.88 GiB
   derived peak: 15.9 GiB footprint, 23.3 GiB resident with the mapped files' pages
   the machine left 12.8 GiB free, inactive or speculative at the start of the run (measured)
```
