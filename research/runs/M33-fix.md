# Record of milestone M33: every challenge from three words a coordinate, and proofs of work of 16 bits

**State, 13 Dec 2026: done on the laptop. Nothing was run on a card.** Milestone M33 is part of roadmap item 5, the
soundness argument, for build B's tensor proof ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md)); the maintainer set
it on 13 Dec 2026, before release v0.2.0. [`../soundness-terms-build-b.md`](../soundness-terms-build-b.md) lists the
error terms of the tensor proof of a whole request as the program M30 recorded runs it, on formulas that are
conjectured as bounds of this protocol, and found five of them weaker than 2^-100 for each of the three models; its
section 7 names what would mend them. M33 built that (section 16 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)): each coordinate of a challenge drawn from three
words of the transcript, where it was two, and a proof of work of 16 bits before the lookups' challenges and before
each opening's queries. For the queries' term there were two ways, 16 bits of work or 241 queries. This record
measures both against the build before on GPT-2 124M, then runs Gemma 3 270M's and Llama 3.2 1B's requests and tamper
cases with the way that was kept. The exit test of the whole request with the new program is
[`M33-general.md`](M33-general.md).

0 GPU-hours. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements, each with Meta's acceptable use policy; `scripts/m30-setup.sh` downloads them from Meta's repositories,
and whoever runs that script is bound by them. The run read the integer weights files `out/gemma3-int.bin` and
`out/llama3-1b-int.bin`, which those scripts make; Llama 3.1 8B was not run.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure, and no parameter is claimed to give any level of security: the terms that led to the change, and
their values after it, are the note's, conjectured; this record measures what the change costs. **A refused tamper
case shows that this change was refused, and nothing about changes that were not tried.** The gas is of SP1's
executor: it is no proving time. The CPU prover's times predict no GPU, and nothing here compares the speed of two
systems: the three builds are this repository's, on one machine, in one run.

