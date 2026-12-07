# Stage 4, build B: how the tensor proof is built

Written on 7 Dec 2026 for roadmap item 9 ([`../plan/ROADMAP.md`](../plan/ROADMAP.md); decisions D-024 and D-025 in
[`../plan/DECISIONS.md`](../plan/DECISIONS.md)). Build B is a proof of the tensor work of a request, made beside the
zkVM by a prover of this project, which the program inside SP1 verifies, with SP1 as released.

**Nothing described here is built.** This note decides how build B is made, well enough for its first slice to
start, and gives a first cost per card. Every figure comes from one script, `python3 -I model/stage4_b.py`, which
takes its unit costs and counts from milestone M14 (`model/m14_verifier.py`); `--check` holds this note to it. The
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
| How an identity stays exact | A committed cell is a number below 2^16, shown by a lookup. A signed value is committed as the value plus 2^63, cut into four cells, so that a relation that holds in the field holds over the integers | 1 |
| The commitment | Reed-Solomon columns of 2^24 cells at rate 1/2; one Merkle tree over the rows, rows hashed with SHA-256 and the tree with SP1's Poseidon2; every claim on a commitment combined into one opening of the BaseFold kind, 203 queries | 2 |
| Commitments per request | One for the request, on either card; one for the weights, made once per model | 2 |
| Matrix products | Thaler's sumcheck. A result is never committed | 3 |
| Everything else | Rounding, clamps, norms, softmax, GELU and the arg-max are relations between cells, checked by zero-checks, and lookups into four tables, checked by one lookup argument a block | 3 |
| What stays plain guest code | The verifier itself, the tokens, the claim. Every operation of the forward pass is in the tensor proof | 4 |
| The verifier's gas | 5.45 x 10^7 PGU for GPT-2 124M and 7.12 x 10^7 for Gemma 3 270M (derived), under the 3 x 10^8 of D-024 | 4 |
| The model commitment | the claim's model commitment becomes `R`, the root of the weights' commitment; `H`, the SHA-256 of D-009, stays published beside it and is checked outside the proof | 5 |
| Where tensors live (Q20) | in a committed store outside the zkVM: the two commitments. The guest holds no tensor, only the proof | 2 |
| The tensor prover's time | Projected, not measured: under 10,000 times serving if the prover reaches about 1.7 to 1.8 % of the L40S's peak rates and 2.6 % of the H200's, over 20,000 times below about 0.8 to 0.9 % and 1.3 %. Not ruled out | 7 |
| The first slice | Milestone M15: one matrix product of GPT-2 124M with its rounding, clamp and GELU table, proved on a CPU, verified in SP1's guest | 8 |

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
    peak rates KoalaBear is the cheaper field on the card only if it needs fewer than 1.24 times the cells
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
- A signed value `x` with its rounding term is committed as `Z = x + half + 2^63`, cut into four cells. The script
  stops unless every such value is below 2^63 - 2^32 in magnitude. Then `Z` lies between 2^32 and 2^64 - 2^32. The
  four cells name an integer below 2^64, and the only integer below 2^64 that agrees with `Z` modulo p is `Z`
  itself: `Z + p` is 2^64 or more, and `Z - p` is negative. So the cells are the cells of `Z` and of nothing else.
- The quotient is read off the cells above the shift. Where the shift falls inside a cell, that cell is committed
  as two parts, each with a lookup of its own width.
- By induction every virtual value is the image of the integer the specification names, with the bound the
  specification gives it: a product result because its operands are range-checked cells and weights, each later
  value because it is built from cells by the relations above.

Values that are a row's own (a mean, a variance, a square root, a reciprocal) are held to their exact bounds, from
both sides, where a width of the table would leave room. An example: Gemma's norm divides a sum of squares of up to
2,048 terms, which reaches half the modulus. A quotient allowed any value below 2^53, times 2,048, passes the
modulus; so the quotient is held to its own bound, (2^26 - 1)^2.

