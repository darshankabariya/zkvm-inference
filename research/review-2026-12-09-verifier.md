# An outside-eyes review of build B's verifier of a whole request

Date: 9 Dec 2026. Reviewed: commit `2ae4d37`, whose tree is that of `main` at `e64df93`. **Result: one finding of
medium severity, confirmed: the proof does not bind the model's nine sizes to `R`, so it is the reader of the public
values who binds them; `SPEC-0001`, section 10, says otherwise. Seven items of information. Inside the proof, for
the sizes it is given, the review found no way to get a wrong reply accepted, which shows only that none was found in
the places read.** Nothing was changed for this review. The one way to settle the finding that changes no guest
program, and the ways that do, are under F1; the choice is the maintainer's.

**No security claim.** The review looked for ways that a wrong statement could be accepted. Finding nothing in a
place shows only that nothing was found there. Nothing here says that the check, a digest or a proof is sound or
secure, or gives a level of security; `VERIFIED` means only that SP1's verifier accepts the proof for the program
and that the public values are the claim, `C` and the sizes that the reader expected.

## How it was made

- **The reviewer:** a separate agent with fresh context, given the code and sections 1 to 5 of
  [`docs/07-stage4-build-b.md`](../docs/07-stage4-build-b.md) and none of this repository's own views of the code,
  and asked to find ways a wrong statement could be accepted, in five places: the transcript, the proof reader, each
  reduction, the openings and the guest. It read the code at the commit above and changed nothing.
- **The check of each finding:** each finding was then read again against the code by the session that wrote this
  file, and F1's computation was made again by a program of its own. "Confirmed" below means that; where a finding
  rests on the reviewer's reading or program alone, it says so.
- **Scratch programs:** both computations depend on this repository's crates by path, were built offline into their
  own folders outside the repository, and are not tracked.
- **What was read:** the whole request's verifier (`crates/tensor/model/src/verify.rs` and what it calls in
  `crates/tensor/model`, `crates/tensor/full` and `crates/tensor/verify`), the guest
  (`crates/tensor-model-guest/src/main.rs`), the claim's code, `SPEC-0001` section 10 and `SPEC-0003` sections 3
  and 5. Not reached is listed at the end.

Severity, as used here: **high**, a wrong statement accepted by this repository's own verifiers as they stand;
**medium**, a wrong statement accepted by a reader who follows the specification as written, or a gap between the
specification and the code that allows it; **low**, one that needs an unusual reader or setting; **information**,
no wrong statement found, but worth recording.

## The findings

| # | Finding | Severity | Changes a guest program to settle? | Confirmed |
|---|---|---|---|---|
| F1 | The nine sizes are an input of the guest, committed in the public values but not bound to `R` by the proof; `SPEC-0001` section 10 says the identifier is fixed by the program | medium | not necessarily: one of three ways changes none (below) | yes, by reading and by computation; a wrong reply accepted end to end is plausible, not shown |
| F2 | The statement's self-check does not hold a domain's columns to zero outside its indicator | information | no | read; GPT-2's statement checked by the reviewer by hand, not again here |
| F3 | A comment on `reads` says more than the tests show | information | no | read; the reviewer's computation (no input missed) not made again here |
| F4 | A run that stops early exits with code 0 and empty public values | information | no | yes, by reading |
| F5 | The weights file's validity is assumed by the proof | information | no | yes, by reading; `SPEC-0001` section 10 says so |
| F6 | Details of the transcript: no length separation, challenges not uniform over the extension, a small bias in query positions | information | no | read; nothing found that follows from them |
| F7 | The opening would panic at a tree of height 0 | information | no | yes, by reading; GPT-2's trees have height 24 |
| F8 | The host's verify command prints `verdict=VERIFIED` beside `public_values_equal_claim_C_sizes=no` before it fails | information | no | yes, by reading; found by this session, not the reviewer |

## F1. The nine sizes are not bound to `R` inside the proof

