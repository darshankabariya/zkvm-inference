# Record of milestone M24: a lighter verifier of the whole request in SP1's guest

**State, 8 Dec 2026: done; the exit test passed on the laptop, and SP1's step was timed on one L40S.** Milestone M24
is roadmap item 18 ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 13 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). The last step of a request with build B is
SP1's compressed proof of the whole request's verifier running in SP1's guest (`crates/tensor-model-guest`). M20
measured that verifier at 247,129,191 PGU of prover gas on the card's proof, with the input rows, and SP1's step at
43.179 s on one L40S. This milestone makes the verifier do less work in the guest, with the proof's bytes and what
is checked unchanged. Its exit: the gas, with the form of the lookup arguments and the piece, beside M20's; the
exit test of the whole request (`scripts/m19-exit-test.sh`) run again with the changed guest program; and SP1's step
timed on the card.

This record is the laptop's: the exit test's transcript and the trials. SP1's step on the L40S is in the run of
[`M22-card.md`](M22-card.md), made with this guest. No GPU-hour is this record's own. Only GPT-2 124M.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure, and no parameter is claimed to give any level of security. **A refused tamper case shows that
this change was refused, and nothing about changes that were not tried.** The gas is of SP1's executor: it is no
proving time, and a lower gas is set beside a proving time only where both were measured.

Every number below is graded:
- **measured**, with its command in the transcript, in the trials, or in `M22-card.md`;
- **derived** by `model/m24_guest.py` from the RESULT lines of this record, of M19's and of the cards' records.

Words used below. **Prover gas** (PGU) is SP1's own estimate of the work its prover has for a run of the guest; SP1's
executor reports it. **The input rows** are rows SP1's report leaves out, which `model/m19_full.py` adds (derived).
**The form** of a lookup argument is how it is laid out for the verifier: here one tree an argument, the form the
slice's verifier runs since Q35. **The piece** is the largest number of lookups one argument holds: 2^28 on the
cards, 2^25 on the laptop.

## What was found

**The gas fell to 0.646 of M20's, and SP1's step on the L40S to 0.680.** On the card's proof (a piece of 2^28, 27
lookup arguments and one sumcheck of a cut domain, one tree an argument; the proof is M20's byte for byte):

| The whole request's verifier in SP1's guest, on the card's proof | M19's guest (M20's record) | This guest | The second over the first | Grade |
|---|---|---|---|---|
| read | 4,257 | 4,111 | 0.966 | measured |
| claim: the public inputs and the statement | 61,244,369 | 21,327,772 | 0.348 | measured |
| lookup arguments | 19,595,677 | 19,852,327 | 1.013 | measured |
| zero-checks | 56,789,885 | 39,235,457 | 0.691 | measured |
| products | 12,106,070 | 4,359,750 | 0.360 | measured |
| batching | 51,475,543 | 28,971,544 | 0.563 | measured |
| opening of the request | 23,870,072 | 23,889,936 | 1.001 | measured |
| opening of R | 13,302,289 | 13,323,091 | 1.002 | measured |
| Every stage, as SP1 reports it, PGU | 238,388,162 | 150,963,988 | 0.633 | measured |
| With the input rows, PGU | 247,129,191 | 159,705,017 | 0.646 | derived |
| Over D-024's line of 3.00 x 10^8 PGU, in this form and at this piece | 0.82 | 0.53 | | derived |
| The guest's cycles | 243,663,461 | 128,804,099 | | measured |
| SP1's compressed proof of the guest's run on one L40S (two machines; the controls 1.604 s and 1.645 s) | 43.179 s | 29.369 s | 0.680 | measured |

- **The gas with its form**: 159,705,017 PGU with the input rows, in the form of one tree a lookup argument, at a
  piece of 2^28, for GPT-2 124M's full request of 512 + 512 tokens. In that form and at that piece it is 0.53 of
  D-024's line. At the laptop's piece of 2^25, where the statement has more lookup arguments, the same guest takes
  251,418,499 PGU with the input rows, where M19's guest took 350,877,066 (0.717).
- **Four changes, none to what is checked.** (1) The guest takes SP1's bump allocator, which hands memory out and
  never takes it back, in place of SP1's default one. (2) The whole request's verifier batches its claims with its
  own copy of the batching, which keeps the last 8 points it expanded: many claims are at the same point, and each
  expansion was made again. (3) The public inputs that are one-hot, a comparison or a shift are read from one table
  of the point, made once, in place of a product an entry. (4) The boxes of columns of one shape are made once and
  copied. The verifier of the slice and of the block (`crates/tensor/verify`, `crates/tensor/full`) is not changed,
  and their two guest programs are those of M15's and M17's records.
- **Each change's part** (measured on the laptop on M20's proof; the trials below): with one change taken out, the
  reported gas is 190,778,784 PGU without the bump allocator, 170,022,514 without the kept points, 159,508,291
  without the tables of the public inputs, and 161,386,225 without the copied boxes, where the guest as built gives
  150,963,988. The parts do not add up: each is measured with the three others in place.
- **How many points to keep.** 4, 16 and 64 in place of 8 give 156,012,586, 151,925,924 and 156,710,380 PGU: 8 is
  the least of the four tried. The search of the kept points is a loop, so a longer list costs more than it saves.
