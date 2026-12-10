# Record of milestone M15: build B's first slice

**State, 7 Dec 2026: done, on the development machine; one stop rule met, its cause found.** Milestone M15 is item 12
of `plan/ROADMAP.md`, set by decision D-025 and defined by section 8 of `docs/07-stage4-build-b.md`. It builds the
first slice of build B: product 5 of block 0 of GPT-2 124M with its rounding, clamp and GELU, on 16 and 1,024
positions, proved on the laptop by this project's CPU prover and verified natively and as SP1's guest. Nothing was
rented and nothing was proved with SP1: 0 GPU-hours. SP1 is still the pinned crates `=6.10.0`. Neither recorded
program nor its key changed: the code is in `crates/tensor`, `crates/tensor-guest` and `crates/tensor-host`, three
workspaces of their own, and nothing under `crates/guest`, `crates/guest-gemma3`, `crates/model`, `crates/gemma3`,
`crates/claim` or `crates/check` changed (the last section).

**Note of 8 Dec 2026, after a review of this work** (`research/log.md`, the entry of that date). The headings, the
tables and the transcript below are as they were made on 7 Dec 2026. Six things in them are read differently now:

- **The full request's gas derived again**, 1.34 x 10^8 and 1.83 x 10^8 PGU, priced a lookup argument by its rounds,
  times what the slice's stage measured over that price. The slice's verifier pays for each instance of an argument
  at each layer, so those two figures are replaced. The gas depends on the form of a full request's lookup
  arguments, and in the two forms the slice's code gives it is over D-024's line for one model or both
  (`docs/07-stage4-build-b.md`, section 4; `docs/05-open-questions.md`, Q35). SP1's own part, the shares and the
  multiples of the estimate's table below follow that gas and are replaced with it (the note's section 7).
- **The multiples** are at the share of a card's peak rates that the serving run reached, which is an assumption
  (projected), and of one request proved alone, on 512 + 512 tokens.
- **The stop rule on units** is read on the units M14 measured. The multiply-add met it. M14 measured no fold: the
  fold's 3.54 is over a price the note had given it, and the rule is not read on it.
- **The leaf of a pair** was priced at three calls of Poseidon2, 222.4 PGU. Two elements of the extension are 12
  words, two calls, 148.3 PGU: the measured 122.2 PGU is 0.82 of it.
- **"Rows 5 and 6, the field's exactness":** those rows test that a relation holds over the integers and not only
  in the field. The range lookup refuses both, cases 7 and 8, with "lookup argument: the table of ranges does not
  balance" (transcript, step 5).
- **"Stop rule (section 8; the session's)":** the first four rules of that table are those of the note's section 8.
  The last two, a local run expected to take over 30 minutes and 10 working days without the exit test passing, were
  limits of the working session that built the milestone, not rules of the note.

