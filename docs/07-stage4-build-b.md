# Stage 4, build B: how the tensor proof is built

Until 14 Dec 2026, build B was "stage 4, option B", as this title says; since that day it is stage 3, done with
milestones M33 and M34 ([`../plan/DECISIONS.md`](../plan/DECISIONS.md), D-027). The note keeps its name and the
numbering of its dates. Each section is of its date: the paragraph below is of 7 Dec 2026, when only the first
slice was built, and the sections after section 8 follow build B to milestones M33 and M34 (section 16), M36
(section 17), M37 (section 18), M38 (its first part, section 19, and its second, section 20) and M39
(section 21).

Written on 7 Dec 2026 for roadmap item 9 ([`../plan/ROADMAP.md`](../plan/ROADMAP.md); decisions D-024 and D-025 in
[`../plan/DECISIONS.md`](../plan/DECISIONS.md)). Build B is a proof of the tensor work of a request, made beside the
zkVM by a prover of this project, which the program inside SP1 verifies, with SP1 as released.

**Only the first slice is built** (milestone M15, 7 Dec 2026, section 8): one matrix product of GPT-2 124M with
what follows it to GELU, proved on a CPU and verified in SP1's guest. The rest is not. This note decides how build B
is made and gives a first cost per card. Every figure comes from one script, `python3 -I model/stage4_b.py`, which
takes its unit costs and counts from milestone M14 (`model/m14_verifier.py`) and, since the slice, the slice's own
units and the CPU prover's counts from M15's record (`model/m15_slice.py`,
[`../research/runs/M15-exit-test.md`](../research/runs/M15-exit-test.md)), since Q34 the units of the same exit test
run again ([`../research/runs/M15-q34-rerun.md`](../research/runs/M15-q34-rerun.md)), and since Q35 the guest's stages
and the prover's counts of its run with the lookup argument as one tree
([`../research/runs/M15-q35-rerun.md`](../research/runs/M15-q35-rerun.md)); `--check` holds this note to it. The
grades are those of [`../README.md`](../README.md): measured, derived, projected, asserted.

**No security claim.** No parameter below is claimed to give any level of security. The number of queries is SP1's
own formula, copied to count what a verifier opens and for nothing else. Whether the proof described here is sound
is the work of the soundness argument (roadmap item 5), not of this note.

