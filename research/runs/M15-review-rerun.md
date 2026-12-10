# Record of milestone M15, run a third time: the prover's counts no longer depend on its threads

**State, 8 Dec 2026: done, on the development machine.** This is the exit test of milestone M15
([`M15-exit-test.md`](M15-exit-test.md)), run a third time. The second run is
[`M15-q34-rerun.md`](M15-q34-rerun.md), after the two cheaper forms of the slice's verifier (Q34). This run follows a
review of the slice's code, which changed the prover in one way and the tests in two:

- **The prover's parallel sums** are joined with no zero to start from (`reduce_with` of rayon, in
  `crates/tensor/prove/src/prover.rs`). Before, each part of a split sum began by adding a zero, so the count of
  additions in the extension (the feature `count`) moved a little with the way the threads split the work: the first
  two records differ in it. The sums are the same values, and the proofs are the same bytes.
- **Two tests were added**, and the exit test runs them with the crates' other tests: every check of the slice's
  verifier and of its reader made to fire on a proof of synthetic data (`crates/tensor/prove/tests/checks.rs`), and
  the 21 tamper cases on synthetic data, natively and in the guest, each for its reason
  (`crates/tensor-host/tests/tamper.rs`).

The verifier (`crates/tensor/verify`) and the guest (`crates/tensor-guest`) did not change: the slice's guest is the
program of the second record, the same file with the same key. It is a test program, never a recorded one. Nothing
was rented and nothing was proved with SP1: 0 GPU-hours. SP1 is still the pinned crates `=6.10.0`. Neither recorded
program nor its key changed (the last section).

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure, and no parameter is claimed to give any level of security. A refused tamper case shows that this
change was refused, and nothing about changes that were not tried; the same holds for the changes of the new tests.
The CPU prover's times predict no GPU. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. This run used no weights of it: its figures below are counts of a proof not built.

Every number below is graded:
- **measured**, with its command in the transcript or in the section after it;
- **derived** by `model/m15_slice.py` or `model/stage4_b.py` from the RESULT lines of this transcript and of the two
  records before it;
- **projected**: the full requests' gas and every time on a card;
- **asserted**: the cards' rates, from the sources `docs/07-stage4-build-b.md` cites.

## What was found

**The exit test passed** (`M15 EXIT TEST PASSED`, exit code 0, in 203 s; the second run took 151 s, before the two
new tests, which take 28 s and 41 s). What the first two records show of the slice holds again: at both sizes the
proof is made from the integer model's own activations, `u` equals what `crates/model` computes, and the verifier
accepts the proof natively and in SP1's executor, with `R` and the request's root as the guest's public values. The
21 tamper cases were refused, each with exit code 1, no public values, and the file and message of the second
record.

**The verifier's side is the second record's, line for line** (measured; `model/m15_slice.py`, `after_review`,
refuses this record otherwise). The guest program's SHA-256 and key, the gas, cycles and calls of Poseidon2 of each
stage of the guest at both sizes, the twelve units, the sizes, the proofs' bytes, `R`, both requests' roots and the
tamper cases are equal. What differs between the two transcripts is wall times, peak memory, and the count below.

**The prover's counts** (measured, the feature `count`; steps 4 of the transcript):

| Count | Against M15's record |
|---|---|
| Products in the base field and in the extension, additions in the base field, bytes and blocks of SHA-256, calls of Poseidon2, butterflies | equal, in every phase at both sizes |
| Additions in the extension, in the five phases with parallel sums (the lookup argument, the zero-check, the batching, the two openings) | fewer, by at most 1.6 x 10^-4 of themselves at 16 positions and 3.3 x 10^-5 at 1,024 positions |
| Additions in the extension, in the other phases | equal |

The opening of `R` is the same work at both sizes, and now has the same count at both, 192,938,171 additions in the
extension; the first record has 192,942,716 and 192,942,659. `python3 -I model/stage4_b.py` prints the largest
difference, and takes the counts a unit of work from this record.

**The counts do not depend on the number of threads** (measured, the section after the transcript): the prover's
`RESULT counts` lines at 1 thread and at 3 threads are, byte for byte, those of the transcript, which used the
machine's 14. Three numbers of threads were tried at each size, and no other.

## What was not measured, and what is left open

- **No SP1 proof, no card, no full request**, as in the first two records.
- **No time is compared** with the first two records: the CPU prover's times move from run to run, and the note's
  estimate is made from its counts, not from its times.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the command
  `tensor` of `crates/tensor-host/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m15_slice.py` reads them and refuses a record whose figures do not add up, as for the
  first two records. `model/stage4_b.py` reads the three records together: M15's for the slice as built, the second
  for the units and the guest's stages, and this one for the prover's counts.
- **The transcript's last step** is the output of `model/m15_slice.py` and `model/stage4_b.py` on this run alone, as
  those scripts were at the commit of the run. They changed after it, in the same change to the repository: they
  now read this record, and `model/stage4_b.py --check` holds more of the documents. Quote the figures the scripts
  print now, not those of that step.
