# Record of milestone M17: one block of GPT-2 124M with build B

**State, 8 Dec 2026: done, on the development machine.** Milestone M17 is the first of roadmap item 14, GPT-2 124M's
full request with build B ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 12 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). It proves block 0 of GPT-2 124M, with every
operation of `SPEC-0003` that a block has, on the first 16 and the first 128 tokens of
`tests/requests/gpt2-512x512.txt`, on the laptop's CPU, and verifies the proof natively and in SP1's executor. Its exit
test, as the plan set it: the block's output equal to the integer model's; the proof verified natively and in SP1's
executor; the tamper cases of its gadgets; the gas of the combined zero-checks beside the price of section 4 of the
note (Q36, [`../../docs/05-open-questions.md`](../../docs/05-open-questions.md)).

Nothing was rented and nothing was proved with SP1: 0 GPU-hours. SP1 is still the pinned crates `=6.10.0`. The block's
verifier runs in a guest program of its own (`crates/tensor-full-guest`) with its own key: a test program, never a
recorded one. Neither recorded program nor its key changed, and the slice's guest program is still the one of
[`M15-q35-rerun.md`](M15-q35-rerun.md) (the transcript, and the last section). Only GPT-2 124M, as the maintainer
decided on 8 Dec 2026.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure, and no parameter is claimed to give any level of security. A refused tamper case shows that this
change was refused, and nothing about changes that were not tried. The CPU prover's times predict no GPU.

Every number below is graded:
- **measured**, with its command in the transcript or in the sections after it;
- **derived** by `model/m17_block.py` from the RESULT lines of this record, with section 4's price from
  `model/stage4_b.py` and M15's units after Q35;
- **projected**: a price at a degree M15 did not measure, and anything said of a full request.

## What was built

| Part | Where | What it is |
|---|---|---|
| The block as data | `crates/tensor/full` (`tensor-full`): `block.rs`, `circuit.rs`, `terms.rs`, `small.rs` | One block of `SPEC-0003` (sections 4.3 to 4.8) as 18 domains, 8 matrix products and 5 tables. A domain is a set of indices at which the same relations and lookups hold: the elements of one operation, or its rows. The relations are written once (`terms.rs`) and read by the prover and the verifier |
| The verifier | `crates/tensor/full/src/verify.rs` | In seven stages: the claim; the lookup argument, one tree over every lookup of every domain and the rows of the five tables, each table's tagged (Q35's form); one zero-check a domain; one sumcheck a product; the batching; the openings of the request and of `R`. The field, the transcript, the sumchecks, the tree's layout, the batching and the openings are the slice's (`tensor-verify`), unchanged. `no_std` with `alloc`, no SP1 |
| The prover | `crates/tensor/full-prove` (`tensor-full-prove`) | The witness of a block, computed with `crates/model`'s integer primitives on the block's input as `crates/model`'s forward pass gives it, and its outputs compared with that pass's (`gpt2.rs`); every relation run at every index before any proof (`collect`); the zero-checks, the products' sumchecks and the lookup argument (`zero.rs`, `product.rs`, `gkr.rs`); the tamper cases (`tamper.rs`) |
| The guest | `crates/tensor-full-guest` | an SP1 program that runs the verifier; its public values are the block's eight sizes, `R` and the request's root `C` |
| The commands | `crates/tensor-host`: `tensor block-sizes`, `block-root`, `block-prove`, `block-program`, `block-guest`, `block-tamper` | as `crates/README.md` lists them |
| The exit test and its figures | `scripts/m17-exit-test.sh`, `model/m17_block.py`, `tests/stage4/test_m17_block.py` | the run of this record; the script reads its RESULT lines and refuses a record whose figures do not hold together |

The 18 domains, with the cells each index holds (`crates/tensor/full/src/block.rs`):

| Domain | Indices | Cells an index | What it shows |
|---|---|---|---|
| `x` | an entry of a row, a position | 4 | the block's input, within the residual's bound, zero in the padding |
| `ln1 rows`, `ln2 rows` | a position | 81 | LayerNorm's mean, variance, scale, square root and reciprocal; the row's shift of Quantise; the shift of the product after it |
| `ln1`, `ln2` | an entry, a position | 20 | LayerNorm's two roundings, and Quantise |
| `q`, `k`, `v` | an entry, a position | 7 | product 1's rounding, bias and clamp |
| `heads` | a head | 14 | each head's shift of the scores |
| `scores` | the position looked at, the position looking, a head | 17 | product 2's rounding, the distance from the row's largest, `EXP`, the weight and its remainder, under the causal mask |
| `score rows` | the position looking, a head | 12 | the reciprocal of the row's sum |
| `mix` | an entry, a position | 9 | Quantise of product 3 |
| `mix rows`, `mlp rows` | a position | 33 | the row's shift of Quantise; the shift of the product after it |
| `r1`, `r2` | an entry, a position | 10 | products 4 and 6: rounding, bias, the addition to the residual and its clamp |
| `mlp` | a hidden unit, a position | 21 | product 5's rounding, bias and clamp, `GELU`, Quantise |
| `exceptions` | an exception | 4 | each exception's four cells |

The products are `SPEC-0003`'s products 1 to 6 of a block, product 1 as three (the queries, the keys, the values).
The tables: the table of ranges, `GELU` and `EXP` (their values in `R`), the table of exceptions (committed with the
request), and a small table of shifts and powers, which the verifier evaluates itself.

Decisions made in the build, each with its reason in [`../log.md`](../log.md), 8 Dec 2026:

- **Every side padded to a power of two**, with zero weights in the padding. For one block, boxes (Q32) would add
  claims and save the prover cells; they come with the whole model, in M18.
- **One zero-check a domain** (Q36), as section 4 counts them: the domain's relations, and the two terms of each of
  its lookups, joined by the powers of one challenge. The domains' degrees are 2 to 6.
- **`R` of one block**: the block's arrays, `GELU` and `EXP`, every side padded, in the order of `block::block`; the
  identifier `ID` of `block.rs` names that layout. `R` of the whole weights file comes with M18.
- **The block's input is committed with the request**, and taken from `crates/model`'s forward pass. Nothing in the
  proof ties it to the tokens of a request: the embedding comes with M18.
- **The proof's format has version 3**; the block's verifier refuses any other (tamper case 1).

## What was found

**The exit test passed** (exit code 0, in 232 s; the transcript). At both sizes the witness's outputs, the residual
stream after the block's attention and after its MLP at every position, are those `crates/model`'s forward pass gives
(`outputs_equal_crates_model=yes`). The proof is accepted natively, for the `R` that `tensor block-root` computes from
the weights file, and by the guest in SP1's executor at each of its eight stops with exit code 0; the guest commits
the proof's eight sizes, `R` and `C` as its public values. The machine swapped out no page during either run. The 28
tamper cases were refused, each natively and in the guest, with exit code 1, no public values, and the file and
message that its case expects. `model/m17_block.py` refuses this record if any of that does not hold.

**The prover and the proof** (measured, one run each, on the laptop of the transcript; 14 threads):