Both models are meant throughout: GPT-2 124M ([`SPEC-0003`](../specs/SPEC-0003-integer-gpt2.md)) and Gemma 3 270M
([`SPEC-0004`](../specs/SPEC-0004-integer-gemma3.md)). Gemma 3 270M is Google's model, released under the Gemma Terms
of Use (https://ai.google.dev/gemma/terms); `scripts/m10-setup.sh` downloads it, and whoever runs that script is
bound by them.

## The answer in short

| Question | Decision | Section |
|---|---|---|
| The field | Goldilocks, p = 2^64 - 2^32 + 1, with challenges from its extension of degree 2. It is the only one of the three candidates that holds every value of both models as one element. No integer of either specification changes | 1 |
| How an identity stays exact | A committed cell is a number below 2^16, shown by a lookup. A signed value is committed as the value plus a power of two above its bound, cut into two to four cells, so that a relation that holds in the field holds over the integers | 1 |
| The commitment | Reed-Solomon columns of 2^24 cells at rate 1/2; one Merkle tree over the rows, rows hashed with SHA-256 and the tree with SP1's Poseidon2; every claim on a commitment combined into one opening of the BaseFold kind, 203 queries | 2 |
| Commitments per request | One for the request, on either card; one for the weights, made once per model | 2 |
| Matrix products | Thaler's sumcheck. A result is never committed | 3 |
| Everything else | Rounding, clamps, norms, softmax, GELU and the arg-max are relations between cells, checked by zero-checks, and lookups into four tables, checked by one lookup argument a block | 3 |
| What stays plain guest code | The verifier itself, the tokens, the claim. Every operation of the forward pass is in the tensor proof | 4 |
| The verifier's gas | 5.43 x 10^7 PGU for GPT-2 124M and 7.12 x 10^7 for Gemma 3 270M from M14's units, under the 3 x 10^8 of D-024. Derived again from the slice's units, it depends on how the lookup arguments are run: 1.05 x 10^8 PGU for GPT-2 124M and 1.40 x 10^8 for Gemma 3 270M with one instance an argument, the form the slice's verifier runs since Q35; in the two forms the slice's code gave before it, 0.57 and 1.20 of D-024's line for GPT-2 124M, 1.01 and 1.51 for Gemma 3 270M (projected) | 4 |
| The model commitment | the claim's model commitment becomes `R`, the root of the weights' commitment; `H`, the SHA-256 of D-009, stays published beside it and is checked outside the proof | 5 |
| Where tensors live (Q20) | in a committed store outside the zkVM: the two commitments. The guest holds no tensor, only the proof | 2 |
| The tensor prover's time | Projected, not measured, with the work a unit the slice's prover counted and one instance a lookup argument: under 10,000 times serving if the prover reaches 1.98 to 2.13 % of the L40S's peak rates and 2.73 % of the H200's, over 20,000 times below 0.96 to 1.04 % and 1.29 %. Not ruled out | 7 |
| The passes timed on two cards | Milestone M16, from unit times measured on one L40S and one H200, with the work the bench does not time at the serving run's share, which is an assumption: GPT-2 124M's full request at 1,114 and 2,037 times serving with one instance a lookup argument, and up to 2,219 and 4,154 times in the slice's two forms before Q35 (projected). B's stop rule not met; no full request proved | 7 |
| The first slice | Milestone M15, built: one matrix product of GPT-2 124M with its rounding, clamp and GELU table, proved on a CPU, verified in SP1's guest; its exit test passed, and one stop rule, on the guest's units, was met and its cause found; after Q34 no unit M14 measured is over twice M14's; since Q35 its lookup argument is one tree | 8 |

D-025 set three conditions for build B. Each has its section: every claim on a commitment combined before one
opening (section 2); a commitment of the weights fixed once per model (section 5); a field that holds the model's
values exactly (section 1).

Words used below. A **cell** is one committed number. A **virtual** value is not committed: it is a fixed expression
of cells and of the weights, such as a product result or a value before its clamp. A **zero-check** is a sumcheck
that shows a relation between cells holds at every index. A **lookup** shows that a tuple built from cells is a row
of a table.

## 1. The field

### What has to hold

The integer models are exact: for every valid weights file the forward pass is defined without exception and
every implementation computes the same integers (`SPEC-0003`, sections 1 and 9). A proof in
a field shows relations modulo the field's prime. If a relation's two sides can differ by a multiple of the prime
and still pass, the proof accepts a wrong integer. So the field and the way values are committed must make every
relation that holds in the field hold over the integers.

`SPEC-0003` bounds the result of a matrix product by 2^31 - 1 only, and other values are far larger: the product of
a result and its multiplier with its rounding term reaches 6,917,529,025,493,598,208, about 1.5 x 2^62.

### The three candidates

For every value of both specifications, the scripts of the models derive a bound that holds for every valid weights
file (`model/m1_products.py`, `model/m10_gemma3.py`). `model/stage4_b.py` adds the values build B itself compares
and asks which bounds one element of each field can hold (derived):

| | KoalaBear, 2^31 - 2^24 + 1 | 2^61 - 1 | Goldilocks, 2^64 - 2^32 + 1 |
|---|---|---|---|
| GPT-2 124M: of 24 values, held as one element | 2 | 13 | 24 |
| Gemma 3 270M: of 16 values, held as one element | 2 | 9 | 16 |
| A result of a matrix product (4,294,967,295 possible values) | no: 2.02 times the modulus | yes | yes |
| A result times its multiplier, up to 2^62 | no | no | yes |
| Largest power of two dividing p - 1 | 2^24 | 2 | 2^32 |

- **KoalaBear** is the field M14 assumed and SP1's own. It cannot hold a product result. The two ways round it are
  both worse here.
  - *Limbs.* A product result could no longer be one virtual element: it would be two, each from a sumcheck of its
    own or committed. The multiplication by `M`, up to 2^31, would be products of limbs with carries, and each carry
    is a cell with a range check. The rounding gadget below has 5 cells; with carries it would have about twice
    that. This is an argument, not a count: no limb design was costed. The script gives the margin: at the
    peak rates KoalaBear is the cheaper field on the card only if it needs fewer than 1.20 times the cells
    (section 7).
  - *Tighter bounds in the models.* Results fit only if every accumulator stays under 2^30, and the multiplier of
    up to 31 bits would have to go. Sable does both, with scales that are powers of two. Here that is another
    integer scheme: new semantics identifiers, new weights files and new fidelity runs for both models.
- **2^61 - 1** is the field of today's check (`SPEC-0002`). It holds a product result, but not a result times its
  multiplier, and p - 1 has no large power of two as a factor, which a Reed-Solomon code of the kind section 2 uses
  needs. No instance of WHIR or BaseFold over it was found in what was read.
- **Goldilocks** holds every value. The largest signed value is 75.0 % of what the cells below can take, and the
  largest value that is never negative (the sum of squares of Gemma's norm) is 50.0 % of the modulus.

**Decision: Goldilocks.** No integer of `SPEC-0003` or `SPEC-0004` changes, so both semantics identifiers stand.

### How a relation is kept exact

A field that is wide enough is not enough by itself. Take a rounding shift, `q = rshr(x, 40)`. The tempting proof
commits `q` and a remainder below 2^40 and checks `x + 2^39 = q * 2^40 + rem` in the field. Goldilocks' modulus is
almost exactly 2^24 times 2^40, so a `q` moved by about 2^24 = 16,777,216 satisfies the same relation with another
remainder, and a clamp to 2^24 does not see it. The remainder's range does not fix `q`.

The design therefore commits the whole number, not a quotient and a remainder:

- A committed cell is a number below 2^16. Every cell has a lookup that shows it.
- A signed value `x` with its rounding term is committed as `Z = x + half + 2^k`, cut into cells. `2^k` is the
  least power of two above the bound of `x + half`, so `Z` is never negative, and the cells are as many as
  `2^(k+1)` needs: two, three or four (`model/stage4_b.py`, `offset`).
  - With three cells or fewer, `Z` and the integer the cells name are both below 2^48, far under the modulus: the
    only integer below 2^48 that agrees with `Z` modulo p is `Z`.
  - With four cells, the cells name an integer below 2^64, and `Z` must lie between 2^32 and 2^64 - 2^32: then
    `Z + p` is 2^64 or more, and `Z - p` is negative. So where `2^k` is less than 2^32 above the bound, the next
    power of two is taken, and the script stops if no power of two leaves that room. The largest offset, 2^63,
    is that of a product's result times its multiplier (the first gadget of section 3). One value takes the next
    power: the hidden unit of Gemma 3 270M's feed-forward layer before its shift, whose bound is 2,147,481,600
    under 2^55, takes 2^56 and still four cells.

  In each case the cells are the cells of `Z` and of nothing else. The slice committed its rounded value with
  2^63, which the second case covers.
- The quotient is read off the cells above the shift. Where the shift falls inside a cell, that cell is committed
  as two parts, each with a lookup of its own width.
- By induction every virtual value is the image of the integer the specification names, with the bound the
  specification gives it: a product result because its operands are range-checked cells and weights, each later
  value because it is built from cells by the relations above.

Values that are a row's own (a mean, a variance, a square root, a reciprocal) are held to their exact bounds, from
both sides, where a width of the table would leave room. An example: Gemma's norm divides a sum of squares of up to
2,048 terms, which reaches half the modulus. A quotient allowed any value below 2^53, times 2,048, passes the
modulus; so the quotient is held to its own bound, (2^26 - 1)^2.

The width that bound allows is 4,095: `n 2^52 <= p`. Llama 3's form, whose width reaches 4,096, held the same 52
bits until 18 Dec 2026, and at a width of 4,096 a row whose sum of squares is at most 2^32 - 2 had a second
quotient, `(ss + p) div n`, within the cells' ranges. Since then each form holds the quotient below its own
residual's bound squared, 2^52 in Gemma 3's form and 2^48 in Llama 3's, exact to widths of 4,095 and 65,535; and
GPT-2's template, whose LayerNorm quotient of 51 bits is exact to 8,191, takes a width below 2^13.
`model/norm_ranges.py` reads the cells' widths and the caps from the code, and `--check`, in step 1 of
`scripts/test-all.sh`, fails where a cap passes a relation's largest width. The program recorded on `main` holds it
since milestone M37 (section 18).

This is the rule the systems read for this note also follow, each in its own field: VerInf derives a 64-bit field
from the bound of a dot product and guards its range checks against the field's representative of a negative
number; Sable keeps both sides of every relation below its prime and names the same attack on a rounding shift;
SASH's prover notes in its source that a prover who decomposes an accumulator plus the prime finds no valid cells;
FlashProve's verifier checks no-overflow conditions on its parameters (section 10).

### What the choice costs

- **In the guest.** M14 found that the field does not move the verifier out of its band. With this design's counts
  it still does not: KoalaBear's unit costs on the same counts give 5.26 x 10^7 PGU for GPT-2 124M against
  5.43 x 10^7 (derived). A row of the tree is 8 bytes a column where KoalaBear's would be 4.
- **On the card.** With the slice's counts (section 7), KoalaBear with the same cells would take 4.14 s at the
  peak rates of the L40S against 4.97 s: a multiplication is cheaper and a codeword half as large, but the lookup
  arguments and zero-checks, which are most of the work, run in an extension of the same 128 bits either way, and
  the script costs that extension's arithmetic alike for both fields.
- **The extension.** Challenges come from the extension of degree 2 that M14 measured. FlashProve and the
  implementation of WHIR use degree 3 with the same field. Which degree the soundness argument needs is open
  (Q30); degree 3 would raise the cost of a sumcheck round in the guest and on the card and was not measured.

## 2. The commitment

### Parameters

| Parameter | Value | Why |
|---|---|---|
| Code | Reed-Solomon over Goldilocks, rate 1/2, on a domain of 2^25 points | rate 1/4 costs 1.31 x the time on the card at the peak rates (derived, section 7); in the guest it would save a fifth of a gas that is already under the line |
| Column | 2^24 cells; the cells of a request are stacked into columns one after another | fewer, taller columns mean less for the verifier to hash; columns of 2^21 cost 9.49 x 10^7 PGU |
| Tree | one Merkle tree over the 2^25 rows; a leaf is one row: one element from every column | one path serves every column |
| Leaf hash | SHA-256 of the row's bytes, taken into the tree by two calls of Poseidon2 | every byte of the codeword is hashed once on the card, and by the script's assumptions SHA-256 is several times less work a byte there than Poseidon2 |
| Tree hash and transcript | Poseidon2 as SP1's precompile computes it (D-011) | a level costs 97.48 PGU against 2,251.92 for SHA-256 (measured, M14) |
| Opening | all evaluation claims on a commitment are reduced to one point by one sumcheck, and the columns are combined at that point; one opening of the BaseFold kind: the combined codeword is folded once a variable, each fold committed, each query checked against the row it opens | M14: one opening a claim costs 4.92 x 10^9 PGU and more |
| Queries | 203 queries, SP1's `unique_decoding_queries` at rate 1/2 (124 at SP1's rate 1/4) | copied to count; no security level is claimed |

What is committed, and when:

| Commitment | Holds | Made |
|---|---|---|
| Weights, root `R` | every array of the weights file, one element an entry, with the constants derived from them (section 5) | once per model, by anyone who has the file; no secret and no randomness |
| Request | every cell of section 3, the counts of uses of each table's rows, and the table of exceptions | once per request, before any challenge |

A request needs **one** commitment of its own on either card. Nothing committed depends on a challenge: the lookup
argument used (section 3) commits only the counts of uses, which depend on the cells alone.

### Sizes, and what each card holds (derived)

| | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| Cells of the request | 3,506,852,864 in 210 columns | 5,482,921,984 in 327 columns |
| Codeword | 56.4 GB | 87.8 GB |
| The cells themselves, 2 bytes each | 7.0 GB | 11.0 GB |
| Weights | 124,663,284 elements in 8 columns | 269,311,795 elements in 17 columns |
| L40S, 48 GB: columns encoded at a time | 62, so 4 passes | 55, so 6 passes |
| H200, 141 GB: columns encoded at a time | 236, so 1 pass | 228, so 2 passes |

The codeword does not fit the L40S and is never held. The cells do fit, as 2 bytes each. Columns are encoded a
batch at a time, each row's SHA-256 state is kept and fed the batch, and the batch is dropped; the rows that the
queries open are encoded again. This is how Sable describes its own prover ("codewords are hashed as they are
encoded"), and it is why the number of commitments does not follow the card's memory: the batch does.

### What it costs in the guest, and what moves it (derived from M14's unit costs)

The two openings are 24,071,304 PGU of GPT-2 124M's 5.43 x 10^7 and 27,544,146 of Gemma 3 270M's 7.12 x 10^7.

| One change | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| as decided | 5.43 x 10^7 | 7.12 x 10^7 |
| KoalaBear^4's unit costs on the same counts (not a design: the cells are not exact there) | 5.26 x 10^7 | 6.99 x 10^7 |
| leaves hashed with Poseidon2 | 5.10 x 10^7 | 6.60 x 10^7 |
| rate 1/4, 124 queries | 4.32 x 10^7 | 5.86 x 10^7 |
| columns of 2^21 cells | 9.46 x 10^7 | 1.38 x 10^8 |
| columns of 2^26 cells | 5.29 x 10^7 | 6.71 x 10^7 |
| every side padded to a power of two | 5.63 x 10^7 | 7.15 x 10^7 |
| twice the cells and lookups | 6.45 x 10^7 | 8.74 x 10^7 |

Every row is under 3 x 10^8 PGU. From M14's units the verifier's gas is not what limits build B, and each choice
above was made for the card. Derived again from the slice's units, the gas depends on how the lookup arguments are
run, and in the forms the slice's code gives it is over that line for one model or for both (section 4).

### Not taken

- **WHIR.** Fewer queries (M14's "few" case) and a smaller proof. Not taken first: the opening by folding is the
  shorter one to write and to check by hand, and the guest's gas does not need the saving. It stays the way to
  lower the guest's gas if that ever matters (Q27).
- **A commitment with column openings of the Ligero kind.** The verifier's work grows with the square root of the
  cells: at 2^32 cells a query would open tens of thousands of elements.
- **A hiding commitment.** Hiding the weights is not in scope (P-6).

## 3. How each operation is proved

### The pieces

| Piece | What it shows | Source of the idea |
|---|---|---|
| Matrix-product sumcheck | `Y = A * B` at one random point, from one evaluation of `A` and one of `B`; rounds: the logarithm of the inner dimension | Thaler 2013 |
| Zero-check | a relation of degree at most 4 between the cells of a tensor holds at every index; rounds: the logarithm of the tensor's size | the standard sumcheck with an equality polynomial |
| Lookup argument | every looked-up tuple is a row of a table; the prover commits only how often each row is used | LogUp (Haböck) checked by GKR (Papini and Haböck) |
| One table of ranges | 131,072 rows `(w, v)` with `v` below 2^w, for `w` from 0 to 16; a range check is one lookup, and the verifier evaluates the table itself | Sable's tagged table |
| Tables of the model | `EXP` and `GELU`, entries of the weights file, opened in `R` | the specifications' own tables |
| Table of exceptions | a small committed table of numbers below 2^63; a conditional lookup into it shows a rare value is not negative | this note |

### The gadgets

A gadget is the cells, lookups and relations of one operation on one element (derived; `model/stage4_b.py`,
`rounding`, `clamp`, `quantise`).

| Gadget | Cells | Lookups | What is committed |
|---|---|---|---|
| Rounding shift of a product, `rshr(Y * M, K - s)` | 5 | 5 | the four cells of `Y * M + half + 2^63`, one of them split at the shift. The shift differs by position, so which cell is split, and where, are values of the row |
| Clamp to a bound below 2^15 | 2 | 3 | the result plus the bound, looked up from both sides; a flag of three values |
| Clamp to a wider bound | 5 | 5 | the result plus the bound, and the bound less the result, two cells each; the flag |
| Clamp to int32 | 3 | 3 | the result plus 2^31 in two cells; the flag |
| Quantise (`SPEC-0003`, 4.4) | 6 to 7 | 8 to 9 | the rounding by the row's shift, the clamp, and a mark on the element that shows the shift is not too large |
| A score to its weight (softmax) | 18 | 17 | the score's rounding; whether it is outside the exp table; its distance from the row's largest; `e` and its lookup in `EXP`; the weight and the remainder of its division; a mark on the largest |
| A logit and the arg-max | 10 | 10 | the rounding, the int32 clamp, and the top logit less this one, less 1 for a smaller token id: not negative, in two cells |

A flag takes the values -1, 0 or 1 by the relation f^3 = f. With flag 0 the clamped value equals the value before;
with flag 1 or -1 it equals the bound, and one lookup into the table of exceptions shows the value before was at or
past the bound. Saturation is rare, so the table is small; its size is declared by the proof (Q33).

### GPT-2 124M, 512 + 512 tokens (derived)

| Operation | Times | Elements each | Cells an element | Lookups an element | Cells |
|---|---|---|---|---|---|
| Embedding: the token's row of `HEAD_W` and its `EMB_M`, each by a sumcheck over the vocabulary with the public tokens; the rounding; the clamp | 1 | 786,432 | 10 | 10 | 7,864,320 |
| LayerNorm and Quantise | 24 | 786,432 | 17 | 19 | 320,864,256 |
| Queries and keys (product 1) | 12 | 1,572,864 | 7 | 8 | 132,120,576 |
| Values (product 1) | 12 | 786,432 | 7 | 8 | 66,060,288 |
| Attention scores to weights (product 2) | 12 | 6,297,600 | 18 | 17 | 1,360,281,600 |
| Quantise of the mix (product 3) | 12 | 786,432 | 6 | 8 | 56,623,104 |
| Residual additions (products 4 and 6) | 24 | 786,432 | 10 | 10 | 188,743,680 |
| MLP hidden units (product 5, GELU, Quantise) | 12 | 3,145,728 | 18 | 21 | 679,477,248 |
| Values of a row (an allowance) | 12 | 1,024 | 352 | 352 | 4,325,376 |
| LayerNorm and Quantise before the head | 1 | 393,216 | 17 | 19 | 6,684,672 |
| Logits and the arg-max (product 7) | 1 | 25,731,584 | 10 | 10 | 257,315,840 |
| Counts of uses of the tables' rows | 14 | 2,097,152 | 1 | 0 | 29,360,128 |
| The exceptions (an allowance) | 14 | 1,048,576 | 4 | 4 | 58,720,256 |

In all 3,168,441,344 cells and 3,262,477,312 lookups: 16.2 cells for each of the 195,674,624 product results, where
M14 took 4. The scores of attention are 42.9 % of the cells.

### Gemma 3 270M, 512 + 512 tokens (derived)

| Operation | Times | Elements each | Cells an element | Lookups an element | Cells |
|---|---|---|---|---|---|
| Embedding | 1 | 655,360 | 10 | 10 | 6,553,600 |
| RMSNorm and Quantise | 36 | 655,360 | 17 | 19 | 401,080,320 |
| Queries: clamp, RMSNorm, rotation, rounding, clamp (product 1) | 18 | 1,048,576 | 27 | 28 | 509,607,936 |
| Keys: the same | 18 | 262,144 | 27 | 28 | 127,401,984 |
| Values (product 1) | 18 | 262,144 | 7 | 8 | 33,030,144 |
| Attention scores to weights, the 15 local blocks (product 2) | 15 | 1,573,888 | 18 | 17 | 424,949,760 |
| Attention scores to weights, the other 3 blocks | 3 | 2,099,200 | 18 | 17 | 113,356,800 |
| Quantise of the mix (product 3) | 18 | 1,048,576 | 6 | 8 | 113,246,208 |
| Second norms and residual additions (products 4 and 6) | 36 | 655,360 | 29 | 29 | 684,195,840 |
| MLP hidden units (product 5, GELU, the product of two, Quantise) | 18 | 2,097,152 | 35 | 38 | 1,321,205,760 |
| Values of a row (an allowance) | 18 | 1,024 | 504 | 504 | 9,289,728 |
| RMSNorm and Quantise before the head | 1 | 327,680 | 17 | 19 | 5,570,560 |
| Logits and the arg-max (product 7) | 1 | 134,217,728 | 10 | 10 | 1,342,177,280 |
| Counts of uses of the tables' rows | 24 | 2,097,152 | 1 | 0 | 50,331,648 |
| The exceptions (an allowance) | 24 | 1,048,576 | 4 | 4 | 100,663,296 |

In all 5,242,660,864 cells and 5,389,571,072 lookups. In a local block the scores of the positions before the
window are not proved at all: the specification computes them and does not use them, and the weight 0 it gives
those positions is part of the mask below. Today's check has to cover them (`SPEC-0004`, section 7).

### Operation by operation

| Operation | How |
|---|---|
| Matrix products | Thaler's sumcheck, the heads of a layer in one claim. A result `Y` is virtual: the relation that uses it leaves a claim on `Y` at one point, and the sumcheck turns that into one claim on the activations and one on the weights |
| Requantisation and the other roundings | the rounding gadget, with the fixed shifts of the norms, the rotation and the MLP of Gemma as its simpler case |
| Range | every cell, by the table of ranges |
| exp | the lookup `(zmax - z, e)` in `EXP`, or `e = 0` with the distance shown to be at least `n_exp` |
| Softmax's normalisation | the row's sum of `e` is one evaluation of the committed `e`; `inv` and its remainder are values of the row; each weight is `floor(e * inv / 2^46)` by its cells and a remainder |
| GELU | a flag of three values for the branch; the lookup `(g + half, value)` in `GELU` on the middle branch; the other two branches by a relation and an exception |
| LayerNorm and RMSNorm | LayerNorm's mean from one evaluation; the sum of squares by a sumcheck of degree 3; variance, shift, square root and reciprocal as values of the row with their inequalities; then two rounding gadgets an element |
| Causal mask and the window | the pairs of positions are cut into 16 squares of 256 by 256; the squares above the diagonal, or outside the window, are not committed (10 of 16 squares for a block that looks at every earlier position, 9 for a local block); inside a square on the edge a public mask, which the verifier evaluates, forces the cells of a masked pair to 0. Sable and FlashProve both cut attention into tiles this way |
| Residual additions | the wide clamp on the stream plus the layer's output; the stream is committed where it is clamped |
| Greedy choice | the arg-max gadget at each of the 512 positions that precede a reply token, with the top token's logit picked out by the public reply tokens |
| The 1,024 tokens | they are public: the verifier evaluates their indicator itself, twice for the embedding and twice for the arg-max, and no proof is needed that the prover used them |

### Packing

A tensor side that is not a power of two is cut by its binary digits into boxes (768 = 512 + 256; the vocabulary
50,257 into six), and the boxes are stacked without gaps. Three counts (derived):

| | No place wasted | Cut into boxes (as decided) | Every side padded |
|---|---|---|---|
| GPT-2 124M | 3,168,441,344 | 3,506,852,864 | 5,996,412,928 |
| Gemma 3 270M | 5,242,660,864 | 5,482,921,984 | 6,721,748,992 |

Boxes cost the verifier more evaluation claims and save the card up to 1.7 times the cells. The first slice pads;
the full requests use boxes (Q32).

### Lookup arguments and pieces

One lookup argument covers one block, cut in two where a block has more than 2^28 lookups: 14 arguments for GPT-2
124M and 24 arguments for Gemma 3 270M, whose head alone takes 6. An argument of 2^28 lookups holds 25.8 GB on the
card (an assumption of 96 bytes a lookup), which the L40S holds beside the cells. The piece is fixed by the smaller
card so that the proof has one format on both. Since the plan of roadmap items 14 and 15 (section 12) the proof names
its piece, so that the laptop's CPU proves the same request with smaller ones and one guest program verifies both.

## 4. What stays plain guest code, and the verifier's gas

Every operation of the forward pass is in the tensor proof: the proof covers all of `SPEC-0003` and `SPEC-0004`,
sections 4. What the guest does as ordinary code on SP1 as released, with SP1's precompiles for SHA-256 and
Poseidon2 (derived from M14's unit costs; a round of degree 6 is projected from M14's degrees 2 and 3):

| Guest code | GPT-2 124M, PGU | Gemma 3 270M, PGU |
|---|---|---|
| Matrix-product sumchecks | 507,395 | 760,780 |
| Sums of squares of the normalisations | 471,060 | 2,023,009 |
| Zero-checks | 5,714,985 | 9,160,730 |
| Lookup arguments | 5,735,793 | 9,832,787 |
| Evaluation claims | 4,520,657 | 6,648,209 |
| Batching sumchecks | 36,822 | 38,694 |
| The two openings | 24,071,304 | 27,544,146 |
| The tokens in the embedding and the arg-max | 4,775,824 | 5,337,685 |
| The claim read and committed | 65,438 | 65,438 |
| The proof's input rows left out of SP1's report | 8,387,608 | 9,802,947 |
| **In all** | **5.43 x 10^7** | **7.12 x 10^7** |
| The proof read by the guest | 6.05 MB | 7.07 MB |
| At the rate of M12's full request on its third machine (projected, if proving time follows prover gas) | 6.25 s | 8.10 s |

Two of these rows are not the verifier: the tokens and the claim. The guest hashes no weights (section 5).

This is 3.0 times M14's larger figure for GPT-2 124M. M14 counted 4 cells a product result and one opening cost at
rate 1/4; this design has 16.2 cells a result, zero-checks M14 did not have, and 203 queries. It is 5.5 times
under D-024's line for GPT-2 124M and 4.2 times for Gemma 3 270M.

**SP1's own part of a request** is then the smallest compressed proof, 1.606 s on M12's third machine (measured), plus
the verifier's gas at that machine's rate: 7.85 s for GPT-2 124M and 9.71 s for Gemma 3 270M (projected). With M14's two
figures the same sum was 2.6 to 3.7 s for GPT-2 124M; this design's counts more than double it. On an H200 SP1's
smallest proof was not measured when this was written (Q28); milestone M16 measured it (section 7). With the verifier's
gas derived again from the slice's units (below), with one instance a lookup argument, SP1's own part is 13.73 s for
GPT-2 124M and 17.49 s for Gemma 3 270M; section 7 uses these.

### Derived again from the slice's units (M15)

The slice's guest measured the units this section priced from M14, and the ones M14 did not have
(`model/m15_slice.py`; section 8): rounds of degree 2, 3, 5 and 6, a Merkle path, a multiply-add, a fold, the leaf of
a row and the leaf of a pair. In M15 one unit that M14 had measured was over twice M14's: the multiply-add, 2.37
times, because M15's verifier reduced each product, where M14's inner product reduces once at its end. That was a
choice of the build, and it met the stop rule of section 8 on units. A fold is 3.54 times the two multiply-adds this
section priced it at. M14 measured no fold, so this is not a unit of that rule: it is this note's price, which was
wrong. A fold in the extension is a product in the extension and a product by an element of the base field, about
six reduced products. Section 8 gives every unit measured.

**After Q34** (7 Dec 2026). The slice's verifier now sums a row's combination once and hashes a row with one update
of SHA-256, and its exit test was run again
([`../research/runs/M15-q34-rerun.md`](../research/runs/M15-q34-rerun.md)). The multiply-add measured 55.2 PGU,
1.61 times M14's; the leaf of a row of 256 elements 28,980.5, 1.11 times its price. The fold did not change. Until
Q35 the gas below was derived from these units and from the stages of the guest run again.

**After Q35** (8 Dec 2026). The slice's lookup argument is one tree of fractions over every lookup and every row of
the four tables, where it was 25 trees, and its batching shares between claims the products over the high variables
of its point (section 8; Q35). The exit test was run again
([`../research/runs/M15-q35-rerun.md`](../research/runs/M15-q35-rerun.md)): no unit moved by more than 0.5 % of
itself, the lookup stage measured 0.53 times what it did after Q34 at both sizes, and the batching stage 0.82 times.
The gas below is derived from the units and the stages of that run, and section 7 takes the prover's counts from it.

The gas is then derived again (`model/stage4_b.py`, section 4):

- the openings are counted as the slice's verifier makes them (two rows of the codeword a query, a pair for each of
  the h - 1 folded codewords) and priced with the measured units;
- the lookup arguments are counted as the slice's verifier runs one and priced from what its lookup stage measured
  (below);
- the other items are this section's counts priced with M15's rounds and multiply-add, and each is then multiplied
  by its stage's measured-over-priced figure from the slice's guest, where that is above 1, the larger of its
  figures at the slice's two sizes. This assumes that the work a count leaves out grows as the count does.

| Stage of the slice's guest | Measured over priced |
|---|---|
| The claim read and committed | 7.72 |
| Zero-checks | 0.35, so 1 is taken |
| Matrix-product sumchecks, and the sums of squares | 1.00 |
| Batching sumchecks and evaluation claims, and the tokens | 2.13 |
| Openings | 1.11 |
| The proof's input rows | 1.05 |

**The lookup arguments.** This section counted a lookup argument by its rounds alone. The slice's verifier does
more, and what it does more grows with another count. A lookup argument checks one or more **instances**: an
instance is one tree of sums of fractions. The verifier goes through the layers of the largest instance. Layer k has
one sumcheck of k rounds for all the instances, and then, for every instance that has that layer, four values that
the guest reads, takes into the transcript and combines (`crates/tensor/verify/src/verifier.rs`, `gkr`). One instance
at one layer is called an **instance-layer** here.

Until Q35 the slice's argument had 25 instances, one for each lookup column of a domain and one for each table's own
side ([`../research/runs/M15-q34-rerun.md`](../research/runs/M15-q34-rerun.md)):

| The slice's lookup stage before Q35 (measured; 25 instances at both sizes) | 16 positions | 1,024 positions |
|---|---|---|
| The stage, PGU | 831,652 | 1,140,029 |
| Its rounds of degree 3 | 136 | 231 |
| The rounds' share of the stage, at the measured 1,112.7 PGU a round | 18 % | 23 % |
| Its instance-layers | 292 | 394 |
| Measured over its price by rounds alone | 3.25 | 2.72 |

The rounds are under a quarter of the stage, and the slice has the same 25 instances at both sizes, so its
measured-over-priced figure cannot say how the cost grows with the instances. Two sizes give two unknowns: 1,987 PGU
an instance-layer and 100,129 PGU fixed an argument (derived; a line through two points has no error to show). The
stage's calls of Poseidon2 agree with the count: three a round, three an instance-layer, and under 100 more at each
size.

Since Q35 the argument is one instance: the 25 sets of leaves are segments of one tree, each at a place that is a
multiple of its length, and a tag on the denominators tells the four tables apart (section 8). Its layers are its
instance-layers:

| The slice's lookup stage since Q35 (measured; one tree) | 16 positions | 1,024 positions |
|---|---|---|
| The stage, PGU | 443,351 | 604,668 |
| Its rounds of degree 3 | 210 | 325 |
| The rounds' share of the stage, at the measured 1,113.8 PGU a round | 53 % | 60 % |
| Its layers | 21 | 26 |
| Measured over its price by rounds alone | 1.73 | 1.44 |
| One tree, predicted by the line of the 25 instances (derived) | 375,520 | 513,413 |
| Measured over predicted | 1.18 | 1.18 |

The line of the 25 instances spread over their instance-layers the work that each layer does once: its two
challenges, and the equality polynomial of its point, one factor a round. In one tree each layer has one instance,
and that work is the layer's own, so the tree costs 1.18 times what that line predicted for it. As a line of its own,
6,646 PGU a layer and 69,882 PGU fixed (derived: two sizes, two unknowns); the stage's calls of Poseidon2 agree, three
a round and three a layer, and under 100 more. A full request's lookup arguments are priced as their rounds at the
measured round, their instance-layers at the line of their form, and the fixed part once an argument. In the form of
one tree an argument, each tree also holds a segment for each lookup column of each box, 6,766 for GPT-2 124M and
8,471 for Gemma 3 270M, where the slice's holds 25, whose work at the leaves is in the fixed part: each segment beyond
25 an argument is priced at three of M15's folds, for its two products at the leaves and its share of the factors
over the high variables (an assumption, `SEGMENT_FOLDS` in the script; a full request's verifier will measure it).

How many instance-layers a full request has depends on the form (projected: no verifier of a full request exists):

| Form of a full request's lookup arguments | GPT-2 124M: instance-layers | lookup arguments, PGU | in all, PGU | of D-024's line | Gemma 3 270M: instance-layers | lookup arguments, PGU | in all, PGU | of D-024's line |
|---|---|---|---|---|---|---|---|---|
| One instance an argument: a tree over all the argument's leaves, as section 3 counts the arguments, and as the slice's verifier runs its own since Q35 | 392 | 14,146,846 | 1.05 x 10^8 | 0.35 | 672 | 21,975,572 | 1.40 x 10^8 | 0.47 |
| The slice's form before Q35, all through: every side padded, and an instance for each lookup column of each domain | 32,841 | 71,334,049 | 1.70 x 10^8 | 0.57 | 84,195 | 179,079,251 | 3.04 x 10^8 | 1.01 |
| The slice's verifier before Q35, on this design's boxes: an instance for each lookup column of each box | 126,291 | 256,642,981 | 3.59 x 10^8 | 1.20 | 156,046 | 321,845,659 | 4.54 x 10^8 | 1.51 |

The table below and the estimate of section 7 take the first form. It is the form section 3 describes, and the one
the slice's verifier runs since Q35; no verifier of a full request is built, and the form is not shown to be the
least a verifier can do. The other two are what the slice's code gave before Q35, priced with the line of the 25
instances: with every side padded Gemma 3 270M is over D-024's line, and with boxes both models are.

| Guest code, derived again, with one instance a lookup argument | GPT-2 124M, PGU | Gemma 3 270M, PGU |
|---|---|---|
| Matrix-product sumchecks | 635,766 | 953,258 |
| Sums of squares of the normalisations | 557,737 | 2,395,251 |
| Zero-checks | 7,739,870 | 12,406,481 |
| Lookup arguments | 14,146,846 | 21,975,572 |
| Evaluation claims | 14,409,539 | 21,062,871 |
| Batching sumchecks | 97,745 | 102,715 |
| The two openings | 42,136,471 | 51,457,206 |
| The tokens in the embedding and the arg-max | 16,354,108 | 18,278,121 |
| The claim read and committed | 504,901 | 504,901 |
| The proof's input rows left out of SP1's report | 8,758,454 | 10,508,989 |
| **In all** | **1.05 x 10^8**, 1.94 times the figure above | **1.40 x 10^8**, 1.96 times |
| The proof read by the guest | 6.04 MB | 7.24 MB |

In this form the gas is 2.8 times under D-024's line for GPT-2 124M and 2.1 times for Gemma 3 270M, and the stop
rule of section 8 on the full request's gas is not met. In the forms of the slice's code before Q35 it is met: for
Gemma 3 270M with every side padded, and for both models with boxes. On 8 Dec 2026 the maintainer decided that the
line does not stop roadmap items 14 and 15: the gas is recorded with its form (`../plan/DECISIONS.md`, D-025).

**The batching.** The cheaper multiply-add of Q34 priced the slice's batching stage lower, while that stage's code
kept the reduction of each product, so its measured-over-priced figure rose from 2.06 (M15's record) to 2.59. The
slice's verifier then multiplied over the high variables of its point once for every claim; since Q35 it computes
those factors once for all the claims, each from the one before it in the order of their places, and the figure is
2.13. This section counts three multiply-adds a claim, times that figure. A full request has many more claims on
the segments of a tree, which can share more of that work; no figure is derived for that here.

Before 8 Dec 2026 this section priced a lookup argument by its rounds, times the 3.25 of the slice's stage, and
gave 1.20 x 10^8 PGU for GPT-2 124M and 1.64 x 10^8 for Gemma 3 270M. Both records of M15 quote those figures, and
M15's own units had given 1.34 x 10^8 and 1.83 x 10^8 (`../research/log.md`, 8 Dec 2026). Before Q35, the same day,
it priced one instance an argument with the line of the 25 instances, and gave 1.06 x 10^8 PGU for GPT-2 124M and
1.40 x 10^8 for Gemma 3 270M; in the slice's two forms, 1.75 x 10^8 and 3.66 x 10^8, and 3.12 x 10^8 and 4.63 x
10^8. Those figures are replaced.

## 5. The model commitment (Q29)

Today's programs hash the whole weights file with SHA-256 inside the guest for every request (D-009). Kept in build
B that alone is 1.80 x 10^9 PGU a request for GPT-2 124M (projected, M14), over D-024's upper line.

**Decision.** In build B the guest does not see the weights. It checks an opening against `R`. This is the
direction D-025 gave (its second condition), written out.

- `H` is the SHA-256 of the weights file, as D-009 has it: 32 bytes, checked with `sha256sum`.
- `R` is the root of the weights' commitment of section 2: 32 bytes. It is a function of the file and of the
  commitment's parameters, with no secret and no randomness, so anyone with the file recomputes it. For the first
  slice's arrays, `tensor root WEIGHTS` (`crates/tensor-host`) does so: it checks the file with `crates/model`, lays
  the arrays out as the slice's `id` says and commits them with SP1's own Poseidon2, so that no constant of the
  permutation is written in this repository. M15's exit test shows that the `R` it computes is the `R` of both
  proofs and of the guest's public values. The slice's `id` and `R` are a test program's; those of the first
  recorded program of build B stay open (`SPEC-0001`, section 10).
- `id` names the commitment and its version: its parameters and the order in which the file's arrays are laid out.
- For each model the three are published together.
- The model commitment in a claim of build B is `R`. The guest verifies the tensor proof against it. The guest is
  the verifier of one commitment and one layout, so `id` is fixed by the program and its verifying key.

**What a proof of build B then states about the model:** the reply is the greedy reply of the integer model whose
arrays `R` commits to. It states nothing about `H`. That `R` and `H` are of one file is checked outside the proof,
by computing both from the file, once per model; whoever has no file relies on whoever published them. `R` is
defined only for a valid file (`SPEC-0003`, section 5.3): the ranges the proof relies on for weights are the file's
validity rules, and whoever computes `R` checks them.

The new claim is written into [`SPEC-0001`](../specs/SPEC-0001-claim.md), section 10, marked "for build B": the
encoding of today with a new version number and `R` in the place of the SHA-256. The two recorded programs keep
D-009 and their claims until build B lands.

## 6. The card rule

The rule of D-025: work that grows with the model runs on the card as exact 8-bit integer matrix products or as
passes bound by memory speed; hashing and CPU work stay small; the size of a piece follows the card's memory.

| Part of the prover | Where it runs | Why |
|---|---|---|
| The model's own matrix products, to make the cells | tensor cores, INT8 | weights are int8 and activations two bytes; the sums are exact in 32 bits |
| A matrix-product sumcheck: a vector of field elements times an integer matrix | tensor cores, INT8 | the field elements are cut into bytes, the tensor cores sum the byte products exactly in 32 bits, and the sums are joined modulo p. FlashProve's kernels do this; TensorZKP describes it for general proofs. At most 65,536 terms a sum |
| The first rounds of a sumcheck over cells | tensor cores, INT8 | the cells are small integers, so a round is a product of byte matrices (FlashProve; the small-value sumcheck of Bagad, Domb and Thaler) |
| Encoding a column (a number-theoretic transform) | integer lanes, and memory | 64-bit modular multiplications; not a matrix product |
| Hashing the codeword | integer lanes | SHA-256 is 32-bit operations; 16 bytes a cell |
| Later rounds of zero-checks, and the layers of the lookup arguments | integer lanes, and memory | arithmetic in the extension on tables that halve; each pass is bound by how fast memory moves |
| The transcript, the top of the tree, assembling the proof | CPU | work the size of the proof, megabytes |

Two consequences. First, cells are 16 bits and not bytes: byte cells would double the cells, and so the encoding,
hashing and lookups, to save a split into two byte digits on tensor cores that this design leaves almost idle.
Second, the limiting lanes differ by card: on the L40S memory speed, on the H200 the integer lanes, since the
H200 has fewer multiprocessors at a lower clock than the L40S, so lower integer rates, while its memory is
5.6 times faster.

## 7. A first estimate of the tensor prover's time (Q26)

**Projected.** No tensor prover exists for a card. The work a unit comes from the slice's CPU prover (milestone M15),
whose counts predict no card's time.

### How it is built

1. *Counts* (derived): the cells and lookups of section 3.
2. *Work a unit* (measured): the CPU prover's own counts for one proof of the slice at 1,024 positions (M15's exit
   test, step 4, in its run after Q35, where the lookup argument is one tree; `model/m15_slice.py`), by kind of
   operation:
   - for the witness and the zero-checks, per cell;
   - for the lookup arguments, per leaf;
   - for the batching and the openings, per element committed;
   - for the openings' folded codewords, per element of a column;
   - for the commitment, its structure, which the counts follow for the request at both sizes and for `R`: exactly
     h + 1 butterflies and h/2 additions an element committed, and each row in whole blocks of SHA-256; within a
     few calls, three calls of Poseidon2 a row.

   The counts at 16 positions follow from these within a few per cent, except the witness's and the zero-check's,
   which follow the product's results rather than the cells (`model/m15_slice.py` prints each).

   | A unit of work | Goldilocks multiplications | Goldilocks additions | Multiplications in the extension | By an element of Goldilocks | Additions in the extension | Calls of Poseidon2 |
   |---|---|---|---|---|---|---|
   | The witness, a cell | | 2.18 | 5.27 | 0.15 | 9.48 | |
   | A zero-check, a cell | | | 33.26 | 0.45 | 54.71 | |
   | The lookup argument, a leaf | | 0.01 | 38.78 | 0.08 | 57.50 | |
   | The batching, an element committed | | 0.50 | 5.45 | 0.50 | 13.45 | |
   | An opening, an element committed | | | | 3.00 | 3.00 | |
   | An opening, an element of a column | 2.01 | | 8.00 | 2.00 | 20.00 | 3.00 |

   They replace what the script assumed before the slice (`COST`; the script at commit d5f13a7). A leaf of the
   lookup argument is a lookup or a row of a table; the assumption was a lookup's. A leaf of the tree costs more than
   a leaf of the 25 instances did before Q35, 29.87 multiplications and 42.21 additions in the extension: the tree's
   table of the equality polynomial spans each whole layer, and the prover computes the leaves left over too (section
   8).

   | | Assumed before | Counted |
   |---|---|---|
   | Multiplications in the extension a cell, over a zero-check | 16 | 33.26 |
   | Multiplications in the extension a lookup (Papini and Haböck's figure for a term of their sum) | 43 | 38.78 |
   | Additions in the extension a lookup | 29 | 57.50 |
   | Calls of Poseidon2 a row of the codeword | 2 | 3.00 |
   | Additions an element committed, before its encoding (the values turned into coefficients) | 0 | 12.00 |
   | Multiplications in the extension a cell, in the witness (the prover checks its relations at each element) | 0 | 5.27 |
   | Multiplications in the extension an element committed, in the batching (five of its rounds were on the tensor cores) | 0 | 5.45 |
   | Multiplications in the extension an element of a column, in an opening (only a second encoding was counted) | 0 | 8.00 |

   A CPU does not count everything, and what it leaves stays an assumption (`BYTES` and `DIGITS` in the script):
   - the bytes moved, among them 400 a lookup and four passes over an encoding;
   - the shifts and masks that cut values into cells;
   - the products the tensor cores take. The CPU prover's count confirms what they are given for a matrix product:
     one product by an element of the extension a weight and an activation.
3. *Instructions a unit of integer work* (assumptions, `MIX` in the script), each kind of instruction at its own
   rate (point 4). A Goldilocks multiplication is 24 instructions: its 64 x 64-bit product is eight 32-bit
   multiplies, two plain and six that carry, then 16 additions and subtractions with carry; at the rates below it
   takes 0.47 cycles of a multiprocessor. A multiplication in the extension is three of those and seven additions,
   1.84 cycles: Karatsuba's form, an assumption for a card (the CPU prover's schoolbook form takes four products and
   two additions, 104 instructions against 100). SHA-256 is the operations its specification (FIPS 180-4, section
   6.2.2) counts: 2,296 operations a block of 64 bytes, 600 additions, 672 rotations and shifts, 1,024 logical
   operations, 31.2 cycles, a rotation taken as one instruction at the rate of a shift. The other kinds are in the
   script.
4. *Rates* (asserted; `research/evidence/stage4-b-readings.md`), here called the peak rates. Memory and the tensor
   cores are the datasheets'. The integer lanes' are NVIDIA's table of instruction throughput (CUDA C++ Best
   Practices Guide, section 12.1.1, Table 5: results a clock cycle a multiprocessor, the same for the L40S's
   compute capability 8.9 and the H200's 9.0), times the card's multiprocessors and clock: 128 for 32-bit integer
   additions; 64 for extended-precision additions, multiplies and multiply-adds, shifts and logical operations;
   32 for extended-precision multiply-adds.

   | | L40S | H200 |
   |---|---|---|
   | Memory | 48 GB at 864 GB/s | 141 GB at 4.8 TB/s |
   | INT8 on the tensor cores, without sparsity | 733 x 10^12 operations a second | 1,979 x 10^12: the datasheet prints only 3,958 with sparsity; half is taken, as NVIDIA's H100 whitepaper prints for the same figures |
   | Single precision | 91.6 x 10^12 | 67 x 10^12 |
   | Multiprocessors and clock | 142 at 2,520 MHz: the datasheet's 18,176 CUDA cores at 128 a multiprocessor (NVIDIA's Ada whitepaper); the datasheet prints no clock, so it is derived from the single-precision rate | 132 at 1,980 MHz, the H100 SXM5's (NVIDIA's H100 whitepaper, Table 3): the datasheet prints neither, so this is an assumption; with the table they give 66.9 x 10^12 in single precision against the datasheet's 67 |
   | 32-bit integer additions | 45.8 x 10^12 a second | 33.5 x 10^12 |
   | Extended-precision additions, multiplies and multiply-adds, shifts, logical operations | 22.9 x 10^12 | 16.7 x 10^12 |
   | Extended-precision multiply-adds | 11.4 x 10^12 | 8.4 x 10^12 |

5. *The time at the peak rates* is the work over the rates. No program reaches these rates; it is a floor.
6. *The estimate* is that floor over the share of the peak rates the prover reaches. That share is unknown.
   One measured share stands beside it: the serving runs of M12's third machine did the model's multiply-adds at
   2.43 % (GPT-2 124M) and 2.94 % (Gemma 3 270M) of the L40S's datasheet rate in bfloat16 (derived from the
   measured serving time). It is a share of another kind of work, floating-point products on the tensor cores, and
   serves only as a mark on the scale. Three shares are shown: that one, three times it, and a third of it.