**What the code does.**
- The guest reads `sizes: [u64; 9]` from its input
  ([`crates/tensor-model-guest/src/main.rs`](../crates/tensor-model-guest/src/main.rs), line 64), checks only that
  each is below a bound (lines 72 to 75), and calls `verify_sized` with them (line 88), which builds the statement for
  those sizes (`model(*s, dims)`, `crates/tensor/model/src/verify.rs`, line 492). `verify_model`, which would use
  GPT-2 124M's sizes (`Sizes::GPT2`, line 470), is not what the guest calls.
- The transcript takes SHA-256 of `s.id()` (`start`, line 80), whose text holds the sizes (`gpt2.rs`, lines 98 to
  117): a proof is made for the sizes it names, but nothing ties those sizes to `R`.
- `R` is opened at the claim's root. The circuit reads one word of `R`'s header, word 9, `ln_eps` (`gpt2.rs`, lines
  480, 508 and 583: `bits(EPS_WORD, HEADER_LOG)`). It never reads the header's words that hold the sizes
  (`SPEC-0003`, section 5.1).
- After a full verification the guest commits the claim's bytes, then `C`, then the nine sizes as it was given them
  (lines 89 to 94).

**The failure.** A prover picks sizes `s'` that are not GPT-2 124M's. Under `s'`'s layout of `R`, it reads the
vector that GPT-2 124M's `R` commits as the arrays of another model, and proves that model's greedy reply. The guest
accepts, with GPT-2 124M's `R` in the claim, and commits `s'` after the claim and `C`. A reader who checks that the
public values begin with the claim (as the guest's opening comment puts it, line 14), or who follows `SPEC-0001`
section 10, reads "the model `R` commits to gave this reply".

**Why the shape of `R`'s tree does not stop it.** Changing a size moves other arrays in `R`'s layout, but the tree
keeps its shape. A program outside the repository computed the layout with the crate's own `weights_circuit` and
`Layout::new`: GPT-2 124M's has 2^27 places, a tree of height 24 and 8 columns, 124,663,300 cells used, and so does
each of 19 changes of one size: `n_layer` 11 or 13; `n_head` 24, 6, 3 or 48, with the size of a head changed to
match; the vocabulary 50,256, 50,258 or 50,000; `n_ctx` 1,023, 1,025 or 512; `n_exp` 22,527, 22,529 or 16,384;
`d_mlp` 3,071 or 3,073; log2 of `n_gelu` 13 or 15. All 19 keep the shape (computed with the crate's own code, by the
reviewer and again here). So opening `R` refuses no such proof for its shape.

**Not shown.** That a witness exists that passes every check under another layout: the shifts and the tables'
entries that the circuit reads must then be values the tables hold. The reviewer looked at where the arrays land:
for the vocabulary 50,256 with `n_ctx` 1,025, 436 of the 709 segments read their own array and 273 another's or the
padding (its program, run again here); with `n_head` 24 it found the shifts reading the zero padding. No witness was
built and no proof was made. A wrong reply
accepted end to end is therefore plausible, not shown.

**In this repository.** Every verifier here compares the whole public values with the claim, `C` and the sizes of
the weights file: `crates/tensor-host/src/model.rs`, line 381, and `crates/tensor-host/src/card.rs`, lines 190 and
234. They would refuse such a proof. None of the 47 tamper cases changes the guest's sizes; each refused case shows
only that that change was refused. The crate's own comment says why the sizes are committed: "so that whoever reads
its public values reads which model's statement was verified" (`crates/tensor/model/src/lib.rs`, lines 15 to 18).

**Against the specification.** `SPEC-0001`, section 10, says: "The guest is the verifier of one commitment and one
layout, so `id` is fixed by the program: another `id` is another program, with another verifying key", and that the
reader checks "the public values byte for byte against the claim it expects". In the code `id` follows the sizes,
which are an input, and the public values are longer than the claim. The same section leaves "the exact string of
`id`" open until "the first program of build B that is recorded", which Part 4 of this work would be.

**The ways to settle it.**

| Way | What changes | Guest program | The tensor proof | Cost before a release |
|---|---|---|---|---|
| (c) The reader's duty written down | `SPEC-0001` section 10 says that the sizes are the guest's input, committed after `C`, and that a reader compares the whole public values: the claim it expects, then 32 bytes of `C`, then GPT-2 124M's nine sizes. The release's verifier and its checker script do exactly that, with GPT-2 124M's sizes as constants | unchanged | unchanged | none: M27's SP1 proof stands |
| (a) GPT-2 124M's sizes fixed in the guest | the guest calls `verify_model` (or holds its input to `Sizes::GPT2`), as `SPEC-0001` section 10 has it | changed | unchanged | the guest's exit test again on the laptop (`scripts/m19-exit-test.sh`) and a new record; a new SP1 proof of the guest's run on a card; the guest's tests on the synthetic models, which have other sizes, need another way in |
| (b) The sizes read from `R` | the circuit reads the header's words 3 to 8, 10 and 11 and holds them to the sizes, one more claim on the header column, which is already opened at word 9 | changed | changed: the prover on the CPU and on the card both add the claims | (a)'s, and the card's proof made again, so M20's file no longer stands byte for byte |

(c) leaves the proof's statement as it is: "the model of these sizes, whose arrays `R` commits to, gave this reply",
with the sizes in the public values for the reader to check, as the reader already checks `R`. (b) makes the proof
say which sizes `R` holds, at the cost of a new statement. Which way, and whether (b) comes later, is the
maintainer's decision; nothing was changed here.

**If the guest is changed anyway (way (a) or (b)): a proposal, not built.** The claim stage of the guest, the
public inputs and the statement, took 21,327,772 of the guest's 150,963,988 PGU as SP1 reports it (M24,
[`research/runs/M24-guest.md`](runs/M24-guest.md), measured). Most of it is building the statement, `model(*s, dims)`,
whose twelve blocks have the same domains. Building one block's domains once and placing them twelve times would
cut most of that stage. It would change the guest program, so it belongs in the same change as (a) or (b), not on
its own. Not estimated yet.

