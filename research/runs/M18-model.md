# Record of milestone M18: a whole request of GPT-2 124M with build B

**State, 8 Dec 2026: done, on the development machine.** Milestone M18 is the second of roadmap item 14, GPT-2 124M's
full request with build B ([`../../plan/ROADMAP.md`](../../plan/ROADMAP.md); the plan is section 12 of
[`../../docs/07-stage4-build-b.md`](../../docs/07-stage4-build-b.md)). It proves GPT-2 124M's request
`tests/requests/gpt2-16x16.txt`, a prompt of 16 tokens and the integer model's greedy reply of 16, with every
operation of `SPEC-0003` from the embedding to the arg-max, on the laptop's CPU, and verifies the proof natively and
in SP1's executor. Its exit test, as the plan set it: items 1, 2 and 4 of the exit test of items 14 and 15 (the
reply, the claim, the tamper cases), verified natively and in SP1's executor. It also proves the control of item 5
and reads the machine's swap-outs of item 6, as M19 will for the full request.

Nothing was rented and nothing was proved with SP1: 0 GPU-hours. SP1 is still the pinned crates `=6.10.0`. The whole
request's verifier runs in a guest program of its own (`crates/tensor-model-guest`) with its own key: a test
program, never a recorded one. Neither recorded program nor its key changed, the slice's and the block's guest
programs are still those of [`M15-q35-rerun.md`](M15-q35-rerun.md) and [`M17-block.md`](M17-block.md) (the
transcript, and the last section), and nothing under `crates/claim` changed for build B's claim. Only GPT-2 124M, as
the maintainer decided on 8 Dec 2026.

No security claim is made for anything in this record. Nothing here says that the tensor proof, a digest or a check
is sound or secure, and no parameter is claimed to give any level of security. A refused tamper case shows that this
change was refused, and nothing about changes that were not tried. The CPU prover's times predict no GPU.