| | 16 positions | 128 positions |
|---|---|---|
| `crates/model`'s forward pass, then the witness | 0.06 s, then 0.03 s | 0.46 s, then 0.15 s |
| `R` of block 0, committed once a block | 7.51 s | 7.52 s |
| The proof | 6.52 s | 18.00 s |
| Its largest phase | the opening of `R`, 3.295 s | the commitment of the request, 8.557 s |
| Peak memory, resident; footprint | 5.79 GB; 4.51 GB | 8.38 GB; 8.17 GB |
| The machine's swap-outs over the run | none | none |
| The request committed: elements used (padded) | 3,173,541 (2^22) | 28,023,653 (2^25) |
| The tree of the lookup argument: leaves used (padded) | 3,059,989 (2^22) | 26,428,565 (2^25) |
| The proof | 3,944,784 bytes | 4,275,712 bytes |
| Verified natively | 0.089 s | 0.096 s |

`R` of block 0 is 12,654,629 elements (2^24) at every size. An earlier run of the exit test, before the commit and
with the same crates (its output is not kept here), gave the same `C`, the same sizes of the proofs and the same gas
in the guest; only its times and memory differed.

**The largest size.** The plan asked for 16 positions and the largest the prover holds. That is 128 on this laptop:
at 256 positions, run once outside the exit test (the section after the transcript), the proof was accepted, but the
process's footprint peaked at 11.48 GB and the machine swapped out 1.22 GB over the run (derived from `vm_stat`'s
count of swap-outs before and after, and the size of a page). This prover holds the whole proof at once, as the
slice's did. So on this laptop, with the other programs it was running, the prover had less than 11.48 GB before the
machine swapped, where the plan's section 12 takes 21.8 GB for it (the laptop's memory less a reserve of 4 GB). M19,
the full request on the laptop, must hold only what each phase needs, as the plan says, and fit what the laptop
leaves free, read before its run.

**The guest** (measured: SP1 6.10.0's executor with gas estimation on), stage by stage, in PGU:

| Stage | 16 positions | 128 positions |
|---|---|---|
| Reading the input | 4,137 | 4,137 |
| The claim | 152,446 | 152,446 |
| The lookup argument | 1,051,326 | 1,148,834 |
| The zero-checks | 1,198,321 | 1,331,027 |
| The products | 111,424 | 115,504 |
| The batching | 1,336,170 | 1,421,598 |
| The opening of the request | 11,046,655 | 12,760,937 |
| The opening of `R` | 12,747,629 | 12,748,442 |
| In all, as SP1 reports it | 27,648,108 | 29,682,925 |
| With the input rows SP1's report leaves out (derived, 1.387 PGU a byte) | 3.31 x 10^7 | 3.56 x 10^7 |

The two openings are 72 % of it at both sizes (derived): most of it, as in the slice. The opening of `R` is paid once
a proof, and in a proof of the whole model `R` is the whole file's (M18).

**The zero-checks, one a domain (Q36).** Section 4 of the note prices a full request's zero-checks as rounds of
degree 6, each at M15's unit after Q35, 2,578.2 PGU a round (measured in M15's run after Q35, `model/stage4_b.py`,
`round_cost`). For one block it counts 131 rounds at 16 positions and 164 at 128 (derived, `gpt2_domains`). The
measured gas against that price (derived by `model/m17_block.py`):

| The zero-checks of one block | 16 positions | 128 positions |
|---|---|---|
| Measured | 1,198,321 PGU | 1,331,027 PGU |
| Section 4's price | 337,749 PGU (131 rounds) | 422,831 PGU (164 rounds) |
| Measured over price | 3.55 | 3.15 |
| This build's rounds, each at its domain's degree | 346,620 PGU (182 rounds) | 435,068 PGU (233 rounds) |
| Those rounds over section 4's price | 1.03 | 1.03 |
| The rest, by difference | 851,701 PGU (71 %) | 895,959 PGU (67 %) |

The rounds cost what section 4 prices. This build has 18 domains a block where section 4 counts 10
(`gpt2_domains`, the domains of kind "block"): the rows of each norm, of each Quantise, of the scores and of the
heads, the queries, keys and values one by one, the block's input and the exceptions are domains of their own. So it
makes more rounds, 182 and 233 against 131 and 164, most of them of a degree below 6; at their own degrees they cost
1.03 times section 4's price at both sizes. A round of degree 4 is priced on the straight line through degrees 2 and
3 (projected); M15 measured the others. The rest is the work at the end of each zero-check, which section 4's price
leaves out: reading the domain's values at the point (4 to 88 a domain; the transcript lists them) and taking them
into the transcript, and evaluating there its relations and the two terms of each of its lookups. It is about the
same at both sizes, as the domains' values, relations and lookups are, while the rounds grow with the positions. So
the ratio falls as the positions grow.

What it would mean for a full request is projected and set apart (`model/m17_block.py`, its section 7): if a full
request's zero-checks cost 3.15 times section 4's price, as one block's did at 128 positions, the verifier's gas that
`model/stage4_b.py` derives again for GPT-2 124M (one tree a lookup argument, pieces of 2^28) would be 1.16 times as
much; in the two forms the slice's code gave before Q35 it would rise by the same amount. This is not applied to the
note's figures: the ratio falls as the positions grow, and M19 measures a full request's zero-checks.

