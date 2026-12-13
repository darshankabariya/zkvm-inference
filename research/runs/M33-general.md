# Record of milestone M33: the exit test of the whole request with the program recorded again

**State, 13 Dec 2026: done; the exit test passed on the laptop.** Milestone M33 is part of roadmap item 5, the
soundness argument, for build B's tensor proof ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); what was built is
section 16 of [`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). Each coordinate of a challenge of
the whole request is drawn from three words of the transcript, and a proof of work of 16 bits stands before the
lookups' challenges and before each opening's queries; the guest, one program for every model, is recorded again.
This record is the exit test of the whole request (`scripts/m19-exit-test.sh`), run again with that program on GPT-2
124M. The two ways of the queries' term measured against the build before, and Gemma 3 270M's and Llama 3.2 1B's
requests and tamper cases with the new program, are in [`M33-fix.md`](M33-fix.md).

0 GPU-hours. Only GPT-2 124M runs here. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by
them. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License
Agreements; `scripts/m30-setup.sh` downloads them, and whoever runs that script is bound by them.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure, and no parameter is claimed to give any level of security. **A refused tamper case shows that
this change was refused, and nothing about changes that were not tried.** The gas is of SP1's executor: it is no
proving time.

Every number below is graded:
- **measured**, with its command in the transcript;
- **derived** by `model/m19_full.py` from the RESULT lines of this record
  (`python3 -I model/m19_full.py research/runs/M33-general.md`).

Words used below. **Prover gas** (PGU) is SP1's own estimate of the work its prover has for a run of the guest; SP1's
executor reports it. **The input rows** are rows SP1's report leaves out, which `model/m19_full.py` adds (derived).
**The form** of a lookup argument is how it is laid out for the verifier: here one tree an argument. **The piece** is
the largest number of lookups one argument holds: 2^25 for the full request on the laptop, 2^22 for M18's request.
**A proof of work** of 16 bits is a nonce the prover searches for and the verifier checks with one squeeze of the
transcript (`crates/tensor/model/src/draw.rs`, `grind`).

## What was found

**The exit test passed with the program recorded again**, exit code 0, in 3,253 s:

| GPT-2 124M on the laptop's CPU | This run | M30's run | Grade |
|---|---|---|---|
| The tests of `crates/tensor` and of `crates/tensor-host` | every one passed | every one passed | measured |
| The tamper cases, on M18's request at a piece of 2^22, natively and in the guest | 53 of 53 refused, each with exit code 1, no public values, and its message and file word for word | 50 of 50 | measured |
| The guest program | 1,609,104 bytes, SHA-256 `cfcd7e44…6052`, key `0x0010a84d…f3d3`, the one `program.txt` records; SP1's set-up of its key 0.813 s | 1,605,136 bytes; 0.813 s | measured |
| `R`, made by streaming from the mapped file and saved | `96361072…7777`, M19's, M27's and M28's to M30's: 15.91 s, a peak of 3,763.6 MB resident, saved in 0.24 s; read back by the requests | 15.50 s; 3,763.8 MB | measured |
| The control, M15's slice at 1,024 positions, just before the full request | 21.640 s | 19.544 s | measured |
| The full request, 512 + 512 tokens at a piece of 2^25: the witness and the proof | 362.6 s and 1,674.8 s, 2,037.4 s in all, 94.2 times the control | 336.4 s and 1,647.4 s, 1,983.7 s; 101.5 times | measured; the multiples derived |
| Its peak memory; the machine's swap-outs during it | 7.56 GB of footprint, 7.32 GB resident (the mapped files' pages counted); none | 7.12 GB, 11.96 GB; none | measured |
| Its proof; verified natively | 9,638,792 bytes; 0.269 s | 9,638,768 bytes; 0.273 s | measured |
| The guest on that proof, exit code 0 at every stage | 240,764,367 PGU reported; 254,144,346 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^25 | 238,103,750 PGU; 251,483,696 PGU | measured; derived |
| M18's request of 16 + 16 tokens at a piece of 2^22 | 47.25 s; the guest 117,154,829 PGU reported, 124,444,192 PGU with the input rows | 48.20 s; 116,753,996 PGU, 124,043,326 PGU | measured; derived |

- **Three cases are new**, one for each proof of work (cases 6 to 8): a nonce + 1, refused in
  `model/src/draw.rs` for its reason.
- **Four cases are refused earlier than in M30's run.** The wrong `R`, the reply in the claim, the model's name in
  the description and a layer fewer in it (cases 26, 34, 35 and 36) each change what the transcript absorbs before
  the lookups' challenges, so the nonce of the true proof does not pass on it: the verifier refuses them at the proof
  of work before those challenges (`model/src/draw.rs:75:5`), which it checks first, where M30's run refused them at
  the lookup argument's first round. Each still shows that its change was refused.
- **The rounds and the paths are checked in M33's modules**: a round that does not sum to its claim is refused in
  `model/src/draw.rs`, the sumcheck's rounds with M33's draws, and a path that does not lead to its root in
  `model/src/opening.rs`, where M30's run refused them in `crates/tensor/verify`'s `sumcheck.rs` and `verifier.rs`;
  the messages are the same.
- **The third public value is the description's SHA-256**, `0f71adab…e426`, as in M28 to M30: the claim, 4,162 bytes,
  then `C`, then the SHA-256, 4,226 bytes in all.
- **The slice's and the block's guest programs** are those of M15's and M17's records, unchanged; build A's two
  recorded programs and their crates are untouched (the section after the transcript).
- **GPT-2 124M beside M30's run**: one run each, on the same laptop, this one with the laptop's other programs open;
  the control, whose code did not change, took 21.640 s here and 19.544 s in M30's run. The stop rule itself, the
  builds taking turns on M18's request, is measured in [`M33-fix.md`](M33-fix.md), where M18's request with this
  build gave the same proof, 5,252,920 bytes, and the same gas. The guest's gas, which the machine does not change,
  is a little above M30's: the program is another, which checks three proofs of work and draws three words a
  coordinate.

## What was not measured, and what is left open

- **Only GPT-2 124M here.** Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens and their tamper cases with
  this program are in [`M33-fix.md`](M33-fix.md); their full requests were not run. Llama 3.1 8B is item 23's next
  part.
- **No SP1 proof, and nothing on a card.** The guest ran in SP1's executor with gas estimation on; SP1's set-up of
  the program on a card, and its compressed proof, were not run. A proof of this program on a card needs a GPU: a
  stated cost in GPU-hours and the maintainer's decision.
- **The guest's memory** under SP1's bump allocator was not measured.
- **One run.**
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the command
  `tensor` of `crates/tensor-host/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m19_full.py` reads them when given this record's path, and refuses a record whose figures
  do not hold together (`tests/stage4/test_m19_full.py`). `crates/tensor-model-verifier/tests/record.rs` holds
  `program.txt` to this record's line `RESULT model_program`, and this record's `R`, made by streaming, to M27's.
- **The commit.** The run was made at commit `19149d2`, with the crates, the description, the script and
  `model/m19_full.py` as committed (the line after `git status`).
- **The laptop's other programs were open** during the run.

## Transcript

The whole output of `scripts/m19-exit-test.sh`, run once on the development machine in 3,253 s (07:06 to 08:00, its
log's first and last write); it ended with exit code 0.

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
19149d2
$ git status --porcelain -- crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-model-guest crates/tensor-host descriptions/gpt2-124m.txt model/m19_full.py scripts/m19-exit-test.sh
(no line: these files are those of the commit)
$ sha256sum out/gpt2-int.bin tests/requests/gpt2-512x512.txt tests/requests/gpt2-16x16.txt
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
18380e9e73a344ae8572c406fce2d38adb3527f89af78b5558793e2b38d64753  tests/requests/gpt2-512x512.txt
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt

## Build crates/tensor: the slice's, the block's and the whole model's prover and verifier, no SP1
$ (cd crates/tensor && cargo build --release --locked)
    Finished `release` profile [optimized] target(s) in 18.90s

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
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.97s
test every_case_is_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.07s
test circuit::tests::sides_are_cut_by_their_binary_digits ... ok
test gpt2::tests::gpt2s_identifier ... ok
test claim::tests::a_claim_reads_back ... ok
test circuit::tests::a_column_is_the_sum_of_its_boxes ... ok
test circuit::tests::the_squares_cover_the_lower_triangle_once ... ok
test circuit::tests::a_column_finds_its_places_in_its_boxes ... ok
test desc::tests::gpt2s_description_is_gpt2s_sizes ... ok
test circuit::tests::a_box_above_the_cap_is_cut_in_the_order_of_its_entries ... ok
test desc::tests::a_changed_or_misordered_description_is_refused ... ok
test desc::tests::a_changed_gemma3_description_is_refused_by_its_template ... ok
test rotary::tests::gemma3s_local_blocks_are_its_descriptions ... ok
test pubs::tests::each_value_is_its_own_extension ... ok
test desc::tests::the_three_models_of_stage_2_are_described ... ok
test gpt2::tests::an_indicator_whose_factors_share_a_variable_is_refused - should panic ... ok
test rotary::tests::r_holds_every_value_of_the_file_once ... ok
test gpt2::tests::r_holds_every_value_of_the_file_once ... ok
test gpt2::tests::no_lookup_reads_a_products_output ... ok
test rotary::tests::no_lookup_reads_a_products_output ... ok
test gpt2::tests::the_whole_model_holds_together ... ok
test rotary::tests::the_models_hold_together ... ok
test gpt2::tests::the_statement_is_the_one_before_the_library ... ok
test result: ok. 21 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test store::tests::zeros_are_the_vector_of_zero_elements_and_can_be_written_and_grown ... ok
test commit::tests::a_stores_columns_are_its_laid_vector ... ok
test commit::tests::the_batching_is_accepted_by_the_whole_requests_verifier_at_any_hold ... ok
test witness::tests::rows_are_direct ... ok
test store::tests::values_whose_pages_go_back_are_read_again_from_the_file ... ok
test commit::tests::the_commitment_is_the_first_slices_at_any_number_of_columns ... ok
test commit::tests::the_opening_is_accepted_by_the_whole_requests_verifier ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test gemma3_270m_16x16_with_the_stand_in ... ignored
test a_reply_or_a_description_that_is_not_the_models_is_refused ... ok
test a_mapped_store_gives_the_same_proof ... ok
test a_whole_request_of_each_synthetic_gemma3_model_verifies ... ok
test a_changed_word_at_each_place_is_refused ... ok
test every_tamper_case_is_refused_for_its_reason ... ok
test result: ok. 5 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 16.35s
test a_reply_a_description_or_a_claim_that_is_not_the_models_is_refused ... ok
test a_mapped_store_gives_the_same_proof ... ok
test a_whole_request_of_each_synthetic_llama3_model_verifies ... ok
test a_changed_word_at_each_place_is_refused ... ok
test every_tamper_case_is_refused_for_its_reason ... ok
test the_tamper_cases_with_r_from_the_mapped_file_are_those_in_memory ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.35s
test gpt2s_proof_with_r_from_the_mapped_file_is_the_one_in_memory ... ok
test gemma3s_proof_with_r_from_the_mapped_file_is_the_one_in_memory ... ok
test llama3s_proof_with_r_from_the_mapped_file_is_the_one_in_memory ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.63s
test gpt2_16x16_with_the_stand_in ... ignored
test the_claim_is_crates_claims_but_for_the_version_and_the_mode ... ok
test a_reply_that_is_not_the_models_is_refused_by_the_witness ... ok
test one_argument_and_the_largest_piece_verify_too ... ok
test a_mapped_store_and_a_streamed_batching_give_the_same_proof ... ok
test a_whole_request_of_each_synthetic_model_verifies ... ok
test a_changed_word_at_each_place_is_refused ... ok
test every_tamper_case_is_refused_for_its_reason ... ok
test result: ok. 7 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 11.63s
test gemma3_270ms_r_by_streaming_is_r ... ignored
test gpt2s_r_by_streaming_is_r ... ignored
test r_by_streaming_is_r_and_reads_back ... ok
test gemma3s_r_by_streaming_is_r ... ok
test llama3s_r_by_streaming_is_r ... ok
test result: ok. 3 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.23s
test poly::tests::the_table_and_the_folds_agree_with_the_definition ... ok
test ntt::tests::the_codeword_holds_the_multilinear_polynomial ... ok
test slice::tests::a_slice_file_reads_back_as_written ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test every_check_of_the_verifier_fires_and_no_moved_word_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.94s
test an_honest_proof_is_accepted_and_changes_to_it_are_refused ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.29s
test the_tree_of_a_folded_codeword ... ok
test the_tree_of_digests ... ok
test the_leaves_of_the_rows_states ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test layout::tests::segments_are_aligned_and_the_sizes_are_the_slices ... ok
test tables::tests::shared_high_factors_are_each_segments_own ... ok
test field::tests::two_to_the_128_modulo_g ... ok
test field::tests::seven_is_not_a_square_and_the_roots_have_their_order ... ok
test field::tests::signed_integers ... ok
test tables::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
test sponge::tests::a_second_challenge_permutes_again ... ok
test sponge::tests::a_path_leads_to_its_root ... ok
test field::tests::extension_product_is_the_schoolbook_one ... ok
test field::tests::inverses ... ok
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
warning: tensor-host@0.1.0: tensor-guest built at 2026-12-13 04:54:15
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-full-guest built at 2026-12-13 04:54:15
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-model-guest built at 2026-12-13 04:54:40
    Finished `release` profile [optimized] target(s) in 0.71s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of crates/tensor-host: the slice's guest (M15); the block's guest (M17); the whole model's guest on synth-b at its smallest piece, accepted, and each tamper case refused in it for its reason
$ (cd crates/tensor-host && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_block_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.66s
test a_gemma3_request_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 38.91s
test the_units_run_and_agree_with_the_native_computation ... ok
test the_guest_accepts_a_proof_and_refuses_changed_ones ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.10s
test a_llama3_request_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 31.16s
test the_time_of_each ... ignored, a timing, not a check
test many_states_as_each_alone ... ok
test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_request_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.89s
test the_model_guest_as_built_is_the_recorded_program ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s
test every_tamper_case_is_refused_for_its_reason_natively_and_in_the_guest ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 41.22s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest programs: the slice's, as M15's record after Q35 has it; the block's, as M17's record has it; and the whole model's, a program of its own with its own key
$ <repo>/crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ <repo>/crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9
$ <repo>/crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=1609104 sha256=cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052 vkey=0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3 setup_s=0.813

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
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 log_n=27 columns=8 streamed=yes commit_s=15.908 peak_rss_MB=3763.6 save_s=0.238 saved_bytes=1073742136 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 sizes=12,768,12,6,3072,50257,1024,22528,14
       16.16 real       138.93 user        51.82 sys
          3763601408  maximum resident set size
                   0  swaps
          3232205920  peak memory footprint

## Step 1, the control: M15's slice at 1,024 positions, its data and its proof
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 10 out/m19/slice-1024.bin
RESULT data T=1024 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=fa1233dbb520dfcb0eb9da4e2b5630a45c87c6faff08d322a95e65019a02a2e2 u_checked=yes
RESULT swapouts run=control when=before pages=1091209
$ <repo>/crates/tensor-host/target/release/tensor prove out/m19/slice-1024.bin out/m19/slice-proof-1024.bin
RESULT phase T=1024 phase="commitment of the request" seconds=11.116
RESULT phase T=1024 phase="lookup argument" seconds=3.012
RESULT phase T=1024 phase="zero-check" seconds=1.028
RESULT phase T=1024 phase="matrix product" seconds=0.008
RESULT phase T=1024 phase="batching" seconds=0.438
RESULT phase T=1024 phase="opening of the request" seconds=3.791
RESULT phase T=1024 phase="opening of R" seconds=1.863
RESULT prove T=1024 threads=14 commit_R_s=3.783 witness_s=0.294 proof_s=21.346 request_s=21.640 verify_native_s=0.101 proof_bytes=4082824 peak_rss_MB=7379.1 peak_rss_after_R_MB=1394.0 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       25.59 real       261.94 user        39.25 sys
          7379124224  maximum resident set size
                   0  swaps
          9911787752  peak memory footprint
RESULT swapouts run=control when=after pages=1091209

## Step 2, the full request at a piece of 2^25: the witness from the integer model, R, the proof, the claim, the verifier natively; the cells and the products' outputs in files of out/m19/store, mapped into memory
RESULT free run=request1024 pages_free=595476 pages_inactive=210862 pages_speculative=1413 swap_used="1784.00M"
RESULT swapouts run=request1024 when=before pages=1091209
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt 25 out/m19/request-1024-25.proof out/m19/request-1024-25.claim out/m19/store
RESULT model_witness T=1024 piece=25 part="the forward pass of crates/model" seconds=0.803
RESULT model_witness T=1024 piece=25 part="the cells and the products' outputs" seconds=290.390
RESULT model_witness T=1024 piece=25 part="the uses of the tables' rows" seconds=71.422
RESULT model_witness T=1024 piece=25 part="the table of exceptions" seconds=0.007
RESULT model_phase T=1024 piece=25 phase="commitment of the request" seconds=285.937
RESULT model_phase T=1024 piece=25 phase="the trees' leaves" seconds=107.528
RESULT model_phase T=1024 piece=25 phase="lookup arguments" seconds=155.182
RESULT model_phase T=1024 piece=25 phase="zero-checks" seconds=428.279
RESULT model_phase T=1024 piece=25 phase="products" seconds=5.122
RESULT model_phase T=1024 piece=25 phase="batching" seconds=369.339
RESULT model_phase T=1024 piece=25 phase="opening of the request" seconds=308.681
RESULT model_phase T=1024 piece=25 phase="opening of R" seconds=14.685
RESULT model_work T=1024 piece=25 nonces=lookups.work:52966,open.request.work:9320,open.weights.work:16685 search_s=0.008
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
RESULT model_prove T=1024 P=512 R=512 piece=25 threads=14 store=mapped cells_elements=3524378227 outputs_elements=396886528 R_values_s=0.211 witness_s=362.633 commit_R_s=0.456 proof_s=1674.792 request_s=2037.425 verify_native_s=0.269 proof_bytes=9638792 peak_rss_MB=7319.0 peak_rss_after_witness_MB=7319.0 peak_rss_after_R_MB=7319.0 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=1024 piece=25 domains=198 products=102 arguments=180 cut_sumchecks=105 zero_values=12014 cut_values=2963 cut_values_every_input=16983 leaves=5291248833 request_used=3524398702 request_log_n=32 request_columns=211 r_used=124663300 r_log_n=27 r_columns=8 log_e=12 exceptions=3793 rows_used_range=131071 rows_used_gelu=14010 rows_used_small=42 rows_used_exp=22528
RESULT model_claim T=1024 piece=25 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
     2038.69 real      9121.32 user      4065.34 sys
          7319044096  maximum resident set size
                   0  swaps
          7561082112  peak memory footprint
RESULT swapouts run=request1024 when=after pages=1091209

## Step 3, the full request's verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m19/request-1024-25.claim out/m19/request-1024-25.proof
RESULT model_guest T=1024 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=1024 stop=1 stage="claim" exit=0 cycles=17506261 gas=21421526 gas_of_stage=21418315 poseidon2=263 sha_compress=20 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=1024 stop=2 stage="lookup arguments" exit=0 cycles=107543583 gas=107919195 gas_of_stage=86497669 poseidon2=184030 sha_compress=20 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=1024 stop=3 stage="zero-checks" exit=0 cycles=156301865 gas=163186780 gas_of_stage=55267585 poseidon2=225371 sha_compress=20 public_values_bytes=0 wall_s=2.6
RESULT model_guest T=1024 stop=4 stage="products" exit=0 cycles=160408524 gas=167592947 gas_of_stage=4406167 poseidon2=229325 sha_compress=20 public_values_bytes=0 wall_s=2.6
RESULT model_guest T=1024 stop=5 stage="batching" exit=0 cycles=193295415 gas=203577521 gas_of_stage=35984574 poseidon2=229503 sha_compress=20 public_values_bytes=0 wall_s=3.1
RESULT model_guest T=1024 stop=6 stage="opening of the request" exit=0 cycles=209639120 gas=227453680 gas_of_stage=23876159 poseidon2=300879 sha_compress=10982 public_values_bytes=0 wall_s=3.5
RESULT model_guest T=1024 stop=7 stage="opening of R" exit=0 cycles=221003636 gas=240764367 gas_of_stage=13310687 poseidon2=372255 sha_compress=11860 public_values_bytes=4226 wall_s=3.8
RESULT model_guest public_values_bytes=4226 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000000020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## Step 4, M18's request at a piece of 2^22, where the logits' lookups are cut across arguments: the proof, the verifier natively and as SP1's guest
RESULT swapouts run=request32 when=before pages=1091209
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m19/request-32-22.proof out/m19/request-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.038
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.064
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.039
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=10.358
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.049
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.863
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=3.818
RESULT model_phase T=32 piece=22 phase="products" seconds=0.661
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.923
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.460
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=13.966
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.226 witness_s=1.144 commit_R_s=0.451 proof_s=46.107 request_s=47.251 verify_native_s=0.140 proof_bytes=5252920 peak_rss_MB=7689.4 peak_rss_after_witness_MB=2440.0 peak_rss_after_R_MB=3530.6 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       48.35 real       365.99 user       170.66 sys
          7689371648  maximum resident set size
                   0  swaps
          6194534376  peak memory footprint
RESULT swapouts run=request32 when=after pages=1091209
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m19/request-32-22.claim out/m19/request-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13135336 gas=16624918 gas_of_stage=16621707 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27289609 gas=30846965 gas_of_stage=14222047 poseidon2=24524 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55384349 gas=62688884 gas_of_stage=31841919 poseidon2=46050 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57951485 gas=65542596 gas_of_stage=2853712 poseidon2=49779 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81584580 gas=91093211 gas_of_stage=25550615 poseidon2=49939 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=92664202 gas=103894538 gas_of_stage=12801327 poseidon2=121315 sha_compress=426 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=104013879 gas=117154829 gas_of_stage=13260291 poseidon2=192691 sha_compress=1242 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## Step 5: the tamper cases at a piece of 2^22, natively and in the guest
$ <repo>/crates/tensor-host/target/release/tensor model-tamper out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22
RESULT model_tamper made=53 cases_s=749.4
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:505:5" message="proof reader: the proof's version is not 7" expected="proof reader: the proof's version is not 7" native="proof reader: the proof's version is not 7" gas=48542 witness="" change="the proof's version is 6, that of M28 to M32"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:508:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=48690 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:509:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=48645 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:301:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=17611757 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:510:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=48822 witness="" change="202 queries"
RESULT model_tamper case=6 name="lookups' work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=18945568 witness="" change="the nonce of the proof of work before the lookups' challenges + 1"
RESULT model_tamper case=7 name="request's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of the request: the proof of work before its queries does not hold" expected="opening of the request: the proof of work before its queries does not hold" native="opening of the request: the proof of work before its queries does not hold" gas=91128479 witness="" change="the nonce of the proof of work before the request's queries + 1"
RESULT model_tamper case=8 name="R's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of R: the proof of work before its queries does not hold" expected="opening of R: the proof of work before its queries does not hold" native="opening of R: the proof of work before its queries does not hold" gas=103931647 witness="" change="the nonce of the proof of work before R's queries + 1"
RESULT model_tamper case=9 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:130:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=18947171 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=10 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=18948376 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=11 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=18949057 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=12 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=18955490 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=13 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=28995687 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=14 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=30849539 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=15 name="zero round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=61954092 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=16 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=62208519 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=17 name="cut round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=62422066 witness="" change="a round of a cut domain's sumcheck at a further argument's point (logits) + 1"
RESULT model_tamper case=18 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=62544377 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (logits) + 1"
RESULT model_tamper case=19 name="product round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=65382734 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=20 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:438:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=65411796 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=21 name="batch round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=75441781 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=22 name="row" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=91143906 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=23 name="R's path" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=103948896 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=24 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=117153276 witness="" change="a word after the proof"
RESULT model_tamper case=25 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=117152651 witness="" change="the proof's last word removed"
RESULT model_tamper case=26 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=18945568 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=27 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=46705 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=28 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=46796 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=29 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=48354 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=30 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the semantics identifier is not intgpt2-v1" expected="the claim: the semantics identifier is not intgpt2-v1" native="the claim: the semantics identifier is not intgpt2-v1" gas=48934 witness="" change="the semantics identifier intgpt2-v2"
RESULT model_tamper case=31 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=49824 witness="" change="the request twice in one claim"
RESULT model_tamper case=32 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=49067 witness="" change="the prompt's first token removed"
RESULT model_tamper case=33 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=48967 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=34 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=18945568 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=35 name="description" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=18945658 witness="" change="the model's name in the description with a letter more"
RESULT model_tamper case=36 name="described sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=17205919 witness="" change="a layer fewer in the description (one more for a model of one)"
RESULT model_tamper case=37 name="unbuilt operation" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:499:86" message="the description: this program does not prove RMSNorm" expected="the description: this program does not prove RMSNorm" native="the description: this program does not prove RMSNorm" gas=37486 witness="" change="RMSNorm for LayerNorm in the description"
RESULT model_tamper case=38 name="embedding" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=30976645 witness="relation 1 of embed is not zero at index 0; relation 5 of ln1 rows is not zero at index 0; relation 0 of ln1 is not zero at index 0; relation 3 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=39 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=62811106 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=40 name="weight" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=31927892 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=41 name="later" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=31927890 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=42 name="residual" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=32622361 witness="relation 1 of r1 is not zero at index 0; relation 5 of ln2 rows is not zero at index 0; relation 0 of ln2 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=43 name="product output" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=62913715 witness="" change="the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=44 name="LayerNorm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=31316760 witness="relation 5 of ln1 is not zero at index 0" change="the first LayerNorm's output of block 0 + 1 at index 0"
RESULT model_tamper case=45 name="shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28152529 witness="relation 3 of ln1 rows is not zero at index 0; relation 3 of ln1 is not zero at index 0; relation 3 of ln1 is not zero at index 1; lookup 11 of ln1 at index 1: 765 is not below 2^9; relation 3 of ln1 is not zero at index 2; relation 3 of ln1 is not zero at index 3; lookup 11 of ln1 at index 3: 582 is not below 2^9; relation 3 of ln1 is not zero at index 4" change="the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it"
RESULT model_tamper case=46 name="GELU's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28152529 witness="relation 5 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (8175, 18446744069414583785) is not a row of Gelu" change="GELU's value + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=47 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28152529 witness="lookup 2 of q at index 0: 73410 is not below 2^16" change="a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=48 name="last block" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=61446376 witness="relation 1 of r2 is not zero at index 0" change="the residual after block 11's MLP + 1 at its first element"
RESULT model_tamper case=49 name="logit" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=61954084 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=50 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28152529 witness="lookup 9 of logits at index 983040: 281474976645110 is not below 2^16; lookup 9 of logits at index 983041: 281474976645111 is not below 2^16; lookup 9 of logits at index 983046: 281474976645116 is not below 2^16; lookup 9 of logits at index 983047: 281474976645118 is not below 2^16; lookup 9 of logits at index 983048: 281474976645117 is not below 2^16; lookup 9 of logits at index 983049: 281474976645119 is not below 2^16; lookup 9 of logits at index 983051: 281474976645107 is not below 2^16; lookup 9 of logits at index 983052: 281474976645113 is not below 2^16" change="the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=51 name="GELU" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=104016911 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=52 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28152529 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=53 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28152529 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper made=53 refused=53

## Step 6: the derived figures, from the RESULT lines above
$ python3 -I model/m19_full.py <log of this run>
== 1. the run (measured): Apple M4 Pro, 14 CPUs, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1
   the slice's guest program: the program of research/runs/M15-q35-rerun.md, unchanged; the block's: the program of research/runs/M17-block.md, unchanged
   the whole model's guest program (crates/tensor-model-guest): 1,609,104 bytes, SHA-256 cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052, key 0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3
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
   R = 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777: 134,217,728 elements, committed in 15.91 s, by streaming from the mapped file, and saved; peak 3.76 GB resident
== 4. the control: M15's slice at 1,024 positions proved again just before the full request (measured)
   21.640 s here; 20.703 s in research/runs/M15-q35-rerun.md: 1.05 times, the same slice on the same laptop
== 5. the full request on the laptop's CPU, at a piece of 2^25 (measured; it predicts no GPU)
   the witness 362.6 s, the proof 1674.8 s: the request 2037.4 s = 34.0 minutes = 94.2 times the control (derived); R committed once a model in 0.46 s; 14 threads; the proof 9,638,792 bytes, verified natively in 0.269 s
   before it the machine left 13.23 GB free, inactive or speculative, with 1784.00M of swap in use; its peak memory: 7.56 GB of footprint and 7.32 GB resident (/usr/bin/time -l; resident counts the pages of the mapped files); the machine's swap-outs over it: 0.00 GB
   198 domains, 102 products, 5,291,248,833 leaves of lookups in 180 arguments, 105 sumchecks of cut domains; the request 3,524,398,702 elements (2^32, 211 columns), R 124,663,300; exceptions 3793 (2^12 rows); rows of the tables used: ranges 131,071, GELU 14,010, the small table 42, EXP 22,528
   the mapped files: the request's cells, 3,524,378,227 elements, and the products' outputs, 396,886,528, at 8 bytes an element: 31.4 GB on disk while the prover runs (derived)
   the values the sumchecks over domains give: the zero-checks 12,014, the 105 sumchecks of cut domains 2,963, those of the inputs their lookups read, where every input but a product's output would be 16,983 (counted by the prover on its statement)
   never held whole (derived): the request's codeword at rate 1/2, 211 columns of 2^25 elements, 56.6 GB, hashed eight columns at a time; the batching's vector in the extension, 2^32 elements, 68.7 GB, streamed column by column until it is folded to 2^26, 1.07 GB
   by phase, measured beside the plan's projection at 2^25 (model/item14_plan.py, from M15's slice; projected):
      witness                       362.6 s measured,     22.3 s projected,  16.30 times
      commitment of the request     285.9 s measured,    649.2 s projected,   0.44 times
      lookup argument               262.7 s measured,    323.7 s projected,   0.81 times
      zero-check                    428.3 s measured,     74.4 s projected,   5.75 times
      matrix product                  5.1 s measured,      0.2 s projected,  24.76 times
      batching                      369.3 s measured,     31.9 s projected,  11.57 times
      opening of the request        308.7 s measured,    207.5 s projected,   1.49 times
      opening of R                   14.7 s measured,     27.5 s projected,   0.53 times
      in all                       2037.4 s measured,   1336.7 s projected,   1.52 times
   the plan's arguments at 2^25: 105 (projected, section 3's lookups in boxes); the statement's: 180 (derived, each lookup over its domain's padded side)
   the lookup phases (the trees' leaves, lookup arguments) took 262.7 s of the proof's 1674.8 s (16%); if their time is in proportion to the leaves (an assumption: each argument is padded to a power of two), leaves laid box by box, as section 3 counts the lookups, would take 100.7 s less, 6% of the proof (derived)
== 6. the full request's verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)
   one tree an argument (Q35), a domain whose lookups are more than a piece cut across arguments, a piece of 2^25, 180 arguments: read 3,211; claim 21,418,315; lookup arguments 86,497,669; zero-checks 55,267,585; products 4,406,167; batching 35,984,574; opening of the request 23,876,159; opening of R 13,310,687
      in all 240,764,367 PGU reported, 221,003,636 cycles, 372,255 calls of Poseidon2; with the input rows SP1's report leaves out (9,643,683 bytes at 1.387 PGU a byte, derived): 254,144,346 PGU = 2.54 x 10^8, 0.85 of D-024's line (3.00 x 10^8 PGU), in this form and at this piece; the claim's stage, which builds GPT-2's statement, 8% of it
      the plan's projection at 2^25: 176,226,134 PGU = 1.76 x 10^8, the proof 8.58 MB (projected); measured 1.44 times it, the proof 1.12 times
      SP1's own part at M12's rate (projected, a time of M12's third machine): 30.85 s
   the zero-checks (Q36), with the 105 sumchecks of cut domains in the same stage: 55,267,585 PGU measured, 21.7% of the guest's gas; section 4's price at 2^25, 6,733 rounds of degree 6 at M15's unit after Q35 (model/stage4_b.py): 17,359,276 PGU (derived); measured over price 3.18, where M17 measured 3.55 for one block at 16 positions and 3.15 for one block at 128 positions
   public values: the claim's 4162 bytes as this script encodes SPEC-0001's section 10 again from the request file and R, then C and the SHA-256 of GPT-2 124M's description, descriptions/gpt2-124m.txt (4226 bytes)
== 7. M18's request at a piece of 2^22, which cuts the logits across arguments (measured)
   27 arguments, 2 sumchecks of cut domains; the request 47.25 s; the proof 5,252,920 bytes, accepted natively and by the guest: 117,154,829 PGU reported, 124,444,192 PGU with the input rows
== 8. the tamper cases (measured: natively and in the guest, on M18's request at a piece of 2^22)
   53 of 53 refused, each with exit code 1, no public values, and its message and file word for word
    1 version: the proof's version is 6, that of M28 to M32: model/src/verify.rs:505:5, "proof reader: the proof's version is not 7"
    2 sizes: log2 of the exceptions' rows is 21: model/src/verify.rs:508:5, "proof reader: the proof's sizes are out of range"
    3 piece: the piece is 2^29: model/src/verify.rs:509:5, "proof reader: the piece is above 2^28 or below a lookup's leaves"
    4 small piece: the piece is 2^1, below a lookup's leaves: model/src/verify.rs:301:42, "proof reader: the piece is above 2^28 or below a lookup's leaves"
    5 queries: 202 queries: model/src/verify.rs:510:5, "proof reader: the proof does not have the parameters' number of queries"
    6 lookups' work: the nonce of the proof of work before the lookups' challenges + 1: model/src/draw.rs:75:5, 'lookup argument: the proof of work before its challenges does not hold'
    7 request's work: the nonce of the proof of work before the request's queries + 1: model/src/draw.rs:75:5, 'opening of the request: the proof of work before its queries does not hold'
    8 R's work: the nonce of the proof of work before R's queries + 1: model/src/draw.rs:75:5, 'opening of R: the proof of work before its queries does not hold'
    9 denominator: the first lookup argument's root: its denominator 0: model/src/verify.rs:130:5, 'lookup argument: a denominator is zero'
   10 root: the first lookup argument's root: its numerator + 1: model/src/verify.rs:144:9, 'lookup argument: a layer does not match its claim'
   11 gkr round: a round of the first lookup argument's second layer + 1: model/src/draw.rs:49:5, 'lookup argument: a round does not sum to its claim'
   12 gkr layer: the values of the first lookup argument's third layer + 1: model/src/verify.rs:144:9, 'lookup argument: a layer does not match its claim'
   13 leaf: a lookup's value at its argument's point + 1: model/src/verify.rs:341:9, 'lookup argument: a leaf does not match the values given at the point'
   14 side: the count of the table of ranges at the sides' point + 1: model/src/verify.rs:341:9, 'lookup argument: a leaf does not match the values given at the point'
   15 zero round: a round of the logits' zero-check + 1: model/src/draw.rs:49:5, 'zero-check: a round does not sum to its claim'
   16 zero: an input of the logits at the zero-check's point + 1: model/src/verify.rs:407:13, 'zero-check: the relations do not hold at the point'
   17 cut round: a round of a cut domain's sumcheck at a further argument's point (logits) + 1: model/src/draw.rs:49:5, 'lookups of a cut domain: a round does not sum to its claim'
   18 cut: the value a range lookup of a cut domain reads at a further argument's point (logits) + 1: model/src/verify.rs:407:13, 'lookups of a cut domain: the leaves do not hold at the point'
   19 product round: a round of the head's product + 1: model/src/draw.rs:49:5, 'matrix product: a round does not sum to its claim'
   20 product: an operand of the head's product at its point + 1: model/src/verify.rs:438:9, 'matrix product: the last round is not the product of the operands'
   21 batch round: a round of the request's batching + 1: model/src/draw.rs:49:5, 'batching of the request: a round does not sum to its claim'
   22 row: a row of the request's first query + 1: model/src/opening.rs:82:9, "opening of the request: a row's path does not lead to the root"
   23 R's path: a digest of the path of R's first query + 1: model/src/opening.rs:82:9, "opening of R: a row's path does not lead to the root"
   24 after: a word after the proof: verify/src/reader.rs:77:9, 'proof reader: bytes after the proof'
   25 early: the proof's last word removed: verify/src/reader.rs:35:9, 'proof reader: the proof ends early'
   26 wrong R: the claim's R with one bit changed: model/src/draw.rs:75:5, 'lookup argument: the proof of work before its challenges does not hold'
   27 claim's version: the claim's version is 2, the recorded programs' claim's: model/src/verify.rs:501:63, 'the claim: the version is not 3'
   28 mode: the claim's mode is 1, the recorded programs' checked mode: model/src/verify.rs:501:63, "the claim: the mode is not build B's"
   29 trailing: a byte after the claim's last reply token: model/src/verify.rs:501:63, 'the claim: bytes follow the last reply token'
   30 semantics: the semantics identifier intgpt2-v2: model/src/verify.rs:519:25, 'the claim: the semantics identifier is not intgpt2-v1'
   31 two requests: the request twice in one claim: model/src/verify.rs:519:25, 'the claim: this build proves one request'
   32 shape: the prompt's first token removed: model/src/verify.rs:519:25, "the claim: the prompt and the reply are not of this build's sizes"
   33 token: the prompt's first token is the vocabulary's size: model/src/verify.rs:519:25, "the claim: a token is not below the vocabulary's size"
   34 reply in the claim: the claim's last reply token + 1, the proof made for the reply of the model: model/src/draw.rs:75:5, 'lookup argument: the proof of work before its challenges does not hold'
   35 description: the model's name in the description with a letter more: model/src/draw.rs:75:5, 'lookup argument: the proof of work before its challenges does not hold'
   36 described sizes: a layer fewer in the description (one more for a model of one): model/src/draw.rs:75:5, 'lookup argument: the proof of work before its challenges does not hold'
   37 unbuilt operation: RMSNorm for LayerNorm in the description: model/src/verify.rs:499:86, 'the description: this program does not prove RMSNorm'
   38 embedding: the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped: model/src/draw.rs:49:5, 'zero-check: a round does not sum to its claim'
   39 token's multiplier: the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it: model/src/draw.rs:49:5, 'matrix product: a round does not sum to its claim'
   40 weight: the attention weight of position 0 in row 31 of head 0 of block 0 + 1: model/src/draw.rs:49:5, 'zero-check: a round does not sum to its claim'
   41 later: an attention weight of 1 from row 0 to position 1 of head 0 of block 0: model/src/draw.rs:49:5, 'zero-check: a round does not sum to its claim'
   42 residual: the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped: model/src/draw.rs:49:5, 'zero-check: a round does not sum to its claim'
   43 product output: the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it: model/src/draw.rs:49:5, 'matrix product: a round does not sum to its claim'
   44 LayerNorm: the first LayerNorm's output of block 0 + 1 at index 0: model/src/draw.rs:49:5, 'zero-check: a round does not sum to its claim'
   45 shift: the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it: model/src/verify.rs:319:5, 'lookup argument: the lookups and the tables do not balance'
   46 GELU's lookup: GELU's value + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table: model/src/verify.rs:319:5, 'lookup argument: the lookups and the tables do not balance'
   47 range: a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more: model/src/verify.rs:319:5, 'lookup argument: the lookups and the tables do not balance'
   48 last block: the residual after block 11's MLP + 1 at its first element: model/src/draw.rs:49:5, 'zero-check: a round does not sum to its claim'
   49 logit: the logit of token 0 before the first reply token + 1, its difference to the largest following it: model/src/draw.rs:49:5, 'zero-check: a round does not sum to its claim'
   50 reply: the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row: model/src/verify.rs:319:5, 'lookup argument: the lookups and the tables do not balance'
   51 GELU: GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R: model/src/opening.rs:82:9, "opening of R: a row's path does not lead to the root"
   52 exception: the first exception's value + 1 in the table of exceptions: model/src/verify.rs:319:5, 'lookup argument: the lookups and the tables do not balance'
   53 count: the count of row 1 of the table of ranges + 1: model/src/verify.rs:319:5, 'lookup argument: the lookups and the tables do not balance'
   A refused case shows that this change was refused, and nothing about changes that were not tried

wall time of this script: 3253 s
```

## Build A's two recorded programs, and the slice's and the block's crates, after the exit test

Run on the same machine after the transcript, at the same commit, to show that this milestone changed neither of
build A's recorded programs nor the crates of M15's slice and M17's block (`CLAUDE.md`, "The two guest programs" and
"Build B's recorded program"). Each command printed nothing: no file under those folders differs from commit
`a7ec9be`.

```
$ git rev-parse --short HEAD
19149d2
$ git diff --stat a7ec9be -- crates/guest crates/guest-gemma3 crates/model crates/gemma3 crates/claim crates/check crates/verifier crates/verifier-gemma3 crates/sp1
$ git diff --stat a7ec9be -- crates/tensor/full crates/tensor/verify crates/tensor/prove crates/tensor/full-prove crates/tensor-guest crates/tensor-full-guest
```
