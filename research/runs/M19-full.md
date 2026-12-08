# Record of milestone M19: GPT-2 124M's full request with build B on the laptop's CPU

**State, 8 Dec 2026: done, on the development machine.** Milestone M19 is the third of roadmap item 14, GPT-2 124M's
full request with build B ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 12 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). It proves GPT-2 124M's full request
`tests/requests/gpt2-512x512.txt`, a prompt of 512 tokens and the integer model's greedy reply of 512, with every
operation of `SPEC-0003` from the embedding to the arg-max, on the laptop's CPU, and verifies the proof natively and
in SP1's executor. Its exit test, as the plan set it: the exit test of items 14 and 15 without SP1's proof, that is
the reply (item 1), the claim (2), verified natively and in SP1's executor (3), the tamper cases (4), the time beside
M15's slice at 1,024 positions proved again (5), the peak footprint and no swap-out (6), and the figures from a script
(7). Beside the full request it proves M18's request of 16 + 16 tokens again, at a piece where the logits' lookups are
cut across arguments, and runs the tamper cases there.

Nothing was rented and nothing was proved with SP1: 0 GPU-hours. SP1 is still the pinned crates `=6.10.0`. The whole
request's verifier runs in the guest program of M18 (`crates/tensor-model-guest`), which M19 changed, with its own
key: a test program, never a recorded one. Neither recorded program nor its key changed, the slice's and the block's
guest programs are still those of [`M15-q35-rerun.md`](M15-q35-rerun.md) and [`M17-block.md`](M17-block.md) (the
transcript, and the last section), and nothing under `crates/claim` changed. Only GPT-2 124M, as the maintainer
decided on 8 Dec 2026.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure, and no parameter is claimed to give any level of security. A refused tamper case shows that this
change was refused, and nothing about changes that were not tried. The CPU prover's times predict no GPU.