Every number below is graded:
- **measured**, with its command in the transcript below;
- **derived** by `model/m33_fix.py` from the RESULT lines of this record (the medians, the ratios, the stop rule, the
  gas with the input rows, the searches' permutations and their share of the proving time).

Words used below. **Before** is the build of commit `61a87bc`, `main` before M33, whose guest is the program M30
recorded (the one M32 proved on an H200); **after** is this milestone's build, at commit `19149d2`, whose guest is the
program `crates/tensor-model-verifier/program.txt` records; **Q241** is the other way: `19149d2` with 241 queries and
no proof of work before them, its draws and the lookups' proof of work kept, never recorded. **The queries** are the
positions of a committed table that each opening reads and checks: 203 before and after, 241 in Q241. **A proof of
work** of 16 bits is a nonce that the prover searches for, the first from 0 whose squeeze of the transcript has the 16
low bits of its first word zero, and that the verifier checks with one squeeze; `crates/tensor/model/src/draw.rs`,
`grind`. **`request_s`** is the CPU prover's time of a request: its witness and its proof, without `R`, which each
request reads back from the file `tensor model-root` saved. **Prover gas** (PGU) is SP1's estimate of the work its
prover has for a run of the guest, from SP1's executor with gas estimation on; **with the input rows** adds the rows
SP1's report leaves out for the bytes the guest reads (`model/m19_full.py`). **The piece** is the largest number of
lookups one argument holds.

## What was found

**The proofs of work cost less than 241 queries, and the stop rule is met.** GPT-2 124M's request of 16 + 16 tokens
(M18's) at a piece of 2^22, three times with each build, the builds in turn, no swap-out during any of the nine:

| GPT-2 124M, 16 + 16 tokens at 2^22 | Before | After | Q241 | Grade |
|---|---|---|---|---|
| `request_s`, three runs | 46.943, 47.376, 46.019 s | 46.044, 46.936, 47.299 s | 46.762, 46.040, 46.504 s | measured |
| Their median; the median of the proof's part | 46.943 s; 45.729 s | 46.936 s; 45.786 s | 46.504 s; 45.345 s | derived |
| The proof, the three of a build one file | 5,252,896 bytes, the file of [`M30-llama3.md`](M30-llama3.md) | 5,252,920 bytes | 6,045,736 bytes | measured |
| The guest on it, SP1's report | 116,753,996 PGU | 117,154,829 PGU | 122,026,342 PGU | measured |
| The guest with the input rows | 124,043,326 PGU | 124,444,192 PGU | 130,415,686 PGU | derived |
| Over before: time, the proof's size, gas reported (with the input rows) | | 0.9999, 1.0000, 1.0034 (1.0032) | 0.9906, 1.1509, 1.0452 (1.0514) | derived |

- **The stop rule is met**: after stays within 5 % of before in time and in gas (derived).
- **241 queries cost less on all three counts: no** (derived). Q241 less after: the median time −0.432 s, the proof
  +792,816 bytes, the guest +4,871,513 PGU reported (+4.16 %). So the proofs of work were built, as the plan said
  unless the queries cost less overall.
- **The searches** (after): the nonces 89,015 before the lookups' challenges, 52,882 before the request's opening's
  queries and 69,672 before `R`'s (measured); 211,572 permutations for the three, searched in order, where 2^16 =
  65,536 are expected each; each proof's searches took 0.016 to 0.017 s, at most 0.04 % of the proof's part
  (derived). Q241's one nonce is after's first: the transcript is the same up to it.
- **The programs** (measured): before's is M30's (1,605,136 bytes, SHA-256 `96491344…3e6c`), after's the one
  `program.txt` records (1,609,104 bytes, `cfcd7e44…6052`, key `0x0010a84d…f3d3`), Q241's another (1,608,496 bytes);
  the slice's and the block's programs are as M15's and M17's records have them.

With after, Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens at a piece of 2^22, one each:

| With after, 16 + 16 tokens at 2^22 | Gemma 3 270M | Llama 3.2 1B | Grade |
|---|---|---|---|
| `request_s` (the proof's part) | 93.557 s (91.001 s); the machine swapped out 14,700 pages during it: no time to compare | 205.148 s (201.716 s); no swap-out | measured |
| `R`'s values | laid out in memory | read from the mapped weights file | measured |
| Its claim | accepted on the `R` of M29's record, its reply the request file's, its outputs `crates/gemma3`'s | accepted on the `R` of M30's record, its reply the request file's, its outputs `crates/llama3`'s | measured |
| The proof; verified natively | 6,173,960 bytes; 0.168 s | 6,535,688 bytes; 0.169 s | measured |
| The guest on it, stage after stage, exit code 0, public values the claim, `C` and the description's SHA-256 | 198,418,069 PGU reported; 206,985,676 PGU with the input rows | 158,703,173 PGU reported; 167,772,577 PGU with the input rows | measured; derived |
| The nonces: the lookups', the request's opening's, `R`'s | 19,162; 42,160; 29,043 | 6,925; 82,246; 82,792 | measured |
| The tamper cases at 2^22, natively and in the guest, each with exit code 1, no public values, its message and file word for word | 57 made, 57 refused, in 1,834.9 s: every case but the window's, which a request shorter than the window lacks | 56 made, 56 refused, in 3,982.9 s | measured |

Three of each model's cases are the proofs of work, one each, each refused in `crates/tensor/model/src/draw.rs` for
its reason. GPT-2 124M's cases are run by the exit test ([`M33-general.md`](M33-general.md)).

## What was not measured, and what is left open

- **No proof of M33's program on a card, and no SP1 proof.** The guest ran in SP1's executor with gas estimation on.
  A full request with M33's program on a card needs a GPU: a stated cost in GPU-hours and the maintainer's decision.
  M32's proofs are of M30's program, which the verifier of `main` refuses as another program's; they verify at
  commit `61a87bc`.
- **The card's passes** were not run on a card: `crates/tensor-card`'s tests hold the laptop's build of them to the
  CPU prover, word for word (`scripts/m20-local.sh`).
- **Gemma 3 270M's time**: the machine swapped during its request, the laptop's other programs being open, so its
  time is no figure to compare; it is here for what it accepts and refuses. Llama 3.2 1B's request swapped nothing.
  One run of each.
- **Q241** ran on GPT-2 124M alone, without tamper cases: it was measured to choose a way, not to be kept.
- **The swap-outs** are counts of pages as `vm_stat` gives them; the page's size is not in the log.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository. What follows
  is their output; the script prints no path of the laptop's (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m33_fix.py` reads them. A line `RESULT m33_step build=… step=…` says which build and step
  the lines after it belong to; `RESULT swapouts` gives the machine's swap-outs before and after each timed run, and
  `RESULT model_work` the nonces of a proof's proofs of work and the time of their search.
  `tests/stage4/test_m33_fix.py` holds the script to this record, and refuses changed copies of it.
- **The builds.** Before: `out/m33/tensor-before` (its SHA-256 `aa3c21a5…` in the transcript), built in an export
  of commit `61a87bc`, whose crates are that commit's; its guest is M30's recorded program, which `model/m33_fix.py`
  checks against [`M30-general.md`](M30-general.md), and its proofs of GPT-2 124M's request are the file of
  [`M30-llama3.md`](M30-llama3.md), byte for byte, which it checks too. After: this checkout's build at commit
  `19149d2`. Q241: `out/m33/tensor-q241`, built in an export of `19149d2` changed by `scripts/m33-fix.sh --q241` (241
  queries, and the three calls of the proof of work before the queries taken out: the verifier's, the CPU prover's
  and the card's); compared file by file after the run, its crates differ from that commit's in those four lines
  alone.
- **The laptop's other programs were open** during the run, where the script's header asks to close them. GPT-2
  124M's nine timed runs swapped nothing; Gemma 3 270M's request swapped 14,700 pages; Llama 3.2 1B's swapped none.
- **The scripts.** `scripts/m33-fix.sh` ran as committed in `19149d2`. `model/m33_fix.py` was changed while the run
  went on, before its last step ran it: where it refused a swap during Gemma 3 270M's or Llama 3.2 1B's request, it
  reports it and names the time no figure to compare; GPT-2 124M's runs may still not swap. After the run, the script
  was given the check that before's proofs are M30's file, and its line of a swap no longer names a cause, which this
  record gives above; the header of `scripts/m33-fix.sh` was given the rule of the swaps as it now is. The transcript's last section is the reading script's output as it was then; the figures at the
  end of this record are its output on this record.

## How it was run

On the laptop, an Apple M4 Pro with 14 cores and 24 GiB, on power, awake (`caffeinate -dimsu`), its other programs
open. The builds before and Q241 were made in exports under `out/m33/`, which git ignores; they can be made again so:

```sh
mkdir -p out/m33/before-src && git archive 61a87bc | tar -x -C out/m33/before-src
(cd out/m33/before-src/crates/tensor-host && cargo build --release --locked)
cp out/m33/before-src/crates/tensor-host/target/release/tensor out/m33/tensor-before
mkdir -p out/m33/q241-src && git archive 19149d2 | tar -x -C out/m33/q241-src && scripts/m33-fix.sh --q241 out/m33/q241-src
(cd out/m33/q241-src/crates/tensor-host && cargo build --release --locked)
cp out/m33/q241-src/crates/tensor-host/target/release/tensor out/m33/tensor-q241
(cd crates/tensor-host && cargo build --release --locked)                                  # after
scripts/m33-fix.sh out/m33/tensor-before crates/tensor-host/target/release/tensor out/m33/tensor-q241   # 7,023 s
python3 -I model/m33_fix.py
```

## Transcript

The whole output of `scripts/m33-fix.sh out/m33/tensor-before crates/tensor-host/target/release/tensor
out/m33/tensor-q241`, run once on the development machine in 7,023 s (05:08 to 07:05, its log's first and last
write); it ended with exit code 0.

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
19149d2
$ git status --porcelain -- crates/tensor crates/tensor-model-guest crates/tensor-host crates/tensor-card descriptions model/m33_fix.py scripts/m33-fix.sh
(no line: these files are those of the commit)
$ sha out/m33/tensor-before crates/tensor-host/target/release/tensor out/m33/tensor-q241 out/gpt2-int.bin out/gemma3-int.bin out/llama3-1b-int.bin descriptions/gemma-3-270m.txt descriptions/llama-3.2-1b.txt tests/requests/gpt2-16x16.txt tests/requests/gemma3-16x16.txt tests/requests/llama3-1b-16x16.txt
aa3c21a525ae1a41d2eb3f2c1939a84da7ea503208eca5a4bbe04987dee850bd  out/m33/tensor-before
f83652e03fba60e1c1a2f51e75520220548649e27885f68b2c41b88dc2b735fc  crates/tensor-host/target/release/tensor
0faa695d96b7c405f528cd8e1a1e3644805cb87bbc2e20e9fd6c9e4bf089f34a  out/m33/tensor-q241
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
917470a3187c26a2950eee488ba63b1ed3e03db2c895ceb6a1d276b550dd43df  out/gemma3-int.bin
f028c2530e9bf87070bbf712f735f8e43b95c08b9f74c86e6d544aca18ce0906  out/llama3-1b-int.bin
fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7  descriptions/gemma-3-270m.txt
4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866  descriptions/llama-3.2-1b.txt
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt
3d65f7b55f74d7f8af6c03eb249d557670b55e7a6caf038081c7451c27234db7  tests/requests/gemma3-16x16.txt
7ff614b72348cce2e2e9db9e9f08885ab6ebc71c94726d4a8331d98b42f04d26  tests/requests/llama3-1b-16x16.txt

## 1. Each build's guest program of a whole request, and the slice's and the block's programs
RESULT m33_step build=before step=program
$ out/m33/tensor-before model-program
RESULT model_program bytes=1605136 sha256=9649134417595960bc97bd7bf4c325bb5b8a55b0fe60ff953bbc9a6d37c53e6c vkey=0x005cf6fa5374db562f76ebf7f6bb3ffdb4a528296a9265ab69ad7e6a99e1ce56 setup_s=0.772
RESULT m33_step build=after step=program
$ crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=1609104 sha256=cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052 vkey=0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3 setup_s=0.784
RESULT m33_step build=q241 step=program
$ out/m33/tensor-q241 model-program
RESULT model_program bytes=1608496 sha256=d3e561170b8b026c84ac073e9b20e1111c0f9b532744ae69b24f6578e14ece08 vkey=0x007e9c94148c644168260a5b2d8853324e33ee610f9104405f0095c20b95cd0a setup_s=0.797
RESULT m33_step build=after step=programs
$ crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9

## 2. GPT-2 124M: M18's request of 16 + 16 tokens at a piece of 2^22, in memory, three times each, the three builds in turn; then each build's guest on its first proof
RESULT m33_step build=before step=small1
RESULT swapouts run=before-small1 when=before pages=1040513
$ out/m33/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m33/before-32-1.proof out/m33/before-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.068
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.104
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.865
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.095
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.990
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.872
RESULT model_phase T=32 piece=22 phase="products" seconds=0.749
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.311
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.735
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.093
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.252 witness_s=1.214 commit_R_s=0.578 proof_s=45.729 request_s=46.943 verify_native_s=0.133 proof_bytes=5252896 peak_rss_MB=6494.2 peak_rss_after_witness_MB=2529.4 peak_rss_after_R_MB=2845.6 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.24 real       341.18 user       170.52 sys
          6494224384  maximum resident set size
                   0  swaps
          6648174616  peak memory footprint
RESULT swapouts run=before-small1 when=after pages=1040513
RESULT m33_step build=after step=small1
RESULT swapouts run=after-small1 when=before pages=1040513
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m33/after-32-1.proof out/m33/after-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.069
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.086
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.441
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.074
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.964
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.829
RESULT model_phase T=32 piece=22 phase="products" seconds=0.680
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.065
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.777
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.005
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.229 witness_s=1.196 commit_R_s=0.450 proof_s=44.849 request_s=46.044 verify_native_s=0.134 proof_bytes=5252920 peak_rss_MB=7771.7 peak_rss_after_witness_MB=2531.0 peak_rss_after_R_MB=3621.7 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       47.20 real       343.85 user       166.32 sys
          7771652096  maximum resident set size
                   0  swaps
          6277470232  peak memory footprint
RESULT swapouts run=after-small1 when=after pages=1040513
RESULT m33_step build=q241 step=small1
RESULT swapouts run=q241-small1 when=before pages=1040513
$ out/m33/tensor-q241 model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m33/q241-32-1.proof out/m33/q241-32-1.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.065
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.062
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.753
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.077
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.981
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.898
RESULT model_phase T=32 piece=22 phase="products" seconds=0.711
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.048
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.980
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.132
RESULT model_work T=32 piece=22 nonces=lookups.work:89015 search_s=0.008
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.240 witness_s=1.169 commit_R_s=0.452 proof_s=45.593 request_s=46.762 verify_native_s=0.152 proof_bytes=6045736 peak_rss_MB=7774.3 peak_rss_after_witness_MB=2541.5 peak_rss_after_R_MB=3632.1 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       47.94 real       350.08 user       168.31 sys
          7774257152  maximum resident set size
                   0  swaps
          6289348632  peak memory footprint
RESULT swapouts run=q241-small1 when=after pages=1040513
RESULT m33_step build=before step=small2
RESULT swapouts run=before-small2 when=before pages=1040513
$ out/m33/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m33/before-32-2.proof out/m33/before-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.040
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.069
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.072
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=11.045
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.071
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.989
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.963
RESULT model_phase T=32 piece=22 phase="products" seconds=0.730
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.136
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.894
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.351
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.241 witness_s=1.183 commit_R_s=0.457 proof_s=46.193 request_s=47.376 verify_native_s=0.134 proof_bytes=5252896 peak_rss_MB=7676.8 peak_rss_after_witness_MB=2536.1 peak_rss_after_R_MB=3626.7 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.52 real       351.45 user       169.06 sys
          7676772352  maximum resident set size
                   0  swaps
          6378854448  peak memory footprint
RESULT swapouts run=before-small2 when=after pages=1040513
RESULT m33_step build=after step=small2
RESULT swapouts run=after-small2 when=before pages=1040513
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m33/after-32-2.proof out/m33/after-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.038
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.063
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.046
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.866
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.077
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.015
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.894
RESULT model_phase T=32 piece=22 phase="products" seconds=0.714
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.024
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.922
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.262
RESULT model_work T=32 piece=22 nonces=lookups.work:89015,open.request.work:52882,open.weights.work:69672 search_s=0.016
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.244 witness_s=1.151 commit_R_s=0.454 proof_s=45.786 request_s=46.936 verify_native_s=0.134 proof_bytes=5252920 peak_rss_MB=7691.1 peak_rss_after_witness_MB=2425.5 peak_rss_after_R_MB=3516.1 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.08 real       350.96 user       170.79 sys
          7691059200  maximum resident set size
                   0  swaps
          6174545920  peak memory footprint
RESULT swapouts run=after-small2 when=after pages=1040513
RESULT m33_step build=q241 step=small2
RESULT swapouts run=q241-small2 when=before pages=1040513
$ out/m33/tensor-q241 model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m33/q241-32-2.proof out/m33/q241-32-2.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.040
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.076
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.058
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.728
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.059
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.929
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.870
RESULT model_phase T=32 piece=22 phase="products" seconds=0.692
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.028
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.641
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=12.902
RESULT model_work T=32 piece=22 nonces=lookups.work:89015 search_s=0.006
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.241 witness_s=1.178 commit_R_s=0.455 proof_s=44.862 request_s=46.040 verify_native_s=0.151 proof_bytes=6045736 peak_rss_MB=7822.9 peak_rss_after_witness_MB=2551.3 peak_rss_after_R_MB=3641.9 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       47.20 real       346.59 user       163.82 sys
          7822934016  maximum resident set size
                   0  swaps
          6275651704  peak memory footprint
RESULT swapouts run=q241-small2 when=after pages=1040513
RESULT m33_step build=before step=small3
RESULT swapouts run=before-small3 when=before pages=1040513
$ out/m33/tensor-before model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m33/before-32-3.proof out/m33/before-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.070
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.067
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.565
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.079
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.935
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.823
RESULT model_phase T=32 piece=22 phase="products" seconds=0.704
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.948
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.758
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.019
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.236 witness_s=1.178 commit_R_s=0.451 proof_s=44.840 request_s=46.019 verify_native_s=0.133 proof_bytes=5252896 peak_rss_MB=7766.7 peak_rss_after_witness_MB=2484.0 peak_rss_after_R_MB=3574.5 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       47.13 real       344.42 user       167.40 sys
          7766654976  maximum resident set size
                   0  swaps
          6291691544  peak memory footprint
RESULT swapouts run=before-small3 when=after pages=1040513
RESULT m33_step build=after step=small3
RESULT swapouts run=after-small3 when=before pages=1040513
$ crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m33/after-32-3.proof out/m33/after-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.038
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.061
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.075
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.932
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.080
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.002
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.847
RESULT model_phase T=32 piece=22 phase="products" seconds=0.798
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.676
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.669
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.082
RESULT model_work T=32 piece=22 nonces=lookups.work:89015,open.request.work:52882,open.weights.work:69672 search_s=0.016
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.238 witness_s=1.177 commit_R_s=0.454 proof_s=46.122 request_s=47.299 verify_native_s=0.134 proof_bytes=5252920 peak_rss_MB=6105.9 peak_rss_after_witness_MB=2545.4 peak_rss_after_R_MB=3636.0 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.45 real       340.12 user       167.26 sys
          6105890816  maximum resident set size
                   0  swaps
          6644537368  peak memory footprint
RESULT swapouts run=after-small3 when=after pages=1040513
RESULT m33_step build=q241 step=small3
RESULT swapouts run=q241-small3 when=before pages=1040513
$ out/m33/tensor-q241 model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m33/q241-32-3.proof out/m33/q241-32-3.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.060
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.056
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.632
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.072
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.955
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.908
RESULT model_phase T=32 piece=22 phase="products" seconds=0.696
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.201
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=8.817
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.043
RESULT model_work T=32 piece=22 nonces=lookups.work:89015 search_s=0.007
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.221 witness_s=1.159 commit_R_s=0.451 proof_s=45.345 request_s=46.504 verify_native_s=0.151 proof_bytes=6045736 peak_rss_MB=7330.8 peak_rss_after_witness_MB=2667.7 peak_rss_after_R_MB=3758.3 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       47.66 real       341.38 user       168.03 sys
          7330758656  maximum resident set size
                   0  swaps
          6331652216  peak memory footprint
RESULT swapouts run=q241-small3 when=after pages=1040513
$ sha out/m33/before-32-1.proof out/m33/before-32-2.proof out/m33/before-32-3.proof out/m33/after-32-1.proof out/m33/after-32-2.proof out/m33/after-32-3.proof out/m33/q241-32-1.proof out/m33/q241-32-2.proof out/m33/q241-32-3.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m33/before-32-1.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m33/before-32-2.proof
8176da6adc362718c66e7afd7ea3deb740165042a74e77f7a3075e3263af6c76  out/m33/before-32-3.proof
09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce  out/m33/after-32-1.proof
09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce  out/m33/after-32-2.proof
09cd887f21a573680a3eb41bb311ce36b090873e65579221677e9e5ff08bf4ce  out/m33/after-32-3.proof
dc9df8761c1adbebdb28faa61622940ea48b833e74ee691ad4182c54e4416934  out/m33/q241-32-1.proof
dc9df8761c1adbebdb28faa61622940ea48b833e74ee691ad4182c54e4416934  out/m33/q241-32-2.proof
dc9df8761c1adbebdb28faa61622940ea48b833e74ee691ad4182c54e4416934  out/m33/q241-32-3.proof
RESULT m33_step build=before step=guest32
$ out/m33/tensor-before model-guest out/gpt2-int.bin out/m33/before-32-1.claim out/m33/before-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13135336 gas=16624912 gas_of_stage=16621701 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=26956437 gas=30564350 gas_of_stage=13939438 poseidon2=24522 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=54924967 gas=62301503 gas_of_stage=31737153 poseidon2=46048 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57444727 gas=65114825 gas_of_stage=2813322 poseidon2=49777 sha_compress=20 public_values_bytes=0 wall_s=1.0
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81075356 gas=90665663 gas_of_stage=25550838 poseidon2=49937 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92175508 gas=103480155 gas_of_stage=12814492 poseidon2=121311 sha_compress=426 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=103546094 gas=116753996 gas_of_stage=13273841 poseidon2=192685 sha_compress=1242 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT m33_step build=after step=guest32
$ crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m33/after-32-1.claim out/m33/after-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13135336 gas=16624918 gas_of_stage=16621707 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27289609 gas=30846965 gas_of_stage=14222047 poseidon2=24524 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55384349 gas=62688884 gas_of_stage=31841919 poseidon2=46050 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57951485 gas=65542596 gas_of_stage=2853712 poseidon2=49779 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81584580 gas=91093211 gas_of_stage=25550615 poseidon2=49939 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92664202 gas=103894538 gas_of_stage=12801327 poseidon2=121315 sha_compress=426 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=104013879 gas=117154829 gas_of_stage=13260291 poseidon2=192691 sha_compress=1242 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT m33_step build=q241 step=guest32
$ out/m33/tensor-q241 model-guest out/gpt2-int.bin out/m33/q241-32-1.claim out/m33/q241-32-1.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13135336 gas=16624912 gas_of_stage=16621701 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27289592 gas=30846947 gas_of_stage=14222035 poseidon2=24524 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55391500 gas=62693251 gas_of_stage=31846304 poseidon2=46050 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57958636 gas=65546963 gas_of_stage=2853712 poseidon2=49779 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81591731 gas=91097578 gas_of_stage=25550615 poseidon2=49939 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=94744705 gas=106290227 gas_of_stage=15192649 poseidon2=134656 sha_compress=502 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=108217365 gas=122026342 gas_of_stage=15736115 poseidon2=219373 sha_compress=1470 public_values_bytes=258 wall_s=1.9
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## 3. Gemma 3 270M and Llama 3.2 1B, each its request of 16 + 16 tokens at a piece of 2^22 with AFTER: proved, verified natively, the guest on it stage after stage, and its tamper cases natively and in the guest
RESULT m33_step build=after step=gemma-32-22
RESULT swapouts run=gemma-32-22 when=before pages=1040513
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-prove out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22 out/m33/gemma-32-22.proof out/m33/gemma-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/gemma3" seconds=0.062
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.244
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.244
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.003
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=17.740
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=3.058
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=6.059
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=13.414
RESULT model_phase T=32 piece=22 phase="products" seconds=1.671
RESULT model_phase T=32 piece=22 phase="batching" seconds=10.731
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=15.176
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=23.112
RESULT model_work T=32 piece=22 nonces=lookups.work:19162,open.request.work:42160,open.weights.work:29043 search_s=0.008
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=151444287 outputs_elements=14295040 R_values_s=0.574 witness_s=2.556 commit_R_s=0.735 proof_s=91.001 request_s=93.557 verify_native_s=0.168 proof_bytes=6173960 peak_rss_MB=7405.3 peak_rss_after_witness_MB=7405.3 peak_rss_after_R_MB=7405.3 R_from=saved R_values=memory description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT model_sizes T=32 piece=22 domains=438 products=203 arguments=47 cut_sumchecks=9 zero_values=21947 cut_values=18 cut_values_every_input=216 leaves=168236227 request_used=151444922 request_log_n=28 request_columns=10 r_used=269311811 r_log_n=29 r_columns=17 log_e=7 exceptions=65 rows_used_range=131071 rows_used_gelu=8213 rows_used_small=59 rows_used_exp=10295
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_gemma3=yes R=55d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f24 C=b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24 claim_bytes=196 claim_sha256=c3610c2cdbe62807fa0c1bc3f73c0a1ea55a60857c76317e3cd952241b1a124b
       95.69 real       616.18 user       359.61 sys
          7405338624  maximum resident set size
                   0  swaps
         10907477136  peak memory footprint
RESULT swapouts run=gemma-32-22 when=after pages=1055213
RESULT m33_step build=after step=guest-gemma-32-22
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-guest out/gemma3-int.bin out/m33/gemma-32-22.claim out/m33/gemma-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=25347603 gas=32214907 gas_of_stage=32211696 poseidon2=15 sha_compress=25 public_values_bytes=0 wall_s=0.4
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=54456396 gas=62490852 gas_of_stage=30275945 poseidon2=48070 sha_compress=25 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=109264658 gas=124719156 gas_of_stage=62228304 poseidon2=87175 sha_compress=25 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=112676682 gas=128495063 gas_of_stage=3775907 poseidon2=92724 sha_compress=25 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=151850876 gas=171433615 gas_of_stage=42938552 poseidon2=92897 sha_compress=25 public_values_bytes=0 wall_s=2.4
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=163225908 gas=184720688 gas_of_stage=13287073 poseidon2=164273 sha_compress=837 public_values_bytes=0 wall_s=2.7
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=174786267 gas=198418069 gas_of_stage=13697381 poseidon2=235649 sha_compress=2059 public_values_bytes=260 wall_s=2.9
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7 public_values=030000000200000055d65e0ae00dd170a06f5b213f940a4399349a4617dd9a499c70f165483b5f240c000000696e7467656d6d61332d763101000000100000000200000032030000d49f00004a090000fa0100009c26000091020000a2950000dc9c0300140200006af70000b83a000091020000fa010000f32400005f02000010000000f0010000e3390000440200005c040000400d0000d99c03006c000000719d0300e99c03003a9d0300d59c0300eb06000013020000fa010000da1d000052080000b5e5de3dfdd29d43da63556d7a1006129fd2340eeaeabd3b71524b4f857ebf24fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
RESULT m33_step build=after step=gemma-tamper
$ DESCRIPTION=descriptions/gemma-3-270m.txt crates/tensor-host/target/release/tensor model-tamper out/gemma3-int.bin tests/requests/gemma3-16x16.txt 22
RESULT model_tamper made=57 cases_s=1834.9
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:505:5" message="proof reader: the proof's version is not 7" expected="proof reader: the proof's version is not 7" native="proof reader: the proof's version is not 7" gas=65507 witness="" change="the proof's version is 6, that of M28 to M32"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:508:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=65655 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:509:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=65610 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:301:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=34718971 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:510:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=65787 witness="" change="202 queries"
RESULT model_tamper case=6 name="lookups' work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=39080381 witness="" change="the nonce of the proof of work before the lookups' challenges + 1"
RESULT model_tamper case=7 name="request's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of the request: the proof of work before its queries does not hold" expected="opening of the request: the proof of work before its queries does not hold" native="opening of the request: the proof of work before its queries does not hold" gas=171472368 witness="" change="the nonce of the proof of work before the request's queries + 1"
RESULT model_tamper case=8 name="R's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of R: the proof of work before its queries does not hold" expected="opening of R: the proof of work before its queries does not hold" native="opening of R: the proof of work before its queries does not hold" gas=184764165 witness="" change="the nonce of the proof of work before R's queries + 1"
RESULT model_tamper case=9 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:130:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=39081994 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=10 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=39083179 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=11 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=39083911 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=12 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=39090293 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=13 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=57796888 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=14 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=62493578 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=15 name="zero round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=123559434 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=16 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=123826918 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=17 name="cut round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=124087682 witness="" change="a round of a cut domain's sumcheck at a further argument's point (logits) + 1"
RESULT model_tamper case=18 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=124153209 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (logits) + 1"
RESULT model_tamper case=19 name="product round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=128295142 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=20 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:438:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=128315710 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=21 name="batch round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=145942696 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=22 name="row" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=171489864 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=23 name="R's path" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=184783147 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=24 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=198416691 witness="" change="a word after the proof"
RESULT model_tamper case=25 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=198416066 witness="" change="the proof's last word removed"
RESULT model_tamper case=26 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=39080381 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=27 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=63622 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=28 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=63662 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=29 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=65319 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=30 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the semantics identifier is not intgemma3-v1" expected="the claim: the semantics identifier is not intgemma3-v1" native="the claim: the semantics identifier is not intgemma3-v1" gas=65806 witness="" change="the semantics identifier intgemma3-v2"
RESULT model_tamper case=31 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=66805 witness="" change="the request twice in one claim"
RESULT model_tamper case=32 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=66048 witness="" change="the prompt's first token removed"
RESULT model_tamper case=33 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=65948 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=34 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=39080381 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=35 name="description" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=39080588 witness="" change="the model's name in the description with a letter more"
RESULT model_tamper case=36 name="described sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=37061983 witness="" change="a layer fewer in the description (one more for a model of one)"
RESULT model_tamper case=37 name="unbuilt operation" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:499:86" message="the description: this program does not prove LayerNorm" expected="the description: this program does not prove LayerNorm" native="the description: this program does not prove LayerNorm" gas=51148 witness="" change="LayerNorm for RMSNorm in the description"
RESULT model_tamper case=38 name="embedding" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=62780742 witness="relation 1 of embed is not zero at index 0; relation 0 of n1 is not zero at index 0; relation 10 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=39 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=124900398 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=40 name="RMSNorm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=63101929 witness="relation 5 of n1 is not zero at index 0" change="the first RMSNorm's output of block 0 + 1 at index 0"
RESULT model_tamper case=41 name="norm's shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55577485 witness="relation 3 of n1 rows is not zero at index 0; relation 3 of n1 is not zero at index 0; lookup 11 of n1 at index 0: 3 is not below 2^1; relation 3 of n1 is not zero at index 1; lookup 11 of n1 at index 1: 2 is not below 2^1; relation 3 of n1 is not zero at index 2; lookup 11 of n1 at index 2: 3 is not below 2^1; relation 3 of n1 is not zero at index 3" change="the shift of row 0 of block 0's first RMSNorm's Quantise 14 -> 15, its row of the small table and its limit following it"
RESULT model_tamper case=42 name="query norm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=63303679 witness="relation 7 of q is not zero at index 0; relation 0 of q rot is not zero at index 0" change="the norm of block 0's first query + 1 at its first entry"
RESULT model_tamper case=43 name="rotation" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=63642883 witness="relation 2 of q rot is not zero at index 0" change="block 0's rotated query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=44 name="weight" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64287540 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=45 name="later" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64287543 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=46 name="product output" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=125097178 witness="" change="the values' product of block 0 (SPEC-0004's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=47 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55577485 witness="lookup 3 of v at index 0: 131068 is not below 2^16" change="a cell of block 0's values' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=48 name="residual" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64736891 witness="relation 8 of r1 is not zero at index 0; relation 0 of n3 is not zero at index 0; relation 10 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=49 name="post norm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=64736896 witness="relation 4 of r1 is not zero at index 0; relation 0 of r1 rows is not zero at index 0" change="the square of the norm's input after block 0's attention + 1 at its first element"
RESULT model_tamper case=50 name="gated" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=65499503 witness="relation 12 of mlp is not zero at index 1" change="the gated MLP's output of block 0 + 1 at index 1"
RESULT model_tamper case=51 name="gate's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55577485 witness="relation 9 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (7438, 18446744069414573182) is not a row of Gelu" change="GELU's value of the gate + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=52 name="last block" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=122836565 witness="relation 8 of r2 is not zero at index 0" change="the residual after block 17's MLP + 1 at its first element"
RESULT model_tamper case=53 name="logit" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=123559426 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=54 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55577485 witness="lookup 9 of logits at index 3932161: 281474976645110 is not below 2^16; lookup 9 of logits at index 3932267: 281474976645110 is not below 2^16; lookup 9 of logits at index 3932268: 281474976645108 is not below 2^16; lookup 9 of logits at index 3932269: 281474976645112 is not below 2^16; lookup 9 of logits at index 3932270: 281474976645113 is not below 2^16; lookup 9 of logits at index 3932271: 281474976645115 is not below 2^16; lookup 9 of logits at index 3932272: 281474976645116 is not below 2^16; lookup 9 of logits at index 3932273: 281474976645117 is not below 2^16" change="the last reply token 2130 -> 2131 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=55 name="GELU" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=184783698 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=56 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55577485 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=57 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=55577485 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper made=57 refused=57
RESULT m33_step build=after step=llama-32-22
RESULT swapouts run=llama-32-22 when=before pages=1091209
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-prove out/llama3-1b-int.bin tests/requests/llama3-1b-16x16.txt 22 out/m33/llama-32-22.proof out/m33/llama-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/llama3" seconds=0.227
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.325
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=2.876
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=25.328
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=3.910
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=8.862
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=17.819
RESULT model_phase T=32 piece=22 phase="products" seconds=4.644
RESULT model_phase T=32 piece=22 phase="batching" seconds=33.746
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=22.606
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=84.762
RESULT model_work T=32 piece=22 nonces=lookups.work:6925,open.request.work:82246,open.weights.work:82792 search_s=0.013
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=271473763 outputs_elements=19300352 R_values_s=0.000 witness_s=3.432 commit_R_s=2.371 proof_s=201.716 request_s=205.148 verify_native_s=0.169 proof_bytes=6535688 peak_rss_MB=7721.7 peak_rss_after_witness_MB=4339.2 peak_rss_after_R_MB=5614.5 R_from=saved R_values=file description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT model_sizes T=32 piece=22 domains=326 products=181 arguments=71 cut_sumchecks=36 zero_values=12493 cut_values=760 cut_values_every_input=2408 leaves=266757921 request_used=271473918 request_log_n=29 request_columns=17 r_used=1236574451 r_log_n=31 r_columns=74 log_e=5 exceptions=25 rows_used_range=131071 rows_used_gelu=8186 rows_used_small=41 rows_used_exp=15718
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_llama3=yes R=29f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be07 C=82386519cb9efc55605eaa2d9dfbfa5d0ea40b4392c2e42f2823c75f1c2ec82d claim_bytes=196 claim_sha256=eed7622da62c392837e683eed2276d38354cfafda82ed0164b6d99124322e55c
      211.73 real      1290.69 user       856.79 sys
          7721713664  maximum resident set size
                   0  swaps
          7287824016  peak memory footprint
RESULT swapouts run=llama-32-22 when=after pages=1091209
RESULT m33_step build=after step=guest-llama-32-22
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-guest out/llama3-1b-int.bin out/m33/llama-32-22.claim out/m33/llama-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=16222935 gas=20456978 gas_of_stage=20453767 poseidon2=15 sha_compress=23 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=48887352 gas=52666204 gas_of_stage=32209226 poseidon2=61278 sha_compress=23 public_values_bytes=0 wall_s=0.8
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=90340818 gas=98792507 gas_of_stage=46126303 poseidon2=95307 sha_compress=23 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=93421282 gas=102189358 gas_of_stage=3396851 poseidon2=100668 sha_compress=23 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=117464690 gas=128338610 gas_of_stage=26149252 poseidon2=100850 sha_compress=23 public_values_bytes=0 wall_s=1.9
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=129023434 gas=142032313 gas_of_stage=13693703 poseidon2=172226 sha_compress=1241 public_values_bytes=0 wall_s=2.2
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=141981650 gas=158703173 gas_of_stage=16670860 poseidon2=243602 sha_compress=5305 public_values_bytes=260 wall_s=2.5
RESULT model_guest public_values_bytes=260 begin_with_claim=yes equal_claim_C_description=yes description_sha256=4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866 public_values=030000000200000029f8f97800f260530b79d6732f3306456c3095126a79a36f3017d61d0c26be070c000000696e746c6c616d61332d7631010000001000000000f4010017030000aacd00007308000017010000a233000008020000459a00000b000000430100004c520100843a0000080200001701000039360000c10100001000000035040000c92e000007bc00000b0000004328000017010000120c00000d00000042020000f81b00003e02000060040000921c000037010000dd2700000b00000082386519cb9efc55605eaa2d9dfbfa5d0ea40b4392c2e42f2823c75f1c2ec82d4bbb8c64e40457698fd60bfc500b2f8248e297ea1a89b3a8801ac772c9009866
RESULT m33_step build=after step=llama-tamper
$ DESCRIPTION=descriptions/llama-3.2-1b.txt crates/tensor-host/target/release/tensor model-tamper out/llama3-1b-int.bin tests/requests/llama3-1b-16x16.txt 22
RESULT model_tamper made=56 cases_s=3982.9 R_values=file
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:505:5" message="proof reader: the proof's version is not 7" expected="proof reader: the proof's version is not 7" native="proof reader: the proof's version is not 7" gas=62411 witness="" change="the proof's version is 6, that of M28 to M32"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:508:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=62559 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:509:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=62515 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:301:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=21951773 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:510:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=62691 witness="" change="202 queries"
RESULT model_tamper case=6 name="lookups' work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=23894863 witness="" change="the nonce of the proof of work before the lookups' challenges + 1"
RESULT model_tamper case=7 name="request's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of the request: the proof of work before its queries does not hold" expected="opening of the request: the proof of work before its queries does not hold" native="opening of the request: the proof of work before its queries does not hold" gas=128381885 witness="" change="the nonce of the proof of work before the request's queries + 1"
RESULT model_tamper case=8 name="R's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of R: the proof of work before its queries does not hold" expected="opening of R: the proof of work before its queries does not hold" native="opening of R: the proof of work before its queries does not hold" gas=142119175 witness="" change="the nonce of the proof of work before R's queries + 1"
RESULT model_tamper case=9 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:130:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=23896466 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=10 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=23897671 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=11 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=23898342 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=12 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=23904785 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=13 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=49988659 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=14 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=52668890 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=15 name="zero round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=97838441 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=16 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=98120795 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=17 name="cut round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=56408347 witness="" change="a round of a cut domain's sumcheck at a further argument's point (mlp) + 1"
RESULT model_tamper case=18 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=56517032 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (mlp) + 1"
RESULT model_tamper case=19 name="product round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=101989892 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=20 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:438:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=102018036 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=21 name="batch round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=112480144 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=22 name="row" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=128401053 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=23 name="R's path" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=142150116 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=24 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=158701734 witness="" change="a word after the proof"
RESULT model_tamper case=25 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=158701120 witness="" change="the proof's last word removed"
RESULT model_tamper case=26 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=23894863 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=27 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=60572 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=28 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=60663 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=29 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=62223 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=30 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the semantics identifier is not intllama3-v1" expected="the claim: the semantics identifier is not intllama3-v1" native="the claim: the semantics identifier is not intllama3-v1" gas=62813 witness="" change="the semantics identifier intllama3-v2"
RESULT model_tamper case=31 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=63709 witness="" change="the request twice in one claim"
RESULT model_tamper case=32 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=62952 witness="" change="the prompt's first token removed"
RESULT model_tamper case=33 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=62852 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=34 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=23894863 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=35 name="description" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=23894892 witness="" change="the model's name in the description with a letter more"
RESULT model_tamper case=36 name="described sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=22222797 witness="" change="a layer fewer in the description (one more for a model of one)"
RESULT model_tamper case=37 name="unbuilt operation" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:499:86" message="the description: this program does not prove LayerNorm" expected="the description: this program does not prove LayerNorm" native="the description: this program does not prove LayerNorm" gas=49393 witness="" change="LayerNorm for RMSNorm in the description"
RESULT model_tamper case=38 name="embedding" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=52862983 witness="relation 1 of embed is not zero at index 0; relation 0 of n1 is not zero at index 0; relation 3 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=39 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=98954876 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=40 name="RMSNorm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53154701 witness="relation 5 of n1 is not zero at index 2" change="the first RMSNorm's output of block 0 + 1 at index 2"
RESULT model_tamper case=41 name="norm's shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48842821 witness="relation 3 of n1 rows is not zero at index 0; relation 3 of n1 is not zero at index 0; relation 3 of n1 is not zero at index 1; relation 3 of n1 is not zero at index 2; lookup 11 of n1 at index 2: 109 is not below 2^6; relation 3 of n1 is not zero at index 3; relation 3 of n1 is not zero at index 4; relation 3 of n1 is not zero at index 5" change="the shift of row 0 of block 0's first RMSNorm's Quantise 9 -> 10, its row of the small table and its limit following it"
RESULT model_tamper case=42 name="query" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53334811 witness="relation 2 of q is not zero at index 0; relation 0 of q rot is not zero at index 0" change="block 0's query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=43 name="rotation" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53466281 witness="relation 2 of q rot is not zero at index 0" change="block 0's rotated query + 1 at index 0, where it is not clamped"
RESULT model_tamper case=44 name="weight" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53946453 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=45 name="later" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=53946453 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=46 name="product output" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=99124127 witness="" change="the values' product of block 0 (SPEC-0005's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=47 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48842821 witness="lookup 2 of v at index 0: 70220 is not below 2^16" change="a cell of block 0's values' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=48 name="residual" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=54422661 witness="relation 1 of r1 is not zero at index 0; relation 0 of n3 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=49 name="gated" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=54947534 witness="relation 12 of mlp is not zero at index 300" change="the gated MLP's output of block 0 + 1 at index 300"
RESULT model_tamper case=50 name="gate's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48842821 witness="relation 9 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (16368, 18446744069414583814) is not a row of Gelu" change="GELU's value of the gate + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=51 name="last block" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=97389973 witness="relation 1 of r2 is not zero at index 0" change="the residual after block 15's MLP + 1 at its first element"
RESULT model_tamper case=52 name="logit" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=97838455 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=53 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48842821 witness="lookup 9 of logits at index 1966091: 281474976645110 is not below 2^16; lookup 9 of logits at index 1966093: 281474976645112 is not below 2^16; lookup 9 of logits at index 1966105: 281474976645117 is not below 2^16; lookup 9 of logits at index 1966106: 281474976645114 is not below 2^16; lookup 9 of logits at index 1966278: 281474976645119 is not below 2^16; lookup 9 of logits at index 1966344: 281474976645117 is not below 2^16; lookup 9 of logits at index 1966359: 281474976645118 is not below 2^16; lookup 9 of logits at index 1966384: 281474976645113 is not below 2^16" change="the last reply token 11 -> 12 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=54 name="GELU" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=142150554 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=55 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48842821 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=56 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=48842821 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper made=56 refused=56

## The derived figures
$ python3 -I model/m33_fix.py out/m33/fix.log
M33: every challenge from three words a coordinate, and proofs of work of 16 bits; the two ways of the queries (out/m33/fix.log)
== 1. the guest programs (measured)
   before (M30's): 1,605,136 bytes, SHA-256 96491344…3e6c, key 0x005cf6fa…ce56; SP1's set-up 0.772 s
   after  (M33's, program.txt's): 1,609,104 bytes, SHA-256 cfcd7e44…6052, key 0x0010a84d…f3d3; SP1's set-up 0.784 s
   q241   (241 queries, not recorded): 1,608,496 bytes, SHA-256 d3e56117…ce08, key 0x007e9c94…cd0a; SP1's set-up 0.797 s
   the slice's be8ee448… and the block's a7a751ce…: as M15's and M17's records have them
== 2. GPT-2 124M's request of 16 + 16 tokens at 2^22, three times each build (measured; the medians and ratios derived)
   before: request_s 46.943, 47.376, 46.019 s, median 46.943 s (the proof's part 45.729 s); the proof 5,252,896 bytes, SHA-256 8176da6adc362718…; the guest 116,753,996 PGU reported, 124,043,326 PGU with the input rows
   after : request_s 46.044, 46.936, 47.299 s, median 46.936 s (the proof's part 45.786 s); the proof 5,252,920 bytes, SHA-256 09cd887f21a57368…; the guest 117,154,829 PGU reported, 124,444,192 PGU with the input rows
   q241  : request_s 46.762, 46.040, 46.504 s, median 46.504 s (the proof's part 45.345 s); the proof 6,045,736 bytes, SHA-256 dc9df8761c1adbeb…; the guest 122,026,342 PGU reported, 130,415,686 PGU with the input rows
   no swap-out during a request; the three proofs of each build one file; the three builds' proofs differ
   after over before: time 0.9999, the proof's size 1.0000, gas 1.0034 reported, 1.0032 with the input rows
   q241 over before: time 0.9906, the proof's size 1.1509, gas 1.0452 reported, 1.0514 with the input rows
   the stop rule is met: AFTER stays within 5 % of BEFORE in time and in gas
== 3. the two ways of bringing the queries' term to 2^-100: 16 bits of work (AFTER) or 241 queries (Q241) (derived from the measured figures above)
   Q241 less AFTER: time -0.432 s (median), the proof +792,816 bytes, the guest +4,871,513 PGU reported (+4.16%)
   241 queries cost less on all three: no
   AFTER's nonces: lookups.work 89,015, open.request.work 52,882, open.weights.work 69,672; the permutations a search in order needs, 211,572 (2^16 = 65,536 expected each); its searches took 0.017, 0.016, 0.016 s, at most 0.04% of the proof's part
   Q241's nonce: lookups.work 89,015 (AFTER's: the transcript is the same up to it)
== 4. Gemma 3 270M and Llama 3.2 1B with AFTER, 16 + 16 tokens at 2^22 (measured; the gas with the input rows derived)
   Gemma 3 270M: request_s 93.557 s (the proof 91.001 s), verified natively in 0.168 s; the proof 6,173,960 bytes; R's values from memory; the guest stage after stage, exit code 0, public values the claim, C and the description's SHA-256: 198,418,069 PGU reported, 206,985,676 PGU with the input rows
   Gemma 3 270M's request: the machine swapped out 14,700 pages during it (the laptop's other programs were open): its time is not a figure to compare
   Gemma 3 270M's tamper cases: 57 made in 1834.9 s and refused, natively and in the guest, each with exit code 1, no public values and its message word for word (3 of them the proofs of work; a refused case shows that this change was refused, and nothing about changes that were not tried)
   Llama 3.2 1B: request_s 205.148 s (the proof 201.716 s), verified natively in 0.169 s; the proof 6,535,688 bytes; R's values from file; the guest stage after stage, exit code 0, public values the claim, C and the description's SHA-256: 158,703,173 PGU reported, 167,772,577 PGU with the input rows
   Llama 3.2 1B's request: the machine swapped out 0 pages during it
   Llama 3.2 1B's tamper cases: 56 made in 3982.9 s and refused, natively and in the guest, each with exit code 1, no public values and its message word for word (3 of them the proofs of work; a refused case shows that this change was refused, and nothing about changes that were not tried)

wall time of this script: 7023 s
```

## The figures

The output of `python3 -I model/m33_fix.py` on this record, at the commit that recorded it.

```
M33: every challenge from three words a coordinate, and proofs of work of 16 bits; the two ways of the queries (research/runs/M33-fix.md)
== 1. the guest programs (measured)
   before (M30's): 1,605,136 bytes, SHA-256 96491344…3e6c, key 0x005cf6fa…ce56; SP1's set-up 0.772 s
   after  (M33's, program.txt's): 1,609,104 bytes, SHA-256 cfcd7e44…6052, key 0x0010a84d…f3d3; SP1's set-up 0.784 s
   q241   (241 queries, not recorded): 1,608,496 bytes, SHA-256 d3e56117…ce08, key 0x007e9c94…cd0a; SP1's set-up 0.797 s
   the slice's be8ee448… and the block's a7a751ce…: as M15's and M17's records have them
== 2. GPT-2 124M's request of 16 + 16 tokens at 2^22, three times each build (measured; the medians and ratios derived)
   before: request_s 46.943, 47.376, 46.019 s, median 46.943 s (the proof's part 45.729 s); the proof 5,252,896 bytes, SHA-256 8176da6adc362718…; the guest 116,753,996 PGU reported, 124,043,326 PGU with the input rows
   after : request_s 46.044, 46.936, 47.299 s, median 46.936 s (the proof's part 45.786 s); the proof 5,252,920 bytes, SHA-256 09cd887f21a57368…; the guest 117,154,829 PGU reported, 124,444,192 PGU with the input rows
   q241  : request_s 46.762, 46.040, 46.504 s, median 46.504 s (the proof's part 45.345 s); the proof 6,045,736 bytes, SHA-256 dc9df8761c1adbeb…; the guest 122,026,342 PGU reported, 130,415,686 PGU with the input rows
   no swap-out during a request; the three proofs of each build one file; the three builds' proofs differ; BEFORE's is the file of M30's record, byte for byte
   after over before: time 0.9999, the proof's size 1.0000, gas 1.0034 reported, 1.0032 with the input rows
   q241 over before: time 0.9906, the proof's size 1.1509, gas 1.0452 reported, 1.0514 with the input rows
   the stop rule is met: AFTER stays within 5 % of BEFORE in time and in gas
== 3. the two ways of bringing the queries' term to 2^-100: 16 bits of work (AFTER) or 241 queries (Q241) (derived from the measured figures above)
   Q241 less AFTER: time -0.432 s (median), the proof +792,816 bytes, the guest +4,871,513 PGU reported (+4.16%)
   241 queries cost less on all three: no
   AFTER's nonces: lookups.work 89,015, open.request.work 52,882, open.weights.work 69,672; the permutations a search in order needs, 211,572 (2^16 = 65,536 expected each); its searches took 0.017, 0.016, 0.016 s, at most 0.04% of the proof's part
   Q241's nonce: lookups.work 89,015 (AFTER's: the transcript is the same up to it)
== 4. Gemma 3 270M and Llama 3.2 1B with AFTER, 16 + 16 tokens at 2^22 (measured; the gas with the input rows derived)
   Gemma 3 270M: request_s 93.557 s (the proof 91.001 s), verified natively in 0.168 s; the proof 6,173,960 bytes; R's values from memory; the guest stage after stage, exit code 0, public values the claim, C and the description's SHA-256: 198,418,069 PGU reported, 206,985,676 PGU with the input rows
   Gemma 3 270M's request: the machine swapped out 14,700 pages during it: its time is not a figure to compare
   Gemma 3 270M's tamper cases: 57 made in 1834.9 s and refused, natively and in the guest, each with exit code 1, no public values and its message word for word (3 of them the proofs of work; a refused case shows that this change was refused, and nothing about changes that were not tried)
   Llama 3.2 1B: request_s 205.148 s (the proof 201.716 s), verified natively in 0.169 s; the proof 6,535,688 bytes; R's values from file; the guest stage after stage, exit code 0, public values the claim, C and the description's SHA-256: 158,703,173 PGU reported, 167,772,577 PGU with the input rows
   Llama 3.2 1B's request: the machine swapped out 0 pages during it
   Llama 3.2 1B's tamper cases: 56 made in 3982.9 s and refused, natively and in the guest, each with exit code 1, no public values and its message word for word (3 of them the proofs of work; a refused case shows that this change was refused, and nothing about changes that were not tried)
```