### The estimate

Run again on 8 Dec 2026, after Q35, with the slice's counts (point 2), Part 1's integer rates (point 4) and SP1's own
part derived again from the slice's units and stages, with one instance a lookup argument (section 4).

| | GPT-2 124M, L40S | Gemma 3 270M, L40S | GPT-2 124M, H200 |
|---|---|---|---|
| Serving, GPU-seconds a reply | 0.026460 (measured, M12) | 0.039085 (measured, M12) | 0.013806 (asserted: the inference-proofs benchmark, release v1.0, its run of 9 Dec 2026 in 32-bit floats; not reproduced) |
| 10,000 times serving | 264.6 s | 390.8 s | 138.1 s |
| Tensor proof at the peak rates (a floor) | 4.97 s | 7.94 s | 3.40 s |
| of which memory, integer lanes, tensor cores | 2.86, 2.10, 0.001 s | 4.61, 3.32, 0.001 s | 0.52, 2.88, 0.000 s |
| SP1's own part (section 4, derived again, one instance a lookup argument) | 13.73 s | 17.49 s | 13.73 s, the L40S's figure: not measured on an H200 |
| Share of the peak rates that meets 10,000 times | 1.98 % | 2.13 % | 2.73 % |
| Share that meets 20,000 times | 0.96 % | 1.04 % | 1.29 % |
| At three times the serving run's share | 68 s, 3,094 times | 90 s, 2,751 times | 47 s, 4,369 times |
| At the serving run's share | 204 s, 8,246 times | 270 s, 7,359 times | 140 s, 11,118 times |
| At a third of it | 613 s, 23,700 times | 810 s, 21,182 times | 419 s, 31,366 times |

In the last three rows the seconds are the tensor proof alone and the multiple includes SP1's part. The shares are
7.29, 2.43 and 0.81 % for GPT-2 124M and 8.82, 2.94 and 0.98 % for Gemma 3 270M. The H200 column uses the L40S's
serving share, since no serving run of this project was made on an H200. Gemma 3 270M on an H200 is not estimated:
no serving time of it on that card is known here.

Before the slice, with the assumptions of point 2, the same table gave 6,988, 6,273 and 10,759 times at the serving
run's share (this note at commit d5f13a7). The counts raise every figure. The zero-checks do twice the multiplications
a cell that were assumed. The batching and the openings do work in the extension that was not counted. SP1's own
part nearly doubles, because the verifier's gas derived again does (section 4). Before Q35, with the prover's counts
of the 25 instances and SP1's own part of 13.81 s and 17.54 s, this table gave 7,987, 7,118 and 14,102 times at the
serving run's share, and needed 1.91 %, 2.05 % and 3.58 % for the goal. Those figures are replaced: the tree's prover
counts more a leaf, and SP1's part is a little less. Until 12 Dec 2026 the H200's column divided by the benchmark's
serving time of its run of 4 Dec 2026, which served the model in bfloat16: 0.010218 GPU-seconds a reply. Its run of 9
Dec 2026 serves it in 32-bit floats, the precision of the model's release, and replaced it that day, 1.351 times as long
(`python3 -I model/m27_card.py`). The column above divides by the new time, so its multiples are that much lower and its
shares lower too; the earlier figures of this paragraph divide by the old.

**The same in the forms of the slice's code before Q35** (projected; section 4). The form of the lookup arguments moves SP1's
own part, through the verifier's gas. With every side padded it also moves the tensor proof: the padded places are
committed and looked up, 1.71 times the cells for GPT-2 124M and 1.23 times for Gemma 3 270M.

| At the serving run's share | GPT-2 124M, L40S | Gemma 3 270M, L40S | GPT-2 124M, H200 |
|---|---|---|---|
| One instance a lookup argument (the table above) | SP1's part 13.73 s, 8,246 times | 17.49 s, 7,359 times | 13.73 s, 11,118 times |
| The slice's form before Q35, every side padded | SP1's part 21.12 s, 13,934 times | 36.24 s, 9,386 times; the gas is over D-024's line | 21.12 s, 18,641 times |
| The slice's verifier before Q35, on this design's boxes | SP1's part 42.96 s, 9,351 times; the gas is over D-024's line | 53.23 s, 8,273 times; the gas is over D-024's line | 42.96 s, 13,235 times; the gas is over D-024's line |

**Reading it.** The estimate does not rule build B out on either card. It is not over 20,000 times serving on both
cards even at its best, which was the condition of item 9's stop rule: the three shares give from 2,751 to 31,366
times. It is not over 20,000 times on both cards at the serving run's share either, which is section 8's: 8,246,
7,359 and 11,118 times with one instance a lookup argument. No figure is over 20,000, in this form or in the slice's two
earlier ones. It does not show that build B meets 10,000 times.

- **On the L40S.** Build B meets the goal if its prover reaches 1.98 % of the peak rates for GPT-2 124M and 2.13 %
  for Gemma 3 270M. It misses 20,000 times below 0.96 % and 1.04 %. The serving run's share is above the first; a
  third of it falls under the second for both models.
- **On the H200.** The prover needs 2.73 % for the goal and 1.29 % for 20,000 times. The serving run's share of the
  L40S, 2.43 %, gives 11,118 times, over the goal; a third of it gives 31,366 times. The H200 needs the larger share
  because its integer lanes, slower than the L40S's, are 85 % of its floor, against 42 % on the L40S. SP1's own part
  is 13.73 s of its budget of 138.1 s.

The three shares are assumptions, not bounds: a first GPU prover can reach less. Each multiple above is of one
request proved alone, on 512 + 512 tokens, and stands on the form of the lookup arguments named beside it.

Where the time goes at the peak rates, GPT-2 124M on the L40S:

| Part | Share of the time |
|---|---|
| The lookup arguments | 44.9 % |
| The batching and the openings | 18.1 % |
| Zero-checks | 16.8 % |
| Encoding | 13.5 % |
| Hashing | 3.4 % |
| The forward pass and its cells | 3.2 % |

The tensor cores are nearly idle. The work that grows with the model is mostly passes over memory on the L40S, and
integer instructions on the H200.

**One more reading, from this repository's own record.** SP1 prices its own prover's work as prover gas, three for
a cell of its tables and one for a constraint, over 191 (`model/m13_precompile.py`). Priced the same way, build B's
cells and relations are 6.40 x 10^7 PGU for GPT-2 124M and 9.94 x 10^7 for Gemma 3 270M, which at the measured rate
of M12's full requests on the third machine is 7.4 s and 11.3 s (projected, if a cell of build B cost the prover
what a cell of SP1's tables costs). It reads low: build B's elements are twice as wide. It is a check of the order
of magnitude from a rate measured on the same card, and it compares no two provers.

### What would change it

| If | Then |
|---|---|
| the work a cell is twice what the slice's prover counted | every time doubles; the shares needed double |
| integer work takes other instructions than `MIX` assumes, for example a Goldilocks multiplication with fewer extended-precision multiply-adds | the integer lanes' time follows: 85 % of the H200's floor, 42 % of the L40S's |
| the prover does not check its own relations in the witness, as the CPU prover does | the witness's 5.27 multiplications in the extension a cell go |
| the full request's zero-checks are of degree 6, as section 4 counts them, where the slice's is of degree 5 | the zero-checks' work a cell grows, by about 7/6 if it follows the points a round is evaluated at; not applied |
| the cells are cut to the weights file at hand | fewer cells: the counts above allow every valid file, with shifts from 1 to 62; a real file's shifts leave most values far narrower (Q31) |
| the codeword is kept on the H200, which has the memory | the second encoding goes |
| lookups are batched so that fewer bytes move a lookup | the largest term falls |
| rate 1/4 | 1.31 x the time at the peak rates |

### Timed on two cards: milestone M16

Roadmap item 13 timed the passes on one L40S and one H200 on 7 Dec 2026 (UTC)
([`../research/runs/M16-cards.md`](../research/runs/M16-cards.md)): the bench of `crates/tensor-gpu`, each pass checked
bit for bit on the card against the host's code before it was timed. `python3 -I model/m16_cards.py` takes each part
of this section's estimate again from the time the bench measured for its unit, times the same counts. What the bench
does not time, the witness's other operations and the lookups' bytes, stays at the serving run's share of the card's
peak rates, which is an assumption and not a bound. SP1's own part takes the smallest proof measured on each machine.

| GPT-2 124M's full request, one instance a lookup argument | The L40S | The H200 | Grade |
|---|---|---|---|
| The tensor proof; of it, not timed | 15.57 s; 5.750 s | 13.33 s; 6.394 s | projected |
| SP1's smallest proof on the machine | 1.788 s; the control, 1.113 times M12's third machine | 2.669 s; no control | measured; the ratio derived |
| SP1's own part; in all | 13.91 s; 29.48 s | 14.79 s; 28.12 s | projected |
| The multiple of serving; with every side padded; with boxes | 1,114; 1,811; 2,219 times | 2,037; 3,258; 4,154 times | projected |

The tensor proof is far shorter than this section's estimate at the serving run's share, since the units the bench
measured take less time than that share gave them. SP1's own part, priced in section 4, is now about half of each
total, so the verifier's gas moves the multiple as much as the passes do. Gemma 3 270M on the L40S: 1,046, 1,659 and
1,960 times in the same three forms (projected). These are the script's figures since Q35, with SP1's part derived
from the slice's stages after it; M16's record gives 1,117 and 2,760 times for GPT-2 124M, from the gas derived
before Q35. B's stop rule (D-025), over 20,000 times serving on
every card timed, is not met. No full request was proved: each pass ran alone, on synthetic input, once on each card;
a whole request on a card is roadmap item 14.

## 8. The first slice: milestone M15

**What is proved.** Product 5 of block 0 of GPT-2 124M and what follows it, to the output of GELU, on `T` positions:

```
Y[t][i] = sum_j a[t][j] * FC_W[i][j]                                 one matrix product, 3,072 x 768
g[t][i] = clamp( rshr(Y[t][i] * FC_M[i], FC_K - s[t]) + FC_B[i], -2^24, 2^24 )
u[t][i] = Gelu(g[t][i])                                              one table
```

Given: the activations `a` (768 a position, each within 16,383) and their shifts `s`, committed by the prover. The
weights `FC_W`, `FC_M`, `FC_K`, `FC_B` and the table `GELU` are committed once, with root `R`. The statement is that
the committed `u` is what `SPEC-0003`, sections 4.5, 4.7 and 4.8 (steps 2 and 3), give for the committed `a` and
`s` and the weights of `R`. It uses every piece of section 3 except the softmax and the arg-max: a matrix-product
sumcheck, the rounding with a shift that differs by position, a wide clamp with exceptions, a table of the model
with three branches, the table of ranges, a zero-check, a lookup argument, two commitments, the batching sumcheck
and two openings.

**Sizes.** The predictions were derived before the slice was built. They count the places used, as boxes would
(section 3; at these shapes boxes waste no place), although this section first said they padded every side. The
"as built" rows are measured from the layout of `crates/tensor` and from the guest.

| | 16 positions | 1,024 positions |
|---|---|---|
| Product results | 49,152 | 3,145,728 |
| Cells, predicted | 917,824 | 42,225,664 |
| Cells, as built | 1,016,053 | 55,735,333 |
| Lookups, predicted | 717,120 | 45,895,680 |
| Lookups and rows of the tables, as built | 1,097,781 | 60,965,925 |
| Verifier in the guest, predicted from M14's unit costs | 2.01 x 10^7 PGU | 2.35 x 10^7 PGU |
| Verifier in the guest, measured, with the proof's input rows SP1's report leaves out (derived) | 2.73 x 10^7 PGU | 3.19 x 10^7 PGU |
| The proof, as built | 3,466,520 bytes | 4,100,680 bytes |

The guest measured 1.36 times the prediction at both sizes.

As built, the slice pads every side to a power of two: the product's 3,072 rows to 4,096 and the activations' 768
to 1,024. Every padded place is committed and looked up, so the cells and lookups as built are more than the places
the prediction counted. For the same reason `R` has 2^23 elements and not the 2^22 counted: its layout pads `FC_W`
to 4,096 x 1,024, and its `id` says so. The matrix product has 10 rounds and then its two final values, which
M14's count prices as an eleventh round.

The guest's gas by stage, measured in SP1 6.10.0's executor with gas estimation on, the guest stopped after each
stage (PGU):

| Stage of the guest | 16 positions | Over predicted | 1,024 positions | Over predicted |
|---|---|---|---|---|
| The claim read and committed | 9,681 | 7.71 | 9,681 | 7.71 |
| Lookup arguments | 831,653 | 3.83 | 1,140,030 | 3.20 |
| Zero-checks | 56,065 | 0.48 | 70,627 | 0.43 |
| Matrix-product sumchecks | 8,175 | 1.19 | 8,574 | 1.25 |
| Batching sumchecks and evaluation claims | 209,427 | 3.62 | 229,860 | 3.57 |
| Openings | 21,345,588 | 1.46 | 24,726,408 | 1.45 |
| The proof's input rows left out of SP1's report (derived) | 4,809,570 | 0.96 | 5,689,425 | 0.96 |

Why the stages differ from the prediction:

- **The openings** are most of the gas. They are 1.46 times their prediction because three of their units cost more
  than they were priced (the units, below): a fold, the multiply-add, and the leaf of a short row.
- **The lookup arguments.** The prediction counted their rounds. At each layer, for each of the 25 instances that
  still has one, the build's verifier also reads four values, takes them into the transcript and combines them.
  Since Q35 there is one instance, a tree, and the stage measures 0.53 times what it did (section 4).
- **The zero-checks.** The build has one zero-check over all the relations, of log2(T) + 12 rounds of degree 5.
  The prediction counted one a domain, with more rounds, of degree 6.
- **The batching and the evaluation claims.** At the build's points an `eq` multiplies two elements of the
  extension, twice a variable. The prediction priced each variable as one multiply-add by an element of the base
  field.
- **The claim.** The transcript's first hash also takes the layout's `id`, which the prediction did not count. The
  stage is 9,681 PGU at both sizes.

**What is built.** A prover and a verifier in Rust in a workspace of their own, with no dependency on SP1; a guest
program of its own that runs that verifier, with its own key. `crates/guest`, `crates/guest-gemma3`, `crates/model`,
`crates/gemma3`, `crates/claim` and `crates/check` are not touched, so both recorded programs and their keys stand.
The prover runs on the CPU. No GPU is used. As built (M15, 7 Dec 2026):

| Path | What |
|---|---|
| `crates/tensor` | the prover (`prove`) and the verifier (`verify`), with no dependency on SP1 |
| `crates/tensor-guest` | the guest program that runs `verify` in SP1, with its own key |
| `crates/tensor-host` | the slice's data from the integer model, `R`, the runs of the guest, the tamper cases and the units |

**Exit test** (`scripts/m15-exit-test.sh`, 0 GPU-hours, on the laptop):

1. With the real `FC_W` of block 0 and activations from the integer model's own forward pass on a prompt of this
   repository, at 16 and at 1,024 positions: the prover makes a proof; the verifier accepts it natively; `u` equals
   what the integer model gives. The host computes `u` with `crates/model`'s primitives and compares it, after
   quantising, with the values of the forward pass.
2. The same verifier as SP1's guest, in SP1's executor with gas estimation on: exit code 0, and the public values
   are `R` and the root of the request's commitment.
3. Its prover gas item by item beside the prediction above, measured over predicted.
4. The prover's own counts for one proof: multiplications in the field and in the extension, bytes hashed, bytes of
   codeword, a cell and a lookup. They replace `COST` in `model/stage4_b.py`, and the estimate of section 7 is run
   again with them.
5. The tamper cases below, each refused, with exit code 1 and the reason's message word for word.
6. A record under `research/runs/`, and the script's figures in `RESULTS.md`.

No SP1 proof of the guest's run is part of the exit test: a proof in useful time needs a card, and M12's records
already give SP1's time for a unit of gas.

As built, step 3 is by stage of the guest (the table above), each stage the difference of two runs; step 4 counts
by phase of the prover and by kind of operation, and the bytes of codeword follow from the commitment's structure,
which the counts hold to exactly (section 7, point 2). The exit test also measures the units of the guest for the
stop rule below, each from two runs, and computes `R` from the weights file before the proofs are made.

**The CPU prover** (measured, `/usr/bin/time -l`), on Apple M4 Pro, 14 cores, 24 GB of memory (`hw.memsize`
25,769,803,776 bytes); macOS 15.6.1 (Darwin 24.6.0), arm64. It is a first data point and predicts no GPU.

| | 16 positions | 1,024 positions |
|---|---|---|
| A request: the witness and the proof | 2.56 s | 21.78 s |
| `R` committed, once a model | 3.69 s | 3.67 s |
| Peak resident memory of the process | 2.61 GB | 5.89 GB |

macOS compresses memory, so the resident figure understates what the process held at 1,024 positions; the record
gives the peak footprint, which counts compressed pages, beside it. The prover ran on 14 threads.

**Tamper cases.** A refused case shows that this change was refused, and nothing about changes that were not tried.
As built, the 14 rows are 21 cases. Each was refused natively and in the guest, with exit code 1, no public values,
and the panic's file and message word for word (`tensor tamper`, M15's record).

| # | Change | Refused by | The message, as built |
|---|---|---|---|
| 1 | one activation changed after the commitment | the opening of the request | `opening of the request: a round of its sumcheck does not sum to its claim` |
| 2 | one weight, one multiplier, one table entry changed: three cases | the opening of `R` | `opening of R: a round of its sumcheck does not sum to its claim` |
| 3 | another `R` in the claim than the proof was made for | the first check that uses a challenge, the lookup argument's first round: `R` is in the transcript before any challenge | `lookup argument: a round does not sum to its claim` |
| 4 | one output `u` moved by 1 | the lookup in `GELU` | `lookup argument: the lookups and the tables do not balance` |
| 5 | the cells of `x + 2^63 + p` in place of those of `x + 2^63` | a range lookup: a cell is not below 2^16 | the same |
| 6 | a quotient and remainder that satisfy the rounding relation in the field and not over the integers | the range lookups | the same |
| 7 | a part of a split cell outside its width | the range lookup with that width | the same |
| 8 | a clamp flag set on a value inside the bounds, and not set on one outside: two cases | a range lookup: for the flag set on a value inside the bounds, that of a cell of its row in the table of exceptions; for the flag not set, those of the clamp's cells. The relations hold in the field; the ranges make them hold over the integers. No real value reaches the clamp, so the second case is made on constructed activations | the same |
| 9 | an exception that is negative | the range of the exceptions | the same |
| 10 | the wrong branch of GELU | the range lookup of the cell that shows the branch: a value in the table's range given as an exception | the same |
| 11 | a count of uses changed | the lookup argument's first check, the balance at the root | the same |
| 12 | one message of a sumcheck, and one claimed evaluation, changed: two cases | the round check that follows; for the claimed evaluation, the check of its own layer | `zero-check: a round does not sum to its claim`; `lookup argument: a layer does not match its claim` |
| 13 | one opened row, and one node of a Merkle path, changed: two cases | the path | `opening of the request: a row's path does not lead to the root`; `opening of R: a row's path does not lead to the root` |
| 14 | fewer queries than the parameters ask, a truncated proof, bytes after the proof: three cases | the reader of the proof | `proof reader: the proof does not have the parameters' number of queries`; `proof reader: the proof ends early`; `proof reader: bytes after the proof` |

Rows 3, 8 and 10 were written before the slice was built, with other checks in the third column; the column now
says what refuses them (`research/log.md`, 7 Dec 2026). Until Q35 rows 4 to 11 were refused each at its own table,
with the message `the table GELU does not balance` or `the table of ranges does not balance`; since Q35 the one tree
has one root, which does not say which table failed to balance
([`../research/runs/M15-q35-rerun.md`](../research/runs/M15-q35-rerun.md)).

**The units of the guest against M14's** (measured, each from two runs of the guest; `model/m15_slice.py`):

| Unit | Measured, PGU | M14's unit, or the price section 4 gave it from M14's units | Over |
|---|---|---|---|
| A sumcheck round of degree 2 | 776.7 | 624.1 | 1.24 |
| A sumcheck round of degree 3 | 1,112.7 | 944.0 | 1.18 |
| A sumcheck round of degree 5, the zero-check's | 2,163.9 | 1,583.8: M14's degrees 2 and 3 continued in a straight line | 1.37 |
| A sumcheck round of degree 6 | 2,576.6 | 1,903.7: the same | 1.35 |
| A Merkle path of depth 20 | 2,908.7 | 2,244.9 | 1.30 |
| A Merkle path of depth 24 | 3,417.3 | 2,634.8 | 1.30 |
| A level of a path | 127.1 | 97.5 | 1.30 |
| A multiply-add, an element of the extension by one of the base field | 81.4 | 34.3 | **2.37** |
| A fold of a pair of the extension, its two values read | 242.6 | 68.6: two multiply-adds, the price section 4 first gave a fold. M14 measured none | **3.54** |
| The leaf of a row of one element | 1,347.1 | 249.8: its bytes at M14's cost of SHA-256 a byte, and two calls of Poseidon2 | **5.39** |
| The leaf of a row of four elements | 1,461.9 | 554.2: the same | **2.64** |
| The leaf of a row of 256 elements | 42,687.9 | 26,127.5: the same | 1.63 |
| The leaf of a pair of the extension | 122.2 | 148.3: its 12 words taken in by Poseidon2, two calls | 0.82 |

Of the units M14 measured (the rounds, the paths, a level, the multiply-add), one was over twice M14's: the
multiply-add. The fold and the leaves of short rows are over twice a price this note gave them from M14's units;
M14 measured neither, and the stop rule below is not read on them. What the four are:

- **The multiply-add.** M14's unit is an inner product that keeps a wide sum and reduces once at its end. M15's
  verifier reduced each product. That was a choice of the build, not of the design.
- **The fold.** M14 measured no fold, and section 4 priced one at two multiply-adds. A fold of a pair, `(a + b + r
  y (a - b)) / 2` in the extension, takes about six reduced products. The price was wrong; the opening's figure in
  section 4 is now derived again with the measured fold.
- **The leaf of a short row.** SHA-256 works in blocks of 64 bytes, so a row of one or four elements costs a whole
  block. M15's verifier also hashed a row 8 bytes at a time. Section 4 priced a leaf by its bytes alone. The
  stop rule names rounds, paths and folds, not leaves.

Two changes would bring the first and the third down: a wide sum for a row's combination, and one update of SHA-256
for a whole row. Neither was in the slice as M15 built it. Both were made after it (Q34), and the exit test was run
again, as it is ([`../research/runs/M15-q34-rerun.md`](../research/runs/M15-q34-rerun.md); measured):

| Unit | M15, PGU | After Q34, PGU | Over M14's unit or section 4's price, after Q34 |
|---|---|---|---|
| A multiply-add, an element of the extension by one of the base field | 81.4 | 55.2 | 1.61 |
| The leaf of a row of 256 elements | 42,687.9 | 28,980.5 | 1.11 |
| The leaf of a row of four elements | 1,461.9 | 1,388.3 | 2.51 |
| The leaf of a row of one element | 1,347.1 | 1,340.3 | 5.37 |

The proofs, `R` and the 21 tamper cases give what they gave, and the prover did not change. The slice's guest
measured 1.001 and 1.000 times what it did at 16 and 1,024 positions (still 2.73 x 10^7 and 3.19 x 10^7 PGU): its
rows hold one or four elements, and most of an opening's gas is its Merkle paths. A full request's rows hold 210
elements for GPT-2 124M and 327 for Gemma 3 270M, so the forms count there (section 4). The fold kept its form. What
is left of the multiply-add's gap to M14's unit fits the way the two were measured: the slice's unit reads two more
words of input an element for the first time, 20.3 of its 20.9 PGU (derived, not measured apart;
`model/m15_slice.py`, section 4; H16 of `../research/evidence/sp1-findings.md`). The two units differ in one more
way: M14's checks that each value it reads is below the modulus, and the slice's reads raw words, which the proof's
reader has checked before. In a full request the reader's work is in the leaf's unit, so the derived gas counts
those first reads twice, on the high side. Neither change decides the line of D-024.

The prover's counts were made independent of its threads after that (8 Dec 2026): its parallel sums are joined with
no zero to start from, and the exit test was run a third time
([`../research/runs/M15-review-rerun.md`](../research/runs/M15-review-rerun.md); measured). The count of additions
in the extension fell by at most 1.6 x 10^-4 of itself, every other count and the guest's gas are as they were, and
the counts are the same at 1, 3 and 14 threads. Section 7's counts were taken from that run until Q35.