Every number below is graded:
- **measured**, with its command in the transcript or in the sections after it;
- **derived** by `model/m19_full.py` from the RESULT lines of this record, with the control's earlier time from
  M15's record after Q35 and the rate of the input rows from `model/m14_verifier.py`; or counted by `tensor
  model-sizes` and `tensor model-prove` from the statement as built;
- **projected**: the plan's figures (`model/item14_plan.py`), set beside the measured ones, and SP1's own part at
  M12's rate.

## What was built

| Part | Where | What it is |
|---|---|---|
| A domain cut across arguments | `crates/tensor/model/src/circuit.rs` (`Arg::looks`, `others`, `held_home`, `coefficients`, `reads`, `Reads`, `Claims::domain_cut`), `verify.rs` | the lookups of the domains and the tables' rows are laid into lookup arguments of at most 2^piece leaves, one lookup whole in one argument. A domain whose lookups fit the room left stays whole, as in M18; one that does not is cut, and its lookups go on in the arguments after. Its zero-check runs at the point of the argument that holds its first lookup (its home), and each further argument that holds lookups of it has one more sumcheck, of those lookups only, at that argument's point, which ends with the values of the inputs those lookups read. The proof's format has version 5 |
| The inputs a lookup reads | `crates/tensor/model/src/circuit.rs` (`reads`, `needs`, `Reads`) | found from a kind's relations: each input changed in turn at fixed values that are not challenges, and the lookups whose leaves move. The prover and the verifier find the same, once a kind. A further sumcheck gives no value of an input its lookups do not read, and the verifier refuses a statement where a cut domain's lookup reads a product's output (`CUT_Y_MSG`) |
| The tables' sides | `crates/tensor/model/src/circuit.rs` (`Circuit::args`) | when the piece is below them (they are more than 2^18 leaves and less than 2^19), in an argument of their own; a layout valid before is unchanged. The smallest piece is then the largest lookup's leaves |
| The mapped store | `crates/tensor/model-prove/src/store.rs`, `witness.rs` (`prepare_in`) | the request's cells and the products' outputs in two files, each mapped into memory shared and removed as soon as it is mapped: their pages go back to the file and never to swap, and nothing is left on disk when the prover ends. The witness writes the files back after the embedding, after each block and after the head, and gives their pages back, and a domain's once it has counted its lookups; the prover gives back a column's pages once it has read it, a domain's once its zero-check is done, and the request's between its phases (`Flush`, `Store::release`, `Store::give_back`: `msync` with `MS_SYNC` and `MS_INVALIDATE`) |
| The forward pass's products | `crates/tensor/model-prove/src/witness.rs` (`Rows`) | `crates/model`'s forward pass, which the witness is checked against, computes its products with `crates/model`'s own row functions, the rows in parallel; a test holds `Rows` to `crates/model`'s `Direct` for each kind of product. `crates/model` is not changed |
| The commitment and the openings | `crates/tensor/model-prove/src/commit.rs` (the trait `Columns`, `Segments`, `Whole`) | the commitment encodes eight columns at a time and takes them into each row's SHA-256 state (eight elements of 8 bytes are one block of SHA-256), so the digest of a row is the one of the whole row; the openings build the combined column and encode the columns again, a column at a time |
| The batching | `crates/tensor/model-prove/src/commit.rs` (`batch`), `prover.rs` (`HOLD`, 26) | its rounds streamed column by column while its vectors are above 2^26 elements, then the folded vectors held |
| The zero-checks and the trees | `crates/tensor/model-prove/src/zero.rs`, `gkr.rs` | a zero-check's inputs in the base field until their first fold, borrowed from the store where the layout allows it; the last layer of a lookup argument's tree split in place |
| The tamper cases | `crates/tensor/model-prove/src/tamper.rs` | two more, 47: a round of a cut domain's further sumcheck, and the value a range lookup of a cut domain reads there; the version case now writes M18's version, 4 |
| The commands | `crates/tensor-host`: `tensor model-prove WEIGHTS REQUEST PIECE PROOF CLAIM [STORE]` | with a folder `STORE`, the mapped store; the lines `model_sizes` and `model_layout` count the sumchecks of cut domains and the values they give |
| The exit test and its figures | `scripts/m19-exit-test.sh`, `model/m19_full.py`, `tests/stage4/test_m19_full.py` | the run of this record; the script reads its RESULT lines and refuses a record whose figures do not hold together. `scripts/test-all.sh` runs it as step 22, in place of M18's |

Decisions made in the build, each with its reason in [`../log.md`](../log.md), 8 Dec 2026:

- **A domain whose lookups are more than a piece holds is cut across lookup arguments**, one lookup whole in one,
  rather than its leaves laid box by box: a domain that fits a piece is not cut, so every layout M18 proved holds,
  and the price is one sumcheck for each further argument a domain's lookups reach.
- **A cut domain's further sumcheck gives the values of the inputs its lookups read**, and never a product's output.
- **The tables' sides take an argument of their own** when the piece is below them, so that the synthetic models'
  smallest piece cuts domains and the tests and CI run the cuts.
- **The request's cells and the products' outputs are held in files mapped into memory**, the way the note's section
  12 named if the laptop could not hold the request otherwise ("the cells held on disk"): the prover holds an element
  as a word of 8 bytes, where the plan's memory table held a cell in 2.
- **The commitment, the batching and the openings work a column, or eight, at a time**, and hold no codeword whole.
- **The full request's piece is 2^25**, the smallest that holds it, where the plan named 2^26 for the laptop: at
  2^26 the exit test's first run swapped out 8 pages over the full request, and a lookup argument's tree, held in
  memory, is half as large at 2^25. A piece must hold a lookup whole, and the logits' lookups have 2^25 leaves each.
- **The witness writes the mapped files back after the embedding, after each block and after the head, and gives
  their pages back; the prover gives the request's pages back between its phases** (`Flush` and `Store::release`,
  `msync` with `MS_SYNC | MS_INVALIDATE`): in the exit test's fourth run the witness wrote the files faster than the
  kernel wrote them back, and the machine swapped out 4,045 pages in the request's first 20 s.
- **The prover gives back a column's pages once it has read it, and the zero-checks and the witness's counts a
  domain's once it is done** (`Store::give_back`): in the exit test's fifth run the machine swapped out 45,612 pages
  at the end of the batching and in the opening of the request, each time the memory its compressor occupied passed
  half the laptop's 24 GiB; the passes over the columns had kept the pages they read until the phase ended. The
  columns are now read in their order, where they were read in the order reversed at each pass.
- **M18's request is proved again at a piece of 2^22**, where the logits' lookups are cut across arguments (M18's
  piece of 2^24 cuts no domain at 16 + 16 tokens), and the tamper cases run there; M19's exit test takes the place of
  M18's in `scripts/test-all.sh`.

## What was found

**The exit test passed** (exit code 0, in 3,284 s; the transcript). The full request's witness, its residual stream
after the embedding and after each of the 12 blocks and its logits, is what `crates/model`'s forward pass gives at
every one of the 1,024 positions (`outputs_equal_crates_model=yes`), and its reply, the arg-max at each position
before a reply token, is the request file's 512 tokens (`reply_equal_request=yes`). The proof is accepted natively,
for the `R` that `tensor model-root` computes from the weights file, and by the guest in SP1's executor at each of its
eight stops with exit code 0. The guest commits nothing before its last stage; then the claim's 4,162 bytes, `C`
and the nine sizes, 4,266 bytes in all, which `model/m19_full.py` encodes again from the request file and `R` and
finds equal byte for byte. The machine swapped out no page during the control, the full request or M18's request.
M18's request, proved again at a piece of 2^22, where the logits' lookups are cut across arguments, is accepted
natively and by the guest, and the 47 tamper cases there were refused, each natively and in the guest, with exit
code 1, no public values, and the file and message that its case expects. `model/m19_full.py` refuses this record if
any of that does not hold.

**The full request on the laptop** (measured, one run, 14 threads; the derived figures by `model/m19_full.py`):

| | The full request, 512 + 512 tokens, at a piece of 2^25 |
|---|---|
| The lookup arguments (derived, `tensor model-prove`) | 180, with 105 sumchecks of cut domains |
| The witness, then the proof | 459.5 s, then 1,639.9 s |
| The request: the witness and the proof | 2,099.4 s, 35.0 minutes |
| The request over the control, M15's slice at 1,024 positions proved just before (19.952 s) | 105.2 (derived) |
| `R` of the whole file, committed once a model, apart | 15.66 s |
| The proof's largest phases | the zero-checks, 417.7 s; the batching, 339.1 s; the opening of the request, 317.6 s |
| Peak memory: footprint; resident, with the pages of the mapped files it touched | 7.17 GB; 11.74 GB |
| The mapped files on disk while the prover runs (derived) | 31.4 GB |
| The machine before it: free, inactive or speculative; swap in use | 16.80 GB; none |
| The machine's swap-outs over the run | none |
| The proof | 9,638,768 bytes |
| Verified natively | 0.270 s |

The request committed is 3,524,398,702 elements (2^32 with the padding, 211 columns of 2^24), the lookup arguments
have 5,291,248,833 leaves in all, and `R` is 124,663,300 elements (2^27, 8 columns). The request needed 3,793
exceptions (2^12 rows), and used 131,071 rows of the table of ranges, 14,010 of `GELU`, 42 of the small table and
22,528 of `EXP`. The prover held the request's cells, 3,524,378,227 elements, and the products' outputs, 396,886,528,
in two files mapped into memory, 31.4 GB on disk at 8 bytes an element (derived), and held none of these whole
(derived): the request's codeword at rate 1/2, 211 columns of 2^25 elements, 56.6 GB, which it hashed eight columns
at a time; the batching's vector in the extension, 2^32 elements, 68.7 GB, which it streamed column by column until
it was folded to 2^26, 1.07 GB.

**By phase**, measured beside the plan's projection at the same piece (`model/item14_plan.py`, from M15's slice;
projected):

| Phase | Measured | The plan's projection at 2^25 | Measured over projected (derived) |
|---|---|---|---|
| The witness | 459.5 s | 22.3 s | 20.65 |
| The commitment of the request | 290.6 s | 649.2 s | 0.45 |
| The lookup arguments, with the trees' leaves (104.1 s) | 255.7 s | 323.7 s | 0.79 |
| The zero-checks, with the 105 sumchecks of cut domains | 417.7 s | 74.4 s | 5.61 |
| The products | 5.0 s | 0.2 s | 24.40 |
| The batching | 339.1 s | 31.9 s | 10.63 |
| The opening of the request | 317.6 s | 207.5 s | 1.53 |
| The opening of `R` | 14.1 s | 27.5 s | 0.51 |
| In all | 2,099.4 s | 1,336.7 s | 1.57 |

In all the request took 1.57 times the plan's projection at this piece (derived). The commitment of the request, the
lookup arguments and the opening of `R` took less than projected; the zero-checks, the batching and the products took
5.61 to 24.40 times their projections, and the witness 20.65 times. The plan priced each phase at M15's unit times,
measured on a slice whose values the prover held in memory. Here the zero-checks, the batching and the openings read
the request's values from the mapped files, which are more than the laptop's memory, so from the disk; the witness
computes `crates/model`'s forward pass beside its own cells and writes the files back after each block. How much of
each phase's time is the disk's, and which part of the witness takes its time, was not measured.

**The control.** M15's slice at 1,024 positions, proved again just before the full request on the same laptop, took
19.952 s, 0.96 times its time in [`M15-q35-rerun.md`](M15-q35-rerun.md), 20.703 s (derived): the same slice (its
SHA-256), on the same laptop, on the same day. The full request's times stand beside it, measured in the same run.
The CPU prover's times predict no GPU, and nothing here sets them beside another system.

**Memory, and the runs before this one.** The laptop has 24 GiB, 25.8 GB (`hw.memsize`); before the full request it
left 16.80 GB free, inactive or speculative, with no swap in use (the transcript). The prover's peak footprint was
7.17 GB and its peak resident set 11.74 GB, which counts the pages of the mapped files it touched; the machine swapped
out no page. Six runs of this exit test came before this one, each recorded in the log. At the plan's piece of 2^26
the first ran through, but the machine swapped out 8 pages over the full request, so the piece became 2^25, where a
lookup argument's tree is half as large. Two runs at 2^25 were stopped when other commands ran beside them. In the
fourth the witness wrote the mapped files faster than the kernel wrote them back, the machine's free pages ran out in
15 s and it swapped out 4,045 pages in the request's first 20 s, so the witness now writes its files back after the
embedding, each block and the head, and the prover gives their pages back between phases (`Flush` and
`Store::release`). The fifth ran through with no swap-out in the witness, but the machine swapped out 45,612 pages
(747 MB) at the end of the batching and in the opening of the request, each time the memory its compressor occupied
passed about half of the 24 GiB: the passes over the columns had kept the pages they read until the phase ended. The
passes now give a column's pages back once it is read, and the zero-checks and the witness's counts give a domain's
back once it is done (`Store::give_back`). In the sixth the machine swapped out 79,616 pages during the control,
M15's slice, which this work did not change and which had not swapped in the five runs before: the laptop's other
programs then held about 19 GB of memory compressed and 7 GB in swap. The sixth was cut short in the full request
when the session running it ended, and, as the maintainer decided, the laptop was restarted and its other programs
kept closed for this run, which began with no swap in use. Beside this run, no command of this work ran but a
sampler that read `vm_stat` every 10 s, and short reads of the transcript and of the sampler's file.

**The guest** (measured: SP1 6.10.0's executor with gas estimation on), stage by stage, in PGU:

| Stage | The full request, a piece of 2^25, 180 arguments |
|---|---|
| Reading the input | 4,257 |
| The claim: reading it and building GPT-2's statement from the sizes | 61,244,369 |
| The lookup arguments | 84,967,628 |
| The zero-checks, with the 105 sumchecks of cut domains | 75,835,983 |
| The products | 12,253,018 |
| The batching | 66,019,354 |
| The opening of the request | 23,869,719 |
| The opening of `R` | 13,303,704 |
| In all, as SP1 reports it (350,087,451 cycles, 372,247 calls of Poseidon2) | 337,498,032 |
| With the input rows SP1's report leaves out (derived, 1.387 PGU a byte of the proof, the claim and the sizes, 9,643,002 bytes) | 350,877,066, 3.51 x 10^8 |

The lookups are checked in one tree an argument, the form the slice's verifier runs since Q35, with a domain whose
lookups are more than a piece holds cut across arguments; the gas depends on that form and on the piece. For the full
request it is 1.17 of D-024's line of 3 x 10^8 PGU (derived), in that form and at a piece of 2^25, where the plan
projected 1.76 x 10^8 PGU and a proof of 8.58 MB (`model/item14_plan.py`; projected): the gas measured is 1.99 times
the projection, the proof 1.12 times (derived). As the maintainer decided on 8 Dec 2026, D-024's line does not stop
items 14 and 15, and the gas is recorded with its form and its piece. The cards prove at a piece of 2^28, where the
statement has 27 arguments and one sumcheck of a cut domain (`tensor model-sizes`); the guest's gas there was not
measured.

The stage "claim" is 17 % of the full request's gas (derived), 61,244,369 PGU, where it was 48,318,533 for M18's
request of 16 + 16 tokens: it builds the same 198 domains and 102 products, at larger sizes. Building one block's
domains once for the twelve, which M18 left to M19, was not done.

The zero-checks, with the further sumchecks of cut domains in the same stage, are 21.6 % of the gas (derived):
75,835,983 PGU measured, where section 4's price of the request's zero-checks at this piece, 6,733 rounds of degree 6
at M15's unit after Q35 (`model/stage4_b.py`), is 17,359,276 PGU (derived), so 4.37 times the price, where M17
measured 3.55 for one block at 16 positions and 3.15 at 128 (Q36).

SP1's own part, its smallest compressed proof plus the guest's gas at M12's rate, would be 41.98 s on M12's third
machine (projected: `model/m19_full.py`, from M12's rate; a time of another machine, which nothing here sets beside a
time of the laptop).

**M18's request again, at a piece of 2^22** (measured; step 4 of the transcript): 27 arguments, 2 sumchecks of cut
domains, the logits' among them; the request in 49.50 s, the proof 5,252,896 bytes, accepted natively and by the
guest, for 181,417,583 PGU as SP1 reports it and 188,706,001 PGU with the input rows (derived).

**The statement proved** (derived, `tensor model-sizes` and `tensor model-prove`, from the statement as built). At
512 + 512 tokens it has 198 domains and 102 products. A lookup's leaves still cover its domain's padded side:
5,291,232,453 leaves with one row of exceptions, as `tensor model-sizes` lays it out (5,291,248,833 in the request
proved, with its 2^12 rows), where section 3 of the note counts 3,262,477,312 lookups, 1.62 times. At the run's piece
of 2^25 they are laid into 180 arguments, with 105 further sumchecks of cut domains; at 2^26 into 102 (52 further
sumchecks), and at 2^28, the cards' piece, into 27 (1), where section 12 of the note counts 53 and 14 arguments from
section 3's lookups in boxes, and the plan 105 at 2^25. The further sumchecks give 2,963 values, those of the inputs
their lookups read, where every input but a product's output would be 16,983; the zero-checks give 12,014 (counted by
the prover on its statement). The lookup phases took 255.7 s of the proof's 1,639.9 s (16 %); if their time were in
proportion to the leaves, which is an assumption, leaves laid box by box, as section 3 counts the lookups, would take
98.1 s less, 6 % of the proof (derived). Laying them so is left open.

**The tamper cases** (measured: natively and in SP1's executor, on M18's request at a piece of 2^22; step 5 of the
transcript). Each was refused with exit code 1, no public values, and the message and file its case expects. They
are M18's 45 cases and two on a cut domain: case 14 changes a round of the further sumcheck of the logits, which this
piece cuts across arguments, and case 15 the value that a range lookup of the logits reads at a further argument's
point; case 1 now writes M18's version, 4. The first 31 change the proof or the claim; the other 16 change the
witness, or the values of `R` or the tables that the prover holds, and the prover, its own checks off, makes a proof
of it, with the counts of the tables' rows rebuilt to follow the change (but in cases 45 to 47), so that the change
is the only thing wrong. For those, the column "the prover's check" is what the prover's own check of the witness
found when it rebuilt the counts, which shows that the change was made: it takes each domain's relations and lookups,
not the matrix products, and keeps at most eight findings. Cases 45 to 47 do not run it.

| Case | The change | Refused by | The prover's check |
|---|---|---|---|
| 1 version | the proof's version is 4, M18's | `proof reader: the proof's version is not 5` |  |
| 2 sizes | log2 of the exceptions' rows is 21 | `proof reader: the proof's sizes are out of range` |  |
| 3 piece | the piece is 2^29 | `proof reader: the piece is above 2^28 or below a lookup's leaves` |  |
| 4 small piece | the piece is 2^1, below a lookup's leaves | `proof reader: the piece is above 2^28 or below a lookup's leaves` |  |
| 5 queries | 202 queries | `proof reader: the proof does not have the parameters' number of queries` |  |
| 6 denominator | the first lookup argument's root: its denominator 0 | `lookup argument: a denominator is zero` |  |
| 7 root | the first lookup argument's root: its numerator + 1 | `lookup argument: a layer does not match its claim` |  |
| 8 gkr round | a round of the first lookup argument's second layer + 1 | `lookup argument: a round does not sum to its claim` |  |
| 9 gkr layer | the values of the first lookup argument's third layer + 1 | `lookup argument: a layer does not match its claim` |  |
| 10 leaf | a lookup's value at its argument's point + 1 | `lookup argument: a leaf does not match the values given at the point` |  |
| 11 side | the count of the table of ranges at the sides' point + 1 | `lookup argument: a leaf does not match the values given at the point` |  |
| 12 zero round | a round of the logits' zero-check + 1 | `zero-check: a round does not sum to its claim` |  |
| 13 zero | an input of the logits at the zero-check's point + 1 | `zero-check: the relations do not hold at the point` |  |
| 14 cut round | a round of a cut domain's sumcheck at a further argument's point (logits) + 1 | `lookups of a cut domain: a round does not sum to its claim` |  |
| 15 cut | the value a range lookup of a cut domain reads at a further argument's point (logits) + 1 | `lookups of a cut domain: the leaves do not hold at the point` |  |
| 16 product round | a round of the head's product + 1 | `matrix product: a round does not sum to its claim` |  |
| 17 product | an operand of the head's product at its point + 1 | `matrix product: the last round is not the product of the operands` |  |
| 18 batch round | a round of the request's batching + 1 | `batching of the request: a round does not sum to its claim` |  |
| 19 row | a row of the request's first query + 1 | `opening of the request: a row's path does not lead to the root` |  |
| 20 R's path | a digest of the path of `R`'s first query + 1 | `opening of R: a row's path does not lead to the root` |  |
| 21 after | a word after the proof | `proof reader: bytes after the proof` |  |
| 22 early | the proof's last word removed | `proof reader: the proof ends early` |  |
| 23 wrong R | the claim's `R` with one bit changed | `lookup argument: a round does not sum to its claim` |  |
| 24 claim's version | the claim's version is 2, the recorded programs' claim's | `the claim: the version is not 3` |  |
| 25 mode | the claim's mode is 1, the recorded programs' checked mode | `the claim: the mode is not build B's` |  |
| 26 trailing | a byte after the claim's last reply token | `the claim: bytes follow the last reply token` |  |
| 27 semantics | the semantics identifier intgpt2-v2 | `the claim: the semantics identifier is not intgpt2-v1` |  |
| 28 two requests | the request twice in one claim | `the claim: this build proves one request` |  |
| 29 shape | the prompt's first token removed | `the claim: the prompt and the reply are not of this build's sizes` |  |
| 30 token | the prompt's first token is the vocabulary's size | `the claim: a token is not below the vocabulary's size` |  |
| 31 reply in the claim | the claim's last reply token + 1, the proof made for the reply of the model | `lookup argument: a round does not sum to its claim` |  |
| 32 embedding | the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped | `zero-check: a round does not sum to its claim` | relations of `embed`, `ln1 rows`, `ln1` and `r1` at index 0 |
| 33 token's multiplier | the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it | `matrix product: a round does not sum to its claim` | none: the relations hold, the rounding's cells following the change, and the check does not take the products |
| 34 weight | the attention weight of position 0 in row 31 of head 0 of block 0 + 1 | `zero-check: a round does not sum to its claim` | a relation of `scores` |
| 35 later | an attention weight of 1 from row 0 to position 1 of head 0 of block 0 | `zero-check: a round does not sum to its claim` | a relation of `scores` |
| 36 residual | the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped | `zero-check: a round does not sum to its claim` | relations of `r1`, `ln2 rows`, `ln2` and `r2` at index 0 |
| 37 product output | the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it | `matrix product: a round does not sum to its claim` | none: the relations hold, the rounding's cells following the change, and the check does not take the products |
| 38 LayerNorm | the first LayerNorm's output of block 0 + 1 at index 0 | `zero-check: a round does not sum to its claim` | a relation of `ln1` |
| 39 shift | the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it | `lookup argument: the lookups and the tables do not balance` | relations of `ln1 rows` and `ln1`; values of `ln1` not below 2^9 |
| 40 GELU's lookup | `GELU`'s value + 1 at index 0 of block 0's MLP, where it is looked up in `GELU`'s table | `lookup argument: the lookups and the tables do not balance` | a relation of `mlp`; a pair that is not a row of `GELU` |
| 41 range | a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more | `lookup argument: the lookups and the tables do not balance` | only the cell: 73410 is not below 2^16 |
| 42 last block | the residual after block 11's MLP + 1 at its first element | `zero-check: a round does not sum to its claim` | a relation of `r2` |
| 43 logit | the logit of token 0 before the first reply token + 1, its difference to the largest following it | `zero-check: a round does not sum to its claim` | a relation of `logits` |
| 44 reply | the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row | `lookup argument: the lookups and the tables do not balance` | the arg-max's cells of `logits` at the last reply token's position, not below 2^16 (the first eight it reports) |
| 45 GELU | `GELU`'s entry 0, which no lookup uses, + 1 in the prover's values of `R`, not in `R` itself | `opening of R: a row's path does not lead to the root` | not run |
| 46 exception | the first exception's value + 1 in the table of exceptions | `lookup argument: the lookups and the tables do not balance` | not run |
| 47 count | the count of row 1 of the table of ranges + 1 | `lookup argument: the lookups and the tables do not balance` | not run |

