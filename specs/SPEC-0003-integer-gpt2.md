# SPEC-0003. The integer GPT-2

Status: **Draft**, 21 Nov 2026 (status words of sections 6 and 12 updated 23 Nov 2026; no integer changed).
Not reviewed. It makes no security claim.

This document defines one integer forward pass for models of GPT-2's architecture, precisely enough that
independent implementations give the same integers. It is the "integer forward pass" that `SPEC-0001` refers
to, and its section 7 lists the matrix products that `SPEC-0002` checks (since milestone M3, in the
guest's mode checked). It was written in
milestone M1 of `plan/BUILD-PLAN.md`. What was measured with it is in `research/runs/M1-exit-test.md`.

Sections 3 to 7 are the definition. Sections 8 to 12 explain and are not needed to implement it.

## 1. Scope

- **In:** the forward pass from token ids to logits, the arg-max rule, the weights file byte for byte, the
  model commitment, the semantics identifier, and the list of matrix products with their bounds.
- **Out:** how well the integer model follows the floating-point model (section 10 defines the measure;
  the figures are in the run transcript), tokenisation (the forward pass starts from token ids), sampling,
  and everything about proofs.
- **The model is the weights file.** Any file that passes the validity rules of section 5.3 defines a
  model, and the forward pass is defined for it without exception: no input makes an operation overflow
  (section 9) or leaves a result undefined. The converter of section 8 is one way to make such a file.

## 2. Identifiers

| | |
|---|---|
| Semantics identifier | the ASCII string `intgpt2-v1`. It names sections 3 to 5 of this document. A change to any integer they produce needs a new identifier |
| File magic and version | `INTGPT2` followed by a zero byte; version 1 (section 5.1) |
| Model commitment | SHA-256 of the weights file (section 6) |

Implementations in this repository:

| Implementation | Where | Role |
|---|---|---|
| NumPy | `convert/intgpt2/forward.py` | reference; int64 and int32 arrays |
| Rust | `crates/model` | `no_std`, no floating point; used natively by `crates/host`, and since milestone M2 compiled for RISC-V into the zkVM guest of `crates/guest` |
| plain Python integers | `convert/intgpt2/refint.py` | test oracle for small models: arbitrary precision, so it would expose an overflow in the other two |

## 3. Types, notation and constants

All values are integers and all arithmetic is exact. Nothing is computed in floating point. Section 9
shows that every intermediate value fits a signed 64-bit integer, so an implementation may use 64-bit
arithmetic throughout; operands and results of the matrix products fit signed 32 bits.

- `floor(a / b)` rounds towards minus infinity. `a >> s` is `floor(a / 2^s)`.
- `clamp(x, lo, hi)` is `lo` if `x < lo`, `hi` if `x > hi`, else `x`.
- Indices start at 0. A matrix with `r` rows of `n` entries is stored row after row.
- A fixed-point value is an integer and a unit: "in units of 2^-10" means that the integer `x` stands for
  the real number `x / 2^10`. Units are explanation only; the definition uses the integers.

Configuration, read from the header of the weights file (section 5.1):

| Symbol | Header field | GPT-2 124M |
|---|---|---|
| `L` | `n_layer`, number of blocks | 12 |
| `H` | `n_head`, attention heads per block | 12 |
| `d` | `n_embd`, width of the residual stream | 768 |
| `T_max` | `n_ctx`, number of positions | 1,024 |
| `V` | `vocab`, number of token ids | 50,257 |
| `F` | `d_mlp`, width of the MLP hidden layer | 3,072 |
| `d_head` | `d / H` | 64 |

Constants of the scheme:

| Name | Value | Meaning |
|---|---|---|
| `RES_MAX` | 2^24 - 1 | residual values (units of 2^-10) stay in [-RES_MAX, RES_MAX] |
| `SHIFT_CAP` | 30 | largest shift of `Quantise` |
| `V_MAX` | 2^14 - 1 | bound of a value entry |
| `GELU_IN_MAX` | 2^24 | bound of a GELU input (units of 2^-10) |
| `A(n)` | 2^b - 1, with `b` the largest integer in 1..14 such that n * 128 * (2^b - 1) <= 2^31 - 1 | bound of an activation that enters a linear layer with `n` inputs. `A(768)` = 16,383 and `A(3072)` = 4,095 |
| `QK` | 2^c - 1, with `c` the largest integer in 1..12 such that d_head * (2^c - 1)^2 <= 2^31 - 1 | bound of a query or key entry. For `d_head` = 64: 4,095 |

Units, for orientation: residual stream 2^-10; LayerNorm output 2^-20; attention logits 2^-10; attention
weights 2^-16; GELU input 2^-10 and output 2^-16; logits 2^-16. Queries, keys and values have units
chosen by whoever made the file (section 8); the forward pass does not need to know them.

Names in capitals below (`HEAD_W`, `ATTN_M`, ...) are arrays of the weights file. Arrays of a block carry
the block's index implicitly.

## 4. The forward pass

Input: token ids `tok[0..T-1]` with `1 <= T <= T_max` and `0 <= tok[t] < V`. Any other input is rejected.
Output: `logit[t][i]` for every position `t` and token id `i`.

```
for every position t:  x[t] = Embed(tok[t], t)                      (4.2)
for l = 0 .. L-1:
    for every position t:  x[t] = x[t] + Attention_l(...)           (4.6)
    for every position t:  x[t] = x[t] + Mlp_l(x[t])                (4.8)
for every position t:  logit[t] = Head(x[t])                        (4.9)
```

`x[t]` is the residual stream of position `t`: `d` integers in units of 2^-10. The additions are clamped
as written in 4.6 and 4.8. An implementation may order the positions as it likes, or process some
positions before others are known, as long as it computes these values (see 4.11).

### 4.1 Primitives

- `rshr(x, s)`, rounding right shift, for `0 <= s <= 62`: `x` if `s = 0`, otherwise
  `floor((x + 2^(s-1)) / 2^s)`. Halves round towards plus infinity: `rshr(3, 1) = 2`, `rshr(-3, 1) = -1`.
- `bitlen(v)` for `v >= 0`: 0 if `v = 0`, otherwise the `n` with `2^(n-1) <= v < 2^n`.
- `isqrt(v)` for `v >= 0`: the largest integer `r` with `r * r <= v`.

### 4.2 Embedding

For position `t` holding token `k = tok[t]`, and `j` in `0..d-1`:

```
x[t][j] = clamp( rshr( HEAD_W[k][j] * EMB_M[k] * EMB_C[j], EMB_K ) + WPE[t][j], -RES_MAX, RES_MAX )
```

The embedding reads the same int8 matrix as the output head (GPT-2 ties the two).

### 4.3 LayerNorm

`LN(x, G, B)` takes `d` residual values `x[j]`, gains `G[j]` and biases `B[j]` and returns `d` integers
`o[j]` in units of 2^-20. `eps` is the header field `ln_eps`.

```
mean = floor( (sum_j x[j] + floor(d / 2)) / d )
c[j] = x[j] - mean
var  = floor( (sum_j c[j]^2) / d ) + eps
h    = (62 - bitlen(var)) >> 1
s    = isqrt( var * 2^(2h) )                    2^30 <= s < 2^31
inv  = floor( 2^62 / s )
n[j] = rshr( c[j] * inv, 48 - h )               the normalised value, units of 2^-14
o[j] = rshr( n[j] * G[j], 8 ) + B[j]
```

### 4.4 Quantise

`Quantise(o, b)` takes integers `o[j]` and a bit count `b` and returns activations `a[j]` with
`|a[j]| <= 2^b - 1` and one shift `s` for the whole row:

```
m    = max_j |o[j]|
s    = min( SHIFT_CAP, max(0, bitlen(m) - b) )
a[j] = clamp( rshr(o[j], s), -(2^b - 1), 2^b - 1 )
```

The row stands for `a[j] * 2^s` in the unit of `o`. Each position has its own shift.

### 4.5 Linear layer

`Linear(a, s; W, M, K, B)` takes activations `a[0..n-1]` with their shift `s`, an int8 matrix `W` with
`r` rows of `n` entries, multipliers `M[0..r-1]`, one shift `K` and biases `B[0..r-1]`:

```
Y[i] = sum_j a[j] * W[i][j]                     a matrix product: exact, fits int32 (section 7)
out[i] = rshr( Y[i] * M[i], K - s ) + B[i]
```

`31 <= K <= 62` and `0 <= s <= 30`, so the shift is between 1 and 62.

### 4.6 Attention

`Attention_l` for position `t`. Head `h` owns the entries `h * d_head .. (h + 1) * d_head - 1` of a
query, key or value row; write `q_h`, `k_h`, `v_h` for those slices.

```
1. (a, s) = Quantise( LN(x[t], LN1_G, LN1_B), bits of A(d) )
2. r = Linear(a, s; ATTN_W, ATTN_M, ATTN_K, ATTN_B)                          product 1; 3d outputs
3. q[t][j] = clamp(r[j],      -QK,    QK   )
   k[t][j] = clamp(r[d + j],  -QK,    QK   )
   v[t][j] = clamp(r[2d + j], -V_MAX, V_MAX)          for j in 0..d-1
4. for every head h, with j running over the positions 0..t:
     S[j]  = sum_c q_h[t][c] * k_h[j][c]                                     product 2
     z[j]  = rshr( S[j] * SCORE_M[h], SCORE_K[h] )        attention logit, units of 2^-10
     zmax  = max_j z[j]
     e[j]  = EXP[zmax - z[j]]  if zmax - z[j] < n_exp,  else 0
     inv   = floor( 2^62 / sum_j e[j] )
     p[j]  = floor( e[j] * inv / 2^46 )                    attention weight, units of 2^-16
     o_h[c] = sum_j p[j] * v_h[j][c]                                         product 3
5. (a, s) = Quantise( o, bits of A(d) )                   o: the d entries of all heads
6. r = Linear(a, s; PROJ_W, PROJ_M, PROJ_K, PROJ_B)                          product 4; d outputs
7. x[t][j] = clamp( x[t][j] + r[j], -RES_MAX, RES_MAX )
```

Position `t` looks at positions `0..t` only, itself included. "bits of A(n)" is the `b` in the definition
of `A(n)`. The weights of a row sum to at most 2^16, and to less than that by the rounding down.

### 4.7 GELU

For `g` with `|g| <= GELU_IN_MAX`, in units of 2^-10, and `half = n_gelu / 2`:

```
Gelu(g) = 0                    if g < -half
          g * 2^6              if g >= half
          GELU[g + half]       otherwise
```

The result is in units of 2^-16. Outside the table the function is 0 below and the identity above.

### 4.8 MLP

`Mlp_l` for position `t`:

```
1. (a, s) = Quantise( LN(x[t], LN2_G, LN2_B), bits of A(d) )
2. r = Linear(a, s; FC_W, FC_M, FC_K, FC_B)                                  product 5; F outputs
3. g[i] = clamp( r[i], -GELU_IN_MAX, GELU_IN_MAX );   u[i] = Gelu(g[i])
4. (a, s) = Quantise( u, bits of A(F) )
5. r = Linear(a, s; MPROJ_W, MPROJ_M, MPROJ_K, MPROJ_B)                      product 6; d outputs
6. x[t][j] = clamp( x[t][j] + r[j], -RES_MAX, RES_MAX )
```

### 4.9 Output head

```
1. (a, s) = Quantise( LN(x[t], LNF_G, LNF_B), bits of A(d) )
2. Y[i] = sum_j a[j] * HEAD_W[i][j]                                          product 7; V outputs
3. logit[t][i] = clamp( rshr( Y[i] * HEAD_M[i], HEAD_K - s ), -2^31, 2^31 - 1 )
```

Logits are int32 in units of 2^-16. In a file written by the converter of section 8 they leave out a
term that is the same for every token id of a position, so they are not GPT-2's logits shifted by a unit;
the order of the token ids at a position, which is all that greedy decoding uses, is not affected by a
common term.

### 4.10 Arg-max and greedy decoding

The top token at position `t` is the smallest `i` among those with the largest `logit[t][i]`.

The greedy reply of length `n` to a prompt `tok[0..P-1]` is `tok[P..P+n-1]` with `tok[t]` the top token at
position `t - 1` of the forward pass over `tok[0..t-1]`. It needs `P + n - 1 <= T_max`. An end-of-text
token does not end the reply.

### 4.11 A position depends only on the tokens up to it

In 4.2 to 4.9 the values of position `t` are computed from `tok[t]`, `t`, and the keys and values of
positions `0..t`. Every quantisation shift belongs to one position, and no step looks at a later
position or at the number of positions. So `logit[t]` is a function of `tok[0..t]` alone, which is what
`SPEC-0001`, section 3, needs. The tests check it by running a sequence in one piece and in several.

## 5. The weights file

All integers are little-endian. The file is a header of 64 bytes, then every int32 array, then every
int8 matrix. There is no padding and nothing after the last matrix.

### 5.1 Header

| Offset | Bytes | Field | Rule (5.3) |
|---|---|---|---|
| 0 | 8 | magic: the bytes `49 4E 54 47 50 54 32 00` (`INTGPT2`, then zero) | exactly these |
| 8 | 4 | `version`, uint32 | 1 |
| 12 | 4 | `n_layer` | 1 to 64 |
| 16 | 4 | `n_head` | 1 to 64 |
| 20 | 4 | `n_embd` | 1 to 4,096, a multiple of `n_head` |
| 24 | 4 | `n_ctx` | 1 to 65,536 |
| 28 | 4 | `vocab` | 1 to 2^24 |
| 32 | 4 | `d_mlp` | 1 to 16,384 |
| 36 | 4 | `ln_eps` | 1 to 2^31 - 1 |
| 40 | 4 | `n_exp`, entries of the exp table | 1 to 2^20 |
| 44 | 4 | `n_gelu`, entries of the GELU table | 2 to 2^20, even |
| 48 | 16 | reserved | all zero |

### 5.2 Body

int32 arrays, in this order, starting at offset 64:

| Array | Entries | Used in |
|---|---|---|
| `EXP` | `n_exp` | 4.6 |
| `GELU` | `n_gelu` | 4.7 |
| `WPE` | `n_ctx * d`, one row per position | 4.2 |
| then, for each block `l = 0 .. L-1`: | | |
| `LN1_G`, `LN1_B` | `d` each | 4.6 |
| `ATTN_K` | 1 | 4.6 |
| `ATTN_M`, `ATTN_B` | `3d` each | 4.6 |
| `SCORE_M`, `SCORE_K` | `H` each | 4.6 |
| `PROJ_K` | 1 | 4.6 |
| `PROJ_M`, `PROJ_B` | `d` each | 4.6 |
| `LN2_G`, `LN2_B` | `d` each | 4.8 |
| `FC_K` | 1 | 4.8 |
| `FC_M`, `FC_B` | `F` each | 4.8 |
| `MPROJ_K` | 1 | 4.8 |
| `MPROJ_M`, `MPROJ_B` | `d` each | 4.8 |
| then, once: | | |
| `LNF_G`, `LNF_B` | `d` each | 4.9 |
| `HEAD_K` | 1 | 4.9 |
| `HEAD_M` | `V` | 4.9 |
| `EMB_K` | 1 | 4.2 |
| `EMB_M` | `V` | 4.2 |
| `EMB_C` | `d` | 4.2 |

int8 matrices, directly after the last int32 array, in this order. Each is stored row after row, one
byte per entry, two's complement:

| Matrix | Rows x entries per row | Used in |
|---|---|---|
| for each block `l = 0 .. L-1`: | | |
| `ATTN_W` | `3d` x `d`: rows `0..d-1` give queries, `d..2d-1` keys, `2d..3d-1` values | product 1 |
| `PROJ_W` | `d` x `d` | product 4 |
| `FC_W` | `F` x `d` | product 5 |
| `MPROJ_W` | `d` x `F` | product 6 |
| then, once: | | |
| `HEAD_W` | `V` x `d`, one row per token id | product 7, and 4.2 |

So the file has `64 + 4 * N32 + N8` bytes, with

```
N32 = n_exp + n_gelu + n_ctx * d + L * (14 d + 2 F + 2 H + 4) + 3 d + 2 V + 2
N8  = L * (4 d^2 + 2 d F) + V d
```

For GPT-2 124M with the tables of section 8 that is 128,057,104 bytes: 123,532,032 in the int8 matrices,
4,525,008 in the int32 arrays and 64 in the header (derived, `python3 -I model/m1_products.py`; the file
the converter wrote has that length, `research/runs/M1-exit-test.md`).

### 5.3 Validity rules

A file is valid, and defines a model, if and only if:

1. it starts with the magic, and the header fields satisfy the rules in the table of 5.1;
2. its length is exactly the one computed in 5.2;
3. `EXP[0] = 2^30` and `0 <= EXP[u] <= 2^30` for every `u`;
4. `ATTN_K`, `PROJ_K`, `FC_K`, `MPROJ_K` of every block and `HEAD_K` are between 31 and 62;
5. every `SCORE_K` and `EMB_K` are between 1 and 62;
6. every entry of `EMB_M` and `EMB_C` is larger than -2^24 and smaller than 2^24.

Everything else may hold any value of its type: every multiplier, bias, gain, `WPE` and `GELU` entry any
int32, every matrix entry any int8, -128 included. An implementation must reject an invalid file.

## 6. Model commitment

The model commitment is the SHA-256 digest of the whole weights file, header included: 32 bytes. Since the
header holds the configuration, the commitment covers the configuration and every array.

It is computed in one place per language on the host: `commitment` in `crates/host/src/lib.rs` and
`commitment` in `convert/intgpt2/weights.py`. The guest computes it once more, inside the zkVM, in `main`
of `crates/guest/src/main.rs`, and compares it with the commitment it was given. SHA-256 of the whole file
is decided since 23 Nov 2026 (`plan/DECISIONS.md`, D-009, which settled P-8, how weights and hints are bound
inside the guest). If that decision is reopened and replaces SHA-256 or the way the file is cut up for
hashing, this section and those three places are what would change. Decision D-011 (24 Nov 2026) did not:
milestone M7 moved the digest of the hints and the guest's digest of the logits to SP1's Poseidon2
(`SPEC-0002`, section 6), and kept the commitment as it is here, so that it can still be checked with
`sha256sum`. No integer of this specification changed at M7.

## 7. The matrix products

The forward pass has seven kinds of matrix product, numbered as in section 4. Everything else, namely
biases, requantisation, LayerNorm, the tables, clamps and the arg-max, is outside them. These are the
values the host hands to the guest as hints and the guest checks in its mode checked (`SPEC-0002`; built
at milestone M3, with no security claim).

| # | Product, per position `t` | Results per position | Left operand and bound | Right operand and bound | Bound of every result |
|---|---|---|---|---|---|
| 1 | `a * ATTN_W^T` | `3d` | activation, `A(d)` | int8, 128 | `d * 128 * A(d)` |
| 2 | scores of head `h`: `q_h[t] . k_h[j]`, `j = 0..t` | `t + 1` per head | query, `QK` | key, `QK` | `d_head * QK^2` |
| 3 | mix of head `h`: `sum_j p[j] * v_h[j]` | `d_head` per head | attention weights, each >= 0, summing to at most 2^16 | value, `V_MAX` | `2^16 * V_MAX` |
| 4 | `a * PROJ_W^T` | `d` | activation, `A(d)` | int8, 128 | `d * 128 * A(d)` |
| 5 | `a * FC_W^T` | `F` | activation, `A(d)` | int8, 128 | `d * 128 * A(d)` |
| 6 | `a * MPROJ_W^T` | `d` | activation, `A(F)` | int8, 128 | `F * 128 * A(F)` |
| 7 | `a * HEAD_W^T` | `V` | activation, `A(d)` | int8, 128 | `d * 128 * A(d)` |

Every bound is at most 2^31 - 1 by the definitions of `A(n)` and `QK` in section 3, and
`2^16 * V_MAX` = 1,073,676,288. The bounds hold for the sum of the absolute values of the terms, so every
partial sum is within int32 as well, in any order of addition. They follow from the clamps of the forward
pass and from the type of the weights alone: they hold for every valid file and every input. The script
named below evaluates the bounds for every header that section 5.1 allows and finds none above 2^31 - 1
(derived).

For GPT-2 124M (derived, `python3 -I model/m1_products.py`):

| # | Bound of a result | Share of 2^31 - 1 |
|---|---|---|
| 1, 4, 5, 7 | 1,610,514,432 | 75.0 % |
| 2 | 1,073,217,600 | 50.0 % |
| 3 | 1,073,676,288 | 50.0 % |
| 6 | 1,610,219,520 | 75.0 % |

For a request of 512 prompt and 512 reply tokens, with the output head evaluated at the 512 positions
that precede a reply token, the products have 195,674,624 results in all (derived, same script). That is
the count `model/designs.py` already used for the hints: its list of products is this list.

In the code every product goes through one interface, the trait `Products` in
`crates/model/src/product.rs`, with three methods: `linear` (products 1, 4, 5, 6, 7), `scores` (2) and
`mix` (3). The forward pass never multiplies matrices itself.

## 8. How the converter makes a file (informative)

`convert/intgpt2/convert.py` turns the published float32 weights into a weights file. It uses floating
point; the forward pass does not. A fault in it changes how well the integer model follows the float
model, not what the forward pass computes for the file it wrote (`SPEC-0001`, section 6).

- **Matrices.** Each row of a float matrix is divided by its own scale, the largest magnitude of the row
  over 127, and rounded to int8. The converter never writes -128.
- **Multipliers and shifts.** A linear layer's `M[i] / 2^K` approximates (unit of the input) x (scale of
  row `i`) / (unit of the output), with `K` the largest shift up to 62 for which every `M[i]` fits int32.
  Biases are rounded to the unit of the output.