**Q35: the lookup argument as one tree** (8 Dec 2026). The 25 sets of leaves of the slice's lookup argument are now
segments of one vector, of 2^21 leaves at 16 positions and 2^26 at 1,024, laid out as a commitment's segments are:
longest first, each at a place that is a multiple of its length (`lookup_layout` in
`crates/tensor/verify/src/layout.rs`). The leaves left over have numerator 0 and denominator 1, and add nothing to
the sum. A lookup into a table and the rows of that table carry the table's tag, the table's number times a
challenge drawn after the two of the lookups, taken from the denominator, so that a tuple of one table does not
stand in for a tuple of another (the table of ranges has the number 0). The verifier reads one root and requires its
numerator to be 0, runs one sumcheck a layer, and at the leaves requires the sum over the segments, each segment's
value times the factor of its place, plus the share of the leaves left over, to be what the last layer left. Domain
`U`'s segments are read without their tags, so the zero-check takes them as before. The batching computes the
factors over the high variables of its point once for all its claims. The proof's format has version 2. The exit
test was run again ([`../research/runs/M15-q35-rerun.md`](../research/runs/M15-q35-rerun.md); measured): it passed,
the 21 tamper cases were refused (rows 4 to 11 with one message, above), and the guest measured 2.68 x 10^7 and 3.12
x 10^7 PGU, 0.983 and 0.981 times what it did after Q34: its lookup stage 0.53 times, its batching 0.82 times. The
proofs are 3,453,592 and 4,082,824 bytes. The prover's lookup argument makes 1.30 times the multiplications in the
extension at 1,024 positions, and 2.18 times at 16: the tree has 1.10 and 1.91 times the leaves of the lookups and
rows, and the prover computes the leaves left over, which it could skip; its table of the equality polynomial spans
each whole layer. Section 7 takes the prover's counts from this run. No tamper case tried a lookup into one table
paid by a row of another, which is what the tags are for.

The verifier's own counts, taken natively, are not all the guest does. They hold 812 blocks of SHA-256 at both sizes,
the rows' leaves, where the guest makes 818 calls of SHA-256's compression (measured): by the bytes hashed, 4 more
for the identifier of the commitment, 203 bytes, and 2 where SP1 hashes the 64 bytes of public values. The native
count also leaves out a third, a half and a negation in the field (`third`, `half` and `neg` of
`crates/tensor/verify/src/field.rs`). The calls of Poseidon2 are equal on both sides, and `model/m15_slice.py`
refuses a record in which they are not. No figure of this note is made from the native verification's counts.

**Stop rules,** with what M15 found (7 Dec 2026):

| Rule | Found |
|---|---|
| Any case of rows 5 or 6 accepted: stop. The field's exactness is the first condition of D-025 | Not met: both refused |
| A unit of the guest (a round, a path, an element folded) measured at more than twice M14's unit cost in the same field: stop and find out why before going on. M14's unit of an element folded is its multiply-add | **Met** in M15, by the multiply-add (2.37). Why is above; the gas of a full request was then derived again with the measured units (section 4), which is the next rule. After Q34 it is not met: the multiply-add is 1.61, and no unit M14 measured is over twice M14's. The fold is 3.54 times the price this note first gave it, which was wrong; M14 measured no fold, so the rule is not read on it |
| The verifier's gas for a full request, derived again from the slice's measured units, over 3 x 10^8 PGU: stop; D-024's rule then points away from B | **It depends on the form of the lookup arguments** (section 4; projected). Not met with one instance an argument, the form the slice's verifier runs since Q35: 1.05 x 10^8 PGU for GPT-2 124M and 1.40 x 10^8 for Gemma 3 270M. Met in the forms the slice's code gave before Q35: 0.57 and 1.20 of D-024's line for GPT-2 124M, 1.01 and 1.51 for Gemma 3 270M (every side padded, with boxes). M15 recorded it as not met, with the lookup arguments priced by their rounds. On 8 Dec 2026 the maintainer decided that it does not stop items 14 and 15: the gas is recorded with its form |
| Section 7's estimate, run again with the slice's measured counts, over 20,000 times serving on both cards at the serving run's share: record it and stop; the maintainer decides before any GPU work | Not met in any of the three forms (projected; the share is an assumption): 8,246, 7,359 and 11,118 times with one instance a lookup argument; 13,934, 9,386 and 18,641 times with every side padded; 9,351, 8,273 and 13,235 times with boxes (GPT-2 124M and Gemma 3 270M on the L40S, GPT-2 124M on the H200) |
| A local run expected to take over 30 minutes: ask first | None was expected to; the exit test's own time is in its record |
| 10 working days without the exit test passing (a proposal; the maintainer sets it): record what works and what does not, and stop | Not met: the exit test passed on 7 Dec 2026 |

## 9. Builds A and C

**Build A: tensor tables inside SP1's proof, in a fork** (D-024). It stays the fallback with Stage 3 (D-025). What
this note adds to it: SP1's field is KoalaBear, which section 1 shows cannot hold a product result, so build A
needs the limbs build B avoids; and its proofs verify only with the fork's verifier. It is not costed further here.

**Build C: another zkVM's interface for calling an outside proof.** One such interface was read for this repository
on 20 Nov 2026, and not again for this note: OpenVM's deferral extension, which by its documentation "enables guest
programs to defer expensive computations to the proof aggregation phase", for circuits that are not a VM
([`../research/evidence/openvm-findings.md`](../research/evidence/openvm-findings.md)). With such an interface the
tensor proof would be checked by the zkVM's own aggregation and not by guest code. It was not costed: it means moving
both programs to another zkVM, and build B needs no such interface, since its verifier is ordinary guest code with
two of SP1's precompiles. C would matter if SP1's own part were what limits a request. At 13.73 s of the L40S's
264.6 s for GPT-2 124M, with one instance a lookup argument, it is not; of the H200's 138.1 s it is a larger share,
which Q28 had to measure first, and in the forms the slice's code gave before Q35 it is 21.12 to 42.96 s (section 7).
With the passes timed (milestone M16, section 7) the tensor proof is projected at 15.57 s on that L40S, and SP1's own
part, 13.91 s there and 14.79 s on the H200, is about half of each request's total: C, or a cheaper verifier, matters
more than this section found. C
reopens with D-024's condition: if SP1 offers a way to verify an outside proof in its recursion.

## 10. What was read, and whose ideas these are

Read on 7 Dec 2026, before choosing. The readings, with links, dates, commits and what was not read, are in
[`../research/evidence/stage4-b-readings.md`](../research/evidence/stage4-b-readings.md). No code was copied, built or
run. No figure of another system's speed is quoted anywhere in this note.

| Idea used here | From |
|---|---|
| The sumcheck for a matrix product | J. Thaler, "Time-Optimal Interactive Proofs for Circuit Evaluation", 2013 |
| Lookups by logarithmic derivatives, and their check by a GKR sumcheck with only the counts committed | U. Haböck, ePrint 2022/1530; S. Papini and U. Haböck, ePrint 2023/1284 |
| The opening of a multilinear commitment by folding a code | BaseFold: H. Zeilberger, B. Chen and B. Fisch, ePrint 2023/1705. WHIR, the alternative: G. Arnon, A. Chiesa, G. Fenzi and E. Yogev, ePrint 2024/1586 |
| Sumcheck rounds on small values | S. Bagad, Y. Domb and J. Thaler, ePrint 2024/1046 |
| One table in which a range check is the lookup `(k, u)`; the warning about a rounding shift; one commitment for all tensors, hashed as it is encoded; tables committed once per model; wide columns | Sable, arXiv 2611.14083 (its repository is under the MIT licence) |
| The arg-max as one range check of the top logit less each logit, less 1 for a smaller token id | Sable; SASH's zk-inference-prover, https://github.com/sg-ai-safety-hub/zk-inference-prover at `eb95bfa8` (Apache License 2.0) |
| Field elements cut into byte digits so that INT8 tensor cores sum exactly; several sumcheck rounds from one byte-matrix product; Goldilocks for an exact integer model; attention in tiles under the diagonal; a commitment identifier over the configuration and the weights' root | FlashProve, https://github.com/anthropics/FlashProve at `9e2bdd8f` (Apache License 2.0; its README says it accepts no contributions) |
| The same use of tensor cores for general proofs, with its bound on a chunk | TensorZKP, USENIX Security 2026 |
| A 64-bit field derived from the bound of a dot product, and a range check guarded against the field's representative of a negative number | VerInf, https://github.com/JamesPetrie/VerInf at `91ff5acb` (MIT licence) |
| The embedding as a sumcheck over the vocabulary with public tokens | Sable; DeepProve (ePrint 2026/1112) |

The table of exceptions, the split of a cell at a shift that differs by position, and the packing by binary digits
were not found in what was read; they may well exist elsewhere.

## 11. What is not decided

| Open | Question |
|---|---|
| How fast the prover is on a card | Q26: this note's estimate is projected; the first slice counted the work a unit on a CPU; roadmap item 13 timed the passes on two cards (M16, section 7); a whole request on a card is item 14 |
| Whether WHIR replaces the opening | Q27 |
| SP1's smallest proof on other cards | Q28: measured once on an H200 in M16, 2.669 s |
| The degree of the extension | Q30 |
| Cells cut to the weights file, and the width of a cell | Q31 |
| Boxes for the full requests, and their cost in claims: built for a whole request on 8 Dec 2026 (milestone M18); a lookup's leaves still cover its domain's padded side; milestone M19 cut a domain whose lookups are more than a piece holds across lookup arguments, and left laying the leaves box by box open (section 12) | Q32 |
| The size of the table of exceptions for real requests | Q33 |
| Two cheaper forms of the guest's verifier: a wide sum for a row, one update of SHA-256 a row | Q34 |
| Fewer instances of the lookup argument: built in the slice as one tree on 8 Dec 2026 (section 8). Left open: a prover that skips the leaves left over, and the work of a full request's many segments at the leaves, which section 4 prices by an assumption | Q35 |
| How the zero-checks of a full request are combined, and their degree: built for one block on 8 Dec 2026 (milestone M17), one zero-check a domain; measured above section 4's price, which leaves out the values and relations at each zero-check's point. A full request's measured by M19 on 8 Dec 2026, 4.37 times section 4's price at a piece of 2^25, with the further sumchecks of cut domains in the same stage (section 12) | Q36 |

The largest risk left is the first: the share of a card's peak rates that a prover of this kind reaches on
integer lanes and memory passes. With the slice's counts the estimate needs 1.98 % on the L40S for GPT-2 124M and
2.73 % on the H200, and nothing in this repository has measured it on a card. The second is the verifier of a full
request: the slice's runs one tree, a full request's is projected from it with its segments priced by an assumption,
and its gas is measured only when roadmap item 14 builds it.

## 12. Roadmap items 14 and 15: the plan

Written on 8 Dec 2026, before any of it was built. Items 14 and 15 ([`../plan/ROADMAP.md`](../plan/ROADMAP.md)) prove
GPT-2 124M's full request of 512 + 512 tokens with build B: on the laptop's CPU, then on one L40S with the prover's
passes on the card, then on one H200 with the prover bound to 15 CPUs. Only GPT-2 124M: nothing of Gemma 3 270M is
built, rented for or measured in these items, and neither recorded program changes (the maintainer's decisions of
8 Dec 2026, [`../plan/DECISIONS.md`](../plan/DECISIONS.md), under D-025). The figures of this section come from
`python3 -I model/item14_plan.py`, which takes its counts from `model/stage4_b.py` and its measured figures from the
records of M15 and M16; `--check` holds this section to it. They are derived or projected: the plan measures
nothing.

### What is built

| Part | What it is | Milestone |
|---|---|---|
| The operations the slice left out | every operation of `SPEC-0003` that section 3 lists: the embedding; LayerNorm and Quantise; products 1 to 7 with their roundings and clamps; attention's scores, the causal mask by squares, `EXP` and softmax's division; the residual additions and their wide clamp; the values of a row; the norm before the head; the logits and the arg-max at each position that precedes a reply token | M17 (a block), M18 (the rest) |
| The zero-checks combined (Q36) | one zero-check a domain, of degree 6, its relations joined by the powers of one challenge, as section 4 counts them; its gas measured beside section 4's price | M17 |
| Boxes (Q32) | the sides that are not powers of two cut into boxes, as section 3 decided for the full requests (the slice padded) | M18 |
| The weights' layout and `R` (Q29) | every array of the weights file in one fixed order, committed as section 2 says; the string of `id` written down; `tensor root` computing `R` from the whole file after `crates/model` has checked it | M18 |
| The claim of build B | `SPEC-0001`, section 10: the encoding of its section 9 with version 3, build B's mode and `R`. It is written in the tensor workspace and not in `crates/claim`, which both recorded programs are built from and which does not change; a test holds its bytes to those `crates/claim` writes, field by field. If that cannot be done without changing `crates/claim`, the work stops for the maintainer | M18 |
| The tamper cases | for each new gadget and for the claim, a change that the guest refuses for its own reason: exit code 1, no public values, the panic's message word for word | M17, M18, M19 |
| The prover's memory | the prover held to what each phase needs (below), with the codeword never held whole | M19 |
| The prover on the card | the prover's passes on the card in place of its own, written by M20 in `crates/tensor-card` on the field of item 13's bench (`crates/tensor-gpu`), not with the bench's passes; the proof made on the card is the proof the CPU prover makes, byte for byte | M20 |
| SP1's proof of the guest's run | made on the card with SP1's GPU prover as released (6.10.0), compressed, fetched and verified on the laptop with SP1's verifier as released | M20, M21 |

### The lookup form

One tree an argument, the form the slice's verifier runs since Q35 (section 8), and the form section 4 derives a full
request's gas in. The maintainer decided on 8 Dec 2026 that item 14 builds Q35's form if Q35 worked, and the better of
the slice's two earlier forms otherwise; it worked (section 8). A full request's arguments have many more segments at
their leaves than the slice's 25; section 4 prices them by an assumption, and M19 measures them.

### Lookups and boxes, as M18 built them

Milestone M18 built the whole model with boxes, on a request of 16 + 16 tokens
([`../research/runs/M18-model.md`](../research/runs/M18-model.md)). A committed column holds only its boxes, so the
request of 512 + 512 tokens is 3,524,378,227 elements in 211 columns of 2^24 (derived, `tensor model-sizes`, from the
statement as built), against section 2's 3,506,852,864 cells in 210. But a lookup's leaves in its argument's tree
cover every index of its domain's padded side, with a leaf (0, 1) outside the boxes: at 512 + 512 tokens the statement
has 5,291,232,453 leaves, where section 3 counts 3,262,477,312 lookups, and the logits' domain alone has 335,544,320,
more than the 2^28 an argument takes. So the arguments and the gas this section derives from section 3's counts stand
until M19 derives them again from the statement it proves. M19 lays a lookup's leaves box by box, as section 3 counts
them, or cuts a domain across arguments; its record says which, and why.

M18's guest reads the model's nine sizes with the claim, builds the statement from them, and commits them after the
claim and `C`. Section 5 has the identifier fixed by the program; in M18 it is fixed by the program and the sizes the
guest commits, which whoever reads a proof of GPT-2 124M checks to be GPT-2's. A recorded program of build B may fix
the sizes, one program a model, as section 5 has it.

### What M19 built and found

Milestone M19 proved the full request on the laptop's CPU ([`../research/runs/M19-full.md`](../research/runs/M19-full.md);
`python3 -I model/m19_full.py`). It cut a domain whose lookups are more than a piece holds across lookup arguments,
each lookup whole in one argument, rather than lay a lookup's leaves box by box: a domain that fits a piece is not cut,
so every layout M18 proved holds, and each further argument that holds lookups of a cut domain adds one sumcheck of
those lookups, which gives the values of the inputs they read. The leaves stay padded: 5,291,232,453 leaves where
section 3 counts 3,262,477,312 lookups (derived). With them the statement proved has 102 arguments at a piece of 2^26,
with 52 further sumchecks, and 27 at 2^28, with 1 (derived, `tensor model-sizes`), where the plan above counts 53 and
14 from section 3's lookups in boxes. The prover holds the request's cells, an element in a word of 8 bytes, and the
products' outputs in files mapped into memory, 31.4 GB on disk (derived); it encodes and hashes the columns eight at a
time and streams the batching's first rounds, so no codeword is held whole. On the laptop it ran at a piece of 2^25,
the smallest that holds a lookup of the logits whole, with 180 arguments and 105 further sumchecks: at 2^26 its first
run swapped out 8 pages. It took 2,099.4 s (measured), 1.57 times the plan's projection at 2^25 from M15's unit
times, 1,336.7 s (projected), with a peak footprint of 7.17 GB and no swap-out, on the laptop restarted with its
other programs closed. Its guest's gas at that piece measured 3.51 x 10^8 PGU with the input rows, in one tree an
argument, 1.99 times the plan's projection at that piece (`model/m19_full.py`). The arguments and the gas this section
derives from section 3's counts are for lookups laid box by box, which M19 left open; the guest's gas at the cards'
piece of 2^28 is M20's to measure.

### What M20 built and found

Milestone M20 proved the full request on one rented L40S ([`../research/runs/M20-card.md`](../research/runs/M20-card.md);
`python3 -I model/m20_card.py`). The prover's passes are behind a trait, `Engine`, whose first engine is the CPU
prover's own passes, unchanged; `crates/tensor-card` gives them for a card, from one source compiled for the host and,
by NVIDIA's compiler, for the card, and its tests hold a proof made with the card's passes to the CPU prover's word for
word, on the laptop with the host's build and on the card before any time is taken. The commitment's Poseidon2 tree,
the transcript, the products' sumchecks and the witness stay on the CPUs; on the card's machine the request's cells
are held in memory. At a piece of 2^28 the statement has 27 lookup arguments and one sumcheck of a cut domain (M19).
The request took 395.376 s with the witness on 15 CPUs, and SP1's compressed proof of the guest's run 43.179 s on the
card: 16,575 times the serving time of M12's third machine, with the control, SP1's smallest compressed proof, at
0.999 times that machine's (derived). That is over the goal of 10,000 times and under B's line of 20,000. Of the
request's time 66.1 % was work on the CPUs: the witness, whose largest part is the uses of the tables' rows, and inside
the card's passes the laying out of the inputs each lookup argument's leaves read; the card's own time was not taken
apart from what waits for it. M16's projection put the witness and the work its bench did not time on the card, at
the serving run's share of the card's peak rates; here that work ran on the CPUs, so the run does not test that
assumption. The guest's gas at 2^28, in one tree an argument, measured 247,129,191 PGU with the input rows, 2.35
times the plan's projection at that piece, which counted 14 arguments (derived).

### What M21 found

Milestone M21 proved the same request on one rented H200 with M20's code
([`../research/runs/M21-card.md`](../research/runs/M21-card.md); `python3 -I model/m20_card.py`). The tensor proof is
the L40S's file, byte for byte. The request took 444.427 s with the witness on 15 CPUs, and SP1's compressed proof
41.334 s on the card: 35,186 times the benchmark's serving time of a reply on an H200, which is asserted and has no
control here (derived). That is over B's line on this card; B's stop rule needs every card timed over it, and the L40S
is under it, so it is not met. Of the request's time 68.1 % was work on the CPUs, as on the L40S: the card sets only
part of a request's time while the witness and the lookups' inputs are laid out on the CPUs.

### The shift of Quantise

`SPEC-0003` caps the shift of Quantise at 30 (its sections 3 and 4.4). For a valid file of GPT-2 124M's sizes,
whatever its gains, biases and tables, a row needs at most 28 (derived, `model/item14_plan.py`, from the bounds that
`model/m1_products.py` works out: 28 after a LayerNorm, whose gains and biases may be any int32; 16 for the mix of
product 3; 20 for GELU's output). The block's design (milestone M17) takes shifts up to 29, so the cap never acts, and
Quantise's clamp acts only where a rounded value reaches 2^bits in magnitude.

### The piece of an argument, on each machine

The laptop holds 25.8 GB (25,769,803,776 bytes, measured; `sysctl -n hw.memsize`). With model/stage4_b.py's allowance
of 96 bytes a lookup and its reserve of 4 GB it does not hold an argument of 2^28 lookups beside the cells. So the proof
names its piece, a power of two up to 2^28, and the verifier lays the arguments out from it: one guest program verifies
the proofs of every machine. The cards keep section 3's 2^28 and section 4's figures. The laptop proves with
2^26 lookups an argument, the largest it holds, in 53 arguments where 2^28 makes 14. Its proof costs the guest 1.28 times a
card's: 1.35 x 10^8 PGU (projected), 0.45 of D-024's line, a proof of 7.10 MB read by the guest. No multiple of serving uses the laptop's
proof: the multiples are the cards'.

### Memory

| | Figure | Grade |
|---|---|---|
| A full request | 3,506,852,864 cells in 210 columns of 2^24; its codeword at rate 1/2 is 56.4 GB | derived (section 2) |
| The slice at 1,024 positions | 5.89 GB resident at its peak (M15); since Q35, 7.08 GB resident and a footprint of 9.92 GB | measured |
| The slice's prover | holds the whole proof at once: at its bytes a cell, a full request would hold 521 GB | derived |

So the prover of a full request holds only what each phase needs (derived, `model/item14_plan.py`):

| Held | Bytes | When |
|---|---|---|
| The cells, two bytes each | 7.01 GB | throughout |
| SHA-256's state of each row of the codeword | 3.22 GB | while the columns are encoded and hashed, one at a time; a column is dropped once hashed |
| The Merkle tree of the request, and that of the weights | 2.15 GB each | from the commitment to the openings |
| One lookup argument, at 96 bytes a lookup (an assumption) | 6.44 GB at a piece of 2^26 | while it runs; the arguments run one after another |
| A column encoded again | 0.54 GB | in the openings |

The largest phase is a lookup argument: 17.8 GB with pieces of 2^26, of the 21.8 GB the laptop leaves beside the
reserve. Milestone M17 found the reserve too small on the laptop as it is used: with the other programs it was
running, the machine began to swap before one block's prover, which holds its whole proof at once, reached that much
([`../research/runs/M17-block.md`](../research/runs/M17-block.md), the run at 256 positions). So M19 reads what the
laptop leaves free before its run, and takes a piece and a way of holding the request that fit in it. On the cards section 2's sizes hold: an argument of 2^28 takes 25.8 GB, beside the cells' 7.0 GB, of the
L40S's 48 GB and the H200's 141 GB. The laptop must not swap: M19's record reads the swap-outs of `vm_stat` before and
after the run, and the process's peak footprint. If the laptop cannot hold a full request even so, the prover is
changed again (column by column, or the cells held on disk), and the record says how.

### The order

| Milestone | What | Where | Exit test |
|---|---|---|---|
| M17 | one block of GPT-2 124M: block 0, with its weights and the activations the integer model gives on this repository's request, every operation of section 3 that a block has, at 16 positions and at the largest the slice's prover holds | the laptop | the block's output equal to the integer model's; verified natively and in SP1's executor; the tamper cases of its gadgets; the gas of the combined zero-checks beside section 4's price |
| M18 | the whole model on the request of 16 + 16 tokens (`tests/requests/gpt2-16x16.txt`): the embedding, twelve blocks, the head and the arg-max; boxes; `R` of the whole file; the claim of build B | the laptop | items 1, 2 and 4 of the exit test below; verified natively and in SP1's executor |
| M19 | item 14 on the laptop's CPU: the full request of 512 + 512 tokens (`tests/requests/gpt2-512x512.txt`) | the laptop | the exit test below, without SP1's proof |
| M20 | item 14 on one L40S: the prover with the card's passes, SP1's proof of the guest's run | one rented machine, one L40S, at least 15 CPUs | the exit test below |
| M21 | item 15 on one H200, the prover bound to 15 CPUs | one rented machine, one H200 | the exit test below |

Each milestone has a record under `research/runs/`, its figures from a script under `model/`, an entry in
`research/log.md` and a pull request.

### The exit test of items 14 and 15

1. **The reply.** The claim's reply is the 512 tokens of `tests/requests/gpt2-512x512.txt`, the reply today's GPT-2 124M
   program proved (milestones M6 and M12), and the integer model gives it natively.
2. **The claim.** The guest's public values begin with the claim of `SPEC-0001`, section 10, byte for byte: version 3,
   build B's mode, `R` and the request. `R` is the root `tensor root` computes from the weights file.
3. **Verified.** The tensor proof is accepted by its verifier natively and by the guest in SP1's executor, exit code 0.
   On a card, SP1's compressed proof of the guest's run is made on the card, fetched, and verified on the laptop with
   SP1's verifier as released (6.10.0).
4. **The tamper cases.** Each is refused for its reason. They show that the changes tried were refused, and nothing
   about changes that were not tried.
5. **Times beside a control.** Each proving time stands beside a control made on the same machine in the same session:
   on a card, SP1's smallest compressed proof, as in M16; on the laptop, M15's slice at 1,024 positions, proved again,
   beside its four records.
6. **Memory.** On the laptop, the peak footprint of the prover and no swap-out.
7. **The figures.** From a script: on each card the multiple of serving, with the L40S's control or the H200's lack of
   one; SP1's own part; the verifier's gas measured beside its projection, with its form (one tree an argument) and
   its piece.

The laptop's proof of a full request takes 17 minutes (projected: each phase of the slice's run at 1,024 positions after
Q35, times what the full request has over the slice of the count it grows with), under the 4 hours a local run may
take without the maintainer's decision.

