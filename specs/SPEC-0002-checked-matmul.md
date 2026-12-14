# SPEC-0002. Checked matmul in the guest (design 2)

Status: **Draft**, 22 Nov 2026 (first written 20 Nov 2026; status words of sections 1, 6, 9, 11 and 14
updated 23 Nov 2026; the digest of the hints of section 6 changed at milestone M7, 24 Nov 2026,
decision D-011; at milestone M12, 28 Nov 2026, the order of the pass of section 4.1 and the batch of
requests of sections 6, 8 and 10; at milestone M13, 29 Nov 2026, a paragraph of section 11). Not reviewed. It makes no security claim.
Sections 2 to 8 write down what milestone M3 built for the integer GPT-2 of `SPEC-0003`, exactly enough
for a second implementation. Section 9 is a sketch, not a proof, and no security level may be claimed
from it or from anything else in this document. Milestone M4 added tamper tests (section 13). They
changed nothing in what is specified here, and a tamper test that passes shows that one change was
rejected, not that the check rejects every wrong value. The technique is Freivalds' check (1977), long used
inside circuits for machine learning; nothing here is new (`docs/03-prior-art.md`).

## 1. Idea

The guest does not compute a matrix product. The host computes it, hands the result to the guest as a
hint, and the guest checks the hint with a random projection. For a product with a weight matrix the
check costs one pass over the matrix per proof instead of one per token.

What was built with it (milestone M3 of `plan/BUILD-PLAN.md`): mode checked of the guest in
`crates/guest`, with the check in `crates/check`. It runs in SP1's local executor. At part A of milestone M5
one run of it, on a small synthetic model, was proved with SP1's CPU prover, and at part B, on 22 Nov 2026,
GPT-2 124M on the requests of 16 + 16 and 64 + 64 tokens, once each, with SP1's GPU prover
(`research/runs/M5-exit-test.md`); at milestone M6, on 23 Nov 2026, the full request of 512 + 512 tokens,
once, in the same way (`research/runs/M6-exit-test.md`). That says nothing about what the check is worth.
What was measured of the check is in `research/runs/M3-exit-test.md`.

## 2. Setting

The model is the integer GPT-2 of `SPEC-0003`, semantics identifier `intgpt2-v1`, with the configuration
of its weights file: `L` blocks, `H` heads, width `d`, MLP width `F`, vocabulary `V`, `d_head = d / H`.
Its section 7 lists the seven kinds of matrix product of the forward pass. Those are what is hinted and
checked, and nothing else is:

| # | Product, for position `t` | Hinted results | Operands the guest holds |
|---|---|---|---|
| 1, 4, 5, 6 | `y = a * W^T`, `W` one of `ATTN_W`, `PROJ_W`, `FC_W`, `MPROJ_W` of a block | `rows(W)` | the int8 matrix `W`; the activations `a`, at most 14 bits and a sign |
| 7 | `y = a * HEAD_W^T`, at the positions that predict a reply token | `V` | the int8 matrix; the activations |
| 2 | scores of head `h`: `s[j] = q_h[t] . k_h[j]` for `j = 0..t` | `t + 1` | queries and keys, at most 12 bits and a sign |
| 3 | mix of head `h`: `o[c] = sum_{j<=t} p[j] * v_h[j][c]` | `d_head` | attention weights, each from 0 to 2^16; values, at most 14 bits and a sign |

The operands are not hinted. The guest computed them itself, as ordinary code, from the token ids and
from products it has already checked. Operands and results are held in 32-bit words; `SPEC-0003`,
section 7, shows that every true result is at most 2^31 - 1 in magnitude. A hinted result is a 32-bit
word and nothing else is required of it.

A request has a prompt of `P >= 1` tokens and a reply of `R >= 1` tokens. The forward pass runs over the
`T = P + R` positions of the prompt followed by the reply. Since milestone M12 one run of the guest may
check a batch of `N >= 1` requests, each with its own `P`, `R` and `T`; sections 3 to 5 describe one
request, and section 10 says what a batch shares and what it does not. The first draft of this document spoke of int8
activations; the integer GPT-2 does not have them, and the operand widths above are the ones of the
build.

## 3. The field and the two challenges

- The field is the integers modulo `p = 2^61 - 1`. A field element is an integer from 0 to `p - 1`.
- An integer `x`, of either sign, stands for the field element `x mod p`, the remainder from 0 to `p - 1`.
- **Every check is made twice, with two challenge vectors.** A challenge of a check is therefore a
  vector of pairs `(r[i][0], r[i][1])` of field elements, and every sum below is a pair of sums, one
  with the entries of copy 0 and one with those of copy 1. A check passes if both of its equations hold.
- Two integers are *equal in the field* if their difference is a multiple of `p`.

A hinted result and the product it stands for differ by less than 2^32, which is below `p`, so they are
equal in the field only if they are equal (derived, `python3 -I model/m3_bounds.py`).