## F2 to F8: items of information

- **F2. The statement's self-check** (`Circuit::check`, `crates/tensor/model/src/circuit.rs`, lines 642 to 717)
  checks each box against its column, the indicator's factors, the inputs' maps and the products' slots. It does not
  check that a domain's own columns are zero wherever the domain's indicator is zero. Where a box reached outside
  the indicator, the domain's relations would not be checked there, while those entries still entered row sums,
  products and other domains' inputs. The reviewer checked GPT-2's statement by hand (`gpt2.rs`, lines 426 to 452
  against the indicators at 408 to 416, 494 and 521 to 596): each domain's boxes are its indicator. It matters for a
  future statement only.
- **F3. `reads` and its comment** (`circuit.rs`, lines 386 to 391). The prover and the verifier use the same
  `needs`, so an input that `reads` missed would be taken as zero by both, and a lookup held outside its home
  argument would no longer check it. An honest proof would fail only where the same lookup is also held in its home
  argument. The comment ("would make the honest proofs of cut domains fail, not pass") holds through the tests, not
  by itself. The reviewer recomputed every lookup's inputs for GPT-2's 15 kinds of domain at four other points and
  found no input missed (its program; not made again here).
- **F4. A run that stops early** (`main.rs`, lines 67 to 69 and 88 to 94): with `stop` 0 the guest returns before
  any check, with 1 to 6 it verifies part of the proof and commits nothing, and both exit with code 0. A reader who
  checks the verdict and the exit code, and not the public values, would accept such a run. This is by design (the
  guest's opening comment), and the reader's duty of F1 covers it: empty public values are not the claim.
- **F5. The weights file's validity** is assumed: several gadgets are exact only for a valid file (`SPEC-0003`,
  section 5.3: the shifts, `EXP`, the embedding's scales). `SPEC-0001` section 10 says that `R` is defined only for
  a valid file and that whoever computes `R` checks the file first.
- **F6. The transcript** (`crates/tensor/verify/src/sponge.rs`): absorbing overwrites the rate and pads with zeros,
  with no length or domain separation; every message's length is fixed by values absorbed before it (the token
  counts, the sizes, the piece), and no ambiguity was found. Challenges are not uniform over the extension field,
  and the query positions are the low bits of KoalaBear words, slightly biased. Nothing was found that follows from
  them; any argument about the parameters (item 5 of the roadmap) would have to count them.