This is the rule the systems read for this note also follow, each in its own field: VerInf derives a 64-bit field
from the bound of a dot product and guards its range checks against the field's representative of a negative
number; Sable keeps both sides of every relation below its prime and names the same attack on a rounding shift;
SASH's prover notes in its source that a prover who decomposes an accumulator plus the prime finds no valid cells;
FlashProve's verifier checks no-overflow conditions on its parameters (section 10).

### What the choice costs

- **In the guest.** M14 found that the field does not move the verifier out of its band. With this design's counts
  it still does not: KoalaBear's unit costs on the same counts give 5.29 x 10^7 PGU for GPT-2 124M against
  5.45 x 10^7 (derived). A row of the tree is 8 bytes a column where KoalaBear's would be 4.
- **On the card.** By the script's counts (assumptions, section 7), KoalaBear with the same cells would take
  3.48 s at the peak rates of the L40S against 4.30 s: a multiplication is cheaper and a codeword half as
  large, but the lookup arguments and zero-checks, which are most of the work, run in an extension of the same
  128 bits either way, and the script costs that extension's arithmetic alike for both fields.
- **The extension.** Challenges come from the extension of degree 2 that M14 measured. FlashProve and the
  implementation of WHIR use degree 3 with the same field. Which degree the soundness argument needs is open
  (Q30); degree 3 would raise the cost of a sumcheck round in the guest and on the card and was not measured.

## 2. The commitment

### Parameters

| Parameter | Value | Why |
|---|---|---|
| Code | Reed-Solomon over Goldilocks, rate 1/2, on a domain of 2^25 points | rate 1/4 costs 1.35 x the time on the card at the peak rates (derived, section 7); in the guest it would save a fifth of a gas that is already under the line |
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

The two openings are 24,071,304 PGU of GPT-2 124M's 5.45 x 10^7 and 27,544,146 of Gemma 3 270M's 7.12 x 10^7.

| One change | GPT-2 124M | Gemma 3 270M |
|---|---|---|
| as decided | 5.45 x 10^7 | 7.12 x 10^7 |
| KoalaBear^4's unit costs on the same counts (not a design: the cells are not exact there) | 5.29 x 10^7 | 6.99 x 10^7 |
| leaves hashed with Poseidon2 | 5.12 x 10^7 | 6.60 x 10^7 |
| rate 1/4, 124 queries | 4.34 x 10^7 | 5.86 x 10^7 |
| columns of 2^21 cells | 9.49 x 10^7 | 1.38 x 10^8 |
| columns of 2^26 cells | 5.32 x 10^7 | 6.71 x 10^7 |
| every side padded to a power of two | 5.65 x 10^7 | 7.15 x 10^7 |
| twice the cells and lookups | 6.48 x 10^7 | 8.74 x 10^7 |

Every row is under 3 x 10^8 PGU. The verifier's gas is not what limits build B; the card is. So each choice above
was made for the card.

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
card so that the proof has one format on both.

## 4. What stays plain guest code, and the verifier's gas

Every operation of the forward pass is in the tensor proof: the proof covers all of `SPEC-0003` and `SPEC-0004`,
sections 4. What the guest does as ordinary code on SP1 as released, with SP1's precompiles for SHA-256 and
Poseidon2 (derived from M14's unit costs; a round of degree 6 is projected from M14's degrees 2 and 3):

| Guest code | GPT-2 124M, PGU | Gemma 3 270M, PGU |
|---|---|---|
| Matrix-product sumchecks | 507,395 | 760,780 |
| Sums of squares of the normalisations | 708,950 | 2,023,009 |
| Zero-checks | 5,714,985 | 9,160,730 |
| Lookup arguments | 5,735,793 | 9,832,787 |
| Evaluation claims | 4,520,657 | 6,648,209 |
| Batching sumchecks | 36,822 | 38,694 |
| The two openings | 24,071,304 | 27,544,146 |
| The tokens in the embedding and the arg-max | 4,775,824 | 5,337,685 |
| The claim read and committed | 65,438 | 65,438 |
| The proof's input rows left out of SP1's report | 8,409,985 | 9,802,947 |
| **In all** | **5.45 x 10^7** | **7.12 x 10^7** |
| The proof read by the guest | 6.06 MB | 7.07 MB |
| At the rate of M12's full request on its third machine (projected, if proving time follows prover gas) | 6.28 s | 8.10 s |