Two challenge vectors in a 61-bit field are the working assumption of `plan/ARCHITECTURE.md`. Whether
they are enough, and for what, is not established (section 9).

## 4. The checks

Each check has a *label*: the number of the product (1 to 7), the block `l` (0 for product 7) and the
head `h` (0 for products that have none). Its challenge vector is derived from the label (section 6).
Positions are processed in increasing order. All sums are over the integers and compared in the field.

### 4.1 A product with a weight matrix (products 1, 4, 5, 6, 7)

For the matrix `W` with `m` rows and `n` entries per row, label `(k, l, 0)`:

1. `r` is the challenge vector with that label, of length `m`.
2. Once per matrix: `v[j] = sum_i W[i][j] * r[i] mod p` for `j = 0..n-1`. This is the pass over the
   weight matrix: `m * n` multiply-accumulates. It is made when the first product with this matrix is
   checked and never again, whatever the number of positions and of calls of the forward pass.
   The order in which the terms of these sums are added is not part of this specification: each sum
   is taken over the integers and reduced once (section 7), so every order gives the same `v[j]`.
   Until milestone M12 the build added them column after column, each over all rows; since then
   block after block of 1,024 rows, and inside a block column after column, two rows a step, so
   that a zkVM that charges a shard for each word of memory it touches the first time meets each
   word of the matrix about once (`research/evidence/sp1-findings.md`, section H16). A test holds
   the two orders to the same values (section 13).
3. For each position `t` with activations `x[0..n-1]` and hinted results `y[0..m-1]`, require

   ```
   sum_i y[i] * r[i]  =  sum_j x[j] * v[j]        in the field, for both copies
   ```

   That is `m + n` multiply-accumulates per position.

The embedding reads `HEAD_W` too (`SPEC-0003`, section 4.2); that is a lookup, not a product, and is
not checked here.

### 4.2 The scores of a head (product 2)

For block `l` and head `h`, label `(2, l, h)`, with `q[t]` and `k[t]` the query and key of position `t`
(`d_head` entries each):

1. `r` is the challenge vector with that label, of length `T`: one pair per position of the request.
2. A running sum `u`, `d_head` field elements per copy, starts at 0.
3. For each position `t` in increasing order, with hinted scores `s[0..t]`:

   ```
   u[c]  =  (u[c] + k[t][c] * r[t]) mod p         for c = 0..d_head-1
   require   sum_{j<=t} s[j] * r[j]  =  sum_c q[t][c] * u[c]      in the field, for both copies
   ```

   That is `2 * d_head + t + 1` multiply-accumulates.

### 4.3 The mix of a head (product 3)

For block `l` and head `h`, label `(3, l, h)`, with `v[t]` the value of position `t` (`d_head` entries)
and `p[0..t]` its attention weights:

1. `r` is the challenge vector with that label, of length `d_head`.
2. For each position `t` in increasing order: `z[t] = sum_c v[t][c] * r[c] mod p`, kept for all later
   positions. Then, with hinted results `o[0..d_head-1]`:

   ```
   require   sum_c o[c] * r[c]  =  sum_{j<=t} p[j] * z[j]         in the field, for both copies
   ```

   That is `2 * d_head + t + 1` multiply-accumulates.

### 4.4 State, and what a failure does

The forward pass of a request is made in several calls (section 8). The state of a check lives across
them: the challenge vector and `v` of each matrix, the running sum `u` and the count of positions of each
scores check, and the list `z` of each mix check. A scores or mix check requires that the positions it is
given continue where the call before stopped.

If a check fails the guest stops with a panic, which SP1 reports as exit code 1, and commits nothing. So
does a number of hints other than the one the request implies, before any check is made, and a hint left
unused after the forward pass (section 8). In the guest the check that fails first stops the run; the
native implementation reports the first failure with its product, block, head and position.

The guest names the failure too, in the message of its panic: `mode checked rejects: Check { request: N,
kind: K, block: B, head: H, position: T }`, with the request of the batch, counted from 0 (always 0 for
one request; the field is there since milestone M12), the kind of product, the block (the number of
blocks, `L`, for product 7), the head and the position of the first check that failed; for a wrong number of hints,
`the hints do not have the length the request implies: Length { expected: Some(N), found: M }`. The
message reaches the host on the guest's standard error. The tamper tests of milestone M4 require the
exit code, the empty public values and this message together (`crates/README.md`, "Tamper tests").
Which exit code a failed check should end with is an open point (section 14).

## 5. How many multiply-accumulates

One multiply-accumulate is one term of one sum of section 4, taken with both copies of the challenge: one
integer multiplied by two field elements, each product added to its own sum. Per request:

| Part | Multiply-accumulates |
|---|---|
| the passes over the weight matrices | `L * (3d*d + d*d + F*d + d*F) + V*d` |
| the per-position sums of products 1, 4, 5, 6 | `L * T * ((3d + d) + (d + d) + (F + d) + (d + F))` |
| the per-position sums of product 7 | `R * (V + d)` |
| the two attention checks | `2 * L * H * (2 * T * d_head + T * (T + 1) / 2)` |

For GPT-2 124M. The native run of the check counts the multiply-accumulates as it makes them and prints
the counts in its line `CHECKED` (`research/runs/M3-exit-test.md`, sections 2 and 4); they are the counts
the formulas give, and `python3 -I model/m3_checked.py` stops if they are not.

| Request | Weight passes | Per-position sums | Attention checks | Integer multiply-adds of the products themselves |
|---|---|---|---|---|
| 16 + 16 tokens | 123,532,032 | 5,534,992 | 1,331,712 | 3,345,199,104 |
| 512 + 512 tokens | 123,532,032 | 177,119,744 | 188,891,136 | 1.164 x 10^11 |

For 16 + 16 tokens the three together are 130,398,736, which is 25.7 times fewer than the multiply-adds
of the products (derived, same script; the last column from `model/designs.py`).

## 6. The seed and the challenges

The guest has no verifier to send it random numbers. It derives its challenges from a hash of everything
it was given. Two hashes do it. The seed and the challenge vectors are SHA-256, as built since
milestone M3 and decided on 23 Nov 2026 (`plan/DECISIONS.md`, D-009, which settled P-8). The digest of
the hints is a sponge over SP1's Poseidon2 permutation since milestone M7 (D-011, 24 Nov 2026); until
then it was the SHA-256 of the hints as bytes, and the tag of the seed was `intgpt2-check-v1`.

**Order.** The guest reads all hints and hashes them before it derives anything.

**The digest of the hints.** The hints are the values of section 8, each a 32-bit integer. Their digest
`D` is the following sponge, which follows the construction of `Poseidon2ByteHash::hash` of SP1's crate
`sp1-lib` 6.10.0 (`src/poseidon2.rs`, lines 81 to 109; read in its source, and the repository's digest is
tested against a second implementation written from this section, byte by byte: `crates/sp1/tests/digest.rs`):

- The permutation is SP1's Poseidon2 over its field KoalaBear, of modulus `q = 2^31 - 2^24 + 1`, on a
  state of 16 elements, with SP1's own constants (`sp1_primitives::poseidon2_init`). This document does
  not write the constants down, and neither does the repository: the guest applies the permutation with
  SP1's precompile, and the native code with SP1's crate.