### Stop rules

- B's (D-025), throughout: if GPT-2 124M's full request is over 20,000 times serving on every card timed, record it
  and stop.
- A reply that differs from today's program's: no card is rented until the cause is found and recorded.
- A value the design does not allow, such as a cell at or over 2^16 or a saturation that the table of exceptions does
  not hold: record it and stop. It is a finding against this note's design.
- The laptop cannot prove the full request without swapping, even with pieces of 2^20: prove the largest request it
  holds, record it, and ask the maintainer before a card is rented.
- The card's passes do not give the CPU prover's proof after one fix on the machine: release the machine, fix the
  passes on the laptop, and rent again only within the cap.
- The next rental could take the total over the cap, or a change is needed in either recorded program (`crates/guest`,
  `crates/guest-gemma3`, `crates/model`, `crates/gemma3`, `crates/claim`, `crates/check`): stop and ask.

### The cap

10 GPU-hours for items 14 and 15 together (the maintainer, 8 Dec 2026). Expected (projected): 1.29 GPU-hours on the L40S and
1.87 GPU-hours on the H200, 3.2 GPU-hours in all. A run is taken as the hours M16's machine of that card was held for its run (its
set-up, builds, bench and smallest proof), plus the laptop's time for the full request as an allowance for the proof,
three attempts each: both are assumptions. The hours used are derived from each record's `MACHINE` lines by the
milestone's script, and the total is checked against the cap before each rental.

## 13. Roadmap items 16 to 19: build B's proof faster on the card

The maintainer set four items on 8 Dec 2026, after M20 and M21 (D-025, the note of that evening): where the card's
time goes (item 16, milestone M22), the work on the CPUs moved onto the card (item 17, M23), a smaller step for SP1
(item 18, M24), and serving measured on an H200 (item 19, M25). They are of GPT-2 124M only, with a cap of 4
GPU-hours for the four together, a ceiling and not a budget. This section is their plan and, milestone by milestone,
what each found.

### The plan

- **What M20 and M21 left.** Two thirds of each request's time was work on the machine's CPUs, and the card's own
  time was not taken apart from what waits for it; SP1's proof of the guest's run took about three times what M16's
  projection gave it.
- **What the plan aims at, and what it does not promise.** `python3 -I model/m22_card.py` prints the arithmetic
  (projected): M16's projection of the tensor proof with SP1's step as M20 and M21 measured it would be 2,220 times
  serving on the L40S and 3,960 times on the H200, whose serving time is asserted. That projection times the passes
  alone, on synthetic input, and takes the work its bench did not time at the serving run's share of a card's peak
  rates, an assumption and not a bound; it is a direction, not a forecast.
- **The order.** First measure (item 16): each function of the card's table timed, without a change to the proof's
  bytes. Then move the largest work of the CPUs to the card (item 17), the proof staying the CPU prover's word for
  word. Then make the guest's run cheaper (item 18), which changes the whole request's guest program and neither
  recorded program. Last, serve and prove on one H200 (item 19).
- **The card's runs, as few as can be.** One machine with an L40S runs item 17's exit test with the build of items 17
  and 18, and after it the timing runs of item 16, on the same machine: the exit test's proof is what each timing run
  is compared with, and its last step is item 18's step of SP1. One machine with an H200 runs the same build and then
  the serving run. Each machine has one card and at least 15 CPUs, and the run is bound to 15.
- **Stop rules.** B's (D-025) throughout. Item 16: a timer that changes the proof's bytes is taken out. Item 17: a
  part moved to the card whose proof is not the CPU prover's after one fix stays on the CPUs. Item 18: a change that
  would need a recorded program to change stops the item. Item 19: if the serving run cannot be made as
  `research/runs/serving-time.md` made it, the H200's multiple stays over the asserted time.
- **The cap.** 4 GPU-hours for the four items together; the hours used are derived from the records' `MACHINE` lines
  by `model/m22_card.py`.

### What M22 found

Milestone M22 timed each function of the card's table in a proof of the full request on one rented L40S, in M20's
way and in the card's way, with the proof's bytes unchanged
([`../research/runs/M22-card.md`](../research/runs/M22-card.md); `python3 -I model/m22_card.py`). In M20's way, of
397.317 s the card worked for 16.520 s (4.2 %) and data moved for 7.143 s; the other 373.587 s (94.0 %) were the
CPUs' (measured; the split derived). The zero-checks' 116.275 s were the CPUs laying each domain's inputs out, entry
by entry, from the committed cells (99.952 s), with the boxes' values (7.211 s); the card's rounds and folds took
3.800 s of them. The trees' leaves (92.506 s) and the uses of the tables' rows in the witness (101.224 s) were two
more passes of the CPUs over the same inputs. With the inputs read on the card from the cells it holds, the same
request took 79.454 s in a profiled run on the same machine, of which 57.250 s are still the CPUs': the witness's
cells, the Merkle trees and the products' sumchecks. The first machine of the milestone stopped at the card's check
before any time was taken: the card's table kept its scratch memory for one caller and the check ran two tests at
once; the table now takes one caller at a time, and the cause was not isolated on a card (the record says what was
and was not done).

### What M23 found

Milestone M23 is M20's exit test again on one rented L40S, with the largest of the CPUs' work moved onto the card
([`../research/runs/M23-card.md`](../research/runs/M23-card.md), whose run is the one of `M22-card.md`;
`python3 -I model/m23_card.py`). The card keeps the witness's cells, reads each domain's inputs from them, counts the
uses of the tables' rows, makes the commitment's columns and computes the boxes' values; the proof is the CPU
prover's word for word, and M20's file byte for byte. The request took 77.656 s (the witness 30.836 s, the proof
46.820 s) and SP1's compressed proof of the guest's run 29.369 s: 107.025 s, 4,045 times the serving time of M12's
third machine (derived; the control, SP1's smallest compressed proof, at 1.024 times that machine's), where M20's
run was 438.555 s and 16,575 times with its control at 0.999. That is within the goal of 10,000 times. On the same
machine M20's way took 394.475 s, so the card's way is 0.197 of it: the zero-checks lost 111.254 s, the uses of the
tables' rows 98.608 s, the trees' leaves 91.458 s and the commitment 15.966 s (derived). Not moved: the Merkle trees
of the commitment and of the openings (22.923 s), the witness's cells and the products' outputs (23.263 s), the
forward pass (4.846 s) and the products' sumchecks (4.615 s), which stay on the CPUs. The serving time is of another
machine with an L40S, as for M20; the multiple is of one request proved alone, on 512 + 512 tokens.

### What M24 found

Milestone M24 makes the whole request's verifier do less work in SP1's guest, with the proof's bytes and what is
checked unchanged ([`../research/runs/M24-guest.md`](../research/runs/M24-guest.md);
`python3 -I model/m24_guest.py`). Four changes: SP1's bump allocator in the guest; the batching with a list of the
last 8 points it expanded; the public inputs that are one-hot, a comparison or a shift read from one table of the
point; and the boxes of columns of one shape made once. On the card's proof (a piece of 2^28, one tree a lookup
argument, 27 arguments and one sumcheck of a cut domain) SP1's executor reports 150,963,988 PGU where M19's guest
gave 238,388,162 (measured); with the input rows that is 159,705,017 PGU against 247,129,191, 0.646 of it, and 0.53 of
D-024's line in that form and at that piece, where M19's guest was at 0.82 (derived). SP1's compressed proof of the
guest's run took 29.369 s on the L40S of M22's record, where M20's took 43.179 s on another machine with an L40S
(measured; the controls 1.645 s and 1.604 s). The exit test of the whole request passed again on the laptop with the
new guest program, and its 47 tamper cases were each refused for its reason: this shows that these changes were
refused, and nothing about changes that were not tried. Fewer lookup arguments, the other way item 18 named, was not
taken: that stage is 19,852,327 PGU of the reported gas, and it would change the statement and the proof. The bump
allocator never frees: a larger statement could run out of the guest's memory, which was not measured.

### What M25 found

Milestone M25 measured both halves of the H200's multiple on one rented machine
([`../research/runs/M25-card.md`](../research/runs/M25-card.md); `python3 -I model/m25_h200.py`). With the build of
M22 to M24 the request took 83.821 s (the witness 34.833 s, the proof 48.987 s) and SP1's compressed proof of the
guest's run 27.793 s: 111.614 s, where M21's run took 485.761 s on another machine with an H200 (measured; the
control between the two, SP1's smallest compressed proof, 0.942 times). GPT-2 124M was then served on the same card
by the method of `research/runs/serving-time.md`: 0.013407 GPU-seconds a reply of 512 tokens at full load (derived
from three timed runs at the faster level of concurrency). The multiple is 8,325 times serving (derived), both halves
measured on one machine, within the goal of 10,000 times. The benchmark's serving time for an H200, 0.013806
GPU-seconds, is asserted and was not reproduced: this machine's is 0.971 times it, and over the asserted time the
same 111.614 s are 8,085 times. The serving set-up is untuned and did not fill the card (32.9 % utilisation on
average while a model was loaded), so a faster serving set-up would give a larger multiple for the same proof. The
tensor proof is M20's and M21's file, byte for byte. With this build B's stop rule (D-025) is not met: 8,325 times on
the H200 and 4,045 times on the L40S.

### After the four items

| GPT-2 124M's full request, 512 + 512 tokens, one request proved alone | Before (M20, M21) | After (M23, M25) | Grade |
|---|---|---|---|
| One L40S: the request with SP1's part | 438.555 s | 107.025 s | derived: sums of measured times |
| One L40S: over the serving time of M12's third machine (the controls 0.999 and 1.024) | 16,575 times | 4,045 times | derived |
| One H200: the request with SP1's part | 485.761 s | 111.614 s | derived: sums of measured times |
| One H200: over the benchmark's serving time, asserted | 35,186 times | 8,085 times | derived; the serving time asserted |
| One H200: over the serving time measured on the same machine | not measured | 8,325 times | derived |
| The whole request's verifier in SP1's guest, with the input rows (one tree a lookup argument, a piece of 2^28) | 247,129,191 PGU | 159,705,017 PGU | derived from measured gas |

The arithmetic of the plan above (projected: 2,220 times on the L40S and 3,960 on the H200) took the tensor proof at
M16's projection of its passes. Measured, the tensor proof is 77.656 s on the L40S and 83.821 s on the H200: the
Merkle trees, the witness's cells, the forward pass and the products' sumchecks are still the CPUs', and are what is
open. 1.509 GPU-hours were used for the four items, of the cap of 4 (derived from the records' `MACHINE` lines).

## 14. Roadmap item 20: the CPUs' work on a full request made shorter

After M25 the maintainer asked whether the arithmetic of section 13's plan is still in reach, and on 9 Dec 2026 set
one more item: the three parts M23 left to the machine's CPUs, GPT-2 124M only, with a ceiling of 3 GPU-hours. It
was done in two parts, milestones M26 and M27, each run on one L40S and one H200. This section is its plan and what
each found.

### The plan

- **What M23 and M25 left.** Of the L40S's 77.656 s, the Merkle trees took 22.923 s, the witness's cells and the
  products' outputs 23.263 s, the forward pass 4.846 s and the products' sumchecks 4.615 s, all on the CPUs
  (measured, section 13).
- **The order: the trees, then the witness, then the products' sumchecks**, the largest first, the proof staying
  the CPU prover's word for word and M20's file byte for byte.
- **The trees stay on the CPUs.** SP1's permutation has a form that changes several states in one call, where the
  build's CPU has vector instructions (`../research/evidence/sp1-findings.md`, H24). It is SP1's code with SP1's
  constants, and the laptop holds it to the form of one state. The permutation written for the card would be a
  second implementation that only a rented card can check; it is what is left to try.
- **The card's runs.** One machine with an L40S and one with an H200 for each part, the H200's with the serving run
  of M25's kind after the proofs. In the first part each machine proves the request once more with the trees made a
  state at a time, so that the trees' two ways are of one machine.
- **Stop rules.** B's (D-025) throughout. A change whose proof is not the CPU prover's is taken out. A change that
  would need a recorded program or a guest program to change stops the item.
- **The ceiling.** 3 GPU-hours for the item; the hours used are derived from the records' `MACHINE` lines by
  `model/m26_card.py` and `model/m27_card.py`.

### What M26 found

Milestone M26 made the trees with SP1's permutation applied to 16 states a call, and the witness's products through
`crates/model`'s 32-bit rows, in a build for the machine's own CPU
([`../research/runs/M26-card.md`](../research/runs/M26-card.md),
[`../research/runs/M26-h200.md`](../research/runs/M26-h200.md); `python3 -I model/m26_card.py`). On one L40S the
request took 53.014 s and SP1's step 28.420 s: 81.434 s, 3,078 times the serving time of M12's third machine
(derived; the control at 0.969 times M23's machine's). On one H200 the request took 54.515 s and SP1's step
25.934 s: 80.449 s, over 0.013483 GPU-seconds a reply served on the same machine 5,967 times, and over the
benchmark's serving time, asserted, 5,827 times (derived; the control at 1.014 times M25's machine's). On each
machine the request was proved again with the trees a state at a time, the same bytes: the trees took 15.431 s and
then 5.120 s on the L40S's machine, 17.184 s and 6.507 s on the H200's (measured). The forward pass took 1.585 s on
the L40S's machine where M23's took 4.846 s; what the build's flag gave and what the code gave were not timed apart.
The cells lost little, 20.174 s from 23.263 s, and their parts, timed here for the first time, showed why: the
longest took 6.257 s, so 13.917 s of the cells were outside the parts (derived).

### What M27 found

Milestone M27 changed how the witness writes its cells and takes its memory
([`../research/runs/M27-card.md`](../research/runs/M27-card.md),
[`../research/runs/M27-h200.md`](../research/runs/M27-h200.md); `python3 -I model/m27_card.py`). The time outside
the parts was the cells' memory, 3,524,378,227 cells of 8 bytes, written with zeros on one thread before any part
started: it is now taken from the system as zeros. Inside a part, a row's values went to about twenty columns in
turn, each store far from the one before; the writer now keeps a column's values while their places follow one
another and copies them a run at a time. On one L40S the cells took 4.403 s and the request 37.421 s; with SP1's
step, 30.107 s, 67.528 s: 2,552 times the serving time of M12's third machine (derived; the control at 0.983 times
M26's machine's). On one H200 the cells took 5.153 s and the request 40.422 s; with SP1's step, 26.011 s, 66.433 s:
over 0.013791 GPU-seconds a reply served on the same machine 4,817 times, and over the benchmark's serving time,
asserted, 4,812 times (derived; the control at 1.020 times M26's machine's; over the benchmark's serving time of 4 Dec
2026, which it replaced on 9 Dec, 6,501 times: section 7). The serving set-up is untuned and did not fill the card. The
proof is M20's file on both cards, byte for byte. The products' sumchecks were not changed: timed on the laptop, their
work is spread over 102 products with no one large part (`../research/log.md`, 9 Dec 2026).

### After item 20

| GPT-2 124M's full request, 512 + 512 tokens, one request proved alone | Before (M23, M25) | After (M27) | Grade |
|---|---|---|---|
| One L40S: the witness and the proof | 77.656 s | 37.421 s | measured |
| One L40S: the request with SP1's part | 107.025 s | 67.528 s | derived: sums of measured times |
| One L40S: over the serving time of M12's third machine (the control between the two machines 0.953) | 4,045 times | 2,552 times | derived |
| One H200: the witness and the proof | 83.821 s | 40.422 s | measured |
| One H200: the request with SP1's part | 111.614 s | 66.433 s | derived: sums of measured times |
| One H200: over the serving time measured on the same machine (the control between the two machines 1.034) | 8,325 times | 4,817 times | derived |
| One H200: over the benchmark's serving time, asserted | 8,085 times | 4,812 times | derived; the serving time asserted |

The arithmetic of section 13's plan (projected: 2,220 times on the L40S and 3,960 on the H200) is not a forecast,
and the measured multiples are not a test of it. SP1's step is now the largest single part: 30.107 s of the L40S's
67.528 s (44.6 %) and 26.011 s of the H200's 66.433 s (39.2 %) (derived). Still the CPUs' alone on the L40S's
machine: the Merkle trees 5.150 s, the cells 4.403 s, the products' sumchecks 4.054 s and the forward pass 1.597 s
(measured). Not tried: the permutation on the card, the cells computed on the card, the products' sumchecks on the
card, fewer lookup arguments, which would change the statement and the proof. 1.948 GPU-hours were used for the
item, of the ceiling of 3 (derived from the records' `MACHINE` lines).

## 15. Roadmap item 22: one prover for many models

On 11 Dec 2026 the maintainer set the first stage of a plan of their own for build B: make its prover adaptable to
the most-used open-weight models, so that a new model is a description and not new code, with GPT-2 124M exactly as
good. The operations of Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B are the next stage's, built on the laptop and then
proved on one rented H200; nothing of them is built here. It was done as milestone M28, on the laptop, 0 GPU-hours.
Which models the library is to cover, and why, is [`08-model-coverage.md`](08-model-coverage.md); this section is what
was built and what was found. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's Llama 3.2 and
Llama 3.1 Community License Agreements; in M28 only their configuration files were read, never weights.

### The plan

- **A library of operations.** Each operation of a model is one module, which holds its cells, its relations and its
  tables, its prover's part, its part in the guest's verifier and its tamper cases. Built: GPT-2 124M's. The boundary
  is drawn so that library v1's other operations are added as modules.
- **A model's description.** One text file a model, read by the host, the prover and the guest, made from the model's
  `config.json` where that file says enough. Its SHA-256 goes into the transcript beside `R`, so that a proof names
  its model's wiring. Written for GPT-2 124M, Gemma 3 270M, Llama 3.2 1B and Llama 3.1 8B.
- **One guest program for every model**, reading the description, so that SP1's set-up is paid once whatever the
  model; recorded with its key.
- **`R` by streaming.** `R` made without holding the weights or their codeword in memory, within the laptop's
  24 GiB, and saved with what the prover needs to open it, once per model. GPT-2 124M's the same root as before.
- **Stop rule.** Every existing check and tamper case passes, and the CPU prover's time and the guest's prover gas
  stay within 5 % of the build before (commit `a7ec9be`), measured before and after on the same requests on the
  laptop; otherwise stop and report.

### What M28 built

**The library** (`crates/tensor/model/src/ops/`, the statement's side; `crates/tensor/model-prove/src/ops/`, the
prover's). GPT-2 124M's eight operations of library v1 are seven modules: the embedding with the learned positions,
LayerNorm, the linear layer (the quantisation before a product, the products with `R`'s matrices and the
requantisation), attention, the activation table, the residual and the head. A module gives its columns, its domains
with their boxes and its products; the kinds of relation it owns are written once (`crates/tensor/model/src/kinds.rs`)
and evaluated by the verifier, the CPU prover and the card; its witness is the prover's module of the same name; its
tamper cases are listed under its name. The decoder is a template, `gpt2::model`, which calls the modules slot after
slot. The statement it builds for GPT-2 124M is the one before the library, digest for digest: a test holds six
digests of it taken at the code before (`gpt2.rs`). An operation of the next stage is added as a module with its
kinds of relation, its witness and its tamper cases, its name in `Op::built`, and its slot in the template
(`crates/tensor/model/src/ops/mod.rs`); the slice's and the block's crates, which their guests of M15 and M17 share,
are used as they are and did not change.

**The description** ([`../descriptions/README.md`](../descriptions/README.md)). Format 1: 26 fields in a fixed
order, ASCII, one a line: the sizes (with the keys' and values' heads apart from the queries'), the integer semantics
and its tables, and a field for each choice of library v1 (the norm and its form, the biases, the rotation and its
rule, the window and its layers, the norms on queries and keys and after each half block, the MLP plain or gated, the
activation, soft caps). `convert/intgpt2/describe.py` writes it from `config.json`, and
`crates/tensor/model/src/desc.rs` reads it, strictly: every field once, in order. GPT-2 124M's names the eight
operations built; Gemma 3 270M's adds RMSNorm, the query and key norms, rotation, the sliding window and the gated
MLP, and the two Llamas' RMSNorm, rotation and the gated MLP. The guest takes GPT-2's nine sizes from a description
of GPT-2's decoder, and refuses any other, naming what it lacks: the operations without a module, then the forms of
the operations it has that only GPT-2's are built in (grouped keys and values, an untied or scaled embedding, a linear
layer without a bias, norms after the attention and the MLP, another activation or semantics). The proof's version is
6: its transcript takes the description's SHA-256 after the tokens and before `R` and `C`. The guest commits the
claim, `C` and the description's SHA-256, where it committed the nine sizes; comparing it is the reader's duty
(`SPEC-0001`, section 10, as changed on 11 Dec 2026), and `crates/tensor-model-verifier` compares it with GPT-2 124M's
or the file `--description` names. Three tamper cases are the description's: another model's name, refused by the
lookup arguments with "a round does not sum to its claim" since the transcript is another; one layer fewer, refused
with the same message; and an operation not built, refused by its name. With them, 50 cases.

**One guest for every model.** The program reads the stop, the description, the claim and the proof, in that order;
a model of GPT-2's decoder needs no new program, and the tests' synthetic models, of other sizes, are verified by it
with their own descriptions. Its file was `programs/tensor-model-guest`, recorded in
`crates/tensor-model-verifier/program.txt` until M29 recorded the next (below): 937,064 bytes, SHA-256
`88571c9b50184449a2343a86eea24091c418c3a2037c95b14d956814ea051c27`, key
`0x007f253637661f71c84dd0827bde2c58a41cc76c5ab833c9d40e5b3f4f80b217` (measured, `tensor model-program`). M27's
program, of 9 Dec 2026, is at commit `a7ec9be`, where M27's proof verifies; the verifier of M28's commit refuses that
proof as another program's (`crates/tensor-model-verifier/tests/real.rs`).

**`R` by streaming** (`crates/tensor/model-prove/src/rstream.rs`). The weights file is mapped into memory, read only.
Each column of `R` (2^24 values) is made from the file when the commitment takes it, box by box of each array, and the
file's pages are given back after it; the commitment encodes eight columns at a time and carries each row's SHA-256
one block further. What it holds is the rows' states, 32 bytes for each of the codeword's 2^25 rows, eight encoded
columns and, at the end, the tree: none of it grows with the model past 2^27 values, since a larger model has more
columns, not longer ones. `tensor model-root` saves the root, the weights file's and the description's SHA-256 and the
tree without its leaves beside the weights file; a request reads it back after checking both digests and that the
tree gives its root. The opening of `R` in a request still lays `R`'s values out from the file in memory: for GPT-2
124M 2^27 values, for a model of 2^33 64 GiB, which the next stage must read from the mapped file instead (below).
A test holds the tree made by streaming to the tree made in memory, level for level, on the synthetic models and on
GPT-2 124M.

### What M28 found

**GPT-2 124M is as good as before: the stop rule is met.** On the laptop, the build of commit `a7ec9be` (before) and
this milestone's (after) took turns on the same requests in one run, with no swap-out during any request
(`scripts/m28-compare.sh`; record [`../research/runs/M28-compare.md`](../research/runs/M28-compare.md); figures from
`python3 -I model/m28_general.py`):

| GPT-2 124M on the laptop's CPU | Before (`a7ec9be`) | After (M28) | After over before | Grade |
|---|---|---|---|---|
| A request of 16 + 16 tokens at a piece of 2^22, the witness and the proof, the median of three runs | 46.709 s | 46.505 s | 0.996 | measured; the ratio derived |
| The full request, 512 + 512 tokens at a piece of 2^25, its cells in mapped files | 2,065.066 s | 2,056.266 s | 0.996 | measured; the ratio derived |
| The guest's prover gas on the full request's proof, with the input rows (one tree a lookup argument, a piece of 2^25) | 251,418,499 PGU | 251,668,505 PGU | 1.001 | derived |
| The same on the request of 16 + 16 tokens | 123,950,269 PGU | 124,173,749 PGU | 1.002 | derived |
| `R` in each request, outside its time | made again, 15.43 to 15.63 s | read from the saved file, 0.37 to 0.45 s | | measured |

- **The machine moved more than the builds differ.** The control, M15's slice, the same code in both builds, took
  19.013 s before the first full request and 19.490 s before the second, 1.025 times (measured).
- **The gas grows by 0.1 % to 0.2 %, all of it in the claim's stage**: the guest reads the description, 729 bytes,
  and hashes it, 12 more blocks of SHA-256, and the transcript takes its SHA-256. The other stages are within a few
  thousand PGU of before. It is SP1's executor's estimate, not a proving time.
- **The same `R`, the same `C`.** Both builds made `R` `96361072…7777`, M19's; each request's `C` and its proof's
  size (5,252,896 and 9,638,768 bytes) are the same in both, and the proofs' bytes differ, since the transcript took
  the description and the proof's version.
- **`R` by streaming used less memory, in about the same time:** 15.79 s and a peak of 3.50 GiB resident, against
  15.46 s and 4.82 GiB in memory, and 0.29 s to save its file of 1,073,742,136 bytes (measured, one run each). A
  request now reads it back in under half a second where it made it again in fifteen.
- **The exit test of the whole request passed again** with the one program (`scripts/m19-exit-test.sh`; record
  [`../research/runs/M28-general.md`](../research/runs/M28-general.md)): every test of `crates/tensor` and
  `crates/tensor-host`, and the 50 tamper cases, each refused natively and in the guest for its reason, which shows
  that these changes were refused and nothing about changes that were not tried. Its full request took 2,020.1 s on
  the laptop's CPU with no swap-out, and its guest's public values end with the description's SHA-256.
- **`R` by streaming at the larger models' sizes**, on made-up files of GPT-2's decoder (`scripts/m28-root-scale.sh`;
  record [`../research/runs/M28-compare.md`](../research/runs/M28-compare.md)): 2^31 elements, 79 columns, in 103.47 s,
  and 2^33, 493 columns, in 631.76 s, with the command's own memory at its peak 3.02 and 3.04 GiB, against GPT-2 124M's
  3.01 GiB (measured): what the commitment holds does not grow with the model. Its resident memory, which counts the
  mapped file's pages, peaked at 4.63 and 11.13 GiB. Llama 3.2 1B's 1,235,814,400 parameters and Llama 3.1 8B's
  8,030,261,248 (derived from their descriptions) need at least 2^31 and 2^33 elements.
### What M29 built: Gemma 3 270M through the library (item 23, part 1)

On 11 Dec 2026 the maintainer set item 23 in three parts, each on the laptop: Gemma 3 270M (milestone M29), then
Llama 3.2 1B (M30), then Llama 3.1 8B (M31), each its description and the operations it needs, built as modules of
the library, with no prover, guest or verifier of its own, and GPT-2 124M as it is. This is part 1, 0 GPU-hours.
Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
`scripts/m10-setup.sh` downloads it, and whoever runs that script is bound by them.

**A second template.** `crates/tensor/model/src/rotary.rs` is the template of the decoders whose queries and keys are
rotated, with `SPEC-0004`'s integers (`intgemma3-v1`), the ones build A proves. GPT-2's template (`gpt2.rs`) is left
as it was: GPT-2 124M's statement is the one before the library, digest for digest (`gpt2.rs`'s test). A description
chooses its template by its semantics (`Desc::template`); one whose semantics is neither, as the two Llamas' were
then (`semantics none`, until M30 below), is refused by that.

**Three modules more, and the forms of the others.** `rmsnorm` (RMSNorm with its gain plus one: before each half
block, on the queries and the keys, after each half block, and before the head), `rotation` (two bases, 1,000,000 in
the global blocks and 10,000 in the local ones, the tables in `R`) and `gated` (GELU's tanh form of one half times the
other); and, in the modules GPT-2's operations have, the forms only GPT-2's were built in: the embedding scaled and
biased, with no learned positions; the queries, keys and values without biases, a head's size apart from the width
(4 heads of 256 at a width of 640); keys and values shared by a group of query heads (4 to 1); the sliding window of
512 positions in 15 of the 18 blocks; a norm after each half block; the head after RMSNorm. Eight kinds of relation
are new (`crates/tensor/model/src/kinds.rs`): the embedding (`GEmbed`), RMSNorm's rows with Quantise and without
(`NormRow`, `StatRow`) and its elements (`NormEl`), a query or key before its rotation (`QkPre`), the rotation
(`Rot`), an addition to the residual after a norm (`PostResid`) and the gated MLP (`Gated`). Each is written once and
evaluated by the verifier, the CPU prover and the card (`crates/tensor-card`, its kinds 14 to 21), whose passes give
the CPU prover's proof word for word on the three synthetic Gemma-shaped models (`tests/engine.rs`;
`scripts/m20-local.sh` passed). The relations of tensor-full's block are used as they are (the heads' shifts, the
scores and their rows, the mix): `crates/tensor/full` and `crates/tensor/verify` did not change, and the slice's and
the block's guest programs are those of M15's and M17's records.