Every number below is graded:
- **measured**, with its command in the transcript or in the sections after it;
- **derived** by `model/m18_model.py` from the RESULT lines of this record, with the control's earlier time from
  M15's record after Q35 and the rate of the input rows from `model/m14_verifier.py`; or counted by `tensor
  model-sizes` from the statement as built, without a witness;
- **projected**: SP1's own part at M12's rate, and anything said of the full request.

## What was built

| Part | Where | What it is |
|---|---|---|
| The model as data | `crates/tensor/model` (`tensor-model`): `gpt2.rs`, `circuit.rs`, `kinds.rs`, `pubs.rs` | GPT-2 from a weights file's nine sizes (`Sizes`) as 198 domains and 102 matrix products: the embedding's 2 domains, each block's 16 (M17's 18 but the block's input, which is the residual the embedding or the block before wrote, and the exceptions, which are one domain for the whole model), the head's 3 (the final LayerNorm's rows and elements, the logits with the arg-max) and the exceptions'. A block's relations are `tensor-full`'s, unchanged; the embedding's and the logits' are new (`kinds.rs`) |
| Boxes (Q32) | `crates/tensor/model/src/circuit.rs` | every side that is not a power of two (`n_embd` 768, `d_mlp` 3,072, the 12 heads, the vocabulary of 50,257, `EXP`'s 22,528 entries) cut into boxes by its binary digits, and the scores also by the squares of a grid of 4 by 4 under the diagonal. A committed column holds only its boxes, and a domain's zero-check is taken over its boxes |
| `R` of the whole file (Q29) | `crates/tensor/model/src/gpt2.rs`, `tensor model-root` | every array of the weights file in the file's order, each value once, cut into its boxes, after the header's 16 words: 124,663,300 elements, 2^27 with the padding. Its identifier (`Sizes::id`) names the commitment's parameters and this layout |
| The verifier | `crates/tensor/model/src/verify.rs` | in seven stages: the claim and the proof's header; the lookup arguments, the domains laid into arguments of at most 2^piece leaves from the piece the proof names, each argument one tree (Q35's form), their roots summed to zero; one zero-check a domain; one sumcheck a product; the batching; the openings of the request and of `R`. The field, the transcript, the sumcheck's rounds, the batching and the openings are the slice's (`tensor-verify`), unchanged. The proof's format has version 4 |
| Build B's claim | `crates/tensor/model/src/claim.rs` | `SPEC-0001`, section 10: version 3, build B's mode (2), `R`, then the fields of its section 9 for one request. `crates/claim` is not changed; a test holds these bytes to `crates/claim`'s, field by field, but for the version and the mode |
| The prover | `crates/tensor/model-prove` (`tensor-model-prove`) | the witness of the whole request computed with `crates/model`'s integer primitives, its residual stream after the embedding and after each block and its logits compared with `crates/model`'s forward pass at every position, and its arg-max with the request's reply (`witness.rs`); the commitments, the lookup arguments, the zero-checks, the products, the batching and the openings, holding no codeword between the commitment and the openings (`commit.rs`); the tamper cases (`tamper.rs`) |
| The guest | `crates/tensor-model-guest` | an SP1 program that reads the nine sizes, the claim and the proof, runs the verifier, and commits the claim's bytes, then `C`, then the nine sizes as its public values |
| The commands | `crates/tensor-host`: `tensor model-sizes`, `model-root`, `model-prove`, `model-program`, `model-guest`, `model-tamper` | as `crates/README.md` lists them |
| The exit test and its figures | `scripts/m18-exit-test.sh`, `model/m18_model.py`, `tests/stage4/test_m18_model.py` | the run of this record; the script reads its RESULT lines and refuses a record whose figures do not hold together |

Decisions made in the build, each with its reason in [`../log.md`](../log.md), 8 Dec 2026:

- **The statement is built from the weights file's nine sizes**, which the guest reads with the claim and commits
  after it; the tests run the same code on the synthetic models, whose sides are cut into boxes as GPT-2's are.
  Section 5 of the note has the identifier fixed by the program; here it is fixed by the program and the sizes the
  guest commits, which a reader of a GPT-2 124M proof checks to be GPT-2's.
- **The guest's public values are the claim, `C` and the nine sizes**, the claim first, byte for byte.
- **Two pieces, 2^24 and 2^26.** 2^26 is the laptop's piece in the plan (the note, section 12); at 16 + 16 tokens it
  makes two arguments, and 2^24 makes five. The tamper cases run at 2^24.
- **No codeword is held** between the commitments and the openings: each opening encodes its columns again.
- **The witness's tamper cases change values where the residual is not clamped**, so that each is refused by the
  check it aims at and not by the table of exceptions.

## What was found

**The exit test passed** (exit code 0, in 1,202 s; the transcript). At both pieces the witness's residual stream,
after the embedding and after each of the 12 blocks, and its logits are those `crates/model`'s forward pass gives at
every position (`outputs_equal_crates_model=yes`), and its reply, the arg-max at each position before a reply token,
is the request file's 16 tokens (`reply_equal_request=yes`). The proof is accepted natively, for the `R` that `tensor
model-root` computes from the weights file, and by the guest in SP1's executor at each of its eight stops with exit
code 0. The guest commits nothing before its last stage; then the claim's 194 bytes, `C` and the nine sizes, 298
bytes in all, which `model/m18_model.py` encodes again from the request file and `R` and finds equal byte for byte.
The machine swapped out no page during the control or either proof. The 45 tamper cases were refused, each natively
and in the guest, with exit code 1, no public values, and the file and message that its case expects.
`model/m18_model.py` refuses this record if any of that does not hold.

**The prover and the proof** (measured, one run each, on the laptop of the transcript; 14 threads):

| | Lookup arguments of at most 2^24 | Of at most 2^26 |
|---|---|---|
| The lookup arguments (derived, `tensor model-prove`) | 5: of 47, 47, 44, 44 and 16 domains, the last with the tables' rows | 2: of 191 domains, and of 7 with the tables' rows |
| The witness, then the proof | 1.65 s, then 45.80 s | 1.70 s, then 46.50 s |
| The request: the witness and the proof | 47.45 s | 48.20 s |
| The request over the control, M15's slice at 1,024 positions proved just before (21.055 s) | 2.25 (derived) | 2.29 (derived) |
| `R` of the whole file, committed once a model, apart | 15.61 s | 15.43 s |
| Its largest phases | the opening of `R`, 13.62 s; the commitment of the request, 10.89 s; the opening of the request, 9.25 s | the opening of `R`, 13.68 s; the commitment of the request, 10.68 s; the opening of the request, 9.26 s |
| Peak memory, resident; footprint | 7.96 GB; 6.20 GB | 8.21 GB; 8.05 GB |
| The machine's swap-outs over the run | none | none |
| The proof | 4,921,728 bytes | 4,867,296 bytes |
| Verified natively | 0.123 s | 0.121 s |

At both pieces the request committed is 61,746,462 elements (2^26 with the padding, 4 columns of 2^24), the lookup
arguments have 80,024,353 leaves in all, and `R` is 124,663,300 elements (2^27, 8 columns). The request needed 138
exceptions (2^8 rows), and used 131,071 rows of the table of ranges, 8,234 of `GELU`, 40 of the small table and
12,246 of `EXP`. `C`, the request's root, is the same at both pieces: the piece changes the lookup arguments only.

**The control.** M15's slice at 1,024 positions, proved again just before the request on the same laptop, took
21.055 s, 1.02 times its time in [`M15-q35-rerun.md`](M15-q35-rerun.md), 20.703 s (derived): the same slice (its
SHA-256), on the same laptop, on the same day. The request's times stand beside it, measured in the same run. The
CPU prover's times predict no GPU, and nothing here sets them beside another system.

**The guest** (measured: SP1 6.10.0's executor with gas estimation on), stage by stage, in PGU:

| Stage | A piece of 2^24, 5 arguments | A piece of 2^26, 2 arguments |
|---|---|---|
| Reading the input | 4,257 | 4,257 |
| The claim: reading it and building GPT-2's statement from the sizes | 48,318,533 | 48,318,533 |
| The lookup arguments | 6,599,706 | 5,481,097 |
| The zero-checks | 47,287,288 | 47,208,946 |
| The products | 3,492,528 | 3,492,528 |
| The batching | 41,116,472 | 41,115,614 |
| The opening of the request | 12,799,845 | 12,799,292 |
| The opening of `R` | 13,259,655 | 13,260,422 |
| In all, as SP1 reports it | 172,878,284 | 171,680,689 |
| With the input rows SP1's report leaves out (derived, 1.387 PGU a byte of the proof, the claim and the sizes) | 1.80 x 10^8 | 1.78 x 10^8 |

The lookups are checked in one tree an argument, the form the slice's verifier runs since Q35; the gas depends on that
form and on the piece. For this request of 16 + 16 tokens it is 0.60 and 0.59 of D-024's line of 3 x 10^8 PGU
(derived), in that form and at those pieces. That is not a full request's gas: M19 measures one, and section 12 of the
note projects it.

The stage "claim" is 27 % of the gas at both pieces (derived). It is the building of GPT-2's statement in the guest:
198 domains, 102 products, 4,740 columns of the request and 276 of `R`, 8,312 segments, and the statement's own check
(`Circuit::check`). Natively the building takes 2.1 to 2.5 ms, and the check, timed again alone, 0.60 to 0.65 ms
(measured, three runs, the section after the transcript). The check stays (the log says why); building one block's
domains once for the twelve is left to M19.

SP1's own part, its smallest compressed proof plus the guest's gas at M12's rate, would be 22.28 s and 22.14 s on
M12's third machine (projected: `model/m18_model.py`, from M12's rate; a time of another machine, which nothing here
sets beside a time of the laptop).

**GPT-2 124M laid out** at each number of positions, half of them the reply, one row of exceptions (derived by
`tensor model-sizes`, from the statement as built, without a witness; the transcript):

| Positions | Leaves of the lookups | The largest domain's | Arguments at 2^24, 2^26, 2^28 | The request, elements (columns of 2^24) |
|---|---|---|---|---|
| 32 (this request) | 80,023,333 | 10,485,760 | 5, 2, 1 | 61,745,187 (4) |
| 128 | 353,122,885 | 41,943,040 | none, 6, 2 | 265,234,227 (16) |
| 512 | 1,940,973,253 | 167,772,160 | none, none, 8 | 1,361,199,987 (82) |
| 1,024 (the full request) | 5,291,232,453 | 335,544,320 | none at any piece | 3,524,378,227 (211) |

`R` is 124,663,300 elements at every size. "None" means that a domain has more leaves than the piece holds: the
arguments take each domain whole. A lookup's leaves are every index of its domain's padded side, inside its boxes or
not (outside, the leaf is (0, 1)). At 512 + 512 tokens the largest domain is the logits', 2^25 indices of 10 lookups
each, 335,544,320 leaves, more than 2^28; each block's scores have 234,881,024 (the section after the transcript).
Section 3 of the note counts 3,262,477,312 lookups for that request, and section 2 3,506,852,864 cells in 210 columns.
So M19 lays a lookup's leaves box by box, as section 3 counts them, or cuts a domain across arguments, and derives the
plan's arguments and gas again from the statement it proves (the note, section 12, "Lookups and boxes, as M18 built
them").

**The tamper cases** (measured: natively and in SP1's executor, at a piece of 2^24; step 4 of the transcript). Each was
refused with exit code 1, no public values, and the message and file its case expects. The first 29 change the proof
or the claim; the other 16 change the witness, or the values of `R` or the tables that the prover holds, and the
prover, its own checks off, makes a proof of it, with the counts of the tables' rows rebuilt to follow the change
(but in cases 43 to 45), so that the change is the only thing wrong. For those, the column "the prover's check" is
what the prover's own check of the witness found when it rebuilt the counts, which shows that the change was made: it
takes each domain's relations and lookups, not the matrix products, and keeps at most eight findings. Cases 43 to 45
do not run it.

| Case | The change | Refused by | The prover's check |
|---|---|---|---|
| 1 version | the proof's version is 3 | `proof reader: the proof's version is not 4` |  |
| 2 sizes | log2 of the exceptions' rows is 21 | `proof reader: the proof's sizes are out of range` |  |
| 3 piece | the piece is 2^29 | `proof reader: the piece is above 2^28 or below a domain's lookups` |  |
| 4 small piece | the piece is 2^1, below a domain's lookups | `proof reader: the piece is above 2^28 or below a domain's lookups` |  |
| 5 queries | 202 queries | `proof reader: the proof does not have the parameters' number of queries` |  |
| 6 denominator | the first lookup argument's root: its denominator 0 | `lookup argument: a denominator is zero` |  |
| 7 root | the first lookup argument's root: its numerator + 1 | `lookup argument: a layer does not match its claim` |  |
| 8 gkr round | a round of the first lookup argument's second layer + 1 | `lookup argument: a round does not sum to its claim` |  |
| 9 gkr layer | the values of the first lookup argument's third layer + 1 | `lookup argument: a layer does not match its claim` |  |
| 10 leaf | a lookup's value at its argument's point + 1 | `lookup argument: a leaf does not match the values given at the point` |  |
| 11 side | the count of the table of ranges at the sides' point + 1 | `lookup argument: a leaf does not match the values given at the point` |  |
| 12 zero round | a round of the logits' zero-check + 1 | `zero-check: a round does not sum to its claim` |  |
| 13 zero | an input of the logits at the zero-check's point + 1 | `zero-check: the relations do not hold at the point` |  |
| 14 product round | a round of the head's product + 1 | `matrix product: a round does not sum to its claim` |  |
| 15 product | an operand of the head's product at its point + 1 | `matrix product: the last round is not the product of the operands` |  |
| 16 batch round | a round of the request's batching + 1 | `batching of the request: a round does not sum to its claim` |  |
| 17 row | a row of the request's first query + 1 | `opening of the request: a row's path does not lead to the root` |  |
| 18 R's path | a digest of the path of `R`'s first query + 1 | `opening of R: a row's path does not lead to the root` |  |
| 19 after | a word after the proof | `proof reader: bytes after the proof` |  |
| 20 early | the proof's last word removed | `proof reader: the proof ends early` |  |
| 21 wrong R | the claim's `R` with one bit changed | `lookup argument: a round does not sum to its claim` |  |
| 22 claim's version | the claim's version is 2, the recorded programs' claim's | `the claim: the version is not 3` |  |
| 23 mode | the claim's mode is 1, the recorded programs' checked mode | `the claim: the mode is not build B's` |  |
| 24 trailing | a byte after the claim's last reply token | `the claim: bytes follow the last reply token` |  |
| 25 semantics | the semantics identifier intgpt2-v2 | `the claim: the semantics identifier is not intgpt2-v1` |  |
| 26 two requests | the request twice in one claim | `the claim: this build proves one request` |  |
| 27 shape | the prompt's first token removed | `the claim: the prompt and the reply are not of this build's sizes` |  |
| 28 token | the prompt's first token is the vocabulary's size | `the claim: a token is not below the vocabulary's size` |  |
| 29 reply in the claim | the claim's last reply token + 1, the proof made for the reply of the model | `lookup argument: a round does not sum to its claim` |  |
| 30 embedding | the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped | `zero-check: a round does not sum to its claim` | relations of `embed`, `ln1 rows`, `ln1` and `r1` at index 0 |
| 31 token's multiplier | the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it | `matrix product: a round does not sum to its claim` | none: the relations hold, the rounding's cells following the change, and the check does not take the products |
| 32 weight | the attention weight of position 0 in row 31 of head 0 of block 0 + 1 | `zero-check: a round does not sum to its claim` | a relation of `scores` |
| 33 later | an attention weight of 1 from row 0 to position 1 of head 0 of block 0 | `zero-check: a round does not sum to its claim` | a relation of `scores` |
| 34 residual | the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped | `zero-check: a round does not sum to its claim` | relations of `r1`, `ln2 rows`, `ln2` and `r2` at index 0 |
| 35 product output | the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it | `matrix product: a round does not sum to its claim` | none: the relations hold, the rounding's cells following the change, and the check does not take the products |
| 36 LayerNorm | the first LayerNorm's output of block 0 + 1 at index 0 | `zero-check: a round does not sum to its claim` | a relation of `ln1` |
| 37 shift | the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it | `lookup argument: the lookups and the tables do not balance` | relations of `ln1 rows` and `ln1`; values of `ln1` not below 2^9 |
| 38 GELU's lookup | `GELU`'s value + 1 at index 0 of block 0's MLP, where it is looked up in `GELU`'s table | `lookup argument: the lookups and the tables do not balance` | a relation of `mlp`; a pair that is not a row of `GELU` |
| 39 range | a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more | `lookup argument: the lookups and the tables do not balance` | only the cell: 73410 is not below 2^16 |
| 40 last block | the residual after block 11's MLP + 1 at its first element | `zero-check: a round does not sum to its claim` | a relation of `r2` |
| 41 logit | the logit of token 0 before the first reply token + 1, its difference to the largest following it | `zero-check: a round does not sum to its claim` | a relation of `logits` |
| 42 reply | the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row | `lookup argument: the lookups and the tables do not balance` | the arg-max's cells of `logits` at the last reply token's position, not below 2^16 (the first eight it reports) |
| 43 GELU | `GELU`'s entry 0, which no lookup uses, + 1 in the prover's values of `R`, not in `R` itself | `opening of R: a row's path does not lead to the root` | not run |
| 44 exception | the first exception's value + 1 in the table of exceptions | `lookup argument: the lookups and the tables do not balance` | not run |
| 45 count | the count of row 1 of the table of ranges + 1 | `lookup argument: the lookups and the tables do not balance` | not run |