**The tamper cases** (measured: natively and in SP1's executor, at 16 positions; step 3 of the transcript). Each was
refused with exit code 1, no public values, and the message and file its case expects. The first 17 change the proof
or the claim; the other 11 change the witness, and the prover, its own checks off, makes a proof of it, with the
counts of the tables' rows rebuilt to follow the change, so that the change is the only thing wrong. For those, the
column "the prover's check" is what the prover's own check of the witness found, which shows that the change was made.

| Case | The change | Refused by | The prover's check |
|---|---|---|---|
| 1 version | the proof's version is 2 | `proof reader: the proof's version is not 3` | |
| 2 sizes | `log_t` is 11 | `proof reader: the proof's sizes are out of range` | |
| 3 queries | 202 queries | `proof reader: the proof does not have the parameters' number of queries` | |
| 4 balance | the lookup argument's root: its numerator + 1 | `lookup argument: the lookups and the tables do not balance` | |
| 5 gkr round | a round of the lookup argument's second layer + 1 | `lookup argument: a round does not sum to its claim` | |
| 6 gkr layer | the values of the lookup argument's first layer + 1 | `lookup argument: a layer does not match its claim` | |
| 7 leaf | a lookup's value at the tree's point + 1 | `lookup argument: a leaf does not match the values given at the point` | |
| 8 zero round | a round of the scores' zero-check + 1 | `zero-check: a round does not sum to its claim` | |
| 9 zero | an input of the scores at the zero-check's point + 1 | `zero-check: the relations do not hold at the point` | |
| 10 product round | a round of the scores' product (product 2) + 1 | `matrix product: a round does not sum to its claim` | |
| 11 product | an operand of the scores' product at its point + 1 | `matrix product: the last round is not the product of the operands` | |
| 12 batch round | a round of the request's batching + 1 | `batching of the request: a round does not sum to its claim` | |
| 13 row | a row of the request's first query + 1 | `opening of the request: a row's path does not lead to the root` | |
| 14 R's path | a digest of the path of `R`'s first query + 1 | `opening of R: a row's path does not lead to the root` | |
| 15 after | a word after the proof | `proof reader: bytes after the proof` | |
| 16 early | the proof's last word removed | `proof reader: the proof ends early` | |
| 17 wrong R | the claim's `R` with one bit changed | `lookup argument: a round does not sum to its claim` | |
| 18 weight | the attention weight of position 0 in row 15 of head 0 + 1 | `zero-check: a round does not sum to its claim` | a relation of `scores` |
| 19 later | an attention weight of 1 from row 0 to position 1 of head 0, a later position | `zero-check: a round does not sum to its claim` | a relation of `scores` |
| 20 residual | the residual after attention + 1 at index 0 | `zero-check: a round does not sum to its claim` | relations of `r1`, `ln2 rows`, `ln2`, `r2` |
| 21 product output | product 1's queries + 1 at index 0, the rounding's cells following it | `matrix product: a round does not sum to its claim` | none: the cells follow the change |
| 22 LayerNorm | the first LayerNorm's output + 1 at index 0 | `zero-check: a round does not sum to its claim` | a relation of `ln1` |
| 23 shift | the shift of row 0 of the first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it | `lookup argument: the lookups and the tables do not balance` | relations of `ln1 rows` and `ln1`; values of `ln1` not below 2^9 |
| 24 GELU's lookup | `GELU`'s value + 1 at index 0 of the MLP's hidden units | `lookup argument: the lookups and the tables do not balance` | a relation of `mlp`; a pair that is not a row of `GELU` |
| 25 range | a cell of the queries' rounding + 2^16, the cell above it - 1: the value is unchanged and the cell is 2^16 or more | `lookup argument: the lookups and the tables do not balance` | only the cell: 73410 is not below 2^16 |
| 26 GELU | `GELU`'s entry 0, which no lookup uses, + 1 in the prover's weights, not in `R` | `batching of R: a round does not sum to its claim` | |
| 27 exception | the first exception's value + 1 in the table of exceptions | `lookup argument: the lookups and the tables do not balance` | |
| 28 count | the count of row 1 of the table of ranges + 1 | `lookup argument: the lookups and the tables do not balance` | |

Cases 4, 23, 24, 25, 27 and 28 are refused at the tree's root, which does not say which lookup or table is wrong;
the change to a witness that a lookup catches shows first there, as the lookup argument is checked before the
zero-checks. Gadgets with no case of their own, and nothing here says how a change to them would be refused: the
row's largest score, `EXP`'s lookup, the reciprocal of a row's sum, LayerNorm's square root and reciprocal, the
second LayerNorm, the biases and clamps, and products 3 to 6.

## What was not measured, and what is left open

- **No SP1 proof, no card, no full request.** The guest ran in SP1's executor only. A full request is M19 (the laptop),
  M20 (one L40S) and M21 (one H200).
- **One block.** Block 0, on the first 16 and 128 tokens of the request. The other eleven blocks are the same
  circuit with other weights; none was proved. The embedding, the final norm, the head and the arg-max, boxes, `R` of
  the whole file and the claim of build B are M18.
- **The prover's memory.** It holds the whole proof at once; 256 positions swapped on this laptop as it was used.
  M19 needs the prover that holds only what each phase needs (the plan's section 12), and a piece of the lookup
  argument that fits what the laptop leaves free, read before the run.
- **The zero-checks of a full request.** Measured for one block only; the projection above is an assumption.
- **The tamper cases** cover the changes listed, and say nothing about the others.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the command
  `tensor` of `crates/tensor-host/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m17_block.py` reads them, and refuses a record whose figures do not hold together:
  `tests/stage4/test_m17_block.py` changes copies of this record and checks that each change is refused.
- **The transcript's last step** is the output of `model/m17_block.py` on this run alone. On the record, the script
  also reads the section after the transcript, the run at 256 positions, and sets it apart from the exit test's.
- **The commit.** The run was made at commit `f8a5007`, with the crates, the script and the exit test as committed
  (the transcript's `git status`). The guest programs were built from that commit's code (the build names the builds
  of 8 Dec 2026, 06:42:45 and 06:42:59, in the machine's time zone), and `tensor program` and `tensor block-program`
  print their SHA-256 and keys. After the run, two files of the run changed, with the documents: the header comment of
  `scripts/m17-exit-test.sh` (its figures of run time and memory), and one phrase of `model/m17_block.py`'s output
  (where the run at 256 positions stands in this record).

## Transcript

The whole output of `scripts/m17-exit-test.sh`, run once on the development machine in 232 s; it ended with exit code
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
f8a5007
$ git status --porcelain -- crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-host model/m17_block.py scripts/m17-exit-test.sh
(no line: these files are those of the commit)
$ sha256sum out/gpt2-int.bin tests/requests/gpt2-512x512.txt
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
18380e9e73a344ae8572c406fce2d38adb3527f89af78b5558793e2b38d64753  tests/requests/gpt2-512x512.txt

## Build crates/tensor: the slice's and the block's prover and verifier, no SP1
$ (cd crates/tensor && cargo build --release --locked)
    Finished `release` profile [optimized] target(s) in 0.04s

## Tests of crates/tensor: the slice's; the block's on synth-a and synth-b, its outputs equal to crates/model's, verified, a changed word at each place refused, and the tamper cases refused natively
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
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.11s
test poly::tests::the_table_and_the_folds_agree_with_the_definition ... ok
test ntt::tests::the_codeword_holds_the_multilinear_polynomial ... ok
test slice::tests::a_slice_file_reads_back_as_written ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test every_check_of_the_verifier_fires_and_no_moved_word_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.53s
test an_honest_proof_is_accepted_and_changes_to_it_are_refused ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.30s
test layout::tests::segments_are_aligned_and_the_sizes_are_the_slices ... ok
test tables::tests::shared_high_factors_are_each_segments_own ... ok
test field::tests::seven_is_not_a_square_and_the_roots_have_their_order ... ok
test field::tests::signed_integers ... ok
test field::tests::two_to_the_128_modulo_g ... ok
test sponge::tests::a_second_challenge_permutes_again ... ok
test sponge::tests::a_path_leads_to_its_root ... ok
test field::tests::extension_product_is_the_schoolbook_one ... ok
test tables::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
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

## Build crates/tensor-host, and the guest programs crates/tensor-guest and crates/tensor-full-guest through its build.rs
$ (cd crates/tensor-host && cargo build --release --locked)
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-guest built at 2026-12-08 06:42:45
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-full-guest built at 2026-12-08 06:42:59
    Finished `release` profile [optimized] target(s) in 0.61s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of crates/tensor-host: the slice's guest (M15); the block's guest on synth-b, accepted, and each tamper case refused in it for its reason
$ (cd crates/tensor-host && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_block_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.66s
test the_units_run_and_agree_with_the_native_computation ... ok
test the_guest_accepts_a_proof_and_refuses_changed_ones ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.14s
test every_tamper_case_is_refused_for_its_reason_natively_and_in_the_guest ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 41.37s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest programs: the slice's, as M15's record after Q35 has it, and the block's, a program of its own with its own key
$ <repo>/crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ <repo>/crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9

## The block laid out at each number of positions, without a witness
$ <repo>/crates/tensor-host/target/release/tensor block-sizes
RESULT block_layout T=1 request_used=363561 request_log_n=19 request_columns=1 tree_leaves_used=356989 tree_log_n=19 r_used=12654629 r_log_n=24
RESULT block_layout T=2 request_used=547085 request_log_n=20 request_columns=1 tree_leaves_used=534053 tree_log_n=20 r_used=12654629 r_log_n=24
RESULT block_layout T=4 request_used=915765 request_log_n=20 request_columns=1 tree_leaves_used=889525 tree_log_n=20 r_used=12654629 r_log_n=24
RESULT block_layout T=8 request_used=1659653 request_log_n=21 request_columns=1 tree_leaves_used=1605845 tree_log_n=21 r_used=12654629 r_log_n=24
RESULT block_layout T=16 request_used=3173541 request_log_n=22 request_columns=1 tree_leaves_used=3059989 tree_log_n=22 r_used=12654629 r_log_n=24
RESULT block_layout T=32 request_used=6305765 request_log_n=23 request_columns=1 tree_leaves_used=6054293 tree_log_n=23 r_used=12654629 r_log_n=24
RESULT block_layout T=64 request_used=12988005 request_log_n=24 request_columns=1 tree_leaves_used=12386965 tree_log_n=24 r_used=12654629 r_log_n=24
RESULT block_layout T=128 request_used=28023653 request_log_n=25 request_columns=2 tree_leaves_used=26428565 tree_log_n=25 r_used=12654629 r_log_n=24
RESULT block_layout T=256 request_used=64779621 request_log_n=26 request_columns=4 tree_leaves_used=60016789 tree_log_n=26 r_used=12654629 r_log_n=24
RESULT block_layout T=512 request_used=165030245 request_log_n=28 request_columns=10 tree_leaves_used=149213333 tree_log_n=28 r_used=12654629 r_log_n=24
RESULT block_layout T=1024 request_used=472486245 request_log_n=29 request_columns=29 tree_leaves_used=415686805 tree_log_n=29 r_used=12654629 r_log_n=24

## R of block 0 from the weights file: the file checked by crates/model, the block's arrays laid out, committed
$ <repo>/crates/tensor-host/target/release/tensor block-root out/gpt2-int.bin 0
RESULT block_root block=0 R=073ee241f5c17f623a40a66b7ce85b626ef61d1010cc663d95027f7820eb8e52 elements=16777216 log_n=24 seconds=7.420

## Step 1 at 16 positions: the witness from the integer model, R, the proof, the verifier natively
RESULT swapouts T=16 when=before pages=814057
$ <repo>/crates/tensor-host/target/release/tensor block-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt 0 4 out/m17/block0-16.proof
RESULT domain T=16 index=0 name="x" log_n=14 degree=3 inputs=5 terms=10 lookups=4
RESULT domain T=16 index=1 name="ln1 rows" log_n=4 degree=3 inputs=88 terms=92 lookups=38
RESULT domain T=16 index=2 name="ln1" log_n=14 degree=5 inputs=53 terms=45 lookups=18
RESULT domain T=16 index=3 name="q" log_n=14 degree=5 inputs=23 terms=19 lookups=8
RESULT domain T=16 index=4 name="k" log_n=14 degree=5 inputs=23 terms=19 lookups=8
RESULT domain T=16 index=5 name="v" log_n=14 degree=5 inputs=23 terms=19 lookups=8
RESULT domain T=16 index=6 name="heads" log_n=4 degree=2 inputs=15 terms=3 lookups=1
RESULT domain T=16 index=7 name="scores" log_n=12 degree=4 inputs=35 terms=41 lookups=14
RESULT domain T=16 index=8 name="score rows" log_n=8 degree=3 inputs=14 terms=27 lookups=11
RESULT domain T=16 index=9 name="mix" log_n=14 degree=5 inputs=23 terms=22 lookups=8
RESULT domain T=16 index=10 name="mix rows" log_n=4 degree=3 inputs=36 terms=17 lookups=6
RESULT domain T=16 index=11 name="r1" log_n=14 degree=5 inputs=28 terms=24 lookups=10
RESULT domain T=16 index=12 name="ln2 rows" log_n=4 degree=3 inputs=88 terms=92 lookups=38
RESULT domain T=16 index=13 name="ln2" log_n=14 degree=5 inputs=53 terms=45 lookups=18
RESULT domain T=16 index=14 name="mlp" log_n=16 degree=6 inputs=51 terms=51 lookups=20
RESULT domain T=16 index=15 name="mlp rows" log_n=4 degree=3 inputs=36 terms=17 lookups=6
RESULT domain T=16 index=16 name="r2" log_n=14 degree=5 inputs=28 terms=24 lookups=10
RESULT domain T=16 index=17 name="exceptions" log_n=0 degree=2 inputs=4 terms=8 lookups=4
RESULT phase T=16 phase="commitment of the request" seconds=1.846
RESULT phase T=16 phase="the tree's leaves" seconds=0.017
RESULT phase T=16 phase="lookup argument" seconds=0.142
RESULT phase T=16 phase="zero-checks" seconds=0.109
RESULT phase T=16 phase="products" seconds=0.088
RESULT phase T=16 phase="batching" seconds=0.162
RESULT phase T=16 phase="opening of the request" seconds=0.856
RESULT phase T=16 phase="opening of R" seconds=3.295
RESULT block_prove T=16 block=0 threads=14 forward_s=0.057 witness_s=0.028 commit_R_s=7.506 proof_s=6.520 request_s=6.548 verify_native_s=0.089 proof_bytes=3944784 peak_rss_MB=5788.7 peak_rss_after_witness_MB=335.4 peak_rss_after_R_MB=3016.5
RESULT block_sizes T=16 domains=18 products=8 request_used=3173541 request_log_n=22 request_columns=1 r_used=12654629 r_log_n=24 tree_leaves_used=3059989 tree_log_n=22 log_e=0 exceptions=1 rows_used_range=97807 rows_used_gelu=4866 rows_used_small=24 rows_used_exp=1263
RESULT block_claim T=16 accepted=yes outputs_equal_crates_model=yes R=073ee241f5c17f623a40a66b7ce85b626ef61d1010cc663d95027f7820eb8e52 C=69155e189698730de07f5c0b5322546c7567de47de955879fe02895d93bcb412 exceptions_log=0
       14.24 real       165.66 user        12.36 sys
          5788696576  maximum resident set size
                   0  swaps
          4510093992  peak memory footprint
RESULT swapouts T=16 when=after pages=814057

## Step 2 at 16 positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor block-guest out/gpt2-int.bin 073ee241f5c17f623a40a66b7ce85b626ef61d1010cc663d95027f7820eb8e52 out/m17/block0-16.proof
RESULT block_guest T=16 stop=0 stage="read" exit=0 cycles=1424 gas=4137 gas_of_stage=4137 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT block_guest T=16 stop=1 stage="claim" exit=0 cycles=109071 gas=156583 gas_of_stage=152446 poseidon2=6 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT block_guest T=16 stop=2 stage="lookup argument" exit=0 cycles=1218161 gas=1207909 gas_of_stage=1051326 poseidon2=1143 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT block_guest T=16 stop=3 stage="zero-checks" exit=0 cycles=2411691 gas=2406230 gas_of_stage=1198321 poseidon2=2440 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT block_guest T=16 stop=4 stage="products" exit=0 cycles=2533105 gas=2517654 gas_of_stage=111424 poseidon2=2691 sha_compress=5 public_values_bytes=0 wall_s=0.1
RESULT block_guest T=16 stop=5 stage="batching" exit=0 cycles=3869289 gas=3853824 gas_of_stage=1336170 poseidon2=2831 sha_compress=5 public_values_bytes=0 wall_s=0.1
RESULT block_guest T=16 stop=6 stage="opening of the request" exit=0 cycles=13468869 gas=14900479 gas_of_stage=11046655 poseidon2=63844 sha_compress=411 public_values_bytes=0 wall_s=0.3
RESULT block_guest T=16 stop=7 stage="opening of R" exit=0 cycles=24504336 gas=27648108 gas_of_stage=12747629 poseidon2=135218 sha_compress=819 public_values_bytes=128 wall_s=0.6
RESULT block_guest public_values=00030000000000000c000000000000000600000000000000000c00000000000000580000000000000e0000000000000004000000000000000000000000000000073ee241f5c17f623a40a66b7ce85b626ef61d1010cc663d95027f7820eb8e5269155e189698730de07f5c0b5322546c7567de47de955879fe02895d93bcb412 equal_sizes_R_C=yes

## Step 1 at 128 positions: the witness from the integer model, R, the proof, the verifier natively
RESULT swapouts T=128 when=before pages=814057
$ <repo>/crates/tensor-host/target/release/tensor block-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt 0 7 out/m17/block0-128.proof
RESULT domain T=128 index=0 name="x" log_n=17 degree=3 inputs=5 terms=10 lookups=4
RESULT domain T=128 index=1 name="ln1 rows" log_n=7 degree=3 inputs=88 terms=92 lookups=38
RESULT domain T=128 index=2 name="ln1" log_n=17 degree=5 inputs=53 terms=45 lookups=18
RESULT domain T=128 index=3 name="q" log_n=17 degree=5 inputs=23 terms=19 lookups=8
RESULT domain T=128 index=4 name="k" log_n=17 degree=5 inputs=23 terms=19 lookups=8
RESULT domain T=128 index=5 name="v" log_n=17 degree=5 inputs=23 terms=19 lookups=8
RESULT domain T=128 index=6 name="heads" log_n=4 degree=2 inputs=15 terms=3 lookups=1
RESULT domain T=128 index=7 name="scores" log_n=18 degree=4 inputs=35 terms=41 lookups=14
RESULT domain T=128 index=8 name="score rows" log_n=11 degree=3 inputs=14 terms=27 lookups=11
RESULT domain T=128 index=9 name="mix" log_n=17 degree=5 inputs=23 terms=22 lookups=8
RESULT domain T=128 index=10 name="mix rows" log_n=7 degree=3 inputs=36 terms=17 lookups=6
RESULT domain T=128 index=11 name="r1" log_n=17 degree=5 inputs=28 terms=24 lookups=10
RESULT domain T=128 index=12 name="ln2 rows" log_n=7 degree=3 inputs=88 terms=92 lookups=38
RESULT domain T=128 index=13 name="ln2" log_n=17 degree=5 inputs=53 terms=45 lookups=18
RESULT domain T=128 index=14 name="mlp" log_n=19 degree=6 inputs=51 terms=51 lookups=20
RESULT domain T=128 index=15 name="mlp rows" log_n=7 degree=3 inputs=36 terms=17 lookups=6
RESULT domain T=128 index=16 name="r2" log_n=17 degree=5 inputs=28 terms=24 lookups=10
RESULT domain T=128 index=17 name="exceptions" log_n=0 degree=2 inputs=4 terms=8 lookups=4
RESULT phase T=128 phase="commitment of the request" seconds=8.557
RESULT phase T=128 phase="the tree's leaves" seconds=0.131
RESULT phase T=128 phase="lookup argument" seconds=1.442
RESULT phase T=128 phase="zero-checks" seconds=0.645
RESULT phase T=128 phase="products" seconds=0.104
RESULT phase T=128 phase="batching" seconds=0.317
RESULT phase T=128 phase="opening of the request" seconds=3.382
RESULT phase T=128 phase="opening of R" seconds=3.344
RESULT block_prove T=128 block=0 threads=14 forward_s=0.462 witness_s=0.150 commit_R_s=7.523 proof_s=18.004 request_s=18.154 verify_native_s=0.096 proof_bytes=4275712 peak_rss_MB=8384.1 peak_rss_after_witness_MB=665.1 peak_rss_after_R_MB=3341.8
RESULT block_sizes T=128 domains=18 products=8 request_used=28023653 request_log_n=25 request_columns=2 r_used=12654629 r_log_n=24 tree_leaves_used=26428565 tree_log_n=25 log_e=0 exceptions=1 rows_used_range=120120 rows_used_gelu=6960 rows_used_small=26 rows_used_exp=18606
RESULT block_claim T=128 accepted=yes outputs_equal_crates_model=yes R=073ee241f5c17f623a40a66b7ce85b626ef61d1010cc663d95027f7820eb8e52 C=85ec08013acdc529b6c3b15402454e4a4cf6fc4f967f101866103c16c32fc41f exceptions_log=0
       26.32 real       284.66 user        30.31 sys
          8384118784  maximum resident set size
                   0  swaps
          8172198896  peak memory footprint
RESULT swapouts T=128 when=after pages=814057

## Step 2 at 128 positions: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor block-guest out/gpt2-int.bin 073ee241f5c17f623a40a66b7ce85b626ef61d1010cc663d95027f7820eb8e52 out/m17/block0-128.proof
RESULT block_guest T=128 stop=0 stage="read" exit=0 cycles=1424 gas=4137 gas_of_stage=4137 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT block_guest T=128 stop=1 stage="claim" exit=0 cycles=109071 gas=156583 gas_of_stage=152446 poseidon2=6 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT block_guest T=128 stop=2 stage="lookup argument" exit=0 cycles=1323684 gas=1305417 gas_of_stage=1148834 poseidon2=1362 sha_compress=5 public_values_bytes=0 wall_s=0.0
RESULT block_guest T=128 stop=3 stage="zero-checks" exit=0 cycles=2639165 gas=2636444 gas_of_stage=1331027 poseidon2=2875 sha_compress=5 public_values_bytes=0 wall_s=0.1
RESULT block_guest T=128 stop=4 stage="products" exit=0 cycles=2765098 gas=2751948 gas_of_stage=115504 poseidon2=3135 sha_compress=5 public_values_bytes=0 wall_s=0.1
RESULT block_guest T=128 stop=5 stage="batching" exit=0 cycles=4164350 gas=4173546 gas_of_stage=1421598 poseidon2=3284 sha_compress=5 public_values_bytes=0 wall_s=0.1
RESULT block_guest T=128 stop=6 stage="opening of the request" exit=0 cycles=15211852 gas=16934483 gas_of_stage=12760937 poseidon2=74658 sha_compress=411 public_values_bytes=0 wall_s=0.3
RESULT block_guest T=128 stop=7 stage="opening of R" exit=0 cycles=26248613 gas=29682925 gas_of_stage=12748442 poseidon2=146032 sha_compress=819 public_values_bytes=128 wall_s=0.6
RESULT block_guest public_values=00030000000000000c000000000000000600000000000000000c00000000000000580000000000000e0000000000000007000000000000000000000000000000073ee241f5c17f623a40a66b7ce85b626ef61d1010cc663d95027f7820eb8e5285ec08013acdc529b6c3b15402454e4a4cf6fc4f967f101866103c16c32fc41f equal_sizes_R_C=yes

## Step 3: the tamper cases at 16 positions, natively and in the guest
$ <repo>/crates/tensor-host/target/release/tensor block-tamper out/gpt2-int.bin tests/requests/gpt2-512x512.txt 0 4
RESULT block_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="full/src/verify.rs:251:5" message="proof reader: the proof's version is not 3" expected="proof reader: the proof's version is not 3" native="proof reader: the proof's version is not 3" gas=9234 witness="" change="the proof's version is 2"
RESULT block_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="full/src/verify.rs:253:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=9267 witness="" change="log_t is 11"
RESULT block_tamper case=3 name="queries" refused=yes exit=1 public_values_bytes=0 location="full/src/verify.rs:255:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=9384 witness="" change="202 queries"
RESULT block_tamper case=4 name="balance" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=334908 witness="" change="the lookup argument's root: its numerator + 1"
RESULT block_tamper case=5 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=337201 witness="" change="a round of the lookup argument's second layer + 1"
RESULT block_tamper case=6 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:165:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=335999 witness="" change="the values of the lookup argument's first layer + 1"
RESULT block_tamper case=7 name="leaf" refused=yes exit=1 public_values_bytes=0 location="full/src/verify.rs:137:5" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=1189133 witness="" change="a lookup's value at the tree's point + 1"
RESULT block_tamper case=8 name="zero round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=1588898 witness="" change="a round of the scores' zero-check + 1"
RESULT block_tamper case=9 name="zero" refused=yes exit=1 public_values_bytes=0 location="full/src/verify.rs:166:9" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=1628340 witness="" change="an input of the scores at the zero-check's point + 1"
RESULT block_tamper case=10 name="product round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=2322227 witness="" change="a round of the scores' product (SPEC-0003's product 2) + 1"
RESULT block_tamper case=11 name="product" refused=yes exit=1 public_values_bytes=0 location="full/src/verify.rs:185:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=2334411 witness="" change="an operand of the scores' product at its point + 1"
RESULT block_tamper case=12 name="batch round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=2944367 witness="" change="a round of the request's batching + 1"
RESULT block_tamper case=13 name="row" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=3660258 witness="" change="a row of the request's first query + 1"
RESULT block_tamper case=14 name="R's path" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=14709452 witness="" change="a digest of the path of R's first query + 1"
RESULT block_tamper case=15 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=27410987 witness="" change="a word after the proof"
RESULT block_tamper case=16 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=27409329 witness="" change="the proof's last word removed"
RESULT block_tamper case=17 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=337201 witness="" change="the claim's R with one bit changed"
RESULT block_tamper case=18 name="weight" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=1588900 witness="relation 6 of scores is not zero at index 240" change="the attention weight of position 0 in row 15 of head 0 + 1"
RESULT block_tamper case=19 name="later" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=1588902 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0"
RESULT block_tamper case=20 name="residual" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=1794396 witness="relation 1 of r1 is not zero at index 0; relation 5 of ln2 rows is not zero at index 0; relation 0 of ln2 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after attention + 1 at index 0"
RESULT block_tamper case=21 name="product output" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=2284879 witness="" change="the queries' product (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it"
RESULT block_tamper case=22 name="LayerNorm" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=1314800 witness="relation 5 of ln1 is not zero at index 0" change="the first LayerNorm's output + 1 at index 0"
RESULT block_tamper case=23 name="shift" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=334908 witness="relation 3 of ln1 rows is not zero at index 0; relation 3 of ln1 is not zero at index 0; relation 3 of ln1 is not zero at index 1; lookup 11 of ln1 at index 1: 765 is not below 2^9; relation 3 of ln1 is not zero at index 2; relation 3 of ln1 is not zero at index 3; lookup 11 of ln1 at index 3: 582 is not below 2^9; relation 3 of ln1 is not zero at index 4" change="the shift of row 0 of the first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it"
RESULT block_tamper case=24 name="GELU's lookup" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=334908 witness="relation 5 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (8175, 18446744069414583785) is not a row of Gelu" change="GELU's value + 1 at index 0 of the MLP's hidden units, where it is looked up in GELU's table"
RESULT block_tamper case=25 name="range" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=334908 witness="lookup 2 of q at index 0: 73410 is not below 2^16" change="a cell of the queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT block_tamper case=26 name="GELU" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="batching of R: a round does not sum to its claim" expected="batching of R: a round does not sum to its claim" native="batching of R: a round does not sum to its claim" gas=3524882 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's weights, not in R"
RESULT block_tamper case=27 name="exception" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=334908 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT block_tamper case=28 name="count" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:152:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=334908 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT block_tamper made=28 refused=28

## Step 4: the derived figures, from the RESULT lines above
$ python3 -I model/m17_block.py <log of this run>
== 1. the run (measured): Apple M4 Pro, 14 CPUs, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1
   the slice's guest program: 248,312 bytes, SHA-256 be8ee448c81191fd..., key 0x00df5a72daa5c82e...: the program of research/runs/M15-q35-rerun.md, unchanged
   the block's guest program (crates/tensor-full-guest): 660,064 bytes, SHA-256 a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5, key 0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9
   R of block 0: 073ee241f5c17f623a40a66b7ce85b626ef61d1010cc663d95027f7820eb8e52
== 2. the block laid out (derived by `tensor block-sizes`: elements used, and log2 of the padded size)
       1 positions: the request     363,561 (2^19, 1 column(s) of 2^24); the tree of the lookup argument     356,989 leaves (2^19); R 12,654,629 (2^24)
       2 positions: the request     547,085 (2^20, 1 column(s) of 2^24); the tree of the lookup argument     534,053 leaves (2^20); R 12,654,629 (2^24)
       4 positions: the request     915,765 (2^20, 1 column(s) of 2^24); the tree of the lookup argument     889,525 leaves (2^20); R 12,654,629 (2^24)
       8 positions: the request   1,659,653 (2^21, 1 column(s) of 2^24); the tree of the lookup argument   1,605,845 leaves (2^21); R 12,654,629 (2^24)
      16 positions: the request   3,173,541 (2^22, 1 column(s) of 2^24); the tree of the lookup argument   3,059,989 leaves (2^22); R 12,654,629 (2^24)
      32 positions: the request   6,305,765 (2^23, 1 column(s) of 2^24); the tree of the lookup argument   6,054,293 leaves (2^23); R 12,654,629 (2^24)
      64 positions: the request  12,988,005 (2^24, 1 column(s) of 2^24); the tree of the lookup argument  12,386,965 leaves (2^24); R 12,654,629 (2^24)
     128 positions: the request  28,023,653 (2^25, 2 column(s) of 2^24); the tree of the lookup argument  26,428,565 leaves (2^25); R 12,654,629 (2^24)
     256 positions: the request  64,779,621 (2^26, 4 column(s) of 2^24); the tree of the lookup argument  60,016,789 leaves (2^26); R 12,654,629 (2^24)
     512 positions: the request 165,030,245 (2^28, 10 column(s) of 2^24); the tree of the lookup argument 149,213,333 leaves (2^28); R 12,654,629 (2^24)
   1,024 positions: the request 472,486,245 (2^29, 29 column(s) of 2^24); the tree of the lookup argument 415,686,805 leaves (2^29); R 12,654,629 (2^24)
== 3. the CPU prover (measured, on the machine above; it predicts no GPU)
   16 positions: the witness 0.03 s after crates/model's forward pass (0.06 s); the proof 6.52 s; R committed once a block in 7.51 s; 14 threads; the proof 3,944,784 bytes, verified natively in 0.089 s
      peak memory: 5.79 GB resident and 4.51 GB of footprint (/usr/bin/time -l); the machine's swap-outs over the run: 0.00 GB
      commitment of the request 1.846 s; the tree's leaves 0.017 s; lookup argument 0.142 s; zero-checks 0.109 s; products 0.088 s; batching 0.162 s; opening of the request 0.856 s; opening of R 3.295 s
      18 domains, 8 products; exceptions: 1 (2^0 rows); rows of the tables used: ranges 97,807, GELU 4,866, the small table 24, EXP 1,263
   128 positions: the witness 0.15 s after crates/model's forward pass (0.46 s); the proof 18.00 s; R committed once a block in 7.52 s; 14 threads; the proof 4,275,712 bytes, verified natively in 0.096 s
      peak memory: 8.38 GB resident and 8.17 GB of footprint (/usr/bin/time -l); the machine's swap-outs over the run: 0.00 GB
      commitment of the request 8.557 s; the tree's leaves 0.131 s; lookup argument 1.442 s; zero-checks 0.645 s; products 0.104 s; batching 0.317 s; opening of the request 3.382 s; opening of R 3.344 s
      18 domains, 8 products; exceptions: 1 (2^0 rows); rows of the tables used: ranges 120,120, GELU 6,960, the small table 26, EXP 18,606
== 4. the verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)
   16 positions: read 4,137; claim 152,446; lookup argument 1,051,326; zero-checks 1,198,321; products 111,424; batching 1,336,170; opening of the request 11,046,655; opening of R 12,747,629; in all 27,648,108 PGU reported, 24,504,336 cycles, 135,218 calls of Poseidon2
      with the input rows SP1's report leaves out (3,944,784 bytes at 1.387 PGU a byte, derived): 33,121,238 PGU = 3.31 x 10^7; the openings 72% of it
      public values: the eight sizes, R and C of the proof (128 bytes)
   128 positions: read 4,137; claim 152,446; lookup argument 1,148,834; zero-checks 1,331,027; products 115,504; batching 1,421,598; opening of the request 12,760,937; opening of R 12,748,442; in all 29,682,925 PGU reported, 26,248,613 cycles, 146,032 calls of Poseidon2
      with the input rows SP1's report leaves out (4,275,712 bytes at 1.387 PGU a byte, derived): 35,615,196 PGU = 3.56 x 10^7; the openings 72% of it
      public values: the eight sizes, R and C of the proof (128 bytes)
== 5. the zero-checks, one a domain (Q36): measured beside section 4's price
   section 4's price of a round: degree 6, M15's unit after Q35 (measured), 2,578.2 PGU
   16 positions: measured 1,198,321 PGU. Section 4's price: 131 rounds a block at degree 6, 337,749 PGU; measured over price 3.55
      this build: 18 domains, 182 rounds (log2 of each domain's size), of degrees 2 to 6; at section 4's unit of degree 6, 469,239 PGU; each at its own degree, 346,620 PGU (degrees 4 on the straight line, projected)
      the rounds at their own degrees over section 4's price: 1.03; the rest, 851,701 PGU (71% of the measured): the values at the point read and taken into the transcript, and the relations and both terms of each lookup evaluated there (derived, by difference), which section 4's price leaves out
   128 positions: measured 1,331,027 PGU. Section 4's price: 164 rounds a block at degree 6, 422,831 PGU; measured over price 3.15
      this build: 18 domains, 233 rounds (log2 of each domain's size), of degrees 2 to 6; at section 4's unit of degree 6, 600,729 PGU; each at its own degree, 435,068 PGU (degrees 4 on the straight line, projected)
      the rounds at their own degrees over section 4's price: 1.03; the rest, 895,959 PGU (67% of the measured): the values at the point read and taken into the transcript, and the relations and both terms of each lookup evaluated there (derived, by difference), which section 4's price leaves out
      by domain at 128 positions (name, log2 of its size, degree, inputs, terms, lookups):
         x            2^17  degree 3,   5 inputs,   10 terms,   4 lookups
         ln1 rows     2^7   degree 3,  88 inputs,   92 terms,  38 lookups
         ln1          2^17  degree 5,  53 inputs,   45 terms,  18 lookups
         q            2^17  degree 5,  23 inputs,   19 terms,   8 lookups
         k            2^17  degree 5,  23 inputs,   19 terms,   8 lookups
         v            2^17  degree 5,  23 inputs,   19 terms,   8 lookups
         heads        2^4   degree 2,  15 inputs,    3 terms,   1 lookups
         scores       2^18  degree 4,  35 inputs,   41 terms,  14 lookups
         score rows   2^11  degree 3,  14 inputs,   27 terms,  11 lookups
         mix          2^17  degree 5,  23 inputs,   22 terms,   8 lookups
         mix rows     2^7   degree 3,  36 inputs,   17 terms,   6 lookups
         r1           2^17  degree 5,  28 inputs,   24 terms,  10 lookups
         ln2 rows     2^7   degree 3,  88 inputs,   92 terms,  38 lookups
         ln2          2^17  degree 5,  53 inputs,   45 terms,  18 lookups
         mlp          2^19  degree 6,  51 inputs,   51 terms,  20 lookups
         mlp rows     2^7   degree 3,  36 inputs,   17 terms,   6 lookups
         r2           2^17  degree 5,  28 inputs,   24 terms,  10 lookups
         exceptions   2^0   degree 2,   4 inputs,    8 terms,   4 lookups
== 6. the tamper cases (measured: natively and in the guest, at 16 positions)
   28 of 28 refused, each with exit code 1, no public values, and its message and file word for word
    1 version: the proof's version is 2: full/src/verify.rs:251:5, "proof reader: the proof's version is not 3"
    2 sizes: log_t is 11: full/src/verify.rs:253:5, "proof reader: the proof's sizes are out of range"
    3 queries: 202 queries: full/src/verify.rs:255:5, "proof reader: the proof does not have the parameters' number of queries"
    4 balance: the lookup argument's root: its numerator + 1: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
    5 gkr round: a round of the lookup argument's second layer + 1: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
    6 gkr layer: the values of the lookup argument's first layer + 1: verify/src/verifier.rs:165:9, 'lookup argument: a layer does not match its claim'
    7 leaf: a lookup's value at the tree's point + 1: full/src/verify.rs:137:5, 'lookup argument: a leaf does not match the values given at the point'
    8 zero round: a round of the scores' zero-check + 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
    9 zero: an input of the scores at the zero-check's point + 1: full/src/verify.rs:166:9, 'zero-check: the relations do not hold at the point'
   10 product round: a round of the scores' product (SPEC-0003's product 2) + 1: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   11 product: an operand of the scores' product at its point + 1: full/src/verify.rs:185:9, 'matrix product: the last round is not the product of the operands'
   12 batch round: a round of the request's batching + 1: verify/src/sumcheck.rs:86:5, 'batching of the request: a round does not sum to its claim'
   13 row: a row of the request's first query + 1: verify/src/verifier.rs:272:9, "opening of the request: a row's path does not lead to the root"
   14 R's path: a digest of the path of R's first query + 1: verify/src/verifier.rs:272:9, "opening of R: a row's path does not lead to the root"
   15 after: a word after the proof: verify/src/reader.rs:77:9, 'proof reader: bytes after the proof'
   16 early: the proof's last word removed: verify/src/reader.rs:35:9, 'proof reader: the proof ends early'
   17 wrong R: the claim's R with one bit changed: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
   18 weight: the attention weight of position 0 in row 15 of head 0 + 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   19 later: an attention weight of 1 from row 0 to position 1 of head 0: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   20 residual: the residual after attention + 1 at index 0: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   21 product output: the queries' product (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   22 LayerNorm: the first LayerNorm's output + 1 at index 0: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   23 shift: the shift of row 0 of the first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   24 GELU's lookup: GELU's value + 1 at index 0 of the MLP's hidden units, where it is looked up in GELU's table: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   25 range: a cell of the queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   26 GELU: GELU's entry 0, which no lookup uses, + 1 in the prover's weights, not in R: verify/src/sumcheck.rs:86:5, 'batching of R: a round does not sum to its claim'
   27 exception: the first exception's value + 1 in the table of exceptions: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   28 count: the count of row 1 of the table of ranges + 1: verify/src/verifier.rs:152:5, 'lookup argument: the lookups and the tables do not balance'
   A refused case shows that this change was refused, and nothing about changes that were not tried
== 7. what it would mean for a full request (projected; not applied to the note's figures)
   GPT-2 124M's full request, as model/stage4_b.py derives it again (one tree a lookup argument, pieces of 2^28): the verifier's gas 1.05 x 10^8 PGU, its zero-checks 7,739,870 PGU (7.3%), 3,002 rounds at section 4's price
   if they cost 3.15 times that price, what the block's cost at 128 positions: 24,364,287 PGU, and the verifier's gas 1.22 x 10^8 PGU, 1.16 times; 0.41 of D-024's line in this form and piece
   the zero-checks do not depend on the form of the lookup arguments: in the two forms the slice's code gave before Q35 (model/stage4_b.py), the verifier's gas would rise by the same 16,624,416 PGU
   the ratio fell from 3.55 at 16 positions to 3.15 at 128: the rest is about the same a domain at both sizes, while the rounds grow with the positions; a full request's is measured by milestone M19

wall time of this script: 232 s
```

## The run at 256 positions, outside the exit test

Made once on 8 Dec 2026 at 01:18 UTC, before the commit `f8a5007`, on the same laptop, to find the largest size the
prover holds. The command `tensor` had been built from the code then in the working tree; between that run and the
commit, nothing that `tensor block-prove` runs changed (only the tamper cases, the tests, the scripts and the
documents). Its `R` and its sizes are those of the transcript. The machine's swap-outs were read with `vm_stat` before
and after it, and its memory pressure after. The output was filtered to the prover's RESULT lines and to the time and
memory that `/usr/bin/time -l` prints:

```
$ vm_stat | grep Swapouts; /usr/bin/time -l ./crates/tensor-host/target/release/tensor block-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt 0 8 out/m17/block0-256.proof 2>&1 | grep -E "RESULT (phase|block_)|real|maximum resident|peak memory|swaps" ; vm_stat | grep Swapouts; memory_pressure | tail -1
Swapouts:                                739469.
RESULT phase T=256 phase="commitment of the request" seconds=10.103
RESULT phase T=256 phase="the tree's leaves" seconds=0.777
RESULT phase T=256 phase="lookup argument" seconds=2.801
RESULT phase T=256 phase="zero-checks" seconds=1.372
RESULT phase T=256 phase="products" seconds=0.132
RESULT phase T=256 phase="batching" seconds=0.540
RESULT phase T=256 phase="opening of the request" seconds=3.313
RESULT phase T=256 phase="opening of R" seconds=3.116
RESULT block_prove T=256 block=0 threads=14 forward_s=0.939 witness_s=0.305 commit_R_s=7.070 proof_s=22.241 request_s=22.546 verify_native_s=0.092 proof_bytes=4285408 peak_rss_MB=7129.5 peak_rss_after_witness_MB=1023.3 peak_rss_after_R_MB=3691.6
RESULT block_sizes T=256 domains=18 products=8 request_used=64779621 request_log_n=26 request_columns=4 r_used=12654629 r_log_n=24 tree_leaves_used=60016789 tree_log_n=26 log_e=0 exceptions=1 rows_used_range=122746 rows_used_gelu=7961 rows_used_small=26 rows_used_exp=22375
RESULT block_claim T=256 accepted=yes outputs_equal_crates_model=yes R=073ee241f5c17f623a40a66b7ce85b626ef61d1010cc663d95027f7820eb8e52 C=4b7037423067913d4d078572493f4f7d4233816b22d41466db474f357bd69a05 exceptions_log=0
       30.77 real       294.15 user        45.56 sys
          7129464832  maximum resident set size
                   0  swaps
         11480835408  peak memory footprint
Swapouts:                                814057.
System-wide memory free percentage: 65%
```

The process's own count of swaps (`/usr/bin/time -l`) is 0 in every run of this record; the machine's count of
swap-outs (`vm_stat`) is what rose over this run. Its peak footprint, 11.48 GB, is above its peak resident size, 7.13
GB: part of its memory was compressed. No run of the exit test swapped (the transcript's `RESULT swapouts` lines,
read before and after each run).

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
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.71s
test the_guest_reaches_its_crates_through_links_inside_its_workspace ... ok
test the_guest_workspace_repeats_the_package_keys_of_the_top_level_workspace ... ok
test the_guest_program_names_its_sources_the_fixed_way ... ok
test the_program_line_names_the_program_this_crate_runs ... ok
test the_guest_program_holds_no_path_of_this_machine ... ok
test the_program_file_of_the_verifier_is_what_this_build_gives ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.82s
```