**The witness** (`crates/tensor/model-prove/src/rotary.rs` and its modules) is held, stage by stage, to
`crates/gemma3`'s forward pass: the embedding, each block's attention and MLP, the logits and the reply, on the
synthetic models at small sizes and on Gemma 3 270M. **`R`** is every array of the weights file in the file's order
(`SPEC-0004`, section 5), made by streaming as GPT-2's is (`rstream.rs` reads the template from the file's magic) and
saved beside the file.

**Tamper cases.** A model of the rotated decoders has 55: the 34 of every model (the proof's 22, the claim's 9, the
description's 3) and 21 of the witness, one at each new place, listed in `tamper.rs` under their modules (the
embedding, the token's multiplier, RMSNorm, the norm's shift, the query norm, the rotation, a weight, a later
position, the window, a product's output, a range, the residual, the norm after a half block, the gated MLP, the
gate's lookup, the last block, a logit, the reply, GELU, an exception, a count). Each is refused for its reason,
natively and in the guest, on the synthetic model `gemma3-synth-b` in the tests and on Gemma 3 270M (below): this
shows that these changes were refused, and nothing about changes that were not tried. GPT-2 124M's 50 cases are as
they were, name for name.

**One program for both templates**, recorded again: `programs/tensor-model-guest`, in
`crates/tensor-model-verifier/program.txt`, 1,584,264 bytes, SHA-256
`820f66f220b2e8094e8c4c1fec96a0be58e1df81a42a5222ce8206d3893b9a8a`, key
`0x00a589ebc7a35d5a689d021a7c8a906001c81715f90b419ec859cff818c71b7a` (measured, `tensor model-program`). M28's
program is at commit `72f5df1`; the verifier of this commit refuses its proofs as another program's.

### What M29 decided where SPEC-0004 and section 3 leave it open

`SPEC-0004` gives the integers; section 3 above, how each operation is proved in outline. Where neither says how a
relation is laid out, M29 decided:

| Question | Decided | Why |
|---|---|---|
| A head's entries | indexed `(i, b)`: entry `c = b d_head/2 + i`, `i` over the variables of `d_head/2` (cut into boxes by its binary digits), `b` the variable above them | the rotation turns the pair `(c, c + d_head/2)`: its partner is at a fixed bit, and a head's size need not be a power of two |
| The rotation | a domain of its own for the queries and one for the keys in each block, over `(i, t, h, b)`: the rounding, the value (signed) and the clamp's flag; `ROT_COS` and `ROT_SIN` read from `R` at `(t, i)`, both bases' tables in `R` and the block's `LOCAL` choosing between them | the tables are the weights file's, so a model's bases and its scaling are data, not code |
| The window against the description | `R` holds the header and each block's `LOCAL`; the rotation's relation holds them to the window and the local blocks the description names | a description cannot name a window or blocks the weights file does not have |
| The sliding window | the causal squares of section 3 kept whole in a local block, and the window a public function the verifier evaluates, `[j <= r] - [j + w <= r]` (`Pub::Window`), where the window is shorter than the request; the causal mask where it is not | one layout of the scores for every block. At 1,024 positions a local block commits one square of 16 more than section 3 counts (the positions before its window, whose weights the mask makes 0) |
| The queries' and keys' multipliers | `ATTN_M`'s parts read at their domains' indices as products with no summed variable (`ops::linear::view`) | a domain over `(i, b, t, h)` takes the array's variables with a gap, which an input's map cannot read |
| `ATTN_M`, `ATTN_W`, `FC_M`, `FC_W` | three arrays each for the queries, the keys and the values, two for the MLP's halves, the file's rows in order | each product reads one array whole |
| A box | at most 2^24 entries, a column of a commitment: a larger one is cut into boxes of 2^24, its highest free variables fixed, in the order of its entries | Gemma 3's vocabulary of 2^18 by its width of 640 makes boxes of 2^27 in `HEAD_W`, and the batching needs every claim inside one column. GPT-2's boxes are at most 2^24 and its template cuts none |
| The context | below 2^30 in the rotated template; the rotation's tables have `min(context, 2^10)` rows | without learned positions the context bounds only the positions a request may have and the rotation's tables |
| The tamper cases | those of every model (`tamper::common`) and those of a template's witness (`cases`, `rotary_cases`) | a template's places are its own; the proof's, the claim's and the description's are every model's |

### What M29 found

**Gemma 3 270M is proved through the library on the laptop's CPU**, its witness the integers of build A's
`crates/gemma3` (`scripts/m29-gemma3.sh`; record [`../research/runs/M29-gemma3.md`](../research/runs/M29-gemma3.md);
figures from `python3 -I model/m29_gemma3.py`):

| Gemma 3 270M on the laptop's CPU | This run | Grade |
|---|---|---|
| `R` by streaming, 2^29 elements in 17 columns, saved beside the weights file | 26.87 s; a peak of 3.64 GiB resident, 3.01 GiB footprint | measured |
| A request of 16 + 16 tokens at a piece of 2^22: the witness and the proof | 2.605 s and 92.970 s, 95.575 s in all | measured |
| Its peak memory; the machine's swap-outs during it | 10.15 GiB footprint, 6.38 GiB resident; none | measured |
| Its proof; verified natively | 6,173,936 bytes; 0.160 s | measured |
| The guest on that proof, exit code 0, public values the claim, `C` and the description's SHA-256 | 197,613,735 PGU reported; 206,181,308 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^22 | measured; derived |
| The tamper cases at 2^22, natively and in the guest | 54 made, 54 refused, each for its reason | measured |
| The full request, 512 + 512 tokens at a piece of 2^27, its cells in mapped files | not run: a peak of 15.9 GiB footprint and 23.3 GiB resident, against the 12.8 GiB the laptop left free | derived; the free memory measured |

- **GPT-2 124M is unchanged, and the stop rule is met.** The build of commit `72f5df1` (before) and this milestone's
  (after) took turns on M18's request of 16 + 16 tokens, three times each: the medians 48.926 s and 47.585 s, 0.973
  times; the guest's prover gas 116,884,419 and 116,736,285 PGU, 0.9987 times, most of the difference in the claim's
  stage, where the guest reads the description and chooses the template, each other stage within 22,000 PGU of before
  (measured, stage by stage in the record; the ratios derived). The six proofs are one file, byte for byte: GPT-2's
  statement, transcript and witness are those of the build before.
- **The exit test of the whole request passed again** with the program recorded again (`scripts/m19-exit-test.sh`;
  record [`../research/runs/M29-general.md`](../research/runs/M29-general.md)): every test of `crates/tensor` and
  `crates/tensor-host`, and GPT-2's 50 tamper cases, each refused natively and in the guest for its reason, which
  shows that these changes were refused and nothing about changes that were not tried. Its full request took
  2,004.4 s on the laptop's CPU with no swap-out, the control 18.898 s (M28's run: 2,020.1 s and 19.812 s), and its
  guest 238,090,098 PGU reported (measured). It passed on its third run: the record's script refused the two before,
  the machine having swapped, with the laptop's other programs open, during the full request and during the control.
- **Gemma's request has more cells than GPT-2's**: 151,444,287 at 32 positions, and at 1,024 positions
  5,617,648,495 against GPT-2's 3,524,378,227, 1.594 times (measured by `tensor model-sizes`; the ratio derived).
  Section 3's counts, cut into boxes, were 5,482,921,984 and 3,506,852,864 (derived there, before either was built).
- **54 of the 55 tamper cases are made on 16 + 16 tokens.** The window's case changes an attention weight before a
  local block's window, and Gemma 3 270M's window, 512 positions, is longer than the request; the synthetic models,
  whose windows are shorter than their requests, make all 55, refused natively and in the guest in the tests. A
  refused case shows that this change was refused, and nothing about changes that were not tried.
- **The full request does not fit beside the laptop's other programs.** Its peak, derived before it is run from
  GPT-2's full request and Gemma's short requests (`python3 -I model/m29_gemma3.py --derive`): `R`'s values 2.01 GiB,
  one lookup argument's tree at 2^27 8.00 GiB, the rest 5.88 GiB, 15.9 GiB of footprint. The request of 16 + 16 tokens
  at 2^27 measured 15.64 GiB, and the machine swapped 0.77 GiB during it. It is left for a run with the other
  programs closed.
- **Fidelity is build A's**, since build B proves the same integers: the float model's top token at 1,015 of 1,059
  positions of the 20 prompts, 95.85 % ([`../research/runs/M10-exit-test.md`](../research/runs/M10-exit-test.md)).

### What M30 built: Llama 3.2 1B through the library (item 23, part 2)

Part 2 of item 23, on the laptop, 0 GPU-hours. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under
Meta's Llama 3.2 and Llama 3.1 Community License Agreements; `scripts/m30-setup.sh` downloads them from Meta's
repositories, and whoever runs that script is bound by them.

**Integer semantics first.** `SPEC-0005` (Draft) gives Llama 3's integers, `intllama3-v1`, written on `SPEC-0004`'s
wherever Llama 3 and Gemma 3 agree, before any module: the residual stream of `SPEC-0003` (its bound 2^24 - 1),
`SPEC-0003`'s EXP table (22,528 entries) and a SiLU table of its own (32,768 entries), one pair of rotation tables by
Llama 3's rule, an embedding tied to the head or not. Its converter, its NumPy forward pass and its Rust forward pass
(`crates/llama3`) agree on three synthetic models of this repository, two of them with an untied embedding
(`tests/fixtures/llama3-synth-*`). Its fidelity was measured before any module was built (below).

**Llama 3's form of the rotated template.** `crates/tensor/model/src/rotary.rs` takes a second form, chosen by the
description's semantics (`Sizes.form`): the queries and keys rotated with no norm before them, one pair of rotation
tables for every block and no window, no norm after a half block, SiLU in the activation's table, and, where the
embedding is not tied, its own matrix `EMB_W` in `R` after `HEAD_W`. No module is new: the forms are in the modules
M29 built and in GPT-2's. The queries and keys before their rotation are tensor-full's `Qkv` without a bias (product
1's values requantised and clamped, stored plus their bound, `ops::linear`), and the additions to the residual are
tensor-full's `Resid` without a bias (`ops::residual`). Three kinds take the constants in which `SPEC-0005` differs:
`GEmbed` and `NormEl` the residual's bound, `Rot` the offset of its input (`crates/tensor/model/src/kinds.rs`); with
Gemma 3's constants each is M29's relation, and the card's passes take them as a third parameter
(`crates/tensor-card`; `scripts/m20-local.sh` passed). The witness is held, stage by stage, to `crates/llama3`'s
forward pass. Gemma 3's form and GPT-2's template did not change: on the synthetic models their proofs are the bytes
of M29's build, and GPT-2 124M's proofs are the bytes of M28's (below).

**The weights read through the mapped file in a request.** A request's command maps the weights file, and where the
file is above 2^30 bytes the prover reads `R`'s values from it instead of laying them out in memory, 8 bytes each
(`crates/tensor/model-prove/src/store.rs`, `FromFile`); `R_VALUES=file` or `memory` chooses otherwise. The proof is
the same bytes either way: the tests hold it so on the synthetic models of the three forms (`tests/mapped.rs`), and
the run holds it so on Gemma 3 270M (below). The mapped file is read only: a tamper case that changes a value of
`R` keeps it in a list laid over the file's values, and takes it off after (`RData::r_set`).

**Tamper cases.** A model of Llama 3's form has 53: the 34 of every model and 19 of the witness, one at each of its
places (`LLAMA_MODULES` in `tamper.rs`: the embedding, the token's multiplier, RMSNorm, the norm's shift, a query, the
rotation, a weight, a later position, a product's output, a range, the residual, the gated MLP, the gate's lookup,
the last block, a logit, the reply, the activation's table (named `GELU`, the table's column), an exception, a
count). Each is refused for its reason, natively and in the guest, on the synthetic model `llama3-synth-b` in the
tests, with `R`'s values laid out and read from the mapped file, and on Llama 3.2 1B (below), read from the mapped
file: this shows that these changes were refused, and nothing about changes that were not tried. GPT-2's 50 cases
and Gemma 3's 55 are as they were.

**One program for both templates and both forms**, recorded again: `programs/tensor-model-guest`, in
`crates/tensor-model-verifier/program.txt`, 1,605,136 bytes, SHA-256
`9649134417595960bc97bd7bf4c325bb5b8a55b0fe60ff953bbc9a6d37c53e6c`, key
`0x005cf6fa5374db562f76ebf7f6bb3ffdb4a528296a9265ab69ad7e6a99e1ce56` (measured, `tensor model-program`). M29's
program is at commit `65cc899`; no SP1 proof was made of it, and the verifier of this commit would refuse one as another
program's.

### What M30 decided where SPEC-0005 and section 3 leave it open

| Question | Decided | Why |
|---|---|---|
| The queries and keys before their rotation | tensor-full's `Qkv` without a bias: product 1's values requantised by `ATTN_M` and clamped to their bound, stored plus it; the rotation takes the bound off (`Rot`'s offset) | Llama 3 has no norm on the queries and keys, and GPT-2's relation is that step already |
| An addition to the residual | tensor-full's `Resid` without a bias, the bound 2^24 - 1 | no norm after a half block: GPT-2's addition |
| The rotation's tables | one pair for every block, in the weights file, made by Llama 3's rule; the header's word 11 is `tied`, and the rotation's relations hold it to the description | the tables are data, as in M29; a description cannot name a tie the file does not have |
| The activation | SiLU's table in the column of GELU's, by GELU's rule beyond the table | one relation of the gated MLP for both forms |
| An untied embedding | `EMB_W` in `R` after `HEAD_W`, read by the embedding's relation | Llama 3.1 8B's embedding is a matrix of its own |
| The width | at most 4,096 in Llama 3's form | a row's sum of squares of values within 2^24 then stays below 2^60; RMSNorm's quotient, held below 2^48 since 18 Dec 2026, is the integers' up to 65,535 |
| The context | below 2^30 in the rotated template, as M29 set it; the Llamas' 131,072 is in range, and GPT-2's template keeps its bound below 2^17 | without learned positions the context bounds only the positions a request may have and the rotation's tables, which take `min(context, 2^10)` rows; GPT-2's learned positions are an array of the file, one row a position |
| `R`'s values in a request | read from the mapped weights file where the file is above 2^30 bytes | laid out, `R` takes 8 bytes a value: 16 GiB at 2^31 and 64 GiB at 2^33 (derived, `model/m28_general.py`), more than the laptop's 24 GiB for Llama 3.1 8B |
| A tamper case's change of a value of `R` | kept in a list laid over the mapped file's values, taken off after | the mapped file is read only |

### What M30 found

**Llama 3.2 1B is proved through the library on the laptop's CPU**, its witness the integers of build A's
`crates/llama3`, `R`'s values read from the mapped weights file (`scripts/m30-llama3.sh`; record
[`../research/runs/M30-llama3.md`](../research/runs/M30-llama3.md); figures from `python3 -I model/m30_llama3.py`):

| Llama 3.2 1B on the laptop's CPU | This run | Grade |
|---|---|---|
| `R` by streaming, 2^31 elements in 74 columns, saved beside the weights file | 92.67 s; a peak of 4.54 GiB resident, 3.01 GiB footprint | measured |
| A request of 16 + 16 tokens at a piece of 2^22, `R`'s values from the mapped file: the witness and the proof | 3.561 s and 204.675 s, 208.236 s in all | measured |
| Its peak memory; the machine's swap-outs during it | 6.58 GiB footprint, 9.23 GiB resident; none | measured |
| Its proof; verified natively | 6,535,664 bytes; 0.168 s | measured |
| The guest on that proof, exit code 0, public values the claim, `C` and the description's SHA-256 | 157,719,700 PGU reported; 166,789,071 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^22 | measured; derived |
| The tamper cases at 2^22, natively and in the guest | 53 made, 53 refused, each for its reason | measured |
| The full request, 512 + 512 tokens | not run: a full request is for a rented card, after the short request on the laptop, as GPT-2 124M's was | not run |

- **Fidelity, measured before any module was built** (`SPEC-0005`, section 10): the integer model's top token is the
  float model's at 1,025 of 1,058 positions of the 20 prompts, 96.88 %, the lowest prompt 88.00 %; the greedy replies
  of 16 tokens are the float model's on 15 of 20 prompts (counts measured, percentages derived by
  `convert/intgpt2/fidelity.py`).
- **GPT-2 124M is unchanged, and the stop rule is met.** M29's build of commit `72f5df1` (before) and this
  milestone's (after) took turns on M18's request of 16 + 16 tokens, three times each: the medians 45.560 s and
  45.702 s, 1.0031 times; the guest's prover gas 116,884,419 and 116,753,996 PGU, 0.9989 times, most of the difference
  in the claim's stage, where the guest reads the description and chooses the template and the form (measured; the
  ratios derived). The six proofs are one file, byte for byte, M29's file.
- **`R`'s values from the mapped file give the same proof with less memory.** Gemma 3 270M's request of 16 + 16 tokens
  proved both ways in one run: one proof file; 5.59 GiB of footprint from the file and 9.65 GiB laid out, which takes
  `R`'s padded size, 4.00 GiB at 2^29 (measured; the difference derived). Llama 3.2 1B's `R` laid out would take 16 GiB.
- **The full request is for a rented card**, after the short request on the laptop, as GPT-2 124M's was (M20, M21);
  it was not run on the laptop's CPU. Its peak on the laptop, derived before the run, is in the record
  ([`../research/runs/M30-llama3.md`](../research/runs/M30-llama3.md)).
- **The derivation of the short request made before it was run was high**, 11.6 GiB against 6.58 GiB measured: it
  counted `R` laid out at its values, not its padded size, and grew the rest with the cells.
- **The exit test of the whole request passed again** with the program recorded again (`scripts/m19-exit-test.sh`;
  record [`../research/runs/M30-general.md`](../research/runs/M30-general.md)): every test of `crates/tensor` and
  `crates/tensor-host`, and GPT-2's 50 tamper cases, each refused natively and in the guest for its reason, which
  shows that these changes were refused and nothing about changes that were not tried. Its full request took
  1,983.7 s on the laptop's CPU with no swap-out, the control 19.544 s (M29's run: 2,004.4 s and 18.898 s), and its
  guest 238,103,750 PGU reported (measured). It passed on its second run: the first stopped at a test of
  `crates/tensor-host` that did not compile, which M30's change to the rotated sizes had left behind.
- **The context's bound** is the one M29 set in the rotated template, below 2^30, now with its reason beside it; no
  line changed for it.

### What the next stage needs

Item 23's parts 1 and 2 are M29's and M30's (above). What M28 found the stage needs, as M30 leaves it:

1. **Integer semantics: written for the three models.** Gemma 3 270M's, `intgemma3-v1` (`SPEC-0004`), is the rotated
   template's first form, and the Llamas', `intllama3-v1` (`SPEC-0005`, a draft), its second. Llama 3.1 8B's weights
   file is made by M30's converter, with its embedding untied; it has not been made yet, and its fidelity is to be
   measured as Llama 3.2 1B's was.
2. **The operations: built in both forms.** Llama 3.1 8B's untied embedding (`EMB_W`) and its width of 4,096 are in
   Llama 3's form, and its proofs are made and refused on synthetic models with an untied embedding in the tests: if
   it needs nothing more, its proof is of M30's program.
3. **The weights read through the mapped file in a request: built** (M30). What part 3 measures is whether Llama 3.1
   8B's request of 16 + 16 tokens fits the laptop's 24 GiB that way: its weights file 8,038,383,436 bytes (derived,
   `SPEC-0005`), `R` at 2^33.
4. **The context's bound: as M29 set it** in the rotated template, below 2^30, with its reason (M30, above).
5. **One program for every model of `descriptions/`.** SP1's set-up is paid once whatever the model; the next stage's
   run on one rented H200 uses this program, or part 3's if part 3 needs one.

### What a run on one H200 should also measure

The next stage's second part proves the three models on one rented H200 (the maintainer's to set, with its
GPU-hours). Besides each model's request and serving on the same machine, so that both halves of a multiple are of
one machine:

- SP1's set-up of the one program on the card, once for every model (M27's program took 12.538 s on an H200,
  [`../research/runs/M27-h200.md`](../research/runs/M27-h200.md));
- `R` by streaming of each model on that machine's CPUs, its time and peak memory, and reading it back in a request;
- each request's peak memory, with the cells in mapped files, and its witness and proof on the card;
- the guest's prover gas on each model's proof, with the form of the lookup arguments and the piece, and SP1's
  compressed proof of each.

### What M32 measured on one H200 (item 23, stage 2b)

Milestone M32, set by the maintainer on 12 Dec 2026 to run before part 3, proved one request of 512 + 512 tokens of
each of the three models on one rented H200 with M30's program, and served each on the same machine in bfloat16
([`../research/runs/M32-h200.md`](../research/runs/M32-h200.md); `python3 -I model/m32_h200.py`). What the list above
asked, as measured there (one run each; the ratios and the multiples derived):