Two of these rows are not the verifier: the tokens and the claim. The guest hashes no weights (section 5).

This is 3.0 times M14's larger figure for GPT-2 124M. M14 counted 4 cells a product result and one opening cost at
rate 1/4; this design has 16.2 cells a result, zero-checks M14 did not have, and 203 queries. It is 5.5 times
under D-024's line for GPT-2 124M and 4.2 times for Gemma 3 270M.

**SP1's own part of a request** is then the smallest compressed proof, 1.606 s on M12's third machine (measured),
plus the verifier's gas at that machine's rate: 7.88 s for GPT-2 124M and 9.71 s for Gemma 3 270M (projected).
With M14's two figures the same sum was 2.6 to 3.7 s for GPT-2 124M; this design's counts more than double it. On an
H200 SP1's smallest proof is not measured (Q28).

## 5. The model commitment (Q29)

Today's programs hash the whole weights file with SHA-256 inside the guest for every request (D-009). Kept in build
B that alone is 1.80 x 10^9 PGU a request for GPT-2 124M (projected, M14), over D-024's upper line.

**Decision.** In build B the guest does not see the weights. It checks an opening against `R`. This is the
direction D-025 gave (its second condition), written out.

- `H` is the SHA-256 of the weights file, as D-009 has it: 32 bytes, checked with `sha256sum`.
- `R` is the root of the weights' commitment of section 2: 32 bytes. It is a function of the file and of the
  commitment's parameters, with no secret and no randomness, so anyone with the file recomputes it. A script of
  this repository will do so; it comes with the first slice.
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

**Projected. No tensor prover exists and nothing here was measured on one.**

### How it is built

1. *Counts* (derived): the cells and lookups of section 3.
2. *Work a unit* (assumptions, `COST` in the script): for example 16 multiplications in the extension a cell over a
   zero-check; 43 multiplications and 29 additions a lookup, the figure Papini and Haböck give for a term of their
   sum; 400 bytes moved a lookup; four passes over an encoding. The first slice measures these on a CPU and
   replaces them.
3. *Instructions a unit of integer work* (assumptions, `MIX` in the script), each kind of instruction at its own
   rate (point 4). A Goldilocks multiplication is 24 instructions: its 64 x 64-bit product is eight 32-bit
   multiplies, two plain and six that carry, then 16 additions and subtractions with carry; at the rates below it
   takes 0.47 cycles of a multiprocessor. A multiplication in the extension is three of those and seven additions,
   1.84 cycles. SHA-256 is the operations its specification (FIPS 180-4, section 6.2.2) counts: 2,296 operations
   a block of 64 bytes, 600 additions, 672 rotations and shifts, 1,024 logical operations, 31.2 cycles, a rotation
   taken as one instruction at the rate of a shift. The other kinds are in the script.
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