- **F7. Robustness** (`crates/tensor/verify/src/verifier.rs`, line 282): `open` reads `rs[0]` and would panic for a
  tree of height 0, which GPT-2's commitments, of height 24, never have. The guest's bounds on the sizes admit
  statements too large to build in the guest; that ends in a panic or a lack of memory, not in an acceptance.
- **F8. The host's verify command** (`crates/tensor-host/src/card.rs`, lines 232 to 248) prints its `RESULT` line,
  with `verdict=VERIFIED` when SP1 accepts, before it compares the public values; when they differ the line says
  `public_values_equal_claim_C_sizes=no` and the command then exits with an error. A reader of the line alone could
  take `VERIFIED` for the whole check. The release's checker script should print a single verdict only after both.

## Covered, nothing found

Read by the reviewer, in the five places asked for, and summarised here; each is "nothing found", not "correct".

- **The transcript.** `start` absorbs SHA-256 of `id` as 16 limbs, the sizes of the request (`log_t`, `log_r`,
  `log_e`), the piece, the prompt's and the reply's lengths and tokens, `R` (each word checked below the modulus)
  and `C`, before the first challenge. In each layer of a lookup tree the evaluations are absorbed before their
  challenge; the lookups' values before the zero-checks' challenge; the products' operands before the batching's;
  in each opening, each folded root after its round's challenge and the constant before the query positions. No
  value was found used before it is absorbed. Challenges are drawn in the degree-2 extension of Goldilocks.
- **The proof reader.** Each coordinate of a field element below the modulus, each digest word and row word
  checked; every word read and no byte left over (`verify.rs`, line 443); the header: version 5, `log_e` at most
  20, the piece at most 2^28, exactly 203 queries, `C` canonical.
- **The reductions.** The lookup arguments' trees, their roots summed to zero, the leaves and their padding; the
  four tables told apart by tags, `eps` times the table's number, subtracted from every denominator; every lookup in
  exactly one argument; the zero-checks' terms, each with its own power of the challenge, with degrees 2 to 7; the
  cut domains' extra sumchecks; each product's output claimed once; the model's wiring from the embedding to the
  head, read by hand; the arg-max with its tie rule, the first of the largest (`SPEC-0003`, 4.10); the causal
  mask's public cells; the public inputs the verifier evaluates itself (`pubs.rs`).
- **The openings.** Both commitments, `C` then `R`, batched; the folding; the 203 query positions drawn from the
  transcript after the commitments and the constant; each query's rows, paths and folds down to the constant.
- **The guest.** Its public values are the claim's bytes as given, `C` and the nine sizes, committed only after a
  full verification; the claim's decoding is strict; `R` is read from the claim; the tokens are below the
  vocabulary's size; one request; P + R and R powers of two. The sizes are checked against nothing but their bounds
  (F1).

## Not reached

SP1 itself (its verifier, recursion, precompiles, the allocator `bump`, the build of the guest and of its key); the
provers on the CPU and on the card, beyond the `needs` they share with the verifier; the block's and the slice's
verifiers, which the whole request's verifier does not call; the bounds of `model/m3_bounds.py` and the blocks'
constants, which were taken as given; the script that computes `R` and checks the file. The repository's tests were
not run for this review; they were run, as always, by its CI.