The prover's count of additions in the extension depended on how its threads split the work. It no longer does: the
exit test's third run, [`M15-review-rerun.md`](M15-review-rerun.md), has the counts the estimate now takes.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure, and no parameter is claimed to give any level of security. A refused tamper case shows that this
change was refused, and nothing about changes that were not tried. The CPU prover's times predict no GPU. Gemma 3
270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
`scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by them. This milestone used no weights of
it: its figures below are counts of a proof not built.

Every number below is graded:
- **measured**, with its command in the transcript;
- **derived** by `model/m15_slice.py` or `model/stage4_b.py` from the RESULT lines of the transcript;
- **projected**: the full requests' gas and every time on a card;
- **asserted**: the cards' rates, from the sources `docs/07-stage4-build-b.md` cites.

## What was found

**The exit test passed** (`M15 EXIT TEST PASSED`, exit code 0, in 132 s). At both sizes the proof was made from the
integer model's own activations on this repository's prompt `long1024`, the outputs `u` equal what `crates/model`
computes, the verifier accepts the proof natively and in SP1's executor, and the guest's public values are `R` and
the root of the request's commitment. `R` computed from the weights file by `tensor root` is the `R` of both proofs
and of both runs of the guest.

| The slice | 16 positions | 1,024 positions | Grade |
|---|---|---|---|
| The data: `FC_K`; the activations' shifts; values past the clamp; values above GELU's table | 45; 6 to 8; none; one | 45; 6 to 8; none; one | measured |
| Cells of the request, as built | 1,016,053, one column of 2^20 | 55,735,333, four columns of 2^24 | measured |
| Lookups; rows of the tables | 950,292; 147,489 | 60,818,436; 147,489 | measured |
| The proof | 3,466,520 bytes | 4,100,680 bytes | measured |
| The CPU prover: a request, the witness and the proof | 2.56 s | 21.78 s | measured, 14 threads |
| `R` committed, once a model | 3.69 s | 3.67 s | measured |
| Peak resident memory; peak footprint, which counts compressed pages | 2.61 GB; 1.73 GB | 5.89 GB; 9.54 GB | measured (`/usr/bin/time -l`) |
| The verifier, natively | 0.078 s | 0.093 s | measured |
| The guest: prover gas in SP1's report | 22,460,589 PGU | 26,185,180 PGU | measured |
| The same with the proof's input rows that the report leaves out | 2.73 x 10^7 PGU | 3.19 x 10^7 PGU | derived |
| Against the prediction from M14's unit costs, 2.01 x 10^7 and 2.35 x 10^7 PGU | 1.36 times | 1.36 times | derived |

The machine is Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin
24.6.0), arm64. Its times are a first data point for a CPU and predict no card.

**The tamper cases.** The 14 rows of section 8 are 21 cases, made at 16 positions. Each was refused natively and in
the guest, with exit code 1, no public values, and the panic's file and message word for word (transcript, step 5).
Rows 5 and 6, the field's exactness, are cases 7 and 8. Three rows are refused by another check than the note had
written: row 3 (another `R`) by the lookup argument's first round, because `R` is in the transcript before any
challenge; rows 8 and 10 by the range lookups of the clamp's and the exception's cells. The note now says so.

**The units of the guest against M14's** (each the difference of two runs over its units; transcript, "The units of
the guest"; `model/m15_slice.py`, section 4):

| Unit | Measured, PGU | M14's unit, or the note's price from M14's units | Over |
|---|---|---|---|
| A sumcheck round of degree 2; 3 | 776.7; 1,112.7 | 624.1; 944.0 | 1.24; 1.18 |
| A sumcheck round of degree 5; 6 | 2,163.9; 2,576.6 | 1,583.8; 1,903.7, M14's degrees 2 and 3 continued in a straight line | 1.37; 1.35 |
| A Merkle path of depth 20; 24 | 2,908.7; 3,417.3 | 2,244.9; 2,634.8 | 1.30; 1.30 |
| A multiply-add, an element of the extension by one of the base field | 81.4 | 34.3 | **2.37** |
| A fold of a pair of the extension | 242.6 | 68.6, two multiply-adds | **3.54** |
| The leaf of a row of 1; 4; 256 elements | 1,347.1; 1,461.9; 42,687.9 | 249.8; 554.2; 26,127.5, its bytes at M14's cost of SHA-256 a byte and two calls of Poseidon2 | **5.39**; **2.64**; 1.63 |
| The leaf of a pair of the extension | 122.2 | 222.4 | 0.55 |

**One stop rule was met: a unit of the guest over twice M14's.** Section 8 names a round, a path and an element
folded; M14's unit of an element folded is its multiply-add. The multiply-add measured 2.37 times M14's and the fold
3.54 times the note's price. Why, found before going on:
- **The multiply-add.** M14's unit is an inner product that keeps a sum of 192 bits and reduces once at its end
  (`spike/m14/verify/src/field.rs`). The slice's verifier reduces each product. A choice of this build.
- **The fold.** M14 measured no fold; the note priced one at two multiply-adds. A fold of a pair, `(a + b + r y
  (a - b)) / 2` in the extension, is a product in the extension and a product by an element of the base field,
  about six reduced products. The note's price was wrong, and the note now says so.
- **The leaves of short rows**, over twice their price but not units the rule names: SHA-256 takes blocks of 64
  bytes, so a row of 1 or 4 elements costs a whole block, and the verifier hashes a row 8 bytes at a time.

What was done: the guest was not changed; the full request's gas was derived again with the measured units, which is
the next stop rule. Two cheaper forms, a wide sum for a row's combination and one update of SHA-256 for a whole row,
are left for the first recorded program of build B (`docs/05-open-questions.md`, Q34).

**The full request's gas, derived again** (projected; `model/stage4_b.py`, section 4): every item priced with the
slice's units, the openings counted as the slice's verifier makes them, then multiplied by what its stage of the
slice's guest measured over that price where above 1. GPT-2 124M 1.34 x 10^8 PGU and Gemma 3 270M 1.83 x 10^8, 2.45
and 2.57 times the figures from M14's units; 2.2 and 1.6 times under D-024's line of 3 x 10^8. That stop rule is not
met.

**The prover's counts replace `COST`** (measured at 1,024 positions; `model/m15_slice.py`, section 5, and
`model/stage4_b.py`, section 5):

| A unit of work | Assumed before (`COST`) | Counted by the CPU prover |
|---|---|---|
| A zero-check, a cell: multiplications in the extension | 16 | 33.26 |
| The lookup argument, a lookup: multiplications; additions in the extension | 43; 29 | 29.87; 42.21 |
| Calls of Poseidon2 a row of the codeword | 2 | 3.00 |
| Additions an element committed, before its encoding | 0 | 12.00 |
| The witness, a cell: multiplications in the extension | 0 | 5.27 |
| The batching, an element committed: multiplications in the extension | 0 | 5.45 |
| An opening, an element of a column: multiplications in the extension | 0 | 8.00 |

The commitments follow their structure: exactly h + 1 butterflies and h/2 additions an element committed, and
whole blocks of SHA-256 a row; within a few calls, three calls of Poseidon2 a row, two for its leaf and one for a
node of the tree (`model/m15_slice.py` holds each).

**The estimate of section 7, run again** with these counts and the integer lanes' rates of 7 Dec 2026 (projected; the
cards' rates asserted):

| | GPT-2 124M, L40S | Gemma 3 270M, L40S | GPT-2 124M, H200 |
|---|---|---|---|
| 10,000 times serving | 264.6 s | 390.8 s | 102.2 s |
| The tensor proof at the peak rates, a floor | 4.80 s | 7.66 s | 3.17 s |
| SP1's own part, derived again | 16.97 s | 22.43 s | 16.97 s, the L40S's |
| The share of the peak rates for 10,000 times; for 20,000 times | 1.94 %; 0.94 % | 2.08 %; 1.01 % | 3.72 %; 1.69 % |
| At the serving run's share | 8,107 times | 7,243 times | 14,411 times |
| At three times it; at a third of it | 3,130; 23,038 times | 2,797; 20,583 times | 5,911; 39,913 times |

At the serving run's share the estimate is under 20,000 times on both cards: that stop rule is not met. Before the
slice the same rows were 6,988, 6,273 and 10,759 times (the script at commit d5f13a7). At the L40S's peak rates the
lookup arguments are 43.0 % of the time.

## The stop rules

| Stop rule (section 8; the session's) | Found |
|---|---|
| Tamper case 5 or 6 accepted | Not met: rows 5 and 6 refused (cases 7 and 8) |
| A unit of the guest over twice M14's | **Met**: the multiply-add 2.37, the fold 3.54. The cause found (above) |
| The full request's verifier gas, derived again, over 3 x 10^8 PGU | Not met: 1.34 x 10^8 and 1.83 x 10^8 |
| The estimate over 20,000 times on both cards at the serving run's share | Not met: 8,107, 7,243 and 14,411 times |
| A local run expected to take over 30 minutes | None: the exit test took 132 s |
| 10 working days without the exit test passing | Not met: it passed the day M15 began, 7 Dec 2026 |

## What the exit test asks, and where it is shown

| Section 8 of the note | Where |
|---|---|
| 1. The proof from the real `FC_W` of block 0 and the integer model's activations, at 16 and 1,024 positions; the verifier natively; `u` equal to `crates/model`'s | transcript, "Step 1"; `u_equal=yes accepted=yes` |
| 2. The verifier as SP1's guest, exit code 0, public values `R` and `C` | "Step 2"; `equal_R_C=yes` |
| 3. Its prover gas item by item beside the prediction | "Step 2", stage after stage; `model/stage4_b.py`, section 6 |
| 4. The prover's own counts for one proof; `COST` replaced; the estimate run again | "Step 4"; `model/m15_slice.py`, section 5; `model/stage4_b.py`, section 5 |
| 5. The 14 tamper rows, each refused with exit code 1 and its message word for word | "Step 5"; `model/m15_slice.py`, section 6 |
| 6. A record, and the figures in `RESULTS.md` | this file; `RESULTS.md`, "Milestone M15" |
| `R` recomputed from the weights file (the note, section 5) | "R from the weights file" |
| The units of the guest, for the stop rule | "The units of the guest" |
| Both recorded programs untouched | the last section |

## What was not measured, and what is left open

- **No SP1 proof** of the guest's run: section 8 leaves it out. SP1's time for the gas is taken from M12's records.
- **No card.** The CPU prover's times are of the laptop. The counts are of operations, not of the bytes they move or
  the instructions a card takes for them (`BYTES` and `MIX` in `model/stage4_b.py` stay assumptions).
- **No full request.** The full requests' gas and times are projected from the slice. Their norms, softmax,
  embedding and arg-max were not built; how their zero-checks combine is Q36.
- **The slice's `id` and `R`** are a test program's. Those of the first recorded program of build B stay open
  (`specs/SPEC-0001-claim.md`, section 10).
- **The exceptions** of a real request: one product on one prompt needed one row (Q33).
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the command
  `tensor` of `crates/tensor-host/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m15_slice.py` reads them and refuses a record whose figures do not add up: a stage that is
  not the difference of its two runs, a unit that is not its runs' difference over its units, a tamper case not
  refused, a proof for another `R`.
- **The commit.** The run was made at commit `ea93341`, with the crates, the scripts and the exit test as committed
  (the transcript's `git status`). `crates/tensor-host`'s build reused the guest program built at 16:22:37 that day;
  the guest's sources were last changed before it, so the program is that of the commit, as `tensor program` prints
  it.

## Transcript

The whole output of `scripts/m15-exit-test.sh`, run once on the development machine in 132 s; it ended with exit code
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
ea93341
$ git status --porcelain -- crates/tensor crates/tensor-guest crates/tensor-host model/m15_slice.py model/stage4_b.py scripts/m15-exit-test.sh
(no line: these files are those of the commit)
$ sha256sum out/gpt2-int.bin
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin

## Build crates/tensor: the prover and the verifier, no SP1
$ (cd crates/tensor && cargo build --release --locked)
    Finished `release` profile [optimized] target(s) in 0.05s

## Tests of crates/tensor: the field, the transcript, the tables, the layout; a proof of synthetic data accepted and six changes to it refused; the slice file
$ (cd crates/tensor && cargo test --release --locked)
test poly::tests::the_table_and_the_folds_agree_with_the_definition ... ok
test ntt::tests::the_codeword_holds_the_multilinear_polynomial ... ok
test slice::tests::a_slice_file_reads_back_as_written ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test an_honest_proof_is_accepted_and_changes_to_it_are_refused ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.48s
test field::tests::seven_is_not_a_square_and_the_roots_have_their_order ... ok
test field::tests::extension_product_is_the_schoolbook_one ... ok
test layout::tests::segments_are_aligned_and_the_sizes_are_the_slices ... ok
test field::tests::inverses ... ok
test field::tests::signed_integers ... ok
test sponge::tests::a_second_challenge_permutes_again ... ok
test sponge::tests::a_path_leads_to_its_root ... ok
test tables::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
test sumcheck::tests::interpolation_is_evaluation ... ok
test field::tests::base_arithmetic_against_remainders ... ok
test tables::tests::the_range_table_in_short_form ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## Build crates/tensor-host, and the guest program crates/tensor-guest through its build.rs
$ (cd crates/tensor-host && cargo build --release --locked)
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-guest built at 2026-12-07 16:22:37
    Finished `release` profile [optimized] target(s) in 0.67s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of crates/tensor-host: the guest on a synthetic proof, accepted and refused; the units against the native computation
$ (cd crates/tensor-host && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_units_run_and_agree_with_the_native_computation ... ok
test the_guest_accepts_a_proof_and_refuses_changed_ones ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.30s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest program: a program of its own, with its own key
$ <repo>/crates/tensor-host/target/release/tensor program
RESULT program bytes=238696 sha256=72979b01319c97e088d4c458fd2b431b475de9113425ab786c8f8929c40862e2 vkey=0x002f2d2d686d14dd4a4391c5eade74e6093842f46acf13398046b6ec98709e5e

## R from the weights file: the file checked by crates/model, the slice's arrays laid out as the id says, committed
$ <repo>/crates/tensor-host/target/release/tensor root out/gpt2-int.bin
id: zkvm-inference build-b m15-slice v1: Goldilocks, rate 1/2, columns of at most 2^24, rows SHA-256, tree and transcript SP1 6.10.0 Poseidon2; R: FC_W[0] 4096x1024, GELU, FC_M[0] 4096, FC_B[0] 4096, FC_K[0]
RESULT root R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d H=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a id_sha256=3545199838fb7b919ed2ac96456eec67b36a437fbdc156b1273749a3d2fe47c8 elements=8388608 seconds=3.759

## Step 1 at 16 positions: the data from the integer model, the prover, the verifier natively
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 4 out/m15/slice-16.bin
RESULT data T=16 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=898738ecdabd2f6f0de0f720ea7cbc6ddddb24bfab08746e5813132752d59f2d u_checked=yes
$ <repo>/crates/tensor-host/target/release/tensor prove out/m15/slice-16.bin out/m15/proof-16.bin
RESULT phase T=16 phase="commitment of the request" seconds=0.470
RESULT phase T=16 phase="lookup argument" seconds=0.095
RESULT phase T=16 phase="zero-check" seconds=0.023
RESULT phase T=16 phase="matrix product" seconds=0.001
RESULT phase T=16 phase="batching" seconds=0.069
RESULT phase T=16 phase="opening of the request" seconds=0.241
RESULT phase T=16 phase="opening of R" seconds=1.642
RESULT prove T=16 threads=14 commit_R_s=3.691 witness_s=0.012 proof_s=2.544 request_s=2.556 verify_native_s=0.078 proof_bytes=3466520 peak_rss_MB=2614.8 peak_rss_after_R_MB=1354.9 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=986e451fb98c8662d8cd4e6381e486669f469e4f2f66df6b127cc72558772368
RESULT values T=16 flag_minus=0 flag_plus=0 branch_low=0 branch_table=49151 branch_high=1
        6.35 real        72.62 user         6.13 sys
          2614755328  maximum resident set size
          1727990040  peak memory footprint

## Step 2 at 16 positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor guest 30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d out/m15/proof-16.bin
RESULT guest stop=0 stage="read" exit=0 cycles=1346 gas=3516 gas_of_stage=3516 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT guest stop=1 stage="claim" exit=0 cycles=4019 gas=9681 gas_of_stage=6165 poseidon2=6 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=2 stage="lookup argument" exit=0 cycles=905436 gas=841334 gas_of_stage=831653 poseidon2=1361 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=3 stage="zero-check" exit=0 cycles=966269 gas=897399 gas_of_stage=56065 poseidon2=1463 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=4 stage="matrix product" exit=0 cycles=974869 gas=905574 gas_of_stage=8175 poseidon2=1494 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=5 stage="batching" exit=0 cycles=1193282 gas=1115001 gas_of_stage=209427 poseidon2=1625 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=6 stage="opening of the request" exit=0 cycles=9445812 gas=10584964 gas_of_stage=9469963 poseidon2=53089 sha_compress=411 public_values_bytes=0 wall_s=0.2
RESULT guest stop=7 stage="opening of R" exit=0 cycles=19738291 gas=22460589 gas_of_stage=11875625 poseidon2=119181 sha_compress=818 public_values_bytes=64 wall_s=0.5
RESULT guest public_values=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d986e451fb98c8662d8cd4e6381e486669f469e4f2f66df6b127cc72558772368 equal_R_C=yes

## Step 4 at 16 positions: the prover's own counts for one proof (a run of its own, with the feature count)
$ (cd crates/tensor && cargo run --release --locked --features count,stand-in --example counts -- out/m15/slice-16.bin)
RESULT counts T=16 phase="witness" base_mul=0 base_add=1900565 ext_mul=4587520 ext_base_mul=131072 ext_add=8257536 sha_bytes=0 sha_blocks=0 poseidon2=0 butterfly=0
RESULT counts T=16 phase="commitment of the request" base_mul=75 base_add=10485760 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=16777216 sha_blocks=2097152 poseidon2=6291461 butterfly=22020096
RESULT counts T=16 phase="commitment of the weights" base_mul=72 base_add=96468992 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=134217728 sha_blocks=16777216 poseidon2=50331647 butterfly=201326592
RESULT counts T=16 phase="lookup argument" base_mul=3 base_add=90235 ext_mul=32987734 ext_base_mul=156392 ext_add=46837604 sha_bytes=0 sha_blocks=0 poseidon2=1355 butterfly=0
RESULT counts T=16 phase="zero-check" base_mul=0 base_add=0 ext_mul=28975134 ext_base_mul=393291 ext_add=47667419 sha_bytes=0 sha_blocks=0 poseidon2=102 butterfly=0
RESULT counts T=16 phase="matrix product" base_mul=0 base_add=0 ext_mul=9256 ext_base_mul=2375680 ext_add=2393169 sha_bytes=0 sha_blocks=0 poseidon2=31 butterfly=0
RESULT counts T=16 phase="batching" base_mul=0 base_add=4718592 ext_mul=52179662 ext_base_mul=4718592 ext_add=127682676 sha_bytes=0 sha_blocks=0 poseidon2=131 butterfly=0
RESULT counts T=16 phase="opening of the request" base_mul=2108273 base_add=0 ext_mul=8388701 ext_base_mul=5242878 ext_add=24118188 sha_bytes=0 sha_blocks=0 poseidon2=3145808 butterfly=0
RESULT counts T=16 phase="opening of R" base_mul=16883792 base_add=0 ext_mul=67108972 ext_base_mul=41943038 ext_add=192942716 sha_bytes=0 sha_blocks=0 poseidon2=25165913 butterfly=0
RESULT counts T=16 phase="verification, natively" base_mul=13146 base_add=0 ext_mul=16145 ext_base_mul=10089 ext_add=35712 sha_bytes=6496 sha_blocks=812 poseidon2=119181 butterfly=0
RESULT sizes T=16 results=49152 macs=37748736 request_used=1016053 request_n=20 request_h=20 request_cols=1 weights_used=4218881 weights_n=23 weights_h=23 log_e=0 lookups=950292 table_rows=147489 proof_bytes=3466520

## Step 1 at 1024 positions: the data from the integer model, the prover, the verifier natively
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 10 out/m15/slice-1024.bin
RESULT data T=1024 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=fa1233dbb520dfcb0eb9da4e2b5630a45c87c6faff08d322a95e65019a02a2e2 u_checked=yes
$ <repo>/crates/tensor-host/target/release/tensor prove out/m15/slice-1024.bin out/m15/proof-1024.bin
RESULT phase T=1024 phase="commitment of the request" seconds=10.871
RESULT phase T=1024 phase="lookup argument" seconds=3.778
RESULT phase T=1024 phase="zero-check" seconds=1.043
RESULT phase T=1024 phase="matrix product" seconds=0.007
RESULT phase T=1024 phase="batching" seconds=0.498
RESULT phase T=1024 phase="opening of the request" seconds=3.411
RESULT phase T=1024 phase="opening of R" seconds=1.781
RESULT prove T=1024 threads=14 commit_R_s=3.671 witness_s=0.289 proof_s=21.493 request_s=21.782 verify_native_s=0.093 proof_bytes=4100680 peak_rss_MB=5893.4 peak_rss_after_R_MB=1393.8 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       25.64 real       237.26 user        48.07 sys
          5893406720  maximum resident set size
          9542344096  peak memory footprint

## Step 2 at 1024 positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor guest 30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d out/m15/proof-1024.bin
RESULT guest stop=0 stage="read" exit=0 cycles=1346 gas=3516 gas_of_stage=3516 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT guest stop=1 stage="claim" exit=0 cycles=4019 gas=9681 gas_of_stage=6165 poseidon2=6 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=2 stage="lookup argument" exit=0 cycles=1238752 gas=1149711 gas_of_stage=1140030 poseidon2=1957 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=3 stage="zero-check" exit=0 cycles=1315350 gas=1220338 gas_of_stage=70627 poseidon2=2089 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=4 stage="matrix product" exit=0 cycles=1324143 gas=1228912 gas_of_stage=8574 poseidon2=2120 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=5 stage="batching" exit=0 cycles=1561829 gas=1458772 gas_of_stage=229860 poseidon2=2269 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=6 stage="opening of the request" exit=0 cycles=12690462 gas=14309850 gas_of_stage=12851078 poseidon2=73643 sha_compress=411 public_values_bytes=0 wall_s=0.3
RESULT guest stop=7 stage="opening of R" exit=0 cycles=22982948 gas=26185180 gas_of_stage=11875330 poseidon2=139735 sha_compress=818 public_values_bytes=64 wall_s=0.5
RESULT guest public_values=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01 equal_R_C=yes

## Step 4 at 1024 positions: the prover's own counts for one proof (a run of its own, with the feature count)
$ (cd crates/tensor && cargo run --release --locked --features count,stand-in --example counts -- out/m15/slice-1024.bin)
RESULT counts T=1024 phase="witness" base_mul=0 base_add=121635845 ext_mul=293601280 ext_base_mul=8388608 ext_add=528482304 sha_bytes=0 sha_blocks=0 poseidon2=0 butterfly=0
RESULT counts T=1024 phase="commitment of the request" base_mul=284 base_add=805306368 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=1073741824 sha_blocks=33554432 poseidon2=100663301 butterfly=1677721600
RESULT counts T=1024 phase="commitment of the weights" base_mul=72 base_add=96468992 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=134217728 sha_blocks=16777216 poseidon2=50331647 butterfly=201326592
RESULT counts T=1024 phase="lookup argument" base_mul=3 base_add=612883 ext_mul=1820913344 ext_base_mul=4820912 ext_add=2573586902 sha_bytes=0 sha_blocks=0 poseidon2=1951 butterfly=0
RESULT counts T=1024 phase="zero-check" base_mul=0 base_add=0 ext_mul=1853902746 ext_base_mul=25165929 ext_add=3049422563 sha_bytes=0 sha_blocks=0 poseidon2=132 butterfly=0
RESULT counts T=1024 phase="matrix product" base_mul=0 base_add=0 ext_mul=10264 ext_base_mul=3407872 ext_add=3426369 sha_bytes=0 sha_blocks=0 poseidon2=31 butterfly=0
RESULT counts T=1024 phase="batching" base_mul=0 base_add=37748736 ext_mul=411409712 ext_base_mul=37748736 ext_add=1015409931 sha_bytes=0 sha_blocks=0 poseidon2=149 butterfly=0
RESULT counts T=1024 phase="opening of the request" base_mul=33779781 base_add=0 ext_mul=134217849 ext_base_mul=234881022 ext_add=536878597 sha_bytes=0 sha_blocks=0 poseidon2=50331740 butterfly=0
RESULT counts T=1024 phase="opening of R" base_mul=16883792 base_add=0 ext_mul=67108972 ext_base_mul=41943038 ext_add=192942659 sha_bytes=0 sha_blocks=0 poseidon2=25165913 butterfly=0
RESULT counts T=1024 phase="verification, natively" base_mul=14386 base_add=0 ext_mul=19179 ext_base_mul=12149 ext_add=42705 sha_bytes=16240 sha_blocks=812 poseidon2=139735 butterfly=0
RESULT sizes T=1024 results=3145728 macs=2415919104 request_used=55735333 request_n=26 request_h=24 request_cols=4 weights_used=4218881 weights_n=23 weights_h=23 log_e=0 lookups=60818436 table_rows=147489 proof_bytes=4100680

## Step 5: the tamper cases at 16 positions, natively and in the guest
$ <repo>/crates/tensor-host/target/release/tensor tamper out/m15/slice-16.bin
RESULT tamper case=1 row=1 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of the request: a round of its sumcheck does not sum to its claim" expected="opening of the request: a round of its sumcheck does not sum to its claim" native="opening of the request: a round of its sumcheck does not sum to its claim" gas=1105695 witness="" change="activation (t 0, j 0) moved by 1 after the request was committed"
RESULT tamper case=2 row=2 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of R: a round of its sumcheck does not sum to its claim" expected="opening of R: a round of its sumcheck does not sum to its claim" native="opening of R: a round of its sumcheck does not sum to its claim" gas=10574022 witness="" change="FC_W[0][0] moved by 1; the claim's R is the root of the true weights"
RESULT tamper case=3 row=2 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of R: a round of its sumcheck does not sum to its claim" expected="opening of R: a round of its sumcheck does not sum to its claim" native="opening of R: a round of its sumcheck does not sum to its claim" gas=10574913 witness="" change="FC_M[0] moved by 1; the claim's R is the root of the true weights"
RESULT tamper case=4 row=2 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of R: a round of its sumcheck does not sum to its claim" expected="opening of R: a round of its sumcheck does not sum to its claim" native="opening of R: a round of its sumcheck does not sum to its claim" gas=10574858 witness="" change="GELU entry used by element (t 0) moved by 1; the claim's R is the root of the true weights"
RESULT tamper case=5 row=3 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=80933 witness="" change="the claim's R is the root of weights with FC_W[0][0] moved by 1; the proof is honest"
RESULT tamper case=6 row=4 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table GELU does not balance" expected="lookup argument: the table GELU does not balance" native="lookup argument: the table GELU does not balance" gas=30100 witness="element (t 0, i 0) GELU: (8175, 18446744069414583785) is not a row of GELU" change="u of element (t 0, i 0) moved by 1"
RESULT tamper case=7 row=5 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29336 witness="element (t 0, i 0) C4: (16, 98303) is not a row of the table of ranges" change="element (t 0, i 0): the cells of Y*M + half + 2^63 + g"
RESULT tamper case=8 row=6 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29336 witness="element (t 0, i 0) LO: (5, 18446744069414584294) is not a row of the table of ranges" change="element (t 0, i 0): quotient + 1, remainder - 2^5 in the field"
RESULT tamper case=9 row=7 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29336 witness="element (t 0, i 0) LO: (5, 37) is not a row of the table of ranges" change="element (t 0, i 0): the low part of the split cell 37 with width 5"
RESULT tamper case=10 row=8 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29336 witness="exception row 2, cell 3: (15, 65535) is not a row of the table of ranges" change="element (t 0, i 0): clamp flag 1 on v = -17 inside the bounds, g = 2^24"
RESULT tamper case=11 row=8 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29336 witness="element (t 0, i 1612) E1: (16, 46871168) is not a row of the table of ranges; element (t 0, i 1612) D1: (16, 281474929774463) is not a row of the table of ranges; element (t 0, i 1612) O1: (16, 2999771150) is not a row of the table of ranges" change="constructed activations, element (t 0, i 1612): v = 3071732103737 past the clamp, flag 0, g = v"
RESULT tamper case=12 row=9 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29336 witness="exception row 1, cell 3: (15, 65535) is not a row of the table of ranges" change="a row -1 added to the table of exceptions, its count 0"
RESULT tamper case=13 row=10 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29336 witness="exception row 1, cell 3: (15, 65535) is not a row of the table of ranges" change="element (t 0, i 10): branch 1 and u = 64 g for g = 3264 in the table's range"
RESULT tamper case=14 row=11 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:164:9" message="lookup argument: the table of ranges does not balance" expected="lookup argument: the table of ranges does not balance" native="lookup argument: the table of ranges does not balance" gas=29336 witness="" change="the count of row 32 of the table of ranges moved by 1"
RESULT tamper case=15 row=12 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=854010 witness="" change="the last value of round 2 of the zero-check moved by 1"
RESULT tamper case=16 row=12 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:199:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=260342 witness="" change="a claimed numerator of layer 5 of the lookup argument moved by 1"
RESULT tamper case=17 row=13 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:303:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=1146310 witness="" change="the first element of the first row opened in the request moved by 1"
RESULT tamper case=18 row=13 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:303:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=10616688 witness="" change="a node of the first path of R's opening moved by 1"
RESULT tamper case=19 row=14 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:390:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=8913 witness="" change="a proof with 202 queries an opening"
RESULT tamper case=20 row=14 refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=22446537 witness="" change="the proof without its last 8 bytes"
RESULT tamper case=21 row=14 refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=22447008 witness="" change="one byte after the proof"
RESULT tamper made=21 refused=21

## The units of the guest: each a run without the measured thing and one with it
$ <repo>/crates/tensor-host/target/release/tensor units
RESULT unit kind=round degree=2 unit=round units=1000 exit=0/0 cycles_0=1408 gas_0=3520 cycles_n=793040 gas_n=780196 poseidon2_n=3000 sha_compress_n=1 cycles_per_unit=791.632 gas_per_unit=776.676
RESULT unit kind=round degree=3 unit=round units=1000 exit=0/0 cycles_0=1408 gas_0=3520 cycles_n=1159040 gas_n=1116206 poseidon2_n=3000 sha_compress_n=1 cycles_per_unit=1157.632 gas_per_unit=1112.686
RESULT unit kind=round degree=5 unit=round units=1000 exit=0/0 cycles_0=1408 gas_0=3520 cycles_n=2382040 gas_n=2167470 poseidon2_n=5000 sha_compress_n=1 cycles_per_unit=2380.632 gas_per_unit=2163.950
RESULT unit kind=round degree=6 unit=round units=1000 exit=0/0 cycles_0=1408 gas_0=3520 cycles_n=2850040 gas_n=2580098 poseidon2_n=6000 sha_compress_n=1 cycles_per_unit=2848.632 gas_per_unit=2576.578
RESULT unit kind=path depth=20 unit=path units=100 exit=0/0 cycles_0=1863 gas_0=4008 cycles_n=215991 gas_n=294881 poseidon2_n=2000 sha_compress_n=1 cycles_per_unit=2141.280 gas_per_unit=2908.730
RESULT unit kind=path depth=24 unit=path units=100 exit=0/0 cycles_0=1863 gas_0=4008 cycles_n=251839 gas_n=345737 poseidon2_n=2400 sha_compress_n=1 cycles_per_unit=2499.760 gas_per_unit=3417.290
RESULT unit kind=leaf-row columns=1 unit=leaf units=1000 exit=0/0 cycles_0=1418 gas_0=3568 cycles_n=929448 gas_n=1350637 poseidon2_n=2000 sha_compress_n=1001 cycles_per_unit=928.030 gas_per_unit=1347.069
RESULT unit kind=leaf-row columns=4 unit=leaf units=1000 exit=0/0 cycles_0=1418 gas_0=3568 cycles_n=1013448 gas_n=1465501 poseidon2_n=2000 sha_compress_n=1001 cycles_per_unit=1012.030 gas_per_unit=1461.933
RESULT unit kind=leaf-row columns=256 unit=leaf units=250 exit=0/0 cycles_0=1418 gas_0=3568 cycles_n=6546448 gas_n=10675534 poseidon2_n=500 sha_compress_n=8251 cycles_per_unit=26180.120 gas_per_unit=42687.864
RESULT unit kind=leaf-pair unit=leaf units=1000 exit=0/0 cycles_0=1417 gas_0=3537 cycles_n=75433 gas_n=125708 poseidon2_n=2000 sha_compress_n=1 cycles_per_unit=74.016 gas_per_unit=122.171
RESULT unit kind=fold unit=fold units=1000 exit=0/0 cycles_0=1408 gas_0=3520 cycles_n=234442 gas_n=246089 poseidon2_n=0 sha_compress_n=1 cycles_per_unit=233.034 gas_per_unit=242.569
RESULT unit kind=multiply-add unit=element units=65536 exit=0/0 cycles_0=1416 gas_0=3527 cycles_n=3933590 gas_n=5337356 poseidon2_n=0 sha_compress_n=1 cycles_per_unit=60.000 gas_per_unit=81.388

## Step 3 and step 6: the derived figures, from the RESULT lines above
$ python3 -I model/m15_slice.py <log of this run>
== 1. the run
   machine: Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64
   the guest program crates/tensor-guest: 238,696 bytes, SHA-256 72979b01319c97e088d4c458fd2b431b475de9113425ab786c8f8929c40862e2; its verifying key 0x002f2d2d686d14dd4a4391c5eade74e6093842f46acf13398046b6ec98709e5e
   R from the weights file (SHA-256 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a): 30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d, over 8,388,608 elements; the id's SHA-256 3545199838fb7b919ed2ac96456eec67b36a437fbdc156b1273749a3d2fe47c8; both proofs are for this R, and the guest's public values at both sizes are this R and the request's root C
== 2. the CPU prover (measured, on the machine above; it predicts no GPU)
   16 positions: a request 2.56 s (the witness 0.01 s, the proof 2.54 s); R committed once a model in 3.69 s; 14 threads; the proof 3,466,520 bytes, verified natively in 0.078 s
      peak memory: 2.61 GB resident (/usr/bin/time -l), 1.73 GB footprint (counts compressed pages); the process's peak after R's commitment, before the witness: 1.35 GB
      commitment of the request 0.470 s; lookup argument 0.095 s; zero-check 0.023 s; matrix product 0.001 s; batching 0.069 s; opening of the request 0.241 s; opening of R 1.642 s
      the data: shifts 6..8, FC_K 45; clamp flags 0 and 0; GELU's branches: below the table 0, in it 49,151, above it 1; exceptions: 2^0 rows
   1,024 positions: a request 21.78 s (the witness 0.29 s, the proof 21.49 s); R committed once a model in 3.67 s; 14 threads; the proof 4,100,680 bytes, verified natively in 0.093 s
      peak memory: 5.89 GB resident (/usr/bin/time -l), 9.54 GB footprint (counts compressed pages); the process's peak after R's commitment, before the witness: 1.39 GB
      commitment of the request 10.871 s; lookup argument 3.778 s; zero-check 1.043 s; matrix product 0.007 s; batching 0.498 s; opening of the request 3.411 s; opening of R 1.781 s
      the data: shifts 6..8, FC_K 45; clamp flags 0 and 0; GELU's branches: below the table 0, in it 3,145,727, above it 1; exceptions: 2^0 rows
== 3. the verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)
   16 positions: read 3,516; claim 6,165; lookup argument 831,653; zero-check 56,065; matrix product 8,175; batching 209,427; opening of the request 9,469,963; opening of R 11,875,625; in all 22,460,589 PGU reported, 19,738,291 cycles, 119,181 calls of Poseidon2
      with the input rows SP1's report leaves out (3,466,520 bytes at 1.387 PGU a byte, derived): 27,270,159 PGU = 2.73 x 10^7
   1,024 positions: read 3,516; claim 6,165; lookup argument 1,140,030; zero-check 70,627; matrix product 8,574; batching 229,860; opening of the request 12,851,078; opening of R 11,875,330; in all 26,185,180 PGU reported, 22,982,948 cycles, 139,735 calls of Poseidon2
      with the input rows SP1's report leaves out (4,100,680 bytes at 1.387 PGU a byte, derived): 31,874,605 PGU = 3.19 x 10^7
== 4. the units of the guest against M14's (measured; the stop rule of section 8)
   a sumcheck round of degree 2: 776.7 PGU against 624.1 (M14's unit): 1.24 x
   a sumcheck round of degree 3: 1,112.7 PGU against 944.0 (M14's unit): 1.18 x
   a sumcheck round of degree 5: 2,163.9 PGU against 1,583.8 (M14's degrees 2 and 3 continued in a straight line, as model/stage4_b.py did): 1.37 x
   a sumcheck round of degree 6: 2,576.6 PGU against 1,903.7 (the same): 1.35 x
   a Merkle path of depth 20: 2,908.7 PGU against 2,244.9 (M14's unit): 1.30 x
   a Merkle path of depth 24: 3,417.3 PGU against 2,634.8 (M14's unit): 1.30 x
   a level of a path: 127.1 PGU against 97.5 (M14's unit): 1.30 x
   a multiply-add, an element of the extension by one of the base field: 81.4 PGU against 34.3 (M14's unit: an inner product that reduces once at its end; this verifier reduces each product): 2.37 x OVER TWICE
   a fold of a pair of the extension, its two values read: 242.6 PGU against 68.6 (the price of a fold in model/stage4_b.py: two of M14's multiply-adds): 3.54 x OVER TWICE
   a leaf of a row of one element: 1,347.1 PGU against 249.8 (the price in model/stage4_b.py: its bytes at M14's SHA-256 a byte, two calls of Poseidon2): 5.39 x OVER TWICE
   a leaf of a row of four elements: 1,461.9 PGU against 554.2 (the same): 2.64 x OVER TWICE
   a leaf of a row of 256 elements: 42,687.9 PGU against 26,127.5 (the same): 1.63 x
   a leaf of a pair of the extension: 122.2 PGU against 222.4 (the price in model/stage4_b.py: its words absorbed by Poseidon2): 0.55 x
   a round of degree 5 (the zero-check): 2,163.9 PGU; a leaf: 322.0 PGU and 4.79 a byte of its row; the rest of a path: 365.9 PGU
   the stop rule, a unit over twice M14's: met, by a multiply-add, an element of the extension by one of the base field (2.37 x); a fold of a pair of the extension, its two values read (3.54 x). Over twice the price section 4 gave them, and not units the rule names: a leaf of a row of one element (5.39 x); a leaf of a row of four elements (2.64 x)
== 5. the prover's own counts for one proof (measured: the feature count, the stand-in permutation)
   16 positions: 1,016,053 cells of the request in 1 column(s) of 2^20; 950,292 lookups and 147,489 rows of tables; the weights 2^23
      witness                      base_add 1,900,565 ext_mul 4,587,520 ext_base_mul 131,072 ext_add 8,257,536
      commitment of the request    base_mul 75 base_add 10,485,760 sha_bytes 16,777,216 sha_blocks 2,097,152 poseidon2 6,291,461 butterfly 22,020,096
      commitment of the weights    base_mul 72 base_add 96,468,992 sha_bytes 134,217,728 sha_blocks 16,777,216 poseidon2 50,331,647 butterfly 201,326,592
      lookup argument              base_mul 3 base_add 90,235 ext_mul 32,987,734 ext_base_mul 156,392 ext_add 46,837,604 poseidon2 1,355
      zero-check                   ext_mul 28,975,134 ext_base_mul 393,291 ext_add 47,667,419 poseidon2 102
      matrix product               ext_mul 9,256 ext_base_mul 2,375,680 ext_add 2,393,169 poseidon2 31
      batching                     base_add 4,718,592 ext_mul 52,179,662 ext_base_mul 4,718,592 ext_add 127,682,676 poseidon2 131
      opening of the request       base_mul 2,108,273 ext_mul 8,388,701 ext_base_mul 5,242,878 ext_add 24,118,188 poseidon2 3,145,808
      opening of R                 base_mul 16,883,792 ext_mul 67,108,972 ext_base_mul 41,943,038 ext_add 192,942,716 poseidon2 25,165,913
      verification, natively       base_mul 13,146 ext_mul 16,145 ext_base_mul 10,089 ext_add 35,712 sha_bytes 6,496 sha_blocks 812 poseidon2 119,181
   1,024 positions: 55,735,333 cells of the request in 4 column(s) of 2^24; 60,818,436 lookups and 147,489 rows of tables; the weights 2^23
      witness                      base_add 121,635,845 ext_mul 293,601,280 ext_base_mul 8,388,608 ext_add 528,482,304
      commitment of the request    base_mul 284 base_add 805,306,368 sha_bytes 1,073,741,824 sha_blocks 33,554,432 poseidon2 100,663,301 butterfly 1,677,721,600
      commitment of the weights    base_mul 72 base_add 96,468,992 sha_bytes 134,217,728 sha_blocks 16,777,216 poseidon2 50,331,647 butterfly 201,326,592
      lookup argument              base_mul 3 base_add 612,883 ext_mul 1,820,913,344 ext_base_mul 4,820,912 ext_add 2,573,586,902 poseidon2 1,951
      zero-check                   ext_mul 1,853,902,746 ext_base_mul 25,165,929 ext_add 3,049,422,563 poseidon2 132
      matrix product               ext_mul 10,264 ext_base_mul 3,407,872 ext_add 3,426,369 poseidon2 31
      batching                     base_add 37,748,736 ext_mul 411,409,712 ext_base_mul 37,748,736 ext_add 1,015,409,931 poseidon2 149
      opening of the request       base_mul 33,779,781 ext_mul 134,217,849 ext_base_mul 234,881,022 ext_add 536,878,597 poseidon2 50,331,740
      opening of R                 base_mul 16,883,792 ext_mul 67,108,972 ext_base_mul 41,943,038 ext_add 192,942,659 poseidon2 25,165,913
      verification, natively       base_mul 14,386 ext_mul 19,179 ext_base_mul 12,149 ext_add 42,705 sha_bytes 16,240 sha_blocks 812 poseidon2 139,735
   the commitments' counts are those of their structure at both sizes and for R: h + 1 butterflies and h/2 additions an element committed, each row in whole blocks of SHA-256, 3 calls of Poseidon2 a row
   a unit of work, at 1,024 positions (derived; what model/stage4_b.py takes):
      the witness, a cell                                    base_add 2.182 ext_mul 5.268 ext_base_mul 0.151 ext_add 9.482
      the zero-check, a cell                                 ext_mul 33.263 ext_base_mul 0.452 ext_add 54.713
      the lookup argument, a leaf                            base_add 0.010 ext_mul 29.868 ext_base_mul 0.079 ext_add 42.214
      the matrix product, a weight or an activation          ext_mul 0.003 ext_base_mul 1.000 ext_add 1.005
      the batching, an element committed (both commitments)  base_add 0.500 ext_mul 5.449 ext_base_mul 0.500 ext_add 13.450
      an opening, an element committed                       ext_base_mul 3.000 ext_add 3.000
      an opening, an element of a column                     base_mul 2.012 ext_mul 8.000 ext_base_mul 2.000 ext_add 20.001 poseidon2 3.000
   the counts at 16 positions from those a unit at 1,024, over the counts measured (1 is exact; the cells' mix differs between sizes):
      witness                      base_add 1.167 ext_mul 1.167 ext_base_mul 1.167 ext_add 1.167
      zero-check                   ext_mul 1.166 ext_add 1.166
      lookup argument              ext_mul 0.994 ext_add 0.989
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
   19 (row 14) a proof with 202 queries an opening: verify/src/verifier.rs:390:5, "proof reader: the proof does not have the parameters' number of queries"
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
   why a quotient and a remainder are not enough: Goldilocks' modulus over 2^40 is 16,777,216.00, so a quotient moved by about 2^24 = 16,777,216 still satisfies x = q * 2^40 + rem in the field; a clamp to 2^24 does not see it. The cells below hold the whole of x + 2^63 instead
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
   813 rounds of matrix products, 751 of sums of squares, 3,002 of zero-checks, 6,076 of lookup arguments; 22,249 evaluation claims (377 on the weights); two openings, of 2^32 and 2^27 cells, 203 queries each
   matrix-product sumchecks 507,395; sums of squares of the normalisations 708,950; zero-checks 5,714,985; lookup arguments 5,735,793; evaluation claims 4,520,657; batching sumchecks 36,822; openings 24,071,304; the tokens in the embedding and the arg-max 4,775,824; the claim read and committed 65,438; the proof's input rows left out of SP1's report 8,409,985
   in all 54,547,153 PGU = 5.45 x 10^7; the proof 6.06 MB; under 3 x 10^8 PGU (B), 5.5 times under the line; M14's two figures were 8.70 x 10^6 and 1.83 x 10^7, so this is 3.0 times the larger
   at the rate of M12's full request on its third machine: 6.28 s (projected, if proving time follows prover gas)
   KoalaBear^4's unit costs on the same counts (not a design: the same cells are not exact there): 5.29 x 10^7 (0.97 x); under 3 x 10^8 PGU (B)
   leaves hashed with Poseidon2 instead of SHA-256: 5.12 x 10^7 (0.94 x); under 3 x 10^8 PGU (B)
   rate 1/4: 4.34 x 10^7 (0.80 x); under 3 x 10^8 PGU (B)
   columns of 2^21 cells: 9.49 x 10^7 (1.74 x); under 3 x 10^8 PGU (B)
   columns of 2^26 cells: 5.32 x 10^7 (0.98 x); under 3 x 10^8 PGU (B)
   every side padded, no boxes: 5.65 x 10^7 (1.04 x); under 3 x 10^8 PGU (B)
   twice the cells and lookups: 6.48 x 10^7 (1.19 x); under 3 x 10^8 PGU (B)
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
== 4, derived again from the slice's units (M15, measured): the openings as the slice's verifier makes them, every item priced with M15's units, then times what its stage of the slice's guest measured over that price where above 1 (derived; projected for a full request)
   the slice at 16 positions, by stage of its guest, measured against priced: the claim read and committed 9,681 against 1,256 (7.71); lookup arguments 831,653 against 255,918 (3.25); zero-checks 56,065 against 159,748 (0.35); matrix-product sumchecks 8,175 against 8,543 (0.96); batching sumchecks and evaluation claims 209,427 against 101,794 (2.06); openings 21,345,588 against 19,373,999 (1.10); the proof's input rows left out of SP1's report 4,809,570 against 4,583,174 (1.05)
   the slice at 1,024 positions, by stage of its guest, measured against priced: the claim read and committed 9,681 against 1,256 (7.71); lookup arguments 1,140,030 against 419,483 (2.72); zero-checks 70,627 against 221,586 (0.32); matrix-product sumchecks 8,574 against 8,543 (1.00); batching sumchecks and evaluation claims 229,860 against 113,290 (2.03); openings 24,726,408 against 22,390,434 (1.10); the proof's input rows left out of SP1's report 5,689,425 against 5,457,013 (1.04)
-- GPT-2 124M: 133,512,985 PGU = 1.34 x 10^8, 2.45 times section 4's 5.45 x 10^7; the proof 6.08 MB; under 3 x 10^8 PGU (B), 2.2 times under the line; 15.36 s at M12's rate (projected, if proving time follows prover gas)
      matrix-product sumchecks                           M14's units      507,395; M15's      631,438; times 1.00:      633,697
      sums of squares of the normalisations              M14's units      708,950; M15's      835,627; times 1.00:      838,617
      zero-checks                                        M14's units    5,714,985; M15's    7,734,887; times 1.00:    7,734,887
      lookup arguments                                   M14's units    5,735,793; M15's    6,760,680; times 3.25:   21,970,103
      evaluation claims                                  M14's units    4,520,657; M15's    9,596,216; times 2.06:   19,742,956
      batching sumchecks                                 M14's units       36,822; M15's       45,824; times 2.06:       94,277
      openings                                           M14's units   24,071,304; M15's   45,116,809; times 1.10:   49,823,806
      the tokens in the embedding and the arg-max        M14's units    4,775,824; M15's   11,334,387; times 2.06:   23,319,014
      the claim read and committed                       M14's units       65,438; M15's       65,438; times 7.71:      504,380
      the proof's input rows left out of SP1's report    M14's units    8,409,985; M15's    8,434,603; times 1.05:    8,851,249
-- Gemma 3 270M: 183,100,710 PGU = 1.83 x 10^8, 2.57 times section 4's 7.12 x 10^7; the proof 7.29 MB; under 3 x 10^8 PGU (B), 1.6 times under the line; 20.82 s at M12's rate (projected, if proving time follows prover gas)
      matrix-product sumchecks                           M14's units      760,780; M15's      946,768; times 1.00:      950,155
      sums of squares of the normalisations              M14's units    2,023,009; M15's    2,384,486; times 1.00:    2,393,017
      zero-checks                                        M14's units    9,160,730; M15's   12,398,493; times 1.00:   12,398,493
      lookup arguments                                   M14's units    9,832,787; M15's   11,589,737; times 3.25:   37,663,033
      evaluation claims                                  M14's units    6,648,209; M15's   13,976,860; times 2.06:   28,755,557
      batching sumchecks                                 M14's units       38,694; M15's       48,154; times 2.06:       99,070
      openings                                           M14's units   27,544,146; M15's   57,649,146; times 1.10:   63,663,631
      the tokens in the embedding and the arg-max        M14's units    5,337,685; M15's   12,667,844; times 2.06:   26,062,428
      the claim read and committed                       M14's units       65,438; M15's       65,438; times 7.71:      504,380
      the proof's input rows left out of SP1's report    M14's units    9,802,947; M15's   10,111,468; times 1.05:   10,610,946
   the stop rule of section 8 on the verifier's gas derived again (over 3 x 10^8 PGU): not met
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
   SP1's own part of a request of GPT-2 124M, the smallest compressed proof of M12's third machine (1.606 s, measured) and the verifier's gas at that machine's rate: with M14's two figures 2.6 to 3.7 s; with this design's counts 7.88 s; derived again from the slice's units 16.97 s (projected)
-- GPT-2 124M on one NVIDIA L40S: serving 0.026460 GPU-seconds a reply (measured, M12's third machine); 10,000 times that is 264.6 s
   at the peak rates: 4.80 s in all (tensor cores 0.001 s, integer lanes 1.94 s, memory 2.86 s; the integer lanes 40 % of it). No program reaches these rates: this is a floor
      the forward pass and its cells               0.159 s ( 3.3 %)  tensor 0.001, lanes 0.112, memory 0.046
      the commitment: encoding                     0.673 s (14.0 %)  lanes 0.154, memory 0.520
      the commitment: hashing                      0.170 s ( 3.5 %)  lanes 0.105, memory 0.065
      zero-checks                                  0.835 s (17.4 %)  lanes 0.672, memory 0.162
      lookup arguments                             2.064 s (43.0 %)  lanes 0.554, memory 1.510
      matrix-product sumchecks                     0.000 s ( 0.0 %)  tensor 0.000
      batching, and the openings                   0.900 s (18.7 %)  lanes 0.339, memory 0.560
   SP1's own part: 16.97 s (the smallest compressed proof and the verifier's gas at M12's rate; projected)
   the goal of 10,000 times is met if the prover reaches 1.94 % of the peak rates; 20,000 times, 0.94 %
      at 7.29 % (three times the share the serving run reached): 66 s for the tensor proof, 83 s with SP1's part, 3,130 times serving
      at 2.43 % (the share the serving run reached): 198 s for the tensor proof, 215 s with SP1's part, 8,107 times serving
      at 0.81 % (a third of it): 593 s for the tensor proof, 610 s with SP1's part, 23,038 times serving
-- Gemma 3 270M on one NVIDIA L40S: serving 0.039085 GPU-seconds a reply (measured, M12's third machine); 10,000 times that is 390.8 s
   at the peak rates: 7.66 s in all (tensor cores 0.001 s, integer lanes 3.05 s, memory 4.61 s; the integer lanes 40 % of it). No program reaches these rates: this is a floor
      the forward pass and its cells               0.251 s ( 3.3 %)  tensor 0.001, lanes 0.175, memory 0.075
      the commitment: encoding                     1.051 s (13.7 %)  lanes 0.239, memory 0.812
      the commitment: hashing                      0.251 s ( 3.3 %)  lanes 0.149, memory 0.102
      zero-checks                                  1.305 s (17.0 %)  lanes 1.051, memory 0.254
      lookup arguments                             3.410 s (44.5 %)  lanes 0.915, memory 2.495
      matrix-product sumchecks                     0.000 s ( 0.0 %)  tensor 0.000
      batching, and the openings                   1.392 s (18.2 %)  lanes 0.516, memory 0.876
   SP1's own part: 22.43 s (the smallest compressed proof and the verifier's gas at M12's rate; projected)
   the goal of 10,000 times is met if the prover reaches 2.08 % of the peak rates; 20,000 times, 1.01 %
      at 8.82 % (three times the share the serving run reached): 87 s for the tensor proof, 109 s with SP1's part, 2,797 times serving
      at 2.94 % (the share the serving run reached): 261 s for the tensor proof, 283 s with SP1's part, 7,243 times serving
      at 0.98 % (a third of it): 782 s for the tensor proof, 804 s with SP1's part, 20,583 times serving
-- GPT-2 124M on one NVIDIA H200: serving 0.010218 GPU-seconds a reply (asserted: the inference-proofs benchmark, release v1.0, 4 Dec 2026; not reproduced); 10,000 times that is 102.2 s
   at the peak rates: 3.17 s in all (tensor cores 0.000 s, integer lanes 2.65 s, memory 0.52 s; the integer lanes 84 % of it). No program reaches these rates: this is a floor
      the forward pass and its cells               0.162 s ( 5.1 %)  tensor 0.000, lanes 0.153, memory 0.008
      the commitment: encoding                     0.304 s ( 9.6 %)  lanes 0.210, memory 0.094
      the commitment: hashing                      0.156 s ( 4.9 %)  lanes 0.144, memory 0.012
      zero-checks                                  0.950 s (30.0 %)  lanes 0.920, memory 0.029
      lookup arguments                             1.030 s (32.5 %)  lanes 0.758, memory 0.272
      matrix-product sumchecks                     0.000 s ( 0.0 %)  tensor 0.000
      batching, and the openings                   0.565 s (17.9 %)  lanes 0.465, memory 0.101
   SP1's own part: 16.97 s (the smallest compressed proof and the verifier's gas at M12's rate; not measured on an H200, the L40S's figure is used; projected)
   the goal of 10,000 times is met if the prover reaches 3.72 % of the peak rates; 20,000 times, 1.69 %
      at 7.29 % (three times the share the serving run reached): 43 s for the tensor proof, 60 s with SP1's part, 5,911 times serving
      at 2.43 % (the share the serving run reached): 130 s for the tensor proof, 147 s with SP1's part, 14,411 times serving
      at 0.81 % (a third of it): 391 s for the tensor proof, 408 s with SP1's part, 39,913 times serving
   the field on the card (GPT-2 124M, the L40S, peak rates): KoalaBear with the same cells, 3.97 s against 4.80 s; it is the cheaper field only if it needs fewer than 1.21 times the cells; that it needs more is argued in docs/07-stage4-build-b.md, section 1, and not counted here
   the rate on the card: rate 1/4, 6.35 s against 4.80 s (1.32 x)
   the same counts by SP1's own measure of work, for one more reading (projected: if a cell and an identity of build B cost the prover what SP1's gas formula gives a cell and a constraint of its own tables, at the rate of M12's full request on its third machine; B's cells are of a field twice as wide, so this reads low, and it compares no two provers):
      GPT-2 124M: 64,045,193 PGU, 7.4 s
      Gemma 3 270M: 99,420,385 PGU, 11.3 s
   over 20,000 times serving on both cards even at its best: no (the three shares give from 2,797 to 39,913 times). The shares are assumptions, not bounds
   the stop rule of section 8, over 20,000 times serving on both cards at the serving run's share: not met (GPT-2 124M on the L40S 8,107 times; Gemma 3 270M on the L40S 7,243 times; GPT-2 124M on the H200 14,411 times)
== 6. the first slice, milestone M15: product 5 of one block of GPT-2 124M, to the output of GELU; predicted before it was built (derived from M14's units) and as built (measured)
   16 positions: 49,152 results of a product with inner dimension 768
      predicted: 917,824 cells = 2^19.81 in 1 column(s) of 2^20; 717,120 lookups; the verifier in the guest 20,053,071 PGU = 2.01 x 10^7, 2.31 s at M12's rate (projected); the proof 3,597,600 bytes
      as built: 1,016,053 cells in 1 column(s) of 2^20; 950,292 lookups and 147,489 rows of tables; the proof 3,466,520 bytes; the guest 27,270,159 PGU = 2.73 x 10^7 (measured, with the input rows SP1's report leaves out, derived), 1.36 times the prediction
      by stage, measured against predicted: the claim read and committed 9,681 against 1,256 (7.71); lookup arguments 831,653 against 217,122 (3.83); zero-checks 56,065 against 118,031 (0.48); matrix-product sumchecks 8,175 against 6,865 (1.19); batching sumchecks and evaluation claims 209,427 against 57,804 (3.62); openings 21,345,588 against 14,660,559 (1.46); the proof's input rows left out of SP1's report 4,809,570 against 4,991,435 (0.96)
   1,024 positions: 3,145,728 results of a product with inner dimension 768
      predicted: 42,225,664 cells = 2^25.33 in 3 column(s) of 2^24; 45,895,680 lookups; the verifier in the guest 23,482,969 PGU = 2.35 x 10^7, 2.70 s at M12's rate (projected); the proof 4,250,032 bytes
      as built: 55,735,333 cells in 4 column(s) of 2^24; 60,818,436 lookups and 147,489 rows of tables; the proof 4,100,680 bytes; the guest 31,874,605 PGU = 3.19 x 10^7 (measured, with the input rows SP1's report leaves out, derived), 1.36 times the prediction
      by stage, measured against predicted: the claim read and committed 9,681 against 1,256 (7.71); lookup arguments 1,140,030 against 355,891 (3.20); zero-checks 70,627 against 163,720 (0.43); matrix-product sumchecks 8,574 against 6,865 (1.25); batching sumchecks and evaluation claims 229,860 against 64,429 (3.57); openings 24,726,408 against 16,994,165 (1.45); the proof's input rows left out of SP1's report 5,689,425 against 5,896,641 (0.96)
== the figures docs/07-stage4-build-b.md quotes, 336: 3,168,441,344 | 3,506,852,864 | 5,996,412,928 | 3,262,477,312 | 5,242,660,864 | 5,482,921,984 | 6,721,748,992 | 5,389,571,072 | 5.45 x 10^7 | 6.28 s | 6.06 MB | 210 columns | 56.4 GB | 2.43 % | 7.4 s | 507,395 | 708,950 | 5,714,985 | 5,735,793 | 4,520,657 | 36,822 | 24,071,304 | 4,775,824 | 65,438 | 8,409,985 | 5.29 x 10^7 | 5.12 x 10^7 | 4.34 x 10^7 | 9.49 x 10^7 | 5.32 x 10^7 | 5.65 x 10^7 | 6.48 x 10^7 | 7.12 x 10^7 | 8.10 s | 7.07 MB | 327 columns | 87.8 GB | 2.94 % | 11.3 s | 760,780 | 2,023,009 | 9,160,730 | 9,832,787 | 6,648,209 | 38,694 | 27,544,146 | 5,337,685 | 9,802,947 | 6.99 x 10^7 | 6.60 x 10^7 | 5.86 x 10^7 | 1.38 x 10^8 | 6.71 x 10^7 | 7.15 x 10^7 | 8.74 x 10^7 | 4.80 s | 264.6 s | 16.97 s | 1.94 % | 0.94 % | 66 s | 3,130 times | 198 s | 8,107 times | 593 s | 23,038 times | 7.66 s | 390.8 s | 22.43 s | 2.08 % | 1.01 % | 87 s | 2,797 times | 261 s | 7,243 times | 782 s | 20,583 times | 3.17 s | 102.2 s | 3.72 % | 1.69 % | 43 s | 5,911 times | 130 s | 14,411 times | 391 s | 39,913 times | 917,824 | 717,120 | 2.01 x 10^7 | 1,016,053 | 1,097,781 | 3,466,520 | 2.73 x 10^7 | 1.36 times | 9,681 | 7.71 | 831,653 | 3.83 | 56,065 | 0.48 | 8,175 | 1.19 | 209,427 | 3.62 | 21,345,588 | 1.46 | 4,809,570 | 0.96 | 2.56 s | 3.69 s | 2.61 GB | 42,225,664 | 45,895,680 | 2.35 x 10^7 | 55,735,333 | 60,965,925 | 4,100,680 | 3.19 x 10^7 | 1,140,030 | 3.20 | 70,627 | 0.43 | 8,574 | 1.25 | 229,860 | 3.57 | 24,726,408 | 1.45 | 5,689,425 | 21.78 s | 3.67 s | 5.89 GB | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64 | 203 queries | 1.34 x 10^8 | 2.45 times | 2.2 times | 633,697 | 838,617 | 7,734,887 | 21,970,103 | 19,742,956 | 94,277 | 49,823,806 | 23,319,014 | 504,380 | 8,851,249 | 1.83 x 10^8 | 2.57 times | 1.6 times | 950,155 | 2,393,017 | 12,398,493 | 37,663,033 | 28,755,557 | 99,070 | 63,663,631 | 26,062,428 | 10,610,946 | 3.25 | 0.35 | 1.00 | 2.06 | 1.10 | 1.05 | 7.88 s | 776.7 | 624.1 | 1.24 | 1,112.7 | 944.0 | 1.18 | 2,163.9 | 1,583.8 | 1.37 | 2,576.6 | 1,903.7 | 1.35 | 2,908.7 | 2,244.9 | 1.30 | 3,417.3 | 2,634.8 | 127.1 | 97.5 | 81.4 | 34.3 | 2.37 | 242.6 | 68.6 | 3.54 | 1,347.1 | 249.8 | 5.39 | 1,461.9 | 554.2 | 2.64 | 42,687.9 | 26,127.5 | 1.63 | 122.2 | 222.4 | 0.55 | 33.26 | 29.87 | 42.21 | 3.00 | 12.00 | 5.27 | 5.45 | 8.00 | 2.18 | 0.15 | 9.48 | 0.45 | 54.71 | 0.01 | 0.08 | 0.50 | 13.45 | 2.01 | 2.00 | 20.00 | 2.6 to 3.7 s | 4,294,967,295 | 2.02 times the modulus | 16,777,216 | | 2 | 13 | 24 | | | 2 | 9 | 16 | | 6,917,529,025,493,598,208 | 75.0 % | 50.0 % | 786,432 | 7,864,320 | 320,864,256 | 1,572,864 | 132,120,576 | 66,060,288 | 6,297,600 | 1,360,281,600 | 56,623,104 | 188,743,680 | 3,145,728 | 679,477,248 | 1,024 | 4,325,376 | 393,216 | 6,684,672 | 25,731,584 | 257,315,840 | 2,097,152 | 29,360,128 | 1,048,576 | 58,720,256 | 7.0 GB | 124,663,284 | in 8 columns | 14 arguments | 62, so 4 pass | 25.8 GB | 236, so 1 pass | 5.5 times | 6.40 x 10^7 | 655,360 | 6,553,600 | 401,080,320 | 509,607,936 | 262,144 | 127,401,984 | 33,030,144 | 1,573,888 | 424,949,760 | 2,099,200 | 113,356,800 | 113,246,208 | 684,195,840 | 1,321,205,760 | 9,289,728 | 327,680 | 5,570,560 | 134,217,728 | 1,342,177,280 | 50,331,648 | 100,663,296 | 11.0 GB | 269,311,795 | in 17 columns | 24 arguments | 55, so 6 pass | 228, so 2 pass | 4.2 times | 9.94 x 10^7 | 42.9 % | 195,674,624 | 16.2 cells | 1.7 times the cells | 3.0 times M14's larger figure | 97.48 | 131,072 | 0.026460 | 2.86, 1.94, 0.001 s | 0.039085 | 4.61, 3.05, 0.001 s | 0.010218 | 0.52, 2.65, 0.000 s | 3.3 % | 14.0 % | 3.5 % | 17.4 % | 43.0 % | 0.0 % | 18.7 % | 5.6 times faster | 142 at 2,520 MHz | 91.6 x 10^12 | 45.8 x 10^12 | 22.9 x 10^12 | 11.4 x 10^12 | 132 at 1,980 MHz | 66.9 x 10^12 | 33.5 x 10^12 | 16.7 x 10^12 | 8.4 x 10^12 | 40 % | 84 % | 2,296 operations | 31.2 cycles | 0.47 cycles | 1.84 cycles | 49,152 | 3.97 s | 1.21 times the cells | 1.32 x | 24 values | 16 values

wall time of this script: 132 s

M15 EXIT TEST PASSED
```

## The two recorded programs, after the exit test

Run on the same machine after the transcript above, at the same commit, to show that neither recorded program
changed (`CLAUDE.md`, "The two guest programs"). `git diff main` over `crates/guest`, `crates/guest-gemma3`,
`crates/model`, `crates/gemma3`, `crates/claim`, `crates/check`, `crates/verifier`, `crates/verifier-gemma3`,
`crates/sp1`, `programs` and the top-level `Cargo.toml` and `Cargo.lock` printed no line. Then the tests that hold
both guest programs to their `program.txt` (with `scripts/env.sh` sourced, for `protoc`; the output filtered to its
test lines):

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
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.79s
test the_guest_reaches_its_crates_through_links_inside_its_workspace ... ok
test the_guest_workspace_repeats_the_package_keys_of_the_top_level_workspace ... ok
test the_guest_program_names_its_sources_the_fixed_way ... ok
test the_program_line_names_the_program_this_crate_runs ... ok
test the_guest_program_holds_no_path_of_this_machine ... ok
test the_program_file_of_the_verifier_is_what_this_build_gives ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
```