| | GPT-2 124M, L40S | Gemma 3 270M, L40S | GPT-2 124M, H200 |
|---|---|---|---|
| Serving, GPU-seconds a reply | 0.026460 (measured, M12) | 0.039085 (measured, M12) | 0.010218 (asserted: the inference-proofs benchmark, release v1.0 of 4 Dec 2026; not reproduced) |
| 10,000 times serving | 264.6 s | 390.8 s | 102.2 s |
| Tensor proof at the peak rates (a floor) | 4.30 s | 6.92 s | 2.48 s |
| of which memory, integer lanes, tensor cores | 2.86, 1.43, 0.004 s | 4.61, 2.30, 0.006 s | 0.52, 1.96, 0.001 s |
| SP1's own part (section 4) | 7.88 s | 9.71 s | 7.88 s, the L40S's figure: not measured on an H200 |
| Share of the peak rates that meets 10,000 times | 1.68 % | 1.82 % | 2.63 % |
| Share that meets 20,000 times | 0.83 % | 0.90 % | 1.26 % |
| At three times the serving run's share | 59 s, 2,528 times | 78 s, 2,256 times | 34 s, 4,101 times |
| At the serving run's share | 177 s, 6,988 times | 235 s, 6,273 times | 102 s, 10,759 times |
| At a third of it | 531 s, 20,367 times | 706 s, 18,321 times | 306 s, 30,735 times |

In the last three rows the seconds are the tensor proof alone and the multiple includes SP1's part. The H200 column
uses the L40S's serving share, since no serving run of this project was made on an H200. Gemma 3 270M on an H200 is
not estimated: no serving time of it on that card is known here.

**Reading it.** The estimate does not rule build B out on either card: it is not over 20,000 times serving on both
cards even at its best, which is the condition of item 9's stop rule, under which the maintainer decides before the
first slice. It does not show that build B meets 10,000 times either. On the L40S build B meets the goal if its
prover reaches 1.68 % of the peak rates for GPT-2 124M and 1.82 % for Gemma 3 270M, and misses 20,000 times below
0.83 % and 0.90 %: the serving run's share is above the first, and a third of it falls just under the second for
GPT-2 124M and just over it for Gemma 3 270M. On the H200 the prover needs 2.63 % for the goal and 1.26 % for
20,000 times: the serving run's share of the L40S, 2.43 %, gives 10,759 times, just over the goal, and a third of it
30,735 times. The H200 needs the larger share because its integer lanes, slower than the L40S's, are 79 % of its
floor, against 33 % on the L40S. The three shares are assumptions, not bounds: a first GPU prover can reach
less.

Where the time goes at the peak rates, GPT-2 124M on the L40S: the lookup arguments are 52.7 %, the batching
sumcheck with the rows opened again 16.5 %, encoding 15.5 %, zero-checks 10.5 %, hashing 3.7 %, the forward pass and
its cells 1.2 %. The tensor cores are nearly idle: the work that grows with the model is mostly passes over
memory on the L40S, and integer instructions on the H200.

**One more reading, from this repository's own record.** SP1 prices its own prover's work as prover gas, three for
a cell of its tables and one for a constraint, over 191 (`model/m13_precompile.py`). Priced the same way, build B's
cells and relations are 6.40 x 10^7 PGU for GPT-2 124M and 9.94 x 10^7 for Gemma 3 270M, which at the measured rate
of M12's full requests on the third machine is 7.4 s and 11.3 s (projected, if a cell of build B cost the prover
what a cell of SP1's tables costs). It reads low: build B's elements are twice as wide. It is a check of the order
of magnitude from a rate measured on the same card, and it compares no two provers.

### What would change it

| If | Then |
|---|---|
| the work a cell is twice the script's | every time doubles; the shares needed double |
| integer work takes other instructions than `MIX` assumes, for example a Goldilocks multiplication with fewer extended-precision multiply-adds | the integer lanes' time follows: 79 % of the H200's floor, 33 % of the L40S's |
| the cells are cut to the weights file at hand | fewer cells: the counts above allow every valid file, with shifts from 1 to 62; a real file's shifts leave most values far narrower (Q31) |
| the codeword is kept on the H200, which has the memory | the second encoding goes |
| lookups are batched so that fewer bytes move a lookup | the largest term falls |
| rate 1/4 | 1.35 x the time at the peak rates |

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

**Sizes** (derived; every side padded, as the slice does):