- **SP1's set-up of the one program**: 12.158 s, 12.609 s and 12.266 s, made again in each model's run.
- **`R` by streaming on the machine's CPUs**: 18.817 s, 30.431 s and 105.327 s, with at most 3,639 MB resident for
  any of the three; read back in a request in 0.782 s (Gemma 3 270M) and 1.214 s (Llama 3.2 1B).
- **Each request's peak memory**, the cells in mapped files: on the card 33,417 MB, 48,093 MB and 81,151 MB, the census
  made on the laptop before the run to within 1 MB; on the host 38,289 MB, 65,795 MB and 135,539 MB resident. Its
  witness and proof: 12.667 s and 27.488 s, 31.302 s and 46.402 s, 75.432 s and 86.567 s.
- **The guest's prover gas on each proof**, in the form of one tree a lookup argument at a piece of 2^28, on the
  laptop: 151,031,479, 245,843,337 and 244,704,695 (SP1's executor's estimate, not a proving time); SP1's compressed
  proof of each on the card: 25.933 s, 43.348 s and 42.321 s.

With SP1's part the requests took 66.088 s, 121.051 s and 204.320 s: 4,900, 6,195 and 12,665 times a reply served on
the same machine, vLLM untuned, and GPT-2 124M's 4,787 times the benchmark's serving time, which is asserted. Llama 3.2
1B's request took 3.092 times GPT-2 124M's and its reply 1.196 times as long to serve: on this card the proof grows
with the model and serving hardly does, which is why its multiple is the largest. GPT-2 124M could not be served in
32-bit floats there (torch's compiler stopped under vLLM 0.11.0), so every multiple of M32 is over bfloat16.

### What M31 found on a rented CPU machine (item 4b)

Milestone M31 (16 and 17 Dec 2026), decided by the maintainer, ran Llama 3.1 8B on a rented machine's CPUs, with 755 GiB
of memory and no GPU, so that its float model, 32 GB in float32, loads whole and its full request's memory is measured
rather than derived; its tamper cases ran on the laptop
([`../research/runs/M31-llama3-8b.md`](../research/runs/M31-llama3-8b.md); `python3 -I model/m31_llama3_8b.py`). Items 1
to 3 of the list above, for that model, one run each:

- **Its integers and their fidelity.** M30's converter, unchanged, made its weights file, 8,038,383,436 bytes, the size
  `SPEC-0005` gives (measured; derived). The integer model's top token is the float model's at 1,037 of 1,058
  positions, 98.02 %, where Llama 3.2 1B's was 96.88 %; its lowest prompt 94.00 %; the activation's input clamped 84
  times and the residual stream 3 times (counts measured, percentages derived). `crates/llama3`, which the prover's
  witness is held to, gave the NumPy model's greedy replies: on every prompt the same match with the float model's
  reply, and the same reply token for token on the 16 prompts where both are the float model's (measured).
- **The operations.** None was added: its description names the operations of Llama 3's form that M30 built, its
  untied embedding among them, and the recorded program read it and accepted its proof (below).
- **Its request of 16 + 16 tokens**, at a piece of 2^22 with `R`'s values read from the mapped weights file, on 184
  threads: `R` by streaming at 2^33 committed in 2,289.3 s and saved; the proof made in 4,309.1 s, of which `R`'s
  opening 2,357.9 s and the batching 1,041.4 s, 12,253,144 bytes, at a peak of 22,587 MB resident, its own pages at most
  14,678 MB, where the census counts 73,370 MB for the card's prover; verified natively in 0.488 s; the guest in SP1's
  executor accepted it, 405,546,424 PGU with the input rows (388,544,419 reported), in the form of one tree a lookup
  argument, at 2^22 (measured; with the input rows derived). The times are of the rented machine's CPUs and predict no
  GPU. Its 56 tamper cases ran on the laptop, with the machine's weights file and saved `R`: made in 22,146.8 s and all
  refused, natively and in the guest, each for its reason (measured); a refused case shows that this change was refused,
  and nothing about changes that were not tried. Item 3's question, whether the request fits the laptop's 24 GiB with
  the weights mapped: it ran there. The stage `tamper` made the request's proof again, then a whole proof for each case
  that changes the witness, at a peak of 15.73 GiB resident and a footprint of 13.34 GiB, with 6,435 MB swapped out over
  6.5 hours (measured).
- **Its full request's memory**, counted by the census at a piece of 2^28 with nothing proved: on the card 235,639 MB
  at `R`'s opening, up to 256,324 MB with what the pool does not hold (the share `nvidia-smi` showed above the census on
  Llama 3.2 1B, 8.8 %), 1.67 to 1.82 times an H200's 141 GB; on the host 342.8 to 413.0 GiB by `model/m32_plan.py`'s
  rule, 348.9 GiB resident measured with the witness in mapped files, against about 180 GiB; the witness's files
  327.8 GiB on the disk, against 500 GiB (measured; the ranges derived). Most of the peak is the request's columns
  (168,108 MB); one block of 32 holds 3.07 % of the request's cells, and 67,531 MB at `R`'s opening do not depend on
  the number of blocks held: `R`'s cells, its columns and their batching. This describes the memory; the design that
  fits it to one card and its host is the next step.

## 16. Milestone M33: the whole request's draws and proofs of work

On 13 Dec 2026 build B's soundness terms were listed, as the program M30 recorded runs them
([`../research/soundness-terms-build-b.md`](../research/soundness-terms-build-b.md)): each error term of the tensor
proof of a whole request, on the formulas the Ethereum Foundation's soundcalc uses, each conjectured as a bound of
this protocol. Five were weaker than 2^-100 for each of the three models: the queries of each of the two openings,
the lookups' fingerprint, and the combination of the columns in each opening, which the way the challenges were drawn
(review F6) pushed under 100. That note's section 7 names what changes all five: a proof of work of 16 bits before
each opening's queries, or 241 queries; a proof of work before the lookups' challenges; and each coordinate of a
challenge drawn from three KoalaBear words. Milestone M33 measured the two ways for the queries and built the first,
on the laptop, 0 GPU-hours. No security claim: the terms are conjectured, and no argument for the protocol as
composed is written (roadmap item 5).

### What was built

- **The draws** (`crates/tensor/model/src/draw.rs`). Each coordinate of a challenge is w0 + q w1 + q^2 w2 reduced
  modulo p, from three words of one squeeze of the transcript, where it was two words packed as w0 2^32 + w1; every
  draw of the whole request's verifier goes through it. The slice's and the block's verifiers keep
  `crates/tensor/verify`'s draws, and their programs are those of M15's and M17's records.
- **The proofs of work** (`draw.rs`, `grind`). The prover finds the first nonce from 0 whose squeeze has the low 16
  bits of its first word zero; the verifier reads the nonce and checks it. One stands just before the lookups'
  challenges `gamma`, `delta` and `eps` (`verify.rs`), one just before each opening's query positions
  (`crates/tensor/model/src/opening.rs`, the slice's opening with the whole request's draws). The search is the same
  in the CPU prover and the card's passes (`crates/tensor-card`), and it is deterministic, so a proof is the same
  bytes from one run to the next.
- **The proof's version** is 7; a proof of an earlier version is refused.
- **Three tamper cases**, one for each proof of work, each refused for its reason in `draw.rs`: GPT-2 124M's cases
  are now 53, Gemma 3 270M's 58 and Llama 3.2 1B's 56 on the synthetic models (`crates/tensor/model-prove/tests/`).
- **The recorded program**, made again: 1,609,104 bytes, SHA-256 `cfcd7e44…6052`, key `0x0010a84d…f3d3`
  (`crates/tensor-model-verifier/program.txt`). The verifier of `main` refuses M30's proofs, M32's among them, as
  another program's; they verify at commit `61a87bc`.

### What it cost (`research/runs/M33-fix.md`, `python3 -I model/m33_fix.py`)

GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22 on the laptop's CPU, three times with each build, the
builds in turn (measured; the medians and ratios derived):

| GPT-2 124M, 16 + 16 tokens at 2^22 | M30's build | M33's build | 241 queries, not kept |
|---|---|---|---|
| `request_s`, the median of three | 46.943 s | 46.936 s | 46.504 s |
| The proof | 5,252,896 bytes, M30's file | 5,252,920 bytes | 6,045,736 bytes |
| The guest's gas, SP1's report | 116,753,996 PGU | 117,154,829 PGU | 122,026,342 PGU |
| Over M30's build: time, size, gas | | 0.9999, 1.0000, 1.0034 | 0.9906, 1.1509, 1.0452 |

- **The stop rule is met**: M33's build stays within 5 % of M30's in time and in the guest's gas.
- **The proofs of work cost less than 241 queries** in the proof's size and the guest's gas: 241 queries add 792,816
  bytes to the proof and 4,871,513 PGU (4.16 %) to the guest, and take 0.432 s less of the median time (derived). So
  the proofs of work were built, as the plan said unless the queries cost less overall.
- **The searches**: the three nonces of GPT-2 124M's proof are 89,015, 52,882 and 69,672, 211,572 permutations
  searched in order, where 2^16 = 65,536 are expected each; 0.016 to 0.017 s a proof, at most 0.04 % of its proving
  time.
- **Gemma 3 270M and Llama 3.2 1B**: with M33's build, each one request of 16 + 16 tokens at 2^22: Gemma 3 270M's
  proved in 93.557 s, the machine swapping during it (so no time to compare), and Llama 3.2 1B's in 205.148 s; each
  verified natively and in SP1's executor (198,418,069 and 158,703,173 PGU reported), and their 57 and 56 tamper
  cases refused, natively and in the guest, each for its reason. Gemma 3 270M's 58th case, the window's, needs a
  request longer than its window.
- **The exit test of the whole request** with M33's program (`research/runs/M33-general.md`): passed, exit code 0, in
  3,253 s: GPT-2 124M's full request of 512 + 512 tokens at a piece of 2^25 proved on the laptop's CPU in 2,037.4 s,
  94.2 times the control (derived), its proof 9,638,792 bytes, verified natively and in SP1's executor for 240,764,367
  PGU reported, 254,144,346 PGU with the input rows, in the form of one tree a lookup argument at a piece of 2^25; the
  53 tamper cases refused, natively and in the guest, four of them now at the lookups' proof of work, which the
  verifier checks before those challenges (measured).

### What it does not show

- **No proof of M33's program on a card**, until M34 proved GPT-2 124M's full request with it (below). Gemma 3 270M's
  and Llama 3.2 1B's full requests with it need a GPU: a stated cost in GPU-hours and the maintainer's decision.
  M32's proofs are of M30's program.
- **No security claim.** The terms are conjectured; a refused tamper case shows that this change was refused, and
  nothing about changes that were not tried. The gas is SP1's executor's estimate, not a proving time, and the CPU
  prover's times predict no GPU.

### What M34 measured on one H200 with this program (`research/runs/M34-h200.md`, `python3 -I model/m34_h200.py`)