- **Queries, keys, values.** Their units are powers of two, one per head for queries and for keys and one
  per block for values. They are chosen so that twice the largest magnitude seen on a calibration text
  still fits `QK` or `V_MAX`. The calibration text is `convert/calibration/`: twelve short passages
  written for this repository, none of them among the prompts of the fidelity measure. Calibration runs a
  float64 copy of GPT-2 (`convert/intgpt2/floatmodel.py`).
- **Scores.** `SCORE_M[h] / 2^SCORE_K[h]` turns a product of a query and a key into an attention logit in
  units of 2^-10, including the division by the square root of `d_head`.
- **Head and embedding.** The stored matrix is GPT-2's embedding matrix with its mean row subtracted and
  each column divided by that column's largest magnitude. For the head, the column factors are multiplied
  into the gains and biases of the last LayerNorm, and the mean row, which would add the same amount to
  every logit of a position, is left out. For the embedding, `EMB_M` (per token) and `EMB_C` (per column)
  undo the scaling and the mean row is added to the position table `WPE`. Storing the matrix without
  this step, with one scale per row like the others, was the first attempt of milestone M1: its
  top-token agreement was 79.91 %, against 98.13 % with the step (derived from measured counts;
  `research/runs/M1-exit-test.md`, sections 5 and 6).