- The state starts at zero. A block is 8 elements; absorbing it means writing it over elements 0 to 7
  of the state and applying the permutation (a sponge in overwrite mode, as SP1's `Poseidon2State`).
- The hints are taken as bytes, each value little-endian, as section 8 writes them. The first block
  holds their number of bytes as a little-endian unsigned 64-bit integer followed by 16 zero bytes.
  Then come the bytes in blocks of 24, the last one filled up with zero bytes. A block of 24 bytes is 8
  elements of 3 bytes each, little-endian: element `i` is `b[3i] + 256 b[3i+1] + 65536 b[3i+2]`.
- `D` is elements 0 to 7 of the state after the last block, each as a little-endian unsigned 32-bit
  integer: 32 bytes.

Every element is below `2^24`, hence below `q`, as SP1's precompile requires of its input, and the 24
bytes of a block can be read back from its elements. With the number of bytes in the first block, the
encoding of a list of values into blocks is injective. Six values make one block. For the hints of the
request of 512 + 512 tokens that is 32,612,438 blocks and the first one, 32,612,439 calls of the precompile
(the `SYSCALL POSEIDON2` line of step 1 of `research/runs/M7-exit-test.md`); from step 2 on the guest takes
the digest of its logits with the same sponge, and the line says 36,901,038 for that request.

The guest writes `D` on its standard error as a line `hints digest` followed by 64 hexadecimal digits.
That line is a test aid, as the digest of the logits is (`specs/SPEC-0001-claim.md`, section 8): the
host compares it with its own computation of `D`, which is how the native implementation is held to the
precompile. It is not part of the public values.

**Seed.** `seed = SHA-256(M)`, 32 bytes, where the message `M` is these bytes one after the other. Every
length and every token id is a little-endian unsigned 32-bit integer.

| Part of `M` | Bytes |
|---|---|
| the ASCII string `intgpt2-check-v3` | 16 |
| the model commitment (`SPEC-0003`, section 6) | 32 |
| the length of the semantics identifier | 4 |
| the semantics identifier | that many |
| the number of requests, `N` | 4 |
| for each request, in order: `P`, then the `P` prompt token ids | 4 + 4 P |
| and `R`, then the `R` reply token ids | 4 + 4 R |
| the digest of the hints of all requests, `D` above | 32 |

The ASCII string names this derivation. It was `intgpt2-check-v2` from milestone M7, when the digest of
the hints changed, and is `intgpt2-check-v3` since milestone M12, when the message came to hold the
requests of a batch with their number first. For one request `N` is 1. The same tokens cut into other
requests, or the same requests in another order, are another message (tested:
`tests/vectors/check.txt`, the lines `batchseed`).

**Challenge vectors.** Entry `e` (counted from 0) of copy `c` (0 or 1) of the challenge vector with the
label `(k, l, h)` is made of

```
D = SHA-256( seed, then the four bytes k, l, h, c, then floor(e / 4) as a little-endian unsigned 32-bit integer )
```

a message of 40 bytes. Split `D` into four little-endian unsigned 64-bit words; take word `e mod 4`; keep
its low 61 bits; if that value is `p` itself, the entry is 0, otherwise it is that value. So one hash
gives four consecutive entries of one copy, and the entries of the two copies come from different hashes.

Every entry is drawn on its own: no entry is a power or another function of another entry. One value is
not uniform by construction: 0 comes from two of the 2^61 strings of 61 bits, every other field element
from one (`python3 -I model/m3_bounds.py`).

A challenge vector is a function of the seed and the label alone. The implementation derives each vector
when its check is first needed, which is after every hint was hashed; deriving them all at the start
would give the same values.

Lengths: a product with a matrix of `m` rows needs `m` pairs; a scores check `T` pairs, for a batch the
`T` of its longest request; a mix check `d_head` pairs. For GPT-2 124M that is 147,025 pairs for a request of 16 + 16 tokens and 289,873 for
512 + 512 (the `CHECKED` lines of the runs; for 16 + 16 also derived, `python3 -I model/m3_checked.py`).

## 7. Why no sum overflows

The implementation adds the products of a sum into a signed 128-bit integer and reduces modulo `p` once,
at the end of the sum; only the running sum `u` of section 4.2 is reduced at every step. That is exact as
long as the magnitudes of the terms of a sum add up to less than 2^127. The table gives that total for
every sum, twice: for any valid weights file and any 32-bit words as operands and hints ("any file": the
largest model a weights file may describe has a vocabulary of 2^24, 16,384 inputs to a matrix, 65,536
positions and up to 4,096 entries per head), and for GPT-2 124M with the operand bounds of `SPEC-0003`.
Every figure is derived: `python3 -I model/m3_bounds.py` prints the table and stops with an error if a sum
does not fit.

| Sum | Any file | GPT-2 124M |
|---|---|---|
| pass over a weight matrix: `sum_i W[i][j] * r[i]` | below 2^92 | below 2^84 |
| weight product, hinted side: `sum_i y[i] * r[i]` | below 2^116 | below 2^108 |
| weight product, operand side: `sum_j x[j] * v[j]` | below 2^106 | below 2^87 |
| scores, running sum: `u[c] + k[t][c] * r[t]` | below 2^93 | below 2^73 |
| scores, hinted side: `sum_{j<=t} s[j] * r[j]` | below 2^108 | below 2^101 |
| scores, operand side: `sum_c q[t][c] * u[c]` | below 2^104 | below 2^79 |
| mix, per position: `z[t] = sum_c v[t][c] * r[c]` | below 2^104 | below 2^81 |
| mix, hinted side: `sum_c o[c] * r[c]` | below 2^104 | below 2^97 |
| mix, operand side: `sum_{j<=t} p[j] * z[j]` | below 2^108 | below 2^77 |
| difference of the two sides of a check | below 2^117 | below 2^109 |

All 10 are below 2^127. The bounds of the first column do not rest on the clamps of the forward pass:
they hold whatever the hints and the weights are. The reduction itself takes any signed 128-bit integer
(same script). An implementation that reduces more often gives the same field elements.

## 8. The hints: order, encoding, number

**The calls.** The forward pass over the `T` positions is made in up to three calls, in this order:

| Call | Positions | Output head |
|---|---|---|
| A, only if `P > 1` | `0` to `P - 2` | not evaluated |
| B | `P - 1` to `P + R - 2` | evaluated at every position: these are the positions that predict a reply token |
| C | `P + R - 1` | not evaluated |

Position `P + R - 1` holds the last reply token, which predicts nothing; it is processed so that a request
has the positions the yardstick counts.

**The order.** The hints are the results of the products in the order in which the forward pass needs
them. For each call, with `first` its first position and `n` its number of positions:

```
for block l = 0 .. L-1:
    product 1: for each position of the call, in order: 3d results
    for head h = 0 .. H-1:
        product 2: for each position t of the call, in order: its t + 1 scores, j = 0 .. t
        product 3: for each position of the call, in order: d_head results
    product 4: for each position of the call, in order: d results
    product 5: for each position of the call, in order: F results
    product 6: for each position of the call, in order: d results
then, in call B only:
    product 7: for each position of the call, in order: V results
```

So the scores of head `h` are followed by the mix of head `h`, then come the scores of head `h + 1`.

**The encoding.** Each hinted value is a little-endian signed 32-bit integer. The hints of a request are
those values one after the other, with no header, no padding and nothing after the last. The digest of
the hints is `D` of section 6 over these bytes (until milestone M7 it was their SHA-256).

**A batch** (milestone M12; section 10): the hints of its requests in this order, request after
request.

**The number.** A request has exactly

```
N = L * T * (3d + d + F + d)  +  L * H * T * (T + 1) / 2  +  L * H * T * d_head  +  R * V
```

hinted values. For GPT-2 124M: 3,829,264 for 16 + 16 tokens, 15,317,056 bytes; 195,674,624 for
512 + 512 tokens, 782,698,496 bytes (derived, `python3 -I model/m3_checked.py`; `model/m1_products.py`
gives the same count from the list of `SPEC-0003`).

**What the guest requires.** It reads the hints as one buffer. Their number must be `N`: fewer, more, or
a number of bytes that is not a multiple of four, and the guest stops before it checks anything. After
the forward pass every hint must have been taken. The cut into calls is part of this specification
because it fixes the order; `intgpt2_check::calls` is the one place in the code that makes it, and the
guest, the witness and the native check take it from there.

Once the number is `N`, the forward pass of the request takes exactly `N` values in this order, so in
the guest as built the last requirement cannot fail, and neither can the implementation's refusal of a
product asked for out of order. No input of the tamper tests reaches either; they are tested natively
by driving the check directly (`crates/check/tests/synthetic.rs`).

The order above was written out a second time, from this section alone, for the tamper tests of
milestone M4 (`Layout` in `crates/host/src/tamper.rs`). A test compares it with the products the
forward pass asks for, and it is what tells those tests which check a changed hint must fail.

The host makes the hints with the command `intgpt2 witness`: a native run of the same forward pass in the
same calls, with every product computed and written down.

## 9. Soundness sketch (not a proof)

This section is a sketch of an argument that has not been written out, let alone reviewed. Nothing in it
is a claim about the guest that was built.

Take one position of a product with a weight matrix and suppose the hinted `y` is not `x * W^T`. Then
`delta = y - x * W^T` is a vector of integers that is not zero and, by section 3, not zero in the field.
The check compares `sum_i y[i] * r[i]` with `sum_j x[j] * v[j] = sum_i (x * W^T)[i] * r[i]`, so it passes
for one copy exactly when `sum_i delta[i] * r[i] = 0` in the field. If `r` were uniform and independent
of `delta`, that would happen with probability `1 / p` for one copy, and for both with `1 / p^2` if the
copies were independent. The attention checks have the same shape.

What stands between this and a statement about the build:

- The challenges are not random. They are a hash of the hints, among other things, and a prover can try
  many sets of hints. If the hash behaves like a random oracle and the prover makes `Q` hash evaluations,
  the usual bound multiplies the probability by about `Q`. Whether two copies in a 61-bit field are then
  enough for a stated level has not been worked out (`docs/05-open-questions.md`, Q8).
- The operands of a check depend on earlier hints. They are functions of the hints and the public
  inputs, so they are fixed once the digest is; that the argument above then composes over all the checks
  of a request, which share one digest, has to be shown (Q9).
- The entries are not exactly uniform (section 6), and the two copies come from one hash function with
  different inputs.
- A proof made with this guest would also rest on SP1's own soundness level. How the two combine is open.
- The guest binds the weights by SHA-256 (`plan/DECISIONS.md`, D-009) and, since milestone M7, the hints by
  the Poseidon2 sponge of section 6 (D-011). Whatever this sketch assumes of the hash that gives the seed
  now has to hold of a digest made with SP1's sponge over SP1's permutation, which this repository has
  not analysed; its construction is SP1's, read in SP1's source.

Until this is written and read by a second person, no document of this repository says that the check is
sound, and no security level is stated.

## 10. Sharing across tokens and requests: a batch

One challenge vector serves all positions of a matrix (section 4.1), so the pass over the matrix is paid
once per run of the guest. Since milestone M12 a run may hold a batch of `N` requests on one model, and
the pass is then paid once per batch, which is once per proof. What was built:

- **The hints of a batch** are the hints of its requests, one request after the other in the order of
  the claim, each in the order of section 8, with nothing between them. Their number must be the sum of
  the numbers of section 8 over the requests.
- **One digest, one seed.** The guest hashes all hints of all requests into one digest `D` before it
  derives anything, and the seed is taken of the whole batch (section 6). So every challenge depends on
  every hinted value of every request.
- **A product with a weight matrix** (products 1, 4, 5, 6, 7) keeps its challenge vector `r` and its `v`
  from one request to the next. A position of any request is checked against the same `r` and `v`: the
  positions of all requests are, for this check, the rows of one product with the matrix. The pass is
  made at the first product with the matrix, in whichever request that is.
- **The two attention checks stay per request.** Their challenge vectors, which depend on the seed and
  the label alone, are derived once and shared: a scores check has as many pairs as the longest request
  has positions, and a request uses the first `T` of them. The running sum `u` and the count of
  positions of a scores check, and the list `z` of a mix check, start again at zero with each request,
  because keys and values are a request's own.
- **The requests are run one after the other**, each from an empty state and in its own calls
  (section 8). A failed check names its request (section 4.4). The rule that each reply token is the
  top token is applied after the forward pass of each request.

One request is a batch of one: the same program, the same order of hints, and, apart from the tag and
the count in the message of the seed, the derivation as before M12.

What a batch saves is measured in `research/runs/M12-exit-test.md`: the hash of the weights file, the
passes over the weight matrices and the challenge vectors are paid once. Section 9 has nothing on
batches: that the sketch there carries over to challenges shared by several requests has not been
argued, and like everything else in this document the batch makes no security claim. The tamper tests of
a batch (`crates/README.md`, "Several requests in one proof") show that the changes they try are
refused: a token of one request changed, two requests exchanged, a request repeated or left out, and the
number of requests changed in the bytes of the claim.

## 11. What it costs

Measured in SP1's local executor at milestone M3 (`research/runs/M3-exit-test.md`; derived figures
`python3 -I model/m3_checked.py`). These are cycles of this project's guest program, not a benchmark of
SP1, and nothing was proved.

