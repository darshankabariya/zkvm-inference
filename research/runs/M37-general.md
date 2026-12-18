# Record of milestone M37: the exit test of the whole request with the program recorded again

**State, 18 Dec 2026: done; the exit test passed on the laptop.** Milestone M37 records build B's guest program of a
whole request again with two changes ([`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md), sections 1
and 18): the request's columns are laid out block by block, the exceptions and the counts of the tables' rows last
(`crates/tensor/model/src/layout.rs`), and RMSNorm's quotient is held by form. This record is the exit test of the
whole request (`scripts/m19-exit-test.sh`), run again with that program on GPT-2 124M. The three builds side by side,
M33's, the quotient's change alone and M37's, on GPT-2 124M's, Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16
tokens, with the two rotated models' tamper cases, are in [`M37-layout.md`](M37-layout.md).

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
  (`python3 -I model/m19_full.py research/runs/M37-general.md`), or, where said, by `model/m37_layout.py`.

Words used below. **Prover gas** (PGU) is SP1's own estimate of the work its prover has for a run of the guest; SP1's
executor reports it. **The input rows** are rows SP1's report leaves out, which `model/m19_full.py` adds (derived).
**The form** of a lookup argument is how it is laid out for the verifier: here one tree an argument. **The piece** is
the largest number of lookups one argument holds: 2^25 for the full request on the laptop, 2^22 for M18's request.
**A column** of the request's commitment holds 2^24 cells; **a part** is the embedding's columns, a block's, the
head's, or the last part's, which holds the exceptions and the counts of the tables' rows.

## What was found

**The exit test passed with the program recorded again**, exit code 0, in 3,951 s:

| GPT-2 124M on the laptop's CPU | This run | M33's run | Grade |
|---|---|---|---|
| The tests of `crates/tensor` and of `crates/tensor-host` | every one passed | every one passed | measured |
| The tamper cases, on M18's request at a piece of 2^22, natively and in the guest | 54 of 54 refused, each with exit code 1, no public values, and its message and file word for word | 53 of 53 | measured |
| The guest program | 1,622,640 bytes, SHA-256 `c3bb3e47…2325`, key `0x00b544c0…941a`, the one `program.txt` records; SP1's set-up of its key 0.780 s | 1,609,104 bytes; 0.813 s | measured |
| `R`, made by streaming from the mapped file and saved | `96361072…7777`, M19's, M27's, M28's to M30's and M33's: 15.70 s, a peak of 3,763.7 MB resident, saved in 0.33 s; read back by the requests | 15.91 s; 3,763.6 MB | measured |
| The request's layout at 512 + 512 tokens (`tensor model-sizes`) | 222 columns of 2^24 cells in 15 parts, n = 32 | 211 columns, n = 32 | derived |
| The control, M15's slice at 1,024 positions, just before the full request | 20.069 s | 21.640 s | measured |
| The full request, 512 + 512 tokens at a piece of 2^25: the witness and the proof | 344.4 s and 1,743.4 s, 2,087.8 s in all, 104.0 times the control | 362.6 s and 1,674.8 s, 2,037.4 s; 94.2 times | measured; the multiples derived |
| Its peak memory; the machine's swap-outs during it | 7.55 GB of footprint, 9.40 GB resident (the mapped files' pages counted); none | 7.56 GB, 7.32 GB; none | measured |
| Its proof; verified natively | 9,674,520 bytes; 0.256 s | 9,638,792 bytes; 0.269 s | measured |
| The guest on that proof, exit code 0 at every stage | 241,548,165 PGU reported; 254,977,714 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^25 | 240,764,367 PGU; 254,144,346 PGU | measured; derived |
| M18's request of 16 + 16 tokens at a piece of 2^22 | 75.14 s, the request in 15 columns, one a part; the guest 118,307,446 PGU reported, 125,646,513 PGU with the input rows | 47.25 s, in 4 columns; 117,154,829 PGU, 124,444,192 PGU | measured; derived |

- **One case is new**, case 54, a column of the wrong part: a proof made with block 0's first segment, its
  LayerNorm's rows, and block 1's trading places in the layout, refused by the request's batching
  (`model/src/verify.rs:280:5`, "batching of the request: the claims do not match the committed value"). The other
  53 cases are refused where M33's run refused them, each with the same message (the two records' lines compared
  case by case).
- **The layout**, derived from GPT-2 124M's description by `tensor model-sizes` (its lines in the transcript): at
  512 + 512 tokens a part for the embedding, one for each of the 12 blocks and one for the head, then the last part,
  222 columns where M33's program took 211, n unchanged at 32; at 16 + 16 tokens, where the request's cells took 4
  columns, one column a part, 15.
- **The guest's gas on the full request rose by 783,798 PGU, 0.33 %**: the opening of the request by 471,910 PGU,
  for its 11 more columns, and the batching by 309,451 PGU, whose equality polynomials of the segments' places share
  fewer factors from one segment to the next when each part starts again at a column boundary
  (`tensor_verify::tables::eq_high`); the other stages moved by less than 3,000 PGU each (derived:
  `python3 -I model/m37_layout.py`, section 6, from this record's and M33's stage lines). The projection for the
  added columns alone, at the rate a column of the request's opening cost in M33's run, was 588,518 PGU (projected,
  the same script, section 3).
- **M18's request of 16 + 16 tokens is slower**: 75.14 s, where M33's run took 47.25 s. Its 15 parts take a column
  of 2^24 cells each, where its cells took 4, so the vector committed, encoded and opened is of 2^28 cells where it
  was of 2^26. Its guest's gas rose by 1,152,617 PGU, 0.98 % (derived, the same script). The builds taking turns on
  this request, and on Gemma 3 270M's and Llama 3.2 1B's, are in [`M37-layout.md`](M37-layout.md).
- **The third public value is the description's SHA-256**, `0f71adab…e426`, as since M28: the claim, 4,162 bytes,
  then `C`, then the SHA-256, 4,226 bytes in all.
- **The slice's and the block's guest programs** are those of M15's and M17's records, unchanged; build A's two
  recorded programs and their crates are untouched (the section after the transcript).
- **M34's proof**, the asset of the release `v0.2.0`, of M33's program, verifies at the tag with the tag's script,
  which refuses its nine changed cases, and the verifier of this program refuses it as another program's (the last
  section).

## What was not measured, and what is left open

- **Only GPT-2 124M here.** Gemma 3 270M's and Llama 3.2 1B's requests of 16 + 16 tokens and their tamper cases with
  this program are in [`M37-layout.md`](M37-layout.md); their full requests were not run. Llama 3.1 8B's layout alone
  is derived there, from its description.
- **No SP1 proof, and nothing on a card.** The guest ran in SP1's executor with gas estimation on; SP1's set-up of
  the program on a card, and its compressed proof, were not run. A proof of this program on a card needs a GPU: a
  stated cost in GPU-hours and the maintainer's decision.
- **No smaller memory.** The prover still holds every block; the layout lets a later prover commit a block's
  columns before the later blocks exist, and this run does not do it.
- **The full request's time beside M33's run**: one run each, on the same laptop, its other programs open during
  both. The control, whose code did not change, took 20.069 s here and 21.640 s there; the commitment of the request
  took 312.1 s here and 285.9 s there, its opening 336.5 s and 308.7 s, the witness 344.4 s and 362.6 s. The time
  the layout costs is measured with the builds taking turns on the requests of 16 + 16 tokens
  ([`M37-layout.md`](M37-layout.md)), not on the full request.
- **The guest's memory** under SP1's bump allocator was not measured.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the command
  `tensor` of `crates/tensor-host/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m19_full.py` reads them when given this record's path, and refuses a record whose figures
  do not hold together (`tests/stage4/test_m19_full.py`). `crates/tensor-model-verifier/tests/record.rs` holds
  `program.txt` to this record's line `RESULT model_program`, and this record's `R`, made by streaming, to M27's.
  `model/m37_layout.py` reads this record's guest beside M33's.
- **The commit.** The run was made at commit `ba88b62`, RMSNorm's change, with this milestone's changes to the crates
  and to `model/m19_full.py` in the working tree, not yet committed: the lines after `git status` list them. The
  commit that adds this record carries them as they ran; the program's size, SHA-256 and key tie the run to
  `programs/tensor-model-guest` and `program.txt`.
- **A run before this one**, on the same code, made the same program, refused the same 54 cases and stopped at its
  last step, where `model/m19_full.py` did not yet read the field `description_sha256` that `tensor model-sizes` now
  prints. The reader was mended and the exit test run again, whole: this is that run.
- **The laptop's other programs were open** during the run.

## Transcript

The whole output of `scripts/m19-exit-test.sh`, run once on the development machine in 3,951 s (00:33 to 01:39 UTC,
its log's first and last write); it ended with exit code 0.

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
ba88b62
$ git status --porcelain -- crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-model-guest crates/tensor-host descriptions/gpt2-124m.txt model/m19_full.py scripts/m19-exit-test.sh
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
 M model/m19_full.py
?? crates/tensor/model/src/layout.rs
(these files differ from the commit)
$ sha256sum out/gpt2-int.bin tests/requests/gpt2-512x512.txt tests/requests/gpt2-16x16.txt
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
18380e9e73a344ae8572c406fce2d38adb3527f89af78b5558793e2b38d64753  tests/requests/gpt2-512x512.txt
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt

## Build crates/tensor: the slice's, the block's and the whole model's prover and verifier, no SP1
$ (cd crates/tensor && cargo build --release --locked)
    Finished `release` profile [optimized] target(s) in 0.06s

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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.10s
test circuit::tests::the_squares_cover_the_lower_triangle_once ... ok
test claim::tests::a_claim_reads_back ... ok
test circuit::tests::a_column_is_the_sum_of_its_boxes ... ok
test circuit::tests::sides_are_cut_by_their_binary_digits ... ok
test gpt2::tests::gpt2s_identifier ... ok
test circuit::tests::a_column_finds_its_places_in_its_boxes ... ok
test desc::tests::gpt2s_description_is_gpt2s_sizes ... ok
test circuit::tests::a_box_above_the_cap_is_cut_in_the_order_of_its_entries ... ok
test desc::tests::a_changed_or_misordered_description_is_refused ... ok
test layout::tests::a_request_of_one_column_or_less_keeps_its_height ... ok
test desc::tests::a_changed_gemma3_description_is_refused_by_its_template ... ok
test layout::tests::each_part_starts_a_column_and_its_segments_go_longest_first ... ok
test rotary::tests::gemma3s_local_blocks_are_its_descriptions ... ok
test pubs::tests::each_value_is_its_own_extension ... ok
test layout::tests::an_empty_part_is_refused - should panic ... ok
test desc::tests::the_three_models_of_stage_2_are_described ... ok
test gpt2::tests::an_indicator_whose_factors_share_a_variable_is_refused - should panic ... ok
test rotary::tests::r_holds_every_value_of_the_file_once ... ok
test gpt2::tests::r_holds_every_value_of_the_file_once ... ok
test gpt2::tests::no_lookup_reads_a_products_output ... ok
test gpt2::tests::the_request_is_laid_block_by_block ... ok
test rotary::tests::no_lookup_reads_a_products_output ... ok
test gpt2::tests::the_whole_model_holds_together ... ok
test rotary::tests::the_models_hold_together ... ok
test rotary::tests::the_request_is_laid_block_by_block ... ok
test gpt2::tests::the_statement_is_the_one_before_the_library ... ok
test result: ok. 26 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test commit::tests::a_stores_columns_are_its_laid_vector ... ok
test store::tests::zeros_are_the_vector_of_zero_elements_and_can_be_written_and_grown ... ok
test commit::tests::the_batching_is_accepted_by_the_whole_requests_verifier_at_any_hold ... ok
test store::tests::values_whose_pages_go_back_are_read_again_from_the_file ... ok
test witness::tests::rows_are_direct ... ok
test commit::tests::the_commitment_is_the_first_slices_at_any_number_of_columns ... ok
test commit::tests::the_opening_is_accepted_by_the_whole_requests_verifier ... ok
test result: ok. 7 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test gemma3_270m_16x16_with_the_stand_in ... ignored
test a_reply_or_a_description_that_is_not_the_models_is_refused ... ok
test a_mapped_store_gives_the_same_proof ... ok
test a_whole_request_of_each_synthetic_gemma3_model_verifies ... ok
test a_changed_word_at_each_place_is_refused ... ok
test every_tamper_case_is_refused_for_its_reason ... ok
test result: ok. 5 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 27.07s
test a_reply_a_description_or_a_claim_that_is_not_the_models_is_refused ... ok
test a_mapped_store_gives_the_same_proof ... ok
test a_changed_word_at_each_place_is_refused ... ok
test a_whole_request_of_each_synthetic_llama3_model_verifies ... ok
test every_tamper_case_is_refused_for_its_reason ... ok
test the_tamper_cases_with_r_from_the_mapped_file_are_those_in_memory ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 49.55s
test gpt2s_proof_with_r_from_the_mapped_file_is_the_one_in_memory ... ok
test gemma3s_proof_with_r_from_the_mapped_file_is_the_one_in_memory ... ok
test llama3s_proof_with_r_from_the_mapped_file_is_the_one_in_memory ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.78s
test gpt2_16x16_with_the_stand_in ... ignored
test the_claim_is_crates_claims_but_for_the_version_and_the_mode ... ok
test a_reply_that_is_not_the_models_is_refused_by_the_witness ... ok
test one_argument_and_the_largest_piece_verify_too ... ok
test a_changed_word_at_each_place_is_refused ... ok
test a_mapped_store_and_a_streamed_batching_give_the_same_proof ... ok
test a_whole_request_of_each_synthetic_model_verifies ... ok
test every_tamper_case_is_refused_for_its_reason ... ok
test result: ok. 7 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 20.10s
test gemma3_270ms_r_by_streaming_is_r ... ignored
test gpt2s_r_by_streaming_is_r ... ignored
test gemma3s_r_by_streaming_is_r ... ok
test r_by_streaming_is_r_and_reads_back ... ok
test llama3s_r_by_streaming_is_r ... ok
test result: ok. 3 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.23s
test no_second_quotient_at_any_width_the_caps_allow ... ok
test rmsnorm_second_quotient_at_width_4096 ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test poly::tests::the_table_and_the_folds_agree_with_the_definition ... ok
test ntt::tests::the_codeword_holds_the_multilinear_polynomial ... ok
test slice::tests::a_slice_file_reads_back_as_written ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test every_check_of_the_verifier_fires_and_no_moved_word_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.83s
test an_honest_proof_is_accepted_and_changes_to_it_are_refused ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.30s
test the_tree_of_a_folded_codeword ... ok
test the_tree_of_digests ... ok
test the_leaves_of_the_rows_states ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
test layout::tests::segments_are_aligned_and_the_sizes_are_the_slices ... ok
test tables::tests::shared_high_factors_are_each_segments_own ... ok
test sponge::tests::a_second_challenge_permutes_again ... ok
test field::tests::signed_integers ... ok
test field::tests::seven_is_not_a_square_and_the_roots_have_their_order ... ok
test field::tests::two_to_the_128_modulo_g ... ok
test sponge::tests::a_path_leads_to_its_root ... ok
test tables::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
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
warning: tensor-host@0.1.0: tensor-guest built at 2026-12-18 04:21:19
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-full-guest built at 2026-12-18 04:21:19
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-model-guest built at 2026-12-18 04:21:43
    Finished `release` profile [optimized] target(s) in 0.71s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of crates/tensor-host: the slice's guest (M15); the block's guest (M17); the whole model's guest on synth-b at its smallest piece, accepted, and each tamper case refused in it for its reason
$ (cd crates/tensor-host && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_block_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.52s
test a_gemma3_request_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 49.26s
test the_units_run_and_agree_with_the_native_computation ... ok
test the_guest_accepts_a_proof_and_refuses_changed_ones ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 6.96s
test a_llama3_request_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 40.63s
test the_time_of_each ... ignored, a timing, not a check
test many_states_as_each_alone ... ok
test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_request_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.88s
test the_model_guest_as_built_is_the_recorded_program ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.96s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test every_tamper_case_is_refused_for_its_reason_natively_and_in_the_guest ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 39.48s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest programs: the slice's, as M15's record after Q35 has it; the block's, as M17's record has it; and the whole model's, a program of its own with its own key
$ <repo>/crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ <repo>/crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9
$ <repo>/crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=1622640 sha256=c3bb3e474eaded855d65387e0df68bb8ec6b4b42f1a8ec8f3986e292ce892325 vkey=0x00b544c08ef6f5e192b995fe71e2c638ddaae50e5786c5ba4d1358f18c2f941a setup_s=0.780

## GPT-2 124M laid out at each number of positions, half of them the reply, without a witness
$ <repo>/crates/tensor-host/target/release/tensor model-sizes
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

## R of the whole weights file: the file checked by crates/model, every array laid out, committed
$ <repo>/crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 log_n=27 columns=8 streamed=yes commit_s=15.703 peak_rss_MB=3763.7 save_s=0.328 saved_bytes=1073742136 description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 sizes=12,768,12,6,3072,50257,1024,22528,14
       16.04 real       129.03 user        58.23 sys
          3763683328  maximum resident set size
                   0  swaps
          3232255048  peak memory footprint

## Step 1, the control: M15's slice at 1,024 positions, its data and its proof
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 10 out/m19/slice-1024.bin
RESULT data T=1024 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=fa1233dbb520dfcb0eb9da4e2b5630a45c87c6faff08d322a95e65019a02a2e2 u_checked=yes
RESULT swapouts run=control when=before pages=67410722
$ <repo>/crates/tensor-host/target/release/tensor prove out/m19/slice-1024.bin out/m19/slice-proof-1024.bin
RESULT phase T=1024 phase="commitment of the request" seconds=10.500
RESULT phase T=1024 phase="lookup argument" seconds=2.926
RESULT phase T=1024 phase="zero-check" seconds=1.042
RESULT phase T=1024 phase="matrix product" seconds=0.008
RESULT phase T=1024 phase="batching" seconds=0.422
RESULT phase T=1024 phase="opening of the request" seconds=3.181
RESULT phase T=1024 phase="opening of R" seconds=1.637
RESULT prove T=1024 threads=14 commit_R_s=3.503 witness_s=0.267 proof_s=19.802 request_s=20.069 verify_native_s=0.086 proof_bytes=4082824 peak_rss_MB=8655.1 peak_rss_after_R_MB=1394.1 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       23.72 real       233.91 user        43.68 sys
          8655126528  maximum resident set size
                   0  swaps
          9909625112  peak memory footprint
RESULT swapouts run=control when=after pages=67410722

## Step 2, the full request at a piece of 2^25: the witness from the integer model, R, the proof, the claim, the verifier natively; the cells and the products' outputs in files of out/m19/store, mapped into memory
RESULT free run=request1024 pages_free=552261 pages_inactive=284255 pages_speculative=4819 swap_used="1100.62M"
RESULT swapouts run=request1024 when=before pages=67410722
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt 25 out/m19/request-1024-25.proof out/m19/request-1024-25.claim out/m19/store
RESULT model_witness T=1024 piece=25 part="the forward pass of crates/model" seconds=0.795
RESULT model_witness T=1024 piece=25 part="the cells and the products' outputs" seconds=273.017
RESULT model_witness T=1024 piece=25 part="the uses of the tables' rows" seconds=70.592
RESULT model_witness T=1024 piece=25 part="the table of exceptions" seconds=0.008
RESULT model_phase T=1024 piece=25 phase="commitment of the request" seconds=312.130
RESULT model_phase T=1024 piece=25 phase="the trees' leaves" seconds=107.604
RESULT model_phase T=1024 piece=25 phase="lookup arguments" seconds=155.958
RESULT model_phase T=1024 piece=25 phase="zero-checks" seconds=433.989
RESULT model_phase T=1024 piece=25 phase="products" seconds=5.105
RESULT model_phase T=1024 piece=25 phase="batching" seconds=377.427
RESULT model_phase T=1024 piece=25 phase="opening of the request" seconds=336.523
RESULT model_phase T=1024 piece=25 phase="opening of R" seconds=14.642
RESULT model_work T=1024 piece=25 nonces=lookups.work:217690,open.request.work:73583,open.weights.work:187771 search_s=0.037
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
RESULT model_prove T=1024 P=512 R=512 piece=25 threads=14 store=mapped cells_elements=3524378227 outputs_elements=396886528 R_values_s=0.216 witness_s=344.425 commit_R_s=0.452 proof_s=1743.413 request_s=2087.838 verify_native_s=0.256 proof_bytes=9674520 peak_rss_MB=9400.2 peak_rss_after_witness_MB=9400.2 peak_rss_after_R_MB=9400.2 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=1024 piece=25 domains=198 products=102 arguments=180 cut_sumchecks=105 zero_values=12014 cut_values=2963 cut_values_every_input=16983 leaves=5291248833 request_used=3524398702 request_log_n=32 request_columns=222 r_used=124663300 r_log_n=27 r_columns=8 log_e=12 exceptions=3793 rows_used_range=131071 rows_used_gelu=14010 rows_used_small=42 rows_used_exp=22528
RESULT model_claim T=1024 piece=25 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=14aa4d0bde97e539291d1c118e96470720e3ec5e66961057a391000e6922a96e claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
     2089.07 real      9301.23 user      4613.11 sys
          9400172544  maximum resident set size
                   0  swaps
          7548073072  peak memory footprint
RESULT swapouts run=request1024 when=after pages=67410722

## Step 3, the full request's verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m19/request-1024-25.claim out/m19/request-1024-25.proof
RESULT model_guest T=1024 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=1024 stop=1 stage="claim" exit=0 cycles=17509688 gas=21424431 gas_of_stage=21421220 poseidon2=263 sha_compress=20 public_values_bytes=0 wall_s=0.3
RESULT model_guest T=1024 stop=2 stage="lookup arguments" exit=0 cycles=107547010 gas=107922200 gas_of_stage=86497769 poseidon2=184030 sha_compress=20 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=1024 stop=3 stage="zero-checks" exit=0 cycles=156303717 gas=163188824 gas_of_stage=55266624 poseidon2=225371 sha_compress=20 public_values_bytes=0 wall_s=2.6
RESULT model_guest T=1024 stop=4 stage="products" exit=0 cycles=160410303 gas=167594946 gas_of_stage=4406122 poseidon2=229325 sha_compress=20 public_values_bytes=0 wall_s=2.6
RESULT model_guest T=1024 stop=5 stage="batching" exit=0 cycles=193765954 gas=203888971 gas_of_stage=36294025 poseidon2=229503 sha_compress=20 public_values_bytes=0 wall_s=3.1
RESULT model_guest T=1024 stop=6 stage="opening of the request" exit=0 cycles=210353907 gas=228237040 gas_of_stage=24348069 poseidon2=300879 sha_compress=11388 public_values_bytes=0 wall_s=3.5
RESULT model_guest T=1024 stop=7 stage="opening of R" exit=0 cycles=221718692 gas=241548165 gas_of_stage=13311125 poseidon2=372255 sha_compress=12266 public_values_bytes=4226 wall_s=3.7
RESULT model_guest public_values_bytes=4226 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000000020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c2000007501000014aa4d0bde97e539291d1c118e96470720e3ec5e66961057a391000e6922a96e0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## Step 4, M18's request at a piece of 2^22, where the logits' lookups are cut across arguments: the proof, the verifier natively and as SP1's guest
RESULT swapouts run=request32 when=before pages=67410722
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m19/request-32-22.proof out/m19/request-32-22.claim
RESULT model_witness T=32 piece=22 part="the forward pass of crates/model" seconds=0.039
RESULT model_witness T=32 piece=22 part="the cells and the products' outputs" seconds=0.052
RESULT model_witness T=32 piece=22 part="the uses of the tables' rows" seconds=1.051
RESULT model_witness T=32 piece=22 part="the table of exceptions" seconds=0.002
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=23.199
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.047
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.919
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.091
RESULT model_phase T=32 piece=22 phase="products" seconds=0.774
RESULT model_phase T=32 piece=22 phase="batching" seconds=5.497
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=22.427
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=14.038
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.209 witness_s=1.146 commit_R_s=0.457 proof_s=73.999 request_s=75.144 verify_native_s=0.128 proof_bytes=5288744 peak_rss_MB=7768.1 peak_rss_after_witness_MB=2516.4 peak_rss_after_R_MB=3607.0 R_from=saved R_values=memory description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=28 request_columns=15 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=6df4b8263972812c1a3e61588449732807c90e6450d27e6a60c8765bbf65f525 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       76.21 real       495.53 user       350.12 sys
          7768080384  maximum resident set size
                   0  swaps
          6268409904  peak memory footprint
RESULT swapouts run=request32 when=after pages=67410722
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m19/request-32-22.claim out/m19/request-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1166 gas=3211 gas_of_stage=3211 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=13138763 gas=16627822 gas_of_stage=16624611 poseidon2=15 sha_compress=20 public_values_bytes=0 wall_s=0.2
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=27293036 gas=30849869 gas_of_stage=14222047 poseidon2=24524 sha_compress=20 public_values_bytes=0 wall_s=0.5
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=55387763 gas=62691772 gas_of_stage=31841903 poseidon2=46050 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=57954826 gas=65545440 gas_of_stage=2853668 poseidon2=49779 sha_compress=20 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=81930440 gas=91312291 gas_of_stage=25766851 poseidon2=49945 sha_compress=20 public_values_bytes=0 wall_s=1.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=93562992 gas=105047508 gas_of_stage=13735217 poseidon2=121321 sha_compress=1238 public_values_bytes=0 wall_s=1.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=104912668 gas=118307446 gas_of_stage=13259938 poseidon2=192697 sha_compress=2054 public_values_bytes=258 wall_s=1.8
RESULT model_guest public_values_bytes=258 begin_with_claim=yes equal_claim_C_description=yes description_sha256=0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426 public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200006df4b8263972812c1a3e61588449732807c90e6450d27e6a60c8765bbf65f5250f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426

## Step 5: the tamper cases at a piece of 2^22, natively and in the guest
$ <repo>/crates/tensor-host/target/release/tensor model-tamper out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22
RESULT model_tamper made=54 cases_s=1293.9
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:505:5" message="proof reader: the proof's version is not 7" expected="proof reader: the proof's version is not 7" native="proof reader: the proof's version is not 7" gas=48561 witness="" change="the proof's version is 6, that of M28 to M32"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:508:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=48709 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:509:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=48664 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:301:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=17614553 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:510:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=48841 witness="" change="202 queries"
RESULT model_tamper case=6 name="lookups' work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=18948479 witness="" change="the nonce of the proof of work before the lookups' challenges + 1"
RESULT model_tamper case=7 name="request's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of the request: the proof of work before its queries does not hold" expected="opening of the request: the proof of work before its queries does not hold" native="opening of the request: the proof of work before its queries does not hold" gas=91352973 witness="" change="the nonce of the proof of work before the request's queries + 1"
RESULT model_tamper case=8 name="R's work" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="opening of R: the proof of work before its queries does not hold" expected="opening of R: the proof of work before its queries does not hold" native="opening of R: the proof of work before its queries does not hold" gas=105084623 witness="" change="the nonce of the proof of work before R's queries + 1"
RESULT model_tamper case=9 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:130:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=18950079 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=10 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=18951285 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=11 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=18951967 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=12 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:144:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=18958398 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=13 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=28998595 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=14 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=30852447 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=15 name="zero round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=61956994 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=16 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=62211419 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=17 name="cut round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=62424965 witness="" change="a round of a cut domain's sumcheck at a further argument's point (logits) + 1"
RESULT model_tamper case=18 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:407:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=62547274 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (logits) + 1"
RESULT model_tamper case=19 name="product round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=65385584 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=20 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:438:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=65414644 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=21 name="batch round" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=75640233 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=22 name="row" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=91372491 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=23 name="R's path" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=105101874 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=24 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=118305898 witness="" change="a word after the proof"
RESULT model_tamper case=25 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=118305274 witness="" change="the proof's last word removed"
RESULT model_tamper case=26 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=18948479 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=27 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=46724 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=28 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=46815 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=29 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:501:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=48373 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=30 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the semantics identifier is not intgpt2-v1" expected="the claim: the semantics identifier is not intgpt2-v1" native="the claim: the semantics identifier is not intgpt2-v1" gas=48953 witness="" change="the semantics identifier intgpt2-v2"
RESULT model_tamper case=31 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=49843 witness="" change="the request twice in one claim"
RESULT model_tamper case=32 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=49086 witness="" change="the prompt's first token removed"
RESULT model_tamper case=33 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:519:25" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=48985 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=34 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=18948479 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=35 name="description" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=18948568 witness="" change="the model's name in the description with a letter more"
RESULT model_tamper case=36 name="described sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:75:5" message="lookup argument: the proof of work before its challenges does not hold" expected="lookup argument: the proof of work before its challenges does not hold" native="lookup argument: the proof of work before its challenges does not hold" gas=17208654 witness="" change="a layer fewer in the description (one more for a model of one)"
RESULT model_tamper case=37 name="unbuilt operation" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:499:86" message="the description: this program does not prove RMSNorm" expected="the description: this program does not prove RMSNorm" native="the description: this program does not prove RMSNorm" gas=37491 witness="" change="RMSNorm for LayerNorm in the description"
RESULT model_tamper case=38 name="embedding" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=30979555 witness="relation 1 of embed is not zero at index 0; relation 5 of ln1 rows is not zero at index 0; relation 0 of ln1 is not zero at index 0; relation 3 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=39 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=62814036 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=40 name="weight" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=31930796 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=41 name="later" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=31930802 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=42 name="residual" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=32625271 witness="relation 1 of r1 is not zero at index 0; relation 5 of ln2 rows is not zero at index 0; relation 0 of ln2 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=43 name="product output" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=62916611 witness="" change="the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=44 name="LayerNorm" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=31319672 witness="relation 5 of ln1 is not zero at index 0" change="the first LayerNorm's output of block 0 + 1 at index 0"
RESULT model_tamper case=45 name="shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28155437 witness="relation 3 of ln1 rows is not zero at index 0; relation 3 of ln1 is not zero at index 0; relation 3 of ln1 is not zero at index 1; lookup 11 of ln1 at index 1: 765 is not below 2^9; relation 3 of ln1 is not zero at index 2; relation 3 of ln1 is not zero at index 3; lookup 11 of ln1 at index 3: 582 is not below 2^9; relation 3 of ln1 is not zero at index 4" change="the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it"
RESULT model_tamper case=46 name="GELU's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28155437 witness="relation 5 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (8175, 18446744069414583785) is not a row of Gelu" change="GELU's value + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=47 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28155437 witness="lookup 2 of q at index 0: 73410 is not below 2^16" change="a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=48 name="last block" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=61449313 witness="relation 1 of r2 is not zero at index 0" change="the residual after block 11's MLP + 1 at its first element"
RESULT model_tamper case=49 name="logit" refused=yes exit=1 public_values_bytes=0 location="model/src/draw.rs:49:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=61957001 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=50 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28155437 witness="lookup 9 of logits at index 983040: 281474976645110 is not below 2^16; lookup 9 of logits at index 983041: 281474976645111 is not below 2^16; lookup 9 of logits at index 983046: 281474976645116 is not below 2^16; lookup 9 of logits at index 983047: 281474976645118 is not below 2^16; lookup 9 of logits at index 983048: 281474976645117 is not below 2^16; lookup 9 of logits at index 983049: 281474976645119 is not below 2^16; lookup 9 of logits at index 983051: 281474976645107 is not below 2^16; lookup 9 of logits at index 983052: 281474976645113 is not below 2^16" change="the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=51 name="GELU" refused=yes exit=1 public_values_bytes=0 location="model/src/opening.rs:82:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=105102131 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=52 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28155437 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=53 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:319:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=28155437 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper case=54 name="wrong part" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:280:5" message="batching of the request: the claims do not match the committed value" expected="batching of the request: the claims do not match the committed value" native="batching of the request: the claims do not match the committed value" gas=88797665 witness="" change="the first column of block 1's ln1 rows (2^5 cells) laid in block 0's part, at the place of block 0's, and block 0's in block 1's part"
RESULT model_tamper made=54 refused=54

## Step 6: the derived figures, from the RESULT lines above
$ python3 -I model/m19_full.py <log of this run>
== 1. the run (measured): Apple M4 Pro, 14 CPUs, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1
   the slice's guest program: the program of research/runs/M15-q35-rerun.md, unchanged; the block's: the program of research/runs/M17-block.md, unchanged
   the whole model's guest program (crates/tensor-model-guest): 1,622,640 bytes, SHA-256 c3bb3e474eaded855d65387e0df68bb8ec6b4b42f1a8ec8f3986e292ce892325, key 0x00b544c08ef6f5e192b995fe71e2c638ddaae50e5786c5ba4d1358f18c2f941a
   the full request: 512 + 512 tokens; M18's: 16 + 16; their commitment, the weights file's SHA-256, 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
== 2. GPT-2 124M laid out (derived by `tensor model-sizes`; half the positions the reply; one row of exceptions); a domain whose lookups are more than a piece is cut across arguments, one lookup whole in one
       2 positions:      4,840,363 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 1 (0), 1 (0), 1 (0); the request      3,939,486 elements (15 column(s) of 2^22)
       4 positions:      9,702,033 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 1 (0), 1 (0), 1 (0); the request      7,706,377 elements (15 column(s) of 2^23)
       8 positions:     19,489,885 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 2 (0), 1 (0), 1 (0); the request     15,279,327 elements (15 column(s) of 2^24)
      16 positions:     39,323,637 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 3 (0), 1 (0), 1 (0); the request     30,572,107 elements (15 column(s) of 2^24)
      32 positions:     80,023,333 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 5 (0), 2 (0), 1 (0); the request     61,745,187 elements (15 column(s) of 2^24)
      64 positions:    165,551,493 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 14 (1), 3 (0), 1 (0); the request    126,441,427 elements (15 column(s) of 2^24)
     128 positions:    353,122,885 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 27 (2), 6 (0), 2 (0); the request    265,234,227 elements (28 column(s) of 2^24)
     256 positions:    794,325,957 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 66 (16), 14 (1), 3 (0); the request    580,421,107 elements (42 column(s) of 2^24)
     512 positions:  1,940,973,253 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: 132 (69), 39 (2), 8 (0); the request  1,361,199,987 elements (94 column(s) of 2^24)
   1,024 positions:  5,291,232,453 leaves of lookups; arguments (and sumchecks of cut domains) at 2^24, 2^26, 2^28: none (none), 102 (52), 27 (1); the request  3,524,378,227 elements (222 column(s) of 2^24)
   the full request: 5,291,232,453 leaves, each lookup over its domain's padded side, where section 3 of the note counts 3,262,477,312 lookups, inside the boxes: 1.62 times (derived)
== 3. R of the whole weights file (measured)
   R = 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777: 134,217,728 elements, committed in 15.70 s, by streaming from the mapped file, and saved; peak 3.76 GB resident
== 4. the control: M15's slice at 1,024 positions proved again just before the full request (measured)
   20.069 s here; 20.703 s in research/runs/M15-q35-rerun.md: 0.97 times, the same slice on the same laptop
== 5. the full request on the laptop's CPU, at a piece of 2^25 (measured; it predicts no GPU)
   the witness 344.4 s, the proof 1743.4 s: the request 2087.8 s = 34.8 minutes = 104.0 times the control (derived); R committed once a model in 0.45 s; 14 threads; the proof 9,674,520 bytes, verified natively in 0.256 s
   before it the machine left 13.78 GB free, inactive or speculative, with 1100.62M of swap in use; its peak memory: 7.55 GB of footprint and 9.40 GB resident (/usr/bin/time -l; resident counts the pages of the mapped files); the machine's swap-outs over it: 0.00 GB
   198 domains, 102 products, 5,291,248,833 leaves of lookups in 180 arguments, 105 sumchecks of cut domains; the request 3,524,398,702 elements (2^32, 222 columns), R 124,663,300; exceptions 3793 (2^12 rows); rows of the tables used: ranges 131,071, GELU 14,010, the small table 42, EXP 22,528
   the mapped files: the request's cells, 3,524,378,227 elements, and the products' outputs, 396,886,528, at 8 bytes an element: 31.4 GB on disk while the prover runs (derived)
   the values the sumchecks over domains give: the zero-checks 12,014, the 105 sumchecks of cut domains 2,963, those of the inputs their lookups read, where every input but a product's output would be 16,983 (counted by the prover on its statement)
   never held whole (derived): the request's codeword at rate 1/2, 222 columns of 2^25 elements, 59.6 GB, hashed eight columns at a time; the batching's vector in the extension, 2^32 elements, 68.7 GB, streamed column by column until it is folded to 2^26, 1.07 GB
   by phase, measured beside the plan's projection at 2^25 (model/item14_plan.py, from M15's slice; projected):
      witness                       344.4 s measured,     22.3 s projected,  15.48 times
      commitment of the request     312.1 s measured,    649.2 s projected,   0.48 times
      lookup argument               263.6 s measured,    323.7 s projected,   0.81 times
      zero-check                    434.0 s measured,     74.4 s projected,   5.83 times
      matrix product                  5.1 s measured,      0.2 s projected,  24.68 times
      batching                      377.4 s measured,     31.9 s projected,  11.83 times
      opening of the request        336.5 s measured,    207.5 s projected,   1.62 times
      opening of R                   14.6 s measured,     27.5 s projected,   0.53 times
      in all                       2087.8 s measured,   1336.7 s projected,   1.56 times
   the plan's arguments at 2^25: 105 (projected, section 3's lookups in boxes); the statement's: 180 (derived, each lookup over its domain's padded side)
   the lookup phases (the trees' leaves, lookup arguments) took 263.6 s of the proof's 1743.4 s (15%); if their time is in proportion to the leaves (an assumption: each argument is padded to a power of two), leaves laid box by box, as section 3 counts the lookups, would take 101.1 s less, 6% of the proof (derived)
== 6. the full request's verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)
   one tree an argument (Q35), a domain whose lookups are more than a piece cut across arguments, a piece of 2^25, 180 arguments: read 3,211; claim 21,421,220; lookup arguments 86,497,769; zero-checks 55,266,624; products 4,406,122; batching 36,294,025; opening of the request 24,348,069; opening of R 13,311,125
      in all 241,548,165 PGU reported, 221,718,692 cycles, 372,255 calls of Poseidon2; with the input rows SP1's report leaves out (9,679,411 bytes at 1.387 PGU a byte, derived): 254,977,714 PGU = 2.55 x 10^8, 0.85 of D-024's line (3.00 x 10^8 PGU), in this form and at this piece; the claim's stage, which builds GPT-2's statement, 8% of it
      the plan's projection at 2^25: 176,226,134 PGU = 1.76 x 10^8, the proof 8.58 MB (projected); measured 1.45 times it, the proof 1.13 times
      SP1's own part at M12's rate (projected, a time of M12's third machine): 30.94 s
   the zero-checks (Q36), with the 105 sumchecks of cut domains in the same stage: 55,266,624 PGU measured, 21.7% of the guest's gas; section 4's price at 2^25, 6,733 rounds of degree 6 at M15's unit after Q35 (model/stage4_b.py): 17,359,276 PGU (derived); measured over price 3.18, where M17 measured 3.55 for one block at 16 positions and 3.15 for one block at 128 positions
   public values: the claim's 4162 bytes as this script encodes SPEC-0001's section 10 again from the request file and R, then C and the SHA-256 of GPT-2 124M's description, descriptions/gpt2-124m.txt (4226 bytes)
== 7. M18's request at a piece of 2^22, which cuts the logits across arguments (measured)
   27 arguments, 2 sumchecks of cut domains; the request 75.14 s; the proof 5,288,744 bytes, accepted natively and by the guest: 118,307,446 PGU reported, 125,646,513 PGU with the input rows
== 8. the tamper cases (measured: natively and in the guest, on M18's request at a piece of 2^22)
   54 of 54 refused, each with exit code 1, no public values, and its message and file word for word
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
   54 wrong part: the first column of block 1's ln1 rows (2^5 cells) laid in block 0's part, at the place of block 0's, and block 0's in block 1's part: model/src/verify.rs:280:5, 'batching of the request: the claims do not match the committed value'
   A refused case shows that this change was refused, and nothing about changes that were not tried

wall time of this script: 3951 s
```

## Build A's two recorded programs, and the slice's and the block's crates, after the exit test

Run on the same machine after the transcript, in the same working tree, to show that this milestone changed neither
of build A's recorded programs nor the crates of M15's slice and M17's block (`CLAUDE.md`, "The two guest programs"
and "Build B's recorded program"). The two `git diff` commands printed nothing: no file under those folders differs
from commit `580aee0`, `main` before this milestone, in the working tree; nor did `git status`, which lists the
files git does not track yet.

```
$ git rev-parse --short HEAD
ba88b62
$ git diff --stat 580aee0 -- crates/guest crates/guest-gemma3 crates/model crates/gemma3 crates/claim crates/check crates/verifier crates/verifier-gemma3 crates/sp1
$ git diff --stat 580aee0 -- crates/tensor/full crates/tensor/verify crates/tensor/prove crates/tensor/full-prove crates/tensor-guest crates/tensor-full-guest
$ git status --porcelain -- crates/guest crates/guest-gemma3 crates/model crates/gemma3 crates/claim crates/check crates/verifier crates/verifier-gemma3 crates/sp1 crates/tensor/full crates/tensor/verify crates/tensor/prove crates/tensor/full-prove crates/tensor-guest crates/tensor-full-guest
```

## M34's proof, the asset of the release `v0.2.0`, after the exit test

Run on the same machine after the transcript. M34's proof is of M33's program, the one `program.txt` recorded from
13 to 18 Dec 2026. At the tag `v0.2.0` (commit `cc176ff`), exported from git into the ignored folder `out/m37/v020`,
with the release's file in that export's `out/release-v0.2.0/`, the tag's own script held the file to the tag's
`SHA256SUMS`, verified it and refused its nine changed cases, exit code 0. Then the verifier of this commit, which
expects the program this record ran, refused the same file as another program's, exit code 1. M27's proof, of the
program recorded on 9 Dec 2026, and M32's, of M30's program, are not on this machine and were not run again;
`crates/tensor-model-verifier/tests/record.rs` holds the program `program.txt` records to differ from M27's, M28's,
M29's, M30's and M33's.

```
$ mkdir -p out/m37/v020
$ git archive v0.2.0 | tar -x -C out/m37/v020
$ mkdir -p out/m37/v020/out/release-v0.2.0
$ cp out/release-v0.2.0/gpt2-124m-512x512-build-b.proof out/m37/v020/out/release-v0.2.0/
$ (cd out/m37/v020 && scripts/verify-release-b.sh)

## The proof file, in out/release-v0.2.0, against release/v0.2.0/SHA256SUMS
492416aac42ec150309a2ee47306c2c95707afb6c44735305910e4758b3ca4c0  gpt2-124m-512x512-build-b.proof  (1276795 bytes) OK

## Build of the verifier, which needs neither the SP1 SDK nor protoc nor the Succinct toolchain
    Finished `release` profile [optimized] target(s) in 20.59s

## The proof, verified against the tracked request, the recorded R and GPT-2 124M's description
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/gpt2-124m-512x512-build-b.proof --request tests/requests/gpt2-512x512.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
expected program: build B's guest of a whole request, verifying key hash 0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3, guest file of 1609104 bytes with sha256 cfcd7e44bc340490cee9daffe626df9312637825541123dbccf5200355706052, SP1 6.10.0
expected claim: version 3 mode 2 root R 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 semantics intgpt2-v1 prompt 512 tokens reply 512 tokens; 4162 bytes, sha256 7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
expected description: the file descriptions/gpt2-124m.txt, 729 bytes, sha256 0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
not compared: the request file names the commitment H 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a (SHA-256 of the weights file), which build B's claim does not hold; that R and H are of one file is checked outside the proof
proof file: 1276795 bytes, sha256 492416aac42ec150309a2ee47306c2c95707afb6c44735305910e4758b3ca4c0
check: a compressed proof for SP1 circuit version v6.1.0
check: the hash of the verifying key is the one of the expected program
check: the exit code of the run is 0
check: the public values in the file, 4226 bytes, have the SHA-256 that the proof commits to
check: SP1's verifier for compressed proofs accepts the proof, for that key and those values
check: the public values begin with the expected claim, 4162 bytes
check: then 32 bytes, the request's root C; reported, not required: C 733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f
check: then 32 bytes, the SHA-256 of the expected description, 0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426, and nothing else
VERIFIED

## The changed copies, each with one thing changed
in out/release-v0.2.0/changed-b:
  semantics.txt: the request with another semantics identifier
  prompt.txt: the request with prompt token 0 changed from 464 to 465
  reply.txt: the request with reply token 511 changed from 373 to 374
  description.proof: the proof file with one bit of the description's SHA-256 in its public values changed
  flipped.proof: the proof file with one bit of byte 638397 of 1276795 changed
  half.proof: the first 638397 bytes of the proof file
  short.proof: the proof file without its last byte

## The verifier on the proof, on another R, on another model's description, on changed claims, on changed public values, on a changed and two truncated proofs
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/gpt2-124m-512x512-build-b.proof --request tests/requests/gpt2-512x512.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
VERIFIED
CASE 1 pass: accepted, exit code 0
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/gpt2-124m-512x512-build-b.proof --request tests/requests/gpt2-512x512.txt --root 06361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
REFUSED claim-root: the proof is about another claim: another root R of the weights
CASE 2 pass: refused for the expected reason, exit code 1
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/gpt2-124m-512x512-build-b.proof --request tests/requests/gpt2-512x512.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gemma-3-270m.txt
REFUSED description: the proof is about another model's description: its SHA-256 is 0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426, expected fee30044bd11ddae72b2b7a78cea9e4b1d72895db2494a87db1628c3f61e80c7
CASE 3 pass: refused for the expected reason, exit code 1
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/gpt2-124m-512x512-build-b.proof --request out/release-v0.2.0/changed-b/semantics.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
REFUSED claim-semantics: the proof is about another claim: another semantics identifier
CASE 4 pass: refused for the expected reason, exit code 1
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/gpt2-124m-512x512-build-b.proof --request out/release-v0.2.0/changed-b/prompt.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
REFUSED claim-prompt: the proof is about another claim: prompt token 0 is 464, expected 465
CASE 5 pass: refused for the expected reason, exit code 1
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/gpt2-124m-512x512-build-b.proof --request out/release-v0.2.0/changed-b/reply.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
REFUSED claim-reply: the proof is about another claim: reply token 511 is 373, expected 374
CASE 6 pass: refused for the expected reason, exit code 1
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/changed-b/description.proof --request tests/requests/gpt2-512x512.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
REFUSED public-values: the public values in the file are not those the proof commits to
CASE 7 pass: refused for the expected reason, exit code 1
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/changed-b/flipped.proof --request tests/requests/gpt2-512x512.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
REFUSED proof: SP1's verifier rejects the proof: failed to verify proof: invalid shard proof: invalid pcs opening proof: dense pcs verification failed: PCS error: Query failed to verify: root mismatch
CASE 8 pass: refused for the expected reason, exit code 1
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/changed-b/half.proof --request tests/requests/gpt2-512x512.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
REFUSED file: not a proof file: io error: unexpected end of file
CASE 9 pass: refused for the expected reason, exit code 1
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/changed-b/short.proof --request tests/requests/gpt2-512x512.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
REFUSED file: not a proof file: io error: unexpected end of file
CASE 10 pass: refused for the expected reason, exit code 1
VERIFIER cases=10 faults=0

BUILD B'S PROOF VERIFIED, 9 CHANGED CASES REFUSED
(exit code 0)
$ cargo build --release --locked --manifest-path crates/tensor-model-verifier/Cargo.toml
    Finished `release` profile [optimized] target(s) in 0.15s
$ crates/tensor-model-verifier/target/release/tensor-model-verify --proof out/release-v0.2.0/gpt2-124m-512x512-build-b.proof --request tests/requests/gpt2-512x512.txt --root 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 --description descriptions/gpt2-124m.txt
expected program: build B's guest of a whole request, verifying key hash 0x00b544c08ef6f5e192b995fe71e2c638ddaae50e5786c5ba4d1358f18c2f941a, guest file of 1622640 bytes with sha256 c3bb3e474eaded855d65387e0df68bb8ec6b4b42f1a8ec8f3986e292ce892325, SP1 6.10.0
expected claim: version 3 mode 2 root R 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 semantics intgpt2-v1 prompt 512 tokens reply 512 tokens; 4162 bytes, sha256 7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
expected description: the file descriptions/gpt2-124m.txt, 729 bytes, sha256 0f71adab7929bf10a3f51a5effdf0f4f54e27629003f5946b3007a0203a0e426
not compared: the request file names the commitment H 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a (SHA-256 of the weights file), which build B's claim does not hold; that R and H are of one file is checked outside the proof
proof file: 1276795 bytes, sha256 492416aac42ec150309a2ee47306c2c95707afb6c44735305910e4758b3ca4c0
REFUSED program: the proof is about another program: verifying key hash 0x0010a84d68c8c0610a48cdcc2e4c2a20bf4a1e4bfde1d0303bca4450fbeef3d3
(exit code 1)
```