- **Tables.** `EXP[u]` is the integer nearest to `2^30 * exp(-u / 2^10)` for the 22,528 values of `u`
  below 22 x 2^10; the last entries are already 0, and the forward pass uses 0 beyond the table.
  `GELU[i]` is the integer nearest to `2^16 * gelu((i - 8192) / 2^10)` for the 16,384 inputs
  from -8 up to 8, with `gelu(x) = 0.5 x (1 + tanh(sqrt(2 / pi) (x + 0.044715 x^3)))`, the activation
  named `gelu_new` in GPT-2's configuration. Both are computed with decimal arithmetic at 50 digits
  (`convert/intgpt2/tables.py`), not floating point, so every machine writes the same tables. Their
  lengths, some entries and their SHA-256 are in `tests/vectors/tables.txt`.
- **LayerNorm.** Gains in units of 2^-14, biases in units of 2^-20, `ln_eps` the model's epsilon in units
  of 2^-20 (10 for GPT-2's 10^-5).

The converter is deterministic on one machine. Across machines, the calibration step sums floating-point
numbers in an order the linear-algebra library chooses, so a largest magnitude can differ in its last
bits. That changes the file only if it moves a power-of-two choice, which was not observed but is not
excluded. Whoever needs a particular model should take the commitment, not rerun the converter.

Ideas reused, none of them new here: multiplying by an integer and shifting to rescale (Jacob et al.,
"Quantization and Training of Neural Networks for Efficient Integer-Arithmetic-Only Inference",
arXiv:1712.05877); an integer square root inside LayerNorm (Kim et al., "I-BERT", arXiv:2101.01321); one
scale per token for the activations (Hu et al., "I-LLM", arXiv:2405.17849). Why none of those schemes was
taken whole is in `plan/DECISIONS.md`, D-008.

## 9. Why 64 bits are enough (informative)

The table gives the largest magnitude that the values of each step can reach, for every valid file and
every input. Every figure in it is derived: `python3 -I model/m1_products.py` computes each one from the
constants of section 3, the limits of the header (5.1) and the validity rules (5.3), and prints it under
the heading "the largest values inside the forward pass"; the columns "Largest magnitude" and "Because"
are that output. The script stops with an error if a value does not fit. "Plus rounding" means: with the
term `2^(s-1)` that `rshr` adds before it divides.

| Step | Value | Largest magnitude | Because |
|---|---|---|---|
| 4.2 | `HEAD_W[k][j] * EMB_M[k] * EMB_C[j]`, plus rounding | below 2^62 | 128 x (2^24 - 1)^2 is below 2^55; rounding adds at most 2^61 |
| 4.2 | `rshr(...) + WPE[t][j]` | below 2^55 | the shift `EMB_K` is at least 1; `WPE[t][j]` is an int32 |
| 4.3 | `sum_j x[j] + floor(d / 2)` | below 2^36 | at most 4,096 values within `RES_MAX` |
| 4.3 | `c[j]` | below 2^25 | `x[j]` and `mean` are both within `RES_MAX` |
| 4.3 | `sum_j c[j]^2` | below 2^62 | at most 4,096 terms, each below 2^50 |
| 4.3 | `var` | below 2^51 | at most the largest `c[j]^2` plus `ln_eps`; at least 1, as `ln_eps` is |
| 4.3 | `var * 2^(2h)` | below 2^62 | the choice of `h`, which is between 5 and 30; at least 2^60, so `s` is at least 2^30 and `inv` at most 2^32 |
| 4.3 | `c[j] * inv`, plus rounding | below 2^58 | `inv` is at most 2^32; the shift `48 - h` is between 18 and 43 |
| 4.3 | `n[j]` | below 2^21 | `var > c[j]^2 / d`, so `c[j]^2 / var < d`: at most 2^14 x sqrt(4,096) + 1 |
| 4.3 | `n[j] * G[j]`, plus rounding | below 2^52 | `G[j]` is an int32; rounding adds 2^7 |
| 4.3 | `o[j]` | below 2^44 | that product shifted by 8, plus `B[j]`, an int32 |
| 4.4 | `o[j]`, plus rounding | below 2^44 | the largest input is a LayerNorm output; rounding adds at most 2^29 |
| 4.5, 4.9 | `Y[i] * M[i]`, plus rounding | below 2^63 | `Y[i]` is within 2^31 - 1 (section 7), `M[i]` is an int32; rounding adds at most 2^61 |
| 4.5 | `out[i]` | below 2^62 | the shift `K - s` is at least 1; `B[i]` is an int32 |
| 4.6, 4.8 | `x[t][j] + r[j]` | below 2^62 | a residual value plus an `out[i]` |
| 4.6 | `S[j] * SCORE_M[h]`, plus rounding | below 2^63 | `S[j]` is within 2^31 - 1 (section 7), `SCORE_M[h]` is an int32; rounding adds at most 2^61 |
| 4.6 | `zmax - z[j]` | below 2^62 | the magnitude of `z[j]` is below 2^61, because `SCORE_K` is at least 1 |
| 4.6 | `sum_j e[j]` | 2^46 | at most 65,536 positions, each at most 2^30; at least 2^30, since the largest `z` gives `EXP[0]`, so `inv` is at most 2^32 |
| 4.6 | `e[j] * inv` | 2^62 | `e[j]` is at most 2^30 and `inv` at most 2^32 |
| 4.7 | `g * 2^6` | 2^30 | `g` is within `GELU_IN_MAX` = 2^24 |

All 20 are below 2^63, so each fits a signed 64-bit integer (derived, same script). The script also
prints the exact bound behind each "below". The values of section 4 that have no row are smaller than
one that has: a row's value before its rounding term is added or after its shift, a clamped value, an
int32 operand, product result or table entry, or a quantity named in the last column. The rows were
listed by hand from section 4: the script checks the arithmetic, not that the list is complete.

`tests/fixtures/synth-c.bin` fills every array with values over its whole valid range; the NumPy
implementation, the Rust implementation in a build with overflow checks, and the plain Python oracle give
the same logits for it.

## 10. The fidelity measure (informative)

Fidelity is reported, not required. The statement of `SPEC-0001` is about the integer model.

**Top-token agreement.** Feed the same token sequence to the integer model and to the float model
(teacher forcing: position `t` sees tokens `0..t`). A position agrees when the two top tokens are the
same. The figure is agreeing positions over all positions of a fixed prompt set. The prompt set of this
repository is `tests/prompts/`: 20 prompts written for it, 1,070 tokens. The float model is the published
GPT-2 124M run unchanged in PyTorch, float32. Secondary figures compare the two models' own greedy
replies of 16 tokens. Program: `convert/intgpt2/fidelity.py`.

This is close to, but not the same as, the "top-token agreement" of the inference-proofs benchmark
(https://inferenceproofs.ai/checks, read 21 Nov 2026), which counts the reply positions of the original's
greedy reply to that benchmark's own prompts. Figures from the two should not be set side by side
without saying so.

What was measured is recorded in `research/runs/M1-exit-test.md`. Which level is acceptable is a research
question (`docs/05-open-questions.md`, Q22).

## 11. Tests (informative)

| What | Where |
|---|---|
| Test vectors for each primitive: `rshr`, `bitlen`, `isqrt`, LayerNorm, Quantise, requantisation, GELU, attention weights, arg-max ties, table entries and digests | `tests/vectors/`, written with plain Python integers by `convert/intgpt2/vectors.py` |
| Three small synthetic models with every logit and the residual stream after each half block: one in the scheme's normal range, one that hits every clamp, one with every array random over its valid range | `tests/fixtures/`, written by `convert/intgpt2/synth.py` |
| Both implementations against vectors and fixtures; a sequence in one piece and in several; invalid files | `convert/tests/`, `crates/model/tests/`, `crates/host/tests/` |
| The real model: digests of all logits and of every half block, 20 prompts and one sequence of 1,024 tokens, NumPy against Rust | `scripts/m1-exit-test.sh` |
| The Rust implementation compiled for RISC-V and run in SP1's executor, against the same code run natively: requests on the synthetic models, and one request of 16 + 16 tokens on the real model, compared by a digest of the logits at the reply positions | `crates/sp1/tests/`, `scripts/m2-exit-test.sh` (at commit `cc8f146`) |

## 12. Open points

- Not reviewed by a second person. No third implementation exists. The guest of milestone M2 is not one:
  it compiles `crates/model` unchanged for RISC-V. What it adds is a measurement that this source gives
  the same integers inside SP1's executor as natively (`research/runs/M2-exit-test.md`).
- The model commitment is SHA-256 of the weights file by decision D-009 (section 6); it would change only if
  that decision were reopened.
- The encodings of the public inputs of `SPEC-0001` (prompt, reply, semantics identifier as bytes) are not
  defined here. The guest of milestone M2 uses the encoding written out in `crates/claim/src/lib.rs`,
  which is the encoding of that build and not a decision.
- The formats of queries, keys and values come from 761 tokens of calibration text. A text whose values
  exceed twice what calibration saw is clamped, silently. On the 20 prompts no query, key, value or
  residual value was clamped (`research/runs/M1-exit-test.md`); other texts were not examined.
- The scheme was tried on GPT-2 124M only. Section 3 fixes its constants for any model of this shape, but
  nothing says they suit another model.
- The converter is not guaranteed to write the same file on every machine (section 8).