Cases 37, 38, 39, 42, 44 and 45 are refused at the lookup arguments' balance, which does not say which lookup or
table is wrong: a change to a witness that a lookup catches shows first there, as the lookup arguments are checked
before the zero-checks. Cases 21 and 29 change only the claim: the transcript takes the claim's `R` and tokens before
any challenge, so the challenges are not the prover's, and the proof made for the true claim is refused at a round of
the first lookup argument. Cases 30 and 34 change a residual where the next residual is not clamped: where it is, the
change also changes an exception, and the table of exceptions refuses it first. Gadgets with no case of their own
here, and nothing here says how a change to them would be refused: the final LayerNorm, the logits' clamp to 32 bits,
`EXP`'s lookup, the reciprocal of a row's sum, the second LayerNorm, the biases and clamps, and products 2 to 6 of a
block.

## What was not measured, and what is left open

- **No SP1 proof, no card, no full request.** The guest ran in SP1's executor only. The full request of 512 + 512
  tokens is M19 (the laptop), M20 (one L40S) and M21 (one H200).
- **One request of 16 + 16 tokens.** The statement is laid out at 2 to 1,024 positions without a witness (the
  transcript's `tensor model-sizes`), but only 32 positions were proved.
- **The leaves outside the boxes.** A lookup's leaves cover its domain's padded side. At 512 + 512 tokens that is more
  leaves than section 3 of the note counts lookups, and the logits' domain is over the 2^28 an argument takes. M19
  decides between laying the leaves box by box and cutting a domain across arguments; the plan's arguments and gas for
  the full request are derived again then.
- **The prover's memory.** It holds every committed column of the request at once, but no codeword; the full request
  needs the prover of M19, which holds only what each phase needs.
- **The tamper cases** cover the changes listed, and say nothing about the others.
- **No security claim**, as above.

## How to read it

- **Commands and output.** Lines starting with `$` are commands, typed at the root of the repository, or the command
  `tensor` of `crates/tensor-host/target/release`. What follows is their output, scrubbed of the laptop's paths
  (`scrub` in `scripts/env.sh`).
- **RESULT lines.** `model/m18_model.py` reads them, and refuses a record whose figures do not hold together:
  `tests/stage4/test_m18_model.py` changes copies of this record and checks that each change is refused.
- **The transcript's last step** is the output of `model/m18_model.py` on this run.
- **The commit.** The run was made at commit `6e53dfc`, with the crates, the script and the exit test as committed
  (the transcript's `git status`). The guest programs were built from that commit's code during the run (the build
  names the builds of 8 Dec 2026, 09:15:01 and 09:15:02, in the machine's time zone), and `tensor program`, `tensor
  block-program` and `tensor model-program` print their SHA-256 and keys. After the run, two files of the run changed,
  with the documents: `crates/tensor/model/examples/statement.rs`, a measurement aid that no guest includes, which
  gained the list of the largest domains in the section after the transcript; and the header comment of
  `scripts/m18-exit-test.sh` (its figures of run time and memory).

## Transcript

The whole output of `scripts/m18-exit-test.sh`, run once on the development machine in 1,202 s; it ended with exit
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
6e53dfc
$ git status --porcelain -- crates/tensor crates/tensor-guest crates/tensor-full-guest crates/tensor-model-guest crates/tensor-host model/m18_model.py scripts/m18-exit-test.sh
(no line: these files are those of the commit)
$ sha256sum out/gpt2-int.bin tests/requests/gpt2-16x16.txt
9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a  out/gpt2-int.bin
a278b7e68f4a417b5170f6ed1cb6a6d221539ae48bf417031c10d23b1cbd671c  tests/requests/gpt2-16x16.txt

## Build crates/tensor: the slice's, the block's and the whole model's prover and verifier, no SP1
$ (cd crates/tensor && cargo build --release --locked)
    Finished `release` profile [optimized] target(s) in 2.57s

## Tests of crates/tensor: the slice's; the block's; the whole model's on synth-a and synth-b, its witness equal to crates/model's, verified, a changed word at each place refused, and the tamper cases refused natively
$ (cd crates/tensor && cargo test --release --locked)
test small::tests::a_shift_row_rebuilds_the_value_and_its_quotient ... ok
test circuit::tests::a_public_value_is_its_own_extension ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_constants_are_crates_models ... ok
test a_changed_word_is_refused ... ok
test a_block_of_synth_b_with_padding_verifies ... ok
test a_block_of_synth_a_verifies ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.04s
test every_case_is_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.14s
test circuit::tests::sides_are_cut_by_their_binary_digits ... ok
test circuit::tests::a_column_is_the_sum_of_its_boxes ... ok
test circuit::tests::a_column_finds_its_places_in_its_boxes ... ok
test claim::tests::a_claim_reads_back ... ok
test circuit::tests::the_squares_cover_the_lower_triangle_once ... ok
test gpt2::tests::gpt2s_identifier ... ok
test pubs::tests::each_value_is_its_own_extension ... ok
test gpt2::tests::an_indicator_whose_factors_share_a_variable_is_refused - should panic ... ok
test gpt2::tests::r_holds_every_value_of_the_file_once ... ok
test gpt2::tests::the_whole_model_holds_together ... ok
test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
test commit::tests::the_batching_writes_what_the_first_slices_writes ... ok
test commit::tests::the_opening_writes_what_the_first_slices_writes ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test gpt2_16x16_with_the_stand_in ... ignored
test the_claim_is_crates_claims_but_for_the_version_and_the_mode ... ok
test a_reply_that_is_not_the_models_is_refused_by_the_witness ... ok
test one_argument_and_the_largest_piece_verify_too ... ok
test a_changed_word_at_each_place_is_refused ... ok
test a_whole_request_of_each_synthetic_model_verifies ... ok
test every_tamper_case_is_refused_for_its_reason ... ok
test result: ok. 6 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 8.67s
test poly::tests::the_table_and_the_folds_agree_with_the_definition ... ok
test ntt::tests::the_codeword_holds_the_multilinear_polynomial ... ok
test slice::tests::a_slice_file_reads_back_as_written ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test every_check_of_the_verifier_fires_and_no_moved_word_is_accepted ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 28.05s
test an_honest_proof_is_accepted_and_changes_to_it_are_refused ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 3.41s
test field::tests::extension_product_is_the_schoolbook_one ... ok
test field::tests::signed_integers ... ok
test field::tests::inverses ... ok
test sponge::tests::a_second_challenge_permutes_again ... ok
test field::tests::two_to_the_128_modulo_g ... ok
test field::tests::seven_is_not_a_square_and_the_roots_have_their_order ... ok
test layout::tests::segments_are_aligned_and_the_sizes_are_the_slices ... ok
test sponge::tests::a_path_leads_to_its_root ... ok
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
warning: tensor-host@0.1.0: tensor-guest built at 2026-12-08 09:15:01
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-full-guest built at 2026-12-08 09:15:01
warning: tensor-host@0.1.0: rustc +succinct --version: "rustc 1.96.0-dev\n"
warning: tensor-host@0.1.0: tensor-model-guest built at 2026-12-08 09:15:02
    Finished `release` profile [optimized] target(s) in 14.01s
warning: the following packages contain code that will be rejected by a future version of Rust: proc-macro-error2 v2.0.1

## Tests of crates/tensor-host: the slice's guest (M15); the block's guest (M17); the whole model's guest on synth-b, accepted, and each tamper case refused in it for its reason
$ (cd crates/tensor-host && cargo test --release --locked)
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
test the_block_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 5.75s
test the_units_run_and_agree_with_the_native_computation ... ok
test the_guest_accepts_a_proof_and_refuses_changed_ones ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 7.14s
test the_request_is_accepted_and_each_case_refused_for_its_reason ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 25.17s
test every_tamper_case_is_refused_for_its_reason_natively_and_in_the_guest ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 41.66s
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

## The guest programs: the slice's, as M15's record after Q35 has it; the block's, as M17's record has it; and the whole model's, a program of its own with its own key
$ <repo>/crates/tensor-host/target/release/tensor program
RESULT program bytes=248312 sha256=be8ee448c81191fd5aa838c9f7e93bd437170a27dec9bbc7c50f0e31ddb270c7 vkey=0x00df5a72daa5c82e02ba366faa379591d33eefaad04959dceb44501fe9ce45a1
$ <repo>/crates/tensor-host/target/release/tensor block-program
RESULT block_program bytes=660064 sha256=a7a751ce2797a002067d5fb9730ade3da530921dbcba0fb263b6fa68218b14a5 vkey=0x00a1f2b56f5ba46f69bf0eece5cc6f1ef2cb3876c90735ec6735b4bb9eb17da9
$ <repo>/crates/tensor-host/target/release/tensor model-program
RESULT model_program bytes=826776 sha256=881de62db9d9745133e214902b21cee431562c829d120dd85df0a44a923e8e37 vkey=0x004c8766604fd5aa573df91e965e1fbea6bbfa1d55b9f1d0c77ce88749a4502a

## GPT-2 124M laid out at each number of positions, half of them the reply, without a witness
$ <repo>/crates/tensor-host/target/release/tensor model-sizes
RESULT model_layout T=2 domains=198 products=102 leaves=4840363 largest_domain_leaves=655360 arguments_24=1 arguments_26=1 arguments_28=1 request_used=3939486 request_log_n=22 request_columns=1 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=4 domains=198 products=102 leaves=9702033 largest_domain_leaves=1310720 arguments_24=1 arguments_26=1 arguments_28=1 request_used=7706377 request_log_n=23 request_columns=1 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=8 domains=198 products=102 leaves=19489885 largest_domain_leaves=2621440 arguments_24=2 arguments_26=1 arguments_28=1 request_used=15279327 request_log_n=24 request_columns=1 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=16 domains=198 products=102 leaves=39323637 largest_domain_leaves=5242880 arguments_24=3 arguments_26=1 arguments_28=1 request_used=30572107 request_log_n=25 request_columns=2 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=32 domains=198 products=102 leaves=80023333 largest_domain_leaves=10485760 arguments_24=5 arguments_26=2 arguments_28=1 request_used=61745187 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=64 domains=198 products=102 leaves=165551493 largest_domain_leaves=20971520 arguments_24=none arguments_26=3 arguments_28=1 request_used=126441427 request_log_n=27 request_columns=8 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=128 domains=198 products=102 leaves=353122885 largest_domain_leaves=41943040 arguments_24=none arguments_26=6 arguments_28=2 request_used=265234227 request_log_n=28 request_columns=16 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=256 domains=198 products=102 leaves=794325957 largest_domain_leaves=83886080 arguments_24=none arguments_26=none arguments_28=3 request_used=580421107 request_log_n=30 request_columns=35 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=512 domains=198 products=102 leaves=1940973253 largest_domain_leaves=167772160 arguments_24=none arguments_26=none arguments_28=8 request_used=1361199987 request_log_n=31 request_columns=82 r_used=124663300 r_log_n=27 r_columns=8
RESULT model_layout T=1024 domains=198 products=102 leaves=5291232453 largest_domain_leaves=335544320 arguments_24=none arguments_26=none arguments_28=none request_used=3524378227 request_log_n=32 request_columns=211 r_used=124663300 r_log_n=27 r_columns=8

## R of the whole weights file: the file checked by crates/model, every array laid out, committed
$ <repo>/crates/tensor-host/target/release/tensor model-root out/gpt2-int.bin
RESULT model_root R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 sha256=9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a file_bytes=128057104 elements=134217728 log_n=27 columns=8 values_s=0.241 commit_s=15.675 peak_rss_MB=5877.3 sizes=12,768,12,6,3072,50257,1024,22528,14
       16.19 real       131.41 user        57.45 sys
          5877268480  maximum resident set size
                   0  swaps
          5275374152  peak memory footprint

## Step 1, the control: M15's slice at 1,024 positions, its data and its proof
$ <repo>/crates/tensor-host/target/release/tensor data out/gpt2-int.bin tests/prompts/long.tokens.txt long1024 10 out/m18/slice-1024.bin
RESULT data T=1024 sequence=long1024 FC_K=45 shifts=6..8 slice_sha256=fa1233dbb520dfcb0eb9da4e2b5630a45c87c6faff08d322a95e65019a02a2e2 u_checked=yes
RESULT swapouts run=control when=before pages=814057
$ <repo>/crates/tensor-host/target/release/tensor prove out/m18/slice-1024.bin out/m18/slice-proof-1024.bin
RESULT phase T=1024 phase="commitment of the request" seconds=10.831
RESULT phase T=1024 phase="lookup argument" seconds=3.226
RESULT phase T=1024 phase="zero-check" seconds=1.015
RESULT phase T=1024 phase="matrix product" seconds=0.007
RESULT phase T=1024 phase="batching" seconds=0.431
RESULT phase T=1024 phase="opening of the request" seconds=3.438
RESULT phase T=1024 phase="opening of R" seconds=1.737
RESULT prove T=1024 threads=14 commit_R_s=3.734 witness_s=0.288 proof_s=20.766 request_s=21.055 verify_native_s=0.090 proof_bytes=4082824 peak_rss_MB=6788.0 peak_rss_after_R_MB=1394.0 log_e=0 u_equal=yes accepted=yes R=30eb141bac1b123b1b1349532f2e60605ea15212b1a32d6d945a9f7bcc18f27d C=3e47bc31c33ca36d7c123307de0ba2231525670830107463c907f24f68b69c01
RESULT values T=1024 flag_minus=0 flag_plus=0 branch_low=0 branch_table=3145727 branch_high=1
       24.95 real       243.64 user        43.15 sys
          6787956736  maximum resident set size
                   0  swaps
          9911083240  peak memory footprint
RESULT swapouts run=control when=after pages=814057

## Step 2 at a piece of 2^24: the witness from the integer model, R, the proof, the claim, the verifier natively
RESULT swapouts run=piece24 when=before pages=814057
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 24 out/m18/request-24.proof out/m18/request-24.claim
RESULT model_phase T=32 piece=24 phase="commitment of the request" seconds=10.893
RESULT model_phase T=32 piece=24 phase="the trees' leaves" seconds=1.168
RESULT model_phase T=32 piece=24 phase="lookup arguments" seconds=2.290
RESULT model_phase T=32 piece=24 phase="zero-checks" seconds=4.001
RESULT model_phase T=32 piece=24 phase="products" seconds=0.759
RESULT model_phase T=32 piece=24 phase="batching" seconds=3.807
RESULT model_phase T=32 piece=24 phase="opening of the request" seconds=9.251
RESULT model_phase T=32 piece=24 phase="opening of R" seconds=13.619
RESULT model_argument T=32 piece=24 index=0 domains=47 sides=no leaves_used=14606961 log_n=24
RESULT model_argument T=32 piece=24 index=1 domains=47 sides=no leaves_used=16638768 log_n=24
RESULT model_argument T=32 piece=24 index=2 domains=44 sides=no leaves_used=16637360 log_n=24
RESULT model_argument T=32 piece=24 index=3 domains=44 sides=no leaves_used=16731424 log_n=24
RESULT model_argument T=32 piece=24 index=4 domains=16 sides=yes leaves_used=15590448 log_n=24
RESULT model_prove T=32 P=16 R=16 piece=24 threads=14 R_values_s=0.231 witness_s=1.651 commit_R_s=15.612 proof_s=45.798 request_s=47.449 verify_native_s=0.123 proof_bytes=4921728 peak_rss_MB=7958.2 peak_rss_after_witness_MB=2906.4 peak_rss_after_R_MB=6816.2
RESULT model_sizes T=32 piece=24 domains=198 products=102 arguments=5 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=24 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       63.70 real       465.54 user       245.27 sys
          7958167552  maximum resident set size
                   0  swaps
          6197647528  peak memory footprint
RESULT swapouts run=piece24 when=after pages=814057

## Step 3 at a piece of 2^24: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m18/request-24.claim out/m18/request-24.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1394 gas=4257 gas_of_stage=4257 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=52312003 gas=48322790 gas_of_stage=48318533 poseidon2=13 sha_compress=8 public_values_bytes=0 wall_s=0.8
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=59374954 gas=54922496 gas_of_stage=6599706 poseidon2=8768 sha_compress=8 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=111052841 gas=102209784 gas_of_stage=47287288 poseidon2=30050 sha_compress=8 public_values_bytes=0 wall_s=1.7
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=114699096 gas=105702312 gas_of_stage=3492528 poseidon2=33779 sha_compress=8 public_values_bytes=0 wall_s=1.8
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=157790830 gas=146818784 gas_of_stage=41116472 poseidon2=33939 sha_compress=8 public_values_bytes=0 wall_s=2.4
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=168874160 gas=159618629 gas_of_stage=12799845 poseidon2=105313 sha_compress=414 public_values_bytes=0 wall_s=2.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=180229564 gas=172878284 gas_of_stage=13259655 poseidon2=176687 sha_compress=1230 public_values_bytes=298 wall_s=2.9
RESULT model_guest public_values_bytes=298 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000

## Step 2 at a piece of 2^26: the witness from the integer model, R, the proof, the claim, the verifier natively
RESULT swapouts run=piece26 when=before pages=814057
$ <repo>/crates/tensor-host/target/release/tensor model-prove out/gpt2-int.bin tests/requests/gpt2-16x16.txt 26 out/m18/request-26.proof out/m18/request-26.claim
RESULT model_phase T=32 piece=26 phase="commitment of the request" seconds=10.682
RESULT model_phase T=32 piece=26 phase="the trees' leaves" seconds=1.196
RESULT model_phase T=32 piece=26 phase="lookup arguments" seconds=2.836
RESULT model_phase T=32 piece=26 phase="zero-checks" seconds=4.072
RESULT model_phase T=32 piece=26 phase="products" seconds=0.933
RESULT model_phase T=32 piece=26 phase="batching" seconds=3.811
RESULT model_phase T=32 piece=26 phase="opening of the request" seconds=9.264
RESULT model_phase T=32 piece=26 phase="opening of R" seconds=13.678
RESULT model_argument T=32 piece=26 index=0 domains=191 sides=no leaves_used=66292737 log_n=26
RESULT model_argument T=32 piece=26 index=1 domains=7 sides=yes leaves_used=13912224 log_n=24
RESULT model_prove T=32 P=16 R=16 piece=26 threads=14 R_values_s=0.232 witness_s=1.700 commit_R_s=15.434 proof_s=46.500 request_s=48.201 verify_native_s=0.121 proof_bytes=4867296 peak_rss_MB=8211.1 peak_rss_after_witness_MB=3006.6 peak_rss_after_R_MB=7050.6
RESULT model_sizes T=32 piece=26 domains=198 products=102 arguments=2 leaves=80024353 request_used=61746462 request_log_n=26 request_columns=4 r_used=124663300 r_log_n=27 r_columns=8 log_e=8 exceptions=138 rows_used_range=131071 rows_used_gelu=8234 rows_used_small=40 rows_used_exp=12246
RESULT model_claim T=32 piece=26 accepted=yes reply_equal_request=yes reply_tokens=16 outputs_equal_crates_model=yes R=96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777 C=8972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc28 claim_bytes=194 claim_sha256=24dfb59b72882c975a0c6b4d3a699146e21cd02798fb1bd318be2c8794472314
       64.27 real       460.72 user       247.41 sys
          8211120128  maximum resident set size
                   0  swaps
          8054480264  peak memory footprint
RESULT swapouts run=piece26 when=after pages=814057

## Step 3 at a piece of 2^26: the verifier as SP1's guest, stage after stage, in SP1's executor with gas estimation on
$ <repo>/crates/tensor-host/target/release/tensor model-guest out/gpt2-int.bin out/m18/request-26.claim out/m18/request-26.proof
RESULT model_guest T=32 stop=0 stage="read" exit=0 cycles=1394 gas=4257 gas_of_stage=4257 poseidon2=0 sha_compress=1 public_values_bytes=0 wall_s=0.0
RESULT model_guest T=32 stop=1 stage="claim" exit=0 cycles=52312003 gas=48322790 gas_of_stage=48318533 poseidon2=13 sha_compress=8 public_values_bytes=0 wall_s=0.8
RESULT model_guest T=32 stop=2 stage="lookup arguments" exit=0 cycles=58074529 gas=53803887 gas_of_stage=5481097 poseidon2=6148 sha_compress=8 public_values_bytes=0 wall_s=0.9
RESULT model_guest T=32 stop=3 stage="zero-checks" exit=0 cycles=109752376 gas=101012833 gas_of_stage=47208946 poseidon2=27430 sha_compress=8 public_values_bytes=0 wall_s=1.7
RESULT model_guest T=32 stop=4 stage="products" exit=0 cycles=113398631 gas=104505361 gas_of_stage=3492528 poseidon2=31159 sha_compress=8 public_values_bytes=0 wall_s=1.7
RESULT model_guest T=32 stop=5 stage="batching" exit=0 cycles=156490347 gas=145620975 gas_of_stage=41115614 poseidon2=31319 sha_compress=8 public_values_bytes=0 wall_s=2.3
RESULT model_guest T=32 stop=6 stage="opening of the request" exit=0 cycles=167573335 gas=158420267 gas_of_stage=12799292 poseidon2=102693 sha_compress=414 public_values_bytes=0 wall_s=2.6
RESULT model_guest T=32 stop=7 stage="opening of R" exit=0 cycles=178929757 gas=171680689 gas_of_stage=13260422 poseidon2=174067 sha_compress=1230 public_values_bytes=298 wall_s=2.8
RESULT model_guest public_values_bytes=298 begin_with_claim=yes equal_claim_C_sizes=yes public_values=030000000200000096361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e6877770a000000696e74677074322d76310100000010000000d00100005267000054050000060100006e1b00007b010000a94400000b00000022010000bc9c00003c1800007b01000006010000831a00005f0100000101000010000000340600000b0000001a090000a81700000d000000c6000000c600000001000000280000004d040000f61e00000b0000003a0100004d040000f61e0000290200008972b75e16920f6ceff24c0895265a5149ab972dae2a300eb9ddcd222562dc280c0000000000000000030000000000000c000000000000000600000000000000000c00000000000051c4000000000000000400000000000000580000000000000e00000000000000

## Step 4: the tamper cases at a piece of 2^24, natively and in the guest
$ <repo>/crates/tensor-host/target/release/tensor model-tamper out/gpt2-int.bin tests/requests/gpt2-16x16.txt 24
RESULT model_tamper made=45 cases_s=747.3
RESULT model_tamper case=1 name="version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:394:5" message="proof reader: the proof's version is not 4" expected="proof reader: the proof's version is not 4" native="proof reader: the proof's version is not 4" gas=11866 witness="" change="the proof's version is 3"
RESULT model_tamper case=2 name="sizes" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:397:5" message="proof reader: the proof's sizes are out of range" expected="proof reader: the proof's sizes are out of range" native="proof reader: the proof's sizes are out of range" gas=11897 witness="" change="log2 of the exceptions' rows is 21"
RESULT model_tamper case=3 name="piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:398:5" message="proof reader: the piece is above 2^28 or below a domain's lookups" expected="proof reader: the piece is above 2^28 or below a domain's lookups" native="proof reader: the piece is above 2^28 or below a domain's lookups" gas=11980 witness="" change="the piece is 2^29"
RESULT model_tamper case=4 name="small piece" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:237:42" message="proof reader: the piece is above 2^28 or below a domain's lookups" expected="proof reader: the piece is above 2^28 or below a domain's lookups" native="proof reader: the piece is above 2^28 or below a domain's lookups" gas=44608036 witness="" change="the piece is 2^1, below a domain's lookups"
RESULT model_tamper case=5 name="queries" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:399:5" message="proof reader: the proof does not have the parameters' number of queries" expected="proof reader: the proof does not have the parameters' number of queries" native="proof reader: the proof does not have the parameters' number of queries" gas=12016 witness="" change="202 queries"
RESULT model_tamper case=6 name="denominator" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:108:5" message="lookup argument: a denominator is zero" expected="lookup argument: a denominator is zero" native="lookup argument: a denominator is zero" gas=45536982 witness="" change="the first lookup argument's root: its denominator 0"
RESULT model_tamper case=7 name="root" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:122:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=45538048 witness="" change="the first lookup argument's root: its numerator + 1"
RESULT model_tamper case=8 name="gkr round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=45539128 witness="" change="a round of the first lookup argument's second layer + 1"
RESULT model_tamper case=9 name="gkr layer" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:122:9" message="lookup argument: a layer does not match its claim" expected="lookup argument: a layer does not match its claim" native="lookup argument: a layer does not match its claim" gas=45545538 witness="" change="the values of the first lookup argument's third layer + 1"
RESULT model_tamper case=10 name="leaf" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:270:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=48675562 witness="" change="a lookup's value at its argument's point + 1"
RESULT model_tamper case=11 name="side" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:270:9" message="lookup argument: a leaf does not match the values given at the point" expected="lookup argument: a leaf does not match the values given at the point" native="lookup argument: a leaf does not match the values given at the point" gas=50135099 witness="" change="the count of the table of ranges at the sides' point + 1"
RESULT model_tamper case=12 name="zero round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=95089842 witness="" change="a round of the logits' zero-check + 1"
RESULT model_tamper case=13 name="zero" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:307:9" message="zero-check: the relations do not hold at the point" expected="zero-check: the relations do not hold at the point" native="zero-check: the relations do not hold at the point" gas=95324705 witness="" change="an input of the logits at the zero-check's point + 1"
RESULT model_tamper case=14 name="product round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=98664846 witness="" change="a round of the head's product + 1"
RESULT model_tamper case=15 name="product" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:333:9" message="matrix product: the last round is not the product of the operands" expected="matrix product: the last round is not the product of the operands" native="matrix product: the last round is not the product of the operands" gas=98696381 witness="" change="an operand of the head's product at its point + 1"
RESULT model_tamper case=16 name="batch round" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="batching of the request: a round does not sum to its claim" expected="batching of the request: a round does not sum to its claim" native="batching of the request: a round does not sum to its claim" gas=109971406 witness="" change="a round of the request's batching + 1"
RESULT model_tamper case=17 name="row" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of the request: a row's path does not lead to the root" expected="opening of the request: a row's path does not lead to the root" native="opening of the request: a row's path does not lead to the root" gas=137814636 witness="" change="a row of the request's first query + 1"
RESULT model_tamper case=18 name="R's path" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=150618075 witness="" change="a digest of the path of R's first query + 1"
RESULT model_tamper case=19 name="after" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:77:9" message="proof reader: bytes after the proof" expected="proof reader: bytes after the proof" native="proof reader: bytes after the proof" gas=163822709 witness="" change="a word after the proof"
RESULT model_tamper case=20 name="early" refused=yes exit=1 public_values_bytes=0 location="verify/src/reader.rs:35:9" message="proof reader: the proof ends early" expected="proof reader: the proof ends early" native="proof reader: the proof ends early" gas=163820975 witness="" change="the proof's last word removed"
RESULT model_tamper case=21 name="wrong R" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=45539128 witness="" change="the claim's R with one bit changed"
RESULT model_tamper case=22 name="claim's version" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:390:63" message="the claim: the version is not 3" expected="the claim: the version is not 3" native="the claim: the version is not 3" gas=9243 witness="" change="the claim's version is 2, the recorded programs' claim's"
RESULT model_tamper case=23 name="mode" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:390:63" message="the claim: the mode is not build B's" expected="the claim: the mode is not build B's" native="the claim: the mode is not build B's" gas=9284 witness="" change="the claim's mode is 1, the recorded programs' checked mode"
RESULT model_tamper case=24 name="trailing" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:390:63" message="the claim: bytes follow the last reply token" expected="the claim: bytes follow the last reply token" native="the claim: bytes follow the last reply token" gas=12292 witness="" change="a byte after the claim's last reply token"
RESULT model_tamper case=25 name="semantics" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:401:74" message="the claim: the semantics identifier is not intgpt2-v1" expected="the claim: the semantics identifier is not intgpt2-v1" native="the claim: the semantics identifier is not intgpt2-v1" gas=12090 witness="" change="the semantics identifier intgpt2-v2"
RESULT model_tamper case=26 name="two requests" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:401:74" message="the claim: this build proves one request" expected="the claim: this build proves one request" native="the claim: this build proves one request" gas=13572 witness="" change="the request twice in one claim"
RESULT model_tamper case=27 name="shape" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:401:74" message="the claim: the prompt and the reply are not of this build's sizes" expected="the claim: the prompt and the reply are not of this build's sizes" native="the claim: the prompt and the reply are not of this build's sizes" gas=12218 witness="" change="the prompt's first token removed"
RESULT model_tamper case=28 name="token" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:401:74" message="the claim: a token is not below the vocabulary's size" expected="the claim: a token is not below the vocabulary's size" native="the claim: a token is not below the vocabulary's size" gas=12352 witness="" change="the prompt's first token is the vocabulary's size"
RESULT model_tamper case=29 name="reply in the claim" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="lookup argument: a round does not sum to its claim" expected="lookup argument: a round does not sum to its claim" native="lookup argument: a round does not sum to its claim" gas=45539128 witness="" change="the claim's last reply token + 1, the proof made for the reply of the model"
RESULT model_tamper case=30 name="embedding" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=50181933 witness="relation 1 of embed is not zero at index 0; relation 5 of ln1 rows is not zero at index 0; relation 0 of ln1 is not zero at index 0; relation 3 of r1 is not zero at index 0" change="the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped"
RESULT model_tamper case=31 name="token's multiplier" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=95557398 witness="" change="the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it"
RESULT model_tamper case=32 name="weight" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=51636576 witness="relation 6 of scores is not zero at index 992" change="the attention weight of position 0 in row 31 of head 0 of block 0 + 1"
RESULT model_tamper case=33 name="later" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=51636579 witness="relation 11 of scores is not zero at index 1" change="an attention weight of 1 from row 0 to position 1 of head 0 of block 0"
RESULT model_tamper case=34 name="residual" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=52587254 witness="relation 1 of r1 is not zero at index 0; relation 5 of ln2 rows is not zero at index 0; relation 0 of ln2 is not zero at index 0; relation 3 of r2 is not zero at index 0" change="the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped"
RESULT model_tamper case=35 name="product output" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="matrix product: a round does not sum to its claim" expected="matrix product: a round does not sum to its claim" native="matrix product: a round does not sum to its claim" gas=95654980 witness="" change="the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it"
RESULT model_tamper case=36 name="LayerNorm" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=50743163 witness="relation 5 of ln1 is not zero at index 0" change="the first LayerNorm's output of block 0 + 1 at index 0"
RESULT model_tamper case=37 name="shift" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:250:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=47584661 witness="relation 3 of ln1 rows is not zero at index 0; relation 3 of ln1 is not zero at index 0; relation 3 of ln1 is not zero at index 1; lookup 11 of ln1 at index 1: 765 is not below 2^9; relation 3 of ln1 is not zero at index 2; relation 3 of ln1 is not zero at index 3; lookup 11 of ln1 at index 3: 582 is not below 2^9; relation 3 of ln1 is not zero at index 4" change="the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it"
RESULT model_tamper case=38 name="GELU's lookup" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:250:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=47584661 witness="relation 5 of mlp is not zero at index 0; lookup 10 of mlp at index 0: (8175, 18446744069414583785) is not a row of Gelu" change="GELU's value + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table"
RESULT model_tamper case=39 name="range" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:250:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=47584661 witness="lookup 2 of q at index 0: 73410 is not below 2^16" change="a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more"
RESULT model_tamper case=40 name="last block" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=94271640 witness="relation 1 of r2 is not zero at index 0" change="the residual after block 11's MLP + 1 at its first element"
RESULT model_tamper case=41 name="logit" refused=yes exit=1 public_values_bytes=0 location="verify/src/sumcheck.rs:86:5" message="zero-check: a round does not sum to its claim" expected="zero-check: a round does not sum to its claim" native="zero-check: a round does not sum to its claim" gas=95089848 witness="relation 2 of logits is not zero at index 0" change="the logit of token 0 before the first reply token + 1, its difference to the largest following it"
RESULT model_tamper case=42 name="reply" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:250:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=47584661 witness="lookup 9 of logits at index 983040: 281474976645110 is not below 2^16; lookup 9 of logits at index 983041: 281474976645111 is not below 2^16; lookup 9 of logits at index 983046: 281474976645116 is not below 2^16; lookup 9 of logits at index 983047: 281474976645118 is not below 2^16; lookup 9 of logits at index 983048: 281474976645117 is not below 2^16; lookup 9 of logits at index 983049: 281474976645119 is not below 2^16; lookup 9 of logits at index 983051: 281474976645107 is not below 2^16; lookup 9 of logits at index 983052: 281474976645113 is not below 2^16" change="the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row"
RESULT model_tamper case=43 name="GELU" refused=yes exit=1 public_values_bytes=0 location="verify/src/verifier.rs:272:9" message="opening of R: a row's path does not lead to the root" expected="opening of R: a row's path does not lead to the root" native="opening of R: a row's path does not lead to the root" gas=150624446 witness="" change="GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R"
RESULT model_tamper case=44 name="exception" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:250:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=47584661 witness="" change="the first exception's value + 1 in the table of exceptions"
RESULT model_tamper case=45 name="count" refused=yes exit=1 public_values_bytes=0 location="model/src/verify.rs:250:5" message="lookup argument: the lookups and the tables do not balance" expected="lookup argument: the lookups and the tables do not balance" native="lookup argument: the lookups and the tables do not balance" gas=47584661 witness="" change="the count of row 1 of the table of ranges + 1"
RESULT model_tamper made=45 refused=45

## Step 5: the derived figures, from the RESULT lines above
$ python3 -I model/m18_model.py <log of this run>
== 1. the run (measured): Apple M4 Pro, 14 CPUs, 24 GB of memory (`hw.memsize` 25,769,803,776 bytes); macOS 15.6.1
   the slice's guest program: the program of research/runs/M15-q35-rerun.md, unchanged; the block's: the program of research/runs/M17-block.md, unchanged
   the whole model's guest program (crates/tensor-model-guest): 826,776 bytes, SHA-256 881de62db9d9745133e214902b21cee431562c829d120dd85df0a44a923e8e37, key 0x004c8766604fd5aa573df91e965e1fbea6bbfa1d55b9f1d0c77ce88749a4502a
   the request: 16 + 16 tokens; its commitment, the weights file's SHA-256, 9143b1e2bce40eb7f9b9b18b75967a080bd59d6e7ee972e6bbb3901a8d93500a
== 2. GPT-2 124M laid out (derived by `tensor model-sizes`; half the positions the reply; one row of exceptions)
       2 positions:      4,840,363 lookups, the largest domain's      655,360 (2^19.32); arguments at 2^24, 2^26, 2^28: 1, 1, 1; the request      3,939,486 elements (2^22, 1 column(s) of 2^24)
       4 positions:      9,702,033 lookups, the largest domain's    1,310,720 (2^20.32); arguments at 2^24, 2^26, 2^28: 1, 1, 1; the request      7,706,377 elements (2^23, 1 column(s) of 2^24)
       8 positions:     19,489,885 lookups, the largest domain's    2,621,440 (2^21.32); arguments at 2^24, 2^26, 2^28: 2, 1, 1; the request     15,279,327 elements (2^24, 1 column(s) of 2^24)
      16 positions:     39,323,637 lookups, the largest domain's    5,242,880 (2^22.32); arguments at 2^24, 2^26, 2^28: 3, 1, 1; the request     30,572,107 elements (2^25, 2 column(s) of 2^24)
      32 positions:     80,023,333 lookups, the largest domain's   10,485,760 (2^23.32); arguments at 2^24, 2^26, 2^28: 5, 2, 1; the request     61,745,187 elements (2^26, 4 column(s) of 2^24)
      64 positions:    165,551,493 lookups, the largest domain's   20,971,520 (2^24.32); arguments at 2^24, 2^26, 2^28: none, 3, 1; the request    126,441,427 elements (2^27, 8 column(s) of 2^24)
     128 positions:    353,122,885 lookups, the largest domain's   41,943,040 (2^25.32); arguments at 2^24, 2^26, 2^28: none, 6, 2; the request    265,234,227 elements (2^28, 16 column(s) of 2^24)
     256 positions:    794,325,957 lookups, the largest domain's   83,886,080 (2^26.32); arguments at 2^24, 2^26, 2^28: none, none, 3; the request    580,421,107 elements (2^30, 35 column(s) of 2^24)
     512 positions:  1,940,973,253 lookups, the largest domain's  167,772,160 (2^27.32); arguments at 2^24, 2^26, 2^28: none, none, 8; the request  1,361,199,987 elements (2^31, 82 column(s) of 2^24)
   1,024 positions:  5,291,232,453 lookups, the largest domain's  335,544,320 (2^28.32) (more than 2^28: no piece holds it); arguments at 2^24, 2^26, 2^28: none, none, none; the request  3,524,378,227 elements (2^32, 211 column(s) of 2^24)
   R at every size: 124,663,300 elements (2^27, 8 columns of 2^24)
== 3. R of the whole weights file (measured)
   R = 96361072cd714a5d92d06515d21a634db86b13127fc73b3372464f015e687777: 134,217,728 elements laid out from the 128,057,104 bytes of the file in 0.24 s, committed in 15.68 s; peak 5.88 GB resident
== 4. the control: M15's slice at 1,024 positions proved again (measured)
   21.055 s here; 20.703 s in research/runs/M15-q35-rerun.md: 1.02 times, the same slice on the same laptop
== 5. the CPU prover of the whole request (measured, on the machine above; it predicts no GPU)
   a piece of 2^24: the witness 1.65 s, the proof 45.80 s, the request 47.45 s = 2.25 times the control; R committed once a model in 15.61 s; 14 threads; the proof 4,921,728 bytes, verified natively in 0.123 s
      peak memory: 7.96 GB resident and 6.20 GB of footprint (/usr/bin/time -l); the machine's swap-outs over the run: 0.00 GB
      commitment of the request 10.89 s; the trees' leaves 1.17 s; lookup arguments 2.29 s; zero-checks 4.00 s; products 0.76 s; batching 3.81 s; opening of the request 9.25 s; opening of R 13.62 s
      5 lookup arguments: 47 domains 14,606,961 lookups (2^24), 47 domains 16,638,768 lookups (2^24), 44 domains 16,637,360 lookups (2^24), 44 domains 16,731,424 lookups (2^24), 16 domains and the sides 15,590,448 lookups (2^24)
   a piece of 2^26: the witness 1.70 s, the proof 46.50 s, the request 48.20 s = 2.29 times the control; R committed once a model in 15.43 s; 14 threads; the proof 4,867,296 bytes, verified natively in 0.121 s
      peak memory: 8.21 GB resident and 8.05 GB of footprint (/usr/bin/time -l); the machine's swap-outs over the run: 0.00 GB
      commitment of the request 10.68 s; the trees' leaves 1.20 s; lookup arguments 2.84 s; zero-checks 4.07 s; products 0.93 s; batching 3.81 s; opening of the request 9.26 s; opening of R 13.68 s
      2 lookup arguments: 191 domains 66,292,737 lookups (2^26), 7 domains and the sides 13,912,224 lookups (2^24)
   198 domains, 102 products, 80,024,353 lookups; the request 61,746,462 elements (2^26), R 124,663,300 (2^27); exceptions 138 (2^8 rows); rows of the tables used: ranges 131,071, GELU 8,234, the small table 40, EXP 12,246
== 6. the verifier as SP1's guest (measured: SP1 6.10.0's executor, gas estimation on)
   one tree an argument (Q35), a piece of 2^24, 5 arguments: read 4,257; claim 48,318,533; lookup arguments 6,599,706; zero-checks 47,287,288; products 3,492,528; batching 41,116,472; opening of the request 12,799,845; opening of R 13,259,655
      in all 172,878,284 PGU reported, 180,229,564 cycles, 176,687 calls of Poseidon2; with the input rows SP1's report leaves out (4,921,994 bytes at 1.387 PGU a byte, derived): 179,707,229 PGU = 1.80 x 10^8, 0.60 of D-024's line (3.00 x 10^8 PGU) for this request of 16 + 16 tokens, in this form and at this piece, and not a full request's (M19); the claim's stage 27% of it
      SP1's own part at M12's rate (projected, a time of M12's third machine): 22.28 s
   one tree an argument (Q35), a piece of 2^26, 2 arguments: read 4,257; claim 48,318,533; lookup arguments 5,481,097; zero-checks 47,208,946; products 3,492,528; batching 41,115,614; opening of the request 12,799,292; opening of R 13,260,422
      in all 171,680,689 PGU reported, 178,929,757 cycles, 174,067 calls of Poseidon2; with the input rows SP1's report leaves out (4,867,562 bytes at 1.387 PGU a byte, derived): 178,434,113 PGU = 1.78 x 10^8, 0.59 of D-024's line (3.00 x 10^8 PGU) for this request of 16 + 16 tokens, in this form and at this piece, and not a full request's (M19); the claim's stage 27% of it
      SP1's own part at M12's rate (projected, a time of M12's third machine): 22.14 s
   public values: the claim's 194 bytes as this script encodes SPEC-0001's section 10 again from the request file and R, then C and the nine sizes (298 bytes)
== 7. the tamper cases (measured: natively and in the guest, at a piece of 2^24)
   45 of 45 refused, each with exit code 1, no public values, and its message and file word for word
    1 version: the proof's version is 3: model/src/verify.rs:394:5, "proof reader: the proof's version is not 4"
    2 sizes: log2 of the exceptions' rows is 21: model/src/verify.rs:397:5, "proof reader: the proof's sizes are out of range"
    3 piece: the piece is 2^29: model/src/verify.rs:398:5, "proof reader: the piece is above 2^28 or below a domain's lookups"
    4 small piece: the piece is 2^1, below a domain's lookups: model/src/verify.rs:237:42, "proof reader: the piece is above 2^28 or below a domain's lookups"
    5 queries: 202 queries: model/src/verify.rs:399:5, "proof reader: the proof does not have the parameters' number of queries"
    6 denominator: the first lookup argument's root: its denominator 0: model/src/verify.rs:108:5, 'lookup argument: a denominator is zero'
    7 root: the first lookup argument's root: its numerator + 1: model/src/verify.rs:122:9, 'lookup argument: a layer does not match its claim'
    8 gkr round: a round of the first lookup argument's second layer + 1: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
    9 gkr layer: the values of the first lookup argument's third layer + 1: model/src/verify.rs:122:9, 'lookup argument: a layer does not match its claim'
   10 leaf: a lookup's value at its argument's point + 1: model/src/verify.rs:270:9, 'lookup argument: a leaf does not match the values given at the point'
   11 side: the count of the table of ranges at the sides' point + 1: model/src/verify.rs:270:9, 'lookup argument: a leaf does not match the values given at the point'
   12 zero round: a round of the logits' zero-check + 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   13 zero: an input of the logits at the zero-check's point + 1: model/src/verify.rs:307:9, 'zero-check: the relations do not hold at the point'
   14 product round: a round of the head's product + 1: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   15 product: an operand of the head's product at its point + 1: model/src/verify.rs:333:9, 'matrix product: the last round is not the product of the operands'
   16 batch round: a round of the request's batching + 1: verify/src/sumcheck.rs:86:5, 'batching of the request: a round does not sum to its claim'
   17 row: a row of the request's first query + 1: verify/src/verifier.rs:272:9, "opening of the request: a row's path does not lead to the root"
   18 R's path: a digest of the path of R's first query + 1: verify/src/verifier.rs:272:9, "opening of R: a row's path does not lead to the root"
   19 after: a word after the proof: verify/src/reader.rs:77:9, 'proof reader: bytes after the proof'
   20 early: the proof's last word removed: verify/src/reader.rs:35:9, 'proof reader: the proof ends early'
   21 wrong R: the claim's R with one bit changed: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
   22 claim's version: the claim's version is 2, the recorded programs' claim's: model/src/verify.rs:390:63, 'the claim: the version is not 3'
   23 mode: the claim's mode is 1, the recorded programs' checked mode: model/src/verify.rs:390:63, "the claim: the mode is not build B's"
   24 trailing: a byte after the claim's last reply token: model/src/verify.rs:390:63, 'the claim: bytes follow the last reply token'
   25 semantics: the semantics identifier intgpt2-v2: model/src/verify.rs:401:74, 'the claim: the semantics identifier is not intgpt2-v1'
   26 two requests: the request twice in one claim: model/src/verify.rs:401:74, 'the claim: this build proves one request'
   27 shape: the prompt's first token removed: model/src/verify.rs:401:74, "the claim: the prompt and the reply are not of this build's sizes"
   28 token: the prompt's first token is the vocabulary's size: model/src/verify.rs:401:74, "the claim: a token is not below the vocabulary's size"
   29 reply in the claim: the claim's last reply token + 1, the proof made for the reply of the model: verify/src/sumcheck.rs:86:5, 'lookup argument: a round does not sum to its claim'
   30 embedding: the embedding's output + 1 at index 0, where the residual after block 0's attention is not clamped: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   31 token's multiplier: the embedding's multiplier of the token at position 0 + 1 at element 0, the rounding's cells following it: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   32 weight: the attention weight of position 0 in row 31 of head 0 of block 0 + 1: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   33 later: an attention weight of 1 from row 0 to position 1 of head 0 of block 0: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   34 residual: the residual after block 0's attention + 1 at index 0, where the residual after its MLP is not clamped: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   35 product output: the queries' product of block 0 (SPEC-0003's product 1) + 1 at index 0, the rounding's cells following it: verify/src/sumcheck.rs:86:5, 'matrix product: a round does not sum to its claim'
   36 LayerNorm: the first LayerNorm's output of block 0 + 1 at index 0: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   37 shift: the shift of row 0 of block 0's first LayerNorm's Quantise 6 -> 7, its row of the small table and its limit following it: model/src/verify.rs:250:5, 'lookup argument: the lookups and the tables do not balance'
   38 GELU's lookup: GELU's value + 1 at index 0 of block 0's MLP, where it is looked up in GELU's table: model/src/verify.rs:250:5, 'lookup argument: the lookups and the tables do not balance'
   39 range: a cell of block 0's queries' rounding + 2^16 at index 0, the cell above it - 1: the value is unchanged and the cell is 2^16 or more: model/src/verify.rs:250:5, 'lookup argument: the lookups and the tables do not balance'
   40 last block: the residual after block 11's MLP + 1 at its first element: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   41 logit: the logit of token 0 before the first reply token + 1, its difference to the largest following it: verify/src/sumcheck.rs:86:5, 'zero-check: a round does not sum to its claim'
   42 reply: the last reply token 553 -> 554 in the claim and the proof, its logit taken as the largest of its row: model/src/verify.rs:250:5, 'lookup argument: the lookups and the tables do not balance'
   43 GELU: GELU's entry 0, which no lookup uses, + 1 in the prover's values of R, not in R: verify/src/verifier.rs:272:9, "opening of R: a row's path does not lead to the root"
   44 exception: the first exception's value + 1 in the table of exceptions: model/src/verify.rs:250:5, 'lookup argument: the lookups and the tables do not balance'
   45 count: the count of row 1 of the table of ranges + 1: model/src/verify.rs:250:5, 'lookup argument: the lookups and the tables do not balance'
   A refused case shows that this change was refused, and nothing about changes that were not tried

wall time of this script: 1202 s
```

## The statement, outside the exit test

Run on the same machine after the transcript, with `crates/tensor/model/examples/statement.rs` as the commit after
`6e53dfc` has it; nothing of `tensor-model` that it runs changed. It builds GPT-2 124M's statement for this request
three times, timing the building, the statement's check once more alone, and the domains' shapes; then it lays out
the request of 512 + 512 tokens and lists the five domains with the most leaves (the output, but cargo's lines of
building):

```
$ (cd crates/tensor && cargo run --release --locked -p tensor-model --example statement)
run 1: the statement built in 2.53125ms, of which its check 650.708µs once more alone; the shapes of its 198 domains 45.709µs; 4740 columns of the request, 276 of R, 8312 segments
run 2: the statement built in 2.159458ms, of which its check 621.292µs once more alone; the shapes of its 198 domains 44µs; 4740 columns of the request, 276 of R, 8312 segments
run 3: the statement built in 2.08ms, of which its check 604µs once more alone; the shapes of its 198 domains 44.041µs; 4740 columns of the request, 276 of R, 8312 segments
512 + 512 tokens: 5291232453 leaves in all; the five domains with the most:
  domain 196, logits: 2^25 indices, 10 lookups, 335544320 leaves
  domain 184, scores: 2^24 indices, 14 lookups, 234881024 leaves
  domain 168, scores: 2^24 indices, 14 lookups, 234881024 leaves
  domain 152, scores: 2^24 indices, 14 lookups, 234881024 leaves
  domain 136, scores: 2^24 indices, 14 lookups, 234881024 leaves
```

The four domains of scores listed are those of blocks 11 to 8; each block's scores have as many leaves.

## The two recorded programs, after the exit test

Run on the same machine after the transcript, at the same commit, to show that neither recorded program changed
(`CLAUDE.md`, "The two guest programs"). `git diff origin/main` (at `a9d0030`) over `crates/guest`,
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
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.83s
```