| | Request of 16 + 16 tokens | Request of 512 + 512 tokens | Grade |
|---|---|---|---|
| cycles of the whole run, mode checked | 3,260,186,740 | 22,108,731,834 | measured |
| prover gas reported | 4,557,022,592 PGU | 31,330,818,140 PGU | measured |
| mode plain on the same request | 24,147,804,228 cycles (milestone M2) | 8.60 x 10^11 cycles | measured; projected from that run |
| one multiply-accumulate, pass over a weight matrix | 19.025 cycles | 19.025 cycles | derived |
| one multiply-accumulate, per-position sums | 18.020 cycles | 18.017 cycles | derived |
| one multiply-accumulate, the two attention checks | 26.551 cycles | 19.863 cycles | derived |
| one pair of challenges | 389.8 cycles | 389.4 cycles | derived |
| one hinted value, hashed and copied | 15.14 cycles | 15.13 cycles | derived |

A multiply-accumulate is the unit of section 5: an integer times two field elements. The inner loops are
plain Rust as the compiler left it: 19 instructions for an int8 weight with a pair of challenges and 18
for a 32-bit word with a pair (`python3 -I model/guest_loops.py`). `model/designs.py` assumed 15 before
this milestone and now reads the measured rates. The attention checks cost more per multiply-accumulate
on a short request, where most of their terms are per position and the running sum `u` is reduced at
every step.

