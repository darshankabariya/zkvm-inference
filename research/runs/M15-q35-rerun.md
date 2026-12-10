# Record of milestone M15, run a fourth time: the lookup argument as one tree (Q35)

**State, 8 Dec 2026: done, on the development machine.** This is the exit test of milestone M15
([`M15-exit-test.md`](M15-exit-test.md)), run a fourth time. The second run is [`M15-q34-rerun.md`](M15-q34-rerun.md),
after the two cheaper forms of the slice's verifier (Q34); the third is [`M15-review-rerun.md`](M15-review-rerun.md),
after the prover's sums stopped depending on its threads. This run follows Q35
([`docs/05-open-questions.md`](../../docs/05-open-questions.md)): can the lookup argument's instances be fewer, or
combined earlier? The slice's verifier and prover changed in two ways.

- **One tree.** The lookup argument is one tree of fractions over every lookup and every row of the four tables,
  where it was 25 trees, one an instance. The 25 sets of leaves are segments of one vector, of 2^21 leaves at 16
  positions and 2^26 at 1,024, laid out as a commitment's segments are: longest first, each at a place that is a
  multiple of its length (`lookup_layout`, `crates/tensor/verify/src/layout.rs`). The leaves left over have
  numerator 0 and denominator 1, and add nothing to the sum. A lookup into a table and a row of that table carry
  the table's tag: the table's number times a challenge ε, drawn after γ and δ, is taken from the denominator (the
  table of ranges has the number 0). Without the tags, a tuple of one table could stand in another, and a lookup into
  one table could be paid by a row of the other. The verifier reads the root, requires its denominator to be other
  than 0 and its numerator to be 0 (the lookups and the tables balance), checks one sumcheck a layer, and at the
  leaves requires the sum over the segments of each segment's value times the factor of its place, plus the share
  of the leaves left over, to be what the last layer left. Domain `U`'s segments are read without their tags, so
  the zero-check takes them as before.
- **The batching shares its high variables.** A claim on a segment is weighed by the equality polynomial at its
  point, a product over the segment's own variables and over the high variables that name its place. The verifier
  now computes the factors over the high variables once for all segments, in the order of their places, each from
  the one before it (`eq_high`, `crates/tensor/verify/src/tables.rs`).