- **Not done: fewer lookup arguments.** Item 18 named two ways, fewer lookup arguments (27 at a piece of 2^28, where
  item 14's plan counted 14) or a lighter verifier. The lookup arguments' stage is 19,852,327 PGU of the
  150,963,988: halving the arguments could save at most that stage's half, and it would change the statement, the
  prover on the card and the proof's bytes. The lighter verifier took 87,424,174 PGU off the reported gas with the
  proof unchanged (derived), so the first way was left.
- **SP1's step fell less than the gas**: 0.680 of M20's time for 0.633 of its reported gas, on two machines, the second's
  control 1.026 times the first's (derived). The reported gas a second of SP1's step was 5,520,928 PGU in M20's run and
  5,140,250 in this one (derived): part of SP1's step does not shrink with the guest's run.
- **The exit test passed** (`scripts/m19-exit-test.sh`, the transcript below, 3,242 s on the laptop, exit code 0).
  The whole request's guest program is a new one: 857,296 bytes, SHA-256 `aecc1086…1371`, verifying key
  `0x000e8c89…d8a6`, where M19's was 845,752 bytes with the key `0x006026f0…83f5`. Both requests (512 + 512 tokens
  at a piece of 2^25, and M18's 16 + 16 at 2^22) were proved on the CPU, accepted natively and by the guest at each
  of its eight stops with exit code 0, the public values the claim, C and the sizes.
- **The 47 tamper cases** were each refused natively and in the guest, with exit code 1, no public values, and the
  file and the message of its reason word for word. This shows that these 47 changes were refused, and nothing
  about changes that were not tried. The lines the cases record in `model/src/verify.rs` moved with the code; the
  messages are M19's.
- **Neither recorded program changed**: no line under `crates/guest`, `crates/guest-gemma3`, `crates/model`,
  `crates/gemma3`, `crates/claim` or `crates/check` differs from `main`, and the tests that hold both guest programs
  to their `program.txt` pass (the section after the transcript).
- **No security claim**, as above.

## What was not measured, and what is left open

- **The bump allocator never frees.** The guest's run ended on both requests and at both pieces, so its memory was
  enough there; how much of the guest's memory a run takes was not measured, and a larger statement could run out,
  which would end the guest with a panic and no proof.
- **The gas is an estimate of SP1's executor**, not a proving time. SP1's step was timed once on each card, on
  another machine than M20's or M21's.
- **One build of each trial**, each a temporary change of the working tree that was not committed; the guest
  program of each is named by its SHA-256 in its line.
- **Where the guest's cycles went before the change** was read once with SP1's profiler in a temporary build
  (`research/evidence/sp1-findings.md`, H23): a sampled profile, not a figure of this record. The trial without the
  bump allocator is the measurement.
- **Fewer lookup arguments**, and the verifier of the lookup arguments, the zero-checks and the openings, which are
  now most of the gas.
- **The tamper cases** are on M18's request at a piece of 2^22, and on the laptop's proofs; none was tried on a
  card's proof.
- **Gemma 3 270M**: build B's verifier is written for GPT-2 124M only.
- **No security claim**, as above.

## What was built

| Part | Where | What it is |
|---|---|---|
| The allocator | `crates/tensor-model-guest/Cargo.toml` | the feature `bump` of `sp1-zkvm` 6.10.0 (read at that version: `research/evidence/sp1-findings.md`, H23) |
| The batching with kept points | `crates/tensor/model/src/verify.rs` (`KEPT`, the model's own batching) | the batching of `crates/tensor/verify`, which the slice's and the block's guests keep, copied for the whole request's verifier with a list of the last 8 points expanded |
| The public inputs from tables | `crates/tensor/model/src/pubs.rs` (`eq_all`, `below_all`) | the one-hot, the comparison and the shift read from one table of the point |
| The boxes made once | `crates/tensor/model/src/gpt2.rs` (`ccols`) | the boxes of the first column of a shape copied for the others, each with its own segment |
| The figures | `model/m24_guest.py`, `tests/stage4/test_m24_guest.py` | this record against M19's and the cards' |

The verifier checks what it checked: the tests of `crates/tensor/model-prove` (a changed word at each place refused,
the 47 tamper cases natively) and of `crates/tensor-host` (the 47 cases in the guest, each for its reason) pass in
the transcript.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the command
  `tensor` of `crates/tensor-host/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m24_guest.py` reads them as `model/m19_full.py` reads M19's, and refuses a record whose
  figures do not hold together (`tests/stage4/test_m24_guest.py`).
- **The transcript's last step** is the output of `model/m19_full.py` on this run: M19's figures of this guest, with
  the full request's time on the laptop's CPU, which this milestone did not set out to change.
- **TRIAL lines**, after the transcript: one build of the guest each, run in SP1's executor on M20's proof
  (`tensor model-guest out/gpt2-int.bin full.claim full.proof`, the last stage's line): what the build is, the
  guest's cycles, the gas SP1 reports, the exit code, and the SHA-256 of that build's guest program.
- **The commit.** The run was made at commit `9eac70c`, with the crates, the script and the exit test as committed.

## Transcript

The whole output of `scripts/m19-exit-test.sh`, run once on the development machine in 3,242 s; it ended with exit
code 0.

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
9eac70c
$ git status --porcelain -- crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-model-guest crates/tensor-host model/m19_full.py scripts/m19-exit-test.sh
(no line: these files are those of the commit)
$ sha256sum out/gpt2-int.bin tests/requests/gpt2-512x512.txt tests/requests/gpt2-16x16.txt
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
18380e9e73a344ae8572c406fce2d38adb3527f89af78b5558793e2b38d64753  tests/requests/gpt2-512x512.txt
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt

## Build crates/tensor: the slice's, the block's and the whole model's prover and verifier, no SP1
$ (cd crates/tensor && cargo build --release --locked)
    Finished `release` profile [optimized] target(s) in 4.29s

## Tests of crates/tensor: the slice's; the block's; the whole model's on synth-a and synth-b, its witness equal to crates/model's, verified at the smallest piece, which cuts domains across arguments, and at the piece of the tables' sides, a changed word at each place refused, the tamper cases refused natively, and the mapped store and the streamed batching giving the proof made in memory
$ (cd crates/tensor && cargo test --release --locked)
test small::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
test circuit::tests::a_public_value_is_its_own_extension ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_constants_are_crates_models ... ok
test a_changed_word_is_refused ... ok
test a_block_of_synth_b_with_padding_verifies ... ok
test a_block_of_synth_a_verifies ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.02s
test every_case_is_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.22s
test gpt2::tests::gpt2s_identifier ... ok
test circuit::tests::sides_are_cut_by_their_binary_digits ... ok
test circuit::tests::a_column_is_the_sum_of_its_boxes ... ok
test claim::tests::a_claim_reads_back ... ok
test circuit::tests::the_squares_cover_the_lower_triangle_once ... ok
test circuit::tests::a_column_finds_its_places_in_its_boxes ... ok
test pubs::tests::each_value_is_its_own_extension ... ok
test gpt2::tests::an_indicator_whose_factors_share_a_variable_is_refused - should panic ... ok
test gpt2::tests::r_holds_every_value_of_the_file_once ... ok
test gpt2::tests::no_lookup_reads_a_products_output ... ok
test gpt2::tests::the_whole_model_holds_together ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test commit::tests::a_stores_columns_are_its_laid_vector ... ok
test commit::tests::the_opening_writes_what_the_first_slices_writes ... ok
test witness::tests::rows_are_direct ... ok
test commit::tests::the_batching_writes_what_the_first_slices_writes ... ok
test store::tests::values_whose_pages_go_back_are_read_again_from_the_file ... ok
test commit::tests::the_commitment_is_the_first_slices_at_any_number_of_columns ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test gpt2_16x16_with_the_stand_in ... ignored
test the_claim_is_crates_claims_but_for_the_version_and_the_mode ... ok
test a_reply_that_is_not_the_models_is_refused_by_the_witness ... ok
test one_argument_and_the_largest_piece_verify_too ... ok
test a_mapped_store_and_a_streamed_batching_give_the_same_proof ... ok
test a_whole_request_of_each_synthetic_model_verifies ... ok
test a_changed_word_at_each_place_is_refused ... ok
test every_tamper_case_is_refused_for_its_reason ... ok
test result: ok. 7 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 12.48s
test poly::tests::the_table_and_the_folds_agree_with_the_definition ... ok
test ntt::tests::the_codeword_holds_the_multilinear_polynomial ... ok
test slice::tests::a_slice_file_reads_back_as_written ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test every_check_of_the_verifier_fires_and_no_moved_word_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.92s
test an_honest_proof_is_accepted_and_changes_to_it_are_refused ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.34s
test field::tests::signed_integers ... ok
test field::tests::seven_is_not_a_square_and_the_roots_have_their_order ... ok
test layout::tests::segments_are_aligned_and_the_sizes_are_the_slices ... ok
test field::tests::two_to_the_128_modulo_g ... ok
test sponge::tests::a_second_challenge_permutes_again ... ok
test tables::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
test field::tests::inverses ... ok
test sponge::tests::a_path_leads_to_its_root ... ok
test field::tests::extension_product_is_the_schoolbook_one ... ok
test tables::tests::shared_high_factors_are_each_segments_own ... ok
test sumcheck::tests::interpolation_is_evaluation ... ok
test field::tests::base_arithmetic_against_remainders ... ok
test field::tests::inner_base_is_the_sum_of_reduced_products ... ok
test tables::tests::the_range_table_in_short_form ... ok
test result: ok. 14 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## Build crates/tensor-host, and the guest programs crates/tensor-guest, crates/tensor-full-guest and crates/tensor-model-guest through its build.rs
$ (cd crates/tensor-host && cargo build --release --locked)
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-guest built at 2026-12-08 23:56:48
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-full-guest built at 2026-12-08 23:56:48
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-model-guest built at 2026-12-08 23:56:58
    Finished `release` profile [optimized] target(s) in 0.16s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of crates/tensor-host: the slice's guest (M15); the block's guest (M17); the whole model's guest on synth-b at its smallest piece, accepted, and each tamper case refused in it for its reason
$ (cd crates/tensor-host && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_block_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.76s
test the_units_run_and_agree_with_the_native_computation ... ok
test the_guest_accepts_a_proof_and_refuses_changed_ones ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.28s
test the_request_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 24.34s
test every_tamper_case_is_refused_for_its_reason_natively_and_in_the_guest ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 43.45s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest programs: the slice's, as M15's record after Q35 has it; the block's, as M17's record has it; and the whole model's, a program of its own with its own key
$ <repo>/crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ <repo>/crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9
$ <repo>/crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=857296 sha256=aecc1086a667e3088b4ff5167c41d982f763d36e299352426662c3e70c391371 vkey=0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6

## GPT-2 124M laid out at each number of positions, half of them the reply, without a witness
$ <repo>/crates/tensor-host/target/release/tensor model-sizes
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

## R of the whole weights file: the file checked by crates/model, every array laid out, committed
$ <repo>/crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 elements=134217728 log_n=27 columns=8 values_s=0.230 commit_s=15.523 peak_rss_MB=5174.0 sizes=12,768,12,6,3072,50257,1024,22528,14
       16.00 real       131.26 user        58.46 sys
          5174018048  maximum resident set size
                   0  swaps
          4437659728  peak memory footprint

## Step 1, the control: M15's slice at 1,024 positions, its data and its proof
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 10 out/m19/slice-1024.bin
RESULT data T=1024 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=fa1233dbb520dfcb0eb9da4e2b5630a45c87c6faff08d322a95e65019a02a2e2 u_checked=yes
RESULT swapouts run=control when=before pages=1025697
$ <repo>/crates/tensor-host/target/release/tensor prove out/m19/slice-1024.bin out/m19/slice-proof-1024.bin
RESULT phase T=1024 phase="commitment of the request" seconds=10.694
RESULT phase T=1024 phase="lookup argument" seconds=2.030
RESULT phase T=1024 phase="zero-check" seconds=1.000
RESULT phase T=1024 phase="matrix product" seconds=0.001
RESULT phase T=1024 phase="batching" seconds=0.426
RESULT phase T=1024 phase="opening of the request" seconds=3.271
RESULT phase T=1024 phase="opening of R" seconds=1.709
RESULT prove T=1024 threads=14 commit_R_s=3.606 witness_s=0.283 proof_s=19.156 request_s=19.440 verify_native_s=0.095 proof_bytes=4082824 peak_rss_MB=10814.3 peak_rss_after_R_MB=1393.9 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       23.18 real       240.85 user        41.22 sys
         10814275584  maximum resident set size
                   0  swaps
          9569329384  peak memory footprint
RESULT swapouts run=control when=after pages=1025697

## Step 2, the full request at a piece of 2^25: the witness from the integer model, R, the proof, the claim, the verifier natively; the cells and the products' outputs in files of out/m19/store, mapped into memory
RESULT free run=request1024 pages_free=663415 pages_inactive=291767 pages_speculative=1667 swap_used="7890.38M"
RESULT swapouts run=request1024 when=before pages=1025697
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt 25 out/m19/request-1024-25.proof out/m19/request-1024-25.claim out/m19/store
RESULT model_witness T=1024 piece=25 part="the forward pass of crates/model" seconds=0.796
RESULT model_witness T=1024 piece=25 part="the cells and the products' outputs" seconds=359.938
RESULT model_witness T=1024 piece=25 part="the uses of the tables' rows" seconds=69.563
RESULT model_witness T=1024 piece=25 part="the table of exceptions" seconds=0.007
RESULT model_phase T=1024 piece=25 phase="commitment of the request" seconds=292.177
RESULT model_phase T=1024 piece=25 phase="the trees' leaves" seconds=104.738
RESULT model_phase T=1024 piece=25 phase="lookup arguments" seconds=156.562
RESULT model_phase T=1024 piece=25 phase="zero-checks" seconds=420.338
RESULT model_phase T=1024 piece=25 phase="products" seconds=4.910
RESULT model_phase T=1024 piece=25 phase="batching" seconds=342.027
RESULT model_phase T=1024 piece=25 phase="opening of the request" seconds=331.032
RESULT model_phase T=1024 piece=25 phase="opening of R" seconds=15.355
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
RESULT model_prove T=1024 P=512 R=512 piece=25 threads=14 store=mapped cells_elements=3524378227 outputs_elements=396886528 R_values_s=0.227 witness_s=430.311 commit_R_s=15.461 proof_s=1667.170 request_s=2097.481 verify_native_s=0.265 proof_bytes=9638768 peak_rss_MB=9733.7 peak_rss_after_witness_MB=9329.6 peak_rss_after_R_MB=9329.6
RESULT model_sizes T=1024 piece=25 domains=198 products=102 arguments=180 cut_sumchecks=105 zero_values=12014 cut_values=2963 cut_values_every_input=16983 leaves=5291248833 request_used=3524398702 request_log_n=32 request_columns=211 r_used=124663300 r_log_n=27 r_columns=8 log_e=12 exceptions=3793 rows_used_range=131071 rows_used_gelu=14010 rows_used_small=42 rows_used_exp=22528
RESULT model_claim T=1024 piece=25 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
     2113.76 real      8929.94 user      4591.47 sys
          9733668864  maximum resident set size
                   0  swaps
          7567832248  peak memory footprint
RESULT swapouts run=request1024 when=after pages=1025697

## Step 3, the full request's verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m19/request-1024-25.claim out/m19/request-1024-25.proof
RESULT model_guest T=1024 stop=0 stage="read" exit=0 cycles=1321 gas=4111 gas_of_stage=4111 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=1024 stop=1 stage="claim" exit=0 cycles=17613265 gas=21331883 gas_of_stage=21327772 poseidon2=261 sha_compress=8 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=1024 stop=2 stage="lookup arguments" exit=0 cycles=104813987 gas=105410101 gas_of_stage=84078218 poseidon2=184026 sha_compress=8 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=1024 stop=3 stage="zero-checks" exit=0 cycles=153340747 gas=160480943 gas_of_stage=55070842 poseidon2=225367 sha_compress=8 public_values_bytes=0 wall_s=2.5
RESULT model_guest T=1024 stop=4 stage="products" exit=0 cycles=157391060 gas=164840694 gas_of_stage=4359751 poseidon2=229321 sha_compress=8 public_values_bytes=0 wall_s=2.6
RESULT model_guest T=1024 stop=5 stage="batching" exit=0 cycles=190275221 gas=200824754 gas_of_stage=35984060 poseidon2=229499 sha_compress=8 public_values_bytes=0 wall_s=3.1
RESULT model_guest T=1024 stop=6 stage="opening of the request" exit=0 cycles=206640369 gas=224714367 gas_of_stage=23889613 poseidon2=300873 sha_compress=10970 public_values_bytes=0 wall_s=3.4
RESULT model_guest T=1024 stop=7 stage="opening of R" exit=0 cycles=218025903 gas=238039465 gas_of_stage=13325098 poseidon2=372247 sha_compress=11848 public_values_bytes=4266 wall_s=3.7
RESULT model_guest public_values_bytes=4266 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000000020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f0c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000

## Step 4, M18's request at a piece of 2^22, where the logits' lookups are cut across arguments: the proof, the verifier natively and as SP1's guest
RESULT swapouts run=request32 when=before pages=1025697
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m19/request-32-22.proof out/m19/request-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.040
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.114
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.072
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.885
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.164
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=3.153
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.179
RESULT model_phase T=32 piece=22 phase="products" seconds=0.756
RESULT model_phase T=32 piece=22 phase="batching" seconds=4.030
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.786
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=14.184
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.211 witness_s=1.229 commit_R_s=15.459 proof_s=48.144 request_s=49.372 verify_native_s=0.132 proof_bytes=5252896 peak_rss_MB=7676.1 peak_rss_after_witness_MB=2430.3 peak_rss_after_R_MB=5920.6
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       65.44 real       482.27 user       247.77 sys
          7676116992  maximum resident set size
                   0  swaps
          6043457536  peak memory footprint
RESULT swapouts run=request32 when=after pages=1025697
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m19/request-32-22.claim out/m19/request-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1321 gas=4111 gas_of_stage=4111 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13184819 gas=16502916 gas_of_stage=16498805 poseidon2=13 sha_compress=8 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27008843 gas=30442979 gas_of_stage=13940063 poseidon2=24520 sha_compress=8 public_values_bytes=0 wall_s=0.4
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55009001 gas=62206290 gas_of_stage=31763311 poseidon2=46046 sha_compress=8 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57528051 gas=65019142 gas_of_stage=2812852 poseidon2=49775 sha_compress=8 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81158680 gas=90569784 gas_of_stage=25550642 poseidon2=49935 sha_compress=8 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92262553 gas=103387746 gas_of_stage=12817962 poseidon2=121309 sha_compress=414 public_values_bytes=0 wall_s=1.5
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=103633446 gas=116661851 gas_of_stage=13274105 poseidon2=192683 sha_compress=1230 public_values_bytes=298 wall_s=1.8
RESULT model_guest public_values_bytes=298 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000

## Step 5: the tamper cases at a piece of 2^22, natively and in the guest
$ <repo>/crates/tensor-host/target/release/tensor model-tamper out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22
RESULT model_tamper made=47 cases_s=770.0
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:479:5" message="proof reader: the proof's version is not 5" expected="proof reader: the proof's version is not 5" native="proof reader: the proof's version is not 5" gas=10481 witness="" change="the proof's version is 4, M18's"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:482:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=10503 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:483:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=10575 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:286:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=17488491 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:484:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=10632 witness="" change="202 queries"
RESULT model_tamper case=6 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:111:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=18820042 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=7 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:125:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=18821199 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=8 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=18821775 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=9 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:125:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=18828027 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=10 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:321:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=28588430 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=11 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:321:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=30445718 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=12 name="zero round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=61474085 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=13 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:387:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=61727831 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=14 name="cut round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=61941338 witness="" change="a round of a cut domain's sumcheck at a further argument's point (logits) + 1"
RESULT model_tamper case=15 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:387:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=62062970 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (logits) + 1"
RESULT model_tamper case=16 name="product round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=64860604 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=17 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:418:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=64889311 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=18 name="batch round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=74918400 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=19 name="row" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=90619622 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=20 name="R's path" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=103441255 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=21 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=116660086 witness="" change="a word after the proof"
RESULT model_tamper case=22 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=116659458 witness="" change="the proof's last word removed"
RESULT model_tamper case=23 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=18821775 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=24 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:475:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=8762 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=25 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:475:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=8802 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=26 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:475:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=10274 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=27 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:486:74" message="the claim: the semantics identifier is not intgpt2-v1" expected="the claim: the semantics identifier is not intgpt2-v1" native="the claim: the semantics identifier is not intgpt2-v1" gas=10705 witness="" change="the semantics identifier intgpt2-v2"
RESULT model_tamper case=28 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:486:74" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=11709 witness="" change="the request twice in one claim"
RESULT model_tamper case=29 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:486:74" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=10955 witness="" change="the prompt's first token removed"
RESULT model_tamper case=30 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:486:74" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=10968 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=31 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=18821775 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=32 name="embedding" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=30570785 witness="relation 1 of embed is not zero at index 0; relation 5 of ln1 rows is not zero at index 0; relation 0 of ln1 is not zero at index 0; relation 3 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=33 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=62328003 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=34 name="weight" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=31519364 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=35 name="later" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=31519365 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=36 name="residual" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=32212150 witness="relation 1 of r1 is not zero at index 0; relation 5 of ln2 rows is not zero at index 0; relation 0 of ln2 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=37 name="product output" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=62429966 witness="" change="the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=38 name="LayerNorm" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=30910408 witness="relation 5 of ln1 is not zero at index 0" change="the first LayerNorm's output of block 0 + 1 at index 0"
RESULT model_tamper case=39 name="shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:299:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=27748941 witness="relation 3 of ln1 rows is not zero at index 0; relation 3 of ln1 is not zero at index 0; relation 3 of ln1 is not zero at index 1; lookup 11 of ln1 at index 1: 765 is not below 2^9; relation 3 of ln1 is not zero at index 2; relation 3 of ln1 is not zero at index 3; lookup 11 of ln1 at index 3: 582 is not below 2^9; relation 3 of ln1 is not zero at index 4" change="the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it"
RESULT model_tamper case=40 name="GELU's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:299:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=27748941 witness="relation 5 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (8175, 18446744069414583785) is not a row of Gelu" change="GELU's value + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=41 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:299:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=27748941 witness="lookup 2 of q at index 0: 73410 is not below 2^16" change="a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=42 name="last block" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=60967336 witness="relation 1 of r2 is not zero at index 0" change="the residual after block 11's MLP + 1 at its first element"
RESULT model_tamper case=43 name="logit" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=61474084 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=44 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:299:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=27748941 witness="lookup 9 of logits at index 983040: 281474976645110 is not below 2^16; lookup 9 of logits at index 983041: 281474976645111 is not below 2^16; lookup 9 of logits at index 983046: 281474976645116 is not below 2^16; lookup 9 of logits at index 983047: 281474976645118 is not below 2^16; lookup 9 of logits at index 983048: 281474976645117 is not below 2^16; lookup 9 of logits at index 983049: 281474976645119 is not below 2^16; lookup 9 of logits at index 983051: 281474976645107 is not below 2^16; lookup 9 of logits at index 983052: 281474976645113 is not below 2^16" change="the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=45 name="GELU" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=103438524 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=46 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:299:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=27748941 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=47 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:299:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=27748941 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper made=47 refused=47

## Step 6: the derived figures, from the RESULT lines above
$ python3 -I model/m19_full.py <log of this run>
== 1. the run (measured): Apple M4 Pro, 14 CPUs, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1
   the slice's guest program: the program of research/runs/M15-q35-rerun.md, unchanged; the block's: the program of research/runs/M17-block.md, unchanged
   the whole model's guest program (crates/tensor-model-guest): 857,296 bytes, SHA-256 aecc1086a667e3088b4ff5167c41d982f763d36e299352426662c3e70c391371, key 0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6
   the full request: 512 + 512 tokens; M18's: 16 + 16; their commitment, the weights file's SHA-256, 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
== 2. GPT-2 124M laid out (derived by `tensor model-sizes`; half the positions the reply; one row of exceptions); a domain whose lookups are more than a piece is cut across arguments, one lookup whole in one
       2 positions:      4,840,363 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 1 (0), 1 (0), 1 (0); the request      3,939,486 elements (1 column(s) of 2^24)
       4 positions:      9,702,033 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 1 (0), 1 (0), 1 (0); the request      7,706,377 elements (1 column(s) of 2^24)
       8 positions:     19,489,885 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 2 (0), 1 (0), 1 (0); the request     15,279,327 elements (1 column(s) of 2^24)
      16 positions:     39,323,637 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 3 (0), 1 (0), 1 (0); the request     30,572,107 elements (2 column(s) of 2^24)
      32 positions:     80,023,333 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 5 (0), 2 (0), 1 (0); the request     61,745,187 elements (4 column(s) of 2^24)
      64 positions:    165,551,493 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 14 (1), 3 (0), 1 (0); the request    126,441,427 elements (8 column(s) of 2^24)
     128 positions:    353,122,885 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 27 (2), 6 (0), 2 (0); the request    265,234,227 elements (16 column(s) of 2^24)
     256 positions:    794,325,957 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 66 (16), 14 (1), 3 (0); the request    580,421,107 elements (35 column(s) of 2^24)
     512 positions:  1,940,973,253 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 132 (69), 39 (2), 8 (0); the request  1,361,199,987 elements (82 column(s) of 2^24)
   1,024 positions:  5,291,232,453 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: none (none), 102 (52), 27 (1); the request  3,524,378,227 elements (211 column(s) of 2^24)
   the full request: 5,291,232,453 leaves, each lookup over its domain's padded side, where section 3 of the note counts 3,262,477,312 lookups, inside the boxes: 1.62 times (derived)
== 3. R of the whole weights file (measured)
   R = 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777: 134,217,728 elements, committed in 15.52 s; peak 5.17 GB resident
== 4. the control: M15's slice at 1,024 positions proved again just before the full request (measured)
   19.440 s here; 20.703 s in research/runs/M15-q35-rerun.md: 0.94 times, the same slice on the same laptop
== 5. the full request on the laptop's CPU, at a piece of 2^25 (measured; it predicts no GPU)
   the witness 430.3 s, the proof 1667.2 s: the request 2097.5 s = 35.0 minutes = 107.9 times the control (derived); R committed once a model in 15.46 s; 14 threads; the proof 9,638,768 bytes, verified natively in 0.265 s
   before it the machine left 15.68 GB free, inactive or speculative, with 7890.38M of swap in use; its peak memory: 7.57 GB of footprint and 9.73 GB resident (/usr/bin/time -l; resident counts the pages of the mapped files); the machine's swap-outs over it: 0.00 GB
   198 domains, 102 products, 5,291,248,833 leaves of lookups in 180 arguments, 105 sumchecks of cut domains; the request 3,524,398,702 elements (2^32, 211 columns), R 124,663,300; exceptions 3793 (2^12 rows); rows of the tables used: ranges 131,071, GELU 14,010, the small table 42, EXP 22,528
   the mapped files: the request's cells, 3,524,378,227 elements, and the products' outputs, 396,886,528, at 8 bytes an element: 31.4 GB on disk while the prover runs (derived)
   the values the sumchecks over domains give: the zero-checks 12,014, the 105 sumchecks of cut domains 2,963, those of the inputs their lookups read, where every input but a product's output would be 16,983 (counted by the prover on its statement)
   never held whole (derived): the request's codeword at rate 1/2, 211 columns of 2^25 elements, 56.6 GB, hashed eight columns at a time; the batching's vector in the extension, 2^32 elements, 68.7 GB, streamed column by column until it is folded to 2^26, 1.07 GB
   by phase, measured beside the plan's projection at 2^25 (model/item14_plan.py, from M15's slice; projected):
      witness                       430.3 s measured,     22.3 s projected,  19.34 times
      commitment of the request     292.2 s measured,    649.2 s projected,   0.45 times
      lookup argument               261.3 s measured,    323.7 s projected,   0.81 times
      zero-check                    420.3 s measured,     74.4 s projected,   5.65 times
      matrix product                  4.9 s measured,      0.2 s projected,  23.74 times
      batching                      342.0 s measured,     31.9 s projected,  10.72 times
      opening of the request        331.0 s measured,    207.5 s projected,   1.60 times
      opening of R                   15.4 s measured,     27.5 s projected,   0.56 times
      in all                       2097.4 s measured,   1336.7 s projected,   1.57 times
   the plan's arguments at 2^25: 105 (projected, section 3's lookups in boxes); the statement's: 180 (derived, each lookup over its domain's padded side)
   the lookup phases (the trees' leaves, lookup arguments) took 261.3 s of the proof's 1667.2 s (16%); if their time is in proportion to the leaves (an assumption: each argument is padded to a power of two), leaves laid box by box, as section 3 counts the lookups, would take 100.2 s less, 6% of the proof (derived)
== 6. the full request's verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)
   one tree an argument (Q35), a domain whose lookups are more than a piece cut across arguments, a piece of 2^25, 180 arguments: read 4,111; claim 21,327,772; lookup arguments 84,078,218; zero-checks 55,070,842; products 4,359,751; batching 35,984,060; opening of the request 23,889,613; opening of R 13,325,098
      in all 238,039,465 PGU reported, 218,025,903 cycles, 372,247 calls of Poseidon2; with the input rows SP1's report leaves out (9,643,002 bytes at 1.387 PGU a byte, derived): 251,418,499 PGU = 2.51 x 10^8, 0.84 of D-024's line (3.00 x 10^8 PGU), in this form and at this piece; the claim's stage, which builds GPT-2's statement, 8% of it
      the plan's projection at 2^25: 176,226,134 PGU = 1.76 x 10^8, the proof 8.58 MB (projected); measured 1.43 times it, the proof 1.12 times
      SP1's own part at M12's rate (projected, a time of M12's third machine): 30.53 s
   the zero-checks (Q36), with the 105 sumchecks of cut domains in the same stage: 55,070,842 PGU measured, 21.9% of the guest's gas; section 4's price at 2^25, 6,733 rounds of degree 6 at M15's unit after Q35 (model/stage4_b.py): 17,359,276 PGU (derived); measured over price 3.17, where M17 measured 3.55 for one block at 16 positions and 3.15 for one block at 128 positions
   public values: the claim's 4162 bytes as this script encodes SPEC-0001's section 10 again from the request file and R, then C and the nine sizes (4266 bytes)
== 7. M18's request at a piece of 2^22, which cuts the logits across arguments (measured)
   27 arguments, 2 sumchecks of cut domains; the request 49.37 s; the proof 5,252,896 bytes, accepted natively and by the guest: 116,661,851 PGU reported, 123,950,269 PGU with the input rows
== 8. the tamper cases (measured: natively and in the guest, on M18's request at a piece of 2^22)
   47 of 47 refused, each with exit code 1, no public values, and its message and file word for word
    1 version: the proof's version is 4, M18's: model/src/verify.rs:479:5, "proof reader: the proof's version is not 5"
    2 sizes: log2 of the exceptions' rows is 21: model/src/verify.rs:482:5, "proof reader: the proof's sizes are out of range"
    3 piece: the piece is 2^29: model/src/verify.rs:483:5, "proof reader: the piece is above 2^28 or below a lookup's leaves"
    4 small piece: the piece is 2^1, below a lookup's leaves: model/src/verify.rs:286:42, "proof reader: the piece is above 2^28 or below a lookup's leaves"
    5 queries: 202 queries: model/src/verify.rs:484:5, "proof reader: the proof does not have the parameters' number of queries"
    6 denominator: the first lookup argument's root: its denominator 0: model/src/verify.rs:111:5, 'lookup argument: a denominator is zero'
    7 root: the first lookup argument's root: its numerator + 1: model/src/verify.rs:125:9, 'lookup argument: a layer does not match its claim'
    8 gkr round: a round of the first lookup argument's second layer + 1: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
    9 gkr layer: the values of the first lookup argument's third layer + 1: model/src/verify.rs:125:9, 'lookup argument: a layer does not match its claim'
   10 leaf: a lookup's value at its argument's point + 1: model/src/verify.rs:321:9, 'lookup argument: a leaf does not match the values given at the point'
   11 side: the count of the table of ranges at the sides' point + 1: model/src/verify.rs:321:9, 'lookup argument: a leaf does not match the values given at the point'
   12 zero round: a round of the logits' zero-check + 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   13 zero: an input of the logits at the zero-check's point + 1: model/src/verify.rs:387:13, 'zero-check: the relations do not hold at the point'
   14 cut round: a round of a cut domain's sumcheck at a further argument's point (logits) + 1: verify/src/sumcheck.rs:86:5, 'lookups of a cut domain: a round does not sum to its claim'
   15 cut: the value a range lookup of a cut domain reads at a further argument's point (logits) + 1: model/src/verify.rs:387:13, 'lookups of a cut domain: the leaves do not hold at the point'
   16 product round: a round of the head's product + 1: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   17 product: an operand of the head's product at its point + 1: model/src/verify.rs:418:9, 'matrix product: the last round is not the product of the operands'
   18 batch round: a round of the request's batching + 1: verify/src/sumcheck.rs:86:5, 'batching of the request: a round does not sum to its claim'
   19 row: a row of the request's first query + 1: verify/src/verifier.rs:272:9, "opening of the request: a row's path does not lead to the root"
   20 R's path: a digest of the path of R's first query + 1: verify/src/verifier.rs:272:9, "opening of R: a row's path does not lead to the root"
   21 after: a word after the proof: verify/src/reader.rs:77:9, 'proof reader: bytes after the proof'
   22 early: the proof's last word removed: verify/src/reader.rs:35:9, 'proof reader: the proof ends early'
   23 wrong R: the claim's R with one bit changed: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
   24 claim's version: the claim's version is 2, the recorded programs' claim's: model/src/verify.rs:475:63, 'the claim: the version is not 3'
   25 mode: the claim's mode is 1, the recorded programs' checked mode: model/src/verify.rs:475:63, "the claim: the mode is not build B's"
   26 trailing: a byte after the claim's last reply token: model/src/verify.rs:475:63, 'the claim: bytes follow the last reply token'
   27 semantics: the semantics identifier intgpt2-v2: model/src/verify.rs:486:74, 'the claim: the semantics identifier is not intgpt2-v1'
   28 two requests: the request twice in one claim: model/src/verify.rs:486:74, 'the claim: this build proves one request'
   29 shape: the prompt's first token removed: model/src/verify.rs:486:74, "the claim: the prompt and the reply are not of this build's sizes"
   30 token: the prompt's first token is the vocabulary's size: model/src/verify.rs:486:74, "the claim: a token is not below the vocabulary's size"
   31 reply in the claim: the claim's last reply token + 1, the proof made for the reply of the model: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
   32 embedding: the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   33 token's multiplier: the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   34 weight: the attention weight of position 0 in row 31 of head 0 of block 0 + 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   35 later: an attention weight of 1 from row 0 to position 1 of head 0 of block 0: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   36 residual: the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   37 product output: the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   38 LayerNorm: the first LayerNorm's output of block 0 + 1 at index 0: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   39 shift: the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it: model/src/verify.rs:299:5, 'lookup argument: the lookups and the tables do not balance'
   40 GELU's lookup: GELU's value + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table: model/src/verify.rs:299:5, 'lookup argument: the lookups and the tables do not balance'
   41 range: a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more: model/src/verify.rs:299:5, 'lookup argument: the lookups and the tables do not balance'
   42 last block: the residual after block 11's MLP + 1 at its first element: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   43 logit: the logit of token 0 before the first reply token + 1, its difference to the largest following it: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   44 reply: the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row: model/src/verify.rs:299:5, 'lookup argument: the lookups and the tables do not balance'
   45 GELU: GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R: verify/src/verifier.rs:272:9, "opening of R: a row's path does not lead to the root"
   46 exception: the first exception's value + 1 in the table of exceptions: model/src/verify.rs:299:5, 'lookup argument: the lookups and the tables do not balance'
   47 count: the count of row 1 of the table of ranges + 1: model/src/verify.rs:299:5, 'lookup argument: the lookups and the tables do not balance'
   A refused case shows that this change was refused, and nothing about changes that were not tried

wall time of this script: 3242 s
```

## The two recorded programs, after the exit test

Run on the same machine after the transcript, at the same commit, to show that neither recorded program changed
(`CLAUDE.md`, "The two guest programs"). `git diff origin/main` (at `040778a`) over `crates/guest`,
`crates/guest-gemma3`, `crates/model`, `crates/gemma3`, `crates/claim`, `crates/check`, `crates/verifier`,
`crates/verifier-gemma3`, `crates/sp1`, `programs`, the top-level `Cargo.toml` and `Cargo.lock` printed no line,
and none over `crates/tensor/verify`, `crates/tensor/full`, `crates/tensor-guest` and `crates/tensor-full-guest`.
Then the tests that hold both guest programs to their `program.txt` (with `scripts/env.sh` sourced, for `protoc`;
the output filtered to its test lines):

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
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.71s
test the_guest_reaches_its_crates_through_links_inside_its_workspace ... ok
test the_guest_workspace_repeats_the_package_keys_of_the_top_level_workspace ... ok
test the_guest_program_names_its_sources_the_fixed_way ... ok
test the_program_line_names_the_program_this_crate_runs ... ok
test the_guest_program_holds_no_path_of_this_machine ... ok
test the_program_file_of_the_verifier_is_what_this_build_gives ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.85s
```

## The trials

Each line is one build of the whole request's guest, a temporary change of the working tree at commit `9eac70c`
that was not committed, run on the laptop on M20's proof (`research/runs/M20-card.md`, the proof every card's run
since gave again byte for byte). The first is the guest as committed.

```
TRIAL what="this guest" cycles=128804099 gas=150963988 exit=0 program_sha256=aecc1086a667e3088b4ff5167c41d982f763d36e299352426662c3e70c391371
TRIAL what="this guest with SP1's default allocator in place of the bump allocator" cycles=188215823 gas=190778784 exit=0 program_sha256=a95a18aa9c8872e59323577675c0a01c34ee1bd26a14c0a038490d5eb0534e94
TRIAL what="this guest with the batching of crates/tensor/verify, which keeps no point" cycles=150866539 gas=170022514 exit=0 program_sha256=da2dcececd89cb254d3627d167c044587a007ed590b020829a9f8627f93ade65
TRIAL what="this guest with the public inputs read entry by entry" cycles=138865428 gas=159508291 exit=0 program_sha256=b22a5d03d10e34bbb26bf20169c9188da34155c2cf13844bdcf70c1de488bad4
TRIAL what="this guest with the boxes of every column made anew" cycles=139843171 gas=161386225 exit=0 program_sha256=9194152faf38273d86e8b84b67cd01c13a6e6c3bf1fb1ef7c1cacfcec94f1f62
TRIAL what="this guest with the batching keeping 4 points in place of 8" cycles=134665432 gas=156012586 exit=0 program_sha256=39580d0f7198365ad20e5a2d01f6c14d3cbfffead145ff56ba538d4f178ebca0
TRIAL what="this guest with the batching keeping 16 points in place of 8" cycles=130011701 gas=151925924 exit=0 program_sha256=344a64a2b6189b19a01397230026a7d9ecdd445d73f243157211c93ffd9a4b9d
TRIAL what="this guest with the batching keeping 64 points in place of 8" cycles=135886640 gas=156710380 exit=0 program_sha256=c2594810bc5602523da44e53e035be76c13d52497d9eb37be56f0572bc987fc6
```

## The figures

`python3 -I model/m24_guest.py`, on this record, at this milestone's commit (the H200's run is milestone M25's):

```
== research/runs/M24-guest.md: the exit test of the whole request with the lighter guest, on the laptop: both requests accepted natively and by the guest at every stage with exit code 0, the public values the claim, C and the sizes; 47 tamper cases, each refused natively and in the guest with exit code 1, no public values, and its file and message word for word (a refused case shows that this change was refused, and nothing about changes that were not tried); the slice's and the block's guest programs are those of M15's and M17's records
   the whole request's guest program: 857,296 bytes, SHA-256 aecc1086a667e3088b4ff5167c41d982f763d36e299352426662c3e70c391371, verifying key 0x000e8c89f9b29ef46ddac2e85668dff44158bdef5d6c76e3931bf43aa107d8a6; M19's: 845,752 bytes, SHA-256 bbd53dc0161742d79950bbc2967a86aafa81b8b413ac3289e47a089a4fa68e19, verifying key 0x006026f00cafeb4d7e7cb89f2abed521b071bbafb50aaf95f43d7b5d8b9183f5
== the guest's prover gas on the laptop's proof of 512 + 512 tokens at a piece of 2^25 (measured, SP1's executor with gas estimation on; the proof has the length and the C of M19's record):
   | Stage | M19's guest | This guest | The second over the first |
   |---|---|---|---|
   | read | 4,257 | 4,111 | 0.966 |
   | claim | 61,244,369 | 21,327,772 | 0.348 |
   | lookup arguments | 84,967,628 | 84,078,218 | 0.990 |
   | zero-checks | 75,835,983 | 55,070,842 | 0.726 |
   | products | 12,253,018 | 4,359,751 | 0.356 |
   | batching | 66,019,354 | 35,984,060 | 0.545 |
   | opening of the request | 23,869,719 | 23,889,613 | 1.001 |
   | opening of R | 13,303,704 | 13,325,098 | 1.002 |
   | every stage, as SP1 reports it | 337,498,032 | 238,039,465 | 0.705 |
   with the input rows SP1's report leaves out (derived): 350,877,066 PGU and 251,418,499 PGU, 0.717; the cycles 350,087,451 and 218,025,903
== the guest's prover gas on the laptop's proof of 16 + 16 tokens at a piece of 2^22 (measured, SP1's executor with gas estimation on; the proof has the length and the C of M19's record):
   | Stage | M19's guest | This guest | The second over the first |
   |---|---|---|---|
   | read | 4,257 | 4,111 | 0.966 |
   | claim | 48,318,553 | 16,498,805 | 0.341 |
   | lookup arguments | 13,906,932 | 13,940,063 | 1.002 |
   | zero-checks | 48,259,692 | 31,763,311 | 0.658 |
   | products | 3,517,112 | 2,812,852 | 0.800 |
   | batching | 41,348,420 | 25,550,642 | 0.618 |
   | opening of the request | 12,802,290 | 12,817,962 | 1.001 |
   | opening of R | 13,260,327 | 13,274,105 | 1.001 |
   | every stage, as SP1 reports it | 181,417,583 | 116,661,851 | 0.643 |
   with the input rows SP1's report leaves out (derived): 188,706,001 PGU and 123,950,269 PGU, 0.657; the cycles 189,399,630 and 103,633,446
== the guest's prover gas on the L40S's proof, a piece of 2^28, the proof of research/runs/M20-card.md byte for byte (measured on the laptop):
   | Stage | M19's guest | This guest | The second over the first |
   |---|---|---|---|
   | read | 4,257 | 4,111 | 0.966 |
   | claim | 61,244,369 | 21,327,772 | 0.348 |
   | lookup arguments | 19,595,677 | 19,852,327 | 1.013 |
   | zero-checks | 56,789,885 | 39,235,457 | 0.691 |
   | products | 12,106,070 | 4,359,750 | 0.360 |
   | batching | 51,475,543 | 28,971,544 | 0.563 |
   | opening of the request | 23,870,072 | 23,889,936 | 1.001 |
   | opening of R | 13,302,289 | 13,323,091 | 1.002 |
   | every stage, as SP1 reports it | 238,388,162 | 150,963,988 | 0.633 |
   with the input rows SP1's report leaves out (derived): 247,129,191 PGU with M19's guest and 159,705,017 PGU with this one, 0.646 of it, in the form of one tree an argument (the form the slice's verifier runs since Q35), at a piece of 2^28: 0.53 of D-024's line (3.00 x 10^8 PGU) in this form and at this piece, where M19's guest was at 0.82
   the reported gas is 87,424,174 PGU less with this guest; this guest's stage of the lookup arguments is 19,852,327 PGU (derived; measured)
   SP1's compressed proof of the guest's run on the L40S (measured, one proof each, two machines): 43.179 s with M19's guest (M20-card.md) and 29.369 s with this one, 0.680 of it; SP1's smallest proof on the two machines, the control: 1.604 s and 1.645 s, 1.026 times; the reported gas a second of SP1's step: 5,520,928 PGU and 5,140,250 PGU (derived)
== no record of the H200 yet (research/runs/M25-card.md)
== the trials on the laptop (measured: `tensor model-guest` on M20's proof, the last stage's line; each is a build of the guest with what its name says):
   this guest: 150,963,988 PGU reported, 128,804,099 cycles; 1.000 of the first
   this guest with SP1's default allocator in place of the bump allocator: 190,778,784 PGU reported, 188,215,823 cycles; 1.264 of the first
   this guest with the batching of crates/tensor/verify, which keeps no point: 170,022,514 PGU reported, 150,866,539 cycles; 1.126 of the first
   this guest with the public inputs read entry by entry: 159,508,291 PGU reported, 138,865,428 cycles; 1.057 of the first
   this guest with the boxes of every column made anew: 161,386,225 PGU reported, 139,843,171 cycles; 1.069 of the first
   this guest with the batching keeping 4 points in place of 8: 156,012,586 PGU reported, 134,665,432 cycles; 1.033 of the first
   this guest with the batching keeping 16 points in place of 8: 151,925,924 PGU reported, 130,011,701 cycles; 1.006 of the first
   this guest with the batching keeping 64 points in place of 8: 156,710,380 PGU reported, 135,886,640 cycles; 1.038 of the first
```