Binding by SHA-256 is a large part of the cost in prover gas: section 14 and `plan/DECISIONS.md`, the figures
beside P-8, which D-009 settled.

**After milestone M7** (`research/runs/M7-exit-test.md`; derived figures `python3 -I model/m7_guest.py`),
with the digests of the hints and of the logits by the Poseidon2 sponge of section 6 and the code outside
the products tuned without changing an integer. Measured in SP1's executor, nothing proved:

| | Request of 16 + 16 tokens | Request of 512 + 512 tokens | Grade |
|---|---|---|---|
| cycles of the whole run, mode checked | 3,188,878,237 | 18,836,985,890 | measured |
| prover gas reported | 4,347,023,801 PGU | 21,618,071,690 PGU | measured |
| against the program of M3 above | 2.19 % fewer cycles, 4.61 % less gas | 14.80 % fewer cycles, 31.00 % less gas | derived |
| the digest of the hints alone: Poseidon2 against SHA-256 over the same hints | 3.17 % less gas | 23.54 % less gas | derived |

The figures per multiply-accumulate above are those of the program of M3; M7 changed no loop of the
checks.

**After milestone M12** (`research/runs/M12-exit-test.md`; derived figures `python3 -I model/m12_stage2.py`),
with the pass over a weight matrix block after block (section 4.1) and one or several requests in a run
(section 10). Measured in SP1's executor, one run each, nothing proved:

| GPT-2 124M | One request of 16 + 16 tokens | Eight such requests in one run | One request of 512 + 512 tokens | Two such requests in one run | Grade |
|---|---|---|---|---|---|
| cycles of the whole run | 3,008,618,984 | 5,304,891,025 | 18,647,821,305 | 34,558,620,423 | measured |
| prover gas reported | 4,223,989,121 PGU | 6,593,252,486 PGU | 21,435,735,219 PGU | 38,746,818,382 PGU | measured |
| per request, against one request alone | | 4.537 times fewer cycles, 5.125 times less gas | | 1.079 times fewer cycles, 1.106 times less gas | derived |
| one request against the program of M7 above | 5.65 % fewer cycles, 2.83 % less gas | | 1.00 % fewer cycles, 0.84 % less gas | | derived |