The proof's format has version 2; a proof of another version is refused (`crates/tensor/prove/tests/checks.rs`). The
verifier and the guest changed, so the slice's guest is a new program with its own key (the transcript, "The guest
program"): a test program, never a recorded one. Nothing was rented and nothing was proved with SP1: 0 GPU-hours.
SP1 is still the pinned crates `=6.10.0`. Neither recorded program nor its key changed (the last section).

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest, a check or
the tags are sound or secure, and no parameter is claimed to give any level of security. A refused tamper case shows
that this change was refused, and nothing about changes that were not tried. The CPU prover's times predict no GPU.
Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
`scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by them. This run used no weights of it:
its figures below are counts of a proof not built.

Every number below is graded:
- **measured**, with its command in the transcript or in the section after it;
- **derived** by `model/m15_slice.py` or `model/stage4_b.py` from the RESULT lines of this transcript and of the
  records before it;
- **projected**: the full requests' gas and every time on a card;
- **asserted**: the cards' rates, from the sources `docs/07-stage4-build-b.md` cites.

## What was found

**The exit test passed** (`M15 EXIT TEST PASSED`, exit code 0, in 193 s). At both sizes the proof is made from the
integer model's own activations, `u` equals what `crates/model` computes, and the verifier accepts the proof natively
and in SP1's executor, with `R` and the request's root as the guest's public values: the values of the three records
before (`model/m15_slice.py`, `after_q35`, refuses this record otherwise). The 21 tamper cases were refused, each with
exit code 1, no public values, and the file and message that its case expects (below).

**The guest's lookup stage** (measured: SP1's executor with gas estimation on), and what the scripts predicted for one
tree:

| The slice's lookup stage | 16 positions | 1,024 positions |
|---|---|---|
| After Q34: 25 instances (`M15-q34-rerun.md`) | 831,652 PGU | 1,140,029 PGU |
| After Q35: one tree (measured) | 443,351 PGU, 0.53 times | 604,668 PGU, 0.53 times |
| One tree, predicted by the line of the 25 instances (derived) | 375,520 PGU | 513,413 PGU |
| Measured over predicted | 1.18 | 1.18 |

The prediction priced the tree's layers as the line of the 25 instances prices an instance-layer, at 1,987 PGU, with
100,129 PGU fixed (`model/stage4_b.py`, `lookup_fit`; the note, section 4). That line spread over the instances'
layers the work that each layer does once: its two challenges, and the equality polynomial of its point, one factor
a round. In one tree each layer has one instance, and that work is the layer's own. As a line in its layers, the
tree's stage is 6,646 PGU a layer and 69,882 PGU fixed (derived: two sizes, two unknowns). The stage's calls of
Poseidon2 fit the count: three a round and three a layer, and 60 and 65 more at the two sizes. `model/stage4_b.py`
now prices a full request's lookup arguments in the form of one instance an argument with this line, and the 25
instances' line prices only the slice's two earlier forms (the note, section 4).

**The batching** (measured), the weaker half of Q35: 172,276 PGU at 16 positions and 189,522 at 1,024, where the
record after Q34 has 209,427 and 229,861 (0.82 times at both sizes).

**The guest in all** (derived from the measured gas, with the input rows SP1's report leaves out at 1.387 PGU a byte):
26,846,020 PGU at 16 positions and 31,239,373 at 1,024, 0.983 and 0.981 times the record after Q34. The openings are
most of it, as before.

**The proof** (measured): 3,453,592 bytes at 16 positions and 4,082,824 at 1,024, 12,928 and 17,856 bytes fewer than
after Q34: one root where there were 25, and four values a layer where each instance had four.

**The prover's counts** (measured, the feature `count`; steps 4 of the transcript) are those of the run after the
review in every phase but the lookup argument, and the native verification, which is the verifier's work; the
commitment of the request makes one more call of Poseidon2, for the challenge ε (`model/m15_slice.py`, `after_q35`,
refuses this record otherwise). In the lookup argument:

| The lookup argument at 1,024 positions | After the review: 25 instances | After Q35: one tree | Ratio |
|---|---|---|---|
| Leaves | 60,965,925 | 67,108,864 (2^26) | 1.10 |
| Products in the extension | 1,820,913,344 | 2,364,266,023 | 1.30 |
| Additions in the extension | 2,573,501,474 | 3,505,463,427 | 1.36 |
| Calls of Poseidon2 | 1,951 | 1,118 | 0.57 |

The prover does the work of the leaves left over, which it could skip: a subtree of them is (0, 1) at every layer.
At 16 positions they are nearly half the tree (2^21 leaves for 1,097,781), and the products in the extension are 2.18
times those of the 25 instances. Per leaf of the tree the products are 1.18 times at 1,024 positions: each layer's
table of the equality polynomial now spans the whole layer, where the instances, of at most 2^22 leaves each, shared
one of their own size. `model/stage4_b.py` takes the prover's counts a unit from this run, the tree's, in its
estimate of a card's time (the note, sections 5 and 7).

**The times and the memory** (measured, one run each, on the same machine; the CPU prover's times move from run to
run, and say nothing of a card). At 1,024 positions the lookup argument took 3.083 s and the proof 20.40 s, where
the run after the review took 3.857 s and 22.31 s. The process's footprint peaked at 9.92 GB, where that run's
peaked at 9.53 GB; the resident peak moves from run to run on this machine (7.11, 4.89 and 7.08 GB in the last
three runs).

**The tamper cases** (measured, step 5): each of the 21 was refused natively and in SP1's executor, with exit code 1
and no public values. The nine that change a lookup or a table's count (rows 4 to 11 of M15's table, cases 6 to 14)
are now refused at the tree's root with "lookup argument: the lookups and the tables do not balance", where each named
its table ("the table GELU does not balance", "the table of ranges does not balance"): with one root, the verifier no
longer says which table. The others are refused with the messages of the records before; the lines of
`crates/tensor/verify/src/verifier.rs` that they name moved with the code.

## What was not measured, and what is left open

- **No SP1 proof, no card, no full request**, as in the records before.
- **A lookup paid by a row of another table**: what the tags are for. No tamper case tried it; nothing here says
  that the tags stop it.
- **The leaves left over.** The prover computes them; a prover that skips their subtrees, or a layout of the
  arguments that fills each power of two, would do less work. Neither was built.
- **A full request's segments.** Its trees, in the form of one instance an argument, hold a segment for each lookup
  column of each box: 6,766 for GPT-2 124M and 8,471 for Gemma 3 270M (derived), where the slice's tree holds 25.
  `model/stage4_b.py` prices each segment beyond 25 an argument at three of M15's folds (`SEGMENT_FOLDS`): an
  assumption, which a full request's verifier will measure.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the command
  `tensor` of `crates/tensor-host/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m15_slice.py` reads them and refuses a record whose figures do not add up, as for the
  records before. `model/stage4_b.py` reads four records together: M15's for the slice as built; the record after Q34
  for the line of the 25 instances; the record after the review, held to the two before it; and this one, held to
  the three before it, for the verifier's units and stages and the prover's counts.
- **The transcript's last step** is the output of `model/m15_slice.py` and `model/stage4_b.py` on this run alone, as
  those scripts were at the commit of the run. Both changed after it, in the same change to the repository.
  `model/m15_slice.py` holds this record to the run after the review with one more call of Poseidon2 in the
  commitment of the request, for the challenge that tags the tables (`Q35_CHALLENGES`); its output on this run alone
  is as it was. `model/stage4_b.py` prices the segments of a full request's trees, takes the prover's counts from this
  run, and its `--check` holds the documents' new sentences. Quote the figures the scripts print now, not those of
  that step.
- **The commit.** The run was made at commit `1bc3644`, with the crates, the scripts and the exit test as committed
  (the transcript's `git status`). The guest program was built from that commit's code (`crates/tensor-host`'s build
  names the build of 8 Dec 2026, 04:43:23), and `tensor program` prints its SHA-256 and key.

## Transcript

The whole output of `scripts/m15-exit-test.sh`, run once on the development machine in 193 s; it ended with exit code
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
1bc3644
$ git status --porcelain -- crates/tensor crates/tensor-guest crates/tensor-host model/m15_slice.py model/stage4_b.py scripts/m15-exit-test.sh
(no line: these files are those of the commit)
$ sha256sum out/gpt2-int.bin
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin

## Build crates/tensor: the prover and the verifier, no SP1
$ (cd crates/tensor && cargo build --release --locked)
    Finished `release` profile [optimized] target(s) in 0.03s

## Tests of crates/tensor: the field, the transcript, the tables, the layout; a proof of synthetic data accepted and six changes to it refused; the slice file
$ (cd crates/tensor && cargo test --release --locked)
test poly::tests::the_table_and_the_folds_agree_with_the_definition ... ok
test ntt::tests::the_codeword_holds_the_multilinear_polynomial ... ok
test slice::tests::a_slice_file_reads_back_as_written ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test every_check_of_the_verifier_fires_and_no_moved_word_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.96s
test an_honest_proof_is_accepted_and_changes_to_it_are_refused ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.32s
test layout::tests::segments_are_aligned_and_the_sizes_are_the_slices ... ok
test tables::tests::shared_high_factors_are_each_segments_own ... ok
test sponge::tests::a_second_challenge_permutes_again ... ok
test field::tests::two_to_the_128_modulo_g ... ok
test tables::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
test field::tests::seven_is_not_a_square_and_the_roots_have_their_order ... ok
test sponge::tests::a_path_leads_to_its_root ... ok
test field::tests::signed_integers ... ok
test field::tests::extension_product_is_the_schoolbook_one ... ok
test field::tests::inverses ... ok
test sumcheck::tests::interpolation_is_evaluation ... ok
test field::tests::base_arithmetic_against_remainders ... ok
test field::tests::inner_base_is_the_sum_of_reduced_products ... ok
test tables::tests::the_range_table_in_short_form ... ok
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## Build crates/tensor-host, and the guest program crates/tensor-guest through its build.rs
$ (cd crates/tensor-host && cargo build --release --locked)
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-guest built at 2026-12-08 04:43:23
    Finished `release` profile [optimized] target(s) in 0.54s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of crates/tensor-host: the guest on a synthetic proof, accepted and refused; the units against the native computation
$ (cd crates/tensor-host && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_units_run_and_agree_with_the_native_computation ... ok
test the_guest_accepts_a_proof_and_refuses_changed_ones ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.11s
test every_tamper_case_is_refused_for_its_reason_natively_and_in_the_guest ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 41.47s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest program: a program of its own, with its own key
$ <repo>/crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1

## R from the weights file: the file checked by crates/model, the slice's arrays laid out as the id says, committed
$ <repo>/crates/tensor-host/target/release/tensor root out/gpt2-int.bin
id: zkvm-inference build-b m15-slice v1: Goldilocks, rate 1/2, columns of at most 2^24, rows SHA-256, tree and transcript SP1 6.10.0 Poseidon2; R: FC_W[0] 4096x1024, GELU, FC_M[0] 4096, FC_B[0] 4096, FC_K[0]
RESULT root R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d H=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a id_sha256=3545199838fb7b919ed2ac96456eec67b36a437fbdc156b1273749a3d2fe47c8 elements=8388608 seconds=3.673

## Step 1 at 16 positions: the data from the integer model, the prover, the verifier natively
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 4 out/m15/slice-16.bin
RESULT data T=16 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=898738ecdabd2f6f0de0f720ea7cbc6ddddb24bfab08746e5813132752d59f2d u_checked=yes
$ <repo>/crates/tensor-host/target/release/tensor prove out/m15/slice-16.bin out/m15/proof-16.bin
RESULT phase T=16 phase="commitment of the request" seconds=0.470
RESULT phase T=16 phase="lookup argument" seconds=0.093
RESULT phase T=16 phase="zero-check" seconds=0.029
RESULT phase T=16 phase="matrix product" seconds=0.001
RESULT phase T=16 phase="batching" seconds=0.066
RESULT phase T=16 phase="opening of the request" seconds=0.247
RESULT phase T=16 phase="opening of R" seconds=1.667
RESULT prove T=16 threads=14 commit_R_s=3.714 witness_s=0.012 proof_s=2.576 request_s=2.588 verify_native_s=0.078 proof_bytes=3453592 peak_rss_MB=2665.3 peak_rss_after_R_MB=1354.7 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=986e451fb98c8662d8cd4e6381e486669f469e4f2f66df6b127cc72558772368
RESULT values T=16 flag_minus=0 flag_plus=0 branch_low=0 branch_table=49151 branch_high=1
        6.40 real        73.87 user         5.74 sys
          2665316352  maximum resident set size
          1742506360  peak memory footprint

## Step 2 at 16 positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor guest 30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d out/m15/proof-16.bin
RESULT guest stop=0 stage="read" exit=0 cycles=1348 gas=3518 gas_of_stage=3518 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT guest stop=1 stage="claim" exit=0 cycles=4015 gas=9691 gas_of_stage=6173 poseidon2=7 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=2 stage="lookup argument" exit=0 cycles=482321 gas=453042 gas_of_stage=443351 poseidon2=760 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=3 stage="zero-check" exit=0 cycles=543144 gas=508955 gas_of_stage=55913 poseidon2=862 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=4 stage="matrix product" exit=0 cycles=551965 gas=517557 gas_of_stage=8602 poseidon2=893 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=5 stage="batching" exit=0 cycles=724784 gas=689833 gas_of_stage=172276 poseidon2=1024 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=6 stage="opening of the request" exit=0 cycles=8995845 gas=10166782 gas_of_stage=9476949 poseidon2=52488 sha_compress=411 public_values_bytes=0 wall_s=0.2
RESULT guest stop=7 stage="opening of R" exit=0 cycles=19310468 gas=22054387 gas_of_stage=11887605 poseidon2=118580 sha_compress=818 public_values_bytes=64 wall_s=0.5
RESULT guest public_values=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d986e451fb98c8662d8cd4e6381e486669f469e4f2f66df6b127cc72558772368 equal_R_C=yes

## Step 4 at 16 positions: the prover's own counts for one proof (a run of its own, with the feature count)
$ (cd crates/tensor && cargo run --release --locked --features count,stand-in --example counts -- out/m15/slice-16.bin)
RESULT counts T=16 phase="witness" base_mul=0 base_add=1900565 ext_mul=4587520 ext_base_mul=131072 ext_add=8257536 sha_bytes=0 sha_blocks=0 poseidon2=0 butterfly=0
RESULT counts T=16 phase="commitment of the request" base_mul=75 base_add=10485760 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=16777216 sha_blocks=2097152 poseidon2=6291462 butterfly=22020096
RESULT counts T=16 phase="commitment of the weights" base_mul=72 base_add=96468992 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=134217728 sha_blocks=16777216 poseidon2=50331647 butterfly=201326592
RESULT counts T=16 phase="lookup argument" base_mul=3 base_add=90235 ext_mul=71771816 ext_base_mul=156402 ext_add=105656584 sha_bytes=0 sha_blocks=0 poseidon2=753 butterfly=0
RESULT counts T=16 phase="zero-check" base_mul=0 base_add=0 ext_mul=28975134 ext_base_mul=393291 ext_add=47662085 sha_bytes=0 sha_blocks=0 poseidon2=102 butterfly=0
RESULT counts T=16 phase="matrix product" base_mul=0 base_add=0 ext_mul=9256 ext_base_mul=2375680 ext_add=2393169 sha_bytes=0 sha_blocks=0 poseidon2=31 butterfly=0
RESULT counts T=16 phase="batching" base_mul=0 base_add=4718592 ext_mul=52179662 ext_base_mul=4718592 ext_add=127677150 sha_bytes=0 sha_blocks=0 poseidon2=131 butterfly=0
RESULT counts T=16 phase="opening of the request" base_mul=2108273 base_add=0 ext_mul=8388701 ext_base_mul=5242878 ext_add=24117408 sha_bytes=0 sha_blocks=0 poseidon2=3145808 butterfly=0
RESULT counts T=16 phase="opening of R" base_mul=16883792 base_add=0 ext_mul=67108972 ext_base_mul=41943038 ext_add=192938171 sha_bytes=0 sha_blocks=0 poseidon2=25165913 butterfly=0
RESULT counts T=16 phase="verification, natively" base_mul=13037 base_add=0 ext_mul=12519 ext_base_mul=10096 ext_add=34590 sha_bytes=6496 sha_blocks=812 poseidon2=118580 butterfly=0
RESULT sizes T=16 results=49152 macs=37748736 request_used=1016053 request_n=20 request_h=20 request_cols=1 weights_used=4218881 weights_n=23 weights_h=23 log_e=0 lookups=950292 table_rows=147489 proof_bytes=3453592

## Step 1 at 1024 positions: the data from the integer model, the prover, the verifier natively
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 10 out/m15/slice-1024.bin
RESULT data T=1024 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=fa1233dbb520dfcb0eb9da4e2b5630a45c87c6faff08d322a95e65019a02a2e2 u_checked=yes
$ <repo>/crates/tensor-host/target/release/tensor prove out/m15/slice-1024.bin out/m15/proof-1024.bin
RESULT phase T=1024 phase="commitment of the request" seconds=10.643
RESULT phase T=1024 phase="lookup argument" seconds=3.083
RESULT phase T=1024 phase="zero-check" seconds=1.017
RESULT phase T=1024 phase="matrix product" seconds=0.007
RESULT phase T=1024 phase="batching" seconds=0.436
RESULT phase T=1024 phase="opening of the request" seconds=3.401
RESULT phase T=1024 phase="opening of R" seconds=1.719
RESULT prove T=1024 threads=14 commit_R_s=3.710 witness_s=0.304 proof_s=20.399 request_s=20.703 verify_native_s=0.091 proof_bytes=4082824 peak_rss_MB=7076.8 peak_rss_after_R_MB=1393.6 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       24.58 real       240.67 user        39.08 sys
          7076806656  maximum resident set size
          9916981384  peak memory footprint

## Step 2 at 1024 positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor guest 30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d out/m15/proof-1024.bin
RESULT guest stop=0 stage="read" exit=0 cycles=1348 gas=3518 gas_of_stage=3518 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT guest stop=1 stage="claim" exit=0 cycles=4015 gas=9691 gas_of_stage=6173 poseidon2=7 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=2 stage="lookup argument" exit=0 cycles=655850 gas=614359 gas_of_stage=604668 poseidon2=1125 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=3 stage="zero-check" exit=0 cycles=732426 gas=684395 gas_of_stage=70036 poseidon2=1257 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=4 stage="matrix product" exit=0 cycles=741247 gas=692997 gas_of_stage=8602 poseidon2=1288 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=5 stage="batching" exit=0 cycles=929186 gas=882519 gas_of_stage=189522 poseidon2=1437 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT guest stop=6 stage="opening of the request" exit=0 cycles=12019680 gas=13687589 gas_of_stage=12805070 poseidon2=72811 sha_compress=411 public_values_bytes=0 wall_s=0.3
RESULT guest stop=7 stage="opening of R" exit=0 cycles=22334264 gas=25574722 gas_of_stage=11887133 poseidon2=138903 sha_compress=818 public_values_bytes=64 wall_s=0.5
RESULT guest public_values=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01 equal_R_C=yes

## Step 4 at 1024 positions: the prover's own counts for one proof (a run of its own, with the feature count)
$ (cd crates/tensor && cargo run --release --locked --features count,stand-in --example counts -- out/m15/slice-1024.bin)
RESULT counts T=1024 phase="witness" base_mul=0 base_add=121635845 ext_mul=293601280 ext_base_mul=8388608 ext_add=528482304 sha_bytes=0 sha_blocks=0 poseidon2=0 butterfly=0
RESULT counts T=1024 phase="commitment of the request" base_mul=284 base_add=805306368 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=1073741824 sha_blocks=33554432 poseidon2=100663302 butterfly=1677721600
RESULT counts T=1024 phase="commitment of the weights" base_mul=72 base_add=96468992 ext_mul=0 ext_base_mul=0 ext_add=0 sha_bytes=134217728 sha_blocks=16777216 poseidon2=50331647 butterfly=201326592
RESULT counts T=1024 phase="lookup argument" base_mul=3 base_add=612883 ext_mul=2364266023 ext_base_mul=4820922 ext_add=3505463427 sha_bytes=0 sha_blocks=0 poseidon2=1118 butterfly=0
RESULT counts T=1024 phase="zero-check" base_mul=0 base_add=0 ext_mul=1853902746 ext_base_mul=25165929 ext_add=3049361213 sha_bytes=0 sha_blocks=0 poseidon2=132 butterfly=0
RESULT counts T=1024 phase="matrix product" base_mul=0 base_add=0 ext_mul=10264 ext_base_mul=3407872 ext_add=3426369 sha_bytes=0 sha_blocks=0 poseidon2=31 butterfly=0
RESULT counts T=1024 phase="batching" base_mul=0 base_add=37748736 ext_mul=411409712 ext_base_mul=37748736 ext_add=1015389516 sha_bytes=0 sha_blocks=0 poseidon2=149 butterfly=0
RESULT counts T=1024 phase="opening of the request" base_mul=33779781 base_add=0 ext_mul=134217849 ext_base_mul=234881022 ext_add=536871112 sha_bytes=0 sha_blocks=0 poseidon2=50331740 butterfly=0
RESULT counts T=1024 phase="opening of R" base_mul=16883792 base_add=0 ext_mul=67108972 ext_base_mul=41943038 ext_add=192938171 sha_bytes=0 sha_blocks=0 poseidon2=25165913 butterfly=0
RESULT counts T=1024 phase="verification, natively" base_mul=14494 base_add=0 ext_mul=14361 ext_base_mul=12156 ext_add=41101 sha_bytes=16240 sha_blocks=812 poseidon2=138903 butterfly=0
RESULT sizes T=1024 results=3145728 macs=2415919104 request_used=55735333 request_n=26 request_h=24 request_cols=4 weights_used=4218881 weights_n=23 weights_h=23 log_e=0 lookups=60818436 table_rows=147489 proof_bytes=4082824

## Step 5: the tamper cases at 16 positions, natively and in the guest
$ <repo>/crates/tensor-host/target/release/tensor tamper out/m15/slice-16.bin
RESULT tamper case=1 row=1 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of the request: a round of its sumcheck does not sum to its claim" expected="opening of the request: a round of its sumcheck does not sum to its claim" native="opening of the request: a round of its sumcheck does not sum to its claim" gas=683692 witness="" change="activation (t 0, j 0) moved by 1 after the request was committed"
RESULT tamper case=2 row=2 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of R: a round of its sumcheck does not sum to its claim" expected="opening of R: a round of its sumcheck does not sum to its claim" native="opening of R: a round of its sumcheck does not sum to its claim" gas=10160633 witness="" change="FC_W[0][0] moved by 1; the claim's R is the root of the true weights"
RESULT tamper case=3 row=2 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of R: a round of its sumcheck does not sum to its claim" expected="opening of R: a round of its sumcheck does not sum to its claim" native="opening of R: a round of its sumcheck does not sum to its claim" gas=10160671 witness="" change="FC_M[0] moved by 1; the claim's R is the root of the true weights"
RESULT tamper case=4 row=2 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="opening of R: a round of its sumcheck does not sum to its claim" expected="opening of R: a round of its sumcheck does not sum to its claim" native="opening of R: a round of its sumcheck does not sum to its claim" gas=10160192 witness="" change="GELU entry used by element (t 0) moved by 1; the claim's R is the root of the true weights"
RESULT tamper case=5 row=3 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=24107 witness="" change="the claim's R is the root of weights with FC_W[0][0] moved by 1; the proof is honest"
RESULT tamper case=6 row=4 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=21015 witness="element (t 0, i 0) GELU: (8175, 18446744069414583785) is not a row of GELU" change="u of element (t 0, i 0) moved by 1"
RESULT tamper case=7 row=5 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=21015 witness="element (t 0, i 0) C4: (16, 98303) is not a row of the table of ranges" change="element (t 0, i 0): the cells of Y*M + half + 2^63 + g"
RESULT tamper case=8 row=6 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=21015 witness="element (t 0, i 0) LO: (5, 18446744069414584294) is not a row of the table of ranges" change="element (t 0, i 0): quotient + 1, remainder - 2^5 in the field"
RESULT tamper case=9 row=7 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=21015 witness="element (t 0, i 0) LO: (5, 37) is not a row of the table of ranges" change="element (t 0, i 0): the low part of the split cell 37 with width 5"
RESULT tamper case=10 row=8 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=21015 witness="exception row 2, cell 3: (15, 65535) is not a row of the table of ranges" change="element (t 0, i 0): clamp flag 1 on v = -17 inside the bounds, g = 2^24"
RESULT tamper case=11 row=8 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=21354 witness="element (t 0, i 1612) E1: (16, 46871168) is not a row of the table of ranges; element (t 0, i 1612) D1: (16, 281474929774463) is not a row of the table of ranges; element (t 0, i 1612) O1: (16, 2999771150) is not a row of the table of ranges" change="constructed activations, element (t 0, i 1612): v = 3071732103737 past the clamp, flag 0, g = v"
RESULT tamper case=12 row=9 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=21015 witness="exception row 1, cell 3: (15, 65535) is not a row of the table of ranges" change="a row -1 added to the table of exceptions, its count 0"
RESULT tamper case=13 row=10 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=21015 witness="exception row 1, cell 3: (15, 65535) is not a row of the table of ranges" change="element (t 0, i 10): branch 1 and u = 64 g for g = 3264 in the table's range"
RESULT tamper case=14 row=11 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=21015 witness="" change="the count of row 32 of the table of ranges moved by 1"
RESULT tamper case=15 row=12 refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=469280 witness="" change="the last value of round 2 of the zero-check moved by 1"
RESULT tamper case=16 row=12 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:165:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=52184 witness="" change="a claimed numerator of layer 5 of the lookup argument moved by 1"
RESULT tamper case=17 row=13 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=722625 witness="" change="the first element of the first row opened in the request moved by 1"
RESULT tamper case=18 row=13 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=10201751 witness="" change="a node of the first path of R's opening moved by 1"
RESULT tamper case=19 row=14 refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:357:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=8893 witness="" change="a proof with 202 queries an opening"
RESULT tamper case=20 row=14 refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=22043473 witness="" change="the proof without its last 8 bytes"
RESULT tamper case=21 row=14 refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=22044229 witness="" change="one byte after the proof"
RESULT tamper made=21 refused=21

## The units of the guest: each a run without the measured thing and one with it
$ <repo>/crates/tensor-host/target/release/tensor units
RESULT unit kind=round degree=2 unit=round units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=797040 gas_n=782772 poseidon2_n=3000 sha_compress_n=1 cycles_per_unit=795.631 gas_per_unit=779.251
RESULT unit kind=round degree=3 unit=round units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=1161040 gas_n=1117301 poseidon2_n=3000 sha_compress_n=1 cycles_per_unit=1159.631 gas_per_unit=1113.780
RESULT unit kind=round degree=5 unit=round units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=2384040 gas_n=2169131 poseidon2_n=5000 sha_compress_n=1 cycles_per_unit=2382.631 gas_per_unit=2165.610
RESULT unit kind=round degree=6 unit=round units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=2852040 gas_n=2581759 poseidon2_n=6000 sha_compress_n=1 cycles_per_unit=2850.631 gas_per_unit=2578.238
RESULT unit kind=path depth=20 unit=path units=100 exit=0/0 cycles_0=1865 gas_0=4010 cycles_n=215992 gas_n=294882 poseidon2_n=2000 sha_compress_n=1 cycles_per_unit=2141.270 gas_per_unit=2908.720
RESULT unit kind=path depth=24 unit=path units=100 exit=0/0 cycles_0=1865 gas_0=4010 cycles_n=251840 gas_n=345739 poseidon2_n=2400 sha_compress_n=1 cycles_per_unit=2499.750 gas_per_unit=3417.290
RESULT unit kind=leaf-row columns=1 unit=leaf units=1000 exit=0/0 cycles_0=1418 gas_0=3568 cycles_n=928447 gas_n=1343910 poseidon2_n=2000 sha_compress_n=1001 cycles_per_unit=927.029 gas_per_unit=1340.342
RESULT unit kind=leaf-row columns=4 unit=leaf units=1000 exit=0/0 cycles_0=1418 gas_0=3568 cycles_n=950447 gas_n=1391852 poseidon2_n=2000 sha_compress_n=1001 cycles_per_unit=949.029 gas_per_unit=1388.284
RESULT unit kind=leaf-row columns=256 unit=leaf units=250 exit=0/0 cycles_0=1418 gas_0=3568 cycles_n=2495447 gas_n=7248683 poseidon2_n=500 sha_compress_n=8251 cycles_per_unit=9976.116 gas_per_unit=28980.460
RESULT unit kind=leaf-pair unit=leaf units=1000 exit=0/0 cycles_0=1418 gas_0=3538 cycles_n=75434 gas_n=125709 poseidon2_n=2000 sha_compress_n=1 cycles_per_unit=74.016 gas_per_unit=122.171
RESULT unit kind=fold unit=fold units=1000 exit=0/0 cycles_0=1409 gas_0=3521 cycles_n=234443 gas_n=246090 poseidon2_n=0 sha_compress_n=1 cycles_per_unit=233.034 gas_per_unit=242.569
RESULT unit kind=multiply-add unit=element units=65536 exit=0/0 cycles_0=1477 gas_0=3580 cycles_n=1902074 gas_n=3623545 poseidon2_n=0 sha_compress_n=1 cycles_per_unit=29.001 gas_per_unit=55.236

## Step 3 and step 6: the derived figures, from the RESULT lines above
$ python3 -I model/m15_slice.py <log of this run>
== 1. the run
   machine: Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64
   the guest program crates/tensor-guest: 248,312 bytes, SHA-256 be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7; its verifying key 0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
   R from the weights file (SHA-256 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a): 30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d, over 8,388,608 elements; the id's SHA-256 3545199838fb7b919ed2ac96456eec67b36a437fbdc156b1273749a3d2fe47c8; both proofs are for this R, and the guest's public values at both sizes are this R and the request's root C
== 2. the CPU prover (measured, on the machine above; it predicts no GPU)
   16 positions: a request 2.59 s (the witness 0.01 s, the proof 2.58 s); R committed once a model in 3.71 s; 14 threads; the proof 3,453,592 bytes, verified natively in 0.078 s
      peak memory: 2.67 GB resident (/usr/bin/time -l), 1.74 GB footprint (counts compressed pages); the process's peak after R's commitment, before the witness: 1.35 GB
      commitment of the request 0.470 s; lookup argument 0.093 s; zero-check 0.029 s; matrix product 0.001 s; batching 0.066 s; opening of the request 0.247 s; opening of R 1.667 s
      the data: shifts 6..8, FC_K 45; clamp flags 0 and 0; GELU's branches: below the table 0, in it 49,151, above it 1; exceptions: 2^0 rows
   1,024 positions: a request 20.70 s (the witness 0.30 s, the proof 20.40 s); R committed once a model in 3.71 s; 14 threads; the proof 4,082,824 bytes, verified natively in 0.091 s
      peak memory: 7.08 GB resident (/usr/bin/time -l), 9.92 GB footprint (counts compressed pages); the process's peak after R's commitment, before the witness: 1.39 GB
      commitment of the request 10.643 s; lookup argument 3.083 s; zero-check 1.017 s; matrix product 0.007 s; batching 0.436 s; opening of the request 3.401 s; opening of R 1.719 s
      the data: shifts 6..8, FC_K 45; clamp flags 0 and 0; GELU's branches: below the table 0, in it 3,145,727, above it 1; exceptions: 2^0 rows
== 3. the verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)
   16 positions: read 3,518; claim 6,173; lookup argument 443,351; zero-check 55,913; matrix product 8,602; batching 172,276; opening of the request 9,476,949; opening of R 11,887,605; in all 22,054,387 PGU reported, 19,310,468 cycles, 118,580 calls of Poseidon2
      with the input rows SP1's report leaves out (3,453,592 bytes at 1.387 PGU a byte, derived): 26,846,020 PGU = 2.68 x 10^7
   1,024 positions: read 3,518; claim 6,173; lookup argument 604,668; zero-check 70,036; matrix product 8,602; batching 189,522; opening of the request 12,805,070; opening of R 11,887,133; in all 25,574,722 PGU reported, 22,334,264 cycles, 138,903 calls of Poseidon2
      with the input rows SP1's report leaves out (4,082,824 bytes at 1.387 PGU a byte, derived): 31,239,373 PGU = 3.12 x 10^7
== 4. the units of the guest against M14's (measured; the stop rule of section 8)
   a sumcheck round of degree 2: 779.3 PGU against 624.1 (M14's unit): 1.25 x
   a sumcheck round of degree 3: 1,113.8 PGU against 944.0 (M14's unit): 1.18 x
   a sumcheck round of degree 5: 2,165.6 PGU against 1,583.8 (M14's degrees 2 and 3 continued in a straight line, as model/stage4_b.py did): 1.37 x
   a sumcheck round of degree 6: 2,578.2 PGU against 1,903.7 (the same): 1.35 x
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
   a round of degree 5 (the zero-check): 2,165.6 PGU; a leaf: 588.0 PGU and 2.00 a byte of its row; the rest of a path: 365.9 PGU
   the stop rule, a unit over twice M14's: not met. Over twice the price section 4 gave them, and not units M14 measured: a fold of a pair of the extension, its two values read (3.54 x); a leaf of a row of one element (5.37 x); a leaf of a row of four elements (2.51 x)
== 5. the prover's own counts for one proof (measured: the feature count, the stand-in permutation)
   16 positions: 1,016,053 cells of the request in 1 column(s) of 2^20; 950,292 lookups and 147,489 rows of tables; the weights 2^23
      witness                      base_add 1,900,565 ext_mul 4,587,520 ext_base_mul 131,072 ext_add 8,257,536
      commitment of the request    base_mul 75 base_add 10,485,760 sha_bytes 16,777,216 sha_blocks 2,097,152 poseidon2 6,291,462 butterfly 22,020,096
      commitment of the weights    base_mul 72 base_add 96,468,992 sha_bytes 134,217,728 sha_blocks 16,777,216 poseidon2 50,331,647 butterfly 201,326,592
      lookup argument              base_mul 3 base_add 90,235 ext_mul 71,771,816 ext_base_mul 156,402 ext_add 105,656,584 poseidon2 753
      zero-check                   ext_mul 28,975,134 ext_base_mul 393,291 ext_add 47,662,085 poseidon2 102
      matrix product               ext_mul 9,256 ext_base_mul 2,375,680 ext_add 2,393,169 poseidon2 31
      batching                     base_add 4,718,592 ext_mul 52,179,662 ext_base_mul 4,718,592 ext_add 127,677,150 poseidon2 131
      opening of the request       base_mul 2,108,273 ext_mul 8,388,701 ext_base_mul 5,242,878 ext_add 24,117,408 poseidon2 3,145,808
      opening of R                 base_mul 16,883,792 ext_mul 67,108,972 ext_base_mul 41,943,038 ext_add 192,938,171 poseidon2 25,165,913
      verification, natively       base_mul 13,037 ext_mul 12,519 ext_base_mul 10,096 ext_add 34,590 sha_bytes 6,496 sha_blocks 812 poseidon2 118,580
   1,024 positions: 55,735,333 cells of the request in 4 column(s) of 2^24; 60,818,436 lookups and 147,489 rows of tables; the weights 2^23
      witness                      base_add 121,635,845 ext_mul 293,601,280 ext_base_mul 8,388,608 ext_add 528,482,304
      commitment of the request    base_mul 284 base_add 805,306,368 sha_bytes 1,073,741,824 sha_blocks 33,554,432 poseidon2 100,663,302 butterfly 1,677,721,600
      commitment of the weights    base_mul 72 base_add 96,468,992 sha_bytes 134,217,728 sha_blocks 16,777,216 poseidon2 50,331,647 butterfly 201,326,592
      lookup argument              base_mul 3 base_add 612,883 ext_mul 2,364,266,023 ext_base_mul 4,820,922 ext_add 3,505,463,427 poseidon2 1,118
      zero-check                   ext_mul 1,853,902,746 ext_base_mul 25,165,929 ext_add 3,049,361,213 poseidon2 132
      matrix product               ext_mul 10,264 ext_base_mul 3,407,872 ext_add 3,426,369 poseidon2 31
      batching                     base_add 37,748,736 ext_mul 411,409,712 ext_base_mul 37,748,736 ext_add 1,015,389,516 poseidon2 149
      opening of the request       base_mul 33,779,781 ext_mul 134,217,849 ext_base_mul 234,881,022 ext_add 536,871,112 poseidon2 50,331,740
      opening of R                 base_mul 16,883,792 ext_mul 67,108,972 ext_base_mul 41,943,038 ext_add 192,938,171 poseidon2 25,165,913
      verification, natively       base_mul 14,494 ext_mul 14,361 ext_base_mul 12,156 ext_add 41,101 sha_bytes 16,240 sha_blocks 812 poseidon2 138,903
   the commitments' counts are those of their structure at both sizes and for R: h + 1 butterflies and h/2 additions an element committed, each row in whole blocks of SHA-256, 3 calls of Poseidon2 a row
   a unit of work, at 1,024 positions (derived; what model/stage4_b.py takes):
      the witness, a cell                                    base_add 2.182 ext_mul 5.268 ext_base_mul 0.151 ext_add 9.482
      the zero-check, a cell                                 ext_mul 33.263 ext_base_mul 0.452 ext_add 54.711
      the lookup argument, a leaf                            base_add 0.010 ext_mul 38.780 ext_base_mul 0.079 ext_add 57.499
      the matrix product, a weight or an activation          ext_mul 0.003 ext_base_mul 1.000 ext_add 1.005
      the batching, an element committed (both commitments)  base_add 0.500 ext_mul 5.449 ext_base_mul 0.500 ext_add 13.449
      an opening, an element committed                       ext_base_mul 3.000 ext_add 3.000
      an opening, an element of a column                     base_mul 2.012 ext_mul 8.000 ext_base_mul 2.000 ext_add 20.000 poseidon2 3.000
   the counts at 16 positions from those a unit at 1,024, over the counts measured (1 is exact; the cells' mix differs between sizes):
      witness                      base_add 1.167 ext_mul 1.167 ext_base_mul 1.167 ext_add 1.167
      zero-check                   ext_mul 1.166 ext_add 1.166
      lookup argument              ext_mul 0.593 ext_add 0.597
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
    6 (row  4) u of element (t 0, i 0) moved by 1: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
    7 (row  5) element (t 0, i 0): the cells of Y*M + half + 2^63 + g: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
    8 (row  6) element (t 0, i 0): quotient + 1, remainder - 2^5 in the field: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
    9 (row  7) element (t 0, i 0): the low part of the split cell 37 with width 5: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   10 (row  8) element (t 0, i 0): clamp flag 1 on v = -17 inside the bounds, g = 2^24: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   11 (row  8) constructed activations, element (t 0, i 1612): v = 3071732103737 past the clamp, flag 0, g = v: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   12 (row  9) a row -1 added to the table of exceptions, its count 0: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   13 (row 10) element (t 0, i 10): branch 1 and u = 64 g for g = 3264 in the table's range: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   14 (row 11) the count of row 32 of the table of ranges moved by 1: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   15 (row 12) the last value of round 2 of the zero-check moved by 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   16 (row 12) a claimed numerator of layer 5 of the lookup argument moved by 1: verify/src/verifier.rs:165:9, 'lookup argument: a layer does not match its claim'
   17 (row 13) the first element of the first row opened in the request moved by 1: verify/src/verifier.rs:272:9, "opening of the request: a row's path does not lead to the root"
   18 (row 13) a node of the first path of R's opening moved by 1: verify/src/verifier.rs:272:9, "opening of R: a row's path does not lead to the root"
   19 (row 14) a proof with 202 queries an opening: verify/src/verifier.rs:357:5, "proof reader: the proof does not have the parameters' number of queries"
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
   the slice at 16 positions, by stage of its guest, measured against priced: the claim read and committed 9,691 against 1,256 (7.72); lookup arguments 443,351 against 256,169 (1.73); zero-checks 55,913 against 159,851 (0.35); matrix-product sumchecks 8,602 against 8,572 (1.00); batching sumchecks and evaluation claims 172,276 against 81,033 (2.13); openings 21,364,554 against 19,347,134 (1.10); the proof's input rows left out of SP1's report 4,791,633 against 4,583,174 (1.05)
   the slice at 1,024 positions, by stage of its guest, measured against priced: the claim read and committed 9,691 against 1,256 (7.72); lookup arguments 604,668 against 419,895 (1.44); zero-checks 70,036 against 221,728 (0.32); matrix-product sumchecks 8,602 against 8,572 (1.00); batching sumchecks and evaluation claims 189,522 against 90,348 (2.10); openings 24,692,203 against 22,324,228 (1.11); the proof's input rows left out of SP1's report 5,664,651 against 5,457,013 (1.04)
   the slice's lookup stage as its verifier ran it before Q35 (25 instances, research/runs/M15-q34-rerun.md): at 16 positions 831,652 PGU, 136 rounds of degree 3 (18 % of the stage at the measured 1,112.7 PGU a round) and 292 instance-layers; at 1,024 positions 1,140,029 PGU, 231 rounds of degree 3 (23 % of the stage at the measured 1,112.7 PGU a round) and 394 instance-layers; as a line in the instance-layers, 1,987 PGU an instance-layer and 100,129 PGU fixed an argument (derived: two sizes, two unknowns)
   the slice's lookup stage as its verifier runs it since Q35 (one tree): at 16 positions 443,351 PGU, 210 rounds of degree 3 (53 % of the stage at the measured 1,113.8 PGU a round) and 21 instance-layers; at 1,024 positions 604,668 PGU, 325 rounds of degree 3 (60 % of the stage at the measured 1,113.8 PGU a round) and 26 instance-layers; as a line in the instance-layers, 6,646 PGU an instance-layer and 69,882 PGU fixed an argument (derived: two sizes, two unknowns)
   one tree at 16 positions, predicted by the line of the 25 instances 375,520 PGU (derived), measured 443,351 PGU: 1.18 times
   one tree at 1,024 positions, predicted by the line of the 25 instances 513,413 PGU (derived), measured 604,668 PGU: 1.18 times
-- GPT-2 124M, with one instance an argument, a tree over all its leaves, as section 3 counts the arguments (14 arguments, 5,292 rounds, 392 instance-layers): 100,672,469 PGU = 1.01 x 10^8, 1.85 times section 4's 5.43 x 10^7; the proof 6.04 MB; under 3 x 10^8 PGU (B), 3.0 times under the line, 0.34 of it; 11.58 s at M12's rate (projected, if proving time follows prover gas)
      matrix-product sumchecks                           M14's units      507,395; M15's      633,531; times 1.00:      635,766
      sums of squares of the normalisations              M14's units      471,060; M15's      555,776; times 1.00:      557,737
      zero-checks                                        M14's units    5,714,985; M15's    7,739,870; times 1.00:    7,739,870
      lookup arguments                                   M14's units    5,735,793; M15's    9,477,878; times 1.00:    9,477,878
      evaluation claims                                  M14's units    4,520,657; M15's    6,777,765; times 2.13:   14,409,539
      batching sumchecks                                 M14's units       36,822; M15's       45,976; times 2.13:       97,745
      openings                                           M14's units   24,071,304; M15's   38,095,596; times 1.11:   42,136,471
      the tokens in the embedding and the arg-max        M14's units    4,775,824; M15's    7,692,426; times 2.13:   16,354,108
      the claim read and committed                       M14's units       65,438; M15's       65,438; times 7.72:      504,901
      the proof's input rows left out of SP1's report    M14's units    8,387,608; M15's    8,377,419; times 1.05:    8,758,454
      with the slice's form all through, every side padded and an instance for each lookup column of each domain (4,200 rounds, 32,841 instance-layers): the lookup arguments 71,334,049 PGU, in all 169,570,058 PGU = 1.70 x 10^8, 0.57 of the line; the proof 8.36 MB (projected)
      with the slice's verifier on the design's boxes, an instance for each lookup column of each box (3,864 rounds, 126,291 instance-layers): the lookup arguments 256,642,981 PGU, in all 359,392,784 PGU = 3.59 x 10^8, 1.20 of the line; the proof 14.00 MB (projected)
-- Gemma 3 270M, with one instance an argument, a tree over all its leaves, as section 3 counts the arguments (24 arguments, 9,072 rounds, 672 instance-layers): 133,917,583 PGU = 1.34 x 10^8, 1.88 times section 4's 7.12 x 10^7; the proof 7.24 MB; under 3 x 10^8 PGU (B), 2.2 times under the line, 0.45 of it; 15.23 s at M12's rate (projected, if proving time follows prover gas)
      matrix-product sumchecks                           M14's units      760,780; M15's      949,907; times 1.00:      953,258
      sums of squares of the normalisations              M14's units    2,023,009; M15's    2,386,831; times 1.00:    2,395,251
      zero-checks                                        M14's units    9,160,730; M15's   12,406,481; times 1.00:   12,406,481
      lookup arguments                                   M14's units    9,832,787; M15's   16,247,790; times 1.00:   16,247,790
      evaluation claims                                  M14's units    6,648,209; M15's    9,907,270; times 2.13:   21,062,871
      batching sumchecks                                 M14's units       38,694; M15's       48,314; times 2.13:      102,715
      openings                                           M14's units   27,544,146; M15's   46,522,475; times 1.11:   51,457,206
      the tokens in the embedding and the arg-max        M14's units    5,337,685; M15's    8,597,417; times 2.13:   18,278,121
      the claim read and committed                       M14's units       65,438; M15's       65,438; times 7.72:      504,901
      the proof's input rows left out of SP1's report    M14's units    9,802,947; M15's   10,051,797; times 1.05:   10,508,989
      with the slice's form all through, every side padded and an instance for each lookup column of each domain (8,424 rounds, 84,195 instance-layers): the lookup arguments 179,079,251 PGU, in all 304,487,892 PGU = 3.04 x 10^8, 1.01 of the line; the proof 12.65 MB (projected)
      with the slice's verifier on the design's boxes, an instance for each lookup column of each box (8,424 rounds, 156,046 instance-layers): the lookup arguments 321,845,659 PGU, in all 453,879,373 PGU = 4.54 x 10^8, 1.51 of the line; the proof 17.15 MB (projected)
   the stop rule of section 8 on the verifier's gas derived again (over 3 x 10^8 PGU): not met with one instance an argument, which the slice's verifier runs since Q35, its lookup stage measured. In the forms the slice's code gave before Q35, of the line: GPT-2 124M 0.57 and 1.20; Gemma 3 270M 1.01 and 1.51 (every side padded, with boxes)
== 4, the slice's verifier after Q35 (the exit test run again, measured): the lookup argument as one tree over every lookup and every table, the tables told apart by a tag on the denominators; and the batching's products over the high variables of its point shared between segments
   16 positions: the guest 26,846,020 PGU = 2.68 x 10^7, 0.983 times after Q34; the claim read and committed 9,691, was 9,685 (1.00); lookup arguments 443,351, was 831,652 (0.53); zero-checks 55,913, was 56,066 (1.00); matrix-product sumchecks 8,602, was 8,174 (1.05); batching sumchecks and evaluation claims 172,276, was 209,427 (0.82); openings 21,364,554, was 21,383,895 (1.00); the proof's input rows left out of SP1's report 4,791,633, was 4,809,570 (1.00)
   1,024 positions: the guest 31,239,373 PGU = 3.12 x 10^7, 0.981 times after Q34; the claim read and committed 9,691, was 9,685 (1.00); lookup arguments 604,668, was 1,140,029 (0.53); zero-checks 70,036, was 70,628 (0.99); matrix-product sumchecks 8,602, was 8,573 (1.00); batching sumchecks and evaluation claims 189,522, was 229,861 (0.82); openings 24,692,203, was 24,711,355 (1.00); the proof's input rows left out of SP1's report 5,664,651, was 5,689,425 (1.00)
   the lookup stage at 16 positions: 443,351 PGU measured, 375,520 predicted for one tree by the line of the 25 instances (derived): 1.18 times
   the lookup stage at 1,024 positions: 604,668 PGU measured, 513,413 predicted for one tree by the line of the 25 instances (derived): 1.18 times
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
      multiplications in the extension a lookup (ePrint 2023/1284, section 3.3): 43 before, 38.78 counted
      additions in the extension a lookup (the same): 29 before, 57.50 counted
      calls of Poseidon2 a row of the codeword: 2 before, 3.00 counted
      additions an element committed, before its encoding: 0 before, 12.00 counted
      multiplications in the extension a cell, in the witness: 0 before, 5.27 counted
      multiplications in the extension an element committed, in the batching (five rounds were on the tensor cores, then an addition a cell): 0 before, 5.45 counted
      multiplications in the extension an element of a column, in an opening (only a second encoding was counted): 0 before, 8.00 counted
      the witness, a cell: 2.18 base_add, 5.27 ext_mul, 0.15 ext_base_mul, 9.48 ext_add
      a zero-check, a cell: 33.26 ext_mul, 0.45 ext_base_mul, 54.71 ext_add
      a lookup argument, a leaf: 0.01 base_add, 38.78 ext_mul, 0.08 ext_base_mul, 57.50 ext_add
      the batching, an element committed: 0.50 base_add, 5.45 ext_mul, 0.50 ext_base_mul, 13.45 ext_add
      an opening, an element committed: 3.00 ext_base_mul, 3.00 ext_add
      an opening, an element of a column: 2.01 base_mul, 8.00 ext_mul, 2.00 ext_base_mul, 20.00 ext_add, 3.00 poseidon2
   one measured share, GPT-2 124M: the serving run of M12's third machine did 232,816,115,712 operations a reply in 0.026460 GPU-seconds, 2.43 % of the L40S's datasheet rate in bfloat16 (derived)
   one measured share, Gemma 3 270M: the serving run of M12's third machine did 415,844,270,080 operations a reply in 0.039085 GPU-seconds, 2.94 % of the L40S's datasheet rate in bfloat16 (derived)
   SP1's own part of a request of GPT-2 124M, the smallest compressed proof of M12's third machine (1.606 s, measured) and the verifier's gas at that machine's rate: with M14's two figures 2.6 to 3.7 s; with this design's counts 7.85 s; derived again from the slice's units 13.19 s (projected)
-- GPT-2 124M on one NVIDIA L40S: serving 0.026460 GPU-seconds a reply (measured, M12's third machine); 10,000 times that is 264.6 s
   at the peak rates: 4.97 s in all (tensor cores 0.001 s, integer lanes 2.10 s, memory 2.86 s; the integer lanes 42 % of it). No program reaches these rates: this is a floor
      the forward pass and its cells               0.159 s ( 3.2 %)  tensor 0.001, lanes 0.112, memory 0.046
      the commitment: encoding                     0.673 s (13.5 %)  lanes 0.154, memory 0.520
      the commitment: hashing                      0.170 s ( 3.4 %)  lanes 0.105, memory 0.065
      zero-checks                                  0.835 s (16.8 %)  lanes 0.672, memory 0.162
      lookup arguments                             2.232 s (44.9 %)  lanes 0.722, memory 1.510
      matrix-product sumchecks                     0.000 s ( 0.0 %)  tensor 0.000
      batching, and the openings                   0.900 s (18.1 %)  lanes 0.339, memory 0.560
   SP1's own part: 13.19 s (the smallest compressed proof and the verifier's gas at M12's rate; projected)
   the goal of 10,000 times is met if the prover reaches 1.98 % of the peak rates; 20,000 times, 0.96 %
      at 7.29 % (three times the share the serving run reached): 68 s for the tensor proof, 81 s with SP1's part, 3,074 times serving
      at 2.43 % (the share the serving run reached): 204 s for the tensor proof, 218 s with SP1's part, 8,225 times serving
      at 0.81 % (a third of it): 613 s for the tensor proof, 627 s with SP1's part, 23,680 times serving
-- Gemma 3 270M on one NVIDIA L40S: serving 0.039085 GPU-seconds a reply (measured, M12's third machine); 10,000 times that is 390.8 s
   at the peak rates: 7.94 s in all (tensor cores 0.001 s, integer lanes 3.32 s, memory 4.61 s; the integer lanes 42 % of it). No program reaches these rates: this is a floor
      the forward pass and its cells               0.251 s ( 3.2 %)  tensor 0.001, lanes 0.175, memory 0.075
      the commitment: encoding                     1.051 s (13.2 %)  lanes 0.239, memory 0.812
      the commitment: hashing                      0.251 s ( 3.2 %)  lanes 0.149, memory 0.102
      zero-checks                                  1.305 s (16.4 %)  lanes 1.051, memory 0.254
      lookup arguments                             3.688 s (46.5 %)  lanes 1.193, memory 2.495
      matrix-product sumchecks                     0.000 s ( 0.0 %)  tensor 0.000
      batching, and the openings                   1.392 s (17.5 %)  lanes 0.516, memory 0.876
   SP1's own part: 16.84 s (the smallest compressed proof and the verifier's gas at M12's rate; projected)
   the goal of 10,000 times is met if the prover reaches 2.12 % of the peak rates; 20,000 times, 1.04 %
      at 8.82 % (three times the share the serving run reached): 90 s for the tensor proof, 107 s with SP1's part, 2,735 times serving
      at 2.94 % (the share the serving run reached): 270 s for the tensor proof, 287 s with SP1's part, 7,342 times serving
      at 0.98 % (a third of it): 810 s for the tensor proof, 827 s with SP1's part, 21,165 times serving
-- GPT-2 124M on one NVIDIA H200: serving 0.010218 GPU-seconds a reply (asserted: the inference-proofs benchmark, release v1.0, 4 Dec 2026; not reproduced); 10,000 times that is 102.2 s
   at the peak rates: 3.40 s in all (tensor cores 0.000 s, integer lanes 2.88 s, memory 0.52 s; the integer lanes 85 % of it). No program reaches these rates: this is a floor
      the forward pass and its cells               0.162 s ( 4.8 %)  tensor 0.000, lanes 0.153, memory 0.008
      the commitment: encoding                     0.304 s ( 8.9 %)  lanes 0.210, memory 0.094
      the commitment: hashing                      0.156 s ( 4.6 %)  lanes 0.144, memory 0.012
      zero-checks                                  0.950 s (28.0 %)  lanes 0.920, memory 0.029
      lookup arguments                             1.260 s (37.1 %)  lanes 0.988, memory 0.272
      matrix-product sumchecks                     0.000 s ( 0.0 %)  tensor 0.000
      batching, and the openings                   0.565 s (16.6 %)  lanes 0.465, memory 0.101
   SP1's own part: 13.19 s (the smallest compressed proof and the verifier's gas at M12's rate; not measured on an H200, the L40S's figure is used; projected)
   the goal of 10,000 times is met if the prover reaches 3.82 % of the peak rates; 20,000 times, 1.78 %
      at 7.29 % (three times the share the serving run reached): 47 s for the tensor proof, 60 s with SP1's part, 5,850 times serving
      at 2.43 % (the share the serving run reached): 140 s for the tensor proof, 153 s with SP1's part, 14,968 times serving
      at 0.81 % (a third of it): 419 s for the tensor proof, 432 s with SP1's part, 42,324 times serving
   the field on the card (GPT-2 124M, the L40S, peak rates): KoalaBear with the same cells, 4.14 s against 4.97 s; it is the cheaper field only if it needs fewer than 1.20 times the cells; that it needs more is argued in docs/07-stage4-build-b.md, section 1, and not counted here
   the rate on the card: rate 1/4, 6.52 s against 4.97 s (1.31 x)
   the same counts by SP1's own measure of work, for one more reading (projected: if a cell and an identity of build B cost the prover what SP1's gas formula gives a cell and a constraint of its own tables, at the rate of M12's full request on its third machine; B's cells are of a field twice as wide, so this reads low, and it compares no two provers):
      GPT-2 124M: 64,045,193 PGU, 7.4 s
      Gemma 3 270M: 99,420,385 PGU, 11.3 s
   over 20,000 times serving on both cards even at its best: no (the three shares give from 2,735 to 42,324 times). The shares are assumptions, not bounds
   the stop rule of section 8, over 20,000 times serving on both cards at the serving run's share: not met (GPT-2 124M on the L40S 8,225 times; Gemma 3 270M on the L40S 7,342 times; GPT-2 124M on the H200 14,968 times), with one instance an argument, a tree over all its leaves, as section 3 counts the arguments
   the same with the slice's form all through, every side padded and an instance for each lookup column of each domain (projected): GPT-2 124M on the L40S 1.71 times the cells, 8.45 s at the peak rates, SP1's part 21.12 s, 13,934 times; Gemma 3 270M on the L40S 1.23 times the cells, 9.72 s at the peak rates, SP1's part 36.24 s, 9,386 times (its gas is 1.01 of D-024's line: over it); GPT-2 124M on the H200 1.71 times the cells, 5.74 s at the peak rates, SP1's part 21.12 s, 25,185 times (over 20,000); over 20,000 times on both cards: no
   the same with the slice's verifier on the design's boxes, an instance for each lookup column of each box (projected): GPT-2 124M on the L40S SP1's part 42.96 s, 9,351 times (its gas is 1.20 of D-024's line: over it); Gemma 3 270M on the L40S SP1's part 53.23 s, 8,273 times (its gas is 1.51 of D-024's line: over it); GPT-2 124M on the H200 SP1's part 42.96 s, 17,882 times (its gas is 1.20 of D-024's line: over it); over 20,000 times on both cards: no
== 6. the first slice, milestone M15: product 5 of one block of GPT-2 124M, to the output of GELU; predicted before it was built (derived from M14's units) and as built (measured)
   16 positions: 49,152 results of a product with inner dimension 768
      predicted: 917,824 cells = 2^19.81 in 1 column(s) of 2^20; 717,120 lookups; the verifier in the guest 20,053,071 PGU = 2.01 x 10^7, 2.31 s at M12's rate (projected); the proof 3,597,600 bytes
      as built: 1,016,053 cells in 1 column(s) of 2^20; 950,292 lookups and 147,489 rows of tables; the proof 3,453,592 bytes; the guest 26,846,020 PGU = 2.68 x 10^7 (measured, with the input rows SP1's report leaves out, derived), 1.34 times the prediction
      by stage, measured against predicted: the claim read and committed 9,691 against 1,256 (7.72); lookup arguments 443,351 against 217,122 (2.04); zero-checks 55,913 against 118,031 (0.47); matrix-product sumchecks 8,602 against 6,865 (1.25); batching sumchecks and evaluation claims 172,276 against 57,804 (2.98); openings 21,364,554 against 14,660,559 (1.46); the proof's input rows left out of SP1's report 4,791,633 against 4,991,435 (0.96)
   1,024 positions: 3,145,728 results of a product with inner dimension 768
      predicted: 42,225,664 cells = 2^25.33 in 3 column(s) of 2^24; 45,895,680 lookups; the verifier in the guest 23,482,969 PGU = 2.35 x 10^7, 2.70 s at M12's rate (projected); the proof 4,250,032 bytes
      as built: 55,735,333 cells in 4 column(s) of 2^24; 60,818,436 lookups and 147,489 rows of tables; the proof 4,082,824 bytes; the guest 31,239,373 PGU = 3.12 x 10^7 (measured, with the input rows SP1's report leaves out, derived), 1.33 times the prediction
      by stage, measured against predicted: the claim read and committed 9,691 against 1,256 (7.72); lookup arguments 604,668 against 355,891 (1.70); zero-checks 70,036 against 163,720 (0.43); matrix-product sumchecks 8,602 against 6,865 (1.25); batching sumchecks and evaluation claims 189,522 against 64,429 (2.94); openings 24,692,203 against 16,994,165 (1.45); the proof's input rows left out of SP1's report 5,664,651 against 5,896,641 (0.96)
== the figures docs/07-stage4-build-b.md quotes, 342: 3,168,441,344 | 3,506,852,864 | 5,996,412,928 | 3,262,477,312 | 5,242,660,864 | 5,482,921,984 | 6,721,748,992 | 5,389,571,072 | 5.43 x 10^7 | 6.25 s | 6.05 MB | 210 columns | 56.4 GB | 2.43 % | 7.4 s | 507,395 | 471,060 | 5,714,985 | 5,735,793 | 4,520,657 | 36,822 | 24,071,304 | 4,775,824 | 65,438 | 8,387,608 | 5.26 x 10^7 | 5.10 x 10^7 | 4.32 x 10^7 | 9.46 x 10^7 | 5.29 x 10^7 | 5.63 x 10^7 | 6.45 x 10^7 | 7.12 x 10^7 | 8.10 s | 7.07 MB | 327 columns | 87.8 GB | 2.94 % | 11.3 s | 760,780 | 2,023,009 | 9,160,730 | 9,832,787 | 6,648,209 | 38,694 | 27,544,146 | 5,337,685 | 9,802,947 | 6.99 x 10^7 | 6.60 x 10^7 | 5.86 x 10^7 | 1.38 x 10^8 | 6.71 x 10^7 | 7.15 x 10^7 | 8.74 x 10^7 | 4.97 s | 264.6 s | 13.19 s | 1.98 % | 0.96 % | 68 s | 3,074 times | 204 s | 8,225 times | 613 s | 23,680 times | 7.94 s | 390.8 s | 16.84 s | 2.12 % | 1.04 % | 90 s | 2,735 times | 270 s | 7,342 times | 810 s | 21,165 times | 3.40 s | 102.2 s | 3.82 % | 1.78 % | 47 s | 5,850 times | 140 s | 14,968 times | 419 s | 42,324 times | 917,824 | 717,120 | 2.01 x 10^7 | 1,016,053 | 1,097,781 | 3,453,592 | 2.68 x 10^7 | 1.34 times | 9,691 | 7.72 | 443,351 | 2.04 | 55,913 | 0.47 | 8,602 | 1.25 | 172,276 | 2.98 | 21,364,554 | 1.46 | 4,791,633 | 0.96 | 2.59 s | 3.71 s | 2.67 GB | 42,225,664 | 45,895,680 | 2.35 x 10^7 | 55,735,333 | 60,965,925 | 4,082,824 | 3.12 x 10^7 | 1.33 times | 604,668 | 1.70 | 70,036 | 0.43 | 189,522 | 2.94 | 24,692,203 | 1.45 | 5,664,651 | 20.70 s | 7.08 GB | Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64 | 203 queries | 1.01 x 10^8 | 1.85 times | 3.0 times | 635,766 | 557,737 | 7,739,870 | 9,477,878 | 14,409,539 | 97,745 | 42,136,471 | 16,354,108 | 504,901 | 8,758,454 | 1.34 x 10^8 | 1.88 times | 2.2 times | 953,258 | 2,395,251 | 12,406,481 | 16,247,790 | 21,062,871 | 102,715 | 51,457,206 | 18,278,121 | 10,508,989 | 1.73 | 0.35 | 1.00 | 2.13 | 1.11 | 1.05 | 7.85 s | 7.85 s for GPT-2 124M and 9.71 s for Gemma 3 270M | | The stage, PGU | 831,652 | 1,140,029 | | | Its rounds of degree 3 | 136 | 231 | | at the measured 1,112.7 PGU a round | 18 % | 23 % | | | Its instance-layers | 292 | 394 | | | Measured over its price by rounds alone | 3.25 | 2.72 | | 1,987 PGU an instance-layer and 100,129 PGU fixed an argument | | The proof read by the guest | 6.04 MB | 7.24 MB | | 1.71 times the cells for GPT-2 124M and 1.23 times for Gemma 3 270M | 2,147,481,600 under 2^55, takes 2^56 and still four cells | 779.3 | 624.1 | 1,113.8 | 944.0 | 1.18 | 2,165.6 | 1,583.8 | 1.37 | 2,578.2 | 1,903.7 | 1.35 | 2,908.7 | 2,244.9 | 1.30 | 3,417.3 | 2,634.8 | 127.1 | 97.5 | 55.2 | 34.3 | 1.61 | 242.6 | 68.6 | 3.54 | 1,340.3 | 249.8 | 5.37 | 1,388.3 | 554.2 | 2.51 | 28,980.5 | 26,127.5 | 122.2 | 148.3 | 0.82 | 33.26 | 38.78 | 57.50 | 3.00 | 12.00 | 5.27 | 5.45 | 8.00 | 2.18 | 0.15 | 9.48 | 0.45 | 54.71 | 0.01 | 0.08 | 0.50 | 13.45 | 2.01 | 2.00 | 20.00 | 2.6 to 3.7 s | 4,294,967,295 | 2.02 times the modulus | 16,777,216 | | 2 | 13 | 24 | | | 2 | 9 | 16 | | 6,917,529,025,493,598,208 | 75.0 % | 50.0 % | 786,432 | 7,864,320 | 320,864,256 | 1,572,864 | 132,120,576 | 66,060,288 | 6,297,600 | 1,360,281,600 | 56,623,104 | 188,743,680 | 3,145,728 | 679,477,248 | 1,024 | 4,325,376 | 393,216 | 6,684,672 | 25,731,584 | 257,315,840 | 2,097,152 | 29,360,128 | 1,048,576 | 58,720,256 | 7.0 GB | 124,663,284 | in 8 columns | 14 arguments | 62, so 4 pass | 25.8 GB | 236, so 1 pass | 5.5 times | 6.40 x 10^7 | 655,360 | 6,553,600 | 401,080,320 | 509,607,936 | 262,144 | 127,401,984 | 33,030,144 | 1,573,888 | 424,949,760 | 2,099,200 | 113,356,800 | 113,246,208 | 684,195,840 | 1,321,205,760 | 9,289,728 | 327,680 | 5,570,560 | 134,217,728 | 1,342,177,280 | 50,331,648 | 100,663,296 | 11.0 GB | 269,311,795 | in 17 columns | 24 arguments | 55, so 6 pass | 228, so 2 pass | 4.2 times | 9.94 x 10^7 | 42.9 % | 195,674,624 | 16.2 cells | 1.7 times the cells | 3.0 times M14's larger figure | 97.48 | 131,072 | 0.026460 | 2.86, 2.10, 0.001 s | 0.039085 | 4.61, 3.32, 0.001 s | 0.010218 | 0.52, 2.88, 0.000 s | 3.2 % | 13.5 % | 3.4 % | 16.8 % | 44.9 % | 0.0 % | 18.1 % | 5.6 times faster | 142 at 2,520 MHz | 91.6 x 10^12 | 45.8 x 10^12 | 22.9 x 10^12 | 11.4 x 10^12 | 132 at 1,980 MHz | 66.9 x 10^12 | 33.5 x 10^12 | 16.7 x 10^12 | 8.4 x 10^12 | 42 % | 85 % | 2,296 operations | 31.2 cycles | 0.47 cycles | 1.84 cycles | 49,152 | 4.14 s | 1.20 times the cells | 1.31 x | 24 values | 16 values

wall time of this script: 193 s

M15 EXIT TEST PASSED
```

## The two recorded programs, after the exit test

Run on the same machine after the transcript above, at the same commit, to show that neither recorded program
changed (`CLAUDE.md`, "The two guest programs"). `git diff origin/main` (at `a9d0030`) over `crates/guest`,
`crates/guest-gemma3`, `crates/model`, `crates/gemma3`, `crates/claim`, `crates/check`, `crates/verifier`,
`crates/verifier-gemma3`, `crates/sp1`, `programs`, the top-level `Cargo.toml` and `Cargo.lock` printed no line.
Then the tests that hold both guest programs to their `program.txt` (with `scripts/env.sh` sourced, for `protoc`; the
output filtered to its test lines):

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
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
```