Milestone M34, set by the maintainer on 13 Dec 2026, proved GPT-2 124M's full request of 512 + 512 tokens on one
rented H200 with M33's program and the card's passes, SP1's compressed proof of the guest's run made on the card; then
GPT-2 124M was served on the same machine in 32-bit floats, the way of the inference-proofs benchmark (vLLM 0.32.0
from its image, the engine's defaults and four options, its ladder of concurrency). 0.549 GPU-hours, of a cap of 2
(derived). Beside it, M32's run of GPT-2 124M with M30's program on another H200:

| GPT-2 124M, 512 + 512 tokens, one H200 | M34, M33's program | M32, M30's program, another H200 |
|---|---|---|
| The control: SP1's smallest compressed proof | 1.586 s | 1.549 s |
| The witness and the proof | 12.515 s and 26.993 s, 39.508 s in all | 12.667 s and 27.488 s, 40.155 s in all |
| SP1's compressed proof of the guest's run | 27.048 s | 25.933 s |
| The request with SP1's part | 66.556 s | 66.088 s |
| The tensor proof | 6,295,928 bytes | 6,295,904 bytes |
| The guest's prover gas on the laptop, SP1's report, one tree a lookup argument at a piece of 2^28 | 151,637,942 | 151,031,479 |
| Over serving on the same machine | 4,895 times, in 32-bit floats | 4,900 times, in bfloat16 |

- **Within 5 % of M32's run**: the request in all took 1.007 times M32's, and 0.984 times over the controls' ratio,
  1.024 (derived; one run each, so no spread is known). The proofs of work and the draws of three words cost about
  what M33 measured on the laptop: the guest takes 1.004 times the gas (SP1's executor's estimate, not a proving
  time), and the tensor proof has 24 bytes more, the three nonces. The claim is M32's, byte for byte.
- **Over serving**: 4,895 times serving on the same machine, both in 32-bit floats, and 4,821 times the benchmark's
  serving time for an H200, which is asserted (derived; vLLM untuned). The ladder's top rung, 2,048 requests at once,
  did not run: vLLM 0.32.0 takes at most 1,024 prompts in one completions request. The serving time is the standard's
  rule applied to the rungs 1 to 1,024, whose full load, 512 at once, lies below the last rung that ran.
- **Not shown**: no tamper case was tried on this proof (the 53 of M33's exit test ran on the laptop); Gemma 3 270M
  and Llama 3.2 1B were not proved with this program. No security claim.

## 17. Milestone M36: S5 and S7, the trees and the witness on the card

On 16 and 17 Dec 2026 two parts of the request's prover moved from the machine's CPUs to the card, for GPT-2 124M:
the commitments' Merkle trees (S5) and the witness (S7). They were the two largest parts left to the CPUs. The tensor
proof stays the CPU prover's, byte for byte, and no guest program changed. Records:
[`../research/runs/M36-h200.md`](../research/runs/M36-h200.md) and
[`../research/runs/M36-card.md`](../research/runs/M36-card.md); figures: `python3 -I model/m36_h200.py`.

### What was built

- **SP1's permutation on the card.** The card's code holds the form of Poseidon2 over KoalaBear at width 16, and none
  of SP1's constants. `sp1_perm` (`crates/tensor-host/src/lib.rs`) reads them from SP1's own crate when the program
  runs and hands them to the card (`../research/evidence/sp1-findings.md`, H25). Before an engine makes its first tree
  it compares the card's permutation with SP1's, and it refuses to start if they differ.
- **The trees, in pieces** (`crates/tensor-card/include/card/trees.cuh`, `src/trees.rs`). One pass turns a range of
  leaves into its subtree, another joins the subtrees' roots. A tree larger than the card's memory can therefore be
  made a piece at a time later; today a piece is 2^22 leaves (`CARD_TREES_PIECE`).
- **The witness, a block at a time** (`crates/tensor-card/include/card/witness.cuh`, `src/witness.rs`). `Blocks` has
  one call for the embedding, one for a block of the model and one for the head. A block's call takes the residual
  stream at its start and gives that block's cells and its products' outputs, on the card, where the proof reads them.
  There is one pass for each operation of the library, not for each model. The engine calls the blocks in order.
- **The switches**: `CARD_TREES=card` and `CARD_WITNESS=card`; without them the CPUs do both, as before. The trees'
  works for every model. The witness's is GPT-2 124M's only: Gemma 3 270M and Llama 3.2 1B keep the CPUs' witness
  (since M39 the table makes Llama 3's form's too: section 21).
- **What still checks the witness.** If the card's witness breaks a range that the statement asks for, or gives
  another reply than the request's, the prover says why and makes it again on the CPUs. With the switch on, the
  forward pass of `crates/model` is not run beside it, so a run no longer compares its outputs with that crate's: the
  tests do, and the proof itself is checked natively and then in the guest.

### What was held

| Check | Where | Result |
|---|---|---|
| SP1's permutation, the card's against SP1's own | H200 and L40S | equal on 16,777,216 states, and on the 8,388,607 node states of a tree of 2^24 leaves |
| Every block's cells and outputs against the CPU witness's, GPT-2 124M | 16 + 16 tokens: laptop, L40S, H200; 512 + 512: laptop, L40S | equal: 8,303 segments and 102 outputs |
| The tensor proof of 512 + 512 tokens, GPT-2 124M | H200: five requests, both ways; L40S: one, both ways | M35's proofs, byte for byte |
| The tensor proof of 16 + 16 tokens, trees both ways: GPT-2 124M, Gemma 3 270M, Llama 3.2 1B | laptop (the host's build of the passes) | the same bytes |
| SP1's proofs of the H200's ten runs | laptop, no GPU | VERIFIED; four changed cases of one proof refused |

A refused case shows that this change was refused, and nothing about changes that were not tried.

### What it measured

Five requests of 512 + 512 tokens in one `tensor card-session` on one H200, then the same five with the switches off
on the same machine (measured; the means, sums and multiples derived):

| GPT-2 124M, one H200 | Switches on | Switches off |
|---|---|---|
| A reply of the session, its set-up with it | 52.4 s | 73.0 s |
| The witness, the mean of five | 2.356 s | 13.480 s |
| The tensor proof, the mean of five | 19.599 s | 27.700 s |
| Of it, the trees | 0.717 s | 8.215 s |
| SP1's compressed proof, the mean of five | 26.987 s | 27.981 s |
| Over the benchmark's serving time, asserted | 3,794 times | 5,286 times |
| Over serving measured on the same machine, in 32-bit floats | 3,869 times | 5,390 times |

- **M35's session**, on another machine with the same CPU model, took 73.575 s a reply; this machine's, with the
  switches off, 0.992 times that. The 74.054 s that M35 quotes is of the benchmark's prove call, which M36 did not
  run: through the adapter a reply would take 52.853 s, 3,828 times, if the adapter added what it added then
  (projected).
- **What is left.** SP1's step is now the largest part of a request. Of the tensor proof, the zero-checks take
  5.865 s, the products 5.130 s, the batching 3.040 s and the lookup arguments 2.903 s (derived means).
- One session each way: no spread is known. The serving set-up is untuned, and its ladder's top rung did not run. No
  security claim. 1.894 GPU-hours for the milestone (derived).

### What the next steps need

- **Gemma 3's and Llama 3's operations** on the card: their normalisation, rotation, gated activation and attention
  over shared keys, as passes beside GPT-2's.
- **Streaming**: the blocks' calls are ready for it, and the trees' pieces. The cells of every block still stay on
  the card together, 35,273 MB at the engine's peak.


## 18. Milestone M37: the request laid out block by block

On 18 Dec 2026 the whole request's guest program was recorded again with two changes: RMSNorm's quotient held by
form (section 1), and the request's columns laid out block by block. Records:
[`../research/runs/M37-general.md`](../research/runs/M37-general.md), the exit test of the whole request with the new
program, and [`../research/runs/M37-layout.md`](../research/runs/M37-layout.md), the three builds side by side; figures:
`python3 -I model/m37_layout.py` and `python3 -I model/m19_full.py research/runs/M37-general.md`. On the laptop, 0
GPU-hours. Gemma 3 270M is Google's model, released under the Gemma Terms of Use (https://ai.google.dev/gemma/terms);
whoever runs `scripts/m10-setup.sh` is bound by them. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under
Meta's Llama 3.2 and Llama 3.1 Community License Agreements; whoever runs `scripts/m30-setup.sh` is bound by them.

### What was built

- **The layout** (`crates/tensor/model/src/layout.rs`). The request's segments, in the order the circuit makes them,
  fall into parts: the embedding's; one part a block of the model, from its first norm's rows; the head's, from its
  norm's rows; and last, the exceptions and the five counts of the tables' rows. Within a part the segments go
  longest first, the stable sort of `Layout::new`; each part starts at a column boundary; a column holds 2^24 cells,
  or, in a request of fewer cells, the power of two that holds them all; n is the height's bits and those of the
  columns the parts take. The
  guest derives the layout from the model's description and the proof's header, as it did before: nothing of it
  comes from the prover.
- **Why.** A block's columns are now its own, whole columns. Once a block is made, a prover can encode its columns
  and take them into the rows' hashes before the later blocks exist, drop them, and make the block again for the
  opening; the proof is the same bytes either way. The exceptions and the counts are known only when every block is
  made, and the exceptions' number is in the proof's header: put last, they move no earlier column. Today's prover
  still holds every block at once; the layout is what lets a later one hold fewer.
- **What stays.** `R`'s layout and root; every relation of every model; the transcript's steps and challenges, in
  their order; GPT-2 124M's domains, products and arguments, digest for digest (`gpt2.rs`'s test, which fixes the
  request's layout by its columns). The request's root `C` is another, its vector laid out otherwise, and so are the
  challenges' values drawn after the transcript absorbs it. `crates/tensor/verify` is not changed: the slice's and
  the block's programs are M15's and M17's.
- **A tamper case**, "wrong part", in each template: a proof made with block 0's first segment and block 1's first
  trading places in the layout, refused by the request's batching (`crates/tensor/model/src/verify.rs`). With the
  case of RMSNorm's second quotient in each rotated form (section 1), the cases are 54 for GPT-2's template, 60 for
  Gemma 3's form and 58 for Llama 3's, on the synthetic models, natively and in the guest. A refused case shows that
  this change was refused, and nothing about changes that were not tried.
- **The recorded program**, made again: 1,622,640 bytes, SHA-256 `c3bb3e47…2325`, key `0x00b544c0…941a`
  (`crates/tensor-model-verifier/program.txt`). The verifier of `main` refuses M34's proof, the asset of the release
  `v0.2.0`, as another program's; it verifies at the tag with that tag's script (measured on the laptop, 18 Dec
  2026).

### The columns (`tensor model-sizes`, derived; one row of exceptions)

| The request's columns of 2^24 cells, and n | 16 + 16 tokens, M33's program | M37's | 512 + 512 tokens, M33's program | M37's |
|---|---|---|---|---|
| GPT-2 124M | 4, n = 26 | 15, n = 28 | 211, n = 32 | 222, n = 32 |
| Gemma 3 270M | 10, n = 28 | 23, n = 29 | 335, n = 33 | 353, n = 33 |
| Llama 3.2 1B | 17, n = 29 | 20, n = 29 | 847, n = 34 | 860, n = 34 |
| Llama 3.1 8B | 56, n = 30 | 68, n = 31 | 2,440, n = 36 | 2,446, n = 36 |

A part takes whole columns, so the layout adds fewer columns than the request has parts: 6 to 18 at 512 + 512
tokens, where n stays the same for the four models. The soundness terms of `research/soundness-terms-build-b.md`
read the request's layout through n and its height alone; for its three models they are the same, term for term
(section 12 of that note; derived). A short request is another matter: at 16 + 16 tokens each part's cells fill
less than a column, and GPT-2 124M's 15 parts take 15 columns where its cells took 4: the vector committed grows
from 2^26 to 2^28 cells.

### What it cost (`research/runs/M37-layout.md`, `python3 -I model/m37_layout.py`)

The three builds on the laptop's CPU, in one run: M33's; RMSNorm's quotient alone (commit `ba88b62`), never
recorded; and M37's. GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22 three times with each build, the
builds in turn; Gemma 3 270M's and Llama 3.2 1B's once each (measured; the medians and changes derived; the
projections projected):

| 16 + 16 tokens at 2^22 | GPT-2 124M | Gemma 3 270M | Llama 3.2 1B | Grade |
|---|---|---|---|---|
| The request proved: M33's build; the quotient's alone; M37's | 49.187; 48.695; 75.718 s, medians of three | 95.437; 94.069; 125.105 s | 214.753; 217.835; 224.728 s | measured; the medians derived |
| The guest in SP1's executor, SP1's report: M33's build; the quotient's alone; M37's | 117,154,829; 117,154,773; 118,307,446 PGU | 198,418,069; 198,420,170; 199,786,380 PGU | 158,703,173; 158,703,519; 158,969,287 PGU | measured |
| The layout's change: M37's less the quotient's alone | +1,152,673 PGU (+0.98 %) | +1,366,210 PGU (+0.69 %) | +265,768 PGU (+0.17 %) | derived |
| Of it, the request's opening; the batching | +933,891; +216,236 | +869,537; +488,196 | +45,010; +214,075 | derived |
| Projected: 53,502 PGU a column added, a column of the request's opening in M33's exit test | 11 columns, +588,518 | 13 columns, +695,521 | 3 columns, +160,505 | projected |

At 512 + 512 tokens, in the exit tests (one run each, days apart), GPT-2 124M's guest took 241,548,165 PGU with
M37's program, 783,798 more than M33's run (+0.33 %), of it the request's opening +471,910 and the batching
+309,451, where 11 columns at the same rate project +588,518; the request was proved in 2,087.8 s, 104.0 times the
control, where M33's took 2,037.4 s, 94.2 times its control (measured; the changes and multiples derived). For Gemma
3 270M and Llama 3.2 1B the same rate projects +0.96 M and +0.70 M PGU at 512 + 512 tokens (18 and 13 columns
added); their full requests were not run with M37's program.

- **Over the projection.** The projection priced only the request's opening. The batching's part grew too: the
  verifier makes the factors of each segment's offset over the bits it shares with the offset before it (`eq_high`,
  `crates/tensor/verify/src/tables.rs`), and a part that starts a column of its own puts its longest segment after
  the shortest segment of the part before, so consecutive offsets share fewer bits.
- **A short request takes longer.** At 16 + 16 tokens each part takes a column: GPT-2 124M's request is committed and
  opened over 15 columns where its cells filled 4. Its commitment took 24.136 s where it took 11.102 s, and its
  opening 21.973 s where 9.486 s (medians, M37's build against the quotient's alone), and the proof grew from
  5,252,920 to 5,288,744 bytes (measured).
- **RMSNorm's quotient alone** changed the guest's gas by −56, +2,101 and +346 PGU (derived). Its proofs of GPT-2
  124M's and Gemma 3 270M's requests are M33's build's files, byte for byte; Llama 3.2 1B's is another, its
  quotient held below 2^48.
- **The tamper cases** with M37's build on the two rotated models' requests, natively and in the guest: 59 of Gemma 3
  270M's, every case but the window's, which a request shorter than the window lacks, and 58 of Llama 3.2 1B's, each
  refused for its reason, the case of a column of the wrong part by the request's batching. GPT-2 124M's 54 are the
  exit test's. A refused case shows that this change was refused, and nothing about changes that were not tried.

### What it does not show

- **No proof of M37's program on a card.** A new proof of a full request needs a GPU: a stated cost in GPU-hours and
  the maintainer's decision. Gemma 3 270M's and Llama 3.2 1B's full requests were not run with it.
- **No smaller memory yet.** The prover still holds every block on the card or in memory; the layout makes holding
  fewer possible and does not do it.
- **No security claim.** The conjectured bound of D-026 is stated for M33's program; whether it is stated for M37's
  is the maintainer's to decide. A refused tamper case shows that this change was
  refused, and nothing about changes that were not tried. The gas is SP1's executor's estimate, not a proving time,
  and the CPU prover's times predict no GPU.

## 19. Milestone M38, first part: the card's memory by form

On 18 Dec 2026 the card's engine (`crates/tensor-card`) gained a way to hold a request's proof in less memory, with
the same proof word for word: `Memory::All`. Nothing switches it on yet: the switch comes with M38's second part, and
no card has run the new code. The guest program is M37's, unchanged. Record:
[`../research/runs/M38-census.md`](../research/runs/M38-census.md); figures: `python3 -I model/m38_census.py`. On the
laptop, 0 GPU-hours. Gemma 3 270M is Google's model, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms); whoever runs `scripts/m10-setup.sh` is bound by them. Llama 3.2 1B and Llama 3.1
8B are Meta's models, released under Meta's Llama 3.2 and Llama 3.1 Community License Agreements; whoever runs
`scripts/m30-setup.sh` is bound by them.

### What was built

- **Cells at their class by form** (`crates/tensor/model-prove/src/widths.rs`). A cell is held in a byte, two, four
  or a whole word of 8 bytes, by its kind and column in the template, never by the values a request happens to have.
  The card's table packs each segment to its class; a value outside its class is a problem of the witness, reported
  with its segment, its domain's kind and its column: no value is cut short.
- **`R` as its int8 entries and a side table.** The card holds the weights file's int8 entries in `R`'s column order,
  and a side table of the header's words and the int32 entries. `R`'s queried rows are int8 products on the card
  (`__dp4a`), with the side table's entries added.
- **The request's columns are never held whole.** The commitment encodes each column from the cells and keeps the
  cells; the batching (in two passes over claim tables) and the openings make each column again where they read it.
- **The products' operands bound on the card**, and the counts of the tables' rows kept on the card through the
  witness.
- **A census by form**, `tensor model-memory-form TOKENS REPLY PIECE [all|N]` (`crates/tensor-host/src/memory.rs`):
  what the engine's buffers hold at once, phase by phase, from a description and the request's size alone.

### What was held

| Check | Where | Result |
|---|---|---|
| The proofs of the synthetic models of the three templates, six ways, at holds of 26 and 2, against the CPU prover's | laptop, host's build | equal, word for word |
| GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22, four ways, M36's and the new among them | laptop, host's build | equal, word for word |
| The census's peak against the engine's own count, that request, the new way | laptop | 1.00002 (margin stated before: 5 %); every phase but the witness within 0.02 % |
| The engine's own count, the new way against M36's, that request | laptop | 3,694,232,168 against 6,238,386,744 bytes: 0.592 (measured; the ratio derived) |

### What it counts at 512 + 512 tokens (derived)

At a piece of 2^28, every block held; the card's peak adds the process's own memory on the card, 9.1 GB, and SP1's
server beside the prover, 28.6 GB, each derived from the samples of M32's and M36's records at the largest they give.

| Model | A cell | The engine's peak | Its largest phase | The card's, SP1's server not beside | With it beside |
|---|---:|---:|---|---:|---:|
| GPT-2 124M | 2.069 B | 26.4 GB | the lookup arguments | 35.4 GB | 64.0 GB |
| Gemma 3 270M | 2.119 B | 29.4 GB | the zero-checks | 38.5 GB | 67.1 GB |
| Llama 3.2 1B | 2.053 B | 47.6 GB | the lookup arguments | 56.7 GB | 85.3 GB |
| Llama 3.1 8B | 2.084 B | 110.6 GB | the lookup arguments | 119.6 GB | 148.2 GB |

Against an H200's 140,000 MiB (146.8 GB) and a line a tenth below, 132.1 GB (both assumed), only Llama 3.1 8B with
SP1's server beside is above; holding 24 of its 32 blocks and making the others again where they are read would bring
it under the line (129.9 GB as this part's census counted it, projected: that setting is the second part's, and
section 20 counts it again as built).

### What it does not show

- **Nothing about a card.** The card's build of the new code was checked by clang's syntax check only; its time and
  its memory on a card are not measured.
- **The census leaves out** what the card's table makes itself and the buffers of the table's witness; SP1's server
  was measured beside GPT-2 124M's guest only.
- **No security claim.** The proof's bytes are the CPU prover's, so nothing about the proof changes.

## 20. Milestone M38, second part: N blocks held, and the switch

On 18 Dec 2026 the card's engine gained a second setting of the memory of M38: N of GPT-2's blocks held at once, each
other block made again by the card where a pass reads it (`Memory::Blocks`), with the same proof word for word; and
the switch `CARD_MEMORY` that turns either setting on for `tensor card-prove` and `tensor card-session`. The guest
program is M37's, unchanged, and so are `R` and every proof's bytes. Built on the laptop, 0 GPU-hours; run on rented
H200s on 18 Dec 2026 (UTC), 1.188 GPU-hours (below, "On one H200"). Figures of the census:
[`../research/runs/M38-census.md`](../research/runs/M38-census.md), `python3 -I model/m38_census.py`. Llama 3.1 8B is
Meta's model, released under Meta's Llama 3.1 Community License Agreement; whoever runs `scripts/m30-setup.sh` is bound
by it.

### What was built

- **The setting N** (`crates/tensor-card/src/engine.rs`, `Again`). Block k of the model, counted from 1, stays in the
  card's memory when k is below N; the others go, one at a time through one slot. A block that goes keeps on the card what makes it
  again: its weights (`LayerBufs`, about 7.1 MB a block of GPT-2 124M) and the stream before it. Its segments that
  another part reads, and the products' outputs that another part reads, stay. Its domains are counted for the
  witness as it is first made; then each pass that reads it (the domains' inputs laid out, the boxes' values, the
  products' operands bound, the columns made for the commitment, the batching and the openings) makes it again with
  the card's maker of blocks (`Blocks::again` in `crates/tensor-card/src/witness.rs`), unless the slot holds it
  already. The engine counts each block's
  makings and the pass that asked for each (`Makings`).
- **GPT-2's template only, with the card's witness.** The setting refuses the rotated template and a witness the
  card's table did not make: the card makes no other blocks again. (Since M39 it makes Llama 3's form's blocks again
  too: section 21.)
- **The switch** (`crates/tensor-host/src/card.rs`): `CARD_MEMORY=off` (the default: M36's engine), `all` (the first
  part's setting) or a number of blocks from 1, below the model's. The line `card_memory` gives the setting and each
  block's makings; the lines `card_bufs` the engine's high mark under each pass; each request of a session gives the
  start and end of its tensor proof and of its SP1 proof on the machine's clock, for the card's samples.
- **The census at N** (`tensor model-memory-form`) counts what the engine holds at N: the blocks below N, the segments
  and outputs read across parts, one slot, a block made again, and what each block that goes keeps. For the rotated
  template, whose blocks the card does not make again, its figures are projected (the weights read from `R`'s int8
  copy, which the card holds already).
- **The run on a rented card** (`scripts/m38-gpu.sh`, packed by `scripts/m38-bundle.sh`, held by
  `tests/m20/test_m38.py`): the card's check on GPT-2's template, then GPT-2 124M's request of 16 + 16 tokens three
  times with M36's switches and three with `all`, then three sessions of M35's five requests of 512 + 512 tokens, with
  M36's switches, `all` and 2 blocks; every proof of the second and third sessions must be the first's, byte for byte.
  `python3 -I model/m38_plan.py` gives its GPU-hours, projected.

### What was held

| Check | Where | Result |
|---|---|---|
| The proofs of the synthetic GPT-2 models with 2 blocks held and with 1, at the pieces and holds of section 19's ways, against the CPU prover's | laptop, host's build | equal, word for word |
| GPT-2 124M's request of 16 + 16 tokens at a piece of 2^22, six ways, 2 blocks held and 1 among them | laptop, host's build | equal, word for word |
| Every block of those models made again by the card's maker, against the CPU's witness | laptop, host's build | equal, cell for cell |
| The batching from the claims' tables on random columns, at holds of 26, 2, n and n - 4 | laptop, host's build | equal to the CPU's, word for word |
| A session of one request of a synthetic model at `all` and at 2 blocks, with SP1's CPU prover | laptop | the tensor proofs and claims `card-prove`'s with the switch off, byte for byte; both SP1 proofs accepted by `card-sp1-verify` (915 s, `crates/tensor-host/tests/session.rs`) |
| The setting on the rotated template, without the card's witness, at the model's own number of blocks; a word the switch does not take | laptop | refused with its reason, before any proof |

On GPT-2 124M's request of 16 + 16 tokens with 2 blocks held, the 11 blocks that go were made again 87 times in all,
7.9 a block (measured): once each for the commitment, the trees' leaves, the zero-checks and the products, twice for
the batching, and 21 times in all for the openings. In every test of the setting a block was made again 6 to 8 times.

### What it counts

The census at N counts what the engine holds as built (`research/runs/M38-census.md`). On GPT-2 124M's request of
16 + 16 tokens with 2 blocks held, its peak is 1.0071 of the engine's own count, 3,663,892,968 bytes (the margin of
5 % stated before the count was measured; derived beside measured); at that size the commitment holds the peak, which
the blocks held barely change. At 512 + 512 tokens and a piece of 2^28 (derived; Llama 3.1 8B's settings of fewer
blocks projected, as the card makes GPT-2's blocks again only), with the process's own memory on the card, 9.1 GB, and
SP1's server beside the prover, 28.6 GB, as in section 19:

| Model | Blocks held | The engine's peak | The card's, SP1's server not beside | With it beside |
|---|---|---:|---:|---:|
| GPT-2 124M | all 12 | 26.4 GB | 35.4 GB | 64.0 GB |
| GPT-2 124M | 2 | 21.4 GB | 30.5 GB | 59.1 GB |
| Llama 3.1 8B | all 32 | 110.6 GB | 119.6 GB | 148.2 GB |
| Llama 3.1 8B | 25 | 92.6 GB | 101.6 GB | 130.2 GB |
| Llama 3.1 8B | 24 | 90.0 GB | 99.0 GB | 127.6 GB |

Against an H200's 140,000 MiB (146.8 GB) and a line a tenth below, 132.1 GB (both assumed), Llama 3.1 8B with SP1's
server beside comes under the line with 25 of its 32 blocks held, and under the limit with 31 (145.7 GB). Section 19's
census, which counted a block that goes at its whole size, gave 24 blocks and 129.9 GB; the engine holds one slot and
keeps for each block that goes only its weights and the stream before it.

### On one H200

On 18 Dec 2026 (UTC) the run on a rented card (`scripts/m38-gpu.sh`) went to two H200s, one after the other
([`../research/runs/M38-h200.md`](../research/runs/M38-h200.md); figures: `python3 -I model/m38_h200.py`). The first
ran the card's check, every test of which passed, and stopped there: the run script looked for each named test's line
as `test NAME ... ok`, and cargo prints a test that must panic as `test NAME - should panic ... ok`. The script was
mended, with a test that gives it the lines cargo prints (`tests/m20/test_m38.py`), and the second machine ran the
whole run: the card's check again, GPT-2 124M's request of 16 + 16 tokens three times with M36's switches and three
times with every block held, then M35's five requests of 512 + 512 tokens in three sessions. 1.188 GPU-hours for the
two machines (derived).

| GPT-2 124M on one H200, a session of five requests of 512 + 512 tokens | M36's switches | Every block held | 2 blocks held |
|---|---|---|---|
| A reply: the session, its set-up with it, over five (derived) | 53.712 s | 58.676 s | 61.753 s |
| A request's tensor proof, the mean of five (derived) | 22.446 s | 27.925 s | 30.586 s |
| A request's SP1 proof, the mean of five (derived) | 28.231 s | 27.698 s | 28.188 s |
| The engine's peak on the card, its own count (measured) | 36,884 MB | 26,368 MB | 19,795 MB |
| The census's peak of the engine, before the run (derived) | | 26.4 GB | 21.4 GB |
| The card's highest sample, every process on it (measured) | 65,233 MiB | 53,951 MiB | 48,451 MiB |

- **The proofs.** The five tensor proofs of the second and of the third session are the first session's, byte for
  byte; the six proofs of the request of 16 + 16 tokens, three with M36's switches and three with every block held,
  are the CPU prover's proof of that request in M37's record. Request 0's SP1 proof VERIFIED on the laptop.
- **Memory for time.** Every value held at its class takes the engine's peak to 0.715 of its peak with M36's
  switches, and 2 blocks held to 0.537, for a reply 1.092 and 1.150 times as long (derived; one session each way, so
  no spread is known). At 16 + 16 tokens, where the commitment holds the peak, every block held took 1.916 times as
  long as M36's switches (medians of three).
- **The census against the card.** With every block held the census's peak is the engine's measured peak (1.000 of
  it); with 2 blocks held it is above it, 1.081. The margin of 5 % was stated for the counts of 16 + 16 tokens; none
  was stated at this size. With the process and SP1's server beside, the census gives 64.0 GB and 59.1 GB, where the
  card's highest samples were 56.6 GB and 50.8 GB.
- **SP1's server's own memory**, sampled for the first time: 27.5 to 28.1 GB at its highest in each of the 15 SP1
  proofs. The census had derived it from M36's samples and taken 28.6 GB, 1.018 of the highest measured.
- **The blocks made again.** With 2 blocks held each request made its 11 blocks that go again 87 times, block 1 once,
  blocks 2 to 11 nine times and block 12 eight: the counts of 16 + 16 tokens.

### What it does not show

- **One card, one model.** One H200 ran the settings on GPT-2 124M only, one session each way; no other model's
  request ran with them on a card. M36's switches here run M37's program, on another machine than M36's, with no
  control between them: the figures are not set beside M36's record.
- **Llama 3.1 8B's setting is projected**: the card has no maker of the rotated template's blocks; the census takes
  one that reads the weights from `R`'s int8 copy and keeps only the stream before each block. (Section 21 counts it
  again with M39's maker, as built.)
- **No security claim.** The proof's bytes are the CPU prover's in every setting, so nothing about the proof changes.

## 21. Milestone M39: the witness of Llama 3's form on the card

On 19 Dec 2026 the card's table gained the witness of Llama 3's form of the rotated template, made a block at a time
as M36's makes GPT-2's (section 17), with the same proof word for word. With it the memory of M38 works for Llama too:
every block held (`CARD_MEMORY=all`), or N blocks held and each other block made again by the card where a pass reads
it (`CARD_MEMORY=N`). Gemma 3's form keeps the CPUs' witness. No card has run the new code: the run on a rented card
(`scripts/m39-gpu.sh`) waits for the maintainer's decision. The guest program is M37's, unchanged, and so are `R` and
every proof's bytes. On the laptop, 0 GPU-hours. Record:
[`../research/runs/M39-laptop.md`](../research/runs/M39-laptop.md); figures: `python3 -I model/m39_int8.py`,
`model/m39_census.py` and `model/m39_plan.py`. Llama 3.2 1B and Llama 3.1 8B are Meta's models, released under Meta's
Llama 3.2 and Llama 3.1 Community License Agreements; whoever runs `scripts/m30-setup.sh` is bound by them.

### What was built

- **The witness of Llama 3's form, a block at a time** (`crates/tensor-card/include/card/lwitness.cuh`,
  `src/lwitness.rs`). `LBlocks` has the calls of M36's `Blocks`: one for the embedding, one for a block of the model,
  one for the head, each from the stream before it, its cells and its products' outputs left on the card where the
  proof reads them. There is one pass for each operation of the library in that form: RMSNorm, the queries', keys' and
  values' product, the rotation by the statement's tables, the scores over keys shared by groups of heads, the mix, the
  gated MLP's activation, the embedding and the head, each domain padded as the statement pads it.
- **Its products as int8 products.** An operand is cut into pieces of 7 bits, the lower pieces from 0 to 127 and the
  top one signed, from -128 to 127; each pair of pieces is one product of int8 matrices with 32-bit sums (on a card
  cuBLAS's `cublasGemmEx`, on the host a loop), and the pieces' sums are added with their shifts in 64 bits. A linear
  layer's activations take 2 pieces and its int8 weights one (2 products); the scores' queries and keys 2 each (4);
  the mix's weights 3 and its values 2 (6). `model/m39_int8.py` derives from the statement's bounds
  (`crates/tensor/full/src/block.rs`) that no sum reaches 2^31 at any size the statement takes, Llama 3.2 1B's and
  Llama 3.1 8B's among them: the sum of a pair of pieces, which a card's int8 product holds in 32 bits, reaches at most
  0.124 of 2^31, and a product's whole sum, which the card keeps in a word of 32 bits, at most 0.9999 of it (Llama 3.2
  1B's first product, at the bound that the statement's width of the activations sets). A value its pieces do not hold
  is refused, never cut short.
- **The setting N for Llama** (`crates/tensor-card/src/engine.rs`, `Remake`; `src/witness.rs`, `Maker`). A block of
  Llama 3's form that goes keeps on the card its weights, as int8 matrices padded to 16 (`LLayer`), and the stream
  before it, and `LBlocks::again` makes it again where a pass reads it.
- **The hook** (`crates/tensor/model-prove`, `Counter::rparts`): the engine is asked for the rotated template's witness
  before the CPUs make it; the CPU prover's own counter answers nothing, and its proofs are as before.
- **What stays the CPUs', and the refusals.** The table is not asked for Gemma 3's form: its witness stays the CPUs'
  (`card_witness_by` gives `made_by=cpu refused=no`). It refuses a model of Llama 3's form whose heads or key heads are
  not powers of two, and a block with a value outside its cells or outside its pieces: the CPUs then make the witness,
  and `card_witness_by` gives the reason (`made_by=cpu refused="..."`). The setting N refuses a witness of Llama 3's
  form that the table did not make.
- **The census** (`tensor model-memory-form`) counts Llama 3's form with the card's witness as built: its products'
  outputs held on the card until the first batching, and each block that goes with its weights kept beside it.
- **The run on a rented card** (`scripts/m39-gpu.sh`, packed by `scripts/m39-bundle.sh`, held by
  `tests/m20/test_m39.py`): the card's check of the int8 products and of the witness, then Llama 3.2 1B's request of
  16 + 16 tokens four ways and of 512 + 512 tokens three ways, every proof the same bytes and each way's time of the
  witness, and a session of the latter at `all`. `python3 -I model/m39_plan.py` gives its GPU-hours: 0.93 (0.70 to
  1.50), 0.66 if it stops at the card's check (projected).

### What was held

| Check | Where | Result |
|---|---|---|
| The pieces' products against plain integer products: every product shape of Llama 3.2 1B and Llama 3.1 8B, the operands at their extremes and at random; more columns than a card takes at once | laptop, host's build | equal |
| A value its pieces do not hold, in A and in B, at 1, 2 and 3 pieces | laptop, host's build | refused |
| Every part of the witness of the three synthetic models of Llama 3's form, and of Llama 3.2 1B's request of 16 + 16 tokens, by value and by form, against the CPU witness; every block made again | laptop, host's build | equal, cell for cell: on Llama 3.2 1B's request 8,191 segments and 181 products' outputs |
| The proofs of the synthetic models of Llama 3's form in every way of the engine, the card's witness at `off`, `all`, 2 blocks and 1, against the CPU prover's | laptop, host's build | equal, word for word |
| Llama 3.2 1B's request of 16 + 16 tokens at a piece of 2^22, in four ways: the card's layout and count; with the trees and the witness on the card, at `off`, `all` and 2 blocks held | laptop, host's build | equal to the CPU prover's, word for word (2,385 s for the five proofs) |
| A wrong reply; Gemma 3's witness asked of the table; the setting N without the table's witness | laptop | refused as the CPUs refuse it; made by the CPUs; refused before any proof |

With 2 of Llama 3.2 1B's 16 blocks held on its request of 16 + 16 tokens, the first block was made once, the second 8
times, the thirteen between 9 times each and the last 7 times: 117 makings again (measured). The engine's own count of
its buffers on that request (measured on the host's build: what the engine holds, not a card's memory) was
15,719,448,768 B at its highest with the card's witness and the memory of M38 off, 5,303,801,008 B with every block held
and 5,702,023,872 B with 2: at 16 + 16 tokens a block's cells are small beside its weights, which each block that goes
keeps on the card to be made again. The table's witness of that request, compared with the CPUs', took 2.1 s by value
and 2.3 s by form, and the five proofs 2,385 s (measured on the laptop, with other runs sharing it for part of the
time).

### What it counts

The census (`tensor model-memory-form`) counts Llama 3's form with the card's witness as built: its products' outputs
held on the card until the first batching, as the card's witness of GPT-2 holds them since M36, and, for each block not
held, its weights and the stream before it, kept on the card to make it again. On Llama 3.2 1B's request of 16 + 16
tokens at a piece of 2^22 its peak is 1.00002 of the engine's own count with every block held and 1.0164 with 2 blocks
held, within the 5 % that `model/m39_census.py` takes from section 20 (derived beside measured). At 512 + 512 tokens and
a piece of 2^28 (derived; a card's peak projected), with the process's own memory on the card, 9.1 GB, and SP1's server
beside the prover, 28.6 GB, as section 19's census takes them:

| Model | Blocks held | The engine's peak | Of it, the products' outputs | The card's, SP1's server not beside | With it beside |
|---|---|---:|---:|---:|---:|
| Llama 3.2 1B | all 16 | 52.6 GB | 5.0 GB | 61.7 GB | 90.3 GB |
| Llama 3.2 1B | 2 | 30.9 GB | 1.3 GB | 40.0 GB | 68.6 GB |
| Llama 3.1 8B | all 32 | 123.8 GB | 13.2 GB | 132.8 GB | 161.4 GB |
| Llama 3.1 8B | 22 | 104.0 GB | 9.3 GB | 113.0 GB | 141.6 GB |
| Llama 3.1 8B | 18 | 92.9 GB | 7.8 GB | 102.0 GB | 130.6 GB |

Against an H200's 140,000 MiB (146.8 GB) and a line a tenth below, 132.1 GB (both assumed), Llama 3.1 8B with SP1's
server beside comes under the line with 18 of its 32 blocks held and under the limit with 22, where section 20's
census, whose witness was the CPUs', gave 25 and 31: the card's witness keeps its products' outputs on the card until
the first batching, 13.2 GB with every block held, where the CPUs' witness keeps them off the card. With 31 blocks held
the engine's peak, 128.7 GB, is above every block's: a block made again takes a slot, 2.6 GB, and 7.5 GB more while
it is made. Section 20's run on an H200 found the census of GPT-2 124M with the process and SP1's server beside above
the card's highest samples (64.0 GB against 56.6 GB with every block held), so these figures may be high; that is not
shown for Llama.

### What it does not show

- **Nothing about a card.** cuBLAS's int8 products, the products of a group of heads that share their keys, and the
  columns cut into pieces of 65,536 were run on the host's build only; the card's build of `card.cu` with cuBLAS was
  checked by clang's syntax check only (`scripts/m20-local.sh`). The witness's time and memory on a card are not
  measured.
- **Llama 3.2 1B's request of 512 + 512 tokens** was not compared cell for cell on the laptop: as M30 kept it, a full
  request runs on a rented card, where on the laptop the CPUs' witness of it would write 106 GiB of cells' files and
  hold up to 37.7 GiB resident (derived, M30). The run on a rented card compares it.
- **Llama 3.1 8B**: its product shapes (`tests/gemm.rs`) and its census only; its weights were not read here.
- **No security claim.** The proof's bytes are the CPU prover's in every setting, so nothing about the proof changes.