| | 16 positions | 1,024 positions |
|---|---|---|
| Product results | 49,152 | 3,145,728 |
| Cells | 917,824 | 42,225,664 |
| Lookups | 717,120 | 45,895,680 |
| Verifier in the guest, predicted from M14's unit costs | 2.01 x 10^7 PGU | 2.35 x 10^7 PGU |

**What is built.** A prover and a verifier in Rust in a workspace of their own, with no dependency on SP1; a guest
program of its own that runs that verifier, with its own key. `crates/guest`, `crates/guest-gemma3`, `crates/model`,
`crates/gemma3`, `crates/claim` and `crates/check` are not touched, so both recorded programs and their keys stand.
The prover runs on the CPU. No GPU is used.

**Exit test** (`scripts/m15-exit-test.sh`, 0 GPU-hours, on the laptop):

1. With the real `FC_W` of block 0 and activations from the integer model's own forward pass on a prompt of this
   repository, at 16 and at 1,024 positions: the prover makes a proof; the verifier accepts it natively; `u` equals
   what `crates/model` computes.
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

**Tamper cases.** A refused case shows that this change was refused, and nothing about changes that were not tried.

| # | Change | Must be refused by |
|---|---|---|
| 1 | one activation changed after the commitment | the opening of the request |
| 2 | one weight, one multiplier, one table entry changed | the opening of `R` |
| 3 | another `R` in the claim than the proof was made for | the opening of `R` |
| 4 | one output `u` moved by 1 | the lookup in `GELU` |
| 5 | the cells of `x + 2^63 + p` in place of those of `x + 2^63` | a range lookup: a cell is not below 2^16 |
| 6 | a quotient and remainder that satisfy the rounding relation in the field and not over the integers | the range lookups |
| 7 | a part of a split cell outside its width | the range lookup with that width |
| 8 | a clamp flag set on a value inside the bounds, and not set on one outside | the clamp's relations |
| 9 | an exception that is negative | the range of the exceptions |
| 10 | the wrong branch of GELU | the branch's relation or its exception |
| 11 | a count of uses changed | the lookup argument's final check |
| 12 | one message of a sumcheck, and one claimed evaluation, changed | the round check that follows |
| 13 | one opened row, and one node of a Merkle path, changed | the path |
| 14 | fewer queries than the parameters ask, a truncated proof, bytes after the proof | the reader of the proof |

**Stop rules.**

- Any case of rows 5 or 6 accepted: stop. The field's exactness is the first condition of D-025.
- A unit of the guest (a round, a path, an element folded) measured at more than twice M14's unit cost in the
  same field: stop and find out why before going on.
- The verifier's gas for a full request, derived again from the slice's measured units, over 3 x 10^8 PGU: stop;
  D-024's rule then points away from B.
- Section 7's estimate, run again with the slice's measured counts, over 20,000 times serving on both cards at the
  serving run's share: record it and stop; the maintainer decides before any GPU work.
- A local run expected to take over 30 minutes: ask first.
- 10 working days without the exit test passing (a proposal; the maintainer sets it): record what works and what
  does not, and stop.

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
two of SP1's precompiles. C would matter if SP1's own part were what limits a request. At 7.88 s of the L40S's
264.6 s it is not; of the H200's 102.2 s it is a larger share, which Q28 has to measure first. C reopens with D-024's
condition: if SP1 offers a way to verify an outside proof in its recursion.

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
| How fast the prover is on a card | Q26: this note's estimate is projected; the first slice measures the work a cell, and roadmap item 13 the cards |
| Whether WHIR replaces the opening | Q27 |
| SP1's smallest proof on an H200 | Q28 |
| The degree of the extension | Q30 |
| Cells cut to the weights file, and the width of a cell | Q31 |
| Boxes for the full requests, and their cost in claims | Q32 |
| The size of the table of exceptions for real requests | Q33 |

The largest risk left is the first: the share of a card's peak rates that a prover of this kind reaches on
integer lanes and memory passes. The estimate needs about 1.7 % on the L40S and 2.6 % on the H200, and nothing in
this repository has measured it.