## What was not measured, and what is left open

- **No SP1 proof, no card.** The guest ran in SP1's executor only. The full request on one L40S, with SP1's proof of
  the guest's run, is M20; on one H200, M21 (roadmap items 14 and 15).
- **One full request.** The full request was proved once in this record, at one piece (2^25). The statement is laid
  out at 2 to 1,024 positions and at pieces of 2^24, 2^26 and 2^28 without a witness (the transcript's `tensor
  model-sizes`). The six runs before this one ("What was found") are in the log, not here.
- **The swap-outs are the machine's.** `vm_stat` counts the pages the whole machine swapped out, whichever program's
  they were. None were swapped out over this run, on the laptop restarted before it with its other programs closed;
  with them open, the sixth run swapped during the control (above). How much room the full request leaves the
  laptop's other programs was not measured.
- **The leaves outside the boxes.** A lookup's leaves still cover its domain's padded side, more leaves than section
  3 of the note counts lookups. Laying them box by box is left open; the figures script says what it would save if
  the lookup phases' time were in proportion to the leaves, which is an assumption.
- **The laptop's times** are of a CPU and a disk: the batching and the openings read the mapped files again, and their
  time depends on the disk as much as on the CPU. They predict no card.
- **The witness's parts were not timed**: the forward pass of `crates/model` it is checked against, its own cells and
  the products' outputs, the uses of the tables' rows, the table of exceptions.
- **The guest's statement** is still built domain by domain for each of the twelve blocks: building one block's
  domains once for the twelve, which M18 left to M19, was not done; the stage "claim" is 17 % of the full
  request's gas (derived), where it was 27 % of M18's.
- **The tamper cases** cover the changes listed, on M18's request at a piece of 2^22, and say nothing about the others.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the command
  `tensor` of `crates/tensor-host/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m19_full.py` reads them, and refuses a record whose figures do not hold together:
  `tests/stage4/test_m19_full.py` changes copies of this record and checks that each change is refused.
- **The transcript's last step** is the output of `model/m19_full.py` on this run.
- **The commit.** The run was made at commit `8fdd823`, with the crates, the script and the exit test as committed (the
  transcript's `git status`). The guest programs were built from that commit's code during the run, and `tensor
  program`, `tensor block-program` and `tensor model-program` print their SHA-256 and keys. The section after the
  transcript shows that neither recorded program changed.

## Transcript

The whole output of `scripts/m19-exit-test.sh`, run once on the development machine in 3,284 s; it ended with exit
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
8fdd823
$ git status --porcelain -- crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-model-guest crates/tensor-host model/m19_full.py scripts/m19-exit-test.sh
(no line: these files are those of the commit)
$ sha256sum out/gpt2-int.bin tests/requests/gpt2-512x512.txt tests/requests/gpt2-16x16.txt
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
18380e9e73a344ae8572c406fce2d38adb3527f89af78b5558793e2b38d64753  tests/requests/gpt2-512x512.txt
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt

## Build crates/tensor: the slice's, the block's and the whole model's prover and verifier, no SP1
$ (cd crates/tensor && cargo build --release --locked)
    Finished `release` profile [optimized] target(s) in 0.07s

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
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.03s
test every_case_is_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.06s
test gpt2::tests::gpt2s_identifier ... ok
test circuit::tests::sides_are_cut_by_their_binary_digits ... ok
test pubs::tests::each_value_is_its_own_extension ... ok
test circuit::tests::the_squares_cover_the_lower_triangle_once ... ok
test circuit::tests::a_column_is_the_sum_of_its_boxes ... ok
test claim::tests::a_claim_reads_back ... ok
test circuit::tests::a_column_finds_its_places_in_its_boxes ... ok
test gpt2::tests::an_indicator_whose_factors_share_a_variable_is_refused - should panic ... ok
test gpt2::tests::r_holds_every_value_of_the_file_once ... ok
test gpt2::tests::no_lookup_reads_a_products_output ... ok
test gpt2::tests::the_whole_model_holds_together ... ok
test result: ok. 11 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
test commit::tests::a_stores_columns_are_its_laid_vector ... ok
test witness::tests::rows_are_direct ... ok
test commit::tests::the_opening_writes_what_the_first_slices_writes ... ok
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
test result: ok. 7 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 11.37s
test poly::tests::the_table_and_the_folds_agree_with_the_definition ... ok
test ntt::tests::the_codeword_holds_the_multilinear_polynomial ... ok
test slice::tests::a_slice_file_reads_back_as_written ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test every_check_of_the_verifier_fires_and_no_moved_word_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 27.74s
test an_honest_proof_is_accepted_and_changes_to_it_are_refused ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.29s
test field::tests::seven_is_not_a_square_and_the_roots_have_their_order ... ok
test field::tests::signed_integers ... ok
test field::tests::two_to_the_128_modulo_g ... ok
test field::tests::extension_product_is_the_schoolbook_one ... ok
test layout::tests::segments_are_aligned_and_the_sizes_are_the_slices ... ok
test sponge::tests::a_path_leads_to_its_root ... ok
test field::tests::inverses ... ok
test sponge::tests::a_second_challenge_permutes_again ... ok
test tables::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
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
warning: tensor-host@0.1.0: tensor-guest built at 2026-12-08 11:16:26
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-full-guest built at 2026-12-08 11:16:27
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-model-guest built at 2026-12-08 11:16:27
    Finished `release` profile [optimized] target(s) in 0.73s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of crates/tensor-host: the slice's guest (M15); the block's guest (M17); the whole model's guest on synth-b at its smallest piece, accepted, and each tamper case refused in it for its reason
$ (cd crates/tensor-host && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_block_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.63s
test the_units_run_and_agree_with_the_native_computation ... ok
test the_guest_accepts_a_proof_and_refuses_changed_ones ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.07s
test the_request_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 32.16s
test every_tamper_case_is_refused_for_its_reason_natively_and_in_the_guest ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 41.47s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest programs: the slice's, as M15's record after Q35 has it; the block's, as M17's record has it; and the whole model's, a program of its own with its own key
$ <repo>/crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ <repo>/crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9
$ <repo>/crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=845752 sha256=bbd53dc0161742d79950bbc2967a86aafa81b8b413ac3289e47a089a4fa68e19 vkey=0x006026f00cafeb4d7e7cb89f2abed521b071bbafb50aaf95f43d7b5d8b9183f5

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
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 elements=134217728 log_n=27 columns=8 values_s=0.222 commit_s=15.970 peak_rss_MB=5173.3 sizes=12,768,12,6,3072,50257,1024,22528,14
       16.45 real       131.53 user        58.76 sys
          5173280768  maximum resident set size
                   0  swaps
          4436938856  peak memory footprint

## Step 1, the control: M15's slice at 1,024 positions, its data and its proof
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 10 out/m19/slice-1024.bin
RESULT data T=1024 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=fa1233dbb520dfcb0eb9da4e2b5630a45c87c6faff08d322a95e65019a02a2e2 u_checked=yes
RESULT swapouts run=control when=before pages=0
$ <repo>/crates/tensor-host/target/release/tensor prove out/m19/slice-1024.bin out/m19/slice-proof-1024.bin
RESULT phase T=1024 phase="commitment of the request" seconds=10.979
RESULT phase T=1024 phase="lookup argument" seconds=2.172
RESULT phase T=1024 phase="zero-check" seconds=1.033
RESULT phase T=1024 phase="matrix product" seconds=0.003
RESULT phase T=1024 phase="batching" seconds=0.423
RESULT phase T=1024 phase="opening of the request" seconds=3.327
RESULT phase T=1024 phase="opening of R" seconds=1.688
RESULT prove T=1024 threads=14 commit_R_s=3.850 witness_s=0.291 proof_s=19.661 request_s=19.952 verify_native_s=0.091 proof_bytes=4082824 peak_rss_MB=10847.5 peak_rss_after_R_MB=1393.8 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       23.94 real       248.07 user        41.68 sys
         10847518720  maximum resident set size
                   0  swaps
          9565069496  peak memory footprint
RESULT swapouts run=control when=after pages=0

## Step 2, the full request at a piece of 2^25: the witness from the integer model, R, the proof, the claim, the verifier natively; the cells and the products' outputs in files of out/m19/store, mapped into memory
RESULT free run=request1024 pages_free=665178 pages_inactive=350740 pages_speculative=9196 swap_used="0.00M"
RESULT swapouts run=request1024 when=before pages=0
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-512x512.txt 25 out/m19/request-1024-25.proof out/m19/request-1024-25.claim out/m19/store
RESULT model_phase T=1024 piece=25 phase="commitment of the request" seconds=290.616
RESULT model_phase T=1024 piece=25 phase="the trees' leaves" seconds=104.129
RESULT model_phase T=1024 piece=25 phase="lookup arguments" seconds=151.609
RESULT model_phase T=1024 piece=25 phase="zero-checks" seconds=417.722
RESULT model_phase T=1024 piece=25 phase="products" seconds=5.046
RESULT model_phase T=1024 piece=25 phase="batching" seconds=339.095
RESULT model_phase T=1024 piece=25 phase="opening of the request" seconds=317.561
RESULT model_phase T=1024 piece=25 phase="opening of R" seconds=14.086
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
RESULT model_prove T=1024 P=512 R=512 piece=25 threads=14 store=mapped cells_elements=3524378227 outputs_elements=396886528 R_values_s=0.228 witness_s=459.535 commit_R_s=15.658 proof_s=1639.873 request_s=2099.408 verify_native_s=0.270 proof_bytes=9638768 peak_rss_MB=11742.1 peak_rss_after_witness_MB=9673.5 peak_rss_after_R_MB=9673.5
RESULT model_sizes T=1024 piece=25 domains=198 products=102 arguments=180 cut_sumchecks=105 zero_values=12014 cut_values=2963 cut_values_every_input=16983 leaves=5291248833 request_used=3524398702 request_log_n=32 request_columns=211 r_used=124663300 r_log_n=27 r_columns=8 log_e=12 exceptions=3793 rows_used_range=131071 rows_used_gelu=14010 rows_used_small=42 rows_used_exp=22528
RESULT model_claim T=1024 piece=25 accepted=yes reply_equal_request=yes reply_tokens=512 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f claim_bytes=4162 claim_sha256=7e53218f0efec1385ae9044d00ba3e3f39a27cc73b62df4955520cfa8c8fdec4
     2115.86 real      8977.75 user      4596.29 sys
         11742134272  maximum resident set size
                   0  swaps
          7166309512  peak memory footprint
RESULT swapouts run=request1024 when=after pages=0

## Step 3, the full request's verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m19/request-1024-25.claim out/m19/request-1024-25.proof
RESULT model_guest T=1024 stop=0 stage="read" exit=0 cycles=1394 gas=4257 gas_of_stage=4257 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=1024 stop=1 stage="claim" exit=0 cycles=66690790 gas=61248626 gas_of_stage=61244369 poseidon2=261 sha_compress=8 public_values_bytes=0 wall_s=1.0
RESULT model_guest T=1024 stop=2 stage="lookup arguments" exit=0 cycles=158266150 gas=146216254 gas_of_stage=84967628 poseidon2=184026 sha_compress=8 public_values_bytes=0 wall_s=2.5
RESULT model_guest T=1024 stop=3 stage="zero-checks" exit=0 cycles=239822329 gas=222052237 gas_of_stage=75835983 poseidon2=225367 sha_compress=8 public_values_bytes=0 wall_s=3.8
RESULT model_guest T=1024 stop=4 stage="products" exit=0 cycles=253469581 gas=234305255 gas_of_stage=12253018 poseidon2=229321 sha_compress=8 public_values_bytes=0 wall_s=3.9
RESULT model_guest T=1024 stop=5 stage="batching" exit=0 cycles=322372567 gas=300324609 gas_of_stage=66019354 poseidon2=229499 sha_compress=8 public_values_bytes=0 wall_s=4.9
RESULT model_guest T=1024 stop=6 stage="opening of the request" exit=0 cycles=338720098 gas=324194328 gas_of_stage=23869719 poseidon2=300873 sha_compress=10970 public_values_bytes=0 wall_s=5.3
RESULT model_guest T=1024 stop=7 stage="opening of R" exit=0 cycles=350087451 gas=337498032 gas_of_stage=13303704 poseidon2=372247 sha_compress=11848 public_values_bytes=4266 wall_s=5.5
RESULT model_guest public_values_bytes=4266 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000000020000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f01000001010000140d00006c1900001e010000b7220000f8030000541200001f0100005f020000fd0300000d0000005f05000026020000881f000067140000a1020000310200009701000024030000e00200007b01000006010000289b00000b000000db0100006a02000006010000622e00005d0d0000ff010000890d0000a1020000540b000040040000251b000022010000d20900001303000006010000f54200000b0000002a770000de02000069600000220100005b0400005d860000900200007a050000571400000d0000001430000001010000ec5f0000910300001e010000f00b00001f0100000101000034060000fb0600000b000000ef02000006010000853500000b000000220100009f1000005e0200003d3b000049010000960d00007f0900000d000000ac0c0000fd3100001f01000001010000b2190000040100001e0100007c0600000b000000ef02000001010000326300001e0100004c2000000b00000022010000d0010000a80c0000591a00008c1b00003f010000670d0000241800001c010000b107000006010000bc050000101e00001c0100008e1300004901000006010000360500001e01000006010000660200000d000000226a0000fc010000f78500000601000025120000aa030000cb0400001302000046010000de0200001e010000970200003b1b000026020000785300000d000000a27300003f01000006010000cb1d0000c70600001e01000006010000aa1e0000e10100000f030000a70100001c01000020000000824200009a090000351e0000a00100001b0f000097020000bd180000a60100001202000057020000df7600001c010000aa0400000d0000007106000006010000bd180000de2900003f010000010100007a05000057020000df7600007b01000006010000e0020000911e00000b00000063040000ba0400001e0100000601000043a600002e07000006010000911e0000d3010000130b0000050200007d0600000b0000000b020000060100008242000075450000cc080000db01000006010000d4450000fc040000de11000001000000712d000059010000b10d00001c010000a116000006010000134f0000a5060000ad07000084a700000d0000006e010000280000007c0300000b0200002902000013020000d1010000dd1900000b000000000e0000a1020000ee0200009701000050080000760600000d0000006e0100002800000026020000060100003b2000001f01000068020000fd0300006a02000006010000000c0000ad6d00000b00000022010000c2020000460100003a010000cc010000b3020000b10d000001000000cb100000fb0a000007000000186a0000270a0000c6000000dc000000dc000000dc0000006b9100002f350000060100004c0600001e01000001010000470500001e0100004a0c00000b00000089010000e81900006302000006010000470500003e010000a51900000e0200003b3e0000c6000000dc000000dc000000dc0000006302000097010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a105000091020000c6000000dc000000dc000000dc000000a80900001c03000091020000c6000000dc000000dc000000dc00000049010000c40700001f010000e70e000019000000c6000000dc000000dc000000dc000000dc000000dc000000dc000000dc000000a8090000ed3d0000c4070000c6000000dc000000dc000000dc000000a1050000e85600001c010000310900004901000006010000e2570000b01400001900000001010000612b00000b000000a0050000152b0000942d00000b000000010100007a050000270e0000f36b00000b000000de020000718d00000b0000002a1d00001f0100000101000006170000474d00000b00000001010000826d00005f01000080360000173500000b00000001010000cd020000f51700004c1800000b000000b6160000275f00000b00000092180000398900000b00000001010000870f00001e01000006010000484b00000b000000220100002a4f0000c11c00008901000013120000410100000b0000003a010000cc0200000d0e00001c010000f1040000eb0600000601000000170000ca0200009d2300009702000094120000ca0800003f010000e7a200000d0000002a120000950200001f010000a2020000431200009e020000750400000601000005050000220100000a090000730c00006e030000900700001f01000006010000241800000d000000ea03000006010000e30d000047080000ba250000000500001e0600003e0e0000a304000013030000ff01000082030000090800001f0100000101000095050000a4050000551400007bad00000d0000007f01000023160000f30300001f010000bc19000094440000a60100000601000061060000220100007c060000a6010000060100002c2400000d0000006a21000006010000080a00001e010000964c00000b000000e4010000ba04000009030000de0200000d0b0000af24000090020000771d00000b000000220100006301000001010000a00100000c0000009f2b0000e40100005a0a0000620700005b0400008e0d00002c03000006010000289b0000a80c0000ef150000a60100004c2000000d000000cf4100003a520000894b0000718d000092360000060100002915000063040000bc1700002201000076010000ef100000fe010000060100001a090000504e000046010000000200009913000006010000289b00000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000b00000022010000060100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000cd0300001c01000013030000060100004c2000000d0000007f0100004c20000075010000733e0561f29a842bf3ff640f3ac9fa328f695535458d152549c9dc5db489ad2f0c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000

## Step 4, M18's request at a piece of 2^22, where the logits' lookups are cut across arguments: the proof, the verifier natively and as SP1's guest
RESULT swapouts run=request32 when=before pages=0
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22 out/m19/request-32-22.proof out/m19/request-32-22.claim
RESULT model_phase T=32 piece=22 phase="commitment of the request" seconds=11.434
RESULT model_phase T=32 piece=22 phase="the trees' leaves" seconds=1.126
RESULT model_phase T=32 piece=22 phase="lookup arguments" seconds=2.985
RESULT model_phase T=32 piece=22 phase="zero-checks" seconds=4.128
RESULT model_phase T=32 piece=22 phase="products" seconds=0.749
RESULT model_phase T=32 piece=22 phase="batching" seconds=3.986
RESULT model_phase T=32 piece=22 phase="opening of the request" seconds=9.489
RESULT model_phase T=32 piece=22 phase="opening of R" seconds=14.129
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
RESULT model_prove T=32 P=16 R=16 piece=22 threads=14 store=memory cells_elements=61745187 outputs_elements=6307856 R_values_s=0.222 witness_s=1.467 commit_R_s=16.585 proof_s=48.032 request_s=49.499 verify_native_s=0.134 proof_bytes=5252896 peak_rss_MB=7783.8 peak_rss_after_witness_MB=2534.7 peak_rss_after_R_MB=6025.0
RESULT model_sizes T=32 piece=22 domains=198 products=102 arguments=27 cut_sumchecks=2 zero_values=12014 cut_values=58 cut_values_every_input=158 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=22 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       66.70 real       498.58 user       253.08 sys
          7783825408  maximum resident set size
                   0  swaps
          6159439920  peak memory footprint
RESULT swapouts run=request32 when=after pages=0
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m19/request-32-22.claim out/m19/request-32-22.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1394 gas=4257 gas_of_stage=4257 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=52312003 gas=48322810 gas_of_stage=48318553 poseidon2=13 sha_compress=8 public_values_bytes=0 wall_s=0.8
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=67229088 gas=62229742 gas_of_stage=13906932 poseidon2=24520 sha_compress=8 public_values_bytes=0 wall_s=1.0
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=119944746 gas=110489434 gas_of_stage=48259692 poseidon2=46046 sha_compress=8 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=123617831 gas=114006546 gas_of_stage=3517112 poseidon2=49775 sha_compress=8 public_values_bytes=0 wall_s=1.9
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=166957667 gas=155354966 gas_of_stage=41348420 poseidon2=49935 sha_compress=8 public_values_bytes=0 wall_s=2.5
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=178043838 gas=168157256 gas_of_stage=12802290 poseidon2=121309 sha_compress=414 public_values_bytes=0 wall_s=2.7
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=189399630 gas=181417583 gas_of_stage=13260327 poseidon2=192683 sha_compress=1230 public_values_bytes=298 wall_s=3.1
RESULT model_guest public_values_bytes=298 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000

## Step 5: the tamper cases at a piece of 2^22, natively and in the guest
$ <repo>/crates/tensor-host/target/release/tensor model-tamper out/gpt2-int.bin tests/requests/gpt2-16x16.txt 22
RESULT model_tamper made=47 cases_s=766.1
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:433:5" message="proof reader: the proof's version is not 5" expected="proof reader: the proof's version is not 5" native="proof reader: the proof's version is not 5" gas=11877 witness="" change="the proof's version is 4, M18's"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:436:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=11887 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:437:5" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=11969 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:240:42" message="proof reader: the piece is above 2^28 or below a lookup's leaves" expected="proof reader: the piece is above 2^28 or below a lookup's leaves" native="proof reader: the piece is above 2^28 or below a lookup's leaves" gas=44608443 witness="" change="the piece is 2^1, below a lookup's leaves"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:438:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=12016 witness="" change="202 queries"
RESULT model_tamper case=6 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:111:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=45755095 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=7 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:125:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=45756158 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=8 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=45756997 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=9 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:125:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=45763587 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=10 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:275:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=55664698 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=11 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:275:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=57425938 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=12 name="zero round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=102879331 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=13 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:13" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=103114754 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=14 name="cut round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookups of a cut domain: a round does not sum to its claim" expected="lookups of a cut domain: a round does not sum to its claim" native="lookups of a cut domain: a round does not sum to its claim" gas=103361708 witness="" change="a round of a cut domain's sumcheck at a further argument's point (logits) + 1"
RESULT model_tamper case=15 name="cut" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:341:13" message="lookups of a cut domain: the leaves do not hold at the point" expected="lookups of a cut domain: the leaves do not hold at the point" native="lookups of a cut domain: the leaves do not hold at the point" gas=103492621 witness="" change="the value a range lookup of a cut domain reads at a further argument's point (logits) + 1"
RESULT model_tamper case=16 name="product round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=106916101 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=17 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:372:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=106948140 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=18 name="batch round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=118273995 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=19 name="row" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=146290144 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=20 name="R's path" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=159096035 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=21 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=172301695 witness="" change="a word after the proof"
RESULT model_tamper case=22 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=172300037 witness="" change="the proof's last word removed"
RESULT model_tamper case=23 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=45756997 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=24 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:429:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=9254 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=25 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:429:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=9294 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=26 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:429:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=12303 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=27 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:440:74" message="the claim: the semantics identifier is not intgpt2-v1" expected="the claim: the semantics identifier is not intgpt2-v1" native="the claim: the semantics identifier is not intgpt2-v1" gas=12090 witness="" change="the semantics identifier intgpt2-v2"
RESULT model_tamper case=28 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:440:74" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=13573 witness="" change="the request twice in one claim"
RESULT model_tamper case=29 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:440:74" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=12218 witness="" change="the prompt's first token removed"
RESULT model_tamper case=30 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:440:74" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=12353 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=31 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=45756997 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=32 name="embedding" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=57585175 witness="relation 1 of embed is not zero at index 0; relation 5 of ln1 rows is not zero at index 0; relation 0 of ln1 is not zero at index 0; relation 3 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=33 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=103786465 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=34 name="weight" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=59095807 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=35 name="later" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=59095807 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=36 name="residual" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=60054084 witness="relation 1 of r1 is not zero at index 0; relation 5 of ln2 rows is not zero at index 0; relation 0 of ln2 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=37 name="product output" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=103884374 witness="" change="the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=38 name="LayerNorm" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=58190102 witness="relation 5 of ln1 is not zero at index 0" change="the first LayerNorm's output of block 0 + 1 at index 0"
RESULT model_tamper case=39 name="shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:253:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=54783844 witness="relation 3 of ln1 rows is not zero at index 0; relation 3 of ln1 is not zero at index 0; relation 3 of ln1 is not zero at index 1; lookup 11 of ln1 at index 1: 765 is not below 2^9; relation 3 of ln1 is not zero at index 2; relation 3 of ln1 is not zero at index 3; lookup 11 of ln1 at index 3: 582 is not below 2^9; relation 3 of ln1 is not zero at index 4" change="the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it"
RESULT model_tamper case=40 name="GELU's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:253:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=54783844 witness="relation 5 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (8175, 18446744069414583785) is not a row of Gelu" change="GELU's value + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=41 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:253:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=54783844 witness="lookup 2 of q at index 0: 73410 is not below 2^16" change="a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=42 name="last block" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=102059074 witness="relation 1 of r2 is not zero at index 0" change="the residual after block 11's MLP + 1 at its first element"
RESULT model_tamper case=43 name="logit" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=102879330 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=44 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:253:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=54783844 witness="lookup 9 of logits at index 983040: 281474976645110 is not below 2^16; lookup 9 of logits at index 983041: 281474976645111 is not below 2^16; lookup 9 of logits at index 983046: 281474976645116 is not below 2^16; lookup 9 of logits at index 983047: 281474976645118 is not below 2^16; lookup 9 of logits at index 983048: 281474976645117 is not below 2^16; lookup 9 of logits at index 983049: 281474976645119 is not below 2^16; lookup 9 of logits at index 983051: 281474976645107 is not below 2^16; lookup 9 of logits at index 983052: 281474976645113 is not below 2^16" change="the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=45 name="GELU" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=159093395 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=46 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:253:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=54783844 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=47 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:253:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=54783844 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper made=47 refused=47

## Step 6: the derived figures, from the RESULT lines above
$ python3 -I model/m19_full.py <log of this run>
== 1. the run (measured): Apple M4 Pro, 14 CPUs, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1
   the slice's guest program: the program of research/runs/M15-q35-rerun.md, unchanged; the block's: the program of research/runs/M17-block.md, unchanged
   the whole model's guest program (crates/tensor-model-guest): 845,752 bytes, SHA-256 bbd53dc0161742d79950bbc2967a86aafa81b8b413ac3289e47a089a4fa68e19, key 0x006026f00cafeb4d7e7cb89f2abed521b071bbafb50aaf95f43d7b5d8b9183f5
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
   R = 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777: 134,217,728 elements, committed in 15.97 s; peak 5.17 GB resident
== 4. the control: M15's slice at 1,024 positions proved again just before the full request (measured)
   19.952 s here; 20.703 s in research/runs/M15-q35-rerun.md: 0.96 times, the same slice on the same laptop
== 5. the full request on the laptop's CPU, at a piece of 2^25 (measured; it predicts no GPU)
   the witness 459.5 s, the proof 1639.9 s: the request 2099.4 s = 35.0 minutes = 105.2 times the control (derived); R committed once a model in 15.66 s; 14 threads; the proof 9,638,768 bytes, verified natively in 0.270 s
   before it the machine left 16.80 GB free, inactive or speculative, with 0.00M of swap in use; its peak memory: 7.17 GB of footprint and 11.74 GB resident (/usr/bin/time -l; resident counts the pages of the mapped files); the machine's swap-outs over it: 0.00 GB
   198 domains, 102 products, 5,291,248,833 leaves of lookups in 180 arguments, 105 sumchecks of cut domains; the request 3,524,398,702 elements (2^32, 211 columns), R 124,663,300; exceptions 3793 (2^12 rows); rows of the tables used: ranges 131,071, GELU 14,010, the small table 42, EXP 22,528
   the mapped files: the request's cells, 3,524,378,227 elements, and the products' outputs, 396,886,528, at 8 bytes an element: 31.4 GB on disk while the prover runs (derived)
   the values the sumchecks over domains give: the zero-checks 12,014, the 105 sumchecks of cut domains 2,963, those of the inputs their lookups read, where every input but a product's output would be 16,983 (counted by the prover on its statement)
   never held whole (derived): the request's codeword at rate 1/2, 211 columns of 2^25 elements, 56.6 GB, hashed eight columns at a time; the batching's vector in the extension, 2^32 elements, 68.7 GB, streamed column by column until it is folded to 2^26, 1.07 GB
   by phase, measured beside the plan's projection at 2^25 (model/item14_plan.py, from M15's slice; projected):
      witness                       459.5 s measured,     22.3 s projected,  20.65 times
      commitment of the request     290.6 s measured,    649.2 s projected,   0.45 times
      lookup argument               255.7 s measured,    323.7 s projected,   0.79 times
      zero-check                    417.7 s measured,     74.4 s projected,   5.61 times
      matrix product                  5.0 s measured,      0.2 s projected,  24.40 times
      batching                      339.1 s measured,     31.9 s projected,  10.63 times
      opening of the request        317.6 s measured,    207.5 s projected,   1.53 times
      opening of R                   14.1 s measured,     27.5 s projected,   0.51 times
      in all                       2099.4 s measured,   1336.7 s projected,   1.57 times
   the plan's arguments at 2^25: 105 (projected, section 3's lookups in boxes); the statement's: 180 (derived, each lookup over its domain's padded side)
   the lookup phases (the trees' leaves, lookup arguments) took 255.7 s of the proof's 1639.9 s (16%); if their time is in proportion to the leaves (an assumption: each argument is padded to a power of two), leaves laid box by box, as section 3 counts the lookups, would take 98.1 s less, 6% of the proof (derived)
== 6. the full request's verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)
   one tree an argument (Q35), a domain whose lookups are more than a piece cut across arguments, a piece of 2^25, 180 arguments: read 4,257; claim 61,244,369; lookup arguments 84,967,628; zero-checks 75,835,983; products 12,253,018; batching 66,019,354; opening of the request 23,869,719; opening of R 13,303,704
      in all 337,498,032 PGU reported, 350,087,451 cycles, 372,247 calls of Poseidon2; with the input rows SP1's report leaves out (9,643,002 bytes at 1.387 PGU a byte, derived): 350,877,066 PGU = 3.51 x 10^8, 1.17 of D-024's line (3.00 x 10^8 PGU), in this form and at this piece; the claim's stage, which builds GPT-2's statement, 17% of it
      the plan's projection at 2^25: 176,226,134 PGU = 1.76 x 10^8, the proof 8.58 MB (projected); measured 1.99 times it, the proof 1.12 times
      SP1's own part at M12's rate (projected, a time of M12's third machine): 41.98 s
   the zero-checks (Q36), with the 105 sumchecks of cut domains in the same stage: 75,835,983 PGU measured, 21.6% of the guest's gas; section 4's price at 2^25, 6,733 rounds of degree 6 at M15's unit after Q35 (model/stage4_b.py): 17,359,276 PGU (derived); measured over price 4.37, where M17 measured 3.55 for one block at 16 positions and 3.15 for one block at 128 positions
   public values: the claim's 4162 bytes as this script encodes SPEC-0001's section 10 again from the request file and R, then C and the nine sizes (4266 bytes)
== 7. M18's request at a piece of 2^22, which cuts the logits across arguments (measured)
   27 arguments, 2 sumchecks of cut domains; the request 49.50 s; the proof 5,252,896 bytes, accepted natively and by the guest: 181,417,583 PGU reported, 188,706,001 PGU with the input rows
== 8. the tamper cases (measured: natively and in the guest, on M18's request at a piece of 2^22)
   47 of 47 refused, each with exit code 1, no public values, and its message and file word for word
    1 version: the proof's version is 4, M18's: model/src/verify.rs:433:5, "proof reader: the proof's version is not 5"
    2 sizes: log2 of the exceptions' rows is 21: model/src/verify.rs:436:5, "proof reader: the proof's sizes are out of range"
    3 piece: the piece is 2^29: model/src/verify.rs:437:5, "proof reader: the piece is above 2^28 or below a lookup's leaves"
    4 small piece: the piece is 2^1, below a lookup's leaves: model/src/verify.rs:240:42, "proof reader: the piece is above 2^28 or below a lookup's leaves"
    5 queries: 202 queries: model/src/verify.rs:438:5, "proof reader: the proof does not have the parameters' number of queries"
    6 denominator: the first lookup argument's root: its denominator 0: model/src/verify.rs:111:5, 'lookup argument: a denominator is zero'
    7 root: the first lookup argument's root: its numerator + 1: model/src/verify.rs:125:9, 'lookup argument: a layer does not match its claim'
    8 gkr round: a round of the first lookup argument's second layer + 1: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
    9 gkr layer: the values of the first lookup argument's third layer + 1: model/src/verify.rs:125:9, 'lookup argument: a layer does not match its claim'
   10 leaf: a lookup's value at its argument's point + 1: model/src/verify.rs:275:9, 'lookup argument: a leaf does not match the values given at the point'
   11 side: the count of the table of ranges at the sides' point + 1: model/src/verify.rs:275:9, 'lookup argument: a leaf does not match the values given at the point'
   12 zero round: a round of the logits' zero-check + 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   13 zero: an input of the logits at the zero-check's point + 1: model/src/verify.rs:341:13, 'zero-check: the relations do not hold at the point'
   14 cut round: a round of a cut domain's sumcheck at a further argument's point (logits) + 1: verify/src/sumcheck.rs:86:5, 'lookups of a cut domain: a round does not sum to its claim'
   15 cut: the value a range lookup of a cut domain reads at a further argument's point (logits) + 1: model/src/verify.rs:341:13, 'lookups of a cut domain: the leaves do not hold at the point'
   16 product round: a round of the head's product + 1: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   17 product: an operand of the head's product at its point + 1: model/src/verify.rs:372:9, 'matrix product: the last round is not the product of the operands'
   18 batch round: a round of the request's batching + 1: verify/src/sumcheck.rs:86:5, 'batching of the request: a round does not sum to its claim'
   19 row: a row of the request's first query + 1: verify/src/verifier.rs:272:9, "opening of the request: a row's path does not lead to the root"
   20 R's path: a digest of the path of R's first query + 1: verify/src/verifier.rs:272:9, "opening of R: a row's path does not lead to the root"
   21 after: a word after the proof: verify/src/reader.rs:77:9, 'proof reader: bytes after the proof'
   22 early: the proof's last word removed: verify/src/reader.rs:35:9, 'proof reader: the proof ends early'
   23 wrong R: the claim's R with one bit changed: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
   24 claim's version: the claim's version is 2, the recorded programs' claim's: model/src/verify.rs:429:63, 'the claim: the version is not 3'
   25 mode: the claim's mode is 1, the recorded programs' checked mode: model/src/verify.rs:429:63, "the claim: the mode is not build B's"
   26 trailing: a byte after the claim's last reply token: model/src/verify.rs:429:63, 'the claim: bytes follow the last reply token'
   27 semantics: the semantics identifier intgpt2-v2: model/src/verify.rs:440:74, 'the claim: the semantics identifier is not intgpt2-v1'
   28 two requests: the request twice in one claim: model/src/verify.rs:440:74, 'the claim: this build proves one request'
   29 shape: the prompt's first token removed: model/src/verify.rs:440:74, "the claim: the prompt and the reply are not of this build's sizes"
   30 token: the prompt's first token is the vocabulary's size: model/src/verify.rs:440:74, "the claim: a token is not below the vocabulary's size"
   31 reply in the claim: the claim's last reply token + 1, the proof made for the reply of the model: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
   32 embedding: the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   33 token's multiplier: the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   34 weight: the attention weight of position 0 in row 31 of head 0 of block 0 + 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   35 later: an attention weight of 1 from row 0 to position 1 of head 0 of block 0: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   36 residual: the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   37 product output: the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   38 LayerNorm: the first LayerNorm's output of block 0 + 1 at index 0: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   39 shift: the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it: model/src/verify.rs:253:5, 'lookup argument: the lookups and the tables do not balance'
   40 GELU's lookup: GELU's value + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table: model/src/verify.rs:253:5, 'lookup argument: the lookups and the tables do not balance'
   41 range: a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more: model/src/verify.rs:253:5, 'lookup argument: the lookups and the tables do not balance'
   42 last block: the residual after block 11's MLP + 1 at its first element: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   43 logit: the logit of token 0 before the first reply token + 1, its difference to the largest following it: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   44 reply: the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row: model/src/verify.rs:253:5, 'lookup argument: the lookups and the tables do not balance'
   45 GELU: GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R: verify/src/verifier.rs:272:9, "opening of R: a row's path does not lead to the root"
   46 exception: the first exception's value + 1 in the table of exceptions: model/src/verify.rs:253:5, 'lookup argument: the lookups and the tables do not balance'
   47 count: the count of row 1 of the table of ranges + 1: model/src/verify.rs:253:5, 'lookup argument: the lookups and the tables do not balance'
   A refused case shows that this change was refused, and nothing about changes that were not tried

wall time of this script: 3284 s
```

## The two recorded programs, after the exit test

Run on the same machine after the transcript, at the same commit, to show that neither recorded program changed
(`CLAUDE.md`, "The two guest programs"). `git diff origin/main` (at `6014c47`) over `crates/guest`,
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
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.53s
test the_guest_reaches_its_crates_through_links_inside_its_workspace ... ok
test the_guest_workspace_repeats_the_package_keys_of_the_top_level_workspace ... ok
test the_guest_program_names_its_sources_the_fixed_way ... ok
test the_program_line_names_the_program_this_crate_runs ... ok
test the_guest_program_holds_no_path_of_this_machine ... ok
test the_program_file_of_the_verifier_is_what_this_build_gives ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.81s
```