The pass over a weight matrix has 35 instructions for two multiply-accumulates where it had 19 for one
(`python3 -I model/guest_loops.py`); the other loops of the checks are as they were. The second model's
figures, and the part of a run that does not grow with its requests, are in the record and in `RESULTS.md`.

**Milestone M13** (`research/runs/M13-exit-test.md`; derived figures `python3 -I model/m13_precompile.py`) ran
every sum of sections 4 and 7 through SP1's 256-bit multiply-add in a variant of the guests that is never the
recorded program (`crates/check/src/wide.rs`): the two copies of a term as two lanes of 128 bits of one call, a
signed operand made non-negative by an offset that is taken away at the end, so that each sum is the same integer as
here (a self-test build compared the sums of the positions and the steps of the running sum as integers, and the
pass over a weight matrix as the field elements it gives, on both models and both requests; the pass's integers are
compared in the native tests). It changes nothing in this specification. In
SP1's executor it took 0.72 to 0.86 times the cycles and 1.059 to 1.110 times the prover gas (measured; ratios
derived).

## 12. What stays ordinary code

Everything that is not a product: quantisation, normalisation, table lookups for the activation and for
`exp`, residual additions, arg-max, and for other models rotary embeddings. In design 2 these run as
plain RISC-V code and are the largest remaining cost: 38 % of the cycles of the request of 512 + 512
tokens (derived, `python3 -I model/m3_checked.py`; `docs/02-designs.md`).

## 13. Implementations and tests

| Implementation | Where | Role |
|---|---|---|
| Rust | `crates/check` | `no_std`, no unsafe code; compiled for RISC-V into the guest, and natively into the command `intgpt2-sp1 check` (`intgpt2 check` until milestone M7). The digest `D` is defined there (`challenge::digest`), and its permutation comes in through the trait `Sponge`: SP1's precompile in the guest, SP1's crate natively in `crates/sp1` (`src/digest.rs`) |
| plain Python integers and hashlib | `convert/intgpt2/checkref.py` | test oracle: field, seed, challenges, each sum, the hints from the NumPy forward pass, and mode checked as a whole for small models. It does not compute `D`: it reads `D` from `tests/vectors/digests.txt`, which `crates/sp1` writes, so it derives the seed only for hints recorded there |

| What is tested | Where |
|---|---|
| reduction, seed, challenge entries and the kernel sum against vectors written with Python integers; each check gives the sums the vectors hold, accepts the product and rejects every changed value tried | `tests/vectors/check.txt`; `crates/check/tests/vectors.rs` |
| the blocks the sponge of `D` is given: the number of bytes first, then the values three bytes to an element, padded with zeros (milestone M7) | `crates/check/src/challenge.rs`, tests |
| `D` natively: the construction of `sp1-lib`'s `Poseidon2ByteHash` written out again, every change of a bit changes it, and `tests/vectors/digests.txt` is what it gives; the guest computes every digest of that file with the precompile in SP1's executor (milestone M7) | `crates/sp1/tests/digest.rs` |
| the Rust witness writes the hints of the NumPy forward pass (number, SHA-256, seed, and since milestone M7 `D`, read from `tests/vectors/digests.txt`) | `tests/fixtures/*.hints.txt`; `crates/check/tests/synthetic.rs`, `crates/host/tests/checked.rs` |
| mode checked natively on the synthetic models: honest hints pass and give the logits of the plain forward pass; every hint of one request changed by one is rejected; wrong lengths, hints of another request, hints left over | `crates/check/tests/synthetic.rs`; the same in Python, `convert/tests/test_check.py` |
| the guest in mode checked on the synthetic models gives the digests of mode plain and of the native run; one wrong hinted value in each kind of product makes it stop; the hints it must refuse | `crates/sp1/tests/guest.rs` |
| the pass over a weight matrix block after block (milestone M12) gives the values of the pass column after column: on matrices of rows around two rows a step and around a block, at the largest terms, on every matrix of the six synthetic models, and, by `intgpt2-sp1 check` (its line `PASS-ORDERS`), on every weight matrix of the two real models with the challenges of the tracked requests | `crates/check/src/field.rs`, tests; `crates/host/tests/pass_orders.rs`; `scripts/m12-exit-test.sh` (at commit `cc8f146`) |
| the request of 16 + 16 tokens on GPT-2 124M in mode checked | `scripts/m3-exit-test.sh` (at commit `cc8f146`) |
| tamper tests, natively, on the synthetic models (milestone M4): the order of section 8, written out again, is the order of the forward pass; every hinted value of one request per model, changed in four ways, is rejected by the check of its own product, block, head and position; every tamper case ends for the expected reason | `crates/host/tests/tamper.rs` |
| tamper tests in the guest on the synthetic models: every case stops the guest with exit code 1, no public values and the expected message; a seeded sample of changed hints; a stop for another reason does not pass | `crates/sp1/tests/tamper.rs` |
| tamper tests on GPT-2 124M, the request of 16 + 16 tokens: a changed weight, prompt token, reply token and hint, 27 cases that the guest must refuse and 2 that it must accept | `scripts/m4-exit-test.sh` (at commit `cc8f146`); recorded in `research/runs/M4-exit-test.md` |

