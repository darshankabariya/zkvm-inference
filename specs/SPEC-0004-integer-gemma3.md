# SPEC-0004. The integer Gemma 3 (text)

Status: **Draft**, 26 Nov 2026. Not reviewed. It makes no security claim.

This document defines one integer forward pass for text models of Gemma 3's architecture, precisely enough
that independent implementations give the same integers. It is to Gemma 3 270M what `SPEC-0003` is to
GPT-2 124M: the "integer forward pass" that `SPEC-0001` refers to, with the list of matrix products that
`SPEC-0002` checks. It was written in milestone M10 of `plan/BUILD-PLAN.md`, before the implementations.
What was measured with it is in `research/runs/M10-exit-test.md`.

It is a second specification, not a change to the first: `SPEC-0003`, its semantics identifier and its
weights file stay as they are. Where a step is the step of `SPEC-0003`, this document says so and does not
repeat it; a reader needs both.

Sections 3 to 7 are the definition. Sections 8 to 13 explain and are not needed to implement it.

## 1. Scope

The model that this specification is run on, Gemma 3 270M, is Google's, released under the Gemma Terms of Use
(https://ai.google.dev/gemma/terms) with the Gemma Prohibited Use Policy
(https://ai.google.dev/gemma/prohibited_use_policy). `scripts/m10-setup.sh` downloads it, and whoever runs
that script is bound by both. Nothing of the model is part of this specification or of this repository
(`research/evidence/gemma3-findings.md`, section G6). This paragraph is informative.

- **In:** the forward pass from token ids to logits, the arg-max rule, the weights file byte for byte, the
  model commitment, the semantics identifier, the list of matrix products with their bounds, and the order
  and number of the hints of a request.
- **Out:** how well the integer model follows the floating-point model (section 10 defines the measure;
  the figures are in the run transcript), tokenisation (the forward pass starts from token ids, and the
  beginning-of-sequence token is one of them: section 4.12), sampling, images, and everything about proofs.
- **The model is the weights file.** Any file that passes the validity rules of section 5.3 defines a
  model, and the forward pass is defined for it without exception: no input makes an operation overflow
  (section 9) or leaves a result undefined. The converter of section 8 is one way to make such a file.

## 2. Identifiers

| | |
|---|---|
| Semantics identifier | the ASCII string `intgemma3-v1`. It names sections 3 to 5 of this document. A change to any integer they produce needs a new identifier |
| File magic and version | `INTGEM3` followed by a zero byte; version 1 (section 5.1). The magic names the architecture: a reader tells a file of this specification from one of `SPEC-0003` (`INTGPT2`) by its first eight bytes |
| Model commitment | SHA-256 of the weights file (section 6) |

Implementations in this repository:

| Implementation | Where | Role |
|---|---|---|
| NumPy | `convert/intgpt2/gemma3/forward.py` | reference; int64 and int32 arrays |
| Rust | `crates/gemma3` | `no_std`, no floating point; used natively by `crates/host` and compiled for RISC-V into the zkVM guest of `crates/guest-gemma3`. A crate of its own beside `crates/model`, from which it takes the trait of the products and the shared primitives |
| plain Python integers | `convert/intgpt2/gemma3/refint.py` | test oracle for small models: arbitrary precision, so it would expose an overflow in the other two |

## 3. Types, notation and constants

All values are integers and all arithmetic is exact. Nothing is computed in floating point. Section 9
shows that every intermediate value fits a signed 64-bit integer; operands and results of the matrix
products fit signed 32 bits.

Notation is that of `SPEC-0003`, section 3: `floor(a / b)`, `a >> s`, `clamp(x, lo, hi)`, indices from 0,
matrices stored row after row, and "in units of 2^-k" as explanation only. `clamp(x, ±m)` is short for
`clamp(x, -m, m)`.

Configuration, read from the header of the weights file (section 5.1):

| Symbol | Header field | Gemma 3 270M |
|---|---|---|
| `L` | `n_layer`, number of blocks | 18 |
| `H` | `n_head`, query heads per block | 4 |
| `G` | `n_kv_head`, key-value heads per block; it divides `H`, and query head `h` reads the keys and values of head `floor(h / (H / G))` | 1 |
| `d_head` | `d_head`, entries of a query, key or value of one head; even | 256 |
| `d` | `n_embd`, width of the residual stream | 640 |
| `T_max` | `n_ctx`, number of positions the file has rotation tables for | 1,024 (the float model allows 32,768; the converter writes the tables of the first 1,024) |
| `V` | `vocab`, number of token ids | 262,144 |
| `F` | `d_mlp`, width of the MLP hidden layer | 2,048 |
| `W` | `window`, positions a local block looks at, the position itself included | 512 |
| `d_att` | `H * d_head`, width of the attention output | 1,024 |
| `R1` | `(H + 2 G) * d_head`, results per position of product 1 | 1,536 |

The values of the third column are those of the model's own files (`research/evidence/gemma3-findings.md`,
sections G2 and G3); nothing in sections 3 to 7 depends on them.

Constants of the scheme. Those marked "as SPEC-0003" have the name and value they have there.

| Name | Value | Meaning |
|---|---|---|
| `RES_MAX` | 2^26 - 1 | residual values (units of 2^-8) stay in [-RES_MAX, RES_MAX]. `SPEC-0003` has 2^24 - 1 in units of 2^-10: this model's residual stream reaches magnitudes of about 10^5 (section 8) |
| `RN_MAX` | 2^26 - 1 | bound of every input of an RMSNorm (section 4.3) |
| `SHIFT_CAP` | 30 | largest shift of `Quantise`; as SPEC-0003 |
| `V_MAX` | 2^14 - 1 | bound of a value entry; as SPEC-0003 |
| `GELU_IN_MAX` | 2^24 | bound of a GELU input (units of 2^-10); as SPEC-0003 |
| `UP_MAX` | 2^24 - 1 | bound of the second factor of the MLP's product of two values (units of 2^-12; section 4.9) |
| `A(n)` | 2^b - 1, with `b` the largest integer in 1..14 such that n * 128 * (2^b - 1) <= 2^31 - 1 | bound of an activation that enters a linear layer with `n` inputs; as SPEC-0003. `A(640)` = `A(1024)` = 16,383 and `A(2048)` = 8,191 |
| `QK` | 2^c - 1, with `c` the largest integer in 1..12 such that d_head * (2^c - 1)^2 <= 2^31 - 1 | bound of a query or key entry; as SPEC-0003. For `d_head` = 256: 2,047 |

Units, for orientation: residual stream 2^-8; inside an RMSNorm the normalised value 2^-24, the gains
2^-16 and the output 2^-20; rotation tables 2^-20; attention logits 2^-10; attention weights 2^-16; GELU
input 2^-10 and output 2^-16; the MLP's hidden values 2^-16; logits 2^-16. The inputs of the four RMSNorms
that do not read the residual stream, and queries, keys and values, have units chosen by whoever made the
file (section 8); the forward pass does not need to know them.

Names in capitals below (`HEAD_W`, `ATTN_M`, ...) are arrays of the weights file. Arrays of a block carry
the block's index implicitly.

## 4. The forward pass

Input: token ids `tok[0..T-1]` with `1 <= T <= T_max` and `0 <= tok[t] < V`. Any other input is rejected.
Output: `logit[t][i]` for every position `t` and token id `i`.

```
for every position t:  x[t] = Embed(tok[t])                         (4.2)
for l = 0 .. L-1:
    for every position t:  x[t] = x[t] + Attention_l(...)           (4.7)
    for every position t:  x[t] = x[t] + Mlp_l(x[t])                (4.9)
for every position t:  logit[t] = Head(x[t])                        (4.10)
```

`x[t]` is the residual stream of position `t`: `d` integers in units of 2^-8. The additions are clamped as
written in 4.7 and 4.9. An implementation may order the positions as it likes, or process some positions
before others are known, as long as it computes these values (see 4.12).

### 4.1 Primitives

`rshr`, `bitlen` and `isqrt` are those of `SPEC-0003`, section 4.1.

### 4.2 Embedding

For position `t` holding token `k = tok[t]`, and `j` in `0..d-1`:

```
x[t][j] = clamp( rshr( HEAD_W[k][j] * EMB_M[k] * EMB_C[j], EMB_K ) + EMB_B[j], ±RES_MAX )
```

The embedding reads the same int8 matrix as the output head (Gemma 3 ties the two). There is no table of
positions: the position enters in 4.6. `EMB_B` is one row added to every position.

### 4.3 RMSNorm

`RN(x, G, eps)` takes `n` values `x[j]` with `|x[j]| <= RN_MAX`, gains `G[j]` and a number `eps >= 1`, and
returns `n` integers `o[j]` in units of 2^-20. `n` is `d` or `d_head`.

```
ss   = sum_j x[j]^2
ms   = floor( ss / n ) + eps
h    = (62 - bitlen(ms)) >> 1
s    = isqrt( ms * 2^(2h) )                     2^30 <= s < 2^31
inv  = floor( 2^62 / s )
m[j] = rshr( x[j] * inv, 38 - h )               the normalised value, units of 2^-24
o[j] = rshr( m[j] * G[j], 20 )
```

Against the LayerNorm of `SPEC-0003`, section 4.3: no mean is subtracted, there is no bias, and the
normalised value keeps ten more bits. A gain stands for the float model's `1 + w`.

### 4.4 Quantise

`Quantise(o, b)` is that of `SPEC-0003`, section 4.4.

### 4.5 Linear layer

`Linear(a, s; W, M, K)` takes activations `a[0..n-1]` with their shift `s`, an int8 matrix `W` with `r`
rows of `n` entries, multipliers `M[0..r-1]` and one shift `K`:

```
Y[i] = sum_j a[j] * W[i][j]                     a matrix product: exact, fits int32 (section 7)
out[i] = rshr( Y[i] * M[i], K - s )
```

`31 <= K <= 62` and `0 <= s <= 30`, so the shift is between 1 and 62. It is the linear layer of
`SPEC-0003`, section 4.5, without the bias: this architecture has none.

### 4.6 Rotation

`Rot(o, t, c)` takes `d_head` values `o`, a position `t` and the block's `LOCAL` value `c` (0 or 1), and
returns `d_head` integers. With `half = d_head / 2`, and for `i` in `0..half-1`:

```
C = ROT_COS[c][t][i]        S = ROT_SIN[c][t][i]
out[i]        = o[i]        * C  -  o[half + i] * S
out[half + i] = o[half + i] * C  +  o[i]        * S
```

Entry `i` is paired with entry `half + i`, and the pair is turned by the angle of position `t`. The tables
are in units of 2^-20, so `out` is `o` rotated, in units 2^-20 finer than those of `o`; nothing is shifted
here.

### 4.7 Attention

`Attention_l` for position `t`. Query head `h` owns the entries `h * d_head .. (h + 1) * d_head - 1` of a
query row, and key-value head `g` those of a key or value row. `c` is the block's `LOCAL` value.

```
1. (a, s) = Quantise( RN(x[t], N1_G, N1_EPS), bits of A(d) )
2. r = Linear(a, s; ATTN_W, ATTN_M, ATTN_K)                                  product 1; R1 outputs
3. qr[j]   = clamp(r[j],                      ±RN_MAX)        for j in 0..H*d_head-1
   kr[j]   = clamp(r[H*d_head + j],           ±RN_MAX)        for j in 0..G*d_head-1
   v[t][j] = clamp(r[(H + G)*d_head + j],     ±V_MAX )        for j in 0..G*d_head-1
4. for every query head h:
     q_h[t][e] = clamp( rshr( Rot( RN(qr_h, QN_G, QN_EPS), t, c )[e], Q_SHIFT[h] ), ±QK )
   for every key-value head g:
     k_g[t][e] = clamp( rshr( Rot( RN(kr_g, KN_G, KN_EPS), t, c )[e], K_SHIFT[g] ), ±QK )
5. for every query head h, with g = floor(h / (H / G)), and j running over the positions 0..t:
     S[j]  = sum_e q_h[t][e] * k_g[j][e]                                     product 2
     lo    = max(0, t - W + 1) if c = 1, otherwise 0
     z[j]  = rshr( S[j] * SCORE_M[h], SCORE_K[h] )   for j in lo..t          attention logit, units of 2^-10
     zmax  = max of z[j] over j in lo..t
     e[j]  = EXP[zmax - z[j]]  if zmax - z[j] < n_exp,  else 0               for j in lo..t
     inv   = floor( 2^62 / sum of e[j] over j in lo..t )
     p[j]  = floor( e[j] * inv / 2^46 )  for j in lo..t,  and  p[j] = 0  for j < lo
     o_h[e] = sum_j p[j] * v_g[j][e]                                         product 3
6. (a, s) = Quantise( o, bits of A(d_att) )               o: the d_att entries of all query heads
7. r = Linear(a, s; PROJ_W, PROJ_M, PROJ_K)                                  product 4; d outputs
8. y = RN( u, N2_G, N2_EPS )   with   u[j] = clamp(r[j], ±RN_MAX)
9. x[t][j] = clamp( x[t][j] + rshr(y[j], 12), ±RES_MAX )
```

- **The window.** A block with `LOCAL` = 0 looks at positions `0..t`. A block with `LOCAL` = 1 looks at
  positions `t - W + 1 .. t`, the last `W` positions with `t` itself, or at `0..t` while `t < W`. Product 2
  is taken over all of `0..t` in both kinds of block; in a local block the scores of the positions before
  `lo` are computed and not used, and those positions get the weight 0 in product 3. Why the scores outside
  the window are still products of this pass is in section 7.
- One gain vector `QN_G` serves the queries of every head of a block, and one, `KN_G`, the keys.
- Steps 8 and 9 are the float model's second norm of the attention half: the output of the projection is
  normalised before it is added. Units of 2^-20 become units of 2^-8 by the shift of 12.
- "bits of A(n)" is the `b` in the definition of `A(n)`. The weights of a row sum to at most 2^16.

### 4.8 GELU

`Gelu(g)` is that of `SPEC-0003`, section 4.7, with the table `GELU` of this file.

### 4.9 MLP

`Mlp_l` for position `t`:

```
1. (a, s) = Quantise( RN(x[t], N3_G, N3_EPS), bits of A(d) )
2. r = Linear(a, s; FC_W, FC_M, FC_K)                                        product 5; 2F outputs
3. g[i]   = clamp( r[i],     ±GELU_IN_MAX )
   up[i]  = clamp( r[F + i], ±UP_MAX )
   hid[i] = rshr( Gelu(g[i]) * up[i], 12 )                for i in 0..F-1
4. (a, s) = Quantise( hid, bits of A(F) )
5. r = Linear(a, s; MPROJ_W, MPROJ_M, MPROJ_K)                               product 6; d outputs
6. y = RN( u, N4_G, N4_EPS )   with   u[j] = clamp(r[j], ±RN_MAX)
7. x[t][j] = clamp( x[t][j] + rshr(y[j], 12), ±RES_MAX )
```

The first `F` rows of `FC_W` are the float model's gate matrix and the last `F` its second matrix on the
same input; the hidden value is the GELU of the one times the other.

### 4.10 Output head

```
1. (a, s) = Quantise( RN(x[t], NF_G, NF_EPS), bits of A(d) )
2. Y[i] = sum_j a[j] * HEAD_W[i][j]                                          product 7; V outputs
3. logit[t][i] = clamp( rshr( Y[i] * HEAD_M[i], HEAD_K - s ), -2^31, 2^31 - 1 )
```

Logits are int32 in units of 2^-16. As in `SPEC-0003`, in a file written by the converter they leave out
a term that is the same for every token id of a position, which the order of the token ids does not see.

### 4.11 Arg-max and greedy decoding

As `SPEC-0003`, section 4.10: the top token at position `t` is the smallest `i` among those with the
largest `logit[t][i]`, and the greedy reply of length `n` to a prompt `tok[0..P-1]` is `tok[P..P+n-1]` with
`tok[t]` the top token at position `t - 1`. It needs `P + n - 1 <= T_max`. No token ends the reply.

### 4.12 A position depends only on the tokens up to it; the first token

In 4.2 to 4.10 the values of position `t` are computed from `tok[t]`, `t`, and the keys and values of
positions `0..t`. Every quantisation shift belongs to one position, and no step looks at a later position
or at the number of positions. So `logit[t]` is a function of `tok[0..t]` alone, which is what `SPEC-0001`,
section 3, needs. The tests check it by running a sequence in one piece and in several.

The float model was trained on sequences that start with its beginning-of-sequence token, and its
tokenizer puts that token first. The forward pass does not require it: the token is a token id like any
other, the first of the prompt. Whoever makes a request puts it there, and a claim says so by listing it
(`tests/requests/gemma3-*.txt` start with it).

## 5. The weights file

All integers are little-endian. The file is a header of 64 bytes, then every int32 array, then every int8
matrix. There is no padding and nothing after the last matrix.

### 5.1 Header

| Offset | Bytes | Field | Rule (5.3) |
|---|---|---|---|
| 0 | 8 | magic: the bytes `49 4E 54 47 45 4D 33 00` (`INTGEM3`, then zero) | exactly these |
| 8 | 4 | `version`, uint32 | 1 |
| 12 | 4 | `n_layer` | 1 to 64 |
| 16 | 4 | `n_head` | 1 to 64 |
| 20 | 4 | `n_kv_head` | 1 to `n_head`, a divisor of `n_head` |
| 24 | 4 | `d_head` | 2 to 2,048, even, with `n_head * d_head` at most 4,096 |
| 28 | 4 | `n_embd` | 1 to 2,048 |
| 32 | 4 | `n_ctx` | 1 to 65,536 |
| 36 | 4 | `vocab` | 1 to 2^24 |
| 40 | 4 | `d_mlp` | 1 to 16,384 |
| 44 | 4 | `window` | 1 to 65,536 |
| 48 | 4 | `n_exp`, entries of the exp table | 1 to 2^20 |
| 52 | 4 | `n_gelu`, entries of the GELU table | 2 to 2^20, even |
| 56 | 8 | reserved | all zero |

### 5.2 Body

int32 arrays, in this order, starting at offset 64:

| Array | Entries | Used in |
|---|---|---|
| `EXP` | `n_exp` | 4.7 |
| `GELU` | `n_gelu` | 4.8 |
| `ROT_COS[0]`, `ROT_SIN[0]` | `n_ctx * d_head / 2` each, one row of `d_head / 2` per position: the tables of the blocks with `LOCAL` = 0 | 4.6 |
| `ROT_COS[1]`, `ROT_SIN[1]` | the same, for the blocks with `LOCAL` = 1 | 4.6 |
| then, for each block `l = 0 .. L-1`: | | |
| `LOCAL` | 1 | 4.7 |
| `N1_EPS`, `N1_G` | 1, `d` | 4.7 |
| `ATTN_K`, `ATTN_M` | 1, `R1` | 4.7 |
| `QN_EPS`, `QN_G`, `Q_SHIFT` | 1, `d_head`, `H` | 4.7 |
| `KN_EPS`, `KN_G`, `K_SHIFT` | 1, `d_head`, `G` | 4.7 |
| `SCORE_M`, `SCORE_K` | `H` each | 4.7 |
| `PROJ_K`, `PROJ_M` | 1, `d` | 4.7 |
| `N2_EPS`, `N2_G` | 1, `d` | 4.7 |
| `N3_EPS`, `N3_G` | 1, `d` | 4.9 |
| `FC_K`, `FC_M` | 1, `2F` | 4.9 |
| `MPROJ_K`, `MPROJ_M` | 1, `d` | 4.9 |
| `N4_EPS`, `N4_G` | 1, `d` | 4.9 |
| then, once: | | |
| `NF_EPS`, `NF_G` | 1, `d` | 4.10 |
| `HEAD_K`, `HEAD_M` | 1, `V` | 4.10 |
| `EMB_K`, `EMB_M`, `EMB_C`, `EMB_B` | 1, `V`, `d`, `d` | 4.2 |

int8 matrices, directly after the last int32 array, in this order. Each is stored row after row, one byte
per entry, two's complement:

| Matrix | Rows x entries per row | Used in |
|---|---|---|
| for each block `l = 0 .. L-1`: | | |
| `ATTN_W` | `R1` x `d`: rows `0 .. H*d_head - 1` give queries, the next `G*d_head` keys, the last `G*d_head` values | product 1 |
| `PROJ_W` | `d` x `d_att` | product 4 |
| `FC_W` | `2F` x `d`: rows `0..F-1` give the GELU inputs, rows `F..2F-1` the second factors | product 5 |
| `MPROJ_W` | `d` x `F` | product 6 |
| then, once: | | |
| `HEAD_W` | `V` x `d`, one row per token id | product 7, and 4.2 |

So the file has `64 + 4 * N32 + N8` bytes, with

```
N32 = n_exp + n_gelu + 2 * n_ctx * d_head
      + L * (R1 + 2 F + 6 d + 2 d_head + 3 H + G + 11)
      + 3 d + 2 V + 3
N8  = L * (R1 * d + d * d_att + 3 d F) + V d
```

For Gemma 3 270M with the tables of section 8 and `n_ctx` = 1,024 that is 273,120,524 bytes: 268,042,240
in the int8 matrices, 5,078,220 in the int32 arrays and 64 in the header (derived, `python3 -I
model/m10_gemma3.py`).

### 5.3 Validity rules

A file is valid, and defines a model, if and only if:

1. it starts with the magic, and the header fields satisfy the rules in the table of 5.1;
2. its length is exactly the one computed in 5.2;
3. `EXP[0] = 2^30` and `0 <= EXP[u] <= 2^30` for every `u`;
4. every entry of the four rotation tables is between -2^20 and 2^20;
5. every `LOCAL` is 0 or 1;
6. every `N1_EPS`, `QN_EPS`, `KN_EPS`, `N2_EPS`, `N3_EPS`, `N4_EPS` and `NF_EPS` is at least 1;
7. `ATTN_K`, `PROJ_K`, `FC_K`, `MPROJ_K` of every block and `HEAD_K` are between 31 and 62;
8. every `SCORE_K`, `Q_SHIFT`, `K_SHIFT` and `EMB_K` are between 1 and 62;
9. every entry of `EMB_M` and `EMB_C` is larger than -2^24 and smaller than 2^24.

Everything else may hold any value of its type: every multiplier, gain, `EMB_B` and `GELU` entry any
int32, every matrix entry any int8, -128 included. An implementation must reject an invalid file.

## 6. Model commitment

As `SPEC-0003`, section 6: the SHA-256 digest of the whole weights file, header included (`plan/DECISIONS.md`,
D-009). Since the header holds the configuration and the body the rotation tables and which blocks are
local, the commitment covers them. It is computed by the same functions as for `SPEC-0003` (`commitment` in
`crates/host/src/lib.rs` and in `convert/intgpt2/weights.py`), and once more inside the guest.

## 7. The matrix products, and the check of SPEC-0002

### 7.1 The products

The forward pass has seven kinds of matrix product, numbered as in section 4, and they are the seven
kinds of `SPEC-0003`, section 7, with other sizes. Everything else, namely the norms, the rotation,
requantisation, the tables, clamps, the product of two values in 4.9 and the arg-max, is outside them.

| # | Product, per position `t` | Results per position | Left operand and bound | Right operand and bound | Bound of every result |
|---|---|---|---|---|---|
| 1 | `a * ATTN_W^T` | `R1` | activation, `A(d)` | int8, 128 | `d * 128 * A(d)` |
| 2 | scores of query head `h`: `q_h[t] . k_g[j]`, `j = 0..t` | `t + 1` per query head | query, `QK` | key, `QK` | `d_head * QK^2` |
| 3 | mix of query head `h`: `sum_j p[j] * v_g[j]` | `d_head` per query head | attention weights, each >= 0, summing to at most 2^16 | value, `V_MAX` | `2^16 * V_MAX` |
| 4 | `a * PROJ_W^T` | `d` | activation, `A(d_att)` | int8, 128 | `d_att * 128 * A(d_att)` |
| 5 | `a * FC_W^T` | `2F` | activation, `A(d)` | int8, 128 | `d * 128 * A(d)` |
| 6 | `a * MPROJ_W^T` | `d` | activation, `A(F)` | int8, 128 | `F * 128 * A(F)` |
| 7 | `a * HEAD_W^T` | `V` | activation, `A(d)` | int8, 128 | `d * 128 * A(d)` |

Every bound is at most 2^31 - 1 by the definitions of `A(n)` and `QK`, and holds for the sum of the
absolute values of the terms, for every valid file and every input, as in `SPEC-0003`. For Gemma 3 270M
(derived, `python3 -I model/m10_gemma3.py`): products 1, 5 and 7 at most 1,342,095,360, product 4 at most
2,147,352,576, product 6 at most 2,147,221,504, product 2 at most 1,072,693,504 and product 3 at most
1,073,676,288.

In the code every product goes through the trait `Products` of `crates/model/src/product.rs`, the one of
`SPEC-0003`: `linear` (products 1, 4, 5, 6, 7), `scores` (2) and `mix` (3). The forward pass never
multiplies matrices itself.

### 7.2 What differs from SPEC-0003 for the check

`SPEC-0002` checks these products as it checks those of `SPEC-0003`: its three checks take the sizes of a
product from the call. Three things differ, and none of them changes a check:

- **Product 2 in a local block** is taken over every earlier position, not over the window. The check of
  the scores (`SPEC-0002`, section 4) is written for a row of `t + 1` scores against the keys of positions
  `0..t`; a row over a window would be another check. So the pass asks for every score, the check covers
  every score, and 4.7 does not use those before the window. This costs hinted values that are checked and
  not used: `W` positions into a local block, each further position has one more of them per query head.
- **Query heads that share a key-value head** each have their own product 2 and product 3 and their own
  check, with the same keys or values as right operand.
- **The number of hinted values** follows from the sizes of this specification (7.3), not from the formula
  of `SPEC-0002`, section 8, which is written with the sizes of `SPEC-0003`. `crates/check` counted the
  hints with that formula only; since milestone M10 it also takes the sizes from the model
  (`intgpt2_model::Shape`, which each model states, and `hint_len_of` and `checked_with_shape` of
  `intgpt2_check`), beside the functions it had, which did not change.

No security claim is made for the check, for this model or the other: `SPEC-0002` is a draft.

### 7.3 The hints: order and number

The calls are those of `SPEC-0002`, section 8: call A, positions `0` to `P - 2`, only if `P > 1`; call B,
positions `P - 1` to `P + R - 2`, with the output head; call C, position `P + R - 1`. For each call:

```
for block l = 0 .. L-1:
    product 1: for each position of the call, in order: R1 results
    for query head h = 0 .. H-1:
        product 2: for each position t of the call, in order: its t + 1 scores, j = 0 .. t
        product 3: for each position of the call, in order: d_head results
    product 4: for each position of the call, in order: d results
    product 5: for each position of the call, in order: 2F results
    product 6: for each position of the call, in order: d results
then, in call B only:
    product 7: for each position of the call, in order: V results
```

Encoding and digest are those of `SPEC-0002`, sections 6 and 8. With `T = P + R`, a request has exactly

```
N = L * T * (R1 + d + 2F + d)  +  L * H * T * (T + 1) / 2  +  L * H * T * d_head  +  R * V
```

hinted values. For Gemma 3 270M: 8,803,456 for 16 + 16 tokens and 318,279,680 for 512 + 512 tokens
(derived, `python3 -I model/m10_gemma3.py`).

This order was written out a second time, from this section alone, for the tamper tests (`Layout::gemma3`
in `crates/host/src/tamper.rs`).

## 8. How the converter makes a file (informative)

`convert/intgpt2/gemma3/convert.py` turns the published weights, stored as bfloat16, into a weights file. It
uses floating point; the forward pass does not. A fault in it changes how well the integer model follows
the float model, not what the forward pass computes for the file it wrote.

- **Matrices, multipliers and shifts** as in `SPEC-0003`, section 8: one scale per row, never -128, `M[i] /
  2^K` for (unit of the input) x (scale of row `i`) / (unit of the output).
- **Why the residual stream is wider.** On the calibration text the float model's residual stream reaches
  104,162 in magnitude (measured by the converter's float copy; `python3 -I model/m10_gemma3.py
  --calibration` prints it from the converter's report, and `research/runs/M10-exit-test.md` has the
  output). Units of 2^-8 within 2^26 hold 262,144; the format of `SPEC-0003`, units of 2^-10 within 2^24,
  holds 16,384.
- **Gains.** `1 + w` of the float model in units of 2^-16. For the last norm the column factors of the
  head (below) are multiplied in.
- **Epsilon.** The float model's 10^-6 in the square of the unit of the norm's input, at least 1.
- **The inputs of the norms that do not read the residual stream** (the queries and keys before their
  norm, and the outputs of products 4 and 6): a power-of-two unit per block, chosen so that twice the
  largest magnitude seen on the calibration text fits `RN_MAX`. A norm divides the scale of its input
  away, so these units only decide how many bits the input keeps.
- **Queries, keys, values.** `Q_SHIFT` and `K_SHIFT` turn the rotated output of the norm, in units of
  2^-40, into a power-of-two unit per head, chosen so that twice the largest magnitude seen in
  calibration fits `QK`; values get one unit per block within `V_MAX`. Calibration runs a float64 copy of
  the model (`floatmodel.py`) on `convert/calibration/`, tokenised for this model.
- **Scores.** `SCORE_M[h] / 2^SCORE_K[h]` turns a product of a query and a key into an attention logit in
  units of 2^-10, including the float model's factor `query_pre_attn_scalar^-0.5`.
- **Rotation tables.** `ROT_COS[c][t][i]` is the integer nearest to `2^20 * cos(t * theta_c^(-2i /
  d_head))` and `ROT_SIN` the same with the sine, with `theta_0` the float model's base for its blocks
  with full attention and `theta_1` its base for its blocks with a sliding window. Computed with decimal
  arithmetic at 60 digits (`tables.py`), so every machine writes the same tables. The float model computes
  its angles in float32; the tables here are those of the formula.
- **GeGLU.** The first factor goes through the GELU table of `SPEC-0003`, section 8: the float model's
  activation `gelu_pytorch_tanh` is the formula of that table. The second factor is in units of 2^-12.
- **Head and embedding.** As in `SPEC-0003`: the stored matrix is the embedding matrix with its mean row
  subtracted and each column divided by that column's largest magnitude; the column factors go into the
  gains of the last norm, and the mean row, which would add the same amount to every logit of a position,
  is left out of the logits. For the embedding, `EMB_M` and `EMB_C` undo the scaling and apply the float
  model's factor `sqrt(d)`, and `EMB_B` is the mean row times that factor.
- **Tables** `EXP` and `GELU`: those of `SPEC-0003`, section 8, the same integers.

The converter is deterministic on one machine; across machines the calibration can differ in its last
bits, as for `SPEC-0003`. Whoever needs a particular model should take the commitment.

## 9. Why 64 bits are enough (informative)

`python3 -I model/m10_gemma3.py` computes the largest magnitude that the values of each step can reach, for
every valid file and every input, from the constants of section 3, the limits of the header (5.1) and the
validity rules (5.3), and stops with an error if one does not fit; its output is in
`research/runs/M10-exit-test.md`. The steps that are those of `SPEC-0003` (Quantise, the linear layer,
scores, attention weights, GELU) have its bounds. The steps that are new:

| Step | Value | Largest magnitude | Because |
|---|---|---|---|
| 4.2 | `HEAD_W[k][j] * EMB_M[k] * EMB_C[j]`, plus rounding | below 2^62 | as `SPEC-0003` |
| 4.3 | `sum_j x[j]^2` | below 2^63 | at most 2,048 terms, each at most (2^26 - 1)^2 |
| 4.3 | `ms` | below 2^53 | at most the largest `x[j]^2` plus `eps`, an int32; at least 1 |
| 4.3 | `ms * 2^(2h)` | below 2^62 | the choice of `h`, which is between 4 and 30; at least 2^60, so `s` is at least 2^30 and `inv` at most 2^32 |
| 4.3 | `x[j] * inv`, plus rounding | below 2^59 | `x[j]` is within 2^26, `inv` at most 2^32; the shift `38 - h` is between 8 and 34 |
| 4.3 | `m[j]` | below 2^30 | `ms > x[j]^2 / n`, so `x[j]^2 / ms < n`: at most 2^24 x sqrt(2,048) + 1 |
| 4.3 | `m[j] * G[j]`, plus rounding | below 2^61 | `G[j]` is an int32 |
| 4.3 | `o[j]` | below 2^41 | that product shifted by 20 |
| 4.6 | an entry of `Rot`, plus the rounding of 4.7, step 4 | below 2^63 | two products of an `o[j]` and a table entry within 2^20, each below 2^61; rounding adds at most 2^61 |
| 4.7, 4.9 | `x[t][j] + rshr(y[j], 12)` | below 2^29 | a residual value plus an `o[j]` shifted by 12 |
| 4.9 | `Gelu(g[i]) * up[i]`, plus rounding | below 2^55 | a GELU value is an int32 or at most 2^30; `up[i]` is within 2^24 |
| 4.4 | `hid[i]`, plus rounding | below 2^44 | that product shifted by 12; rounding adds at most 2^29 |

The rows were listed by hand from section 4: the script checks the arithmetic, not that the list is
complete. `tests/fixtures/gemma3-synth-c.bin` fills every array with values over its whole valid range; the
NumPy implementation, the Rust implementation in a build with overflow checks, and the plain Python oracle
give the same logits for it.

## 10. The fidelity measure (informative)

As `SPEC-0003`, section 10: top-token agreement with the float model, teacher-forced, over every position
of the 20 prompts of `tests/prompts/prompts.json`, here tokenised with this model's tokenizer and each
started with the beginning-of-sequence token (`tests/prompts/gemma3.prompts.tokens.txt`). The float model is
the published Gemma 3 270M run unchanged in PyTorch with `transformers`, its bfloat16 weights widened to
float32. Fidelity is reported, not required; the figures of the two models are over different token
sequences of the same texts, and are not the benchmark's figure. Programs: `convert/intgpt2/gemma3/floatref.py`
and `fidelity.py`.

## 11. What comes from the model's files (informative)

Every size in section 3 is the shape of a tensor of the published weights file, and every other
property (which blocks are local, the window, the two rotation bases, the norms' epsilon, the factor of
the scores, the activation, that nothing caps the logits, the first token) is a field of the model's
`config.json` or of its tokenizer file. `research/evidence/gemma3-findings.md` lists each with its source,
the revision, the SHA-256 of the files and how the files were obtained. What the float model computes
with them was read in `transformers` 5.24.0 (`models/gemma3/modeling_gemma3.py`, `masking_utils.py`), and
the integer model is held to that model, not to a description: bit for bit between its three
implementations, and by top token against the float model, on a sequence longer than the window as well
(`convert/tests_download/test_gemma3.py`).

## 12. Tests (informative)

| What | Where |
|---|---|
| Test vectors for the primitives that are new here: RMSNorm, the rotation, the windowed attention weights, the product of two values, table entries and digests | `tests/vectors/gemma3-*.txt`, written with plain Python integers by `convert/intgpt2/gemma3/vectors.py` |
| Three small synthetic models with every logit and the residual stream after each half block: one in the scheme's normal range, one that hits every clamp, one with every array random over its valid range. Their window is smaller than their context, so local blocks cut positions off | `tests/fixtures/gemma3-synth-*`, written by `convert/intgpt2/gemma3/synth.py` |
| The three implementations against vectors and fixtures; a sequence in one piece and in several; invalid files | `convert/tests/test_gemma3.py`, `crates/gemma3/tests/model.rs`, `crates/host/tests/` |
| The real model: digests of all logits and of every half block, 20 prompts and one sequence of 1,024 tokens, NumPy against Rust; the float copy and its window against `transformers`, and the integer model against it by top token past the window | `scripts/m10-exit-test.sh` (at commit `cc8f146`), `convert/tests_download/test_gemma3.py` |
| The Rust implementation compiled for RISC-V and run in SP1's executor, in both modes on the synthetic models and in mode checked on the real model | `crates/sp1/tests/`, `scripts/m10-exit-test.sh` (at commit `cc8f146`) |

## 13. Open points

- Not reviewed by a second person. No third implementation exists.
- The scheme was tried on Gemma 3 270M only. The formats of the norms' inputs, of queries, keys and values
  come from the calibration text; a text whose values exceed twice what calibration saw is clamped,
  silently.
- The rotation tables are those of the formula, not the float32 tables of the float model, and `n_ctx`
  is 1,024 of the float model's 32,768 positions.
- A local block's scores outside its window are hinted and checked and not used (7.2). A check of a
  windowed product would remove them; it would be a change to `SPEC-0002` and to `crates/check`.
- The converter is not guaranteed to write the same file on every machine (section 8).
- Images, which Gemma 3's larger models take, are outside this specification; the 270M model has no
  vision part.