- **The commit.** The run was made at commit `83add04`, with the crates, the scripts and the exit test as committed
  (the transcript's `git status`). The guest program was not built again: `crates/tensor-host`'s build names the
  build of 7 Dec 2026, 19:12:30, the one of the second record, and `tensor program` prints its SHA-256 and key.

## Transcript

The whole output of `scripts/m15-exit-test.sh`, run once on the development machine in 203 s; it ended with exit code
0.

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

## Tool versions
$ rustc --version
rustc 1.100.0 (0ef1bc386 2026-11-09)
$ cargo --version
cargo 1.100.0 (3acc79c0c 2026-11-05)
$ cargo prove --version
cargo-prove sp1 (d83ed91 2026-10-23T15:22:23.918277000Z)
$ rustc +succinct --version
rustc 1.96.0-dev
$ python3 --version
Python 3.14.7
$ git rev-parse --short HEAD
83add04
$ git status --porcelain -- crates/tensor crates/tensor-guest crates/tensor-host model/m15_slice.py model/stage4_b.py scripts/m15-exit-test.sh
(no line: these files are those of the commit)
$ sha256sum out/gpt2-int.bin
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin

## Build crates/tensor: the prover and the verifier, no SP1
$ (cd crates/tensor && cargo build --release --locked)
    Finished `release` profile [optimized] target(s) in 0.01s

## Tests of crates/tensor: the field, the transcript, the tables, the layout; a proof of synthetic data accepted and six changes to it refused; the slice file
$ (cd crates/tensor && cargo test --release --locked)
test poly::tests::the_table_and_the_folds_agree_with_the_definition ... ok
test ntt::tests::the_codeword_holds_the_multilinear_polynomial ... ok
test slice::tests::a_slice_file_reads_back_as_written ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test every_check_of_the_verifier_fires_and_no_moved_word_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.93s
test an_honest_proof_is_accepted_and_changes_to_it_are_refused ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.44s
test field::tests::extension_product_is_the_schoolbook_one ... ok
test field::tests::seven_is_not_a_square_and_the_roots_have_their_order ... ok
test field::tests::two_to_the_128_modulo_g ... ok
test field::tests::inverses ... ok
test field::tests::signed_integers ... ok
test layout::tests::segments_are_aligned_and_the_sizes_are_the_slices ... ok
test sponge::tests::a_second_challenge_permutes_again ... ok
test sponge::tests::a_path_leads_to_its_root ... ok
test tables::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
test sumcheck::tests::interpolation_is_evaluation ... ok
test field::tests::base_arithmetic_against_remainders ... ok
test field::tests::inner_base_is_the_sum_of_reduced_products ... ok
test tables::tests::the_range_table_in_short_form ... ok
test result: ok. 13 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## Build crates/tensor-host, and the guest program crates/tensor-guest through its build.rs
$ (cd crates/tensor-host && cargo build --release --locked)
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-guest built at 2026-12-07 19:12:30
    Finished `release` profile [optimized] target(s) in 0.60s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of crates/tensor-host: the guest on a synthetic proof, accepted and refused; the units against the native computation
$ (cd crates/tensor-host && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_units_run_and_agree_with_the_native_computation ... ok
test the_guest_accepts_a_proof_and_refuses_changed_ones ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.39s
test every_tamper_case_is_refused_for_its_reason_natively_and_in_the_guest ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 41.10s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest program: a program of its own, with its own key
$ <repo>/crates/tensor-host/target/release/tensor program
RESULT program bytes=239264 sha256=9b8dc27ff280c788190a7b52b62fc0328bdb31c8fc23a264c46a9231ca2ef18a vkey=0x00d9760e23483d5e323c375bfe4dc322f135c6ecb3146737950efde9c92cb2d9

## R from the weights file: the file checked by crates/model, the slice's arrays laid out as the id says, committed
$ <repo>/crates/tensor-host/target/release/tensor root out/gpt2-int.bin
id: zkvm-inference build-b m15-slice v1: Goldilocks, rate 1/2, columns of at most 2^24, rows SHA-256, tree and transcript SP1 6.10.0 Poseidon2; R: FC_W[0] 4096x1024, GELU, FC_M[0] 4096, FC_B[0] 4096, FC_K[0]
RESULT root R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d H=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a id_sha256=3545199838fb7b919ed2ac96456eec67b36a437fbdc156b1273749a3d2fe47c8 elements=8388608 seconds=3.694

## Step 1 at 16 positions: the data from the integer model, the prover, the verifier natively
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 4 out/m15/slice-16.bin
RESULT data T=16 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=898738ecdabd2f6f0de0f720ea7cbc6ddddb24bfab08746e5813132752d59f2d u_checked=yes
$ <repo>/crates/tensor-host/target/release/tensor prove out/m15/slice-16.bin out/m15/proof-16.bin
RESULT phase T=16 phase="commitment of the request" seconds=0.457
RESULT phase T=16 phase="lookup argument" seconds=0.093
RESULT phase T=16 phase="zero-check" seconds=0.023
RESULT phase T=16 phase="matrix product" seconds=0.001
RESULT phase T=16 phase="batching" seconds=0.070
RESULT phase T=16 phase="opening of the request" seconds=0.245
RESULT phase T=16 phase="opening of R" seconds=1.645
RESULT prove T=16 threads=14 commit_R_s=3.647 witness_s=0.012 proof_s=2.536 request_s=2.548 verify_native_s=0.078 proof_bytes=3466520 peak_rss_MB=2663.7 peak_rss_after_R_MB=1355.0 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=986e451fb98c8662d8cd4e6381e486669f469e4f2f66df6b127cc72558772368
RESULT values T=16 flag_minus=0 flag_plus=0 branch_low=0 branch_table=49151 branch_high=1
        6.29 real        73.07 user         6.17 sys
          2663727104  maximum resident set size
          1752353168  peak memory footprint

## Step 2 at 16 positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor guest 30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d out/m15/proof-16.bin
RESULT guest stop=0 stage="read" exit=0 cycles=1348 gas=3518 gas_of_stage=3518 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT guest stop=1 stage="claim" exit=0 cycles=4023 gas=9685 gas_of_stage=6167 poseidon2=6 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=2 stage="lookup argument" exit=0 cycles=905440 gas=841337 gas_of_stage=831652 poseidon2=1361 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=3 stage="zero-check" exit=0 cycles=966273 gas=897403 gas_of_stage=56066 poseidon2=1463 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=4 stage="matrix product" exit=0 cycles=974873 gas=905577 gas_of_stage=8174 poseidon2=1494 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=5 stage="batching" exit=0 cycles=1193286 gas=1115004 gas_of_stage=209427 poseidon2=1625 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=6 stage="opening of the request" exit=0 cycles=9473896 gas=10602786 gas_of_stage=9487782 poseidon2=53089 sha_compress=411 public_values_bytes=0 wall_s=0.2
RESULT guest stop=7 stage="opening of R" exit=0 cycles=19798304 gas=22498899 gas_of_stage=11896113 poseidon2=119181 sha_compress=818 public_values_bytes=64 wall_s=0.5
RESULT guest public_values=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d986e451fb98c8662d8cd4e6381e486669f469e4f2f66df6b127cc72558772368 equal_R_C=yes

## Step 4 at 16 positions: the prover's own counts for one proof (a run of its own, with the feature count)
$ (cd crates/tensor && cargo run --release --locked --features count,stand-in --example counts -- out/m15/slice-16.bin)
RESULT counts T=16 phase="witness" base_mul=0 base_add=1900565 ext_mul=4587520 ext_base_mul=131072 ext_add=8257536 sha_bytes=0 sha_blocks=0 poseidon2=0 butterfly=0
RESULT counts T=16 phase="commitment of the request" base_mul=75 base_add=10485760 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=16777216 sha_blocks=2097152 poseidon2=6291461 butterfly=22020096
RESULT counts T=16 phase="commitment of the weights" base_mul=72 base_add=96468992 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=134217728 sha_blocks=16777216 poseidon2=50331647 butterfly=201326592
RESULT counts T=16 phase="lookup argument" base_mul=3 base_add=90235 ext_mul=32987734 ext_base_mul=156392 ext_add=46830284 sha_bytes=0 sha_blocks=0 poseidon2=1355 butterfly=0
RESULT counts T=16 phase="zero-check" base_mul=0 base_add=0 ext_mul=28975134 ext_base_mul=393291 ext_add=47662085 sha_bytes=0 sha_blocks=0 poseidon2=102 butterfly=0
RESULT counts T=16 phase="matrix product" base_mul=0 base_add=0 ext_mul=9256 ext_base_mul=2375680 ext_add=2393169 sha_bytes=0 sha_blocks=0 poseidon2=31 butterfly=0
RESULT counts T=16 phase="batching" base_mul=0 base_add=4718592 ext_mul=52179662 ext_base_mul=4718592 ext_add=127677150 sha_bytes=0 sha_blocks=0 poseidon2=131 butterfly=0
RESULT counts T=16 phase="opening of the request" base_mul=2108273 base_add=0 ext_mul=8388701 ext_base_mul=5242878 ext_add=24117408 sha_bytes=0 sha_blocks=0 poseidon2=3145808 butterfly=0
RESULT counts T=16 phase="opening of R" base_mul=16883792 base_add=0 ext_mul=67108972 ext_base_mul=41943038 ext_add=192938171 sha_bytes=0 sha_blocks=0 poseidon2=25165913 butterfly=0
RESULT counts T=16 phase="verification, natively" base_mul=13146 base_add=0 ext_mul=16145 ext_base_mul=10089 ext_add=35712 sha_bytes=6496 sha_blocks=812 poseidon2=119181 butterfly=0
RESULT sizes T=16 results=49152 macs=37748736 request_used=1016053 request_n=20 request_h=20 request_cols=1 weights_used=4218881 weights_n=23 weights_h=23 log_e=0 lookups=950292 table_rows=147489 proof_bytes=3466520

## Step 1 at 1024 positions: the data from the integer model, the prover, the verifier natively
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 10 out/m15/slice-1024.bin
RESULT data T=1024 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=fa1233dbb520dfcb0eb9da4e2b5630a45c87c6faff08d322a95e65019a02a2e2 u_checked=yes
$ <repo>/crates/tensor-host/target/release/tensor prove out/m15/slice-1024.bin out/m15/proof-1024.bin
RESULT phase T=1024 phase="commitment of the request" seconds=11.299
RESULT phase T=1024 phase="lookup argument" seconds=3.857
RESULT phase T=1024 phase="zero-check" seconds=1.092
RESULT phase T=1024 phase="matrix product" seconds=0.007
RESULT phase T=1024 phase="batching" seconds=0.514
RESULT phase T=1024 phase="opening of the request" seconds=3.627
RESULT phase T=1024 phase="opening of R" seconds=1.789
RESULT prove T=1024 threads=14 commit_R_s=3.722 witness_s=0.297 proof_s=22.306 request_s=22.603 verify_native_s=0.093 proof_bytes=4100680 peak_rss_MB=4889.4 peak_rss_after_R_MB=1393.8 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       26.51 real       244.76 user        49.08 sys
          4889427968  maximum resident set size
          9526549872  peak memory footprint

## Step 2 at 1024 positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor guest 30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d out/m15/proof-1024.bin
RESULT guest stop=0 stage="read" exit=0 cycles=1348 gas=3518 gas_of_stage=3518 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT guest stop=1 stage="claim" exit=0 cycles=4023 gas=9685 gas_of_stage=6167 poseidon2=6 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=2 stage="lookup argument" exit=0 cycles=1238756 gas=1149714 gas_of_stage=1140029 poseidon2=1957 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=3 stage="zero-check" exit=0 cycles=1315354 gas=1220342 gas_of_stage=70628 poseidon2=2089 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=4 stage="matrix product" exit=0 cycles=1324147 gas=1228915 gas_of_stage=8573 poseidon2=2120 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=5 stage="batching" exit=0 cycles=1561833 gas=1458776 gas_of_stage=229861 poseidon2=2269 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=6 stage="opening of the request" exit=0 cycles=12661661 gas=14274361 gas_of_stage=12815585 poseidon2=73643 sha_compress=411 public_values_bytes=0 wall_s=0.3
RESULT guest stop=7 stage="opening of R" exit=0 cycles=22986012 gas=26170131 gas_of_stage=11895770 poseidon2=139735 sha_compress=818 public_values_bytes=64 wall_s=0.6
RESULT guest public_values=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01 equal_R_C=yes

## Step 4 at 1024 positions: the prover's own counts for one proof (a run of its own, with the feature count)
$ (cd crates/tensor && cargo run --release --locked --features count,stand-in --example counts -- out/m15/slice-1024.bin)
RESULT counts T=1024 phase="witness" base_mul=0 base_add=121635845 ext_mul=293601280 ext_base_mul=8388608 ext_add=528482304 sha_bytes=0 sha_blocks=0 poseidon2=0 butterfly=0
RESULT counts T=1024 phase="commitment of the request" base_mul=284 base_add=805306368 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=1073741824 sha_blocks=33554432 poseidon2=100663301 butterfly=1677721600
RESULT counts T=1024 phase="commitment of the weights" base_mul=72 base_add=96468992 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=134217728 sha_blocks=16777216 poseidon2=50331647 butterfly=201326592
RESULT counts T=1024 phase="lookup argument" base_mul=3 base_add=612883 ext_mul=1820913344 ext_base_mul=4820912 ext_add=2573501474 sha_bytes=0 sha_blocks=0 poseidon2=1951 butterfly=0
RESULT counts T=1024 phase="zero-check" base_mul=0 base_add=0 ext_mul=1853902746 ext_base_mul=25165929 ext_add=3049361213 sha_bytes=0 sha_blocks=0 poseidon2=132 butterfly=0
RESULT counts T=1024 phase="matrix product" base_mul=0 base_add=0 ext_mul=10264 ext_base_mul=3407872 ext_add=3426369 sha_bytes=0 sha_blocks=0 poseidon2=31 butterfly=0
RESULT counts T=1024 phase="batching" base_mul=0 base_add=37748736 ext_mul=411409712 ext_base_mul=37748736 ext_add=1015389516 sha_bytes=0 sha_blocks=0 poseidon2=149 butterfly=0
RESULT counts T=1024 phase="opening of the request" base_mul=33779781 base_add=0 ext_mul=134217849 ext_base_mul=234881022 ext_add=536871112 sha_bytes=0 sha_blocks=0 poseidon2=50331740 butterfly=0
RESULT counts T=1024 phase="opening of R" base_mul=16883792 base_add=0 ext_mul=67108972 ext_base_mul=41943038 ext_add=192938171 sha_bytes=0 sha_blocks=0 poseidon2=25165913 butterfly=0
RESULT counts T=1024 phase="verification, natively" base_mul=14386 base_add=0 ext_mul=19179 ext_base_mul=12149 ext_add=42705 sha_bytes=16240 sha_blocks=812 poseidon2=139735 butterfly=0
RESULT sizes T=1024 results=3145728 macs=2415919104 request_used=55735333 request_n=26 request_h=24 request_cols=4 weights_used=4218881 weights_n=23 weights_h=23 log_e=0 lookups=60818436 table_rows=147489 proof_bytes=4100680

## Step 5: the tamper cases at 16 positions, natively and in the guest
$ <repo>/crates/tensor-host/target/release/tensor tamper out/m15/slice-16.bin
RESULT tamper case=1 row=1 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of the request: a round of its sumcheck does not sum to its claim" expected="opening of the request: a round of its sumcheck does not sum to its claim" native="opening of the request: a round of its sumcheck does not sum to its claim" gas=1105667 witness="" change="activation (t 0, j 0) moved by 1 after the request was committed"
RESULT tamper case=2 row=2 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of R: a round of its sumcheck does not sum to its claim" expected="opening of R: a round of its sumcheck does not sum to its claim" native="opening of R: a round of its sumcheck does not sum to its claim" gas=10591874 witness="" change="FC_W[0][0] moved by 1; the claim's R is the root of the true weights"
RESULT tamper case=3 row=2 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of R: a round of its sumcheck does not sum to its claim" expected="opening of R: a round of its sumcheck does not sum to its claim" native="opening of R: a round of its sumcheck does not sum to its claim" gas=10592721 witness="" change="FC_M[0] moved by 1; the claim's R is the root of the true weights"
RESULT tamper case=4 row=2 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of R: a round of its sumcheck does not sum to its claim" expected="opening of R: a round of its sumcheck does not sum to its claim" native="opening of R: a round of its sumcheck does not sum to its claim" gas=10592662 witness="" change="GELU entry used by element (t 0) moved by 1; the claim's R is the root of the true weights"
RESULT tamper case=5 row=3 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=80936 witness="" change="the claim's R is the root of weights with FC_W[0][0] moved by 1; the proof is honest"
RESULT tamper case=6 row=4 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table GELU does not balance" expected="lookup argument: the table GELU does not balance" native="lookup argument: the table GELU does not balance" gas=30103 witness="element (t 0, i 0) GELU: (8175, 18446744069414583785) is not a row of GELU" change="u of element (t 0, i 0) moved by 1"
RESULT tamper case=7 row=5 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29339 witness="element (t 0, i 0) C4: (16, 98303) is not a row of the table of ranges" change="element (t 0, i 0): the cells of Y*M + half + 2^63 + g"
RESULT tamper case=8 row=6 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29339 witness="element (t 0, i 0) LO: (5, 18446744069414584294) is not a row of the table of ranges" change="element (t 0, i 0): quotient + 1, remainder - 2^5 in the field"
RESULT tamper case=9 row=7 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29339 witness="element (t 0, i 0) LO: (5, 37) is not a row of the table of ranges" change="element (t 0, i 0): the low part of the split cell 37 with width 5"
RESULT tamper case=10 row=8 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29339 witness="exception row 2, cell 3: (15, 65535) is not a row of the table of ranges" change="element (t 0, i 0): clamp flag 1 on v = -17 inside the bounds, g = 2^24"
RESULT tamper case=11 row=8 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29339 witness="element (t 0, i 1612) E1: (16, 46871168) is not a row of the table of ranges; element (t 0, i 1612) D1: (16, 281474929774463) is not a row of the table of ranges; element (t 0, i 1612) O1: (16, 2999771150) is not a row of the table of ranges" change="constructed activations, element (t 0, i 1612): v = 3071732103737 past the clamp, flag 0, g = v"
RESULT tamper case=12 row=9 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29339 witness="exception row 1, cell 3: (15, 65535) is not a row of the table of ranges" change="a row -1 added to the table of exceptions, its count 0"
RESULT tamper case=13 row=10 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29339 witness="exception row 1, cell 3: (15, 65535) is not a row of the table of ranges" change="element (t 0, i 10): branch 1 and u = 64 g for g = 3264 in the table's range"
RESULT tamper case=14 row=11 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29339 witness="" change="the count of row 32 of the table of ranges moved by 1"
RESULT tamper case=15 row=12 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=854013 witness="" change="the last value of round 2 of the zero-check moved by 1"
RESULT tamper case=16 row=12 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:199:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=260345 witness="" change="a claimed numerator of layer 5 of the lookup argument moved by 1"
RESULT tamper case=17 row=13 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:303:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=1146296 witness="" change="the first element of the first row opened in the request moved by 1"
RESULT tamper case=18 row=13 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:303:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=10634429 witness="" change="a node of the first path of R's opening moved by 1"
RESULT tamper case=19 row=14 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:388:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=8914 witness="" change="a proof with 202 queries an opening"
RESULT tamper case=20 row=14 refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=22484780 witness="" change="the proof without its last 8 bytes"
RESULT tamper case=21 row=14 refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=22485255 witness="" change="one byte after the proof"
RESULT tamper made=21 refused=21

## The units of the guest: each a run without the measured thing and one with it
$ <repo>/crates/tensor-host/target/release/tensor units
RESULT unit kind=round degree=2 unit=round units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=793041 gas_n=780197 poseidon2_n=3000 sha_compress_n=1 cycles_per_unit=791.632 gas_per_unit=776.676
RESULT unit kind=round degree=3 unit=round units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=1159041 gas_n=1116207 poseidon2_n=3000 sha_compress_n=1 cycles_per_unit=1157.632 gas_per_unit=1112.686
RESULT unit kind=round degree=5 unit=round units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=2382041 gas_n=2167471 poseidon2_n=5000 sha_compress_n=1 cycles_per_unit=2380.632 gas_per_unit=2163.950
RESULT unit kind=round degree=6 unit=round units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=2850041 gas_n=2580099 poseidon2_n=6000 sha_compress_n=1 cycles_per_unit=2848.632 gas_per_unit=2576.578
RESULT unit kind=path depth=20 unit=path units=100 exit=0/0 cycles_0=1865 gas_0=4010 cycles_n=215992 gas_n=294882 poseidon2_n=2000 sha_compress_n=1 cycles_per_unit=2141.270 gas_per_unit=2908.720
RESULT unit kind=path depth=24 unit=path units=100 exit=0/0 cycles_0=1865 gas_0=4010 cycles_n=251840 gas_n=345738 poseidon2_n=2400 sha_compress_n=1 cycles_per_unit=2499.750 gas_per_unit=3417.280
RESULT unit kind=leaf-row columns=1 unit=leaf units=1000 exit=0/0 cycles_0=1418 gas_0=3568 cycles_n=928447 gas_n=1343909 poseidon2_n=2000 sha_compress_n=1001 cycles_per_unit=927.029 gas_per_unit=1340.341
RESULT unit kind=leaf-row columns=4 unit=leaf units=1000 exit=0/0 cycles_0=1418 gas_0=3568 cycles_n=950447 gas_n=1391852 poseidon2_n=2000 sha_compress_n=1001 cycles_per_unit=949.029 gas_per_unit=1388.284
RESULT unit kind=leaf-row columns=256 unit=leaf units=250 exit=0/0 cycles_0=1418 gas_0=3568 cycles_n=2495447 gas_n=7248682 poseidon2_n=500 sha_compress_n=8251 cycles_per_unit=9976.116 gas_per_unit=28980.456
RESULT unit kind=leaf-pair unit=leaf units=1000 exit=0/0 cycles_0=1418 gas_0=3538 cycles_n=75434 gas_n=125709 poseidon2_n=2000 sha_compress_n=1 cycles_per_unit=74.016 gas_per_unit=122.171
RESULT unit kind=fold unit=fold units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=234443 gas_n=246090 poseidon2_n=0 sha_compress_n=1 cycles_per_unit=233.034 gas_per_unit=242.569
RESULT unit kind=multiply-add unit=element units=65536 exit=0/0 cycles_0=1477 gas_0=3580 cycles_n=1902074 gas_n=3623545 poseidon2_n=0 sha_compress_n=1 cycles_per_unit=29.001 gas_per_unit=55.236

## Step 3 and step 6: the derived figures, from the RESULT lines above
$ python3 -I model/m15_slice.py <log of this run>
== 1. the run
   machine: Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64
   the guest program crates/tensor-guest: 239,264 bytes, SHA-256 9b8dc27ff280c788190a7b52b62fc0328bdb31c8fc23a264c46a9231ca2ef18a; its verifying key 0x00d9760e23483d5e323c375bfe4dc322f135c6ecb3146737950efde9c92cb2d9
   R from the weights file (SHA-256 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a): 30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d, over 8,388,608 elements; the id's SHA-256 3545199838fb7b919ed2ac96456eec67b36a437fbdc156b1273749a3d2fe47c8; both proofs are for this R, and the guest's public values at both sizes are this R and the request's root C
== 2. the CPU prover (measured, on the machine above; it predicts no GPU)
   16 positions: a request 2.55 s (the witness 0.01 s, the proof 2.54 s); R committed once a model in 3.65 s; 14 threads; the proof 3,466,520 bytes, verified natively in 0.078 s
      peak memory: 2.66 GB resident (/usr/bin/time -l), 1.75 GB footprint (counts compressed pages); the process's peak after R's commitment, before the witness: 1.35 GB
      commitment of the request 0.457 s; lookup argument 0.093 s; zero-check 0.023 s; matrix product 0.001 s; batching 0.070 s; opening of the request 0.245 s; opening of R 1.645 s
      the data: shifts 6..8, FC_K 45; clamp flags 0 and 0; GELU's branches: below the table 0, in it 49,151, above it 1; exceptions: 2^0 rows
   1,024 positions: a request 22.60 s (the witness 0.30 s, the proof 22.31 s); R committed once a model in 3.72 s; 14 threads; the proof 4,100,680 bytes, verified natively in 0.093 s
      peak memory: 4.89 GB resident (/usr/bin/time -l), 9.53 GB footprint (counts compressed pages); the process's peak after R's commitment, before the witness: 1.39 GB
      commitment of the request 11.299 s; lookup argument 3.857 s; zero-check 1.092 s; matrix product 0.007 s; batching 0.514 s; opening of the request 3.627 s; opening of R 1.789 s
      the data: shifts 6..8, FC_K 45; clamp flags 0 and 0; GELU's branches: below the table 0, in it 3,145,727, above it 1; exceptions: 2^0 rows
== 3. the verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)
   16 positions: read 3,518; claim 6,167; lookup argument 831,652; zero-check 56,066; matrix product 8,174; batching 209,427; opening of the request 9,487,782; opening of R 11,896,113; in all 22,498,899 PGU reported, 19,798,304 cycles, 119,181 calls of Poseidon2
      with the input rows SP1's report leaves out (3,466,520 bytes at 1.387 PGU a byte, derived): 27,308,469 PGU = 2.73 x 10^7
   1,024 positions: read 3,518; claim 6,167; lookup argument 1,140,029; zero-check 70,628; matrix product 8,573; batching 229,861; opening of the request 12,815,585; opening of R 11,895,770; in all 26,170,131 PGU reported, 22,986,012 cycles, 139,735 calls of Poseidon2
      with the input rows SP1's report leaves out (4,100,680 bytes at 1.387 PGU a byte, derived): 31,859,556 PGU = 3.19 x 10^7
== 4. the units of the guest against M14's (measured; the stop rule of section 8)
   a sumcheck round of degree 2: 776.7 PGU against 624.1 (M14's unit): 1.24 x
   a sumcheck round of degree 3: 1,112.7 PGU against 944.0 (M14's unit): 1.18 x
   a sumcheck round of degree 5: 2,163.9 PGU against 1,583.8 (M14's degrees 2 and 3 continued in a straight line, as model/stage4_b.py did): 1.37 x
   a sumcheck round of degree 6: 2,576.6 PGU against 1,903.7 (the same): 1.35 x
   a Merkle path of depth 20: 2,908.7 PGU against 2,244.9 (M14's unit): 1.30 x
   a Merkle path of depth 24: 3,417.3 PGU against 2,634.8 (M14's unit): 1.30 x
   a level of a path: 127.1 PGU against 97.5 (M14's unit): 1.30 x
   a multiply-add, an element of the extension by one of the base field: 55.2 PGU against 34.3 (M14's unit: an inner product that reduces once at its end): 1.61 x
   a fold of a pair of the extension, its two values read: 242.6 PGU against 68.6 (the price section 4 first gave a fold, two of M14's multiply-adds; M14 measured no fold): 3.54 x OVER TWICE
   a leaf of a row of one element: 1,340.3 PGU against 249.8 (the price in model/stage4_b.py: its bytes at M14's SHA-256 a byte, two calls of Poseidon2): 5.37 x OVER TWICE
   a leaf of a row of four elements: 1,388.3 PGU against 554.2 (the same): 2.51 x OVER TWICE
   a leaf of a row of 256 elements: 28,980.5 PGU against 26,127.5 (the same): 1.11 x
   a leaf of a pair of the extension: 122.2 PGU against 148.3 (the price in model/stage4_b.py: its words absorbed by Poseidon2): 0.82 x
   the multiply-add's gap to M14's unit, 20.9 PGU: its measured run reads 3 words of input an element for the first time and M14's 1, at 10.17 PGU a word (a row of MemoryLocal and two of Global, research/evidence/sp1-findings.md, H16), 20.3 PGU; the rest 0.6
   a round of degree 5 (the zero-check): 2,163.9 PGU; a leaf: 588.0 PGU and 2.00 a byte of its row; the rest of a path: 365.9 PGU
   the stop rule, a unit over twice M14's: not met. Over twice the price section 4 gave them, and not units M14 measured: a fold of a pair of the extension, its two values read (3.54 x); a leaf of a row of one element (5.37 x); a leaf of a row of four elements (2.51 x)
== 5. the prover's own counts for one proof (measured: the feature count, the stand-in permutation)
   16 positions: 1,016,053 cells of the request in 1 column(s) of 2^20; 950,292 lookups and 147,489 rows of tables; the weights 2^23
      witness                      base_add 1,900,565 ext_mul 4,587,520 ext_base_mul 131,072 ext_add 8,257,536
      commitment of the request    base_mul 75 base_add 10,485,760 sha_bytes 16,777,216 sha_blocks 2,097,152 poseidon2 6,291,461 butterfly 22,020,096
      commitment of the weights    base_mul 72 base_add 96,468,992 sha_bytes 134,217,728 sha_blocks 16,777,216 poseidon2 50,331,647 butterfly 201,326,592
      lookup argument              base_mul 3 base_add 90,235 ext_mul 32,987,734 ext_base_mul 156,392 ext_add 46,830,284 poseidon2 1,355
      zero-check                   ext_mul 28,975,134 ext_base_mul 393,291 ext_add 47,662,085 poseidon2 102
      matrix product               ext_mul 9,256 ext_base_mul 2,375,680 ext_add 2,393,169 poseidon2 31
      batching                     base_add 4,718,592 ext_mul 52,179,662 ext_base_mul 4,718,592 ext_add 127,677,150 poseidon2 131
      opening of the request       base_mul 2,108,273 ext_mul 8,388,701 ext_base_mul 5,242,878 ext_add 24,117,408 poseidon2 3,145,808
      opening of R                 base_mul 16,883,792 ext_mul 67,108,972 ext_base_mul 41,943,038 ext_add 192,938,171 poseidon2 25,165,913
      verification, natively       base_mul 13,146 ext_mul 16,145 ext_base_mul 10,089 ext_add 35,712 sha_bytes 6,496 sha_blocks 812 poseidon2 119,181
   1,024 positions: 55,735,333 cells of the request in 4 column(s) of 2^24; 60,818,436 lookups and 147,489 rows of tables; the weights 2^23
      witness                      base_add 121,635,845 ext_mul 293,601,280 ext_base_mul 8,388,608 ext_add 528,482,304
      commitment of the request    base_mul 284 base_add 805,306,368 sha_bytes 1,073,741,824 sha_blocks 33,554,432 poseidon2 100,663,301 butterfly 1,677,721,600
      commitment of the weights    base_mul 72 base_add 96,468,992 sha_bytes 134,217,728 sha_blocks 16,777,216 poseidon2 50,331,647 butterfly 201,326,592
      lookup argument              base_mul 3 base_add 612,883 ext_mul 1,820,913,344 ext_base_mul 4,820,912 ext_add 2,573,501,474 poseidon2 1,951
      zero-check                   ext_mul 1,853,902,746 ext_base_mul 25,165,929 ext_add 3,049,361,213 poseidon2 132
      matrix product               ext_mul 10,264 ext_base_mul 3,407,872 ext_add 3,426,369 poseidon2 31
      batching                     base_add 37,748,736 ext_mul 411,409,712 ext_base_mul 37,748,736 ext_add 1,015,389,516 poseidon2 149
      opening of the request       base_mul 33,779,781 ext_mul 134,217,849 ext_base_mul 234,881,022 ext_add 536,871,112 poseidon2 50,331,740
      opening of R                 base_mul 16,883,792 ext_mul 67,108,972 ext_base_mul 41,943,038 ext_add 192,938,171 poseidon2 25,165,913
      verification, natively       base_mul 14,386 ext_mul 19,179 ext_base_mul 12,149 ext_add 42,705 sha_bytes 16,240 sha_blocks 812 poseidon2 139,735
   the commitments' counts are those of their structure at both sizes and for R: h + 1 butterflies and h/2 additions an element committed, each row in whole blocks of SHA-256, 3 calls of Poseidon2 a row
   a unit of work, at 1,024 positions (derived; what model/stage4_b.py takes):
      the witness, a cell                                    base_add 2.182 ext_mul 5.268 ext_base_mul 0.151 ext_add 9.482
      the zero-check, a cell                                 ext_mul 33.263 ext_base_mul 0.452 ext_add 54.711
      the lookup argument, a leaf                            base_add 0.010 ext_mul 29.868 ext_base_mul 0.079 ext_add 42.212
      the matrix product, a weight or an activation          ext_mul 0.003 ext_base_mul 1.000 ext_add 1.005
      the batching, an element committed (both commitments)  base_add 0.500 ext_mul 5.449 ext_base_mul 0.500 ext_add 13.449
      an opening, an element committed                       ext_base_mul 3.000 ext_add 3.000
      an opening, an element of a column                     base_mul 2.012 ext_mul 8.000 ext_base_mul 2.000 ext_add 20.000 poseidon2 3.000
   the counts at 16 positions from those a unit at 1,024, over the counts measured (1 is exact; the cells' mix differs between sizes):
      witness                      base_add 1.167 ext_mul 1.167 ext_base_mul 1.167 ext_add 1.167
      zero-check                   ext_mul 1.166 ext_add 1.166
      lookup argument              ext_mul 0.994 ext_add 0.990
      matrix product               ext_base_mul 1.000 ext_add 0.998
      batching                     base_add 1.000 ext_mul 0.986 ext_base_mul 1.000 ext_add 0.994
      opening of the request       base_mul 1.001 ext_mul 1.000 ext_base_mul 1.000 ext_add 1.000 poseidon2 1.000
      opening of R                 base_mul 1.000 ext_mul 1.000 ext_base_mul 1.000 ext_add 1.000 poseidon2 1.000
== 6. the tamper cases (measured: natively and in the guest, at 16 positions)
   21 of 21 refused, over the 14 rows of section 8's table; each with exit code 1, no public values, and its message and file word for word
    1 (row  1) activation (t 0, j 0) moved by 1 after the request was committed: verify/src/sumcheck.rs:86:5, 'opening of the request: a round of its sumcheck does not sum to its claim'
    2 (row  2) FC_W[0][0] moved by 1; the claim's R is the root of the true weights: verify/src/sumcheck.rs:86:5, 'opening of R: a round of its sumcheck does not sum to its claim'
    3 (row  2) FC_M[0] moved by 1; the claim's R is the root of the true weights: verify/src/sumcheck.rs:86:5, 'opening of R: a round of its sumcheck does not sum to its claim'
    4 (row  2) GELU entry used by element (t 0) moved by 1; the claim's R is the root of the true weights: verify/src/sumcheck.rs:86:5, 'opening of R: a round of its sumcheck does not sum to its claim'
    5 (row  3) the claim's R is the root of weights with FC_W[0][0] moved by 1; the proof is honest: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
    6 (row  4) u of element (t 0, i 0) moved by 1: verify/src/verifier.rs:164:9, 'lookup argument: the table GELU does not balance'
    7 (row  5) element (t 0, i 0): the cells of Y*M + half + 2^63 + g: verify/src/verifier.rs:164:9, 'lookup argument: the table of ranges does not balance'
    8 (row  6) element (t 0, i 0): quotient + 1, remainder - 2^5 in the field: verify/src/verifier.rs:164:9, 'lookup argument: the table of ranges does not balance'
    9 (row  7) element (t 0, i 0): the low part of the split cell 37 with width 5: verify/src/verifier.rs:164:9, 'lookup argument: the table of ranges does not balance'
   10 (row  8) element (t 0, i 0): clamp flag 1 on v = -17 inside the bounds, g = 2^24: verify/src/verifier.rs:164:9, 'lookup argument: the table of ranges does not balance'
   11 (row  8) constructed activations, element (t 0, i 1612): v = 3071732103737 past the clamp, flag 0, g = v: verify/src/verifier.rs:164:9, 'lookup argument: the table of ranges does not balance'
   12 (row  9) a row -1 added to the table of exceptions, its count 0: verify/src/verifier.rs:164:9, 'lookup argument: the table of ranges does not balance'
   13 (row 10) element (t 0, i 10): branch 1 and u = 64 g for g = 3264 in the table's range: verify/src/verifier.rs:164:9, 'lookup argument: the table of ranges does not balance'
   14 (row 11) the count of row 32 of the table of ranges moved by 1: verify/src/verifier.rs:164:9, 'lookup argument: the table of ranges does not balance'
   15 (row 12) the last value of round 2 of the zero-check moved by 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   16 (row 12) a claimed numerator of layer 5 of the lookup argument moved by 1: verify/src/verifier.rs:199:9, 'lookup argument: a layer does not match its claim'
   17 (row 13) the first element of the first row opened in the request moved by 1: verify/src/verifier.rs:303:9, "opening of the request: a row's path does not lead to the root"
   18 (row 13) a node of the first path of R's opening moved by 1: verify/src/verifier.rs:303:9, "opening of R: a row's path does not lead to the root"
   19 (row 14) a proof with 202 queries an opening: verify/src/verifier.rs:388:5, "proof reader: the proof does not have the parameters' number of queries"
   20 (row 14) the proof without its last 8 bytes: verify/src/reader.rs:35:9, 'proof reader: the proof ends early'
   21 (row 14) one byte after the proof: verify/src/reader.rs:77:9, 'proof reader: bytes after the proof'
   A refused case shows that this change was refused, and nothing about changes that were not tried
$ python3 -I model/stage4_b.py <log of this run>
== 1. the field (derived: the bounds are those of model/m1_products.py and model/m10_gemma3.py, for every valid weights file)
   KoalaBear, 2^31 - 2^24 + 1: 2,130,706,433; the largest power of two that divides p - 1 is 2^24, and p^2 - 1, 2^25
   2^61 - 1: 2,305,843,009,213,693,951; the largest power of two that divides p - 1 is 2^1, and p^2 - 1, 2^62
   Goldilocks, 2^64 - 2^32 + 1: 18,446,744,069,414,584,321; the largest power of two that divides p - 1 is 2^32, and p^2 - 1, 2^33
   GPT-2 124M: 24 values, 6 of them never negative. Held by one element of the field, with nothing else done: KoalaBear 2; 2^61 - 1 13; Goldilocks 24
      the largest signed value: Y[i] * M[i], plus rounding, 6,917,529,025,493,598,208, 75.0 % of 2^63 - 2^32; the largest that is never negative: e[j] * inv, 4,611,686,018,427,387,904, 25.0 % of Goldilocks' modulus
   Gemma 3 270M: 16 values, 4 of them never negative. Held by one element of the field, with nothing else done: KoalaBear 2; 2^61 - 1 9; Goldilocks 16
      the largest signed value: an entry of Rot, plus the rounding of 4.7, step 4, 5,620,492,339,253,346,304, 60.9 % of 2^63 - 2^32; the largest that is never negative: sum_j x[j]^2, 9,223,371,761,976,870,912, 50.0 % of Goldilocks' modulus
   a result of a matrix product is bounded by 2,147,483,647; signed, it has 4,294,967,295 possible values, 2.02 times KoalaBear's modulus
   why a quotient and a remainder are not enough: Goldilocks' modulus over 2^40 is 16,777,216.00, so a quotient moved by about 2^24 = 16,777,216 still satisfies x = q * 2^40 + rem in the field; a clamp to 2^24 does not see it. The cells below hold the whole of x + half + a power of two instead: 2^63 for the widest values, and for the others the least power of two above the bound that keeps the cells to one integer (offset())
== 2. the cells (a cell is a number below 2^16; the table of ranges has 131,072 rows)
-- GPT-2 124M, 512 + 512 tokens: the cells of the request (derived from the shapes and the gadgets)
   operation                                                          times     elements  cells  lookups    cells in all   share
   embedding                                                              1      786,432     10       10       7,864,320    0.2 %
   LayerNorm and Quantise, twice a block                                 24      786,432     17       19     320,864,256   10.1 %
   queries and keys (product 1)                                          12    1,572,864      7        8     132,120,576    4.2 %
   values (product 1)                                                    12      786,432      7        8      66,060,288    2.1 %
   attention scores to weights (product 2)                               12    6,297,600     18       17   1,360,281,600   42.9 %
   Quantise of the mix (product 3)                                       12      786,432      6        8      56,623,104    1.8 %
   residual additions (products 4 and 6)                                 24      786,432     10       10     188,743,680    6.0 %
   MLP hidden units (product 5, GELU, Quantise)                          12    3,145,728     18       21     679,477,248   21.4 %
   values of a row (an allowance)                                        12        1,024    352      352       4,325,376    0.1 %
   LayerNorm and Quantise before the head                                 1      393,216     17       19       6,684,672    0.2 %
   logits and the arg-max (product 7)                                     1   25,731,584     10       10     257,315,840    8.1 %
   counts of uses of the tables' rows, one set a lookup argument         14    2,097,152      1        0      29,360,128    0.9 %
   the exceptions, one table a lookup argument (an allowance)            14    1,048,576      4        4      58,720,256    1.9 %
   cells: 3,168,441,344 = 2^31.56 with no place wasted; 3,506,852,864 = 2^31.71 cut into boxes (1.107 x); 5,996,412,928 = 2^32.48 with every side padded (1.89 x)
   lookups: 3,262,477,312 (1.03 a cell); identities: 1,712,073,216; against the 195,674,624 results of the matrix products: 16.2 cells a result (M14 took 4)
-- Gemma 3 270M, 512 + 512 tokens: the cells of the request (derived from the shapes and the gadgets)
   operation                                                          times     elements  cells  lookups    cells in all   share
   embedding                                                              1      655,360     10       10       6,553,600    0.1 %
   RMSNorm and Quantise, twice a block                                   36      655,360     17       19     401,080,320    7.7 %
   queries: clamp, RMSNorm, rotation (product 1)                         18    1,048,576     27       28     509,607,936    9.7 %
   keys: the same (product 1)                                            18      262,144     27       28     127,401,984    2.4 %
   values (product 1)                                                    18      262,144      7        8      33,030,144    0.6 %
   attention scores to weights, local blocks (product 2)                 15    1,573,888     18       17     424,949,760    8.1 %
   attention scores to weights, the other blocks (product 2)              3    2,099,200     18       17     113,356,800    2.2 %
   Quantise of the mix (product 3)                                       18    1,048,576      6        8     113,246,208    2.2 %
   second norms and residual additions (products 4 and 6)                36      655,360     29       29     684,195,840   13.1 %
   MLP hidden units (product 5, GELU, the product of two, Quantise)      18    2,097,152     35       38   1,321,205,760   25.2 %
   values of a row (an allowance)                                        18        1,024    504      504       9,289,728    0.2 %
   RMSNorm and Quantise before the head                                   1      327,680     17       19       5,570,560    0.1 %
   logits and the arg-max (product 7)                                     1  134,217,728     10       10   1,342,177,280   25.6 %
   counts of uses of the tables' rows, one set a lookup argument         24    2,097,152      1        0      50,331,648    1.0 %
   the exceptions, one table a lookup argument (an allowance)            24    1,048,576      4        4     100,663,296    1.9 %
   cells: 5,242,660,864 = 2^32.29 with no place wasted; 5,482,921,984 = 2^32.35 cut into boxes (1.046 x); 6,721,748,992 = 2^32.65 with every side padded (1.28 x)
   lookups: 5,389,571,072 (1.03 a cell); identities: 2,540,527,616; against the 318,279,680 results of the matrix products: 16.5 cells a result (M14 took 4)
== 3. the commitment: Reed-Solomon over Goldilocks at rate 1/2, columns of 2^24 cells, rows hashed with SHA-256 and the tree with Poseidon2; 203 queries by SP1's formula at this rate (124 at rate 1/4, as M14 counted)
-- GPT-2 124M: the commitment (derived)
   the request: 3,506,852,864 cells in 210 columns of 2^24; encoded at rate 1/2, 56.4 GB of codeword, one Merkle tree of 2^25 rows; the cells themselves, 2 bytes each, 7.0 GB
   the weights, once per model: 124,663,284 cells in 8 columns of 2^24; 2.1 GB of codeword
   NVIDIA L40S, 48 GB: 62 columns encoded at a time, so one commitment in 4 pass(es) over the columns; a lookup argument of 2^28 lookups holds 25.8 GB
   NVIDIA H200, 141 GB: 236 columns encoded at a time, so one commitment in 1 pass(es) over the columns; a lookup argument of 2^28 lookups holds 25.8 GB
   lookup arguments: 14 (12 x 1 of 249,671,680 leaves; 1 x 2 of 141,738,496 leaves)
-- Gemma 3 270M: the commitment (derived)
   the request: 5,482,921,984 cells in 327 columns of 2^24; encoded at rate 1/2, 87.8 GB of codeword, one Merkle tree of 2^25 rows; the cells themselves, 2 bytes each, 11.0 GB
   the weights, once per model: 269,311,795 cells in 17 columns of 2^24; 4.6 GB of codeword
   NVIDIA L40S, 48 GB: 55 columns encoded at a time, so one commitment in 6 pass(es) over the columns; a lookup argument of 2^28 lookups holds 25.8 GB
   NVIDIA H200, 141 GB: 228 columns encoded at a time, so one commitment in 2 pass(es) over the columns; a lookup argument of 2^28 lookups holds 25.8 GB
   lookup arguments: 24 (15 x 1 of 222,477,312 leaves; 3 x 1 of 231,407,616 leaves; 1 x 6 of 231,238,998 leaves)
== 4. the verifier in SP1's guest
-- GPT-2 124M: the gas of verifying the tensor proof in SP1's guest (derived from M14's unit costs; the rounds of degree 6 projected)
   813 rounds of matrix products, 499 of sums of squares, 3,002 of zero-checks, 6,076 of lookup arguments; 22,249 evaluation claims (377 on the weights); two openings, of 2^32 and 2^27 cells, 203 queries each
   matrix-product sumchecks 507,395; sums of squares of the normalisations 471,060; zero-checks 5,714,985; lookup arguments 5,735,793; evaluation claims 4,520,657; batching sumchecks 36,822; openings 24,071,304; the tokens in the embedding and the arg-max 4,775,824; the claim read and committed 65,438; the proof's input rows left out of SP1's report 8,387,608
   in all 54,286,887 PGU = 5.43 x 10^7; the proof 6.05 MB; under 3 x 10^8 PGU (B), 5.5 times under the line; M14's two figures were 8.70 x 10^6 and 1.83 x 10^7, so this is 3.0 times the larger
   at the rate of M12's full request on its third machine: 6.25 s (projected, if proving time follows prover gas)
   KoalaBear^4's unit costs on the same counts (not a design: the same cells are not exact there): 5.26 x 10^7 (0.97 x); under 3 x 10^8 PGU (B)
   leaves hashed with Poseidon2 instead of SHA-256: 5.10 x 10^7 (0.94 x); under 3 x 10^8 PGU (B)
   rate 1/4: 4.32 x 10^7 (0.80 x); under 3 x 10^8 PGU (B)
   columns of 2^21 cells: 9.46 x 10^7 (1.74 x); under 3 x 10^8 PGU (B)
   columns of 2^26 cells: 5.29 x 10^7 (0.98 x); under 3 x 10^8 PGU (B)
   every side padded, no boxes: 5.63 x 10^7 (1.04 x); under 3 x 10^8 PGU (B)
   twice the cells and lookups: 6.45 x 10^7 (1.19 x); under 3 x 10^8 PGU (B)
-- Gemma 3 270M: the gas of verifying the tensor proof in SP1's guest (derived from M14's unit costs; the rounds of degree 6 projected)
   1,219 rounds of matrix products, 2,143 of sums of squares, 4,812 of zero-checks, 10,416 of lookup arguments; 35,384 evaluation claims (636 on the weights); two openings, of 2^33 and 2^29 cells, 203 queries each
   matrix-product sumchecks 760,780; sums of squares of the normalisations 2,023,009; zero-checks 9,160,730; lookup arguments 9,832,787; evaluation claims 6,648,209; batching sumchecks 38,694; openings 27,544,146; the tokens in the embedding and the arg-max 5,337,685; the claim read and committed 65,438; the proof's input rows left out of SP1's report 9,802,947
   in all 71,214,426 PGU = 7.12 x 10^7; the proof 7.07 MB; under 3 x 10^8 PGU (B), 4.2 times under the line; M14's two figures were 1.46 x 10^7 and 2.28 x 10^7, so this is 3.1 times the larger
   at the rate of M12's full request on its third machine: 8.10 s (projected, if proving time follows prover gas)
   KoalaBear^4's unit costs on the same counts (not a design: the same cells are not exact there): 6.99 x 10^7 (0.98 x); under 3 x 10^8 PGU (B)
   leaves hashed with Poseidon2 instead of SHA-256: 6.60 x 10^7 (0.93 x); under 3 x 10^8 PGU (B)
   rate 1/4: 5.86 x 10^7 (0.82 x); under 3 x 10^8 PGU (B)
   columns of 2^21 cells: 1.38 x 10^8 (1.94 x); under 3 x 10^8 PGU (B)
   columns of 2^26 cells: 6.71 x 10^7 (0.94 x); under 3 x 10^8 PGU (B)
   every side padded, no boxes: 7.15 x 10^7 (1.00 x); under 3 x 10^8 PGU (B)
   twice the cells and lookups: 8.74 x 10^7 (1.23 x); under 3 x 10^8 PGU (B)
   what stays plain guest code that is not the verifier, GPT-2 124M: the tokens in the embedding and the arg-max 4,775,824 PGU; the claim read and committed 65,438 PGU. Every operation of the forward pass is in the tensor proof
== 4, derived again from the slice's units (M15, measured): the openings as the slice's verifier makes them, every item priced with M15's units; the lookup arguments by their rounds and their instance-layers; each other item times what its stage of the slice's guest measured over its price where above 1 (derived; projected for a full request)
   the slice at 16 positions, by stage of its guest, measured against priced: the claim read and committed 9,685 against 1,256 (7.71); lookup arguments 831,652 against 255,918 (3.25); zero-checks 56,066 against 159,748 (0.35); matrix-product sumchecks 8,174 against 8,543 (0.96); batching sumchecks and evaluation claims 209,427 against 80,925 (2.59); openings 21,383,895 against 19,347,215 (1.11); the proof's input rows left out of SP1's report 4,809,570 against 4,583,174 (1.05)
   the slice at 1,024 positions, by stage of its guest, measured against priced: the claim read and committed 9,685 against 1,256 (7.71); lookup arguments 1,140,029 against 419,483 (2.72); zero-checks 70,628 against 221,586 (0.32); matrix-product sumchecks 8,573 against 8,543 (1.00); batching sumchecks and evaluation claims 229,861 against 90,225 (2.55); openings 24,711,355 against 22,324,294 (1.11); the proof's input rows left out of SP1's report 5,689,425 against 5,457,013 (1.04)
   the slice's lookup stage as its verifier runs it (25 instances): at 16 positions 831,652 PGU, 136 rounds of degree 3 (18 % of the stage at the measured 1,112.7 PGU a round) and 292 instance-layers; at 1,024 positions 1,140,029 PGU, 231 rounds of degree 3 (23 % of the stage at the measured 1,112.7 PGU a round) and 394 instance-layers; as a line in the instance-layers, 1,987 PGU an instance-layer and 100,129 PGU fixed an argument (derived: two sizes, two unknowns; its price by rounds alone, above, does not grow as the stage does)
-- GPT-2 124M, with one instance an argument, a tree over all its leaves, as section 3 counts the arguments (14 arguments, 5,292 rounds, 392 instance-layers): 106,025,954 PGU = 1.06 x 10^8, 1.95 times section 4's 5.43 x 10^7; the proof 6.04 MB; under 3 x 10^8 PGU (B), 2.8 times under the line; 12.20 s at M12's rate (projected, if proving time follows prover gas)
      matrix-product sumchecks                           M14's units      507,395; M15's      631,438; times 1.00:      633,623
      sums of squares of the normalisations              M14's units      471,060; M15's      555,230; times 1.00:      557,152
      zero-checks                                        M14's units    5,714,985; M15's    7,734,887; times 1.00:    7,734,887
      lookup arguments                                   M14's units    5,735,793; M15's    8,069,035; times 1.00:    8,069,035
      evaluation claims                                  M14's units    4,520,657; M15's    6,777,765; times 2.59:   17,540,339
      batching sumchecks                                 M14's units       36,822; M15's       45,824; times 2.59:      118,589
      openings                                           M14's units   24,071,304; M15's   38,095,652; times 1.11:   42,169,091
      the tokens in the embedding and the arg-max        M14's units    4,775,824; M15's    7,692,426; times 2.59:   19,907,411
      the claim read and committed                       M14's units       65,438; M15's       65,438; times 7.71:      504,588
      the proof's input rows left out of SP1's report    M14's units    8,387,608; M15's    8,377,419; times 1.05:    8,791,240
      with the slice's form, an instance for each lookup column of each domain, every side padded (4,200 rounds, 32,841 instance-layers): the lookup arguments 71,329,454 PGU, in all 172,208,284 PGU = 1.72 x 10^8, 0.57 of the line; the proof 8.04 MB (projected)
      with the slice's form with boxes, an instance for each lookup column of each box (3,864 rounds, 126,291 instance-layers): the lookup arguments 256,638,754 PGU, in all 366,194,140 PGU = 3.66 x 10^8, 1.22 of the line; the proof 14.00 MB (projected)
-- Gemma 3 270M, with one instance an argument, a tree over all its leaves, as section 3 counts the arguments (24 arguments, 9,072 rounds, 672 instance-layers): 140,137,186 PGU = 1.40 x 10^8, 1.97 times section 4's 7.12 x 10^7; the proof 7.24 MB; under 3 x 10^8 PGU (B), 2.1 times under the line; 15.94 s at M12's rate (projected, if proving time follows prover gas)
      matrix-product sumchecks                           M14's units      760,780; M15's      946,768; times 1.00:      950,044
      sums of squares of the normalisations              M14's units    2,023,009; M15's    2,384,486; times 1.00:    2,392,737
      zero-checks                                        M14's units    9,160,730; M15's   12,398,493; times 1.00:   12,398,493
      lookup arguments                                   M14's units    9,832,787; M15's   13,832,631; times 1.00:   13,832,631
      evaluation claims                                  M14's units    6,648,209; M15's    9,907,270; times 2.59:   25,639,259
      batching sumchecks                                 M14's units       38,694; M15's       48,154; times 2.59:      124,619
      openings                                           M14's units   27,544,146; M15's   46,522,530; times 1.11:   51,497,026
      the tokens in the embedding and the arg-max        M14's units    5,337,685; M15's    8,597,417; times 2.59:   22,249,459
      the claim read and committed                       M14's units       65,438; M15's       65,438; times 7.71:      504,588
      the proof's input rows left out of SP1's report    M14's units    9,802,947; M15's   10,051,797; times 1.05:   10,548,328
      with the slice's form, an instance for each lookup column of each domain, every side padded (8,424 rounds, 84,195 instance-layers): the lookup arguments 179,070,035 PGU, in all 313,097,054 PGU = 3.13 x 10^8, 1.04 of the line; the proof 12.55 MB (projected)
      with the slice's form with boxes, an instance for each lookup column of each box (8,424 rounds, 156,046 instance-layers): the lookup arguments 321,836,443 PGU, in all 462,558,688 PGU = 4.63 x 10^8, 1.54 of the line; the proof 17.15 MB (projected)
   the stop rule of section 8 on the verifier's gas derived again (over 3 x 10^8 PGU): not met with one instance an argument, which no code has built. In the form the slice built, of the line: GPT-2 124M 0.57 and 1.22; Gemma 3 270M 1.04 and 1.54 (padded, with boxes). The outcome rests on how few instances a layer has (Q35)
== 5. the tensor prover on a card: a first estimate of its time (projected)
   NVIDIA's table of instruction throughput (asserted: CUDA C++ Best Practices Guide 13.5, section 12.1.1, Table 5, compute capabilities 8.9 and 9.0), results a cycle a multiprocessor: single precision 128; additions 128; extended-precision additions 64; multiplies and multiply-adds 64; extended-precision multiply-adds 32; shifts 64; logical operations 64
   NVIDIA L40S (asserted: datasheet 3110647, FEB24; the figures without sparsity): 48 GB at 864 GB/s; INT8 on the tensor cores 733.0 x 10^12 operations a second; single precision 91.6 x 10^12
      142 multiprocessors at 2,520 MHz (18,176 CUDA cores on the datasheet, 128 a multiprocessor (the Ada whitepaper, V2.02); the clock derived from the datasheet's single-precision rate; it prints no clock); with the table they give 91.6 x 10^12 single-precision operations a second, 1.000 times the datasheet's
      taken as: 366.5 x 10^12 multiply-accumulates of bytes a second; 864 GB a second moved; integer instructions a second: additions 45.8 x 10^12; extended-precision additions, multiplies and multiply-adds, shifts, logical operations 22.9 x 10^12; extended-precision multiply-adds 11.4 x 10^12
   NVIDIA H200 (asserted: datasheet 3512650, NOV24, preliminary; it prints the tensor rates with sparsity only, and half of each is taken here, as the H100 whitepaper prints for the same figures): 141 GB at 4,800 GB/s; INT8 on the tensor cores 1,979.0 x 10^12 operations a second; single precision 67.0 x 10^12
      132 multiprocessors at 1,980 MHz (the H100 SXM5's, H100 whitepaper V1.04, Table 3: the H200's datasheet prints neither; an assumption); with the table they give 66.9 x 10^12 single-precision operations a second, 0.999 times the datasheet's
      taken as: 989.5 x 10^12 multiply-accumulates of bytes a second; 4,800 GB a second moved; integer instructions a second: additions 33.5 x 10^12; extended-precision additions, multiplies and multiply-adds, shifts, logical operations 16.7 x 10^12; extended-precision multiply-adds 8.4 x 10^12
   the instructions of a unit of integer work (assumptions of this script, MIX; SHA-256's counted from its specification), and the cycles of a multiprocessor it takes at the table's rates: a Goldilocks multiplication 24 (2 mad, 6 mad_x, 16 add_x), 0.4688 cycles; addition 4 (4 add_x), 0.0625 cycles; a multiplication in its extension 100 (6 mad, 18 mad_x, 76 add_x), 1.844 cycles; addition 8 (8 add_x), 0.125 cycles; a KoalaBear multiplication 8 (4 mad, 4 add), 0.09375 cycles; addition 2 (2 add), 0.01562 cycles; SHA-256 on 64 bytes 2,296 (600 add, 672 shift, 1,024 logic), 31.19 cycles; a call of Poseidon2 6,000 (6,000 mad), 93.75 cycles; a cell 16 (8 shift, 8 logic), 0.25 cycles; a lookup 8 (8 add), 0.0625 cycles
   the bytes a unit of work moves through memory (assumptions of this script, BYTES): cell 4; lookup 8; encode_passes 4; zero_cell 40; lookup_argument 400; piece_live 96; batching_cell 10; state_row 96; reserve 4,000,000,000; the bytes of each operand on the tensor cores (DIGITS): field 16; cell 2; weight 1
   the operations a unit of work, as the CPU prover counted them at 1,024 positions (measured, model/m15_slice.py), beside what this script assumed before the slice:
      multiplications in the extension a cell, over a zero-check: 16 before, 33.26 counted
      multiplications in the extension a lookup (ePrint 2023/1284, section 3.3): 43 before, 29.87 counted
      additions in the extension a lookup (the same): 29 before, 42.21 counted
      calls of Poseidon2 a row of the codeword: 2 before, 3.00 counted
      additions an element committed, before its encoding: 0 before, 12.00 counted
      multiplications in the extension a cell, in the witness: 0 before, 5.27 counted
      multiplications in the extension an element committed, in the batching (five rounds were on the tensor cores, then an addition a cell): 0 before, 5.45 counted
      multiplications in the extension an element of a column, in an opening (only a second encoding was counted): 0 before, 8.00 counted
      the witness, a cell: 2.18 base_add, 5.27 ext_mul, 0.15 ext_base_mul, 9.48 ext_add
      a zero-check, a cell: 33.26 ext_mul, 0.45 ext_base_mul, 54.71 ext_add
      a lookup argument, a leaf: 0.01 base_add, 29.87 ext_mul, 0.08 ext_base_mul, 42.21 ext_add
      the batching, an element committed: 0.50 base_add, 5.45 ext_mul, 0.50 ext_base_mul, 13.45 ext_add
      an opening, an element committed: 3.00 ext_base_mul, 3.00 ext_add
      an opening, an element of a column: 2.01 base_mul, 8.00 ext_mul, 2.00 ext_base_mul, 20.00 ext_add, 3.00 poseidon2
   one measured share, GPT-2 124M: the serving run of M12's third machine did 232,816,115,712 operations a reply in 0.026460 GPU-seconds, 2.43 % of the L40S's datasheet rate in bfloat16 (derived)
   one measured share, Gemma 3 270M: the serving run of M12's third machine did 415,844,270,080 operations a reply in 0.039085 GPU-seconds, 2.94 % of the L40S's datasheet rate in bfloat16 (derived)
   SP1's own part of a request of GPT-2 124M, the smallest compressed proof of M12's third machine (1.606 s, measured) and the verifier's gas at that machine's rate: with M14's two figures 2.6 to 3.7 s; with this design's counts 7.85 s; derived again from the slice's units 13.81 s (projected)
-- GPT-2 124M on one NVIDIA L40S: serving 0.026460 GPU-seconds a reply (measured, M12's third machine); 10,000 times that is 264.6 s
   at the peak rates: 4.80 s in all (tensor cores 0.001 s, integer lanes 1.94 s, memory 2.86 s; the integer lanes 40 % of it). No program reaches these rates: this is a floor
      the forward pass and its cells               0.159 s ( 3.3 %)  tensor 0.001, lanes 0.112, memory 0.046
      the commitment: encoding                     0.673 s (14.0 %)  lanes 0.154, memory 0.520
      the commitment: hashing                      0.170 s ( 3.5 %)  lanes 0.105, memory 0.065
      zero-checks                                  0.835 s (17.4 %)  lanes 0.672, memory 0.162
      lookup arguments                             2.064 s (43.0 %)  lanes 0.554, memory 1.510
      matrix-product sumchecks                     0.000 s ( 0.0 %)  tensor 0.000
      batching, and the openings                   0.900 s (18.7 %)  lanes 0.339, memory 0.560
   SP1's own part: 13.81 s (the smallest compressed proof and the verifier's gas at M12's rate; projected)
   the goal of 10,000 times is met if the prover reaches 1.91 % of the peak rates; 20,000 times, 0.93 %
      at 7.29 % (three times the share the serving run reached): 66 s for the tensor proof, 80 s with SP1's part, 3,010 times serving
      at 2.43 % (the share the serving run reached): 198 s for the tensor proof, 211 s with SP1's part, 7,987 times serving
      at 0.81 % (a third of it): 593 s for the tensor proof, 606 s with SP1's part, 22,919 times serving
-- Gemma 3 270M on one NVIDIA L40S: serving 0.039085 GPU-seconds a reply (measured, M12's third machine); 10,000 times that is 390.8 s
   at the peak rates: 7.66 s in all (tensor cores 0.001 s, integer lanes 3.05 s, memory 4.61 s; the integer lanes 40 % of it). No program reaches these rates: this is a floor
      the forward pass and its cells               0.251 s ( 3.3 %)  tensor 0.001, lanes 0.175, memory 0.075
      the commitment: encoding                     1.051 s (13.7 %)  lanes 0.239, memory 0.812
      the commitment: hashing                      0.251 s ( 3.3 %)  lanes 0.149, memory 0.102
      zero-checks                                  1.305 s (17.0 %)  lanes 1.051, memory 0.254
      lookup arguments                             3.410 s (44.5 %)  lanes 0.915, memory 2.495
      matrix-product sumchecks                     0.000 s ( 0.0 %)  tensor 0.000
      batching, and the openings                   1.392 s (18.2 %)  lanes 0.516, memory 0.876
   SP1's own part: 17.54 s (the smallest compressed proof and the verifier's gas at M12's rate; projected)
   the goal of 10,000 times is met if the prover reaches 2.05 % of the peak rates; 20,000 times, 1.00 %
      at 8.82 % (three times the share the serving run reached): 87 s for the tensor proof, 104 s with SP1's part, 2,672 times serving
      at 2.94 % (the share the serving run reached): 261 s for the tensor proof, 278 s with SP1's part, 7,118 times serving
      at 0.98 % (a third of it): 782 s for the tensor proof, 800 s with SP1's part, 20,457 times serving
-- GPT-2 124M on one NVIDIA H200: serving 0.010218 GPU-seconds a reply (asserted: the inference-proofs benchmark, release v1.0, 4 Dec 2026; not reproduced); 10,000 times that is 102.2 s
   at the peak rates: 3.17 s in all (tensor cores 0.000 s, integer lanes 2.65 s, memory 0.52 s; the integer lanes 84 % of it). No program reaches these rates: this is a floor
      the forward pass and its cells               0.162 s ( 5.1 %)  tensor 0.000, lanes 0.153, memory 0.008
      the commitment: encoding                     0.304 s ( 9.6 %)  lanes 0.210, memory 0.094
      the commitment: hashing                      0.156 s ( 4.9 %)  lanes 0.144, memory 0.012
      zero-checks                                  0.950 s (30.0 %)  lanes 0.920, memory 0.029
      lookup arguments                             1.030 s (32.5 %)  lanes 0.758, memory 0.272
      matrix-product sumchecks                     0.000 s ( 0.0 %)  tensor 0.000
      batching, and the openings                   0.565 s (17.9 %)  lanes 0.465, memory 0.101
   SP1's own part: 13.81 s (the smallest compressed proof and the verifier's gas at M12's rate; not measured on an H200, the L40S's figure is used; projected)
   the goal of 10,000 times is met if the prover reaches 3.58 % of the peak rates; 20,000 times, 1.66 %
      at 7.29 % (three times the share the serving run reached): 43 s for the tensor proof, 57 s with SP1's part, 5,601 times serving
      at 2.43 % (the share the serving run reached): 130 s for the tensor proof, 144 s with SP1's part, 14,102 times serving
      at 0.81 % (a third of it): 391 s for the tensor proof, 405 s with SP1's part, 39,604 times serving
   the field on the card (GPT-2 124M, the L40S, peak rates): KoalaBear with the same cells, 3.97 s against 4.80 s; it is the cheaper field only if it needs fewer than 1.21 times the cells; that it needs more is argued in docs/07-stage4-build-b.md, section 1, and not counted here
   the rate on the card: rate 1/4, 6.35 s against 4.80 s (1.32 x)
   the same counts by SP1's own measure of work, for one more reading (projected: if a cell and an identity of build B cost the prover what SP1's gas formula gives a cell and a constraint of its own tables, at the rate of M12's full request on its third machine; B's cells are of a field twice as wide, so this reads low, and it compares no two provers):
      GPT-2 124M: 64,045,193 PGU, 7.4 s
      Gemma 3 270M: 99,420,385 PGU, 11.3 s
   over 20,000 times serving on both cards even at its best: no (the three shares give from 2,672 to 39,604 times). The shares are assumptions, not bounds
   the stop rule of section 8, over 20,000 times serving on both cards at the serving run's share: not met (GPT-2 124M on the L40S 7,987 times; Gemma 3 270M on the L40S 7,118 times; GPT-2 124M on the H200 14,102 times), with one instance an argument, a tree over all its leaves, as section 3 counts the arguments
   the same with the slice's form, an instance for each lookup column of each domain, every side padded (projected): GPT-2 124M on the L40S SP1's part 21.42 s, 8,275 times; Gemma 3 270M on the L40S SP1's part 37.22 s, 7,622 times (its gas is 1.04 of D-024's line: over it); GPT-2 124M on the H200 SP1's part 21.42 s, 14,847 times
   the same with the slice's form with boxes, an instance for each lookup column of each box (projected): GPT-2 124M on the L40S SP1's part 43.74 s, 9,119 times (its gas is 1.22 of D-024's line: over it); Gemma 3 270M on the L40S SP1's part 54.21 s, 8,057 times (its gas is 1.54 of D-024's line: over it); GPT-2 124M on the H200 SP1's part 43.74 s, 17,031 times (its gas is 1.22 of D-024's line: over it)
== 6. the first slice, milestone M15: product 5 of one block of GPT-2 124M, to the output of GELU; predicted before it was built (derived from M14's units) and as built (measured)
   16 positions: 49,152 results of a product with inner dimension 768
      predicted: 917,824 cells = 2^19.81 in 1 column(s) of 2^20; 717,120 lookups; the verifier in the guest 20,053,071 PGU = 2.01 x 10^7, 2.31 s at M12's rate (projected); the proof 3,597,600 bytes
      as built: 1,016,053 cells in 1 column(s) of 2^20; 950,292 lookups and 147,489 rows of tables; the proof 3,466,520 bytes; the guest 27,308,469 PGU = 2.73 x 10^7 (measured, with the input rows SP1's report leaves out, derived), 1.36 times the prediction
      by stage, measured against predicted: the claim read and committed 9,685 against 1,256 (7.71); lookup arguments 831,652 against 217,122 (3.83); zero-checks 56,066 against 118,031 (0.48); matrix-product sumchecks 8,174 against 6,865 (1.19); batching sumchecks and evaluation claims 209,427 against 57,804 (3.62); openings 21,383,895 against 14,660,559 (1.46); the proof's input rows left out of SP1's report 4,809,570 against 4,991,435 (0.96)
   1,024 positions: 3,145,728 results of a product with inner dimension 768
      predicted: 42,225,664 cells = 2^25.33 in 3 column(s) of 2^24; 45,895,680 lookups; the verifier in the guest 23,482,969 PGU = 2.35 x 10^7, 2.70 s at M12's rate (projected); the proof 4,250,032 bytes
      as built: 55,735,333 cells in 4 column(s) of 2^24; 60,818,436 lookups and 147,489 rows of tables; the proof 4,100,680 bytes; the guest 31,859,556 PGU = 3.19 x 10^7 (measured, with the input rows SP1's report leaves out, derived), 1.36 times the prediction
      by stage, measured against predicted: the claim read and committed 9,685 against 1,256 (7.71); lookup arguments 1,140,029 against 355,891 (3.20); zero-checks 70,628 against 163,720 (0.43); matrix-product sumchecks 8,573 against 6,865 (1.25); batching sumchecks and evaluation claims 229,861 against 64,429 (3.57); openings 24,711,355 against 16,994,165 (1.45); the proof's input rows left out of SP1's report 5,689,425 against 5,896,641 (0.96)
== the figures docs/07-stage4-build-b.md quotes, 335: 3,168,441,344 | 3,506,852,864 | 5,996,412,928 | 3,262,477,312 | 5,242,660,864 | 5,482,921,984 | 6,721,748,992 | 5,389,571,072 | 5.43 x 10^7 | 6.25 s | 6.05 MB | 210 columns | 56.4 GB | 2.43 % | 7.4 s | 507,395 | 471,060 | 5,714,985 | 5,735,793 | 4,520,657 | 36,822 | 24,071,304 | 4,775,824 | 65,438 | 8,387,608 | 5.26 x 10^7 | 5.10 x 10^7 | 4.32 x 10^7 | 9.46 x 10^7 | 5.29 x 10^7 | 5.63 x 10^7 | 6.45 x 10^7 | 7.12 x 10^7 | 8.10 s | 7.07 MB | 327 columns | 87.8 GB | 2.94 % | 11.3 s | 760,780 | 2,023,009 | 9,160,730 | 9,832,787 | 6,648,209 | 38,694 | 27,544,146 | 5,337,685 | 9,802,947 | 6.99 x 10^7 | 6.60 x 10^7 | 5.86 x 10^7 | 1.38 x 10^8 | 6.71 x 10^7 | 7.15 x 10^7 | 8.74 x 10^7 | 4.80 s | 264.6 s | 13.81 s | 1.91 % | 0.93 % | 66 s | 3,010 times | 198 s | 7,987 times | 593 s | 22,919 times | 7.66 s | 390.8 s | 17.54 s | 2.05 % | 1.00 % | 87 s | 2,672 times | 261 s | 7,118 times | 782 s | 20,457 times | 3.17 s | 102.2 s | 3.58 % | 1.66 % | 43 s | 5,601 times | 130 s | 14,102 times | 391 s | 39,604 times | 917,824 | 717,120 | 2.01 x 10^7 | 1,016,053 | 1,097,781 | 3,466,520 | 2.73 x 10^7 | 1.36 times | 9,685 | 7.71 | 831,652 | 3.83 | 56,066 | 0.48 | 8,174 | 1.19 | 209,427 | 3.62 | 21,383,895 | 1.46 | 4,809,570 | 0.96 | 2.55 s | 3.65 s | 2.66 GB | 42,225,664 | 45,895,680 | 2.35 x 10^7 | 55,735,333 | 60,965,925 | 4,100,680 | 3.19 x 10^7 | 1,140,029 | 3.20 | 70,628 | 0.43 | 8,573 | 1.25 | 229,861 | 3.57 | 24,711,355 | 1.45 | 5,689,425 | 22.60 s | 3.72 s | 4.89 GB | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64 | 203 queries | 1.06 x 10^8 | 1.95 times | 2.8 times | 633,623 | 557,152 | 7,734,887 | 8,069,035 | 17,540,339 | 118,589 | 42,169,091 | 19,907,411 | 504,588 | 8,791,240 | 1.40 x 10^8 | 1.97 times | 2.1 times | 950,044 | 2,392,737 | 12,398,493 | 13,832,631 | 25,639,259 | 124,619 | 51,497,026 | 22,249,459 | 10,548,328 | 3.25 | 0.35 | 1.00 | 2.59 | 1.11 | 1.05 | 7.85 s | 776.7 | 624.1 | 1.24 | 1,112.7 | 944.0 | 1.18 | 2,163.9 | 1,583.8 | 1.37 | 2,576.6 | 1,903.7 | 1.35 | 2,908.7 | 2,244.9 | 1.30 | 3,417.3 | 2,634.8 | 127.1 | 97.5 | 55.2 | 34.3 | 1.61 | 242.6 | 68.6 | 3.54 | 1,340.3 | 249.8 | 5.37 | 1,388.3 | 554.2 | 2.51 | 28,980.5 | 26,127.5 | 122.2 | 148.3 | 0.82 | 33.26 | 29.87 | 42.21 | 3.00 | 12.00 | 5.27 | 5.45 | 8.00 | 2.18 | 0.15 | 9.48 | 0.45 | 54.71 | 0.01 | 0.08 | 0.50 | 13.45 | 2.01 | 2.00 | 20.00 | 2.6 to 3.7 s | 4,294,967,295 | 2.02 times the modulus | 16,777,216 | | 2 | 13 | 24 | | | 2 | 9 | 16 | | 6,917,529,025,493,598,208 | 75.0 % | 50.0 % | 786,432 | 7,864,320 | 320,864,256 | 1,572,864 | 132,120,576 | 66,060,288 | 6,297,600 | 1,360,281,600 | 56,623,104 | 188,743,680 | 3,145,728 | 679,477,248 | 1,024 | 4,325,376 | 393,216 | 6,684,672 | 25,731,584 | 257,315,840 | 2,097,152 | 29,360,128 | 1,048,576 | 58,720,256 | 7.0 GB | 124,663,284 | in 8 columns | 14 arguments | 62, so 4 pass | 25.8 GB | 236, so 1 pass | 5.5 times | 6.40 x 10^7 | 655,360 | 6,553,600 | 401,080,320 | 509,607,936 | 262,144 | 127,401,984 | 33,030,144 | 1,573,888 | 424,949,760 | 2,099,200 | 113,356,800 | 113,246,208 | 684,195,840 | 1,321,205,760 | 9,289,728 | 327,680 | 5,570,560 | 134,217,728 | 1,342,177,280 | 50,331,648 | 100,663,296 | 11.0 GB | 269,311,795 | in 17 columns | 24 arguments | 55, so 6 pass | 228, so 2 pass | 4.2 times | 9.94 x 10^7 | 42.9 % | 195,674,624 | 16.2 cells | 1.7 times the cells | 3.0 times M14's larger figure | 97.48 | 131,072 | 0.026460 | 2.86, 1.94, 0.001 s | 0.039085 | 4.61, 3.05, 0.001 s | 0.010218 | 0.52, 2.65, 0.000 s | 3.3 % | 14.0 % | 3.5 % | 17.4 % | 43.0 % | 0.0 % | 18.7 % | 5.6 times faster | 142 at 2,520 MHz | 91.6 x 10^12 | 45.8 x 10^12 | 22.9 x 10^12 | 11.4 x 10^12 | 132 at 1,980 MHz | 66.9 x 10^12 | 33.5 x 10^12 | 16.7 x 10^12 | 8.4 x 10^12 | 40 % | 84 % | 2,296 operations | 31.2 cycles | 0.47 cycles | 1.84 cycles | 49,152 | 3.97 s | 1.21 times the cells | 1.32 x | 24 values | 16 values

wall time of this script: 203 s

M15 EXIT TEST PASSED
```

## The prover's counts at other numbers of threads

Run on the same machine after the transcript above, at the same commit, on the two slice files the exit test had
written (`out/m15/slice-16.bin` and `out/m15/slice-1024.bin`). The command is that of the transcript's steps 4, with
the number of threads set and the `RESULT counts` lines hashed in place of printed:

```
$ for T in 16 1024; do for N in 1 3; do (cd crates/tensor && RAYON_NUM_THREADS=$N cargo run --release --locked \
    --features count,stand-in --example counts -- "../../out/m15/slice-$T.bin" 2>/dev/null) |
    grep '^RESULT counts' | shasum -a 256; done; done
T=16 threads=1 sha256_of_counts_lines=38fe02a0d424fe88fca75452d19b40fe24fc802c28fd6a24fd11fc8a77e7c333 wall=29s
T=16 threads=3 sha256_of_counts_lines=38fe02a0d424fe88fca75452d19b40fe24fc802c28fd6a24fd11fc8a77e7c333 wall=11s
T=1024 threads=1 sha256_of_counts_lines=c93b8dd2c41624213d5aa2e4a4ca61c6c98d438deef6e44af68230b76a1dff7e wall=111s
T=1024 threads=3 sha256_of_counts_lines=c93b8dd2c41624213d5aa2e4a4ca61c6c98d438deef6e44af68230b76a1dff7e wall=42s
```

The same lines of the transcript, which the exit test made with the machine's 14 threads:

```
$ grep '^RESULT counts T=16 ' research/runs/M15-review-rerun.md | shasum -a 256
38fe02a0d424fe88fca75452d19b40fe24fc802c28fd6a24fd11fc8a77e7c333  -
$ grep '^RESULT counts T=1024 ' research/runs/M15-review-rerun.md | shasum -a 256
c93b8dd2c41624213d5aa2e4a4ca61c6c98d438deef6e44af68230b76a1dff7e  -
```

The lines of the loop are written here as `T`, the threads, the SHA-256 and the wall time of the run. At each size
the three hashes are equal. The same hashes of the second record's lines are `edd67f92...` and `ff48d203...`: those
counts were made before the change.

## The two recorded programs, after the exit test

Run on the same machine after the transcript above, at the same commit, to show that neither recorded program
changed (`CLAUDE.md`, "The two guest programs"). `git diff origin/main` (at `a1142df`, which holds the second record)
over `crates/guest`, `crates/guest-gemma3`, `crates/model`, `crates/gemma3`, `crates/claim`, `crates/check`,
`crates/verifier`, `crates/verifier-gemma3`, `crates/sp1`, `programs`, the top-level `Cargo.toml` and `Cargo.lock`,
and also `crates/tensor/verify` and `crates/tensor-guest`, printed no line. Then the tests that hold both guest
programs to their `program.txt` (with `scripts/env.sh` sourced, for `protoc`; the output filtered to its test
lines):

```
(cd crates/sp1 && cargo test --release --test program --test gemma3)
test the_second_verifier_is_the_first_one_with_another_program_file ... ok
test the_second_program_is_another_program_with_its_own_file ... ok
test the_program_of_the_integer_gpt2_is_still_the_recorded_one ... ok
test the_inputs_say_which_program_runs ... ok
test the_second_guest_is_built_like_the_first ... ok
test each_guest_refuses_the_claims_and_files_of_the_other ... ok
test the_program_file_of_the_second_verifier_is_what_this_build_gives ... ok
test both_modes_equal_the_native_forward_pass_on_the_synthetic_models ... ok
test every_tamper_case_ends_as_expected_on_the_synthetic_models ... ok
test a_seeded_sample_of_changed_hints_stops_the_guest_at_the_check_of_its_place ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.75s
test the_guest_reaches_its_crates_through_links_inside_its_workspace ... ok
test the_guest_workspace_repeats_the_package_keys_of_the_top_level_workspace ... ok
test the_guest_program_names_its_sources_the_fixed_way ... ok
test the_program_line_names_the_program_this_crate_runs ... ok
test the_guest_program_holds_no_path_of_this_machine ... ok
test the_program_file_of_the_verifier_is_what_this_build_gives ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
```