A check that rejects the changed values that were tried is not thereby shown to reject all wrong values.
The tamper tests change one thing at a time, by small steps or by values drawn from a seeded generator
that knows nothing of the challenges. A prover who chooses a wrong value with care is the subject of
section 9, which is a sketch.

One of the cases deserves a word because of what it does show. A hinted value changed by one can be
rounded away by the requantisation that follows it: the operands of every later product, the residual
stream and every logit are then what they were, and a guest that took its products from the hints
without checking them would compute the same reply. The check of that product rejects it all the same
(case `hint-absorbed`; `downstream` in `crates/host/src/tamper.rs` is the comparison).

## 14. Open points

- **No reviewed soundness statement** (section 9; Q8 and Q9). Field size, number of copies, the count of
  hash evaluations to allow for, the composition over many checks and with SP1's own level.
- **How weights and hints are bound** (`plan/DECISIONS.md`, P-8; settled by D-009 on 23 Nov 2026, and for the
  hints reopened by D-011 on 24 Nov 2026). Until milestone M7 the build hashed both with SHA-256 through
  SP1's precompile: on the request of 512 + 512 tokens 14.03 % of the cycles (measured, share derived) and
  36.87 % of the prover gas the run reported, taking the gas of SHA-256 from the M0 run (projected;
  `python3 -I model/m3_checked.py`). Since M7 the hints are hashed by SP1's Poseidon2 sponge (section 6),
  which lowered the gas of that request by 23.54 % against SHA-256 over the same hints, and Keccak-256 over
  the same hints by 1.59 % (derived; `research/runs/M7-exit-test.md`). The weights file stays on SHA-256, so
  that its commitment can be checked with `sha256sum`: 2.32 % of the cycles of the full request after M7.
  Binding the weights through the program image was not tried.
- **Independent entries or powers of one challenge.** The build draws every entry on its own. Powers
  would save the derivation and nothing else in cycles; they would change section 9.
- **One 127-bit field or two 61-bit copies.** Only the second was built and measured.
- **The hash that expands the seed.** One SHA-256 of one block per four entries; 0.5 % of the cycles of
  the full request (derived). The entries have the small bias of section 6.
- **Exit codes.** A failed check is a panic, exit code 1, and so is every other requirement of the
  guest (measured for each at milestone M4). SP1 6.10.0 has another code, 3, with which it halts a
  guest that reads past its input, and a function for it, `halt_invalid_hint`, whose comment says what
  should call it and why (`crates/zkvm/lib/src/lib.rs`, lines 24 to 37, at commit `d83ed91`): "Patches
  should call this on any hint check that would otherwise panic, so a malicious prover cannot forge a
  "panicked" proof by feeding wrong hints." The comment, how SP1's verifiers treat exit codes, and what
  follows for milestones M5 and M6 are in `research/evidence/sp1-findings.md`, section H11. In short: a
  verifier must accept exit code 0 and nothing else, which is what SP1's does unless asked otherwise; a
  run that failed commits no public values and says nothing about its claim, whichever code it ends
  with; so for a verifier that accepts only 0 the choice between 1 and 3 changes nothing. **A failed check
  of this guest stays a panic, exit code 1**: decided on 23 Nov 2026 (`plan/DECISIONS.md`,
  D-010, which settled P-9). Code 3 would change the guest program, so the runs of milestone M3 would
  have to be recorded again. The milestone that read this did not change the guest.
- **The loops are not tuned**, but for one: since milestone M12 the pass over a weight matrix takes two rows
  a step (section 4.1). The compiler did not unroll the others; the running sum of the scores check is
  reduced at every step (50 instructions per key entry for the pair, `model/guest_loops.py`).
- **The cut into calls** (section 8) is a property of this build. A prover that splits a request
  differently needs another order of hints, and a model split across several proofs needs a digest
  discipline that this document does not have.
- **Other zkVMs.** How each passes hints, and what a field multiplication costs on a 32-bit instruction
  set, is open. For SP1 6.10.0: hints arrive on the input stream, reading them costs no cycles, and
  hashing them with SHA-256 costs 3.406 cycles per byte (derived from the measured run).
- **The first read of a hint** costs prover gas that SP1's report counts per chunk of memory and that
  the cycle count does not show (`docs/05-open-questions.md`, Q3 and Q5).
